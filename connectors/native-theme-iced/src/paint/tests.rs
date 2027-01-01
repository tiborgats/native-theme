use iced::advanced::renderer::Headless;
use iced::{Font, Pixels};
use iced_core::Renderer as _;
use iced_core::layout::Limits;
use iced_core::{Widget, image};
use native_theme::{Color as ModelColor, Corners, RasterRule, StrokeAlign, StrokeSide};

use super::*;
use crate::shadow::tests::{
    Case, kde_cases, margin, physical, platform_cases, reference_of, sampled,
};
use crate::widgets::{window_scale, window_scale_ruled};

type El = Element<'static, (), Theme, iced::Renderer>;

/// The renderer the pixels are read from: `ICED_TEST_BACKEND`'s
/// (`tiny-skia` or `wgpu`), tiny-skia where it names none.
pub(crate) fn renderer() -> iced::Renderer {
    let backend = std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned());
    renderer_of(&backend).unwrap_or_else(|| panic!("no {backend} renderer"))
}

fn renderer_of(backend: &str) -> Option<iced::Renderer> {
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.0),
        Some(backend),
    ))
}

/// The part of `case`: its corners and shadows, no fill and no stroke.
fn part_of(case: &Case) -> PartStyle {
    let mut part = PartStyle::default();
    part.corners = Corners::uniform(case.radius as f32);
    part.shadows = Some(
        case.layers
            .iter()
            .map(|l| ShadowLayer {
                offset_x: l.offset_x as f32,
                offset_y: l.offset_y as f32,
                blur: l.blur as f32,
                spread: l.spread as f32,
                color: ModelColor::new(
                    l.color[0] as f32,
                    l.color[1] as f32,
                    l.color[2] as f32,
                    l.color[3] as f32,
                ),
                inset: l.inset,
            })
            .collect(),
    );
    part.stated = PartStated::CORNERS | PartStated::SHADOWS;
    part
}

/// `case`'s box as a [`part_box`] of its size, placed at its margin on a
/// canvas of the margin all round.
fn boxed(case: &Case) -> El {
    let content = iced_widget::Space::new()
        .width(case.width as f32)
        .height(case.height as f32);
    let part = part_box(&part_of(case), "test", None, content)
        .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
    iced_widget::container(part)
        .padding(margin(case) as f32)
        .into()
}

/// The logical size of `case`'s canvas.
fn canvas(case: &Case) -> Size {
    let at = margin(case);
    Size::new(
        (case.width + 2.0 * at) as f32,
        (case.height + 2.0 * at) as f32,
    )
}

/// `element` laid out on `size` and drawn on `renderer`, its overlay over
/// it, read back at `scale` over white: red, green, blue, alpha by pixel.
fn shot(renderer: &mut iced::Renderer, element: &mut El, size: Size, scale: f32) -> Vec<u8> {
    shot_scrolled(renderer, element, size, scale, None)
}

/// [`shot`], the scrollable `scrolled.0` within `element` first scrolled
/// down by `scrolled.1` logical pixels.
fn shot_scrolled(
    renderer: &mut iced::Renderer,
    element: &mut El,
    size: Size,
    scale: f32,
    scrolled: Option<(&'static str, f32)>,
) -> Vec<u8> {
    let mut tree = Tree::new(&*element);
    let node = element
        .as_widget_mut()
        .layout(&mut tree, renderer, &Limits::new(Size::ZERO, size));
    if let Some((id, y)) = scrolled {
        use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
        let mut operation = scroll_to(
            iced_core::widget::Id::new(id),
            AbsoluteOffset {
                x: None,
                y: Some(y),
            },
        );
        element
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), renderer, &mut operation);
    }
    let viewport = Rectangle::with_size(size);
    let style = renderer::Style {
        text_color: Color::BLACK,
    };
    renderer.reset(viewport);
    element.as_widget().draw(
        &tree,
        renderer,
        &Theme::Light,
        &style,
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &viewport,
    );
    if let Some(mut overlay) = element.as_widget_mut().overlay(
        &mut tree,
        Layout::new(&node),
        renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay.as_overlay_mut().layout(renderer, size);
        overlay.as_overlay().draw(
            renderer,
            &Theme::Light,
            &style,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
        );
    }
    let physical = Size::new(
        (size.width * scale).round() as u32,
        (size.height * scale).round() as u32,
    );
    renderer.screenshot(physical, scale, Color::WHITE)
}

/// What a check of a screenshot against S §4 found.
#[derive(Debug, Default)]
struct Found {
    /// The largest difference from the formula outside the box, in steps.
    max: f64,
    /// Pixels outside the box more than one step off.
    over: usize,
    /// Pixels inside the box that are not the background.
    inside_touched: usize,
}

/// The screenshot `rgba` of `case` drawn at `scale`, against S §4: the
/// formula's shadow over white within one step at each sampled pixel
/// outside the box, the inside untouched.
fn check(case: &Case, rgba: &[u8], scale: f64) -> Found {
    let at = margin(case);
    check_at(case, rgba, scale, (at, at), canvas(case))
}

/// [`check`] of `case`'s box at `at` logical on a canvas of `size`.
fn check_at(case: &Case, rgba: &[u8], scale: f64, at: (f64, f64), size: Size) -> Found {
    let (part, layers) = physical(case, at, (case.width, case.height), scale);
    let shadow = reference_of(&part, &layers);
    let width = (f64::from(size.width) * scale).round() as i32;
    let height = (f64::from(size.height) * scale).round() as i32;
    let mut found = Found::default();
    for (x, y) in sampled(&part, margin(case), scale) {
        if !(0..width).contains(&x) || !(0..height).contains(&y) {
            continue;
        }
        let i = ((y * width + x) * 4) as usize;
        let Some(got) = rgba.get(i..i + 3) else {
            continue;
        };
        match shadow.place(x, y) {
            reference::Place::Inside => {
                if got != [255, 255, 255] {
                    found.inside_touched += 1;
                }
            }
            reference::Place::Edge => {}
            reference::Place::Outside => {
                let Some(want) = shadow.over([1.0; 3], x, y) else {
                    continue;
                };
                let off = got
                    .iter()
                    .zip(want)
                    .map(|(g, w)| (f64::from(*g) - w * 255.0).abs())
                    .fold(0.0, f64::max);
                found.max = found.max.max(off);
                if off > 1.0 {
                    found.over += 1;
                }
            }
        }
    }
    found
}

use native_theme_test_fixtures::shadow as reference;

/// Asserts `found` meets S §4.
fn meets(found: &Found, what: &str) {
    println!("{what}: largest difference {:.3} steps", found.max);
    assert!(
        found.over == 0 && found.inside_touched == 0,
        "{what}: {found:?}"
    );
}

/// S §4's cases, KDE's, through `window_scale_ruled(Some(s), QtRaster, ..)`
/// and through `window_scale(Some(s), ..)`, which states no rule, at 1,
/// 1.25 and 2: within one step outside the box, the inside untouched.
#[test]
fn shadows_meet_s4_at_each_scale() {
    let mut renderer = renderer();
    for case in kde_cases() {
        for scale in [1.0_f32, 1.25, 2.0] {
            for rule in [Some(RasterRule::QtRaster), None] {
                let mut element = window_scale_ruled(Some(scale), rule, boxed(&case));
                let rgba = shot(&mut renderer, &mut element, canvas(&case), scale);
                let found = check(&case, &rgba, f64::from(scale));
                meets(&found, &format!("{} at {scale}, {rule:?}", case.name));
            }
        }
    }
}

/// The shadows of GNOME, Windows and macOS (fits.md S1 to S23) through a
/// part's box at 1, 1.5 and 2, on each renderer: within one step of the
/// formula outside the box, the inside untouched. No theme states them yet;
/// a layer dropped on the way from the part to the renderer would miss.
#[test]
fn the_platforms_shadows_are_drawn_by_both_renderers() -> Result<(), String> {
    for backend in both_renderers() {
        let mut renderer = renderer_of(backend).ok_or_else(|| format!("no {backend} renderer"))?;
        for case in platform_cases() {
            for scale in [1.0_f32, 1.5, 2.0] {
                let mut element = window_scale(Some(scale), boxed(&case));
                let rgba = shot(&mut renderer, &mut element, canvas(&case), scale);
                let found = check(&case, &rgba, f64::from(scale));
                meets(&found, &format!("{} at {scale}, {backend}", case.name));
            }
        }
    }
    Ok(())
}

/// The most an unwrapped tree's shadow misses S §4 by at 1.25 and 2, in
/// steps, over KDE's shadows: the README's *Limits* states it. Measured
/// 23.5 on tiny-skia, K6's at 2, and 24.8 on wgpu, K8's at 1.25, where its
/// snap puts each cell on whole pixels; unsnapped, K6's misses by 47.8
/// there.
const UNWRAPPED_MISS: f64 = 25.0;

/// The most a shadow in a scrolled `scrollable` misses S §4 by at 1.25,
/// in steps, over KDE's shadows and the scroll offsets 1, 2, 3 and 7 (the
/// three places between two pixels a whole offset takes at 1.25): the
/// README's *Limits* states it. Measured 27.9 on tiny-skia and on wgpu,
/// K6's at an offset of 2.
const SCROLLED_MISS: f64 = 28.0;

/// With no scale, at 1, the shadows meet S §4; at 2 they are the scale-1
/// picture with every pixel doubled; at 1.25 and 2 they miss by
/// [`UNWRAPPED_MISS`] at the most.
#[test]
fn no_scale_draws_as_for_one() {
    let mut renderer = renderer();
    let mut worst = 0.0_f64;
    for case in kde_cases() {
        let size = canvas(&case);
        let mut element = window_scale(None, boxed(&case));
        let one = shot(&mut renderer, &mut element, size, 1.0);
        meets(
            &check(&case, &one, 1.0),
            &format!("{} unscaled at 1", case.name),
        );
        let two = shot(&mut renderer, &mut boxed(&case), size, 2.0);
        let width = size.width as usize;
        let mut differ = 0;
        for (i, pixel) in two.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i % (2 * width), i / (2 * width));
            let j = ((y / 2) * width + x / 2) * 4;
            if one.get(j..j + 4) != Some(pixel.as_slice()) {
                differ += 1;
            }
        }
        assert_eq!(
            differ, 0,
            "{}: pixels at 2 not those at 1 doubled",
            case.name
        );
        for scale in [1.25_f32, 2.0] {
            let rgba = shot(&mut renderer, &mut boxed(&case), size, scale);
            let found = check(&case, &rgba, f64::from(scale));
            println!(
                "{} unwrapped at {scale}: largest difference {:.3} steps, \
                 {} pixels over one step, {} inside touched",
                case.name, found.max, found.over, found.inside_touched
            );
            worst = worst.max(found.max);
        }
    }
    println!("unwrapped: at most {worst:.3} steps");
    assert!(worst <= UNWRAPPED_MISS, "{worst} steps");
}

/// A widget with `content` in place and `floating` in an overlay at its
/// top left: a popup's part.
struct Floating {
    content: El,
    floating: El,
}

impl Widget<(), Theme, iced::Renderer> for Floating {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.floating)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.content, &self.floating]);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(tree) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(tree) = tree.children.first() {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        _layout: Layout<'b>,
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
    ) -> Option<overlay::Element<'b, (), Theme, iced::Renderer>> {
        let [_, tree] = tree.children.as_mut_slice() else {
            return None;
        };
        Some(overlay::Element::new(Box::new(Popup {
            element: &mut self.floating,
            tree,
        })))
    }
}

/// [`Floating`]'s overlay.
struct Popup<'b> {
    element: &'b mut El,
    tree: &'b mut Tree,
}

impl overlay::Overlay<(), Theme, iced::Renderer> for Popup<'_> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.element
            .as_widget_mut()
            .layout(self.tree, renderer, &Limits::new(Size::ZERO, bounds))
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.element.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }
}

/// A part drawn in an overlay of `window_scale(Some(2), ..)`'s content
/// meets S §4 at 2.
#[test]
fn an_overlays_shadow_meets_s4_at_two() {
    let mut renderer = renderer();
    for case in kde_cases()
        .iter()
        .filter(|case| case.name.starts_with("K1 ") || case.name.starts_with("K11"))
    {
        let floating = Floating {
            content: iced_widget::Space::new().into(),
            floating: boxed(case),
        };
        let mut element = window_scale(Some(2.0), Element::new(floating));
        let rgba = shot(&mut renderer, &mut element, canvas(case), 2.0);
        meets(
            &check(case, &rgba, 2.0),
            &format!("{} in an overlay at 2", case.name),
        );
    }
}

/// Two trees, one at 1 and one at 2, drawn one after the other twice, each
/// meet S §4, and no scale is left stated after either.
#[test]
fn two_trees_drawn_alternately_each_meet_s4() {
    let mut renderer = renderer();
    let cases = kde_cases();
    let case = cases
        .iter()
        .find(|case| case.name.starts_with("K11"))
        .unwrap_or_else(|| panic!("K11 is a case"));
    for round in 0..2 {
        for scale in [1.0_f32, 2.0] {
            let mut element = window_scale(Some(scale), boxed(case));
            let rgba = shot(&mut renderer, &mut element, canvas(case), scale);
            meets(
                &check(case, &rgba, f64::from(scale)),
                &format!("round {round}, the tree at {scale}"),
            );
            assert_eq!(crate::scale::current(), 1.0);
        }
    }
}

thread_local! {
    /// The passes [`lay`] is handed while [`passes_laid`] records them.
    pub(super) static LAID: std::cell::RefCell<Option<Vec<shadow::Pass>>> =
        const { std::cell::RefCell::new(None) };
}

/// The passes `draw` hands [`lay`], in order.
pub(crate) fn passes_laid(draw: impl FnOnce()) -> Vec<shadow::Pass> {
    LAID.with_borrow_mut(|laid| *laid = Some(Vec::new()));
    draw();
    LAID.with_borrow_mut(Option::take).unwrap_or_default()
}

/// What a [`Recorder`] was asked to fill, in order.
#[derive(Default)]
pub(crate) struct Recorder(pub(crate) Vec<(Quad, Background)>);

impl iced_core::Renderer for Recorder {
    fn start_layer(&mut self, _: Rectangle) {}

    fn end_layer(&mut self) {}

    fn start_transformation(&mut self, _: iced_core::Transformation) {}

    fn end_transformation(&mut self) {}

    fn fill_quad(&mut self, quad: Quad, background: impl Into<Background>) {
        self.0.push((quad, background.into()));
    }

    fn reset(&mut self, _: Rectangle) {}

    fn allocate_image(
        &mut self,
        _: &image::Handle,
        _: impl FnOnce(Result<image::Allocation, image::Error>) + Send + 'static,
    ) {
    }
}

/// `element` laid out on `size` and drawn on a [`Recorder`]: the quads.
fn recorded(mut element: Element<'_, (), Theme, Recorder>, size: Size) -> Vec<(Quad, Background)> {
    let mut recorder = Recorder::default();
    let mut tree = Tree::new(&element);
    let node = element
        .as_widget_mut()
        .layout(&mut tree, &recorder, &Limits::new(Size::ZERO, size));
    element.as_widget().draw(
        &tree,
        &mut recorder,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &Rectangle::with_size(size),
    );
    recorder.0
}

/// A part box of `part` on a 100 × 40 box at (10, 10), drawn on a
/// [`Recorder`].
fn quads_of(part: &PartStyle, wrap: Option<f32>) -> Vec<(Quad, Background)> {
    quads_ruled(part, wrap, None)
}

/// [`quads_of`], the scale stated with the raster rule `rule` by
/// [`window_scale_ruled`], or by [`window_scale`] itself where `rule` is
/// `None`.
fn quads_ruled(
    part: &PartStyle,
    wrap: Option<f32>,
    rule: Option<RasterRule>,
) -> Vec<(Quad, Background)> {
    let content = iced_widget::Space::new().width(100.0).height(40.0);
    let boxed = part_box(part, "test", None, content).unwrap_or_else(|e| panic!("{e:?}"));
    let padded = iced_widget::container(boxed).padding(10.0);
    let element = match wrap {
        Some(scale) => match rule {
            Some(_) => window_scale_ruled(Some(scale), rule, padded),
            None => window_scale(Some(scale), padded),
        },
        None => padded.into(),
    };
    recorded(element, Size::new(120.0, 60.0))
}

/// A part whose sides lie between two physical pixels (10.3 and 110.3 at a
/// scale of 1.25) is painted on the nearest ones, 10.4 and 110.4, under
/// `window_scale_ruled` with `layout.raster_rule` `QtRaster`
/// (`scale::on_pixels`), its quads not snapped by the renderer; under
/// `window_scale`, which states no rule, where its sides lie, its quads
/// snapped by the renderer as iced snaps its own (`Quad::default().snap`),
/// iced_wgpu at the window's real scale.
#[test]
fn a_parts_sides_lie_on_whole_pixels_as_qt_or_iced_place_them() {
    assert!(Quad::default().snap, "iced's `crisp` is on in the tests");
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::WHITE);
    part.stated = PartStated::FILL;
    for (rule, want) in [
        (Some(RasterRule::QtRaster), (10.4, 110.4)),
        (None, (10.3, 110.3)),
    ] {
        let content = iced_widget::Space::new().width(100.0).height(40.0);
        let boxed = part_box(&part, "test", None, content).unwrap_or_else(|e| panic!("{e:?}"));
        let padded = iced_widget::container(boxed).padding(iced_core::Padding {
            left: 10.3,
            ..iced_core::Padding::new(10.0)
        });
        let element = match rule {
            Some(_) => window_scale_ruled(Some(1.25), rule, padded),
            None => window_scale(Some(1.25), padded),
        };
        let quads = recorded(element, Size::new(130.0, 60.0));
        let sides: Vec<(f32, f32)> = (quads.iter())
            .map(|(quad, _)| (quad.bounds.x, quad.bounds.x + quad.bounds.width))
            .collect();
        let on = |(x0, x1): &(f32, f32)| (x0 - want.0).abs() < 1e-4 && (x1 - want.1).abs() < 1e-4;
        assert!(
            !sides.is_empty() && sides.iter().all(on),
            "{rule:?}: {sides:?}, want {want:?}"
        );
        assert!(
            quads.iter().all(|(quad, _)| quad.snap == rule.is_none()),
            "{rule:?}: snapped {:?}",
            quads.iter().map(|(quad, _)| quad.snap).collect::<Vec<_>>()
        );
    }
}

/// After a tree wrapped at 2 is drawn, an unwrapped one is drawn at 1: its
/// shadow's cells lie on whole logical pixels, those at 2 on halves.
#[test]
fn an_unwrapped_tree_after_a_wrapped_one_gets_one() {
    let mut part = PartStyle::default();
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 3.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: false,
    }]));
    part.stated = PartStated::SHADOWS;
    let on_grid = |quads: &[(Quad, Background)], step: f32| {
        quads.iter().all(|(quad, _)| {
            let b = quad.bounds;
            [b.x, b.y, b.width, b.height]
                .iter()
                .all(|v| (v / step).fract() == 0.0)
        })
    };
    let wrapped = quads_of(&part, Some(2.0));
    assert!(!on_grid(&wrapped, 1.0) && on_grid(&wrapped, 0.5));
    let unwrapped = quads_of(&part, None);
    assert!(!unwrapped.is_empty() && on_grid(&unwrapped, 1.0));
}

/// A part with a shadow, a translucent fill and an opaque line drawn at
/// half its opacity draws the quads it draws whole, each colour's alpha
/// halved, and its shadow from the cells computed already.
#[test]
fn faded_part_keeps_its_shadow_key_and_scales_alpha() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(0.2, 0.4, 0.6, 0.5));
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 3.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: false,
    }]));
    part.stated = PartStated::SHADOWS | PartStated::FILL;
    let mut look = Look::of(&part, "test", None)?;
    look.line = Some(Lines::Uniform {
        width: 1.0,
        color: Color::BLACK,
        align: LineAlign::Inside,
    });
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
    let drawn = |opacity: f32| {
        let mut recorder = Recorder::default();
        crate::opacity::with_opacity(opacity, || paint_part(&mut recorder, bounds, &look));
        recorder.0
    };
    let whole = drawn(1.0);
    let kept = crate::shadow::kept();
    let half = drawn(0.5);
    assert_eq!((kept, crate::shadow::kept()), (1, 1));
    assert!(whole.len() > 3, "a shadow, a fill and a line");
    assert_eq!(whole.len(), half.len());
    let alpha = |background: &Background| match background {
        Background::Color(color) => color.a,
        Background::Gradient(_) => f32::NAN,
    };
    for ((a, whole), (b, half)) in whole.iter().zip(&half) {
        assert_eq!(
            (a.bounds, a.border.width, a.border.radius),
            (b.bounds, b.border.width, b.border.radius)
        );
        assert_eq!(b.border.color, a.border.color.scale_alpha(0.5));
        assert_eq!(alpha(half), alpha(whole) * 0.5);
    }
    assert_eq!(crate::opacity::current(), 1.0);
    Ok(())
}

/// A part whose shadow would take more than the cache's bound at scale 1
/// (a blur of 2000 or 1e9, an offset of 1e9) is `Unmapped` at its home;
/// one that fits at 1 but not at a window scale of 1e6 draws no shadow
/// there, and its fill still.
#[test]
fn a_shadow_past_the_bound_is_unmapped_or_not_drawn() {
    let layer = |offset_x: f32, blur: f32| ShadowLayer {
        offset_x,
        offset_y: 4.0,
        blur,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: false,
    };
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(1.0, 1.0, 1.0, 1.0));
    part.stated = PartStated::SHADOWS | PartStated::FILL;
    for (offset_x, blur) in [(0.0, 2000.0), (0.0, 1e9), (1e9, 4.2)] {
        part.shadows = Some(Arc::from([layer(offset_x, blur)]));
        assert_eq!(
            Look::of(&part, "popover.panel", None).err(),
            Some(Unmapped("popover.panel")),
            "offset {offset_x}, blur {blur}"
        );
    }
    part.shadows = Some(Arc::from([layer(0.0, 4.2)]));
    assert!(quads_of(&part, Some(1.0)).len() > 1, "drawn at 1");
    let huge = quads_of(&part, Some(1e6));
    assert_eq!(huge.len(), 1, "the fill alone at 1e6: {}", huge.len());
}

/// Two layers of blur 0.1 are `Unmapped` on corners of radius 25, whose
/// tables take more than the bound, and drawn on square corners.
#[test]
fn a_shadows_bound_counts_the_stated_corners() {
    let layer = |offset_y: f32| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur: 0.1,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: false,
    };
    let mut part = PartStyle::default();
    part.shadows = Some(Arc::from([layer(1.0), layer(2.0)]));
    part.stated = PartStated::SHADOWS | PartStated::CORNERS;
    assert!(Look::of(&part, "card.container", None).is_ok());
    part.corners = Corners::uniform(25.0);
    assert_eq!(
        Look::of(&part, "card.container", None).err(),
        Some(Unmapped("card.container"))
    );
}

/// A part box wholly outside the viewport, its shadow's reach included,
/// draws nothing; one whose shadow alone reaches into it draws.
#[test]
fn a_box_outside_the_viewport_draws_nothing() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 4.0,
        blur: 4.2,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: false,
    }]));
    part.stated = PartStated::SHADOWS;
    // The quads drawn with the viewport `gap` below the box; the shadow
    // reaches 14.5 below it.
    let drawn_below = |gap: f32| -> Mapped<usize> {
        let content = iced_widget::Space::new().width(100.0).height(40.0);
        let mut element: Element<'_, (), Theme, Recorder> = part_box(&part, "test", None, content)?;
        let mut recorder = Recorder::default();
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &recorder,
            &Limits::new(Size::ZERO, Size::new(100.0, 40.0)),
        );
        element.as_widget().draw(
            &tree,
            &mut recorder,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &Rectangle::new(Point::new(0.0, 40.0 + gap), Size::new(100.0, 60.0)),
        );
        Ok(recorder.0.len())
    };
    assert_eq!(drawn_below(30.0)?, 0, "the viewport far below the box");
    assert!(
        drawn_below(2.0)? > 0,
        "its shadow reaches down into the viewport"
    );
    Ok(())
}

/// A stroke stated on one side alone draws one quad: that side's band.
#[test]
fn one_side_draws_one_quad() {
    let line = ModelColor::new(0.2, 0.3, 0.4, 1.0);
    let none = StrokeSide::default();
    let mut part = PartStyle::default();
    part.stroke = Stroke::sides(
        none.clone(),
        none.clone(),
        StrokeSide {
            width: 2.0,
            paint: Paint::Solid(line),
        },
        none,
        StrokeAlign::Inside,
    );
    part.stated = PartStated::STROKE;
    let quads = quads_of(&part, None);
    assert_eq!(quads.len(), 1, "{quads:?}");
    let (quad, background) = &quads[0];
    assert_eq!(
        quad.bounds,
        Rectangle::new(Point::new(10.0, 48.0), Size::new(100.0, 2.0))
    );
    assert_eq!(*background, Background::Color(to_color(line)));
}

/// Where no scale is stated, a per-side stroke on a rounded corner it meets
/// draws no line, and no error: the fill and its stated corners stay (prep
/// Settled 1; C10). Where one is, [`super::form`]'s tests draw it.
#[test]
fn a_side_meeting_a_rounded_corner_draws_no_line() -> Result<(), Unmapped> {
    let fill = ModelColor::new(0.9, 0.9, 0.9, 1.0);
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(fill);
    part.corners = Corners::uniform(4.0);
    part.stroke = Stroke::sides(
        StrokeSide {
            width: 1.0,
            paint: Paint::Solid(ModelColor::new(0.0, 0.0, 0.0, 1.0)),
        },
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeAlign::Inside,
    );
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let look = Look::of(&part, "tab.tab", None)?;
    assert_eq!(look.line, None);
    let quads = quads_of(&part, None);
    let [(body, body_fill)] = quads.as_slice() else {
        panic!("one quad: {quads:?}")
    };
    assert_eq!(body.border.radius, Radius::from(4.0));
    assert_eq!(body.border.width, 0.0);
    assert_eq!(*body_fill, Background::Color(to_color(fill)));
    Ok(())
}

/// [`Look::mixed`] sums two looks' lines side by side by their weights
/// (design run 9, ruling 9): colour and width; a side one of them leaves
/// out at the other's width, the colour fading in from nothing; lines of
/// different alignments are the part's own at once; and their fills, a
/// missing one the other's at alpha 0.
#[test]
fn two_looks_mix_their_lines_side_by_side() -> Result<(), Unmapped> {
    let side = |width: f32, color: ModelColor| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let (red, blue) = (
        ModelColor::new(1.0, 0.0, 0.0, 1.0),
        ModelColor::new(0.0, 0.0, 1.0, 1.0),
    );
    let look = |top: StrokeSide, rest: StrokeSide, align, fill: Option<ModelColor>| {
        let mut part = PartStyle::default();
        part.stroke = Stroke::sides(top, rest.clone(), rest.clone(), rest, align);
        part.stated = PartStated::STROKE;
        if let Some(fill) = fill {
            part.fill = Paint::Solid(fill);
            part.stated |= PartStated::FILL;
        }
        Look::of(&part, "tab.tab", None)
    };
    let inside = StrokeAlign::Inside;
    let thin = look(side(1.0, red), side(1.0, red), inside, None)?;
    let wide = look(side(3.0, blue), side(3.0, blue), inside, Some(blue))?;
    let bare = look(StrokeSide::default(), StrokeSide::default(), inside, None)?;
    let mix = |a: &Look, b: &Look, part: f32| {
        let of = [(a.clone(), 1.0 - part), (b.clone(), part)];
        b.clone().mixed(&of, &of)
    };
    let uniform = |look: &Look| match look.line {
        Some(Lines::Uniform { width, color, .. }) => Some((width, color)),
        _ => None,
    };
    let near = |got: Option<(f32, Color)>, width: f32, color: [f32; 4]| {
        got.is_some_and(|(w, c)| {
            (w - width).abs() < 1e-4
                && [c.r, c.g, c.b, c.a]
                    .into_iter()
                    .zip(color)
                    .all(|(got, want)| (got - want).abs() < 1e-4)
        })
    };
    let half = mix(&thin, &wide, 0.5);
    assert!(near(uniform(&half), 2.0, [0.5, 0.0, 0.5, 1.0]), "{half:?}");
    let fill = half.fill().ok_or("no fill").map_err(|_| Unmapped("fill"))?;
    assert!(near(Some((0.0, fill)), 0.0, [0.0, 0.0, 1.0, 0.5]));
    let fading = mix(&bare, &wide, 0.25);
    assert!(
        near(uniform(&fading), 3.0, [0.0, 0.0, 1.0, 0.25]),
        "{fading:?}"
    );
    assert_eq!(mix(&bare, &bare, 0.5).line, None);

    let top = look(side(2.0, red), StrokeSide::default(), inside, None)?;
    let Some(Lines::Sides { widths, colors, .. }) = mix(&top, &wide, 0.5).line else {
        panic!("a line of its own on each side")
    };
    assert_eq!(widths, [2.5, 3.0, 3.0, 3.0]);
    assert!(near(colors[0].map(|c| (0.0, c)), 0.0, [0.5, 0.0, 0.5, 1.0]));
    assert!(near(colors[1].map(|c| (0.0, c)), 0.0, [0.0, 0.0, 1.0, 0.5]));

    let outside = look(side(1.0, red), side(1.0, red), StrokeAlign::Outside, None)?;
    assert_eq!(mix(&outside, &wide, 0.5).line, wide.line, "at once");
    Ok(())
}

