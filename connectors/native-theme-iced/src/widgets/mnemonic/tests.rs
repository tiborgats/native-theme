use iced_core::keyboard::Modifiers;
use iced_core::widget;
use native_theme::WidgetState;

use super::*;
use crate::Mapped;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::{Button, ButtonKind, Checkbox, Checked, Radio};

const SIZE: Size = Size::new(400.0, 300.0);

/// Alt and `letter` pressed, as iced hands it.
fn alt(letter: &str) -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Character(letter.into()),
        Some(letter),
        false,
        Modifiers::ALT,
    )
}

/// A push button of kde-breeze showing `label`, named `id`, sending a
/// message where `enabled`.
fn button(r: &ResolvedTheme, label: &str, id: &'static str, enabled: bool) -> Mapped<El<'static>> {
    let line = MnemonicLine::new(r, &r.button.label(WidgetState::NONE), label);
    Ok(Button::mnemonic(r, ButtonKind::Plain, line)?
        .id(widget::Id::new(id))
        .on_press_maybe(enabled.then_some(()))
        .into())
}

/// `controls` in a column, in a window of scale 1.
fn window(controls: Vec<El<'static>>) -> Result<Window<'static>, String> {
    let column = iced_widget::Column::with_children(controls);
    Window::new(crate::widgets::window_scale(Some(1.0), column), SIZE)
}

/// K616: Alt and the letter of a push button alone marking it clicks it,
/// the focus staying where it was (none here); the press is used up.
#[test]
fn a_lone_buttons_letter_clicks_it() -> TestResult {
    let r = kde();
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
    assert_eq!(handled.published, 1, "clicked");
    assert!(handled.captured, "the press is used up");
    assert_eq!(window.focused(), None, "the focus stays where it was");
    let handled = window.event(alt("x"), mouse::Cursor::Unavailable);
    assert_eq!(handled.published, 0, "a letter no control marks");
    assert!(!handled.captured, "goes on");
    Ok(())
}

/// K621, K622: two push buttons sharing a letter take the focus in turn,
/// in the order they were made, neither clicked, wrapping; a disabled one
/// marking it neither reacts nor counts (K623), so the other alone is
/// clicked.
#[test]
fn buttons_sharing_a_letter_take_the_focus_in_turn() -> TestResult {
    let r = kde();
    let mut window = window(vec![
        button(&r, "&Save", "save", true)?,
        button(&r, "&Send", "send", true)?,
    ])?;
    for want in ["save", "send", "save"] {
        let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
        assert_eq!(handled.published, 0, "{want}: none clicked");
        assert!(handled.captured);
        assert_eq!(window.focused(), Some(widget::Id::new(want)), "{want}");
    }
    let mut window = self::window(vec![
        button(&r, "&Save", "save", false)?,
        button(&r, "&Send", "send", true)?,
    ])?;
    let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
    assert_eq!(handled.published, 1, "Send alone, clicked");
    assert_eq!(window.focused(), None);
    Ok(())
}

/// K617, K618: a check box's letter toggles it and gives it the focus; a
/// radio button that is not selected is selected and takes the focus, a
/// selected one takes the focus alone.
#[test]
fn a_check_box_toggles_and_a_radio_button_is_checked() -> TestResult {
    let r = kde();
    let label = |text: &str| MnemonicLine::new(&r, &r.checkbox.label(WidgetState::NONE), text);
    let checkbox: El<'static> = Checkbox::mnemonic(&r, label("&Wrap"), Checked::Off)?
        .on_toggle_maybe(Some(|_| ()))
        .id(widget::Id::new("wrap"))
        .into();
    let radio = |text: &str, selected: bool, id: &'static str| -> Mapped<El<'static>> {
        let line = MnemonicLine::new(&r, &r.radio.label(WidgetState::NONE), text);
        Ok(Radio::mnemonic(&r, line, selected)?
            .on_press_maybe(Some(()))
            .id(widget::Id::new(id))
            .into())
    };
    let mut window = window(vec![
        checkbox,
        radio("&Left", false, "left")?,
        radio("&Right", true, "right")?,
    ])?;
    for (key, published, focused) in [("w", 1, "wrap"), ("l", 1, "left"), ("r", 0, "right")] {
        let handled = window.event(alt(key), mouse::Cursor::Unavailable);
        assert_eq!(handled.published, published, "Alt+{key}");
        assert!(handled.captured, "Alt+{key}");
        assert_eq!(
            window.focused(),
            Some(widget::Id::new(focused)),
            "Alt+{key}"
        );
    }
    Ok(())
}

/// Review 42, M1 (K625, K644): under an open dialog the window's controls
/// join no tie: a dialog's `&OK` over a base's `&Open` is alone, so Alt+O
/// clicks it each time and the base's button neither acts nor takes the
/// focus.
#[test]
fn a_dialogs_letter_is_its_own_over_a_base_sharing_it() -> TestResult {
    let r = kde();
    let base = button(&r, "&Open", "open", true)?;
    let ok = button(&r, "&OK", "ok", true)?;
    let dialog = crate::widgets::Dialog::new(&r, base, ok)?.open(true);
    let mut window = Window::new(crate::widgets::window_scale(Some(1.0), dialog), SIZE)?;
    for press in 1..=2 {
        let handled = window.event(alt("o"), mouse::Cursor::Unavailable);
        assert_eq!(handled.published, 1, "press {press}: OK clicked");
        assert!(handled.captured, "press {press}: used up");
        assert_ne!(
            window.focused(),
            Some(widget::Id::new("open")),
            "press {press}: Open untouched"
        );
    }
    Ok(())
}

/// Review 42, S3 (K621, K622): under nested `window_scale`s the window
/// asks once per press, so two push buttons sharing a letter still take
/// the focus in turn from the first.
#[test]
fn nested_window_scales_move_one_turn_per_press() -> TestResult {
    let r = kde();
    let column = iced_widget::Column::with_children(vec![
        button(&r, "&Save", "save", true)?,
        button(&r, "&Send", "send", true)?,
    ]);
    let inner = crate::widgets::window_scale(Some(1.0), column);
    let mut window = Window::new(crate::widgets::window_scale(Some(1.0), inner), SIZE)?;
    for want in ["save", "send", "save"] {
        let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
        assert_eq!(handled.published, 0, "{want}: none clicked");
        assert_eq!(window.focused(), Some(widget::Id::new(want)), "{want}");
    }
    Ok(())
}

/// The window answers nothing where no control marks a letter, and a
/// label's line shows while Alt is held under kde-breeze's
/// `typography.mnemonic_underline` (K593, K628): the label's pixels change
/// with Alt down and come back with it up.
#[test]
fn a_labels_line_shows_while_alt_is_held() -> TestResult {
    let r = kde();
    assert!(
        fonts::mnemonic_line_shown(r.typography.mnemonic_underline, true)
            && !fonts::mnemonic_line_shown(r.typography.mnemonic_underline, false),
        "kde-breeze shows the line while Alt is held"
    );
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let bare = window.shot(1.0);
    let _ = window.event(
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::ALT)),
        mouse::Cursor::Unavailable,
    );
    let lined = window.shot(1.0);
    let label = *found(&mut window).texts.first().ok_or("no label")?;
    let changed = changed(&window, &bare, &lined)?;
    assert!(!changed.is_empty(), "the line shows with Alt held");
    let mut rows: Vec<u32> = changed.iter().map(|&(_, y)| y).collect();
    rows.dedup();
    assert!(rows.len() <= 2, "{rows:?}: a line, not the label moved");
    for &(x, y) in &changed {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        assert!(
            y > label.center_y() && x > label.x - 1.0 && x < label.x + label.width / 2.0,
            "({x}, {y}) changed outside the line under S in {label:?}"
        );
    }
    let _ = window.event(
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::empty())),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(window.shot(1.0), bare, "and goes with it");
    Ok(())
}

