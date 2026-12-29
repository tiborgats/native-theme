//! What iced's wgpu renderer cuts away when it merges a frame's layers, read
//! from the layers of the tiny-skia renderer, which merges none, so that a
//! test finds it with no GPU adapter. For the tests of the crate and, by its
//! path, of the showcase.

use iced::advanced::graphics::layer::{Layer, Stack};
use iced::{Rectangle, Size};

/// The headless tiny-skia renderer, whatever `ICED_TEST_BACKEND` names.
pub(crate) fn software() -> Result<iced::Renderer, String> {
    use iced::advanced::renderer::Headless;
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
        Some("tiny-skia"),
    ))
    .ok_or_else(|| "no tiny-skia renderer".to_owned())
}

/// A layer of a frame: its clip, its primitives' first and last kind, and
/// the clips the contents it holds were drawn under.
#[derive(Default)]
struct Drawn {
    clip: Rectangle,
    start: usize,
    end: usize,
    holds: Vec<Rectangle>,
}

impl Layer for Drawn {
    fn with_bounds(clip: Rectangle) -> Self {
        Self {
            clip,
            ..Self::default()
        }
    }

    fn bounds(&self) -> Rectangle {
        self.clip
    }

    fn flush(&mut self) {}

    fn resize(&mut self, clip: Rectangle) {
        self.clip = clip;
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn start(&self) -> usize {
        self.start
    }

    fn end(&self) -> usize {
        self.end
    }

    fn merge(&mut self, layer: &mut Self) {
        self.holds.append(&mut layer.holds);
    }
}

/// The clips of the layers of the frame drawn last on `renderer` that hold
/// nothing, but for the window's own, the first.
///
/// # Errors
///
/// Where `renderer` is not the tiny-skia one ([`software`]).
pub(crate) fn empty_clips(renderer: &mut iced::Renderer) -> Result<Vec<Rectangle>, String> {
    let iced::Renderer::Secondary(renderer) = renderer else {
        return Err("only the tiny-skia renderer shows its layers".to_owned());
    };
    Ok((renderer.layers().iter().skip(1))
        .filter(|layer| layer.end() == 0)
        .map(Layer::bounds)
        .collect())
}

/// Each layer of the frame drawn last on `renderer`, a window `size` large,
/// whose contents iced's wgpu renderer draws under another layer's clip:
/// the clip they were drawn under and the one they get. It merges a run of
/// layers with one clip into the layer after the run's first
/// (iced_graphics 0.14.0 `src/layer.rs`, `Stack::merge`, run here as it is),
/// and where that one is empty its clip is not the run's: a layer drawn with
/// nothing in it cuts away what later layers draw outside it.
///
/// # Errors
///
/// Where `renderer` is not the tiny-skia one ([`software`]).
pub(crate) fn moved_clips(
    renderer: &mut iced::Renderer,
    size: Size,
) -> Result<Vec<(Rectangle, Rectangle)>, String> {
    let iced::Renderer::Secondary(renderer) = renderer else {
        return Err("only the tiny-skia renderer shows its layers".to_owned());
    };
    let mut stack = Stack::<Drawn>::new();
    stack.reset(Rectangle::with_size(size));
    for (i, layer) in renderer.layers().iter().enumerate() {
        let clip = layer.bounds();
        if i > 0 {
            stack.push_clip(clip);
        }
        let (drawn, _) = stack.current_mut();
        *drawn = Drawn {
            clip,
            start: layer.start(),
            end: layer.end(),
            holds: if layer.end() > 0 { vec![clip] } else { vec![] },
        };
        if i > 0 {
            stack.pop_clip();
        }
    }
    stack.merge();
    Ok(stack
        .iter()
        .flat_map(|layer| layer.holds.iter().map(|clip| (*clip, layer.clip)))
        .filter(|(clip, got)| clip != got)
        .collect())
}
