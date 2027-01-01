//! [`DropDown`]: the platform's drop-down, a combo box that is a button,
//! with its own list (spec I8). The list ([`ListOverlay`]) is shared with
//! [`super::ComboBox`].

use std::cell::Cell;
use std::time::Duration;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::text::{self, paragraph};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, Scrollable as Scrolled};
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, alignment, keyboard, mouse, overlay, svg, touch, window,
};
use native_theme::{
    ColorSwatch, Direction, Edges, IconStated, MenuWidget, PartStated, PartStyle, ResolvedTheme,
    TextStated, TextStyle, WidgetState,
};

use self::chosen::CheckLook;
use self::icons::{IconLook, RowIcons};
use super::appear::{Appear, Comings, overlay_index, unroll};
use super::baseline::{Baseline, line_top};
use super::button::Icon;
use super::linger::{Linger, Lingers};
use super::mark::{MarkPaint, Turn, Written};
use super::paint_margin::PaintMargin;
use super::row::{Label, RowLook, RowMoves, inside, menu_row_height, off_the_line, paint_row};
use super::scroll::{Scroll, ScrollLook, scroll_look, scroll_with};
use super::text_field::{field_rings, state_mut, state_of};
use crate::fade::{FlagRuns, PartFade, PartFades, PartMoves, ShownPart};
use crate::focus_ring::{Focus, LastKey, RingLook, rings_stay};
use crate::mapping::{padded_as, padding_inside, padding_with_sides};
use crate::opacity::{ink, with_opacity};
use crate::paint::bar::Bar;
use crate::paint::{Look, paint_part, rounded_or};
use crate::toolkit::styles::{composite_over, faded_as_one};
use crate::{Mapped, RingHomes, text_color_of, to_color};

mod area;
pub(crate) mod bounding;
mod chosen;
pub(crate) mod edit;
mod icons;
#[cfg(test)]
mod panel_tests;
pub(crate) mod rule;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod winui;

use area::{ArrowButton, EndButton};
use edit::Edit;
use rule::{Act, Open, Rule};
use winui::OnClosed;

/// What the field draws in one state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FieldLook {
    /// `combo_box.field(q)`: fill, line, corners, shadows.
    pub(crate) field: Look,
    /// `combo_box.label(q).color`, where stated.
    pub(crate) label: Option<Color>,
    /// `combo_box.placeholder(q).color` (kde-breeze #707d8a, in a disabled
    /// field #c2c8ce light, #42464a dark, K820, K896), else
    /// `input.placeholder`'s, `NONE`'s and in a disabled field `DISABLED`'s;
    /// where stated.
    pub(crate) placeholder: Option<Color>,
    /// `combo_box.chevron(q)`'s colour and opacity, where stated.
    pub(crate) arrow: MarkPaint,
    /// `combo_box.arrow_button(q)`, the box behind the arrow, where stated.
    arrow_button: Option<ArrowButton>,
}

impl FieldLook {
    /// This look, a disabled field's, faded by `opacity` as one over
    /// `backdrop`, each part where it is drawn as at `rest`: another look
    /// is the one the theme states for the disabled part, which no opacity
    /// dims, and a faded label or arrow on such a field is faded over it.
    fn dimmed_over(&self, rest: &Self, backdrop: Color, opacity: f32) -> Self {
        let under = (self.field.fill()).map_or(backdrop, |fill| composite_over(fill, backdrop));
        let ground = if self.field == rest.field {
            backdrop
        } else {
            under
        };
        let fade = |color: Color| faded_as_one(ground, under, color, opacity);
        let ink = |own: Option<Color>, rest: Option<Color>| {
            if own == rest { own.map(fade) } else { own }
        };
        Self {
            field: (self.field.clone()).dimmed_over(&rest.field, backdrop, opacity),
            label: ink(self.label, rest.label),
            placeholder: ink(self.placeholder, rest.placeholder),
            arrow: if self.arrow == rest.arrow {
                MarkPaint {
                    color: self.arrow.color.map(fade),
                    ..self.arrow
                }
            } else {
                self.arrow
            },
            arrow_button: (self.arrow_button.clone())
                .map(|button| button.dimmed(rest.arrow_button.as_ref(), backdrop, opacity)),
        }
    }
}

/// The pointer's part of a field's query, by index: at rest, hovered,
/// pressed.
const POINTER: [WidgetState; 3] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];
/// The focus's part of a field's query, by index: none, `FOCUSED`, and
/// `FOCUSED | FOCUS_VISIBLE` after a key.
const FOCUS: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// The focus's part of a query, one of [`FOCUS`]: none in a window without
/// the OS's focus.
pub(crate) fn focus_flags(focus: Focus) -> WidgetState {
    let [none, focused, by_key] = FOCUS;
    match (focus.field && focus.window, focus.by_key) {
        (false, _) => none,
        (true, false) => focused,
        (true, true) => by_key,
    }
}

/// What the editable box's arrow, or the box behind it, is in each of its
/// states.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EditStates<T> {
    /// By the combo box's focus ([`FOCUS`]), in each at rest, with the
    /// pointer on the arrow, pressed without it, which only a fade between
    /// two states asks for, and pressed.
    states: [[T; 4]; 3],
    disabled: T,
}

impl<T> EditStates<T> {
    /// What `make` gives in each state.
    fn of(make: impl Fn(WidgetState) -> Mapped<T>) -> Mapped<Self> {
        let by_pointer = |focus: WidgetState| -> Mapped<[T; 4]> {
            Ok([
                make(focus)?,
                make(focus | WidgetState::HOVER)?,
                make(focus | WidgetState::PRESSED)?,
                make(focus | WidgetState::HOVER | WidgetState::PRESSED)?,
            ])
        };
        let [none, focused, by_key] = FOCUS;
        Ok(Self {
            states: [by_pointer(none)?, by_pointer(focused)?, by_pointer(by_key)?],
            disabled: make(WidgetState::DISABLED)?,
        })
    }

    /// The one at `state`.
    pub(crate) fn at(&self, state: WidgetState) -> &T {
        if state.contains(WidgetState::DISABLED) {
            return &self.disabled;
        }
        let [none, focused, by_key] = &self.states;
        let [rest, hover, held, pressed] = if state.contains(WidgetState::FOCUS_VISIBLE) {
            by_key
        } else if state.contains(WidgetState::FOCUSED) {
            focused
        } else {
            none
        };
        match (
            state.contains(WidgetState::HOVER),
            state.contains(WidgetState::PRESSED),
        ) {
            (false, false) => rest,
            (true, false) => hover,
            (false, true) => held,
            (true, true) => pressed,
        }
    }
}

/// What the open list draws and how it lays out, read once.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ListLook {
    /// The panel: `combo_box.list(NONE)` where the theme states it, else
    /// the menu's panel, its line, its corners and its shadows each the
    /// popover's where the menu states none.
    pub(crate) panel: Look,
    /// The room between the panel's outer edge and its rows: the list's
    /// padding plus its line ([`padding_inside`]), the line's width on a
    /// side it leaves unstated.
    pub(crate) padding: Padding,
    /// A row at rest, the current one, and the current one pressed, with
    /// their text's colour.
    pub(crate) rows: [RowLook; 3],
    /// The chosen row in the states of `rows`, asked with `SELECTED`. `None`
    /// where it is drawn as another: in a menu's rows, and under
    /// `ComboBoxInteraction::QComboBox`, whose view selects the current row,
    /// so `SELECTED` is that one's.
    pub(crate) chosen: Option<[RowLook; 3]>,
    /// How a row changes its highlight; `None` at once.
    moves: Option<RowMoves>,
    /// The bar at the start of the chosen row, `combo_box.selection_indicator`
    /// with `SELECTED`, in the states of `rows`.
    pub(crate) bars: [Option<Bar>; 3],
    /// The room between a row's outer edge and its text.
    pub(crate) row_padding: Padding,
    /// The first row's: `combo_box.first_row_padding` where stated, else
    /// [`Self::row_padding`] (K982).
    pub(crate) first_row_padding: Padding,
    /// The height and the least height of a row: its item's at rest, with the
    /// margin above and below it.
    pub(crate) row_size: [Option<f32>; 2],
    /// The theme's text scale, above which a stated height grows.
    pub(crate) text_scale: f32,
    /// The rows' text size, where stated.
    pub(crate) text_size: Option<f32>,
    /// The rows' text line, where stated ([`crate::stated_line`]).
    pub(crate) text_line: Option<f32>,
    /// Where the rows' baseline lies, where stated.
    pub(crate) baseline: Option<Baseline>,
    /// Whether the list is as wide as the field: where the theme states
    /// `combo_box.list`.
    pub(crate) field_wide: bool,
    /// The list's room round the field, top, right, bottom, left:
    /// `combo_box.list(NONE)`'s margin on each side it states, 0 on the
    /// others and where the list is the menu's. The list spans the field
    /// less the side margins (a negative one widens it), below the field
    /// by the top margin, or above it by the bottom one.
    pub(crate) room: [f32; 4],
    /// A row's leading icon: `combo_box.item_icon`, its gap and room.
    pub(crate) icons: IconLook,
    /// The chosen row's mark, where the theme states its place.
    pub(crate) check: Option<CheckLook>,
    /// `combo_box.max_rows`, where stated and above 0.
    pub(crate) max_rows: Option<u32>,
    /// `combo_box.list(NONE).max_size`'s height, where stated: the most the
    /// list is high, its padding in it.
    max_height: Option<f32>,
    /// The radius of the panel's inside.
    pub(crate) inner_radius: f32,
    /// The width of the panel's line.
    pub(crate) line: f32,
    /// The scroll area's bars, in a view that holds the focus.
    pub(crate) scroll: ScrollLook,
    /// What the list comes and goes by.
    pub(crate) comings: Comings,
    /// `timings.menu_linger_ms`: how long the list of a drop-down that is no
    /// text field stays after a click took a row; none where unstated.
    linger: Option<Duration>,
    /// The context's direction is right to left: the rows' texts stand at
    /// the right.
    pub(crate) rtl: bool,
    /// `layout.popup_placement`: how the open list, a window of its own, is
    /// put on the device grid ([`crate::scale::on_window`]).
    pub(crate) popup_placement: Option<native_theme::PopupPlacement>,
}

/// What a [`DropDown`] or a [`super::ComboBox`] draws, read once from the
/// theme ([`drop_down_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DropDownLook {
    /// By closed or `OPEN`, the pointer ([`POINTER`]) and the focus
    /// ([`FOCUS`]).
    pub(crate) states: [[[FieldLook; 3]; 3]; 2],
    /// `DISABLED`.
    pub(crate) disabled: FieldLook,
    /// How the field's box changes its look; `None` at once.
    field_moves: Option<PartMoves>,
    /// The focus ring at `FOCUSED` and at `FOCUS_VISIBLE`.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// The room between the field's edge and its text.
    pub(crate) padding: Padding,
    /// The room round the drawn field inside the widget's box: a
    /// drop-down's [`field_margin`], as Breeze draws a plain `QComboBox`'s
    /// frame 1 inside its widget (kde-more.md K250, K254). An editable combo
    /// box's frame is its whole widget (K254): there it is the same where
    /// its list stands round the widget as a plain box's does
    /// (`combo_box.edit_list_as_plain`, K909) and only its list goes by it,
    /// else none.
    pub(crate) margin: Padding,
    /// `combo_box.field(NONE).min_size`.
    pub(crate) min: [Option<f32>; 2],
    /// `combo_box.arrow_area_width`, where stated and not negative.
    pub(crate) column: Option<f32>,
    /// `combo_box.text_end_room`, where stated: from the widest text to the
    /// trailing edge of a drop-down sized to its rows. [`DropDown::new`]
    /// reports one that is no such width.
    pub(crate) text_end_room: Option<f32>,
    /// `combo_box.edit_arrow_inset`, where stated and not negative: the
    /// editable box's arrow column's distance from its trailing edge.
    pub(crate) edit_inset: Option<f32>,
    /// `combo_box.arrow_inset`, where stated and not negative: a plain
    /// field's arrow column's distance from its trailing edge (K250: the
    /// arrow's centre 12 from the edge), and the field's trailing padding
    /// where stated, which the label's room then ends before the column.
    pub(crate) arrow_inset: Option<(f32, Option<f32>)>,
    /// `marks.arrow` written at `combo_box.chevron(NONE)`'s size and
    /// stroke, pointing down, a drop-down's own shape
    /// (`combo_box.chevron_shape`) where stated; `None` where either is unstated or cannot be
    /// written.
    pub(crate) arrow: Option<Written>,
    /// `combo_box.chevron(NONE).size`, where stated: the glyph's size where
    /// the mark is not written.
    pub(crate) arrow_size: Option<f32>,
    /// The label's text size, where stated.
    pub(crate) text_size: Option<f32>,
    /// The label's text line, where stated ([`crate::stated_line`]).
    pub(crate) text_line: Option<f32>,
    /// Where the label's baseline lies, where stated.
    pub(crate) baseline: Option<Baseline>,
    /// `typography.line_height_multiplier`.
    pub(crate) multiplier: f32,
    /// `typography.font_whole_pixels` where the theme measures as Qt does
    /// ([`bounding::whole_pixels`]): line boxes on whole pixels, as Qt's
    /// font metrics give them.
    pub(crate) whole_pixels: bool,
    /// Whether the theme measures text as Qt's `QFontMetrics` does
    /// ([`bounding::qt_metrics`]): only there the widest row is K251's
    /// bounding width.
    pub(crate) qt_metrics: bool,
    /// `combo_box.disabled_opacity` where below 1, and the window's colour
    /// it fades over.
    pub(crate) fade: Option<(f32, Option<Color>)>,
    /// The open list.
    pub(crate) list: ListLook,
    /// The editable box's arrow (`combo_box.edit_chevron`).
    pub(crate) edit_arrow: EditStates<MarkPaint>,
    /// That arrow's fades, where the theme states them.
    pub(crate) edit_fades: Option<FlagRuns<IconStated>>,
    /// The box behind the editable box's arrow at rest, with the pointer on
    /// the arrow and disabled.
    pub(crate) edit_button: [Option<ArrowButton>; 3],
    /// The box of its own the editable box's arrow has in place of that
    /// where the theme states one (`combo_box.edit_arrow_button`): the list
    /// closed and open ([`Self::edit_end_at`]).
    pub(crate) edit_end: [EditStates<Option<EndButton>>; 2],
    /// How that box goes from one state's fill and line to the next's.
    pub(crate) edit_end_moves: Option<PartMoves>,
    /// Whether the editable box's arrow is a part of its own, with a focus
    /// ring of its own (`combo_box.edit_arrow_focus` stated): its column is
    /// then the field's whole end, the arrow in its middle
    /// ([`Self::edit_column_in`]).
    pub(crate) edit_apart: bool,
    /// A colour's box in the field and in a row (`combo_box.swatch`) and
    /// the rows of a colour combo box's list, where the theme states it.
    pub(crate) swatch: Option<SwatchLook>,
    /// Whether the Enter that chose a row of the open list reaches the
    /// window too (`combo_box.list_enter_reaches_parent`): not where the
    /// theme leaves it unstated.
    pub(crate) enter_passes: bool,
    /// `combo_box.interaction` `QComboBox`: the keys of the box, closed and
    /// open, plain and editable, run as Qt's (K185); else it has those of
    /// [`Self::rule`], and without one binds none, as iced's `PickList` and
    /// its menu take no key.
    pub(crate) qt_keys: bool,
    /// The keys and presses of a `combo_box.interaction` that is not Qt's.
    pub(crate) rule: Option<Rule>,
    /// Whether the Tab key reaches the plain box (`button.takes_tab`).
    takes_tab: bool,
    /// The context's direction is right to left: the arrow stands at the
    /// left, the text at the right.
    pub(crate) rtl: bool,
}

