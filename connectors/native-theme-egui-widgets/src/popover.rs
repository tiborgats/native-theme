//! [`show`]: an egui popup with the theme's arrow pointing at its anchor.

use native_theme_egui::convert::to_margin;
use native_theme_egui::egui;
use native_theme_egui::egui::emath::GuiRounding as _;
use native_theme_egui::native_theme::{PartStated, PartStyle, ResolvedTheme as NtResolvedTheme};
use native_theme_egui::{Note, PixelGrid, ThemeAtlas, grow_popup_from, part_fill};

use crate::parts::{Parts, inside};
use crate::{popups, reads, scope};

/// The home of the arrow's fill.
const FILL_HOME: &str = "popover.arrow.fill";

/// Shows `popup` framed by `frame`, as `popup.frame(frame).show(content)`, with the arrow of the
/// installed theme's popover.
///
/// Where the theme states `popover.arrow`'s least size, as wide as the arrow is at the panel and
/// as high as it stands out of it, and a fill, its own or `popover.panel`'s, the panel stands that
/// far from the anchor and the arrow, a triangle, from the panel to the anchor: at the anchor's
/// middle, or as near to it as the panel's round corners leave room, on whichever side of the
/// anchor egui lays the popup: the first of its alignments (`egui::Popup::align`,
/// `align_alternatives`) at which the panel and the arrow fit. It is painted over the panel's
/// line at its foot; its own line, where the theme states one, runs along its two free sides. A
/// linear gradient of its own runs over the arrow's box, and the panel's over the panel's, the
/// arrow going on in it. The pointer over the arrow is over the popup.
///
/// Where the theme states no arrow, where the popup lies over its anchor or at a corner of it,
/// and with no atlas installed, the popup is egui's own. A popup no side of its anchor has room
/// for, which egui moves into the window over the anchor, has no arrow either.
///
/// Give the popup its role as any other ([`native_theme_egui::register_popup`]); the arrow then
/// comes and goes with it, and where the theme states `popover.entrance_scale`, the two grow from
/// that part of their size out of the arrow's tip and go back into it
/// ([`native_theme_egui::grow_popup_from`]). `frame` is the theme's panel,
/// `native_theme_egui::NativeThemeUiExt::native_frame(Surface::Popover)`.
///
/// Returns `None` if the popup is not open, as `egui::Popup::show`; the response's rect is the
/// panel's and the arrow's.
pub fn show<R>(
    popup: egui::Popup<'_>,
    frame: egui::Frame,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<egui::InnerResponse<R>> {
    popups::no_menu(popup.ctx(), popup.get_id());
    let atlas = ThemeAtlas::from_ctx(popup.ctx());
    let arrow = atlas
        .as_ref()
        .and_then(|a| a.resolved(popup.ctx()))
        .and_then(|r| Arrow::of(r, &mut Vec::new()));
    let Some((arrow, anchor)) = arrow.zip(popup.get_anchor_rect()) else {
        return popup.frame(frame).show(content);
    };
    let (popup, align) = laid(popup, arrow.height);
    let Some(side) = Side::of(align) else {
        return popup.frame(frame).show(content);
    };
    let room = side.margin(frame.outer_margin, arrow.height);
    let (ctx, id) = (popup.ctx().clone(), popup.get_id());
    let mut painter = None;
    let shown = popup.frame(frame.outer_margin(room)).show(|ui| {
        painter = Some(ui.painter().clone());
        content(ui)
    })?;
    let [with, without] = [room, frame.outer_margin].map(egui::Margin::sum);
    Size::store(&ctx, id, [with.x - without.x, with.y - without.y]);
    if let Some(painter) = painter {
        let panel = inside(shown.response.rect, room.into());
        let panel = panel.round_to_pixels(painter.pixels_per_point());
        let mut parts = Parts::default();
        parts.push("panel", panel);
        // not where egui moved the popup into the window, over its anchor; a point, as both are
        // laid on egui's grid and on pixels
        if side.apart(panel, anchor) + 1.0 >= arrow.height {
            let (at, tip) = arrow.paint(&painter, side, (panel, &frame), anchor);
            parts.push("arrow", at);
            grow_popup_from(painter.ctx(), painter.layer_id(), tip);
        }
        parts.store(painter.ctx(), shown.response.id);
    }
    Some(shown)
}

/// A popup's size in its last pass, which egui lays it by in the next.
#[derive(Clone, Copy, Debug)]
struct Size {
    /// With the arrow's room, as egui keeps it.
    whole: egui::Vec2,
    /// Without it.
    bare: egui::Vec2,
}

impl Size {
    /// Asked before the context is locked: it locks the context itself.
    fn key(ctx: &egui::Context, id: egui::Id) -> egui::Id {
        id.with(("native_theme_egui_widgets::popover", ctx.viewport_id()))
    }

    /// Keeps the size of the popup `id`, just shown with `room` for its arrow, across and down.
    fn store(ctx: &egui::Context, id: egui::Id, [across, down]: [f32; 2]) {
        let Some(whole) = egui::AreaState::load(ctx, id).and_then(|state| state.size) else {
            return;
        };
        let bare = egui::vec2(whole.x - across, whole.y - down);
        let key = Self::key(ctx, id);
        ctx.data_mut(|data| data.insert_temp(key, Self { whole, bare }));
    }

    /// The size of the popup `id` without an arrow's room: egui's where it was last shown without
    /// one. `None` where it was not shown yet.
    fn bare(ctx: &egui::Context, id: egui::Id) -> Option<egui::Vec2> {
        let whole = egui::AreaState::load(ctx, id)?.size?;
        let key = Self::key(ctx, id);
        let last = ctx.data(|data| data.get_temp::<Self>(key));
        let bare = last.filter(|last| last.whole == whole);
        Some(bare.map_or(whole, |last| last.bare))
    }
}

/// `popup` fixed where egui would lay it with an arrow `height` high between its anchor and it,
/// and that alignment: of those it may have, the first at which both fit, whichever side they
/// stood on in the last pass.
///
/// The popup's own size has the arrow's room on that side, so egui, asked by it, could change the
/// side in every pass. It is asked about a popup of the bare size, that much farther from the
/// anchor.
fn laid(popup: egui::Popup<'_>, height: f32) -> (egui::Popup<'_>, egui::RectAlign) {
    let ctx = popup.ctx().clone();
    let (id, anchor) = (popup.get_id(), popup.get_anchor());
    let Some((rect, size)) = popup.get_anchor_rect().zip(Size::bare(&ctx, id)) else {
        let align = popup.get_best_align();
        return (popup, align);
    };
    // egui reads a popup's size from its area's state: one that nothing is drawn in and the
    // pointer goes through
    let asked = id.with("native_theme_egui_widgets::popover::asked");
    let state = egui::AreaState {
        size: Some(size),
        interactable: false,
        ..Default::default()
    };
    let layer = egui::LayerId::new(egui::Order::Background, asked);
    ctx.memory_mut(|memory| memory.areas_mut().set_state(layer, state));
    let popup = popup.id(asked).anchor(rect);
    // the popup's own gap, which egui does not tell: how far from the anchor it would be laid
    let align = popup.get_best_align();
    let away = align.gap_vector();
    let touching = align.align_rect(&rect, size, 0.0);
    let place = popup.get_popup_rect().unwrap_or(touching);
    let gap = if away.x == 0.0 {
        (place.min.y - touching.min.y) * away.y
    } else {
        (place.min.x - touching.min.x) * away.x
    };
    let popup = popup.gap(gap + height);
    let align = popup.get_best_align();
    let popup = popup.id(id).anchor(anchor).gap(gap);
    (popup.align(align).align_alternatives(&[]), align)
}

/// The side of the panel the arrow stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    /// The one that faces the anchor under `align`; `None` where the panel lies over the anchor
    /// or at a corner of it.
    fn of(align: egui::RectAlign) -> Option<Self> {
        // over it, the anchor's point and the panel's are the same
        if align.parent == align.child {
            return None;
        }
        let gap = align.gap_vector();
        match (gap.x, gap.y) {
            (0.0, y) if y > 0.0 => Some(Self::Top),
            (0.0, y) if y < 0.0 => Some(Self::Bottom),
            (x, 0.0) if x > 0.0 => Some(Self::Left),
            (x, 0.0) if x < 0.0 => Some(Self::Right),
            _ => None,
        }
    }

    /// `margin` with `height` more on this side.
    fn margin(self, margin: egui::Margin, height: f32) -> egui::Margin {
        let stated = |side: Self, own: i8| (side == self).then(|| f32::from(own) + height);
        to_margin(
            margin,
            [
                stated(Self::Top, margin.top),
                stated(Self::Right, margin.right),
                stated(Self::Bottom, margin.bottom),
                stated(Self::Left, margin.left),
            ],
        )
    }

    /// How far this side of `panel` stands from `anchor`, below 0 where it lies over it.
    fn apart(self, panel: egui::Rect, anchor: egui::Rect) -> f32 {
        match self {
            Self::Top => panel.top() - anchor.bottom(),
            Self::Bottom => anchor.top() - panel.bottom(),
            Self::Left => panel.left() - anchor.right(),
            Self::Right => anchor.left() - panel.right(),
        }
    }

    /// The point `along` this side of `panel`, `out` of it.
    fn point(self, panel: egui::Rect, along: f32, out: f32) -> egui::Pos2 {
        match self {
            Self::Top => egui::pos2(along, panel.top() - out),
            Self::Bottom => egui::pos2(along, panel.bottom() + out),
            Self::Left => egui::pos2(panel.left() - out, along),
            Self::Right => egui::pos2(panel.right() + out, along),
        }
    }

    /// Where `rect` lies along this side.
    fn range(self, rect: egui::Rect) -> egui::Rangef {
        match self {
            Self::Top | Self::Bottom => rect.x_range(),
            Self::Left | Self::Right => rect.y_range(),
        }
    }

    /// The longer of the radii of `corners` at this side's two ends.
    fn corner(self, corners: egui::CornerRadius) -> f32 {
        let egui::CornerRadius { nw, ne, sw, se } = corners;
        f32::from(match self {
            Self::Top => nw.max(ne),
            Self::Bottom => sw.max(se),
            Self::Left => nw.max(sw),
            Self::Right => ne.max(se),
        })
    }
}

