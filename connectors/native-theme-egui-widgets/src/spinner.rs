//! [`Spinner`]: the icon theme's busy icon, turned, where the theme's spinner is one, its arc or
//! its wheel of spokes where it is that; else the icon set's loading indicator, or an arc at the
//! theme's stroke.

use std::collections::HashMap;
use std::f64::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use native_theme_egui::convert::u8_from_f32_saturating;
use native_theme_egui::egui;
use native_theme_egui::egui::emath::Numeric as _;
use native_theme_egui::egui::mutex::Mutex;
use native_theme_egui::icons::{self, IconKey};
use native_theme_egui::native_theme::icons::{
    AnimatedIcon, FreedesktopLoader, IconColors, IconData, IconRole, IconSet, load_icon,
    load_icon_indicator_with_scheme,
};
use native_theme_egui::native_theme::{
    RequiredValue, ResolvedTheme as NtResolvedTheme, SpinnerKind, SpinnerSpokes,
};
use native_theme_egui::{Motion, Note, Role, ThemeAtlas, fade_from};

use crate::{reads, scope};

mod lines;

/// The painted arc's widest sweep, egui's own, which egui scales by the sine of the time
/// (`egui/src/widgets/spinner.rs:49`).
const SWEEP_DEGREES: f64 = 240.0;
/// The painted arc's fewest and most points, egui's own (`egui/src/widgets/spinner.rs:46`).
const MIN_POINTS: u8 = 8;
const MAX_POINTS: u8 = 128;
/// The painted arc's stroke where the theme states none, egui's own (egui-0.38.0
/// `src/widgets/spinner.rs`, `Spinner::paint_at`).
const EGUI_STROKE: f32 = 3.0;
/// The milliseconds in a second, as `spinner.period_ms` counts them.
const MS_PER_SECOND: f64 = 1000.0;

/// A loading indicator `spinner.diameter` across, in the middle of a square of `spinner.room`
/// where the theme states one.
///
/// **An icon, turned.** Where `spinner.kind` is `Icon`, as under kde-breeze, it is the busy icon
/// of the atlas's icon set (`IconRole::StatusBusy`; [`ThemeAtlas::icon_set`]), for a freedesktop
/// set of the icon theme the atlas names for the active scheme ([`ThemeAtlas::icon_theme`]):
/// KDE's cog. It is drawn as large as `SpinnerWidget::icon_size` gives for the room
/// (`spinner.diameter` with no room), a freedesktop one in the theme's own colours
/// (`IconColors::from_theme`) and, where the document sets no `color` of its own, in
/// `colors.window.foreground`, a monochrome bundled one in `spinner.color`. It turns clockwise
/// once in `spinner.period_ms`, once a second as egui's own where the theme states none, and
/// stands still at a period of 0, which [`crate::fills_unmapped`] notes. Where the set has no
/// busy icon, the arc below stands in for it.
///
/// **The theme's arc, or its wheel.** Where `spinner.kind` is `Arc`, it is an arc with round ends
/// in `spinner.color` at `spinner.stroke_width`, `spinner.diameter` across its outer edge, over a
/// full ring of the same width in `spinner.ring_color` where stated: from and to where
/// `SpinnerWidget::arc_ends` has it at the context's time (`spinner.arc_motion`, turning in
/// `spinner.period_ms`), egui's own sweep below where the theme states no such motion, once round
/// in the stated period. Where it is `Spokes`, it is the wheel `spinner.spokes` states, turning
/// clockwise in the period, once a second where that is unstated. Standing still, the arc is where
/// its motion has it at its longest, and the wheel's first spoke is at the top. A wheel that cannot
/// be drawn or an arc's motion without a period is noted ([`crate::fills_unmapped`]).
///
/// **The icon set's indicator** for every other kind. Where the atlas's icon set has an animated
/// indicator (`native_theme::icons::load_icon_indicator_with_scheme`) it is drawn at
/// `spinner.diameter` in the same colours, animated by [`icons::animated_frame_index`] or
/// [`icons::spin_angle`].
///
/// **Tier P: the arc.** Where the set has none (`SfSymbols`, `SegoeFluent`, or
/// its icon feature is off), it paints an arc, because `egui::Spinner`
/// hardcodes its stroke width, so `spinner.stroke_width` cannot reach it. The
/// arc is `spinner.diameter` across its outer edge, in `spinner.color` at
/// `spinner.stroke_width`, or at egui's own 3 where the theme states none
/// (`ResolvedTheme::states`). It turns and sweeps as egui's does, one turn a second, its sweep
/// 240° times the sine of the time (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::paint_at`);
/// standing still it sweeps egui's widest, 240°. A stated ring and a stated motion of the arc are
/// drawn as the theme's arc is, above.
///
/// Each of them comes from nothing over `spinner.fade` where it is first shown, and goes back to
/// nothing over it where it is stopped ([`Spinner::running`]); where the theme states no fade, at
/// once. Under the atlas's reduced motion it is whole at once and stands still, upright or on
/// its first frame, unless the theme states `spinner.ignores_motion` true. An icon is an SVG or RGBA image: an application draws SVGs with the image
/// loaders it installs (`egui_extras::install_image_loaders`), as for every icon of the
/// connector.
///
/// In a disabled `Ui` it is in `spinner.disabled_color` where the theme states one, its opacity
/// that colour's alone; else egui fades it as everything there.
///
/// **In a place of another size** ([`Spinner::size`]) it is as large as the place, at least
/// `spinner.min_diameter` and at most `spinner.max_diameter` where the theme states them, in the
/// middle of a larger one; its stroke is `SpinnerWidget::stroke_at` of that diameter, so it grows
/// with it where `spinner.stroke_scales` says so. An icon is as large as `SpinnerWidget::icon_size`
/// gives for the place.
///
/// With no atlas installed, or a non-finite spinner size, falls back to
/// `egui::Spinner`.
///
/// Built as `Spinner {}`, [`Spinner::new`] or `Spinner::default()`, it is running, of the theme's
/// size, and knows no salt; [`Spinner::running`], [`Spinner::size`] and [`Spinner::id_salt`] give
/// the [`Configured`] spinner that keeps what it is asked.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
#[derive(Clone, Copy, Debug, Default)]
pub struct Spinner {}

