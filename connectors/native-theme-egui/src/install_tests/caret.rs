//! The caret's blink in egui's own text field where the theme states a fade or a time-out of it
//! (the 0.8.4 spec, §2.1 and §6), on a clock set by hand (`RawInput::time`).

use std::time::Duration;

use egui::Color32;
use native_theme::{CaretTyping, Preset, ResolvedTheme, Theme};

use super::{pass, schemes};
use crate::{NativeThemeUiExt, Role, RoleVariant, to_color32};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// A single-line `TextEdit` under kde-breeze changed by `edit`, in the `Role::Input` scope where
/// `scoped`, else in none.
struct Field {
    ctx: egui::Context,
    scoped: bool,
    text: String,
    /// The theme's caret.
    color: Color32,
}

impl Field {
    /// The field, focused at 10 s.
    fn new(scoped: bool, edit: impl Fn(&mut ResolvedTheme)) -> Res<Self> {
        let themes = schemes(&Theme::preset(Preset::KdeBreeze)).map(|mut r| {
            edit(&mut r);
            r
        });
        let [light, light_inactive, dark, dark_inactive] = &themes;
        let atlas = crate::to_theme(light, light_inactive, dark, dark_inactive)?;
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        atlas.install(&ctx);
        Ok(Self {
            ctx,
            scoped,
            text: String::new(),
            color: to_color32(light.colors.caret),
        })
    }

    /// A pass at `time` with `events`, the window focused or not, the field given the focus where
    /// `focus`: the colours of the carets in it and how long until the repaint it asks for.
    fn pass(
        &mut self,
        (time, events): (f64, Vec<egui::Event>),
        (window, focus): (bool, bool),
    ) -> (Vec<Color32>, Duration) {
        let input = egui::RawInput {
            time: Some(time),
            focused: window,
            events,
            ..Default::default()
        };
        let (scoped, text) = (self.scoped, &mut self.text);
        let out = pass(&self.ctx, input, |ui| {
            let mut add = |ui: &mut egui::Ui| ui.text_edit_singleline(text);
            let field = if scoped {
                ui.native_scope(Role::Input, RoleVariant::Normal, add).inner
            } else {
                add(ui)
            };
            if focus {
                field.request_focus();
            }
        });
        // egui's caret is the one upright line of the pass
        let carets = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::LineSegment {
                    points: [top, bottom],
                    stroke,
                } if top.x == bottom.x => Some(stroke.color),
                _ => None,
            })
            .collect();
        let delay = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::MAX, |v| v.repaint_delay);
        (carets, delay)
    }

    /// The field focused at `time`, as its blink starts.
    fn focus(&mut self, time: f64) {
        for focus in [true, false, false] {
            let _ = self.pass((time, vec![]), (true, focus));
        }
    }

    /// What the field shows at `time`, once the passes egui had been asked for are run.
    fn at(&mut self, time: f64) -> (Vec<Color32>, Duration) {
        let _ = self.pass((time, vec![]), (true, false));
        self.pass((time, vec![]), (true, false))
    }

    /// How long the base style shows its caret.
    fn base_shown(&self) -> f32 {
        self.ctx.global_style().visuals.text_cursor.on_duration
    }
}

/// A blink of 500 ms shown and 250 hidden that fades over 125, and ends after 3000.
fn fading(r: &mut ResolvedTheme) {
    r.caret.blink_on_ms = Some(500);
    r.caret.blink_off_ms = Some(250);
    r.caret.fade_ms = Some(125);
    r.caret.blink_timeout_ms = Some(3000);
}

