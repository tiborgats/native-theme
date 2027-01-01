//! E18 (the 0.8.3 spec): the spinner that is an icon, turned in its room, its stand-in where the
//! theme has no such icon, and its fade.

// a build without an icon set has no test of an icon
#![cfg_attr(
    not(any(feature = "material-icons", feature = "system-icons")),
    allow(dead_code)
)]

use super::*;

use native_theme_egui::Note;
use native_theme_egui::native_theme::icons::IconSet;

/// Reads every SVG as one white texel: this crate has no SVG loader, and an image egui cannot
/// load is drawn as its error text.
struct Blank;

impl egui::load::ImageLoader for Blank {
    fn id(&self) -> &str {
        concat!(module_path!(), "::Blank")
    }

    fn load(&self, _: &egui::Context, uri: &str, _: egui::SizeHint) -> egui::load::ImageLoadResult {
        if !egui::load::has_extension(uri, "svg") {
            return Err(egui::load::LoadError::NotSupported);
        }
        let image = egui::ColorImage::new([1, 1], vec![egui::Color32::WHITE]);
        Ok(egui::load::ImagePoll::Ready {
            image: std::sync::Arc::new(image),
        })
    }

    fn forget(&self, _: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

/// `preset` with its icons from `set`, the system's theme where it is a freedesktop one.
fn with_set(preset: Preset, set: IconSet) -> NtTheme {
    NtTheme::preset(preset).with_transform(move |r| {
        r.icons.set = set;
        r.icons.theme = None;
    })
}

/// The meshes of a pass.
fn meshes(out: &egui::FullOutput) -> Vec<std::sync::Arc<egui::Mesh>> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .collect()
}

/// The arcs of a pass: each one's stroke width and colour.
fn arcs(out: &egui::FullOutput) -> Vec<(f32, egui::Color32)> {
    flat(&out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Path(path) => match path.stroke.color {
                egui::epaint::ColorMode::Solid(color) => Some((path.stroke.width, color)),
                egui::epaint::ColorMode::UV(_) => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether `mesh` is an image in `rect` turned by `angle` about its middle.
fn is_turned(mesh: &egui::Mesh, rect: egui::Rect, angle: f32) -> bool {
    let mut want = egui::Mesh::with_texture(mesh.texture_id);
    let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    want.add_rect_with_uv(rect, whole, egui::Color32::WHITE);
    want.rotate(egui::emath::Rot2::from_angle(angle), rect.center());
    mesh.vertices.len() == want.vertices.len()
        && mesh
            .vertices
            .iter()
            .zip(&want.vertices)
            .all(|(a, b)| a.uv == b.uv && (a.pos - b.pos).length() < 1.0e-3)
}

/// K68, K69, K134: kde-breeze's spinner is the icon theme's cog (`process-working-symbolic`), in
/// the theme's text colour, 32 large in the middle of the 36 it takes, turned clockwise once in
/// 2 s. The theme is a fixture in a child process (`native_theme_test_fixtures`).
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn kdes_spinner_is_the_turned_cog_in_its_room() -> TestResult {
    use native_theme_test_fixtures::{
        Child, follow_color_scheme, in_child, run, write_scalable_theme,
    };
    const NAME: &str = "tests::spinner::kdes_spinner_is_the_turned_cog_in_its_room";
    const COG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><style id="current-color-scheme">.ColorScheme-Text { color:#010203; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M3 3h16v16H3z"/></svg>"#;
    if !in_child() {
        run(NAME, Child::kde("cogs"), |icons| {
            write_scalable_theme(icons, "cogs", &[("process-working-symbolic", COG)])?;
            follow_color_scheme(icons, "cogs")
        })?;
        return Ok(());
    }
    let theme = with_set(Preset::KdeBreeze, IconSet::Freedesktop);
    let ctx = installed(&theme);
    ctx.add_image_loader(std::sync::Arc::new(Blank));
    let _ = pass(&ctx, at(0.0), |ui| {
        ui.add(Spinner::new());
    });
    for (time, angle) in [
        (0.5, 0.25 * std::f32::consts::TAU),
        (2.0, 0.0),
        (3.0, 0.5 * std::f32::consts::TAU),
    ] {
        let (out, r) = response(&ctx, at(time), |ui| ui.add(Spinner::new()));
        assert_eq!(r.rect.size(), egui::Vec2::splat(36.0));
        let icon = egui::Rect::from_center_size(r.rect.center(), egui::Vec2::splat(32.0));
        let drawn = meshes(&out);
        let [mesh] = drawn.as_slice() else {
            return Err(format!("{time}: {} meshes, not one image", drawn.len()).into());
        };
        assert!(is_turned(mesh, icon, angle), "{time}: {mesh:?}");
        assert!(
            mesh.vertices
                .iter()
                .all(|v| v.color == egui::Color32::WHITE)
        );
    }
    let text = light(&theme).colors.window.foreground.ok_or("the text")?;
    let [r, g, b, _] = text.to_srgb8();
    let kept = crate::spinner::kept_frames(&ctx);
    let [cog] = kept.as_slice() else {
        return Err(format!("{} sources, not one", kept.len()).into());
    };
    let cog = String::from_utf8(cog.to_vec())?;
    let rule = format!(".ColorScheme-Text {{ color:#{r:02x}{g:02x}{b:02x}; }}");
    assert!(cog.contains(&rule), "{rule}: {cog}");
    Ok(())
}

/// Under reduced motion an icon spinner stands still, upright, from its first pass, and asks for
/// no frame.
#[cfg(feature = "material-icons")]
#[test]
fn an_icon_spinner_stands_still_under_reduced_motion() -> TestResult {
    let ctx = installed_still(&with_set(Preset::KdeBreeze, IconSet::Material));
    ctx.add_image_loader(std::sync::Arc::new(Blank));
    let mut passes = Vec::new();
    for time in [0.0, 0.1, 0.2, 0.3, 0.7] {
        let (out, r) = response(&ctx, at(time), |ui| ui.add(Spinner::new()));
        assert_eq!(r.rect.size(), egui::Vec2::splat(36.0));
        let shown = flat(&out.shapes);
        let icon = egui::Rect::from_center_size(r.rect.center(), egui::Vec2::splat(32.0));
        assert!(
            matches!(shown.as_slice(), [egui::Shape::Rect(image)]
                if image.rect == icon && image.fill == egui::Color32::WHITE),
            "{time}: {shown:?}"
        );
        passes.push((shown, repaint_delay(&out)?));
    }
    let [.., before, last] = passes.as_slice() else {
        return Err("five passes".into());
    };
    assert_eq!(before.0, last.0);
    assert_eq!(last.1, std::time::Duration::MAX);
    Ok(())
}

/// How long after a pass the root viewport's next one is asked for.
fn repaint_delay(out: &egui::FullOutput) -> Result<std::time::Duration, &'static str> {
    let root = out.viewport_output.get(&egui::ViewportId::ROOT);
    Ok(root.ok_or("no root viewport")?.repaint_delay)
}

/// An icon spinner whose theme states no period turns once a second, as egui's own; a period of
/// 0, in which nothing can turn, holds it still and is noted.
#[cfg(feature = "material-icons")]
#[test]
fn an_icon_spinner_without_a_period_turns_as_eguis() -> TestResult {
    let turned = |period: Option<f32>| {
        let theme = with_set(Preset::KdeBreeze, IconSet::Material).with_transform(move |r| {
            r.spinner.period_ms = period;
        });
        let ctx = installed(&theme);
        ctx.add_image_loader(std::sync::Arc::new(Blank));
        let _ = pass(&ctx, at(0.0), |ui| {
            ui.add(Spinner::new());
        });
        let (out, r) = response(&ctx, at(0.25), |ui| ui.add(Spinner::new()));
        let mut notes = Vec::new();
        crate::spinner::noted(&light(&theme), &mut notes);
        let icon = egui::Rect::from_center_size(r.rect.center(), egui::Vec2::splat(32.0));
        (meshes(&out), icon, notes)
    };
    let (drawn, icon, notes) = turned(None);
    let [mesh] = drawn.as_slice() else {
        return Err(format!("{} meshes, not one image", drawn.len()).into());
    };
    assert!(is_turned(mesh, icon, 0.25 * std::f32::consts::TAU));
    assert_eq!(notes, vec![]);
    let (drawn, _, notes) = turned(Some(0.0));
    assert!(drawn.is_empty(), "upright, an image that is not turned");
    assert_eq!(notes, vec![Note::unmapped("spinner.period_ms")]);
    Ok(())
}

/// Where the icon set has no busy icon the arc stands in, as large as the icon and in its room:
/// at the stroke the theme states, or, as kde-breeze states none, egui's own.
#[test]
fn the_arc_stands_in_for_a_missing_busy_icon() -> TestResult {
    for (patch, width) in [("", 3.0), ("[widgets.spinner]\nstroke_width = 5.0\n", 5.0)] {
        let theme = patched_theme(Preset::KdeBreeze, patch).with_transform(|r| {
            r.icons.set = IconSet::SfSymbols;
        });
        let ctx = installed(&theme);
        for time in [0.0, 0.5] {
            let _ = pass(&ctx, at(time), |ui| {
                ui.add(Spinner::new());
            });
        }
        let (out, r) = response(&ctx, at(1.0), |ui| ui.add(Spinner::new()));
        assert_eq!(r.rect.size(), egui::Vec2::splat(36.0));
        let color = crate::spinner::Look::of(&light(&theme)).fill_color;
        assert_eq!(arcs(&out), vec![(width, color)]);
        let radius = 0.5 * (32.0 - width);
        for shape in flat(&out.shapes) {
            let egui::Shape::Path(path) = shape else {
                continue;
            };
            for p in &path.points {
                let d = (*p - r.rect.center()).length();
                assert!((d - radius).abs() < 1.0e-3, "{d} != {radius}");
            }
        }
    }
    Ok(())
}

/// The arc sweeps as egui's own, 240° times the sine of the time from where the turn has come to
/// (egui-0.38.0 `src/widgets/spinner.rs`, `Spinner::paint_at`), backwards where the sine is
/// below 0.
#[test]
fn the_arc_sweeps_as_eguis() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.icons.set = IconSet::SfSymbols;
    });
    let ctx = installed(&theme);
    for time in [1.0_f64, 2.5, 4.0] {
        let _ = pass(&ctx, at(time - 0.5), |ui| {
            ui.add(Spinner::new());
        });
        let (out, r) = response(&ctx, at(time), |ui| ui.add(Spinner::new()));
        let paths: Vec<Vec<egui::Pos2>> = flat(&out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Path(path) => Some(path.points),
                _ => None,
            })
            .collect();
        let [points] = paths.as_slice() else {
            return Err(format!("{time}: one arc: {paths:?}").into());
        };
        let n = f64::from(u32::try_from(points.len())?);
        let angle = |p: egui::Pos2| {
            let d = p - r.rect.center();
            f64::from(d.y).atan2(f64::from(d.x))
        };
        let wrap = |a: f64| {
            (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
        };
        let turn = time * std::f64::consts::TAU;
        let sweep = 240f64.to_radians() * time.sin();
        let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
            return Err(format!("{time}: an arc of no points").into());
        };
        assert!(
            wrap(angle(first) - turn).abs() < 1.0e-3,
            "{time}: the start"
        );
        let want = wrap(turn + sweep * (n - 1.0) / n);
        assert!(wrap(angle(last) - want).abs() < 1.0e-3, "{time}: the end");
    }
    Ok(())
}

