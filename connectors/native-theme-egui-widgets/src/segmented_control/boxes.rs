//! The segments of a theme that states the space between two of them
//! (`segmented_control.segment_gap`): each a box of its own, as kirigami-addons'
//! `SegmentedButton` draws them (kde-more.md K18 to K34).

use std::sync::Arc;

use native_theme_egui::convert::{clamp_length, u8_from_f32_saturating};
use native_theme_egui::egui;
use native_theme_egui::egui::accesskit;
use native_theme_egui::egui::epaint::MarginF32;
use native_theme_egui::native_theme::{
    CornerRadius, Direction, GroupPosition, PartStated, PartStyle,
    ResolvedTheme as NtResolvedTheme, StyleQuery, TextStyle, WidgetState,
};
use native_theme_egui::{Note, disabled_label, focus_by_key, padding_of, register_focus_shape};

use crate::fade::{Faded, own_disabled};
use crate::indicator::{Outline, under_line};
use crate::parts::Parts;
use crate::{drawn_box, keys, layers, motion, reads, scope, text};

use super::{Look, lines, margin_of};

/// What a segment draws in at one state and place, each `None` where the theme states none, or
/// none egui can draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SegmentLook {
    /// `segmented_control.segment`'s fill.
    fill: Option<egui::Color32>,
    /// Its line.
    line: Option<egui::Stroke>,
    /// `segmented_control.label`'s colour.
    label: Option<egui::Color32>,
}

impl SegmentLook {
    /// The look of a segment at `state` in the place `position`.
    pub(crate) fn of(r: &NtResolvedTheme, state: WidgetState, position: GroupPosition) -> Self {
        let query = StyleQuery::new(state).position(position);
        let part = r.segmented_control.segment(query);
        Self {
            fill: reads::fill(&part, FILL, &mut Vec::new()),
            line: line_of(&part),
            label: reads::text_color_of(&r.segmented_control.label(query)),
        }
    }
}

/// The resting segment's fill, where the look of any state is read and nothing is noted.
const FILL: &str = "segmented_control.segment(NONE).fill";

/// A [`Note::Unmapped`] in `unmapped` at each fill a segment is stated as layers that are all
/// gradients, and at its corners where they are stated in a form egui cannot draw corner by
/// corner.
pub(super) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let segment = |state| r.segmented_control.segment(state);
    let off = WidgetState::DISABLED;
    for (state, home) in [
        (WidgetState::NONE, FILL),
        (WidgetState::HOVER, "segmented_control.segment(HOVER).fill"),
        (
            WidgetState::PRESSED,
            "segmented_control.segment(PRESSED).fill",
        ),
        (
            WidgetState::SELECTED,
            "segmented_control.segment(SELECTED).fill",
        ),
        (
            WidgetState::FOCUS_VISIBLE,
            "segmented_control.segment(FOCUS_VISIBLE).fill",
        ),
        (off, "segmented_control.segment(DISABLED).fill"),
        (
            off | WidgetState::SELECTED,
            "segmented_control.segment(DISABLED|SELECTED).fill",
        ),
    ] {
        let _ = reads::fill(&segment(state), home, unmapped);
    }
    let rest = segment(WidgetState::NONE);
    if rest.stated.contains(PartStated::CORNERS) && corners_of(&rest).is_none() {
        unmapped.push(Note::unmapped("segmented_control.segment(NONE).corners"));
    }
}

/// `part`'s line, where it states one of a finite width.
fn line_of(part: &PartStyle) -> Option<egui::Stroke> {
    let width = reads::stroke_width_of(part).and_then(scope::length)?;
    Some(egui::Stroke::new(width, reads::stroke_color_of(part)?))
}

/// `part`'s corners, each its own, where stated so or as one radius.
fn corners_of(part: &PartStyle) -> Option<egui::CornerRadius> {
    match part.corners.radius {
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } if part.stated.contains(PartStated::CORNERS) => Some(egui::CornerRadius {
            nw: u8_from_f32_saturating(top_left),
            ne: u8_from_f32_saturating(top_right),
            sw: u8_from_f32_saturating(bottom_left),
            se: u8_from_f32_saturating(bottom_right),
        }),
        _ => reads::radius_of(part).map(|r| egui::CornerRadius::same(u8_from_f32_saturating(r))),
    }
}

