//! A part's box as its theme states it (0.8.3 spec, the gpui part, G1):
//! [`PartFrame`] paints a part's outer shadows, its fill, its line and its
//! inner shadows, and picks the look at rest, hovered or pressed while it
//! is painted.
//!
//! gpui's list of shadows (`Styled::shadow`) can neither cut the part's box
//! out of its outer shadows nor round a spread layer's corners: it paints
//! each layer under the whole box, and grows the box by the spread but not
//! its corners (gpui `window.rs`, `Window::paint_drop_shadows`). Its shader
//! misses the Gaussian at the corners, too ([`mesh`]). The painter here
//! draws the outer shadows as CSS Backgrounds and Borders Level 3 §6.1
//! draws a box shadow, as a mesh of quads outside the part.

mod cast;
mod curve;
mod fades;
mod gradient;
mod line;
mod mesh;
mod motion;
pub(super) mod off_place;
mod passes;
mod ring;
mod sized;
mod spot;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corners, DispatchPhase, Div, Edges, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels,
    StyleRefinement, Styled, Window, canvas, div, point, px,
};
use gpui_base::{Interpolate, Presence, TransitionState};
use native_theme::{
    CornerCurve, Paint, PartClip, PartStated, PartStyle, RasterRule, ShadowLayer, Stroke,
    StrokeAlign, StrokeSide, WidgetState,
};

#[cfg(all(test, feature = "gpui-fast"))]
pub(crate) use cast::take_casts;
pub(crate) use fades::{Clocks, Crossing, Fading, Group, MIXED, Runs, Tint};
use gradient::{Gradient, fill_layers, laid};
pub(crate) use gradient::{LayerFade, has_gradients, painted_fill, painted_state_fill};
use mesh::{DeviceBox, MeshLayer};
use motion::mix;
pub(crate) use motion::{Fade, Motion};
pub(crate) use passes::Passes;
use ring::{Ring, device_mask};
pub(crate) use spot::{Ground, Place, Spot, SpotFade};

use crate::{Mapped, StrokeSides, Unmapped};

/// `part`'s shadow layers as gpui takes them, the back one first. `None`:
/// the theme says nothing (`SHADOWS` unset), the toolkit's own stays. Empty:
/// the theme states that there is none (the bit set, no list). gpui's blur
/// radius is the Gaussian's sigma, half the model's `blur`. For a style
/// refinement's `box_shadow`; a [`PartFrame`] paints the list as the theme
/// states it, which gpui's list cannot (this module's docs).
#[must_use]
pub fn shadows_of(part: &PartStyle) -> Option<Vec<BoxShadow>> {
    crate::shadows_of(part)
}

/// `part`'s stroke side by side, top, right, bottom, left: each side's
/// colour and width where it draws a line, `None` on a side that draws
/// none, and on every side where the theme states no stroke. A side painted
/// in layers draws its fallback colour (0.8.0 spec §10, rule 2).
///
/// # Errors
///
/// [`Unmapped`] at `home` where a side is painted in gradients alone, which
/// have no single colour for gpui to paint.
pub fn stroke_sides_of(part: &PartStyle, home: &'static str) -> Mapped<[Option<(Hsla, f32)>; 4]> {
    Ok(crate::stroke_sides(part, home)?.unwrap_or_default())
}

/// `state` with HOVER while the pointer is over the part. A disabled part
/// (DISABLED) takes it only where it `answers` the pointer: where the theme
/// states how its toolkit's widget behaves, the widget's `interaction`, whose
/// disabled parts Qt draws hovered (kde-more.md K275 (1), K479); elsewhere
/// it stays at rest, as gpui-component's disabled parts take no hover style
/// (`list/list_item.rs`, `ListItem::render`).
pub(crate) fn under_pointer(state: WidgetState, answers: bool) -> WidgetState {
    if answers || !state.contains(WidgetState::DISABLED) {
        state | WidgetState::HOVER
    } else {
        state
    }
}

/// A part's looks: at `state`, and with HOVER and with PRESSED added to it.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameParts {
    /// The look at rest.
    pub rest: PartStyle,
    /// The look under the pointer.
    pub hovered: PartStyle,
    /// The look from a press on it until the button is up.
    pub pressed: PartStyle,
}