/// T14 (b). The caret of egui's own text field, in the input's scope and in none: whole, half-way
/// out at the middle of its fade, gone, half-way back, and from its time-out on shown for good,
/// when no repaint is asked for any more; before that one is asked for at the moment it changes
/// next. A letter typed starts the blink again. Without the plugin's blink egui's caret is whole
/// or gone and asks for a repaint for ever; without the scopes' styles the scoped field's is gone
/// past its time-out.
#[test]
fn a_text_field_s_caret_fades_and_stops_shown() -> Res<()> {
    let ms = Duration::from_millis;
    for scoped in [false, true] {
        let mut field = Field::new(scoped, fading)?;
        let whole = vec![field.color];
        let half = vec![field.color.gamma_multiply(0.5)];
        let gone = Vec::new();
        field.focus(10.0);
        for (time, carets, delay) in [
            (10.25, &whole, ms(125)),
            (10.4375, &half, ms(0)),
            (10.5, &gone, ms(125)),
            (10.6875, &half, ms(0)),
            (10.75, &whole, ms(375)),
            (12.5, &whole, ms(125)),
            // the time-out, and where a blink without one has it hidden
            (13.0, &whole, Duration::MAX),
            (13.55, &whole, Duration::MAX),
            (60.0, &whole, Duration::MAX),
        ] {
            let shown = field.at(time);
            assert_eq!(shown, (carets.clone(), delay), "scoped {scoped}, {time}");
        }
        let letter = vec![egui::Event::Text("a".to_owned())];
        let _ = field.pass((61.0, letter), (true, false));
        assert_eq!(field.text, "a");
        assert_eq!(field.at(61.25), (whole, ms(125)), "scoped {scoped}");
        assert_eq!(field.at(61.5), (gone, ms(125)), "scoped {scoped}");
    }
    Ok(())
}

/// The press of `key`.
fn press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The letter `a` typed: the key's press and its text.
fn letter() -> Vec<egui::Event> {
    vec![press(egui::Key::A), egui::Event::Text("a".to_owned())]
}

/// The pointer's button pressed or let go in the field, at the start of its text.
fn click(pressed: bool) -> Vec<egui::Event> {
    let pos = egui::pos2(12.0, 12.0);
    let button = egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![egui::Event::PointerMoved(pos), button]
}

/// `CaretTyping::Unaffected` (GN-34, GN-74): a letter typed leaves the blink as it was, a hidden
/// caret hidden and a fade at its place, where kde-breeze's own typing shows the caret whole at
/// the letter; drawn by the scope, and by the plugin where the theme states a fade.
#[test]
fn typing_leaves_an_unaffected_caret_s_blink_alone() -> Res<()> {
    let ms = Duration::from_millis;
    let steps = |r: &mut ResolvedTheme| {
        r.caret.blink_on_ms = Some(500);
        r.caret.blink_off_ms = Some(250);
    };
    for (typing, hidden) in [
        (CaretTyping::SolidUntilRelease, false),
        (CaretTyping::Unaffected, true),
    ] {
        let mut field = Field::new(true, |r| {
            steps(r);
            r.input.caret_typing = Some(typing);
        })?;
        field.focus(10.0);
        let _ = field.pass((10.625, letter()), (true, false));
        assert_eq!(field.text, "a");
        let (carets, delay) = field.at(10.625);
        assert_eq!(carets.is_empty(), hidden, "{typing:?}");
        if hidden {
            assert_eq!(delay, ms(125), "to the turn it had before the letter");
        }

        let mut field = Field::new(true, |r| {
            steps(r);
            r.caret.fade_ms = Some(125);
            r.input.caret_typing = Some(typing);
        })?;
        field.focus(10.0);
        let _ = field.pass((10.4375, letter()), (true, false));
        let half = if hidden { 0.5 } else { 1.0 };
        let (carets, _) = field.at(10.4375);
        assert_eq!(carets, [field.color.gamma_multiply(half)], "{typing:?}");
    }
    Ok(())
}

/// The time-out of an `Unaffected` caret counts from the blink's start, a letter or not; a letter
/// that comes after it starts the blink again as a press does, its first fade after the shown
/// half less the fade, 500 - 125 (GN-74, GN-86.7). Were the time-out put off by the letter, the
/// caret would be hidden at 13.5; were the blink started as by an arrow, shown at 20.5.
#[test]
fn a_letter_leaves_an_unaffected_caret_s_end() -> Res<()> {
    let ms = Duration::from_millis;
    let mut field = Field::new(true, |r| {
        fading(r);
        r.input.caret_typing = Some(CaretTyping::Unaffected);
    })?;
    let whole = vec![field.color];
    field.focus(10.0);
    let _ = field.pass((12.75, letter()), (true, false));
    assert_eq!(field.at(13.0), (whole.clone(), Duration::MAX), "ended");
    assert_eq!(field.at(13.5), (whole.clone(), Duration::MAX));
    let _ = field.pass((20.0, letter()), (true, false));
    assert_eq!(field.at(20.25), (whole, ms(125)), "started again");
    assert_eq!(field.at(20.5), (vec![], ms(125)));
    Ok(())
}

