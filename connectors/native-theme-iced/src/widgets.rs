//! Widgets that draw what iced's own draw otherwise, or not at all, in the
//! theme's values.
//!
//! Requires the `widgets` feature (on by default). Each takes the
//! `ResolvedTheme`, captures what it needs by value and returns
//! [`Mapped`]: the widget, or the home of a value the theme states in a form
//! iced cannot draw.

use iced_core::{Element, Theme};
use iced_widget::PaneGrid;
use native_theme::{ResolvedTheme, WidgetState};

use crate::{Mapped, fill_of};

mod appear;
mod baseline;
mod blink;
mod boxes;
mod button;
#[cfg(feature = "iced_aw")]
mod calendar;
mod caret_flag;
mod check_row;
mod checkbox;
mod combo_box;
mod dialog;
#[cfg(test)]
mod dimmed;
mod drop_down;
#[cfg(feature = "iced_aw")]
mod frames;
mod gray;
mod group_box;
mod least;
mod linger;
mod list;
mod main_window;
mod mark;
mod marked;
#[cfg(test)]
mod measured;
#[cfg(feature = "iced_aw")]
pub mod menu;
#[cfg(test)]
mod merged_layers;
mod message;
#[cfg(test)]
mod mirrored;
mod mnemonic;
mod number_field;
mod paint_margin;
mod pane_drag;
mod pane_grab;
mod pane_grip;
mod part_rings;
mod popover;
mod progress_bar;
mod radio_group;
#[cfg(feature = "markdown")]
mod rich_text;
#[cfg(test)]
mod ring_timeout_tests;
mod row;
mod rows;
mod scroll;
mod search_match;
mod segmented;
mod selection;
mod side_bar;
#[cfg(test)]
mod silent;
#[cfg(test)]
mod sizes;
mod slider;
mod steps;
mod tab_bar;
mod tab_moves;
mod table;
mod text_area;
mod text_field;
mod text_line;
mod tooltip;
mod typed;
mod window_states;

