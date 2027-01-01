//! [`Segmented`]: the platform's segmented control, a row of segments of
//! which one is chosen, each segment a Tab stop of its own.

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Clipboard, Color, Element, Event, Length, Padding, Rectangle, Shell, Size, Theme,
    Widget, keyboard, mouse, touch, window,
};
use iced_widget::button::{self, Status};
use iced_widget::container;
use native_theme::{Direction, GroupPosition, ResolvedTheme, StyleQuery, WidgetState};

use super::button::is_gtk_key;
use super::checkbox::is_click_key;
use super::text_field::{state_mut, state_of};
use crate::focus_ring::{Focus, RingLook, rings_stay};
use crate::opacity::ink;
use crate::paint::{Look, PenAt, paint_part, pen_drawn};
use crate::toolkit::styles::SegmentPosition;
use crate::{LineAlign, Mapped, RingHomes, part_ring_look, text_color_of};

/// A style function of a segment drawn as today's control draws it.
type SegmentStyle<'a> = Box<dyn Fn(&Theme, Status) -> button::Style + 'a>;

/// A style function of the track or a separator of today's control.
type BoxStyle<'a> = Box<dyn Fn(&Theme) -> container::Style + 'a>;

/// The positions a segment is asked at, in the order of a look's tables.
pub(crate) const POSITIONS: [GroupPosition; 4] = [
    GroupPosition::Single,
    GroupPosition::First,
    GroupPosition::Middle,
    GroupPosition::Last,
];

/// The pointer's states a segment is asked in: at rest, hovered, pressed.
const POINTER: [WidgetState; 3] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

/// The focus's states a segment is asked in: none, the focus a pointer
/// gave, the focus a key gave.
const FOCUS: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// How many states a position's table holds: unselected and selected, each
/// in every pointer's and focus's state, then disabled, unselected and
/// selected.
pub(crate) const STATES: usize = 2 * POINTER.len() * FOCUS.len() + 2;

/// The flags a highlighted segment holds: it is drawn after the others,
/// so that its line lies whole over its neighbours' (K25).
const HIGHLIGHTED: WidgetState = WidgetState::HOVER
    .union(WidgetState::PRESSED)
    .union(WidgetState::SELECTED)
    .union(WidgetState::FOCUS_VISIBLE);

/// Every state of a position's table, in order, its flags and its name:
/// unselected, then selected, each in every pointer's state and in every
/// focus's state; then disabled, unselected and selected.
fn table_states() -> Vec<(WidgetState, String)> {
    let mut states = Vec::with_capacity(STATES);
    for (selected, chosen) in [
        (WidgetState::NONE, ""),
        (WidgetState::SELECTED, "selected, "),
    ] {
        for (pointer, pointer_name) in POINTER.into_iter().zip(["rest", "hovered", "pressed"]) {
            for (focus, focus_name) in FOCUS.into_iter().zip(["", ", focused", ", focused by key"])
            {
                states.push((
                    selected | pointer | focus,
                    format!("{chosen}{pointer_name}{focus_name}"),
                ));
            }
        }
    }
    states.push((WidgetState::DISABLED, "disabled".to_owned()));
    states.push((
        WidgetState::DISABLED | WidgetState::SELECTED,
        "disabled, selected".to_owned(),
    ));
    states
}

/// The state of index `i` in a position's table, its flags, and its name.
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn state_of_index(i: usize) -> Option<(WidgetState, String)> {
    table_states().into_iter().nth(i)
}

/// The index in a position's table of the state `flags`, as the control
/// sets them ([`Segmented::flags`]).
fn index_of(flags: WidgetState) -> Option<usize> {
    const ENABLED: usize = 2 * POINTER.len() * FOCUS.len();
    let selected = flags & WidgetState::SELECTED;
    let chosen = usize::from(!selected.is_empty());
    if flags.contains(WidgetState::DISABLED) {
        return (flags == WidgetState::DISABLED | selected)
            .then(|| ENABLED.checked_add(chosen))
            .flatten();
    }
    let pointer = flags & (WidgetState::HOVER | WidgetState::PRESSED);
    let focus = flags & (WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE);
    if flags != selected | pointer | focus {
        return None;
    }
    let p = POINTER.iter().position(|f| *f == pointer)?;
    let f = FOCUS.iter().position(|f| *f == focus)?;
    chosen
        .checked_mul(POINTER.len())?
        .checked_add(p)?
        .checked_mul(FOCUS.len())?
        .checked_add(f)
}

