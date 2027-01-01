//! [`Slider`] and [`RangeSlider`]: horizontal or vertical sliders whose knobs are not their
//! rail, with the theme's tick marks where an application asks for them ([`TickSide`]).

use std::ops::RangeInclusive;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui::emath::Numeric as _;
use native_theme_egui::egui::{self, accesskit};
use native_theme_egui::native_theme::{
    Direction, Orientation, PartStated, PartStyle, RasterRule, ResolvedTheme as NtResolvedTheme,
    SliderInteraction, StyleQuery, WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Role, RoleVariant, ThemeAtlas, disabled_text_color,
    register_focus_container, register_focus_shape, stroke_width_of,
};

use crate::fade::OwnParts;
use crate::indicator::{Outline, line_inset, under_line};
use crate::parts::Parts;
use crate::{keys, layers, motion, part_rings, reads, scope, small_parts, text};

mod gtk;

/// How far, in points, one arrow-key press or AccessKit increment moves the knob: egui's own
/// slider step (`ui_point_per_step`, `egui/src/widgets/slider.rs:722`).
const KEY_STEP: f32 = 1.0;

/// A `QSlider`'s single step where the application sets none ([`Slider::single_step`]): Qt's
/// documented default of `QAbstractSlider::singleStep`, 1 (Qt 6 documentation, `QAbstractSlider`
/// class, the `singleStep` property), the step K918 measured the keys in.
pub const QT_SINGLE_STEP: f64 = 1.0;

/// A `QSlider`'s page step where the application sets none ([`Slider::page_step`]): Qt's
/// documented default of `QAbstractSlider::pageStep`, 10 (Qt 6 documentation, `QAbstractSlider`
/// class, the `pageStep` property), the step K918 and K920 measured in.
pub const QT_PAGE_STEP: f64 = 10.0;

/// The seconds from a held press on a `QSlider`'s rail to its first repeat: Qt's documented
/// `QAbstractSlider::setRepeatAction(action, thresholdTime = 500, repeatTime = 50)` (Qt 6
/// documentation, `QAbstractSlider` class), the times `SliderInteraction::QSlider` states and
/// K977, K1014 and K1033 read (kde-more.md).
const QT_RAIL_REPEAT_DELAY: f64 = 0.5;

/// The seconds from one repeat of a held `QSlider` rail to the next: `repeatTime = 50`, as
/// [`QT_RAIL_REPEAT_DELAY`].
const QT_RAIL_REPEAT_INTERVAL: f64 = 0.05;

/// The single steps one wheel notch moves a `QSlider` by: the system's wheel lines, read as Qt's
/// documented default of `QApplication::wheelScrollLines`, 3 (Qt 6 documentation,
/// `QApplication` class), the only setting K919 measured (one notch, three single steps); egui
/// reads no such setting.
const WHEEL_SINGLE_STEPS: f64 = 3.0;

/// The step of a WinUI `Slider` where the application sets none ([`Slider::single_step`]): its
/// `SmallChange`, 1 (windows.md E145).
pub const WIN_UI_SMALL_CHANGE: f64 = 1.0;

/// The step of a `GtkScale` where the application sets none ([`Slider::single_step`]), 1, as GTK
/// makes one of 0 to 100 by 1 (gnome-rows.md GN-93.1).
pub const GTK_STEP: f64 = 1.0;

/// The page of a `GtkScale` where the application sets none ([`Slider::page_step`]), 10, as GTK
/// makes one of 0 to 100 by 1 (gnome-rows.md GN-93.1).
pub const GTK_PAGE: f64 = 10.0;

/// The share of its range one Right moves an `NSSlider` by (macos-rows.md F2I-9.1).
const APP_KIT_KEY_SHARE: f64 = 0.05;

/// egui's knob radius is the slider's height over this (`SliderGeometry::handle_radius`,
/// `egui-0.37.0/src/widgets/slider_core.rs`).
const EGUI_HANDLE_DIVISOR: f32 = 2.5;

/// The side of the rail a slider's tick marks stand on: above it, below it, or both; on a
/// vertical slider ([`Slider::vertical`]) left of it, right of it, or both, as Qt's
/// `QSlider::TicksAbove` is its `TicksLeft`. Which side is the application's choice, as in Qt
/// (`QSlider::setTickPosition`); the theme states how a mark looks, not where it stands.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSide {
    /// Above the rail.
    Above,
    /// Below the rail.
    Below,
    /// Above and below the rail.
    Both,
}

impl TickSide {
    fn above(self) -> bool {
        matches!(self, Self::Above | Self::Both)
    }

    fn below(self) -> bool {
        matches!(self, Self::Below | Self::Both)
    }
}

/// The way a slider's rail runs: across, its lowest value at the left or, from right to left, at
/// the right, or upright, its lowest value at the bottom (as Qt's and egui's vertical sliders).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Axis {
    #[default]
    Horizontal,
    Vertical,
}

impl Axis {
    /// The point `along` the rail and `across` it.
    fn pos(self, along: f32, across: f32) -> egui::Pos2 {
        match self {
            Self::Horizontal => egui::pos2(along, across),
            Self::Vertical => egui::pos2(across, along),
        }
    }

    /// The rectangle over `along` and `across`.
    fn rect(self, along: egui::Rangef, across: egui::Rangef) -> egui::Rect {
        match self {
            Self::Horizontal => egui::Rect::from_x_y_ranges(along, across),
            Self::Vertical => egui::Rect::from_x_y_ranges(across, along),
        }
    }

    /// `rect`'s extent along the rail.
    fn along(self, rect: egui::Rect) -> egui::Rangef {
        match self {
            Self::Horizontal => rect.x_range(),
            Self::Vertical => rect.y_range(),
        }
    }

    /// `rect`'s extent across the rail.
    fn across(self, rect: egui::Rect) -> egui::Rangef {
        match self {
            Self::Horizontal => rect.y_range(),
            Self::Vertical => rect.x_range(),
        }
    }

    /// `pos`'s coordinate along the rail.
    fn along_of(self, pos: egui::Pos2) -> f32 {
        match self {
            Self::Horizontal => pos.x,
            Self::Vertical => pos.y,
        }
    }

    /// The size `along` the rail by `across` it.
    fn size(self, along: f32, across: f32) -> egui::Vec2 {
        match self {
            Self::Horizontal => egui::vec2(along, across),
            Self::Vertical => egui::vec2(across, along),
        }
    }

    /// The orientation the theme's rules are asked for.
    fn orientation(self) -> Orientation {
        match self {
            Self::Horizontal => Orientation::Horizontal,
            Self::Vertical => Orientation::Vertical,
        }
    }
}

/// The tick marks an application asked for: the values and the side; none without the call.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ticks {
    values: Vec<f64>,
    side: Option<TickSide>,
}

impl Ticks {
    pub(crate) fn new(values: impl IntoIterator<Item = f64>, side: TickSide) -> Self {
        Self {
            values: values.into_iter().collect(),
            side: Some(side),
        }
    }

    /// The values that have a place on the rail of `range`: finite and inside it, whichever
    /// way round it is.
    fn inside<'t>(&'t self, range: &RangeInclusive<f64>) -> impl Iterator<Item = f64> + 't {
        let (lo, hi) = sorted(range);
        self.values
            .iter()
            .copied()
            .filter(move |v| v.is_finite() && lo <= *v && *v <= hi)
    }

    /// The side and the geometry of the marks drawn on a slider of `range` in the look `sl`,
    /// enabled or not: `None` where no mark is drawn, as without the call, where the theme's
    /// mark is not finite in size or states no width ([`TickGeometry::of`]), where no value has
    /// a place on the rail, or where the theme states no fill for a mark at the state (passed or
    /// not).
    pub(crate) fn drawn(
        &self,
        range: &RangeInclusive<f64>,
        geometry: Option<TickGeometry>,
        sl: &Look,
        enabled: bool,
    ) -> Option<(TickSide, TickGeometry)> {
        let side = self.side?;
        let geometry = geometry?;
        let filled = if enabled {
            sl.tick_color.or(sl.tick_passed_color)
        } else {
            sl.disabled_tick_color.or(sl.disabled_tick_passed_color)
        };
        (filled.is_some() && self.inside(range).next().is_some()).then_some((side, geometry))
    }
}

/// A slider over a linear range, horizontal or ([`Self::vertical`]) upright: `slider`'s rail,
/// trailing fill and knob. Below, "width" is the length along the rail and "height" across it.
///
/// **Tier P.** egui paints the rail in `widgets.inactive.bg_fill`
/// (`egui/src/widgets/slider.rs:774-775`) and the resting knob in the fill of the widget's
/// interaction state (`:766`, `:813-818`), which at rest is that same `inactive.bg_fill`, so
/// in any `Style` knob and rail are one colour at rest, while the platform presets state a
/// knob fill distinct from the rail's.
///
/// * The rail is `slider.track(NONE)`'s minimum height tall across the widget, in its fill, at
///   the slider scope's `widgets.inactive.corner_radius` (egui's own rail radius); the
///   trailing fill runs from its start to the knob's centre in `slider.active_track(NONE)`'s
///   fill. With the pointer on the slider each is in its fill at `HOVER`, and while it is
///   dragged in its fill at `PRESSED`, where a rule for the state states one.
/// * The knob is a circle `slider.thumb(NONE)`'s minimum width across, its outline included,
///   in its fill; while hovered in `slider.thumb(HOVER)`'s fill where a rule for `HOVER`
///   states it, taken as it is. Where the theme states the thumb's stroke width, the outline
///   is that wide inside the knob: at rest in `slider.thumb(NONE)`'s stroke colour, with the
///   pointer on the knob (under `slider.interaction` `QSlider` anywhere in its square box,
///   corners included, K1113 to K1116) in `slider.thumb(HOVER)`'s, while it is dragged in
///   `slider.thumb(PRESSED)`'s, else the hovered one, while the slider has the focus in
///   `slider.thumb(FOCUSED)`'s, each colour and width where a rule states it, else the rest
///   ones (the press wins over the hover, that over the focus), a disabled knob in the rest
///   colour, or its own, at the width a rule states for `DISABLED`; a width of 0, or no
///   colour for the state, draws no line. egui gives a slider the focus by keyboard only, so
///   the focus colour shows after Tab, not after a click. Where the width is unstated the
///   outline is egui's, the interaction state's `fg_stroke` colour at the width of
///   `widgets.inactive.fg_stroke` in every state. The outline and the fill change by
///   the fades `slider.thumb` states, else over its `transition`. The knob's centre travels the
///   width less one knob radius and `slider.thumb(NONE)`'s margin at each end (the handle's
///   space, Breeze's 20 for an 18 px handle: its end marks 10 in, kde-more.md K130).
/// * The width is egui's `Spacing::slider_width` of the `Ui` it is added to, read before the
///   slider scope opens, so an application sizes it as it sizes egui's own; the height is the
///   largest of the knob's with its margin across, the rail's and `slider.container`'s least one
///   (Windows' 32 for a 22 px handle), rail and knob in its middle, and the room its tick marks
///   take ([`Self::ticks`]). No value field is drawn.
/// * `.enabled(false)` paints `slider.track`, `slider.active_track` and `slider.thumb`'s fills
///   at `DISABLED` where a rule states them (else the enabled ones), faded as one widget over
///   its backdrop ([`Self::backdrop`]) by `slider.disabled_opacity`, or under
///   `ui.add_enabled(false, ..)` by the calling `Ui`'s `disabled_alpha` (the crate's
///   *Disabled*): the rail over the backdrop, the trailing fill over the rail, the knob and
///   its outline over the backdrop, where a knob taller than the rail mostly lies. A
///   translucent knob therefore shows the backdrop's composite where it overlaps the rail,
///   not the rail's; an opaque knob is exact everywhere.
///
/// Where the theme states `slider.interaction` `QSlider` (kde-breeze), it runs as Qt's
/// `QSlider` (kde-more.md K918 to K921), in the application's single and page steps
/// ([`Self::single_step`], [`Self::page_step`]): with the focus, Right and Up one single step up,
/// Left and Down one down (from right to left Left up and Right down, on a vertical slider too),
/// Page Up and Page Down one page step, Home the least value and End the greatest, each at its
/// press, whatever modifier is held; the wheel over the slider, focused or not, three single
/// steps a notch (Ctrl or Shift: one page step), the parts of a notch adding up, giving no
/// focus; a press of any button gives the focus; a left press on the knob drags it from where
/// it was taken, one on the rail moves one page step towards the pointer and, held, another
/// 500 ms later and then one every 50 ms, up to the end of the range, not stopping at the
/// pointer (K920, K1014, K1033), a middle press puts the knob under the pointer and drags it, a
/// right press changes nothing. Not drawn: a wheel's points or pages (a touchpad's), which K919
/// did not measure.
/// A range given high to low (`100.0..=0.0`) is laid from its start, as egui lays it, while the
/// keys and the wheel raise and lower the number itself: Right raises it and so moves such a
/// slider's knob back towards the range's start; a press on the rail still steps towards the
/// pointer. Qt has no such range (a
/// `QSlider`'s minimum lies below its maximum), so no measurement reaches it.
///
/// Where it states `WinUiSlider` (windows-11, windows.md E145), Right and Up move the focused
/// slider one single step up and Left and Down one down (from right to left Left up and Right
/// down), Home goes to the least value and End to the greatest; a left press gives the focus, moves
/// the knob to the pointer and drags it on, its ring shown from the next key that moves it; no
/// other button does anything. Where it states `NsSlider` (macOS, macos-rows.md F2I-9.1, MAC-48.2),
/// Right moves it up by 5 % of its range, with Option too, Page Up goes to the greatest value and
/// Page Down to the least, all from left to right; the other keys, Left among them, the other
/// modifiers and every key from right to left were not measured and are egui's.
///
/// Where it states `GtkScale` (adwaita, gnome-rows.md GN-93.1 to GN-93.3), in the application's
/// steps: with the focus, Right, Up and `+` one single step up, Left, Down and `-` one down, with
/// Ctrl one page step, from right to left Left up and Right down; Page Up and Page Down one page
/// step, with Ctrl towards the left and the right; Home the least value and End the greatest, with
/// Ctrl neither; with Shift `+` alone. The wheel over the slider moves it one page step a notch,
/// focused or not, giving no focus, and scrolls no view round it. A press of any button gives the
/// focus, its ring shown where a key was the last thing pressed before. A left press beside the
/// knob puts the knob under the pointer and drags it on, one on the knob drags it from where it was
/// taken; with Shift, and a middle press, one page step towards the pointer, with Shift held
/// another 750 ms later and then one every 250 ms; a right press lets the value creep towards the
/// pointer while it is held. An upright slider's keys and wheel move the knob the way they move
/// GTK's, whose least value is at the top. Not drawn: the slower drag of a knob held still for over
/// a second, of which GN-93.3 measured no rule, and a touchpad's scrolling, which it did not.
///
/// Elsewhere, and in what those leave unsaid, interaction is egui's on a linear range: a drag sets
/// the value from the pointer, giving no focus; while focused, the arrow keys along the rail move
/// the knob one point per press and do not move focus. AccessKit's `Increment` and `Decrement` act
/// as in egui (under `QSlider`, `WinUiSlider` and `GtkScale` one single step each), `SetValue` as
/// in egui. The value is kept inside the
/// range. Where the theme states `button.takes_tab` `false` Tab goes past the slider.
///
/// Where the theme's `context.direction` is `Rtl` a horizontal slider is mirrored: the lowest
/// value and the trailing fill begin at the right, the label is at the left, and the left arrow
/// raises the value.
///
/// With no atlas installed, or a slider size that is not finite, it adds `egui::Slider`
/// without its value field and without tick marks. Each fill and size the theme leaves
/// unstated, or states in a form egui cannot paint as one colour, is egui's own
/// (`egui-0.37.0/src/widgets/slider_core.rs`): the rail `Spacing::slider_rail_height` tall in
/// `inactive.bg_fill`, the trailing fill in `selection.bg_fill` where `slider_trailing_fill`
/// is on, else none, and the knob in its interaction state's fill, its radius the slider's
/// height over 2.5, that height the body text's row, at least `interact_size.y`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Slider<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    label: Option<egui::WidgetText>,
    enabled: bool,
    backdrop: Option<egui::Color32>,
    ticks: Ticks,
    axis: Axis,
    single_step: Option<f64>,
    page_step: Option<f64>,
}

