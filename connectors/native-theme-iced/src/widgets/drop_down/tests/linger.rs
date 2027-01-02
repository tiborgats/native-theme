//! A drop-down's list stays `timings.menu_linger_ms` after a click took a
//! row.

use super::*;

/// A click takes its row once, at its release; the list is still open 117 ms
/// later and closing at 119. A second click and Down in between do nothing;
/// Enter, which is no click, closes the list at once. Without the field's
/// reader the list closes with the release.
#[test]
fn a_list_stays_after_a_click() -> TestResult {
    let mut r = kde();
    r.timings.menu_linger_ms = Some(118);
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let open = |window: &Window<'_>| state(window).is_some_and(|s| s.list.open);
    let _ = press(&mut window, at.center());
    let (_, area) = list(&mut window).ok_or("no list")?;
    let on = |row: f32| Point::new(area.center_x(), area.y + (row + 0.5) * area.height / 4.0);
    let _ = press(&mut window, on(2.0));
    assert_eq!(*picked.borrow(), ["Option 3"]);
    assert!(open(&window), "open after the release");
    let start = Instant::now();
    let _ = frame(&mut window, start);
    let _ = press(&mut window, on(0.0));
    assert!(named(&mut window, key::Named::ArrowDown), "used up");
    assert_eq!(*picked.borrow(), ["Option 3"], "a second click");
    let _ = frame(&mut window, start + Duration::from_millis(117));
    assert!(open(&window), "open at 117 ms");
    let _ = frame(&mut window, start + Duration::from_millis(119));
    assert!(!open(&window), "closing at 119 ms");

    let _ = press(&mut window, at.center());
    assert!(open(&window), "opened again");
    assert!(named(&mut window, key::Named::Home));
    let _ = named(&mut window, key::Named::Enter);
    assert!(!open(&window), "closed by Enter at once");
    Ok(())
}
