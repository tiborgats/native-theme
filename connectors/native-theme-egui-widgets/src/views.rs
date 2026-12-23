//! The pointer's rules of KDE's item views that the table and the side bar share, read under
//! real input (probe Q6, `kde-measure/batch/q6-rows.md`; probes Q10 and Q11, the double click's
//! pairing). [`Presses`] pairs presses by the rule the table and the side bar tell a double
//! click by, for an application's own view that does as KDE's.

use native_theme_egui::egui;
use native_theme_egui::native_theme::UiTimings;

/// How far, in points on each axis, a second press may lie from the first and still make a
/// double click (K505: `QStyle`'s `mouseDoubleClickDistance` 5; 4 and 5 px to the right a
/// double click, 6 px and more none; K541, K542: across and down apart, not a straight line).
const DOUBLE_CLICK_DISTANCE: f32 = 5.0;

/// How long, in seconds, the wait a press on a row starts lasts: the theme's
/// [`UiTimings::row_reveal_wait_ms`], the double-click interval and 100 ms (K503); none where
/// the theme states no interval.
pub(crate) fn reveal_wait(timings: &UiTimings) -> Option<f64> {
    timings
        .row_reveal_wait_ms()
        .map(|ms| std::time::Duration::from_millis(ms.into()).as_secs_f64())
}

/// When the wait a press at `press` starts ends, `wait` seconds long ([`reveal_wait`]).
pub(crate) fn reveal_at(press: f64, wait: f64) -> f64 {
    press + wait
}

/// Asks the scroll area round a view to show `rect`, the row of `response`, as little as shows
/// it, its edge at the edge of the view `view` as KDE's view stands (kde-more.md K298), as egui
/// asks for a rectangle in view (`Ui::scroll_to_rect` without an alignment): up where the row
/// begins above the view and ends above its bottom, down where it ends below the view and begins
/// below its top, else not at all; a row taller than the view with its top at the view's top,
/// from above and from below, where it stands elsewhere (K540), where egui would show its
/// bottom from above and leave it where it overlaps the view. egui keeps `spacing`, its
/// content's `item_spacing.y`, between the rectangle and the view's edge it scrolls it to
/// (egui-0.38.0 `src/containers/scroll_area.rs`, `Prepared::end`): the rectangle asked is moved
/// by as much into the view.
pub(crate) fn scroll_to_row(
    response: &egui::Response,
    rect: egui::Rect,
    view: egui::Rect,
    (spacing, animation): (f32, egui::style::ScrollAnimation),
) {
    let half = 0.5 / response.ctx.pixels_per_point();
    let (edge, by) = if rect.height() > view.height() {
        if (rect.top() - view.top()).abs() < half {
            return;
        }
        (egui::Align::TOP, spacing)
    } else if rect.top() < view.top() && rect.bottom() < view.bottom() {
        (egui::Align::TOP, spacing)
    } else if rect.bottom() > view.bottom() && rect.top() > view.top() {
        (egui::Align::BOTTOM, -spacing)
    } else {
        return;
    };
    let mut asked = response.clone();
    asked.rect = rect.translate(egui::vec2(0.0, by));
    asked.scroll_to_me_animation(Some(edge), animation);
}

/// A press of any button, as Qt pairs presses (amendment 7, probe Q11, A): its button, when
/// and where it went down, whether it was a double-click press, and the item it went down on
/// where the view told one ([`Presses::on`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Press {
    pub(crate) button: egui::PointerButton,
    pub(crate) time: f64,
    pub(crate) at: egui::Pos2,
    pub(crate) double: bool,
    pub(crate) row: Option<usize>,
}

impl Press {
    /// Whether a press of `button` at `time` and `at` pairs with this one as a double-click
    /// press: the same button (K537: another button's press between breaks the pair), less
    /// than `interval` seconds after it (K500: exactly the interval none, the release playing
    /// no part), within [`DOUBLE_CLICK_DISTANCE`] of it on each axis (K505, K541, K542), and
    /// this one no double-click press itself (probe Q11, cases t1 and t2: the press after one
    /// is always plain). Rows and their state play no part.
    fn pairs(&self, button: egui::PointerButton, time: f64, at: egui::Pos2, interval: f64) -> bool {
        !self.double
            && button == self.button
            && time - self.time < interval
            && (at.x - self.at.x).abs() <= DOUBLE_CLICK_DISTANCE
            && (at.y - self.at.y).abs() <= DOUBLE_CLICK_DISTANCE
    }
}

