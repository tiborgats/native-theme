//! egui widgets drawn from a native theme, for applications themed with
//! [`native-theme-egui`](native_theme_egui).
//!
//! Target: **egui 0.38.0**. In this crate's documentation and comments, an egui-family line
//! cited without a version, written before 0.7.2, is egui 0.36.2's. An egui-family line cited
//! without a version, written from 0.7.2 to 0.8.1, is egui 0.37.0's.
//!
//! A companion widget crate for the connector. The connector themes egui's own
//! widgets through egui's `Style`; this crate draws what no `Style` can produce,
//! because egui draws it from a hardcoded value or not at all:
//!
//! * [`button::Button`]: egui's button in the theme's look of each state, on or
//!   off; egui paints a selected button in its selection colours in every state
//!   and one look for a press and a focus.
//! * [`switch::Switch`]: a switch; egui has no switch or toggle widget.
//! * [`slider::Slider`]: a slider whose knob has its own colour and the outline the
//!   theme states at rest, hovered and focused; egui paints the resting knob in the
//!   rail's and strokes it in the colour that letters its value; with the
//!   theme's tick marks where asked for, which egui does not draw.
//! * [`slider::RangeSlider`]: the same slider with two knobs, each a focus stop
//!   of its own, the fill between them.
//! * [`spinner::Spinner`]: the icon theme's busy icon, turned, where the theme's spinner is
//!   one, the theme's growing arc or its wheel of spokes where it is that; else the icon set's
//!   animated indicator where it has one, else
//!   an arc at the theme's stroke width, which `egui::Spinner` hardcodes.
//! * [`segmented_control::SegmentedControl`]: a segmented control; egui has none.
//! * [`links::link`] and [`links::hyperlink`]: egui's links in their hover,
//!   pressed, disabled and visited colours, the per-call colours the connector's
//!   mapping names for them, written once; [`links::text_link`], a link inside a
//!   text that is no Tab stop, in the same colours.
//! * [`combo_box::ComboBox`]: egui's drop-down at the height the theme states,
//!   which egui's square arrow box can exceed, with the open chevron the
//!   platforms draw where egui draws a filled triangle.
//! * [`dialog::Dialog`] and [`dialog::buttons`]: a dialog with a title, a close button, a body
//!   that scrolls and a button row, which comes in and leaves as the theme says; egui's `Modal`
//!   is one area that fades in and is gone at once.
//! * [`radio_button::RadioButton`]: egui's radio button whose dot grows and
//!   fades in as the theme states; egui's changes at once.
//! * [`check_box::CheckBox`]: egui's check box with the theme's check and
//!   half-checked marks; egui draws its own from fixed points.
//! * [`marks::shape`]: the theme's marks and arrows as egui shapes, which the
//!   check box, the drop-down and the expander draw, and which a stock
//!   `egui::ComboBox` or `egui::CollapsingHeader` takes through its `icon`.
//! * [`progress_bar::ProgressBar`]: egui's progress bar with the outline the
//!   theme states; egui draws none. Its busy form ([`progress_bar::ProgressBar::busy`])
//!   moves the theme's stripes over the whole bar, or its fill along it, where egui pulses its
//!   fill.
//! * [`popover::show`]: an egui popup with the theme's arrow pointing at its anchor; egui's has
//!   none.
//! * [`expander::Expander`]: an expander whose arrow side, arrow gap, body indent
//!   and frame are the theme's; egui's `CollapsingHeader` ties the arrow, the
//!   title and the body to one indent, leads with its arrow and frames the header
//!   alone.
//! * [`menu::Item`], [`menu::SubMenu`], [`menu::BarTitle`], [`menu::separator`] and
//!   [`menu::section`]: a menu's rows in the theme's look of each state, with the theme's two
//!   paddings, check column, submenu arrow, delay and place; egui pads a menu entry alike on
//!   both sides and draws a menu-bar title from the pointer alone.
//! * [`group_box::group_box`]: a frame round related controls in the theme's group box, its title
//!   inside it where the theme lays it; egui's `Ui::group` is a frame with no title.
//! * [`sidebar::Sidebar`]: a side bar's rows in the theme's look of each state, one Tab stop;
//!   egui's `selectable_label` is a button as wide as its text.
//! * [`list::CheckRow`]: a list's row with a check box before its text, at the theme's place
//!   and in the check box's look, a click on the box toggling it alone; egui has no such row.
//! * [`views::Presses`]: presses paired into double clicks as KDE's views pair them, which the
//!   side bar and the table tell theirs by, for an application's own view; egui counts a
//!   double click from the first click's release and its distance as a straight line, of any
//!   button.
//! * [`spin_box::SpinBox`]: a number in the theme's field with an arrow up and one down; egui's
//!   `DragValue` is a number dragged in a button.
//! * [`line_field::LineField`]: a line of text in the theme's field, all of it selected where Tab
//!   brings the focus in as the theme states; egui's `TextEdit` puts its caret at the end.
//! * [`tab::label_on_row`]: a tab's label with its baseline on the pixel row the theme's
//!   `tab.label` stands on; egui centres a button's text line, not the font's ascent and
//!   descent. [`tab::least_width`]: a text-only tab's least width, its label's natural width as
//!   Qt sizes it in the tab's padding; egui's `Button` reads no least width from the style.
//!   [`tab::label`]: its label at that natural width, where egui lays some texts a fraction of a
//!   pixel wider. [`tab::separators`] and [`tab::bar_line`]: the lines between a row's tabs and
//!   the one under the bar, open under the selected tab; egui has no row of tabs.
//! * `table::Table` (feature `tables`): egui_extras' table in the list's frame, with the
//!   theme's titles, sort arrow, stripes and row highlights; egui_extras paints its rows'
//!   fills in one look and its header in none of its states.
//! * `list::List` (feature `tables`): a list view, a `table::Table` of one column with a
//!   `QListWidget`'s keys and selection; egui has no list view that keeps a current row.
//! * `date_picker::DatePickerButton` (feature `datepicker`): a date on a button that opens the
//!   theme's calendar; egui_extras' date picker writes its sizes, its names and the mark on
//!   today in itself.
//!
//! Add it beside the connector and install the connector's atlas as its crate
//! documentation shows ([`to_theme`](native_theme_egui::to_theme), then
//! [`ThemeAtlas::install`](native_theme_egui::ThemeAtlas::install)); the
//! connector is re-exported as [`connector`], so its `egui` is
//! `native_theme_egui_widgets::connector::egui`.
//!
//! Everything it draws is driven by the `ResolvedTheme` of the atlas the
//! connector installed ([`ThemeAtlas::from_ctx`](native_theme_egui::ThemeAtlas::from_ctx)),
//! in the colour scheme egui is drawing: each value where the theme states it,
//! and egui's own where it does not (see the README's *What each widget reads*
//! section). It contains no colour, no radius, and no metric of its own.
//! **With no atlas installed, every widget renders as egui's own
//! counterpart** — [`button::Button`] as `egui::Button`, [`switch::Switch`] as `egui::Checkbox`,
//! [`slider::Slider`] as `egui::Slider`, [`slider::RangeSlider`] as
//! `egui::RangeSlider`, [`spinner::Spinner`] as
//! `egui::Spinner`, [`segmented_control::SegmentedControl`] as unscoped
//! buttons, the [`links`] functions as egui's `Link` and `Hyperlink` ([`links::text_link`] as a
//! `Link` that senses clicks alone),
//! [`combo_box::ComboBox`] as `egui::ComboBox`, [`radio_button::RadioButton`]
//! as `egui::RadioButton`, [`check_box::CheckBox`] as `egui::Checkbox`,
//! [`progress_bar::ProgressBar`] as `egui::ProgressBar`, [`dialog::Dialog`] as `egui::Modal`
//! with its title and buttons as egui's own,
//! [`expander::Expander`] as `egui::CollapsingHeader`, [`group_box::group_box`] as `Ui::group`
//! with its title as a label, [`spin_box::SpinBox`] as `egui::DragValue`,
//! [`line_field::LineField`] as `egui::TextEdit::singleline`, the
//! [`sidebar::Sidebar`]'s rows as selectable `egui::Button`s, [`list::CheckRow`] as an
//! `egui::Checkbox` labelled by its text, the [`menu`] rows as
//! egui's own
//! `Button`, `Checkbox`, `RadioButton`, `SubMenuButton`, `MenuButton` and `Ui::separator`.
//!
//! ```rust,no_run
//! use native_theme_egui_widgets::connector::egui;
//! use native_theme_egui_widgets::switch::Switch;
//!
//! fn settings(ui: &mut egui::Ui, wifi_on: &mut bool) {
//!     ui.add(Switch::new(wifi_on).label("Wi-Fi"));
//! }
//! ```
//!
//! Every widget but the drop-down, the expander and the dialog is an
//! [`egui::Widget`](native_theme_egui::egui::Widget) added with `ui.add(..)`, so
//! `ui.add_sized` and `ui.add_enabled` take them too. Those three
//! take their contents as a closure and, as egui's own, are shown with
//! [`combo_box::ComboBox::show_ui`], [`expander::Expander::show`] and [`dialog::Dialog::show`]; the links
//! are functions returning an `egui::Widget`. No extension trait on `egui::Ui`
//! is provided: `Ui::button` and its siblings are inherent methods, which Rust
//! resolves before a trait's, so a trait method of the same name would be
//! silently ignored at every call site.
//!
//! # Spec citations
//!
//! A `spec §N` in these docs cites section N of the 0.8.0 design specification,
//! [`docs/archive/v0.8.0-spec.md`](https://github.com/tiborgats/native-theme/blob/main/docs/archive/v0.8.0-spec.md)
//! in the repository, which the published crate does not include; its section 10 holds the
//! connector rules (`spec §10, rule 0` and the others). The crate's own design, its tiers
//! among it, is
//! [`docs/archive/todo_egui-widgets-spec.md`](https://github.com/tiborgats/native-theme/blob/main/docs/archive/todo_egui-widgets-spec.md).
//! A citation of another document, such as `docs/platform-facts.md`, names it.
//!
//! # Tiers
//!
//! Each widget's documentation names its tier — what this crate owns, and so
//! re-audits every egui release: **W** (wrapped: one egui widget in a role
//! scope), **C** (composed: several egui widgets arranged into one API) or
//! **P** (painted: allocated, sensed and painted here, admitted only with the
//! upstream line that makes a cheaper tier insufficient).
//!
//! # Disabled
//!
//! A widget built with `.enabled(false)`, or added to a disabled `Ui`, opens
//! its role's `Disabled` scope and calls `Ui::disable` inside it: egui's own
//! disabled semantics (no click or drag, no focus, `enabled: false` for
//! assistive technology), the platform's disabled colours, and egui's fade
//! by the scope's `disabled_alpha`, the role's `disabled_opacity`. A platform
//! dims by one of the two, and its data makes the other an identity
//! (`docs/platform-facts.md` §2.1.6): 1.0 on KDE and Windows, no disabled
//! colours of its own on GNOME. Under `ui.add_enabled(false, w)` the fade is
//! the calling `Ui`'s, which egui applied before the widget's scope opened.
//!
//! Where a theme does both, each part is dimmed exactly once: a part the theme gives another
//! colour while disabled than enabled and at rest is in that colour with no fade over it, every
//! other part takes the fade, and where the widget is faded as one, those parts as one group.
//!
//! A [`switch::Switch`], [`radio_button::RadioButton`], [`slider::Slider`] or
//! [`slider::RangeSlider`] built with `.enabled(false)` or added to a disabled `Ui` is faded as one
//! widget over its backdrop, the window's `colors.window.background` unless
//! `.backdrop(..)` names another ([`fade::fade_as_one`]): its thumb or dot
//! keeps its colour on the track or circle, a knob its own over the backdrop,
//! and the whole fades, as libadwaita's `filter: Opacity(..)` does, where
//! egui's per-shape fade would show the thumb through the faded track. Under
//! a disabled `Ui` the fade is that `Ui`'s `disabled_alpha`, the one level of
//! fade egui gave the painter taken back; a `Ui` disabled twice, or restyled
//! after it was disabled, keeps the rest. A
//! [`segmented_control::SegmentedControl`] (which has no `.enabled(..)`) added
//! to a disabled `Ui` is faded as one widget the same way, over its backdrop,
//! but by its own `segmented_control.disabled_opacity`, the `Ui`'s fade taken
//! back. A disabled checked radio button opens the connector's
//! `SelectedDisabled` scope: where the theme states no disabled fill for the
//! checked circle (`radio.indicator`), it is its checked self, the checked fill
//! and its dot, faded.
//!
//! A disabled item row, a [`menu::Item`], a [`list::CheckRow`], a table's or a list's, a side
//! bar's or a drop-down's, is dimmed exactly once, part by part: where the theme gives the
//! disabled label another colour than the resting one's, the label is that colour with no fade
//! over it, and so an icon the theme dims itself; every other part takes the fade, and the label
//! too where the theme gives it the resting colour, in a disabled view as in an enabled one. In a
//! table's or a list's cell the label is the text in that colour, and an image and a text in
//! another colour take the fade, in a disabled view the rows' fills and the grid's lines too.
//!
//! Where the fade dims a label, or an icon or an arrow in one colour, and an opaque fill of the
//! same part under it (a primary button's, a selected row's or tab's, a table header's), the two
//! fade as one over what lies under the part, as the platform fades the finished widget: the
//! label shows its colour over the fill, faded over that ground, not over the faded fill as egui
//! fades it. Where nothing is dimmed by an opacity and the label takes the theme's disabled text
//! (`colors.disabled_text`), an arrow beside it that no rule for `DISABLED` colours takes the
//! label's colour.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::indexing_slicing)]
#![deny(clippy::panic)]
#![deny(clippy::unreachable)]
#![deny(clippy::todo)]
#![deny(clippy::unimplemented)]