impl Spinner {
    /// A spinner.
    pub fn new() -> Self {
        Self {}
    }

    /// The spinner known by `salt` ([`Configured::id_salt`]).
    pub fn id_salt(self, salt: impl egui::AsIdSalt) -> Configured {
        Configured::from(self).id_salt(salt)
    }

    /// The spinner running or stopped ([`Configured::running`]).
    pub fn running(self, running: bool) -> Configured {
        Configured::from(self).running(running)
    }

    /// The spinner in a square place of this side ([`Configured::size`]).
    pub fn size(self, size: f32) -> Configured {
        Configured::from(self).size(size)
    }
}

/// A [`Spinner`] with what it is asked: whether it runs, the place it is in, and what its fade
/// knows it by. Drawn as the [`Spinner`] is.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
#[derive(Clone, Copy, Debug)]
pub struct Configured {
    running: bool,
    size: Option<f32>,
    id_salt: Option<egui::IdSalt>,
}

impl From<Spinner> for Configured {
    fn from(Spinner {}: Spinner) -> Self {
        Self {
            running: true,
            size: None,
            id_salt: None,
        }
    }
}

impl Configured {
    /// What `spinner.fade` knows this spinner by from pass to pass, beside the `Ui` it is in
    /// (`egui::Ui::scope_id`). Without one it is its place among the unsalted spinners of every `Ui` of
    /// that id -- all the rows of one parent have the same --, so widgets that come and go above it
    /// don't make it fade in anew, but a spinner that comes or goes before it does: the last of
    /// them fades in then, whichever came. Salt each spinner of a list whose items come and go
    /// with what names its item.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    /// Whether the work it stands for goes on, as a new spinner's does. Stopped, it goes back to
    /// nothing over `spinner.fade`, keeps its room, and reports no busy indicator; a spinner the
    /// application no longer adds is gone at once.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// The side of the square place it takes, as egui's `Spinner::size`; unset, the theme's own.
    /// A place under `spinner.min_diameter` is that large, and in one over `spinner.max_diameter`
    /// the spinner is in the middle at that size.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

/// The colours and lengths a spinner reads of a theme, every colour read in one place, so the
/// crate's colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `spinner.color`: the arc, and a Material or Lucide icon's tint.
    pub(crate) fill_color: egui::Color32,
    /// `colors.window.foreground`: a freedesktop icon's `currentColor`; `None`, egui's own
    /// text colour.
    pub(crate) text_color: Option<egui::Color32>,
    /// The colours of a freedesktop icon that follows the colour scheme.
    icon_colors: IconColors,
    /// `spinner.diameter`.
    pub(crate) diameter: f32,
    /// `spinner.stroke_width`: the arc's width; `None` where the theme states none.
    pub(crate) stroke_width: Option<f32>,
    /// `spinner.ring_color`: the full ring under the arc; `None`, no ring.
    pub(crate) ring_color: Option<egui::Color32>,
}

