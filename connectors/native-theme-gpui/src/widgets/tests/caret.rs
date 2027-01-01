//! The caret a text field draws in gpui-base's place (0.8.4 spec, K3): its
//! width, its fade inside the blink's two times and its end, on the test
//! clock moved by hand, read from the painted quads. The blink's share at
//! each time is tested beside it (`widgets/caret.rs`).

use std::time::Duration;

use gpui_base::input::CursorBlink;
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use native_theme::{CaretPatch, CaretTyping, ResolvedTheme, ThemePatch};

use super::*;

/// The field's wrapper's debug selector.
const FIELD: &str = "field";

/// A field under kde-breeze with `edit`'s changes, holding "Text": a text
/// area where `area`, else a single line, `read_only` or not, focused in an
/// active window, its blink just started.
fn caret_field(
    cx: &mut TestAppContext,
    (area, read_only): (bool, bool),
    edit: impl FnOnce(&mut ResolvedTheme),
) -> &mut VisualTestContext {
    let handle: Rc<RefCell<Option<gpui::FocusHandle>>> = Rc::default();
    let kept = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let field = if area {
                let state = window.use_keyed_state("area-state", cx, |window, cx| {
                    TextareaState::new(window, cx).default_value("Text")
                });
                *kept.borrow_mut() = Some(gpui::Focusable::focus_handle(state.read(cx), cx));
                TextField::area(&state, Textarea::new(&state).readonly(read_only))
            } else {
                let state = window.use_keyed_state("field-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("Text")
                });
                *kept.borrow_mut() = Some(gpui::Focusable::focus_handle(state.read(cx), cx));
                TextField::input(&state, Input::new(&state).readonly(read_only))
            };
            div()
                .w(px(200.))
                .debug_selector(|| FIELD.into())
                .child(field)
                .into_any_element()
        }),
    );
    redraw(cx);
    let handle = handle.borrow().clone().expect("the field was built");
    cx.update(|window, cx| {
        window.activate_window();
        handle.focus(window, cx);
    });
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
    cx
}

/// The carets painted in the field, each its box in device pixels and its
/// share of `colors.caret`'s alpha; gpui-base's own where it is not seen is
/// not among them.
fn carets(cx: &mut VisualTestContext) -> Vec<(Bounds<gpui::ScaledPixels>, f32)> {
    let caret = crate::hsla(
        preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
            .colors
            .caret,
    );
    let field = bounds(cx, FIELD);
    cx.update(|window, _| {
        let b = field.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds.size.width.0 <= 8.0 && q.bounds.size.height.0 >= 16.0)
            .filter(|q| b.contains(&q.bounds.center()))
            .filter_map(|q| {
                let painted = q.background.as_solid().filter(|c| c.a > 0.0)?;
                let share = painted.a / caret.a;
                (gpui::Hsla {
                    a: caret.a,
                    ..painted
                } == caret)
                    .then_some((q.bounds, share))
            })
            .collect()
    })
}

/// Lets `ms` pass, a frame asked for meanwhile given, and draws the frame
/// then.
fn pass(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
}

/// The caret's share of its colour, 0 where none is painted.
fn share(cx: &mut VisualTestContext) -> f32 {
    let carets = carets(cx);
    assert!(carets.len() <= 1, "one caret at most: {carets:?}");
    carets.first().map(|(_, share)| *share).unwrap_or_default()
}

fn assert_share(cx: &mut VisualTestContext, want: f32, what: &str) {
    let share = share(cx);
    assert!((share - want).abs() < 0.01, "{what}: {share}, want {want}");
}

/// A blink of `on` and `off` that fades `fade` and ends after `timeout`.
fn blink(r: &mut ResolvedTheme, on: u32, off: u32, fade: Option<u32>, timeout: Option<u32>) {
    r.caret.blink_on_ms = Some(on);
    r.caret.blink_off_ms = Some(off);
    r.caret.fade_ms = fade;
    r.caret.blink_timeout_ms = timeout;
}

