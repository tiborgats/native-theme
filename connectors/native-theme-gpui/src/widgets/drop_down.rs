//! Drop-down lists (0.8.3 spec, the gpui part, G8): [`DropDown`], a combo
//! box over a [`DropDownState`] drawn from `combo_box`'s parts, whose open
//! list is gpui-component's `List` in the theme's panel; and
//! [`match_highlighted`], a row's text with what a search matched marked as
//! the theme marks a found text.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Div, ElementId, Entity, FocusHandle,
    Focusable as _, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, RenderOnce, Role, ScrollEvent,
    ScrollStrategy, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Subscription, Task, WeakEntity, Window, canvas, deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{Align, DeferredPopover, GlobalState, Placement, Positioner};
use gpui_component::input::{
    Enter, Escape, Input, InputEditsEvent, InputEvent, InputState, MoveDown, MovePageDown,
    MovePageUp, MoveUp, Paste, Redo, Undo,
};
use gpui_component::list::{List, ListDelegate, ListState};
use gpui_component::searchable_list::{
    SearchableListChange, SearchableListDelegate, SearchableListItem, SearchableVec,
};
use gpui_component::{
    ActiveTheme as _, ElementExt as _, Icon, IconName, IndexPath, Selectable, Sizable as _, Size,
    StyleSized as _, StyledExt as _, ThemeStyled as _,
};
use native_theme::{
    Color, ColorSwatch, Edges, IconStated, IconStyle, ListQuery, MarkShape, PartStated, PartStyle,
    ResolvedTheme, TextStyle, WidgetState, win_ui_search_key,
};

use super::dim::Dim;
use super::frame::{
    Fade, FramePointer, Motion, Place, Spot, SpotFade, Tint, line_room, pointer_area, under_pointer,
};
use super::interaction::Toolkit;
use super::list_keys::letter_of;
use super::list_select::{in_view, page_row};
use super::popup::{Inert, Linger, QtPlaced};
use super::unroll::{Unroll, Unrolling};
use super::{
    ButtonIcon, FrameParts, LabelFont, ListRow, Mark, OwnTrigger, Part, PartBounds, PartFrame,
    RingHomes, ScrollBars, ThemeSource, at_opacity, colour_at, focus_seen, focus_seen_pressed,
    item_opacity, item_picture_opacity, keys, length, list_row, shadows,
};
use crate::{Mapped, Unmapped};

mod check;
mod icon;

/// The value a delegate's item holds.
type Value<D> = <<D as SearchableListDelegate>::Item as SearchableListItem>::Value;

/// What [`DropDown::on_change`] is handed.
type ChangeHandler<D> = Rc<dyn Fn(&[Value<D>], &mut Window, &mut App)>;

/// Asks the application instead of choosing an item's row, or tells that it
/// is chosen as any: a [`ColorField`]'s custom row.
type TakesRow<D> = Rc<dyn Fn(&<D as SearchableListDelegate>::Item, &mut Window, &mut App) -> bool>;

/// The leading icon of an item's row ([`DropDown::row_icon`]).
type RowIconOf<D> = Rc<dyn Fn(&<D as SearchableListDelegate>::Item) -> Option<ButtonIcon>>;

/// The group a trigger names itself by, whose hover its label and arrow
/// follow.
const GROUP: &str = "native-drop-down";

/// The group a colour's row's text takes its hovered colour from.
const ROW_GROUP: &str = "native-drop-row";

/// The inset of gpui-component's `Select` between its open list's edge and
/// the rows, `DROPDOWN_LIST_PADDING` (`src/sizing.rs`), which is private.
const LIST_INSET: f32 = 4.0;

/// What a [`DropDown`]'s trigger paints in one state, from `ComboBoxWidget`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DropDownLook {
    /// `combo_box.field` at the state, and with HOVER and PRESSED added.
    pub field: FrameParts,
    /// `combo_box.label(state).color`.
    label: Hsla,
    /// `combo_box.label(state | HOVER).color`, the label's where unstated;
    /// a disabled trigger's keeps its own but under `combo_box.interaction`.
    hover_label: Hsla,
    /// `combo_box.placeholder(state).color` (kde-more.md K820), else
    /// `input.placeholder(state).color`.
    placeholder: Option<Hsla>,
    /// `combo_box.chevron(state).color`; `None` where unstated, for the
    /// toolkit's `muted_foreground`, or the label's colour in a disabled
    /// trigger no opacity dims.
    chevron: Option<Hsla>,
    /// `combo_box.chevron(state | HOVER).color`.
    hover_chevron: Option<Hsla>,
    /// `marks.arrow` at the chevron's size and stroke, where all three are
    /// stated.
    arrow: Option<(MarkShape, f32, f32)>,
    /// `combo_box.chevron_shape` likewise, which the trigger draws as it
    /// stands in place of `marks.arrow`.
    chevron_shape: Option<(MarkShape, f32, f32)>,
    /// The chevron's size where stated, for component's chevron.
    chevron_size: Option<f32>,
    /// `combo_box.arrow_area_width`.
    column: Option<f32>,
    /// `combo_box.arrow_inset`: the column's distance from the field's
    /// trailing edge, its line within it.
    arrow_inset: Option<f32>,
    /// `combo_box.label(NONE)`'s font.
    font: LabelFont,
}

impl DropDownLook {
    /// `marks.arrow` with the size and the stroke it is drawn at; `None`
    /// where the theme leaves one of them unstated.
    pub(super) fn arrow(&self) -> Option<(MarkShape, f32, f32)> {
        self.arrow.clone()
    }

    /// The look of a drop-down's trigger under the 0.8.0 theme `r` at
    /// `state` (DISABLED, OPEN, FOCUSED, FOCUS_VISIBLE).
    ///
    /// # Errors
    ///
    /// [`Unmapped`], naming the home, where the label
    /// leaves its colour unstated at `state`, or its family, size, weight or
    /// slant unstated at rest, or where `combo_box.field` or
    /// `combo_box.arrow_button` states in one of its three looks what a
    /// [`PartFrame`] cannot draw. [`DropDown`] draws
    /// gpui-component's look in its place then.
    pub fn of(r: &ResolvedTheme, state: WidgetState) -> Mapped<Self> {
        Self::dimmed(r, state, Dim::default()).map(|(look, _)| look)
    }

    /// [`Self::of`], a disabled trigger's parts dimmed by `dim`, and the box
    /// behind its chevron ([`arrow_button`]).
    fn dimmed(r: &ResolvedTheme, state: WidgetState, dim: Dim) -> Mapped<(Self, Option<Spot>)> {
        let field = FrameParts::of(state, |s| dim.part(s, |s| r.combo_box.field(s)));
        PartFrame::answering("look", &field, "combo_box.field")?;
        let on = |s| on_field(r, s, dim);
        let label_at = |s| crate::text_color_of(&on(s).text(s, |s| r.combo_box.label(s)));
        let label = label_at(state).ok_or(Unmapped("combo_box.label"))?;
        let pointed = under_pointer(state, Toolkit::combo_box(r) == Some(Toolkit::Qt));
        let hover_label = label_at(pointed).unwrap_or(label);
        let chevron = r.combo_box.chevron(state);
        let (chevron_colour, hover_chevron) = chevron_colours(r, state, dim);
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
        let drawn = |shape: &Option<MarkShape>| Some((shape.clone()?, size?, stroke?));
        let area = arrow_button(r, state, dim)?;
        let look = Self {
            field,
            label,
            hover_label,
            placeholder: crate::text_color_of(
                &on(state).text(state, |s| r.combo_box.placeholder(s)),
            )
            .or_else(|| crate::text_color_of(&on(state).text(state, |s| r.input.placeholder(s)))),
            chevron: chevron_colour,
            hover_chevron,
            arrow: drawn(&r.marks.arrow),
            chevron_shape: drawn(&r.combo_box.chevron_shape),
            chevron_size: size,
            column: r
                .combo_box
                .arrow_area_width
                .filter(|w| w.is_finite() && *w >= 0.0),
            arrow_inset: r
                .combo_box
                .arrow_inset
                .filter(|inset| inset.is_finite() && *inset >= 0.0),
            font: LabelFont::of(
                &r.combo_box.label(WidgetState::NONE),
                r.typography.line_height_multiplier,
                "combo_box.label",
            )?,
        };
        Ok((look, area))
    }
}

/// `combo_box.arrow_button`, the box behind the chevron of a combo box at
/// `state`, dimmed by `dim`; `None` where the theme states neither a size, a
/// fill nor a line for it.
fn arrow_button(r: &ResolvedTheme, state: WidgetState, dim: Dim) -> Mapped<Option<Spot>> {
    let parts = arrow_parts(state, |s| dim.part(s, |s| r.combo_box.arrow_button(s)));
    Spot::boxed(&parts, "combo_box.arrow_button", Place::Middle)
}

/// The looks of a box behind an arrow at `state`, `part` giving its style.
fn arrow_parts(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> FrameParts {
    if state.contains(WidgetState::DISABLED) {
        FrameParts::inert(state, false, part)
    } else {
        FrameParts::of(state, part)
    }
}

/// `combo_box.edit_arrow_button`, the box an editable combo box has behind its
/// arrow in place of [`arrow_button`]'s, at the trailing edge of the field
/// (windows-rows.md W-129), which may show in no state; `None` where the
/// theme states nothing of it.
fn edit_arrow_button(
    r: &ResolvedTheme,
    state: WidgetState,
    dim: Dim,
    rtl: bool,
) -> Option<Mapped<Option<Spot>>> {
    let parts = arrow_parts(state, |s| {
        let part = dim.part(s, |s| r.combo_box.edit_arrow_button(s));
        at_fields_end(part, edit_corners(r, s), rtl)
    });
    let stated = !parts.rest.stated.is_empty();
    stated.then(|| Spot::boxed(&parts, "combo_box.edit_arrow_button", Place::End))
}

/// The corners of an editable combo box at `state`: `combo_box.edit_field`'s
/// where that states them, else `combo_box.field`'s; `None` where the theme
/// states neither.
pub(super) fn edit_corners(r: &ResolvedTheme, state: WidgetState) -> Option<native_theme::Corners> {
    [r.combo_box.edit_field(state), r.combo_box.field(state)]
        .into_iter()
        .find(|part| part.stated.contains(PartStated::CORNERS))
        .map(|part| part.corners)
}

/// `part`, the box behind an editable combo box's arrow, rounded at the
/// field's end as the `field` is, where the box states no corners of its own.
fn at_fields_end(
    mut part: PartStyle,
    field: Option<native_theme::Corners>,
    rtl: bool,
) -> PartStyle {
    let corners = PartStated::CORNERS;
    let Some(field) = field else {
        return part;
    };
    if part.stated.is_empty() || part.stated.contains(corners) {
        return part;
    }
    let Ok(radii) = super::ring_corners(&field, "combo_box.edit_field.corners") else {
        return part;
    };
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let at = |end: bool, radius: f32| if end { radius } else { 0.0 };
    part.corners = field;
    part.corners.radius = native_theme::CornerRadius::PerCorner {
        top_left: at(rtl, top_left),
        top_right: at(!rtl, top_right),
        bottom_right: at(!rtl, bottom_right),
        bottom_left: at(rtl, bottom_left),
    };
    part.stated |= corners;
    part
}

/// `arrow`, the chevron's column, with `area` behind the chevron, which then
/// stands in its middle; `free`, where the theme states no width for the
/// column, as wide as the box and its margin.
fn on_area<E: Styled + ParentElement>(arrow: E, area: Spot, free: bool) -> E {
    let [top, right, bottom, left] = area.room();
    let [width, _] = area.size();
    let arrow = if free {
        arrow.min_w(px(left + width + right))
    } else {
        arrow
    };
    arrow
        .pt(px(top))
        .pr(px(right))
        .pb(px(bottom))
        .pl(px(left))
        .self_stretch()
        .child(area.over())
}

/// The bar at the start of a row of the open list at `state`,
/// `combo_box.selection_indicator`; `None` where the theme states no fill
/// for it.
fn row_bar(r: &ResolvedTheme, state: WidgetState) -> Mapped<Option<Spot>> {
    let part = |s| Dim::of(r).part(s, |s| r.combo_box.selection_indicator(s));
    let parts = if state.contains(WidgetState::DISABLED) {
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        FrameParts::inert(state, answers, part)
    } else {
        FrameParts::pointed(state, part)
    };
    Spot::of(&parts, "combo_box.selection_indicator", Place::Start)
}

/// `dim` for what stands on `combo_box.field` at `state`, over the window's
/// background.
fn on_field(r: &ResolvedTheme, state: WidgetState, dim: Dim) -> Dim {
    dim.on(state, r.colors.window.background, |s| r.combo_box.field(s))
}

/// `combo_box.chevron`'s colour at `state` and with HOVER added, dimmed by
/// `dim` in a disabled trigger, each `None` where unstated.
fn chevron_colours(
    r: &ResolvedTheme,
    state: WidgetState,
    dim: Dim,
) -> (Option<Hsla>, Option<Hsla>) {
    let colour = |state: WidgetState| {
        let icon = on_field(r, state, dim).icon_beside(
            state,
            |s| r.combo_box.chevron(s),
            |s| r.combo_box.label(s),
        );
        icon.stated
            .contains(IconStated::COLOR)
            .then(|| crate::icon_color(&icon))
    };
    (colour(state), colour(state | WidgetState::HOVER))
}

/// Whether `r` states anything on `combo_box.item` in a row's states:
/// where it does, the rows are drawn from it; K132's two behaviours (the
/// pointer moves the current row; a single choice has no check) hold where
/// the theme states `combo_box.interaction` too ([`qcombo`]).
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

/// Whether the installed theme states Qt's combo box (`combo_box.interaction`
/// `QComboBox`, K185, K132): its keys closed and open, and the open list's
/// one current row. Where it does not, a press opens and chooses, gpui's
/// click on Enter and Space opens, and the open list's keys are
/// gpui-component's `List`'s.
fn qcombo(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::Qt)
}

/// Whether the theme states WinUI 3's combo box (`combo_box.interaction`
/// `WinUiComboBox`).
fn winui(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::WinUi)
}

/// Whether the theme states GNOME's combo box (`combo_box.interaction`
/// `GtkDropDown`).
fn gtk(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::Gtk)
}

/// How long after its last letter the word typed on WinUI 3's combo box ends
/// (windows.md E57).
const WORD_ENDS: Duration = Duration::from_millis(1000);

/// A text typed in WinUI 3's combo box, which a row's title begins with or
/// not ([`DropDownState::begins`]).
struct Sought {
    /// Its length in UTF-16 units.
    long: usize,
    /// Its [`win_ui_search_key`]; empty where the text begins with a space,
    /// of either width, which the key leaves out and no title begins with:
    /// a title's leading spaces alone are left out (windows.md E149).
    key: String,
}

impl Sought {
    fn of(text: &str) -> Self {
        let key = if text.starts_with([' ', '\u{3000}']) {
            String::new()
        } else {
            win_ui_search_key(text)
        };
        Self {
            long: text.encode_utf16().count(),
            key,
        }
    }
}

/// What a single choice does once it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    /// The list closes and the trigger has the focus.
    Back,
    /// The list closes and the focus stays where it went.
    Leave,
    /// The list stays open, the row its current one.
    Stay,
}

/// The swatch a list of `colours` is drawn from, where `r` states one.
fn swatch_of(r: &ResolvedTheme, colours: bool) -> Option<ColorSwatch> {
    r.combo_box.swatch.filter(|_| colours)
}

/// A row's text style at `state`, with its home: `combo_box.item_label`, for
/// a row drawn from `combo_box.item` also where it states nothing, its text
/// then gpui-component's own ([`component_colour`]; kde-more.md K862: a
/// drop-down's row is no list view's); `list.item_label` where the theme
/// states neither, as the row is then the list's ([`ListRow`]), and in a list
/// of `colours` whose swatch is stated.
fn row_text(r: &ResolvedTheme, state: WidgetState, colours: bool) -> (TextStyle, &'static str) {
    let own = r.combo_box.item_label(state);
    let lists = own.stated.is_empty() && !item_stated(r);
    if lists || swatch_of(r, colours).is_some() {
        (r.list.item_label(ListQuery::new(state)), "list.item_label")
    } else {
        (own, "combo_box.item_label")
    }
}

/// The colour gpui-component letters a row of its `Select`'s list in at
/// `state` (`searchable_list/item.rs`, `SearchableListItemElement`), for a
/// row whose text the theme states no colour for.
fn component_colour(state: WidgetState, cx: &App) -> Hsla {
    let t = cx.theme();
    if state.contains(WidgetState::DISABLED) {
        t.muted_foreground
    } else if state.contains(WidgetState::SELECTED) {
        t.accent_foreground
    } else {
        t.foreground
    }
}

/// The homes of a row's text looks that `r` leaves to gpui-component where
/// it states `combo_box.item`, whose rows a [`DropDown`] and an
/// [`EditableDropDown`] letter in `combo_box.item_label` alone (kde-more.md
/// K862): its colour at rest and on the current row
/// (`combo_box.item_label(NONE).color`, `(SELECTED).color`), then the one
/// gpui-component's `Select` letters its rows in, and its font, then the
/// inherited one. Empty where `r` states no `combo_box.item`, whose rows are
/// the list's, and under every preset.
#[must_use]
pub fn drop_down_rows_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    if !item_stated(r) {
        return Vec::new();
    }
    let label = |state| r.combo_box.item_label(state);
    let colours = [
        (WidgetState::NONE, "combo_box.item_label(NONE).color"),
        (
            WidgetState::SELECTED,
            "combo_box.item_label(SELECTED).color",
        ),
    ]
    .into_iter()
    .filter(|&(state, _)| crate::text_color_of(&label(state)).is_none())
    .map(|(_, home)| Unmapped(home));
    let font = crate::label_font_unmapped(&label(WidgetState::NONE), "combo_box.item_label");
    colours.chain(font).collect()
}

/// What dims a row's text and icon at `state`, on the fill they lie on:
/// `list.highlight` in a list of `colours` whose swatch is stated, else
/// `combo_box.item`.
fn row_dim(r: &ResolvedTheme, state: WidgetState, colours: bool) -> Dim {
    let item = |s| match swatch_of(r, colours) {
        Some(_) => r.list.highlight(ListQuery::new(s)),
        None => r.combo_box.item(s),
    };
    let panel = super::dim::ground_of(r, [panel_part(r).0]);
    Dim::of(r).on(state, panel, item)
}

/// [`row_text`] as a row is lettered in it, before an opacity dims it
/// ([`Dim::label`]).
fn row_label(r: &ResolvedTheme, state: WidgetState, colours: bool) -> (TextStyle, &'static str) {
    let (_, home) = row_text(r, state, colours);
    let dim = row_dim(r, state, colours);
    (dim.label(state, |s| row_text(r, s, colours).0), home)
}

/// The height of a row drawn from `combo_box.item`, or of a colour's: its
/// text's line and its room above and below it ([`item_room`]); `None` where
/// the line is unstated. Not the list's first row's, nor one's with an icon
/// ([`rows_height`]).
fn row_height(r: &ResolvedTheme, swatch: bool) -> Option<f32> {
    let (text, home) = row_text(r, WidgetState::NONE, swatch);
    Some(text_line(r, &text, home)? + room_across(r, swatch, false))
}

/// What [`item_room`] leaves above and below a row's text.
fn room_across(r: &ResolvedTheme, swatch: bool, first: bool) -> f32 {
    let [margin, padding] = item_room(r, swatch, first);
    let [[above, _, below, _], [top, _, bottom, _]] = [margin, padding];
    above + below + top + bottom
}

/// The height of the first `count` of `rows`, at least one: each
/// [`row_height`], the list's first with its own room and one with an
/// icon as high as [`icon::content_height`] makes it; a list of fewer rows
/// counts a plain row for each that is missing. `rem` is the window's.
/// `None` where [`row_height`] is.
fn rows_height<D: SearchableListDelegate>(
    r: &ResolvedTheme,
    rows: &Rows<D>,
    count: u32,
    rem: Pixels,
    cx: &App,
) -> Option<f32> {
    let plain = row_height(r, rows.swatch)?;
    let (text, home) = row_text(r, WidgetState::NONE, rows.swatch);
    let line = text_line(r, &text, home)?;
    let count = count.max(1);
    let mut sum = plain * count as f32;
    let shown = usize::try_from(count).ok()?;
    for (at, ix) in rows.indices(cx).take(shown).enumerate() {
        let content = match rows.icon_of(ix) {
            Some(_) if swatch_of(r, rows.swatch).is_none() => {
                f32::from(icon::content_height(r, px(line), rem))
            }
            _ => line,
        };
        sum += content + room_across(r, rows.swatch, at == 0) - plain;
    }
    Some(sum)
}

/// The height of `text`'s line: its stated line, else its size at the
/// theme's line height.
fn text_line(r: &ResolvedTheme, text: &TextStyle, home: &'static str) -> Option<f32> {
    let font = crate::uncoloured_font(text, home).ok()?;
    Some(
        font.line
            .unwrap_or(font.size * r.typography.line_height_multiplier),
    )
}