impl Look {
    /// The look of a spinner of a 0.8.0 theme: `spinner.color`, `spinner.diameter`,
    /// `spinner.stroke_width` and the window's text (`colors.window.foreground`) where stated,
    /// and the colours of an icon that follows them.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        let s = &r.spinner;
        Self {
            fill_color: reads::to_color32(s.color),
            text_color: r.colors.window.foreground.map(reads::to_color32),
            icon_colors: IconColors::from_theme(r),
            diameter: s.diameter,
            stroke_width: r
                .states(RequiredValue::SpinnerStrokeWidth)
                .then_some(s.stroke_width),
            ring_color: s.ring_color.map(reads::to_color32),
        }
    }
}

/// The seconds a spinner turns once in: `spinner.period_ms`, egui's own second where it is
/// unstated (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::paint_at`); `None` where it is not
/// above 0, in which nothing can turn.
fn turn(r: &NtResolvedTheme) -> Option<f64> {
    match r.spinner.period_ms {
        None => Some(1.0),
        Some(ms) => (ms.is_finite() && ms > 0.0).then(|| f64::from(ms) / MS_PER_SECOND),
    }
}

/// A [`Note::Unmapped`] at `spinner.period_ms` where the spinner the theme names is to turn in no
/// time, at `spinner.spokes` where it names a wheel and states none that can be drawn, and at
/// `spinner.arc_motion` where the arc's motion is stated and gives no ends, for
/// [`crate::fills_unmapped`].
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let s = &r.spinner;
    if s.kind.is_some() && turn(r).is_none() {
        unmapped.push(Note::unmapped("spinner.period_ms"));
    }
    if s.kind == Some(SpinnerKind::Spokes) && lines::wheel_of(r).is_none() {
        unmapped.push(Note::unmapped("spinner.spokes"));
    }
    if matches!(s.kind, None | Some(SpinnerKind::Arc))
        && s.arc_motion.is_some()
        && s.arc_ends(Duration::ZERO).is_none()
    {
        unmapped.push(Note::unmapped("spinner.arc_motion"));
    }
}

/// Where the arc the theme states stands at `time`, in degrees clockwise from the top: by its
/// motion (`SpinnerWidget::arc_ends`), or, where `spinner.kind` is `Arc` and no motion is stated
/// that gives its ends, by egui's own sweep, once round in the stated period; `still`, where its
/// motion has it at its longest, egui's sweep from the top. `None` where the theme states no arc
/// of its own.
fn arc_ends(r: &NtResolvedTheme, still: bool, time: f64) -> Option<[f32; 2]> {
    let s = &r.spinner;
    if !matches!(s.kind, None | Some(SpinnerKind::Arc)) {
        return None;
    }
    let elapsed = Duration::try_from_secs_f64(time.max(0.0)).unwrap_or_default();
    if let Some((mut motion, ends)) = s.arc_motion.zip(s.arc_ends(elapsed)) {
        if !still {
            return Some(ends);
        }
        // one that does not shrink is at its least length again where its growth ends: with any
        // time to shrink in it is at its greatest there
        motion.shrink_ms = motion.shrink_ms.max(1);
        let grown = Duration::from_millis(u64::from(motion.grow_ms));
        let mut longest = s.clone();
        longest.arc_motion = Some(motion);
        return longest.arc_ends(grown);
    }
    s.kind?;
    let (turned, grown) = match turn(r).filter(|_| !still) {
        Some(turn) => (time.rem_euclid(turn) / turn, time.sin()),
        None => (0.0, 1.0),
    };
    let from = (TAU * turned).to_degrees();
    Some([from, from + SWEEP_DEGREES * grown].map(f32::from_f64))
}

