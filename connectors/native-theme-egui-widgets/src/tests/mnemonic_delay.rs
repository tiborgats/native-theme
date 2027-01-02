//! When the line under a label's mnemonic shows: by its mode and, where the theme states
//! `typography.mnemonic_delay_ms`, once Alt has been held that long (GNOME's 300 ms, GN-35,
//! GN-84.14); under the mode `Off` neither a line nor a key.

use super::*;

use std::cell::Cell;

use super::busy::repaint_delay;
use super::mnemonics::{lines_in, typed};

/// A window holding the button `&Apply` under a theme, its passes given their time.
struct Window {
    ctx: egui::Context,
    /// Whether egui was last told that Alt is held.
    alt: Cell<bool>,
    button: Cell<egui::Rect>,
    clicked: Cell<bool>,
    /// Whether the last pass left a typed letter in the input.
    left: Cell<bool>,
}

impl Window {
    /// The window under `theme`, two quiet passes in, before the time 1.
    fn new(theme: &NtTheme) -> Self {
        let window = Self {
            ctx: installed_still(theme),
            alt: Cell::new(false),
            button: Cell::new(egui::Rect::NOTHING),
            clicked: Cell::new(false),
            left: Cell::new(false),
        };
        let _ = window.pass((0.25, false), Vec::new());
        let _ = window.pass((0.5, false), Vec::new());
        window
    }

    /// One pass at `time` with `events`, Alt held or not (`alt`).
    fn pass(&self, (time, alt): (f64, bool), mut events: Vec<egui::Event>) -> egui::FullOutput {
        if self.alt.replace(alt) != alt {
            let modifiers = egui::Modifiers {
                alt,
                ..egui::Modifiers::NONE
            };
            events.insert(0, egui::Event::ModifiersChanged(modifiers));
        }
        let input = egui::RawInput { events, ..at(time) };
        pass(&self.ctx, input, |ui| {
            let response = ui.add(Button::mnemonic("&Apply"));
            self.button.set(response.rect);
            self.clicked.set(response.clicked());
            let typed = |e: &egui::Event| matches!(e, egui::Event::Text(_));
            self.left.set(ui.input(|i| i.events.iter().any(typed)));
        })
    }

    /// Whether the line shows in a pass at `time` with Alt held or not.
    fn line(&self, time: f64, alt: bool) -> bool {
        let out = self.pass((time, alt), Vec::new());
        !lines_in(&out, self.button.get()).is_empty()
    }
}

/// kde-breeze with its hinting read and `patch` laid over it.
fn breeze(patch: &str) -> NtTheme {
    hinted(patched_theme(Preset::KdeBreeze, patch))
}

/// Alt going down at the time 1 and held: the line waits for the stated 300 ms, goes at the
/// release, and waits anew at the next press, so a tap shows none (GN-84.14). Without the delay
/// stated, as in today's preset, it shows in the pass Alt goes down in. Were the delay not read,
/// the first rows under it would show a line; were the time not begun anew, the last.
#[test]
fn the_line_waits_for_the_stated_time_alt_is_held() {
    let passes = [
        // (time, Alt held, the line with the delay, without)
        (1.0, true, false, true),
        (1.2, true, false, true),
        (1.31, true, true, true),
        (1.6, true, true, true),
        (1.7, false, false, false),
        // a tap
        (2.0, true, false, true),
        (2.1, false, false, false),
        (2.35, true, false, true),
        (2.5, true, false, true),
        (2.66, true, true, true),
    ];
    let waits = Window::new(&breeze("[typography]\nmnemonic_delay_ms = 300\n"));
    let at_once = Window::new(&breeze(""));
    for (time, alt, with, without) in passes {
        assert_eq!(waits.line(time, alt), with, "300 ms: at {time}, Alt {alt}");
        assert_eq!(at_once.line(time, alt), without, "none: at {time}");
    }
}

/// While the line waits a pass is asked for at the end of the time, where nothing else asks for
/// one: without it the line would show only with the next movement of the pointer.
#[test]
fn a_pass_is_asked_for_when_the_line_is_due() -> TestResult {
    let window = Window::new(&breeze("[typography]\nmnemonic_delay_ms = 300\n"));
    let _ = window.pass((1.0, true), Vec::new());
    let waiting = window.pass((1.1, true), Vec::new());
    let delay = repaint_delay(&waiting)?;
    assert!(
        delay <= std::time::Duration::from_millis(200),
        "due in 200 ms, asked for in {delay:?}"
    );
    let _ = window.pass((1.31, true), Vec::new());
    let shown = window.pass((1.4, true), Vec::new());
    let delay = repaint_delay(&shown)?;
    assert!(
        delay > std::time::Duration::from_secs(1),
        "nothing to wait for, asked for in {delay:?}"
    );
    Ok(())
}

/// A label first laid while Alt is held shows its line by the time Alt went down, not by its own:
/// the button laid again at 1.5, the two passes before it without one.
#[test]
fn a_label_laid_late_waits_for_no_time_of_its_own() {
    let window = Window::new(&breeze("[typography]\nmnemonic_delay_ms = 300\n"));
    let empty = |time: f64, events: Vec<egui::Event>| {
        let input = egui::RawInput { events, ..at(time) };
        let _ = pass(&window.ctx, input, |ui| {
            let _ = ui.label("no mark");
        });
    };
    empty(
        1.0,
        vec![egui::Event::ModifiersChanged(egui::Modifiers::ALT)],
    );
    empty(1.2, Vec::new());
    window.alt.set(true);
    assert!(window.line(1.5, true), "Alt has been held for 500 ms");
}

/// The keys wait for no line: Alt and the letter in the pass Alt goes down in clicks the button.
/// Under `no_mnemonics` no line shows, Alt held or not, and the letter clicks nothing and goes on.
#[test]
fn the_keys_do_not_wait_and_off_has_neither_line_nor_key() {
    let waits = Window::new(&breeze("[typography]\nmnemonic_delay_ms = 300\n"));
    let (_, events) = typed('a', true, false);
    let _ = waits.pass((1.0, true), events.clone());
    assert!(waits.clicked.get(), "Alt+A before the line shows");

    let off = Window::new(&breeze(
        "[typography]\nmnemonic_underline = \"no_mnemonics\"\n",
    ));
    assert!(!off.line(1.0, true), "off: Alt down");
    assert!(!off.line(2.0, true), "off: Alt held");
    let _ = off.pass((2.1, true), events);
    assert!(!off.clicked.get(), "off: Alt+A");
    assert!(off.left.get(), "off: the letter goes on");
}
