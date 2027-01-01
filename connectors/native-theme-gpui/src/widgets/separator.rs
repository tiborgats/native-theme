//! `Separator`: a line `separator.thickness` thick in `separator.color`.

use gpui::{
    AnyElement, App, Axis, Hsla, InteractiveElement as _, IntoElement, Pixels, RenderOnce,
    StyleRefinement, Styled, Window, div, px,
};
use gpui_component::StyledExt as _;

use super::table_parts::thin_share;
use super::{ThemeSource, finite, length};
use crate::{Mapped, hsla};

/// What a separator paints, from `SeparatorWidget`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SeparatorLook {
    /// `separator.color`.
    pub color: Hsla,
    /// `separator.thickness`: the line's thickness.
    pub width: Pixels,
    /// `layout.raster_rule`: how a line narrower than a device pixel is
    /// drawn below scale 1.
    pub raster_rule: Option<native_theme::RasterRule>,
}

impl SeparatorLook {
    /// The look of a separator of a 0.8.0 theme: `separator.color`,
    /// `separator.thickness` and `layout.raster_rule`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where the thickness is not finite.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        finite(
            length(r.separator.thickness).map(|width| Self {
                color: hsla(r.separator.color),
                width,
                raster_rule: r.layout.raster_rule,
            }),
            "separator.thickness",
        )
    }
}

/// A solid line across its container, `separator.thickness` thick in
/// `separator.color`, and at least one device pixel thick, a box filled
/// in the colour, which every gpui renderer draws: gpui-component's
/// `Separator` draws its line as an
/// absolute child a literal `px(1.)` thick (separator.rs:114-119), which the
/// caller's style does not reach.
///
/// Without a native theme, or with a width that is not finite, it renders
/// gpui-component's `Separator`.
pub struct Separator {
    axis: Axis,
    style: StyleRefinement,
    /// The line's thickness where the caller states it in place of
    /// `separator.thickness` ([`Separator::thickness`]).
    width: Option<Pixels>,
}

impl Separator {
    /// A line across the container's width.
    #[must_use]
    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
            width: None,
        }
    }

    /// The line `width` thick in place of `separator.thickness`, and at
    /// least one device pixel thick as well: a line the theme states apart,
    /// as a table's grid (`list.grid_width`). Without a native theme,
    /// gpui-component's `Separator` draws its own 1 px.
    #[must_use]
    pub fn thickness(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// A line as tall as the row it stands in, whatever the row's alignment
    /// of its items (`align-self: stretch`, no height of its own); in a
    /// column it has no height. Without a theme it is gpui-component's own,
    /// `h_full`, which takes none in a row whose height comes from its content.
    #[must_use]
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            style: StyleRefinement::default(),
            width: None,
        }
    }

    fn fallback(self) -> AnyElement {
        match self.axis {
            Axis::Horizontal => gpui_component::separator::Separator::horizontal(),
            Axis::Vertical => gpui_component::separator::Separator::vertical(),
        }
        .refine_style(&self.style)
        .into_any_element()
    }
}

impl Styled for Separator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Separator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(look) = ThemeSource::of(cx).and_then(|t| t.look(SeparatorLook::of)) else {
            return self.fallback();
        };
        // The line is a box filled in its colour, at least one device pixel
        // thick. gpui rounds a box's stated size to the device-pixel grid half
        // toward zero (gpui-pre 0.3.12 `src/taffy.rs:534-538`,
        // `src/util.rs:140-142`), so a box `separator.thickness` 0.5 thick
        // (the macOS presets) takes no room on a 1x display; and a line drawn
        // as a border of a box one device pixel thick is drawn by no gpui
        // renderer: the Metal, wgpu and DirectX quad shaders take a pixel's
        // border by the half of the quad its centre lies in, and the one row
        // of such a quad lies on its middle, which takes the opposite, zero,
        // border (gpui-pre-apple 0.3.12 `src/shaders.metal:133-137`,
        // gpui-pre-wgpu 0.3.12 `src/shaders.wgsl:603-611`, gpui-pre-windows
        // 0.3.12 `src/shaders.hlsl:590-593`). A filled box is drawn by them all.
        // Below scale 1 a line narrower than a device pixel is one at the
        // share of its colour the pen covers, where the theme paints as
        // KDE's Qt does (kde-more.md K239; the ruling on scales below 1,
        // rule A): its device pixel is the one gpui lays the box on.
        let scale = window.scale_factor();
        let device_pixel = px(1.0 / scale);
        let width = self.width.unwrap_or(look.width);
        let thickness = width.max(device_pixel);
        let color = thin_share(look.raster_rule, look.color, f32::from(width), scale);
        let line = div().flex_none().bg(color);
        match self.axis {
            Axis::Horizontal => line.w_full().h(thickness),
            Axis::Vertical => line.self_stretch().w(thickness),
        }
        .refine_style(&self.style)
        .debug_selector(|| "native-separator".into())
        .into_any_element()
    }
}