/// `combo_box.swatch` and what it makes of a colour combo box's rows: the
/// list's own, an item view's ([`ColorSwatch::highlight_margin`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SwatchLook {
    pub(crate) swatch: ColorSwatch,
    /// `list.highlight(q)`, `highlight_margin` inside the row, and
    /// `list.item_label(q)`'s colour, by the current row or another and the
    /// pointer on the row ([`POINTER`], the pressed one under it too).
    pub(crate) rows: [[RowLook; 3]; 2],
    /// How a row changes its highlight; `None` at once.
    moves: Option<RowMoves>,
}

/// The states a list's row is asked in: [`ROW`]'s, and each of them of the
/// chosen row, a colour combo box's current one.
fn row_states() -> [WidgetState; 6] {
    let [rest, current, pressed] = ROW;
    let chosen = WidgetState::SELECTED;
    [
        rest,
        current,
        pressed,
        rest | chosen,
        current | chosen,
        pressed | chosen,
    ]
}

/// The row of `state` among `rows`, in [`ROW`]'s order.
fn row_in(rows: &[RowLook; 3], state: WidgetState) -> &RowLook {
    let [rest, current, pressed] = rows;
    if state.contains(WidgetState::PRESSED) {
        pressed
    } else if state.contains(WidgetState::HOVER) {
        current
    } else {
        rest
    }
}

impl SwatchLook {
    /// `combo_box.swatch` of `r` and its rows; `None` where the theme states
    /// none.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where a distance of it is no number or a size
    /// below 0, or where the theme states a row the painter cannot draw.
    fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let Some(swatch) = r.combo_box.swatch else {
            return Ok(None);
        };
        let finite = |edges: Edges| {
            [edges.top, edges.right, edges.bottom, edges.left]
                .iter()
                .all(|side| side.is_finite())
        };
        let sized = |value: f32| value.is_finite() && value >= 0.0;
        if !finite(swatch.field_inset)
            || !finite(swatch.highlight_margin)
            || !sized(swatch.row_inset)
            || !sized(swatch.radius)
            || !sized(swatch.text_inset)
        {
            return Err(crate::Unmapped("combo_box.swatch"));
        }
        let row = |flags: WidgetState| {
            let mut part = r.list.highlight(flags);
            part.margin = swatch.highlight_margin;
            part.stated |= PartStated::MARGIN_TOP
                | PartStated::MARGIN_RIGHT
                | PartStated::MARGIN_BOTTOM
                | PartStated::MARGIN_LEFT;
            RowLook::of(&part, "list.highlight", Some(&r.list.item_label(flags)))
        };
        let rows = |current: WidgetState| -> Mapped<[RowLook; 3]> {
            Ok([
                row(current)?,
                row(current | WidgetState::HOVER)?,
                row(current | WidgetState::HOVER | WidgetState::PRESSED)?,
            ])
        };
        let rows = [rows(WidgetState::NONE)?, rows(WidgetState::SELECTED)?];
        let moves = RowMoves::of(
            r,
            (
                "list.highlight(NONE).transition",
                "list.highlight(NONE).fades",
            ),
            &row_states(),
            |state| r.list.highlight(state),
            |state| Some(Self::row_of(&rows, state).clone()),
        );
        Ok(Some(Self {
            swatch,
            rows,
            moves,
        }))
    }

    /// The row of `state`, `SELECTED` the current one's, among `rows`.
    fn row_of(rows: &[[RowLook; 3]; 2], state: WidgetState) -> &RowLook {
        let [other, current] = rows;
        if state.contains(WidgetState::SELECTED) {
            row_in(current, state)
        } else {
            row_in(other, state)
        }
    }

    /// The room between a row's edge and its text, alone or over its box:
    /// from the row's left in both reading directions, as a `KColorCombo`
    /// draws it.
    fn text_padding(&self) -> Padding {
        Padding::new(self.swatch.row_inset + self.swatch.text_inset)
    }
}

/// What a colour combo box's options show: each one's colour, as a box, and
/// whether its text stands over the box. Empty for another combo box, whose
/// rows may have icons.
#[derive(Clone, Copy, Default)]
pub(crate) struct Swatches<'b> {
    pub(crate) colours: &'b [Option<Color>],
    pub(crate) texted: &'b [bool],
    /// The icons before the texts.
    icons: RowIcons<'b>,
}

impl Swatches<'_> {
    /// Option `index`'s colour.
    fn colour(&self, index: usize) -> Option<Color> {
        self.colours.get(index).copied().flatten()
    }

    /// Whether option `index`'s text is drawn: over its box, or in its
    /// place where it has no colour.
    fn is_texted(&self, index: usize) -> bool {
        self.colour(index).is_none() || self.texted.get(index).is_some_and(|texted| *texted)
    }

    /// Whether any option is shown as a colour.
    fn any(&self) -> bool {
        self.colours.iter().any(Option::is_some)
    }
}

/// The box a colour fills inside `room`, each side moved inward by
/// `inset` (a negative one outward).
pub(crate) fn swatch_box(room: Rectangle, inset: Edges) -> Rectangle {
    Rectangle {
        x: room.x + inset.left,
        y: room.y + inset.top,
        width: (room.width - inset.left - inset.right).max(0.0),
        height: (room.height - inset.top - inset.bottom).max(0.0),
    }
}

/// Fills `colour`'s box in `room`: inset by `inset`, its corners `radius`.
fn fill_swatch<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    room: Rectangle,
    inset: Edges,
    radius: f32,
    colour: Color,
) {
    renderer.fill_quad(
        renderer::Quad {
            bounds: swatch_box(room, inset),
            border: iced_core::Border {
                radius: radius.into(),
                ..iced_core::Border::default()
            },
            ..renderer::Quad::default()
        },
        ink(colour),
    );
}

/// A text style's size, where stated and drawable.
pub(crate) fn text_size(text: &TextStyle) -> Option<f32> {
    Some(text.size_px)
        .filter(|size| text.stated.contains(TextStated::SIZE_PX) && size.is_finite() && *size > 0.0)
}

/// `edges` as a padding.
fn padding_of(edges: Edges) -> Padding {
    Padding {
        top: edges.top,
        right: edges.right,
        bottom: edges.bottom,
        left: edges.left,
    }
}

/// Whether `look`'s `combo_box.text_end_room`, where stated, leaves the
/// widest text clear of the arrow: it must be finite and as wide as the
/// field's trailing padding and the arrow's column, or as the padding
/// alone where the column waits for the renderer's text size
/// ([`DropDownLook::column_of`]).
///
/// # Errors
///
/// [`crate::Unmapped`]`("combo_box.text_end_room")` where it is not.
fn room_after_text(look: &DropDownLook) -> Mapped<()> {
    let Some(room) = look.text_end_room else {
        return Ok(());
    };
    let trailing = if look.rtl {
        look.padding.left
    } else {
        look.padding.right
    };
    let after = match look.column_of(look.text_size) {
        Some(column) => trailing + column,
        None => trailing,
    };
    if room.is_finite() && room >= after {
        Ok(())
    } else {
        Err(crate::Unmapped("combo_box.text_end_room"))
    }
}

/// The field drawn in a widget's box `bounds`, `margin` inside it; none
/// wide or high where the margins leave no room.
pub(crate) fn field_in(bounds: Rectangle, margin: Padding) -> Rectangle {
    let field = bounds.shrink(margin);
    Rectangle {
        width: field.width.max(0.0),
        height: field.height.max(0.0),
        ..field
    }
}

/// `combo_box.field(NONE).margin`, a drop-down's room round its drawn
/// field inside its box: each side it states, none on a side it leaves
/// unstated.
///
/// # Errors
///
/// [`crate::Unmapped`] at a stated side that is not a length of 0 or more.
pub(crate) fn field_margin(r: &ResolvedTheme) -> Mapped<Padding> {
    super::button::margin_of(
        &r.combo_box.field(WidgetState::NONE),
        [
            "combo_box.field(NONE).margin.top",
            "combo_box.field(NONE).margin.right",
            "combo_box.field(NONE).margin.bottom",
            "combo_box.field(NONE).margin.left",
        ],
    )
}

/// The [`DropDownLook`] of `r`: the field (`combo_box.field`, `label`,
/// `chevron`) in each state, its ring, padding, least size, arrow column
/// and arrow, none of its margin ([`field_margin`]); the open list
/// ([`list_look`]).
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the part painter, the
/// focus ring or the scroll area cannot draw.
pub(crate) fn drop_down_look(r: &ResolvedTheme) -> Mapped<DropDownLook> {
    let c = &r.combo_box;
    let field_state = |flags: WidgetState| -> Mapped<FieldLook> {
        let off = if flags.contains(WidgetState::DISABLED) {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        Ok(FieldLook {
            field: Look::of(&c.field(flags), "combo_box.field", None)?,
            label: text_color_of(&c.label(flags)),
            placeholder: text_color_of(&c.placeholder(flags))
                .or_else(|| text_color_of(&r.input.placeholder(off))),
            arrow: MarkPaint::of(&c.chevron(flags)),
            arrow_button: ArrowButton::of(&c.arrow_button(flags))?,
        })
    };
    let [no_focus, focused, by_key] = FOCUS;
    let by_focus = |flags: WidgetState| -> Mapped<[FieldLook; 3]> {
        Ok([
            field_state(flags | no_focus)?,
            field_state(flags | focused)?,
            field_state(flags | by_key)?,
        ])
    };
    let [rest, hover, pressed] = POINTER;
    let by_pointer = |open: WidgetState| -> Mapped<[[FieldLook; 3]; 3]> {
        Ok([
            by_focus(open | rest)?,
            by_focus(open | hover)?,
            by_focus(open | pressed)?,
        ])
    };
    let field = c.field(WidgetState::NONE);
    let chevron = c.chevron(WidgetState::NONE);
    let arrow = r
        .marks
        .arrow
        .as_ref()
        .and_then(|shape| Written::of(shape, &chevron, Turn::Down).ok());
    let fade = c
        .disabled_opacity
        .filter(|opacity| opacity.is_finite() && *opacity < 1.0)
        .map(|opacity| (opacity, r.colors.window.background.map(to_color)));
    let edit_button = |flags: WidgetState| ArrowButton::of(&c.arrow_button(flags));
    let edit_rest = edit_button(WidgetState::NONE)?;
    let edit_off = edit_button(WidgetState::DISABLED)?.map(|button| match fade {
        Some((opacity, Some(window))) => button.dimmed(edit_rest.as_ref(), window, opacity),
        _ => button,
    });
    let open = WidgetState::OPEN;
    let edit_end = |part: WidgetState| {
        let end = |flags| EndButton::of(&c.edit_arrow_button(part | flags));
        EditStates::of(|flags| match (end(flags)?, fade) {
            (Some(off), Some((opacity, Some(window)))) if flags == WidgetState::DISABLED => {
                let rest = end(WidgetState::NONE)?;
                Ok(Some(off.dimmed(rest.as_ref(), window, opacity)))
            }
            (button, _) => Ok(button),
        })
    };
    let edit_states = FOCUS.into_iter().flat_map(|focus| {
        [rest, hover, hover | pressed]
            .into_iter()
            .flat_map(move |pointer| [focus | pointer, focus | pointer | open])
    });
    let field_states = [no_focus, focused, by_key].into_iter().flat_map(|focus| {
        POINTER
            .into_iter()
            .flat_map(move |pointer| [focus | pointer, focus | pointer | open])
    });
    Ok(DropDownLook {
        field_moves: PartMoves::of(
            r,
            (
                "combo_box.field(NONE).transition",
                "combo_box.field(NONE).fades",
            ),
            field_states.chain([WidgetState::DISABLED]),
            |state| c.field(state),
        ),
        edit_button: [edit_rest, edit_button(WidgetState::HOVER)?, edit_off],
        edit_end: [edit_end(WidgetState::NONE)?, edit_end(open)?],
        edit_end_moves: PartMoves::of(
            r,
            (
                "combo_box.edit_arrow_button(NONE).transition",
                "combo_box.edit_arrow_button(NONE).fades",
            ),
            edit_states.chain([WidgetState::DISABLED]),
            |state| c.edit_arrow_button(state),
        ),
        edit_apart: c.edit_arrow_focus.is_some(),
        swatch: SwatchLook::of(r)?,
        enter_passes: c.list_enter_reaches_parent == Some(true),
        qt_keys: matches!(
            c.interaction,
            Some(native_theme::ComboBoxInteraction::QComboBox)
        ),
        rule: Rule::of(c.interaction),
        takes_tab: super::button::takes_tab(r),
        rtl: r.context.direction == Direction::Rtl,
        states: [
            by_pointer(WidgetState::NONE)?,
            by_pointer(WidgetState::OPEN)?,
        ],
        disabled: field_state(WidgetState::DISABLED)?,
        rings: field_rings(r, |state| c.field(state), RingHomes::COMBO_BOX)?,
        padding: padding_inside(&field, iced_widget::button::DEFAULT_PADDING),
        margin: Padding::ZERO,
        min: field.min_size,
        column: c
            .arrow_area_width
            .filter(|width| width.is_finite() && *width >= 0.0),
        text_end_room: c.text_end_room,
        edit_inset: c
            .edit_arrow_inset
            .filter(|inset| inset.is_finite() && *inset >= 0.0),
        arrow_inset: c
            .arrow_inset
            .filter(|inset| inset.is_finite() && *inset >= 0.0)
            .map(|inset| {
                let (trailing, pad) = if r.context.direction == Direction::Rtl {
                    (PartStated::PADDING_LEFT, field.padding.left)
                } else {
                    (PartStated::PADDING_RIGHT, field.padding.right)
                };
                (inset, field.stated.contains(trailing).then_some(pad))
            }),
        arrow,
        arrow_size: Some(chevron.size).filter(|size| {
            chevron.stated.contains(IconStated::SIZE) && size.is_finite() && *size > 0.0
        }),
        text_size: text_size(&c.label(WidgetState::NONE)),
        text_line: crate::stated_line(&c.label(WidgetState::NONE)),
        baseline: Baseline::of(r, &c.label(WidgetState::NONE)),
        multiplier: r.typography.line_height_multiplier,
        whole_pixels: bounding::whole_pixels(r),
        qt_metrics: bounding::qt_metrics(r),
        fade,
        list: list_look(r)?,
        edit_arrow: EditStates::of(|flags| Ok(MarkPaint::of(&c.edit_chevron(flags))))?,
        edit_fades: FlagRuns::of(
            r,
            c.edit_chevron(WidgetState::NONE).stated_fades(),
            "combo_box.edit_chevron(NONE).fades",
            IconStated::COLOR.union(IconStated::OPACITY),
        ),
    })
}

/// The row states of the open list, by index: at rest, the current row,
/// the current row pressed.
const ROW: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
];

/// The homes of the open list's row looks `r` leaves to iced where it
/// states `combo_box.list(NONE)`, whose rows [`DropDown`] and
/// [`super::ComboBox`] draw from `combo_box.item` and
/// `combo_box.item_label` alone (K132, K862: the popup's rows are no list
/// view's): a row's text colour at rest, current and pressed
/// (`combo_box.item_label(NONE).color`, `(HOVER)`, `(HOVER|PRESSED)`),
/// which is then the colour iced hands the list; the current and the
/// pressed row's highlight where `combo_box.item(HOVER)` or
/// `(HOVER|PRESSED)` states neither a fill nor a line, which is then not
/// drawn; the rows' text size (`combo_box.item_label(NONE).size_px`), then
/// the renderer's own; and `combo_box.row_padding` where neither
/// `combo_box.item(NONE)` nor `list.row(NONE)` states a side's padding
/// either, then iced's `button::DEFAULT_PADDING` there. Empty where `r`
/// states no `combo_box.list`,
/// whose rows are the menu's, and under every preset.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn drop_down_rows_unmapped(r: &ResolvedTheme) -> Vec<crate::Unmapped> {
    let c = &r.combo_box;
    if c.list(WidgetState::NONE).stated.is_empty() {
        return Vec::new();
    }
    let [rest, current, pressed] = ROW;
    let labels = [
        (rest, "combo_box.item_label(NONE).color"),
        (current, "combo_box.item_label(HOVER).color"),
        (pressed, "combo_box.item_label(HOVER|PRESSED).color"),
    ]
    .into_iter()
    .filter(|&(flags, _)| text_color_of(&c.item_label(flags)).is_none());
    let rows = [
        (current, "combo_box.item(HOVER)"),
        (pressed, "combo_box.item(HOVER|PRESSED)"),
    ]
    .into_iter()
    .filter(|&(flags, _)| {
        !c.item(flags)
            .stated
            .intersects(PartStated::FILL | PartStated::STROKE)
    });
    let size = text_size(&c.item_label(rest)).is_none();
    let padding = c.row_padding.is_none() && crate::padding_of(&padded_item(r)).contains(&None);
    labels
        .chain(rows)
        .map(|(_, home)| home)
        .chain(size.then_some("combo_box.item_label(NONE).size_px"))
        .chain(padding.then_some("combo_box.row_padding"))
        .map(crate::Unmapped)
        .collect()
}