/// What a spinner is drawn as.
enum Form {
    /// The icon set's busy icon, turned, this large.
    Icon(f32),
    /// The icon set's animated indicator.
    Indicator,
    /// The theme's arc.
    Arc,
    /// The theme's wheel of spokes.
    Spokes(SpinnerSpokes),
}

/// What the spinner draws, read from the atlas before its scope opens.
struct Paint {
    /// The side of the square it takes, the drawing in its middle: `spinner.room`, else the
    /// drawing's own.
    room: f32,
    diameter: f32,
    stroke_width: f32,
    colour: egui::Color32,
    /// A freedesktop icon's `currentColor`.
    current_colour: egui::Color32,
    icon_colors: IconColors,
    form: Form,
    /// The colour of the ring under the arc.
    ring: Option<egui::Color32>,
    /// Where the theme's own arc stands; `None`, egui's is drawn.
    ends: Option<[f32; 2]>,
    /// The seconds the spinner turns once in; `None`, not at all.
    turn: Option<f64>,
    set: IconSet,
    icon_theme: Option<String>,
    reduce_motion: bool,
    fade: Option<Motion>,
    /// The opacity of a disabled spinner, where the theme states its colour; every colour here is
    /// that one then.
    disabled: Option<f32>,
    /// Whether the application gave the place's size.
    sized: bool,
}

impl Paint {
    /// What a spinner of the atlas installed in `ctx` draws in a place of `size`, the theme's own
    /// where `None`, `enabled` or not, `text` egui's own text colour; `None` with no atlas, or
    /// where a length is not finite.
    fn of(
        ctx: &egui::Context,
        size: Option<f32>,
        enabled: bool,
        text: egui::Color32,
    ) -> Option<Self> {
        let atlas = ThemeAtlas::from_ctx(ctx)?;
        let r = atlas.resolved(ctx)?;
        let mut look = Look::of(r);
        let disabled = r.spinner.disabled_color.filter(|_| !enabled);
        if let Some(color) = disabled {
            let opaque = color.with_alpha(1.0);
            look.fill_color = reads::to_color32(opaque);
            look.text_color = Some(look.fill_color);
            look.icon_colors.text = Some(opaque);
        }
        let own = scope::length(look.diameter)?;
        let least = match r.states(RequiredValue::SpinnerMinDiameter) {
            true => scope::length(r.spinner.min_diameter)?,
            false => 0.0,
        };
        let most = match r.spinner.max_diameter {
            Some(most) => scope::length(most)?,
            None => f32::INFINITY,
        };
        let asked = match size {
            Some(size) => Some(scope::length(size)?.max(least)),
            None => None,
        };
        let diameter = asked.unwrap_or(own).min(most);
        let room = match (asked, r.spinner.room) {
            (Some(asked), _) => Some(asked),
            (None, Some(room)) => Some(scope::length(room)?),
            (None, None) => None,
        };
        let form = match r.spinner.kind {
            Some(SpinnerKind::Icon) => {
                let size = room.map_or(diameter, |room| r.spinner.icon_size(room));
                Form::Icon(scope::length(size)?.min(most))
            }
            Some(SpinnerKind::Arc) => Form::Arc,
            _ => lines::wheel_of(r).map_or(Form::Indicator, Form::Spokes),
        };
        let drawn = match form {
            Form::Icon(size) => size,
            _ => diameter,
        };
        let still = atlas.accessibility().reduce_motion && r.spinner.ignores_motion != Some(true);
        let stroke = match look.stroke_width {
            Some(_) => r.spinner.stroke_at(diameter),
            None => EGUI_STROKE,
        };
        Some(Self {
            room: room.unwrap_or(drawn),
            diameter,
            stroke_width: scope::length(stroke)?,
            colour: look.fill_color,
            current_colour: look.text_color.unwrap_or(text),
            icon_colors: look.icon_colors,
            form,
            ring: look.ring_color,
            ends: arc_ends(r, still, ctx.input(|i| i.time)),
            turn: turn(r),
            set: atlas.icon_set(),
            icon_theme: atlas.icon_theme(ctx.theme()).map(str::to_string),
            reduce_motion: still,
            fade: Motion::of(r, r.spinner.fade, "spinner.fade").ok().flatten(),
            disabled: disabled.map(|color| color.a),
            sized: asked.is_some(),
        })
    }

