//! Marks (spec I13): a check mark, a half-checked box's mark or an arrow,
//! written as a small SVG from the theme's points (`marks`) and drawn by
//! `svg::Renderer::draw_svg`, sharp at every scale on both renderers;
//! [`mark`], [`expander_arrow`], and the number input's arrows
//! (`number_arrows`, feature `iced_aw`).

use std::cell::Cell;
use std::fmt::Write as _;

use iced_core::layout::{self, Layout};
use iced_core::svg::{self, Svg};
use iced_core::widget::Tree;
use iced_core::{
    Color, Element, Length, Pixels, Point, Rectangle, Size, Theme, Widget, alignment, image, mouse,
    renderer, text,
};
use native_theme::{
    IconRenderingMode, IconStated, IconStyle, MarkShape, ResolvedTheme, WidgetState, icons,
};

use super::gray::{Tone, own_pixels, toned_handle};
use crate::fade::{Fades, FlagRuns, looks, mix_colors};
use crate::opacity::ink;
use crate::{Mapped, Unmapped, to_color};

/// Which way a mark is turned. A shape is stated pointing down, as
/// `marks.arrow` is; a check mark and a half-checked mark are drawn
/// [`Turn::Down`], as stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// As stated.
    Down,
    /// Turned half round.
    Up,
    /// Turned a quarter, pointing left.
    Left,
    /// The left one mirrored, pointing right.
    Right,
}

impl Turn {
    /// `[x, y]` of the unit square, y down, turned.
    fn point(self, [x, y]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Down => [x, y],
            Self::Up => [1.0 - x, 1.0 - y],
            Self::Left => [1.0 - y, x],
            Self::Right => [y, x],
        }
    }

    /// The box `[left, top, width, height]` of the unit square, turned.
    fn rect(self, [left, top, width, height]: [f32; 4]) -> [f32; 4] {
        match self {
            Self::Down => [left, top, width, height],
            Self::Up => [1.0 - left - width, 1.0 - top - height, width, height],
            Self::Left => [1.0 - top - height, left, height, width],
            Self::Right => [top, left, height, width],
        }
    }
}

/// Why a shape is not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unwritten {
    /// The size, or a line's stroke width, is missing, not finite or not
    /// above 0.
    Values,
    /// A shape this version does not know.
    Shape,
}

/// Whether `v` is a length a mark is drawn at: finite and above 0.
fn length(v: f32) -> bool {
    v.is_finite() && v > 0.0
}

/// The SVG of `shape` `size` logical pixels square, its lines `stroke`
/// wide, turned by `turn`: `viewBox` the size, its `width` and `height` the
/// size rounded to a whole number of at least 1 (the renderers scale the
/// tree from a whole size); a line a `polyline` with no fill, its ends and
/// its corners round where `round`, else its ends square and its corners
/// mitred; a box a filled `rect` with the shape's corner radius. A line of
/// fewer than two finite points and a box not finite, of no area or with a
/// corner radius not finite are left out.
pub(crate) fn svg_of(
    shape: &MarkShape,
    size: f32,
    stroke: Option<f32>,
    turn: Turn,
) -> Result<String, Unwritten> {
    svg_along(shape, size, stroke, turn, 1.0)
}

