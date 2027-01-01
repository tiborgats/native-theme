//! iced toolkit connector for native-theme.
//!
//! Gives an iced application the colours, fonts and widget geometry of the
//! platform it runs on (KDE Plasma, GNOME, macOS, Windows), read from the OS
//! at run time, or of one of native-theme's bundled presets, optionally
//! coloured by one of its palettes. Two layers, and an application can stop
//! after the first:
//!
//! 1. **A palette.** [`to_theme`] turns a native-theme
//!    [`ResolvedTheme`](native_theme::ResolvedTheme) into a configured
//!    `iced::Theme` (`Palette` and `Extended` palette), so iced's built-in
//!    widget styles pick up the platform's colours with no further code.
//! 2. **Per-widget style functions.** iced's palette has six colours, so a
//!    widget state it has no slot for (a button's pressed fill, an input's
//!    focus border, a switch's track) is a value iced invents. The `styles`
//!    module (feature `widgets`, on by default) hands each widget the
//!    resolved theme's own value instead.
//!
//! Beside them, widget-metric helpers (`button_padding`, `border_corner_radius`,
//! [`font_size`], …) read the sizing iced takes per widget rather than through
//! its theme, and widgets of the crate draw what iced draws otherwise or not at
//! all (`switch`, `radio`, `focus_ring`, `tab_indicator`, `tab_flares`,
//! `Spinner`).
//!
//! A value the theme may leave unstated, or state in a form iced cannot take,
//! comes back as [`Mapped`]: the value, or the [`Unmapped`] home it lacks.
//!
//! # Quick start
//!
//! Resolve the OS theme, or the platform's preset where it cannot be read, in
//! the scheme, text scale and other accessibility preferences the OS is in:
//!
//! ```rust,no_run
//! use native_theme_iced::font_size;
//! use native_theme_iced::native_theme::Theme;
//!
//! # fn f() -> Result<(), Box<dyn std::error::Error>> {
//! let resolved = Theme::from_system_or_default().resolve_current();
//! let theme = native_theme_iced::to_theme(&resolved)?;
//! // The body size, already scaled by the OS text-scaling factor:
//! let body = font_size(&resolved);
//! # Ok(())
//! # }
//! ```
//!
//! iced draws a text given no size at its own default, whatever the theme, so
//! each text takes its size from the resolved theme.
//!
//! The crate's README covers the rest: a whole application, the style
//! functions and `iced_aw`'s, the widget metrics and minimum sizes, fonts and
//! kerning, the features, accessibility and text scaling, what iced cannot
//! take, the runtime theme change, and custom, role and animated icons.
//!
//! # Spec citations
//!
//! A `spec §N` in these docs cites section N of the 0.8.0 design specification,
//! [`docs/archive/v0.8.0-spec.md`](https://github.com/tiborgats/native-theme/blob/main/docs/archive/v0.8.0-spec.md)
//! in the repository, which the published crate does not include; its section 10 holds the
//! connector rules (`spec §10, rule 0` and the others). A citation of another document
//! names it.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

#[cfg(test)]
mod compat;
#[cfg(all(test, feature = "iced_aw"))]
mod contract;
pub(crate) mod extended;
#[cfg(feature = "widgets")]
mod fade;
// The freedesktop icon-theme fixture the tests run in a child process.
#[cfg(all(test, target_os = "linux", feature = "system-icons"))]
use native_theme_test_fixtures as icon_fixture;
#[cfg(feature = "widgets")]
mod focus_ring;
#[cfg(feature = "system-fonts")]
mod font_database;
pub mod icons;
mod mapping;
#[cfg(feature = "widgets")]
mod opacity;
#[cfg(feature = "widgets")]
mod paint;
#[cfg(feature = "widgets")]
mod scale;
#[cfg(feature = "widgets")]
mod shadow;
#[cfg(feature = "spinner")]
pub mod spinner;
#[cfg(feature = "widgets")]
mod switch_thumb;
#[cfg(feature = "widgets")]
mod switch_track;
#[cfg(feature = "widgets")]
mod tab_flares;
#[cfg(feature = "widgets")]
mod tab_indicator;
mod toolkit;
#[cfg(feature = "widgets")]
mod undrawn;
#[cfg(feature = "watch")]
mod watch;
#[cfg(feature = "widgets")]
pub mod widgets;

pub use mapping::*;

#[cfg(feature = "spinner")]
pub use spinner::Spinner;
#[cfg(feature = "watch")]
pub use watch::theme_changes;
#[cfg(feature = "widgets")]
pub use widgets::{
    window_scale, window_scale_at, window_scale_changes, window_scale_ruled, window_scale_ruled_at,
};

// The source crate, re-exported as the egui connector does, so an
// application reaches the rest of native-theme's API
// (`native_theme_iced::native_theme::detect::invalidate_caches()`) without a
// dependency of its own: a downstream `Cargo.toml` need not add a second
// one, whose version could drift from the connector's.
pub use native_theme;

// Re-export native-theme types that appear in public signatures.
pub use native_theme::AccessibilityPreferences;
pub use native_theme::icons::{
    AnimatedIcon, IconData, IconProvider, IconRole, IconSet, TransformAnimation,
};
#[cfg(feature = "watch")]
pub use native_theme::watch::ThemeChangeEvent;
pub use native_theme::{Error, Result};

#[cfg(target_os = "linux")]
pub use native_theme::detect::LinuxDesktop;

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// runtime-theme-change block needs feature `watch`, the `iced_aw` block `iced_aw`, the
/// spinner blocks `spinner` and the fonts block `system-fonts`.
#[cfg(all(
    doctest,
    feature = "watch",
    feature = "iced_aw",
    feature = "spinner",
    feature = "system-fonts"
))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

/// The iced theme of a palette and the extended palette's overrides: iced's
/// extended palette generated from `pal`, iced's own derivation from the
/// stated base palette (iced_core 0.14.0 `theme/palette.rs`,
/// `Extended::generate`), with `colors` written over it and
/// `Extended::is_dark` set from `scheme`.
pub(crate) fn theme_from(
    name: &str,
    pal: iced_core::theme::Palette,
    colors: extended::OverrideColors,
    scheme: native_theme::Scheme,
) -> iced_core::theme::Theme {
    iced_core::theme::Theme::custom_with_fn(name.to_string(), pal, move |p| {
        let mut ext = iced_core::theme::palette::Extended::generate(p);
        extended::apply_overrides(&mut ext, &colors);
        ext.is_dark = scheme == native_theme::Scheme::Dark;
        ext
    })
}

