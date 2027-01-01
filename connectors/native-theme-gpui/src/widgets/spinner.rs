//! `Spinner` (gpui-widgets spec §2.6): the icon set's own loading indicator, or, for a set
//! without one, an arc painted from `SpinnerWidget`, on gpui-base's headless
//! progress indicator.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, Bounds, ElementId, Global, Hsla, ImageSource,
    InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, div, img, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::Progress as BaseProgress;
use gpui_component::plot::shape::{Arc, ArcData};
use gpui_component::{Sizable, Size};
use native_theme::SpinnerKind;
use native_theme::detect::{system_icon_set, system_icon_theme};
use native_theme::icons::{
    AnimatedIcon, IconColors, IconData, IconRole, IconSet, MAX_ICON_SIZE, TransformAnimation,
    load_custom_icon_with_scheme, load_icon_indicator_with_scheme,
};

use super::Rgba;
use super::frame::Motion;
use super::{ThemeSource, color, finite, length, rgba};
use crate::NativeTheme;
use crate::icons::{animated_frames_to_image_sources_for, with_spin_animation};

mod own;

use own::Own;

/// gpui-component's spinner sizes its icon `size_3`, `size_3p5`, `size_4`
/// and `size_6` for XSmall, Small, Medium and Large: 0.75, 0.875, 1 and 1.5
/// rem (gpui-component 0.9.1 `src/icon.rs:226-230`, `Icon::with_size`). A
/// size other than Medium keeps that ratio to Medium, anchored at
/// `spinner.diameter`.
pub(crate) const XSMALL_RATIO: f32 = 0.75;
/// Small to Medium: `size_3p5` to `size_4` (gpui-component 0.9.1
/// `src/icon.rs:228-229`).
pub(crate) const SMALL_RATIO: f32 = 0.875;
/// Large to Medium: `size_6` to `size_4` (gpui-component 0.9.1
/// `src/icon.rs:229-230`).
pub(crate) const LARGE_RATIO: f32 = 1.5;

/// What a spinner paints, from `SpinnerWidget`: gpui-component's own turns one
/// of its icons, which has no stroke width a theme could state.
///
/// The diameter depends on the [`Size`]: Medium is `spinner.diameter`, the
/// platform's spinner; XSmall, Small and Large are `spinner.diameter` × 0.75,
/// × 0.875 and × 1.5, gpui-component's own spinner ladder (`size_3`,
/// `size_3p5`, `size_4`, `size_6`; gpui-component 0.9.1 `src/icon.rs:226-230`)
/// re-anchored at the platform's Medium, so the sizes keep upstream's
/// proportions and the platform's size; `Size::Size(px)` is `px`. None is
/// less than `spinner.min_diameter` nor, where stated, more than
/// `spinner.max_diameter`. The stroke is `spinner.stroke_at(diameter)`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpinnerLook {
    /// The indicator's size: `spinner.diameter` for Medium, scaled for the
    /// other sizes ([`SpinnerLook::of_size`]), from `min_diameter` to
    /// `max_diameter`.
    pub diameter: Pixels,
    /// `spinner.stroke_at(diameter)`: the arc's stroke.
    pub stroke: Pixels,
    /// `spinner.color`: the arc, and the tint of a monochrome bundled
    /// set's indicator.
    pub color: Hsla,
    /// `spinner.kind`: what the theme draws its spinner as; `None` where it
    /// states nothing, and the icon set's indicator or the arc is drawn.
    pub kind: Option<native_theme::SpinnerKind>,
    /// `spinner.room` at `Size::Medium`: the square the spinner stands in,
    /// its icon centred (kde-more.md K69); else the size asked for where
    /// `spinner.max_diameter` draws it smaller; `None` elsewhere.
    pub room: Option<Pixels>,
    /// The size an icon spinner draws its icon at:
    /// `spinner.icon_size(diameter)`.
    pub icon: Pixels,
    /// `spinner.period_ms`: one turn, at an even speed; `None` where the
    /// theme states none.
    pub period: Option<Duration>,
}

impl SpinnerLook {
    /// The radius of the stroke's centre line: the model gives the diameter
    /// as the ring's outer size, and the stroke is centred on its path. No
    /// less than 0: a stroke wider than the diameter fills the disc, as
    /// `ring` clamps its inner radius at 0. Nothing draws with it; the tests
    /// check the look against the model through it.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn path_radius(&self) -> Pixels {
        px(((f32::from(self.diameter) - f32::from(self.stroke)) / 2.).max(0.))
    }
}

/// The arc's turn: a turn a second, gpui-component's indeterminate period
/// (progress/progress_circle.rs:200) and egui's `Spinner`'s (egui 0.36.2
/// `src/widgets/spinner.rs:48`).
const ARC_PERIOD: Duration = Duration::from_secs(1);

/// The arc's sweep, as a fraction of the circle: 240°, the widest egui's
/// `Spinner` draws (egui 0.36.2 `src/widgets/spinner.rs:49`), which the iced
/// connector's arc keeps too. The arc keeps it while it turns: a sweep that
/// grows and shrinks passes through nothing, and a capture taken then shows
/// no spinner. The model states the arc's diameter, stroke and colour, not
/// its sweep.
const ARC_SWEEP: f32 = 240. / 360.;