/// A row's padding: `combo_box.row_padding`, the list's `first` row's
/// `combo_box.first_row_padding` where stated (kde-more.md K982), or a
/// colour's row (`swatch`) `combo_box.swatch.row_inset` on every side where
/// stated (a colour's row is the line high and twice the inset, kde-more.md
/// K213, K315).
fn row_padding(r: &ResolvedTheme, swatch: bool, first: bool) -> Option<Edges> {
    match swatch_of(r, swatch) {
        Some(s) => Some(Edges::new(
            s.row_inset,
            s.row_inset,
            s.row_inset,
            s.row_inset,
        )),
        None => r
            .combo_box
            .first_row_padding
            .filter(|_| first)
            .or(r.combo_box.row_padding),
    }
}

/// How far inside its row the box of a row drawn from `combo_box.item`
/// stands, and its text inside that box, each top, right, bottom, left: with
/// a [`row_padding`] that padding and no margin, which it has none of; else
/// the item's own margin and padding, as a menu's item's, 0 where unstated.
fn item_room(r: &ResolvedTheme, swatch: bool, first: bool) -> [[f32; 4]; 2] {
    if let Some(p) = row_padding(r, swatch, first) {
        return [[0.0; 4], [p.top, p.right, p.bottom, p.left]];
    }
    let item = r.combo_box.item(WidgetState::NONE);
    [
        list_row::margin_of(&item),
        crate::padding_of(&item).map(Option::unwrap_or_default),
    ]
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
    /// The bounds of an editable box's arrow, recorded likewise.
    arrow: Bounds<Pixels>,
    /// The side the open list was first placed on, kept while it is open.
    side: Rc<Cell<Option<Placement>>>,
    /// The list's height when it opened above its trigger, kept as its
    /// least height while it is open.
    held: Rc<Cell<Option<Pixels>>>,
    /// How the list comes and goes.
    fade: Fade,
    unrolling: Unrolling,
    /// Closed, the list still on its way out.
    leaving: bool,
    /// How long it still stands first, closed by a click on a row.
    linger: Linger,
    on_change: Option<ChangeHandler<D>>,
    takes: Option<TakesRow<D>>,
    /// What the items set anew take over from those before: a colour
    /// field's custom colour.
    keeps: Option<fn(&D, D) -> D>,
    multiple: bool,
    disabled: bool,
    /// Held while the list is open (gpui-base's registry of open popups).
    popover: Option<DeferredPopover>,
    /// The focus handles whose loss closes the list.
    watched: Vec<FocusHandle>,
    subscriptions: Vec<Subscription>,
    /// An editable combo box's text ([`EditableDropDown`]), which a choice
    /// sets to its title.
    edit: Option<Entity<InputState>>,
    /// What the editable one's text tells it, and under WinUI 3's rules: the
    /// text last searched for or written (windows.md E123); the row it was
    /// completed with or the keys moved to, which is taken with it (E104);
    /// and the text taken last, which Escape brings back (E121).
    edited: Vec<Subscription>,
    searched: SharedString,
    stands_for: Option<IndexPath>,
    taken: SharedString,
    /// Whether the edits told now are an undo's, a redo's or a paste's
    /// ([`Self::edits_untyped`]).
    untyped: bool,
    /// The text last typed in GNOME's editable box, which is no row's, one's
    /// title too, until a row is chosen ([`Self::gtk_at`]).
    typed: Option<SharedString>,
    /// The key presses heard as a button was pressed last in the window of
    /// GNOME's editable box ([`Self::pointer_pressed`]).
    keys_heard: Option<u64>,
    /// Whether a key was the input before that press.
    after_key: bool,
    /// Whether the arrow was pressed so since it was drawn last.
    arrow_after_key: bool,
    /// The focus on a row of GNOME's searched list, which its search field
    /// has given up ([`Self::gtk_key`]).
    rows_focus: FocusHandle,
    /// The focus on GNOME's editable box's arrow, which its press takes
    /// ([`Self::arrow_pressed`]).
    pub(super) arrow_focus: FocusHandle,
    searchable: bool,
    /// The row chosen as WinUI 3's list opened, which Escape brings back
    /// ([`Self::escape`]).
    before: Option<IndexPath>,
    /// Whether Escape closed WinUI 3's list and was not released since
    /// ([`escape_ends_here`]), the focus still here to hear it released
    /// ([`Self::blurred`]).
    escape_held: bool,
    /// The word typed on WinUI 3's box, closed or open, and its end
    /// ([`WORD_ENDS`]).
    word: String,
    word_ends: Option<Task<()>>,
    /// The [`win_ui_search_key`]s of the titles searched since the list
    /// closed last, by title.
    keys: RefCell<HashMap<SharedString, String>>,
    /// The part of a notch the wheel turned since its last whole one.
    wheel: f32,
    /// The widest of its rows' texts ([`DropDownState::sized`]), measured
    /// while no search filters them, kept through one and until the rows or
    /// the font change.
    sized: Cell<Option<Measured>>,
    /// The texts laid out to size the drop-down, counted for the tests.
    #[cfg(test)]
    pub(crate) laid: Cell<usize>,
}

/// What a drop-down sized to its rows measured, and what it measured it
/// from.
struct Measured {
    titles: Vec<SharedString>,
    placeholder: Option<SharedString>,
    font: LabelFont,
    /// The window's scale factor, which a text's width as Qt gives it
    /// follows (K251).
    scale: f32,
    widest: Option<f32>,
}

/// What a [`DropDownState`] emits: the values chosen after each choice,
/// as [`DropDown::on_change`] is handed them (component's
/// `ComboboxEvent::Change`).
pub enum DropDownEvent<D: SearchableListDelegate> {
    /// The values chosen now.
    Change(Vec<Value<D>>),
}

impl<D: SearchableListDelegate> gpui::EventEmitter<DropDownEvent<D>> for DropDownState<D> {}

