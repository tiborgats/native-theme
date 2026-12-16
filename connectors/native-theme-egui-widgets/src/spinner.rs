//! [`Spinner`]: the icon theme's busy icon, turned, where the theme's spinner is one; else the
//! icon set's loading indicator, or an arc at the theme's stroke.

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
    Color, RequiredValue, ResolvedTheme as NtResolvedTheme, SpinnerKind,
};
use native_theme_egui::{Motion, Note, Role, ThemeAtlas, fade_from};

use crate::{reads, scope};

/// The painted arc's widest sweep, egui's own (`egui/src/widgets/spinner.rs:49`).
const SWEEP_DEGREES: f64 = 240.0;
/// The painted arc's fewest and most points, egui's own (`egui/src/widgets/spinner.rs:46`).
const MIN_POINTS: u8 = 8;
const MAX_POINTS: u8 = 128;
/// The painted arc's stroke where the theme states none, egui's own (egui-0.38.0
/// `src/widgets/spinner.rs`, `Spinner::paint_at`).
const EGUI_STROKE: f32 = 3.0;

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
/// (`ResolvedTheme::states`). It turns as egui's does, one turn a second, and
/// always sweeps egui's widest arc, 240°: egui's own sweep shrinks to nothing
/// twice a cycle, which a still frame catches as a dot.
///
/// Each of them comes from nothing over `spinner.fade` where it is first shown, and goes back to
/// nothing over it where it is stopped ([`Self::running`]); where the theme states no fade, at
/// once. Under the atlas's reduced motion it is whole at once and stands still, upright or on
/// its first frame. An icon is an SVG or RGBA image: an application draws SVGs with the image
/// loaders it installs (`egui_extras::install_image_loaders`), as for every icon of the
/// connector.
///
/// `spinner.min_diameter` is not read: the spinner offers no size of its own
/// for it to bound.
///
/// With no atlas installed, or a non-finite spinner size, falls back to
/// `egui::Spinner`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
#[derive(Clone, Copy, Debug)]
pub struct Spinner {
    running: bool,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// A spinner.
    pub fn new() -> Self {
        Self { running: true }
    }

    /// Whether the work it stands for goes on, as a new spinner's does. Stopped, it goes back to
    /// nothing over `spinner.fade`, keeps its room, and reports no busy indicator; a spinner the
    /// application no longer adds is gone at once.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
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
        }
    }
}

/// The seconds an icon spinner turns once in: `spinner.period_ms`, egui's own second where it is
/// unstated (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::paint_at`); `None` at 0, in which
/// nothing can turn.
fn turn(r: &NtResolvedTheme) -> Option<f64> {
    match r.spinner.period_ms {
        None => Some(1.0),
        Some(0) => None,
        Some(ms) => Some(Duration::from_millis(u64::from(ms)).as_secs_f64()),
    }
}

/// A [`Note::Unmapped`] at `spinner.period_ms` where an icon spinner is to turn in no time, for
/// [`crate::fills_unmapped`].
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    if r.spinner.kind == Some(SpinnerKind::Icon) && turn(r).is_none() {
        unmapped.push(Note::unmapped("spinner.period_ms"));
    }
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
    /// The size of the busy icon, where the spinner is one.
    icon: Option<f32>,
    /// The seconds the icon turns once in; `None`, not at all.
    turn: Option<f64>,
    set: IconSet,
    icon_theme: Option<String>,
    reduce_motion: bool,
    fade: Option<Motion>,
}

impl Paint {
    /// What a spinner of the atlas installed in `ctx` draws, `text` egui's own text colour;
    /// `None` with no atlas, or where a length of the theme's is not finite.
    fn of(ctx: &egui::Context, text: egui::Color32) -> Option<Self> {
        let atlas = ThemeAtlas::from_ctx(ctx)?;
        let r = atlas.resolved(ctx)?;
        let look = Look::of(r);
        let diameter = scope::length(look.diameter)?;
        let room = match r.spinner.room {
            Some(room) => Some(scope::length(room)?),
            None => None,
        };
        let icon = match r.spinner.kind {
            Some(SpinnerKind::Icon) => {
                let size = room.map_or(diameter, |room| r.spinner.icon_size(room));
                Some(scope::length(size)?)
            }
            _ => None,
        };
        Some(Self {
            room: room.unwrap_or(icon.unwrap_or(diameter)),
            diameter,
            stroke_width: scope::length(look.stroke_width.unwrap_or(EGUI_STROKE))?,
            colour: look.fill_color,
            current_colour: look.text_color.unwrap_or(text),
            icon_colors: look.icon_colors,
            icon,
            turn: turn(r),
            set: atlas.icon_set(),
            icon_theme: atlas.icon_theme(ctx.theme()).map(str::to_string),
            reduce_motion: atlas.accessibility().reduce_motion,
            fade: Motion::of(r, r.spinner.fade, "spinner.fade").ok().flatten(),
        })
    }

    /// The colours an icon of the set is loaded in: only a freedesktop one takes any.
    fn scheme_colors(&self) -> Option<IconColors> {
        (self.set == IconSet::Freedesktop).then_some(self.icon_colors)
    }
}

