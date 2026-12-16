//! Drop-down lists (0.8.3 spec, the gpui part, G8): [`DropDown`], a combo
//! box over a [`DropDownState`] drawn from `combo_box`'s parts, whose open
//! list is gpui-component's `List` in the theme's panel; and
//! [`match_highlighted`], a row's text with what a search matched marked as
//! the theme marks a found text.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Div, ElementId, Entity, FocusHandle,
    Focusable as _, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, MouseMoveEvent,
    ParentElement, Pixels, RenderOnce, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Subscription, WeakEntity, Window,
    deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{Align, DeferredPopover, GlobalState, Placement, Positioner};
use gpui_component::list::{List, ListDelegate, ListState};
use gpui_component::searchable_list::{
    SearchableListChange, SearchableListDelegate, SearchableListItem,
};
use gpui_component::{
    ActiveTheme as _, ElementExt as _, Icon, IconName, IndexPath, Selectable, Sizable as _, Size,
    StyleSized as _, StyledExt as _, ThemeStyled as _,
};
use native_theme::{
    IconStated, IconStyle, ListQuery, MarkShape, PartStated, PartStyle, ResolvedTheme, TextStyle,
    WidgetState,
};

use super::{
    FrameParts, LabelFont, ListRow, Mark, OwnTrigger, PartFrame, RingHomes, ScrollBars,
    ThemeSource, focus_seen,
};
use crate::{Mapped, Unmapped};

/// The value a delegate's item holds.
type Value<D> = <<D as SearchableListDelegate>::Item as SearchableListItem>::Value;

/// What [`DropDown::on_change`] is handed.
type ChangeHandler<D> = Rc<dyn Fn(&[Value<D>], &mut Window, &mut App)>;

/// The group a trigger names itself by, whose hover its label and arrow
/// follow.
const GROUP: &str = "native-drop-down";

/// What a [`DropDown`]'s trigger paints in one state, from `ComboBoxWidget`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DropDownLook {
    /// `combo_box.field` at the state, and with HOVER and PRESSED added.
    pub field: FrameParts,
    /// `combo_box.label(state).color`.
    label: Hsla,
    /// `combo_box.label(state | HOVER).color`, the label's where unstated.
    hover_label: Hsla,
    /// `input.placeholder(state).color`.
    placeholder: Option<Hsla>,
    /// `combo_box.chevron(state).color`; `None` where unstated, for the
    /// toolkit's `muted_foreground`.
    chevron: Option<Hsla>,
    /// `combo_box.chevron(state | HOVER).color`.
    hover_chevron: Option<Hsla>,
    /// `marks.arrow` at the chevron's size and stroke, where all three are
    /// stated.
    arrow: Option<(MarkShape, f32, f32)>,
    /// The chevron's size where stated, for component's chevron.
    chevron_size: Option<f32>,
    /// `combo_box.arrow_area_width`.
    column: Option<f32>,
    /// `combo_box.disabled_opacity`.
    disabled_opacity: Option<f32>,
    /// `combo_box.label(NONE)`'s font.
    font: LabelFont,
}

impl DropDownLook {
    /// The look of a drop-down's trigger under the 0.8.0 theme `r` at
    /// `state` (DISABLED, OPEN, FOCUSED, FOCUS_VISIBLE).
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped), naming the home, where the label
    /// leaves its colour unstated at `state`, or its family, size, weight or
    /// slant unstated at rest, or where `combo_box.field` states in one of
    /// its three looks what a [`PartFrame`] cannot draw. [`DropDown`] draws
    /// gpui-component's look in its place then.
    pub fn of(r: &ResolvedTheme, state: WidgetState) -> Mapped<Self> {
        let field = FrameParts::of(state, |s| r.combo_box.field(s));
        PartFrame::answering("look", &field, "combo_box.field")?;
        let label =
            crate::text_color_of(&r.combo_box.label(state)).ok_or(Unmapped("combo_box.label"))?;
        let hover_label =
            crate::text_color_of(&r.combo_box.label(state | WidgetState::HOVER)).unwrap_or(label);
        let chevron = r.combo_box.chevron(state);
        let (chevron_colour, hover_chevron) = chevron_colours(r, state);
        let size = (chevron.stated.contains(IconStated::SIZE)
            && chevron.size.is_finite()
            && chevron.size > 0.0)
            .then_some(chevron.size);
        let stroke = chevron
            .stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(chevron.stroke_width)
            .flatten()
            .filter(|w| w.is_finite() && *w > 0.0);
        let arrow = match (r.marks.arrow.clone(), size, stroke) {
            (Some(mark), Some(size), Some(stroke)) => Some((mark, size, stroke)),
            _ => None,
        };
        Ok(Self {
            field,
            label,
            hover_label,
            placeholder: crate::text_color_of(&r.input.placeholder(state)),
            chevron: chevron_colour,
            hover_chevron,
            arrow,
            chevron_size: size,
            column: r
                .combo_box
                .arrow_area_width
                .filter(|w| w.is_finite() && *w >= 0.0),
            disabled_opacity: r
                .combo_box
                .disabled_opacity
                .filter(|opacity| opacity.is_finite()),
            font: LabelFont::of(
                &r.combo_box.label(WidgetState::NONE),
                r.typography.line_height_multiplier,
                "combo_box.label",
            )?,
        })
    }
}

/// `combo_box.chevron`'s colour at `state` and with HOVER added, each
/// `None` where unstated.
fn chevron_colours(r: &ResolvedTheme, state: WidgetState) -> (Option<Hsla>, Option<Hsla>) {
    let colour = |icon: IconStyle| {
        icon.stated
            .contains(IconStated::COLOR)
            .then(|| crate::hsla(icon.color))
    };
    (
        colour(r.combo_box.chevron(state)),
        colour(r.combo_box.chevron(state | WidgetState::HOVER)),
    )
}

