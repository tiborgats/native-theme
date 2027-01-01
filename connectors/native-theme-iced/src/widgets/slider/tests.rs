use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::key;
use iced_core::time::Instant;
use iced_core::widget::operation::focusable;
use native_theme::{
    MotionPreference, Paint, PartPatch, PartStated, Preset, SliderPatch, SliderRule, ThemeContext,
    ThemePatch, WidgetPatchMap,
};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Timed, Window, assert_between, kde};

mod gtk;
mod rules;

const ID: &str = "slider";
/// A window that holds a horizontal slider 220 long, 20 in from each
/// edge: from 0 to 10, a step moves the handle's centre by 20 px, from 10
/// (kde-breeze's 20 px handle space) to 210.
const WIDE: Size = Size::new(260.0, 80.0);
/// [`WIDE`] turned for a vertical slider.
const TALL: Size = Size::new(80.0, 260.0);

type Ours = Slider<'static, f32, ()>;

/// A slider of `r` from 0 to 10 at `value`, its value kept in `seen` as it
/// changes.
fn slider(r: &ResolvedTheme, value: f32, seen: &Rc<Cell<f32>>) -> Mapped<Ours> {
    let seen = Rc::clone(seen);
    Ok(Slider::new(r, 0.0..=10.0, value, move |v| seen.set(v))?.id(ID))
}

/// `slider` in a container padded 20 on each side.
fn framed(slider: Ours) -> El<'static> {
    iced_widget::container(Element::from(slider))
        .padding(20.0)
        .into()
}

/// The slider's bounds in the window: the container's child.
fn bounds(window: &Window<'_>) -> Option<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .map(|slider| slider.bounds())
}

fn key_event(named: key::Named, repeat: bool) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named),
        modified_key: keyboard::Key::Named(named),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat,
    })
}

fn redraw(window: &mut Window<'_>, cursor: mouse::Cursor) {
    let _ = window.event(
        Event::Window(window::Event::RedrawRequested(Instant::now())),
        cursor,
    );
}

/// `color` laid over the opaque `under`.
fn over(under: Color, color: Color) -> Color {
    let a = color.a;
    Color {
        r: color.r * a + under.r * (1.0 - a),
        g: color.g * a + under.g * (1.0 - a),
        b: color.b * a + under.b * (1.0 - a),
        a: 1.0,
    }
}

/// Whether `pixel` is `color` within `steps` a channel.
fn near(pixel: Option<[u8; 3]>, color: Color, steps: f32) -> bool {
    let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round());
    pixel.is_some_and(|got| {
        got.iter()
            .zip(want)
            .all(|(&got, want)| (f32::from(got) - want).abs() <= steps)
    })
}

/// The fill `part` states.
fn fill(part: &native_theme::PartStyle) -> Result<Color, Box<dyn std::error::Error>> {
    Ok(fill_of(part, "fill")?.ok_or("no fill")?)
}

/// How the test brings the slider into a state.
#[derive(Clone, Copy, Debug)]
enum Put {
    Rest,
    HandleHovered,
    Pressed,
    FocusedByKey,
    Disabled,
}

/// The groove past the handle, the filled part before it and the handle's
/// centre, in each state, are the fills the parts state for its query,
/// each laid over what lies under it; along `orientation`.
fn each_state_draws_the_parts_fills(orientation: Orientation) -> TestResult {
    let r = kde();
    let vertical = orientation == Orientation::Vertical;
    let q = |flags: WidgetState| StyleQuery::new(flags).orientation(orientation);
    for into in [
        Put::Rest,
        Put::HandleHovered,
        Put::Pressed,
        Put::FocusedByKey,
        Put::Disabled,
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut ours = slider(&r, 5.0, &seen)?.enabled(!matches!(into, Put::Disabled));
        if vertical {
            ours = ours.vertical();
        }
        let mut window = Window::new(framed(ours), if vertical { TALL } else { WIDE })?;
        let b = bounds(&window).ok_or("no slider")?;
        let (handle, groove, filled) = if vertical {
            (
                Point::new(b.center_x(), b.y + b.height - 110.0),
                Point::new(b.center_x(), b.y + 40.0),
                Point::new(b.center_x(), b.y + b.height - 40.0),
            )
        } else {
            (
                Point::new(b.x + 110.0, b.center_y()),
                Point::new(b.x + 180.0, b.center_y()),
                Point::new(b.x + 40.0, b.center_y()),
            )
        };
        let cursor = match into {
            Put::HandleHovered => mouse::Cursor::Available(handle),
            Put::Pressed => {
                let at = mouse::Cursor::Available(handle);
                let _ = window.event(
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    at,
                );
                at
            }
            Put::FocusedByKey => {
                let _ = window.event(
                    key_event(key::Named::Tab, false),
                    mouse::Cursor::Unavailable,
                );
                window.operate_chained(focusable::focus_next());
                mouse::Cursor::Unavailable
            }
            Put::Rest | Put::Disabled => mouse::Cursor::Unavailable,
        };
        redraw(&mut window, cursor);
        assert_eq!(seen.get(), 5.0, "{into:?}: the value moved");
        let flags = match into {
            Put::Rest => WidgetState::NONE,
            Put::HandleHovered => WidgetState::HOVER,
            Put::Pressed => WidgetState::PRESSED | WidgetState::FOCUSED,
            Put::FocusedByKey => WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
            Put::Disabled => WidgetState::DISABLED,
        };
        let s = &r.slider;
        let track = over(Color::WHITE, fill(&s.track(q(flags)))?);
        let active = s.active_track(q(flags));
        let filled_colour = if active.stated.contains(PartStated::FILL) && fill(&active)?.a > 0.0 {
            over(track, fill(&active)?)
        } else {
            track
        };
        let thumb = over(Color::WHITE, fill(&s.thumb(q(flags)))?);
        let shot = window.shot(1.0);
        let pixel = |p: Point| window.pixel(&shot, 1.0, p.x as u32, p.y as u32);
        assert!(
            near(pixel(groove), track, 2.0),
            "{into:?} {orientation:?}: groove {:?}",
            pixel(groove)
        );
        assert!(
            near(pixel(filled), filled_colour, 2.0),
            "{into:?} {orientation:?}: filled part {:?}",
            pixel(filled)
        );
        assert!(
            near(pixel(handle), thumb, 2.0),
            "{into:?} {orientation:?}: handle {:?}",
            pixel(handle)
        );
    }
    Ok(())
}

#[test]
fn each_state_draws_the_parts_fills_horizontal() -> TestResult {
    each_state_draws_the_parts_fills(Orientation::Horizontal)
}

#[test]
fn each_state_draws_the_parts_fills_vertical() -> TestResult {
    each_state_draws_the_parts_fills(Orientation::Vertical)
}

/// On macOS the handle has its shadow in every enabled state, held too, and
/// none while the slider is disabled. Without the state asked the shadow
/// would stay under a disabled handle.
#[test]
fn the_handle_has_the_shadow_of_its_state() -> TestResult {
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            for orientation in [Orientation::Horizontal, Orientation::Vertical] {
                let look = slider_look(&r, orientation)?;
                for parts in look.states.iter().flatten() {
                    assert!(parts.thumb.draws_shadow(), "{preset:?}");
                }
                assert!(!look.disabled.thumb.draws_shadow(), "{preset:?}");
            }
        }
    }
    Ok(())
}

/// The handle's shadow is drawn under it over the groove: one of no blur and
/// 4 more than the handle, 18 across (kde-breeze's), is a ring round it at
/// rest and under the pointer, and a disabled slider whose theme states
/// none has none. Without the code that paints it the pixel is the
/// groove's.
#[test]
fn the_handles_shadow_lies_round_it() -> TestResult {
    let ring = native_theme::ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur: 0.0,
        spread: 4.0,
        color: native_theme::Color::new(1.0, 0.0, 0.0, 1.0),
        inset: false,
    };
    let thumb = |layers| SliderRule::new().thumb(PartPatch::new().shadows(layers));
    let patch = ThemePatch::new()
        .slider(thumb(Some([ring].into())))
        .slider(thumb(None).states(WidgetState::DISABLED));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for (enabled, pointer) in [(true, false), (true, true), (false, false)] {
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?.enabled(enabled)), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let centre = Point::new(b.x + 110.0, b.center_y());
        let cursor = if pointer {
            mouse::Cursor::Available(centre)
        } else {
            mouse::Cursor::Unavailable
        };
        redraw(&mut window, cursor);
        let shot = window.shot(1.0);
        // 11 to 12 from the centre, on the groove's row.
        let beside = window.pixel(&shot, 1.0, centre.x as u32 - 12, centre.y as u32);
        let red = Color::from_rgb(1.0, 0.0, 0.0);
        let what = format!("enabled {enabled}, pointer {pointer}: {beside:?}");
        assert_eq!(near(beside, red, 2.0), enabled, "{what}");
    }
    Ok(())
}

/// The handle's outline is the part's stroke for its state: hovered only
/// while the pointer is over the handle, not over the groove beside it
/// (Breeze's `handleActive`); a disabled slider takes the disabled one.
#[test]
fn the_handle_is_hovered_over_the_handle_alone() -> TestResult {
    let r = kde();
    let outline = |flags: WidgetState| -> Result<Color, Box<dyn std::error::Error>> {
        match r.slider.thumb(flags).stroke {
            native_theme::Stroke::Uniform { color, .. } => {
                Ok(over(fill(&r.slider.thumb(flags))?, to_color(color)))
            }
            _ => Err("no uniform outline".into()),
        }
    };
    let rest = outline(WidgetState::NONE)?;
    let hovered = outline(WidgetState::HOVER)?;
    // How far `pixel` is from `color`, the largest channel's difference.
    let off = |pixel: Option<[u8; 3]>, color: Color| -> f32 {
        let want = [color.r, color.g, color.b].map(|c| c * 255.0);
        pixel.map_or(f32::INFINITY, |got| {
            got.iter()
                .zip(want)
                .map(|(&got, want)| (f32::from(got) - want).abs())
                .fold(0.0, f32::max)
        })
    };
    for (cursor_at, want, other) in [
        (110.0, hovered, rest),
        (180.0, rest, hovered),
        (-1.0, rest, hovered),
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let cursor = if cursor_at < 0.0 {
            mouse::Cursor::Unavailable
        } else {
            mouse::Cursor::Available(Point::new(b.x + cursor_at, b.center_y()))
        };
        redraw(&mut window, cursor);
        let shot = window.shot(1.0);
        // The outline's pixel left of the handle's centre on its row, which
        // the round outline covers nearly whole.
        let edge = window.pixel(&shot, 1.0, (b.x + 110.0 - 9.0) as u32, b.center_y() as u32);
        assert!(
            off(edge, want) < off(edge, other),
            "cursor at {cursor_at}: {edge:?}"
        );
    }
    Ok(())
}

