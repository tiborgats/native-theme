//! A picture in its own colours, as an icon of a widget's part: drawn as it
//! is, or where the part's icon states `Grayscale` in its greys, where it
//! states `Lightened` lightened, at the icon's opacity (kde-more.md K224,
//! K268).

use gpui::{
    App, ImageSource, IntoElement, Pixels, RenderOnce, Styled as _, Window, div, img, prelude::*,
};
use native_theme::icons::IconData;

use crate::icons::{OwnColours, into_image_source};

/// The picture `data` as an icon `size` across.
pub(super) struct OwnIcon {
    pub(super) data: IconData,
    pub(super) size: Pixels,
    pub(super) colours: OwnColours,
}

/// The drawing made of a picture, kept from one frame to the next: the
/// picture, its device size and whether it is in its greys and lightened.
#[derive(Default)]
struct Kept(Option<(IconData, u32, [bool; 2], Option<ImageSource>)>);

into_element!(OwnIcon);

impl RenderOnce for OwnIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            data,
            size,
            colours,
        } = self;
        let side = (f32::from(size) * window.scale_factor()).ceil().max(1.0) as u32;
        let how = [colours.gray, colours.lightened];
        let kept = window.use_keyed_state("native-own-icon", cx, |_, _| Kept::default());
        let held = match &kept.read(cx).0 {
            Some((was, at, drawn, source)) if *at == side && *drawn == how && *was == data => {
                Some(source.clone())
            }
            _ => None,
        };
        let source = held.unwrap_or_else(|| {
            let drawn = colours.recoloured(data.clone(), side);
            let source = drawn.and_then(|drawn| into_image_source(drawn, None, Some(side)));
            kept.update(cx, |kept, _| {
                kept.0 = Some((data, side, how, source.clone()));
            });
            source
        });
        let opacity = colours.opacity;
        div()
            .flex_none()
            .size(size)
            .when_some(opacity, |icon, opacity| icon.opacity(opacity))
            .when_some(source, |icon, source| icon.child(img(source).size(size)))
    }
}