/// Whether `r` states anything on `combo_box.item` in a row's states:
/// where it does, the rows are drawn from it and K132's two behaviours hold
/// (the pointer moves the current row; a single choice has no check).
fn item_stated(r: &ResolvedTheme) -> bool {
    [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
    ]
    .into_iter()
    .any(|s| !r.combo_box.item(s).stated.is_empty())
}

/// A row's text style at `state`: `combo_box.item_label` where the theme
/// states anything on it, else `list.item_label` (the core's chain), with
/// its home.
fn row_text(r: &ResolvedTheme, state: WidgetState) -> (TextStyle, &'static str) {
    let own = r.combo_box.item_label(state);
    if own.stated.is_empty() {
        (r.list.item_label(ListQuery::new(state)), "list.item_label")
    } else {
        (own, "combo_box.item_label")
    }
}

/// The height of a row drawn from `combo_box.item`: its text's line and
/// `combo_box.row_padding` above and below; `None` where either is
/// unstated.
fn row_height(r: &ResolvedTheme) -> Option<f32> {
    let padding = r.combo_box.row_padding?;
    let (text, home) = row_text(r, WidgetState::NONE);
    let font = crate::uncoloured_font(&text, home).ok()?;
    let line = font
        .line
        .unwrap_or(font.size * r.typography.line_height_multiplier);
    Some(line + padding.top + padding.bottom)
}

/// The open list's panel: `combo_box.list` where the theme states anything
/// on it, else `popover.panel`, with its home.
fn panel_part(r: &ResolvedTheme) -> (PartStyle, &'static str) {
    let list = r.combo_box.list(WidgetState::NONE);
    if list.stated.is_empty() {
        (r.popover.panel.clone(), "popover.panel")
    } else {
        (list, "combo_box.list")
    }
}

/// The state of a [`DropDown`]: the delegate's rows in component's
/// `ListState`, the choice, whether the list is open, and the focus.
pub struct DropDownState<D: SearchableListDelegate> {
    list: Entity<ListState<Rows<D>>>,
    selection: Vec<(IndexPath, D::Item)>,
    open: bool,
    focus: FocusHandle,
    /// The trigger's bounds, recorded as it is laid out, for the panel.
    trigger: Bounds<Pixels>,
    /// The side the open list was first placed on, kept while it is open.
    side: Rc<Cell<Option<Placement>>>,
    /// The list's height when it opened above its trigger, kept as its
    /// least height while it is open.
    held: Rc<Cell<Option<Pixels>>>,
    on_change: Option<ChangeHandler<D>>,
    multiple: bool,
    disabled: bool,
    /// Held while the list is open (gpui-base's registry of open popups).
    popover: Option<DeferredPopover>,
    /// The focus handles whose loss closes the list.
    watched: Vec<FocusHandle>,
    subscriptions: Vec<Subscription>,
}

impl<D: SearchableListDelegate> DropDownState<D> {
    /// A drop-down over `delegate`'s items, `selected` chosen; the list's
    /// current row is the first of them.
    pub fn new(
        delegate: D,
        selected: Vec<IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection: Vec<(IndexPath, D::Item)> = selected
            .iter()
            .filter_map(|ix| delegate.item(*ix).map(|item| (*ix, item.clone())))
            .collect();
        let cursor = selection.first().map(|(ix, _)| *ix);
        let rows = Rows {
            delegate,
            owner: cx.entity().downgrade(),
            chosen: selection.clone(),
            cursor,
            query: String::new(),
            multiple: false,
            highlight: false,
        };
        let list = cx.new(|cx| {
            let mut list = ListState::new(rows, window, cx);
            list.set_selected_index(cursor, window, cx);
            list
        });
        let mut state = Self {
            list,
            selection,
            open: false,
            focus: cx.focus_handle(),
            trigger: Bounds::default(),
            side: Rc::default(),
            held: Rc::default(),
            on_change: None,
            multiple: false,
            disabled: false,
            popover: None,
            watched: Vec::new(),
            subscriptions: Vec::new(),
        };
        state.watch(window, cx);
        state
    }

    /// The values chosen.
    #[must_use]
    pub fn selected_values(&self) -> Vec<Value<D>> {
        self.selection
            .iter()
            .map(|(_, item)| item.value().clone())
            .collect()
    }

    /// The first value chosen.
    #[must_use]
    pub fn selected_value(&self) -> Option<&Value<D>> {
        self.selection.first().map(|(_, item)| item.value())
    }

    /// Whether the list is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Chooses the rows holding `values`, and none else; a value no row
    /// holds is left out.
    pub fn set_selected_values(
        &mut self,
        values: &[Value<D>],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_query(window, cx);
        let delegate = &self.list.read(cx).delegate().delegate;
        let selection: Vec<(IndexPath, D::Item)> = values
            .iter()
            .filter_map(|value| {
                let ix = delegate.position(value)?;
                Some((ix, delegate.item(ix)?.clone()))
            })
            .collect();
        self.selection = selection;
        let cursor = self.selection.first().map(|(ix, _)| *ix);
        self.sync(cursor, window, cx);
        cx.notify();
    }

    /// Chooses the row holding `value` alone.
    pub fn set_selected_value(
        &mut self,
        value: &Value<D>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_selected_values(std::slice::from_ref(value), window, cx);
    }

    /// Replaces the delegate's items, keeping the choice on the values that
    /// are still among them.
    pub fn set_items(&mut self, items: D, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_query(window, cx);
        let selection: Vec<(IndexPath, D::Item)> = self
            .selection
            .iter()
            .filter_map(|(_, item)| {
                let ix = items.position(item.value())?;
                Some((ix, items.item(ix)?.clone()))
            })
            .collect();
        self.list
            .update(cx, |list, _| list.delegate_mut().delegate = items);
        self.selection = selection;
        let cursor = self.selection.first().map(|(ix, _)| *ix);
        self.sync(cursor, window, cx);
        cx.notify();
    }

