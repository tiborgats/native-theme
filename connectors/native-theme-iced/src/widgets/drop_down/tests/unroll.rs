//! The list that unrolls from its field and rolls up towards it,
//! `combo_box.list_unroll` and `combo_box.list_exit_unroll`.

use native_theme::{PanelUnroll, Timing, Transition};

use super::*;

fn linear(duration_ms: u32) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    }
}

/// Whether the list in `panel` is drawn at `y` of `shot`, past its rows'
/// texts.
fn is_drawn(shot: &[u8], panel: Rectangle, y: f32) -> bool {
    let x = panel.x + panel.width - 8.0;
    px(shot, x, y).is_some_and(|pixel| pixel != [u8::MAX; 3])
}

/// How many of its pixel rows the list in `panel` is drawn on.
fn drawn_rows(shot: &[u8], panel: Rectangle) -> f32 {
    (0..panel.height as u32)
        .filter(|row| is_drawn(shot, panel, panel.y + *row as f32))
        .count() as f32
}

/// The list stands at its place with half its height cut off as it opens, a
/// quarter half way and none at the end, and goes the same way back, its far
/// end cut: its foot below the field, its top above it. Without the unrolling
/// it is whole in every frame it is open in and in none after.
#[test]
fn a_list_unrolls_from_its_field() -> TestResult {
    let red = native_theme::Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let panel = PartPatch::new()
        .fill(red)
        .transition(Some(linear(0)))
        .fades(None);
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().combo_box(ComboBoxRule::new().list(panel)))
        .resolve(&ThemeContext::light());
    r.combo_box.list_exit_transition = None;
    r.combo_box.list_unroll = Some(PanelUnroll::new(0.5, false, linear(200)));
    r.combo_box.list_exit_unroll = Some(PanelUnroll::new(0.5, false, linear(200)));
    let options = options(4);
    for foot in [None, Some(20.0)] {
        let picked = Picked::default();
        let drop = drop_down(&r, &options, None, &picked)?;
        let mut window = Window::new(framed(drop, foot), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let _ = press(&mut window, at.center());
        let (panel, _) = list(&mut window).ok_or("no list")?;
        assert_eq!(foot.is_none(), panel.y > at.y, "below or above the field");
        let start = Instant::now();
        let ms = |ms| start + Duration::from_millis(ms);
        for (time, share) in [(0, 0.5), (100, 0.75), (200, 1.0)] {
            let shot = frame(&mut window, ms(time));
            let (rows, want) = (drawn_rows(&shot, panel), panel.height * share);
            assert!((rows - want).abs() <= 2.0, "{time} ms: {rows} of {want}");
            let (top, bottom) = (panel.y + 3.0, panel.y + panel.height - 3.0);
            let (opening, far) = if foot.is_none() {
                (top, bottom)
            } else {
                (bottom, top)
            };
            assert!(is_drawn(&shot, panel, opening), "its edge at {time} ms");
            let whole = is_drawn(&shot, panel, far);
            assert_eq!(whole, time == 200, "the far end at {time} ms");
        }
        assert!(named(&mut window, key::Named::Escape));
        let _ = frame(&mut window, ms(1000));
        let shot = frame(&mut window, ms(1100));
        let (rows, want) = (drawn_rows(&shot, panel), panel.height * 0.75);
        assert!((rows - want).abs() <= 2.0, "going: {rows} of {want}");
        let shot = frame(&mut window, ms(1200));
        // The field's own edge may reach into the place the list had.
        let is_red = |row| {
            let (x, y) = (panel.x + panel.width - 8.0, panel.y + row as f32);
            px(&shot, x, y) == Some([u8::MAX, 0, 0])
        };
        assert!(!(0..panel.height as u32).any(is_red), "gone");
    }
    Ok(())
}
