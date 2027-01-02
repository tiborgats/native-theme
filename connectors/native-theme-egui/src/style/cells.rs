//! What the role cells (`roles`, `derived::apply_role`) read: each value `None` where the
//! theme states none, so that the cell keeps what it holds there (0.8.0 spec §10, rule 0);
//! `mapping::build::cell_source` fills it from the 0.8.0 model's homes.

use super::base::{ButtonStates, Read, Sides};
use super::frames::SurfaceSource;
use super::line::LineAlign;
use super::states::{Edge, StateLine};
use crate::convert::{Rgba, padding_with_line};

/// A border with the places a note names its corner radius and line width by, and where its
/// stroke lies.
pub(crate) struct Outline {
    pub edge: Edge,
    pub paths: [&'static str; 2],
    pub align: LineAlign,
}

/// A panel's separator line (`noninteractive.bg_stroke`): its colour and width, with the place
/// a note names the width by.
pub(crate) struct PanelEdge {
    pub color: Option<Rgba>,
    pub width: Read<f32>,
}

/// The line a bar's frame draws where it draws its stated stroke
/// (`mapping::build::bar_frame_draws`), in logical pixels as stated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FrameLine {
    /// The frame's outline, on every side, this wide.
    Outline(f32),
    /// The sided lines the install plugin draws, above and below: each side's width, `None`
    /// where it has none.
    Sides([Option<f32>; 2]),
}

/// A text colour and its size, scaled by the text scale.
pub(crate) struct Text {
    pub color: Option<Rgba>,
    pub size: Read<f32>,
}

pub(crate) struct ButtonCell {
    pub states: ButtonStates,
    pub pressed_label: Option<Rgba>,
    pub primary_fill: Option<Rgba>,
    pub primary_text: Option<Rgba>,
    pub min_height: Read<f32>,
    pub icon_gap: Read<f32>,
    pub padding: Sides,
    pub disabled_opacity: Read<f32>,
    pub size: Read<f32>,
}

pub(crate) struct MenuCell {
    pub hover_fill: Read<Rgba>,
    /// The item label at rest and hovered.
    pub text: [Option<Rgba>; 2],
    /// The item's shortcut text at rest.
    pub shortcut: Option<Rgba>,
    pub outline: Outline,
    /// The hovered item's outline.
    pub hover_border: Option<StateLine>,
    /// The menu bar title's horizontal and vertical padding, reported here where not finite.
    pub bar_padding: [Read<f32>; 2],
    /// The menu bar title's fill under the pointer and open.
    pub bar_fill: [Option<Rgba>; 2],
    /// The menu bar title's text under the pointer and open.
    pub bar_text: [Option<Rgba>; 2],
    /// The menu bar title's text at rest.
    pub bar_rest_text: Option<Rgba>,
    /// The menu bar title's line under the pointer and open, where a rule states it.
    pub bar_line: [Option<StateLine>; 2],
    /// The menu bar title's corners.
    pub bar_radius: Option<f32>,
    /// Whether the theme states any look of a menu bar title in any state (a fill, a line,
    /// corners or a label colour; a padding is no look): what it leaves unstated of one is then
    /// egui's own, else the menu row's.
    pub bar_own: bool,
    pub separator: Option<Rgba>,
    pub padding: Sides,
    pub row_height: Read<f32>,
    pub min_row_height: Read<f32>,
    /// The popup's frame: `menu.panel(NONE)`'s line, corners and padding, each property and
    /// side `popover.panel`'s where the menu states none.
    pub frame: SurfaceSource,
    pub icon_gap: Read<f32>,
    pub size: Read<f32>,
}

/// One state of a list's row: its fill, its line and its corners, each where stated.
#[derive(Clone, Copy)]
pub(crate) struct RowLook {
    pub fill: Read<Rgba>,
    pub line: Option<StateLine>,
    pub radius: Read<f32>,
}

