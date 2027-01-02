//! When a tool tip's neighbour shows (`--button-pass --remaining
//! last-tooltips`): of two buttons with a tool tip each, the second is
//! reached some time after the first, whose tip showed, was left.

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_app_kit::{NSBezelStyle, NSButton, NSButtonType, NSControlSize, NSWindow};
use objc2_foundation::{NSPoint, NSSize};
use toml::{Table, Value};

use super::pump_for;
use super::trials::{close, move_to, tip_window, titled};
use crate::macos::buttons::last::Parts;
use crate::macos::buttons::remaining::text_reads;
use crate::macos::buttons::{Parking, Pass, park_text, timeline};
use crate::macos::{SETTLE_STEPS, control_common, ffi, ns};
use crate::out;

const CONTENT: NSSize = NSSize::new(400.0, 320.0);

/// The buttons: title, tool tip, origin.
const BUTTONS: [(&str, &str, NSPoint); 2] = [
    ("First", "First tip", NSPoint::new(60.0, 200.0)),
    ("Second", "Second tip", NSPoint::new(220.0, 200.0)),
];

/// The times between leaving the first button and reaching the second, in
/// milliseconds: none, those asked for, and one long after.
const AWAY_MS: [u64; 9] = [0, 300, 350, 400, 450, 500, 550, 600, 2000];
const ROUNDS: u32 = 2;

/// The cursor's rest off the buttons before a trial, how long a tip is
/// waited for, how long the first is left shown, and how long the tips are
/// watched once the second has shown.
const REST: Duration = Duration::from_secs(4);
const WAIT: Duration = Duration::from_secs(8);
const SHOWN: Duration = Duration::from_millis(500);
const AFTER: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(5);

/// The text and the alpha of a visible tool tip, "" for one without a text.
fn tip_text(pass: &Pass<'_>) -> Option<(String, f64)> {
    let tip = tip_window(pass.app)?;
    let root = tip.contentView().map(|c| ffi::superview(&c).unwrap_or(c));
    let text = root
        .and_then(|root| match text_reads(&root) {
            Value::Array(rows) => rows.iter().find_map(|row| {
                row.get("string_start")
                    .and_then(Value::as_str)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
            }),
            _ => None,
        })
        .unwrap_or_default();
    Some((text, tip.alphaValue()))
}

/// The tips as they change, each `[ms, text, alpha]` since `began`.
struct Watch<'a> {
    pass: &'a Pass<'a>,
    began: Instant,
    last: Option<(String, f64)>,
    changes: Vec<Value>,
}

impl Watch<'_> {
    fn ms(&self) -> f64 {
        self.began.elapsed().as_secs_f64() * 1000.0
    }

    /// Pump for `span`, or until a tip that says `text` is visible: when it
    /// was first seen.
    fn until(&mut self, span: Duration, text: Option<&str>) -> Option<f64> {
        let start = Instant::now();
        loop {
            let now = tip_text(self.pass);
            let ms = self.ms();
            if now != self.last {
                let (shown, alpha) = now
                    .clone()
                    .map_or_else(|| ("none".to_owned(), None), |(t, a)| (t, Some(a)));
                let mut change = vec![out::float(ms), out::text(shown)];
                change.extend(alpha.map(out::float));
                self.changes.push(out::array(change));
                self.last = now;
            }
            let seen = self.last.as_ref().map(|(t, _)| t.as_str());
            if text.is_some() && seen == text {
                return Some(ms);
            }
            if start.elapsed() >= span {
                return None;
            }
            pump_for(self.pass.app, POLL);
        }
    }
}