/// `breeze_indicator.tsv` (K211): the pixels Breeze's indicator covers
/// partly, at rest, hovered, disabled and while the check fades, at the
/// frame a check box's or a radio button's own fades show at that progress.
/// Laid by the shares Breeze covers them with (`s` the shape to the line's
/// centre line, `k` the line), the quads of [`paint_indicator`] give each
/// within 2 steps:
/// every fill ends half a line in from the indicator's edge, every line lies
/// inside that edge. How much of such a pixel iced's own rasteriser covers
/// is its own and not compared.
#[test]
fn an_indicators_partly_covered_pixels_are_breezes() -> Result<(), Box<dyn std::error::Error>> {
    use crate::widgets::{Control, IndicatorFades, toggle_look};
    use iced_core::time::{Duration, Instant};
    use native_theme::{Preset, Theme as Model, ThemeContext, Timing, WidgetState};
    const VECTORS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../native-theme/tests/vectors/breeze_indicator.tsv"
    );
    let state_of = |cell: &str| {
        cell.split('+').try_fold(WidgetState::NONE, |state, flag| {
            Ok::<_, String>(
                state
                    | match flag {
                        "none" => WidgetState::NONE,
                        "checked" => WidgetState::CHECKED,
                        "partial" => WidgetState::INDETERMINATE,
                        "hover" => WidgetState::HOVER,
                        "disabled" => WidgetState::DISABLED,
                        _ => return Err(format!("no flag {flag}")),
                    },
            )
        })
    };
    let [light, dark] = [ThemeContext::light(), ThemeContext::dark()]
        .map(|context| Model::preset(Preset::KdeBreeze).resolve(&context));
    let table = std::fs::read_to_string(VECTORS)?;
    let mut rows = table.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<&str> = rows.next().ok_or("no columns")?.split('\t').collect();
    let mut read = 0;
    for row in rows {
        let cells: Vec<&str> = row.split('\t').collect();
        let cell = |name: &str| {
            let at = columns.iter().position(|column| *column == name);
            at.and_then(|at| cells.get(at).copied())
                .ok_or(format!("no {name}: {row}"))
        };
        let color = |name: &str| -> Result<Color, Box<dyn std::error::Error>> {
            Ok(crate::to_color(ModelColor::from_hex(cell(name)?)?))
        };
        let r = match cell("scheme")? {
            "dark" => &dark,
            _ => &light,
        };
        let radio = cell("control")? == "radio";
        let toggle = toggle_look(
            r,
            if radio {
                Control::Radio
            } else {
                Control::Checkbox
            },
        )?;
        let part = if radio {
            r.radio.indicator(WidgetState::NONE)
        } else {
            r.checkbox.indicator(WidgetState::NONE)
        };
        let whole = part.transition.ok_or("no transition")?.duration_ms;
        let state = state_of(cell("state")?)?;
        let start = Instant::now();
        let mut fades = IndicatorFades::default();
        if cell("c")? == "none" {
            let _ = fades.frame(&toggle, state, start);
        } else {
            // Set off from the check's other end, now in the middle of the
            // step at `c` of the 10 the transition is shown in (K49).
            assert_eq!(part.transition.map(|t| t.timing), Some(Timing::Steps(10)));
            let flag = state_of(cell("check")?)?;
            let c: f32 = cell("c")?.parse()?;
            let (from, gone) = if state.contains(flag) {
                (state.difference(flag), c + 0.05)
            } else {
                (state | flag, 1.0 - c - 0.05)
            };
            let _ = fades.frame(&toggle, from, start);
            let _ = fades.frame(&toggle, state, start);
            let now = start + Duration::from_millis(whole.into()).mul_f32(gone);
            assert!(fades.frame(&toggle, state, now), "not fading: {row}");
        }
        let passes = toggle.passes(&fades, state);
        let look = |state| toggle.at(state).map(|look| look.indicator.clone());
        let now = look(state).ok_or("no look")?;
        let side = 16.0;
        let edge = Rectangle::new(Point::new(4.0, 4.0), Size::new(side, side));
        let mut recorder = Recorder::default();
        paint_indicator(&mut recorder, edge, &now, &passes, |state| {
            look(state).unwrap_or_else(|| now.clone())
        });
        let (shape, line): (f32, f32) = (cell("s")?.parse()?, cell("k")?.parse()?);
        let mut shown = color("window")?;
        let mut lay = |over: Color, share: f32| {
            let a = over.a * share;
            let mix = |over: f32, under: f32| over * a + under * (1.0 - a);
            shown = Color::from_rgb(
                mix(over.r, shown.r),
                mix(over.g, shown.g),
                mix(over.b, shown.b),
            );
        };
        for (quad, background) in &recorder.0 {
            let Background::Color(fill) = background else {
                return Err("a gradient".into());
            };
            // Breeze's frame pen, 1.001 (probe FP).
            let native_theme::Stroke::Uniform { width, .. } = part.stroke else {
                return Err(format!("no uniform line: {row}").into());
            };
            assert_eq!(width, 1.001, "{row}");
            if fill.a > 0.0 {
                // The fill ends at the line's centre: the radio's stated
                // 0.5 (probe FP), else half the check box's 1.001 pen.
                let centre = part.stroke_inset.unwrap_or(width / 2.0);
                assert_eq!(
                    (radio, centre),
                    (radio, if radio { 0.5 } else { 0.5005 }),
                    "{row}"
                );
                assert_eq!(quad.bounds, grown(edge, [-centre; 4]), "the fill's: {row}");
                assert_eq!(quad.border.width, 0.0, "a line with the fill: {row}");
                lay(*fill, shape);
            }
            if quad.border.width > 0.0 {
                assert_eq!(quad.bounds, edge, "the line's: {row}");
                assert_eq!(quad.border.width, width, "{row}");
                lay(quad.border.color, line);
            }
        }
        let want = color("result")?;
        for (shown, want) in [(shown.r, want.r), (shown.g, want.g), (shown.b, want.b)] {
            let off = (shown - want).abs() * 255.0;
            assert!(off <= 2.5, "{off} steps off: {row}");
        }
        read += 1;
    }
    assert_eq!(read, 130);
    Ok(())
}

/// An indicator's line lies inside its edge and each pass's fill ends where
/// the line's alignment says: half-way through a check fade, under a line 2
/// wide, a pixel the fill reaches shows the checked line's colour over the
/// line at the layer's alpha times `(1 - c) c` (K208), and one it does not
/// reach the line alone: both of the line's pixels are reached where it is
/// aligned inside, the inner one where it is centred, none where outside.
/// So on the left side of a line 2 wide there and 1 wide elsewhere, in one
/// colour; one whose sides have two colours has none to lay as the checked
/// fill, and shows its own alone.
#[test]
fn an_indicators_fills_end_where_the_line_is_aligned() -> Result<(), Unmapped> {
    use native_theme::indicator_passes;
    let (grey, blue) = (
        ModelColor::new(0.5, 0.5, 0.5, 1.0),
        ModelColor::new(0.0, 0.0, 1.0, 1.0),
    );
    let (layer, c) = (0.5, 0.5);
    let passes = indicator_passes(
        &[],
        WidgetState::CHECKED,
        Some((WidgetState::CHECKED, c)),
        &[],
        Some(layer),
        None,
    );
    let mixed = 1.0 - c * (1.0 - c) * layer;
    // Whether the fill reaches the line's outer and its inner pixel.
    let side = |width: f32, color: ModelColor| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let uneven = |top: ModelColor, line: ModelColor, align: StrokeAlign| {
        let thin = side(1.0, line);
        Stroke::sides(side(1.0, top), thin.clone(), thin, side(2.0, line), align)
    };
    type LineOf<'a> = &'a dyn Fn(ModelColor, StrokeAlign) -> Stroke;
    let even: LineOf<'_> = &|line, align| Stroke::uniform_aligned(2.0, line, align);
    let one_color: LineOf<'_> = &|line, align| uneven(line, line, align);
    let two_colors: LineOf<'_> = &|line, align| uneven(ModelColor::BLACK, line, align);
    let none = [false, false];
    for (align, tinted, stroke) in [
        (StrokeAlign::Inside, [true, true], even),
        (StrokeAlign::Center, [false, true], even),
        (StrokeAlign::Outside, none, even),
        (StrokeAlign::Inside, [true, true], one_color),
        (StrokeAlign::Center, [false, true], one_color),
        (StrokeAlign::Outside, none, one_color),
        (StrokeAlign::Inside, none, two_colors),
    ] {
        let look = |line: ModelColor| {
            let mut part = PartStyle::default();
            part.fill = Paint::Solid(ModelColor::WHITE);
            part.stroke = stroke(line, align);
            part.stated = PartStated::FILL | PartStated::STROKE;
            Look::of(&part, "checkbox.indicator", None)
        };
        let (off, on) = (look(grey)?, look(blue)?);
        let size = Size::new(20.0, 20.0);
        let mut renderer = renderer();
        renderer.reset(Rectangle::with_size(size));
        let bounds = Rectangle::new(Point::new(4.0, 4.0), Size::new(12.0, 12.0));
        paint_indicator(&mut renderer, bounds, &on, &passes, |state| {
            if state.contains(WidgetState::CHECKED) {
                on.clone()
            } else {
                off.clone()
            }
        });
        let rgba = renderer.screenshot(Size::new(20, 20), 1.0, Color::WHITE);
        for (x, tinted) in [4, 5].into_iter().zip(tinted) {
            let at = (10 * 20 + x) * 4;
            let red = rgba.get(at).copied().map(f32::from);
            let want = grey.r * 255.0 * if tinted { mixed } else { 1.0 };
            assert!(
                red.is_some_and(|red| (red - want).abs() <= 2.0),
                "{align:?}, x {x}: {red:?}, not {want}"
            );
        }
    }
    Ok(())
}

/// A part's line lies inside its box at every alignment, which says where
/// the fill ends (design run 13): under an opaque and a translucent line 2
/// wide, all round and on the left side alone, the line's outer pixel and
/// its inner one show the line over the fill where the fill reaches them,
/// both at `Inside`, the inner one at `Center`, none at `Outside`, and over
/// what is under the part where it does not; the pixel outside the box
/// stays as it was and the one inside the line is the fill.
#[test]
fn a_parts_fill_ends_where_its_line_is_aligned() -> Mapped<()> {
    let fill = ModelColor::new(0.0, 0.0, 1.0, 1.0);
    let size = Size::new(20.0, 20.0);
    let bounds = Rectangle::new(Point::new(4.0, 4.0), Size::new(12.0, 12.0));
    let mut renderer = renderer();
    for alpha in [1.0, 0.4] {
        let line = ModelColor::new(0.0, 0.0, 0.0, alpha);
        for (align, reached) in [
            (StrokeAlign::Inside, [true, true]),
            (StrokeAlign::Center, [false, true]),
            (StrokeAlign::Outside, [false, false]),
        ] {
            let side = StrokeSide {
                width: 2.0,
                paint: Paint::Solid(line),
            };
            let none = StrokeSide::default();
            for stroke in [
                Stroke::uniform_aligned(2.0, line, align),
                Stroke::sides(none.clone(), none.clone(), none, side, align),
            ] {
                let mut part = PartStyle::default();
                part.fill = Paint::Solid(fill);
                part.stroke = stroke.clone();
                part.stated = PartStated::FILL | PartStated::STROKE;
                renderer.reset(Rectangle::with_size(size));
                paint_part(&mut renderer, bounds, &Look::of(&part, "test", None)?);
                let rgba = renderer.screenshot(Size::new(20, 20), 1.0, Color::WHITE);
                let red_at = |x: usize| rgba.get((10 * 20 + x) * 4).copied().map(f32::from);
                // White is red 255, the fill and the line red 0.
                let over = |reached: bool| if reached { 0.0 } else { 255.0 * (1.0 - alpha) };
                let [outer, inner] = reached.map(over);
                for (x, want) in [(3, 255.0), (4, outer), (5, inner), (6, 0.0)] {
                    let red = red_at(x);
                    assert!(
                        red.is_some_and(|red| (red - want).abs() <= 1.0),
                        "{align:?}, alpha {alpha}, {stroke:?}, x {x}: {red:?}, not {want}"
                    );
                }
            }
        }
    }
    Ok(())
}

/// No quad of a part reaches outside its box, whatever its line's width,
/// alignment and alpha, all round and side by side; and the fill, where
/// the line's sides differ, ends on each side by that side's own width.
#[test]
fn no_quad_reaches_outside_the_box() {
    let outer = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
    let aligns = [
        (StrokeAlign::Inside, 0.0),
        (StrokeAlign::Center, 0.5),
        (StrokeAlign::Outside, 1.0),
    ];
    for (align, share) in aligns {
        for alpha in [1.0, 0.3] {
            let line = ModelColor::new(0.2, 0.3, 0.4, alpha);
            let side = |width: f32| StrokeSide {
                width,
                paint: Paint::Solid(line),
            };
            for (stroke, widths) in [
                (Stroke::uniform_aligned(1.0, line, align), [1.0; 4]),
                (Stroke::uniform_aligned(3.0, line, align), [3.0; 4]),
                (
                    Stroke::sides(side(1.0), side(0.0), side(2.0), side(4.0), align),
                    [1.0, 0.0, 2.0, 4.0],
                ),
            ] {
                let mut part = PartStyle::default();
                part.fill = Paint::Solid(ModelColor::WHITE);
                part.stroke = stroke.clone();
                part.stated = PartStated::FILL | PartStated::STROKE;
                let quads = quads_of(&part, None);
                for (quad, _) in &quads {
                    assert!(quad.bounds.is_within(&outer), "{stroke:?}: {quad:?}");
                }
                let [(body, _), ..] = quads.as_slice() else {
                    panic!("no quad: {stroke:?}")
                };
                assert_eq!(
                    body.bounds,
                    grown(outer, widths.map(|w| -w * share)),
                    "{stroke:?}"
                );
                assert_eq!(body.border.width, 0.0, "{stroke:?}");
            }
        }
    }
}

/// Rule A of the ruling on scales below 1 (probes P18, P21c and P21d; part
/// 2, PEN): a pen line 1 wide is one device pixel on floor(scale × c) at
/// alpha scale, c the coordinate it is drawn at, the scale the stated
/// decimal, at every scale from 0.9 to 0.2, also where no pixel's centre
/// lies within it: the tab's focus line of K252 (c 24, 25, 26, 28, 31, 32
/// on 18, 18, 19, 21, 23, 24 at 0.75 and 12, 12, 13, 14, 15, 16 at 0.5),
/// K152's grid (101.5 on 76 and 50, 122.5 on 91 and 61), K201's line (22
/// on 16 and 11), K130's marks (10, 46, 82 on 9, 41, 73 at 0.9; 8, 36, 65
/// at 0.8; 7, 34, 61 at 0.75; 7, 32, 57 at 0.7; 6, 27, 49 at 0.6; 5, 23, 41
/// at 0.5; 4, 18, 32 at 0.4), K164's line (26 on 23, 20, 19, 18, 15, 13,
/// 10, 7, 5 from 0.9 to 0.2), c 60 on 54 at 0.9; at 0.3 and 0.2 K152's
/// grid (30, 20 and 36, 24) and K130's marks at 82 and 118 (24, 16 and 35,
/// 23; the second amendment, probes F6 to F10). At 1 and 2 nothing changes.
/// A table's grid line, 1 wide on its cell's last column, is that pixel at
/// its share, placed by its middle floor(s × (X + 0.5)), X its column in the
/// window, from right to left too (K256), also in a scroll area moved by a
/// pixel; a line placed where it is drawn is not, and Mid #c4c8cc over
/// white shows P18's #d3d6d9 at 0.75 and #e2e4e6 at 0.5 (K152, K239). All
/// under Qt's raster rule, as kde-breeze states it.
#[test]
fn a_pen_line_below_a_pixel_lies_on_the_pixel_that_holds_it() {
    crate::scale::with_raster(
        Some(RasterRule::QtRaster),
        pen_lines_on_the_pixel_holding_them,
    );
}

/// Without Qt's raster rule a line narrower than a physical pixel has one
/// pixel, wherever it starts, scrolled too, by the rounding of iced's
/// shader: the one iced gives it, else, where both its sides snap to one
/// edge, the one before that edge, or after it where the line leads. Where
/// a scale is stated it fills the pixel; where none is it has one pixel at
/// 1 and at 2, at 2, where it does not lead, the one iced gives it where it
/// ends on a whole pixel, else that or the one before.
/// A line a pixel wide or wider, and one of no width, stay as they are.
#[test]
fn a_thin_line_without_a_raster_rule_has_one_pixel() {
    let line = |start: f32, width: f32, upright: bool| {
        if upright {
            Rectangle::new(Point::new(start, 3.0), Size::new(width, 20.0))
        } else {
            Rectangle::new(Point::new(3.0, start), Size::new(20.0, width))
        }
    };
    let sides = |line: Rectangle, upright: bool| {
        if upright {
            (line.x, line.x + line.width)
        } else {
            (line.y, line.y + line.height)
        }
    };
    // iced_wgpu 0.14.0's `solid_vs_main`: round(v + 0.001).
    let edge = |v: f32, scale: f32| (v * scale + 0.501).floor();
    let pixels = |(from, to): (f32, f32), moved: f32, scale: f32| {
        (edge(from - moved, scale), edge(to - moved, scale))
    };
    let mut lost = 0;
    for upright in [true, false] {
        for step in 0..40_u8 {
            let start = 80.0 + f32::from(step) / 8.0;
            let own = line(start, 0.5, upright);
            for leading in [false, true] {
                for scale in [0.75_f32, 0.8, 0.9, 1.0, 1.25, 1.5, 1.75] {
                    let moved = if upright { 0.0 } else { 7.0 };
                    let what = format!("{start}, upright {upright}, {leading}, {scale}");
                    let drawn = crate::scale::with_scale(Some(scale), || {
                        crate::scale::with_scrolled(moved, || on_its_pixel(own, upright, leading))
                    });
                    let (from, to) = pixels(sides(drawn, upright), moved, scale);
                    assert_eq!(to, from + 1.0, "{what}: one pixel");
                    let (left, right) = sides(drawn, upright);
                    assert!(((right - left) * scale - 1.0).abs() < 1e-3, "{what}: whole");
                    let (iced_from, iced_to) = pixels(sides(own, upright), moved, scale);
                    let want = if iced_to > iced_from || leading {
                        iced_from
                    } else {
                        iced_from - 1.0
                    };
                    lost += u32::from(iced_to == iced_from);
                    assert_eq!(from, want, "{what}");
                }
                let drawn = sides(on_its_pixel(own, upright, leading), upright);
                for scale in [1.0, 2.0] {
                    let (from, to) = pixels(drawn, 0.0, scale);
                    let what = format!("{start}, upright {upright}, {leading}, unstated {scale}");
                    assert_eq!(to, from + 1.0, "{what}");
                    if scale == 2.0 && !leading {
                        let (iced, _) = pixels(sides(own, upright), 0.0, scale);
                        let whole = (start + 0.5).fract() == 0.0;
                        assert!(from == iced || (!whole && from == iced - 1.0), "{what}");
                    }
                }
            }
        }
        for width in [1.0, 0.0] {
            let own = line(10.5, width, upright);
            assert_eq!(on_its_pixel(own, upright, false), own);
        }
        let own = line(80.5, 0.5, upright);
        let qt = crate::scale::with_qt_scale(Some(1.0), || on_its_pixel(own, upright, false));
        assert_eq!(qt, own);
    }
    assert!(lost > 0, "a line iced draws on no pixel");
}

/// A box's sides narrower than a physical pixel, without Qt's raster rule,
/// are each the outermost pixel of the box iced's shader fills: the top and
/// left the first, the bottom and right the last.
#[test]
fn thin_sides_are_the_boxs_outermost_pixels() {
    // iced_wgpu 0.14.0's `solid_vs_main`: round(v + 0.001).
    let edge = |v: f32, scale: f32| (v * scale + 0.501).floor();
    for step in 0..16_u8 {
        let at = 20.0 + f32::from(step) / 8.0;
        let outer = Rectangle::new(Point::new(at, at), Size::new(60.0, 30.0));
        for scale in [0.8_f32, 1.0, 1.25, 1.5] {
            let drawn = crate::scale::with_scale(Some(scale), || {
                sides(outer, [(0.5, 1.0); 4], [Some(Color::BLACK); 4])
            });
            let pixels: Vec<(f32, f32)> = drawn
                .iter()
                .enumerate()
                .map(|(i, (line, _))| {
                    // Top, right, bottom, left.
                    let (from, to) = if i % 2 == 0 {
                        (line.y, line.y + line.height)
                    } else {
                        (line.x, line.x + line.width)
                    };
                    (edge(from, scale), edge(to, scale))
                })
                .collect();
            let first = edge(at, scale);
            let right = edge(at + 60.0, scale);
            let bottom = edge(at + 30.0, scale);
            let want = [
                (first, first + 1.0),
                (right - 1.0, right),
                (bottom - 1.0, bottom),
                (first, first + 1.0),
            ];
            assert_eq!(pixels, want, "{at} at {scale}");
        }
    }
}

/// The body of [`a_pen_line_below_a_pixel_lies_on_the_pixel_that_holds_it`].
fn pen_lines_on_the_pixel_holding_them() {
    let rows = |c: f32, scale: f32| thin_pen(1.0, c, scale).map(|(row, _)| row);
    let marks = [
        (0.9_f32, [9.0, 41.0, 73.0]),
        (0.8, [8.0, 36.0, 65.0]),
        (0.75, [7.0, 34.0, 61.0]),
        (0.7, [7.0, 32.0, 57.0]),
        (0.6, [6.0, 27.0, 49.0]),
        (0.5, [5.0, 23.0, 41.0]),
        (0.4, [4.0, 18.0, 32.0]),
    ];
    for (scale, columns) in marks {
        for (c, column) in [10.0, 46.0, 82.0].into_iter().zip(columns) {
            assert_eq!(rows(c, scale), Some(column), "K130's mark {c} at {scale}");
        }
    }
    let tab = [23.0, 20.0, 19.0, 18.0, 15.0, 13.0, 10.0, 7.0, 5.0];
    let scales = [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2];
    for (scale, row) in scales.into_iter().zip(tab) {
        assert_eq!(rows(26.0, scale), Some(row), "K164's line at {scale}");
        let (_, share) = thin_pen(1.0, 26.0, scale).unwrap_or_default();
        assert_eq!(share, scale, "at {scale}");
    }
    assert_eq!(rows(60.0, 0.9), Some(54.0));
    for (c, scale, row) in [
        (101.5, 0.3, 30.0),
        (101.5, 0.2, 20.0),
        (122.5, 0.3, 36.0),
        (122.5, 0.2, 24.0),
        (82.0, 0.3, 24.0),
        (82.0, 0.2, 16.0),
        (118.0, 0.3, 35.0),
        (118.0, 0.2, 23.0),
    ] {
        assert_eq!(rows(c, scale), Some(row), "{c} at {scale}");
    }
    for (c, at_three_quarters, at_half) in [
        (24.0, 18.0, 12.0),
        (25.0, 18.0, 12.0),
        (26.0, 19.0, 13.0),
        (28.0, 21.0, 14.0),
        (31.0, 23.0, 15.0),
        (32.0, 24.0, 16.0),
        (101.5, 76.0, 50.0),
        (122.5, 91.0, 61.0),
        (22.0, 16.0, 11.0),
    ] {
        assert_eq!(rows(c, 0.75), Some(at_three_quarters), "{c} at 0.75");
        assert_eq!(rows(c, 0.5), Some(at_half), "{c} at 0.5");
        for scale in [1.0, 2.0] {
            assert_eq!(rows(c, scale), None, "{c} at {scale}");
        }
    }
    let grid = Rectangle::new(Point::new(101.0, 0.0), Size::new(1.0, 30.0));
    for (scale, column, drawn, window) in
        [(0.75_f32, 76.0_f32, 75.0, 22.0), (0.5, 50.0, 50.0, 14.0)]
    {
        let (line, share) = pen_line(grid, true, PenAt::Middle, scale).unwrap_or_default();
        assert_eq!((line.x * scale).round(), column, "at {scale}");
        assert_eq!((line.width * scale).round(), 1.0, "at {scale}");
        assert_eq!((line.y, line.height, share), (0.0, 30.0, scale));
        let (line, _) = pen_line(grid, true, PenAt::Drawn, scale).unwrap_or_default();
        assert_eq!((line.x * scale).round(), drawn, "drawn at {scale}");
        let foot = Rectangle::new(Point::new(0.0, 30.0), Size::new(80.0, 1.0));
        let (moved, _) =
            crate::scale::with_scrolled(1.0, || pen_line(foot, false, PenAt::Middle, scale))
                .unwrap_or_default();
        assert_eq!(
            ((moved.y - 1.0) * scale).round(),
            window,
            "scrolled at {scale}"
        );
        let mid = [0xc4_u8, 0xc8, 0xcc].map(f32::from);
        let want = if scale == 0.75 {
            [0xd3_u8, 0xd6, 0xd9]
        } else {
            [0xe2, 0xe4, 0xe6]
        };
        for (mid, want) in mid.iter().zip(want) {
            let got = mid * share + 255.0 * (1.0 - share);
            assert!(
                (got - f32::from(want)).abs() <= 1.0,
                "at {scale}: {got} for {want}"
            );
        }
    }
}

/// Below scale 1 a header's separator between two sections lies on
/// floor(s × x), x the section's last column, and the line after the last
/// section on floor(s × (x + 1)), the header's empty rest's first column
/// (`QHeaderView`, probe F5, K429; probe H2, K458; the third amendment
/// on scales below 1, item 5): sections 102 and 97 wide from 10 (x 111,
/// and the rest's 209) and from 13 (114 and 212), KDE's columns at 0.9,
/// 0.8, 0.75, 0.7, 0.6 and 0.5.
#[test]
fn a_header_separator_below_a_pixel_lies_where_qheaderview_draws_it() {
    let read = [
        (0.9_f32, [99.0, 188.0, 102.0, 190.0]),
        (0.8, [88.0, 167.0, 91.0, 169.0]),
        (0.75, [83.0, 156.0, 85.0, 159.0]),
        (0.7, [77.0, 146.0, 79.0, 148.0]),
        (0.6, [66.0, 125.0, 68.0, 127.0]),
        (0.5, [55.0, 104.0, 57.0, 106.0]),
    ];
    for (scale, columns) in read {
        for (x, column) in [111.0, 209.0, 114.0, 212.0].into_iter().zip(columns) {
            let line = Rectangle::new(Point::new(x, 0.0), Size::new(1.0, 30.0));
            let (thin, share) = crate::scale::with_raster(Some(RasterRule::QtRaster), || {
                pen_line(line, true, PenAt::Drawn, scale)
            })
            .unwrap_or_default();
            assert_eq!(
                ((thin.x * scale).round(), share),
                (column, scale),
                "{x} at {scale}"
            );
        }
    }
}

/// The open tab's line 1 wide below scale 1, along the top or the bottom
/// of a tab 3 to 27 down: one device row on floor(scale × c), c the row it
/// is drawn on (3 on 2, 2 and 1 at 0.8, 0.75 and 0.5; 26 on 20, 19 and 13,
/// K164: its middle 26.5 would put it on 21 at 0.8), at alpha scale (rule
/// A; part 2, section 6).
#[test]
fn a_tab_line_below_a_pixel_is_one_row_at_its_share() {
    use crate::tab_indicator::{IndicatorLook, indicator_line};
    use iced_core::alignment::Vertical;
    for (align, rows) in [
        (Vertical::Top, [2.0, 2.0, 1.0]),
        (Vertical::Bottom, [20.0, 19.0, 13.0]),
    ] {
        let look = IndicatorLook {
            color: Color::from_rgb8(0x3d, 0xae, 0xe9),
            width: 1.0,
            align,
            radius: Radius::default(),
        };
        for (scale, row) in [0.8_f32, 0.75, 0.5].into_iter().zip(rows) {
            let strip = iced_widget::container(indicator_line(look)).padding(3.0);
            let ruled = window_scale_ruled(Some(scale), Some(RasterRule::QtRaster), strip);
            let quads = recorded(ruled, Size::new(100.0, 30.0));
            let [(line, Background::Color(color))] = quads.as_slice() else {
                panic!("one quad at {scale}: {quads:?}")
            };
            assert_eq!((line.bounds.y * scale).round(), row, "{align:?} at {scale}");
            assert_eq!(
                (line.bounds.height * scale).round(),
                1.0,
                "{align:?} at {scale}"
            );
            assert!(
                (color.a - scale).abs() < 1e-6,
                "{align:?} at {scale}: {color:?}"
            );
        }
    }
}

/// One edge of a frame probe P21c read below scale 1: its line's colour,
/// the ground, the fill, the frame's box, the logical row (or column) read
/// across the edge, upright, and per scale the device pixels and colours
/// KDE drew there.
struct FrameEdge {
    name: &'static str,
    line: u32,
    ground: u32,
    fill: Option<u32>,
    bounds: Rectangle,
    across: f32,
    upright: bool,
    /// Whether the frame's box is its widget's whole box, which KDE clips
    /// its painting to: not a tool button's hovered frame, which lies 1
    /// inside it (K149), nor the calendar's button's.
    whole: bool,
    alpha: f32,
    align: StrokeAlign,
    read: &'static [(f32, &'static [(u32, u32)])],
}

/// The model colour of `rgb`, 0xRRGGBB, opaque.
fn rgb(rgb: u32) -> ModelColor {
    let [_, r, g, b] = rgb.to_be_bytes().map(|v| f32::from(v) / 255.0);
    ModelColor::new(r, g, b, 1.0)
}