/// iced's own text-editor padding: `TextEditor::new` pads 5 on every side
/// (iced_widget 0.14.2 `src/text_editor.rs:152`, `Padding::new(5.0)`), a value
/// the crate keeps in the constructor rather than a constant.
#[cfg(feature = "widgets")]
const TEXT_EDITOR_PADDING: f32 = 5.0;

/// The room either side of an arrow `arrow` wide centred in a column
/// `column` wide; none where the arrow fills it.
#[cfg(feature = "widgets")]
fn arrow_column_margin(column: f32, arrow: f32) -> f32 {
    ((column - arrow) / 2.0).max(0.0)
}

/// A text style's line, where it states one that can be drawn: the line box
/// its text is laid in, in logical pixels, which no multiplier changes
/// (S §3.1, the text line).
pub(crate) fn stated_line(text: &native_theme::TextStyle) -> Option<f32> {
    Some(text.line_height).filter(|line| {
        text.stated.contains(native_theme::TextStated::LINE_HEIGHT)
            && line.is_finite()
            && *line > 0.0
    })
}

/// [`control_line_height()`] of the theme's line height `multiplier`.
pub(crate) fn line_height_from(
    multiplier: f32,
    text_size: f32,
    min_height: f32,
    padding: iced_core::Padding,
) -> iced_core::text::LineHeight {
    line_at_least(text_size * multiplier, min_height, padding)
}

/// The line box `own`, raised to what `min_height` leaves inside
/// `padding`.
pub(crate) fn line_at_least(
    own: f32,
    min_height: f32,
    padding: iced_core::Padding,
) -> iced_core::text::LineHeight {
    let room = min_height - padding.top - padding.bottom;
    iced_core::text::LineHeight::Absolute(iced_core::Pixels(own.max(room)))
}

/// The sizes a [`switch_over()`] is laid out at: the track's width
/// and height, and the thumb's diameter on and off.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SwitchLook {
    pub(crate) track_width: f32,
    pub(crate) track_height: f32,
    pub(crate) thumb_diameter: f32,
    pub(crate) unchecked_thumb_diameter: f32,
}

/// How a switch's thumb slides to its other end, and how the switch
/// answers the keys and the pointer.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SwitchSlide {
    /// The motion to a state, off or on: at rest, hovered and disabled.
    pub(crate) motions: [[Option<fade::Motion>; 2]; 3],
    /// The track's own motions.
    pub(crate) track: switch_track::TrackMotions,
    /// Right to left: off is the right end.
    pub(crate) rtl: bool,
    /// The thumb's distance from the track's end it stands at
    /// (`switch.thumb_inset`), [`switch_parts`]'s own where unstated.
    pub(crate) inset: Option<f32>,
    /// `switch.slide_fill` `BreezeTrack`: while the thumb slides the track
    /// is filled as the unchecked one, the checked fill from its off end to
    /// the thumb's far edge (K190); else it goes to the target state's by
    /// `track`.
    pub(crate) breeze_fill: bool,
    /// `button.interaction` `QAbstractButton`: a press gives the switch the
    /// focus, and Space and Select toggle it at the key's release (K177);
    /// else, as iced's own `toggler`, no key and no focus at a press.
    pub(crate) qt: bool,
    /// `button.interaction` `GtkButton`: a click or a drag to the other half
    /// changes it at the release, the press giving no focus, and Space and
    /// Return toggle it at the key's press (gnome-rows.md GN-89.25,
    /// GN-89.26).
    pub(crate) gtk: bool,
}

/// [`switch_over()`] at `look`'s sizes, its thumb sliding by `slide`,
/// coloured by `styles`, with the focus rings `rings` at `FOCUSED` and at
/// `FOCUS_VISIBLE`.
#[cfg(feature = "widgets")]
pub(crate) fn switch_from<'a, Message, Renderer>(
    (look, slide): (SwitchLook, SwitchSlide),
    styles: SwitchStyles<'a>,
    is_toggled: bool,
    on_toggle: Option<Message>,
    rings: (Option<focus_ring::RingLook>, Option<focus_ring::RingLook>),
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let round = iced_core::border::Radius::new(look.track_height / 2.0);

    // A thumb taller than the track overhangs it above and below, and sits
    // flush with its ends (docs/platform-facts.md §2.21), so the switch is
    // as tall as the taller of the two, and the whole of it, the overhang
    // included, is hovered and pressed.
    iced_core::Element::new(SwitchBox {
        is_toggled,
        on_toggle,
        styles,
        width: look.track_width,
        track_height: look.track_height,
        round,
        diameters: [look.unchecked_thumb_diameter, look.thumb_diameter],
        slide,
        rings,
    })
}

/// The style a [`SwitchBox`] is coloured by: [`styles::toggler_over()`]'s.
#[cfg(feature = "widgets")]
type SwitchStyle<'a> = Box<
    dyn Fn(&iced_core::Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + 'a,
>;

/// The look a [`SwitchBox`] takes, its track's and its thumb's, off or on,
/// while it is held pressed.
#[cfg(feature = "widgets")]
type PressedStyle<'a> = Box<dyn Fn(&iced_core::Theme, bool) -> iced_widget::toggler::Style + 'a>;

/// The looks a [`SwitchBox`] takes.
#[cfg(feature = "widgets")]
pub(crate) struct SwitchStyles<'a> {
    pub(crate) own: SwitchStyle<'a>,
    /// While it shows the keyboard's focus.
    pub(crate) focused: SwitchStyle<'a>,
    /// Under the pointer, for a disabled one.
    pub(crate) pointed: SwitchStyle<'a>,
    /// While a key holds it pressed, the pointer away.
    pub(crate) pressed: PressedStyle<'a>,
    /// While it is held pressed under the pointer.
    pub(crate) pointer_pressed: PressedStyle<'a>,
    /// The shadows round its thumb.
    pub(crate) thumb: switch_thumb::ThumbShadows,
}

/// The switch [`switch_over()`] draws: one widget, as iced's `Toggler` is
/// (`toggler.rs:251-466`), the size of the track and of a thumb that
/// overhangs it, painting the track and then the thumb over it in
/// [`styles::toggler_over()`]'s colours for its status.
#[cfg(feature = "widgets")]
struct SwitchBox<'a, Message> {
    is_toggled: bool,
    on_toggle: Option<Message>,
    styles: SwitchStyles<'a>,
    width: f32,
    track_height: f32,
    /// The track's corner radius where the style states none.
    round: iced_core::border::Radius,
    /// The thumb's diameter off and on.
    diameters: [f32; 2],
    slide: SwitchSlide,
    /// The focus ring round the track at `FOCUSED` and at `FOCUS_VISIBLE`.
    rings: (Option<focus_ring::RingLook>, Option<focus_ring::RingLook>),
}