/// K68: the spinner comes from nothing in 100 ms by an ease-out cubic, goes back to nothing when
/// it is stopped, keeping its room, and is drawn and asks for frames no more; it comes again the
/// same way. A theme that states no fade, and a user who asked for less motion, have it whole at
/// once, and gone at once.
#[test]
fn the_spinner_fades_in_and_out() -> TestResult {
    let whole = |theme: &NtTheme| crate::spinner::Look::of(&light(theme)).fill_color;
    let shown = |ctx: &egui::Context, ms: f64, running: bool| {
        let (out, r) = response(ctx, at(2.0 + ms / 1000.0), |ui| {
            ui.add(Spinner::new().running(running))
        });
        (arcs(&out), r.rect.size(), repaint_delay(&out))
    };
    let kde = arc_theme(Preset::KdeBreeze);
    let ctx = installed(&kde);
    let color = whole(&kde);
    for (ms, running, opacity) in [
        (0.0, true, 0.0),
        (50.0, true, 0.875),
        (100.0, true, 1.0),
        (500.0, true, 1.0),
        (510.0, false, 1.0),
        (560.0, false, 0.125),
        (610.0, false, 0.0),
        (700.0, false, 0.0),
        (710.0, false, 0.0),
        (720.0, true, 0.0),
        (770.0, true, 0.875),
    ] {
        let (arcs, size, delay) = shown(&ctx, ms, running);
        assert_eq!(size, egui::Vec2::splat(36.0), "{ms}");
        if opacity == 0.0 {
            assert_eq!(arcs, vec![], "{ms}");
        } else {
            let [(_, drawn)] = arcs.as_slice() else {
                return Err(format!("{ms}: {arcs:?}").into());
            };
            let want = color.gamma_multiply(opacity);
            for (a, b) in drawn.to_array().into_iter().zip(want.to_array()) {
                assert!(a.abs_diff(b) <= 1, "{ms}: {drawn:?}, not {want:?}");
            }
        }
        if ms == 710.0 {
            assert_eq!(delay?, std::time::Duration::MAX, "stopped, it rests");
        }
    }
    let adwaita = arc_theme(Preset::Adwaita);
    assert_eq!(light(&adwaita).spinner.fade, None, "the premise");
    for (ctx, color) in [
        (installed(&adwaita), whole(&adwaita)),
        (installed_still(&kde), color),
    ] {
        for (ms, running) in [(0.0, true), (10.0, false), (20.0, true)] {
            let (arcs, ..) = shown(&ctx, ms, running);
            let want = if running { vec![color] } else { vec![] };
            assert_eq!(arcs.iter().map(|arc| arc.1).collect::<Vec<_>>(), want);
        }
    }
    Ok(())
}

