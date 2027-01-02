//! The combo box (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::color::Color;
use crate::geometry::{Edges, Stroke};
use crate::marks::MarkShape;
use crate::motion::{PanelUnroll, Transition};
use crate::query::StyleQuery;
use crate::style::{FocusIndicator, IconStyle, PartStyle, TextStyle};

/// A colour shown as a box in a combo box (a colour combo box): in the
/// field and in a row of its list, with what else that list has of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct ColorSwatch {
    /// The box's edges in the field, each as a distance inward from the
    /// label's room (inside the field's padding, before the arrow's area),
    /// in logical pixels; a negative one lies outside the room.
    pub field_inset: Edges,
    /// The box's distance from a list row's edge, on every side, in logical
    /// pixels; a colour's row is as high as the text's line and twice this.
    pub row_inset: f32,
    /// The box's corner radius, in logical pixels.
    pub radius: f32,
    /// The distance of a row's highlight from the row's edges, in logical
    /// pixels. Where a swatch is stated, every row of the colour combo box's
    /// list, a colour's and a text's, is an item view's row: its highlight is
    /// [`ListWidget::highlight`](crate::ListWidget::highlight) and its text
    /// [`ListWidget::item_label`](crate::ListWidget::item_label), queried as
    /// a list's row in a view with the focus (`SELECTED` the current row,
    /// `HOVER` the pointer's, `PRESSED` with it while a button is held
    /// there, `DISABLED` a disabled row, never with `SELECTED`:
    /// [`WidgetState::DISABLED`](crate::query::WidgetState::DISABLED)), the
    /// highlight this far inside the row in place of the list highlight's
    /// margin, under the box.
    pub highlight_margin: Edges,
    /// A row's text, alone or over its box, starts this far inside the box's
    /// room from the row's left, in both directions (a `KColorCombo`'s own
    /// drawing; a plain combo box's text moves to the right under
    /// right-to-left), and from the top, in logical pixels; it is not
    /// centred.
    pub text_inset: f32,
    /// A text over a colour's box is black where the greatest of the
    /// colour's red, green and blue (gamma-encoded) is above this, white
    /// otherwise; in `0.0..=1.0`. [`text_on`](Self::text_on) reads it.
    pub dark_text_above: f32,
    /// How many rows the colour combo box's list shows before it scrolls, at
    /// least one, in place of [`ComboBoxWidget::max_rows`].
    pub max_rows: u32,
}

impl ColorSwatch {
    /// A swatch of these insets and radius, its list's highlight
    /// `highlight_margin` inside a row, a row's text `text_inset` inside the
    /// box's room and black over a colour above `dark_text_above`, the list
    /// `max_rows` rows high.
    #[must_use]
    pub fn new(
        field_inset: Edges,
        row_inset: f32,
        radius: f32,
        highlight_margin: Edges,
        text_inset: f32,
        dark_text_above: f32,
        max_rows: u32,
    ) -> Self {
        Self {
            field_inset,
            row_inset,
            radius,
            highlight_margin,
            text_inset,
            dark_text_above,
            max_rows,
        }
    }

    /// The colour of a text over a box of `color`: opaque black where the
    /// greatest of `color`'s red, green and blue is above
    /// [`dark_text_above`](Self::dark_text_above), else opaque white; the
    /// alpha of `color` is not read.
    #[must_use]
    pub fn text_on(&self, color: Color) -> Color {
        if color.r.max(color.g).max(color.b) > self.dark_text_above {
            Color::BLACK
        } else {
            Color::WHITE
        }
    }
}