impl<'a> Slider<'a> {
    /// A slider showing, and setting, `value` within `range`.
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            value,
            range,
            label: None,
            enabled: true,
            backdrop: None,
            ticks: Ticks::default(),
            axis: Axis::Horizontal,
            single_step: None,
            page_step: None,
        }
    }

    /// The value one arrow key moves by, and a third of one wheel notch, where the theme runs
    /// the slider as Qt's `QSlider`, as `QAbstractSlider::singleStep`; without the call, or with
    /// a step that is not finite and above 0, Qt's documented default, [`QT_SINGLE_STEP`]; and the
    /// value one arrow key moves by where it runs it as WinUI's `Slider`, as its `SmallChange`,
    /// [`WIN_UI_SMALL_CHANGE`] without the call, or as GTK's `GtkScale`, [`GTK_STEP`]. Under no such rule egui's own steps stand.
    pub fn single_step(mut self, step: f64) -> Self {
        self.single_step = Some(step);
        self
    }

    /// The value Page Up and Page Down, a press on the rail and a notch with Ctrl or Shift move
    /// by, where the theme runs the slider as Qt's `QSlider`, as `QAbstractSlider::pageStep`;
    /// without the call, or with a step that is not finite and above 0, Qt's documented
    /// default, [`QT_PAGE_STEP`]; and the value the page keys, the other keys with Ctrl, a notch of
    /// the wheel and a press with Shift move by where it runs it as GTK's `GtkScale`, [`GTK_PAGE`]
    /// without the call. Under no such rule egui's own steps stand.
    pub fn page_step(mut self, step: f64) -> Self {
        self.page_step = Some(step);
        self
    }

    /// An upright slider: its lowest value at the bottom, as Qt's and egui's vertical sliders,
    /// `Spacing::slider_width` tall; the up and down arrows move its knob, and its tick marks
    /// stand left of the rail for [`TickSide::Above`], right of it for [`TickSide::Below`], their
    /// sizes `slider.tick`'s for `orientation=Vertical` ([`Self::ticks`]).
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// The text after the rail, which also names the slider for assistive technology.
    pub fn label(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// `false` shows the platform's disabled slider, its disabled colours faded by its
    /// `disabled_opacity` as one widget over its backdrop ([`Self::backdrop`]), and takes no
    /// input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour under the slider, which a disabled one is faded over as one widget; defaults
    /// to `colors.window.background` when omitted.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// A tick mark at each of `values` on `side` of the rail; without the call there is none.
    ///
    /// A mark is `slider.tick_length` long, as wide as `slider.tick(NONE)`'s least width (no
    /// mark where the theme states none: egui draws none), at the knob's centre for its value,
    /// `slider.tick(NONE)`'s `margin.top` from the rail and `margin.bottom` of room beyond it
    /// (written for marks below the rail and mirrored above it; unstated, 0: at the rail's edge); on a vertical slider the margins of
    /// `slider.tick(NONE; orientation=Vertical)`, `margin.left` from the rail and
    /// `margin.right` beyond (written for marks right of it, mirrored left). Marks above (left
    /// of) the rail alone are `slider.tick_length_above_only` long where stated, the slider as
    /// large as with the same marks below (right of) it, the room left over on that side, as
    /// Breeze lays it (kde-more.md K130). A mark up to and with the value
    /// takes `slider.tick(CHECKED)`'s fill, the others `slider.tick(NONE)`'s, at `DISABLED`
    /// while disabled, faded over the backdrop as the slider is. Where the theme states no
    /// fill for a mark there is no mark: egui draws none. A value outside the range, or not
    /// finite, has no place on the rail and is left out, never moved to an end. Each side that
    /// has marks makes the slider taller by what they reach beyond the knob's row. Where the
    /// tick's length, width or margin is not finite no mark is drawn.
    pub fn ticks(mut self, values: impl IntoIterator<Item = f64>, side: TickSide) -> Self {
        self.ticks = Ticks::new(values, side);
        self
    }
}

/// How a disabled slider is faded as one widget: over `ground`, by the scope's
/// `disabled_alpha` once faded, below 1, its knob's outline the `Disabled` cell's before the
/// fade, the stroke of a disabled response's `inactive` state (egui hovers no disabled widget,
/// `egui/src/context.rs:1496-1500`; `egui/src/style.rs:1273-1283`).
#[derive(Clone, Copy)]
struct Fade {
    ground: egui::Color32,
    alpha: f32,
    /// The scope's `inactive` visuals before the fade: egui's knob outline, and egui's rail and
    /// knob fill where the theme states none.
    before: egui::style::WidgetVisuals,
    /// The colours that take no fade.
    own: OwnDisabled,
}

impl Fade {
    /// The fade of the faded slider scope `ui` over `ground`, its `inactive` visuals read
    /// before the fade; `None` where `disabled_alpha` is 1, a platform that dims by colour
    /// alone, whose colours are painted as stated.
    fn of(
        ui: &egui::Ui,
        ground: egui::Color32,
        before: egui::style::WidgetVisuals,
    ) -> Option<Self> {
        let alpha = ui.visuals().disabled_alpha();
        (alpha < 1.0).then_some(Self {
            ground,
            alpha,
            before,
            own: OwnDisabled::default(),
        })
    }

    /// `colour` over `under`, faded over the ground: exact for an opaque `colour`, and for a
    /// translucent one where `under` is what lies beneath it. One of [`Self::own`] is not faded.
    fn over(&self, under: egui::Color32, colour: egui::Color32) -> egui::Color32 {
        if self.own.holds(colour) {
            return under.blend(colour);
        }
        crate::fade::faded(self.ground, under.blend(colour), self.alpha)
    }
}

/// The colours a slider reads of a theme, every colour read in one place, so the crate's
/// colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// The rail; `None`, egui's own, the scope's `inactive.bg_fill`.
    pub(crate) track_color: Option<egui::Color32>,
    /// The trailing fill; `None`, egui's own, `selection.bg_fill` where the scope's
    /// `slider_trailing_fill` is on, else none.
    pub(crate) fill_color: Option<egui::Color32>,
    /// The two under the pointer.
    pub(crate) hover: GrooveFills,
    /// The two while the slider is dragged.
    pub(crate) pressed: GrooveFills,
    /// The knob; `None`, egui's own, the fill of the interaction state's visuals.
    pub(crate) thumb_color: Option<egui::Color32>,
    /// The hovered knob's whole fill: the theme's stated fill as it is; `None`, the rest fill.
    pub(crate) thumb_hover_color: Option<egui::Color32>,
    pub(crate) disabled_track_color: Option<egui::Color32>,
    pub(crate) disabled_fill_color: Option<egui::Color32>,
    pub(crate) disabled_thumb_color: Option<egui::Color32>,
    pub(crate) thumb_border_color: Option<egui::Color32>,
    pub(crate) thumb_pressed_border_color: Option<egui::Color32>,
    pub(crate) thumb_hover_border_color: Option<egui::Color32>,
    pub(crate) thumb_focus_border_color: Option<egui::Color32>,
    /// The rail's line (`slider.track(NONE)`'s stroke); `None`, none: egui draws none.
    pub(crate) track_line: Option<GrooveLine>,
    /// The trailing fill's line (`slider.active_track(NONE)`'s stroke); `None`, none.
    pub(crate) fill_line: Option<GrooveLine>,
    /// A disabled slider's rail line where a rule states the stroke for `DISABLED`, `Some(None)`
    /// for none; `None`, the rail's own.
    pub(crate) disabled_track_line: Option<Option<GrooveLine>>,
    /// A disabled slider's trailing fill's line, as [`Self::disabled_track_line`].
    pub(crate) disabled_fill_line: Option<Option<GrooveLine>>,
    /// A tick mark not passed (`slider.tick(NONE)`); `None`, no mark: egui draws none.
    pub(crate) tick_color: Option<egui::Color32>,
    /// A passed tick mark (`slider.tick(CHECKED)`); `None`, no mark.
    pub(crate) tick_passed_color: Option<egui::Color32>,
    /// A disabled slider's tick mark not passed (`slider.tick(DISABLED)`); `None`, no mark.
    pub(crate) disabled_tick_color: Option<egui::Color32>,
    /// A disabled slider's passed tick mark (`slider.tick(DISABLED|CHECKED)`); `None`, no mark.
    pub(crate) disabled_tick_passed_color: Option<egui::Color32>,
    /// `colors.window.background`: the colour faded over where no backdrop is given; `None`,
    /// egui's own fade of a disabled widget.
    pub(crate) background: Option<egui::Color32>,
}