/// [`svg_of`] with each line drawn over `share` of its length from its
/// first point, one dash with the line's ends; a share of 1 the whole
/// line, undashed. A box is whole at every share.
fn svg_along(
    shape: &MarkShape,
    size: f32,
    stroke: Option<f32>,
    turn: Turn,
    share: f32,
) -> Result<String, Unwritten> {
    if !length(size) {
        return Err(Unwritten::Values);
    }
    let whole = size.round().max(1.0);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{whole}\" height=\"{whole}\" \
         viewBox=\"0 0 {size} {size}\">"
    );
    match shape {
        MarkShape::Lines { lines, round } => {
            let Some(width) = stroke.filter(|w| length(*w)) else {
                return Err(Unwritten::Values);
            };
            let (cap, join) = if *round {
                ("round", "round")
            } else {
                ("square", "miter")
            };
            for line in lines.iter() {
                let points: Vec<[f32; 2]> = line
                    .iter()
                    .filter(|p| p.iter().all(|v| v.is_finite()))
                    .map(|p| turn.point(*p))
                    .collect();
                if points.len() < 2 {
                    continue;
                }
                let mut dash = String::new();
                if share < 1.0 {
                    let long: f32 = points
                        .iter()
                        .zip(points.iter().skip(1))
                        .map(|([ax, ay], [bx, by])| (bx - ax).hypot(by - ay) * size)
                        .sum();
                    let drawn = long * share.max(0.0);
                    let _ = write!(dash, " stroke-dasharray=\"{drawn},{long}\"");
                }
                let mut list = String::new();
                for [x, y] in points {
                    let _ = write!(list, "{},{} ", x * size, y * size);
                }
                let _ = write!(
                    out,
                    "<polyline fill=\"none\" stroke=\"#000\" stroke-width=\"{width}\" \
                     stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\"{dash} points=\"{}\"/>",
                    list.trim_end()
                );
            }
        }
        // A box whose corners are not finite is left out, as one of no
        // area: no corner stands in for the stated one.
        MarkShape::Boxes {
            boxes,
            corner_radius,
        } if corner_radius.is_finite() => {
            let radius = corner_radius.max(0.0) * size;
            for &b in boxes.iter() {
                let [_, _, width, height] = b;
                if !b.iter().all(|v| v.is_finite()) || !(length(width) && length(height)) {
                    continue;
                }
                let [x, y, w, h] = turn.rect(b).map(|v| v * size);
                let _ = write!(
                    out,
                    "<rect fill=\"#000\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" \
                     rx=\"{radius}\" ry=\"{radius}\"/>"
                );
            }
        }
        MarkShape::Boxes { .. } => {}
        _ => return Err(Unwritten::Shape),
    }
    out.push_str("</svg>");
    Ok(out)
}

/// A mark written once: its handle, its size in logical pixels and what it
/// was written from.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Written {
    pub(crate) handle: svg::Handle,
    pub(crate) size: f32,
    shape: MarkShape,
    stroke: Option<f32>,
    turn: Turn,
    /// Whether its lines are drawn along their whole length.
    whole: bool,
}

/// The style a check mark outside a check box is written in: `own`'s size
/// and stroke width, each it leaves unstated `checkbox.checkmark(CHECKED)`'s.
pub(crate) fn as_check_box(r: &ResolvedTheme, own: &IconStyle) -> IconStyle {
    let mut style = r.checkbox.checkmark(WidgetState::CHECKED);
    if own.stated.contains(IconStated::SIZE) {
        style.size = own.size;
        style.stated |= IconStated::SIZE;
    }
    if own.stated.contains(IconStated::STROKE_WIDTH) {
        style.stroke_width = own.stroke_width;
        style.stated |= IconStated::STROKE_WIDTH;
    }
    style
}

impl Written {
    /// `shape` at `style`'s size and stroke width, turned by `turn`;
    /// [`Unwritten`] where the style states no size, a line no stroke
    /// width, or the shape is one this version does not know.
    pub(crate) fn of(shape: &MarkShape, style: &IconStyle, turn: Turn) -> Result<Self, Unwritten> {
        if !style.stated.contains(IconStated::SIZE) {
            return Err(Unwritten::Values);
        }
        let stroke = if style.stated.contains(IconStated::STROKE_WIDTH) {
            style.stroke_width
        } else {
            None
        };
        Self::at(shape, style.size, stroke, turn)
    }

    /// `shape` `size` square, its lines `stroke` wide, turned by `turn`.
    pub(crate) fn at(
        shape: &MarkShape,
        size: f32,
        stroke: Option<f32>,
        turn: Turn,
    ) -> Result<Self, Unwritten> {
        let svg = svg_of(shape, size, stroke, turn)?;
        Ok(Self {
            handle: svg::Handle::from_memory(svg.into_bytes()),
            size,
            shape: shape.clone(),
            stroke,
            turn,
            whole: true,
        })
    }

    /// The mark as it stands `progress` of the way to being drawn, as Qt
    /// draws Breeze's check mark (K178): its lines along
    /// `min(1, progress · w)` of their length, `w` their width in logical
    /// pixels, as a dash pattern counts in widths of the pen (K178);
    /// boxes whole.
    pub(crate) fn drawn_along(&self, progress: f32) -> Self {
        match self.stroke {
            Some(width) => self.drawn_to(progress * width),
            None => self.clone(),
        }
    }