/// The caret is as wide as the theme states, on whole device pixels, where
/// gpui-base lays its own; one only. Without the width read each is
/// gpui-base's, 1 logical px wide.
#[gpui::test]
fn a_caret_is_as_wide_as_the_theme_states(cx: &mut TestAppContext) {
    for area in [false, true] {
        let mut at = None;
        for (width, device) in [
            (Some(1.0), 2.0),
            (None, 2.0),
            (Some(1.6), 3.0),
            (Some(2.0), 4.0),
        ] {
            let cx = caret_field(cx, (area, false), move |r| r.caret.width = width);
            let scale = cx.update(|window, _| window.scale_factor());
            assert_eq!(scale, 2.0, "the test window's scale");
            let what = format!("text area {area}, {width:?}");
            let carets = carets(cx);
            let [(caret, share)] = carets.as_slice() else {
                panic!("{what}: {carets:?}");
            };
            assert_eq!((caret.size.width.0, *share), (device, 1.0), "{what}");
            let place = (caret.origin, caret.size.height);
            assert_eq!(*at.get_or_insert(place), place, "{what}: its place");
        }
    }
}

/// The caret fades inside the blink's two times: 600 shown and 600 hidden,
/// 300 at each edge. Without the fade it is whole at 450 and gone at 1050.
#[gpui::test]
fn a_caret_fades_as_the_theme_states(cx: &mut TestAppContext) {
    let cx = caret_field(cx, (false, false), |r| {
        blink(r, 600, 600, None, None);
        r.apply_patch(&ThemePatch::new().caret(CaretPatch::new().fade_ms(300)));
    });
    assert_share(cx, 1.0, "focused");
    for (ms, want, what) in [
        (300, 1.0, "300: the fade begins"),
        (75, 0.75, "375"),
        (75, 0.5, "450: its middle"),
        (150, 0.0, "600: gone"),
        (300, 0.0, "900: it comes back"),
        (150, 0.5, "1050: its middle"),
        (150, 1.0, "1200: whole"),
    ] {
        pass(cx, ms);
        assert_share(cx, want, what);
    }
}

/// Two unequal times are kept as stated, 650 and 350, not as two halves of
/// their sum.
#[gpui::test]
fn a_caret_hides_for_its_own_time(cx: &mut TestAppContext) {
    let cx = caret_field(cx, (false, false), |r| blink(r, 650, 350, None, None));
    for (ms, want, what) in [
        (600, 1.0, "600"),
        (100, 0.0, "700"),
        (250, 0.0, "950"),
        (100, 1.0, "1050"),
    ] {
        pass(cx, ms);
        assert_share(cx, want, what);
    }
}

/// The blink ends, shown, at the time-out after the last start; a key
/// starts it again.
#[gpui::test]
fn a_caret_stays_after_the_blinks_time_out(cx: &mut TestAppContext) {
    let cx = caret_field(cx, (false, false), |r| {
        blink(r, 600, 600, Some(100), Some(1000));
    });
    pass(cx, 700);
    assert_share(cx, 0.0, "700: hidden");
    pass(cx, 300);
    assert_share(cx, 1.0, "1000: the time-out");
    for _ in 0..4 {
        pass(cx, 400);
        assert_share(cx, 1.0, "shown for good");
    }
    super::button::key_down(cx, "a", false);
    super::button::key_up(cx, "a");
    cx.run_until_parked();
    pass(cx, 0);
    assert_share(cx, 1.0, "the key");
    pass(cx, 700);
    assert_share(cx, 0.0, "700 after the key: it blinks again");
}

/// A key's press starts the blink again, shown; under `SolidUntilRelease`,
/// kde-breeze's in a single line, so does its release, in a text area too,
/// and where the theme states no rule the release leaves it.
#[gpui::test]
fn a_key_starts_the_blink_again(cx: &mut TestAppContext) {
    for (area, release_starts) in [(false, true), (false, false), (true, true), (true, false)] {
        let typing = release_starts.then_some(CaretTyping::SolidUntilRelease);
        let cx = caret_field(cx, (area, false), move |r| {
            blink(r, 600, 600, Some(100), None);
            r.input.caret_typing = typing;
            r.text_area.caret_typing = typing;
        });
        let what = format!("text area {area}, {typing:?}");
        pass(cx, 700);
        assert_share(cx, 0.0, &format!("{what}: hidden"));
        super::button::key_down(cx, "a", false);
        cx.run_until_parked();
        pass(cx, 400);
        assert_share(cx, 1.0, &format!("{what}: 400 after the press"));
        super::button::key_up(cx, "a");
        cx.run_until_parked();
        pass(cx, 300);
        let want = if release_starts { 1.0 } else { 0.0 };
        assert_share(cx, want, &format!("{what}: 300 after the release"));
    }
}