/// Under kde-breeze's `QSlider` the handle takes its hovered look over its
/// whole square box, where a press holds it, at the corners outside the
/// round knob too, and is at rest 1 outside the box on the groove
/// (`SliderInteraction::QSlider`, "The hover"; kde-more.md K1113, K1114).
/// From 0 to 10 at 5 the handle's centre is 110 along the slider: the box
/// from 100 to 120 along it and 0 to 20 across, the knob 1 inside it; read
/// on the outline's pixel left of the knob's centre, as
/// [`the_handle_is_hovered_over_the_handle_alone`] reads it.
#[test]
fn the_handle_is_hovered_over_its_whole_box_as_k1113_reads() -> TestResult {
    let r = kde();
    let outline = |flags: WidgetState| -> Result<Color, Box<dyn std::error::Error>> {
        match r.slider.thumb(flags).stroke {
            native_theme::Stroke::Uniform { color, .. } => {
                Ok(over(fill(&r.slider.thumb(flags))?, to_color(color)))
            }
            _ => Err("no uniform outline".into()),
        }
    };
    let rest = outline(WidgetState::NONE)?;
    let hovered = outline(WidgetState::HOVER)?;
    // How far `pixel` is from `color`, the largest channel's difference.
    let off = |pixel: Option<[u8; 3]>, color: Color| -> f32 {
        let want = [color.r, color.g, color.b].map(|c| c * 255.0);
        pixel.map_or(f32::INFINITY, |got| {
            got.iter()
                .zip(want)
                .map(|(&got, want)| (f32::from(got) - want).abs())
                .fold(0.0, f32::max)
        })
    };
    for (along, across, want, other) in [
        (100.5, 0.5, hovered, rest),
        (119.5, 0.5, hovered, rest),
        (100.5, 19.5, hovered, rest),
        (119.5, 19.5, hovered, rest),
        (99.5, 10.0, rest, hovered),
        (120.5, 10.0, rest, hovered),
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let cursor = mouse::Cursor::Available(Point::new(b.x + along, b.y + across));
        redraw(&mut window, cursor);
        let shot = window.shot(1.0);
        let edge = window.pixel(&shot, 1.0, (b.x + 110.0 - 9.0) as u32, b.center_y() as u32);
        assert!(
            off(edge, want) < off(edge, other),
            "pointer at ({along}, {across}): {edge:?}"
        );
    }
    Ok(())
}

/// Without `QSlider` (kde-breeze with no `slider.interaction`), the handle
/// keeps its drawn hit: at a corner of its square box, outside the knob, it
/// is at rest; over the knob's middle, hovered.
#[test]
fn without_qslider_the_handle_keeps_its_drawn_hit() -> TestResult {
    let mut r = kde();
    r.slider.interaction = None;
    let outline = |flags: WidgetState| -> Result<Color, Box<dyn std::error::Error>> {
        match r.slider.thumb(flags).stroke {
            native_theme::Stroke::Uniform { color, .. } => {
                Ok(over(fill(&r.slider.thumb(flags))?, to_color(color)))
            }
            _ => Err("no uniform outline".into()),
        }
    };
    let rest = outline(WidgetState::NONE)?;
    let hovered = outline(WidgetState::HOVER)?;
    let off = |pixel: Option<[u8; 3]>, color: Color| -> f32 {
        let want = [color.r, color.g, color.b].map(|c| c * 255.0);
        pixel.map_or(f32::INFINITY, |got| {
            got.iter()
                .zip(want)
                .map(|(&got, want)| (f32::from(got) - want).abs())
                .fold(0.0, f32::max)
        })
    };
    for (along, across, want, other) in [
        (100.5, 0.5, rest, hovered),
        (119.5, 19.5, rest, hovered),
        (110.0, 10.0, hovered, rest),
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let cursor = mouse::Cursor::Available(Point::new(b.x + along, b.y + across));
        redraw(&mut window, cursor);
        let shot = window.shot(1.0);
        let edge = window.pixel(&shot, 1.0, (b.x + 110.0 - 9.0) as u32, b.center_y() as u32);
        assert!(
            off(edge, want) < off(edge, other),
            "pointer at ({along}, {across}): {edge:?}"
        );
    }
    Ok(())
}

/// The ring round the handle shows for a focus by a key and not for a
/// focus by a press (`focus_ring.trigger` keyboard-only in `kde-breeze`).
#[test]
fn the_ring_shows_round_the_handle_for_a_focus_by_key() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let look = slider_look(&r, Orientation::Horizontal)?;
    let [whole, handle] = look.rings;
    assert_eq!(whole, (None, None), "kde-breeze states the handle's focus");
    let ring = handle.1.ok_or("no ring at FOCUS_VISIBLE")?;
    let shots = |by_key: bool| -> Result<[Option<[u8; 3]>; 2], Box<dyn std::error::Error>> {
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let handle = Point::new(b.x + 110.0, b.center_y());
        if by_key {
            let _ = window.event(
                key_event(key::Named::Tab, false),
                mouse::Cursor::Unavailable,
            );
            window.operate_chained(focusable::focus_next());
        } else {
            let at = mouse::Cursor::Available(handle);
            let _ = window.event(
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                at,
            );
            let _ = window.event(
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                at,
            );
        }
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        // Above the handle, past its outline, within the band.
        let band = window.pixel(&shot, 1.0, handle.x as u32, (handle.y - 10.0) as u32);
        let unfocused = {
            let mut plain = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
            redraw(&mut plain, mouse::Cursor::Unavailable);
            let shot = plain.shot(1.0);
            plain.pixel(&shot, 1.0, handle.x as u32, (handle.y - 10.0) as u32)
        };
        Ok([band, unfocused])
    };
    let [keyed, unfocused] = shots(true)?;
    assert!(
        near(keyed, over(Color::WHITE, ring.color), 3.0),
        "by key: {keyed:?}"
    );
    let [pressed, _] = shots(false)?;
    assert_eq!(pressed, unfocused, "a press shows no ring");
    Ok(())
}

/// Marks at 0, 5 and 10 below the groove of a slider at 5: one under each
/// value at the handle's centre, `slider.tick_length` long from one free
/// row under the groove (`slider.tick`'s margin), those up to the value in
/// `slider.tick(CHECKED)`'s fill, the last in `slider.tick`'s; and the
/// slider grows by what they reach beyond the handle.
#[test]
fn a_mark_under_each_value_at_the_handles_centre() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let ours = slider(&r, 5.0, &seen)?.ticks([0.0, 5.0, 10.0], TickSide::Below);
    let mut window = Window::new(framed(ours), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let groove = r
        .slider
        .track(StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal))
        .min_size[1]
        .ok_or("no groove")?;
    let thumb = r.slider.thumb(WidgetState::NONE);
    let space = thumb.min_size[1].ok_or("no handle")? + thumb.margin.top + thumb.margin.bottom;
    let tick = r
        .slider
        .tick(StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal));
    let reach = groove / 2.0 + tick.margin.top + r.slider.tick_length + tick.margin.bottom;
    assert_eq!(b.height, space / 2.0 + reach);
    redraw(&mut window, mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    let centre = b.y + space / 2.0;
    let first = centre + groove / 2.0 + tick.margin.top;
    let passed = fill(&r.slider.tick(WidgetState::CHECKED))?;
    let ahead = fill(&r.slider.tick(WidgetState::NONE))?;
    let last = first + r.slider.tick_length - 1.0;
    // The handle at 5 covers the top of the mark under it, as Breeze's
    // handle, drawn after the marks, does; its last row shows.
    for (at, colour, whole) in [
        (10.0, passed, true),
        (110.0, passed, false),
        (210.0, ahead, true),
    ] {
        let x = b.x + at;
        let marked: Vec<u32> = ((x - 2.0) as u32..=(x + 2.0) as u32)
            .filter(|&px| {
                near(
                    window.pixel(&shot, 1.0, px, last as u32),
                    over(Color::WHITE, colour),
                    2.0,
                )
            })
            .collect();
        assert_eq!(marked, [x as u32], "one column marked at {at}");
        if !whole {
            continue;
        }
        let column = marked.first().copied().ok_or("no column")?;
        let rows: Vec<u32> = (b.y as u32..(b.y + b.height) as u32)
            .filter(|&y| {
                near(
                    window.pixel(&shot, 1.0, column, y),
                    over(Color::WHITE, colour),
                    2.0,
                )
            })
            .collect();
        assert_eq!(
            rows,
            (first as u32..(first + r.slider.tick_length) as u32).collect::<Vec<_>>(),
            "the mark at {at}"
        );
    }
    Ok(())
}

/// A renderer that draws nothing and keeps the bounds of each quad.
#[derive(Default)]
struct Quads(Vec<Rectangle>);

impl iced_core::Renderer for Quads {
    fn start_layer(&mut self, _: Rectangle) {}

    fn end_layer(&mut self) {}

    fn start_transformation(&mut self, _: iced_core::Transformation) {}

    fn end_transformation(&mut self) {}

    fn fill_quad(&mut self, quad: renderer::Quad, _: impl Into<iced_core::Background>) {
        self.0.push(quad.bounds);
    }

    fn reset(&mut self, _: Rectangle) {}

    fn allocate_image(
        &mut self,
        _: &iced_core::image::Handle,
        _: impl FnOnce(Result<iced_core::image::Allocation, iced_core::image::Error>) + Send + 'static,
    ) {
    }
}

/// A mark at a centre between two device pixels starts on a whole device
/// pixel where the theme states `layout.raster_rule` `QtRaster`
/// (kde-breeze, K130): at a scale of 1.25 its centre less half its width
/// in whole pixels, rounded; else at its centre less half its width, as it
/// falls, a quad the renderer snaps as iced its own. The groove is drawn
/// over the marks under `QtRaster` alone, as Breeze draws it (K428), else
/// under them.
#[test]
fn marks_start_on_whole_pixels_under_qts_raster_alone() -> TestResult {
    const SCALE: f32 = 1.25;
    let mut starts = Vec::new();
    for qt in [true, false] {
        let mut r = kde();
        if !qt {
            r.layout.raster_rule = None;
        }
        let look = slider_look(&r, Orientation::Horizontal)?;
        assert_eq!(look.qt_raster, qt);
        let seen = Rc::new(Cell::new(0.0));
        let ours = slider(&r, 0.0, &seen)?.ticks([3.33], TickSide::Below);
        let mut element: Element<'_, (), Theme, Quads> =
            crate::widgets::window_scale(Some(SCALE), ours);
        let mut tree = Tree::new(&element);
        let mut quads = Quads::default();
        let node = element.as_widget_mut().layout(
            &mut tree,
            &quads,
            &layout::Limits::new(Size::ZERO, WIDE),
        );
        element.as_widget().draw(
            &tree,
            &mut quads,
            &Theme::Light,
            &renderer::Style {
                text_color: iced_core::Color::BLACK,
            },
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &Rectangle::with_size(WIDE),
        );
        let thickness = look.tick_thickness;
        let marks: Vec<(usize, f32)> = (quads.0.iter().enumerate())
            .filter(|(_, quad)| quad.width == thickness && quad.height == r.slider.tick_length)
            .map(|(i, quad)| (i, quad.x))
            .collect();
        let [(drawn, mark)] = marks[..] else {
            return Err(format!("raster rule {qt}: marks {marks:?} in {:?}", quads.0).into());
        };
        let groove = (quads.0.iter())
            .position(|quad| quad.height == look.groove && quad.width > 100.0)
            .ok_or_else(|| format!("raster rule {qt}: no groove in {:?}", quads.0))?;
        // Breeze's groove over the marks; else the marks over the groove.
        assert_eq!(
            drawn < groove,
            qt,
            "raster rule {qt}: mark {drawn}, groove {groove}"
        );
        starts.push(mark);
    }
    let [rounded, unrounded] = starts[..] else {
        return Err(format!("starts {starts:?}").into());
    };
    let thickness = slider_look(&kde(), Orientation::Horizontal)?.tick_thickness;
    let centre = unrounded + thickness / 2.0;
    assert_ne!((centre * SCALE).fract(), 0.0, "a centre between two pixels");
    let want = ((centre * SCALE) - (thickness * SCALE / 2.0).floor()).round() / SCALE;
    assert!(
        (rounded - want).abs() < 1e-4,
        "QtRaster: {rounded}, want {want}"
    );
    assert_ne!(
        (unrounded * SCALE).fract(),
        0.0,
        "None: {unrounded}, as it falls"
    );
    Ok(())
}

