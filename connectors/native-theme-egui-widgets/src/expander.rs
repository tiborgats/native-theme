//! [`Expander`]: a disclosure header and the body it reveals, laid out as `expander.*` states.

use native_theme_egui::convert::u8_from_f32_saturating;
use native_theme_egui::egui;
use native_theme_egui::native_theme::next::{
    ArrowSide as NextArrowSide, IconStated, PartStated, ResolvedTheme as NextResolvedTheme,
    TextStated, WidgetState,
};
use native_theme_egui::next::{expander_icon as next_expander_icon, padding_of, stroke_color_over};
use native_theme_egui::{NativeThemeUiExt as _, Note, Role, ThemeAtlas};

use crate::next;
use crate::parts::Parts;
use crate::scope;

/// egui's own arrow is a triangle three quarters of its icon box
/// (`egui/src/containers/collapsing_header.rs:341`): the share, egui's own.
pub(crate) const EGUI_ARROW_SHARE: f32 = 0.75;

/// An expander: a header that shows or hides the body under it, in the `Role::Expander` scope.
///
/// **Tier P.** egui's `CollapsingHeader` places its arrow at half of `Spacing::indent`, its
/// title at `indent` and its body `indent` in (`egui/src/containers/collapsing_header.rs:516`,
/// `:585-589`, `:164`), one number for three the platforms set apart, always puts the arrow
/// before the title, and frames the header alone (`:561-568`). Where the theme states any of
/// `expander.arrow_side`, `arrow_gap`, `content_indent` or `frame_enabled`
/// (`docs/platform-facts.md` §2.27), this crate lays the expander out itself:
///
/// * the header is as wide as the `Ui`, padded by the stated `expander.border.padding` sides
///   (the scope's `button_padding` on a side left unstated), its fill the scope's state fill
///   (`expander.hover_background` under the pointer). Its height is the rule every stated row
///   height takes: at a text scale of 1 or less the scope's `interact_size.y`
///   (`expander.header_height`) exactly, its title one line, cut short with egui's ellipsis at
///   the width the padding and the arrow leave it, its whole text shown on hover, as egui's
///   single-line labels are (`TextWrapMode::Truncate`); above 1 the title wraps at that width,
///   and the header is the tallest of the stated height, the title's line box at its scaled
///   size and `defaults.line_height`, rounded up, with the padding above and below it, and the
///   wrapped title with that padding. Where the title cannot be that narrow the header is as
///   wide as it needs, as egui's own header is at least its text;
/// * the arrow, `expander.arrow_icon_size` across in `expander.arrow_color` (the state's
///   text colour where unstated), is egui's triangle: before the title it turns from the
///   title to down as the body opens, egui's own turn; after it (`arrow_side` trailing) from
///   down to up, as libadwaita's and WinUI's trailing chevrons turn;
/// * `arrow_gap` lies between the arrow's box and the title (`Spacing::icon_spacing` where
///   unstated);
/// * the body is `content_indent` in (`Spacing::indent` where unstated), with no guide line;
/// * where `frame_enabled` is true, one frame in `expander.border`'s colour as stated, width and
///   radius (the scope's `noninteractive` stroke width and radius) holds the header and the
///   body, filled with `expander.container(NONE).fill` and casting every outset layer of
///   `expander.container(NONE).shadows` where the theme states them (egui paints no inset
///   shadow); where it is false or unstated there is none.
///
/// Where the theme states none of the four, or with no atlas installed, it is egui's own
/// `CollapsingHeader` (in the expander's scope, with the connector's `expander_icon`, where an
/// atlas is installed; the scope gives the header no outline, so there is no frame, as where
/// `frame_enabled` is false): one line of title, never wrapped (`egui/src/containers/
/// collapsing_header.rs:518-523`), the stated height at a text scale of 1 or less, where the
/// connector fits the scope's vertical padding to it, and above 1 grown by the same rule. The
/// open state lives in egui's `CollapsingState` under the header's id, so it animates and
/// persists as egui's does. Either way the body is drawn in the style the expander is shown
/// in, not in the header's `Role::Expander` cell: a widget in it takes the caller's fills,
/// outlines and text, and the focus ring a focused widget in it shows (the connector's install
/// plugin) takes the caller's radius too, which the body records with
/// `NativeThemeUiExt::native_set_style_with_ring`.
///
/// Under an atlas of the 0.8.0 model each of these is read at its home: `expander.arrow_side`,
/// `arrow_gap`, `content_indent` and `frame_enabled`, the header's padding at
/// `expander.header(NONE)`, the arrow's size and colour at `expander.arrow(NONE)`, the title's
/// line box at `expander.header_label(NONE)`'s line height, else its size (which holds the text
/// scale already) at `typography.line_height_multiplier`; the arrow over egui's own header is
/// `native_theme_egui::next::expander_icon`'s.
#[must_use = "You should call .show()"]
pub struct Expander {
    title: egui::WidgetText,
    id_salt: egui::IdSalt,
    default_open: bool,
    open: Option<bool>,
    enabled: bool,
}