/// `combo_box.item(NONE)`, a side of its padding it leaves unstated
/// `list.row(NONE)`'s.
fn padded_item(r: &ResolvedTheme) -> PartStyle {
    padded_as(
        r.combo_box.item(WidgetState::NONE),
        &r.list.row(WidgetState::NONE),
    )
}

/// The homes of a row's look by [`ROW`]'s index where the theme states
/// `combo_box.list`.
const ROW_HOMES: [&str; 3] = [
    "combo_box.item(NONE)",
    "combo_box.item(HOVER)",
    "combo_box.item(HOVER|PRESSED)",
];

/// The same of the chosen row.
const CHOSEN_HOMES: [&str; 3] = [
    "combo_box.item(SELECTED)",
    "combo_box.item(HOVER|SELECTED)",
    "combo_box.item(HOVER|PRESSED|SELECTED)",
];

/// The same where it does not: the menu's items.
const MENU_ROW_HOMES: [&str; 3] = [
    "menu.item(NONE)",
    "menu.item(HOVER)",
    "menu.item(HOVER|PRESSED)",
];

/// `item`, one of the menu `m`'s, in the corners of its panel where it
/// states none (material-3's), as [`crate::styles::menu`] rounds the row
/// under the pointer; without any where the panel states none either.
pub(super) fn in_panel_corners(m: &MenuWidget, item: PartStyle) -> PartStyle {
    match crate::radius_of(&m.panel(WidgetState::NONE)) {
        Some(radius) => rounded_or(item, radius),
        None => item,
    }
}

/// `menu.panel(NONE)`, its line, its corners and its shadows each
/// `popover.panel`'s where the menu states none.
pub(super) fn menu_panel(r: &ResolvedTheme) -> PartStyle {
    let mut panel = r.menu.panel(WidgetState::NONE);
    let popover = &r.popover.panel;
    let taken = popover.stated.difference(panel.stated)
        & (PartStated::STROKE | PartStated::CORNERS | PartStated::SHADOWS);
    if taken.contains(PartStated::STROKE) {
        panel.stroke = popover.stroke.clone();
    }
    if taken.contains(PartStated::CORNERS) {
        panel.corners = popover.corners;
    }
    if taken.contains(PartStated::SHADOWS) {
        panel.shadows = popover.shadows.clone();
    }
    panel.stated |= taken;
    panel
}

/// A list's rows in `state`: with `SELECTED` the `chosen` ones, where there
/// are any.
fn list_rows<'l>(
    rows: &'l [RowLook; 3],
    chosen: Option<&'l [RowLook; 3]>,
    state: WidgetState,
) -> &'l [RowLook; 3] {
    chosen
        .filter(|_| state.contains(WidgetState::SELECTED))
        .unwrap_or(rows)
}

/// The open list of `r`. Where the theme states `combo_box.list(NONE)`:
/// that panel, as wide as the field; rows `combo_box.item(q)` alone, their
/// text `combo_box.item_label(q)` alone, as the popup's rows are no list
/// view's (K132, K862), the chosen one's with `SELECTED`
/// ([`ListLook::chosen`]): a text colour they leave unstated the colour iced
/// hands the list, a highlight they leave unstated not drawn, each named by
/// [`drop_down_rows_unmapped`]; its margin its room round the field
/// ([`ListLook::room`]); the row padding `combo_box.row_padding`, else the
/// margin and the padding of `combo_box.item(NONE)`, a side's padding that
/// leaves unstated `list.row(NONE)`'s, else iced's `button::DEFAULT_PADDING`,
/// also named. Where it does not:
/// [`menu_panel`], as wide as its widest row; rows `menu.item(q)`, in
/// the corners of `menu.panel` alone where they state none
/// ([`in_panel_corners`]), kept inside the list's, their text
/// `menu.item_label(q)`, their padding `menu.item(NONE)`'s inside its
/// margin, on each side it does not state the field's
/// ([`DropDownLook::padding`]), which iced's `PickList` hands its menu. In
/// both a row's box is as high as its item at rest states
/// ([`menu_row_height`]). The first row's padding
/// `combo_box.first_row_padding` where stated (K982), else the rows'.
fn list_look(r: &ResolvedTheme) -> Mapped<ListLook> {
    let c = &r.combo_box;
    let list = c.list(WidgetState::NONE);
    let stated = !list.stated.is_empty();
    let [_, max_height] = list.max_size;
    let panel = if stated { list } else { menu_panel(r) };
    let home = if stated {
        "combo_box.list(NONE)"
    } else {
        "menu.panel(NONE)"
    };
    let look = Look::of(&panel, home, None)?;
    let line = look.line_width();
    let room = |bit: PartStated, side: f32| {
        if stated && panel.stated.contains(bit) && side.is_finite() {
            side
        } else {
            0.0
        }
    };
    let m = &panel.margin;
    let room = [
        room(PartStated::MARGIN_TOP, m.top),
        room(PartStated::MARGIN_RIGHT, m.right),
        room(PartStated::MARGIN_BOTTOM, m.bottom),
        room(PartStated::MARGIN_LEFT, m.left),
    ];
    let row = |flags: WidgetState, home: &'static str| -> Mapped<RowLook> {
        if stated {
            RowLook::of(&c.item(flags), home, Some(&c.item_label(flags)))
        } else {
            let item = in_panel_corners(&r.menu, r.menu.item(flags));
            RowLook::of(&item, home, Some(&r.menu.item_label(flags)))
        }
    };
    let [rest, current, pressed] = ROW;
    let [rest_home, current_home, pressed_home] = if stated { ROW_HOMES } else { MENU_ROW_HOMES };
    let qt = matches!(
        c.interaction,
        Some(native_theme::ComboBoxInteraction::QComboBox)
    );
    let chosen = if stated && !qt {
        let [rest_home, current_home, pressed_home] = CHOSEN_HOMES;
        Some([
            row(rest | WidgetState::SELECTED, rest_home)?,
            row(current | WidgetState::SELECTED, current_home)?,
            row(pressed | WidgetState::SELECTED, pressed_home)?,
        ])
    } else {
        None
    };
    let bar = |flags: WidgetState| {
        Bar::of(
            &c.selection_indicator(WidgetState::SELECTED | flags),
            "combo_box.selection_indicator(..)",
        )
    };
    let iced_row = iced_widget::button::DEFAULT_PADDING;
    let (item, unstated) = if stated {
        (padded_item(r), iced_row)
    } else {
        let field = padding_inside(&c.field(WidgetState::NONE), iced_row);
        (r.menu.item(WidgetState::NONE), field)
    };
    let margin = PaintMargin::of(&item).sides();
    let row_padding = c
        .row_padding
        .map_or_else(|| padding_with_sides(&item, margin, unstated), padding_of);
    let first_row_padding = c.first_row_padding.map_or(row_padding, padding_of);
    let label = if stated {
        c.item_label(WidgetState::NONE)
    } else {
        r.menu.item_label(WidgetState::NONE)
    };
    let [above, _, below, _] = margin;
    let row_size = [item.max_size[1], item.min_size[1]]
        .map(|h| h.filter(|h| h.is_finite()).map(|h| h + above + below));
    let rows = [
        row(rest, rest_home)?,
        row(current, current_home)?,
        row(pressed, pressed_home)?,
    ];
    let homes = if stated {
        (
            "combo_box.item(NONE).transition",
            "combo_box.item(NONE).fades",
        )
    } else {
        ("menu.item(NONE).transition", "menu.item(NONE).fades")
    };
    let moves = RowMoves::of(
        r,
        homes,
        &row_states(),
        |state| {
            if stated {
                c.item(state)
            } else {
                r.menu.item(state)
            }
        },
        |state| Some(row_in(list_rows(&rows, chosen.as_ref(), state), state).clone()),
    );
    Ok(ListLook {
        moves,
        padding: padding_inside(&panel, Padding::new(line)),
        inner_radius: (look.radius() - line).max(0.0),
        panel: look,
        rows,
        chosen,
        bars: [bar(rest)?, bar(current)?, bar(pressed)?],
        row_padding,
        first_row_padding,
        row_size,
        text_scale: r.context.text_scale,
        text_size: text_size(&label),
        text_line: crate::stated_line(&label),
        baseline: Baseline::of(r, &label),
        field_wide: stated,
        room,
        icons: IconLook::of(r),
        check: CheckLook::of(r)?,
        max_rows: c.max_rows.filter(|rows| *rows > 0),
        max_height: max_height.filter(|height| height.is_finite() && *height >= 0.0),
        line,
        scroll: scroll_look(r, WidgetState::NONE)?,
        comings: Comings::list(r),
        linger: (r.timings.menu_linger_ms).map(|ms| Duration::from_millis(ms.into())),
        rtl: r.context.direction == Direction::Rtl,
        popup_placement: r.layout.popup_placement,
    })
}

impl ListLook {
    /// How far the rows stand in from the panel laid out now:
    /// [`Self::padding`], off a line narrower than a pixel
    /// ([`off_the_line`]).
    pub(crate) fn inset(&self) -> Padding {
        let pad = self.padding;
        let sides = [pad.top, pad.right, pad.bottom, pad.left];
        let [top, right, bottom, left] = off_the_line(sides, [self.line; 4]);
        Padding {
            top,
            right,
            bottom,
            left,
        }
    }
}

impl DropDownLook {
    /// Whether an editable combo box's list shows while its field holds the
    /// focus, as iced's own `ComboBox`'s does (iced_widget 0.14.2
    /// `src/combo_box.rs`, `overlay`): where no model of its keys is
    /// stated.
    pub(crate) fn edit_follows_the_focus(&self) -> bool {
        !self.qt_keys && self.rule.is_none()
    }

    /// The field's look while `enabled`, `open` or not, the pointer at
    /// `pointer` and the focus at `focus` (indices into [`POINTER`] and
    /// [`FOCUS`]); disabled, faded over `backdrop` where the theme fades a
    /// disabled combo box.
    pub(crate) fn field(
        &self,
        enabled: bool,
        open: bool,
        pointer: usize,
        focus: usize,
        backdrop: Option<Color>,
    ) -> Option<FieldLook> {
        if !enabled {
            let [[[rest, ..], ..], ..] = &self.states;
            return Some(match (self.fade, backdrop) {
                (Some((opacity, window)), own) => match own.or(window) {
                    Some(backdrop) => self.disabled.dimmed_over(rest, backdrop, opacity),
                    None => self.disabled.clone(),
                },
                (None, _) => self.disabled.clone(),
            });
        }
        self.states
            .get(usize::from(open))
            .and_then(|by_pointer| by_pointer.get(pointer))
            .and_then(|by_focus| by_focus.get(focus))
            .cloned()
    }

    /// The state [`Self::field`]'s arguments stand for, as the theme is asked.
    fn field_state(enabled: bool, open: bool, pointer: usize, focus: usize) -> WidgetState {
        if !enabled {
            return WidgetState::DISABLED;
        }
        let flags = [POINTER.get(pointer), FOCUS.get(focus)];
        let flags = (flags.into_iter().flatten()).fold(WidgetState::NONE, |all, flag| all | *flag);
        if open {
            flags | WidgetState::OPEN
        } else {
            flags
        }
    }

    /// The field's box in `state`, over `backdrop` ([`Self::field`]).
    fn box_in(&self, state: WidgetState, backdrop: Option<Color>) -> Look {
        let index_in = |flags: [WidgetState; 3]| {
            (flags.iter().rposition(|flag| state.contains(*flag))).unwrap_or_default()
        };
        let enabled = !state.contains(WidgetState::DISABLED);
        let open = state.contains(WidgetState::OPEN);
        self.field(enabled, open, index_in(POINTER), index_in(FOCUS), backdrop)
            .map_or_else(|| self.disabled.field.clone(), |look| look.field)
    }

    /// The arrow column's width: `combo_box.arrow_area_width`, else the
    /// written arrow's size, else the chevron's stated size, else
    /// `text_size`, the glyph iced draws.
    pub(crate) fn column(&self, text_size: f32) -> f32 {
        self.column_of(Some(text_size)).unwrap_or(text_size)
    }

    /// [`Self::column`] where the text's size may be unknown: `None` where
    /// the theme states neither column, arrow nor chevron size and no
    /// `text_size` is given.
    pub(crate) fn column_of(&self, text_size: Option<f32>) -> Option<f32> {
        match (self.column, &self.arrow, self.arrow_size) {
            (Some(column), _, _) => Some(column),
            (None, Some(arrow), _) => Some(arrow.size),
            (None, None, Some(size)) => Some(size),
            (None, None, None) => text_size,
        }
    }

    /// The arrow's column in the field `bounds`, for text `size` large:
    /// `combo_box.arrow_inset` from its trailing edge, where stated; else
    /// the field's padding from it; as high as the field.
    pub(crate) fn column_in(&self, bounds: Rectangle, size: f32) -> Rectangle {
        let width = self.column(size);
        let (left, right) = match self.arrow_inset {
            Some((inset, _)) => (inset, inset),
            None => (self.padding.left, self.padding.right),
        };
        Rectangle {
            x: if self.rtl {
                bounds.x + left
            } else {
                bounds.x + bounds.width - right - width
            },
            width,
            ..bounds
        }
    }

    /// An editable box's arrow column in the field `bounds`, for text
    /// `size` large: [`Self::edit_inset`] from its trailing edge, where
    /// stated; else where a drop-down's stands ([`Self::column_in`]). One
    /// [that is a part of its own](Self::edit_apart) reaches to the trailing
    /// edge and as far beyond the arrow.
    pub(crate) fn edit_column_in(&self, bounds: Rectangle, size: f32) -> Rectangle {
        let (inset, width) = match self.edit_end_of(Some(size)).filter(|_| self.edit_apart) {
            Some(width) => (0.0, width),
            None => match self.edit_inset {
                Some(inset) => (inset, self.column(size)),
                None => return self.column_in(bounds, size),
            },
        };
        Rectangle {
            x: if self.rtl {
                bounds.x + inset
            } else {
                bounds.x + bounds.width - inset - width
            },
            width,
            ..bounds
        }
    }

    /// The box of its own the editable box's arrow has at `state`, `OPEN`
    /// while the list is open; `None` where the theme states none.
    pub(crate) fn edit_end_at(&self, state: WidgetState) -> Option<&EndButton> {
        let [closed, open] = &self.edit_end;
        let by_state = if state.contains(WidgetState::OPEN) {
            open
        } else {
            closed
        };
        by_state.at(state).as_ref()
    }