impl Look {
    /// The colours of a slider of a 0.8.0 theme: `slider.track`, `slider.active_track` and `slider.thumb`'s fills at `NONE`, and at
    /// `DISABLED` where a rule for it states them, the two tracks' also at `HOVER` and `PRESSED`
    /// so; the hovered thumb's fill
    /// (`slider.thumb(HOVER)`'s) where a rule for `HOVER` states it (spec §2,
    /// `from_state`); the thumb's outline colour at `NONE`, and at `PRESSED`, `HOVER` and
    /// `FOCUSED` where a rule states it; `slider.tick`'s fill at `NONE`, `CHECKED`, `DISABLED` and
    /// `DISABLED|CHECKED`, each as the theme answers the query; the window's background as the
    /// ground. Each `None` where the theme states none, which keeps egui's own (spec §10, rule
    /// 0), for a tick mark none.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self::noted(r, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at each fill's home the
    /// theme states as layers that are all gradients, read as unstated ([`reads::fill`]).
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        let sl = &r.slider;
        let off = WidgetState::DISABLED;
        let rest = sl.thumb(WidgetState::NONE);
        let (hover, focus) = (sl.thumb(WidgetState::HOVER), sl.thumb(WidgetState::FOCUSED));
        let press = sl.thumb(WidgetState::PRESSED);
        let (track_off, active_off, thumb_off) =
            (sl.track(off), sl.active_track(off), sl.thumb(off));
        Self {
            track_color: reads::fill(
                &sl.track(WidgetState::NONE),
                "slider.track(NONE).fill",
                unmapped,
            ),
            fill_color: reads::fill(
                &sl.active_track(WidgetState::NONE),
                "slider.active_track(NONE).fill",
                unmapped,
            ),
            hover: GrooveFills::ruled(
                [
                    sl.track(WidgetState::HOVER),
                    sl.active_track(WidgetState::HOVER),
                ],
                [
                    "slider.track(HOVER).fill",
                    "slider.active_track(HOVER).fill",
                ],
                unmapped,
            ),
            pressed: GrooveFills::ruled(
                [
                    sl.track(WidgetState::PRESSED),
                    sl.active_track(WidgetState::PRESSED),
                ],
                [
                    "slider.track(PRESSED).fill",
                    "slider.active_track(PRESSED).fill",
                ],
                unmapped,
            ),
            thumb_color: reads::fill(&rest, "slider.thumb(NONE).fill", unmapped),
            thumb_hover_color: reads::ruled_fill(
                &hover,
                &hover,
                "slider.thumb(HOVER).fill",
                unmapped,
            ),
            disabled_track_color: reads::ruled_fill(
                &track_off,
                &track_off,
                "slider.track(DISABLED).fill",
                unmapped,
            ),
            disabled_fill_color: reads::ruled_fill(
                &active_off,
                &active_off,
                "slider.active_track(DISABLED).fill",
                unmapped,
            ),
            disabled_thumb_color: reads::ruled_fill(
                &thumb_off,
                &thumb_off,
                "slider.thumb(DISABLED).fill",
                unmapped,
            ),
            thumb_border_color: reads::stroke_color_of(&rest),
            thumb_pressed_border_color: reads::ruled_stroke(&press, &press),
            thumb_hover_border_color: reads::ruled_stroke(&hover, &hover),
            thumb_focus_border_color: reads::ruled_stroke(&focus, &focus),
            track_line: GrooveLine::of(
                &sl.track(WidgetState::NONE),
                "slider.track(NONE).stroke.width",
                unmapped,
            ),
            fill_line: GrooveLine::of(
                &sl.active_track(WidgetState::NONE),
                "slider.active_track(NONE).stroke.width",
                unmapped,
            ),
            disabled_track_line: GrooveLine::ruled(
                &track_off,
                "slider.track(DISABLED).stroke.width",
                unmapped,
            ),
            disabled_fill_line: GrooveLine::ruled(
                &active_off,
                "slider.active_track(DISABLED).stroke.width",
                unmapped,
            ),
            tick_color: reads::fill(
                &sl.tick(WidgetState::NONE),
                "slider.tick(NONE).fill",
                unmapped,
            ),
            tick_passed_color: reads::fill(
                &sl.tick(WidgetState::CHECKED),
                "slider.tick(CHECKED).fill",
                unmapped,
            ),
            disabled_tick_color: reads::fill(&sl.tick(off), "slider.tick(DISABLED).fill", unmapped),
            disabled_tick_passed_color: reads::fill(
                &sl.tick(off | WidgetState::CHECKED),
                "slider.tick(DISABLED|CHECKED).fill",
                unmapped,
            ),
            background: reads::window_background(r),
        }
    }

    /// The colours a disabled part has of its own, another than the enabled one's and, of a
    /// passed tick mark, than one's not passed.
    fn own_disabled(&self, r: &NtResolvedTheme) -> OwnDisabled {
        let own = |off: Option<egui::Color32>, rest| off.filter(|_| off != rest);
        let line = |q| reads::stroke_color_of(&r.slider.thumb(q));
        OwnDisabled {
            track: own(self.disabled_track_color, self.track_color),
            fill: own(self.disabled_fill_color, self.fill_color),
            thumb: own(self.disabled_thumb_color, self.thumb_color),
            thumb_line: crate::fade::own_disabled(WidgetState::DISABLED, line),
            tick: own(self.disabled_tick_color, self.tick_color),
            tick_passed: own(
                own(self.disabled_tick_passed_color, self.tick_passed_color),
                self.tick_color,
            ),
        }
    }
}

/// The colours the theme gives a slider's disabled parts of their own ([`Look::own_disabled`]),
/// `None` where the fade is what dims the part.
#[derive(Debug, Clone, Copy, Default)]
struct OwnDisabled {
    track: Option<egui::Color32>,
    fill: Option<egui::Color32>,
    thumb: Option<egui::Color32>,
    thumb_line: Option<egui::Color32>,
    tick: Option<egui::Color32>,
    tick_passed: Option<egui::Color32>,
}

impl OwnDisabled {
    fn holds(&self, colour: egui::Color32) -> bool {
        let Self {
            track,
            fill,
            thumb,
            thumb_line,
            tick,
            tick_passed,
        } = *self;
        [track, fill, thumb, thumb_line, tick, tick_passed].contains(&Some(colour))
    }
}

/// The fills of a slider's rail and trailing fill in a state of the slider, each `None` where no
/// rule states it for the state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GrooveFills {
    pub(crate) track: Option<egui::Color32>,
    pub(crate) fill: Option<egui::Color32>,
}

impl GrooveFills {
    /// Those of `track` and `active`, both queried with the state's flag, at their `homes`.
    fn ruled(
        [track, active]: [PartStyle; 2],
        [track_home, active_home]: [&'static str; 2],
        unmapped: &mut Vec<Note>,
    ) -> Self {
        Self {
            track: reads::ruled_fill(&track, &track, track_home, unmapped),
            fill: reads::ruled_fill(&active, &active, active_home, unmapped),
        }
    }
}

/// The line round a slider's rail or its trailing fill: the line inside the part's edge, and
/// where the fill ends under it ([`under_line`], kde-more.md K215), and how far inside the edge
/// its centre lies where the part states it ([`line_inset`]: the groove's path 0.5 inside it,
/// probe FP).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GrooveLine {
    pub(crate) line: egui::Stroke,
    pub(crate) under: f32,
    pub(crate) inset: Option<f32>,
}

impl GrooveLine {
    /// The line `part` states; `None` where it states none, no width, or no colour, and where
    /// its width is no finite length, which is noted [`Note::Unmapped`] at `home`.
    fn of(part: &PartStyle, home: &'static str, unmapped: &mut Vec<Note>) -> Option<Self> {
        let width = stroke_width_of(part)?;
        let Some(width) = scope::length(width) else {
            unmapped.push(Note::unmapped(home));
            return None;
        };
        let color = reads::stroke_color_of(part)?;
        (width > 0.0).then(|| Self {
            line: egui::Stroke::new(width, color),
            under: under_line(part),
            inset: line_inset(part),
        })
    }

    /// [`Self::of`] `part` where a rule states its stroke for the state's flag; `None` where none
    /// does.
    fn ruled(
        part: &PartStyle,
        home: &'static str,
        unmapped: &mut Vec<Note>,
    ) -> Option<Option<Self>> {
        part.from_state
            .contains(PartStated::STROKE)
            .then(|| Self::of(part, home, unmapped))
    }
}

/// The knob and rail sizes, the slider's width, the knob's outline width where the theme
/// states one (`slider.thumb(NONE)`'s stroke width), the room round the knob in its space
/// (`slider.thumb(NONE)`'s margin, top, right, bottom, left, 0 where unstated) and the least
/// thickness of the whole slider across its rail (`slider.container(NONE)`'s least height of a
/// horizontal one, then its least width of a vertical one, 0 where unstated), every one
/// finite; a knob or rail size `None` is egui's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Geometry {
    pub(crate) thumb: Option<f32>,
    pub(crate) rail: Option<f32>,
    pub(crate) width: f32,
    pub(crate) outline: Option<f32>,
    pub(crate) room: Room,
    pub(crate) least: (f32, f32),
}

/// The room round a slider's knob in its space, on each side.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Room {
    pub(crate) top: f32,
    pub(crate) right: f32,
    pub(crate) bottom: f32,
    pub(crate) left: f32,
}

impl Geometry {
    /// The sizes of a slider of a 0.8.0 theme, `width` wide: `slider.thumb(NONE)`'s minimum
    /// width, `slider.track(NONE)`'s minimum height, the thumb's outline width where it is
    /// stated as one stroke, or as none, a width of 0 (spec §10, rule 2), the thumb's
    /// margin, and the container's least size across the rail, asked with the slider's
    /// orientation, each where stated.
    pub(crate) fn of(r: &NtResolvedTheme, width: f32) -> Option<Self> {
        let sl = &r.slider;
        let thumb = sl.thumb(WidgetState::NONE);
        let [diameter, _] = thumb.min_size;
        let [_, rail] = sl.track(WidgetState::NONE).min_size;
        let m = thumb.margin;
        let room = Room {
            top: stated_margin(&thumb, PartStated::MARGIN_TOP, m.top)?,
            right: stated_margin(&thumb, PartStated::MARGIN_RIGHT, m.right)?,
            bottom: stated_margin(&thumb, PartStated::MARGIN_BOTTOM, m.bottom)?,
            left: stated_margin(&thumb, PartStated::MARGIN_LEFT, m.left)?,
        };
        let mut g = Self::checked(diameter, rail, width, reads::stroke_width_of(&thumb))?;
        g.room = room;
        let container = |axis: Axis| {
            sl.container(StyleQuery::new(WidgetState::NONE).orientation(axis.orientation()))
                .min_size
        };
        let ([_, high], [wide, _]) = (container(Axis::Horizontal), container(Axis::Vertical));
        g.least = (
            high.map_or(Some(0.0), scope::length)?,
            wide.map_or(Some(0.0), scope::length)?,
        );
        Some(g)
    }

    /// The sizes, `None` where one is not finite; no room round the knob and no least
    /// thickness.
    fn checked(
        thumb: Option<f32>,
        rail: Option<f32>,
        width: f32,
        outline: Option<f32>,
    ) -> Option<Self> {
        let finite = |v: Option<f32>| match v {
            Some(v) => scope::length(v).map(Some),
            None => Some(None),
        };
        Some(Self {
            thumb: finite(thumb)?,
            rail: finite(rail)?,
            width: scope::length(width)?,
            outline: finite(outline)?,
            room: Room::default(),
            least: (0.0, 0.0),
        })
    }

    /// The least thickness across its rail of a slider along `axis`.
    fn least(&self, axis: Axis) -> f32 {
        let (high, wide) = self.least;
        match axis {
            Axis::Horizontal => high,
            Axis::Vertical => wide,
        }
    }

    /// The room round the knob before and after it along the rail, the room before and after
    /// it across, of a slider along `axis`: from the left, the top, from the top, the left.
    fn room(&self, axis: Axis) -> ((f32, f32), (f32, f32)) {
        let Room {
            top,
            right,
            bottom,
            left,
        } = self.room;
        match axis {
            Axis::Horizontal => ((left, right), (top, bottom)),
            Axis::Vertical => ((top, bottom), (left, right)),
        }
    }
}

/// `part`'s margin `v` on the side `stated` names: 0 where unstated, `None` where not finite.
fn stated_margin(
    part: &native_theme_egui::native_theme::PartStyle,
    stated: PartStated,
    v: f32,
) -> Option<f32> {
    if part.stated.contains(stated) {
        scope::length(v)
    } else {
        Some(0.0)
    }
}

/// A tick mark's sizes: `slider.tick_length` long (`above_only` above or left of the rail
/// alone, `slider.tick_length_above_only` where stated), `slider.tick(NONE)`'s least width wide,
/// `near` from the rail (the side facing it) and `far` of room
/// beyond it, each margin 0 where unstated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TickGeometry {
    pub(crate) length: f32,
    pub(crate) above_only: f32,
    pub(crate) width: f32,
    pub(crate) near: f32,
    pub(crate) far: f32,
}

impl TickGeometry {
    /// The sizes of a tick mark of a 0.8.0 theme on a slider along `axis`, as the theme writes
    /// them for marks below a horizontal rail (`margin.top` near, `margin.bottom` far) and right
    /// of a vertical one (`margin.left` near, `margin.right` far), each asked with that
    /// orientation; `None` where one is not finite or the least width is unstated, which draws
    /// no mark: egui's slider draws none.
    pub(crate) fn of(r: &NtResolvedTheme, axis: Axis) -> Option<Self> {
        let sl = &r.slider;
        let tick = sl.tick(StyleQuery::new(WidgetState::NONE).orientation(axis.orientation()));
        let m = tick.margin;
        let (near, far) = match axis {
            Axis::Horizontal => (
                stated_margin(&tick, PartStated::MARGIN_TOP, m.top)?,
                stated_margin(&tick, PartStated::MARGIN_BOTTOM, m.bottom)?,
            ),
            Axis::Vertical => (
                stated_margin(&tick, PartStated::MARGIN_LEFT, m.left)?,
                stated_margin(&tick, PartStated::MARGIN_RIGHT, m.right)?,
            ),
        };
        // the mark's width lies along the slider's axis: across a horizontal rail's marks, down
        // a vertical one's
        let width = match axis {
            Axis::Horizontal => tick.min_size[0],
            Axis::Vertical => tick.min_size[1],
        };
        let length = scope::length(sl.tick_length)?;
        Some(Self {
            length,
            above_only: sl
                .tick_length_above_only
                .map_or(Some(length), scope::length)?,
            width: width.and_then(scope::length)?,
            near,
            far,
        })
    }

    /// How far marks `length` long reach from the rail's centre line, the room beyond them
    /// included.
    fn reach(&self, rail_height: f32, length: f32) -> f32 {
        0.5 * rail_height + self.near + length + self.far
    }

    /// The length of the marks on the side before the rail (above, left) on `side`.
    fn before(&self, side: TickSide) -> f32 {
        if side.below() {
            self.length
        } else {
            self.above_only
        }
    }
}

/// A slider's sizes for one pass: the knob's diameter, the rail's thickness, the knob's row
/// across the rail, the room before and after that row its tick marks take (above and below,
/// left and right), and the room round the knob at the rail's two ends.
#[derive(Debug, Clone, Copy)]
struct Sizes {
    axis: Axis,
    thumb: f32,
    rail: f32,
    height: f32,
    before: f32,
    after: f32,
    ends: (f32, f32),
}