/// Below scale 1 a frame's line is Qt's antialiased pen (probe P21c,
/// kde-more.md K388 and K390; probe G1): its thin drawer's passes along the
/// line half a logical pixel inside the frame's edge, laid over Qt's brush
/// on the same path, which ends at the pen's centre, as one colour (probe
/// G7, K448): the list's frame (kde.md D42) and its focus frame
/// (kde-more.md K162) at their left and right edges, a tool button's
/// hovered frame (K266) at its top and bottom, the calendar's button (K328)
/// at its left and right, each pixel within its edge's figure of KDE's at
/// 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5 ([`frame_steps`]).
#[test]
fn a_frame_below_a_pixel_is_qts_antialiased_pen() -> Mapped<()> {
    let list = Rectangle::new(Point::ORIGIN, Size::new(200.0, 160.0));
    let tool = Rectangle::new(Point::new(0.0, 9.0), Size::new(60.0, 28.0));
    let calendar = Rectangle::new(Point::new(1.0, 0.0), Size::new(26.0, 30.0));
    const LIGHT: u32 = 0xffffff;
    const WINDOW: u32 = 0xeff0f1;
    const BAR: u32 = 0xdee0e2;
    let (light, window, bar) = (LIGHT, WINDOW, BAR);
    let (frame, focus) = (0xc6c8c9_u32, 0x3daee9_u32);
    let edges = [
        FrameEdge {
            name: "D42, left",
            line: frame,
            ground: window,
            fill: Some(light),
            bounds: list,
            across: 80.0,
            upright: true,
            whole: true,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(0, 0xced0d0), (1, LIGHT)]),
                (0.8, &[(0, 0xd5d6d7), (1, LIGHT)]),
                (0.75, &[(0, 0xd7d9d9), (1, LIGHT)]),
                (0.7, &[(0, 0xdbdcdd), (1, LIGHT)]),
                (0.6, &[(0, 0xe1e3e3), (1, LIGHT)]),
                (0.5, &[(0, 0xe8e8e9)]),
            ],
        },
        FrameEdge {
            name: "D42, right",
            line: frame,
            ground: window,
            fill: Some(light),
            bounds: list,
            across: 80.0,
            upright: true,
            whole: true,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(178, LIGHT), (179, 0xcdcfd0)]),
                (0.8, &[(158, LIGHT), (159, 0xd4d5d6)]),
                (0.75, &[(148, LIGHT), (149, 0xd7d8d9)]),
                (0.7, &[(138, LIGHT), (139, 0xdbdcdd)]),
                (0.6, &[(118, LIGHT), (119, 0xe1e2e3)]),
                (0.5, &[(99, 0xe7e8e8)]),
            ],
        },
        FrameEdge {
            name: "K162, left",
            line: focus,
            ground: window,
            fill: Some(light),
            bounds: list,
            across: 80.0,
            upright: true,
            whole: true,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(0, 0x5abaeb), (1, LIGHT)]),
                (0.8, &[(0, 0x73c4ed), (1, LIGHT)]),
                (0.75, &[(0, 0x7dc8ef), (1, LIGHT)]),
                (0.7, &[(0, 0x8acdf0), (1, LIGHT)]),
                (0.6, &[(0, 0xa0d7f3), (1, LIGHT)]),
                (0.5, &[(0, 0xb4dff5)]),
            ],
        },
        FrameEdge {
            name: "K162, right",
            line: focus,
            ground: window,
            fill: Some(light),
            bounds: list,
            across: 80.0,
            upright: true,
            whole: true,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(178, LIGHT), (179, 0x58b9eb)]),
                (0.8, &[(158, LIGHT), (159, 0x71c3ed)]),
                (0.75, &[(148, LIGHT), (149, 0x7cc7ee)]),
                (0.7, &[(138, LIGHT), (139, 0x89ccf0)]),
                (0.6, &[(118, LIGHT), (119, 0x9ed6f2)]),
                (0.5, &[(99, 0xb3def5)]),
            ],
        },
        FrameEdge {
            name: "K266, top",
            line: focus,
            ground: bar,
            fill: None,
            bounds: tool,
            across: 30.0,
            upright: false,
            whole: false,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(7, BAR), (8, 0x54b6e8), (9, 0xd7dee2)]),
                (0.8, &[(6, BAR), (7, 0x6abce7), (8, 0xd2dce2)]),
                (0.75, &[(6, 0xb1d2e4), (7, 0x93c9e6), (8, BAR)]),
                (0.7, &[(5, BAR), (6, 0x7ec2e6), (7, 0xcedbe3)]),
                (0.6, &[(4, BAR), (5, 0x90c8e5), (6, 0xcddae3)]),
                (0.5, &[(4, 0xa2cee5), (5, 0xcadae3)]),
            ],
        },
        FrameEdge {
            name: "K266, bottom",
            line: focus,
            ground: bar,
            fill: None,
            bounds: tool,
            across: 30.0,
            upright: false,
            whole: false,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(31, BAR), (32, 0x7fc2e6), (33, 0xacd1e4), (34, BAR)]),
                (0.8, &[(28, 0xb6d4e4), (29, 0x85c5e6), (30, BAR)]),
                (0.75, &[(26, 0xcddbe3), (27, 0x75c0e7), (28, BAR)]),
                (0.7, &[(24, BAR), (25, 0x73bfe6), (26, 0xd9dee2)]),
                (0.6, &[(21, 0xa4cee4), (22, 0xb9d4e4)]),
                (0.5, &[(17, 0xc9dae3), (18, 0xa2cde5)]),
            ],
        },
        FrameEdge {
            name: "K328, left",
            line: focus,
            ground: window,
            fill: None,
            bounds: calendar,
            across: 15.0,
            upright: true,
            whole: false,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(0, 0xd6e7f0), (1, 0x67bdeb), (2, WINDOW)]),
                (0.8, &[(0, 0xc3e0ef), (1, 0x8dcced), (2, WINDOW)]),
                (0.75, &[(0, 0xbdddef), (1, 0x9cd1ee), (2, WINDOW)]),
                (0.7, &[(0, 0xb7dcee), (1, 0xabd7ee), (2, WINDOW)]),
                (0.6, &[(0, 0xafd8ee), (1, 0xc6e0ef)]),
                (0.5, &[(0, 0xadd8ee), (1, 0xd9e8f0)]),
            ],
        },
        FrameEdge {
            name: "K328, right",
            line: focus,
            ground: window,
            fill: None,
            bounds: calendar,
            across: 15.0,
            upright: true,
            whole: false,
            alpha: 1.0,
            align: StrokeAlign::Inside,
            read: &[
                (0.9, &[(22, WINDOW), (23, 0x86c9ec), (24, 0xb8dcee)]),
                (0.8, &[(20, 0xc3e0ef), (21, 0x8dcced)]),
                (0.75, &[(18, WINDOW), (19, 0x9ad0ed), (20, 0xbfdeef)]),
                (0.7, &[(17, WINDOW), (18, 0x79c4eb), (19, 0xe9edf0)]),
                (0.6, &[(15, 0xafd8ee), (16, 0xc6e0ef)]),
                (0.5, &[(12, 0xd8e8f0), (13, 0xadd8ee)]),
            ],
        },
    ];
    let misses = frame_misses(&edges, recorded_part)?;
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// [`a_frame_below_a_pixel_is_qts_antialiased_pen`] under kde-breeze dark:
/// P21c's dark rows of the list's frame (D42), its focus frame (K162), the
/// tool button's hovered frame (K266) and the calendar's button (K328).
#[test]
fn a_dark_frame_below_a_pixel_is_qts_antialiased_pen() -> Mapped<()> {
    let list = Rectangle::new(Point::ORIGIN, Size::new(200.0, 160.0));
    let tool = Rectangle::new(Point::new(0.0, 9.0), Size::new(60.0, 28.0));
    let calendar = Rectangle::new(Point::new(1.0, 0.0), Size::new(26.0, 30.0));
    const BASE: u32 = 0x141618;
    const WINDOW: u32 = 0x202326;
    const BAR: u32 = 0x292c30;
    let (frame, focus) = (0x4c4e51_u32, 0x3daee9_u32);
    let edge = |name, line, ground, fill, bounds, across, upright, whole, read: Read| FrameEdge {
        name,
        line,
        ground,
        fill,
        bounds,
        across,
        upright,
        whole,
        alpha: 1.0,
        align: StrokeAlign::Inside,
        read,
    };
    let edges = [
        edge(
            "D42 dark, left",
            frame,
            WINDOW,
            Some(BASE),
            list,
            80.0,
            true,
            true,
            &[
                (0.9, &[(0, 0x444649), (1, BASE)]),
                (0.8, &[(0, 0x3d3f41), (1, BASE)]),
                (0.75, &[(0, 0x3b3c3f), (1, BASE)]),
                (0.7, &[(0, 0x37393c), (1, BASE)]),
                (0.6, &[(0, 0x303335), (1, BASE)]),
                (0.5, &[(0, 0x2b2d2f)]),
            ],
        ),
        edge(
            "D42 dark, right",
            frame,
            WINDOW,
            Some(BASE),
            list,
            80.0,
            true,
            true,
            &[
                (0.9, &[(178, BASE), (179, 0x454749), (180, WINDOW)]),
                (0.8, &[(158, BASE), (159, 0x3e4042), (160, WINDOW)]),
                (0.75, &[(148, BASE), (149, 0x3b3d40)]),
                (0.7, &[(138, BASE), (139, 0x38393d)]),
                (0.6, &[(118, BASE), (119, 0x313335)]),
                (0.5, &[(99, 0x2b2e30)]),
            ],
        ),
        edge(
            "K162 dark, left",
            focus,
            WINDOW,
            Some(BASE),
            list,
            80.0,
            true,
            true,
            &[
                (0.9, &[(0, 0x3797c9), (1, BASE)]),
                (0.8, &[(0, 0x3284ad), (1, BASE)]),
                (0.75, &[(0, 0x317ca4), (1, BASE)]),
                (0.7, &[(0, 0x2e7296), (1, BASE)]),
                (0.6, &[(0, 0x29617e), (1, BASE)]),
                (0.5, &[(0, 0x255269)]),
            ],
        ),
        edge(
            "K162 dark, right",
            focus,
            WINDOW,
            Some(BASE),
            list,
            80.0,
            true,
            true,
            &[
                (0.9, &[(178, BASE), (179, 0x3899cb)]),
                (0.8, &[(158, BASE), (159, 0x3386b0)]),
                (0.75, &[(148, BASE), (149, 0x317da5)]),
                (0.7, &[(138, BASE), (139, 0x2f7298)]),
                (0.6, &[(118, BASE), (119, 0x29617e)]),
                (0.5, &[(99, 0x25526a)]),
            ],
        ),
        edge(
            "K266 dark, top",
            focus,
            BAR,
            None,
            tool,
            30.0,
            false,
            false,
            &[
                (0.9, &[(7, BAR), (8, 0x3a9bce), (9, 0x293137)]),
                (0.8, &[(6, BAR), (7, 0x378ab5), (8, 0x2b363d)]),
                (0.75, &[(6, 0x2f5064), (7, 0x336987), (8, BAR)]),
                (0.7, &[(5, BAR), (6, 0x357a9f), (7, 0x2b3942)]),
                (0.6, &[(4, BAR), (5, 0x326b89), (6, 0x2b3a45)]),
                (0.5, &[(4, 0x315d75), (5, 0x2c3c47)]),
            ],
        ),
        edge(
            "K266 dark, bottom",
            focus,
            BAR,
            None,
            tool,
            30.0,
            false,
            false,
            &[
                (0.9, &[(31, BAR), (32, 0x35789d), (33, 0x2f5469), (34, BAR)]),
                (0.8, &[(28, 0x2e4c5e), (29, 0x337496), (30, BAR)]),
                (0.75, &[(26, 0x2b3a43), (27, 0x3581a8), (28, BAR)]),
                (0.7, &[(24, BAR), (25, 0x3682aa), (26, 0x2a3035)]),
                (0.6, &[(21, 0x305b73), (22, 0x2e4a5b)]),
                (0.5, &[(17, 0x2c3d48), (18, 0x305c74)]),
            ],
        ),
        edge(
            "K328 dark, left",
            focus,
            WINDOW,
            None,
            calendar,
            15.0,
            true,
            false,
            &[
                (0.9, &[(0, 0x243641), (1, 0x368cba), (2, WINDOW)]),
                (0.8, &[(0, 0x274557), (1, 0x2f7091), (2, WINDOW)]),
                (0.75, &[(0, 0x28495c), (1, 0x2e6582), (2, WINDOW)]),
                (0.7, &[(0, 0x294f63), (1, 0x2b5871), (2, WINDOW)]),
                (0.6, &[(0, 0x2a556c), (1, 0x274353)]),
                (0.5, &[(0, 0x2b576f), (1, 0x24353e)]),
            ],
        ),
        edge(
            "K328 dark, right",
            focus,
            WINDOW,
            None,
            calendar,
            15.0,
            true,
            false,
            &[
                (0.9, &[(22, WINDOW), (23, 0x317499), (24, 0x294e62)]),
                (0.8, &[(20, 0x274557), (21, 0x2f7091)]),
                (0.75, &[(18, WINDOW), (19, 0x2e6583), (20, 0x28495b)]),
                (0.7, &[(17, WINDOW), (18, 0x337fa7), (19, 0x21272c)]),
                (0.6, &[(15, 0x2a556c), (16, 0x274353)]),
                (0.5, &[(12, 0x24353f), (13, 0x2a566e)]),
            ],
        ),
    ];
    let misses = frame_misses(&edges, recorded_part)?;
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A part stating its line's centre 0.5 inside its edge under a pen 1.001
/// wide (`PartStyle::stroke_inset`, the groove's: design-pen-inset.md §6,
/// iced 4) lays the pen's path 0.5 × s inside the edge at each scale, its
/// radius R − 0.5, and the pen its own 1.001; unstated, half the pen,
/// 0.5005.
#[test]
fn a_stated_inset_places_the_pens_path() -> Result<(), Box<dyn std::error::Error>> {
    let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(40.0, 30.0));
    let color = Color::from_rgb(0.2, 0.3, 0.4);
    for scale in [1.0_f32, 1.5, 2.0, 0.75] {
        for (stated, inset) in [(Some(0.5_f32), 0.5_f64), (None, f64::from(FRAME_PEN / 2.0))] {
            let line = qt_line(
                bounds,
                [5.0; 4],
                (FRAME_PEN, LineAlign::Center, stated),
                color,
                scale,
            )
            .ok_or("no line")?;
            let s = device_scale(scale);
            let by = inset * s;
            let at = format!("{stated:?} at {scale}");
            let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
            let centre = &line.centre;
            assert!(near(centre.left, 10.0 * s + by), "{at}");
            assert!(near(centre.top, 20.0 * s + by), "{at}");
            assert!(near(centre.right, 50.0 * s - by), "{at}");
            assert!(near(centre.bottom, 50.0 * s - by), "{at}");
            for radius in centre.radii {
                assert!(near(radius, 5.0 * s - by), "{at}: {radius}");
            }
            let Some(shadow::Qt::Pen { width, .. }) = line.pen.qt else {
                return Err(format!("{at}: no pen").into());
            };
            assert_eq!(width, f64::from(FRAME_PEN), "{at}");
        }
    }
    Ok(())
}

/// A round part under Breeze's frame pen whose radius is half its side, the
/// scroll bar's thumb (8 by 20, radius 4) and the slider's handle (18
/// across, radius 9), is laid by core at 1, 1.5 and 0.75: each radius of
/// the pen's centre line is cut to half the side it rounds on its own
/// axis, as Qt cuts it (`QtPath::rounded_box`: the handle's circle 16.999
/// across), so no radius overruns its side and leaves the part to iced's
/// quads; the thumb's cut on each axis is
/// `shadow::tests::a_thumbs_corners_are_cut_on_each_axis`'s.
#[test]
fn a_pill_under_breezes_frame_pen_is_laid_by_core() {
    let color = Color::from_rgb(0.2, 0.3, 0.4);
    let parts = [
        ("thumb", Size::new(8.0, 20.0), 4.0),
        ("handle", Size::new(18.0, 18.0), 9.0),
    ];
    for (name, size, radius) in parts {
        for scale in [1.0, 1.5, 0.75] {
            let bounds = Rectangle::new(Point::new(10.0, 10.0), size);
            let line = Some((FRAME_PEN, color, LineAlign::Center));
            let mut recorder = Recorder::default();
            assert!(
                qt_part(
                    &mut recorder,
                    bounds,
                    [radius; 4],
                    None,
                    (line, None),
                    QtLaid::All,
                    scale
                ),
                "{name} at {scale}"
            );
        }
    }
}

/// Breeze's own frame pens as kde-breeze records them ([`recorded_pen`]:
/// probe FP), handed to core's thin drawer as they are, not on the cells'
/// grid: the edges a 1 px line half a pixel in misses by 3 steps, the tool
/// button's hovered frame (K266) at its bottom and the calendar's button
/// (K328) at its right, light and dark, each pixel within 1 step of KDE's
/// at 0.9 to 0.5; and in the red KDE's own figures (design-pen-inset.md
/// §6): K266's row 26 at 0.75 26 of 255, 17 of the 161 steps from the bar
/// to the line, as KDE's (a 1 px line half a pixel in gives 14); K328's
/// right at 0.75 columns 19 and 20 0x9a and 0xbf, at 0.5 columns 12 and 13
/// 0xd8 and 0xad; K162's right at 0.75 column 149 0x7c, and at 0.5 column
/// 99 within 1 step of KDE's 0xb3 (the connector draws 0xb4), on the pixel
/// the brush covers in part.
#[test]
fn breezes_frame_pen_is_drawn_where_qt_draws_it() -> Mapped<()> {
    let tool = Rectangle::new(Point::new(0.0, 9.0), Size::new(60.0, 28.0));
    let calendar = Rectangle::new(Point::new(1.0, 0.0), Size::new(26.0, 30.0));
    let focus = 0x3daee9_u32;
    let edge = |name, ground, bounds, across, upright, read: Read| FrameEdge {
        name,
        line: focus,
        ground,
        fill: None,
        bounds,
        across,
        upright,
        whole: false,
        alpha: 1.0,
        align: StrokeAlign::Inside,
        read,
    };
    let edges = [
        edge(
            "K266 by Breeze's pen, bottom",
            0xdee0e2,
            tool,
            30.0,
            false,
            &[
                (
                    0.9,
                    &[
                        (31, 0xdee0e2),
                        (32, 0x7fc2e6),
                        (33, 0xacd1e4),
                        (34, 0xdee0e2),
                    ],
                ),
                (0.8, &[(28, 0xb6d4e4), (29, 0x85c5e6), (30, 0xdee0e2)]),
                (0.75, &[(26, 0xcddbe3), (27, 0x75c0e7), (28, 0xdee0e2)]),
                (0.7, &[(24, 0xdee0e2), (25, 0x73bfe6), (26, 0xd9dee2)]),
                (0.6, &[(21, 0xa4cee4), (22, 0xb9d4e4)]),
                (0.5, &[(17, 0xc9dae3), (18, 0xa2cde5)]),
            ],
        ),
        edge(
            "K266 dark by Breeze's pen, bottom",
            0x292c30,
            tool,
            30.0,
            false,
            &[
                (
                    0.9,
                    &[
                        (31, 0x292c30),
                        (32, 0x35789d),
                        (33, 0x2f5469),
                        (34, 0x292c30),
                    ],
                ),
                (0.8, &[(28, 0x2e4c5e), (29, 0x337496), (30, 0x292c30)]),
                (0.75, &[(26, 0x2b3a43), (27, 0x3581a8), (28, 0x292c30)]),
                (0.7, &[(24, 0x292c30), (25, 0x3682aa), (26, 0x2a3035)]),
                (0.6, &[(21, 0x305b73), (22, 0x2e4a5b)]),
                (0.5, &[(17, 0x2c3d48), (18, 0x305c74)]),
            ],
        ),
        edge(
            "K328 by Breeze's pen, right",
            0xeff0f1,
            calendar,
            15.0,
            true,
            &[
                (0.9, &[(22, 0xeff0f1), (23, 0x86c9ec), (24, 0xb8dcee)]),
                (0.8, &[(20, 0xc3e0ef), (21, 0x8dcced)]),
                (0.75, &[(18, 0xeff0f1), (19, 0x9ad0ed), (20, 0xbfdeef)]),
                (0.7, &[(17, 0xeff0f1), (18, 0x79c4eb), (19, 0xe9edf0)]),
                (0.6, &[(15, 0xafd8ee), (16, 0xc6e0ef)]),
                (0.5, &[(12, 0xd8e8f0), (13, 0xadd8ee)]),
            ],
        ),
        edge(
            "K328 dark by Breeze's pen, right",
            0x202326,
            calendar,
            15.0,
            true,
            &[
                (0.9, &[(22, 0x202326), (23, 0x317499), (24, 0x294e62)]),
                (0.8, &[(20, 0x274557), (21, 0x2f7091)]),
                (0.75, &[(18, 0x202326), (19, 0x2e6583), (20, 0x28495b)]),
                (0.7, &[(17, 0x202326), (18, 0x337fa7), (19, 0x21272c)]),
                (0.6, &[(15, 0x2a556c), (16, 0x274353)]),
                (0.5, &[(12, 0x24353f), (13, 0x2a566e)]),
            ],
        ),
    ];
    let misses = frame_misses(&edges, recorded_part)?;
    assert!(misses.is_empty(), "{misses:#?}");
    // KDE's figures in the red, light (P21c): (edge, scale, pixel, red).
    let list = Rectangle::new(Point::ORIGIN, Size::new(200.0, 160.0));
    let mut k162 = edge("K162, right", 0xeff0f1, list, 80.0, true, &[]);
    k162.fill = Some(0xffffff);
    k162.whole = true;
    let figures = [
        (
            edge("K266, bottom", 0xdee0e2, tool, 30.0, false, &[]),
            0.75,
            26,
            0xcd,
        ),
        (
            edge("K328, right", 0xeff0f1, calendar, 15.0, true, &[]),
            0.75,
            19,
            0x9a,
        ),
        (
            edge("K328, right", 0xeff0f1, calendar, 15.0, true, &[]),
            0.75,
            20,
            0xbf,
        ),
        (
            edge("K328, right", 0xeff0f1, calendar, 15.0, true, &[]),
            0.5,
            12,
            0xd8,
        ),
        (
            edge("K328, right", 0xeff0f1, calendar, 15.0, true, &[]),
            0.5,
            13,
            0xad,
        ),
        (k162, 0.75, 149, 0x7c),
    ];
    let red = |edge: &FrameEdge, scale: f32, at: usize| -> Mapped<Option<u8>> {
        let look = Look::of(&recorded_part(edge), "test", None)?;
        let widget = edge.whole.then_some(edge.bounds);
        let (rgba, wide) = part_shot(&look, edge.bounds, widget, scale, edge.ground);
        let across = (edge.across * scale).floor() as usize;
        let (x, y) = if edge.upright {
            (at, across)
        } else {
            (across, at)
        };
        Ok(rgba.get((y * wide + x) * 4).copied())
    };
    for (edge, scale, at, want) in &figures {
        assert_eq!(
            red(edge, *scale, *at)?,
            Some(*want),
            "{} at {scale}, {at}",
            edge.name
        );
    }
    let mut k162 = edge("K162, right", 0xeff0f1, list, 80.0, true, &[]);
    k162.fill = Some(0xffffff);
    k162.whole = true;
    let got = red(&k162, 0.5, 99)?;
    assert!(
        got.is_some_and(|red| red.abs_diff(0xb3) <= 1),
        "K162 at 0.5: {got:02x?}, within 1 step of KDE's 0xb3"
    );
    Ok(())
}