    /// Focuses the trigger.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    /// The list's current row.
    #[cfg(test)]
    pub(crate) fn current(&self, cx: &App) -> Option<IndexPath> {
        self.list.read(cx).selected_index()
    }

    /// Hands the choice to the rows, and puts the current row on `cursor`.
    fn sync(&self, cursor: Option<IndexPath>, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.selection.clone();
        self.list.update(cx, |list, cx| {
            list.delegate_mut().chosen = chosen;
            list.set_selected_index(cursor, window, cx);
            cx.notify();
        });
    }

    fn clear_query(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| {
            if !list.delegate().query.is_empty() {
                list.set_query("", window, cx);
            }
        });
    }

    /// Watches the focus handles whose loss closes the list: the trigger's,
    /// and the list's as it is now (its search field where it is
    /// searchable).
    fn watch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.list.read(cx).focus_handle(cx);
        for handle in [self.focus.clone(), list] {
            if !self.watched.contains(&handle) {
                self.subscriptions
                    .push(cx.on_blur(&handle, window, |state, window, cx| {
                        state.blurred(window, cx);
                    }));
                self.watched.push(handle);
            }
        }
    }

    fn blurred(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open && !self.watched.iter().any(|h| h.contains_focused(window, cx)) {
            self.close(window, cx);
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.side.set(None);
        self.held.set(None);
        if open {
            self.popover = Some(GlobalState::register_deferred_popover(cx));
            let cursor = self.selection.first().map(|(ix, _)| *ix);
            self.list.update(cx, |list, cx| {
                list.set_selected_index(cursor, window, cx);
                list.scroll_to_selected_item(window, cx);
            });
            let focus = self.list.read(cx).focus_handle(cx);
            focus.focus(window, cx);
        } else {
            self.popover = None;
        }
        cx.notify();
    }

    /// Opens the list, or closes it where it is open.
    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.dismiss(window, cx);
        } else if !self.disabled {
            self.set_open(true, window, cx);
        }
    }

    /// Closes the list without a choice and gives the trigger the focus.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        self.focus.focus(window, cx);
    }

    /// Closes the list without a choice: the current row back on the
    /// chosen one, the search cleared.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_query(window, cx);
        let cursor = self.selection.first().map(|(ix, _)| *ix);
        self.list
            .update(cx, |list, cx| list.set_selected_index(cursor, window, cx));
        self.set_open(false, window, cx);
    }

    /// The user chose the row `ix`: a single choice takes it alone and
    /// closes the list, a multiple one turns it on or off and keeps the
    /// list open; then [`DropDown::on_change`] runs with the values chosen.
    fn choose(&mut self, ix: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.list.read(cx).delegate().delegate.item(ix).cloned() else {
            return;
        };
        let mut selection = self.selection.clone();
        let changes: Vec<SearchableListChange> = if self.multiple {
            if selection.iter().any(|(_, s)| s.value() == item.value()) {
                vec![SearchableListChange::Deselect { index: ix }]
            } else {
                vec![SearchableListChange::Select { index: ix }]
            }
        } else {
            selection
                .iter()
                .map(|(index, _)| SearchableListChange::Deselect { index: *index })
                .chain([SearchableListChange::Select { index: ix }])
                .collect()
        };
        self.list.update(cx, |list, _| {
            list.delegate_mut()
                .delegate
                .on_will_change(&mut selection, &changes);
        });
        self.selection = selection;
        if self.multiple {
            self.sync(Some(ix), window, cx);
        } else {
            self.clear_query(window, cx);
            let at = self
                .list
                .read(cx)
                .delegate()
                .delegate
                .position(item.value())
                .unwrap_or(ix);
            if let Some((slot, _)) = self.selection.first_mut() {
                *slot = at;
            }
            self.sync(Some(at), window, cx);
            self.set_open(false, window, cx);
            self.focus.focus(window, cx);
        }
        let chosen = self.selection.clone();
        self.list.update(cx, |list, _| {
            list.delegate_mut().delegate.on_confirm(&chosen);
        });
        let values = self.selected_values();
        if let Some(f) = self.on_change.clone() {
            f(&values, window, cx);
        }
        cx.notify();
    }

    /// The enabled rows, in order.
    fn enabled_rows(&self, cx: &App) -> Vec<IndexPath> {
        let delegate = &self.list.read(cx).delegate().delegate;
        (0..delegate.sections_count(cx))
            .flat_map(|section| {
                (0..delegate.items_count(section))
                    .map(move |row| IndexPath::default().section(section).row(row))
            })
            .filter(|ix| {
                delegate
                    .item(*ix)
                    .is_some_and(|item| delegate.is_item_enabled(*ix, item, cx))
            })
            .collect()
    }

    /// A key on the closed trigger, as `QComboBox` takes it (kde-more.md
    /// K185): Down and Page Down choose the next row, Up and Page Up the one
    /// before, Home and End the first and the last, a letter the next row
    /// whose title starts with it, all without opening; Space, Alt+Down and
    /// F4 open the list. Whether it took the key; Enter and Return it never
    /// takes. A multiple choice opens alone.
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let keystroke = &event.keystroke;
        let m = keystroke.modifiers;
        let plain = !(m.control || m.alt || m.platform || m.function);
        let key = keystroke.key.as_str();
        if (key == "space" && plain) || (key == "down" && m.alt) || (key == "f4" && plain) {
            self.set_open(true, window, cx);
            return true;
        }
        if self.multiple || !plain {
            return false;
        }
        let rows = self.enabled_rows(cx);
        let current = self
            .selection
            .first()
            .and_then(|(ix, _)| rows.iter().position(|row| row == ix));
        let target = match key {
            "down" | "pagedown" => match current {
                Some(at) => rows.get(at + 1).copied(),
                None => rows.first().copied(),
            },
            "up" | "pageup" => match current {
                Some(at) => at.checked_sub(1).and_then(|at| rows.get(at).copied()),
                None => rows.first().copied(),
            },
            "home" => rows.first().copied(),
            "end" => rows.last().copied(),
            _ => {
                let Some(letter) = keystroke
                    .key_char
                    .as_deref()
                    .or(Some(key))
                    .filter(|c| !c.trim().is_empty() && c.chars().count() == 1)
                else {
                    return false;
                };
                let letter = letter.to_lowercase();
                let delegate = &self.list.read(cx).delegate().delegate;
                let start = current.map(|at| at + 1).unwrap_or_default();
                let count = rows.len();
                (0..count)
                    .filter_map(|step| rows.get((start + step) % count.max(1)).copied())
                    .find(|ix| {
                        delegate
                            .item(*ix)
                            .is_some_and(|item| item.title().to_lowercase().starts_with(&letter))
                    })
            }
        };
        if let Some(ix) = target
            && Some(ix) != self.selection.first().map(|(ix, _)| *ix)
        {
            self.choose(ix, window, cx);
        }
        true
    }

    /// Home and End on the open list: its current row to the first or the
    /// last enabled one (K185); whether it took the key.
    fn list_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let m = keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return false;
        }
        let rows = self.enabled_rows(cx);
        let target = match keystroke.key.as_str() {
            "home" => rows.first().copied(),
            "end" => rows.last().copied(),
            _ => return false,
        };
        if let Some(ix) = target {
            self.list.update(cx, |list, cx| {
                list.set_selected_index(Some(ix), window, cx);
                list.scroll_to_item(ix, ScrollStrategy::Nearest, window, cx);
            });
        }
        true
    }

    /// What the trigger names: the chosen row's title, the titles of a
    /// multiple choice joined by ", ", or `None` where none is chosen.
    fn title(&self) -> Option<SharedString> {
        if self.selection.is_empty() {
            return None;
        }
        let titles: Vec<SharedString> = self.selection.iter().map(|(_, i)| i.title()).collect();
        Some(titles.join(", ").into())
    }
}

