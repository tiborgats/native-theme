//! `SegmentedControl` (0.8.3 spec, the gpui part, G13): a row of segments,
//! one of them chosen, on gpui-base's headless `Toggle`, in its
//! `ToggleGroup` where the theme states no keys of its own, each segment a
//! [`PartFrame`] that answers the pointer, drawn as `segmented_control`
//! states it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, Orientation, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Style, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{Toggle, ToggleGroup};
use gpui_component::ActiveTheme as _;
use native_theme::{
    CornerRadius, Corners, Direction, GroupPosition, PartStated, PartStyle, ResolvedTheme, Stroke,
    StyleQuery, WidgetState,
};

use super::dim::Dim;
use super::frame::{Fading, FramePointer, Place, Spot};
use super::{
    FrameLook, FrameParts, OwnTrigger, Part, PartBounds, PartFrame, RingHomes, ThemeSource,
    focus_seen,
};
use crate::{
    Mapped, SEGMENT_HEIGHT, SEGMENT_LABEL_SIZE, SEGMENT_PADDING, SegmentedLook,
    segment_position as position,
};
use separator::Separator;

// The line between two segments.
mod separator;

/// One segment of a [`SegmentedControl`]: its label, and whether it can be
/// chosen.
pub struct Segment {
    label: SharedString,
    disabled: bool,
    selector: Option<String>,
}

impl Segment {
    /// A segment labelled `label`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            selector: None,
        }
    }

    /// Whether the segment cannot be chosen: drawn at `DISABLED`, no Tab
    /// stop, and a click on it does nothing.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The selector a test finds the segment by.
    #[must_use]
    pub fn debug_selector(mut self, f: impl FnOnce() -> String) -> Self {
        self.selector = Some(f());
        self
    }
}

impl From<&'static str> for Segment {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}

