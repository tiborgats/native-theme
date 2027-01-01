//! The pointer's rules of KDE's item views that the table and the side bar share, read under
//! real input (kde-more.md K500 to K505; K537 to K542 and K549 to K554, the double click's
//! pairing). [`Presses`] pairs presses by the rule the table and the side bar tell a double
//! click by, for an application's own view that does as KDE's.

use native_theme_egui::egui;
use native_theme_egui::native_theme::UiTimings;

/// The rule a press pairs with the one before by: the theme's double-click interval in
/// seconds, egui's `InputOptions::max_double_click_delay` where it states none, and how near
/// it went down ([`Near`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pairing {
    interval: f64,
    near: Near,
}

/// How near a press pairs with the one before.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Near {
    /// At most this many points from it on each axis: the theme's double-click distance.
    Axes(f32),
    /// Less than this many points from it as a straight line: egui's
    /// `InputOptions::max_click_dist` and the comparison egui pairs clicks by (egui 0.38.0
    /// `src/input_state/mod.rs`, `PointerState::click_count`), where the theme states no
    /// distance, or one that is negative or not finite (reported where the atlas is built). Not
    /// egui's rule: egui measures from the last click's release and its time, these from the
    /// press before.
    Straight(f32),
}

impl Pairing {
    fn of(ctx: &egui::Context, timings: &UiTimings) -> Self {
        let interval = timings.double_click_ms.map_or_else(
            || ctx.options(|o| o.input_options.max_double_click_delay),
            |ms| std::time::Duration::from_millis(ms.into()).as_secs_f64(),
        );
        let near = timings
            .double_click_distance_px
            .filter(|distance| distance.is_finite() && *distance >= 0.0)
            .map_or_else(
                || Near::Straight(ctx.options(|o| o.input_options.max_click_dist)),
                Near::Axes,
            );
        Self { interval, near }
    }
}

/// How long, in seconds, the wait a press on a row starts lasts: the theme's
/// [`UiTimings::row_reveal_wait_ms`], the double-click interval and `row_reveal_extra_ms` (under
/// kde-breeze 100 ms, K503); none where the theme states either not, with no time of the
/// connector's own.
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
/// by as much into the view. Whether it asked for a scroll.
pub(crate) fn scroll_to_row(
    response: &egui::Response,
    rect: egui::Rect,
    view: egui::Rect,
    (spacing, animation): (f32, egui::style::ScrollAnimation),
) -> bool {
    let half = 0.5 / response.ctx.pixels_per_point();
    let (edge, by) = if rect.height() > view.height() {
        if (rect.top() - view.top()).abs() < half {
            return false;
        }
        (egui::Align::TOP, spacing)
    } else if rect.top() < view.top() && rect.bottom() < view.bottom() {
        (egui::Align::TOP, spacing)
    } else if rect.bottom() > view.bottom() && rect.top() > view.top() {
        (egui::Align::BOTTOM, -spacing)
    } else {
        return false;
    };
    let mut asked = response.clone();
    asked.rect = rect.translate(egui::vec2(0.0, by));
    asked.scroll_to_me_animation(Some(edge), animation);
    true
}

/// A press of any button, as Qt pairs presses (K549 to K553): its button, when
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
    /// press by `rule`: the same button (K537: another button's press between breaks the pair),
    /// less than the interval after it (K500: exactly the interval none, the release playing
    /// no part), at most the distance from it on each axis (K505, K541, K542: across and down
    /// apart, not a straight line; a move equal to the distance pairs, K546; egui's rule where
    /// the theme states none, [`Near::Straight`]), and this one no double-click press itself
    /// (K549, K550: the press after one is always plain). Rows and their state play no part.
    fn pairs(&self, button: egui::PointerButton, time: f64, at: egui::Pos2, rule: Pairing) -> bool {
        let near = match rule.near {
            Near::Axes(distance) => {
                (at.x - self.at.x).abs() <= distance && (at.y - self.at.y).abs() <= distance
            }
            Near::Straight(distance) => at.distance_sq(self.at) < distance * distance,
        };
        !self.double && button == self.button && time - self.time < rule.interval && near
    }
}