/// Below scale 1 a 1 px mark is one device column on floor(scale × x), x
/// the logical column it is drawn on, at alpha scale (rule A; probes P18
/// and P21c, kde-more.md K130; the ruling on scales below 1, part 2,
/// section 4): a slider 380 long, its marks at 10, 46 and 82, on columns 9,
/// 41, 73 at 0.9; 8, 36, 65 at 0.8; 7, 34, 61 at 0.75; 7, 32, 57 at 0.7; 6,
/// 27, 49 at 0.6; 5, 23, 41 at 0.5; 4, 18, 32 at 0.4, drawn.
#[test]
fn marks_below_a_pixel_lie_on_the_pixel_that_holds_them() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let groove = r
        .slider
        .track(StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal))
        .min_size[1]
        .ok_or("no groove")?;
    let thumb = r.slider.thumb(WidgetState::NONE);
    let space = thumb.min_size[1].ok_or("no handle")? + thumb.margin.top + thumb.margin.bottom;
    let tick = r
        .slider
        .tick(StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal));
    let middle = space / 2.0 + groove / 2.0 + tick.margin.top + r.slider.tick_length / 2.0;
    let passed = fill(&r.slider.tick(WidgetState::CHECKED))?;
    for (scale, columns) in [
        (0.9_f32, [9_u32, 41, 73]),
        (0.8, [8, 36, 65]),
        (0.75, [7, 34, 61]),
        (0.7, [7, 32, 57]),
        (0.6, [6, 27, 49]),
        (0.5, [5, 23, 41]),
        (0.4, [4, 18, 32]),
    ] {
        let ours = slider(&r, 5.0, &seen)?.ticks([0.0, 1.0, 2.0], TickSide::Below);
        let size = Size::new(380.0, 80.0);
        let mut window = Window::new(
            crate::widgets::window_scale_ruled(
                Some(scale),
                r.layout.raster_rule,
                Element::from(ours),
            ),
            size,
        )?;
        redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(scale);
        let row = (middle * scale) as u32;
        let marked: Vec<u32> = (0..(size.width * scale) as u32 / 2)
            .filter(|&x| {
                near(
                    window.pixel(&shot, scale, x, row),
                    over(Color::WHITE, passed.scale_alpha(scale)),
                    2.0,
                )
            })
            .collect();
        assert_eq!(marked, columns, "at {scale}");
    }
    Ok(())
}

/// Below scale 1 a 1 px mark runs across the slider over the device pixels
/// from floor(s × u0) to floor(s × u1), u0 and u1 its first and last pixel
/// at scale 1 in the window, cut to the slider's device span, the groove
/// laid over it: probe F4's readings (K428; the third amendment on scales
/// below 1, item 4) of a slider 200 long at (13, 13) and at (10, 10) from
/// 0 to 100 with a mark every 20, at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5,
/// horizontal and vertical, the rows of the mark at 82 counted from the
/// span's first: below, above and on both sides.
#[test]
fn marks_below_a_pixel_end_where_qts_pen_ends_them() -> TestResult {
    type Rows = [(u32, u32); 2];
    // (scale, at, [below, above], both: before the groove, after it)
    let read: [(f32, f32, Rows, Rows); 12] = [
        (0.9, 13.0, [(12, 19), (0, 6)], [(0, 6), (15, 22)]),
        (0.9, 10.0, [(12, 19), (0, 6)], [(0, 7), (15, 22)]),
        (0.8, 13.0, [(11, 18), (0, 6)], [(0, 6), (14, 20)]),
        (0.8, 10.0, [(11, 17), (0, 5)], [(0, 6), (13, 20)]),
        (0.75, 13.0, [(10, 16), (0, 5)], [(0, 5), (12, 18)]),
        (0.75, 10.0, [(10, 16), (0, 4)], [(0, 5), (12, 18)]),
        (0.7, 13.0, [(10, 15), (0, 5)], [(0, 5), (12, 17)]),
        (0.7, 10.0, [(10, 15), (0, 4)], [(0, 5), (12, 17)]),
        (0.6, 13.0, [(8, 13), (0, 4)], [(0, 4), (10, 14)]),
        (0.6, 10.0, [(8, 13), (0, 4)], [(0, 4), (10, 15)]),
        (0.5, 13.0, [(7, 10), (0, 2)], [(0, 3), (8, 12)]),
        (0.5, 10.0, [(7, 11), (0, 3)], [(0, 3), (9, 12)]),
    ];
    let r = kde();
    let passed = fill(&r.slider.tick(WidgetState::CHECKED))?;
    let mut misses = Vec::new();
    for (scale, at, [below, above], both) in read {
        let cases = [
            (TickSide::Below, vec![below]),
            (TickSide::Above, vec![above]),
            (TickSide::Both, both.to_vec()),
        ];
        for (side, rows) in cases {
            for vertical in [false, true] {
                let seen = Rc::new(Cell::new(100.0));
                let into = Rc::clone(&seen);
                let mut ours = Slider::new(&r, 0.0..=100.0, 100.0_f32, move |v| into.set(v))?
                    .id(ID)
                    .ticks([0.0, 20.0, 40.0, 60.0, 80.0, 100.0], side);
                if vertical {
                    ours = ours.vertical();
                }
                let long = Length::Fixed(at + 200.0);
                let placed =
                    iced_widget::container(Element::from(ours)).padding(iced_core::Padding {
                        top: at,
                        left: at,
                        right: 0.0,
                        bottom: 0.0,
                    });
                let placed: El<'static> = if vertical {
                    placed.height(long).into()
                } else {
                    placed.width(long).into()
                };
                // iced_tiny_skia 0.14.1's `screenshot` draws its physical
                // size times the scale again: below 1 only that much of the
                // window is drawn.
                let size = Size::new(440.0, 440.0);
                let ruled =
                    crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, placed);
                let mut window = Window::new(ruled, size)?;
                redraw(&mut window, mouse::Cursor::Unavailable);
                let shot = window.shot(scale);
                let s = f64::from(scale);
                let origin = (s * f64::from(at)).round() as u32;
                // The mark at 82 from the start: its column (row) at scale 1.
                let drawn = if vertical {
                    at + 200.0 - 82.0
                } else {
                    at + 82.0
                };
                let line = (s * f64::from(drawn)).floor() as u32;
                let colour = over(Color::WHITE, passed.scale_alpha(scale));
                let marked: Vec<u32> = (origin..origin + 40)
                    .filter(|&over| {
                        let (x, y) = if vertical { (over, line) } else { (line, over) };
                        near(window.pixel(&shot, scale, x, y), colour, 2.0)
                    })
                    .map(|over| over - origin)
                    .collect();
                let want: Vec<u32> = rows
                    .iter()
                    .flat_map(|(first, last)| *first..=*last)
                    .collect();
                if marked != want {
                    misses.push(format!(
                        "{side:?} at {at}, {scale}, vertical {vertical}: {marked:?}, KDE {want:?}"
                    ));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// Marks above the groove grow the slider as much as marks below, both
/// sides grow it on both, and a value outside the range or not finite is
/// left out: no mark, the slider as without marks.
#[test]
fn marks_on_each_side_and_none_outside_the_range() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let height = |ours: Ours| -> Result<f32, Box<dyn std::error::Error>> {
        let window = Window::new(framed(ours), WIDE)?;
        Ok(bounds(&window).ok_or("no slider")?.height)
    };
    let below = height(slider(&r, 5.0, &seen)?.ticks([5.0], TickSide::Below))?;
    let above = height(slider(&r, 5.0, &seen)?.ticks([5.0], TickSide::Above))?;
    let both = height(slider(&r, 5.0, &seen)?.ticks([5.0], TickSide::Both))?;
    let none = height(slider(&r, 5.0, &seen)?)?;
    let outside = height(
        slider(&r, 5.0, &seen)?.ticks([-1.0, 11.0, f32::NAN, f32::INFINITY], TickSide::Both),
    )?;
    assert_eq!(outside, none);
    assert_eq!(above, below);
    assert_eq!(both - none, 2.0 * (below - none));
    Ok(())
}

/// What a pixel of a slider in a shot is: a mark's colour up to the value
/// or past it, or another.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seen {
    Passed,
    Ahead,
    Other,
}

/// kde-more.md K130's measured rows, a slider 200 long from 0 to 100 at 50
/// with a mark every 20 (offscreen Breeze 6.8.4): 20 across without marks,
/// 23 with marks on one side, 26 with both; the groove's rows 7 to 12
/// (none, below), 9 to 14 (above alone), 10 to 15 (both); the marks 9 long
/// from one free row beside the groove, above alone 8 (rows 0 to 7, the
/// widget's edge cutting the ninth); the marks at 10, 46, 82, 118, 154 and
/// 190, the end ones under the handle's centre at each end, 10 inside, and
/// the handle 18 across, 1 inside its space of 20. Vertical: the same
/// transposed, the passed marks the lower ones.
fn breeze_s_measured_rows(orientation: Orientation) -> TestResult {
    let r = kde();
    let vertical = orientation == Orientation::Vertical;
    let passed = over(Color::WHITE, fill(&r.slider.tick(WidgetState::CHECKED))?);
    let ahead = over(Color::WHITE, fill(&r.slider.tick(WidgetState::NONE))?);
    let marks = [10_u32, 46, 82, 118, 154, 190];
    // The marks' side, the slider across, the groove's first and last row,
    // the marks' rows, and the handle space's first row.
    type Case = (Option<TickSide>, f32, [u32; 2], Vec<u32>, f32);
    let cases: [Case; 4] = [
        (None, 20.0, [7, 12], Vec::new(), 0.0),
        (
            Some(TickSide::Below),
            23.0,
            [7, 12],
            (14..=22).collect(),
            0.0,
        ),
        (Some(TickSide::Above), 23.0, [9, 14], (0..=7).collect(), 2.0),
        (
            Some(TickSide::Both),
            26.0,
            [10, 15],
            (0..=8).chain(17..=25).collect(),
            3.0,
        ),
    ];
    for (side, across, groove, mark_rows, space_top) in cases {
        let seen = Rc::new(Cell::new(50.0));
        let build = || -> Mapped<Ours> {
            let into = Rc::clone(&seen);
            let mut ours = Slider::new(&r, 0.0..=100.0, 50.0_f32, move |v| into.set(v))?.id(ID);
            if let Some(side) = side {
                ours = ours.ticks([0.0, 20.0, 40.0, 60.0, 80.0, 100.0], side);
            }
            Ok(if vertical { ours.vertical() } else { ours })
        };
        let ours = build()?;
        let size = if vertical {
            Size::new(80.0, 240.0)
        } else {
            Size::new(240.0, 80.0)
        };
        let mut window = Window::new(framed(ours), size)?;
        let b = bounds(&window).ok_or("no slider")?;
        let (length, thickness) = if vertical {
            (b.height, b.width)
        } else {
            (b.width, b.height)
        };
        assert_eq!(
            (length, thickness),
            (200.0, across),
            "{side:?} {orientation:?}"
        );
        redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        // The pixel `along` the slider from its left (top) and `over` across
        // it from its top (left).
        let pixel_at = |along: u32, over: u32| {
            let (x, y) = if vertical {
                (b.x as u32 + over, b.y as u32 + along)
            } else {
                (b.x as u32 + along, b.y as u32 + over)
            };
            window.pixel(&shot, 1.0, x, y)
        };
        let seen_at = |along: u32, over: u32| {
            let pixel = pixel_at(along, over);
            if near(pixel, passed, 2.0) {
                Seen::Passed
            } else if near(pixel, ahead, 2.0) {
                Seen::Ahead
            } else {
                Seen::Other
            }
        };
        let rows = 0..across as u32;
        // The rows the groove covers, its line inside them on its first and
        // last row (renderSliderGroove insets the line by 0.5), so the row
        // on either side is the window's. Read past the handle, between two
        // marks: the groove there is not filled.
        let past = if vertical { 64 } else { 136 };
        for outside in [groove[0] - 1, groove[1] + 1] {
            assert!(
                near(pixel_at(past, outside), Color::WHITE, 0.0),
                "the row {outside} beside the groove: {:?}, {side:?} {orientation:?}",
                pixel_at(past, outside)
            );
        }
        let grooved: Vec<u32> = rows
            .clone()
            .filter(|&over| !near(pixel_at(past, over), Color::WHITE, 0.0))
            .collect();
        assert_eq!(
            grooved,
            (groove[0]..=groove[1]).collect::<Vec<_>>(),
            "the groove, {side:?} {orientation:?}: {:?}",
            rows.clone()
                .map(|over| (over, pixel_at(past, over)))
                .collect::<Vec<_>>()
        );
        // The filled part may be in a passed mark's colour: the rows beside
        // the groove.
        let beside_groove = || {
            rows.clone()
                .filter(|over| !(groove[0]..=groove[1]).contains(over))
        };
        for (index, at) in marks.into_iter().enumerate() {
            let is_passed = if vertical { index >= 3 } else { index < 3 };
            let colour = if is_passed { Seen::Passed } else { Seen::Ahead };
            let marked: Vec<u32> = beside_groove()
                .filter(|&over| seen_at(at, over) == colour)
                .collect();
            assert_eq!(
                marked, mark_rows,
                "the mark at {at}, {side:?} {orientation:?}"
            );
            for beside in [at - 1, at + 1] {
                assert!(
                    beside_groove().all(|over| seen_at(beside, over) != colour),
                    "beside the mark at {at}: {beside}, {side:?} {orientation:?}"
                );
            }
        }
        let alone = build()?;
        let handle = alone
            .geometry(b)
            .and_then(|geometry| alone.handle(&geometry))
            .ok_or("no handle")?;
        let (handle_along, handle_over) = if vertical {
            (handle.y - b.y, handle.x - b.x)
        } else {
            (handle.x - b.x, handle.y - b.y)
        };
        assert_eq!(
            (handle_along, handle_over, handle.width, handle.height),
            (91.0, space_top + 1.0, 18.0, 18.0),
            "the handle at 50, {side:?} {orientation:?}"
        );
        for (press, want) in [(10.0, 0.0), (100.0, 50.0), (190.0, 100.0)] {
            let point = if vertical {
                Point::new(b.center_x(), b.y + press)
            } else {
                Point::new(b.x + press, b.center_y())
            };
            // A middle press puts the handle under the pointer (K920).
            let cursor = mouse::Cursor::Available(point);
            let _ = window.event(
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)),
                cursor,
            );
            let _ = window.event(
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Middle)),
                cursor,
            );
            let want = if vertical { 100.0 - want } else { want };
            assert_eq!(
                seen.get(),
                want,
                "a press at {press}, {side:?} {orientation:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn breeze_s_measured_rows_horizontal() -> TestResult {
    breeze_s_measured_rows(Orientation::Horizontal)
}