/// An arrow under `Unaffected`, and a letter and an arrow under `RestartsAtKey`, in the hidden
/// half: the caret is whole at once, its next fade a whole cycle less the fade later, 750 - 125,
/// and the blink ends 3000 ms after the key (GN-86.7: 1200 - 300 at GTK's times). A letter under
/// `Unaffected` leaves it hidden. Without the code an arrow leaves it hidden too; were the shown
/// half counted from the key, the fade would come after 375.
#[test]
fn a_key_starts_the_blink_again() -> Res<()> {
    let ms = Duration::from_millis;
    for (typing, events, restarts) in [
        (CaretTyping::Unaffected, letter(), false),
        (
            CaretTyping::Unaffected,
            vec![press(egui::Key::ArrowLeft)],
            true,
        ),
        (CaretTyping::RestartsAtKey, letter(), true),
        (
            CaretTyping::RestartsAtKey,
            vec![press(egui::Key::ArrowLeft)],
            true,
        ),
    ] {
        let case = format!("{typing:?}, {events:?}");
        let mut field = Field::new(true, |r| {
            fading(r);
            r.input.caret_typing = Some(typing);
        })?;
        let whole = vec![field.color];
        field.focus(10.0);
        let _ = field.pass((10.5, events), (true, false));
        if !restarts {
            assert_eq!(field.at(10.5), (vec![], ms(125)), "{case}");
            continue;
        }
        assert_eq!(field.at(10.5), (whole.clone(), ms(625)), "{case}");
        let half = vec![field.color.gamma_multiply(0.5)];
        assert_eq!(field.at(11.1875), (half, ms(0)), "{case}");
        assert_eq!(field.at(11.25), (vec![], ms(125)), "{case}");
        assert_eq!(field.at(13.25), (whole.clone(), ms(125)), "{case}");
        assert_eq!(field.at(13.5), (whole, Duration::MAX), "{case}: its end");
    }
    Ok(())
}

/// A press of the pointer leaves a hidden caret hidden and its phase as it was, and puts the
/// blink's end off to 3000 ms after the press (GN-86.5, GN-86.6). After that end one at the
/// caret's own place starts the blink again in a text area's caret, not in an entry's. The same
/// where the press and the release come in one pass. Without the code the press shows the caret, or
/// does nothing in the second case.
#[test]
fn a_press_of_the_pointer_puts_the_blink_s_end_off() -> Res<()> {
    let ms = Duration::from_millis;
    for (typing, again, at_once) in [
        (CaretTyping::Unaffected, false, false),
        (CaretTyping::Unaffected, false, true),
        (CaretTyping::RestartsAtKey, true, false),
        (CaretTyping::RestartsAtKey, true, true),
    ] {
        let case = format!("{typing:?}, at once: {at_once}");
        let passes = || match at_once {
            true => vec![[click(true), click(false)].concat()],
            false => vec![click(true), click(false)],
        };
        let mut field = Field::new(true, |r| {
            fading(r);
            r.input.caret_typing = Some(typing);
        })?;
        let whole = vec![field.color];
        field.focus(10.0);
        for events in passes() {
            let _ = field.pass((12.0, events), (true, false));
            assert_eq!(field.at(12.0), (vec![], ms(125)), "{case}");
        }
        assert_eq!(field.at(13.25), (whole.clone(), ms(125)), "{case}");
        assert_eq!(field.at(15.0), (whole.clone(), Duration::MAX), "{case}");
        for events in passes() {
            let _ = field.pass((16.0, events), (true, false));
        }
        let (carets, delay) = field.at(16.5);
        assert_eq!(carets.is_empty(), again, "{case}");
        assert_eq!(delay == Duration::MAX, !again, "{case}");
    }
    Ok(())
}