impl FrameParts {
    /// The part `part` gives at `state`, and at `state` with HOVER and with
    /// PRESSED added.
    pub fn of(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> Self {
        Self {
            rest: part(state),
            hovered: part(state | WidgetState::HOVER),
            pressed: part(state | WidgetState::PRESSED),
        }
    }

    /// [`FrameParts::of`] with the press under the pointer that makes it: the
    /// pressed look is the one at HOVER and PRESSED, the pointer being over
    /// the part it presses, as gpui refines a pressed element's `active`
    /// style over its `hover` one (gpui 0.3.0 `elements/div.rs`) and Breeze
    /// draws a pressed part's hover line too; the theme's own answer at both
    /// states decides the look.
    pub(crate) fn pointed(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> Self {
        Self {
            pressed: part(state | WidgetState::HOVER | WidgetState::PRESSED),
            ..Self::of(state, part)
        }
    }

    /// The looks of a disabled part: at `state`, which has DISABLED, and
    /// under the pointer at [`under_pointer`]'s. A press changes nothing of
    /// it.
    pub(crate) fn inert(
        state: WidgetState,
        answers: bool,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> Self {
        let hovered = part(under_pointer(state, answers));
        Self {
            rest: part(state),
            pressed: hovered.clone(),
            hovered,
        }
    }

    /// The looks of a part a key holds down, for an answering frame: at
    /// `state` with PRESSED and without HOVER while the pointer is away, as
    /// a key press sets no hover (Breeze draws its hover line on the
    /// pointer alone: `kde-measure/c7-open/` Q10), and with HOVER added
    /// while the pointer is over it.
    pub(crate) fn held(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> Self {
        let pressed = state | WidgetState::PRESSED;
        Self {
            rest: part(pressed),
            hovered: part(pressed | WidgetState::HOVER),
            pressed: part(pressed | WidgetState::HOVER),
        }
    }
}

/// Which of the three looks a [`PartFrame`] shows in this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameLook {
    /// At rest.
    Rest,
    /// Under the pointer.
    Hovered,
    /// From a press on it until the button is up.
    Pressed,
}

/// A box drawn as its part states it; the content is its child, styled as a
/// `div` is ([`Styled`], [`ParentElement`]), and lies over the box.
///
/// From the back to the front it paints the part's outer shadows, cut out
/// of its box; its fill; its line; and its inner shadows
/// (`Window::paint_inset_shadows`). The line lies inside the box whatever
/// its alignment, which says where the fill ends: under the whole line at
/// `Inside`, at its centre line at `Center`, at its inner edge at
/// `Outside`. One narrower than a device pixel is drawn one device pixel
/// wide at its share of it. One line on all four sides is gpui's border;
/// any other is one quad per side that draws one (L28). Beside a round
/// corner a line on all four sides is gpui's border too, the one its left
/// and right or its top and bottom side share, and a side of another colour
/// or width (Windows' darker lower edge, a focused field's thicker one) is
/// its own on its own edge alone; of a stroke of other sides the prevailing
/// line is drawn, or the part is [`Unmapped`] where it has none. A fill in
/// linear gradients is
/// gpui's gradient between each two of their stops, laid over the layers
/// below; one with more than two stops only where it runs along a side. A
/// continuous corner (`CornerCurve::Continuous`) is a path of its own, its
/// outer shadows round the same curve, an inner one round the circle of its
/// radius. The part's `opacity` fades what the
/// frame paints; the content's own parts state their own. What the part
/// leaves unstated is not painted: no fill, no line, no shadow, square
/// corners.
pub struct PartFrame {
    looks: Looks,
    told: Option<FrameLook>,
    appear: Option<ElementId>,
    /// [`PartFrame::shown_by`]'s.
    share: Option<f32>,
    /// [`PartFrame::faded_by`]'s, 1 where nothing round it fades it.
    around: f32,
    /// [`PartFrame::casting`]'s.
    cast: Vec<BoxShadow>,
    /// [`PartFrame::inked_by`]'s.
    ink: f32,
    /// [`PartFrame::sized`]'s.
    size: Option<f32>,
    content: Div,
    hitbox: Option<Hitbox>,
    pressed: Option<Rc<Cell<bool>>>,
    shared: Option<FramePointer>,
    /// The looks whose line is drawn in place of the frame's own
    /// ([`PartFrame::line_of`]).
    held_line: Option<Looks>,
    /// An indicator's passes, whose fills and lines are painted in place of
    /// the looks' ([`PartFrame::in_passes`]).
    passes: Option<Passes>,
    /// The fades the part states ([`PartFrame::fading`]).
    fading: Option<Fading>,
    /// The colour the content is lettered in ([`PartFrame::tinting`]).
    tint: Option<Tint>,
    /// The box with round top corners it is drawn inside
    /// ([`PartFrame::within`]).
    within: Option<Within>,
    /// What lies round the frame, its round corners drawn again over the
    /// content in, and where the frame's paint leaves what the element that
    /// draws them paints ([`PartFrame::corners_over`]).
    ground: Option<(Hsla, CornersSlot)>,
    /// Whether its looks are drawn off its place by their margins
    /// ([`PartFrame::off_its_place`]).
    off_place: bool,
    /// [`PartFrame::circle_in_a_square`]'s.
    circle: bool,
}

/// What [`PartFrame::corners_over`]'s element paints, which the frame's
/// paint leaves there: the frame's bounds, the ground, the look painted and
/// how far it is shown.
type CornersSlot = Rc<RefCell<Option<(Bounds<Pixels>, Hsla, Look, Option<f32>)>>>;

/// A box whose top corners are round, and their radius, asked when a
/// [`PartFrame`] inside it is painted ([`PartFrame::within`]); `None` while
/// there is none.
pub(crate) type Within = Rc<dyn Fn() -> Option<(Bounds<Pixels>, Pixels)>>;

/// The pointer an answering [`PartFrame`] follows, shared with an element
/// round it: the hitbox the frame answers and its press. The frame lays the
/// hitbox where the slot holds none ([`PartFrame::sharing`]); an element
/// that lays one before the frame ([`pointer_area`]) makes the frame answer
/// that region. An element round the frame asks [`FramePointer::look`] in
/// its own paint, which runs after every prepaint, and gets the look the
/// frame shows a moment later.
#[derive(Clone, Default)]
pub(crate) struct FramePointer {
    hitbox: Rc<RefCell<Option<Hitbox>>>,
    pressed: Rc<RefCell<Option<Rc<Cell<bool>>>>>,
    through_keys: bool,
    outside: Outside,
}

/// A part of a frame's hitbox it does not answer, set by an element laid
/// out after it ([`FramePointer::outside`]): the pointer there neither
/// hovers nor presses it, and its press goes on to what lies under it.
pub(crate) type Outside = Rc<Cell<Option<Bounds<Pixels>>>>;

/// Whether `hitbox` is hovered at a point `outside` does not hold.
fn answers(hitbox: &Hitbox, outside: &Outside, window: &Window) -> bool {
    hitbox.is_hovered(window)
        && !outside
            .get()
            .is_some_and(|away| away.contains(&window.mouse_position()))
}

impl FramePointer {
    /// A pointer that stays over its hitbox after a key press, which
    /// `Hitbox::is_hovered` takes it away at: a row of an item view, hovered
    /// until the pointer leaves it. Only after a key: GPUI Fast's hover hold
    /// after the wheel stays.
    pub(crate) fn through_keys() -> Self {
        Self {
            through_keys: true,
            ..Self::default()
        }
    }

    /// Whether the last input was a key this pointer stays through.
    fn by_keys(&self, window: &Window) -> bool {
        self.through_keys && window.last_input_was_keyboard()
    }

    /// A pointer whose frame does not answer the part of the hitbox
    /// `outside` holds, which an element laid out after the frame sets in
    /// its prepaint.
    pub(crate) fn away(outside: Outside) -> Self {
        Self {
            outside,
            ..Self::default()
        }
    }

    /// The part of the hitbox the frame does not answer ([`Outside`]).
    fn outside(&self) -> Outside {
        self.outside.clone()
    }

    /// Which of the three looks the frame that shares this slot shows:
    /// pressed from a press on its hitbox until the button is up, else
    /// hovered (`Hitbox::is_hovered`, [`Self::through_keys`]), else at rest.
    pub(crate) fn look(&self, window: &Window) -> FrameLook {
        let pressed = self.pressed.borrow().as_ref().is_some_and(|p| p.get());
        if pressed {
            FrameLook::Pressed
        } else if self.hitbox.borrow().as_ref().is_some_and(|hitbox| {
            answers(hitbox, &self.outside, window)
                || (self.by_keys(window) && hitbox.should_handle_scroll(window))
        }) {
            FrameLook::Hovered
        } else {
            FrameLook::Rest
        }
    }

    /// The flags the pointer adds to the state of the frame showing
    /// `picked`: `HOVER` with `PRESSED` only where it is over the hitbox.
    fn flags(&self, picked: FrameLook, window: &Window) -> WidgetState {
        let pointed = || {
            let hitbox = self.hitbox.borrow();
            hitbox
                .as_ref()
                .is_some_and(|h| answers(h, &self.outside, window))
        };
        match picked {
            FrameLook::Rest => WidgetState::NONE,
            FrameLook::Hovered => WidgetState::HOVER,
            FrameLook::Pressed if pointed() => WidgetState::HOVER | WidgetState::PRESSED,
            FrameLook::Pressed => WidgetState::PRESSED,
        }
    }
}

/// An absolute box over the whole of its parent that lays the hitbox of
/// `pointer` in its prepaint, so a frame sharing `pointer` and laid out
/// after it answers the parent's whole region, less what
/// [`FramePointer::outside`] takes from it: a check box's indicator hovered
/// and pressed with the pointer on the box or its label, as KDE's check box
/// answers the pointer on its label and not past its text (kde-more.md
/// K111, K1072).
pub(crate) fn pointer_area(pointer: &FramePointer) -> impl IntoElement + use<> {
    let pointer = pointer.clone();
    canvas(
        move |bounds, window, _| {
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            *pointer.hitbox.borrow_mut() = Some(hitbox);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// [`pointer_area`] for each of `pointers`, over the whole of its parent: a
/// press in it also presses their frames where an element over them keeps the
/// press to itself, as gpui-base's slider's thumb does its own (gpui-base
/// `slider.rs`, `SliderThumb`). Each frame ends its press itself.
pub(crate) fn pressed_area<const N: usize>(
    pointers: [FramePointer; N],
) -> impl IntoElement + use<N> {
    canvas(
        move |bounds, window, _| {
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            for pointer in &pointers {
                *pointer.hitbox.borrow_mut() = Some(hitbox.clone());
            }
            (hitbox, pointers)
        },
        |_, (hitbox, pointers), window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                for pointer in &pointers {
                    if answers(&hitbox, &pointer.outside, window)
                        && let Some(pressed) = pointer.pressed.borrow().as_ref()
                        && !pressed.replace(true)
                    {
                        window.refresh();
                    }
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The looks a frame picks from.
enum Looks {
    One(Box<Look>),
    Three {
        id: ElementId,
        rest: Box<Look>,
        hovered: Box<Look>,
        pressed: Box<Look>,
    },
}

impl PartFrame {
    /// One look, for a part that does not answer the pointer by itself.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at `home` where the part states what gpui cannot
    /// draw: a fill in gradients alone one of which is not drawn (a radial
    /// one, a blend mode, a slant of three stops), a side in gradients
    /// alone, a concentric corner, a round corner beside sides of
    /// different lines that make none round the box and have no
    /// prevailing one ([`Stroke::prevailing`]), an opacity that is not
    /// finite, or an outer shadow whose numbers are not finite or whose mesh
    /// passes its bound round an empty box at scale 1 (8 MiB, as iced's
    /// painter). A transition whose parameters draw no curve is none of
    /// them: the part then changes at once
    /// ([`transitions_unmapped`](super::transitions_unmapped)).
    pub fn new(part: &PartStyle, home: &'static str) -> Mapped<Self> {
        Ok(Self::with(Looks::One(Box::new(Look::of(part, home)?))))
    }

    /// Three looks, picked when it is painted: pressed from a press on it
    /// until the button is up, else hovered (`Hitbox::is_hovered`), else at
    /// rest. Between two looks the colours are mixed over the new look's
    /// `transition`; with 0 ms or none stated the look changes at once, and
    /// so it does where the application asks for less motion
    /// (`App::reduce_motion`). A part that states fades of its own
    /// (`PartStyle::fades`) goes by its `transition` here all the same: the
    /// three looks do not tell the states its fades mix, which this
    /// connector's widgets read of the theme.
    ///
    /// # Errors
    ///
    /// As [`PartFrame::new`], for any of the three.
    pub fn answering(
        id: impl Into<ElementId>,
        parts: &FrameParts,
        home: &'static str,
    ) -> Mapped<Self> {
        Ok(Self::with(Looks::Three {
            id: id.into(),
            rest: Box::new(Look::of(&parts.rest, home)?),
            hovered: Box::new(Look::of(&parts.hovered, home)?),
            pressed: Box::new(Look::of(&parts.pressed, home)?),
        }))
    }

    /// Three looks, the one shown told by its owner, which follows the
    /// pointer itself (a resize handle's band, a scroll bar's handle): the
    /// frame lays no hitbox of its own and listens to nothing. Between two
    /// looks the colours are mixed as [`PartFrame::answering`] mixes them.
    ///
    /// # Errors
    ///
    /// As [`PartFrame::new`], for any of the three.
    pub(crate) fn told(
        id: impl Into<ElementId>,
        parts: &FrameParts,
        look: FrameLook,
        home: &'static str,
    ) -> Mapped<Self> {
        let mut frame = Self::answering(id, parts, home)?;
        frame.told = Some(look);
        Ok(frame)
    }

    /// Fades in by the part's `transition` when it is first drawn: a panel.
    /// The shadow fades with the panel and never shows through it; one a
    /// widget here casts where the theme states none fades by the cube of the
    /// share as well, as gpui-component's (`popover.rs`).
    #[must_use]
    pub fn appearing(mut self, id: impl Into<ElementId>) -> Self {
        self.appear = Some(id.into());
        self
    }

    /// Drawn at `share` of its opacity, its shadow and its content with it,
    /// as [`appearing`](Self::appearing) draws it on its way: for a panel
    /// whose owner samples both its ways, in and out.
    #[must_use]
    pub(super) fn shown_by(mut self, share: f32) -> Self {
        self.share = Some(share.clamp(0.0, 1.0));
        self
    }

    /// Drawn in an element of the opacity `around`, which gpui lays over what
    /// the frame paints and gives no one to read: its shadow is cut out of a
    /// fill seen through by it, too.
    #[must_use]
    pub(super) fn faded_by(mut self, around: f32) -> Self {
        self.around = around.clamp(0.0, 1.0);
        self
    }

    /// Casts [`casting`](Self::casting)'s shadows at `share` of their ink.
    #[must_use]
    pub(super) fn inked_by(mut self, share: f32) -> Self {
        self.ink = share.clamp(0.0, 1.0);
        self
    }

    /// Casts `shadows` where `part`, the frame's, leaves its shadow unstated
    /// ([`Look::cast`]); a stated one, none too, stands.
    #[must_use]
    pub(super) fn casting(mut self, part: &PartStyle, shadows: Vec<BoxShadow>) -> Self {
        if !part.stated.contains(PartStated::SHADOWS) {
            self.cast = shadows;
        }
        self
    }

    /// Painted at `size` of its size about its middle, its content laid as
    /// ever and painted cut off at the box ([`sized`]), the pointer where
    /// both are laid; at its full size where `None`.
    #[must_use]
    pub(super) fn sized(mut self, size: Option<f32>) -> Self {
        self.size = size;
        self
    }

    /// Drawn with circular corners, whatever curve the theme states, where it
    /// is laid as wide as it is high and its radii reach half its side: a
    /// continuous corner cut there is no quarter of a circle.
    #[must_use]
    pub(super) fn circle_in_a_square(mut self) -> Self {
        self.circle = true;
        self
    }

    /// Which of the three looks it shows in this frame: asked while
    /// painting; a frame of one look is always at [`FrameLook::Rest`].
    pub fn look(&self, window: &Window) -> FrameLook {
        if let Some(told) = self.told {
            return told;
        }
        self.answered().look(window)
    }

    /// The pointer this frame answers, its hitbox and its press in this
    /// frame alone.
    fn answered(&self) -> FramePointer {
        FramePointer {
            hitbox: Rc::new(RefCell::new(self.hitbox.clone())),
            pressed: Rc::new(RefCell::new(self.pressed.clone())),
            through_keys: self.shared.as_ref().is_some_and(|p| p.through_keys),
            outside: self.outside(),
        }
    }

    /// The part of its hitbox it does not answer, the shared pointer's.
    fn outside(&self) -> Outside {
        self.shared
            .as_ref()
            .map_or_else(Outside::default, FramePointer::outside)
    }

    /// Follows the pointer through `pointer`, shared with an element round
    /// it: the frame answers the hitbox the slot holds when it is laid out,
    /// else lays its own there, and puts its press there
    /// ([`FramePointer`]).
    #[must_use]
    pub(crate) fn sharing(mut self, pointer: &FramePointer) -> Self {
        self.shared = Some(pointer.clone());
        self
    }

    /// Rounds the fill by `corners`, the radii of its own outline
    /// (`MessageWidget::fill_corners`), where a theme states them; else they
    /// are the part's less the line's share.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] for corners that cannot be drawn.
    pub(super) fn fill_corners(
        mut self,
        corners: Option<&native_theme::Corners>,
        home: &'static str,
    ) -> Mapped<Self> {
        let Some(corners) = corners else {
            return Ok(self);
        };
        let own = super::ring_corners(corners, home)?;
        if !own.iter().all(|radius| radius.is_finite()) {
            return Err(Unmapped(home));
        }
        match &mut self.looks {
            Looks::One(look) => look.fill_radii = Some(own),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => {
                for look in [rest, hovered, pressed] {
                    look.fill_radii = Some(own);
                }
            }
        }
        Ok(self)
    }

    /// Fills its looks with `fills`, at rest, hovered and pressed, in place
    /// of the part's own: the colours its widget's look holds, which are not
    /// the part's where the widget is faded over its ground or takes the
    /// toolkit's for one the theme does not state. The gradients over them
    /// are the part's own in what `fade`, the widget's own fade of its fill,
    /// makes of them ([`Gradient::toned`]).
    #[must_use]
    pub(super) fn filled(mut self, fills: [Hsla; 3], fade: impl Fn(Hsla) -> Hsla) -> Self {
        let paint = |look: &mut Look, fill: Hsla| {
            look.fill = Some(fill);
            for gradient in &mut look.gradients {
                *gradient = gradient.toned(&fade);
            }
        };
        let [at_rest, under_pointer, while_pressed] = fills;
        match &mut self.looks {
            Looks::One(look) => paint(look, at_rest),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => {
                paint(rest, at_rest);
                paint(hovered, under_pointer);
                paint(pressed, while_pressed);
            }
        }
        self
    }

    /// Its line alone, with no fill, no gradient and no shadow: laid over
    /// what another frame of the same part draws.
    #[must_use]
    pub(super) fn line_only(mut self) -> Self {
        let line = |look: &mut Look| {
            look.fill = None;
            look.gradients.clear();
            look.shadows.clear();
        };
        match &mut self.looks {
            Looks::One(look) => line(look),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => [rest, hovered, pressed]
                .into_iter()
                .for_each(|look| line(look)),
        }
        self
    }

    /// Draws every side's line in what `colour` makes of its own, as
    /// [`filled`](Self::filled) its fill.
    #[must_use]
    pub(super) fn lined(mut self, colour: impl Fn(Hsla) -> Hsla) -> Self {
        let line = |look: &mut Look| {
            for (own, _) in look.sides.iter_mut().flatten() {
                *own = colour(*own);
            }
        };
        match &mut self.looks {
            Looks::One(look) => line(look),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => [rest, hovered, pressed]
                .into_iter()
                .for_each(|look| line(look)),
        }
        self
    }

    /// Draws each side's line in its colour of `colours`, top, right, bottom,
    /// left, as [`lined`](Self::lined) draws them all in one.
    #[must_use]
    pub(super) fn lined_by_side(mut self, colours: [Hsla; 4]) -> Self {
        let line = |look: &mut Look| {
            for (side, colour) in look.sides.iter_mut().zip(colours) {
                if let Some((own, _)) = side {
                    *own = colour;
                }
            }
        };
        match &mut self.looks {
            Looks::One(look) => line(look),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => [rest, hovered, pressed]
                .into_iter()
                .for_each(|look| line(look)),
        }
        self
    }

    /// Draws the line of `other` at the look this frame shows (at rest,
    /// hovered or pressed), its colours and widths unfaded, in place of
    /// this frame's own, while the fill and the rest fade as before: a
    /// check box's line stays the unchecked one while its check changes, as
    /// Breeze's does (`kde-measure/keys-and-marks`, 2026-12-15).
    #[must_use]
    pub(crate) fn line_of(mut self, other: Self) -> Self {
        self.held_line = Some(other.looks);
        self
    }

    /// Paints the fills and the lines of `passes`, an indicator's, with the
    /// pointer as this frame has it, in place of its looks' own, which
    /// change at once.
    #[must_use]
    pub(crate) fn in_passes(mut self, passes: Passes) -> Self {
        self.passes = Some(passes);
        self
    }

    /// Goes from look to look by `fading`, the fades its part states, in
    /// place of its looks' transitions; `None` where it states none.
    #[must_use]
    pub(crate) fn fading(mut self, fading: Option<Fading>) -> Self {
        self.fading = fading;
        self
    }

    /// An answering frame that paints nothing of its own, for one that
    /// [tints](Self::tinting) what it holds.
    pub(crate) fn clear(id: impl Into<ElementId>) -> Self {
        let look = || {
            Box::new(Look {
                fill: None,
                gradients: Vec::new(),
                sides: StrokeSides::default(),
                align: StrokeAlign::Inside,
                radii: [0.0; 4],
                continuous: false,
                fill_radii: None,
                shadows: Vec::new(),
                opacity: 1.0,
                motion: None,
                by_fades: false,
                fine: false,
                qt_corners: false,
                around: 1.0,
                inset: None,
                margin: Some([0.0; 4]),
                home: "",
            })
        };
        Self::with(Looks::Three {
            id: id.into(),
            rest: look(),
            hovered: look(),
            pressed: look(),
        })
    }

    /// Letters what an answering frame holds in `tint`, the colour of an
    /// icon by the fades it states, as it is painted: for a
    /// [`Mark::in_text_colour`](super::Mark::in_text_colour).
    #[must_use]
    pub(crate) fn tinting(mut self, tint: Tint) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Drawn inside the box `within` gives, whose top corners are round, as
    /// it is painted: where the part of the frame shown (the content mask)
    /// reaches one of those corners, its own corner there is as round, and
    /// where the frame runs on past the mask at that corner's side it is
    /// drawn up to the mask's edge.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at the part's home where a look has a line along its
    /// top, left or right side, which would run square past a round corner
    /// or stand at the mask's edge in place of its own.
    pub(crate) fn within(mut self, within: Within) -> Mapped<Self> {
        self.rounds_its_top()?;
        self.within = Some(within);
        Ok(self)
    }

    /// Its round corners drawn again over the content, over `ground`, what
    /// lies round the frame: at each round corner what lies past the line's
    /// inner edge (a square row reaching into the corner) is covered, past
    /// the box's curve in `ground` and on the line in the line over the fill
    /// over `ground`, as the frame drew them before the content. Only a look
    /// of one line colour on quarter circles, one look painted (no passes,
    /// [`PartFrame::corners_drawable`]); any other is left as drawn. The
    /// corners are drawn by the element given beside the frame, a child of
    /// the frame to put after the content and before what lies over the
    /// corners, as a focus ring round the frame does: the frame's paint
    /// hands it the look it shows.
    pub(crate) fn corners_over(mut self, ground: Hsla) -> (Self, AnyElement) {
        let slot: CornersSlot = Rc::default();
        self.ground = Some((ground, slot.clone()));
        let layer = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let taken = slot.borrow_mut().take();
                if let Some((bounds, ground, look, shown)) = taken {
                    look.paint_corners_over(bounds, ground, shown, window);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
        .into_any_element();
        (self, layer)
    }

    /// Whether [`PartFrame::corners_over`] draws the corners of every look
    /// the frame may show: painted in no passes, not inside a box with round
    /// top corners ([`PartFrame::within`]), and each look, its line where
    /// another look's is drawn in its place ([`PartFrame::line_of`]),
    /// without a shadow or a gradient, its corners circular, and with one
    /// line round it or none. A corner that the box it is painted on makes
    /// a quarter ellipse is told only there, and left as drawn.
    pub(crate) fn corners_drawable(&self) -> bool {
        let of = |looks: &Looks| -> Vec<Look> {
            match looks {
                Looks::One(look) => vec![(**look).clone()],
                Looks::Three {
                    rest,
                    hovered,
                    pressed,
                    ..
                } => vec![(**rest).clone(), (**hovered).clone(), (**pressed).clone()],
            }
        };
        let mut looks = of(&self.looks);
        if let Some(held) = &self.held_line {
            for (look, line) in looks.iter_mut().zip(of(held)) {
                look.sides = line.sides;
            }
        }
        self.passes.is_none()
            && self.within.is_none()
            && looks.iter().all(|look| {
                look.shadows.is_empty()
                    && look.gradients.is_empty()
                    && !look.continuous
                    && (look.sides.iter().all(Option::is_none) || look.ring().is_some())
            })
    }

    /// Whether it can be drawn inside a box whose top corners are round
    /// ([`PartFrame::within`]).
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at the part's home where a look has a line along its
    /// top, left or right side.
    pub(crate) fn rounds_its_top(&self) -> Mapped<()> {
        let looks: Vec<&Look> = match &self.looks {
            Looks::One(look) => vec![look],
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => vec![rest, hovered, pressed],
        };
        match looks.into_iter().find(|look| !look.rounds_its_top()) {
            Some(look) => Err(Unmapped(look.home)),
            None => Ok(()),
        }
    }

    /// The frame of `looks`, its content's box rounded as the look at rest,
    /// which a focus ring over the frame follows (`FocusRing::draw`).
    fn with(looks: Looks) -> Self {
        let (Looks::One(rest) | Looks::Three { rest, .. }) = &looks;
        let content = rounded(div(), rest.radii);
        Self {
            looks,
            told: None,
            appear: None,
            share: None,
            around: 1.0,
            cast: Vec::new(),
            ink: 1.0,
            size: None,
            content,
            hitbox: None,
            pressed: None,
            shared: None,
            held_line: None,
            passes: None,
            fading: None,
            tint: None,
            within: None,
            ground: None,
            off_place: false,
            circle: false,
        }
    }

    /// The flags the pointer adds to the state of this frame showing
    /// `picked` ([`FramePointer::flags`]): always `HOVER` with `PRESSED`
    /// where the look is told, its owner's press being the pointer's.
    fn pointer(&self, picked: FrameLook, window: &Window) -> WidgetState {
        if self.told.is_some() && picked == FrameLook::Pressed {
            return WidgetState::HOVER | WidgetState::PRESSED;
        }
        self.answered().flags(picked, window)
    }

    /// Paints the look at rest on `bounds`, which gpui's layout would first
    /// put on device pixels.
    #[cfg(test)]
    pub(super) fn paint_at(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        self.rest().paint(bounds, None, None, window);
    }

    /// The look at rest.
    fn rest(&self) -> &Look {
        match &self.looks {
            Looks::One(look) => look,
            Looks::Three { rest, .. } => rest,
        }
    }
}

/// `part` with its corners, `radius` where it leaves them unstated.
pub(super) fn or_rounded(mut part: PartStyle, radius: f32) -> PartStyle {
    if !part.stated.contains(PartStated::CORNERS) {
        part.corners = native_theme::Corners::uniform(radius);
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// `part` with its fill, `colour` where it leaves it unstated.
pub(super) fn or_filled(mut part: PartStyle, colour: Hsla) -> PartStyle {
    if !part.stated.contains(PartStated::FILL) {
        let gpui::Rgba { r, g, b, a } = colour.into();
        part.fill = Paint::solid(native_theme::Color::new(r, g, b, a));
        part.stated |= PartStated::FILL;
    }
    part
}

/// `part` with its line in `colour` on every side it draws one on, as wide
/// as it is; where it draws none, a line 1 px wide all round, as
/// gpui-component's fields have (`input/input.rs`, `Input::render`).
pub(super) fn lined_in(mut part: PartStyle, colour: Hsla) -> PartStyle {
    let gpui::Rgba { r, g, b, a } = colour.into();
    let colour = native_theme::Color::new(r, g, b, a);
    let side = |own: &StrokeSide| StrokeSide {
        width: own.width,
        paint: match own.paint {
            Paint::None => Paint::None,
            _ => Paint::solid(colour),
        },
    };
    part.stroke = match &part.stroke {
        Stroke::Uniform { width, align, .. } if *width > 0.0 => {
            Stroke::uniform_aligned(*width, colour, *align)
        }
        Stroke::Complex(own) => Stroke::sides(
            side(&own.top),
            side(&own.right),
            side(&own.bottom),
            side(&own.left),
            own.align,
        ),
        _ => Stroke::uniform(1.0, colour),
    };
    part.stated |= PartStated::STROKE;
    part
}

/// The distance of a part's content from the edge of its box, top, right,
/// bottom, left: its padding, `own` on a side it leaves unstated, inside its
/// line, which a [`PartFrame`] draws inside the box.
pub(super) fn padding_inside(part: &PartStyle, own: [f32; 4], home: &'static str) -> [f32; 4] {
    let mut sides = [0.0; 4];
    let stated = crate::padding_of(part);
    let bands = super::button::bands_inside(part, home);
    for (((side, stated), own), band) in sides.iter_mut().zip(stated).zip(own).zip(bands) {
        *side = (stated.unwrap_or(own) + band.unwrap_or_default()).max(0.0);
    }
    sides
}

/// `element` with the corner radii top left, top right, bottom right, bottom
/// left.
pub(super) fn rounded<E: Styled>(element: E, radii: [f32; 4]) -> E {
    let [top_left, top_right, bottom_right, bottom_left] = radii.map(|r| px(r.max(0.0)));
    element
        .rounded_tl(top_left)
        .rounded_tr(top_right)
        .rounded_br(bottom_right)
        .rounded_bl(bottom_left)
}

impl Styled for PartFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        self.content.style()
    }
}

impl ParentElement for PartFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

/// What a frame keeps from one frame to the next: whether a press on it
/// holds, and its colours on their way to the look it shows.
#[derive(Clone, Default)]
struct Memory {
    pressed: Rc<Cell<bool>>,
    colours: TransitionState<Look>,
    /// How far each fade the part states is on ([`Fading`], [`Passes`]).
    clocks: Clocks,
    /// The theme the colours were last drawn under
    /// ([`crate::NativeTheme::shown`]).
    theme: Option<(u64, bool)>,
}

/// The theme shown ([`crate::NativeTheme::shown`]), which what a part keeps
/// from frame to frame is dropped with: a new one is drawn at once.
pub(crate) fn theme_shown(cx: &App) -> Option<(u64, bool)> {
    use crate::ActiveNativeTheme as _;
    cx.native_theme().map(|nt| nt.shown(cx))
}

/// A [`PartFrame`]'s content laid out, and the share of its appearing fade
/// passed, where it appears.
pub struct Laid {
    content: AnyElement,
    shown: Option<f32>,
}

/// An answering [`PartFrame`]'s colours on their way to the look it shows,
/// and the clocks of its fades.
pub struct Colours(Option<(TransitionState<Look>, Clocks)>);

impl Element for PartFrame {
    type RequestLayoutState = Laid;
    type PrepaintState = Colours;

    fn id(&self) -> Option<ElementId> {
        match &self.looks {
            Looks::One(_) => None,
            Looks::Three { id, .. } => Some(id.clone()),
        }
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
        let mut content = std::mem::replace(&mut self.content, div());
        let appearing = self.appear.clone().map(|id| {
            Presence::new(id, true)
                .transition(Motion::policy(self.rest().motion))
                .sample(window, cx)
                .progress
        });
        let shown = appearing.or(self.share);
        if let Some(shown) = shown {
            let style = content.style();
            style.opacity = Some(style.opacity.map_or(shown, |own| own * shown));
        }
        let mut content = content.into_any_element();
        let layout = content.request_layout(window, cx);
        (layout, Laid { content, shown })
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let colours = match (&self.looks, id) {
            (Looks::Three { .. }, Some(id)) => {
                let theme = theme_shown(cx);
                let memory = window.with_element_state(id, |memory: Option<Memory>, _| {
                    let mut memory = memory.unwrap_or_default();
                    // A new theme is drawn at once, its colours not faded to.
                    if memory.theme != theme {
                        memory.colours = TransitionState::default();
                        memory.theme = theme;
                    }
                    (memory.clone(), memory)
                });
                if self.told.is_none() {
                    let laid = self
                        .shared
                        .as_ref()
                        .and_then(|shared| shared.hitbox.borrow().clone());
                    let hitbox = laid
                        .unwrap_or_else(|| window.insert_hitbox(bounds, HitboxBehavior::Normal));
                    if let Some(shared) = &self.shared {
                        *shared.hitbox.borrow_mut() = Some(hitbox.clone());
                        *shared.pressed.borrow_mut() = Some(memory.pressed.clone());
                    }
                    self.hitbox = Some(hitbox);
                    self.pressed = Some(memory.pressed);
                    if let Some(fading) = &self.fading {
                        fading.wait(self.answered(), &memory.clocks);
                    }
                }
                Some((memory.colours, memory.clocks))
            }
            _ => None,
        };
        laid.content.prepaint(window, cx);
        Colours(colours)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        colours: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let picked = self.look(window);
        let mut look = match &self.looks {
            Looks::One(look) => Look::clone(look),
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => {
                let target = Look::clone(match picked {
                    FrameLook::Rest => rest,
                    FrameLook::Hovered => hovered,
                    FrameLook::Pressed => pressed,
                });
                match (&colours.0, &self.passes, &self.fading) {
                    (Some((_, clocks)), None, Some(fading)) => {
                        let pointer = self.pointer(picked, window);
                        fading.look(target, pointer, clocks, window, cx)
                    }
                    (Some((colours, _)), None, None) => {
                        let policy = Motion::policy(target.change());
                        colours.sample(target, policy, window, cx).value
                    }
                    _ => target,
                }
            }
        };
        if let Some(held) = &self.held_line {
            let line = match held {
                Looks::One(look) => look,
                Looks::Three {
                    rest,
                    hovered,
                    pressed,
                    ..
                } => match picked {
                    FrameLook::Rest => rest,
                    FrameLook::Hovered => hovered,
                    FrameLook::Pressed => pressed,
                },
            };
            look.sides = line.sides;
            look.align = line.align;
        }
        let looks = match &self.passes {
            Some(passes) => {
                let pointer = self.pointer(picked, window);
                let clocks = colours.0.as_ref().map(|(_, clocks)| clocks);
                passes.looks(&look, pointer, clocks, window, cx)
            }
            None => vec![look],
        };
        let mask = sized::mask(bounds, self.size, window);
        let bounds = sized::painted(bounds, self.size, window);
        let mut looks: Vec<Look> = looks.into_iter().map(|l| l.sized(self.size)).collect();
        let (bounds, top) = match self.within.as_ref().and_then(|within| within()) {
            Some((outer, radius)) => RoundTop::of(bounds, outer, radius, window),
            None => (bounds, None),
        };
        if self.circle {
            for look in &mut looks {
                look.continuous = look.continuous && !look.fills_a_square(bounds);
            }
        }
        let qt_corners = qt_corners(cx);
        let clip = RoundClip::current(cx);
        if let Some((ground, slot)) = &self.ground {
            let over = match (looks.as_slice(), &top) {
                ([look], None) => Some(Look {
                    qt_corners,
                    ..look.clone()
                }),
                _ => None,
            };
            *slot.borrow_mut() = over.map(|look| (bounds, *ground, look, laid.shown));
        }
        for look in &mut looks {
            look.qt_corners = qt_corners;
            look.around = self.around;
        }
        if let Some(look) = looks.first().filter(|_| !self.cast.is_empty()) {
            look.cast(&self.cast, self.ink, bounds, laid.shown, window);
        }
        for mut look in looks {
            if let Some(top) = &top {
                top.shape(&mut look);
            }
            let bounds = match look.margin.filter(|_| self.off_place) {
                Some(margin) => off_place::drawn_box(bounds, margin),
                None => bounds,
            };
            look.paint(bounds, laid.shown, clip, window);
        }
        if let (Some(hitbox), Some(pressed)) = (self.hitbox.clone(), self.pressed.clone()) {
            listen(hitbox, (pressed, self.outside()), picked, window);
        }
        let lettered = match (&self.tint, &colours.0) {
            (Some(tint), Some((_, clocks))) => {
                let pointer = self.pointer(picked, window);
                tint.colour(pointer, clocks, window, cx)
            }
            _ => None,
        };
        let lettered = lettered.map(|colour| gpui::TextStyleRefinement {
            color: Some(colour),
            ..Default::default()
        });
        window.with_text_style(lettered, |window| {
            window.with_content_mask(mask, |window| laid.content.paint(window, cx));
        });
    }
}

/// The listeners of an answering frame, as gpui's `div` has them for its
/// hover and active styles (gpui `elements/div.rs`, `Interactivity::paint`):
/// a press on it holds until the button is up anywhere, and its view is
/// drawn again only where the look `shown` changes.
fn listen(
    hitbox: Hitbox,
    (pressed, outside): (Rc<Cell<bool>>, Outside),
    shown: FrameLook,
    window: &mut Window,
) {
    {
        let pressed = pressed.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
            if phase == DispatchPhase::Capture && pressed.get() {
                pressed.set(false);
                window.refresh();
            }
        });
    }
    {
        let (hitbox, outside) = (hitbox.clone(), outside.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
            if phase == DispatchPhase::Bubble
                && !window.default_prevented()
                && event.button == MouseButton::Left
                && answers(&hitbox, &outside, window)
            {
                pressed.set(true);
                if shown != FrameLook::Pressed {
                    window.refresh();
                }
            }
        });
    }
    let view = window.current_view();
    let was_hovered = shown == FrameLook::Hovered;
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture
            && shown != FrameLook::Pressed
            && answers(&hitbox, &outside, window) != was_hovered
        {
            cx.notify(view);
        }
    });
}

/// One look of a part, as a frame paints it.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    fill: Option<Hsla>,
    /// The linear gradients over the fill, the lowest first.
    gradients: Vec<Gradient>,
    sides: StrokeSides,
    align: StrokeAlign,
    /// Top left, top right, bottom right, bottom left.
    radii: [f32; 4],
    /// Whether the corners are continuous, not circular ([`curve`]).
    continuous: bool,
    /// The fill's own corner radii, in the same order, where they are not
    /// the box's less the line's share ([`PartFrame::fill_corners`]).
    fill_radii: Option<[f32; 4]>,
    /// The model's list, the front one first.
    shadows: Vec<ShadowLayer>,
    opacity: f32,
    /// The part's `transition`, which a panel appears by and, where it
    /// states no fades, its looks change by ([`Look::change`]).
    motion: Option<Motion>,
    /// Whether the theme states fades for the part, none of them too
    /// (`PartStyle::stated_fades`).
    by_fades: bool,
    /// Whether a fill that ends within a device pixel is drawn as a path
    /// that ends there, not as a whole pixel's share of it: on a ring 1 px
    /// wide that share shows outside the line.
    fine: bool,
    /// Whether an over-long corner radius is cut per axis, as Qt's
    /// `drawRoundedRect` cuts it, where the theme states Qt's painter
    /// (`layout.raster_rule` `QtRaster`, [`RoundBox::inside`]); set where
    /// the look is painted.
    qt_corners: bool,
    /// The opacity of the element round the part ([`PartFrame::faded_by`]);
    /// set where the look is painted.
    around: f32,
    /// How far inside the box the line's centre line lies, where the theme
    /// states it (`PartStyle::stroke_inset`); `None`: half the line's width.
    inset: Option<f32>,
    /// The part's margin ([`off_place::margin_of`]), which a frame drawn off
    /// its place paints it by.
    margin: Option<[f32; 4]>,
    /// The part's place in the theme model, which a shadow left out while
    /// painting is reported at ([`dropped_shadows`]).
    home: &'static str,
}

impl Look {
    /// Whether `bounds` are a square, to half a pixel, and its corners' radii
    /// at least half its side.
    fn fills_a_square(&self, bounds: Bounds<Pixels>) -> bool {
        let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
        let half = width.min(height) / 2.0;
        (width - height).abs() < 0.5 && self.radii.iter().all(|radius| *radius >= half)
    }

    fn of(part: &PartStyle, home: &'static str) -> Mapped<Self> {
        let radii = if part.stated.contains(PartStated::CORNERS) {
            super::ring_corners(&part.corners, home)?
        } else {
            [0.0; 4]
        };
        if !radii.iter().all(|radius| radius.is_finite()) {
            return Err(Unmapped(home));
        }
        let (sides, stroke) = Self::sides_of(part, radii, home)?;
        let inset = match part.stroke_inset {
            Some(inset) if !inset.is_finite() => return Err(Unmapped(home)),
            inset => inset,
        };
        // A clip that cuts a line is not drawn here: the line would keep
        // what lies outside the box (`PartStyle::clip`).
        for (_, width) in sides.into_iter().flatten() {
            if clipped_band(width, inset, part.clip, home)?
                != clipped_band(width, inset, None, home)?
            {
                return Err(Unmapped(home));
            }
        }
        if !part.opacity.is_finite() {
            return Err(Unmapped(home));
        }
        let shadows = if part.stated.contains(PartStated::SHADOWS) {
            part.shadows.as_deref().unwrap_or_default().to_vec()
        } else {
            Vec::new()
        };
        let continuous = part.stated.contains(PartStated::CORNERS)
            && part.corners.curve == CornerCurve::Continuous;
        if !shadows_fit(radii, continuous, &shadows) {
            return Err(Unmapped(home));
        }
        let (fill, gradients) = fill_layers(part, home)?;
        Ok(Self {
            fill,
            gradients,
            sides,
            align: align_of(&stroke),
            radii,
            continuous,
            fill_radii: None,
            shadows,
            opacity: part.opacity.clamp(0.0, 1.0),
            motion: Motion::drawn(part.transition),
            by_fades: part.stated_fades().is_some(),
            fine: false,
            qt_corners: false,
            around: 1.0,
            inset,
            margin: off_place::margin_of(part),
            home,
        })
    }

    /// Whether its top corners can be drawn round and its sides cut
    /// ([`PartFrame::within`]): no line along its top, left or right side.
    fn rounds_its_top(&self) -> bool {
        let [top, right, _, left] = self.sides;
        top.is_none() && right.is_none() && left.is_none()
    }

    /// What a frame that draws no fades goes to this look by: the part's
    /// transition, and at once where the theme states fades for it, which
    /// its transition then stays out of (native-theme's shared
    /// specification §2.5, R13).
    fn change(&self) -> Option<Motion> {
        self.motion.filter(|_| !self.by_fades)
    }

    /// The lines of `part`'s sides and the stroke they come from. Beside a
    /// round corner of `radii`, sides that make no [`Ring`] are drawn as the
    /// stroke's prevailing line ([`Stroke::prevailing`], the gpui spec's §10
    /// rule 2), where it reduces to one; where it does not, the part is not
    /// mapped. Square corners keep each side's.
    fn sides_of(
        part: &PartStyle,
        radii: [f32; 4],
        home: &'static str,
    ) -> Mapped<(StrokeSides, Stroke)> {
        let sides = stroke_sides_of(part, home)?;
        if Ring::of(&sides).is_some() {
            return Ok((sides, part.stroke.clone()));
        }
        let [top, right, bottom, left] = sides;
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let rounded_beside_a_line = [
            (top_left, top, left),
            (top_right, top, right),
            (bottom_right, bottom, right),
            (bottom_left, bottom, left),
        ]
        .into_iter()
        .any(|(radius, a, b)| radius > 0.0 && (a.is_some() || b.is_some()));
        if !rounded_beside_a_line {
            return Ok((sides, part.stroke.clone()));
        }
        let stroke = part.stroke.prevailing();
        let mut prevailing = part.clone();
        prevailing.stroke = stroke.clone();
        let sides = stroke_sides_of(&prevailing, home)?;
        Ring::of(&sides)
            .map(|_| (sides, stroke))
            .ok_or(Unmapped(home))
    }

    /// The line as one round the box; `None` for one drawn side by side: no
    /// [`Ring`], or one of several lines on a square box, whose sides are
    /// a quad each.
    fn ring(&self) -> Option<Ring> {
        let round = self.radii.iter().any(|radius| *radius > 0.0);
        Ring::of(&self.sides).filter(|ring| round || ring.of_one_line())
    }

    /// Paints the look on the part's edge `bounds`, faded by its opacity
    /// and by `shown`, the share of an appearing fade passed, inside `clip`
    /// where painting is inside one ([`Look::paint_within`]).
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        shown: Option<f32>,
        clip: Option<RoundClip>,
        window: &mut Window,
    ) {
        let fade = match shown {
            Some(shown) => (self.opacity * shown).clamp(0.0, 1.0),
            None => self.opacity,
        };
        if fade <= 0.0 {
            return;
        }
        let faded = |colour: Hsla| Hsla {
            a: colour.a * fade,
            ..colour
        };
        if let Some(clip) = clip
            && self.paint_within(bounds, clip, &faded, window)
        {
            return;
        }
        let scale = window.scale_factor();
        // The radii as the box takes them ([`RoundBox::inside`]): a pill's
        // stated radius is far larger than any box, and gpui draws a quad
        // whose radius passes half its side as nothing.
        let outline = RoundBox::new(bounds, self.radii, self.qt_corners).curving(self.continuous);
        let border = self.ring();
        let under = self.under(fade, scale);
        paint_outer_shadows(outline, &self.shadows, under, fade, self.home, window);
        // A corner that is a quarter ellipse, on the outline or on the
        // line's path, and a continuous one are drawn by paths: gpui's quad
        // takes one radius.
        let round = outline.circular().filter(|_| {
            border.is_none_or(|ring| self.stroked(&ring, bounds, scale).0.circular().is_some())
        });
        // The line lies on its own box, the part's moved by its inset
        // ([`Look::line_offsets`]); its fill ends as its centre line lies
        // from the part's edge ([`Look::fill_ends`]).
        let by = self.line_offsets();
        let Some(radii) = round else {
            self.paint_fill(bounds, None, &faded, window);
            match border {
                Some(ring) => self.stroke_line(&ring, bounds, &faded, window),
                None => self.paint_bands(moved(bounds, by), &faded, window),
            }
            // gpui's inner shadow takes one radius per corner: a continuous
            // one's circle, and for a quarter ellipse left out, and reported.
            match outline.even() {
                Some(radii) => {
                    self.paint_inner(moved(bounds, by), adjusted(radii, by), &faded, window);
                }
                None if self.shadows.iter().any(|layer| layer.inset) => drop_shadows(self.home),
                None => {}
            }
            return;
        };
        let (line_box, line_radii) = (moved(bounds, by), adjusted(radii, by));
        if let Some(ring) = border {
            let (colour, width) = (ring.colour, ring.width);
            // gpui lays a quad's border over its background, which reaches
            // the quad's edge: a line inside the fill is the fill's own
            // quad's. A fill that ends under the line is a quad of its own,
            // and so is one with corners of its own or with gradients over
            // it. Else an opaque line of
            // the fill's colour is the fill, drawn to the edge: of two quads
            // the pixels a round corner's arc crosses would show the ground
            // between them, and a line over the fill would be the darker of
            // the two while the part fades.
            let ends_at_the_edge =
                !matches!(self.align, StrokeAlign::Center | StrokeAlign::Outside);
            let of_its_corners = self.fill_radii.is_none() && self.gradients.is_empty();
            let of_one_colour = of_its_corners
                && ring.of_one_line()
                && self.fill == Some(colour)
                && colour.a >= 1.0
                && width * scale >= 1.0;
            let widths = if of_one_colour {
                [0.0; 4]
            } else {
                ring.widths()
            };
            let background = if of_its_corners && (ends_at_the_edge || of_one_colour) {
                self.fill.map(faded).unwrap_or_default()
            } else {
                self.paint_fill(bounds, Some(radii), &faded, window);
                gpui::transparent_black()
            };
            ring.each(line_box, scale, window, |colour, width, window| {
                window.paint_quad(
                    gpui::fill(line_box, background)
                        .corner_radii(corners(line_radii))
                        .border_widths(edges(widths))
                        .border_color(faded(pixel_share(colour, width, scale))),
                );
            });
        } else {
            self.paint_fill(bounds, Some(radii), &faded, window);
            self.paint_bands(line_box, &faded, window);
        }
        self.paint_inner(line_box, line_radii, &faded, window);
    }

    /// Paints the inner shadows within the line on `line_box`, as CSS's
    /// padding box, its corners rounded by `line_radii`.
    fn paint_inner(
        &self,
        line_box: Bounds<Pixels>,
        line_radii: [f32; 4],
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        let inner_layers: Vec<BoxShadow> = self
            .shadows
            .iter()
            .rev()
            .filter(|layer| layer.inset)
            .map(|layer| BoxShadow {
                color: faded(crate::hsla(layer.color)),
                offset: point(px(layer.offset_x), px(layer.offset_y)),
                blur_radius: px(layer.blur.max(0.0) / 2.0),
                spread_radius: px(layer.spread),
                inset: true,
            })
            .collect();
        if !inner_layers.is_empty() {
            let inward = self.sides.map(|side| side.map(|(_, width)| -width));
            window.paint_inset_shadows(
                moved(line_box, inward),
                corners(adjusted(line_radii, inward)),
                &inner_layers,
            );
        }
    }

    /// Paints the look's fill on `bounds` cut by `clip`, faded by `faded`
    /// ([`RoundClip::fill`]): only a look that is a fill alone (no line, no
    /// shadow); `false` for any other, and where the clip does not take
    /// it, which is then painted as it is.
    fn paint_within(
        &self,
        bounds: Bounds<Pixels>,
        clip: RoundClip,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) -> bool {
        let Some(fill) = self.fill.filter(|fill| fill.a > 0.0) else {
            return false;
        };
        if self.sides.iter().any(Option::is_some)
            || !self.shadows.is_empty()
            || !self.gradients.is_empty()
        {
            return false;
        }
        let own = self.fill_radii.unwrap_or(self.radii);
        RoundClip::fill(clip, bounds, own, faded(fill), window)
    }

    /// Paints the look's round corners on `bounds` again, over what was
    /// painted inside it, `ground` round it ([`PartFrame::corners_over`]),
    /// faded as [`Look::paint`] fades it: inside each round corner's square,
    /// everything past the line's inner edge in `ground` (a ring whose inner
    /// edge is that edge, so what lay there shows in no pixel past it), then
    /// the line in the line over the fill over `ground`, opaque where the
    /// ground is (a ring on the line's box as wide as the line), so a pixel
    /// past that edge is as the frame drew it round nothing. Nothing where
    /// a corner is a quarter ellipse.
    fn paint_corners_over(
        &self,
        bounds: Bounds<Pixels>,
        ground: Hsla,
        shown: Option<f32>,
        window: &mut Window,
    ) {
        let fade = match shown {
            Some(shown) => (self.opacity * shown).clamp(0.0, 1.0),
            None => self.opacity,
        };
        let faded = |colour: Hsla| Hsla {
            a: colour.a * fade,
            ..colour
        };
        let outline = RoundBox::new(bounds, self.radii, self.qt_corners).curving(self.continuous);
        let Some(radii) = outline.circular() else {
            return;
        };
        let scale = window.scale_factor();
        let under = match self.fill {
            Some(fill) => crate::colors::over(ground, faded(fill)),
            None => ground,
        };
        let line = self
            .ring()
            .filter(|ring| ring.widths().iter().any(|width| *width > 0.0));
        let by = self.line_offsets();
        let (line_box, line_radii) = (moved(bounds, by), adjusted(radii, by));
        // The ring reaches this far out of the line's box, so its inner
        // edge, the line's, alone lies in a corner's square; it is as much
        // wider as the line, whose inner edge is then its own.
        let out = line_radii.iter().copied().fold(1.0_f32, f32::max) + 1.0;
        let across = match line {
            Some(ring) => ring.widths().map(|width| out + width),
            None => [out; 4],
        };
        let [l, t, r, b] = sides_of(bounds);
        let [line_l, line_t, line_r, line_b] = sides_of(line_box);
        let ring = from_sides(line_l - out, line_t - out, line_r + out, line_b + out);
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let squares = [
            (from_sides(l, t, l + top_left, t + top_left), top_left),
            (from_sides(r - top_right, t, r, t + top_right), top_right),
            (
                from_sides(r - bottom_right, b - bottom_right, r, b),
                bottom_right,
            ),
            (
                from_sides(l, b - bottom_left, l + bottom_left, b),
                bottom_left,
            ),
        ];
        for (square, radius) in squares {
            if radius <= 0.0 {
                continue;
            }
            window.with_content_mask(Some(gpui::ContentMask { bounds: square }), |window| {
                window.paint_quad(
                    gpui::fill(ring, gpui::transparent_black())
                        .corner_radii(corners(line_radii.map(|radius| radius + out)))
                        .border_widths(edges(across))
                        .border_color(ground),
                );
                if let Some(line) = line {
                    line.each(line_box, scale, window, |colour, width, window| {
                        let colour = faded(pixel_share(colour, width, scale));
                        window.paint_quad(
                            gpui::fill(line_box, gpui::transparent_black())
                                .corner_radii(corners(line_radii))
                                .border_widths(edges(line.widths()))
                                .border_color(crate::colors::over(under, colour)),
                        );
                    });
                }
            });
        }
    }
}

impl RoundClip {
    /// Paints `fill` on `bounds`, its corners rounded by `own` (top left,
    /// top right, bottom right, bottom left), cut by the clip: the clip's
    /// rounded box filled under a content mask of `bounds`, which leaves
    /// `bounds` less what lies past the clip's curve, a sliver thinner than
    /// the radius too. Only where `bounds` reaches one of the clip's round
    /// corners, each of its own rounded corners standing at or past the
    /// clip's same corner and no rounder (a view's first row rounded as the
    /// frame); `false` where not, nothing painted.
    fn fill(self, bounds: Bounds<Pixels>, own: [f32; 4], fill: Hsla, window: &mut Window) -> bool {
        let clip = self;
        let scale = window.scale_factor();
        let edge = snapped(bounds, scale);
        let sides = |b: Bounds<Pixels>| [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
        let [left, top, right, bottom] = sides(edge);
        let [c_left, c_top, c_right, c_bottom] = sides(clip.bounds);
        if right <= c_left || left >= c_right || bottom <= c_top || top >= c_bottom {
            return false;
        }
        // Within half a device pixel of the clip's side, or past it.
        let half = 0.5 / scale;
        let [tl, tr, br, bl] = clip.radii;
        let reached = [
            tl > 0.0 && left < c_left + tl && top < c_top + tl,
            tr > 0.0 && right > c_right - tr && top < c_top + tr,
            br > 0.0 && right > c_right - br && bottom > c_bottom - br,
            bl > 0.0 && left < c_left + bl && bottom > c_bottom - bl,
        ];
        if !reached.contains(&true) {
            return false;
        }
        let at_or_past = [
            left <= c_left + half && top <= c_top + half,
            right >= c_right - half && top <= c_top + half,
            right >= c_right - half && bottom >= c_bottom - half,
            left <= c_left + half && bottom >= c_bottom - half,
        ];
        let kept = own
            .into_iter()
            .zip(clip.radii)
            .zip(at_or_past)
            .all(|((own, radius), past)| own <= 0.0 || (past && own <= radius + half));
        if !kept {
            return false;
        }
        window.with_content_mask(Some(gpui::ContentMask { bounds: edge }), |window| {
            window.paint_quad(gpui::fill(clip.bounds, fill).corner_radii(corners(clip.radii)));
        });
        true
    }
}

impl Look {
    /// The alpha of what the look, faded by `fade`, lays over the share of
    /// an edge pixel that the part's box covers, which its outer shadows'
    /// edge cells are cut by (the shared spec's §4: everything drawn there,
    /// composited): the line's `σ` over the fill's `f` by the share `s` of
    /// the pixel the fill reaches ([`Look::fill_ends`]),
    /// `1 − (1 − f·s)(1 − σ)`, a line narrower than a device pixel of
    /// `scale` by its share of it ([`pixel_share`]). Where the sides differ,
    /// the least of the four: the mesh takes one number for the whole edge
    /// and draws a cell the stronger, the more is to lie over it, so a side
    /// with less over it than the number says would show shadow that nothing
    /// covers; by the least, none does. `None` where nothing is laid over
    /// that share.
    fn under(&self, fade: f32, scale: f32) -> Option<f32> {
        let fade = fade * self.around;
        let fill = match self.fill {
            Some(fill) => fill.a * fade,
            // A part that states no fill paints none over the edge pixel:
            // the fill's share there is 0, the `f` of the shared rule
            // `O = 1 − (1 − f)(1 − σ)`, by which the cell is drawn at
            // `a·(1 − c)/(1 − c·O)` (iced's I13 review, item 2).
            None => 0.0,
        };
        let fill = self.gradients.iter().fold(fill, |under, gradient| {
            1.0 - (1.0 - under) * (1.0 - gradient.least_alpha() * fade)
        });
        if self.fill.is_none()
            && self.gradients.is_empty()
            && self.sides.iter().all(Option::is_none)
        {
            return None;
        }
        let over = |(side, end): (Option<(Hsla, f32)>, f32)| {
            let fill = fill * (1.0 - end).max(0.0);
            match side {
                Some((colour, width)) => {
                    let line = pixel_share(colour, width, scale).a * fade;
                    1.0 - (1.0 - fill) * (1.0 - line)
                }
                None => fill,
            }
        };
        self.sides
            .into_iter()
            .zip(self.fill_ends(scale))
            .map(over)
            .reduce(f32::min)
    }

    /// How far in from the part's edge its fill ends on each side, top,
    /// right, bottom, left, in the device pixels of `scale`. The line lies
    /// inside the edge at every alignment, which says how far the fill runs
    /// under it (`docs/archive/v0.8.0-spec.md` §2, "Fill and stroke"): under
    /// the whole line at `Inside`, to its centre line at `Center`, to its
    /// inner edge at `Outside`, which gpui puts on a device pixel where the
    /// line is at least one wide ([`device_stroke`]), so no row is left
    /// between the two (the G5 G6 review's fixes, item 2). At the edge on a
    /// side without a line. Where the theme states the line's inset, the
    /// line lies that far in from the edge, its centre line there
    /// (`PartStyle::stroke_inset`), and the fill ends as far in from the
    /// line's outer edge as without one; never outside the part's edge.
    fn fill_ends(&self, scale: f32) -> [f32; 4] {
        let mut ends = [0.0; 4];
        let each = self.sides.into_iter().zip(self.line_offsets());
        for (at, (side, by)) in ends.iter_mut().zip(each) {
            let Some((_, width)) = side else {
                continue;
            };
            let width = width.max(0.0);
            // The line's outer edge, in from the part's: at the edge
            // where no inset is stated (its centre line half its width in).
            let outer = match by {
                Some(by) => -by,
                None => 0.0,
            };
            let end = match self.align {
                StrokeAlign::Center => (outer + width / 2.0) * scale,
                StrokeAlign::Outside => {
                    let device = width * scale;
                    if device < 1.0 {
                        outer * scale + device
                    } else {
                        round_half_toward_zero(outer * scale) + device_stroke(width, scale)
                    }
                }
                _ => outer * scale,
            };
            *at = end.max(0.0);
        }
        ends
    }

    /// Paints each side's line as a band of its own on `line_box`, the
    /// part's box moved by [`Look::line_offsets`]: sides that differ meet
    /// in square corners ([`Look::sides_of`]).
    fn paint_bands(
        &self,
        line_box: Bounds<Pixels>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let widths = self
            .sides
            .map(|side| side.map(|(_, width)| snapped_stroke(width, scale)));
        for (band, side) in side_bands(snapped(line_box, scale), widths)
            .into_iter()
            .zip(self.sides)
        {
            if let (Some(band), Some((colour, width))) = (band, side) {
                window.paint_quad(gpui::fill(band, faded(pixel_share(colour, width, scale))));
            }
        }
    }

    /// The path a line `width` wide runs along, its centre line, on the
    /// part's `edge`: as far in as the theme states its inset, else half
    /// its width, its corners the stated ones less that and cut to half its
    /// sides ([`RoundBox::inside`]), as Breeze's `drawRoundedRect` builds
    /// the path its pen strokes.
    fn line_path(&self, edge: Bounds<Pixels>, width: f32) -> RoundBox {
        let centre = self.inset.unwrap_or(width.max(0.0) / 2.0);
        RoundBox::inside(edge, self.radii, [centre; 4], self.qt_corners).curving(self.continuous)
    }

    /// How far each side's line lies out from the part's edge (in where
    /// negative) where the theme states its inset: half its width less the
    /// inset; `None` on a side without a line and where none is stated.
    fn line_offsets(&self) -> [Option<f32>; 4] {
        let Some(inset) = self.inset else {
            return [None; 4];
        };
        self.sides
            .map(|side| side.map(|(_, width)| width.max(0.0) / 2.0 - inset))
    }

    /// Paints the fill, where there is one, of the part on `bounds` with
    /// the corner radii `radii`, up to where it ends ([`Look::fill_ends`]),
    /// its corners' radii less by the same: the device pixels past that
    /// whole, the one it ends in by the share it covers, as a band one
    /// device pixel wide. Where `radii` is `None`, or a corner where it
    /// ends is a quarter ellipse ([`RoundBox::inside`]) or continuous, as a
    /// path that ends there. The gradients over the fill lie on it
    /// ([`Look::paint_gradients`]).
    fn paint_fill(
        &self,
        bounds: Bounds<Pixels>,
        radii: Option<[f32; 4]>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        self.paint_colour(bounds, radii, faded, window);
        self.paint_gradients(bounds, faded, window);
    }

    /// The box the fill of the part on `edge` fills, in from it by `ends`
    /// device pixels ([`Look::fill_ends`]), and its shape.
    fn fill_shape(
        &self,
        edge: Bounds<Pixels>,
        ends: [f32; 4],
        scale: f32,
    ) -> (Bounds<Pixels>, RoundBox) {
        let ended = moved(edge, ends.map(|end| Some(-end / scale)));
        let shape = match self.fill_radii {
            Some(own) => RoundBox::new(ended, own, self.qt_corners),
            None => RoundBox::inside(
                edge,
                self.radii,
                ends.map(|end| end / scale),
                self.qt_corners,
            ),
        };
        (ended, shape.curving(self.continuous))
    }

    /// Paints the gradients over the fill of the part on `bounds`, each up
    /// to where the fill ends: as a quad where that is a device pixel's edge
    /// and the corners are circles, else as a path.
    fn paint_gradients(
        &self,
        bounds: Bounds<Pixels>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        if self.gradients.is_empty() {
            return;
        }
        let scale = window.scale_factor();
        let ends = self.fill_ends(scale);
        let (ended, shape) = self.fill_shape(snapped(bounds, scale), ends, scale);
        if ended.size.width <= Pixels::ZERO || ended.size.height <= Pixels::ZERO {
            return;
        }
        let whole = ends.iter().all(|end| end.fract() == 0.0);
        let radii = shape.circular().filter(|_| whole);
        for gradient in &self.gradients {
            for (band, background) in gradient.bands(ended, scale, faded) {
                let mask = band.map(|band| device_mask(band, scale));
                window.with_content_mask(mask, |window| match radii {
                    Some(radii) => window
                        .paint_quad(gpui::fill(ended, background).corner_radii(corners(radii))),
                    None => {
                        if let Some(path) = shape.path(PathBuilder::fill()) {
                            window.paint_path(path, background);
                        }
                    }
                });
            }
        }
    }

    /// Paints the one colour of the fill ([`Look::paint_fill`]).
    fn paint_colour(
        &self,
        bounds: Bounds<Pixels>,
        radii: Option<[f32; 4]>,
        faded: &impl Fn(Hsla) -> Hsla,
        window: &mut Window,
    ) {
        let Some(fill) = self.fill.filter(|fill| fill.a > 0.0) else {
            return;
        };
        let scale = window.scale_factor();
        let edge = snapped(bounds, scale);
        let ends = self.fill_ends(scale);
        let (ended, shape) = self.fill_shape(edge, ends, scale);
        // The fill's own radii are those where it ends, so grown out to the
        // edge they come back to the stated ones there.
        let radii = match (self.fill_radii, shape.circular(), radii) {
            (Some(_), Some(own), Some(_)) => adjusted(own, ends.map(|end| Some(end / scale))),
            (None, Some(_), Some(radii)) => radii,
            _ => {
                if let Some(path) = shape.path(PathBuilder::fill()) {
                    record_fill_path(ended.scale(scale), faded(fill));
                    #[cfg(test)]
                    record_path(ended.scale(scale), None, faded(fill));
                    window.paint_path(path, faded(fill));
                }
                return;
            }
        };
        let inward = |device: f32| (device > 0.0).then_some(-device / scale);
        let [end, ..] = ends;
        if self.fine && end.fract() > 0.0 && ends.iter().all(|other| *other == end) {
            let by = [inward(end); 4];
            let shape = RoundBox::new(moved(edge, by), adjusted(radii, by), self.qt_corners)
                .curving(self.continuous);
            if let Some(path) = shape.path(PathBuilder::fill()) {
                record_fill_path(moved(edge, by).scale(scale), faded(fill));
                #[cfg(test)]
                record_path(moved(edge, by).scale(scale), None, faded(fill));
                window.paint_path(path, faded(fill));
                return;
            }
        }
        let whole = ends.map(|end| inward(end.ceil()));
        let body = moved(edge, whole);
        if body.size.width > Pixels::ZERO && body.size.height > Pixels::ZERO {
            window.paint_quad(
                gpui::fill(body, faded(fill)).corner_radii(corners(adjusted(radii, whole))),
            );
        }
        let partly = |end: f32| Hsla {
            a: fill.a * (end.ceil() - end),
            ..fill
        };
        let row = ends.map(|end| inward(end.floor()));
        let row_box = moved(edge, row);
        let [first, ..] = ends;
        // Beside a round corner ([`paint_fill_under`]) one ring, without
        // the sides the fill reaches the edge on.
        let round = radii.iter().any(|radius| *radius > 0.0);
        let under = ends.into_iter().find(|end| *end > 0.0).filter(|_| round);
        let of_one_end = |end: f32| ends.iter().all(|other| *other == end || *other == 0.0);
        if let Some(end) = under.filter(|end| of_one_end(*end)) {
            if end.fract() > 0.0 {
                let ring = ends.map(|end| if end > 0.0 { 1.0 / scale } else { 0.0 });
                window.paint_quad(
                    gpui::fill(row_box, gpui::transparent_black())
                        .corner_radii(corners(adjusted(radii, row)))
                        .border_widths(edges(ring))
                        .border_color(faded(partly(end))),
                );
            }
            return;
        }
        if ends.iter().all(|end| *end == first) {
            if first.fract() > 0.0 {
                window.paint_quad(
                    gpui::fill(row_box, gpui::transparent_black())
                        .corner_radii(corners(adjusted(radii, row)))
                        .border_widths(edges([1.0 / scale; 4]))
                        .border_color(faded(partly(first))),
                );
            }
            return;
        }
        // Sides that differ meet in square corners ([`Look::sides_of`]).
        let widths = ends.map(|end| (end.fract() > 0.0).then_some(1.0 / scale));
        for (band, end) in side_bands(row_box, widths).into_iter().zip(ends) {
            if let Some(band) = band {
                window.paint_quad(gpui::fill(band, faded(partly(end))));
            }
        }
    }
}

/// How `stroke` lies on its part's edge; `Inside` where it is none.
pub(crate) fn align_of(stroke: &Stroke) -> StrokeAlign {
    match stroke {
        Stroke::Uniform { align, .. } => *align,
        Stroke::Complex(sides) => sides.align,
        _ => StrokeAlign::Inside,
    }
}

/// Paints `fill` in the box `bounds` with the corner radii `radii` (top
/// left, top right, bottom right, bottom left) as a [`PartFrame`] does under
/// a line of `align` whose sides are `widths` wide, top, right, bottom, left
/// ([`Look::fill_ends`]), the line not painted: for a line on some sides
/// beside round corners, which a [`PartFrame`] does not draw.
pub(crate) fn paint_fill_under(
    bounds: Bounds<Pixels>,
    fill: Hsla,
    radii: [f32; 4],
    widths: [f32; 4],
    align: StrokeAlign,
    window: &mut Window,
) {
    let look = Look {
        fill: Some(fill),
        gradients: Vec::new(),
        sides: widths.map(|width| (width > 0.0).then_some((fill, width))),
        align,
        radii,
        continuous: false,
        fill_radii: None,
        shadows: Vec::new(),
        opacity: 1.0,
        motion: None,
        by_fades: false,
        fine: false,
        qt_corners: false,
        around: 1.0,
        inset: None,
        margin: None,
        home: "paint_fill_under",
    };
    let round = RoundBox::new(bounds, radii, false).circular();
    look.paint_fill(bounds, round, &|colour| colour, window);
}

/// The rounded box a view's frame cuts what is painted inside it by on
/// official GPUI, whose content masks are rectangles: the line's inner
/// edge, its box and its radii (top left, top right, bottom right, bottom
/// left). A [`PartFrame`] painted inside it whose fill reaches one of its
/// round corners paints that fill cut by it ([`Look::paint_within`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoundClip {
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) radii: [f32; 4],
}

/// The [`RoundClip`]s painting is inside, the innermost last.
#[derive(Default)]
struct RoundClips(Vec<RoundClip>);

impl gpui::Global for RoundClips {}

impl RoundClip {
    /// Runs `paint` inside `clip`.
    pub(crate) fn within<R>(clip: Self, cx: &mut App, paint: impl FnOnce(&mut App) -> R) -> R {
        cx.default_global::<RoundClips>().0.push(clip);
        let painted = paint(cx);
        cx.default_global::<RoundClips>().0.pop();
        painted
    }

    /// The innermost clip painting is inside.
    fn current(cx: &App) -> Option<Self> {
        cx.try_global::<RoundClips>()
            .and_then(|clips| clips.0.last().copied())
    }

    /// Paints `fill` square on `bounds`, cut by the clip painting is inside
    /// where it reaches one of its round corners ([`RoundClip::fill`]).
    pub(crate) fn paint_square(bounds: Bounds<Pixels>, fill: Hsla, window: &mut Window, cx: &App) {
        let cut = Self::current(cx).is_some_and(|clip| clip.fill(bounds, [0.0; 4], fill, window));
        if !cut {
            window.paint_quad(gpui::fill(bounds, fill));
        }
    }
}

/// How a [`PartFrame`] inside a box with round top corners is drawn
/// ([`PartFrame::within`]): which of its top corners take the box's radius.
struct RoundTop {
    radius: f32,
    /// Top left, top right.
    round: [bool; 2],
}

impl RoundTop {
    /// `bounds`, a frame's, as drawn inside `outer`, whose top corners are
    /// `radius` round: where the part of it the content mask shows reaches
    /// one of those corners (within half a device pixel), cut at the mask's
    /// edge on that corner's side, with the corners it rounds; else as it
    /// is.
    fn of(
        bounds: Bounds<Pixels>,
        outer: Bounds<Pixels>,
        radius: Pixels,
        window: &Window,
    ) -> (Bounds<Pixels>, Option<Self>) {
        let scale = window.scale_factor();
        let at = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() * scale < 0.5;
        let shown = bounds.intersect(&window.content_mask().bounds);
        if shown.is_empty() || !at(shown.top(), outer.top()) {
            return (bounds, None);
        }
        let round = [
            at(shown.left(), outer.left()),
            at(shown.right(), outer.right()),
        ];
        if round == [false, false] {
            return (bounds, None);
        }
        let [left, right] = round;
        let drawn = Bounds::from_corners(
            point(
                if left { shown.left() } else { bounds.left() },
                bounds.top(),
            ),
            point(
                if right { shown.right() } else { bounds.right() },
                bounds.bottom(),
            ),
        );
        let top = Self {
            radius: f32::from(radius),
            round,
        };
        (drawn, Some(top))
    }

    /// `look` with those corners rounded.
    fn shape(&self, look: &mut Look) {
        let [top_left, top_right] = self.round;
        let raise = |radii: &mut [f32; 4]| {
            if top_left {
                radii[0] = radii[0].max(self.radius);
            }
            if top_right {
                radii[1] = radii[1].max(self.radius);
            }
        };
        raise(&mut look.radii);
        if let Some(own) = look.fill_radii.as_mut() {
            raise(own);
        }
    }
}

/// `colour` of a line `width` wide as it is drawn at `scale`: one narrower
/// than a device pixel, which gpui draws one device pixel wide
/// ([`device_stroke`]), by its share of that pixel.
pub(super) fn pixel_share(colour: Hsla, width: f32, scale: f32) -> Hsla {
    Hsla {
        a: colour.a * (width.max(0.0) * scale).min(1.0),
        ..colour
    }
}

/// What `clip` (`PartStyle::clip`) leaves of a line `width` wide whose
/// centre line lies `inset` in from its part's edge, half its width in
/// where the theme states no inset (the band then starts at the edge): how
/// far in from the edge the band starts, and how wide it is; `None` where
/// nothing of it is left. `PartClip::DevicePixelBox` is a mask of whole
/// device pixels, from the box's edges rounded, halves away from zero: a
/// pixel outside it gets nothing, one inside keeps the band's own coverage,
/// what lies past a fractional edge too. gpui lays a box's edges on whole
/// device pixels (rounded before it is painted, [`snapped`]), where the
/// mask's edge is the box's, so the mask leaves the band from the edge in.
/// Where KDE's edge falls inside a device pixel, its pixel there holds what
/// the band covers of it on both sides of the edge (K735: 0.875 at
/// 1.25), a place gpui's layout does not give. Without a clip the
/// band is whole, starting outside the edge where the inset is less than
/// half the width. A clip this crate does not know is not mapped.
pub(super) fn clipped_band(
    width: f32,
    inset: Option<f32>,
    clip: Option<PartClip>,
    home: &'static str,
) -> Mapped<Option<(f32, f32)>> {
    let width = width.max(0.0);
    let start = match inset {
        Some(inset) => inset - width / 2.0,
        None => 0.0,
    };
    let end = start + width;
    let start = match clip {
        None => start,
        Some(PartClip::DevicePixelBox) => start.max(0.0),
        Some(_) => return Err(Unmapped(home)),
    };
    Ok((end > start).then_some((start, end - start)))
}

/// Where a straight line a pen draws lies across its length, and how strong,
/// where the pen is narrower than a device pixel ([`thin_pen`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ThinPen {
    /// The device pixel's near edge, in logical pixels of the window.
    pub(crate) start: f32,
    /// Its far edge, one device pixel on.
    pub(crate) end: f32,
    /// The share of the pen's colour drawn on it: the width times the scale.
    pub(crate) share: f32,
}

impl ThinPen {
    /// `colour` at the pen's share.
    pub(crate) fn colour(self, colour: Hsla) -> Hsla {
        Hsla {
            a: colour.a * self.share,
            ..colour
        }
    }
}

/// A straight line a pen `width` wide draws at `scale` (a grid line, a
/// separator, a focus or accent underline, a slider's mark, the calendar's
/// line) below scale 1 where the pen is narrower than a device pixel,
/// `width × scale < 1`, the one rule of every such site, as KDE's Qt draws
/// one there: one device pixel thick, on the device row or column
/// `floor(scale × centre)`, computed in doubles, `centre` the pen's
/// middle across the line in logical pixels from `origin` (the window's, a
/// popup's panel's for a line in a popup), its colour at `width × scale` of
/// its alpha; drawn also where the device pixels whose middles the pen covers
/// are none (the ruling on scales below 1, rule A: probe P18 at 0.75 and 0.5,
/// kde-more.md K252 32 of 32 a scale, K152, K164, K201, K239; the calendar's
/// line K356, 440 of 440 at 0.9 to 0.5). `None` where the pen is a device
/// pixel or wider, or draws nothing, and at scale 1 and above: a site then
/// draws its line as it does. The pixel's edges are whole device pixels from `origin`, which gpui's
/// snapping ([`snapped`]) leaves where they are. Only where the theme
/// paints by Qt's raster engine (`layout.raster_rule`
/// `RasterRule::QtRaster`, whose thin pen this is); `None` under every
/// other `rule`, where gpui draws the line as it lays it.
pub(crate) fn thin_pen(
    rule: Option<RasterRule>,
    origin: f32,
    centre: f32,
    width: f32,
    scale: f32,
) -> Option<ThinPen> {
    let share = width * scale;
    if rule != Some(RasterRule::QtRaster) || !(scale < 1.0 && share > 0.0 && share < 1.0) {
        return None;
    }
    let scale = device_scale(scale);
    let row = (scale * f64::from(centre)).floor();
    let at = |device: f64| origin + (device / scale) as f32;
    Some(ThinPen {
        start: at(row),
        end: at(row + 1.0),
        share,
    })
}

/// `scale`, gpui's device scale, as the double the platform states it: the
/// shortest decimal that gives back gpui's `f32` (0.9, not
/// 0.89999997615814209), which Qt holds as a double. A rule of whole device
/// pixels taken from KDE needs it: at a product such as 0.9 × 60 the two lie
/// on either side of a whole device pixel (probe P18's readings below 1: by
/// the `f32`'s own value 28 of 1,144 ends of the calendar's names' row and
/// 152 of 572 of its rows move by one, by this none). The decimal is found
/// by its digits after the point, the fewest that give the `f32` back, as
/// `f32`'s own shortest form, with no string; past nine digits the `f32`'s
/// own value.
pub(crate) fn device_scale(scale: f32) -> f64 {
    let wide = f64::from(scale);
    let mut tens = 1.0_f64;
    for _ in 0..=9 {
        let stated = (wide * tens).round() / tens;
        if stated as f32 == scale {
            return stated;
        }
        tens *= 10.0;
    }
    wide
}

/// Whether the theme states Qt's painter (`layout.raster_rule`
/// `QtRaster`), under which an over-long corner radius is cut per axis
/// ([`RoundBox::inside`]).
fn qt_corners(cx: &App) -> bool {
    super::ThemeSource::of(cx)
        .and_then(|t| t.look(|r| Ok(r.layout.raster_rule)))
        .flatten()
        == Some(native_theme::RasterRule::QtRaster)
}

/// The colours of `self` mixed `t` of the way to `to`'s ([`mix`]), its
/// opacity likewise; the rest is `to`'s at once. A fill or a side that one
/// look has and the other has not is mixed with a transparent one of its
/// colour, the fill ending under it as under that look's line; fills whose
/// gradients differ in more than their colours lie one over the other
/// ([`laid`]); lists of
/// shadows that differ in length or kind are `to`'s.
impl Interpolate for Look {
    fn interpolate(&self, to: &Self, t: f32) -> Self {
        let clear = |colour: Hsla| Hsla { a: 0.0, ..colour };
        let mixed = |from: Option<Hsla>, target: Option<Hsla>| match (from, target) {
            (Some(a), Some(b)) => Some(mix(a, b, t)),
            (None, Some(b)) => Some(mix(clear(b), b, t)),
            (Some(a), None) => Some(mix(a, clear(a), t)),
            (None, None) => None,
        };
        let mut out = to.clone();
        let share = t.clamp(0.0, 1.0);
        let by_stop =
            Gradient::stop_by_stop(&[&self.gradients, &to.gradients], |stop| match stop {
                [a, b] => Some(mix(*a, *b, share)),
                _ => None,
            });
        (out.fill, out.gradients) = match by_stop {
            Some(gradients) => (mixed(self.fill, to.fill), gradients),
            None => laid(&[
                (self.fill, self.gradients.as_slice(), 1.0 - share),
                (to.fill, to.gradients.as_slice(), share),
            ]),
        };
        out.opacity = self.opacity + (to.opacity - self.opacity) * t;
        out.margin = self.margin_towards(to, t);
        for (side, (from, target)) in out.sides.iter_mut().zip(self.sides.iter().zip(to.sides)) {
            let width = target.or(*from).map(|(_, width)| width);
            *side = mixed(from.map(|(c, _)| c), target.map(|(c, _)| c)).zip(width);
        }
        if to.sides.iter().all(Option::is_none) {
            out.align = self.align;
        }
        let alike = self.shadows.len() == to.shadows.len()
            && self
                .shadows
                .iter()
                .zip(&to.shadows)
                .all(|(a, b)| a.inset == b.inset);
        if alike {
            for (layer, from) in out.shadows.iter_mut().zip(&self.shadows) {
                let colour = mix(crate::hsla(from.color), crate::hsla(layer.color), t).to_rgb();
                layer.color = native_theme::Color::new(colour.r, colour.g, colour.b, colour.a);
            }
        }
        out
    }
}

/// `bounds` with each side, top, right, bottom, left, moved out by `by`
/// (in where negative); a side without a number stays.
fn moved(bounds: Bounds<Pixels>, by: [Option<f32>; 4]) -> Bounds<Pixels> {
    let [top, right, bottom, left] = by;
    let [l, t, r, b] = sides_of(bounds);
    let out = |at: f32, by: Option<f32>, sign: f32| px(by.map_or(at, |by| at + sign * by));
    Bounds::from_corners(
        point(out(l, left, -1.0), out(t, top, -1.0)),
        point(out(r, right, 1.0), out(b, bottom, 1.0)),
    )
}

/// The left, top, right and bottom of `bounds`, in pixels.
fn sides_of(bounds: Bounds<Pixels>) -> [f32; 4] {
    [bounds.left(), bounds.top(), bounds.right(), bounds.bottom()].map(f32::from)
}

/// The box from `(left, top)` to `(right, bottom)`, in pixels.
fn from_sides(left: f32, top: f32, right: f32, bottom: f32) -> Bounds<Pixels> {
    Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
}

/// Corner radii `radii` of a box whose sides moved out by `by` ([`moved`]):
/// a round corner grows by the more its two sides moved out, or shrinks by
/// the more they moved in, never below 0; a square one stays square, and
/// so does a corner whose sides stay.
fn adjusted(radii: [f32; 4], by: [Option<f32>; 4]) -> [f32; 4] {
    let [top, right, bottom, left] = by;
    let pairs = [(top, left), (top, right), (bottom, right), (bottom, left)];
    let mut out = radii;
    for (radius, (a, b)) in out.iter_mut().zip(pairs) {
        let moved = match (a, b) {
            (Some(a), Some(b)) if a + b >= 0.0 => Some(a.max(b)),
            (Some(a), Some(b)) => Some(a.min(b)),
            (one, other) => one.or(other),
        };
        if let (Some(by), true) = (moved, *radius > 0.0) {
            *radius = (*radius + by).max(0.0);
        }
    }
    out
}

/// The bands of a line in a box `outer` whose sides draw lines `widths`
/// wide, top, right, bottom, left: top and bottom across the whole width,
/// left and right between them; `None` on a side that draws none.
fn side_bands(outer: Bounds<Pixels>, widths: [Option<f32>; 4]) -> [Option<Bounds<Pixels>>; 4] {
    let [top, right, bottom, left] = widths;
    let [l, t, r, b] = sides_of(outer);
    let below_top = top.map_or(t, |top| t + top);
    let above_bottom = bottom.map_or(b, |bottom| b - bottom);
    [
        top.map(|top| from_sides(l, t, r, t + top)),
        right.map(|right| from_sides(r - right, below_top, r, above_bottom)),
        bottom.map(|bottom| from_sides(l, b - bottom, r, b)),
        left.map(|left| from_sides(l, below_top, l + left, above_bottom)),
    ]
}

/// Top left, top right, bottom right, bottom left as gpui's.
fn corners([top_left, top_right, bottom_right, bottom_left]: [f32; 4]) -> Corners<Pixels> {
    Corners {
        top_left: px(top_left),
        top_right: px(top_right),
        bottom_right: px(bottom_right),
        bottom_left: px(bottom_left),
    }
}

/// Top, right, bottom, left as gpui's.
fn edges([top, right, bottom, left]: [f32; 4]) -> Edges<Pixels> {
    Edges {
        top: px(top),
        right: px(right),
        bottom: px(bottom),
        left: px(left),
    }
}

/// The largest difference, in logical pixels, between a corner's two radii
/// that [`RoundBox::circular`] takes for `f32`'s rounding: a thousandth of
/// a device pixel at scale 10.
const ROUND_NOISE: f32 = 1e-4;

/// Whether two points of a path are one, `f32`'s rounding aside
/// ([`ROUND_NOISE`]): a side of no length between them has no direction to
/// join a line along.
fn same_point(one: gpui::Point<Pixels>, other: gpui::Point<Pixels>) -> bool {
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() <= ROUND_NOISE;
    near(one.x, other.x) && near(one.y, other.y)
}

/// A box with rounded corners in logical pixels; radii top left, top
/// right, bottom right, bottom left, each across and down, cut to the box
/// ([`RoundBox::inside`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoundBox {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radii: [[f32; 2]; 4],
    /// Whether the corners are continuous ([`RoundBox::curving`]).
    continuous: bool,
}