#[test]
fn breeze_s_measured_rows_vertical() -> TestResult {
    breeze_s_measured_rows(Orientation::Vertical)
}

/// Under `QSlider` the focused slider moves by the single step on the
/// arrows, by the page step on Page Up and Page Down and to its ends on
/// Home and End, a repeat as a press, held to the range; unfocused, it
/// takes no key. iced's `step` and `shift_step` do not set them; unset,
/// they are Qt's 1 and 10.
#[test]
fn keys_move_by_step_page_and_ends() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let ours = (slider(&r, 5.0, &seen)?.step(2.0_f32).shift_step(4.0_f32))
        .single_step(1.0_f32)
        .page_step(3.0_f32);
    let mut window = Window::new(framed(ours), WIDE)?;
    let none = mouse::Cursor::Unavailable;
    let unfocused = window.event(key_event(key::Named::ArrowRight, false), none);
    assert_eq!(unfocused.published, 0);
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    for (named, repeat, want) in [
        (key::Named::ArrowRight, false, 6.0),
        (key::Named::ArrowUp, true, 7.0),
        (key::Named::ArrowLeft, false, 6.0),
        (key::Named::ArrowDown, true, 5.0),
        (key::Named::PageUp, false, 8.0),
        (key::Named::PageUp, true, 10.0),
        (key::Named::PageDown, false, 7.0),
        (key::Named::Home, false, 0.0),
        (key::Named::ArrowLeft, false, 0.0),
        (key::Named::End, false, 10.0),
    ] {
        let _ = window.event(key_event(named, repeat), none);
        assert_eq!(seen.get(), want, "{named:?}");
    }
    let ours = slider(&r, 5.0, &seen)?.step(2.0_f32).shift_step(4.0_f32);
    let mut window = Window::new(framed(ours), WIDE)?;
    window.operate_chained(focusable::focus_next());
    for (named, want) in [
        (key::Named::ArrowRight, 6.0),
        (key::Named::PageDown, 0.0),
        (key::Named::PageUp, 10.0),
    ] {
        let _ = window.event(key_event(named, false), none);
        assert_eq!(seen.get(), want, "Qt's steps: {named:?}");
    }
    Ok(())
}

/// The press or release of `button` at `cursor`.
fn button(button: mouse::Button, pressed: bool) -> Event {
    Event::Mouse(if pressed {
        mouse::Event::ButtonPressed(button)
    } else {
        mouse::Event::ButtonReleased(button)
    })
}

/// The pointer moved to `cursor`'s place.
fn moved(cursor: mouse::Cursor) -> Event {
    Event::Mouse(mouse::Event::CursorMoved {
        position: cursor.position().unwrap_or_default(),
    })
}

