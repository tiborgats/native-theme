//! The widget [`crate::focus_ring()`] returns: the theme's focus ring,
//! drawn round a focused field after the field.
//!
//! Where the theme says keyboard only, the ring shows for a focus that
//! followed a key: the wrapper remembers whether the last key or pointer
//! event it saw was a key, and when its field gains the focus keeps that
//! answer until the field loses it. A column or a row hands every event to
//! every child, so the wrapper sees them while it exists. Two places keep an
//! event from it: a stack does not hand a lower layer what a higher one took
//! (iced_widget 0.14.2 `src/stack.rs:262-264`), and the base does not get
//! what an overlay took; a field under an open dialog can so remember a key
//! where a click came last, and show the ring once.
//!
//! Where the theme says how long an indicator stays without a key
//! (`FocusIndicator::timeout_ms`), it goes then and comes back with the next
//! one ([`timeout`]).

use iced_core::border::Radius;
use iced_core::layout::{self, Layout};
use iced_core::renderer::Quad;
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Padding, Rectangle, Shell, Size,
    Theme, Vector, keyboard, mouse, overlay, renderer, window,
};
use native_theme::{FocusTravel, WidgetState};

use crate::fade::Motion;
use crate::opacity::ink;
use crate::paint::thin_pen;
use crate::scale::{device_scale, span};

#[cfg(test)]
mod ring_box_tests;
mod timeout;
#[cfg(test)]
mod travel_tests;
mod turn;

pub(crate) use timeout::{LastKey, Stays, lines_stay, rings_stay};

/// The focus ring a focused field is drawn with, as the theme states it:
/// what [`crate::focus_ring_with`] draws, read from the 0.8.0 model's
/// `focus_ring` ([`crate::ring_look`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingLook {
    /// The colour of `focus_ring.stroke`.
    pub(crate) color: Color,
    /// The width of `focus_ring.stroke`: positive and finite.
    pub(crate) width: f32,
    /// `focus_ring.offset`: finite; from the field's edge to the ring's
    /// inner edge, outward where positive.
    pub(crate) offset: f32,
    /// `focus_ring.offset_sides`: finite; the offset at the field's left and
    /// right edges, where the theme states another there; `None` where
    /// `offset` holds at all four edges.
    pub(crate) offset_sides: Option<f32>,
    /// The field's corner radius, from which the ring's curves are grown.
    pub(crate) radius: f32,
    /// `focus_ring.trigger` is `KeyboardOnly`: the ring shows only for a
    /// focus that followed a key.
    pub(crate) keyboard_only: bool,
    /// `focus_ring.inner_stroke`: a second ring, its colour and its
    /// positive, finite width, inside the first; `None` where the theme
    /// states none.
    pub(crate) inner: Option<(Color, f32)>,
    /// `focus_ring.corners`: the corners of the ring's inner edge, the line
    /// `offset` places (spec §2, `FocusIndicator`), as stated, in place of
    /// the field's grown; `None` where the theme states none.
    pub(crate) corners: Option<Radius>,
    /// The side at which the ring has no curves, its part of a field there
    /// beside another ([`Self::squared_at`]).
    pub(crate) squared: Option<Side>,
    /// `focus_ring.timeout_ms`: how long the ring stays after the last key,
    /// in ms ([`timeout`]); `None` where it stays with the focus.
    pub(crate) timeout_ms: Option<u32>,
    /// `focus_ring.transition`: how the ring comes ([`turn`]); `None` at
    /// once.
    pub(crate) motion: Option<Motion>,
    /// `focus_ring.exit_transition`: how the ring goes; `None` at once.
    pub(crate) exit: Option<Motion>,
    /// `focus_ring.travel`: how far outside their places the ring's outer and
    /// inner edges begin to come and end to go, both finite; `None` where it
    /// comes and goes at its place.
    pub(crate) travel: Option<FocusTravel>,
}

/// A side of a field's part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "widgets"), allow(dead_code))]
pub(crate) enum Side {
    Left,
    Right,
}

/// The look of a ring `width` wide in `color`, `offset` out from the
/// field's edge, round a field of corner `radius`; `None` where the width
/// is not positive, or the width or the offset not finite. A ring inset at
/// the edge (`offset` minus `width`) is the band over the field's
/// outermost `width` ([`RingLook::quad`]; spec §2, `FocusIndicator`).
pub(crate) fn ring_look_from(
    color: Color,
    width: f32,
    offset: f32,
    radius: f32,
    keyboard_only: bool,
) -> Option<RingLook> {
    let drawn = width.is_finite() && offset.is_finite() && width > 0.0;
    drawn.then(|| RingLook {
        color,
        width,
        offset,
        offset_sides: None,
        radius: if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        },
        keyboard_only,
        inner: None,
        corners: None,
        squared: None,
        timeout_ms: None,
        motion: None,
        exit: None,
        travel: None,
    })
}

impl RingLook {
    /// This ring with a second ring inside it, `width` wide in `color`
    /// (`None`, and so no second ring, for a width that is not positive and
    /// finite), and the corners of its inner edge `corners` where `Some`.
    pub(crate) fn with(self, inner: Option<(Color, f32)>, corners: Option<Radius>) -> Self {
        Self {
            inner: inner.filter(|(_, width)| width.is_finite() && *width > 0.0),
            corners,
            ..self
        }
    }

    /// This ring as far in as `share` of its way, 1 at its place: the outer
    /// edge [`travel`](Self::travel)'s `outer` times `1 − share` outside its
    /// place and the inner edge its `inner` times that, the line between them
    /// not below 0 wide, the curves concentric with those at its place and
    /// the second ring inside the line as ever.
    fn travelled(self, share: f32) -> Self {
        let Some(travel) = self.travel else {
            return self;
        };
        let left = 1.0 - share;
        let (outer, inner) = (travel.outer * left, travel.inner * left);
        let width = (self.width + outer - inner).max(0.0);
        // The inner edge's way, held at the outer edge where the line is gone.
        let way = self.width + outer - width;
        let grown = |corner: f32| (corner + way).max(0.0);
        Self {
            width,
            offset: self.offset + way,
            offset_sides: self.offset_sides.map(|beside| beside + way),
            corners: self.corners.map(|r| Radius {
                top_left: grown(r.top_left),
                top_right: grown(r.top_right),
                bottom_right: grown(r.bottom_right),
                bottom_left: grown(r.bottom_left),
            }),
            ..self
        }
    }

    /// This ring without curves at `side`, for a part of a field that meets
    /// another there.
    #[cfg(feature = "widgets")]
    pub(crate) fn squared_at(self, side: Side) -> Self {
        Self {
            squared: Some(side),
            ..self
        }
    }

    /// `field` grown by the ring's offset, its inner edge, and `by` beyond
    /// it: [`offset_sides`](Self::offset_sides) at the left and right edges
    /// where the theme states one, else `offset` at all four.
    fn grown(&self, field: Rectangle, by: f32) -> Rectangle {
        let above = self.offset + by;
        let beside = self.offset_sides.unwrap_or(self.offset) + by;
        field.expand(Padding {
            top: above,
            right: beside,
            bottom: above,
            left: beside,
        })
    }

    /// The quad that draws the ring round a field whose bounds are `field`,
    /// and its fill: iced draws a quad's border inside its bounds
    /// (iced_wgpu 0.14.0 `src/shader/quad/solid.wgsl:78-83`), so the bounds
    /// are the field's grown by `offset + width` (at the sides by
    /// `offset_sides + width` where stated), the ring's outer edge, the
    /// border `width` wide. The corners of the ring's inner edge, the line
    /// `offset` places, are the field's radius plus `offset`, floored at 0,
    /// or those the theme states ([`corners`](Self::corners)); the quad's
    /// radius is each grown by `width`, the outer edge concentric with the
    /// inner (spec §2, `FocusIndicator`: the geometry of a `Ring`), none at
    /// the side without curves ([`squared`](Self::squared)). `None`
    /// where an inset ring leaves no room.
    pub(crate) fn quad(&self, field: Rectangle) -> Option<(Quad, Background)> {
        let grow = |corner: f32| corner.max(0.0) + self.width;
        let mut radius = self.corners.map_or_else(
            || Radius::from(grow(self.radius + self.offset)),
            |r| Radius {
                top_left: grow(r.top_left),
                top_right: grow(r.top_right),
                bottom_right: grow(r.bottom_right),
                bottom_left: grow(r.bottom_left),
            },
        );
        match self.squared {
            Some(Side::Left) => (radius.top_left, radius.bottom_left) = (0.0, 0.0),
            Some(Side::Right) => (radius.top_right, radius.bottom_right) = (0.0, 0.0),
            None => {}
        }
        ring_quad(
            self.grown(field, self.width),
            self.color,
            self.width,
            radius,
        )
    }