impl RoundBox {
    /// The box with its corners continuous ([`curve`]) where `continuous`.
    fn curving(self, continuous: bool) -> Self {
        Self { continuous, ..self }
    }

    /// `bounds` with the corner radii `radii` (top left, top right, bottom
    /// right, bottom left), cut to the box ([`RoundBox::inside`]).
    pub(crate) fn new(bounds: Bounds<Pixels>, radii: [f32; 4], qt: bool) -> Self {
        Self::inside(bounds, radii, [0.0; 4], qt)
    }

    /// `bounds` moved in by `by` on each side, top, right, bottom, left (out
    /// where negative), with the corners `radii` (top left, top right,
    /// bottom right, bottom left) stated on `bounds`: a pill's
    /// ([`crate::PILL_RADIUS`] or more) half the shorter side of `bounds`.
    /// A round corner's radius across is less by how far its left or right
    /// side moved in, its radius down by how far its top or bottom side did,
    /// never below 0; each then cut, where `qt` (the theme's
    /// `layout.raster_rule` `QtRaster`), to half that side of the moved box,
    /// on that axis alone, as Qt's `drawRoundedRect` cuts it (the model's
    /// `CornerRadius`; core's `QtPath::rounded_rect`), so a corner wider
    /// than half a side is a quarter ellipse; elsewhere to half the moved
    /// box's shorter side on both axes, as gpui fits a quad's radii
    /// (`Corners::clamp_radii_for_quad_size`). A square corner stays square,
    /// and so does a corner cut to 0 on either axis.
    fn inside(bounds: Bounds<Pixels>, radii: [f32; 4], by: [f32; 4], qt: bool) -> Self {
        let [l, t, r, b] = sides_of(bounds);
        let pill = (r - l).min(b - t).max(0.0) / 2.0;
        let [top, right, bottom, left] = by;
        let mut out = Self {
            left: l + left,
            top: t + top,
            right: r - right,
            bottom: b - bottom,
            radii: [[0.0; 2]; 4],
            continuous: false,
        };
        let (half_across, half_down) = (out.width().max(0.0) / 2.0, out.height().max(0.0) / 2.0);
        let (half_across, half_down) = if qt {
            (half_across, half_down)
        } else {
            let half = half_across.min(half_down);
            (half, half)
        };
        let moves = [(left, top), (right, top), (right, bottom), (left, bottom)];
        for ((corner, stated), (across, down)) in out.radii.iter_mut().zip(radii).zip(moves) {
            let stated = if stated >= crate::PILL_RADIUS {
                pill
            } else {
                stated
            };
            if stated > 0.0 {
                let cut = [
                    (stated - across).max(0.0).min(half_across),
                    (stated - down).max(0.0).min(half_down),
                ];
                if cut.iter().all(|radius| *radius > 0.0) {
                    *corner = cut;
                }
            }
        }
        out
    }