impl Sizes {
    /// The sizes of `g` along `axis` in `ui`, egui's own where the theme states none
    /// (`egui-0.37.0/src/widgets/slider_core.rs`): the rail `Spacing::slider_rail_height` tall
    /// (`paint_rail`), and the slider as tall as the body text's row, at least
    /// `interact_size.y` (`SliderGeometry::desired_size`), its knob a radius of that height
    /// over `EGUI_HANDLE_DIVISOR` (`SliderGeometry::handle_radius`). A stated knob's row is the
    /// knob and its room across ([`Geometry::room`]). The row is at least as thick as the theme
    /// states the whole slider ([`Geometry::least`]), rail and knob in its middle. Each side that
    /// has `marks` adds what they
    /// reach beyond the knob's row; marks before the rail alone ([`TickGeometry::before`]) leave
    /// the slider as large as the same marks after it.
    fn of(ui: &egui::Ui, g: Geometry, marks: Option<(TickSide, TickGeometry)>, axis: Axis) -> Self {
        let rail = g
            .rail
            .unwrap_or_else(|| ui.spacing().slider_rail_height.max(0.0));
        let thickness = ui
            .text_style_height(&egui::TextStyle::Body)
            .max(ui.spacing().interact_size.y);
        let (ends, (top, bottom)) = g.room(axis);
        let (thumb, height) = match g.thumb {
            Some(thumb) => (thumb, (thumb + top + bottom).max(rail)),
            None => {
                let radius = thickness / EGUI_HANDLE_DIVISOR;
                (radius + radius, thickness.max(rail))
            }
        };
        let height = height.max(g.least(axis));
        let (before, after) = match marks {
            Some((side, t)) => {
                let beyond = |length: f32| (t.reach(rail, length) - 0.5 * height).max(0.0);
                let (first, second) = (beyond(t.before(side)), beyond(t.length));
                match (side.above(), side.below()) {
                    (true, true) => (first, second),
                    (true, false) => (first, (second - first).max(0.0)),
                    (false, _) => (0.0, second),
                }
            }
            None => (0.0, 0.0),
        };
        Self {
            axis,
            thumb,
            rail,
            height,
            before,
            after,
            ends,
        }
    }

    /// The size a slider `length` long allocates.
    fn size(&self, length: f32) -> egui::Vec2 {
        self.axis
            .size(length, self.before + self.height + self.after)
    }

    /// The rail in the slider's rectangle `rect`: along it, centred on the knob's row.
    fn rail(&self, rect: egui::Rect) -> egui::Rect {
        let centre = self.axis.across(rect).min + self.before + 0.5 * self.height;
        let half = 0.5 * self.rail;
        self.axis.rect(
            self.axis.along(rect),
            egui::Rangef::new(centre - half, centre + half),
        )
    }
}

/// Where a value lies along a slider's rail: the knob's centre travels `travel`, from the
/// lowest value's end; a vertical slider's lowest value is at the bottom, a horizontal one's
/// from right to left at the right.
#[derive(Clone)]
struct Track {
    travel: egui::Rangef,
    range: RangeInclusive<f64>,
    axis: Axis,
    /// The lowest value is at the end of the larger coordinate, the bottom or the right.
    turned: bool,
}

impl Track {
    /// The track of a slider of `range` in `rect`: its length less one knob radius and the
    /// knob's room at each end.
    fn new(rect: egui::Rect, sizes: &Sizes, range: &RangeInclusive<f64>, rtl: bool) -> Self {
        let along = sizes.axis.along(rect);
        let (start, end) = match sizes.axis {
            Axis::Horizontal if rtl => (sizes.ends.1, sizes.ends.0),
            _ => sizes.ends,
        };
        let radius = 0.5 * sizes.thumb;
        Self {
            travel: egui::Rangef::new(along.min + radius + start, along.max - radius - end),
            range: range.clone(),
            axis: sizes.axis,
            turned: rtl || sizes.axis == Axis::Vertical,
        }
    }

    /// `t` from the lowest value's end, or from the other: the same where the rail is turned.
    fn turned(&self, t: f32) -> f32 {
        if self.turned { 1.0 - t } else { t }
    }

    /// The coordinate along the rail of `v`'s knob centre.
    fn position_of(&self, v: f64) -> f32 {
        egui::lerp(
            self.travel.min..=self.travel.max,
            self.turned(fraction(v, &self.range)),
        )
    }

    /// The value at the coordinate `x` along the rail.
    fn value_of(&self, x: f32) -> f64 {
        if self.travel.span() > 0.0 {
            let t = egui::remap_clamp(x, self.travel, 0.0..=1.0);
            value_at(self.turned(t), &self.range)
        } else {
            *self.range.start()
        }
    }

    /// The value `value` moved by the arrow keys pressed while `response` has the focus and by
    /// the AccessKit increments and decrements asked of it, one point along the rail each;
    /// `None` where none was. The arrows along the rail act (left and right, on a vertical
    /// slider down and up), each the way it points, and while focused they do not move the focus.
    fn stepped(&self, ui: &egui::Ui, response: &egui::Response, value: f64) -> Option<f64> {
        let (mut decrement, mut increment): (usize, usize) = (0, 0);
        let (lower, higher) = match (self.axis, self.turned) {
            (Axis::Horizontal, false) => (egui::Key::ArrowLeft, egui::Key::ArrowRight),
            (Axis::Horizontal, true) => (egui::Key::ArrowRight, egui::Key::ArrowLeft),
            (Axis::Vertical, _) => (egui::Key::ArrowDown, egui::Key::ArrowUp),
        };
        let filter = egui::EventFilter {
            horizontal_arrows: self.axis == Axis::Horizontal,
            vertical_arrows: self.axis == Axis::Vertical,
            ..Default::default()
        };
        if response.has_focus() {
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
            ui.input(|i| {
                decrement = decrement.saturating_add(i.num_presses(lower));
                increment = increment.saturating_add(i.num_presses(higher));
            });
        }
        ui.input(|i| {
            decrement = decrement.saturating_add(
                i.num_accesskit_action_requests(response.id, accesskit::Action::Decrement),
            );
            increment = increment.saturating_add(
                i.num_accesskit_action_requests(response.id, accesskit::Action::Increment),
            );
        });
        (increment != decrement).then(|| {
            // a higher value lies up the rail of a vertical slider, left on a turned one
            let step = if self.turned { -KEY_STEP } else { KEY_STEP };
            let mut x = self.position_of(value);
            for _ in 0..increment {
                x += step;
            }
            for _ in 0..decrement {
                x -= step;
            }
            self.value_of(x)
        })
    }
}

/// The last value an AccessKit `SetValue` asked of `id` in this pass, if one did.
fn set_value_request(ui: &egui::Ui, id: egui::Id) -> Option<f64> {
    ui.input(|i| {
        i.accesskit_action_requests(id, accesskit::Action::SetValue)
            .filter_map(|request| match request.data {
                Some(accesskit::ActionData::NumericValue(v)) => Some(v),
                _ => None,
            })
            .last()
    })
}

/// A knob where a press may land on it: its centre and its radius.
#[derive(Clone, Copy)]
struct Grip {
    centre: egui::Pos2,
    radius: f32,
}

impl Grip {
    /// Whether a press at `at` takes the knob: anywhere in the square round its circle, the
    /// corners outside the drawn knob included (kde-more.md K1015: every point of the 20 x 20
    /// handle rect grabs, 1 px outside it is a press on the rail).
    fn holds(self, at: egui::Pos2) -> bool {
        egui::Rect::from_center_size(self.centre, egui::Vec2::splat(self.radius + self.radius))
            .contains(at)
    }
}

/// What a press held on a `QSlider` holds, from its press to its release.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The knob, taken this far along the rail from its centre, which keeps that distance from
    /// the pointer while dragged.
    Knob(f32),
    /// The rail, pressed on the side of the knob that raises the value (`up`, `None` at the
    /// knob's own value), with the time of its next repeat.
    Rail { up: Option<bool>, next: f64 },
}

/// `value` after this pass's pointer on a `QSlider` (K920): a press of any button on it gives
/// the focus; a left press on the knob holds it where it was taken, one on the rail moves one
/// page step towards the pointer, a middle press puts the knob under the pointer and holds it;
/// a held knob follows the pointer until every button is released. A rail held repeats its
/// page step the same way ([`QT_RAIL_REPEAT_DELAY`], [`QT_RAIL_REPEAT_INTERVAL`], one a pass however late it comes) up to the end
/// of the range, not stopping at the pointer, wherever the pointer goes (K920, K1014). A slider
/// disabled meanwhile lets the press go.
fn qt_pointer(
    ui: &egui::Ui,
    response: &egui::Response,
    track: &Track,
    knob: Grip,
    value: f64,
    steps: QtSteps,
) -> f64 {
    use egui::PointerButton as B;
    let id = response.id.with("qt-held");
    let (pressed, at, none_down) = ui.input(|i| {
        let pressed = [B::Primary, B::Middle, B::Secondary]
            .into_iter()
            .find(|b| i.pointer.button_pressed(*b));
        (pressed, i.pointer.interact_pos(), !i.pointer.any_down())
    });
    let along = at
        .map(|at| (at, track.axis.along_of(at)))
        .filter(|(_, x)| x.is_finite());
    if let (Some(button), Some((at, x)), true) = (pressed, along, response.hovered()) {
        response.request_focus();
        let (held, moved) = match button {
            B::Primary if knob.holds(at) => (
                Some(Held::Knob(x - track.axis.along_of(knob.centre))),
                value,
            ),
            B::Primary => {
                let towards = track.value_of(x);
                let up = if towards > value {
                    Some(true)
                } else if towards < value {
                    Some(false)
                } else {
                    None
                };
                let delay = QT_RAIL_REPEAT_DELAY;
                let next = ui.input(|i| i.time) + delay;
                let moved = paged(value, up, steps, &track.range);
                if up.is_some() {
                    ui.ctx().request_repaint_after_secs(delay as f32);
                }
                (Some(Held::Rail { up, next }), moved)
            }
            B::Middle => (Some(Held::Knob(0.0)), track.value_of(x)),
            _ => (None, value),
        };
        ui.data_mut(|d| match held {
            Some(held) => {
                d.insert_temp(id, held);
            }
            None => d.remove::<Held>(id),
        });
        return moved;
    }
    if none_down || !ui.is_enabled() {
        ui.data_mut(|d| d.remove::<Held>(id));
        return value;
    }
    match (ui.data(|d| d.get_temp::<Held>(id)), along) {
        (Some(Held::Knob(offset)), Some((_, x))) => track.value_of(x - offset),
        (Some(Held::Rail { up, next }), _) => {
            let now = ui.input(|i| i.time);
            let interval = QT_RAIL_REPEAT_INTERVAL;
            let moved = if now >= next {
                let on_time = next + interval;
                let next = if on_time > now {
                    on_time
                } else {
                    now + interval
                };
                ui.data_mut(|d| d.insert_temp(id, Held::Rail { up, next }));
                paged(value, up, steps, &track.range)
            } else {
                value
            };
            // a rail at the range's end repeats into nothing more
            if up.is_some() && paged(moved, up, steps, &track.range) != moved {
                let due = ui.data(|d| d.get_temp::<Held>(id));
                if let Some(Held::Rail { next, .. }) = due {
                    let wait = std::time::Duration::try_from_secs_f64(next - now);
                    ui.ctx().request_repaint_after(wait.unwrap_or_default());
                }
            }
            moved
        }
        _ => value,
    }
}

/// `value` one page step up (`up` true) or down, kept inside `range`; `value` where `up` is
/// `None`.
fn paged(value: f64, up: Option<bool>, steps: QtSteps, range: &RangeInclusive<f64>) -> f64 {
    match up {
        Some(true) => clamp_to(value + steps.page, range),
        Some(false) => clamp_to(value - steps.page, range),
        None => value,
    }
}

/// `value` after this pass's keys on a `QSlider` with the focus (K918), or WinUI's `Slider`
/// (windows.md E145), and its AccessKit
/// increments and decrements, one `single` step each: Right and Up one single step up, Left and
/// Down one down (from right to left Left up and Right down), Page Up and Page Down one `page`
/// step, none of it WinUI's, which leaves them alone, Home the least value, End the greatest, in
/// the order pressed, each at its press; while
/// focused the arrows move no focus.
fn step_keys(
    ui: &egui::Ui,
    response: &egui::Response,
    track: &Track,
    value: f64,
    (single, page): (f64, Option<f64>),
) -> f64 {
    use egui::Key;
    let (lo, hi) = sorted(&track.range);
    let mut value = value;
    if response.has_focus() {
        let filter = egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        let (up, down) = if rtl(ui) {
            (Key::ArrowLeft, Key::ArrowRight)
        } else {
            (Key::ArrowRight, Key::ArrowLeft)
        };
        let keys: Vec<Key> = ui.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                })
                .collect()
        });
        for key in keys {
            value = match (key, page) {
                (Key::ArrowUp, _) => value + single,
                (Key::ArrowDown, _) => value - single,
                (k, _) if k == up => value + single,
                (k, _) if k == down => value - single,
                (Key::PageUp, Some(page)) => value + page,
                (Key::PageDown, Some(page)) => value - page,
                (Key::Home, _) => lo,
                (Key::End, _) => hi,
                _ => continue,
            };
            value = clamp_to(value, &track.range);
        }
    }
    let (increment, decrement) = ui.input(|i| {
        (
            i.num_accesskit_action_requests(response.id, accesskit::Action::Increment),
            i.num_accesskit_action_requests(response.id, accesskit::Action::Decrement),
        )
    });
    for _ in 0..increment {
        value = clamp_to(value + single, &track.range);
    }
    for _ in 0..decrement {
        value = clamp_to(value - single, &track.range);
    }
    value
}

