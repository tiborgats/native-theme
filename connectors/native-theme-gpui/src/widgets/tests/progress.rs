//! G14's tests for the progress bar and the spinner (0.8.3 spec, the gpui
//! part, G14, Tests): the stripes' width, their motion and their stillness
//! under reduced motion, a known value's jump, and KDE's turning cog.

use std::time::Duration;

use native_theme::WidgetState;

use super::*;

/// A kde-breeze loading bar 200 wide.
fn striped_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
    )
}

/// The second stripes' strips, left and right edges in logical pixels from
/// the bar's left edge, as painted after `ms` more on the test clock.
fn second_strips(cx: &mut VisualTestContext, ms: u64) -> Vec<(f32, f32)> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let second = r
        .progress_bar
        .indeterminate_stripes
        .map(|s| crate::hsla(s.color));
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let bar = bounds(cx, "native-progress");
    let mut strips: Vec<(f32, f32)> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let left = f32::from(bar.left()) * scale;
        scene_read::scene_quad_pieces(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == second)
            .map(|q| {
                let m = q.content_mask.bounds;
                (
                    (m.origin.x.0 - left) / scale,
                    (m.origin.x.0 + m.size.width.0 - left) / scale,
                )
            })
            .filter(|(from, to)| to > from)
            .collect()
    });
    strips.sort_by(|a, b| a.0.total_cmp(&b.0));
    // A strip's rounded bar is recorded as pieces, each masked to its part
    // of the strip; pieces that meet are one strip.
    let mut joined: Vec<(f32, f32)> = Vec::new();
    for (from, to) in strips {
        match joined.last_mut() {
            Some(last) if from <= last.1 + 0.01 => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined
}

/// K56: under reduced motion the bar is the first colour with every second
/// band of 14 in the stripes' colour, from 14 on, the last cut by the
/// bar's end; and it stands still.
#[gpui::test]
fn the_stripes_are_14_wide_and_still_under_reduced_motion(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stripes = r.progress_bar.indeterminate_stripes;
    assert_eq!(stripes.map(|s| s.width), Some(14.), "K56's width");
    let cx = striped_window(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let width = f32::from(bounds(cx, "native-progress").size.width);
    let strips = second_strips(cx, 0);
    assert!(!strips.is_empty(), "the second stripes are painted");
    for (k, (from, to)) in strips.iter().enumerate() {
        let start = 14. + 28. * k as f32;
        assert!(
            (from - start).abs() < 0.01 && (to - (start + 14.).min(width)).abs() < 0.01,
            "strip {k}: {from}..{to}"
        );
    }
    let first = crate::fill(
        &r.progress_bar.fill(WidgetState::INDETERMINATE),
        "progress_bar.fill(INDETERMINATE).fill",
    )
    .ok();
    let bar = bounds(cx, "native-progress");
    let whole = cx.update(|window, _| {
        let b = bar.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .any(|q| q.bounds == b && q.background.as_solid() == first)
    });
    assert!(whole, "the bar in the first colour");
    assert_eq!(second_strips(cx, 300), strips, "still");
}

/// K56: the stripes move one pair, 28, in 800 ms, linearly, in reading
/// direction: 14 in 400 ms.
#[gpui::test]
fn the_stripes_move_one_pair_per_period(cx: &mut TestAppContext) {
    let cx = striped_window(cx);
    let first = second_strips(cx, 0);
    let later = second_strips(cx, 400);
    let starts = |strips: &[(f32, f32)]| -> Vec<f32> {
        strips
            .iter()
            .filter(|(from, to)| to - from > 13.99)
            .map(|(from, _)| *from)
            .collect()
    };
    let (a, b) = (starts(&first), starts(&later));
    assert!(
        a.first().zip(b.first()).is_some_and(|(a, b)| {
            let moved = (b - a).rem_euclid(28.);
            (moved - 14.).abs() < 0.5
        }),
        "14 on in 400 ms: {first:?} then {later:?}"
    );
}

/// K55: a known value jumps where `progress_bar.fill(NONE)` states 0 ms:
/// the fill is as wide as the new value on the frame that draws it.
#[gpui::test]
fn a_known_value_jumps_where_the_fill_states_0_ms(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stated = r.progress_bar.fill(WidgetState::NONE).transition;
    assert_eq!(
        stated.map(|t| t.duration_ms),
        Some(0),
        "kde-breeze states 0 ms"
    );
    let value = Rc::new(Cell::new(20.));
    let v = value.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| ProgressBar::new("p").value(v.get()).into_any_element()),
    );
    value.set(80.);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let bar = bounds(cx, "native-progress");
    let fill = bounds(cx, "native-progress-fill");
    assert_eq!(fill.size.width, bar.size.width * 0.8, "at once");
}