/// The trigger's focus handle; an editable combo box's field's.
impl<D: SearchableListDelegate> gpui::Focusable for DropDownState<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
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
            editable: false,
            highlight: false,
            swatch: false,
            icon: None,
            unlit: false,
            searched: false,
            pointed: None,
            marked: None,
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
            arrow: Bounds::default(),
            side: Rc::default(),
            held: Rc::default(),
            fade: Fade::default(),
            unrolling: Unrolling::default(),
            leaving: false,
            linger: Linger::default(),
            on_change: None,
            takes: None,
            keeps: None,
            multiple: false,
            disabled: false,
            popover: None,
            watched: Vec::new(),
            subscriptions: Vec::new(),
            edit: None,
            edited: Vec::new(),
            searched: SharedString::default(),
            stands_for: None,
            taken: SharedString::default(),
            untyped: false,
            typed: None,
            keys_heard: None,
            after_key: false,
            arrow_after_key: false,
            rows_focus: cx.focus_handle(),
            arrow_focus: cx.focus_handle(),
            searchable: false,
            before: None,
            escape_held: false,
            word: String::new(),
            word_ends: None,
            keys: RefCell::default(),
            wheel: 0.0,
            sized: Cell::default(),
            #[cfg(test)]
            laid: Cell::default(),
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

    /// The row of the first value chosen.
    #[must_use]
    pub fn selected_index(&self) -> Option<IndexPath> {
        self.selection.first().map(|(ix, _)| *ix)
    }

    /// The item of the first value chosen.
    #[must_use]
    pub fn selected_item(&self) -> Option<&D::Item> {
        self.selection.first().map(|(_, item)| item)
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
        self.typed = None;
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
    /// are still among them, in an open list the one Escape brings back too;
    /// no row counts as the pointer's until it moves. A [`ColorField`]'s
    /// custom colour goes to the new custom row, unless a row of its own has
    /// it now.
    pub fn set_items(&mut self, items: D, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_query(window, cx);
        let items = match self.keeps {
            Some(keep) => keep(&self.list.read(cx).delegate().delegate, items),
            None => items,
        };
        let selection: Vec<(IndexPath, D::Item)> = self
            .selection
            .iter()
            .filter_map(|(_, item)| {
                let ix = items.position(item.value())?;
                Some((ix, items.item(ix)?.clone()))
            })
            .collect();
        self.before = self.before.and_then(|ix| {
            let old = &self.list.read(cx).delegate().delegate;
            items.position(old.item(ix)?.value())
        });
        self.list.update(cx, |list, _| {
            let rows = list.delegate_mut();
            rows.delegate = items;
            rows.pointed = None;
        });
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
    pub(crate) fn current(&self, cx: &App) -> Option<IndexPath> {
        self.list.read(cx).selected_index()
    }

    /// Hands the choice to the rows, and puts the current row on `cursor`.
    fn sync(&self, cursor: Option<IndexPath>, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.selection.clone();
        self.list.update(cx, |list, cx| {
            let rows = list.delegate_mut();
            rows.chosen = chosen;
            rows.marked = None;
            list.set_selected_index(cursor, window, cx);
            cx.notify();
        });
    }

    /// Clears the search; whether there was one.
    fn clear_query(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.list.update(cx, |list, cx| {
            let searched = !list.delegate().query.is_empty();
            if searched {
                list.set_query("", window, cx);
            }
            searched
        })
    }

    /// Puts each chosen value back on its row in the whole list: a multiple
    /// choice made under a search holds the rows of the filtered one.
    fn reindex(&mut self, cx: &App) {
        let delegate = &self.list.read(cx).delegate().delegate;
        for (ix, item) in &mut self.selection {
            if let Some(at) = delegate.position(item.value()) {
                *ix = at;
            }
        }
    }

    /// Watches the focus handles whose loss closes the list: the trigger's,
    /// and the list's as it is now (its search field where it is
    /// searchable).
    fn watch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.list.read(cx).focus_handle(cx);
        for handle in [self.focus.clone(), list, self.rows_focus.clone()] {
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
        let holds = self.watched.iter().any(|h| h.contains_focused(window, cx));
        // The release of an Escape held goes where the focus is now, and to
        // another window where this one is no longer active.
        let hears = holds && window.is_window_active();
        if !hears && std::mem::take(&mut self.escape_held) {
            cx.notify();
        }
        if self.open && !holds {
            self.close(window, cx);
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.linger = Linger::default();
        let left = std::mem::replace(&mut self.leaving, !open);
        if open {
            if !left {
                self.fade = Fade::default();
                self.unrolling = Unrolling::default();
            }
            self.side.set(None);
            self.held.set(None);
            self.popover = Some(GlobalState::register_deferred_popover(cx));
            let cursor = self.selection.first().map(|(ix, _)| *ix);
            // GNOME's list opens at its top with its first row focused,
            // whatever is chosen, and nothing drawn of that (gnome-rows.md
            // GN-83.6, GN-86.2); a searched one's search field has the focus
            // (GN-86.3).
            let first = gtk(cx).then(|| self.enabled_rows(cx).first().copied());
            let searchable = self.searchable;
            // An editable one's shows it (gnome-rows.md GN-92.27).
            let unlit = self.edit.is_none();
            // WinUI 3's with the chosen row focused, the first where none is
            // (windows.md E60).
            self.before = cursor.filter(|_| winui(cx));
            let cursor = cursor.or_else(|| {
                let rows = winui(cx).then(|| self.enabled_rows(cx))?;
                rows.first().copied()
            });
            self.list.update(cx, |list, cx| {
                list.delegate_mut().pointed = None;
                if let Some(first) = first {
                    list.set_selected_index(first.filter(|_| !searchable), window, cx);
                    list.delegate_mut().unlit = unlit;
                    if let Some(first) = first {
                        list.scroll_to_item(first, ScrollStrategy::Nearest, window, cx);
                    }
                    return;
                }
                list.set_selected_index(cursor, window, cx);
                list.scroll_to_selected_item(window, cx);
            });
            let focus = if self.writes(cx) {
                self.focus.clone()
            } else {
                self.list.read(cx).focus_handle(cx)
            };
            focus.focus(window, cx);
        } else {
            self.popover = None;
            self.keys.get_mut().clear();
        }
        cx.notify();
    }

    /// How much of the list is drawn in this frame, open or on its way out;
    /// `None` where none of it is. It comes over its panel's `transition`
    /// and goes over `combo_box.list_exit_transition`, gpui-component's
    /// panel at once; beside them it unrolls by `combo_box.list_unroll` and
    /// rolls up by `combo_box.list_exit_unroll`, gone when the longer of the
    /// two ways out ends.
    fn share(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<f32> {
        if !(self.open || self.leaving) {
            return None;
        }
        let goes = self.leaving && !self.linger.lasts(cx);
        let (motion, unroll) = ThemeSource::of(cx)
            .and_then(|ThemeSource::Next(r)| {
                let (part, home) = panel_part(r);
                PartFrame::new(&part, home).ok()?;
                let combo = &r.combo_box;
                let (transition, unroll) = if goes {
                    (combo.list_exit_transition, &combo.list_exit_unroll)
                } else {
                    (part.transition, &combo.list_unroll)
                };
                Some((Motion::drawn(transition), Unroll::of(unroll.as_ref())))
            })
            .unwrap_or_default();
        let (_, ended) = self.unrolling.sample(goes, unroll, window, cx);
        let rolls_up = goes && !ended;
        let share = if rolls_up && motion.is_none() {
            Some(1.0)
        } else {
            let share = self.fade.sample(goes, motion, window, cx);
            share.or(rolls_up.then_some(0.0))
        };
        if share.is_none() {
            self.leaving = false;
            self.current_on_choice(window, cx);
        }
        share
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
        self.go_back(window, cx);
    }

    /// Gives the trigger the focus as the list has closed; under GNOME's rules
    /// all of an editable box's text is selected then (gnome-rows.md
    /// GN-92.22).
    fn go_back(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        if let Some(input) = self.edit.as_ref().filter(|_| gtk(cx)) {
            input.update(cx, |input, cx| input.select_all(window, cx));
        }
    }

    /// A press outside the open list: it closes. WinUI 3's editable box waits
    /// for the release where its arrow is pressed (windows.md W-127), and
    /// GNOME's uses the press up, its own arrow's and text's too
    /// (gnome-rows.md GN-92.24, GN-92.25).
    fn pressed_outside(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let left = event.button == gpui::MouseButton::Left;
        if left && self.writes(cx) && self.arrow.contains(&event.position) {
            return;
        }
        self.dismiss(window, cx);
        if left && self.edit.is_some() && gtk(cx) {
            cx.stop_propagation();
            window.prevent_default();
        }
    }

    /// A button is pressed anywhere in the window of GNOME's editable box,
    /// before the press reaches anything.
    fn pointer_pressed(&mut self, window: &Window, cx: &App) {
        let heard = super::ring_stay::key_presses(window, cx);
        self.after_key = std::mem::replace(&mut self.keys_heard, heard) != heard;
    }

    /// The arrow of an editable box is pressed: under GNOME's rules the focus
    /// goes to it, with its ring where a key was the input before (gnome-rows.md
    /// GN-92.28), and the release opens the list (GN-92.22),
    /// under WinUI 3's the release alone does all (windows.md E60, W-127),
    /// else the press opens it.
    fn arrow_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if gtk(cx) {
            self.arrow_after_key = self.after_key;
            self.arrow_focus.focus(window, cx);
            cx.notify();
        } else if !winui(cx) {
            self.toggle(window, cx);
        }
    }

    /// The arrow of an editable box opens its list, or closes it, by a click
    /// under GNOME's or WinUI 3's rules. WinUI 3's text has the focus then
    /// and is selected, all of it, or has the caret at its end where a finger
    /// did it (windows.md W-127).
    fn arrow_clicked(&mut self, by_finger: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle(window, cx);
        if let Some(input) = self.edit.as_ref().filter(|_| winui(cx)) {
            input.update(cx, |input, cx| {
                if by_finger {
                    let end = input.value().len();
                    input.set_selected_range(end..end, cx);
                } else {
                    input.select_all(window, cx);
                }
            });
        }
    }

    /// Escape on the open list: it closes without a choice. The row chosen as
    /// it opened is chosen again where WinUI 3's letters chose another since
    /// (windows.md E105), and its editable box's text is as it was (E104).
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.escape_held = winui(cx);
        if self.writes(cx) {
            self.dismiss(window, cx);
            self.text_back(window, cx);
            return;
        }
        let now = self.selection.first().map(|(ix, _)| *ix);
        match self.before.take() {
            Some(before) if !self.multiple && Some(before) != now => {
                self.choose(before, window, cx);
            }
            _ => self.dismiss(window, cx),
        }
    }

    /// Whether this is WinUI 3's editable combo box, whose text keeps the
    /// focus while its list is open and is written by the keys that move in
    /// it (windows.md E104).
    fn writes(&self, cx: &App) -> bool {
        self.edit.is_some() && winui(cx)
    }

    /// Closes the list without a choice and clears the search. It goes as it
    /// was drawn last, its current row too, which is the chosen one again
    /// once it is gone ([`Self::share`]) or open anew ([`Self::set_open`]);
    /// after a search, whose end brings other rows, it is gone at once.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let searched = self.clear_query(window, cx);
        self.reindex(cx);
        self.set_open(false, window, cx);
        if searched {
            self.leaving = false;
            self.current_on_choice(window, cx);
        }
    }

    /// Puts the current row back on the first chosen one.
    fn current_on_choice(&self, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.selection.first().map(|(ix, _)| *ix);
        self.list
            .update(cx, |list, cx| list.set_selected_index(cursor, window, cx));
    }

    /// The user chose the row `ix`: a single choice takes it alone and
    /// closes the list, a multiple one turns it on or off and keeps the
    /// list open; then [`DropDown::on_change`] runs with the values chosen.
    /// Whether the application was asked instead ([`TakesRow`]).
    fn choose(&mut self, ix: IndexPath, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.choose_then(ix, Then::Back, window, cx)
    }

    /// [`Self::choose`], after which a single choice does `then`.
    fn choose_then(
        &mut self,
        ix: IndexPath,
        then: Then,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(item) = self.list.read(cx).delegate().delegate.item(ix).cloned() else {
            return false;
        };
        if let Some(takes) = self.takes.clone()
            && takes(&item, window, cx)
        {
            self.dismiss(window, cx);
            return true;
        }
        let mut selection = self.selection.clone();
        // Under WinUI 3's and GNOME's rules the chosen row taken again, as
        // Enter does after a letter chose it, is no change to tell.
        let same = matches!(
            Toolkit::installed(cx, Toolkit::combo_box),
            Some(Toolkit::WinUi | Toolkit::Gtk)
        ) && !self.multiple
            && selection.iter().any(|(_, s)| s.value() == item.value());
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
        } else if then == Then::Stay {
            self.sync(Some(ix), window, cx);
            self.go_to(ix, window, cx);
        } else {
            let searched = self.clear_query(window, cx);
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
            self.leaving &= !searched;
            if let Some(input) = self.edit.clone() {
                self.typed = None;
                let title = item.title();
                if winui(cx) {
                    self.write(title, Some(at), window, cx);
                } else {
                    input.update(cx, |input, cx| input.set_value(title, window, cx));
                }
                self.taken = input.read(cx).value();
            }
            if then == Then::Back {
                self.go_back(window, cx);
            }
        }
        if !same {
            self.tell(window, cx);
        }
        cx.notify();
        false
    }

    /// Tells the choice as it is now, which the user made.
    fn tell(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.selection.clone();
        self.list.update(cx, |list, _| {
            list.delegate_mut().delegate.on_confirm(&chosen);
        });
        let values = self.selected_values();
        if let Some(f) = self.on_change.clone() {
            let values = values.clone();
            // The application may read or change this state in it.
            window.defer(cx, move |window, cx| f(&values, window, cx));
        }
        cx.emit(DropDownEvent::Change(values));
        cx.notify();
    }

    /// The width the drop-down of `state` takes by its rows in `room`
    /// ([`RowsRoom`]): its widest text measured while no search filters the
    /// rows, the last one so measured while one does; measured again only
    /// where the rows' titles, the `placeholder` or the font differ from
    /// those it was measured from. The widest text is the widest row's, or
    /// with no row 7 times the advance of "x" in whole pixels where the
    /// theme measures as Qt does ([`RowsRoom::qt`]), and the placeholder's
    /// where it is wider, as `QComboBox` takes them (kde-more.md K250).
    fn sized(
        state: &Entity<Self>,
        room: RowsRoom,
        placeholder: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Pixels> {
        let placeholder = placeholder.filter(|text| !text.is_empty());
        let scale = window.scale_factor();
        let kept = state.read(cx).sized.take();
        let rows = state.read(cx).list.read(cx).delegate();
        let measured = if rows.query.is_empty() {
            let delegate = &rows.delegate;
            let titles: Vec<SharedString> = (0..delegate.sections_count(cx))
                .flat_map(|section| {
                    (0..delegate.items_count(section))
                        .map(move |row| IndexPath::default().section(section).row(row))
                })
                .filter_map(|ix| delegate.item(ix).map(SearchableListItem::title))
                .collect();
            match kept {
                Some(kept)
                    if kept.titles == titles
                        && kept.placeholder == placeholder
                        && kept.font == room.font
                        && kept.scale == scale =>
                {
                    Some(kept)
                }
                _ => {
                    let rows = if titles.is_empty() {
                        room.font
                            .width("x", window, cx)
                            .filter(|_| room.qt)
                            .map(|x| 7.0 * x.round())
                    } else {
                        titles
                            .iter()
                            .filter_map(|title| room.width(title, window, cx))
                            .reduce(f32::max)
                    };
                    let shown = placeholder
                        .as_ref()
                        .and_then(|text| room.width(text, window, cx));
                    let widest = match (rows, shown) {
                        (Some(rows), Some(shown)) => Some(rows.max(shown)),
                        (rows, shown) => rows.or(shown),
                    };
                    #[cfg(test)]
                    {
                        let laid = &state.read(cx).laid;
                        let texts = titles.len().max(1) + usize::from(placeholder.is_some());
                        laid.set(laid.get().saturating_add(texts));
                    }
                    Some(Measured {
                        titles,
                        placeholder,
                        font: room.font,
                        scale,
                        widest,
                    })
                }
            }
        } else {
            kept
        };
        let width = measured
            .as_ref()
            .and_then(|measured| measured.widest)
            .map(|widest| px(room.around + widest));
        state.read(cx).sized.set(measured);
        width
    }

    /// Every row in order, and whether it is enabled.
    fn rows(&self, cx: &App) -> Vec<(IndexPath, bool)> {
        let delegate = &self.list.read(cx).delegate().delegate;
        (0..delegate.sections_count(cx))
            .flat_map(|section| {
                (0..delegate.items_count(section))
                    .map(move |row| IndexPath::default().section(section).row(row))
            })
            .map(|ix| {
                let on = delegate
                    .item(ix)
                    .is_some_and(|item| delegate.is_item_enabled(ix, item, cx));
                (ix, on)
            })
            .collect()
    }

    /// The enabled rows, in order.
    fn enabled_rows(&self, cx: &App) -> Vec<IndexPath> {
        self.rows(cx)
            .into_iter()
            .filter_map(|(ix, on)| on.then_some(ix))
            .collect()
    }

    /// Where the chosen row stands in `rows`, disabled or not.
    fn chosen_at(&self, rows: &[(IndexPath, bool)]) -> Option<usize> {
        let chosen = self.selection.first().map(|(ix, _)| *ix)?;
        rows.iter().position(|(ix, _)| *ix == chosen)
    }

    /// A key on the closed trigger, as `QComboBox` takes it (kde-more.md
    /// K185): Down and Page Down choose the next row, Up, Alt+Up and Page
    /// Up the one before, Home and End the first and the last, a letter the
    /// next row whose title starts with it, all without opening; Space,
    /// Alt+Down and F4 open the list. Whether it took the key; Enter and
    /// Return it never takes. A multiple choice opens alone.
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let keystroke = &event.keystroke;
        let plain = unmodified(event);
        let key = keystroke.key.as_str();
        if (key == "space" && plain) || opens(event) {
            self.set_open(true, window, cx);
            return true;
        }
        let alt_up = alt_up(event);
        if self.multiple || !(plain || alt_up) {
            return false;
        }
        let all = self.rows(cx);
        let rows = self.enabled_rows(cx);
        let current = self
            .selection
            .first()
            .and_then(|(ix, _)| rows.iter().position(|row| row == ix));
        let chosen = self.chosen_at(&all);
        let target = match key {
            "down" | "pagedown" => Self::neighbour(&all, chosen, true),
            "up" | "pageup" => Self::neighbour(&all, chosen, false),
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
                let start = current.map(|at| at.saturating_add(1)).unwrap_or_default();
                let count = rows.len();
                (0..count)
                    .filter_map(|step| {
                        let at = start.saturating_add(step).checked_rem(count)?;
                        rows.get(at).copied()
                    })
                    .find(|ix| {
                        delegate
                            .item(*ix)
                            .is_some_and(|item| item.title().to_lowercase().starts_with(&letter))
                    })
            }
        };
        self.choose_other(target, window, cx);
        true
    }

    /// A key on the closed trigger, as WinUI 3's `ComboBox` takes it
    /// (windows.md E56, E57): Enter, Space, F4, Alt+Down and Alt+Up open the
    /// list; Down, Up, Home and End choose the next enabled row, the one
    /// before, the first and the last at once, not round; letters choose by
    /// the word they make ([`Self::word_typed`]), and while it lasts Space is
    /// one of its letters and Enter does nothing. Whether it took the key. A
    /// multiple choice opens alone.
    fn win_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        let plain = unmodified(event);
        let in_word = !self.word.is_empty();
        if let Some(letter) = self.letter_typed(event).filter(|_| !self.multiple) {
            self.word_typed(&letter, window, cx);
            return true;
        }
        match key {
            "enter" if plain && in_word => {}
            "enter" | "space" if plain => self.set_open(true, window, cx),
            _ if opens(event) || alt_up(event) => self.set_open(true, window, cx),
            "down" | "up" if plain && !self.multiple => self.step(key == "down", window, cx),
            "home" | "end" if plain && !self.multiple => {
                let rows = self.enabled_rows(cx);
                let end = if key == "home" {
                    rows.first()
                } else {
                    rows.last()
                };
                self.choose_other(end.copied(), window, cx);
            }
            _ => return false,
        }
        true
    }

    /// `letter`, lower-cased, typed on WinUI 3's box: the word it makes with
    /// those before it chooses the next enabled row that begins with it,
    /// round the end, a word of one letter from the row after the chosen one
    /// on (windows.md E57); an open list stays open, that row current (E105).
    fn word_typed(&mut self, letter: &str, window: &mut Window, cx: &mut Context<Self>) {
        let past = usize::from(self.word.is_empty());
        self.word.push_str(letter);
        self.word_ends = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WORD_ENDS).await;
            // The state is gone where its drop-down was dropped meanwhile.
            let _ = this.update(cx, |this, _| this.word.clear());
        }));
        let rows = self.rows(cx);
        let start = self.chosen_at(&rows).map(|at| at.saturating_add(past));
        let start = start.unwrap_or_default();
        let count = rows.len();
        let word = Sought::of(&self.word);
        let row = (0..count)
            .filter_map(|step| rows.get(start.saturating_add(step).checked_rem(count)?))
            .find_map(|(ix, on)| (*on && self.begins(*ix, &word, cx)).then_some(*ix));
        match row {
            Some(ix) if !self.open => self.choose_other(Some(ix), window, cx),
            Some(ix) if Some(ix) == self.selection.first().map(|(ix, _)| *ix) => {
                self.go_to(ix, window, cx);
            }
            Some(ix) => {
                self.choose_then(ix, Then::Stay, window, cx);
            }
            None => {}
        }
    }

    /// The letter `event` adds to WinUI 3's typed word, lower-cased: Space
    /// one of them while there is a word (windows.md E57, E105).
    fn letter_typed(&self, event: &KeyDownEvent) -> Option<String> {
        let blank = event.keystroke.key == "space" && unmodified(event) && !self.word.is_empty();
        letter_of(event).or_else(|| blank.then(|| " ".to_owned()))
    }

    /// Whether the title of the row at `ix` begins with `sought` as WinUI 3
    /// compares them: neither the case, the accents nor the width of letters
    /// counted, the title's leading spaces left out, and never with a text
    /// longer than the title (windows.md E149).
    fn begins(&self, ix: IndexPath, sought: &Sought, cx: &App) -> bool {
        let Some(title) = self.title_at(ix, cx) else {
            return false;
        };
        let shown = title.trim_start_matches(' ');
        if sought.key.is_empty() || sought.long > shown.encode_utf16().count() {
            return false;
        }
        self.keys
            .borrow_mut()
            .entry(title.clone())
            .or_insert_with(|| win_ui_search_key(shown))
            .starts_with(&sought.key)
    }

    /// The wheel turned over WinUI 3's focused box, plain or editable: closed,
    /// a notch down chooses the next enabled row, one up the row before
    /// (windows.md E61, E122), the parts of a notch adding up as a number
    /// field's; open, or of a multiple choice, it does nothing.
    fn wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.open || self.multiple {
            return;
        }
        let whole = super::number_field::whole_notches(&mut self.wheel, event);
        for _ in 0..whole.unsigned_abs() {
            self.step(whole < 0, window, cx);
        }
    }

    /// What WinUI 3's editable combo box does as its text gains or loses the
    /// focus or hears Enter (windows.md E58).
    fn on_edit(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !winui(cx) {
            return;
        }
        match event {
            InputEvent::Focus => {
                let text = input.read(cx).value();
                self.searched = text.clone();
                self.taken = text;
                self.stands_for = None;
            }
            InputEvent::Change => {}
            InputEvent::PressEnter { .. } => {
                if self.open {
                    self.close(window, cx);
                }
                self.take_text(input, Then::Back, window, cx);
            }
            InputEvent::Blur => self.take_text(input, Then::Leave, window, cx),
        }
    }

    /// A key that moves in WinUI 3's open list while its text has the focus
    /// (windows.md E104): the row moved to is written into the text, and
    /// taken as the list closes.
    fn write_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.list_key(key, window, cx);
        let row = self.current(cx);
        if let Some(title) = row.and_then(|ix| self.title_at(ix, cx)) {
            self.write(title, row, window, cx);
        }
    }

    /// The title of the row at `ix`.
    fn title_at(&self, ix: IndexPath, cx: &App) -> Option<SharedString> {
        let delegate = &self.list.read(cx).delegate().delegate;
        delegate.item(ix).map(SearchableListItem::title)
    }

    /// Writes `text`, which stands for `row`, into WinUI 3's editable box,
    /// all of it selected; where it is the text already, the case of letters
    /// not counted, that one and its selection stay (windows.md E121).
    fn write(
        &mut self,
        text: SharedString,
        row: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self.edit.clone() else {
            return;
        };
        self.searched = text.clone();
        self.stands_for = row;
        if input.read(cx).value().to_lowercase() == text.to_lowercase() {
            return;
        }
        input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
            input.select_all(window, cx);
        });
    }

    /// A key on WinUI 3's editable combo box that its text has no action for
    /// (windows.md E58, E104): closed, F4, Alt+Down and Alt+Up open the list;
    /// open, F4 closes it and takes the text, and the others move in it.
    /// Whether it took the key.
    fn win_edit_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !(opens(event) || alt_up(event)) {
            return false;
        }
        let key = event.keystroke.key.as_str();
        if !self.open {
            self.set_open(true, window, cx);
        } else if key == "f4" {
            self.close(window, cx);
            if let Some(input) = self.edit.clone() {
                self.take_text(&input, Then::Back, window, cx);
            }
        } else {
            self.write_key(key, window, cx);
        }
        true
    }

    /// An undo, a redo or a paste begins in WinUI 3's editable combo box,
    /// whose edits are no typing ([`Self::on_typed`]).
    fn edits_untyped(&mut self, cx: &mut Context<Self>) {
        self.untyped = true;
        let state = cx.weak_entity();
        // gpui runs what was deferred and tells events in the order they came:
        // the action's edits after the first of these, before the second.
        cx.defer(move |cx| {
            cx.defer(move |cx| {
                // The state is gone where its drop-down was dropped meanwhile.
                let _ = state.update(cx, |state, _| state.untyped = false);
            });
        });
    }

    /// An edit of an editable combo box's text. Under GNOME's rules no row is
    /// the chosen one any more (gnome-rows.md GN-92.27), also where the text
    /// is a row's title (GN-92.32), which nobody is told.
    ///
    /// WinUI 3's (windows.md E58, E106, E123): text typed, an input method's too, wherever it was, completes
    /// the whole to the first enabled row that begins so, that row's own
    /// letters, all after the caret selected. After text taken out, an undo, a
    /// redo or a paste only a row of just that title is looked for, and
    /// nothing completed. An open list's current row is the one found, or
    /// none.
    fn on_typed(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEditsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if gtk(cx) {
            self.typed = Some(input.read(cx).value());
            if !self.selection.is_empty() {
                self.unchoose(cx);
                self.sync(self.selected_index(), window, cx);
                cx.notify();
            }
            return;
        }
        if !winui(cx) {
            return;
        }
        let put_in = !self.untyped
            && event
                .edits()
                .last()
                .is_some_and(|(edit, _)| edit.new_end_byte > edit.start_byte);
        let (text, caret, composing) = {
            let input = input.read(cx);
            (input.value(), input.cursor(), input.is_composing())
        };
        let typed = text.to_lowercase();
        if composing || typed == self.searched.to_lowercase() {
            return;
        }
        self.searched = text.clone();
        let row = if typed.is_empty() {
            None
        } else if put_in {
            let (rows, sought) = (self.enabled_rows(cx), Sought::of(&text));
            rows.into_iter().find(|ix| self.begins(*ix, &sought, cx))
        } else {
            self.titled(&typed, cx)
        };
        self.stands_for = row;
        if self.open {
            match row {
                Some(ix) => self.go_to(ix, window, cx),
                None => self
                    .list
                    .update(cx, |list, cx| list.set_selected_index(None, window, cx)),
            }
        }
        let title = row.and_then(|ix| self.title_at(ix, cx));
        let title = title.filter(|title| title.to_lowercase() != typed);
        let (Some(title), Some(before)) = (title, text.get(..caret)) else {
            return;
        };
        let kept: String = title.chars().take(before.chars().count()).collect();
        let selected = kept.len()..title.len();
        self.searched = title.clone();
        input.update(cx, |input, cx| {
            input.replace_all(title, window, cx);
            input.set_selected_range(selected, cx);
        });
    }

    /// The first enabled row whose title is `text`, lower-cased.
    fn titled(&self, text: &str, cx: &App) -> Option<IndexPath> {
        let is = |ix: &IndexPath| {
            self.title_at(*ix, cx)
                .is_some_and(|title| title.to_lowercase() == text)
        };
        self.enabled_rows(cx).into_iter().find(is)
    }

    /// Takes the text: the row it stands for is chosen, else the first with
    /// that title, where it is not chosen yet; any other text stands as it
    /// is, the application's ([`InputEvent::PressEnter`]), and no row is
    /// chosen then, so that the one before is told when it is chosen again;
    /// but an empty text or one of spaces alone is none: the text taken last
    /// comes back (windows.md E104, E121).
    fn take_text(
        &mut self,
        input: &Entity<InputState>,
        then: Then,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value();
        let typed = text.to_lowercase();
        let own = self.stands_for.filter(|ix| {
            self.title_at(*ix, cx)
                .is_some_and(|title| title.to_lowercase() == typed)
        });
        let chosen = self.selection.first().map(|(ix, _)| *ix);
        if text == self.taken && own.is_none_or(|ix| Some(ix) == chosen) {
            return;
        }
        if text.trim_start_matches(' ').is_empty() {
            self.text_back(window, cx);
            return;
        }
        self.searched = text.clone();
        self.taken = text;
        if let Some(ix) = own.or_else(|| self.titled(&typed, cx)) {
            self.choose_then(ix, then, window, cx);
        } else if chosen.is_some() {
            self.unchoose(cx);
            self.sync(self.selected_index(), window, cx);
            cx.notify();
        }
    }

    /// No row is chosen any more, unless the delegate keeps one; nothing is
    /// told.
    fn unchoose(&mut self, cx: &mut Context<Self>) {
        let mut selection = std::mem::take(&mut self.selection);
        let changes: Vec<SearchableListChange> = selection
            .iter()
            .map(|(index, _)| SearchableListChange::Deselect { index: *index })
            .collect();
        self.list.update(cx, |list, _| {
            list.delegate_mut()
                .delegate
                .on_will_change(&mut selection, &changes);
        });
        self.selection = selection;
    }

    /// Escape in WinUI 3's editable combo box: the text taken last comes
    /// back, all of it selected (windows.md E58, E121). Whether there was
    /// another.
    fn text_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(input) = self.edit.clone() else {
            return false;
        };
        let other = input.read(cx).value().to_lowercase() != self.taken.to_lowercase();
        // The row moved to, whose title may be the same, goes with it.
        self.write(self.taken.clone(), self.selected_index(), window, cx);
        other
    }

    /// The first enabled row after (`forward`) or before the row at
    /// `current` in `rows`, which may itself be disabled; with none current
    /// the first enabled row forward and none backward, as `QComboBox`
    /// steps its index, skipping disabled rows (K185; from no current row
    /// not measured). No row past either end: the list does not wrap.
    fn neighbour(
        rows: &[(IndexPath, bool)],
        current: Option<usize>,
        forward: bool,
    ) -> Option<IndexPath> {
        let enabled = |(ix, on): &(IndexPath, bool)| on.then_some(*ix);
        match (current, forward) {
            (Some(at), true) => rows.iter().skip(at.saturating_add(1)).find_map(enabled),
            (None, true) => rows.iter().find_map(enabled),
            (Some(at), false) => rows.iter().take(at).rev().find_map(enabled),
            (None, false) => None,
        }
    }

    /// Chooses `target` where it is a row and not the one chosen.
    fn choose_other(
        &mut self,
        target: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ix) = target
            && Some(ix) != self.selection.first().map(|(ix, _)| *ix)
        {
            self.choose(ix, window, cx);
        }
    }

    /// Up or Down on an editable combo box's closed field: the row before
    /// or after the chosen one is chosen, and its title is the text
    /// (kde-more.md K185).
    fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        let target = Self::neighbour(&rows, self.chosen_at(&rows), forward);
        self.choose_other(target, window, cx);
    }

    /// Where the word of GNOME's editable box stands in `rows`: at no row
    /// where the text was typed (gnome-rows.md GN-92.32), else, as the
    /// application set it, at the chosen row where that one has its title, or
    /// the first that has.
    fn gtk_at(&self, rows: &[(IndexPath, bool)], cx: &App) -> Option<usize> {
        let text = self.edit.as_ref()?.read(cx).value();
        if self.typed.as_ref() == Some(&text) {
            return None;
        }
        let is = |ix: IndexPath| self.title_at(ix, cx).as_ref() == Some(&text);
        let chosen = self.chosen_at(rows);
        chosen
            .filter(|at| rows.get(*at).is_some_and(|(ix, _)| is(*ix)))
            .or_else(|| rows.iter().position(|(ix, _)| is(*ix)))
    }

    /// Up, Down, Page Up, Page Down, Home or End on GNOME's closed editable
    /// box, in its text or on its arrow: the enabled word before or after is
    /// taken, the last or the first where the text is no row's, or the first
    /// or the last of all, nothing of it selected, the caret at its start,
    /// and the focus stays; with no such word nothing happens (gnome-rows.md
    /// GN-92.23, GN-92.26, GN-92.31, GN-92.32, GN-92.35).
    fn gtk_step(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        let at = self.gtk_at(&rows, cx);
        let enabled = |(ix, on): &(IndexPath, bool)| on.then_some(*ix);
        let target = match (key, at) {
            ("down", _) => Self::neighbour(&rows, at, true),
            ("up", Some(_)) => Self::neighbour(&rows, at, false),
            ("pageup" | "home", _) => rows.iter().find_map(enabled),
            ("up" | "pagedown" | "end", _) => rows.iter().rev().find_map(enabled),
            _ => None,
        };
        let here = at.and_then(|at| rows.get(at)).map(|(ix, _)| *ix);
        let Some(ix) = target.filter(|ix| Some(*ix) != here) else {
            return;
        };
        self.choose_then(ix, Then::Leave, window, cx);
        if let Some(input) = &self.edit {
            input.update(cx, |input, cx| input.set_selected_range(0..0, cx));
        }
    }

    /// A key on GNOME's closed editable box that its text has no action for
    /// (gnome-rows.md GN-92.26, GN-92.31): Alt+Down opens the list, Page Up
    /// and Page Down take a word, and on the arrow Up, Down, Home and End
    /// too. Space and Enter there are gpui's click. Whether it took the key.
    fn gtk_edit_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let on_arrow = self.arrow_focus.is_focused(window);
        match event.keystroke.key.as_str() {
            "down" if opens(event) => self.set_open(true, window, cx),
            _ if event.keystroke.modifiers.modified() => return false,
            key @ ("up" | "down" | "pageup" | "pagedown") => self.gtk_step(key, window, cx),
            key @ ("home" | "end") if on_arrow => self.gtk_step(key, window, cx),
            _ => return false,
        }
        true
    }

    /// A key on an editable combo box's closed field (kde-more.md K185):
    /// Alt+Down and F4 open the list, Page Up, Alt+Up and Page Down choose
    /// the row before or after as Up and Down do (K185 measured them on an
    /// editable box too); whether it took the key. Up and
    /// Down are the field's actions ([`Self::step`]); Space, Home, End,
    /// Enter and Return are the text's.
    fn edit_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        if opens(event) {
            self.set_open(true, window, cx);
            return true;
        }
        if alt_up(event) {
            self.step(false, window, cx);
            return true;
        }
        match key {
            "pageup" | "pagedown" if unmodified(event) => {
                self.step(key == "pagedown", window, cx);
                true
            }
            _ => false,
        }
    }

    /// A key on the open list (K185): Up and Down move its current row to
    /// the enabled row before or after, stopping at either end, the current
    /// row staying there (at the ends not measured), the first enabled row
    /// where none is current; Home and End to the first or the last enabled
    /// one; Page Up and Page Down, WinUI 3's alone, by a page as in its list
    /// (windows.md E59, E37), past a disabled row to the next enabled one.
    /// Whether it took the key.
    fn list_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let current = self.current(cx);
        let rows = self.rows(cx);
        let at = current.and_then(|ix| rows.iter().position(|(row, _)| *row == ix));
        let target = match key {
            "home" => rows.iter().find_map(|(ix, on)| on.then_some(*ix)),
            "end" => rows.iter().rev().find_map(|(ix, on)| on.then_some(*ix)),
            "up" | "down" => Self::neighbour(&rows, at, key == "down")
                .or(current)
                .or_else(|| Self::neighbour(&rows, None, true)),
            "pageup" | "pagedown" => {
                let down = key == "pagedown";
                let handle = self.list.read(cx).scroll_handle().clone();
                let to = at.and_then(|at| page_row(&handle, rows.len(), at, down));
                to.and_then(|to| Self::nearest(&rows, to, down))
            }
            _ => return false,
        };
        if let Some(ix) = target {
            self.go_to(ix, window, cx);
        }
        true
    }

    /// The row `to` of `rows`, or where it is disabled the next enabled one
    /// that way, else the other way.
    fn nearest(rows: &[(IndexPath, bool)], to: usize, down: bool) -> Option<IndexPath> {
        match rows.get(to) {
            Some((ix, true)) => Some(*ix),
            _ => Self::neighbour(rows, Some(to), down)
                .or_else(|| Self::neighbour(rows, Some(to), !down)),
        }
    }

    /// A key on GNOME's open list (gnome-rows.md GN-86.2), Tab with Shift
    /// where `back`. The keys move a mark and the focus, the current row;
    /// the choice changes at Return alone, which takes the marked row, or the
    /// one under the pointer since (GN-28):
    ///
    /// * Up, Down, Left and Right mark the current row where it is not the
    ///   marked one; Up and Down go on from it else, stopping at either end
    ///   (Left and Right there were not read).
    /// * Home, End and Page Down mark the first row, the last and the one a
    ///   page on, a page being the whole rows in view less one; Page Up is
    ///   Page Down's mirror, read on the first row alone.
    /// * Space marks the current row; Tab moves to the next one and marks
    ///   none, round the ends.
    /// * Escape closes the list; any other key does nothing.
    ///
    /// A searched list (GN-86.3) opens with the focus in its search field,
    /// where Down and Tab go to its first row and Return and Escape do
    /// nothing; Tab past either end goes back there. A multiple choice, which
    /// GNOME does not have, marks none: its keys move the current row, which
    /// Space and Return turn on or off. An editable box's list marks none
    /// either: Up and Down go on from the current row, which Return takes
    /// (GN-92.22).
    fn gtk_key(&mut self, key: &str, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        if self.searchable && !self.rows_focus.is_focused(window) {
            let first = Self::neighbour(&rows, None, true);
            if let (Some(ix), "down" | "tab") = (first, key) {
                self.list
                    .update(cx, |list, _| list.delegate_mut().pointed = None);
                self.go_to(ix, window, cx);
                self.rows_focus.focus(window, cx);
            }
            return;
        }
        let current = self.current(cx);
        let at = current.and_then(|ix| rows.iter().position(|(row, _)| *row == ix));
        let (mark, pointed) = {
            let list = self.list.read(cx).delegate();
            (list.mark(cx), list.pointed)
        };
        let editable = self.edit.is_some();
        let mark = if self.multiple || editable {
            current
        } else {
            mark
        };
        let to = match key {
            "escape" => return self.dismiss(window, cx),
            "enter" if self.multiple => return self.list_enter(window, cx),
            // The chosen row too: another text may stand in the box.
            "enter" if editable => {
                match pointed.or(current) {
                    Some(ix) => {
                        self.choose(ix, window, cx);
                    }
                    None => self.dismiss(window, cx),
                }
                return;
            }
            "enter" => return self.take_mark(pointed.or(mark), window, cx),
            "tab" => {
                let next = Self::neighbour(&rows, at, !back);
                if next.is_none() && self.searchable {
                    self.list
                        .update(cx, |list, cx| list.set_selected_index(None, window, cx));
                    let field = self.list.read(cx).focus_handle(cx);
                    field.focus(window, cx);
                    return;
                }
                let round = if back {
                    rows.iter().rev().find_map(|(ix, on)| on.then_some(*ix))
                } else {
                    Self::neighbour(&rows, None, true)
                };
                self.list
                    .update(cx, |list, _| list.delegate_mut().pointed = None);
                if let Some(ix) = next.or(round) {
                    self.go_to(ix, window, cx);
                }
                return;
            }
            "space" if self.multiple => {
                if let Some(ix) = current {
                    self.choose(ix, window, cx);
                }
                return;
            }
            "space" => current,
            "up" | "down" | "left" | "right" if current != mark => current,
            "up" | "down" => Self::neighbour(&rows, at, key == "down").or(current),
            "home" => Self::neighbour(&rows, None, true),
            "end" => rows.iter().rev().find_map(|(ix, on)| on.then_some(*ix)),
            "pageup" | "pagedown" => {
                let (whole, _) = in_view(self.list.read(cx).scroll_handle(), rows.len());
                let page = whole.saturating_sub(1).max(1);
                let to = match (at, key) {
                    (Some(0), "pageup") | (None, _) => None,
                    (Some(at), "pageup") => Some(at.saturating_sub(page)),
                    (Some(at), _) => {
                        Some(at.saturating_add(page).min(rows.len().saturating_sub(1)))
                    }
                };
                to.and_then(|to| Self::nearest(&rows, to, key == "pagedown"))
            }
            _ => None,
        };
        let Some(ix) = to else {
            return;
        };
        self.list.update(cx, |list, _| {
            let rows = list.delegate_mut();
            if !editable {
                rows.marked = rows.delegate.item(ix).cloned();
            }
            rows.pointed = None;
        });
        self.go_to(ix, window, cx);
    }

    /// GNOME's Return: the list closes, and the row `ix` is chosen where it
    /// is another than the chosen one.
    fn take_mark(&mut self, ix: Option<IndexPath>, window: &mut Window, cx: &mut Context<Self>) {
        let delegate = &self.list.read(cx).delegate().delegate;
        let other = ix.filter(|ix| {
            let chosen = self.selection.first().map(|(_, item)| item.value());
            delegate.item(*ix).map(SearchableListItem::value) != chosen
        });
        match other {
            Some(ix) => {
                self.choose(ix, window, cx);
            }
            None => self.dismiss(window, cx),
        }
    }

    /// Makes `ix` the open list's current row, in view.
    fn go_to(&self, ix: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| {
            list.set_selected_index(Some(ix), window, cx);
            list.scroll_to_item(ix, ScrollStrategy::Nearest, window, cx);
        });
    }

    /// `letter`, lower-cased, typed on macOS's open list: the first enabled
    /// row whose title begins with it is the current one, as in its menu
    /// (macos-rows.md F2I-11.2).
    fn list_letter(&mut self, letter: &str, window: &mut Window, cx: &mut Context<Self>) {
        let row = self.enabled_rows(cx).into_iter().find(|ix| {
            let delegate = &self.list.read(cx).delegate().delegate;
            delegate
                .item(*ix)
                .is_some_and(|item| item.title().to_lowercase().starts_with(letter))
        });
        if let Some(ix) = row {
            self.go_to(ix, window, cx);
        }
    }

    /// The pointer left GNOME's open list: no row is drawn as the current
    /// one, which Enter still chooses (gnome-rows.md GN-28).
    fn pointer_left(&mut self, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| {
            list.delegate_mut().unlit = true;
            cx.notify();
        });
    }

    /// Enter or Return on the open list (K185): the current row is chosen
    /// and the list closes, as the list's own confirmation does. Where the
    /// theme says so (`combo_box.list_enter_reaches_parent`), the key then
    /// goes on to the trigger's parent as a key the closed trigger does not
    /// take: it is dispatched again once the focus is back on the trigger.
    /// On a disabled row or none the list stays open and keeps the
    /// key (K185: the list chooses only an enabled row); a
    /// multiple choice turns the current row on or off, stays open and
    /// keeps the key. A key that asked the application for a colour has done
    /// its work and goes no further.
    fn list_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.current(cx);
        let enabled = current.filter(|ix| self.rows(cx).iter().any(|(row, on)| *on && row == ix));
        let asked = enabled.is_some_and(|ix| self.choose(ix, window, cx));
        let goes_on = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
            r.combo_box.list_enter_reaches_parent == Some(true)
        });
        if asked || self.open || !goes_on {
            return;
        }
        if let Ok(keystroke) = gpui::Keystroke::parse("enter") {
            self.send_on(keystroke, window, cx);
        }
    }

    /// Dispatches a key the closed list had again, now that the trigger has
    /// the focus. As a key event alone: `Window::dispatch_keystroke` would
    /// type a line break into a focused field the key leaves unhandled. It
    /// runs after `on_change`, and what that gave the focus to (a dialog,
    /// whose default button would take Enter) is not meant by the key.
    fn send_on(&self, keystroke: gpui::Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        let trigger = self.focus.clone();
        window.defer(cx, move |window, cx| {
            if !trigger.is_focused(window) {
                return;
            }
            window.dispatch_event(
                gpui::PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
        });
    }

    /// A key gpui-component's `List` binds, on the open list of `toolkit`'s:
    /// Up, Down, Home, End, Enter or Escape.
    fn open_action(
        &mut self,
        toolkit: Toolkit,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (toolkit, key) {
            (Toolkit::Gtk, _) => self.gtk_key(key, false, window, cx),
            (_, "escape") => self.escape(window, cx),
            (_, "enter") => self.list_enter(window, cx),
            // Not measured (macos-rows.md F2I-11).
            (Toolkit::AppKit, "home" | "end") => {}
            _ => {
                self.list_key(key, window, cx);
            }
        }
    }

    /// A key on the open list of another toolkit's than Qt's, of those
    /// gpui-component's `List` binds and the others alike, but Enter and
    /// Escape ([`answering`]). The list owns the keyboard as a menu does
    /// (gnome-rows.md GN-27, GN-84.8): a key that toolkit's list was not seen
    /// to answer does nothing, and only an application's shortcut and what
    /// types in the list's search field go on. Whether it kept the key.
    ///
    /// * GNOME's: [`Self::gtk_key`].
    /// * macOS's, a menu (macos-rows.md F2I-11.1, F2I-11.2): Down, and Up as
    ///   its mirror, which was not measured; a letter to the first row that
    ///   begins with it.
    /// * WinUI 3's (windows.md E59, E103, E105): the moving keys; Space
    ///   chooses as Enter does, and with Control either clears the choice
    ///   where the current row is the chosen one; F4, Alt+Up and Alt+Down
    ///   close the list, nothing taken; Tab does too and goes on from the
    ///   trigger; letters choose at once.
    fn open_key(
        &mut self,
        toolkit: Toolkit,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        let key = stroke.key.as_str();
        let typing = keys::types(window);
        if keys::is_shortcut(stroke, cx)
            || (typing && (letter_of(event).is_some() || key == "space"))
        {
            return false;
        }
        if toolkit == Toolkit::Gtk {
            let back = key == "tab" && m.shift && !(m.control || m.alt || m.platform || m.function);
            if back || !m.modified() {
                self.gtk_key(key, back, window, cx);
            }
            return true;
        }
        if toolkit == Toolkit::WinUi {
            let word = self.letter_typed(event);
            match key {
                _ if word.is_some() && !self.multiple => {
                    if let Some(letter) = word {
                        self.word_typed(&letter, window, cx);
                    }
                }
                "escape" => self.escape(window, cx),
                "f4" if !m.modified() => self.dismiss(window, cx),
                "up" | "down" if m.alt && !(m.control || m.platform) => self.dismiss(window, cx),
                "tab" if !(m.control || m.alt || m.platform || m.function) => {
                    self.dismiss(window, cx);
                    self.send_on(stroke.clone(), window, cx);
                }
                "enter" | "space" if m.secondary(cx) && !m.alt && !m.shift => {
                    self.list_clear(window, cx);
                }
                "space" if !m.modified() => self.list_enter(window, cx),
                _ if !m.modified() => {
                    self.list_key(key, window, cx);
                }
                _ => {}
            }
            return true;
        }
        if toolkit.letters_choose()
            && let Some(letter) = letter_of(event)
        {
            self.list_letter(&letter, window, cx);
        } else if toolkit == Toolkit::AppKit && matches!(key, "up" | "down") && !m.modified() {
            self.list_key(key, window, cx);
        }
        true
    }

    /// Control with Enter or Space on WinUI 3's open list (windows.md E59,
    /// E124): the chosen row, where it is the current one, is chosen no more,
    /// and stays the current one of the list, which stays open; another row
    /// is chosen as without Control.
    fn list_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.selection.first().map(|(ix, _)| *ix);
        if self.multiple || chosen.is_none() || self.current(cx) != chosen {
            self.list_enter(window, cx);
            return;
        }
        self.unchoose(cx);
        self.sync(chosen, window, cx);
        self.tell(window, cx);
    }

    /// Alt+Down or F4 on the open list (K185): the list closes with its
    /// current row chosen; with none, or a disabled one, as it was
    /// (K185). A multiple
    /// choice, which Qt does not have, closes alone.
    fn take_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let row = self
            .current(cx)
            .filter(|ix| self.rows(cx).iter().any(|(row, on)| *on && row == ix));
        match row {
            Some(ix) if !self.multiple => {
                self.choose(ix, window, cx);
            }
            _ => self.dismiss(window, cx),
        }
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