    /// How wide the editable box's arrow is as a part of its own
    /// ([`Self::edit_apart`]): its column and on both its sides the room
    /// between it and the trailing edge (adwaita: 10, 16 and 10, gnome-rows.md
    /// GN-92.28); `None` where [`Self::column_of`] is.
    pub(crate) fn edit_end_of(&self, text_size: Option<f32>) -> Option<f32> {
        let room = self.edit_inset.or(self.arrow_inset.map(|(inset, _)| inset));
        let room = room.unwrap_or(if self.rtl {
            self.padding.left
        } else {
            self.padding.right
        });
        Some(room + self.column_of(text_size)? + room)
    }

    /// The field label's line box for text `size` large: the line
    /// `combo_box.label(NONE)` states, else [`Self::multiplied`].
    pub(crate) fn line_box(&self, size: f32) -> f32 {
        self.text_line.unwrap_or_else(|| self.multiplied(size))
    }

    /// A list row's line box for text `size` large: the line the rows'
    /// label states, else [`Self::multiplied`].
    pub(crate) fn row_line(&self, size: f32) -> f32 {
        self.list.text_line.unwrap_or_else(|| self.multiplied(size))
    }

    /// The line box of text `size` large where its style states none:
    /// `size` times the theme's line height multiplier, rounded up to a
    /// whole pixel where the theme's fonts measure in whole pixels.
    fn multiplied(&self, size: f32) -> f32 {
        let line = size * self.multiplier;
        if self.whole_pixels { line.ceil() } else { line }
    }

    /// A list row's height for text `size` large: its line box
    /// ([`Self::row_line`]) and the row padding above and below, a menu's
    /// row as high as the menu's ([`menu_row_height`]).
    pub(crate) fn row_height(&self, size: f32) -> f32 {
        self.padded_height(size, &self.list.row_padding)
    }

    /// [`Self::row_height`] of a row padded by `pad`.
    fn padded_height(&self, size: f32, pad: &Padding) -> f32 {
        self.height_of(self.row_line(size), pad)
    }

    /// The height of a row whose content, `content` high, lies inside `pad`.
    fn height_of(&self, content: f32, pad: &Padding) -> f32 {
        let content = content + pad.top + pad.bottom;
        menu_row_height(self.list.row_size, content, self.list.text_scale)
    }

    /// The heights of the list's `count` rows of text `size` large: the
    /// first [`ListLook::first_row_padding`] round its line box, every other
    /// [`Self::row_height`], a row with one of `icons` as high as its icon
    /// makes it.
    fn row_heights(&self, size: f32, icons: RowIcons<'_>, count: usize) -> RowHeights {
        let (first, row) = (
            self.padded_height(size, &self.list.first_row_padding),
            self.row_height(size),
        );
        let mut tops = Vec::new();
        if icons.any() {
            let mut top = 0.0;
            tops.push(top);
            for index in 0..count {
                let pad = row_text_padding(&self.list, None, index);
                top += match icons.of(index) {
                    Some((_, icon)) => {
                        let content = self.list.icons.content(icon, self.row_line(size));
                        self.height_of(content, &pad)
                    }
                    None => self.padded_height(size, &pad),
                };
                tops.push(top);
            }
        }
        RowHeights { first, row, tops }
    }
}

/// The heights of an open list's rows: the first `first` high, every other
/// `row`; or, where rows have icons, each from its top to the next.
#[derive(Clone, Debug, PartialEq)]
struct RowHeights {
    first: f32,
    row: f32,
    /// Each row's top below the first row's and the last one's foot, where
    /// a row has an icon; else empty.
    tops: Vec<f32>,
}

impl RowHeights {
    /// Rows all `row` high.
    fn even(row: f32) -> Self {
        Self {
            first: row,
            row,
            tops: Vec::new(),
        }
    }

    /// Row `index`'s top below the first row's.
    fn top(&self, index: usize) -> f32 {
        if let Some(top) = self.tops.get(index) {
            return *top;
        }
        match index {
            0 => 0.0,
            _ => self.first + self.row * index.saturating_sub(1) as f32,
        }
    }

    /// Row `index`'s height.
    fn height(&self, index: usize) -> f32 {
        if let (Some(top), Some(foot)) =
            (self.tops.get(index), self.tops.get(index.saturating_add(1)))
        {
            return foot - top;
        }
        match index {
            0 => self.first,
            _ => self.row,
        }
    }

    /// The row of `count` that the point `y` below the first row's top lies
    /// in.
    fn at(&self, y: f32, count: usize) -> Option<usize> {
        if y < 0.0 || self.first <= 0.0 || self.row <= 0.0 {
            return None;
        }
        if !self.tops.is_empty() {
            let index = (self.tops.partition_point(|top| *top <= y)).checked_sub(1)?;
            return (index < count).then_some(index);
        }
        let index = if y < self.first {
            0
        } else {
            (((y - self.first) / self.row).floor() as usize).saturating_add(1)
        };
        (index < count).then_some(index)
    }
}

/// Draws the arrow centred in `column` in `paint`'s colour at the opacity
/// drawn at now, else in `color`, which has it already:
/// the written mark, else the renderer's chevron glyph at the chevron's
/// stated size, else `size`.
pub(crate) fn draw_arrow<Renderer: text::Renderer + svg::Renderer>(
    renderer: &mut Renderer,
    look: &DropDownLook,
    column: Rectangle,
    paint: MarkPaint,
    color: Color,
    size: f32,
) {
    let color = paint.over(color);
    match &look.arrow {
        Some(arrow) => arrow.draw(renderer, column.center(), color, paint.opacity, column),
        None => renderer.fill_text(
            text::Text {
                content: Renderer::SCROLL_DOWN_ICON.to_string(),
                bounds: column.size(),
                size: Pixels(look.arrow_size.unwrap_or(size)),
                line_height: text::LineHeight::default(),
                font: Renderer::ICON_FONT,
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Basic,
                wrapping: text::Wrapping::None,
            },
            column.center(),
            color,
            column,
        ),
    }
}

/// Where `label` starts in `room`: at its left, or at its right end from
/// right to left (`rtl`).
fn text_start<P: text::Paragraph>(room: Rectangle, label: &Label<P>, rtl: bool) -> f32 {
    if rtl {
        room.x + room.width - label.paragraph().min_width()
    } else {
        room.x
    }
}

/// The text of a label or a row on one line, in a box `line` tall.
pub(crate) fn line_text<Font>(
    content: &str,
    size: f32,
    line: f32,
    font: Font,
) -> text::Text<&str, Font> {
    text::Text {
        content,
        bounds: Size::new(f32::INFINITY, line),
        size: Pixels(size),
        line_height: text::LineHeight::Absolute(Pixels(line)),
        font,
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}

/// The open list's own state, kept in its widget's.
pub(crate) struct ListState<P: text::Paragraph> {
    /// Whether the list is open; one that is not may still be leaving
    /// ([`Self::appear`]).
    pub(crate) open: bool,
    /// The list's opacity on its way in or out.
    appear: Appear,
    /// Whether the list was open when the application was last told.
    pub(crate) reported: bool,
    /// The scroll area's tree.
    tree: Tree,
    /// The rows' labels, shortened to the rows' room.
    labels: Vec<Label<P>>,
    /// The widest row's text, measured when the list opens and when its
    /// texts change.
    widest: f32,
    /// Each row's text's width, measured with [`Self::widest`].
    widths: Vec<f32>,
    /// The texts [`Self::widest`] was measured over.
    measured: Vec<String>,
    /// The current row: the chosen one when the list opens, then the row
    /// the pointer was last on, moved by keys.
    pub(crate) current: Cell<Option<usize>>,
    /// The list's own chosen row ([`rule::Open::marked`]), which a list
    /// closed by Escape keeps to its next opening (GN-86.2).
    marked: Cell<Option<usize>>,
    /// The box's choice [`Self::marked`] last began from.
    marked_from: Option<Option<usize>>,
    /// The changes of highlight of the open list's rows.
    fades: PartFades,
    /// The row the pointer was over at the last draw.
    pointed: Cell<Option<usize>>,
    /// The row the pointer was last on since the list opened, where it moves
    /// no current row ([`Rule::keeps_the_current_row`]): WinUI's is lit
    /// beside the current one, GTK's is what Enter takes until another key
    /// ([`rule::Open::pointed`]).
    lit: Cell<Option<usize>>,
    /// The box's choice as the list opened, its row and that row's text,
    /// which WinUI's Escape brings back.
    opened_on: Option<(usize, String)>,
    /// The letters typed in a row, under WinUI's rule.
    pub(crate) word: winui::Word,
    /// The row the left button went down on.
    pressed: Cell<Option<usize>>,
    /// The row a press and a release on it took.
    chosen: Cell<Option<usize>>,
    /// A click took a row, and the list stays a while
    /// ([`ListLook::linger`]).
    linger: Linger,
    /// Whether the open list took a row since its owner last looked
    /// ([`ListOverlay::take`]).
    pub(crate) taken: bool,
    /// The last key's press, the keys and presses only the open list hears
    /// among them.
    pub(crate) last_key: LastKey,
    /// Whether the Escape that closed WinUI's list is still held
    /// ([`Self::keeps_escape`]).
    escaping: bool,
    /// Whether the current row is to be scrolled into view.
    reveal: bool,
    /// The panel's inside in the window, where the rows' corners round.
    frame: Cell<Rectangle>,
    /// The rows' scroll translation at the last draw: what moves the
    /// window's [`Self::frame`] into the rows' own coordinates.
    scrolled: Cell<Vector>,
    /// The window's size, all of which the list's layer may draw in.
    window: Cell<Size>,
}

impl<P: text::Paragraph> ListState<P> {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            appear: Appear::default(),
            reported: false,
            tree: Tree::empty(),
            labels: Vec::new(),
            widest: 0.0,
            widths: Vec::new(),
            measured: Vec::new(),
            current: Cell::new(None),
            marked: Cell::new(None),
            marked_from: None,
            fades: PartFades::default(),
            pointed: Cell::new(None),
            lit: Cell::new(None),
            opened_on: None,
            word: winui::Word::default(),
            pressed: Cell::new(None),
            chosen: Cell::new(None),
            linger: Linger::default(),
            taken: false,
            last_key: LastKey::default(),
            escaping: false,
            reveal: false,
            frame: Cell::new(Rectangle::default()),
            scrolled: Cell::new(Vector::ZERO),
            window: Cell::new(Size::ZERO),
        }
    }

    /// Opens the list on `selected`, scrolled to it, its rows `texts`
    /// measured in `font` at `size` in line boxes `line` tall.
    pub(crate) fn open_on(
        &mut self,
        selected: Option<usize>,
        texts: &[String],
        font: P::Font,
        size: f32,
        line: f32,
    ) {
        self.open = true;
        self.current.set(selected);
        self.lit.set(None);
        self.pressed.set(None);
        self.chosen.set(None);
        self.fades.clear();
        self.reveal = true;
        self.measured.clear();
        self.measure(texts, font, size, line);
    }

    /// Makes row `row` of the open list current, in view at its next layout.
    pub(crate) fn go_to(&mut self, row: usize) {
        self.current.set(Some(row));
        self.reveal = true;
    }

    /// Marks the box's chosen row `selected`, where it is another than the
    /// one the mark last began from.
    fn mark(&mut self, selected: Option<usize>) {
        if self.marked_from != Some(selected) {
            self.marked_from = Some(selected);
            self.marked.set(selected);
        }
    }

    /// Measures the widest of `texts`, where they are not the texts
    /// measured last; and keeps the current row among them.
    fn measure(&mut self, texts: &[String], font: P::Font, size: f32, line: f32) {
        if let Some(current) = self.current.get() {
            self.current
                .set(texts.len().checked_sub(1).map(|last| current.min(last)));
        }
        if self.measured.as_slice() == texts {
            return;
        }
        self.widths = texts
            .iter()
            .map(|content| P::with_text(line_text(content, size, line, font)).min_width())
            .collect();
        self.fades.clear();
        self.widest = self.widths.iter().copied().fold(0.0, f32::max);
        self.measured = texts.to_vec();
    }

    /// Closes the list, which its next frame sets on its way out.
    pub(crate) fn close(&mut self) {
        self.open = false;
        self.linger = Linger::default();
        self.pressed.set(None);
    }

    /// Whether `event` is of the Escape that closed WinUI's list, still held:
    /// its repeats and its release go to nothing else, so that a dialog
    /// round the box does not close with them (windows.md E120). A press
    /// anew, or the focus or the window's lost, ends it.
    pub(crate) fn keeps_escape(&mut self, event: &Event, focused: bool) -> bool {
        if !self.escaping {
            return false;
        }
        let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
        let (kept, held) = match event {
            _ if !focused => (false, false),
            Event::Keyboard(keyboard::Event::KeyPressed { key, repeat, .. }) if *key == escape => {
                (*repeat, *repeat)
            }
            Event::Keyboard(keyboard::Event::KeyReleased { key, .. }) if *key == escape => {
                (true, false)
            }
            Event::Window(window::Event::Unfocused) => (false, false),
            _ => (false, true),
        };
        self.escaping = held;
        kept
    }

    /// Runs the list's opacity by `event`, where it is a frame.
    pub(crate) fn appear<Message>(
        &mut self,
        comings: &Comings,
        event: &Event,
        shell: &mut Shell<'_, Message>,
    ) {
        self.appear.update(self.open, comings, event, shell);
    }

    /// Whether there is a list to draw: open, or leaving.
    pub(crate) fn is_shown(&self, comings: &Comings) -> bool {
        self.appear.is_shown(self.open, comings)
    }
}

/// The list's rows, one column of them in its scroll area.
struct Rows<'b, Renderer: text::Renderer> {
    labels: &'b mut Vec<Label<Renderer::Paragraph>>,
    texts: &'b [String],
    /// The row whose choice the field shows; under GTK's rule the one the
    /// keys marked ([`Open::marked`]).
    selected: Option<usize>,
    /// What the rows of a colour combo box show.
    swatches: Swatches<'b>,
    /// A colour combo box's rows, where the theme states them.
    colour_rows: Option<&'b SwatchLook>,
    current: &'b Cell<Option<usize>>,
    /// The rows' changes of highlight.
    fades: &'b mut PartFades,
    /// The row the pointer was over at the last draw.
    pointed: &'b Cell<Option<usize>>,
    /// [`ListState::lit`], under a rule by which the pointer [moves no
    /// current row](Rule::keeps_the_current_row).
    lit: Option<&'b Cell<Option<usize>>>,
    pressed: &'b Cell<Option<usize>>,
    chosen: &'b Cell<Option<usize>>,
    frame: &'b Cell<Rectangle>,
    scrolled: &'b Cell<Vector>,
    look: &'b ListLook,
    /// Whether the row under the pointer alone is drawn current
    /// ([`Rule::lights_the_pointers_row_alone`]).
    lights_pointed: bool,
    /// Whether a press takes its row, not its release: in the list of GTK's
    /// editable box (GN-92.29).
    takes_at_press: bool,
    heights: RowHeights,
    line: f32,
    size: f32,
    font: Renderer::Font,
}

impl<'b, Renderer: text::Renderer> Rows<'b, Renderer> {
    /// The row under `point` of rows laid out at `bounds`.
    fn row_at(&self, bounds: Rectangle, point: Point) -> Option<usize> {
        if !bounds.contains(point) {
            return None;
        }
        self.heights.at(point.y - bounds.y, self.texts.len())
    }

    /// The chosen row's mark, which a colour combo box's own rows have none
    /// of.
    fn check(&self) -> Option<&CheckLook> {
        (self.look.check.as_ref()).filter(|_| self.colour_rows.is_none())
    }

    /// [`row_text_padding`] of row `index` with the room the mark takes.
    fn padding(&self, index: usize) -> Padding {
        let pad = row_text_padding(self.look, self.colour_rows, index);
        self.check().map_or(pad, |check| {
            check.beside(pad, self.selected == Some(index), self.look.rtl)
        })
    }

