//! Theme-drawn controls for the widgets gpui-component draws from its own
//! literals (feature `widgets`, on by default).
//!
//! gpui-component builds its checkbox, radio, switch, slider, progress bar and
//! spinner from sizes and alpha blends of its own, which no `ThemeColor` field
//! or `StyleRefinement` reaches: the indicator in rems per `Size`
//! (`checkbox.rs:283-291`), the switch's track and thumb likewise
//! (`switch.rs:220-225`), the slider's rail as its fill at 0.2
//! (`slider.rs:237`), the progress bar's track likewise
//! (`progress/progress.rs:151`), and the spinner as a turning icon
//! (`spinner.rs:25`). The controls here are built the way gpui-component
//! builds its own -- on gpui-base's headless primitives, which own
//! activation, focus, keyboard, dragging and the AccessKit role -- and paint
//! every part from the [`native_theme::ResolvedTheme`] home that
//! states it. The spinner
//! draws the application's icon set's own loading indicator, and an arc only
//! for a set without one.
//!
//! The tab bar joins them because no gpui-component `TabBar` variant draws
//! what `tab.*` states: each paints an idle tab transparent
//! (`tab/tab.rs:192`) and marks the selected one its own way, with a primary
//! underline or a frame in `border` (`tab/tab.rs`, `TabVariant`). The
//! separator joins them because gpui-component's draws its line a literal
//! `px(1.)` thick (`separator.rs:114-119`).
//!
//! Each widget reads the [`native_theme::ResolvedTheme`]
//! [`apply`](crate::apply) installed for the current colour mode as it
//! renders, through [`NativeTheme::resolved`](crate::NativeTheme::resolved)
//! (`ThemeSource`). With none installed, a length that is not finite, or a
//! value the look needs that the theme leaves unstated or states in a form
//! gpui cannot draw, it renders gpui-component's own control instead, so
//! nothing here ever paints a value no source gives.
//!
//! Rules:
//!
//! * a hover fill is the fill the theme states for the hovered state, as
//!   it is; an unstated hover leaves the part at rest. A tab's hover takes
//!   the place of its fill and is composited over the bar, source-over
//!   (`colors::over`), as Breeze paints it (docs/platform-facts.md §2.11),
//!   so a translucent one shows the bar under it, not the idle fill;
//! * each part of a disabled widget is dimmed once (`dim::Dim`,
//!   docs/platform-facts.md §2.1): a colour the theme states for `DISABLED`,
//!   another than enabled and at rest, is drawn as it is; where it states
//!   the same, the widget's `disabled_opacity` fades it, or, of a widget
//!   that has none, `colors.disabled_opacity`, a label with the opaque fill
//!   it stands on as one. A checkbox, a radio, a switch and a slider are
//!   faded whole by theirs, over the disabled colours too;
//! * a size the theme does not state keeps gpui-component's own value, named
//!   as a constant with its upstream line.
//!
//! Upstream citations are verified against gpui-component 1.2.0, gpui-base
//! 1.2.0 and gpui 0.3.0, unless a citation names another version.

/// `IntoElement` for a `RenderOnce` widget, as gpui's `#[derive(IntoElement)]`
/// writes it (gpui-macros `derive_into_element.rs`). Written out, so the
/// impl does not rest on the derive's path rewriting: the derive turns its
/// `gpui::` paths into `gpui_kit::` whenever the manifest names gpui-kit
/// (`gpui_pre_facade_paths.rs`).
macro_rules! into_element {
    ($($widget:ty),+ $(,)?) => {$(
        impl gpui::IntoElement for $widget {
            type Element = gpui::ViewElement<Self>;

            #[track_caller]
            fn into_element(self) -> Self::Element {
                gpui::ViewElement::new(self)
            }
        }
    )+};
}

mod checkbox;
mod dim;
mod frame;
mod inert;
mod own_icon;
mod progress;
mod separator;
mod slider;
mod spinner;
mod switch;
mod tab_bar;
#[cfg(test)]
mod tests;

pub use checkbox::{Checkbox, CheckboxLook, Radio, RadioGroup};
pub use progress::{ProgressBar, ProgressBarLook};
pub use separator::{Separator, SeparatorLook};
pub use slider::{Slider, SliderLook, ThumbOutline};
pub use spinner::{Spinner, SpinnerLook};
pub use switch::{Switch, SwitchLabelFont, SwitchLabelHome, SwitchLook};
pub use tab_bar::{Tab, TabBar, TabIndicator, TabLook, TabPage, TabPages};

into_element!(
    Checkbox,
    Radio,
    RadioGroup,
    Switch,
    Slider,
    ProgressBar,
    Spinner,
    TabBar,
    TabPage,
    Separator
);

use std::rc::Rc;

use gpui::{
    A11ySubtreeBuilder, App, Bounds, Element, ElementId, FontWeight, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, Pixels,
    SharedString, Styled as _, Window, accesskit, canvas, div, px, relative,
};
type Rgba = [u8; 4]; // A colour's 8-bit channels, `rgba`'s: the spinner keys indicators by it.

use crate::colors::over;

/// A part of a theme-drawn control, as [`PartBounds`] names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Part {
    /// A checkbox's box or a radio button's circle.
    Indicator,
    /// A checkbox's check mark or a radio button's dot, laid out whether it shows or not; a [`DropDown`]'s arrow.
    Mark,
    /// The text beside a checkbox, a radio button or a switch; a [`DropDown`]'s text in its field.
    Label,
    /// A switch's track, the rail a slider's thumb travels along, or the groove of [`ScrollBars`]' vertical bar.
    Track,
    /// The filled stretch of a slider's rail or a progress bar's track.
    Fill,
    /// A switch's or a slider's thumb; a range slider's end thumb; the handle of [`ScrollBars`]' vertical bar.
    Thumb,
    /// A range slider's start thumb.
    StartThumb,
    /// The tab at this index of a [`TabBar`].
    Tab(usize),
    /// The part of the tab at this index of a [`TabBar`] that the bar shows:
    /// [`Part::Tab`]'s bounds inside the strip the tabs scroll in, of no
    /// width where the tab is scrolled out of sight.
    TabSeen(usize),
    /// The line a [`TabBar`] stands on, of no height where none is drawn.
    TabBarLine,
    /// The segment at this index of a [`SegmentedControl`].
    Segment(usize),
    /// The line before the segment at this index: its start edge, no width, where none is drawn; not reported where the theme states a `segment_gap`.
    SegmentLine(usize),
    /// The item at this index of an [`Expander`], its title row and its open content.
    ExpanderItem(usize),
    /// The title row of an [`Expander`]'s item at this index.
    ExpanderHeader(usize),
    /// The arrow of an [`Expander`]'s item at this index.
    ExpanderArrow(usize),
    /// The title of an [`Expander`]'s item at this index.
    ExpanderTitle(usize),
    /// A [`Button`]'s frame or a [`DropDown`]'s field: the control's box less the margin it keeps round it (`button.body(NONE).margin`, `toolbar.button(NONE).margin`, `combo_box.field(NONE).margin`).
    Frame,
}

/// Where a theme-drawn control reports the bounds each of its parts was
/// laid out at, in window coordinates, outer edge of its border included --
/// for an application that measures its own layout, as the showcase's
/// layout dump does. Called while a frame lays the control out (gpui's
/// prepaint), for the parts the control draws, with the window being drawn;
/// a control drawn as gpui-component's own, with no native theme installed,
/// reports nothing. A frame that draws the control from the last one, as
/// GPUI Fast draws a view nothing changed for, does not lay it out and does
/// not call it: the parts are where they were. Nor does a frame in which
/// GPUI Fast composites a scroll area the control is in while it scrolls:
/// it draws the area's content moved by the scroll, without laying it out
/// (gpui-fast 0.1.15 src/fast/layers/paint.rs:233-235,
/// src/fast/layers/reuse.rs:39), so there the parts have moved by the
/// scroll since the last call.
pub type PartBounds = Rc<dyn Fn(Part, Bounds<Pixels>, &mut Window, &mut App)>;

/// An absolute, invisible box laid over a part whose border is `border`
/// wide, reaching out to the border's outer edge: an absolute child is laid
/// out inside its parent's border, so its insets go out by the border's
/// width. It hands `observer` its bounds, the part's.
fn part_bounds(part: Part, observer: &PartBounds, border: Pixels) -> impl IntoElement + use<> {
    part_bounds_above(part, observer, border, border)
}

/// [`part_bounds`] over a part whose bottom border is `bottom` wide and its
/// other sides' `border`.
fn part_bounds_above(
    part: Part,
    observer: &PartBounds,
    border: Pixels,
    bottom: Pixels,
) -> impl IntoElement + use<> {
    let observer = observer.clone();
    outer_edge(border, bottom, move |bounds, window, cx| {
        observer(part, bounds, window, cx)
    })
}

/// An absolute, invisible box laid over an element whose border is `border`
/// wide on its top, left and right and `bottom` on its bottom, reaching out
/// to the border's outer edge, that hands `record` its bounds, the
/// element's, while the frame is laid out (prepainted).
fn outer_edge<F>(border: Pixels, bottom: Pixels, record: F) -> impl IntoElement + use<F>
where
    F: FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
{
    canvas(record, |_, (), _, _| {})
        .absolute()
        .top(px(-f32::from(border)))
        .left(px(-f32::from(border)))
        .right(px(-f32::from(border)))
        .bottom(px(-f32::from(bottom)))
}

/// A control's root element whose accessibility node is marked disabled
/// while `disabled` is true; every other `Element` method is its inner
/// element's, and so is its `InteractiveElement` interactivity, so a
/// registration or a focus binding made on the wrapper lands on the inner
/// element (as gpui-base's forwards it, gpui-base 0.12.0
/// src/a11y_disabled.rs:63-67). GPUI has no `aria_disabled`. gpui-base's
/// wrapper of this shape, which its own controls are marked with, is not
/// offered as public API: `A11yDisabled` and `A11yDisabledExt` are `pub` in a
/// private module (gpui-base 0.12.0 src/a11y_disabled.rs:13, :28), the trait
/// is re-exported hidden as "not a public API" (src/lib.rs:124-127), the
/// struct is not exported and its constructor is `pub(crate)`
/// (src/a11y_disabled.rs:19). So the connector keeps its own copy.
struct A11yDisabled<E> {
    inner: E,
    disabled: bool,
}