    fn width(&self) -> f32 {
        self.right - self.left
    }

    fn height(&self) -> f32 {
        self.bottom - self.top
    }

    #[cfg(test)]
    fn bounds(&self) -> Bounds<Pixels> {
        from_sides(self.left, self.top, self.right, self.bottom)
    }

    /// The radii, one per corner, where every corner is a quarter circle
    /// or square, as gpui's quad takes them; `None` where one is a quarter
    /// ellipse or continuous.
    fn circular(&self) -> Option<[f32; 4]> {
        self.even()
            .filter(|radii| !self.continuous || radii.iter().all(|radius| *radius <= 0.0))
    }

    /// The radii, one per corner, where each is the same across and down,
    /// whatever its curve. Two radii within [`ROUND_NOISE`] of each other
    /// are one: a radius cut to half a side and the same radius less a
    /// line's centre differ in `f32`'s last bits.
    fn even(&self) -> Option<[f32; 4]> {
        self.radii
            .iter()
            .all(|[across, down]| (across - down).abs() <= ROUND_NOISE)
            .then(|| self.radii.map(|[across, down]| across.min(down)))
    }

    /// Traces the box in `builder`, its corners continuous
    /// ([`curve::corner`]), clockwise from the top left one.
    fn trace_continuous(&self, builder: &mut PathBuilder) {
        let size = [self.width(), self.height()];
        let points = |[one, other]: [f32; 2]| {
            let radius = one.min(other);
            (radius > 0.0).then(|| curve::corner(radius, size))
        };
        let at = |x: f32, y: f32| point(px(x), px(y));
        let [tl, tr, br, bl] = self.radii;
        let (l, t, r, b) = (self.left, self.top, self.right, self.bottom);
        let start = match points(tl) {
            Some([[along, away], ..]) => at(l + along, t + away),
            None => at(l, t),
        };
        builder.move_to(start);
        let mut last = start;
        // Each corner's place, which way its edges run from it, and whether
        // the curve is walked from its end on the top or bottom edge.
        for (radii, [x, y], [right, below], from_across) in [
            (tr, [r, t], [-1.0, 1.0], true),
            (br, [r, b], [-1.0, -1.0], false),
            (bl, [l, b], [1.0, -1.0], true),
            (tl, [l, t], [1.0, 1.0], false),
        ] {
            let Some(mut curve) = points(radii) else {
                last = at(x, y);
                builder.line_to(last);
                continue;
            };
            if !from_across {
                curve.reverse();
            }
            let place = |[across, down]: [f32; 2]| at(x + right * across, y + below * down);
            let [from, a1, b1, c1, a2, b2, c2, a3, b3, c3] = curve;
            // In a pill the curve begins where the one before it ended.
            if !same_point(last, place(from)) {
                builder.line_to(place(from));
            }
            last = place(c3);
            for cubic in [[from, a1, b1, c1], [c1, a2, b2, c2], [c2, a3, b3, c3]] {
                for [control_a, control_b, to] in curve::parts(cubic) {
                    builder.cubic_bezier_to(place(to), place(control_a), place(control_b));
                }
            }
        }
        builder.close();
    }