/// How a combo box and its open list answer the keyboard and the pointer
/// ([`ComboBoxWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ComboBoxInteraction {
    /// Qt's `QComboBox`, as KDE runs it (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The keys** on a focused box, closed and open, plain and editable
    ///   (kde-more.md K185): closed and plain, Space, Alt+Down and F4 open
    ///   the list, Up, Alt+Up and Page Up choose the row above, Down and
    ///   Page Down the row below, Home the first, End the last, typed text
    ///   the row it begins (a search by prefix), disabled rows skipped, and
    ///   Enter and Return reach the parent; closed and editable, the same moves but Home and
    ///   End, which move the text cursor, Space and letters typed, and Enter
    ///   and Return keep the entry and reach the parent; open, Up, Down,
    ///   Home and End move the list's current row, Return and Enter choose
    ///   it and close the list, Space does nothing and Escape closes it, the
    ///   entry unchanged.
    /// * **The open list's one current row** (K132): the hovered row and
    ///   the current row are the same, the pointer moving the current row;
    ///   no mark on the chosen entry, which is the current row as the list
    ///   opens.
    /// * **The pointer leaving the open list** moves nothing: the last row it
    ///   was over stays current, selected and lit, the list stays open,
    ///   Return chooses that row and Down moves on from it (K760: below the
    ///   list, beside it and above it onto the box, plain and editable, 80
    ///   of 80 cases, light and dark, scales 1 and 2).
    ///
    /// Not measured: a list long enough to scroll, Escape after the pointer
    /// left, and a release outside the list.
    QComboBox,
    /// GTK 4's `GtkDropDown`, as libadwaita 1.10 runs it (gnome-rows.md):
    ///
    /// * **Closed** (GN-28, GN-83.6, GN-86.1): Space, Return and the
    ///   keypad's Enter open the list. Up and Down move the focus to the
    ///   widget above and below, as Shift+Tab and Tab do; Home, End, Page
    ///   Up, Page Down, Left, Right, Escape, Alt+Down, F4 and letters do
    ///   nothing. No key changes the choice, and every key but the three
    ///   that open goes on to the window. The pointer opens the list at the
    ///   release, not at the press.
    /// * **Open** (GN-28, GN-83.6, GN-86.2): the focus is on the first row,
    ///   whichever is chosen, and the list stays at its top. The row under
    ///   the pointer is hovered. The list has a marked row, the chosen one
    ///   at first, drawn with the check mark and no fill; the focused row
    ///   draws nothing more.
    ///   * Up, Down, Left and Right on a focused row that is not the marked
    ///     one mark it and do not move; on the marked row Up and Down go one
    ///     on, and stop at either end. Home and End mark the first and the
    ///     last row, Page Down goes 9 rows on, Space marks the focused row;
    ///     the list stays open. Tab and Shift+Tab move the focus by a row
    ///     without marking it, round both ends, and never leave the list. A
    ///     letter does nothing.
    ///   * Return and the keypad's Enter close the list and choose the
    ///     marked row, not the focused one, and the row last under the
    ///     pointer after a move of it. Escape closes the list and the choice
    ///     stays; the mark is not put back: the next opening shows it where
    ///     it was left, and Return then chooses that row. Both give the
    ///     focus back to the button.
    /// * **Open with a search field** (GN-86.3): the focus is in the field,
    ///   where Escape, Return, Up, Page Up and Page Down do nothing; Down,
    ///   Tab and Shift+Tab go to the first row without marking it, and from
    ///   a row the keys are the list's above, Shift+Tab on the first and
    ///   Tab on the last row going back to the field. The next opening has
    ///   an empty field and every row.
    /// * No key pressed while the list is open reaches the window or the
    ///   dialog (GN-86.4): the first Escape closes the list alone, the next
    ///   one the dialog; from the search field none closes either.
    /// * **With an entry** (GN-92.22 to GN-92.29, GN-92.31 to GN-92.35):
    ///   `GtkDropDown` has none, so this is the deprecated `GtkComboBox`'s.
    ///   * The press on the arrow gives the arrow's button the focus, from
    ///     the entry too, and opens nothing, however long it is held; the
    ///     release on the arrow opens the list, drawn off it and back too.
    ///     Let go off the arrow, where a row would stand as well, the press
    ///     opens and takes nothing, and the focus stays on the arrow.
    ///   * Closed, Alt+Down opens the list from the entry and from the arrow,
    ///     Space, Return and the keypad's Enter from the arrow. In the entry
    ///     Space is a letter, and Return and Enter are its `activate`, which
    ///     changes nothing. F4 does nothing.
    ///   * Down and Up take the next and the previous row's text, and nothing
    ///     at the last and the first, Page Up and Page Down the first and the
    ///     last row's, from the entry and from the arrow; Home and End too
    ///     from the arrow, while in the entry they move the caret. The focus
    ///     stays where it is, nothing is selected, and the caret is at the
    ///     start. Disabled rows are stepped over.
    ///   * Typed text chooses no row, a row's own text neither. With no row
    ///     chosen Down takes the first row's text and Up the last, whatever
    ///     is typed.
    ///   * Open, the focus is on the first row, whichever is chosen and
    ///     however the list was opened, the first enabled one where rows are
    ///     disabled, and that row alone is marked, by the fill of the
    ///     pointer's row, without a check: Down and then Return choose the
    ///     second. The entry's text, its caret and its selection stay
    ///     meanwhile. A row is taken, and the list closes, at the press.
    ///   * A press outside the open list closes it, on the entry and on the
    ///     arrow too; it reaches nothing else, and its release does nothing,
    ///     so a second click on the arrow does not open the list again.
    ///   * As the list closes, by Escape, by a row taken or by a press
    ///     outside, the focus goes to the entry, wherever it was before, its
    ///     whole text selected and the caret at its end.
    ///
    /// Not measured: Left and Right on the marked row, Page Up but on the
    /// first row, where it does nothing. With an entry: a click in another
    /// window, one of the other buttons, a touch, and a click or a drag under
    /// GNOME's own compositor; on the closed box the keys with Ctrl or Shift,
    /// Alt+Up, and a text brought back by Ctrl+Z; on the open list, every key
    /// but Down, Up, Return and Escape; a click on a disabled row, and a list
    /// without an enabled one; a list that scrolls.
    GtkDropDown,
    /// AppKit's `NSPopUpButton`, on macOS 15 and 26 (macos-rows.md
    /// F2I-5.1): Space, Down and Option+Down open the list; a letter on the
    /// closed button neither opens it nor changes the choice. On 26 Up and
    /// Option+Up open it too, and Return, Home, End, the page keys, Left,
    /// Right and the wheel do nothing (MAC-63.24). The open list
    /// is a menu and answers as
    /// [`MenuInteraction::NsMenu`](crate::MenuInteraction::NsMenu).
    ///
    /// An editable combo box (`NSComboBox`, F2I-5.2): Down alone opens the
    /// list, Option+Down does not; Space and letters are typed. In the open
    /// list, on 26 (MAC-63.25), Up and Down move the marked row and leave the
    /// text, Return takes the marked row and closes, Escape closes.
    NsPopUpButton,
    /// WinUI 3's `ComboBox`, as the source of WinUI 2.7.2 has it
    /// (windows.md), with what was measured of it (windows-rows.md W-91):
    ///
    /// * **Closed and plain** (E56): Enter, Space, F4, Alt+Down and Alt+Up
    ///   open the list. Down and Up choose the next and the previous enabled
    ///   row at once, Home and End the first and the last; nothing wraps.
    ///   Page Up, Page Down, Left, Right and Escape go on to the parent.
    /// * **Typed letters** (E57) choose at once the next row that begins
    ///   with them, round the end of the list, the letters' case, accents
    ///   and width not counted (E149: `win_ui_search_key`, behind the
    ///   `text-search` feature, gives what is compared); 1000 ms without a
    ///   letter start a new word. Until then Space is a letter of the word
    ///   and Enter does nothing.
    /// * **Closed and editable** (E58): Down and Up, with Alt or without,
    ///   and F4 open the list. Typing completes the text with the first row
    ///   that begins so, the added part selected. Enter takes the text,
    ///   Escape brings back the value, Tab takes the text and goes on. Left,
    ///   Right, Home, End and Space are the text's.
    /// * **Open** (E59): Up, Down, Home, End and the page keys move the
    ///   focused row, and the choice waits. Enter and Space choose the row
    ///   and close the list. Escape, F4, Alt+Up and Alt+Down close it;
    ///   Escape brings back the row chosen at the opening. Tab closes it and,
    ///   on a plain box, goes on. Left and Right are taken and do nothing. Ctrl with Enter
    ///   or Space on the chosen row clears the choice.
    /// * **What the closing keys take, plain** (E103): F4, Alt+Up, Alt+Down
    ///   and Tab leave the focused row and keep the one chosen before; only
    ///   Enter and Space choose the focused one. F4 with a modifier does
    ///   nothing.
    /// * **Typed letters on the open list, plain** (E105), choose at once the
    ///   next row that begins with them, searched from the chosen row and not
    ///   from the focused one, by the rules of E57; the list stays open, and
    ///   the focus goes to that row, which is scrolled into view. Escape then
    ///   brings back the row chosen at the opening, or keeps the letters'
    ///   row where none was; F4, Alt+Up, Alt+Down and Tab keep it. Until the
    ///   word ends Space is a letter of it, and Enter chooses the focused
    ///   row and closes the list, where on the closed box it does nothing.
    /// * **Open and editable** (E104, E106): a key that moves writes its row
    ///   into the text. Letters go into the text, which is completed as on
    ///   the closed box; the row that matches is marked and scrolled into
    ///   view, and chosen only as the list closes. F4, Tab and Enter close
    ///   the list and take the row moved to or typed, a text that is no row
    ///   going to the application; Tab then goes on to no other control: the
    ///   focus stays in the text, all of it selected (windows-rows.md
    ///   W-143). Escape brings back the row and the text
    ///   of the opening. With the focus in the text Alt+Up and Alt+Down do
    ///   not close the list: they move as Up and Down do.
    /// * **The pointer** (E60) opens the list at the button's release, over
    ///   the box alone (W-91), an editable box's only from its arrow, which
    ///   closes it too. As it opens the chosen row is focused, the first
    ///   where none is. The hovered row lights and the focused row keeps its
    ///   mark, so two rows can be marked, and the pointer leaving the list
    ///   changes neither. A row is chosen at the release. A press outside
    ///   closes the list, nothing chosen.
    /// * **The arrow of an editable box** (W-127): the press moves no focus
    ///   and opens nothing; the release opens the list, or closes the open
    ///   one. While the list is open the focus is in the text box, whether it
    ///   was there before or not, its whole text selected, where the pointer
    ///   was no finger. Escape closes the list with the value it had at the
    ///   opening, and a chosen row's text stands in the box selected.
    /// * **The wheel** (E61): over a focused, closed box a notch chooses the
    ///   next or the previous row; over one without the focus it scrolls
    ///   what is round it. On the open list it scrolls nothing outside.
    ///
    /// Not read: the page keys in an editable box, and whether after Escape
    /// and after a click on a row the focus is in an editable box's text at
    /// once or first on the box.
    WinUiComboBox,
}