/// What [`Expander::show`] returns: the header's response, and the body's value where the
/// body was shown.
#[non_exhaustive]
pub struct ExpanderResponse<R> {
    /// The header's response: `clicked()` on the frame it toggles the body.
    pub header_response: egui::Response,
    /// What the body closure returned, where the body is (partly) open.
    pub body_returned: Option<R>,
}

/// The colours a painted expander reads of a theme, every colour read in one place, so the
/// crate's colour-leaf coverage test sees the widget's reads. Over egui's own header the arrow
/// is the connector's `expander_icon`, which reads the same leaf.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `expander.arrow_color`: the arrow, egui's `fg_stroke` where unstated.
    pub(crate) arrow_color: Option<egui::Color32>,
    /// `expander.border.color`: the frame, as stated, composited over [`Self::fill`] by the
    /// stroke's alignment; the scope's `noninteractive` stroke colour where unstated.
    pub(crate) frame: Option<egui::Color32>,
    /// `expander.container(NONE).fill`: the frame's fill under header and body; none where
    /// unstated, as egui's own `CollapsingHeader` has no frame to fill.
    pub(crate) fill: Option<egui::Color32>,
}

impl Look {
    /// The colours of an expander of a 0.8.0 theme: `expander.arrow(NONE)`'s, and
    /// `expander.container(NONE)`'s fill and stroke colour, where stated. The frame is that
    /// colour, not the scope's `noninteractive` stroke, composited over the frame's own fill
    /// (`native_theme_egui::next::stroke_color_over`): epaint fills a rectangle inside its
    /// stroke, so a translucent stroke the theme lays inside the part over the fill is drawn
    /// as that composite, and one over no fill as stated.
    pub(crate) fn next_of(r: &NextResolvedTheme) -> Self {
        Self::next_noted(r, &mut Vec::new())
    }

    /// [`Self::next_of`], with a [`Note::Unmapped`] in `unmapped` at the fill's home where the
    /// theme states it as layers that are all gradients, read as unstated ([`next::fill`]).
    pub(crate) fn next_noted(r: &NextResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        let container = r.expander.container(WidgetState::NONE);
        let fill = next::fill(&container, "expander.container(NONE).fill", unmapped);
        Self {
            arrow_color: next::icon(&r.expander.arrow(WidgetState::NONE)),
            frame: next::stroke_color_of(&container)
                .map(|colour| stroke_color_over(&container, colour, fill)),
            fill,
        }
    }
}

/// `expander.container(NONE).shadows` as egui holds them, in the theme's order, the first on
/// top, which [`painted`] paints last: each outset layer whose
/// lengths are finite, as egui's `Shadow` holds one (`epaint-0.37.0/src/shadow.rs`: an offset,
/// a blur and a spread in whole points, saturated, and a colour). egui paints no inset shadow,
/// so an inset layer is not drawn (the README's limits). None where the theme states none or
/// nothing, as egui's own `CollapsingHeader` casts none.
pub(crate) fn next_shadows(r: &NextResolvedTheme) -> Vec<egui::Shadow> {
    let container = r.expander.container(WidgetState::NONE);
    if !container.stated.contains(PartStated::SHADOWS) {
        return Vec::new();
    }
    let finite = |v: f32| v.is_finite().then_some(v);
    // The casts saturate at the field's bounds, rounded to a whole point as the connector's
    // shadows are.
    let offset = |v: f32| v.round() as i8;
    container
        .shadows
        .iter()
        .flat_map(|layers| layers.iter())
        .filter(|layer| !layer.inset)
        .filter_map(|layer| {
            Some(egui::Shadow {
                offset: [
                    offset(finite(layer.offset_x)?),
                    offset(finite(layer.offset_y)?),
                ],
                blur: u8_from_f32_saturating(finite(layer.blur)?),
                spread: u8_from_f32_saturating(finite(layer.spread)?),
                color: next::to_color32(layer.color),
            })
        })
        .collect()
}