pub use crate::paint::part_box;
pub use crate::scale::{
    window_scale, window_scale_at, window_scale_changes, window_scale_ruled, window_scale_ruled_at,
};
pub use appear::{fades_unmapped, transitions_unmapped};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use boxes::ToolLine;
pub use boxes::{
    card, close_button, dialog, dialog_header, dialog_middle, status_bar, tool_bar, tool_item,
    tool_separator,
};
#[cfg(test)]
pub(crate) use button::KINDS as BUTTON_KINDS;
#[cfg(feature = "spinner")]
pub(crate) use button::own_colors_at;
pub(crate) use button::{AnswerRule, ButtonAnswers, KeyPress};
pub use button::{
    Button, ButtonKind, Icon, button_kind_body, button_kind_content_min_size, button_kind_padding,
    button_margin, own_colors_icon, text_icon, tool_button_icon_box, tool_button_margin,
    tool_button_padding,
};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use button::{
    button_look, header_look as expander_header_look, titled_lines as tool_button_titled_lines,
};
#[cfg(feature = "iced_aw")]
pub use calendar::{calendar_days_unmapped, date_picker};
pub use check_row::CheckRow;
pub use checkbox::{Checkbox, Checked, Radio};
#[cfg(test)]
pub(crate) use checkbox::{Control, IndicatorFades, toggle_look};
pub use combo_box::ComboBox;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use dialog::dialog_look;
pub use dialog::{
    Dialog, DialogButton, DialogHolds, dialog_button_icon, dialog_button_theme, dialog_text_align,
};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use drop_down::drop_down_look;
#[cfg(test)]
pub(crate) use drop_down::tests::key_event;
pub use drop_down::{DropDown, drop_down_rows_unmapped};
#[cfg(feature = "iced_aw")]
pub use frames::{labeled_frame, slide_bar};
pub use group_box::{group_box, group_box_checkable, group_box_mnemonic};
pub use least::box_at_least;
pub use list::List;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use list::{list_look, row_states as list_row_states};
pub use main_window::MainWindow;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use mark::MarkPaint;
#[cfg(feature = "iced_aw")]
pub use mark::number_arrows;
pub use mark::{Turn, expander_arrow, mark};
pub use marked::mnemonic_line_unmapped;
#[cfg(feature = "iced_aw")]
pub use menu::menu_bar_title_unmapped;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use message::message_icon_paints;
pub use message::{message_icon, message_label_align};
pub use mnemonic::MnemonicLine;
pub(crate) use mnemonic::{
    Dispatch, deferred, defers, dispatch, dispatched, dispatching, forwarding, lend,
};
pub use number_field::{FieldNumber, NumberField, NumberFieldFault};
pub use pane_grab::pane_grid_leeway;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use pane_grip::grip as splitter_grip;
pub use pane_grip::pane_grid_splits;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use popover::popover_arrow;
pub use popover::{AnchoredPopover, Popover, popover};
pub use progress_bar::ProgressBar;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use progress_bar::progress_bar_look;
pub use radio_group::radio_group;
#[cfg(feature = "markdown")]
pub use rich_text::RichText;
pub use rows::ListRow;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use scroll::scroll_look;
pub use scroll::{Scroll, ScrollArea, scroll};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use search_match::match_fill;
pub use search_match::match_highlighted;
pub use segmented::Segmented;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use segmented::{
    POSITIONS as SEGMENT_POSITIONS, STATES as SEGMENT_STATES, segmented_look,
    state_of_index as segment_state,
};
pub use side_bar::SideBar;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use side_bar::{row_states as side_row_states, side_bar_look};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use slider::slider_look;
pub use slider::{Slider, TickSide};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use steps::{StepColumn, StepPaints, step_boxes};
pub use tab_bar::TabBar;
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use tab_bar::{tab_bar_look, tab_states};
pub(crate) use tab_moves::tab_from;
pub use tab_moves::{focus_next_by_tab, focus_previous_by_tab};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use table::{
    Chosen, cell_states as table_cell_states, edge_tint, header_states, table_look,
};
pub use table::{Column, Sort, Table};
pub use text_area::TextArea;
pub use text_field::TextField;
#[cfg(all(test, feature = "spinner"))]
pub(crate) use text_field::tests::Timed;
#[cfg(test)]
pub(crate) use text_field::tests::{El, Window};
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) use text_field::{field_rings, text_look};
pub(crate) use text_field::{state_mut, state_of};
pub use text_line::TextLine;
pub use tooltip::Tooltip;
pub use window_states::window_states_unmapped;

/// The colour of a pane grid's lines at rest: `splitter.handle(NONE).fill`,
/// or `splitter.handle(DISABLED).fill` of a grid that is not resized
/// (`off`); none where the theme leaves it unstated.
pub(crate) fn pane_grid_line(r: &ResolvedTheme, off: bool) -> Mapped<Option<iced_core::Color>> {
    let (state, home) = if off {
        (WidgetState::DISABLED, "splitter.handle(DISABLED).fill")
    } else {
        (WidgetState::NONE, "splitter.handle(NONE).fill")
    };
    fill_of(&r.splitter.handle(state), home)
}

/// The fill under a pane grid, whose gaps are its splitter's lines at rest,
/// as a container's style, for the contract's walk: [`pane_grid_lines`]
/// paints the same fill ([`pane_grid_line`]) through the painter.
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn pane_grid_lines_style(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    Ok(crate::toolkit::styles::pane_grid_lines_from(
        pane_grid_line(r, false)?,
    ))
}