/// The arrow a theme states.
#[derive(Clone, Copy, Debug)]
struct Arrow<'a> {
    /// At the panel.
    width: f32,
    /// From the panel to the tip.
    height: f32,
    fill: egui::Color32,
    /// The part whose fill it is, and whether that is its own: a gradient runs over that part's box.
    filled: (&'a PartStyle, bool),
    /// Its line, inside its edge.
    line: Option<egui::Stroke>,
}

impl<'a> Arrow<'a> {
    /// `popover.arrow` of `r`, where it states a size and a fill, else `popover.panel`'s, can be
    /// painted; a fill that cannot is noted in `unmapped`.
    fn of(r: &'a NtResolvedTheme, unmapped: &mut Vec<Note>) -> Option<Self> {
        let part = &r.popover.arrow;
        let [width, height] = part
            .min_size
            .map(|side| side.and_then(scope::length).filter(|side| *side > 0.0));
        let own = part.stated.contains(PartStated::FILL);
        let (filled, fill) = if own {
            (part, reads::fill(part, FILL_HOME, unmapped))
        } else {
            let panel = &r.popover.panel;
            (
                panel,
                reads::fill(panel, "popover.panel.fill", &mut Vec::new()),
            )
        };
        Some(Self {
            width: width?,
            height: height?,
            fill: fill?,
            filled: (filled, own),
            line: line(part),
        })
    }

