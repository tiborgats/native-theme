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

// ---- the 0.8.0 atlas ---------------------------------------------------------------------------

type NextResolved = native_theme_egui::native_theme::next::ResolvedTheme;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The atlas of `theme` resolved light and dark, each for an active and an inactive window,
/// every context passed through `adjust` first, with no font plan.
fn atlas_of(theme: &NextTheme, adjust: impl Fn(ThemeContext) -> ThemeContext) -> ThemeAtlas {
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&adjust(ctx)));
    ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive)
        .build()
        .unwrap()
}

/// A context with `theme`'s atlas installed ([`atlas_of`], the contexts as they are), drawn
/// light, AccessKit on.
fn installed(theme: &NextTheme) -> egui::Context {
    installed_atlas(&atlas_of(theme, |ctx| ctx))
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
fn patched_theme(preset: Preset, patch: &str) -> NextTheme {
    let patch = native_theme_egui::native_theme::next::ThemePatch::from_toml(patch).unwrap();
    NextTheme::preset(preset).with_patch(patch)
}

/// `theme` resolved light.
fn light(theme: &NextTheme) -> NextResolved {
    theme.resolve(&ThemeContext::light())
}

fn tab() -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    }
}

fn rects(out: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(r) => Some(r),
            _ => None,
        })
        .collect()
}

fn circles(out: &egui::FullOutput) -> Vec<egui::epaint::CircleShape> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Circle(c) => Some(c),
            _ => None,
        })
        .collect()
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
/// value that is not finite stays.
fn hostile(v: f32) -> NextTheme {
    use native_theme_egui::native_theme::next::{
        Corners, PartPatch, RadioRule, SegmentedControlRule, SliderRule, SwitchRule, ThemePatch,
    };
    let size = PartPatch::new().min_size([Some(v), Some(v)]);
    let patch = ThemePatch::new()
        .switch(
            SwitchRule::new()
                .track(size.clone().corners(Corners::uniform(v)))
                .thumb(size.clone()),
        )
        .slider(SliderRule::new().thumb(size.clone()).track(size.clone()))
        .segmented_control(
            SegmentedControlRule::new()
                .segment(size.clone())
                .separator(size.clone()),
        )
        .radio(RadioRule::new().dot(size));
    NextTheme::preset(Preset::KdeBreeze)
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
    let stock = crate::switch::Geometry::next_of(&light(&NextTheme::preset(Preset::KdeBreeze)));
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
                crate::switch::Geometry::next_of(&light(&hostile(v))),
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
    let ctx = installed(&NextTheme::preset(Preset::KdeBreeze));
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
    // The control is the outline; the row inside it, its child, is the radio group.
    let groups: Vec<accesskit::Node> = node(&out, ids[3])
        .children()
        .iter()
        .map(by_id)
        .filter(|n| n.role() == accesskit::Role::RadioGroup)
        .collect();
    assert_eq!(groups.len(), 1);
    let buttons: Vec<accesskit::Node> = groups[0].children().iter().map(by_id).collect();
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
}

