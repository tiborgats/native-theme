//! [`List`]: a list view's keys and its selection (kde-more.md K271, K275, K277, K300; probe
//! Q77's rows K1258 to K1269; K1218, K1219).

use super::*;

use super::pixels::Picture;
use crate::list::{List, ListOutput};
use crate::reads;
use crate::table::Selection;
use std::cell::{Cell, RefCell};

/// The rows of the list.
const ROWS: usize = 12;

/// A window of a button "before", a list of [`ROWS`] rows and a button "after", under
/// kde-breeze dark at scale 1.
struct Window {
    ctx: egui::Context,
    mode: Cell<Option<Selection>>,
    disabled: RefCell<Vec<usize>>,
    removed: RefCell<Option<usize>>,
    count: Cell<usize>,
    out: RefCell<ListOutput>,
    buttons: RefCell<Vec<egui::Response>>,
    list: RefCell<egui::Rect>,
    /// The list's view's height: 180 points, part of the rows in view, unless set.
    high: Cell<f32>,
    /// Whether each row has a context menu, of one entry.
    menus: Cell<bool>,
    /// That entry, where a menu has been open.
    open_button: Cell<Option<egui::Id>>,
    /// What the last pass drew.
    drawn: RefCell<Vec<egui::epaint::ClippedShape>>,
}

impl Window {
    fn new(mode: Option<Selection>) -> Self {
        Self::under(Preset::KdeBreeze, mode)
    }

    /// [`Window::new`] under `preset`.
    fn under(preset: Preset, mode: Option<Selection>) -> Self {
        use native_theme_egui::native_theme::MotionPreference;
        let ctx = installed_atlas(&atlas_of(&NtTheme::preset(preset), |ctx| {
            ctx.with_motion(MotionPreference::Reduced)
        }));
        ctx.set_theme(egui::Theme::Dark);
        let mut window = Self {
            ctx,
            mode: Cell::new(mode),
            disabled: RefCell::new(Vec::new()),
            removed: RefCell::new(None),
            count: Cell::new(ROWS),
            out: RefCell::new(ListOutput::default()),
            buttons: RefCell::new(Vec::new()),
            list: RefCell::new(egui::Rect::NOTHING),
            high: Cell::new(180.0),
            menus: Cell::new(false),
            open_button: Cell::new(None),
            drawn: RefCell::new(Vec::new()),
        };
        window.settle(idle());
        window
    }

    fn pass(&mut self, input: egui::RawInput) {
        self.buttons.borrow_mut().clear();
        let removed = self.removed.take();
        let shown = pass(&self.ctx, input, |ui| {
            self.buttons.borrow_mut().push(ui.button("before"));
            let mut list = List::new(ui)
                .height(self.high.get())
                .disabled(&self.disabled.borrow());
            if let Some(mode) = self.mode.get() {
                list = list.selection(mode);
            }
            if let Some(at) = removed {
                list = list.rows_removed(at, 1);
            }
            let out = list.show(self.count.get(), |ui, row| {
                ui.label(format!("Row {row}"));
            });
            if let Some(all) = out
                .rows
                .iter()
                .map(|(_, r)| r.rect)
                .reduce(|a, b| a.union(b))
            {
                *self.list.borrow_mut() = all;
            }
            if self.menus.get() {
                for (_, row) in &out.rows {
                    let _ = row.context_menu(|ui| {
                        self.open_button.set(Some(ui.button("Open").id));
                    });
                }
            }
            *self.out.borrow_mut() = out;
            self.buttons.borrow_mut().push(ui.button("after"));
        });
        *self.drawn.borrow_mut() = shown.shapes;
    }

    /// A pass with `input`, then three idle ones.
    fn settle(&mut self, input: egui::RawInput) {
        self.pass(input);
        for _ in 0..3 {
            self.pass(idle());
        }
    }

    fn key(&mut self, key: egui::Key) {
        self.key_with(egui::Modifiers::NONE, key);
    }

    fn key_with(&mut self, modifiers: egui::Modifiers, key: egui::Key) {
        let mut input = pressed(key);
        if let Some(egui::Event::Key { modifiers: m, .. }) = input.events.first_mut() {
            *m = modifiers;
        }
        input
            .events
            .insert(0, egui::Event::ModifiersChanged(modifiers));
        self.pass(input);
        let mut input = idle();
        input
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.settle(input);
    }

    /// The rectangle of row `row` as the last pass laid it.
    fn row(&self, row: usize) -> Result<egui::Rect, String> {
        let out = self.out.borrow();
        let laid = out.rows.iter().find(|(i, _)| *i == row);
        laid.map(|(_, r)| r.rect)
            .ok_or_else(|| format!("row {row} not laid"))
    }

    /// A click on row `row` with `modifiers` held.
    fn click(&mut self, row: usize, modifiers: egui::Modifiers) -> TestResult {
        let at = self.row(row)?.center();
        for down in [true, false] {
            let mut input = pointer(at, down);
            for event in &mut input.events {
                if let egui::Event::PointerButton { modifiers: m, .. } = event {
                    *m = modifiers;
                }
            }
            if down {
                input
                    .events
                    .insert(0, egui::Event::ModifiersChanged(modifiers));
            }
            self.pass(input);
        }
        let mut input = idle();
        input
            .events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        self.settle(input);
        Ok(())
    }

    /// The focus on the button "before" (0) or "after" (1).
    fn focus_button(&mut self, index: usize) -> TestResult {
        let id = self.buttons.borrow().get(index).ok_or("no button")?.id;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.settle(idle());
        Ok(())
    }

    fn focused_button(&self) -> Option<usize> {
        let held = self.ctx.memory(|m| m.focused())?;
        self.buttons.borrow().iter().position(|b| b.id == held)
    }

    /// Whether the focus is in the list: on a widget, and on neither button.
    fn list_focused(&self) -> bool {
        self.ctx.memory(|m| m.focused()).is_some() && self.focused_button().is_none()
    }