    /// [`Self::padding`] of row `index`, its line in the middle of a row of
    /// the height the menu states or its icon makes.
    fn centred(&self, index: usize) -> Padding {
        let pad = self.padding(index);
        if self.look.row_size == [None; 2] && self.swatches.icons.of(index).is_none() {
            return pad;
        }
        let spare = self.heights.height(index) - self.line - pad.top - pad.bottom;
        Padding {
            top: pad.top + spare / 2.0,
            bottom: pad.bottom + spare / 2.0,
            ..pad
        }
    }

    /// The state row `index` is asked in, the pointer `under` it or not:
    /// with `SELECTED` the chosen one, a colour combo box's the current one.
    fn state(&self, index: usize, under: bool) -> WidgetState {
        let (selected, lit) = match self.colour_rows {
            Some(_) => (self.is_current(index, under), under || self.is_lit(index)),
            None => (
                self.look.chosen.is_some() && self.selected == Some(index),
                self.is_current(index, under) || self.is_lit(index),
            ),
        };
        let [rest, current, pressed] = ROW;
        let pointer = match (lit, self.pressed.get() == Some(index)) {
            (false, _) => rest,
            (true, false) => current,
            (true, true) => pressed,
        };
        if selected {
            pointer | WidgetState::SELECTED
        } else {
            pointer
        }
    }

    /// The row's look in `state`.
    fn look(&self, state: WidgetState) -> &RowLook {
        match self.colour_rows {
            Some(colours) => SwatchLook::row_of(&colours.rows, state),
            None => {
                let rows = list_rows(&self.look.rows, self.look.chosen.as_ref(), state);
                row_in(rows, state)
            }
        }
    }

    /// How the rows change their highlights.
    fn moves(&self) -> Option<&'b RowMoves> {
        let (colours, look): (Option<&'b SwatchLook>, &'b ListLook) = (self.colour_rows, self.look);
        match colours {
            Some(colours) => colours.moves.as_ref(),
            None => look.moves.as_ref(),
        }
    }

    /// Row `index` of rows laid out at `bounds`.
    fn place(&self, bounds: Rectangle, index: usize) -> Rectangle {
        Rectangle {
            x: bounds.x,
            y: bounds.y + self.heights.top(index),
            width: bounds.width,
            height: self.heights.height(index),
        }
    }

    /// The frame at `now` of the rows in `view`, the pointer on the row
    /// `under`: whether another follows.
    fn frame(
        &mut self,
        bounds: Rectangle,
        view: &Rectangle,
        under: Option<usize>,
        now: Instant,
    ) -> bool {
        let Some(moves) = self.moves() else {
            self.fades.clear();
            return false;
        };
        let shown: Vec<ShownPart<'_>> = (0..self.texts.len())
            .filter(|index| self.place(bounds, *index).intersection(view).is_some())
            .map(|index| ShownPart {
                index,
                state: self.state(index, under == Some(index)),
                moves: Some(moves.moves()),
            })
            .collect();
        self.fades.frame(WidgetState::NONE, shown, now)
    }

    /// Whether row `index`, the pointer `under` it or not, is drawn as the
    /// one the keys are on.
    fn is_current(&self, index: usize, under: bool) -> bool {
        if self.lights_pointed {
            under
        } else {
            self.current.get() == Some(index)
        }
    }

    /// Whether the pointer lights row `index` beside the one the keys are
    /// on.
    fn is_lit(&self, index: usize) -> bool {
        !self.lights_pointed && self.lit.is_some_and(|lit| lit.get() == Some(index))
    }

    /// The index in [`ROW`] of the state row `index` is in, the pointer
    /// `under` it or not.
    fn row_state(&self, index: usize, under: bool) -> usize {
        let lit = self.is_current(index, under) || self.is_lit(index);
        let pressed = self.pressed.get() == Some(index);
        match (lit, pressed) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        }
    }

    /// The bar at the start of row `index` in the state at [`ROW`]'s index
    /// `at`, where it is the chosen one and the theme states one.
    fn bar(&self, index: usize, at: usize) -> Option<&Bar> {
        let chosen = self.selected == Some(index);
        self.look.bars.get(at).filter(|_| chosen)?.as_ref()
    }
}

/// The room between a row's edge and its text: a colour combo box's own
/// where the theme states it, else the list's.
fn text_padding(look: &ListLook, colour_rows: Option<&SwatchLook>) -> Padding {
    colour_rows.map_or(look.row_padding, SwatchLook::text_padding)
}

