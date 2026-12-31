//! The opacity a panel that fades in or out is drawn at.
//! `iced_core::Renderer` has none for a group of what it draws, so each
//! colour the crate draws with is multiplied on its way to the renderer:
//! the part painter's ([`crate::paint::paint_part`]), a focus ring's and
//! every text's and icon's that has its colour from the theme ([`ink`]).
//! The text colour a fading panel hands down (`renderer::Style`) is
//! multiplied already. A colour the application sets itself is drawn as it
//! is.

use std::cell::Cell;

use iced_core::Color;
use iced_core::renderer::Quad;

thread_local! {
    /// The opacity of what is being drawn now.
    static OPACITY: Cell<f32> = const { Cell::new(1.0) };
}

/// The opacity of what is being drawn now: 1 but inside [`with_opacity`].
pub(crate) fn current() -> f32 {
    OPACITY.with(Cell::get)
}

/// `draw` at `opacity`, held to `0.0..=1.0`, of the opacity drawn at now,
/// which is restored after it, also where `draw` unwinds.
pub(crate) fn with_opacity<R>(opacity: f32, draw: impl FnOnce() -> R) -> R {
    /// Restores the opacity it holds when dropped.
    struct Restore(f32);

    impl Drop for Restore {
        fn drop(&mut self) {
            OPACITY.with(|cell| cell.set(self.0));
        }
    }

    let now = current();
    let _restore = Restore(OPACITY.with(|cell| cell.replace(now * opacity.clamp(0.0, 1.0))));
    draw()
}

/// `color` at the opacity drawn at now.
pub(crate) fn ink(color: Color) -> Color {
    color.scale_alpha(current())
}

/// The colour [`ink`] made `color` of, for a colour handed down at the
/// opacity drawn at now; `color` where nothing is drawn.
pub(crate) fn undone(color: Color) -> Color {
    let now = current();
    if now > 0.0 {
        color.scale_alpha(1.0 / now)
    } else {
        color
    }
}

/// `quad`, filled with `background`, at the opacity drawn at now.
pub(crate) fn faded<B: Faded>((mut quad, background): (Quad, B)) -> (Quad, B) {
    quad.border.color = ink(quad.border.color);
    quad.shadow.color = ink(quad.shadow.color);
    (quad, background.faded())
}

/// What a quad is filled with, at the opacity drawn at now.
pub(crate) trait Faded {
    fn faded(self) -> Self;
}

impl Faded for Color {
    fn faded(self) -> Self {
        ink(self)
    }
}

impl Faded for iced_core::Background {
    fn faded(self) -> Self {
        self.scale_alpha(current())
    }
}