/// The presses a view has seen, each paired with the one before as Qt pairs them at its event
/// level (K549 to K553), every press of the pointer counted, on the view or not.
///
/// The rule has two levels, as Qt's: a press pairs with the press just before it, anywhere, on
/// an item or not, an enabled one or not ([`Presses::take`]), and a press that pairs makes a
/// double click where both went down on one item ([`Presses::double_on`]). This is Qt's rule
/// whatever the theme: whether a view pairs presses so is the caller's to decide, by the theme's
/// `list.interaction` (`QtItemView`, which kde-breeze alone states); egui's own rule is
/// `PointerState`'s click count, which counts clicks, a third too, each timed from the click
/// before (egui-0.38.0 `src/input_state/mod.rs`, `click_count`; `Response::double_clicked`).
/// Kept from pass to pass in the application's
/// state, one for each view, taken once a pass before its rows:
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::connector::native_theme::UiTimings;
/// use native_theme_egui_widgets::views::Presses;
///
/// /// The rows of a view that runs Qt's item view, `timings` the theme's; the row a double
/// /// click went down on, and its button.
/// fn rows(
///     ui: &mut egui::Ui,
///     presses: &mut Presses,
///     timings: &UiTimings,
/// ) -> Option<(usize, egui::PointerButton)> {
///     presses.take(ui.ctx(), timings);
///     let went_down = ui.input(|i| i.pointer.any_pressed());
///     let mut doubled = None;
///     for index in 0..3 {
///         let response = ui.selectable_label(false, format!("Row {index}"));
///         // a press and its release in one pass (a tap, a slow frame) leave no button held
///         // on the row, egui telling a click of it
///         let clicked =
///             response.clicked() || response.secondary_clicked() || response.middle_clicked();
///         if went_down && (response.is_pointer_button_down_on() || clicked) {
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
    /// Takes the presses of the pass `ctx` runs, each paired with the one before by the theme's
    /// `timings`: the same button (K537: another button's press between breaks the pair), less
    /// than the double-click interval after it (`double_click_ms`, egui's
    /// `InputOptions::max_double_click_delay` where it states none; K500: exactly the interval
    /// none, the release playing no part), at most the double-click distance from it on each
    /// axis (`double_click_distance_px`, kde-breeze's Qt's 5, K505, K541, K542; where it states
    /// none, or one that is negative or not finite, less than egui's
    /// `InputOptions::max_click_dist` from it as a straight line, as egui pairs clicks), and that one no
    /// double-click press itself (K549, K550: the press after one is always plain); rows and
    /// their state play no part. A pass takes them once, before its rows are told
    /// ([`Presses::on`]); a second call in the same pass takes them again, not twice. A pass
    /// egui runs again after a discarded one (`Context::request_discard`) is another pass,
    /// whose input holds no events (`RawInput::take`), so the presses of the discarded pass
    /// stay taken.
    pub fn take(&mut self, ctx: &egui::Context, timings: &UiTimings) {
        let _ = self.take_each(ctx, timings);
    }

    /// [`Presses::take`], answering the item the press before the pass's first went down on
    /// ([`Presses::on`]) and, for each press of the pass in their order, whether it pairs with
    /// the press before it: a view that tells the items of several presses in one pass reads a
    /// double click from these, where [`Presses::double_on`] reads the last press alone.
    pub(crate) fn take_each(
        &mut self,
        ctx: &egui::Context,
        timings: &UiTimings,
    ) -> (Option<usize>, Vec<bool>) {
        let rule = Pairing::of(ctx, timings);
        let pass = ctx.cumulative_pass_nr();
        match self.taken {
            Some((taken, last, before)) if taken == pass => {
                self.last = last;
                self.before = before;
            }
            _ => self.taken = Some((pass, self.last, self.before)),
        }
        let prior = self.last.and_then(|last| last.row);
        let mut paired = Vec::new();
        ctx.input(|input| self.take_from(input, rule, &mut paired));
        (prior, paired)
    }

    /// Takes the presses of `input` ([`Presses::take`]), each one's pairing pushed to `paired`.
    fn take_from(&mut self, input: &egui::InputState, rule: Pairing, paired: &mut Vec<bool>) {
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
                    .is_some_and(|last| last.pairs(button, input.time, pos, rule));
                paired.push(double);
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

    /// The items the presses went down on moved with their items, `moved` giving an item's new
    /// index at its old one, none where it is gone: the copies a second take in the same pass
    /// starts from too ([`Presses::take`]). A press whose item is gone, or unknown, pairs with
    /// the next as any press does and makes no double click ([`Presses::double_on`]).
    #[cfg(feature = "tables")]
    pub(crate) fn moved(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        let each = |press: &mut Option<Press>| {
            if let Some(press) = press.as_mut() {
                press.row = press.row.and_then(&moved);
            }
        };
        each(&mut self.last);
        each(&mut self.before);
        if let Some((_, last, before)) = self.taken.as_mut() {
            each(last);
            each(before);
        }
    }

    /// The items the presses went down on forgotten, where the view's items were replaced or it
    /// was not shown in a pass ([`Presses::moved`]).
    #[cfg(feature = "tables")]
    pub(crate) fn forget_items(&mut self) {
        self.moved(|_| None);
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
    /// press there, K502, K550), of the left, the right or the middle button (K552).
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

/// The point at which the Menu key asks a focused item view for its context menu, in points in
/// the window, as KDE's list, tree and table send it (kde-more.md K1185; K1218 to K1220,
/// probe Q72): the centre of the current item's rectangle `current` as Qt's `QRect::center`
/// gives it in the coordinates of the view's viewport, whose top left corner is `origin`
/// (`qt_centre`), the cell's in a view of several columns, wherever it lies, out of the view
/// too, the view not scrolled to it (K1219: the menu opens above or below the window); with
/// no current item, `(width / 2, (height − 1) / 2)` from the top left corner of
/// the view's rectangle `view`, its frame and a header in it, each rounded down, from right to
/// left alike (K1220: 340 × 202 at (170, 100), 341 × 203 at (170, 101), 342 × 204 at
/// (171, 101)). Shift+F10 asks for none (K1221). An application opens its menu there
/// ([`ContextMenu::by_key`](crate::menu::ContextMenu::by_key)), which places it from right to
/// left as `layout.popup_placement` says (K1223).
#[must_use]
pub fn menu_key_point(
    view: egui::Rect,
    current: Option<egui::Rect>,
    origin: egui::Pos2,
) -> egui::Pos2 {
    match current {
        Some(rect) => qt_centre(rect, origin),
        None => egui::pos2(
            view.left() + (0.5 * view.width()).floor(),
            view.top() + (0.5 * (view.height() - 1.0)).floor(),
        ),
    }
}

/// The centre Qt's `QRect::center` gives a rectangle whose last pixel is `rect`'s far edge
/// less one, taken in the coordinates of the viewport whose top left corner is `origin` and
/// moved back: `o + trunc(((left − o) + (right − o) − 1) / 2)` across and down, the integer
/// division rounding toward zero, so a rectangle above or left of the viewport's corner has its
/// centre one further in than the floor would put it (kde-more.md K1185: the cell 100..198 ×
/// 150..178, inclusive, at (149, 164); K1218: a list's row 0..314 × 72..95 at (157, 83) in
/// its viewport; K1219: a list's row −72..−49 in a viewport at (2, 2) at y −58, a tree's
/// −192..−169 under a viewport at y 32 at −148).
pub(crate) fn qt_centre(rect: egui::Rect, origin: egui::Pos2) -> egui::Pos2 {
    let centre = |low: f32, high: f32, o: f32| o + (0.5 * ((low - o) + (high - o) - 1.0)).trunc();
    egui::pos2(
        centre(rect.left(), rect.right(), origin.x),
        centre(rect.top(), rect.bottom(), origin.y),
    )
}

/// Whether the Menu key, pressed in this pass with no modifier, asks for a context menu, taken
/// from egui's input so that nothing else reads it.
pub(crate) fn menu_key_taken(ctx: &egui::Context) -> bool {
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Menu))
}

/// Whether a key asks for a context menu as GNOME's side bar has it, the Menu key and Shift+F10
/// at their press (gnome-rows.md GN-89.14), taken from egui's input so that nothing else reads it.
pub(crate) fn menu_keys_pressed(ctx: &egui::Context) -> bool {
    ctx.input_mut(|i| {
        i.consume_key(egui::Modifiers::NONE, egui::Key::Menu)
            || i.consume_key(egui::Modifiers::SHIFT, egui::Key::F10)
    })
}

/// Whether a key asks for a context menu as Windows has it, Shift+F10 at its press and the Menu
/// key at its release (windows.md E44), taken from egui's input so that nothing else reads it.
#[cfg(feature = "tables")]
pub(crate) fn menu_keys_taken(ctx: &egui::Context) -> bool {
    ctx.input_mut(|i| {
        let before = i.events.len();
        i.events.retain(|event| {
            let released = matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Menu,
                    pressed: false,
                    ..
                }
            );
            !released
        });
        let released = i.events.len() < before;
        i.consume_key(egui::Modifiers::SHIFT, egui::Key::F10) || released
    })
}