/// What an expander's layout reads of a theme, of either model, each `None` where the theme
/// states none and egui's own stays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Layout {
    /// `expander.arrow_side`: whether the arrow lies after the title.
    pub(crate) trailing: Option<bool>,
    /// `expander.arrow_gap`.
    pub(crate) arrow_gap: Option<f32>,
    /// `expander.content_indent`.
    pub(crate) content_indent: Option<f32>,
    /// `expander.frame_enabled`.
    pub(crate) frame_enabled: Option<bool>,
    /// `expander.header(NONE)`'s padding.
    pub(crate) padding: Padding,
    /// `expander.arrow_icon_size`: the arrow's box.
    pub(crate) arrow_size: Option<f32>,
    /// The header's line box above a text scale of 1 ([`next_line`]).
    pub(crate) line: Option<f32>,
}

/// A part's padding, each side where stated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Padding {
    pub(crate) top: Option<f32>,
    pub(crate) right: Option<f32>,
    pub(crate) bottom: Option<f32>,
    pub(crate) left: Option<f32>,
}

impl Layout {
    /// The layout of an expander of a 0.8.0 theme: `expander.arrow_side`, `arrow_gap`,
    /// `content_indent` and `frame_enabled`, `expander.header(NONE)`'s padding and
    /// `expander.arrow(NONE)`'s size, and the line box ([`next_line`]).
    pub(crate) fn next_of(r: &NextResolvedTheme) -> Self {
        let e = &r.expander;
        let arrow = e.arrow(WidgetState::NONE);
        let [top, right, bottom, left] = padding_of(&e.header(WidgetState::NONE));
        Self {
            trailing: e.arrow_side.map(|side| side == NextArrowSide::Trailing),
            arrow_gap: e.arrow_gap,
            content_indent: e.content_indent,
            frame_enabled: e.frame_enabled,
            padding: Padding {
                top,
                right,
                bottom,
                left,
            },
            arrow_size: arrow
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow.size),
            line: next_line(r),
        }
    }

    /// Whether the theme states any of the four the crate lays out itself: the arrow's side,
    /// its gap, the body's indent and the frame.
    pub(crate) fn lays_out(&self) -> bool {
        self.trailing.is_some()
            || self.arrow_gap.is_some()
            || self.content_indent.is_some()
            || self.frame_enabled.is_some()
    }
}

impl Expander {
    /// An expander titled `title`, closed at first, its id salted by the title's text.
    pub fn new(title: impl Into<egui::WidgetText>) -> Self {
        let title = title.into();
        Self {
            id_salt: egui::IdSalt::new(title.text()),
            title,
            default_open: false,
            open: None,
            enabled: true,
        }
    }

    /// Salt the expander's id with `salt` in place of the title, as
    /// `CollapsingHeader::id_salt`.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = egui::IdSalt::new(salt);
        self
    }

    /// Whether the body is open the first time the expander is shown.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// `Some(true)` opens the body in this pass, or keeps it open, `Some(false)` closes it, or
    /// keeps it closed, whatever the pointer does; `None`, the default, leaves it to the
    /// header's clicks: as `CollapsingHeader::open`. The header's response is marked changed
    /// in the pass that opens or closes it.
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Where `false`, the expander is disabled: the header cannot be clicked and is drawn in
    /// the expander scope's `Disabled` variant, as `CollapsingHeader::enabled` greys the header
    /// out by `Ui::disable`; the body, in the caller's style, is disabled through the `Ui` and
    /// faded by that `Disabled` cell's `disabled_alpha` (`scope::open`).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show the header and, where open, the body `add_body` fills.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add_body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> ExpanderResponse<R> {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(atlas) = atlas else {
            return own(ui, self, Within::NoAtlas, None, add_body);
        };
        let enabled = self.enabled;
        // The body is drawn in the style the expander is shown in, not in the header's cell,
        // which `native_scope` puts in place of the whole style: a widget in the body is the
        // caller's. The disabled state lives on the `Ui`, so the body keeps it.
        // `native_set_style_with_ring` also records the body's own radius for the focus ring, so
        // a widget focused in it is ringed at the caller's corners, not at the expander scope's.
        let outer = std::sync::Arc::clone(ui.style());
        let add_body = move |ui: &mut egui::Ui| {
            ui.native_set_style_with_ring(outer);
            add_body(ui)
        };
        let theme = ui.ctx().theme();
        let read = atlas
            .next_resolved_for(theme)
            .map(|r| (Layout::next_of(r), Look::next_of(r), r));
        // An atlas with no theme for the scheme: the role's cell, egui's own header in it.
        let Some((layout, look, model)) = read else {
            return scope::open(ui, Role::Expander, enabled, |ui| {
                own(ui, self, Within::Scope(None), None, add_body)
            });
        };
        if !layout.lays_out() {
            return scope::open(ui, Role::Expander, enabled, |ui| {
                own(ui, self, Within::Scope(Some(model)), layout.line, add_body)
            });
        }
        let shadows = next_shadows(model);
        scope::open(ui, Role::Expander, enabled, |ui| {
            painted(ui, self, (layout, look, &shadows), add_body)
        })
    }
}

