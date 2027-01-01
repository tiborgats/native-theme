//! [`CheckRow`]: a list's row with a check box before its text (`list.item_check`;
//! `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K822, K1007); `List` (feature `tables`): a
//! list view, a table of one column with a `QListWidget`'s keys and selection.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, ListKind, ListQuery, ListVariant, PartStated, ResolvedTheme, WidgetState,
};
use native_theme_egui::{ThemeAtlas, padding_of};

use crate::highlight::Highlight;
use crate::{fade, menu, reads, small_parts, text};

/// A row of a list whose item can be checked: a check box before its text, as a `QListView`
/// draws a checkable item.
///
/// Where the theme states `list.item_check`'s size and its margin on the row's leading side and
/// before the text (kde-breeze, left to right), the row is as wide as the room it is given and
/// as high as `list.row`'s least height, else its text's line and egui's `button_padding` above
/// and below, and at least as high as the box and the margins above and below it where both are
/// stated (kde-more.md K822: rows 26 high with a box of 16, 24 without). The box stands the
/// leading margin from the row's leading edge, centred across the row, and the text starts the
/// margin before the text after the box (K822: the box at x 7, the text at 32). The box is the
/// check box's indicator as a checkable menu item paints it, `checkbox.indicator` at the row's
/// check state: disabled where the row is, hovered while the pointer is anywhere on the row but
/// in a disabled row, and in a selected row as in an unselected one (K1007). The row's
/// highlight is `list.highlight` at its state, selected ([`CheckRow::selected`]), hovered or
/// disabled, a disabled one hovered too where the theme states `list.interaction` `QtItemView`
/// (kde-breeze, K1007), its text lettered `list.item_label` at that state, a plain list's.
///
/// A click on an enabled row's box toggles the check, which the response tells by `changed`,
/// and is no click of the row (K1007: it does not select the row); on a disabled row's box,
/// nothing. A click elsewhere on the row is the response's click, the caller selecting it.
///
/// Where the theme states no such place (right to left under kde-breeze, which the probe read
/// no ink of), or no atlas is installed, the check box of this crate
/// ([`CheckBox`](crate::check_box::CheckBox)) labelled by the row's text: a click anywhere on it
/// toggles it, and the selection is not shown. Not drawn: a partly checked box.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct CheckRow<'a> {
    checked: &'a mut bool,
    text: egui::RichText,
    selected: bool,
    view_focused: bool,
}

impl<'a> CheckRow<'a> {
    /// A row of `text`, its box `checked`, not selected, in a view that holds the focus.
    pub fn new(checked: &'a mut bool, text: impl Into<egui::RichText>) -> Self {
        Self {
            checked,
            text: text.into(),
            selected: false,
            view_focused: true,
        }
    }

    /// Whether the row is drawn selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether the list the row stands in holds the focus, which the application keeps, as a
    /// row of it does: a row of a list without it, or in a window without the system's focus,
    /// takes its highlight and text `UNFOCUSED_VIEW` too, as KDE's inactive palette draws them
    /// (kde-more.md K1007: a selected row #c2e0f5 light where #3daee9 in a focused list).
    /// Unset, `true`.
    pub fn view_focused(mut self, focused: bool) -> Self {
        self.view_focused = focused;
        self
    }
}

/// Where a checkable row's box lies (`list.item_check`, kde-more.md K822): its size, its room
/// from the row's leading edge and before the row's text, and the least height of a row that
/// holds it.
#[derive(Clone, Copy, Debug)]
struct Place {
    size: egui::Vec2,
    leading: f32,
    before_text: f32,
    /// The box's height and its room above and below it, where both rooms are stated.
    high: Option<f32>,
}