/// A [`SwitchBox`]'s own state: its focus, and the status of the last
/// frame, which a change of asks for a redraw, as iced's `Toggler` keeps it
/// (`toggler.rs:351-363`).
#[cfg(feature = "widgets")]
struct SwitchState {
    focus: focus_ring::Focus,
    /// Space or Select went down while focused and is not yet released.
    key_held: bool,
    /// A press that began on it is not yet released.
    pointer_held: bool,
    /// That press under `GtkButton`, whose release may change the switch.
    press: Option<SwitchPress>,
    /// With whether the pointer was on it, which a disabled one's status
    /// does not tell.
    last_status: Option<(iced_widget::toggler::Status, bool)>,
    thumb: Option<SwitchThumb>,
    track: Option<switch_track::Track>,
}

/// A press of the pointer on a switch of GTK's.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy)]
struct SwitchPress {
    /// Whether it began on the right half.
    right: bool,
    /// Whether the pointer has been on the other half since, or past the
    /// switch's left or right edge: the half it is let go on then says which
    /// way the switch stands, and no click toggles it.
    dragged: bool,
}

#[cfg(feature = "widgets")]
impl SwitchPress {
    /// The press with the pointer at `at`, over a switch at `bounds`.
    fn moved(self, bounds: iced_core::Rectangle, at: iced_core::Point) -> Self {
        let outside = at.x < bounds.x || at.x > bounds.x + bounds.width;
        Self {
            dragged: self.dragged || outside || Self::on_right(bounds, at) != self.right,
            ..self
        }
    }

    fn on_right(bounds: iced_core::Rectangle, at: iced_core::Point) -> bool {
        at.x >= bounds.center_x()
    }
}

/// Where a switch's thumb is, made at the first frame.
#[cfg(feature = "widgets")]
struct SwitchThumb {
    /// Its way from the off end (0) to the on end (1).
    position: fade::Fade<f32>,
    /// Whether the last frame showed the switch on, and that frame's time.
    shown: (bool, iced_core::time::Instant),
}

#[cfg(feature = "widgets")]
impl<Message> SwitchBox<'_, Message> {
    /// Whether the theme gives it the focus while it is enabled.
    fn takes_focus(&self) -> bool {
        self.slide.qt || self.slide.gtk
    }

    /// Whether `press`, let go with the pointer at `at` over a switch at
    /// `bounds`, changes the switch: dragged, where the half it is let go on
    /// is the other state's, however far above or below; else let go inside
    /// it (gnome-rows.md GN-89.25).
    fn changes(
        &self,
        press: SwitchPress,
        bounds: iced_core::Rectangle,
        at: iced_core::Point,
    ) -> bool {
        if press.dragged {
            let on = SwitchPress::on_right(bounds, at) != self.slide.rtl;
            on != self.is_toggled
        } else {
            bounds.contains(at)
        }
    }

    fn height(&self) -> f32 {
        let [off, on] = self.diameters;
        self.track_height
            .max(if self.is_toggled { on } else { off })
    }

    /// The end the thumb goes to: 0 off, 1 on.
    fn end(&self) -> f32 {
        if self.is_toggled { 1.0 } else { 0.0 }
    }

    /// The frame at `now` of a switch in `status`: the thumb set off towards
    /// its end from where it stands. Whether it moves after it.
    fn slide(
        &self,
        state: &mut SwitchState,
        status: iced_widget::toggler::Status,
        now: iced_core::time::Instant,
    ) -> bool {
        use iced_widget::toggler::Status;
        let [rest, hovered, disabled] = self.slide.motions;
        let [off, on] = match status {
            Status::Active { .. } => rest,
            Status::Hovered { .. } => hovered,
            Status::Disabled { .. } => disabled,
        };
        let motion = if self.is_toggled { on } else { off };
        let thumb = state.thumb.get_or_insert_with(|| SwitchThumb {
            position: fade::Fade::new(self.end(), now),
            shown: (self.is_toggled, now),
        });
        thumb.position.go(self.end(), motion, now);
        thumb.shown = (self.is_toggled, now);
        thumb.position.is_running(now)
    }

    /// What the track of a switch in `state` shows, the pointer `over` it or
    /// not.
    fn face(&self, state: Option<&SwitchState>, over: bool) -> (switch_track::Face, bool) {
        use switch_track::Face;
        let focused = state
            .is_some_and(|state| state.focus.field && state.focus.window && state.focus.by_key);
        let face = if self.on_toggle.is_none() {
            if over {
                Face::DisabledHovered
            } else {
                Face::Disabled
            }
        } else if over && state.is_some_and(|state| state.pointer_held || state.key_held) {
            Face::PressedHovered
        } else if state.is_some_and(|state| state.key_held) {
            Face::Pressed
        } else {
            match (focused, over) {
                (false, false) => Face::Rest,
                (false, true) => Face::Hovered,
                (true, false) => Face::Focused,
                (true, true) => Face::FocusedHovered,
            }
        };
        (face, self.is_toggled)
    }

    /// The look of a switch that shows `face`, off or on.
    fn look(
        &self,
        theme: &iced_core::Theme,
        (face, is_toggled): (switch_track::Face, bool),
    ) -> iced_widget::toggler::Style {
        use iced_widget::toggler::Status;
        use switch_track::Face;
        let styles = &self.styles;
        match face {
            Face::Rest => (styles.own)(theme, Status::Active { is_toggled }),
            Face::Hovered => (styles.own)(theme, Status::Hovered { is_toggled }),
            Face::Focused => (styles.focused)(theme, Status::Active { is_toggled }),
            Face::FocusedHovered => (styles.focused)(theme, Status::Hovered { is_toggled }),
            Face::Pressed => (styles.pressed)(theme, is_toggled),
            Face::PressedHovered => (styles.pointer_pressed)(theme, is_toggled),
            Face::Disabled => (styles.own)(theme, Status::Disabled { is_toggled }),
            Face::DisabledHovered => (styles.pointed)(theme, Status::Disabled { is_toggled }),
        }
    }

    /// Where the thumb stands while it slides, as the last frame showed it;
    /// `None` at its end, and where the switch has been toggled since that
    /// frame, which shows the change at once until a frame takes it. Past its
    /// end where the curve passes it, as a spring does.
    fn sliding(&self, state: &SwitchState) -> Option<f32> {
        let thumb = state.thumb.as_ref()?;
        let (shown, now) = thumb.shown;
        (shown == self.is_toggled && thumb.position.is_running(now))
            .then(|| thumb.position.look(now))
    }

    /// The track of a switch at `bounds` and its thumb, `position` of the
    /// way from the off end to the on end, past an end as far as the track
    /// reaches.
    fn parts(
        &self,
        bounds: iced_core::Rectangle,
        position: f32,
    ) -> (iced_core::Rectangle, iced_core::Rectangle) {
        use fade::Blend as _;
        let [off, on] = self.diameters;
        let rtl = self.slide.rtl;
        let (track, mut from) = switch_parts(bounds, self.track_height, off, rtl);
        let (_, mut to) = switch_parts(bounds, self.track_height, on, !rtl);
        if let Some(inset) = self.slide.inset {
            let right = track.x + track.width - inset;
            from.x = if rtl { right - off } else { track.x + inset };
            to.x = if rtl { track.x + inset } else { right - on };
        }
        let grown = position.clamp(0.0, 1.0);
        let width = from.width.blend(&to.width, grown);
        let first = track.x.min(from.x).min(to.x);
        let last = (track.x + track.width - width).max(from.x).max(to.x);
        let thumb = iced_core::Rectangle {
            x: from.x.blend(&to.x, position).max(first).min(last),
            y: from.y.blend(&to.y, grown),
            width,
            height: from.height.blend(&to.height, grown),
        };
        (track, thumb)
    }

    /// The status under `cursor` in a switch at `bounds`.
    fn status(
        &self,
        bounds: iced_core::Rectangle,
        cursor: iced_core::mouse::Cursor,
    ) -> iced_widget::toggler::Status {
        use iced_widget::toggler::Status;
        let is_toggled = self.is_toggled;
        if self.on_toggle.is_none() {
            Status::Disabled { is_toggled }
        } else if cursor.is_over(bounds) {
            Status::Hovered { is_toggled }
        } else {
            Status::Active { is_toggled }
        }
    }
}