    /// The box as a path for `builder`; `None` where gpui builds none.
    fn path(&self, mut builder: PathBuilder) -> Option<gpui::Path> {
        self.trace(&mut builder);
        builder.build().ok()
    }

    /// The area of the box outside `inner`, a box within it, filled; the
    /// whole box where `inner` has no area. `None` where gpui builds none.
    fn less(&self, inner: &Self) -> Option<gpui::Path> {
        // gpui fills by the even-odd rule: inside both boxes lies outside.
        let mut builder = PathBuilder::fill();
        self.trace(&mut builder);
        if inner.width() > 0.0 && inner.height() > 0.0 {
            inner.trace(&mut builder);
        }
        builder.build().ok()
    }

    /// Traces the box in `builder`, its corners quarter ellipses of their
    /// radii, or continuous ([`RoundBox::curving`]).
    fn trace(&self, builder: &mut PathBuilder) {
        if self.continuous {
            self.trace_continuous(builder);
            return;
        }
        let [tl, tr, br, bl] = self.radii;
        let (l, t, r, b) = (self.left, self.top, self.right, self.bottom);
        let at = |x: f32, y: f32| point(px(x), px(y));
        builder.move_to(at(l + tl[0], t));
        for (from, [across, down], to) in [
            (at(r - tr[0], t), tr, at(r, t + tr[1])),
            (at(r, b - br[1]), br, at(r - br[0], b)),
            (at(l + bl[0], b), bl, at(l, b - bl[1])),
            (at(l, t + tl[1]), tl, at(l + tl[0], t)),
        ] {
            builder.line_to(from);
            if across > 0.0 && down > 0.0 {
                builder.arc_to(at(across, down), px(0.0), false, true, to);
            }
        }
        builder.close();
    }

