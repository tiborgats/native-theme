//! Headless tests (§6 of the crate's specification, T1, T6-T8, M7-22): an `egui::Context`
//! driven with `RawInput`, and the crate's sources read as text.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::path::{Path, PathBuf};

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Preset, Theme as NtTheme, ThemeContext};
use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant, ThemeAtlas};
use native_theme_test_fixtures::sources::{every_section_is_named, rendered_lines};

use crate::button::{Button, ButtonKind};
use crate::combo_box::ComboBox;
use crate::expander::Expander;
use crate::links;
use crate::parts::Parts;
use crate::progress_bar::ProgressBar;
use crate::radio_button::RadioButton;
use crate::segmented_control::SegmentedControl;
use crate::slider::Slider;
use crate::spin_box::SpinBox;
use crate::spinner::Spinner;
use crate::switch::Switch;

mod busy;
mod button;
mod caret_fade;
mod combo_check;
mod combo_color;
mod combo_first_row;
mod combo_icon;
mod combo_items;
mod combo_list;
mod combo_list_place;
mod combo_opening;
mod context_menu;
mod control_mnemonics;
#[cfg(feature = "datepicker")]
mod date_in_dialog;
#[cfg(feature = "datepicker")]
mod date_picker;
mod dialog;
mod dialog_keys;
mod dialog_measure;
mod dialog_place;
mod dialog_width;
#[cfg(feature = "tables")]
mod disabled_rows;
#[cfg(feature = "tables")]
mod disabled_widgets;
mod drawn;
mod drawn_box;
mod edges;
mod expander_content;
mod expander_fill;
#[cfg(feature = "tables")]
mod faded_labels;
mod field_escape;
mod field_heights;
mod focus_line;
mod focus_ring;
mod frames;
mod group_box;
mod group_box_mnemonic;
#[cfg(feature = "tables")]
mod hebrew_title;
mod indeterminate_motion;
mod indicator;
mod kept_widths;
mod keys;
mod layers;
mod line_field;
mod line_gap;
mod linger;
mod list_bars;
mod list_check;
#[cfg(feature = "tables")]
mod list_models;
#[cfg(feature = "tables")]
mod list_view;
mod marks;
mod menu;
mod menu_bar_disabled;
mod menu_focus;
mod menu_keys;
#[cfg(feature = "tables")]
mod menu_over_views;
mod menu_place;
mod menu_scroll;
mod menu_shapes;
mod menu_width;
mod mnemonic_delay;
mod mnemonics;
mod motion;
mod number_keys;
mod part_boxes;
mod part_rings;
mod pens;
mod pixels;
mod platform_marks;
mod popover;
mod progress_text;
mod right_to_left;
mod rows;
mod segments;
mod sidebar;
mod sidebar_models;
mod slider_gtk;
mod slider_models;
mod slider_qt;
mod small_parts;
mod spin_box;
mod spinner;
mod spinner_lines;
mod switch_marks;
mod switch_track;
mod tab_rows;
#[cfg(feature = "tables")]
mod table;
#[cfg(feature = "tables")]
mod table_current;
mod text_rows;
mod ticks;
#[cfg(feature = "tables")]
mod title_click;
mod tool_circle;
mod tool_focus;
mod whole_ring;

// ---- harness ----------------------------------------------------------------------------------

fn bare() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_theme(egui::Theme::Light);
    ctx.enable_accesskit();
    ctx
}

/// One pass; the texture delta is dropped unapplied, as egui's own tests do.
fn pass(
    ctx: &egui::Context,
    input: egui::RawInput,
    f: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut out = ctx.run_ui(input, f);
    out.textures_delta.clear();
    out
}

fn at(time: f64) -> egui::RawInput {
    egui::RawInput {
        time: Some(time),
        focused: true,
        ..Default::default()
    }
}

/// `input` with the window at device pixel `window` on the screen at `scale`, as egui-winit
/// gives it on X11.
fn on_x11(mut input: egui::RawInput, (scale, window): (f32, egui::Pos2)) -> egui::RawInput {
    if let Some(root) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        root.native_pixels_per_point = Some(scale);
        root.inner_rect = Some(egui::Rect::from_min_size(
            (window.to_vec2() / scale).to_pos2(),
            egui::vec2(400.0, 300.0),
        ));
    }
    input
}

/// The device pixel, from the window's, at which the area `id` is drawn: egui's place moved by
/// its layer's move.
fn drawn_at(ctx: &egui::Context, id: egui::Id, scale: f32) -> Option<egui::Pos2> {
    let place = ctx.memory(|m| m.area_rect(id))?.min;
    let layer = egui::LayerId::new(egui::Order::Foreground, id);
    // egui holds no transform for a layer that is not moved
    let place = match ctx.layer_transform_to_global(layer) {
        Some(moved) => place + moved.translation,
        None => place,
    };
    Some(egui::pos2(
        (scale * place.x).round(),
        (scale * place.y).round(),
    ))
}

/// Where KDE's Qt puts a popup on X11 (K558), from the window's device place `window` at
/// `scale`: `r(s × (r(W / s) + o))` − W on each axis, `o` the popup's logical place in the window.
fn kde_place(scale: f32, window: egui::Pos2, o: egui::Pos2) -> egui::Pos2 {
    let r = |v: f32| (v + 0.5).floor();
    egui::pos2(
        r(scale * (r(window.x / scale) + o.x)) - window.x,
        r(scale * (r(window.y / scale) + o.y)) - window.y,
    )
}

/// The windows' places on X11 K558 measured at 0.75 and 1.25, and one device pixel on.
const X11_WINDOWS: [(f32, egui::Pos2); 4] = [
    (0.75, egui::pos2(76.0, 50.0)),
    (0.75, egui::pos2(77.0, 51.0)),
    (1.25, egui::pos2(128.0, 83.0)),
    (1.25, egui::pos2(127.0, 84.0)),
];

/// A pass with the window focused and egui's own clock.
fn idle() -> egui::RawInput {
    egui::RawInput {
        focused: true,
        ..Default::default()
    }
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    }
}

fn flat(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::Shape> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|s| walk(&s.shape, &mut out));
    out
}

/// `shape`'s leaves, each `Shape::Vec` opened, as [`flat`] opens a pass's.
fn flat_shape(shape: egui::Shape) -> Vec<egui::Shape> {
    match shape {
        egui::Shape::Vec(inner) => inner.into_iter().flat_map(flat_shape).collect(),
        other => vec![other],
    }
}

/// The response `add` returns from one pass on `ctx`.
fn response(
    ctx: &egui::Context,
    input: egui::RawInput,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::FullOutput, egui::Response) {
    let mut got = None;
    let out = pass(ctx, input, |ui| got = Some(add(ui)));
    (out, got.unwrap())
}

// ---- T1: no atlas ------------------------------------------------------------------------------

/// T1: with no atlas, each widget paints exactly what its egui counterpart paints.
#[test]
fn with_no_atlas_every_widget_is_its_egui_counterpart() {
    type Add = Box<dyn Fn(&mut egui::Ui) -> egui::Response>;
    let cases: Vec<(&str, Add, Add)> = vec![
        (
            "switch",
            Box::new(|ui| ui.add(Switch::new(&mut true).label("Wi-Fi"))),
            Box::new(|ui| ui.add(egui::Checkbox::new(&mut true, "Wi-Fi"))),
        ),
        (
            "disabled switch",
            Box::new(|ui| ui.add(Switch::new(&mut false).enabled(false))),
            Box::new(|ui| ui.add_enabled(false, egui::Checkbox::without_text(&mut false))),
        ),
        (
            "slider",
            Box::new(|ui| ui.add(Slider::new(&mut 40.0, 0.0..=100.0).label("Volume"))),
            Box::new(|ui| {
                ui.add(
                    egui::Slider::new(&mut 40.0, 0.0..=100.0)
                        .show_value(false)
                        .text("Volume"),
                )
            }),
        ),
        (
            "spinner",
            Box::new(|ui| ui.add(Spinner::new())),
            Box::new(|ui| ui.add(egui::Spinner::new())),
        ),
        (
            "radio button",
            Box::new(|ui| ui.add(RadioButton::new(true, "Radio"))),
            Box::new(|ui| ui.add(egui::RadioButton::new(true, "Radio"))),
        ),
        (
            "disabled radio button",
            Box::new(|ui| ui.add(RadioButton::new(false, "Radio").enabled(false))),
            Box::new(|ui| ui.add_enabled(false, egui::RadioButton::new(false, "Radio"))),
        ),
        (
            "segmented control",
            Box::new(|ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week"]))),
            Box::new(|ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Button::new("Day").selected(false));
                    ui.add(egui::Button::new("Week").selected(true));
                })
                .response
            }),
        ),
        (
            "link",
            Box::new(|ui| {
                let w = links::link(ui, "Link");
                ui.add(w)
            }),
            Box::new(|ui| ui.add(egui::Link::new("Link"))),
        ),
        (
            "hyperlink",
            Box::new(|ui| {
                let w = links::hyperlink(ui, "Docs", "https://example.org");
                ui.add(w)
            }),
            Box::new(|ui| {
                ui.add(egui::Hyperlink::from_label_and_url(
                    "Docs",
                    "https://example.org",
                ))
            }),
        ),
    ];
    let mut cases = cases;
    cases.push((
        "spin box",
        Box::new(|ui| ui.add(SpinBox::new(&mut 7.0, 0.0..=10.0))),
        Box::new(|ui| {
            ui.add(
                egui::DragValue::new(&mut 7.0)
                    .range(0.0..=10.0)
                    .speed(1.0)
                    .fixed_decimals(0),
            )
        }),
    ));
    cases.push((
        "button",
        Box::new(|ui| ui.add(Button::new("Save"))),
        Box::new(|ui| ui.add(egui::Button::new("Save"))),
    ));
    cases.push((
        "tool button that is on",
        Box::new(|ui| ui.add(Button::new("Bold").kind(ButtonKind::Tool).selected(true))),
        Box::new(|ui| ui.add(egui::Button::new("Bold").selected(true))),
    ));
    cases.push((
        "flat button that is off",
        Box::new(|ui| ui.add(Button::new("Bold").kind(ButtonKind::Flat).selected(false))),
        Box::new(|ui| {
            ui.add(
                egui::Button::new("Bold")
                    .selected(false)
                    .frame_when_inactive(false),
            )
        }),
    ));
    cases.push((
        "small disabled button",
        Box::new(|ui| ui.add(Button::new("Close").small().enabled(false))),
        Box::new(|ui| ui.add_enabled(false, egui::Button::new("Close").small())),
    ));
    cases.push((
        "combo box",
        Box::new(|ui| {
            ComboBox::from_id_salt("fruit")
                .selected_text("Apple")
                .width(140.0)
                .show_ui(ui, |ui| ui.label("Banana"))
                .response
        }),
        Box::new(|ui| {
            egui::ComboBox::from_id_salt("fruit")
                .selected_text("Apple")
                .width(140.0)
                .show_ui(ui, |ui| ui.label("Banana"))
                .response
        }),
    ));
    for (name, ours, egui_s) in cases {
        let (a, ra) = response(&bare(), at(1.0), |ui| ours(ui));
        let (b, rb) = response(&bare(), at(1.0), |ui| egui_s(ui));
        assert!(ra.rect.is_finite(), "{name}");
        assert_eq!(ra.rect, rb.rect, "{name}: a different size from egui's");
        assert_eq!(
            flat(&a.shapes),
            flat(&b.shapes),
            "{name}: not egui's pixels"
        );
    }
}

// ---- the 0.8.0 atlas ---------------------------------------------------------------------------

type Resolved = native_theme_egui::native_theme::ResolvedTheme;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The atlas of `theme` resolved light and dark, each for an active and an inactive window,
/// every context passed through `adjust` first, with no font plan.
fn atlas_of(theme: &NtTheme, adjust: impl Fn(ThemeContext) -> ThemeContext) -> ThemeAtlas {
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&adjust(ctx)));
    ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .build()
        .unwrap()
}

/// A context with `theme`'s atlas installed ([`atlas_of`], the contexts as they are), drawn
/// light, AccessKit on.
fn installed(theme: &NtTheme) -> egui::Context {
    installed_atlas(&atlas_of(theme, |ctx| ctx))
}

/// [`installed`] for a user who asked for less motion: a widget shows each state's look in the
/// first pass it is in it.
fn installed_still(theme: &NtTheme) -> egui::Context {
    use native_theme_egui::native_theme::MotionPreference;
    installed_atlas(&atlas_of(theme, |ctx| {
        ctx.with_motion(MotionPreference::Reduced)
    }))
}

/// A context with `atlas` installed, drawn light, AccessKit on.
fn installed_atlas(atlas: &ThemeAtlas) -> egui::Context {
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx.enable_accesskit();
    ctx
}

/// The 0.8.0 `preset` with `patch` laid over it.
fn patched_theme(preset: Preset, patch: &str) -> NtTheme {
    let patch = native_theme_egui::native_theme::ThemePatch::from_toml(patch).unwrap();
    NtTheme::preset(preset).with_patch(patch)
}

/// `theme` resolved light.
fn light(theme: &NtTheme) -> Resolved {
    theme.resolve(&ThemeContext::light())
}

/// kde-breeze as a session that read slight hinting gives it (`typography.rendering.hinting`),
/// the rest the preset's: the lines the bundled preset, which reads none, lays by the light
/// functions, the same as slight's (K783), from a hinting read.
fn kde_hinted() -> NtTheme {
    hinted(NtTheme::preset(Preset::KdeBreeze))
}

/// `theme` with slight hinting read ([`kde_hinted`]), nothing else changed.
fn hinted(theme: NtTheme) -> NtTheme {
    use native_theme_egui::native_theme::FontHinting;
    theme.with_transform(|r| r.typography.rendering.hinting = Some(FontHinting::Slight))
}

fn tab() -> egui::RawInput {
    pressed(egui::Key::Tab)
}

/// The share of its colour Qt's thin drawer lays a pixel at that a pen `width` wide at `ppp`
/// wholly covers: ⌊255 × ⌊256 × width × s⌋ / 256⌋ of 255, s the stated scale (the clean room's
/// composite description, section 4; K416); 1 where `width × s` is 1 or more.
fn whole_pass(width: f32, ppp: f32) -> f32 {
    let s = native_theme_egui::pixels::device_scale(ppp);
    let w = (256.0 * f64::from(width) * s).floor().min(256.0);
    ((255.0 * w / 256.0).floor() / 255.0) as f32
}

/// A pass in which `key` is pressed.
fn pressed(key: egui::Key) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    }
}

/// adwaita, which states no `layout.scroll_edge_fade`, patched with `patch`: as it is, and with
/// the fade stated, each with whether a view of this crate fades the edge its content goes on
/// past.
fn edge_fades(patch: &str) -> [(&'static str, NtTheme, bool); 3] {
    let stated = |fade: bool| {
        let patch = format!("{patch}\n[layout]\nscroll_edge_fade = {fade}\n");
        patched_theme(Preset::Adwaita, &patch)
    };
    [
        ("unstated", patched_theme(Preset::Adwaita, patch), false),
        ("stated true", stated(true), true),
        ("stated false", stated(false), false),
    ]
}

/// The edges `out` fades a view's content at, as egui's `ScrollArea` draws it: a rectangle egui's
/// fade size high, from a colour into none (`egui::Shape::gradient_rect`).
fn faded_edges(out: &egui::FullOutput) -> Vec<egui::Rect> {
    let size = egui::style::ScrollFadeStyle::default().size;
    let none = egui::Color32::TRANSPARENT;
    flat(&out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => {
                let clear = mesh.vertices.iter().filter(|v| v.color == none).count();
                let bounds = mesh.calc_bounds();
                (mesh.vertices.len() == 4 && clear == 2 && (bounds.height() - size).abs() < 0.01)
                    .then_some(bounds)
            }
            _ => None,
        })
        .collect()
}

fn rects(out: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|s| as_rect(&s))
        .collect()
}

/// `place` on whole pixels at a scale of 1, as a box of the theme's is drawn
/// (`Outline::snapped`, egui's own `TessellationOptions::round_rects_to_pixels`).
fn on_pixels(place: egui::Rect) -> egui::Rect {
    use egui::emath::GuiRounding as _;
    place.round_to_pixels(1.0)
}

/// Where `out` painted a picture inside `within`: each image, a textured rectangle.
fn pictures_in(out: &egui::FullOutput, within: egui::Rect) -> Vec<egui::Rect> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(s) if s.brush.is_some() && within.contains_rect(s.rect) => {
                Some(s.rect)
            }
            _ => None,
        })
        .collect()
}

/// An image loader for the tests, which have no SVG loader: every image white, square where
/// `wide` is `None`, else half as high as it is wide where `Some(true)` and half as wide as it is
/// high where `Some(false)`: the shape of an icon that is no square, as an SF Symbol's raster is
/// not (on CI's macOS runner `pencil` wider than it is tall, `doc.on.doc` taller than wide).
struct Shaped {
    wide: Option<bool>,
}

impl egui::load::ImageLoader for Shaped {
    fn id(&self) -> &'static str {
        "native_theme_egui_widgets::tests::Shaped"
    }

    fn load(
        &self,
        _ctx: &egui::Context,
        _uri: &str,
        hint: egui::SizeHint,
    ) -> egui::load::ImageLoadResult {
        use egui::SizeHint;
        let long = match hint {
            // painted in the rect its own shape was fitted to
            SizeHint::Size {
                width,
                height,
                maintain_aspect_ratio: false,
            } => return Self::picture([width, height]),
            SizeHint::Size { width, height, .. } => width.max(height),
            SizeHint::Width(long) | SizeHint::Height(long) => long,
            SizeHint::Scale(_) => return Err(egui::load::LoadError::NotSupported),
        };
        let short = (long / 2).max(1);
        Self::picture(match self.wide {
            None => [long, long],
            Some(true) => [long, short],
            Some(false) => [short, long],
        })
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

impl Shaped {
    fn picture([width, height]: [u32; 2]) -> egui::load::ImageLoadResult {
        let side = |pixels: u32| {
            usize::try_from(pixels).map_err(|e| egui::load::LoadError::Loading(e.to_string()))
        };
        let size = [side(width)?, side(height)?];
        Ok(egui::load::ImagePoll::Ready {
            image: std::sync::Arc::new(egui::ColorImage::filled(size, egui::Color32::WHITE)),
        })
    }
}

/// `pictures`, the one picture each of a button's runs with its image served square and then
/// wider and taller than that ([`Shaped`]), and `boxes`, the button's place in each: whether the
/// button keeps its size and the picture keeps its own shape, the square's side along its long
/// side and half of it across, in the middle of the square's place (within half a pixel, as egui
/// rounds a picture's place to the pixels). The misses, named by `name`.
fn keeps_its_shape(
    name: &str,
    boxes: [egui::Rect; 3],
    pictures: [&[egui::Rect]; 3],
) -> Vec<String> {
    let near = |a: f32, b: f32| (a - b).abs() <= 0.51;
    let mut misses = Vec::new();
    let [square_box, ..] = boxes;
    let [square, ..] = pictures;
    let &[square] = square else {
        return vec![format!(
            "{name}: one picture with a square image, {square:?}"
        )];
    };
    if !near(square.width(), square.height()) {
        misses.push(format!("{name}: a square image drawn {square:?}"));
    }
    let side = square.width();
    for ((wide, shown), drawn) in [true, false]
        .into_iter()
        .zip(&boxes[1..])
        .zip(&pictures[1..])
    {
        if !(near(shown.width(), square_box.width()) && near(shown.height(), square_box.height())) {
            misses.push(format!(
                "{name}, wide {wide}: {shown:?}, with a square image {square_box:?}"
            ));
        }
        let &[picture] = *drawn else {
            misses.push(format!("{name}, wide {wide}: one picture, {drawn:?}"));
            continue;
        };
        let (long, across) = if wide {
            (picture.width(), picture.height())
        } else {
            (picture.height(), picture.width())
        };
        let middle = (picture.center() - shown.center()) - (square.center() - square_box.center());
        let centred = near(middle.x, 0.0) && near(middle.y, 0.0);
        if !(near(long, side) && near(across, (side / 2.0).floor()) && centred) {
            misses.push(format!(
                "{name}, wide {wide}: drawn {picture:?}, the square image {square:?}"
            ));
        }
    }
    misses
}

/// How far past each side of its box `part`'s line reaches where its centre lies at the stated
/// inset (`PartStyle::stroke_inset`; Breeze's frame pen, probe FP): half its width less the
/// inset, 0 where none is stated or there is no line (radio: 1.001 at 0.5, 0.0005).
fn pen_reach(part: &native_theme_egui::native_theme::PartStyle) -> f32 {
    let width = native_theme_egui::stroke_width_of(part).unwrap_or_default();
    match part.stroke_inset {
        Some(inset) if width > 0.0 => 0.5 * width - inset,
        _ => 0.0,
    }
}

/// `rect`'s edges on 1/1024 of a point (frame-pen design §5), for a box laid from a path's
/// points and its line's half width in `f32`.
fn gridded(rect: egui::Rect) -> egui::Rect {
    let grid = |v: f32| (v * 1024.0).round() / 1024.0;
    egui::Rect::from_min_max(
        egui::pos2(grid(rect.min.x), grid(rect.min.y)),
        egui::pos2(grid(rect.max.x), grid(rect.max.y)),
    )
}

/// A rectangle, or the outline of one whose corners' radius is no whole number of points
/// ([`crate::indicator::Outline::Rounded`]): its own rectangle, the line's edge's, its corners
/// left out.
fn as_rect(shape: &egui::Shape) -> Option<egui::epaint::RectShape> {
    let square = egui::CornerRadius::ZERO;
    match shape {
        egui::Shape::Rect(r) => Some(r.clone()),
        egui::Shape::Path(p) if p.closed => {
            let bounds = egui::Rect::from_points(&p.points);
            let egui::epaint::ColorMode::Solid(color) = p.stroke.color else {
                return None;
            };
            let width = p.stroke.width;
            // the line's outer edge by its kind: a frame's fill whose thin line the plugin lays
            // apart lies along it, its transparent line inside (`pixels::rect_fill`)
            let reach = match p.stroke.kind {
                egui::StrokeKind::Inside => 0.0,
                egui::StrokeKind::Middle => 0.5 * width,
                egui::StrokeKind::Outside => width,
            };
            Some(egui::epaint::RectShape::new(
                bounds.expand(reach),
                square,
                p.fill,
                egui::Stroke::new(width, color),
                egui::StrokeKind::Inside,
            ))
        }
        _ => None,
    }
}

/// [`rects`], a fill and the line drawn over it as one rectangle, the line's with that fill.
fn boxes(out: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    let mut boxes: Vec<egui::epaint::RectShape> = Vec::new();
    for mut shape in rects(out) {
        let under = boxes.pop_if(|under| {
            under.stroke.width == 0.0
                && shape.fill == egui::Color32::TRANSPARENT
                && shape.stroke.width > 0.0
                && shape.rect.contains_rect(under.rect)
                && (shape.rect.center() - under.rect.center()).length() < 0.01
        });
        if let Some(under) = under {
            shape.fill = under.fill;
        }
        boxes.push(shape);
    }
    boxes
}

/// The circles drawn, a fill and the line drawn over it as one circle, the line's with that
/// fill.
fn circles(out: &egui::FullOutput) -> Vec<egui::epaint::CircleShape> {
    let mut circles: Vec<egui::epaint::CircleShape> = Vec::new();
    for shape in flat(&out.shapes) {
        let egui::Shape::Circle(mut circle) = shape else {
            continue;
        };
        let under = circles.pop_if(|under| {
            under.stroke.width == 0.0
                && circle.fill == egui::Color32::TRANSPARENT
                && circle.stroke.width > 0.0
                && circle.center == under.center
        });
        if let Some(under) = under {
            circle.fill = under.fill;
        }
        circles.push(circle);
    }
    circles
}

fn node(out: &egui::FullOutput, id: egui::Id) -> egui::accesskit::Node {
    let update = out.platform_output.accesskit_update.as_ref().unwrap();
    update
        .nodes
        .iter()
        .find(|(n, _)| *n == id.accesskit_id())
        .map(|(_, node)| node.clone())
        .unwrap()
}

/// Click the centre of what `add` draws: a layout pass, a press, a release.
fn click(
    ctx: &egui::Context,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::FullOutput, egui::Response) {
    let (_, r) = response(ctx, idle(), &mut add);
    let centre = r.rect.center();
    let _ = response(ctx, pointer(centre, true), &mut add);
    response(ctx, pointer(centre, false), &mut add)
}

// ---- T2: a hostile theme -----------------------------------------------------------------------

/// kde-breeze with `v` in every length a widget reads: the switch's track and thumb sizes and
/// its track's corners, the slider's thumb and rail, the spinner's diameters and stroke, the
/// segmented control's segment and dividers, and the radio's dot, by a patch built in code,
/// which `with_patch` applies unvalidated, a value that is not finite left out (so a resolve
/// never emits `NaN`); the spinner's lengths are no part's, set on the resolved theme, where a
/// value that is not finite stays. The button's body and the slider's thumb get shadows of `v`:
/// an offset of `v` under a blur of 4, a spread of `v`, and a blur of `v`.
fn hostile(v: f32) -> NtTheme {
    use native_theme_egui::native_theme::{
        ButtonRule, Color, Corners, PartPatch, RadioRule, SegmentedControlRule, ShadowLayer,
        SliderRule, SwitchRule, ThemePatch,
    };
    let layer = |offset_y: f32, blur: f32, spread: f32| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread,
        color: Color::new(0.0, 0.0, 0.0, 0.5),
        inset: false,
    };
    let layers: std::sync::Arc<[ShadowLayer]> =
        std::sync::Arc::from([layer(v, 4.0, 0.0), layer(0.0, 4.0, v), layer(0.0, v, 0.0)]);
    let size = PartPatch::new().min_size([Some(v), Some(v)]);
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(PartPatch::new().shadows(Some(layers.clone()))))
        .switch(
            SwitchRule::new()
                .track(size.clone().corners(Corners::uniform(v)))
                .thumb(size.clone()),
        )
        .slider(
            SliderRule::new()
                .thumb(size.clone().shadows(Some(layers)))
                .track(size.clone()),
        )
        .segmented_control(
            SegmentedControlRule::new()
                .segment(size.clone())
                .separator(size.clone()),
        )
        .radio(RadioRule::new().dot(size));
    NtTheme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .with_transform(move |r| {
            r.spinner.diameter = v;
            r.spinner.min_diameter = v;
            r.spinner.stroke_width = v;
        })
}

/// T2: `NaN`, `±∞`, `-0.0` and huge values in every length a widget reads: finite space. A
/// part's length that is not finite never reaches a widget, the patch leaving it out, so the
/// switch keeps the preset's geometry there; the widgets' own fallback for one, egui's
/// counterpart, is `scope::length`'s (its `a_length_that_is_not_finite_is_none`).
#[test]
fn a_hostile_theme_allocates_finite_space() {
    let stock = crate::switch::Geometry::of(&light(&NtTheme::preset(Preset::KdeBreeze)));
    for v in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.0,
        f32::MAX,
        1.0e30,
    ] {
        // One widget per context: two stacked lengths near the ceiling overflow egui's layout
        // whoever draws them (the connector's `clamp_length`).
        if !v.is_finite() {
            assert_eq!(
                crate::switch::Geometry::of(&light(&hostile(v))),
                stock,
                "{v}: the switch's geometry"
            );
        }
        for i in 0..WIDGETS {
            let ctx = installed(&hostile(v));
            for time in [0.0, 0.5] {
                let (_, r) = response(&ctx, at(time), |ui| one_widget(ui, i));
                assert!(r.rect.is_finite(), "{v}, widget {i}: {:?}", r.rect);
            }
        }
    }
}

// ---- T3: accessibility and focus ---------------------------------------------------------------

/// T3: every widget's node carries the role and states of §2.7.
#[test]
fn every_widget_reports_its_role() {
    use egui::accesskit;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut ids = Vec::new();
    let out = pass(&ctx, at(0.0), |ui| {
        ids = (0..WIDGETS).map(|i| one_widget(ui, i).id).collect();
    });
    let switch = node(&out, ids[0]);
    assert_eq!(switch.role(), accesskit::Role::Switch);
    assert_eq!(switch.toggled(), Some(accesskit::Toggled::True));
    let slider = node(&out, ids[1]);
    assert_eq!(slider.role(), accesskit::Role::Slider);
    assert_eq!(slider.numeric_value(), Some(40.0));
    assert_eq!(slider.min_numeric_value(), Some(0.0));
    assert_eq!(slider.max_numeric_value(), Some(100.0));
    assert_eq!(
        node(&out, ids[2]).role(),
        accesskit::Role::ProgressIndicator
    );
    let update = out.platform_output.accesskit_update.as_ref().unwrap();
    let by_id = |id: &accesskit::NodeId| {
        update
            .nodes
            .iter()
            .find(|(n, _)| n == id)
            .map(|(_, node)| node.clone())
            .unwrap()
    };
    let group = node(&out, ids[3]);
    assert_eq!(group.role(), accesskit::Role::RadioGroup);
    let buttons: Vec<accesskit::Node> = group.children().iter().map(by_id).collect();
    assert_eq!(buttons.len(), 2);
    assert!(
        buttons
            .iter()
            .all(|b| b.role() == accesskit::Role::RadioButton)
    );
    assert_eq!(buttons[0].toggled(), Some(accesskit::Toggled::True));
    assert_eq!(buttons[1].toggled(), Some(accesskit::Toggled::False));
    // A wrapped link reports what egui's own `Link` reports: with `selectable_labels` on, egui
    // 0.36.2's label text selection makes its node a `Label`.
    let (egui_out, egui_link) = response(&bare(), at(0.0), |ui| ui.add(egui::Link::new("Link")));
    let egui_role = node(&egui_out, egui_link.id).role();
    assert_eq!(node(&out, ids[4]).role(), egui_role);
    assert_eq!(node(&out, ids[5]).role(), egui_role);
    assert!(!node(&out, ids[5]).is_visited());
    // The drop-down is egui's own, and reports what egui's reports.
    assert_eq!(node(&out, ids[6]).role(), accesskit::Role::ComboBox);
    // So is the radio button.
    assert_eq!(node(&out, ids[7]).role(), accesskit::Role::RadioButton);
    let button = node(&out, ids[8]);
    assert_eq!(button.role(), accesskit::Role::Button);
    assert_eq!(button.toggled(), Some(accesskit::Toggled::True));
}