/// The arc at `delta` (0–1) of its turn, as the fractions of the circle its
/// two ends have reached.
fn arc_at(delta: f32) -> (f32, f32) {
    (delta, delta + ARC_SWEEP)
}

/// The frame of `count` shown at `delta` (0–1) of the animation's cycle.
fn frame_at(delta: f32, count: usize) -> usize {
    // `count` is a frame count; the cast to f32 loses nothing an index can show.
    let ix = (delta.clamp(0., 1.) * count as f32).floor() as usize;
    ix.min(count.saturating_sub(1))
}

/// The colour an indicator of `set` is drawn in: `fill`
/// (`spinner.color`) for the monochrome bundled sets, `text`
/// (`colors.window.foreground`, the colour `currentColor` stands for) for the
/// others.
fn indicator_colour(set: IconSet, fill: Rgba, text: Rgba) -> Rgba {
    match set {
        IconSet::Material | IconSet::Lucide => fill,
        _ => text,
    }
}

/// An icon set's indicator, ready to draw.
enum Indicator {
    /// Frames shown in turn, `frame_ms` each.
    Frames {
        frames: Rc<[ImageSource]>,
        frame_ms: u32,
    },
    /// One SVG turned a full turn every `duration_ms`. gpui turns an SVG
    /// element but not an image (gpui elements/svg.rs,
    /// `Svg::with_transformation`), and an SVG element paints every shape in
    /// its text colour: it rasterizes the SVG to an alpha mask and draws that
    /// in the colour (gpui-pre 0.3.12 `src/window.rs:5257`, `:5282`).
    Spin {
        svg: Rc<[u8]>,
        duration_ms: NonZeroU32,
    },
}

/// Which indicator, drawn how.
#[derive(Clone, PartialEq, Eq, Hash)]
struct IndicatorKey {
    set: IconSet,
    icon_theme: Option<SharedString>,
    colour: [u8; 4],
    /// The raster size, in device pixels.
    size: u32,
    /// The theme's colours for a KDE icon's colour-scheme classes
    /// ([`IconColors::from_theme`]); `None` where none are given.
    scheme: Option<IconColors>,
}

impl IndicatorKey {
    /// The key of `set`'s indicator in `colour` at `size`. A freedesktop
    /// set's icon theme is `icon_theme`, or where that is `None` the system's,
    /// `system` (asked only then; [`system_theme`]), so a key names the theme
    /// its indicator comes from and a changed system theme is a key of its
    /// own; another set has no theme. The size is at most the 512 an SVG is
    /// rasterized at (`native_theme::icons::MAX_ICON_SIZE`), so the sizes
    /// above it share their one image.
    fn new(
        set: IconSet,
        icon_theme: Option<SharedString>,
        system: impl FnOnce() -> Option<SharedString>,
        colour: Rgba,
        size: u32,
    ) -> Self {
        let icon_theme = match set {
            IconSet::Freedesktop => icon_theme.or_else(system),
            _ => None,
        };
        Self {
            set,
            icon_theme,
            colour,
            size: size.clamp(1, MAX_ICON_SIZE),
            scheme: None,
        }
    }

    /// This key with the theme's colours for the icon's colour-scheme
    /// classes, as KDE draws an icon in its palette.
    fn in_scheme(mut self, scheme: IconColors) -> Self {
        self.scheme = Some(scheme);
        self
    }
}

/// The indicators loaded so far, one per key: loading reads the file system
/// for a freedesktop set and rasterizes every frame, so it is done once.
/// Each key's images stay for the life of the application; a key is a set,
/// an icon theme (the system's, where none is named), a colour and a size,
/// so there are as many as the combinations drawn.
#[derive(Default)]
struct Indicators {
    loaded: HashMap<IndicatorKey, Option<Rc<Indicator>>>,
    /// The busy icons loaded so far ([`busy_icon`]).
    busy: HashMap<IndicatorKey, Option<Rc<[u8]>>>,
    /// `system_icon_theme()`'s answer since the native theme was last
    /// installed ([`system_theme`]); `None` until it is asked.
    system_theme: Option<Option<SharedString>>,
    /// Whether an observer of [`NativeTheme`] forgets `system_theme`.
    observing: bool,
}

impl Global for Indicators {}

/// The system's icon theme, `system_icon_theme()`, asked once and kept until
/// the native theme is installed again: a spinner is drawn again every frame
/// it turns, and asking each time would take the detection cache's lock and
/// copy its answer each frame. Every install of the native theme ([`apply`],
/// [`apply_accessibility`], an upstream mode switch)
/// writes the [`NativeTheme`] global, whose observer forgets the answer, so
/// a changed system theme, read again after `invalidate_caches()` and
/// installed as the runtime theme change recipe does, is asked anew and
/// makes a key of its own. `None` where the theme cannot be detected.
///
/// [`apply`]: crate::apply
/// [`apply_accessibility`]: crate::apply_accessibility
fn system_theme(cx: &mut App) -> Option<SharedString> {
    if let Some(known) = cx
        .try_global::<Indicators>()
        .and_then(|i| i.system_theme.clone())
    {
        return known;
    }
    let theme = system_icon_theme().ok().map(SharedString::from);
    let indicators = cx.default_global::<Indicators>();
    indicators.system_theme = Some(theme.clone());
    if !std::mem::replace(&mut indicators.observing, true) {
        cx.observe_global::<NativeTheme>(|cx| {
            if cx.has_global::<Indicators>() {
                cx.global_mut::<Indicators>().system_theme = None;
            }
        })
        .detach();
    }
    theme
}