/// Under `ShownAtPress`, kde-breeze's in a text area, a key's press in the
/// hidden time shows the caret and the blink keeps its turns: pressed at 700
/// of 600 and 600 it hides at 1200, and its release does nothing. Started
/// again at the press, it is still shown at 1250.
#[gpui::test]
fn a_key_shows_the_caret_until_the_blinks_next_turn(cx: &mut TestAppContext) {
    for area in [false, true] {
        let cx = caret_field(cx, (area, false), |r| {
            blink(r, 600, 600, None, None);
            r.caret.width = Some(2.0);
            r.input.caret_typing = Some(CaretTyping::ShownAtPress);
            r.text_area.caret_typing = Some(CaretTyping::ShownAtPress);
        });
        let at = |what: &str| format!("text area {area}: {what}");
        pass(cx, 700);
        assert_share(cx, 0.0, &at("hidden"));
        super::button::key_down(cx, "a", false);
        cx.run_until_parked();
        pass(cx, 0);
        assert_share(cx, 1.0, &at("the press"));
        pass(cx, 400);
        assert_share(cx, 1.0, &at("1100"));
        super::button::key_up(cx, "a");
        cx.run_until_parked();
        pass(cx, 150);
        assert_share(cx, 0.0, &at("1250: past the turn"));
        pass(cx, 600);
        assert_share(cx, 1.0, &at("1850: past the next"));
    }
}

/// Under `Unaffected`, GTK's (gnome-rows.md GN-34, GN-74), letters leave the
/// blink alone: its turns at 600 and 1200 and its fade before each come as
/// they would without them, in a field whose times gpui-base could keep too.
/// Started again at a key, or shown by it, the caret would be there at 850.
#[gpui::test]
fn keys_leave_the_blink_alone_where_the_theme_says_so(cx: &mut TestAppContext) {
    for area in [false, true] {
        for fade in [None, Some(300)] {
            let cx = caret_field(cx, (area, false), |r| {
                blink(r, 600, 600, fade, None);
                r.input.caret_typing = Some(CaretTyping::Unaffected);
                r.text_area.caret_typing = Some(CaretTyping::Unaffected);
            });
            let faded = |share: f32| if fade.is_some() { share } else { 1.0 };
            let back = if fade.is_some() { 0.5 } else { 0.0 };
            for (ms, want, at) in [
                (150, 1.0, 150),
                (300, faded(0.5), 450),
                (250, 0.0, 700),
                (150, 0.0, 850),
                (200, back, 1050),
                (200, 1.0, 1250),
            ] {
                pass(cx, ms);
                assert_share(cx, want, &format!("text area {area}, {fade:?}: {at}"));
                super::button::key_down(cx, "a", false);
                cx.run_until_parked();
                pass(cx, 0);
                assert_share(
                    cx,
                    want,
                    &format!("text area {area}, {fade:?}: key at {at}"),
                );
                super::button::key_up(cx, "a");
                cx.run_until_parked();
            }
        }
    }
}

/// Presses `key`, lets it go and draws the frame then.
fn press_key(cx: &mut VisualTestContext, key: &'static str) {
    super::button::key_down(cx, key, false);
    super::button::key_up(cx, key);
    cx.run_until_parked();
    pass(cx, 0);
}

/// Presses the field `right` of its left edge and draws the frame then.
fn press_at(cx: &mut VisualTestContext, right: f32) {
    let field = bounds(cx, FIELD);
    let at = point(field.left() + px(right), field.center().y);
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    pass(cx, 0);
}