    /// The quad that draws the second ring ([`inner`](Self::inner)) round a
    /// field whose bounds are `field`: its outer edge the first ring's inner
    /// edge, the field's bounds grown by the offsets, and its radius the first
    /// ring's less the first ring's width, the curve concentric. `None`
    /// where the theme states no second ring, or an inset ring leaves no
    /// room.
    pub(crate) fn inner_quad(&self, field: Rectangle) -> Option<(Quad, Background)> {
        let (color, width) = self.inner?;
        let (outer, _) = self.quad(field)?;
        let r = outer.border.radius;
        let less = |corner: f32| (corner - self.width).max(0.0);
        ring_quad(
            self.grown(field, 0.0),
            color,
            width,
            Radius {
                top_left: less(r.top_left),
                top_right: less(r.top_right),
                bottom_right: less(r.bottom_right),
                bottom_left: less(r.bottom_left),
            },
        )
    }
}

/// A ring of `bounds`, `width` wide in `color` with corners `radius`, as
/// iced draws a quad's border inside its bounds over a transparent fill, at
/// the opacity drawn at now; `None` where the bounds are empty.
fn ring_quad(
    bounds: Rectangle,
    color: Color,
    width: f32,
    radius: Radius,
) -> Option<(Quad, Background)> {
    (bounds.width > 0.0 && bounds.height > 0.0).then(|| {
        (
            Quad {
                bounds,
                border: Border {
                    color: ink(color),
                    width,
                    radius,
                },
                ..Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        )
    })
}

/// A focus indicator of kind `Underline`, as the theme states it: a line
/// under a text's box (spec §2.6, the tab's, the expander's, the check
/// box's and the radio button's focus; design run 9, ruling 5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UnderlineLook {
    /// The stroke's colour.
    pub(crate) color: Color,
    /// The stroke's width: positive and finite.
    pub(crate) width: f32,
    /// From the box's lower edge to the line's centre line: finite.
    pub(crate) offset: f32,
    /// The trigger is `KeyboardOnly`: the line shows only for a focus that
    /// followed a key.
    pub(crate) keyboard_only: bool,
    /// How long the line stays after the last key, in ms ([`timeout`]);
    /// `None` where it stays with the focus.
    pub(crate) timeout_ms: Option<u32>,
    /// How the line comes ([`turn`]); `None` at once.
    pub(crate) motion: Option<Motion>,
    /// How the line goes; `None` at once.
    pub(crate) exit: Option<Motion>,
}

impl UnderlineLook {
    /// The rectangle the line fills under `text`, a text's box in the
    /// window's logical coordinates, at the window's `scale`, clipped to
    /// `clip`, the widget's rectangle in the window, and its colour: the
    /// line `width` thick, its centre line `offset` below the box's lower
    /// edge, reaching `width / 2` beyond the box's left and right edges;
    /// each of its four edges, and each of the clip's, multiplied by the
    /// scale and rounded to a whole device pixel, halves up, and divided by
    /// it again (spec §2.6, `TabWidget::tab` focus; design run 9, ruling 5).
    /// A line narrower than a device pixel is one device row at its share of
    /// the colour's alpha, [`thin_pen`]'s, from the column that holds the
    /// box's left edge to the one that holds its right edge (probes P18 and
    /// P21d, K252 and K341, at every scale from 0.9 to 0.2), its row the
    /// line's at scale 1. Below scale 1, under Qt's raster rule
    /// ([`crate::scale::qt_raster`], `layout.raster_rule` `QtRaster`), the
    /// clip is the widget's device span ([`span`]): the line shows only
    /// where its row lies in it (K201, K205, and K341's end at the bar's
    /// edge); elsewhere the clip's edges are rounded as the line's. `None` where nothing of it falls
    /// inside the clip, or the scale is not finite and above 0.
    pub(crate) fn line(
        &self,
        text: Rectangle,
        clip: Rectangle,
        scale: f32,
    ) -> Option<(Rectangle, Color)> {
        if !(scale.is_finite() && scale > 0.0) {
            return None;
        }
        // Rows from the window's origin: what a scroll area has moved its
        // content by off, and put back on the rectangle.
        let moved = crate::scale::scrolled();
        let (text, clip) = (
            Rectangle {
                y: text.y - moved,
                ..text
            },
            Rectangle {
                y: clip.y - moved,
                ..clip
            },
        );
        let device = |logical: f32| (logical * scale + 0.5).floor();
        let half = self.width / 2.0;
        let centre = text.y + text.height + self.offset;
        let on = |logical: f32| (device_scale(scale) * f64::from(logical)).floor() as f32;
        let row = (centre - half + 0.5).floor();
        let (top, bottom, left, right, color) = match thin_pen(self.width, row, scale) {
            Some((row, share)) => (
                row as f32,
                row as f32 + 1.0,
                on(text.x),
                on(text.x + text.width) + 1.0,
                self.color.scale_alpha(share),
            ),
            None => (
                device(centre - half),
                device(centre + half),
                device(text.x - half),
                device(text.x + text.width + half),
                self.color,
            ),
        };
        let ((first, last), (upper, lower)) = if scale < 1.0 && crate::scale::qt_raster() {
            let (first, last) = span(clip.x, clip.width, scale);
            let (upper, lower) = span(clip.y, clip.height, scale);
            ((first as f32, last as f32), (upper as f32, lower as f32))
        } else {
            (
                (device(clip.x), device(clip.x + clip.width)),
                (device(clip.y), device(clip.y + clip.height)),
            )
        };
        let (left, right) = (left.max(first), right.min(last));
        let (top, bottom) = (top.max(upper), bottom.min(lower));
        (right > left && bottom > top).then(|| {
            let bounds = Rectangle {
                x: left / scale,
                y: top / scale + moved,
                width: (right - left) / scale,
                height: (bottom - top) / scale,
            };
            (bounds, color)
        })
    }

    /// The quad that fills [`line`](Self::line), in its colour at the
    /// opacity drawn at now.
    pub(crate) fn quad(
        &self,
        text: Rectangle,
        clip: Rectangle,
        scale: f32,
    ) -> Option<(Quad, Background)> {
        self.line(text, clip, scale).map(|(bounds, color)| {
            (
                Quad {
                    bounds,
                    ..Quad::default()
                },
                Background::Color(ink(color)),
            )
        })
    }
}

/// An indicator's quad with each colour's alpha times `weight`, as a fade
/// draws an indicator that one of its ends does not show (R13).
pub(crate) fn weighted(
    (mut quad, background): (Quad, Background),
    weight: f32,
) -> (Quad, Background) {
    quad.border.color = quad.border.color.scale_alpha(weight);
    (quad, background.scale_alpha(weight))
}

/// A text's box in the window: `bounds` with each edge moved outward to a
/// whole logical pixel (spec §2.6: the label's box, each edge moved outward
/// to a whole pixel).
pub(crate) fn text_box(bounds: Rectangle) -> Rectangle {
    let left = bounds.x.floor();
    let top = bounds.y.floor();
    let right = (bounds.x + bounds.width).ceil();
    let bottom = (bounds.y + bounds.height).ceil();
    Rectangle {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// What the wrapper keeps between frames: whether a widget [`Probe`] went
/// through holds the keyboard focus, and whether the window holds the OS's
/// keyboard focus, which an iced field keeps its own focus through
/// (iced_widget 0.14.2 `src/text_input.rs:1313-1317`, `:1501-1503`), where
/// the platforms show no ring in a window that has lost it, as the egui
/// connector's ring shows none (its `plugin.rs`, `paint_focus_ring`).
///
/// A widget of the crate that takes the focus itself keeps one in its tree
/// state and hands it to iced's focus operations as its [`Focusable`]:
/// `field` is then its own focus.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Focus {
    pub(crate) field: bool,
    pub(crate) window: bool,
    /// Whether the last key-or-pointer event the wrapper saw was a key
    /// press ([`key_or_pointer`]).
    pub(crate) key_last: bool,
    /// `key_last` at the moment the field gained the focus, kept until it
    /// loses it.
    pub(crate) by_key: bool,
    /// The time since the last key, where an indicator goes by it
    /// ([`Focus::see`]).
    pub(crate) quiet: timeout::Quiet,
    /// How far its indicator has come or gone, where one states a transition
    /// ([`Focus::see`]); `None` before the first frame.
    pub(crate) turn: Option<turn::Turn>,
}

/// The flags alone: a widget asks for a frame where its focus changed, and
/// [`Focus::see`] asks itself for those the time since the last key needs.
impl PartialEq for Focus {
    fn eq(&self, other: &Self) -> bool {
        let flags = |focus: &Self| (focus.field, focus.window, focus.key_last, focus.by_key);
        flags(self) == flags(other)
    }
}

impl Eq for Focus {}

impl Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.field
    }

    /// Takes the focus, by a key where the last key-or-pointer event was
    /// one, as [`FocusRing`] learns it of its field.
    fn focus(&mut self) {
        if !self.field {
            self.gain();
        }
        self.field = true;
    }

    fn unfocus(&mut self) {
        self.field = false;
        self.by_key = false;
    }
}