/// Load `key`'s indicator: `None` where its set has none, or it cannot be
/// made an image. Frames are coloured as their set is, in `colour`
/// ([`animated_frames_to_image_sources_for`]); a spinning SVG is kept as it
/// is, as the SVG element draws it as a mask in its text colour.
fn load(key: &IndicatorKey, colour: Rgba) -> Option<Indicator> {
    let anim = load_icon_indicator_with_scheme(key.set, key.icon_theme.as_deref(), key.scheme)?;
    match &anim {
        AnimatedIcon::Frames(_) => {
            let frames = animated_frames_to_image_sources_for(
                key.set,
                &anim,
                Some(color(colour)),
                Some(key.size),
            )?;
            Some(Indicator::Frames {
                frames: frames.sources.into(),
                frame_ms: frames.frame_duration_ms.get(),
            })
        }
        AnimatedIcon::Transform(data) => match (data.icon(), data.animation()) {
            (IconData::Svg(bytes), TransformAnimation::Spin { duration_ms, .. }) => {
                Some(Indicator::Spin {
                    svg: bytes.as_ref().into(),
                    duration_ms: *duration_ms,
                })
            }
            _ => None,
        },
        _ => None,
    }
}

/// `key`'s indicator, loaded once per application.
fn indicator(key: IndicatorKey, colour: Rgba, cx: &mut App) -> Option<Rc<Indicator>> {
    if let Some(found) = cx
        .try_global::<Indicators>()
        .and_then(|c| c.loaded.get(&key))
    {
        return found.clone();
    }
    let loaded = load(&key, colour).map(Rc::new);
    cx.default_global::<Indicators>()
        .loaded
        .insert(key, loaded.clone());
    loaded
}

/// `key`'s busy icon (`IconRole::StatusBusy`, Breeze's
/// `process-working-symbolic`), loaded once per application: the SVG an
/// icon spinner turns, `None` where the set has no such icon or it is no
/// SVG (gpui turns an SVG element, not an image).
fn busy_icon(key: IndicatorKey, cx: &mut App) -> Option<Rc<[u8]>> {
    if let Some(found) = cx.try_global::<Indicators>().and_then(|c| c.busy.get(&key)) {
        return found.clone();
    }
    let loaded = match load_custom_icon_with_scheme(
        &IconRole::StatusBusy,
        key.set,
        key.icon_theme.as_deref(),
        key.scheme,
        None,
        Some(key.size),
    ) {
        Some(IconData::Svg(bytes)) => Some(Rc::<[u8]>::from(bytes.as_ref())),
        _ => None,
    };
    cx.default_global::<Indicators>()
        .busy
        .insert(key, loaded.clone());
    loaded
}

/// An icon spinner's turn where the theme states no period: gpui-component's
/// own turned-icon spinner, 0.8 s a turn with `ease_in_out` (gpui-component
/// 1.0.0 `src/spinner.rs`, `Spinner::new`).
const COMPONENT_TURN: Duration = Duration::from_millis(800);

/// How what a spinner draws moves.
#[derive(Clone, Copy, Debug)]
enum Pace {
    /// It stands still, as under reduced motion.
    Still,
    /// By gpui's own animation.
    Animated,
    /// By the clock, this long after its start: gpui's animations stand
    /// still under reduced motion, where the theme may state that the
    /// spinner goes on (`spinner.ignores_motion`).
    Clocked(Duration),
}

impl Pace {
    /// The pace of the spinner `id` of the theme's `own`; the next frame is
    /// asked for where it moves by the clock.
    fn of(own: &Own, id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        match (cx.reduce_motion(), own.ignores_motion()) {
            (false, _) => Self::Animated,
            (true, false) => Self::Still,
            (true, true) => Self::Clocked(own::elapsed(id, window, cx)),
        }
    }
}

/// `icon` (`size` square) turning a turn every `period`, at an even speed,
/// or, where the theme states no period, as gpui-component's spinner turns
/// ([`COMPONENT_TURN`]), at `pace`.
fn turning(icon: gpui::Svg, period: Option<Duration>, pace: Pace) -> gpui::AnyElement {
    let turn = |icon: gpui::Svg, delta: f32| {
        icon.with_transformation(gpui::Transformation::rotate(gpui::percentage(delta)))
    };
    match (pace, period) {
        (Pace::Still, _) => icon.into_any_element(),
        (Pace::Clocked(elapsed), Some(period)) => {
            turn(icon, own::gone(elapsed, period)).into_any_element()
        }
        (Pace::Clocked(elapsed), None) => {
            let delta = gpui::ease_in_out(own::gone(elapsed, COMPONENT_TURN));
            turn(icon, delta).into_any_element()
        }
        (Pace::Animated, Some(period)) => icon
            .with_animation(
                "native-theme-spinner-turn",
                Animation::new(period).repeat(),
                turn,
            )
            .into_any_element(),
        (Pace::Animated, None) => icon
            .with_animation(
                "native-theme-spinner-turn",
                Animation::new(COMPONENT_TURN)
                    .repeat()
                    .with_easing(gpui::ease_in_out),
                turn,
            )
            .into_any_element(),
    }
}

