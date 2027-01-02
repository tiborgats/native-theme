use iced_core::keyboard::Modifiers;
use iced_core::widget;
use native_theme::WidgetState;

use super::*;
use crate::Mapped;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::{Button, ButtonKind, Checkbox, Checked, Radio};

mod mode;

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

/// A text field of kde-breeze named `id`, taking input where `enabled`.
fn field(r: &ResolvedTheme, id: &'static str, enabled: bool) -> Mapped<El<'static>> {
    let field = crate::widgets::TextField::new(r, "", "")?.id(widget::Id::new(id));
    Ok(if enabled {
        field.on_input(|_| ()).into()
    } else {
        field.into()
    })
}

/// The window's focus given to the widget named `id`.
fn focus(window: &mut Window<'_>, id: &'static str) {
    let mut focus = widget::operation::focusable::focus(widget::Id::new(id));
    window.operate(&mut focus);
}

/// K619, K657: a group box's letter gives the focus to its first child
/// that takes it, a text in front passed over, nothing clicked; a group box
/// whose first focusable child is disabled, or that holds none, changes
/// nothing and takes the key; a disabled group box takes no letter.
#[test]
fn a_group_boxs_letter_focuses_its_first_child() -> TestResult {
    let r = kde();
    let boxed = |title: &str, children: Vec<El<'static>>, state| {
        crate::widgets::group_box_mnemonic(
            &r,
            state,
            title,
            iced_widget::Column::with_children(children),
        )
    };
    let none = WidgetState::NONE;
    let mut window = window(vec![
        button(&r, "Save", "save", true)?,
        boxed(
            "&Appearance",
            vec![
                iced_widget::text("Size").into(),
                field(&r, "size", true)?,
                field(&r, "name", true)?,
            ],
            none,
        )?,
        boxed(
            "&Fonts",
            vec![field(&r, "font", false)?, field(&r, "weight", true)?],
            none,
        )?,
        boxed("&Empty", vec![iced_widget::text("-").into()], none)?,
        boxed("&Off", vec![field(&r, "off", true)?], WidgetState::DISABLED)?,
    ])?;
    focus(&mut window, "save");
    let handled = window.event(alt("a"), mouse::Cursor::Unavailable);
    assert!(handled.captured, "Alt+A taken");
    assert_eq!(handled.published, 0, "Alt+A: nothing clicked");
    assert_eq!(window.focused(), Some(widget::Id::new("size")), "Alt+A");
    for key in ["f", "e"] {
        let handled = window.event(alt(key), mouse::Cursor::Unavailable);
        assert!(handled.captured, "Alt+{key} taken");
        assert_eq!(
            window.focused(),
            Some(widget::Id::new("size")),
            "Alt+{key}: nothing changes"
        );
    }
    let handled = window.event(alt("o"), mouse::Cursor::Unavailable);
    assert_eq!(
        handled.published, 1,
        "a disabled box's letter goes on, to the focused field (K626)"
    );
    assert_eq!(window.focused(), Some(widget::Id::new("size")), "Alt+O");
    Ok(())
}

/// K650: a group box that can be checked toggles and takes the focus on its
/// turn where a push button shares its letter, which takes the focus alone.
#[test]
fn a_checkable_group_box_toggles_on_its_turn() -> TestResult {
    let r = kde();
    let title = |checked| {
        crate::widgets::group_box_checkable(&r, "&Gamma", checked, Some(|_| ()), |_| {
            iced_widget::text("-")
        })
    };
    let mut window = window(vec![title(true)?, button(&r, "&Go", "go", true)?])?;
    for (published, focused) in [(1, None), (0, Some("go")), (1, None)] {
        let handled = window.event(alt("g"), mouse::Cursor::Unavailable);
        assert_eq!(handled.published, published, "{focused:?}");
        assert_eq!(window.focused(), focused.map(widget::Id::new));
    }
    Ok(())
}