/// K244: in a disabled `Ui` the spinner is in `spinner.disabled_color`, its opacity the colour's
/// alone, whatever egui's fade there; where the theme states none egui fades it as before.
#[test]
fn a_disabled_spinner_takes_its_own_colour() -> TestResult {
    let kde = arc_theme(Preset::KdeBreeze);
    let r = light(&kde);
    let stated = r.spinner.disabled_color.ok_or("no disabled colour")?;
    let opaque = native_theme_egui::to_color32(stated.with_alpha(1.0));
    let bare = kde
        .clone()
        .with_transform(|r| r.spinner.disabled_color = None);
    let own = crate::spinner::Look::of(&r).fill_color;
    for (theme, alpha, want) in [
        (&kde, 1.0, opaque.gamma_multiply(stated.a)),
        (&kde, 0.5, opaque.gamma_multiply(stated.a)),
        (&bare, 0.5, own.gamma_multiply(0.5)),
    ] {
        let ctx = installed_still(theme);
        let (out, _) = response(&ctx, at(1.0), |ui| {
            ui.visuals_mut().disabled_alpha = alpha;
            ui.add_enabled(false, Spinner::new())
        });
        let drawn = arcs(&out);
        let [(_, drawn)] = drawn.as_slice() else {
            return Err(format!("{drawn:?}").into());
        };
        for (a, b) in drawn.to_array().into_iter().zip(want.to_array()) {
            assert!(a.abs_diff(b) <= 1, "{alpha}: {drawn:?}, not {want:?}");
        }
        let (out, _) = response(&ctx, at(1.1), |ui| ui.add(Spinner::new()));
        assert_eq!(arcs(&out).first().map(|arc| arc.1), Some(own), "enabled");
    }
    Ok(())
}