/// The arc of `look` from `start` to `end` (fractions of the circle), its
/// two ends round beyond them where `round`, else cut straight.
fn ring(look: SpinnerLook, start: f32, end: f32, round: bool) -> impl IntoElement {
    div()
        .absolute()
        .size_full()
        .debug_selector(|| "native-spinner-arc".into())
        .child(
            canvas(
                move |bounds: Bounds<Pixels>, _, _| bounds,
                move |_, bounds, window, _| {
                    if round {
                        own::round_arc(look, start, end, bounds, window);
                        return;
                    }
                    let outer = f32::from(look.diameter) / 2.;
                    let inner = outer - f32::from(look.stroke);
                    Arc::new()
                        .inner_radius(inner.max(0.))
                        .outer_radius(outer)
                        .paint(
                            &ArcData::new(&(), 0, end - start, start * TAU, end * TAU),
                            look.color,
                            &bounds,
                            window,
                        );
                },
            )
            .size_full(),
        )
}

/// Frame `ix` of `frames` (the first where there is no such frame), filling
/// the spinner.
fn frame(frames: &[ImageSource], ix: usize) -> impl IntoElement {
    div()
        .absolute()
        .size_full()
        .debug_selector(|| "native-spinner-indicator".into())
        .children(
            frames
                .get(ix)
                .or(frames.first())
                .map(|source| img(source.clone()).size_full()),
        )
}

/// Which icon set's indicator a spinner draws.
#[derive(Clone)]
enum IconChoice {
    /// `native_theme::detect::system_icon_set()`, its icon theme detected.
    System,
    /// A set, or none; for a freedesktop set, the icon theme.
    Set(Option<IconSet>, Option<SharedString>),
}

/// An indeterminate spinner, `spinner.diameter` across at `Size::Medium`, on
/// gpui-base's headless `Progress` (a progress indicator with no value).
///
/// **Every size is the platform's.** The spinner is [`Sizable`]: Medium, the
/// default, is `spinner.diameter`; XSmall, Small and Large are
/// `spinner.diameter` × 0.75, × 0.875 and × 1.5, the ratios of
/// gpui-component's own spinner sizes to its Medium (gpui-component 0.9.1
/// `src/icon.rs:226-230`, `Icon::with_size`), so `.small()` and `.large()`
/// draw the same indicator smaller and larger; `Size::Size(px)` is `px`.
/// None is less than `spinner.min_diameter`; in a size above a stated
/// `spinner.max_diameter` it stands centred at that ([`SpinnerLook::of_size`]).
///
/// **The icon set's indicator first.** Where the application's icon set has
/// an animated indicator -- `native_theme::icons::load_icon_indicator`, and
/// for a freedesktop set `FreedesktopLoader::load_indicator` of the icon
/// theme the icons come from (Breeze's is `process-working`) -- that
/// indicator is drawn, at the Size's diameter: the monochrome bundled sets
/// (Material, Lucide) tinted `spinner.color`; a freedesktop sprite
/// sheet (Breeze's) as images in its own colours (its `currentColor`, where
/// it sets no colour of its own, `colors.window.foreground`); a freedesktop icon
/// that spins (a theme whose indicator is only `process-working-symbolic`)
/// in `colors.window.foreground` alone. gpui turns an SVG element but not an
/// image, whose sprite carries no transformation (gpui-pre 0.3.12
/// `src/scene.rs:749-758`), and the SVG element draws the icon's alpha
/// mask in its text colour (`src/svg_renderer.rs:299-308`,
/// `src/window.rs:5864`, `:5889`), so a spinning icon's own colours are
/// lost. Frames play at the indicator's own frame duration, a spinning icon
/// turns at its own speed, and under reduced motion the first frame stands
/// still. Name the set with [`icon_set`](Self::icon_set) and, for a
/// freedesktop set, [`icon_theme`](Self::icon_theme); without them it is
/// `native_theme::detect::system_icon_set()` with the system's icon theme,
/// `native_theme::detect::system_icon_theme()`. That theme is asked once
/// and kept until the native theme is installed again, so a change of it is
/// drawn once `native_theme::detect::invalidate_caches()` has cleared the
/// detection and the theme is installed again ([`apply`]), as
/// the runtime theme change recipe does.
///
/// **The busy icon where the theme says so.** Where `spinner.kind` is
/// `Icon` (KDE's, kde-more.md K68) the spinner is the set's busy icon
/// (`IconRole::StatusBusy`, Breeze's `process-working-symbolic`) from the
/// same set and icon theme, its colour-scheme classes in the theme's colours
/// (`IconColors::from_theme`), drawn at `spinner.icon_size(diameter)` and
/// turned a turn every `spinner.period_ms` at an even speed (where no
/// period is stated, gpui-component's own spinner's 0.8 s with
/// `ease_in_out`); under reduced motion it stands still. A set without the
/// icon, or one whose icon is no SVG, draws the arc.
///
/// **The theme's own arc and wheel.** Where `spinner.kind` is `Arc`, an arc
/// with round ends is drawn whatever the icon set: as `spinner.arc_motion`
/// grows, shrinks and turns it (`SpinnerWidget::arc_ends`), over a full ring
/// in `spinner.ring_color` where the theme states one. Where it is `Spokes`,
/// `spinner.spokes` are drawn, each in `spinner.color` at its opacity, turned
/// evenly a turn every `spinner.period_ms`. Under reduced motion the arc
/// stands still where it is longest and the wheel as it starts.
///
/// **Under reduced motion** whatever is drawn goes on where the theme states
/// `spinner.ignores_motion`.
///
/// **The room.** At `Size::Medium`, where `spinner.room` is stated (KDE's
/// 36, K69, K134), the spinner takes that square with what it draws
/// centred in it; at the other sizes, and where no room is stated, its
/// square is the size.
///
/// **An arc for a set without one** (`SfSymbols`, `SegoeFluent`, an icon
/// feature that is off, or `icon_set(None)`): `spinner.color` at
/// `spinner.stroke_at`, its outer edge the Size's diameter across,
/// sweeping 240° and turning a turn a second; under reduced motion it stands
/// still. Where the theme states no stroke or least size the crate's
/// defaults are drawn (gpui-component has no arc).
///
/// At Medium the widget is drawn the same with the
/// `native-theme-egui-widgets` and iced connectors' spinners. Without a
/// native theme it renders gpui-component's `Spinner` at the same [`Size`].
///
/// [`apply`]: crate::apply
pub struct Spinner {
    id: ElementId,
    label: Option<SharedString>,
    icons: IconChoice,
    size: Size,
    running: bool,
    /// [`Spinner::tinted`]'s.
    tint: Option<Hsla>,
}

