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
use native_theme_egui::native_theme::next::{Preset, Theme as NextTheme, ThemeContext};
use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant, ThemeAtlas};
use native_theme_test_fixtures::sources::{every_section_is_named, rendered_lines};

use crate::combo_box::ComboBox;
use crate::expander::Expander;
use crate::links;
use crate::parts::Parts;
use crate::progress_bar::ProgressBar;
use crate::radio_button::RadioButton;
use crate::segmented_control::SegmentedControl;
use crate::slider::Slider;
use crate::spinner::Spinner;
use crate::switch::Switch;

mod next_drawn;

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
            let name = relative.to_string_lossy().to_string();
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
/// digits, `.` and `_` after it.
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
            out.push(chars[i..j].iter().collect());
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

/// T6: the only numeric literals are §2.3's: `0.5`, the identities `0` `0.0` `1.0`, egui's
/// spinner constants `240` `8` `128`, egui's slider key step `1.0`, egui's combo-box arrow
/// proportions `0.7` `0.45`, egui's radio dot divisor `3.0`, egui's collapsing-header
/// arrow share `0.75` and egui's slider knob divisor `2.5`.
#[test]
fn the_crate_hardcodes_no_values() -> std::io::Result<()> {
    let allowed = [
        "0", "0.0", "0.5", "1.0", "240.0", "8", "128", "0.7", "0.45", "3.0", "0.75", "2.5",
    ];
    let mut found = Vec::new();
    for (file, code) in painting_sources()? {
        for literal in literals(&code) {
            if !allowed.contains(&literal.as_str()) {
                found.push(format!("{file}: {literal}"));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(literals("x2 1.5 f32 a_1 0..8"), vec!["1.5", "0", "8"]);
    Ok(())
}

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
    // The expander: egui's header puts its title and its arrow by one `indent`, the arrow
    // always first and three quarters of its box; its body is `indent` in.
    let collapsing =
        std::fs::read_to_string(egui_src().join("containers").join("collapsing_header.rs"))
            .unwrap_or_default();
    assert!(collapsing.contains("let text_pos = available.min + vec2(ui.spacing().indent, 0.0);"));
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
/// and the one thing it paints is its dividers (D13), which egui's `Button` cannot stroke on one
/// side.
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
        "one painter, the dividers'"
    );
    assert!(code.contains("outline.paint_lines(ui.painter(), inside, &rects);"));
    assert!(code.contains("egui::Button::new(label).selected("));
}

// ---- M7-22: parts of widgets no longer drawn -----------------------------------------------------

/// A context with the atlas `next::to_theme` builds of the 0.8.0 `preset` installed, drawn
/// light.
fn next_installed(preset: Preset) -> egui::Context {
    let theme = NextTheme::preset(preset);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let ctx = egui::Context::default();
    native_theme_egui::next::to_theme(&light, &light_inactive, &dark, &dark_inactive)
        .unwrap()
        .install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx.enable_accesskit();
    ctx
}

const WIDGETS: usize = 8;

/// Widget `i` of every widget of the crate: switch, slider, spinner, segmented control, link,
/// hyperlink, combo box, radio button.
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
        _ => ui.add(RadioButton::new(true, "Radio")),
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
    let ctx = next_installed(Preset::KdeBreeze);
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
fn parts_answer_until_two_passes_go_by_without_the_widget() {
    let ctx = next_installed(Preset::KdeBreeze);
    let (_, drawn) = response(&ctx, idle(), |ui| {
        ui.push_id("gone", |ui| ui.add(Switch::new(&mut true)))
            .inner
    });
    let parts = Parts::of(&drawn).expect("parts after the pass that drew it");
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
}

/// M7-22: a widget drawn in a child viewport answers when read outside it, and the parts of a
/// viewport egui has closed are let go with it.
#[test]
fn parts_of_a_closed_viewport_are_let_go() {
    let ctx = next_installed(Preset::KdeBreeze);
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
