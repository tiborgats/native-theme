//! E21: the busy progress bar ([`ProgressBar::busy`]), K56's stripes.

use super::*;

use std::sync::Arc;

use native_theme_egui::Note;
use native_theme_egui::native_theme::{Direction, MotionPreference, WidgetState};

/// The busy bar's width in every test: a few pairs of bands.
const WIDTH: f32 = 200.0;

fn busy(ui: &mut egui::Ui) -> egui::Response {
    ui.add(ProgressBar::busy().desired_width(WIDTH))
}

/// The one textured rectangle a pass drew: the bands.
fn bands(out: &egui::FullOutput) -> Result<egui::epaint::RectShape, String> {
    let textured: Vec<_> = rects(out)
        .into_iter()
        .filter(|r| r.brush.is_some())
        .collect();
    match textured.as_slice() {
        [one] => Ok(one.clone()),
        other => Err(format!("{} textured rects", other.len())),
    }
}

/// The bands' phase at `time`: the textured rectangle's left `uv`, in `0.0..1.0`.
fn phase(ctx: &egui::Context, time: f64) -> Result<f32, String> {
    let (out, _) = response(ctx, at(time), busy);
    let uv = bands(&out)?.brush.ok_or("no brush")?.uv;
    Ok(uv.min.x.rem_euclid(1.0))
}

pub(super) fn repaint_delay(out: &egui::FullOutput) -> Result<std::time::Duration, String> {
    Ok(out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .ok_or("no root viewport")?
        .repaint_delay)
}

/// kde-breeze's busy bar: K56's period and stripes, as the preset states them.
fn kde_period_and_width() -> Result<(f32, f32), String> {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let period = r
        .progress_bar
        .indeterminate_period_ms
        .ok_or("kde-breeze states no busy period")?;
    let stripes = r
        .progress_bar
        .indeterminate_stripes
        .ok_or("kde-breeze states no stripes")?;
    Ok((period as f32, stripes.width))
}

fn close(a: f32, b: f32) -> bool {
    let d = (a - b).rem_euclid(1.0);
    d < 1e-4 || d > 1.0 - 1e-4
}

/// The bands' `uv` moves by one pair per `indeterminate_period_ms` (kde-breeze: 800), from left
/// to right: at 0 and a whole period the left edge is at 0, at a quarter period at -0.25; the
/// rectangle's `uv` spans as many pairs as fit in it.
#[test]
fn the_busy_bars_uv_at_0_a_quarter_and_a_whole_period() -> TestResult {
    let (period, width) = kde_period_and_width()?;
    assert_eq!(period, 800.0);
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let quarter = f64::from(period) / 4000.0;
    for (time, expected) in [(0.0, 0.0), (quarter, -0.25), (4.0 * quarter, 0.0)] {
        let got = phase(&ctx, time)?;
        assert!(close(got, expected), "at {time}: {got}, not {expected}");
    }
    let (out, bar) = response(&ctx, at(0.0), busy);
    let shape = bands(&out)?;
    assert_eq!(shape.rect, bar.rect);
    assert_eq!(
        shape.fill,
        egui::Color32::WHITE,
        "the texture's own colours"
    );
    let uv = shape.brush.ok_or("no brush")?.uv;
    assert!((uv.width() - bar.rect.width() / (2.0 * width)).abs() < 1e-4);
    assert_eq!((uv.min.y, uv.max.y), (0.0, 1.0));
    Ok(())
}