/// Whether a key came without Control, Alt, the platform's key or Fn.
fn unmodified(event: &KeyDownEvent) -> bool {
    let m = event.keystroke.modifiers;
    !(m.control || m.alt || m.platform || m.function)
}

/// Alt+Down or F4, which open and close a combo box's list (K185).
fn opens(event: &KeyDownEvent) -> bool {
    let m = event.keystroke.modifiers;
    match event.keystroke.key.as_str() {
        "down" => m.alt && !(m.control || m.platform),
        "f4" => unmodified(event),
        _ => false,
    }
}

/// Alt+Up, which a combo box takes as Up (K185: Alt+Up chooses the row
/// above, as Up); Alt+Down opens.
fn alt_up(event: &KeyDownEvent) -> bool {
    let m = event.keystroke.modifiers;
    event.keystroke.key == "up" && m.alt && !(m.control || m.platform || m.function)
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
    /// Whether the rows are an [`EditableDropDown`]'s: under GNOME's rules
    /// one is taken at the press and none has a check (gnome-rows.md
    /// GN-92.27, GN-92.29).
    editable: bool,
    highlight: bool,
    /// Rows of colours ([`ColorField`]).
    swatch: bool,
    /// A row's leading icon ([`DropDown::row_icon`]).
    icon: Option<RowIconOf<D>>,
    /// Whether the current row is not drawn as such: in GNOME's list until a
    /// key or the pointer is on a row (gnome-rows.md GN-83.6), and once the
    /// pointer has left the list (GN-28), where Enter still chooses it.
    unlit: bool,
    /// Whether a search of GNOME's list is about to make its first row the
    /// current one ([`ListDelegate::perform_search`]).
    searched: bool,
    /// The row WinUI 3's pointer lights, or lit last, which leaves the
    /// current one (windows.md E60); in GNOME's list the one the pointer was
    /// on last since a key moved there, which Return takes (gnome-rows.md
    /// GN-28).
    pointed: Option<IndexPath>,
    /// The row GNOME's keys marked, where it is not the chosen one
    /// ([`Self::mark`]); it outlives the open list (gnome-rows.md GN-86.2).
    marked: Option<D::Item>,
}

impl<D: SearchableListDelegate> Rows<D> {
    /// The row marked in GNOME's list, which bears the check and which Return
    /// takes (gnome-rows.md GN-86.2): the one its keys marked, else the
    /// chosen one; the first of those a search leaves where it is not among
    /// them (GN-86.3, read with one row left).
    fn mark(&self, cx: &App) -> Option<IndexPath> {
        let item = self
            .marked
            .as_ref()
            .or(self.chosen.first().map(|(_, item)| item));
        let row = item.and_then(|item| self.delegate.position(item.value()));
        row.or_else(|| {
            let searched = !self.query.trim().is_empty();
            let section = (0..self.delegate.sections_count(cx))
                .find(|section| self.delegate.items_count(*section) > 0);
            section
                .filter(|_| searched)
                .map(|section| IndexPath::default().section(section))
        })
    }

    /// The rows from the list's top to its foot.
    fn indices(&self, cx: &App) -> impl Iterator<Item = IndexPath> {
        let delegate = &self.delegate;
        (0..delegate.sections_count(cx)).flat_map(move |section| {
            (0..delegate.items_count(section))
                .map(move |row| IndexPath::default().section(section).row(row))
        })
    }

    /// The leading icon of the row at `ix`.
    fn icon_of(&self, ix: IndexPath) -> Option<ButtonIcon> {
        let icon = self.icon.as_ref()?;
        icon(self.delegate.item(ix)?)
    }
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
        // Other rows come, and component's list makes the first of them its
        // current one right after this; GNOME's focus is in the field still,
        // and no row is drawn for it (gnome-rows.md GN-86.3).
        self.pointed = None;
        self.searched = Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::Gtk);
        self.delegate.perform_search(query, window, cx)
    }

    fn sections_count(&self, cx: &App) -> usize {
        self.delegate.sections_count(cx)
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.delegate.items_count(section)
    }

    /// Whether the rows may differ in height: where they have icons, and
    /// where the theme states the first one's padding apart.
    fn variable_item_height(&self, cx: &App) -> bool {
        self.icon.is_some()
            || ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                row_padding(r, self.swatch, true) != row_padding(r, self.swatch, false)
            })
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<DropRow> {
        let item = self.delegate.item(ix)?;
        let gtk = Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::Gtk);
        let entry = gtk && self.editable;
        let checked = if gtk && !self.multiple {
            !entry && self.mark(cx) == Some(ix)
        } else {
            self.delegate.is_item_checked(ix, item, &self.chosen, cx)
        };
        let enabled = self.delegate.is_item_enabled(ix, item, cx);
        let query = self.query.trim();
        let content = match self.delegate.render_item(ix, item, checked, window, cx) {
            Some(own) => own,
            None if self.highlight && !query.is_empty() => {
                match_highlighted(item.title(), query, cx).into_any_element()
            }
            None => item.render(window, cx).into_any_element(),
        };
        let colours = self.swatch;
        let follows = enabled
            && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                Toolkit::combo_box(r).is_some() || swatch_of(r, colours).is_some()
            });
        let winui = winui(cx);
        let hover = follows.then(|| {
            Rc::new(cx.listener(move |list, _: &MouseMoveEvent, window, cx| {
                if gtk && list.delegate_mut().pointed.replace(ix) != Some(ix) {
                    cx.notify();
                }
                if winui {
                    let rows = list.delegate_mut();
                    if rows.pointed.replace(ix) != Some(ix) {
                        cx.notify();
                    }
                } else if list.selected_index() != Some(ix) || list.delegate().unlit {
                    list.set_selected_index(Some(ix), window, cx);
                    cx.notify();
                }
            })) as OnHover
        });
        let press = (entry && enabled).then(|| {
            let owner = self.owner.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                // The state is gone where its drop-down was dropped meanwhile.
                let _ = owner.update(cx, |state, cx| state.choose(ix, window, cx));
            }) as OnPress
        });
        Some(DropRow {
            id: ElementId::Name(format!("native-drop-row-{}-{}", ix.section, ix.row).into()),
            selected: false,
            checked,
            multiple: self.multiple,
            disabled: !enabled,
            swatch: self.swatch,
            first: self.indices(cx).next() == Some(ix),
            icon: self.icon_of(ix),
            unlit: self.unlit,
            pointed: if entry {
                self.cursor == Some(ix) && !self.unlit
            } else {
                (gtk || winui) && self.pointed == Some(ix) && !self.unlit
            },
            content,
            hover,
            press,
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
        self.unlit = std::mem::take(&mut self.searched);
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
        let clicked = !window.last_input_was_keyboard();
        window.defer(cx, move |window, cx| {
            // The state is gone where its drop-down was dropped meanwhile.
            let _ = owner.update(cx, |state, cx| {
                state.choose(ix, window, cx);
                if clicked && state.leaving && state.edit.is_none() {
                    state.linger = Linger::stated(cx);
                }
            });
        });
    }
}

/// What the pointer moving over a row runs.
type OnHover = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut App)>;

/// What a press on a row runs.
type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// One row of a [`DropDown`]'s list.
#[derive(IntoElement)]
struct DropRow {
    id: ElementId,
    selected: bool,
    checked: bool,
    multiple: bool,
    disabled: bool,
    /// A colour's row, its content the colour's box.
    swatch: bool,
    /// The list's first row.
    first: bool,
    /// The icon before the content.
    icon: Option<ButtonIcon>,
    /// Whether it is drawn as any other row while it is the current one
    /// ([`Rows`]).
    unlit: bool,
    /// Whether it is drawn as the pointer's: WinUI 3's or GNOME's pointer
    /// lights it ([`Rows`]), or it is the current one of a GNOME editable
    /// box's list, which the keys light too (gnome-rows.md GN-83.6,
    /// GN-92.27).
    pointed: bool,
    content: AnyElement,
    hover: Option<OnHover>,
    /// What its press does, where its release is nobody's.
    press: Option<OnPress>,
}

impl Selectable for DropRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected && !self.unlit;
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

/// `label` after the row's `icon`, in the direction of the text; alone where
/// there is none.
fn beside(icon: Option<AnyElement>, label: Div, cx: &App) -> Div {
    let Some(icon) = icon else {
        return label;
    };
    let row = div().flex().min_w_0().items_center();
    gpui_base::LogicalStyledExt::flex_row_dir(row, cx)
        .child(icon)
        .child(label)
}