    /// The mark with `share` of its lines' length drawn from their start;
    /// boxes whole.
    pub(crate) fn drawn_to(&self, share: f32) -> Self {
        let whole = self.clone();
        if share >= 1.0 || self.stroke.is_none() {
            return whole;
        }
        match svg_along(&self.shape, self.size, self.stroke, self.turn, share) {
            Ok(svg) => Self {
                handle: svg::Handle::from_memory(svg.into_bytes()),
                whole: false,
                ..whole
            },
            Err(_) => whole,
        }
    }

    /// The mark drawn centred on `centre` in `color` at `opacity` (the
    /// svg's own where `None`), its side rounded to whole physical pixels
    /// at the scale the part painter draws at ([`crate::scale::current`]),
    /// centred, and where the theme states `layout.raster_rule` `QtRaster`
    /// on whole physical pixels, so that both renderers place it alike and
    /// a line a pixel wide stays sharp ([`on_pixels`]). Both renderers drop
    /// `Svg::color`'s alpha (iced_wgpu 0.14.0 `src/image/vector.rs`,
    /// iced_tiny_skia 0.14.1 `src/vector.rs`), so a translucent colour's
    /// alpha goes into the opacity. Lines with square ends drawn whole, where
    /// [`crate::scale::window_scale_ruled`] states the scale and Qt's raster
    /// rule ([`crate::scale::qt_raster`]), are laid as Qt's pen
    /// lays them ([`crate::paint::qt_polylines`]), centred
    /// on that square at their own size: tiny-skia strokes a line wider
    /// than a pixel, Breeze's 1.001 arrow pen among them, as a filled path,
    /// lighter on the slopes than Qt's (K160).
    pub(crate) fn draw<Renderer: svg::Renderer>(
        &self,
        renderer: &mut Renderer,
        centre: Point,
        color: Color,
        opacity: Option<f32>,
        clip: Rectangle,
    ) {
        let bounds = self.square(centre);
        let own = Svg::new(self.handle.clone());
        let opacity = opacity.unwrap_or(own.opacity);
        if self.whole
            && crate::scale::stated().is_some()
            && crate::scale::qt_raster()
            && let MarkShape::Lines {
                lines,
                round: false,
            } = &self.shape
            && let Some(width) = self.stroke.filter(|width| length(*width))
        {
            let lines = self.turned(lines);
            let origin = self.origin(bounds);
            let ink = Color {
                a: (opacity * color.a).clamp(0.0, 1.0),
                ..color
            };
            if crate::paint::qt_polylines(renderer, origin, &lines, width, ink, clip) {
                return;
            }
        }
        let svg = own
            .color(Color { a: 1.0, ..color })
            .opacity(opacity * color.a.clamp(0.0, 1.0));
        if let Some(clip) = clip.intersection(&bounds) {
            renderer.draw_svg(svg, bounds, clip);
        }
    }

    /// The square [`Self::draw`] draws the mark in, centred on `centre`.
    fn square(&self, centre: Point) -> Rectangle {
        let scale = crate::scale::current();
        let side = (self.size * scale).round().max(1.0);
        on_pixels(centre, side, scale)
    }

    /// Where the mark's own square of its size stands in `bounds`, centred.
    fn origin(&self, bounds: Rectangle) -> Point {
        Point::new(
            bounds.x + (bounds.width - self.size) / 2.0,
            bounds.y + (bounds.height - self.size) / 2.0,
        )
    }

    /// `lines` turned and at the mark's size, from its square's corner,
    /// their points not finite left out.
    fn turned(&self, lines: &[std::sync::Arc<[[f32; 2]]>]) -> Vec<Vec<[f32; 2]>> {
        lines
            .iter()
            .map(|line| {
                line.iter()
                    .filter(|p| p.iter().all(|v| v.is_finite()))
                    .map(|p| self.turn.point(*p).map(|v| v * self.size))
                    .collect()
            })
            .collect()
    }