impl Spinner {
    /// A new spinner, running.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icons: IconChoice::System,
            size: Size::Medium,
            running: true,
            tint: None,
        }
    }

    /// Drawn in `tint` in place of the theme's colours, the colour of the
    /// control it stands in.
    pub(super) fn tinted(mut self, tint: Hsla) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Whether it runs. A spinner that stops fades out over the theme's
    /// `spinner.fade` and one that starts fades in, keeping its room
    /// meanwhile and after, as Kirigami's busy indicator follows its
    /// `running` (kde-more.md K68: its opacity over `Units.shortDuration`);
    /// one first drawn appears at once, as a QML `Behavior` leaves a first
    /// value. Where the theme states no fade, or the application asks for
    /// less motion, at once.
    #[must_use]
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// The name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The icon set whose indicator is drawn: the set the application's
    /// icons come from. `None` where they come from no native-theme set,
    /// which draws the arc.
    #[must_use]
    pub fn icon_set(mut self, set: impl Into<Option<IconSet>>) -> Self {
        let theme = match self.icons {
            IconChoice::Set(_, theme) => theme,
            IconChoice::System => None,
        };
        self.icons = IconChoice::Set(set.into(), theme);
        self
    }

    /// For a freedesktop set, the icon theme the indicator comes from;
    /// `None` is the system's. Without [`icon_set`](Self::icon_set) the set
    /// is the system's.
    #[must_use]
    pub fn icon_theme(mut self, theme: impl Into<Option<SharedString>>) -> Self {
        let set = match self.icons {
            IconChoice::Set(set, _) => set,
            IconChoice::System => Some(system_icon_set()),
        };
        self.icons = IconChoice::Set(set, theme.into());
        self
    }
}