/// T3: the expander's header reports egui's own `CollapsingHeader` role,
/// `Role::DisclosureTriangle` (`egui-0.37.0/src/containers/collapsing_header.rs`,
/// `CollapsingHeader::begin`), drawn on the painted path (kde-breeze), over egui's own
/// header (material-3) and with no atlas.
#[test]
fn the_expander_reports_its_role() {
    for (name, ctx) in [
        ("painted", installed(&NtTheme::preset(Preset::KdeBreeze))),
        ("own", installed(&NtTheme::preset(Preset::Material3))),
        ("bare", bare()),
    ] {
        let mut id = None;
        let out = pass(&ctx, at(0.0), |ui| {
            id = Some(Expander::new("Details").show(ui, |_| ()).header_response.id);
        });
        let header = node(&out, id.unwrap());
        assert_eq!(
            header.role(),
            egui::accesskit::Role::DisclosureTriangle,
            "{name}"
        );
    }
}

/// An off switch's thumb is `switch.thumb(NONE)`'s minimum width across in its fill where the
/// theme states them apart from the checked thumb's (Material's 16 in `outline`,
/// docs/platform-facts.md §2.21), here on kde-breeze, whose two thumbs are one size.
#[test]
fn the_off_thumb_is_the_stated_off_thumb() {
    use crate::switch::Geometry;
    let stock = Geometry::of(&light(&NtTheme::preset(Preset::KdeBreeze))).unwrap();
    assert_eq!(stock.unchecked_thumb, stock.thumb);
    let (on, off) = (stock.thumb, stock.thumb - 6.0);
    let patch = format!(
        "[[widgets.switch.rules]]\nstates = []\nthumb.min_size = [{off:?}, {off:?}]\n\
         thumb.fill = \"#ff0000\"\n\n\
         [[widgets.switch.rules]]\nstates = [\"checked\"]\nthumb.min_size = [{on:?}, {on:?}]\n"
    );
    let theme = patched_theme(Preset::KdeBreeze, &patch);
    let g = Geometry::of(&light(&theme)).unwrap();
    assert_eq!((g.thumb, g.unchecked_thumb), (on, off));
    let ctx = installed(&theme);
    let mut on = false;
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(Switch::new(&mut on)));
    let thumb = circles(&out)
        .into_iter()
        .find(|c| c.fill == egui::Color32::from_rgb(255, 0, 0))
        .map(|c| 2.0 * (c.radius + c.stroke.width));
    assert_eq!(thumb, Some(off));
}

/// docs/platform-facts.md §2.21: qqc2-desktop-style's handle is the 18 of the indicator on a
/// 12-tall track, so it overhangs the track by 3 above and below and sits flush with the
/// track's ends.
#[test]
fn a_thumb_taller_than_its_track_sits_flush_with_its_ends() {
    use crate::switch::Geometry;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let g = Geometry::of(&light(&theme)).unwrap();
    assert!(
        g.thumb > g.track.y && g.unchecked_thumb > g.track.y,
        "kde-breeze's thumb no longer overhangs its track"
    );
    for checked in [false, true] {
        let ctx = installed(&theme);
        let mut on = checked;
        let (out, _) = response(&ctx, at(0.0), |ui| ui.add(Switch::new(&mut on)));
        let track = rects(&out)
            .into_iter()
            .rev()
            .find(|r| r.rect.size() == g.track)
            .unwrap()
            .rect;
        let diameter = if checked { g.thumb } else { g.unchecked_thumb };
        let thumb = circles(&out)
            .into_iter()
            .find(|c| 2.0 * (c.radius + c.stroke.width) == diameter)
            .unwrap();
        let half = 0.5 * diameter;
        assert_eq!(
            thumb.center.y,
            track.center().y,
            "checked {checked}: on the axis"
        );
        if checked {
            assert_eq!(
                thumb.center.x + half,
                track.right(),
                "on: flush with the right end"
            );
        } else {
            assert_eq!(
                thumb.center.x - half,
                track.left(),
                "off: flush with the left end"
            );
        }
    }
}

/// The track is outlined inside its edge in the colour the theme states for its state, its
/// stroke's width wide, and the thumb inside its edge in its stroke's colour and width (epaint
/// strokes a circle outside its radius, `epaint/src/tessellator.rs`); a part whose stroke is
/// unstated or stated as none has no outline (docs/platform-facts.md §2.21). Under kde-breeze,
/// windows-11 and material-3, light and dark, on and off, enabled and disabled; each states the
/// off track's outline.
#[test]
fn the_switch_draws_the_stated_outlines() {
    use crate::switch::{Geometry, Look};
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::Material3] {
        let theme = NtTheme::preset(preset);
        for dark in [false, true] {
            let r = theme.resolve(&if dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            });
            let (s, g) = (Look::of(&r).unwrap(), Geometry::of(&r).unwrap());
            for (checked, enabled) in [(false, true), (true, true), (false, false), (true, false)] {
                let state = format!("{preset:?} dark {dark} checked {checked} enabled {enabled}");
                assert!(
                    r.switch.disabled_opacity.is_none_or(|o| o == 1.0),
                    "{state}: drawn unfaded"
                );
                assert!(
                    s.lines.at(false).0.is_some() && g.track_border.is_some(),
                    "{state}: {preset:?} no longer states the off track's outline \
                     (docs/platform-facts.md §2.21)"
                );
                let ctx = installed(&theme);
                ctx.set_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                });
                let mut on = checked;
                let (out, _) = response(&ctx, at(0.0), |ui| {
                    ui.add(Switch::new(&mut on).enabled(enabled))
                });
                let lines = if enabled { s.lines } else { s.disabled_lines };
                let (colour, thumb_colour) = lines.at(checked);
                let stated = |colour: Option<egui::Color32>, width: Option<f32>| {
                    colour
                        .zip(width)
                        .filter(|&(_, width)| width > 0.0)
                        .map(|(colour, width)| (width, colour))
                };
                // The track, painted after the layout's frame of the same size.
                let track = boxes(&out)
                    .into_iter()
                    .rev()
                    .find(|r| r.rect.size() == g.track)
                    .unwrap();
                let edge = (track.stroke.width > 0.0).then(|| {
                    assert_eq!(track.stroke_kind, egui::StrokeKind::Inside, "{state}");
                    (track.stroke.width, track.stroke.color)
                });
                assert_eq!(edge, stated(colour, g.track_border), "{state}: the track");
                let (diameter, thumb_edge) = if checked {
                    (g.thumb, (thumb_colour, g.checked_thumb_border))
                } else {
                    (g.unchecked_thumb, (thumb_colour, g.thumb_border))
                };
                let thumb = circles(&out)
                    .into_iter()
                    .find(|c| 2.0 * (c.radius + c.stroke.width) == diameter)
                    .unwrap();
                let edge =
                    (thumb.stroke.width > 0.0).then_some((thumb.stroke.width, thumb.stroke.color));
                assert_eq!(
                    edge,
                    stated(thumb_edge.0, thumb_edge.1),
                    "{state}: the thumb"
                );
            }
        }
    }
}

/// The fills `r` states for the radio's circle and its dot at `state`.
fn checked_radio_fills(
    r: &Resolved,
    state: native_theme_egui::native_theme::WidgetState,
) -> Result<[egui::Color32; 2], Box<dyn std::error::Error>> {
    let fill = |part, home| native_theme_egui::fill_of(&part, home);
    Ok([
        fill(r.radio.indicator(state), "radio.indicator")?.ok_or("no checked circle fill")?,
        fill(r.radio.dot(state), "radio.dot")?.ok_or("no checked dot fill")?,
    ])
}

/// The radio button's circle is `radio.indicator(NONE)`'s minimum width across its outline
/// where the theme states one (Material's 20 against its check box's 18,
/// docs/platform-facts.md §2.3), here kde-breeze's own width patched 6 wider, so the circle
/// drawn at that width is not the preset's.
#[test]
fn the_radio_circle_is_the_stated_radio_width() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let [stock, _] = light(&NtTheme::preset(Preset::KdeBreeze))
        .radio
        .indicator(WidgetState::NONE)
        .min_size;
    let width = stock.ok_or("no stated radio width")? + 6.0;
    let patch = format!(
        "[[widgets.radio.rules]]\nstates = []\nindicator.min_size = [{width:?}, {width:?}]\n"
    );
    let theme = patched_theme(Preset::KdeBreeze, &patch);
    let r = light(&theme);
    assert_eq!(
        r.radio.indicator(WidgetState::NONE).min_size,
        [Some(width), Some(width)]
    );
    let [fill, _] = checked_radio_fills(&r, WidgetState::CHECKED)?;
    // the 1.001 pen centred 0.5 inside the box reaches 0.0005 past it (probe FP)
    let reach = pen_reach(&r.radio.indicator(WidgetState::CHECKED));
    let ctx = installed(&theme);
    let (out, r) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let place = Parts::of(&r).and_then(|parts| parts.get("indicator"));
    let circle = indicator::drawn(&out, place.ok_or("no circle")?.center());
    assert_eq!(circle.fill, Some(fill));
    let want = width + 2.0 * reach;
    assert!((circle.across - want).abs() < 1e-4, "{circle:?}, {want}");
    Ok(())
}

/// The radio button's dot is `radio.dot(NONE)`'s minimum width across, in the checked dot's
/// fill, centred on the checked circle `radio.indicator(NONE)`'s width across its outline in
/// its checked fill (epaint strokes a circle outside its radius, `epaint/src/tessellator.rs`);
/// where the theme states no dot size it is egui's own.
#[test]
fn the_radio_dot_is_the_themes() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let dot_size = |r: &Resolved| r.radio.dot(WidgetState::NONE).min_size;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert_eq!(dot_size(&r), [Some(6.0); 2]);
    let [width, _] = r.radio.indicator(WidgetState::NONE).min_size;
    let reach = pen_reach(&r.radio.indicator(WidgetState::CHECKED));
    let [fill, dot_fill] = checked_radio_fills(&r, WidgetState::CHECKED)?;
    let ctx = installed(&theme);
    let (out, resp) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let place = Parts::of(&resp).and_then(|parts| parts.get("indicator"));
    let centre = place.ok_or("no circle")?.center();
    let circle = indicator::drawn(&out, centre);
    // the 1.001 pen centred 0.5 inside the 16 px box reaches 0.0005 past it (probe FP)
    assert_eq!(
        (circle.fill, Some(circle.across)),
        (Some(fill), width.map(|w| w + 2.0 * reach)),
        "the circle"
    );
    let dot = indicator::dot(&out).ok_or("no dot")?;
    assert_eq!((2.0 * dot.radius, dot.fill), (6.0, dot_fill));
    assert_eq!(dot.center, centre);

    // A patch replaces a stated size and cannot unstate one: the unstated dot is read on a
    // preset that states none.
    let unstated = Preset::ALL
        .iter()
        .map(|&p| NtTheme::preset(p))
        .find(|t| dot_size(&light(t)) == [None; 2])
        .ok_or("every preset states the radio's dot size: the test proves nothing")?;
    let ctx = installed(&unstated);
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let (egui_out, _) = response(&ctx, at(0.0), |ui| {
        ui.native_scope(Role::Radio, RoleVariant::Selected, |ui| {
            ui.add(egui::RadioButton::new(true, "Radio"))
        })
        .inner
    });
    // egui's own dot, the smaller of the two circles, centred and sized as egui's own.
    let dot = |out: &egui::FullOutput| {
        circles(out)
            .into_iter()
            .min_by(|a, b| a.radius.total_cmp(&b.radius))
            .map(|c| (c.center, c.radius))
    };
    assert!(dot(&out).is_some(), "the checked radio draws a dot");
    assert_eq!(dot(&out), dot(&egui_out), "egui's own dot");
    Ok(())
}

/// The expander's header and body rects and the output of the second of two passes, shown open
/// on `ctx`, and the expander scope's `button_padding` read in that pass.
fn shown_expander(
    ctx: &egui::Context,
) -> (egui::FullOutput, egui::Rect, Option<egui::Rect>, egui::Vec2) {
    let show = |ui: &mut egui::Ui| {
        Expander::new("Details")
            .default_open(true)
            .show(ui, |ui| ui.label("Body"))
    };
    let _ = pass(ctx, at(0.0), |ui| {
        let _ = show(ui);
    });
    let (mut header, mut body, mut padding) = (egui::Rect::NOTHING, None, egui::Vec2::ZERO);
    let out = pass(ctx, at(0.0), |ui| {
        padding = ui
            .native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                ui.spacing().button_padding
            })
            .inner;
        let r = show(ui);
        header = r.header_response.rect;
        body = r.body_returned.map(|l| l.rect);
    });
    (out, header, body, padding)
}

/// The x of the title `title` drawn in `out`.
fn title_x(out: &egui::FullOutput, title: &str) -> Option<f32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(text) if text.galley.text() == title => Some(text.pos.x),
        _ => None,
    })
}

/// The expander lays out what `expander.*` states. KDE: the arrow before the title,
/// `expander.arrow_gap` between its box and the title, the body `expander.content_indent` in,
/// and no frame. GNOME: the arrow at the row's end and one frame round header and body.
#[test]
fn the_expander_is_laid_out_as_stated() -> TestResult {
    use crate::expander::Layout;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let layout = Layout::of(&light(&theme));
    let gap = layout.arrow_gap.ok_or("kde-breeze states no arrow gap")?;
    let indent = layout
        .content_indent
        .ok_or("kde-breeze states no content indent")?;
    let arrow = layout.arrow_size.ok_or("kde-breeze states no arrow size")?;
    assert_eq!(layout.frame_enabled, Some(false));
    let (out, header, body, own) = shown_expander(&installed(&theme));
    let body = body.ok_or("the expander shows no open body")?;
    assert_eq!(body.left() - header.left(), indent, "content_indent");
    let pad_left = layout.padding.left.unwrap_or(own.x);
    assert_eq!(
        title_x(&out, "Details"),
        Some(header.left() + pad_left + arrow + gap),
        "the title arrow_gap after the arrow's box"
    );
    assert!(
        !rects(&out).iter().any(|r| r.stroke.width > 0.0),
        "an unframed expander strokes nothing"
    );

    let adwaita = NtTheme::preset(Preset::Adwaita);
    assert_eq!(Layout::of(&light(&adwaita)).frame_enabled, Some(true));
    let (out, header, body, _) = shown_expander(&installed(&adwaita));
    assert!(
        title_x(&out, "Details").is_some_and(|x| x < header.center().x),
        "a trailing arrow leaves the title at the row's start"
    );
    let rest = native_theme_egui::native_theme::WidgetState::NONE;
    let card = crate::expander::Look::of(&light(&adwaita), rest)
        .fill
        .ok_or("adwaita states no card fill")?;
    let body = body.ok_or("the expander shows no open body")?;
    let framed = |r: &egui::epaint::RectShape| {
        r.fill == card && r.rect.contains_rect(header) && r.rect.contains_rect(body)
    };
    assert_eq!(
        rects(&out).into_iter().filter(framed).count(),
        1,
        "one card round the header and the body"
    );
    Ok(())
}

/// From right to left the header we lay out is mirrored, as KCollapsibleGroupBox's: under
/// kde-breeze resolved right to left the arrow's box ends at the header's right less its right
/// padding and the title ends `arrow_gap` left of it, the closed arrow pointing left; with
/// `arrow_side` patched to trailing the arrow is at the left end and the title ends at the right
/// padding; the body is `content_indent` in from the left either way. Over egui's own header
/// (the four layout fields patched out) the closed arrow points right in both directions.
#[test]
fn the_expander_header_is_mirrored_from_right_to_left() -> TestResult {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::{ArrowSide, Direction};
    let rtl = |c: ThemeContext| c.with_direction(Direction::Rtl);
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let layout = Layout::of(&kde.resolve(&rtl(ThemeContext::light())));
    assert!(layout.rtl, "resolved right to left");
    let gap = layout.arrow_gap.ok_or("kde-breeze states no arrow gap")?;
    let indent = layout
        .content_indent
        .ok_or("kde-breeze states no content indent")?;
    // the header's padding, the scope's `button_padding` on a side left unstated
    let own = {
        let ctx = installed_atlas(&atlas_of(&kde, rtl));
        let mut own = egui::Vec2::ZERO;
        let _ = pass(&ctx, at(0.0), |ui| {
            own = ui
                .native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                    ui.spacing().button_padding
                })
                .inner;
        });
        own
    };
    let right = layout.padding.right.unwrap_or(own.x);
    let left = layout.padding.left.unwrap_or(own.x);
    let parts_of = |theme: &NtTheme| -> Result<_, String> {
        let ctx = installed_atlas(&atlas_of(theme, rtl));
        let label = std::cell::Cell::new(None);
        let show = |ui: &mut egui::Ui| {
            let r = Expander::new("Details")
                .default_open(true)
                .show(ui, |ui| ui.label("Body"));
            label.set(r.body_returned.map(|l| l.rect));
            r.header_response
        };
        let _ = response(&ctx, at(0.0), show);
        let (_, header) = response(&ctx, at(0.0), show);
        let parts = Parts::of(&header).ok_or("no parts")?;
        let get = |name: &str| parts.get(name).ok_or(format!("no {name}"));
        let body = label.get().ok_or("no body")?;
        Ok((get("header")?, get("arrow")?, get("title")?, body))
    };
    let (header, arrow, title, body) = parts_of(&kde)?;
    assert!(
        (arrow.right() - (header.right() - right)).abs() < 1e-4,
        "{arrow:?}"
    );
    assert!(
        (title.right() - (arrow.left() - gap)).abs() < 1e-4,
        "{title:?}"
    );
    assert_eq!(
        body.left() - header.left(),
        indent,
        "the body indented from the left"
    );
    assert_eq!(
        crate::expander::turn(0.0, false, true),
        std::f32::consts::FRAC_PI_2,
        "closed, the arrow points left, at the title"
    );
    let trailing = kde
        .clone()
        .with_transform(|r| r.expander.arrow_side = Some(ArrowSide::Trailing));
    let (header, arrow, title, body) = parts_of(&trailing)?;
    assert!(
        (arrow.left() - (header.left() + left)).abs() < 1e-4,
        "{arrow:?}"
    );
    assert!(
        (title.right() - (header.right() - right)).abs() < 1e-4,
        "{title:?}"
    );
    assert_eq!(
        body.left() - header.left(),
        indent,
        "the body indented from the left"
    );

    let own = kde.with_transform(|r| {
        r.expander.arrow_side = None;
        r.expander.arrow_gap = None;
        r.expander.content_indent = None;
        r.expander.frame_enabled = None;
    });
    let arrow_mark = light(&own).marks.arrow.clone().ok_or("K42")?;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&own, |c| c.with_direction(direction)));
        let show = |ui: &mut egui::Ui| {
            Expander::new("Details")
                .show(ui, |ui| ui.label("Body"))
                .header_response
        };
        let _ = response(&ctx, at(0.0), show);
        let (out, header) = response(&ctx, at(0.0), show);
        let arrow_box = Parts::of(&header)
            .and_then(|p| p.get("arrow"))
            .ok_or("no arrow box")?;
        let drawn: Vec<egui::Rect> = flat(&out.shapes)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Mesh(m) => Some(m.calc_bounds()),
                _ => None,
            })
            .collect();
        let [got] = drawn.as_slice() else {
            return Err(format!("{direction:?}: one arrow: {drawn:?}").into());
        };
        let bounds = |rtl: bool| {
            crate::marks::shape(
                &ctx,
                arrow_box,
                &arrow_mark,
                crate::expander::turn(0.0, false, rtl),
                egui::Stroke::new(1.0, egui::Color32::RED),
            )
            .map(|s| s.visual_bounding_rect())
            .ok_or("drawn")
        };
        let (right_way, left_way) = (bounds(false)?, bounds(true)?);
        let off = |want: egui::Rect| (got.min - want.min).length() + (got.max - want.max).length();
        assert!(
            off(right_way) < off(left_way),
            "{direction:?}: closed, pointing right: {got:?} against {right_way:?} and {left_way:?}"
        );
    }
    Ok(())
}

/// Where the theme states no `expander.frame_enabled` the expander outlines nothing, resting
/// or hovered, though it states an outline: no platform outlines a header alone, its body
/// outside (ledger M9-178). material-3 states none of the four structure fields, so egui's own
/// `CollapsingHeader` draws it; ios-13 states none either, and with `arrow_side` patched this
/// crate does.
#[test]
fn an_expander_with_no_stated_frame_outlines_nothing() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    use native_theme_egui::stroke_width_of;
    let sided = "[widgets.expander]\narrow_side = \"leading\"\n";
    for (preset, theme) in [
        (Preset::Ios13, patched_theme(Preset::Ios13, sided)),
        (Preset::Material3, NtTheme::preset(Preset::Material3)),
    ] {
        let r = theme.resolve(&ThemeContext::dark());
        assert_eq!(r.expander.frame_enabled, None, "{preset:?}");
        assert!(
            [
                r.expander.container(WidgetState::NONE),
                r.expander.header(WidgetState::NONE)
            ]
            .iter()
            .any(|part| stroke_width_of(part).is_some_and(|w| w > 0.0)),
            "{preset:?} states no expander outline: the test proves nothing"
        );
        let ctx = installed(&theme);
        ctx.set_theme(egui::Theme::Dark);
        let show = |ui: &mut egui::Ui| {
            Expander::new("Details")
                .default_open(true)
                .show(ui, |ui| ui.label("Body"))
                .header_response
                .rect
        };
        let mut header = egui::Rect::NOTHING;
        let _ = pass(&ctx, at(0.0), |ui| header = show(ui));
        let resting = pass(&ctx, at(0.0), |ui| header = show(ui));
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(header.center())],
            focused: true,
            ..Default::default()
        };
        let _ = pass(&ctx, hover.clone(), |ui| header = show(ui));
        let hovered = pass(&ctx, hover, |ui| header = show(ui));
        for (state, out) in [("resting", &resting), ("hovered", &hovered)] {
            let outlines: Vec<_> = rects(out)
                .into_iter()
                .filter(|r| r.stroke.width > 0.0)
                .map(|r| (r.rect, r.stroke))
                .collect();
            assert!(
                outlines.is_empty(),
                "{preset:?} {state}: the header {header:?} is outlined: {outlines:?}"
            );
        }
    }
    Ok(())
}

/// A widget in an expander's body is drawn in the style the expander was shown in, not in the
/// expander's header cell (round 4 review, item 17 I1): under material-3, which reaches egui's
/// own `CollapsingHeader` (its buttons patched to an outline, as its own are filled), and
/// kde-breeze, which the crate lays out, a `Button` in the open body keeps the base style's
/// button outline.
#[test]
fn a_widget_in_the_body_keeps_the_callers_style() {
    let outlined = "[[widgets.button.rules]]\nstates = []\n\
                    body.stroke = { width = 1.0, color = \"#ff00ff\" }\n";
    for (preset, ctx) in [
        (
            Preset::Material3,
            installed(&patched_theme(Preset::Material3, outlined)),
        ),
        (
            Preset::KdeBreeze,
            installed(&NtTheme::preset(Preset::KdeBreeze)),
        ),
    ] {
        ctx.set_theme(egui::Theme::Dark);
        let mut base = egui::Stroke::NONE;
        let mut button = egui::Rect::NOTHING;
        let mut show = |ui: &mut egui::Ui| {
            base = ui.visuals().widgets.inactive.bg_stroke;
            let _ = Expander::new("Details")
                .default_open(true)
                .show(ui, |ui| button = ui.button("Inside").rect);
        };
        let _ = pass(&ctx, at(0.0), &mut show);
        let out = pass(&ctx, at(0.0), &mut show);
        assert!(
            base.width > 0.0,
            "{preset:?}: the base style outlines a button"
        );
        let outlined = rects(&out)
            .iter()
            .any(|r| r.stroke == base && r.rect.contains(button.center()));
        assert!(
            outlined,
            "{preset:?}: the Button in the body at {button:?} is not outlined in the base \
             style's {base:?}: {:?}",
            rects(&out)
                .iter()
                .filter(|r| r.rect.contains(button.center()))
                .map(|r| r.stroke)
                .collect::<Vec<_>>()
        );
    }
}

/// What lays out a test's button: the `Ui` it is laid out in, and the closure that adds the
/// button to a `Ui`.
type AddButton<'a> = dyn FnMut(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui)) + 'a;

/// The corner radius of the focus ring `ctx` paints in `ring` round the button `add` draws,
/// once the button has the focus: it asks for it in the first pass, and the third pass paints
/// the ring.
fn ring_round_a_focused_button(
    ctx: &egui::Context,
    ring: egui::Color32,
    add: &mut AddButton<'_>,
) -> Option<egui::CornerRadius> {
    let mut asked = false;
    let mut out = None;
    for _ in 0..3 {
        out = Some(pass(ctx, at(0.0), |ui| {
            add(ui, &mut |ui: &mut egui::Ui| {
                let r = ui.button("Inside");
                if !asked {
                    r.request_focus();
                    asked = true;
                }
            })
        }));
    }
    out.as_ref().and_then(|out| {
        rects(out)
            .into_iter()
            .find(|s| s.stroke.color == ring && s.stroke.width > 0.0)
            .map(|s| s.corner_radius)
    })
}

/// A widget focused in the body is ringed at the caller's corner radius, which the body records
/// with `native_set_style_with_ring`, not at the expander scope's: at the root, the radius a
/// button outside any scope is ringed at; inside a `Role::Tab` scope, whose cell has another
/// radius, the radius a button in that scope is ringed at. A plain `Role::Expander` scope and
/// the `Role::Tab` scope each ring at another radius than the base style in at least one
/// preset, or a body that recorded the expander's or the base style would pass. The button is
/// focused by the program, with no key, so each theme's `focus_ring.trigger` is set to `None`,
/// where the ring shows on any focus: the test is of the radius, not of when the ring shows.
/// kde-breeze and adwaita are not among them: their buttons state a ring of their own (N4), so no
/// caller's radius shows there.
#[test]
fn a_widget_focused_in_the_body_is_ringed_at_the_callers_radius() {
    let (mut expander_differs, mut role_differs) = (0, 0);
    for preset in [Preset::Windows11, Preset::Material3, Preset::Ios13] {
        let theme = NtTheme::preset(preset).with_transform(|r| r.focus_ring.trigger = None);
        let colour = native_theme_egui::focus_ring_color(&light(&theme));
        let ring =
            |add: &mut AddButton<'_>| ring_round_a_focused_button(&installed(&theme), colour, add);
        let plain = ring(&mut |ui, add| add(ui));
        let scoped = ring(&mut |ui, add| {
            ui.native_scope(Role::Expander, RoleVariant::Normal, |ui| add(ui));
        });
        let body = ring(&mut |ui, add| {
            let _ = Expander::new("Details")
                .default_open(true)
                .show(ui, |ui| add(ui));
        });
        let in_role = ring(&mut |ui, add| {
            ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| add(ui));
        });
        let body_in_role = ring(&mut |ui, add| {
            ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                let _ = Expander::new("Details")
                    .default_open(true)
                    .show(ui, |ui| add(ui));
            });
        });
        assert!(
            plain.is_some(),
            "{preset:?}: no ring round a focused button"
        );
        assert_eq!(
            body, plain,
            "{preset:?}: the ring in the body is not at the caller's radius"
        );
        assert_eq!(
            body_in_role, in_role,
            "{preset:?}: in a Tab scope, the ring in the body is not at the scope's radius"
        );
        if scoped != plain {
            expander_differs += 1;
        }
        if in_role != plain {
            role_differs += 1;
        }
    }
    assert!(
        expander_differs > 0,
        "no preset gives the expander scope another ring radius than the base style, so this \
         test proves nothing"
    );
    assert!(
        role_differs > 0,
        "no preset gives the Tab scope another ring radius than the base style, so a body \
         recording the base style would pass its case"
    );
}

/// The header's height by the rule every stated row height takes (M9-150), as the showcases
/// compute it, for `r` resolved at the text scale `scale` and drawn on `ctx`: at a text scale of
/// 1 or less `expander.header(NONE)`'s stated height; above 1 at least the title's line box
/// (`Layout::line`) plus the header's own padding above and below: on the painted path each
/// stated side of `expander.header(NONE)`'s padding, the scope's `button_padding.y` where
/// unstated; on egui's own, the scope's `button_padding.y` twice
/// (`egui/src/containers/collapsing_header.rs`).
fn header_rule(r: &Resolved, ctx: &egui::Context, scale: f32) -> Result<f32, String> {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::WidgetState;
    let [_, stated] = r.expander.header(WidgetState::NONE).min_size;
    let stated = stated.ok_or("no stated header height")?;
    if scale <= 1.0 {
        return Ok(stated);
    }
    let layout = Layout::of(r);
    let line = layout.line.ok_or("no line box above a text scale of 1")?;
    Ok(stated.max(line + header_padding(r, ctx)))
}

/// The padding above and below the title ([`header_rule`]).
fn header_padding(r: &Resolved, ctx: &egui::Context) -> f32 {
    let layout = crate::expander::Layout::of(r);
    let mut own = 0.0;
    let _ = pass(ctx, at(0.0), |ui| {
        own = ui
            .native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                ui.spacing().button_padding.y
            })
            .inner;
    });
    if layout.lays_out() {
        layout.padding.top.unwrap_or(own) + layout.padding.bottom.unwrap_or(own)
    } else {
        own + own
    }
}