    /// The points of a mark of lines as [`Self::draw`] lays it centred on
    /// `centre`, in logical pixels; none for a mark of boxes.
    #[cfg(all(test, feature = "iced_aw"))]
    pub(crate) fn lines_at(&self, centre: Point) -> Option<Vec<Vec<Point>>> {
        let MarkShape::Lines { lines, .. } = &self.shape else {
            return None;
        };
        let origin = self.origin(self.square(centre));
        Some(
            self.turned(lines)
                .into_iter()
                .map(|line| {
                    line.into_iter()
                        .map(|[x, y]| Point::new(origin.x + x, origin.y + y))
                        .collect()
                })
                .collect(),
        )
    }
}

/// The square of `side` physical pixels round `centre` at `scale`, its corner
/// rounded to a pixel where the theme states `layout.raster_rule`
/// `QtRaster` ([`crate::scale::qt_raster`]); else where it falls, for the
/// renderer to place as iced places a picture.
fn on_pixels(centre: Point, side: f32, scale: f32) -> Rectangle {
    let qt = crate::scale::qt_raster();
    let at = |c: f32| {
        let corner = c * scale - side / 2.0;
        let corner = if qt { corner.round() } else { corner };
        corner / scale
    };
    Rectangle {
        x: at(centre.x),
        y: at(centre.y),
        width: side / scale,
        height: side / scale,
    }
}

/// What a mark or an icon is painted in: its style's colour where stated,
/// else the text colour handed down, or an icon's own colours; its style's
/// opacity where stated; all of it in its grey where the style states
/// `IconRenderingMode::Grayscale`, as KDE's disabled icons are, and
/// lightened where it states `IconRenderingMode::Lightened`, as KDE's
/// hovered and pressed tool buttons' icons are, a stated colour as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MarkPaint {
    /// The stated colour, its grey already where `gray`.
    pub(crate) color: Option<Color>,
    pub(crate) opacity: Option<f32>,
    /// Whether any other colour it is drawn in turns to its grey.
    pub(crate) gray: bool,
    /// Whether any colour but a stated one is lightened
    /// (`icons::lightened`, `icons::lightened_icon`).
    pub(crate) lightened: bool,
}

impl MarkPaint {
    /// `style`'s colour, opacity, grey and lightening where it states them.
    pub(crate) fn of(style: &IconStyle) -> Self {
        let mode = |mode: IconRenderingMode| {
            style.stated.contains(IconStated::RENDERING_MODE) && style.rendering_mode == mode
        };
        let gray = mode(IconRenderingMode::Grayscale);
        Self {
            color: style
                .stated
                .contains(IconStated::COLOR)
                .then(|| grayed(to_color(style.color), gray)),
            opacity: style
                .stated
                .contains(IconStated::OPACITY)
                .then_some(style.opacity),
            gray,
            lightened: mode(IconRenderingMode::Lightened),
        }
    }

    /// This paint at `dim` times its opacity, `dim` alone where it states
    /// none; as it is where nothing dims it.
    pub(crate) fn dimmed(self, dim: Option<f32>) -> Self {
        let opacity = match (self.opacity, dim) {
            (Some(own), Some(dim)) => Some(own * dim),
            (own, dim) => own.or(dim),
        };
        Self { opacity, ..self }
    }

    /// The colour to draw in now: the stated one at the opacity drawn at
    /// now, else `text`, which has that opacity already, in its grey or
    /// lightened as the paint says.
    pub(crate) fn over(self, text: Color) -> Color {
        self.color.map_or_else(|| self.toned(text), ink)
    }

    /// `color` in its grey where `gray`, lightened where `lightened`.
    fn toned(self, color: Color) -> Color {
        if self.lightened {
            to_color(icons::lightened(native_theme::Color::new(
                color.r, color.g, color.b, color.a,
            )))
        } else {
            grayed(color, self.gray)
        }
    }

    /// How an icon in its own colours is drawn in this paint.
    fn tone(self) -> Tone {
        if self.gray {
            Tone::Gray
        } else if self.lightened {
            Tone::Lightened
        } else {
            Tone::Own
        }
    }