/// What a segment draws in one state: its part and its label's colour,
/// where the label's style states one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SegmentLook {
    pub(crate) look: Look,
    pub(crate) label: Option<Color>,
}

/// The segments a theme that states `segment_gap` draws on their own, with
/// no track and no separator: each its part in each state, by position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OwnSegments {
    /// `segmented_control.segment_gap`: the space between neighbours,
    /// negative where they overlap.
    pub(crate) gap: f32,
    /// By [`POSITIONS`], each in the order of [`table_states`].
    pub(crate) states: [Vec<SegmentLook>; 4],
}

/// The track round the segments of a theme that states no `segment_gap`,
/// as today's control lays it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Track {
    /// The track's padding round the segments inside its outline.
    pub(crate) frame: Padding,
    /// `segmented_control.separator_width`: the line between neighbours.
    pub(crate) separator: f32,
}

/// What a [`Segmented`] reads of the theme, once ([`segmented_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SegmentedLook {
    /// The segments on their own where the theme states a gap; else
    /// `None`, and the control is today's: a track, separators and the
    /// segments `styles::segment` draws.
    pub(crate) own: Option<OwnSegments>,
    /// Where `own` is `None`, the track.
    pub(crate) track: Track,
    /// A segment's padding round its label.
    pub(crate) padding: Padding,
    /// A segment's least width and height, where stated.
    pub(crate) min: [Option<f32>; 2],
    /// `segmented_control.segment_at_least_square` is `Some(true)`.
    pub(crate) square: bool,
    /// By [`POSITIONS`], the ring for a focus a pointer gave and for one a
    /// key gave.
    pub(crate) rings: [(Option<RingLook>, Option<RingLook>); 4],
    /// The context's direction is right to left: the first segment stands
    /// right-most.
    pub(crate) rtl: bool,
    /// `typography.font_whole_pixels` where the theme measures as Qt does
    /// ([`super::drop_down::bounding::whole_pixels`]): a label is as wide
    /// as its advance rounded up to a whole pixel, as Qt's font metrics give
    /// it (K180), so
    /// every segment's edges fall on whole pixels.
    pub(crate) whole_pixels: bool,
    /// Whether the theme states `button.interaction` `QAbstractButton`: a
    /// segment is chosen at the pointer's release over the one pressed,
    /// Space and Select choose the focused one at the key's release and a
    /// press gives it the focus (K177); else, a control iced lacks, a left
    /// press chooses at once and no key does (`native_theme`'s
    /// `ButtonWidget::interaction`).
    pub(crate) qt: bool,
    /// Whether it states `GtkButton`: the pointer as Qt's, Space and Return
    /// choosing the focused segment at the key's press, and Right and Left
    /// moving the focus alone (gnome-rows.md GN-89.25, GN-89.26).
    pub(crate) gtk: bool,
}