impl DropRow {
    /// A row of a [`ColorField`] whose theme `r` states the `swatch`, an
    /// item view's row: `list.highlight` at the row's state, `HOVER` the
    /// pointer's row, laid `highlight_margin` inside it, a combo box's bar
    /// (`combo_box.selection_indicator`) at its start, the content over it
    /// in `list.item_label`'s font and colour. A disabled row is never the
    /// current one, and a held button changes nothing on it (kde-more.md
    /// K213, K214); where the theme states no `list.interaction` it does not
    /// answer the pointer. Where gpui cannot draw the highlight the content lies in
    /// a [`ListRow`], gpui-component's then.
    fn coloured(self, r: &ResolvedTheme, swatch: ColorSwatch, window: &Window) -> AnyElement {
        let height = row_height(r, true).map(px).unwrap_or_else(|| {
            let line = f32::from(window.line_height());
            px(line + swatch.row_inset + swatch.row_inset)
        });
        let state = match (self.disabled, self.selected) {
            (true, _) => WidgetState::DISABLED,
            (false, true) => WidgetState::SELECTED,
            (false, false) => WidgetState::NONE,
        };
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        let part = |s: WidgetState| r.list.highlight(ListQuery::new(s));
        let highlight = if self.disabled {
            FrameParts::inert(state, answers, part)
        } else {
            FrameParts::pointed(state, part)
        };
        let pointer = FramePointer::through_keys();
        let margin = swatch.highlight_margin;
        let frame =
            PartFrame::answering((self.id.clone(), "highlight"), &highlight, "list.highlight")
                .and_then(|frame| {
                    let bar = row_bar(r, state)?;
                    Ok(frame.children(bar.map(|bar| bar.sharing(&pointer).over())))
                });
        let Ok(frame) = frame else {
            return ListRow::new(self.id)
                .selected(self.selected && !self.disabled)
                .disabled(self.disabled)
                .p_0()
                .child(div().w_full().h(height).child(self.content))
                .into_any_element();
        };
        let (text, home) = row_label(r, state, true);
        let label = match LabelFont::of(&text, r.typography.line_height_multiplier, home) {
            Ok(font) => font.text(),
            Err(_) => div(),
        };
        let label = at_opacity(label, item_opacity(r, state, |s| row_text(r, s, true).0));
        let (hovered, _) = row_label(r, under_pointer(state, answers), true);
        let selector = self.id.to_string();
        div()
            .id(self.id)
            .debug_selector(move || selector.clone())
            .group(ROW_GROUP)
            .relative()
            .w_full()
            .h(height)
            .when_some(self.hover, |row, hover| {
                row.on_mouse_move(move |event, window, cx| hover(event, window, cx))
            })
            .child(pointer_area(&pointer))
            .child(
                frame
                    .sharing(&pointer)
                    .absolute()
                    .top(px(margin.top))
                    .right(px(margin.right))
                    .bottom(px(margin.bottom))
                    .left(px(margin.left)),
            )
            .child(
                label
                    .id("label")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .when_some(crate::text_color_of(&text), |label, c| label.text_color(c))
                    .when_some(crate::text_color_of(&hovered), |label, c| {
                        label.group_hover(ROW_GROUP, move |style| style.text_color(c))
                    })
                    .child(self.content),
            )
            .into_any_element()
    }

    fn drawn(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let r = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        if let Some(r) = r
            && let Some(swatch) = swatch_of(r, self.swatch)
        {
            return self.coloured(r, swatch, window);
        }
        let state = {
            let on = |set: bool, bit: WidgetState| if set { bit } else { WidgetState::NONE };
            on(self.selected, WidgetState::SELECTED) | on(self.disabled, WidgetState::DISABLED)
        };
        let Some(r) = r.filter(|r| item_stated(r)) else {
            let placed = r.and_then(|r| r.combo_box.item_check_placement);
            // An icon the theme states for the drop-down, and one beside a
            // mark it places, is the content's; else it is the list row's
            // own.
            let (own, lists) = match r.filter(|r| placed.is_some() || icon::stated(r)) {
                Some(r) => {
                    let label = |s| r.list.item_label(ListQuery::new(s));
                    let highlight = |s| r.list.highlight(ListQuery::new(s));
                    let panel = super::dim::ground_of(r, [panel_part(r).0]);
                    let dim = Dim::of(r).on(state, panel, highlight);
                    let text = crate::text_color_of(&dim.label(state, label));
                    let line = text_line(r, &label(WidgetState::NONE), "list.item_label");
                    let place = icon::Place {
                        state,
                        dim,
                        label,
                        opacity: item_opacity(r, state, label),
                        text: text.unwrap_or_else(|| window.text_style().color),
                        line: line.map_or_else(|| window.line_height(), px),
                    };
                    let own = self.icon.map(|i| icon::element(i, r, place, window, cx));
                    (own, None)
                }
                None => (None, self.icon),
            };
            let [_, right, _, left] = r.map_or([None; 4], |r| {
                crate::padding_of(&r.list.row(WidgetState::NONE))
            });
            // Its `Select`'s rows' side padding, which is not its `ListItem`'s:
            // `Size::list_px` (`src/sizing.rs`), which is private.
            let side = px(f32::from(Size::Medium.input_px()) + 1. - LIST_INSET);
            // Where the theme states no corners, component's row's, as far
            // inside the popup's as it lies (`searchable_list/item.rs`).
            let square = r.is_some_and(|r| {
                let part = r.list.highlight(WidgetState::SELECTED);
                !part.stated.contains(PartStated::CORNERS)
            });
            let radius = f32::from(cx.theme().radius) - LIST_INSET;
            let content = beside(
                own,
                div()
                    .min_w_0()
                    .when(self.swatch, |c| c.flex_1())
                    .truncate()
                    .child(self.content),
                cx,
            );
            let content = match r.zip(placed) {
                Some((r, place)) => {
                    let mark = self.checked.then(|| {
                        let label = |s| r.list.item_label(ListQuery::new(s));
                        let highlight = |s| r.list.highlight(ListQuery::new(s));
                        let panel = super::dim::ground_of(r, [panel_part(r).0]);
                        let dim = Dim::of(r).on(state, panel, highlight);
                        check::mark(r, state, (dim, item_opacity(r, state, label)), label)
                    });
                    let padding = match row_padding(r, self.swatch, self.first) {
                        Some(p) => [p.top, p.right, p.bottom, p.left],
                        None => {
                            let [top, _, bottom, _] =
                                crate::padding_of(&r.list.row(WidgetState::NONE));
                            let own = list_row::PADDING_Y.to_pixels(window.rem_size());
                            let over = |v: Option<f32>, own: Pixels| v.unwrap_or(f32::from(own));
                            // Inside the highlight's box, which its margin
                            // insets from the row.
                            let item = r.list.highlight(ListQuery::new(WidgetState::NONE));
                            let [above, after, below, before] = list_row::margin_of(&item);
                            [
                                over(top, own) - above,
                                over(right, side) - after,
                                over(bottom, own) - below,
                                over(left, side) - before,
                            ]
                        }
                    };
                    check::row(content, mark, place, padding, cx)
                }
                None => div()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .justify_between()
                    .child(content)
                    .child(check_mark(r, self.checked)),
            };
            return ListRow::new(self.id)
                .selected(self.selected)
                .disabled(self.disabled)
                .when_some(r, |row, r| {
                    let state = match (self.disabled, self.selected) {
                        (true, _) => WidgetState::DISABLED,
                        (false, true) => WidgetState::SELECTED,
                        (false, false) => WidgetState::NONE,
                    };
                    row.bar(row_bar(r, state))
                })
                .when(square, |row| row.rounded(px(radius.max(0.0))))
                .when(left.is_none(), |row| row.pl(side))
                .when(right.is_none(), |row| row.pr(side))
                .when_some(
                    r.and_then(|r| row_padding(r, self.swatch, self.first)),
                    |row, p| {
                        row.pt(px(p.top))
                            .pr(px(p.right))
                            .pb(px(p.bottom))
                            .pl(px(p.left))
                    },
                )
                .when_some(lists, |row, icon| row.icon(icon))
                .child(content)
                .into_any_element();
        };
        let state = if self.pointed {
            state | WidgetState::HOVER
        } else {
            state
        };
        let frame = PartFrame::new(&r.combo_box.item(state), "combo_box.item")
            .and_then(|frame| Ok(frame.children(row_bar(r, state)?.map(Spot::over))));
        let Ok(frame) = frame else {
            return ListRow::new(self.id)
                .selected(self.selected)
                .disabled(self.disabled)
                .when_some(self.icon, |row, icon| row.icon(icon))
                .child(self.content)
                .into_any_element();
        };
        let (text, home) = row_label(r, state, self.swatch);
        let font = LabelFont::of(&text, r.typography.line_height_multiplier, home).ok();
        // The check mark is lettered as the row's text and dims with it.
        let label_at = |s| row_text(r, s, self.swatch).0;
        let opacity = item_opacity(r, state, label_at);
        // A text an opacity dims is dimmed by it alone.
        let lettered = match opacity {
            Some(_) => state.difference(WidgetState::DISABLED),
            None => state,
        };
        let colour = crate::text_color_of(&text).unwrap_or_else(|| component_colour(lettered, cx));
        let line = text_line(r, &label_at(WidgetState::NONE), home);
        let place = icon::Place {
            state,
            dim: row_dim(r, state, self.swatch),
            label: label_at,
            opacity,
            text: colour,
            line: line.map_or_else(|| window.line_height(), px),
        };
        let icon = self.icon.map(|i| icon::element(i, r, place, window, cx));
        let placed = r.combo_box.item_check_placement;
        let [margin, padding] = item_room(r, self.swatch, self.first);
        let marked = self.multiple || Toolkit::combo_box(r) != Some(Toolkit::Qt);
        let check = (marked && placed.is_none()).then(|| {
            at_opacity(div(), opacity)
                .flex_none()
                .child(check_mark(Some(r), self.checked))
        });
        let label = match font {
            Some(font) => at_opacity(font.text(), opacity),
            None => at_opacity(div(), opacity),
        };
        let content = beside(
            icon,
            label
                .min_w_0()
                .when(self.swatch, |l| l.flex_1())
                .truncate()
                .child(self.content),
            cx,
        );
        let content = match placed {
            Some(place) => {
                let dim = row_dim(r, state, self.swatch);
                let mark = (self.checked).then(|| check::mark(r, state, (dim, opacity), label_at));
                check::row(content, mark, place, padding, cx)
            }
            None => content,
        };
        let [top, right, bottom, left] = padding.map(px);
        let row = frame
            .w_full()
            .flex()
            .map(|row| gpui_base::LogicalStyledExt::flex_row_dir(row, cx))
            .items_center()
            .justify_between()
            .pt(top)
            .pr(right)
            .pb(bottom)
            .pl(left)
            .text_color(colour)
            .child(content)
            .children(check);
        let selector = self.id.to_string();
        let [above, after, below, before] = margin.map(px);
        div()
            .id(self.id)
            .debug_selector(move || selector.clone())
            .w_full()
            .pt(above)
            .pr(after)
            .pb(below)
            .pl(before)
            .when_some(self.hover, |row, hover| {
                row.on_mouse_move(move |event, window, cx| hover(event, window, cx))
            })
            .child(row)
            .into_any_element()
    }
}

impl RenderOnce for DropRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let off = self
            .disabled
            .then(|| ElementId::from((self.id.clone(), "off")));
        let press = self.press.clone();
        let row = self.drawn(window, cx);
        let row = match press {
            Some(press) => div()
                .w_full()
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                    press(window, cx);
                })
                .child(row)
                .into_any_element(),
            None => row,
        };
        match off {
            // component's list makes a clicked row its current one before it
            // asks the delegate (list/list.rs, `render_list_item`).
            Some(off) => div()
                .id(off)
                .w_full()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(row)
                .into_any_element(),
            None => row,
        }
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
            let end = at.saturating_add(c.len_utf8());
            c.to_lowercase().map(move |l| (l, at, end))
        })
        .collect();
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut ranges = Vec::new();
    if wanted.is_empty() {
        return ranges;
    }
    // Where the last range ends: a character of two lowercase ones may end
    // one match and begin the next.
    let mut past: usize = 0;
    let mut i: usize = 0;
    while let Some(window) = lowered.get(i..i.saturating_add(wanted.len())) {
        if window.iter().map(|(c, _, _)| *c).eq(wanted.iter().copied())
            && let (Some(first), Some(last)) = (window.first(), window.last())
            && first.1 >= past
        {
            past = last.2;
            ranges.push(first.1..last.2);
            i = i.saturating_add(wanted.len());
        } else {
            i = i.saturating_add(1);
        }
    }
    ranges
}

/// A combo box, a button that opens a list to choose from (0.8.3 spec, the
/// gpui part, G8), over a [`DropDownState`].
///
/// * **Trigger:** `combo_box.field` at its state (DISABLED, OPEN, FOCUSED or
///   FOCUS_VISIBLE) through an answering [`PartFrame`], padded by its
///   padding inside its line, `combo_box.field(NONE).margin` inside the
///   box, which takes the pointer there and from whose field the list hangs
///   (K250, K254); the chosen title in `combo_box.label`'s font
///   and colour, under the pointer `combo_box.label(HOVER)`'s, or the
///   placeholder in `combo_box.placeholder`'s colour (K820), else
///   `input.placeholder`'s; the arrow `combo_box.chevron_shape`, else
///   `marks.arrow`, at
///   `combo_box.chevron`'s size and stroke in its colour, under the pointer
///   its HOVER colour, centred in a column `combo_box.arrow_area_width` wide
///   at the line's inner edge (mirrored right to left), else component's
///   chevron; behind it, where the theme states its fill or line, the box
///   `combo_box.arrow_button` at the field's state, in the middle of the
///   field's height and of what its margin leaves of the column, the arrow
///   in the box's middle; the theme's ring while it has the focus; a disabled one's
///   parts each dimmed once by `combo_box.disabled_opacity` where the theme
///   states no other look for them at DISABLED. Where the application gives it no
///   width and the theme states `combo_box.text_end_room`, as wide as the
///   field's line and padding on the leading side, the widest text in the
///   label's font and that room (K250), measured while no search filters
///   the rows: the widest row's, the placeholder's where wider, 7 times the
///   advance of "x" where it has no row (`DropDownState::sized`). Each
///   text is as wide as `QComboBox` measures it, each glyph's box widened to
///   whole pixels (K251), where the system's face measures it (Linux and
///   FreeBSD with feature `system-fonts`), else its advance.
/// * **Panel:** `combo_box.list`, else `popover.panel`, through a
///   [`PartFrame`] appearing by its transition, below the trigger at the
///   list's top margin (above at its bottom margin where there is no room
///   below), as wide as the trigger less the list's side margins; the list
///   inside it at the part's padding from the line's inner edge (component's
///   4 on a side it leaves unstated), at most
///   `combo_box.max_rows` rows high and the whole panel at most
///   `combo_box.list(NONE).max_size[1]` before it scrolls, the lower of the
///   two (component's 20 rem where both are unstated), with the theme's
///   scroll bar; a search field stands above the rows and is counted in
///   neither.
/// * **Rows:** `combo_box.item` and `combo_box.item_label` where the theme
///   states the item (K132: the pointer moves the current row, a single
///   choice shows no check), else the list's own [`ListRow`], as
///   `combo_box.item`'s contract says, with component's `Select`'s rows'
///   padding on each side `list.row` leaves unstated; a bar at the selected
///   row's start where `combo_box.selection_indicator` states its fill; a
///   chosen row of a multiple choice is marked by `marks.check`. Where the
///   theme states `combo_box.item_check_placement` every chosen row, a single
///   choice's too, has the mark there, as `combo_box.item_check` states it
///   in the row's states; not a colour's row whose swatch is stated.
/// * **Keys:** as `QComboBox` (K185), closed: Down, Page Down, Up, Page Up,
///   Home, End and a letter choose without opening, Space, Alt+Down and F4
///   open, Enter and Return are left to the window; open: Up, Down, Home and
///   End move the current row, Enter chooses it, Escape closes the list.
///   Where `combo_box.interaction` is GNOME's the closed one opens by Space,
///   Enter and a click, Up and Down moving the focus on, and the open list
///   begins at its first row, which shows once a key or the pointer is on
///   it; its keys move the check, and Enter alone chooses the row that bears
///   it (gnome-rows.md GN-86.1 to GN-86.3); where it is macOS's the closed one opens at the press
///   and by Space, Down and Alt+Down, no letter choosing, and the open list
///   takes Up, Down, Enter, Escape and a letter, which goes to the first row
///   that begins with it. Where it is WinUI 3's (windows.md E56 to E61, E103,
///   E105) the closed one opens by Enter, Space, F4, Alt+Down, Alt+Up and a
///   click; Up, Down, Home, End and the wheel, while it has the focus, choose
///   without opening, and so do the letters typed within a second of each
///   other, as one word; the open list takes those and the page keys, Enter
///   and Space choosing its current row, F4, Alt+Down, Alt+Up and Tab closing
///   it with nothing taken, Control with Enter or Space on the chosen row
///   clearing the choice and leaving the list open (E124), and the row under
///   the pointer lit beside the current one. Escape held after it closed the
///   list goes no further until its release (E120). Every open list but `QComboBox`'s keeps any other key but
///   an application's shortcut. Where the theme states none, a click, Space
///   and Enter open it and the open list's keys are gpui-component's
///   `List`'s.
///
/// Without an installed theme, or where [`DropDownLook::of`] gives
/// [`Unmapped`], the trigger is drawn in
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
    /// A colour's box in the label's room, and rows of colours
    /// ([`ColorField`]).
    swatch: Option<AnyElement>,
    takes: Option<TakesRow<D>>,
    icon: Option<RowIconOf<D>>,
    observer: Option<PartBounds>,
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
            swatch: None,
            takes: None,
            icon: None,
            observer: None,
        }
    }

    /// `swatch` in the label's place, and the rows drawn as colours' rows,
    /// `takes` asked of each before it is chosen.
    fn swatch(mut self, swatch: AnyElement, takes: TakesRow<D>) -> Self {
        self.swatch = Some(swatch);
        self.takes = Some(takes);
        self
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

    /// The icon before an item's text in the open list, where `icon` gives
    /// one: `combo_box.item_icon` at the row's state, for what that leaves
    /// unstated `list.item_icon` and `list.icon_size`,
    /// `combo_box.item_icon_text_gap` from the text, its row
    /// `combo_box.item_icon_room` higher (kde-more.md K993, K1282).
    #[must_use]
    pub fn row_icon(mut self, icon: impl Fn(&D::Item) -> Option<ButtonIcon> + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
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

    /// Hands `observer` the bounds of the field, [`Part::Frame`], of the text
    /// in it, [`Part::Label`], and of its arrow, [`Part::Mark`], as a frame
    /// lays them out under a theme that draws them ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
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

/// The room round a drop-down's field inside its box: the margin
/// `geometry::select` lays too (`builders::combo_field_margin`). The box
/// takes the pointer there.
///
/// # Errors
///
/// [`Unmapped`], naming the side, where the theme states a
/// side that is not a finite length of 0 or more.
fn field_margin(r: &ResolvedTheme) -> crate::Mapped<[f32; 4]> {
    crate::mapping::builders::combo_field_margin(r)
}

/// What a drop-down sized to its rows takes besides its widest title, and
/// the font it is measured in, where the theme states
/// `combo_box.text_end_room` (kde-more.md K250).
struct RowsRoom {
    font: LabelFont,
    /// Whether the theme measures text as Qt's `QFontMetrics` does
    /// (`typography.text_metrics` `TextMetrics::QtFontMetrics`): the
    /// bounding width (K251) and an empty box's width by `QComboBox`'s rule
    /// (K250, K762); else as gpui lays the text out, and no width for an
    /// empty box.
    qt: bool,
    /// Its field's line and padding on the leading side and that room, and
    /// a plain one's field margin ([`field_margin`]) at both sides.
    around: f32,
    /// The family gpui is asked to draw the text in, its weight and slant:
    /// the system's face of them measures a text as Qt does (K251).
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    face: (std::sync::Arc<str>, u16, native_theme::FontStyle),
}

impl RowsRoom {
    /// The room of a drop-down under `r`, `rtl` or not: the field is
    /// `combo_box.field` and the text `combo_box.label`'s, an `editable`
    /// one's `input.field` and `input.text`. `None` where the theme states
    /// no room or the font.
    fn of(r: &ResolvedTheme, editable: bool, rtl: bool) -> Option<Self> {
        let room = r
            .combo_box
            .text_end_room
            .filter(|room| room.is_finite() && *room >= 0.0)?;
        let (field, home, text, text_home) = if editable {
            (
                r.input.field(WidgetState::NONE),
                "input.field",
                r.input.text(WidgetState::NONE),
                "input.text",
            )
        } else {
            (
                r.combo_box.field(WidgetState::NONE),
                "combo_box.field",
                r.combo_box.label(WidgetState::NONE),
                "combo_box.label",
            )
        };
        let font = LabelFont::of(&text, r.typography.line_height_multiplier, text_home).ok()?;
        // The leading side: the left, the right right to left.
        let leading = |[_, right, _, left]: [f32; 4]| if rtl { right } else { left };
        let padding = leading(crate::padding_of(&field).map(Option::unwrap_or_default));
        // A plain one's box is its field and the field's margin round it.
        let margin = if editable {
            f32::default()
        } else {
            let [_, right, _, left] = field_margin(r).ok()?;
            right + left
        };
        Some(Self {
            #[cfg(all(
                feature = "system-fonts",
                any(target_os = "linux", target_os = "freebsd")
            ))]
            face: (
                std::sync::Arc::from(font.family.as_ref()),
                text.weight,
                text.style,
            ),
            font,
            qt: r.typography.text_metrics == Some(native_theme::TextMetrics::QtFontMetrics),
            around: padding + leading(inside(&field, home)) + room + margin,
        })
    }

    /// How wide `text` is in the room's font: as KDE's Qt gives it,
    /// `QFontMetrics::boundingRect`, where the theme measures as Qt does
    /// and the system's face of the font measures it
    /// ([`super::bounding::bounding_width`], K251), else as gpui lays it
    /// out, its advance.
    fn width(&self, text: &str, window: &mut Window, cx: &mut App) -> Option<f32> {
        #[cfg(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        ))]
        if self.qt {
            let (family, weight, style) = &self.face;
            let size = f32::from(self.font.size);
            let scale = window.scale_factor();
            if let Some(width) =
                super::bounding::bounding_width((family, *weight, *style), size, text, scale)
            {
                return Some(width);
            }
        }
        self.font.width(text, window, cx)
    }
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
            swatch,
            takes,
            icon,
            observer,
        } = self;
        let colours = swatch.is_some();
        keys::claim(cx);
        state.update(cx, |s, cx| {
            s.takes = takes;
            s.multiple = multiple;
            s.searchable = searchable;
            s.disabled = disabled;
            s.on_change = on_change;
            if (disabled || super::popup::leaving()) && s.open {
                s.close(window, cx);
            }
            s.list.update(cx, |list, cx| {
                list.set_searchable(searchable, cx);
                let rows = list.delegate_mut();
                rows.multiple = multiple;
                rows.editable = false;
                rows.highlight = highlight;
                rows.swatch = colours;
                rows.icon = icon;
            });
            s.watch(window, cx);
        });
        let id =
            id.unwrap_or_else(|| ElementId::from(("native-drop-down", state.entity_id().as_u64())));
        let share = state.update(cx, |s, cx| s.share(window, cx));
        let (open, focus, title, bounds) = {
            let s = state.read(cx);
            (s.open, s.focus.clone(), s.title(), s.trigger)
        };
        let focused = !disabled && focus.is_focused(window);
        let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
        let qcombo = qcombo(cx);
        // macOS's opens by Down, with Alt too, and at the press of the left
        // button (macos-rows.md F2I-5.1, MENUS-5.1). GNOME's closed one opens
        // at the release and by Space and Enter, which is gpui's click alone,
        // and Up and Down give the focus to what stands before and after it
        // (gnome-rows.md GN-28, GN-83.6, GN-86.1).
        let gtk = Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::Gtk);
        let appkit = Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::AppKit);
        let winui = winui(cx);
        let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
        let observed = observer.clone().filter(|_| ThemeSource::of(cx).is_some());
        let label = div()
            .id((id.clone(), "label"))
            .debug_selector({
                let id = id.clone();
                move || format!("{id}-label")
            })
            .flex_1()
            .min_w_0()
            // Mirrored with the box, as Qt draws a combo box's text at its
            // visual start (kde-more.md K246).
            .when(rtl, |label| label.text_right())
            // A colour's box may lie outside the label's room (a negative
            // `combo_box.swatch.field_inset`): no clip for it.
            .when(!colours, |label| {
                label.overflow_hidden().whitespace_nowrap().truncate()
            })
            .map(|label| match (swatch, &observed) {
                (Some(swatch), _) => label.child(swatch),
                (None, None) => {
                    label.child(title.clone().or(placeholder.clone()).unwrap_or_default())
                }
                // A box as wide as the text, where the label's is as wide as
                // the room the field gives it.
                (None, Some(observer)) => {
                    label.flex().when(rtl, |label| label.justify_end()).child(
                        div()
                            .relative()
                            .min_w_0()
                            .child(title.clone().or(placeholder.clone()).unwrap_or_default())
                            .child(super::part_bounds(Part::Label, observer, px(0.))),
                    )
                }
            });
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
            .when(qcombo, |t| {
                t.key_context(if multiple {
                    keys::MULTIPLE
                } else {
                    keys::DROP_DOWN
                })
            })
            .when(appkit, |t| t.key_context(keys::POP_UP_BUTTON))
            .when(gtk, |t| t.key_context(keys::GTK_BUTTON))
            .when(winui, |t| {
                t.key_context(if multiple {
                    keys::WIN_MULTIPLE
                } else {
                    keys::WIN_BOX
                })
            })
            .when(!disabled, |t| {
                t.track_focus(&focus.clone().tab_stop(super::interaction::takes_tab(cx)))
            })
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |s, _| s.trigger = bounds)
            })
            .when(!disabled, |t| {
                let keys = state.clone();
                t.when(qcombo || winui, |t| {
                    t.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if keys.read(cx).open {
                            return;
                        }
                        let taken = keys.update(cx, |s, cx| {
                            if winui {
                                s.win_key(event, window, cx)
                            } else {
                                s.key(event, window, cx)
                            }
                        });
                        if taken {
                            cx.stop_propagation();
                        }
                    })
                })
                .when(gtk && !open, |t| {
                    // gpui's click by a key begins at a repeat too: the Enter
                    // that chose a row, still held, would open the list again.
                    t.capture_key_down(|event: &KeyDownEvent, window, cx| {
                        let stroke = &event.keystroke;
                        let opens = matches!(stroke.key.as_str(), "enter" | "space")
                            && !stroke.modifiers.modified();
                        if opens && event.is_held {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if !event.keystroke.modifiers.modified() && matches!(key, "up" | "down") {
                            cx.stop_propagation();
                            if key == "up" {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                        }
                    })
                })
                .when(appkit && !open, |t| {
                    let (by_pointer, by_key) = (state.clone(), state.clone());
                    t.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        // The focus is the list's then.
                        window.prevent_default();
                        by_pointer.update(cx, |s, cx| s.toggle(window, cx));
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let m = event.keystroke.modifiers;
                        let held = m.control || m.shift || m.platform || m.function;
                        if event.keystroke.key == "down" && !held {
                            cx.stop_propagation();
                            by_key.update(cx, |s, cx| s.toggle(window, cx));
                        }
                    })
                })
                .when(!open, |t| {
                    let state = state.clone();
                    // gpui clicks a focused element on Enter and Space too;
                    // under `QComboBox` and WinUI 3's `ComboBox` the keys are
                    // taken by `DropDownState::key` and `win_key` alone,
                    // elsewhere gpui's click opens the list. macOS's mouse
                    // click has opened it at its press.
                    t.on_click(move |event, window, cx| {
                        let taken = match event {
                            gpui::ClickEvent::Keyboard(_) => qcombo || winui,
                            gpui::ClickEvent::Mouse(_) => appkit,
                            _ => false,
                        };
                        if !taken {
                            state.update(cx, |s, cx| s.toggle(window, cx));
                        }
                    })
                })
            });
        let ring = super::ring_fade::RingFade::of((id.clone(), "focus-ring"), window, cx);
        let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        let trigger = dressed(
            trigger,
            label,
            &Trigger {
                id: id.clone(),
                open,
                disabled,
                seen,
                ring,
                focused,
                titled: title.is_some(),
                pictured: colours,
                observer,
            },
            window,
            cx,
        );
        // The list hangs from the field, inside the box's margin.
        let field = match theme.map(field_margin) {
            Some(Ok([top, right, bottom, left])) => {
                let [l, t, r, b] =
                    [bounds.left(), bounds.top(), bounds.right(), bounds.bottom()].map(f32::from);
                Bounds::from_corners(
                    gpui::point(px(l + left), px(t + top)),
                    gpui::point(px(r - right), px(b - bottom)),
                )
            }
            _ => bounds,
        };
        let panel = share.map(|share| {
            panel(
                &state,
                &id,
                theme,
                search_placeholder,
                (field, share),
                (window.rem_size(), window.scale_factor()),
                cx,
            )
        });
        let room = theme.and_then(|r| RowsRoom::of(r, false, rtl));
        let width =
            room.and_then(|room| DropDownState::sized(&state, room, placeholder, window, cx));
        // The open list has the focus in the box's stead.
        let turned = winui && (open || focused && !multiple);
        div()
            .relative()
            .when(winui, |d| escape_ends_here(d, &state, cx))
            .when_some(width, |d, width| d.w(width))
            .refine_style(&style)
            .child(trigger)
            .when(turned, |d| {
                d.child(wheel_steps(state.clone()).absolute().inset_0())
            })
            .children(panel)
    }
}