    /// A left click under the rows of a view higher than they are: the list has the focus, and
    /// no row is current (kde-more.md K293's set-up).
    fn click_under_the_rows(&mut self) {
        self.high.set(480.0);
        self.settle(idle());
        let at = self.list.borrow().center_bottom() + egui::vec2(0.0, 40.0);
        self.pass(pointer(at, true));
        self.settle(pointer(at, false));
    }

    /// A left click on the part in view of the last row laid, which the view cuts at its foot,
    /// the list at its top: the row, and the view's foot.
    fn click_the_cut_row(&mut self) -> Result<(usize, f32), String> {
        let foot = self.row(0)?.top() + self.high.get();
        let (row, place) = (0..self.count.get())
            .filter_map(|row| Some((row, self.row(row).ok()?)))
            .find(|(_, place)| place.top() < foot - 2.0 && place.bottom() > foot + 2.0)
            .ok_or("no row is cut")?;
        let at = egui::pos2(place.center().x, 0.5 * (place.top() + foot));
        self.pass(pointer(at, true));
        self.settle(pointer(at, false));
        Ok((row, foot))
    }

    /// What the last pass drew but its texts, as pixels.
    fn picture(&self) -> Picture {
        Picture::of(&self.ctx, self.drawn.borrow().clone())
    }

    /// The rows ringed in the last pass in K267's line, at both sides.
    fn ringed(&self) -> Vec<usize> {
        let ring = egui::Color32::from_rgb(0x23, 0x26, 0x2a);
        let picture = self.picture();
        let out = self.out.borrow();
        let ringed = out.rows.iter().filter(|(_, row)| {
            let y = row.rect.center().y;
            [row.rect.left() + 2.5, row.rect.right() - 2.5]
                .into_iter()
                .all(|x| picture.at(egui::Color32::BLACK, egui::pos2(x, y)) == ring)
        });
        ringed.map(|(row, _)| *row).collect()
    }

    /// Passes enough for the wait a press starts to end, and its scroll (one second at egui's 60
    /// passes a second).
    fn rest(&mut self) {
        for _ in 0..60 {
            self.pass(idle());
        }
    }

    fn selected(&self) -> Vec<usize> {
        self.out.borrow().selected.clone()
    }
}

/// A list keeping one row at a time: the Tab in makes row 0 current, Space selects it (K274
/// (1)), Down and Up move the selection, Home and End go to the first and the last row, and
/// PageDown and PageUp a page.
#[test]
fn one_row_at_a_time_takes_a_lists_keys() -> TestResult {
    use egui::Key;
    let mut window = Window::new(Some(Selection::Row));
    assert!(window.out.borrow().keeps_selection, "the list keeps it");
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.focused_button(), None, "the Tab into the list");
    assert_eq!(
        window.selected(),
        [] as [usize; 0],
        "the Tab selects nothing"
    );
    window.key(Key::Space);
    assert_eq!(window.selected(), [0], "Space");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [1], "Down");
    window.key(Key::End);
    assert_eq!(window.selected(), [ROWS - 1], "End");
    window.key(Key::Home);
    assert_eq!(window.selected(), [0], "Home");
    window.key(Key::PageDown);
    let page = window.selected();
    assert!(
        page.first().is_some_and(|row| *row > 1 && *row < ROWS - 1),
        "PageDown a page: {page:?}"
    );
    window.key(Key::PageUp);
    assert_eq!(window.selected(), [0], "PageUp back");
    Ok(())
}

/// K271 (5), K275 (2): a list takes no Tab: Tab and Shift+Tab pass the focus on, from a
/// current row too.
#[test]
fn tab_passes_the_focus_on() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Row));
    window.click(3, M::NONE)?;
    assert_eq!(window.selected(), [3]);
    window.key(Key::Tab);
    assert_eq!(window.focused_button(), Some(1), "Tab to after");
    window.click(3, M::NONE)?;
    window.key_with(M::SHIFT, Key::Tab);
    assert_eq!(window.focused_button(), Some(0), "Shift+Tab to before");
    assert_eq!(window.selected(), [3], "the selection kept");
    Ok(())
}

/// kde-more.md K293, K363: Ctrl+Tab and Ctrl+Shift+Tab do nothing in a list, with a row current
/// and with none, but that they end the wait a press on a row shown in part starts, as any key,
/// so that it is not scrolled to. Taken as Tab, they passed the focus on to "after" and
/// "before".
#[test]
fn ctrl_tab_keeps_the_focus_and_ends_the_wait() -> TestResult {
    use egui::{Key, Modifiers as M};
    for held in [None, Some(M::CTRL), Some(M::CTRL | M::SHIFT)] {
        let mut window = Window::new(Some(Selection::Row));
        let (row, foot) = window.click_the_cut_row()?;
        if let Some(held) = held {
            window.key_with(held, Key::Tab);
        }
        assert!(window.list_focused(), "{held:?}: the list keeps the focus");
        assert_eq!(window.selected(), [row], "{held:?}: the selection kept");
        window.rest();
        let whole = window.row(row)?.bottom() <= foot + 0.5;
        assert_eq!(whole, held.is_none(), "{held:?}: row {row} scrolled to");
        window.key(Key::ArrowDown);
        assert_eq!(window.selected(), [row + 1], "{held:?}: row {row} current");
        let Some(held) = held else {
            continue;
        };
        let mut window = Window::new(Some(Selection::Row));
        window.click_under_the_rows();
        window.key_with(held, Key::Tab);
        assert!(window.list_focused(), "{held:?}, none current: the focus");
        window.key(Key::Space);
        assert_eq!(
            window.selected(),
            [] as [usize; 0],
            "{held:?}: none made current"
        );
    }
    Ok(())
}