/// K620, K658: a label's letter gives the focus to its buddy, laid before
/// the label or after it; a disabled buddy, or one not in the window, takes
/// nothing, the key taken; a label and a push button sharing a letter take
/// their turns, the label's the focus to its buddy (K652).
#[test]
fn a_labels_letter_focuses_its_buddy() -> TestResult {
    let r = kde();
    let label = |text: &str, buddy: &'static str| -> El<'static> {
        MnemonicLine::new(&r, &r.typography.body, text).buddy(widget::Id::new(buddy))
    };
    let mut window = window(vec![
        field(&r, "name", true)?,
        label("&Name:", "name"),
        label("&Code:", "code"),
        field(&r, "code", false)?,
        label("&Gone:", "gone"),
        label("&Mail:", "mail"),
        field(&r, "mail", true)?,
        button(&r, "&More", "more", true)?,
    ])?;
    let handled = window.event(alt("n"), mouse::Cursor::Unavailable);
    assert!(handled.captured, "Alt+N taken");
    assert_eq!(window.focused(), Some(widget::Id::new("name")), "Alt+N");
    for key in ["c", "g"] {
        let handled = window.event(alt(key), mouse::Cursor::Unavailable);
        assert!(handled.captured, "Alt+{key} taken");
        assert_eq!(
            window.focused(),
            Some(widget::Id::new("name")),
            "Alt+{key}: nothing changes"
        );
    }
    for want in ["mail", "more", "mail"] {
        let handled = window.event(alt("m"), mouse::Cursor::Unavailable);
        assert!(handled.captured, "Alt+M taken");
        assert_eq!(handled.published, 0, "Alt+M: nothing clicked");
        assert_eq!(window.focused(), Some(widget::Id::new(want)), "Alt+M");
    }
    Ok(())
}