/// The rows of a [`DropDown`]'s list: component's `ListDelegate` over the
/// application's `SearchableListDelegate`, which every question is handed
/// on to.
struct Rows<D: SearchableListDelegate> {
    delegate: D,
    owner: WeakEntity<DropDownState<D>>,
    /// The choice, read here as the list is drawn (the state is not
    /// readable while the list is).
    chosen: Vec<(IndexPath, D::Item)>,
    cursor: Option<IndexPath>,
    query: String,
    multiple: bool,
    highlight: bool,
}

impl<D: SearchableListDelegate> ListDelegate for Rows<D> {
    type Item = DropRow;

    fn perform_search(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> gpui::Task<()> {
        query.clone_into(&mut self.query);
        self.delegate.perform_search(query, window, cx)
    }

    fn sections_count(&self, cx: &App) -> usize {
        self.delegate.sections_count(cx)
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.delegate.items_count(section)
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<DropRow> {
        let item = self.delegate.item(ix)?;
        let checked = self.delegate.is_item_checked(ix, item, &self.chosen, cx);
        let enabled = self.delegate.is_item_enabled(ix, item, cx);
        let query = self.query.trim();
        let content = match self.delegate.render_item(ix, item, checked, window, cx) {
            Some(own) => own,
            None if self.highlight && !query.is_empty() => {
                match_highlighted(item.title(), query, cx).into_any_element()
            }
            None => item.render(window, cx).into_any_element(),
        };
        let follows =
            enabled && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| item_stated(r));
        let hover = follows.then(|| {
            Rc::new(cx.listener(move |list, _: &MouseMoveEvent, window, cx| {
                if list.selected_index() != Some(ix) {
                    list.set_selected_index(Some(ix), window, cx);
                    cx.notify();
                }
            })) as OnHover
        });
        Some(DropRow {
            id: ElementId::Name(format!("native-drop-row-{}-{}", ix.section, ix.row).into()),
            selected: false,
            checked,
            multiple: self.multiple,
            disabled: !enabled,
            content,
            hover,
        })
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        self.delegate.item(ix).map(SearchableListItem::title)
    }

    fn render_section_header(
        &mut self,
        section: usize,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        self.delegate.render_section_header(section, window, cx)
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.cursor = ix;
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let Some(ix) = self.cursor else {
            return;
        };
        let Some(item) = self.delegate.item(ix) else {
            return;
        };
        if !self.delegate.is_item_enabled(ix, item, cx) {
            return;
        }
        let owner = self.owner.clone();
        window.defer(cx, move |window, cx| {
            // The state is gone where its drop-down was dropped meanwhile.
            let _ = owner.update(cx, |state, cx| state.choose(ix, window, cx));
        });
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let owner = self.owner.clone();
        window.defer(cx, move |window, cx| {
            // As in `confirm`.
            let _ = owner.update(cx, |state, cx| state.dismiss(window, cx));
        });
    }
}

/// What the pointer moving over a row runs.
type OnHover = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut App)>;

/// One row of a [`DropDown`]'s list.
#[derive(IntoElement)]
struct DropRow {
    id: ElementId,
    selected: bool,
    checked: bool,
    multiple: bool,
    disabled: bool,
    content: AnyElement,
    hover: Option<OnHover>,
}

impl Selectable for DropRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

/// The mark a chosen row shows: `marks.check` at `checkbox.checkmark`'s
/// size and stroke in the row's text colour, else component's check.
fn check_mark(r: Option<&ResolvedTheme>, checked: bool) -> AnyElement {
    let mark = r.and_then(|r| {
        let check = r.checkbox.checkmark(WidgetState::NONE);
        let size = check
            .stated
            .contains(IconStated::SIZE)
            .then_some(check.size)?;
        let stroke = check
            .stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(check.stroke_width)
            .flatten()?;
        Some(Mark::in_text_colour(
            r.marks.check.as_ref()?,
            px(size),
            px(stroke),
        ))
    });
    let mark = match mark {
        Some(mark) => mark.into_any_element(),
        None => Icon::new(IconName::Check).xsmall().into_any_element(),
    };
    div()
        .debug_selector(|| "native-drop-row-check".into())
        .flex()
        .flex_none()
        .items_center()
        .when(!checked, |mark| mark.invisible())
        .child(mark)
        .into_any_element()
}