/// Over every preset that states no stripes, light and dark, moving and still, the busy bar shows
/// a fill as wide as itself, square corners too (material-3), where egui's own at 0 is only its
/// two rounded ends, of a square bar nothing. A fill that moves as the theme states is a piece of
/// the bar (`indeterminate_motion`'s tests).
#[test]
fn a_busy_bar_without_stripes_is_filled_whole() -> TestResult {
    let (mut square, mut wrong) = (Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            for motion in [MotionPreference::Full, MotionPreference::Reduced] {
                let theme = NtTheme::preset(preset);
                let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_motion(motion)));
                ctx.set_theme(scheme);
                let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
                let r = atlas.resolved(&ctx).ok_or("no theme")?;
                let moves = motion == MotionPreference::Full
                    || r.progress_bar.indeterminate_ignores_motion == Some(true);
                if r.progress_bar.indeterminate_stripes.is_some()
                    || (moves && r.progress_bar.indeterminate_motion.is_some())
                {
                    continue;
                }
                let track = r.progress_bar.track(WidgetState::NONE);
                if native_theme_egui::radius_of(&track).unwrap_or_default() == 0.0 {
                    square.push(preset);
                }
                let groove = native_theme_egui::fill_of(&track, "the groove")?;
                let _ = response(&ctx, at(0.0), busy);
                let (out, bar) = response(&ctx, at(0.1), busy);
                let filled = rects(&out).into_iter().any(|shape| {
                    shape.fill.a() > 0
                        && Some(shape.fill) != groove
                        && (shape.rect.width() - bar.rect.width()).abs() < 1.0
                        && shape.rect.height() > 0.5
                });
                if !filled {
                    let drawn = rects(&out);
                    wrong.push(format!("{preset:?} {scheme:?} {motion:?}: {drawn:?}"));
                }
            }
        }
    }
    assert!(square.contains(&Preset::Material3), "the case: {square:?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A disabled bar whose theme dims by an opacity is faded as one: its groove and its fill are the
/// enabled bar's as seen on the window, or on the colour [`ProgressBar::backdrop`] names, each
/// once at that opacity, the groove not showing through the fill; with a value and busy, over
/// every preset, light and dark, disabled in the `Ui`.
#[test]
fn a_disabled_bar_is_faded_as_one() -> TestResult {
    use super::pixels::{Picture, apart};
    let (mut faded, mut wrong) = (0, Vec::new());
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let theme = NtTheme::preset(preset);
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            let window = crate::reads::window_background(r).ok_or("no background")?;
            let named = egui::Color32::from_rgb(0x60, 0x30, 0x90); // a datum, not a theme value
            for (value, backdrop) in [
                (Some(0.5), None),
                (None, None),
                (Some(0.5), Some(named)),
                (None, Some(named)),
            ] {
                let ground = backdrop.unwrap_or(window);
                // the colours in the middle of the bar's first and last quarter, and the fade
                let read = |off: bool| {
                    let mut alpha = 1.0;
                    let mut show = |ui: &mut egui::Ui| {
                        if off {
                            ui.disable();
                            alpha = ui.visuals().disabled_alpha();
                        }
                        let bar = value.map_or_else(ProgressBar::busy, ProgressBar::new);
                        let bar = bar.desired_width(WIDTH);
                        ui.add(match backdrop {
                            Some(backdrop) => bar.backdrop(backdrop),
                            None => bar,
                        })
                    };
                    let _ = response(&ctx, at(0.0), &mut show);
                    let (out, bar) = response(&ctx, at(0.0), &mut show);
                    let picture = Picture::of(&ctx, out.shapes);
                    let (y, w) = (bar.rect.center().y, bar.rect.width());
                    let seen = [0.25, 0.75]
                        .map(|x| picture.at(ground, egui::pos2(bar.rect.left() + x * w, y)));
                    (seen, alpha)
                };
                let (on, _) = read(false);
                let (off, alpha) = read(true);
                if alpha >= 1.0 {
                    continue;
                }
                faded += 1;
                for (off, on) in off.iter().zip(on) {
                    let want = ground.lerp_to_gamma(on, alpha);
                    if apart(*off, want) > 2 {
                        let case = format!("{preset:?} {scheme:?} {value:?} on {ground:?}");
                        wrong.push(format!("{case}: {off:?}, not {want:?}, enabled {on:?}"));
                    }
                }
            }
        }
    }
    assert!(faded > 0, "no preset dims by an opacity");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// From right to left (`context.direction`) the bands move the other way: at a quarter period
/// the left edge is at +0.25.
#[test]
fn from_right_to_left_the_uv_moves_the_other_way() -> TestResult {
    let (period, _) = kde_period_and_width()?;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let got = phase(&ctx, f64::from(period) / 4000.0)?;
    assert!(close(got, 0.25), "{got}");
    Ok(())
}