    /// Paints it on `side` of `panel`, framed by `frame`, towards the middle of `anchor`, and
    /// gives its box and its tip.
    fn paint(
        self,
        painter: &egui::Painter,
        side: Side,
        (panel, frame): (egui::Rect, &egui::Frame),
        anchor: egui::Rect,
    ) -> (egui::Rect, egui::Pos2) {
        let half = 0.5 * self.width;
        let corner = side.corner(frame.corner_radius);
        let along = side.range(panel);
        let (first, last) = (along.min + corner + half, along.max - corner - half);
        let middle = if first <= last {
            side.range(anchor).center().max(first).min(last)
        } else {
            along.center()
        };
        let point = |along: f32, out: f32| side.point(panel, middle + along, out);
        // over the panel's line, and at least a pixel into the panel, so that no seam shows; a
        // translucent fill, which two layers of would show, over the line alone
        let least = if self.fill.is_opaque() && frame.fill.is_opaque() {
            1.0 / painter.pixels_per_point()
        } else {
            0.0
        };
        let foot = frame.stroke.width.max(least);
        let mut points = vec![point(-half, 0.0), point(0.0, self.height), point(half, 0.0)];
        if foot > 0.0 {
            points.extend([point(half, -foot), point(-half, -foot)]);
        }
        let tip = point(0.0, self.height);
        let at = egui::Rect::from_points(&[point(-half, 0.0), point(half, 0.0), tip]);
        let (filled, own) = self.filled;
        let over = if own { at } else { panel };
        let on = PixelGrid {
            pixels_per_point: painter.pixels_per_point(),
            ..PixelGrid::of(painter.ctx())
        };
        let shape = part_fill(points.clone(), over, filled, on);
        painter.add(
            shape.unwrap_or_else(|| {
                egui::Shape::convex_polygon(points, self.fill, egui::Stroke::NONE)
            }),
        );
        if let Some(line) = self.line {
            // the line's middle, half its width in from the two sides
            let side_length = half.hypot(self.height);
            let in_half = 0.5 * line.width * side_length;
            let (in_along, in_out) = (in_half / self.height, in_half / half);
            painter.add(egui::Shape::line(
                vec![
                    point(in_along - half, 0.0),
                    point(0.0, self.height - in_out),
                    point(half - in_along, 0.0),
                ],
                line,
            ));
        }
        (at, tip)
    }
}

/// The line `part` states, where it is wider than nothing and has one colour.
fn line(part: &PartStyle) -> Option<egui::Stroke> {
    let width = reads::stroke_width_of(part)
        .and_then(scope::length)
        .filter(|width| *width > 0.0)?;
    Some(egui::Stroke::new(width, reads::stroke_color_of(part)?))
}

/// [`Arrow::of`]'s notes for `r`, for [`crate::fills_unmapped`].
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let _ = Arrow::of(r, unmapped);
}