/// `grid` with the splitter's line at rest between its panes, as the
/// platform draws a splitter that is neither hovered nor dragged:
/// `splitter.divider_width` apart, its `spacing`, on a fill of
/// `splitter.handle(NONE).fill`, so the gaps between the panes are the
/// lines, and none at its outer edge, which no gap reaches.
///
/// iced draws a split only while it is hovered or picked (iced_widget
/// 0.14.2 `src/pane_grid.rs`, `draw`), in [`crate::styles::pane_grid`]'s
/// colour where the grid takes that style; at rest it leaves the gap bare.
/// Each pane needs a fill of its own, or the line colour shows through it:
/// give its `Content` [`crate::styles::pane`], or, for a pane whose fill
/// lies on its device span below scale 1 as KDE lays it, no
/// `Content::style` and its content in [`part_box`] of the window's
/// frame (iced draws a `Content::style`'s fill where it puts its quad). A
/// handle fill the theme leaves unstated draws no line at rest, as iced
/// draws none (spec §10, rule 0). The fill under the grid is the crate's
/// painter's, as [`part_box`] draws a part.
///
/// Where the theme states `timings.drag_threshold_px`, a pane's drag
/// starts only once the pointer lies more than it from the press, counted
/// as |dx| + |dy|, as KDE's (K565, K566); iced's own 10 in a straight line
/// still holds, so a threshold of 14 or less starts some drags later than
/// KDE's.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the handle's fill in a form
/// iced cannot paint (a layered fill with no fallback colour).
pub fn pane_grid_lines<'a, Message, Renderer>(
    r: &ResolvedTheme,
    grid: PaneGrid<'a, Message, Theme, Renderer>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    lines_between(r, false, grid, |grid| grid)
}

/// [`pane_grid_lines`] with what `wrap` puts round the grid itself, whose
/// layout `wrap`'s widget is handed; `off` a grid that is not resized
/// ([`pane_grid_line`]).
fn lines_between<'a, Message, Renderer>(
    r: &ResolvedTheme,
    off: bool,
    grid: PaneGrid<'a, Message, Theme, Renderer>,
    wrap: impl FnOnce(Element<'a, Message, Theme, Renderer>) -> Element<'a, Message, Theme, Renderer>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let grid = wrap(grid.spacing(r.splitter.divider_width).into());
    let grid = match r.timings.drag_threshold_px {
        Some(threshold) => Element::new(pane_drag::DragAfter {
            content: grid,
            threshold,
        }),
        None => grid,
    };
    let line = pane_grid_line(r, off)?;
    Ok(crate::paint::look_box(lines_look(line), grid))
}