/// K532: where the theme states the stripes seen moving against the reading direction
/// (`progress_bar.indeterminate_reversed` true, a short Breeze step), they move the other way:
/// at a quarter period the left edge is at +0.25 from left to right and at -0.25 from right to
/// left; stated false, as kde-breeze at its default step, they keep the reading direction.
#[test]
fn stripes_seen_reversed_move_against_the_reading_direction() -> TestResult {
    let (period, _) = kde_period_and_width()?;
    let quarter = f64::from(period) / 4000.0;
    assert_eq!(
        light(&NtTheme::preset(Preset::KdeBreeze))
            .progress_bar
            .indeterminate_reversed,
        Some(false)
    );
    for (reversed, direction, expected) in [
        (true, Direction::Ltr, 0.25),
        (true, Direction::Rtl, -0.25),
        (false, Direction::Ltr, -0.25),
        (false, Direction::Rtl, 0.25),
    ] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!("[widgets.progress_bar]\nindeterminate_reversed = {reversed}"),
        );
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let got = phase(&ctx, quarter)?;
        assert!(close(got, expected), "{reversed} {direction:?}: {got}");
    }
    Ok(())
}

/// One pass with `ppp` points per pixel; its texture delta kept.
fn texture_pass(ppp: f32) -> Result<Vec<Arc<egui::ColorImage>>, String> {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_pixels_per_point(ppp);
    let mut images = Vec::new();
    for _ in 0..2 {
        let mut out = ctx.run_ui(at(0.0), |ui| {
            let _ = busy(ui);
        });
        images.extend(
            std::mem::take(&mut out.textures_delta.set)
                .into_values()
                .flatten()
                .filter_map(|delta| match delta.image {
                    egui::ImageData::Color(image) if image.resolution()[1] == 1 => Some(image),
                    _ => None,
                }),
        );
        out.textures_delta.clear();
    }
    Ok(images)
}

/// The texture is one row of two bands, each `indeterminate_stripes.width` physical pixels
/// times the scale: the first in `progress_bar.fill(INDETERMINATE)`'s fill, the second in the
/// stripes' colour; it is uploaded once.
#[test]
fn the_bands_are_the_stated_width_at_1_and_2_pixels_per_point() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let stripes = r
        .progress_bar
        .indeterminate_stripes
        .ok_or("kde-breeze states no stripes")?;
    let first = native_theme_egui::fill_of(
        &r.progress_bar.fill(WidgetState::INDETERMINATE),
        "progress_bar.fill(INDETERMINATE).fill",
    )?
    .ok_or("no busy fill")?;
    let second = native_theme_egui::to_color32(stripes.color);
    assert_ne!(first, second);
    for ppp in [1.0, 2.0] {
        let images = texture_pass(ppp)?;
        let [image] = images.as_slice() else {
            return Err(format!("{} band textures at {ppp}", images.len()).into());
        };
        let n = (stripes.width * ppp).round() as usize;
        assert_eq!(image.resolution(), [2 * n, 1], "at {ppp}");
        let (a, b) = image.pixels().split_at(n);
        assert!(a.iter().all(|p| *p == first), "at {ppp}");
        assert!(b.iter().all(|p| *p == second), "at {ppp}");
    }
    Ok(())
}

/// K223: a disabled busy bar is in the disabled fill and the stripes' `disabled_color`, under
/// kde-breeze one colour over its length, and an enabled one beside it keeps its bands.
#[test]
fn a_disabled_busy_bar_is_in_its_own_colours() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let stripes = r.progress_bar.indeterminate_stripes.ok_or("no stripes")?;
    let state = WidgetState::INDETERMINATE | WidgetState::DISABLED;
    let home = "progress_bar.fill(INDETERMINATE).fill";
    let fill = native_theme_egui::fill_of(&r.progress_bar.fill(state), home)?.ok_or("no fill")?;
    let second = stripes.disabled_color.ok_or("no disabled colour")?;
    assert_eq!(native_theme_egui::to_color32(second), fill, "one colour");
    assert_ne!(native_theme_egui::to_color32(stripes.color), fill);
    let bare = theme.clone().with_transform(|r| {
        if let Some(stripes) = &mut r.progress_bar.indeterminate_stripes {
            stripes.disabled_color = None;
        }
    });
    for (theme, want) in [
        (&theme, second),
        // where it is unstated, the enabled bar's
        (&bare, stripes.color),
    ] {
        let ctx = installed_still(theme);
        let mut images = Vec::new();
        for _ in 0..3 {
            let mut out = ctx.run_ui(at(0.0), |ui| {
                let _ = busy(ui);
                ui.add_enabled_ui(false, busy);
            });
            let set = std::mem::take(&mut out.textures_delta.set);
            images.extend(set.into_values().flatten().filter_map(|delta| {
                let egui::ImageData::Color(image) = delta.image;
                (image.resolution()[1] == 1).then_some(image)
            }));
            out.textures_delta.clear();
        }
        assert_eq!(images.len(), 2, "each bar's bands are loaded once");
        let disabled = images
            .iter()
            .find(|image| image.pixels().first() == Some(&fill))
            .ok_or("no disabled bands")?;
        let (a, b) = disabled.pixels().split_at(disabled.width() / 2);
        assert!(a.iter().all(|p| *p == fill));
        let want = native_theme_egui::to_color32(want);
        assert!(b.iter().all(|p| *p == want), "{b:?}");
    }
    Ok(())
}