/// An enabled and a disabled spinner side by side each keep their picture.
#[cfg(feature = "material-icons")]
#[test]
fn a_disabled_spinner_keeps_a_picture_of_its_own() {
    let ctx = installed_still(&indicator_theme(Preset::KdeBreeze, IconSet::Material));
    ctx.add_image_loader(std::sync::Arc::new(Blank));
    let draw = || {
        let _ = pass(&ctx, idle(), |ui| {
            ui.add(Spinner::new());
            ui.add_enabled(false, Spinner::new());
        });
        crate::spinner::kept_picture(&ctx)
    };
    let (first, second) = (draw(), draw());
    assert!(first.upgrade().is_some() && std::sync::Weak::ptr_eq(&first, &second));
}

/// A spinner a widget is added above in every pass stands whole once it has come: egui's own id
/// for it is another in each pass, its place among the spinners of its `Ui` the same.
#[test]
fn a_spinner_moved_by_a_widget_above_does_not_blink() {
    let kde = arc_theme(Preset::KdeBreeze);
    let color = crate::spinner::Look::of(&light(&kde)).fill_color;
    let ctx = installed(&kde);
    let mut ids = std::collections::HashSet::new();
    for rows in 0..30_u32 {
        let time = 2.0 + f64::from(rows) * 0.016;
        let (out, r) = response(&ctx, at(time), |ui| {
            for row in 0..rows {
                ui.label(format!("row {row}"));
            }
            ui.add(Spinner::new())
        });
        ids.insert(r.id);
        if time > 2.1 {
            let drawn: Vec<_> = arcs(&out).into_iter().map(|arc| arc.1).collect();
            assert_eq!(drawn, [color], "{rows} rows above");
        }
    }
    assert!(ids.len() > 1, "the premise: egui's id moves");
}

