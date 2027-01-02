//! The busy progress bar whose fill moves as the theme states
//! (`progress_bar.indeterminate_motion`): GNOME's block (gnome-black-box.md GN-84.17), macOS 26's
//! growing fill (MAC-49.1) and Windows' two segments (windows.md E69).

use super::busy::repaint_delay;
use super::pixels::Picture;
use super::*;

use std::time::Duration;

use native_theme_egui::Note;
use native_theme_egui::native_theme::{Direction, MotionPreference};

const WIDTH: f32 = 200.0;
const RED: egui::Color32 = egui::Color32::RED;
const BLUE: egui::Color32 = egui::Color32::BLUE;

/// The fill red and the groove blue, so that each is told from the other.
const COLOURS: &str = "[[widgets.progress_bar.rules]]\nstates = []\n\
    fill.fill = \"#ff0000\"\ntrack.fill = \"#0000ff\"\n";

const SLIDE: &str =
    "indeterminate_period_ms = 3100\nindeterminate_motion = { slide = { length = 0.2 } }\n";
const GROW: &str = "indeterminate_period_ms = 1900\nindeterminate_motion = \"grow_shrink\"\n";
const SEGMENTS: &str = "indeterminate_period_ms = 2000\nindeterminate_motion = { segments = [\
    { length = 0.4, from = -0.4, to = 1.2, start_ms = 0, end_ms = 1500, \
    timing = { cubic_bezier = [0.4, 0.0, 0.6, 1.0] } }, \
    { length = 0.6, from = -0.9, to = 0.996, start_ms = 750, end_ms = 2000, \
    timing = { cubic_bezier = [0.4, 0.0, 0.6, 1.0] } }] }\n";

/// `motion` and the two colours over a preset that states no stripes.
fn theme(motion: &str) -> NtTheme {
    patched_theme(
        Preset::Adwaita,
        &format!("[widgets.progress_bar]\n{motion}\n{COLOURS}"),
    )
}

/// Pieces of a bar, each from and to which part of its width.
type Pieces = Vec<[f32; 2]>;

/// The pieces of `colour` a busy bar of `ctx` draws at `time`, and how long until the next frame
/// is asked for.
fn pieces(
    ctx: &egui::Context,
    time: f64,
    colour: egui::Color32,
) -> Result<(Pieces, Duration), Box<dyn std::error::Error>> {
    let busy = |ui: &mut egui::Ui| ui.add(ProgressBar::busy().desired_width(WIDTH));
    // egui repaints its first passes itself (the fonts, the first layout)
    for before in [0.03, 0.02, 0.01] {
        let _ = response(ctx, at(time - before), busy);
    }
    let (out, bar) = response(ctx, at(time), busy);
    let pieces = rects(&out)
        .into_iter()
        .filter(|shape| shape.fill == colour)
        .map(|shape| {
            [shape.rect.left(), shape.rect.right()]
                .map(|edge| (edge - bar.rect.left()) / bar.rect.width())
        })
        .collect();
    Ok((pieces, repaint_delay(&out)?))
}

/// Whether `drawn` are `stated`, each edge within a pixel of the bar's 200.
fn alike(drawn: &[[f32; 2]], stated: &[[f32; 2]]) -> bool {
    drawn.len() == stated.len()
        && drawn
            .iter()
            .flatten()
            .zip(stated.iter().flatten())
            .all(|(drawn, stated)| (drawn - stated).abs() <= 1.0 / WIDTH)
}

/// Each motion at moments of its fifth cycle, from left to right and mirrored from right to left,
/// the next frame asked for. Without the code the bar is filled whole and pulses.
#[test]
fn the_fill_is_where_its_motion_has_it() -> TestResult {
    let cases: [(&str, f64, [f32; 2]); 8] = [
        (SLIDE, 4.0 * 3.1, [0.0, 0.2]),
        (SLIDE, 4.25 * 3.1, [0.4, 0.6]),
        (SLIDE, 4.5 * 3.1, [0.8, 1.0]),
        (SLIDE, 4.75 * 3.1, [0.4, 0.6]),
        (GROW, 4.125 * 1.9, [0.0, 0.5]),
        (GROW, 4.375 * 1.9, [0.5, 1.0]),
        // the first segment half way, the second not yet in sight
        (SEGMENTS, 8.75, [0.4, 0.8]),
        // the second half way, the first past the end
        (SEGMENTS, 9.375, [0.048, 0.648]),
    ];
    for (motion, time, [from, to]) in cases {
        let theme = theme(motion);
        for (direction, stated) in [
            (Direction::Ltr, [from, to]),
            (Direction::Rtl, [1.0 - to, 1.0 - from]),
        ] {
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let (drawn, delay) = pieces(&ctx, time, RED)?;
            assert!(
                alike(&drawn, &[stated]),
                "{motion} {time} {direction:?}: {drawn:?}, not {stated:?}"
            );
            assert_eq!(delay, Duration::ZERO, "{motion} {time}: it moves");
        }
    }
    Ok(())
}

