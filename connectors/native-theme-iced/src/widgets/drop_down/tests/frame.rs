//! What the open list's rows leave of its panel's line.

use super::*;

/// The current row's fill leaves the line round the open list, where the
/// theme states no list the popover's, half a logical pixel wide, as it is with no row
/// current: at the left, the right and the foot, at every scale stated and
/// at 1 where none is. Without the room [`ListLook::inset`] gives it the
/// fill lay over the line's pixel at the right and at the foot at scale 1.
#[test]
fn the_current_row_leaves_a_half_pixel_line() -> TestResult {
    let all = options(3);
    let none = mouse::Cursor::Unavailable;
    let silent = native_theme::Theme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    for preset in [Preset::MacosTahoe, Preset::MacosMonterey, Preset::Ios13] {
        let mut r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        r.combo_box = silent.combo_box.clone();
        let look = drop_down_look(&r)?;
        assert!(!look.list.field_wide, "{preset:?} states its own list");
        assert_eq!(look.list.line, 0.5, "{preset:?}");
        for (stated, scale) in [
            (None, 1.0_f32),
            (Some(1.0), 1.0),
            (Some(1.25), 1.25),
            (Some(1.5), 1.5),
            (Some(2.0), 2.0),
        ] {
            let what = format!("{preset:?} at {scale}, stated {stated:?}");
            // The open list with row `current` lit, or none.
            let shown = |current: Option<usize>| {
                let picked = Picked::default();
                let selected = current.and_then(|index| all.get(index));
                let drop = drop_down(&r, &all, selected, &picked)?.width(120.0);
                let element = match stated {
                    Some(_) => crate::widgets::window_scale(stated, framed(drop, None)),
                    None => framed(drop, None),
                };
                let mut window = Window::new(element, SIZE)?;
                let at = field(&window).ok_or("no field")?;
                let _ = press(&mut window, at.center());
                // Drawn once for what comes to settle.
                let _ = shot(&mut window);
                let (panel, area) = list(&mut window).ok_or("no list")?;
                let shot = drawn_at(&mut window, none, scale);
                Ok::<_, Box<dyn std::error::Error>>((window, shot, panel, area))
            };
            let (window, plain, panel, area) = shown(None)?;
            let (_, second, ..) = shown(Some(1))?;
            let (_, last, ..) = shown(Some(2))?;
            let pixel = |shot: &[u8], x: u32, y: u32| window.pixel(shot, scale, x, y);
            // The device pixel that ends at or past `edge`, a far one.
            let far = |edge: f32| (edge * scale - 1e-3).ceil() as u32 - 1;

            let middle = (area.center_y() * scale) as u32;
            let (left, right) = ((panel.x * scale) as u32, far(panel.x + panel.width));
            for x in [left, right] {
                assert_eq!(
                    pixel(&second, x, middle),
                    pixel(&plain, x, middle),
                    "{what}: the line at {x} of {panel:?}"
                );
            }
            let inside = ((panel.x + 20.0) * scale) as u32;
            assert_ne!(
                pixel(&second, inside, middle),
                pixel(&plain, inside, middle),
                "{what}: the second row's fill"
            );

            let (across, foot) = (
                (panel.center_x() * scale) as u32,
                far(panel.y + panel.height),
            );
            assert_eq!(
                pixel(&last, across, foot),
                pixel(&plain, across, foot),
                "{what}: the line at the foot {foot} of {panel:?}"
            );
            let above = ((panel.y + panel.height - 12.0) * scale) as u32;
            assert_ne!(
                pixel(&last, across, above),
                pixel(&plain, across, above),
                "{what}: the last row's fill"
            );
        }
    }
    Ok(())
}