    /// `icon` in `text`'s place in this paint, or in its own colours where
    /// `text` is `None`, at `bounds`. Both renderers drop `Svg::color`'s
    /// alpha (iced_wgpu 0.14.0 `src/image/vector.rs`, iced_tiny_skia 0.14.1
    /// `src/vector.rs`), so a translucent colour's alpha goes into the
    /// opacity.
    ///
    /// In its own colours iced_wgpu lays an SVG's premultiplied pixels as
    /// straight ones (`upload` there), the translucent ones darker than they
    /// are. So where [`crate::window_scale`] states the scale the icon is
    /// drawn as its pixels ([`own_pixels`]), an image, which both renderers
    /// take as straight ones; at an unstated scale its pixels would be
    /// blurred, and it stays an SVG.
    pub(super) fn draw_icon<Renderer>(
        self,
        renderer: &mut Renderer,
        icon: &svg::Handle,
        text: Option<Color>,
        bounds: Rectangle,
        clip: Rectangle,
    ) where
        Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
    {
        if text.is_none()
            && let Some(scale) = crate::scale::stated()
        {
            let side = (bounds.width.max(bounds.height) * scale).round();
            if let Some(handle) = own_pixels(icon, side, self.tone()) {
                let image = image::Image::new(handle)
                    .filter_method(image::FilterMethod::Nearest)
                    .snap(true);
                let opacity = self.opacity.unwrap_or(image.opacity);
                let at = on_pixels(bounds.center(), side, scale);
                // iced_tiny_skia 0.14.1 cuts an image's place down to a
                // whole pixel (`src/raster.rs`, `Pipeline::draw`): a place
                // rounded to one is moved past it, else left to the cut.
                let past = if crate::scale::qt_raster() {
                    1.0 / 64.0 / scale
                } else {
                    0.0
                };
                let at = Rectangle {
                    x: at.x + past,
                    y: at.y + past,
                    ..at
                };
                renderer.draw_image(image.opacity(opacity * crate::opacity::current()), at, clip);
                return;
            }
        }
        self.draw_svg_icon(renderer, icon, text, bounds, clip);
    }

    /// [`Self::draw_icon`] as an SVG at any scale, for a widget whose
    /// renderer need not draw images.
    pub(super) fn draw_svg_icon<Renderer: svg::Renderer>(
        self,
        renderer: &mut Renderer,
        icon: &svg::Handle,
        text: Option<Color>,
        bounds: Rectangle,
        clip: Rectangle,
    ) {
        let Some(clip) = clip.intersection(&bounds) else {
            return;
        };
        let svg = match text {
            Some(text) => {
                let color = self.over(text);
                let own = Svg::new(icon.clone());
                let opacity = self.opacity.unwrap_or(own.opacity);
                own.color(Color { a: 1.0, ..color })
                    .opacity(opacity * color.a.clamp(0.0, 1.0))
            }
            None => {
                let side = bounds.width.max(bounds.height) * crate::scale::current();
                let side = side.ceil() as u32;
                let Some(icon) = toned_handle(icon, side, self.tone()) else {
                    return;
                };
                let own = Svg::new(icon);
                let opacity = self.opacity.unwrap_or(own.opacity);
                own.opacity(opacity * crate::opacity::current())
            }
        };
        renderer.draw_svg(svg, bounds, clip);
    }
}

/// `color`, its grey where `gray`.
fn grayed(color: Color, gray: bool) -> Color {
    if gray {
        to_color(icons::gray(native_theme::Color::new(
            color.r, color.g, color.b, color.a,
        )))
    } else {
        color
    }
}

/// A mark's paint at `state` with its colour and its opacity each summed
/// over the states its `runs` give ([`Fades::states`]), `paint` giving it
/// at any state and `handed` the colour where it states none; its opacity
/// at once where one of the states leaves it unstated.
pub(crate) fn faded_paint(
    runs: Option<&FlagRuns<IconStated>>,
    fades: &Fades,
    state: WidgetState,
    handed: Color,
    paint: impl Fn(WidgetState) -> MarkPaint,
) -> MarkPaint {
    let now = paint(state);
    let Some(runs) = runs else {
        return now;
    };
    let colors = looks(&fades.states(runs, state, IconStated::COLOR), |x| {
        let paint = paint(x);
        Some((paint.color).unwrap_or_else(|| paint.toned(handed)))
    });
    let opacity: Option<f32> = fades
        .states(runs, state, IconStated::OPACITY)
        .iter()
        .map(|&(x, w)| paint(x).opacity.map(|opacity| opacity * w))
        .sum();
    MarkPaint {
        color: mix_colors(&colors),
        opacity: opacity.or(now.opacity),
        gray: now.gray,
        lightened: now.lightened,
    }
}

