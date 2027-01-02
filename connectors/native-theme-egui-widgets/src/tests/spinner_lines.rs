//! The spinners a theme states in lines: the arc that grows and shrinks over its ring
//! (gnome-black-box.md GN-84.15, windows.md E71), and the wheel of spokes (fits.md M17).

use super::pixels::Picture;
use super::*;

use std::time::Duration;

use native_theme_egui::Note;
use native_theme_egui::native_theme::MotionPreference;

/// GNOME's arc, 32 across in a pen of 4, its ring red so that it is told from the arc.
const GNOME: &str = "[widgets.spinner]\nkind = \"arc\"\ncolor = \"#000000\"\n\
    ring_color = \"#ff0000\"\ndiameter = 32.0\nstroke_width = 4.0\nperiod_ms = 1170.0\n\
    arc_motion = { min_degrees = 2.4, max_degrees = 103.5, grow_ms = 400, shrink_ms = 550, \
    rest_ms = 600, turns = \"trailing_end\" }\n";

/// The spokes of fits.md M17, in the model's order: counter-clockwise from the top.
const OPACITIES: [f32; 8] = [0.29, 0.24, 0.22, 0.16, 0.15, 0.1, 0.07, 0.03];

/// macOS' wheel, 32 across.
const MACOS: &str = "[widgets.spinner]\nkind = \"spokes\"\ncolor = \"#000000\"\n\
    diameter = 32.0\nperiod_ms = 800.0\nspokes = { length = 0.308, width = 0.126, \
    opacities = [0.29, 0.24, 0.22, 0.16, 0.15, 0.1, 0.07, 0.03] }\n";

/// What a spinner of `ctx` draws at `time`, drawn once before, its rect, and how long until the
/// next frame is asked for.
fn drawn(
    ctx: &egui::Context,
    time: f64,
) -> Result<(Picture, egui::Rect, Duration), Box<dyn std::error::Error>> {
    // egui repaints its first passes itself (the fonts, the first layout)
    for before in [0.03, 0.02, 0.01] {
        let _ = pass(ctx, at(time - before), |ui| {
            ui.add(Spinner::new());
        });
    }
    let (out, r) = response(ctx, at(time), |ui| ui.add(Spinner::new()));
    let delay = super::busy::repaint_delay(&out)?;
    Ok((Picture::of(ctx, out.shapes), r.rect, delay))
}

/// The point `radius` from the middle of `rect`, `degrees` clockwise from the top.
fn on(rect: egui::Rect, radius: f32, degrees: f32) -> egui::Pos2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    rect.center() + egui::vec2(radius * sin, -radius * cos)
}

const BLACK: egui::Color32 = egui::Color32::BLACK;
const WHITE: egui::Color32 = egui::Color32::WHITE;
const RED: egui::Color32 = egui::Color32::RED;

/// The arc stands from `arc_ends`' trailing end to its leading one, its ends round, half the pen
/// past each, and the ring shows wherever the arc is not. Without the code the icon set's
/// indicator is drawn, or egui's arc of another length with no ring.
#[test]
fn the_arc_is_where_its_motion_has_it() -> TestResult {
    let theme = patched_theme(Preset::Adwaita, GNOME);
    let ctx = installed(&theme);
    let spinner = light(&theme).spinner;
    for time in [5.0, 5.3, 5.55, 5.9, 6.2] {
        let (picture, rect, delay) = drawn(&ctx, time)?;
        let ends = spinner.arc_ends(Duration::from_secs_f64(time));
        let [from, to] = ends.ok_or("a stated arc has ends")?;
        // the pen's middle runs at 14; half of the pen is this many degrees of it
        let cap = (2.0_f32 / 14.0).to_degrees();
        let shown = |degrees: f32| picture.at(WHITE, on(rect, 14.0, degrees));
        for share in [0.0, 0.5, 1.0] {
            let degrees = from + (to - from) * share;
            assert_eq!(shown(degrees), BLACK, "{time}: {share} of the arc");
        }
        for degrees in [from - 0.5 * cap, to + 0.5 * cap] {
            assert_eq!(shown(degrees), BLACK, "{time}: a round end");
        }
        // a round end is no square one: at the pen's edge it has gone
        let corner = picture.at(WHITE, on(rect, 15.5, to + 0.8 * cap));
        assert_ne!(corner, BLACK, "{time}: the end's corner");
        for degrees in [from - 2.0 * cap, to + 2.0 * cap, 0.5 * (from + to) + 180.0] {
            assert_eq!(shown(degrees), RED, "{time}: the ring at {degrees}");
        }
        assert_eq!(delay, Duration::ZERO, "the next frame, as it moves");
    }
    Ok(())
}

