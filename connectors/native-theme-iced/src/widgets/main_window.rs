//! [`MainWindow`]: a window's top bars over its content, with the window's
//! tools area under them where the theme states one.

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Alignment, Border, Clipboard, Color, Element, Event, Length, Padding, Rectangle, Shell, Size,
    Theme, Vector, Widget, mouse, overlay,
};
use native_theme::{PartStated, ResolvedTheme, Stroke, ToolsAreaPlacement, WindowState};

use super::table::{on_device, rule_r};
use crate::mapping::bottom_side;
use crate::{Mapped, Unmapped, fill_of, to_color};

/// The row the line is on in a window with neither a menu bar nor a top
/// tool bar, the window's first (`ToolsAreaPlacement::QtMainWindow`'s doc;
/// kde-more.md K951).
const NO_BARS_ROW: f32 = 0.0;

/// The height of a logical row: the block covers the rows 0 to F, F's
/// included (`ToolsAreaPlacement::QtMainWindow`'s doc; K950).
const ROW: f32 = 1.0;

/// What the window draws of its tools area (`window.tools_area`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct ToolsLook {
    placement: ToolsAreaPlacement,
    /// The block's fill, where stated.
    fill: Option<Color>,
    /// The line's width and colour: the bottom side of the stroke, where
    /// it draws one.
    line: Option<(f32, Color)>,
}

/// The tools area `r` states, where `window.tools_area_placement` does.
fn tools_look(r: &ResolvedTheme) -> Mapped<Option<ToolsLook>> {
    let Some(placement) = r.window.tools_area_placement else {
        return Ok(None);
    };
    let part = r.window.tools_area(WindowState::default());
    let line = match bottom_side(&part.stroke) {
        _ if !part.stated.contains(PartStated::STROKE) => None,
        Stroke::Uniform { width, color, .. } if width.is_finite() && width > 0.0 => {
            Some((width, to_color(color)))
        }
        Stroke::Uniform { .. } | Stroke::None => None,
        _ => return Err(Unmapped("window.tools_area.stroke")),
    };
    Ok(Some(ToolsLook {
        placement,
        fill: fill_of(&part, "window.tools_area.fill")?,
        line,
    }))
}

/// A window's menu bar and top tool bars, one under the other across its
/// width, over its content, which takes the rest. Where the theme states
/// `window.tools_area_placement` `QtMainWindow` (kde-breeze), the window
/// draws its tools area as Qt's `QMainWindow` under Breeze paints it
/// (kde-more.md K950, K951): `window.tools_area`'s fill over the logical
/// rows 0 to F across the whole width, under the bars, and its stroke's
/// bottom side, aliased, on row F, over the bars' own paint and under the
/// content, F being [`ToolsAreaPlacement::foot_row`]'s from the menu bar's
/// height and the top tool bars' summed: the lowest tool bar's last row,
/// or with the menu bar alone the row under it, which an opaque content
/// covers; with neither, no block and the line on row 0. Above scale 1 the
/// line covers the device rows of K721's rule R (at 2, rows 2F − 1 and 2F),
/// on row 0 device row 0 alone at 1.25 and 1.5 and rows 0 and 1 at 2
/// ([`ToolsAreaPlacement::line_device_rows`], K950, K1016), at another
/// scale above 1, not measured, rule R's,
/// and the block the device rows to 2F + 1. Below scale 1, which K950 did
/// not measure, the line is on the logical row F as iced places a quad;
/// bars of heights not whole, and the block's end at a scale above 1 not
/// whole, K950 did not measure either: the block ends at the logical row
/// F + 1, and the line, at 1, 1.25, 1.5 and 2, on the device rows of rule
/// R, the measured one, for a row F not whole too (a fractional F at 1 on
/// the row whose centre lies within half a row of it). A bar laid out 0
/// high is hidden, and none (K950: a hidden menu bar leaves the tool bar
/// alone).
/// The bars draw no line of their own there: kde-breeze's `toolbar.bar`
/// and `menu_bar.bar` state none. Where the theme states no placement the
/// window is the column of its parts alone, as iced's.
///
/// Requires the `widgets` feature (on by default).
pub struct MainWindow<'a, Message, Renderer> {
    look: Option<ToolsLook>,
    /// The menu bar, where there is one, the top tool bars, then the content.
    parts: Vec<Element<'a, Message, Theme, Renderer>>,
    has_menu_bar: bool,
}