/// The [`SegmentedLook`] of `r`: where `segmented_control.segment_gap` is
/// stated, every segment's part and label at each position and state
/// ([`Look::of`]), a disabled one faded by `disabled_opacity` over the
/// window where that is below 1, its part and its label each where the
/// theme states it as enabled; else today's track, its padding inside its
/// outline and the separators' width. The segment's padding is its stated
/// sides, plus its line where the segments draw their own, iced's button
/// padding where unstated; the ring of `segmented_control.segment` at
/// `FOCUSED` and at `FOCUS_VISIBLE` ([`part_ring_look`]).
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part, a ring or the window
/// fill a fade needs in a form iced cannot draw.
pub(crate) fn segmented_look(r: &ResolvedTheme) -> Mapped<SegmentedLook> {
    let sc = &r.segmented_control;
    let rest = sc.segment(WidgetState::NONE);
    let default = button::DEFAULT_PADDING;
    let own = match sc.segment_gap {
        Some(gap) => {
            let opacity = sc.disabled_opacity.filter(|o| o.is_finite() && *o < 1.0);
            let backdrop = match opacity {
                Some(_) => Some(crate::to_color(crate::mapping::stated(
                    r.colors.window.background,
                    "colors.window.background",
                )?)),
                None => None,
            };
            let table = |position: GroupPosition| -> Mapped<Vec<SegmentLook>> {
                table_states()
                    .into_iter()
                    .map(|(flags, _)| {
                        let at = |flags| StyleQuery::new(flags).position(position);
                        let segment = |flags| {
                            let home = "segmented_control.segment(..)";
                            Look::of(&sc.segment(at(flags)), home, None)
                        };
                        let ink = |flags| text_color_of(&sc.label(at(flags)));
                        let (mut look, mut label) = (segment(flags)?, ink(flags));
                        if flags.contains(WidgetState::DISABLED)
                            && let (Some(opacity), Some(backdrop)) = (opacity, backdrop)
                        {
                            let enabled = flags.difference(WidgetState::DISABLED);
                            let rest = segment(enabled)?;
                            let under = look.fill().map_or(backdrop, |fill| {
                                crate::toolkit::styles::composite_over(fill, backdrop)
                            });
                            let ground = if look == rest { backdrop } else { under };
                            if label == ink(enabled) {
                                label = label.map(|color| {
                                    crate::toolkit::styles::faded_as_one(
                                        ground, under, color, opacity,
                                    )
                                });
                            }
                            look = look.dimmed_over(&rest, backdrop, opacity);
                        }
                        Ok(SegmentLook { look, label })
                    })
                    .collect()
            };
            Some(OwnSegments {
                gap,
                states: [
                    table(GroupPosition::Single)?,
                    table(GroupPosition::First)?,
                    table(GroupPosition::Middle)?,
                    table(GroupPosition::Last)?,
                ],
            })
        }
        None => None,
    };
    let padding = if own.is_some() {
        crate::mapping::padding_inside(&rest, default)
    } else {
        crate::padding_with(&rest, 0.0, default)
    };
    let track = sc.track(WidgetState::NONE);
    let line = crate::stroke_width_of(&track).unwrap_or(Padding::ZERO.top);
    let frame = crate::padding_with(&track, line, Padding::new(line));
    let ring = |position: GroupPosition, flags: WidgetState| {
        part_ring_look(
            r,
            &sc.segment(StyleQuery::new(flags).position(position)),
            RingHomes::SEGMENT,
            0.0,
        )
    };
    let rings = |position: GroupPosition| -> Mapped<(Option<RingLook>, Option<RingLook>)> {
        Ok((
            ring(position, WidgetState::FOCUSED)?,
            ring(position, WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)?,
        ))
    };
    Ok(SegmentedLook {
        own,
        track: Track {
            frame,
            separator: sc.separator_width,
        },
        padding,
        min: rest.min_size,
        square: sc.segment_at_least_square == Some(true),
        rings: [
            rings(GroupPosition::Single)?,
            rings(GroupPosition::First)?,
            rings(GroupPosition::Middle)?,
            rings(GroupPosition::Last)?,
        ],
        rtl: r.context.direction == Direction::Rtl,
        whole_pixels: super::drop_down::bounding::whole_pixels(r),
        qt: super::button::states_qt_buttons(r),
        gtk: super::button::states_gtk_buttons(r),
    })
}

/// The position of segment `index` of `count`.
fn position_of(index: usize, count: usize) -> GroupPosition {
    match (index == 0, index.saturating_add(1) >= count) {
        (true, true) => GroupPosition::Single,
        (true, false) => GroupPosition::First,
        (false, true) => GroupPosition::Last,
        (false, false) => GroupPosition::Middle,
    }
}

/// The index of `position` in [`POSITIONS`].
fn position_index(position: GroupPosition) -> usize {
    POSITIONS
        .iter()
        .position(|p| *p == position)
        .unwrap_or_default()
}

/// `value`, at least `min` where stated.
fn floored(value: f32, min: Option<f32>) -> f32 {
    min.map_or(value, |min| value.max(min))
}

/// Today's track in `style` on `bounds`, the control's box, its shadow
/// `spread` ([`track_spread`]), drawn by the painter as a part of the
/// widget, on its device span below scale 1.
fn paint_track<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    style: &container::Style,
    spread: Option<f32>,
) {
    crate::scale::with_widget(bounds, || {
        paint_part(renderer, bounds, &track_look(style, spread));
    });
}