pub mod button;
pub mod check_box;
pub mod combo_box;
#[cfg(feature = "datepicker")]
pub mod date_picker;
pub mod dialog; // Tier C: `Dialog`, `buttons`
pub mod expander;
pub mod fade;
pub mod group_box; // Tier C: `group_box`
pub mod line_field; // Tier W: `LineField`
pub mod links; // Tier W: `link`, `hyperlink`, `text_link`
pub mod list; // Tier P: `CheckRow`; Tier C: `List`
pub mod marks;
pub mod menu;
pub mod parts;
pub mod popover; // Tier W: `show`
pub mod progress_bar;
pub mod radio_button;
pub mod segmented_control;
pub mod sidebar; // Tier P: `Sidebar`, `SidebarItem`
pub mod slider;
pub mod spin_box; // Tier C: `SpinBox`
pub mod spinner;
pub mod switch;
pub mod tab; // Tier W: `label_on_row`, `least_width`, `label`, `separators`, `bar_line`, `drawn_box`
#[cfg(feature = "tables")]
pub mod table;
pub mod views;

mod contained;
mod drawn_box;
mod field;
mod focus_line;
mod highlight;
mod indicator;
mod keyboard;
mod keys;
mod layers;
mod look;
mod motion;
mod part_boxes;
mod part_rings;
mod popups;
mod reads;
mod row_walk;
mod scope;
mod small_parts;
mod text;