/// [`text_padding`] of row `index`: the first row's own in a list of text.
fn row_text_padding(look: &ListLook, colour_rows: Option<&SwatchLook>, index: usize) -> Padding {
    match (colour_rows, index) {
        (None, 0) => look.first_row_padding,
        _ => text_padding(look, colour_rows),
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Rows<'_, Renderer>
where
    Renderer: text::Renderer + svg::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let height = self.heights.top(self.texts.len());
        let size = limits.resolve(Length::Fill, Length::Shrink, Size::new(0.0, height));
        self.labels.resize_with(self.texts.len(), Label::default);
        let pads: Vec<Padding> = (0..self.texts.len()).map(|i| self.padding(i)).collect();
        let rows = self.labels.iter_mut().zip(self.texts).zip(pads);
        for (index, ((label, content), pad)) in rows.enumerate() {
            let mut room = size.width - pad.left - pad.right;
            if let Some((_, icon)) = self.swatches.icons.of(index) {
                room -= self.look.icons.advance(icon);
            }
            let room = room.max(0.0);
            let _ = label.update(line_text(content, self.size, self.line, self.font), room);
        }
        layout::Node::new(size)
    }

    /// Each row's text, in the row's bounds, as iced's `Text` reports its
    /// own: an operation (a selector) finds a row of the open list by it.
    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        for (index, content) in self.texts.iter().enumerate() {
            let row = Rectangle {
                y: bounds.y + self.heights.top(index),
                height: self.heights.height(index),
                ..bounds
            };
            operation.text(None, row, content);
        }
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let under = cursor
            .position_over(*viewport)
            .and_then(|point| self.row_at(bounds, point));
        if (self.colour_rows.is_some() || self.lights_pointed) && under != self.pointed.get() {
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let Some(row) = under {
                    let lit = self.lit.unwrap_or(self.current);
                    if lit.get() != Some(row) {
                        lit.set(Some(row));
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(row) = under {
                    self.lit.unwrap_or(self.current).set(Some(row));
                    if self.takes_at_press {
                        self.chosen.set(Some(row));
                    } else {
                        self.pressed.set(Some(row));
                    }
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if let Some(row) = self.pressed.take() {
                    if under == Some(row) {
                        self.chosen.set(Some(row));
                    }
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if self.frame(bounds, viewport, under, *now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let under = cursor
            .position_over(*viewport)
            .and_then(|point| self.row_at(bounds, point));
        self.pointed.set(under);
        // The rows draw in the scroll area's content coordinates, the
        // window's moved by its translation.
        let (frame, scrolled) = (self.frame.get(), self.scrolled.get());
        let frame = Rectangle {
            x: frame.x + scrolled.x,
            y: frame.y + scrolled.y,
            ..frame
        };
        for (index, label) in self.labels.iter().enumerate() {
            let pad = self.centred(index);
            let row = self.place(bounds, index);
            if row.intersection(viewport).is_none() {
                continue;
            }
            let asked = self.state(index, under == Some(index));
            let look = self.look(asked);
            let way = self.moves().and_then(|moves| {
                moves.between(self.fades, (index, asked), |state| {
                    Some(self.look(state).clone())
                })
            });
            let state = self.row_state(index, under == Some(index));
            paint_row(
                renderer,
                row,
                *viewport,
                frame,
                self.look.inner_radius,
                way.as_ref().unwrap_or(look),
            );
            let mut color = look.text().map_or(style.text_color, ink);
            if let Some(colour) = self.swatches.colour(index) {
                let (inset, radius) = match self.colour_rows {
                    Some(SwatchLook { swatch, .. }) => {
                        color = ink(to_color(swatch.text_on(native_theme::Color::new(
                            colour.r, colour.g, colour.b, colour.a,
                        ))));
                        (Edges::all(swatch.row_inset), swatch.radius)
                    }
                    None => (Edges::new(pad.top, pad.right, pad.bottom, pad.left), 0.0),
                };
                fill_swatch(renderer, row, inset, radius, colour);
            }
            // Over a colour's box too, which fills most of its row.
            if let Some(bar) = self.bar(index, state) {
                bar.paint(renderer, bar.beside(look.highlight_box(row), self.look.rtl));
            }
            if let Some(check) = self.check()
                && self.selected == Some(index)
            {
                let content = row_text_padding(self.look, None, index);
                let [rest, _, _] = &self.look.rows;
                let boxes = (row, rest.highlight_box(row));
                let rtl = self.look.rtl;
                check.draw(renderer, boxes, content, (state, color), rtl, *viewport);
            }
            if !self.swatches.is_texted(index) {
                continue;
            }
            let mut room = Rectangle {
                x: row.x + pad.left,
                y: row.y,
                width: (row.width - pad.left - pad.right).max(0.0),
                height: row.height,
            };
            if let Some((icon, size)) = self.swatches.icons.of(index) {
                let edges = self.padding(index);
                self.look.icons.paint(state).draw_svg_icon(
                    renderer,
                    &icon.handle,
                    (!icon.own_colors).then_some(color),
                    icons::place(row, edges, size, self.look.rtl),
                    *viewport,
                );
                let taken = self.look.icons.advance(size).min(room.width);
                if !self.look.rtl {
                    room.x += taken;
                }
                room.width -= taken;
            }
            if let Some(clip) = room.intersection(viewport) {
                renderer.fill_paragraph(
                    label.paragraph(),
                    Point::new(
                        text_start(room, label, self.look.rtl && self.colour_rows.is_none()),
                        line_top(
                            self.look.baseline,
                            row.y + pad.top + self.line / 2.0,
                            self.line,
                        ),
                    ),
                    color,
                    clip,
                );
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let over = cursor
            .position_over(*viewport)
            .and_then(|point| self.row_at(layout.bounds(), point));
        if over.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// Scrolls the first scroll area it meets so that the span from `top` to
/// `bottom` of its content is in view, by the least, a span taller than the
/// view at its top, from above, from below and where it covers the view
/// (probe Q10, K540: KDE's list, table and combo box's popup, per item
/// and per pixel; probe Q6, K506, K507: its page list).
pub(crate) struct Reveal {
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) done: bool,
}

impl Operation for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.done {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&widget::Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrolled,
    ) {
        if self.done {
            return;
        }
        self.done = true;
        let to = if self.top < translation.y {
            Some(self.top)
        } else if self.bottom > translation.y + bounds.height {
            Some((self.bottom - bounds.height).min(self.top))
        } else {
            None
        };
        if let Some(y) = to {
            state.scroll_to(AbsoluteOffset {
                x: None,
                y: Some(y),
            });
        }
    }
}

/// Where a list `size` large lies by `field` in a window `window` large:
/// below the field where it fits, else above where it fits, else on the
/// side with more room, below on a tie, cut to that room; at the field's
/// left, moved left to stay in the window, and no wider than it.
pub(crate) fn place(field: Rectangle, size: Size, window: Size) -> Rectangle {
    let below = (window.height - (field.y + field.height)).max(0.0);
    let above = field.y.max(0.0);
    let (y, height) = if size.height <= below {
        (field.y + field.height, size.height)
    } else if size.height <= above {
        (field.y - size.height, size.height)
    } else if below >= above {
        (field.y + field.height, below)
    } else {
        (field.y - above, above)
    };
    let width = size.width.min(window.width);
    let x = field.x.min(window.width - width).max(0.0);
    Rectangle {
        x,
        y,
        width,
        height,
    }
}

/// `bounds` moved by `translation`: a widget's bounds in the window,
/// where `translation` is the overlay's.
pub(crate) fn moved(bounds: Rectangle, translation: Vector) -> Rectangle {
    Rectangle {
        x: bounds.x + translation.x,
        y: bounds.y + translation.y,
        ..bounds
    }
}

/// What the list does with a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListKeys {
    /// Up, Down, Home, End and letters move the current row (the
    /// drop-down's).
    All,
    /// Up and Down alone: Home, End and letters are the text field's (the
    /// editable combo box's).
    Arrows,
}

/// The open list, over the window; or one that is leaving, which is drawn,
/// and takes no event and no pointer.
pub(crate) struct ListOverlay<'b, T, Message, Renderer: text::Renderer> {
    element: Element<'b, Message, Theme, Renderer>,
    tree: &'b mut Tree,
    look: &'b ListLook,
    /// The opacity it is drawn at.
    opacity: f32,
    /// The part of its height cut off while it unrolls.
    hidden: Option<f32>,
    /// The field, in the window.
    field: Rectangle,
    open: &'b mut bool,
    reported: &'b mut bool,
    reveal: &'b mut bool,
    current: &'b Cell<Option<usize>>,
    marked: &'b Cell<Option<usize>>,
    /// [`ListState::lit`].
    lit: &'b Cell<Option<usize>>,
    /// The box's chosen row, which a row chosen here is at once: the
    /// application's answer is the next view.
    selected: &'b mut Option<usize>,
    /// [`ListState::opened_on`].
    opened_on: Option<&'b (usize, String)>,
    word: &'b mut winui::Word,
    chosen: &'b Cell<Option<usize>>,
    /// [`ListState::linger`].
    linger: &'b mut Linger,
    taken: &'b mut bool,
    last_key: &'b mut LastKey,
    /// [`ListState::escaping`].
    escaping: &'b mut bool,
    frame: &'b Cell<Rectangle>,
    scrolled: &'b Cell<Vector>,
    window: &'b Cell<Size>,
    options: &'b [T],
    texts: &'b [String],
    on_select: &'b dyn Fn(T) -> Message,
    /// The message the list's closing sends, where the application asked
    /// for one.
    on_close: Option<&'b Message>,
    /// The message of a choice cleared ([`DropDown::on_clear`]).
    on_clear: Option<&'b Message>,
    /// The text of an editable box under WinUI's rule.
    edit: Option<Edit<'b, T, Message>>,
    /// The rows' heights.
    heights: RowHeights,
    /// How many rows the list shows before it scrolls.
    max_rows: Option<u32>,
    /// The room between a row's edge and its text.
    text_padding: Padding,
    /// The widest row's text.
    widest: f32,
    keys: ListKeys,
    /// Whether the Enter that chose a row passes on to the window.
    enter_passes: bool,
    /// Whether the list takes Qt's keys ([`DropDownLook::qt_keys`]).
    qt_keys: bool,
    /// The keys of a list that are not Qt's ([`DropDownLook::rule`]).
    rule: Option<Rule>,
    /// Whether the list shows while its field holds the focus: an editable
    /// box's alone ([`DropDownLook::edit_follows_the_focus`]). A press on
    /// the field and the window's loss of the focus then leave it open.
    follows_the_focus: bool,
    /// The arrow's column of an editable box that answers a press on it
    /// itself, the list open ([`Self::leaving`]).
    arrow: Option<Rectangle>,
    /// The rows whose Enter the list keeps all the same ([`DropDown::asks`]).
    asks: &'b [bool],
}

impl<'b, T, Message, Renderer> ListOverlay<'b, T, Message, Renderer>
where
    T: Clone,
    Message: Clone + 'b,
    Renderer: text::Renderer + svg::Renderer + 'b,
{
    /// The list of `state` under `field` (in the window), its rows `texts`
    /// of `options`, the one at `selected` the box's chosen (a row with a
    /// colour of `swatches` shown as its box), the theme's colour combo
    /// box's rows where one has a colour, `on_select` of the one taken,
    /// `on_close` sent as it closes, drawn in `look` with text `size` large
    /// in `font`, the Enter on a row `asks` marks kept. Texts that changed
    /// while the list is open are measured again and the current row kept
    /// among them.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        state: &'b mut ListState<Renderer::Paragraph>,
        look: &'b DropDownLook,
        field: Rectangle,
        (options, selected): (&'b [T], &'b mut Option<usize>),
        texts: &'b [String],
        mut swatches: Swatches<'b>,
        on_select: &'b dyn Fn(T) -> Message,
        on_close: Option<&'b Message>,
        size: f32,
        font: Renderer::Font,
        keys: ListKeys,
        asks: &'b [bool],
    ) -> Self {
        state.measure(texts, font, size, look.row_line(size));
        let opacity = state.appear.opacity(state.open, &look.list.comings);
        let hidden = state.appear.hidden(state.open, &look.list.comings);
        let ListState {
            open,
            appear: _,
            reported,
            measured: _,
            tree,
            labels,
            widest,
            widths,
            current,
            marked,
            marked_from: _,
            fades,
            pointed,
            lit,
            opened_on,
            word,
            pressed,
            chosen,
            linger,
            taken,
            last_key,
            escaping,
            reveal,
            frame,
            scrolled,
            window,
        } = state;
        let current: &'b Cell<Option<usize>> = current;
        let marked: &'b Cell<Option<usize>> = marked;
        let chosen: &'b Cell<Option<usize>> = chosen;
        let lit: &'b Cell<Option<usize>> = lit;
        let frame: &'b Cell<Rectangle> = frame;
        let scrolled: &'b Cell<Vector> = scrolled;
        if swatches.any() {
            swatches.icons = RowIcons::default();
        }
        let colour_rows = look.swatch.as_ref().filter(|_| swatches.any());
        let (heights, max_rows) = match colour_rows {
            Some(SwatchLook { swatch, .. }) => (
                RowHeights::even(look.row_line(size) + 2.0 * swatch.row_inset),
                Some(swatch.max_rows).filter(|rows| *rows > 0),
            ),
            None => (
                look.row_heights(size, swatches.icons, texts.len()),
                look.list.max_rows,
            ),
        };
        let widest = widths
            .iter()
            .enumerate()
            .filter_map(|(index, width)| {
                let (_, icon) = swatches.icons.of(index)?;
                Some(width + look.list.icons.advance(icon))
            })
            .fold(*widest, f32::max);
        let text_padding = text_padding(&look.list, colour_rows);
        let text_padding = match &look.list.check {
            Some(check) if colour_rows.is_none() => check.beside(text_padding, true, look.rtl),
            _ => text_padding,
        };
        let rule = look.rule;
        // GTK's editable box marks the row with the focus alone, which the
        // pointer moves too, and never the chosen one (GN-92.27).
        let gtk_edit = rule == Some(Rule::Gtk) && keys == ListKeys::Arrows;
        let rows = Rows {
            lights_pointed: !gtk_edit && rule.is_some_and(Rule::lights_the_pointers_row_alone),
            takes_at_press: gtk_edit,
            labels,
            texts,
            // GTK's list shows the mark the keys move (GN-86.2).
            selected: match rule {
                Some(Rule::Gtk) => marked.get().filter(|_| !gtk_edit),
                _ => *selected,
            },
            swatches,
            colour_rows,
            fades,
            pointed,
            lit: (!gtk_edit && rule.is_some_and(Rule::keeps_the_current_row)).then_some(lit),
            current,
            pressed,
            chosen,
            frame,
            scrolled,
            look: &look.list,
            heights: heights.clone(),
            line: look.row_line(size),
            size,
            font,
        };
        let element: Element<'b, Message, Theme, Renderer> = scroll_with(
            look.list.scroll.clone(),
            Scroll::Vertical,
            Element::new(rows),
        )
        .into();
        tree.diff(element.as_widget());
        Self {
            element,
            tree,
            look: &look.list,
            opacity,
            hidden,
            field,
            open,
            reported,
            reveal,
            current,
            marked,
            lit,
            selected,
            opened_on: opened_on.as_ref(),
            word,
            chosen,
            linger,
            taken,
            last_key,
            escaping,
            frame,
            scrolled,
            window,
            options,
            texts,
            on_select,
            on_close,
            on_clear: None,
            edit: None,
            heights,
            max_rows,
            text_padding,
            widest,
            keys,
            enter_passes: look.enter_passes,
            qt_keys: look.qt_keys,
            rule,
            follows_the_focus: keys == ListKeys::Arrows && look.edit_follows_the_focus(),
            arrow: None,
            asks,
        }
    }

    /// Sends `on_clear` as WinUI's keys clear the choice.
    fn on_clear(mut self, on_clear: Option<&'b Message>) -> Self {
        self.on_clear = on_clear;
        self
    }

    /// Writes an editable box's text as WinUI's keys do.
    pub(crate) fn editing(mut self, edit: Option<Edit<'b, T, Message>>) -> Self {
        self.edit = edit;
        self
    }

    /// Leaves a press on `arrow`, the column of an editable box's arrow in
    /// the window, to the box under WinUI's rule, whose list a second click
    /// there closes at its release (W-127).
    pub(crate) fn leaving(mut self, arrow: Rectangle) -> Self {
        self.arrow = Some(arrow).filter(|_| self.rule == Some(Rule::Win));
        self
    }

    /// Scrolls the current row into view.
    fn reveal(&mut self, layout: Layout<'_>, renderer: &Renderer) {
        let (Some(row), Some(area)) = (self.current.get(), layout.children().next()) else {
            return;
        };
        let top = self.heights.top(row);
        let mut reveal = Reveal {
            top,
            bottom: top + self.heights.height(row),
            done: false,
        };
        self.element
            .as_widget_mut()
            .operate(self.tree, area, renderer, &mut reveal);
    }

    /// Publishes row `row`'s option and closes. WinUI's box tells a change
    /// of its choice, so the chosen row taken again publishes nothing there,
    /// but where it asks the application for something.
    fn take(&mut self, row: usize, shell: &mut Shell<'_, Message>) {
        self.publish(row, shell);
        self.close(shell);
    }

    /// Publishes row `row`'s option, as [`Self::take`] says, the list still
    /// open.
    fn publish(&mut self, row: usize, shell: &mut Shell<'_, Message>) {
        let again = self.rule == Some(Rule::Win)
            && *self.selected == Some(row)
            && self.asks.get(row) != Some(&true);
        if let Some(edit) = &mut self.edit {
            edit.take_row(row, shell);
        } else if let Some(option) = self.options.get(row).filter(|_| !again) {
            *self.selected = Some(row);
            shell.publish((self.on_select)(option.clone()));
        }
        self.marked.set(Some(row));
        *self.taken = true;
    }

    /// The open list laid out at `layout` as a key finds it.
    fn as_open(&self, layout: Layout<'_>) -> Open<'_> {
        let shown = layout.children().next().map(|area| area.bounds().height);
        let row = self.heights.height(1);
        // GTK's page is one row less than the list shows whole (GN-86.2).
        let kept = usize::from(self.rule == Some(Rule::Gtk));
        let page = shown
            .filter(|_| row > 0.0)
            .map(|shown| ((shown / row) as usize).saturating_sub(kept));
        Open {
            texts: self.texts,
            current: self.current.get(),
            marked: self.marked.get(),
            pointed: self.lit.get(),
            selected: *self.selected,
            page: page.unwrap_or_default().max(1),
            keys: self.keys,
        }
    }

    /// What `event` does in a list under `rule` ([`Rule::act`]), a held
    /// key's repeats neither taking a row nor closing it: whether it was
    /// the list's. The Enter that takes a row is, as no source reads it
    /// going on, and a closed GTK field would open the list again with it.
    fn key_by(
        &mut self,
        rule: Rule,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let repeat = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
        );
        let act = rule.act(event, &self.as_open(layout));
        if matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
            self.lit.set(None);
        }
        match act {
            Act::PassOn => return false,
            Act::Stay => {}
            Act::Current(row) | Act::Mark(row) => {
                self.current.set(Some(row));
                if let Act::Mark(_) = act {
                    self.marked.set(Some(row));
                }
                self.reveal(layout, renderer);
                shell.request_redraw();
            }
            Act::Take(row) if !repeat => self.take(row, shell),
            Act::Close if !repeat => self.close(shell),
            Act::Take(_) | Act::Close => {}
            // WinUI's alone ([`Self::key_by_winui`]).
            Act::Choose(_) | Act::Restore | Act::Clear | Act::Commit | Act::Leave => return false,
        }
        shell.capture_event();
        true
    }

    /// Closes the list and sends `on_close` at once, where the open list was
    /// told.
    fn close(&mut self, shell: &mut Shell<'_, Message>) {
        *self.open = false;
        *self.linger = Linger::default();
        if *self.reported {
            *self.reported = false;
            if let Some(message) = self.on_close {
                shell.publish(message.clone());
            }
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// The row `key` (its text `text`) moves the current row to, where it
    /// is one the open list takes ([`row_for_key`]).
    fn moved(&self, key: &keyboard::Key, text: Option<&str>) -> Option<usize> {
        row_for_key(self.texts, self.current.get(), key, text, self.keys, false)
    }
}

/// The row of `texts` `key` (its text `text`) moves the row `current` to,
/// where it is one a list of `keys` takes: Up, Down, with `paging` Page Up
/// and Page Down as Up and Down (a closed drop-down's, K185), and in
/// [`ListKeys::All`] Home, End and a letter, to the next row whose label
/// starts with it; `None` for another key or no rows.
pub(crate) fn row_for_key(
    texts: &[String],
    current: Option<usize>,
    key: &keyboard::Key,
    text: Option<&str>,
    keys: ListKeys,
    paging: bool,
) -> Option<usize> {
    use keyboard::key::Named;
    {
        let last = texts.len().checked_sub(1)?;
        let all = keys == ListKeys::All;
        match key {
            keyboard::Key::Named(Named::ArrowDown) => Some(match current {
                Some(row) => row.saturating_add(1).min(last),
                None => 0,
            }),
            keyboard::Key::Named(Named::PageDown) if paging => Some(match current {
                Some(row) => row.saturating_add(1).min(last),
                None => 0,
            }),
            keyboard::Key::Named(Named::ArrowUp) => Some(match current {
                Some(row) => row.saturating_sub(1),
                None => 0,
            }),
            keyboard::Key::Named(Named::PageUp) if paging => Some(match current {
                Some(row) => row.saturating_sub(1),
                None => 0,
            }),
            keyboard::Key::Named(Named::Home) if all => Some(0),
            keyboard::Key::Named(Named::End) if all => Some(last),
            keyboard::Key::Named(_) => None,
            _ if all => {
                let letter = text?.chars().next().filter(|c| !c.is_control())?;
                let lower: String = letter.to_lowercase().collect();
                let start = match current {
                    Some(row) => row.saturating_add(1),
                    None => 0,
                };
                let count = texts.len();
                (0..count)
                    .filter_map(|step| start.saturating_add(step).checked_rem(count))
                    .find(|&row| {
                        texts
                            .get(row)
                            .is_some_and(|label| label.to_lowercase().starts_with(&lower))
                    })
            }
            _ => None,
        }
    }
}

/// The row of a list of `count` rows that `key` moves the row `current` to,
/// with Shift held where `shift`, as iced's own `ComboBox` moves its list's
/// hovered option (iced_widget 0.14.2 `src/combo_box.rs`, `update`): Up,
/// and Tab with Shift, to the row above, from the first to the last; Down
/// without Shift, and Tab without it, to the row below, from the last to
/// the first; from no row to the first; every press, a held key's repeats
/// too. `None` for another key; `Some(None)` where the list has no rows,
/// whose key iced's list takes all the same.
pub(crate) fn iced_row_for_key(
    count: usize,
    current: Option<usize>,
    key: &keyboard::Key,
    shift: bool,
) -> Option<Option<usize>> {
    use keyboard::key::Named;
    let keyboard::Key::Named(named) = key else {
        return None;
    };
    let up = match named {
        Named::ArrowUp => true,
        Named::Tab => shift,
        Named::ArrowDown if !shift => false,
        _ => return None,
    };
    let Some(last) = count.checked_sub(1) else {
        return Some(None);
    };
    Some(Some(match current {
        None => 0,
        Some(row) if up => {
            if row == 0 {
                last
            } else {
                row.saturating_sub(1)
            }
        }
        Some(row) if row >= last => 0,
        Some(row) => row.saturating_add(1).min(last),
    }))
}

impl<'b, T, Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for ListOverlay<'b, T, Message, Renderer>
where
    T: Clone,
    Message: Clone + 'b,
    Renderer: text::Renderer + svg::Renderer + 'b,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.window.set(bounds);
        let pad = self.look.inset();
        let row_pad = self.text_padding;
        let [top, right, bottom, left] = self.look.room;
        let room = Rectangle {
            x: self.field.x + left,
            y: self.field.y - bottom,
            width: (self.field.width - left - right).max(0.0),
            height: self.field.height + top + bottom,
        };
        let width = if self.look.field_wide {
            room.width
        } else {
            (self.widest + row_pad.left + row_pad.right + pad.left + pad.right).max(room.width)
        };
        let rows = match self.max_rows {
            Some(max) => self.texts.len().min(max as usize),
            None => self.texts.len(),
        };
        let height = self.heights.top(rows) + pad.top + pad.bottom;
        let height = self.look.max_height.map_or(height, |most| height.min(most));
        // A popup is a window of its own, what is in it laid in its size.
        let panel = crate::scale::on_window(
            place(room, Size::new(width, height), bounds),
            crate::scale::current(),
            self.look.popup_placement,
        );
        let inner = Size::new(
            (panel.width - pad.left - pad.right).max(0.0),
            (panel.height - pad.top - pad.bottom).max(0.0),
        );
        let area = self.element.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, inner),
        );
        let node = layout::Node::with_children(
            panel.size(),
            vec![area.move_to(Point::new(pad.left, pad.top))],
        )
        .move_to(panel.position());
        let lines = [self.look.line; 4];
        self.frame.set(inside(panel, off_the_line(lines, lines)));
        if *self.reveal {
            *self.reveal = false;
            self.reveal(Layout::new(&node), renderer);
        }
        node
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let bounds = layout.bounds();
        if let Some(offset) = super::scroll::offset_of(self.tree) {
            self.scrolled.set(offset);
        }
        let cursor = if *self.open {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        // A layer of its own: the texts of a leaving list lie under an open
        // one's panel.
        let window = Rectangle::with_size(self.window.get());
        let down = bounds.center_y() >= self.field.center_y();
        let cut = (self.look.comings).cut(*self.open, self.hidden, down);
        let seen = cut.map_or(bounds, |cut| cut.seen(bounds, bounds, Vector::ZERO));
        unroll::drawn(cut, renderer, bounds, window, |renderer| {
            with_opacity(self.opacity, || {
                crate::scale::with_widget(bounds, || {
                    paint_part(renderer, bounds, &self.look.panel);
                });
                if let Some(area) = layout.children().next() {
                    let style = renderer::Style {
                        text_color: ink(style.text_color),
                    };
                    self.element
                        .as_widget()
                        .draw(self.tree, renderer, theme, &style, area, cursor, &seen);
                }
            });
        });
    }

    fn index(&self) -> f32 {
        overlay_index(*self.open)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(area) = layout.children().next().filter(|_| *self.open) {
            self.element
                .as_widget_mut()
                .operate(self.tree, area, renderer, operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        use keyboard::key::Named;
        if !*self.open {
            return;
        }
        self.last_key.hear(event);
        let bounds = layout.bounds();
        match self.linger.see(event, self.look.linger, shell) {
            Lingers::Not => {}
            Lingers::Stays => {
                if let Event::Window(window::Event::RedrawRequested(_)) = event
                    && let Some(area) = layout.children().next()
                {
                    let none = mouse::Cursor::Unavailable;
                    self.element.as_widget_mut().update(
                        self.tree, event, area, none, renderer, clipboard, shell, &bounds,
                    );
                }
                return;
            }
            Lingers::Ends => {
                self.close(shell);
                return;
            }
        }
        let keyed = match self.rule {
            Some(Rule::Win) => self.key_by_winui(event, layout, renderer, shell),
            Some(rule) => self.key_by(rule, event, layout, renderer, shell),
            None => false,
        };
        if keyed {
            return;
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            text,
            repeat,
            modifiers,
            ..
        }) = event
            && (self.qt_keys || self.follows_the_focus)
        {
            // Where the theme states no combo box model, the editable combo
            // box's open list takes the keys iced's own `ComboBox` gives its
            // list, as it moves by them ([`iced_row_for_key`]), and the
            // drop-down's none, as iced's `PickList`'s menu takes none.
            if !self.qt_keys
                && !matches!(key, keyboard::Key::Named(Named::Enter))
                && let Some(row) =
                    iced_row_for_key(self.texts.len(), self.current.get(), key, modifiers.shift())
            {
                if row.is_some() {
                    self.current.set(row);
                    self.reveal(layout, renderer);
                }
                shell.request_redraw();
                shell.capture_event();
                return;
            }
            let handled = match key {
                _ if !self.qt_keys && !matches!(key, keyboard::Key::Named(Named::Enter)) => false,
                // Enter and Return choose the current row and close. Where
                // the theme says so they still reach the window, as Qt's
                // popup passes them on to its combo box's parent (K185),
                // but for a row that asks the application for something:
                // what that opens has to find the window as it was. One
                // that chose no row is the list's.
                keyboard::Key::Named(Named::Enter) => {
                    if !repeat && let Some(row) = self.current.get() {
                        self.take(row, shell);
                        if self.enter_passes && self.asks.get(row) != Some(&true) {
                            return;
                        }
                    }
                    true
                }
                keyboard::Key::Named(Named::Escape) => {
                    if !repeat {
                        self.close(shell);
                    }
                    true
                }
                _ => match self.moved(key, text.as_deref()) {
                    Some(row) => {
                        if !repeat {
                            self.current.set(Some(row));
                            self.reveal(layout, renderer);
                            shell.request_redraw();
                        }
                        true
                    }
                    None => false,
                },
            };
            if handled {
                shell.capture_event();
                return;
            }
        }
        if let Some(area) = layout.children().next() {
            self.element.as_widget_mut().update(
                self.tree, event, area, cursor, renderer, clipboard, shell, &bounds,
            );
        }
        if let Some(row) = self.chosen.take() {
            if self.look.linger.is_some() && self.keys == ListKeys::All {
                self.publish(row, shell);
                self.linger.begin(shell);
            } else {
                self.take(row, shell);
            }
            shell.capture_event();
            return;
        }
        // A press beside the list of GTK's editable box shuts it and reaches
        // nothing else (GN-92.24); another button's, which is not measured,
        // shuts it and goes on.
        let used_up = if self.rule == Some(Rule::Gtk) && self.keys == ListKeys::Arrows {
            matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            )
        } else {
            cursor.is_over(self.field)
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if self.arrow.is_some_and(|arrow| cursor.is_over(arrow)) => {}
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if !cursor.is_over(bounds)
                    && !(self.follows_the_focus && cursor.is_over(self.field)) =>
            {
                self.close(shell);
                // A press on the field closes the list and opens nothing.
                if used_up {
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::Unfocused) if !self.follows_the_focus => {
                self.close(shell);
            }
            // The wheel over WinUI's open list scrolls nothing outside it
            // (E61).
            Event::Mouse(mouse::Event::WheelScrolled { .. })
                if self.rule == Some(Rule::Win) && cursor.is_over(bounds) =>
            {
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        match layout.children().next().filter(|_| *self.open) {
            Some(area) => self
                .element
                .as_widget()
                .mouse_interaction(self.tree, area, cursor, &bounds, renderer),
            None => mouse::Interaction::default(),
        }
    }
}

/// The drop-down's own state.
struct State<P: text::Paragraph> {
    /// The left button went down on the field and is held.
    pressed: bool,
    focus: Focus,
    /// The field's label: the chosen option's, or the placeholder.
    label: Label<P>,
    /// Each option's text and the placeholder, shaped to measure the
    /// field's width.
    measured: Vec<paragraph::Plain<P>>,
    /// Each of [`Self::measured`]'s widths as Qt gives a text
    /// ([`bounding::text_width`]), `None` inside where it cannot be read
    /// so; measured once where the theme states `combo_box.text_end_room`,
    /// and again as its paragraph changes.
    widths: Vec<Option<Option<f32>>>,
    /// The scale [`Self::widths`] were measured at: the one a
    /// [`crate::widgets::window_scale`] round the drop-down states while it
    /// lays it out ([`crate::scale::current`]), 1 without one.
    measured_at: Option<f32>,
    /// The state the field was last drawn in: open, pointer, focus.
    drawn: Option<(bool, usize, usize)>,
    /// The field's box's change of look.
    fade: PartFade,
    list: ListState<P>,
}

impl<P: text::Paragraph> State<P> {
    fn new() -> Self {
        Self {
            pressed: false,
            focus: Focus::default(),
            label: Label::default(),
            measured: Vec::new(),
            widths: Vec::new(),
            measured_at: None,
            drawn: None,
            fade: PartFade::default(),
            list: ListState::new(),
        }
    }

    /// The focus's index into [`FOCUS`].
    fn focus_index(&self) -> usize {
        let f = self.focus;
        match (f.field && f.window, f.by_key) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        }
    }
}

/// A drop-down in the theme's look: a combo box that is a button, which
/// opens a list of `options` to choose one from.
///
/// The field is `combo_box.field` with `combo_box.label` in each state (at
/// rest, hovered, pressed, open, focused, disabled), drawn by the crate's
/// part painter with the shadows the state has, the label shortened with
/// "…" where it is longer than the room before the arrow's column
/// (`combo_box.arrow_area_width`); the arrow is `marks.arrow` at
/// `combo_box.chevron`'s size and stroke, in its colour of the state,
/// centred in the column, else iced's chevron glyph. From right to left the
/// arrow stands at the left, the label and the rows' texts at the right.
/// The field's box and a row's highlight go to another state's fill and line
/// by the fades `combo_box.field` and `combo_box.item` state, else by their
/// transition; all else of them changes at once. The field stands `combo_box.field(NONE).margin` inside the drop-down's
/// box, none where unstated, as Breeze draws a plain `QComboBox`'s frame 1
/// inside its widget (kde-more.md K250, K254); the whole box takes the
/// pointer. It takes the focus as
/// iced's widgets do, by the Tab key too where `button.takes_tab` is not
/// `false`, draws the theme's ring while it holds it, and opens
/// on a press, Space, Alt+Down and F4, as Qt's combo box that is not
/// editable does. Closed, Up, Down, Page Up, Page Down, Home, End and a
/// letter choose another option without opening the list; Enter and Return
/// pass on to the window.
///
/// The list is `combo_box.list`'s panel, its rows `combo_box.item` (the
/// list's highlight and row where the item states nothing), their text at
/// `combo_box.row_padding` from the row's outer edge, scrolling past
/// `combo_box.max_rows` rows, as wide as the field; where the theme states
/// no list, the menu's panel and items, as wide as the widest row. It opens
/// below the field where it fits, else above, else on the side with more
/// room; the pointer, Up, Down, Home, End and a letter move the current
/// row, Enter, Return or a click takes it (Enter and Return still pass on
/// to the window where `combo_box.list_enter_reaches_parent` is true, but
/// for a row of [`Self::asks`]), Space does nothing, Escape and a press
/// elsewhere close the list.
///
/// Those are the keys and presses of `combo_box.interaction` `QComboBox`.
/// Under `GtkDropDown` the list opens at the release of a press, Space and
/// Enter; its first row has the focus, whatever is chosen, and is drawn as
/// the others until the pointer lights one. The arrows, Home, End, the page
/// keys and Space mark a row of the list, Tab moves the focus alone, and
/// Enter takes the marked row, or the one the pointer went to since the last
/// key; the model has no part for that mark, so none is drawn. Escape closes
/// the list, which keeps its mark to the next opening. Up and Down on the
/// closed box go on to the application, which moves its focus by them as
/// GTK's window does, or not.
/// Under `NsPopUpButton` it opens at the press, Space, Down and Alt+Down on
/// the chosen row; Down and Up move the current row, a letter to the first
/// row that begins with it, Enter takes it and Escape closes the list. Any
/// other key does nothing in the open list and goes on from the closed box,
/// and every key goes on where none is stated.
///
/// Under `WinUiComboBox` it opens at the release of a press, by Enter,
/// Space, F4, Alt+Down and Alt+Up, on the chosen row, the first where none
/// is. Closed, Down, Up, Home, End, a letter and, with the pointer over it,
/// the wheel choose another option at once, the letters typed within a
/// second of each other as one word. Open, Down, Up, Home, End and the page
/// keys move the focused row, which the pointer's does not change, Enter and
/// Space take it, a letter chooses a row at once and leaves the list open,
/// Escape brings back the option chosen at the opening, and F4, Alt+Up,
/// Alt+Down and Tab close the list, Tab going on to the window; Ctrl with
/// Enter or Space on the chosen row clears the choice ([`Self::on_clear`])
/// and leaves the list open.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// text and svgs.
pub struct DropDown<'a, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    options: &'a [T],
    texts: Vec<String>,
    selected: Option<usize>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    placeholder: String,
    width: Length,
    enabled: bool,
    id: Option<widget::Id>,
    font: Option<Renderer::Font>,
    backdrop: Option<Color>,
    on_open: Option<Message>,
    on_close: Option<Message>,
    on_clear: Option<Message>,
    /// Each option's colour, where the drop-down is a colour combo box.
    swatches: Vec<Option<Color>>,
    /// Whether each option's text stands over its colour.
    texted: Vec<bool>,
    /// Whether each option asks the application for something.
    asking: Vec<bool>,
    /// Each option's icon in the open list, and its size there, known once
    /// laid out.
    icons: Vec<Option<Icon>>,
    icon_sizes: Vec<Size>,
    /// The colour the field shows while no option is selected.
    color: Option<Color>,
    look: Box<DropDownLook>,
}

impl<'a, T, Message, Renderer> DropDown<'a, T, Message, Renderer>
where
    T: ToString + PartialEq + Clone,
    Renderer: text::Renderer + svg::Renderer,
{
    /// A drop-down of the theme `r` over `options`, showing `selected`,
    /// sending `on_select` of the option taken.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the field, its ring, the
    /// list's panel, its rows or its scroll bars in a form iced cannot
    /// draw, or fades a disabled combo box and states no
    /// `colors.window.background` to fade it over; and where it states a
    /// `combo_box.text_end_room` that is not finite or is narrower than the
    /// field's trailing padding and the arrow's column, which would lay the
    /// widest option under the arrow (than the padding alone where the
    /// column waits for the renderer's text size: the theme states neither
    /// the column, the arrow's nor the label's size).
    pub fn new(
        r: &ResolvedTheme,
        options: &'a [T],
        selected: Option<&T>,
        on_select: impl Fn(T) -> Message + 'a,
    ) -> Mapped<Self> {
        let mut look = Box::new(drop_down_look(r)?);
        look.margin = field_margin(r)?;
        // Its arrow alone: an editable combo box's is the theme's.
        if let Some(shape) = &r.combo_box.chevron_shape {
            let chevron = r.combo_box.chevron(WidgetState::NONE);
            look.arrow = Written::of(shape, &chevron, Turn::Down).ok();
        }
        if look.fade.is_some_and(|(_, window)| window.is_none()) {
            return Err(crate::Unmapped("colors.window.background"));
        }
        room_after_text(&look)?;
        Ok(Self {
            options,
            texts: options.iter().map(ToString::to_string).collect(),
            selected: selected.and_then(|chosen| options.iter().position(|o| o == chosen)),
            on_select: Box::new(on_select),
            placeholder: String::new(),
            width: Length::Shrink,
            enabled: true,
            id: None,
            font: None,
            backdrop: None,
            on_open: None,
            on_close: None,
            on_clear: None,
            swatches: Vec::new(),
            texted: Vec::new(),
            asking: Vec::new(),
            icons: Vec::new(),
            icon_sizes: Vec::new(),
            color: None,
            look,
        })
    }

    /// Makes it a colour combo box (KDE's `KColorCombo`): an option that
    /// `colour` gives a colour is shown as a box of it, in the field in
    /// place of its label and in its row of the list in place of its text.
    /// The box is `combo_box.swatch`'s: in the field the label's room moved
    /// in by `field_inset`, in a row `row_inset` from the row's edge on
    /// every side, the row as high as the text's line and twice that, the
    /// corners `radius`.
    ///
    /// Its rows, a text's too, are then a list's: `list.highlight` under the
    /// box, `highlight_margin` inside the row, for the current row, the row
    /// under the pointer and both, with `list.item_label`'s colour; an
    /// option with no colour shows its text `row_inset` and `text_inset`
    /// from the row's left and top, in both reading directions; the list
    /// shows `max_rows` rows.
    ///
    /// Where the theme states no swatch, the box fills the label's room, the
    /// field's own padding short of the arrow's column, and the row's
    /// content room, square, and the rows are another drop-down's.
    #[must_use]
    pub fn swatches(mut self, colour: impl Fn(&T) -> Option<Color>) -> Self {
        self.swatches = self.options.iter().map(colour).collect();
        self
    }

    /// The options whose text their rows show over the colour's box as well:
    /// a "Custom…" row, which opens the application's own colour dialog and
    /// then has the colour chosen there. The text is black or white as
    /// `combo_box.swatch`'s `text_on` gives it for the colour, the row's own
    /// where the theme states no swatch.
    #[must_use]
    pub fn swatch_texts(mut self, over: impl Fn(&T) -> bool) -> Self {
        self.texted = self.options.iter().map(over).collect();
        self
    }

    /// The options that ask the application for something, as a "Custom…" row
    /// opens its colour dialog ([`Self::swatch_texts`] marks only how such a
    /// row looks): the Enter that takes one in the open list never passes on
    /// to the window, so it doesn't accept the dialog the drop-down stands
    /// in.
    #[must_use]
    pub fn asks(mut self, asks: impl Fn(&T) -> bool) -> Self {
        self.asking = self.options.iter().map(asks).collect();
        self
    }

    /// The icon before an option's text in the open list, where `icon` gives
    /// one: `combo_box.item_icon` at the row's state, for what that leaves
    /// unstated `list.item_icon` and `list.icon_size` (else the svg's own
    /// size), one of a single colour that neither colours in the row's text
    /// colour; `combo_box.item_icon_text_gap` from the text, else
    /// `list.icon_text_gap`; its row as high as the larger of the icon and
    /// the text's line and `combo_box.item_icon_room`, in the row's padding
    /// (kde-more.md K993, K1282). The field shows the chosen option's text
    /// alone. A colour combo box ([`Self::swatches`]) shows no icons.
    #[must_use]
    pub fn row_icon(mut self, icon: impl Fn(&T) -> Option<Icon>) -> Self {
        self.icons = self.options.iter().map(icon).collect();
        self
    }

    /// The colour the field of a colour combo box shows while no option is
    /// selected: one that is in no row.
    #[must_use]
    pub fn swatch_shown(mut self, color: Option<Color>) -> Self {
        self.color = color;
        self
    }

    /// The message sent when the list opens, as iced's
    /// `PickList::on_open`.
    #[must_use]
    pub fn on_open(mut self, message: Message) -> Self {
        self.on_open = Some(message);
        self
    }

    /// The message sent when the list closes, however it closes: by a row
    /// taken, Escape, a press elsewhere or the focus lost.
    #[must_use]
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }

    /// The message sent when Ctrl with Enter or Space on the chosen row of
    /// the open list clears the choice, as it does under
    /// `combo_box.interaction` `WinUiComboBox`: the application then shows
    /// no option as selected. The list stays open. Without one those keys do
    /// nothing; no other interaction clears the choice.
    #[must_use]
    pub fn on_clear(mut self, message: Message) -> Self {
        self.on_clear = Some(message);
        self
    }

    /// The text shown while nothing is chosen, in
    /// `combo_box.placeholder`'s colour in each state (kde-breeze #707d8a,
    /// K820), else `input.placeholder(NONE)`'s; in a disabled drop-down in
    /// `DISABLED`'s, which is dimmed where it is the one at rest.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The field's width; where unset, its leading padding, the widest
    /// option or placeholder as Qt measures a text (K251, its glyphs' boxes
    /// in whole pixels on a pen in 1/64 px, read from the font; their
    /// advance where it cannot be read so: a renderer whose paragraph is
    /// not iced's own, a fallback face, right-to-left text; with no
    /// options, at least 7 times the advance of "x" in whole pixels) and
    /// `combo_box.text_end_room` (K250), and where the theme states no such
    /// room, as iced's `PickList`: the widest option, the padding and the
    /// arrow's column.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Whether the drop-down takes the pointer and the keys; a disabled one
    /// is drawn `combo_box.field(DISABLED)`, opens nothing and is no Tab
    /// stop.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The id by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The text's font; the renderer's default where unset.
    #[must_use]
    pub fn font(mut self, font: Renderer::Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The opaque colour under the drop-down, over which a disabled one is
    /// faded where `combo_box.disabled_opacity` is below 1; the window's,
    /// `colors.window.background`, where unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }
}

impl<T, Message, Renderer> DropDown<'_, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    fn size(&self, renderer: &Renderer) -> f32 {
        match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        }
    }

    fn row_size(&self, renderer: &Renderer) -> f32 {
        match self.look.list.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        }
    }

    fn font_of(&self, renderer: &Renderer) -> Renderer::Font {
        self.font.unwrap_or_else(|| renderer.default_font())
    }

    /// The pointer's index into [`POINTER`].
    fn pointer(&self, state: &State<Renderer::Paragraph>, over: bool) -> usize {
        match (state.pressed, over) {
            (true, _) => 2,
            (false, true) => 1,
            (false, false) => 0,
        }
    }

    /// Chooses the option of row `row`, where another is chosen. Another
    /// event before the application's next view goes on from it.
    fn choose(&mut self, row: usize, shell: &mut Shell<'_, Message>)
    where
        T: Clone,
    {
        if self.selected != Some(row)
            && let Some(option) = self.options.get(row)
        {
            self.selected = Some(row);
            shell.publish((self.on_select)(option.clone()));
        }
    }

    fn open(&self, state: &mut State<Renderer::Paragraph>, renderer: &Renderer) {
        let size = self.row_size(renderer);
        let line = self.look.row_line(size);
        let current = match self.look.rule {
            Some(rule) => rule.current_at_opening(self.selected),
            None => self.selected,
        };
        state.list.mark(self.selected);
        state.list.opened_on =
            (self.selected).and_then(|row| self.texts.get(row).map(|text| (row, text.clone())));
        state
            .list
            .open_on(current, &self.texts, self.font_of(renderer), size, line);
    }
}