impl<E> A11yDisabled<E> {
    fn new(inner: E, disabled: bool) -> Self {
        Self { inner, disabled }
    }
}

impl<E: InteractiveElement> InteractiveElement for A11yDisabled<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<E: Element> Element for A11yDisabled<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.inner
            .prepaint(id, inspector_id, bounds, request_layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(
            id,
            inspector_id,
            bounds,
            request_layout,
            prepaint,
            window,
            cx,
        );
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
        if self.disabled {
            node.set_disabled();
        }
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.inner.a11y_synthetic_children(prepaint, builder);
    }
}

/// A stated colour as gpui's.
fn color(rgba: Rgba) -> Hsla {
    crate::colors::rgba_to_hsla(rgba)
}
/// The theme's focus ring, which [`FocusRing::draw`] puts round a theme-drawn
/// control that has the focus, in place of gpui-component's `focus_ring_style`, which draws a
/// 3 px ring in `ThemeColor::ring` with its alpha set to 0.5 whatever the model
/// states (gpui-component 0.10.0 `src/styled.rs:11-12`, `focus_style`). gpui-component's
/// `Tab` now draws another, 2 px inset at the full colour, on keyboard focus
/// only (gpui-component 0.10.0 `src/tab/tab.rs:933`, `:962-973`).
///
/// The ring is placed as the model places one (0.8.0 spec §2, `FocusIndicator`, CSS's
/// `outline` and `outline-offset`): its base line is the element's edge moved
/// out by `focus_ring.offset` (inward where negative), at the left and the
/// right by `focus_ring.offset_sides` where the theme states it, its corners
/// `focus_ring.corners` where the theme states them, else the element's grown
/// by `focus_ring.offset`, floored at 0. The ring is a band `focus_ring.stroke`'s
/// width wide outward from that line in its colour, alpha included, and the second ring
/// `focus_ring.inner_stroke` states a band of its width inward from it; each band's far
/// edge is concentric. Each band is an absolute child laid out against the element's
/// padding box, so it moves nothing (as upstream's `focus_ring`), which puts its edges at the
/// border widths the element states, plus the offset, outside; an unstated border
/// width or radius is none, as gpui lays it out (upstream reads them the same
/// way, `src/styled.rs:331-355`). The same geometry as the iced connector's
/// `focus_ring::RingLook::quad` and the egui connector's `paint_focus_ring`
/// (`connectors/native-theme-iced/src/focus_ring.rs`,
/// `connectors/native-theme-egui/src/plugin.rs`).
///
/// No ring where the width is not positive or the width or an offset is not
/// finite. The ring is painted over the element, inside its edge too, where an
/// inset ring (libadwaita's, `offset` minus `width`) lies: the caller adds it
/// after the element's other children and after its own refinement, which it
/// reads the border and the corners from, and gpui paints an element's border
/// after its children (gpui-pre 0.3.12 `src/style.rs`, `Style::paint`), so
/// where the ring reaches inside the edge of an element whose border shows,
/// the border is drawn as a child before the ring, the element's own made
/// transparent.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FocusRing {
    /// `focus_ring.stroke`'s colour, as stated.
    color: Hsla,
    /// `focus_ring.stroke`'s width: positive and finite.
    width: f32,
    /// `focus_ring.offset`: finite.
    offset: f32,
    /// `focus_ring.offset_sides`, the offset where unstated: finite.
    sides: f32,
    /// The second ring, inward from the base line: `focus_ring.inner_stroke`'s
    /// colour and its positive, finite width; `None` where the theme states
    /// none.
    inner: Option<(Hsla, f32)>,
    /// The base line's corners, `focus_ring.corners`, top left, top right,
    /// bottom right, bottom left; `None` where the theme states none, and the
    /// element's grown by the offset are drawn.
    corners: Option<[f32; 4]>,
    /// How long it stays after the last key press, `focus_ring.timeout_ms`, as
    /// [`ThemeSource::ring`] reads it; `None` where it stays.
    stay: Option<ring_stay::Stay>,
    /// How it comes, `focus_ring.transition`, and how it goes, its
    /// `exit_transition` ([`ring_fade::RingFade`]); `None`: at once.
    motion: [Option<frame::Motion>; 2],
    /// How far outside its place its outer and its inner edge begin to come,
    /// `focus_ring.travel`: finite; none where the theme states none.
    travel: [f32; 2],
    /// How far outside its place they stand now.
    out: [f32; 2],
}

impl FocusRing {
    /// The ring a 0.8.0 theme states, read from the homes of its fields:
    /// `focus_ring.stroke`'s colour and width, its offsets
    /// (`focus_ring.offset`, `focus_ring.offset_sides`), the second ring
    /// inside it (`focus_ring.inner_stroke`) and the corners of its base line
    /// (`focus_ring.corners`); `Ok(None)` where the ring has no stroke, or one
    /// of a width that is not positive, or a width or an offset that is not
    /// finite.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the indicator is not a ring (`focus_ring.kind`: a
    /// fill or an underline, which no theme-drawn control draws), a stroke
    /// is stated per side, or the corners are concentric, which needs the
    /// container's radius.
    fn of(r: &native_theme::ResolvedTheme) -> Mapped<Option<Self>> {
        Self::indicator(&r.focus_ring, &RingHomes::GLOBAL)
    }

    /// The ring the indicator `f` states, as [`FocusRing::of`] reads the
    /// global one, the homes of its fields, and of its errors, `homes`.
    fn indicator(f: &FocusIndicator, homes: &RingHomes) -> Mapped<Option<Self>> {
        use native_theme::{FocusKind, Stroke};
        if f.kind != FocusKind::Ring {
            return Err(Unmapped(homes.kind));
        }
        let (width, stroke_color) = match &f.stroke {
            Stroke::None => return Ok(None),
            Stroke::Uniform { width, color, .. } => (*width, *color),
            _ => return Err(Unmapped(homes.stroke)),
        };
        let inner = match &f.inner_stroke {
            Stroke::None => None,
            Stroke::Uniform { width, color, .. } => {
                (width.is_finite() && *width > 0.0).then(|| (crate::hsla(*color), *width))
            }
            _ => return Err(Unmapped(homes.inner_stroke)),
        };
        let corners = match &f.corners {
            Some(corners) => Some(ring_corners(corners, homes.corners)?),
            None => None,
        };
        let (offset, sides) = (f.offset, f.offset_sides.unwrap_or(f.offset));
        let drawn = [width, offset, sides].iter().all(|v| v.is_finite()) && width > 0.0;
        let travel = f.travel.map(|travel| [travel.outer, travel.inner]);
        Ok(drawn.then(|| Self {
            color: crate::hsla(stroke_color),
            width,
            offset,
            sides,
            inner,
            corners,
            stay: None,
            motion: [f.transition, f.exit_transition].map(frame::Motion::drawn),
            travel: travel
                .filter(|travel| travel.iter().all(|v| v.is_finite()))
                .unwrap_or_default(),
            out: [0.0; 2],
        }))
    }

    /// Its bands round an element whose border widths are `edges` and whose
    /// corners are `radii`: the ring, and the second one inside it where the
    /// theme states one, their edges where they stand now ([`placed`](Self::placed)).
    fn bands(self, edges: [f32; 4], radii: [f32; 4]) -> impl Iterator<Item = gpui::Div> {
        let ([offset, sides], width) = self.placed();
        let base = self.base_corners(radii);
        let look = ring_band(base.map(|r| r + width), width, self.color);
        let grown = [offset + width, sides + width];
        let ring = band(edges, grown, Some(FOCUS_RING_SELECTOR), &look);
        let inner = self.inner.map(|(color, width)| {
            let look = ring_band(base, width, color);
            band(
                edges,
                [offset, sides],
                Some(FOCUS_RING_INNER_SELECTOR),
                &look,
            )
        });
        [Some(ring), inner].into_iter().flatten()
    }

    /// Where its base line lies now out from the element's edge, above and
    /// below and at the sides, and how wide the ring is from it outward: its
    /// place and its width, each edge moved as far as it still has to come,
    /// the outer one never inside the inner.
    fn placed(&self) -> ([f32; 2], f32) {
        let [outer, inner] = self.out;
        let width = (self.width + outer - inner).max(0.0);
        ([self.offset, self.sides].map(|out| out + inner), width)
    }

    /// The corners of its base line round an element whose corners are
    /// `radii`, where it lies now: a stated round one grows as the line moves
    /// out, and a stated square one stays square.
    fn base_corners(&self, radii: [f32; 4]) -> [f32; 4] {
        let [_, inner] = self.out;
        match self.corners {
            Some(corners) => corners.map(|r| if r > 0.0 { r + inner } else { 0.0 }),
            None => radii.map(|r| r + self.offset + inner),
        }
        .map(|r| r.max(0.0))
    }

    /// `element` with the ring over it, and the second ring inside the first
    /// where the theme states one.
    fn draw<E: gpui::Styled + gpui::ParentElement>(self, mut element: E, window: &Window) -> E {
        let rem = window.rem_size();
        let length = |l: Option<gpui::AbsoluteLength>| {
            l.map(|l| f32::from(l.to_pixels(rem))).unwrap_or_default()
        };
        let style = element.style();
        let edges = [
            length(style.border_widths.top),
            length(style.border_widths.right),
            length(style.border_widths.bottom),
            length(style.border_widths.left),
        ];
        let radii = [
            length(style.corner_radii.top_left),
            length(style.corner_radii.top_right),
            length(style.corner_radii.bottom_right),
            length(style.corner_radii.bottom_left),
        ];
        // The least the ring's inner edge lies out from the element's edge.
        let least = self.offset.min(self.sides);
        let reach = match self.inner {
            Some((_, width)) => least - width,
            None => least,
        };
        let border_shows = style.border_color.is_some_and(|c| !c.is_transparent())
            && edges.iter().any(|w| *w > 0.0);
        if border_shows && reach < 0.0 {
            let own = gpui::StyleRefinement {
                border_widths: style.border_widths.clone(),
                border_color: style.border_color,
                border_style: style.border_style,
                corner_radii: style.corner_radii.clone(),
                ..Default::default()
            };
            style.border_color = Some(gpui::transparent_black());
            element = element.child(band(edges, [0.0; 2], None, &own));
        }
        element.children(ring_stay::staying(self, move |ring| {
            ring.bands(edges, radii)
        }))
    }
}