/// The track and the thumb of a switch at `bounds`: the track
/// `track_width` by `track_height`, the thumb `diameter` across, both centred
/// on its axis; the thumb inset by half the difference of the two heights from
/// the track's ends, at the right end where `at_right` (on, or off from right
/// to left), flush with them where it overhangs the track.
#[cfg(feature = "widgets")]
fn switch_parts(
    bounds: iced_core::Rectangle,
    track_height: f32,
    diameter: f32,
    at_right: bool,
) -> (iced_core::Rectangle, iced_core::Rectangle) {
    let track = iced_core::Rectangle {
        x: bounds.x,
        y: bounds.center_y() - track_height / 2.0,
        width: bounds.width,
        height: track_height,
    };
    let end = ((track_height - diameter) / 2.0).max(0.0);
    let thumb = iced_core::Rectangle {
        x: if at_right {
            bounds.x + bounds.width - end - diameter
        } else {
            bounds.x + end
        },
        y: bounds.center_y() - diameter / 2.0,
        width: diameter,
        height: diameter,
    };
    (track, thumb)
}

#[cfg(feature = "widgets")]
impl<Message, Renderer> iced_core::Widget<Message, iced_core::Theme, Renderer>
    for SwitchBox<'_, Message>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> iced_core::widget::tree::Tag {
        iced_core::widget::tree::Tag::of::<SwitchState>()
    }

    fn state(&self) -> iced_core::widget::tree::State {
        iced_core::widget::tree::State::new(SwitchState {
            focus: focus_ring::Focus::default(),
            key_held: false,
            pointer_held: false,
            press: None,
            last_status: None,
            thumb: None,
            track: None,
        })
    }

    fn size(&self) -> iced_core::Size<iced_core::Length> {
        iced_core::Size::new(
            iced_core::Length::Fixed(self.width),
            iced_core::Length::Fixed(self.height()),
        )
    }

    fn operate(
        &mut self,
        tree: &mut iced_core::widget::Tree,
        layout: iced_core::Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        // iced 0.14's own `toggler` takes no focus (iced_widget 0.14.2
        // `src/toggler.rs` reports no focusable).
        if self.on_toggle.is_some()
            && self.takes_focus()
            && let Some(state) = widgets::state_mut::<SwitchState>(tree)
        {
            operation.focusable(None, layout.bounds(), &mut state.focus);
        }
    }

    fn layout(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        _renderer: &Renderer,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        let size = iced_core::Size::new(self.width, self.height());
        iced_core::layout::Node::new(limits.resolve(
            iced_core::Length::Fixed(size.width),
            iced_core::Length::Fixed(size.height),
            size,
        ))
    }

    fn update(
        &mut self,
        tree: &mut iced_core::widget::Tree,
        event: &iced_core::Event,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced_core::Clipboard,
        shell: &mut iced_core::Shell<'_, Message>,
        _viewport: &iced_core::Rectangle,
    ) {
        use iced_core::widget::operation::Focusable as _;
        use iced_core::{Event, keyboard, mouse, touch, window};
        let bounds = layout.bounds();
        let Some(state) = widgets::state_mut::<SwitchState>(tree) else {
            return;
        };
        let before = state.focus;
        let held_before = (state.key_held, state.pointer_held);
        state
            .focus
            .see(event, &[focus_ring::rings_stay(self.rings)], shell);
        // Its focus back with the window's is no keyboard focus: no ring
        // until the next (K949, K1010: Kirigami's `Switch` takes it by
        // `ActiveWindowFocusReason`, `visualFocus` false).
        if let Event::Window(window_event) = event {
            state.focus.window_event(window_event);
        }
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        // A press elsewhere takes the focus even where a widget before this
        // one captured it: iced's `Column` hands every child each event.
        // A theme switched to one that states no interaction leaves no
        // focus, as the switch takes none there.
        if self.on_toggle.is_none() || !self.takes_focus() || (pressed && !cursor.is_over(bounds)) {
            state.focus.unfocus();
        }
        if self.on_toggle.is_none() {
            state.key_held = false;
            state.pointer_held = false;
        }
        // Let go wherever the pointer is, whoever captured the release.
        let let_go = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
        );
        if let_go {
            state.pointer_held = false;
        }
        if self.on_toggle.is_none() || !self.slide.gtk {
            state.press = None;
        }
        // GTK's press whose release never came here, as an overlay opened
        // meanwhile had it, ends at the next one elsewhere.
        if state.press.is_some()
            && ((pressed && !cursor.is_over(bounds))
                || matches!(event, Event::Window(window::Event::Unfocused)))
        {
            state.press = None;
            state.pointer_held = false;
        }
        if let (Some(press), Some(at)) = (&mut state.press, cursor.position()) {
            *press = press.moved(bounds, at);
        }
        if let Some(on_toggle) = &self.on_toggle
            && !shell.is_event_captured()
        {
            match event {
                // GTK's waits for the release, and takes no focus.
                _ if pressed && self.slide.gtk && cursor.is_over(bounds) => {
                    state.pointer_held = true;
                    state.press = cursor.position().map(|at| SwitchPress {
                        right: SwitchPress::on_right(bounds, at),
                        dragged: false,
                    });
                    shell.capture_event();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
                    if state.press.is_some() =>
                {
                    if let (Some(press), Some(at)) = (state.press.take(), cursor.position())
                        && self.changes(press, bounds, at)
                    {
                        shell.publish(on_toggle.clone());
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if self.slide.gtk && state.focus.field && widgets::is_gtk_key(*named) => {
                    if !repeat {
                        shell.publish(on_toggle.clone());
                    }
                    shell.capture_event();
                }
                // A press toggles it, as iced's `Toggler`
                // (`toggler.rs:333-343`), and gives it the focus where the
                // theme states `button.interaction` `QAbstractButton`.
                _ if pressed && cursor.is_over(bounds) => {
                    state.pointer_held = true;
                    if self.slide.qt {
                        state.focus.focus();
                    }
                    shell.publish(on_toggle.clone());
                    shell.capture_event();
                }
                // Space and Select toggle it at their release, as they do a
                // check box (`widgets::is_click_key`); Enter goes on. Where
                // the theme states no `button.interaction`, no key, as
                // iced's `Toggler`.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if self.slide.qt && state.focus.field && widgets::is_click_key(*named) => {
                    if !repeat {
                        state.key_held = true;
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(named),
                    ..
                }) if state.key_held && widgets::is_click_key(*named) => {
                    state.key_held = false;
                    if state.focus.field {
                        shell.publish(on_toggle.clone());
                    }
                    shell.capture_event();
                }
                // Escape while a key holds it pressed lets it go untoggled,
                // as `QAbstractButton` does.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if state.key_held => {
                    state.key_held = false;
                    shell.capture_event();
                }
                _ => {}
            }
        }
        if let_go {
            state.press = None;
        }
        // A switch a key holds pressed that loses the focus, or whose window
        // loses it, is let go untoggled.
        if state.key_held && !(state.focus.field && state.focus.window) {
            state.key_held = false;
        }
        let status = self.status(bounds, cursor);
        let shown = (status, cursor.is_over(bounds));
        (state.focus).come_and_go(event, &[focus_ring::rings_stay(self.rings)], shell);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.last_status = Some(shown);
            let face = self.face(Some(&*state), cursor.is_over(bounds));
            let blends = state
                .track
                .get_or_insert_with(|| switch_track::Track::new(face, *now))
                .go(face, &self.slide.track, *now);
            if self.slide(state, status, *now) || blends {
                shell.request_redraw();
            }
        } else if state.last_status.is_some_and(|last| last != shown)
            || state.focus != before
            || (state.key_held, state.pointer_held) != held_before
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &iced_core::widget::Tree,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _viewport: &iced_core::Rectangle,
        _renderer: &Renderer,
    ) -> iced_core::mouse::Interaction {
        // As the button it replaces (`button.rs`, `mouse_interaction`).
        if self.on_toggle.is_some() && cursor.is_over(layout.bounds()) {
            iced_core::mouse::Interaction::Pointer
        } else {
            iced_core::mouse::Interaction::default()
        }
    }

    /// The track, the thumb over it, and the focus ring round the track.
    fn draw(
        &self,
        tree: &iced_core::widget::Tree,
        renderer: &mut Renderer,
        theme: &iced_core::Theme,
        _style: &iced_core::renderer::Style,
        layout: iced_core::Layout<'_>,
        cursor: iced_core::mouse::Cursor,
        _viewport: &iced_core::Rectangle,
    ) {
        use iced_widget::toggler::Status;
        let bounds = layout.bounds();
        let focus = widgets::state_of::<SwitchState>(tree).map(|state| focus_ring::Focus {
            field: state.focus.field && self.on_toggle.is_some(),
            ..state.focus
        });
        let is_toggled = self.is_toggled;
        let sliding = widgets::state_of::<SwitchState>(tree).and_then(|state| self.sliding(state));
        let (track, thumb) = match sliding {
            Some(position) => self.parts(bounds, position),
            None => self.parts(bounds, self.end()),
        };
        let style = if self.on_toggle.is_none() && cursor.is_over(bounds) {
            &self.styles.pointed
        } else if focus.is_some_and(|focus| focus.field && focus.window && focus.by_key) {
            &self.styles.focused
        } else {
            &self.styles.own
        };
        let state = widgets::state_of::<SwitchState>(tree);
        let shown = self.face(state, cursor.is_over(bounds));
        let look = |is_toggled: bool| self.look(theme, (shown.0, is_toggled));
        let mut t = look(is_toggled);
        if let Some((fill, line, width)) = state
            .and_then(|state| state.track.as_ref())
            .and_then(|track| track.between(shown, |look| self.look(theme, look)))
        {
            t.background = fill;
            t.background_border_color = line;
            t.background_border_width = width;
        }
        // Held, the thumb takes its pressed foreground; else the Active or
        // the Disabled one, as iced's toggler draws one thumb in every
        // enabled status, and its line its own status'.
        let thumb_fill = match shown.0 {
            switch_track::Face::Pressed | switch_track::Face::PressedHovered => t.foreground,
            _ => {
                let status = if self.on_toggle.is_some() {
                    Status::Active { is_toggled }
                } else {
                    Status::Disabled { is_toggled }
                };
                style(theme, status).foreground
            }
        };
        let radius = t.border_radius.unwrap_or(self.round);
        let line = iced_core::Border {
            color: t.background_border_color,
            width: t.background_border_width,
            radius,
        };
        let quad =
            |bounds: iced_core::Rectangle, border: iced_core::Border| iced_core::renderer::Quad {
                bounds,
                border,
                shadow: iced_widget::button::Style::default().shadow,
                snap: iced_widget::button::Style::default().snap,
            };
        let fill = |renderer: &mut Renderer, quad, background: iced_core::Background| {
            let (quad, background) = opacity::faded((quad, background));
            renderer.fill_quad(quad, background);
        };
        if sliding.is_some() && self.slide.breeze_fill {
            // The unchecked fill, over it the checked one from the track's
            // off end to the thumb's far edge, then the line of the state
            // it goes to (kde fact K190, `switch.slide_fill`).
            let bare = iced_core::border::rounded(radius);
            let checked = if self.slide.rtl {
                iced_core::Rectangle {
                    x: thumb.x,
                    width: track.x + track.width - thumb.x,
                    ..track
                }
            } else {
                iced_core::Rectangle {
                    width: thumb.x + thumb.width - track.x,
                    ..track
                }
            };
            fill(renderer, quad(track, bare), look(false).background);
            fill(renderer, quad(checked, bare), look(true).background);
            let clear = iced_core::Color::TRANSPARENT.into();
            fill(renderer, quad(track, line), clear);
        } else {
            fill(renderer, quad(track, line), t.background);
        }
        let thumb_line = iced_core::Border {
            color: t.foreground_border_color,
            width: t.foreground_border_width,
            radius: iced_core::border::Radius::new(thumb.width / 2.0),
        };
        if !self
            .styles
            .thumb
            .paint(renderer, thumb, (thumb_fill, thumb_line), shown)
        {
            fill(
                renderer,
                iced_core::renderer::Quad {
                    bounds: thumb,
                    border: thumb_line,
                    shadow: iced_widget::container::Style::default().shadow,
                    snap: iced_widget::container::Style::default().snap,
                },
                thumb_fill,
            );
        }
        let rounded = |ring: Option<focus_ring::RingLook>| {
            ring.map(|ring| focus_ring::RingLook {
                radius: radius.top_left,
                ..ring
            })
        };
        if let Some(ring) =
            focus.and_then(|focus| focus.shown(rounded(self.rings.0), rounded(self.rings.1)))
        {
            for (quad, background) in [ring.quad(track), ring.inner_quad(track)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
    }
}

/// The sizes and the dot a [`radio()`] draws: the circle's width (iced's
/// own, `Radio::DEFAULT_SIZE`, where `None`), the gap to the label, and the
/// dot's diameter and colour where the theme states a dot size.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RadioLook {
    pub(crate) width: Option<f32>,
    pub(crate) label_gap: f32,
    pub(crate) dot: Option<(f32, iced_core::Color)>,
}