impl Sizable for Spinner {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((mut fill, mut text, mut look, scheme, fade, mut own)) = ThemeSource::of(cx)
            .and_then(|t| {
                t.look(|r| {
                    Ok((
                        rgba(r.spinner.color),
                        rgba(crate::stated(
                            r.colors.window.foreground,
                            "colors.window.foreground",
                        )?),
                        SpinnerLook::of_size(r, self.size)?,
                        IconColors::from_theme(r),
                        r.spinner.fade,
                        Own::of(r),
                    ))
                })
            })
        else {
            return div()
                .child(gpui_component::spinner::Spinner::new().with_size(self.size))
                .into_any_element();
        };
        if let Some(tint) = self.tint {
            look.color = tint;
            own.tint(tint);
            fill = super::drop_down::eight_bits(tint);
            text = fill;
        }
        // A tint above full alpha is meant for an element that fades it back
        // (`Dim::inside`), which 8 bits do not hold.
        let raised = self.tint.filter(|tint| tint.a > 1.);
        let one_colour = move |colour| {
            let own = color(colour);
            match raised {
                Some(tint) => Hsla { a: tint.a, ..own },
                None => own,
            }
        };
        let (set, icon_theme) = match self.icons {
            IconChoice::System => (Some(system_icon_set()), None),
            IconChoice::Set(set, theme) => (set, theme),
        };
        // Rasterized for the window's pixels: the size is finite and
        // non-negative (`SpinnerLook::of_size`), and the cast saturates.
        let shown = presence(&self.id, self.running, fade, window, cx);
        let scale = window.scale_factor();
        let raster = move |side: Pixels| (f32::from(side) * scale).ceil().max(1.) as u32;
        let id = self.id.clone();
        let root = BaseProgress::new(self.id)
            .indeterminate(true)
            .when_some(self.label, |spinner, label| {
                spinner.accessibility_label(label)
            })
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .size(look.room.unwrap_or(look.diameter))
            .opacity(shown.progress)
            .debug_selector(|| "native-spinner".into());
        if !shown.should_render() {
            return root.into_any_element();
        }
        let stage = div()
            .relative()
            .flex_none()
            .size(look.diameter)
            .debug_selector(|| "native-spinner-stage".into());
        if own.is_wheel(look) {
            let turned = match Pace::of(&own, &id, window, cx) {
                Pace::Still => 0.,
                Pace::Clocked(elapsed) => own::gone(elapsed, own.period(&look)),
                Pace::Animated => own::gone(own::elapsed(&id, window, cx), own.period(&look)),
            };
            return root
                .child(stage.children(own.wheel(look, turned)))
                .into_any_element();
        }
        if look.kind == Some(SpinnerKind::Arc) {
            return arc(root, stage, look, &own, &id, window, cx);
        }
        if matches!(look.kind, Some(SpinnerKind::Icon)) {
            let busy = set.and_then(|set| {
                let colour = indicator_colour(set, fill, text);
                let key = IndicatorKey::new(
                    set,
                    icon_theme.clone(),
                    || system_theme(cx),
                    colour,
                    raster(look.icon),
                )
                .in_scheme(scheme);
                Some((busy_icon(key, cx)?, colour))
            });
            if let Some((bytes, colour)) = busy {
                let icon = svg()
                    .data(&bytes)
                    .size_full()
                    .text_color(one_colour(colour));
                let pace = Pace::of(&own, &id, window, cx);
                return root
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .size(look.icon)
                            .debug_selector(|| "native-spinner-indicator".into())
                            .child(turning(icon, look.period, pace)),
                    )
                    .into_any_element();
            }
            return arc(root, stage, look, &own, &id, window, cx);
        }
        let found = set.and_then(|set| {
            let colour = indicator_colour(set, fill, text);
            let key = IndicatorKey::new(
                set,
                icon_theme,
                || system_theme(cx),
                colour,
                raster(look.diameter),
            )
            .in_scheme(scheme);
            Some((indicator(key, colour, cx)?, colour))
        });
        match found.as_ref().map(|(ind, colour)| (ind.as_ref(), *colour)) {
            Some((Indicator::Frames { frames, frame_ms }, _)) => {
                let count = frames.len();
                let cycle =
                    Duration::from_millis(u64::from(*frame_ms).saturating_mul(count as u64));
                let pace = if count < 2 {
                    Pace::Still
                } else {
                    Pace::of(&own, &id, window, cx)
                };
                let ix = match pace {
                    Pace::Animated => None,
                    Pace::Still => Some(0),
                    Pace::Clocked(elapsed) => Some(frame_at(own::gone(elapsed, cycle), count)),
                };
                if let Some(ix) = ix {
                    return root
                        .child(stage.child(frame(frames, ix)))
                        .into_any_element();
                }
                let frames = Rc::clone(frames);
                root.child(stage.with_animation(
                    "native-theme-spinner-frames",
                    Animation::new(cycle).repeat(),
                    move |stage, delta| stage.child(frame(&frames, frame_at(delta, count))),
                ))
                .into_any_element()
            }
            Some((
                Indicator::Spin {
                    svg: bytes,
                    duration_ms,
                },
                colour,
            )) => {
                let icon = svg().data(bytes).size_full().text_color(one_colour(colour));
                let holder = div()
                    .absolute()
                    .size_full()
                    .debug_selector(|| "native-spinner-indicator".into());
                let pace = Pace::of(&own, &id, window, cx);
                if matches!(pace, Pace::Animated) {
                    return root
                        .child(stage.child(holder.child(with_spin_animation(
                            icon,
                            "native-theme-spinner-spin",
                            *duration_ms,
                        ))))
                        .into_any_element();
                }
                let turn = Duration::from_millis(u64::from(duration_ms.get()));
                root.child(stage.child(holder.child(turning(icon, Some(turn), pace))))
                    .into_any_element()
            }
            None => arc(root, stage, look, &own, &id, window, cx),
        }
    }
}

/// How far the spinner `id` is shown, `running` or not, its opacity fading
/// over `fade` as it starts and stops ([`Spinner::running`]); at once the
/// first time it is drawn.
fn presence(
    id: &ElementId,
    running: bool,
    fade: Option<native_theme::Transition>,
    window: &mut Window,
    cx: &mut App,
) -> gpui_base::PresenceSample {
    let seen = window.use_keyed_state((id.clone(), "native-spinner-seen"), cx, |_, _| false);
    let transition = if *seen.read(cx) {
        Motion::policy(Motion::drawn(fade))
    } else {
        seen.update(cx, |seen, _| *seen = true);
        Motion::policy(None)
    };
    gpui_base::Presence::new(id.clone(), running)
        .transition(transition)
        .sample(window, cx)
}