/// T3: the expander's header reports egui's own `CollapsingHeader` role,
/// `Role::DisclosureTriangle` (`egui-0.37.0/src/containers/collapsing_header.rs`,
/// `CollapsingHeader::begin`), drawn on the painted path (kde-breeze), over egui's own
/// header (material-3) and with no atlas.
#[test]
fn the_expander_reports_its_role() {
    for (name, ctx) in [
        ("painted", installed(&NextTheme::preset(Preset::KdeBreeze))),
        ("own", installed(&NextTheme::preset(Preset::Material3))),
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
    let stock = Geometry::next_of(&light(&NextTheme::preset(Preset::KdeBreeze))).unwrap();
    assert_eq!(stock.unchecked_thumb, stock.thumb);
    let (on, off) = (stock.thumb, stock.thumb - 6.0);
    let patch = format!(
        "[[widgets.switch.rules]]\nstates = []\nthumb.min_size = [{off:?}, {off:?}]\n\
         thumb.fill = \"#ff0000\"\n\n\
         [[widgets.switch.rules]]\nstates = [\"checked\"]\nthumb.min_size = [{on:?}, {on:?}]\n"
    );
    let theme = patched_theme(Preset::KdeBreeze, &patch);
    let g = Geometry::next_of(&light(&theme)).unwrap();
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
/// track's ends (`SwitchIndicator.qml`).
#[test]
fn a_thumb_taller_than_its_track_sits_flush_with_its_ends() {
    use crate::switch::Geometry;
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let g = Geometry::next_of(&light(&theme)).unwrap();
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
        let theme = NextTheme::preset(preset);
        for dark in [false, true] {
            let r = theme.resolve(&if dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            });
            let (s, g) = (Look::next_of(&r).unwrap(), Geometry::next_of(&r).unwrap());
            for (checked, enabled) in [(false, true), (true, true), (false, false), (true, false)] {
                let state = format!("{preset:?} dark {dark} checked {checked} enabled {enabled}");
                assert!(
                    r.switch.disabled_opacity.is_none_or(|o| o == 1.0),
                    "{state}: drawn unfaded"
                );
                assert!(
                    s.unchecked_track_border_color.is_some() && g.track_border.is_some(),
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
                let rest = if checked {
                    s.checked_track_border_color
                } else {
                    s.unchecked_track_border_color
                };
                let colour = match (checked, enabled) {
                    (_, true) => rest,
                    (true, false) => s.disabled_checked_track_border_color.or(rest),
                    (false, false) => s.disabled_unchecked_track_border_color.or(rest),
                };
                let stated = |colour: Option<egui::Color32>, width: Option<f32>| {
                    colour
                        .zip(width)
                        .filter(|&(_, width)| width > 0.0)
                        .map(|(colour, width)| (width, colour))
                };
                // The track, painted after the layout's frame of the same size.
                let track = rects(&out)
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
                    (
                        g.thumb,
                        (s.checked_thumb_border_color, g.checked_thumb_border),
                    )
                } else {
                    (g.unchecked_thumb, (s.thumb_border_color, g.thumb_border))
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

/// The radio button's circle is `radio.indicator(NONE)`'s minimum width across its outline
/// where the theme states one (Material's 20 against its check box's 18,
/// docs/platform-facts.md §2.3), here a width kde-breeze does not state.
#[test]
fn the_radio_circle_is_the_stated_radio_width() {
    use crate::radio_button::{Geometry, Over};
    let stock = Geometry::next_of(&light(&NextTheme::preset(Preset::KdeBreeze)));
    let width = stock.width.unwrap() + 6.0;
    let patch = format!(
        "[[widgets.radio.rules]]\nstates = []\nindicator.min_size = [{width:?}, {width:?}]\n"
    );
    let theme = patched_theme(Preset::KdeBreeze, &patch);
    let r = light(&theme);
    assert_eq!(Geometry::next_of(&r).width, Some(width));
    let fill = Over::next_of(&r, true, false).rest.fill.unwrap();
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let across = circles(&out)
        .iter()
        .find(|c| c.fill == fill)
        .map(|c| 2.0 * (c.radius + c.stroke.width));
    assert_eq!(across, Some(width));
}

/// The radio button's dot is `radio.dot(NONE)`'s minimum width across, in the checked dot's
/// fill, centred on the checked circle `radio.indicator(NONE)`'s width across its outline in
/// its checked fill (epaint strokes a circle outside its radius, `epaint/src/tessellator.rs`);
/// where the theme states no dot size it is egui's own.
#[test]
fn the_radio_dot_is_the_themes() -> TestResult {
    use crate::radio_button::{Geometry, Over};
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let g = Geometry::next_of(&r);
    assert_eq!(g.dot, Some(6.0));
    let over = Over::next_of(&r, true, false);
    let fill = over.rest.fill.ok_or("no checked circle fill")?;
    let dot_fill = over.rest.dot.ok_or("no checked dot fill")?;
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let shapes = circles(&out);
    let circle = shapes.iter().find(|c| c.fill == fill).ok_or("no circle")?;
    assert_eq!(
        Some(2.0 * (circle.radius + circle.stroke.width)),
        g.width,
        "the circle"
    );
    let dot = shapes.iter().find(|c| c.fill == dot_fill).ok_or("no dot")?;
    assert_eq!(2.0 * dot.radius, 6.0);
    assert_eq!(dot.center, circle.center);

    // A patch replaces a stated size and cannot unstate one: the unstated dot is read on a
    // preset that states none.
    let unstated = Preset::ALL
        .iter()
        .map(|&p| NextTheme::preset(p))
        .find(|t| Geometry::next_of(&light(t)).dot.is_none())
        .ok_or("every preset states the radio's dot size: the test proves nothing")?;
    let ctx = installed(&unstated);
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(RadioButton::new(true, "Radio")));
    let (egui_out, _) = response(&ctx, at(0.0), |ui| {
        ui.native_scope(Role::Checkbox, RoleVariant::Selected, |ui| {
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
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let layout = Layout::next_of(&light(&theme));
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

    let adwaita = NextTheme::preset(Preset::Adwaita);
    assert_eq!(Layout::next_of(&light(&adwaita)).frame_enabled, Some(true));
    let (out, header, _, _) = shown_expander(&installed(&adwaita));
    assert!(
        title_x(&out, "Details").is_some_and(|x| x < header.center().x),
        "a trailing arrow leaves the title at the row's start"
    );
    assert!(
        rects(&out)
            .iter()
            .any(|r| r.stroke.width > 0.0 && r.rect.contains_rect(header)),
        "one frame round the header and the body"
    );
    Ok(())
}

/// Where the theme states no `expander.frame_enabled` the expander outlines nothing, resting
/// or hovered, though it states an outline: no platform outlines a header alone, its body
/// outside (ledger M9-178). material-3 states none of the four structure fields, so egui's own
/// `CollapsingHeader` draws it; macos-tahoe states `arrow_side`, so this crate does.
#[test]
fn an_expander_with_no_stated_frame_outlines_nothing() -> TestResult {
    use native_theme_egui::native_theme::next::WidgetState;
    use native_theme_egui::next::stroke_width_of;
    for preset in [Preset::MacosTahoe, Preset::Material3] {
        let theme = NextTheme::preset(preset);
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
        (Preset::KdeBreeze, next_installed(Preset::KdeBreeze)),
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
#[test]
fn a_widget_focused_in_the_body_is_ringed_at_the_callers_radius() {
    let (mut expander_differs, mut role_differs) = (0, 0);
    for preset in [
        Preset::KdeBreeze,
        Preset::Adwaita,
        Preset::Windows11,
        Preset::Material3,
    ] {
        let theme = NextTheme::preset(preset).with_transform(|r| r.focus_ring.trigger = None);
        let colour = native_theme_egui::next::focus_ring_color(&light(&theme));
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
fn header_rule(r: &NextResolved, ctx: &egui::Context, scale: f32) -> Result<f32, String> {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::next::WidgetState;
    let [_, stated] = r.expander.header(WidgetState::NONE).min_size;
    let stated = stated.ok_or("no stated header height")?;
    if scale <= 1.0 {
        return Ok(stated);
    }
    let layout = Layout::next_of(r);
    let line = layout.line.ok_or("no line box above a text scale of 1")?;
    Ok(stated.max(line + header_padding(r, ctx)))
}

/// The padding above and below the title ([`header_rule`]).
fn header_padding(r: &NextResolved, ctx: &egui::Context) -> f32 {
    let layout = crate::expander::Layout::next_of(r);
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

/// `preset` resolved light at the text scale `scale`, and a context with its atlas resolved so.
fn scaled(preset: Preset, scale: f32) -> (NextResolved, egui::Context) {
    let theme = NextTheme::preset(preset);
    (
        theme.resolve(&ThemeContext::light().with_text_scale(scale)),
        installed_atlas(&atlas_of(&theme, |ctx| ctx.with_text_scale(scale))),
    )
}

/// At a text scale of 1 the header is `expander.header(NONE)`'s stated height, on the painted
/// path (kde-breeze, adwaita) and on egui's own `CollapsingHeader` (material-3), as the gpui
/// showcase's header is (`geometry::accordion_title`); above 1 it grows by its line box once
/// (`next_drawn`'s `the_expander_header_grows_by_its_line_box_once`).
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
    use native_theme_egui::native_theme::next::ArrowSide;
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
    let theme = NextTheme::preset(Preset::Adwaita);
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
    let own = NextTheme::preset(Preset::Material3);
    let e = light(&own).expander;
    assert!(
        e.arrow_side.is_none()
            && e.arrow_gap.is_none()
            && e.content_indent.is_none()
            && e.frame_enabled.is_none(),
        "material-3 states none of the painted path's four"
    );
    let contexts = [
        ("painted", installed(&NextTheme::preset(Preset::KdeBreeze))),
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
        crate::links::Look::next_of(&light(&theme)).visited_text_color,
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
#[test]
fn the_switch_rings_its_track() -> TestResult {
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("A long label"));
    let _ = response(&ctx, at(0.0), add);
    let _ = response(&ctx, tab(), add);
    let (out, resp) = response(&ctx, at(0.0), add);
    assert!(resp.has_focus());
    let track_fill = crate::switch::Look::next_of(&r)
        .ok_or("no look")?
        .unchecked_background;
    let track = rects(&out)
        .into_iter()
        .find(|s| s.fill == track_fill)
        .ok_or("no track")?
        .rect;
    assert!(
        track.width() < resp.rect.width(),
        "the track is not the whole switch"
    );
    let ring = native_theme_egui::next::focus_ring_color(&r);
    let rings: Vec<egui::Rect> = rects(&out)
        .into_iter()
        .filter(|s| s.stroke.color == ring && s.stroke.width > 0.0)
        .map(|s| s.rect)
        .collect();
    assert_eq!(
        rings,
        vec![track.expand(native_theme_egui::next::focus_ring_offset(&r))]
    );
    Ok(())
}

// ---- T4: reduced motion ------------------------------------------------------------------------

/// `preset` with an icon set that has no animated indicator, so the spinner paints its arc.
fn arc_theme(preset: Preset) -> NextTheme {
    NextTheme::preset(preset).with_transform(|r| {
        r.icons.set = native_theme_egui::native_theme::icons::IconSet::SfSymbols;
    })
}

/// T4: under reduced motion the thumb reaches its end in the pass of the click, and the painted
/// spinner requests no repaint and paints the same on two passes.
#[test]
fn reduced_motion_holds_still() -> TestResult {
    use crate::switch::{Geometry, Look};
    use native_theme_egui::native_theme::next::MotionPreference;
    let theme = arc_theme(Preset::KdeBreeze);
    let reduced = |ctx: ThemeContext| ctx.with_motion(MotionPreference::Reduced);
    let r = theme.resolve(&reduced(ThemeContext::light()));
    let (look, g) = (
        Look::next_of(&r).ok_or("no look")?,
        Geometry::next_of(&r).ok_or("no geometry")?,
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

/// The painted arc: `spinner.diameter` across its outer edge at `spinner.stroke_width`.
#[test]
fn the_painted_arc_is_the_themes() -> TestResult {
    let theme = arc_theme(Preset::KdeBreeze);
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

/// The painted arc turns but keeps egui's widest sweep, 240°, at every frame: egui's own
/// `240° · sin(time)` is nothing at time 0, which a still frame catches as a dot.
#[test]
fn the_painted_arc_keeps_its_sweep() -> TestResult {
    let ctx = installed(&arc_theme(Preset::KdeBreeze));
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
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert!(r.switch.disabled_opacity.is_none_or(|o| o == 1.0));
    assert!(r.slider.disabled_opacity.is_none_or(|o| o == 1.0));
    let ctx = installed(&theme);
    let sw = crate::switch::Look::next_of(&r).ok_or("no switch look")?;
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

    let sl = crate::slider::Look::next_of(&r);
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
    let theme = NextTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let sw = crate::switch::Look::next_of(&r).ok_or("no look")?;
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
        Look::next_of(&r).ok_or("no look")?,
        Geometry::next_of(&r).ok_or("no geometry")?,
    );
    let edge = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0x37);
    assert_eq!(sw.unchecked_track_border_color, Some(edge));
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
    let stock =
        Geometry::next_of(&light(&NextTheme::preset(Preset::KdeBreeze))).ok_or("no geometry")?;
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
    use crate::radio_button::{Look, Over};
    // Disabled by its own `.enabled(false)`, and under a disabled `Ui`, whose `disabled_alpha`
    // it is faded by.
    type Add = Box<dyn Fn(&mut egui::Ui) -> egui::Response>;
    let ways: [Add; 2] = [
        Box::new(|ui| ui.add(RadioButton::new(true, "Radio").enabled(false))),
        Box::new(|ui| ui.add_enabled(false, RadioButton::new(true, "Radio"))),
    ];
    let theme = NextTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let (on, off) = (
        Over::next_of(&r, true, false),
        Over::next_of(&r, true, true),
    );
    assert_eq!(off.disabled_opacity, Some(0.5));
    let ground = Look::next_of(&r).background.ok_or("no window background")?;
    let fill = ground.blend(on.rest.fill.ok_or("no checked fill")?);
    let circle = ground.lerp_to_gamma(fill, 0.5);
    let dot = ground.lerp_to_gamma(fill.blend(on.rest.dot.ok_or("no checked dot")?), 0.5);
    let ctx = installed(&theme);
    for add in &ways {
        let (out, _) = click(&ctx, add);
        let shapes = circles(&out);
        assert!(shapes.iter().any(|c| c.fill == circle), "{shapes:#?}");
        assert!(shapes.iter().any(|c| c.fill == dot), "{shapes:#?}");
    }

    let theme = NextTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let off = Over::next_of(&r, true, true);
    assert!(off.disabled_opacity.is_none_or(|o| o == 1.0));
    let stated = off.rest.fill.ok_or("kde-breeze states no disabled fill")?;
    let stated_dot = off.rest.dot.ok_or("kde-breeze states no disabled dot")?;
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
    let theme = NextTheme::preset(Preset::Adwaita);
    let r = light(&theme);
    let sl = crate::slider::Look::next_of(&r);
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
    // The knob's outline: the slider's `Disabled` cell's `inactive` stroke, over the fill.
    let mut outline = egui::Stroke::NONE;
    let _ = response(&ctx, at(0.0), |ui| {
        ui.native_scope(Role::Slider, RoleVariant::Disabled, |ui| {
            outline = ui.visuals().widgets.inactive.fg_stroke
        })
        .response
    });
    assert!(outline.width > 0.0);
    let ring = ground.lerp_to_gamma(ground.blend(outline.color), 0.5);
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
    let theme = NextTheme::preset(Preset::MacosTahoe)
        .with_transform(|r| r.slider.disabled_opacity = Some(0.5));
    let r = theme.resolve(&ThemeContext::dark());
    let sl = crate::slider::Look::next_of(&r);
    let g = crate::slider::Geometry::next_of(&r, 1.0).ok_or("no geometry")?;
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
/// the group, each label over its segment, each faded over the backdrop, painted at opacity 1. On
/// adwaita (0.5) and on windows-11 (0.55, which the calling `Ui`'s own `disabled_alpha` of 1
/// would not have applied), on the window and on a backdrop of the caller's.
#[test]
fn a_disabled_segmented_control_fades_as_one() -> TestResult {
    for (preset, opacity) in [(Preset::Adwaita, 0.5), (Preset::Windows11, 0.55)] {
        let theme = NextTheme::preset(preset);
        let r = light(&theme);
        assert_eq!(
            r.segmented_control.disabled_opacity,
            Some(opacity),
            "{preset:?}"
        );
        let ctx = installed(&theme);
        let look = crate::segmented_control::Look::next_of(&r);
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
            if divider.width() > 0.0 {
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

/// The progress bar is outlined as `progress_bar.track(NONE)`'s stroke states: kde-breeze's 1px
/// in the window text at 20 % inside the bar, adwaita's none not at all.
#[test]
fn the_progress_bar_is_outlined_as_stated() -> TestResult {
    use crate::progress_bar::Bar;
    use native_theme_egui::native_theme::next::WidgetState;
    let theme = NextTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (width, colour) = Bar::next_of(&r)
        .outline
        .ok_or("kde-breeze's bar has no outline")?;
    let [_, height] = r.progress_bar.track(WidgetState::NONE).min_size;
    let fill = native_theme_egui::next::fill_of(&r.progress_bar.fill(WidgetState::NONE), "fill")?
        .ok_or("no progress fill")?;
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0));
    let (out, bar) = response(&ctx, at(0.0), add);
    assert_eq!(Some(bar.rect.height()), height);
    let outline: Vec<_> = rects(&out)
        .into_iter()
        .filter(|r| r.stroke.width > 0.0)
        .collect();
    assert_eq!(outline.len(), 1, "{outline:#?}");
    let outline = outline.first().ok_or("no outline")?;
    assert_eq!(outline.rect, bar.rect);
    assert_eq!(outline.stroke, egui::Stroke::new(width, colour));
    assert!(rects(&out).iter().any(|r| r.fill == fill));

    let theme = NextTheme::preset(Preset::Adwaita);
    assert_eq!(Bar::next_of(&light(&theme)).outline, None);
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), add);
    assert!(rects(&out).iter().all(|r| r.stroke.width == 0.0));
    Ok(())
}

/// With no `desired_width`, the bar is the `Ui`'s available width, at least
/// `progress_bar.track(NONE)`'s minimum width, where egui's own floor is 96: macos-monterey's
/// is wider than a 50-point column, kde-breeze's not.
#[test]
fn the_progress_bar_is_at_least_its_min_width() -> TestResult {
    let column = 50.0;
    let mut wider = 0;
    for preset in [Preset::MacosMonterey, Preset::KdeBreeze] {
        let theme = NextTheme::preset(preset);
        let min = crate::progress_bar::Bar::next_of(&light(&theme))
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
