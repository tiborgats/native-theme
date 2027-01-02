//! The ring round a check box and a radio button with their label, which a
//! theme states on `checkbox.container` and `radio.container`. No preset
//! states one, so a patch does here, over adwaita, which states no focus on
//! the indicator.

use iced_core::window::RedrawRequest;
use native_theme::{
    CheckboxRule, FocusIndicator, PartPatch, RadioRule, Stroke, Theme as NativeTheme, ThemePatch,
};

use super::*;
use crate::widgets::text_field::tests::Swatch;

mod on_the_indicator;
mod switch;
mod turn;

const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::from_rgb(0.0, 1.0, 0.0);

/// WinUI's ring (W-51): red 2 wide, green 1 wide inside it, 1 out above and
/// below and 5 at the sides; gone `timeout_ms` after the last key.
fn ring(timeout_ms: Option<u32>) -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, native_theme::Color::rgb(1.0, 0.0, 0.0)),
        Stroke::uniform(1.0, native_theme::Color::rgb(0.0, 1.0, 0.0)),
        1.0,
        None,
        None,
    );
    ring.offset_sides = Some(5.0);
    ring.timeout_ms = timeout_ms;
    ring
}

/// adwaita in `direction` whose check box's and radio button's containers
/// state `focus` while focused, and which takes the focus: the preset states
/// no `button.interaction`.
fn ringed(focus: Option<FocusIndicator>, direction: Direction) -> ResolvedTheme {
    // Corners small enough that the ring has straight sides.
    let part = PartPatch::new()
        .focus(focus.map(Arc::new))
        .corners(native_theme::Corners::uniform(4.0));
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::FOCUSED)
                .container(part.clone()),
        )
        .radio(
            RadioRule::new()
                .states(WidgetState::FOCUSED)
                .container(part),
        );
    let mut r = NativeTheme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_direction(direction));
    r.button.interaction = Some(native_theme::ButtonInteraction::QAbstractButton);
    r
}

/// The `which` of `r` with a label 20 wide and high.
fn swatched(r: &ResolvedTheme, which: Control) -> Mapped<El<'static>> {
    let label = || El::new(Swatch(20.0));
    Ok(match which {
        Control::Checkbox => framed(
            Checkbox::new(r, label(), Checked::Off)?
                .on_toggle_maybe(Some(|_| ()))
                .id(ID),
        ),
        Control::Radio => framed(
            Radio::new(r, label(), false)?
                .on_press_maybe(Some(()))
                .id(ID),
        ),
    })
}

/// The box round the pixels of `color` in the window drawn now.
fn drawn_box(window: &mut Window<'_>, color: Color) -> Option<Rectangle> {
    let shot = window.shot(1.0);
    let mut found: Option<[u32; 4]> = None;
    for y in 0..SIZE.height as u32 {
        for x in 0..SIZE.width as u32 {
            if near(window.pixel(&shot, 1.0, x, y), color) {
                let [left, top, right, bottom] = found.unwrap_or([x, y, x, y]);
                found = Some([left.min(x), top.min(y), right.max(x), bottom.max(y)]);
            }
        }
    }
    found.map(|[left, top, right, bottom]| Rectangle {
        x: left as f32,
        y: top as f32,
        width: (right + 1 - left) as f32,
        height: (bottom + 1 - top) as f32,
    })
}

/// A Tab's press and the focus it brings; the press's own instant lies
/// between the two returned.
fn focus_by_key(window: &mut Window<'_>) -> (Instant, Instant) {
    let before = Instant::now();
    let _ = window.event(
        key_press(key::Named::Tab, false),
        mouse::Cursor::Unavailable,
    );
    let after = Instant::now();
    window.focus(ID);
    (before, after)
}