/// Under kde-breeze's `QSlider` (K920): a left press on the groove gives
/// the focus and moves the value one page step towards the pointer, and a
/// drag then moves nothing; a left press on the handle holds it where it
/// was taken, the drag moving it by the pointer's way and its release
/// sending `on_release` once; a middle press puts the handle under the
/// pointer and holds it; a right press gives the focus alone; a press
/// elsewhere takes the focus away.
#[test]
fn a_press_and_a_drag_move_the_value_on_the_step() -> TestResult {
    use mouse::Button::{Left, Middle, Right};
    let r = kde();
    assert_eq!(
        r.slider.interaction,
        Some(native_theme::SliderInteraction::QSlider)
    );
    let seen = Rc::new(Cell::new(5.0));
    let ours = slider(&r, 5.0, &seen)?.on_release(()).page_step(2.0_f32);
    let mut window = Window::new(framed(ours), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = |x: f32| mouse::Cursor::Available(Point::new(b.x + x, b.center_y()));
    let press = window.event(button(Left, true), at(52.0));
    assert!(press.captured);
    assert_eq!(seen.get(), 3.0, "one page step towards the pointer");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let _ = window.event(moved(at(171.0)), at(171.0));
    assert_eq!(seen.get(), 3.0, "the groove's press drags nothing");
    let release = window.event(button(Left, false), at(171.0));
    assert_eq!(release.published, 0);

    // The handle at 3 has its centre at 10 + 3 * 20 = 70: taken 4 right of
    // it and moved 80 on, its centre goes to 150, the value 7.
    let ours = slider(&r, 3.0, &seen)?.on_release(());
    let mut window = Window::new(framed(ours), WIDE)?;
    let _ = window.event(button(Left, true), at(74.0));
    assert_eq!(seen.get(), 3.0, "taking the handle moves nothing");
    let _ = window.event(moved(at(154.0)), at(154.0));
    assert_eq!(seen.get(), 7.0);
    let release = window.event(button(Left, false), at(154.0));
    assert_eq!(release.published, 1);

    let ours = slider(&r, 5.0, &seen)?.on_release(());
    let mut window = Window::new(framed(ours), WIDE)?;
    let _ = window.event(button(Middle, true), at(52.0));
    assert_eq!(seen.get(), 2.0, "the middle press: under the pointer");
    let _ = window.event(moved(at(171.0)), at(171.0));
    assert_eq!(seen.get(), 8.0);
    let release = window.event(button(Middle, false), at(171.0));
    assert_eq!(release.published, 1);

    let ours = slider(&r, 5.0, &seen)?;
    let mut window = Window::new(framed(ours), WIDE)?;
    let right = window.event(button(Right, true), at(52.0));
    assert_eq!(right.published, 0);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let _ = window.event(
        button(Left, true),
        mouse::Cursor::Available(Point::new(1.0, 1.0)),
    );
    assert_eq!(window.focused(), None);
    Ok(())
}

/// Under kde-breeze's `QSlider` a left press anywhere in the handle's
/// square box, its size with `slider.thumb`'s margin on both sides, holds
/// the handle, at its corners outside the 18 px knob drawn too, and 1 and
/// 2 px outside the box along the slider is the groove's page step
/// (kde-more.md K1015: every point of Qt's 20 x 20 rect grabs the knob).
/// From 0 to 100 at 50, the handle's centre is at 10 + 50 * 2 = 110 of
/// the slider's 220: the box from 100 to 120 along it and 0 to 20 across.
#[test]
fn a_press_in_the_handle_s_box_holds_it_as_k1015_reads() -> TestResult {
    use mouse::Button::Left;
    let r = kde();
    let seen = Rc::new(Cell::new(50.0));
    let press_at = |along: f32, over: f32| -> Result<(f32, f32), Box<dyn std::error::Error>> {
        let ours = Slider::new(&r, 0.0..=100.0, 50.0_f32, {
            let seen = Rc::clone(&seen);
            move |v| seen.set(v)
        })?
        .id(ID)
        .page_step(10.0_f32);
        seen.set(50.0);
        let mut window = Window::new(framed(ours), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let at = |along: f32| mouse::Cursor::Available(Point::new(b.x + along, b.y + over));
        let _ = window.event(button(Left, true), at(along));
        let pressed = seen.get();
        let _ = window.event(moved(at(along + 12.0)), at(along + 12.0));
        let dragged = seen.get();
        let _ = window.event(button(Left, false), at(along + 12.0));
        Ok((pressed, dragged))
    };
    for (along, over) in [(100.5, 0.5), (119.5, 0.5), (100.5, 19.5), (119.5, 19.5)] {
        let (pressed, dragged) = press_at(along, over)?;
        assert_eq!(
            pressed, 50.0,
            "a press at the box's corner ({along}, {over})"
        );
        assert_eq!(
            dragged, 56.0,
            "the corner's press holds the handle, 12 px on 6 ({along}, {over})"
        );
    }
    for (along, want) in [(99.5, 40.0), (98.5, 40.0), (120.5, 60.0), (121.5, 60.0)] {
        let (pressed, dragged) = press_at(along, 10.0)?;
        assert_eq!(pressed, want, "a press {along} along, outside the box");
        assert_eq!(dragged, want, "the groove's press drags nothing ({along})");
    }
    Ok(())
}

/// Under kde-breeze's `QSlider` a left press held on the groove moves one
/// page step at once, the next 500 ms later and then one every 50 ms, past
/// the pointer up to the range's end, where it stops; the release stops it
/// (kde-more.md K1033, the coordinator's ruling: Qt's `setRepeatAction`'s
/// 500 and 50 ms; K1014: not stopping at the pointer).
#[test]
fn a_held_press_on_the_groove_repeats_as_k1033_reads() -> TestResult {
    use mouse::Button::Left;
    let r = kde();
    let seen = Rc::new(Cell::new(50.0));
    let build = || -> Mapped<Ours> {
        let into = Rc::clone(&seen);
        Ok(
            Slider::new(&r, 0.0..=100.0, 50.0_f32, move |v| into.set(v))?
                .id(ID)
                .page_step(10.0_f32),
        )
    };
    let mut window = Window::new(framed(build()?), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    // At 190 along, the value 90 under the pointer.
    let at = mouse::Cursor::Available(Point::new(b.x + 190.0, b.center_y()));
    let before = Instant::now();
    let _ = window.event(button(Left, true), at);
    let after = Instant::now();
    assert_eq!(seen.get(), 60.0, "the press's own page step");
    let half = Duration::from_millis(500);
    let start = match window.frame(before, at).asked {
        window::RedrawRequest::At(due) => due - half,
        other => return Err(format!("the first repeat asked {other:?}").into()),
    };
    assert!(
        before <= start && start <= after,
        "the first repeat asked for 500 ms after the press"
    );
    for (ms, want) in [
        (499, 60.0),
        (500, 70.0),
        (549, 70.0),
        (550, 80.0),
        (600, 90.0),
        (650, 100.0),
        (700, 100.0),
    ] {
        let _ = window.frame(start + Duration::from_millis(ms), at);
        assert_eq!(seen.get(), want, "{ms} ms after the press");
    }
    let ended = window.frame(start + Duration::from_millis(750), at);
    assert_eq!(
        ended.asked,
        window::RedrawRequest::Wait,
        "no frame asked once the range's end is reached"
    );

    seen.set(50.0);
    let mut window = Window::new(framed(build()?), WIDE)?;
    let _ = window.event(button(Left, true), at);
    let start = Instant::now();
    let _ = window.frame(start + half, at);
    assert_eq!(seen.get(), 70.0);
    let _ = window.event(button(Left, false), at);
    let _ = window.frame(start + Duration::from_millis(550), at);
    assert_eq!(seen.get(), 70.0, "the release stops the repeat");
    Ok(())
}

/// A press held on the groove whose release comes while the slider is
/// disabled, or while the theme states no `QSlider` (adwaita), repeats no
/// more once it is enabled again or the theme switched back: a frame past
/// 500 ms after the press leaves the value as the press left it.
#[test]
fn a_held_press_released_while_disabled_or_unthemed_repeats_no_more() -> TestResult {
    use mouse::Button::Left;
    let kde = kde();
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let seen = Rc::new(Cell::new(50.0));
    let build = |r: &ResolvedTheme, enabled: bool| -> Mapped<Ours> {
        let into = Rc::clone(&seen);
        Ok(Slider::new(r, 0.0..=100.0, 50.0_f32, move |v| into.set(v))?
            .id(ID)
            .page_step(10.0_f32)
            .enabled(enabled))
    };
    for (between, what) in [((&kde, false), "disabled"), ((&adwaita, true), "adwaita")] {
        seen.set(50.0);
        let mut window = Window::new(framed(build(&kde, true)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let at = mouse::Cursor::Available(Point::new(b.x + 190.0, b.center_y()));
        let _ = window.event(button(Left, true), at);
        let start = Instant::now();
        assert_eq!(seen.get(), 60.0, "{what}: the press's own page step");
        window.rebuild(framed(build(between.0, between.1)?));
        let _ = window.event(button(Left, false), at);
        window.rebuild(framed(build(&kde, true)?));
        let _ = window.frame(start + Duration::from_millis(501), at);
        assert_eq!(
            seen.get(),
            60.0,
            "{what}: the press repeated after its release"
        );
    }
    Ok(())
}

/// A widget 10 high that captures every mouse release, as one that takes
/// the release for itself does.
pub(crate) struct TakesReleases;

impl iced_core::Widget<(), Theme, iced::Renderer> for TakesReleases {
    fn size(&self) -> Size<iced_core::Length> {
        Size::new(iced_core::Length::Fill, iced_core::Length::Fixed(10.0))
    }

    fn layout(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        _renderer: &iced::Renderer,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        iced_core::layout::Node::new(limits.resolve(
            iced_core::Length::Fill,
            iced_core::Length::Fixed(10.0),
            Size::ZERO,
        ))
    }

    fn draw(
        &self,
        _tree: &iced_core::widget::Tree,
        _renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &iced_core::renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }

    fn update(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn iced_core::Clipboard,
        shell: &mut iced_core::Shell<'_, ()>,
        _viewport: &Rectangle,
    ) {
        if let Event::Mouse(mouse::Event::ButtonReleased(_)) = event {
            shell.capture_event();
        }
    }
}

/// A release that another widget captures ends a press held on the groove
/// too, as iced's own slider sees every release: a frame 501 ms after the
/// press leaves the value as the press left it (kde-breeze).
#[test]
fn a_held_press_released_where_another_widget_captures_repeats_no_more() -> TestResult {
    use mouse::Button::Left;
    let r = kde();
    let seen = Rc::new(Cell::new(50.0));
    let into = Rc::clone(&seen);
    let ours: Ours = Slider::new(&r, 0.0..=100.0, 50.0_f32, move |v| into.set(v))?
        .id(ID)
        .page_step(10.0_f32);
    let page: El<'static> = iced_widget::column![Element::new(TakesReleases), framed(ours)].into();
    let mut window = Window::new(page, Size::new(260.0, 100.0))?;
    let b = (Layout::new(&window.node).children().nth(1))
        .and_then(|framed| framed.children().next())
        .map(|slider| slider.bounds())
        .ok_or("no slider")?;
    let at = mouse::Cursor::Available(Point::new(b.x + 190.0, b.center_y()));
    let _ = window.event(button(Left, true), at);
    let start = Instant::now();
    assert_eq!(seen.get(), 60.0, "the press's own page step");
    let released = window.event(button(Left, false), at);
    assert!(released.captured, "the release taken by the widget above");
    let _ = window.frame(start + Duration::from_millis(501), at);
    assert_eq!(seen.get(), 60.0, "the press repeated after its release");
    Ok(())
}

/// A drag of the handle ends at a release another widget captures, as
/// iced's own slider sees every release: `on_release` is sent, and the
/// pointer moved after it moves nothing.
#[test]
fn a_drag_released_where_another_widget_captures_ends() -> TestResult {
    use mouse::Button::Left;
    let r = kde();
    let seen = Rc::new(Cell::new(50.0));
    let into = Rc::clone(&seen);
    let ours: Ours = Slider::new(&r, 0.0..=100.0, 50.0_f32, move |v| into.set(v))?
        .id(ID)
        .page_step(10.0_f32)
        .on_release(());
    let page: El<'static> = iced_widget::column![Element::new(TakesReleases), framed(ours)].into();
    let mut window = Window::new(page, Size::new(260.0, 100.0))?;
    let b = (Layout::new(&window.node).children().nth(1))
        .and_then(|framed| framed.children().next())
        .map(|slider| slider.bounds())
        .ok_or("no slider")?;
    let at = mouse::Cursor::Available(b.center());
    let _ = window.event(moved(at), at);
    let _ = window.event(button(Left, true), at);
    assert_eq!(seen.get(), 50.0, "a press on the handle holds it");
    let released = window.event(button(Left, false), at);
    assert!(released.captured, "the release taken by the widget above");
    assert_eq!(released.published, 1, "on_release sent");
    let away = mouse::Cursor::Available(Point::new(b.x + 220.0, b.center_y()));
    let _ = window.event(moved(away), away);
    assert_eq!(seen.get(), 50.0, "no drag after the release");
    Ok(())
}

/// Under `QSlider` (K919) the wheel over the slider moves it without the
/// focus and gives none: a notch up three single steps, a notch down three
/// back, with Ctrl or Shift one page step; parts of a notch add up in
/// single steps, with Ctrl or Shift too.
#[test]
fn the_wheel_moves_three_steps_a_notch() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let ours = slider(&r, 1.0, &seen)?.page_step(2.0_f32);
    let mut window = Window::new(framed(ours), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let over = mouse::Cursor::Available(b.center());
    let wheel = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        })
    };
    let modifiers = |m: keyboard::Modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(m));
    let turned = window.event(wheel(1.0), over);
    assert!(turned.captured);
    assert_eq!(seen.get(), 4.0, "a notch up");
    assert_eq!(window.focused(), None, "no focus");
    let _ = window.event(wheel(-1.0), over);
    assert_eq!(seen.get(), 1.0, "a notch down");
    let _ = window.event(wheel(0.5), over);
    assert_eq!(seen.get(), 2.0, "half a notch: 1.5 steps, one whole");
    let _ = window.event(wheel(0.5), over);
    assert_eq!(seen.get(), 4.0, "the other half: 3 steps in all");
    for held in [keyboard::Modifiers::CTRL, keyboard::Modifiers::SHIFT] {
        let _ = window.event(modifiers(held), over);
        let _ = window.event(wheel(1.0), over);
        assert_eq!(seen.get(), 6.0, "{held:?}: a page step");
        let _ = window.event(wheel(-1.0), over);
        assert_eq!(seen.get(), 4.0, "{held:?}: a page step back");
        let _ = window.event(wheel(0.25), over);
        assert_eq!(seen.get(), 4.0, "{held:?}: a quarter notch, half a step");
        let _ = window.event(wheel(0.25), over);
        assert_eq!(seen.get(), 5.0, "{held:?}: the other quarter, one step");
        let _ = window.event(wheel(-0.5), over);
        assert_eq!(seen.get(), 4.0, "{held:?}: half a notch back, one step");
    }
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    let _ = window.event(modifiers(keyboard::Modifiers::empty()), away);
    let elsewhere = window.event(wheel(1.0), away);
    assert!(!elsewhere.captured);
    assert_eq!(seen.get(), 4.0);

    // K1013: a sideways notch to the left (winit's x 1, X11's button 6)
    // three single steps down, to the right three up, with Shift a page
    // step; a touchpad's pixels alone move nothing and are not taken.
    let sideways = |x: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x, y: 0.0 },
        })
    };
    for vertical in [false, true] {
        let orientation = if vertical { "vertical" } else { "horizontal" };
        let mut ours = slider(&r, 5.0, &seen)?.page_step(2.0_f32);
        if vertical {
            ours = ours.vertical();
        }
        let mut window = Window::new(framed(ours), if vertical { TALL } else { WIDE })?;
        let over = mouse::Cursor::Available(bounds(&window).ok_or("no slider")?.center());
        assert!(window.event(sideways(1.0), over).captured);
        assert_eq!(seen.get(), 2.0, "{orientation:?}: to the left");
        let _ = window.event(sideways(-1.0), over);
        assert_eq!(seen.get(), 5.0, "{orientation:?}: to the right");
        let _ = window.event(modifiers(keyboard::Modifiers::SHIFT), over);
        let _ = window.event(sideways(1.0), over);
        assert_eq!(seen.get(), 3.0, "{orientation:?}: Shift, a page step");
        let _ = window.event(modifiers(keyboard::Modifiers::empty()), over);
        let pixels = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: 15.0 },
        });
        assert!(!window.event(pixels, over).captured, "{orientation:?}");
        assert_eq!(seen.get(), 3.0, "{orientation:?}: pixels alone");
    }

    // K919 with Qt's page of 10: with Ctrl an angle of 60 moves 5, one of
    // 15 moves 1, a quarter step left over.
    let ours = slider(&r, 1.0, &seen)?;
    let mut window = Window::new(framed(ours), WIDE)?;
    let _ = window.event(modifiers(keyboard::Modifiers::CTRL), over);
    let _ = window.event(wheel(60.0 / 120.0), over);
    assert_eq!(seen.get(), 6.0, "an angle of 60");
    let _ = window.event(wheel(15.0 / 120.0), over);
    assert_eq!(seen.get(), 7.0, "an angle of 15");
    Ok(())
}