/// Under reduced motion, and under none, the bands stand still at phase 0 and ask for no
/// repaint, where the theme leaves `indeterminate_ignores_motion` unstated or states it false;
/// with full motion, and under every preference where it states it true (kde-breeze's, K56,
/// K110: Breeze's stripes go on at an animation factor of 0), they ask for the pass at which
/// they next move by one texel: a pair of bands, twice the stated width in physical pixels at
/// one pixel per point, passes in the stated period; and the bands move between two times.
#[test]
fn the_busy_bar_stands_still_under_reduced_motion() -> TestResult {
    let breeze = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&breeze).progress_bar.indeterminate_ignores_motion,
        Some(true),
        "kde-breeze states it"
    );
    let (period_ms, width) = kde_period_and_width()?;
    let step = f64::from(period_ms) / 1000.0 / f64::from(width + width);
    let next = ((0.3 / step).floor() + 1.0) * step - 0.3;
    for (ignores, motion, moves) in [
        (Some(true), MotionPreference::Full, true),
        (Some(true), MotionPreference::Reduced, true),
        (Some(true), MotionPreference::None, true),
        (None, MotionPreference::Full, true),
        (None, MotionPreference::Reduced, false),
        (None, MotionPreference::None, false),
        (Some(false), MotionPreference::Full, true),
        (Some(false), MotionPreference::Reduced, false),
        (Some(false), MotionPreference::None, false),
    ] {
        let theme = breeze
            .clone()
            .with_transform(move |r| r.progress_bar.indeterminate_ignores_motion = ignores);
        let case = (ignores, motion);
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_motion(motion)));
        // egui repaints its first passes itself (the fonts, the first layout).
        for time in [0.0, 0.05, 0.1] {
            let _ = response(&ctx, at(time), busy);
        }
        let (out, _) = response(&ctx, at(0.3), busy);
        let delay = repaint_delay(&out)?;
        if moves {
            assert!(
                delay > std::time::Duration::ZERO && (delay.as_secs_f64() - next).abs() < 1e-4,
                "{case:?}: {delay:?}, the next step in {next} s"
            );
            // a quarter of kde-breeze's 800 ms period later the bands stand a quarter on
            let (at_03, at_05) = (phase(&ctx, 0.3)?, phase(&ctx, 0.5)?);
            assert!(close(at_05, at_03 - 0.25), "{case:?}: {at_03} then {at_05}");
        } else {
            assert!(
                delay > std::time::Duration::from_secs(1),
                "{case:?}: {delay:?}"
            );
            assert!(close(phase(&ctx, 0.3)?, 0.0), "{case:?}");
            assert!(close(phase(&ctx, 0.5)?, 0.0), "{case:?}");
        }
    }
    Ok(())
}