impl Place {
    /// The place `list.item_check` states for `query` under `r`; `None` where it states no
    /// size, or no room on the row's leading side or before its text.
    fn of(r: &ResolvedTheme, query: ListQuery) -> Option<Self> {
        let part = r.list.item_check(query);
        let length = |v: f32| (v.is_finite() && v >= 0.0).then_some(v);
        let side =
            |flag: PartStated, v: f32| part.stated.contains(flag).then(|| length(v)).flatten();
        let m = &part.margin;
        let (leading, trailing) = if r.context.direction == Direction::Rtl {
            (
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_LEFT, m.left),
            )
        } else {
            (
                side(PartStated::MARGIN_LEFT, m.left),
                side(PartStated::MARGIN_RIGHT, m.right),
            )
        };
        let [width, height] = part.min_size.map(|v| v.and_then(length));
        let (width, height) = (width?, height?);
        let above = side(PartStated::MARGIN_TOP, m.top);
        let below = side(PartStated::MARGIN_BOTTOM, m.bottom);
        Some(Self {
            size: egui::vec2(width, height),
            leading: leading?,
            before_text: trailing?,
            high: above
                .zip(below)
                .map(|(above, below)| above + height + below),
        })
    }
}

/// The query of a plain list's row in `state`.
fn query(state: WidgetState) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Plain,
        alternate: false,
    })
}

/// egui's own highlight of a row in `state`: the selection's fill while selected, the hovered
/// widget's while hovered, none while disabled.
fn own(ui: &egui::Ui, state: WidgetState) -> Highlight {
    let v = ui.visuals();
    let fill = if state.contains(WidgetState::DISABLED) {
        None
    } else if state.contains(WidgetState::SELECTED) {
        Some(v.selection.bg_fill)
    } else if state.contains(WidgetState::HOVER) {
        Some(v.widgets.hovered.weak_bg_fill)
    } else {
        None
    };
    Highlight {
        fill,
        line: egui::Stroke::NONE,
        corners: v.widgets.inactive.corner_radius,
        under_line: 0.0,
    }
}

impl egui::Widget for CheckRow<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let themed = atlas
            .as_ref()
            .and_then(|atlas| atlas.resolved(ui.ctx()))
            .and_then(|r| Place::of(r, query(WidgetState::NONE)).map(|place| (r, place)));
        let Some((r, place)) = themed else {
            return ui.add(crate::check_box::CheckBox::new(self.checked, self.text));
        };
        self.themed(ui, r, place)
    }
}