/// Windows' arc grows from nothing (windows.md E71): at its least length it is the dot of its two
/// round ends. Without the code a line of no length is left out.
#[test]
fn an_arc_of_no_length_is_a_dot() -> TestResult {
    let patch = "[widgets.spinner]\nkind = \"arc\"\ncolor = \"#000000\"\ndiameter = 32.0\n\
        stroke_width = 4.0\nperiod_ms = 666.6667\narc_motion = { min_degrees = 0.0, \
        max_degrees = 180.0, grow_ms = 1000, shrink_ms = 1000, rest_ms = 0, \
        turns = \"middle\" }\n";
    let ctx = installed(&patched_theme(Preset::Windows11, patch));
    // a whole number of cycles, each three turns
    let (picture, rect, _) = drawn(&ctx, 4.0)?;
    assert_eq!(picture.at(WHITE, on(rect, 14.0, 0.0)), BLACK);
    assert_eq!(picture.at(WHITE, on(rect, 14.0, 20.0)), WHITE);
    assert_eq!(picture.at(WHITE, on(rect, 14.0, 180.0)), WHITE);
    Ok(())
}

/// The wheel: each spoke at its own opacity, the first at the top and each next one
/// counter-clockwise, as long as stated from the outer edge inward, turned clockwise once in the
/// period. Without the code an arc or the icon set's indicator is drawn.
#[test]
fn each_spoke_has_its_opacity_and_the_wheel_turns() -> TestResult {
    let ctx = installed(&patched_theme(Preset::MacosTahoe, MACOS));
    for (time, turned) in [(8.0, 0.0), (8.2, 90.0), (8.4, 180.0)] {
        let (picture, rect, delay) = drawn(&ctx, time)?;
        for (spoke, opacity) in (0_u8..).zip(OPACITIES) {
            let degrees = turned - 45.0 * f32::from(spoke);
            let want = WHITE.blend(BLACK.gamma_multiply(opacity));
            // the middle of a spoke from 16 to 6.144 from the wheel's middle
            let shown = picture.at(WHITE, on(rect, 11.0, degrees));
            let off = i16::from(shown.r()).abs_diff(i16::from(want.r()));
            assert!(off <= 1, "{time}: spoke {spoke}: {shown:?}, not {want:?}");
            for (radius, degrees) in [(5.0, degrees), (11.0, degrees + 22.5)] {
                let beside = picture.at(WHITE, on(rect, radius, degrees));
                assert_eq!(beside, WHITE, "{time}: beside spoke {spoke}");
            }
        }
        assert_eq!(delay, Duration::ZERO);
    }
    Ok(())
}

/// Under less motion the arc and the wheel stand still and no frame is asked for; both go on where
/// the theme states `spinner.ignores_motion` true, as adwaita does. Without the code they stand
/// still there too.
#[test]
fn a_spinner_stands_still_unless_it_ignores_the_motion() -> TestResult {
    for (preset, patch) in [(Preset::Adwaita, GNOME), (Preset::MacosTahoe, MACOS)] {
        for motion in [MotionPreference::Reduced, MotionPreference::None] {
            for (ignores, moves) in [
                ("ignores_motion = false\n", false),
                ("ignores_motion = true\n", true),
            ] {
                let theme = patched_theme(preset, &format!("{patch}{ignores}"));
                let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_motion(motion)));
                let (a, rect, _) = drawn(&ctx, 8.1)?;
                let (b, _, delay) = drawn(&ctx, 8.35)?;
                let all = a.centres(rect);
                let same = all.iter().all(|p| a.at(WHITE, *p) == b.at(WHITE, *p));
                assert_eq!(!same, moves, "{preset:?} {motion:?} {ignores}");
                let asked = if moves { Duration::ZERO } else { Duration::MAX };
                assert_eq!(delay, asked, "{preset:?} {motion:?} {ignores}");
            }
        }
    }
    Ok(())
}

/// Standing still, the arc is where its motion has it when it has just grown, 400 ms in: GNOME's
/// 103.5 degrees from 400 / 1170 of a turn on, Windows' 180 about the half turn its middle has
/// made; so it is too where the arc rests and has no time to shrink in, whose length is the least
/// again at that moment. Without the code it starts at the top, or is a dot.
#[test]
fn a_still_arc_is_where_it_is_longest() -> TestResult {
    let from = 360.0 * 400.0 / 1170.0;
    let gnome = [from, from + 103.5];
    let windows = "[widgets.spinner]\nkind = \"arc\"\ncolor = \"#000000\"\n\
        ring_color = \"#ff0000\"\ndiameter = 32.0\nstroke_width = 4.0\nperiod_ms = 666.6667\n\
        arc_motion = { min_degrees = 0.0, max_degrees = 180.0, grow_ms = 1000, \
        shrink_ms = 1000, rest_ms = 0, turns = \"middle\" }\n";
    for (patch, [from, to]) in [
        (GNOME.to_owned(), gnome),
        (GNOME.replace("shrink_ms = 550", "shrink_ms = 0"), gnome),
        (windows.to_owned(), [90.0, 270.0]),
    ] {
        let patch = format!("{patch}ignores_motion = false\n");
        let theme = patched_theme(Preset::Adwaita, &patch);
        let still = atlas_of(&theme, |c| c.with_motion(MotionPreference::Reduced));
        let (picture, rect, _) = drawn(&installed_atlas(&still), 8.1)?;
        let shown = |degrees| picture.at(WHITE, on(rect, 14.0, degrees));
        let along = [from, 0.5 * (from + to), to];
        assert_eq!(along.map(shown), [BLACK; 3], "{patch}");
        let beside = [from - 20.0, to + 20.0];
        assert_eq!(beside.map(shown), [RED; 2], "{patch}");
    }
    Ok(())
}