/// kde-more.md K277, K282, K290, in K290's list (12 rows, 6.5 of them in view), from row 5
/// current, selected and not: PageDown to row 10 and PageUp to row 0, a page being the rows in
/// view less one (K275 (3); a table's whole page reached row 11), Home and End to the ends, Down
/// and Up one row, the row reached selected, with Ctrl as without; Left and Right do nothing,
/// with Ctrl too. The row then current is told by the next key.
#[test]
fn the_keys_of_a_list_reach_kdes_rows_with_ctrl_as_without() -> TestResult {
    use egui::{Key, Modifiers as M};
    let start = 5;
    for (key, reached) in [
        (Key::PageDown, 10),
        (Key::PageUp, 0),
        (Key::Home, 0),
        (Key::End, ROWS - 1),
        (Key::ArrowDown, 6),
        (Key::ArrowUp, 4),
        (Key::ArrowLeft, start),
        (Key::ArrowRight, start),
    ] {
        for held in [M::NONE, M::CTRL] {
            for selected in [true, false] {
                let case = format!("{held:?} {key:?}, selected {selected}");
                let mut window = Window::new(Some(Selection::Row));
                window.high.set(156.0);
                window.settle(idle());
                window.click(start, M::NONE)?;
                if !selected {
                    window.key_with(M::CTRL, Key::Space);
                }
                let before = window.selected();
                assert_eq!(before.len(), usize::from(selected), "{case}: set up");
                window.key_with(held, key);
                let want = if reached == start {
                    before
                } else {
                    vec![reached]
                };
                assert_eq!(window.selected(), want, "{case}");
                assert!(window.list_focused(), "{case}: the focus kept");
                let (next, beside) = match reached.checked_sub(1) {
                    Some(above) => (Key::ArrowUp, above),
                    None => (Key::ArrowDown, 1),
                };
                window.key(next);
                assert_eq!(window.selected(), [beside], "{case}: {next:?} from it");
            }
        }
    }
    Ok(())
}

/// kde-more.md K293, K349: with no current row every moving key, with Ctrl and without, makes
/// the first row that is not disabled current and selects it: row 0, or row 1 where row 0 is
/// disabled.
#[test]
fn with_none_current_every_moving_key_chooses_the_first_enabled_row() {
    use egui::{Key, Modifiers as M};
    for (disabled, first) in [(None, 0), (Some(0), 1)] {
        for key in [
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowDown,
            Key::ArrowUp,
            Key::PageDown,
            Key::PageUp,
            Key::Home,
            Key::End,
        ] {
            for held in [M::NONE, M::CTRL] {
                let mut window = Window::new(Some(Selection::Row));
                window.disabled.borrow_mut().extend(disabled);
                window.click_under_the_rows();
                assert!(window.selected().is_empty(), "none selected by the click");
                window.key_with(held, key);
                let case = format!("{held:?} {key:?}, {disabled:?} disabled");
                assert_eq!(window.selected(), [first], "{case}");
                assert!(window.list_focused(), "{case}: the focus kept");
            }
        }
    }
}

/// A list that keeps no selection tells its application the row at the press
/// ([`ListOutput::chosen_by_press`]) and at the click, each in its own pass, and no disabled row.
#[test]
fn the_press_and_the_click_each_tell_their_row() -> TestResult {
    let mut window = Window::new(None);
    window.disabled.borrow_mut().push(4);
    window.settle(idle());
    for (row, told) in [(3, Some(3)), (4, None)] {
        let at = window.row(row)?.center();
        for down in [true, false] {
            window.pass(pointer(at, down));
            let out = window.out.borrow();
            let by = (out.chosen_by_press, out.clicked.map(|(row, _)| row));
            let want = if down { (told, None) } else { (None, told) };
            assert_eq!(by, want, "row {row}, down {down}");
        }
    }
    Ok(())
}

/// Under the models that select at the release, GTK's (GN-89.8), WinUI's (E40) and macOS 27's
/// (MAC-57.22), a press tells no chosen row and the click its row; under macOS 26's the press
/// tells it, as Qt's.
#[test]
fn a_press_tells_its_row_where_the_model_selects_at_it() -> TestResult {
    for (preset, at_press) in [
        (Preset::Adwaita, false),
        (Preset::Windows11, false),
        (Preset::MacosGoldenGate, false),
        (Preset::MacosTahoe, true),
    ] {
        let mut window = Window::under(preset, None);
        let at = window.row(2)?.center();
        for down in [true, false] {
            window.pass(pointer(at, down));
            let out = window.out.borrow();
            let by = (out.chosen_by_press, out.clicked.map(|(row, _)| row));
            let want = ((down && at_press).then_some(2), (!down).then_some(2));
            assert_eq!(by, want, "{preset:?}, down {down}");
        }
    }
    Ok(())
}

/// kde-more.md K274 (6), K276 (3): a press on a disabled row gives the list the focus and leaves
/// the current row and the selection, selected or not, as does one on the scroll bar; with none
/// current it makes none current, so that Down then chooses the first row.
#[test]
fn a_press_on_a_disabled_row_or_the_bar_keeps_the_current_row() -> TestResult {
    use egui::{Key, Modifiers as M};
    let dead = 3;
    for selected in [true, false] {
        let mut window = Window::new(Some(Selection::Row));
        window.disabled.borrow_mut().push(dead);
        window.settle(idle());
        window.click(dead - 1, M::NONE)?;
        if !selected {
            window.key_with(M::CTRL, Key::Space);
        }
        let held = window.selected();
        assert_eq!(held.len(), usize::from(selected), "set up");
        window.click(dead, M::NONE)?;
        assert!(window.list_focused(), "the disabled row's press focuses");
        assert_eq!(window.selected(), held, "the disabled row's press");
        let first = window.row(0)?;
        let bar = egui::pos2(first.right() + 10.0, first.top() + 2.0);
        window.pass(pointer(bar, true));
        window.settle(pointer(bar, false));
        assert!(window.list_focused(), "the bar's press focuses");
        assert_eq!(window.selected(), held, "the bar's press");
        window.key(Key::ArrowDown);
        assert_eq!(
            window.selected(),
            [dead + 1],
            "selected {selected}: Down from the row before it"
        );
    }
    let mut window = Window::new(Some(Selection::Row));
    window.disabled.borrow_mut().push(dead);
    window.click_under_the_rows();
    window.click(dead, M::NONE)?;
    assert!(window.list_focused(), "none current: the press focuses");
    window.key(Key::Space);
    assert!(window.selected().is_empty(), "none made current");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [0], "Down chooses the first row");
    Ok(())
}