/// Where the chosen row of a combo box's open list shows its mark
/// ([`ComboBoxWidget::item_check_placement`]), centred in the row's height.
#[derive(Clone, Copy, Debug, PartialEq)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum RowCheckPlacement {
    /// In a column before every row's icon and text, as a menu's
    /// [`check_column`](crate::MenuWidget::check_column), in logical pixels.
    Leading {
        /// The distance of the mark's square, not of its ink, from the row's
        /// leading edge.
        inset: f32,
        /// The room added before every row's icon or text, the unchosen
        /// rows' too.
        room: f32,
    },
    /// After the row's text, ending at the row's trailing padding.
    Trailing,
}

/// A combo box, the button that opens a drop-down list: its field, the
/// current choice's label, the chevron and the open list. The open combo box
/// is the one queried with `OPEN`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComboBoxWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The width of the area at the field's end that holds the chevron, in
    /// logical pixels; `None` where no source states it.
    pub arrow_area_width: Option<f32>,
    /// Where a drop-down sizes itself to its rows, the distance from the
    /// widest row's text to the field's trailing edge, in logical pixels, the
    /// field's line and the arrow's area within it. The field's width is then
    /// its line and padding on the leading side, the widest text and this; an
    /// editable one's padding is the text field's, its line too. A plain
    /// one's field then stands inside the field's margin; an editable one's
    /// field is the whole widget, without that margin. It is not a
    /// padding: in a field of another width the text still runs to the
    /// arrow's area. `None` where no source states it (the toolkit's own
    /// width). It states the room alone, not how the widest text is
    /// measured: Qt's bounding width is
    /// [`Typography::text_metrics`](crate::Typography::text_metrics)'s rule,
    /// taken where that is stated and not where this one is.
    pub text_end_room: Option<f32>,
    /// The distance of the arrow's area,
    /// [`arrow_area_width`](Self::arrow_area_width) wide, from the trailing
    /// edge of an editable combo box's field, in logical pixels, the field's
    /// line within it. `None` where no source states it: at the line's inner
    /// edge, where a plain combo box's arrow area ends.
    pub edit_arrow_inset: Option<f32>,
    /// The distance of the arrow's area,
    /// [`arrow_area_width`](Self::arrow_area_width) wide, from the trailing
    /// edge of a plain combo box's field (its visible box), in logical
    /// pixels, the field's line within it. `None` where no source states it:
    /// at the line's inner edge, the line's width from the field's edge.
    /// The label's room ends the field's trailing padding before the area's
    /// leading edge, the area placed by this distance, not by the line's
    /// width.
    pub arrow_inset: Option<f32>,
    /// The height of an editable combo box's field, its line within it, in
    /// logical pixels: the whole widget, the field's line and padding the
    /// text field's, its text's box centred in it as
    /// [`InputWidget::text_box_height`](crate::widgets::InputWidget::text_box_height)
    /// says. It is not the text field's own height, nor a plain combo box's
    /// field's, which its line, its padding round the label's line and its
    /// least height give, inside the field's margin: the margin of
    /// [`field`](Self::field) does not apply to an editable combo box, whose
    /// field is the whole widget. `None` where no source states it: as high
    /// as the text field. Where the preset derives it from the label's text line, a
    /// patch that changes that line derives it again
    /// ([`ResolvedTheme::apply_patch`](crate::ResolvedTheme::apply_patch)).
    pub edit_height: Option<f32>,
    /// The opacity of the disabled combo box; `None` where no source states
    /// it. A part for which the theme states a disabled colour of its own,
    /// other than the enabled one, is drawn in that colour as stated and not
    /// faded again; the opacity fades every other part, those drawn as one
    /// group.
    pub disabled_opacity: Option<f32>,
    /// The padding of a row of the open list, from the row's outer edge to
    /// its text, in logical pixels; such a row has no margin. `None` where no
    /// source states it: the row takes the margin and the padding of
    /// [`item`](Self::item) where the theme states them (on macOS and
    /// Windows the menu item's), else the list row's own padding.
    pub row_padding: Option<Edges>,
    /// The padding of the open list's first row where it differs from
    /// [`row_padding`](Self::row_padding): the rows below it lie that much
    /// lower. `None` where no source states it: the first row's padding is
    /// `row_padding`.
    pub first_row_padding: Option<Edges>,
    /// The space between a row's leading icon ([`item_icon`](Self::item_icon))
    /// and its text in the open list, in logical pixels; `None` where no
    /// source states it ([`ListWidget::icon_text_gap`](crate::ListWidget::icon_text_gap)).
    pub item_icon_text_gap: Option<f32>,
    /// The height a leading icon adds to its row of the open list, in logical
    /// pixels: the content of a row with an icon is as high as the larger of
    /// the text's line and the icon, plus this, and the row's padding, the
    /// first row's its own, comes on top; `None` where no source states it
    /// (the larger of the two alone).
    pub item_icon_room: Option<f32>,
    /// How many rows the open list shows before it scrolls, at least one; a
    /// colour combo box's list shows [`ColorSwatch::max_rows`] where
    /// [`swatch`](Self::swatch) is stated. `None` where no source states it.
    pub max_rows: Option<u32>,
    /// The box a colour combo box shows its colour in, and its list's rows:
    /// where it is stated, every row of that list, a colour's and a text's,
    /// is an item view's row, its highlight
    /// [`ListWidget::highlight`](crate::ListWidget::highlight) at
    /// [`ColorSwatch::highlight_margin`] and its text
    /// [`ListWidget::item_label`](crate::ListWidget::item_label), not
    /// [`item`](Self::item) and [`item_label`](Self::item_label). `None`
    /// where no source states it (the box fills the label's room and the
    /// row's content room, square; the rows, their text and the row limit
    /// are the combo box's own, a text over a box in the row's text colour).
    pub swatch: Option<ColorSwatch>,
    /// How the open list vanishes: its opacity from 1 to 0 over this
    /// transition; `None` where no source states it (it is gone at once).
    pub list_exit_transition: Option<Transition>,
    /// How the list unrolls as it opens, beside the fade
    /// [`list`](Self::list)'s own transition times; `None` where no source
    /// states it (it has its whole height at once).
    pub list_unroll: Option<PanelUnroll>,
    /// How the list rolls up as it closes, beside
    /// [`list_exit_transition`](Self::list_exit_transition): it is gone when
    /// the longer of the two ends. `None` where no source states it (it keeps
    /// its whole height).
    pub list_exit_unroll: Option<PanelUnroll>,
    /// Whether Enter or Return on the open list, having chosen the row and
    /// closed the list, also reaches the window, where a dialog's default
    /// button takes it. `None` where no source states it: it does not.
    pub list_enter_reaches_parent: Option<bool>,
    /// Whether an editable combo box's open list stands round the widget
    /// where a plain one's stands round a widget of the same size: its
    /// [`list`](Self::list) margin counted from where a plain box's field
    /// would stand, the widget less [`field`](Self::field)'s margin, and not
    /// from the editable field, which is the whole widget. `Some(false)`, and
    /// `None` where no source states it: the margin counts from the editable
    /// field, as for every combo box before this datum.
    pub edit_list_as_plain: Option<bool>,
    /// The keyboard focus indicator of an editable combo box, drawn round
    /// its field, the whole widget, whose line and padding are the text
    /// field's: its offset counts from the widget's edge. Where it is stated
    /// an editable combo box takes it in place of [`field`](Self::field)'s
    /// `focus`, the plain box's indicator. `None` where no source states it:
    /// an editable combo box takes `field`'s `focus`, as every combo box did
    /// before this datum. Where [`edit_arrow_focus`](Self::edit_arrow_focus)
    /// is stated it stands round the text's part alone.
    pub edit_focus: Option<FocusIndicator>,
    /// The focus indicator of an editable combo box's arrow, where the arrow
    /// takes the focus beside the text: drawn round the arrow's column alone
    /// while the arrow has the focus. Where it is stated the box has no ring
    /// round the whole: the text's, [`edit_focus`](Self::edit_focus), stands
    /// round the field up to that column while the text has the focus. Each
    /// counts its offset from its own part's edges, square where the two
    /// parts meet and with the field's corners at the other side, and while
    /// the list is open neither is drawn. `None` where no source states it:
    /// one ring stands round the whole box.
    pub edit_arrow_focus: Option<FocusIndicator>,
    /// How the combo box and its open list answer the keyboard and the
    /// pointer; `None` where no source states it (the toolkit's own). A
    /// connector runs the stated model whatever the combo box's look, and
    /// where it is `None` leaves the keys to its toolkit's own drop-down.
    pub interaction: Option<ComboBoxInteraction>,
    /// The shape of a plain combo box's arrow, drawn as it stands and not
    /// turned, by [`chevron`](Self::chevron)'s size, colour and stroke width,
    /// in place of [`Marks::arrow`](crate::Marks::arrow); an editable one's,
    /// [`edit_chevron`](Self::edit_chevron), stays `Marks::arrow` (macOS:
    /// two chevrons on a pop-up button and one on a combo box, fits.md M14 to
    /// M16). `None` where no source states it: `Marks::arrow`.
    pub chevron_shape: Option<MarkShape>,
    /// Where a row of the open list shows [`item_check`](Self::item_check),
    /// the chosen row's mark; `None` where no source states it, and then no
    /// row has a mark.
    pub item_check_placement: Option<RowCheckPlacement>,
    pub(crate) field: PartRules,
    pub(crate) edit_field: PartRules,
    pub(crate) label: TextRules,
    pub(crate) list: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) chevron: IconRules,
    pub(crate) edit_chevron: IconRules,
    pub(crate) placeholder: TextRules,
    pub(crate) arrow_button: PartRules,
    pub(crate) edit_arrow_button: PartRules,
    pub(crate) item_icon: IconRules,
    pub(crate) item_check: IconRules,
    pub(crate) selection_indicator: PartRules,
    /// Where the preset derives [`edit_height`](Self::edit_height) from the
    /// label's text line alone: its least height and what it adds to the
    /// line, the height the larger of the least height and the line plus
    /// that. A patch that
    /// changes the label's line derives it again
    /// ([`ResolvedTheme::apply_patch`]); one that states it ends this.
    ///
    /// [`ResolvedTheme::apply_patch`]: crate::ResolvedTheme::apply_patch
    pub(crate) edit_height_from_line: Option<[f32; 2]>,
}