/// `value` after this pass's pointer on a WinUI `Slider` (windows.md E145): a left press on it
/// gives the focus and puts the knob under the pointer, which drags it until its release.
fn win_ui_pointer(ui: &egui::Ui, response: &egui::Response, track: &Track, value: f64) -> f64 {
    let (pressed, held) = ui.input(|i| {
        let pointer = &i.pointer;
        (
            pointer.primary_pressed(),
            pointer.primary_down() || pointer.primary_released(),
        )
    });
    // released in the pass of its press it is no longer down, and to egui no drag
    let at_once = pressed.then(|| response.hover_pos()).flatten();
    if pressed && (response.is_pointer_button_down_on() || at_once.is_some()) {
        response.request_focus();
    }
    response
        .interact_pointer_pos()
        .or(at_once)
        .map(|pointer| track.axis.along_of(pointer))
        .filter(|x| held && x.is_finite())
        .map_or(value, |x| track.value_of(x))
}

/// `value` after this pass's keys measured of a focused `NSSlider` from left to right, which are
/// used: Right [`APP_KIT_KEY_SHARE`] of its range up, with Option too (macos-rows.md F2I-9.1), and
/// Page Up the greatest value and Page Down the least (MAC-48.2); then after every other key, with
/// another modifier or from right to left those too, and the AccessKit requests egui's own slider
/// answers. From left to right Right and Left move no focus, on an upright slider either.
fn app_kit_keys(ui: &egui::Ui, response: &egui::Response, track: &Track, value: f64) -> f64 {
    use egui::{Key, Modifiers};
    let (lo, hi) = sorted(&track.range);
    let measured = response.has_focus() && !rtl(ui);
    let mut value = value;
    if measured {
        let step = APP_KIT_KEY_SHARE * (hi - lo);
        ui.ctx().input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                let moved = match (*key, *modifiers) {
                    (Key::ArrowRight, Modifiers::NONE | Modifiers::ALT) => value + step,
                    (Key::PageUp, Modifiers::NONE) => hi,
                    (Key::PageDown, Modifiers::NONE) => lo,
                    _ => return true,
                };
                value = clamp_to(moved, &track.range);
                false
            });
        });
    }
    let value = track.stepped(ui, response, value).unwrap_or(value);
    if measured {
        let filter = egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: track.axis == Axis::Vertical,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
    }
    value
}

/// `value` after this pass's wheel over a `QSlider` (K919), focused or not, giving no focus: a
/// notch up raises the value, one sideways (egui's content moved right) lowers it, each
/// [`WHEEL_SINGLE_STEPS`] single steps, with Ctrl or Shift one page step (K1013: Qt's +120
/// sideways 50 to 47 and with Shift 40, a real wheel's button 6, left, 3 down and 7, right, 3
/// up; a delta in pixels alone moves nothing); the parts of a notch
/// add up in single steps (K919: with Ctrl half a notch is 5 and an eighth 1 of the 10 a page
/// step holds), the value moving by the whole single steps of the sum and the part left over
/// carried to the next notch (a page step that is no whole number of single steps, which K919
/// did not measure, so moves by the whole single steps it holds, its rest carried); whether a
/// part left over is kept across Ctrl's press or release is not measured, and it is kept. Only a
/// wheel's finite lines are taken (the class doc), and a sum that is no longer finite starts
/// again from 0, moving nothing; the wheel moving the slider scrolls nothing under it, neither
/// in the pass of its notch nor in the passes egui spreads the notch's scroll over
/// (`egui/src/input_state/wheel_state.rs`) while that scroll lasts, until a wheel turns with
/// the pointer off the slider, which scrolls as egui's own.
fn qt_wheel(
    ui: &egui::Ui,
    response: &egui::Response,
    track: &Track,
    value: f64,
    steps: QtSteps,
) -> f64 {
    keep_wheel(ui, response);
    if !response.hovered() {
        return value;
    }
    let notches: Vec<(f64, bool)> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta,
                    modifiers,
                    ..
                } => Some((
                    f64::from(delta.y) - f64::from(delta.x),
                    modifiers.ctrl || modifiers.shift,
                )),
                _ => None,
            })
            .collect()
    });
    if !notches.iter().any(|(notch, _)| notch.is_finite()) {
        return value;
    }
    let id = response.id.with("qt-wheel");
    let sum = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or_default();
    let (value, sum) = wheel_notches(
        (value, sum),
        &notches,
        (steps.single, steps.page),
        &track.range,
    );
    ui.data_mut(|d| d.insert_temp(id, sum));
    take_wheel(ui, response);
    value
}

/// Where a slider keeps that the scroll egui makes of a wheel's notch is its own.
fn wheel_id(id: egui::Id) -> egui::Id {
    id.with("slider-wheel-taken")
}

/// Takes the scroll of this pass's wheel from the view round the slider of `response`, and that of
/// the passes egui spreads it over ([`keep_wheel`]).
fn take_wheel(ui: &egui::Ui, response: &egui::Response) {
    ui.data_mut(|d| d.insert_temp(wheel_id(response.id), true));
    ui.ctx()
        .input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
}

/// Takes what is left of a scroll the slider took ([`take_wheel`]), until it has run out or a wheel
/// turns with the pointer off the slider.
fn keep_wheel(ui: &egui::Ui, response: &egui::Response) {
    let taken = wheel_id(response.id);
    if !ui.data(|d| d.get_temp::<bool>(taken)).unwrap_or_default() {
        return;
    }
    let wheeled = ui.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::MouseWheel { .. }))
    });
    if wheeled && !response.hovered() {
        ui.data_mut(|d| d.remove::<bool>(taken));
    } else if ui.input(|i| i.is_scrolling()) {
        ui.ctx()
            .input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
    } else {
        ui.data_mut(|d| d.remove::<bool>(taken));
    }
}

/// `value` and the part of a single step left over, `sum`, after the wheel's `notches`, each
/// its lines and whether Ctrl or Shift was held, as [`qt_wheel`] takes them: a notch that is
/// not finite is passed over, the parts kept; a sum no longer finite starts again from 0,
/// moving nothing; each notch moves `value` by the whole `single` steps of the sum, kept in
/// `range`.
pub(crate) fn wheel_notches(
    (value, sum): (f64, f64),
    notches: &[(f64, bool)],
    (single, page): (f64, f64),
    range: &RangeInclusive<f64>,
) -> (f64, f64) {
    let (mut value, mut sum) = (value, sum);
    for &(notch, paged) in notches.iter().filter(|(notch, _)| notch.is_finite()) {
        let per_notch = if paged {
            page / single
        } else {
            WHEEL_SINGLE_STEPS
        };
        sum += notch * per_notch;
        if !sum.is_finite() {
            sum = 0.0;
            continue;
        }
        let whole = sum.trunc();
        sum -= whole;
        value = clamp_to(value + whole * single, range);
    }
    (value, sum)
}

/// Declare `id` an AccessKit slider between `min` and `max`, settable, and stepping up or
/// down where `value` is not at that end.
fn declare_slider(ui: &egui::Ui, id: egui::Id, value: f64, (min, max): (f64, f64)) {
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_min_numeric_value(min);
        node.set_max_numeric_value(max);
        node.add_action(accesskit::Action::SetValue);
        if value < max {
            node.add_action(accesskit::Action::Increment);
        }
        if value > min {
            node.add_action(accesskit::Action::Decrement);
        }
    });
}

/// How a slider of either kind is faded and painted, opened in its scope: `add` is the
/// slider's own body, given its fade.
fn show_scoped(
    ui: &mut egui::Ui,
    enabled: bool,
    ground: Option<egui::Color32>,
    under: Option<(f32, f32)>,
    add: impl FnOnce(&mut egui::Ui, Option<Fade>) -> egui::Response,
) -> egui::Response {
    match ground {
        // `scope::open_faded`'s fading arms, with the knob's outline read before the fade, laid
        // in a wrapping row as that scope is.
        Some(ground) => scope::in_row(ui, scope::Room::Row, |ui| {
            let shown = ui.native_scope(Role::Slider, RoleVariant::Disabled, |ui| {
                let before = ui.visuals().widgets.inactive;
                match under {
                    Some(under) => {
                        crate::fade::fade_as_one_under(ui, (ground, OwnParts::default()), under)
                    }
                    None => crate::fade::fade_as_one(ui, ground),
                }
                let fade = Fade::of(ui, ground, before);
                add(ui, fade)
            });
            (shown.inner, shown.response.rect.width())
        }),
        None => scope::open(ui, Role::Slider, enabled, |ui| add(ui, None)),
    }
}

/// Whether the installed theme's window reads from right to left.
fn rtl(ui: &egui::Ui) -> bool {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    r.is_some_and(|r| r.context.direction == Direction::Rtl)
}

/// A slider's body, `height` high, followed by its label, a body text on its row in the middle of
/// that height, the row's response unioned with the body's; from right to left the label is at its
/// left. The label is in `ink` where given, else in the scope's text colour.
fn labelled(
    ui: &mut egui::Ui,
    (label, ink): (Option<egui::WidgetText>, Option<egui::Color32>),
    height: f32,
    body: impl FnOnce(&mut egui::Ui, Option<&str>) -> egui::Response,
) -> egui::Response {
    match label {
        Some(label) => {
            let row = ui.horizontal(|ui| {
                let name = label.text().to_owned();
                let text = |ui: &mut egui::Ui| {
                    let atlas = ThemeAtlas::from_ctx(ui.ctx());
                    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
                    let body = r.map(|r| &r.typography.body);
                    let scoped = ui.visuals().override_text_color;
                    if ink.is_some() {
                        ui.visuals_mut().override_text_color = ink;
                    }
                    let label = text::lined(ui, label, body);
                    let label = text::several(ui, label, body, None, egui::FontSelection::Default);
                    text::settled(ui, body, |ui| ui.label(label));
                    if ink.is_some() {
                        ui.visuals_mut().override_text_color = scoped;
                    }
                };
                // an application's own layout from the right lays the row so already
                if rtl(ui) && !ui.layout().prefer_right_to_left() {
                    // egui centres a label in the height the row has when it is added
                    ui.set_min_height(height);
                    text(ui);
                    return body(ui, Some(&name));
                }
                let slider = body(ui, Some(&name));
                text(ui);
                slider
            });
            row.inner.union(row.response)
        }
        None => body(ui, None),
    }
}

/// What a slider of the installed theme paints with: its geometry, its look, its tick marks'
/// geometry and the ground a disabled one fades over; `None` with no atlas or a size that is
/// not finite.
type Paint = (Geometry, Look, Option<TickGeometry>, Option<egui::Color32>);

fn paint_of(
    ui: &egui::Ui,
    width: f32,
    as_one: bool,
    backdrop: Option<egui::Color32>,
    axis: Axis,
) -> Option<Paint> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx())?;
    let r = atlas.resolved(ui.ctx())?;
    let (look, geometry) = (Look::of(r), Geometry::of(r, width)?);
    let ground = as_one.then(|| backdrop.or(look.background)).flatten();
    Some((geometry, look, TickGeometry::of(r, axis), ground))
}

impl egui::Widget for Slider<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let width = ui.spacing().slider_width;
        let Slider {
            value,
            range,
            label,
            enabled,
            backdrop,
            ticks,
            axis,
            single_step,
            page_step,
        } = self;
        let model = Model::of(ui, single_step, page_step);
        // Faded as one where disabled here, or under a disabled calling `Ui` whose fade it
        // takes back.
        let under = crate::fade::outer_fade(ui);
        let as_one = (!enabled && ui.is_enabled()) || under.is_some();
        let Some((geometry, sl, tg, ground)) = paint_of(ui, width, as_one, backdrop, axis) else {
            let mut slider = egui::Slider::new(value, range).show_value(false);
            if axis == Axis::Vertical {
                slider = slider.vertical();
            }
            if let Some(label) = label {
                slider = slider.text(label);
            }
            return ui.add_enabled(enabled, slider);
        };
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let own = atlas
            .as_ref()
            .and_then(|atlas| atlas.resolved(ui.ctx()))
            .filter(|_| !enabled || !ui.is_enabled())
            .map(|r| sl.own_disabled(r))
            .unwrap_or_default();
        let sl = Look {
            thumb_border_color: own.thumb_line.or(sl.thumb_border_color),
            ..sl
        };
        let ring = ui.visuals().widgets.active.corner_radius;
        show_scoped(ui, enabled, ground, under, |ui, fade| {
            let marks = ticks.drawn(&range, tg, &sl, ui.is_enabled());
            let parts = SliderParts {
                g: geometry,
                sl: &sl,
                fade: fade.map(|fade| Fade { own, ..fade }),
                ticks: &ticks,
                marks,
                axis,
                model,
                ring,
            };
            labelled(ui, (label, None), parts.height(ui), |ui, text| {
                slider_ui(ui, value, &range, text, &parts)
            })
        })
    }
}