/// The list's frame below scale 1 as kde-breeze's own `list.container`
/// part draws it, light and dark (its line on the edge's centre): P21c's
/// D42 rows, within 3 steps at 0.9 to 0.5.
#[test]
fn the_presets_list_frame_below_a_pixel_is_qts_antialiased_pen() -> Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    let list = Rectangle::new(Point::ORIGIN, Size::new(200.0, 160.0));
    let edge = |name, line, ground, fill, read: Read| FrameEdge {
        name,
        line,
        ground,
        fill: Some(fill),
        bounds: list,
        across: 80.0,
        upright: true,
        whole: true,
        alpha: 1.0,
        align: StrokeAlign::Center,
        read,
    };
    const WINDOW: u32 = 0xeff0f1;
    const BASE: u32 = 0xffffff;
    const DARK_WINDOW: u32 = 0x202326;
    const DARK_BASE: u32 = 0x141618;
    let light = [
        edge(
            "D42, left",
            0xc6c8c9,
            WINDOW,
            BASE,
            &[
                (0.9, &[(0, 0xced0d0), (1, BASE)]),
                (0.8, &[(0, 0xd5d6d7), (1, BASE)]),
                (0.75, &[(0, 0xd7d9d9), (1, BASE)]),
                (0.7, &[(0, 0xdbdcdd), (1, BASE)]),
                (0.6, &[(0, 0xe1e3e3), (1, BASE)]),
                (0.5, &[(0, 0xe8e8e9)]),
            ],
        ),
        edge(
            "D42, right",
            0xc6c8c9,
            WINDOW,
            BASE,
            &[
                (0.9, &[(178, BASE), (179, 0xcdcfd0)]),
                (0.8, &[(158, BASE), (159, 0xd4d5d6)]),
                (0.75, &[(148, BASE), (149, 0xd7d8d9)]),
                (0.7, &[(138, BASE), (139, 0xdbdcdd)]),
                (0.6, &[(118, BASE), (119, 0xe1e2e3)]),
                (0.5, &[(99, 0xe7e8e8)]),
            ],
        ),
    ];
    let dark = [
        edge(
            "D42 dark, left",
            0x4c4e51,
            DARK_WINDOW,
            DARK_BASE,
            &[
                (0.9, &[(0, 0x444649), (1, DARK_BASE)]),
                (0.8, &[(0, 0x3d3f41), (1, DARK_BASE)]),
                (0.75, &[(0, 0x3b3c3f), (1, DARK_BASE)]),
                (0.7, &[(0, 0x37393c), (1, DARK_BASE)]),
                (0.6, &[(0, 0x303335), (1, DARK_BASE)]),
                (0.5, &[(0, 0x2b2d2f)]),
            ],
        ),
        edge(
            "D42 dark, right",
            0x4c4e51,
            DARK_WINDOW,
            DARK_BASE,
            &[
                (0.9, &[(178, DARK_BASE), (179, 0x454749)]),
                (0.8, &[(158, DARK_BASE), (159, 0x3e4042)]),
                (0.75, &[(148, DARK_BASE), (149, 0x3b3d40)]),
                (0.7, &[(138, DARK_BASE), (139, 0x38393d)]),
                (0.6, &[(118, DARK_BASE), (119, 0x313335)]),
                (0.5, &[(99, 0x2b2e30)]),
            ],
        ),
    ];
    let mut misses = Vec::new();
    for (context, edges) in [
        (ThemeContext::light(), &light),
        (ThemeContext::dark(), &dark),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let part = r.list.container(WidgetState::NONE);
        assert!(
            matches!(
                part.stroke,
                Stroke::Uniform {
                    width: 1.0,
                    align: StrokeAlign::Center,
                    ..
                }
            ),
            "{:?}",
            part.stroke
        );
        misses.extend(frame_misses(edges, |_| part.clone())?);
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// The plain combo box's field below scale 1 as kde-breeze's own
/// `combo_box.field` part draws it 1 inside a widget at (10, 50), 200 by
/// 32 (probe G2, K442): in an active window its shadow, a ring of Qt's
/// pen in #20000000 round the box grown down by 1, under the frame; in an
/// inactive one none; each cut to the widget's span. The column at 130,
/// light at 0.9, 0.5, 0.4, 0.3 and 0.2, dark at 0.5 and 0.3, within 3
/// steps of KDE's.
#[test]
fn the_combo_boxs_shadow_below_a_pixel_is_a_ring_of_qts_pen() -> Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    let widget = Rectangle::new(Point::new(10.0, 50.0), Size::new(200.0, 32.0));
    let field = Rectangle::new(Point::new(11.0, 51.0), Size::new(198.0, 30.0));
    const WINDOW: u32 = 0xeff0f1;
    const DARK: u32 = 0x202326;
    let rows = |name, ground, read: Read| FrameEdge {
        name,
        line: 0,
        ground,
        fill: None,
        bounds: field,
        across: 130.0,
        upright: false,
        whole: true,
        alpha: 1.0,
        align: StrokeAlign::Inside,
        read,
    };
    let light_active = [rows(
        "G2 light, active",
        WINDOW,
        &[
            (
                0.9,
                &[
                    (44, WINDOW),
                    (45, 0xe8e9e9),
                    (46, 0xd8d8d9),
                    (47, 0xfcfcfc),
                    (71, 0xfafafa),
                    (72, 0xd6d6d7),
                    (73, 0xd9d9da),
                    (74, WINDOW),
                ],
            ),
            (
                0.5,
                &[
                    (24, WINDOW),
                    (25, 0xe1e1e1),
                    (26, 0xf6f6f6),
                    (27, 0xfcfcfc),
                    (39, 0xf6f6f6),
                    (40, 0xe1e1e1),
                    (41, WINDOW),
                ],
            ),
            (
                0.4,
                &[
                    (19, WINDOW),
                    (20, 0xe3e4e5),
                    (21, 0xfafafa),
                    (22, 0xfcfcfc),
                    (31, 0xf6f6f7),
                    (32, 0xe2e2e4),
                    (33, WINDOW),
                ],
            ),
            (
                0.3,
                &[
                    (14, WINDOW),
                    (15, 0xe9e9e9),
                    (16, 0xfcfcfc),
                    (23, 0xf7f7f7),
                    (24, 0xe6e7e8),
                    (25, WINDOW),
                ],
            ),
            (
                0.2,
                &[
                    (9, WINDOW),
                    (10, 0xf1f1f1),
                    (11, 0xfcfcfc),
                    (15, 0xf8f8f8),
                    (16, WINDOW),
                ],
            ),
        ],
    )];
    let light_inactive = [rows(
        "G2 light, inactive",
        WINDOW,
        &[
            (
                0.9,
                &[
                    (44, WINDOW),
                    (45, 0xebeced),
                    (46, 0xdadadb),
                    (71, 0xfafafa),
                    (72, 0xd6d7d8),
                    (73, WINDOW),
                ],
            ),
            (
                0.5,
                &[
                    (25, 0xe6e6e7),
                    (26, 0xf6f6f6),
                    (39, 0xf6f6f6),
                    (40, 0xe6e6e7),
                ],
            ),
            (
                0.4,
                &[
                    (20, 0xe8e8e9),
                    (21, 0xfafafa),
                    (31, 0xf6f6f7),
                    (32, 0xe8e9ea),
                ],
            ),
            (0.3, &[(15, 0xececec), (23, 0xf7f7f7), (24, 0xebebed)]),
            (0.2, &[(10, 0xf2f3f3), (15, 0xf8f8f8)]),
        ],
    )];
    let dark_active = [rows(
        "G2 dark, active",
        DARK,
        &[
            (
                0.5,
                &[
                    (24, DARK),
                    (25, 0x333739),
                    (26, 0x2e3135),
                    (27, 0x292c30),
                    (39, 0x2f3136),
                    (40, 0x33373a),
                    (41, DARK),
                ],
            ),
            (
                0.3,
                &[
                    (14, DARK),
                    (15, 0x323438),
                    (16, 0x292c30),
                    (23, 0x2e3034),
                    (24, 0x2a2d31),
                    (25, DARK),
                ],
            ),
        ],
    )];
    let dark_inactive = [rows(
        "G2 dark, inactive",
        DARK,
        &[
            (
                0.5,
                &[
                    (25, 0x34373a),
                    (26, 0x2e3135),
                    (39, 0x2f3136),
                    (40, 0x34373a),
                ],
            ),
            (0.3, &[(15, 0x323538), (23, 0x2e3034), (24, 0x2b2e31)]),
        ],
    )];
    let mut misses = Vec::new();
    for (mut context, active, edges) in [
        (ThemeContext::light(), true, &light_active),
        (ThemeContext::light(), false, &light_inactive),
        (ThemeContext::dark(), true, &dark_active),
        (ThemeContext::dark(), false, &dark_inactive),
    ] {
        context.window_active = active;
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let part = r.combo_box.field(WidgetState::NONE);
        let m = part.margin;
        assert_eq!(
            [m.top, m.right, m.bottom, m.left],
            [1.0; 4],
            "the field's margin"
        );
        for edge in edges.iter() {
            let look = Look::of(&part, "combo_box.field", None)?;
            for (scale, pixels) in edge.read {
                let (rgba, wide) = part_shot(&look, field, Some(widget), *scale, edge.ground);
                let column = (edge.across * scale).floor() as usize;
                for (row, want) in *pixels {
                    let start = (*row as usize * wide + column) * 4;
                    let got = rgba.get(start..start + 3).unwrap_or_default();
                    let want = &want.to_be_bytes()[1..];
                    let off = got
                        .iter()
                        .zip(want)
                        .map(|(got, want)| got.abs_diff(*want))
                        .max();
                    if got.len() != 3 || off.is_none_or(|off| off > 3) {
                        misses.push(format!(
                            "{} at {scale}, row {row}: {got:02x?}, KDE {want:02x?}",
                            edge.name
                        ));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A table's grid below scale 1 both ways (K152; probe F7,
/// `out_f7_fit.txt`): the vertical lines on the columns 112, 192, 272 left
/// to right and 147, 227, 307 right to left at scale 1, the table drawing
/// each on the cell's far column or, right to left, on its first, lie on
/// floor(s × (x + 0.5)), F7's readings at 0.9 to 0.2.
#[test]
fn a_grid_below_a_pixel_lies_on_its_middle_both_ways() {
    let read: [(f32, [f32; 3], [f32; 3]); 9] = [
        (0.9, [101.0, 173.0, 245.0], [132.0, 204.0, 276.0]),
        (0.8, [90.0, 154.0, 218.0], [118.0, 182.0, 246.0]),
        (0.75, [84.0, 144.0, 204.0], [110.0, 170.0, 230.0]),
        (0.7, [78.0, 134.0, 190.0], [103.0, 159.0, 215.0]),
        (0.6, [67.0, 115.0, 163.0], [88.0, 136.0, 184.0]),
        (0.5, [56.0, 96.0, 136.0], [73.0, 113.0, 153.0]),
        (0.4, [45.0, 77.0, 109.0], [59.0, 91.0, 123.0]),
        (0.3, [33.0, 57.0, 81.0], [44.0, 68.0, 92.0]),
        (0.2, [22.0, 38.0, 54.0], [29.0, 45.0, 61.0]),
    ];
    for (scale, ltr, rtl) in read {
        for (columns, want, order) in [
            ([112.0_f32, 192.0, 272.0], ltr, "ltr"),
            ([147.0, 227.0, 307.0], rtl, "rtl"),
        ] {
            for (x, want) in columns.into_iter().zip(want) {
                let line = Rectangle::new(Point::new(x, 0.0), Size::new(1.0, 30.0));
                let (line, _) = crate::scale::with_raster(Some(RasterRule::QtRaster), || {
                    pen_line(line, true, PenAt::Middle, scale)
                })
                .unwrap_or_default();
                assert_eq!((line.x * scale).round(), want, "{order} {x} at {scale}");
            }
        }
    }
}

/// kde-breeze's side bar's line below scale 1 (probe G9, K452: K167's
/// `KPageListView` 117 wide, the line at 116.5, cut to the frame's column
/// 116): the preset's own `sidebar.container` over the window's colour,
/// light and dark, within 3 steps at 0.9 to 0.5, and none at 0.6, where
/// the frame's column has no physical pixel.
#[test]
fn the_side_bars_line_below_a_pixel_is_qts_pen_in_its_column() -> Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    let view = Rectangle::new(Point::ORIGIN, Size::new(117.0, 261.0));
    let edge = |name, ground, read: Read| FrameEdge {
        name,
        line: 0,
        ground,
        fill: None,
        bounds: view,
        across: 100.0,
        upright: true,
        whole: true,
        alpha: 1.0,
        align: StrokeAlign::Inside,
        read,
    };
    const WINDOW: u32 = 0xeff0f1;
    const BASE: u32 = 0xffffff;
    const DARK_WINDOW: u32 = 0x202326;
    const DARK_BASE: u32 = 0x141618;
    let light = [edge(
        "K167",
        WINDOW,
        &[
            (0.9, &[(103, BASE), (104, 0xdddfdf), (105, WINDOW)]),
            (0.8, &[(92, BASE), (93, 0xdddede), (94, WINDOW)]),
            (0.75, &[(86, BASE), (87, 0xd8dada)]),
            (0.7, &[(80, BASE), (81, 0xd8dadb)]),
            (0.6, &[(68, BASE), (69, BASE)]),
            (0.5, &[(57, BASE), (58, 0xe5e5e7)]),
        ],
    )];
    let dark = [edge(
        "K167 dark",
        DARK_WINDOW,
        &[
            (
                0.9,
                &[(103, DARK_BASE), (104, 0x35373a), (105, DARK_WINDOW)],
            ),
            (0.8, &[(92, DARK_BASE), (93, 0x353739)]),
            (0.75, &[(86, DARK_BASE), (87, 0x3a3c3f)]),
            (0.7, &[(80, DARK_BASE), (81, 0x393c3f)]),
            (0.6, &[(68, DARK_BASE), (69, DARK_BASE)]),
            (0.5, &[(57, DARK_BASE), (58, 0x2d2f31)]),
        ],
    )];
    let mut misses = Vec::new();
    for (context, edges) in [
        (ThemeContext::light(), &light),
        (ThemeContext::dark(), &dark),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let part = r.sidebar.container(WidgetState::NONE);
        let frame = crate::scale::with_frame_column(|| frame_misses(edges, |_| part.clone()));
        misses.extend(frame?);
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// Below scale 1 a button's shadow, a ring of Qt's pen grown down by its
/// offset into the margin, is cut to the widget's device span (rule CHILD;
/// review 29, S1): kde-breeze's button shadow (black at 0.125, 1 down, no
/// blur) under a body 10 high in a widget 11 high at 0.75 lays the ring's
/// band to device 8.375, past the span's end on r(8.25) = 8: row 8 keeps
/// the ground where the widget is stated, and takes about 0.035 of black
/// where it is not.
#[test]
fn a_shadow_ring_below_a_pixel_is_cut_to_its_widgets_span() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0xfcfcfc));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0xd1d1d2), StrokeAlign::Inside);
    part.shadows = Some(Arc::from([ShadowLayer {
        color: ModelColor::new(0.0, 0.0, 0.0, 0.125),
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 0.0,
        spread: 0.0,
        inset: false,
    }]));
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
    let look = Look::of(&part, "test", None)?;
    let widget = Rectangle::new(Point::new(9.0, 0.0), Size::new(62.0, 11.0));
    let body = Rectangle::new(Point::new(10.0, 0.0), Size::new(60.0, 10.0));
    let red = |widget: Option<Rectangle>| {
        let (rgba, wide) = part_shot(&look, body, widget, 0.75, 0xffffff);
        rgba.get((8 * wide + 30) * 4).copied()
    };
    assert_eq!(red(Some(widget)), Some(255), "cut at the span's end");
    assert!(
        red(None).is_some_and(|red| red < 250),
        "uncut, the ring shows on row 8: {:?}",
        red(None)
    );
    Ok(())
}

/// A header's bottom line below scale 1 is a pen line on its middle, not
/// cut to its own pixel (K404: a `QTreeView` header's bottom line on
/// floor(s × 189.5), 94 at 0.5, alpha about s): a black line 1 wide on the
/// last row of a white section from 160 to 190, square and with its top
/// corners rounded as the first section's are, holds the line at alpha s
/// on that row alone at 0.9 to 0.5, and K167's cut only where the painter
/// states the frame its own column.
#[test]
fn a_headers_bottom_line_below_a_pixel_lies_on_its_middle() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0xffffff));
    part.stroke = Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide {
            width: 1.0,
            paint: Paint::Solid(rgb(0x000000)),
        },
        StrokeSide::default(),
        StrokeAlign::Inside,
    );
    part.stated = PartStated::FILL | PartStated::STROKE;
    let section = Rectangle::new(Point::new(20.0, 160.0), Size::new(140.0, 30.0));
    let mut misses = Vec::new();
    let top = Corners {
        radius: native_theme::CornerRadius::PerCorner {
            top_left: 3.0,
            top_right: 3.0,
            bottom_right: 0.0,
            bottom_left: 0.0,
        },
        ..Corners::NONE
    };
    for corners in [Corners::NONE, top] {
        part.corners = corners;
        part.stated |= PartStated::CORNERS;
        let look = Look::of(&part, "test", None)?;
        for scale in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 0.5] {
            let (rgba, wide) = part_shot(&look, section, Some(section), scale, 0xeff0f1);
            let line = (189.5 * f64::from(scale)).floor() as usize;
            let column = (90.0 * scale) as usize;
            let red = |row: usize| rgba.get((row * wide + column) * 4).copied();
            // Under the line, the white fill by the part of the row it
            // covers (it ends at 190), the ground on the rest.
            let filled = (190.0 * scale - line as f32).clamp(0.0, 1.0);
            let want = (1.0 - scale) * (255.0 * filled + 239.0 * (1.0 - filled));
            if red(line).is_none_or(|red| (f32::from(red) - want).abs() > 1.5) {
                misses.push(format!(
                    "{corners:?} at {scale}: row {line} {:?}",
                    red(line)
                ));
            }
            if red(line - 1) != Some(255) {
                misses.push(format!(
                    "{corners:?} at {scale}: row above {:?}",
                    red(line - 1)
                ));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    part.corners = Corners::NONE;
    let look = Look::of(&part, "test", None)?;
    let (rgba, wide) =
        crate::scale::with_frame_column(|| part_shot(&look, section, Some(section), 0.5, 0xeff0f1));
    let column = 45;
    assert_eq!(
        rgba.get((94 * wide + column) * 4).copied(),
        Some(0xff),
        "K167's cut: row 189 has no physical pixel at 0.5, the fill alone on 94"
    );
    Ok(())
}

/// A scroll bar's thumb below scale 1 (K172, P21c): K344's pen #212828 at
/// alpha 0.2 (dark #faf8fa) on the thumb's edge, the fill to the line's
/// centre (`Center`), the thumb from 7 to 15: each pixel within 3 steps of
/// KDE's at 0.9 to 0.5, light and dark, left and right, the pen 1 wide and
/// as kde-breeze states it, 1.001 (Breeze's frame pen, probe G7, K448).
#[test]
fn a_scroll_bar_thumb_below_a_pixel_is_qts_antialiased_pen() -> Mapped<()> {
    let thumb = Rectangle::new(Point::new(7.0, 0.0), Size::new(8.0, 40.0));
    let edge = |name, line, ground, fill, read: Read| FrameEdge {
        name,
        line,
        ground,
        fill: Some(fill),
        bounds: thumb,
        across: 20.0,
        upright: true,
        whole: false,
        alpha: 0.2,
        align: StrokeAlign::Center,
        read,
    };
    const LIGHT: u32 = 0xeff0f1;
    const DARK: u32 = 0x202326;
    let edges = [
        edge(
            "K172, left",
            0x212828,
            LIGHT,
            0xcbcdcd,
            &[
                (
                    0.9,
                    &[(5, LIGHT), (6, 0xcccdce), (7, 0xc4c6c6), (8, 0xcbcdcd)],
                ),
                (
                    0.8,
                    &[(4, LIGHT), (5, 0xdfe0e1), (6, 0xbec0c0), (7, 0xcbcdcd)],
                ),
                (0.75, &[(4, LIGHT), (5, 0xc9cbcb), (6, 0xc8caca)]),
                (
                    0.7,
                    &[(3, LIGHT), (4, 0xe8e9e9), (5, 0xc2c2c3), (6, 0xcbcdcd)],
                ),
                (0.6, &[(3, LIGHT), (4, 0xc7caca), (5, 0xcbcdcd)]),
                (0.5, &[(2, LIGHT), (3, 0xd8d9da), (4, 0xc7c9c9)]),
            ],
        ),
        edge(
            "K172, right",
            0x212828,
            LIGHT,
            0xcbcdcd,
            &[
                (
                    0.9,
                    &[(11, 0xcbcdcd), (12, 0xbdbfbf), (13, 0xdadcdc), (14, LIGHT)],
                ),
                (
                    0.8,
                    &[(10, 0xcbcdcd), (11, 0xbfc1c1), (12, 0xecedee), (13, LIGHT)],
                ),
                (
                    0.75,
                    &[(9, 0xcbcdcd), (10, 0xbfc1c1), (11, 0xe4e5e6), (12, LIGHT)],
                ),
                (0.7, &[(9, 0xc3c5c5), (10, 0xd8d9da), (11, LIGHT)]),
                (0.6, &[(7, 0xcbcdcd), (8, 0xc3c7c7), (9, 0xeaebec)]),
                (0.5, &[(6, 0xc6c8c8), (7, 0xd8d9da), (8, LIGHT)]),
            ],
        ),
        edge(
            "K172 dark, left",
            0xfaf8fa,
            DARK,
            0x46494b,
            &[
                (
                    0.9,
                    &[(5, DARK), (6, 0x46484b), (7, 0x4e5153), (8, 0x46494b)],
                ),
                (
                    0.8,
                    &[(4, DARK), (5, 0x313437), (6, 0x555759), (7, 0x46494b)],
                ),
                (0.75, &[(4, DARK), (5, 0x494c4e), (6, 0x4a4d4f)]),
                (
                    0.7,
                    &[(3, DARK), (4, 0x282b2e), (5, 0x515354), (6, 0x46494b)],
                ),
                (0.6, &[(3, DARK), (4, 0x4b4e50), (5, 0x46494b)]),
                (0.5, &[(2, DARK), (3, 0x3a3c3e), (4, 0x4a4d4f)]),
            ],
        ),
        edge(
            "K172 dark, right",
            0xfaf8fa,
            DARK,
            0x46494b,
            &[
                (
                    0.9,
                    &[(11, 0x46494b), (12, 0x545759), (13, 0x37393d), (14, DARK)],
                ),
                (
                    0.8,
                    &[(10, 0x46494b), (11, 0x535657), (12, 0x232629), (13, DARK)],
                ),
                (
                    0.75,
                    &[(9, 0x46494b), (10, 0x535658), (11, 0x2c2f32), (12, DARK)],
                ),
                (0.7, &[(9, 0x4e5153), (10, 0x393b3e), (11, DARK)]),
                (0.6, &[(7, 0x46494b), (8, 0x4c5052), (9, 0x24272a)]),
                (0.5, &[(6, 0x4a4d4f), (7, 0x393b3d), (8, DARK)]),
            ],
        ),
    ];
    for width in [1.0, 1.001] {
        let misses = frame_misses(&edges, |edge| edge_part(edge, width))?;
        assert!(misses.is_empty(), "{width}: {misses:#?}");
    }
    Ok(())
}

/// Below scale 1 a frame's pen and fill are cut to the device span of the
/// widget the painter states (rule CHILD; the third amendment, item 3):
/// an editable combo box's frame, 1 wide on its edge over a white fill, 34
/// high at y 12 at 0.9 and 35 high at y 4 at 0.6 paints the rows K254's
/// readings give, s × y + 0.2 to s × y + 29.2 and s × y − 0.4 to
/// s × y + 19.6 (`out_p21f_combo_table.txt`), and nothing on the row
/// before or after them; a hovered table cell's pen (K217, K449: 1 wide on
/// its edge, #3daee9 at alpha 0.8 over #c4e6f8, under the cell's own clip
/// on whole device pixels) is Qt's 1 px pen on the edge cut to the cell,
/// no widget stated: on an edge on a whole device pixel #9bd5f3 at 0.75 and
/// #a9dbf5 at 0.5, nothing before it, and on a top on device 22.5 at 0.75
/// no pen and no fill on row 22, the fill alone on row 23.
#[test]
fn a_pen_below_a_pixel_is_cut_to_its_widgets_span() -> Mapped<()> {
    const WINDOW: u32 = 0xeff0f1;
    const WHITE: u32 = 0xffffff;
    let combo = |name, bounds, read: Read| FrameEdge {
        name,
        line: 0xc6c8c9,
        ground: WINDOW,
        fill: Some(WHITE),
        bounds,
        across: 60.0,
        upright: false,
        whole: true,
        alpha: 1.0,
        align: StrokeAlign::Inside,
        read,
    };
    let edges = [
        combo(
            "K254, 34 high at 12",
            Rectangle::new(Point::new(20.0, 12.0), Size::new(100.0, 34.0)),
            &[(0.9, &[(10, WINDOW), (41, WINDOW)])],
        ),
        combo(
            "K254, 35 high at 4",
            Rectangle::new(Point::new(20.0, 4.0), Size::new(100.0, 35.0)),
            &[(0.6, &[(1, WINDOW), (23, WINDOW)])],
        ),
    ];
    let misses = frame_misses(&edges, |edge| edge_part(edge, 1.0))?;
    assert!(misses.is_empty(), "{misses:#?}");
    // The rows the frame paints: each unlike the window's colour.
    for (bounds, scale, rows) in [
        (
            Rectangle::new(Point::new(20.0, 12.0), Size::new(100.0, 34.0)),
            0.9_f32,
            (11_usize, 40_usize),
        ),
        (
            Rectangle::new(Point::new(20.0, 4.0), Size::new(100.0, 35.0)),
            0.6,
            (2, 22),
        ),
    ] {
        let mut part = PartStyle::default();
        part.stroke = Stroke::uniform_aligned(1.0, rgb(0xc6c8c9), StrokeAlign::Inside);
        part.fill = Paint::Solid(rgb(WHITE));
        part.stated = PartStated::STROKE | PartStated::FILL;
        let look = Look::of(&part, "test", None)?;
        let canvas = Size::new(440.0, 400.0);
        let mut renderer = renderer();
        renderer.reset(Rectangle::with_size(canvas));
        crate::scale::with_qt_scale(Some(scale), || {
            crate::scale::with_widget(bounds, || paint_part(&mut renderer, bounds, &look));
        });
        let wide = (canvas.width * scale).round() as usize;
        let physical = Size::new(wide as u32, (canvas.height * scale).round() as u32);
        let rgba = renderer.screenshot(physical, scale, Color::from_rgb8(0xef, 0xf0, 0xf1));
        let column = (60.0 * scale) as usize;
        let painted: Vec<usize> = (0..60)
            .filter(|row| {
                let start = (row * wide + column) * 4;
                rgba.get(start..start + 3) != Some(&[0xef, 0xf0, 0xf1][..])
            })
            .collect();
        assert_eq!(painted, (rows.0..=rows.1).collect::<Vec<_>>(), "at {scale}");
    }
    // The cell's own clip (K449) cuts it, no widget stated.
    let cell = Rectangle::new(Point::new(8.0, 30.0), Size::new(100.0, 30.0));
    let hovered = |name, across, upright, read: Read| FrameEdge {
        name,
        line: 0x3daee9,
        ground: WHITE,
        fill: Some(0xc4e6f8),
        bounds: cell,
        across,
        upright,
        whole: false,
        alpha: 0.8,
        align: StrokeAlign::Inside,
        read,
    };
    let edges = [
        hovered(
            "K217, left",
            45.0,
            true,
            &[
                (0.75, &[(5, WHITE), (6, 0x9bd5f3)]),
                (0.5, &[(3, WHITE), (4, 0xa9dbf5)]),
            ],
        ),
        hovered(
            "K217, top",
            50.0,
            false,
            &[(0.75, &[(22, WHITE), (23, 0xc4e6f8)])],
        ),
    ];
    let misses = frame_misses(&edges, |edge| clipped(edge_part_at(edge, 1.0, Some(0.0))))?;
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// `part` with its fill and stroke cut to its box on whole device pixels
/// (`PartClip::DevicePixelBox`), as kde-breeze's table cell states it
/// (K217, K449).
fn clipped(mut part: PartStyle) -> PartStyle {
    part.clip = Some(native_theme::PartClip::DevicePixelBox);
    part.stated |= PartStated::CLIP;
    part
}

/// Per scale, the device pixels across a [`FrameEdge`] and KDE's colours.
type Read = &'static [(f32, &'static [(u32, u32)])];

/// The part of `edge`: its line `width` wide in its colour at its alpha,
/// aligned as it says, over its fill if it has one.
fn edge_part(edge: &FrameEdge, width: f32) -> PartStyle {
    edge_part_at(edge, width, None)
}

/// The pen kde-breeze records for P21c's frame `edge` (probe FP,
/// design-pen-inset.md §4.2): the list's frame (D42) and its focus frame
/// (K162), `list.container`'s pen 1 with its centre 0.5005 inside the edge;
/// the tool button's hovered frame (K266) and the calendar's button (K328),
/// `toolbar.button`'s and `button.body`'s 1.001 at 0.5015.
fn recorded_pen(edge: &FrameEdge) -> (f32, Option<f32>) {
    if edge.name.starts_with("K266") || edge.name.starts_with("K328") {
        (FRAME_PEN, Some(0.5015))
    } else {
        (1.0, Some(0.5005))
    }
}

/// [`edge_part`] at the pen kde-breeze records for it ([`recorded_pen`]).
fn recorded_part(edge: &FrameEdge) -> PartStyle {
    let (width, inset) = recorded_pen(edge);
    edge_part_at(edge, width, inset)
}

/// [`edge_part`] with its line's centre `inset` inside the edge, where
/// given (`PartStyle::stroke_inset`).
fn edge_part_at(edge: &FrameEdge, width: f32, inset: Option<f32>) -> PartStyle {
    let line = rgb(edge.line);
    let line = ModelColor::new(line.r, line.g, line.b, edge.alpha);
    let mut part = PartStyle::default();
    part.stroke = Stroke::uniform_aligned(width, line, edge.align);
    part.stated = PartStated::STROKE;
    if let Some(inset) = inset {
        part.stroke_inset = Some(inset);
        part.stated |= PartStated::STROKE_INSET;
    }
    if let Some(fill) = edge.fill {
        part.fill = Paint::Solid(rgb(fill));
        part.stated |= PartStated::FILL;
    }
    part
}

/// How many steps a channel a pixel of `edge` may be off KDE's at any of
/// its scales: each edge's worst as Qt's pen and brush lay it (core's
/// `qt_pen_path` and `qt_fill_path`), no edge worse than under model T's
/// band (worst T, read on the same edges with T's band laid as cells: K162
/// dark left 4, K266 top 3, K328 left 3). P21c's frames drawn at the pens
/// kde-breeze records for them ([`recorded_pen`]) are each within 1 step,
/// K266's bottom and K328's right too, which a 1 px line half a pixel in
/// misses by 3; but the dark list frame's left at 0.8, 2 in the green on
/// the pixel the brush covers in part, a translucent cell iced's renderer
/// blends over a ground the painter does not know (the ruling on probe
/// G1's pen, section 5, what stays). The figures of K167 and K172 are
/// those of their own lines.
fn frame_steps(edge: &FrameEdge, _scale: f32) -> u8 {
    match edge.name {
        "D42 dark, left" | "K167 dark" | "K172, left" | "K172, right" | "K172 dark, left"
        | "K172 dark, right" => 2,
        _ => 1,
    }
}

/// Each pixel of `edges` iced draws further from KDE's than
/// [`frame_steps`] allows, the part's stroke set by `stroke`, each edge's
/// part the widget its painter states ([`crate::scale::with_widget`]).
fn frame_misses(
    edges: &[FrameEdge],
    part: impl Fn(&FrameEdge) -> PartStyle,
) -> Mapped<Vec<String>> {
    let mut misses = Vec::new();
    for edge in edges {
        let look = Look::of(&part(edge), "test", None)?;
        for (scale, pixels) in edge.read {
            let scale = *scale;
            let widget = edge.whole.then_some(edge.bounds);
            let (rgba, wide) = part_shot(&look, edge.bounds, widget, scale, edge.ground);
            let across = (edge.across * scale).floor() as usize;
            for (at, want) in *pixels {
                let (x, y) = if edge.upright {
                    (*at as usize, across)
                } else {
                    (across, *at as usize)
                };
                let start = (y * wide + x) * 4;
                let got = rgba.get(start..start + 3).unwrap_or_default();
                let want = &want.to_be_bytes()[1..];
                let off = got
                    .iter()
                    .zip(want)
                    .map(|(got, want)| got.abs_diff(*want))
                    .max();
                if got.len() != 3 || off.is_none_or(|off| off > frame_steps(edge, scale)) {
                    misses.push(format!(
                        "{} at {scale}, pixel {at}: {got:02x?}, KDE {want:02x?}, {off:?} steps",
                        edge.name
                    ));
                }
            }
        }
    }
    Ok(misses)
}

/// The RGBA pixels of `look` painted on `bounds` at `scale` over `ground`
/// under Qt's raster rule, as kde-breeze states it, in the `widget` its
/// painter states if any, and how many pixels wide a row of them is.
fn part_shot(
    look: &Look,
    bounds: Rectangle,
    widget: Option<Rectangle>,
    scale: f32,
    ground: u32,
) -> (Vec<u8>, usize) {
    part_shot_by(look, bounds, widget, scale, ground, paint_part)
}

/// [`part_shot`] with the part painted by `paint`.
fn part_shot_by(
    look: &Look,
    bounds: Rectangle,
    widget: Option<Rectangle>,
    scale: f32,
    ground: u32,
    paint: fn(&mut iced::Renderer, Rectangle, &Look),
) -> (Vec<u8>, usize) {
    // iced_tiny_skia 0.14.1's `screenshot` draws its physical size times
    // the scale again: below 1 only that much of the canvas is drawn, here
    // 440 by 400 times the scale.
    let canvas = Size::new(440.0 / scale, 400.0 / scale);
    let mut renderer = renderer();
    renderer.reset(Rectangle::with_size(canvas));
    crate::scale::with_qt_scale(Some(scale), || match widget {
        Some(widget) => crate::scale::with_widget(widget, || {
            paint(&mut renderer, bounds, look);
        }),
        None => paint(&mut renderer, bounds, look),
    });
    let wide = (canvas.width * scale).round() as usize;
    let [_, r, g, b] = ground.to_be_bytes();
    let physical = Size::new(wide as u32, (canvas.height * scale).round() as u32);
    let rgba = renderer.screenshot(physical, scale, Color::from_rgb8(r, g, b));
    (rgba, wide)
}

/// One of probe P22's Qt drawings (`tests/fixtures/p22`, from the trial's
/// `out_p22_q_<shape>_x<scale>.txt`, each row's runs of one colour written
/// `count*rrggbb`): its width, its height and its pixels, row by row.
fn p22_drawing(text: &str) -> Option<(usize, usize, Vec<[u8; 3]>)> {
    let mut lines = text.lines();
    let mut size = lines.next()?.split(' ').map(str::parse::<usize>);
    let (wide, high) = (size.next()?.ok()?, size.next()?.ok()?);
    let mut pixels = Vec::with_capacity(wide.saturating_mul(high));
    for line in lines.take(high) {
        for run in line.split(' ') {
            let (count, hex) = match run.split_once('*') {
                Some((count, hex)) => (count.parse::<usize>().ok()?, hex),
                None => (1, run),
            };
            let rgb = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
            pixels.extend(std::iter::repeat_n([rgb[1], rgb[2], rgb[3]], count));
        }
    }
    (pixels.len() == wide.saturating_mul(high)).then_some((wide, high, pixels))
}

/// Probe P22 at scale 1 and above (kde-more.md K215's button; the hovered
/// Primary): the box O at 4, 4, 82 × 30 over the window's #eff0f1, the
/// Primary a fill #3daee9 with corners of 5, the button a fill #fcfcfc
/// under a pen #3daee9 1.001 wide on the pen's centre line, both as Qt's
/// raster engine lays them ([`qt_part`]), at 1, 1.1, 1.25, 1.5, 1.75 and 2:
/// on the straight sides each pixel within 1 step of Qt's own drawing, in
/// the corners (each pixel within 6 logical pixels of two of O's sides)
/// within 2 (the trial's area model is 13 to 29 off there, iced's quad 19
/// to 42; `out_p22_table.txt`). The button's corners were 5 and 6 off from
/// 1.5 while core was handed the physical path, which it flattens at the
/// scale of 1; core on P22's logical path gives Qt's every pixel.
#[test]
fn p22s_shapes_are_qts_at_one_and_above() -> Mapped<()> {
    const WINDOW: u32 = 0xeff0f1;
    let fixtures: [(&str, f32, &str, u8); 12] = [
        (
            "primary",
            1.0,
            include_str!("../../tests/fixtures/p22/primary_x1.txt"),
            2,
        ),
        (
            "primary",
            1.1,
            include_str!("../../tests/fixtures/p22/primary_x1.1.txt"),
            2,
        ),
        (
            "primary",
            1.25,
            include_str!("../../tests/fixtures/p22/primary_x1.25.txt"),
            2,
        ),
        (
            "primary",
            1.5,
            include_str!("../../tests/fixtures/p22/primary_x1.5.txt"),
            2,
        ),
        (
            "primary",
            1.75,
            include_str!("../../tests/fixtures/p22/primary_x1.75.txt"),
            2,
        ),
        (
            "primary",
            2.0,
            include_str!("../../tests/fixtures/p22/primary_x2.txt"),
            2,
        ),
        (
            "button",
            1.0,
            include_str!("../../tests/fixtures/p22/button_x1.txt"),
            2,
        ),
        (
            "button",
            1.1,
            include_str!("../../tests/fixtures/p22/button_x1.1.txt"),
            2,
        ),
        (
            "button",
            1.25,
            include_str!("../../tests/fixtures/p22/button_x1.25.txt"),
            2,
        ),
        (
            "button",
            1.5,
            include_str!("../../tests/fixtures/p22/button_x1.5.txt"),
            2,
        ),
        (
            "button",
            1.75,
            include_str!("../../tests/fixtures/p22/button_x1.75.txt"),
            2,
        ),
        (
            "button",
            2.0,
            include_str!("../../tests/fixtures/p22/button_x2.txt"),
            2,
        ),
    ];
    let o = Rectangle::new(Point::new(4.0, 4.0), Size::new(82.0, 30.0));
    let mut misses = Vec::new();
    for (shape, scale, text, in_corners) in fixtures {
        let mut part = PartStyle::default();
        part.corners = Corners::uniform(5.0);
        part.stated = PartStated::FILL | PartStated::CORNERS;
        if shape == "primary" {
            part.fill = Paint::Solid(rgb(0x3daee9));
        } else {
            part.fill = Paint::Solid(rgb(0xfcfcfc));
            part.stroke = Stroke::uniform_aligned(1.001, rgb(0x3daee9), StrokeAlign::Center);
            part.stated |= PartStated::STROKE;
        }
        let look = Look::of(&part, "test", None)?;
        let (rgba, wide) = part_shot(&look, o, None, scale, WINDOW);
        let Some((qt_wide, qt_high, qt)) = p22_drawing(text) else {
            misses.push(format!("{shape} at {scale}: the fixture does not read"));
            continue;
        };
        let s = f64::from(scale);
        let near = |at: usize, from: f32, to: f32| {
            let at = (at as f64 + 0.5) / s;
            at - f64::from(from) < 6.0 || f64::from(to) - at < 6.0
        };
        let (mut sides, mut corners) = (0_u8, 0_u8);
        for y in 0..qt_high {
            for x in 0..qt_wide {
                let start = (y * wide + x) * 4;
                let got = rgba.get(start..start + 3).unwrap_or_default();
                let want = qt.get(y * qt_wide + x).copied().unwrap_or_default();
                let off = got.iter().zip(want).map(|(g, w)| g.abs_diff(w)).max();
                let off = off.unwrap_or(u8::MAX);
                let corner = near(x, o.x, o.x + o.width) && near(y, o.y, o.y + o.height);
                let worst = if corner { &mut corners } else { &mut sides };
                *worst = (*worst).max(off);
            }
        }
        if sides > 1 || corners > in_corners {
            misses.push(format!(
                "{shape} at {scale}: sides {sides} steps, corners {corners}"
            ));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A square part's brush is laid by Qt's rectangle route, as `drawRect`,
/// `fillRect` and `drawRoundedRect` with a radius of 0 lay it, not a path's
/// ([`native_theme::qt_fill_rect`]): its corner pixel, half covered each
/// way, at 63 of 255 where a path's fill gives 64 (drawn where its sides
/// lie, [`paint_part_at`], at a stated scale of 1, black over white).
#[test]
fn a_square_parts_brush_takes_qts_rectangle_route() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0x000000));
    part.stated = PartStated::FILL;
    let look = Look::of(&part, "test", None)?;
    let square = Rectangle::new(Point::new(4.5, 4.5), Size::new(10.0, 10.0));
    let (rgba, wide) = part_shot_by(&look, square, None, 1.0, 0xffffff, paint_part_at);
    let laid = |coverage: u8| {
        native_theme::qt_raster_source8(rgb(0x000000), 1.0)
            .and_then(|source| native_theme::qt_raster_composite([255; 3], source, &[coverage]))
    };
    let start = (4 * wide + 4) * 4;
    let corner = rgba.get(start..start + 3).unwrap_or_default();
    assert_ne!(laid(63), laid(64));
    assert_eq!(laid(63).as_ref().map(<[u8; 3]>::as_slice), Some(corner));
    Ok(())
}