/// The parts of a combo box for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComboBoxParts {
    /// The field.
    pub field: PartStyle,
    /// The corners of an editable combo box's field.
    pub edit_field: PartStyle,
    /// The current choice's text.
    pub label: TextStyle,
    /// The open list.
    pub list: PartStyle,
    /// A row of the open list.
    pub item: PartStyle,
    /// A row of the open list's text.
    pub item_label: TextStyle,
    /// The chevron.
    pub chevron: IconStyle,
    /// The chevron of an editable combo box.
    pub edit_chevron: IconStyle,
    /// The text a plain combo box shows while nothing is chosen.
    pub placeholder: TextStyle,
    /// The box behind the chevron.
    pub arrow_button: PartStyle,
    /// The box behind the chevron of an editable combo box.
    pub edit_arrow_button: PartStyle,
    /// A row of the open list's leading icon.
    pub item_icon: IconStyle,
    /// The mark of the open list's chosen row.
    pub item_check: IconStyle,
    /// The bar at the start of the open list's selected row.
    pub selection_indicator: PartStyle,
}

impl ComboBoxWidget {
    /// A combo box of these rule sets and metrics; its list, the list's rows
    /// and their text state nothing.
    pub(crate) fn new(
        origin: WidgetOrigin,
        field: PartRules,
        label: TextRules,
        chevron: IconRules,
        arrow_area_width: Option<f32>,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            arrow_area_width,
            text_end_room: None,
            edit_arrow_inset: None,
            arrow_inset: None,
            edit_height: None,
            disabled_opacity,
            row_padding: None,
            first_row_padding: None,
            item_icon_text_gap: None,
            item_icon_room: None,
            max_rows: None,
            swatch: None,
            list_exit_transition: None,
            list_unroll: None,
            list_exit_unroll: None,
            list_enter_reaches_parent: None,
            edit_list_as_plain: None,
            edit_focus: None,
            edit_arrow_focus: None,
            interaction: None,
            chevron_shape: None,
            item_check_placement: None,
            field,
            edit_field: unstated_part(),
            label,
            list: unstated_part(),
            item: unstated_part(),
            item_label: unstated_text(),
            chevron,
            edit_chevron: unstated_icon(),
            placeholder: unstated_text(),
            arrow_button: unstated_part(),
            edit_arrow_button: unstated_part(),
            item_icon: unstated_icon(),
            item_check: unstated_icon(),
            selection_indicator: unstated_part(),
            edit_height_from_line: None,
        }
    }

    /// The editable field's height, in logical pixels, for a field whose
    /// content is `content` high: the taller of its label's text line and
    /// the icon its item shows beside the label, if any (kde-more.md K314:
    /// KDE's combo box grows with the icon as with the font; the icon's size
    /// is the application's, KDE's default the small icon size, 16). It is
    /// [`edit_height`](Self::edit_height) where the content is the label's
    /// line alone. `None` where the preset does not derive the height from
    /// the line: the caller then uses [`edit_height`](Self::edit_height).
    /// Under kde-breeze the larger of 32 and the content plus 14: 36 with a
    /// 22 px icon at 9 to 12 pt. A `content` that is not a number gives the
    /// least height, 32 under kde-breeze.
    #[must_use]
    pub fn edit_height_for(&self, content: f32) -> Option<f32> {
        self.edit_height_from_line
            .map(|[least, room]| least.max(content + room))
    }

    /// The plain combo box's height, in logical pixels, its field's margin
    /// included, for a field whose content is `content` high: the taller of
    /// its label's text line and the icon its item shows beside the label,
    /// if any (kde-more.md K314). The field of [`field`](Self::field) for
    /// `query` is its stroke's top and bottom widths, its padding above and
    /// below and the content, or its least height where that is more, and
    /// its margin stands round it. Under kde-breeze 32 at 10 pt and below,
    /// 36 with a 22 px icon at 9 to 12 pt; a 16 px icon, KDE's default,
    /// changes nothing. A `content` that is not a number gives the field's
    /// least height with its margin, or not a number where the field states
    /// no least height.
    #[must_use]
    pub fn height_for(&self, query: impl Into<StyleQuery>, content: f32) -> f32 {
        let field = self.field(query);
        let (top, bottom) = match &field.stroke {
            Stroke::None => (0.0, 0.0),
            Stroke::Uniform { width, .. } => (*width, *width),
            Stroke::Complex(sides) => (sides.top.width, sides.bottom.width),
        };
        let drawn = top + field.padding.top + content + field.padding.bottom + bottom;
        let frame = field.min_size[1].map_or(drawn, |least| drawn.max(least));
        field.margin.top + frame + field.margin.bottom
    }

    /// A combo box that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            None,
            None,
        )
    }

    /// Whether the combo box is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The field's style for `query`. Its least height (`min_size[1]`) is the
    /// least of the frame; the frame grows past it with its content, the
    /// taller of the label's text line and the item's icon, as
    /// [`height_for`](Self::height_for) gives it. An editable combo box's
    /// corners are [`edit_field`](Self::edit_field)'s where that states them.
    #[must_use]
    pub fn field(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.field.eval(&query.into())
    }

    /// The corners of an editable combo box's field, asked as
    /// [`field`](Self::field) is: its `corners` alone are read. Where it
    /// states none, as where no source states others, an editable combo box
    /// has the corners of [`field`](Self::field) (macOS's `NSComboBox`, whose
    /// corners are not its pop-up button's in every control size, fits.md C8).
    #[must_use]
    pub fn edit_field(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.edit_field.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The open list's style for `query`: its fill, line, corners and
    /// shadows. Its padding counts from the line's inner edge; a negative
    /// padding lets the rows reach over the line. Its margin is its room
    /// round the field it opens from: the list is as wide as the field less
    /// the side margins, so a negative one makes it wider, and its top margin
    /// is its distance below the field. Which field an editable combo box's
    /// list counts from is [`edit_list_as_plain`](Self::edit_list_as_plain)'s.
    /// Its greatest height, `max_size[1]`, holds the padding too: longer rows
    /// scroll in it, its padding staying where it is, and where
    /// [`max_rows`](Self::max_rows) is stated too the lower of the two holds.
    #[must_use]
    pub fn list(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.list.eval(&query.into())
    }

    /// A row of the open list's style for `query`, as a menu's item: its
    /// fill, line and corners in each state, the pointer's row queried with
    /// `HOVER`, the current row, which the keyboard moves, with `SELECTED`.
    /// A text list draws one highlighted row, the current one, which the
    /// pointer moves; the pointer's row that a key left is not drawn. Not a
    /// colour combo box's rows where [`swatch`](Self::swatch) is stated.
    /// Its padding is [`row_padding`](Self::row_padding), with no margin;
    /// where that is `None`, the margin and the padding stated here. Where it
    /// states nothing, as where no source states it, a row looks as the list's own
    /// row, [`ListWidget::row`](crate::ListWidget::row) and
    /// [`ListWidget::highlight`](crate::ListWidget::highlight). A row's icon,
    /// before its text, is [`item_icon`](Self::item_icon).
    #[must_use]
    pub fn item(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.item.eval(&query.into())
    }

    /// The text style for `query` of a row of the open list, queried as
    /// [`item`](Self::item) is; not a colour combo box's rows where
    /// [`swatch`](Self::swatch) is stated. Where it states nothing, as where
    /// no source states it, a row's text is the toolkit's own, which a
    /// connector reports as unmapped, not the list's
    /// [`ListWidget::item_label`](crate::ListWidget::item_label).
    #[must_use]
    pub fn item_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.item_label.eval(&query.into())
    }

    /// The style for `query` of the leading icon of a row of the open list,
    /// asked with the row's flags; its box starts at the row's padding. Each
    /// property it does not state is that of the list's
    /// [`ListWidget::item_icon`](crate::ListWidget::item_icon) at the same
    /// flags, the size [`ListWidget::icon_size`](crate::ListWidget::icon_size).
    /// Where neither states a colour, an icon painted in one colour takes the
    /// row's text colour.
    #[must_use]
    pub fn item_icon(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.item_icon.eval(&query.into())
    }

    /// The style for `query` of the mark of the open list's chosen row, the
    /// row whose choice the field shows, whichever row the pointer or the
    /// keys are on: its size, its colour and its stroke width, its shape
    /// [`Marks::check`](crate::Marks::check), its place
    /// [`item_check_placement`](Self::item_check_placement). It is asked with the
    /// row's flags. Where it states no colour the mark has the row's text
    /// colour; where it states no size or no stroke width, those are the
    /// check box's mark's
    /// ([`CheckboxWidget::checkmark`](crate::CheckboxWidget::checkmark)).
    /// Whether the chosen row has a fill of its own too is
    /// [`item`](Self::item)'s to state.
    #[must_use]
    pub fn item_check(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.item_check.eval(&query.into())
    }

    /// The style for `query` of the bar at the start of the open list's
    /// selected row, asked with the row's flags and drawn over the
    /// [`item`](Self::item)'s fill: its colour is the `fill`, its size the
    /// `min_size`, its `margin` its distance from the row's edges, centred in
    /// the row's height where the margin states none above and below. A row
    /// whose indicator states no fill has no bar.
    #[must_use]
    pub fn selection_indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.selection_indicator.eval(&query.into())
    }

    /// The style for `query` of the box behind the chevron, asked with the
    /// chevron's flags: its fill, line and corners, its size the `min_size`,
    /// which the `max_size` equals, centred in the field's height. The
    /// arrow's column, whose width the label leaves free, stays
    /// [`arrow_area_width`](Self::arrow_area_width)'s whatever the box's own:
    /// the box is centred in what its `margin` at the two sides leaves of the
    /// column. The chevron stands in the middle of the box, or of the column
    /// where the box states neither a size, a fill nor a line; the field then
    /// shows behind it. An editable combo box has the same box behind its
    /// arrow (macOS's button, macos-rows.md MAC-RTL-2.4) where
    /// [`edit_arrow_button`](Self::edit_arrow_button) states nothing.
    #[must_use]
    pub fn arrow_button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.arrow_button.eval(&query.into())
    }

    /// The style for `query` of the box behind the chevron of an editable
    /// combo box, in place of [`arrow_button`](Self::arrow_button): its fill,
    /// line and corners, and its `margin`, its distance from the field's
    /// edges, the field's line within it. It stands at the trailing edge, as
    /// wide as its `min_size` states, which the `max_size` equals, and as
    /// high as the field less the margin above and below, or as the
    /// `min_size` states, in the middle of that. The chevron stays in the
    /// middle of the arrow's column. It is asked as
    /// [`edit_chevron`](Self::edit_chevron) is: `HOVER` and `PRESSED` with
    /// the pointer on that column alone, `FOCUSED` while the text has the
    /// focus; and with `OPEN` while the list is open. Where it states
    /// nothing, as where no source states it, an editable combo box has the
    /// plain one's box.
    #[must_use]
    pub fn edit_arrow_button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.edit_arrow_button.eval(&query.into())
    }

    /// The chevron's style for `query`.
    #[must_use]
    pub fn chevron(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.chevron.eval(&query.into())
    }

    /// The chevron's style for `query` in an editable combo box, the arrow at
    /// the end of its text field: `HOVER` with the pointer on the arrow's
    /// column, not elsewhere on the field. Where it states no colour, the
    /// arrow has the field's text colour, or that of the toolkit's other
    /// combo boxes' arrow.
    #[must_use]
    pub fn edit_chevron(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.edit_chevron.eval(&query.into())
    }

    /// The text style for `query` of the text a plain combo box shows while
    /// nothing is chosen; it states nothing where no source states it (the
    /// toolkit's own). The hint of an editable one is its text field's,
    /// [`input.placeholder`](crate::widgets::InputWidget::placeholder):
    /// GNOME's plain box shows its text in full ink, which in a field would
    /// look like a typed one (gnome-rows.md GN-92.14).
    #[must_use]
    pub fn placeholder(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.placeholder.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ComboBoxParts {
        let query = query.into();
        ComboBoxParts {
            field: self.field.eval(&query),
            edit_field: self.edit_field.eval(&query),
            label: self.label.eval(&query),
            list: self.list.eval(&query),
            item: self.item.eval(&query),
            item_label: self.item_label.eval(&query),
            chevron: self.chevron.eval(&query),
            edit_chevron: self.edit_chevron.eval(&query),
            placeholder: self.placeholder.eval(&query),
            arrow_button: self.arrow_button.eval(&query),
            edit_arrow_button: self.edit_arrow_button.eval(&query),
            item_icon: self.item_icon.eval(&query),
            item_check: self.item_check.eval(&query),
            selection_indicator: self.selection_indicator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `combo_box.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("combo_box.field", self.field.dead_rules()),
            ("combo_box.edit_field", self.edit_field.dead_rules()),
            ("combo_box.label", self.label.dead_rules()),
            ("combo_box.list", self.list.dead_rules()),
            ("combo_box.item", self.item.dead_rules()),
            ("combo_box.item_label", self.item_label.dead_rules()),
            ("combo_box.chevron", self.chevron.dead_rules()),
            ("combo_box.edit_chevron", self.edit_chevron.dead_rules()),
            ("combo_box.placeholder", self.placeholder.dead_rules()),
            ("combo_box.arrow_button", self.arrow_button.dead_rules()),
            (
                "combo_box.edit_arrow_button",
                self.edit_arrow_button.dead_rules(),
            ),
            ("combo_box.item_icon", self.item_icon.dead_rules()),
            ("combo_box.item_check", self.item_check.dead_rules()),
            (
                "combo_box.selection_indicator",
                self.selection_indicator.dead_rules(),
            ),
        ]
    }
}