/// `box_` holding a drop-down under WinUI 3's rules, which Escape does not
/// leave once it has closed the list, neither as it repeats nor at its
/// release (windows.md E120): a dialog round it stays open.
fn escape_ends_here<D: SearchableListDelegate>(
    box_: Div,
    state: &Entity<DropDownState<D>>,
    cx: &App,
) -> Div {
    let (pressed, released) = (state.clone(), state.clone());
    box_.when(state.read(cx).escape_held, |d| {
        d.key_context(keys::ESCAPE_HELD)
    })
    .on_key_down(move |event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "escape" && pressed.read(cx).escape_held {
            cx.stop_propagation();
        }
    })
    .on_key_up(move |event: &KeyUpEvent, _, cx| {
        if event.keystroke.key != "escape" {
            return;
        }
        released.update(cx, |s, cx| {
            if std::mem::take(&mut s.escape_held) {
                cx.stop_propagation();
                cx.notify();
            }
        });
    })
}

/// A box that hands the wheel turned over it to `state` and keeps it there,
/// in the capture phase, ahead of a scroll area round it, as the number
/// field's ([`super::text_field`]).
fn wheel_steps<D: SearchableListDelegate>(
    state: Entity<DropDownState<D>>,
) -> gpui::Canvas<gpui::Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture && hitbox.should_handle_scroll(window) {
                    state.update(cx, |s, cx| s.wheel(event, window, cx));
                    cx.stop_propagation();
                }
            });
        },
    )
}

/// A canvas that tells `state` of every button pressed in the window, before
/// the press reaches anything ([`DropDownState::pointer_pressed`]).
fn presses_heard<D: SearchableListDelegate>(state: Entity<DropDownState<D>>) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    state.update(cx, |s, cx| s.pointer_pressed(window, cx));
                }
            });
        },
    )
}

/// An editable combo box (0.8.3 spec, the gpui part, G8; design run 9,
/// ruling 12): a text field over an `InputState` with the arrow of a
/// [`DropDownState`]'s list at its end.
///
/// * **Field:** [`TextField::input`](super::TextField::input), so
///   `input.field`'s frame, letters and ring, the ring
///   `combo_box.edit_focus` where the theme states it, its offset from the
///   widget's edge (K948), the component's `Input` taking
///   `geometry::input`'s refinement, as high as `combo_box.edit_height`
///   where the theme states it (K254), else as the text field; where
///   `combo_box.arrow_area_width` is
///   stated, the arrow's column lies `combo_box.edit_arrow_inset` from the
///   trailing edge (K250), else at the line's inner edge, the field's
///   trailing padding between it and the text (K45); without a column the
///   arrow is the field's last content, inside `combo_box.field`'s trailing
///   padding, as a [`DropDown`]'s.
/// * **Width:** where the application gives it none and the theme states
///   `combo_box.text_end_room`, `input.field`'s line and padding on the
///   leading side, the widest text in `input.text`'s font, as a
///   [`DropDown`]'s but without a placeholder (the field's is the line
///   edit's, which `QComboBox`'s size hint does not count), and that room
///   (K250).
/// * **Arrow:** `combo_box.edit_chevron` at the field's state, `HOVER` with
///   the pointer on the column alone; its colour, where unstated,
///   `combo_box.chevron`'s, else the
///   toolkit's, as a [`DropDown`]'s (K160). `marks.arrow` at its size and stroke, each
///   `combo_box.chevron`'s where unstated, else component's chevron, on
///   `combo_box.arrow_button`'s box as a [`DropDown`]'s, hovered with the
///   arrow, or, where the theme states `combo_box.edit_arrow_button`, on that
///   box at the field's trailing edge instead. Where it states
///   `combo_box.edit_arrow_focus` the arrow has a ring of its own and the
///   text's stands round the rest of the field, neither drawn while the list
///   is open (gnome-rows.md GN-92.28). A press on the column opens or closes
///   the list, or its release does, as the keys below say.
/// * **List:** the [`DropDown`]'s panel and rows. A choice sets the text to
///   the row's title and gives the field the focus back.
/// * **Keys** (`QComboBox`, kde-more.md K185): Up and Down choose the row
///   before or after; Alt+Down and F4 open the list; Space, Home, End,
///   Enter and Return are the text's, Enter reaching the parent as the
///   field's `InputEvent::PressEnter`, which hands the typed text to the
///   application. Where `combo_box.interaction` is macOS's, Down opens the
///   list and Alt+Down does not (macos-rows.md F2I-5.2); where it is
///   unstated, every key is the text's. On the open list, as [`DropDown`]'s.
///   Where it is GNOME's, whose older `GtkComboBox` has such a control
///   (gnome-rows.md GN-92.22 to GN-92.35), the press on the arrow takes the
///   focus to it, from the text too, and the release on it opens the list,
///   its first enabled row the current one, drawn as the pointer's, whatever
///   is chosen, from which Up and Down go on and which Return takes; a row is
///   taken at the press; a press beside the open list, on the arrow too,
///   closes it, and the left button's or a finger's does nothing else; as the
///   list closes the focus goes to the text, all of it selected. On the
///   closed one Alt+Down opens the list, from the text or the arrow, which is
///   the Tab stop after the text and which Space and Return open it from too;
///   Up and Down take the enabled word before or after, without wrapping,
///   Page Up and Page Down the first and the last, Home and End too on the
///   arrow alone, and F4 does nothing. A text typed is no row's any more,
///   also where it is a row's title: Down then takes the first word and Up
///   the last; one the application set is the row's of that title. Where it
///   is WinUI 3's (windows.md E58,
///   E60, E104, E106) Up, Down, with Alt or without, and F4 open the list,
///   and the arrow does at the release, and closes the open one so too, the
///   text focused and all of it selected then, or with a finger the caret at
///   its end (W-127), while its press moves nothing; the wheel over it, while it has the
///   focus, chooses as a [`DropDown`]'s (E122); the text keeps the focus, and what is
///   typed in it is completed to the first row that begins so, what follows
///   the caret selected, and a text with something taken out, pasted, undone
///   or redone is not (E123); on the open list Up, Down and the page keys
///   write the row they move to into the text; Enter, F4 and the focus
///   leaving take the text, choosing the row of that title, or none where no
///   row has it, and Escape brings back the text taken last, which an empty
///   text does too (E121).
#[derive(IntoElement)]
pub struct EditableDropDown<D: SearchableListDelegate> {
    state: Entity<DropDownState<D>>,
    input: Entity<InputState>,
    icon: Option<RowIconOf<D>>,
    disabled: bool,
    on_change: Option<ChangeHandler<D>>,
    style: StyleRefinement,
    id: Option<ElementId>,
}

impl<D: SearchableListDelegate> EditableDropDown<D> {
    /// The editable combo box over `state`'s rows and `input`'s text.
    pub fn new(state: &Entity<DropDownState<D>>, input: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            input: input.clone(),
            icon: None,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
            id: None,
        }
    }

    /// The icon before an item's text in the open list, as
    /// [`DropDown::row_icon`]'s; the field shows none.
    #[must_use]
    pub fn row_icon(mut self, icon: impl Fn(&D::Item) -> Option<ButtonIcon> + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    /// The field's id, which its parts' debug selectors start with (`{id}`,
    /// `{id}-arrow`); else one of the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Disabled or not: drawn disabled, no list opens.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs with the value of each row chosen, by the list or by Up and
    /// Down; not for typed text, which the field's events carry.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(&[Value<D>], &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl<D: SearchableListDelegate> Styled for EditableDropDown<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<D: SearchableListDelegate> RenderOnce for EditableDropDown<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            input,
            icon,
            disabled,
            on_change,
            style,
            id,
        } = self;
        let handle = input.read(cx).focus_handle(cx);
        keys::claim(cx);
        state.update(cx, |s, cx| {
            s.multiple = false;
            s.searchable = false;
            s.disabled = disabled;
            s.on_change = on_change;
            if s.edit.as_ref() != Some(&input) {
                let text = input.read(cx).value();
                s.searched = text.clone();
                s.taken = text;
                s.typed = None;
                s.keys_heard = super::ring_stay::key_presses(window, cx);
                s.edited = vec![
                    cx.subscribe_in(&input, window, DropDownState::on_edit),
                    cx.subscribe_in(&input, window, DropDownState::on_typed),
                ];
                s.edit = Some(input.clone());
            }
            if s.focus != handle {
                s.focus = handle.clone();
            }
            if (disabled || super::popup::leaving()) && s.open {
                s.close(window, cx);
            }
            s.list.update(cx, |list, cx| {
                list.set_searchable(false, cx);
                let rows = list.delegate_mut();
                rows.multiple = false;
                rows.editable = true;
                rows.highlight = false;
                rows.icon = icon;
            });
            s.watch(window, cx);
        });
        let id = id.unwrap_or_else(|| {
            ElementId::from(("native-editable-drop-down", state.entity_id().as_u64()))
        });
        let share = state.update(cx, |s, cx| s.share(window, cx));
        let (open, bounds, title) = {
            let s = state.read(cx);
            (s.open, s.trigger, s.title())
        };
        let focused = !disabled && handle.contains_focused(window, cx);
        let (gtk, winui) = (gtk(cx), winui(cx));
        let arrow_focus = state.read(cx).arrow_focus.clone();
        let on_arrow = gtk && !disabled && arrow_focus.is_focused(window);
        let after_key = state.update(cx, |s, _| std::mem::take(&mut s.arrow_after_key));
        let seen = (id.clone(), "arrow-focus-visible");
        let by_key = focus_seen_pressed(seen, on_arrow, after_key, window, cx);
        let fade = super::ring_fade::RingFade::of((id.clone(), "arrow-focus-ring"), window, cx);
        let ring = ThemeSource::of(cx)
            .zip(by_key.filter(|_| !open))
            .and_then(|(theme, by_key)| super::text_field::arrow_ring(theme, by_key));
        let ring = fade.drawn(ring, window, cx);
        let area_fade = SpotFade::of((id.clone(), "arrow-area"), window, cx);
        let mut at = WidgetState::NONE;
        if disabled {
            at |= WidgetState::DISABLED;
        } else if focused {
            at |= WidgetState::FOCUSED;
        }
        if open {
            at |= WidgetState::OPEN;
        }
        let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
        // Component fades its own field's suffix.
        let framed = theme.is_some_and(|r| super::TextField::frames(r, false));
        let dim = theme
            .filter(|_| framed)
            .map(|r| Dim::by(r, r.input.disabled_opacity))
            .unwrap_or_default();
        let (arrow, area) = edit_arrow(theme, at, dim, &id, cx);
        // By its transition, GNOME's 200 ms (gnome-rows.md GN-73).
        let area = area.map(|area| area.fading(area_fade));
        let column = theme.and_then(|r| {
            r.combo_box
                .arrow_area_width
                .filter(|w| w.is_finite() && *w >= 0.0)
        });
        // The trailing padding, and the arrow's distance from the trailing
        // edge, which the frame lays out no room for: `edit_arrow_inset`
        // (K250), else the line's part inside the field on that side; where
        // the theme states no column the arrow is the field's last content,
        // as far in as a plain drop-down's ([`themed`]).
        let (trail, band) = theme
            .map(|r| {
                let rest = r.input.field(WidgetState::NONE);
                let side = if rtl { 3 } else { 1 };
                let at = |sides: [Option<f32>; 4]| sides.into_iter().nth(side).flatten();
                let padding = at(crate::padding_of(&rest));
                let band = at(inside(&rest, "input.field").map(Some)).unwrap_or_default();
                let inset = r
                    .combo_box
                    .edit_arrow_inset
                    .filter(|inset| inset.is_finite() && *inset >= 0.0);
                let within = if framed && column.is_none() {
                    let plain = r.combo_box.field(WidgetState::NONE);
                    let line = at(inside(&plain, "combo_box.field").map(Some));
                    let padding = at(crate::padding_of(&plain));
                    line.unwrap_or_default() + padding.unwrap_or(f32::from(Size::Medium.input_px()))
                } else {
                    band
                };
                (padding.unwrap_or_default(), inset.unwrap_or(within))
            })
            .unwrap_or_default();
        // An arrow with a ring of its own has a column where none is stated
        // too: the same padding on its other side, GNOME's 36 (gnome-rows.md
        // GN-92.28).
        let rings = theme.filter(|r| framed && r.combo_box.edit_arrow_focus.is_some());
        let own = rings
            .filter(|_| column.is_none())
            .and_then(|r| edit_arrow_size(r, at));
        let (column, band) = match own {
            Some(size) => (Some(size + 2.0 * band), 0.0),
            None => (column, band),
        };
        let beside = super::text_field::Beside {
            apart: rings.zip(column).map(|(_, wide)| (wide + band, ring)),
            focused: on_arrow,
            open,
            area,
        };
        // Component's own field draws none for it.
        let arrow = match ring.filter(|_| !framed) {
            Some(ring) => ring.draw(arrow, window),
            None => arrow,
        };
        let pressed = state.clone();
        // Only while closed: on an open list the press outside the panel
        // has closed it already (`on_mouse_down_out`), as on the trigger of
        // a `DropDown`, and GNOME's reaches nothing here (gnome-rows.md
        // GN-92.25); WinUI 3's open list waits for the release. These two
        // open at the release too (GN-92.22, E60, W-127).
        let arrow = arrow
            .when_some(column, |a, w| a.w(px(w)).self_stretch())
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |s, _| s.arrow = bounds)
            })
            // The stop after the text (GN-92.26).
            .when(gtk && !disabled, |a| {
                a.track_focus(&arrow_focus.clone().tab_stop(true))
                    .key_context(keys::GTK_EDIT_ARROW)
            })
            .when(!disabled && (!open || winui), |a| {
                let clicked = pressed.clone();
                a.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                    pressed.update(cx, |s, cx| s.arrow_pressed(window, cx));
                })
                .when(gtk || winui, |a| {
                    a.on_click(move |event, window, cx| {
                        let by_finger = matches!(event, gpui::ClickEvent::Touch(_));
                        clicked.update(cx, |s, cx| s.arrow_clicked(by_finger, window, cx));
                    })
                })
            });
        // The arrow at the field's inner edge in either direction (K45), as
        // high as the field: its row stretches it, a share of the row's own
        // height, which the text gives it, would be none.
        let suffix = div()
            .flex()
            .map(|s| gpui_base::LogicalStyledExt::flex_row_dir(s, cx))
            .when(!framed, |s| s.h_full())
            .items_center()
            .when(column.is_some(), |s| {
                s.child(div().flex_none().w(px(trail)))
            })
            .child(arrow)
            .map(|s| if rtl { s.pl(px(band)) } else { s.pr(px(band)) });
        // The text field's frame, as high as `combo_box.edit_height` where
        // the theme states it: Breeze's editable combo box draws the line
        // edit's frame over its whole widget (K254).
        let refinement = theme.and_then(|r| {
            let edit_height = r
                .combo_box
                .edit_height
                .filter(|h| h.is_finite() && *h > 0.0);
            crate::geometry::input(r).ok().map(|style| {
                crate::toolkit::geometry::height_rule(style, edit_height, r.context.text_scale)
            })
        });
        let field = Input::new(&input).when_some(refinement.as_ref(), |mut input, style| {
            gpui::Refineable::refine(input.style(), style);
            input
        });
        // Inside a theme's frame the arrow follows the text in the frame:
        // component's suffix keeps its own end padding and fades a second
        // time where the field is disabled (input.rs, `Input::render`).
        let field = if framed {
            let field = if rtl {
                field.pl(px(0.))
            } else {
                field.pr(px(0.))
            };
            super::TextField::input(&input, field).trailing(suffix)
        } else {
            super::TextField::input(&input, field.suffix(suffix))
        }
        .editing_beside(beside)
        .disabled(disabled);
        let (up, down, keys) = (state.clone(), state.clone(), state.clone());
        let qcombo = qcombo(cx);
        // macOS's opens by Down, and not with Alt (macos-rows.md F2I-5.2).
        let appkit = Toolkit::installed(cx, Toolkit::combo_box) == Some(Toolkit::AppKit);
        let opening = state.clone();
        let trigger = div()
            .id(id.clone())
            .debug_selector({
                let id = id.clone();
                move || format!("{id}")
            })
            .when(qcombo, |t| t.key_context(keys::EDITABLE))
            .when(winui, |t| t.key_context(keys::WIN_EDITABLE))
            .role(Role::ComboBox)
            .aria_expanded(open)
            .when_some(title, |t, title| t.aria_value(title))
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |s, _| s.trigger = bounds)
            })
            .when(appkit && !disabled && !open, |t| {
                t.capture_action(move |_: &MoveDown, window, cx| {
                    cx.stop_propagation();
                    opening.update(cx, |s, cx| s.set_open(true, window, cx));
                })
            })
            .when(qcombo && !disabled && !open, |t| {
                t.capture_action(move |_: &MoveUp, window, cx| {
                    cx.stop_propagation();
                    up.update(cx, |s, cx| s.step(false, window, cx));
                })
                .capture_action(move |_: &MoveDown, window, cx| {
                    cx.stop_propagation();
                    down.update(cx, |s, cx| s.step(true, window, cx));
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if keys.update(cx, |s, cx| s.edit_key(event, window, cx)) {
                        cx.stop_propagation();
                    }
                })
            })
            .when(winui && !disabled, |t| win_editing(t, &state, open))
            .when(gtk, |t| t.key_context(keys::GTK_EDITABLE))
            .when(gtk && !disabled && !open, |t| gtk_editing(t, &state))
            .child(field);
        // The list counts from the editable field, the whole box, unless the
        // theme states that it stands as a plain box's does
        // (`combo_box.edit_list_as_plain`): from where a plain box's field
        // would stand, the box less `combo_box.field`'s margin. A side the
        // theme states as no length gpui can take leaves the list where the
        // datum is unstated, from the whole box, and is reported where the
        // box is refined: `geometry::combobox` answers `Unmapped` at that
        // side's home (`builders::combo_field_stated_margin`).
        let from = match theme.filter(|r| r.combo_box.edit_list_as_plain == Some(true)) {
            Some(r) => match field_margin(r) {
                Ok([top, right, bottom, left]) => {
                    let [l, t, r, b] =
                        [bounds.left(), bounds.top(), bounds.right(), bounds.bottom()]
                            .map(f32::from);
                    Bounds::from_corners(
                        gpui::point(px(l + left), px(t + top)),
                        gpui::point(px(r - right), px(b - bottom)),
                    )
                }
                Err(_) => bounds,
            },
            None => bounds,
        };
        let units = (window.rem_size(), window.scale_factor());
        let panel = share.map(|share| panel(&state, &id, theme, None, (from, share), units, cx));
        let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
        let room = theme.and_then(|r| RowsRoom::of(r, true, rtl));
        // The field's placeholder is the line edit's, which the size hint
        // does not count (K250).
        let width = room.and_then(|room| DropDownState::sized(&state, room, None, window, cx));
        div()
            .relative()
            .when(winui, |d| escape_ends_here(d, &state, cx))
            .when_some(width, |d, width| d.w(width))
            .refine_style(&style)
            .child(trigger)
            .when(winui && (open || focused), |d| {
                d.child(wheel_steps(state.clone()).absolute().inset_0())
            })
            .when(gtk, |d| {
                d.child(presses_heard(state.clone()).absolute().size_0())
            })
            .children(panel)
    }
}