/// K624, K649, K678: a tab's letter chooses its tab, the focus kept; the
/// current tab's takes the key and chooses nothing; a disabled bar's tabs
/// take no letter.
#[test]
fn a_tabs_letter_chooses_its_tab() -> TestResult {
    use std::rc::Rc;
    let r = kde();
    type Made = (Window<'static>, Rc<Cell<Option<usize>>>);
    let made = |enabled: bool| -> Result<Made, Box<dyn std::error::Error>> {
        let chosen = Rc::new(Cell::new(None));
        let told = Rc::clone(&chosen);
        let style = r.tab.label(WidgetState::NONE);
        let labels = ["&General", "&Advanced"]
            .map(|label| MnemonicLine::new(&r, &style, label))
            .to_vec();
        let bar = crate::widgets::TabBar::mnemonic(&r, labels, 0, move |index| {
            told.set(Some(index));
        })?
        .enabled(enabled);
        let window = window(vec![button(&r, "Save", "save", true)?, bar.into()])?;
        Ok((window, chosen))
    };
    let (mut window, chosen) = made(true)?;
    focus(&mut window, "save");
    let handled = window.event(alt("a"), mouse::Cursor::Unavailable);
    assert!(handled.captured, "Alt+A taken");
    assert_eq!(chosen.get(), Some(1), "Advanced chosen");
    assert_eq!(
        window.focused(),
        Some(widget::Id::new("save")),
        "focus kept"
    );
    chosen.set(None);
    let handled = window.event(alt("g"), mouse::Cursor::Unavailable);
    assert!(handled.captured, "Alt+G taken");
    assert_eq!(chosen.get(), None, "the current tab: nothing chosen");
    let (mut window, chosen) = made(false)?;
    let handled = window.event(alt("a"), mouse::Cursor::Unavailable);
    assert!(!handled.captured, "a disabled bar's letter goes on");
    assert_eq!(chosen.get(), None);
    Ok(())
}

/// Review 42, S4: under a theme whose mnemonics take no keys
/// (`typography.mnemonic_underline` `NoMnemonics`), a push button's Alt and
/// letter is nothing to it: nothing published, the key not taken.
#[test]
fn a_buttons_letter_is_not_taken_where_mnemonics_take_no_keys() -> TestResult {
    let mut r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    r.typography.mnemonic_underline = Some(native_theme::MnemonicUnderline::NoMnemonics);
    assert!(!fonts::mnemonic_keys_active(
        r.typography.mnemonic_underline
    ));
    let mut window = window(vec![button(&r, "&Save", "save", true)?])?;
    let handled = window.event(alt("s"), mouse::Cursor::Unavailable);
    assert_eq!(handled.published, 0, "nothing published");
    assert!(!handled.captured, "the key goes on");
    Ok(())
}

/// A control in an overlay (`iced_aw`'s `ContextMenu` here, opened by a
/// right click) is one of the window's controls
/// (`fonts::mnemonic_in_window`): Alt and its letter alone click it, though
/// iced hands the overlay the press first; sharing its letter with a
/// control under it, the two take the focus in turn, the window's first.
#[cfg(feature = "iced_aw")]
#[test]
fn a_control_in_an_overlay_takes_its_letter() -> TestResult {
    use crate::widgets::drop_down::tests::send_told;
    let r = kde();
    let made =
        |base: &str, inside: &'static str| -> Result<Window<'static>, Box<dyn std::error::Error>> {
            let _ = button(&r, inside, "inside", true)?;
            let theme = r.clone();
            let underlay = iced_widget::container(iced_widget::Space::new())
                .width(200.0)
                .height(100.0);
            let menu = iced_aw::widget::ContextMenu::new(underlay, move || {
                button(&theme, inside, "inside", true)
                    .unwrap_or_else(|_| iced_widget::text("unmapped").into())
            });
            let mut window = window(vec![button(&r, base, "base", true)?, menu.into()])?;
            let point = Point::new(100.0, 80.0);
            let at = mouse::Cursor::Available(point);
            for event in [
                mouse::Event::CursorMoved { position: point },
                mouse::Event::ButtonPressed(mouse::Button::Right),
                mouse::Event::ButtonReleased(mouse::Button::Right),
            ] {
                let _ = send_told(&mut window, Event::Mouse(event), at);
            }
            Ok(window)
        };
    let mut window = made("Save", "&Copy")?;
    let (captured, told) = send_told(&mut window, alt("c"), mouse::Cursor::Unavailable);
    assert!(captured, "Alt+C taken");
    assert_eq!(told, 1, "Copy clicked");
    let mut window = made("&Save", "&Send")?;
    let (captured, told) = send_told(&mut window, alt("s"), mouse::Cursor::Unavailable);
    assert!(captured && told == 0, "Alt+S: the base's Save focused");
    assert_eq!(
        window.focused(),
        Some(widget::Id::new("base")),
        "Save first"
    );
    let (captured, told) = send_told(&mut window, alt("s"), mouse::Cursor::Unavailable);
    assert!(captured && told == 0, "Alt+S again: Send focused");
    assert_eq!(window.focused(), None, "the base's Save has lost it");
    assert_eq!(
        focused_over(&mut window),
        Some(widget::Id::new("inside")),
        "the focus gone to the overlay's Send"
    );
    Ok(())
}

/// The control of `window`'s overlay that holds the focus.
#[cfg(feature = "iced_aw")]
fn focused_over(window: &mut Window<'_>) -> Option<widget::Id> {
    let viewport = Rectangle::with_size(window.size);
    let mut overlay = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    )?;
    let overlay = overlay.as_overlay_mut();
    let node = overlay.layout(&window.renderer, window.size);
    let mut find = widget::operation::focusable::find_focused();
    overlay.operate(
        Layout::new(&node),
        &window.renderer,
        &mut widget::operation::black_box(&mut find),
    );
    match Operation::finish(&find) {
        widget::operation::Outcome::Some(id) => Some(id),
        _ => None,
    }
}