/// One time away, as the case's method says.
fn trial(
    pass: &Pass<'_>,
    window: &NSWindow,
    buttons: &[Retained<NSButton>],
    away: Duration,
) -> Result<Table, String> {
    let [first, second] = buttons else {
        return Err("there are no two buttons".to_owned());
    };
    let [first, second] = [first, second].map(|b| timeline::quartz_centre(pass, b));
    let park = pass.park_quartz(window, Parking::Events)?;
    let mut made = move_to(park);
    pump_for(pass.app, REST);
    if let Some(reason) = pass.posts_error(window, &[first, second, park], false) {
        return Err(reason);
    }
    let [(_, first_tip, _), (_, second_tip, _)] = BUTTONS;
    let mut t = Table::new();
    let mut watch = Watch {
        pass,
        began: Instant::now(),
        last: None,
        changes: Vec::new(),
    };
    let _ = watch.until(Duration::ZERO, None);
    if watch.last.is_some() {
        return Err("a tool tip is visible before the move".to_owned());
    }
    out::put(&mut t, "on_first_ms", out::float(watch.ms()));
    made &= move_to(first);
    let shown = watch
        .until(WAIT, Some(first_tip))
        .ok_or_else(|| format!("no first tool tip within {} ms", WAIT.as_millis()))?;
    out::put(&mut t, "first_shown_ms", out::float(shown));
    let _ = watch.until(SHOWN, None);
    out::put(&mut t, "off_first_ms", out::float(watch.ms()));
    if !away.is_zero() {
        made &= move_to(park);
        let _ = watch.until(away, None);
    }
    let on = watch.ms();
    out::put(&mut t, "on_second_ms", out::float(on));
    made &= move_to(second);
    let shown = watch.until(WAIT, Some(second_tip));
    if let Some(shown) = shown {
        out::put(&mut t, "second_shown_ms", out::float(shown));
        out::put(&mut t, "second_delay_ms", out::float(shown - on));
        let _ = watch.until(AFTER, None);
    }
    made &= move_to(park);
    out::put(&mut t, "changes", out::array(watch.changes));
    if !made {
        return Err("a mouse-moved CGEvent is NULL: not posted".to_owned());
    }
    if shown.is_none() {
        return Err(format!(
            "no second tool tip within {} ms: {}",
            WAIT.as_millis(),
            Value::Table(t)
        ));
    }
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-tooltips`.
pub(in crate::macos::buttons) fn tooltips_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match titled(pass, CONTENT) {
        Ok((window, content)) => {
            let buttons: Vec<Retained<NSButton>> = BUTTONS
                .iter()
                .map(|(title, tip, origin)| {
                    let b = NSButton::new(pass.mtm);
                    b.setButtonType(NSButtonType::MomentaryPushIn);
                    b.setBezelStyle(NSBezelStyle::Push);
                    b.setTitle(&ns(title));
                    b.setToolTip(Some(&ns(tip)));
                    control_common(&b, NSControlSize::Regular);
                    b.sizeToFit();
                    b.setFrameOrigin(*origin);
                    content.addSubview(&b);
                    b
                })
                .collect();
            let _ = pass.present(&window, &mut Table::new());
            pass.settle(&window, SETTLE_STEPS);
            for round in 1..=ROUNDS {
                for away in AWAY_MS {
                    parts.add(
                        &format!("away_{away}_{round}"),
                        trial(pass, &window, &buttons, Duration::from_millis(away)),
                    );
                }
            }
            close(&window);
        }
        Err(reason) => parts.add("window", Err(reason)),
    }
    parts.into_table(format!(
        "a titled window ({} x {} pt) with two push buttons whose tool tips are {:?}; per time away of {AWAY_MS:?} ms and round (away_<ms>_<round>): the cursor left at the park point ({}) for {} ms, warped onto the first button's centre with a mouse-moved (on_first_ms), the run loop pumped until a visible window of NSApp whose class name holds ToolTip says the first tip (first_shown_ms), {} ms later moved off to the park point (off_first_ms; with 0 straight to the second button), after the time away moved onto the second button (on_second_ms) and its tip waited for (second_shown_ms; second_delay_ms the time between); changes: the visible tip every {} ms, each that differs from the one before as [ms, its text or none, its alphaValue]. The posted times are the main thread's, the time away is as long as the pump made it",
        CONTENT.width,
        CONTENT.height,
        BUTTONS.map(|(_, tip, _)| tip),
        park_text(Parking::Events),
        REST.as_millis(),
        SHOWN.as_millis(),
        POLL.as_millis(),
    ))
}