impl RenderOnce for DropRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let r = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        let Some(r) = r.filter(|r| item_stated(r)) else {
            let check = check_mark(r, self.checked);
            return ListRow::new(self.id)
                .selected(self.selected)
                .when_some(r.and_then(|r| r.combo_box.row_padding), |row, p| {
                    row.pt(px(p.top))
                        .pr(px(p.right))
                        .pb(px(p.bottom))
                        .pl(px(p.left))
                })
                .child(
                    div()
                        .flex()
                        .w_full()
                        .min_w_0()
                        .items_center()
                        .justify_between()
                        .child(div().min_w_0().truncate().child(self.content))
                        .child(check),
                )
                .into_any_element();
        };
        let selected = if self.selected {
            WidgetState::SELECTED
        } else {
            WidgetState::NONE
        };
        let disabled = if self.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let state = selected | disabled;
        let Ok(frame) = PartFrame::new(&r.combo_box.item(state), "combo_box.item") else {
            return ListRow::new(self.id)
                .selected(self.selected)
                .child(self.content)
                .into_any_element();
        };
        let (text, home) = row_text(r, state);
        let font = LabelFont::of(&text, r.typography.line_height_multiplier, home).ok();
        let colour = crate::text_color_of(&text);
        let check = self.multiple.then(|| check_mark(Some(r), self.checked));
        let label = match font {
            Some(font) => font.text(),
            None => div(),
        };
        let row = frame
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .when_some(r.combo_box.row_padding, |row, p| {
                row.pt(px(p.top))
                    .pr(px(p.right))
                    .pb(px(p.bottom))
                    .pl(px(p.left))
            })
            .when_some(colour, |row, c| row.text_color(c))
            .child(label.min_w_0().truncate().child(self.content))
            .children(check);
        let selector = self.id.to_string();
        div()
            .id(self.id)
            .debug_selector(move || selector.clone())
            .w_full()
            .when_some(self.hover, |row, hover| {
                row.on_mouse_move(move |event, window, cx| hover(event, window, cx))
            })
            .child(row)
            .into_any_element()
    }
}

/// `text` with every case-insensitive occurrence of `query` set on
/// `colors.find_highlight` (kde-more.md K71), the letters keeping their own
/// colour: for a row's title while its list is searched, an application's
/// `SearchableListItem::render_highlighted` and a command's row. Where the
/// theme states no `find_highlight`, or none is installed, nothing is
/// marked.
///
/// The text is laid out as a row of pieces, each match a piece on its fill:
/// `StyledText::with_highlights` checks its ranges only in a debug build
/// (the crate's clippy.toml).
pub fn match_highlighted(text: impl Into<SharedString>, query: &str, cx: &App) -> Div {
    let text: SharedString = text.into();
    let row = div().flex().flex_row().whitespace_nowrap();
    let fill = ThemeSource::of(cx)
        .and_then(|ThemeSource::Next(r)| r.colors.find_highlight)
        .map(crate::hsla);
    let Some(fill) = fill else {
        return row.child(text);
    };
    let mut pieces: Vec<AnyElement> = Vec::new();
    let mut from = 0;
    let piece = |range: std::ops::Range<usize>| -> Option<SharedString> {
        text.get(range)
            .filter(|s| !s.is_empty())
            .map(|s| SharedString::from(s.to_owned()))
    };
    for range in match_ranges(&text, query) {
        if let Some(plain) = piece(from..range.start) {
            pieces.push(div().child(plain).into_any_element());
        }
        let end = range.end;
        if let Some(found) = piece(range) {
            pieces.push(div().bg(fill).child(found).into_any_element());
        }
        from = end;
    }
    if let Some(rest) = piece(from..text.len()) {
        pieces.push(div().child(rest).into_any_element());
    }
    row.children(pieces)
}

/// The byte ranges of `text` that `query` matches, compared in lowercase,
/// not overlapping, each on `text`'s character boundaries.
pub(super) fn match_ranges(text: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    // Each lowercase character with the byte range of the character of
    // `text` it comes from.
    let lowered: Vec<(char, usize, usize)> = text
        .char_indices()
        .flat_map(|(at, c)| {
            let end = at + c.len_utf8();
            c.to_lowercase().map(move |l| (l, at, end))
        })
        .collect();
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut ranges = Vec::new();
    if wanted.is_empty() {
        return ranges;
    }
    let mut i = 0;
    while i + wanted.len() <= lowered.len() {
        let window = lowered.get(i..i + wanted.len()).unwrap_or_default();
        if window.iter().map(|(c, _, _)| *c).eq(wanted.iter().copied())
            && let (Some(first), Some(last)) = (window.first(), window.last())
        {
            ranges.push(first.1..last.2);
            i += wanted.len();
        } else {
            i += 1;
        }
    }
    ranges
}