/// A key that starts the blink again as GTK's does, an arrow under
/// `Unaffected` and any under `RestartsAtPress`, shows the caret in full and
/// holds its next fade off for a whole cycle less one fade, 900 of 1200 and
/// 300 (gnome-rows.md GN-86.7): hidden at 700, it is whole at the key and 850
/// after it, half at 1050, gone at 1350. Started again as by the focus it is
/// gone at 850; left alone it is hidden at the key.
#[gpui::test]
fn a_key_that_starts_the_blink_again_holds_its_fade_off(cx: &mut TestAppContext) {
    for (typing, area, key) in [
        (CaretTyping::Unaffected, false, "left"),
        (CaretTyping::Unaffected, false, "right"),
        (CaretTyping::Unaffected, true, "left"),
        (CaretTyping::RestartsAtPress, true, "a"),
        (CaretTyping::RestartsAtPress, true, "left"),
        (CaretTyping::RestartsAtPress, false, "a"),
    ] {
        let cx = caret_field(cx, (area, false), |r| {
            blink(r, 600, 600, Some(300), Some(10_000));
            r.input.caret_typing = Some(typing);
            r.text_area.caret_typing = Some(typing);
        });
        let at = |what: &str| format!("{typing:?}, text area {area}, {key}: {what}");
        pass(cx, 700);
        assert_share(cx, 0.0, &at("hidden"));
        press_key(cx, key);
        assert_share(cx, 1.0, &at("the key"));
        pass(cx, 850);
        assert_share(cx, 1.0, &at("850 after it"));
        pass(cx, 200);
        assert_share(cx, 0.5, &at("1050 after it"));
        pass(cx, 300);
        assert_share(cx, 0.0, &at("1350 after it"));
    }
}

/// A press in the focused field, at another place and at the caret's own,
/// neither starts the blink again nor shows the caret under `Unaffected` and
/// `RestartsAtPress` (gnome-rows.md GN-86.5): pressed at 700 and at 1900,
/// both in a hidden time, it comes back at 1200 and at 2400 as it would have.
/// Answered as a key or as the focus, it is there at each press.
#[gpui::test]
fn a_press_leaves_the_blinks_phase_where_keys_answer_as_gtks(cx: &mut TestAppContext) {
    for typing in [CaretTyping::Unaffected, CaretTyping::RestartsAtPress] {
        for area in [false, true] {
            let cx = caret_field(cx, (area, false), |r| {
                blink(r, 600, 600, None, None);
                r.input.caret_typing = Some(typing);
                r.text_area.caret_typing = Some(typing);
            });
            let at = |what: &str| format!("{typing:?}, text area {area}: {what}");
            pass(cx, 700);
            for press in ["another place", "its own"] {
                press_at(cx, 12.);
                assert_share(cx, 0.0, &at(press));
                pass(cx, 450);
                assert_share(cx, 0.0, &at("450 after the press"));
                pass(cx, 100);
                assert_share(cx, 1.0, &at("past the blink's turn"));
                pass(cx, 650);
            }
        }
    }
}

/// A letter under `Unaffected` leaves the end of the blink where the focus
/// put it, 10 s after itself (gnome-rows.md GN-86.7), and one after that end
/// starts the blink again as the focus does: at 10.3 s, a hidden time of the
/// blink, the caret is shown, and it is gone 700 after the letter at 13 s.
/// Put off by the letter at 5 s the end would leave it hidden at 10.3 s, and
/// started as by an arrow it would be shown until 1200 after the second.
#[gpui::test]
fn a_letter_leaves_the_end_of_a_blink_it_leaves_alone(cx: &mut TestAppContext) {
    let cx = caret_field(cx, (false, false), |r| {
        blink(r, 600, 600, None, Some(10_000));
        r.input.caret_typing = Some(CaretTyping::Unaffected);
    });
    pass(cx, 5_000);
    press_key(cx, "a");
    pass(cx, 4_400);
    assert_share(cx, 0.0, "9400: it blinks on");
    pass(cx, 900);
    assert_share(cx, 1.0, "10300: ended");
    pass(cx, 2_700);
    press_key(cx, "a");
    assert_share(cx, 1.0, "the letter at 13000");
    pass(cx, 700);
    assert_share(cx, 0.0, "700 after it");
}