/// kde-more.md K267, K271: the current row is ringed where it is not selected, while the list
/// holds the focus in an active window, whatever gave it; the row stays current while the focus
/// is elsewhere, and a Tab into a list with none current rings the first row.
#[test]
fn the_current_row_is_ringed_where_it_is_not_selected() -> TestResult {
    use egui::{Key, Modifiers as M};
    let none: [usize; 0] = [];
    let mut window = Window::new(Some(Selection::Row));
    window.click(2, M::NONE)?;
    // the pointer off the row, whose hover would be drawn with the ring
    let mut off = idle();
    off.events.push(egui::Event::PointerGone);
    window.settle(off);
    assert_eq!(window.ringed(), none, "a selected row");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(window.selected(), none, "Ctrl+Space");
    assert_eq!(window.ringed(), [2], "current and not selected");
    for _ in 0..3 {
        let mut away = idle();
        away.focused = false;
        window.pass(away);
    }
    assert_eq!(window.ringed(), none, "the window inactive");
    window.settle(idle());
    assert_eq!(window.ringed(), [2], "the window back");
    window.key(Key::Tab);
    assert_eq!(window.focused_button(), Some(1), "Tab to after");
    assert_eq!(window.ringed(), none, "the focus elsewhere");
    window.key_with(M::SHIFT, Key::Tab);
    assert!(window.list_focused(), "Shift+Tab back");
    assert_eq!(window.ringed(), [2], "kept current");
    let mut window = Window::new(Some(Selection::Row));
    window.focus_button(0)?;
    window.key(Key::Tab);
    assert_eq!(window.ringed(), [0], "the Tab in");
    Ok(())
}

/// kde-more.md K569: a key to a row out of the view, one the list has not laid (End, Home) and
/// one below the last whole row (Down), paints it whole in the key's own frame, as KDE's view in
/// its first frame after the key; egui's scroll alone showed the view as it was before.
#[test]
fn a_key_paints_a_row_out_of_view_in_its_own_frame() -> TestResult {
    use egui::Key;
    let mut window = Window::new(Some(Selection::Row));
    window.click(0, egui::Modifiers::NONE)?;
    let top = window.row(0)?.top();
    let foot = top + window.high.get();
    assert!(window.row(ROWS - 1).is_err(), "the last row not laid");
    let keys = [(Key::End, ROWS - 1), (Key::Home, 0)];
    let down = (1..ROWS).map(|row| (Key::ArrowDown, row));
    for (key, row) in keys.into_iter().chain(down) {
        window.pass(pressed(key));
        assert_eq!(window.selected(), [row], "{key:?}");
        let own = format!("Row {row}");
        let whole = window.drawn.borrow().iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == own && {
                let rect = text.visual_bounding_rect();
                rect.top() >= top - 0.5 && rect.bottom() <= foot + 0.5
            })
        });
        assert!(whole, "{key:?}: row {row} painted from {top} to {foot}");
        window.settle(idle());
    }
    Ok(())
}

/// A wheel's turn that moves what the pointer is on up by `by` points.
fn wheel(by: f32) -> egui::RawInput {
    let mut input = idle();
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -by),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    input
}

/// kde-more.md K362: a scroll of the user's that moves the list a tenth of a point a pass ends
/// the wait a press on a row shown in part starts, as a faster one does, so that the row stays
/// cut; without one the wait ends in the row's scroll.
#[test]
fn a_slow_scroll_ends_the_wait() -> TestResult {
    for slow in [false, true] {
        let mut window = Window::new(Some(Selection::Row));
        let (row, foot) = window.click_the_cut_row()?;
        let before = window.row(row)?.top();
        for _ in 0..8 {
            window.pass(if slow { wheel(0.1) } else { idle() });
        }
        window.rest();
        let place = window.row(row)?;
        assert_eq!(
            place.bottom() <= foot + 0.5,
            !slow,
            "slow {slow}: row {row} at {place:?}, the view to {foot}"
        );
        assert_eq!(
            slow,
            before > place.top() && before - place.top() < 1.5,
            "slow {slow}: moved from {before} to {}",
            place.top()
        );
    }
    Ok(())
}