    /// The box in device pixels of `scale`, moved by `-origin` device
    /// pixels.
    fn device(&self, scale: f32, origin: [f64; 2]) -> DeviceBox {
        let d = |v: f32| f64::from(v) * f64::from(scale);
        let [x, y] = origin;
        DeviceBox {
            left: d(self.left) - x,
            top: d(self.top) - y,
            right: d(self.right) - x,
            bottom: d(self.bottom) - y,
            radii: self.radii.map(|radius| {
                let [across, down] = radius;
                // A continuous corner has one radius ([`RoundBox::continuous_path`]).
                let radius = if self.continuous {
                    [across.min(down); 2]
                } else {
                    radius
                };
                radius.map(d)
            }),
            continuous: self.continuous,
        }
    }
}

/// `bounds` as gpui puts a quad on the device pixels of `scale`, in
/// logical pixels: each edge rounded to the nearest device pixel, a half
/// toward zero (gpui `Window::snap_bounds`, `round_half_toward_zero`, the
/// same in GPUI Fast).
pub(super) fn snapped(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let round = |logical: f32| round_half_toward_zero(logical * scale) / scale;
    let [l, t, r, b] = sides_of(bounds).map(round);
    from_sides(l, t, r.max(l), b.max(t))
}

/// `device` rounded to the nearest whole number, a half toward zero, as
/// gpui rounds an edge to a device pixel (gpui `round_half_toward_zero`, the
/// same in GPUI Fast).
pub(super) fn round_half_toward_zero(device: f32) -> f32 {
    (device.abs() - 0.5).ceil().copysign(device)
}