impl From<SharedString> for Segment {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

impl From<String> for Segment {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// What choosing the segment at an index runs.
type OnChange = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A segmented control: a row of segments, one of them chosen, drawn as the
/// theme's `segmented_control` states it, one of gpui-base's headless
/// `Toggle`s per segment.
///
/// **Keys.** Where the theme states `button.interaction` `QAbstractButton`,
/// every enabled segment is a Tab stop of its own, in index order, as
/// Kirigami Addons' `SegmentedButton` is one button per action; Space
/// chooses the focused segment on its release, as a QQC2 `AbstractButton`
/// acts on the platform's press keys (Space and Select; gpui names no
/// Select), Enter and Return go on to the dialog
/// (`super::checkbox::space_only`), and the arrow keys are not taken.
/// Elsewhere the segments stand in gpui-base's `ToggleGroup`:
/// the control is one Tab stop, the chosen segment or else the first
/// enabled one; Left and Right move the focus to the enabled segment before
/// and after, wrapping at the ends (swapped where
/// `gpui_base::LayoutDirection` is right to left), and Home and End to the
/// first and the last, choosing none; Enter and Space choose the focused
/// one by gpui's click at the key's release, and no press is drawn from a
/// key; under `GtkButton` both choose at the key's press and do nothing on
/// the chosen segment (gnome-rows.md GN-89.26); under `WinUiButton` both hold
/// it down, drawn pressed, until their release, which chooses, another key
/// between the two lifting it; under `NsButton` a press of the pointer gives
/// no focus. A disabled segment, or every segment of a disabled control, is
/// no Tab stop, nor is any where `button.takes_tab` is false.
///
/// **Look.** Each segment is a [`PartFrame`] of
/// `segmented_control.segment` at its state (`SELECTED` for the chosen one,
/// `DISABLED`, `FOCUS_VISIBLE` for a focus that followed a key press, and
/// the pointer's `HOVER` and `PRESSED`) and its position in the row
/// (`First`, `Middle`, `Last`, `Single`): its fill, line, corners, shadows and
/// fade; no line in a track the theme outlines. Its `margin` is paint alone:
/// the box is drawn that far inside the segment's place, outside where
/// negative, and the label and the ring stay. Where the theme states
/// `segmented_control.indicator`'s fill at that state, a line of its size
/// lies over the fill along the segment's foot. Where the theme states no
/// corners there, an end segment's outer corners are concentric with the
/// track ([`SegmentedLook::segment_corners`]).
/// The label is `segmented_control.label` at the segment's state, in its
/// font where gpui can letter it, else gpui-component's `text_sm`
/// ([`SEGMENT_LABEL_SIZE`]); the segment is padded by its stated padding
/// inside its line ([`SEGMENT_PADDING`] on a left or right side left
/// unstated) and at least `segment(NONE).min_size[1]` tall
/// ([`SEGMENT_HEIGHT`] where unstated). A disabled segment's parts, and a
/// disabled control's track and lines too, are each dimmed once by
/// `segmented_control.disabled_opacity` where the theme states no other look
/// for them at `DISABLED`. A disabled segment answers the pointer only where
/// the theme states `button.interaction`, as gpui-component's takes no
/// hover.
///
/// **Row.** Neighbours lie `segment_gap` apart, a negative gap their overlap
/// (KDE: their lines share a column, kde-more.md K19); where it is unstated
/// they adjoin. Where the theme states `separator(NONE).fill`, a line
/// `separator_width` wide parts them, in the middle of a stated gap: the
/// `separator` asked with what both neighbours are together (`SELECTED`,
/// `HOVER`, `PRESSED`, `DISABLED`), in its fill and as high as its
/// `min_size[1]`, in the middle of the segments' height, else as high as
/// they. A hovered, pressed, focused or
/// selected segment is painted after the others, so its line lies on top
/// (K25); in a shared column a click chooses the later segment only. Where
/// the theme's direction is right to left the first segment stands
/// right-most, as the preset rounds `First`'s corners on that side.
///
/// **Track.** The track is drawn only where `track(NONE)` states it: its
/// fill, its line and its corners (gpui-component's `radius_lg` where
/// unstated); its padding is each side it states, an unstated left or right
/// [`SEGMENTED_TRACK_PADDING`](crate::SEGMENTED_TRACK_PADDING) and an unstated top or bottom none.
///
/// **Focus.** A theme whose `segment(FOCUS_VISIBLE)` states its own line and
/// no ring (KDE, K33) draws none; one that states a ring gets the
/// connector's ring round the focused segment.
///
/// **Least width.** Where `segment_at_least_square` is `Some(true)`, a
/// segment is at least as wide as it is high, as Kirigami's
/// (`Layout.minimumWidth: height`, kde-more.md K28)
/// ([`SegmentedLook::least_width`]).
///
/// Without a native theme, or with one the control cannot read, it is
/// gpui-component's segmented `TabBar`.
pub struct SegmentedControl {
    id: ElementId,
    segments: Vec<Segment>,
    selected: usize,
    disabled: bool,
    on_change: Option<OnChange>,
    observer: Option<PartBounds>,
}

impl SegmentedControl {
    /// A segmented control with no segments, the first chosen.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            segments: Vec::new(),
            selected: 0,
            disabled: false,
            on_change: None,
            observer: None,
        }
    }

    /// The segments, in order.
    #[must_use]
    pub fn segments(mut self, segments: impl IntoIterator<Item = impl Into<Segment>>) -> Self {
        self.segments.extend(segments.into_iter().map(Into::into));
        self
    }