#[cfg(feature = "datepicker")]
pub use jiff;
pub use native_theme_egui as connector;
#[doc(hidden)]
pub use scope::row_room;

/// The fills the crate's widgets read of the theme `r` that egui cannot paint, each a
/// [`Note::Unmapped`](connector::Note::Unmapped) at its home, the channel the atlas reports its
/// own on ([`ThemeAtlas::notes`](connector::ThemeAtlas::notes)): a fill the theme states as
/// layers that are all gradients, which have no single colour for egui to paint
/// (docs/archive/v0.8.0-spec.md §10, rule 4). A [`radio_button::RadioButton`]'s are the atlas's,
/// its scope's cell holding them. The [`switch::Switch`], [`slider::Slider`], [`segmented_control::SegmentedControl`], the [`expander::Expander`]'s
/// frame, the links ([`links::link`], [`links::hyperlink`], [`links::text_link`]) and the
/// drop-down's rows
/// ([`combo_box::row`]) draw egui's own there, as where
/// the theme states no fill (rule 0); a
/// switch whose fill at `switch.track(NONE)`, `switch.track(CHECKED)` or
/// `switch.thumb(CHECKED)` is one is egui's own `Checkbox`. The segmented control's
/// `segmented_control.segment(NONE).corners` is noted too where the theme states them in a form
/// egui cannot draw as one radius, each segment then rounding only the corners it shares with
/// the outline. A mark (`marks.check`, `marks.mixed`, `marks.arrow`, `menu.check_shape`,
/// `menu.submenu_arrow_shape`) is noted where
/// [`marks::shape`] does not draw it as stated: a shape this version does not know, which the
/// widgets draw egui's own in place of, and a line of fewer than two points or a value that is
/// not finite, left out ([`marks::shape`]). The busy [`progress_bar::ProgressBar`] notes
/// `progress_bar.fill(INDETERMINATE).fill` stated as gradients alone, where it draws egui's own
/// bar (a period of 0 is the theme's own still stripes, not noted), and a
/// `progress_bar.indeterminate_motion` with no period or no curve to move by, where it is the bar
/// without one; a [`spinner::Spinner`] whose kind the theme states a `spinner.period_ms` of 0, where it
/// stands still, a `spinner.spokes` that is no wheel under that kind and a `spinner.arc_motion`
/// with no period. A [`popover::show`] notes `popover.arrow.fill` stated as gradients alone, where
/// it draws no arrow; a [`dialog::Dialog`] that is to grow in a `dialog.entrance_scale` that is no
/// size above 0, where it fades alone. A part's
/// `transition`, one of its `fades`, or a focus line's `transition`, whose timing draws no curve is noted, and a part's
/// `fades` that name a property other than its fill and line: there the look changes at once. A
/// `group_box.title_align` this version does not know is noted: [`group_box::group_box`] then
/// lays the title at the leading side. A [`sidebar::Sidebar`]'s row fill of gradients alone is
/// noted, the row then unfilled, and a length of its rows stated as no finite length, where its
/// rows are egui's own selectable buttons. A side of `toolbar.button(NONE).margin` stated as no
/// length egui's whole-point margin holds is noted: a tool button ([`button::ButtonKind::Tool`],
/// [`button::in_tool_margin`]) then has no margin; a `toolbar.image_button_width` that is no
/// finite length is noted too, an image alone then in its padding. Empty where every
/// value they read is mapped. The switch's state glyphs are
/// [`switch::Switch::glyphs_unmapped`]'s.
#[must_use]
pub fn fills_unmapped(r: &connector::native_theme::ResolvedTheme) -> Vec<connector::Note> {
    let mut unmapped = Vec::new();
    switch::Look::noted(r, &mut unmapped);
    slider::Look::noted(r, &mut unmapped);
    links::Look::noted(r, &mut unmapped);
    segmented_control::Look::noted(r, &mut unmapped);
    expander::noted(r, &mut unmapped);
    button::Look::noted(r, &mut unmapped);
    marks::noted(r, &mut unmapped);
    combo_box::noted(r, &mut unmapped);
    menu::noted(r, &mut unmapped);
    progress_bar::noted(r, &mut unmapped);
    spinner::noted(r, &mut unmapped);
    motion::noted(r, &mut unmapped);
    group_box::noted(r, &mut unmapped);
    spin_box::noted(r, &mut unmapped);
    sidebar::noted(r, &mut unmapped);
    popover::noted(r, &mut unmapped);
    focus_line::noted(r, &mut unmapped);
    dialog::noted(r, &mut unmapped);
    small_parts::noted(r, &mut unmapped);
    #[cfg(feature = "datepicker")]
    date_picker::noted(r, &mut unmapped);
    unmapped
}

#[cfg(test)]
mod tests;

/// The README's code blocks, compiled as doctests so they cannot drift from the API.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