/// Where a 0.8.0 theme states a focus indicator the theme-drawn controls
/// cannot draw, its home: `focus_ring.kind` for a fill or an underline,
/// `focus_ring.stroke.color` or `focus_ring.inner_stroke.color` for a ring stated
/// per side, `focus_ring.corners` for concentric corners; `None` where they
/// draw the theme's ring, or the theme states none. The check their ring
/// passes (`FocusRing::of`).
#[must_use]
pub fn focus_ring_unmapped(r: &native_theme::ResolvedTheme) -> Option<Unmapped> {
    FocusRing::of(r).err()
}

/// The homes of a focus indicator's fields, which [`Unmapped`] names where a
/// theme-drawn control cannot draw one: the global ring's (`focus_ring`), or
/// the ring a part states of its own (`PartStyle.focus`), read at the part's
/// focused state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingHomes {
    /// The indicator's `kind`.
    pub kind: &'static str,
    /// Its `stroke`, stated per side.
    pub stroke: &'static str,
    /// Its `inner_stroke`, stated per side.
    pub inner_stroke: &'static str,
    /// Its `corners`, concentric.
    pub corners: &'static str,
    /// Its `offset` or `offset_sides`, where a control cannot place it.
    pub offset: &'static str,
}

impl RingHomes {
    /// The global ring's, `focus_ring`.
    pub const GLOBAL: Self = Self {
        kind: "focus_ring.kind",
        stroke: "focus_ring.stroke.color",
        inner_stroke: "focus_ring.inner_stroke.color",
        corners: "focus_ring.corners",
        offset: "focus_ring.offset",
    };
    /// The theme-drawn check box's indicator's own, `checkbox.indicator`.
    pub const CHECKBOX: Self = Self {
        kind: "checkbox.indicator(FOCUSED).focus.kind",
        stroke: "checkbox.indicator(FOCUSED).focus.stroke.color",
        inner_stroke: "checkbox.indicator(FOCUSED).focus.inner_stroke.color",
        corners: "checkbox.indicator(FOCUSED).focus.corners",
        offset: "checkbox.indicator(FOCUSED).focus.offset",
    };
    /// The theme-drawn radio's indicator's own, `radio.indicator`.
    pub const RADIO: Self = Self {
        kind: "radio.indicator(FOCUSED).focus.kind",
        stroke: "radio.indicator(FOCUSED).focus.stroke.color",
        inner_stroke: "radio.indicator(FOCUSED).focus.inner_stroke.color",
        corners: "radio.indicator(FOCUSED).focus.corners",
        offset: "radio.indicator(FOCUSED).focus.offset",
    };
    /// The theme-drawn check box's own, `checkbox.container`: a line under
    /// its label, or a ring round its indicator and its label.
    pub const CHECKBOX_CONTAINER: Self = Self {
        kind: "checkbox.container(FOCUSED).focus.kind",
        stroke: "checkbox.container(FOCUSED).focus.stroke.color",
        inner_stroke: "checkbox.container(FOCUSED).focus.inner_stroke.color",
        corners: "checkbox.container(FOCUSED).focus.corners",
        offset: "checkbox.container(FOCUSED).focus.offset",
    };
    /// The theme-drawn radio's own, `radio.container`: a line under its
    /// label, or a ring round its indicator and its label.
    pub const RADIO_CONTAINER: Self = Self {
        kind: "radio.container(FOCUSED).focus.kind",
        stroke: "radio.container(FOCUSED).focus.stroke.color",
        inner_stroke: "radio.container(FOCUSED).focus.inner_stroke.color",
        corners: "radio.container(FOCUSED).focus.corners",
        offset: "radio.container(FOCUSED).focus.offset",
    };
    /// The theme-drawn switch's track's own, `switch.track`.
    pub const SWITCH: Self = Self {
        kind: "switch.track(FOCUSED).focus.kind",
        stroke: "switch.track(FOCUSED).focus.stroke.color",
        inner_stroke: "switch.track(FOCUSED).focus.inner_stroke.color",
        corners: "switch.track(FOCUSED).focus.corners",
        offset: "switch.track(FOCUSED).focus.offset",
    };
    /// The theme-drawn slider's thumb's own, `slider.thumb`.
    pub const SLIDER: Self = Self {
        kind: "slider.thumb(FOCUSED).focus.kind",
        stroke: "slider.thumb(FOCUSED).focus.stroke.color",
        inner_stroke: "slider.thumb(FOCUSED).focus.inner_stroke.color",
        corners: "slider.thumb(FOCUSED).focus.corners",
        offset: "slider.thumb(FOCUSED).focus.offset",
    };
    /// The theme-drawn tab bar's tab's own, `tab.tab`.
    pub const TAB: Self = Self {
        kind: "tab.tab(FOCUSED).focus.kind",
        stroke: "tab.tab(FOCUSED).focus.stroke.color",
        inner_stroke: "tab.tab(FOCUSED).focus.inner_stroke.color",
        corners: "tab.tab(FOCUSED).focus.corners",
        offset: "tab.tab(FOCUSED).focus.offset",
    };
    /// The text field's own, `input.field`.
    pub const INPUT: Self = Self {
        kind: "input.field(FOCUSED).focus.kind",
        stroke: "input.field(FOCUSED).focus.stroke.color",
        inner_stroke: "input.field(FOCUSED).focus.inner_stroke.color",
        corners: "input.field(FOCUSED).focus.corners",
        offset: "input.field(FOCUSED).focus.offset",
    };
    /// The text area's own, `text_area.field`.
    pub const TEXT_AREA: Self = Self {
        kind: "text_area.field(FOCUSED).focus.kind",
        stroke: "text_area.field(FOCUSED).focus.stroke.color",
        inner_stroke: "text_area.field(FOCUSED).focus.inner_stroke.color",
        corners: "text_area.field(FOCUSED).focus.corners",
        offset: "text_area.field(FOCUSED).focus.offset",
    };
    /// A view's frame's own, `list.container` ([`ViewFrame`]).
    pub const VIEW: Self = Self {
        kind: "list.container(FOCUSED).focus.kind",
        stroke: "list.container(FOCUSED).focus.stroke.color",
        inner_stroke: "list.container(FOCUSED).focus.inner_stroke.color",
        corners: "list.container(FOCUSED).focus.corners",
        offset: "list.container(FOCUSED).focus.offset",
    };
    /// The theme-drawn expander's title row's own, `expander.header`.
    pub const EXPANDER: Self = Self {
        kind: "expander.header(FOCUSED).focus.kind",
        stroke: "expander.header(FOCUSED).focus.stroke.color",
        inner_stroke: "expander.header(FOCUSED).focus.inner_stroke.color",
        corners: "expander.header(FOCUSED).focus.corners",
        offset: "expander.header(FOCUSED).focus.offset",
    };
    /// The theme-drawn link's own, `link.container`.
    pub const LINK: Self = Self {
        kind: "link.container(FOCUSED).focus.kind",
        stroke: "link.container(FOCUSED).focus.stroke.color",
        inner_stroke: "link.container(FOCUSED).focus.inner_stroke.color",
        corners: "link.container(FOCUSED).focus.corners",
        offset: "link.container(FOCUSED).focus.offset",
    };
    /// The theme-drawn button's body's own, `button.body`.
    pub const BUTTON: Self = Self {
        kind: "button.body(FOCUSED).focus.kind",
        stroke: "button.body(FOCUSED).focus.stroke.color",
        inner_stroke: "button.body(FOCUSED).focus.inner_stroke.color",
        corners: "button.body(FOCUSED).focus.corners",
        offset: "button.body(FOCUSED).focus.offset",
    };
    /// The theme-drawn toolbar button's own, `toolbar.button`.
    pub const TOOLBAR_BUTTON: Self = Self {
        kind: "toolbar.button(FOCUSED).focus.kind",
        stroke: "toolbar.button(FOCUSED).focus.stroke.color",
        inner_stroke: "toolbar.button(FOCUSED).focus.inner_stroke.color",
        corners: "toolbar.button(FOCUSED).focus.corners",
        offset: "toolbar.button(FOCUSED).focus.offset",
    };
    /// The theme-drawn drop-down's field's own, `combo_box.field`.
    pub const COMBO_BOX: Self = Self {
        kind: "combo_box.field(FOCUSED).focus.kind",
        stroke: "combo_box.field(FOCUSED).focus.stroke.color",
        inner_stroke: "combo_box.field(FOCUSED).focus.inner_stroke.color",
        corners: "combo_box.field(FOCUSED).focus.corners",
        offset: "combo_box.field(FOCUSED).focus.offset",
    };
}

/// The focus indicator a theme-drawn control draws round its part, `part`
/// read at its focused state (0.8.0 spec §2, `FocusIndicator`: a preset states
/// `PartStyle.focus` on a focusable part where its platform's indicator has
/// a source), with the homes of its fields: the part's own where the theme
/// states one, at `homes`; none where it states the part has none; else the
/// global ring, `focus_ring`, at [`RingHomes::GLOBAL`].
#[must_use]
pub fn part_focus<'a>(
    r: &'a native_theme::ResolvedTheme,
    part: &'a native_theme::PartStyle,
    homes: RingHomes,
) -> Option<(&'a FocusIndicator, RingHomes)> {
    if part.stated.contains(native_theme::PartStated::FOCUS) {
        part.focus.as_deref().map(|f| (f, homes))
    } else {
        Some((&r.focus_ring, RingHomes::GLOBAL))
    }
}

/// Where the focus indicator a theme-drawn control draws round `part`
/// ([`part_focus`]) is one it cannot draw, its home, as
/// [`focus_ring_unmapped`] names the global ring's; `None` where it draws
/// the indicator, or there is none.
#[must_use]
pub fn part_ring_unmapped(
    r: &native_theme::ResolvedTheme,
    part: &native_theme::PartStyle,
    homes: RingHomes,
) -> Option<Unmapped> {
    let (f, homes) = part_focus(r, part, homes)?;
    FocusRing::indicator(f, &homes).err()
}