impl Default for Focus {
    /// No field focused, in a window taken to hold the OS's focus until iced
    /// says it lost it (`window::Event::Unfocused`). iced keeps the flag in
    /// each wrapper's tree state and sends `Focused` only when the window's
    /// focus changes, so a wrapper built after the window gained it, a field
    /// on a page opened later, would never learn it held it; egui-winit's
    /// window state starts unfocused (egui-winit 0.36.2 `src/lib.rs:149`)
    /// because it is one per window. The corner case: a window opened
    /// without the OS's focus shows a focused field's ring until its first
    /// focus change. A field focused before the wrapper saw any input, or by
    /// the view that a key built, has seen no key and shows no ring where the
    /// theme says keyboard only.
    fn default() -> Self {
        Self {
            field: false,
            window: true,
            key_last: false,
            by_key: false,
            quiet: timeout::Quiet::default(),
            turn: None,
        }
    }
}

impl Focus {
    /// Takes in that the field gains the focus: by a key where the last
    /// key-or-pointer event was one, else with no key yet, so that what
    /// shows it stays ([`timeout`]).
    fn gain(&mut self) {
        if self.key_last {
            self.by_key = true;
        } else {
            self.keyless();
        }
    }

    /// Takes the focus by a pointer's press, or keeps it there, as a key
    /// gives it where the press followed one pressed at `after`
    /// ([`LastKey::pressed`]).
    pub(crate) fn pressed(&mut self, after: Option<Instant>) {
        if let Some(pressed) = after {
            self.focus_after_key(pressed);
        } else {
            self.field = true;
            self.keyless();
        }
    }

    /// Takes in that the focus follows no key, whatever gave it before.
    pub(crate) fn keyless(&mut self) {
        self.by_key = false;
        self.quiet = timeout::Quiet::default();
    }

    /// The focus a part at `state` shows: `FOCUSED` in the window that
    /// holds the OS's, `FOCUS_VISIBLE` where it followed a key.
    pub(crate) fn of(state: WidgetState) -> Self {
        Self {
            field: state.intersects(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE),
            window: true,
            by_key: state.contains(WidgetState::FOCUS_VISIBLE),
            ..Self::default()
        }
    }

    /// The ring drawn: none where the field lacks the focus or the window
    /// the OS's; `key` for a focus that followed a key; else `look`, none
    /// where it shows for keyboard focus only; and none once its time
    /// without a key has passed ([`timeout`]). One that states how it comes
    /// or how it goes does so along that ([`turn`]).
    pub(crate) fn shown(self, look: Option<RingLook>, key: Option<RingLook>) -> Option<RingLook> {
        self.indicated(look, key)
    }

    /// The window's gaining or losing the OS's focus. A focus the field
    /// gets back with the window's is no keyboard focus: no ring shows for
    /// it where the ring shows for keyboard focus alone, until the next one
    /// (kde-more.md K949, a `QLineEdit` and a `QComboBox`, editable and
    /// plain: the ring gone after the window is made inactive and active
    /// again).
    pub(crate) fn window_event(&mut self, event: &window::Event) {
        match event {
            window::Event::Focused => {
                if !self.window {
                    self.by_key = false;
                }
                self.window = true;
            }
            window::Event::Unfocused => self.window = false,
            _ => {}
        }
    }

    /// The underline drawn, of the one for any focus and the one for a
    /// key's, as [`Self::shown`] picks a ring.
    pub(crate) fn underlined(
        self,
        [look, key]: [Option<UnderlineLook>; 2],
    ) -> Option<UnderlineLook> {
        self.indicated(look, key)
    }
}

/// Whether `event` is a key (`Some(true)`) or the pointer (`Some(false)`),
/// or neither (`None`), which leaves the last answer as it is. A key press
/// is a key, but a modifier key pressed alone: iced's winit conversion makes
/// every key a `KeyPressed`, Shift and Control included (iced_winit 0.14.0
/// `src/conversion.rs:291-302`), so the modifier block of iced_core 0.14.0's
/// `keyboard::key::Named` (`src/keyboard/key.rs:133-180`) is left out by
/// name. A pointer move, a pointer button press and a touch are the pointer;
/// every other event (a key release, a modifier change, a scroll, a button
/// release, a window event) is neither.
pub(crate) fn key_or_pointer(event: &Event) -> Option<bool> {
    use keyboard::key::{Key, Named};
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key:
                Key::Named(
                    Named::Alt
                    | Named::AltGraph
                    | Named::CapsLock
                    | Named::Control
                    | Named::Fn
                    | Named::FnLock
                    | Named::NumLock
                    | Named::ScrollLock
                    | Named::Shift
                    | Named::Symbol
                    | Named::SymbolLock
                    | Named::Meta
                    | Named::Hyper
                    | Named::Super,
                ),
            ..
        }) => None,
        Event::Keyboard(keyboard::Event::KeyPressed { .. }) => Some(true),
        Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::ButtonPressed(_))
        | Event::Touch(_) => Some(false),
        Event::Keyboard(_) | Event::Mouse(_) | Event::Window(_) | Event::InputMethod(_) => None,
    }
}

/// Whether `event` can move the keyboard focus, so [`FocusRing`] asks the
/// field again after it: a mouse button, a key, a touch, or the window
/// gaining or losing the OS's focus (`window::Event::Focused`, `Unfocused`).
/// A scroll can where a widget takes it, which [`FocusRing`] sees by itself.
/// A pointer move or any other window event cannot, and asking on
/// every one would have iced_aw's `NumberInput` rebuild its step elements on
/// each (iced_aw 0.14.1 `src/widget/number_input.rs:604-640`): iced hands
/// `update` a `RedrawRequested` on every frame (iced_winit 0.14.0
/// `src/lib.rs:814-833`), after which [`FocusRing`] asks only a field it
/// takes to hold the focus.
fn may_move_focus(event: &Event) -> bool {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
        | Event::Keyboard(_)
        | Event::Touch(_)
        | Event::Window(window::Event::Focused | window::Event::Unfocused) => true,
        Event::Mouse(_) | Event::Window(_) | Event::InputMethod(_) => false,
    }
}

/// The operation that asks the wrapped field whether it is focused, through
/// iced's own [`Focusable`] (the text input and the text editor report
/// themselves, iced_widget 0.14.2 `src/text_input.rs:691`,
/// `src/text_editor.rs:1097`); it changes nothing.
#[derive(Default)]
struct Probe {
    focused: bool,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.focused |= state.is_focused();
    }
}

/// `content`, and round it while it holds the keyboard focus in a window
/// that holds the OS's, the ring of `look` ([`crate::focus_ring()`]). Its
/// tree keeps the two ([`Focus`]), the content's focus learnt by [`Probe`]
/// each time the tree is operated on and after each update by an event that
/// can move it ([`may_move_focus`]), while it is held also at each frame, as a
/// content that gives it up where its overlay took the event (a
/// [`crate::widgets::ComboBox`] whose list took a row) shows it by no event
/// the wrapper sees, and taken as lost where the view puts a widget of
/// another kind in the content's place, whose new state holds no
/// focus; the window's from iced's `window::Event::Focused` and `Unfocused`,
/// with the content's tree its one child; every other method is the
/// content's. It asks the content nothing while it is laid out: the content
/// is not placed yet, and an operation hands each widget its layout as
/// placed in the window, which a widget that records its bounds as it is
/// operated on keeps.
///
/// Where the theme says keyboard only, the ring shows for a focus that
/// followed a key: the wrapper remembers whether the last key or pointer
/// event it saw was a key ([`key_or_pointer`]), and when its field gains the
/// focus keeps that answer until the field loses it (the module's doc says
/// which events can miss it). Where the theme states how long the ring stays
/// without a key, it goes then and comes back with the next one
/// ([`timeout`]).
pub(crate) struct FocusRing<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    /// `None` where the theme draws no ring ([`crate::ring_look`]): the wrapper is
    /// there all the same, so the tree keeps its shape across themes.
    look: Option<RingLook>,
    /// The ring for a focus that followed a key: `look`, or where the theme
    /// states another for it, that one ([`FocusRing::keyed`]).
    key: Option<RingLook>,
}