impl egui::Widget for Spinner {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let text = ui.visuals().text_color();
        match Paint::of(ui.ctx(), text) {
            Some(paint) => scope::open(ui, Role::Spinner, true, |ui| {
                spinner_ui(ui, &paint, self.running)
            }),
            None if self.running => ui.add(egui::Spinner::new()),
            // the room of egui's own (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::ui`)
            None => {
                let size = egui::Vec2::splat(ui.spacing().interact_size.y);
                ui.allocate_exact_size(size, egui::Sense::hover()).1
            }
        }
    }
}

fn spinner_ui(ui: &mut egui::Ui, paint: &Paint, running: bool) -> egui::Response {
    let size = egui::Vec2::splat(paint.room);
    let (room, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    if running {
        response.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
    }
    let id = response.id.with("native_theme_spinner_fade");
    let whole = if running { 1.0 } else { 0.0 };
    let opacity = fade_from(ui.ctx(), id, 0.0, whole, paint.fade).clamp(0.0, 1.0);
    if opacity == 0.0 || !ui.is_rect_visible(room) {
        return response;
    }
    ui.multiply_opacity(opacity);
    let square = |side: f32| egui::Rect::from_center_size(room.center(), egui::Vec2::splat(side));
    let drawn = match paint.icon {
        Some(size) => paint_icon(ui, square(size), paint, size),
        None => paint_indicator(ui, square(paint.diameter), paint),
    };
    if !drawn {
        paint_arc(ui, square(paint.diameter), paint);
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

/// An icon set's picture, and the image source of each of its frames drawn so far under one
/// key and scheme: `icons::to_image_source` copies, colours and hashes a frame's SVG and
/// formats its URI on every call, and a spinner draws a frame in every pass.
struct Loaded {
    picture: Option<Picture>,
    sources: Mutex<Sources>,
}

/// The image sources of a picture's frames, by frame index, for the key and scheme they
/// were made under: one key at a time, as every spinner of a `Context` draws the picture of
/// its entry under the one key the installed atlas and egui's scheme give in a pass (set, icon
/// theme, size, `spinner.color`). A new key, from a scheme switch or another
/// atlas, drops the frames kept for the old one, and its frames are made once each.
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

impl Loaded {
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

/// The picture `paint` draws of its icon set, loaded once per `Context` for the set, for a
/// freedesktop set the icon theme and the colours it is loaded in, and for an icon its size,
/// and kept in its data.
fn loaded(ctx: &egui::Context, paint: &Paint) -> Arc<Loaded> {
    let colors = paint.scheme_colors();
    let icon = paint
        .icon
        .map(|size| (size.round() as u32, paint.current_colour));
    let key = egui::Id::unique((
        "native-theme-egui-widgets::spinner",
        paint.set,
        paint.icon_theme.as_deref(),
        colors,
        icon,
    ));
    if let Some(found) = ctx.data(|d| d.get_temp::<Arc<Loaded>>(key)) {
        return found;
    }
    // Outside every accessor closure: a freedesktop lookup reads the file system.
    let picture = match (icon, colors) {
        (None, colors) => {
            load_icon_indicator_with_scheme(paint.set, paint.icon_theme.as_deref(), colors)
                .map(Picture::Indicator)
        }
        (Some((size, text)), Some(colors)) => {
            let [r, g, b, a] = text.to_srgba_unmultiplied();
            let loader = FreedesktopLoader::new(IconRole::StatusBusy)
                .size(size)
                .scheme_colors(colors)
                .color(Color::from_srgb8(r, g, b, a));
            match paint.icon_theme.as_deref() {
                Some(theme) => loader.theme(theme).load(),
                None => loader.load(),
            }
            .map(Picture::Icon)
        }
        (Some(_), None) => load_icon(IconRole::StatusBusy, paint.set).map(Picture::Icon),
    };
    let loaded = Arc::new(Loaded {
        picture,
        sources: Mutex::default(),
    });
    ctx.data_mut(|d| d.insert_temp(key, Arc::clone(&loaded)));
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
    if let Some(turn) = paint.turn.filter(|_| !paint.reduce_motion) {
        ctx.request_repaint();
        let time = ui.input(|i| i.time);
        let angle = f32::from_f64(TAU * (time.rem_euclid(turn) / turn));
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
    let sweep = SWEEP_DEGREES.to_radians();
    let start = if paint.reduce_motion {
        0.0
    } else {
        ui.ctx().request_repaint(); // animated, as egui's (`:39-40`)
        ui.input(|i| i.time) * TAU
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

/// The bytes of every frame source kept for the picture a spinner of `ctx` draws.
#[cfg(all(
    test,
    any(
        feature = "material-icons",
        all(target_os = "linux", feature = "system-icons")
    )
))]
pub(crate) fn kept_frames(ctx: &egui::Context) -> Vec<egui::load::Bytes> {
    let Some(paint) = Paint::of(ctx, egui::Color32::PLACEHOLDER) else {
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