/// Where a spinner comes before another, the new one fades in and the one there stands whole
/// where their items salt them; unsalted they are told by their places, and the last fades in.
#[test]
fn a_salt_names_a_spinner_among_others() {
    let ctx = installed(&arc_theme(Preset::KdeBreeze));
    let rows = |time: f64, salted: bool, items: &[&str]| {
        let mut drawn = Vec::new();
        for item in items {
            drawn.push((*item, egui::Rect::NOTHING));
        }
        let out = pass(&ctx, at(time), |ui| {
            for (item, rect) in &mut drawn {
                ui.horizontal(|ui| {
                    ui.label(*item);
                    let spinner = Spinner::new();
                    let spinner = if salted {
                        spinner.id_salt(*item)
                    } else {
                        crate::spinner::Configured::from(spinner)
                    };
                    *rect = ui.add(spinner).rect;
                });
            }
        });
        let shown = flat(&out.shapes);
        drawn
            .iter()
            .filter(|(_, rect)| {
                shown.iter().any(|shape| match shape {
                    egui::Shape::Path(path) => {
                        rect.contains_rect(egui::Rect::from_points(&path.points))
                    }
                    _ => false,
                })
            })
            .map(|(item, _)| item.to_string())
            .collect::<Vec<_>>()
    };
    for (start, salted, whole) in [(1.0, true, "old"), (5.0, false, "new")] {
        for later in [0.0, 0.5] {
            let _ = rows(start + later, salted, &["old"]);
        }
        let shown = rows(start + 0.6, salted, &["new", "old"]);
        assert_eq!(shown, [whole], "salted {salted}: the first pass of both");
        let shown = rows(start + 1.0, salted, &["new", "old"]);
        assert_eq!(shown, ["new", "old"], "salted {salted}: both have come");
    }
}

/// A context keeps one picture of a spinner's: another scheme or another atlas leaves none of
/// the last one's behind, and a picture the colour scheme does not colour serves both schemes.
#[cfg(feature = "material-icons")]
#[test]
fn a_context_keeps_one_spinner_picture() {
    let theme = indicator_theme(Preset::KdeBreeze, IconSet::Material);
    let ctx = installed_still(&theme);
    let draw = || {
        let _ = pass(&ctx, idle(), |ui| {
            ui.add(Spinner::new());
        });
        crate::spinner::kept_picture(&ctx)
    };
    let light = draw();
    ctx.set_theme(egui::Theme::Dark);
    let dark = draw();
    assert!(light.upgrade().is_some(), "a mode switch");
    assert!(std::sync::Weak::ptr_eq(&light, &dark), "a mode switch");
    let accent = theme.with_transform(|r| {
        r.spinner.color = native_theme_egui::native_theme::Color::from_srgb8(1, 2, 3, 255);
    });
    atlas_of(&accent, |ctx| {
        ctx.with_motion(native_theme_egui::native_theme::MotionPreference::Reduced)
    })
    .install(&ctx);
    assert!(dark.upgrade().is_none(), "gone with the atlas's icons");
    assert!(draw().upgrade().is_some());
}