impl<'a, Message, Renderer> FocusRing<'a, Message, Renderer> {
    pub(crate) fn new(
        content: Element<'a, Message, Theme, Renderer>,
        look: Option<RingLook>,
    ) -> Self {
        Self::keyed(content, look, look)
    }

    /// The wrapper of `content` that draws `look` for a focus that followed
    /// no key, none where `look` shows for keyboard focus only, and `key`
    /// for one that followed a key.
    pub(crate) fn keyed(
        content: Element<'a, Message, Theme, Renderer>,
        look: Option<RingLook>,
        key: Option<RingLook>,
    ) -> Self {
        Self { content, look, key }
    }

    /// The ring the wrapper's state in `tree` says is drawn
    /// ([`Focus::shown`]).
    fn shown(&self, tree: &Tree) -> Option<RingLook> {
        match &tree.state {
            tree::State::Some(state) => state
                .downcast_ref::<Focus>()
                .and_then(|f| f.shown(self.look, self.key)),
            tree::State::None => None,
        }
    }

    /// Asks the content in `tree` laid out as `layout` whether it holds the
    /// focus, and keeps the answer in the wrapper's state ([`focus_mut`]).
    fn learn(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer)
    where
        Renderer: iced_core::Renderer,
    {
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        let mut probe = Probe::default();
        crate::scale::operate_on(
            self.content.as_widget_mut(),
            child,
            layout,
            renderer,
            &mut probe,
        );
        if let Some(focus) = focus_mut(tree) {
            if !probe.focused {
                focus.by_key = false;
            } else if !focus.field {
                focus.gain();
            }
            focus.field = probe.focused;
        }
    }
}