/// The header's line box above a text scale of 1, by the rule every stated row height takes
/// (ledger M9-150; the showcases' `next::rows::scaled_height`, the gpui connector's
/// `geometry::with_height_rule`), of a 0.8.0 theme resolved for a text scale above 1: the
/// title's line box, `expander.header_label(NONE)`'s own `line_height` where the theme states
/// one, else its size times `typography.line_height_multiplier`, each of which holds the text
/// scale already, rounded up. `None` at a text scale of 1 or less, where the stated height is
/// the header's, and where the theme states neither the title's line height nor its size. The
/// egui showcase's `the_expander_header_is_its_stated_height_by_the_row_rule` is its drift gate
/// against `next::rows::scaled_height`: it holds the header this draws and the ones the showcase
/// grows by that function to one expected height.
fn next_line(r: &NextResolvedTheme) -> Option<f32> {
    if r.context.text_scale <= 1.0 {
        return None;
    }
    let title = r.expander.header_label(WidgetState::NONE);
    if title.stated.contains(TextStated::LINE_HEIGHT) {
        return Some(title.line_height.ceil());
    }
    title
        .stated
        .contains(TextStated::SIZE_PX)
        .then(|| (title.size_px * r.typography.line_height_multiplier).ceil())
}

/// Where [`own`] draws egui's own header.
enum Within<'a> {
    /// No atlas is installed: the header is disabled by `CollapsingHeader::enabled`.
    NoAtlas,
    /// The expander's scope, which `scope::open` has disabled already where the expander is,
    /// with the theme whose arrow the header draws, `None` for an atlas with no theme for the
    /// scheme, whose header keeps egui's own arrow.
    Scope(Option<&'a NextResolvedTheme>),
}

/// egui's own `CollapsingHeader`, with the connector's arrow where a theme is given; above a
/// text scale of 1 at least `line`, the scaled line box, and its padding above and below it
/// tall.
fn own<R>(
    ui: &mut egui::Ui,
    expander: Expander,
    within: Within<'_>,
    line: Option<f32>,
    add_body: impl FnOnce(&mut egui::Ui) -> R,
) -> ExpanderResponse<R> {
    let Expander {
        title,
        id_salt,
        default_open,
        open,
        enabled,
    } = expander;
    // Where egui lays the header out (`egui/src/containers/collapsing_header.rs:512-590`): the
    // title `indent` in, in the button font, centred on the row; the arrow's box
    // `icon_width_inner` square, centred half an indent in, the arrow `EGUI_ARROW_SHARE` of it
    // (`paint_default_icon`, `:336-357`).
    let indent = ui.spacing().indent;
    let arrow = EGUI_ARROW_SHARE * ui.spacing().icon_width_inner;
    let title_size = title
        .clone()
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size();
    // egui pads the title by `button_padding.y` above and below
    // (`egui/src/containers/collapsing_header.rs:531-532`)
    if let Some(line) = line {
        let side = ui.spacing().button_padding.y;
        let least = line + side + side;
        let height = &mut ui.spacing_mut().interact_size.y;
        *height = height.max(least);
    }
    let header = egui::CollapsingHeader::new(title)
        .id_salt(id_salt)
        .default_open(default_open)
        .open(open);
    // In the expander's scope, `scope::open` has disabled the `Ui` already, and a second
    // `Ui::disable` would fade it twice (`egui/src/ui.rs:497-502`).
    let header = match within {
        Within::NoAtlas => header.enabled(enabled),
        Within::Scope(Some(r)) => header.icon(next_expander_icon(r)),
        Within::Scope(None) => header,
    };
    let out = header.show(ui, add_body);
    let rect = out.header_response.rect;
    let mut parts = Parts::default();
    parts.push("header", rect);
    parts.push(
        "arrow",
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 0.5 * indent, rect.center().y),
            egui::Vec2::splat(arrow),
        ),
    );
    parts.push(
        "title",
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + indent, rect.center().y - 0.5 * title_size.y),
            title_size,
        ),
    );
    if let Some(body) = &out.body_response {
        parts.push("body", body.rect);
    }
    parts.store(ui.ctx(), out.header_response.id);
    ExpanderResponse {
        header_response: out.header_response,
        body_returned: out.body_returned,
    }
}