/// A 0.8.0 focus ring's stroke colour (`focus_ring.stroke`, or its
/// `inner_stroke`), as the theme-drawn controls' ring takes it
/// (`FocusRing::of`), where stated as one stroke of one colour; `None`
/// where the ring has no such stroke, or one stated per side, which they do
/// not draw ([`focus_ring_unmapped`]).
#[must_use]
pub fn ring_stroke_color_of(stroke: &native_theme::Stroke) -> Option<Hsla> {
    match stroke {
        native_theme::Stroke::Uniform { color, .. } => Some(crate::hsla(*color)),
        _ => None,
    }
}

/// A stated ring's `corners` as gpui rounds a box, corner by corner, top
/// left, top right, bottom right, bottom left: square corners are no radius,
/// a pill gpui-component's full radius, which gpui clamps to half the
/// shorter side ([`crate::PILL_RADIUS`]). gpui's corner is circular,
/// so a continuous curve is drawn as the circular corner of its radius (spec
/// §10, rule 2).
///
/// # Errors
///
/// [`Unmapped`] `home` (`focus_ring.corners`, or a part's own ring's) for a
/// concentric radius, which needs the container's radius.
fn ring_corners(corners: &native_theme::Corners, home: &'static str) -> Mapped<[f32; 4]> {
    use native_theme::CornerRadius;
    match corners.radius {
        CornerRadius::None => Ok([0.0; 4]),
        CornerRadius::Uniform(r) => Ok([r; 4]),
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => Ok([top_left, top_right, bottom_right, bottom_left]),
        CornerRadius::Pill => Ok([crate::PILL_RADIUS; 4]),
        _ => Err(Unmapped(home)),
    }
}

/// A ring's band as a box's border: `width` wide in `color`, the box's
/// corners `radii` (top left, top right, bottom right, bottom left).
fn ring_band(radii: [f32; 4], width: f32, color: Hsla) -> gpui::StyleRefinement {
    let [top_left, top_right, bottom_right, bottom_left] = radii.map(|r| Some(px(r).into()));
    let mut band = gpui::StyleRefinement::default();
    band.border_widths.top = Some(px(width).into());
    band.border_widths.right = Some(px(width).into());
    band.border_widths.bottom = Some(px(width).into());
    band.border_widths.left = Some(px(width).into());
    band.border_color = Some(color);
    band.corner_radii.top_left = top_left;
    band.corner_radii.top_right = top_right;
    band.corner_radii.bottom_right = bottom_right;
    band.corner_radii.bottom_left = bottom_left;
    band
}

/// An absolute box over an element whose border widths are `edges` (top,
/// right, bottom, left), its edge the element's grown by `grow`, above and
/// below by the first and at the left and the right by the second, styled by
/// `look`, under the debug selector `selector` where one is given.
fn band(
    edges: [f32; 4],
    [grow, sides]: [f32; 2],
    selector: Option<&'static str>,
    look: &gpui::StyleRefinement,
) -> gpui::Div {
    use gpui::prelude::FluentBuilder as _;
    use gpui_component::StyledExt as _;
    let [top, right, bottom, left] = edges;
    div()
        .when_some(selector, |band, selector| {
            band.debug_selector(move || selector.into())
        })
        .flex_none()
        .absolute()
        .top(px(-(grow + top)))
        .right(px(-(sides + right)))
        .bottom(px(-(grow + bottom)))
        .left(px(-(sides + left)))
        .refine_style(look)
}

/// The debug selector of the ring [`FocusRing::draw`] draws.
const FOCUS_RING_SELECTOR: &str = "native-focus-ring";

/// The debug selector of the second ring [`FocusRing::draw`] draws inside the
/// first.
const FOCUS_RING_INNER_SELECTOR: &str = "native-focus-ring-inner";

/// Whether a theme-drawn control's focus followed a key, decided when it gets the focus
/// and kept until it loses it (docs/issues/0004_kde-open-items-rationale.md D4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FocusVisible {
    /// Whether the control held the focus at its last render.
    focused: bool,
    /// `Window::last_input_was_keyboard` at the render that first saw it focused.
    keyboard: bool,
}

/// How a theme-drawn control that is `focused` has the focus, its state keyed by `key`
/// (the control's id and `"focus-visible"`): `None` where it has none, else whether the
/// focus followed a key press, which [`ThemeSource::ring`] takes for its rings.
///
/// Where the theme says the platform shows its ring for keyboard focus only
/// (`focus_ring.trigger`, keyboard-only), a control draws it only for a focus that
/// followed a key press, decided when it gets the focus and kept until it loses it. The
/// answer is taken at render, so a control that loses the focus and gets it back with no
/// frame between keeps the first answer. There a window made active again gives the focus
/// back as no key's ([`regained_focus_by_no_key`]).
fn focus_seen(
    key: impl Into<ElementId>,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<bool> {
    let (_, seen) = focus_kept(key, focused, false, window, cx);
    seen
}

/// [`focus_seen`] for a control whose press gives it the focus: one that was
/// pressed since its last render with a key as the input before
/// (`after_key`) has the focus as by that key.
fn focus_seen_pressed(
    key: impl Into<ElementId>,
    focused: bool,
    after_key: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<bool> {
    let (_, seen) = focus_kept(key, focused, after_key, window, cx);
    seen
}

/// [`focus_seen_pressed`], with the state that keeps the answer.
fn focus_kept(
    key: impl Into<ElementId>,
    focused: bool,
    after_key: bool,
    window: &mut Window,
    cx: &mut App,
) -> (gpui::Entity<FocusVisible>, Option<bool>) {
    let state = window.use_keyed_state(key, cx, |window, cx| {
        regained_focus_by_no_key(window, cx, |seen: &mut FocusVisible| {
            seen.keyboard = false;
        });
        FocusVisible::default()
    });
    let last = *state.read(cx);
    let mut seen = last;
    if focused && after_key {
        seen.keyboard = true;
    } else if focused && !last.focused {
        seen.keyboard = window.last_input_was_keyboard();
    } else if !focused {
        seen.keyboard = false;
    }
    seen.focused = focused;
    if seen != last {
        state.update(cx, |stored, _| *stored = seen);
    }
    (state, focused.then_some(seen.keyboard))
}

/// The state flag of a focus that followed a key press (`by_key`):
/// `FOCUS_VISIBLE`, else `FOCUSED`.
fn focus_state(by_key: bool) -> WidgetState {
    if by_key {
        WidgetState::FOCUS_VISIBLE
    } else {
        WidgetState::FOCUSED
    }
}

/// A control's checked and disabled state flags.
fn checked_disabled(checked: bool, disabled: bool) -> WidgetState {
    let on = |set: bool, flag: WidgetState| if set { flag } else { WidgetState::NONE };
    on(checked, WidgetState::CHECKED) | on(disabled, WidgetState::DISABLED)
}

/// Whether the 0.8.0 theme `r` states a ring of its own for the part `part`
/// gives at the focused state ([`focus_state`] of `by_key`), which the
/// control then draws round that part ([`part_focus`]).
fn states_own_focus(
    r: &native_theme::ResolvedTheme,
    by_key: bool,
    part: impl FnOnce(&native_theme::ResolvedTheme, WidgetState) -> native_theme::PartStyle,
) -> bool {
    part(r, focus_state(by_key))
        .stated
        .contains(native_theme::PartStated::FOCUS)
}

/// Whether the window's present focus followed a key, for a control whose focus handles are
/// not its own (`TabBar`: gpui-base's `Tab` keeps each tab's): decided at the render that
/// first sees the focus on another element, and kept until it moves again
/// (docs/issues/0004_kde-open-items-rationale.md D4). Taken at render, as `ring_shows`' answer.
/// A window made active again gives the focus back as no key's where the theme says so
/// ([`regained_focus_by_no_key`]).
fn focus_followed_key(key: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> bool {
    let now = window.focused(cx).map(|handle| handle.downgrade());
    let state = window.use_keyed_state(key, cx, |window, cx| {
        regained_focus_by_no_key(
            window,
            cx,
            |stored: &mut (Option<gpui::WeakFocusHandle>, bool)| {
                stored.1 = false;
            },
        );
        (None::<gpui::WeakFocusHandle>, false)
    });
    let (stored, by_key) = state.read(cx).clone();
    if stored == now {
        return by_key;
    }
    let by_key = now.is_some() && window.last_input_was_keyboard();
    state.update(cx, |stored, _| *stored = (now, by_key));
    by_key
}

/// Has the focus answer of the keyed state `cx` builds made no key's by `no_key` each time
/// the window is made active again, where the installed theme shows its focus ring for
/// keyboard focus only (`focus_ring.trigger` is `FocusTrigger::KeyboardOnly`): the focus the
/// window gives back then followed no key, so its ring is gone until a key moves the focus,
/// as KDE's line edit, check box, segmented tool buttons and Kirigami switch draw none
/// after the window's activation (kde-more.md K949, K1009, K1010). Under any other trigger,
/// or none, the answer stands. The hook ends with the state.
fn regained_focus_by_no_key<T: 'static>(
    window: &mut Window,
    cx: &mut gpui::Context<T>,
    no_key: fn(&mut T),
) {
    cx.observe_window_activation(window, move |state, window, cx| {
        if gives_back_by_no_key(window, cx) {
            no_key(state);
            cx.notify();
        }
    })
    .detach();
}

/// Whether the window, whose activation changed, gives the focus back as no
/// key's ([`regained_focus_by_no_key`]).
fn gives_back_by_no_key(window: &Window, cx: &App) -> bool {
    window.is_window_active()
        && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
            r.focus_ring.trigger == Some(FocusTrigger::KeyboardOnly)
        })
}

/// One colour of a control faded as one widget over `ground`, the colour
/// under the control: `colour` composited over `under`, the part it is
/// painted on (the ground itself, or a fill already composited over it),
/// then faded by `opacity` over `ground`. A platform that dims a disabled
/// control by opacity fades the finished control as a whole
/// (docs/platform-facts.md §2.1.6: libadwaita's `filter: Opacity(..)`),
/// where gpui fades each quad on its own (gpui src/window.rs:5496-5504,
/// `paint_quad`), which would show a faded part through another.
fn faded(ground: Hsla, under: Hsla, colour: Hsla, opacity: f32) -> Hsla {
    over(ground, over(under, colour).opacity(opacity))
}