/// A part narrower than its pen's path below scale 1 (0.8 wide under a
/// 1 px line, at 0.75), which Qt's pen is not laid on, is drawn as any part
/// is: its column is not the ground's, and a row below it is. Drawn where
/// its sides lie ([`paint_part_at`], a part that grows or shrinks), as
/// [`paint_part`] would put its right side on a whole device pixel first,
/// 1.333 wide, which the pen's path fits.
#[test]
fn below_one_a_part_narrower_than_its_pen_is_still_drawn() -> Mapped<()> {
    const WHITE: u32 = 0xffffff;
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0x3daee9));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0x232629), StrokeAlign::Inside);
    part.stated = PartStated::FILL | PartStated::STROKE;
    let look = Look::of(&part, "test", None)?;
    let bounds = Rectangle::new(Point::new(8.0, 8.0), Size::new(0.8, 20.0));
    let (rgba, wide) = part_shot_by(&look, bounds, Some(bounds), 0.75, WHITE, paint_part_at);
    let at = |x: usize, y: usize| rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3);
    assert_eq!(at(6, 30), Some(&[0xff; 3][..]), "below the part");
    let drawn = (10..20).any(|y| at(6, y).is_some_and(|px| px != [0xff; 3]));
    assert!(drawn, "nothing drawn in column 6");
    Ok(())
}

/// K217's hovered cell's pen below scale 1 (probe G8, K449): Qt's 1 px
/// pen at alpha 0.8 on the cell's edge, T cut to the cell's device span
/// r(a)..r(b) − 1 by the cell's own clip (`PartClip::DevicePixelBox`), no
/// widget stated. Over white, without the fill, the inner pixel of an
/// edge on a whole device pixel holds the pen at alpha 0.36, 0.32, 0.30,
/// 0.28, 0.24, 0.20 at 0.9 to 0.5; at 0.75 a right edge on device x.5 at
/// 0.6, a left edge on x.25 at 0.45, and one on x.5 nothing (its pixel
/// lies outside the span): each within 2 steps.
#[test]
fn a_hovered_cells_pen_below_a_pixel_is_t_cut_to_the_cell() -> Mapped<()> {
    const WHITE: u32 = 0xffffff;
    let mut part = PartStyle::default();
    let pen = rgb(0x3daee9);
    part.stroke = Stroke::uniform_aligned(
        1.0,
        ModelColor::new(pen.r, pen.g, pen.b, 0.8),
        StrokeAlign::Inside,
    );
    part.stroke_inset = Some(0.0);
    part.stated = PartStated::STROKE | PartStated::STROKE_INSET;
    let look = Look::of(&clipped(part), "test", None)?;
    // The red channel over white of the pen at `alpha`.
    let red = |alpha: f32| 255.0 - (255.0 - 61.0) * alpha;
    let mut misses = Vec::new();
    let mut check = |cell: Rectangle, scale: f32, column: usize, alpha: f32| {
        let (rgba, wide) = part_shot(&look, cell, None, scale, WHITE);
        let row = ((cell.y + cell.height / 2.0) * scale) as usize;
        let got = rgba.get((row * wide + column) * 4).copied().map(f32::from);
        if got.is_none_or(|got| (got - red(alpha)).abs() > 2.0) {
            misses.push(format!(
                "{cell:?} at {scale}, column {column}: red {got:?}, alpha {alpha} gives {}",
                red(alpha)
            ));
        }
    };
    let cell = Rectangle::new(Point::new(20.0, 20.0), Size::new(100.0, 30.0));
    for (scale, alpha) in [
        (0.9_f32, 0.36_f32),
        (0.8, 0.32),
        (0.75, 0.30),
        (0.7, 0.28),
        (0.6, 0.24),
        (0.5, 0.20),
    ] {
        let (left, right) = ((20.0 * scale) as usize, (120.0 * scale) as usize);
        check(cell, scale, left, alpha);
        check(cell, scale, right - 1, alpha);
        check(cell, scale, left - 1, 0.0);
        check(cell, scale, right, 0.0);
    }
    let half_right = Rectangle::new(Point::new(20.0, 20.0), Size::new(102.0, 30.0));
    check(half_right, 0.75, 91, 0.6);
    let quarter_left = Rectangle::new(Point::new(3.0, 20.0), Size::new(100.0, 30.0));
    check(quarter_left, 0.75, 2, 0.45);
    let half_left = Rectangle::new(Point::new(2.0, 20.0), Size::new(100.0, 30.0));
    check(half_left, 0.75, 1, 0.0);
    check(half_left, 0.75, 2, 0.0);
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A line narrower than a device pixel is drawn one device pixel wide, its
/// alpha times its share of that pixel (design run 13), the fill ending by
/// the width stated: down the middle of the top side, each device pixel's
/// cell is the band's alpha by the part of the pixel the band covers, over
/// the fill by the part the fill covers. Under Qt's raster rule, as
/// kde-breeze states it.
#[test]
fn a_line_narrower_than_a_pixel_is_one_pixel_at_its_share() {
    let line = ModelColor::new(0.2, 0.3, 0.4, 0.8);
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::WHITE);
    part.stroke = Stroke::uniform_aligned(0.5, line, StrokeAlign::Center);
    part.stated = PartStated::FILL | PartStated::STROKE;
    let overlap = |j: f64, from: f64, to: f64| ((j + 1.0).min(to) - j.max(from)).max(0.0);
    for (scale, share) in [(1.0_f32, 0.5), (1.25, 0.625), (2.0, 1.0)] {
        let s = f64::from(scale);
        let quads = quads_ruled(&part, Some(scale), Some(RasterRule::QtRaster));
        let (top, x) = (10.0 * s, (60.0 * s).floor() + 0.5);
        for j in [
            top.floor() - 1.0,
            top.floor(),
            top.floor() + 1.0,
            top.floor() + 2.0,
        ] {
            let band = 0.8 * share * overlap(j, top, top + 1.0);
            let filled = overlap(j, top + 0.25 * s, f64::INFINITY);
            let want = band + filled * (1.0 - band);
            let held = |(quad, _): &&(Quad, Background)| {
                let b = quad.bounds;
                let (x0, y0) = (f64::from(b.x) * s, f64::from(b.y) * s);
                let (x1, y1) = (x0 + f64::from(b.width) * s, y0 + f64::from(b.height) * s);
                x0 <= x && x < x1 && y0 <= j + 0.5 && j + 0.5 < y1
            };
            let cells: Vec<_> = quads.iter().filter(held).collect();
            let got = match cells.as_slice() {
                [] => 0.0,
                [(_, Background::Color(color))] => f64::from(color.a),
                _ => f64::NAN,
            };
            assert!(
                (got - want).abs() <= 1.0 / 255.0,
                "at {scale}, row {j}: {got}, not {want} ({cells:?})"
            );
        }
    }
}

/// A theme that states no raster rule (adwaita, every preset but
/// kde-breeze) gets iced's own pixels at 0.75: a part's fill and its line 1
/// wide are quads, the line's border 1 device pixel wide at its own alpha,
/// and nothing is laid by Qt's raster engine or its thin pen; the same part
/// under kde-breeze's rule is laid by Qt's pen (K388, K389). A tree wrapped
/// by [`window_scale`], which states no rule, draws no Qt pixel at 0.75, 1
/// and 2 either.
#[test]
fn a_theme_with_no_raster_rule_gets_iceds_own_pixels() {
    let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    assert_eq!(r.layout.raster_rule, None);
    let kde = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
        .resolve(&native_theme::ThemeContext::light());
    assert_eq!(kde.layout.raster_rule, Some(RasterRule::QtRaster));
    let line = ModelColor::new(0.2, 0.3, 0.4, 0.8);
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::WHITE);
    part.stroke = Stroke::uniform_aligned(1.0, line, StrokeAlign::Inside);
    part.stated = PartStated::FILL | PartStated::STROKE;
    let mut quads = Vec::new();
    let laid = passes_laid(|| quads = quads_ruled(&part, Some(0.75), r.layout.raster_rule));
    assert!(laid.is_empty(), "{laid:?}");
    let borders: Vec<_> = quads
        .iter()
        .filter(|(quad, _)| quad.border.width > 0.0)
        .map(|(quad, _)| (quad.border.width, quad.border.color.a))
        .collect();
    assert_eq!(borders, vec![(1.0 / 0.75, 0.8)], "{quads:?}");
    let ruled = passes_laid(|| {
        let _ = quads_ruled(&part, Some(0.75), kde.layout.raster_rule);
    });
    assert!(
        ruled
            .iter()
            .any(|pass| matches!(pass.qt, Some(shadow::Qt::Pen { .. }))),
        "{ruled:?}"
    );
    for scale in [0.75_f32, 1.0, 2.0] {
        let laid = passes_laid(|| {
            let _ = quads_of(&part, Some(scale));
        });
        assert!(laid.is_empty(), "window_scale at {scale}: {laid:?}");
    }
    assert_eq!(thin_pen(1.0, 26.0, 0.75), None);
    let qt = crate::scale::with_raster(kde.layout.raster_rule, || thin_pen(1.0, 26.0, 0.75));
    assert_eq!(qt, Some((19.0, 0.75)), "K164's line at 0.75");
}

/// A look faded as one over a backdrop shows, at every alignment of its
/// line, each pixel of the look at full strength mixed towards the
/// backdrop by the opacity (S §2.3's whole-widget fade).
#[test]
fn a_look_fades_as_one_at_every_alignment() -> Mapped<()> {
    let size = Size::new(20.0, 20.0);
    let bounds = Rectangle::new(Point::new(4.0, 4.0), Size::new(12.0, 12.0));
    let mut renderer = renderer();
    let opacity = 0.5;
    for align in [
        StrokeAlign::Inside,
        StrokeAlign::Center,
        StrokeAlign::Outside,
    ] {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(ModelColor::new(0.2, 0.4, 0.8, 0.7));
        part.stroke = Stroke::uniform_aligned(2.0, ModelColor::new(0.9, 0.1, 0.1, 0.4), align);
        part.stated = PartStated::FILL | PartStated::STROKE;
        let look = Look::of(&part, "test", None)?;
        let mut row = |look: &Look| {
            renderer.reset(Rectangle::with_size(size));
            paint_part(&mut renderer, bounds, look);
            let rgba = renderer.screenshot(Size::new(20, 20), 1.0, Color::WHITE);
            rgba.get(10 * 20 * 4..11 * 20 * 4).map(<[u8]>::to_vec)
        };
        let whole = row(&look);
        let faded = row(&look.faded_over(Color::WHITE, opacity));
        for (i, (whole, faded)) in whole
            .iter()
            .flatten()
            .zip(faded.iter().flatten())
            .enumerate()
        {
            let want = 255.0 + (f32::from(*whole) - 255.0) * opacity;
            let off = (f32::from(*faded) - want).abs();
            assert!(off <= 2.0, "{align:?}, byte {i}: {faded}, not {want}");
        }
        assert!(whole.is_some_and(|row| row.iter().any(|v| *v < 200)));
    }
    Ok(())
}

/// A line on three sides that runs round two corners, as a selected tab's,
/// drawn at half its opacity in layers ([`paint_part_layered`]) shows its
/// inside as the fill at half over the ground, the band along its open
/// side too, within a step: the line's colour does not show through it
/// (light kde-breeze's tab line and fill). At scales 1.25 and 1.5 the line
/// is 1.25 and 1.5 physical pixels wide, its inner edge across a pixel: the
/// band along the open side takes that pixel whole, so it shows the fill
/// alone too.
#[test]
fn a_line_round_its_corners_fades_with_no_line_under_the_fill() -> Mapped<()> {
    for scale in [1.0, 1.25, 1.5] {
        crate::scale::with_scale(Some(scale), || fades_with_no_line_under_the_fill(scale))?;
    }
    Ok(())
}

/// Below scale 1 a fading part a caller would draw in layers lies on the
/// device span of the widget its painter states, as its fill at rest does
/// (rule CHILD, [`crate::scale::span`]): at 0.9, 0.75, 0.6 and 0.5, a part
/// on a box whose sides lie across device pixels leaves every pixel round
/// the span as the ground was, and paints the span's first and last column
/// and row. Under Qt's raster rule it is laid as cells, in no layer.
#[test]
fn below_one_a_fading_part_in_layers_lies_on_its_span() -> Mapped<()> {
    let (line, fill) = (
        Color::from_rgb8(0xc6, 0xc8, 0xc9),
        Color::from_rgb8(0xef, 0xf0, 0xf1),
    );
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(fill.r, fill.g, fill.b, 1.0));
    part.stated = PartStated::FILL;
    let mut look = Look::of(&part, "test", None)?;
    look.radii = [5.0, 5.0, 0.0, 0.0];
    look.line = Some(Lines::Sides {
        widths: [1.0, 1.0, 0.0, 1.0],
        colors: [Some(line), Some(line), None, Some(line)],
        align: LineAlign::Inside,
    });
    // Its right and bottom sides a tenth past whole logical pixels, across
    // a device pixel the span leaves out at each scale; its top at 0.75 on
    // the half device pixel the span leaves out.
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(50.1, 30.1));
    let canvas = Rectangle::with_size(Size::new(200.0, 120.0));
    for scale in [0.9_f32, 0.75, 0.6, 0.5] {
        let mut renderer = renderer();
        renderer.reset(canvas);
        let layered = crate::scale::with_qt_scale(Some(scale), || {
            crate::scale::with_widget(bounds, || {
                crate::opacity::with_opacity(0.5, || {
                    paint_part_layered(&mut renderer, bounds, &look, canvas)
                })
            })
        });
        assert!(!layered, "{scale}: drawn in layers, not as cells");
        let (wide, high) = (
            (canvas.width * scale).round() as usize,
            (canvas.height * scale).round() as usize,
        );
        let rgba = renderer.screenshot(Size::new(wide as u32, high as u32), scale, Color::WHITE);
        let (left, right) = crate::scale::span(bounds.x, bounds.width, scale);
        let (top, bottom) = crate::scale::span(bounds.y, bounds.height, scale);
        let (xs, ys) = (left as usize..right as usize, top as usize..bottom as usize);
        // The pixels round the span, three deep.
        let (around_x, around_y) = (
            xs.start.saturating_sub(3)..xs.end + 3,
            ys.start.saturating_sub(3)..ys.end + 3,
        );
        let at = |x: usize, y: usize| {
            let i = (y * wide + x) * 4;
            rgba.get(i..i + 3).map(|p| [p[0], p[1], p[2]])
        };
        // The middle of each of the span's edges, clear of the round
        // corners.
        let (middle_x, middle_y) = ((xs.start + xs.end) / 2, (ys.start + ys.end) / 2);
        let edges = [
            (xs.start, middle_y),
            (xs.end - 1, middle_y),
            (middle_x, ys.start),
            (middle_x, ys.end - 1),
        ];
        let mut wrong = Vec::new();
        for y in around_y {
            for x in around_x.clone() {
                let inside = xs.contains(&x) && ys.contains(&y);
                let white = at(x, y) == Some([255; 3]);
                if (!inside && !white) || (edges.contains(&(x, y)) && white) {
                    wrong.push((x, y, at(x, y)));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{scale}: span {xs:?} x {ys:?}, pixels off it: {:?}",
            wrong.iter().take(8).collect::<Vec<_>>()
        );
    }
    Ok(())
}

/// Below scale 1 a part with an inner shadow, fading on the plain path,
/// lies on the device span of the widget its painter states as one at rest
/// does (rule CHILD): its fill and its line as cells, the shadow between
/// them. At 0.9, 0.75, 0.6 and 0.5, on a box whose right and bottom sides
/// lie across device pixels, every pixel round the span stays the ground
/// and the middle of each of the span's edges is painted.
#[test]
fn below_one_a_fading_part_with_an_inner_shadow_lies_on_its_span() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0xeff0f1));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0xc6c8c9), StrokeAlign::Inside);
    part.corners = Corners::uniform(3.0);
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 2.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: true,
    }]));
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | PartStated::SHADOWS;
    let look = Look::of(&part, "test", None)?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(50.1, 30.1));
    let canvas = Rectangle::with_size(Size::new(200.0, 120.0));
    for scale in [0.9_f32, 0.75, 0.6, 0.5] {
        let mut renderer = renderer();
        renderer.reset(canvas);
        crate::scale::with_qt_scale(Some(scale), || {
            crate::scale::with_widget(bounds, || {
                crate::opacity::with_opacity(0.5, || paint_part(&mut renderer, bounds, &look))
            })
        });
        let (wide, high) = (
            (canvas.width * scale).round() as usize,
            (canvas.height * scale).round() as usize,
        );
        let rgba = renderer.screenshot(Size::new(wide as u32, high as u32), scale, Color::WHITE);
        let (left, right) = crate::scale::span(bounds.x, bounds.width, scale);
        let (top, bottom) = crate::scale::span(bounds.y, bounds.height, scale);
        let (xs, ys) = (left as usize..right as usize, top as usize..bottom as usize);
        let at = |x: usize, y: usize| {
            let i = (y * wide + x) * 4;
            rgba.get(i..i + 3).map(|p| [p[0], p[1], p[2]])
        };
        let (middle_x, middle_y) = ((xs.start + xs.end) / 2, (ys.start + ys.end) / 2);
        let edges = [
            (xs.start, middle_y),
            (xs.end - 1, middle_y),
            (middle_x, ys.start),
            (middle_x, ys.end - 1),
        ];
        let mut wrong = Vec::new();
        for y in ys.start.saturating_sub(3)..ys.end + 3 {
            for x in xs.start.saturating_sub(3)..xs.end + 3 {
                let inside = xs.contains(&x) && ys.contains(&y);
                let white = at(x, y) == Some([255; 3]);
                if (!inside && !white) || (edges.contains(&(x, y)) && white) {
                    wrong.push((x, y, at(x, y)));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{scale}: span {xs:?} x {ys:?}, pixels off it: {:?}",
            wrong.iter().take(8).collect::<Vec<_>>()
        );
    }
    Ok(())
}

/// A fading part with an inner shadow is its picture at rest faded once:
/// at scales 1, 1.25 and 0.75 and at half its opacity over white, each
/// pixel is half the one at rest and half white, within 2 steps, so the
/// fill does not show under the line, nor the fill through the shadow.
#[test]
fn a_fading_part_with_an_inner_shadow_fades_as_one_picture() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0x1b4155));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0xda4453), StrokeAlign::Inside);
    part.corners = Corners::uniform(3.0);
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 2.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: true,
    }]));
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | PartStated::SHADOWS;
    let look = Look::of(&part, "test", None)?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(50.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(200.0, 120.0));
    for scale in [1.0_f32, 1.25, 0.75] {
        let shot = |opacity: f32| {
            let mut renderer = renderer();
            renderer.reset(canvas);
            crate::scale::with_qt_scale(Some(scale), || {
                crate::scale::with_widget(bounds, || {
                    crate::opacity::with_opacity(opacity, || {
                        paint_part(&mut renderer, bounds, &look);
                    });
                });
            });
            let size = Size::new(
                (canvas.width * scale).round() as u32,
                (canvas.height * scale).round() as u32,
            );
            renderer.screenshot(size, scale, Color::WHITE)
        };
        let (rest, half) = (shot(1.0), shot(0.5));
        assert_eq!(rest.len(), half.len());
        let wrong: Vec<_> = rest
            .as_chunks::<4>()
            .0
            .iter()
            .zip(half.as_chunks::<4>().0)
            .enumerate()
            // Below scale 1 the white ground ends short of the shot's edge:
            // only the pixels it covers are compared.
            .filter(|(_, (rest, _))| rest.get(3) == Some(&255))
            .filter(|(_, (rest, half))| {
                rest.iter().zip(half.iter()).take(3).any(|(rest, half)| {
                    let expected = (f32::from(*rest) + 255.0) / 2.0;
                    (f32::from(*half) - expected).abs() > 2.0
                })
            })
            .take(8)
            .collect();
        assert!(wrong.is_empty(), "{scale}: {wrong:?}");
        assert_ne!(rest, half);
    }
    Ok(())
}

/// A part with an inner shadow of 2 down and no blur, its fill, line and
/// corners as above.
fn part_with_a_sharp_inner_shadow() -> Mapped<Look> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0x1b4155));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0xda4453), StrokeAlign::Inside);
    part.corners = Corners::uniform(3.0);
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 2.0,
        blur: 0.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.5),
        inset: true,
    }]));
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | PartStated::SHADOWS;
    Look::of(&part, "test", None)
}

/// An inner shadow lies in the part's line and counts from its inner edge:
/// one 1 up and not blurred colours the row above a line 1 wide at the foot
/// (MAC-57.31, MAC-58.52: the two rows under macOS 27's table header), one 2
/// down the two rows under a line all round. Counted from the outline the
/// line would hide the first, and the second would show one row.
#[test]
fn an_inner_shadow_counts_from_inside_the_line() -> Mapped<()> {
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(40.0, 20.0));
    let canvas = Rectangle::with_size(Size::new(60.0, 40.0));
    let rows = |look: &Look, ruled: bool, rows: std::ops::Range<usize>| -> Vec<Vec<u8>> {
        let mut renderer = renderer();
        renderer.reset(canvas);
        let mut draw = || paint_part(&mut renderer, bounds, look);
        if ruled {
            crate::scale::with_qt_scale(Some(1.0), &mut draw);
        } else {
            crate::scale::with_scale(Some(1.0), &mut draw);
        }
        let rgba = renderer.screenshot(Size::new(60, 40), 1.0, Color::WHITE);
        rows.filter_map(|y| rgba.get((y * 60 + 30) * 4..(y * 60 + 30) * 4 + 3))
            .map(<[u8]>::to_vec)
            .collect()
    };
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0xf0f0f0));
    let none = StrokeSide::default();
    part.stroke = Stroke::sides(
        none.clone(),
        none.clone(),
        StrokeSide {
            width: 1.0,
            paint: Paint::Solid(rgb(0xff0000)),
        },
        none,
        StrokeAlign::Inside,
    );
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_y: -1.0,
        color: rgb(0x0000ff),
        inset: true,
        ..ShadowLayer::default()
    }]));
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
    let foot = Look::of(&part, "test", None)?;
    for ruled in [false, true] {
        assert_eq!(
            rows(&foot, ruled, 27..30),
            [[0xf0, 0xf0, 0xf0], [0, 0, 0xff], [0xff, 0, 0]],
            "{ruled}"
        );
    }
    let round = rows(&part_with_a_sharp_inner_shadow()?, true, 10..14);
    let [line, first, second, fill] = round.as_slice() else {
        panic!("four rows: {round:?}")
    };
    assert_eq!(line, &[0xda, 0x44, 0x53], "the line");
    assert_eq!(first, second, "the shadow's two rows");
    assert_eq!(fill, &[0x1b, 0x41, 0x55], "the fill alone");
    assert_ne!(first, fill, "the shadow");
    Ok(())
}

/// A part with an inner shadow over the ground its painter states
/// ([`crate::scale::with_ground`]), as a list row's highlight is: the
/// ground lies under the fill and the shadow, never over them with the
/// line, at rest and at half its opacity. At scale 1 every pixel of the box
/// clear of its round corners, the line's and the shadow's rows included,
/// is the one drawn with no ground.
#[test]
fn the_ground_lies_under_a_part_with_an_inner_shadow() -> Mapped<()> {
    let look = part_with_a_sharp_inner_shadow()?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(50.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 60.0));
    let ground = Color::from_rgb8(0x00, 0xff, 0x00);
    for opacity in [1.0_f32, 0.5] {
        let shot = |ground: Option<Color>| {
            let mut renderer = renderer();
            renderer.reset(canvas);
            crate::scale::with_qt_scale(Some(1.0), || {
                crate::scale::with_widget(bounds, || {
                    crate::scale::with_ground(ground, || {
                        crate::opacity::with_opacity(opacity, || {
                            paint_part(&mut renderer, bounds, &look);
                        });
                    });
                });
            });
            renderer.screenshot(Size::new(80, 60), 1.0, Color::WHITE)
        };
        let (bare, grounded) = (shot(None), shot(Some(ground)));
        let at = |rgba: &[u8], x: usize, y: usize| {
            let i = (y * 80 + x) * 4;
            rgba.get(i..i + 4).map(<[u8]>::to_vec)
        };
        let mut wrong = Vec::new();
        for y in 10..40 {
            for x in 13..57 {
                if at(&bare, x, y) != at(&grounded, x, y) {
                    wrong.push((x, y, at(&bare, x, y), at(&grounded, x, y)));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{opacity}: {:?}",
            wrong.iter().take(8).collect::<Vec<_>>()
        );
    }
    Ok(())
}

/// A part with an inner shadow under a scroll that moves it across device
/// pixels (1 logical px at scale 1.25) fades as one picture of the pixels
/// it shows at rest: at half its opacity each pixel is half the one at rest
/// and half white, within 2 steps, the shadow's rows included.
#[test]
fn a_scrolled_fading_part_keeps_its_shadow_where_it_rests() -> Mapped<()> {
    let look = part_with_a_sharp_inner_shadow()?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(50.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 60.0));
    let (scale, moved) = (1.25_f32, 1.0_f32);
    let shot = |opacity: f32| {
        let mut renderer = renderer();
        renderer.reset(canvas);
        crate::scale::with_qt_scale(Some(scale), || {
            crate::scale::with_widget(bounds, || {
                crate::scale::with_scrolled(moved, || {
                    renderer.with_translation(Vector::new(0.0, -moved), |renderer| {
                        crate::opacity::with_opacity(opacity, || {
                            paint_part(renderer, bounds, &look);
                        });
                    });
                });
            });
        });
        renderer.screenshot(Size::new(100, 75), scale, Color::WHITE)
    };
    let (rest, half) = (shot(1.0), shot(0.5));
    assert_eq!(rest.len(), half.len());
    let wrong: Vec<_> = rest
        .as_chunks::<4>()
        .0
        .iter()
        .zip(half.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (rest, half))| {
            rest.iter().zip(half.iter()).take(3).any(|(rest, half)| {
                let expected = (f32::from(*rest) + 255.0) / 2.0;
                (f32::from(*half) - expected).abs() > 2.0
            })
        })
        .take(8)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_ne!(rest, half);
    Ok(())
}

/// Below scale 1 a part with an inner shadow ends its fill where the plain
/// path does, at its pen's centre (K448): at 0.75 and 0.6, with an inner
/// shadow that darkens only its top (2 down, no blur), its lower half and
/// what lies round it are the part's pixels with no shadow, within 1 step
/// (its pen laid over the shadow in a pass of its own, a float blend where
/// the plain path lays it with the fill in Qt's 8-bit arithmetic).
#[test]
fn below_one_an_inner_shadow_keeps_the_fill_to_the_pens_centre() -> Mapped<()> {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(rgb(0xeff0f1));
    part.stroke = Stroke::uniform_aligned(1.0, rgb(0x3daee9), StrokeAlign::Inside);
    part.corners = Corners::uniform(3.0);
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let plain = Look::of(&part, "test", None)?;
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 2.0,
        blur: 0.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.3),
        inset: true,
    }]));
    part.stated |= PartStated::SHADOWS;
    let shaded = Look::of(&part, "test", None)?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(40.0, 24.0));
    for scale in [0.75_f32, 0.6] {
        let shot = |look: &Look| part_shot(look, bounds, Some(bounds), scale, 0xffffff);
        let ((plain, wide), (shaded, _)) = (shot(&plain), shot(&shaded));
        let (top, bottom) = crate::scale::span(bounds.y, bounds.height, scale);
        let middle = ((top + bottom) / 2.0) as usize;
        let rows = middle..bottom as usize + 2;
        let differ: Vec<_> = rows
            .flat_map(|y| (0..wide).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let i = (y * wide + x) * 4;
                let (a, b) = (plain.get(i..i + 3)?, shaded.get(i..i + 3)?);
                let off = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max()?;
                (off > 1).then_some((x, y, off))
            })
            .take(6)
            .collect();
        assert!(differ.is_empty(), "{scale}: {differ:?}");
    }
    Ok(())
}

/// The physical pixels at `scale` from logical `from` to `to`, those `to`
/// only crosses included where `cut`; a side within a thousandth of a pixel
/// of a whole one counts as on it.
///
/// See also [`drawn_by`].
fn physical_span(from: f32, to: f32, cut: bool, scale: f32) -> std::ops::Range<usize> {
    let whole = |at: f32| {
        let at = at * scale;
        if (at - at.round()).abs() < 1e-3 {
            at.round()
        } else {
            at
        }
    };
    let end = if cut {
        whole(to).ceil()
    } else {
        whole(to).floor()
    };
    whole(from).ceil() as usize..end as usize
}

/// `bounds`, logical, where the renderer draws a part's quad at `scale`
/// under no raster rule, the quad snapped as iced snaps its own: on wgpu
/// each side on the device pixel nearest it, a hair up (iced_wgpu 0.14.0
/// `src/shader/quad/solid.wgsl`, `solid_vs_main`: `round(pos + 0.001)`
/// and `round(pos + scale + 0.001)`); tiny-skia, which reads no snap, where
/// they lie.
fn drawn_by(wgpu: bool, bounds: Rectangle, scale: f32) -> Rectangle {
    if !wgpu {
        return bounds;
    }
    let side = |at: f32| (at * scale + 0.001).round() / scale;
    let (x, y) = (side(bounds.x), side(bounds.y));
    Rectangle {
        x,
        y,
        width: side(bounds.x + bounds.width) - x,
        height: side(bounds.y + bounds.height) - y,
    }
}