/// What one pass of a slider of either kind paints with.
struct SliderParts<'p> {
    g: Geometry,
    sl: &'p Look,
    fade: Option<Fade>,
    ticks: &'p Ticks,
    marks: Option<(TickSide, TickGeometry)>,
    axis: Axis,
    /// Whose keys and presses the slider has.
    model: Model,
    /// The corners of a focus ring round the whole slider: the calling `Ui`'s, as the slider's
    /// scope holds the rail's.
    ring: egui::CornerRadius,
}

/// A slider's single and page steps under `slider.interaction` `QSlider`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct QtSteps {
    single: f64,
    page: f64,
}

/// Whose keys and presses a slider has (`slider.interaction`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Model {
    /// Qt's `QSlider`, in these steps.
    Qt(QtSteps),
    /// WinUI's `Slider`, in this single step.
    WinUi(f64),
    /// AppKit's `NSSlider`, egui's own in what was not measured.
    AppKit,
    /// GTK's `GtkScale`, in this single step and this page step.
    Gtk((f64, f64)),
    /// egui's own, where the theme states no rule.
    Own,
}

impl Model {
    /// The model the theme installed in `ui` states, in the application's steps, else the
    /// toolkit's own ([`QT_SINGLE_STEP`], [`QT_PAGE_STEP`], [`WIN_UI_SMALL_CHANGE`], [`GTK_STEP`],
    /// [`GTK_PAGE`]).
    fn of(ui: &egui::Ui, single: Option<f64>, page: Option<f64>) -> Self {
        let stated = ThemeAtlas::from_ctx(ui.ctx())
            .and_then(|atlas| atlas.resolved(ui.ctx())?.slider.interaction);
        let usable = |step: Option<f64>| step.filter(|s| s.is_finite() && *s > 0.0);
        match stated {
            Some(SliderInteraction::QSlider) => Self::Qt(QtSteps {
                single: usable(single).unwrap_or(QT_SINGLE_STEP),
                page: usable(page).unwrap_or(QT_PAGE_STEP),
            }),
            Some(SliderInteraction::WinUiSlider) => {
                Self::WinUi(usable(single).unwrap_or(WIN_UI_SMALL_CHANGE))
            }
            Some(SliderInteraction::NsSlider) => Self::AppKit,
            Some(SliderInteraction::GtkScale) => Self::Gtk((
                usable(single).unwrap_or(GTK_STEP),
                usable(page).unwrap_or(GTK_PAGE),
            )),
            _ => Self::Own,
        }
    }
}

/// Whether Tab goes past the sliders of the theme installed in `ui` (`button.takes_tab`).
fn passed_by(ui: &egui::Ui) -> bool {
    ThemeAtlas::from_ctx(ui.ctx())
        .is_some_and(|atlas| atlas.resolved(ui.ctx()).is_some_and(keys::passed_by))
}

impl SliderParts<'_> {
    /// How high the slider is in `ui`.
    fn height(&self, ui: &egui::Ui) -> f32 {
        let sizes = Sizes::of(ui, self.g, self.marks, self.axis);
        sizes.size(self.g.width).y
    }
}

/// `range`'s ends, the lower first.
fn sorted(range: &RangeInclusive<f64>) -> (f64, f64) {
    (
        range.start().min(*range.end()),
        range.start().max(*range.end()),
    )
}

/// `v` inside `range`, whichever way round it is; `NaN` is its start.
fn clamp_to(v: f64, range: &RangeInclusive<f64>) -> f64 {
    let (lo, hi) = sorted(range);
    if v.is_nan() { lo } else { v.max(lo).min(hi) }
}

/// Where along `range` the value sits, from `0.0` at its start to `1.0` at its end; `0.0`
/// where the range is empty or not finite.
#[allow(
    clippy::manual_clamp,
    reason = "f64::clamp is not used on theme or input values: `max` then `min`, as the connector's `convert`"
)]
fn fraction(v: f64, range: &RangeInclusive<f64>) -> f32 {
    let (start, end) = (*range.start(), *range.end());
    let span = end - start;
    if !span.is_finite() || span == 0.0 {
        return 0.0;
    }
    let t = (clamp_to(v, range) - start) / span;
    f32::from_f64(t.max(0.0).min(1.0))
}

/// The value at `t` along `range`, `t` from `0.0` to `1.0`.
fn value_at(t: f32, range: &RangeInclusive<f64>) -> f64 {
    let (start, end) = (*range.start(), *range.end());
    clamp_to(start + f64::from(t) * (end - start), range)
}

fn slider_ui(
    ui: &mut egui::Ui,
    value: &mut f64,
    range: &RangeInclusive<f64>,
    label: Option<&str>,
    p: &SliderParts<'_>,
) -> egui::Response {
    let old = *value;
    *value = clamp_to(*value, range);
    let sizes = Sizes::of(ui, p.g, p.marks, p.axis);
    let sense = if keys::no_stop(ui, ui.next_auto_id(), passed_by(ui)) {
        egui::Sense::DRAG
    } else {
        egui::Sense::drag()
    };
    let mut response = ui.allocate_response(sizes.size(p.g.width), sense);
    let rect = response.rect;
    let knob_radius = 0.5 * sizes.thumb;
    let track = Track::new(rect, &sizes, range, rtl(ui));

    let across = p.axis.across(sizes.rail(rect)).center();
    let knob = Grip {
        centre: p.axis.pos(track.position_of(*value), across),
        radius: knob_radius,
    };
    match p.model {
        Model::Gtk(steps) => {
            *value = gtk::pointer(ui, &response, (&track, knob), *value, steps);
            *value = gtk::keys(ui, &response, &track, *value, steps);
            *value = gtk::wheel(ui, &response, &track, *value, steps.1);
        }
        Model::Qt(steps) => {
            *value = qt_pointer(ui, &response, &track, knob, *value, steps);
            let by = (steps.single, Some(steps.page));
            *value = step_keys(ui, &response, &track, *value, by);
            *value = qt_wheel(ui, &response, &track, *value, steps);
        }
        Model::WinUi(step) => {
            let at = win_ui_pointer(ui, &response, &track, *value);
            *value = step_keys(ui, &response, &track, at, (step, None));
            if *value != at && response.has_focus() {
                // a key that moves the knob shows the ring a press did not (E145)
                native_theme_egui::focus_item_moved(ui.ctx(), response.id, true);
            }
        }
        Model::AppKit | Model::Own => {
            if let Some(pointer) = response.interact_pointer_pos()
                && p.axis.along_of(pointer).is_finite()
            {
                *value = track.value_of(p.axis.along_of(pointer));
            }
            if p.model == Model::AppKit {
                *value = app_kit_keys(ui, &response, &track, *value);
            } else if let Some(stepped) = track.stepped(ui, &response, *value) {
                *value = stepped;
            }
        }
    }
    if let Some(v) = set_value_request(ui, response.id) {
        *value = clamp_to(v, range);
    }
    if *value != old {
        response.mark_changed();
    }

    let enabled = ui.is_enabled();
    let current = *value;
    response.widget_info(|| egui::WidgetInfo::slider(enabled, current, label.unwrap_or_default()));
    declare_slider(ui, response.id, current, sorted(range));

    let rail = sizes.rail(rect);
    let at = track.position_of(current);
    let centre = p.axis.pos(at, p.axis.across(rail).center());
    let span = from_lowest(&track, rail, at);
    let mut parts = Parts::default();
    parts.push("track", rail);
    parts.push("fill", p.axis.rect(span, p.axis.across(rail)));
    parts.push(
        "thumb",
        egui::Rect::from_center_size(centre, egui::Vec2::splat(sizes.thumb)),
    );
    parts.store(ui.ctx(), response.id);
    if ui.is_rect_visible(rect) {
        // under `QSlider` the knob is pressed only while a press holds it (K920, K921), not
        // while the rail or a right press holds the slider, which egui counts as a drag
        let pressed = match p.model {
            Model::Qt(_) => matches!(
                ui.data(|d| d.get_temp::<Held>(response.id.with("qt-held"))),
                Some(Held::Knob(_))
            ),
            Model::Gtk(_) => gtk::holds_knob(ui, response.id),
            Model::WinUi(_) => response.dragged_by(egui::PointerButton::Primary),
            Model::AppKit | Model::Own => response.dragged(),
        };
        let colours = rail_colours(ui, p.sl, p.fade, (response.hovered(), pressed));
        let lines = rail_lines(ui, p.sl, p.fade);
        paint_rail(ui, rail, span, p.axis, colours, lines);
        if let Some(marks) = p.marks {
            let reached = fraction(current, range);
            paint_ticks(ui, p, marks, (rect, rail), &track, |v| {
                fraction(v, range) <= reached
            });
        }
        // under `QSlider` the knob answers to the pointer over its whole square box, its corners
        // outside the drawn circle included, and nowhere outside it (`SliderInteraction::QSlider`,
        // "The hover"; kde-more.md K1113 to K1116); else over its drawn circle
        let grip = Grip {
            centre,
            radius: knob_radius,
        };
        let on_knob = pressed
            || response.hover_pos().is_some_and(|at| match p.model {
                Model::Qt(_) => grip.holds(at),
                _ => at.distance(centre) <= knob_radius,
            });
        let knob = Knob {
            id: response.id,
            slider: rect,
            centre,
            radius: knob_radius,
            own: *ui.style().interact(&response),
            lit: response.hovered(),
            on_knob,
            focused: response.has_focus(),
            pressed,
        };
        paint_handle(ui, p, &knob);
    }
    response
}

/// The colours of a slider's rail and trailing fill for this pass of `ui`, the pointer on it and
/// it dragged or not (`hovered`, `pressed`): the theme's at the state, egui's own where it
/// states none (`slider_core.rs`, `paint_rail`, `paint_fill`: the
/// rail in `inactive.bg_fill`, the fill in `selection.bg_fill` where `slider_trailing_fill`
/// is on; a faded slider's read before the fade), faded as one where the slider is: the rail
/// over the ground, the fill over the rail.
fn rail_colours(
    ui: &egui::Ui,
    sl: &Look,
    fade: Option<Fade>,
    (hovered, pressed): (bool, bool),
) -> (egui::Color32, Option<egui::Color32>) {
    let (mut track, mut fill) = rail_fills(ui, sl, fade);
    for (_, stated) in [(hovered, sl.hover), (pressed, sl.pressed)]
        .into_iter()
        .filter(|(shown, _)| *shown && ui.is_enabled())
    {
        track = stated.track.unwrap_or(track);
        fill = stated.fill.or(fill);
    }
    match fade {
        Some(f) => (
            f.over(f.ground, track),
            fill.map(|fill| f.over(f.ground.blend(track), fill)),
        ),
        None => (track, fill),
    }
}

/// [`rail_colours`] before the fade, with neither the pointer on the slider nor a drag.
fn rail_fills(
    ui: &egui::Ui,
    sl: &Look,
    fade: Option<Fade>,
) -> (egui::Color32, Option<egui::Color32>) {
    let own = fade.map_or(ui.visuals().widgets.inactive, |f| f.before);
    let visuals = ui.visuals();
    let rest_track = sl.track_color.unwrap_or(own.bg_fill);
    let rest_fill = sl.fill_color.or_else(|| {
        visuals
            .slider_trailing_fill
            .then_some(visuals.selection.bg_fill)
    });
    if ui.is_enabled() {
        (rest_track, rest_fill)
    } else {
        (
            sl.disabled_track_color.unwrap_or(rest_track),
            sl.disabled_fill_color.or(rest_fill),
        )
    }
}

/// The lines of a slider's rail and trailing fill for this pass of `ui`: the theme's at the
/// state, none where it states none; faded as one where the slider is, each over what it lies
/// on before the fade: the rail's line over the rail, the fill's over the fill.
fn rail_lines(
    ui: &egui::Ui,
    sl: &Look,
    fade: Option<Fade>,
) -> (Option<GrooveLine>, Option<GrooveLine>) {
    let (track_line, fill_line) = if ui.is_enabled() {
        (sl.track_line, sl.fill_line)
    } else {
        (
            sl.disabled_track_line.unwrap_or(sl.track_line),
            sl.disabled_fill_line.unwrap_or(sl.fill_line),
        )
    };
    let Some(f) = fade else {
        return (track_line, fill_line);
    };
    let faded = |line: Option<GrooveLine>, under: egui::Color32| {
        line.map(|l| GrooveLine {
            line: egui::Stroke::new(l.line.width, f.over(under, l.line.color)),
            ..l
        })
    };
    let (track, fill) = rail_fills(ui, sl, fade);
    let rail = f.ground.blend(track);
    let filled = fill.map_or(rail, |fill| rail.blend(fill));
    (faded(track_line, rail), faded(fill_line, filled))
}