/// The spread of the first outer layer of `segmented_control.track`'s
/// shadows, the layer [`crate::styles::segmented_control`] gives as iced's
/// `Shadow`; `None` where the theme states no such layer.
fn track_spread(r: &ResolvedTheme) -> Option<f32> {
    let track = r.segmented_control.track(WidgetState::NONE);
    track
        .shadows
        .as_deref()
        .filter(|_| track.stated.contains(native_theme::PartStated::SHADOWS))
        .and_then(|layers| layers.iter().find(|layer| !layer.inset))
        .map(|layer| layer.spread)
}

/// Today's track as the painter draws it: the fill, the border inside the
/// bounds, as iced's container lays them, and the shadow the style gives
/// (the theme's outer layer, `mapping::styles`'s `shadow`), where it shows
/// and its layer's `spread`, which iced's `Shadow` does not hold, is known.
fn track_look(style: &container::Style, spread: Option<f32>) -> Look {
    let shadow = style.shadow;
    let shadows: Arc<[native_theme::ShadowLayer]> = match spread {
        Some(spread) if shadow.color.a > 0.0 => Arc::from([native_theme::ShadowLayer {
            offset_x: shadow.offset.x,
            offset_y: shadow.offset.y,
            blur: shadow.blur_radius,
            spread,
            color: native_theme::Color::new(
                shadow.color.r,
                shadow.color.g,
                shadow.color.b,
                shadow.color.a,
            ),
            inset: false,
        }]),
        _ => Arc::from([]),
    };
    Look::of_style(style.background, style.border, shadows, LineAlign::Inside)
}

/// The platform's segmented control: `labels` side by side, the one at
/// `selected` chosen (none where it is past the last), each segment a Tab
/// stop, as kirigami-addons' `SegmentedButton` is a row of buttons.
///
/// A press on a segment, and Space or Select on a focused one at the key's
/// release, publish `on_select` with its index; Enter and Return go on to
/// the dialog's default button, and the arrow keys change nothing. Where the
/// theme states `button.interaction` `GtkButton`, Space and Return choose the
/// focused segment at the key's press, doing nothing on the chosen one, and
/// Right and Left move the focus alone to the segment beside it, going on at
/// the control's end (gnome-rows.md GN-89.26). From
/// right to left (the theme's context) the first segment stands right-most.
///
/// Where the theme states `segmented_control.segment_gap`, each segment is
/// `segmented_control.segment`'s part at its position and state, its label
/// in `segmented_control.label`'s colour, the neighbours the gap apart (at
/// -1 they share one line), the highlighted ones (hovered, pressed,
/// selected, focused by key) drawn after the others so their line lies
/// whole on top. Where it states none, the control is today's:
/// [`crate::styles::segmented_control`]'s track round the segments of
/// [`crate::styles::segment`], [`crate::styles::segment_separator`]'s lines
/// between them. A segment is at least `segment(NONE).min_size`, and, where
/// `segment_at_least_square` is `Some(true)`, at least as wide as it is
/// high; every segment is as high as the highest. A focused segment shows
/// the ring of `segmented_control.segment(FOCUSED)`'s focus indicator,
/// where the theme states one, else the theme's `focus_ring`.
///
/// The labels are the caller's elements: a text takes the segment's label
/// colour where it states none of its own.
pub struct Segmented<'a, Message, Renderer> {
    labels: Vec<Element<'a, Message, Theme, Renderer>>,
    selected: usize,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    enabled: bool,
    id: Option<widget::Id>,
    look: Arc<SegmentedLook>,
    /// Today's control's styles, where the theme states no gap.
    today: Option<Today<'a>>,
}