/// A hovered row the view cuts at its top is drawn as the whole row's part in view, its fill
/// and its line cut with it: under kde-breeze, which outlines a hovered row, no line runs along
/// the view's edge, as one laid round the part in view would.
#[test]
fn a_hovered_row_cut_by_the_view_is_outlined_as_the_whole_row() -> TestResult {
    let cut = 8.0;
    let mut window = Window::new(Some(Selection::Row));
    let row = window.row(0)?;
    window.settle(moved(row.left_top() + egui::vec2(40.0, 6.0)));
    let whole = window.picture();
    window.pass(wheel(cut));
    window.rest();
    let now = window.row(0)?;
    assert!(
        (row.top() - now.top() - cut).abs() < 0.01,
        "the first row cut: {now:?}"
    );
    let part = window.picture();
    // the same points of the row in both, the frame's corners left out, from the first pixel the
    // view, which may start inside one, shows whole
    let seen = egui::Rect::from_min_max(
        egui::pos2(row.left() + 12.0, row.top().ceil()),
        egui::pos2(row.right() - 12.0, now.bottom()),
    );
    let black = egui::Color32::BLACK;
    let mut wrong = Vec::new();
    for at in part.centres(seen) {
        let want = whole.at(black, at + egui::vec2(0.0, cut));
        let got = part.at(black, at);
        if got != want {
            wrong.push(format!("{at:?}: {got:?}, not {want:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong, the row {row:?}, cut {now:?}: {:?}",
        wrong.len(),
        wrong.first().zip(wrong.last())
    );
    let x = row.center().x;
    let inner = whole.at(black, egui::pos2(x, row.center().y));
    let lined = |edge: f32| {
        (0..4_u8).any(|k| {
            let y = edge + 0.5 + f32::from(k);
            let pixel = whole.at(black, egui::pos2(x, y));
            pixel != inner && pixel != whole.at(black, egui::pos2(row.left() + 0.5, y))
        })
    };
    assert!(
        lined(row.top()) && lined(row.bottom() - 4.0),
        "the whole row is outlined at its top and its foot"
    );
    Ok(())
}

/// Over every preset whose list's frame is rounded, light and dark, nothing of a list reaches
/// past the frame's arcs: with every row selected, at the top and scrolled to the end, each
/// corner of the frame shows outside its arc what it shows round an empty list. A row's fill is
/// square where the theme states it no corners, and a solid bar's groove is as tall as the
/// frame's inside, so without the corners drawn over them both would stick out.
#[test]
fn a_lists_fills_and_bar_keep_inside_the_frames_arcs() -> TestResult {
    use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    const GROUND: egui::Color32 = egui::Color32::from_rgb(1, 2, 3);
    /// The list's frame, what it draws, and its context.
    fn show(
        preset: Preset,
        scheme: egui::Theme,
        count: usize,
        end: bool,
    ) -> (egui::Rect, Vec<egui::epaint::ClippedShape>, egui::Context) {
        let ctx = installed_still(&NtTheme::preset(preset));
        ctx.set_theme(scheme);
        let all: Vec<usize> = (0..count).collect();
        let mut place = egui::Rect::NOTHING;
        let mut out = egui::FullOutput::default();
        for turn in 0..40 {
            let input = match turn {
                3 if end => moved(place.center()),
                4 if end => wheel(1000.0),
                30 if end => egui::RawInput {
                    events: vec![egui::Event::PointerGone],
                    ..idle()
                },
                _ => idle(),
            };
            out = pass(&ctx, input, |ui| {
                egui::Frame::NONE.fill(GROUND).show(ui, |ui| {
                    ui.set_max_width(200.0);
                    let list = ui.scope(|ui| {
                        let list = List::new(ui).height(100.0).selected(&all);
                        list.show(count, |ui, row| {
                            ui.label(format!("{row}"));
                        });
                    });
                    place = list.response.rect;
                });
            });
        }
        (place, out.shapes, ctx)
    }
    /// The pixel in each corner of `frame`, half a point in from both edges.
    fn corners(frame: egui::Rect, picture: &Picture) -> [egui::Color32; 4] {
        let inner = frame.shrink(0.5);
        [
            inner.left_top(),
            inner.right_top(),
            inner.left_bottom(),
            inner.right_bottom(),
        ]
        .map(|at| picture.at(egui::Color32::BLACK, at))
    }
    let (mut wrong, mut rounded, mut bars) = (Vec::new(), 0, 0);
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let (bare, shapes, ctx) = show(preset, scheme, 0, false);
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            let plain = ListKind {
                variant: ListVariant::Plain,
                alternate: false,
            };
            let part = r
                .list
                .container(ListQuery::new(WidgetState::NONE).variant(plain));
            let radius = reads::radius_of(&part).unwrap_or_default();
            if radius < 3.0 {
                continue;
            }
            rounded += 1;
            let empty = Picture::of(&ctx, shapes);
            let want = corners(bare, &empty);
            for end in [false, true] {
                let case = format!("{preset:?} {scheme:?}, at the end {end}");
                let (frame, shapes, ctx) = show(preset, scheme, 20, end);
                // a narrow fill up to the frame's inside at the top right corner
                let high = flat(&shapes).iter().filter_map(as_rect).any(|bar| {
                    bar.fill.a() > 0
                        && bar.rect.width() < 30.0
                        && bar.rect.right() > frame.right() - 2.5
                        && bar.rect.top() < frame.top() + 2.5
                });
                bars += usize::from(high);
                let picture = Picture::of(&ctx, shapes);
                let got = corners(frame, &picture);
                if got != want {
                    wrong.push(format!("{case}: the corners {got:?}, not {want:?}"));
                }
                // the selected rows' fills are drawn, left of the texts' middle
                let filled = (5_u8..95).any(|k| {
                    let at = egui::vec2(0.25 * frame.width(), f32::from(k) + 0.5);
                    let black = egui::Color32::BLACK;
                    picture.at(black, frame.left_top() + at)
                        != empty.at(black, bare.left_top() + at)
                });
                if !filled {
                    wrong.push(format!("{case}: no row's fill in {frame:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(rounded > 0 && bars > 0, "{rounded} rounded, {bars} bars");
    Ok(())
}

/// K275 (2), K277: Home, End, PageDown and PageUp do nothing where their row is disabled,
/// from a disabled current row too; Down passes over a disabled row.
#[test]
fn a_disabled_target_stops_the_lists_jumps() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Row));
    // every row in view, so that the list knows the disabled rows, as it learns them laid
    window.high.set(480.0);
    window.disabled.borrow_mut().extend([0, ROWS - 1, 6]);
    window.settle(idle());
    window.click(5, M::NONE)?;
    assert_eq!(window.selected(), [5]);
    for key in [Key::Home, Key::End] {
        window.key(key);
        assert_eq!(window.selected(), [5], "{key:?} onto a disabled row");
    }
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [7], "Down passes over row 6");
    window.key(Key::ArrowUp);
    assert_eq!(window.selected(), [5], "Up passes over row 6");
    Ok(())
}

/// Review AV, M1 (K275 (2), K1269): a scrolling list knows the disabled rows it is given
/// before it lays them: Down from the last row laid passes over the two disabled rows after it,
/// the second not laid when the Down comes (the scroll that shows the last row whole lays part
/// of the first: review AW, MINOR 3), End onto the disabled last row does nothing, and Ctrl+A
/// leaves the three out.
#[test]
fn a_scrolling_list_knows_its_disabled_rows_out_of_view() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.high.set(100.0);
    window.settle(idle());
    let last = window
        .out
        .borrow()
        .rows
        .iter()
        .map(|(row, _)| *row)
        .max()
        .ok_or("no row laid")?;
    let (dead, unlaid) = (last + 1, last + 2);
    assert!(unlaid + 1 < ROWS - 1, "the list scrolls: {last} laid last");
    window
        .disabled
        .borrow_mut()
        .extend([dead, unlaid, ROWS - 1]);
    window.settle(idle());
    assert!(window.row(dead).is_err(), "row {dead} out of view");
    window.click(0, M::NONE)?;
    for _ in 0..last {
        window.key(Key::ArrowDown);
    }
    assert_eq!(window.selected(), [last], "Down to the last row laid");
    // the Down's pass lays what the pass before it laid: the second disabled row is not among
    // them
    assert!(
        window.row(unlaid).is_err(),
        "row {unlaid} not laid before the Down"
    );
    window.key(Key::ArrowDown);
    let next = unlaid + 1;
    assert_eq!(
        window.selected(),
        [next],
        "Down passes over {dead} and {unlaid}"
    );
    window.key(Key::End);
    assert_eq!(window.selected(), [next], "End onto the disabled row");
    window.key_with(M::CTRL, Key::A);
    let enabled: Vec<usize> = (0..ROWS)
        .filter(|row| ![dead, unlaid, ROWS - 1].contains(row))
        .collect();
    assert_eq!(window.selected(), enabled, "Ctrl+A");
    Ok(())
}

/// K1258, K1260, K1269: a list keeping several rows: a Ctrl+click adds, Shift+Down
/// extends from the anchor, Ctrl+Space turns the current row over, Ctrl+A selects every row,
/// a plain Down its row alone.
#[test]
fn several_rows_extend_and_turn_over() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.click(2, M::NONE)?;
    window.click(5, M::CTRL)?;
    assert_eq!(window.selected(), [2, 5], "a Ctrl+click adds");
    window.key_with(M::SHIFT, Key::ArrowDown);
    assert_eq!(window.selected(), [2, 5, 6], "Shift+Down from row 5");
    window.key_with(M::CTRL, Key::Space);
    assert_eq!(window.selected(), [2, 5], "Ctrl+Space");
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.selected(), (0..ROWS).collect::<Vec<_>>(), "Ctrl+A");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [7], "Down: its row alone");
    Ok(())
}