/// The opacity of a control, `disabled` or not: its `disabled_opacity`, the
/// whole-widget fade a platform states on top of its disabled colours
/// (docs/platform-facts.md §2.1.6), when disabled; 1 when enabled, or when the
/// opacity is not a finite number.
fn disabled_opacity(disabled: bool, opacity: f32) -> f32 {
    if disabled && opacity.is_finite() {
        opacity.clamp(0., 1.)
    } else {
        1.
    }
}

/// [`disabled_opacity`] of a 0.8.0 widget's `disabled_opacity`, which is
/// `None` where no source states a whole-widget fade: the control is then not
/// faded, 1, as where the platform dims by its disabled colours alone.
fn disabled_opacity_of(disabled: bool, opacity: Option<f32>) -> f32 {
    match opacity {
        Some(opacity) => disabled_opacity(disabled, opacity),
        None => 1.,
    }
}

/// How strong gpui-component leaves a disabled control: its enabled look at
/// this opacity, once (gpui-component 1.2.0 styled.rs, `DISABLED_OPACITY`).
const KIT_DISABLED: f32 = 0.5;

/// gpui-component's disabled look ([`KIT_DISABLED`]), which a control gives
/// the parts its theme states no look of for `DISABLED` (0.8.0 spec §10, rule
/// 0). Where the theme fades the control by an opacity of its own below 1
/// such a part stays as it is enabled, as that opacity dims it: a part is
/// dimmed once (docs/platform-facts.md §2.1.6).
#[derive(Clone, Copy)]
struct KitDisabled {
    halves: bool,
    /// The window's background without its transparency, as gpui-component
    /// takes it (styled.rs, `opaque_background`); `None` where the theme
    /// states none gpui can draw.
    ground: Option<Hsla>,
}

impl KitDisabled {
    /// Of a control of the theme `r` whose `disabled_opacity` is `own`.
    fn of(r: &native_theme::ResolvedTheme, own: Option<f32>) -> Self {
        let frame = r.window.frame(native_theme::WindowState::default());
        let ground = crate::fill(&frame, "window.frame(normal).fill").ok();
        Self {
            halves: !own.is_some_and(|opacity| opacity < 1.0),
            ground: ground.map(|ground| {
                if ground.a > 0.0 {
                    ground.alpha(1.)
                } else if r.is_dark() {
                    gpui::black()
                } else {
                    gpui::white()
                }
            }),
        }
    }

    /// `colour` of a fill, of a line round an empty box or of a label.
    fn part(self, colour: Hsla) -> Hsla {
        if self.halves {
            colour.opacity(KIT_DISABLED)
        } else {
            colour
        }
    }

    /// What [`part`](Self::part) makes of a fill, for the gradients over it.
    fn layers(self) -> frame::LayerFade {
        if self.halves {
            frame::LayerFade::dimmed(KIT_DISABLED)
        } else {
            frame::LayerFade::NONE
        }
    }

    /// What [`on_fill`](Self::on_fill) makes of one, for the gradients over
    /// it.
    fn layers_on_fill(self) -> frame::LayerFade {
        match self.ground {
            Some(ground) if self.halves => frame::LayerFade::NONE.over(ground, KIT_DISABLED),
            _ => self.layers(),
        }
    }

    /// `colour` of a mark or a thumb on the control's enabled fill `under`:
    /// opaque, as it shows over the window's background, so that the faded
    /// fill does not show through it (styled.rs, `disabled_on_fill`).
    fn on_fill(self, under: Hsla, colour: Hsla) -> Hsla {
        match self.ground {
            Some(ground) if self.halves && colour.a > 0.0 => {
                faded(ground, over(ground, under), colour, KIT_DISABLED)
            }
            _ => self.part(colour),
        }
    }

    /// `colour` of the line round the enabled fill `under`: none where it is
    /// the fill's own colour, which two translucent layers of it would show
    /// (styled.rs, `DISABLED_OPACITY`).
    fn line(self, under: Hsla, colour: Hsla) -> Hsla {
        if self.halves && colour == under {
            gpui::transparent_black()
        } else {
            self.on_fill(under, colour)
        }
    }
}

/// The opacity that dims the label of an item row at `state`, a list's, a
/// table's, a sidebar's, a drop-down's or a menu's, `label` giving the
/// theme's answer at a state; `None` where nothing is to dim. An item row has
/// no `disabled_opacity` of its own, and a platform dims by one mechanism
/// (docs/platform-facts.md §2.1.6), one for every row, a selected or a
/// hovered one too: where the theme states another colour at `DISABLED` than
/// at rest, a disabled row's colour is the dimmed one and stands as it is;
/// where it states the same one, `colors.disabled_opacity` dims it.
fn item_opacity(
    r: &ResolvedTheme,
    state: WidgetState,
    label: impl Fn(WidgetState) -> TextStyle,
) -> Option<f32> {
    let colour = |at| crate::text_color_of(&label(at));
    let same = state.contains(WidgetState::DISABLED)
        && colour(WidgetState::NONE) == colour(WidgetState::DISABLED);
    let opacity = disabled_opacity(same, r.colors.disabled_opacity);
    (opacity < 1.).then_some(opacity)
}

/// The opacity that dims such a row's icon, `row` its label's
/// ([`item_opacity`]): `row`; `None` where the theme states the icon's own
/// dimming, another colour, opacity or rendering at `DISABLED` than at rest.
fn item_icon_opacity(row: Option<f32>, icon: impl Fn(WidgetState) -> IconStyle) -> Option<f32> {
    let drawn = |state| {
        let icon = icon(state);
        let has = |bit| icon.stated.contains(bit);
        (
            has(IconStated::COLOR).then_some(icon.color),
            has(IconStated::OPACITY).then_some(icon.opacity),
            has(IconStated::RENDERING_MODE).then_some(icon.rendering_mode),
        )
    };
    row.filter(|_| drawn(WidgetState::NONE) == drawn(WidgetState::DISABLED))
}

/// The opacity that dims what such a row's label colour does not reach, a
/// picture or a box in colours of its own, `row` the label's
/// ([`item_opacity`]): `colors.disabled_opacity` where the label is dimmed
/// by its own colour alone; `None` where `row` dims the picture with it, and
/// where nothing is to dim.
fn item_picture_opacity(r: &ResolvedTheme, row: Option<f32>, state: WidgetState) -> Option<f32> {
    let left = row.is_none() && state.contains(WidgetState::DISABLED);
    let opacity = disabled_opacity(left, r.colors.disabled_opacity);
    (opacity < 1.).then_some(opacity)
}

/// How such a row's icon is drawn where it keeps colours of its own: as
/// `icon` states at `state`, and dimmed as [`item_picture_opacity`] says
/// where it states no dimming of its own ([`item_icon_opacity`]). One of a
/// single colour takes the label's dimmed colour.
fn item_own_colours(
    r: &ResolvedTheme,
    row: Option<f32>,
    state: WidgetState,
    icon: impl Fn(WidgetState) -> IconStyle,
) -> crate::icons::OwnColours {
    let mut own = crate::icons::OwnColours::of(&icon(state));
    if let Some(dim) = item_icon_opacity(item_picture_opacity(r, row, state), icon) {
        own.opacity = Some(own.opacity.map_or(dim, |stated| stated * dim));
    }
    own
}

/// `content` dimmed by `opacity`, where there is one.
fn at_opacity<E: gpui::Styled>(content: E, opacity: Option<f32>) -> E {
    match opacity {
        Some(opacity) => content.opacity(opacity),
        None => content,
    }
}

/// `colour` dimmed by `opacity`, where there is one.
fn colour_at(colour: Hsla, opacity: Option<f32>) -> Hsla {
    match opacity {
        Some(opacity) => colour.opacity(opacity),
        None => colour,
    }
}

/// A stated length in pixels, or `None` when it is not a finite,
/// non-negative number: the widget then falls back to gpui-component's own
/// control (gpui-widgets spec §1.1).
fn length(v: f32) -> Option<Pixels> {
    (v.is_finite() && v >= 0.0).then(|| px(v))
}

/// A line's widths, top, right, bottom, left
/// ([`control_line`](crate::control_line)), as a look holds them: the one
/// width where all four are equal, and the four as `Some` where they
/// differ, a line on some sides only; `None` where one is not a finite,
/// non-negative number.
fn line_widths(widths: [f32; 4]) -> Option<(Pixels, Option<[Pixels; 4]>)> {
    let [top, right, bottom, left] = widths;
    let sides = [length(top)?, length(right)?, length(bottom)?, length(left)?];
    let widest = sides.into_iter().fold(Pixels::ZERO, Pixels::max);
    let even = sides.iter().all(|&side| side == widest);
    Some((widest, (!even).then_some(sides)))
}

/// `el` edged `width` wide on every side, or, where the theme states the
/// line on some sides only, `sides` wide, top, right, bottom, left: gpui's
/// border, of one colour, in either.
fn edged<E: gpui::Styled>(el: E, width: Pixels, sides: Option<[Pixels; 4]>) -> E {
    match sides {
        Some([top, right, bottom, left]) => el
            .border_t(top)
            .border_r(right)
            .border_b(bottom)
            .border_l(left),
        None => el.border(width),
    }
}

/// A look a 0.8.0 constructor builds, or `Unmapped(home)` where a length the
/// theme gives at `home` is not a finite, non-negative number: the
/// counterpart of the 0.7.2 constructor's `None`.
fn finite<T>(look: Option<T>, home: &'static str) -> Mapped<T> {
    look.ok_or(Unmapped(home))
}

/// A colour of the model, its channels rounded to eight bits
/// ([`Color::to_srgb8`](native_theme::Color::to_srgb8)).
fn rgba(c: native_theme::Color) -> Rgba {
    c.to_srgb8()
}

/// The device pixel, in logical pixels, by which a centred line's baseline
/// lies lower on the platform than gpui puts it: a line `line` high in a
/// room `room` high, its baseline `baseline` below the middle before
/// rounding. The platform rounds that place (kde-more.md K188); gpui first
/// lays the line's box on a device pixel, the upper one where the spare room
/// is odd (gpui 0.3.0 taffy.rs, `layout_bounds`), and loses the half pixel
/// with which the platform would have rounded the baseline down the page.
/// `None` where the two agree, and where the room or the line is no whole
/// number of device pixels.
fn baseline_drop(room: f32, line: f32, baseline: f32, scale: f32) -> Option<Pixels> {
    let (room, line) = (room * scale, line * scale);
    let whole = room.fract() == 0.0 && line.fract() == 0.0;
    // A whole spare room is odd where its half has a half pixel.
    let odd = room > line && ((room - line) / 2.0).fract() == 0.5;
    let place = room / 2.0 + baseline * scale;
    (whole && odd && place - place.floor() >= 0.5).then(|| px(scale.recip()))
}