/// The open list of a drop-down (`Role::ComboBoxList`).
pub(crate) struct ComboBoxListCell {
    /// `combo_box.list(NONE)` alone, whose fill and shadow the list takes where it states them.
    pub own: SurfaceSource,
    /// Its line, corners and padding: `combo_box.list(NONE)`'s, each property and side
    /// `menu.panel(NONE)`'s, then `popover.panel`'s, where the list states none.
    pub frame: SurfaceSource,
    /// The current row: `combo_box.item(HOVER)`.
    pub hovered: RowLook,
    /// The current row pressed: `combo_box.item(HOVER|PRESSED)`.
    pub pressed: RowLook,
    /// The chosen row's fill: `combo_box.item(SELECTED)`'s where a rule states it, else the
    /// current row's stands for it.
    pub selection: Read<Rgba>,
    /// The chosen row's text: `combo_box.item_label(SELECTED)`'s colour, the rows' at rest where
    /// no rule states it for the state.
    pub selection_text: Option<Rgba>,
    /// From a row's outer edge to its text: `combo_box.row_padding`, else the margin and padding
    /// `combo_box.item(NONE)` states, else `list.row(NONE)`'s padding, each side.
    pub padding: Sides,
    /// `combo_box.max_rows`.
    pub max_rows: Option<u32>,
}

pub(crate) struct InputCell {
    /// The text at rest, hovered and pressed.
    pub text: [Option<Rgba>; 3],
    pub outline: Outline,
    /// The hovered and the pressed field's border.
    pub state_border: [Option<StateLine>; 2],
    pub placeholder: Option<Rgba>,
    pub selection: Option<Rgba>,
    pub selection_text: Option<Rgba>,
    pub padding: Sides,
    pub size: Read<f32>,
    /// The field's own line box, in logical pixels, where the theme states one.
    pub line: Read<f32>,
    pub disabled_opacity: Read<f32>,
}

/// The check box's reads, and the radio button's, its circle the box and its dot the mark.
pub(crate) struct CheckboxCell {
    /// The unchecked box at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    /// The check mark at rest, hovered and pressed; the radio's dot is in its checked cells
    /// alone ([`CheckedBox::mark`](super::variants::CheckedBox::mark)).
    pub mark: [Option<Rgba>; 3],
    pub outline: Outline,
    /// The hovered and the pressed box's outline.
    pub state_border: [Option<StateLine>; 2],
    /// The check mark's width at rest, hovered and pressed.
    pub mark_width: [Read<f32>; 3],
    pub label: Text,
    pub indicator: Read<f32>,
    /// The row's least height, `container(NONE).min_size[1]`.
    pub row: Read<f32>,
    /// The container's padding above and below the label's line.
    pub row_padding: [Read<f32>; 2],
    pub label_gap: Read<f32>,
    pub disabled_opacity: Read<f32>,
    /// The room between the mark and the box.
    pub mark_room: MarkRoom,
}

/// What a box's mark is sized by.
pub(crate) enum MarkRoom {
    /// The check box's padding, the mark's inset.
    Padding(Sides),
    /// The radio's dot, across.
    Dot(Read<f32>),
}

pub(crate) struct DialogCell {
    pub body: Text,
    pub title_size: Read<f32>,
    pub button_gap: Read<f32>,
}

pub(crate) struct ScrollbarCell {
    pub track: Option<Rgba>,
    /// The thumb at rest, hovered and pressed.
    pub thumb: [Read<Rgba>; 3],
    pub min_thumb: Read<f32>,
    /// The handle's and the trough's radius (§6.8).
    pub radius: Read<f32>,
    pub transition: Option<HoverFade>,
}

/// How egui fades a hovered highlight in, in its seconds.
#[derive(Clone, Copy)]
pub(crate) struct HoverFade {
    pub duration: f32,
    pub delay: f32,
    /// `None` for a curve egui's enum lacks, and for a change at once.
    pub easing: Option<egui::emath::easing::Easing>,
}

pub(crate) struct SliderCell {
    pub fill: Option<Rgba>,
    pub track: Read<Rgba>,
    pub disabled_opacity: Read<f32>,
    pub thumb_diameter: Read<f32>,
    /// The thumb at rest, hovered and pressed.
    pub thumb: [Read<Rgba>; 3],
    /// The rail's radius, `slider.track(NONE).corners` (§6.8).
    pub radius: Read<f32>,
}

pub(crate) struct ProgressBarCell {
    pub fill: Option<Rgba>,
    pub track: Option<Rgba>,
    pub height: Read<f32>,
    pub gap: Read<f32>,
}