/// Paint the rail `rail` in `track`, and the part of it across `span` in `fill` where there is
/// one, at the slider scope's `widgets.inactive.corner_radius` (egui's own rail radius), each
/// with its line inside its edge where the theme states one, its fill ending under the line
/// where the theme's alignment puts it ([`Outline::paint`]; kde.md B1, B2, kde-more.md K215).
fn paint_rail(
    ui: &egui::Ui,
    rail: egui::Rect,
    span: egui::Rangef,
    axis: Axis,
    (track, fill): (egui::Color32, Option<egui::Color32>),
    (track_line, fill_line): (Option<GrooveLine>, Option<GrooveLine>),
) {
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let painter = ui.painter();
    // no line: the fill under the whole edge, as egui's own rail
    let line = |l: Option<GrooveLine>| {
        l.map_or((egui::Stroke::NONE, (1.0, None)), |l| {
            (l.line, (l.under, l.inset))
        })
    };
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let parts = atlas
        .as_ref()
        .and_then(|atlas| atlas.resolved(ui.ctx()))
        .map(|r| {
            let state = if ui.is_enabled() {
                WidgetState::NONE
            } else {
                WidgetState::DISABLED
            };
            (r.slider.track(state), r.slider.active_track(state))
        })
        .unwrap_or_default();
    let (line_of_track, bed) = line(track_line);
    Outline::Box(rail, radius).paint_part(painter, &parts.0, Some(track), line_of_track, bed);
    if let Some(fill) = fill {
        let (line_of_fill, bed) = line(fill_line);
        let filled = axis.rect(span, axis.across(rail));
        Outline::Box(filled, radius).paint_part(painter, &parts.1, Some(fill), line_of_fill, bed);
    }
}

/// The stretch along `rail` from its lowest value's end (the left or, from right to left, the
/// right, a vertical slider's bottom) to `at`.
fn from_lowest(track: &Track, rail: egui::Rect, at: f32) -> egui::Rangef {
    let along = track.axis.along(rail);
    if track.turned {
        egui::Rangef::new(at, along.max)
    } else {
        egui::Rangef::new(along.min, at)
    }
}

/// The rows (a vertical slider's columns) a mark whose first and last logical row at scale 1
/// are `u0` and `u1`, from the window's origin, is laid on below scale 1 where the theme lays
/// lines as Qt's raster does: floor(s × u0) to floor(s × u1), cut to the slider's device pixels
/// across its axis, `span` (kde-more.md K428, probe F4: each mark one `drawLine`, its rows so
/// away from the groove in every reading, cut to the slider's span); in logical pixels, `None`
/// where the cut leaves none.
fn qt_mark_rows(
    (u0, u1): (f32, f32),
    span: (f64, f64),
    pixels_per_point: f32,
) -> Option<egui::Rangef> {
    let s = native_theme_egui::pixels::device_scale(pixels_per_point);
    let first = (s * f64::from(u0)).floor().max(span.0);
    let past = ((s * f64::from(u1)).floor() + 1.0).min(span.1);
    (first < past).then(|| egui::Rangef::new((first / s) as f32, (past / s) as f32))
}

/// Paint a mark on `marks`' side or sides of `rail` for each value of `p.ticks` with a place on
/// it, at the knob's centre for the value along `track`: [`Slider::ticks`]' rule, a mark
/// `passed` in the passed fill. Below scale 1, where the theme states `layout.raster_rule`
/// `QtRaster`, its ends across the rail are Qt's, cut to the slider's `rect` ([`qt_mark_rows`]).
fn paint_ticks(
    ui: &egui::Ui,
    p: &SliderParts<'_>,
    (side, t): (TickSide, TickGeometry),
    (rect, rail): (egui::Rect, egui::Rect),
    track: &Track,
    passed: impl Fn(f64) -> bool,
) {
    use egui::emath::GuiRounding as _;
    let enabled = ui.is_enabled();
    let ppp = ui.pixels_per_point();
    let sl = p.sl;
    let painter = ui.painter();
    let ctx = ui.ctx();
    let qt = ppp < 1.0
        && ThemeAtlas::from_ctx(ctx)
            .as_ref()
            .and_then(|atlas| atlas.resolved(ctx))
            .is_some_and(|r| r.layout.raster_rule == Some(RasterRule::QtRaster));
    let span = qt
        .then(|| native_theme_egui::pixels::DeviceBox::of_widget(rect, ppp))
        .flatten()
        .map(|device| match p.axis {
            Axis::Horizontal => device.y,
            Axis::Vertical => device.x,
        });
    let unrounded = p.axis.across(rail);
    // Qt's rows where they are laid so, else those `rounded` gives
    let laid = |(u0, u1): (f32, f32), rounded: egui::Rangef| match span {
        Some(span) => qt_mark_rows((u0, u1), span, ppp),
        None => Some(rounded),
    };
    for v in p.ticks.inside(&track.range) {
        let colour = match (enabled, passed(v)) {
            (true, false) => sl.tick_color,
            (true, true) => sl.tick_passed_color,
            (false, false) => sl.disabled_tick_color,
            (false, true) => sl.disabled_tick_passed_color,
        };
        let Some(colour) = colour else { continue };
        let colour = p.fade.map_or(colour, |f| f.over(f.ground, colour));
        let along = egui::Rangef::new(
            track.position_of(v) - 0.5 * t.width,
            track.position_of(v) + 0.5 * t.width,
        );
        // from the rows the groove is painted on, each mark on whole pixels: epaint rounds the
        // groove's edges to the nearest pixel, and a mark laid from its unrounded edge took one
        // row more or one less
        let across = p.axis.across(rail.round_to_pixels(ppp));
        let whole = |y: egui::Rangef| {
            egui::Rangef::new(y.min.round_to_pixels(ppp), y.max.round_to_pixels(ppp))
        };
        if side.above() {
            let end = across.min - t.near;
            let y = whole(egui::Rangef::new(end - t.before(side), end));
            let qt_end = unrounded.min - t.near;
            if let Some(y) = laid((qt_end - t.before(side), qt_end - 1.0), y) {
                painter.rect_filled(p.axis.rect(along, y), 0.0, colour);
            }
        }
        if side.below() {
            let start = across.max + t.near;
            let y = whole(egui::Rangef::new(start, start + t.length));
            let qt_start = unrounded.max + t.near;
            if let Some(y) = laid((qt_start, qt_start + t.length - 1.0), y) {
                painter.rect_filled(p.axis.rect(along, y), 0.0, colour);
            }
        }
    }
}

/// One knob of a slider in one pass.
struct Knob {
    /// What its fades are kept under.
    id: egui::Id,
    /// The slider it is a knob of.
    slider: egui::Rect,
    centre: egui::Pos2,
    radius: f32,
    /// The visuals egui would draw the knob in: its fill and outline where the theme states
    /// none.
    own: egui::style::WidgetVisuals,
    /// The slider lights this knob: the hovered fill, where stated.
    lit: bool,
    /// The pointer on the knob, or the knob dragged: the hovered outline, where stated.
    on_knob: bool,
    focused: bool,
    /// The knob dragged.
    pressed: bool,
}

impl Knob {
    /// The state `slider.thumb` is asked at for the knob's own layers: disabled, else under
    /// the pointer, dragged and focused as the knob is.
    fn state(&self, enabled: bool) -> WidgetState {
        if !enabled {
            return WidgetState::DISABLED;
        }
        let mut state = WidgetState::NONE;
        if self.on_knob {
            state |= WidgetState::HOVER;
        }
        if self.pressed {
            state |= WidgetState::PRESSED;
        }
        if self.focused {
            state |= WidgetState::FOCUSED;
        }
        state
    }
}

/// Paint `knob`: [`Slider`]'s rule, its disc and outline faded as one over the ground where
/// the slider is; the focus ring goes round it where `slider.thumb` states a ring of its own, else
/// round the whole slider; the one `slider.container` states goes round the whole slider, whatever
/// the knob's.
fn paint_handle(ui: &egui::Ui, p: &SliderParts<'_>, knob: &Knob) {
    let (sl, g, fade) = (p.sl, p.g, p.fade);
    let place =
        egui::Rect::from_center_size(knob.centre, egui::Vec2::splat(knob.radius + knob.radius));
    let enabled = ui.is_enabled();
    let rest_thumb = sl.thumb_color.unwrap_or(match fade {
        Some(f) => f.before.bg_fill,
        None => knob.own.bg_fill,
    });
    let thumb = if enabled {
        match sl.thumb_hover_color {
            Some(hover) if knob.lit => hover,
            _ => rest_thumb,
        }
    } else {
        sl.disabled_thumb_color.unwrap_or(rest_thumb)
    };
    let state = knob.state(enabled);
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    // E8: the knob's own line where the theme states its width (0: none), a state's where a rule
    // states one for it, the press's over the hover's, that over the focus's; else egui's, as
    // without it, at rest's width in every state, as the crate's other marks (the class doc)
    let own_width = ui.visuals().widgets.inactive.fg_stroke.width;
    let ruled = |state: WidgetState| {
        let r = resolved?;
        [
            (WidgetState::DISABLED, sl.thumb_border_color),
            (WidgetState::PRESSED, sl.thumb_pressed_border_color),
            (WidgetState::HOVER, sl.thumb_hover_border_color),
            (WidgetState::FOCUSED, sl.thumb_focus_border_color),
        ]
        .into_iter()
        .filter(|(flag, _)| state.contains(*flag))
        .find_map(|(flag, colour)| {
            let part = r.slider.thumb(flag);
            let states = part.from_state.contains(PartStated::STROKE);
            let width = stroke_width_of(&part).filter(|w| states && w.is_finite())?;
            Some((width, colour))
        })
    };
    let line = |state: WidgetState| ruled(state).or(g.outline.map(|width| (width, None)));
    let outline = |state: WidgetState| match line(state) {
        None => egui::Stroke::new(own_width, knob.own.fg_stroke.color),
        Some((width, colour)) => colour
            .or(sl.thumb_border_color) // a disabled knob's too
            .filter(|_| width > 0.0)
            .map_or(egui::Stroke::NONE, |c| egui::Stroke::new(width, c)),
    };
    let lined = line(state).is_some();
    if knob.focused {
        let ringed =
            resolved.is_some_and(|r| part_rings::states_focus(|state| r.slider.thumb(state)));
        let (rect, round) = if ringed {
            let round = to_corner_radius(egui::CornerRadius::ZERO, knob.radius);
            (place, round)
        } else {
            (knob.slider, p.ring)
        };
        register_focus_shape(ui.ctx(), knob.id, rect, round);
        register_focus_container(ui.ctx(), knob.id, knob.slider, ui.clip_rect());
    }
    let part = resolved.map(|r| r.slider.thumb(state));
    let (thumb, mut outline) = match resolved.zip(part.as_ref()) {
        Some((r, part)) => {
            let rest = r.slider.thumb(WidgetState::NONE);
            let look = |state| (thumb, outline(state));
            motion::shown(ui.ctx(), (knob.id, None), r, (&rest, part), state, look).0
        }
        None => (thumb, outline(state)),
    };
    // Where the knob's fill ends under its outline, which lies inside it: at the inner edge of
    // egui's own.
    let end = match part.as_ref().filter(|_| lined) {
        Some(part) => under_line(part),
        None => 1.0,
    };
    // Faded as one: the knob and its outline over the ground, where most of the knob lies
    // (the class doc), the outline over as much of the fill as lies under it; a stated outline
    // from its own colour, egui's from the `Disabled` cell's.
    let whole = thumb;
    let thumb = match fade {
        Some(f) => {
            let under = f.ground.blend(thumb.gamma_multiply(1.0 - end));
            if !lined {
                outline.color = f.over(under, f.before.fg_stroke.color);
            } else if !outline.is_empty() {
                outline.color = f.over(under, outline.color);
            }
            f.over(f.ground, thumb)
        }
        None => thumb,
    };
    // the knob's own layers in its state (the 0.8.3 spec, E10): the outer ones under it, the
    // inner ones over it, nothing lying over a knob; faded as the knob is
    let drawn = layers::Drawn::round(place, thumb, outline)
        .filled_to(end, part.as_ref().and_then(crate::indicator::line_inset))
        .faded(fade.map(|f| f.alpha));
    if let Some(part) = &part {
        layers::paint_outer(ui, part, drawn);
    }
    let circle = Outline::Circle(knob.centre, knob.radius);
    match &part {
        Some(part) => circle.paint_part(ui.painter(), part, Some(thumb), outline, (end, None)),
        None => circle.paint(ui.painter(), Some(thumb), outline, end),
    }
    if let Some(part) = &part {
        layers::paint_inner(ui, part, drawn);
    }
    if let Some(r) = resolved {
        // on the handle before its fade, which the dot then takes with it; on a handle that takes
        // none, by itself
        let shown = |color| {
            fade.map_or(color, |f| {
                let handle = f.ground.blend(whole);
                let ground = if f.own.holds(whole) { handle } else { f.ground };
                crate::fade::faded(ground, handle.blend(color), f.alpha)
            })
        };
        paint_dot(ui, (r, state), knob.centre, shown);
    }
}

/// The dot `slider.thumb_dot` states in the middle of a handle at `centre`, over it: round, or
/// with the corners it states, of its stated size (a width alone is its height too); none where
/// it states no fill or no size. Its colour as `shown` gives it, in a slider faded as one mixed
/// with the handle and the ground, or as stated where it is a disabled dot's own.
fn paint_dot(
    ui: &egui::Ui,
    (r, state): (&NtResolvedTheme, WidgetState),
    centre: egui::Pos2,
    shown: impl Fn(egui::Color32) -> egui::Color32,
) {
    let mut dot = r.slider.thumb_dot(state);
    let own = small_parts::own(state, |q| r.slider.thumb_dot(q));
    let [width, height] = small_parts::size(&dot);
    let (Some(width), Some(fill)) = (width.or(height), small_parts::fill(&dot)) else {
        return;
    };
    let painter = ui.painter();
    // its fill alone is its look
    dot.stated = dot.stated.difference(PartStated::STROKE);
    if dot.stated.contains(PartStated::CORNERS) {
        let size = egui::vec2(width, height.unwrap_or(width));
        let rect = egui::Rect::from_center_size(centre, size);
        painter.extend(small_parts::shapes_shown(painter, rect, &dot, own, shown));
    } else {
        let fill = if own.fill { fill } else { shown(fill) };
        let disc = Outline::Circle(centre, 0.5 * width);
        match disc.part_shape(painter, &dot, Some(fill), egui::Stroke::NONE) {
            Some(graded) => painter.add(graded),
            None => painter.circle_filled(centre, 0.5 * width, fill),
        };
    }
}