/// An expander in a row is laid as in a column, its body under its header: on the painted path
/// (kde-breeze; seen beside its header before review egui-b 9, should 3), as egui lays its own
/// `CollapsingHeader` in a vertical child (material-3, whose theme states none of what the crate
/// lays out itself, and with no atlas).
#[test]
fn an_expander_in_a_row_lays_its_body_under_its_header() -> TestResult {
    let contexts = [
        installed(&NtTheme::preset(Preset::KdeBreeze)),
        installed(&NtTheme::preset(Preset::Material3)),
        egui::Context::default(),
    ];
    for (n, ctx) in contexts.iter().enumerate() {
        let mut laid = None;
        for time in [0.0, 1.0, 2.0] {
            let _ = pass(ctx, at(time), |ui| {
                ui.horizontal(|ui| {
                    let shown = Expander::new("Details")
                        .default_open(true)
                        .show(ui, |ui| ui.label("Body").rect);
                    laid = Some((shown.header_response.rect, shown.body_returned));
                });
            });
        }
        let (header, body) = laid.ok_or("laid")?;
        let body = body.ok_or("an open body")?;
        assert!(
            body.top() >= header.bottom(),
            "{n}: {body:?} under {header:?}"
        );
    }
    Ok(())
}

/// `preset` resolved light at the text scale `scale`, and a context with its atlas resolved so.
fn scaled(preset: Preset, scale: f32) -> (Resolved, egui::Context) {
    let theme = NtTheme::preset(preset);
    (
        theme.resolve(&ThemeContext::light().with_text_scale(scale)),
        installed_atlas(&atlas_of(&theme, |ctx| ctx.with_text_scale(scale))),
    )
}

/// At a text scale of 1 the header is `expander.header(NONE)`'s stated height, on the painted
/// path (kde-breeze, adwaita) and on egui's own `CollapsingHeader` (material-3), as the gpui
/// showcase's header is (`geometry::accordion_title`); above 1 it grows by its line box once
/// (`drawn`'s `the_expander_header_grows_by_its_line_box_once`).
#[test]
fn the_header_is_its_stated_height_by_the_row_rule() -> TestResult {
    let mut faults = Vec::new();
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Material3] {
        let (r, ctx) = scaled(preset, 1.0);
        let show = |ui: &mut egui::Ui| {
            Expander::new("Details")
                .show(ui, |ui| ui.label("Body"))
                .header_response
        };
        let _ = response(&ctx, at(0.0), show);
        let (_, header) = response(&ctx, at(0.0), show);
        let want = header_rule(&r, &ctx, 1.0)?;
        if (header.rect.height() - want).abs() > 0.01 {
            faults.push(format!(
                "{preset:?}: the header is {}, want {want}",
                header.rect.height()
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// At a text scale of 1 the painted header is its stated height and its title one line, cut
/// short with egui's ellipsis where it is too long for its column (`TextWrapMode::Truncate`,
/// `epaint/src/text/text_layout_types.rs`; the `…`, `text_layout.rs`), inside the header and
/// clear of a trailing arrow, as egui's own single-line labels truncate; at least as wide as
/// what is left of it where no width is left for the title at all. Above 1 the title wraps
/// inside the header, which is then exactly the taller of the rule's height and the wrapped
/// title with its padding.
#[test]
fn a_long_title_is_one_line_inside_the_stated_header() -> TestResult {
    use native_theme_egui::native_theme::ArrowSide;
    let title = "A title far longer than the narrow column it is shown in";
    for scale in [1.0, 1.5] {
        let (r, ctx) = scaled(Preset::Adwaita, scale);
        assert_eq!(r.expander.arrow_side, Some(ArrowSide::Trailing));
        // 120 points is narrower than the title; 1 point leaves no width for it at all.
        for width in [120.0, 1.0] {
            let show = |ui: &mut egui::Ui| {
                ui.allocate_ui(egui::vec2(width, f32::INFINITY), |ui| {
                    Expander::new(title)
                        .show(ui, |ui| ui.label("Body"))
                        .header_response
                })
                .inner
            };
            let _ = response(&ctx, at(0.0), show);
            let (out, header) = response(&ctx, at(0.0), show);
            let text = flat(&out.shapes)
                .into_iter()
                .find_map(|s| match s {
                    egui::Shape::Text(text) if text.galley.text() == title => Some(text),
                    _ => None,
                })
                .ok_or("no title drawn")?;
            let painted = egui::Rect::from_min_size(text.pos, text.galley.size());
            if scale <= 1.0 {
                assert_eq!(text.galley.rows.len(), 1, "{width}: one line at 1");
                assert!(text.galley.elided, "{width}: cut short at 1");
                assert_eq!(
                    header.rect.height(),
                    header_rule(&r, &ctx, scale)?,
                    "{width}: the stated height at 1"
                );
                assert!(
                    header.rect.x_range().contains(painted.left())
                        && header.rect.x_range().contains(painted.right()),
                    "{width}: {painted:?} across inside {:?}",
                    header.rect
                );
            } else {
                assert!(
                    text.galley.rows.len() > 1,
                    "{width}: the title wraps above 1"
                );
                // the tallest of the stated height, the rule's line box and the wrapped title,
                // each with the header's padding: bounded below by the rule and above by the
                // wrapped title
                let padding = header_padding(&r, &ctx);
                let want = header_rule(&r, &ctx, scale)?.max(painted.height() + padding);
                assert!(
                    (header.rect.height() - want).abs() <= 0.05,
                    "{width}: the header is {}, want {want}",
                    header.rect.height()
                );
                assert!(
                    header.rect.contains_rect(painted),
                    "{width}: {painted:?} inside {:?}",
                    header.rect
                );
            }
            let arrow = Parts::of(&header)
                .and_then(|p| p.get("arrow"))
                .ok_or("no arrow")?;
            assert!(
                painted.right() <= arrow.left(),
                "{scale}, {width}: {painted:?} clear of the arrow {arrow:?}"
            );
        }
    }
    Ok(())
}

/// A title the stated header cuts short shows its whole text under the pointer, as egui's own
/// truncated `Label` does (`egui/src/widgets/label.rs`, `show_tooltip_when_elided`, true by
/// default): adwaita in a 120-point column, the pointer resting on the header past the tooltip
/// delay, paints the full title once, unelided. A title that fits shows none.
#[test]
fn a_cut_title_shows_its_whole_text_on_hover() -> TestResult {
    let long = "A title far longer than the narrow column it is shown in";
    let theme = NtTheme::preset(Preset::Adwaita);
    for (title, tip) in [(long, true), ("Details", false)] {
        let ctx = installed(&theme);
        let show = |ui: &mut egui::Ui| {
            ui.allocate_ui(egui::vec2(120.0, f32::INFINITY), |ui| {
                Expander::new(title)
                    .show(ui, |ui| ui.label("Body"))
                    .header_response
            })
            .inner
        };
        let (_, header) = response(&ctx, at(0.0), show);
        let centre = header.rect.center();
        let mut last = None;
        // the pointer moves onto the header, then rests there past egui's tooltip delay
        for (i, time) in [0.1, 0.2, 5.0, 10.0].into_iter().enumerate() {
            let mut input = at(time);
            if i == 0 {
                input.events = vec![egui::Event::PointerMoved(centre)];
            }
            last = Some(response(&ctx, input, show).0);
        }
        let out = last.ok_or("no pass")?;
        let painted: Vec<bool> = flat(&out.shapes)
            .into_iter()
            .filter_map(|s| match s {
                egui::Shape::Text(text) if text.galley.text() == title => Some(text.galley.elided),
                _ => None,
            })
            .collect();
        // the header's own title, elided where it is cut, and the tooltip's, never elided
        let want = if tip { vec![true, false] } else { vec![false] };
        assert_eq!(painted, want, "{title}: the title's shapes, elided or not");
    }
    Ok(())
}

/// `open` opens or closes the body whatever the pointer does, and `enabled(false)` leaves the
/// header disabled and unclickable: on the painted path, on egui's own and with no atlas.
#[test]
fn the_expander_opens_and_disables_as_told() -> TestResult {
    let own = NtTheme::preset(Preset::Material3);
    let e = light(&own).expander;
    assert!(
        e.arrow_side.is_none()
            && e.arrow_gap.is_none()
            && e.content_indent.is_none()
            && e.frame_enabled.is_none(),
        "material-3 states none of the painted path's four"
    );
    let contexts = [
        ("painted", installed(&NtTheme::preset(Preset::KdeBreeze))),
        ("own", installed(&own)),
        ("bare", bare()),
    ];
    for (path, ctx) in contexts {
        let mut time = 0.0;
        let mut show = |open: Option<bool>,
                        enabled: bool,
                        input: Option<(egui::Pos2, bool)>|
         -> Result<(egui::Response, bool), String> {
            // Far apart, so each pass finds the last one's animation done; a press and its
            // release close, so egui takes them for a click (`InputOptions::max_click_duration`).
            time += if input.is_some() { 0.1 } else { 10.0 };
            let mut raw = at(time);
            if let Some((pos, pressed)) = input {
                raw.events = pointer(pos, pressed).events;
            }
            let mut got = None;
            let _ = pass(&ctx, raw, |ui| {
                let r = Expander::new("Details")
                    .open(open)
                    .enabled(enabled)
                    .show(ui, |ui| ui.label("Body"));
                got = Some((r.header_response, r.body_returned.is_some()));
            });
            got.ok_or_else(|| format!("{path}: the expander was not shown"))
        };
        let (header, shown) = show(None, true, None)?;
        assert!(!shown, "{path}: closed at first");
        let centre = header.rect.center();
        let (header, _) = show(Some(true), true, None)?;
        assert!(header.changed(), "{path}: open(Some(true)) opens it");
        assert!(show(None, true, None)?.1, "{path}: and it stays open");
        let _ = show(Some(true), true, Some((centre, true)))?;
        let (header, _) = show(Some(true), true, Some((centre, false)))?;
        assert!(!header.changed(), "{path}: a click leaves it open");
        assert!(show(None, true, None)?.1, "{path}");
        let (header, _) = show(Some(false), true, None)?;
        assert!(header.changed(), "{path}: open(Some(false)) closes it");
        assert!(!show(None, true, None)?.1, "{path}: and it stays closed");
        let (header, _) = show(None, false, None)?;
        assert!(
            !header.enabled(),
            "{path}: enabled(false) disables the header"
        );
        let _ = show(None, false, Some((centre, true)))?;
        let (header, _) = show(None, false, Some((centre, false)))?;
        assert!(!header.clicked() && !header.changed(), "{path}");
        assert!(
            !show(None, false, None)?.1,
            "{path}: a disabled header is not clicked open"
        );
        // egui senses a press on the widgets the pass before laid out, so one enabled first.
        let _ = show(None, true, None)?;
        let _ = show(None, true, Some((centre, true)))?;
        let (header, _) = show(None, true, Some((centre, false)))?;
        assert!(header.changed(), "{path}: an enabled one is");
    }
    Ok(())
}

/// T3: a clicked hyperlink is visited on the next pass, in `link.label(VISITED)`'s colour.
#[test]
fn a_clicked_hyperlink_is_visited() -> TestResult {
    let visited = egui::Color32::from_rgb(1, 2, 3);
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.link.rules]]\nstates = [\"visited\"]\nlabel.color = \"#010203\"\n",
    );
    assert_eq!(
        crate::links::Look::of(&light(&theme)).visited_text_color,
        Some(visited)
    );
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        let w = links::hyperlink(ui, "Docs", "https://example.org");
        ui.add(w)
    };
    let (_, r) = click(&ctx, add);
    assert!(r.clicked());
    // Away from the link, so it is at rest.
    let away = egui::RawInput {
        events: vec![egui::Event::PointerGone],
        focused: true,
        ..Default::default()
    };
    let _ = response(&ctx, away.clone(), add);
    let (out, r) = response(&ctx, away, add);
    assert!(node(&out, r.id).is_visited());
    let colours: Vec<Option<egui::Color32>> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Text(text) => {
                Some(text.galley.job.sections.first().map(|s| s.format.color))
            }
            _ => None,
        })
        .collect();
    assert_eq!(colours, vec![Some(visited)]);
    Ok(())
}

/// T3: a switch focused with Tab has its track ringed, and no widget paints a ring of its own.
/// Under material-3: kde-breeze's has no ring, its lines show the focus (kde-more.md K1294;
/// `segments::the_switch_outlines_each_state`). The ring is told where the track is laid, after the
/// label a part of a point in, and lies round it on the whole pixels the two are drawn on.
#[test]
fn the_switch_rings_its_track() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("A long label"));
    let _ = response(&ctx, at(0.0), add);
    let _ = response(&ctx, tab(), add);
    let (out, resp) = response(&ctx, at(0.0), add);
    assert!(resp.has_focus());
    let track_fill = crate::switch::Look::of(&r)
        .ok_or("no look")?
        .unchecked_background;
    let track = boxes(&out)
        .into_iter()
        .find(|s| s.fill == track_fill)
        .ok_or("no track")?
        .rect;
    assert!(
        track.width() < resp.rect.width(),
        "the track is not the whole switch"
    );
    let ring = native_theme_egui::focus_ring_color(&r);
    let rings: Vec<egui::Rect> = rects(&out)
        .into_iter()
        .filter(|s| s.stroke.color == ring && s.stroke.width > 0.0)
        .map(|s| on_pixels(s.rect))
        .collect();
    assert_eq!(
        rings,
        vec![track.expand(native_theme_egui::focus_ring_offset(&r))]
    );
    Ok(())
}

// ---- T4: reduced motion ------------------------------------------------------------------------

/// `preset` with an icon set that has no animated indicator, so the spinner paints its arc.
fn arc_theme(preset: Preset) -> NtTheme {
    NtTheme::preset(preset).with_transform(|r| {
        r.icons.set = native_theme_egui::native_theme::icons::IconSet::SfSymbols;
    })
}

/// T4: under reduced motion the thumb reaches its end in the pass of the click, and the painted
/// spinner requests no repaint and paints the same on two passes.
#[test]
fn reduced_motion_holds_still() -> TestResult {
    use crate::switch::{Geometry, Look};
    use native_theme_egui::native_theme::MotionPreference;
    let theme = arc_theme(Preset::KdeBreeze);
    let reduced = |ctx: ThemeContext| ctx.with_motion(MotionPreference::Reduced);
    let r = theme.resolve(&reduced(ThemeContext::light()));
    let (look, g) = (
        Look::of(&r).ok_or("no look")?,
        Geometry::of(&r).ok_or("no geometry")?,
    );
    let ctx = installed_atlas(&atlas_of(&theme, reduced));
    let mut on = false;
    let (out, resp) = click(&ctx, |ui| ui.add(Switch::new(&mut on)));
    assert!(resp.changed());
    let centre = circles(&out)
        .into_iter()
        .find(|c| c.fill == look.thumb_background)
        .ok_or("no thumb")?
        .center;
    // Found by its size: the pointer is still on it, so it is hovered.
    let track = rects(&out)
        .into_iter()
        .find(|s| s.rect.size() == g.track)
        .ok_or("no track")?
        .rect;
    // At the right end: half the track's height in, or flush where the thumb is the taller.
    let half = 0.5 * g.track.y.max(g.thumb);
    assert_eq!(centre.x, track.right() - half);

    let ctx = installed_atlas(&atlas_of(&theme, reduced));
    // egui repaints its first passes itself (the fonts, the first layout).
    for time in [0.0, 0.1, 0.2] {
        let _ = pass(&ctx, at(time), |ui| {
            ui.add(Spinner::new());
        });
    }
    let a = pass(&ctx, at(0.3), |ui| {
        ui.add(Spinner::new());
    });
    let b = pass(&ctx, at(0.9), |ui| {
        ui.add(Spinner::new());
    });
    assert_eq!(flat(&a.shapes), flat(&b.shapes));
    let delay = b
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .ok_or("no root viewport")?
        .repaint_delay;
    assert_eq!(delay, std::time::Duration::MAX);
    Ok(())
}

/// The painted arc: `spinner.diameter` across its outer edge at `spinner.stroke_width`, where the
/// theme states it and no arc of its own (ios-13).
#[test]
fn the_painted_arc_is_the_themes() -> TestResult {
    let theme = arc_theme(Preset::Ios13);
    let s = light(&theme).spinner;
    let ctx = installed(&theme);
    let (out, r) = response(&ctx, at(1.0), |ui| ui.add(Spinner::new()));
    assert_eq!(r.rect.size(), egui::Vec2::splat(s.diameter));
    let lines: Vec<egui::epaint::PathShape> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Path(p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1);
    let line = lines.first().ok_or("no arc")?;
    assert_eq!(line.stroke.width, s.stroke_width);
    let radius = 0.5 * (s.diameter - s.stroke_width);
    for p in &line.points {
        let d = (*p - r.rect.center()).length();
        assert!((d - radius).abs() < 1.0e-3, "{d} != {radius}");
    }
    Ok(())
}

/// Under reduced motion the painted arc stands still at egui's widest sweep, 240°, at every
/// frame; moving, it sweeps as egui's own (`tests::spinner::the_arc_sweeps_as_eguis`).
#[test]
fn a_still_arc_keeps_the_widest_sweep() -> TestResult {
    let ctx = installed_still(&arc_theme(Preset::Ios13));
    let span = |time: f64| -> Result<(usize, f32), String> {
        let (out, r) = response(&ctx, at(time), |ui| ui.add(Spinner::new()));
        let line = flat(&out.shapes)
            .into_iter()
            .find_map(|s| match s {
                egui::Shape::Path(p) => Some(p),
                _ => None,
            })
            .ok_or("no arc")?;
        let angle = |p: egui::Pos2| {
            let v = p - r.rect.center();
            v.y.atan2(v.x)
        };
        let [first, second] = [line.points.first(), line.points.get(1)];
        let step = angle(*second.ok_or("one point")?) - angle(*first.ok_or("no point")?);
        Ok((line.points.len(), step.rem_euclid(std::f32::consts::TAU)))
    };
    let (n, step) = span(0.0)?;
    let swept = step * n as f32;
    assert!(
        (swept.to_degrees() - 240.0).abs() < 0.1,
        "{}",
        swept.to_degrees()
    );
    for time in [0.25, 0.5, 1.0] {
        let (m, other) = span(time)?;
        assert_eq!(m, n);
        assert!((other - step).abs() < 1.0e-4, "{time}: {other} != {step}");
    }
    Ok(())
}

// ---- T5: disabled ------------------------------------------------------------------------------

/// T5: `.enabled(false)` paints the disabled colours and takes no click; on kde-breeze, which
/// dims by colour alone (no `disabled_opacity` below 1), they are painted as stated.
#[test]
fn a_disabled_widget_paints_its_disabled_leaves() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert!(r.switch.disabled_opacity.is_none_or(|o| o == 1.0));
    assert!(r.slider.disabled_opacity.is_none_or(|o| o == 1.0));
    let ctx = installed(&theme);
    let sw = crate::switch::Look::of(&r).ok_or("no switch look")?;
    let mut on = true;
    let (out, resp) = click(&ctx, |ui| ui.add(Switch::new(&mut on).enabled(false)));
    assert!(on && !resp.changed());
    let want = sw
        .disabled_checked_background
        .unwrap_or(sw.checked_background);
    assert!(rects(&out).iter().any(|s| s.fill == want));
    let thumb = sw
        .disabled_checked_thumb_color
        .unwrap_or(sw.thumb_background);
    assert!(circles(&out).iter().any(|c| c.fill == thumb));

    let sl = crate::slider::Look::of(&r);
    let mut value = 40.0;
    let (out, _) = click(&ctx, |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).enabled(false))
    });
    assert_eq!(value, 40.0);
    let rail = sl
        .disabled_track_color
        .or(sl.track_color)
        .ok_or("no rail colour")?;
    let fill = sl
        .disabled_fill_color
        .or(sl.fill_color)
        .ok_or("no fill colour")?;
    let knob = sl
        .disabled_thumb_color
        .or(sl.thumb_color)
        .ok_or("no knob colour")?;
    assert!(rects(&out).iter().any(|s| s.fill == rail));
    assert!(rects(&out).iter().any(|s| s.fill == fill));
    assert!(circles(&out).iter().any(|c| c.fill == knob));
    Ok(())
}

/// The disabled rule (docs/platform-facts.md §2.1.6): adwaita dims by opacity alone, stating
/// no disabled switch colours of its own (its disabled track is its enabled one) and
/// `switch.disabled_opacity` 0.5, so a disabled switch is its
/// enabled self faded as one widget over the window, as libadwaita's `filter: Opacity(..)`
/// fades it: the white thumb stays white on the track and the pair fades over the window
/// (light #fcfcfd, where fading each shape on its own gave #cbdff7). A disabled calling `Ui`
/// disables the widget as `.enabled(false)` does, and fades it as one by its own
/// `disabled_alpha`.
#[test]
fn a_disabled_widget_fades_by_its_disabled_opacity() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let sw = crate::switch::Look::of(&r).ok_or("no look")?;
    assert!(
        sw.disabled_checked_background
            .is_none_or(|c| c == sw.checked_background),
        "adwaita states a disabled track colour of its own"
    );
    assert_eq!(r.switch.disabled_opacity, Some(0.5));
    let ctx = installed(&theme);
    let ground = sw.background.ok_or("no window background")?;
    let on_ground = ground.blend(sw.checked_background);
    let mut on = true;
    let (out, _) = click(&ctx, |ui| ui.add(Switch::new(&mut on).enabled(false)));
    let as_one = ground.lerp_to_gamma(on_ground, 0.5);
    assert!(
        rects(&out).iter().any(|s| s.fill == as_one),
        "{:#?}",
        rects(&out)
    );
    let thumb = ground.lerp_to_gamma(on_ground.blend(sw.thumb_background), 0.5);
    assert!(circles(&out).iter().any(|c| c.fill == thumb));
    assert!(
        [thumb.r(), thumb.g(), thumb.b()]
            .iter()
            .zip([0xfc, 0xfc, 0xfd])
            .all(|(got, want)| got.abs_diff(want) <= 1),
        "{thumb:?}"
    );
    let (out, resp) = click(&ctx, |ui| {
        ui.add_enabled_ui(false, |ui| ui.add(Switch::new(&mut on)))
            .inner
    });
    assert!(on && !resp.changed());
    assert!(
        rects(&out).iter().any(|s| s.fill == as_one),
        "{:#?}",
        rects(&out)
    );
    assert!(circles(&out).iter().any(|c| c.fill == thumb));
    Ok(())
}

/// A disabled switch faded as one fades its track's outline over the track it is drawn inside,
/// not over the window: a translucent outline (windows-11's `#00000037`, material-3's
/// `#1d1b201f`) shows the track through it. On adwaita, which fades by 0.5, with an outline no
/// bundled preset states there.
#[test]
fn a_faded_switch_fades_its_outline_over_its_track() -> TestResult {
    use crate::switch::{Geometry, Look};
    let theme = patched_theme(
        Preset::Adwaita,
        "[[widgets.switch.rules]]\nstates = []\n\
         track.stroke = { width = 1.0, color = \"#00000037\" }\n",
    );
    let r = light(&theme);
    assert_eq!(r.switch.disabled_opacity, Some(0.5));
    let (sw, g) = (
        Look::of(&r).ok_or("no look")?,
        Geometry::of(&r).ok_or("no geometry")?,
    );
    let edge = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0x37);
    assert_eq!(sw.lines.at(false).0, Some(edge));
    let ctx = installed(&theme);
    let ground = sw.background.ok_or("no window background")?;
    let track = sw
        .disabled_unchecked_background
        .unwrap_or(sw.unchecked_background);
    let on_track = ground.blend(track).blend(edge);
    let want = ground.lerp_to_gamma(on_track, 0.5);
    let mut on = false;
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add(Switch::new(&mut on).enabled(false))
    });
    let stroke = rects(&out)
        .into_iter()
        .rev()
        .find(|r| r.rect.size() == g.track)
        .map(|r| r.stroke);
    assert_eq!(stroke, Some(egui::Stroke::new(1.0, want)));
    Ok(())
}

/// A thumb outline as wide as the thumb's radius fills the thumb: the thumb is still drawn, a
/// disc of its diameter in the outline's colour (epaint draws no circle of radius 0).
#[test]
fn a_thumb_outline_as_wide_as_its_radius_fills_the_thumb() -> TestResult {
    use crate::switch::Geometry;
    let stock = Geometry::of(&light(&NtTheme::preset(Preset::KdeBreeze))).ok_or("no geometry")?;
    let width = 0.5 * stock.thumb;
    let theme = patched_theme(
        Preset::KdeBreeze,
        &format!(
            "[[widgets.switch.rules]]\nstates = [\"checked\"]\n\
             thumb.stroke = {{ width = {width:?}, color = \"#ff0000\" }}\n"
        ),
    );
    let ctx = installed(&theme);
    let mut on = true;
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(Switch::new(&mut on)));
    let thumb = circles(&out)
        .into_iter()
        .find(|c| c.fill == egui::Color32::from_rgb(255, 0, 0))
        .map(|c| 2.0 * c.radius);
    assert_eq!(thumb, Some(stock.thumb));
    Ok(())
}

/// The disabled rule on a checked radio button: adwaita states no disabled indicator fill, so
/// a disabled checked radio is its checked self, the checked fill with its dot, faded as one
/// over the window by `radio.disabled_opacity`, not the unchecked circle. kde-breeze dims by
/// colour and states a disabled fill: the circle takes it, painted as stated, with its stated
/// disabled dot.
#[test]
fn a_disabled_checked_radio_is_its_checked_self_faded() -> TestResult {
    use crate::radio_button::Look;
    use native_theme_egui::native_theme::WidgetState;
    // Disabled by its own `.enabled(false)`, and under a disabled `Ui`, whose `disabled_alpha`
    // it is faded by.
    type Add = Box<dyn Fn(&mut egui::Ui) -> egui::Response>;
    let ways: [Add; 2] = [
        Box::new(|ui| ui.add(RadioButton::new(true, "Radio").enabled(false))),
        Box::new(|ui| ui.add_enabled(false, RadioButton::new(true, "Radio"))),
    ];
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    assert_eq!(r.radio.disabled_opacity, Some(0.5));
    let ground = Look::of(&r).background.ok_or("no window background")?;
    let [on, on_dot] = checked_radio_fills(&r, WidgetState::CHECKED)?;
    let fill = ground.blend(on);
    let circle = ground.lerp_to_gamma(fill, 0.5);
    let dot = ground.lerp_to_gamma(fill.blend(on_dot), 0.5);
    let ctx = installed(&theme);
    for add in &ways {
        let (out, _) = click(&ctx, add);
        let shapes = circles(&out);
        assert!(shapes.iter().any(|c| c.fill == circle), "{shapes:#?}");
        assert!(shapes.iter().any(|c| c.fill == dot), "{shapes:#?}");
    }

    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert!(r.radio.disabled_opacity.is_none_or(|o| o == 1.0));
    let disabled = WidgetState::DISABLED | WidgetState::CHECKED;
    let [stated, stated_dot] = checked_radio_fills(&r, disabled)?;
    assert_ne!(
        [stated, stated_dot],
        checked_radio_fills(&r, WidgetState::CHECKED)?
    );
    let ctx = installed(&theme);
    for add in &ways {
        let (out, _) = click(&ctx, add);
        let shapes = circles(&out);
        assert!(shapes.iter().any(|c| c.fill == stated), "{shapes:#?}");
        assert!(shapes.iter().any(|c| c.fill == stated_dot), "{shapes:#?}");
    }
    Ok(())
}

/// A backdrop of the caller's, unlike any preset's window.
const BACKDROP: egui::Color32 = egui::Color32::from_rgb(0x20, 0x40, 0x60);

/// A disabled slider is faded as one over its backdrop, as libadwaita fades the whole widget:
/// the rail over the window, the trailing fill over the rail, the knob over the fill, each
/// faded by `slider.disabled_opacity` over the window and painted at opacity 1, so no shape
/// shows another through it.
#[test]
fn a_disabled_slider_fades_as_one() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let sl = crate::slider::Look::of(&r);
    assert_eq!(r.slider.disabled_opacity, Some(0.5));
    assert_eq!(sl.disabled_fill_color, None);
    let ctx = installed(&theme);
    let ground = sl.background.ok_or("no window background")?;
    let (track, trailing, thumb) = (
        sl.track_color.ok_or("no rail colour")?,
        sl.fill_color.ok_or("no fill colour")?,
        sl.thumb_color.ok_or("no knob colour")?,
    );
    let rail = ground.blend(track);
    let fill = rail.blend(trailing);
    let knob = ground.lerp_to_gamma(ground.blend(thumb), 0.5);
    // Disabled by its own `.enabled(false)`, and under a disabled `Ui`, whose `disabled_alpha`
    // it is faded by.
    type Add = Box<dyn Fn(&mut egui::Ui) -> egui::Response>;
    let ways: [Add; 2] = [
        Box::new(|ui| ui.add(Slider::new(&mut 40.0, 0.0..=100.0).enabled(false))),
        Box::new(|ui| ui.add_enabled(false, Slider::new(&mut 40.0, 0.0..=100.0))),
    ];
    for add in &ways {
        let (out, _) = click(&ctx, add);
        let all = rects(&out);
        for want in [
            ground.lerp_to_gamma(rail, 0.5),
            ground.lerp_to_gamma(fill, 0.5),
        ] {
            assert!(all.iter().any(|s| s.fill == want), "{want:?} in {all:#?}");
        }
        let disc = circles(&out)
            .into_iter()
            .find(|c| c.fill == knob)
            .ok_or_else(|| format!("{knob:?} in {:#?}", circles(&out)))?;
        assert_eq!(
            disc.stroke,
            egui::Stroke::NONE,
            "adwaita's knob has no line"
        );
    }

    // Where the theme says nothing of the knob's line (ios-13) it is egui's, the slider's
    // `Disabled` cell's `inactive` stroke, faded with the slider.
    {
        let theme = NtTheme::preset(Preset::Ios13);
        let r = light(&theme);
        let sl = crate::slider::Look::of(&r);
        assert_eq!(sl.thumb_border_color, None, "the case this covers");
        let opacity = r.slider.disabled_opacity.ok_or("no opacity")?;
        assert!(opacity < 1.0);
        let ground = sl.background.ok_or("no window background")?;
        let ctx = installed(&theme);
        let mut outline = egui::Stroke::NONE;
        let _ = response(&ctx, at(0.0), |ui| {
            ui.native_scope(Role::Slider, RoleVariant::Disabled, |ui| {
                outline = ui.visuals().widgets.inactive.fg_stroke
            })
            .response
        });
        assert!(outline.width > 0.0);
        let ring = ground.lerp_to_gamma(ground.blend(outline.color), opacity);
        let (disc, _) = slider_knob(&ctx, at(0.0), false)?;
        assert_eq!(disc.stroke, egui::Stroke::new(outline.width, ring));
    }

    // A backdrop of the caller's is the ground instead.
    assert_ne!(BACKDROP, ground);
    let rail = BACKDROP.blend(track);
    let (out, _) = click(&ctx, |ui| {
        ui.add(
            Slider::new(&mut 40.0, 0.0..=100.0)
                .enabled(false)
                .backdrop(BACKDROP),
        )
    });
    assert!(
        rects(&out)
            .iter()
            .any(|s| s.fill == BACKDROP.lerp_to_gamma(rail, 0.5))
    );
    Ok(())
}