/// K1300: while the context menu a right click opened is open Ctrl+A selects nothing and leaves
/// the menu open, and so do the keys that move, which give the menu's one button the focus (K573,
/// K574); after Escape, with no click between, it selects every row. Without the check the list
/// selects its rows behind the menu, and without the menu's keys its button has no focus.
#[test]
fn ctrl_a_is_an_open_menus_and_the_lists_once_it_closed() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.menus.set(true);
    window.click(2, M::NONE)?;
    let at = window.row(2)?.center();
    for down in [true, false] {
        let mut input = pointer(at, down);
        for event in &mut input.events {
            if let egui::Event::PointerButton { button, .. } = event {
                *button = egui::PointerButton::Secondary;
            }
        }
        window.pass(input);
    }
    window.settle(idle());
    let open = |window: &Window| egui::Popup::is_any_open(&window.ctx);
    assert!(open(&window), "a right click opens the menu");
    assert!(window.list_focused(), "the list keeps the focus");
    window.key_with(M::CTRL, Key::A);
    assert!(open(&window), "Ctrl+A leaves it open");
    assert_eq!(window.selected(), [2], "behind the menu");
    for key in [Key::ArrowDown, Key::End, Key::PageUp] {
        window.key(key);
        assert!(open(&window), "{key:?} leaves it open");
        assert_eq!(window.selected(), [2], "{key:?} behind the menu");
        let open = window.open_button.get();
        assert!(open.is_some(), "{key:?}: the menu's button laid");
        let focused = window.ctx.memory(|m| m.focused());
        assert_eq!(focused, open, "{key:?}: the focus on the menu's button");
    }
    window.key(Key::Escape);
    assert!(!open(&window), "Escape closes it");
    assert_eq!(window.selected(), [2], "not kept for later");
    window.key_with(M::CTRL, Key::A);
    assert_eq!(window.selected(), (0..ROWS).collect::<Vec<_>>(), "closed");
    Ok(())
}

/// A column-selecting mode selects rows in a list, as its row mode.
#[test]
fn a_column_mode_selects_rows() -> TestResult {
    use egui::Modifiers as M;
    let mut window = Window::new(Some(Selection::Columns));
    window.click(2, M::NONE)?;
    window.click(4, M::CTRL)?;
    assert_eq!(window.selected(), [2, 4], "as Rows");
    Ok(())
}

/// kde-more.md K1184: a list that selects nothing moves its current row and selects none; the Menu key
/// asks for the menu at the current row's centre (K300, K1218).
#[test]
fn a_list_that_selects_nothing_still_moves_and_asks_for_its_menu() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Nothing));
    window.click(2, M::NONE)?;
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [] as [usize; 0], "nothing selected");
    window.pass(pressed(Key::Menu));
    let point = window.out.borrow().menu_key_point.ok_or("no point")?;
    let row = window.row(3)?;
    let middle = |low: f32, high: f32| (0.5 * (low + high - 1.0)).floor();
    assert_eq!(
        point,
        egui::pos2(
            middle(row.left(), row.right()),
            middle(row.top(), row.bottom())
        ),
        "row 3's centre"
    );
    Ok(())
}