/// Where the theme states no `slider.interaction` the slider is
/// iced's own (iced_widget 0.14.2 `src/slider.rs`, `update`): a left press
/// puts the value at the pointer and holds it, giving no focus, a drag
/// follows and the release sends `on_release`; with Ctrl held a press
/// changes nothing (iced's sets a default value); the wheel moves it a step
/// only with Ctrl held, and Up and Down only with the pointer over it; it
/// is no Tab stop and takes no focus; Right, Page Up, Home and End move
/// nothing; a middle press nothing.
#[test]
fn without_an_interaction_the_slider_is_iceds_own() -> TestResult {
    use mouse::Button::{Left, Middle};
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.slider.interaction = None;
    let seen = Rc::new(Cell::new(5.0));
    let ours = slider(&r, 5.0, &seen)?.on_release(());
    let mut window = Window::new(framed(ours), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let geometry = slider(&r, 5.0, &seen)?.geometry(b).ok_or("no geometry")?;
    let [space, _] = slider_look(&r, Orientation::Horizontal)?.space;
    let travel = geometry.length() - space;
    let at = |value: f32| {
        let x = b.x + space / 2.0 + travel * value / 10.0;
        mouse::Cursor::Available(Point::new(x, b.center_y()))
    };
    let press = window.event(button(Left, true), at(2.0));
    assert!(press.captured);
    assert_eq!(seen.get(), 2.0);
    assert_eq!(window.focused(), None, "no focus");
    let _ = window.event(moved(at(8.0)), at(8.0));
    assert_eq!(seen.get(), 8.0);
    let release = window.event(button(Left, false), at(8.0));
    assert_eq!(release.published, 1);

    let ctrl = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    let _ = window.event(ctrl.clone(), at(8.0));
    let pressed = window.event(button(Left, true), at(3.0));
    assert!(pressed.captured);
    assert_eq!(seen.get(), 8.0, "Ctrl: no value at the pointer");
    let _ = window.event(button(Left, false), at(3.0));
    let wheel = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        })
    };
    let _ = window.event(wheel(1.0), at(3.0));
    assert_eq!(seen.get(), 9.0, "Ctrl and the wheel: a step");
    let none = Event::Keyboard(keyboard::Event::ModifiersChanged(
        keyboard::Modifiers::empty(),
    ));
    let _ = window.event(none, at(3.0));
    let plain = window.event(wheel(1.0), at(3.0));
    assert!(!plain.captured, "the wheel alone");
    assert_eq!(seen.get(), 9.0);

    let _ = window.event(key_event(key::Named::ArrowDown, false), at(3.0));
    assert_eq!(seen.get(), 8.0, "Down over it");
    let _ = window.event(key_event(key::Named::ArrowUp, false), at(3.0));
    assert_eq!(seen.get(), 9.0, "Up over it");
    // iced's slider is no Tab stop (iced_widget 0.14.2 `src/slider.rs`).
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), None, "Tab passes it");
    window.operate_chained(focusable::focus(widget::Id::new(ID)));
    assert_eq!(window.focused(), None, "it takes no focus");
    let away = mouse::Cursor::Unavailable;
    for named in [
        key::Named::ArrowUp,
        key::Named::ArrowRight,
        key::Named::PageUp,
        key::Named::Home,
        key::Named::End,
    ] {
        let sent = window.event(key_event(named, false), away);
        assert_eq!(sent.published, 0, "{named:?}");
    }
    let middle = window.event(button(Middle, true), at(3.0));
    assert_eq!(middle.published, 0, "a middle press");
    Ok(())
}

/// A press on a widget before the slider that captures the press, iced's
/// own button above it, still takes the focus from it, so a later key
/// moves nothing.
#[test]
fn a_press_captured_before_the_slider_takes_its_focus() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let above = iced_widget::button(iced_widget::text("Above").size(14.0)).on_press(());
    let column = iced_widget::column![above, Element::from(slider(&r, 5.0, &seen)?)];
    let mut window = Window::new(column.into(), WIDE)?;
    let children: Vec<Rectangle> = Layout::new(&window.node)
        .children()
        .map(|child| child.bounds())
        .collect();
    let [a, b] = children.as_slice() else {
        return Err("two children".into());
    };
    let (a, b) = (*a, *b);
    let press = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let _ = window.event(press(), mouse::Cursor::Available(b.center()));
    let _ = window.event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        mouse::Cursor::Available(b.center()),
    );
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let value = seen.get();
    let captured = window.event(press(), mouse::Cursor::Available(a.center()));
    assert!(captured.captured, "iced's button captures its press");
    assert_eq!(window.focused(), None);
    let _ = window.event(
        key_event(key::Named::End, false),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(seen.get(), value);
    Ok(())
}

/// A disabled slider answers no press, drag or key, is no Tab stop, and
/// drops a focus it held when it was disabled.
#[test]
fn a_disabled_slider_answers_nothing_and_is_no_tab_stop() -> TestResult {
    let r = kde();
    let seen = Rc::new(Cell::new(5.0));
    let mut window = Window::new(framed(slider(&r, 5.0, &seen)?.enabled(false)), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = mouse::Cursor::Available(Point::new(b.x + 52.0, b.center_y()));
    let press = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at,
    );
    assert_eq!((press.published, press.captured), (0, false));
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), None);
    let key = window.event(key_event(key::Named::End, false), at);
    assert_eq!(key.published, 0);

    let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    window.element = framed(slider(&r, 5.0, &seen)?.enabled(false));
    window.tree.diff(&window.element);
    let _ = window.event(
        key_event(key::Named::End, false),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(seen.get(), 5.0);
    let state = state_of::<State>(&window.tree).ok_or("no slider state")?;
    assert!(!state.focus.field, "the disabled slider kept the focus");
    Ok(())
}

/// A mark's thickness is its `min_size` on the slider's axis, width and
/// height on screen (`SliderWidget::tick`): kde-breeze's 1 (K130) is the
/// first for a horizontal slider and the second for a vertical one; with
/// both stated, 3 wide and 2 high, a horizontal mark is 3 thick and a
/// vertical one 2.
#[test]
fn a_mark_s_thickness_is_its_size_on_the_slider_s_axis() -> TestResult {
    use native_theme::Orientation as Axis;
    let r = kde();
    for (axis, at) in [(Axis::Horizontal, 0), (Axis::Vertical, 1)] {
        let size = r
            .slider
            .tick(StyleQuery::new(WidgetState::NONE).orientation(axis))
            .min_size;
        assert_eq!(size.get(at).copied().flatten(), Some(1.0), "{axis:?}");
        assert_eq!(size.get(1 - at).copied().flatten(), None, "{axis:?}");
        assert_eq!(slider_look(&r, axis)?.tick_thickness, 1.0, "{axis:?}");
    }
    let patch =
        [Axis::Horizontal, Axis::Vertical]
            .into_iter()
            .fold(ThemePatch::new(), |patch, axis| {
                patch.slider(
                    SliderRule::new()
                        .orientation(axis)
                        .tick(PartPatch::new().min_size([Some(3.0), Some(2.0)])),
                )
            });
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for (axis, want) in [(Axis::Horizontal, 3.0), (Axis::Vertical, 2.0)] {
        assert_eq!(slider_look(&r, axis)?.tick_thickness, want, "{axis:?}");
    }
    Ok(())
}