/// A translucent knob is taken over the backdrop it is faded against, where most of it lies (it
/// is taller than the rail), not over the trailing fill: macos-tahoe's dark knob, translucent,
/// with the slider's `disabled_opacity` set to 0.5 here, since the preset dims a slider by
/// colour alone.
#[test]
fn a_disabled_translucent_knob_fades_over_the_backdrop() -> TestResult {
    let theme = NtTheme::preset(Preset::MacosTahoe)
        .with_transform(|r| r.slider.disabled_opacity = Some(0.5));
    let r = theme.resolve(&ThemeContext::dark());
    let sl = crate::slider::Look::of(&r);
    let g = crate::slider::Geometry::of(&r, 1.0).ok_or("no geometry")?;
    assert_eq!(sl.disabled_thumb_color, None);
    let thumb = sl.thumb_color.ok_or("no knob colour")?;
    assert!(thumb.a() < 255, "macos-tahoe's dark knob is translucent");
    assert!(
        g.thumb.zip(g.rail).is_some_and(|(knob, rail)| knob > rail),
        "{g:?}"
    );
    let ctx = installed(&theme);
    ctx.set_theme(egui::Theme::Dark);
    let ground = sl.background.ok_or("no window background")?;
    let knob = ground.lerp_to_gamma(ground.blend(thumb), 0.5);
    let (out, _) = click(&ctx, |ui| {
        ui.add(Slider::new(&mut 40.0, 0.0..=100.0).enabled(false))
    });
    assert!(
        circles(&out).iter().any(|c| c.fill == knob),
        "{knob:?} in {:#?}",
        circles(&out)
    );
    Ok(())
}

/// D13b: a segmented control under a disabled `Ui` is faded as one widget by the segmented
/// control's own `disabled_opacity` (the scope's `disabled_alpha`) over its backdrop, as the
/// model defines the opacity, for the entire widget (`docs/platform-facts.md` §2.1.6): the group
/// fill and the outline over the backdrop, the dividers and the selected segment's fill over
/// the group, each label over its segment, each faded over the backdrop, painted at opacity 1. In
/// one frame, ios-13's (0.3, which the calling `Ui`'s own `disabled_alpha` of 1 would not have
/// applied; adwaita's and windows-11's boxes: [`a_disabled_control_of_boxes_fades_as_one`]), on
/// the window and on a backdrop of the caller's.
#[test]
fn a_disabled_segmented_control_fades_as_one() -> TestResult {
    for (preset, opacity) in [(Preset::Ios13, 0.3)] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        assert_eq!(
            r.segmented_control.disabled_opacity,
            Some(opacity),
            "{preset:?}"
        );
        let ctx = installed(&theme);
        let look = crate::segmented_control::Look::of(&r);
        let window = look.background.ok_or("no window background")?;
        for (ground, backdrop) in [(window, None), (BACKDROP, Some(BACKDROP))] {
            let mut cell = None;
            let (out, control) = response(&ctx, at(0.0), |ui| {
                cell = Some(
                    ui.native_scope(Role::SegmentedControl, RoleVariant::Normal, |ui| {
                        ui.visuals().clone()
                    })
                    .inner,
                );
                let mut chosen = 0;
                let control = SegmentedControl::new(&mut chosen, ["Day", "Week"]);
                let control = match backdrop {
                    Some(b) => control.backdrop(b),
                    None => control,
                };
                ui.add_enabled(false, control)
            });
            let at_name = format!("{preset:?} on {ground:?}");
            let v = cell.ok_or("the scope was not shown")?;
            let alpha = v.disabled_alpha();
            assert!((alpha - opacity).abs() < 1e-6, "{at_name}: {alpha}");
            let fade = |c: egui::Color32| ground.lerp_to_gamma(c, alpha);
            let group = ground.blend(v.widgets.inactive.weak_bg_fill);
            let stroke = v.widgets.inactive.bg_stroke.color;
            let all = rects(&out);
            let frame = all
                .iter()
                .find(|s| s.rect == control.rect)
                .ok_or_else(|| format!("{at_name}: no frame in {all:#?}"))?;
            assert_eq!(frame.fill, fade(group), "{at_name}: the group");
            assert_eq!(
                frame.stroke.color,
                fade(ground.blend(stroke)),
                "{at_name}: the outline, over the backdrop"
            );
            let parts = Parts::of(&control).ok_or("no parts")?;
            let divider = parts.get("divider_0").ok_or("no divider")?;
            let painted = all.iter().find(|s| s.rect == divider).map(|s| s.fill);
            let stated = r.segmented_control.separator_width;
            assert_eq!(
                divider.width(),
                stated,
                "{at_name}: the stated divider width"
            );
            if stated > 0.0 {
                assert_eq!(
                    painted,
                    Some(fade(group.blend(look.separator.unwrap_or(stroke)))),
                    "{at_name}: the divider, in the separator's fill where stated, over the group"
                );
            } else {
                assert_eq!(painted, None, "{at_name}: a divider 0 wide is not painted");
            }
            let fill_of = |name: &str| -> Result<egui::Color32, String> {
                let rect = parts.get(name).ok_or(format!("no {name}"))?;
                all.iter()
                    .find(|s| s.rect == rect)
                    .map(|s| s.fill)
                    .ok_or(format!("{name} not painted"))
            };
            let selected = group.blend(v.selection.bg_fill);
            assert_eq!(
                fill_of("segment_0")?,
                fade(selected),
                "{at_name}: the selected one"
            );
            assert_eq!(
                fill_of("segment_1")?,
                egui::Color32::TRANSPARENT,
                "{at_name}"
            );
            let label = |text: &str| -> Result<egui::Color32, String> {
                flat(&out.shapes)
                    .into_iter()
                    .find_map(|s| match s {
                        egui::Shape::Text(t) if t.galley.text() == text => Some(t.fallback_color),
                        _ => None,
                    })
                    .ok_or(format!("no {text}"))
            };
            let text = v
                .override_text_color
                .unwrap_or(v.widgets.inactive.fg_stroke.color);
            assert_eq!(label("Week")?, fade(group.blend(text)), "{at_name}");
            assert_eq!(
                label("Day")?,
                fade(selected.blend(v.selection.stroke.color)),
                "{at_name}"
            );
        }
    }
    Ok(())
}

/// The same of a control whose segments are boxes of their own, on adwaita (0.5) and on
/// windows-11 (0.55): the group's fill over the backdrop and the chosen segment's over the
/// group, each faded over the backdrop.
#[test]
fn a_disabled_control_of_boxes_fades_as_one() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    for (preset, opacity) in [(Preset::Adwaita, 0.5_f32), (Preset::Windows11, 0.55)] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let sc = &r.segmented_control;
        assert!(crate::segmented_control::boxes::stated(&r), "{preset:?}");
        assert_eq!(sc.disabled_opacity, Some(opacity), "{preset:?}");
        let fill = |part| native_theme_egui::fill_of(&part, "a fill").ok().flatten();
        let track = fill(sc.track(WidgetState::NONE)).ok_or("no group fill")?;
        let chosen = fill(sc.segment(WidgetState::SELECTED)).ok_or("no chosen fill")?;
        let window = crate::segmented_control::Look::of(&r).background;
        let window = window.ok_or("no window background")?;
        let ctx = installed(&theme);
        for (ground, backdrop) in [(window, None), (BACKDROP, Some(BACKDROP))] {
            let (out, control) = response(&ctx, at(0.0), |ui| {
                let mut chosen = 0;
                let control = SegmentedControl::new(&mut chosen, ["Day", "Week"]);
                let control = match backdrop {
                    Some(b) => control.backdrop(b),
                    None => control,
                };
                ui.add_enabled(false, control)
            });
            let parts = Parts::of(&control).ok_or("no parts")?;
            let fade = |c: egui::Color32| ground.lerp_to_gamma(c, opacity);
            let group = ground.blend(track);
            // the fill painted in `within`, put on whole pixels (`Outline::paint_part`), its edges
            // no further in than a line's width
            let painted = |within: egui::Rect| {
                let near = |s: &egui::epaint::RectShape| {
                    s.fill != egui::Color32::TRANSPARENT
                        && within.expand(0.51).contains_rect(s.rect)
                        && s.rect.expand(1.1).contains_rect(within)
                };
                rects(&out).into_iter().find(near).map(|s| s.fill)
            };
            let name = format!("{preset:?} on {ground:?}");
            assert_eq!(painted(control.rect), Some(fade(group)), "{name}");
            let first = parts.get("segment_0").ok_or("no first segment")?;
            let want = fade(group.blend(chosen));
            assert_eq!(painted(first), Some(want), "{name}: the chosen one");
        }
    }
    Ok(())
}

/// The progress bar is outlined as `progress_bar.track(NONE)`'s stroke states: kde-breeze's 1px
/// in the window text at 20 % inside the bar, adwaita's none not at all.
#[test]
fn the_progress_bar_is_outlined_as_stated() -> TestResult {
    use crate::progress_bar::Bar;
    use native_theme_egui::native_theme::WidgetState;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (width, colour) = Bar::of(&r)
        .outline
        .ok_or("kde-breeze's bar has no outline")?;
    let [_, height] = r.progress_bar.track(WidgetState::NONE).min_size;
    let fill = native_theme_egui::fill_of(&r.progress_bar.fill(WidgetState::NONE), "fill")?
        .ok_or("no progress fill")?;
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0));
    let (out, bar) = response(&ctx, at(0.0), add);
    assert_eq!(Some(bar.rect.height()), height);
    let outline: Vec<_> = rects(&out)
        .into_iter()
        .filter(|r| r.stroke.width > 0.0)
        .collect();
    // the groove's line, and the fill's own (kde.md B3)
    let (line_width, line) = Bar::of(&r)
        .fill_line
        .ok_or("kde-breeze's fill has no line")?;
    assert_eq!(outline.len(), 2, "{outline:#?}");
    // each 1.001 pen centred 0.5 in, the groove's stated inset (probe FP), so 0.0005 past it
    let groove = outline.first().ok_or("no outline")?;
    let reach = |part| pen_reach(&part);
    let (track_reach, fill_reach) = (
        reach(r.progress_bar.track(WidgetState::NONE)),
        reach(r.progress_bar.fill(WidgetState::NONE)),
    );
    assert_eq!(gridded(groove.rect), gridded(bar.rect.expand(track_reach)));
    assert_eq!(groove.stroke, egui::Stroke::new(width, colour));
    let filled = Parts::of(&bar)
        .and_then(|parts| parts.get("fill"))
        .ok_or("no fill part")?;
    let lined = outline.get(1).ok_or("no fill line")?;
    assert_eq!(gridded(lined.rect), gridded(filled.expand(fill_reach)));
    assert_eq!(lined.stroke, egui::Stroke::new(line_width, line));
    assert!(rects(&out).iter().any(|r| r.fill == fill));

    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(Bar::of(&light(&theme)).outline, None);
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), add);
    assert!(rects(&out).iter().all(|r| r.stroke.width == 0.0));
    Ok(())
}

/// kde.md B1, B3 on the screen: down a column of the bar, the groove's line and the fill's own
/// over their fills in Breeze's colours, each fill to its line's centre (kde-more.md K215).
#[test]
fn the_progress_bar_draws_its_lines_as_breeze() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    use pixels::Picture;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let fill_of = |part| native_theme_egui::fill_of(&part, "fill").ok().flatten();
    let groove = fill_of(r.progress_bar.track(WidgetState::NONE)).ok_or("no groove fill")?;
    let fill = fill_of(r.progress_bar.fill(WidgetState::NONE)).ok_or("no progress fill")?;
    let ground = crate::reads::window_background(&r).ok_or("no window background")?;
    let ctx = installed(&theme);
    let mut got = None;
    let out = pass(&ctx, at(0.0), |ui| {
        got = Some(ui.add(ProgressBar::new(0.5).desired_width(200.0)));
    });
    let bar = got.ok_or("the pass ran")?;
    let picture = Picture::of(&ctx, out.shapes);
    let column = |x: f32| -> Vec<egui::Color32> {
        let thin = egui::Rangef::new(x, x).expand(0.25);
        let at = egui::Rect::from_x_y_ranges(thin, bar.rect.y_range());
        picture
            .centres(at)
            .into_iter()
            .map(|p| picture.at(ground, p))
            .filter(|c| *c != ground)
            .collect()
    };
    // compare-egui-2's report, its third part, Breeze 6.8 light: the line's rows over the
    // groove's fill (kde.md B1) and over the progress fill (B3)
    let (groove_line, fill_line) = (
        egui::Color32::from_rgb(0xba, 0xbd, 0xbe),
        egui::Color32::from_rgb(0x84, 0xbc, 0xd9),
    );
    let quarter = bar.rect.width() / 4.0;
    // one step of rounding, the test's rasteriser's
    let near = |a: &egui::Color32, b: &egui::Color32| {
        a.to_array()
            .iter()
            .zip(b.to_array())
            .all(|(a, b)| a.abs_diff(b) <= 1)
    };
    for (x, line, inside) in [
        (bar.rect.left() + quarter, fill_line, fill),
        (bar.rect.right() - quarter, groove_line, groove),
    ] {
        let got = column(x.floor() + 0.5);
        let (first, last) = (got.first(), got.last());
        let middle = got.get(1..got.len().saturating_sub(1)).unwrap_or_default();
        let lined = first
            .zip(last)
            .is_some_and(|(a, b)| near(a, &line) && near(b, &line));
        let filled = !middle.is_empty() && middle.iter().all(|c| near(c, &inside));
        let hex: Vec<_> = got.iter().map(|c| c.to_hex()).collect();
        assert!(lined && filled, "at {x}: {hex:?}");
    }
    Ok(())
}

/// With no `desired_width`, the bar is the `Ui`'s available width, at least
/// `progress_bar.track(NONE)`'s minimum width, where egui's own floor is 96: adwaita's 150 is
/// wider than a 50-point column, kde-breeze's not.
#[test]
fn the_progress_bar_is_at_least_its_min_width() -> TestResult {
    let column = 50.0;
    let mut wider = 0;
    for preset in [Preset::Adwaita, Preset::KdeBreeze] {
        let theme = NtTheme::preset(preset);
        let min = crate::progress_bar::Bar::of(&light(&theme))
            .min_width
            .ok_or("no stated min width")?;
        if min > column {
            wider += 1;
        }
        let ctx = installed(&theme);
        let (_, bar) = response(&ctx, at(0.0), |ui| {
            ui.allocate_ui(egui::vec2(column, f32::INFINITY), |ui| {
                ui.add(ProgressBar::new(0.4))
            })
            .inner
        });
        assert_eq!(bar.rect.width(), min.max(column), "{preset:?}");
    }
    assert_eq!(wider, 1, "one bar wider than the column, one not");
    Ok(())
}

/// The animated bar pulses its fill, and asks for repaints, unless the theme's context reduces
/// motion or the bar is not animated.
#[test]
fn the_animated_progress_bar_pulses_unless_motion_is_reduced() -> TestResult {
    use native_theme_egui::native_theme::{MotionPreference, WidgetState};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let fill =
        native_theme_egui::fill_of(&light(&theme).progress_bar.fill(WidgetState::NONE), "fill")?
            .ok_or("no progress fill")?;
    let moving = |ctx: ThemeContext| ctx;
    let still = |ctx: ThemeContext| ctx.with_motion(MotionPreference::Reduced);
    type Adjust<'a> = &'a dyn Fn(ThemeContext) -> ThemeContext;
    let cases: [(&str, Adjust, bool, bool); 3] = [
        ("moving", &moving, true, true),
        ("moving", &moving, false, false),
        ("reduced", &still, true, false),
    ];
    for (motion, adjust, animate, pulses) in cases {
        let ctx = installed_atlas(&atlas_of(&theme, adjust));
        let add =
            |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0).animate(animate));
        // egui repaints its first passes itself (the fonts, the first layout).
        for time in [0.0, 0.1, 0.2] {
            let _ = response(&ctx, at(time), add);
        }
        // A quarter turn of egui's clock, where its pulse is darkest (`time.cos().abs()`).
        let (out, bar) = response(&ctx, at(std::f64::consts::FRAC_PI_2), add);
        let filled = Parts::of(&bar)
            .and_then(|parts| parts.get("fill"))
            .ok_or("no fill part")?;
        // the fill, inside its part where it ends under its line (kde-more.md K215)
        let painted = rects(&out)
            .into_iter()
            .find(|r| filled.contains_rect(r.rect) && r.fill != egui::Color32::TRANSPARENT)
            .ok_or("the fill is not painted")?
            .fill;
        assert_eq!(painted != fill, pulses, "{animate} {motion}");
        let delay = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .ok_or("no root viewport")?
            .repaint_delay;
        assert_eq!(
            delay == std::time::Duration::ZERO,
            pulses,
            "{animate} {motion}"
        );
    }
    Ok(())
}

fn moved(pos: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(pos)],
        focused: true,
        ..Default::default()
    }
}

/// The slider's rail, fill and knob are the theme's, the hovered knob the fill
/// `slider.thumb(HOVER)` states, whole: kde-breeze's is the resting fill (its hover is the
/// outline's, E8), so one is stated by a patch.
#[test]
fn the_slider_paints_the_themes_knob() -> TestResult {
    use crate::slider::{Geometry, Look};
    use native_theme_egui::native_theme::Color;
    let layer = crate::reads::to_color32(Color::from_srgb8(0xf0, 0xa0, 0x14, 0x80));
    let stock = Look::of(&light(&NtTheme::preset(Preset::KdeBreeze)));
    assert_ne!(stock.thumb_hover_color, Some(layer));
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.slider.rules]]\nstates = [\"hover\"]\nthumb.fill = \"#f0a01480\"\n",
    );
    let r = light(&theme);
    let (sl, g) = (Look::of(&r), Geometry::of(&r, 1.0).ok_or("no geometry")?);
    assert_eq!(sl.thumb_hover_color, Some(layer));
    let (diameter, rail_height) = (g.thumb.ok_or("no knob size")?, g.rail.ok_or("no rail")?);
    let (track, thumb) = (
        sl.track_color.ok_or("no rail colour")?,
        sl.thumb_color.ok_or("no knob colour")?,
    );
    let ctx = installed(&theme);
    let mut value = 50.0;
    let (out, r) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    // K130: the handle's space, 20 across, is the slider's height
    assert_eq!(r.rect.height(), 20.0);
    assert!(diameter < 20.0 && rail_height < 20.0);
    let rail = rects(&out)
        .into_iter()
        .find(|s| s.fill == track)
        .ok_or("no rail")?;
    // the fill ends under the rail's line where the theme's alignment puts it (kde-more.md K215)
    // and the line's centre the groove's stated 0.5 in (probe FP)
    let line = sl.track_line.ok_or("no rail line")?;
    let half = 0.5 * line.line.width;
    let end = crate::indicator::fill_end(line.line.width, line.under, line.inset.unwrap_or(half));
    assert_eq!(rail.rect.height(), rail_height - 2.0 * end);
    assert_ne!(thumb, track);
    let knob = circles(&out)
        .into_iter()
        .find(|c| c.fill == thumb)
        .ok_or("no knob")?;
    assert_eq!(knob.center.x, r.rect.center().x);
    assert_eq!(2.0 * (knob.radius + knob.stroke.width), diameter);
    // Hovered: the stated hover fill, as it is.
    let (out, _) = response(&ctx, moved(knob.center), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    assert!(circles(&out).iter().any(|c| c.fill == layer));
    // A drag to the rail's end sets the range's end.
    let end = egui::pos2(r.rect.right(), r.rect.center().y);
    let _ = response(&ctx, pointer(r.rect.center(), true), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let _ = response(&ctx, moved(end), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    assert_eq!(value, 100.0);
    Ok(())
}

/// E8: where the theme states the knob's outline width, the knob is outlined inside its
/// diameter in the theme's colours: kde-breeze light in `slider.thumb(NONE)`'s stroke at rest,
/// `slider.thumb(HOVER)`'s with the pointer on the knob and while it is dragged, the rest
/// colour with the pointer on the rail off the knob, and, its focus outline stated as #f0a014
/// by a patch (kde-breeze states one colour for hover and focus), #f0a014 while focused and the
/// hover colour while focused with the pointer on the knob (hover wins). On a preset that
/// states no width the outline is the interaction state's `fg_stroke`.
#[test]
fn the_slider_outlines_its_knob_in_the_themes_colours() -> TestResult {
    use crate::slider::{Geometry, Look};
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.slider.rules]]\nstates = [\"focused\"]\n\
         thumb.stroke = { width = 1.0, color = \"#f0a014\" }\n",
    );
    let r = light(&theme);
    let (sl, g) = (Look::of(&r), Geometry::of(&r, 1.0).ok_or("no geometry")?);
    let width = g.outline.ok_or("kde-breeze states no knob outline width")?;
    assert!(width > 0.0);
    let diameter = g.thumb.ok_or("no knob size")?;
    let (rest, hover, focus) = (
        sl.thumb_border_color.ok_or("no rest outline")?,
        sl.thumb_hover_border_color.ok_or("no hover outline")?,
        sl.thumb_focus_border_color.ok_or("no focus outline")?,
    );
    assert_eq!(focus, egui::Color32::from_rgb(0xf0, 0xa0, 0x14));
    assert!(rest != hover && hover != focus && rest != focus);
    let ctx = installed_still(&theme);
    let mut value = 50.0;
    let mut show = |ctx: &egui::Context, input: egui::RawInput| -> Result<_, String> {
        let (out, r) = response(ctx, input, |ui| {
            ui.add(Slider::new(&mut value, 0.0..=100.0))
        });
        let knob = circles(&out).into_iter().next().ok_or("no knob")?;
        assert_eq!(2.0 * (knob.radius + knob.stroke.width), diameter);
        Ok((knob, r))
    };
    let (knob, r) = show(&ctx, at(0.0))?;
    assert_eq!(knob.stroke, egui::Stroke::new(width, rest), "at rest");
    let centre = knob.center;
    let (knob, _) = show(&ctx, moved(centre))?;
    assert_eq!(
        knob.stroke,
        egui::Stroke::new(width, hover),
        "the pointer on the knob"
    );
    let off = egui::pos2(r.rect.left() + 1.0, r.rect.center().y);
    let (knob, _) = show(&ctx, moved(off))?;
    assert_eq!(
        knob.stroke,
        egui::Stroke::new(width, rest),
        "the pointer on the rail"
    );
    // dragged: pressed on the knob, then moved well off the slider across the rail, so the
    // knob stays put and only the drag gives the hover colour
    let _ = show(&ctx, pointer(centre, true))?;
    let below = egui::pos2(centre.x, r.rect.bottom() + 3.0 * knob.radius);
    let (knob, r_dragged) = show(&ctx, moved(below))?;
    assert!(r_dragged.dragged(), "the knob is dragged");
    assert!(
        knob.center.distance(below) > knob.radius + knob.stroke.width,
        "the pointer off the knob"
    );
    assert_eq!(knob.stroke, egui::Stroke::new(width, hover), "dragged");
    let _ = show(&ctx, pointer(below, false))?;
    let away = egui::pos2(r.rect.right() + 50.0, r.rect.bottom() + 50.0);
    let _ = show(&ctx, moved(away))?;
    ctx.memory_mut(|m| m.request_focus(r.id));
    let (knob, _) = show(&ctx, moved(away))?;
    // as wide as the patch states it
    assert_eq!(knob.stroke, egui::Stroke::new(1.0, focus), "focused");
    let (knob, _) = show(&ctx, moved(knob.center))?;
    assert_eq!(
        knob.stroke,
        egui::Stroke::new(width, hover),
        "focused, the pointer on the knob"
    );

    let unstated = Preset::ALL
        .iter()
        .copied()
        .find(|&p| {
            Geometry::of(&light(&NtTheme::preset(p)), 1.0).is_some_and(|g| g.outline.is_none())
        })
        .ok_or("every preset states the knob's outline width")?;
    let ctx = installed(&NtTheme::preset(unstated));
    let mut value = 50.0;
    let mut want = None;
    let (out, _) = response(&ctx, at(0.0), |ui| {
        let r = ui.add(Slider::new(&mut value, 0.0..=100.0));
        want = Some(ui.style().interact(&r).fg_stroke);
        r
    });
    let knob = circles(&out).into_iter().next().ok_or("no knob")?;
    assert_eq!(
        Some(knob.stroke),
        want,
        "{unstated:?}: the state's fg_stroke"
    );
    Ok(())
}

/// The knob of a slider as drawn by one pass on `ctx` with `input`, and the slider's response;
/// `enabled` as `Slider::enabled` takes it.
fn slider_knob(
    ctx: &egui::Context,
    input: egui::RawInput,
    enabled: bool,
) -> Result<(egui::epaint::CircleShape, egui::Response), String> {
    let mut value = 50.0;
    let (out, r) = response(ctx, input, |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).enabled(enabled))
    });
    let knob = circles(&out).into_iter().next().ok_or("no knob")?;
    Ok((knob, r))
}

/// A knob's outline is as wide, and in the colour, as the theme states it for the knob's state:
/// at rest, under the pointer, dragged (the press over the hover), with the focus and disabled
/// (kde-breeze fades no disabled slider), whose widths and colours all differ here; the knob's
/// diameter stays. With the resting width in every state each of them fails but the rest.
#[test]
fn a_knobs_outline_is_as_wide_as_its_state_states() -> TestResult {
    use crate::slider::Geometry;
    let lines = [
        ("", 1.0, egui::Color32::from_rgb(0x10, 0x20, 0x30)),
        (
            "\"focused\"",
            2.0,
            egui::Color32::from_rgb(0x20, 0x30, 0x40),
        ),
        ("\"hover\"", 3.0, egui::Color32::from_rgb(0x30, 0x40, 0x50)),
        (
            "\"pressed\"",
            4.0,
            egui::Color32::from_rgb(0x40, 0x50, 0x60),
        ),
        (
            "\"disabled\"",
            5.0,
            egui::Color32::from_rgb(0x50, 0x60, 0x70),
        ),
    ];
    let theme = patched_theme(Preset::KdeBreeze, &knob_lines(&lines));
    let [rest, focus, hover, press, off] =
        lines.map(|(_, width, color)| egui::Stroke::new(width, color));
    let g = Geometry::of(&light(&theme), 1.0).ok_or("no geometry")?;
    let diameter = g.thumb.ok_or("no knob size")?;
    let ctx = installed_still(&theme);
    let drawn = |input, enabled| -> Result<_, String> {
        let (knob, r) = slider_knob(&ctx, input, enabled)?;
        assert!((2.0 * (knob.radius + knob.stroke.width) - diameter).abs() < 1e-4);
        Ok((knob, r))
    };
    let (knob, r) = drawn(at(0.0), true)?;
    assert_eq!(knob.stroke, rest, "at rest");
    let centre = knob.center;
    let (knob, _) = drawn(moved(centre), true)?;
    assert_eq!(knob.stroke, hover, "under the pointer");
    let _ = drawn(pointer(centre, true), true)?;
    // off the slider across the rail, so that the value stays and the drag has begun
    let below = egui::pos2(centre.x, r.rect.bottom() + diameter);
    let (knob, dragged) = drawn(moved(below), true)?;
    assert!(dragged.dragged(), "the knob is dragged");
    assert_eq!(knob.stroke, press, "dragged");
    let _ = drawn(pointer(below, false), true)?;
    let away = egui::pos2(r.rect.right() + 50.0, r.rect.bottom() + 50.0);
    let _ = drawn(moved(away), true)?;
    ctx.memory_mut(|m| m.request_focus(r.id));
    let (knob, _) = drawn(moved(away), true)?;
    assert_eq!(knob.stroke, focus, "with the focus");
    let (knob, _) = drawn(moved(away), false)?;
    assert_eq!(knob.stroke, off, "disabled");
    Ok(())
}

/// A rule of `slider.thumb` for each of `lines`, a state's name as a patch writes it (none, at
/// rest) with the width and the colour of its line.
fn knob_lines(lines: &[(&str, f32, egui::Color32)]) -> String {
    let rule = |(state, width, c): &(&str, f32, egui::Color32)| {
        let (red, green, blue) = (c.r(), c.g(), c.b());
        format!(
            "[[widgets.slider.rules]]\nstates = [{state}]\n\
             thumb.stroke = {{ width = {width:.1}, color = \"#{red:02x}{green:02x}{blue:02x}\" }}\n"
        )
    };
    lines.iter().map(rule).collect()
}

/// A preset that states no width of the knob's line keeps egui's at rest, and takes the one a
/// rule states for the pointer on the knob, where it once kept egui's too.
#[test]
fn a_knob_with_no_resting_line_takes_the_hovers() -> TestResult {
    use crate::slider::Geometry;
    let unlined = |p: &Preset| {
        let g = Geometry::of(&light(&NtTheme::preset(*p)), 1.0);
        g.is_some_and(|g| g.outline.is_none())
    };
    let preset = Preset::ALL.iter().copied().find(unlined);
    let preset = preset.ok_or("every preset states the knob's outline width")?;
    let color = egui::Color32::from_rgb(0x30, 0x40, 0x50);
    let theme = patched_theme(preset, &knob_lines(&[("\"hover\"", 3.0, color)]));
    let hover = egui::Stroke::new(3.0, color);
    let ctx = installed_still(&theme);
    let (knob, _) = slider_knob(&ctx, at(0.0), true)?;
    assert_ne!(knob.stroke, hover, "{preset:?} at rest");
    let (knob, _) = slider_knob(&ctx, moved(knob.center), true)?;
    assert_eq!(knob.stroke, hover, "{preset:?} under the pointer");
    Ok(())
}