/// The groove lies under a block whatever the theme states; under segments only where the theme
/// states a fill for it (windows.md E69: none). Without the code segments lie on a groove too.
#[test]
fn segments_lie_on_a_groove_only_where_it_has_a_fill() -> TestResult {
    let none = "[[widgets.progress_bar.rules]]\nstates = [\"indeterminate\"]\n\
        track.fill = \"none\"\n";
    for (motion, rule, groove) in [
        (SLIDE, "", true),
        (SEGMENTS, "", true),
        (SEGMENTS, none, false),
    ] {
        let patch = format!("[widgets.progress_bar]\n{motion}\n{COLOURS}\n{rule}");
        let ctx = installed(&patched_theme(Preset::Adwaita, &patch));
        let (drawn, _) = pieces(&ctx, 8.75, BLUE)?;
        let whole: &[[f32; 2]] = if groove { &[[0.0, 1.0]] } else { &[] };
        assert!(alike(&drawn, whole), "{motion} {rule}: {drawn:?}");
        let (fill, _) = pieces(&ctx, 8.75, RED)?;
        assert_eq!(fill.len(), 1, "{motion} {rule}");
    }
    Ok(())
}

/// A piece 2 wide at either round end of the bar, 8 high, stays in the groove's outline, whether
/// the fill begins to grow there or a segment comes in or goes out past it: the bar's corner shows
/// the ground, its middle the fill. Without the cut the piece is a box as high as the bar there,
/// its corners 1 round at most.
#[test]
fn a_short_piece_stays_in_the_bars_round_end() -> TestResult {
    let segment = "indeterminate_period_ms = 1000\nindeterminate_motion = { segments = [\
        { length = 0.5, from = -0.5, to = 1.0, start_ms = 0, end_ms = 1000, \
        timing = \"linear\" }] }\n";
    for (motion, time, at_start) in [
        (GROW, (4.0 + 0.25 * 0.01) * 1.9, true),
        (GROW, (4.0 + 0.25 * 1.99) * 1.9, false),
        (segment, 8.0 + 0.01 / 1.5, true),
        (segment, 8.0 + 1.49 / 1.5, false),
    ] {
        let ctx = installed(&theme(motion));
        let _ = pieces(&ctx, time - 0.5, RED)?;
        let (out, bar) = response(&ctx, at(time), |ui: &mut egui::Ui| {
            ui.add(ProgressBar::busy().desired_width(WIDTH))
        });
        let rect = bar.rect;
        let picture = Picture::of(&ctx, out.shapes);
        let shown = |from_end: f32, y: f32| {
            let x = if at_start {
                rect.left() + from_end
            } else {
                rect.right() - from_end
            };
            picture.at(egui::Color32::GREEN, egui::pos2(x, y))
        };
        let middle = shown(1.0, rect.center().y);
        assert!(middle.r() > 128, "{motion} {time}: {middle:?} in {rect:?}");
        for y in [rect.top() + 0.5, rect.bottom() - 0.5] {
            let corner = shown(0.5, y);
            assert_eq!(corner, egui::Color32::GREEN, "{motion} {time}");
        }
    }
    Ok(())
}

