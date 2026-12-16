//! A picture in its own colours, as an icon of a widget's part: drawn as it
//! is, or where the part's icon states `Grayscale` in its greys, at the
//! icon's opacity (kde-more.md K224).

use gpui::{
    App, ImageSource, IntoElement, Pixels, RenderOnce, Styled as _, Window, div, img, prelude::*,
};
use native_theme::icons::IconData;

use crate::icons::{OwnColours, greyed, into_image_source};

/// The picture `data` as an icon `size` across.
pub(super) struct OwnIcon {
    pub(super) data: IconData,
    pub(super) size: Pixels,
    pub(super) colours: OwnColours,
}

/// The drawing made of a picture, kept from one frame to the next: the
/// picture, its device size and whether it is in its greys.
#[derive(Default)]
struct Kept(Option<(IconData, u32, bool, Option<ImageSource>)>);

into_element!(OwnIcon);

impl RenderOnce for OwnIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            data,
            size,
            colours: OwnColours { gray, opacity },
        } = self;
        let side = (f32::from(size) * window.scale_factor()).ceil().max(1.0) as u32;
        let kept = window.use_keyed_state("native-own-icon", cx, |_, _| Kept::default());
        let held = match &kept.read(cx).0 {
            Some((was, at, grayed, source)) if *at == side && *grayed == gray && *was == data => {
                Some(source.clone())
            }
            _ => None,
        };
        let source = held.unwrap_or_else(|| {
            let drawn = if gray {
                greyed(&data, side)
            } else {
                Some(data.clone())
            };
            let source = drawn.and_then(|drawn| into_image_source(drawn, None, Some(side)));
            kept.update(cx, |kept, _| {
                kept.0 = Some((data, side, gray, source.clone()));
            });
            source
        });
        div()
            .flex_none()
            .size(size)
            .when_some(opacity, |icon, opacity| icon.opacity(opacity))
            .when_some(source, |icon, source| icon.child(img(source).size(size)))
    }
}