/// The ring goes round the indicator with its label at its two offsets, in
/// either direction of writing, and takes the place of the theme's own round
/// the whole. Before the container's ring was read the control was
/// `Unmapped`; with one offset alone the box would be 8 narrower.
#[test]
fn the_containers_ring_goes_round_box_and_label() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = ringed(Some(ring(None)), direction);
        for which in [Control::Checkbox, Control::Radio] {
            let look = toggle_look(&r, which)?;
            assert_eq!(look.rings, (None, None), "{which:?} {direction:?}");
            let mut window = Window::new(swatched(&r, which)?, SIZE)?;
            let _ = window.redraw_at(Instant::now());
            assert_eq!(drawn_box(&mut window, RED), None, "unfocused");
            let (_, after) = focus_by_key(&mut window);
            let _ = window.redraw_at(after + Duration::from_secs(60));
            let whole = bounds(&window).ok_or("no control")?;
            let box_at = indicator(&window).ok_or("no indicator")?;
            assert_eq!(
                box_at.center_x() < whole.center_x(),
                direction == Direction::Ltr,
                "{which:?} {direction:?}"
            );
            for (color, sides, above) in [(RED, 7.0, 3.0), (GREEN, 5.0, 1.0)] {
                let want = whole.expand(Padding {
                    top: above,
                    right: sides,
                    bottom: above,
                    left: sides,
                });
                assert_eq!(
                    drawn_box(&mut window, color),
                    Some(want),
                    "{which:?} {direction:?} {color:?}"
                );
            }
        }
    }
    Ok(())
}

/// A ring of 3000 ms: shown until that long after the Tab that brought it,
/// the frame asked for then; gone in that frame, which asks for no other;
/// back with the next key. Without the time-out read the ring would stay and
/// no frame be asked for.
#[test]
fn the_containers_ring_goes_without_a_key_and_comes_back() -> TestResult {
    let r = ringed(Some(ring(Some(3000))), Direction::Ltr);
    let stay = Duration::from_millis(3000);
    for which in [Control::Checkbox, Control::Radio] {
        let mut window = Window::new(swatched(&r, which)?, SIZE)?;
        let _ = window.redraw_at(Instant::now());
        let (before, after) = focus_by_key(&mut window);
        let _ = window.redraw_at(after);
        let asked = window
            .redraw_at(before + stay - Duration::from_millis(1))
            .asked;
        let RedrawRequest::At(at) = asked else {
            return Err(format!("{which:?}: asked for {asked:?}").into());
        };
        assert!(before + stay <= at && at <= after + stay, "{which:?}");
        assert!(drawn_box(&mut window, RED).is_some(), "{which:?}");

        assert_eq!(window.redraw_at(at).asked, RedrawRequest::Wait, "{which:?}");
        assert_eq!(drawn_box(&mut window, RED), None, "{which:?}");
        assert!(window.holds_focus(), "{which:?}: the focus stays");

        let key = window.event(
            key_press(key::Named::Tab, false),
            mouse::Cursor::Unavailable,
        );
        assert!(key.redraw, "{which:?}: a key asks for a frame");
        let _ = window.redraw_at(Instant::now());
        assert!(drawn_box(&mut window, RED).is_some(), "{which:?}");
    }
    Ok(())
}

/// The ring [`crate::focus_ring_with`] draws round a widget goes and comes
/// back the same, round a check box that keeps its focus the while.
#[test]
fn the_wrappers_ring_goes_without_a_key_and_comes_back() -> TestResult {
    let mut r = kde();
    r.focus_ring = ring(Some(3000));
    let label = El::new(Swatch(20.0));
    let field = Checkbox::new(&kde(), label, Checked::Off)?
        .on_toggle_maybe(Some(|_| ()))
        .id(ID);
    let element = framed(crate::focus_ring_with(crate::ring_look(&r, 0.0)?, field));
    let mut window = Window::new(element, SIZE)?;
    let _ = window.redraw_at(Instant::now());
    let (before, after) = focus_by_key(&mut window);
    let _ = window.redraw_at(after);
    let stay = Duration::from_millis(3000);
    let asked = window
        .redraw_at(before + stay - Duration::from_millis(1))
        .asked;
    let RedrawRequest::At(at) = asked else {
        return Err(format!("asked for {asked:?}").into());
    };
    assert!(before + stay <= at && at <= after + stay);
    assert!(drawn_box(&mut window, RED).is_some());
    assert_eq!(window.redraw_at(at).asked, RedrawRequest::Wait);
    assert_eq!(drawn_box(&mut window, RED), None);
    let none = mouse::Cursor::Unavailable;
    assert!(window.event(key_press(key::Named::Tab, false), none).redraw);
    assert!(drawn_box(&mut window, RED).is_some());
    Ok(())
}