/// [`round_half_toward_zero`] in `f64`, for a figure taken further in it.
pub(super) fn round_half_toward_zero_wide(device: f64) -> f64 {
    (device.abs() - 0.5).ceil().copysign(device)
}

/// A line's `width` as gpui puts a quad's border on the device pixels of
/// `scale`, in logical pixels: rounded as [`snapped`] rounds an edge, at
/// least one device pixel where the width is not 0 (gpui
/// `Window::snap_stroke`, `round_stroke_to_device_pixel`).
pub(super) fn snapped_stroke(width: f32, scale: f32) -> f32 {
    device_stroke(width, scale) / scale
}

/// The two edges of a line `width` wide whose near edge lies at `at`, on the
/// device pixels of `scale`, in logical pixels: that edge rounded as
/// [`snapped`] rounds one, the other [`snapped_stroke`] on, so that the line
/// is as wide wherever it stands.
pub(super) fn snapped_line(at: f32, width: f32, scale: f32) -> (f32, f32) {
    let from = round_half_toward_zero(at * scale);
    (from / scale, (from + device_stroke(width, scale)) / scale)
}

/// [`snapped_line`] for a line whose far edge lies at `at`: that edge is the
/// one rounded.
pub(super) fn snapped_line_to(at: f32, width: f32, scale: f32) -> (f32, f32) {
    let to = round_half_toward_zero(at * scale);
    ((to - device_stroke(width, scale)) / scale, to / scale)
}