    /// The index of the chosen segment.
    #[must_use]
    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    /// Whether the whole control is disabled (kde-more.md K32).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What choosing a segment runs, with its index: a click on it, or Space
    /// while it has the focus. Choosing the chosen segment runs
    /// nothing.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Where the control reports the bounds each segment
    /// ([`Part::Segment`]) and each line between segments
    /// ([`Part::SegmentLine`]) was laid out at ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// gpui-component's segmented `TabBar`, for no native theme.
    fn fallback(self) -> AnyElement {
        let on_change = self.on_change;
        gpui_component::tab::TabBar::new(self.id)
            .segmented()
            .children(self.segments.into_iter().map(|segment| {
                let tab = gpui_component::tab::Tab::new()
                    .label(segment.label)
                    .disabled(segment.disabled || self.disabled);
                match segment.selector {
                    Some(selector) => tab.debug_selector(|| selector),
                    None => tab,
                }
            }))
            .selected_index(self.selected)
            .when_some(on_change, |bar, on_change| {
                bar.on_click(move |ix, window, cx| on_change(ix, window, cx))
            })
            .into_any_element()
    }
}

/// The segment `r` states at `state` and `at` in the row, rounded by `corners`
/// where it states none; `bare`, without its line: the control has one
/// outline, its own.
fn segment_at(
    r: &ResolvedTheme,
    state: WidgetState,
    at: GroupPosition,
    corners: [f32; 4],
    bare: bool,
) -> PartStyle {
    let mut part = r
        .segmented_control
        .segment(StyleQuery::new(state).position(at));
    if bare {
        part.stroke = Stroke::None;
    }
    with_corners(part, corners)
}