/// S7: a knob outline stated as none (a width of 0) draws no outline at all, egui's own
/// included: the disc is the whole knob, its diameter across. With the pointer on the knob, for
/// which a rule states an outline, that one is drawn, inside the same diameter.
#[test]
fn a_stated_zero_width_draws_no_knob_outline() -> TestResult {
    use crate::slider::{Geometry, Look};
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.slider.rules]]\nstates = []\nthumb.stroke = \"none\"\n\n\
         [[widgets.slider.rules]]\nstates = [\"hover\"]\n\
         thumb.stroke = { width = 1.0, color = \"#f0a014\" }\n",
    );
    let r = light(&theme);
    let hover = Look::of(&r).thumb_hover_border_color;
    let hover = hover.ok_or("no hover outline")?;
    let g = Geometry::of(&r, 1.0).ok_or("no geometry")?;
    assert!(g.outline.is_some_and(|w| w == 0.0), "{g:?}");
    let diameter = g.thumb.ok_or("no knob size")?;
    let ctx = installed_still(&theme);
    let (knob, _) = slider_knob(&ctx, at(0.0), true)?;
    assert_eq!(knob.stroke, egui::Stroke::NONE, "at rest");
    assert_eq!(2.0 * knob.radius, diameter);
    let (knob, _) = slider_knob(&ctx, moved(knob.center), true)?;
    let want = egui::Stroke::new(1.0, hover);
    assert_eq!(knob.stroke, want, "the pointer on the knob");
    assert_eq!(2.0 * (knob.radius + knob.stroke.width), diameter);
    Ok(())
}

/// S7: a disabled knob is outlined in the rest colour, faded as the slider is (here by a
/// `slider.disabled_opacity` of 0.5 over the window), with the pointer on it and the focus
/// requested: hover and focus are ignored. The theme states no line of the disabled knob's own,
/// as kde-breeze does, which would not be faded.
#[test]
fn a_disabled_knob_takes_the_rest_outline_faded() -> TestResult {
    use crate::slider::{Geometry, Look};
    let opacity = 0.5_f32;
    let theme = patched_theme(
        Preset::Material3,
        "[[widgets.slider.rules]]\nstates = []\n\
         thumb.stroke = { width = 1.0, color = \"#334455\" }\n\n\
         [[widgets.slider.rules]]\nstates = [\"hover\"]\n\
         thumb.stroke = { width = 1.0, color = \"#f0a014\" }\n\n\
         [[widgets.slider.rules]]\nstates = [\"focused\"]\n\
         thumb.stroke = { width = 1.0, color = \"#14a0f0\" }\n",
    )
    .with_transform(move |r| r.slider.disabled_opacity = Some(opacity));
    let r = light(&theme);
    let (sl, g) = (Look::of(&r), Geometry::of(&r, 1.0).ok_or("no geometry")?);
    let rest = sl.thumb_border_color.ok_or("no rest outline")?;
    assert_ne!(sl.thumb_hover_border_color, Some(rest));
    assert_ne!(sl.thumb_focus_border_color, Some(rest));
    let width = g.outline.ok_or("no outline width")?;
    let ctx = installed(&theme);
    let ground = sl.background.ok_or("no window background")?;
    let want = egui::Stroke::new(width, ground.lerp_to_gamma(ground.blend(rest), opacity));
    let (knob, r) = slider_knob(&ctx, at(0.0), false)?;
    assert_eq!(knob.stroke, want, "at rest");
    let (knob, _) = slider_knob(&ctx, moved(knob.center), false)?;
    assert_eq!(knob.stroke, want, "the pointer on the knob");
    ctx.memory_mut(|m| m.request_focus(r.id));
    let (knob, _) = slider_knob(&ctx, moved(knob.center), false)?;
    assert_eq!(knob.stroke, want, "the focus requested");
    Ok(())
}

// ---- T6: no hardcoded values -------------------------------------------------------------------

/// The crate's sources outside its tests (`tests.rs`, `tests/`), comments and string literals
/// blanked, each named by its path under `src/`.
fn painting_sources() -> std::io::Result<Vec<(String, String)>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    // Compared by path components, so the skip holds with either separator.
    let skipped = [PathBuf::from("tests.rs"), PathBuf::from("tests")];
    let mut out = Vec::new();
    let mut dirs = vec![src.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            let relative = path.strip_prefix(&src).map_err(std::io::Error::other)?;
            if skipped.iter().any(|s| s.as_path() == relative) {
                continue;
            }
            // Joined by `/` on every OS, as NAMED_LITERALS names the files
            // of a subfolder (`table/resize.rs`); Windows' separator is `\`.
            let name = relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let raw = std::fs::read_to_string(&path)?;
            let code: Vec<&str> = rendered_lines(&raw).into_iter().map(|(_, l)| l).collect();
            out.push((name, blank(&code.join("\n"))));
        }
    }
    Ok(out)
}

/// `code` with every `//` comment and every string literal replaced by spaces.
fn blank(code: &str) -> String {
    let mut out = String::new();
    for line in code.lines() {
        let mut in_string = false;
        let mut escaped = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_string = false;
                }
                out.push(' ');
            } else if c == '"' {
                in_string = true;
                out.push(' ');
            } else if c == '/' && chars.peek() == Some(&'/') {
                break;
            } else {
                out.push(c);
            }
        }
        out.push('\n');
    }
    out
}

/// Every numeric literal in `code`: a digit that does not continue an identifier, with the
/// digits, `.` and `_` after it, a `_` before a type's name (`0.0_f32`) aside. The length of an
/// array (`[f32; 2]`, `[None; 2]`) is none: it counts what the array holds and draws nothing.
fn literals(code: &str) -> Vec<String> {
    let chars: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts = c.is_ascii_digit()
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'));
        if starts {
            let mut j = i;
            while j < chars.len()
                && (chars[j].is_ascii_digit()
                    || chars[j] == '_'
                    || (chars[j] == '.' && chars.get(j + 1).is_some_and(char::is_ascii_digit)))
            {
                j += 1;
            }
            let length = chars.get(j) == Some(&']') && chars[..i].ends_with(&[';', ' ']);
            if !length {
                let literal: String = chars[i..j].iter().collect();
                out.push(literal.trim_end_matches('_').to_owned());
            }
            i = j;
        } else if c.is_alphanumeric() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// T6: the only numeric literals are §2.3's: `0.5`, the identities `0` `1` `0.0` `1.0` (`1`: a
/// texture one row high, the busy bar's bands), egui's spinner constants `240` `8` `128`,
/// egui's slider key step `1.0`, egui's combo-box arrow proportions `0.7` `0.45`, egui's radio
/// dot divisor `3.0`, egui's collapsing-header arrow share `0.75` and egui's slider knob divisor
/// `2.5`; and, each only as the value of its one named constant ([`NAMED_LITERALS`]), an empty
/// drop-down's advances, the calendar's, Qt's mitre limit `2.0`, egui's separator room `6.0`, a
/// menu scroller's step interval `0.050`, the icon widths' grid and Qt's advances' `64.0`, Qt's
/// steps of a pixel size, the
/// 1/1024 px lengths are taken to (frame-pen design §5), the percent in a
/// whole, the spin box's ten steps and its group separators' reach, a selected row's edge
/// share's hundredths, a table row's pieces, Qt's header section sides and sort indicator room
/// (K1117), the passes a text link gives the focus back within, those a line field is taken to
/// hold the focus within across a Tab (K1163), and
/// egui_extras' shrinkage a frame.
#[test]
fn the_crate_hardcodes_no_values() -> std::io::Result<()> {
    let allowed = [
        "0", "1", "0.0", "0.5", "1.0", "240.0", "8", "128", "0.7", "0.45", "3.0", "0.75", "2.5",
    ];
    let mut found = Vec::new();
    let mut named = Vec::new();
    for (file, code) in painting_sources()? {
        for line in code.lines() {
            let own = NAMED_LITERALS.iter().find(|(f, name, value)| {
                let declared = line
                    .trim()
                    .trim_start_matches("pub(super) ")
                    .trim_start_matches("pub(crate) ")
                    .trim_start_matches("pub ");
                file == *f && declared == format!("const {name} = {value};")
            });
            if let Some(entry) = own {
                named.push(*entry);
                continue;
            }
            for literal in literals(line) {
                if !allowed.contains(&literal.as_str()) {
                    found.push(format!("{file}: {literal}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    named.sort_unstable();
    assert_eq!(named, NAMED_LITERALS, "each named constant once");
    assert_eq!(literals("x2 1.5 f32 a_1 0..8"), vec!["1.5", "0", "8"]);
    assert_eq!(
        literals("0.0_f32 [f32; 2] [2.0; 3] (2)"),
        ["0.0", "2.0", "2"]
    );
    Ok(())
}

/// The literals T6 allows only as the value of one named constant, each with its file, in that
/// order: the advances of an "x" an empty drop-down takes (`combo_box::EMPTY_TEXT`), the pause
/// that ends a word typed on WinUI's drop-down (`combo_box::win_ui::WORD_MS`), the
/// calendar's twelve months and seven days (`date_picker`) and its nine rows of dates
/// (`date_picker::actions::ROWS`, kde-more.md K859), the part of its view a page key scrolls
/// GTK's menu by (`menu::scroll::PAGE`, gnome-rows.md GN-89.15), Qt's
/// mitre limit (`marks::MITRE_LIMIT`), egui's separator room
/// (`menu::EGUI_SEPARATOR_SPACING`), the 1/1024 px grid (`indicator::GRID`), how near two places
/// and two widths are one (`part_boxes::PLACE`, `part_boxes::SAME_WIDTH`), how many sides a box
/// has and how many lengths a size (`small_parts::SIDES`, `small_parts::SIZES`),
/// egui's least width of a progress bar
/// (`progress_bar::EGUI_PROGRESS_BAR_FLOOR`), the percent in a whole (`progress_bar::WHOLE`),
/// Qt's documented page step of a slider (`slider::QT_PAGE_STEP`) and its rail's repeat interval
/// (`slider::QT_RAIL_REPEAT_INTERVAL`), the share of its range a key moves AppKit's slider by
/// (`slider::APP_KIT_KEY_SHARE`), GTK's page step (`slider::GTK_PAGE`) and the time between the
/// pages of a held press (`slider::gtk::PAGE_INTERVAL`), a menu scroller's step interval
/// (`menu::scroll::STEP_EVERY`, kde-more.md K1005), the spin box's large step
/// (`spin_box::LARGE`), its ten steps and how GTK's held ones grow (`spin_box::steps`), the reach
/// from zero from which it reads group separators (`spin_box::numbers::GROUPED_FROM`), the
/// milliseconds in a second (`spinner::MS_PER_SECOND`), the hundredths a selected row's edge share is
/// matched to (`table::HUNDREDTHS`), the pieces a table's body row lays in shapes of their own
/// (`table::ROW_PIECES`) and the bar's place among them (`table::BAR`), egui_extras' allowance for a column narrower than its cells used
/// (`table::resize::MAX_SHRINKAGE_PER_FRAME`), the grid a button's and its icon's widths are put on
/// (`text::ICON_GRID`), the steps Qt rounds a font's pixel size to (`text::PIXEL_SIZE_STEPS`, K251),
/// the units of a pixel Qt's advances are in (`text::UNITS_PER_PIXEL`).
const NAMED_LITERALS: [(&str, &str, &str); 40] = [
    ("combo_box.rs", "EMPTY_TEXT: f32", "7.0"),
    ("combo_box/win_ui.rs", "WORD_MS: f64", "1000.0"),
    ("date_picker.rs", "MONTHS: usize", "12"),
    ("date_picker/actions.rs", "ROWS: usize", "9"),
    ("date_picker/grid.rs", "COLUMNS: usize", "7"),
    ("indicator.rs", "GRID: f32", "1024.0"),
    ("line_field.rs", "HELD_PASSES: u64", "2"),
    ("links.rs", "BACK_PASSES: u64", "2"),
    ("marks.rs", "MITRE_LIMIT: f32", "2.0"),
    ("menu.rs", "EGUI_SEPARATOR_SPACING: f32", "6.0"),
    ("menu/scroll.rs", "PAGE: f32", "0.9"),
    ("menu/scroll.rs", "STEP_EVERY: f64", "0.050"),
    ("part_boxes.rs", "PLACE: f32", "0.1"),
    ("part_boxes.rs", "SAME_WIDTH: f32", "0.001"),
    ("progress_bar.rs", "EGUI_PROGRESS_BAR_FLOOR: f32", "96.0"),
    ("progress_bar.rs", "WHOLE: f32", "100.0"),
    ("slider.rs", "APP_KIT_KEY_SHARE: f64", "0.05"),
    ("slider.rs", "GTK_PAGE: f64", "10.0"),
    ("slider.rs", "QT_PAGE_STEP: f64", "10.0"),
    ("slider.rs", "QT_RAIL_REPEAT_INTERVAL: f64", "0.05"),
    ("slider/gtk.rs", "PAGE_INTERVAL: f64", "0.25"),
    ("small_parts.rs", "SIDES: usize", "4"),
    ("small_parts.rs", "SIZES: usize", "2"),
    ("spin_box.rs", "LARGE: f64", "10.0"),
    ("spin_box/numbers.rs", "GROUPED_FROM: f64", "1000.0"),
    ("spin_box/steps.rs", "LARGEST: f64", "10.0"),
    ("spin_box/steps.rs", "ONES_OF_A_KEY: u32", "6"),
    ("spin_box/steps.rs", "PAGE: f64", "10.0"),
    ("spin_box/steps.rs", "SECOND: f64", "2.0"),
    ("spin_box/steps.rs", "TIMES_EACH: u32", "6"),
    ("spinner.rs", "MS_PER_SECOND: f64", "1000.0"),
    ("table.rs", "BAR: usize", "2"),
    ("table.rs", "HUNDREDTHS: f64", "100.0"),
    ("table.rs", "QT_SECTION_SIDES: f32", "12.0"),
    ("table.rs", "QT_SECTION_SORT_INDICATOR: f32", "14.0"),
    ("table.rs", "ROW_PIECES: usize", "5"),
    ("table/resize.rs", "MAX_SHRINKAGE_PER_FRAME: f32", "8.0"),
    ("text.rs", "ICON_GRID: f32", "64.0"),
    ("text.rs", "PIXEL_SIZE_STEPS: f64", "100.0"),
    ("text.rs", "UNITS_PER_PIXEL: f32", "64.0"),
];

// ---- T7: the Tier P promotions are still justified --------------------------------------------

/// egui's `src/` directory, from `cargo metadata` (never a registry path or a version literal).
fn egui_src() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let manifest = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "egui")
        .unwrap()["manifest_path"]
        .as_str()
        .unwrap()
        .to_string();
    Path::new(&manifest).parent().unwrap().join("src")
}

/// T7: each Tier P citation still describes a hardcoded upstream fact; a failure demotes the
/// widget (§1.5).
#[test]
fn the_painted_widgets_are_still_needed() {
    let widgets = egui_src().join("widgets");
    let names: Vec<String> = std::fs::read_dir(&widgets)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_lowercase())
        .collect();
    assert!(names.iter().any(|n| n == "checkbox.rs"), "{names:?}");
    assert!(
        !names
            .iter()
            .any(|n| n.contains("switch") || n.contains("toggle")),
        "egui has a switch now: {names:?}"
    );
    let spinner = std::fs::read_to_string(widgets.join("spinner.rs")).unwrap();
    assert!(spinner.contains("Stroke::new(3.0, color)"));
    assert!(spinner.contains("- 2.0;"));
    // The slider: egui fills its rail in `inactive.bg_fill` and its handle in the bg_fill of
    // the response's state, which `Slider` hands the handle call.
    let slider = std::fs::read_to_string(widgets.join("slider.rs")).unwrap_or_default();
    let slider_core = std::fs::read_to_string(widgets.join("slider_core.rs")).unwrap_or_default();
    assert!(slider_core.contains(concat!(
        "rail_rect,\n",
        "        widget_visuals.inactive.corner_radius,\n",
        "        widget_visuals.inactive.bg_fill,\n",
    )));
    assert!(
        slider.contains(
            "slider_core::paint_handle(ui, &geom, center, ui.style().interact(response));"
        )
    );
    assert!(slider_core.contains(concat!(
        "pub fn paint_handle(ui: &Ui, geom: &SliderGeometry, center: Pos2, ",
        "visuals: &style::WidgetVisuals) {",
    )));
    assert!(slider_core.contains("fill: visuals.bg_fill,"));
    // The switch: egui's check-box style draws no frame round the atoms, so the switch's
    // `WidgetAtom` sets none.
    let theme = std::fs::read_to_string(egui_src().join("theme").join("default_style.rs"))
        .unwrap_or_default();
    let checkbox_style = theme
        .split_once("impl StyleProvider<CheckboxStyle> for DefaultStyle {")
        .and_then(|(_, rest)| rest.split_once("\nimpl "))
        .map_or("", |(body, _)| body);
    assert!(checkbox_style.contains("frame: Frame::new(),"));
    // The drop-down's per-instance change: egui's arrow box is square, an atom beside the
    // selected text's, and raises the content to its height, a row being as tall as its
    // largest atom; its arrow is the triangle `ComboBox` repaints in the stated box.
    let combo =
        std::fs::read_to_string(egui_src().join("containers").join("combo_box.rs")).unwrap();
    assert!(combo.contains(
        "let icon_atom = Atom::paint(Vec2::splat(ui.spacing().icon_width), move |ui, args| {"
    ));
    assert!(combo.contains("WidgetAtom::new((selected_text, icon_atom))"));
    let atoms = std::fs::read_to_string(egui_src().join("atomics").join("container_atom.rs"))
        .unwrap_or_default();
    assert!(atoms.contains("cross_size = cross_size.at_least(size[cross_axis]);"));
    assert!(combo.contains("vec2(rect.width() * 0.7, rect.height() * 0.45),"));
    // The radio button's per-instance change: egui's dot is a third of `icon_width_inner`.
    let radio = std::fs::read_to_string(widgets.join("radio_button.rs")).unwrap();
    assert!(radio.contains("radius: small_icon_rect.width() / 3.0,"));
    // The expander: egui's header puts its title and its arrow by one `indent` (the title after
    // a spacer atom of `indent` less the gap, the gap and no left margin,
    // egui-0.38.0/src/containers/collapsing_header.rs:565-574), the arrow always first and
    // three quarters of its box; its body is `indent` in.
    let collapsing =
        std::fs::read_to_string(egui_src().join("containers").join("collapsing_header.rs"))
            .unwrap_or_default();
    assert!(collapsing.contains("let gap = spacing.icon_spacing;"));
    assert!(collapsing.contains("margin.left = 0;"));
    // its least width, by which a wrapping row wraps the expander: the frame's margin the
    // button padding, at least `interact_size`
    assert!(collapsing.contains("let mut margin = Margin::from(spacing.button_padding);"));
    assert!(collapsing.contains("let mut min_size = spacing.interact_size;"));
    // The progress bar's least width where neither it nor the theme states one: egui's bar
    // takes the room left on the line, at least that floor
    let progress = std::fs::read_to_string(widgets.join("progress_bar.rs")).unwrap_or_default();
    assert!(progress.contains(&format!(
        "ui.available_size_before_wrap().x.at_least({:?})",
        crate::progress_bar::EGUI_PROGRESS_BAR_FLOOR
    )));
    assert!(collapsing.contains(
        "atoms.push_left(Atom::default().atom_size(vec2((spacing.indent - gap).at_least(0.0), 0.0)));"
    ));
    assert!(collapsing.contains("header_response.rect.left() + ui.spacing().indent / 2.0,"));
    assert!(collapsing.contains(&format!(
        "vec2(rect.width(), rect.height()) * {});",
        crate::expander::EGUI_ARROW_SHARE
    )));
    assert!(collapsing.contains("ui.indent(id, |ui| {"));
    // The progress bar's outline: egui's paints only filled rectangles, no stroke round the bar.
    let progress = std::fs::read_to_string(widgets.join("progress_bar.rs")).unwrap();
    assert!(!progress.contains("rect_stroke"));
    assert!(
        progress.contains(".rect_filled(outer_rect, corner_radius, visuals.extreme_bg_color);")
    );
}

// ---- T8: Tier C stays cheap --------------------------------------------------------------------

/// T8: the segmented control allocates and senses nothing itself; every segment is a `Button`,
/// and the one thing it paints is the lines at them, its dividers (D13) and the lines along
/// their bottoms, which egui's `Button` cannot stroke on one side.
#[test]
fn the_segmented_control_is_composed() {
    let raw = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/segmented_control.rs"),
    )
    .unwrap();
    let code = blank(&raw);
    for banned in ["allocate_response", "allocate_exact_size", "Sense::"] {
        assert!(!code.contains(banned), "{banned}");
    }
    assert_eq!(
        code.matches("painter(").count(),
        1,
        "one painter, the lines'"
    );
    assert!(code.contains("outline.paint_lines(painter, inside, &rects);"));
    assert!(code.contains("egui::Button::new(label).selected("));
}

/// The segmented control scope's visuals of `theme`'s atlas, drawn light, read in a `Context`
/// of their own, so that the passes of the control a test draws open no scope beside it (a
/// scope opened before a wrapped control moves the id it keeps its rows under).
fn segmented_visuals(theme: &NtTheme) -> Result<egui::Visuals, String> {
    let ctx = installed(theme);
    let mut visuals = None;
    let _ = pass(&ctx, at(0.0), |ui| {
        visuals = Some(
            ui.native_scope(Role::SegmentedControl, RoleVariant::Normal, |ui| {
                ui.visuals().clone()
            })
            .inner,
        );
    });
    visuals.ok_or_else(|| "the scope was not shown".to_owned())
}

/// The colour the control paints its lines in: the dividers' own fill where the theme states
/// one (`segmented_control.separator(NONE).fill`), else the outline's.
fn segment_lines(r: &Resolved, idle: &egui::style::WidgetVisuals) -> egui::Color32 {
    crate::segmented_control::Look::of(r)
        .separator
        .unwrap_or(idle.bg_stroke.color)
}

/// The segments are `segmented_control.segment_gap` apart where the theme states it, else
/// `segmented_control.separator_width`, each `segmented_control.segment(NONE)`'s minimum height
/// tall where the theme states no segment padding: every preset that keeps its segments in one
/// frame.
#[test]
fn the_segments_are_separator_width_apart() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let (mut gapped, mut fitted) = (0, 0);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        if crate::segmented_control::boxes::stated(&light(&theme)) {
            continue;
        }
        let r = light(&theme);
        let sc = &r.segmented_control;
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| {
            let _ = ui.add(SegmentedControl::new(&mut 0, ["Day", "Week", "Month"]));
        };
        let _ = pass(&ctx, at(0.0), add);
        let out = pass(&ctx, at(0.0), add);
        let update = out
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or("no AccessKit update")?;
        let mut buttons: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::accesskit::Role::RadioButton)
            .filter_map(|(_, node)| node.bounds())
            .collect();
        buttons.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        assert_eq!(buttons.len(), 3, "{preset:?}");
        for pair in buttons.windows(2) {
            if let [a, b] = pair {
                let apart = sc.segment_gap.unwrap_or(sc.separator_width);
                assert_eq!(b.x0 - a.x1, f64::from(apart), "{preset:?}");
            }
        }
        if sc.segment_gap.is_none() && sc.separator_width > 0.0 {
            gapped += 1;
        }
        // No segment padding stated: the scope's, the button's, is narrowed until the segment
        // is its minimum height tall, within egui's layout rounding.
        if crate::segmented_control::Look::of(&r).padded {
            continue;
        }
        fitted += 1;
        let [_, height] = sc.segment(WidgetState::NONE).min_size;
        let want = f64::from(height.ok_or("no segment height")?);
        for b in &buttons {
            let height = b.y1 - b.y0;
            assert!(
                (height - want).abs() < 0.5,
                "{preset:?}: {height} != {want}"
            );
        }
    }
    assert!(gapped > 0 && fitted > 0, "{gapped} gapped, {fitted} fitted");
    Ok(())
}

/// The segments are joined: one frame, the group fill inside an outline in the scope's border
/// colour as wide as the border all round, with a divider in each gap between the segments
/// (D13); no segment strokes itself, and only the outer corners are rounded, to the outline's
/// inner radius. material-3, whose segments are a divider apart.
#[test]
fn the_segments_are_joined() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    assert!(
        r.segmented_control.separator_width > 0.0,
        "the case this covers"
    );
    let visuals = segmented_visuals(&theme)?;
    let (idle, selected) = (visuals.widgets.inactive, visuals.selection.bg_fill);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week", "Month"]));
    let _ = response(&ctx, at(0.0), add);
    let (out, control) = response(&ctx, at(0.0), add);
    let (border, radius) = (idle.bg_stroke, idle.corner_radius);
    let lines = segment_lines(&r, &idle);
    assert!(border.width > 0.0);
    let all = rects(&out);
    let inset = native_theme_egui::convert::u8_from_f32_saturating(border.width);
    let frame: Vec<_> = all.iter().filter(|r| r.rect == control.rect).collect();
    let [frame] = frame.as_slice() else {
        return Err(format!("not one frame in {all:#?}").into());
    };
    assert_eq!(frame.fill, idle.weak_bg_fill);
    assert_eq!(
        frame.stroke,
        egui::Stroke::new(f32::from(inset), border.color)
    );
    assert_eq!(frame.corner_radius, radius);
    let dividers: Vec<_> = all.iter().filter(|r| r.fill == lines).collect();
    assert_eq!(dividers.len(), 2, "{all:#?}");
    let segments: Vec<_> = all
        .iter()
        .filter(|r| r.rect != control.rect && r.fill != lines)
        .collect();
    let [first, middle, last] = segments.as_slice() else {
        return Err(format!("not three segments in {all:#?}").into());
    };
    let inner = control.rect.shrink(border.width);
    for (i, s) in segments.iter().enumerate() {
        assert_eq!(s.stroke.width, 0.0, "segment {i}");
        assert_eq!(s.rect.top(), inner.top(), "segment {i}");
        assert_eq!(s.rect.bottom(), inner.bottom(), "segment {i}");
        let c = s.corner_radius;
        let (left, right) = (i == 0, i == 2);
        let want = |on: bool, r: u8| if on { r - inset } else { 0 };
        assert_eq!(c.nw, want(left, radius.nw), "segment {i}");
        assert_eq!(c.sw, want(left, radius.sw), "segment {i}");
        assert_eq!(c.ne, want(right, radius.ne), "segment {i}");
        assert_eq!(c.se, want(right, radius.se), "segment {i}");
    }
    assert_eq!(first.rect.left(), inner.left());
    assert_eq!(last.rect.right(), inner.right());
    for (pair, divider) in segments.windows(2).zip(&dividers) {
        if let [a, b] = pair {
            assert_eq!(
                b.rect.left() - a.rect.right(),
                r.segmented_control.separator_width
            );
            assert_eq!(divider.rect.left(), a.rect.right());
            assert_eq!(divider.rect.right(), b.rect.left());
        }
    }
    // A segment lays only its own fill over the group: none for the unselected ones at rest,
    // the selected fill for the selected one.
    assert_eq!(first.fill, egui::Color32::TRANSPARENT);
    assert_eq!(middle.fill, selected);
    assert_eq!(last.fill, egui::Color32::TRANSPARENT);
    Ok(())
}

/// D13: under windows-11, whose group fill (`segmented_control.track(NONE).fill`) is
/// translucent, the frame is that fill once and the segments lay only their own fill over it:
/// none for an unselected one, `segmented_control.segment(SELECTED).fill` for the selected one,
/// so the inside of an unselected segment is the group over the window.
#[test]
fn the_windows_11_segments_lie_on_the_group_fill() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    use native_theme_egui::{fill_of, state_fill_of};
    let theme = NtTheme::preset(Preset::Windows11);
    for (scheme, context) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = theme.resolve(&context);
        let sc = &r.segmented_control;
        let group = fill_of(&sc.track(WidgetState::NONE), "track")?.ok_or("no group fill")?;
        assert!(
            group.a() < 255,
            "windows-11 no longer states a translucent group fill"
        );
        let selected = state_fill_of(&sc.segment(WidgetState::SELECTED), "segment")?
            .ok_or("no selected fill")?;
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let add =
            |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week", "Month"]));
        let _ = response(&ctx, at(0.0), add);
        let (out, control) = response(&ctx, at(0.0), add);
        let all = rects(&out);
        // the group ends at the inner edge of its line, 1 wide and outside it
        let inside = on_pixels(control.rect).shrink(1.0);
        let none = egui::Color32::TRANSPARENT;
        let frame: Vec<_> = all
            .iter()
            .filter(|r| r.rect.contains_rect(inside) && r.fill != none)
            .map(|r| (r.rect, r.fill))
            .collect();
        assert_eq!(frame, vec![(inside, group)], "{scheme:?}");
        let parts = Parts::of(&control).ok_or("no parts")?;
        // what fills a segment from side to side, its margins and its line left out
        let fills_of = |name: &str| -> Result<Vec<egui::Color32>, String> {
            let place = on_pixels(parts.get(name).ok_or(format!("no {name}"))?);
            Ok(all
                .iter()
                .filter(|r| {
                    place.contains_rect(r.rect)
                        && r.rect.width() > 0.5 * place.width()
                        && r.rect.height() > 0.5 * place.height()
                        && r.fill != none
                })
                .map(|r| r.fill)
                .collect())
        };
        assert!(fills_of("segment_0")?.is_empty(), "{scheme:?}");
        assert_eq!(fills_of("segment_1")?, vec![selected], "{scheme:?}");
        assert!(fills_of("segment_2")?.is_empty(), "{scheme:?}");
    }
    Ok(())
}