/// One of a range slider's two handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handle {
    Low,
    High,
}

/// A slider over a linear range, horizontal or ([`Self::vertical`]) upright, with two knobs, the low and the high end of a
/// range of values: [`Slider`]'s rail, knobs and tick marks, the fill between the knobs.
///
/// * Both knobs read `slider.thumb` as [`Slider`]'s knob does, each in its own state: the
///   knob a press on the rail would grab is lit while the pointer is on the slider (the hovered
///   fill), the knob under the pointer takes the hovered outline, the one dragged the pressed
///   one, else the hovered, the knob with the focus the focused one.
/// * The rail between the knobs is `slider.active_track(NONE)`'s fill; the rest is the rail's.
/// * A press grabs the knob nearer the pointer, once per gesture, so a knob dragged into the
///   other does not hand the pointer over to it; where they stand together, the side of the
///   pointer decides. The knobs never cross and stay [`Self::min_separation`] apart, never
///   outside the range.
/// * Each knob is a focus stop of its own, so Tab, where the theme does not have it go past
///   (`button.takes_tab`), and a screen reader reach both: while one
///   is focused, the arrow keys along the rail move it one point per press; AccessKit's
///   `Increment`, `Decrement` and `SetValue` act on each knob's node, a `Slider` named after
///   the label and "low" or "high", as egui's own.
/// * [`Self::ticks`]' marks are [`Slider::ticks`]', the passed ones those from the low value
///   to the high one.
/// * Disabled, each part is dimmed once: in the colour the theme gives it disabled where that is
///   another than at rest, with no fade over it, the knobs' line from `slider.thumb(DISABLED)`
///   and the label from `colors.disabled_text`; else by the fade.
///
/// With no atlas installed, or a slider size that is not finite, it adds `egui::RangeSlider`
/// without its value fields and without tick marks.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct RangeSlider<'a> {
    low: &'a mut f64,
    high: &'a mut f64,
    range: RangeInclusive<f64>,
    label: Option<egui::WidgetText>,
    enabled: bool,
    backdrop: Option<egui::Color32>,
    min_separation: f64,
    ticks: Ticks,
    axis: Axis,
}

impl<'a> RangeSlider<'a> {
    /// A range slider showing, and setting, `low` and `high` within `range`.
    pub fn new(low: &'a mut f64, high: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            low,
            high,
            range,
            label: None,
            enabled: true,
            backdrop: None,
            min_separation: 0.0,
            ticks: Ticks::default(),
            axis: Axis::Horizontal,
        }
    }

    /// An upright range slider ([`Slider::vertical`]): the low knob below the high one.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// The text after the rail, which also names the slider and its knobs for assistive
    /// technology.
    pub fn label(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// `false` shows the platform's disabled slider ([`Slider::enabled`]).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour under the slider, which a disabled one is faded over as one widget; defaults
    /// to `colors.window.background` when omitted.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// The least difference between the high and the low value, in values, not points; a
    /// negative or not finite one is 0.
    pub fn min_separation(mut self, min_separation: f64) -> Self {
        self.min_separation = if min_separation.is_finite() {
            min_separation.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// A tick mark at each of `values` on `side` of the rail ([`Slider::ticks`]); the passed
    /// ones are those from the low value to the high one.
    pub fn ticks(mut self, values: impl IntoIterator<Item = f64>, side: TickSide) -> Self {
        self.ticks = Ticks::new(values, side);
        self
    }
}

impl egui::Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let width = ui.spacing().slider_width;
        let RangeSlider {
            low,
            high,
            range,
            label,
            enabled,
            backdrop,
            min_separation,
            ticks,
            axis,
        } = self;
        let under = crate::fade::outer_fade(ui);
        let as_one = (!enabled && ui.is_enabled()) || under.is_some();
        let Some((geometry, sl, tg, ground)) = paint_of(ui, width, as_one, backdrop, axis) else {
            let mut slider = egui::RangeSlider::new(low, high, range)
                .show_value(false)
                .min_separation(min_separation);
            if axis == Axis::Vertical {
                slider = slider.vertical();
            }
            if let Some(label) = label {
                slider = slider.text(label);
            }
            return ui.add_enabled(enabled, slider);
        };
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let off = atlas
            .as_ref()
            .and_then(|atlas| atlas.resolved(ui.ctx()))
            .filter(|_| !enabled || !ui.is_enabled());
        let own = off.map(|r| sl.own_disabled(r)).unwrap_or_default();
        let ink = off
            .map(disabled_text_color)
            .filter(|ink| off.and_then(reads::body_text) != Some(*ink));
        let sl = Look {
            thumb_border_color: own.thumb_line.or(sl.thumb_border_color),
            ..sl
        };
        let ring = ui.visuals().widgets.active.corner_radius;
        show_scoped(ui, enabled, ground, under, |ui, fade| {
            let marks = ticks.drawn(&range, tg, &sl, ui.is_enabled());
            let parts = SliderParts {
                ring,
                g: geometry,
                sl: &sl,
                fade: fade.map(|fade| Fade { own, ..fade }),
                ticks: &ticks,
                marks,
                axis,
                // Qt, WinUI and AppKit have no slider of two knobs: no rule reaches it
                model: Model::Own,
            };
            labelled(ui, (label, ink), parts.height(ui), |ui, text| {
                let ends = Ends {
                    low,
                    high,
                    separation: min_separation,
                    bounds: sorted(&range),
                };
                range_ui(ui, ends, &range, text, &parts)
            })
        })
    }
}

/// A range slider's two values, their least separation and the range's ends, the lower first.
struct Ends<'a> {
    low: &'a mut f64,
    high: &'a mut f64,
    separation: f64,
    bounds: (f64, f64),
}

impl Ends<'_> {
    /// What `handle` may be set to: from the range's lower end to the high value less the
    /// separation, or from the low value plus it to the range's upper end, never outside the
    /// range (egui's `RangeSlider::bounds`).
    fn bounds_of(&self, handle: Handle) -> (f64, f64) {
        let (lo, hi) = self.bounds;
        match handle {
            Handle::Low => (lo, (*self.high - self.separation).max(lo).min(hi)),
            Handle::High => ((*self.low + self.separation).max(lo).min(hi), hi),
        }
    }

    /// Set `handle` to `value`, kept on its side of the other; `NaN` is its lowest.
    fn set(&mut self, handle: Handle, value: f64) {
        let (min, max) = self.bounds_of(handle);
        let value = if value.is_nan() {
            min
        } else {
            value.max(min).min(max)
        };
        match handle {
            Handle::Low => *self.low = value,
            Handle::High => *self.high = value,
        }
    }

    fn get(&self, handle: Handle) -> f64 {
        match handle {
            Handle::Low => *self.low,
            Handle::High => *self.high,
        }
    }
}

/// The handle a press at `x` would grab: the nearer, and where both are as near, the one on
/// the pointer's side, compared as values (egui's `nearer_handle`).
fn nearer(track: &Track, x: f32, low: f64, high: f64) -> Handle {
    let to_low = (x - track.position_of(low)).abs();
    let to_high = (x - track.position_of(high)).abs();
    if to_low < to_high {
        Handle::Low
    } else if to_high < to_low || track.value_of(x) >= low {
        Handle::High
    } else {
        Handle::Low
    }
}

fn range_ui(
    ui: &mut egui::Ui,
    mut ends: Ends<'_>,
    range: &RangeInclusive<f64>,
    label: Option<&str>,
    p: &SliderParts<'_>,
) -> egui::Response {
    let old = (*ends.low, *ends.high);
    // the caller's values pulled into the range and in order, as egui's do
    ends.set(Handle::Low, *ends.low);
    ends.set(Handle::High, *ends.high);
    let sizes = Sizes::of(ui, p.g, p.marks, p.axis);
    // a drag, not a focus stop: the knobs are (egui's `Sense::DRAG`, as its range slider)
    let mut response = ui.allocate_response(sizes.size(p.g.width), egui::Sense::DRAG);
    let rect = response.rect;
    let knob_radius = 0.5 * sizes.thumb;
    let track = Track::new(rect, &sizes, range, rtl(ui));
    let rail = sizes.rail(rect);
    let row = p.axis.across(rail).center();

    if let Some(pointer) = response.interact_pointer_pos()
        && p.axis.along_of(pointer).is_finite()
    {
        let x = p.axis.along_of(pointer);
        // decided once per gesture
        let remembered = ui.data(|d| d.get_temp::<Handle>(response.id));
        let grabbed = match remembered {
            Some(grabbed) if !response.drag_started() => grabbed,
            _ => {
                let grabbed = nearer(&track, x, *ends.low, *ends.high);
                ui.data_mut(|d| d.insert_temp(response.id, grabbed));
                grabbed
            }
        };
        ends.set(grabbed, track.value_of(x));
    }
    if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<Handle>(response.id));
    }

    let knob_rect = |v: f64| {
        egui::Rect::from_center_size(
            p.axis.pos(track.position_of(v), row),
            egui::Vec2::splat(sizes.thumb),
        )
    };
    let past = passed_by(ui);
    let knob = |ui: &egui::Ui, v: f64, name: &str| {
        let id = response.id.with(name);
        let sense = if keys::no_stop(ui, id, past) {
            egui::Sense::hover()
        } else {
            egui::Sense::focusable_noninteractive()
        };
        ui.interact(knob_rect(v), id, sense)
    };
    let low_response = knob(ui, *ends.low, "low");
    let high_response = knob(ui, *ends.high, "high");
    for (handle, handle_response) in [(Handle::Low, &low_response), (Handle::High, &high_response)]
    {
        if let Some(stepped) = track.stepped(ui, handle_response, ends.get(handle)) {
            ends.set(handle, stepped);
        }
        if let Some(v) = set_value_request(ui, handle_response.id) {
            ends.set(handle, v);
        }
    }
    if (*ends.low, *ends.high) != old {
        response.mark_changed();
    }

    let enabled = ui.is_enabled();
    let name = label.unwrap_or_default();
    response.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Slider, enabled, name));
    for (handle, handle_response, end) in [
        (Handle::Low, &low_response, "low"),
        (Handle::High, &high_response, "high"),
    ] {
        let value = ends.get(handle);
        let text = if name.is_empty() {
            end.to_owned()
        } else {
            format!("{name} {end}")
        };
        handle_response.widget_info(|| egui::WidgetInfo::slider(enabled, value, &text));
        declare_slider(ui, handle_response.id, value, ends.bounds_of(handle));
    }

    let (low, high) = (*ends.low, *ends.high);
    let (low_x, high_x) = (track.position_of(low), track.position_of(high));
    let span = egui::Rangef::new(low_x.min(high_x), low_x.max(high_x));
    let centre = |x: f32| p.axis.pos(x, row);
    let mut parts = Parts::default();
    parts.push("track", rail);
    parts.push("fill", p.axis.rect(span, p.axis.across(rail)));
    parts.push("thumb_low", knob_rect(low));
    parts.push("thumb_high", knob_rect(high));
    parts.store(ui.ctx(), response.id);
    if ui.is_rect_visible(rect) {
        let held = response.is_pointer_button_down_on();
        let colours = rail_colours(ui, p.sl, p.fade, (response.hovered(), held));
        let lines = rail_lines(ui, p.sl, p.fade);
        paint_rail(ui, rail, span, p.axis, colours, lines);
        if let Some(marks) = p.marks {
            let (from, to) = (fraction(low, range), fraction(high, range));
            let (from, to) = (from.min(to), from.max(to));
            paint_ticks(ui, p, marks, (rect, rail), &track, |v| {
                (from..=to).contains(&fraction(v, range))
            });
        }
        let dragged = response
            .is_pointer_button_down_on()
            .then(|| ui.data(|d| d.get_temp::<Handle>(response.id)))
            .flatten();
        let lit = response
            .hover_pos()
            .filter(|_| response.hovered())
            .map(|pos| p.axis.along_of(pos))
            .filter(|x| x.is_finite())
            .map(|x| nearer(&track, x, low, high));
        for (handle, handle_response, x) in [
            (Handle::Low, &low_response, low_x),
            (Handle::High, &high_response, high_x),
        ] {
            let centre = centre(x);
            let focused = handle_response.has_focus();
            let grabbed = dragged == Some(handle);
            let widgets = &ui.visuals().widgets;
            // each knob in its own state, as egui's range slider draws its handles
            let own = if !enabled {
                widgets.noninteractive
            } else if focused || grabbed {
                widgets.active
            } else if lit == Some(handle) {
                widgets.hovered
            } else {
                widgets.inactive
            };
            let knob = Knob {
                id: handle_response.id,
                slider: rect,
                centre,
                radius: knob_radius,
                own,
                lit: lit == Some(handle),
                on_knob: grabbed
                    || response
                        .hover_pos()
                        .is_some_and(|p| p.distance(centre) <= knob_radius),
                focused,
                pressed: grabbed,
            };
            paint_handle(ui, p, &knob);
        }
    }
    response
}