/// The place of segment `i` of `count` in the whole control, wrapped or not.
pub(super) fn position(i: usize, count: usize) -> GroupPosition {
    match (i == 0, i.saturating_add(1) == count) {
        (true, true) => GroupPosition::Single,
        (true, false) => GroupPosition::First,
        (false, true) => GroupPosition::Last,
        (false, false) => GroupPosition::Middle,
    }
}

/// The lengths of one segment's box.
#[derive(Clone, Copy, Debug)]
struct Around {
    /// Its padding and its line on every side, which lies outside the padding (K27).
    room: egui::Vec2,
    /// Its least width and height: `segmented_control.segment(NONE).min_size`, none on an axis
    /// where it is unstated.
    least: egui::Vec2,
}

/// The lengths of a control whose segments are boxes.
pub(super) struct Boxes {
    /// `segmented_control.segment_gap`: negative where two neighbours overlap.
    gap: f32,
    /// Each segment's, by its index.
    around: Vec<Around>,
}

/// Whether the segments of a control are boxes of their own.
pub(crate) fn stated(r: &NtResolvedTheme) -> bool {
    Boxes::of(r, 1).is_some()
}

impl Boxes {
    /// The boxes of `count` segments; `None` where the theme states no space between them, or
    /// not the padding of each, which leaves the control in one frame. A segment the theme
    /// states no line for takes no room for one, and one it states no least width or height
    /// for is as large as its text and padding on that axis: nothing is added where nothing is
    /// stated.
    pub(super) fn of(r: &NtResolvedTheme, count: usize) -> Option<Self> {
        let sc = &r.segmented_control;
        let stated = sc.segment_gap?;
        let gap = scope::length(stated.abs())?.copysign(stated);
        // A least length the theme leaves unstated takes no room, as nothing is drawn there; a
        // stated one egui cannot take leaves the control in one frame.
        let least = |stated: Option<f32>| match stated {
            Some(length) => scope::length(length),
            None => Some(f32::default()),
        };
        let around = |i| {
            let part = sc.segment(StyleQuery::new(WidgetState::NONE).position(position(i, count)));
            // The same for the line: none stated takes no room.
            let line = if part.stated.contains(PartStated::STROKE) {
                scope::length(reads::stroke_width_of(&part)?)?
            } else {
                f32::default()
            };
            let [top, right, bottom, left] = padding_of(&part);
            let [least_width, least_height] = part.min_size;
            let side = |stated: Option<f32>| scope::length(stated?);
            Some(Around {
                room: egui::vec2(
                    side(left)? + side(right)? + line + line,
                    side(top)? + side(bottom)? + line + line,
                ),
                least: egui::vec2(least(least_width)?, least(least_height)?),
            })
        };
        Some(Self {
            gap,
            around: (0..count).map(around).collect::<Option<_>>()?,
        })
    }
}

/// How the boxes are laid: the space between two neighbours of a row, and between two rows; the
/// width a row may take, where they wrap; and whether the first one lies on the right.
struct Laying {
    gap: f32,
    row_gap: f32,
    room: Option<f32>,
    rtl: bool,
}

impl Laying {
    /// The places of boxes `widths` wide and `height` high, from the top left of the room they
    /// take together, and that room's size.
    fn place(&self, widths: &[f32], height: f32) -> (Vec<egui::Rect>, egui::Vec2) {
        let mut rects: Vec<egui::Rect> = Vec::with_capacity(widths.len());
        let mut next = egui::Pos2::ZERO;
        for width in widths {
            let full = self.room.is_some_and(|room| next.x + width > room);
            if full && !rects.is_empty() {
                next = egui::pos2(0.0, clamp_length(next.y + height + self.row_gap));
            }
            let rect = egui::Rect::from_min_size(next, egui::vec2(*width, height));
            // an overlap wider than the segment lays the next one no further back
            next.x = clamp_length((rect.right() + self.gap).max(rect.left()));
            rects.push(rect);
        }
        let size = rects
            .iter()
            .fold(egui::Vec2::ZERO, |size, rect| size.max(rect.max.to_vec2()));
        if self.rtl {
            for rect in &mut rects {
                let left = size.x - rect.right();
                *rect = egui::Rect::from_min_size(egui::pos2(left, rect.top()), rect.size());
            }
        }
        (rects, size)
    }
}