/// The texts and the focusable widgets' boxes an operation meets.
#[derive(Default)]
struct Found {
    texts: Vec<Rectangle>,
    focusables: Vec<(Option<widget::Id>, Rectangle)>,
}

impl Operation for Found {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, _text: &str) {
        self.texts.push(bounds);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, _state: &mut dyn Focusable) {
        self.focusables.push((id.cloned(), bounds));
    }
}

/// What an operation over `window` meets.
fn found(window: &mut Window<'_>) -> Found {
    let mut found = Found::default();
    window.operate(&mut found);
    found
}

/// The pixels, row by row, at which the shots `was` and `now` of `window`
/// at scale 1 differ.
fn changed(
    window: &Window<'_>,
    was: &[u8],
    now: &[u8],
) -> Result<Vec<(u32, u32)>, Box<dyn std::error::Error>> {
    let mut changed = Vec::new();
    for y in 0..window.size.height as u32 {
        for x in 0..window.size.width as u32 {
            let (Some(a), Some(b)) = (window.pixel(was, 1.0, x, y), window.pixel(now, 1.0, x, y))
            else {
                return Err(format!("no pixel at {x}, {y}").into());
            };
            if a != b {
                changed.push((x, y));
            }
        }
    }
    Ok(changed)
}

/// Review 42, S4 (K708): a push button cuts its label's line 2 px inside
/// its rect, whatever the label: `Mmmmm&m` in a button 4 px narrower than
/// the label, whose last m reaches past the button's right edge, draws its
/// line, with Alt held, no further right than the button's right less 2.
#[test]
fn a_push_buttons_line_is_cut_2_px_inside_it() -> TestResult {
    let r = kde();
    let made = |most: Option<f32>| -> Mapped<El<'static>> {
        let line = MnemonicLine::new(&r, &r.button.label(WidgetState::NONE), "Mmmmm&m");
        let button = Button::mnemonic(&r, ButtonKind::Plain, line)?
            .padding(0.0)
            .on_press_maybe(Some(()));
        Ok(match most {
            Some(most) => iced_widget::container(button).max_width(most).into(),
            None => iced_widget::container(button).into(),
        })
    };
    let mut wide = window(vec![made(None)?])?;
    let natural = found(&mut wide).texts.first().ok_or("no label")?.width;
    let mut window = window(vec![made(Some(natural - 4.0))?])?;
    let bare = window.shot(1.0);
    let _ = window.event(
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::ALT)),
        mouse::Cursor::Unavailable,
    );
    let lined = window.shot(1.0);
    let found = found(&mut window);
    let (_, button) = found.focusables.first().ok_or("no button")?;
    let right = button.x + button.width;
    let past = right.ceil() as u32;
    let mut ink_past = false;
    for y in button.y as u32..(button.y + button.height) as u32 {
        for x in past..past.saturating_add(4) {
            ink_past |= window.pixel(&lined, 1.0, x, y).ok_or("no pixel")? != [255, 255, 255];
        }
    }
    assert!(
        ink_past,
        "the label {natural} wide does not reach past {button:?}: the test proves nothing"
    );
    let changed = changed(&window, &bare, &lined)?;
    let row = changed.iter().map(|&(_, y)| y).max().ok_or("no line")?;
    let line: Vec<u32> = changed
        .iter()
        .filter(|&&(_, y)| y == row)
        .map(|&(x, _)| x)
        .collect();
    let end = line.iter().max().ok_or("no line")?;
    assert!(
        (*end as f32) < right - 2.0,
        "the line {line:?} ends inside {button:?} less 2"
    );
    assert!(
        line.len() > 1 && (*end as f32) >= right - 4.0,
        "the line {line:?} reaches the cut at {}",
        right - 2.0
    );
    Ok(())
}