/// A stated, finite length; `own` where the theme states none or one that is not finite.
fn stated_or(v: Option<f32>, own: f32) -> f32 {
    v.and_then(scope::length).unwrap_or(own)
}

/// The expander laid out as `layout` states it, its header's height by its line box
/// ([`next_line`]); where `frame_enabled` draws a frame, filled with `look`'s fill and casting
/// `shadows` ([`next_shadows`]), each painted under it.
fn painted<R>(
    ui: &mut egui::Ui,
    expander: Expander,
    (layout, look, shadows): (Layout, Look, &[egui::Shadow]),
    add_body: impl FnOnce(&mut egui::Ui) -> R,
) -> ExpanderResponse<R> {
    let Expander {
        title,
        id_salt,
        default_open,
        open,
        enabled: _,
    } = expander;
    let id = ui.make_persistent_id(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let edge = ui.visuals().widgets.noninteractive;
    let framed = layout.frame_enabled == Some(true);
    let frame = if framed {
        let colour = look.frame.unwrap_or(edge.bg_stroke.color);
        egui::Frame::NONE
            .fill(look.fill.unwrap_or(egui::Color32::TRANSPARENT))
            .stroke(egui::Stroke::new(edge.bg_stroke.width, colour))
            .corner_radius(edge.corner_radius)
    } else {
        egui::Frame::NONE
    };
    // egui's `Frame` casts one shadow; every layer is painted here, under the frame, in the
    // slot taken before the frame takes its own.
    let under = (framed && !shadows.is_empty()).then(|| ui.painter().add(egui::Shape::Noop));
    let out = frame.show(ui, |ui| {
        let (header, mut parts) = header(ui, &mut state, id, open, title, (layout, look));
        let own_indent = ui.spacing().indent;
        let indent = stated_or(layout.content_indent, own_indent);
        let body = state.show_body_unindented(ui, |ui| {
            // `indent` is finite and at least 0 (`stated_or`); the cast saturates at `i8::MAX`,
            // rounded to a whole point as the connector's margins are.
            let inset = egui::Margin {
                left: indent.round() as i8,
                ..egui::Margin::ZERO
            };
            egui::Frame::NONE
                .inner_margin(inset)
                .show(ui, add_body)
                .inner
        });
        if let Some(body) = &body {
            parts.push("body", body.response.rect);
        }
        (header, body.map(|b| b.inner), parts)
    });
    let (header_response, body_returned, mut parts) = out.inner;
    if let Some(under) = under {
        // The theme's first layer is on top (CSS `box-shadow`), so it is painted last.
        let cast = shadows
            .iter()
            .rev()
            .map(|shadow| {
                shadow
                    .as_shape(out.response.rect, edge.corner_radius)
                    .into()
            })
            .collect();
        ui.painter().set(under, egui::Shape::Vec(cast));
    }
    // The frame around header and body, where `frame_enabled` draws one.
    if framed {
        parts.push("frame", out.response.rect);
    }
    parts.store(ui.ctx(), header_response.id);
    ExpanderResponse {
        header_response,
        body_returned,
    }
}

/// The header row: allocated, sensed and painted, toggling `state` on a click, or to `open`
/// where that is given; with the `header`, `arrow` and `title` [`Parts`] it painted. Its height
/// is the scope's `interact_size.y`, the stated one, where the layout's `line` is `None`, a
/// text scale of 1 or less; else at least `line` and the padding ([`next_line`]).
fn header(
    ui: &mut egui::Ui,
    state: &mut egui::collapsing_header::CollapsingState,
    id: egui::Id,
    open: Option<bool>,
    title: egui::WidgetText,
    (layout, look): (Layout, Look),
) -> (egui::Response, Parts) {
    let own_pad = ui.spacing().button_padding;
    let pad = layout.padding;
    let (left, right) = (
        stated_or(pad.left, own_pad.x),
        stated_or(pad.right, own_pad.x),
    );
    let (top, bottom) = (
        stated_or(pad.top, own_pad.y),
        stated_or(pad.bottom, own_pad.y),
    );
    let arrow = stated_or(layout.arrow_size, ui.spacing().icon_width_inner);
    let gap = stated_or(layout.arrow_gap, ui.spacing().icon_spacing);
    let trailing = layout.trailing == Some(true);
    let line = layout.line;

    let available = ui.available_width();
    let wrap = (available - left - right - arrow - gap).max(0.0);
    // One line cut short at the stated height, as egui's single-line labels are
    // (`epaint/src/text/text_layout_types.rs:707-714`); wrapped where the header grows.
    let mode = match line {
        None => egui::TextWrapMode::Truncate,
        Some(_) => egui::TextWrapMode::Wrap,
    };
    let galley = title.into_galley(ui, Some(mode), wrap, egui::TextStyle::Button);
    // At least the title's width, as egui's own header is at least its text
    // (`egui/src/containers/collapsing_header.rs:516-532`): a title that cannot be cut or
    // wrapped to the width left (a glyph wider than it) still lies across the header, clear of
    // the arrow.
    let width = available.max(galley.size().x + left + right + arrow + gap);
    let stated = ui.spacing().interact_size.y;
    let height = match line {
        None => stated,
        Some(line) => stated
            .max(line + top + bottom)
            .max(galley.size().y + top + bottom),
    };
    let (_, rect) = ui.allocate_space(egui::vec2(width, height));
    let mut response = ui.interact(rect, id, egui::Sense::click());
    // egui's own rule (`egui/src/containers/collapsing_header.rs:542-550`): a given `open`
    // wins over a click.
    let toggle = match open {
        Some(open) => open != state.is_open(),
        None => response.clicked(),
    };
    if toggle {
        state.toggle(ui);
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    let text = galley.text().to_string();
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, enabled, &text));
    // A title cut short shows its whole text under the pointer, as egui's truncated `Label`
    // does (`egui/src/widgets/label.rs:285-294`): its sections and text, the wrapping reset.
    if galley.elided {
        let job = egui::text::LayoutJob {
            sections: galley.job.sections.clone(),
            text: galley.job.text.clone(),
            ..egui::text::LayoutJob::default()
        };
        response = response.on_hover_text(job);
    }
    let (arrow_x, text_x) = if trailing {
        (rect.right() - right - arrow, rect.left() + left)
    } else {
        (rect.left() + left, rect.left() + left + arrow + gap)
    };
    let centre_y = rect.center().y;
    let arrow_box = egui::Rect::from_min_size(
        egui::pos2(arrow_x, centre_y - 0.5 * arrow),
        egui::Vec2::splat(arrow),
    );
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(text_x, centre_y - 0.5 * galley.size().y),
        galley.size(),
    );
    let mut parts = Parts::default();
    parts.push("header", rect);
    parts.push("arrow", arrow_box);
    parts.push("title", title_rect);
    if !ui.is_rect_visible(rect) {
        return (response, parts);
    }
    let visuals = ui.style().interact(&response);
    let painter = ui.painter();
    painter.rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
    let colour = look.arrow_color.unwrap_or(visuals.fg_stroke.color);
    painter.add(egui::Shape::convex_polygon(
        triangle(arrow_box, state.openness(ui.ctx()), trailing),
        colour,
        egui::Stroke::NONE,
    ));
    let text_colour = visuals.text_color();
    painter.galley(title_rect.min, galley, text_colour);
    (response, parts)
}

/// egui's arrow in `rect` (`egui/src/containers/collapsing_header.rs:336-357`): a triangle
/// pointing down, three quarters of the box, turned by the openness -- a quarter turn from
/// the title (right) to down before the title, egui's own, and half a turn from down to up
/// after it.
fn triangle(rect: egui::Rect, openness: f32, trailing: bool) -> Vec<egui::Pos2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let open = openness.clamp(0.0, 1.0);
    let angle = if trailing {
        open * PI
    } else {
        (open - 1.0) * FRAC_PI_2
    };
    let (sin, cos) = angle.sin_cos();
    let c = rect.center();
    let half_w = 0.5 * EGUI_ARROW_SHARE * rect.width();
    let half_h = 0.5 * EGUI_ARROW_SHARE * rect.height();
    [(-half_w, -half_h), (half_w, -half_h), (0.0, half_h)]
        .into_iter()
        .map(|(dx, dy)| egui::pos2(c.x + cos * dx - sin * dy, c.y + sin * dx + cos * dy))
        .collect()
}