/// The presses a view has seen, each paired with the one before as Qt pairs them at its event
/// level (probe Q11), every press of the pointer counted, on the view or not.
///
/// The rule has two levels, as Qt's: a press pairs with the press just before it, anywhere, on
/// an item or not, an enabled one or not ([`Presses::take`]), and a press that pairs makes a
/// double click where both went down on one item ([`Presses::double_on`]). Kept from pass to
/// pass in the application's state, one for each view, taken once a pass before its rows:
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::views::Presses;
///
/// /// The rows of a view, `interval` the double-click interval in seconds; the row a double
/// /// click went down on, and its button.
/// fn rows(
///     ui: &mut egui::Ui,
///     presses: &mut Presses,
///     interval: f64,
/// ) -> Option<(usize, egui::PointerButton)> {
///     presses.take(ui.ctx(), interval);
///     let went_down = ui.input(|i| i.pointer.any_pressed());
///     let mut doubled = None;
///     for index in 0..3 {
///         let response = ui.selectable_label(false, format!("Row {index}"));
///         if went_down && response.is_pointer_button_down_on() {
///             presses.on(index);
///             doubled = presses.double_on(index).map(|button| (index, button));
///         }
///     }
///     doubled
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Presses {
    last: Option<Press>,
    before: Option<Press>,
    /// The pass the presses were last taken in, by egui's number of it
    /// (`Context::cumulative_pass_nr`), and the two presses as they stood before it: a second
    /// call in the same pass takes its presses again from there.
    taken: Option<(u64, Option<Press>, Option<Press>)>,
}

impl Presses {
    /// Takes the presses of the pass `ctx` runs, each paired with the one before: the same
    /// button (K537: another button's press between breaks the pair), less than `interval`
    /// seconds after it (K500: exactly the interval none, the release playing no part), within 5
    /// points of it on each axis (K505, K541, K542), and that one no double-click press itself
    /// (probe Q11: the press after one is always plain); rows and their state play no part.
    /// `interval` is the theme's `timings.double_click_ms`, egui's
    /// `InputOptions::max_double_click_delay` where it states none. A pass takes them once,
    /// before its rows are told ([`Presses::on`]); a second call in the same pass takes them
    /// again, not twice. A pass egui runs again after a discarded one (`Context::request_discard`)
    /// is another pass, whose input holds no events (`RawInput::take`), so the presses of the
    /// discarded pass stay taken.
    pub fn take(&mut self, ctx: &egui::Context, interval: f64) {
        let pass = ctx.cumulative_pass_nr();
        match self.taken {
            Some((taken, last, before)) if taken == pass => {
                self.last = last;
                self.before = before;
            }
            _ => self.taken = Some((pass, self.last, self.before)),
        }
        ctx.input(|input| self.take_from(input, interval));
    }

    /// Takes the presses of `input` ([`Presses::take`]).
    fn take_from(&mut self, input: &egui::InputState, interval: f64) {
        for event in &input.events {
            if let egui::Event::PointerButton {
                pos,
                button,
                pressed: true,
                ..
            } = *event
            {
                let double = self
                    .last
                    .is_some_and(|last| last.pairs(button, input.time, pos, interval));
                self.before = self.last;
                self.last = Some(Press {
                    button,
                    time: input.time,
                    at: pos,
                    double,
                    row: None,
                });
            }
        }
    }

    /// Tells the item the last press went down on: `row`, the view's index of it, in the pass
    /// the press went down in.
    pub fn on(&mut self, row: usize) {
        if let Some(last) = self.last.as_mut() {
            last.row = Some(row);
        }
    }

    /// The button of the last press where it is a double-click press on `row` whose first went
    /// down on `row` too: a double click on it (a double-click press on another item is a plain
    /// press there, K502, probe Q11), of the left, the right or the middle button (probe Q11).
    #[must_use]
    pub fn double_on(&self, row: usize) -> Option<egui::PointerButton> {
        let last = self
            .last
            .filter(|last| last.double && last.row == Some(row))?;
        self.before
            .filter(|before| before.row == Some(row))
            .map(|_| last.button)
    }
}