/// One segment of a pass, as it is painted.
struct Segment {
    /// Where it lies, its label in the middle.
    place: egui::Rect,
    /// Its box, the part's margin from the place.
    rect: egui::Rect,
    corners: egui::CornerRadius,
    /// The part at its state.
    part: PartStyle,
    fill: egui::Color32,
    line: egui::Stroke,
    label: egui::Color32,
    galley: Arc<egui::Galley>,
    /// The style its label is laid in.
    text: TextStyle,
    /// Whether it lies above its neighbours, its line whole (K25).
    on_top: bool,
    /// The state it is drawn in.
    state: WidgetState,
    /// The line along its bottom, over its fill ([`lines::below`]).
    foot: Vec<egui::Shape>,
}

/// The segments `labels` in the segmented control's scope `ui`, laid as `boxes` says, faded
/// where `faded` says so; a click on one sets `selected` to its index and marks the answer
/// changed.
pub(super) fn show(
    ui: &mut egui::Ui,
    (r, look): (&NtResolvedTheme, &Look),
    boxes: &Boxes,
    (selected, labels, wrap): (&mut usize, Vec<egui::WidgetText>, bool),
    faded: Option<Faded>,
) -> egui::Response {
    let sc = &r.segmented_control;
    let shown = ui.scope(|ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(accesskit::Role::RadioGroup);
        });
        let count = labels.len();
        let segments: Vec<(String, Arc<egui::Galley>)> = labels
            .into_iter()
            .map(|label| {
                let words = label.text().to_owned();
                let galley = label.into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::FontSelection::Default,
                );
                let galley = text::gapped(galley, Some(&sc.label(WidgetState::NONE)));
                (words, galley)
            })
            .collect();
        let sizes: Vec<egui::Vec2> = segments
            .iter()
            .zip(&boxes.around)
            .map(|((_, galley), around)| {
                let text = galley.size();
                egui::vec2(
                    clamp_length((text.x + around.room.x).max(around.least.x)),
                    clamp_length((text.y + around.room.y).max(around.least.y)),
                )
            })
            .collect();
        let height = sizes.iter().map(|size| size.y).fold(0.0, f32::max);
        let square = sc.segment_at_least_square == Some(true);
        let widths: Vec<f32> = sizes
            .iter()
            .map(|size| if square { size.x.max(height) } else { size.x })
            .collect();

        let enabled = ui.is_enabled();
        let track = sc.track(if enabled {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        });
        let home = "segmented_control.track(NONE).fill";
        let track_fill =
            reads::fill(&track, home, &mut Vec::new()).unwrap_or(egui::Color32::TRANSPARENT);
        let track_line = line_of(&track).unwrap_or(egui::Stroke::NONE);
        let padding = MarginF32::from(margin_of(look.track_padding));
        let around = MarginF32 {
            left: padding.left + track_line.width,
            right: padding.right + track_line.width,
            top: padding.top + track_line.width,
            bottom: padding.bottom + track_line.width,
        };
        let laying = Laying {
            gap: boxes.gap,
            row_gap: ui.spacing().item_spacing.y,
            room: wrap.then(|| ui.available_width() - around.sum().x),
            rtl: r.context.direction == Direction::Rtl,
        };
        let (rects, size) = laying.place(&widths, height);
        let whole = egui::vec2(
            clamp_length(size.x + around.sum().x),
            clamp_length(size.y + around.sum().y),
        );
        let (outer, _) = ui.allocate_exact_size(whole, egui::Sense::hover());
        let origin = egui::vec2(outer.left() + around.left, outer.top() + around.top);

        let mut changed = false;
        let mut parts = Parts::default();
        let mut answers = Vec::with_capacity(count);
        for (i, rect) in rects.iter().enumerate() {
            let rect = rect.translate(origin);
            let id = ui.unique_id().with(("segment", i));
            let sense = keys::sense(keys::passed_by(r));
            let (mut response, held) = keys::add(ui, id, keys::Enter::Presses, |ui, press| {
                (ui.interact(rect, id, sense), press.held)
            });
            keys::focus_at_press(&response, r);
            let _ = keys::click_let_go(&mut response, r, false);
            if response.clicked() && i != *selected {
                *selected = i;
                changed = true;
            }
            parts.push(format!("segment_{i}"), rect);
            answers.push((response, held));
        }
        let off = WidgetState::DISABLED;
        let own_track =
            own_disabled(off, |q| reads::fill(&sc.track(q), home, &mut Vec::new())).is_some();
        let shown = |faded: Option<Faded>, (colour, own)| {
            faded.map_or(colour, |faded| faded.shown((colour, own)))
        };
        let mut drawn = Vec::with_capacity(count);
        for (i, ((response, held), (text, galley))) in answers.into_iter().zip(segments).enumerate()
        {
            let chosen = i == *selected;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, chosen, &text)
            });
            let mut state = state_of(ui, r, &response, held);
            if chosen {
                state |= WidgetState::SELECTED;
            }
            let place = position(i, count);
            let rest = sc.segment(StyleQuery::new(WidgetState::NONE).position(place));
            let part = sc.segment(StyleQuery::new(state).position(place));
            let at = |state: WidgetState| {
                let look = SegmentLook::of(r, state, place);
                let own = if state.contains(WidgetState::SELECTED) {
                    ui.visuals().selection.bg_fill
                } else {
                    egui::Color32::TRANSPARENT
                };
                (
                    look.fill.unwrap_or(own),
                    look.line.unwrap_or(egui::Stroke::NONE),
                )
            };
            let parts_of = (&rest, &part);
            let ((fill, line), _) =
                motion::shown(ui.ctx(), (response.id, None), r, parts_of, state, at);
            let corners = corners_of(&part).unwrap_or_else(|| outer_corners(ui, place, laying.rtl));
            register_focus_shape(ui.ctx(), response.id, response.rect, corners);
            let label = if state.contains(WidgetState::DISABLED) {
                reads::text_color_of(&disabled_label(
                    r,
                    state,
                    ui.visuals().disabled_alpha(),
                    ui.stack().bg_color().blend(track_fill),
                    |q| sc.segment(q.position(place)),
                    |q| sc.label(q.position(place)),
                ))
            } else {
                SegmentLook::of(r, state, place).label
            };
            let label = label.unwrap_or_else(|| {
                let v = ui.visuals();
                if chosen {
                    v.override_text_color.unwrap_or(v.selection.stroke.color)
                } else {
                    v.widgets.inactive.text_color()
                }
            });
            let own = |color: &dyn Fn(SegmentLook) -> Option<egui::Color32>| {
                let own = own_disabled(state, |q| color(SegmentLook::of(r, q, place)));
                faded.is_some() && own.is_some()
            };
            let own_fill = own(&|look| look.fill);
            let on_track = faded.map(|faded| faded.on((track_fill, own_track)));
            let on_segment = on_track.map(|track| track.on((fill, own_fill)));
            let own_line = own(&|look| look.line.map(|line| line.color));
            let own_label = own(&|look| look.label);
            let segment = (response.rect, state, place);
            let foot = lines::below(ui.painter(), r, segment, |color| {
                shown(on_segment, (color, false))
            });
            drawn.push(Segment {
                place: response.rect,
                rect: drawn_box::of(&part, response.rect),
                state,
                foot,
                corners,
                fill: shown(on_track, (fill, own_fill)),
                line: egui::Stroke::new(line.width, shown(on_segment, (line.color, own_line))),
                label: shown(on_segment, (label, own_label)),
                galley,
                text: sc.label(StyleQuery::new(state).position(place)),
                on_top: state.intersects(
                    WidgetState::HOVER
                        | WidgetState::PRESSED
                        | WidgetState::SELECTED
                        | WidgetState::FOCUS_VISIBLE,
                ),
                part,
            });
        }

        let own_line = own_disabled(off, |q| reads::stroke_color_of(&sc.track(q))).is_some();
        let track_line_color = shown(faded, (track_line.color, own_line));
        Outline::Box(outer, ui.visuals().widgets.inactive.corner_radius).paint_part(
            ui.painter(),
            &track,
            Some(shown(faded, (track_fill, own_track))),
            egui::Stroke::new(track_line.width, track_line_color),
            (under_line(&track), None),
        );
        let places: Vec<_> = drawn.iter().map(|s| (s.place, s.state)).collect();
        let on_track = faded.map(|faded| faded.on((track_fill, own_track)));
        let between = lines::between(ui.painter(), r, &places, |color| {
            shown(on_track, (color, false))
        });
        for on_top in [false, true] {
            if on_top {
                ui.painter().extend(between.iter().cloned());
            }
            for segment in drawn.iter().filter(|segment| segment.on_top == on_top) {
                paint(ui, segment, faded.map(|faded| faded.alpha));
            }
        }
        (changed, parts)
    });
    let ((changed, parts), mut response) = (shown.inner, shown.response);
    if changed {
        response.mark_changed();
    }
    parts.store(&response.ctx, response.id);
    response
}