/// The style functions of today's control: the track and the separators,
/// enabled and disabled, and each segment's; the spread of the track's
/// shadow, which iced's `Shadow` does not hold.
struct Today<'a> {
    track: [BoxStyle<'a>; 2],
    spread: Option<f32>,
    separator: [BoxStyle<'a>; 2],
    segments: Vec<SegmentStyle<'a>>,
}

impl<'a, Message, Renderer> Segmented<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// The control of the theme `r` showing `labels`, the one at `selected`
    /// chosen, enabled.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the segments, the track,
    /// the separators or the ring in a form iced cannot draw.
    pub fn new(
        r: &ResolvedTheme,
        labels: Vec<Element<'a, Message, Theme, Renderer>>,
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self> {
        fn boxed<'a>(style: impl Fn(&Theme) -> container::Style + 'a) -> BoxStyle<'a> {
            Box::new(style)
        }
        let look = segmented_look(r)?;
        let today = if look.own.is_none() {
            let count = labels.len();
            let segments = (0..count)
                .map(|i| {
                    let physical = if look.rtl {
                        count.saturating_sub(1).saturating_sub(i)
                    } else {
                        i
                    };
                    crate::styles::segment(r, i == selected, SegmentPosition::of(physical, count))
                        .map(|style| Box::new(style) as SegmentStyle<'a>)
                })
                .collect::<Mapped<Vec<_>>>()?;
            Some(Today {
                track: [
                    boxed(crate::styles::segmented_control(r, false)?),
                    boxed(crate::styles::segmented_control(r, true)?),
                ],
                spread: track_spread(r),
                separator: [
                    boxed(crate::styles::segment_separator(r, false)?),
                    boxed(crate::styles::segment_separator(r, true)?),
                ],
                segments,
            })
        } else {
            None
        };
        Ok(Self {
            labels,
            selected,
            on_select: Box::new(on_select),
            enabled: true,
            id: None,
            look: Arc::new(look),
            today,
        })
    }

    /// Whether the control is enabled: a disabled one is drawn so, takes
    /// no focus and publishes nothing.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The control's id, by which iced's focus operations find its first
    /// segment, the one that takes the focus first.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The control's own state: each segment's focus, the segment the pointer
/// and the key hold pressed, and each segment's state at the last redraw.
struct State {
    focus: Vec<Focus>,
    pressed: Option<usize>,
    key_held: Option<usize>,
    shown: Option<Vec<WidgetState>>,
}

impl<Message, Renderer> Segmented<'_, Message, Renderer> {
    /// The segment under `cursor`: in a column two segments share, the
    /// later one.
    fn segment_at(layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        let segments: Vec<Rectangle> = layout.children().map(|s| s.bounds()).collect();
        segments
            .iter()
            .enumerate()
            .rev()
            .find(|(_, bounds)| cursor.is_over(**bounds))
            .map(|(i, _)| i)
    }

    /// Each segment's state flags.
    fn flags(&self, state: &State, layout: Layout<'_>, cursor: mouse::Cursor) -> Vec<WidgetState> {
        let hit = Self::segment_at(layout, cursor);
        (0..self.labels.len())
            .map(|i| {
                let mut flags = if i == self.selected {
                    WidgetState::SELECTED
                } else {
                    WidgetState::NONE
                };
                if !self.enabled {
                    return flags | WidgetState::DISABLED;
                }
                let held = state.key_held == Some(i)
                    && state
                        .focus
                        .get(i)
                        .is_some_and(|focus| focus.field && focus.window);
                if held || (state.pressed == Some(i) && hit == Some(i)) {
                    flags |= WidgetState::PRESSED;
                } else if hit == Some(i) && state.pressed.is_none() {
                    flags |= WidgetState::HOVER;
                }
                if let Some(focus) = state.focus.get(i)
                    && focus.field
                    && focus.window
                {
                    flags |= WidgetState::FOCUSED;
                    if focus.by_key {
                        flags |= WidgetState::FOCUS_VISIBLE;
                    }
                }
                flags
            })
            .collect()
    }

    /// The segments' boxes laid out round labels of `labels`' sizes: each
    /// segment its label inside the padding, at least the least size and,
    /// where the theme says so, as wide as high; all as high as the
    /// highest; the gap (today's: the separator) between neighbours, from
    /// the right where right to left; today's track's padding round them.
    /// The control's size, and each segment's box.
    fn arrange(&self, labels: &[Size]) -> (Size, Vec<Rectangle>) {
        let look = &*self.look;
        let pad = look.padding;
        let [min_w, min_h] = look.min;
        let (gap, frame) = match &look.own {
            Some(own) => (own.gap, Padding::ZERO),
            None => (look.track.separator, look.track.frame),
        };
        let height = labels
            .iter()
            .map(|label| floored(label.height + pad.y(), min_h))
            .fold(0.0, f32::max);
        let widths: Vec<f32> = labels
            .iter()
            .map(|label| {
                let label = if look.whole_pixels {
                    label.width.ceil()
                } else {
                    label.width
                };
                let width = floored(label + pad.x(), min_w);
                if look.square {
                    width.max(height)
                } else {
                    width
                }
            })
            .collect();
        let gaps = widths.len().saturating_sub(1) as f32;
        let row = widths.iter().sum::<f32>() + gap * gaps;
        let mut x = if look.rtl { row } else { 0.0 };
        let boxes = widths
            .iter()
            .map(|width| {
                let left = if look.rtl {
                    x -= width;
                    let left = x;
                    x -= gap;
                    left
                } else {
                    let left = x;
                    x += width + gap;
                    left
                };
                Rectangle {
                    x: frame.left + left,
                    y: frame.top,
                    width: *width,
                    height,
                }
            })
            .collect();
        (
            Size::new(row.max(0.0) + frame.x(), height + frame.y()),
            boxes,
        )
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Segmented<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: vec![Focus::default(); self.labels.len()],
            pressed: None,
            key_held: None,
            shown: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.labels.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.labels);
        let count = self.labels.len();
        if let Some(state) = state_mut::<State>(tree) {
            state.focus.resize(count, Focus::default());
            state.pressed = state.pressed.filter(|i| *i < count);
            state.key_held = state.key_held.filter(|i| *i < count);
            state.shown = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    /// One node per segment, its label's node inside it centred in the
    /// room its padding leaves.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let inner = layout::Limits::new(Size::ZERO, limits.max()).shrink(self.look.padding);
        let nodes: Vec<layout::Node> = self
            .labels
            .iter_mut()
            .zip(tree.children.iter_mut())
            .map(|(label, child)| label.as_widget_mut().layout(child, renderer, &inner))
            .collect();
        let sizes: Vec<Size> = nodes.iter().map(layout::Node::size).collect();
        let (size, boxes) = self.arrange(&sizes);
        let pad = self.look.padding;
        let segments = nodes
            .into_iter()
            .zip(boxes)
            .map(|(node, bounds)| {
                let label = node.size();
                let x = pad.left + (bounds.width - pad.x() - label.width) / 2.0;
                let y = pad.top + (bounds.height - pad.y() - label.height) / 2.0;
                layout::Node::with_children(bounds.size(), vec![node.move_to((x, y))])
                    .move_to(bounds.position())
            })
            .collect();
        layout::Node::with_children(
            limits.resolve(Length::Shrink, Length::Shrink, size),
            segments,
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // Under no `button.interaction` its segments, iced's buttons, take
        // no focus (iced_widget 0.14.2 `src/button.rs` reports none).
        if self.enabled
            && (self.look.qt || self.look.gtk)
            && let Some(state) = state_mut::<State>(tree)
        {
            for (i, (focus, segment)) in state.focus.iter_mut().zip(layout.children()).enumerate() {
                let id = if i == 0 { self.id.as_ref() } else { None };
                operation.focusable(id, segment.bounds(), focus);
            }
        }
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            for ((label, child), segment) in self
                .labels
                .iter_mut()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                if let Some(content) = segment.children().next() {
                    label
                        .as_widget_mut()
                        .operate(child, content, renderer, operation);
                }
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let enabled = self.enabled;
        let (qt, gtk) = (self.look.qt, self.look.gtk);
        let takes_focus = qt || gtk;
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus.clone();
        let stays = self.look.rings.map(rings_stay);
        for focus in &mut state.focus {
            focus.see(event, &stays, shell);
            // A segment's focus back with the window's is no keyboard
            // focus: no ring until the next (K949, K1009: the
            // `QFocusFrame` of a `QToolButton` in a `QButtonGroup` gone
            // after the window is made inactive and active again).
            if let Event::Window(window_event) = event {
                focus.window_event(window_event);
            }
            // A theme switched to one that states no interaction leaves no
            // focus, as the segments take none there.
            if !enabled || !takes_focus {
                focus.unfocus();
            }
        }
        if !enabled {
            state.pressed = None;
            state.key_held = None;
        }
        for ((label, child), segment) in self
            .labels
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(content) = segment.children().next() {
                label.as_widget_mut().update(
                    child, event, content, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        let hit = Self::segment_at(layout, cursor);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press elsewhere takes the focus even where a widget before this
        // one captured it, as iced's text input lets it go.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && hit.is_none()
        {
            state.focus.iter_mut().for_each(|focus| focus.unfocus());
        }
        let focused = state.focus.iter().position(|focus| focus.field);
        if enabled && !shell.is_event_captured() {
            match event {
                // Where the theme states no `button.interaction`, a press
                // chooses at once and gives no focus.
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if !takes_focus =>
                {
                    if let Some(i) = hit {
                        shell.publish((self.on_select)(i));
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if let Some(i) = hit {
                        for (j, focus) in state.focus.iter_mut().enumerate() {
                            if j == i {
                                focus.focus();
                            } else {
                                focus.unfocus();
                            }
                        }
                        state.pressed = Some(i);
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. }) => {
                    if let Some(i) = state.pressed.take() {
                        if hit == Some(i) {
                            shell.publish((self.on_select)(i));
                        }
                        shell.capture_event();
                    }
                }
                Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = None,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if gtk && is_gtk_key(*named) => {
                    if let Some(i) = focused {
                        if !repeat && i != self.selected {
                            shell.publish((self.on_select)(i));
                        }
                        shell.capture_event();
                    }
                }
                // To the segment beside it on the screen; at the group's end
                // the key goes on.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key:
                        keyboard::Key::Named(
                            named @ (keyboard::key::Named::ArrowRight
                            | keyboard::key::Named::ArrowLeft),
                        ),
                    modifiers,
                    ..
                }) if gtk && modifiers.is_empty() => {
                    let right = *named == keyboard::key::Named::ArrowRight;
                    let to = focused.and_then(|i| {
                        if right == self.look.rtl {
                            i.checked_sub(1)
                        } else {
                            i.checked_add(1).filter(|to| *to < state.focus.len())
                        }
                    });
                    if let Some(to) = to {
                        for (i, focus) in state.focus.iter_mut().enumerate() {
                            if i == to {
                                focus.focus();
                            } else {
                                focus.unfocus();
                            }
                        }
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if qt && is_click_key(*named) => {
                    if let Some(i) = focused {
                        if !repeat {
                            state.key_held = Some(i);
                        }
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(named),
                    ..
                }) if is_click_key(*named) => {
                    if let Some(i) = state.key_held.take() {
                        if focused == Some(i) {
                            shell.publish((self.on_select)(i));
                        }
                        shell.capture_event();
                    }
                }
                // Escape while the key holds a segment pressed lets it go
                // without choosing it, as `QAbstractButton` does.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if state.key_held.is_some() => {
                    state.key_held = None;
                    shell.capture_event();
                }
                _ => {}
            }
        }
        // A segment the key holds pressed that loses the focus, or whose
        // window loses it, is let go without being chosen.
        if let Some(i) = state.key_held
            && !state
                .focus
                .get(i)
                .is_some_and(|focus| focus.field && focus.window)
        {
            state.key_held = None;
        }
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let flags = self.flags(state, layout, cursor);
        let changed = state.focus != before;
        if let Some(state) = state_mut::<State>(tree) {
            if let Event::Window(window::Event::RedrawRequested(_)) = event {
                state.shown = Some(flags);
            } else if changed || state.shown.as_ref().is_some_and(|shown| *shown != flags) {
                shell.request_redraw();
            }
        }
    }

    /// Today's track and separators where the theme states no gap; the
    /// segments, the highlighted ones last; each label in its segment's
    /// colour; the focused segment's ring over all of it.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        // What the control paints is cut to its box below scale 1 (CHILD).
        let _widget = crate::scale::widget_drawn(layout.bounds());
        let flags = self.flags(state, layout, cursor);
        let count = self.labels.len();
        let disabled = usize::from(!self.enabled);
        let segments: Vec<Rectangle> = layout.children().map(|s| s.bounds()).collect();
        let mut radii = vec![[0.0; 4]; count];
        let draw_label = |renderer: &mut Renderer, i: usize, color: Color| {
            if let (Some(label), Some(child), Some(content)) = (
                self.labels.get(i),
                tree.children.get(i),
                layout.children().nth(i).and_then(|s| s.children().next()),
            ) {
                label.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    &renderer::Style { text_color: color },
                    content,
                    cursor,
                    viewport,
                );
            }
        };
        match (&self.look.own, &self.today) {
            (Some(own), _) => {
                let highlighted = |i: &usize| {
                    flags.get(*i).is_some_and(|f| {
                        f.intersects(HIGHLIGHTED) && !f.contains(WidgetState::DISABLED)
                    })
                };
                let order = (0..count)
                    .filter(|i| !highlighted(i))
                    .chain((0..count).filter(highlighted));
                for i in order {
                    let (Some(bounds), Some(f)) = (segments.get(i), flags.get(i)) else {
                        continue;
                    };
                    let position = position_index(position_of(i, count));
                    let Some(look) = own
                        .states
                        .get(position)
                        .zip(index_of(*f))
                        .and_then(|(states, at)| states.get(at))
                    else {
                        continue;
                    };
                    paint_part(renderer, *bounds, &look.look);
                    if let Some(r) = radii.get_mut(i) {
                        *r = look.look.radii();
                    }
                    draw_label(renderer, i, look.label.map_or(style.text_color, ink));
                }
            }
            (None, Some(today)) => {
                if let Some(track) = today.track.get(disabled) {
                    paint_track(renderer, layout.bounds(), &track(theme), today.spread);
                }
                let line = today.separator.get(disabled).map(|line| line(theme));
                let line = line.and_then(|l| l.background);
                let width = self.look.track.separator;
                // One narrower than a pixel has none of its own between two
                // segments: it is drawn over their fills, not under them.
                let thin = width * crate::scale::current() < 1.0 && !crate::scale::qt_raster();
                let separators = |renderer: &mut Renderer| {
                    let Some(Background::Color(color)) = line.filter(|_| width > 0.0) else {
                        return;
                    };
                    for pair in segments.windows(2) {
                        let [a, b] = pair else { continue };
                        let x = if self.look.rtl {
                            b.x + b.width
                        } else {
                            a.x + a.width
                        };
                        let line = Rectangle {
                            x,
                            y: a.y,
                            width,
                            height: a.height,
                        };
                        let (bounds, color) = pen_drawn(line, true, PenAt::Drawn, color);
                        renderer.fill_quad(
                            Quad {
                                bounds,
                                ..Quad::default()
                            },
                            ink(color),
                        );
                    }
                };
                if !thin {
                    separators(renderer);
                }
                for (i, bounds) in segments.iter().enumerate() {
                    let status = match flags.get(i) {
                        Some(f) if f.contains(WidgetState::DISABLED) => Status::Disabled,
                        Some(f) if f.contains(WidgetState::PRESSED) => Status::Pressed,
                        Some(f) if f.contains(WidgetState::HOVER) => Status::Hovered,
                        _ => Status::Active,
                    };
                    let Some(segment) = today.segments.get(i) else {
                        continue;
                    };
                    let drawn = segment(theme, status);
                    // A segment's style hands no line (`segment_from`):
                    // where a line would lie changes nothing.
                    let look = Look::of_style(
                        drawn.background,
                        drawn.border,
                        Arc::from([]),
                        LineAlign::Inside,
                    );
                    if let Some(r) = radii.get_mut(i) {
                        *r = look.radii();
                    }
                    paint_part(renderer, *bounds, &look);
                    draw_label(renderer, i, ink(drawn.text_color));
                }
                if thin {
                    separators(renderer);
                }
            }
            (None, None) => {}
        }
        let focused = state
            .focus
            .iter()
            .position(|focus| focus.field && focus.window);
        if let Some(i) = focused.filter(|_| self.enabled)
            && let (Some(focus), Some(bounds), Some(radii)) =
                (state.focus.get(i), segments.get(i), radii.get(i))
        {
            let (look, key) = self
                .look
                .rings
                .get(position_index(position_of(i, count)))
                .copied()
                .unwrap_or_default();
            let rounded = |ring: Option<RingLook>| {
                ring.map(|ring| {
                    let grown = |r: f32| (r + ring.offset).max(0.0);
                    let [top_left, top_right, bottom_right, bottom_left] = radii.map(grown);
                    RingLook {
                        corners: ring.corners.or(Some(iced_core::border::Radius {
                            top_left,
                            top_right,
                            bottom_right,
                            bottom_left,
                        })),
                        ..ring
                    }
                })
            };
            if let Some(ring) = focus.shown(rounded(look), rounded(key)) {
                for (quad, background) in [ring.quad(*bounds), ring.inner_quad(*bounds)]
                    .into_iter()
                    .flatten()
                {
                    renderer.fill_quad(quad, background);
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled && Self::segment_at(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message, Renderer> From<Segmented<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(control: Segmented<'a, Message, Renderer>) -> Self {
        Element::new(control)
    }
}

#[cfg(test)]
mod tests;
