//! What the window's last frame painted, read the same on either core: one
//! file for both test modules that read painted primitives, the widget
//! tests (`src/widgets/tests.rs`) and the showcase's
//! (`examples/showcase-gpui/tests.rs`), each including it with `#[path]`,
//! so a change to how a frame is read is made once.
//!
//! On gpui-pre the scene's primitives are `painted_quads()` and
//! `painted_underlines()`. On GPUI Fast `painted_quads()` (gpui-fast 0.1.15
//! src/window.rs:3139) reads the scene's own quads only, and since 0.1.10
//! what a rounded overflow clip holds is painted into a clip-group
//! `LayerFrame` instead (src/fast/rounded_clip_scene.rs:1-10, :60-75), so
//! these read `painted_scene()` (src/fast/rounded_clip.rs:232-237) and the
//! scene of every frame with `tile_size == 0` (src/fast/layers/scene.rs:80-93,
//! `LayerContent::scene` :186), clip groups inside clip groups included.
//! Tiled frames, the composited scroll layers, are not followed: every clip
//! group's scene holds a copy of them (rounded_clip_scene.rs, `new_scene`),
//! so their content would be counted more than once; an absence test over
//! a composited scroll layer therefore still sees none of its content.

/// Every quad the window's last frame painted, on either core (module
/// docs). The order is not paint order.
pub(super) fn scene_quads(window: &gpui::Window) -> Vec<gpui::Quad> {
    #[cfg(feature = "gpui-fast")]
    {
        let mut quads = Vec::new();
        for_each_clip_group_scene(window.painted_scene(), &mut |scene| {
            quads.extend(scene.quads.iter().cloned())
        });
        quads
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        window.painted_quads()
    }
}

/// Every underline the window's last frame painted, on either core, read
/// as [`scene_quads`] reads the quads: a clip group's scene takes every
/// kind of primitive.
pub(super) fn scene_underlines(window: &gpui::Window) -> Vec<gpui::Underline> {
    #[cfg(feature = "gpui-fast")]
    {
        let mut underlines = Vec::new();
        for_each_clip_group_scene(window.painted_scene(), &mut |scene| {
            underlines.extend(scene.underlines.iter().cloned())
        });
        underlines
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        window.painted_underlines()
    }
}

/// The monochrome sprites the window's last frame painted, glyphs among
/// them, as their bounds and their colours, read as [`scene_quads`] reads
/// the quads: a glyph is a monochrome sprite (gpui-fast 0.1.16
/// src/window.rs, `Window::paint_glyph`; the test window renders no
/// subpixel glyph, src/platform/test/window.rs,
/// `is_subpixel_rendering_supported`), and so is an SVG icon
/// (`Window::paint_svg`). GPUI Fast only, and only where the
/// platform's text system rasterizes glyphs: gpui's test one gives every
/// glyph empty raster bounds, so nothing is painted for it
/// (src/platform.rs, `NoopTextSystem::glyph_raster_bounds`).
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the widget tests read no glyph")]
pub(super) fn scene_glyphs(
    window: &gpui::Window,
) -> Vec<(gpui::Bounds<gpui::ScaledPixels>, gpui::Hsla)> {
    let mut glyphs = Vec::new();
    for_each_clip_group_scene(window.painted_scene(), &mut |scene| {
        glyphs.extend(scene.monochrome_sprites.iter().map(|s| (s.bounds, s.color)))
    });
    glyphs
}

/// Every shadow the window's last frame painted, read as [`scene_quads`]
/// reads the quads. GPUI Fast only: gpui-pre gives a test no read of its
/// scene's shadows (gpui-pre 0.3.12 src/window.rs has `painted_quads` and
/// `painted_underlines` alone).
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the widget tests read the scene's own shadows")]
pub(super) fn scene_shadows(window: &gpui::Window) -> Vec<gpui::Shadow> {
    let mut shadows = Vec::new();
    for_each_clip_group_scene(window.painted_scene(), &mut |scene| {
        shadows.extend(scene.shadows.iter().cloned())
    });
    shadows
}

/// `scene`, then the scene of each of its clip-group frames, depth first.
#[cfg(feature = "gpui-fast")]
fn for_each_clip_group_scene(scene: &gpui::Scene, f: &mut impl FnMut(&gpui::Scene)) {
    f(scene);
    for frame in &scene.layers.frames {
        if frame.tile_size == 0
            && let Some(group) = frame.content.scene()
        {
            for_each_clip_group_scene(group, f);
        }
    }
}
