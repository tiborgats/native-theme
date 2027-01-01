//! What the window's last frame painted, read the same on either core: one
//! file for both test modules that read painted primitives, the widget
//! tests (`src/widgets/tests.rs`) and the showcase's
//! (`examples/showcase-gpui/tests.rs`), each including it with `#[path]`,
//! so a change to how a frame is read is made once.
//!
//! On official GPUI the scene's primitives are `painted_quads()` and
//! `painted_underlines()`. On GPUI Fast `painted_quads()` (gpui-fast 0.1.15
//! src/window.rs:3139) reads the scene's own quads only, and since 0.1.10
//! what a rounded overflow clip holds is painted into a clip-group
//! `LayerFrame` instead (src/fast/rounded_clip_scene.rs:1-10, :79-96), so
//! these read `painted_scene()` (src/fast/rounded_clip.rs:266-271) and the
//! scene of every frame with `tile_size == 0` (src/fast/layers/scene.rs:80-93,
//! `LayerContent::scene` :186), clip groups inside clip groups included.
//! A tiled frame, a composited scroll layer (an area that scrolled on two
//! frames in a row, src/fast/layers/policy.rs), is read too, once: in the
//! scene its tiles are composited in, moved to where they show and cut to the
//! area's viewport ([`layer_place`], [`shown`]). Every clip group's scene holds a copy of
//! each tiled frame (rounded_clip_scene.rs, `new_scene`), but the tiles of
//! its own alone. What a layer draws over its tiles, its paths among it, is in
//! that scene already (src/fast/layers/overlay.rs). [`painted_place`] and
//! [`scene_place`] alone look into no scroll layer.
//!
//! Both cores record a quad with a border or a corner radius as pieces: an
//! interior with no border and no corner radius, its mask cut to the
//! interior, and up to four strips round it (gpui-pre 0.3.15
//! src/window.rs:5159-5247, gpui-fast 0.1.20 src/window.rs:5219-5311,
//! `Window::insert_quad`). [`scene_quads`] puts the pieces of each quad back
//! together ([`rebuild_quads`]), so a reader sees a quad as it was painted;
//! [`scene_quad_pieces`] reads the pieces.

use std::collections::{HashMap, HashSet};

/// Every quad the window's last frame painted, on either core (module
/// docs), each split quad rebuilt from its pieces ([`rebuild_quads`]). On
/// official GPUI the order is paint order, a rebuilt quad at its last piece's
/// place; on GPUI Fast it is not paint order.
pub(super) fn scene_quads(window: &gpui::Window) -> Vec<gpui::Quad> {
    #[cfg(feature = "gpui-fast")]
    {
        let mut quads = Vec::new();
        for_each_scene(window.painted_scene(), &mut |scene| {
            quads.extend(rebuild_quads(&scene.quads))
        });
        quads
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        rebuild_quads(&window.painted_quads())
    }
}

/// Every quad the window's last frame painted, as [`scene_quads`] reads
/// them, with the fill of a part that ends under its line put back into the
/// quad of that line: a line with no fill of its own takes the last quad
/// with no line painted before it (on GPUI Fast, whose scene is not in paint
/// order, the last of all), not cut to a strip, whose four sides lie under
/// the line, so a part is one quad on its box, filled and outlined, wherever
/// its `StrokeAlign` ends the fill. Where that is within a device pixel, the band
/// of the fill's colour over that pixel's share is left out.
#[allow(dead_code, reason = "the showcase's tests read the quads alone")]
pub(super) fn part_quads(window: &gpui::Window) -> Vec<gpui::Quad> {
    let mut quads = scene_quads(window);
    let shares: Vec<bool> = quads
        .iter()
        .map(|band| {
            let bare = band.background.is_transparent() && band.border_widths.top.0 == 1.0;
            let of_fill = |fill: &gpui::Quad| {
                fill.background.as_solid().is_some_and(|fill| {
                    let same = |a: f32, b: f32| (a - b).abs() < 1e-4;
                    let line = band.border_color;
                    same(fill.h, line.h)
                        && same(fill.s, line.s)
                        && same(fill.l, line.l)
                        && line.a < fill.a
                }) && ends_under(fill, band)
            };
            let under_a_line = |line: &gpui::Quad| {
                line.background.is_transparent()
                    && line.border_color != band.border_color
                    && band.bounds.intersect(&line.bounds) == band.bounds
                    && line.border_widths.top.0 >= 1.0
            };
            bare && quads.iter().any(of_fill) && quads.iter().any(under_a_line)
        })
        .collect();
    let mut share = shares.into_iter();
    quads.retain(|_| share.next() != Some(true));
    let mut at = 0;
    while let Some(line) = quads.get(at) {
        let bare = line.background.is_transparent() && line.border_widths.top.0 > 0.0;
        let before = if cfg!(feature = "gpui-fast") {
            quads.len()
        } else {
            at
        };
        let under = quads
            .iter()
            .take(before)
            .rposition(|fill| bare && ends_under(fill, line) && !a_strip_of(fill, line));
        if let Some(under) = under {
            let background = quads.get(under).map(|fill| fill.background);
            if let (Some(line), Some(background)) = (quads.get_mut(at), background) {
                line.background = background;
            }
            quads.remove(under);
            if under < at {
                at -= 1;
            }
        }
        at += 1;
    }
    quads
}