pub(crate) struct TabCell {
    /// The tab at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    /// The label at rest, hovered and pressed.
    pub text: [Option<Rgba>; 3],
    pub outline: Outline,
    /// The selected tab's line width on each side, top, right, bottom, left, which every tab's
    /// padding counts from (S §2, `TabWidget`); 0 on a side it states none on, and on every side
    /// where the theme states no stroke for it.
    pub selected_line: [f32; 4],
    /// The hovered and pressed tab's outline where stated.
    pub state_border: [Option<StateLine>; 2],
    pub selected_fill: Option<Rgba>,
    pub selected_text: Option<Rgba>,
    pub bar_fill: Option<Rgba>,
    pub min_height: Read<f32>,
    pub item_gap: Read<f32>,
    pub padding: Sides,
    pub size: Read<f32>,
    /// The label's line box (`tab.label(NONE).line_height`) where stated, which with the padding
    /// above and below it gives the tab's height.
    pub line: Read<f32>,
}

pub(crate) struct PanelCell {
    pub fill: Option<Rgba>,
    pub text: Text,
    pub edge: PanelEdge,
}

pub(crate) struct SidebarCell {
    pub panel: PanelCell,
    pub selection: Option<Rgba>,
    pub selection_text: Option<Rgba>,
    /// An item's hovered and pressed fill.
    pub item_fill: [Read<Rgba>; 2],
    /// An item's hovered and pressed label.
    pub item_text: [Option<Rgba>; 2],
}

/// A tool button's capsule in one state: its fill and its corner radius, each with the place a
/// note names it by, `None` where the theme states none.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Capsule {
    pub fill: Read<Rgba>,
    pub radius: Read<f32>,
}

pub(crate) struct ToolbarCell {
    pub panel: PanelCell,
    pub bar_height: Read<f32>,
    /// The line the bar's frame draws, which a stated height holds; `None` where the panel's
    /// separator draws it.
    pub frame_line: Option<FrameLine>,
    /// Whether a panel framed as the toolbar shows its separator line
    /// (`mapping::build::toolbar_panel_unlined`), which a stated height holds.
    pub panel_line: bool,
    pub item_gap: Read<f32>,
    /// A tool button at rest: its fill and its corner radius.
    pub rest: Capsule,
    /// A tool button's hovered and pressed fill.
    pub button_fill: [Option<Rgba>; 2],
    /// A tool button's hovered and pressed outline.
    pub button_border: [Option<StateLine>; 2],
    /// A tool button's hovered and pressed label.
    pub button_text: [Option<Rgba>; 2],
    pub padding: Sides,
    /// A tool button's padding at rest, inside its resting line (`button_outline`).
    pub button_padding: Sides,
    pub button_outline: Outline,
}

pub(crate) struct ListCell {
    pub selection: Option<Rgba>,
    pub selection_text: Option<Rgba>,
    pub grid: Option<Rgba>,
    pub width: Read<f32>,
    pub radius: Read<f32>,
    pub row_height: Read<f32>,
    /// A row's hovered and pressed highlight.
    pub highlight: [Read<Rgba>; 2],
    pub item: Text,
    pub header_text: Option<Rgba>,
    /// The table's header at rest.
    pub table_header: Option<Rgba>,
    /// The colour of the line under the header, the bottom side of `list.header(NONE)`'s stroke
    /// (`mapping::build::bottom_line_color`).
    pub table_header_line: Option<Rgba>,
    /// The table's hovered and selected row.
    pub table_row: [Option<Rgba>; 2],
    /// The table's alternate row at rest.
    pub table_stripe: Option<Rgba>,
    /// The padding of the table's body rows.
    pub table_padding: Sides,
    /// `list.grid_shown`: whether a table draws its row and column lines.
    pub grid_shown: Option<bool>,
    /// `list.grid_width`: the width of a table's row and column lines.
    pub grid_width: Read<f32>,
    /// The width of the line under the header, the bottom side of `list.header(NONE)`'s stroke
    /// (`mapping::build::bottom_line_width`).
    pub header_line_width: Read<f32>,
    /// `list.alternate_rows`: whether a table stripes its rows.
    pub alternate_rows: Option<bool>,
}