/// The same ring shown by a click has had no key and stays, with no frame
/// asked for, though a key came before the click.
#[test]
fn a_ring_a_click_shows_stays() -> TestResult {
    let r = ringed(Some(ring(Some(3000))), Direction::Ltr);
    let mut window = Window::new(swatched(&r, Control::Checkbox)?, SIZE)?;
    let none = mouse::Cursor::Unavailable;
    let _ = window.event(key_press(key::Named::Tab, false), none);
    let over = mouse::Cursor::Available(bounds(&window).ok_or("no control")?.center());
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let _ = window.event(Event::Mouse(event), over);
    }
    let now = Instant::now();
    let _ = window.redraw_at(now);
    let _ = window.redraw_at(now + Duration::from_secs(60));
    let later = window.redraw_at(now + Duration::from_secs(120));
    assert_eq!(later.asked, RedrawRequest::Wait);
    assert!(drawn_box(&mut window, RED).is_some());
    Ok(())
}

/// A container stated to show no focus has no ring, and the theme's own does
/// not go round the whole in its place ([`crate::part_focus`]'s rule); one
/// stated to show a fill is `Unmapped` at its home.
#[test]
fn a_container_may_state_no_ring() -> TestResult {
    let r = ringed(None, Direction::Ltr);
    let look = toggle_look(&r, Control::Checkbox)?;
    assert_eq!(look.rings, (None, None));
    assert_eq!(look.container.rings, (None, None));

    let mut fill = ring(None);
    fill.kind = FocusKind::Fill;
    let r = ringed(Some(fill), Direction::Ltr);
    for (which, home) in [
        (Control::Checkbox, "checkbox.container(FOCUSED).focus.kind"),
        (Control::Radio, "radio.container(FOCUSED).focus.kind"),
    ] {
        assert_eq!(
            toggle_look(&r, which).err(),
            Some(crate::Unmapped(home)),
            "{which:?}"
        );
    }
    Ok(())
}

/// A container stated to draw a line under its label, over an indicator that
/// states no focus, draws the line alone: the theme's `focus_ring` does not
/// go round the whole beside it.
#[test]
fn a_containers_line_has_no_ring_beside_it() -> TestResult {
    let mut line = ring(None);
    line.kind = FocusKind::Underline;
    let r = ringed(Some(line), Direction::Ltr);
    for which in [Control::Checkbox, Control::Radio] {
        let look = toggle_look(&r, which)?;
        let lines = look.container.underlines.iter();
        assert!(lines.clone().all(Option::is_some), "{which:?}");
        assert_eq!(look.container.rings, (None, None), "{which:?}");
        assert_eq!(look.rings, (None, None), "{which:?}");
    }
    Ok(())
}

/// kde-breeze states a line on the containers and no time-out: no ring of
/// the container's, and a settled focused control asks for no frame.
#[test]
fn kde_breeze_rings_no_container_and_asks_for_no_frame() -> TestResult {
    let r = kde();
    for which in [Control::Checkbox, Control::Radio] {
        let look = toggle_look(&r, which)?;
        assert_eq!(look.container.rings, (None, None), "{which:?}");
        assert!(look.rings.1.is_some(), "{which:?}: the box's own stays");
        let mut window = Window::new(swatched(&r, which)?, SIZE)?;
        let (_, after) = focus_by_key(&mut window);
        let _ = window.redraw_at(after);
        for later in [60, 120] {
            let _ = window.redraw_at(after + Duration::from_secs(later));
        }
        let settled = window.redraw_at(after + Duration::from_secs(180));
        assert_eq!(settled.asked, RedrawRequest::Wait, "{which:?}");
    }
    Ok(())
}