    /// The colours an icon of the set is loaded in: only a freedesktop one takes any.
    fn scheme_colors(&self) -> Option<IconColors> {
        (self.set == IconSet::Freedesktop).then_some(self.icon_colors)
    }

    /// The size the busy icon is looked up at, where the spinner is one.
    fn icon_side(&self) -> Option<u32> {
        match self.form {
            Form::Icon(size) => Some(size.round() as u32),
            _ => None,
        }
    }

    /// How far the spinner has turned at `time`, in radians clockwise, the next frame asked of
    /// `ctx`; `None` where it stands still.
    fn turned(&self, ctx: &egui::Context) -> Option<f32> {
        let turn = self.turn.filter(|_| !self.reduce_motion)?;
        ctx.request_repaint();
        let time = ctx.input(|i| i.time);
        Some(f32::from_f64(TAU * (time.rem_euclid(turn) / turn)))
    }
}

impl egui::Widget for Spinner {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        ui.add(Configured::from(self))
    }
}

impl egui::Widget for Configured {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let text = ui.visuals().text_color();
        match Paint::of(ui.ctx(), self.size, ui.is_enabled(), text) {
            Some(paint) => {
                let fade = fade_id(ui, self.id_salt);
                let under = crate::fade::outer_fade(ui);
                scope::open(ui, Role::Spinner, true, |ui| {
                    if let Some(opacity) = paint.disabled {
                        // the colour's own opacity in place of egui's fade of a disabled `Ui`
                        if let Some((_, before)) = under {
                            ui.set_opacity(before);
                        }
                        ui.multiply_opacity(opacity);
                    }
                    spinner_ui(ui, &paint, fade, self.running)
                })
            }
            None if self.running => ui.add(match self.size {
                Some(size) => egui::Spinner::new().size(size),
                None => egui::Spinner::new(),
            }),
            // the room of egui's own (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::ui`)
            None => {
                let size = self.size.unwrap_or(ui.spacing().interact_size.y);
                let size = egui::Vec2::splat(size);
                ui.allocate_exact_size(size, egui::Sense::hover()).1
            }
        }
    }
}

/// The id the fade of a spinner added to `ui` is kept by ([`Spinner::id_salt`]): egui's own id
/// for a widget counts every widget added before it.
fn fade_id(ui: &egui::Ui, salt: Option<egui::IdSalt>) -> egui::Id {
    let spinners = ui.scope_id().with("native_theme_spinner_fade");
    if let Some(salt) = salt {
        return spinners.with("salted").with_salt(salt);
    }
    let (viewport, pass) = (ui.ctx().viewport_id(), ui.ctx().cumulative_pass_nr());
    let places = egui::Id::unique(("native-theme-egui-widgets::spinner::places", viewport));
    let place = ui.ctx().data_mut(|d| {
        let (counted_in, counts) = d.get_temp_mut_or_default::<Places>(places);
        if *counted_in != pass {
            *counted_in = pass;
            counts.clear();
        }
        let count = counts.entry(spinners).or_default();
        let place = *count;
        *count = place.saturating_add(1);
        place
    });
    spinners.with(place)
}

/// How many unsalted spinners each `Ui` id has had in the pass counted in, of one window.
type Places = (u64, egui::IdMap<usize>);