/// The wrapper's state in `tree`. `tree::State`'s own downcasts panic on a
/// state of another type (iced_core 0.14.0 `src/widget/tree.rs:231-241`);
/// this reads it through its variant, `None` for another type.
fn focus_mut(tree: &mut Tree) -> Option<&mut Focus> {
    match &mut tree.state {
        tree::State::Some(state) => state.downcast_mut::<Focus>(),
        tree::State::None => None,
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer>
    for FocusRing<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Focus::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let before = tree.children.first().map(|child| child.tag);
        tree.diff_children(std::slice::from_ref(&self.content));
        let after = tree.children.first().map(|child| child.tag);
        if before != after
            && let Some(focus) = focus_mut(tree)
        {
            focus.field = false;
            focus.by_key = false;
            focus.turn = None;
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        self.content.as_widget_mut().layout(child, renderer, limits)
    }

    /// `content`, then, while it holds the focus, the ring over it in the
    /// layer `content` is drawn in.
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
        let Some(child) = tree.children.first() else {
            return;
        };
        self.content
            .as_widget()
            .draw(child, renderer, theme, style, layout, cursor, viewport);
        if let Some(look) = self.shown(tree) {
            let field = layout.bounds();
            for (quad, background) in [look.quad(field), look.inner_quad(field)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
        self.learn(tree, layout, renderer);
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
        if let Some(focus) = focus_mut(tree) {
            focus.see(event, &[rings_stay((self.look, self.key))], shell);
        }
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // The wheel moves the focus only onto a widget that takes it
        // ([`crate::widgets::NumberField`]), and as the pointer does.
        let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
            && shell.is_event_captured();
        let frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && focus_mut(tree).is_some_and(|focus| focus.field);
        if may_move_focus(event) || wheel || frame {
            let was = self.shown(tree);
            if wheel && let Some(focus) = focus_mut(tree) {
                focus.key_last = false;
            }
            if let Event::Window(window_event) = event
                && let Some(focus) = focus_mut(tree)
            {
                focus.window_event(window_event);
            }
            self.learn(tree, layout, renderer);
            if self.shown(tree) != was {
                shell.request_redraw();
            }
        }
        if let Some(focus) = focus_mut(tree) {
            focus.come_and_go(event, &[rings_stay((self.look, self.key))], shell);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        tree.children
            .first()
            .map_or(mouse::Interaction::None, |child| {
                self.content
                    .as_widget()
                    .mouse_interaction(child, layout, cursor, viewport, renderer)
            })
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        self.content
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
    }
}

impl<'a, Message, Renderer> From<FocusRing<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(ring: FocusRing<'a, Message, Renderer>) -> Self {
        Element::new(ring)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::Point;
    use iced_core::widget::Widget;
    use native_theme::{FocusTrigger, Preset, RasterRule, ResolvedTheme, Stroke, ThemeContext};

    use crate::{Mapped, ring_look, ring_stroke};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// `field` ringed by the theme's ring, as [`crate::focus_ring`]
    /// wraps it.
    fn focus_ring<'a>(
        resolved: &ResolvedTheme,
        corner_radius: f32,
        field: Element<'a, (), Theme, Recorder>,
    ) -> Mapped<Element<'a, (), Theme, Recorder>> {
        crate::focus_ring(resolved, corner_radius, field)
    }

    /// `preset` in the light scheme, resolved.
    fn light(preset: Preset) -> ResolvedTheme {
        native_theme::Theme::preset(preset).resolve(&ThemeContext::light())
    }

    /// `preset` in the light and in the dark scheme, resolved, each named.
    fn both(preset: Preset) -> [(&'static str, ResolvedTheme); 2] {
        [
            ("light", light(preset)),
            (
                "dark",
                native_theme::Theme::preset(preset).resolve(&ThemeContext::dark()),
            ),
        ]
    }

    /// The width and the colour of a ring's stroke `stroke`, an error where
    /// it states none.
    fn stroke_of(stroke: &Stroke) -> Result<(f32, Color), Box<dyn std::error::Error>> {
        Ok(ring_stroke(stroke, "focus_ring.stroke")?.ok_or("no stroke")?)
    }

    /// What a [`Recorder`] was asked to fill, in order.
    #[derive(Default)]
    struct Recorder(Vec<(Quad, Background)>);

    impl iced_core::Renderer for Recorder {
        fn start_layer(&mut self, _: Rectangle) {}

        fn end_layer(&mut self) {}

        fn start_transformation(&mut self, _: iced_core::Transformation) {}

        fn end_transformation(&mut self) {}

        fn fill_quad(&mut self, quad: Quad, background: impl Into<Background>) {
            self.0.push((quad, background.into()));
        }

        fn reset(&mut self, _: Rectangle) {}

        fn allocate_image(
            &mut self,
            _: &iced_core::image::Handle,
            _: impl FnOnce(Result<iced_core::image::Allocation, iced_core::image::Error>)
            + Send
            + 'static,
        ) {
        }
    }

    /// A field's focus, as iced's widgets keep it.
    struct Held(bool);

    impl Focusable for Held {
        fn is_focused(&self) -> bool {
            self.0
        }

        fn focus(&mut self) {
            self.0 = true;
        }

        fn unfocus(&mut self) {
            self.0 = false;
        }
    }

    /// A 100 by 30 field that reports its focus, `focused`, to an operation
    /// as a text input does, and draws nothing.
    struct Field {
        focused: bool,
    }

    impl Widget<(), Theme, Recorder> for Field {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(100.0), Length::Fixed(30.0))
        }

        fn layout(&mut self, _: &mut Tree, _: &Recorder, _: &layout::Limits) -> layout::Node {
            layout::Node::new(Size::new(100.0, 30.0))
        }

        fn draw(
            &self,
            _: &Tree,
            _: &mut Recorder,
            _: &Theme,
            _: &renderer::Style,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Rectangle,
        ) {
        }

        fn operate(
            &mut self,
            _: &mut Tree,
            layout: Layout<'_>,
            _: &Recorder,
            operation: &mut dyn Operation,
        ) {
            operation.focusable(None, layout.bounds(), &mut Held(self.focused));
        }
    }

    /// The field, `focused` or not, wrapped in [`crate::focus_ring()`] under
    /// `r` with a corner radius of 4, laid out at (10, 20), operated on, as
    /// iced's focus operations operate on the tree, and drawn: the quads it
    /// filled.
    fn drawn(r: &ResolvedTheme, focused: bool) -> Mapped<Vec<(Quad, Background)>> {
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(r, 4.0, Element::new(Field { focused }))?;
        let mut tree = Tree::new(&element);
        let mut recorder = Recorder::default();
        let node = element
            .as_widget_mut()
            .layout(
                &mut tree,
                &recorder,
                &layout::Limits::new(Size::ZERO, Size::new(500.0, 100.0)),
            )
            .move_to(iced_core::Point::new(10.0, 20.0));
        operated(&mut element, &mut tree, &node);
        element.as_widget().draw(
            &tree,
            &mut recorder,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &Rectangle::new(iced_core::Point::ORIGIN, Size::new(500.0, 100.0)),
        );
        Ok(recorder.0)
    }

    /// The bounds of the field of [`drawn`], grown by `by` on every side.
    fn grown(by: f32) -> Rectangle {
        Rectangle::new(
            iced_core::Point::new(10.0 - by, 20.0 - by),
            Size::new(100.0 + 2.0 * by, 30.0 + 2.0 * by),
        )
    }

    /// Under macos-tahoe (3 at -1), windows-11 (2 at +1, a second ring 1
    /// wide inside it) and adwaita (2 at -2, inset at the field's edge), in
    /// both schemes, a focused field is ringed by a quad: its bounds the
    /// field's grown by `offset + width`, its border `width` wide in the
    /// colour of `focus_ring.stroke`, its radius the field's 4 grown as
    /// much, its fill transparent; and where the theme states a second ring,
    /// by one more inside it: its bounds the field's grown by `offset`, its
    /// border the `focus_ring.inner_stroke`'s, its radius the field's 4
    /// grown by `offset`. An unfocused field is ringed by none. The
    /// geometry, with the keyboard rule off: the field is focused before any
    /// input, so windows-11's `focus_ring.trigger` is set to `None`.
    #[test]
    fn a_focused_field_is_ringed_by_the_themes_ring() -> TestResult {
        for preset in [Preset::MacosTahoe, Preset::Windows11, Preset::Adwaita] {
            for (scheme, mut r) in both(preset) {
                r.focus_ring.trigger = None;
                let at = format!("{preset:?} {scheme}");
                let (width, color) = stroke_of(&r.focus_ring.stroke)?;
                let offset = r.focus_ring.offset;
                let out = offset + width;
                let inner = ring_stroke(&r.focus_ring.inner_stroke, "focus_ring.inner_stroke")?;
                let quads = drawn(&r, true)?;
                assert_eq!(
                    quads.len(),
                    1 + usize::from(inner.is_some()),
                    "{at}: {quads:?}"
                );
                let (quad, background) = quads.first().copied().ok_or("the ring")?;
                assert_eq!(quad.bounds, grown(out), "{at}");
                assert_eq!(quad.border.width, width, "{at}");
                assert_eq!(quad.border.color, color, "{at}");
                assert_eq!(quad.border.radius, (4.0 + out).into(), "{at}");
                assert_eq!(background, Background::Color(Color::TRANSPARENT), "{at}");
                if let Some((inner_width, inner_color)) = inner {
                    let (quad, background) = quads.get(1).copied().ok_or("the second ring")?;
                    assert_eq!(quad.bounds, grown(offset), "{at}");
                    assert_eq!(quad.border.width, inner_width, "{at}");
                    assert_eq!(quad.border.color, inner_color, "{at}");
                    assert_eq!(quad.border.radius, (4.0 + offset).into(), "{at}");
                    assert_eq!(background, Background::Color(Color::TRANSPARENT), "{at}");
                }
                assert!(drawn(&r, false)?.is_empty(), "{at} unfocused");
            }
        }
        Ok(())
    }

    /// No ring is drawn where the theme states none: no stroke, a width of
    /// 0, and a width or offset that is not finite (macos-tahoe's ring so
    /// changed).
    #[test]
    fn no_ring_is_drawn_where_none_is_stated() -> TestResult {
        let tahoe = light(Preset::MacosTahoe);
        assert!(ring_look(&tahoe, 4.0)?.is_some());
        let mut none = tahoe.clone();
        none.focus_ring.stroke = Stroke::None;
        assert_eq!(ring_look(&none, 4.0)?, None, "no stroke");
        assert!(drawn(&none, true)?.is_empty(), "no stroke");
        for (width, offset) in [(0.0, 1.0), (f32::NAN, 1.0), (2.0, f32::INFINITY)] {
            let mut r = tahoe.clone();
            let Stroke::Uniform { width: w, .. } = &mut r.focus_ring.stroke else {
                return Err("macos-tahoe's ring stroke is uniform".into());
            };
            *w = width;
            r.focus_ring.offset = offset;
            assert_eq!(ring_look(&r, 4.0)?, None, "{width} at {offset}");
            assert!(drawn(&r, true)?.is_empty(), "{width} at {offset}");
        }
        Ok(())
    }

    /// A 100 by 30 field that keeps its focus in its own tree state, as a
    /// text input does, takes it on a left press and reports it to an
    /// operation.
    struct Clicked;

    impl Widget<(), Theme, Recorder> for Clicked {
        fn tag(&self) -> tree::Tag {
            tree::Tag::of::<Held>()
        }

        fn state(&self) -> tree::State {
            tree::State::new(Held(false))
        }

        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(100.0), Length::Fixed(30.0))
        }

        fn layout(&mut self, _: &mut Tree, _: &Recorder, _: &layout::Limits) -> layout::Node {
            layout::Node::new(Size::new(100.0, 30.0))
        }

        fn draw(
            &self,
            _: &Tree,
            _: &mut Recorder,
            _: &Theme,
            _: &renderer::Style,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Rectangle,
        ) {
        }

        fn update(
            &mut self,
            tree: &mut Tree,
            event: &Event,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Recorder,
            _: &mut dyn Clipboard,
            _: &mut Shell<'_, ()>,
            _: &Rectangle,
        ) {
            if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
                tree.state.downcast_mut::<Held>().focus();
            }
        }

        fn operate(
            &mut self,
            tree: &mut Tree,
            layout: Layout<'_>,
            _: &Recorder,
            operation: &mut dyn Operation,
        ) {
            operation.focusable(None, layout.bounds(), tree.state.downcast_mut::<Held>());
        }
    }

    /// `element` in `tree`, laid out as `node`, operated on by an operation
    /// that changes nothing.
    fn operated(
        element: &mut Element<'_, (), Theme, Recorder>,
        tree: &mut Tree,
        node: &layout::Node,
    ) {
        element.as_widget_mut().operate(
            tree,
            Layout::new(node),
            &Recorder::default(),
            &mut Probe::default(),
        );
    }

    /// `element` in `tree`, laid out as `node`, operated on by `operation`,
    /// and again by each operation its `finish` chains to, as iced's runtime
    /// runs one (iced_winit 0.14.0 `src/lib.rs:1745-1758`; iced_test 0.14.0
    /// `src/emulator.rs:195-205`): `focus_next` first counts the focusable
    /// widgets, then moves the focus.
    fn operate_chained(
        element: &mut Element<'_, (), Theme, Recorder>,
        tree: &mut Tree,
        node: &layout::Node,
        operation: impl Operation + 'static,
    ) {
        let mut current: Box<dyn Operation> = Box::new(operation);
        loop {
            element.as_widget_mut().operate(
                tree,
                Layout::new(node),
                &Recorder::default(),
                current.as_mut(),
            );
            let iced_core::widget::operation::Outcome::Chain(next) = current.finish() else {
                break;
            };
            current = next;
        }
    }

    /// `element` laid out in `tree` at the origin: its node.
    fn laid(element: &mut Element<'_, (), Theme, Recorder>, tree: &mut Tree) -> layout::Node {
        element.as_widget_mut().layout(
            tree,
            &Recorder::default(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 100.0)),
        )
    }

    /// `event` handed to `element` in `tree`, laid out as `node`.
    fn send(
        element: &mut Element<'_, (), Theme, Recorder>,
        tree: &mut Tree,
        node: &layout::Node,
        event: Event,
    ) {
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        element.as_widget_mut().update(
            tree,
            &event,
            Layout::new(node),
            mouse::Cursor::Unavailable,
            &Recorder::default(),
            &mut iced_core::clipboard::Null,
            &mut shell,
            &Rectangle::new(iced_core::Point::ORIGIN, Size::new(500.0, 100.0)),
        );
    }

    /// The quads `element` in `tree`, laid out as `node`, draws.
    fn painted(
        element: &Element<'_, (), Theme, Recorder>,
        tree: &Tree,
        node: &layout::Node,
    ) -> usize {
        let mut recorder = Recorder::default();
        element.as_widget().draw(
            tree,
            &mut recorder,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(node),
            mouse::Cursor::Unavailable,
            &Rectangle::new(iced_core::Point::ORIGIN, Size::new(500.0, 100.0)),
        );
        recorder.0.len()
    }

    /// The border colours of the quads `element` in `tree`, laid out as
    /// `node`, draws.
    fn ring_colors(
        element: &Element<'_, (), Theme, Recorder>,
        tree: &Tree,
        node: &layout::Node,
    ) -> Vec<Color> {
        let mut recorder = Recorder::default();
        element.as_widget().draw(
            tree,
            &mut recorder,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(node),
            mouse::Cursor::Unavailable,
            &Rectangle::new(iced_core::Point::ORIGIN, Size::new(500.0, 100.0)),
        );
        recorder
            .0
            .iter()
            .map(|(quad, _)| quad.border.color)
            .collect()
    }

    /// FR4: a wrapper given one ring for a focus that followed a key and
    /// another for a focus that followed none ([`FocusRing::keyed`], a
    /// part's own ring read at `FOCUS_VISIBLE` and at `FOCUSED`) draws the
    /// other after a left press, none where it shows for keyboard focus
    /// only, and the key's after a Tab, which a pointer move keeps.
    #[test]
    fn a_keyed_wrapper_draws_the_ring_of_the_focus_it_has() {
        use iced_core::widget::operation::focusable;
        let other = Color::from_rgb(0.1, 0.2, 0.9);
        let keyed = Color::from_rgb(0.9, 0.8, 0.1);
        let look = |color, keyboard_only| ring_look_from(color, 2.0, 1.0, 4.0, keyboard_only);
        for keyboard_only in [false, true] {
            let mut element: Element<'_, (), Theme, Recorder> = FocusRing::keyed(
                Element::new(Clicked),
                look(other, keyboard_only),
                look(keyed, false),
            )
            .into();
            let mut tree = Tree::new(&element);
            let node = laid(&mut element, &mut tree);
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            send(&mut element, &mut tree, &node, press);
            let clicked = if keyboard_only { vec![] } else { vec![other] };
            assert_eq!(
                ring_colors(&element, &tree, &node),
                clicked,
                "focused by a click, keyboard only {keyboard_only}"
            );
            operate_chained(&mut element, &mut tree, &node, focusable::unfocus());
            assert!(ring_colors(&element, &tree, &node).is_empty(), "unfocused");
            send(
                &mut element,
                &mut tree,
                &node,
                key(keyboard::Key::Named(keyboard::key::Named::Tab)),
            );
            operate_chained(&mut element, &mut tree, &node, focusable::focus_next());
            assert_eq!(
                ring_colors(&element, &tree, &node),
                vec![keyed],
                "focused after Tab, keyboard only {keyboard_only}"
            );
            let moved = Event::Mouse(mouse::Event::CursorMoved {
                position: iced_core::Point::new(5.0, 5.0),
            });
            send(&mut element, &mut tree, &node, moved);
            assert_eq!(
                ring_colors(&element, &tree, &node),
                vec![keyed],
                "a pointer move took the key's ring"
            );
        }
    }

    /// K949: a field ringed for keyboard focus alone, focused by Tab, shows
    /// no ring once the window has lost the OS's focus and got it back, the
    /// field keeping its own, and none after a click on it then; the next
    /// Tab focus rings it again.
    #[test]
    fn the_window_s_focus_regained_rings_nothing() {
        use iced_core::widget::operation::focusable;
        let color = Color::from_rgb(0.9, 0.8, 0.1);
        let mut element: Element<'_, (), Theme, Recorder> = FocusRing::new(
            Element::new(Clicked),
            ring_look_from(color, 2.0, 1.0, 4.0, true),
        )
        .into();
        let mut tree = Tree::new(&element);
        let node = laid(&mut element, &mut tree);
        let tab = || key(keyboard::Key::Named(keyboard::key::Named::Tab));
        send(&mut element, &mut tree, &node, tab());
        operate_chained(&mut element, &mut tree, &node, focusable::focus_next());
        assert_eq!(ring_colors(&element, &tree, &node), vec![color], "Tab");
        for (event, what) in [
            (window::Event::Unfocused, "the window lost the focus"),
            (window::Event::Focused, "the window has it back"),
        ] {
            send(&mut element, &mut tree, &node, Event::Window(event));
            assert!(ring_colors(&element, &tree, &node).is_empty(), "{what}");
        }
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        send(&mut element, &mut tree, &node, press);
        assert!(ring_colors(&element, &tree, &node).is_empty(), "a click");
        operate_chained(&mut element, &mut tree, &node, focusable::unfocus());
        send(&mut element, &mut tree, &node, tab());
        operate_chained(&mut element, &mut tree, &node, focusable::focus_next());
        assert_eq!(
            ring_colors(&element, &tree, &node),
            vec![color],
            "Tab again"
        );
    }

    /// The ring follows the focus as `update` moves it: under ios-13, whose
    /// ring shows any focus, a field focused by a left press is ringed, a
    /// pointer move asks nothing and changes nothing, and while the window
    /// has lost the OS's focus (`window::Event::Unfocused`) no ring is drawn
    /// though the field keeps its own, until the window has it back
    /// (`Focused`).
    #[test]
    fn the_ring_follows_the_focus_through_update() -> TestResult {
        let r = light(Preset::Ios13);
        assert_eq!(r.focus_ring.trigger, Some(FocusTrigger::Always));
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Clicked))?;
        let mut tree = Tree::new(&element);
        let node = laid(&mut element, &mut tree);
        assert_eq!(painted(&element, &tree, &node), 0, "unfocused at first");
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: iced_core::Point::new(5.0, 5.0),
        });
        send(&mut element, &mut tree, &node, moved);
        assert_eq!(
            painted(&element, &tree, &node),
            0,
            "a pointer move rings nothing"
        );
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        send(&mut element, &mut tree, &node, press);
        assert_eq!(painted(&element, &tree, &node), 1, "focused by the press");
        send(
            &mut element,
            &mut tree,
            &node,
            Event::Window(window::Event::Unfocused),
        );
        assert_eq!(
            painted(&element, &tree, &node),
            0,
            "the window lost the focus"
        );
        send(
            &mut element,
            &mut tree,
            &node,
            Event::Window(window::Event::Focused),
        );
        assert_eq!(painted(&element, &tree, &node), 1, "the window has it back");
        Ok(())
    }

    /// A 100 by 30 field that counts the operations it is handed, the
    /// wrapper's [`Probe`] among them.
    struct Asked(std::rc::Rc<std::cell::Cell<u32>>);

    impl Widget<(), Theme, Recorder> for Asked {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(100.0), Length::Fixed(30.0))
        }

        fn layout(&mut self, _: &mut Tree, _: &Recorder, _: &layout::Limits) -> layout::Node {
            layout::Node::new(Size::new(100.0, 30.0))
        }

        fn draw(
            &self,
            _: &Tree,
            _: &mut Recorder,
            _: &Theme,
            _: &renderer::Style,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Rectangle,
        ) {
        }

        fn operate(
            &mut self,
            _: &mut Tree,
            layout: Layout<'_>,
            _: &Recorder,
            operation: &mut dyn Operation,
        ) {
            self.0.set(self.0.get() + 1);
            operation.focusable(None, layout.bounds(), &mut Held(false));
        }
    }

    /// The field is asked again after the window events that move the OS's
    /// focus, `Focused` and `Unfocused`, and after no other: iced hands
    /// `update` a `RedrawRequested` on every frame (iced_winit 0.14.0
    /// `src/lib.rs:814-833`), and a resize or a move changes no focus. A frame
    /// asks the field that held the focus alone, not this one.
    #[test]
    fn only_the_windows_focus_events_ask_the_field_again() -> TestResult {
        let r = light(Preset::Windows11);
        let asked = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Asked(asked.clone())))?;
        let mut tree = Tree::new(&element);
        let node = laid(&mut element, &mut tree);
        let quiet = [
            window::Event::RedrawRequested(iced_core::time::Instant::now()),
            window::Event::Resized(Size::new(800.0, 600.0)),
            window::Event::Moved(iced_core::Point::new(5.0, 5.0)),
        ];
        for event in quiet {
            let before = asked.get();
            send(&mut element, &mut tree, &node, Event::Window(event.clone()));
            assert_eq!(asked.get(), before, "{event:?} asks the field");
        }
        for event in [window::Event::Unfocused, window::Event::Focused] {
            let before = asked.get();
            send(&mut element, &mut tree, &node, Event::Window(event.clone()));
            assert_eq!(asked.get(), before + 1, "{event:?} does not ask the field");
        }
        Ok(())
    }

    /// Laying the wrapper out hands its field no operation: the field is not
    /// placed yet, and a widget that records the bounds it is operated with
    /// (the showcases' layout dump) kept them at the origin, where the
    /// layout dump of the controller's parity run on d12398a8 found the
    /// iced Basic page's ring-wrapped fields (M9-172).
    #[test]
    fn laying_the_ring_out_asks_its_field_nothing() -> TestResult {
        let r = light(Preset::Windows11);
        let asked = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Asked(asked.clone())))?;
        let mut tree = Tree::new(&element);
        for _ in 0..3 {
            let _ = laid(&mut element, &mut tree);
        }
        assert_eq!(
            asked.get(),
            0,
            "the field was operated on as it was laid out"
        );
        Ok(())
    }

    /// A focused field keeps its focus where the theme changes between one
    /// that states no ring (windows-11 with its ring's stroke taken away)
    /// and one that rings it (windows-11 with the keyboard rule off, so a
    /// ring shows the focus whatever input gave it; its ring and the second
    /// ring inside it, two quads), both ways: [`crate::focus_ring()`]
    /// wraps the field whatever the theme states, so the tree keeps its shape
    /// and iced keeps the field's state (round 5 review, item 18 M4).
    #[test]
    fn the_focus_survives_a_theme_that_draws_no_ring() -> TestResult {
        let mut windows = light(Preset::Windows11);
        windows.focus_ring.trigger = None;
        let mut bare = windows.clone();
        bare.focus_ring.stroke = Stroke::None;
        assert_eq!(ring_look(&bare, 4.0)?, None, "the theme with no ring");
        for (first, second) in [(&windows, &bare), (&bare, &windows)] {
            let mut element: Element<'_, (), Theme, Recorder> =
                focus_ring(first, 4.0, Element::new(Clicked))?;
            let mut tree = Tree::new(&element);
            let node = laid(&mut element, &mut tree);
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            send(&mut element, &mut tree, &node, press);
            for theme in [second, &windows] {
                let mut next: Element<'_, (), Theme, Recorder> =
                    focus_ring(theme, 4.0, Element::new(Clicked))?;
                tree.diff(&next);
                let node = laid(&mut next, &mut tree);
                operated(&mut next, &mut tree, &node);
                element = next;
            }
            let node = laid(&mut element, &mut tree);
            assert_eq!(
                painted(&element, &tree, &node),
                2,
                "the field focused under the first theme lost its focus through the second"
            );
        }
        Ok(())
    }

    /// Where the view replaces the field with a widget of another kind, whose
    /// new state holds no focus, the ring goes: a focused field's ring goes
    /// once the tree holds the other widget in its place. Under windows-11
    /// with the keyboard rule off, so a ring shows the focus whatever input
    /// gave it (its ring and the second ring inside it, two quads).
    #[test]
    fn a_replaced_field_loses_the_ring() -> TestResult {
        let mut r = light(Preset::Windows11);
        r.focus_ring.trigger = None;
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Field { focused: true }))?;
        let mut tree = Tree::new(&element);
        let node = laid(&mut element, &mut tree);
        operated(&mut element, &mut tree, &node);
        assert_eq!(
            painted(&element, &tree, &node),
            2,
            "the focused field is ringed"
        );
        let mut replaced: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Clicked))?;
        tree.diff(&replaced);
        let node = laid(&mut replaced, &mut tree);
        assert_eq!(
            painted(&replaced, &tree, &node),
            0,
            "the unfocused widget in the field's place is ringed"
        );
        Ok(())
    }

    /// A key press of `key`, with no modifier held.
    fn key(key: keyboard::Key) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        })
    }

    /// Where the theme says keyboard only (windows-11), a field a left press
    /// focuses draws no ring, nor after a key while it keeps that focus;
    /// unfocused, then focused by `focus_next` after
    /// a Tab, it is ringed, and a pointer move keeps the ring; unfocused
    /// again and focused by a left press, it draws none.
    #[test]
    fn where_the_theme_says_keyboard_only_a_click_draws_no_ring() -> TestResult {
        use iced_core::widget::operation::focusable;
        let r = light(Preset::Windows11);
        assert_eq!(r.focus_ring.trigger, Some(FocusTrigger::KeyboardOnly));
        let mut element: Element<'_, (), Theme, Recorder> =
            focus_ring(&r, 4.0, Element::new(Clicked))?;
        let mut tree = Tree::new(&element);
        let node = laid(&mut element, &mut tree);
        let press = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        send(&mut element, &mut tree, &node, press());
        assert_eq!(painted(&element, &tree, &node), 0, "focused by a click");
        send(
            &mut element,
            &mut tree,
            &node,
            key(keyboard::Key::Character("a".into())),
        );
        assert_eq!(
            painted(&element, &tree, &node),
            0,
            "a key while the click's focus holds"
        );
        operate_chained(&mut element, &mut tree, &node, focusable::unfocus());
        send(
            &mut element,
            &mut tree,
            &node,
            key(keyboard::Key::Named(keyboard::key::Named::Tab)),
        );
        operate_chained(&mut element, &mut tree, &node, focusable::focus_next());
        assert_eq!(painted(&element, &tree, &node), 2, "focused after Tab");
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: iced_core::Point::new(5.0, 5.0),
        });
        send(&mut element, &mut tree, &node, moved);
        assert_eq!(
            painted(&element, &tree, &node),
            2,
            "a pointer move took the ring"
        );
        operate_chained(&mut element, &mut tree, &node, focusable::unfocus());
        assert_eq!(painted(&element, &tree, &node), 0, "unfocused");
        send(&mut element, &mut tree, &node, press());
        assert_eq!(
            painted(&element, &tree, &node),
            0,
            "focused by a click again"
        );
        Ok(())
    }

    /// Under kde-breeze, which says keyboard only, the field focused before
    /// the wrapper saw any input draws no quad.
    #[test]
    fn a_field_focused_before_any_input_shows_no_ring_where_keyboard_only() -> TestResult {
        for (scheme, r) in both(Preset::KdeBreeze) {
            assert_eq!(
                r.focus_ring.trigger,
                Some(FocusTrigger::KeyboardOnly),
                "{scheme}"
            );
            assert!(ring_look(&r, 4.0)?.is_some(), "{scheme}");
            assert!(drawn(&r, true)?.is_empty(), "{scheme}");
        }
        Ok(())
    }

    /// A modifier key pressed alone is no key (windows-11): a field focused
    /// through `operate` after Shift or Control draws no ring, one after Tab
    /// draws it (its ring and the second ring inside it, two quads), and so
    /// does one after Tab and then Shift alone: a modifier leaves the answer
    /// as it is, it is not the pointer.
    #[test]
    fn a_modifier_key_alone_is_no_key() -> TestResult {
        use iced_core::widget::operation::focusable;
        use keyboard::key::Named;
        let r = light(Preset::Windows11);
        let runs: [(&[Named], usize); 4] = [
            (&[Named::Shift], 0),
            (&[Named::Control], 0),
            (&[Named::Tab], 2),
            (&[Named::Tab, Named::Shift], 2),
        ];
        for (keys, rings) in runs {
            let mut element: Element<'_, (), Theme, Recorder> =
                focus_ring(&r, 4.0, Element::new(Clicked))?;
            let mut tree = Tree::new(&element);
            let node = laid(&mut element, &mut tree);
            for named in keys {
                send(
                    &mut element,
                    &mut tree,
                    &node,
                    key(keyboard::Key::Named(*named)),
                );
            }
            operate_chained(&mut element, &mut tree, &node, focusable::focus_next());
            assert_eq!(painted(&element, &tree, &node), rings, "{keys:?}");
        }
        Ok(())
    }

    /// A 1 px underline in #3daee9, its centre line `offset` below `text`.
    fn underline(offset: f32) -> UnderlineLook {
        UnderlineLook {
            color: Color::from_rgb8(0x3d, 0xae, 0xe9),
            width: 1.0,
            offset,
            keyboard_only: false,
            timeout_ms: None,
            motion: None,
            exit: None,
        }
    }

    /// The device row and the first and last device columns of `line`'s
    /// rectangle at `scale`, and its colour's alpha.
    fn device(line: (Rectangle, Color), scale: f32) -> (i32, i32, i32, f32) {
        let (bounds, color) = line;
        let at = |logical: f32| (logical * scale).round() as i32;
        let (top, bottom) = (at(bounds.y), at(bounds.y + bounds.height));
        assert_eq!(bottom - top, 1, "one device row: {bounds:?}");
        (top, at(bounds.x), at(bounds.x + bounds.width) - 1, color.a)
    }

    /// Below scale 1 the focus underline is one device row on
    /// floor(scale × centre) at alpha scale (rule A of the ruling on scales
    /// below 1; probes P18 and P21c): the tab's line of kde-more.md K252,
    /// its centres 24, 25, 26, 28, 31 and 32 on rows 18, 18, 19, 21, 23, 24
    /// at 0.75 and 12, 12, 13, 14, 15, 16 at 0.5. It runs from the column
    /// holding the box's left edge to the one holding its right edge (P21d,
    /// K341): "First" of K164 (box 26 to 54) on 19 to 40 at 0.75 and 13 to
    /// 27 at 0.5, 18 to 37 at 0.7, 15 to 32 at 0.6; a box 500 to 560 at a
    /// bar's end 560 on 450 to 503 at 0.9, cut by the bar's span (K341 right
    /// to left; part 2, section 4); at 1 and 2 as before, 26 to 54 and 51 to 108 on whole
    /// rows. In #3daee9 over the window's #eff0f1 it shows #6abeeb at 0.75
    /// and #96cfed at 0.5, P18's pixels.
    #[test]
    fn an_underline_below_a_pixel_is_one_row_at_its_share() {
        crate::scale::with_raster(Some(RasterRule::QtRaster), underlines_below_a_pixel);
    }

    /// [`an_underline_below_a_pixel_is_one_row_at_its_share`] under Qt's
    /// raster rule, as kde-breeze states it.
    fn underlines_below_a_pixel() {
        let clip = Rectangle::new(Point::ORIGIN, Size::new(300.0, 60.0));
        let text =
            |bottom: f32| Rectangle::new(Point::new(26.0, bottom - 14.0), Size::new(28.0, 14.0));
        for (centre, rows) in [
            (24.0, (18, 12)),
            (25.0, (18, 12)),
            (26.0, (19, 13)),
            (28.0, (21, 14)),
            (31.0, (23, 15)),
            (32.0, (24, 16)),
        ] {
            for (scale, row) in [(0.75, rows.0), (0.5, rows.1)] {
                let line = underline(3.0).line(text(centre - 3.0), clip, scale);
                let (top, ..) = device(line.unwrap_or_default(), scale);
                assert_eq!(top, row, "centre {centre} at {scale}");
            }
        }
        let first = text(23.0);
        for (scale, want) in [
            (0.75, (19, 19, 40, 0.75)),
            (0.7, (18, 18, 37, 0.7)),
            (0.6, (15, 15, 32, 0.6)),
            (0.5, (13, 13, 27, 0.5)),
        ] {
            let line = underline(3.0).line(first, clip, scale).unwrap_or_default();
            assert_eq!(device(line, scale), want, "at {scale}");
        }
        let bar = Rectangle::new(Point::ORIGIN, Size::new(560.0, 60.0));
        let last = Rectangle::new(Point::new(500.0, 9.0), Size::new(60.0, 14.0));
        let line = underline(3.0).line(last, bar, 0.9).unwrap_or_default();
        let (_, from, to, _) = device(line, 0.9);
        assert_eq!((from, to), (450, 503), "K341 at the bar's end");
        let line = underline(3.0).line(first, clip, 1.0).unwrap_or_default();
        assert_eq!(
            line.0,
            Rectangle::new(Point::new(26.0, 26.0), Size::new(29.0, 1.0))
        );
        assert_eq!(line.1.a, 1.0);
        let line = underline(3.0).line(first, clip, 2.0).unwrap_or_default();
        assert_eq!(
            line.0,
            Rectangle::new(Point::new(25.5, 25.5), Size::new(29.0, 1.0))
        );
        let ground = [0xef_u8, 0xf0, 0xf1].map(f32::from);
        let line = [0x3d_u8, 0xae, 0xe9].map(f32::from);
        for (scale, want) in [(0.75, [0x6a_u8, 0xbe, 0xeb]), (0.5, [0x96, 0xcf, 0xed])] {
            let mixed = line
                .iter()
                .zip(ground)
                .map(|(line, ground)| line * scale + ground * (1.0 - scale));
            for (got, want) in mixed.zip(want) {
                assert!(
                    (got - f32::from(want)).abs() <= 1.0,
                    "at {scale}: {got} for {want}"
                );
            }
        }
    }

    /// The expander's focus line below 1 (kde-more.md K201; probes P18 and
    /// P21c): a title's box 24 to 109 wide and 2 to 20 high, the line's
    /// centre 2 below it, row 16 and columns 18 to 81 at 0.75 and row 11,
    /// columns 12 to 54 at 0.5, where the rounding of each edge left no
    /// row, and on floor(22 × scale) at every scale; collapsed, the header
    /// 22 high, the line on floor(scale × (top + 22)) shows only where that
    /// row lies in the widget's device span (the ruling on scales below 1,
    /// part 2, section 4: K201 and K205): at the top, rows 19, 17, 16 at
    /// 0.9, 0.8, 0.75, 8 at 0.4 (columns 9 to 43, #a8d6ee over #eff0f1; the
    /// second amendment, F10) and 6 at 0.3, none at 0.7, 0.6, 0.5, 0.2; a
    /// check box's 22 high at 50, rows 64 at 0.9 and 57 at 0.8, none at
    /// 0.75, 0.7, 0.6, 0.5.
    #[test]
    fn the_expanders_line_below_a_pixel_is_cut_by_the_header_as_kdes() {
        crate::scale::with_raster(Some(RasterRule::QtRaster), expander_lines_below_a_pixel);
    }

    /// [`the_expanders_line_below_a_pixel_is_cut_by_the_header_as_kdes`]
    /// under Qt's raster rule, as kde-breeze states it.
    fn expander_lines_below_a_pixel() {
        let title = Rectangle::new(Point::new(24.0, 2.0), Size::new(85.0, 18.0));
        let open = Rectangle::new(Point::ORIGIN, Size::new(300.0, 100.0));
        let line = underline(2.0);
        for (scale, want) in [(0.75, (16, 18, 81, 0.75)), (0.5, (11, 12, 54, 0.5))] {
            let drawn = line.line(title, open, scale).unwrap_or_default();
            assert_eq!(device(drawn, scale), want, "at {scale}");
        }
        let scales = [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2];
        for (scale, row) in scales.into_iter().zip([19, 17, 16, 15, 13, 11, 8, 6, 4]) {
            let drawn = line.line(title, open, scale).unwrap_or_default();
            assert_eq!(device(drawn, scale).0, row, "expanded at {scale}");
        }
        let header = Rectangle::new(Point::ORIGIN, Size::new(300.0, 22.0));
        let check = Rectangle::new(Point::new(0.0, 50.0), Size::new(300.0, 22.0));
        let label = Rectangle::new(Point::new(24.0, 52.0), Size::new(85.0, 18.0));
        let at_top = [
            Some(19),
            Some(17),
            Some(16),
            None,
            None,
            None,
            Some(8),
            Some(6),
            None,
        ];
        let at_fifty = [Some(64), Some(57), None, None, None, None];
        let drawn = line.line(title, header, 0.4).unwrap_or_default();
        assert_eq!(device(drawn, 0.4), (8, 9, 43, 0.4), "collapsed at 0.4");
        let ground = [0xef_u8, 0xf0, 0xf1].map(f32::from);
        let mixed = [0x3d_u8, 0xae, 0xe9]
            .map(f32::from)
            .iter()
            .zip(ground)
            .map(|(line, ground)| line * 0.4 + ground * 0.6)
            .zip([0xa8_u8, 0xd6, 0xee])
            .all(|(got, want)| (got - f32::from(want)).abs() <= 1.0);
        assert!(mixed, "#a8d6ee at 0.4");
        for (i, scale) in scales.into_iter().enumerate() {
            let row = |text, clip| {
                line.line(text, clip, scale)
                    .map(|drawn| device(drawn, scale).0)
            };
            assert_eq!(row(title, header), at_top[i], "collapsed at {scale}");
            if let Some(want) = at_fifty.get(i) {
                assert_eq!(row(label, check), *want, "a check box at {scale}");
            }
        }
    }

    /// The expander's line of [`the_expanders_line_below_a_pixel_is_cut_by_the_header_as_kdes`]
    /// in a scroll area that has moved its content up by 13: its rows from
    /// the window's origin are those of the expander at the top, on whole
    /// device rows, 16 expanded and collapsed at 0.75, and none collapsed
    /// at 0.7.
    #[test]
    fn an_underline_in_a_scroll_area_lies_on_the_windows_rows() {
        let moved = 13.0;
        let down = |r: Rectangle| Rectangle {
            y: r.y + moved,
            ..r
        };
        let title = down(Rectangle::new(Point::new(24.0, 2.0), Size::new(85.0, 18.0)));
        let open = down(Rectangle::new(Point::ORIGIN, Size::new(300.0, 100.0)));
        let header = down(Rectangle::new(Point::ORIGIN, Size::new(300.0, 22.0)));
        let line = underline(2.0);
        let (scale, hidden) = (0.75_f32, 0.7_f32);
        let on_row = |clip: Rectangle| {
            let drawn = line.line(title, clip, scale).unwrap_or_default().0;
            let row = (drawn.y - moved) * scale;
            assert!(
                (row - 16.0).abs() < 1e-3,
                "row {row} at {scale} in {clip:?}"
            );
        };
        crate::scale::with_scrolled(moved, || {
            on_row(open);
            on_row(header);
            assert_eq!(
                line.line(title, header, hidden),
                None,
                "collapsed at {hidden}"
            );
        });
    }
}