/// The state of the segment answering with `response`, `held` by Space or not.
fn state_of(
    ui: &egui::Ui,
    r: &NtResolvedTheme,
    response: &egui::Response,
    held: bool,
) -> WidgetState {
    if !ui.is_enabled() {
        // egui hovers no disabled widget, and the theme may state its look (K223)
        return if response.contains_pointer() && reads::disabled_control_lights(r) {
            WidgetState::DISABLED | WidgetState::HOVER
        } else {
            WidgetState::DISABLED
        };
    }
    let mut state = WidgetState::NONE;
    if response.hovered() {
        state |= WidgetState::HOVER;
    }
    if response.is_pointer_button_down_on() || held {
        state |= WidgetState::PRESSED;
    }
    if response.has_focus() {
        state |= if focus_by_key(ui.ctx(), response.id) {
            WidgetState::FOCUS_VISIBLE
        } else {
            WidgetState::FOCUSED
        };
    }
    state
}

/// Where the theme states the segments no corners, the scope's on the control's ends and square
/// ones elsewhere.
fn outer_corners(ui: &egui::Ui, place: GroupPosition, rtl: bool) -> egui::CornerRadius {
    let own = ui.visuals().widgets.inactive.corner_radius;
    let (first, last) = match place {
        GroupPosition::First => (true, false),
        GroupPosition::Last => (false, true),
        GroupPosition::Middle => (false, false),
        _ => (true, true),
    };
    let (left, right) = if rtl { (last, first) } else { (first, last) };
    let at = |on: bool, radius: u8| if on { radius } else { 0 };
    egui::CornerRadius {
        nw: at(left, own.nw),
        ne: at(right, own.ne),
        sw: at(left, own.sw),
        se: at(right, own.se),
    }
}