/// The same of a freedesktop icon: of one that takes the scheme's colours a mode switch keeps
/// the new scheme's alone, and one without the style sheet those are written in serves both.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn a_context_keeps_one_freedesktop_spinner_picture() -> TestResult {
    use native_theme_test_fixtures::{
        Child, follow_color_scheme, in_child, run, write_scalable_theme,
    };
    const NAME: &str = "tests::spinner::a_context_keeps_one_freedesktop_spinner_picture";
    const SCHEMED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><style id="current-color-scheme">.ColorScheme-Text { color:#010203; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M3 3h16v16H3z"/></svg>"#;
    const PLAIN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><path fill="#010203" d="M3 3h16v16H3z"/></svg>"##;
    if !in_child() {
        run(NAME, Child::kde("cogs"), |icons| {
            for (name, cog) in [("cogs", SCHEMED), ("plain", PLAIN)] {
                write_scalable_theme(icons, name, &[("process-working-symbolic", cog)])?;
                follow_color_scheme(icons, name)?;
            }
            Ok(())
        })?;
        return Ok(());
    }
    for (name, serves_both) in [("cogs", false), ("plain", true)] {
        let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
            r.icons.set = IconSet::Freedesktop;
            r.icons.theme = Some(name.into());
        });
        let ctx = installed(&theme);
        ctx.add_image_loader(std::sync::Arc::new(Blank));
        let draw = |time: f64| {
            for later in [0.0, 0.5] {
                let _ = pass(&ctx, at(time + later), |ui| {
                    ui.add(Spinner::new());
                });
            }
            crate::spinner::kept_picture(&ctx)
        };
        let light = draw(0.0);
        assert!(light.upgrade().is_some(), "{name}");
        ctx.set_theme(egui::Theme::Dark);
        let dark = draw(1.0);
        assert!(dark.upgrade().is_some(), "{name}");
        assert_eq!(light.upgrade().is_some(), serves_both, "{name}");
        ctx.set_theme(egui::Theme::Light);
        let _ = draw(2.0);
        assert_eq!(dark.upgrade().is_some(), serves_both, "{name}: back");
    }
    Ok(())
}

/// 0.8.2's ways of building a spinner, `Spinner {}` among them, build the one `Spinner::new()`
/// and a `Configured` spinner running with no salt build: the same picture.
#[test]
fn a_spinner_is_built_as_in_0_8_2() {
    let theme = arc_theme(Preset::KdeBreeze);
    let drawn = |add: &dyn Fn(&mut egui::Ui) -> egui::Response| {
        let ctx = installed(&theme);
        let _ = response(&ctx, at(0.0), add);
        let (out, r) = response(&ctx, at(1.0), add);
        (flat(&out.shapes), r.rect)
    };
    let new = drawn(&|ui| ui.add(Spinner::new()));
    assert!(!new.0.is_empty());
    assert_eq!(drawn(&|ui| ui.add(Spinner {})), new);
    assert_eq!(drawn(&|ui| ui.add(Spinner::default())), new);
    assert_eq!(drawn(&|ui| ui.add(Spinner::new().running(true))), new);
}

/// A stopped spinner with no atlas keeps the room of egui's and draws nothing, and a stopped one
/// is no busy indicator to a screen reader.
#[test]
fn a_stopped_spinner_keeps_its_room_and_says_nothing() {
    use egui::accesskit;
    let (_, running) = response(&bare(), at(1.0), |ui| ui.add(Spinner::new()));
    let (out, stopped) = response(&bare(), at(1.0), |ui| ui.add(Spinner::new().running(false)));
    assert_eq!(running.rect, stopped.rect);
    assert!(flat(&out.shapes).is_empty());
    for (running, busy) in [(true, true), (false, false)] {
        let ctx = installed(&arc_theme(Preset::KdeBreeze));
        let (out, _) = response(&ctx, at(1.0), |ui| ui.add(Spinner::new().running(running)));
        let nodes = out.platform_output.accesskit_update.map(|u| u.nodes);
        let says = nodes
            .unwrap_or_default()
            .iter()
            .any(|(_, node)| node.role() == accesskit::Role::ProgressIndicator);
        assert_eq!(says, busy, "{running}");
    }
}

/// `spinner.fade` whose timing draws no curve is noted and drawn at once.
#[test]
fn an_undrawable_spinner_fade_is_noted_and_at_once() {
    use native_theme_egui::native_theme::{Timing, Transition};
    let theme = arc_theme(Preset::KdeBreeze).with_transform(|r| {
        r.spinner.fade = r.spinner.fade.map(|fade| Transition {
            timing: Timing::CubicBezier(1.5, 0.0, 0.5, 1.0),
            ..fade
        });
    });
    assert!(crate::fills_unmapped(&light(&theme)).contains(&Note::unmapped("spinner.fade")));
    let (out, _) = response(&installed(&theme), at(1.0), |ui| ui.add(Spinner::new()));
    assert_eq!(arcs(&out).len(), 1);
}