/// A ring of `RING`'s theme and `more` in a place of `size`: the place's side, and, from its
/// left edge to its middle, where the ring's red begins and ends.
fn ring_in(size: Option<f32>, more: &str) -> Result<(f32, [f32; 2]), Box<dyn std::error::Error>> {
    const RING: &str = "[widgets.spinner]\nkind = \"arc\"\ncolor = \"#ff0000\"\n\
        ring_color = \"#ff0000\"\ndiameter = 16.0\nstroke_width = 2.0\nmin_diameter = 10.0\n";
    // what `more` does not state no one does
    let [most, scales] = ["max_diameter", "stroke_scales"].map(|field| more.contains(field));
    let theme = patched_theme(Preset::Adwaita, &format!("{RING}{more}")).with_transform(move |r| {
        if !most {
            r.spinner.max_diameter = None;
        }
        if !scales {
            r.spinner.stroke_scales = None;
        }
    });
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| match size {
        Some(size) => ui.add(Spinner::new().size(size)),
        None => ui.add(Spinner::new()),
    };
    // whole once its fade has passed
    let _ = pass(&ctx, at(0.0), |ui| {
        add(ui);
    });
    let _ = pass(&ctx, at(1.0), |ui| {
        add(ui);
    });
    let (out, r) = response(&ctx, at(3.0), add);
    let picture = Picture::of(&ctx, out.shapes);
    let middle = r.rect.center();
    let red: Vec<f32> = (0_u8..)
        .map(|step| r.rect.left() + 0.25 * f32::from(step))
        .take_while(|x| *x < middle.x)
        .filter(|x| picture.at(WHITE, egui::pos2(*x, middle.y)) == RED)
        .collect();
    let [first, last] = [red.first(), red.last()].map(|x| x.copied());
    let first = first.ok_or("no ring")?;
    let last = last.ok_or("no ring")?;
    Ok((r.rect.width(), [first, last].map(|x| x - r.rect.left())))
}

/// In a place of 80 a spinner of at most 64 stands in the middle at 64, its stroke of 2 at 16
/// grown to 8; with no greatest diameter it fills the place, and with no scaled stroke its ring
/// is 2 wide. Without the code the ring is 16 across in every place, or 80, and 2 wide.
#[test]
fn a_spinner_grows_with_its_place_as_the_theme_says() -> TestResult {
    let scaled = "max_diameter = 64.0\nstroke_scales = true\n";
    for (size, more, side, [from, to]) in [
        (Some(80.0), scaled, 80.0, [8.0, 16.0]),
        (Some(32.0), scaled, 32.0, [0.0, 4.0]),
        (Some(80.0), "max_diameter = 64.0\n", 80.0, [8.0, 10.0]),
        (Some(80.0), "", 80.0, [0.0, 2.0]),
        // under the least diameter the place is that large
        (Some(4.0), "", 10.0, [0.0, 2.0]),
        // in the theme's own place nothing differs
        (None, "", 16.0, [0.0, 2.0]),
        (None, scaled, 16.0, [0.0, 2.0]),
    ] {
        let (width, [first, last]) = ring_in(size, more)?;
        assert_eq!(width, side, "{size:?} {more}");
        // a pixel at the ring's edge is partly covered
        assert!((first - from).abs() <= 1.0, "{size:?} {more}: {first}");
        assert!((last - to).abs() <= 1.0, "{size:?} {more}: {last}");
    }
    Ok(())
}

/// A wheel that is not stated, and an arc's motion with no period to turn in, are noted, and the
/// spinner drawn is one without them; what is stated whole is not noted.
#[test]
fn what_cannot_be_drawn_is_noted() {
    // ios-13 states neither a period nor a motion of its own
    let noted = |patch: &str| {
        let mut notes = Vec::new();
        let r = light(&patched_theme(Preset::Ios13, patch));
        crate::spinner::noted(&r, &mut notes);
        notes
    };
    assert_eq!(noted(GNOME), vec![]);
    assert_eq!(noted(MACOS), vec![]);
    assert_eq!(
        noted("[widgets.spinner]\nkind = \"spokes\"\n"),
        vec![Note::unmapped("spinner.spokes")]
    );
    let no_period = GNOME.replace("period_ms = 1170.0\n", "");
    assert_eq!(
        noted(&no_period),
        vec![Note::unmapped("spinner.arc_motion")]
    );
}