/// The arc of the spinner `id` in `stage`, in `root`: as `own` moves it
/// where the theme states its motion, else one length turning a turn every
/// [`Own::period`]; over the theme's ring where it states one. Under reduced
/// motion it stands still unless the theme states that it goes on.
fn arc(
    root: impl ParentElement + IntoElement,
    stage: gpui::Div,
    look: SpinnerLook,
    own: &Own,
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let (round, period) = (own.arc(), own.period(&look));
    let stage = stage.children(own.ring(look));
    let (start, end) = match Pace::of(own, id, window, cx) {
        Pace::Still => own.still_ends().unwrap_or_else(|| arc_at(0.)),
        Pace::Animated if !round => {
            return root
                .child(stage.with_animation(
                    "native-theme-spinner",
                    Animation::new(period).repeat(),
                    move |stage, delta| {
                        let (start, end) = arc_at(delta);
                        stage.child(ring(look, start, end, false))
                    },
                ))
                .into_any_element();
        }
        pace => {
            let elapsed = match pace {
                Pace::Clocked(elapsed) => elapsed,
                _ => own::elapsed(id, window, cx),
            };
            own.ends(elapsed)
                .unwrap_or_else(|| arc_at(own::gone(elapsed, period)))
        }
    };
    root.child(stage.child(ring(look, start, end, round)))
        .into_any_element()
}

impl SpinnerLook {
    /// The look of a Medium spinner of a 0.8.0 theme
    /// ([`SpinnerLook::of_size`]).
    ///
    /// # Errors
    ///
    /// As [`SpinnerLook::of_size`]'s.
    pub fn of(r: &native_theme::ResolvedTheme) -> crate::Mapped<Self> {
        Self::of_size(r, Size::Medium)
    }