/// [`radio()`] at `look`, styled by `style`.
#[cfg(feature = "widgets")]
pub(crate) fn radio_from<'a, Message, Renderer>(
    look: RadioLook,
    style: impl Fn(&iced_core::Theme, iced_widget::radio::Status) -> iced_widget::radio::Style + 'a,
    radio: iced_widget::Radio<'a, Message, iced_core::Theme, Renderer>,
    is_selected: bool,
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::text::Renderer + 'a,
{
    use iced_widget::container;

    let (radio, width) = match look.width {
        Some(width) => (radio.size(width), width),
        None => (
            radio,
            iced_widget::Radio::<'a, Message, iced_core::Theme, Renderer>::DEFAULT_SIZE,
        ),
    };
    let radio = radio.spacing(look.label_gap);
    let Some((dot, colour)) = look.dot.filter(|(d, _)| d.is_finite() && *d >= 0.0) else {
        return radio.style(style).into();
    };
    let radio = radio.style(move |theme, status| iced_widget::radio::Style {
        dot_color: iced_core::Color::TRANSPARENT,
        ..style(theme, status)
    });
    // Laid out whether selected or not, so the radio keeps its place in the
    // widget tree, and its state, as the selection changes; drawn by the
    // painter, on its device span below scale 1 as every part.
    let mark = paint::look_box(
        dot_look(is_selected.then_some(colour), dot),
        iced_widget::Space::new().width(dot).height(dot),
    );
    let seat = container(mark)
        .width(width)
        .height(iced_core::Length::Fill)
        .align_x(iced_core::alignment::Horizontal::Center)
        .align_y(iced_core::alignment::Vertical::Center);
    iced_widget::Stack::new().push(radio).push(seat).into()
}