/// `events` handed to `window` in one batch, as iced_runtime 0.14's
/// `UserInterface::update` hands them: each to the overlay first, then each
/// the overlay did not capture to the window's widgets, the same events in
/// both passes. The messages published.
#[cfg(feature = "iced_aw")]
fn batch(window: &mut Window<'_>, events: &[Event]) -> usize {
    use iced_core::clipboard;

    let viewport = Rectangle::with_size(window.size);
    let cursor = mouse::Cursor::Unavailable;
    let mut messages: Vec<()> = Vec::new();
    let mut captured = Vec::new();
    if let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        for event in events {
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(
                event,
                Layout::new(&node),
                cursor,
                &window.renderer,
                &mut clipboard::Null,
                &mut shell,
            );
            captured.push(shell.is_event_captured());
        }
    }
    for (nth, event) in events.iter().enumerate() {
        if captured.get(nth).copied().unwrap_or(false) {
            continue;
        }
        let mut shell = Shell::new(&mut messages);
        window.element.as_widget_mut().update(
            &mut window.tree,
            event,
            Layout::new(&window.node),
            cursor,
            &window.renderer,
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
    }
    messages.len()
}

/// Review 44, M1: two Alt+C presses in one batch, the overlay's `&Copy`
/// marking the letter, click it once each, and the Down after them clicks
/// nothing: no press held back is lost, and no mark outlives its press.
#[cfg(feature = "iced_aw")]
#[test]
fn two_held_presses_in_one_batch_click_once_each() -> TestResult {
    let r = kde();
    let theme = r.clone();
    let underlay = iced_widget::container(iced_widget::Space::new())
        .width(200.0)
        .height(100.0);
    let menu = iced_aw::widget::ContextMenu::new(underlay, move || {
        button(&theme, "&Copy", "inside", true)
            .unwrap_or_else(|_| iced_widget::text("unmapped").into())
    });
    let mut window = window(vec![button(&r, "Save", "base", true)?, menu.into()])?;
    let point = Point::new(100.0, 80.0);
    let at = mouse::Cursor::Available(point);
    for event in [
        mouse::Event::CursorMoved { position: point },
        mouse::Event::ButtonPressed(mouse::Button::Right),
        mouse::Event::ButtonReleased(mouse::Button::Right),
    ] {
        let _ = crate::widgets::drop_down::tests::send_told(&mut window, Event::Mouse(event), at);
    }
    assert_eq!(
        batch(&mut window, &[alt("c"), alt("c")]),
        2,
        "Copy clicked twice"
    );
    let down = crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        None,
        false,
        Modifiers::empty(),
    );
    assert_eq!(batch(&mut window, &[down]), 0, "Down clicks nothing");
    Ok(())
}

/// Review 45, minor 3: a press an overlay held that its window never asked
/// for (an overlay outside the window took it) is not the window's once
/// another event lies at its address: the later event is not handed to the
/// overlays again, and the same press there still is.
#[test]
fn a_press_left_held_is_not_another_event_at_its_address() {
    const WINDOW: usize = 7;
    let mut event = alt("c");
    let press = std::ptr::from_ref(&event).addr();
    HELD.with(|held| {
        held.borrow_mut().push(Held {
            press,
            window: WINDOW,
            event: event.clone(),
        });
    });
    event = crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Character("a".into()),
        Some("a"),
        false,
        Modifiers::empty(),
    );
    assert!(!deferred(&event, WINDOW), "a typed letter at the address");
    event = alt("c");
    assert!(deferred(&event, WINDOW), "the press held there");
    assert!(!deferred(&event, WINDOW), "asked once");
}

/// iced's own runtime over `element` under a `window_scale`.
#[cfg(feature = "iced_aw")]
type Ui<'a> = iced_test::Simulator<'a, (), iced_core::Theme, iced::Renderer>;