/// The font a widget letters its label in: its family, size, weight and
/// style (gpui's of the same name), and the line box the model states.
#[derive(Clone, Debug, PartialEq)]
struct LabelFont {
    family: SharedString,
    size: Pixels,
    weight: FontWeight,
    style: gpui::FontStyle,
    /// The line height: the style's own in logical pixels, or a multiple of
    /// the size.
    line_height: gpui::DefiniteLength,
    /// What the style puts between two lines ([`paragraph::paragraph`]).
    line_gap: Option<Pixels>,
    /// Where the style states both its line and its baseline
    /// (`TextStyle::centre_baseline`), the two in logical pixels.
    centred: Option<(f32, f32)>,
}

impl LabelFont {
    /// `text` of a 0.8.0 theme, whose size its text scale has already scaled,
    /// one line tall: the line it states, else `line_height`
    /// (`typography.line_height_multiplier`) times its size; or
    /// `Unmapped(home)` where it leaves its family, size, weight or slant
    /// unstated.
    fn of(text: &TextStyle, line_height: f32, home: &'static str) -> Mapped<Self> {
        let font = crate::uncoloured_font(text, home)?;
        Ok(Self {
            family: crate::font_family(font.family),
            size: px(font.size),
            weight: FontWeight(f32::from(font.weight)),
            style: font.style,
            line_height: font
                .line
                .map_or_else(|| relative(line_height), |line| px(line).into()),
            line_gap: paragraph::line_gap(text),
            centred: font.line.zip(text.centre_baseline),
        })
    }

    /// [`LabelFont::text`] centred by its parent in a room at least `least`
    /// logical pixels high, and as high as the line where that is more, at
    /// the scale factor `scale`: one device pixel lower where the platform's
    /// baseline is ([`baseline_drop`]).
    fn centred_text(&self, least: f32, scale: f32) -> gpui::Div {
        let text = self.text();
        match self
            .centred
            .and_then(|(line, baseline)| baseline_drop(least.max(line), line, baseline, scale))
        {
            Some(drop) => text.relative().top(drop),
            None => text,
        }
    }

    /// The line height in logical pixels, where the style states it.
    fn line(&self) -> Option<f32> {
        match self.line_height {
            gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(line)) => {
                Some(f32::from(line))
            }
            _ => None,
        }
    }

    /// The line height in logical pixels: the style's own, or its multiple
    /// of the size as gpui lays it.
    fn line_px(&self) -> Option<f32> {
        match self.line_height {
            gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(line)) => {
                Some(f32::from(line))
            }
            gpui::DefiniteLength::Fraction(times) => Some(times * f32::from(self.size)),
            gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Rems(_)) => None,
        }
    }

    /// The text of a label in this font, one line tall.
    fn text(&self) -> gpui::Div {
        let mut text = div()
            .font_family(self.family.clone())
            .text_size(self.size)
            .font_weight(self.weight)
            .line_height(self.line_height);
        text.text_style().font_style = Some(self.style);
        text
    }

    /// How wide gpui lays `text` out in this font, unwrapped, its widest
    /// line's where it has several; an empty text, one empty line, is 0
    /// wide. `None` only where `text` yields no line, which `split` never
    /// does. Only while a frame is laid out, as a label's own layout is.
    fn width(&self, text: &str, window: &mut Window, cx: &mut App) -> Option<f32> {
        let room = gpui::Size {
            width: gpui::AvailableSpace::MaxContent,
            height: gpui::AvailableSpace::MaxContent,
        };
        text.split('\n')
            .map(|line| {
                let mut line =
                    gpui::ParentElement::child(self.text(), SharedString::from(line.to_owned()))
                        .into_any_element();
                f32::from(line.layout_as_root(room, window, cx).width)
            })
            .reduce(f32::max)
    }
}

// ---------------------------------------------------------------------------
// The installed theme
// ---------------------------------------------------------------------------

use native_theme::{
    FocusIndicator, FocusTrigger, IconStated, IconStyle, ResolvedTheme, TextStyle, WidgetState,
};

use crate::ActiveNativeTheme as _;
use crate::{Mapped, Unmapped};

/// The focus that rings gpui-component's own control, which a theme-drawn
/// control's 0.8.0 ring follows where the theme states no trigger (0.8.0 spec §2,
/// `FocusIndicator`: "toolkit default focus trigger").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnTrigger {
    /// Any focus: gpui-component's slider rings whenever focused
    /// (gpui-component 0.13.0 slider.rs:240).
    AnyFocus,
    /// A focus that followed a key press: its tab, ringed in `focus_visible`
    /// (gpui-component 0.13.0 tab/tab.rs:963), and since 0.13.0 its check box,
    /// radio and switch, which ring only while the last input was the keyboard
    /// (styled.rs:257-259, `is_focus_visible`; checkbox.rs:300, radio.rs:194,
    /// switch.rs:191).
    KeyboardOnly,
}

/// The theme a theme-drawn control takes its look from: the variant
/// [`apply`](crate::apply) installed for the current mode, read
/// through [`NativeTheme::resolved`](crate::NativeTheme::resolved).
/// Every control reads its look, its focus ring and the ground it is faded
/// over through it.
#[derive(Clone, Copy, Debug)]
enum ThemeSource<'a> {
    /// A 0.8.0 theme, whose text sizes its text scale has already scaled.
    Next(&'a native_theme::ResolvedTheme),
}

impl<'a> ThemeSource<'a> {
    /// The theme installed for the current mode, or `None` where none is.
    fn of(cx: &'a App) -> Option<Self> {
        cx.native_theme()?.resolved(cx).map(Self::Next)
    }

    /// The look `next` gives the theme: `None` where the constructor gives
    /// none, and the control is then drawn as gpui-component's own.
    fn look<T>(self, next: impl FnOnce(&native_theme::ResolvedTheme) -> Mapped<T>) -> Option<T> {
        let Self::Next(r) = self;
        next(r).ok()
    }

    /// The window's background, the ground a control is faded over where its
    /// caller gives none: `colors.window.background`; `None` where the theme
    /// states none.
    fn background(self) -> Option<Hsla> {
        let Self::Next(r) = self;
        r.colors.window.background.map(crate::hsla)
    }

    /// The ring a theme-drawn control draws round its part while it has the
    /// focus, `by_key` whether the focus followed a key press ([`focus_seen`]):
    /// the indicator [`part_focus`] picks for the part `part` gives at the
    /// focused state, `FOCUS_VISIBLE` for a focus that followed a key and
    /// `FOCUSED` for another ([`FocusRing::indicator`]), the part's own
    /// fields' homes `homes`. `None` where the theme states none the control
    /// can draw, or one shown for keyboard focus only and the focus followed
    /// no key (0.8.0 spec §2, `FocusIndicator`'s trigger contract). One whose
    /// `timeout_ms` is stated goes that long after the last key press
    /// ([`ring_stay::Stay`]). Where a ring's
    /// trigger is unstated, the toolkit's default trigger is `own`, the one
    /// gpui-component's own control rings by ([`OwnTrigger`]).
    fn ring(
        self,
        by_key: bool,
        own: OwnTrigger,
        part: impl FnOnce(&native_theme::ResolvedTheme, WidgetState) -> native_theme::PartStyle,
        homes: RingHomes,
    ) -> Option<FocusRing> {
        let Self::Next(r) = self;
        let part = part(r, focus_state(by_key));
        let (f, homes) = part_focus(r, &part, homes)?;
        let ring = FocusRing {
            stay: ring_stay::Stay::of(f, Some(by_key)),
            ..FocusRing::indicator(f, &homes).ok().flatten()?
        };
        let keyboard_only = match f.trigger {
            Some(trigger) => trigger == FocusTrigger::KeyboardOnly,
            None => own == OwnTrigger::KeyboardOnly,
        };
        (by_key || !keyboard_only).then_some(ring)
    }

    /// [`ThemeSource::ring`] of a control at `state`, whose part `part` gives
    /// at the state with the focus. One disabled while it has the focus keeps
    /// its ring until the focus moves, dimmed by `dim` as its parts are.
    fn ring_at(
        self,
        by_key: bool,
        own: OwnTrigger,
        (state, dim): (WidgetState, dim::Dim),
        part: impl Fn(&native_theme::ResolvedTheme, WidgetState) -> native_theme::PartStyle,
        homes: RingHomes,
    ) -> Option<FocusRing> {
        let at = |state| self.ring(by_key, own, |r, focus| part(r, focus | state), homes);
        let ring = at(state)?;
        let resting = || at(state.difference(WidgetState::DISABLED)) == Some(ring);
        let opacity = dim.at(state).filter(|_| resting());
        Some(FocusRing {
            color: colour_at(ring.color, opacity),
            inner: (ring.inner).map(|(colour, width)| (colour_at(colour, opacity), width)),
            ..ring
        })
    }

    /// A label's font: the text style `next` gives, at its home `home`
    /// ([`LabelFont`]).
    fn label_font(
        self,
        next: impl FnOnce(&native_theme::ResolvedTheme) -> TextStyle,
        home: &'static str,
    ) -> Option<LabelFont> {
        let Self::Next(r) = self;
        LabelFont::of(&next(r), r.typography.line_height_multiplier, home).ok()
    }
}

// A part's box, its marks and the tooltip drawn by it (0.8.3 spec, the gpui
// part, G1), declared here at the end: Widget Info's colour claims cite the
// lines above by number.
mod mark;
mod paragraph;
mod shadows;
mod tooltip;

#[doc(hidden)]
pub use frame::take_fill_paths;
pub use frame::{FrameLook, FrameParts, PartFrame, dropped_shadows, shadows_of, stroke_sides_of};
pub use mark::Mark;
pub(crate) use tooltip::Tips;
pub use tooltip::{Tooltip, hosted_tooltip};

into_element!(Mark);