/// The theme's dot stands in the middle of the handle, in the handle's state
/// and that state's size, the handle round it; a disabled one stated as at
/// rest fades with the handle under it. Read at rest alone it would keep
/// its size under the pointer.
#[test]
fn the_handles_dot_is_drawn_in_its_state() -> TestResult {
    let dot = |size: f32| {
        PartPatch::new()
            .fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
            .min_size([Some(size); 2])
    };
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().slider(SliderPatch::new().disabled_opacity(0.5)))
        .slider(SliderRule::new().thumb_dot(dot(6.0)))
        .slider(
            SliderRule::new()
                .states(WidgetState::HOVER)
                .thumb_dot(dot(10.0)),
        );
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    let window_colour = to_color(r.colors.window.background.ok_or("no window colour")?);
    for (enabled, hovered, reach, colour) in [
        (true, false, 3, red),
        (true, true, 5, red),
        (
            false,
            false,
            3,
            faded_as_one(window_colour, window_colour, red, 0.5),
        ),
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?.enabled(enabled)), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let centre = b.center();
        let cursor = if hovered {
            mouse::Cursor::Available(centre)
        } else {
            mouse::Cursor::Unavailable
        };
        redraw(&mut window, cursor);
        let shot = window.shot_under(1.0, cursor);
        let (x, y) = (centre.x as u32, centre.y as u32);
        let what = format!("enabled {enabled}, hovered {hovered}");
        let inside = window.pixel(&shot, 1.0, x + reach - 2, y);
        assert!(near(inside, colour, 2.0), "{what}: {inside:?}");
        let outside = window.pixel(&shot, 1.0, x + reach + 1, y);
        assert!(!near(outside, colour, 2.0), "{what}: {outside:?}");
    }
    let silent = slider_look(&kde(), Orientation::Horizontal)?;
    assert!(silent.states.iter().flatten().all(|s| s.dot.is_none()));
    Ok(())
}

/// Where `slider.disabled_opacity` is below 1, a disabled slider whose
/// handle is stated as at rest (adwaita) is faded as one over the window's
/// colour, or over the backdrop it is given, its handle's fill mixed towards
/// it by the opacity; a handle stated another for `DISABLED` (kde-breeze)
/// stays as stated. Without adwaita's shadows, which a disabled handle has
/// one less of.
#[test]
fn a_disabled_slider_fades_over_its_backdrop() -> TestResult {
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().slider(SliderPatch::new().disabled_opacity(0.5)))
        .slider(SliderRule::new().thumb(PartPatch::new().shadows(None)));
    let r = |preset| {
        native_theme::Theme::preset(preset)
            .with_patch(patch.clone())
            .resolve(&ThemeContext::light())
    };
    let seen = Rc::new(Cell::new(5.0));
    let backdrop = Color::from_rgb(0.2, 0.4, 0.6);
    for (preset, given) in [
        (Preset::Adwaita, None),
        (Preset::Adwaita, Some(backdrop)),
        (Preset::KdeBreeze, None),
        (Preset::KdeBreeze, Some(backdrop)),
    ] {
        let r = r(preset);
        let thumb = fill(&r.slider.thumb(WidgetState::DISABLED))?;
        let same = r.slider.thumb(WidgetState::DISABLED) == r.slider.thumb(WidgetState::NONE);
        assert_eq!(same, preset == Preset::Adwaita);
        let window_colour = to_color(r.colors.window.background.ok_or("no window colour")?);
        let under = given.unwrap_or(window_colour);
        let mut ours = slider(&r, 5.0, &seen)?.enabled(false);
        if let Some(given) = given {
            ours = ours.backdrop(given);
        }
        let mut window = Window::new(framed(ours), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        let centre = window.pixel(&shot, 1.0, (b.x + 110.0) as u32, b.center_y() as u32);
        let want = if same {
            faded_as_one(under, under, thumb, 0.5)
        } else {
            thumb
        };
        assert!(
            near(centre, over(Color::WHITE, want), 2.0),
            "{preset:?}, {given:?}: {centre:?}"
        );
    }
    Ok(())
}

/// Marks above the groove alone take `slider.tick_length_above_only`: the
/// slider as large as with marks below, the groove nearer the marks by the
/// length it takes off `slider.tick_length`, the marks of the stated length
/// from the slider's edge. kde-breeze patched to 7: 2 nearer, marks on rows
/// 0 to 6. A preset that leaves it unstated shifts nothing: the groove's
/// centre as far from the far edge as without marks.
#[test]
fn marks_above_alone_take_their_stated_length() -> TestResult {
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().slider(SliderPatch::new().tick_length_above_only(7.0)));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(r.slider.tick_length, 9.0);
    let seen = Rc::new(Cell::new(5.0));
    let ours = slider(&r, 5.0, &seen)?.ticks([0.0, 5.0, 10.0], TickSide::Above);
    let mut window = Window::new(framed(ours), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    assert_eq!(b.height, 23.0);
    let alone = slider(&r, 5.0, &seen)?.ticks([0.0, 5.0, 10.0], TickSide::Above);
    let geometry = alone.geometry(b).ok_or("no geometry")?;
    assert_eq!(geometry.centre, 13.0 - 2.0);
    redraw(&mut window, mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    let passed = over(Color::WHITE, fill(&r.slider.tick(WidgetState::CHECKED))?);
    let marked: Vec<u32> = (0..23)
        .filter(|&over| {
            near(
                window.pixel(&shot, 1.0, b.x as u32 + 10, b.y as u32 + over),
                passed,
                2.0,
            )
        })
        .collect();
    assert_eq!(marked, (0..=6).collect::<Vec<_>>());

    let mut unstated = 0;
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        if r.slider.tick_length_above_only.is_some() || r.slider.tick_length <= 0.0 {
            continue;
        }
        unstated += 1;
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(220.0, 60.0));
        let geometry = |side: Option<TickSide>| -> Result<Geometry, Box<dyn std::error::Error>> {
            let mut ours = slider(&r, 5.0, &seen)?;
            if let Some(side) = side {
                ours = ours.ticks([5.0], side);
            }
            Ok(ours.geometry(bounds).ok_or("no geometry")?)
        };
        let plain = geometry(None)?;
        let above = geometry(Some(TickSide::Above))?;
        assert_eq!(
            above.across - above.centre,
            plain.centre,
            "{preset:?}: no shift"
        );
    }
    assert!(unstated > 0, "a preset leaves the length unstated");
    Ok(())
}

/// kde-breeze with the handle's line blue with the focus and red under the
/// pointer and held, which lie over the focus as Breeze's do, each at the
/// preset's pen at rest, 1.001 (kde.md U52), so only the colour fades.
fn lined(motion: MotionPreference) -> ResolvedTheme {
    let line = |flag: WidgetState, r, g, b| {
        SliderRule::new()
            .states(flag)
            .thumb(
                PartPatch::new().stroke(native_theme::Stroke::uniform_aligned(
                    1.001,
                    native_theme::Color::rgb(r, g, b),
                    native_theme::StrokeAlign::Center,
                )),
            )
    };
    let patch = ThemePatch::new()
        .slider(line(WidgetState::FOCUSED, 0.0, 0.0, 1.0))
        .slider(line(WidgetState::HOVER, 1.0, 0.0, 0.0))
        .slider(line(WidgetState::PRESSED, 1.0, 0.0, 0.0));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_motion(motion))
}

/// A slider in a window whose frames are taken at set times, the pointer on
/// its handle, and the pixel of the handle's line left of that.
type Followed = (Timed<'static>, mouse::Cursor, (u32, u32));

/// A slider at 5 under [`lined`].
fn followed(motion: MotionPreference) -> Result<Followed, Box<dyn std::error::Error>> {
    let r = lined(motion);
    let timed = Timed::new(framed(slider(&r, 5.0, &Rc::new(Cell::new(5.0)))?), WIDE)?;
    let b = bounds(&timed.window).ok_or("no slider")?;
    let handle = Point::new(b.x + 110.0, b.center_y());
    Ok((
        timed,
        mouse::Cursor::Available(handle),
        ((handle.x - 9.0) as u32, handle.y as u32),
    ))
}

/// K195: the handle's line fades both ways over 100 ms, on the pointer and
/// on the focus; while both run the pointer's fade alone is drawn, between
/// the lines of the state now without the pointer and with it.
#[test]
fn the_hover_fade_shows_before_the_focus_fade() -> TestResult {
    let (mut s, over, line) = followed(MotionPreference::Full)?;
    let none = mouse::Cursor::Unavailable;
    let rest = s.at(0, none).px(line);
    assert_eq!(s.at(100, over).px(line), rest, "the fade's start");
    assert!(s.redraw);
    let hovered = s.at(200, over).px(line);
    assert!(!s.redraw, "nothing to draw further");
    let _ = s.at(300, none);
    assert_between(s.at(350, none).px(line), hovered, rest, 0.5, "leaving");

    // The focus, then the pointer on its way: both fades run.
    s.window.focus(ID);
    let _ = s.at(500, none);
    let focused = s.at(600, none).px(line);
    assert!(focused != rest && focused != hovered);
    let (mut s, ..) = followed(MotionPreference::Full)?;
    let _ = s.at(0, none);
    s.window.focus(ID);
    assert_eq!(s.at(500, over).px(line), focused, "without the pointer");
    assert_between(s.at(550, over).px(line), focused, hovered, 0.5, "both");
    assert_eq!(s.at(600, over).px(line), hovered);
    Ok(())
}

/// K1116: with the pointer at a corner of the handle's box, outside the
/// round knob, the hovered line fades in and out over 100 ms as from the
/// knob's centre.
#[test]
fn the_hover_fades_from_a_corner_of_the_box() -> TestResult {
    let (mut s, centre, line) = followed(MotionPreference::Full)?;
    let mouse::Cursor::Available(at) = centre else {
        return Err("no pointer".into());
    };
    let corner = mouse::Cursor::Available(Point::new(at.x - 9.5, at.y - 9.5));
    let none = mouse::Cursor::Unavailable;
    let rest = s.at(0, none).px(line);
    assert_eq!(s.at(100, corner).px(line), rest, "the fade's start");
    assert!(s.redraw, "no fade from the corner");
    let midway = s.at(150, corner).px(line);
    let hovered = s.at(200, corner).px(line);
    assert!(hovered != rest, "no hovered line from the corner");
    assert!(
        midway != rest && midway != hovered,
        "no fade midway from the corner: {midway:?}"
    );
    let _ = s.at(300, none);
    assert_between(s.at(350, none).px(line), hovered, rest, 0.5, "leaving");
    Ok(())
}

/// K206: a held handle keeps the pointer's line, dragged off it too, until
/// the release. The line's outer pixels show a step of the shadow, which a
/// pressed handle has none of.
#[test]
fn a_held_handle_keeps_its_hovered_line() -> TestResult {
    let (mut s, over, line) = followed(MotionPreference::Full)?;
    let none = mouse::Cursor::Unavailable;
    let _ = s.at(0, over);
    let hovered = s.at(100, over).px(line);
    let button = |event| Event::Mouse(event);
    let left = mouse::Button::Left;
    let _ = s
        .window
        .event(button(mouse::Event::ButtonPressed(left)), over);
    assert_between(s.at(200, over).px(line), hovered, hovered, 1.0, "held");
    let _ = s.at(300, none);
    let off = s.at(400, none).px(line);
    assert_between(off, hovered, hovered, 1.0, "dragged off it");
    let _ = s
        .window
        .event(button(mouse::Event::ButtonReleased(left)), none);
    let start = s.at(500, none).px(line);
    assert_between(start, hovered, hovered, 1.0, "the fade's start");
    let focused = s.at(700, none).px(line);
    let off = |(a, b): (u8, u8)| a.abs_diff(b) > 2;
    assert!(focused.into_iter().zip(hovered).any(off), "{focused:?}");
    Ok(())
}

/// Under less motion than `Full` each change is drawn in one frame.
#[test]
fn less_motion_changes_the_handles_line_at_once() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let (mut s, over, line) = followed(MotionPreference::Full)?;
    let rest = s.at(0, none).px(line);
    let _ = s.at(100, over);
    let hovered = s.at(300, over).px(line);
    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let (mut s, over, line) = followed(motion)?;
        assert_eq!(s.at(0, none).px(line), rest);
        assert_eq!(s.at(100, over).px(line), hovered, "{motion:?}");
        assert!(!s.redraw);
        assert_eq!(s.at(200, none).px(line), rest, "{motion:?}");
        assert!(!s.redraw);
    }
    Ok(())
}