/// How far inside its part's edge a line `width` wide keeps what is drawn
/// beside it at `scale`: its width, or the one device pixel it is drawn in
/// ([`device_stroke`]) where its width would put an edge on no pixel of its
/// own ([`snapped`]), and a fill beside it over it.
pub(super) fn line_room(width: f32, scale: f32) -> f32 {
    if width > 0.0 && scale > 0.0 && round_half_toward_zero(width * scale) < 1.0 {
        1.0 / scale
    } else {
        width
    }
}

/// [`snapped_stroke`] in whole device pixels of `scale`.
fn device_stroke(width: f32, scale: f32) -> f32 {
    if width == 0.0 {
        return 0.0;
    }
    let device = width.max(0.0) * scale;
    (device - 0.5).ceil().max(1.0)
}

thread_local! {
    /// The homes of the parts whose shadows a frame left out while
    /// painting, each once ([`dropped_shadows`]).
    static DROPPED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// A fill painted as a path: its box in device pixels and its colour.
type FillPath = (Bounds<gpui::ScaledPixels>, Hsla);

thread_local! {
    /// The fills painted as paths on this thread since the last
    /// [`take_fill_paths`] ([`Look::paint_fill`]), while recorded: official
    /// GPUI hands a test no path, so the tests read these beside the scene's
    /// quads. `None` while not recorded.
    static FILL_PATHS: RefCell<Option<Vec<FillPath>>> = const { RefCell::new(None) };
}

/// Records a fill painted as a path, where they are recorded.
fn record_fill_path(bounds: Bounds<gpui::ScaledPixels>, fill: Hsla) {
    FILL_PATHS.with(|paths| {
        if let Ok(mut paths) = paths.try_borrow_mut()
            && let Some(paths) = paths.as_mut()
        {
            paths.push((bounds, fill));
        }
    });
}

/// A path a frame painted: its box in device pixels (a line's, the box its
/// centre line runs on), the line's width in device pixels (`None` for a
/// fill), and its colour.
#[cfg(test)]
pub(crate) type PaintedPath = (Bounds<gpui::ScaledPixels>, Option<f32>, Hsla);

#[cfg(test)]
thread_local! {
    /// The paths painted on this thread since the last [`take_paths`], in
    /// paint order.
    static PATHS: RefCell<Vec<PaintedPath>> = const { RefCell::new(Vec::new()) };
}

/// Records a path painted.
#[cfg(test)]
pub(super) fn record_path(bounds: Bounds<gpui::ScaledPixels>, width: Option<f32>, colour: Hsla) {
    PATHS.with(|paths| {
        if let Ok(mut paths) = paths.try_borrow_mut() {
            paths.push((bounds, width, colour));
        }
    });
}

/// The paths painted on this thread since the last call, in paint order:
/// official GPUI hands a test no path.
#[cfg(test)]
pub(crate) fn take_paths() -> Vec<PaintedPath> {
    PATHS.with(|paths| {
        paths
            .try_borrow_mut()
            .map(|mut p| std::mem::take(&mut *p))
            .unwrap_or_default()
    })
}

/// The fills painted as paths on this thread since the last call, in
/// paint order, each its box in device pixels and its colour; recording
/// from now on. For tests, an example's too: official GPUI hands a test
/// no path.
#[doc(hidden)]
pub fn take_fill_paths() -> Vec<(Bounds<gpui::ScaledPixels>, Hsla)> {
    FILL_PATHS.with(|paths| match paths.try_borrow_mut() {
        Ok(mut paths) => paths.replace(Vec::new()).unwrap_or_default(),
        Err(_) => Vec::new(),
    })
}

/// The parts whose shadows were left out while painting on this thread,
/// each once, as [`Unmapped`] at the part's home: their outer shadows'
/// mesh, at the size and scale the part was drawn at, passed the
/// connector's budget (8 MiB, as iced's painter's), though [`PartFrame`]
/// mapped the part; or a corner of the part, cut to its box, was a quarter
/// ellipse under inner shadows, which gpui draws with one radius per
/// corner. The rest of the part is drawn. Read it, for instance, after a
/// frame, as the report of what the theme states and the window does not
/// show.
#[must_use]
pub fn dropped_shadows() -> Vec<Unmapped> {
    DROPPED.with(|dropped| dropped.borrow().iter().map(|home| Unmapped(home)).collect())
}

/// Records that shadows of the part at `home` were left out.
fn drop_shadows(home: &'static str) {
    DROPPED.with(|dropped| {
        if let Ok(mut dropped) = dropped.try_borrow_mut()
            && !dropped.contains(&home)
        {
            dropped.push(home);
        }
    });
}

/// Paints `layers` (the model's list, the front one first) outside `part`,
/// cut out of its box, faded by `fade`: each layer's box is the part's
/// grown by its spread, with its corners grown as CSS's, moved by its
/// offset and blurred by a Gaussian of half its `blur`. A pixel the part's
/// edge crosses holds the shadow by the share the box leaves of it, once
/// what the part lays over its edge, if anything, is laid over it: `under`,
/// the alpha of its fill and its line there composited ([`mesh::mesh`]).
/// Only the pixels within the window's content mask are computed, and a
/// mesh past [`mesh::BOUND`] is not drawn but reported at `home`
/// ([`dropped_shadows`]). Inner layers are left to
/// `Window::paint_inset_shadows`. The window is asked to tell the end of
/// the frame (`Window::on_next_frame`), which the mesh cache keeps its
/// meshes by ([`mesh::frame_watch`]).
pub(crate) fn paint_outer_shadows(
    part: RoundBox,
    layers: &[ShadowLayer],
    under: Option<f32>,
    fade: f32,
    home: &'static str,
    window: &mut Window,
) {
    let layers = outer_layers(layers, window.scale_factor());
    paint_mesh(part, &layers, under, fade, home, window);
}

/// Whether the shadow meshes wait for `window`'s next frame.
#[cfg(test)]
pub(crate) fn frame_watched(window: &Window) -> bool {
    mesh::watched(window.window_handle().window_id().as_u64())
}

/// [`paint_outer_shadows`] of `layers` in the window's device pixels, the
/// back one first.
fn paint_mesh(
    part: RoundBox,
    layers: &[MeshLayer],
    under: Option<f32>,
    fade: f32,
    home: &'static str,
    window: &mut Window,
) {
    if layers.is_empty() {
        return;
    }
    if let Some(end) = mesh::frame_watch(window.window_handle().window_id().as_u64()) {
        window.on_next_frame(move |_, _| drop(end));
    }
    let scale = window.scale_factor();
    let mask = window.content_mask().bounds;
    let Ok((patches, [x, y])) = outer_mesh(part, layers, under, scale, mask) else {
        drop_shadows(home);
        return;
    };
    let logical =
        |device: i32, origin: f64| px(((f64::from(device) + origin) / f64::from(scale)) as f32);
    for patch in patches.iter() {
        let [r, g, b, a] = patch.color;
        window.paint_quad(gpui::fill(
            Bounds::from_corners(
                point(logical(patch.x0, x), logical(patch.y0, y)),
                point(logical(patch.x1, x), logical(patch.y1, y)),
            ),
            gpui::Rgba {
                r,
                g,
                b,
                a: a * fade,
            },
        ));
    }
}

/// The mesh [`paint_mesh`] paints at `scale`, and the whole device
/// pixels it is moved by: it is built for the part's place within a device
/// pixel, so a part moved by whole pixels finds it in the cache. Only the
/// pixels within `mask` (logical) are computed.
fn outer_mesh(
    part: RoundBox,
    layers: &[MeshLayer],
    under: Option<f32>,
    scale: f32,
    mask: Bounds<Pixels>,
) -> Result<(Vec<mesh::Patch>, [f64; 2]), mesh::TooLarge> {
    let s = f64::from(scale);
    let origin = [
        (f64::from(part.left) * s).floor(),
        (f64::from(part.top) * s).floor(),
    ];
    let [ox, oy] = origin;
    let clip = [
        f64::from(f32::from(mask.left())) * s - ox,
        f64::from(f32::from(mask.top())) * s - oy,
        f64::from(f32::from(mask.right())) * s - ox,
        f64::from(f32::from(mask.bottom())) * s - oy,
    ];
    let under = under.map(|alpha| f64::from(alpha.clamp(0.0, 1.0)));
    Ok((
        mesh::mesh(&part.device(scale, origin), layers, under, clip)?,
        origin,
    ))
}

/// The outer layers of `layers` (the back one first), in the device pixels
/// of `scale`.
fn outer_layers(layers: &[ShadowLayer], scale: f32) -> Vec<MeshLayer> {
    let s = f64::from(scale);
    layers
        .iter()
        .rev()
        .filter(|layer| !layer.inset)
        .map(|layer| MeshLayer {
            growth: f64::from(layer.spread) * s,
            dx: f64::from(layer.offset_x) * s,
            dy: f64::from(layer.offset_y) * s,
            sigma: f64::from(layer.blur.max(0.0)) / 2.0 * s,
            color: [layer.color.r, layer.color.g, layer.color.b, layer.color.a],
        })
        .collect()
}

/// Whether the outer shadows `layers` of a part with the corner radii
/// `radii`, `continuous` or not, can be drawn: their numbers finite, and
/// their mesh at scale 1
/// within the connector's budget at every size of the box ([`mesh::fits`]),
/// as iced's painter refuses the shadows that pass its bound with the
/// part's stated radii (iced's I13 review, item 3); a pill
/// ([`crate::PILL_RADIUS`] or more) is round by the box it is painted on
/// alone, so its blur is judged as a square corner's. A larger scale, or a
/// large pill, may still pass it where it is painted; the shadows are then
/// left out and reported ([`dropped_shadows`]).
fn shadows_fit(radii: [f32; 4], continuous: bool, layers: &[ShadowLayer]) -> bool {
    let finite = layers.iter().all(|layer| {
        [layer.offset_x, layer.offset_y, layer.blur, layer.spread]
            .iter()
            .all(|n| n.is_finite())
    });
    let judged = |r: f32| if r >= crate::PILL_RADIUS { 0.0 } else { r };
    let part = DeviceBox {
        radii: radii.map(|r| [f64::from(judged(r)); 2]),
        continuous,
        ..DeviceBox::default()
    };
    finite && mesh::fits(&part, &outer_layers(layers, 1.0))
}

#[cfg(test)]
mod tests;