// The splitter and the dock's splits (0.8.3 spec, the gpui part, G5).
mod dock;
mod splitter;

pub use dock::DockSkin;
pub use splitter::{
    HANDLE_SIZE, h_resizable, splitter_handle, splitter_reserve, splitter_unmapped, v_resizable,
};

// The scroll bar, its room and the wheel (0.8.3 spec, the gpui part, G6).
mod scroll_bar;
mod wheel;

pub use scroll_bar::{ScrollArea, ScrollBar, ScrollBars, scroll_area};
pub use wheel::WheelChain;

// The slider's tick marks (0.8.3 spec, the gpui part, G14).
pub use slider::TickSide;

// The segmented control (0.8.3 spec, the gpui part, G13).
mod segmented;

pub use segmented::{Segment, SegmentedControl};

into_element!(SegmentedControl);

// The expander (0.8.3 spec, the gpui part, G10).
mod expander;

pub use expander::{
    EXPANDER_LINE_WIDTH, EXPANDER_TITLE_SIZE, Expander, ExpanderItem, ExpanderLook,
};

into_element!(Expander);

// The link (0.8.3 spec, the gpui part, G2, 3334).
mod link;

pub use link::{LINK_UNDERLINE_THICKNESS, Link, LinkLook, LinkText};

into_element!(Link);

// The button (0.8.3 spec, the gpui part, G3).
mod button;

pub use button::{
    BUTTON_HEIGHT, BUTTON_ICON_SIZE, BUTTON_PADDING_X, Button, ButtonColors, ButtonIcon,
    ButtonLook, LOADING_OPACITY,
};

into_element!(Button);

// A tool bar's item in its row (kde-more.md K266).
mod toolbar_item;

pub use toolbar_item::ToolbarItem;

/// The focus flag a control that has the focus, `by_key` whether it
/// followed a key press ([`focus_seen`]), adds to the query of its parts: the
/// one its ring is read at ([`focus_state`]) wherever [`ThemeSource::ring`]
/// would show that ring, by the trigger of the indicator [`part_focus`]
/// picks for `part` at that state, else `own`; none where the ring is shown
/// for keyboard focus only and the focus followed no key.
fn shown_focus(
    r: &native_theme::ResolvedTheme,
    by_key: bool,
    own: OwnTrigger,
    part: impl FnOnce(&native_theme::ResolvedTheme, WidgetState) -> native_theme::PartStyle,
    homes: RingHomes,
) -> WidgetState {
    let at = focus_state(by_key);
    let part = part(r, at);
    let keyboard_only = match part_focus(r, &part, homes).and_then(|(f, _)| f.trigger) {
        Some(trigger) => trigger == FocusTrigger::KeyboardOnly,
        None => own == OwnTrigger::KeyboardOnly,
    };
    if by_key || !keyboard_only {
        at
    } else {
        WidgetState::NONE
    }
}

// The text fields (0.8.3 spec, the gpui part, G4).
mod number_field;
mod text_field;
mod text_row;

pub use number_field::{NumberFieldEvent, NumberFieldFault, NumberFieldState};
pub use text_field::{InputMenuLabels, TextField};

into_element!(TextField);

// The diff's code size (0.8.3 spec, the gpui part, L171).
mod diff;

pub use diff::diff_sized;

// List rows and tables (0.8.3 spec, the gpui part, G7).
mod current_item;
mod item_selection;
mod list_keys;
mod list_row;
mod list_select;
mod reveal_wait;
mod table;
mod table_mirror;
mod table_parts;
mod tree_place;
mod view_frame;

pub use current_item::{CurrentAct, CurrentItem, CurrentKey, CurrentView, PressSeen, ScrollSeen};
pub use item_selection::{
    HeaderSection, ItemSelection, KeyMenuPlace, SelectMove, SelectPress, SelectionMode,
    SelectionUnit,
};
use item_selection::{cell_centre, pointer_near, qt_centre, view_middle};
pub use list_row::ListRow;
#[cfg(test)]
pub(crate) use list_row::ListRowLook;
pub use list_select::{
    RowKeyAct, RowSelection, SelectRow, SelectingList, SelectingListDelegate, SelectingTree,
    TreeArrow, TreeSelection,
};
pub use table::{TableLayer, TablePlace};
pub use table_mirror::{TableCx, TableMirror, TableSource};
pub use table_parts::{HeadCell, TableCell, TableParts};
pub use tree_place::TreePlace;
pub use view_frame::ViewFrame;

into_element!(ListRow, HeadCell, TableCell, TablePlace, ViewFrame);

// Menus, the menu bar and the context menu (0.8.3 spec, the gpui part, G9).
mod menu;
// A window's mnemonics: its labelled controls' and its menu bar's.
mod mnemonic;

pub use menu::{
    ContextMenuExt, KeyMenuSlot, Menu, MenuBar, MenuBuilder, MenuEvent, MenuItem, MenuLook,
    MenuPart, MenuPartBounds, NativeContextMenu, RowIconPaint, menu_bar_title_unmapped,
};

// Drop-down lists (0.8.3 spec, the gpui part, G8).
mod drop_down;

pub use drop_down::{
    ColorChoice, ColorField, ColorFieldState, DropDown, DropDownEvent, DropDownLook, DropDownState,
    EditableDropDown, drop_down_rows_unmapped, match_highlighted,
};

// The focus underline (design run 9 ruling 5): a tab's, an expander's.
mod underline;

// The width KDE's Qt gives a text (kde-more.md K251), from the system's face.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
mod bounding;

// Dialogs, sheets and toasts (0.8.3 spec, the gpui part, G12).
mod named_icon;
mod overlay;

pub(crate) use overlay::OverlayHost;
pub use overlay::{
    Dialog, DialogButton, DialogLook, Sheet, Shown, Toast, close_dialog, close_sheet,
    has_overlay_host, open_dialog, open_sheet, show_toast,
};

// Page buttons and the date field (0.8.3 spec, the gpui part, G12, 2990).
mod date_field;
mod pagination;
mod popup;
mod unroll;

pub use date_field::{DateField, DateFieldEvent, DateFieldState, DateLocale, DateWords};
pub use pagination::Pagination;

into_element!(Pagination);

// The editor's search panel (0.8.3 spec, the gpui part, G12, Open 5).
mod code_editor;

pub use code_editor::{CodeEditor, SearchWords};

into_element!(CodeEditor);

// The group box whose title is read with mnemonics.
mod group_box;

pub use group_box::group_box_mnemonic;

into_element!(group_box::Titled);

// The keys of the controls above, kept from what lies round them.
mod keys;
// Whose widget each control answers as.
mod interaction;

// The parts of a page that tell or sort (G17).
mod badge;
mod breadcrumb;
mod message;
mod sidebar;
mod tag;

pub use badge::Badge;
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use message::Message;
pub use sidebar::{SIDEBAR_WIDTH, Sidebar, SidebarItem};
pub use tag::Tag;

into_element!(Badge, Breadcrumb, Message, Sidebar, Tag);

// The popover with its arrow (0.8.4 spec, K2).
mod popover;

pub use popover::Popover;

into_element!(Popover);

/// Every variant a button is drawn in.
const BUTTON_VARIANTS: [native_theme::ButtonVariant; 8] = {
    use native_theme::ButtonVariant;
    [
        ButtonVariant::Standard,
        ButtonVariant::Primary,
        ButtonVariant::Secondary,
        ButtonVariant::Destructive,
        ButtonVariant::Outlined,
        ButtonVariant::Flat,
        ButtonVariant::Glass,
        ButtonVariant::Link,
    ]
};