/// A [`radio()`]'s dot `dot` wide in `colour`, none where `None`, as the
/// painter draws it.
#[cfg(feature = "widgets")]
pub(crate) fn dot_look(colour: Option<iced_core::Color>, dot: f32) -> paint::Look {
    paint::Look::of_style(
        colour.map(iced_core::Background::Color),
        iced_core::border::rounded(dot / 2.0),
        std::sync::Arc::from([]),
        LineAlign::Inside,
    )
}

/// [`pick_list_handle()`] at `size`, or at the size iced gives
/// `Handle::Arrow` where `None`.
#[cfg(feature = "widgets")]
pub(crate) fn handle_at<Renderer>(
    size: Option<f32>,
) -> iced_widget::pick_list::Handle<Renderer::Font>
where
    Renderer: iced_core::text::Renderer,
{
    iced_widget::pick_list::Handle::Static(iced_widget::pick_list::Icon {
        font: Renderer::ICON_FONT,
        code_point: Renderer::SCROLL_DOWN_ICON,
        size: size.map(iced_core::Pixels),
        line_height: iced_core::text::LineHeight::default(),
        shaping: iced_core::text::Shaping::Basic,
    })
}

/// Lays `content` out at least `min` wide and tall, centred in the room the
/// minimum gives it, and at its own size where that is larger.
///
/// iced's widgets take their extent (`Button::width`, `Button::height`) with
/// no minimum form, so a platform minimum passed there would make the widget
/// exactly that size. This column holds a `min.width`-wide space above a row
/// of a `min.height`-tall space and the content: a column is as wide as its
/// widest child and a row as tall as its tallest, so the pair is the floor,
/// and the content grows past it; a floor of 0 is none.
///
/// [`at_least_axes`] is the one to use: it takes the floor as
/// [`button_content_min_size`] gives it, `None` on an axis the theme states
/// no least size for, where this one needs a number there (0). This one
/// stays for the applications written for 0.8.2.
///
/// Requires the `widgets` feature (on by default).
#[cfg(feature = "widgets")]
#[must_use]
pub fn at_least<'a, Message, Theme, Renderer>(
    content: impl Into<iced_core::Element<'a, Message, Theme, Renderer>>,
    min: iced_core::Size,
) -> iced_core::Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    iced_widget::Column::new()
        .push(iced_widget::Space::new().width(min.width))
        .push(
            iced_widget::Row::new()
                .push(iced_widget::Space::new().height(min.height))
                .push(content)
                .align_y(iced_core::alignment::Vertical::Center),
        )
        .align_x(iced_core::alignment::Horizontal::Center)
        .into()
}