/// Review 42, S4: a letter's last target that is no longer among its
/// owners is dropped and core asked again from none: after the third of
/// `&Save`, `&Send` and `&Sort` took Alt+S, `&Sort` gone, the next Alt+S
/// focuses `&Save`, the first.
#[test]
fn a_stale_last_control_starts_the_turns_again() -> TestResult {
    let r = kde();
    let made = |labels: &[(&str, &'static str)]| -> Result<El<'static>, crate::Unmapped> {
        let buttons = labels
            .iter()
            .map(|&(label, id)| button(&r, label, id, true))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(crate::widgets::window_scale(
            Some(1.0),
            iced_widget::Column::with_children(buttons),
        ))
    };
    let mut window = Window::new(
        made(&[("&Save", "save"), ("&Send", "send"), ("&Sort", "sort")])?,
        SIZE,
    )?;
    for _ in 0..3 {
        let _ = window.event(alt("s"), mouse::Cursor::Unavailable);
    }
    assert_eq!(window.focused(), Some(widget::Id::new("sort")), "Sort last");
    window.rebuild(made(&[("&Save", "save"), ("&Send", "send")])?);
    let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
    assert!(handled.captured, "taken");
    assert_eq!(window.focused(), Some(widget::Id::new("save")), "the first");
    Ok(())
}

/// Review 42, S4: under a theme whose mnemonics take no keys (adwaita's
/// `typography.mnemonic_underline`), a push button's Alt and letter is
/// nothing to it: nothing published, the key not taken.
#[test]
fn under_adwaita_a_buttons_letter_is_not_taken() -> TestResult {
    let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    assert!(
        !fonts::mnemonic_keys_active(r.typography.mnemonic_underline),
        "adwaita's mnemonics take no keys: the test proves nothing"
    );
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
    assert_eq!(handled.published, 0, "nothing published");
    assert!(!handled.captured, "the key goes on");
    Ok(())
}
