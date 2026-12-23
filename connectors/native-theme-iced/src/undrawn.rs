//! A renderer that draws nothing, to lay one of iced's own widgets out and
//! read the size iced gives it. iced's own null renderer, `()`, is compiled
//! only with debug assertions (iced_core 0.14.0 `src/renderer.rs`), so the
//! crate would not build in release with it.

use iced_core::{
    Background, Color, Font, Pixels, Point, Rectangle, Settings, Transformation, image, renderer,
    text,
};
use iced_widget::graphics::text::{Editor, Paragraph};

/// The renderer that draws nothing.
pub(crate) struct Undrawn;

impl iced_core::Renderer for Undrawn {
    fn start_layer(&mut self, _: Rectangle) {}

    fn end_layer(&mut self) {}

    fn start_transformation(&mut self, _: Transformation) {}

    fn end_transformation(&mut self) {}

    fn fill_quad(&mut self, _: renderer::Quad, _: impl Into<Background>) {}

    fn reset(&mut self, _: Rectangle) {}

    fn allocate_image(
        &mut self,
        _: &image::Handle,
        callback: impl FnOnce(Result<image::Allocation, image::Error>) + Send + 'static,
    ) {
        callback(Err(image::Error::Unsupported));
    }
}

impl text::Renderer for Undrawn {
    type Font = Font;
    type Paragraph = Paragraph;
    type Editor = Editor;

    const ICON_FONT: Font = Font::DEFAULT;
    const CHECKMARK_ICON: char = char::REPLACEMENT_CHARACTER;
    const ARROW_DOWN_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_UP_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_DOWN_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_LEFT_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_RIGHT_ICON: char = char::REPLACEMENT_CHARACTER;
    const ICED_LOGO: char = char::REPLACEMENT_CHARACTER;

    fn default_font(&self) -> Font {
        Font::DEFAULT
    }

    fn default_size(&self) -> Pixels {
        Settings::default().default_text_size
    }

    fn fill_paragraph(&mut self, _: &Paragraph, _: Point, _: Color, _: Rectangle) {}

    fn fill_editor(&mut self, _: &Editor, _: Point, _: Color, _: Rectangle) {}

    fn fill_text(&mut self, _: text::Text, _: Point, _: Color, _: Rectangle) {}
}