#[cfg(feature = "iced_aw")]
fn ui_of(element: El<'_>) -> Ui<'_> {
    iced_test::Simulator::with_size(
        iced_core::Settings::default(),
        SIZE,
        crate::widgets::window_scale(Some(1.0), element),
    )
}

/// The keys and the presses handed over an open menu: Escape, a letter, Alt
/// and a letter, Tab, a right press and a turn of the wheel, a left press.
#[cfg(feature = "iced_aw")]
fn handed() -> Vec<(&'static str, Event)> {
    use keyboard::key::Named;
    let named = |key| {
        crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Named(key),
            None,
            false,
            Modifiers::empty(),
        )
    };
    let letter = crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Character("c".into()),
        Some("c"),
        false,
        Modifiers::empty(),
    );
    let wheel = mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 };
    vec![
        ("Escape", named(Named::Escape)),
        ("a letter", letter),
        ("Alt and a letter", alt("c")),
        ("Tab", named(Named::Tab)),
        (
            "a right press",
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ),
        (
            "the wheel",
            Event::Mouse(mouse::Event::WheelScrolled { delta: wheel }),
        ),
        (
            "a left press",
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        ),
    ]
}

/// The pointer moved onto the text `on`.
#[cfg(feature = "iced_aw")]
fn move_onto(ui: &mut Ui<'_>, on: &str) -> TestResult {
    let position = ui.find(on)?.bounds().center();
    ui.point_at(position);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    Ok(())
}

/// A menu bar as an application builds `iced_aw`'s: two titles, whose menus
/// each hold rows with submenus, one of them two deep.
#[cfg(feature = "iced_aw")]
fn raw_bar() -> El<'static> {
    use iced_aw::menu::{Item, Menu, MenuBar};
    let row = |text: &'static str| {
        iced_widget::container(iced_widget::text(text))
            .width(80.0)
            .height(20.0)
    };
    let menu = |rows| Menu::new(rows).width(100.0);
    let deep = menu(vec![Item::new(row("Deep"))]);
    let recent = menu(vec![
        Item::new(row("One")),
        Item::with_menu(row("More"), deep),
    ]);
    let export = menu(vec![Item::new(row("Picture"))]);
    let file = menu(vec![
        Item::new(row("Open")),
        Item::with_menu(row("Recent"), recent),
        Item::with_menu(row("Export"), export),
    ]);
    let zoom = menu(vec![Item::new(row("In"))]);
    let view = menu(vec![Item::with_menu(row("Zoom"), zoom)]);
    MenuBar::new(vec![
        Item::with_menu(row("File"), file),
        Item::with_menu(row("View"), view),
    ])
    .into()
}

/// `iced_aw` 0.14.1's open menu bar indexes the tree of each submenu as an
/// operation goes through it, one never opened too, which has none: no key
/// and no press handed over an open menu of an application's own `MenuBar`
/// ends in that, nor an operation of iced's own runtime, with the submenus
/// unopened, the first open or the last. A row of the open menu is still
/// found.
#[cfg(feature = "iced_aw")]
#[test]
fn keys_over_an_applications_open_menu_bar_do_not_panic() -> TestResult {
    let ways: [&[&str]; 4] = [&[], &["Recent"], &["Recent", "More"], &["Export"]];
    for way in ways {
        for (what, event) in handed() {
            let mut ui = ui_of(raw_bar());
            move_onto(&mut ui, "File")?;
            let _ = ui.simulate(iced_test::simulator::click());
            assert!(ui.find("Open").is_ok(), "the menu is open");
            for row in way {
                if ui.find(*row).is_ok() {
                    move_onto(&mut ui, row)?;
                }
            }
            let _ = ui.simulate([event]);
            let found = ui.find("File").is_ok();
            assert!(found, "{way:?}, {what}: the bar's title");
        }
    }
    Ok(())
}