/// The cog of the fixture theme `cogs`, `process-working-symbolic`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
const COG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v4H2z"/></svg>"#;

/// Runs `name` again in a child process on KDE whose icon theme is `cogs`,
/// a fixture holding [`COG`] alone; `true` in that child.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn in_cogs(name: &str) -> bool {
    if crate::icon_fixture::in_child() {
        return true;
    }
    let ran = crate::icon_fixture::run(name, crate::icon_fixture::Child::kde("cogs"), |icons| {
        crate::icon_fixture::write_scalable_theme(
            icons,
            "cogs",
            &[("process-working-symbolic", COG)],
        )
    });
    assert!(ran.is_ok(), "{ran:?}");
    false
}

/// A kde-breeze spinner of the system's icons, the fixture theme `cogs`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn cog_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            Spinner::new("s")
                .icon_set(native_theme::icons::IconSet::Freedesktop)
                .into_any_element()
        }),
    )
}

/// K68, K69, K134: kde-breeze's spinner is the icon theme's busy icon, 32
/// centred in a square of 36, turning evenly a turn every 2000 ms.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[gpui::test]
fn the_kde_cog_is_32_in_36_and_turns_in_2000_ms(cx: &mut TestAppContext) {
    if !in_cogs("widgets::tests::progress::the_kde_cog_is_32_in_36_and_turns_in_2000_ms") {
        return;
    }
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        (r.spinner.room, r.spinner.period_ms, r.spinner.diameter),
        (Some(36.), Some(2000), 32.),
        "K68, K69"
    );
    let cx = cog_window(cx);
    let outer = bounds(cx, "native-spinner");
    let icon = bounds(cx, "native-spinner-indicator");
    assert_eq!(outer.size, gpui::size(px(36.), px(36.)), "the room");
    assert_eq!(icon.size, gpui::size(px(32.), px(32.)), "the icon");
    assert_eq!(icon.origin - outer.origin, gpui::point(px(2.), px(2.)));
    assert!(cx.debug_bounds("native-spinner-arc").is_none(), "no arc");
    #[cfg(feature = "gpui-fast")]
    {
        let turn = |cx: &mut VisualTestContext, ms: u64| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            redraw(cx);
            cx.update(|window, _| scene_read::scene_sprite_turns(window))
        };
        // From the clock's start of the turn: a quarter turn in 500 ms, a
        // half in 1000, evenly.
        let start = turn(cx, 0);
        assert_eq!(start.len(), 1, "one icon: {start:?}");
        let quarter = turn(cx, 500);
        let half = turn(cx, 500);
        let cos = |turns: &[[[f32; 2]; 2]]| turns.first().map(|m| m[0][0]);
        assert!(
            cos(&quarter).is_some_and(|c| c.abs() < 0.01),
            "a quarter turn: {quarter:?}"
        );
        assert!(
            cos(&half).is_some_and(|c| (c + 1.).abs() < 0.01),
            "a half turn: {half:?}"
        );
    }
}

/// Under reduced motion the cog stands still.
#[cfg(all(target_os = "linux", feature = "system-icons", feature = "gpui-fast"))]
#[gpui::test]
fn the_kde_cog_is_still_under_reduced_motion(cx: &mut TestAppContext) {
    if !in_cogs("widgets::tests::progress::the_kde_cog_is_still_under_reduced_motion") {
        return;
    }
    let cx = cog_window(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    for ms in [0, 500, 700] {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        let turns = cx.update(|window, _| scene_read::scene_sprite_turns(window));
        assert_eq!(turns, vec![[[1., 0.], [0., 1.]]], "still at {ms} ms");
    }
}