fn spinner_ui(ui: &mut egui::Ui, paint: &Paint, fade: egui::Id, running: bool) -> egui::Response {
    let size = egui::Vec2::splat(paint.room);
    let (room, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    if running {
        response.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
    }
    let whole = if running { 1.0 } else { 0.0 };
    let opacity = fade_from(ui.ctx(), fade, 0.0, whole, paint.fade).clamp(0.0, 1.0);
    if opacity == 0.0 || !ui.is_rect_visible(room) {
        return response;
    }
    ui.multiply_opacity(opacity);
    let square = |side: f32| egui::Rect::from_center_size(room.center(), egui::Vec2::splat(side));
    let whole = square(paint.diameter);
    let drawn = match &paint.form {
        Form::Icon(size) => paint_icon(ui, square(*size), paint, *size),
        Form::Indicator => paint_indicator(ui, whole, paint),
        Form::Arc => false,
        Form::Spokes(wheel) => {
            let turned = paint.turned(ui.ctx()).unwrap_or_default();
            let shape = lines::spokes(ui.ctx(), whole, wheel, turned, paint.colour);
            ui.painter().add(shape);
            true
        }
    };
    if !drawn {
        if let Some(ring) = paint.ring {
            let pen = egui::Stroke::new(paint.stroke_width, ring);
            ui.painter().add(lines::ring(whole, pen));
        }
        match paint.ends {
            Some(ends) => {
                // asks for the next frame while the arc moves
                let _ = paint.turned(ui.ctx());
                let pen = egui::Stroke::new(paint.stroke_width, paint.colour);
                ui.painter().add(lines::arc(ui.ctx(), whole, ends, pen));
            }
            None => paint_arc(ui, whole, paint),
        }
    }
    response
}

/// What a spinner loads of an icon set.
enum Picture {
    /// The set's animated indicator.
    Indicator(AnimatedIcon),
    /// Its busy icon, which the spinner turns.
    Icon(IconData),
}

/// An icon set's picture, with what it was loaded for, and the image source of each of its
/// frames drawn so far under one key and scheme: `icons::to_image_source` copies, colours and
/// hashes a frame's SVG and formats its URI on every call, and a spinner draws a frame in every
/// pass.
struct Loaded {
    set: IconSet,
    icon_theme: Option<String>,
    /// The size of an icon; `None` for an indicator.
    size: Option<u32>,
    colors: Option<IconColors>,
    picture: Option<Picture>,
    sources: Mutex<Sources>,
}

/// The image sources of a picture's frames, by frame index, for the key and scheme they
/// were made under: one key at a time, as a `Context`'s spinners draw one picture under the one
/// key the installed atlas and egui's scheme give in a pass (set, icon theme, size and the
/// tint). A new key, from a scheme switch, drops the frames kept for the old one, and its frames
/// are made once each. Where the theme states no window text, a freedesktop picture is tinted
/// in its `Ui`'s: two such `Ui`s of different text colours each make their frame anew.
#[derive(Default)]
struct Sources {
    made_for: Option<(IconKey, egui::Theme)>,
    frames: HashMap<usize, egui::ImageSource<'static>>,
}

impl Sources {
    /// The source of frame `index` made under `key` in `scheme`, while egui still holds its
    /// bytes: `icons::forget_icons` (the install of another atlas, `ThemeAtlas::clear`) forgets
    /// them, and a source egui loads again then is one the connector no longer registers.
    fn get(
        &self,
        ctx: &egui::Context,
        key: &IconKey,
        scheme: egui::Theme,
        index: usize,
    ) -> Option<egui::ImageSource<'static>> {
        let (made_key, made_scheme) = self.made_for.as_ref()?;
        if made_key != key || *made_scheme != scheme {
            return None;
        }
        let source = self.frames.get(&index)?;
        if let egui::ImageSource::Bytes { uri, .. } = source
            && ctx.try_load_bytes(uri).is_err()
        {
            return None;
        }
        Some(source.clone())
    }

    /// Keep `source` as frame `index` made under `key` in `scheme`, dropping the sources made
    /// under another. A raster frame's `ImageSource::Texture` is not kept: `forget_icons` frees
    /// the texture it names, and `to_image_source` reuses its stored handle anyway.
    fn put(
        &mut self,
        key: &IconKey,
        scheme: egui::Theme,
        index: usize,
        source: egui::ImageSource<'static>,
    ) {
        if !matches!(source, egui::ImageSource::Bytes { .. }) {
            return;
        }
        let same = self
            .made_for
            .as_ref()
            .is_some_and(|(k, s)| k == key && *s == scheme);
        if !same {
            self.made_for = Some((key.clone(), scheme));
            self.frames.clear();
        }
        self.frames.insert(index, source);
    }
}

/// The id of the style sheet an icon that follows the colour scheme has its colours in, the one
/// part of it `FreedesktopLoader::scheme_colors` writes.
const SCHEME_SHEET: &[u8] = b"current-color-scheme";

impl Loaded {
    /// Whether this is what `paint` draws: loaded for its set, icon theme and size, and in its
    /// colours of the scheme where the picture takes any.
    fn serves(&self, paint: &Paint) -> bool {
        self.set == paint.set
            && self.icon_theme == paint.icon_theme
            && self.size == paint.icon_side()
            && (self.colors == paint.scheme_colors() || !self.follows_the_scheme())
    }