thread_local! {
    /// The paint of the arrow in the disabled or pressed expander's header
    /// being drawn
    /// ([`with_expander_arrow`]).
    static EXPANDER_ARROW: Cell<Option<MarkPaint>> = const { Cell::new(None) };
}

/// `draw` with `paint` stated for each [`expander_arrow`] it draws in place
/// of the arrow's own: the arrow is made by the application, which is not
/// asked whether the header is disabled or pressed. The arrow's own where
/// `None`.
pub(super) fn with_expander_arrow<R>(paint: Option<MarkPaint>, draw: impl FnOnce() -> R) -> R {
    let before = EXPANDER_ARROW.with(|cell| cell.replace(paint));
    let drawn = draw();
    EXPANDER_ARROW.with(|cell| cell.set(before));
    drawn
}

/// A written mark laid out at its size.
struct MarkLeaf {
    mark: Written,
    paint: MarkPaint,
    /// Whether this is an [`expander_arrow`].
    expander: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MarkLeaf
where
    Renderer: svg::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = Size::new(self.mark.size, self.mark.size);
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, size))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let stated = EXPANDER_ARROW.with(Cell::get).filter(|_| self.expander);
        let paint = stated.unwrap_or(self.paint);
        self.mark.draw(
            renderer,
            layout.bounds().center(),
            paint.over(style.text_color),
            paint.opacity,
            *viewport,
        );
    }
}

/// `shape` drawn in `style`: as large as its size, its lines as wide as its
/// stroke width, turned by `turn` from the shape, which points down; in its
/// colour where the style states one, else in the text colour its
/// surroundings hand down (`renderer::Style::text_color`), at its opacity
/// where stated. It is an SVG written once, here, from the shape's points
/// (`round` the line cap and the line join `round`, else the cap `square`,
/// which reaches half the stroke beyond the last point, and the corners
/// mitred; `Boxes` filled rectangles), placed on whole physical pixels of
/// the scale the part painter draws at ([`crate::window_scale`]). A line of
/// fewer than two points, and a point or a box that is not finite, is left
/// out.
///
/// `home` names the style's part, as [`crate::widgets::part_box`]'s does
/// (`"expander.arrow(NONE)"`).
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature).
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the style states no size, or for
/// lines no stroke width, or either is not finite or not above 0; at
/// `marks` for a shape this version does not know. The spec names no
/// default for any of them.
pub fn mark<'a, Message, Renderer>(
    shape: &MarkShape,
    style: &IconStyle,
    home: &'static str,
    turn: Turn,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Renderer: svg::Renderer + 'a,
{
    let mark = Written::of(shape, style, turn).map_err(|unwritten| match unwritten {
        Unwritten::Values => Unmapped(home),
        Unwritten::Shape => Unmapped("marks"),
    })?;
    Ok(Element::new(MarkLeaf {
        mark,
        paint: MarkPaint::of(style),
        expander: false,
    }))
}

/// The renderer's own chevron for `turn`, of its icon font, at `size`
/// where stated, else the renderer's default text size, as iced's pick
/// list sizes its handle.
pub(super) struct Chevron {
    pub(super) turn: Turn,
    pub(super) size: Option<f32>,
    pub(super) color: Option<Color>,
}

impl Chevron {
    fn code_point<Renderer: text::Renderer>(&self) -> char {
        match self.turn {
            Turn::Down => Renderer::SCROLL_DOWN_ICON,
            Turn::Up => Renderer::SCROLL_UP_ICON,
            Turn::Left => Renderer::SCROLL_LEFT_ICON,
            Turn::Right => Renderer::SCROLL_RIGHT_ICON,
        }
    }

    fn side<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.size.unwrap_or(renderer.default_size().0)
    }

    /// Draws it in the middle of `bounds` in `color`, which has the opacity
    /// drawn at now.
    pub(super) fn paint<Renderer: text::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        color: Color,
        clip: Rectangle,
    ) {
        let size = Pixels(self.side(renderer));
        renderer.fill_text(
            text::Text {
                content: self.code_point::<Renderer>().to_string(),
                bounds: bounds.size(),
                size,
                line_height: text::LineHeight::default(),
                font: Renderer::ICON_FONT,
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Basic,
                wrapping: text::Wrapping::None,
            },
            bounds.center(),
            color,
            clip,
        );
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Chevron
where
    Renderer: text::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let side = self.side(renderer);
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, Size::new(side, side)))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let color = match EXPANDER_ARROW.with(Cell::get) {
            Some(paint) => {
                let color = paint.over(style.text_color);
                paint.opacity.map_or(color, |own| color.scale_alpha(own))
            }
            None => self.color.map_or(style.text_color, ink),
        };
        self.paint(renderer, bounds, color, *viewport);
    }
}