/// D13b: a hovered unselected segment lays `segmented_control.segment(HOVER).fill` over the
/// group as given (`lay_over_group`), not composited over the group a second time: in one frame
/// on material-3, in boxes of their own on adwaita (kde-breeze's segment fades only towards the
/// highlighted one, K34).
#[test]
fn a_hovered_segment_lays_the_hover_over_the_group() -> TestResult {
    for (preset, boxed) in [(Preset::Material3, false), (Preset::Adwaita, true)] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        assert_eq!(
            crate::segmented_control::boxes::stated(&r),
            boxed,
            "{preset:?}"
        );
        let hover = crate::segmented_control::Look::of(&r).hover;
        let hover = hover.ok_or("the preset states no segment hover")?;
        assert!(!hover.is_opaque(), "{preset:?}: the case");
        let ctx = installed_still(&theme);
        let add =
            |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["Day", "Week", "Month"]));
        let (_, control) = response(&ctx, at(0.0), add);
        let week = Parts::of(&control)
            .and_then(|parts| parts.get("segment_1"))
            .ok_or("no segment_1")?;
        let _ = response(&ctx, moved(week.center()), add);
        let (out, _) = response(&ctx, moved(week.center()), add);
        let fill = rects(&out)
            .into_iter()
            .find(|s| on_pixels(s.rect) == on_pixels(week))
            .map(|s| s.fill)
            .ok_or("the segment is not painted")?;
        assert_eq!(fill, hover, "{preset:?}");
    }
    Ok(())
}

/// The labels of the wrapped controls' tests.
const WRAPPED: [&str; 4] = ["Monday", "Tuesday", "Wed", "Thu"];

/// A column width that wraps [`WRAPPED`]'s last two segments on `ctx`: the unwrapped control
/// from its left edge to the middle of its third segment, `with_margin` adding the room its last
/// segment leaves before its right edge.
fn wrapping_width(ctx: &egui::Context, with_margin: bool) -> Result<f32, String> {
    let (_, unwrapped) = response(ctx, at(0.0), |ui| {
        ui.add(SegmentedControl::new(&mut 0, WRAPPED))
    });
    let parts = Parts::of(&unwrapped).ok_or("no parts")?;
    let segment = |i: usize| {
        parts
            .get(&format!("segment_{i}"))
            .ok_or(format!("no segment_{i}"))
    };
    let (first, second, third) = (segment(1)?, segment(2)?, segment(3)?);
    let margin = if with_margin {
        unwrapped.rect.right() - third.right()
    } else {
        0.0
    };
    Ok(first.right() - unwrapped.rect.left() + margin + 0.5 * second.width())
}

/// D13b: wrapped rows on an opaque preset draw as before: every point of the frame's inside that
/// no segment covers -- the gap between the rows, the room the shorter second row leaves, the
/// dividers -- is the line colour. material-3, whose line colour is opaque.
#[test]
fn a_wrapped_controls_uncovered_inside_is_the_line_colour() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    let idle = segmented_visuals(&theme)?.widgets.inactive;
    let ctx = installed(&theme);
    let width = wrapping_width(&ctx, false)?;
    let add = |ui: &mut egui::Ui| {
        ui.allocate_ui(egui::vec2(width, f32::INFINITY), |ui| {
            ui.add(SegmentedControl::new(&mut 0, WRAPPED).wrap())
        })
        .inner
    };
    let _ = response(&ctx, at(0.0), add);
    let (out, control) = response(&ctx, at(0.0), add);
    let line = segment_lines(&r, &idle);
    assert_eq!(line.a(), 255, "material-3's line colour is opaque");
    let inset = native_theme_egui::convert::u8_from_f32_saturating(idle.bg_stroke.width);
    let inside = control.rect.shrink(f32::from(inset));
    let parts = Parts::of(&control).ok_or("no parts")?;
    let segments = (0..WRAPPED.len())
        .map(|i| {
            parts
                .get(&format!("segment_{i}"))
                .ok_or(format!("no segment_{i}"))
        })
        .collect::<Result<Vec<egui::Rect>, String>>()?;
    let [first, _, third, _] = segments.as_slice() else {
        return Err("not four segments".into());
    };
    assert!(third.top() > first.top(), "the control did not wrap");
    let line_shapes: Vec<egui::epaint::RectShape> =
        rects(&out).into_iter().filter(|s| s.fill == line).collect();
    let lines: Vec<egui::Rect> = line_shapes.iter().map(|s| s.rect).collect();
    // Nothing spills outside the rounded outline: a line that reaches a corner of the inside
    // rounds that corner to the outline's inner radius, as a segment there does.
    let inner = idle.corner_radius.nw.saturating_sub(inset);
    assert!(
        inner > 0,
        "material-3's outline has no inner radius, so this proves nothing"
    );
    let on = |a: f32, b: f32| (a - b).abs() <= 1.0;
    let mut cornered = 0;
    for s in &line_shapes {
        let r = s.rect;
        for (here, got) in [
            (
                on(r.left(), inside.left()) && on(r.top(), inside.top()),
                s.corner_radius.nw,
            ),
            (
                on(r.right(), inside.right()) && on(r.top(), inside.top()),
                s.corner_radius.ne,
            ),
            (
                on(r.left(), inside.left()) && on(r.bottom(), inside.bottom()),
                s.corner_radius.sw,
            ),
            (
                on(r.right(), inside.right()) && on(r.bottom(), inside.bottom()),
                s.corner_radius.se,
            ),
        ] {
            if here {
                cornered += 1;
                assert_eq!(
                    got, inner,
                    "a line at the inside's corner, {r:?}, is not rounded"
                );
            }
        }
    }
    assert!(
        cornered > 0,
        "no line reaches a corner of the inside, so this proves nothing"
    );
    let steps = 24_u16;
    let mut missed = Vec::new();
    for i in 0..steps {
        for j in 0..steps {
            let along = |k: u16| (f32::from(k) + 0.5) / f32::from(steps);
            let p = egui::pos2(
                inside.left() + inside.width() * along(i),
                inside.top() + inside.height() * along(j),
            );
            if !segments.iter().chain(&lines).any(|r| r.contains(p)) {
                missed.push(p);
            }
        }
    }
    assert!(
        missed.is_empty(),
        "uncovered and not the line colour: {missed:?}"
    );
    Ok(())
}

/// Two segments of different heights in one centred row are one row: a divider between them.
#[test]
fn segments_of_two_heights_share_a_row() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let theme = NtTheme::preset(Preset::Material3);
    let [_, height] = light(&theme)
        .segmented_control
        .segment(WidgetState::NONE)
        .min_size;
    let height = height.ok_or("no segment height")?;
    let body = light(&theme).typography.body.size_px;
    let ctx = installed(&theme);
    // A label twice the segment's height, or twice the body text where the segment has no least
    // height (kde-breeze's, K28), so its segment is taller than the other.
    let tall = egui::RichText::new("Week").size(2.0 * height.max(body));
    let labels = [egui::WidgetText::from("Day"), tall.into()];
    for wrap in [false, true] {
        let (_, control) = response(&ctx, at(0.0), |ui| {
            let mut selected = 0;
            let control = SegmentedControl::new(&mut selected, labels.clone());
            ui.add(if wrap { control.wrap() } else { control })
        });
        let parts = Parts::of(&control).ok_or("no parts")?;
        let (day, week) = (
            parts.get("segment_0").ok_or("no segment_0")?,
            parts.get("segment_1").ok_or("no segment_1")?,
        );
        assert!(day.height() < week.height(), "{wrap}: {day:?} {week:?}");
        assert!(parts.get("divider_0").is_some(), "{wrap}: {parts:?}");
    }
    Ok(())
}

/// A wrapped control in a `Ui` that is not shown asks egui for no discarded pass, as egui's
/// `Grid` asks for none there; and where egui declines the discard (`max_passes` 1), it asks
/// for a repaint, so the next pass corrects the corners it guessed. In one frame, material-3's:
/// boxes of their own guess no corner.
#[test]
fn a_wrapped_control_corrects_its_guess_once_shown() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    let narrow = |ui: &mut egui::Ui, width: f32| {
        ui.allocate_ui(egui::vec2(width, f32::INFINITY), |ui| {
            ui.add(SegmentedControl::new(&mut 0, WRAPPED).wrap())
        })
        .inner
    };
    let width = wrapping_width(&installed(&theme), false)?;

    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.scope_builder(egui::UiBuilder::new().invisible(), |ui| narrow(ui, width))
            .inner
    });
    assert_eq!(out.platform_output.num_completed_passes, 1, "not shown");

    let ctx = installed(&theme);
    ctx.options_mut(|o| o.max_passes = std::num::NonZeroUsize::MIN);
    // A wide `Ui` first, until egui's own first-pass repaints are over: one row.
    for time in [0.0, 0.1, 0.2, 0.3] {
        let _ = response(&ctx, at(time), |ui| narrow(ui, 2.0 * width));
    }
    let (out, _) = response(&ctx, at(0.4), |ui| narrow(ui, 2.0 * width));
    let delay = |out: &egui::FullOutput| {
        out.viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay)
    };
    assert_eq!(
        delay(&out),
        Some(std::time::Duration::MAX),
        "one row, settled"
    );
    // Narrowed, it wraps: the guess (one row) is wrong, the discard declined, a repaint asked.
    let (out, _) = response(&ctx, at(0.5), |ui| narrow(ui, width));
    assert_eq!(out.platform_output.num_completed_passes, 1);
    assert_eq!(
        delay(&out),
        Some(std::time::Duration::ZERO),
        "a repaint corrects it"
    );
    let (out, control) = response(&ctx, at(0.6), |ui| narrow(ui, width));
    let line = segment_lines(&r, &segmented_visuals(&theme)?.widgets.inactive);
    let corrected = rects(&out)
        .iter()
        .filter(|r| r.rect != control.rect && r.fill != line)
        .any(|r| r.corner_radius.ne > 0 && r.rect.top() < control.rect.center().y);
    assert!(
        corrected,
        "the first row's last segment rounds its top-right corner"
    );
    Ok(())
}

/// A wrapped control rounds the corners its segments share with the outline, row by row, from
/// its first pass on (one discarded pass to learn the rows), and records a divider only
/// between two segments of one row. material-3, which states an outline, rounded corners, and
/// neither the segments' own corners nor the track's padding.
#[test]
fn a_wrapped_control_rounds_its_corners_per_row() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let r = light(&theme);
    // A column as wide as the first two segments and the outline: the last two wrap.
    let width = wrapping_width(&installed(&theme), true)?;
    let add = |ui: &mut egui::Ui| {
        ui.allocate_ui(egui::vec2(width, f32::INFINITY), |ui| {
            ui.add(SegmentedControl::new(&mut 0, WRAPPED).wrap())
        })
        .inner
    };

    let ctx = installed(&theme);
    let first_pass = response(&ctx, at(0.0), add);
    let later_pass = response(&ctx, at(0.0), add);
    let idle = segmented_visuals(&theme)?.widgets.inactive;
    let (border, radius) = (idle.bg_stroke, idle.corner_radius);
    let line = segment_lines(&r, &idle);
    assert!(border.width > 0.0 && radius.nw > 0);
    let inset = native_theme_egui::convert::u8_from_f32_saturating(border.width);
    let inner = |r: u8| r.saturating_sub(inset);
    for (pass_name, (out, control)) in [("first", first_pass), ("later", later_pass)] {
        let all = rects(&out);
        let segments: Vec<_> = all
            .iter()
            .filter(|r| r.rect != control.rect && r.fill != line)
            .collect();
        let s: Vec<egui::Rect> = segments.iter().map(|r| r.rect).collect();
        let [s0, s1, s2, s3] = s.as_slice() else {
            return Err(format!("{pass_name}: not four segments in {all:#?}").into());
        };
        assert_eq!(s0.top(), s1.top(), "{pass_name}: one row");
        assert_eq!(s2.top(), s3.top(), "{pass_name}: one row");
        assert!(s2.top() > s0.bottom(), "{pass_name}: the last two wrap");
        let outline = control.rect.shrink(border.width);
        assert_eq!(s1.right(), outline.right(), "{pass_name}");
        assert!(s3.right() < outline.right() - 1.0, "{pass_name}");
        let want = [
            egui::CornerRadius {
                nw: inner(radius.nw),
                ..egui::CornerRadius::ZERO
            },
            egui::CornerRadius {
                ne: inner(radius.ne),
                ..egui::CornerRadius::ZERO
            },
            egui::CornerRadius {
                sw: inner(radius.sw),
                ..egui::CornerRadius::ZERO
            },
            egui::CornerRadius::ZERO,
        ];
        for (i, (segment, want)) in segments.iter().zip(want).enumerate() {
            assert_eq!(segment.corner_radius, want, "{pass_name}: segment {i}");
        }
        let parts = Parts::of(&control).ok_or("no parts")?;
        for (name, rect) in parts.iter() {
            assert!(
                !name.starts_with("divider_") || rect.min.x <= rect.max.x,
                "{pass_name}: {name} {rect:?}"
            );
        }
        assert!(parts.get("divider_0").is_some(), "{pass_name}");
        assert_eq!(
            parts.get("divider_1"),
            None,
            "{pass_name}: no divider at the wrap"
        );
        assert!(parts.get("divider_2").is_some(), "{pass_name}");
        // The first pass guesses one row and is discarded; once the rows are known, none is.
        let passes = if pass_name == "first" { 2 } else { 1 };
        assert_eq!(
            out.platform_output.num_completed_passes, passes,
            "{pass_name}"
        );
    }
    Ok(())
}

/// adwaita's segmented control is 34 tall, its 28 tall segments 3 in from the edge on every
/// side, as `segmented_control.track(NONE).padding` states (`docs/platform-facts.md` §2.25),
/// and every corner of every segment is 6, `segmented_control.segment(NONE).corners`
/// (libadwaita rounds every toggle, `_toggle-group.scss:29` at libadwaita 1.10.0).
#[test]
fn adwaitas_segmented_control_is_padded_and_its_segments_rounded() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    // each chosen in turn, the one that is painted at rest
    for i in 0..3 {
        let ctx = installed(&theme);
        let (out, control) = response(&ctx, at(0.0), |ui| {
            let mut chosen = i;
            ui.add(SegmentedControl::new(&mut chosen, ["Day", "Week", "Month"]))
        });
        assert_eq!(control.rect.height(), 34.0, "{:?}", control.rect);
        let parts = Parts::of(&control).ok_or("no parts")?;
        let segment = parts
            .get(&format!("segment_{i}"))
            .ok_or(format!("no segment_{i}"))?;
        assert_eq!(segment.top() - control.rect.top(), 3.0, "segment_{i}");
        assert_eq!(control.rect.bottom() - segment.bottom(), 3.0, "segment_{i}");
        let painted = rects(&out)
            .into_iter()
            .find(|s| s.rect == on_pixels(segment) && s.fill != egui::Color32::TRANSPARENT)
            .ok_or(format!("segment_{i} not painted"))?;
        assert_eq!(
            painted.corner_radius,
            egui::CornerRadius::same(6),
            "segment_{i}"
        );
        let first = parts.get("segment_0").ok_or("no segment_0")?;
        let last = parts.get("segment_2").ok_or("no segment_2")?;
        assert_eq!(first.left() - control.rect.left(), 3.0);
        assert_eq!(control.rect.right() - last.right(), 3.0);
    }
    assert_eq!(
        r.segmented_control
            .segment(native_theme_egui::native_theme::WidgetState::NONE)
            .min_size[1],
        Some(28.0)
    );
    Ok(())
}

/// Where the theme states a track padding and no segment corners, an end segment's corners
/// on the outline are concentric with it, the outline's radius less its width and the larger
/// of the two paddings that meet there, and every other corner is square: material-3, which
/// states no segment corners, with a padding of 4, 3, 1 and 2 on the top, right, bottom and
/// left, so that the larger of each two is the top's at the top corners and the side's at the
/// bottom ones.
#[test]
fn unstated_segment_corners_are_concentric_less_the_track_padding() -> TestResult {
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\n\
                 track.padding = { top = 4.0, right = 3.0, bottom = 1.0, left = 2.0 }\n";
    let theme = patched_theme(Preset::Material3, patch);
    let r = light(&theme);
    let look = crate::segmented_control::Look::of(&r);
    assert_eq!(look.segment_radius, None, "the case this covers");
    let idle = segmented_visuals(&theme)?.widgets.inactive;
    let (radius, inset) = (
        idle.corner_radius,
        native_theme_egui::convert::u8_from_f32_saturating(idle.bg_stroke.width),
    );
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week", "Month"]));
    let _ = response(&ctx, at(0.0), add);
    let (out, control) = response(&ctx, at(0.0), add);
    let parts = Parts::of(&control).ok_or("no parts")?;
    let all = rects(&out);
    let inner = |r: u8, pad: u8| r.saturating_sub(inset).saturating_sub(pad);
    assert!(
        [radius.nw, radius.ne, radius.sw, radius.se]
            .iter()
            .all(|&r| inner(r, 4) > 0),
        "the case this covers: {radius:?}"
    );
    let want = [
        egui::CornerRadius {
            nw: inner(radius.nw, 4),
            ne: 0,
            sw: inner(radius.sw, 2),
            se: 0,
        },
        egui::CornerRadius::ZERO,
        egui::CornerRadius {
            nw: 0,
            ne: inner(radius.ne, 4),
            sw: 0,
            se: inner(radius.se, 3),
        },
    ];
    for (i, want) in want.iter().enumerate() {
        let segment = parts
            .get(&format!("segment_{i}"))
            .ok_or(format!("no segment_{i}"))?;
        let painted = all
            .iter()
            .find(|s| s.rect == segment)
            .ok_or(format!("segment_{i} not painted in {all:#?}"))?;
        assert_eq!(painted.corner_radius, *want, "segment_{i}");
    }
    let first = parts.get("segment_0").ok_or("no segment_0")?;
    assert_eq!(first.top() - control.rect.top(), f32::from(inset) + 4.0);
    assert_eq!(first.left() - control.rect.left(), f32::from(inset) + 2.0);
    Ok(())
}

/// D15: a disabled windows-11 segmented control faded as one by 0.55 over the window draws the
/// values `docs/platform-facts.md` §2.25 (`disabled_opacity`) composes: the group #f0f0f0 /
/// #1e1e1e and the edge, composed over the window as the track's outside stroke lays it,
/// #ebebeb / #292929.
#[test]
fn a_disabled_windows_11_segmented_control_fades_as_the_facts_compose() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    for (scheme, group, edge) in [
        (egui::Theme::Light, [0xf0, 0xf0, 0xf0], [0xeb, 0xeb, 0xeb]),
        (egui::Theme::Dark, [0x1e, 0x1e, 0x1e], [0x29, 0x29, 0x29]),
    ] {
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let (out, control) = response(&ctx, at(0.0), |ui| {
            ui.add_enabled(false, SegmentedControl::new(&mut 0, ["Day", "Week"]))
        });
        let all = rects(&out);
        let none = || format!("{scheme:?}: no frame in {all:#?}");
        let line = all.iter().find(|s| s.rect == on_pixels(control.rect));
        let line = line.ok_or_else(none)?;
        // the group ends at the inner edge of its line, 1 wide and outside it
        let inside = on_pixels(control.rect).shrink(1.0);
        let fill = all.iter().find(|s| s.rect == inside).ok_or_else(none)?;
        let rgb = |c: egui::Color32| [c.r(), c.g(), c.b()];
        assert_eq!(rgb(fill.fill), group, "{scheme:?}: the group");
        assert_eq!(line.stroke.width, 1.0, "{scheme:?}");
        assert_eq!(rgb(line.stroke.color), edge, "{scheme:?}: the edge");
    }
    Ok(())
}

/// The layers of `part` that `native_theme_egui::shadow_shape` draws for the box `drawn` as
/// `ctx` tessellates it: its rectangle on whole pixels, its corners, and its fill's and stroke's
/// alpha over its edge, seen within the screen, a top-level `Ui`'s clip; `inset` picks the
/// inner layers.
fn layers_for(
    ctx: &egui::Context,
    part: &native_theme_egui::native_theme::PartStyle,
    drawn: &egui::epaint::RectShape,
    inset: bool,
) -> egui::Shape {
    use egui::emath::GuiRounding as _;
    let ppp = ctx.pixels_per_point();
    let feather = ctx.tessellation_options(|o| {
        if o.feathering {
            o.feathering_size_in_pixels
        } else {
            0.0
        }
    });
    // egui's tessellator ends a frame's fill at its stroke's inner edge
    let (fill, line) = (drawn.fill, drawn.stroke);
    let r = drawn.corner_radius;
    native_theme_egui::shadow_shape(
        drawn.rect.round_to_pixels(ppp),
        [r.nw, r.ne, r.se, r.sw].map(f32::from),
        part.shadows.as_deref().unwrap_or_default(),
        inset,
        native_theme_egui::Under {
            pixels_per_point: ppp,
            feather,
            cover: native_theme_egui::edge_cover(fill, line.width, line, ppp),
            clip: ctx.content_rect(),
        },
    )
}

/// adwaita's framed expander is filled with `expander.container(NONE).fill` and draws the
/// layers of `expander.container(NONE).shadows`, its edge of 1 px and its two shadows
/// (gnome.md 3.21, `docs/platform-facts.md` §2.27), under its frame, as
/// `native_theme_egui::shadow_shape` draws them for the frame's box, in both schemes.
#[test]
fn adwaitas_expander_is_filled_and_casts_both_shadows() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    for (scheme, ctx_of) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = theme.resolve(&ctx_of);
        let rest = native_theme_egui::native_theme::WidgetState::NONE;
        let look = crate::expander::Look::of(&r, rest);
        let fill = look.fill.ok_or("adwaita states no expander fill")?;
        let container = r
            .expander
            .container(native_theme_egui::native_theme::WidgetState::NONE);
        let stated = container.shadows.as_deref().unwrap_or_default();
        assert_eq!(stated.len(), 3, "{scheme:?}: {stated:?}");
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let mut header = None;
        let out = pass(&ctx, at(0.0), |ui| {
            header = Some(Expander::new("Details").show(ui, |_| ()).header_response);
        });
        let header = header.ok_or("no header")?;
        let frame = Parts::of(&header)
            .and_then(|p| p.get("frame"))
            .ok_or("no frame")?;
        let all = flat(&out.shapes);
        let filled = all
            .iter()
            .position(|s| matches!(s, egui::Shape::Rect(b) if b.rect == frame && b.fill == fill))
            .ok_or(format!("{scheme:?}: the frame is not filled {fill:?}"))?;
        let egui::Shape::Rect(b) = &all[filled] else {
            return Err("the frame".into());
        };
        assert_eq!(b.corner_radius, look_radius(&r), "{scheme:?}");
        let cast = layers_for(&ctx, &container, b, false);
        assert!(matches!(cast, egui::Shape::Mesh(_)), "{scheme:?}: {cast:?}");
        let at = all.iter().position(|s| *s == cast).ok_or_else(|| {
            let meshes: Vec<_> = all
                .iter()
                .filter_map(|s| match s {
                    egui::Shape::Mesh(m) => Some((m.calc_bounds(), m.vertices.len())),
                    _ => None,
                })
                .collect();
            let want = match &cast {
                egui::Shape::Mesh(m) => Some((m.calc_bounds(), m.vertices.len())),
                _ => None,
            };
            format!("{scheme:?}: the layers are not drawn: {want:?} in {meshes:?}")
        })?;
        assert!(
            at < filled,
            "{scheme:?}: the layers are painted over the frame"
        );
    }
    Ok(())
}

/// The corner radius adwaita's expander frame is drawn with, the scope's `noninteractive` one
/// (`expander.container(NONE).corners`).
fn look_radius(r: &crate::connector::native_theme::ResolvedTheme) -> egui::CornerRadius {
    egui::CornerRadius::same(native_theme_egui::convert::u8_from_f32_saturating(
        native_theme_egui::radius_of(
            &r.expander
                .container(native_theme_egui::native_theme::WidgetState::NONE),
        )
        .unwrap_or_default(),
    ))
}

// ---- the drop-down -----------------------------------------------------------------------------

/// The square the one arrow a drop-down paints was drawn in, as `side` wide: the theme's
/// `marks.arrow` of `r` (E12), one mesh ([`crate::marks::shape`]), whose bounds are those of the
/// mark drawn in a square of `side` at the pen `combo_box.chevron(NONE)` states, moved; or,
/// where `r` states no arrow, the crate's chevron ([`chevron`]), `CHEVRON_WIDTH` ×
/// `CHEVRON_HEIGHT` of its box.
fn arrow_square(
    ctx: &egui::Context,
    out: &egui::FullOutput,
    r: &Resolved,
    side: f32,
) -> Result<egui::Rect, String> {
    use crate::marks::{CHEVRON_HEIGHT, CHEVRON_WIDTH};
    use native_theme_egui::native_theme::WidgetState;
    let Some(mark) = &r.marks.arrow else {
        let a = chevron(out)?;
        return Ok(egui::Rect::from_center_size(
            a.center(),
            egui::vec2(a.width() / CHEVRON_WIDTH, a.height() / CHEVRON_HEIGHT),
        ));
    };
    let bounds = |shapes: &[egui::Shape]| {
        let meshes: Vec<egui::Rect> = shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Mesh(m) => Some(m.calc_bounds()),
                _ => None,
            })
            .collect();
        // the field's own layers (E10) lie round the field, the arrow with it: not an arrow
        let arrows: Vec<egui::Rect> = meshes
            .iter()
            .filter(|m| !meshes.iter().any(|n| n != *m && m.contains_rect(*n)))
            .copied()
            .collect();
        match arrows.as_slice() {
            [one] => Ok(*one),
            _ => Err(format!("not one arrow: {meshes:?}")),
        }
    };
    let drawn = bounds(&flat(&out.shapes))?;
    let pen = r
        .combo_box
        .chevron(WidgetState::NONE)
        .stroke_width
        .ok_or("no stated chevron pen")?;
    let at = egui::Rect::from_center_size(egui::Pos2::ZERO, egui::Vec2::splat(side));
    let own = crate::marks::shape(
        ctx,
        at,
        mark,
        0.0,
        egui::Stroke::new(pen, egui::Color32::RED),
    )
    .ok_or("a mark this version knows")?;
    let want = bounds(&flat_shape(own))?;
    assert!(
        (drawn.size() - want.size()).length() < 1e-3,
        "the arrow {drawn:?} is not the mark drawn {side} wide, {want:?}"
    );
    Ok(at.translate(drawn.center() - want.center()))
}

/// The one open chevron a drop-down paints (`docs/platform-facts.md` §2.24): a three-point
/// path, not closed and not filled, stroked; its bounding rectangle.
fn chevron(out: &egui::FullOutput) -> Result<egui::Rect, String> {
    let chevrons: Vec<egui::Rect> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Path(p) if p.points.len() == 3 => {
                assert!(!p.closed, "a chevron, not a triangle: {p:?}");
                assert_eq!(p.fill, egui::Color32::TRANSPARENT, "{p:?}");
                assert!(p.stroke.width > 0.0, "{p:?}");
                Some(egui::Rect::from_points(&p.points))
            }
            _ => None,
        })
        .collect();
    match chevrons.as_slice() {
        [one] => Ok(*one),
        _ => Err(format!("not one chevron: {chevrons:?}")),
    }
}

/// The drop-down's stated minimum height (`combo_box.field(NONE)`'s) and its chevron's size
/// (`combo_box.chevron(NONE).size`).
fn drop_down_sizes(r: &Resolved) -> Result<(f32, f32), String> {
    use native_theme_egui::native_theme::{IconStated, WidgetState};
    let c = &r.combo_box;
    let [_, min_height] = c.field(WidgetState::NONE).min_size;
    let chevron = c.chevron(WidgetState::NONE);
    let arrow = chevron
        .stated
        .contains(IconStated::SIZE)
        .then_some(chevron.size)
        .ok_or("no stated chevron size")?;
    Ok((min_height.ok_or("no stated min height")?, arrow))
}

/// The drop-down is as tall as its text and padding, at least its stated minimum height, where
/// egui's square arrow box would make it taller; the arrow keeps the chevron's stated box, its
/// column the stated width. kde-breeze's chevron set to 20px by a patch here, so the case is an
/// arrow box taller than the text's line.
#[test]
fn the_drop_down_is_as_tall_as_its_text() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.combo_box.rules]]\nstates = []\nchevron.size = 20.0\n",
    );
    let r = light(&theme);
    let (min_height, arrow) = drop_down_sizes(&r)?;
    let c = crate::combo_box::Sides::of(&r).ok_or("no sides")?;
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .width(140.0)
            .show_ui(ui, |ui| ui.label("Banana"))
            .response
    };
    let _ = response(&ctx, at(0.0), add);
    let mut line = 0.0;
    let mut padding = egui::Vec2::ZERO;
    let (out, combo) = response(&ctx, at(0.0), |ui| {
        (line, padding) = ui
            .native_scope(Role::ComboBox, RoleVariant::Normal, |ui| {
                let galley = egui::WidgetText::from("Apple").into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Button,
                );
                (galley.size().y, ui.spacing().button_padding)
            })
            .inner;
        add(ui)
    });
    assert!(line < arrow, "the case this covers: {line} < {arrow}");
    let want = (line + 2.0 * padding.y).max(min_height);
    let height = combo.rect.height();
    assert!((height - want).abs() < 0.5, "{height} != {want}");
    assert!((height - min_height).abs() < 0.5, "{height}");
    let a = arrow_square(&ctx, &out, &r, arrow)?;
    // The arrow is centred in its `arrow_area_width` column, which ends the border's width and
    // the field's right padding in from the frame's right edge (Breeze's
    // `MenuButton_IndicatorWidth` column, docs/platform-facts.md §2.24); the text starts the
    // field's left padding inside the border.
    let (Some(right), Some(column), Some(left), Some(border)) =
        (c.right, c.column, c.left, c.border)
    else {
        return Err(format!("kde states the drop-down's sides and arrow column: {c:?}").into());
    };
    // the column `combo_box.arrow_inset` in from the edge, Breeze's line of 1 (K250)
    let centre = combo.rect.right() - c.inset.unwrap_or(border) - right - 0.5 * column;
    assert!((a.center().x - centre).abs() < 1e-3, "{a:?} {centre}");
    assert!((a.center().y - combo.rect.center().y).abs() < 0.5, "{a:?}");
    let text = Parts::of(&combo).and_then(|parts| parts.get("text"));
    assert!(
        text.is_some_and(|text| (text.left() - (combo.rect.left() + border + left)).abs() < 1e-3),
        "{text:?}"
    );
    Ok(())
}