/// The same of the menus [`crate::widgets::menu`] builds, the bar's and a
/// context menu's, under kde-breeze and under adwaita, whose menus take no
/// key of ours.
#[cfg(feature = "iced_aw")]
#[test]
fn keys_over_our_open_menus_do_not_panic() -> TestResult {
    use crate::widgets::menu::{self, Entry};
    for preset in [
        native_theme::Preset::KdeBreeze,
        native_theme::Preset::Adwaita,
    ] {
        let r = native_theme::Theme::preset(preset).resolve(&native_theme::ThemeContext::light());
        let entries = || -> Vec<Entry<'static, (), iced::Renderer>> {
            vec![
                Entry::new(&r, "Open").on_press_maybe(Some(())),
                Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "One")]),
                Entry::new(&r, "Export").submenu(vec![Entry::new(&r, "Picture")]),
            ]
        };
        for (what, event) in handed() {
            let bar = menu::bar(&r, vec![(iced_widget::text("File").into(), entries())])?;
            let mut ui = ui_of(bar);
            move_onto(&mut ui, "File")?;
            let _ = ui.simulate(iced_test::simulator::click());
            let _ = ui.find("no such text");
            let _ = ui.simulate([event.clone()]);
            assert!(ui.find("File").is_ok(), "{preset:?}, {what}: the title");
            let under = iced_widget::container(iced_widget::text("Under"))
                .width(200.0)
                .height(100.0);
            let mut ui = ui_of(menu::context(&r, under, entries(), Vec::new())?.into());
            move_onto(&mut ui, "Under")?;
            let _ = ui.simulate([
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
            ]);
            let _ = ui.find("no such text");
            let _ = ui.simulate([event]);
            assert!(ui.find("Under").is_ok(), "{preset:?}, {what}: the area");
        }
    }
    Ok(())
}

/// `iced_aw` 0.14.1's `ContextMenu` goes, open, through its content laid out
/// as the widget under it is, which a content of more levels does not
/// survive: none of the keys and presses over an application's own ends in
/// that, whichever widget holds it, and the widget under the menu is found.
#[cfg(feature = "iced_aw")]
#[test]
fn keys_over_an_applications_open_context_menu_do_not_panic() -> TestResult {
    let r = kde();
    let menu = || -> El<'static> {
        iced_aw::widget::ContextMenu::new(iced_widget::text("Under"), || {
            let copy = iced_widget::button(iced_widget::text("Copy"));
            iced_widget::container(iced_widget::Column::with_children(vec![copy.into()])).into()
        })
        .into()
    };
    for (what, event) in handed() {
        let mut ui = ui_of(menu());
        move_onto(&mut ui, "Under")?;
        let _ = ui.simulate([
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
        ]);
        assert!(ui.find("Copy").is_ok(), "the menu is open");
        let _ = ui.simulate([event]);
        assert!(ui.find("Under").is_ok(), "{what}");
    }
    // Without a `window_scale`: the widgets that go through what they hold
    // of their own accord, as the dialog opens, the row is disabled and the
    // field under a ring has an event.
    type Holder<'a> = Box<dyn Fn(bool) -> Mapped<El<'static>> + 'a>;
    let holders: [(&str, Holder<'_>); 3] = [
        (
            "a dialog's window",
            Box::new(|changed| {
                let content = iced_widget::text("Content");
                Ok(crate::widgets::Dialog::new(&r, menu(), content)?
                    .open(changed)
                    .into())
            }),
        ),
        (
            "a row",
            Box::new(|changed| {
                let row = crate::widgets::ListRow::new(menu()).enabled(!changed);
                Ok(crate::widgets::List::new(&r, vec![row], None, |_| ())?.into())
            }),
        ),
        ("a ring", Box::new(|_| crate::focus_ring(&r, 0.0, menu()))),
    ];
    for (holder, build) in holders {
        let mut window = Window::new(build(false)?, SIZE)?;
        let on = mouse::Cursor::Available(Point::new(20.0, 14.0));
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
        let _ = window.event(press, on);
        // A row opens its control's menu and shows no overlay of it.
        assert!(
            holder == "a row" || crate::widgets::drop_down::tests::list(&mut window).is_some(),
            "{holder}: the menu is open"
        );
        window.rebuild(build(true)?);
        window.a_while_later();
        let _ = window.event(alt("c"), on);
    }
    Ok(())
}

/// `under`, and below it `below` in an overlay of its own, as `iced_aw`'s
/// `DropDown` keeps its expanded one (iced_aw 0.14.1
/// `src/widget/drop_down.rs`), whose feature this crate does not turn on:
/// the operation goes through `below` as laid out, and an overlay of
/// `below`'s own is never shown.
#[cfg(feature = "iced_aw")]
pub(crate) struct Expanded {
    pub(crate) under: El<'static>,
    pub(crate) below: El<'static>,
}