/// `field` with the keys of WinUI 3's editable combo box (windows.md E58,
/// E104), whose text keeps the focus while its list is `open`: closed, Up and
/// Down open it; open, they and the page keys move in it, and Enter, which
/// takes the text, goes no further; Escape brings the text taken last back.
/// What the text has no action for is [`DropDownState::win_edit_key`]'s.
fn win_editing<D: SearchableListDelegate>(
    field: gpui::Stateful<Div>,
    state: &Entity<DropDownState<D>>,
    open: bool,
) -> gpui::Stateful<Div> {
    let moves = |key: &'static str| {
        let state = state.clone();
        move |window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            state.update(cx, |s, cx| {
                if s.open {
                    s.write_key(key, window, cx);
                } else {
                    s.set_open(true, window, cx);
                }
            });
        }
    };
    let (up, down) = (moves("up"), moves("down"));
    let (page_up, page_down) = (moves("pageup"), moves("pagedown"));
    let (back, keys) = (state.clone(), state.clone());
    let (undone, redone, pasted) = (state.clone(), state.clone(), state.clone());
    field
        .capture_action(move |_: &Undo, _, cx| undone.update(cx, |s, cx| s.edits_untyped(cx)))
        .capture_action(move |_: &Redo, _, cx| redone.update(cx, |s, cx| s.edits_untyped(cx)))
        .capture_action(move |_: &Paste, _, cx| pasted.update(cx, |s, cx| s.edits_untyped(cx)))
        .capture_action(move |_: &MoveUp, window, cx| up(window, cx))
        .capture_action(move |_: &MoveDown, window, cx| down(window, cx))
        .when(open, |field| {
            field
                .capture_action(move |_: &MovePageUp, window, cx| page_up(window, cx))
                .capture_action(move |_: &MovePageDown, window, cx| page_down(window, cx))
                // The text has told its Enter (`InputEvent::PressEnter`) and
                // hands it on; `DropDownState::on_edit` closes the list.
                .on_action(|_: &Enter, _, cx| cx.stop_propagation())
        })
        .capture_action(move |_: &Escape, window, cx| {
            let taken = back.update(cx, |s, cx| {
                if s.open {
                    s.escape(window, cx);
                    return true;
                }
                s.escape_held || s.text_back(window, cx)
            });
            if taken {
                cx.stop_propagation();
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if keys.update(cx, |s, cx| s.win_edit_key(event, window, cx)) {
                cx.stop_propagation();
            }
        })
}

/// `field` with the keys of GNOME's closed editable combo box (gnome-rows.md
/// GN-92.26): Up and Down of its text, and what the text has no action for or
/// its arrow hears ([`DropDownState::gtk_edit_key`]).
fn gtk_editing<D: SearchableListDelegate>(
    field: gpui::Stateful<Div>,
    state: &Entity<DropDownState<D>>,
) -> gpui::Stateful<Div> {
    let (up, down, keys) = (state.clone(), state.clone(), state.clone());
    field
        .capture_action(move |_: &MoveUp, window, cx| {
            cx.stop_propagation();
            up.update(cx, |s, cx| s.gtk_step("up", window, cx));
        })
        .capture_action(move |_: &MoveDown, window, cx| {
            cx.stop_propagation();
            down.update(cx, |s, cx| s.gtk_step("down", window, cx));
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if keys.update(cx, |s, cx| s.gtk_edit_key(event, window, cx)) {
                cx.stop_propagation();
            }
        })
}

/// The size an editable combo box's arrow is drawn at, at `at`: its own, else
/// the plain box's; `None` where neither is stated.
fn edit_arrow_size(r: &ResolvedTheme, at: WidgetState) -> Option<f32> {
    let size = |icon: IconStyle| {
        (icon.stated.contains(IconStated::SIZE) && icon.size.is_finite() && icon.size > 0.0)
            .then_some(icon.size)
    };
    size(r.combo_box.edit_chevron(at)).or_else(|| size(r.combo_box.chevron(at)))
}

/// An editable combo box's arrow (K160), and the box the field draws behind
/// it at its edge, which answers the arrow's pointer ([`edit_arrow_button`]):
/// `combo_box.edit_chevron` at `at`,
/// under the pointer at `at | HOVER`, each colour where unstated the plain
/// box's arrow's, `combo_box.chevron`'s, else the toolkit's colour as that
/// one's ([`themed`]), dimmed by `dim` in a disabled field; `marks.arrow` at
/// its size and stroke, whose colour then changes by the fades the theme
/// states for it (K203), else component's chevron.
fn edit_arrow(
    theme: Option<&ResolvedTheme>,
    at: WidgetState,
    dim: Dim,
    id: &ElementId,
    cx: &App,
) -> (gpui::Stateful<Div>, Option<Spot>) {
    let column = div()
        .id((id.clone(), "arrow"))
        .debug_selector({
            let id = id.clone();
            move || format!("{id}-arrow")
        })
        .flex()
        .flex_none()
        .items_center()
        .justify_center();
    let Some(r) = theme else {
        let column = column
            .text_color(cx.theme().muted_foreground)
            .child(Icon::new(IconName::ChevronDown));
        return (column, None);
    };
    let pointer = FramePointer::default();
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let own = edit_arrow_button(r, at, dim, rtl);
    let (column, area) = match (own, arrow_button(r, at, dim)) {
        (Some(area), _) => {
            let press = PartFrame::clear("press").sharing(&pointer);
            let press = press.absolute().top_0().left_0().size_full();
            let column = column.child(pointer_area(&pointer)).child(press);
            let area = area.ok().flatten();
            (column, area.map(|area| area.sharing(&pointer)))
        }
        (None, Ok(Some(area))) => {
            let free = r.combo_box.arrow_area_width.is_none();
            let column = column.child(pointer_area(&pointer));
            (on_area(column, area.sharing(&pointer), free), None)
        }
        _ => (column, None),
    };
    let on_field =
        move |r: &ResolvedTheme, s| dim.on(s, r.colors.window.background, |s| r.input.field(s));
    let chevron = r.combo_box.edit_chevron(at);
    // The plain box's arrow's, where this one's is unstated.
    let plain = r.combo_box.chevron(at);
    let own = chevron.stated.contains(IconStated::COLOR);
    let drawn = move |r: &ResolvedTheme, s: WidgetState| {
        if own {
            on_field(r, s).icon(s, |s| r.combo_box.edit_chevron(s))
        } else {
            on_field(r, s).icon_beside(s, |s| r.combo_box.chevron(s), |s| r.combo_box.label(s))
        }
    };
    let colour = |s: WidgetState| {
        let icon = drawn(r, s);
        icon.stated
            .contains(IconStated::COLOR)
            .then(|| crate::icon_color(&icon))
    };
    let stroke_of = |icon: &IconStyle| {
        icon.stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(icon.stroke_width)
            .flatten()
            .filter(|w| w.is_finite() && *w > 0.0)
    };
    let size = edit_arrow_size(r, at);
    let stroke = stroke_of(&chevron).or(stroke_of(&plain));
    let mark = match (r.marks.arrow.as_ref(), size, stroke) {
        (Some(mark), Some(size), Some(stroke)) => {
            Some(Mark::in_text_colour(mark, px(size), px(stroke)))
        }
        _ => None,
    };
    let tint = Tint::of(r, at, drawn)
        .filter(|_| mark.is_some() && (own || plain.stated.contains(IconStated::COLOR)));
    let glyph = match mark {
        Some(mark) => mark.into_any_element(),
        None => Icon::new(IconName::ChevronDown)
            .when_some(size, |icon, size| icon.with_size(Size::Size(px(size))))
            .into_any_element(),
    };
    if let Some(tint) = tint {
        let inked = PartFrame::clear("ink")
            .tinting(tint)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(glyph);
        return (column.child(inked), area);
    }
    let disabled = at.contains(WidgetState::DISABLED);
    let column = column
        .text_color(
            colour(at)
                .unwrap_or_else(|| on_field(r, at).own_label(at, cx.theme().muted_foreground)),
        )
        .when(!disabled, |c| {
            c.when_some(colour(at | WidgetState::HOVER), |c, hover| {
                c.hover(move |s| s.text_color(hover))
            })
        })
        .child(glyph);
    (column, area)
}

/// A colour a [`ColorField`] offers: its name, which a screen reader
/// reads, and the colour; or its custom row ([`ColorChoice::custom`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ColorChoice {
    name: SharedString,
    color: Option<Hsla>,
    custom: bool,
    /// Whether its field has an [`ColorField::on_custom`].
    asks: bool,
    disabled: bool,
}

impl ColorChoice {
    /// The colour `color` named `name`.
    #[must_use]
    pub fn new(name: impl Into<SharedString>, color: Hsla) -> Self {
        Self {
            name: name.into(),
            color: Some(color),
            custom: false,
            asks: false,
            disabled: false,
        }
    }

    /// The row for a colour of the user's own, which reads `text` in the
    /// application's language ("Custom…"). Choosing it runs
    /// [`ColorField::on_custom`]; once
    /// [`set_color`](ColorFieldState::set_color) gave it a colour it shows
    /// that, the text over it. Make it the first row, as `KColorCombo`'s is:
    /// a key that steps onto it on the closed field asks too, so elsewhere
    /// in the list it stands in the way of the rows past it. Without an
    /// `on_custom` it is disabled until it has a colour.
    #[must_use]
    pub fn custom(text: impl Into<SharedString>) -> Self {
        Self {
            name: text.into(),
            color: None,
            custom: true,
            asks: false,
            disabled: false,
        }
    }

    /// Its row cannot be chosen.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The colour; the custom row's is `None` until one was set.
    #[must_use]
    pub fn color(&self) -> Option<Hsla> {
        self.color
    }
}

impl SearchableListItem for ColorChoice {
    type Value = Option<Hsla>;

    fn title(&self) -> SharedString {
        self.name.clone()
    }

    fn value(&self) -> &Option<Hsla> {
        &self.color
    }

    fn disabled(&self) -> bool {
        self.disabled || (self.custom && !self.asks && self.color.is_none())
    }

    fn render(&self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let r = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
        let swatch = r.and_then(|r| r.combo_box.swatch);
        // The row dims the box with its label, but where the label's colour
        // alone is dimmed.
        let dim = r.filter(|_| self.disabled()).and_then(|r| {
            let off = WidgetState::DISABLED;
            let row = item_opacity(r, off, |s| row_text(r, s, true).0);
            item_picture_opacity(r, row, off)
        });
        let box_colour = self.color.map(|colour| colour_at(colour, dim));
        let text = self.custom.then(|| {
            div()
                .debug_selector(|| "native-colour-text".into())
                .truncate()
                .child(self.name.clone())
        });
        let Some(swatch) = swatch else {
            return colour_box(box_colour, false, window, cx).children(text.map(Div::relative));
        };
        // From the left in both directions, as `KColorComboDelegate::paint`
        // draws it (kde-more.md K214).
        let at = px(swatch.row_inset + swatch.text_inset);
        let text = text.map(|text| {
            text.absolute()
                .top(at)
                .right(at)
                .left(at)
                .text_left()
                .when_some(self.color, |text, colour| {
                    text.text_color(text_over(swatch, colour))
                })
        });
        let inset = px(swatch.row_inset);
        let filled = box_colour.map(|colour| {
            div()
                .debug_selector(|| "native-colour-box-row".into())
                .absolute()
                .top(inset)
                .right(inset)
                .bottom(inset)
                .left(inset)
                .rounded(px(swatch.radius.max(0.0)))
                .bg(colour)
        });
        div().size_full().children(filled).children(text)
    }
}

/// `colour` at eight bits a channel, as a `QColor` is compared.
pub(super) fn eight_bits(colour: Hsla) -> [u8; 4] {
    let c = colour.to_rgb();
    Color::new(c.r, c.g, c.b, c.a).to_srgb8()
}

/// The colour of a text over a box of `colour`
/// ([`ColorSwatch::text_on`]).
fn text_over(swatch: ColorSwatch, colour: Hsla) -> Hsla {
    let [r, g, b, a] = eight_bits(colour);
    crate::hsla(swatch.text_on(Color::from_srgb8(r, g, b, a)))
}

/// What runs with each colour a [`ColorField`] chooses.
type ColourHandler = Rc<dyn Fn(Hsla, &mut Window, &mut App)>;

/// What runs as its custom row is chosen.
type CustomHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The state of a [`ColorField`].
pub type ColorFieldState = DropDownState<SearchableVec<ColorChoice>>;

impl DropDownState<SearchableVec<ColorChoice>> {
    /// A colour field's state over `choices`, `selected` chosen as
    /// [`set_color`](Self::set_color) chooses it.
    pub fn colors(
        choices: Vec<ColorChoice>,
        selected: Option<Hsla>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut state = Self::new(SearchableVec::new(choices), Vec::new(), window, cx);
        if let Some(colour) = selected {
            state.set_color(colour, window, cx);
        }
        state
    }

    /// Chooses the row of `color`; a colour in no row becomes the custom
    /// row's, which is then chosen. Whether the field shows it: without a
    /// custom row it shows no other colour than the rows'.
    pub fn set_color(&mut self, color: Hsla, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.clear_query(window, cx);
        self.keeps = Some(keep_custom);
        let mut choices = self.choices(cx);
        let bits = eight_bits(color);
        let listed = choices
            .iter()
            .filter_map(|choice| choice.color)
            .find(|listed| eight_bits(*listed) == bits);
        let chosen = match (listed, choices.iter_mut().find(|choice| choice.custom)) {
            (Some(listed), _) => listed,
            (None, Some(custom)) => {
                custom.color = Some(color);
                self.set_items(SearchableVec::new(choices), window, cx);
                color
            }
            (None, None) => return false,
        };
        self.set_selected_value(&Some(chosen), window, cx);
        true
    }

    /// The colour chosen.
    #[must_use]
    pub fn color(&self) -> Option<Hsla> {
        self.selected_value().copied().flatten()
    }

    /// The custom row's colour, the last one it was given, chosen or not.
    #[must_use]
    pub fn custom_color(&self, cx: &App) -> Option<Hsla> {
        let mut choices = self.choices(cx).into_iter();
        choices.find(|choice| choice.custom)?.color
    }

    /// The rows' choices, those a search shows.
    fn choices(&self, cx: &App) -> Vec<ColorChoice> {
        choices_of(&self.list.read(cx).delegate().delegate)
    }

    /// Tells the custom row whether the field has an
    /// [`on_custom`](ColorField::on_custom).
    fn asks(&mut self, asks: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut choices = self.choices(cx);
        let custom = choices.iter_mut().find(|choice| choice.custom);
        if let Some(custom) = custom.filter(|custom| custom.asks != asks) {
            custom.asks = asks;
            self.set_items(SearchableVec::new(choices), window, cx);
        }
    }
}

fn choices_of(rows: &SearchableVec<ColorChoice>) -> Vec<ColorChoice> {
    (0..rows.items_count(0))
        .filter_map(|row| rows.item(IndexPath::default().row(row)).cloned())
        .collect()
}

/// `rows`, their custom row with the colour of `before`'s, where no row of
/// theirs has that.
fn keep_custom(
    before: &SearchableVec<ColorChoice>,
    rows: SearchableVec<ColorChoice>,
) -> SearchableVec<ColorChoice> {
    let mut choices = choices_of(&rows);
    let kept = choices_of(before)
        .into_iter()
        .find(|choice| choice.custom)
        .and_then(|custom| custom.color)
        .filter(|kept| {
            let mut listed = choices.iter().filter_map(|choice| choice.color);
            !listed.any(|listed| eight_bits(listed) == eight_bits(*kept))
        });
    let custom = choices.iter_mut().find(|choice| choice.custom);
    match (custom, kept) {
        (Some(custom), Some(kept)) if custom.color.is_none() => {
            custom.color = Some(kept);
            SearchableVec::new(choices)
        }
        _ => rows,
    }
}