    /// The look of a spinner of `size` of a 0.8.0 theme: `spinner.diameter`,
    /// `spinner.min_diameter`, `spinner.max_diameter`, `spinner.stroke_at`
    /// and `spinner.color`; `spinner.kind`, `spinner.room` (at Medium), the
    /// icon's size `spinner.icon_size(diameter)` and `spinner.period_ms`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where a length the theme gives, or
    /// a `Size::Size`, is not finite and non-negative.
    pub fn of_size(r: &native_theme::ResolvedTheme, size: Size) -> crate::Mapped<Self> {
        let s = &r.spinner;
        let look = || {
            let medium = length(s.diameter)?;
            let min = length(s.min_diameter)?;
            let max = match s.max_diameter {
                Some(max) => length(max)?.max(min),
                None => Pixels::MAX,
            };
            let place = match size {
                Size::Size(own) => length(f32::from(own))?,
                Size::XSmall => px(f32::from(medium) * XSMALL_RATIO),
                Size::Small => px(f32::from(medium) * SMALL_RATIO),
                Size::Medium => medium,
                Size::Large => px(f32::from(medium) * LARGE_RATIO),
            };
            let diameter = place.min(max).max(min);
            Some(Self {
                diameter,
                stroke: length(s.stroke_at(f32::from(diameter)))?,
                color: crate::hsla(r.spinner.color),
                kind: s.kind,
                room: match (size, s.room) {
                    (Size::Medium, Some(room)) => Some(length(room)?),
                    _ => (place > diameter).then_some(place),
                },
                icon: length(s.icon_size(f32::from(diameter)))?,
                period: s
                    .period_ms
                    .and_then(|ms| Duration::try_from_secs_f64(f64::from(ms) / 1000.).ok())
                    .filter(|period| !period.is_zero()),
            })
        };
        finite(look(), "spinner.diameter")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    use crate::icon_fixture::Child;

    #[test]
    fn the_arc_keeps_its_sweep_at_every_moment_of_its_turn() {
        for step in 0..=100u8 {
            let (start, end) = arc_at(f32::from(step) / 100.);
            assert!(
                ((end - start) - 240. / 360.).abs() < 1e-6,
                "at {step}%: {start}..{end}"
            );
        }
    }

    #[test]
    fn every_frame_is_shown_in_turn() {
        assert_eq!(frame_at(0., 24), 0);
        assert_eq!(frame_at(0.5, 24), 12);
        assert_eq!(frame_at(1., 24), 23);
        assert_eq!(frame_at(-1., 24), 0);
        assert_eq!(frame_at(f32::NAN, 24), 0);
        assert_eq!(frame_at(0.5, 0), 0);
    }

    #[test]
    fn a_set_without_an_indicator_has_none() {
        let black = [0, 0, 0, 255];
        let key = |set| IndicatorKey::new(set, None, || None, black, 16);
        assert!(load(&key(IconSet::SfSymbols), black).is_none());
        assert!(load(&key(IconSet::SegoeFluent), black).is_none());
        #[cfg(feature = "lucide-icons")]
        assert!(matches!(
            load(&key(IconSet::Lucide), black),
            Some(Indicator::Frames { .. })
        ));
        #[cfg(feature = "material-icons")]
        assert!(matches!(
            load(&key(IconSet::Material), black),
            Some(Indicator::Frames { .. })
        ));
    }

    /// A spinner of 16 with a stroke of 2, asked 96 across under a greatest
    /// diameter of 64, is 64 in a place of 96, and its stroke, which scales,
    /// 8; at 8 across it is 8 with a stroke of 1. Where the theme states
    /// neither it is 96 and 8 with its stroke of 2. Without the readers the
    /// first is 96 with a stroke of 2.
    #[test]
    fn a_spinner_grows_to_its_greatest_size_and_its_stroke_with_it() {
        use native_theme::{Preset, Theme, ThemeContext};
        let mut r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
        (r.spinner.diameter, r.spinner.stroke_width) = (16.0, 2.0);
        (r.spinner.min_diameter, r.spinner.room) = (4.0, None);
        let look = |r: &native_theme::ResolvedTheme, across: f32| {
            SpinnerLook::of_size(r, Size::Size(px(across)))
                .map(|look| (look.diameter, look.stroke, look.room))
        };
        (r.spinner.max_diameter, r.spinner.stroke_scales) = (Some(64.0), Some(true));
        assert_eq!(look(&r, 96.), Ok((px(64.), px(8.), Some(px(96.)))));
        assert_eq!(look(&r, 8.), Ok((px(8.), px(1.), None)));
        (r.spinner.max_diameter, r.spinner.stroke_scales) = (None, None);
        assert_eq!(look(&r, 96.), Ok((px(96.), px(2.), None)));
        assert_eq!(look(&r, 8.), Ok((px(8.), px(2.), None)));
    }

    /// A stroke wider than the diameter, which `of_size` does not bound, has
    /// its centre line at the centre, as `ring` clamps the inner radius at
    /// 0, not at a negative radius.
    #[test]
    fn the_path_radius_is_never_negative() {
        let look = |diameter: f32, stroke: f32| SpinnerLook {
            diameter: px(diameter),
            stroke: px(stroke),
            color: gpui::black(),
            kind: None,
            room: None,
            icon: px(diameter),
            period: None,
        };
        assert_eq!(look(4., 6.).path_radius(), px(0.));
        assert_eq!(look(16., 2.).path_radius(), px(7.));
    }

    /// A size above the 512 an SVG is rasterized at most
    /// (`native_theme::icons::MAX_ICON_SIZE`) is one key, as it is one image.
    #[test]
    fn a_key_s_size_is_at_most_the_largest_raster() {
        let black = [0, 0, 0, 255];
        let key = |size| IndicatorKey::new(IconSet::Material, None, || None, black, size);
        assert_eq!(key(4096).size, 512);
        assert!(key(4096) == key(513));
        assert_eq!(key(22).size, 22);
    }

    /// The system's icon theme is in the key of a freedesktop indicator that
    /// names none. It is asked once, not every frame: a changed system theme
    /// whose detection was cleared is not seen until the native theme is
    /// installed again, and then the spinner loads the new theme's indicator
    /// instead of finding the old one. A named theme stays, and another set
    /// has no theme. The themes are fixtures in a child process
    /// ([`crate::icon_fixture`]).
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    #[gpui::test]
    fn a_changed_system_icon_theme_is_a_new_indicator(cx: &mut gpui::TestAppContext) {
        const NAME: &str =
            "widgets::spinner::tests::a_changed_system_icon_theme_is_a_new_indicator";
        const TWO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><path fill="currentColor" d="M2 2h18v18H2zM6 28h10v10H6z"/></svg>"#;
        const THREE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 66"><path fill="currentColor" d="M2 2h18v18H2zM6 28h10v10H6zM8 52h6v6H8z"/></svg>"#;
        if crate::icon_fixture::in_child() {
            let black = [0, 0, 0, 255];
            let frames = |key: &IndicatorKey| match load(key, black) {
                Some(Indicator::Frames { frames, .. }) => frames.len(),
                _ => 0,
            };
            let key = |cx: &mut App| {
                IndicatorKey::new(IconSet::Freedesktop, None, || system_theme(cx), black, 22)
            };
            let first = cx.update(|cx| key(cx));
            assert_eq!(first.icon_theme.as_deref(), Some("first"));
            assert_eq!(frames(&first), 2);

            let written = std::env::var_os("XDG_CONFIG_HOME").map(|config| {
                std::fs::write(
                    std::path::Path::new(&config).join("kdeglobals"),
                    "[Icons]\nTheme=second\n",
                )
            });
            assert!(matches!(written, Some(Ok(()))), "{written:?}");
            native_theme::detect::invalidate_caches();
            let kept = cx.update(|cx| key(cx));
            assert!(
                kept == first,
                "the answer is kept until the theme is installed"
            );

            let installed = cx.update(|cx| {
                use native_theme::{Preset, Theme, ThemeContext};
                let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
                crate::apply(&r, cx)
            });
            assert_eq!(installed, Ok(()), "kde-breeze installs");
            let second = cx.update(|cx| key(cx));
            assert_eq!(second.icon_theme.as_deref(), Some("second"));
            assert!(first != second, "a changed theme is a new key");
            assert_eq!(frames(&second), 3);

            let named = IndicatorKey::new(
                IconSet::Freedesktop,
                Some("first".into()),
                || None,
                black,
                22,
            );
            assert_eq!(named.icon_theme.as_deref(), Some("first"));
            let other =
                IndicatorKey::new(IconSet::Material, Some("first".into()), || None, black, 22);
            assert_eq!(other.icon_theme, None);
            return;
        }
        let ran = crate::icon_fixture::run(NAME, Child::kde("first"), |icons| {
            crate::icon_fixture::write_indicator_theme(icons, "first", TWO)?;
            crate::icon_fixture::write_indicator_theme(icons, "second", THREE)
        });
        assert!(ran.is_ok(), "{ran:?}");
    }
}