#[cfg(feature = "iced_aw")]
impl iced_core::Widget<(), iced_core::Theme, iced::Renderer> for Expanded {
    fn children(&self) -> Vec<iced_core::widget::Tree> {
        vec![
            iced_core::widget::Tree::new(&self.under),
            iced_core::widget::Tree::new(&self.below),
        ]
    }

    fn diff(&self, tree: &mut iced_core::widget::Tree) {
        tree.diff_children(&[&self.under, &self.below]);
    }

    fn size(&self) -> Size<iced_core::Length> {
        self.under.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut iced_core::widget::Tree,
        renderer: &iced::Renderer,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        let under = self.under.as_widget_mut();
        under.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut iced_core::widget::Tree,
        layout: iced_core::Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let under = self.under.as_widget_mut();
        under.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn draw(
        &self,
        _: &iced_core::widget::Tree,
        _: &mut iced::Renderer,
        _: &iced_core::Theme,
        _: &iced_core::renderer::Style,
        _: iced_core::Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut iced_core::widget::Tree,
        layout: iced_core::Layout<'b>,
        _: &iced::Renderer,
        _: &Rectangle,
        _: iced_core::Vector,
    ) -> Option<iced_core::overlay::Element<'b, (), iced_core::Theme, iced::Renderer>> {
        let bounds = layout.bounds();
        Some(iced_core::overlay::Element::new(Box::new(Below {
            content: &mut self.below,
            tree: &mut tree.children[1],
            at: Point::new(bounds.x, bounds.y + bounds.height),
        })))
    }
}

/// The overlay of an [`Expanded`].
#[cfg(feature = "iced_aw")]
struct Below<'a> {
    content: &'a mut El<'static>,
    tree: &'a mut iced_core::widget::Tree,
    at: Point,
}

#[cfg(feature = "iced_aw")]
impl iced_core::Overlay<(), iced_core::Theme, iced::Renderer> for Below<'_> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> iced_core::layout::Node {
        let limits = iced_core::layout::Limits::new(Size::ZERO, bounds);
        let content = self.content.as_widget_mut();
        content
            .layout(self.tree, renderer, &limits)
            .move_to(self.at)
    }

    fn draw(
        &self,
        _: &mut iced::Renderer,
        _: &iced_core::Theme,
        _: &iced_core::renderer::Style,
        _: iced_core::Layout<'_>,
        _: mouse::Cursor,
    ) {
    }

    fn update(
        &mut self,
        event: &Event,
        layout: iced_core::Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced_core::Clipboard,
        shell: &mut iced_core::Shell<'_, ()>,
    ) {
        let (content, view) = (self.content.as_widget_mut(), layout.bounds());
        content.update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &view,
        );
    }

    fn operate(
        &mut self,
        layout: iced_core::Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(self.tree, layout, renderer, operation);
    }
}

