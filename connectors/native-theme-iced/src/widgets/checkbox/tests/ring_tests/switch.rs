//! The ring round a switch with its label, which a theme states on
//! `switch.container`, as windows-11 does.

use native_theme::SwitchRule;

use super::*;

/// adwaita whose switch's container states [`ring`] and whose track states
/// none, and which takes the focus by Tab.
fn contained() -> ResolvedTheme {
    let container = PartPatch::new()
        .focus(Some(Arc::new(ring(None))))
        .corners(native_theme::Corners::uniform(4.0));
    let rule = SwitchRule::new()
        .container(container)
        .track(PartPatch::new().focus(None));
    let mut r = NativeTheme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().switch(rule))
        .resolve(&ThemeContext::light());
    r.button.interaction = Some(native_theme::ButtonInteraction::WinUiButton);
    r
}

/// Focused by Tab, a switch with a label is ringed round the two, at the
/// ring's offsets, and a switch without one round its track; neither is
/// ringed a second time. Without the container's ring read nothing would
/// show the focus, as the track states no ring.
#[test]
fn the_containers_ring_goes_round_switch_and_label() -> TestResult {
    let r = contained();
    let track = crate::mapping::switch_look(&r).track_width;
    let alone = framed(crate::switch::<(), iced::Renderer>(&r, true, Some(()))?);
    let labelled = framed(crate::switch_with_label(&r, true, Some(()), |switch| {
        iced_widget::row![switch, El::new(Swatch(20.0))]
            .spacing(6.0)
            .into()
    })?);
    for (switch, width) in [(alone, track), (labelled, track + 26.0)] {
        let mut window = Window::new(switch, SIZE)?;
        let _ = window.redraw_at(Instant::now());
        assert_eq!(drawn_box(&mut window, RED), None, "unfocused");
        let _ = window.event(
            key_press(key::Named::Tab, false),
            mouse::Cursor::Unavailable,
        );
        window.operate_chained(focusable::focus_next());
        let _ = window.redraw_at(Instant::now());
        let whole = bounds(&window).ok_or("no switch")?;
        assert_eq!(whole.width, width);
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
                "{width} {color:?}"
            );
        }
    }
    Ok(())
}