/// A combo box, a button that opens a list to choose from (0.8.3 spec, the
/// gpui part, G8), over a [`DropDownState`].
///
/// * **Trigger:** `combo_box.field` at its state (DISABLED, OPEN, FOCUSED or
///   FOCUS_VISIBLE) through an answering [`PartFrame`], padded by its
///   padding inside its line; the chosen title in `combo_box.label`'s font
///   and colour, under the pointer `combo_box.label(HOVER)`'s, or the
///   placeholder in `input.placeholder`'s; the arrow `marks.arrow` at
///   `combo_box.chevron`'s size and stroke in its colour, under the pointer
///   its HOVER colour, centred in a column `combo_box.arrow_area_width` wide
///   at the line's inner edge (mirrored right to left), else component's
///   chevron; the theme's ring while it has the focus; a disabled one faded
///   once by `combo_box.disabled_opacity`.
/// * **Panel:** `combo_box.list`, else `popover.panel`, through a
///   [`PartFrame`] appearing by its transition, below the trigger at the
///   list's top margin (above at its bottom margin where there is no room
///   below), as wide as the trigger less the list's side margins; the list
///   inside it at the part's padding from the line's inner edge, at most
///   `combo_box.max_rows` rows high before it scrolls (component's 20 rem
///   where unstated), with the theme's scroll bar.
/// * **Rows:** `combo_box.item` and `combo_box.item_label` where the theme
///   states the item (K132: the pointer moves the current row, a single
///   choice shows no check), else the list's own [`ListRow`]; a chosen row
///   of a multiple choice is marked by `marks.check`.
/// * **Keys:** as `QComboBox` (K185), closed: Down, Page Down, Up, Page Up,
///   Home, End and a letter choose without opening, Space, Alt+Down and F4
///   open, Enter and Return are left to the window; open: Up, Down, Home and
///   End move the current row, Enter chooses it, Escape closes the list.
///
/// Without an installed theme, or where [`DropDownLook::of`] gives
/// [`Unmapped`](crate::Unmapped), the trigger is drawn in
/// gpui-component's colours and the panel in its popover's look.
#[derive(IntoElement)]
pub struct DropDown<D: SearchableListDelegate> {
    state: Entity<DropDownState<D>>,
    placeholder: Option<SharedString>,
    search_placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    searchable: bool,
    multiple: bool,
    highlight: bool,
    disabled: bool,
    on_change: Option<ChangeHandler<D>>,
    style: StyleRefinement,
    id: Option<ElementId>,
}

impl<D: SearchableListDelegate> DropDown<D> {
    /// A drop-down over `state`.
    #[must_use]
    pub fn new(state: &Entity<DropDownState<D>>) -> Self {
        Self {
            state: state.clone(),
            placeholder: None,
            search_placeholder: None,
            accessibility_label: None,
            searchable: false,
            multiple: false,
            highlight: false,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
            id: None,
        }
    }

    /// The trigger's id, which its parts' debug selectors start with
    /// (`{id}`, `{id}-label`, `{id}-arrow`); else one of the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The text the trigger shows while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// The text the list's search field shows while it is empty.
    #[must_use]
    pub fn search_placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(text.into());
        self
    }

    /// The name a screen reader gives the trigger.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Whether the list has a search field (component's).
    #[must_use]
    pub fn searchable(mut self, on: bool) -> Self {
        self.searchable = on;
        self
    }

    /// Whether several rows can be chosen: each choice turns a row on or
    /// off and the list stays open.
    #[must_use]
    pub fn multiple(mut self, on: bool) -> Self {
        self.multiple = on;
        self
    }

    /// Whether a row's title marks what the search matched
    /// ([`match_highlighted`]); off by default.
    #[must_use]
    pub fn highlight_matches(mut self, on: bool) -> Self {
        self.highlight = on;
        self
    }

    /// Disabled or not.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs after each choice the user makes, with all values that are
    /// chosen then; never for a disabled row or a list closed without a
    /// choice.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(&[Value<D>], &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl<D: SearchableListDelegate> Styled for DropDown<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The part of each side's line that lies inside the edge, top, right,
/// bottom, left, as `button::bands_inside` gives it; 0 where none.
fn inside(part: &PartStyle, home: &'static str) -> [f32; 4] {
    super::button::bands_inside(part, home).map(Option::unwrap_or_default)
}

impl<D: SearchableListDelegate> RenderOnce for DropDown<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            placeholder,
            search_placeholder,
            accessibility_label,
            searchable,
            multiple,
            highlight,
            disabled,
            on_change,
            style,
            id,
        } = self;
        state.update(cx, |s, cx| {
            s.multiple = multiple;
            s.disabled = disabled;
            s.on_change = on_change;
            if disabled && s.open {
                s.close(window, cx);
            }
            s.list.update(cx, |list, cx| {
                list.set_searchable(searchable, cx);
                let rows = list.delegate_mut();
                rows.multiple = multiple;
                rows.highlight = highlight;
            });
            s.watch(window, cx);
        });
        let id =
            id.unwrap_or_else(|| ElementId::from(("native-drop-down", state.entity_id().as_u64())));
        let (open, focus, title, bounds) = {
            let s = state.read(cx);
            (s.open, s.focus.clone(), s.title(), s.trigger)
        };
        let focused = !disabled && focus.is_focused(window);
        let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
        let mut at = WidgetState::NONE;
        if disabled {
            at |= WidgetState::DISABLED;
        }
        if open {
            at |= WidgetState::OPEN;
        }
        let label = div()
            .id((id.clone(), "label"))
            .debug_selector({
                let id = id.clone();
                move || format!("{id}-label")
            })
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate()
            .child(title.clone().or(placeholder).unwrap_or_default());
        let trigger = div()
            .id(id.clone())
            .debug_selector({
                let id = id.clone();
                move || format!("{id}")
            })
            .role(Role::ComboBox)
            .aria_expanded(open)
            .when_some(title.clone(), |t, title| t.aria_value(title))
            .when_some(accessibility_label, |t, label| t.aria_label(label))
            .key_context("NativeDropDown")
            .when(!disabled, |t| t.track_focus(&focus.clone().tab_stop(true)))
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |s, _| s.trigger = bounds)
            })
            .when(!disabled, |t| {
                let keys = state.clone();
                t.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if keys.read(cx).open {
                        return;
                    }
                    if keys.update(cx, |s, cx| s.key(event, window, cx)) {
                        cx.stop_propagation();
                    }
                })
                .when(!open, |t| {
                    let state = state.clone();
                    // gpui clicks a focused element on Enter and Space too;
                    // the keys are taken by `DropDownState::key` alone.
                    t.on_click(move |event, window, cx| {
                        if !matches!(event, gpui::ClickEvent::Keyboard(_)) {
                            state.update(cx, |s, cx| s.toggle(window, cx));
                        }
                    })
                })
            })
            .group(GROUP);
        let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        let trigger = match theme {
            Some(r) => match themed(
                r,
                trigger,
                label,
                &id,
                at,
                seen,
                title.is_some(),
                window,
                cx,
            ) {
                Ok(trigger) => trigger,
                Err((trigger, label)) => fallback(trigger, label, disabled, focused || open, cx),
            },
            None => fallback(trigger, label, disabled, focused || open, cx),
        };
        let panel = open.then(|| panel(&state, &id, theme, search_placeholder, bounds, cx));
        div()
            .relative()
            .refine_style(&style)
            .child(trigger)
            .children(panel)
    }
}