/// The same where the menu lies inside another overlay, whose operation goes
/// through the open menu as it stands: a menu bar's row, a list below a
/// button, another context menu's content. The key or the press comes over
/// the open menu, and in one batch with the press that opens it, as iced
/// hands the events of one frame. What the window shows under its overlays
/// is found meanwhile, the row in the overlay before.
#[cfg(feature = "iced_aw")]
#[test]
fn keys_over_a_context_menu_in_another_overlay_do_not_panic() -> TestResult {
    use iced_aw::menu::{Item, Menu, MenuBar};
    use iced_aw::widget::ContextMenu;
    fn row() -> El<'static> {
        ContextMenu::new(iced_widget::text("Open"), || {
            iced_widget::container(iced_widget::text("Copy")).into()
        })
        .into()
    }
    type Holder = (&'static str, fn() -> El<'static>);
    let holders: [Holder; 3] = [
        ("a bar's row", || {
            let menu = Menu::new(vec![Item::new(row())]).width(100.0);
            MenuBar::new(vec![Item::with_menu(iced_widget::text("Under"), menu)]).into()
        }),
        ("a list below", || {
            let under = iced_widget::text("Under").into();
            El::new(Expanded {
                under,
                below: row(),
            })
        }),
        ("a context menu", || {
            ContextMenu::new(iced_widget::text("Under"), row).into()
        }),
    ];
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    for (holder, build) in holders {
        for (what, event) in handed() {
            for at_once in [false, true] {
                let what = format!("{holder}, {what}, at once {at_once}");
                let mut ui = ui_of(build());
                move_onto(&mut ui, "Under")?;
                match holder {
                    "a bar's row" => {
                        let _ = ui.simulate(iced_test::simulator::click());
                    }
                    "a context menu" => {
                        let _ = ui.simulate([right.clone()]);
                    }
                    _ => {}
                }
                move_onto(&mut ui, "Open")?;
                if at_once {
                    let _ = ui.simulate([right.clone(), event.clone()]);
                } else {
                    let _ = ui.simulate([right.clone()]);
                    assert!(ui.find("Open").is_err(), "{what}: the overlay left out");
                    let _ = ui.simulate([event.clone()]);
                }
                assert!(ui.find("Under").is_ok(), "{what}: the window's own");
            }
        }
    }
    Ok(())
}

/// `iced_aw`'s other overlays an operation goes through, its date, time and
/// colour picker, take every one of the keys and the presses open, the
/// clock with and without its seconds and its half days.
#[cfg(feature = "iced_aw")]
#[test]
fn keys_over_an_open_picker_do_not_panic() -> TestResult {
    let under = || iced_widget::text("Under");
    let pickers = || -> Vec<(&str, El<'static>)> {
        let date = iced_aw::date_picker::Date::from_ymd(2024, 2, 29);
        let time = iced_aw::time_picker::Time::default;
        vec![
            (
                "date",
                iced_aw::DatePicker::new(true, date, under(), (), |_| ()).into(),
            ),
            (
                "time",
                iced_aw::TimePicker::new(true, time(), under(), (), |_| ()).into(),
            ),
            (
                "time of 24 hours with seconds",
                iced_aw::TimePicker::new(true, time(), under(), (), |_| ())
                    .use_24h()
                    .show_seconds()
                    .into(),
            ),
            (
                "colour",
                iced_aw::ColorPicker::new(true, iced_core::Color::BLACK, under(), (), |_| ())
                    .into(),
            ),
        ]
    };
    for (what, event) in handed() {
        for (picker, element) in pickers() {
            let mut ui = ui_of(element);
            let _ = ui.simulate([event.clone()]);
            assert!(ui.find("Under").is_ok(), "{picker}, {what}");
        }
    }
    Ok(())
}

/// A control in an overlay takes its letter after a menu bar beside it was
/// opened and closed.
#[cfg(feature = "iced_aw")]
#[test]
fn an_overlays_letter_is_taken_after_a_menu_was_open() -> TestResult {
    let r = kde();
    let theme = r.clone();
    let under = iced_widget::container(iced_widget::text("Under"))
        .width(200.0)
        .height(100.0);
    let menu = iced_aw::widget::ContextMenu::new(under, move || {
        button(&theme, "&Copy", "inside", true)
            .unwrap_or_else(|_| iced_widget::text("unmapped").into())
    });
    let column = iced_widget::Column::with_children(vec![raw_bar(), menu.into()]);
    let mut ui = ui_of(column.into());
    move_onto(&mut ui, "File")?;
    let _ = ui.simulate(iced_test::simulator::click());
    assert!(ui.find("Recent").is_ok(), "the menu is open");
    ui.point_at(Point::new(350.0, 250.0));
    let _ = ui.simulate(iced_test::simulator::click());
    assert!(ui.find("Recent").is_err(), "the menu is closed");
    move_onto(&mut ui, "Under")?;
    let _ = ui.simulate([
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]);
    let _ = ui.simulate([alt("c")]);
    assert_eq!(ui.into_messages().count(), 1, "Copy clicked");
    Ok(())
}