/// Between two segments nothing is drawn, and the next frame is asked for when the next one
/// starts, not before. Without the code a frame is asked for at once, again and again.
#[test]
fn a_bar_between_two_segments_sleeps_until_the_next() -> TestResult {
    let motion = "indeterminate_period_ms = 2000\nindeterminate_motion = { segments = [\
        { length = 0.5, from = 0.0, to = 0.5, start_ms = 0, end_ms = 500, timing = \"linear\" }, \
        { length = 0.5, from = 0.0, to = 0.5, start_ms = 1000, end_ms = 1500, \
        timing = \"linear\" }] }\n";
    let ctx = installed(&theme(motion));
    // in the pause between them, and in the one after the last, over the cycle's end
    for (time, wait) in [(8.6, 0.4), (9.7, 0.3)] {
        let (drawn, delay) = pieces(&ctx, time, RED)?;
        assert!(drawn.is_empty(), "{time}: {drawn:?}");
        // egui takes the length of a frame off a wait
        let waits = delay.as_secs_f64();
        assert!(
            waits <= wait + 1e-3 && waits > wait - 0.1,
            "{time}: {waits}, not {wait}"
        );
    }
    let (drawn, delay) = pieces(&ctx, 9.25, RED)?;
    assert!(alike(&drawn, &[[0.25, 0.75]]), "{drawn:?}");
    assert_eq!(delay, Duration::ZERO);
    Ok(())
}

/// Under less motion the bar stands still, filled whole, and asks for no frame; it goes on where
/// the theme states `indeterminate_ignores_motion` true. At a period of 0 it stands still under
/// any motion. Without the code it moves on, or stands still in every case.
#[test]
fn the_fill_stands_still_as_the_stripes_do() -> TestResult {
    let ignores = format!("{SLIDE}indeterminate_ignores_motion = true\n");
    let heeds = format!("{SLIDE}indeterminate_ignores_motion = false\n");
    let no_time = "indeterminate_period_ms = 0\nindeterminate_motion = \"grow_shrink\"\n";
    for (motion, preference, moves) in [
        (heeds.as_str(), MotionPreference::Full, true),
        (heeds.as_str(), MotionPreference::Reduced, false),
        (heeds.as_str(), MotionPreference::None, false),
        (ignores.as_str(), MotionPreference::Reduced, true),
        (ignores.as_str(), MotionPreference::None, true),
        (no_time, MotionPreference::Full, false),
    ] {
        let ctx = installed_atlas(&atlas_of(&theme(motion), |c| c.with_motion(preference)));
        let (drawn, delay) = pieces(&ctx, 4.25 * 3.1, RED)?;
        let (stated, asked) = if moves {
            ([0.4, 0.6], Duration::ZERO)
        } else {
            ([0.0, 1.0], Duration::MAX)
        };
        assert!(
            alike(&drawn, &[stated]),
            "{motion} {preference:?}: {drawn:?}"
        );
        assert_eq!(delay, asked, "{motion} {preference:?}");
    }
    Ok(())
}

/// A bar with square ends whose fill is 6 wide at least.
const DOT: &str = "[[widgets.progress_bar.rules]]\nstates = []\nfill.min_size = [6.0, 8.0]\n\
    fill.corners = 0.0\ntrack.corners = 0.0\n";

/// Where the theme states a rest at each end (`progress_bar.indeterminate_rest_ms`) the fill lies
/// there as a dot of its least width (MAC-49.1), mirrored from right to left, grows out of it and
/// goes on; a theme whose rests leave no time for the way is noted. Without the code there is no
/// fill in the rest.
#[test]
fn a_busy_bars_fill_rests_at_each_end_as_a_dot() -> TestResult {
    let dot = 6.0 / WIDTH;
    let rest = |motion: &str, ms: u32| {
        let motion = format!("{motion}indeterminate_rest_ms = {ms}\n{COLOURS}{DOT}");
        theme(&motion)
    };
    for (motion, time, [from, to]) in [
        (GROW, 4.0 * 1.9 + 0.1, [0.0, dot]),
        (GROW, 4.5 * 1.9 + 0.1, [1.0 - dot, 1.0]),
        // half way, all of it: 200 and 375 of the 750 between two rests
        (GROW, 4.0 * 1.9 + 0.575, [0.0, 1.0]),
        (SLIDE, 4.0 * 3.1 + 0.1, [0.0, dot]),
        (SLIDE, 4.5 * 3.1 + 0.1, [1.0 - dot, 1.0]),
    ] {
        let theme = rest(motion, 200);
        for (direction, stated) in [
            (Direction::Ltr, [from, to]),
            (Direction::Rtl, [1.0 - to, 1.0 - from]),
        ] {
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let (drawn, _) = pieces(&ctx, time, RED)?;
            assert!(
                alike(&drawn, &[stated]),
                "{motion} {time} {direction:?}: {drawn:?}, not {stated:?}"
            );
        }
    }
    let mut notes = Vec::new();
    crate::progress_bar::noted(&light(&rest(GROW, 950)), &mut notes);
    let home = Note::unmapped("progress_bar.indeterminate_motion");
    assert_eq!(notes, vec![home]);
    Ok(())
}