/// The way an expander's arrow points: on the leading side right while
/// collapsed (left from right to left) and down while expanded; on the
/// trailing side down while collapsed and up while expanded
/// (`expander.arrow_side`; leading where unstated; docs/platform-facts.md
/// §2.27).
pub(crate) fn expander_turn(r: &ResolvedTheme, expanded: bool) -> Turn {
    let trailing = r.expander.arrow_side == Some(native_theme::ArrowSide::Trailing);
    match (trailing, expanded) {
        (false, false) if r.context.direction == native_theme::Direction::Rtl => Turn::Left,
        (false, false) => Turn::Right,
        (false, true) | (true, false) => Turn::Down,
        (true, true) => Turn::Up,
    }
}

/// An expander's disclosure arrow, for the header a consumer draws in
/// [`crate::styles::expander`]: `expander.arrow_shape`, `marks.arrow` where
/// the theme states none, in `expander.arrow`'s size, stroke and colour
/// ([`mark`]), asked with `OPEN` where `expanded` and with `HOVER` where
/// `hovered`,
/// turned by `expander.arrow_side` ([`Turn`]: leading, right collapsed and
/// down expanded; trailing, down collapsed and up expanded). Its colour,
/// where the arrow states none, is the text colour handed down, inside the
/// header the title's. In a disabled [`super::Button::expander_header`] it is
/// `expander.arrow(DISABLED)`'s; where that is the one at rest it is dimmed
/// as the title is, by `colors.disabled_opacity` or, where the theme dims by
/// no opacity, in `colors.disabled_text`; while that header is pressed it is
/// in `expander.arrow(PRESSED)`'s, where a rule states one. In iced's own
/// button, which tells it no status, a stated colour stays the one at rest.
///
/// Where both are unstated, or [`mark`] cannot draw the shape, the arrow
/// is the renderer's own chevron for the turn (the icon font's
/// `SCROLL_RIGHT_ICON`, `SCROLL_LEFT_ICON`, `SCROLL_DOWN_ICON`,
/// `SCROLL_UP_ICON`), at the
/// arrow's size where stated, else the renderer's default text size.
///
/// iced's button tells its content no status, so the application says
/// whether the pointer is over the header (`mouse_area`'s `on_enter` and
/// `on_exit` round it):
///
/// ```rust,ignore
/// mouse_area(button(row![expander_arrow(r, expanded, hovered)?, text(title)]).style(header))
///     .on_enter(Message::HeaderHovered(true))
///     .on_exit(Message::HeaderHovered(false))
/// ```
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature).
///
/// # Errors
///
/// None in this version: a shape or a value the arrow cannot be drawn in
/// leaves the renderer's chevron.
pub fn expander_arrow<'a, Message, Renderer>(
    r: &ResolvedTheme,
    expanded: bool,
    hovered: bool,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    let in_state = |is: bool, state| if is { state } else { WidgetState::NONE };
    let state = in_state(expanded, WidgetState::OPEN) | in_state(hovered, WidgetState::HOVER);
    let style = r.expander.arrow(state);
    let turn = expander_turn(r, expanded);
    let shape = r.expander.arrow_shape.as_ref().or(r.marks.arrow.as_ref());
    if let Some(shape) = shape
        && let Ok(mark) = Written::of(shape, &style, turn)
    {
        return Ok(Element::new(MarkLeaf {
            mark,
            paint: MarkPaint::of(&style),
            expander: true,
        }));
    }
    Ok(Element::new(Chevron {
        turn,
        size: style
            .stated
            .contains(IconStated::SIZE)
            .then_some(style.size)
            .filter(|size| length(*size)),
        color: MarkPaint::of(&style).color,
    }))
}

#[cfg(feature = "iced_aw")]
mod number;
#[cfg(feature = "iced_aw")]
pub use number::number_arrows;

#[cfg(test)]
mod tests;