/// K1262: several rows selected, the current row removed, the row above is current and
/// unselected; one row at a time, the next row is current and selected (K275 (7)).
#[test]
fn removing_the_current_row() -> TestResult {
    use egui::{Key, Modifiers as M};
    let mut window = Window::new(Some(Selection::Rows));
    window.click(2, M::NONE)?;
    window.click(5, M::CTRL)?;
    *window.removed.borrow_mut() = Some(5);
    window.count.set(ROWS - 1);
    window.settle(idle());
    assert_eq!(window.selected(), [2], "row 5 gone, row 4 not selected");
    window.key(Key::ArrowDown);
    assert_eq!(window.selected(), [5], "Down from row 4: its row alone");
    let mut window = Window::new(Some(Selection::Row));
    window.click(5, M::NONE)?;
    *window.removed.borrow_mut() = Some(5);
    window.count.set(ROWS - 1);
    window.settle(idle());
    assert_eq!(window.selected(), [5], "the next row selected");
    Ok(())
}

/// What a list of four rows draws, the second selected and the third disabled.
struct Shown {
    shapes: Vec<egui::Shape>,
    rows: Vec<egui::Rect>,
    /// Each row's text's box.
    texts: Vec<egui::Rect>,
}

fn four(ctx: &egui::Context) -> Shown {
    let mut rows = Vec::new();
    let mut show = |ui: &mut egui::Ui| {
        ui.set_max_width(300.0);
        let list = List::new(ui).selected(&[1]).disabled(&[2]);
        let out = list.show(4, |ui, row| {
            ui.label(format!("Row {row}"));
        });
        rows = out.rows.iter().map(|(_, r)| r.rect).collect();
    };
    for _ in 0..3 {
        let _ = pass(ctx, idle(), &mut show);
    }
    let shapes = flat(&pass(ctx, idle(), &mut show).shapes);
    let texts = shapes.iter().filter_map(|shape| match shape {
        egui::Shape::Text(text) => Some(text.galley.rect.translate(text.pos.to_vec2())),
        _ => None,
    });
    Shown {
        texts: texts.collect(),
        rows,
        shapes,
    }
}