impl CheckRow<'_> {
    /// The row under `r`, its box in `place`.
    fn themed(self, ui: &mut egui::Ui, r: &ResolvedTheme, place: Place) -> egui::Response {
        let CheckRow {
            checked,
            text,
            selected,
            view_focused,
        } = self;
        let rtl = r.context.direction == Direction::Rtl;
        let enabled = ui.is_enabled();
        let rest = query(WidgetState::NONE);
        let [top, right, bottom, left] = padding_of(&r.list.row(rest));
        let own_padding = ui.spacing().button_padding;
        let label = r.list.item_label(rest);
        let galley = text::line(ui, text.clone(), f32::INFINITY);
        let line = galley.size().y;
        let stated = r.list.row(rest).min_size[1].filter(|h| h.is_finite() && *h > 0.0);
        let lined = line + top.unwrap_or(own_padding.y) + bottom.unwrap_or(own_padding.y);
        let height = stated
            .unwrap_or(lined)
            .max(place.high.unwrap_or(place.size.y));
        let size = egui::vec2(ui.available_width(), height);
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
        let box_left = if rtl {
            rect.right() - place.leading - place.size.x
        } else {
            rect.left() + place.leading
        };
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(box_left, rect.center().y - 0.5 * place.size.y),
            place.size,
        );
        // laid after the row, so that a press on it is the box's, not the row's
        let check = ui.interact(box_rect, response.id.with("check"), egui::Sense::click());
        if enabled && check.clicked() {
            *checked = !*checked;
            response.mark_changed();
        }
        let on = response.contains_pointer() || check.contains_pointer();
        let mut state = WidgetState::NONE;
        if !enabled {
            state |= WidgetState::DISABLED;
        } else if selected {
            state |= WidgetState::SELECTED;
        }
        if on && (enabled || reads::disabled_row_lights(r)) {
            state |= WidgetState::HOVER;
        }
        // a list without the focus, or in a window without the system's, draws its rows from
        // the Inactive group (kde-more.md K310, K1007)
        if !view_focused || !ui.input(|i| i.focused) {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        if state.difference(WidgetState::UNFOCUSED_VIEW) != WidgetState::NONE {
            let part = r.list.highlight(query(state));
            let margin = &part.margin;
            let inset = |flag: PartStated, v: f32| {
                if part.stated.contains(flag) && v.is_finite() {
                    v
                } else {
                    0.0
                }
            };
            let under = egui::Rect::from_min_max(
                egui::pos2(
                    rect.left() + inset(PartStated::MARGIN_LEFT, margin.left),
                    rect.top() + inset(PartStated::MARGIN_TOP, margin.top),
                ),
                egui::pos2(
                    rect.right() - inset(PartStated::MARGIN_RIGHT, margin.right),
                    rect.bottom() - inset(PartStated::MARGIN_BOTTOM, margin.bottom),
                ),
            );
            let lit = Highlight::of(Some(&part), own(ui, state), &mut Vec::new());
            lit.paint_part(ui, under, &part);
            small_parts::paint_bar(ui, fade::outer_fade(ui), under, (state, rtl), |q| {
                r.list.selection_indicator(query(q))
            });
        }
        // the box as in an unselected row, unchanged by the pointer in a disabled one (K1007)
        let box_state = if !enabled {
            WidgetState::DISABLED
        } else if on {
            WidgetState::HOVER
        } else {
            WidgetState::NONE
        };
        menu::paint_check_box(ui, r, box_rect, (box_state, *checked));
        let words = r.list.item_label(query(state));
        let ink = reads::text_color_of(&words)
            .or_else(|| reads::text_color_of(&label))
            .unwrap_or(ui.visuals().text_color());
        let start = place.size.x + place.leading + place.before_text;
        let end = if rtl {
            left.unwrap_or(own_padding.x)
        } else {
            right.unwrap_or(own_padding.x)
        };
        let room = (rect.width() - start - end).max(0.0);
        let galley = text::line(ui, text.color(ink), room);
        let x = if rtl {
            rect.right() - start - galley.size().x
        } else {
            rect.left() + start
        };
        let centred = rect.center().y - 0.5 * galley.size().y;
        let y = text::on_row(
            ui.pixels_per_point(),
            &galley,
            centred,
            rect.center().y,
            &words,
        )
        .unwrap_or(centred);
        let name = galley.text().to_owned();
        let own = fade::own_disabled_label(state, |q| r.list.item_label(query(q)));
        let taken = fade::outer_fade(ui).filter(|_| own.is_some());
        fade::unfaded(ui, taken, |ui| {
            ui.painter_at(rect).galley(egui::pos2(x, y), galley, ink);
        });
        let on_now = *checked;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, enabled, on_now, &name)
        });
        response
    }
}