/// Lays `content` out at least `min` wide and tall, `[width, height]`, on
/// each axis that is `Some`, centred in the room the minimum gives it, and
/// at its own size where that is larger; at its own size on an axis that is
/// `None`.
///
/// iced's widgets take their extent (`Button::width`, `Button::height`) with
/// no minimum form, so a platform minimum passed there would make the widget
/// exactly that size. This column holds a space as wide as the least width
/// above a row of a space as tall as the least height and the content: a
/// column is as wide as its widest child and a row as tall as its tallest,
/// so the pair is the floor, and the content grows past it; no space stands
/// on an axis that is `None`. `button(at_least_axes(label, min))`, `min` the
/// [`button_content_min_size`] of the theme, is a button at least
/// `button.body(NONE).min_size` on each axis the theme states one.
///
/// Use it rather than [`at_least`], which takes the floor as an
/// `iced::Size` and so needs a number on an axis with none.
///
/// Requires the `widgets` feature (on by default).
#[cfg(feature = "widgets")]
#[must_use]
pub fn at_least_axes<'a, Message, Theme, Renderer>(
    content: impl Into<iced_core::Element<'a, Message, Theme, Renderer>>,
    min: [Option<f32>; 2],
) -> iced_core::Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let [width, height] = min;
    iced_widget::Column::new()
        .extend(width.map(|width| iced_widget::Space::new().width(width).into()))
        .push(
            iced_widget::Row::new()
                .extend(height.map(|height| iced_widget::Space::new().height(height).into()))
                .push(content)
                .align_y(iced_core::alignment::Vertical::Center),
        )
        .align_x(iced_core::alignment::Horizontal::Center)
        .into()
}

/// [`tab_flares()`] of the flares `look` draws, none where `None`.
#[cfg(feature = "widgets")]
pub(crate) fn tab_flares_with<'a, Message, Renderer>(
    look: Option<tab_flares::FlareLook>,
    tabs: impl Into<iced_core::Element<'a, Message, iced_core::Theme, Renderer>>,
    selected: &[usize],
) -> iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let tabs = tabs.into();
    match look {
        Some(look) => tab_flares::TabFlares::new(tabs, look, selected).into(),
        None => tabs,
    }
}

/// [`system_font_family`] of a font of `family`, `weight` and
/// `style`, with the platform's substitute for a missing family asked of
/// `substitute`.
#[cfg(feature = "system-fonts")]
pub(crate) fn family_drawn(
    family: &std::sync::Arc<str>,
    weight: u16,
    style: native_theme::FontStyle,
    substitute: impl FnOnce(&str) -> Option<String>,
) -> std::sync::Arc<str> {
    let face = |name: &str| native_theme::fonts::system_face(name, weight, style);
    face(family)
        .or_else(|| substitute(family).and_then(|substitute| face(&substitute)))
        .map_or_else(|| family.clone(), |face| face.family)
}

/// [`font`] of a font of `family`, `weight` and `style`, drawn at
/// iced's slant `slant`, at iced's normal stretch.
#[cfg(feature = "system-fonts")]
pub(crate) fn font_of(
    family: &std::sync::Arc<str>,
    weight: u16,
    style: native_theme::FontStyle,
    slant: iced_core::font::Style,
) -> iced_core::Font {
    let drawn = family_drawn(
        family,
        weight,
        style,
        native_theme::fonts::substitute_family_cached,
    );
    iced_core::Font {
        family: iced_core::font::Family::Name(leaked_family(&drawn)),
        weight: to_iced_weight(weight),
        style: slant,
        ..iced_core::Font::DEFAULT
    }
}

/// `family` as a `&'static str`: leaked the first time the process asks for
/// it, and the same one every time after.
#[cfg(feature = "system-fonts")]
fn leaked_family(family: &str) -> &'static str {
    static LEAKED: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    let mut leaked = LEAKED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&name) = leaked.get(family) {
        return name;
    }
    let name: &'static str = Box::leak(family.to_owned().into_boxed_str());
    leaked.insert(name);
    name
}