/// Paints `segment`: its shadows, its box and its label in the middle, its shadows faded to
/// `alpha` where the control is faded.
fn paint(ui: &egui::Ui, segment: &Segment, alpha: Option<f32>) {
    let under = under_line(&segment.part);
    let frame = egui::Frame::NONE
        .fill(segment.fill)
        .stroke(segment.line)
        .corner_radius(segment.corners);
    let drawn = layers::Drawn::framed(segment.rect, &frame)
        .filled_to(under, crate::indicator::line_inset(&segment.part))
        .faded(alpha);
    layers::paint_outer(ui, &segment.part, drawn);
    Outline::Box(segment.rect, segment.corners).paint_part(
        ui.painter(),
        &segment.part,
        Some(segment.fill),
        segment.line,
        (under, None),
    );
    layers::paint_inner(ui, &segment.part, drawn);
    ui.painter().extend(segment.foot.iter().cloned());
    let middle = segment.place.center();
    let top = text::centred(ui.ctx(), &segment.galley, middle.y, Some(&segment.text));
    // started at Qt's pen across the segment where the theme states Qt's metrics (K325, K350)
    let left = text::centred_x(ui.ctx(), &segment.galley, segment.place);
    ui.painter().galley(
        egui::pos2(left, top),
        Arc::clone(&segment.galley),
        segment.label,
    );
}