/// A segment of which 2 are in the bar at either end shows those, not the fill's least width of
/// 30. Without the code it jumps in and out at its least width.
#[test]
fn a_segment_coming_in_takes_no_least_width() {
    let segment = "indeterminate_period_ms = 1000\nindeterminate_motion = { segments = [\
        { length = 0.5, from = -0.5, to = 1.0, start_ms = 0, end_ms = 1000, \
        timing = \"linear\" }] }\n";
    let least = DOT.replace("[6.0, 8.0]", "[30.0, 8.0]");
    let ctx = installed(&theme(&format!("{segment}{COLOURS}{least}")));
    for (time, at_start) in [(8.0 + 0.01 / 1.5, true), (8.0 + 1.49 / 1.5, false)] {
        let busy = |ui: &mut egui::Ui| ui.add(ProgressBar::busy().desired_width(WIDTH));
        for before in [0.03, 0.02, 0.01] {
            let _ = response(&ctx, at(time - before), busy);
        }
        let (out, bar) = response(&ctx, at(time), busy);
        let rect = bar.rect;
        let picture = Picture::of(&ctx, out.shapes);
        let shown = |from_end: f32| {
            let x = if at_start {
                rect.left() + from_end
            } else {
                rect.right() - from_end
            };
            picture.at(egui::Color32::GREEN, egui::pos2(x, rect.center().y))
        };
        let (segment, beyond) = (shown(1.0), shown(8.0));
        assert!(segment.r() > 128, "{time}: {segment:?}");
        assert!(beyond.r() < 128, "{time}: {beyond:?} beyond it");
    }
}

/// A bar at the value 0 shows its fill's least width at its start, as one at a value shorter than
/// that; above it the value's own length. Without the code there is none at 0.
#[test]
fn a_fill_is_no_shorter_than_its_least_width() -> TestResult {
    let theme = theme(&format!("{COLOURS}{DOT}"));
    for (direction, value, [from, to]) in [
        (Direction::Ltr, 0.0, [0.0, 6.0]),
        (Direction::Ltr, 0.01, [0.0, 6.0]),
        (Direction::Ltr, 0.5, [0.0, 100.0]),
        (Direction::Rtl, 0.0, [194.0, 200.0]),
    ] {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(value).desired_width(WIDTH));
        let _ = response(&ctx, at(1.0), add);
        let (out, bar) = response(&ctx, at(2.0), add);
        let red: Vec<_> = (rects(&out).into_iter())
            .filter(|shape| shape.fill == RED)
            .collect();
        let [fill] = &red[..] else {
            return Err(format!("{direction:?} {value}: {red:?}").into());
        };
        for (edge, stated) in [(fill.rect.left(), from), (fill.rect.right(), to)] {
            let edge = edge - bar.rect.left();
            assert!(
                (edge - stated).abs() <= 1.0,
                "{direction:?} {value}: {edge}, not {stated}"
            );
        }
    }
    Ok(())
}

/// A motion with no period is noted at its home, and the bar drawn is the one of a theme that
/// states none; a motion that can be drawn is not noted. Without the code nothing says so.
#[test]
fn a_motion_that_cannot_be_drawn_is_noted() -> TestResult {
    let home = Note::unmapped("progress_bar.indeterminate_motion");
    let notes = |theme: &NtTheme| {
        let mut notes = Vec::new();
        crate::progress_bar::noted(&light(theme), &mut notes);
        notes
    };
    let plain = theme("").with_transform(|r| r.progress_bar.indeterminate_period_ms = None);
    let timeless = theme("indeterminate_motion = \"grow_shrink\"\n")
        .with_transform(|r| r.progress_bar.indeterminate_period_ms = None);
    assert_eq!(notes(&timeless), vec![home]);
    for motion in [SLIDE, GROW, SEGMENTS] {
        assert_eq!(notes(&theme(motion)), vec![], "{motion}");
    }
    let drawn = |theme: &NtTheme| {
        let ctx = installed_still(theme);
        let (out, _) = response(&ctx, at(1.0), |ui| {
            ui.add(ProgressBar::busy().desired_width(WIDTH))
        });
        rects(&out)
    };
    assert_eq!(drawn(&timeless), drawn(&plain));
    Ok(())
}