/// [`a_line_round_its_corners_fades_with_no_line_under_the_fill`] at
/// `scale`, stated.
fn fades_with_no_line_under_the_fill(scale: f32) -> Mapped<()> {
    let (line, fill) = (
        Color::from_rgb8(0xc6, 0xc8, 0xc9),
        Color::from_rgb8(0xef, 0xf0, 0xf1),
    );
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(fill.r, fill.g, fill.b, 1.0));
    part.stated = PartStated::FILL;
    let mut look = Look::of(&part, "test", None)?;
    look.radii = [5.0, 5.0, 0.0, 0.0];
    look.line = Some(Lines::Sides {
        widths: [1.0, 1.0, 0.0, 1.0],
        colors: [Some(line), Some(line), None, Some(line)],
        align: LineAlign::Inside,
    });
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(60.0, 30.0));
    let mut renderer = renderer();
    let canvas = Rectangle::with_size(Size::new(80.0, 48.0));
    renderer.reset(canvas);
    let layered = crate::opacity::with_opacity(0.5, || {
        paint_part_layered(&mut renderer, bounds, &look, canvas)
    });
    assert!(layered, "{scale}: not drawn in layers");
    let (x0, x1) = (bounds.x, bounds.x + bounds.width);
    let (y0, y1) = (bounds.y, bounds.y + bounds.height);
    let pixels = |from: f32, to: f32, cut: bool| physical_span(from, to, cut, scale);
    let wide = (80.0 * scale) as usize;
    let rgba = renderer.screenshot(
        Size::new(wide as u32, (48.0 * scale) as u32),
        scale,
        Color::WHITE,
    );
    let want = [fill.r, fill.g, fill.b].map(|c| 255.0 * (1.0 + c) / 2.0);
    let mut wrong = Vec::new();
    // A pixel clear of the line, down to the open side's band (the pixels
    // over logical row 39); the round corners' squares from the line's
    // inside to the end of their curve are left out but at scale 1, where
    // the pixels inside the curve next to the line are taken.
    let (xs, ys) = (
        pixels(x0 + 1.0, x1 - 1.0, false),
        pixels(y0 + 1.0, y1, false),
    );
    let (left, right, top) = (
        pixels(x0, x0 + 5.0, true),
        pixels(x1 - 5.0, x1, true),
        pixels(y0, y0 + 5.0, true),
    );
    let inside = xs.flat_map(|x| ys.clone().map(move |y| (x, y)));
    let inside =
        inside.filter(|(x, y)| !(top.contains(y) && (left.contains(x) || right.contains(x))));
    let corners: &[(usize, usize)] = if scale == 1.0 {
        &[(12, 13), (13, 12), (67, 12), (66, 13)]
    } else {
        &[]
    };
    for (x, y) in inside.chain(corners.iter().copied()) {
        let pixel = rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3);
        let off = pixel.is_none_or(|pixel| {
            pixel
                .iter()
                .zip(want)
                .any(|(got, want)| (f32::from(*got) - want).abs() > 1.0)
        });
        if off {
            wrong.push(((x, y), pixel.map(<[u8]>::to_vec)));
        }
    }
    assert!(wrong.is_empty(), "{scale}: not {want:?}: {wrong:?}");
    // The line at half over the ground, on a pixel it covers whole; tiny-skia
    // strokes a quad's border over its whole fill, which leaves it 4 steps
    // darker (222.5 for 226.5), and a step more as it is stored.
    let lined = [line.r, line.g, line.b].map(|c| 255.0 * (1.0 + c) / 2.0);
    let (left, right, top) = (
        pixels(x0, x0 + 1.0, false),
        pixels(x1 - 1.0, x1, false),
        pixels(y0, y0 + 1.0, false),
    );
    let (middle, last) = ((20.0 * scale) as usize, (y1 * scale).round() as usize - 1);
    let mut on_line = Vec::new();
    for x in left.chain(right) {
        on_line.extend([(x, middle), (x, last)]);
    }
    on_line.extend(top.map(|y| ((40.0 * scale) as usize, y)));
    for (x, y) in on_line {
        let pixel = rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3);
        assert!(
            pixel.is_some_and(|pixel| pixel
                .iter()
                .zip(lined)
                .all(|(got, want)| (f32::from(*got) - want).abs() <= 5.0)),
            "{scale}: ({x}, {y}): {pixel:?}, not {lined:?}"
        );
    }
    Ok(())
}

/// The selected tab's look of [`fades_with_no_line_under_the_fill`], open
/// on the side `open` (0 top, 1 right, 2 bottom, 3 left) where the tab bar
/// lays it open at the bottom: light kde-breeze's tab line on the other
/// three sides, round the two corners between them, over its fill.
fn a_selected_tabs_look(open: usize) -> Mapped<Look> {
    let (line, fill) = (
        Color::from_rgb8(0xc6, 0xc8, 0xc9),
        Color::from_rgb8(0xef, 0xf0, 0xf1),
    );
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(fill.r, fill.g, fill.b, 1.0));
    part.stated = PartStated::FILL;
    let mut look = Look::of(&part, "test", None)?;
    // Each corner, top left first, and the two sides it joins.
    let joins = [[0, 3], [0, 1], [1, 2], [2, 3]];
    look.radii = joins.map(|sides| if sides.contains(&open) { 0.0 } else { 5.0 });
    let lined = [0, 1, 2, 3].map(|side| side != open);
    look.line = Some(Lines::Sides {
        widths: lined.map(|lined| if lined { 1.0 } else { 0.0 }),
        colors: lined.map(|lined| lined.then_some(line)),
        align: LineAlign::Inside,
    });
    Ok(look)
}

/// [`a_selected_tabs_look`] open on each of its other sides, top, right and
/// left, a part built for the test (the tab bar lays its tabs open at the
/// bottom alone, which [`fades_with_no_line_under_the_fill`] checks), drawn
/// at half its opacity in layers ([`paint_part_layered`]) at scales 1, 1.25
/// and 1.5: every pixel clear of the line shows the fill at half over the
/// ground, within a step, the band along the open side through to the
/// part's edge too, where the border's inner edge crosses a pixel; the
/// round corners' squares are left out.
#[test]
fn a_tab_open_on_its_other_sides_fades_with_no_line_under_the_fill() -> Mapped<()> {
    let fill = Color::from_rgb8(0xef, 0xf0, 0xf1);
    let want = [fill.r, fill.g, fill.b].map(|c| 255.0 * (1.0 + c) / 2.0);
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(60.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 48.0));
    let mut renderer = renderer();
    let mut wrong = Vec::new();
    for (open, scale) in [0, 1, 3]
        .into_iter()
        .flat_map(|open| [1.0, 1.25, 1.5].map(|scale| (open, scale)))
    {
        let look = a_selected_tabs_look(open)?;
        renderer.reset(canvas);
        let layered = crate::opacity::with_opacity(0.5, || {
            crate::scale::with_scale(Some(scale), || {
                paint_part_layered(&mut renderer, bounds, &look, canvas)
            })
        });
        assert!(layered, "open {open} at {scale}: not drawn in layers");
        let (x0, x1) = (bounds.x, bounds.x + bounds.width);
        let (y0, y1) = (bounds.y, bounds.y + bounds.height);
        let pixels = |from: f32, to: f32, cut: bool| physical_span(from, to, cut, scale);
        let wide = (80.0 * scale) as usize;
        let rgba = renderer.screenshot(
            Size::new(wide as u32, (48.0 * scale) as u32),
            scale,
            Color::WHITE,
        );
        // In from each lined side by the line, to the edge on the open one.
        let line = |side: usize| if side == open { 0.0 } else { 1.0 };
        let xs = pixels(x0 + line(3), x1 - line(1), false);
        let ys = pixels(y0 + line(0), y1 - line(2), false);
        let (near_x, far_x) = (pixels(x0, x0 + 5.0, true), pixels(x1 - 5.0, x1, true));
        let (near_y, far_y) = (pixels(y0, y0 + 5.0, true), pixels(y1 - 5.0, y1, true));
        let squares = [
            (&near_x, &near_y),
            (&far_x, &near_y),
            (&far_x, &far_y),
            (&near_x, &far_y),
        ];
        let round: Vec<_> = squares
            .into_iter()
            .zip(look.radii)
            .filter(|(_, radius)| *radius > 0.0)
            .map(|(square, _)| square)
            .collect();
        for (x, y) in xs.flat_map(|x| ys.clone().map(move |y| (x, y))) {
            if round
                .iter()
                .any(|(xs, ys)| xs.contains(&x) && ys.contains(&y))
            {
                continue;
            }
            let pixel = rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3);
            let off = pixel.is_none_or(|pixel| {
                pixel
                    .iter()
                    .zip(want)
                    .any(|(got, want)| (f32::from(*got) - want).abs() > 1.0)
            });
            if off {
                wrong.push((open, scale, (x, y), pixel.map(<[u8]>::to_vec)));
            }
        }
    }
    assert!(wrong.is_empty(), "not {want:?}: {wrong:?}");
    Ok(())
}

/// The tab of [`a_selected_tabs_look`] open on its top, at logical 10, 10,
/// 60 wide and 29 high, at scale 1.25, so each of its sides lies across a
/// physical pixel (12.5, 87.5 and 48.75 physical), which wgpu snaps to the
/// pixel nearest it (13, 88 and 49), as iced its own quads, and tiny-skia
/// leaves across ([`drawn_by`]), drawn at half its opacity in layers
/// ([`paint_part_layered`]): the layers keep the outermost pixels the tab
/// covers. On both renderers the open top's pixel, which
/// its band alone draws, is the same pixel of the tab's fill alone at rest
/// laid over the ground at the fade's opacity, within a step (at rest the
/// line lies under the fill there too); on wgpu, whose scissor rounds a
/// layer's bounds, the pixel on the left and right lined sides is too; on
/// both the left one is the right one within a step (tiny-skia strokes a
/// quad's border over its whole fill, so its line's pixels lie a few steps
/// off the mix). wgpu needs a GPU adapter: `NT_NO_GPU=1` leaves it out.
#[test]
fn a_fading_tabs_outer_pixels_keep_what_the_tab_covers() -> Mapped<()> {
    let backends: &[&str] = if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        &["tiny-skia"]
    } else {
        &["wgpu", "tiny-skia"]
    };
    for backend in backends {
        let renderer = renderer_of(backend).unwrap_or_else(|| panic!("no {backend} renderer"));
        fading_tabs_outer_pixels(renderer, *backend == "wgpu")?;
    }
    Ok(())
}

/// [`a_fading_tabs_outer_pixels_keep_what_the_tab_covers`] on `renderer`,
/// wgpu where `wgpu`, its pixels on the lined sides checked against those
/// at rest there.
fn fading_tabs_outer_pixels(mut renderer: iced::Renderer, wgpu: bool) -> Mapped<()> {
    let scale = 1.25;
    let look = a_selected_tabs_look(0)?;
    // The fill alone: at rest the line lies under the fill to the part's
    // edge, the open side's included.
    let mut fill_alone = look.clone();
    fill_alone.line = None;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(60.0, 29.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 48.0));
    let wide = (80.0 * scale) as usize;
    let (ground, opacity) = (Color::WHITE, 0.5);
    let mut shot = |look: &Look, opacity: f32| {
        renderer.reset(canvas);
        crate::opacity::with_opacity(opacity, || {
            crate::scale::with_scale(Some(scale), || {
                paint_part_layered(&mut renderer, bounds, look, canvas)
            })
        });
        renderer.screenshot(Size::new(wide as u32, (48.0 * scale) as u32), scale, ground)
    };
    let (rest, faded) = (shot(&look, 1.0), shot(&look, opacity));
    let fill_at_rest = shot(&fill_alone, 1.0);
    let rgb = |rgba: &[u8], (x, y): (usize, usize)| {
        let at = (y * wide + x) * 4;
        rgba.get(at..at + 3)
            .map(|pixel| [0, 1, 2].map(|i| pixel.get(i).copied().map_or(f32::NAN, f32::from)))
            .unwrap_or([f32::NAN; 3])
    };
    let near = |got: [f32; 3], want: [f32; 3]| {
        got.iter()
            .zip(want)
            .all(|(got, want)| (got - want).abs() <= 1.0)
    };
    let [r, g, b, _] = ground.into_rgba8();
    let ground = [r, g, b].map(f32::from);
    // The pixel at rest laid over the ground at the fade's opacity.
    let mixed = |rest: [f32; 3]| {
        let mut mixed = ground;
        for (mixed, rest) in mixed.iter_mut().zip(rest) {
            *mixed += (rest - *mixed) * opacity;
        }
        mixed
    };
    // The pixel across the middle of the left and right sides, lined, and
    // of the open top.
    let (middle_x, middle_y) = ((40.0 * scale) as usize, (25.0 * scale) as usize);
    // The outermost pixels the tab covers, its sides where the renderer
    // draws them.
    let placed = drawn_by(wgpu, bounds, scale);
    let whole = |at: f32| {
        let at = at * scale;
        if (at - at.round()).abs() < 1e-3 {
            at.round()
        } else {
            at
        }
    };
    let (left, top) = (
        whole(placed.x).floor() as usize,
        whole(placed.y).floor() as usize,
    );
    let right_x = (whole(placed.x + placed.width).ceil() as usize).saturating_sub(1);
    let right = rgb(&faded, (right_x, middle_y));
    let mut wrong = Vec::new();
    for at in [(left, middle_y), (right_x, middle_y)] {
        let (rest, faded) = (rgb(&rest, at), rgb(&faded, at));
        let off_rest = wgpu && !near(faded, mixed(rest));
        if off_rest || !near(faded, right) || rest == ground {
            wrong.push((at, rest, faded));
        }
    }
    let open = (middle_x, top);
    let (rest, faded) = (rgb(&fill_at_rest, open), rgb(&faded, open));
    if !near(faded, mixed(rest)) || rest == ground {
        wrong.push((open, rest, faded));
    }
    assert!(wrong.is_empty(), "(pixel, at rest, faded): {wrong:?}");
    Ok(())
}