/// A list view: the application's rows one beneath the other in one column, in a frame, as a
/// `QListWidget` draws and answers them where the theme states `list.interaction`
/// `QtItemView` (kde-breeze).
///
/// It is a [`Table`](crate::table::Table) of one column and no titles, drawn as a plain list,
/// every part asked with `ListVariant::Plain`: `list.container`'s frame and the scroll bar, each
/// row `list.row` tall where stated (kde-breeze: 24, kde-more.md K472) with its padding, no line
/// between two rows (K75), what the application lays in it centred across the row and from the
/// reading side on, its highlight `list.highlight` at its state across the whole row
/// (kde-breeze's inset and rounded, K308), the current item ringed as K267 measured, a
/// disabled row ([`List::disabled`]) in `list.item_label(DISABLED)`'s text. Its current item
/// and its keys are the table's ([`Look`](crate::table::Look),
/// [`Rows::row`](crate::table::Rows::row)) but for a list's
/// own (kde-more.md K271, K275, K277): Tab and Shift+Tab pass the focus on, as a
/// `QListWidget` takes no Tab, and Ctrl+Tab and Ctrl+Shift+Tab do nothing (K293), but that they
/// end the wait a press starts, as any key (K363; a list of no rows passes them on as Tab, not
/// measured); Home and End go to the first and the last row, PageDown and
/// PageUp a page down and up, the rows the view holds whole less one (K275 (3), K472), each
/// doing nothing where that row is disabled, from a disabled current row too. The Menu key asks
/// for the menu at the current row's centre ([`ListOutput::menu_key_point`]; K300, K1219), as
/// the table's.
///
/// With [`List::selection`] the list keeps its selection itself, as the table does
/// ([`Table::selection`](crate::table::Table::selection) states each key's and press's rule,
/// probe Q77's included): [`Selection::Row`](crate::table::Selection::Row) one row at a time,
/// [`Selection::Rows`](crate::table::Selection::Rows) several, `Selection::Nothing` none; a
/// column-selecting mode selects rows, as its row mode. Without it, or without a stated
/// `list.interaction`, the rows [`List::selected`] gives are drawn selected and the application
/// selects at a row's click ([`ListOutput::clicked`]) or at its press
/// ([`ListOutput::chosen_by_press`]).
///
/// Under `list.interaction` `GtkListBox` the keys and the presses are a `GtkListBox`'s of one
/// selectable row (GN-29, GN-89.1 to GN-89.9): Down, Up, Home, End, PageDown and PageUp select
/// the row they go to, with Ctrl they move the focus alone, Space and Enter select the focused
/// row and activate it ([`ListOutput::activated`]), Ctrl+Space turns it over, told as
/// [`ListOutput::clicked`] with `true`, Left and Right do nothing; Tab and Shift+Tab go to the
/// next and the previous row and select it, off the last and the first they leave the list, and
/// with Ctrl at once; into the list Tab goes to the selected row, with none to the first
/// (Shift+Tab: the last), which is then selected. The left button selects, activates and gives
/// the focus at its release, the others do nothing. A list of several selectable rows
/// (`Selection::Rows`) is a `GtkListView`: the focus comes at the press, Ctrl, Shift and Space are
/// [`Table::selection`](crate::table::Table::selection)'s, Enter activates and leaves the
/// selection, and Tab moves the focus alone. Under `NsTableView` an `NSTableView`'s (F2I-3): Down and Up select,
/// End shows the last row and leaves the selection, letters select the first row beginning with
/// the word typed ([`List::row_text`]), which another key, a press, the focus leaving the list
/// or a letter no row goes on with ends, and the left button chooses at its press (MAC-57.22). Under `WinUiListView` a WinUI `ListView`'s (E35 to E44): Down, Up, Home,
/// End, PageDown and PageUp select the row they go to, with Ctrl they move the focus alone, a
/// page ending at the last or the first row wholly shown; Enter and Space select the focused
/// row, Ctrl+Space and a Ctrl+click turn its selection over, told as [`ListOutput::clicked`] with
/// `true`; the left button chooses at its release, the right one gives its row the focus; Tab
/// goes to the selected row; Shift+F10 and the Menu key's release ask for the menu
/// ([`ListOutput::menu_key_point`]). Under the three the keys pass over a disabled row, stay at
/// the ends and start from the row shown selected, and under the last two Tab leaves the list;
/// the keys not measured are egui's own, and none reaches the list while a menu is open over it. Whether a
/// press on a row gives the list the focus is `list.takes_focus_at_press`'s under every model but
/// Qt's; where the theme states nothing of it, it does under these three and not under egui's own.
/// Whether the left button chooses at its press or its release is `list.selects_at_press`'s
/// before the model's: `false` (macOS 27, MAC-57.22) draws the held row as at rest and chooses it
/// at the release over it.
///
/// With no atlas installed, egui_extras' own table of one column in the calling `Ui`. With the
/// feature `tables`.
#[cfg(feature = "tables")]
#[must_use = "You should call `.show(..)`"]
pub struct List<'a> {
    ui: &'a mut egui::Ui,
    selection: Option<crate::table::Selection>,
    select: Option<Vec<usize>>,
    selected: Vec<usize>,
    disabled: Vec<usize>,
    changes: Vec<ListChange>,
    rows_key: Option<u64>,
    id_salt: Option<egui::IdSalt>,
    focused: Option<bool>,
    height: Option<f32>,
    texts: Option<Box<dyn Fn(usize) -> String + 'a>>,
}

/// A change of rows told to a [`List`], as [`Table`](crate::table::Table) takes it.
#[cfg(feature = "tables")]
#[derive(Clone, Debug, PartialEq, Eq)]
enum ListChange {
    Inserted(usize, usize),
    Removed(usize, usize),
    Reordered(Vec<usize>),
}