    /// Whether the picture has the style sheet the scheme's colours are written in.
    fn follows_the_scheme(&self) -> bool {
        let data = match &self.picture {
            Some(Picture::Indicator(anim)) => anim.first_frame(),
            Some(Picture::Icon(icon)) => icon,
            None => return false,
        };
        match data {
            IconData::Svg(svg) => svg
                .windows(SCHEME_SHEET.len())
                .any(|part| part == SCHEME_SHEET),
            _ => false,
        }
    }

    /// The image source of `data`, the picture's frame `index`, under `key`: the one kept, else
    /// made and kept.
    fn source(
        &self,
        ctx: &egui::Context,
        key: &IconKey,
        index: usize,
        data: &IconData,
    ) -> Option<egui::ImageSource<'static>> {
        // The scheme keys the cached frame; a freedesktop frame's `currentColor` is the key's
        // tint.
        let scheme = ctx.theme();
        let cached = self.sources.lock().get(ctx, key, scheme, index);
        cached.or_else(|| {
            // Made with the lock released, as `get` released it: no other draw waits on the
            // copy, colouring and hash. The lock is taken before the `Context`'s, never inside
            // it: `get` asks egui's bytes loaders with it held, and nothing here takes it from
            // inside an accessor.
            let made = icons::to_image_source(ctx, key, data)?;
            self.sources.lock().put(key, scheme, index, made.clone());
            Some(made)
        })
    }
}

/// The picture `paint` draws of its icon set, the one a `Context` keeps (`icons::keep`), a
/// disabled spinner's in the theme's colour for it apart: loaded
/// anew, in the place of the one kept, where that one was loaded for something else
/// ([`Loaded::serves`]). A freedesktop document that sets no `color` of its own is loaded as it
/// is: [`key`]'s tint gives it the text colour.
fn loaded(ctx: &egui::Context, paint: &Paint) -> Arc<Loaded> {
    let id = egui::Id::unique((
        "native-theme-egui-widgets::spinner",
        paint.disabled.is_some(),
        // two places of two sizes: neither loads the other's icon away in every pass
        paint.icon_side().filter(|_| paint.sized),
    ));
    if let Some(found) = icons::kept::<Loaded>(ctx, id).filter(|kept| kept.serves(paint)) {
        return found;
    }
    let colors = paint.scheme_colors();
    let size = paint.icon_side();
    // Outside every accessor closure: a freedesktop lookup reads the file system.
    let picture = match (size, colors) {
        (None, colors) => {
            load_icon_indicator_with_scheme(paint.set, paint.icon_theme.as_deref(), colors)
                .map(Picture::Indicator)
        }
        (Some(size), Some(colors)) => {
            let loader = FreedesktopLoader::new(IconRole::StatusBusy)
                .size(size)
                .scheme_colors(colors);
            match paint.icon_theme.as_deref() {
                Some(theme) => loader.theme(theme).load(),
                None => loader.load(),
            }
            .map(Picture::Icon)
        }
        (Some(_), None) => load_icon(IconRole::StatusBusy, paint.set).map(Picture::Icon),
    };
    let loaded = Arc::new(Loaded {
        set: paint.set,
        icon_theme: paint.icon_theme.clone(),
        size,
        colors,
        picture,
        sources: Mutex::default(),
    });
    icons::keep(ctx, id, Arc::clone(&loaded));
    loaded
}

/// The key the picture is made an image under: a freedesktop one in the text colour, a
/// monochrome bundled one in the spinner's.
fn key(paint: &Paint, name: &str, size: f32) -> IconKey {
    let key = IconKey::name(name, paint.set).size(size);
    match paint.set {
        IconSet::Freedesktop => {
            let key = key.tint(paint.current_colour);
            match paint.icon_theme.as_deref() {
                Some(theme) => key.icon_theme(theme),
                None => key,
            }
        }
        IconSet::Material | IconSet::Lucide => key.tint(paint.colour),
        _ => key,
    }
}