/// Under a stated scale with Qt's raster rule a per-side line round its
/// corners is laid as cells of its exact cover: [`a_selected_tabs_look`]
/// open at the bottom, its line darkened to #404040, at logical 10, 10, 60
/// wide and 30 high at scale 1.1, its sides on whole physical pixels (11
/// to 77 across, 11 to 44 down) and the line's inner edge 1.1 in, across a
/// pixel: the pixel inside the left and the top edge is the fill over 0.9
/// of it on the line, within a step, where tiny-skia's quad covers in
/// quarters; the bottom row, along the open side, is the fill alone; at
/// half the opacity each is that colour laid at half over the ground, the
/// line never through the fill. Under no raster rule no cell is laid:
/// iced's own quads. A line on the bottom alone under the round top
/// corners, which runs round none, is laid as cells as well.
#[test]
fn a_line_round_its_corners_is_laid_as_cells_of_its_exact_cover() -> Mapped<()> {
    let scale = 1.1;
    let dark = Color::from_rgb8(0x40, 0x40, 0x40);
    let fill = Color::from_rgb8(0xef, 0xf0, 0xf1);
    let mut look = a_selected_tabs_look(2)?;
    if let Some(Lines::Sides { colors, .. }) = &mut look.line {
        for color in colors.iter_mut().flatten() {
            *color = dark;
        }
    }
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(60.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 48.0));
    let mut renderer = renderer();
    let (wide, high) = ((80.0 * scale) as usize, (48.0 * scale) as usize);
    let mix = |over: Color, share: f32, under: [f32; 3]| {
        [over.r, over.g, over.b]
            .map(|c| 255.0 * c * share)
            .into_iter()
            .zip(under)
            .map(|(over, under)| over + under * (1.0 - share))
            .collect::<Vec<f32>>()
    };
    let inner = mix(fill, 0.9, [dark.r, dark.g, dark.b].map(|c| 255.0 * c));
    let mut wrong = Vec::new();
    for opacity in [1.0, 0.5] {
        renderer.reset(canvas);
        crate::opacity::with_opacity(opacity, || {
            crate::scale::with_qt_scale(Some(scale), || paint_part(&mut renderer, bounds, &look));
        });
        let rgba = renderer.screenshot(Size::new(wide as u32, high as u32), scale, Color::WHITE);
        let faded = |color: &[f32]| -> Vec<f32> {
            color
                .iter()
                .map(|c| c * opacity + 255.0 * (1.0 - opacity))
                .collect()
        };
        let want_inner = faded(&inner);
        let want_open = faded(&[fill.r, fill.g, fill.b].map(|c| 255.0 * c));
        let pixels = (20..30)
            .map(|y| ((12, y), &want_inner))
            .chain((25..60).map(|x| ((x, 12), &want_inner)))
            .chain((25..60).map(|x| ((x, 43), &want_open)));
        for ((x, y), want) in pixels {
            let pixel = rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3);
            let off = pixel.is_none_or(|pixel| {
                pixel
                    .iter()
                    .zip(want)
                    .any(|(got, want)| (f32::from(*got) - want).abs() > 1.0)
            });
            if off {
                wrong.push((opacity, (x, y), pixel.map(<[u8]>::to_vec), want.clone()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "(opacity, pixel, drawn, wanted): {wrong:?}"
    );
    let ruled = passes_laid(|| {
        crate::scale::with_qt_scale(Some(scale), || paint_part(&mut renderer, bounds, &look));
    });
    assert!(!ruled.is_empty(), "laid as cells under the rule");
    let own = passes_laid(|| {
        crate::scale::with_scale(Some(scale), || paint_part(&mut renderer, bounds, &look));
    });
    assert!(own.is_empty(), "iced's own quads under no rule");
    // A line on the bottom alone under round top corners runs round none
    // of them: its fill and line are cells too.
    look.line = Some(Lines::Sides {
        widths: [0.0, 0.0, 1.0, 0.0],
        colors: [None, None, Some(dark), None],
        align: LineAlign::Inside,
    });
    let cut = passes_laid(|| {
        crate::scale::with_qt_scale(Some(scale), || paint_part(&mut renderer, bounds, &look));
    });
    assert_eq!(cut.len(), 2, "the fill and the bottom line as cells");
    Ok(())
}

/// The tab of [`a_selected_tabs_look`] open on each side, at rest, as the
/// tab bar draws it ([`paint_part_layered`]), at logical 11, 11, 58 wide
/// and 28 high, at scales 1, 1.25 and 1.5, so at the last two each of its
/// sides lies across a physical pixel, which wgpu snaps to the nearest
/// pixel as iced its own quads, tiny-skia leaving it across ([`drawn_by`]):
/// the pixel along the open side is, within a step, the tab's fill alone
/// there, KDE drawing no line on the
/// selected tab's open side (K249), its fill joining the page; the lined
/// sides' lines run on through that pixel. wgpu needs a GPU adapter:
/// `NT_NO_GPU=1` leaves it out.
#[test]
fn a_tabs_open_side_at_rest_is_its_fill_alone() -> Mapped<()> {
    let backends: &[&str] = if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        &["tiny-skia"]
    } else {
        &["wgpu", "tiny-skia"]
    };
    let mut wrong = Vec::new();
    for backend in backends {
        let mut renderer = renderer_of(backend).unwrap_or_else(|| panic!("no {backend} renderer"));
        for (open, scale) in [0, 1, 2, 3]
            .into_iter()
            .flat_map(|open| [1.0, 1.25, 1.5].map(|scale| (open, scale)))
        {
            wrong.extend(
                open_side_at_rest(&mut renderer, *backend == "wgpu", open, scale)?
                    .into_iter()
                    .map(|wrong| (*backend, open, scale, wrong)),
            );
        }
    }
    assert!(
        wrong.is_empty(),
        "(backend, open, scale, (pixel, drawn, fill alone)): {wrong:?}"
    );
    Ok(())
}

/// A pixel found wrong, its colour as drawn and as the fill alone draws it.
type WrongPixel = ((usize, usize), [f32; 3], [f32; 3]);

/// [`a_tabs_open_side_at_rest_is_its_fill_alone`] for the side `open` at
/// `scale` on `renderer`, wgpu where `wgpu`: the pixels found wrong.
fn open_side_at_rest(
    renderer: &mut iced::Renderer,
    wgpu: bool,
    open: usize,
    scale: f32,
) -> Mapped<Vec<WrongPixel>> {
    let look = a_selected_tabs_look(open)?;
    let mut fill_alone = look.clone();
    fill_alone.line = None;
    let bounds = Rectangle::new(Point::new(11.0, 11.0), Size::new(58.0, 28.0));
    let canvas = Rectangle::with_size(Size::new(80.0, 48.0));
    let (wide, high) = ((80.0 * scale) as usize, (48.0 * scale) as usize);
    let mut shot = |look: &Look| {
        renderer.reset(canvas);
        crate::scale::with_scale(Some(scale), || {
            paint_part_layered(renderer, bounds, look, canvas)
        });
        renderer.screenshot(Size::new(wide as u32, high as u32), scale, Color::WHITE)
    };
    let (drawn, alone) = (shot(&look), shot(&fill_alone));
    let rgb = |rgba: &[u8], (x, y): (usize, usize)| {
        let at = (y * wide + x) * 4;
        rgba.get(at..at + 3)
            .map(|pixel| [0, 1, 2].map(|i| pixel.get(i).copied().map_or(f32::NAN, f32::from)))
            .unwrap_or([f32::NAN; 3])
    };
    // The physical pixel at logical `at`, and the one a near and a far side
    // at logical `at` crosses or ends on, a side wgpu snaps to a whole
    // pixel counted on it.
    let pixel = |at: f32| (at * scale) as usize;
    let whole = |at: f32| {
        let at = at * scale;
        if (at - at.round()).abs() < 1e-3 {
            at.round()
        } else {
            at
        }
    };
    let near_side = |at: f32| whole(at).floor() as usize;
    let far_side = |at: f32| (whole(at).ceil() as usize).saturating_sub(1);
    // The part's sides where the renderer draws them.
    let placed = drawn_by(wgpu, bounds, scale);
    // The open side's pixel row or column, and the pixels along it: clear
    // of the lines, and in the middle of each line it meets.
    let edge = match open {
        0 => near_side(placed.y),
        1 => far_side(placed.x + placed.width),
        2 => far_side(placed.y + placed.height),
        _ => near_side(placed.x),
    };
    let across = open.is_multiple_of(2);
    let (clear, lined): (Vec<f32>, [f32; 2]) = if across {
        (vec![14.0, 40.0, 66.0], [11.5, 68.5])
    } else {
        (vec![14.0, 25.0, 36.0], [11.5, 38.5])
    };
    let at = |along: f32| {
        if across {
            (pixel(along), edge)
        } else {
            (edge, pixel(along))
        }
    };
    let mut wrong = Vec::new();
    for at in clear.into_iter().map(at) {
        let (drawn, alone) = (rgb(&drawn, at), rgb(&alone, at));
        let near = drawn
            .iter()
            .zip(alone)
            .all(|(drawn, alone)| (drawn - alone).abs() <= 1.0);
        if !near || alone.iter().all(|c| *c >= 255.0) {
            wrong.push((at, drawn, alone));
        }
    }
    for at in lined.map(at) {
        let (drawn, alone) = (rgb(&drawn, at), rgb(&alone, at));
        if !drawn
            .iter()
            .zip(alone)
            .all(|(drawn, alone)| *drawn < alone - 5.0)
        {
            wrong.push((at, drawn, alone));
        }
    }
    Ok(wrong)
}

/// [`out_to_pixels`] inside a scroll area moved 0.5 up
/// ([`crate::scale::with_scrolled`]), at 1.25: a part at logical 10, 10.5,
/// 60 wide and 29 high lies as drawn at physical 12.5 to 87.5 across and
/// 12.5 to 48.75 down, so its layer takes pixels 12 to 88 and 12 to 49 of
/// the content as drawn; a cut's side inside the part stays where it is.
/// Unscrolled the same part lies at 13.125 to 49.375 down, pixels 13 to 50.
#[test]
fn out_to_pixels_takes_the_scroll_off_y_as_drawn() {
    let (scale, moved) = (1.25, 0.5);
    let bounds = Rectangle::new(Point::new(10.0, 10.5), Size::new(60.0, 29.0));
    let inside = Rectangle::new(bounds.position(), Size::new(60.0, 9.5));
    let (whole, cut) = crate::scale::with_scrolled(moved, || {
        (
            out_to_pixels(bounds, bounds, scale),
            out_to_pixels(inside, bounds, scale),
        )
    });
    let plain = out_to_pixels(bounds, bounds, scale);
    // Each side in physical pixels of the content as drawn.
    let sides = |cut: Rectangle, moved: f32| {
        [
            cut.x * scale,
            (cut.x + cut.width) * scale,
            (cut.y - moved) * scale,
            (cut.y + cut.height - moved) * scale,
        ]
    };
    let near = |got: [f32; 4], want: [f32; 4]| {
        got.iter()
            .zip(want)
            .all(|(got, want)| (got - want).abs() < 1e-3)
    };
    let (whole, cut, plain) = (sides(whole, moved), sides(cut, moved), sides(plain, 0.0));
    assert!(near(whole, [12.0, 88.0, 12.0, 49.0]), "{whole:?}");
    assert!(
        near(cut, [12.0, 88.0, 12.0, (20.0 - moved) * scale]),
        "{cut:?}"
    );
    assert!(near(plain, [12.0, 88.0, 13.0, 50.0]), "{plain:?}");
}

/// The alpha of the shadow cell among `quads` over the physical pixel
/// `(x, y)` at `scale`, the quads of the box itself being rounded; `None`
/// where no cell lies there.
fn cell_alpha(quads: &[(Quad, Background)], scale: f32, (x, y): (i32, i32)) -> Option<f32> {
    let at = Point::new((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
    quads
        .iter()
        .filter(|(quad, _)| quad.border.radius == Radius::default() && quad.bounds.contains(at))
        .find_map(|(_, background)| match background {
            Background::Color(color) => Some(color.a),
            Background::Gradient(_) => None,
        })
}

/// The bottom edge's row of K1's shadow under [`quads_of`]'s box at 1.25,
/// which the box covers by half, under an opaque inside line 1 px wide,
/// once with no fill and once on a fill of alpha 0.5: the cell with the
/// fill and then the line laid over the pixel, each by the share the box
/// covers, equals the area mix
/// within one step, the shadow uncut by the box over the other half. `a`
/// is read from the same box with no fill and no line, whose cell is
/// `a·(1 − c)`.
#[test]
fn an_edge_pixel_under_a_line_mixes_by_area() {
    let case = &kde_cases()[0];
    let scale = 1.25;
    let (row, c) = (62, 0.5_f32);
    let base = part_of(case);
    let qt = Some(RasterRule::QtRaster);
    let bare = quads_ruled(&base, Some(scale), qt);
    let line = ModelColor::new(0.2, 0.3, 0.4, 1.0);
    let mut stroked = base.clone();
    stroked.stroke = Stroke::uniform(1.0, line);
    stroked.stated |= PartStated::STROKE;
    let mut filled = stroked.clone();
    filled.fill = Paint::Solid(ModelColor::new(0.9, 0.9, 0.9, 0.5));
    filled.stated |= PartStated::FILL;
    let mut worst = 0.0_f32;
    for (name, part, fill) in [("no fill", &stroked, 0.0), ("a fill of 0.5", &filled, 0.5)] {
        let quads = quads_ruled(part, Some(scale), qt);
        // Off the corners: the box spans 12.5 to 137.5 physical.
        let corner = (case.radius * f64::from(scale)).ceil() as i32 + 2;
        for x in 13 + corner..137 - corner {
            let Some(shadow) = cell_alpha(&bare, scale, (x, row)) else {
                panic!("no shadow at ({x}, {row})")
            };
            let Some(drawn) = cell_alpha(&quads, scale, (x, row)) else {
                panic!("{name}: no cell at ({x}, {row})")
            };
            let shown = drawn * (1.0 - fill * c) * (1.0 - c);
            let off = (shown - shadow).abs() * 255.0;
            worst = worst.max(off);
            assert!(
                off <= 1.0,
                "{name} at ({x}, {row}): {shown} against {shadow}"
            );
        }
    }
    println!("the edge row within {worst:.3} steps of the area mix");
}

/// The ruling on the shadow under an inside line (2026-12-23, its item 1,
/// test A): over an opaque fill an opaque inside line is laid as one shape
/// with the fill, the box in the line over the fill, so the shadow's cell
/// on the bottom edge's row of K1's shadow at 1.25 is the shadow's own
/// alpha `a`: times `1 − c` it is the bare box's cell `a·(1 − c)` within
/// one step on the whole row, the corner columns included, `c` each pixel's
/// own cover by the box (review 27, minor 1); and it is the cell under the
/// same opaque fill with no line, whose open share `1 − c` gives `a` at
/// every cover.
#[test]
fn an_opaque_fill_under_an_inside_line_takes_the_whole_shadow() -> Result<(), String> {
    let case = &kde_cases()[0];
    let scale = 1.25;
    let row = 62;
    let s = f64::from(scale);
    let r = case.radius * s;
    let boxed = Shape {
        left: 10.0 * s,
        top: 10.0 * s,
        right: 110.0 * s,
        bottom: 50.0 * s,
        radii: [r; 4],
        continuous: false,
    };
    let base = part_of(case);
    let qt = Some(RasterRule::QtRaster);
    let bare = quads_ruled(&base, Some(scale), qt);
    let mut filled = base.clone();
    filled.fill = Paint::Solid(ModelColor::new(0.9, 0.9, 0.9, 1.0));
    filled.stated |= PartStated::FILL;
    let alone = quads_ruled(&filled, Some(scale), qt);
    let mut lined = filled.clone();
    lined.stroke = Stroke::uniform(1.0, ModelColor::new(0.2, 0.3, 0.4, 1.0));
    lined.stated |= PartStated::STROKE;
    let quads = quads_ruled(&lined, Some(scale), qt);
    let mut seen = 0;
    let mut corners = 0;
    for x in 0..150 {
        let (Some(drawn), Some(fill_alone)) = (
            cell_alpha(&quads, scale, (x, row)),
            cell_alpha(&alone, scale, (x, row)),
        ) else {
            continue;
        };
        seen += 1;
        let off = (drawn - fill_alone).abs() * 255.0;
        assert!(off <= 1.0, "at ({x}, {row}): {drawn} against {fill_alone}");
        let shadow =
            cell_alpha(&bare, scale, (x, row)).ok_or_else(|| format!("no shadow at {x}"))?;
        let c = boxed.covered(f64::from(x), f64::from(row)) as f32;
        if c > 0.0 && (c - 0.5).abs() > 1e-6 {
            corners += 1;
        }
        let off = (drawn * (1.0 - c) - shadow).abs() * 255.0;
        assert!(
            off <= 1.0,
            "at ({x}, {row}), cover {c}: {drawn} against {shadow}"
        );
    }
    assert!(seen > 100, "the row's cells: {seen}");
    assert!(corners > 0, "no corner pixel on the row");
    Ok(())
}

/// Under a translucent line too, and an opaque one, an outer shadow darkens
/// of an edge pixel only the share outside the box, wherever the fill ends:
/// the row halved by a card's bottom edge at 1.25 is darker with the card's
/// shadow than without by what the shadow alone, under no part, darkens it,
/// within 2 steps at every alignment and alpha, an inside line over the
/// card's opaque fill too (the ruling on the shadow under an inside line,
/// 2026-12-23, test A). Under an opaque inside line over the card's fill at
/// alpha 0.5 (test B, the written trial of what stays iced's) the row holds
/// as much as the fill and the line leave open of an opaque cell,
/// `(1 − 0.5·0.5)(1 − 0.5)` = 0.375 of it, within 2 steps; its miss from
/// the area mix is printed.
#[test]
fn a_shadow_ends_with_the_box_under_a_translucent_line() {
    use native_theme::{Preset, ThemeContext};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let card = r.card.container(WidgetState::NONE);
    let mut renderer = renderer();
    // The box's bottom is at (10 + 40) × 1.25 = 62.5.
    let mut row = |part: &PartStyle| {
        let content = iced_widget::Space::new().width(100.0).height(40.0);
        let boxed = part_box(part, "test", None, content).unwrap_or_else(|e| panic!("{e:?}"));
        let padded = iced_widget::container(boxed).padding(10.0);
        let size = Size::new(120.0, 60.0);
        let mut element = window_scale_ruled(Some(1.25), Some(RasterRule::QtRaster), padded);
        let rgba = shot(&mut renderer, &mut element, size, 1.25);
        f32::from(rgba[(62 * 150 + 75) * 4])
    };
    let mut bare = card.clone();
    (bare.fill, bare.stroke) = (Paint::None, Stroke::None);
    let shadow = row(&bare) - 255.0;
    assert!(shadow < -20.0, "the card's shadow is {shadow} steps");
    // An opaque cell's red: the card's layer in its own darkened fill, not
    // the black one, is the most of it.
    let layers = card.shadows.iter().flat_map(|layers| layers.iter());
    let ink = layers.fold(0.0_f32, |red, layer| red.max(layer.color.r * 255.0));
    // The same part with its shadows clear, drawn as with them: a part
    // with an outer shadow is drawn its own way under an inside line.
    let clear: Option<std::sync::Arc<[_]>> = card.shadows.as_ref().map(|layers| {
        layers
            .iter()
            .map(|layer| {
                let mut layer = *layer;
                layer.color.a = 0.0;
                layer
            })
            .collect()
    });
    let mut misses = Vec::new();
    for align in [
        StrokeAlign::Inside,
        StrokeAlign::Center,
        StrokeAlign::Outside,
    ] {
        for alpha in [0.2, 0.4, 0.6, 0.8, 1.0] {
            let mut part = card.clone();
            let line = ModelColor::new(0.0, 0.0, 0.0, alpha);
            part.stroke = Stroke::uniform_aligned(1.0, line, align);
            let with = row(&part);
            part.shadows = clear.clone();
            let open = 1.0 - alpha * 0.5;
            let miss = with - row(&part) - shadow.max((ink - 255.0) * open);
            if miss.abs() > 2.0 {
                misses.push(format!("{align:?} at {alpha}: {miss} steps"));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");

    let fill = match card.fill {
        Paint::Solid(color) => Some(color),
        _ => None,
    };
    assert!(fill.is_some(), "the card's fill is one colour");
    if let Some(fill) = fill {
        let mut part = card.clone();
        part.fill = Paint::Solid(ModelColor::new(fill.r, fill.g, fill.b, 0.5));
        let black = ModelColor::new(0.0, 0.0, 0.0, 1.0);
        part.stroke = Stroke::uniform_aligned(1.0, black, StrokeAlign::Inside);
        let with = row(&part);
        part.shadows = clear.clone();
        let darker = with - row(&part);
        let open = (1.0 - 0.5 * 0.5) * (1.0 - 0.5);
        let capped = shadow.max((ink - 255.0) * open);
        assert!(
            (darker - capped).abs() <= 2.0,
            "a fill of 0.5: {darker} steps, not the capped {capped}"
        );
        println!(
            "under an opaque inside line over a fill of 0.5 the edge row misses the area mix \
             by {} steps",
            darker - shadow
        );
    }
}

/// A uniform stroke on a fill, opaque or translucent, is a fill that ends
/// where the alignment says, its corners rounded less by as much, and an
/// outline on the box in the stroke's own colour.
#[test]
fn a_fill_is_a_shape_of_its_own_under_its_outline() {
    let fill = ModelColor::new(0.9, 0.9, 0.9, 1.0);
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(fill);
    part.corners = Corners::uniform(3.0);
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    for alpha in [1.0, 0.25] {
        for (align, inset) in [
            (StrokeAlign::Inside, 0.0),
            (StrokeAlign::Center, 0.5),
            (StrokeAlign::Outside, 1.0),
        ] {
            let line = ModelColor::new(0.0, 0.0, 0.0, alpha);
            part.stroke = Stroke::uniform_aligned(1.0, line, align);
            let quads = quads_of(&part, None);
            let [(body, body_fill), (outline, outline_fill)] = quads.as_slice() else {
                panic!("two quads: {quads:?}")
            };
            let edge = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
            assert_eq!(body.bounds, grown(edge, [-inset; 4]), "{align:?}");
            assert_eq!(body.border.radius, Radius::from(3.0 - inset), "{align:?}");
            assert_eq!(*body_fill, Background::Color(to_color(fill)));
            assert_eq!(outline.bounds, edge, "{align:?}");
            assert_eq!(outline.border.radius, Radius::from(3.0), "{align:?}");
            assert_eq!(*outline_fill, Background::Color(Color::TRANSPARENT));
            assert_eq!(outline.border.width, 1.0);
            assert_eq!(outline.border.color, to_color(line), "{align:?}");
        }
    }
}

/// A style function's answer holds the fill in its line's colour already:
/// under Qt's raster rule a translucent line lies on no fill, which ends at
/// its inner edge at
/// every alignment, and under an opaque one, the line as stated, the fill
/// ends where the theme's alignment says: under the whole line at
/// `Inside`, at its centre line at `Center`, at its inner edge at
/// `Outside`. Under no raster rule the two are iced's one quad.
#[test]
fn a_styles_translucent_line_lies_on_no_fill() {
    let fill = Color::from_rgb(0.9, 0.9, 0.9);
    let edge = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
    for align in [LineAlign::Inside, LineAlign::Center, LineAlign::Outside] {
        let opaque = match align {
            LineAlign::Inside => 0.0,
            LineAlign::Center => 0.5,
            LineAlign::Outside => 1.0,
        };
        for (alpha, inset) in [(1.0, opaque), (0.25, 1.0)] {
            let border = Border {
                color: Color::from_rgba(0.2, 0.3, 0.4, alpha),
                width: 1.0,
                radius: Radius::from(3.0),
            };
            let mut recorder = Recorder::default();
            let look = Look::of_style(Some(Background::Color(fill)), border, Arc::from([]), align);
            paint_part(&mut recorder, edge, &look);
            assert!(
                matches!(recorder.0.as_slice(), [(one, own)] if one.bounds == edge
                    && one.border == border && *own == Background::Color(fill)),
                "{align:?}, alpha {alpha}: {:?}",
                recorder.0
            );
            let mut recorder = Recorder::default();
            crate::scale::with_raster(Some(RasterRule::QtRaster), || {
                paint_part(&mut recorder, edge, &look);
            });
            let [(body, _), (outline, _)] = recorder.0.as_slice() else {
                panic!("two quads: {:?}", recorder.0)
            };
            let at = format!("{align:?}, alpha {alpha}");
            assert_eq!(body.bounds, grown(edge, [-inset; 4]), "{at}");
            assert_eq!(body.border.radius, Radius::from(3.0 - inset), "{at}");
            assert_eq!(outline.bounds, edge);
            assert_eq!(outline.border, border);
        }
    }
}

/// An opaque line all round in the fill's own colour is one shape with it,
/// the part's box on its corners, at every alignment; in another colour,
/// translucent, or with an inner shadow between the two it is a quad of its
/// own.
#[test]
fn a_line_in_the_fills_colour_is_one_shape_with_it() {
    let fill = ModelColor::new(0.2, 0.6, 0.9, 1.0);
    let outer = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(fill);
    part.corners = Corners::uniform(5.0);
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    for align in [
        StrokeAlign::Inside,
        StrokeAlign::Center,
        StrokeAlign::Outside,
    ] {
        part.stroke = Stroke::uniform_aligned(1.0, fill, align);
        let quads = quads_of(&part, None);
        let [(one, color)] = quads.as_slice() else {
            panic!("{align:?}: one quad: {quads:?}")
        };
        assert_eq!(one.bounds, outer, "{align:?}");
        assert_eq!(one.border.radius, Radius::from(5.0), "{align:?}");
        assert_eq!(*color, Background::Color(to_color(fill)), "{align:?}");
        for other in [fill.with_alpha(0.5), ModelColor::new(0.2, 0.6, 0.8, 1.0)] {
            part.stroke = Stroke::uniform_aligned(1.0, other, align);
            assert_eq!(quads_of(&part, None).len(), 2, "{align:?}, {other:?}");
        }
    }
    part.stroke = Stroke::uniform(1.0, fill);
    part.shadows = Some(Arc::from([ShadowLayer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 2.0,
        spread: 0.0,
        color: ModelColor::new(0.0, 0.0, 0.0, 0.5),
        inset: true,
    }]));
    part.stated |= PartStated::SHADOWS;
    let quads = quads_of(&part, None);
    let outlines = quads.iter().filter(|(quad, _)| quad.border.width == 1.0);
    assert_eq!(outlines.count(), 1, "the line over the inner shadow");
}

/// The first `count` physical pixels in from the left edge of `part`'s box,
/// 40 square, on `ground` at `scale`, half-way down.
fn left_edge(part: &PartStyle, ground: Color, scale: f32, count: usize) -> Vec<[u8; 3]> {
    left_edge_of(part, ground, scale, count, Size::new(40.0, 40.0))
}

/// [`left_edge`] of a box of `side`.
fn left_edge_of(
    part: &PartStyle,
    ground: Color,
    scale: f32,
    count: usize,
    side: Size,
) -> Vec<[u8; 3]> {
    // 8 is a whole number of pixels at 1.25 and 1.5 too.
    let at = 8.0;
    let size = Size::new(side.width + 2.0 * at, side.height + 2.0 * at);
    let content = iced_widget::Space::new()
        .width(side.width)
        .height(side.height);
    let boxed = part_box(part, "test", None, content).unwrap_or_else(|e| panic!("{e:?}"));
    let framed =
        iced_widget::container(boxed)
            .padding(at)
            .style(move |_| iced_widget::container::Style {
                background: Some(ground.into()),
                ..iced_widget::container::Style::default()
            });
    let mut element = window_scale(Some(scale), framed);
    let rgba = shot(&mut renderer(), &mut element, size, scale);
    let width = (size.width * scale).round() as usize;
    let row = (size.height * scale / 2.0) as usize;
    let first = (at * scale) as usize;
    (first..first + count)
        .filter_map(|x| {
            let pixel = rgba.get((row * width + x) * 4..)?;
            Some([*pixel.first()?, *pixel.get(1)?, *pixel.get(2)?])
        })
        .collect()
}

/// The edge pixels measured under Breeze's and Kirigami's translucent lines,
/// each within 2 steps: the scroll bar's handle over the window, 8 wide
/// and 20 long as K172's, its one line pixel at scale 1 and its two at 2
/// half-way along its straight side (kde-more.md K172); a side bar
/// row under the pointer with and without the view's focus (K167); a
/// pressed tag, one tone at 2 too, as its fill ends at the line's inner
/// edge (K216); a table's cell under the pointer, the pen of 1 on its edge
/// cut by the cell's clip on whole device pixels (K217, K449): its inner
/// half at 1 and 2, Qt's 1 px pen at 0.75 and 0.5, and at 1.25 on an edge
/// at device 151.25 the band's 0.875 of pixel 151, which the clip's mask
/// holds whole (probe Q30, K735), the pixel outside the edge the view's
/// base.
#[test]
fn translucent_lines_show_the_measured_edge_pixels() -> Result<(), &'static str> {
    use native_theme::{ListQuery, ListVariant, Preset, ThemeContext};
    let unfocused = WidgetState::UNFOCUSED_VIEW;
    let schemes = [
        (
            ThemeContext::light(),
            ([0xb8baba], [0xc6c8c9, 0xa9acac]),
            (0x5ebbec, 0xcce5f7),
        ),
        (
            ThemeContext::dark(),
            ([0x5b5d60], [0x4c4e50, 0x6a6c6e]),
            (0x3694c5, 0x1a3a4b),
        ),
    ];
    // K172's thumb: 8 wide, 20 long, its side straight half-way along.
    let thumb_box = Size::new(8.0, 20.0);
    let square = Size::new(40.0, 40.0);
    let assert_edge =
        |part: &PartStyle, ground: Color, scale: f32, want: &[u32], what: &str, side: Size| {
            let got = left_edge_of(part, ground, scale, want.len(), side);
            assert_eq!(got.len(), want.len(), "{what}");
            for (got, want) in got.iter().zip(want) {
                let [_, red, green, blue] = want.to_be_bytes();
                let near = got
                    .iter()
                    .zip([red, green, blue])
                    .all(|(got, want)| got.abs_diff(want) <= 2);
                assert!(near, "{what} at {scale}: {got:02x?}, not {want:06x}");
            }
        };
    for (ctx, (one, two), (focused, not_focused)) in schemes {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let window = r.colors.window.background.map(to_color).ok_or("window")?;
        let base = r.colors.view.background.map(to_color).ok_or("view")?;
        let thumb = r.scrollbar.thumb(unfocused);
        assert_edge(&thumb, window, 1.0, &one, "the handle", thumb_box);
        assert_edge(&thumb, window, 2.0, &two, "the handle", thumb_box);
        let row = r.sidebar.item(WidgetState::HOVER);
        assert_edge(&row, base, 1.0, &[focused], "a row", square);
        let row = r.sidebar.item(WidgetState::HOVER | unfocused);
        assert_edge(
            &row,
            base,
            1.0,
            &[not_focused],
            "a row without the focus",
            square,
        );
    }
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let window = r.colors.window.background.map(to_color).ok_or("window")?;
    let base = r.colors.view.background.map(to_color).ok_or("view")?;
    let tag = r.tag.container(WidgetState::PRESSED);
    assert_edge(&tag, window, 1.0, &[0x72c2eb], "a pressed tag", square);
    assert_edge(&tag, window, 2.0, &[0x72c2eb; 2], "a pressed tag", square);
    let cell = r
        .list
        .highlight(ListQuery::from(ListVariant::Table).state(WidgetState::HOVER));
    assert_eq!(cell.clip, Some(native_theme::PartClip::DevicePixelBox));
    assert_eq!(base, Color::WHITE);
    let look = Look::of(&cell, "list.highlight", None).map_err(|_| "the cell")?;
    // A left edge on a whole device pixel at 1, 2, 0.75 and 0.5; at 1.25 on
    // device 151.25 (K735), which the clip's mask holds from 151: that
    // pixel keeps the band's own coverage, 0.875 of it.
    for (x, scale, want) in [
        (8.0, 1.0, 0x8fd0f2),
        (8.0, 2.0, 0x58b9ec),
        (8.0, 0.75, 0x9bd5f3),
        (8.0, 0.5, 0xa9dbf5),
        (121.0, 1.25, 0x6ac0ed),
    ] {
        let bounds = Rectangle::new(Point::new(x, 20.0), Size::new(100.0, 30.0));
        let (rgba, wide) = part_shot(&look, bounds, None, scale, 0xffffff);
        let row = ((bounds.y + bounds.height / 2.0) * scale) as usize;
        let edge = (x * scale) as usize;
        for (column, want, what) in [
            (edge - 1, 0xffffff_u32, "outside the edge"),
            (edge, want, "on the edge"),
        ] {
            let start = (row * wide + column) * 4;
            let got = rgba.get(start..start + 3).unwrap_or_default();
            let [_, red, green, blue] = want.to_be_bytes();
            let near = got.len() == 3
                && got
                    .iter()
                    .zip([red, green, blue])
                    .all(|(got, want)| got.abs_diff(want) <= 2);
            assert!(
                near,
                "a cell at {scale}, {what}: {got:02x?}, not {want:06x}"
            );
        }
    }
    Ok(())
}

/// With no scale stated a hovered table cell's pen of 1 on its edge is cut
/// by the cell's clip on whole device pixels as under a stated one (K449;
/// review 43, S1): on a cell from 10.3 to 110.3 the mask holds pixels 10
/// to 109, so pixels 9 and 110 keep the view's base, and pixels 11 and 108,
/// which the pen's band does not reach, are the cell's inside.
#[test]
fn with_no_scale_stated_a_cells_pen_is_cut_by_its_clip() -> Result<(), &'static str> {
    use native_theme::{ListQuery, ListVariant, Preset, ThemeContext};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let base = r.colors.view.background.map(to_color).ok_or("view")?;
    assert_eq!(base, Color::WHITE);
    let cell = r
        .list
        .highlight(ListQuery::from(ListVariant::Table).state(WidgetState::HOVER));
    assert_eq!(cell.clip, Some(native_theme::PartClip::DevicePixelBox));
    let look = Look::of(&cell, "list.highlight", None).map_err(|_| "the cell")?;
    let bounds = Rectangle::new(Point::new(10.3, 20.0), Size::new(100.0, 30.0));
    let canvas = Size::new(200.0, 80.0);
    let mut renderer = renderer();
    renderer.reset(Rectangle::with_size(canvas));
    assert_eq!(crate::scale::stated(), None);
    paint_part(&mut renderer, bounds, &look);
    let physical = Size::new(canvas.width as u32, canvas.height as u32);
    let rgba = renderer.screenshot(physical, 1.0, Color::WHITE);
    let pixel = |x: usize| {
        let start = (35 * canvas.width as usize + x) * 4;
        rgba.get(start..start + 3)
            .map(<[u8]>::to_vec)
            .unwrap_or_default()
    };
    let inside = pixel(60);
    let near = |got: &[u8], want: &[u8]| {
        got.len() == 3
            && got
                .iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(*want) <= 2)
    };
    for x in [9, 110] {
        assert!(near(&pixel(x), &[0xff; 3]), "pixel {x}: {:02x?}", pixel(x));
    }
    for x in [11, 108] {
        assert!(
            near(&pixel(x), &inside),
            "pixel {x}: {:02x?}, not the inside {inside:02x?}",
            pixel(x)
        );
    }
    for x in [10, 109] {
        assert!(!near(&pixel(x), &inside), "pixel {x}: the pen");
    }
    Ok(())
}

/// At 1.25 the fill ends inside a device pixel, the line 1 device pixel
/// wide, and at 1.5 between two, the line 2 wide: the line's first pixel
/// holds the fill by its share, 1 less half the line at `Center`, all of it
/// at `Inside`, none at `Outside`, under the translucent line. tiny-skia
/// covers a pixel in quarters (0.11.4 `src/scan/path_aa.rs`,
/// `SUPERSAMPLE_SHIFT`), so the share is met within half of one.
#[test]
fn a_fill_that_ends_inside_a_pixel_covers_its_share() {
    let alpha = 0.4;
    let half_a_quarter = 0.125 * 255.0 * (1.0 - alpha);
    for scale in [1.25_f32, 1.5] {
        for (align, share) in [
            (StrokeAlign::Inside, 1.0),
            (StrokeAlign::Center, 1.0 - scale.round() / 2.0),
            (StrokeAlign::Outside, 0.0),
        ] {
            let mut part = PartStyle::default();
            part.fill = Paint::Solid(ModelColor::new(0.0, 0.0, 1.0, 1.0));
            part.stroke =
                Stroke::uniform_aligned(1.0, ModelColor::new(0.0, 0.0, 0.0, alpha), align);
            part.stated = PartStated::FILL | PartStated::STROKE;
            let got = left_edge(&part, Color::WHITE, scale, 1);
            // White is red 255, the fill and the line red 0.
            let want = 255.0 * (1.0 - share) * (1.0 - alpha);
            let off = got.first().map(|[red, ..]| (f32::from(*red) - want).abs());
            assert!(
                off.is_some_and(|off| off <= half_a_quarter + 2.0),
                "{align:?} at {scale}: {got:?}, not red {want}"
            );
        }
    }
}

/// In a round corner under an opaque line, the outermost pixel the part
/// covers in part shows the red fill through the line's rest most where the
/// fill runs to the edge, less where it ends at the line's middle and not
/// at all where it ends at its inner edge (kde-more.md K215).
#[test]
fn a_corners_rim_shows_the_fill_by_how_far_it_runs() -> Mapped<()> {
    let size = Size::new(40.0, 40.0);
    let bounds = Rectangle::new(Point::new(8.0, 8.0), Size::new(24.0, 24.0));
    let mut renderer = renderer();
    let mut tints = Vec::new();
    for align in [
        StrokeAlign::Inside,
        StrokeAlign::Center,
        StrokeAlign::Outside,
    ] {
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(ModelColor::new(1.0, 0.0, 0.0, 1.0));
        part.stroke = Stroke::uniform_aligned(1.0, ModelColor::new(0.0, 0.0, 0.0, 1.0), align);
        part.corners = Corners::uniform(5.0);
        part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
        renderer.reset(Rectangle::with_size(size));
        paint_part(&mut renderer, bounds, &Look::of(&part, "test", None)?);
        let rgba = renderer.screenshot(Size::new(40, 40), 1.0, Color::WHITE);
        // Along the diagonal, the first pixel that is not the white ground.
        let rim = (8..20)
            .filter_map(|i: usize| {
                let pixel = rgba.get((i * 40 + i) * 4..)?;
                Some([*pixel.first()?, *pixel.get(1)?])
            })
            .find(|[_, green]| *green < 250);
        tints.extend(rim.map(|[red, green]| red.abs_diff(green)));
    }
    assert!(
        matches!(tints.as_slice(), [whole, half, 0] if whole > half && *half > 0),
        "red less green inside, centred, outside: {tints:?}"
    );
    Ok(())
}

/// The largest difference between the screenshots `a` and `b` of a
/// 120 × 60 canvas at `scale` over the pixels off the rounded corners of
/// the box from (8, 8) to (108, 48), whose radius is 4: there the two
/// renderers anti-alias a curve each its own way (wgpu by a distance field,
/// `solid_fs_main`; tiny-skia by the path's coverage) for every rounded
/// quad, iced's own included.
fn off_the_corners(a: &[u8], b: &[u8], scale: f32) -> u8 {
    let width = (120.0 * scale).round() as usize;
    let corner = |v: usize, from: f32, to: f32| {
        let v = v as f32 / scale;
        v < from + 5.0 || v >= to - 5.0
    };
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .enumerate()
        .filter(|(i, _)| !(corner(i % width, 8.0, 108.0) && corner(i / width, 8.0, 48.0)))
        .flat_map(|(_, (a, b))| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)))
        .max()
        .unwrap_or_default()
}

/// A translucent outline over a translucent fill gives the same pixels on
/// tiny-skia and on wgpu, off the rounded corners ([`off_the_corners`]);
/// iced's own container, its fill under its border on tiny-skia and ended
/// at the border on wgpu, does not. The box lies on whole device pixels at
/// each scale (8 in, 100 by 40), where wgpu's snap of a quad iced snaps
/// moves nothing and tiny-skia, which reads no snap, draws it the same.
/// Needs a GPU adapter: without one it
/// fails, unless `NT_NO_GPU=1` says the machine has none (CI's step), where
/// it is skipped.
#[test]
fn translucent_outline_same_on_both_renderers() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let mut wgpu = renderer_of("wgpu")
        .unwrap_or_else(|| panic!("wgpu needs a GPU adapter; NT_NO_GPU=1 skips this test"));
    let mut skia = renderer_of("tiny-skia").unwrap_or_else(|| panic!("no tiny-skia renderer"));
    let fill = ModelColor::new(0.2, 0.4, 0.8, 0.5);
    let line = ModelColor::new(0.0, 0.0, 0.0, 0.4);
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(fill);
    part.corners = Corners::uniform(4.0);
    part.stroke = Stroke::uniform(1.0, line);
    part.stated = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let content = || iced_widget::Space::new().width(100.0).height(40.0);
    let painted = || -> El {
        let boxed = part_box(&part, "test", None, content()).unwrap_or_else(|e| panic!("{e:?}"));
        iced_widget::container(boxed).padding(8.0).into()
    };
    let iced_own = || -> El {
        let style = move |_: &Theme| iced_widget::container::Style {
            background: Some(Background::Color(to_color(fill))),
            border: Border {
                width: 1.0,
                color: to_color(line),
                radius: Radius::from(4.0),
            },
            ..iced_widget::container::Style::default()
        };
        let boxed = iced_widget::container(content()).style(style);
        iced_widget::container(boxed).padding(8.0).into()
    };
    let size = Size::new(120.0, 60.0);
    for scale in [1.0, 1.25, 2.0] {
        let a = shot(&mut skia, &mut painted(), size, scale);
        let b = shot(&mut wgpu, &mut painted(), size, scale);
        let ours = off_the_corners(&a, &b, scale);
        let a = shot(&mut skia, &mut iced_own(), size, scale);
        let b = shot(&mut wgpu, &mut iced_own(), size, scale);
        let theirs = off_the_corners(&a, &b, scale);
        println!("at {scale}: the painter's differ by {ours}, iced's container's by {theirs}");
        assert!(ours <= 1, "at {scale}: tiny-skia and wgpu differ by {ours}");
        assert!(theirs > 1, "at {scale}: iced's container no longer differs");
    }
}

/// Boxes off the physical grid at 1.25 (spec I1, "not tried yet, so tried
/// here"), KDE's cases under Qt's raster rule, which keeps a side on a
/// whole logical pixel there (under no rule iced places it on the nearest
/// physical pixel): one at logical x = 13, which the painter computes at its
/// fractional place and which meets S §4, and one in a `scrollable`
/// scrolled by 1, 2, 3 and 7, whose translation the painter does not see,
/// which misses by [`SCROLLED_MISS`] at the most.
#[test]
fn boxes_off_the_physical_grid() {
    let scale = 1.25_f32;
    let mut renderer = renderer();
    let mut worst = 0.0_f64;
    for case in kde_cases() {
        let m = margin(&case);
        let size = canvas(&case);
        let content = iced_widget::Space::new()
            .width(case.width as f32)
            .height(case.height as f32);
        let part =
            part_box(&part_of(&case), "test", None, content).unwrap_or_else(|e| panic!("{e:?}"));
        let padding = iced_core::Padding {
            top: m as f32,
            right: m as f32,
            bottom: m as f32,
            left: 13.0,
        };
        let mut element = window_scale_ruled(
            Some(scale),
            Some(RasterRule::QtRaster),
            iced_widget::container(part).padding(padding),
        );
        let wide = Size::new((13.0 + case.width + m) as f32, size.height);
        let rgba = shot(&mut renderer, &mut element, wide, scale);
        let found = check_at(&case, &rgba, f64::from(scale), (13.0, m), wide);
        meets(&found, &format!("{} at x = 13 at 1.25", case.name));

        for offset in [1.0_f32, 2.0, 3.0, 7.0] {
            let column = iced_widget::column![iced_widget::Space::new().height(20.0), boxed(&case)];
            let hidden = iced_widget::scrollable::Direction::Vertical(
                iced_widget::scrollable::Scrollbar::hidden(),
            );
            // 7 short of its content, so it scrolls by 7 at most.
            let tall = Size::new(size.width, size.height + 13.0);
            let scrolled = iced_widget::scrollable(column)
                .id("scrolled")
                .direction(hidden)
                .height(tall.height);
            let mut element = window_scale_ruled(Some(scale), Some(RasterRule::QtRaster), scrolled);
            let rgba = shot_scrolled(
                &mut renderer,
                &mut element,
                tall,
                scale,
                Some(("scrolled", offset)),
            );
            let at = (m, m + 20.0 - f64::from(offset));
            let found = check_at(&case, &rgba, f64::from(scale), at, tall);
            println!(
                "{} in a scrollable scrolled by {offset} at 1.25: largest difference {:.3} \
                 steps, {} pixels over one step, {} inside touched",
                case.name, found.max, found.over, found.inside_touched
            );
            worst = worst.max(found.max);
        }
    }
    println!("scrolled: at most {worst:.3} steps");
    assert!(worst <= SCROLLED_MISS, "{worst} steps");
}

/// A line meeting a side without one runs round no rounded corner there:
/// `round_sides` cuts it, so `line_ends`, reached only where it does not,
/// ends lines at square corners alone. A rounded corner between two lined
/// sides runs round, one between two open sides meets no line.
#[test]
fn a_line_ends_at_no_rounded_corner() {
    let c = Some(Color::BLACK);
    let (widths, open_top) = ([1.0; 4], [None, c, c, c]);
    for corner in 0..4 {
        let mut radii = [0.0; 4];
        radii[corner] = 3.0;
        let found = round_sides(widths, open_top, radii);
        let meets_top = corner == 0 || corner == 1;
        assert_eq!(
            matches!(found, RoundSides::Cut),
            meets_top,
            "corner {corner}"
        );
        assert_eq!(
            matches!(found, RoundSides::Round(_)),
            !meets_top,
            "corner {corner}"
        );
    }
    let open_top_and_left = [None, c, c, None];
    assert!(matches!(
        round_sides(widths, open_top_and_left, [3.0, 0.0, 0.0, 0.0]),
        RoundSides::Apart
    ));
}

