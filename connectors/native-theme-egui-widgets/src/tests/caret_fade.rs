//! The blink of a line field's caret where the theme states a fade or a time-out of it beside
//! `CaretTyping::SolidUntilRelease` (the 0.8.4 spec, §2.1), on a clock set by hand.

use std::time::Duration;

use crate::line_field::LineField;

use super::*;

/// kde-breeze with a blink of 500 ms shown and 250 hidden that fades over 125 and ends after
/// 3000: the line field's caret fades by the clock of its keys, which a key's release starts
/// again. 437.5 ms after a release, the middle of the fade, the caret is half there, where the
/// blink that egui starts at the change, 375 ms before, would have it whole; past the time-out
/// it is shown and no pass is asked for. Without the connector's blink the caret is whole or
/// gone, and asks for passes for ever.
#[test]
fn a_line_field_s_caret_fades_from_a_key_s_release_and_stops_shown() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.caret.blink_on_ms = Some(500);
        r.caret.blink_off_ms = Some(250);
        r.caret.fade_ms = Some(125);
        r.caret.blink_timeout_ms = Some(3000);
    });
    let ctx = installed(&theme);
    let mut text = String::new();
    // the carets' colours and the delay of the last of two passes, `events` in the first
    let mut lay = |time: f64, events: Vec<egui::Event>, focus: bool| {
        let mut seen = (Vec::new(), None);
        for events in [events, Vec::new()] {
            let mut field = egui::Rect::NOTHING;
            let input = egui::RawInput { events, ..at(time) };
            let out = pass(&ctx, input, |ui| {
                let response = ui.add(LineField::new(&mut text).id_salt("field"));
                if focus {
                    response.request_focus();
                }
                field = response.rect;
            });
            let carets: Vec<egui::Color32> = flat(&out.shapes)
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::LineSegment {
                        points: [top, bottom],
                        stroke,
                    } if top.x == bottom.x && field.expand(2.0).contains(*top) => {
                        Some(stroke.color)
                    }
                    _ => None,
                })
                .collect();
            let delay = out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map(|v| v.repaint_delay);
            seen = (carets, delay);
        }
        seen
    };
    let key = |pressed: bool| egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = lay(10.0, vec![], true);
    let _ = lay(10.0, vec![], false);
    let letter = vec![key(true), egui::Event::Text("a".to_owned())];
    let _ = lay(10.25, letter, false);
    let (whole, _) = lay(10.625, vec![key(false)], false);
    let [color] = whole.as_slice() else {
        return Err(format!("one caret at the release: {whole:?}").into());
    };
    let half = vec![color.gamma_multiply(0.5)];
    let (shown, delay) = lay(10.875, vec![], false);
    assert_eq!(shown, whole);
    assert_eq!(delay, Some(Duration::from_millis(125)), "to the fade");
    assert_eq!(lay(11.0625, vec![], false).0, half, "the fade's middle");
    assert!(lay(11.1875, vec![], false).0.is_empty(), "the hidden half");
    // where a blink without a time-out has it hidden
    let ended = lay(14.1875, vec![], false);
    assert_eq!(ended, (whole, Some(Duration::MAX)), "past the time-out");
    assert_eq!(text, "a");
    Ok(())
}
