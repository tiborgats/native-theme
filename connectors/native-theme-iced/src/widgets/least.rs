//! [`box_at_least`]: a least size for the box of a widget that has no setter
//! for one.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Vector, Widget, mouse, overlay,
    renderer,
};

/// `content` laid out at least `min` wide and tall, `[width, height]`, on
/// each axis that is `Some`, and never larger than the room it is given:
/// its own box grows to that size, where [`crate::at_least_axes`] leaves it
/// its size in the middle of a larger room. A widget that lays itself out
/// by iced's limits takes it: a `PickList` at
/// `combo_box.field(NONE).min_size` and a `ProgressBar` at
/// `progress_bar.track(NONE).min_size`, neither of which has a setter for
/// it (iced_widget 0.14.2 `src/pick_list.rs`, `src/progress_bar.rs`).
/// [`super::DropDown`] and [`super::ProgressBar`] keep it by themselves. An
/// axis that is `None`, or not finite, has no least size.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn box_at_least<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    min: [Option<f32>; 2],
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(AtLeast {
        content: content.into(),
        min: min.map(|length| length.filter(|length| length.is_finite())),
    })
}

/// The widget [`box_at_least`] returns.
struct AtLeast<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    min: [Option<f32>; 2],
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for AtLeast<'_, Message, Theme, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [width, height] = self.min;
        let limits = width.map_or(*limits, |width| limits.min_width(width));
        let limits = height.map_or(limits, |height| limits.min_height(height));
        self.content.as_widget_mut().layout(tree, renderer, &limits)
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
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
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type El = Element<'static, (), iced_core::Theme, ()>;

    /// The size `element` takes in a room of 1000 by 1000, laid out by
    /// iced's null renderer.
    fn size_of(mut element: El) -> Size {
        let mut tree = Tree::new(&element);
        let limits = layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0));
        element
            .as_widget_mut()
            .layout(&mut tree, &(), &limits)
            .size()
    }

    fn pick_list() -> El {
        iced_widget::pick_list(vec!["A"], None::<&str>, |_| ()).into()
    }

    fn progress_bar(width: f32) -> El {
        iced_widget::progress_bar(0.0..=1.0, 0.5)
            .length(width)
            .into()
    }

    /// iced's pick list and progress bar are as wide as the floor, one
    /// wider than it keeps its width, and an axis without a floor its own
    /// size. Without the wrapper's limits both would be narrower than the
    /// platform's (WinUI's 64, GNOME's 150).
    #[test]
    fn iceds_own_widgets_take_a_least_size() {
        let own = size_of(pick_list());
        let floored = size_of(box_at_least(pick_list(), [Some(own.width + 64.0), None]));
        assert_eq!(floored, Size::new(own.width + 64.0, own.height));
        let high = size_of(box_at_least(pick_list(), [None, Some(own.height + 5.0)]));
        assert_eq!(high, Size::new(own.width, own.height + 5.0));
        let bar = |width| size_of(box_at_least(progress_bar(width), [Some(150.0), None])).width;
        assert_eq!([bar(40.0), bar(200.0)], [150.0, 200.0]);
    }

    /// A theme that states no least size changes nothing, and a floor that
    /// is no length is none.
    #[test]
    fn no_floor_leaves_the_widget_its_size() {
        let own = size_of(pick_list());
        for min in [[None; 2], [Some(f32::NAN), Some(f32::INFINITY)]] {
            assert_eq!(size_of(box_at_least(pick_list(), min)), own);
        }
    }
}