/// Whether `fill` is cut to a strip that leaves out the middle of `line`,
/// which shows: a tab's indicator, drawn in the tab's own shape, is none of
/// its fill.
fn a_strip_of(fill: &gpui::Quad, line: &gpui::Quad) -> bool {
    let middle = line.bounds.center();
    line.content_mask.bounds.contains(&middle) && !fill.content_mask.bounds.contains(&middle)
}

/// Whether `fill`, a quad with no line, ends inside or at the line of `line`
/// on each side.
fn ends_under(fill: &gpui::Quad, line: &gpui::Quad) -> bool {
    let (f, l, w) = (fill.bounds, line.bounds, line.border_widths);
    let under = |gap: f32, width: f32| gap > -0.01 && gap < width + 0.01;
    !fill.background.is_transparent()
        && [
            fill.border_widths.top,
            fill.border_widths.right,
            fill.border_widths.bottom,
            fill.border_widths.left,
        ]
        .iter()
        .all(|width| width.0 == 0.0)
        && under(f.top().0 - l.top().0, w.top.0)
        && under(l.right().0 - f.right().0, w.right.0)
        && under(l.bottom().0 - f.bottom().0, w.bottom.0)
        && under(f.left().0 - l.left().0, w.left.0)
}

/// Every quad the window's last frame painted, read as [`scene_quads`]
/// reads them but with a split quad's pieces as they were recorded.
#[allow(dead_code, reason = "the showcase's tests read no piece")]
pub(super) fn scene_quad_pieces(window: &gpui::Window) -> Vec<gpui::Quad> {
    #[cfg(feature = "gpui-fast")]
    {
        let mut quads = Vec::new();
        for_each_scene(window.painted_scene(), &mut |scene| {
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
        for_each_scene(window.painted_scene(), &mut |scene| {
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
pub(super) fn scene_glyphs(
    window: &gpui::Window,
) -> Vec<(gpui::Bounds<gpui::ScaledPixels>, gpui::Hsla)> {
    let mut glyphs = Vec::new();
    for_each_scene(window.painted_scene(), &mut |scene| {
        glyphs.extend(scene.monochrome_sprites.iter().map(|s| (s.bounds, s.color)))
    });
    glyphs
}

/// A text system that lays text out as gpui's test one does and gives
/// every glyph one device pixel to paint: gpui's test one gives every glyph
/// empty raster bounds, so a frame laid out with it paints no glyph at all
/// (gpui-fast src/platform.rs, `NoopTextSystem::glyph_raster_bounds`), and a
/// glyph's colour cannot be read from it ([`scene_glyphs`]). With this one
/// each glyph is a sprite in its run's colour, at the glyph's origin, and
/// one of a line set in bold is two device pixels high.
#[cfg(feature = "gpui-fast")]
pub(super) struct PaintedGlyphs;

/// The font [`PaintedGlyphs`] gives for every bold one; gpui's test one
/// gives `FontId(1)` for every font.
#[cfg(feature = "gpui-fast")]
const BOLD: gpui::FontId = gpui::FontId(2);

#[cfg(feature = "gpui-fast")]
impl gpui::PlatformTextSystem for PaintedGlyphs {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
        gpui::NoopTextSystem.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        gpui::NoopTextSystem.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<gpui::FontId> {
        if descriptor.weight >= gpui::FontWeight::BOLD {
            return Ok(BOLD);
        }
        gpui::NoopTextSystem.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: gpui::FontId) -> gpui::FontMetrics {
        gpui::NoopTextSystem.font_metrics(font_id)
    }
    fn typographic_bounds(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<gpui::Bounds<f32>> {
        gpui::NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }
    fn advance(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<gpui::Size<f32>> {
        gpui::NoopTextSystem.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        gpui::NoopTextSystem.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &gpui::RenderGlyphParams,
    ) -> gpui::Result<gpui::Bounds<gpui::DevicePixels>> {
        let height = if params.font_id == BOLD { 2 } else { 1 };
        Ok(gpui::Bounds {
            origin: gpui::point(gpui::DevicePixels(0), gpui::DevicePixels(0)),
            size: gpui::size(gpui::DevicePixels(1), gpui::DevicePixels(height)),
        })
    }
    fn rasterize_glyph(
        &self,
        _: &gpui::RenderGlyphParams,
        raster_bounds: gpui::Bounds<gpui::DevicePixels>,
    ) -> gpui::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        Ok((raster_bounds.size, vec![u8::MAX]))
    }
    fn layout_line(
        &self,
        text: &str,
        font_size: gpui::Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        #[allow(
            clippy::disallowed_methods,
            reason = "gpui's no-op test text system, not the Linux or macOS one the ban is for"
        )]
        let mut line = gpui::NoopTextSystem.layout_line(text, font_size, runs);
        if runs.iter().any(|run| run.font_id == BOLD) {
            line.runs.iter_mut().for_each(|run| run.font_id = BOLD);
        }
        line
    }
    fn recommended_rendering_mode(
        &self,
        font_id: gpui::FontId,
        font_size: gpui::Pixels,
    ) -> gpui::TextRenderingMode {
        gpui::NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

/// The rotation and scale of each monochrome sprite the window's last frame
/// painted (an SVG icon among them, [`scene_glyphs`]), row-major, read as
/// [`scene_quads`] reads the quads. GPUI Fast only, as [`scene_glyphs`].
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the showcase's tests read no turn")]
pub(super) fn scene_sprite_turns(window: &gpui::Window) -> Vec<[[f32; 2]; 2]> {
    let mut turns = Vec::new();
    for_each_scene(window.painted_scene(), &mut |scene| {
        turns.extend(
            scene
                .monochrome_sprites
                .iter()
                .map(|s| s.transformation.rotation_scale),
        )
    });
    turns
}

/// The box, in device pixels, and the opacity of each image the window's
/// last frame painted, read as [`scene_quads`] reads the quads. GPUI Fast
/// only, as [`scene_glyphs`].
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the showcase's tests read no image")]
pub(super) fn scene_images(window: &gpui::Window) -> Vec<(gpui::Bounds<gpui::ScaledPixels>, f32)> {
    let mut images = Vec::new();
    for_each_scene(window.painted_scene(), &mut |scene| {
        images.extend(
            scene
                .polychrome_sprites
                .iter()
                .map(|s| (s.bounds, s.opacity)),
        )
    });
    images
}

/// Every shadow the window's last frame painted, read as [`scene_quads`]
/// reads the quads. GPUI Fast only: official GPUI gives a test no read of its
/// scene's shadows (gpui-pre 0.3.12 src/window.rs has `painted_quads` and
/// `painted_underlines` alone).
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the widget tests read the scene's own shadows")]
pub(super) fn scene_shadows(window: &gpui::Window) -> Vec<gpui::Shadow> {
    let mut shadows = Vec::new();
    for_each_scene(window.painted_scene(), &mut |scene| {
        shadows.extend(scene.shadows.iter().cloned())
    });
    shadows
}

/// Every path the window's last frame painted, read as [`scene_quads`] reads
/// the quads: the bounds of the pixels each paints, in device pixels, and
/// its colour where it is one colour. GPUI Fast only: official GPUI gives a
/// test no read of its scene's paths (gpui 0.3.0 src/window.rs has
/// `painted_quads` and `painted_underlines` alone). A path's paint is
/// crate-private on GPUI Fast; `PaintedPath::append_to` hands it out
/// (gpui-fast 0.1.23 src/scene.rs, `PaintedPath`, `PathPaint`).
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the widget tests read no path")]
pub(super) fn scene_paths(
    window: &gpui::Window,
) -> Vec<(gpui::Bounds<gpui::ScaledPixels>, Option<gpui::Hsla>)> {
    let mut paths = Vec::new();
    for_each_scene(window.painted_scene(), &mut |scene| {
        for path in &scene.paths {
            let mut paints = Vec::new();
            path.append_to(&mut paints, &mut Vec::new(), &mut Vec::new());
            let colour = paints.first().and_then(|paint| paint.color.as_solid());
            paths.push((path.painted_bounds(), colour));
        }
    });
    paths
}

/// Where the window's last frame draws the first quad `pick` chooses, as
/// `(order, kind, place)`: a later place is drawn over an earlier one. On
/// official GPUI the quad's own order, its kind 0, and its place among the
/// quads ([`scene_quads`]). On GPUI Fast a quad inside a rounded clip is
/// drawn in its clip group's scene, whose orders are its own, and the group
/// is drawn in its parent's scene as one polychrome sprite (gpui-fast
/// 0.1.24 src/fast/rounded_clip_scene.rs, `compile`): there the place is the
/// group sprite's in the window's own scene, its kind 1 (a polychrome
/// sprite is drawn after a quad of its order, `PrimitiveKind`), the place of
/// a quad outside every clip its own, kind 0. A quad of one clip group
/// against a quad of another or of the window's scene is compared only so.
#[allow(dead_code, reason = "the showcase's tests read the quads alone")]
pub(super) fn painted_place(
    window: &gpui::Window,
    pick: &dyn Fn(&gpui::Quad) -> bool,
) -> Option<(u32, u8, usize)> {
    #[cfg(feature = "gpui-fast")]
    {
        place_in(window.painted_scene(), pick)
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        let quads = rebuild_quads(&window.painted_quads());
        let place = quads.iter().position(pick)?;
        quads.get(place).map(|quad| (quad.order, 0, place))
    }
}

/// [`painted_place`] in `scene` and the clip groups inside it.
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the showcase's tests read the quads alone")]
fn place_in(scene: &gpui::Scene, pick: &dyn Fn(&gpui::Quad) -> bool) -> Option<(u32, u8, usize)> {
    // A clip group's frame key and its sprite's texture index
    // (rounded_clip_scene.rs, `CLIP_TEXTURE_BASE`, `compile`).
    const GROUP_KEYS: u32 = 0x0100_0000;
    const GROUP_TEXTURES: u32 = 0xF100_0000;
    let quads = rebuild_quads(&scene.quads);
    if let Some(place) = quads.iter().position(pick) {
        return quads.get(place).map(|quad| (quad.order, 0, place));
    }
    scene.layers.frames.iter().find_map(|frame| {
        let group = frame.content.scene().filter(|_| frame.tile_size == 0)?;
        place_in(group, pick)?;
        let texture = frame
            .key
            .0
            .checked_sub(GROUP_KEYS)
            .and_then(|slot| GROUP_TEXTURES.checked_add(slot))?;
        scene
            .polychrome_sprites
            .iter()
            .enumerate()
            .find(|(_, sprite)| sprite.tile.texture_id.index == texture)
            .map(|(place, sprite)| (sprite.order, 1, place))
    })
}

/// Where the window's last frame draws the first quad `pick` chooses, within
/// the scene that holds it, as `(scenes, order, place)`: `scenes` the
/// clip-group frames, each by its index among its scene's frames, from the
/// window's scene down to that scene (empty for the window's own scene,
/// always on official GPUI), and the quad's order and its place among that
/// scene's quads ([`rebuild_quads`]). Two quads' orders and places are
/// comparable only where their `scenes` are equal; where they are not,
/// [`painted_place`] compares them.
#[allow(dead_code, reason = "the showcase's tests read the quads alone")]
pub(super) fn scene_place(
    window: &gpui::Window,
    pick: &dyn Fn(&gpui::Quad) -> bool,
) -> Option<(Vec<usize>, u32, usize)> {
    #[cfg(feature = "gpui-fast")]
    {
        scene_place_in(window.painted_scene(), pick)
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        let quads = rebuild_quads(&window.painted_quads());
        let place = quads.iter().position(pick)?;
        quads.get(place).map(|quad| (Vec::new(), quad.order, place))
    }
}

/// [`scene_place`] in `scene` and the clip groups inside it.
#[cfg(feature = "gpui-fast")]
#[allow(dead_code, reason = "the showcase's tests read the quads alone")]
fn scene_place_in(
    scene: &gpui::Scene,
    pick: &dyn Fn(&gpui::Quad) -> bool,
) -> Option<(Vec<usize>, u32, usize)> {
    let quads = rebuild_quads(&scene.quads);
    if let Some(place) = quads.iter().position(pick) {
        return quads.get(place).map(|quad| (Vec::new(), quad.order, place));
    }
    scene
        .layers
        .frames
        .iter()
        .enumerate()
        .find_map(|(index, frame)| {
            let group = frame.content.scene().filter(|_| frame.tile_size == 0)?;
            let (mut scenes, order, place) = scene_place_in(group, pick)?;
            scenes.insert(0, index);
            Some((scenes, order, place))
        })
}

/// `scene`, then, depth first, the scene of each of its clip-group frames and
/// of each scroll layer composited in it, the layer's as it shows.
#[cfg(feature = "gpui-fast")]
fn for_each_scene(scene: &gpui::Scene, f: &mut dyn FnMut(&gpui::Scene)) {
    f(scene);
    for frame in &scene.layers.frames {
        let Some(content) = frame.content.scene() else {
            continue;
        };
        if frame.tile_size == 0 {
            for_each_scene(content, f);
        } else if let Some((moved, viewport)) = layer_place(scene, frame) {
            for_each_scene(content, &mut |part| f(&shown(part, moved, viewport)));
        }
    }
}

/// How far `scene` moves the content of the scroll layer `frame`, and the
/// viewport it shows in; `None` where `scene` composites no tile of it, as in
/// a clip group's scene that only holds its copy.
///
/// The content is stored where it lies before scrolling. A tile's sprite says
/// how far it is moved, its place less the tile's own, and its mask is the
/// viewport (gpui-fast 0.1.25 src/fast/layers/paint.rs, `insert_tile_quads`).
#[cfg(feature = "gpui-fast")]
fn layer_place(
    scene: &gpui::Scene,
    frame: &gpui::LayerFrame,
) -> Option<(
    gpui::Point<gpui::ScaledPixels>,
    gpui::Bounds<gpui::ScaledPixels>,
)> {
    scene.polychrome_sprites.iter().find_map(|sprite| {
        let (layer, tile) = gpui::decode_layer_tile(sprite.tile.texture_id, sprite.tile.tile_id)?;
        (layer == frame.key).then(|| {
            (
                sprite.bounds.origin - frame.tile_bounds(tile).origin,
                sprite.content_mask.bounds,
            )
        })
    })
}

/// What shows of `content`, a scene of a scroll layer's content, moved by
/// `moved` and seen through `viewport`: the primitives the readers of this
/// file read. More of the content is painted than shows; a primitive none of
/// which shows is left out, as a frame without the layer leaves it out
/// (gpui-fast 0.1.25 src/scene.rs, `Scene::try_insert_primitive`).
#[cfg(feature = "gpui-fast")]
fn shown(
    content: &gpui::Scene,
    moved: gpui::Point<gpui::ScaledPixels>,
    viewport: gpui::Bounds<gpui::ScaledPixels>,
) -> gpui::Scene {
    // Moves a primitive's bounds and its mask; whether any of it shows.
    let place = |bounds: &mut gpui::Bounds<gpui::ScaledPixels>,
                 mask: &mut gpui::ContentMask<gpui::ScaledPixels>| {
        bounds.origin = bounds.origin + moved;
        mask.bounds.origin = mask.bounds.origin + moved;
        mask.bounds = mask.bounds.intersect(&viewport);
        !bounds.intersect(&mask.bounds).is_empty()
    };
    let mut shown = gpui::Scene::default();
    for mut quad in content.quads.iter().copied() {
        if place(&mut quad.bounds, &mut quad.content_mask) {
            shown.quads.push(quad);
        }
    }
    for mut underline in content.underlines.iter().copied() {
        if place(&mut underline.bounds, &mut underline.content_mask) {
            shown.underlines.push(underline);
        }
    }
    for mut shadow in content.shadows.iter().copied() {
        if place(&mut shadow.bounds, &mut shadow.content_mask) {
            shadow.shape_bounds.origin = shadow.shape_bounds.origin + moved;
            shown.shadows.push(shadow);
        }
    }
    for mut sprite in content.monochrome_sprites.iter().copied() {
        if place(&mut sprite.bounds, &mut sprite.content_mask) {
            shown.monochrome_sprites.push(sprite);
        }
    }
    for mut sprite in content.polychrome_sprites.iter().copied() {
        if place(&mut sprite.bounds, &mut sprite.content_mask) {
            shown.polychrome_sprites.push(sprite);
        }
    }
    shown
}

/// A quad of [`rebuild_quads_checked`]: one as it was recorded, or one put
/// back together from its pieces.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rebuilt {
    /// The quad.
    pub(super) quad: gpui::Quad,
    /// Whether the quad is a plain border an enclosing content mask cut, so
    /// that each border width is the thickness of what shows of its strip
    /// (0 for a strip cut away), a lower bound of the painted width.
    #[allow(dead_code, reason = "the showcase's tests read the quads alone")]
    pub(super) clipped_plain_border: bool,
}

/// `quads`, one scene's, with the pieces of each split quad put back into
/// the quad ([`rebuild_quads_checked`]).
pub(super) fn rebuild_quads(quads: &[gpui::Quad]) -> Vec<gpui::Quad> {
    rebuild_quads_checked(quads)
        .into_iter()
        .map(|rebuilt| rebuilt.quad)
        .collect()
}

/// `quads`, one scene's, with the pieces of each split quad put back into
/// the quad, in their order, a rebuilt quad at its last piece's place with
/// the greatest `order` of its pieces.
///
/// Pieces of one quad share its bounds, border colour and border style,
/// and their masks, clipped to the bounds, do not overlap; they need not be
/// next to each other. A quad with a corner radius, a dashed border or a
/// translucent border over a fill keeps its radii, border widths and fill
/// on every strip, its interior the same fill with neither; it is rebuilt
/// from a strip. A plain border's strips are fills in the border colour
/// round an interior with a fill of its own, if any ([`plain_interiors`]);
/// their sides are found from the interior, or else from the edges they
/// touch and their shape ([`side_of`]), and each border width is its
/// strip's thickness. A rebuilt quad's mask is the bounding box of its
/// pieces' masks. A quad whose interior is empty is recorded whole and
/// stays so.
///
/// Limits. The pieces of two quads painted at one bounds in one border
/// colour and style that fit together as one (a border with no fill and a
/// filled one painted over it, or a top edge and a bottom edge painted
/// apart) are read as one quad: the draw order does not tell them apart,
/// since on either core the pieces of one quad can carry different orders
/// (on official GPUI each takes its own; on GPUI Fast a chart's hover halo was
/// read with its five pieces at two orders). A quad whose fill is its opaque
/// border colour and whose border has fewer than four sides is read with
/// its interior as a strip: the same pixels, but its widths are not
/// recovered. Where a mask leaves so little that two strips claim one side,
/// the group stays as its recorded pieces.
pub(super) fn rebuild_quads_checked(quads: &[gpui::Quad]) -> Vec<Rebuilt> {
    let mut groups: Vec<Vec<(usize, gpui::Quad)>> = Vec::new();
    let mut by_key: HashMap<([u32; 8], gpui::BorderStyle), Vec<usize>> = HashMap::new();
    for (ix, quad) in quads.iter().enumerate() {
        if !is_piece(quad) {
            continue;
        }
        let candidates = by_key.entry(piece_key(quad)).or_default();
        let joins = candidates.iter().copied().find(|g| {
            groups.get(*g).is_some_and(|members| {
                let piece = clipped(quad);
                let joined: Vec<gpui::Quad> =
                    members.iter().map(|(_, m)| *m).chain([*quad]).collect();
                members.iter().all(|(_, m)| !clipped(m).intersects(&piece)) && fits(&joined)
            })
        });
        match joins.and_then(|g| groups.get_mut(g)) {
            Some(members) => members.push((ix, *quad)),
            None => {
                candidates.push(groups.len());
                groups.push(vec![(ix, *quad)]);
            }
        }
    }
    let mut at_last: HashMap<usize, Rebuilt> = HashMap::new();
    let mut joined: HashSet<usize> = HashSet::new();
    for members in &groups {
        let pieces: Vec<gpui::Quad> = members.iter().map(|(_, q)| *q).collect();
        if let (Some(rebuilt), Some((last, _))) = (rebuild(&pieces), members.last()) {
            joined.extend(members.iter().map(|(ix, _)| *ix));
            at_last.insert(*last, rebuilt);
        }
    }
    quads
        .iter()
        .enumerate()
        .filter_map(|(ix, quad)| match at_last.remove(&ix) {
            Some(rebuilt) => Some(rebuilt),
            None if joined.contains(&ix) => None,
            None => Some(Rebuilt {
                quad: *quad,
                clipped_plain_border: false,
            }),
        })
        .collect()
}

/// The grid GPUI Fast shrinks a split quad's interior onto, in steps of a
/// device pixel (gpui-fast 0.1.20 src/fast/layers/paint.rs, `PATH_GRID` and
/// `snap_inside`): a strip round the interior can be thicker than its
/// border by less than one step, which the rebuild accepts as the same.
pub(super) const GRID_STEP: f32 = 1. / 256.;

/// Whether two device lengths are the same within one [`GRID_STEP`].
fn near(a: gpui::ScaledPixels, b: gpui::ScaledPixels) -> bool {
    (a.0 - b.0).abs() <= GRID_STEP
}

/// Whether two device rectangles are the same within one [`GRID_STEP`] on
/// each edge.
fn same(a: gpui::Bounds<gpui::ScaledPixels>, b: gpui::Bounds<gpui::ScaledPixels>) -> bool {
    near(a.left(), b.left())
        && near(a.top(), b.top())
        && near(a.right(), b.right())
        && near(a.bottom(), b.bottom())
}

/// What of `quad` shows: its bounds cut to its mask.
fn clipped(quad: &gpui::Quad) -> gpui::Bounds<gpui::ScaledPixels> {
    quad.bounds.intersect(&quad.content_mask.bounds)
}

/// Whether `quad` can be a piece of a split quad: its mask cuts its bounds
/// and leaves something. A quad that shows whole is no piece.
fn is_piece(quad: &gpui::Quad) -> bool {
    let shown = clipped(quad);
    !shown.is_empty() && shown != quad.bounds
}

/// What the pieces of one quad share: its bounds, its border colour and its
/// border style.
fn piece_key(quad: &gpui::Quad) -> ([u32; 8], gpui::BorderStyle) {
    let (b, c) = (quad.bounds, quad.border_color);
    (
        [
            b.origin.x.0.to_bits(),
            b.origin.y.0.to_bits(),
            b.size.width.0.to_bits(),
            b.size.height.0.to_bits(),
            c.h.to_bits(),
            c.s.to_bits(),
            c.l.to_bits(),
            c.a.to_bits(),
        ],
        quad.border_style,
    )
}

/// Whether `quad` has neither a border width nor a corner radius: a plain
/// border's strip or any split quad's interior.
fn flat(quad: &gpui::Quad) -> bool {
    quad.border_widths == gpui::Edges::default() && quad.corner_radii == gpui::Corners::default()
}

/// The indices of the interiors among a plain border's flat `pieces`: the
/// fills not in the border colour; where there are none, the fills in it
/// that touch no edge of the box the pieces show together. A strip touches
/// an edge of that box even where a mask cuts it inside its thickness.
fn plain_interiors(pieces: &[gpui::Quad]) -> Vec<usize> {
    let own: Vec<usize> = pieces
        .iter()
        .enumerate()
        .filter(|(_, q)| q.background != gpui::Background::from(q.border_color))
        .map(|(ix, _)| ix)
        .collect();
    if !own.is_empty() {
        return own;
    }
    let Some(shown) = pieces.iter().map(clipped).reduce(|a, b| a.join(&b)) else {
        return own;
    };
    pieces
        .iter()
        .enumerate()
        .filter(|(_, q)| touching(clipped(q), shown) == [false; 4])
        .map(|(ix, _)| ix)
        .collect()
}

/// Which edges of `bounds` the rectangle `shown` touches: top, right,
/// bottom and left.
fn touching(
    shown: gpui::Bounds<gpui::ScaledPixels>,
    bounds: gpui::Bounds<gpui::ScaledPixels>,
) -> [bool; 4] {
    [
        near(shown.top(), bounds.top()),
        near(shown.right(), bounds.right()),
        near(shown.bottom(), bounds.bottom()),
        near(shown.left(), bounds.left()),
    ]
}

/// Whether `pieces`, of one bounds, border colour and border style, can be
/// one split quad's: strips with a corner radius or a border width, all
/// alike, and at most one interior in their fill; or a plain border's
/// strips and at most one interior.
fn fits(pieces: &[gpui::Quad]) -> bool {
    let mut strips = pieces.iter().filter(|q| !flat(q));
    let flats = pieces.iter().filter(|q| flat(q));
    match strips.next() {
        Some(first) => {
            strips.all(|q| {
                q.background == first.background
                    && q.corner_radii == first.corner_radii
                    && q.border_widths == first.border_widths
            }) && flats.clone().all(|q| q.background == first.background)
                && flats.count() <= 1
        }
        None => plain_interiors(pieces).len() <= 1,
    }
}

/// A side of a quad: the index of its border width in [`touching`]'s order.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

/// The side of its plain border the strip `shown` lies on: against the
/// interior `inside` where there is one; else by the edges of `bounds` it
/// touches, as an uncut strip touches them (top and bottom strips span the
/// width, left and right ones lie between them, gpui-pre 0.3.15
/// src/window.rs:5216-5237); else, for a strip a mask cut, by its shape (a
/// strip wider than tall lies on the top or the bottom) and the nearer of
/// the two edges.
fn side_of(
    shown: gpui::Bounds<gpui::ScaledPixels>,
    bounds: gpui::Bounds<gpui::ScaledPixels>,
    inside: Option<gpui::Bounds<gpui::ScaledPixels>>,
) -> Option<Side> {
    if let Some(i) = inside {
        let at_most = |a: gpui::ScaledPixels, b: gpui::ScaledPixels| a.0 <= b.0 + GRID_STEP;
        return if at_most(shown.bottom(), i.top()) {
            Some(Side::Top)
        } else if at_most(i.bottom(), shown.top()) {
            Some(Side::Bottom)
        } else if at_most(shown.right(), i.left()) {
            Some(Side::Left)
        } else if at_most(i.right(), shown.left()) {
            Some(Side::Right)
        } else {
            None
        };
    }
    match touching(shown, bounds) {
        [true, true, false, true] => return Some(Side::Top),
        [false, true, true, true] => return Some(Side::Bottom),
        [true, false, true, true] => return Some(Side::Left),
        [true, true, true, false] => return Some(Side::Right),
        _ => {}
    }
    let (width, height) = (shown.size.width.0, shown.size.height.0);
    if width > height {
        if shown.top().0 - bounds.top().0 <= bounds.bottom().0 - shown.bottom().0 {
            Some(Side::Top)
        } else {
            Some(Side::Bottom)
        }
    } else if height > width {
        if shown.left().0 - bounds.left().0 <= bounds.right().0 - shown.right().0 {
            Some(Side::Left)
        } else {
            Some(Side::Right)
        }
    } else {
        None
    }
}

/// The quad `pieces`, one group of [`rebuild_quads_checked`], were split
/// from, or `None` where they are not a split quad's.
fn rebuild(pieces: &[gpui::Quad]) -> Option<Rebuilt> {
    let last = pieces.last()?;
    let order = pieces.iter().map(|q| q.order).max()?;
    let content_mask = gpui::ContentMask {
        bounds: pieces
            .iter()
            .map(|q| q.content_mask.bounds)
            .reduce(|a, b| a.join(&b))?,
    };
    if let Some(strip) = pieces.iter().find(|q| !flat(q)) {
        return (pieces.len() > 1).then_some(Rebuilt {
            quad: gpui::Quad {
                order,
                content_mask,
                ..*strip
            },
            clipped_plain_border: false,
        });
    }
    let interior_ix = match plain_interiors(pieces).as_slice() {
        [] => None,
        [ix] => Some(*ix),
        _ => return None,
    };
    let interior = interior_ix.and_then(|ix| pieces.get(ix));
    let inside = interior.map(clipped);
    let bounds = last.bounds;
    let mut widths: [Option<(gpui::ScaledPixels, gpui::Bounds<gpui::ScaledPixels>)>; 4] = [None; 4];
    let strips = pieces
        .iter()
        .enumerate()
        .filter(|(ix, _)| Some(*ix) != interior_ix)
        .map(|(_, q)| q);
    for strip in strips {
        let shown = clipped(strip);
        let side = side_of(shown, bounds, inside)?;
        let thickness = match side {
            Side::Top | Side::Bottom => shown.size.height,
            Side::Right | Side::Left => shown.size.width,
        };
        let slot = widths.get_mut(side as usize)?;
        if slot.is_some() {
            return None;
        }
        *slot = Some((thickness, shown));
    }
    if widths.iter().all(Option::is_none) {
        return None;
    }
    let width = |side: Side| {
        widths
            .get(side as usize)
            .copied()
            .flatten()
            .map_or(gpui::ScaledPixels(0.), |(w, _)| w)
    };
    let border_widths = gpui::Edges {
        top: width(Side::Top),
        right: width(Side::Right),
        bottom: width(Side::Bottom),
        left: width(Side::Left),
    };
    // The pieces a plain border of these widths is split into, uncut: where
    // what shows differs, an enclosing mask cut the quad.
    let (l, t, r, b) = (bounds.left(), bounds.top(), bounds.right(), bounds.bottom());
    let (it, ib) = (t + border_widths.top, b - border_widths.bottom);
    let corners =
        |x0, y0, x1, y1| gpui::Bounds::from_corners(gpui::point(x0, y0), gpui::point(x1, y1));
    let uncut = |side: Side| match side {
        Side::Top => corners(l, t, r, it),
        Side::Bottom => corners(l, ib, r, b),
        Side::Left => corners(l, it, l + border_widths.left, ib),
        Side::Right => corners(r - border_widths.right, it, r, ib),
    };
    let interior_uncut = corners(l + border_widths.left, it, r - border_widths.right, ib);
    let whole = [Side::Top, Side::Right, Side::Bottom, Side::Left]
        .into_iter()
        .all(|side| {
            widths
                .get(side as usize)
                .copied()
                .flatten()
                .is_none_or(|(_, shown)| same(shown, uncut(side)))
        })
        && inside.is_none_or(|i| same(i, interior_uncut));
    Some(Rebuilt {
        quad: gpui::Quad {
            order,
            border_style: last.border_style,
            bounds,
            content_mask,
            background: interior.map_or_else(gpui::Background::default, |i| i.background),
            border_color: last.border_color,
            corner_radii: gpui::Corners::default(),
            border_widths,
        },
        clipped_plain_border: !whole,
    })
}