/// A colour field, KDE's `KColorCombo` (0.8.3 spec, the gpui part, G8;
/// kde-more.md K133): a [`DropDown`] whose trigger shows the chosen colour
/// as a box in the label's room and whose rows are the colours the
/// application gives, each a box in its row.
///
/// The box's insets and corners are `combo_box.swatch`'s: inset from the
/// label's room by `field_inset`, a row the text's line high and
/// `row_inset` round the box (kde-more.md K213, K315). Its rows are a list's:
/// `list.highlight` at `highlight_margin` inside the row, under the box, a
/// ring round it on the current row and, where a key moved that away, on
/// the pointer's, at its start the bar `combo_box.selection_indicator` where
/// stated; at most `max_rows` of them show (K213). Unstated, the box
/// fills the label's room and the row's content room, with square corners,
/// in a [`DropDown`]'s rows.
///
/// It draws no colour picker. A [`ColorChoice::custom`] row asks the
/// application for a colour of the user's own ([`on_custom`](Self::on_custom)),
/// which opens its picker and hands the colour to
/// [`set_color`](ColorFieldState::set_color); component's `ColorSelect` is
/// the kit's field with a picker in it.
#[derive(IntoElement)]
pub struct ColorField {
    state: Entity<ColorFieldState>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ColourHandler>,
    on_custom: Option<CustomHandler>,
    style: StyleRefinement,
    id: Option<ElementId>,
}

impl ColorField {
    /// The colour field over `state`.
    #[must_use]
    pub fn new(state: &Entity<ColorFieldState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            accessibility_label: None,
            on_change: None,
            on_custom: None,
            style: StyleRefinement::default(),
            id: None,
        }
    }

    /// The trigger's id, as [`DropDown::id`]'s.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Disabled or not.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name a screen reader gives the field.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Runs with each colour chosen.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(Hsla, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Runs as the custom row ([`ColorChoice::custom`]) is chosen, with a
    /// colour or without one; the field keeps its colour until
    /// [`set_color`](ColorFieldState::set_color). An Enter that chose it goes
    /// no further, where one on another row reaches what lies round the
    /// field, as `QComboBox`'s does. Without it a custom row that has a
    /// colour is chosen as any other, one without is disabled.
    #[must_use]
    pub fn on_custom(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_custom = Some(Rc::new(f));
        self
    }
}

impl Styled for ColorField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            disabled,
            accessibility_label,
            on_change,
            on_custom,
            style,
            id,
        } = self;
        state.update(cx, |state, cx| state.asks(on_custom.is_some(), window, cx));
        let chosen = state.read(cx).color();
        let swatch = colour_box(chosen, true, window, cx).into_any_element();
        let takes: TakesRow<SearchableVec<ColorChoice>> =
            Rc::new(move |choice, window, cx| match on_custom.clone() {
                Some(f) if choice.custom => {
                    // The application may read or change this state in it.
                    window.defer(cx, move |window, cx| f(window, cx));
                    true
                }
                _ => false,
            });
        let mut field = DropDown::new(&state)
            .disabled(disabled)
            .when_some(id, DropDown::id)
            .when_some(accessibility_label, DropDown::accessibility_label)
            .when_some(on_change, |field, f| {
                field.on_change(move |values, window, cx| {
                    if let Some(Some(colour)) = values.first() {
                        f(*colour, window, cx);
                    }
                })
            })
            .swatch(swatch, takes);
        field.style = style;
        field
    }
}

/// A room with the box of `colour`, empty without one; `field`: the
/// trigger's label's, else a row's content's, the line of the label's or
/// the row's text high. In the field the box lies
/// `combo_box.swatch.field_inset` inside the room, its corners
/// `combo_box.swatch.radius`; unstated, it fills the room with square
/// corners. A row's box under a stated swatch is [`ColorChoice`]'s own.
fn colour_box(colour: Option<Hsla>, field: bool, window: &Window, cx: &App) -> Div {
    let r = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r);
    let line = r
        .and_then(|r| {
            if field {
                text_line(r, &r.combo_box.label(WidgetState::NONE), "combo_box.label")
            } else {
                let (text, home) = row_text(r, WidgetState::NONE, true);
                text_line(r, &text, home)
            }
        })
        .map(px)
        .unwrap_or_else(|| window.line_height());
    let swatch = r.and_then(|r| r.combo_box.swatch);
    let inset = swatch
        .as_ref()
        .filter(|_| field)
        .map(|s| s.field_inset)
        .unwrap_or_default();
    let filled = colour.map(|colour| {
        div()
            .debug_selector(move || {
                if field {
                    "native-colour-box-field".into()
                } else {
                    "native-colour-box-row".into()
                }
            })
            .absolute()
            .top(px(inset.top))
            .right(px(inset.right))
            .bottom(px(inset.bottom))
            .left(px(inset.left))
            .bg(colour)
            .when_some(swatch, |b, s| b.rounded(px(s.radius.max(0.0))))
    });
    div().relative().w_full().h(line).children(filled)
}

/// A trigger as it is drawn: a [`DropDown`]'s or a date field's.
pub(super) struct Trigger {
    pub(super) id: ElementId,
    pub(super) open: bool,
    pub(super) disabled: bool,
    /// [`focus_seen`]'s answer.
    pub(super) seen: Option<bool>,
    pub(super) ring: super::ring_fade::RingFade,
    pub(super) focused: bool,
    /// Its label is a value, not the placeholder.
    pub(super) titled: bool,
    /// Its label is a [`ColorField`]'s box, not a text.
    pub(super) pictured: bool,
    /// What the field's bounds are handed to, as [`Part::Frame`], and its
    /// arrow's, as [`Part::Mark`].
    pub(super) observer: Option<PartBounds>,
}

impl Trigger {
    /// The state its parts are read at.
    fn state(&self) -> WidgetState {
        let mut at = WidgetState::NONE;
        if self.disabled {
            at |= WidgetState::DISABLED;
        }
        if self.open {
            at |= WidgetState::OPEN;
        }
        at
    }
}

/// `trigger` with `label` and the arrow in it, in the theme's look, or
/// without a theme in gpui-component's. Its group is [`GROUP`].
pub(super) fn dressed(
    trigger: gpui::Stateful<gpui::Div>,
    label: gpui::Stateful<gpui::Div>,
    is: &Trigger,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let trigger = trigger.group(GROUP);
    let (trigger, label) = match ThemeSource::of(cx) {
        Some(ThemeSource::Next(r)) => match themed(r, trigger, label, is, window, cx) {
            Ok(trigger) => return trigger,
            Err(both) => both,
        },
        None => (trigger, label),
    };
    fallback(trigger, label, is.disabled, is.focused || is.open, cx)
}

/// The trigger drawn by `r`, its label `label` the title where `titled`,
/// else the placeholder; or both handed back where [`DropDownLook::of`] or
/// the field's frame gives [`Unmapped`].
#[allow(clippy::result_large_err)]
fn themed(
    r: &ResolvedTheme,
    trigger: gpui::Stateful<gpui::Div>,
    label: gpui::Stateful<gpui::Div>,
    is: &Trigger,
    window: &mut Window,
    cx: &App,
) -> Result<AnyElement, (gpui::Stateful<gpui::Div>, gpui::Stateful<gpui::Div>)> {
    let (id, at, seen, titled) = (&is.id, is.state(), is.seen, is.titled);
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
    let dim = Dim::by(r, r.combo_box.disabled_opacity);
    let Ok((mut look, area)) = DropDownLook::dimmed(r, at | shown, dim) else {
        return Err((trigger, label));
    };
    // The arrow turns on any focus, as Breeze's on `State_HasFocus` (K44),
    // while the field and its ring answer the focus they show: where the
    // theme states `QComboBox` (`combo_box.interaction`); elsewhere the arrow
    // answers the focus the field shows.
    if let Some(by_key) = seen.filter(|_| Toolkit::combo_box(r) == Some(Toolkit::Qt)) {
        (look.chevron, look.hover_chevron) =
            chevron_colours(r, at | super::focus_state(by_key), dim);
    }
    let frame = if disabled {
        PartFrame::new(&look.field.rest, "combo_box.field")
    } else {
        PartFrame::answering((id.clone(), "field"), &look.field, "combo_box.field")
    };
    let (Ok(frame), Ok(margin)) = (frame, field_margin(r)) else {
        return Err((trigger, label));
    };
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let resting = r.combo_box.field(WidgetState::NONE);
    let bands = inside(&resting, "combo_box.field");
    // A side the theme leaves unstated is as wide as component's `Select`
    // pads its trigger (`select.rs`, `input_px` at `Size::Medium`).
    let [top, right, bottom, left] = crate::padding_of(&resting);
    let across = |side: Option<f32>| side.unwrap_or(f32::from(Size::Medium.input_px()));
    let (right, left) = (across(right), across(left));
    let (top, bottom) = (top.unwrap_or_default(), bottom.unwrap_or_default());
    // The room the label's line is centred in: the field's least height
    // inside its paddings and lines; none stated, the line's own.
    let least =
        crate::mapping::builders::least_height(&resting, &r.combo_box.label(WidgetState::NONE));
    let room = match least {
        Some(least) => least - top - bottom - bands[0] - bands[2],
        None => f32::default(),
    };
    let centred = look.font.centred_text(room, window.scale_factor());
    let label = centred.flex_1().min_w_0().child(label).map(|l| {
        if is.pictured {
            at_opacity(l, dim.at(at))
        } else if titled {
            let hover = look.hover_label;
            l.text_color(look.label)
                .group_hover(GROUP, move |s| s.text_color(hover))
        } else {
            match look.placeholder {
                Some(colour) => l.text_color(colour),
                None => at_opacity(l, dim.at(at)),
            }
        }
    });
    let pointer = FramePointer::default();
    let area = area.map(|area| area.sharing(&pointer));
    let frame = match area {
        Some(_) if !disabled => frame.sharing(&pointer),
        _ => frame,
    };
    let glyph = match look.chevron_shape.as_ref().or(look.arrow.as_ref()) {
        Some((mark, size, stroke)) => {
            Mark::in_text_colour(mark, px(*size), px(*stroke)).into_any_element()
        }
        None => Icon::new(IconName::ChevronDown)
            .when_some(look.chevron_size, |icon, size| {
                icon.with_size(Size::Size(px(size)))
            })
            .into_any_element(),
    };
    let glyph = match &is.observer {
        Some(observer) => div()
            .relative()
            .flex_none()
            .child(glyph)
            .child(super::part_bounds(Part::Mark, observer, px(0.)))
            .into_any_element(),
        None => glyph,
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
        .text_color(look.chevron.unwrap_or_else(|| match dim.at(at) {
            // Dimmed by its colours alone: the disabled label's.
            None if disabled => look.label,
            _ => on_field(r, at, dim).faded_at(at, cx.theme().muted_foreground),
        }))
        .when(!disabled, |a| {
            a.when_some(look.hover_chevron, |a, c| {
                a.group_hover(GROUP, move |s| s.text_color(c))
            })
        })
        .when_some(look.column, |a, w| a.w(px(w)).self_stretch())
        // Centred in the field's whole height, past its padding and line.
        .when_some(area, |a, area| {
            let above = px(-(top + bands[0]));
            let below = px(-(bottom + bands[2]));
            on_area(a.mt(above).mb(below), area, look.column.is_none())
        })
        .child(glyph);
    // Leading and trailing: the right is the trailing side, the left right
    // to left (`LayoutDirection::global`).
    let (lead, trail, lead_band, trail_band) = if rtl {
        (right, left, bands[1], bands[3])
    } else {
        (left, right, bands[3], bands[1])
    };
    // The arrow's column lies `combo_box.arrow_inset` from the field's
    // trailing edge, where stated (K250), else at the line's inner edge, the
    // trailing padding between it and the label (K45); without a column the
    // arrow is the row's last content, inside the padding.
    let trail_inset = match (look.column, look.arrow_inset) {
        (Some(_), Some(inset)) => inset,
        (Some(_), None) => trail_band,
        (None, _) => trail + trail_band,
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
        .when_some(least, |f, h| f.min_h(px(h)))
        .child(label)
        .when(look.column.is_some(), |f| {
            f.child(div().flex_none().w(px(trail)))
        })
        .child(arrow)
        .children(
            is.observer
                .as_ref()
                .map(|o| super::part_bounds(Part::Frame, o, px(0.))),
        );
    let ring = seen.and_then(|by_key| {
        ThemeSource::of(cx)?.ring(
            by_key,
            OwnTrigger::AnyFocus,
            move |r, s| r.combo_box.field(s | at),
            RingHomes::COMBO_BOX,
        )
    });
    let row = match is.ring.drawn(ring, window, cx) {
        Some(ring) => ring.draw(row, window),
        None => row,
    };
    let [margin_top, margin_right, margin_bottom, margin_left] = margin;
    Ok(trigger
        .flex()
        .pt(px(margin_top))
        .pr(px(margin_right))
        .pb(px(margin_bottom))
        .pl(px(margin_left))
        .when_some(least, |t, h| t.min_h(px(h + margin_top + margin_bottom)))
        .when_some(resting.min_size[0], |t, w| {
            t.min_w(px(w + margin_left + margin_right))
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

/// The list of the drop-down over `state`, open or on its way out, placed by
/// its trigger's bounds and drawn at a share of its opacity, in a window of
/// this rem and scale.
fn panel<D: SearchableListDelegate>(
    state: &Entity<DropDownState<D>>,
    id: &ElementId,
    theme: Option<&ResolvedTheme>,
    search_placeholder: Option<SharedString>,
    (bounds, share): (Bounds<Pixels>, f32),
    (rem, scale): (Pixels, f32),
    cx: &App,
) -> AnyElement {
    let s = state.read(cx);
    let leaving = s.leaving;
    let (list, side, held) = (s.list.clone(), s.side.clone(), s.held.clone());
    let swatch = list.read(cx).delegate().swatch;
    let part = theme.map(panel_part);
    let frame = part
        .as_ref()
        .zip(theme)
        .and_then(|((part, home), r)| {
            let frame = PartFrame::new(part, home).ok()?;
            Some(frame.casting(part, shadows::popover(r, part)))
        })
        .map(|frame| frame.shown_by(share));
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
            // The rows stand off the line, the whole device pixel it is drawn
            // in where it is narrower, but where the theme states less than
            // none of it (K131).
            let side = |band: f32, padding: Option<f32>| match padding.unwrap_or(LIST_INSET) {
                over if over < 0.0 => band + over,
                padding => (band + padding).max(line_room(band, scale)),
            };
            let [bt, br, bb, bl] = inside(part, home);
            let [pt, pr, pb, pl] = crate::padding_of(part);
            let inset = [side(bt, pt), side(br, pr), side(bb, pb), side(bl, pl)];
            (margin, inset)
        }
        _ => ([0.0; 4], [LIST_INSET; 4]),
    };
    let [mt, mr, mb, ml] = margin;
    let width = px((f32::from(bounds.size.width) - ml - mr).max(0.));
    let mut anchor = bounds;
    anchor.origin.x = px(f32::from(anchor.origin.x) + ml);
    anchor.size.width = width;
    let max_rows = |r: &ResolvedTheme| match swatch_of(r, swatch) {
        Some(colours) => Some(colours.max_rows),
        None => r.combo_box.max_rows.filter(|_| item_stated(r)),
    };
    let rows = list.read(cx).delegate();
    let counted = theme.and_then(|r| rows_height(r, rows, max_rows(r)?, rem, cx));
    // The panel's greatest height holds its padding and its line too.
    let most = theme.and_then(|r| {
        let most = length(r.combo_box.list(WidgetState::NONE).max_size[1]?)?;
        let [above, _, under, _] = inset;
        Some((f32::from(most) - above - under).max(0.0))
    });
    let height = match (counted, most) {
        (Some(counted), Some(most)) => Some(counted.min(most)),
        (counted, most) => counted.or(most),
    };
    let max_h: gpui::Length = match height {
        Some(height) => px(height).into(),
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
        .debug_selector(|| "native-drop-down-rows".into())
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
    let surface = s.unrolling.now().laid(surface, {
        let side = side.clone();
        move || side.get() == Some(Placement::Top)
    });
    let popup = div().id((id.clone(), "popup"));
    let surface = if leaving {
        popup
            .debug_selector(|| "native-drop-down-vanishing".into())
            .child(Inert(surface))
    } else {
        if let Some(toolkit) = theme.and_then(Toolkit::combo_box) {
            answering(popup, state, toolkit)
                .when(toolkit == Toolkit::Gtk, |popup| {
                    popup.track_focus(&s.rows_focus)
                })
                .child(surface)
        } else {
            let escape = state.clone();
            // Escape closes the list and gives the field the focus, as
            // gpui-component's `Select` (`select.rs`, `escape`).
            dismissing(popup, state)
                .capture_action(move |_: &gpui_base::actions::Cancel, window, cx| {
                    cx.stop_propagation();
                    escape.update(cx, |s, cx| s.dismiss(window, cx));
                })
                .child(surface)
        }
    };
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
        .child(QtPlaced::new(surface));
    let layer = deferred(positioner).with_priority(super::popup::priority());
    #[cfg(feature = "gpui-fast")]
    let layer = if gpui_base::popups_beyond_window(cx) {
        layer.beyond_window()
    } else {
        layer
    };
    layer.into_any_element()
}

/// `popup` as the surface of `state`'s open list, with what a press outside
/// it does: it closes the list. Its keys are gpui-component's `List`'s.
fn dismissing<D: SearchableListDelegate>(
    popup: gpui::Stateful<Div>,
    state: &Entity<DropDownState<D>>,
) -> gpui::Stateful<Div> {
    let dismiss = state.clone();
    popup
        .debug_selector(|| "native-drop-down-panel".into())
        .occlude()
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
        .on_mouse_down_out(move |event, window, cx| {
            dismiss.update(cx, |s, cx| s.pressed_outside(event, window, cx));
        })
}

/// `popup` as the surface of `state`'s open list ([`dismissing`]), with the
/// keys of `toolkit`'s (`combo_box.interaction`): `QComboBox`'s (K185), or
/// another's ([`DropDownState::open_key`]), in each of which Enter chooses
/// the current row and Escape closes the list. Once the pointer has left
/// GNOME's list no row is drawn as the current one, and Enter still chooses
/// the one it was on last (gnome-rows.md GN-28).
fn answering<D: SearchableListDelegate>(
    popup: gpui::Stateful<Div>,
    state: &Entity<DropDownState<D>>,
    toolkit: Toolkit,
) -> gpui::Stateful<Div> {
    let qt = toolkit == Toolkit::Qt;
    let pressed = |key: &'static str| {
        let state = state.clone();
        move |window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            state.update(cx, |s, cx| s.open_action(toolkit, key, window, cx));
        }
    };
    let (first, last) = (pressed("home"), pressed("end"));
    let (up, down) = (pressed("up"), pressed("down"));
    let (enter, escape) = (pressed("enter"), pressed("escape"));
    dismissing(popup, state)
        .key_context(if qt { keys::DROP_LIST } else { keys::MENU })
        .when(!qt, |popup| {
            popup
                .capture_action(move |_: &gpui_base::actions::SelectFirst, window, cx| {
                    first(window, cx);
                })
                .capture_action(move |_: &gpui_base::actions::SelectLast, window, cx| {
                    last(window, cx);
                })
        })
        .when(toolkit == Toolkit::Gtk, |popup| {
            let state = state.clone();
            // A key press must not count as the pointer leaving the list.
            popup
                .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                .on_hover(move |inside, _, cx| {
                    if !*inside {
                        state.update(cx, |s, cx| s.pointer_left(cx));
                    }
                })
        })
        // Before component's `List`, which takes its current row away on
        // Escape (`on_action_cancel`), wraps round at its ends
        // (`RowsCache::prev`, `next`) and keeps Enter to itself
        // (`on_action_confirm`).
        .capture_action(move |_: &gpui_base::actions::Cancel, window, cx| escape(window, cx))
        .capture_action(move |_: &gpui_base::actions::SelectUp, window, cx| up(window, cx))
        .capture_action(move |_: &gpui_base::actions::SelectDown, window, cx| down(window, cx))
        .capture_action({
            let state = state.clone();
            move |confirm: &gpui_base::actions::Confirm, window, cx| {
                if !confirm.secondary {
                    enter(window, cx);
                } else if !qt {
                    cx.stop_propagation();
                    if toolkit == Toolkit::WinUi {
                        state.update(cx, |s, cx| s.list_clear(window, cx));
                    }
                }
            }
        })
        .on_key_down({
            let state = state.clone();
            move |event: &KeyDownEvent, window, cx| {
                let m = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                if !qt {
                    if state.update(cx, |s, cx| s.open_key(toolkit, event, window, cx)) {
                        cx.stop_propagation();
                    }
                    return;
                }
                if opens(event) {
                    cx.stop_propagation();
                    state.update(cx, |s, cx| s.take_current(window, cx));
                    return;
                }
                if m.control || m.alt || m.platform || m.function {
                    return;
                }
                let taken = matches!(key, "home" | "end")
                    && state.update(cx, |s, cx| s.list_key(key, window, cx));
                if taken || key == "tab" || keys::stays(key, window) {
                    cx.stop_propagation();
                }
            }
        })
}