/// kde-breeze's drop-down as the theme states it: its chevron (Breeze's `ArrowSize`) is shorter
/// than the text, so the drop-down is its minimum height tall, and the arrow, Breeze's
/// (`marks.arrow`, K42), is drawn in a square of the chevron's size.
#[test]
fn the_kde_drop_down_is_its_min_height_with_a_chevron() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (min_height, arrow) = drop_down_sizes(&r)?;
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .width(140.0)
            .show_ui(ui, |ui| ui.label("Banana"))
            .response
    };
    let _ = response(&ctx, at(0.0), add);
    let (out, combo) = response(&ctx, at(0.0), add);
    assert!(
        (combo.rect.height() - min_height).abs() < 0.5,
        "{}",
        combo.rect.height()
    );
    assert!(r.marks.arrow.is_some(), "kde-breeze states its arrow");
    let a = arrow_square(&ctx, &out, &r, arrow)?;
    let parts = Parts::of(&combo).ok_or("no parts")?;
    let place = parts.get("arrow").ok_or("no arrow part")?;
    assert!(
        (a.center() - place.center()).length() < 1e-3,
        "{a:?} {place:?}"
    );
    Ok(())
}

/// E5 (the egui part of the 0.8.3 spec; backlog 2613): the drop-down measures its text in the
/// frame egui draws it with, so its text's and its arrow's parts are where egui paints them and
/// the arrow is centred in its stated column: at rest; hovered, on kde-breeze patched with a
/// field outline 1.4 px wide under the pointer and 1 px at rest, whose frame's total margin is
/// 0.4 px wider than at rest (`Frame::apply_stroke_and_expansion_without_layout_shift` takes
/// the outline's width off a margin of whole points, rounded); and with `visuals.button_frame`
/// off, where egui draws no frame and leaves no margin
/// (`egui-0.38.0/src/theme/default_style.rs:74-87`). Test data, no platform's value.
#[test]
fn the_drop_down_measures_its_text_in_the_frame_egui_draws() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.combo_box.rules]]\nstates = []\n\
         field.stroke = { width = 1.0, color = \"#202020\" }\n\n\
         [[widgets.combo_box.rules]]\nstates = [\"hover\"]\n\
         field.stroke = { width = 1.4, color = \"#202020\" }\n",
    );
    let c = crate::combo_box::Sides::of(&light(&theme)).ok_or("no sides")?;
    let (Some(right), Some(column), Some(border)) = (c.right, c.column, c.border) else {
        return Err(
            format!("kde states the drop-down's right side and arrow column: {c:?}").into(),
        );
    };
    let add = |ui: &mut egui::Ui| {
        ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .width(140.0)
            .show_ui(ui, |ui| ui.label("Banana"))
            .response
    };
    let outlined = |out: &egui::FullOutput, width: f32| {
        flat(&out.shapes)
            .into_iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if (r.stroke.width - width).abs() < 1e-6))
    };
    let check = |tag: &str, out: &egui::FullOutput, combo: &egui::Response| -> TestResult {
        let parts = Parts::of(combo).ok_or(format!("{tag}: no parts"))?;
        let text = parts.get("text").ok_or(format!("{tag}: no text part"))?;
        let painted = painted_text(out, "Apple")?;
        let drawn = painted.galley.rect.translate(painted.pos.to_vec2());
        assert!(
            (text.min - drawn.min).length() < 1e-3 && (text.max - drawn.max).length() < 1e-3,
            "{tag}: the text part {text:?} is not where egui paints the text, {drawn:?}"
        );
        let arrow = parts.get("arrow").ok_or(format!("{tag}: no arrow part"))?;
        let r = light(&theme);
        let (_, side) = drop_down_sizes(&r)?;
        let chevron = arrow_square(&combo.ctx, out, &r, side)?;
        assert!(
            (chevron.center() - arrow.center()).length() < 1e-3,
            "{tag}: the arrow part {arrow:?} is not round the chevron, {chevron:?}"
        );
        // Within egui's own grid: the arrow's box egui hands the painter ends 7.4125 px inside
        // the button under the 7.4 px margin, its content's width on the 1/32 grid egui lays
        // a `Ui` out on (`emath::GUI_ROUNDING`; measured here, hovered).
        // the column `combo_box.arrow_inset` in from the edge, Breeze's line of 1 (K250)
        let centre = combo.rect.right() - c.inset.unwrap_or(border) - right - 0.5 * column;
        assert!(
            (chevron.center().x - centre).abs() <= egui::emath::GUI_ROUNDING,
            "{tag}: {chevron:?}, centred at {}, is not centred at {centre}",
            chevron.center().x
        );
        Ok(())
    };
    let ctx = installed(&theme);
    let _ = response(&ctx, at(0.0), add);
    let (out, combo) = response(&ctx, at(0.0), add);
    assert!(outlined(&out, 1.0), "at rest, the 1 px outline");
    check("at rest", &out, &combo)?;
    let over = combo.rect.center();
    let _ = response(&ctx, pointer(over, false), add);
    let (out, combo) = response(&ctx, pointer(over, false), add);
    assert!(combo.hovered(), "the case: the drop-down is hovered");
    assert!(outlined(&out, 1.4), "the case: the hovered 1.4 px outline");
    check("hovered", &out, &combo)?;
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let frameless = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .style_patch(|s| s.visuals.button_frame = false)
        .build()?;
    let ctx = installed_atlas(&frameless);
    let _ = response(&ctx, at(0.0), add);
    let (out, combo) = response(&ctx, at(0.0), add);
    assert!(
        !outlined(&out, 1.0),
        "the case: no frame with `button_frame` off"
    );
    check("button_frame off", &out, &combo)
}

/// The `TEXT` shape a pass painted.
fn painted_text(out: &egui::FullOutput, text: &str) -> Result<egui::epaint::TextShape, String> {
    flat(&out.shapes)
        .into_iter()
        .find_map(|s| match s {
            egui::Shape::Text(shape) if shape.galley.job.text == text => Some(shape),
            _ => None,
        })
        .ok_or(format!("no painted text {text:?}"))
}

/// The drop-down's label size (`combo_box.label(NONE)`'s) and the body text's.
fn drop_down_and_body_size(r: &Resolved) -> (f32, f32) {
    use native_theme_egui::native_theme::WidgetState;
    (
        r.combo_box.label(WidgetState::NONE).size_px,
        r.typography.body.size_px,
    )
}

/// A drop-down's selected text in the room it is laid out in, as egui lays it out in the `Ui`
/// it is in (`egui-0.37.0/src/containers/combo_box.rs:365`): a vertical `Ui` wraps a text
/// longer than the room, a horizontal one keeps it on one line and widens the drop-down to it
/// (`egui-0.37.0/src/ui.rs:615-632`), and truncated it is one line cut to the room, ended by
/// an ellipsis, with the atlas installed and without. A room narrower than the drop-down's
/// minimum width, `spacing.combo_width` (`combo_box.field(NONE)`'s minimum width), lays the
/// text out in that width, which egui gives the content at least (`combo_box_dyn`,
/// `egui-0.37.0/src/atomics/container_atom.rs`, `ContainerAtom::measure`). With the atlas, the
/// text's part is the rectangle egui paints the text in, on kde-breeze, on material-3, whose
/// drop-down font is not its Body font, and on macos-monterey with a field line of half a point,
/// which leaves the frame's total margin (`Frame::total_margin`, which egui lays the content out
/// by) off its padding.
#[test]
fn a_truncated_drop_down_keeps_to_its_room() -> TestResult {
    const ROOM: f32 = 160.0;
    const TEXT: &str = "an installed icon theme whose name runs longer than the room";
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Case {
        Vertical,
        Narrow,
        Horizontal,
    }
    // Where egui paints the text: its galley's rectangle at the shape's position.
    let painted_rect =
        |text: &egui::epaint::TextShape| text.galley.rect.translate(text.pos.to_vec2());
    let same = |a: egui::Rect, b: egui::Rect| {
        (a.min - b.min).length() < 1e-3 && (a.max - b.max).length() < 1e-3
    };
    let (label, body) = drop_down_and_body_size(&light(&NtTheme::preset(Preset::Material3)));
    assert_ne!(
        label, body,
        "the case material-3 covers: a drop-down font that is not Body's"
    );
    let lined = patched_theme(
        Preset::MacosMonterey,
        "[[widgets.combo_box.rules]]\nstates = []\n\
         field.stroke = { width = 0.5, color = \"#808080\" }\n",
    );
    let border = crate::combo_box::Sides::of(&light(&lined))
        .and_then(|s| s.border)
        .ok_or("the patched field has no border")?;
    assert!(
        border.fract() != 0.0,
        "the case the patch covers: a border off the whole point"
    );
    for (preset, theme) in [
        (Preset::KdeBreeze, NtTheme::preset(Preset::KdeBreeze)),
        (Preset::Material3, NtTheme::preset(Preset::Material3)),
        (Preset::MacosMonterey, lined),
    ] {
        for (name, ctx) in [("installed", installed(&theme)), ("bare", bare())] {
            for case in [Case::Vertical, Case::Narrow, Case::Horizontal] {
                for truncate in [false, true] {
                    let tag = format!("{preset:?} {name} {case:?} truncate {truncate}");
                    let mut room = 0.0;
                    let mut min_width = 0.0;
                    let mut add = |ui: &mut egui::Ui| {
                        min_width = ui.spacing().combo_width;
                        room = if case == Case::Narrow {
                            0.5 * min_width
                        } else {
                            ROOM
                        };
                        let layout = if case == Case::Horizontal {
                            egui::Layout::left_to_right(egui::Align::Center)
                        } else {
                            egui::Layout::top_down(egui::Align::Min)
                        };
                        ui.allocate_ui_with_layout(egui::vec2(room, 100.0), layout, |ui| {
                            let combo = ComboBox::from_id_salt("icons").selected_text(TEXT);
                            let combo = if truncate { combo.truncate() } else { combo };
                            combo.show_ui(ui, |ui| ui.label("Adwaita")).response
                        })
                        .inner
                    };
                    let _ = response(&ctx, at(0.0), &mut add);
                    let (out, combo) = response(&ctx, at(0.0), &mut add);
                    let text = painted_text(&out, TEXT)?;
                    let rows = text.galley.rows.len();
                    if case == Case::Narrow {
                        if min_width <= 0.0 {
                            // no least width (kde-breeze's, U79): no room is narrower than it
                            continue;
                        }
                        assert!(room < min_width, "{tag}: the case this covers");
                    }
                    if truncate {
                        assert!(text.galley.elided, "{tag}: the text is not cut");
                        assert_eq!(rows, 1, "{tag}: one line");
                    } else if case == Case::Horizontal {
                        assert!(
                            !text.galley.elided && rows == 1,
                            "{tag}: one whole line, {rows} row(s)"
                        );
                        assert!(
                            combo.rect.width() > room,
                            "{tag}: {:?} is not widened past its room, {room}",
                            combo.rect
                        );
                    } else {
                        assert!(rows > 1, "{tag}: the case this covers, a wrapped text");
                    }
                    if truncate && case == Case::Horizontal {
                        // the room, or the minimum width where that is wider (material-3's)
                        let most = room.max(min_width);
                        assert!(
                            combo.rect.width() <= most + 1e-3,
                            "{tag}: {:?} is wider than its room, {most}",
                            combo.rect
                        );
                    }
                    if name == "installed" {
                        let part = Parts::of(&combo)
                            .and_then(|parts| parts.get("text"))
                            .ok_or(format!("{tag}: no text part"))?;
                        let drawn = painted_rect(&text);
                        assert!(
                            same(part, drawn),
                            "{tag}: the text part {part:?} is not where egui paints the text, {drawn:?}"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// The drop-down's selected text and its popup's items are drawn in the drop-down label's size
/// (B3): egui 0.37 draws both with `ButtonStyle`'s font, the scope's `override_font_id` before
/// Body (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`), and the
/// popup takes the role's style (`ComboBox::popup_style`). material-3, whose drop-down font is
/// not its Body font.
#[test]
fn the_drop_down_and_its_items_take_the_drop_down_font() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let (label, body) = drop_down_and_body_size(&light(&theme));
    assert_ne!(label, body, "the case this covers");
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .show_ui(ui, |ui| {
                let _ = ui.selectable_label(false, "Banana");
                ui.label("Cherry")
            })
            .response
    };
    let _ = click(&ctx, add);
    let (out, _) = response(&ctx, idle(), add);
    for text in ["Apple", "Banana", "Cherry"] {
        let shape = painted_text(&out, text)?;
        let sizes: Vec<f32> = shape
            .galley
            .job
            .sections
            .iter()
            .map(|s| s.format.font_id.size)
            .collect();
        assert_eq!(sizes, [label], "{text}");
    }
    Ok(())
}

// ---- M7-22: parts of widgets no longer drawn -----------------------------------------------------

const WIDGETS: usize = 9;

/// Widget `i` of every widget of the crate: switch, slider, spinner, segmented control, link,
/// hyperlink, combo box, radio button, button.
fn one_widget(ui: &mut egui::Ui, i: usize) -> egui::Response {
    match i {
        0 => ui.add(Switch::new(&mut true).label("Wi-Fi")),
        1 => ui.add(Slider::new(&mut 40.0, 0.0..=100.0)),
        2 => ui.add(Spinner::new()),
        3 => ui.add(SegmentedControl::new(&mut 0, ["Day", "Week"])),
        4 => {
            let link = links::link(ui, "Link");
            ui.add(link)
        }
        5 => {
            let hyperlink = links::hyperlink(ui, "Docs", "https://example.org");
            ui.add(hyperlink)
        }
        6 => {
            ComboBox::from_id_salt("fruit")
                .selected_text("Apple")
                .show_ui(ui, |ui| ui.label("Banana"))
                .response
        }
        7 => ui.add(RadioButton::new(true, "Radio")),
        _ => ui.add(Button::new("Bold").kind(ButtonKind::Tool).selected(true)),
    }
}

/// The widgets of `one_widget` and a progress bar under ids salted with `pass_nr`, and an
/// expander under one id: egui's `CollapsingHeader` keeps a state per header id itself
/// (`egui/src/containers/collapsing_header.rs:39`, `:187`).
fn churning_pass(ctx: &egui::Context, pass_nr: usize) {
    let _ = pass(ctx, idle(), |ui| {
        ui.push_id(pass_nr, |ui| {
            for i in 0..WIDGETS {
                let _ = one_widget(ui, i);
            }
            ui.add(ProgressBar::new(0.4));
        });
        let _ = Expander::new("Details").show(ui, |_| ());
    });
}

/// M7-22: a widget whose id changes every pass leaves no `Parts` behind: the `Context`'s data
/// holds as many entries after 200 such passes as after the first two, and the parts kept are
/// those of the last two passes' widgets.
#[test]
fn parts_of_widgets_no_longer_drawn_are_not_kept() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    churning_pass(&ctx, 0);
    let per_pass = crate::parts::stored(&ctx);
    churning_pass(&ctx, 1);
    let early = ctx.data(|d| d.len());
    for pass_nr in 2..200 {
        churning_pass(&ctx, pass_nr);
        assert_eq!(crate::parts::stored(&ctx), 2 * per_pass, "pass {pass_nr}");
    }
    assert_eq!(ctx.data(|d| d.len()), early);
}

/// M7-22: a widget's parts answer through the pass after the one that drew it, and not once
/// two passes that drew other widgets of the crate have gone by without it.
#[test]
fn parts_answer_until_two_passes_go_by_without_the_widget() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (_, drawn) = response(&ctx, idle(), |ui| {
        ui.push_id("gone", |ui| ui.add(Switch::new(&mut true)))
            .inner
    });
    let parts = Parts::of(&drawn).ok_or("no parts after the pass that drew it")?;
    assert!(parts.get("thumb").is_some());
    let other = |ui: &mut egui::Ui| {
        ui.push_id("kept", |ui| ui.add(Switch::new(&mut true)))
            .inner
    };
    let mut during = None;
    let _ = pass(&ctx, idle(), |ui| {
        let _ = other(ui);
        during = Some(Parts::of(&drawn));
    });
    assert_eq!(during, Some(Some(parts.clone())), "in the next pass");
    assert_eq!(Parts::of(&drawn), Some(parts), "after the next pass");
    let (_, kept) = response(&ctx, idle(), other);
    assert_eq!(Parts::of(&drawn), None, "two passes without it");
    assert!(Parts::of(&kept).is_some());
    Ok(())
}

/// M7-22: a widget drawn in a child viewport answers when read outside it, and the parts of a
/// viewport egui has closed are let go with it.
#[test]
fn parts_of_a_closed_viewport_are_let_go() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_embed_viewports(false);
    let child = egui::ViewportId::from_hash_of("child");
    let root = |ctx: &egui::Context, open: bool| {
        let _ = pass(ctx, idle(), |ui| {
            ui.add(Switch::new(&mut true));
            if open {
                ui.ctx()
                    .show_viewport_deferred(child, egui::ViewportBuilder::default(), |_, _| ());
            }
        });
    };
    root(&ctx, false);
    root(&ctx, true);
    let in_child = egui::RawInput {
        viewport_id: child,
        viewports: std::iter::once((child, egui::ViewportInfo::default())).collect(),
        ..idle()
    };
    let (_, drawn) = response(&ctx, in_child, |ui| {
        ui.push_id("child", |ui| ui.add(Switch::new(&mut true)))
            .inner
    });
    assert!(Parts::of(&drawn).is_some(), "read outside the child");
    assert_eq!(
        crate::parts::stored_viewports(&ctx).len(),
        2,
        "the root's and the child's"
    );
    // egui drops the child at the end of the first root pass that does not show it.
    root(&ctx, false);
    root(&ctx, false);
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    assert_eq!(
        crate::parts::stored_viewports(&ctx),
        vec![egui::ViewportId::ROOT]
    );
}

/// E1 (the egui part of the 0.8.3 spec): three immediate viewports, each inside the one
/// before, keep the parts of their widgets in the first pass of the outer two. The innermost
/// was drawn before, directly in the root, so its record of this pass is the first of a new
/// pass and looks for closed viewports (a viewport's record in its own first pass looks for
/// none); the outer two have completed no pass yet, as a closed viewport has not, and were
/// written in the root's running pass. Later, the parts of every viewport egui closes go.
#[test]
fn nested_immediate_viewports_keep_their_parts_in_the_first_pass() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            ..idle()
        };
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let ids = ["outer", "middle", "inner"].map(egui::ViewportId::from_hash_of);
    let mut drawn: Vec<egui::Response> = Vec::new();
    /// A switch in the viewport `ui` draws, and inside it the viewports of `rest`.
    fn nest(ui: &mut egui::Ui, rest: &[egui::ViewportId], drawn: &mut Vec<egui::Response>) {
        drawn.push(ui.add(Switch::new(&mut true)));
        if let Some((&next, rest)) = rest.split_first() {
            ui.ctx()
                .show_viewport_immediate(next, egui::ViewportBuilder::default(), |ui, _| {
                    nest(ui, rest, drawn)
                });
        }
    }
    let [_, _, inner] = ids;
    let _ = pass(&ctx, idle(), |ui| {
        ui.ctx()
            .show_viewport_immediate(inner, egui::ViewportBuilder::default(), |ui, _| {
                ui.add(Switch::new(&mut true))
            });
    });
    assert_eq!(
        ids.map(|v| ctx.cumulative_pass_nr_for(v)),
        [0, 0, 1],
        "the innermost has completed a pass"
    );
    let _ = pass(&ctx, idle(), |ui| {
        nest(ui, &ids, &mut drawn);
    });
    let [_, outer, middle, inner] = drawn.as_slice() else {
        return Err(format!("a switch in the root and each viewport: {}", drawn.len()).into());
    };
    for (response, id) in [outer, middle, inner].into_iter().zip(ids) {
        assert!(Parts::of(response).is_some(), "the parts drawn in {id:?}");
    }
    // egui closes a viewport no pass showed at the end of a root pass, and one whose parent
    // it closed at the end of the next (`egui-0.38.0/src/context.rs:3281-3310`); the root's
    // next record lets its parts go.
    for _ in 0..4 {
        let _ = pass(&ctx, idle(), |ui| {
            ui.add(Switch::new(&mut true));
        });
    }
    assert_eq!(ids.map(|v| ctx.cumulative_pass_nr_for(v)), [0, 0, 0]);
    assert_eq!(
        crate::parts::stored_viewports(&ctx),
        vec![egui::ViewportId::ROOT]
    );
    Ok(())
}

// ---- M7-25: the spinner's frame sources ------------------------------------------------------------

/// `preset` drawing `set`'s indicator in a spinner, whatever kind the preset states, with no icon
/// theme named, so the spinner asks for the system's.
#[cfg(any(
    feature = "material-icons",
    all(target_os = "linux", feature = "system-icons")
))]
fn indicator_theme(
    preset: Preset,
    set: native_theme_egui::native_theme::icons::IconSet,
) -> NtTheme {
    NtTheme::preset(preset).with_transform(move |r| {
        r.icons.set = set;
        r.icons.theme = None;
        r.spinner.kind = None;
    })
}

/// A context with `theme`'s atlas installed, drawn light, under reduced motion so the spinner
/// draws the indicator's first frame.
#[cfg(any(
    feature = "material-icons",
    all(target_os = "linux", feature = "system-icons")
))]
fn still_spinner(theme: &NtTheme) -> (egui::Context, ThemeAtlas) {
    use native_theme_egui::native_theme::MotionPreference;
    let atlas = atlas_of(theme, |ctx| ctx.with_motion(MotionPreference::Reduced));
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    (ctx, atlas)
}

/// M7-25: the source a spinner keeps for a frame is registered again after the install of
/// another atlas forgot it, so the next `forget_icons` (here `ThemeAtlas::clear`) forgets its
/// bytes too.
#[cfg(feature = "material-icons")]
#[test]
fn a_kept_spinner_frame_is_forgotten_with_the_icons() -> TestResult {
    use native_theme_egui::icons::{self, IconKey};
    use native_theme_egui::native_theme::icons::{IconSet, load_icon_indicator};

    let theme = indicator_theme(Preset::KdeBreeze, IconSet::Material);
    let look = crate::spinner::Look::of(&light(&theme));
    let (ctx, _) = still_spinner(&theme);
    // The frame's URI, made in a `Context` of its own so that it registers nothing here.
    let key = IconKey::name("indicator", IconSet::Material)
        .size(look.diameter)
        .tint(look.fill_color);
    let anim = load_icon_indicator(IconSet::Material, None).ok_or("no Material indicator")?;
    let uri = match icons::to_image_source(&egui::Context::default(), &key, anim.first_frame()) {
        Some(egui::ImageSource::Bytes { uri, .. }) => uri.into_owned(),
        other => return Err(format!("an SVG frame, not {other:?}").into()),
    };
    let draw = |ctx: &egui::Context| {
        let _ = pass(ctx, idle(), |ui| {
            ui.add(Spinner::new());
        });
    };
    draw(&ctx);
    assert!(ctx.try_load_bytes(&uri).is_ok(), "drawn");
    let (_, again) = still_spinner(&theme);
    again.install(&ctx);
    assert!(
        ctx.try_load_bytes(&uri).is_err(),
        "forgotten by the install"
    );
    draw(&ctx);
    assert!(ctx.try_load_bytes(&uri).is_ok(), "drawn again");
    ThemeAtlas::clear(&ctx);
    assert!(ctx.try_load_bytes(&uri).is_err(), "forgotten by clear");
    Ok(())
}

/// M7-25: a spinner draws its frame from the source it kept in the pass before, not from a new
/// copy of the frame's SVG.
#[cfg(feature = "material-icons")]
#[test]
fn a_kept_spinner_frame_is_drawn_again() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    let (ctx, _) = still_spinner(&indicator_theme(Preset::KdeBreeze, IconSet::Material));
    let draw = || {
        let _ = pass(&ctx, idle(), |ui| {
            ui.add(Spinner::new());
        });
    };
    draw();
    let first = crate::spinner::kept_frames(&ctx);
    let [first] = first.as_slice() else {
        return Err(format!(
            "{} frames, not the first one alone, under reduced motion",
            first.len()
        )
        .into());
    };
    draw();
    draw();
    let later = crate::spinner::kept_frames(&ctx);
    let [later] = later.as_slice() else {
        return Err(format!("{} frames, not one", later.len()).into());
    };
    assert_eq!(first.as_ptr(), later.as_ptr(), "the same bytes");
    Ok(())
}

/// A freedesktop indicator whose `currentColor` its document leaves unset, as GNOME's
/// `process-working-symbolic` does, is drawn in the window's text colour
/// (`colors.window.foreground`), the colour the spinner's `Look` carries to it as the icon
/// key's tint. The theme is a fixture in a child process (`native_theme_test_fixtures`).
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn a_symbolic_freedesktop_indicator_is_drawn_in_the_text_colour() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    use native_theme_test_fixtures::{Child, in_child, run, write_scalable_theme};
    const NAME: &str = "tests::a_symbolic_freedesktop_indicator_is_drawn_in_the_text_colour";
    if in_child() {
        let theme = indicator_theme(Preset::Adwaita, IconSet::Freedesktop);
        let c = theme
            .resolve(&ThemeContext::dark())
            .colors
            .window
            .foreground
            .ok_or("no window text colour")?;
        let (ctx, _) = still_spinner(&theme);
        ctx.set_theme(egui::Theme::Dark);
        let _ = pass(&ctx, idle(), |ui| {
            ui.add(Spinner::new());
        });
        let frames = crate::spinner::kept_frames(&ctx);
        let [frame] = frames.as_slice() else {
            return Err(format!(
                "{} frames, not the indicator's one, drawn still",
                frames.len()
            )
            .into());
        };
        let svg = String::from_utf8(frame.to_vec())?;
        let [r, g, b, _] = c.to_srgb8();
        let hex = format!("#{r:02x}{g:02x}{b:02x}");
        assert!(
            !svg.contains("currentColor") && svg.contains(&hex),
            "{hex}: {svg}"
        );
        return Ok(());
    }
    // The system's icon theme is the fixture's, the only one holding the indicator.
    run(NAME, Child::kde("symbolic-only"), |icons| {
        write_scalable_theme(
            icons,
            "symbolic-only",
            &[(
                "process-working-symbolic",
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M0 0h16v16H0z"/></svg>"##,
            )],
        )
    })?;
    Ok(())
}

/// The key's tint carries the window's text colour to a freedesktop indicator's `currentColor`
/// unchanged in every bundled preset and scheme: `fill_current_color` writes the colour's
/// `#rrggbb`, and the tint's `Color32` gives the same red, green and blue back.
#[test]
fn the_text_colour_survives_the_tint() -> TestResult {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = NtTheme::preset(preset).resolve(&ctx);
            let c = r.colors.window.foreground.ok_or("no window text colour")?;
            let [red, green, blue, _] = crate::reads::to_color32(c).to_srgba_unmultiplied();
            let [r8, g8, b8, _] = c.to_srgb8();
            assert_eq!(
                (red, green, blue),
                (r8, g8, b8),
                "{preset:?} {ctx:?}: {c:?}"
            );
        }
    }
    Ok(())
}

// ---- M7-06: a `§` citation names its document ---------------------------------------------------

/// What names a `§` citation's document, right before the `§`: `spec` (`Spec` at a sentence's
/// start) for the crate's own specification, which the crate docs name, or a document by name
/// (`docs/platform-facts.md`), the names `sources::every_section_is_named` takes.
const CITATION_NAMES: &[&str] = &["spec", "Spec", ".md"];

/// Every `///` or `//!` line of the crate's sources outside its tests that holds a `§` names
/// the document each `§` cites (M6-38's ruling, `sources::every_section_is_named`), so a docs.rs
/// reader can look it up. As in [`painting_sources`], a file's inline test module is left out
/// (`sources::rendered_lines`).
#[test]
fn every_section_citation_names_its_document() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut scanned = 0;
    let mut bare = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name == "tests.rs" || !name.ends_with(".rs") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        for (number, line) in rendered_lines(&raw) {
            let doc = line.trim_start();
            let is_doc = doc.starts_with("///") || doc.starts_with("//!");
            if is_doc && !every_section_is_named(doc, CITATION_NAMES) {
                bare.push(format!("src/{name}:{number}: {doc}"));
            }
        }
        scanned += 1;
    }
    assert!(scanned > 10, "only {scanned} sources read");
    assert!(
        bare.is_empty(),
        "a `§` that names no document (write `spec §N`):\n{}",
        bare.join("\n")
    );
}

// ---- the widgets' colour reads (docs/archive/todo_closed.md, "Contracts: the connectors' widgets") ----

/// Each widget's colour reads as the coverage tests see them: the look its `of` builds of
/// `r`, as text (the progress bar's outline is its `Bar`'s).
fn looks(r: &Resolved) -> Vec<(&'static str, String)> {
    vec![
        ("Spinner", format!("{:?}", crate::spinner::Look::of(r))),
        ("Switch", format!("{:?}", crate::switch::Look::of(r))),
        ("Slider", format!("{:?}", crate::slider::Look::of(r))),
        ("links", format!("{:?}", crate::links::Look::of(r))),
        (
            "ProgressBar",
            format!("{:?}", crate::progress_bar::Bar::of(r)),
        ),
        (
            "RadioButton",
            format!("{:?}", crate::radio_button::Look::of(r)),
        ),
        ("SegmentedControl", {
            use crate::segmented_control::{Look, boxes};
            use native_theme_egui::native_theme::{GroupPosition as P, WidgetState as S};
            // its boxes, where it is drawn in some
            let states = [
                S::NONE,
                S::HOVER,
                S::PRESSED,
                S::SELECTED,
                S::FOCUS_VISIBLE,
                S::DISABLED,
                S::DISABLED | S::SELECTED,
            ];
            let drawn = boxes::stated(r).then(|| {
                states.map(|state| {
                    [P::Single, P::First, P::Middle, P::Last]
                        .map(|place| boxes::SegmentLook::of(r, state, place))
                })
            });
            format!("{:?}{drawn:?}", Look::of(r))
        }),
        ("Expander", {
            let rest = native_theme_egui::native_theme::WidgetState::NONE;
            let arrow = crate::reads::icon(&r.expander.arrow(rest));
            format!("{:?} {arrow:?}", crate::expander::Look::of(r, rest))
        }),
        ("Button", {
            use crate::button::{ButtonKind, Look};
            use native_theme_egui::native_theme::WidgetState as S;
            let unmapped = &mut Vec::new();
            format!(
                "{:?}",
                [ButtonKind::Push, ButtonKind::Tool]
                    .map(|kind| [S::NONE, S::CHECKED]
                        .map(|state| Look::of(r, kind, state, unmapped)))
            )
        }),
    ]
}