/// Draw the icon set's busy icon into `rect`, a square of `size`, turned as far as it has come;
/// `false` where the set has none or it cannot be made an image.
fn paint_icon(ui: &egui::Ui, rect: egui::Rect, paint: &Paint, size: f32) -> bool {
    let ctx = ui.ctx();
    let loaded = loaded(ctx, paint);
    let Some(Picture::Icon(icon)) = loaded.picture.as_ref() else {
        return false;
    };
    let Some(source) = loaded.source(ctx, &key(paint, "busy", size), 0, icon) else {
        return false;
    };
    let mut image = egui::Image::new(source);
    if let Some(angle) = paint.turned(ctx) {
        image = image.rotate(angle, egui::Vec2::splat(0.5));
    }
    image.paint_at(ui, rect);
    true
}

/// Draw the icon set's indicator into `rect`; `false` where the set has none or it cannot be
/// made an image.
fn paint_indicator(ui: &egui::Ui, rect: egui::Rect, paint: &Paint) -> bool {
    let ctx = ui.ctx();
    let loaded = loaded(ctx, paint);
    let Some(Picture::Indicator(anim)) = loaded.picture.as_ref() else {
        return false;
    };
    // Frame 0 is the first frame (`FrameList::first`), and a turning indicator's one frame.
    let (index, frame) = icons::animated_frame_index(ctx, anim, paint.reduce_motion)
        .and_then(|i| Some((i, anim.frame_list()?.get(i)?)))
        .unwrap_or_else(|| (0, anim.first_frame()));
    let key = key(paint, "indicator", paint.diameter);
    let Some(source) = loaded.source(ctx, &key, index, frame) else {
        return false;
    };
    let mut image = egui::Image::new(source);
    if let Some(angle) = icons::spin_angle(ctx, anim, paint.reduce_motion) {
        image = image.rotate(angle, egui::Vec2::splat(0.5));
    }
    image.paint_at(ui, rect);
    true
}

/// egui's spinner arc (`egui/src/widgets/spinner.rs:38-59`) at the theme's diameter and stroke.
fn paint_arc(ui: &egui::Ui, rect: egui::Rect, paint: &Paint) {
    let radius = (0.5 * (paint.diameter - paint.stroke_width)).max(0.0);
    let points = u8_from_f32_saturating(radius).clamp(MIN_POINTS, MAX_POINTS);
    let (start, sweep) = if paint.reduce_motion {
        (0.0, SWEEP_DEGREES.to_radians())
    } else {
        ui.ctx().request_repaint(); // animated, as egui's (`:39-40`)
        let time = ui.input(|i| i.time);
        (time * TAU, SWEEP_DEGREES.to_radians() * time.sin())
    };
    let path: Vec<egui::Pos2> = (0..points)
        .map(|i| {
            let angle = start + sweep * f64::from(i) / f64::from(points);
            let (sin, cos) = angle.sin_cos();
            let centre = rect.center();
            egui::pos2(
                centre.x + radius * f32::from_f64(cos),
                centre.y + radius * f32::from_f64(sin),
            )
        })
        .collect();
    ui.painter().add(egui::Shape::line(
        path,
        egui::Stroke::new(paint.stroke_width, paint.colour),
    ));
}

/// The picture a spinner of `ctx` draws, which lives as long as the context keeps it.
#[cfg(all(
    test,
    any(
        feature = "material-icons",
        all(target_os = "linux", feature = "system-icons")
    )
))]
pub(crate) fn kept_picture(ctx: &egui::Context) -> std::sync::Weak<dyn std::any::Any> {
    let found =
        Paint::of(ctx, None, true, egui::Color32::PLACEHOLDER).map(|paint| loaded(ctx, &paint));
    match found {
        Some(found) => {
            let found: Arc<dyn std::any::Any> = found;
            Arc::downgrade(&found)
        }
        None => std::sync::Weak::<()>::new(),
    }
}

/// The bytes of every frame source kept for the picture a spinner of `ctx` draws.
#[cfg(all(
    test,
    any(
        feature = "material-icons",
        all(target_os = "linux", feature = "system-icons")
    )
))]
pub(crate) fn kept_frames(ctx: &egui::Context) -> Vec<egui::load::Bytes> {
    let Some(paint) = Paint::of(ctx, None, true, egui::Color32::PLACEHOLDER) else {
        return Vec::new();
    };
    loaded(ctx, &paint)
        .sources
        .lock()
        .frames
        .values()
        .filter_map(|source| match source {
            egui::ImageSource::Bytes { bytes, .. } => Some(bytes.clone()),
            _ => None,
        })
        .collect()
}