/// What a [`List`] answered in its pass ([`List::show`]).
#[cfg(feature = "tables")]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ListOutput {
    /// Each row laid in this pass, its index and its response, as
    /// [`Rows::row`](crate::table::Rows::row)'s: the rows in view where the list scrolls.
    pub rows: Vec<(usize, egui::Response)>,
    /// The row clicked in this pass, as the table reports a row's click (a key's choice and a
    /// right or a middle click on an unselected row among them; a double click's second
    /// press not), and whether Ctrl was held for it: where the list keeps no selection, the
    /// application selects it.
    pub clicked: Option<(usize, bool)>,
    /// The row activated in this pass, which an application opens
    /// ([`Look::activated`](crate::table::Look::activated)).
    pub activated: Option<usize>,
    /// The row a press of this pass chose
    /// ([`Look::chosen_by_press`](crate::table::Look::chosen_by_press)), for an application that
    /// selects at the press, before the row's click: where the theme states no item view, the
    /// row a left press went down on. `None` where the theme's list selects at the release
    /// (GNOME's, Windows', macOS 27's), which [`ListOutput::clicked`] tells, and without an
    /// atlas.
    pub chosen_by_press: Option<usize>,
    /// The rows selected where the list keeps its selection ([`List::selection`]), in order;
    /// else the rows [`List::selected`] gave.
    pub selected: Vec<usize>,
    /// Whether the list keeps its selection itself in this pass: a selection given and the
    /// theme's `list.interaction` stated.
    pub keeps_selection: bool,
    /// Where the Menu key asked for the list's menu, in this pass
    /// ([`Look::menu_key_point`](crate::table::Look::menu_key_point)).
    pub menu_key_point: Option<egui::Pos2>,
    /// The row a removal of the current row made current and chose
    /// ([`Look::chosen_by_removal`](crate::table::Look::chosen_by_removal)): where the list
    /// keeps no selection, the application selects it alone; where it keeps one, one row at a
    /// time the list has selected it already, and several at a time or none it leaves the
    /// row's state as it was.
    pub chosen_by_removal: Option<usize>,
}

#[cfg(feature = "tables")]
impl<'a> List<'a> {
    /// A list in `ui`, as tall as its rows, keeping no selection.
    pub fn new(ui: &'a mut egui::Ui) -> Self {
        Self {
            ui,
            selection: None,
            select: None,
            selected: Vec::new(),
            disabled: Vec::new(),
            changes: Vec::new(),
            rows_key: None,
            id_salt: None,
            focused: None,
            height: None,
            texts: None,
        }
    }

    /// The list keeps its selection itself, as [`Table::selection`](crate::table::Table::selection)
    /// says, of rows: a column-selecting mode as its row mode.
    pub fn selection(mut self, selection: crate::table::Selection) -> Self {
        use crate::table::Selection;
        self.selection = Some(match selection {
            Selection::Column => Selection::Row,
            Selection::Columns => Selection::Rows,
            other => other,
        });
        self
    }

    /// The rows the application selects in place of those the list keeps, told once
    /// ([`Table::select`](crate::table::Table::select)).
    pub fn select(mut self, rows: &[usize]) -> Self {
        self.select = Some(rows.to_vec());
        self
    }

    /// The rows the application draws selected where the list keeps no selection.
    pub fn selected(mut self, rows: &[usize]) -> Self {
        self.selected = rows.to_vec();
        self
    }

    /// The rows drawn disabled ([`Rows::disabled_row`](crate::table::Rows::disabled_row)), by
    /// their numbers after the rows told inserted, removed or reordered: the keys, Ctrl+A and
    /// [`List::select`] pass over them, in view or not, and a press on one chooses nothing.
    pub fn disabled(mut self, rows: &[usize]) -> Self {
        self.disabled = rows.to_vec();
        self
    }

    /// `count` rows inserted at `at` ([`Table::rows_inserted`](crate::table::Table::rows_inserted)).
    pub fn rows_inserted(mut self, at: usize, count: usize) -> Self {
        self.changes.push(ListChange::Inserted(at, count));
        self
    }

    /// `count` rows removed from `at` on ([`Table::rows_removed`](crate::table::Table::rows_removed)).
    pub fn rows_removed(mut self, at: usize, count: usize) -> Self {
        self.changes.push(ListChange::Removed(at, count));
        self
    }