impl<'a, Message, Renderer> MainWindow<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// The window of the theme `r` round `content`, with no bars yet.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where `window.tools_area` states a fill iced cannot
    /// draw, or a line on its bottom side as layers alone.
    pub fn new(
        r: &ResolvedTheme,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Mapped<Self> {
        Ok(Self {
            look: tools_look(r)?,
            parts: vec![content.into()],
            has_menu_bar: false,
        })
    }

    /// The window with `menu_bar` as its menu bar, the first of its bars,
    /// in place of any it had.
    #[must_use]
    pub fn menu_bar(mut self, menu_bar: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        if self.has_menu_bar {
            if let Some(first) = self.parts.first_mut() {
                *first = menu_bar.into();
            }
        } else {
            self.parts.insert(0, menu_bar.into());
            self.has_menu_bar = true;
        }
        self
    }

    /// The window with `tool_bar` as its lowest top tool bar, under those
    /// it had.
    #[must_use]
    pub fn tool_bar(mut self, tool_bar: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        let at = self.parts.len().saturating_sub(1);
        self.parts.insert(at, tool_bar.into());
        self
    }

    /// The row F of the window laid out at `layout`, from its top, where its
    /// bars put it: `None` where it has neither a menu bar nor a top tool
    /// bar.
    fn foot(&self, placement: ToolsAreaPlacement, layout: Layout<'_>) -> Option<f32> {
        let bars = self.parts.len().saturating_sub(1);
        let heights: Vec<f32> = layout
            .children()
            .take(bars)
            .map(|bar| bar.bounds().height)
            .collect();
        let (menu, tools) = match heights.split_first() {
            Some((menu, tools)) if self.has_menu_bar => (Some(*menu), tools),
            _ => (None, &heights[..]),
        };
        // A bar laid out 0 high is hidden, which K950 counts as none.
        let shown = |height: &&f32| **height > 0.0;
        let menu = menu.filter(|height| shown(&height));
        let tools = tools
            .iter()
            .any(|height| shown(&height))
            .then(|| tools.iter().sum());
        placement.foot_row(menu, tools)
    }
}

/// The tools area's line `r` states, its width and colour, where
/// `window.tools_area_placement` states one: the line a Qt `QDialog`
/// also draws on its row 0 (K950).
///
/// # Errors
///
/// [`Unmapped`] as [`MainWindow::new`].
pub(super) fn tools_line(r: &ResolvedTheme) -> Mapped<Option<(ToolsAreaPlacement, f32, Color)>> {
    Ok(tools_look(r)?.and_then(|look| {
        look.line
            .map(|(width, color)| (look.placement, width, color))
    }))
}

/// The tools area's line `width` wide of a window at `bounds`, on the row
/// `foot` ([`ToolsAreaPlacement::foot_row`]; `None`: row 0), as
/// `placement` lays it: a line 1 wide on the device rows
/// [`ToolsAreaPlacement::line_device_rows`] gives at the scales it was
/// measured at (K950, K1016), core's rule R, the measured one, for a row
/// not whole too; else as [`line_at`] lays it.
pub(super) fn tools_line_at(
    bounds: Rectangle,
    placement: ToolsAreaPlacement,
    foot: Option<f32>,
    width: f32,
) -> Option<Rectangle> {
    let scale = crate::scale::current();
    match placement.line_device_rows(foot, scale) {
        Some([first, last]) if width == 1.0 => Some(Rectangle {
            x: bounds.x,
            y: bounds.y + first / scale,
            width: bounds.width,
            height: (last - first + 1.0) / scale,
        }),
        _ => line_at(bounds, foot.unwrap_or(NO_BARS_ROW), width),
    }
}

/// The line `width` wide on the logical row `row` of a window at `bounds`:
/// above scale 1 on the device rows of rule R ([`rule_r`]), else on the row
/// as it is.
pub(super) fn line_at(bounds: Rectangle, row: f32, width: f32) -> Option<Rectangle> {
    let scale = crate::scale::current();
    let y = bounds.y + row;
    let (y, height) = if scale > 1.0 {
        on_device(rule_r(y, y + width, scale), scale)?
    } else {
        (y, width)
    };
    Some(Rectangle {
        x: bounds.x,
        y,
        width: bounds.width,
        height,
    })
}

/// A quad of no border on `bounds`.
fn plain(bounds: Rectangle) -> Quad {
    Quad {
        bounds,
        border: Border::default(),
        ..Quad::default()
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MainWindow<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::flex::resolve(
            layout::flex::Axis::Vertical,
            renderer,
            limits,
            Length::Fill,
            Length::Fill,
            Padding::ZERO,
            0.0,
            Alignment::Start,
            &mut self.parts,
            &mut tree.children,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let tools = self
            .look
            .map(|look| (look, self.foot(look.placement, layout)));
        if let Some((look, Some(foot))) = tools
            && let Some(fill) = look.fill
        {
            let block = Rectangle {
                height: (foot + ROW).min(bounds.height),
                ..bounds
            };
            renderer.fill_quad(plain(block), crate::opacity::ink(fill));
        }
        let content = self.parts.len().saturating_sub(1);
        let parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        for (at, ((part, tree), layout)) in parts.enumerate() {
            if at == content
                && let Some((look, foot)) = tools
                && let Some((width, color)) = look.line
                && let Some(line) = tools_line_at(bounds, look.placement, foot, width)
            {
                let line = crate::paint::on_its_pixel(line, false, false);
                renderer.fill_quad(plain(line), crate::opacity::ink(color));
            }
            part.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in self
                .parts
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                part.as_widget_mut()
                    .operate(tree, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        for ((part, tree), layout) in self
            .parts
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.parts
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((part, tree), layout)| {
                part.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.parts,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Renderer> From<MainWindow<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(window: MainWindow<'a, Message, Renderer>) -> Self {
        Element::new(window)
    }
}

#[cfg(test)]
mod tests;