/// The fill under a pane grid of lines in `line`: none where `None`.
fn lines_look(line: Option<iced_core::Color>) -> crate::paint::Look {
    crate::paint::Look::of_style(
        line.map(iced_core::Background::Color),
        iced_core::Border::default(),
        std::sync::Arc::from([]),
        crate::LineAlign::Inside,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::renderer::{self, Quad};
    use iced_core::widget::Tree;
    use iced_core::{Background, Color, Layout, Rectangle, Size, layout, mouse};
    use iced_widget::pane_grid::{self, Axis};
    use native_theme::{Preset, ThemeContext};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// What a [`Recorder`] was asked to fill, in order.
    #[derive(Default)]
    struct Recorder(Vec<(Rectangle, Background)>);

    impl iced_core::Renderer for Recorder {
        fn start_layer(&mut self, _: Rectangle) {}

        fn end_layer(&mut self) {}

        fn start_transformation(&mut self, _: iced_core::Transformation) {}

        fn end_transformation(&mut self) {}

        fn fill_quad(&mut self, quad: Quad, background: impl Into<Background>) {
            self.0.push((quad.bounds, background.into()));
        }

        fn reset(&mut self, _: Rectangle) {}

        fn allocate_image(
            &mut self,
            _: &iced_core::image::Handle,
            _: impl FnOnce(Result<iced_core::image::Allocation, iced_core::image::Error>)
            + Send
            + 'static,
        ) {
        }
    }

    const GRID: Size = Size::new(400.0, 300.0);

    /// Three panes, the first split from the second side by side and the
    /// second from the third one over the other, in
    /// [`pane_grid_lines`] under `r`, each `Content` styled
    /// [`crate::styles::pane`], laid out at 400 by 300 and drawn with
    /// nothing under the pointer: the quads filled.
    fn drawn(
        r: &ResolvedTheme,
    ) -> Result<Vec<(Rectangle, Background)>, Box<dyn std::error::Error>> {
        let (mut state, first) = pane_grid::State::new(());
        let (second, _) = state
            .split(Axis::Vertical, first, ())
            .ok_or("no vertical split")?;
        state
            .split(Axis::Horizontal, second, ())
            .ok_or("no horizontal split")?;
        let pane = crate::styles::pane(r)?;
        let grid = PaneGrid::new(&state, |_, _, _| {
            pane_grid::Content::new(iced_widget::Space::new()).style(pane.clone())
        });
        let mut element: Element<'_, (), Theme, Recorder> = pane_grid_lines(r, grid)?;
        let mut tree = Tree::new(&element);
        let mut recorder = Recorder::default();
        let node = element.as_widget_mut().layout(
            &mut tree,
            &recorder,
            &layout::Limits::new(Size::ZERO, GRID),
        );
        element.as_widget().draw(
            &tree,
            &mut recorder,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &Rectangle::with_size(GRID),
        );
        Ok(recorder.0)
    }

    /// Under kde-breeze, at rest: the grid stands on one fill of
    /// `splitter.handle(NONE).fill` the grid's size, and the three panes
    /// in the window's background cover all of it but a gap
    /// `splitter.divider_width` wide between the first and the others and
    /// one as tall between the second and the third, so the lines are of
    /// the stated width and colour in both directions; the panes reach the
    /// grid's outer edge, so no line runs there.
    #[test]
    fn a_line_of_the_stated_width_and_colour_at_rest() -> TestResult {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let width = r.splitter.divider_width;
        assert!(width > 0.0, "kde-breeze states a divider");
        let line = fill_of(
            &r.splitter.handle(WidgetState::NONE),
            "splitter.handle(NONE).fill",
        )?
        .ok_or("kde-breeze states the handle's fill")?;
        let window = fill_of(
            &r.window.frame(native_theme::WindowState::default()),
            "window.frame(normal).fill",
        )?
        .ok_or("kde-breeze states the window's fill")?;

        let quads = drawn(&r)?;
        let [(under, under_fill), panes @ ..] = quads.as_slice() else {
            return Err("nothing drawn".into());
        };
        assert_eq!(*under, Rectangle::with_size(GRID));
        assert_eq!(*under_fill, Background::Color(line));
        assert_eq!(panes.len(), 3, "{panes:?}");
        for (_, fill) in panes {
            assert_eq!(*fill, Background::Color(window));
        }
        let mut panes: Vec<Rectangle> = panes.iter().map(|(bounds, _)| *bounds).collect();
        panes.sort_by(|a, b| {
            (a.x, a.y)
                .partial_cmp(&(b.x, b.y))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let [left, top, bottom] = panes.as_slice() else {
            return Err("not three panes".into());
        };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;

        // The vertical line: between the left pane and the two on the right.
        assert!(
            near(top.x - (left.x + left.width), width),
            "{left:?} {top:?}"
        );
        assert!(near(bottom.x, top.x) && near(bottom.width, top.width));
        // The horizontal line: between the two on the right.
        assert!(
            near(bottom.y - (top.y + top.height), width),
            "{top:?} {bottom:?}"
        );

        // No line at the outer edge: the panes reach it on every side.
        assert!(near(left.x, 0.0) && near(left.y, 0.0) && near(left.height, GRID.height));
        assert!(near(top.y, 0.0) && near(top.x + top.width, GRID.width));
        assert!(near(bottom.y + bottom.height, GRID.height));
        assert!(near(bottom.x + bottom.width, GRID.width));
        Ok(())
    }

    /// A handle fill the theme leaves unstated draws no line at rest: the
    /// grid stands on no fill, as iced's own.
    #[test]
    fn no_line_where_the_handle_fill_is_unstated() {
        let mut recorder = Recorder::default();
        crate::paint::paint_part(&mut recorder, Rectangle::with_size(GRID), &lines_look(None));
        assert_eq!(recorder.0, Vec::new());
    }
}
