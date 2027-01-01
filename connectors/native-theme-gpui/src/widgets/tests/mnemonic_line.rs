//! When the line under a label's mark shows, by
//! `typography.mnemonic_underline` and `typography.mnemonic_delay_ms`, in a
//! theme that leaves its place to gpui (`typography.mnemonic_line`
//! unstated).

use std::time::Duration;

use native_theme::{MnemonicUnderline, ResolvedTheme};

use super::scene_read::scene_underlines;
use super::*;

/// kde-breeze's theme with `mode` and `delay`, the line's place unstated.
fn theme(mode: Option<MnemonicUnderline>, delay: Option<u32>) -> ResolvedTheme {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.typography.mnemonic_underline = mode;
    r.typography.mnemonic_delay_ms = delay;
    r.typography.mnemonic_line = None;
    r
}

/// The push button `&Go` and the check box `&Wrap` read with mnemonics under
/// `r`, in a [`mnemonic_line_root`] beside the element that has the focus,
/// and how often the button was pressed.
fn labels<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
) -> (&'a mut VisualTestContext, Rc<Cell<usize>>) {
    let pressed = Rc::new(Cell::new(0));
    let count = pressed.clone();
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let build: Build = Box::new(move |window, _| {
        let count = count.clone();
        mnemonic_line_root(div(), window)
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| count.set(count.get() + 1)),
            )
            .child(Checkbox::new("wrap").label("&Wrap").mnemonics())
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, r, build);
    cx.update(|window, cx| anchor.focus(window, cx));
    redraw(cx);
    (cx, pressed)
}

/// Alt pressed or released. The window draws itself anew, as
/// [`mnemonic_line_root`] asks it to: no frame is drawn here, without which
/// the lines would stay as they were.
fn alt(cx: &mut VisualTestContext, down: bool) {
    cx.simulate_modifiers_change(Modifiers {
        alt: down,
        ..Modifiers::default()
    });
}

/// `ms` later, the window drawn anew only where it asked for it.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

fn lines(cx: &mut VisualTestContext) -> usize {
    cx.update(|window, _| scene_underlines(window).len())
}

/// Each mode, the lines at rest and with Alt held, and whether Alt and the
/// letter press the button: `Never` draws none and keeps the keys,
/// `NoMnemonics` (macOS) has neither, and a theme that states none changes
/// nothing.
#[gpui::test]
fn the_mode_says_when_the_line_and_the_keys_are(base: &mut TestAppContext) {
    for (mode, rest, held, acts) in [
        (Some(MnemonicUnderline::WhileAltHeld), 0, 2, 1),
        (Some(MnemonicUnderline::Always), 2, 2, 1),
        (Some(MnemonicUnderline::Never), 0, 0, 1),
        (Some(MnemonicUnderline::NoMnemonics), 0, 0, 0),
        (None, 0, 0, 0),
    ] {
        let mut app = base.new_app();
        let (cx, pressed) = labels(&mut app, &theme(mode, None));
        assert_eq!(lines(cx), rest, "{mode:?}: at rest");
        alt(cx, true);
        assert_eq!(lines(cx), held, "{mode:?}: Alt held");
        alt(cx, false);
        assert_eq!(lines(cx), rest, "{mode:?}: Alt released");
        activate_key(cx, "alt-g");
        cx.run_until_parked();
        assert_eq!(pressed.get(), acts, "{mode:?}: Alt+G");
    }
}

/// GN-35, GN-84.14: with a delay stated the lines show once Alt has been
/// down that long, go at its release, and a tap shows none; each hold waits
/// anew. Without the wait the first count would be 2, and with a wait the
/// release does not end the tap's line would come 300 ms after it. The keys
/// do not wait.
#[gpui::test]
fn the_line_waits_as_long_as_the_theme_says(cx: &mut TestAppContext) {
    let r = theme(Some(MnemonicUnderline::WhileAltHeld), Some(300));
    let (cx, pressed) = labels(cx, &r);
    alt(cx, true);
    assert_eq!(lines(cx), 0, "as Alt goes down");
    activate_key(cx, "alt-g");
    cx.run_until_parked();
    assert_eq!(pressed.get(), 1, "the key does not wait");
    after(cx, 299);
    assert_eq!(lines(cx), 0, "299 ms");
    after(cx, 1);
    assert_eq!(lines(cx), 2, "300 ms");
    alt(cx, false);
    assert_eq!(lines(cx), 0, "at the release");
    alt(cx, true);
    after(cx, 100);
    alt(cx, false);
    after(cx, 300);
    assert_eq!(lines(cx), 0, "a tap");
    alt(cx, true);
    after(cx, 299);
    assert_eq!(lines(cx), 0, "a new hold waits anew");
    after(cx, 1);
    assert_eq!(lines(cx), 2, "and shows then");
}

/// The line is under the marked character alone, in the text's box from its
/// left edge: under `&Wrap`, as wide as the `W` and not as the label.
#[gpui::test]
fn the_line_is_under_the_marked_character(cx: &mut TestAppContext) {
    let (cx, _) = labels(cx, &theme(Some(MnemonicUnderline::Always), None));
    let label = bounds(cx, "native-checkbox-label");
    let (scale, drawn) = cx.update(|window, _| (window.scale_factor(), scene_underlines(window)));
    let label = label.scale(scale);
    let line = drawn
        .iter()
        .find(|line| line.bounds.origin.y >= label.origin.y)
        .expect("the check box's line");
    assert!(
        (line.bounds.origin.x.0 - label.origin.x.0).abs() <= 1.0,
        "{line:?} in {label:?}"
    );
    assert!(
        line.bounds.size.width.0 > 0.0 && line.bounds.size.width.0 < label.size.width.0 / 2.0,
        "{line:?} in {label:?}"
    );
}