/// windows-11's slider is as thick as `slider.container` states it at least,
/// 32, the 22 px handle in its middle, marks or none, so that the ring round
/// the whole slider, 2 inside it above and below, leaves the handle free,
/// at the ends too where it is horizontal. Without the least size read the
/// slider is 22 thick and the ring's two lines cross the handle.
#[test]
fn windows_s_ring_round_the_slider_leaves_the_handle_free() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let seen = Rc::new(Cell::new(0.0));
    for (vertical, value) in [(false, 0.0), (false, 5.0), (false, 10.0), (true, 5.0)] {
        let what = format!("vertical {vertical}, at {value}");
        let ours = || -> Mapped<Ours> {
            let ours = slider(&r, value, &seen)?;
            Ok(if vertical { ours.vertical() } else { ours })
        };
        let window = Window::new(framed(ours()?), if vertical { TALL } else { WIDE })?;
        let b = bounds(&window).ok_or("no slider")?;
        let across = |size: Rectangle| if vertical { size.width } else { size.height };
        assert_eq!(across(b), 32.0, "{what}");

        let marked = ours()?.ticks([5.0], TickSide::Below);
        for ours in [ours()?, marked] {
            let geometry = ours.geometry(b).ok_or("no geometry")?;
            assert_eq!((geometry.centre, geometry.across), (16.0, 32.0), "{what}");
            let handle = ours.handle(&geometry).ok_or("no handle")?;
            assert_eq!(across(handle), 22.0, "{what}");
            let [whole, own] = ours.look().ok_or("no look")?.rings;
            assert_eq!(own, (None, None), "{what}: the handle's own ring");
            let ring = whole.1.ok_or("no ring for a key's focus")?;
            let (inner, _) = ring.inner_quad(b).ok_or("no inner line")?;
            let free = inner.bounds.shrink(inner.border.width);
            assert!(handle.is_within(&free), "{what}: {handle:?} in {free:?}");
        }
    }
    Ok(())
}

/// Every bundled preset's slider maps along both orientations.
#[test]
fn every_preset_maps_its_slider() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let seen = Rc::new(Cell::new(0.0));
            if let Err(error) = slider(&r, 0.0, &seen) {
                return Err(format!("{preset:?}: {error:?}").into());
            }
        }
    }
    Ok(())
}

/// A slider focused under kde-breeze keeps no focus through a theme that
/// states no `slider.interaction`.
#[test]
fn a_theme_without_an_interaction_clears_the_sliders_focus() -> TestResult {
    let seen = Rc::new(Cell::new(5.0));
    crate::widgets::text_field::tests::assert_no_interaction_clears_the_focus(
        "the slider",
        WIDE,
        |r| Ok(framed(slider(r, 5.0, &seen)?)),
    )
}

/// A groove whose corners the theme leaves unstated has half-round ends at
/// any thickness, as iced's own rail 4 thick has: a groove 12 thick covers
/// nothing of its corner's pixel, and its middle row starts at its edge.
#[test]
fn a_groove_with_no_stated_corners_has_round_ends() -> TestResult {
    const GROOVE: f32 = 12.0;
    let mut unstated = 0;
    for preset in Preset::ALL {
        let patch = ThemePatch::new().slider(
            SliderRule::new()
                .track(PartPatch::new().min_size([None, Some(GROOVE)]))
                .active_track(PartPatch::new().min_size([None, Some(GROOVE)])),
        );
        let r = native_theme::Theme::preset(*preset)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let part = r.slider.track(StyleQuery::new(WidgetState::NONE));
        if part.stated.contains(PartStated::CORNERS) {
            continue;
        }
        unstated += 1;
        let seen = Rc::new(Cell::new(10.0));
        let mut window = Window::new(framed(slider(&r, 10.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let shot = window.shot(1.0);
        let middle = b.center_y() as u32;
        let top = (b.center_y() - GROOVE / 2.0) as u32;
        let drawn = |window: &Window<'_>, x: u32, y: u32| {
            !near(window.pixel(&shot, 1.0, x, y), Color::WHITE, 4.0)
        };
        let left = (0..b.center_x() as u32)
            .find(|&x| drawn(&window, x, middle))
            .ok_or(format!("{preset:?}: no groove"))?;
        let inside = left + GROOVE as u32;
        assert!(drawn(&window, inside, top + 1), "{preset:?}: the top row");
        assert!(!drawn(&window, left, top + 1), "{preset:?}: a square end");
        assert!(!drawn(&window, left + 1, top), "{preset:?}: a square end");
    }
    assert!(
        unstated > 0,
        "no preset leaves the groove's corners unstated"
    );
    Ok(())
}

/// A slider pressed while its groove fades to the hovered one's red stays on
/// its way from the enabled groove's white, which the fade mixes at `PRESSED`
/// without `HOVER`. Read as a state of no enabled slider, the disabled one's
/// blue is mixed in.
#[test]
fn a_press_in_a_fade_keeps_the_enabled_groove() -> TestResult {
    use native_theme::{Color as Shade, FadeDrawn, FlagFade, Timing, Transition};

    let even = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let fade = FlagFade::new(
        WidgetState::HOVER,
        WidgetState::NONE,
        PartStated::FILL,
        FadeDrawn::Both,
        even,
    );
    let rule = |states: WidgetState, r, g, b| {
        let part = PartPatch::new()
            .fill(Paint::Solid(Shade::rgb(r, g, b)))
            .fades(Some([fade].into()));
        SliderRule::new().states(states).track(part)
    };
    let patch = ThemePatch::new()
        .slider(rule(WidgetState::NONE, 1.0, 1.0, 1.0))
        .slider(rule(WidgetState::HOVER, 1.0, 0.0, 0.0))
        .slider(rule(WidgetState::DISABLED, 0.0, 0.0, 1.0));
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Full));
    let seen = Rc::new(Cell::new(5.0));
    let mut timed = Timed::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
    let centre = bounds(&timed.window).ok_or("no slider")?.center();
    let over = mouse::Cursor::Available(centre);
    let groove = (centre.x as u32 + 70, centre.y as u32);
    let (white, red) = ([255; 3], [255, 0, 0]);
    let _ = timed.at(0, mouse::Cursor::Unavailable);
    assert_between(timed.at(1000, over).px(groove), white, red, 0.0, "hovered");
    let press = mouse::Event::ButtonPressed(mouse::Button::Left);
    let _ = timed.window.event(Event::Mouse(press), over);
    assert_between(timed.at(1050, over).px(groove), white, red, 0.5, "pressed");
    Ok(())
}

/// The groove past the value, the filled part, the handle and its dot each go
/// from white to the red of the hovered one by its transition, 100 ms, and
/// the dot, 6 wide at rest and 16 hovered, to its size with it. At once, each
/// is red at the first frame, and the dot at its last size.
#[test]
fn the_parts_go_along_their_transitions() -> TestResult {
    use crate::widgets::text_field::tests::reddened;

    let hover = WidgetState::HOVER;
    let of = |part: fn(SliderRule, PartPatch) -> SliderRule| {
        reddened(Preset::Adwaita, hover, |patch, states, red| {
            patch.slider(part(SliderRule::new().states(states), red))
        })
    };
    let track = of(SliderRule::track);
    let active_track = of(SliderRule::active_track);
    let thumb = of(SliderRule::thumb);
    let dot = reddened(Preset::Adwaita, hover, |patch, states, red| {
        let size = if states == hover { 16.0 } else { 6.0 };
        let red = red.min_size([Some(size); 2]);
        patch.slider(SliderRule::new().states(states).thumb_dot(red))
    });
    let (away, white, red) = (mouse::Cursor::Unavailable, [255; 3], [255, 0, 0]);
    for (r, off, what) in [
        (&track, 70.0, "the groove"),
        (&active_track, -70.0, "the filled part"),
        (&thumb, 0.0, "the handle"),
        (&dot, 0.0, "the dot"),
    ] {
        let seen = Rc::new(Cell::new(5.0));
        let mut timed = Timed::new(framed(slider(r, 5.0, &seen)?), WIDE)?;
        let centre = bounds(&timed.window).ok_or("no slider")?.center();
        let over = mouse::Cursor::Available(centre);
        let at = ((centre.x + off) as u32, centre.y as u32);
        for (ms, cursor, share, runs) in [
            (0, away, 0.0, false),
            (1000, over, 0.0, true),
            (1050, over, 0.5, true),
            (1200, over, 1.0, false),
        ] {
            let frame = timed.at(ms, cursor);
            let what = format!("{what}, {ms}");
            assert_between(frame.px(at), white, red, share, &what);
            assert_eq!(frame.redraw, runs, "{what}");
        }
    }
    let seen = Rc::new(Cell::new(5.0));
    let mut timed = Timed::new(framed(slider(&dot, 5.0, &seen)?), WIDE)?;
    let centre = bounds(&timed.window).ok_or("no slider")?.center();
    let over = mouse::Cursor::Available(centre);
    let (x, y) = (centre.x as u32, centre.y as u32);
    let _ = timed.at(0, away);
    let _ = timed.at(1000, over);
    let half = timed.at(1050, over);
    let middle = half.px((x, y));
    assert_eq!(half.px((x + 3, y)), middle, "within 11");
    assert_ne!(half.px((x + 6, y)), middle, "past 11");
    assert_eq!(timed.at(1200, over).px((x + 6, y)), red, "within 16");
    Ok(())
}