/// `part` with `corners` where it states none.
fn with_corners(mut part: PartStyle, corners: [f32; 4]) -> PartStyle {
    if !part.stated.contains(PartStated::CORNERS) {
        let [top_left, top_right, bottom_right, bottom_left] = corners;
        part.corners = Corners {
            radius: CornerRadius::PerCorner {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
            ..Corners::NONE
        };
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// What one segment is drawn from, read from the theme before the keyed
/// state takes the app mutably.
struct Drawn {
    parts: FrameParts,
    /// The looks while Space holds it down ([`FrameParts::held`]).
    held: FrameParts,
    /// The fades the theme states for it, followed in place of the looks'
    /// transition.
    fading: Option<Fading>,
    /// The line along its foot, `segmented_control.indicator`, where the
    /// theme states one.
    foot: Mapped<Option<Spot>>,
    /// The line's width at rest: the segment's padding lies inside it.
    line: f32,
    text: Hsla,
    hover_text: Hsla,
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if ThemeSource::of(cx).is_none() {
            return self.fallback();
        }
        let count = self.segments.len();
        let handles: Vec<gpui::FocusHandle> = (0..count)
            .map(|ix| {
                window
                    .use_keyed_state(format!("{}-segment-{ix}", self.id), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let seen: Vec<Option<bool>> = handles
            .iter()
            .enumerate()
            .map(|(ix, handle)| {
                let focused = handle.is_focused(window);
                focus_seen(
                    format!("{}-segment-{ix}-focus-visible", self.id),
                    focused,
                    window,
                    cx,
                )
            })
            .collect();
        let fades: Vec<super::ring_fade::RingFade> = (0..count)
            .map(|ix| {
                let id = format!("{}-segment-{ix}-focus-ring", self.id);
                super::ring_fade::RingFade::of(id, window, cx)
            })
            .collect();
        let states: Vec<WidgetState> = self
            .segments
            .iter()
            .enumerate()
            .map(|(ix, segment)| {
                let mut state = WidgetState::NONE;
                if ix == self.selected {
                    state |= WidgetState::SELECTED;
                }
                if segment.disabled || self.disabled {
                    state |= WidgetState::DISABLED;
                }
                if seen.get(ix).copied().flatten() == Some(true) {
                    state |= WidgetState::FOCUS_VISIBLE;
                }
                state
            })
            .collect();
        // Each segment's Space hold, and whether it is drawn pressed: a
        // segment acts at Space's release and is held down until it, as
        // kirigami-addons' segments, QQC2 `AbstractButton`s, are (all-lanes
        // items 1 and 8), where the theme states `button.interaction`.
        let qt = super::button::qbutton(cx);
        let gtk = super::button::gtk_button(cx);
        // A segment answers as a toggle button, which Enter presses in WinUI.
        let holder = super::button::Holder::of(true, cx);
        let winui = super::button::winui_button(cx);
        let by_tab = super::button::no_press_focus(cx);
        let takes_tab = super::interaction::takes_tab(cx);
        if gtk || winui {
            super::keys::claim(cx);
        }
        let holds: Vec<_> = handles
            .iter()
            .zip(&states)
            .enumerate()
            .map(|(ix, (handle, state))| {
                super::button::space_hold(
                    format!("{}-segment-{ix}-space", self.id),
                    handle.is_focused(window),
                    !state.contains(WidgetState::DISABLED),
                    window,
                    cx,
                )
            })
            .collect();
        // Read again: the keyed handles took `cx` mutably.
        let Some(theme) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let ThemeSource::Next(r) = theme;
        let t = cx.theme();
        let look = SegmentedLook::of(r);
        let dim = Dim::by(r, r.segmented_control.disabled_opacity);
        let whole = if self.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let font = theme.label_font(
            |r| r.segmented_control.label(WidgetState::NONE),
            "segmented_control.label(NONE)",
        );
        let rtl = r.context.direction == Direction::Rtl;
        let rem = t.font_size;
        let radius = look
            .radius
            .map_or(t.radius_lg, |radius| px(radius.max(0.0)));
        let drawn: Vec<Drawn> = states
            .iter()
            .enumerate()
            .map(|(ix, &state)| {
                let corners = look.segment_corners(f32::from(radius), ix, count, rem);
                let at = position(ix, count);
                let bare = look.frame.is_some_and(|(_, width)| width > 0.0);
                let stated = |s: WidgetState| segment_at(r, s, at, corners, bare);
                let part = |s: WidgetState| dim.part(s, stated);
                let down = holds.get(ix).is_some_and(|(_, held)| *held);
                let now = if down {
                    state | WidgetState::PRESSED
                } else {
                    state
                };
                let fading = Fading::of(r, now, move |r, s| {
                    dim.part(s, |s| segment_at(r, s, at, corners, bare))
                });
                let fading = if state.contains(WidgetState::DISABLED) && !qt {
                    fading.and_then(Fading::inert)
                } else {
                    fading
                };
                let own_text = |s: WidgetState| {
                    if s.contains(WidgetState::SELECTED) {
                        look.selected_text.unwrap_or(t.tab_active_foreground)
                    } else {
                        look.text.unwrap_or(t.tab_foreground)
                    }
                };
                let track = dim.part(whole, |s| r.segmented_control.track(s));
                let track = super::dim::ground_of(r, [track]);
                let dimmed = |s: WidgetState| dim.on(s, track, stated);
                let label = |s: WidgetState| dimmed(s).text(s, |s| r.segmented_control.label(s));
                // Under Qt's buttons a disabled segment answers the pointer
                // as they do; elsewhere not, as gpui-component's disabled tab.
                let parts = if state.contains(WidgetState::DISABLED) && !qt {
                    FrameParts::inert(state, false, part)
                } else {
                    FrameParts::of(state, part)
                };
                let held = FrameParts::held(state, part);
                let foot = |s: WidgetState| {
                    dim.part(s, |s| {
                        r.segmented_control
                            .indicator(StyleQuery::new(s).position(at))
                    })
                };
                let foot = if state.contains(WidgetState::DISABLED) && !qt {
                    FrameParts::inert(state, false, foot)
                } else if down {
                    FrameParts::held(state, foot)
                } else {
                    FrameParts::of(state, foot)
                };
                let foot = Spot::of(&foot, "segmented_control.indicator", Place::Foot);
                let line = crate::stroke_width_of(&parts.rest).unwrap_or_default();
                let own_label = |own: Hsla| dimmed(state).own_label(state, own);
                let text =
                    crate::text_color_of(&label(state)).unwrap_or(own_label(own_text(state)));
                let hover_text = crate::state_text_color_of(&label(state | WidgetState::HOVER))
                    .unwrap_or(own_label(
                        look.hover_text.unwrap_or(t.tab_active_foreground),
                    ));
                Drawn {
                    parts,
                    held,
                    fading,
                    foot,
                    line,
                    text,
                    hover_text,
                }
            })
            .collect();
        let rings: Vec<Option<super::FocusRing>> = states
            .iter()
            .enumerate()
            .map(|(ix, &state)| {
                let by_key = seen.get(ix).copied().flatten()?;
                let at = position(ix, count);
                let kept = state & (WidgetState::SELECTED | WidgetState::DISABLED);
                theme.ring_at(
                    by_key,
                    OwnTrigger::KeyboardOnly,
                    (kept, dim),
                    move |r, state| {
                        r.segmented_control
                            .segment(StyleQuery::new(state).position(at))
                    },
                    SEGMENT_RING,
                )
            })
            .zip(&fades)
            .map(|(ring, fade)| fade.drawn(ring, window, cx))
            .collect();
        let frames: Vec<Mapped<PartFrame>> = drawn
            .iter()
            .enumerate()
            .map(|(ix, d)| {
                let id = ("native-segment-frame", ix);
                let home = "segmented_control.segment";
                match holds.get(ix) {
                    Some((_, true)) => PartFrame::answering(id, &d.held, home),
                    _ => PartFrame::answering(id, &d.parts, home),
                }
                .and_then(PartFrame::off_its_place)
                .map(|frame| frame.fading(d.fading.clone()))
            })
            .collect();
        let track = with_corners(
            dim.part(whole, |s| r.segmented_control.track(s)),
            [f32::from(radius); 4],
        );
        let Ok(track) = PartFrame::new(&track, "segmented_control.track(NONE)") else {
            return self.fallback();
        };
        if frames.iter().any(Result::is_err) || drawn.iter().any(|d| d.foot.is_err()) {
            return self.fallback();
        }
        let separator = look.separator_line().map(|(_, width)| width);
        let pointers: Vec<FramePointer> = states.iter().map(|_| FramePointer::default()).collect();
        // What the segment at an index brings to the lines beside it: its
        // states, a held one pressed, and its pointer where it answers it.
        let beside = |ix: usize| {
            let state = states.get(ix).copied().unwrap_or(WidgetState::NONE);
            let held = holds.get(ix).is_some_and(|(_, held)| *held);
            let held = if held {
                WidgetState::PRESSED
            } else {
                WidgetState::NONE
            };
            let disabled = state.contains(WidgetState::DISABLED);
            let state = state & (WidgetState::SELECTED | WidgetState::DISABLED);
            let pointer = pointers.get(ix).filter(|_| !disabled || qt).cloned();
            (state | held, pointer)
        };
        let line_before = |ix: usize| -> Option<Separator> {
            let width = separator.filter(|_| ix > 0)?;
            let (one, other) = (beside(ix.saturating_sub(1)).0, beside(ix).0);
            let off = self.disabled.then_some(dim);
            Some(Separator::of(r, one | other, off, width, look.gap))
        };
        let lines: Vec<Option<Separator>> = (0..count).map(line_before).collect();
        let segment_height = look
            .segment_height
            .map_or(SEGMENT_HEIGHT.to_pixels(rem), px);
        let [pad_top, pad_right, pad_bottom, pad_left] = look.padding;
        let side = SEGMENT_PADDING.to_pixels(rem);
        let line_box = look.label_line_box(r.typography.line_height_multiplier, window);
        let observer = self.observer.clone();
        let on_change = self.on_change.clone();
        let mut row = SegmentRow::new(rtl);
        for (ix, (((((segment, frame), d), handle), ring), line)) in self
            .segments
            .into_iter()
            .zip(frames)
            .zip(drawn)
            .zip(handles)
            .zip(rings)
            .zip(lines)
            .enumerate()
        {
            let Ok(frame) = frame else {
                continue;
            };
            let state = states.get(ix).copied().unwrap_or(WidgetState::NONE);
            let disabled = state.contains(WidgetState::DISABLED);
            if let Some(line) = line {
                let told = observer.clone().filter(|_| look.gap.is_none());
                let told = told.map(|observer| (Part::SegmentLine(ix), observer));
                let neighbours = [beside(ix.saturating_sub(1)).1, beside(ix).1];
                // Over both neighbours where it has no room of its own
                // between them.
                let layer = if line.lies_over() {
                    RowLayer::Line
                } else {
                    RowLayer::Rest
                };
                row.push(line.draw(neighbours, rtl, told), None, layer);
            }
            let pointer = pointers.get(ix).cloned().unwrap_or_default();
            let inset = |stated: Option<f32>, unstated: Pixels| {
                px(stated.unwrap_or(f32::from(unstated)) + d.line)
            };
            let label = match &font {
                Some(font) => font.text(),
                None => div().text_size(SEGMENT_LABEL_SIZE.to_pixels(window.rem_size())),
            }
            .debug_selector(move || format!("native-segment-label-{ix}"))
            .child(super::paragraph::paragraph(
                segment.label.clone(),
                font.as_ref().and_then(|font| font.line_gap),
            ));
            let frame = frame
                .sharing(&pointer)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .min_h(segment_height)
                .when_some(look.least_width(line_box, d.line, rem), |frame, least| {
                    frame.min_w(px(least))
                })
                .pt(inset(pad_top, px(0.)))
                .pb(inset(pad_bottom, px(0.)))
                .pl(inset(pad_left, side))
                .pr(inset(pad_right, side))
                .children(
                    d.foot
                        .ok()
                        .flatten()
                        .map(|foot| foot.sharing(&pointer).over()),
                )
                .child(label)
                .when_some(observer.as_ref(), |frame, observer| {
                    let edge = if rtl {
                        div().absolute().top_0().bottom_0().right_0().w_0()
                    } else {
                        div().absolute().top_0().bottom_0().left_0().w_0()
                    };
                    frame
                        .child(super::part_bounds(Part::Segment(ix), observer, px(0.)))
                        .when(
                            separator.is_none() && look.gap.is_none() && ix > 0,
                            |frame| {
                                frame.child(edge.child(super::part_bounds(
                                    Part::SegmentLine(ix),
                                    observer,
                                    px(0.),
                                )))
                            },
                        )
                });
            let on_change = on_change.clone();
            if qt && (!disabled || handle.is_focused(window)) {
                row.stop(&handle, !disabled && takes_tab);
            }
            let toggle = super::checkbox::space_only(Toggle::new(("native-segment", ix)), qt);
            let toggle = match holds.get(ix).zip(holder) {
                Some(((hold, _), holder)) if !disabled => {
                    super::button::held_row(toggle, holder, hold, &handle)
                }
                _ => toggle,
            }
            .when(winui && !disabled, |toggle| {
                toggle.key_context(super::keys::LINK)
            })
            .when(by_tab, |toggle| {
                toggle.on_any_mouse_down(|_, window, _| window.prevent_default())
            });
            // GNOME's keys act at their press, on the chosen one nothing
            // (gnome-rows.md GN-89.26).
            let by_key = on_change.clone().filter(|_| ix != self.selected);
            let toggle = if gtk && !disabled {
                super::button::acts_at_press(
                    toggle.key_context(super::keys::LINK),
                    &handle,
                    move |_, window, cx| {
                        if let Some(on_change) = &by_key {
                            on_change(&ix, window, cx);
                        }
                    },
                )
            } else {
                toggle
            }
            .track_focus(&handle)
            .tab_stop(!qt && takes_tab)
            .pressed(ix == self.selected)
            .disabled(disabled)
            .accessibility_label(segment.label)
            .flex_none()
            .text_color(d.text)
            .when(!disabled, |toggle| {
                let hover = d.hover_text;
                toggle.hover(move |style| style.text_color(hover))
            })
            .block_mouse_except_scroll()
            .when_some(look.gap.filter(|_| ix > 0), |toggle, gap| {
                if rtl {
                    toggle.mr(px(gap))
                } else {
                    toggle.ml(px(gap))
                }
            })
            .when_some(segment.selector, |toggle, selector| {
                toggle.debug_selector(|| selector)
            })
            .when_some(on_change, |toggle, on_change| {
                toggle.on_change(move |chosen, _, window, cx| {
                    if chosen {
                        on_change(&ix, window, cx);
                    }
                })
            })
            .child(match ring {
                Some(ring) => ring.draw(frame, window),
                None => frame,
            });
            // A ring on its way out stays over the neighbours it reaches.
            let lifted = ring.is_some()
                || state.intersects(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
            let layer = if lifted {
                RowLayer::Lifted
            } else {
                RowLayer::Rest
            };
            row.push(toggle.into_any_element(), Some(pointer), layer);
        }
        let [track_top, track_right, track_bottom, track_left] = look.drawn_track_padding(rem);
        let line = look.frame.map_or(px(0.), |(_, width)| px(width.max(0.0)));
        let outside = px(-f32::from(line));
        let track = track
            .absolute()
            .top(outside)
            .right(outside)
            .bottom(outside)
            .left(outside);
        let padding = [track_top, track_right, track_bottom, track_left].map(px);
        // A `ToggleGroup` is one Tab stop and takes the arrow keys; under
        // Qt's buttons each segment has a stop of its own
        // ([`SegmentRow::stop`]).
        if qt {
            let group = div()
                .id(self.id)
                .role(Role::Toolbar)
                .aria_orientation(Orientation::Horizontal);
            in_track(group, padding, line, track, row)
        } else {
            in_track(ToggleGroup::new(self.id), padding, line, track, row)
        }
    }
}

/// `row` in `group`, the control's root, inside `padding` (top, right,
/// bottom, left) and the track's `line`, over the `track` itself.
fn in_track<E>(
    group: E,
    padding: [Pixels; 4],
    line: Pixels,
    track: PartFrame,
    row: SegmentRow,
) -> AnyElement
where
    E: InteractiveElement + ParentElement + Styled + IntoElement,
{
    let [top, right, bottom, left] = padding;
    group
        .relative()
        .flex()
        .flex_none()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        // The line's room; the frame under the segments draws it.
        .border(line)
        .border_color(gpui::transparent_black())
        .child(track)
        .debug_selector(|| "native-segmented".into())
        .child(row)
        .into_any_element()
}

/// The homes of a segment's own ring, `segmented_control.segment`.
const SEGMENT_RING: RingHomes = RingHomes {
    kind: "segmented_control.segment(FOCUSED).focus.kind",
    stroke: "segmented_control.segment(FOCUSED).focus.stroke.color",
    inner_stroke: "segmented_control.segment(FOCUSED).focus.inner_stroke.color",
    corners: "segmented_control.segment(FOCUSED).focus.corners",
    offset: "segmented_control.segment(FOCUSED).focus.offset",
};

/// The row of a [`SegmentedControl`]: its segments and lines laid out once
/// as a flex row (reversed right to left), each laid out and given its
/// hitboxes in index order, so in a shared column the later segment takes
/// the pointer; painted in a pass a [`RowLayer`], the segments that show no
/// highlight first, then those hovered, pressed, focused or selected, in
/// index order (kde-more.md K25), then the lines that lie over segments.
struct SegmentRow {
    rtl: bool,
    items: Vec<(AnyElement, Option<FramePointer>, RowLayer)>,
    /// The segments' Tab stops, in index order ([`SegmentRow::stop`]): the
    /// segment's handle and whether Tab stops at it.
    stops: Vec<(gpui::FocusHandle, bool)>,
    /// The boxes of [`Self::stops`], made once the segments are laid out.
    stop_boxes: Vec<AnyElement>,
}

/// What an item of a [`SegmentRow`] is painted with, the lowest first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowLayer {
    /// The segments that show no highlight, and the lines between segments.
    Rest,
    /// The segments that show one.
    Lifted,
    /// The lines that reach over the segments beside them, a chosen one's
    /// fill too, whichever side of it they stand on.
    Line,
}

impl SegmentRow {
    fn new(rtl: bool) -> Self {
        Self {
            rtl,
            items: Vec::new(),
            stops: Vec::new(),
            stop_boxes: Vec::new(),
        }
    }

    /// The Tab stop of the next segment, which has `handle`, one that Tab
    /// stops at where `reached`. gpui orders the stops of one tab index as
    /// they are painted, which the row does by layer, and puts those of a tab
    /// group or of a higher index after every other one of the page
    /// (`tab_stop.rs`, `TabStopNode`). So each segment's stop is a box of no
    /// size, painted in index order after all segments: of two places that
    /// have one handle the last painted is the handle's. Whether Tab stops at
    /// a handle is kept with the handle, not with the place, and GPUI Fast
    /// reads it there as it paints; gpui-base's `Toggle` takes it off as it
    /// is laid out. So the boxes are made after that.
    fn stop(&mut self, handle: &gpui::FocusHandle, reached: bool) {
        self.stops.push((handle.clone(), reached));
    }

    fn stop_box((handle, reached): &(gpui::FocusHandle, bool)) -> AnyElement {
        let handle = handle.clone().tab_index(0).tab_stop(*reached);
        div()
            .absolute()
            .size_0()
            .track_focus(&handle)
            .into_any_element()
    }

    /// `element`, a segment where `pointer` is its frame's slot, painted
    /// with `layer`, or as one that shows a highlight while the pointer
    /// gives it one.
    fn push(&mut self, element: AnyElement, pointer: Option<FramePointer>, layer: RowLayer) {
        self.items.push((element, pointer, layer));
    }
}

impl Element for SegmentRow {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut children: Vec<LayoutId> = self
            .items
            .iter_mut()
            .map(|(element, ..)| element.request_layout(window, cx))
            .collect();
        self.stop_boxes = self.stops.iter().map(Self::stop_box).collect();
        for stop in &mut self.stop_boxes {
            children.push(stop.request_layout(window, cx));
        }
        let mut style = Style {
            display: gpui::Display::Flex,
            flex_direction: if self.rtl {
                gpui::FlexDirection::RowReverse
            } else {
                gpui::FlexDirection::Row
            },
            align_items: Some(gpui::AlignItems::Stretch),
            ..Style::default()
        };
        style.flex_shrink = 0.;
        (window.request_layout(style, children, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        // First, so that the keys of a handle go to its segment, the last
        // element laid out with it.
        for stop in &mut self.stop_boxes {
            stop.prepaint(window, cx);
        }
        for (element, ..) in &mut self.items {
            element.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layers: Vec<RowLayer> = self
            .items
            .iter()
            .map(|(_, pointer, layer)| {
                let pointed = pointer
                    .as_ref()
                    .is_some_and(|p| p.look(window) != FrameLook::Rest);
                if pointed { RowLayer::Lifted } else { *layer }
            })
            .collect();
        for pass in [RowLayer::Rest, RowLayer::Lifted, RowLayer::Line] {
            for ((element, ..), &layer) in self.items.iter_mut().zip(&layers) {
                if layer == pass {
                    element.paint(window, cx);
                }
            }
        }
        for stop in &mut self.stop_boxes {
            stop.paint(window, cx);
        }
    }
}