/// `part`'s line with the side `side` (top, right, bottom, left: 0 to 3) painted `colour`, its
/// width kept where the part states a line of sides, else 1 px on that side alone.
fn side_paint(
    part: &mut native_theme_egui::native_theme::PartStyle,
    side: usize,
    colour: native_theme_egui::native_theme::Color,
) {
    use native_theme_egui::native_theme::{Paint, PartStated, Stroke, StrokeAlign, StrokeSide};
    let (mut sides, align) = match &part.stroke {
        Stroke::Complex(s) => (
            [
                s.top.clone(),
                s.right.clone(),
                s.bottom.clone(),
                s.left.clone(),
            ],
            s.align,
        ),
        _ => (
            std::array::from_fn(|_| StrokeSide::default()),
            StrokeAlign::Inside,
        ),
    };
    if let Some(at) = sides.get_mut(side) {
        let width = if at.width > 0.0 { at.width } else { 1.0 };
        *at = StrokeSide {
            width,
            paint: Paint::Solid(colour),
        };
    }
    let [top, right, bottom, left] = sides;
    part.stroke = Stroke::sides(top, right, bottom, left, align);
    part.stated |= PartStated::STROKE;
}

/// The two colours a home is spliced with, each as 8-bit sRGB channels.
const SPLICES: [[u8; 3]; 2] = [[0x13, 0x57, 0x9b], [0x24, 0x57, 0x9b]];

/// The 0.8.0 `preset` resolved in `ctx` with the colour at `home` stated as `rgb`: a part's
/// home (`widget.part(STATES).fill`, `.color` or `.stroke.color`) through a rule for exactly
/// those states laid over the preset, its stroke 1 px wide; one of the colours no rule holds
/// set on the resolved theme. `Err` names a home neither way reaches.
fn spliced(
    preset: Preset,
    ctx: &ThemeContext,
    home: &str,
    [red, green, blue]: [u8; 3],
) -> Result<Resolved, String> {
    use native_theme_egui::native_theme::{Color, TextStated, ThemePatch};
    let hex = format!("#{red:02x}{green:02x}{blue:02x}");
    if let Some((widget, rest)) = home.split_once('.')
        && let Some((part, rest)) = rest.split_once('(')
    {
        let (states, property) = rest
            .split_once(").")
            .ok_or_else(|| format!("{home}: no property after the states"))?;
        let states: Vec<String> = states
            .split('|')
            .filter(|s| *s != "NONE")
            .map(|s| format!("\"{}\"", s.to_ascii_lowercase()))
            .collect();
        let value = match property {
            "fill" | "color" => format!("{part}.{property} = \"{hex}\""),
            "stroke.color" => format!("{part}.stroke = {{ width = 1.0, color = \"{hex}\" }}"),
            _ => return Err(format!("{home}: no splice for its property")),
        };
        let patch = format!(
            "[[widgets.{widget}.rules]]\nstates = [{}]\n{value}\n",
            states.join(", ")
        );
        let patch = ThemePatch::from_toml(&patch).map_err(|e| format!("{home}: {e}"))?;
        return Ok(NtTheme::preset(preset).with_patch(patch).resolve(ctx));
    }
    use native_theme_egui::native_theme::{Paint, PartStated, PartStyle, Stroke, TextStyle};
    let mut r = NtTheme::preset(preset).resolve(ctx);
    let colour = Color::from_srgb8(red, green, blue, u8::MAX);
    let fill = |p: &mut PartStyle| {
        p.fill = Paint::Solid(colour);
        p.stated |= PartStated::FILL;
    };
    let stroke = |p: &mut PartStyle| {
        p.stroke = Stroke::uniform(1.0, colour);
        p.stated |= PartStated::STROKE;
    };
    let text = |t: &mut TextStyle| {
        t.color = colour;
        t.stated |= TextStated::COLOR;
    };
    match home {
        "colors.window.background" => r.colors.window.background = Some(colour),
        "colors.window.foreground" => r.colors.window.foreground = Some(colour),
        "colors.disabled_text" => r.colors.disabled_text = colour,
        "colors.selection.background" => r.colors.selection.background = colour,
        "colors.selection.foreground" => r.colors.selection.foreground = colour,
        "colors.accent.fill" => r.colors.accent.fill = colour,
        "colors.success.standalone" => r.colors.success.standalone = Some(colour),
        "colors.warning.standalone" => r.colors.warning.standalone = Some(colour),
        "colors.error.standalone" => r.colors.error.standalone = Some(colour),
        "spinner.color" => r.spinner.color = colour,
        "spinner.ring_color" => r.spinner.ring_color = Some(colour),
        "separator.color" => r.separator.color = colour,
        "typography.body.color" => text(&mut r.typography.body),
        "typography.monospace.color" => text(&mut r.typography.monospace),
        "focus_ring.stroke.color" => r.focus_ring.stroke = Stroke::uniform(1.0, colour),
        "focus_ring.inner_stroke.color" => {
            r.focus_ring.inner_stroke = Stroke::uniform(1.0, colour);
        }
        "dialog.panel.fill" => fill(&mut r.dialog.panel),
        "dialog.panel.stroke.color" => stroke(&mut r.dialog.panel),
        "dialog.panel.stroke.top.paint" => side_paint(&mut r.dialog.panel, 0, colour),
        "dialog.panel.stroke.right.paint" => side_paint(&mut r.dialog.panel, 1, colour),
        "dialog.panel.stroke.bottom.paint" => side_paint(&mut r.dialog.panel, 2, colour),
        "dialog.panel.stroke.left.paint" => side_paint(&mut r.dialog.panel, 3, colour),
        "dialog.button_row.fill" => fill(&mut r.dialog.button_row),
        "dialog.title.color" => text(&mut r.dialog.title),
        "dialog.body.color" => text(&mut r.dialog.body),
        "popover.panel.fill" => fill(&mut r.popover.panel),
        "popover.panel.stroke.color" => stroke(&mut r.popover.panel),
        "popover.panel.stroke.top.paint" => side_paint(&mut r.popover.panel, 0, colour),
        "popover.panel.stroke.right.paint" => side_paint(&mut r.popover.panel, 1, colour),
        "popover.panel.stroke.bottom.paint" => side_paint(&mut r.popover.panel, 2, colour),
        "popover.panel.stroke.left.paint" => side_paint(&mut r.popover.panel, 3, colour),
        "popover.arrow.fill" => fill(&mut r.popover.arrow),
        "popover.arrow.stroke.color" => stroke(&mut r.popover.arrow),
        "popover.arrow.stroke.top.paint" => side_paint(&mut r.popover.arrow, 0, colour),
        "popover.arrow.stroke.right.paint" => side_paint(&mut r.popover.arrow, 1, colour),
        "popover.arrow.stroke.bottom.paint" => side_paint(&mut r.popover.arrow, 2, colour),
        "popover.arrow.stroke.left.paint" => side_paint(&mut r.popover.arrow, 3, colour),
        "popover.text.color" => text(&mut r.popover.text),
        "rich_text.bullet.fill" => fill(&mut r.rich_text.bullet),
        "rich_text.code_label.color" => text(&mut r.rich_text.code_label),
        "rich_text.number.color" => text(&mut r.rich_text.number),
        "rich_text.quote_label.color" => text(&mut r.rich_text.quote_label),
        "rich_text.link.color" => text(&mut r.rich_text.link),
        "rich_text.rule.fill" => fill(&mut r.rich_text.rule),
        "rich_text.table_header.color" => text(&mut r.rich_text.table_header),
        "rich_text.task_box.stroke.color" => stroke(&mut r.rich_text.task_box),
        "rich_text.table.stroke.bottom.paint" => side_paint(&mut r.rich_text.table, 2, colour),
        "rich_text.table.stroke.right.paint" => side_paint(&mut r.rich_text.table, 1, colour),
        "rich_text.table_cell.stroke.bottom.paint" => {
            side_paint(&mut r.rich_text.table_cell, 2, colour);
        }
        "rich_text.table_cell.stroke.right.paint" => {
            side_paint(&mut r.rich_text.table_cell, 1, colour);
        }
        "status_bar.bar.fill" => fill(&mut r.status_bar.bar),
        "status_bar.bar.stroke.color" => stroke(&mut r.status_bar.bar),
        "status_bar.bar.stroke.top.paint" => {
            use native_theme_egui::native_theme::{StrokeAlign, StrokeSide};
            let top = StrokeSide {
                width: 1.0,
                paint: Paint::Solid(colour),
            };
            r.status_bar.bar.stroke = match &r.status_bar.bar.stroke {
                Stroke::Complex(sides) => Stroke::sides(
                    StrokeSide {
                        width: sides.top.width,
                        ..top
                    },
                    sides.right.clone(),
                    sides.bottom.clone(),
                    sides.left.clone(),
                    sides.align,
                ),
                _ => Stroke::sides(
                    top,
                    StrokeSide::default(),
                    StrokeSide::default(),
                    StrokeSide::default(),
                    StrokeAlign::Inside,
                ),
            };
            r.status_bar.bar.stated |= PartStated::STROKE;
        }
        "dialog.area_line.color" => {
            let width = match &r.dialog.area_line {
                Some(Stroke::Uniform { width, .. }) => *width,
                _ => 1.0,
            };
            r.dialog.area_line = Some(Stroke::uniform(width, colour));
        }
        "status_bar.label.color" => text(&mut r.status_bar.label),
        "tooltip.panel.fill" => fill(&mut r.tooltip.panel),
        "tooltip.panel.stroke.color" => stroke(&mut r.tooltip.panel),
        "tooltip.text.color" => text(&mut r.tooltip.text),
        "calendar.holiday" => r.calendar.holiday = Some(colour),
        "calendar.refused_day_fill" => r.calendar.refused_day_fill = Some(colour),
        "calendar.refused_day_hover_fill" => r.calendar.refused_day_hover_fill = Some(colour),
        "calendar.title.color" => text(&mut r.calendar.title),
        "calendar.year_popup.fill" => fill(&mut r.calendar.year_popup),
        "calendar.popup.fill" => fill(&mut r.calendar.popup),
        "calendar.popup.stroke.color" => stroke(&mut r.calendar.popup),
        "calendar.year_bevel.light" | "calendar.year_bevel.mid" | "calendar.year_bevel.dark" => {
            // a preset without the box draws none
            if let Some(bevel) = &mut r.calendar.year_bevel {
                match home {
                    "calendar.year_bevel.light" => bevel.light = colour,
                    "calendar.year_bevel.mid" => bevel.mid = colour,
                    _ => bevel.dark = colour,
                }
            }
        }
        _ => return Err(format!("{home}: no splice for it")),
    }
    Ok(r)
}

/// The colour homes each widget draws in, beyond the atlas's cells: the 0.8.0 homes its
/// `of` reads (a home of two states is read in the state the widget draws). `ComboBox`
/// reads no colour of the theme's: its colours are its cell's.
const WIDGET_READS: &[(&str, &[&str])] = &[
    (
        "Spinner",
        &[
            "spinner.color",
            "spinner.ring_color",
            "colors.window.foreground",
            "colors.window.background",
            "colors.selection.background",
            "colors.selection.foreground",
            "colors.accent.fill",
            "colors.success.standalone",
            "colors.warning.standalone",
            "colors.error.standalone",
        ],
    ),
    (
        "Switch",
        &[
            "switch.track(CHECKED).fill",
            "switch.track(HOVER|CHECKED).fill",
            "switch.track(NONE).fill",
            "switch.track(HOVER).fill",
            "switch.track(PRESSED).fill",
            "switch.track(PRESSED|CHECKED).fill",
            "switch.track(DISABLED|CHECKED).fill",
            "switch.track(DISABLED).fill",
            "switch.thumb(CHECKED).fill",
            "switch.thumb(NONE).fill",
            "switch.thumb(DISABLED).fill",
            "switch.thumb(DISABLED|CHECKED).fill",
            "switch.track(NONE).stroke.color",
            "switch.track(CHECKED).stroke.color",
            "switch.track(DISABLED).stroke.color",
            "switch.track(DISABLED|CHECKED).stroke.color",
            "switch.thumb(NONE).stroke.color",
            "switch.thumb(CHECKED).stroke.color",
            "switch.track(HOVER).stroke.color",
            "switch.track(HOVER|CHECKED).stroke.color",
            "switch.track(HOVER|DISABLED).stroke.color",
            "switch.thumb(DISABLED|CHECKED).stroke.color",
            "switch.thumb(HOVER|DISABLED).stroke.color",
            "switch.track(FOCUS_VISIBLE).stroke.color",
            "switch.thumb(HOVER).stroke.color",
            "switch.thumb(HOVER|CHECKED).stroke.color",
            "switch.thumb(FOCUS_VISIBLE).stroke.color",
            "switch.thumb(DISABLED).stroke.color",
            "switch.label(NONE).color",
            "switch.label(HOVER).color",
            "switch.label(PRESSED).color",
            "switch.label(CHECKED).color",
            "switch.label(DISABLED).color",
            "switch.label(DISABLED|CHECKED).color",
            "typography.body.color",
            "colors.disabled_text",
            "colors.window.background",
        ],
    ),
    (
        "Slider",
        &[
            "slider.track(NONE).fill",
            "slider.active_track(NONE).fill",
            "slider.track(HOVER).fill",
            "slider.active_track(HOVER).fill",
            "slider.track(PRESSED).fill",
            "slider.active_track(PRESSED).fill",
            "slider.thumb(NONE).fill",
            "slider.thumb(HOVER).fill",
            "slider.track(DISABLED).fill",
            "slider.active_track(DISABLED).fill",
            "slider.thumb(DISABLED).fill",
            "slider.thumb(NONE).stroke.color",
            "slider.thumb(PRESSED).stroke.color",
            "slider.thumb(HOVER).stroke.color",
            "slider.thumb(FOCUSED).stroke.color",
            "slider.track(NONE).stroke.color",
            "slider.active_track(NONE).stroke.color",
            "slider.track(DISABLED).stroke.color",
            "slider.active_track(DISABLED).stroke.color",
            "slider.tick(NONE).fill",
            "slider.tick(CHECKED).fill",
            "slider.tick(DISABLED).fill",
            "slider.tick(DISABLED|CHECKED).fill",
            "colors.window.background",
        ],
    ),
    (
        "links",
        &[
            "link.label(NONE).color",
            "link.container(NONE).fill",
            "link.container(HOVER).fill",
            "link.label(HOVER).color",
            "link.label(PRESSED).color",
            "link.label(VISITED).color",
            "link.label(DISABLED).color",
        ],
    ),
    (
        "ProgressBar",
        &[
            "progress_bar.track(NONE).stroke.color",
            "progress_bar.fill(NONE).stroke.color",
        ],
    ),
    ("RadioButton", &["colors.window.background"]),
    (
        "SegmentedControl",
        &[
            "colors.window.background",
            "segmented_control.segment(NONE).fill",
            "segmented_control.segment(HOVER).fill",
            "segmented_control.segment(PRESSED).fill",
            "segmented_control.segment(SELECTED).fill",
            "segmented_control.segment(FOCUS_VISIBLE).fill",
            "segmented_control.segment(DISABLED).fill",
            "segmented_control.segment(DISABLED|SELECTED).fill",
            "segmented_control.segment(NONE).stroke.color",
            "segmented_control.segment(HOVER).stroke.color",
            "segmented_control.segment(PRESSED).stroke.color",
            "segmented_control.segment(SELECTED).stroke.color",
            "segmented_control.segment(FOCUS_VISIBLE).stroke.color",
            "segmented_control.segment(DISABLED).stroke.color",
            "segmented_control.segment(DISABLED|SELECTED).stroke.color",
            "segmented_control.label(NONE).color",
            "segmented_control.label(HOVER).color",
            "segmented_control.label(PRESSED).color",
            "segmented_control.label(SELECTED).color",
            "segmented_control.label(FOCUS_VISIBLE).color",
            "segmented_control.label(DISABLED).color",
            "segmented_control.label(DISABLED|SELECTED).color",
            "segmented_control.separator(NONE).fill",
            "segmented_control.separator(DISABLED).fill",
            "segmented_control.track(DISABLED).fill",
            "segmented_control.track(DISABLED).stroke.color",
        ],
    ),
    (
        "Expander",
        &[
            "expander.arrow(NONE).color",
            "expander.container(NONE).fill",
            "expander.container(NONE).stroke.color",
        ],
    ),
    (
        "Button",
        &[
            "button.body(NONE).fill",
            "button.body(CHECKED).fill",
            "button.body(NONE).stroke.color",
            "button.body(CHECKED).stroke.color",
            "button.label(NONE).color",
            "button.label(CHECKED).color",
            "button.icon(NONE).color",
            "button.icon(CHECKED).color",
            "toolbar.button(NONE).fill",
            "toolbar.button(CHECKED).fill",
            "toolbar.button(NONE).stroke.color",
            "toolbar.button(CHECKED).stroke.color",
            "toolbar.button_label(NONE).color",
            "toolbar.button_label(CHECKED).color",
            "toolbar.button_icon(NONE).color",
            "toolbar.button_icon(CHECKED).color",
        ],
    ),
];

/// The reads of [`WIDGET_READS`] no splice in a platform preset reaches, each with the test of
/// the crate's that proves the widget reads it: a home the widget falls back on where the theme
/// states its own value not, which every platform preset states. The widget, the home, and the
/// test, by its name in the crate's sources. The proof stops at the helper that picks the
/// fallback: the switch's entries' test calls `Look::label_colors` with the colours given, so
/// `Look::of`'s wiring of `typography.body.color` and `colors.disabled_text` into it is
/// not tested, as no theme can leave `switch.label` unstated today; a test of that wiring waits
/// for one that can.
const PROVED_BY_TEST: &[(&str, &str, &str)] = &[
    (
        "Switch",
        "typography.body.color",
        "an_unstated_switch_label_is_lettered_in_the_body_and_the_disabled_text",
    ),
    (
        "Switch",
        "colors.disabled_text",
        "an_unstated_switch_label_is_lettered_in_the_body_and_the_disabled_text",
    ),
];

/// Whether the crate's sources define the test `name`: a `#[test]` line right before the line
/// that begins `fn name(`.
fn defines_test(name: &str) -> std::io::Result<bool> {
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let defined = format!("fn {name}(");
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let source = std::fs::read_to_string(&path)?;
                let lines = source.lines();
                if lines
                    .clone()
                    .zip(lines.skip(1))
                    .any(|(line, next)| line == "#[test]" && next.starts_with(&defined))
                {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Every home `WIDGET_READS` lists is read by its widget: spliced with two colours
/// ([`spliced`]) in some platform preset, light or dark, the widget's look
/// ([`looks`]) differs between the two, or, where no splice does, a test the crate's
/// sources define proves it ([`PROVED_BY_TEST`]), an entry no splice needs failing.
#[test]
fn every_listed_home_moves_its_widgets_look() -> std::io::Result<()> {
    let schemes = [ThemeContext::light(), ThemeContext::dark()];
    fn look_of(widget: &str, r: &Resolved) -> Option<String> {
        looks(r)
            .into_iter()
            .find(|(w, _)| *w == widget)
            .map(|(_, look)| look)
    }
    let mut failures = Vec::new();
    for (widget, homes) in WIDGET_READS {
        if homes.is_empty() {
            failures.push(format!("{widget} lists no home"));
        }
        for home in *homes {
            let mut read = Ok(false);
            'bases: for preset in Preset::ALL {
                for ctx in &schemes {
                    let [a, b] = SPLICES.map(|rgb| spliced(*preset, ctx, home, rgb));
                    match (a, b) {
                        (Ok(a), Ok(b)) => {
                            let looks = (look_of(widget, &a), look_of(widget, &b));
                            if looks.0.is_none() {
                                read = Err(format!("{widget} has no 0.8.0 look"));
                                break 'bases;
                            }
                            if looks.0 != looks.1 {
                                read = Ok(true);
                                break 'bases;
                            }
                        }
                        (Err(e), _) | (_, Err(e)) => {
                            read = Err(e);
                            break 'bases;
                        }
                    }
                }
            }
            let proof = PROVED_BY_TEST
                .iter()
                .find(|(w, h, _)| (*w, *h) == (*widget, *home))
                .map(|(_, _, test)| *test);
            match (read, proof) {
                (Ok(true), None) => {}
                (Ok(true), Some(test)) => failures.push(format!(
                    "{widget}: {home} spliced moves its look, but is listed as proved by {test}: \
                     remove the entry"
                )),
                (Ok(false), Some(test)) if defines_test(test)? => {}
                (Ok(false), Some(test)) => failures.push(format!(
                    "{widget}: {home} is listed as proved by {test}, which the crate's sources \
                     do not define"
                )),
                (Ok(false), None) => failures.push(format!(
                    "{widget}: {home} spliced moves its look in no preset"
                )),
                (Err(e), _) => failures.push(format!("{widget}: {e}")),
            }
        }
    }
    for (widget, home, test) in PROVED_BY_TEST {
        let listed = WIDGET_READS
            .iter()
            .any(|(w, homes)| w == widget && homes.contains(home));
        if !listed {
            failures.push(format!(
                "{widget}: {home}, proved by {test}, is no read of WIDGET_READS"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} listed home(s) do not hold:\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}

/// Every widget's colour reads are spliced: the crate's sources define as many
/// `pub(crate) struct Look ` and `pub(crate) struct Bar ` (the progress bar's) as `looks`
/// reads, and `WIDGET_READS` has a row for each widget `looks` names. A look declared
/// another way, or under another name, is not counted.
#[test]
fn every_look_is_read_by_the_coverage_test() -> std::io::Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut defined = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name == "tests.rs" || !name.ends_with(".rs") {
            continue;
        }
        let code = std::fs::read_to_string(&path)?;
        for declared in ["pub(crate) struct Look ", "pub(crate) struct Bar "] {
            for _ in code.matches(declared) {
                defined.push(name.clone());
            }
        }
    }
    defined.sort();
    let read = looks(&light(&NtTheme::preset(Preset::KdeBreeze)));
    assert_eq!(
        defined.len(),
        read.len(),
        "the looks defined ({defined:?}) are not the ones `looks` reads ({:?})",
        read.iter().map(|(w, _)| *w).collect::<Vec<_>>()
    );
    let mut named: Vec<&str> = read.iter().map(|(w, _)| *w).collect();
    let mut rowed: Vec<&str> = WIDGET_READS.iter().map(|(w, _)| *w).collect();
    named.sort_unstable();
    rowed.sort_unstable();
    assert_eq!(
        named, rowed,
        "a widget `looks` reads without its WIDGET_READS row, or the reverse"
    );
    Ok(())
}

/// The colour homes of the golden snapshots (`native-theme/tests/snapshots/*.json`), the field
/// list (spec §11 item 4), each in [`spliced`]'s form: every colour property (`fill`,
/// `color`, a stroke's `color`) of a ruled widget's part, at `NONE` and at each state set a
/// rule of that part requires in some snapshot or [`WIDGET_READS`] lists for it; and every
/// colour role under `colors`, which [`colour_role_spliced`] splices. The colours of the other
/// globals and static parts (`spinner.color`, `typography.*.color`, `focus_ring.*`, the dialog's,
/// popover's, status bar's, tooltip's and separator's parts) are returned apart, by name.
fn snapshot_colour_homes() -> Result<(Vec<String>, Vec<String>), Box<dyn std::error::Error>> {
    use std::collections::BTreeSet;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native-theme/tests/snapshots");
    let mut parts: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut states: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut globals: BTreeSet<String> = BTreeSet::new();
    let colour_keys = |style: &serde_json::Value| -> Vec<&'static str> {
        let mut keys = Vec::new();
        for (key, home) in [
            ("fill", "fill"),
            ("color", "color"),
            ("stroke", "stroke.color"),
        ] {
            if style.get(key).is_some() {
                keys.push(home);
            }
        }
        keys
    };
    fn colour_leaves(prefix: &str, value: &serde_json::Value, out: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, child) in map {
                    colour_leaves(&format!("{prefix}.{key}"), child, out);
                }
            }
            serde_json::Value::String(s) if s.starts_with('#') => {
                out.insert(prefix.to_owned());
            }
            _ => {}
        }
    }
    let mut read = 0;
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        read += 1;
        let snapshot: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        let Some(top) = snapshot.as_object() else {
            return Err(format!("{}: not an object", path.display()).into());
        };
        for (widget, value) in top {
            let Some(fields) = value.as_object() else {
                continue;
            };
            // the window's chrome is the window manager's: no widget of the crate reads a
            // `window.*` part (egui draws no title bar), and no patch states one
            if widget == "window" {
                continue;
            }
            let ruled = fields.values().any(|v| v.get("base").is_some());
            if !ruled {
                colour_leaves(widget, value, &mut globals);
                continue;
            }
            for (part, style) in fields {
                let Some(base) = style.get("base") else {
                    continue;
                };
                let none = "NONE".to_owned();
                for key in colour_keys(base) {
                    parts.insert((widget.clone(), part.clone(), key.to_owned()));
                }
                states.insert((widget.clone(), part.clone(), none));
                for rule in style
                    .get("rules")
                    .and_then(serde_json::Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if let Some(props) = rule.get(part) {
                        for key in colour_keys(props) {
                            parts.insert((widget.clone(), part.clone(), key.to_owned()));
                        }
                    }
                    let flags: Vec<String> = rule
                        .get("states")
                        .and_then(serde_json::Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_ascii_uppercase)
                        .collect();
                    if !flags.is_empty() {
                        states.insert((widget.clone(), part.clone(), flags.join("|")));
                    }
                }
            }
        }
    }
    if read < 14 {
        return Err(format!("only {read} snapshots read").into());
    }
    for (_, homes) in WIDGET_READS {
        for home in *homes {
            if let Some((widget, rest)) = home.split_once('.')
                && let Some((part, rest)) = rest.split_once('(')
                && let Some((flags, _)) = rest.split_once(')')
            {
                states.insert((widget.to_owned(), part.to_owned(), flags.to_owned()));
            }
        }
    }
    let mut homes = Vec::new();
    for (widget, part, key) in &parts {
        for (w, p, flags) in &states {
            if (w, p) == (widget, part) {
                homes.push(format!("{widget}.{part}({flags}).{key}"));
            }
        }
    }
    let (roles, others): (Vec<String>, Vec<String>) =
        globals.into_iter().partition(|g| g.starts_with("colors."));
    homes.extend(roles);
    Ok((homes, others))
}

/// The 0.8.0 `preset` resolved in `ctx` with the colour role at `home` (`colors.<role>` or
/// `colors.<role>.<field>`) stated as `hex` by a patch's `[colors]`, which changes the role
/// alone, not the parts the preset derived from it.
fn colour_role_spliced(
    preset: Preset,
    ctx: &ThemeContext,
    home: &str,
    hex: &str,
) -> Result<Resolved, String> {
    use native_theme_egui::native_theme::ThemePatch;
    let path = home
        .strip_prefix("colors.")
        .ok_or_else(|| format!("{home}: not a colour role"))?;
    let patch = match path.split_once('.') {
        Some((role, field)) => format!("[colors.{role}]\n{field} = \"{hex}\"\n"),
        None => format!("[colors]\n{path} = \"{hex}\"\n"),
    };
    let patch = ThemePatch::from_toml(&patch).map_err(|e| format!("{home}: {e}"))?;
    Ok(NtTheme::preset(preset).with_patch(patch).resolve(ctx))
}

/// The widgets' own colour reads are sinks of a coverage test, as the iced `Spinner`'s and
/// gpui's looks are of theirs: every colour home of the golden snapshots
/// ([`snapshot_colour_homes`]) is spliced in each platform preset in both schemes with two
/// colours, and every widget whose look moves must list the home in `WIDGET_READS`; the
/// globals and static parts no patch reaches are spliced as [`spliced`] sets them on the
/// resolved theme, and one it has no splice for fails the test, so a new one is given a splice
/// before the test passes.
#[test]
fn each_widget_draws_in_the_colour_homes_it_lists() -> TestResult {
    let (homes, others) = snapshot_colour_homes()?;
    assert!(homes.len() > 100, "only {} homes read", homes.len());
    let schemes = [
        ("light", ThemeContext::light()),
        ("dark", ThemeContext::dark()),
    ];
    let mut failures = Vec::new();
    let listed = |widget: &str, home: &str| {
        WIDGET_READS
            .iter()
            .any(|(w, homes)| *w == widget && homes.contains(&home))
    };
    type Splice<'a> = &'a dyn Fn(Preset, &ThemeContext, [u8; 3]) -> Result<Resolved, String>;
    let mut walk = |home: &str, splice: Splice| {
        for preset in Preset::ALL {
            for (scheme, ctx) in &schemes {
                let [a, b] = SPLICES.map(|rgb| splice(*preset, ctx, rgb));
                let (a, b) = match (a, b) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(e), _) | (_, Err(e)) => {
                        failures.push(e);
                        return;
                    }
                };
                for ((widget, before), (_, after)) in looks(&a).iter().zip(looks(&b)) {
                    let unlisted = format!("{widget} draws in {home}");
                    if *before != after
                        && !listed(widget, home)
                        && !failures.iter().any(|f| f.starts_with(&unlisted))
                    {
                        failures.push(format!(
                            "{unlisted} (on {preset:?} {scheme}), which WIDGET_READS does \
                                 not list"
                        ));
                    }
                }
            }
        }
    };
    for home in &homes {
        if home.starts_with("colors.") {
            walk(home, &|preset, ctx, [r, g, b]| {
                colour_role_spliced(preset, ctx, home, &format!("#{r:02x}{g:02x}{b:02x}"))
            });
        } else {
            walk(home, &|preset, ctx, rgb| spliced(preset, ctx, home, rgb));
        }
    }
    for home in &others {
        walk(home, &|preset, ctx, rgb| spliced(preset, ctx, home, rgb));
    }
    assert!(
        failures.is_empty(),
        "{} widget colour read(s) do not hold:\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}