/// Convert a CSS font weight (100-900) to an iced [`Weight`](iced_core::font::Weight) enum.
///
/// Non-standard weights are rounded to the nearest standard value
/// (e.g., 350 -> Normal, 550 -> Semibold).
///
/// The weight goes into an `iced_core::Font` with the theme's family, which
/// the README's *Fonts* section builds. iced 0.14 draws it only where the
/// family has a face at exactly that weight; elsewhere the text falls through
/// to another family, a monospace one on macOS, unless a face is filed for the
/// weight as that section describes.
///
/// # Example
///
/// ```rust
/// use native_theme_iced::native_theme::{Preset, Theme, ThemeContext};
///
/// let resolved = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::dark());
/// let weight = native_theme_iced::to_iced_weight(native_theme_iced::font_weight(&resolved)?);
/// # Ok::<(), native_theme_iced::Unmapped>(())
/// ```
#[must_use]
pub fn to_iced_weight(css_weight: u16) -> iced_core::font::Weight {
    use iced_core::font::Weight;
    match css_weight {
        0..=149 => Weight::Thin,
        150..=249 => Weight::ExtraLight,
        250..=349 => Weight::Light,
        350..=449 => Weight::Normal,
        450..=549 => Weight::Medium,
        550..=649 => Weight::Semibold,
        650..=749 => Weight::Bold,
        750..=849 => Weight::ExtraBold,
        850.. => Weight::Black,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With `advanced-shaping`, a text that sets no shaping of its own is
    /// shaped with the font's kerning: the default is `Shaping::Advanced`,
    /// not `Auto`, which shapes ASCII text without it. The dev-dependencies
    /// do not turn `iced_core`'s feature on, so this is the connector's.
    #[cfg(feature = "advanced-shaping")]
    #[test]
    fn text_is_kerned_by_default() {
        assert_eq!(
            iced_core::text::Shaping::default(),
            iced_core::text::Shaping::Advanced
        );
    }

    /// A family the system has no face of stays as stated where the
    /// platform substitutes none for it, or one the system has no face of
    /// either: iced then draws it in cosmic-text's own fallback.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn system_font_family_keeps_a_family_no_system_has() {
        let family = std::sync::Arc::from("native-theme-no-such-family-7f3c1a");
        let drawn = |substitute: Option<&str>| {
            family_drawn(&family, 400, native_theme::FontStyle::Normal, |_| {
                substitute.map(str::to_owned)
            })
        };
        assert_eq!(drawn(None).as_ref(), "native-theme-no-such-family-7f3c1a");
        assert_eq!(
            drawn(Some("native-theme-no-such-family-9e2b4d")).as_ref(),
            "native-theme-no-such-family-7f3c1a"
        );
    }

    /// `font` carries a text style's family, as
    /// `system_font_family` gives it, its weight and its slant, and
    /// leaks the family's name once: a second call for the family is given
    /// the same `&'static str`.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn font_carries_the_spec_and_leaks_one_name_per_family() -> Mapped<()> {
        use iced_core::font::{Family, Style};
        use native_theme::{FontStyle, WidgetState};
        let name = |font: iced_core::Font| match font.family {
            Family::Name(name) => Some(name),
            _ => None,
        };
        let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
            .resolve(&native_theme::ThemeContext::light());
        let mut spec = r.button.label(WidgetState::NONE);
        spec.style = FontStyle::Italic;
        let built = font(&spec)?;
        assert!(name(built).is_some(), "a named family: {built:?}");
        assert_eq!(name(built), Some(system_font_family(&spec)?.as_ref()));
        assert_eq!(built.weight, to_iced_weight(spec.weight));
        assert_eq!(built.style, Style::Italic);
        assert_eq!(built.stretch, iced_core::Font::DEFAULT.stretch);
        assert!(
            name(built)
                .zip(name(font(&spec)?))
                .is_some_and(|(a, b)| std::ptr::eq(a, b)),
            "the family's name is leaked once"
        );
        let mut bolder = spec.clone();
        bolder.weight = 700;
        bolder.style = FontStyle::Normal;
        if system_font_family(&bolder)? == system_font_family(&spec)? {
            assert!(
                name(built)
                    .zip(name(font(&bolder)?))
                    .is_some_and(|(a, b)| std::ptr::eq(a, b)),
                "another face of the family takes the same name"
            );
        }
        Ok(())
    }

    /// Under kde-breeze an application starts in the body text, Noto Sans
    /// at 13 (`typography.body`), in the font `font` gives for it, and in
    /// iced's own settings otherwise.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn settings_start_in_the_body_text() -> Mapped<()> {
        let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light());
        let body = &r.typography.body;
        assert_eq!(body.family.as_ref(), "Noto Sans");
        assert_eq!(body.size_px, 13.0);
        let s = settings(&r)?;
        assert_eq!(s.default_font, font(body)?);
        assert_eq!(
            s.default_font.family,
            iced_core::font::Family::Name(crate::leaked_family(&system_font_family(body)?))
        );
        assert_eq!(s.default_text_size, iced_core::Pixels(13.0));
        let iced = iced_core::Settings::default();
        assert_eq!(
            (&s.id, &s.fonts, s.antialiasing, s.vsync),
            (&iced.id, &iced.fonts, iced.antialiasing, iced.vsync)
        );
        Ok(())
    }

    /// A stated family the system lacks comes back as the family of the face
    /// `system_face` gives for the platform's substitute, as the gpui and
    /// egui connectors draw it: windows-11's "Segoe UI" on a Linux system
    /// without it is fontconfig's match for it.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn system_font_family_takes_the_platform_substitute_for_a_family_the_system_lacks() -> Mapped<()>
    {
        let r = native_theme::Theme::preset(native_theme::Preset::Windows11)
            .resolve(&native_theme::ThemeContext::light());
        let spec = &r.typography.body;
        let slant = native_theme::FontStyle::Normal;
        assert_eq!(spec.style, native_theme::FontStyle::Normal);
        if native_theme::fonts::system_face(&spec.family, spec.weight, slant).is_some() {
            eprintln!("this system has {:?}: nothing to substitute", spec.family);
            return Ok(());
        }
        let Some(face) =
            native_theme::fonts::substitute_family_cached(&spec.family).and_then(|substitute| {
                native_theme::fonts::system_face(&substitute, spec.weight, slant)
            })
        else {
            eprintln!(
                "the platform substitutes no family held for {:?}",
                spec.family
            );
            return Ok(());
        };
        let drawn = system_font_family(spec)?;
        assert_ne!(drawn, spec.family, "the stated family is not drawn");
        assert_eq!(drawn, face.family);
        Ok(())
    }

    /// `at_least_axes` is the floor and no ceiling: laid out headlessly
    /// (iced's null renderer, `()`), smaller content takes the minimum and
    /// larger content its own size; on an axis with no minimum, the content
    /// its own size. `at_least`, 0.8.2's form, lays out as 0.8.2's did, a
    /// floor of 0 as none.
    #[cfg(feature = "widgets")]
    #[test]
    fn at_least_is_a_floor_under_the_content() {
        use iced_core::Size;
        use iced_core::widget::Tree;
        type El = iced_core::Element<'static, (), iced_core::Theme, ()>;
        let size_of = |mut element: El| {
            let mut tree = Tree::new(&element);
            let limits = iced_core::layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0));
            let node = element.as_widget_mut().layout(&mut tree, &(), &limits);
            (node.size().width, node.size().height)
        };
        let space = |content: Size| {
            iced_widget::Space::new()
                .width(content.width)
                .height(content.height)
        };
        let axes = |content, min: [Option<f32>; 2]| size_of(at_least_axes(space(content), min));
        let sized = |content, min: Size| size_of(at_least(space(content), min));
        let (small, wide, high) = (
            Size::new(41.0, 10.0),
            Size::new(90.0, 25.0),
            Size::new(90.0, 10.0),
        );
        let min = Size::new(66.0, 18.0);
        let both = [Some(min.width), Some(min.height)];
        for (content, want) in [
            (small, (66.0, 18.0)),
            (wide, (90.0, 25.0)),
            (high, (90.0, 18.0)),
        ] {
            assert_eq!(axes(content, both), want, "{content:?}");
            assert_eq!(sized(content, min), want, "{content:?} as a Size");
        }
        assert_eq!(axes(small, [None, Some(18.0)]), (41.0, 18.0));
        assert_eq!(axes(small, [Some(66.0), None]), (66.0, 10.0));
        assert_eq!(axes(small, [None, None]), (41.0, 10.0));
        assert_eq!(sized(small, Size::new(0.0, 18.0)), (41.0, 18.0));
        assert_eq!(sized(small, Size::ZERO), (41.0, 10.0));
    }

    #[test]
    fn to_iced_weight_standard_weights() {
        use iced_core::font::Weight;
        assert_eq!(to_iced_weight(100), Weight::Thin);
        assert_eq!(to_iced_weight(200), Weight::ExtraLight);
        assert_eq!(to_iced_weight(300), Weight::Light);
        assert_eq!(to_iced_weight(400), Weight::Normal);
        assert_eq!(to_iced_weight(500), Weight::Medium);
        assert_eq!(to_iced_weight(600), Weight::Semibold);
        assert_eq!(to_iced_weight(700), Weight::Bold);
        assert_eq!(to_iced_weight(800), Weight::ExtraBold);
        assert_eq!(to_iced_weight(900), Weight::Black);
    }

    #[test]
    fn to_iced_weight_non_standard_rounds_correctly() {
        use iced_core::font::Weight;
        assert_eq!(to_iced_weight(350), Weight::Normal);
        assert_eq!(to_iced_weight(450), Weight::Medium);
        assert_eq!(to_iced_weight(550), Weight::Semibold);
        assert_eq!(to_iced_weight(0), Weight::Thin);
        assert_eq!(to_iced_weight(1000), Weight::Black);
    }
}