/// A press puts the blink's end off to 10 s after itself (gnome-rows.md
/// GN-86.6): pressed at 5 s, the caret is hidden at 10.3 s as it blinks, and
/// shown at 15.1 s, a hidden time. Then a press at its own place starts the
/// blink again in a text area and not in an entry, where one elsewhere does:
/// gone 700 after the press that does. Without the press counted the blink
/// has ended at 10.3 s.
#[gpui::test]
fn a_press_puts_the_end_of_the_blink_off(cx: &mut TestAppContext) {
    for typing in [CaretTyping::Unaffected, CaretTyping::RestartsAtPress] {
        for area in [false, true] {
            let cx = caret_field(cx, (area, false), |r| {
                blink(r, 600, 600, None, Some(10_000));
                r.input.caret_typing = Some(typing);
                r.text_area.caret_typing = Some(typing);
            });
            let at = |what: &str| format!("{typing:?}, text area {area}: {what}");
            pass(cx, 5_000);
            press_at(cx, 100.);
            pass(cx, 5_300);
            assert_share(cx, 0.0, &at("10300: it blinks on"));
            pass(cx, 4_800);
            assert_share(cx, 1.0, &at("15100: ended"));
            press_at(cx, 100.);
            assert_share(cx, 1.0, &at("a press at its own place"));
            pass(cx, 700);
            let want = if area { 0.0 } else { 1.0 };
            assert_share(cx, want, &at("700 after it"));
            if !area {
                press_at(cx, 12.);
                assert_share(cx, 1.0, &at("a press elsewhere"));
                pass(cx, 700);
                assert_share(cx, 0.0, &at("700 after that"));
            }
        }
    }
}

/// A read-only field whose theme draws no caret there draws none of its own
/// either; an application's own blink (`Theme::cursor_blink`) is kept, with
/// the theme's width.
#[gpui::test]
fn a_caret_of_the_fields_own_keeps_the_other_rules(cx: &mut TestAppContext) {
    {
        let cx = caret_field(cx, (false, true), |r| r.caret.width = Some(2.0));
        assert_share(cx, 0.0, "read-only");
    }
    let cx = caret_field(cx, (false, false), |r| r.caret.width = Some(2.0));
    cx.update(|window, cx| {
        gpui_component::Theme::global_mut(cx).cursor_blink = CursorBlink::steady();
        window.refresh();
    });
    for ms in [0, 600, 600, 600] {
        pass(cx, ms);
        assert_share(cx, 1.0, "a steady caret");
        let carets = carets(cx);
        assert!(
            carets.iter().all(|(caret, _)| caret.size.width.0 == 4.0),
            "{carets:?}"
        );
    }
}

/// Under `Unaffected` and `RestartsAtPress`, neither of which gpui-base's
/// blink does, the field draws the caret itself with the theme's blink and
/// where the theme states none, and leaves it to gpui-base with a blink
/// the application installed. Were the installed blink not looked at, the
/// field would draw that one too.
#[gpui::test]
fn an_applications_blink_stays_gpui_bases_where_typing_leaves_it_alone(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let own = CursorBlink::blinking(Duration::from_millis(333));
    for (stated, installed, drawn) in [
        (true, None, true),
        (false, None, true),
        (true, Some(own), false),
    ] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        blink(&mut r, 600, 600, None, None);
        if !stated {
            (r.caret.blink_on_ms, r.caret.blink_off_ms) = (None, None);
        }
        let looks = cx.update(|cx| {
            assert_eq!(crate::apply(&r, cx), Ok(()));
            if let Some(own) = installed {
                gpui_component::Theme::global_mut(cx).cursor_blink = own;
            }
            [CaretTyping::Unaffected, CaretTyping::RestartsAtPress]
                .map(|typing| crate::widgets::caret::Look::of(&r, Some(typing), cx).is_some())
        });
        assert_eq!(looks, [drawn; 2], "stated {stated}, {installed:?}");
    }
}

/// The presets that state neither a width other than gpui-base's, a fade nor
/// unequal times, nor GTK's answer to keys, keep gpui-base's caret,
/// kde-breeze's among them; adwaita, which fades its own, does not.
#[gpui::test]
fn gpui_bases_caret_stays_where_it_is_the_themes(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    for preset in [
        Preset::KdeBreeze,
        Preset::Windows11,
        Preset::Material3,
        Preset::MacosTahoe,
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let look = cx.update(|cx| {
            assert_eq!(crate::apply(&r, cx), Ok(()), "{preset:?}");
            crate::widgets::caret::Look::of(&r, r.input.caret_typing, cx)
        });
        assert_eq!(look, None, "{preset:?}");
    }
}