/// Over every preset, light and dark, a list is drawn as the theme states a plain list, not a
/// table: each row as high as `list.row` of that variant states (kde-breeze: 24, kde-more.md
/// K472, a table's 30), no line of a grid between the rows, the selected row filled as its
/// `list.highlight`, in its margin and corners (kde-breeze's inset and rounded).
#[test]
fn a_list_is_drawn_as_a_plain_list() -> TestResult {
    use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState as S};
    let q = |state| {
        ListQuery::new(state).variant(ListKind {
            variant: ListVariant::Plain,
            alternate: false,
        })
    };
    let (mut wrong, mut sized, mut inset) = (Vec::new(), 0, Vec::new());
    for &preset in Preset::ALL {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed_still(&NtTheme::preset(preset));
            ctx.set_theme(scheme);
            let shown = four(&ctx);
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            let case = format!("{preset:?} {scheme:?}");
            if let Some(height) = r.list.row(q(S::NONE)).min_size[1] {
                sized += 1;
                let got: Vec<f32> = shown.rows.iter().map(egui::Rect::height).collect();
                if got.iter().any(|h| (h - height).abs() > 0.01) {
                    wrong.push(format!("{case}: rows of {got:?}, not {height}"));
                }
            }
            let all = shown
                .rows
                .iter()
                .fold(egui::Rect::NOTHING, |a, b| a.union(*b));
            let lines = shown.shapes.iter().filter(|shape| {
                let at = shape.visual_bounding_rect();
                match shape {
                    egui::Shape::LineSegment { stroke, .. } => {
                        stroke.color.a() > 0 && all.shrink(1.0).intersects(at)
                    }
                    egui::Shape::Rect(line) => {
                        line.fill.a() > 0
                            && line.rect.width().min(line.rect.height()) <= 1.5
                            && all.shrink(1.0).contains(line.rect.center())
                    }
                    _ => false,
                }
            });
            let lines: Vec<_> = lines.collect();
            if !lines.is_empty() {
                wrong.push(format!("{case}: lines {lines:?}"));
            }
            // no key and no click has focused the list
            let state = match r.list.interaction {
                Some(_) => S::SELECTED | S::UNFOCUSED_VIEW,
                None => S::SELECTED,
            };
            let part = r.list.highlight(q(state));
            let fill = native_theme_egui::fill_of(&part, "list.highlight.fill")
                .ok()
                .flatten();
            let Some(fill) = fill.filter(|fill| fill.a() > 0) else {
                continue;
            };
            let (row, m) = (shown.rows.get(1).ok_or("the second row")?, part.margin);
            if m.left > 0.0 {
                inset.push(preset);
            }
            let want = egui::Rect::from_min_max(
                row.min + egui::vec2(m.left, m.top),
                row.max - egui::vec2(m.right, m.bottom),
            );
            let radius = native_theme_egui::radius_of(&part).unwrap_or_default();
            // on the continuous curve it is no rectangle of egui's, but a path short of its corners
            let on_curve = radius > 0.0
                && part.corners.curve == native_theme_egui::native_theme::CornerCurve::Continuous;
            let round = |shape: &egui::Shape, drawn: &egui::epaint::RectShape| match shape {
                egui::Shape::Path(path) => {
                    let corner = drawn.rect.left_top();
                    on_curve && path.points.iter().all(|at| at.distance(corner) > 1.0)
                }
                _ => !on_curve && (f32::from(drawn.corner_radius.nw) - radius).abs() <= 0.5,
            };
            let filled = shown.shapes.iter().any(|shape| {
                as_rect(shape).is_some_and(|drawn| {
                    drawn.fill == fill
                        && (drawn.rect.min - want.min).length() < 1.0
                        && (drawn.rect.max - want.max).length() < 1.0
                        && round(shape, &drawn)
                })
            });
            if !filled {
                wrong.push(format!(
                    "{case}: no {fill:?} of radius {radius} in {want:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(sized > 0 && inset.contains(&Preset::KdeBreeze), "the cases");
    Ok(())
}

/// Over every preset a list's text stands across the middle of its row, at the reading side.
#[test]
fn a_lists_text_is_centred_across_its_row() {
    use native_theme_egui::native_theme::Direction;
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let theme = NtTheme::preset(preset);
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let shown = four(&ctx);
            assert_eq!(
                shown.texts.len(),
                shown.rows.len(),
                "{preset:?}: a text a row"
            );
            for (text, row) in shown.texts.iter().zip(&shown.rows) {
                let off = text.center().y - row.center().y;
                let side = match direction {
                    Direction::Rtl => row.right() - text.right(),
                    _ => text.left() - row.left(),
                };
                if off.abs() > 1.0 || !(0.0..40.0).contains(&side) {
                    wrong.push(format!("{preset:?} {direction:?}: {text:?} in {row:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Over every preset and without an atlas, whether the list keeps its selection or not: a disabled
/// row is selected and told clicked by no press on it, nor by the arrow keys and Enter or Space,
/// which reach the row after it; so too a table's ([`crate::table::Rows::disabled_row`]).
#[test]
fn a_disabled_row_is_never_selected() -> TestResult {
    use egui::Key;
    /// The second row disabled of three; the rows told clicked or kept selected.
    fn rows(ui: &mut egui::Ui, table: bool, mode: Option<Selection>) -> (Vec<usize>, egui::Rect) {
        let dead = 1;
        if !table {
            let mut list = List::new(ui).disabled(&[dead]);
            if let Some(mode) = mode {
                list = list.selection(mode);
            }
            let out = list.show(3, |ui, row| {
                ui.label(format!("Row {row}"));
            });
            let mut told: Vec<usize> = out.clicked.iter().map(|(row, _)| *row).collect();
            told.extend(out.selected);
            let place = out.rows.iter().find(|(row, _)| *row == dead);
            return (told, place.map_or(egui::Rect::NOTHING, |(_, r)| r.rect));
        }
        let mut table = crate::table::Table::new(ui);
        if let Some(mode) = mode {
            table = table.selection(mode);
        }
        table.show(|builder, look| {
            let (mut told, mut place) = (Vec::new(), egui::Rect::NOTHING);
            let builder = builder.sense(egui::Sense::click());
            let columns = [crate::table::Column::exact(140.0)];
            look.columns(builder, columns).body(|mut body| {
                let rows = look.body(&mut body);
                body.rows(look.row_height(), 3, |row| {
                    let index = row.index();
                    if index == dead {
                        let response = rows.disabled_row(row, |row| {
                            row.col(|ui| {
                                ui.label("Row");
                            });
                        });
                        place = response.rect;
                        if response.clicked() {
                            told.push(index);
                        }
                    } else {
                        let response = rows.row(row, false, |row| {
                            row.col(|ui| {
                                ui.label("Row");
                            });
                        });
                        if response.clicked() {
                            told.push(index);
                        }
                    }
                });
            });
            told.extend(look.selected_rows());
            (told, place)
        })
    }
    let mut wrong = Vec::new();
    let presets = Preset::ALL.iter().copied().map(Some).chain([None]);
    for preset in presets {
        for (table, mode) in [
            (false, None),
            (false, Some(Selection::Rows)),
            (true, None),
            (true, Some(Selection::Rows)),
        ] {
            let name = format!("{preset:?}, table {table}, {mode:?}");
            let ctx = match preset {
                Some(preset) => installed(&NtTheme::preset(preset)),
                None => egui::Context::default(),
            };
            let place = std::cell::Cell::new(egui::Rect::NOTHING);
            let first = std::cell::Cell::new(egui::Id::NULL);
            let step = |input: egui::RawInput| {
                let mut told = Vec::new();
                let _ = pass(&ctx, input, |ui| {
                    first.set(ui.button("before").id);
                    let (rows, at) = rows(ui, table, mode);
                    told.extend(rows);
                    place.set(at);
                });
                told
            };
            for _ in 0..3 {
                step(idle());
            }
            let at = place.get().center();
            let mut told = step(moved(at));
            told.extend(step(pointer(at, true)));
            told.extend(step(pointer(at, false)));
            told.extend(step(idle()));
            if !told.is_empty() {
                wrong.push(format!("{name}: by a press: {told:?}"));
            }
            ctx.memory_mut(|m| m.request_focus(first.get()));
            step(idle());
            let mut told = Vec::new();
            for _ in 0..4 {
                told.extend(step(pressed(Key::ArrowDown)));
                told.extend(step(idle()));
                for key in [Key::Enter, Key::Space] {
                    told.extend(step(pressed(key)));
                    told.extend(step(idle()));
                }
            }
            if told.contains(&1) || !told.contains(&2) {
                wrong.push(format!("{name}: by the keys: {told:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A list in a view of its own whose rows go on below it fades them at its bottom edge where the
/// theme states `layout.scroll_edge_fade`, and nowhere else: with egui's own fade left on, a
/// theme that states nothing would have the last row in view fade into its ground.
#[test]
fn rows_fade_at_the_views_edge_only_where_the_theme_states_it() {
    for (name, theme, fades) in edge_fades("") {
        let ctx = installed_still(&theme);
        let mut out = egui::FullOutput::default();
        for _ in 0..3 {
            out = pass(&ctx, idle(), |ui| {
                let ground = egui::Frame::NONE.fill(egui::Color32::WHITE);
                ground.show(ui, |ui| {
                    List::new(ui).height(60.0).show(ROWS, |ui, row| {
                        ui.label(format!("Row {row}"));
                    });
                });
            });
        }
        let edges = faded_edges(&out);
        assert_eq!(edges.len(), usize::from(fades), "{name}: {edges:?}");
    }
}

/// Without a selection the list reports its rows' clicks and draws the rows it is given.
#[test]
fn without_a_selection_the_application_selects() -> TestResult {
    let mut window = Window::new(None);
    assert!(!window.out.borrow().keeps_selection);
    let at = window.row(4)?.center();
    window.pass(pointer(at, true));
    window.pass(pointer(at, false));
    assert_eq!(
        window.out.borrow().clicked,
        Some((4, false)),
        "row 4 clicked"
    );
    Ok(())
}