/// The pointer's button held still on a field leaves the blink going from the press, as egui's own
/// does, and its release starts it again, under the two models of kde-breeze's fields. Were the
/// blink started again in every pass the button is down, the caret would be shown at 11.5.
#[test]
fn a_button_held_still_leaves_the_caret_blinking() -> Res<()> {
    for typing in [CaretTyping::ShownAtPress, CaretTyping::SolidUntilRelease] {
        let mut field = Field::new(true, |r| {
            r.caret.blink_on_ms = Some(500);
            r.caret.blink_off_ms = Some(250);
            r.input.caret_typing = Some(typing);
        })?;
        let whole = vec![field.color];
        field.focus(10.0);
        let _ = field.pass((11.0, click(true)), (true, false));
        assert_eq!(field.at(11.25).0, whole, "{typing:?}");
        assert_eq!(field.at(11.5625).0, vec![], "{typing:?}: held");
        let _ = field.pass((11.625, click(false)), (true, false));
        assert_eq!(field.at(12.0).0, whole, "{typing:?}: let go");
        assert_eq!(field.at(12.1875).0, vec![], "{typing:?}");
    }
    Ok(())
}

/// In a window without the focus the field has no caret and nothing is asked for; the blink
/// starts again, shown, with the window's focus.
#[test]
fn a_caret_in_the_background_asks_for_nothing() -> Res<()> {
    let mut field = Field::new(true, fading)?;
    field.focus(10.0);
    let _ = field.pass((10.5, vec![]), (false, false));
    let _ = field.pass((10.5, vec![]), (false, false));
    let away = field.pass((10.6, vec![]), (false, false));
    assert_eq!(away, (vec![], Duration::MAX));
    let back = field.at(20.5);
    assert_eq!(back, (vec![field.color], Duration::from_millis(375)));
    Ok(())
}

/// While the plugin draws the blink the base style shows its caret for an endless time, and has
/// the theme's again once the focus has left the field; kde-breeze, which states neither a fade
/// nor a time-out, never changes it, and its caret is whole or gone as egui's clock has it. Were
/// the time left endless, a field of an atlas installed next would not blink.
#[test]
fn the_style_s_time_is_endless_only_while_the_plugin_blinks() -> Res<()> {
    let mut field = Field::new(false, fading)?;
    assert_eq!(field.base_shown(), 0.5);
    field.focus(10.0);
    assert_eq!(field.base_shown(), f32::INFINITY);
    field.ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    let _ = field.at(11.0);
    assert_eq!(field.base_shown(), 0.5);

    let mut kde = Field::new(false, |_| {})?;
    let on = kde.base_shown();
    let off = kde.ctx.global_style().visuals.text_cursor.off_duration;
    kde.focus(10.0);
    // the field's first change starts egui's own clock, which reads no focus
    let _ = kde.pass(
        (10.0, vec![egui::Event::Text("a".to_owned())]),
        (true, false),
    );
    assert_eq!(kde.base_shown(), on);
    let half_on = 10.0 + 0.5 * f64::from(on);
    let (carets, delay) = kde.at(half_on);
    assert_eq!(carets, [kde.color]);
    assert!(delay < Duration::MAX, "egui asks for its next change");
    let half_off = 10.0 + f64::from(on) + 0.5 * f64::from(off);
    assert!(kde.at(half_off).0.is_empty(), "the hidden half");
    assert_eq!(kde.base_shown(), on);
    Ok(())
}

/// An application's own caret in the styles it changed after the install stays as it says:
/// a steady one is whole and asks for nothing where the theme's would be gone, and one shown for
/// 2 s blinks by egui's clock. Were either taken over, the caret would be gone at 10.6.
#[test]
fn an_application_s_own_caret_stays() -> Res<()> {
    let mut steady = Field::new(false, fading)?;
    steady
        .ctx
        .all_styles_mut(|s| s.visuals.text_cursor.blink = false);
    steady.focus(10.0);
    let shown = steady.at(10.6);
    assert_eq!(shown, (vec![steady.color], Duration::MAX));

    let mut slow = Field::new(false, fading)?;
    slow.ctx
        .all_styles_mut(|s| s.visuals.text_cursor.on_duration = 2.0);
    slow.focus(10.0);
    let _ = slow.pass(
        (10.0, vec![egui::Event::Text("a".to_owned())]),
        (true, false),
    );
    assert_eq!(slow.at(10.6).0, [slow.color]);
    assert_eq!(slow.base_shown(), 2.0);
    Ok(())
}