impl<T, Message, Renderer> Widget<Message, Theme, Renderer> for DropDown<'_, T, Message, Renderer>
where
    T: Clone,
    Message: Clone,
    Renderer: text::Renderer + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph>::new())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.icon_sizes = (self.icons.iter())
            .map(|icon| match icon {
                Some(icon) => {
                    let own = renderer.measure_svg(&icon.handle);
                    let own = Size::new(own.width as f32, own.height as f32);
                    self.look.list.icons.size(own)
                }
                None => Size::ZERO,
            })
            .collect();
        let size = self.size(renderer);
        let line = self.look.line_box(size);
        let font = self.font_of(renderer);
        let pad = self.look.padding;
        let column = self.look.column(size);
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let contents = self
            .texts
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(self.placeholder.as_str()));
        let count = self.texts.len().saturating_add(1);
        state.measured.resize_with(count, paragraph::Plain::default);
        state.widths.resize(count, None);
        // Qt measures a text at the scale it is drawn at (K251).
        let scale = crate::scale::current();
        if state.measured_at != Some(scale) {
            state.widths.fill(None);
            state.measured_at = Some(scale);
        }
        let mut widest: f32 = 0.0;
        // K250's widest text, each as Qt measures it (K251) where the theme
        // measures as `QFontMetrics` does, else its advance.
        let mut widest_qt: f32 = 0.0;
        let texts = state.measured.iter_mut().zip(state.widths.iter_mut());
        for ((plain, qt), content) in texts.zip(contents) {
            if plain.update(line_text(content, size, line, font)) {
                *qt = None;
            }
            if self.look.text_end_room.is_none() || !self.look.qt_metrics {
                *qt = None;
            } else if qt.is_none() {
                *qt = Some(bounding::text_width(plain.raw(), scale));
            }
            // In a face Qt's measure cannot be read from, whole pixels all
            // the same: the list, a popup on whole pixels, ends where the
            // field does.
            let own = match self.look.whole_pixels {
                true => plain.min_width().ceil(),
                false => plain.min_width(),
            };
            widest = widest.max(own);
            widest_qt = widest_qt.max(qt.flatten().unwrap_or(own));
        }
        let [min_width, min_height] = self.look.min;
        let leading = if self.look.rtl { pad.right } else { pad.left };
        let width = match self.look.text_end_room {
            Some(room) if self.texts.is_empty() && self.look.qt_metrics => {
                // Qt's text of no rows where the theme measures as
                // `QFontMetrics` does: 7 times the advance of "x", in whole
                // pixels (K250, K762).
                let x = <Renderer::Paragraph as text::Paragraph>::with_text(line_text(
                    "x", size, line, font,
                ));
                let x = text::Paragraph::min_width(&x).round();
                leading + widest_qt.max(7.0 * x) + room
            }
            Some(room) => leading + widest_qt + room,
            None => widest + pad.left + pad.right + column,
        };
        let mut intrinsic = Size::new(width, line + pad.top + pad.bottom);
        if let Some(width) = min_width {
            intrinsic.width = intrinsic.width.max(width);
        }
        if let Some(height) = min_height {
            intrinsic.height = intrinsic.height.max(height);
        }
        let margin = self.look.margin;
        let intrinsic = Size::new(intrinsic.width + margin.x(), intrinsic.height + margin.y());
        let bounds = limits.resolve(self.width, Length::Shrink, intrinsic);
        let room = (bounds.width - margin.x() - pad.left - pad.right - column).max(0.0);
        let shown = match self.selected.and_then(|i| self.texts.get(i)) {
            Some(text) => text.as_str(),
            None => self.placeholder.as_str(),
        };
        let _ = state.label.update(line_text(shown, size, line, font), room);
        layout::Node::new(bounds)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.enabled
            && let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && (self.look.takes_tab || state.focus.field)
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        use keyboard::key::Named;
        let bounds = layout.bounds();
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        state
            .focus
            .see(event, &[rings_stay(self.look.rings)], shell);
        if let Event::Window(window_event) = event {
            state.focus.window_event(window_event);
        }
        if !self.enabled {
            state.focus.unfocus();
            state.pressed = false;
            if state.list.open {
                state.list.close();
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
        let over = cursor.is_over(bounds);
        let at_release = self.look.rule.is_some_and(Rule::opens_at_release);
        if state.list.keeps_escape(event, state.focus.field) && !shell.is_event_captured() {
            shell.capture_event();
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if !over {
                    state.focus.unfocus();
                } else if self.enabled && !shell.is_event_captured() {
                    state.focus.focus();
                    state.pressed = true;
                    if state.list.open {
                        state.list.close();
                    } else if !at_release {
                        self.open(state, renderer);
                    }
                    shell.invalidate_layout();
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                let pressed = std::mem::take(&mut state.pressed);
                if at_release && pressed && over && !lost && !state.list.open {
                    self.open(state, renderer);
                    shell.invalidate_layout();
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. })
                if self.enabled
                    && state.focus.field
                    && !state.list.open
                    && !shell.is_event_captured()
                    && (self.look.rule).is_some_and(|rule| rule.opens(event, ListKeys::All)) =>
            {
                if !repeat {
                    self.open(state, renderer);
                    shell.invalidate_layout();
                }
                shell.capture_event();
            }
            // Closed, as WinUI's combo box (E56, E57, E61).
            Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. })
                if self.enabled
                    && self.look.rule == Some(Rule::Win)
                    && state.focus.field
                    && !state.list.open
                    && !shell.is_event_captured() =>
            {
                let does = winui::closed(
                    event,
                    &self.texts,
                    self.selected,
                    ListKeys::All,
                    &mut state.list.word,
                    Instant::now(),
                );
                if does != OnClosed::PassOn {
                    shell.capture_event();
                }
                match does {
                    OnClosed::Open if !repeat => {
                        self.open(state, renderer);
                        shell.invalidate_layout();
                    }
                    OnClosed::Choose(row) => self.choose(row, shell),
                    OnClosed::Open | OnClosed::Stay | OnClosed::PassOn => {}
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if self.enabled
                    && self.look.rule == Some(Rule::Win)
                    && state.focus.field
                    && over
                    && !shell.is_event_captured() =>
            {
                // With the list open it is used up, nothing chosen (E122).
                if state.list.open {
                    shell.capture_event();
                } else if let Some(to) = winui::wheeled(*delta, self.texts.len(), self.selected) {
                    if let Some(row) = to {
                        self.choose(row, shell);
                    }
                    shell.capture_event();
                }
            }
            // Closed, as Qt's combo box that is not editable (K185): Space,
            // Alt+Down and F4 open the list; Up, Down, Page Up, Page Down,
            // Home, End and a letter choose another option without opening
            // it; Enter and Return do nothing and pass on.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                repeat,
                ..
            }) if self.enabled
                && self.look.qt_keys
                && state.focus.field
                && !state.list.open
                && !shell.is_event_captured() =>
            {
                let opens = matches!(key, keyboard::Key::Named(Named::Space | Named::F4))
                    || (modifiers.alt() && *key == keyboard::Key::Named(Named::ArrowDown));
                if opens {
                    if !repeat {
                        self.open(state, renderer);
                        shell.invalidate_layout();
                    }
                    shell.capture_event();
                } else if (!modifiers.alt() || *key == keyboard::Key::Named(Named::ArrowUp))
                    && let Some(row) = row_for_key(
                        &self.texts,
                        self.selected,
                        key,
                        text.as_deref(),
                        ListKeys::All,
                        true,
                    )
                {
                    // A held key moves on every repeat, as Qt's does.
                    self.choose(row, shell);
                    shell.capture_event();
                }
            }
            _ => {}
        }
        if state.list.open && !state.focus.field {
            state.list.close();
            shell.invalidate_layout();
        }
        state.list.appear(&self.look.list.comings, event, shell);
        if state.list.open != state.list.reported {
            state.list.reported = state.list.open;
            let message = if state.list.reported {
                &self.on_open
            } else {
                &self.on_close
            };
            if let Some(message) = message {
                shell.publish(message.clone());
            }
        }
        let drawn = (
            state.list.open,
            self.pointer(state, over),
            state.focus_index(),
        );
        (state.focus).come_and_go(event, &[rings_stay(self.look.rings)], shell);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let (open, pointer, focus) = drawn;
            let shown = DropDownLook::field_state(self.enabled, open, pointer, focus);
            let moves = self.look.field_moves.as_ref();
            if state.fade.frame(moves, shown, *now) {
                shell.request_redraw();
            }
            state.drawn = Some(drawn);
        } else if state.drawn.is_some_and(|last| last != drawn) {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        let pointer = self.pointer(state, cursor.is_over(layout.bounds()));
        let bounds = field_in(layout.bounds(), self.look.margin);
        let focus = if self.enabled { state.focus_index() } else { 0 };
        let Some(look) =
            self.look
                .field(self.enabled, state.list.open, pointer, focus, self.backdrop)
        else {
            return;
        };
        let shown = DropDownLook::field_state(self.enabled, state.list.open, pointer, focus);
        let moves = self.look.field_moves.as_ref();
        let way = (state.fade).look(moves, shown, |x| self.look.box_in(x, self.backdrop));
        crate::scale::with_widget(layout.bounds(), || {
            paint_part(renderer, bounds, way.as_ref().unwrap_or(&look.field));
        });
        let size = self.size(renderer);
        let line = self.look.line_box(size);
        let pad = self.look.padding;
        let column = self.look.column_in(bounds, size);
        let chosen = self.selected.is_some_and(|i| i < self.texts.len());
        let text = match (chosen, look.label, look.placeholder) {
            (true, Some(color), _) | (false, _, Some(color)) => ink(color),
            _ => style.text_color,
        };
        // The label's room ends the field's stated trailing padding before
        // a column `combo_box.arrow_inset` places, else at the column.
        let (lead, trail) = match self.look.arrow_inset {
            Some((_, Some(pad))) => (column.x - pad, column.x + column.width + pad),
            _ => (column.x, column.x + column.width),
        };
        let (from, to) = if self.look.rtl {
            (trail, bounds.x + bounds.width - pad.right)
        } else {
            (bounds.x + pad.left, lead)
        };
        let room = Rectangle {
            x: from,
            width: (to - from).max(0.0),
            ..bounds
        };
        let colour = match self.selected {
            Some(i) => self.swatches.get(i).copied().flatten(),
            None => self.color,
        };
        if let Some(colour) = colour {
            let label_room = Rectangle {
                y: bounds.y + pad.top,
                height: (bounds.height - pad.top - pad.bottom).max(0.0),
                ..room
            };
            let (inset, radius) = match (&self.look.swatch, self.look.arrow_inset) {
                (Some(SwatchLook { swatch, .. }), _) => (swatch.field_inset, swatch.radius),
                // The room ends the padding before the column already.
                (None, Some((_, Some(_)))) => (Edges::ZERO, 0.0),
                (None, _) if self.look.rtl => (Edges::new(0.0, 0.0, 0.0, pad.left), 0.0),
                (None, _) => (Edges::new(0.0, pad.right, 0.0, 0.0), 0.0),
            };
            fill_swatch(renderer, label_room, inset, radius, colour);
        } else {
            renderer.fill_paragraph(
                state.label.paragraph(),
                Point::new(
                    text_start(room, &state.label, self.look.rtl),
                    line_top(self.look.baseline, bounds.center_y(), line),
                ),
                text,
                room,
            );
        }
        let label = match look.label {
            Some(color) => ink(color),
            None => style.text_color,
        };
        let column = match &look.arrow_button {
            Some(button) => button.paint(renderer, column),
            None => column,
        };
        draw_arrow(renderer, &self.look, column, look.arrow, label, size);
        let focus = Focus {
            field: state.focus.field && self.enabled,
            ..state.focus
        };
        let (ring, key_ring) = self.look.rings;
        if let Some(ring) = focus.shown(ring, key_ring) {
            for (quad, background) in [ring.quad(bounds), ring.inner_quad(bounds)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let size = self.row_size(renderer);
        let font = self.font_of(renderer);
        let state = state_mut::<State<Renderer::Paragraph>>(tree)?;
        if !self.enabled && state.list.open {
            state.list.close();
        }
        if !state.list.is_shown(&self.look.list.comings) {
            return None;
        }
        let list = ListOverlay::new(
            &mut state.list,
            &self.look,
            moved(field_in(layout.bounds(), self.look.margin), translation),
            (self.options, &mut self.selected),
            &self.texts,
            Swatches {
                colours: &self.swatches,
                texted: &self.texted,
                icons: RowIcons {
                    icons: &self.icons,
                    sizes: &self.icon_sizes,
                },
            },
            &*self.on_select,
            self.on_close.as_ref(),
            size,
            font,
            ListKeys::All,
            &self.asking,
        )
        .on_clear(self.on_clear.as_ref());
        Some(overlay::Element::new(Box::new(list)))
    }
}

impl<'a, T, Message, Renderer> From<DropDown<'a, T, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    T: Clone + 'a,
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn from(drop_down: DropDown<'a, T, Message, Renderer>) -> Self {
        Element::new(drop_down)
    }
}