/// Without a period (`indeterminate_period_ms` unstated) the stripes stand still and nothing is
/// noted; with one of 0, the theme's "the stripes stand still" (Breeze's `ProgressBarAnimated`
/// off, K492), they stand still too and nothing is noted either.
#[test]
fn a_period_of_0_is_a_still_bar_and_no_note() -> TestResult {
    let home = Note::unmapped("progress_bar.indeterminate_period_ms");
    for period in [None, Some(0)] {
        let theme = NtTheme::preset(Preset::KdeBreeze)
            .with_transform(move |r| r.progress_bar.indeterminate_period_ms = period);
        assert!(
            !crate::fills_unmapped(&light(&theme)).contains(&home),
            "{period:?}"
        );
        let ctx = installed(&theme);
        for time in [0.0, 0.05, 0.1] {
            let _ = response(&ctx, at(time), busy);
        }
        assert!(close(phase(&ctx, 0.2)?, 0.0), "{period:?}");
        assert!(close(phase(&ctx, 0.5)?, 0.0), "{period:?}");
        let (out, _) = response(&ctx, at(0.6), busy);
        assert_ne!(
            repaint_delay(&out)?,
            std::time::Duration::ZERO,
            "{period:?}"
        );
    }
    let stock = light(&NtTheme::preset(Preset::KdeBreeze));
    assert!(!crate::fills_unmapped(&stock).contains(&home));
    Ok(())
}

/// The track lies under the bands and no line over them: kde-breeze's busy fill states no
/// stroke (K56), so nothing with a line is painted after the bands, which cover the whole bar.
#[test]
fn no_line_lies_over_the_bands_under_kde_breeze() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (out, bar) = response(&ctx, at(0.0), busy);
    let all = rects(&out);
    let at_bands = all
        .iter()
        .position(|r| r.brush.is_some())
        .ok_or("no bands")?;
    assert_eq!(all.get(at_bands).map(|r| r.stroke.width), Some(0.0));
    let (under, over) = all.split_at(at_bands);
    assert!(
        over.iter()
            .skip(1)
            .all(|r| r.stroke.width == 0.0 || !r.rect.intersects(bar.rect)),
        "{over:#?}"
    );
    // kde-breeze's track has its 1 px line (U55), painted first, its 1.001 pen centred on the
    // groove's stated 0.5 in (probe FP), so reaching 0.0005 past the bar
    let reach = super::pen_reach(
        &light(&NtTheme::preset(Preset::KdeBreeze))
            .progress_bar
            .track(native_theme_egui::native_theme::WidgetState::NONE),
    );
    let lined = super::gridded(bar.rect.expand(reach));
    assert!(
        under
            .iter()
            .any(|r| super::gridded(r.rect) == lined && r.stroke.width > 0.0)
    );
    Ok(())
}

/// A bar with a value shows that value: 0.2, then 0.8 in the next pass, the fill 0.8 of the
/// width at once (no easing).
#[test]
fn a_known_value_jumps() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let bar = |p: f32| move |ui: &mut egui::Ui| ui.add(ProgressBar::new(p).desired_width(WIDTH));
    let _ = response(&ctx, at(0.0), bar(0.2));
    let (_, response) = response(&ctx, at(0.016), bar(0.8));
    let fill = Parts::of(&response)
        .and_then(|parts| parts.get("fill"))
        .ok_or("no fill part")?;
    assert!((fill.width() - 0.8 * response.rect.width()).abs() < 1e-3);
    Ok(())
}

/// The busy bar's AccessKit node is a `ProgressIndicator` with no numeric value: with the
/// stripes, without them (egui's bar at 0), and with no atlas.
#[test]
fn the_busy_bar_reports_no_value() -> TestResult {
    use egui::accesskit::Role as AkRole;
    let ctx = bare();
    let (out, bar) = response(&ctx, at(0.0), |ui| {
        ui.add(egui::ProgressBar::new(0.0).animate(true))
    });
    assert_eq!(node(&out, bar.id).numeric_value(), Some(0.0), "egui's own");
    let plain = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.progress_bar.indeterminate_stripes = None);
    for (case, ctx) in [
        ("stripes", installed(&NtTheme::preset(Preset::KdeBreeze))),
        ("no stripes", installed(&plain)),
        ("no atlas", bare()),
    ] {
        let (out, bar) = response(&ctx, at(0.0), busy);
        let node = node(&out, bar.id);
        assert_eq!(node.role(), AkRole::ProgressIndicator, "{case}");
        assert_eq!(node.numeric_value(), None, "{case}");
        let textured = rects(&out).iter().any(|r| r.brush.is_some());
        assert_eq!(textured, case == "stripes", "{case}");
    }
    Ok(())
}