pub(crate) struct SeparatorCell {
    pub color: Option<Rgba>,
    pub width: Read<f32>,
}

pub(crate) struct SwitchCell {
    pub checked: Option<Rgba>,
    /// The unchecked track at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    pub radius: Read<f32>,
    pub height: Read<f32>,
    pub disabled_opacity: Read<f32>,
}

pub(crate) struct SpinnerCell {
    pub color: Option<Rgba>,
    pub diameter: Read<f32>,
    pub min_diameter: Read<f32>,
}

pub(crate) struct ComboBoxCell {
    /// The field at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    pub text: Text,
    /// The label hovered and pressed.
    pub text_states: [Option<Rgba>; 2],
    pub outline: Outline,
    /// The hovered and the pressed field's border.
    pub state_border: [Option<StateLine>; 2],
    pub open_fill: Option<Rgba>,
    pub open_border: Option<Rgba>,
    pub min_height: Read<f32>,
    pub arrow: Read<f32>,
    pub arrow_area: Read<f32>,
    pub padding: Sides,
    pub disabled_opacity: Read<f32>,
}

pub(crate) struct SegmentedControlCell {
    /// The segment at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    pub text: Text,
    /// The label hovered and pressed.
    pub text_states: [Option<Rgba>; 2],
    pub outline: Outline,
    /// The hovered and pressed segment's outline where stated.
    pub state_border: [Option<StateLine>; 2],
    pub selected_fill: Option<Rgba>,
    pub selected_text: Option<Rgba>,
    pub height: Read<f32>,
    pub separator: Read<f32>,
    pub padding: Sides,
    pub disabled_opacity: Read<f32>,
}

pub(crate) struct ExpanderCell {
    /// The header's hovered and pressed fill.
    pub fill: [Read<Rgba>; 2],
    pub text: Text,
    /// The header's label hovered and pressed.
    pub text_states: [Option<Rgba>; 2],
    pub outline: Outline,
    pub header_height: Read<f32>,
    pub padding: Sides,
    /// Whether a frame holds header and body together, the padding then lying inside its line.
    pub framed: bool,
    pub arrow: Read<f32>,
}

impl ExpanderCell {
    /// The header's padding measured from the outside of its border: each stated, finite side
    /// plus the border's width where a frame is drawn, the side alone where none is (the header
    /// draws no outline of its own, ledger M9-178).
    pub(crate) fn outside_padding(&self) -> [Option<f32>; 4] {
        match self.outline.edge.width {
            Some(width) if self.framed => padding_with_line(self.padding.values, width),
            _ => padding_with_line(self.padding.values, 0.0),
        }
    }
}

pub(crate) struct SplitterCell {
    pub color: Option<Rgba>,
    pub hover: Option<Rgba>,
    /// The drag line's colour.
    pub pressed: Option<Rgba>,
    pub width: Read<f32>,
    /// The width of the strip the pointer takes hold of the divider in.
    pub grab: Read<f32>,
}

/// Every role cell's reads, the text sizes scaled by the text scale.
pub(crate) struct CellSource {
    pub button: ButtonCell,
    pub menu: MenuCell,
    pub input: InputCell,
    pub checkbox: CheckboxCell,
    pub radio: CheckboxCell,
    pub tooltip: Text,
    pub popover: Text,
    pub dialog: DialogCell,
    pub scrollbar: ScrollbarCell,
    pub slider: SliderCell,
    pub progress_bar: ProgressBarCell,
    pub tab: TabCell,
    pub sidebar: SidebarCell,
    pub toolbar: ToolbarCell,
    pub status_bar: PanelCell,
    /// The space between a status bar's adjacent items, `status_bar.item_gap`.
    pub status_bar_gap: Read<f32>,
    pub list: ListCell,
    pub separator: SeparatorCell,
    pub switch: SwitchCell,
    pub spinner: SpinnerCell,
    pub combo_box: ComboBoxCell,
    pub combo_box_list: ComboBoxListCell,
    pub segmented_control: SegmentedControlCell,
    pub expander: ExpanderCell,
    pub link: Text,
    pub splitter: SplitterCell,
    /// Whether the text scale is above 1, where a stated row height fits no padding.
    pub scaled_up: bool,
}