/// Every part of every widget of every preset, light and dark, in every
/// state of the flags the presets rule on; in every variant of its query
/// and every control size, in the states of the flags that pair with them
/// and with a group's position and orientation, in every position and
/// orientation: none states a per-side line that [`Look::of`] drops, so no
/// preset loses a line it states.
#[test]
fn no_preset_states_a_line_its_corners_cut() {
    use std::fmt::Debug;

    use native_theme::{
        ButtonKind, ButtonShape, ButtonVariant, ControlSize, GroupPosition, InputVariant, ListKind,
        ListVariant, Orientation, Preset, ResolvedTheme, StatusKind, StyleQuery, TabVariant,
        ThemeContext,
    };

    /// Every value of a query's variant axis.
    trait Kinds: Sized + Copy + Debug {
        fn all() -> Vec<Self>;
    }
    impl Kinds for () {
        fn all() -> Vec<Self> {
            vec![()]
        }
    }
    impl Kinds for ButtonKind {
        fn all() -> Vec<Self> {
            let variants = [
                ButtonVariant::Standard,
                ButtonVariant::Primary,
                ButtonVariant::Secondary,
                ButtonVariant::Destructive,
                ButtonVariant::Outlined,
                ButtonVariant::Flat,
                ButtonVariant::Glass,
                ButtonVariant::Link,
            ];
            let shapes = [
                ButtonShape::Default,
                ButtonShape::Pill,
                ButtonShape::Circle,
                ButtonShape::Square,
            ];
            variants
                .into_iter()
                .flat_map(|variant| {
                    shapes
                        .into_iter()
                        .map(move |shape| ButtonKind { variant, shape })
                })
                .collect()
        }
    }
    impl Kinds for InputVariant {
        fn all() -> Vec<Self> {
            vec![
                InputVariant::Standard,
                InputVariant::Outlined,
                InputVariant::Filled,
                InputVariant::Search,
                InputVariant::Borderless,
            ]
        }
    }
    impl Kinds for TabVariant {
        fn all() -> Vec<Self> {
            vec![
                TabVariant::Standard,
                TabVariant::Document,
                TabVariant::Pill,
                TabVariant::Segmented,
            ]
        }
    }
    impl Kinds for ListKind {
        fn all() -> Vec<Self> {
            let variants = [
                ListVariant::Plain,
                ListVariant::InsetGrouped,
                ListVariant::Sidebar,
                ListVariant::Table,
            ];
            variants
                .into_iter()
                .flat_map(|variant| {
                    [false, true]
                        .into_iter()
                        .map(move |alternate| ListKind { variant, alternate })
                })
                .collect()
        }
    }
    impl Kinds for StatusKind {
        fn all() -> Vec<Self> {
            vec![
                StatusKind::Error,
                StatusKind::Warning,
                StatusKind::Success,
                StatusKind::Information,
            ]
        }
    }
    const SIZES: [ControlSize; 5] = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
        ControlSize::ExtraLarge,
    ];

    type Asked = (WidgetState, GroupPosition, Orientation);
    type Each<'a> = &'a mut dyn FnMut(&dyn Debug, PartStyle);
    macro_rules! parts {
        ($($widget:ident . $part:ident : $kind:ty),* $(,)?) => {
            [$((
                concat!(stringify!($widget), ".", stringify!($part)),
                (|r: &ResolvedTheme,
                  (state, position, orientation): Asked,
                  varied: bool,
                  each: Each<'_>| {
                    let plain = StyleQuery::<$kind>::new(state)
                        .position(position)
                        .orientation(orientation);
                    if !varied {
                        each(&"plain", r.$widget.$part(plain));
                        return;
                    }
                    for kind in <$kind as Kinds>::all() {
                        for size in SIZES {
                            let query = plain.size(size).variant(kind);
                            each(&(kind, size), r.$widget.$part(query));
                        }
                    }
                }) as fn(&ResolvedTheme, Asked, bool, Each<'_>),
            )),*]
        };
    }
    let asked = parts![
        button.body: ButtonKind,
        input.field: InputVariant,
        text_area.field: InputVariant,
        checkbox.indicator: (),
        checkbox.container: (),
        radio.indicator: (),
        radio.dot: (),
        radio.container: (),
        switch.track: (),
        switch.thumb: (),
        slider.track: (),
        slider.active_track: (),
        slider.thumb: (),
        slider.tick: (),
        progress_bar.track: (),
        progress_bar.fill: (),
        scrollbar.track: (),
        scrollbar.thumb: (),
        tab.bar: TabVariant,
        tab.tab: TabVariant,
        tab.indicator: TabVariant,
        tab.close_button: TabVariant,
        menu.panel: (),
        menu.item: (),
        menu.separator: (),
        menu_bar.bar: (),
        menu_bar.item: (),
        list.container: ListKind,
        list.row: ListKind,
        list.highlight: ListKind,
        list.header: ListKind,
        list.header_separator: ListKind,
        list.header_rest: ListKind,
        sidebar.container: (),
        sidebar.item: (),
        toolbar.bar: (),
        toolbar.button: (),
        toolbar.separator: (),
        combo_box.field: (),
        combo_box.list: (),
        combo_box.item: (),
        segmented_control.track: (),
        segmented_control.segment: (),
        segmented_control.separator: (),
        expander.container: (),
        expander.header: (),
        card.container: (),
        splitter.handle: (),
        link.container: (),
        group_box.container: (),
        message.container: StatusKind,
        tag.container: (),
        badge.container: StatusKind,
        breadcrumb.container: (),
        breadcrumb.item: (),
    ];
    let fixed = |r: &ResolvedTheme| {
        [
            ("status_bar.bar", r.status_bar.bar.clone()),
            ("status_bar.separator", r.status_bar.separator.clone()),
            ("popover.panel", r.popover.panel.clone()),
            ("popover.arrow", r.popover.arrow.clone()),
            ("dialog.panel", r.dialog.panel.clone()),
            ("tooltip.panel", r.tooltip.panel.clone()),
            ("calendar.year_popup", r.calendar.year_popup.clone()),
        ]
    };
    let exclusive = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ];
    let subsets = |flags: &[WidgetState]| -> Vec<WidgetState> {
        (0..1_usize << flags.len())
            .map(|bits| {
                (flags.iter().enumerate())
                    .filter(|(i, _)| bits & (1 << i) != 0)
                    .fold(WidgetState::NONE, |all, (_, flag)| all | *flag)
            })
            .collect()
    };
    let mut every = Vec::new();
    for others in subsets(&[
        WidgetState::FOCUSED,
        WidgetState::FOCUS_VISIBLE,
        WidgetState::CHECKED,
        WidgetState::SELECTED,
        WidgetState::INDETERMINATE,
        WidgetState::OPEN,
        WidgetState::DEFAULT,
        WidgetState::INVALID,
        WidgetState::READ_ONLY,
        WidgetState::UNFOCUSED_VIEW,
        WidgetState::HOVER_WITHIN,
        WidgetState::VISITED,
    ]) {
        for one in exclusive {
            every.push((one | others, GroupPosition::Single, Orientation::Horizontal));
        }
    }
    // Every variant and size, in the states the presets' rules pair with
    // them: the flags that pick a row's, a button's or a tab's look, in
    // the single position, and the group's positions and orientations.
    let mut varied = Vec::new();
    for others in subsets(&[
        WidgetState::FOCUSED,
        WidgetState::CHECKED,
        WidgetState::SELECTED,
        WidgetState::DEFAULT,
        WidgetState::UNFOCUSED_VIEW,
        WidgetState::HOVER_WITHIN,
        WidgetState::VISITED,
    ]) {
        for one in exclusive {
            varied.push((one | others, GroupPosition::Single, Orientation::Horizontal));
        }
    }
    for others in subsets(&[
        WidgetState::FOCUSED,
        WidgetState::CHECKED,
        WidgetState::SELECTED,
    ]) {
        for one in exclusive {
            for position in [
                GroupPosition::Single,
                GroupPosition::First,
                GroupPosition::Middle,
                GroupPosition::Last,
            ] {
                for orientation in [Orientation::Horizontal, Orientation::Vertical] {
                    varied.push((one | others, position, orientation));
                }
            }
        }
    }
    // How many per-side lines at a rounded corner the sweep met and kept:
    // kde-breeze's selected tab is one (K249).
    let rounded = std::cell::Cell::new(0_usize);
    // A per-side line the part states that its look drops.
    let cut = |part: &PartStyle| -> bool {
        if !part.stated.contains(PartStated::STROKE) {
            return false;
        }
        let Ok(Some(Lines::Sides { .. })) = lines(&part.stroke.prevailing(), "sweep") else {
            return false;
        };
        match Look::of(part, "sweep", None) {
            Ok(look) if !look.draws_line() => true,
            Ok(look) => {
                if look.radii.iter().any(|radius| *radius > 0.0) {
                    rounded.set(rounded.get() + 1);
                }
                false
            }
            Err(_) => false,
        }
    };
    let mut found = Vec::new();
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let scheme = context.scheme;
            for (name, part) in fixed(&r) {
                if cut(&part) {
                    found.push(format!("{preset:?} {scheme:?} {name}"));
                }
            }
            for (name, of) in asked {
                let asks =
                    (every.iter().map(|at| (at, false))).chain(varied.iter().map(|at| (at, true)));
                for (at, varied) in asks {
                    of(&r, *at, varied, &mut |kind, part| {
                        if cut(&part) {
                            found.push(format!("{preset:?} {scheme:?} {name} {at:?} {kind:?}"));
                        }
                    });
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert!(
        rounded.get() > 0,
        "no per-side line at a rounded corner met"
    );
}

/// The renderers a test that compares them runs on: wgpu and tiny-skia,
/// tiny-skia alone where `NT_NO_GPU=1` says the machine has no GPU adapter.
pub(crate) fn both_renderers() -> &'static [&'static str] {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        &["tiny-skia"]
    } else {
        &["wgpu", "tiny-skia"]
    }
}

/// The scales and boxes a ground is checked on below 1: whole boxes at
/// 0.9, 0.75, 0.7, 0.6 and 0.5, none of whose edges falls on a decimal
/// half at 0.7, where the far edge is not stated (kde-more.md K409).
pub(crate) const SPAN_CASES: [(f32, Rectangle); 5] = [
    (
        0.9,
        Rectangle {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 30.0,
        },
    ),
    (
        0.75,
        Rectangle {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 30.0,
        },
    ),
    (
        0.6,
        Rectangle {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 30.0,
        },
    ),
    (
        0.5,
        Rectangle {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 30.0,
        },
    ),
    (
        0.7,
        Rectangle {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 30.0,
        },
    ),
];

/// What a draw paints on a white ground: the device pixels along the
/// middle row and column of its box, and the columns and rows of each that
/// are not the ground, first to end.
pub(crate) struct Painted {
    pub(crate) row: Vec<[u8; 3]>,
    pub(crate) column: Vec<[u8; 3]>,
    pub(crate) xs: Option<(usize, usize)>,
    pub(crate) ys: Option<(usize, usize)>,
}

/// [`Painted`] of `draw` at `scale` on a new renderer of `backend`, on a
/// canvas 80 logical pixels square, read along the middle of `bounds`.
pub(crate) fn painted(
    backend: &str,
    scale: f32,
    bounds: Rectangle,
    draw: impl FnOnce(&mut iced::Renderer),
) -> Result<Painted, String> {
    let mut renderer = renderer_of(backend).ok_or_else(|| {
        format!("no {backend} renderer; NT_NO_GPU=1 leaves wgpu out where no adapter is")
    })?;
    let canvas = Rectangle::with_size(Size::new(80.0, 80.0));
    renderer.reset(canvas);
    draw(&mut renderer);
    // As many device pixels as the canvas has logical ones: tiny-skia's
    // screenshot paints only the first `scale` × its size of them (iced_tiny_skia
    // 0.14.1 `window::compositor::screenshot` hands `draw` the physical size
    // as the damage, which `draw` scales again).
    let side = canvas.width as usize;
    let rgba = renderer.screenshot(Size::new(side as u32, side as u32), scale, Color::WHITE);
    let at = |x: usize, y: usize| {
        let i = (y * side + x) * 4;
        rgba.get(i..i + 3).map_or([0; 3], |p| [p[0], p[1], p[2]])
    };
    let middle = |at: f32, length: f32| ((at + length / 2.0) * scale) as usize;
    let (mx, my) = (
        middle(bounds.x, bounds.width),
        middle(bounds.y, bounds.height),
    );
    // To three pixels past the box.
    let end = |at: f32, length: f32| (((at + length) * scale).ceil() as usize + 3).min(side);
    let row: Vec<[u8; 3]> = (0..end(bounds.x, bounds.width))
        .map(|x| at(x, my))
        .collect();
    let column: Vec<[u8; 3]> = (0..end(bounds.y, bounds.height))
        .map(|y| at(mx, y))
        .collect();
    let reach = |line: &[[u8; 3]]| {
        let first = line.iter().position(|p| *p != [255; 3])?;
        let last = line.iter().rposition(|p| *p != [255; 3])?;
        Some((first, last + 1))
    };
    Ok(Painted {
        xs: reach(&row),
        ys: reach(&column),
        row,
        column,
    })
}

/// `element`, `bounds`'s size, drawn on `renderer` at `bounds`'s place in a
/// window at `scale` under Qt's raster rule ([`window_scale_ruled`]), on a
/// canvas 80 logical pixels square.
fn draw_at(
    renderer: &mut iced::Renderer,
    element: Element<'_, (), Theme, iced::Renderer>,
    bounds: Rectangle,
    scale: f32,
) {
    let canvas = Size::new(80.0, 80.0);
    let padding = iced_core::Padding {
        top: bounds.y,
        left: bounds.x,
        ..iced_core::Padding::ZERO
    };
    let mut element: Element<'_, (), Theme, iced::Renderer> = window_scale_ruled(
        Some(scale),
        Some(RasterRule::QtRaster),
        iced_widget::container(element).padding(padding),
    );
    let mut tree = Tree::new(&element);
    let node =
        element
            .as_widget_mut()
            .layout(&mut tree, renderer, &Limits::new(Size::ZERO, canvas));
    element.as_widget().draw(
        &tree,
        renderer,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &Rectangle::with_size(canvas),
    );
}

/// `element` drawn on `renderer` from `at` in a window at `scale` under
/// Qt's raster rule ([`window_scale_ruled`]), on a canvas 80 logical pixels
/// square, and the box
/// of every node of its layout, the window's first.
fn draw_from(
    renderer: &mut iced::Renderer,
    element: Element<'_, (), Theme, iced::Renderer>,
    at: Point,
    scale: f32,
) -> Vec<Rectangle> {
    fn boxes(layout: Layout<'_>, all: &mut Vec<Rectangle>) {
        all.push(layout.bounds());
        for child in layout.children() {
            boxes(child, all);
        }
    }
    let canvas = Size::new(80.0, 80.0);
    let padding = iced_core::Padding {
        top: at.y,
        left: at.x,
        ..iced_core::Padding::ZERO
    };
    let mut element: Element<'_, (), Theme, iced::Renderer> = window_scale_ruled(
        Some(scale),
        Some(RasterRule::QtRaster),
        iced_widget::container(element).padding(padding),
    );
    let mut tree = Tree::new(&element);
    let node =
        element
            .as_widget_mut()
            .layout(&mut tree, renderer, &Limits::new(Size::ZERO, canvas));
    element.as_widget().draw(
        &tree,
        renderer,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &Rectangle::with_size(canvas),
    );
    let mut all = Vec::new();
    boxes(Layout::new(&node), &mut all);
    all
}

/// Below scale 1 the grounds the crate lays under its own widgets lie on
/// their device span, as every part the painter draws (rule CHILD; the
/// ruling on B2, section 4.1), each drawn through its widget: the fill
/// under [`crate::widgets::pane_grid_lines`]'s grid (one pane, with no
/// `Content::style`) on the box, under kde-breeze, at the five
/// [`SPAN_CASES`]; from
/// each box's corner the track of adwaita's [`crate::widgets::Segmented`]
/// (no gap between its segments) of one label the box's size, on the box
/// it lays out, and kde-breeze's [`crate::radio`]'s dot, selected, read
/// where the drawing differs from the same radio with its dot clear, on the
/// dot's box;
/// on both renderers.
#[test]
fn the_crates_grounds_lie_on_their_span() -> Result<(), String> {
    use iced_widget::pane_grid;
    use native_theme::{Preset, ThemeContext};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let mapped = |e: Unmapped| format!("{e:?}");
    // Segments with a gap between them draw no track, and a chosen one's
    // shadow reaches past it.
    let flat = native_theme::SegmentedControlRule::new()
        .segment(native_theme::PartPatch::new().shadows(None));
    let mut adwaita = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(native_theme::ThemePatch::new().segmented_control(flat))
        .resolve(&ThemeContext::light());
    adwaita.segmented_control.segment_gap = None;
    let track = crate::styles::segmented_control(&adwaita, false).map_err(mapped)?(&Theme::Light);
    if track.background.is_none() {
        return Err("adwaita's track states no fill".to_owned());
    }
    let dot = crate::mapping::radio_look(&r)
        .map_err(mapped)?
        .dot
        .ok_or("kde-breeze states the radio's dot")?
        .0;
    let segmented = |size: Size| -> Result<Element<'_, (), Theme, iced::Renderer>, String> {
        let label = iced_widget::Space::new()
            .width(size.width)
            .height(size.height);
        Ok(
            crate::widgets::Segmented::new(&adwaita, vec![label.into()], 0, |_| ())
                .map_err(mapped)?
                .into(),
        )
    };
    // The radio, selected, through `crate::radio`; without its dot, the same
    // radio laid by `radio_from` with the dot clear.
    let radio = |dotted: bool| {
        let pick = iced_widget::radio("", (), Some(()), |()| ());
        if dotted {
            return crate::radio(&r, pick, true).map_err(mapped);
        }
        let mut look = crate::mapping::radio_look(&r).map_err(mapped)?;
        look.dot = look.dot.map(|(dot, _)| (dot, Color::TRANSPARENT));
        let style = crate::styles::radio(&r).map_err(mapped)?;
        Ok(crate::radio_from(look, style, pick, true))
    };
    // Where `selected` differs from `plain` along the line, first to end.
    let differ = |selected: &[[u8; 3]], plain: &[[u8; 3]]| {
        let differs = |i: &usize| selected.get(*i) != plain.get(*i);
        let first = (0..selected.len()).find(differs)?;
        let last = (0..selected.len()).rev().find(differs)?;
        Some((first, last + 1))
    };
    let mut wrong = Vec::new();
    for &name in both_renderers() {
        for (scale, bounds) in SPAN_CASES {
            let mut boxes = Vec::new();
            let _ = painted(name, scale, bounds, |renderer| {
                if let Ok(element) = segmented(bounds.size()) {
                    boxes = draw_from(renderer, element, bounds.position(), scale);
                }
            })?;
            // The label less what the control lays round it, so the
            // control's box is the case's box where its least size allows.
            let laid = boxes
                .get(1)
                .copied()
                .ok_or(format!("{name} {scale}: no segmented control laid"))?;
            let label = Size::new(
                bounds.width - (laid.width - bounds.width),
                bounds.height - (laid.height - bounds.height),
            );
            let mut boxes = Vec::new();
            let track = painted(name, scale, bounds, |renderer| {
                if let Ok(element) = segmented(label) {
                    boxes = draw_from(renderer, element, bounds.position(), scale);
                }
            })?;
            let track_box = boxes
                .get(1)
                .copied()
                .filter(|laid| laid.position() == bounds.position())
                .ok_or(format!("{name} {scale}: the control not laid at the box"))?;
            let track = if track_box == bounds {
                track
            } else {
                painted(name, scale, track_box, |renderer| {
                    if let Ok(element) = segmented(label) {
                        draw_from(renderer, element, bounds.position(), scale);
                    }
                })?
            };
            let mut boxes = Vec::new();
            let _ = painted(name, scale, bounds, |renderer| {
                if let Ok(element) = radio(true) {
                    boxes = draw_from(renderer, element, bounds.position(), scale);
                }
            })?;
            let dot_box = boxes
                .iter()
                .copied()
                .find(|b| b.width == dot && b.height == dot)
                .ok_or(format!("{name} {scale}: no dot {dot} wide laid"))?;
            let selected = painted(name, scale, dot_box, |renderer| {
                if let Ok(element) = radio(true) {
                    draw_from(renderer, element, bounds.position(), scale);
                }
            })?;
            let plain = painted(name, scale, dot_box, |renderer| {
                if let Ok(element) = radio(false) {
                    draw_from(renderer, element, bounds.position(), scale);
                }
            })?;
            let (state, _) = pane_grid::State::new(());
            let grid: Element<'_, (), Theme, iced::Renderer> = crate::widgets::pane_grid_lines(
                &r,
                iced_widget::PaneGrid::new(&state, |_, _, _| {
                    pane_grid::Content::new(iced_widget::Space::new())
                })
                .width(bounds.width)
                .height(bounds.height),
            )
            .map_err(mapped)?;
            let grid = painted(name, scale, bounds, |renderer| {
                draw_at(renderer, grid, bounds, scale);
            })?;
            let grounds = [
                ("the pane grid's", (grid.xs, grid.ys), bounds),
                ("the segmented track", (track.xs, track.ys), track_box),
                (
                    "the radio's dot",
                    (
                        differ(&selected.row, &plain.row),
                        differ(&selected.column, &plain.column),
                    ),
                    dot_box,
                ),
            ];
            for (ground, painted, on) in grounds {
                let spanned = spans(on, scale);
                if painted != (Some(spanned.0), Some(spanned.1)) {
                    wrong.push(format!(
                        "{name} {scale} {ground}: {:?} x {:?}, span {:?} x {:?}",
                        painted.0, painted.1, spanned.0, spanned.1
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The device span of `bounds` at `scale` on each axis ([`span`]).
pub(crate) fn spans(bounds: Rectangle, scale: f32) -> ((usize, usize), (usize, usize)) {
    let (l, r) = span(bounds.x, bounds.width, scale);
    let (t, b) = span(bounds.y, bounds.height, scale);
    ((l as usize, r as usize), (t as usize, b as usize))
}

/// Below scale 1 the ground of iced's own container under a `styles::*`
/// container style lies where iced puts its quad, not on KDE's device span
/// (the class U row of the public container styles): iced's container
/// (`container::draw_background`, which `Container::draw` calls on its
/// layout's bounds) under [`crate::styles::pane`] (the window's fill;
/// kde-breeze's tool bar states none, K971) fills on wgpu, with
/// iced's `crisp` on, exactly the span at the five [`SPAN_CASES`]; on
/// tiny-skia, at 0.75 on x 10, device column 7 is a blend, neither the
/// ground nor the fill. The same part, drawn by the painter as
/// [`part_box`] draws it, lies on the span at all five on both renderers.
#[test]
fn a_container_styles_ground_lies_where_iced_puts_its_quad() -> Result<(), String> {
    use native_theme::{Preset, ThemeContext};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let style = crate::styles::pane(&r).map_err(|e| format!("{e:?}"))?(&Theme::Light);
    let Some(Background::Color(fill)) = style.background else {
        return Err("the window states no fill".to_owned());
    };
    let look = Look::of_style(
        style.background,
        style.border,
        Arc::from([]),
        LineAlign::Inside,
    );
    let fill = [fill.r, fill.g, fill.b].map(|c| (c * 255.0).round() as u8);
    let (mut found, mut wrong) = (Vec::new(), Vec::new());
    for &name in both_renderers() {
        for (scale, bounds) in SPAN_CASES {
            let (xs, ys) = spans(bounds, scale);
            let iced_own = painted(name, scale, bounds, |renderer| {
                iced_widget::container::draw_background(renderer, &style, bounds);
            })?;
            let ours = painted(name, scale, bounds, |renderer| {
                crate::scale::with_qt_scale(Some(scale), || {
                    crate::scale::with_widget(bounds, || paint_part(renderer, bounds, &look));
                });
            })?;
            found.push(format!(
                "{name} {scale} {bounds:?}: span {xs:?} x {ys:?}; iced {:?} x {:?}, column 7 {:?}; painter {:?} x {:?}",
                iced_own.xs,
                iced_own.ys,
                iced_own.row.get(7),
                ours.xs,
                ours.ys,
            ));
            if (ours.xs, ours.ys) != (Some(xs), Some(ys)) {
                wrong.push(format!("{name} {scale}: the painter's"));
            }
            if name == "wgpu" {
                if (iced_own.xs, iced_own.ys) != (Some(xs), Some(ys)) {
                    wrong.push(format!("{name} {scale}: iced's container"));
                }
            } else if scale == 0.75 {
                let seven = iced_own.row.get(7).copied();
                if !seven.is_some_and(|p| p != [255; 3] && p != fill) {
                    wrong.push(format!("{name} {scale}: column 7 is {seven:?}"));
                }
            }
        }
    }
    println!("{}", found.join("\n"));
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The square looks the cells' first slice is checked on (the ruling on B2
/// below scale 1, section 3.4): light kde-breeze's tab line and fill, a
/// line 2 wide all round, and the tab's line on three sides.
fn square_looks() -> Mapped<Vec<(&'static str, Look)>> {
    let (line, fill) = (
        Color::from_rgb8(0xc6, 0xc8, 0xc9),
        Color::from_rgb8(0xef, 0xf0, 0xf1),
    );
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(ModelColor::new(fill.r, fill.g, fill.b, 1.0));
    part.stated = PartStated::FILL;
    let plain = Look::of(&part, "test", None)?;
    let mut round = plain.clone();
    round.line = Some(Lines::Uniform {
        width: 2.0,
        color: line,
        align: LineAlign::Inside,
    });
    let mut sides = plain;
    sides.line = Some(Lines::Sides {
        widths: [1.0, 1.0, 0.0, 1.0],
        colors: [Some(line), Some(line), None, Some(line)],
        align: LineAlign::Inside,
    });
    Ok(vec![
        ("a line 2 wide all round", round),
        ("a line on three sides", sides),
    ])
}

/// Every device pixel of `look` on `bounds` drawn at `scale` and `opacity`
/// on a white canvas 80 logical pixels square, read 80 device pixels square
/// ([`painted`] says why), and whether it drew in layers.
fn whole_canvas(
    backend: &str,
    scale: f32,
    opacity: f32,
    bounds: Rectangle,
    look: &Look,
) -> Result<(Vec<u8>, bool), String> {
    let mut renderer = renderer_of(backend).ok_or_else(|| format!("no {backend} renderer"))?;
    let canvas = Rectangle::with_size(Size::new(80.0, 80.0));
    renderer.reset(canvas);
    let layered = crate::scale::with_qt_scale(Some(scale), || {
        crate::scale::with_widget(bounds, || {
            crate::opacity::with_opacity(opacity, || {
                paint_part_layered(&mut renderer, bounds, look, canvas)
            })
        })
    });
    Ok((
        renderer.screenshot(Size::new(80, 80), scale, Color::WHITE),
        layered,
    ))
}

/// Below scale 1 a fading square part lies on the device span of the
/// widget its painter states, as its fill at rest does (rule CHILD,
/// [`crate::scale::span`]; the ruling on B2 below scale 1, section 3.3): at
/// the five [`SPAN_CASES`], a
/// part whose sides lie across device pixels, drawn by [`paint_part`] at
/// half its opacity, leaves every pixel round the span, three deep, as the
/// ground was and paints the middle of each of the span's edges, on both
/// renderers.
#[test]
fn below_one_a_fading_square_part_lies_on_its_span() -> Result<(), String> {
    let looks = square_looks().map_err(|e| format!("{e:?}"))?;
    let mut wrong = Vec::new();
    for &backend in both_renderers() {
        for (scale, whole) in SPAN_CASES {
            // Its right and bottom sides a tenth past whole logical pixels,
            // across a device pixel the span leaves out.
            let bounds = Rectangle {
                width: whole.width + 0.1,
                height: whole.height + 0.1,
                ..whole
            };
            for (name, look) in &looks {
                let (rgba, _) = whole_canvas(backend, scale, 0.5, bounds, look)?;
                let (left, right) = crate::scale::span(bounds.x, bounds.width, scale);
                let (top, bottom) = crate::scale::span(bounds.y, bounds.height, scale);
                let (xs, ys) = (left as usize..right as usize, top as usize..bottom as usize);
                let at = |x: usize, y: usize| {
                    let i = (y * 80 + x) * 4;
                    rgba.get(i..i + 3).map(|p| [p[0], p[1], p[2]])
                };
                let (middle_x, middle_y) = ((xs.start + xs.end) / 2, (ys.start + ys.end) / 2);
                let edges = [
                    (xs.start, middle_y),
                    (xs.end - 1, middle_y),
                    (middle_x, ys.start),
                    (middle_x, ys.end - 1),
                ];
                let mut off = Vec::new();
                for y in ys.start.saturating_sub(3)..ys.end + 3 {
                    for x in xs.start.saturating_sub(3)..xs.end + 3 {
                        let inside = xs.contains(&x) && ys.contains(&y);
                        let white = at(x, y) == Some([255; 3]);
                        if (!inside && !white) || (edges.contains(&(x, y)) && white) {
                            off.push((x, y, at(x, y)));
                        }
                    }
                }
                if !off.is_empty() {
                    wrong.push(format!(
                        "{backend} {scale} {name}: span {xs:?} x {ys:?}, {:?}",
                        &off[..off.len().min(6)]
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The cells' first slice (the ruling on B2 below scale 1, section 3.4): a
/// square part drawn at half its opacity at 0.75 and 1.25, on both
/// renderers, is the part at rest at half over the ground on every device
/// pixel, within a step: the inside the fill at half, each lined side's
/// pixel the pixel at rest at half, so the line does not show through the
/// fill; and it opens no layer. Its box lies across device pixels on each
/// side.
#[test]
fn a_square_part_fades_as_its_pixels_at_rest() -> Result<(), String> {
    let looks = square_looks().map_err(|e| format!("{e:?}"))?;
    let fill = [0xef, 0xf0, 0xf1].map(|c: u8| (255.0 + f32::from(c)) / 2.0);
    let bounds = Rectangle::new(Point::new(10.0, 10.3), Size::new(40.1, 30.1));
    let mut wrong = Vec::new();
    for &backend in both_renderers() {
        for scale in [0.75_f32, 1.25] {
            for (name, look) in &looks {
                let (rest, _) = whole_canvas(backend, scale, 1.0, bounds, look)?;
                let (faded, layered) = whole_canvas(backend, scale, 0.5, bounds, look)?;
                if layered {
                    wrong.push(format!("{backend} {scale} {name}: drawn in layers"));
                }
                let mut off = Vec::new();
                // The window's device pixels: below 1 fewer than the 80 read.
                let window = (80.0 * scale) as usize;
                let pixels = rest.chunks(4).zip(faded.chunks(4)).enumerate();
                for (i, (rest, faded)) in pixels.filter(|(i, _)| i % 80 < window && i / 80 < window)
                {
                    for (r, f) in rest.iter().zip(faded).take(3) {
                        let want = (255.0 + f32::from(*r)) / 2.0;
                        if (f32::from(*f) - want).abs() > 1.0 {
                            off.push((i % 80, i / 80, rest.to_vec(), faded.to_vec()));
                            break;
                        }
                    }
                }
                if !off.is_empty() {
                    wrong.push(format!(
                        "{backend} {scale} {name}: {} pixels, {:?}",
                        off.len(),
                        &off[..off.len().min(4)]
                    ));
                }
                let middle = |at: f32, length: f32| ((at + length / 2.0) * scale) as usize;
                let i = (middle(bounds.y, bounds.height) * 80 + middle(bounds.x, bounds.width)) * 4;
                let inside = faded.get(i..i + 3).unwrap_or_default();
                if inside.len() != 3
                    || inside
                        .iter()
                        .zip(fill)
                        .any(|(got, want)| (f32::from(*got) - want).abs() > 1.0)
                {
                    wrong.push(format!("{backend} {scale} {name}: inside {inside:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Review 44's question: where the part painter's own path does not draw
/// a clipped part's uniform line (`qt_part` gives up where core lays
/// nothing for a path or the cells are too many), `stroke` draws its band
/// with its centre at the stated inset at every scale: below 1 the band
/// one device pixel wide ([`band`]), so the box grows by half that band
/// less the inset, not by half the line's own width. At 0.75 a 1 px line
/// at the inset 0 is 4/3 wide, the box 2/3 out; at 1 and 2 half a pixel.
#[test]
fn a_clipped_band_has_its_centre_at_the_inset() {
    let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
    for scale in [0.6_f32, 0.75, 0.9, 1.0, 1.25, 2.0] {
        for inset in [0.0_f32, 0.25] {
            let (width, _) = band(1.0, scale);
            let (grown, _, layer) = crate::scale::with_clip(Some(bounds), || {
                clipped_band(bounds, [0.0; 4], width, Some(inset), scale)
            });
            let what = format!("at {scale}, inset {inset}");
            assert!(layer.is_some(), "{what}: no layer");
            for (outer, edge, inward) in [
                (grown.x, bounds.x, 1.0),
                (grown.y, bounds.y, 1.0),
                (grown.x + grown.width, bounds.x + bounds.width, -1.0),
                (grown.y + grown.height, bounds.y + bounds.height, -1.0),
            ] {
                let centre = outer + inward * width / 2.0;
                assert!(
                    (centre - (edge + inward * inset)).abs() < 1e-4,
                    "{what}: the band's centre {centre} against the edge {edge}"
                );
            }
        }
    }
}