/// The transitions of `r` whose parameters draw no curve (a Bézier that is
/// no function of time, a spring without a stiffness, no steps), by their
/// homes, of those the widgets play themselves: how a menu, a drop-down's
/// list, a date field's calendar, a popover, a tooltip, a dialog and the
/// theme's focus ring come and go, and the fade of every part a widget draws
/// between its looks, asked at rest, focused, selected, checked, partly
/// checked, open and disabled, each alone, under the pointer and pressed (a
/// button in every variant, the rest in their standard one). Such a part keeps
/// its look and changes at once; empty where every one is played.
#[must_use]
pub fn transitions_unmapped(r: &native_theme::ResolvedTheme) -> Vec<Unmapped> {
    use native_theme::{ButtonQuery, PartStyle, ResolvedTheme, Transition};
    type Part = fn(&ResolvedTheme, WidgetState) -> PartStyle;
    const STATES: [WidgetState; 7] = [
        WidgetState::NONE,
        WidgetState::FOCUSED,
        WidgetState::SELECTED,
        WidgetState::CHECKED,
        WidgetState::INDETERMINATE,
        WidgetState::OPEN,
        WidgetState::DISABLED,
    ];
    const PARTS: [(&str, Part); 20] = [
        ("toolbar.button.transition", |r, s| r.toolbar.button(s)),
        ("input.field.transition", |r, s| r.input.field(s)),
        ("text_area.field.transition", |r, s| r.text_area.field(s)),
        ("combo_box.field.transition", |r, s| r.combo_box.field(s)),
        ("combo_box.list.transition", |r, s| r.combo_box.list(s)),
        ("menu.panel.transition", |r, s| r.menu.panel(s)),
        ("menu_bar.item.transition", |r, s| r.menu_bar.item(s)),
        ("checkbox.indicator.transition", |r, s| {
            r.checkbox.indicator(s)
        }),
        ("radio.indicator.transition", |r, s| r.radio.indicator(s)),
        ("radio.dot.transition", |r, s| r.radio.dot(s)),
        ("switch.track.transition", |r, s| r.switch.track(s)),
        ("switch.thumb.transition", |r, s| r.switch.thumb(s)),
        ("segmented_control.segment.transition", |r, s| {
            r.segmented_control.segment(s)
        }),
        ("tab.tab.transition", |r, s| r.tab.tab(s)),
        ("expander.header.transition", |r, s| r.expander.header(s)),
        ("list.highlight.transition", |r, s| r.list.highlight(s)),
        ("list.header.transition", |r, s| r.list.header(s)),
        ("splitter.handle.transition", |r, s| r.splitter.handle(s)),
        ("scrollbar.thumb.transition", |r, s| r.scrollbar.thumb(s)),
        ("progress_bar.fill.transition", |r, s| {
            r.progress_bar.fill(s)
        }),
    ];
    let undrawn = |transition: Option<Transition>| frame::Motion::of(transition).is_none();
    let looks = |part: &dyn Fn(WidgetState) -> PartStyle| {
        STATES.into_iter().any(|state| {
            [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
                .into_iter()
                .any(|pointer| undrawn(part(state | pointer).transition))
        })
    };
    let unrolls =
        |unroll: &Option<native_theme::PanelUnroll>| unroll.as_ref().map(|u| u.transition);
    let own = [
        ("menu.exit_transition", r.menu.exit_transition),
        (
            "combo_box.list_exit_transition",
            r.combo_box.list_exit_transition,
        ),
        ("menu.unroll.transition", unrolls(&r.menu.unroll)),
        (
            "menu.submenu_unroll.transition",
            unrolls(&r.menu.submenu_unroll),
        ),
        (
            "combo_box.list_unroll.transition",
            unrolls(&r.combo_box.list_unroll),
        ),
        (
            "combo_box.list_exit_unroll.transition",
            unrolls(&r.combo_box.list_exit_unroll),
        ),
        (
            "checkbox.check_reveal_transition",
            r.checkbox.check_reveal_transition,
        ),
        ("scrollbar.reveal_transition", r.scrollbar.reveal_transition),
        ("scrollbar.hide_transition", r.scrollbar.hide_transition),
        ("popover.panel.transition", r.popover.panel.transition),
        ("popover.exit_transition", r.popover.exit_transition),
        ("calendar.popup.transition", r.calendar.popup.transition),
        ("tooltip.panel.transition", r.tooltip.panel.transition),
        ("tooltip.exit_transition", r.tooltip.exit_transition),
        ("dialog.entrance_transition", r.dialog.entrance_transition),
        (
            "dialog.entrance_fade_transition",
            r.dialog.entrance_fade_transition,
        ),
        ("dialog.scrim_transition", r.dialog.scrim_transition),
        ("dialog.exit_transition", r.dialog.exit_transition),
        ("focus_ring.transition", r.focus_ring.transition),
        ("focus_ring.exit_transition", r.focus_ring.exit_transition),
    ];
    let button = BUTTON_VARIANTS
        .into_iter()
        .any(|variant| looks(&|state| r.button.body(ButtonQuery::from(variant).state(state))));
    own.into_iter()
        .filter(|(_, transition)| undrawn(*transition))
        .map(|(home, _)| home)
        .chain(button.then_some("button.body.transition"))
        .chain(
            PARTS
                .into_iter()
                .filter(|(_, part)| looks(&|state| part(r, state)))
                .map(|(home, _)| home),
        )
        .map(Unmapped)
        .collect()
}

/// The sizes `r` states an overlay grows from as it opens, and shrinks to as
/// it closes, which gpui cannot draw as stated, by their homes: a popover's
/// (`popover.entrance_scale`) and, where its entrance is a `ScaleFade`, a
/// dialog's (`dialog.entrance_scale`), other than its full one. gpui scales
/// no element: `Window::paint_glyph` paints every glyph at its own size. So
/// the popover keeps its size and fades over the transition the growth has,
/// and the dialog's box alone grows, its content at its full size and cut off
/// at the box; empty where the theme states none.
#[must_use]
pub fn entrance_scales_unmapped(r: &native_theme::ResolvedTheme) -> Vec<Unmapped> {
    let grows = r.dialog.entrance == Some(native_theme::DialogEntranceStyle::ScaleFade);
    [
        ("popover.entrance_scale", r.popover.entrance_scale),
        (
            "dialog.entrance_scale",
            r.dialog.entrance_scale.filter(|_| grows),
        ),
    ]
    .into_iter()
    .filter(|(_, scale)| scale.is_some_and(|scale| scale != 1.0))
    .map(|(home, _)| Unmapped(home))
    .collect()
}

/// The fades of `r` a widget does not draw as stated (`PartStyle::fades`,
/// `IconStyle::fades`; native-theme's shared specification §2.5, R13), by
/// their homes, of the parts the widgets draw (a button in every variant):
/// one whose transition's parameters draw no curve, and one that names a
/// property its part does not mix, such as its corners, or any property of a
/// part drawn by its `transition` alone, such as a menu title. Where a theme
/// states fades for a part its `transition` is not read, so what is named
/// changes at once, and so does all of a part that states an empty list,
/// which is drawn as stated and not named. Of the presets `kde-breeze` and
/// `windows-11` state fades, and every one is drawn: empty under each of them.
#[must_use]
pub fn fades_unmapped(r: &native_theme::ResolvedTheme) -> Vec<Unmapped> {
    use native_theme::{ButtonQuery, FlagFade, IconStated, PartStated};
    const REST: WidgetState = WidgetState::NONE;
    fn undrawn<P: Copy + Into<u32>>(fades: Option<&[FlagFade<P>]>, drawn: P) -> bool {
        fades.unwrap_or_default().iter().any(|fade| {
            let named: u32 = fade.properties.into();
            named & !drawn.into() != 0 || frame::Motion::of(Some(fade.transition)).is_none()
        })
    }
    let (none, focus) = (PartStated::default(), PartStated::FOCUS);
    let look = frame::MIXED
        .into_iter()
        .fold(none, |all, property| all | property);
    let box_look = PartStated::FILL | PartStated::STROKE;
    let button = BUTTON_VARIANTS.into_iter().any(|variant| {
        let body = r.button.body(ButtonQuery::from(variant));
        undrawn(body.stated_fades(), look)
    });
    let parts = [
        ("toolbar.button.fades", r.toolbar.button(REST), look),
        ("input.field.fades", r.input.field(REST), look),
        ("text_area.field.fades", r.text_area.field(REST), look),
        ("combo_box.field.fades", r.combo_box.field(REST), none),
        ("combo_box.list.fades", r.combo_box.list(REST), none),
        ("menu.panel.fades", r.menu.panel(REST), none),
        ("menu_bar.item.fades", r.menu_bar.item(REST), none),
        (
            "breadcrumb.container.fades",
            r.breadcrumb.container(REST),
            none,
        ),
        ("breadcrumb.item.fades", r.breadcrumb.item(REST), none),
        ("sidebar.item.fades", r.sidebar.item(REST), none),
        ("tag.container.fades", r.tag.container(REST), none),
        (
            "checkbox.indicator.fades",
            r.checkbox.indicator(REST),
            box_look,
        ),
        ("radio.indicator.fades", r.radio.indicator(REST), box_look),
        (
            "checkbox.container.fades",
            r.checkbox.container(REST),
            focus,
        ),
        ("radio.container.fades", r.radio.container(REST), focus),
        ("radio.dot.fades", r.radio.dot(REST), none),
        ("slider.thumb.fades", r.slider.thumb(REST), look),
        ("switch.track.fades", r.switch.track(REST), none),
        ("switch.thumb.fades", r.switch.thumb(REST), none),
        (
            "segmented_control.segment.fades",
            r.segmented_control.segment(REST),
            look,
        ),
        (
            "tab.tab.fades",
            r.tab.tab(REST),
            PartStated::FILL | PartStated::FOCUS,
        ),
        ("expander.header.fades", r.expander.header(REST), none),
        ("list.container.fades", r.list.container(REST), look),
        ("list.header.fades", r.list.header(REST), look),
        ("list.highlight.fades", r.list.highlight(REST), none),
        ("splitter.handle.fades", r.splitter.handle(REST), none),
        ("scrollbar.thumb.fades", r.scrollbar.thumb(REST), look),
        ("progress_bar.fill.fades", r.progress_bar.fill(REST), none),
    ];
    let icons = [
        (
            "input.step_arrow.fades",
            r.input.step_arrow(REST),
            IconStated::COLOR,
        ),
        (
            "combo_box.edit_chevron.fades",
            r.combo_box.edit_chevron(REST),
            IconStated::COLOR,
        ),
        (
            "combo_box.chevron.fades",
            r.combo_box.chevron(REST),
            IconStated::default(),
        ),
    ];
    let parts = parts
        .into_iter()
        .filter(|(_, part, drawn)| undrawn(part.stated_fades(), *drawn))
        .map(|(home, ..)| home);
    let icons = icons
        .into_iter()
        .filter(|(_, icon, drawn)| undrawn(icon.stated_fades(), *drawn))
        .map(|(home, ..)| home);
    button
        .then_some("button.body.fades")
        .into_iter()
        .chain(parts)
        .chain(icons)
        .map(Unmapped)
        .collect()
}

impl LabelFont {
    /// The room the widest of `texts` takes at `weight`: an element that
    /// wide, with no height, that shows nothing.
    fn room_for(
        &self,
        weight: FontWeight,
        texts: impl IntoIterator<Item = SharedString>,
    ) -> gpui::Div {
        use gpui::ParentElement as _;
        self.text()
            .font_weight(weight)
            .invisible()
            .h(px(0.0))
            .flex()
            .flex_col()
            .whitespace_nowrap()
            .children(
                texts
                    .into_iter()
                    .map(|text| div().h(px(0.0)).flex_none().child(text)),
            )
    }
}

// The title bar's caption buttons in the theme's layout (kde-more.md K972),
// declared at the end: Widget Info's claims cite the lines above by number.
mod caption_bar;

pub use caption_bar::{CaptionLabels, TitleBar, caption_unmapped, tiled_line_unmapped};

into_element!(TitleBar);

// How long a focus ring or line stays after a key press (`FocusIndicator::timeout_ms`).
mod ring_stay;

// How a focus ring comes and goes (`FocusIndicator::transition` and `exit_transition`).
mod ring_fade;

// A focus ring round a part of its control (`combo_box.edit_arrow_focus`).
mod ring_part;

pub(crate) use ring_stay::hear_presses;

// The caret a text field draws where gpui-base's cannot be the theme's.
mod caret;

// A part's style over another's (`dialog.button`, `calendar.day`, a row's mark).
mod laid_over;

// Lengths added and taken from each other.
mod lengths;

pub use mnemonic::mnemonic_line_unmapped;

// When the line under a label's mark shows, and the line gpui itself draws.
mod mnemonic_line;

pub use mnemonic_line::mnemonic_line_root;

// The focus rings round a whole slider, a view's row and a side bar's item.
mod part_rings;

pub use part_rings::part_rings_unmapped;