/// The trigger drawn by `r` at `at`, its label `label` the title where
/// `titled`, else the placeholder; or both handed back where
/// [`DropDownLook::of`] or the field's frame gives [`Unmapped`].
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn themed(
    r: &ResolvedTheme,
    trigger: gpui::Stateful<gpui::Div>,
    label: gpui::Stateful<gpui::Div>,
    id: &ElementId,
    at: WidgetState,
    seen: Option<bool>,
    titled: bool,
    window: &mut Window,
    cx: &App,
) -> Result<AnyElement, (gpui::Stateful<gpui::Div>, gpui::Stateful<gpui::Div>)> {
    let shown = seen.map_or(WidgetState::NONE, |by_key| {
        super::shown_focus(
            r,
            by_key,
            OwnTrigger::AnyFocus,
            |r, s| r.combo_box.field(s | at),
            RingHomes::COMBO_BOX,
        )
    });
    let disabled = at.contains(WidgetState::DISABLED);
    let Ok(mut look) = DropDownLook::of(r, at | shown) else {
        return Err((trigger, label));
    };
    // The arrow turns on any focus, as Breeze's on `State_HasFocus` (K44),
    // while the field and its ring answer the focus they show.
    if let Some(by_key) = seen {
        (look.chevron, look.hover_chevron) = chevron_colours(r, at | super::focus_state(by_key));
    }
    let frame = if disabled {
        PartFrame::new(&look.field.rest, "combo_box.field")
    } else {
        PartFrame::answering((id.clone(), "field"), &look.field, "combo_box.field")
    };
    let Ok(frame) = frame else {
        return Err((trigger, label));
    };
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let resting = r.combo_box.field(WidgetState::NONE);
    let bands = inside(&resting, "combo_box.field");
    let [top, right, bottom, left] = crate::padding_of(&resting).map(Option::unwrap_or_default);
    let label = look.font.text().flex_1().min_w_0().child(label).map(|l| {
        if titled {
            let hover = look.hover_label;
            l.text_color(look.label)
                .group_hover(GROUP, move |s| s.text_color(hover))
        } else {
            l.when_some(look.placeholder, |l, c| l.text_color(c))
        }
    });
    let glyph = match &look.arrow {
        Some((mark, size, stroke)) => {
            Mark::in_text_colour(mark, px(*size), px(*stroke)).into_any_element()
        }
        None => Icon::new(IconName::ChevronDown)
            .when_some(look.chevron_size, |icon, size| {
                icon.with_size(Size::Size(px(size)))
            })
            .into_any_element(),
    };
    let arrow = div()
        .debug_selector({
            let id = id.clone();
            move || format!("{id}-arrow")
        })
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .text_color(look.chevron.unwrap_or(cx.theme().muted_foreground))
        .when(!disabled, |a| {
            a.when_some(look.hover_chevron, |a, c| {
                a.group_hover(GROUP, move |s| s.text_color(c))
            })
        })
        .when_some(look.column, |a, w| a.w(px(w)).self_stretch())
        .child(glyph);
    // Leading and trailing: the right is the trailing side, the left right
    // to left (`LayoutDirection::global`).
    let (lead, trail, lead_band, trail_band) = if rtl {
        (right, left, bands[1], bands[3])
    } else {
        (left, right, bands[3], bands[1])
    };
    // The arrow's column lies at the line's inner edge, the trailing
    // padding between it and the label (K45); without a column the arrow is
    // the row's last content, inside the padding.
    let trail_inset = if look.column.is_some() {
        trail_band
    } else {
        trail + trail_band
    };
    let (start, end) = (px(lead + lead_band), px(trail_inset));
    let row = frame
        .flex()
        .w_full()
        .items_center()
        .when(rtl, |f| f.flex_row_reverse())
        .pt(px(top + bands[0]))
        .pb(px(bottom + bands[2]))
        .map(|f| {
            if rtl {
                f.pr(start).pl(end)
            } else {
                f.pl(start).pr(end)
            }
        })
        .when_some(
            crate::radius_of(&r.combo_box.field(at | shown)),
            |f, radius| f.rounded(px(radius.max(0.0))),
        )
        .when_some(resting.min_size[1], |f, h| f.min_h(px(h)))
        .child(label)
        .when(look.column.is_some(), |f| {
            f.child(div().flex_none().w(px(trail)))
        })
        .child(arrow);
    let ring = seen.and_then(|by_key| {
        ThemeSource::of(cx)?.ring(
            by_key,
            OwnTrigger::AnyFocus,
            move |r, s| r.combo_box.field(s | at),
            RingHomes::COMBO_BOX,
        )
    });
    let row = match ring {
        Some(ring) => ring.draw(row, window),
        None => row,
    };
    Ok(trigger
        .flex()
        .when_some(resting.min_size[0], |t, w| t.min_w(px(w)))
        .when(disabled, |t| {
            t.when_some(look.disabled_opacity, |t, o| t.opacity(o))
        })
        .child(row)
        .into_any_element())
}