    /// The rows reordered ([`Table::rows_reordered`](crate::table::Table::rows_reordered)).
    pub fn rows_reordered(mut self, to: &[usize]) -> Self {
        self.changes.push(ListChange::Reordered(to.to_vec()));
        self
    }

    /// A key of the rows, changed where the application replaces them
    /// ([`Table::rows_key`](crate::table::Table::rows_key)).
    pub fn rows_key(mut self, key: impl std::hash::Hash) -> Self {
        use std::hash::Hasher as _;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        self.rows_key = Some(hasher.finish());
        self
    }

    /// The list's salt, for two lists in one `Ui` ([`Table::id_salt`](crate::table::Table::id_salt)).
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// Whether the list draws its frame focused ([`Table::focused`](crate::table::Table::focused)).
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// The height of the list's view, its rows scrolling inside it; unset, as tall as its rows.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// The text of each row by its number, which typed letters are looked up in
    /// ([`Table::row_text`](crate::table::Table::row_text)).
    pub fn row_text(mut self, text: impl Fn(usize) -> String + 'a) -> Self {
        self.texts = Some(Box::new(text));
        self
    }

    /// The list of `count` rows, each laid by `add` with its index in a cell as wide as the list,
    /// its widgets beside each other from the reading side, centred across the row.
    pub fn show(self, count: usize, mut add: impl FnMut(&mut egui::Ui, usize)) -> ListOutput {
        let List {
            ui,
            selection,
            select,
            selected,
            disabled,
            changes,
            rows_key,
            id_salt,
            focused,
            height,
            texts,
        } = self;
        let mut table = crate::table::Table::new(ui)
            .list_view()
            .told_selected(selected.iter().copied().min())
            .row_count(count)
            .vscroll(height.is_some())
            .disabled_rows(&disabled);
        if let Some(texts) = texts {
            table = table.row_text(texts);
        }
        if let Some(key) = rows_key {
            table = table.rows_key(key);
        }
        if let Some(salt) = id_salt {
            table = table.id_salt(salt);
        }
        if let Some(focused) = focused {
            table = table.focused(focused);
        }
        if let Some(mode) = selection {
            table = table.selection(mode);
        }
        for change in &changes {
            table = match change {
                ListChange::Inserted(at, n) => table.rows_inserted(*at, *n),
                ListChange::Removed(at, n) => table.rows_removed(*at, *n),
                ListChange::Reordered(to) => table.rows_reordered(to),
            };
        }
        if let Some(lines) = &select {
            table = table.select(lines);
        }
        table.show(|builder, look| {
            let centred = egui::Layout::left_to_right(egui::Align::Center);
            let mut builder = builder
                .cell_layout(look.cell_layout(centred))
                .sense(egui::Sense::click())
                .auto_shrink([false, height.is_none()]);
            if let Some(height) = height {
                builder = builder
                    .min_scrolled_height(height)
                    .max_scroll_height(height);
            }
            let mut out = ListOutput::default();
            let column = crate::table::Column::remainder();
            look.columns(builder, [column]).body(|mut body| {
                let rows = look.body(&mut body);
                body.rows(look.row_height(), count, |row| {
                    let index = row.index();
                    let response = if disabled.contains(&index) {
                        rows.disabled_row(row, |row| {
                            let _ = row.col(|ui| add(ui, index));
                        })
                    } else {
                        let shown = selected.contains(&index);
                        rows.row(row, shown, |row| {
                            let _ = row.col(|ui| add(ui, index));
                        })
                    };
                    if response.clicked() && !rows.clicked_by_double(&response) {
                        out.clicked = Some((index, rows.clicked_with_ctrl(&response)));
                    }
                    out.rows.push((index, response));
                });
            });
            out.activated = look.activated();
            out.chosen_by_press = look.chosen_by_press();
            out.keeps_selection = look.keeps_selection();
            out.selected = if out.keeps_selection {
                look.selected_rows()
            } else {
                selected.clone()
            };
            out.menu_key_point = look.menu_key_point();
            out.chosen_by_removal = look.chosen_by_removal();
            out
        })
    }
}