/// The trigger in gpui-component's look: its input's background and line,
/// its ring colour while focused or open, its own fade where disabled, and
/// its caret (select.rs, `SelectState::render`).
fn fallback(
    trigger: gpui::Stateful<gpui::Div>,
    label: gpui::Stateful<gpui::Div>,
    disabled: bool,
    outlined: bool,
    cx: &App,
) -> AnyElement {
    let t = cx.theme();
    // component's disabled select fades to half (select.rs,
    // `SelectState::render`, `opacity(0.5)`).
    let faded = 0.5;
    trigger
        .flex()
        .items_center()
        .justify_between()
        .gap_1()
        .border_1()
        .border_color(if outlined && !disabled {
            t.ring
        } else {
            t.input
        })
        .bg(t.input_background())
        .text_color(t.foreground)
        .rounded(t.radius)
        .input_size(Size::Medium)
        .input_text_size(Size::Medium)
        .when(disabled, |t| t.opacity(faded))
        .child(label)
        .child(gpui_component::select::Caret::new(Size::Medium).text_color(t.muted_foreground))
        .into_any_element()
}

/// The open list of the drop-down over `state`, placed by its trigger's
/// `bounds`.
fn panel<D: SearchableListDelegate>(
    state: &Entity<DropDownState<D>>,
    id: &ElementId,
    theme: Option<&ResolvedTheme>,
    search_placeholder: Option<SharedString>,
    bounds: Bounds<Pixels>,
    cx: &App,
) -> AnyElement {
    let s = state.read(cx);
    let (list, side, held) = (s.list.clone(), s.side.clone(), s.held.clone());
    let part = theme.map(panel_part);
    let frame = part
        .as_ref()
        .and_then(|(part, home)| PartFrame::new(part, home).ok())
        .map(|frame| frame.appearing((id.clone(), "panel")));
    let (margin, inset) = match (&part, &frame) {
        (Some((part, home)), Some(_)) => {
            let side = |bit: PartStated, v: f32| {
                if part.stated.contains(bit) { v } else { 0.0 }
            };
            let m = &part.margin;
            let margin = [
                side(PartStated::MARGIN_TOP, m.top),
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_BOTTOM, m.bottom),
                side(PartStated::MARGIN_LEFT, m.left),
            ];
            let bands = inside(part, home);
            let padding = crate::padding_of(part).map(Option::unwrap_or_default);
            let inset = [
                bands[0] + padding[0],
                bands[1] + padding[1],
                bands[2] + padding[2],
                bands[3] + padding[3],
            ];
            (margin, inset)
        }
        _ => ([0.0; 4], [0.0; 4]),
    };
    let [mt, mr, mb, ml] = margin;
    let width = (bounds.size.width - px(ml + mr)).max(px(0.));
    let mut anchor = bounds;
    anchor.origin.x += px(ml);
    anchor.size.width = width;
    let max_h: gpui::Length = match theme
        .filter(|r| item_stated(r))
        .and_then(|r| Some((r.combo_box.max_rows?, row_height(r)?)))
    {
        Some((rows, height)) => px(rows.max(1) as f32 * height).into(),
        // component's greatest height (searchable_list/state.rs,
        // `menu_max_h`).
        None => gpui::rems(20.).into(),
    };
    let above = side.get() == Some(Placement::Top);
    let handle = list.read(cx).scroll_handle().clone();
    let items = List::new(&list)
        .scrollbar_visible(false)
        .when_some(search_placeholder, |l, p| l.search_placeholder(p))
        .max_h(max_h);
    let items = div()
        .when_some(held.get().filter(|_| above), |d, h| d.min_h(h))
        .on_prepaint({
            let held = held.clone();
            move |bounds, _, _| {
                if held.get().is_none() {
                    held.set(Some(bounds.size.height));
                }
            }
        })
        .child(ScrollBars::new((id.clone(), "bars"), items).vertical(&handle));
    // A negative inset lets the rows reach over the line (K131): gpui takes
    // no negative padding, so it is laid as a negative margin.
    let [it, ir, ib, il] = inset;
    let content = div()
        .flex()
        .flex_col()
        .pt(px(it.max(0.0)))
        .pr(px(ir.max(0.0)))
        .pb(px(ib.max(0.0)))
        .pl(px(il.max(0.0)))
        .mt(px(it.min(0.0)))
        .mr(px(ir.min(0.0)))
        .mb(px(ib.min(0.0)))
        .ml(px(il.min(0.0)))
        .child(items);
    let surface = match frame {
        Some(frame) => frame.w(width).child(content).into_any_element(),
        None => div()
            .w(width)
            .popover_style(cx)
            .child(content)
            .into_any_element(),
    };
    let dismiss = state.clone();
    let surface = div()
        .id((id.clone(), "popup"))
        .debug_selector(|| "native-drop-down-panel".into())
        .occlude()
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
        .on_mouse_down_out(move |_, window, cx| {
            dismiss.update(cx, |s, cx| s.close(window, cx));
        })
        .on_action(|_: &gpui_base::actions::Cancel, _, _| {})
        .on_key_down({
            let state = state.clone();
            move |event: &KeyDownEvent, window, cx| {
                if state.update(cx, |s, cx| s.list_key(event, window, cx)) {
                    cx.stop_propagation();
                }
            }
        })
        .child(surface);
    let placement = side.get().unwrap_or(Placement::Bottom);
    let offset = if placement == Placement::Top { mb } else { mt };
    let positioner = Positioner::side(anchor)
        .placement(placement)
        .align(Align::Start)
        .offset(px(offset))
        .on_position(move |position| {
            if side.get().is_none() {
                side.set(position.placement);
            }
        })
        .child(surface);
    let layer = deferred(positioner).with_priority(gpui_base::POPUP_PRIORITY);
    #[cfg(feature = "gpui-fast")]
    let layer = if gpui_base::popups_beyond_window(cx) {
        layer.beyond_window()
    } else {
        layer
    };
    layer.into_any_element()
}
