use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::focusable;
use iced_core::{Color, Point, keyboard::key};
use native_theme::{
    ButtonRule, FontSize, IconPatch, IconRenderingMode, IconStated, OsFont, PartPatch, Preset,
    SystemOverrides, TextPatch, ThemeContext, ThemePatch, ToolbarRule, WidgetState,
};

use super::*;
use crate::to_color;
use crate::widgets::TextLine;
use crate::widgets::text_field::tests::{El, TestResult, Timed, Window, assert_between, kde};
use crate::widgets::text_line::TextLines;
use crate::widgets::text_line::tests::texts;
use crate::widgets::tool_bar;

mod circle;
mod fill_alone;
mod gtk;
mod held;
mod moves;
mod pressed_toggle;
mod titled;
mod tool_focus;
mod winui;

const SIZE: Size = Size::new(320.0, 120.0);
const ID: &str = "button";

type Ours = Button<'static, (), iced::Renderer>;

/// `button` in a container padded so that its shadow and ring fall inside
/// the window.
fn framed(button: Ours) -> El<'static> {
    iced_widget::container(Element::from(button))
        .padding(20.0)
        .into()
}

/// A `kind` button of `r` labelled "Label", with a message where
/// `enabled`.
fn labelled(r: &ResolvedTheme, kind: ButtonKind, enabled: bool) -> Mapped<Ours> {
    Ok(Button::new(r, kind, iced_widget::text("Label").size(14.0))?
        .on_press_maybe(enabled.then_some(()))
        .id(ID))
}

/// The button's bounds in the window: the container's child.
fn bounds(window: &Window<'_>) -> Option<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .map(|button| button.bounds())
}

/// The window brought into `status` and redrawn.
fn into_status(window: &mut Window<'_>, status: Status) -> Option<Rectangle> {
    let bounds = bounds(window)?;
    let over = mouse::Cursor::Available(bounds.center());
    let cursor = match status {
        Status::Active | Status::Disabled => mouse::Cursor::Unavailable,
        Status::Hovered => over,
        Status::Pressed => {
            let _ = window.event(
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                over,
            );
            over
        }
    };
    let _ = window.event(
        Event::Window(window::Event::RedrawRequested(Instant::now())),
        cursor,
    );
    Some(bounds)
}

/// `color` over `under`, by its alpha.
fn over(under: Color, color: Color) -> Color {
    let a = color.a;
    Color {
        r: color.r * a + under.r * (1.0 - a),
        g: color.g * a + under.g * (1.0 - a),
        b: color.b * a + under.b * (1.0 - a),
        a: 1.0,
    }
}

/// Whether `pixel` is `color` within two steps a channel.
fn near(pixel: Option<[u8; 3]>, color: Color) -> bool {
    let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round());
    pixel.is_some_and(|got| {
        got.iter()
            .zip(want)
            .all(|(&got, want)| (f32::from(got) - want).abs() <= 2.0)
    })
}

/// How many pixels of `shot` are `color` ([`near`]).
fn count(window: &Window<'_>, shot: &[u8], color: Color) -> usize {
    let (w, h) = (SIZE.width as u32, SIZE.height as u32);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| near(window.pixel(shot, 1.0, x, y), color))
        .count()
}

/// The ruling on the fill's end in iced's own widgets (2026-12-23, its
/// item 2; kde-more.md K215): under kde-breeze's opaque line, which it lays
/// at the centre line, a Button's body of every kind, its fill and line, is
/// the box [`crate::part_box`] draws for its part at the same state on the
/// same bounds, at rest, hovered, pressed, disabled and with the key's
/// focus, in both schemes: a plain one's at rest the fill at the line's
/// centre, 0.5015 in, with corners 4.5 (probe FP: P22's path radius, the
/// outline's 5.0015 less the inset), the line 1.001 wide on the box with
/// corners 5.0015, in #d1d1d2 light and #535659 dark.
#[test]
fn a_buttons_fill_ends_where_its_parts_line_lies() -> TestResult {
    use crate::paint::tests::Recorder;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 30.0));
    let painted = |look: &Look| {
        let mut recorder = Recorder::default();
        paint_part(&mut recorder, bounds, look);
        recorder.0
    };
    let rgb8 = |c: Color| [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
    let key = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let mut checked = Vec::new();
    for (context, line) in [
        (ThemeContext::light(), [0xd1, 0xd1, 0xd2]),
        (ThemeContext::dark(), [0x53, 0x56, 0x59]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let button = labelled(&r, ButtonKind::Plain, true)?;
        let source = ButtonKind::Plain.source();
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
            key,
        ] {
            let at = format!("{:?} {state:?}", context.scheme);
            let ours = body_look(&button.style, &button.look, false, &Theme::Light, state);
            let part = if state == key {
                source.body(&r, WidgetState::FOCUS_VISIBLE, WidgetState::FOCUSED)
            } else {
                source.body(&r, state, WidgetState::NONE)
            };
            let theirs = Look::of(&part, "button.body(..)", None)?;
            assert_eq!(painted(&ours), painted(&theirs), "{at}");
        }
        // Every kind (review 27, minor 5): under an opaque line on the box
        // the fill ends where the kind's part lays its line.
        for kind in KINDS {
            let button = labelled(&r, kind, true)?;
            for state in [
                WidgetState::NONE,
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::DISABLED,
                key,
            ] {
                let at = format!("{kind:?} {:?} {state:?}", context.scheme);
                let part = if state == key {
                    kind.source()
                        .body(&r, WidgetState::FOCUS_VISIBLE, WidgetState::FOCUSED)
                } else {
                    kind.source().body(&r, state, WidgetState::NONE)
                };
                let ours = body_look(&button.style, &button.look, false, &Theme::Light, state);
                let quads = painted(&ours.without_shadows());
                let line = quads.iter().find(|(quad, _)| {
                    quad.bounds == bounds && quad.border.width > 0.0 && quad.border.color.a == 1.0
                });
                let fill = quads.iter().find(|(quad, fill)| {
                    quad.border.width == 0.0
                        && matches!(fill, iced_core::Background::Color(c) if c.a > 0.0)
                });
                let (Some((line, _)), Some((fill, _))) = (line, fill) else {
                    continue;
                };
                // The centre line where the part states it (probe FP:
                // 0.5015 under the 1.001 pen), else half the line in.
                let width = line.border.width;
                let centre = part.stroke_inset.unwrap_or(width / 2.0);
                let inset = match line_align_of(&part, "button.body(..)")? {
                    LineAlign::Inside => 0.0,
                    LineAlign::Center => centre,
                    LineAlign::Outside => centre + width / 2.0,
                };
                let want = Rectangle::new(
                    Point::new(bounds.x + inset, bounds.y + inset),
                    Size::new(bounds.width - 2.0 * inset, bounds.height - 2.0 * inset),
                );
                let near = |a: f32, b: f32| (a - b).abs() <= 1e-4;
                assert!(
                    near(fill.bounds.x, want.x)
                        && near(fill.bounds.y, want.y)
                        && near(fill.bounds.width, want.width)
                        && near(fill.bounds.height, want.height),
                    "{at}: the fill {inset} in: {:?}, not {want:?}",
                    fill.bounds
                );
                if !checked.contains(&kind) {
                    checked.push(kind);
                }
            }
        }
        let rest = painted(&body_look(
            &button.style,
            &button.look,
            false,
            &Theme::Light,
            WidgetState::NONE,
        ));
        let near = |a: f32, b: f32| (a - b).abs() <= 1e-4;
        assert!(
            rest.iter().any(|(quad, fill)| near(quad.bounds.x, 10.5015)
                && near(quad.bounds.y, 10.5015)
                && near(quad.bounds.width, 100.0 - 2.0 * 0.5015)
                && near(quad.bounds.height, 30.0 - 2.0 * 0.5015)
                && quad.border.radius == 4.5.into()
                && matches!(fill, iced_core::Background::Color(c) if c.a == 1.0)),
            "{:?}: the fill 0.5015 in",
            context.scheme
        );
        assert!(
            rest.iter().any(|(quad, _)| quad.bounds == bounds
                && quad.border.width == 1.001
                && quad.border.radius == 5.0015.into()
                && rgb8(quad.border.color) == line
                && quad.border.color.a == 1.0),
            "{:?}: the line on the box",
            context.scheme
        );
    }
    // kde-breeze's Link alone draws no line.
    assert_eq!(checked.len(), KINDS.len() - 1, "{checked:?}");
    Ok(())
}

/// For each kind, checked and not, in each status, the body is the kind's
/// style function's: its fill beside the label and its border at the left
/// edge, over white; under the body the state's shadow where the look has
/// one, else nothing.
#[test]
fn each_kind_and_state_draws_the_style_functions_look() -> TestResult {
    let r = kde();
    let theme = Theme::Light;
    for kind in KINDS {
        for checked in [false, true] {
            for status in [
                Status::Active,
                Status::Hovered,
                Status::Pressed,
                Status::Disabled,
            ] {
                let button = labelled(&r, kind, status != Status::Disabled)?.checked(checked);
                let style = if checked && kind.draws_checked() {
                    (button.checked_style)(&theme, status)
                } else {
                    (button.style)(&theme, status)
                };
                let shadowed = button
                    .look
                    .state(checked, status)
                    .is_some_and(|look| !look.shadows.is_empty());
                let margin = button.margin;
                let mut window = Window::new(framed(button), SIZE)?;
                // The box it draws, its margin in from its bounds.
                let b = into_status(&mut window, status)
                    .ok_or("no button")?
                    .shrink(margin);
                let shot = window.shot(1.0);
                let fill = over(Color::WHITE, painted(style.background));
                let y = b.center_y() as u32;
                let inner = (b.x + style.border.width.ceil() + 1.0) as u32;
                let name = format!("{kind:?}, checked {checked}, {status:?}");
                assert!(
                    near(window.pixel(&shot, 1.0, inner, y), fill),
                    "{name}: fill"
                );
                if style.border.width >= 1.0 {
                    assert!(
                        near(
                            window.pixel(&shot, 1.0, b.x as u32, y),
                            over(fill, style.border.color)
                        ),
                        "{name}: border"
                    );
                }
                let below = window.pixel(
                    &shot,
                    1.0,
                    b.center_x() as u32,
                    (b.y + b.height).ceil() as u32,
                );
                assert_eq!(!near(below, Color::WHITE), shadowed, "{name}: shadow");
            }
        }
    }
    Ok(())
}

/// Under a theme without a raster rule of its own (every bundled preset but
/// kde-breeze) a button's fill and line are iced's one quad of its style,
/// pixel for pixel as an iced container of that style, at scale 1 and at 1.5,
/// on either renderer (`ICED_TEST_BACKEND`): a translucent line of half a
/// pixel, laid on macos-monterey dark's without their shadows, alike on all four
/// sides, no darker dot in the round corners of windows-11's default button.
#[test]
fn a_buttons_fill_and_line_are_iceds_one_quad() -> TestResult {
    let (mut wrong, mut seen) = (Vec::new(), Vec::new());
    for preset in Preset::ALL.iter().copied() {
        if preset == Preset::KdeBreeze {
            continue;
        }
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let mut theme = native_theme::Theme::preset(preset);
            if (preset, context.scheme) == (Preset::MacosMonterey, native_theme::Scheme::Dark) {
                let line = native_theme::Color::new(1.0, 1.0, 1.0, 0.25);
                let body = PartPatch::new()
                    .shadows(None)
                    .stroke(native_theme::Stroke::uniform(0.5, line));
                theme = theme.with_patch(ThemePatch::new().button(ButtonRule::new().body(body)));
            }
            let r = theme.resolve(&context);
            let ground = to_color(r.colors.window.background.ok_or("no window colour")?);
            let on_ground = |element: El<'static>| -> El<'static> {
                iced_widget::container(element)
                    .padding(20.0)
                    .width(SIZE.width)
                    .height(SIZE.height)
                    .style(move |_| iced_widget::container::background(ground))
                    .into()
            };
            for kind in KINDS {
                for (status, scale) in [
                    (Status::Active, 1.0),
                    (Status::Active, 1.5),
                    (Status::Hovered, 1.0),
                    (Status::Pressed, 1.0),
                    (Status::Disabled, 1.0),
                ] {
                    let label = iced_widget::Space::new().width(41.0).height(16.0);
                    let button: Ours = Button::new(&r, kind, label)?
                        .on_press_maybe((status != Status::Disabled).then_some(()));
                    let style = (button.style)(&Theme::Light, status);
                    let shadowed = (button.look.state(false, status))
                        .is_some_and(|look| !look.shadows.is_empty());
                    let flat = matches!(style.background, Some(iced_core::Background::Color(_)));
                    if shadowed || !flat || style.border.width == 0.0 {
                        continue;
                    }
                    let name = format!("{preset:?} {:?} {kind:?} {status:?}", context.scheme);
                    let mut window = Window::new(on_ground(button.into()), SIZE)?;
                    let b = into_status(&mut window, status).ok_or("no button")?;
                    let over = mouse::Cursor::Available(b.center());
                    let got = match status {
                        Status::Hovered | Status::Pressed => window.shot_under(scale, over),
                        Status::Active | Status::Disabled => window.shot(scale),
                    };
                    let quad = iced_widget::container(iced_widget::Space::new())
                        .width(b.width)
                        .height(b.height)
                        .style(move |_| iced_widget::container::Style {
                            background: style.background,
                            border: style.border,
                            ..iced_widget::container::Style::default()
                        });
                    let want = Window::new(on_ground(quad.into()), SIZE)?.shot(scale);
                    let monterey = (preset, context.scheme)
                        == (Preset::MacosMonterey, native_theme::Scheme::Dark);
                    if monterey && status == Status::Active && scale == 1.0 {
                        // The outermost pixel in the middle of each side,
                        // where no round corner reaches.
                        let (left, top) = (b.x.round(), b.y.round());
                        let right = (b.x + b.width).round() - 1.0;
                        let bottom = (b.y + b.height).round() - 1.0;
                        let (x, y) = (b.center_x(), b.center_y());
                        let sides = [(x, top), (right, y), (x, bottom), (left, y)]
                            .map(|(x, y)| window.pixel(&got, scale, x as u32, y as u32));
                        let [first, others @ ..] = &sides;
                        // Alike but for a step of the renderer's rounding.
                        let alike = |side: &Option<[u8; 3]>| match (side, first) {
                            (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 1),
                            _ => false,
                        };
                        if !others.iter().all(alike) {
                            wrong.push(format!("{name}: sides {sides:?}"));
                        }
                    }
                    let apart = (got.chunks(4).zip(want.chunks(4)))
                        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 1))
                        .count();
                    if apart > 0 {
                        wrong.push(format!("{name} at {scale}: {apart} pixels"));
                    }
                    seen.push((preset, context.scheme, kind));
                }
            }
        }
    }
    let dark = native_theme::Scheme::Dark;
    assert!(seen.contains(&(Preset::MacosMonterey, dark, ButtonKind::Plain)));
    assert!(seen.contains(&(Preset::Windows11, dark, ButtonKind::Default)));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A link has no body to cast a shadow, whatever shadow the theme states for
/// a push button's: under every preset, in every state, none is drawn, and
/// what shows round its text is the ground alone. Nor has a flat button that
/// shows no fill.
#[test]
fn a_link_and_an_unfilled_flat_button_cast_no_shadow() -> TestResult {
    let mut wrong = Vec::new();
    for preset in Preset::ALL.iter().copied() {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            for kind in [ButtonKind::Link, ButtonKind::Flat] {
                for status in [
                    Status::Active,
                    Status::Hovered,
                    Status::Pressed,
                    Status::Disabled,
                ] {
                    let label = iced_widget::Space::new().width(41.0).height(16.0);
                    let button: Ours = Button::new(&r, kind, label)?
                        .on_press_maybe((status != Status::Disabled).then_some(()));
                    let style = (button.style)(&Theme::Light, status);
                    let lined = style.border.width > 0.0 && style.border.color.a > 0.0;
                    if lined || painted(style.background).a > 0.0 {
                        continue;
                    }
                    let mut window = Window::new(framed(button), SIZE)?;
                    let _ = into_status(&mut window, status).ok_or("no button")?;
                    let shot = window.shot(1.0);
                    let drawn = (shot.chunks(4)).filter(|p| *p != [255; 4]).count();
                    if drawn > 0 {
                        let scheme = context.scheme;
                        wrong.push(format!(
                            "{preset:?} {scheme:?} {kind:?} {status:?}: {drawn}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Breeze's button shadow (K7) is drawn at rest and hovered, and goes
/// while the button is pressed, checked or disabled.
#[test]
fn the_shadow_goes_while_pressed_checked_and_disabled() -> TestResult {
    let r = kde();
    let look = button_look(&r, ButtonKind::Plain)?;
    let shadowed = |checked: bool, status| {
        look.state(checked, status)
            .is_some_and(|state| !state.shadows.is_empty())
    };
    assert!(shadowed(false, Status::Active));
    assert!(shadowed(false, Status::Hovered));
    assert!(!shadowed(false, Status::Pressed));
    assert!(!shadowed(false, Status::Disabled));
    assert!(!shadowed(true, Status::Active));
    assert!(!shadowed(true, Status::Hovered));
    Ok(())
}

/// A press of Tab, then `focus_next`: the button holds a focus that
/// followed a key and draws Breeze's ring, 1 px beyond its frame's edge,
/// and, with the ring taken away, the body's line for `FOCUS_VISIBLE` at
/// that edge, the frame 1 inside the button's box (K262).
#[test]
fn a_focus_by_key_draws_the_focused_line_and_the_ring() -> TestResult {
    let r = kde();
    let tab = || {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key::Named::Tab),
            modified_key: keyboard::Key::Named(key::Named::Tab),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        })
    };
    let button = labelled(&r, ButtonKind::Plain, true)?;
    let ring = button.look.rings.1.ok_or("no ring at FOCUS_VISIBLE")?;
    assert_eq!(button.margin, Padding::new(1.0));
    let mut window = Window::new(framed(button), SIZE)?;
    let _ = window.event(tab(), mouse::Cursor::Unavailable);
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let b = into_status(&mut window, Status::Active)
        .ok_or("no button")?
        .shrink(1.0);
    let shot = window.shot(1.0);
    let outside = window.pixel(&shot, 1.0, b.x as u32 - 1, b.center_y() as u32);
    assert!(near(outside, over(Color::WHITE, ring.color)), "ring");

    let mut button = labelled(&r, ButtonKind::Plain, true)?;
    let (line, width) = button.look.states[0][0]
        .focus_line
        .ok_or("no focused line")?;
    button.look.rings = (None, None);
    let theme = Theme::Light;
    let style = (button.style)(&theme, Status::Active);
    let mut window = Window::new(framed(button), SIZE)?;
    let _ = window.event(tab(), mouse::Cursor::Unavailable);
    window.operate_chained(focusable::focus_next());
    let b = into_status(&mut window, Status::Active)
        .ok_or("no button")?
        .shrink(1.0);
    let shot = window.shot(1.0);
    let fill = over(Color::WHITE, painted(style.background));
    assert!(width >= 1.0);
    assert!(
        near(
            window.pixel(&shot, 1.0, b.x as u32, b.center_y() as u32),
            over(fill, line.over(painted(style.background)))
        ),
        "focused line"
    );
    Ok(())
}

/// A press on the button focuses it, and a press elsewhere takes the focus
/// away; a focus that followed a press shows no ring where the theme's ring
/// is keyboard-only, as Breeze's is.
#[test]
fn a_press_focuses_and_shows_no_keyboard_only_ring() -> TestResult {
    let r = kde();
    let button = labelled(&r, ButtonKind::Plain, true)?;
    let ring = button
        .look
        .rings
        .0
        .or(button.look.rings.1)
        .ok_or("no ring")?;
    assert!(ring.keyboard_only);
    let mut window = Window::new(framed(button), SIZE)?;
    let b = bounds(&window).ok_or("no button")?;
    let press = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let _ = window.event(press(), mouse::Cursor::Available(b.center()));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let _ = into_status(&mut window, Status::Active);
    let shot = window.shot(1.0);
    let outside = window.pixel(&shot, 1.0, b.x as u32 - 1, b.center_y() as u32);
    assert!(near(outside, Color::WHITE), "no ring");
    let _ = window.event(press(), mouse::Cursor::Available(Point::new(2.0, 2.0)));
    assert_eq!(window.focused(), None);
    Ok(())
}

/// A press on a widget before the button that captures the press, iced's
/// own button above it, still takes the focus from it, so a later Enter
/// presses nothing.
#[test]
fn a_press_captured_before_the_button_takes_its_focus() -> TestResult {
    let r = kde();
    let above = iced_widget::button(iced_widget::text("Above").size(14.0)).on_press(());
    let column = iced_widget::column![above, Element::from(labelled(&r, ButtonKind::Plain, true)?)];
    let mut window = Window::new(column.into(), SIZE)?;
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
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let captured = window.event(press(), mouse::Cursor::Available(a.center()));
    assert!(captured.captured, "iced's button captures its press");
    assert_eq!(window.focused(), None);
    let enter = Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key::Named::Enter),
        modified_key: keyboard::Key::Named(key::Named::Enter),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let _ = window.event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        mouse::Cursor::Available(a.center()),
    );
    assert_eq!(window.event(enter, mouse::Cursor::Unavailable).published, 0);
    Ok(())
}

const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" fill="#ff0000"/></svg>"##;

/// `r`'s `kind` button with an empty label and `icon`, a message set.
fn with_icon(r: &ResolvedTheme, kind: ButtonKind, icon: Icon) -> Mapped<Ours> {
    Ok(Button::new(r, kind, iced_widget::Space::new())?
        .icon(icon)
        .on_press_maybe(Some(()))
        .id(ID))
}

/// KDE with the button's icon `size` and, at rest and hovered, `rest` and
/// `hover`.
fn icon_theme(size: f32, rest: native_theme::Color, hover: native_theme::Color) -> ResolvedTheme {
    let patch = ThemePatch::new()
        .button(ButtonRule::new().icon(IconPatch::new().size(size).color(rest)))
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .icon(IconPatch::new().color(hover)),
        );
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// An icon of one colour is drawn in the state's stated colour, at the
/// stated size: hovered in the hover colour, 16 px square.
#[test]
fn an_icon_in_text_color_takes_the_states_colour() -> TestResult {
    let rest = native_theme::Color::new(0.1, 0.6, 0.2, 1.0);
    let hover = native_theme::Color::new(0.2, 0.1, 0.7, 1.0);
    let r = icon_theme(16.0, rest, hover);
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    for (status, colour) in [(Status::Active, rest), (Status::Hovered, hover)] {
        let button = with_icon(&r, ButtonKind::Plain, Icon::in_text_color(handle.clone()))?;
        let mut window = Window::new(framed(button), SIZE)?;
        let _ = into_status(&mut window, status);
        let shot = window.shot(1.0);
        let drawn = count(&window, &shot, to_color(colour));
        assert!(
            (14 * 14..=16 * 16).contains(&drawn),
            "{status:?}: {drawn} pixels"
        );
    }
    Ok(())
}

/// Where the theme states no icon colour, as Breeze states none, an icon of
/// one colour is drawn in the label's colour in that state; where it states
/// no size (Breeze states the small icon size, taken away here), at its
/// handle's own size.
#[test]
fn an_unstated_icon_takes_the_labels_colour_and_its_own_size() -> TestResult {
    let r = kde();
    let icon = r.button.icon(WidgetState::HOVER);
    assert!(!icon.stated.contains(IconStated::COLOR));
    assert!(icon.stated.contains(IconStated::SIZE));
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let mut button = with_icon(&r, ButtonKind::Plain, Icon::in_text_color(handle))?;
    assert_eq!(button.look.icon_size, Some(icon.size));
    button.look.icon_size = None;
    let label = (button.style)(&Theme::Light, Status::Hovered).text_color;
    let mut window = Window::new(framed(button), SIZE)?;
    let _ = into_status(&mut window, Status::Hovered);
    let shot = window.shot(1.0);
    let drawn = count(&window, &shot, over(Color::WHITE, label));
    assert!((30 * 30..=32 * 32).contains(&drawn), "{drawn} pixels");
    Ok(())
}

/// `toolbar.text_button_as_push_button` (adwaita `true`, GN-51): a toolbar
/// button showing its text alone takes the push button's padding, least
/// size and look; given an icon it is the tool button again; one showing
/// its icon alone keeps the tool button's; where the theme states none
/// (kde-breeze) a text tool button keeps the tool button's.
#[test]
fn a_text_tool_button_is_a_push_button_where_the_theme_states_it() -> TestResult {
    let ad = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(ad.toolbar.text_button_as_push_button, Some(true));
    let (push, tool) = (
        button_kind_padding(&ad, ButtonKind::Plain),
        button_kind_padding(&ad, ButtonKind::Toolbar),
    );
    assert_ne!(push, tool, "the two forms tell nothing apart");
    let text: Ours = Button::new(&ad, ButtonKind::Toolbar, iced_widget::text("Label"))?;
    let plain: Ours = Button::new(&ad, ButtonKind::Plain, iced_widget::text("Label"))?;
    assert_eq!((text.padding, text.min), (push, plain.min));
    assert_eq!(text.look.states, plain.look.states);
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let with_icon = text.icon(Icon::in_text_color(handle.clone()));
    assert_eq!(with_icon.padding, tool, "an icon given: the tool button");
    let icon: Ours = Button::icon_only(&ad, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
    assert_eq!(icon.padding, tool, "an icon alone: the tool button");
    let r = kde();
    assert_eq!(r.toolbar.text_button_as_push_button, None);
    let text: Ours = Button::new(&r, ButtonKind::Toolbar, iced_widget::text("Label"))?;
    assert_eq!(text.padding, button_kind_padding(&r, ButtonKind::Toolbar));
    Ok(())
}

/// A button showing its icon alone lays no gap beside it: the icon, the
/// first leaf of the content, sits at the button's centre at the size the
/// toolbar states for it, and is drawn in the label's colour.
#[test]
fn an_icon_only_button_centres_its_icon() -> TestResult {
    let r = kde();
    let size = r.toolbar.button_icon(WidgetState::NONE).size;
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let button: Ours = Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_text_color(handle))?
        .on_press_maybe(Some(()));
    assert_eq!(button.look.icon_size, Some(size));
    let mut window = Window::new(framed(button), SIZE)?;
    let b = bounds(&window).ok_or("no button")?;
    let mut leaf = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no button")?;
    while let Some(child) = leaf.children().next() {
        leaf = child;
    }
    let icon = leaf.bounds();
    assert_eq!(icon.size(), Size::new(size, size));
    assert!(
        (icon.center_x() - b.center_x()).abs() < 0.5,
        "{icon:?} in {b:?}"
    );
    assert!(
        (icon.center_y() - b.center_y()).abs() < 0.5,
        "{icon:?} in {b:?}"
    );
    let _ = into_status(&mut window, Status::Active);
    Ok(())
}

/// kde-breeze's least width, 82, is the frame of a push button that shows
/// text, whose box is 84 wide with the body's margin 1 a side (K262): one
/// that shows an icon alone is the icon in the padding wide, its least
/// height the part's, its box 1 outside its frame.
#[test]
fn an_icon_only_button_takes_no_least_width() -> TestResult {
    let [width, _] = kde().button.body(WidgetState::NONE).min_size;
    let width = width.ok_or("no width")?;
    assert_eq!(width, 82.0);
    let height = 50.0;
    let r =
        native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(ThemePatch::new().button(
                ButtonRule::new().body(PartPatch::new().min_size([Some(width), Some(height)])),
            ))
            .resolve(&ThemeContext::light());
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let alone: Ours = Button::icon_only(&r, ButtonKind::Plain, Icon::in_text_color(handle))?;
    assert_eq!(alone.margin, Padding::new(1.0));
    let room = alone.look.icon_size.ok_or("no icon size")? + alone.padding.x();
    let window = Window::new(framed(alone), SIZE)?;
    let drawn = bounds(&window).ok_or("no button")?;
    assert!(drawn.width < width);
    assert_eq!(drawn.size(), Size::new(room + 2.0, height + 2.0));
    let letter: Ours = Button::new(&r, ButtonKind::Plain, iced_widget::text("A").size(13.0))?;
    let window = Window::new(framed(letter), SIZE)?;
    assert_eq!(bounds(&window).ok_or("no button")?.width, 84.0);
    Ok(())
}

/// adwaita's tool button is at least `toolbar.button(NONE).min_size`, 34 x
/// 34 (GN-51, GN-13): one showing its icon alone, its 16 px icon in the
/// tool button's padding narrower than that, is 34 x 34 in its margin, each
/// way. Under kde-breeze, which states no least size of a tool button, one
/// is its icon in its padding, in its margin, each way.
#[test]
fn an_icon_only_tool_button_takes_the_stated_least_size() -> TestResult {
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let ad = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let (_, rest) = button_kind_body(&ad, ButtonKind::Toolbar);
    assert_eq!(rest.min_size, [Some(34.0), Some(34.0)]);
    let tool: Ours = Button::icon_only(
        &ad,
        ButtonKind::Toolbar,
        Icon::in_text_color(handle.clone()),
    )?;
    assert_eq!(tool.min, [Some(34.0), Some(34.0)]);
    let margin = tool.margin;
    let room = tool.look.icon_size.ok_or("no icon size")? + tool.padding.x();
    assert!(
        room < 34.0,
        "the icon in its padding, {room}, is not narrower"
    );
    let window = Window::new(framed(tool), SIZE)?;
    let drawn = bounds(&window).ok_or("no button")?;
    assert!(
        close(drawn.width, 34.0 + margin.x()) && close(drawn.height, 34.0 + margin.y()),
        "adwaita: {drawn:?} in the margin {margin:?}"
    );
    let r = kde();
    let (_, rest) = button_kind_body(&r, ButtonKind::Toolbar);
    assert_eq!(rest.min_size, [None, None]);
    let tool: Ours = Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
    assert_eq!(tool.min, [None, None]);
    let (margin, padding) = (tool.margin, tool.padding);
    let icon = tool.look.icon_size.ok_or("no icon size")?;
    let window = Window::new(framed(tool), SIZE)?;
    let drawn = bounds(&window).ok_or("no button")?;
    assert!(
        close(drawn.width, icon + padding.x() + margin.x())
            && close(drawn.height, icon + padding.y() + margin.y()),
        "kde-breeze: {drawn:?}, the icon {icon} in {padding:?} and {margin:?}"
    );
    Ok(())
}

/// The box a tool button of `r` showing its icon alone draws, its margin
/// left out, and its icon's.
fn pictured(r: &ResolvedTheme) -> Result<(Rectangle, Rectangle), Box<dyn std::error::Error>> {
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let tool: Ours = Button::icon_only(r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
    let margin = tool.margin;
    let window = Window::new(framed(tool), SIZE)?;
    let mut leaf = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no button")?;
    while let Some(child) = leaf.children().next() {
        leaf = child;
    }
    let drawn = bounds(&window).ok_or("no button")?.shrink(margin);
    Ok((drawn, leaf.bounds()))
}

/// MAC-60.59: a tool button showing its icon alone is as wide as the theme
/// states (`toolbar.image_button_width`), its icon in its middle:
/// macos-monterey's 40, macos-golden-gate's 36, not the icon in the padding
/// beside a title, 34 and 46. Under macos-tahoe and kde-breeze, which state
/// none, it is the icon in its padding, 36 and 32.
#[test]
fn an_icon_only_tool_button_has_its_stated_width() -> TestResult {
    for (preset, stated, width) in [
        (Preset::MacosMonterey, Some(40.0), 40.0),
        (Preset::MacosGoldenGate, Some(36.0), 36.0),
        (Preset::MacosTahoe, None, 36.0),
        (Preset::KdeBreeze, None, 32.0),
    ] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let what = format!("{preset:?} {:?}", r.context.scheme);
            assert_eq!(r.toolbar.image_button_width, stated, "{what}");
            let (drawn, icon) = pictured(&r)?;
            // kde-breeze's pen is 1.001 wide.
            assert!((drawn.width - width).abs() < 0.01, "{what}: {drawn:?}");
            assert!(
                (icon.center_x() - drawn.center_x()).abs() < 0.01,
                "{what}: {icon:?} in {drawn:?}"
            );
            // An application's own iced button, laid by the same box.
            let (padding, [floor, _]) = tool_button_icon_box(&r)?;
            let own = floor.map_or(icon.width, |floor| floor.max(icon.width)) + padding.x();
            assert!((own - width).abs() < 0.01, "{what}: {own}");
        }
    }
    Ok(())
}

/// An icon that asks for more than `toolbar.image_button_width` widens its
/// tool button to itself inside the button's line, no padding beside it: 60
/// under macos-golden-gate, whose line of two colours iced's one border does
/// not draw, and under kde-breeze's rules with that width, 60 in its 1.001
/// px line. A width that is no length maps to no button.
#[test]
fn a_tool_button_is_as_wide_as_a_wide_icon_asks() -> TestResult {
    let wide = |preset| {
        native_theme::Theme::preset(preset)
            .with_patch(
                ThemePatch::new()
                    .toolbar(ToolbarRule::new().button_icon(IconPatch::new().size(60.0))),
            )
            .resolve(&ThemeContext::light())
    };
    let mut r = wide(Preset::MacosGoldenGate);
    let mut lined = wide(Preset::KdeBreeze);
    lined.toolbar.image_button_width = Some(36.0);
    for (r, line) in [(&r, 0.0), (&lined, 1.001)] {
        let drawn_line = crate::mapping::line_width(&r.toolbar.button(WidgetState::NONE));
        assert_eq!(drawn_line, line);
        let (drawn, icon) = pictured(r)?;
        assert_eq!(icon.width, 60.0);
        let want = 60.0 + 2.0 * line;
        assert!((drawn.width - want).abs() < 1e-3, "{drawn:?}, not {want}");
    }
    for width in [-1.0, f32::NAN, f32::INFINITY] {
        r.toolbar.image_button_width = Some(width);
        let home = tool_button_icon_box(&r).err().map(|unmapped| unmapped.0);
        assert_eq!(home, Some("toolbar.image_button_width"), "{width}");
        assert!(pictured(&r).is_err(), "{width}");
    }
    Ok(())
}

/// The width of an icon alone is no labelled tool button's: one of
/// macos-golden-gate with a text, or a text and an icon, is as wide as
/// under the same theme stating none, its 12 beside the content.
#[test]
fn a_labelled_tool_button_keeps_its_padding() -> TestResult {
    let r = native_theme::Theme::preset(Preset::MacosGoldenGate).resolve(&ThemeContext::light());
    let mut none = r.clone();
    none.toolbar.image_button_width = None;
    for icon in [false, true] {
        let size = |r: &ResolvedTheme| -> Result<(Padding, Size), Box<dyn std::error::Error>> {
            let button = labelled(r, ButtonKind::Toolbar, true)?;
            let button = if icon {
                let handle = svg::Handle::from_memory(SQUARE.as_bytes());
                button.icon(Icon::in_text_color(handle))
            } else {
                button
            };
            let padding = button.padding;
            let window = Window::new(framed(button), SIZE)?;
            Ok((padding, bounds(&window).ok_or("no button")?.size()))
        };
        let (padding, stated) = size(&r)?;
        assert_eq!([padding.left, padding.right], [12.0; 2], "icon: {icon}");
        assert_eq!((padding, stated), size(&none)?, "icon: {icon}");
    }
    Ok(())
}

/// A tool button takes the push button's padding and corners,
/// `button.body(NONE)`'s, on each side `toolbar.button(NONE)` states none
/// (material-3 among the presets): material-3's 24 px icon in
/// 24 a side is 72 wide, and [`crate::styles::toolbar_button`] rounds it as
/// the push button.
#[test]
fn a_tool_button_without_a_padding_takes_the_push_buttons() -> TestResult {
    let mut unstated = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let what = format!("{preset:?} {:?}", r.context.scheme);
            let own = r.toolbar.button(WidgetState::NONE);
            let push = r.button.body(WidgetState::NONE);
            if crate::padding_of(&own) == [None; 4] {
                unstated.push(*preset);
                let [top, right, bottom, left] = crate::padding_of(&push);
                let line = crate::mapping::line_width(&own);
                let default = iced_widget::button::DEFAULT_PADDING;
                let side = |side: Option<f32>, own: f32| side.map_or(own, |side| side + line);
                assert_eq!(
                    tool_button_padding(&r),
                    Padding {
                        top: side(top, default.top),
                        right: side(right, default.right),
                        bottom: side(bottom, default.bottom),
                        left: side(left, default.left),
                    },
                    "{what}"
                );
            }
            if own.stated.contains(PartStated::CORNERS) {
                continue;
            }
            if let Some(radius) = crate::radius_of(&push) {
                let style = crate::styles::toolbar_button(&r, false)?;
                let drawn = style(&Theme::Light, Status::Active).border.radius;
                assert_eq!(drawn, iced_core::border::radius(radius), "{what}");
            }
        }
    }
    assert!(unstated.contains(&Preset::Material3), "{unstated:?}");
    let r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let tool: Ours = Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
    assert_eq!(tool.look.icon_size, Some(24.0));
    let window = Window::new(framed(tool), SIZE)?;
    let drawn = bounds(&window).ok_or("no button")?;
    assert_eq!(drawn.size(), Size::new(72.0, 44.0));
    Ok(())
}

/// An icon in its own colours keeps them, whatever colour the theme states.
#[test]
fn an_icon_in_own_colors_keeps_them() -> TestResult {
    let r = icon_theme(
        16.0,
        native_theme::Color::new(0.1, 0.6, 0.2, 1.0),
        native_theme::Color::new(0.2, 0.1, 0.7, 1.0),
    );
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let button = with_icon(&r, ButtonKind::Plain, Icon::in_own_colors(handle))?;
    let mut window = Window::new(framed(button), SIZE)?;
    let _ = into_status(&mut window, Status::Hovered);
    let shot = window.shot(1.0);
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    assert!(count(&window, &shot, red) >= 14 * 14);
    Ok(())
}

/// The most frequent colour in the middle 8 px of `window`'s button.
fn middle(window: &Window<'_>, shot: &[u8]) -> Option<[u8; 3]> {
    let at = bounds(window)?.center();
    let (x, y) = (at.x as u32, at.y as u32);
    let pixels: Vec<_> = (y - 4..y + 4)
        .flat_map(|y| (x - 4..x + 4).map(move |x| (x, y)))
        .filter_map(|(x, y)| window.pixel(shot, 1.0, x, y))
        .collect();
    let times = |color: &[u8; 3]| pixels.iter().filter(|p| *p == color).count();
    pixels.iter().copied().max_by_key(times)
}

/// A disabled button's icon is drawn in its grey at half its alpha: the
/// pixels measured of Breeze 6.8.4 (kde-more.md K224), an icon in the
/// text's colour on a push button in light and dark, and a red one
/// (#d42235) in its own colours in dark; on the light disabled body the red
/// one's grey, 98, at half over that body's fill.
#[test]
fn a_disabled_buttons_icon_is_its_grey_at_half() -> TestResult {
    let red = SQUARE.replace("#ff0000", "#d42235");
    let handle = svg::Handle::from_memory(red.into_bytes());
    for (ctx, own, want) in [
        (ThemeContext::light(), false, [0x8a; 3]),
        (ThemeContext::dark(), false, [0x92, 0x93, 0x95]),
        (ThemeContext::light(), true, [0xa9; 3]),
        (ThemeContext::dark(), true, [0x45, 0x46, 0x48]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let icon = if own {
            Icon::in_own_colors(handle.clone())
        } else {
            Icon::in_text_color(handle.clone())
        };
        let button: Ours = Button::icon_only(&r, ButtonKind::Plain, icon)?.id(ID);
        let mut window = Window::new(framed(button), SIZE)?;
        let _ = into_status(&mut window, Status::Disabled);
        let shot = window.shot(1.0);
        let got = middle(&window, &shot);
        assert!(
            got.is_some_and(|got| got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1)),
            "own colours {own}: {got:02x?}, not {want:02x?}"
        );
    }
    Ok(())
}

/// K268: under the pointer and pressed, kde-breeze's tool button draws an
/// icon of one colour lightened, in the colour the theme states: #232629 at
/// rest, #595d61 hovered and pressed in light; #fcfcfc and #fdfdfd in dark.
/// The stated colour is drawn as it is, not lightened again.
#[test]
fn a_hovered_tool_buttons_icon_of_one_colour_is_lightened() -> TestResult {
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    for (ctx, rest, lit) in [
        (
            ThemeContext::light(),
            [0x23, 0x26, 0x29],
            [0x59, 0x5d, 0x61],
        ),
        (ThemeContext::dark(), [0xfc; 3], [0xfd; 3]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        for (status, want) in [
            (Status::Active, rest),
            (Status::Hovered, lit),
            (Status::Pressed, lit),
        ] {
            let button: Ours =
                Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_text_color(handle.clone()))?
                    .on_press_maybe(Some(()))
                    .id(ID);
            let mut window = Window::new(framed(button), SIZE)?;
            let _ = into_status(&mut window, status);
            let shot = window.shot(1.0);
            assert_eq!(middle(&window, &shot), Some(want), "{status:?}");
        }
    }
    Ok(())
}

/// K268: an icon in its own colours on kde-breeze's hovered or pressed tool
/// button is drawn lightened, each channel as `icons::lightened` maps it
/// (#d42235 to `lightened`'s), as an SVG and as its pixels where the
/// window's scale is stated; at rest in its own colours.
#[test]
fn a_hovered_tool_buttons_own_colours_are_lightened() -> TestResult {
    let red = native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
    let [lr, lg, lb, _] = native_theme::icons::lightened(red).to_srgb8();
    let handle = svg::Handle::from_memory(SQUARE.replace("#ff0000", "#d42235").into_bytes());
    let r = kde();
    for scale in [None, Some(1.0)] {
        for (status, want) in [
            (Status::Active, [0xd4, 0x22, 0x35]),
            (Status::Hovered, [lr, lg, lb]),
            (Status::Pressed, [lr, lg, lb]),
        ] {
            let button: Ours =
                Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_own_colors(handle.clone()))?
                    .on_press_maybe(Some(()))
                    .id(ID);
            let mut window = Window::new(framed(button), SIZE)?;
            let _ = into_status(&mut window, status);
            let shot = crate::scale::with_scale(scale, || window.shot(1.0));
            let got = middle(&window, &shot);
            assert!(
                got.is_some_and(|got| got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1)),
                "{scale:?} {status:?}: {got:02x?}, not {want:02x?}"
            );
        }
    }
    Ok(())
}

/// Where a patch states `Lightened` beside a red, an icon of one colour is
/// drawn in the red as it is, not lightened again; beside no colour, in the
/// label's colour lightened.
#[test]
fn a_stated_lightening_keeps_the_stated_colour_and_lightens_the_labels() -> TestResult {
    let red = native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
    let label = native_theme::Color::from_srgb8(0x22, 0x35, 0xd4, 0xff);
    let lit = IconPatch::new()
        .rendering_mode(IconRenderingMode::Lightened)
        .opacity(1.0);
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    for (icon, want) in [
        (lit.clone().color(red), red),
        (lit, native_theme::icons::lightened(label)),
    ] {
        let patch = ThemePatch::new().button(
            ButtonRule::new()
                .icon(icon)
                .label(TextPatch::new().color(label)),
        );
        let r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let button: Ours =
            Button::icon_only(&r, ButtonKind::Plain, Icon::in_text_color(handle.clone()))?
                .on_press_maybe(Some(()))
                .id(ID);
        let mut window = Window::new(framed(button), SIZE)?;
        let _ = into_status(&mut window, Status::Active);
        let shot = window.shot(1.0);
        let [r, g, b, _] = want.to_srgb8();
        assert_eq!(middle(&window, &shot), Some([r, g, b]), "{want:?}");
    }
    Ok(())
}

/// Where a patch states `Grayscale` beside a red, at no opacity, an icon of
/// one colour is drawn in the red's grey, not in the red; beside no colour,
/// in the label's grey.
#[test]
fn a_stated_greyscale_greys_the_stated_colour_and_the_labels() -> TestResult {
    let red = native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
    let label = native_theme::Color::from_srgb8(0x22, 0x35, 0xd4, 0xff);
    let gray = IconPatch::new()
        .rendering_mode(IconRenderingMode::Grayscale)
        .opacity(1.0);
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    for (icon, from) in [(gray.clone().color(red), red), (gray, label)] {
        let patch = ThemePatch::new().button(
            ButtonRule::new()
                .icon(icon)
                .label(TextPatch::new().color(label)),
        );
        let r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let button: Ours =
            Button::icon_only(&r, ButtonKind::Plain, Icon::in_text_color(handle.clone()))?
                .on_press_maybe(Some(()))
                .id(ID);
        let mut window = Window::new(framed(button), SIZE)?;
        let _ = into_status(&mut window, Status::Active);
        let shot = window.shot(1.0);
        let [want, ..] = native_theme::icons::gray(from).to_srgb8();
        assert_eq!(middle(&window, &shot), Some([want; 3]), "of {from:?}");
    }
    Ok(())
}

/// `focus_next` reaches the buttons in order and passes over Breeze's tool
/// button (`button_focus` `Never`) and a disabled button.
#[test]
fn tab_reaches_buttons_in_order_passing_a_tool_button_over() -> TestResult {
    let r = kde();
    assert_eq!(
        r.toolbar.button_focus,
        Some(native_theme::ToolbarButtonFocus::Never)
    );
    let button = |kind, id: &'static str, enabled: bool| -> Mapped<El<'static>> {
        Ok(Button::new(&r, kind, iced_widget::text(id))?
            .on_press_maybe(enabled.then_some(()))
            .id(id)
            .into())
    };
    let row = iced_widget::Row::new()
        .push(button(ButtonKind::Plain, "first", true)?)
        .push(button(ButtonKind::Toolbar, "tool", true)?)
        .push(button(ButtonKind::Plain, "off", false)?)
        .push(button(ButtonKind::Flat, "last", true)?);
    let mut window = Window::new(row.into(), SIZE)?;
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new("first")));
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new("last")));
    Ok(())
}

fn key_press(named: key::Named, repeat: bool) -> Event {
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

fn key_release(named: key::Named) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(named),
        modified_key: keyboard::Key::Named(named),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
    })
}

/// Space and Enter press the focused button once for each press of the
/// key, Space at its release: a repeat is passed over, and an unfocused
/// button takes neither.
#[test]
fn space_and_enter_press_once_for_each_press() -> TestResult {
    let r = kde();
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    let none = mouse::Cursor::Unavailable;
    assert_eq!(
        window
            .event(key_press(key::Named::Space, false), none)
            .published
            + window.event(key_release(key::Named::Space), none).published,
        0
    );
    window.focus(ID);
    let space = window.event(key_press(key::Named::Space, false), none);
    assert_eq!(space.published, 0, "Space clicks at its release");
    assert!(space.captured);
    assert_eq!(
        window
            .event(key_press(key::Named::Space, true), none)
            .published,
        0
    );
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        1
    );
    let enter = window.event(key_press(key::Named::Enter, false), none);
    assert_eq!(enter.published, 1);
    assert!(enter.captured, "the press is the button's");
    Ok(())
}

/// Where the theme states no `button.interaction`, a button
/// answers as iced's own `button` (iced_widget 0.14.2 `src/button.rs`,
/// `update`): a left press and its release over it click it once, the
/// press giving no focus; it is no Tab stop, takes no focus and no Space,
/// Enter or Select; and the expander's header, which iced lacks, toggles
/// at a left press alone and takes no key.
#[test]
fn without_an_interaction_a_button_is_iceds_own() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.button.interaction = None;
    let none = mouse::Cursor::Unavailable;
    let press = |button| Event::Mouse(mouse::Event::ButtonPressed(button));
    let release = |button| Event::Mouse(mouse::Event::ButtonReleased(button));
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    let at = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
    assert_eq!(window.event(press(mouse::Button::Left), at).published, 0);
    assert_ne!(window.focused(), Some(widget::Id::new(ID)), "a press");
    assert_eq!(window.event(release(mouse::Button::Left), at).published, 1);
    // iced's `button` is no Tab stop (`operate` reports no focusable).
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), None, "Tab passes it");
    window.focus(ID);
    assert_eq!(window.focused(), None, "it takes no focus");
    for key in [key::Named::Space, key::Named::Enter, key::Named::Select] {
        let pressed = window.event(key_press(key, false), none);
        let released = window.event(key_release(key), none);
        assert_eq!(pressed.published + released.published, 0, "{key:?}");
        assert!(!pressed.captured, "{key:?} passes on");
    }
    let mut window = header_window(expander(&r)?, 1.0)?;
    let at = mouse::Cursor::Available(title_bounds(&window).ok_or("no title")?.center());
    assert_eq!(
        window.event(press(mouse::Button::Right), at).published,
        0,
        "a right press"
    );
    assert_eq!(
        window.event(press(mouse::Button::Left), at).published,
        1,
        "a left press toggles"
    );
    assert_eq!(window.event(release(mouse::Button::Left), at).published, 0);
    assert_ne!(window.focused(), Some(widget::Id::new(ID)), "the header");
    window.focus(ID);
    for key in [key::Named::Space, key::Named::Enter] {
        let pressed = window.event(key_press(key, false), none);
        assert_eq!(pressed.published, 0, "the header's {key:?}");
    }
    Ok(())
}

/// While Space is held on a focused push button, the pointer away, it
/// shows its pressed fill from the first frame; the release clicks it
/// once; Escape, or the focus leaving, while it is held lets it go
/// unclicked (`QAbstractButton`, all-lanes item 8: Breeze draws the
/// pressed fill from `State_Sunken`). The expander's header still toggles
/// at the press (kde-more.md K928).
#[test]
fn a_held_space_presses_and_escape_or_focus_loss_cancels() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let pixel_in = |status: Status| -> Result<[u8; 3], Box<dyn std::error::Error>> {
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
        let b = into_status(&mut window, status).ok_or("no button")?;
        let shot = window.shot(1.0);
        Ok(window
            .pixel(&shot, 1.0, (b.x + 4.0) as u32, b.center_y() as u32)
            .ok_or("no pixel")?)
    };
    let [pr, pg, pb] = pixel_in(Status::Pressed)?;
    let pressed = Color::from_rgb8(pr, pg, pb);
    assert_ne!(pixel_in(Status::Active)?, [pr, pg, pb], "a pressed fill");
    let focused = || -> Result<Window<'static>, Box<dyn std::error::Error>> {
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.focus(ID);
        Ok(window)
    };
    let redraw = |window: &mut Window<'_>| {
        let _ = window.event(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            none,
        );
    };

    let mut window = focused()?;
    let b = bounds(&window).ok_or("no button")?;
    let inside = ((b.x + 4.0) as u32, b.center_y() as u32);
    assert_eq!(
        window
            .event(key_press(key::Named::Space, false), none)
            .published,
        0
    );
    redraw(&mut window);
    let shot = window.shot(1.0);
    assert!(
        near(window.pixel(&shot, 1.0, inside.0, inside.1), pressed),
        "held: {:?}",
        window.pixel(&shot, 1.0, inside.0, inside.1)
    );
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        1,
        "one click at the release"
    );
    // The pressed fill leaves over the body's fade.
    redraw(&mut window);
    let _ = window.redraw_at(Instant::now() + Duration::from_millis(200));
    let shot = window.shot(1.0);
    assert!(
        !near(window.pixel(&shot, 1.0, inside.0, inside.1), pressed),
        "let go"
    );

    let mut window = focused()?;
    let _ = window.event(key_press(key::Named::Space, false), none);
    let escape = window.event(key_press(key::Named::Escape, false), none);
    assert!(escape.captured, "Escape taken while held");
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        0,
        "Escape cancels"
    );

    let mut window = focused()?;
    let _ = window.event(key_press(key::Named::Space, false), none);
    let _ = window.event(Event::Window(window::Event::Unfocused), none);
    let _ = window.event(Event::Window(window::Event::Focused), none);
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        0,
        "the focus leaving cancels"
    );

    let mut window = focused()?;
    let _ = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        mouse::Cursor::Available(Point::new(1.0, 1.0)),
    );
    let _ = window.event(key_press(key::Named::Space, false), none);
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        0,
        "a press elsewhere took the focus"
    );
    Ok(())
}

/// A button of `kind` in a window, its fades followed frame by frame: the
/// pixel of its line at the left edge of the box it draws and one of its
/// fill inside it.
struct Followed {
    timed: Timed<'static>,
    over: mouse::Cursor,
    line: (u32, u32),
    fill: (u32, u32),
}

impl Followed {
    /// `button` settled at rest ([`Timed::new`]).
    fn new(button: Ours) -> Result<Self, Box<dyn std::error::Error>> {
        let margin = button.margin;
        let timed = Timed::new(framed(button), SIZE)?;
        let b = bounds(&timed.window).ok_or("no button")?.shrink(margin);
        Ok(Self {
            timed,
            over: mouse::Cursor::Available(b.center()),
            line: (b.x as u32, b.center_y() as u32),
            fill: ((b.x + 4.0) as u32, b.center_y() as u32),
        })
    }

    /// The frame `ms` ms in with the pointer at `cursor`: the line's and the
    /// fill's pixel, and whether another frame was asked for.
    fn at(&mut self, ms: u64, cursor: mouse::Cursor) -> ([u8; 3], [u8; 3], bool) {
        let frame = self.timed.at(ms, cursor);
        (frame.px(self.line), frame.px(self.fill), frame.redraw)
    }

    fn button(&mut self, event: mouse::Event) {
        let _ = self.timed.window.event(Event::Mouse(event), self.over);
    }
}

/// K193: Breeze's highlighted line comes whole in the first frame under the
/// pointer and leaves over 100 ms, half gone after 50; a push button's and
/// a tool button's.
#[test]
fn the_line_comes_at_once_and_leaves_in_100_ms() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for kind in [ButtonKind::Plain, ButtonKind::Toolbar] {
        let mut b = Followed::new(labelled(&r, kind, true)?)?;
        let over = b.over;
        let (rest, ..) = b.at(0, none);
        let (hovered, _, running) = b.at(0, over);
        assert_ne!(rest, hovered, "{kind:?}");
        assert!(!running, "{kind:?}: nothing to draw further");
        assert_eq!(b.at(200, over).0, hovered, "{kind:?}");
        let (line, _, running) = b.at(300, none);
        assert_eq!(line, hovered, "{kind:?}: whole as the pointer leaves");
        assert!(running, "{kind:?}");
        assert_between(b.at(350, none).0, rest, hovered, 0.5, "50 ms out");
        let (line, _, running) = b.at(400, none);
        assert_eq!(line, rest, "{kind:?}");
        assert!(!running, "{kind:?}");
    }
    Ok(())
}

/// K193: the pressed fill is whole in the first frame and leaves over
/// 100 ms from the progress it had reached, its time running while it is
/// held: let go 50 ms after the press it starts half gone. The line's fade
/// runs on its own clock.
#[test]
fn the_pressed_fill_leaves_from_where_it_stood() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let press = mouse::Event::ButtonPressed(mouse::Button::Left);
    let release = mouse::Event::ButtonReleased(mouse::Button::Left);
    let mut b = Followed::new(labelled(&r, ButtonKind::Plain, true)?)?;
    let over = b.over;
    let (rest_line, ..) = b.at(0, none);
    let (line, hovered, _) = b.at(0, over);
    b.button(press);
    let (_, pressed, _) = b.at(200, over);
    assert_ne!(hovered, pressed, "a pressed fill");
    b.button(release);
    // The release at 400, the pointer out 50 ms later.
    assert_eq!(b.at(400, over).1, pressed);
    assert_between(b.at(450, none).1, hovered, pressed, 0.5, "the fill");
    let (pen, fill, _) = b.at(500, none);
    assert_eq!(fill, hovered, "the fill at rest");
    assert_between(pen, rest_line, line, 0.5, "the line 50 ms after it");
    assert_eq!(b.at(550, none).0, rest_line);

    let _ = b.at(600, over);
    b.button(press);
    assert_eq!(b.at(700, over).1, pressed, "whole at once");
    b.button(release);
    assert_between(b.at(750, over).1, hovered, pressed, 0.5, "from half");
    assert_eq!(b.at(800, over).1, hovered);
    Ok(())
}

/// What no fade covers changes in one frame (K202): the button disabled
/// under the pointer, and its check changed without a press; and every
/// change under less motion than `Full`.
#[test]
fn disabling_checking_and_less_motion_are_at_once() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let plain = |checked: bool, enabled: bool| -> Mapped<Ours> {
        Ok(labelled(&r, ButtonKind::Plain, enabled)?.checked(checked))
    };
    for (checked, enabled) in [(false, false), (true, true)] {
        let mut fresh = Followed::new(plain(checked, enabled)?)?;
        let cursor = if enabled { none } else { fresh.over };
        let want = fresh.at(0, cursor);
        let mut b = Followed::new(plain(false, true)?)?;
        let _ = b.at(0, cursor);
        b.timed.window.rebuild(framed(plain(checked, enabled)?));
        let (line, fill, _) = b.at(200, cursor);
        assert_eq!((line, fill), (want.0, want.1), "checked {checked}");
    }
    for motion in [
        native_theme::MotionPreference::None,
        native_theme::MotionPreference::Reduced,
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        let mut b = Followed::new(labelled(&r, ButtonKind::Plain, true)?)?;
        let (rest, over) = (b.at(0, none), b.over);
        let _ = b.at(100, over);
        assert_eq!(b.at(200, none), rest, "{motion:?}");
        assert!(!rest.2);
    }
    Ok(())
}

/// Sizes from rest (S §2): a flat button is as large as a framed one with
/// the same label, as Breeze's flat `QPushButton` is (K180), and neither
/// changes its size hovered, pressed or checked.
#[test]
fn a_flat_button_and_every_state_keep_the_framed_resting_size() -> TestResult {
    let r = kde();
    let size_of = |kind: ButtonKind, checked: bool, status: Status| -> Mapped<Option<Size>> {
        let button = labelled(&r, kind, true)?.checked(checked);
        let Ok(mut window) = Window::new(framed(button), SIZE) else {
            return Ok(None);
        };
        Ok(into_status(&mut window, status).map(|b| b.size()))
    };
    let framed = size_of(ButtonKind::Plain, false, Status::Active)?.ok_or("no button")?;
    for kind in [ButtonKind::Plain, ButtonKind::Flat] {
        for checked in [false, true] {
            for status in [Status::Active, Status::Hovered, Status::Pressed] {
                assert_eq!(
                    size_of(kind, checked, status)?,
                    Some(framed),
                    "{kind:?}, checked {checked}, {status:?}"
                );
            }
        }
    }
    Ok(())
}

/// Breeze's push button is as high as Qt makes it (kde-more.md K180, K262):
/// 34, 34, 38 and 42 at 9, 10, 11 and 13.5 pt with one line of text, 50,
/// 52, 58 and 66 with two, its frame 1 inside on every side (the body's
/// margin), and the label's box of three lines 52, 54, 64 and 76. The
/// label's box is an even number wide too, the text in its middle, beside
/// an icon 16 high no higher than alone; the label of a tool button keeps
/// its lines' height.
#[test]
fn a_label_s_box_is_even_however_many_lines_it_has() -> TestResult {
    const ICON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"/>"#;
    let qt = [
        (9.0, [34.0, 50.0], 52.0),
        (10.0, [34.0, 52.0], 54.0),
        (11.0, [38.0, 58.0], 64.0),
        (13.5, [42.0, 66.0], 76.0),
    ];
    for (points, heights, three) in qt {
        let mut system = SystemOverrides::default();
        let size = Some(FontSize::Pt(points));
        system.ui_font = Some(OsFont::new(None, size, None, None, None));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light());
        assert_eq!(r.button.even_label_box, Some(true));
        let style = r.button.label(WidgetState::NONE);
        let line = crate::stated_line(&style).ok_or("no line")?;
        let padding = crate::button_padding(&r)?;
        let margin = margin_of(
            &r.button.body(WidgetState::NONE),
            ButtonKind::Plain.homes().margin,
        )?;
        assert_eq!(margin, Padding::new(1.0));
        let sizes = |kind: ButtonKind, lines: usize, with_icon: bool| -> Mapped<_> {
            let text = vec!["A label wider than the least"; lines].join("\n");
            let label = TextLines(TextLine::new(&r, &style, text));
            let mut button = Button::new(&r, kind, label)?;
            if with_icon {
                button = button.icon(Icon::in_own_colors(svg::Handle::from_memory(ICON)));
            }
            let button = framed(button.on_press_maybe(Some(())));
            let Ok(mut window) = Window::new(button, Size::new(400.0, 200.0)) else {
                return Ok(None);
            };
            let texts = texts(&mut window);
            Ok(bounds(&window).zip(texts.first().map(|(_, bounds)| *bounds)))
        };
        for (lines, height) in [1, 2, 3].into_iter().zip(heights.into_iter().chain([
            // Three lines' button is the label's box and what is round it.
            three + padding.top + padding.bottom + margin.top + margin.bottom,
        ])) {
            for with_icon in [false, true] {
                let at = format!("{points} pt, {lines} lines, an icon: {with_icon}");
                let (own, text) = sizes(ButtonKind::Plain, lines, with_icon)?.ok_or("no text")?;
                assert_eq!(own.height, height, "{at}");
                assert_eq!(text.height, line * lines as f32, "{at}");
                assert!((text.center_y() - own.center_y()).abs() < 0.01, "{at}");
                if !with_icon {
                    let width = own.width - padding.x() - margin.x();
                    assert_eq!(width % 2.0, 0.0, "{at}");
                    let more = width - text.width;
                    assert!((0.0..2.0).contains(&more), "{at}: {more}");
                    assert!((text.center_x() - own.center_x()).abs() < 0.01, "{at}");
                }
            }
        }
        let (tool, text) = sizes(ButtonKind::Toolbar, 3, false)?.ok_or("no text")?;
        assert_eq!(text.height, line * 3.0);
        let stated = crate::mapping::padding_inside(
            &r.toolbar.button(WidgetState::NONE),
            iced_widget::button::DEFAULT_PADDING,
        );
        let margin = tool_margin(&r)?;
        assert_eq!(
            tool.height,
            text.height + stated.top + stated.bottom + margin.top + margin.bottom
        );
    }
    Ok(())
}

/// A kde-breeze expander's header, its title "Details" on a line of 18
/// and no padding, with a message.
fn expander(r: &ResolvedTheme) -> Mapped<Ours> {
    Ok(Button::expander_header(
        r,
        crate::styles::expander(r)?,
        iced_widget::text(">").size(14.0),
        iced_widget::text("Details")
            .size(14.0)
            .line_height(iced_core::text::LineHeight::Absolute(18.0.into())),
        6.0,
    )?
    .on_press_maybe(Some(()))
    .padding(0.0)
    .id(ID))
}

/// `header` 22 high, as K201's, 20 in from the window's corner, the
/// window drawn at `scale`.
fn header_window(header: Ours, scale: f32) -> Result<Window<'static>, String> {
    let header = iced_widget::container(Element::from(header)).height(22.0);
    let framed = iced_widget::container(header).padding(20.0);
    Window::new(crate::window_scale(Some(scale), framed), SIZE)
}

/// The header's title's bounds in `window` ([`header_window`]).
fn title_bounds(window: &Window<'_>) -> Option<Rectangle> {
    // Down the single children to the header's row, the arrow and the
    // title.
    let mut node = Layout::new(&window.node);
    while node.children().count() == 1 {
        node = node.children().next()?;
    }
    Some(node.children().nth(1)?.bounds())
}

/// The header given the focus by Tab and redrawn.
fn tabbed(window: &mut Window<'_>) {
    let _ = window.event(
        key_press(key::Named::Tab, false),
        mouse::Cursor::Unavailable,
    );
    window.operate_chained(focusable::focus_next());
    let _ = window.redraw_at(Instant::now());
}

/// The expander's header on kde-breeze, as KDE's expander header
/// (kde-more.md K928): Tab reaches it, Space and Enter each toggle it once.
#[test]
fn the_expander_header_is_a_tab_stop_that_space_and_enter_toggle() -> TestResult {
    let r = kde();
    let mut window = header_window(expander(&r)?, 1.0)?;
    let none = mouse::Cursor::Unavailable;
    let _ = window.event(key_press(key::Named::Tab, false), none);
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)), "Tab");
    for key in [key::Named::Space, key::Named::Enter] {
        let pressed = window.event(key_press(key, false), none);
        assert_eq!(pressed.published, 1, "{key:?} toggles");
    }
    Ok(())
}

/// An open expander's header focused by Tab underlines its title as K201
/// measured: one row, its centre 2 below the title's box, from the box's
/// left edge to its right one, in the View set's DecorationFocus, and no
/// ring (spec §2.6, `ExpanderWidget::header` focus; ruling 5).
#[test]
fn an_open_expanders_header_underlines_its_title() -> TestResult {
    let r = kde();
    let header = expander(&r)?.expanded(true);
    assert_eq!(header.look.rings, (None, None), "no ring");
    let line = header.look.underline.ok_or("no underline")?;
    // K201: the View set's DecorationFocus, #3daee9 in Breeze Light.
    assert!(
        near(Some([0x3d, 0xae, 0xe9]), line.color),
        "{:?}",
        line.color
    );
    let mut window = header_window(header, 1.0)?;
    tabbed(&mut window);
    let title = title_bounds(&window).ok_or("no title")?;
    let shot = window.shot(1.0);
    let row = (title.y + title.height).ceil() as u32 + 2;
    let (left, right) = (
        title.x.floor() as u32,
        (title.x + title.width).ceil() as u32,
    );
    for x in left..=right {
        let got = window.pixel(&shot, 1.0, x, row);
        assert!(near(got, line.color), "x {x} of {title:?}: {got:?}");
    }
    for (x, y) in [
        (left - 1, row),
        (right + 1, row),
        (left, row - 1),
        (left, row + 1),
    ] {
        assert!(
            near(window.pixel(&shot, 1.0, x, y), Color::WHITE),
            "({x}, {y})"
        );
    }
    Ok(())
}

/// A closed expander ends at its header: at scale 1 the line falls on the
/// first row below a header of the title's line and no padding and shows
/// none; at scale 2 its upper device row shows, the lower one clipped
/// (K201; spec §2.6).
#[test]
fn a_closed_expander_clips_its_underline_to_the_header() -> TestResult {
    let r = kde();
    let color = expander(&r)?.look.underline.ok_or("no underline")?.color;
    for scale in [1.0, 2.0] {
        let mut window = header_window(expander(&r)?, scale)?;
        tabbed(&mut window);
        let title = title_bounds(&window).ok_or("no title")?;
        let shot = window.shot(scale);
        let x = ((title.x + 2.0) * scale) as u32;
        let below = ((title.y + title.height + 2.0) * scale) as u32;
        let upper = below - 1;
        if scale == 1.0 {
            assert!(near(window.pixel(&shot, scale, x, below), Color::WHITE));
        } else {
            assert!(near(window.pixel(&shot, scale, x, upper), color), "row 43");
            assert!(
                near(window.pixel(&shot, scale, x, below), Color::WHITE),
                "row 44"
            );
        }
    }
    Ok(())
}

/// The header's underline shows for a key's focus alone (K201,
/// `KeyboardOnly`): a focus no key gave draws none.
#[test]
fn the_expander_underline_is_keyboard_only() -> TestResult {
    let r = kde();
    let mut window = header_window(expander(&r)?.expanded(true), 1.0)?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    let title = title_bounds(&window).ok_or("no title")?;
    let shot = window.shot(1.0);
    let row = (title.y + title.height).ceil() as u32 + 2;
    assert!(near(
        window.pixel(&shot, 1.0, title.x as u32 + 2, row),
        Color::WHITE
    ));
    Ok(())
}

/// The expander's header toggles at the pointer's press, the release
/// doing nothing, and the press gives it no focus, as KDE's expander
/// header (kde-more.md K928).
#[test]
fn the_expander_header_toggles_at_the_press_without_the_focus() -> TestResult {
    let r = kde();
    let mut window = Window::new(framed(expander(&r)?), SIZE)?;
    let b = bounds(&window).ok_or("no header")?;
    let on = mouse::Cursor::Available(b.center());
    let press = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        on,
    );
    assert_eq!(press.published, 1, "toggled at the press");
    assert!(press.captured);
    assert_eq!(window.focused(), None, "no focus by a press");
    let release = window.event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        on,
    );
    assert_eq!(release.published, 0, "nothing at the release");
    Ok(())
}

/// Where the theme states no Qt button the header toggles once, at the
/// press, and is filled in `expander.header(PRESSED)` until the release,
/// then hovered again: adwaita's, which stayed hovered while it was held.
#[test]
fn a_held_expander_header_is_drawn_pressed() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let mut window = Window::new(framed(expander(&r)?), SIZE)?;
    let b = bounds(&window).ok_or("no header")?;
    // Between the title and the header's far end.
    let at = b.center();
    let on = mouse::Cursor::Available(at);
    let left = mouse::Button::Left;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    for (event, published, state) in [
        (mouse::Event::CursorMoved { position: at }, 0, hover),
        (mouse::Event::ButtonPressed(left), 1, pressed),
        (mouse::Event::ButtonReleased(left), 0, hover),
    ] {
        let handled = window.event(Event::Mouse(event), on);
        assert_eq!(handled.published, published, "{event:?}");
        let _ = window.frame(Instant::now(), on);
        let shot = window.shot_under(1.0, on);
        let fill = crate::mapping::fill(&r.expander.header(state), "expander.header.fill")?;
        let got = window.pixel(&shot, 1.0, at.x as u32, at.y as u32);
        assert!(near(got, over(Color::WHITE, fill)), "{event:?}: {got:?}");
    }
    Ok(())
}

/// The expander's header toggles at a press of any button (kde-more.md
/// K928).
#[test]
fn the_expander_header_toggles_at_any_buttons_press() -> TestResult {
    let r = kde();
    for button in [
        mouse::Button::Right,
        mouse::Button::Middle,
        mouse::Button::Back,
    ] {
        let mut window = Window::new(framed(expander(&r)?), SIZE)?;
        let b = bounds(&window).ok_or("no header")?;
        let press = window.event(
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            mouse::Cursor::Available(b.center()),
        );
        assert_eq!(press.published, 1, "{button:?}");
        assert_eq!(window.focused(), None, "no focus by {button:?}");
    }
    Ok(())
}

/// A press dragged off the button before its release sends nothing; one
/// released on it sends its message.
#[test]
fn a_press_dragged_off_does_nothing() -> TestResult {
    let r = kde();
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    let b = bounds(&window).ok_or("no button")?;
    let on = mouse::Cursor::Available(b.center());
    let off = mouse::Cursor::Available(Point::new(2.0, 2.0));
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = window.event(press.clone(), on);
    assert_eq!(window.event(release.clone(), off).published, 0);
    let _ = window.event(press, on);
    assert_eq!(window.event(release, on).published, 1);
    Ok(())
}

/// The crate's menu kind: a title with no message is drawn enabled, one
/// not enabled disabled, and neither is a Tab stop.
#[test]
fn a_title_without_a_message_looks_enabled() -> TestResult {
    let r = kde();
    for (enabled, want) in [(true, Status::Active), (false, Status::Disabled)] {
        let title: Ours = Button::of_style(
            crate::styles::button(&r)?,
            Padding::ZERO,
            iced_widget::text("File"),
            enabled,
        )
        .id(ID);
        let mut window = Window::new(framed(title), SIZE)?;
        let _ = into_status(&mut window, Status::Active);
        let state = state_of::<State>(&window.tree).ok_or("no state")?;
        assert_eq!(state.status, Some(want));
        window.operate_chained(focusable::focus_next());
        assert_eq!(window.focused(), None);
    }
    Ok(())
}

/// A disabled button is no Tab stop, and one disabled while it held the
/// focus drops it at its next event.
#[test]
fn a_disabled_button_holds_no_focus() -> TestResult {
    let r = kde();
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, false)?), SIZE)?;
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), None);

    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    window.focus(ID);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    window.element = framed(labelled(&r, ButtonKind::Plain, false)?);
    window.element.as_widget().diff(&mut window.tree);
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let state = state_of::<State>(&window.tree).ok_or("no state")?;
    assert!(!state.focus.field);
    Ok(())
}

/// A button disabled while it holds the focus loses it in the next frame,
/// and its ring of 200 ms leaves from that frame on, each next one asked for.
/// Taken in before the focus is dropped, the ring would be gone in that frame
/// with no other asked for, and come back whole in a later one.
#[test]
fn a_ring_only_fades_on_a_button_that_is_disabled() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.button.interaction = Some(native_theme::ButtonInteraction::QAbstractButton);
    r.focus_ring.transition = Some(native_theme::Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    });
    r.focus_ring.exit_transition = r.focus_ring.transition;
    let rings = button_look(&r, ButtonKind::Plain)?.rings;
    let whole = rings.1.ok_or("no ring")?.color.a;
    let alpha = |window: &Window<'_>| {
        let focus = state_of::<State>(&window.tree)?.focus;
        Some(focus.shown(rings.0, rings.1)?.color.a)
    };
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    let _ = window.event(
        key_press(key::Named::Tab, false),
        mouse::Cursor::Unavailable,
    );
    window.focus(ID);
    let start = Instant::now() + Duration::from_secs(1);
    let _ = window.redraw_at(start);
    assert_eq!(alpha(&window), Some(whole));

    window.rebuild(framed(labelled(&r, ButtonKind::Plain, false)?));
    for (ms, part) in [(1000, 1.0), (1100, 0.5)] {
        let asked = window.redraw_at(start + Duration::from_millis(ms)).asked;
        let got = alpha(&window).ok_or(format!("no ring at {ms}"))?;
        assert!((got - whole * part).abs() < 1e-3, "{got} at {ms}");
        assert_eq!(
            asked,
            iced_core::window::RedrawRequest::NextFrame,
            "at {ms}"
        );
    }
    for ms in [1200, 5000] {
        let _ = window.redraw_at(start + Duration::from_millis(ms));
        assert_eq!(alpha(&window), None, "at {ms}");
    }
    Ok(())
}

/// A toolbar's button reads `toolbar.button_icon`, not `button.icon`.
#[test]
fn a_tool_buttons_icon_is_the_toolbars() -> TestResult {
    let colour = native_theme::Color::new(0.7, 0.2, 0.3, 1.0);
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .toolbar(ToolbarRule::new().button_icon(IconPatch::new().color(colour).size(22.0))),
        )
        .resolve(&ThemeContext::light());
    let look = button_look(&r, ButtonKind::Toolbar)?;
    assert_eq!(look.icon_size, Some(22.0));
    assert_eq!(
        look.state(false, Status::Active).and_then(|s| s.icon.color),
        Some(to_color(colour))
    );
    let plain = button_look(&r, ButtonKind::Plain)?;
    assert_eq!(plain.icon_size, Some(r.button.icon(WidgetState::NONE).size));
    assert_ne!(plain.icon_size, Some(22.0));
    assert_eq!(
        plain
            .state(false, Status::Active)
            .and_then(|s| s.icon.color),
        None
    );
    Ok(())
}

/// The first node under `layout` with `count` children, `layout` itself
/// included.
fn with_children(layout: Layout<'_>, count: usize) -> Option<Layout<'_>> {
    if layout.children().count() == count {
        return Some(layout);
    }
    layout
        .children()
        .find_map(|child| with_children(child, count))
}

/// kde-breeze's tool bar of three tool buttons, each a 22 px icon (B21,
/// K149): a button's widget box is 34 x 34, its line 1 inside it
/// (`toolbar.button(NONE).margin`) and the icon 4 inside the line, the
/// buttons edge to edge (`toolbar.item_gap` 0), so 34 apart, 6 below the
/// bar's top and 6 in from its start, the bar 6 + 34 + 5 + 1 = 46 high.
/// Under the pointer the button's line lies 1 inside its box: the box's
/// own edge is the bar's fill.
#[test]
fn kde_breezes_tool_bar_is_46_high_its_buttons_34_apart() -> TestResult {
    let r = kde();
    assert_eq!(r.toolbar.item_gap, Some(0.0));
    assert_eq!(r.toolbar.button_icon(WidgetState::NONE).size, 22.0);
    let tool = || -> Mapped<El<'static>> {
        let handle = svg::Handle::from_memory(SQUARE.as_bytes());
        Ok(
            Button::icon_only(&r, ButtonKind::Toolbar, Icon::in_text_color(handle))?
                .on_press_maybe(Some(()))
                .into(),
        )
    };
    let row = iced_widget::row![tool()?, tool()?, tool()?];
    let mut window = Window::new(tool_bar(&r, row)?, Size::new(200.0, 80.0))?;
    let bar = Layout::new(&window.node);
    assert_eq!(bar.bounds().height, 46.0, "the bar");
    let row = with_children(bar, 3).ok_or("no row of three")?;
    let buttons: Vec<Rectangle> = row.children().map(|b| b.bounds()).collect();
    let lefts: Vec<f32> = buttons.iter().map(|b| b.x).collect();
    assert_eq!(lefts, [6.0, 40.0, 74.0], "{buttons:?}");
    for button in &buttons {
        assert_eq!(
            (button.y, button.size()),
            (6.0, Size::new(34.0, 34.0)),
            "{button:?}"
        );
    }
    let middle = buttons.get(1).ok_or("no second button")?;
    let over = mouse::Cursor::Available(middle.center());
    let _ = window.event(
        Event::Mouse(mouse::Event::CursorMoved {
            position: middle.center(),
        }),
        over,
    );
    let _ = window.event(
        Event::Window(window::Event::RedrawRequested(Instant::now())),
        over,
    );
    let shot = window.shot_under(1.0, over);
    let pixel = |x: f32, y: f32| window.pixel(&shot, 1.0, x as u32, y as u32);
    let (x, top) = (middle.center_x(), middle.y);
    let fill = pixel(x, 2.0);
    assert_eq!(pixel(x, top), fill, "the box's own top edge");
    assert_ne!(pixel(x, top + 1.0), fill, "no line 1 inside the box");
    assert_eq!(
        pixel(middle.x, middle.center_y()),
        fill,
        "the box's left edge"
    );
    assert_ne!(
        pixel(middle.x + 1.0, middle.center_y()),
        fill,
        "no line 1 inside the box's left edge"
    );
    Ok(())
}

/// A kde-breeze tool bar at `points` holding a 22 px icon button where
/// `icon`, then text-only buttons "Save", "Open file", "W" and "i", where
/// `first_text` the first text button before the icon button, each in a
/// [`crate::widgets::tool_item`] of a row of the default height, under a
/// [`crate::widgets::window_scale`] of `scale`, each button with a
/// message.
fn k266_window(
    points: f32,
    icon: bool,
    first_text: bool,
    scale: f32,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let r = crate::widgets::drop_down::tests::kde_at_points(points);
    k266_window_in(&r, icon, first_text, scale)
}

/// [`k266_window`] under `r`.
fn k266_window_in(
    r: &ResolvedTheme,
    icon: bool,
    first_text: bool,
    scale: f32,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let style = r.toolbar.button_label(WidgetState::NONE);
    let mut items: Vec<El<'static>> = Vec::new();
    let mut texts = ["Save", "Open file", "W", "i"].into_iter();
    let text = |items: &mut Vec<El<'static>>, label| -> Mapped<()> {
        let button = Button::new(r, ButtonKind::Toolbar, TextLine::new(r, &style, label))?;
        items.push(crate::widgets::tool_item(button.on_press_maybe(Some(()))));
        Ok(())
    };
    if first_text && let Some(label) = texts.next() {
        text(&mut items, label)?;
    }
    if icon {
        let handle = svg::Handle::from_memory(SQUARE.as_bytes());
        let button = Button::icon_only(r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
        items.push(crate::widgets::tool_item(button.on_press_maybe(Some(()))));
    }
    for label in texts {
        text(&mut items, label)?;
    }
    let row = iced_widget::Row::with_children(items);
    let bar = crate::widgets::window_scale(Some(scale), tool_bar(r, row)?);
    Ok(Window::new(bar, Size::new(400.0, 120.0))?)
}

/// The bar's height and its buttons' boxes, in the order of the row's
/// items, of [`k266_window`] at scale 1, the icon button first.
fn k266_bar(points: f32, icon: bool) -> Result<(f32, Vec<Rectangle>), Box<dyn std::error::Error>> {
    let window = k266_window(points, icon, false, 1.0)?;
    k266_boxes(&window, if icon { 5 } else { 4 })
}

/// K266's mixed row as its run lays it: text-only tool buttons "Hxg" and
/// "Save", a 22 px icon button, and "W", in a tool bar of `r` at `scale`.
fn k266_mixed_window(
    r: &ResolvedTheme,
    scale: f32,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let style = r.toolbar.button_label(WidgetState::NONE);
    let text = |label| -> Mapped<El<'static>> {
        let button = Button::new(r, ButtonKind::Toolbar, TextLine::new(r, &style, label))?;
        Ok(crate::widgets::tool_item(button.on_press_maybe(Some(()))))
    };
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let icon = Button::icon_only(r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
    let items = vec![
        text("Hxg")?,
        text("Save")?,
        crate::widgets::tool_item(icon.on_press_maybe(Some(()))),
        text("W")?,
    ];
    let row = iced_widget::Row::with_children(items);
    let bar = crate::widgets::window_scale(Some(scale), tool_bar(r, row)?);
    Ok(Window::new(bar, Size::new(400.0, 120.0))?)
}

/// The bar's height and the boxes of the `count` buttons in the tool items
/// of `window`'s row, in their order.
fn k266_boxes(
    window: &Window<'_>,
    count: usize,
) -> Result<(f32, Vec<Rectangle>), Box<dyn std::error::Error>> {
    let bar = Layout::new(&window.node);
    let row = with_children(bar, count).ok_or("no row")?;
    let buttons = row
        .children()
        .map(|item| item.children().next().map(|button| button.bounds()))
        .collect::<Option<Vec<Rectangle>>>()
        .ok_or("an item without its button")?;
    Ok((bar.bounds().height, buttons))
}

/// K266: a kde-breeze text-only tool button at 10 pt is 30 high, a bar of
/// them 42, each at the bar's padding, 6 down; beside a 22 px icon button,
/// 34 high at 6 down, a text button stays 30 high, 2 below the icon
/// button's top and 2 above its foot, the bar 46.
#[test]
fn k266s_text_tool_buttons_are_30_high_centred_beside_an_icon() -> TestResult {
    let (bar, buttons) = k266_bar(10.0, false)?;
    assert_eq!(bar, 42.0, "a bar of text buttons");
    for button in &buttons {
        assert_eq!((button.y, button.height), (6.0, 30.0), "{button:?}");
    }
    let (bar, buttons) = k266_bar(10.0, true)?;
    assert_eq!(bar, 46.0, "beside an icon button");
    let (icon, texts) = buttons.split_first().ok_or("no buttons")?;
    assert_eq!((icon.y, icon.height), (6.0, 34.0), "the icon button");
    for button in texts {
        assert_eq!((button.y, button.height), (8.0, 30.0), "{button:?}");
    }
    Ok(())
}

/// K266 at K174's other fonts: a text-only tool button is 12 more than the
/// text's line high, 29, 32, 33, 34, 37, 38 at 9, 10.5, 11, 12, 13.5 and 14 pt,
/// its bar the button + 12; beside a 22 px icon button, in a row of 34 up
/// to 12 pt, the row the higher of the two after, the lower one half the
/// room left down in whole pixels, the odd one below it, as KDE's (at 9 pt
/// 8 down, not 8.5; at 11 pt 6; at 13.5 pt the icon button 7 down in the
/// row of 37); at scales 1 and 2, the text button before the icon button
/// too. Skipped where the face is not static Noto Sans Regular.
#[test]
fn k266s_text_tool_buttons_at_other_fonts() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    for (points, text_height) in [
        (9.0, 29.0),
        (10.5, 32.0),
        (11.0, 33.0),
        (12.0, 34.0),
        (13.5, 37.0),
        (14.0, 38.0),
    ] {
        for scale in [1.0_f32, 2.0] {
            let window = k266_window(points, false, false, scale)?;
            let (bar, buttons) = k266_boxes(&window, 4)?;
            let heights: Vec<f32> = buttons.iter().map(|b| b.height).collect();
            if bar != text_height + 12.0 || heights.iter().any(|h| *h != text_height) {
                wrong.push(format!(
                    "{points} pt alone, {scale}: bar {bar}, buttons {heights:?}"
                ));
            }
            let row = text_height.max(34.0);
            let place = |height: f32| 6.0 + ((row - height) / 2.0).floor();
            for first_text in [false, true] {
                let window = k266_window(points, true, first_text, scale)?;
                let (bar, buttons) = k266_boxes(&window, 5)?;
                let icon_at = usize::from(first_text);
                let what = format!("{points} pt beside, {scale}, text first {first_text}");
                if bar != row + 12.0 {
                    wrong.push(format!("{what}: bar {bar}"));
                }
                for (at, button) in buttons.iter().enumerate() {
                    let height = if at == icon_at { 34.0 } else { text_height };
                    if (button.y, button.height) != (place(height), height) {
                        wrong.push(format!("{what}: {button:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A theme that states no `toolbar.item_centring` (kde-breeze's other data
/// kept) centres a tool item lower than its row at the exact half of the
/// room left, as iced's row centres, not K266's whole pixels: at 9 pt the
/// text buttons 29 high stand 8.5 down beside the 34 px icon button, the
/// icon button 6 down. Skipped where the face is not static Noto Sans
/// Regular.
#[test]
fn a_tool_item_is_centred_at_the_exact_half_where_no_centring_is_stated() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut r = crate::widgets::drop_down::tests::kde_at_points(9.0);
    let stated = k266_boxes(&k266_window_in(&r, true, false, 1.0)?, 5)?;
    r.toolbar.item_centring = None;
    let (bar, buttons) = k266_boxes(&k266_window_in(&r, true, false, 1.0)?, 5)?;
    assert_eq!(bar, stated.0, "the bar's height stays");
    let tops: Vec<f32> = buttons.iter().map(|b| b.y).collect();
    let heights: Vec<f32> = buttons.iter().map(|b| b.height).collect();
    let stated_tops: Vec<f32> = stated.1.iter().map(|b| b.y).collect();
    assert_eq!(stated_tops.first(), Some(&6.0), "{stated_tops:?}");
    assert!(
        stated_tops.iter().skip(1).all(|y| *y == 8.0),
        "{stated_tops:?}"
    );
    assert_eq!(tops.first(), Some(&6.0), "{tops:?}");
    for (y, h) in tops.iter().zip(&heights).skip(1) {
        assert_eq!(*y, 6.0 + (34.0 - h) / 2.0, "{tops:?} {heights:?}");
    }
    assert!(tops.iter().any(|y| y.fract() != 0.0), "{tops:?}");
    Ok(())
}

/// K266's Hack row: with Hack at 10 pt as the system font, its line metrics
/// the face's as Qt takes them (kde-more.md K175: 1901 and 483 of 2048), a
/// text-only tool button is 28 high and its bar 40; beside a 22 px icon
/// button, 34 high, the bar is 46, the text buttons in the row's middle; in
/// its run's mixed row "Hxg", "Save" and "W" are 52, 60 and 36 wide beside
/// the icon button's 34 (`out_k266_light_x1.txt` and `_x2`); at scales 1
/// and 2. Skipped where the face iced's font system draws Hack in is not
/// static Hack Regular.
#[test]
fn k266s_text_tool_button_in_hack() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_regular("Save", "Hack")? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut system = SystemOverrides::default();
    system.ui_font = Some(
        OsFont::new(
            Some("Hack".into()),
            Some(FontSize::Pt(10.0)),
            None,
            None,
            None,
        )
        .with_line_metrics(native_theme::FaceLineMetrics::new(2048, 1901, 483)),
    );
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light());
    let mut wrong = Vec::new();
    for scale in [1.0_f32, 2.0] {
        let window = k266_window_in(&r, false, false, scale)?;
        let (bar, buttons) = k266_boxes(&window, 4)?;
        if bar != 40.0 || buttons.iter().any(|b| b.height != 28.0) {
            wrong.push(format!("alone, {scale}: bar {bar}, {buttons:?}"));
        }
        let window = k266_window_in(&r, true, false, scale)?;
        let (bar, buttons) = k266_boxes(&window, 5)?;
        if bar != 46.0 {
            wrong.push(format!("beside, {scale}: bar {bar}"));
        }
        let (icon, texts) = buttons.split_first().ok_or("no icon button")?;
        for button in texts {
            if (button.height, button.center_y()) != (28.0, icon.center_y()) {
                wrong.push(format!("beside, {scale}: {button:?}, icon {icon:?}"));
            }
        }
        let window = k266_mixed_window(&r, scale)?;
        let (_, buttons) = k266_boxes(&window, 4)?;
        let widths: Vec<f32> = buttons.iter().map(|b| b.width).collect();
        if widths != [52.0, 60.0, 34.0, 36.0] {
            wrong.push(format!("widths, {scale}: {widths:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// The room a [`crate::widgets::tool_item`] leaves above and below its
/// button is no part of it: a press there presses nothing, one on the
/// button presses it; kde-breeze at 10 pt, a text button 2 below the icon
/// button's top beside it.
#[test]
fn a_press_beside_a_tool_items_button_presses_nothing() -> TestResult {
    use crate::widgets::drop_down::tests::send_told;
    let mut window = k266_window(10.0, true, false, 1.0)?;
    let (_, buttons) = k266_boxes(&window, 5)?;
    let text = *buttons.get(1).ok_or("no text button")?;
    assert_eq!(text.y, 8.0, "{text:?}");
    let mut click = |at: Point| {
        let cursor = mouse::Cursor::Available(at);
        let events = [
            mouse::Event::CursorMoved { position: at },
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ];
        (events.into_iter())
            .map(|event| send_told(&mut window, Event::Mouse(event), cursor).1)
            .sum::<usize>()
    };
    let x = text.center_x();
    for y in [text.y - 1.0, text.y + text.height + 1.0] {
        assert_eq!(click(Point::new(x, y)), 0, "a press at y {y}");
    }
    assert_eq!(click(text.center()), 1, "a press on the button");
    Ok(())
}

/// A part of a tool bar's content in [`nested_bar`]: a 22 px icon button,
/// a text-only button, each in a [`crate::widgets::tool_item`], a row of
/// parts, one whose height is `Shrink`, a vertical rule 1 wide, whose
/// height is `Fill`, or a space that fills the width left.
enum Part {
    Icon,
    Text(&'static str),
    Group(Vec<Part>),
    Shrunk(Vec<Part>),
    Rule,
    Spacer,
}

/// `parts` as the elements of a row of kde-breeze at 10 pt.
fn bar_parts(r: &ResolvedTheme, parts: &[Part]) -> Mapped<Vec<El<'static>>> {
    let style = r.toolbar.button_label(WidgetState::NONE);
    parts
        .iter()
        .map(|part| -> Mapped<El<'static>> {
            Ok(match part {
                Part::Icon => {
                    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
                    let button =
                        Button::icon_only(r, ButtonKind::Toolbar, Icon::in_text_color(handle))?;
                    crate::widgets::tool_item(button.on_press_maybe(Some(())))
                }
                Part::Text(label) => {
                    let label = TextLine::new(r, &style, *label);
                    let button = Button::new(r, ButtonKind::Toolbar, label)?;
                    crate::widgets::tool_item(button.on_press_maybe(Some(())))
                }
                Part::Group(parts) => iced_widget::Row::with_children(bar_parts(r, parts)?).into(),
                Part::Shrunk(parts) => iced_widget::Row::with_children(bar_parts(r, parts)?)
                    .height(Length::Shrink)
                    .into(),
                Part::Rule => iced_widget::rule::vertical(1.0).into(),
                Part::Spacer => iced_widget::space().width(Length::Fill).into(),
            })
        })
        .collect()
}

/// What a box [`part_boxes`] finds is of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    Icon,
    Text,
    Rule,
}

/// The boxes of the buttons and rules of `parts` laid out at `row`, in
/// their order, each with what it is of.
fn part_boxes(row: Layout<'_>, parts: &[Part], boxes: &mut PartBoxes) -> Option<()> {
    for (part, node) in parts.iter().zip(row.children()) {
        match part {
            Part::Icon => boxes.push((Found::Icon, node.children().next()?.bounds())),
            Part::Text(_) => boxes.push((Found::Text, node.children().next()?.bounds())),
            Part::Rule => boxes.push((Found::Rule, node.bounds())),
            Part::Group(parts) | Part::Shrunk(parts) => part_boxes(node, parts, boxes)?,
            Part::Spacer => {}
        }
    }
    Some(())
}

/// Each button's and rule's box, with what it is of.
type PartBoxes = Vec<(Found, Rectangle)>;

/// A kde-breeze tool bar at 10 pt round a row of `parts`, its height
/// `height` where it is set: the bar's height and its buttons' boxes.
fn nested_bar(
    parts: &[Part],
    height: Option<Length>,
) -> Result<(f32, PartBoxes), Box<dyn std::error::Error>> {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let row = iced_widget::Row::with_children(bar_parts(&r, parts)?);
    let row = match height {
        Some(height) => row.height(height),
        None => row,
    };
    let window = Window::new(tool_bar(&r, row)?, Size::new(400.0, 120.0))?;
    let bar = Layout::new(&window.node);
    let row = with_children(bar, parts.len()).ok_or("no row")?;
    let mut boxes = Vec::new();
    part_boxes(row, parts, &mut boxes).ok_or("a part without its button")?;
    Ok((bar.bounds().height, boxes))
}

/// K266 in nested rows: every [`crate::widgets::tool_item`] of a tool bar
/// takes the bar's one row, the highest item's, as Qt's tool bar gives its
/// items one rect, whatever row holds it and whatever comes before it: a
/// left group, a space and a right group; the text buttons in a group after
/// the icon button; the icon button in a group after a text button's; a
/// group round a vertical rule, which fills its height, before a space and
/// a group, and before a space alone; each in a row of the default height
/// and in one whose height is `Fill`, and, but for the group round a rule
/// before a space alone, `Shrink`; the same two groups round a rule with
/// a height of `Shrink`, in rows of all three heights. At 10 pt the bar is
/// 46 high, the icon button 34 high at 6 down, each text button 30 high at
/// 8 down, each rule the row's 34 at 6 down.
#[test]
fn tool_items_in_nested_rows_take_the_bars_one_row() -> TestResult {
    const EVERY: &[Option<Length>] = &[None, Some(Length::Shrink), Some(Length::Fill)];
    // A row whose height is `Shrink` lays what fills its height at the
    // height of what it holds besides: here nothing (the tool_bar doc).
    const NOT_SHRINK: &[Option<Length>] = &[None, Some(Length::Fill)];
    let cases = [
        vec![
            Part::Group(vec![Part::Text("Save"), Part::Icon]),
            Part::Spacer,
            Part::Group(vec![Part::Text("Open file")]),
        ],
        vec![
            Part::Icon,
            Part::Group(vec![Part::Text("Save"), Part::Text("W")]),
            Part::Spacer,
        ],
        vec![
            Part::Group(vec![Part::Text("Save")]),
            Part::Group(vec![Part::Text("Open file"), Part::Icon]),
            Part::Text("i"),
        ],
        vec![
            Part::Group(vec![Part::Icon, Part::Rule, Part::Text("Save")]),
            Part::Spacer,
            Part::Group(vec![Part::Text("Open file")]),
        ],
        vec![
            Part::Group(vec![Part::Text("Save"), Part::Rule, Part::Icon]),
            Part::Spacer,
        ],
        vec![
            Part::Shrunk(vec![Part::Icon, Part::Rule, Part::Text("Save")]),
            Part::Spacer,
            Part::Group(vec![Part::Text("Open file")]),
        ],
        vec![
            Part::Shrunk(vec![Part::Text("Save"), Part::Rule, Part::Icon]),
            Part::Spacer,
        ],
    ];
    let mut wrong = Vec::new();
    for (at, parts) in cases.iter().enumerate() {
        let heights = if at == 4 { NOT_SHRINK } else { EVERY };
        for &height in heights {
            let (bar, boxes) = nested_bar(parts, height)?;
            let what = format!("case {at}, {height:?}");
            if bar != 46.0 {
                wrong.push(format!("{what}: the bar {bar}"));
            }
            let icons = boxes.iter().filter(|(found, _)| *found == Found::Icon);
            assert_eq!(icons.count(), 1, "{what}");
            for (found, bounds) in &boxes {
                let want = match found {
                    Found::Icon | Found::Rule => (6.0, 34.0),
                    Found::Text => (8.0, 30.0),
                };
                if (bounds.y, bounds.height) != want {
                    wrong.push(format!("{what}: {found:?} {bounds:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Outside a tool bar a [`crate::widgets::tool_item`] is its item at its
/// own height: its row is the item's height, not the window's.
#[test]
fn a_tool_item_outside_a_tool_bar_keeps_its_items_height() -> TestResult {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let parts = [Part::Text("Save"), Part::Text("Open file")];
    let row = iced_widget::Row::with_children(bar_parts(&r, &parts)?);
    let page = iced_widget::column![row, iced_widget::space().height(Length::Fill)];
    let window = Window::new(page.into(), Size::new(400.0, 120.0))?;
    let page = Layout::new(&window.node);
    let row = page.children().next().ok_or("no row")?;
    assert_eq!(row.bounds().height, 30.0, "the row");
    let mut boxes = Vec::new();
    part_boxes(row, &parts, &mut boxes).ok_or("a part without its button")?;
    for (_, button) in &boxes {
        assert_eq!((button.y, button.height), (0.0, 30.0), "{button:?}");
    }
    Ok(())
}

/// A [`crate::widgets::tool_item`] laid out after a tool bar, outside it,
/// is its item at its own height: the bar leaves its row's height behind.
/// kde-breeze at 10 pt: the bar round an icon button 46 high, the text
/// button's row after it 30.
#[test]
fn a_tool_item_after_a_tool_bar_keeps_its_items_height() -> TestResult {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let bar = tool_bar(
        &r,
        iced_widget::Row::with_children(bar_parts(&r, &[Part::Icon])?),
    )?;
    let parts = [Part::Text("Save")];
    let row = iced_widget::Row::with_children(bar_parts(&r, &parts)?);
    let page = iced_widget::column![bar, row, iced_widget::space().height(Length::Fill)];
    let window = Window::new(page.into(), Size::new(400.0, 200.0))?;
    let mut nodes = Layout::new(&window.node).children();
    let bar = nodes.next().ok_or("no bar")?;
    let row = nodes.next().ok_or("no row")?;
    assert_eq!(bar.bounds().height, 46.0, "the bar");
    assert_eq!(row.bounds().height, 30.0, "the row after it");
    let mut boxes = Vec::new();
    part_boxes(row, &parts, &mut boxes).ok_or("a part without its button")?;
    for (_, button) in &boxes {
        assert_eq!((button.y, button.height), (46.0, 30.0), "{button:?}");
    }
    Ok(())
}

/// A tool bar in a tool bar's row lays its own tool items in its own row,
/// and the tool items of the outer bar after it still take the outer row:
/// kde-breeze at 10 pt, an icon button, a bar of the text buttons "Save"
/// and "W", then the text button "i". The inner bar is 42 high, 6 down,
/// its buttons 30 high at 6 inside it; the outer row is the inner bar's
/// height, its icon button 34 high at 6 down, "i" in the 34 of the tool
/// items, 30 high at 8 down; the outer bar 6 + 42 + 5 + 1 = 54.
#[test]
fn a_tool_bar_in_a_tool_bar_keeps_each_bars_row() -> TestResult {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let inner = tool_bar(
        &r,
        iced_widget::Row::with_children(bar_parts(&r, &[Part::Text("Save"), Part::Text("W")])?),
    )?;
    let mut items = bar_parts(&r, &[Part::Icon])?;
    items.push(inner);
    items.extend(bar_parts(&r, &[Part::Text("i")])?);
    let window = Window::new(
        tool_bar(&r, iced_widget::Row::with_children(items))?,
        Size::new(400.0, 120.0),
    )?;
    let bar = Layout::new(&window.node);
    let row = with_children(bar, 3).ok_or("no row")?;
    let mut nodes = row.children();
    let button = |item: Option<Layout<'_>>| -> Option<(f32, f32)> {
        let b = item?.children().next()?.bounds();
        Some((b.y, b.height))
    };
    assert_eq!(button(nodes.next()), Some((6.0, 34.0)), "the icon button");
    let inner = nodes.next().ok_or("no inner bar")?;
    assert_eq!(button(nodes.next()), Some((8.0, 30.0)), "\"i\"");
    let bounds = inner.bounds();
    assert_eq!((bounds.y, bounds.height), (6.0, 42.0), "the inner bar");
    let inner_row = with_children(inner, 2).ok_or("no inner row")?;
    for item in inner_row.children() {
        assert_eq!(button(Some(item)), Some((12.0, 30.0)), "the inner bar's");
    }
    assert_eq!(bar.bounds().height, 54.0, "the outer bar");
    Ok(())
}

/// K258: a kde-breeze text-only tool button, auto-raised as a tool bar's
/// are, is W + 2s + 12 wide: Qt's natural width of its text (K257), two of
/// the space's advance s (2, 3, 3, 3, 4, 4, 4, 5, 5 at 7, 8, 9, 10, 10.5,
/// 11, 12, 13.5, 14 pt) and 6 a side (`toolbar.button_label_spaces` 2,
/// the margin 1, the line 1, the padding 4): at 10 pt "First", "Second"
/// and "Third" 45, 63 and 50; at 7 to 14 pt and scales 1, 1.25 and 2,
/// laid out under a [`crate::widgets::window_scale`]; skipped where the
/// face is not static Noto Sans Regular.
#[test]
fn a_text_tool_button_is_k258s_width_from_7_to_14_pt() -> TestResult {
    use crate::widgets::tab_bar::tests::K257;
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let spaces = [2.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 5.0, 5.0];
    let mut wrong = Vec::new();
    for ((points, widths), s) in K257.into_iter().zip(spaces) {
        let r = crate::widgets::drop_down::tests::kde_at_points(points);
        assert_eq!(r.toolbar.button_label_spaces, Some(2.0));
        let style = r.toolbar.button_label(WidgetState::NONE);
        for scale in [1.0_f32, 1.25, 2.0] {
            for (text, w) in ["First", "Second", "Third"].into_iter().zip(widths) {
                let button = Button::new(&r, ButtonKind::Toolbar, TextLine::new(&r, &style, text))?
                    .on_press_maybe(Some(()));
                let window = Window::new(
                    crate::widgets::window_scale(Some(scale), framed(button)),
                    SIZE,
                )?;
                let found = Layout::new(&window.node)
                    .children()
                    .next()
                    .map(|b| b.bounds().width);
                let want = w + 2.0 * s + 12.0;
                if found != Some(want) {
                    wrong.push(format!(
                        "{text:?} at {points} pt, {scale}: {found:?}, Qt {want}"
                    ));
                }
            }
        }
        if points == 10.0 {
            let at_ten: Vec<f32> = widths.iter().map(|w| w + 2.0 * s + 12.0).collect();
            assert_eq!(at_ten, [45.0, 63.0, 50.0], "K258's figures at 10 pt");
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// K258's space does not depend on the text: a kde-breeze text-only tool
/// button at 10 pt whose label Qt's rule does not read, Hebrew, right to
/// left and drawn in a fallback face, keeps two of Noto Sans's space as Qt
/// gives it, 3, beside its text's own width rounded up, and 6 a side; at
/// scales 1, 1.25 and 2; skipped where the face is not static Noto Sans
/// Regular.
#[test]
fn a_text_tool_buttons_space_is_k258s_whatever_its_text() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let style = r.toolbar.button_label(WidgetState::NONE);
    for scale in [1.0_f32, 1.25, 2.0] {
        let label = TextLine::new(&r, &style, "\u{5e9}\u{5dc}\u{5d5}\u{5dd}");
        let button = Button::new(&r, ButtonKind::Toolbar, label)?.on_press_maybe(Some(()));
        let window = Window::new(
            crate::widgets::window_scale(Some(scale), framed(button)),
            SIZE,
        )?;
        let button = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no button")?;
        let mut leaf = button;
        while let Some(child) = leaf.children().next() {
            leaf = child;
        }
        let text = leaf.bounds().width;
        assert_eq!(text, text.ceil(), "at {scale}: the text's width whole");
        assert_eq!(
            button.bounds().width,
            text + 2.0 * 3.0 + 12.0,
            "at {scale}: {text} wide"
        );
    }
    Ok(())
}

/// A kde-breeze text-only tool button at 10 pt whose label is asked in a
/// family no face of the font system has, an iced `text` (a
/// [`TextLine`]'s font takes the platform's substitute for a missing
/// family), takes its text's own width rounded up and two of the fallback
/// face's own space rounded to a whole pixel, halves up, beside it, and 6
/// a side: a whole width whose text and 12 leave twice a whole number; at
/// scales 1, 1.25 and 2.
#[test]
fn a_text_tool_buttons_space_in_a_family_not_installed_is_whole() -> TestResult {
    let r = crate::widgets::drop_down::tests::kde_at_points(10.0);
    let style = r.toolbar.button_label(WidgetState::NONE);
    let size = crate::widgets::drop_down::text_size(&style).ok_or("no size")?;
    for scale in [1.0_f32, 1.25, 2.0] {
        let label = iced_widget::text("Second")
            .font(iced_core::Font::with_name("No Such Family"))
            .size(size);
        let button = Button::new(&r, ButtonKind::Toolbar, label)?.on_press_maybe(Some(()));
        let window = Window::new(
            crate::widgets::window_scale(Some(scale), framed(button)),
            SIZE,
        )?;
        let button = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no button")?;
        let mut leaf = button;
        while let Some(child) = leaf.children().next() {
            leaf = child;
        }
        let (width, text) = (button.bounds().width, leaf.bounds().width);
        assert_eq!(width, width.ceil(), "at {scale}: the button's width whole");
        let spaces = (width - 12.0 - text) / 2.0;
        assert_eq!(spaces, spaces.round(), "at {scale}: {text} in {width}");
    }
    Ok(())
}

/// A kde-breeze text-only tool button given less room than its text and
/// spaces takes no more than the room: the label's box, the text and the
/// spaces, is as wide as the limits leave it, the text in its middle.
#[test]
fn a_text_tool_button_keeps_to_its_limits() -> TestResult {
    let r = kde();
    let style = r.toolbar.button_label(WidgetState::NONE);
    let button = Button::new(&r, ButtonKind::Toolbar, TextLine::new(&r, &style, "Second"))?
        .on_press_maybe(Some(()));
    let free = Window::new(framed(button), SIZE)?;
    let wide = bounds(&free).ok_or("no button")?.width;
    let room = (wide - 10.0).floor();
    let button = Button::new(&r, ButtonKind::Toolbar, TextLine::new(&r, &style, "Second"))?
        .on_press_maybe(Some(()));
    let held = iced_widget::container(Element::from(button)).max_width(room);
    let window = Window::new(iced_widget::container(held).padding(20.0).into(), SIZE)?;
    let button = Layout::new(&window.node)
        .children()
        .next()
        .and_then(|held| held.children().next())
        .ok_or("no button")?;
    assert_eq!(
        button.bounds().width,
        room,
        "as wide as the room, not {wide}"
    );
    let mut label = button;
    let mut spaced = button;
    while let Some(child) = label.children().next() {
        spaced = label;
        label = child;
    }
    let (spaced, label) = (spaced.bounds(), label.bounds());
    let b = button.bounds();
    assert_eq!(
        (spaced.x - b.x, b.x + b.width - spaced.x - spaced.width),
        (6.0, 6.0),
        "6 a side: {spaced:?} in {b:?}"
    );
    assert!(
        (label.center_x() - spaced.center_x()).abs() < 0.01,
        "{label:?} in the middle of {spaced:?}"
    );
    Ok(())
}

/// A kde-breeze tool button whose label is no text, an svg here, keeps
/// the label's own box and draws it: the label, a leaf, is laid out and
/// drawn where the button's content stands, 16 px square in red.
#[test]
fn a_tool_buttons_label_that_is_no_text_is_drawn() -> TestResult {
    let r = kde();
    assert!(r.toolbar.button_label_spaces.is_some());
    let handle = svg::Handle::from_memory(SQUARE.as_bytes());
    let label = iced_widget::svg(handle)
        .width(Length::Fixed(16.0))
        .height(Length::Fixed(16.0));
    let button: Ours = Button::new(&r, ButtonKind::Toolbar, label)?.on_press_maybe(Some(()));
    let mut window = Window::new(framed(button), SIZE)?;
    let mut leaf = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no button")?;
    while let Some(child) = leaf.children().next() {
        leaf = child;
    }
    assert_eq!(
        leaf.bounds().size(),
        Size::new(16.0, 16.0),
        "the label's box"
    );
    let shot = window.shot(1.0);
    let drawn = count(&window, &shot, Color::from_rgb8(0xff, 0, 0));
    assert!((14 * 14..=16 * 16).contains(&drawn), "{drawn} pixels");
    Ok(())
}

/// A kde-breeze tool button whose label is a `row` of two svgs keeps the
/// row's own box and draws both: the row is laid out as its own node, not
/// in its first child's, 32 x 16 in red.
#[test]
fn a_tool_buttons_row_label_is_drawn() -> TestResult {
    let r = kde();
    let square = || {
        iced_widget::svg(svg::Handle::from_memory(SQUARE.as_bytes()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
    };
    let label = iced_widget::row![square(), square()];
    let button: Ours = Button::new(&r, ButtonKind::Toolbar, label)?.on_press_maybe(Some(()));
    let mut window = Window::new(framed(button), SIZE)?;
    let row = with_children(Layout::new(&window.node), 2).ok_or("no row of two")?;
    assert_eq!(row.bounds().size(), Size::new(32.0, 16.0), "the row's box");
    let shot = window.shot(1.0);
    let drawn = count(&window, &shot, Color::from_rgb8(0xff, 0, 0));
    assert!(
        (2 * 14 * 14..=2 * 16 * 16).contains(&drawn),
        "{drawn} pixels"
    );
    Ok(())
}

/// A count of spaces beside a tool button's label that is negative or no
/// number maps to no button: `toolbar.button_label_spaces` unmapped.
#[test]
fn a_tool_buttons_label_spaces_out_of_range_are_unmapped() -> TestResult {
    for spaces in [-1.0, f32::NAN, f32::INFINITY] {
        let mut r = kde();
        r.toolbar.button_label_spaces = Some(spaces);
        let made =
            Button::<(), iced::Renderer>::new(&r, ButtonKind::Toolbar, iced_widget::text("Label"));
        assert!(
            matches!(made, Err(crate::Unmapped("toolbar.button_label_spaces"))),
            "{spaces}"
        );
    }
    Ok(())
}

/// Every preset, light and dark, maps a tool button and its margin: the
/// showcase's line naming an `Unmapped` in a tool button's place stands in
/// no preset's tool bar.
#[test]
fn every_preset_maps_a_tool_button_and_its_margin() -> TestResult {
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&ctx);
            let handle = svg::Handle::from_memory(SQUARE.as_bytes());
            if let Err(unmapped) = Button::<(), iced::Renderer>::icon_only(
                &r,
                ButtonKind::Toolbar,
                Icon::in_text_color(handle),
            ) {
                wrong.push(format!("{preset:?}: the button, {unmapped}"));
            }
            if let Err(unmapped) = tool_button_margin(&r) {
                wrong.push(format!("{preset:?}: the margin, {unmapped}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Every preset, light and dark, maps each kind's margin for iced's own
/// `button` ([`button_margin`]), and it is the margin a [`Button`] of that
/// kind lays its frame in: kde-breeze's 1 on every side (K262); a theme
/// stating each a margin of its own, the plain body 2, the primary 3, the
/// destructive 4, gives each kind its own body's, a toolbar's button the
/// tool button's 1.
#[test]
fn every_preset_maps_a_push_button_margin_as_the_kinds_buttons() -> TestResult {
    let mut wrong = Vec::new();
    let mut check = |what: &str, r: &ResolvedTheme| -> TestResult {
        for kind in KINDS {
            let ours: Ours = Button::new(r, kind, iced_widget::text("A"))?;
            match button_margin(r, kind) {
                Ok(margin) if margin == ours.margin => {}
                Ok(margin) => wrong.push(format!(
                    "{what}, {kind:?}: {margin:?}, the button's {:?}",
                    ours.margin
                )),
                Err(unmapped) => wrong.push(format!("{what}, {kind:?}: {unmapped}")),
            }
        }
        Ok(())
    };
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&ctx);
            check(&format!("{preset:?}"), &r)?;
        }
    }
    let side = |v: f32| format!("{{ top = {v}, right = {v}, bottom = {v}, left = {v} }}");
    let patch = native_theme::ThemePatch::from_toml(&format!(
        "[[widgets.button.rules]]\nbody.margin = {}\n\n\
         [[widgets.button.rules]]\nvariant = \"primary\"\nbody.margin = {}\n\n\
         [[widgets.button.rules]]\nvariant = \"destructive\"\nbody.margin = {}\n",
        side(2.0),
        side(3.0),
        side(4.0)
    ))?;
    let patched = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    check("patched", &patched)?;
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(button_margin(&kde(), ButtonKind::Plain)?, Padding::new(1.0));
    for (kind, want) in [
        (ButtonKind::Plain, 2.0),
        (ButtonKind::Success, 2.0),
        (ButtonKind::Warning, 2.0),
        (ButtonKind::Primary, 3.0),
        (ButtonKind::Danger, 4.0),
        (ButtonKind::Toolbar, 1.0),
    ] {
        assert_eq!(
            button_margin(&patched, kind)?,
            Padding::new(want),
            "patched, {kind:?}"
        );
    }
    Ok(())
}

/// Every preset, light and dark: a [`Button`] of each kind pads its content
/// by [`button_kind_padding`], and its least size less that padding is
/// [`button_kind_content_min_size`] (a text-only tool button drawn as a
/// push button, adwaita's, the plain kind's), so iced's own `button` in the kind's
/// style function, padded so round a label at least that large, is its
/// size. A theme stating each body a padding and a least size of its own
/// gives each kind its own body's: the plain body 2 and 60 x 20, the
/// primary 3 and 70 x 24, the destructive 4 and 80 x 28, the default
/// button 5 and 90 x 32, the link 6 and 100 x 36, each padding inside
/// kde-breeze's 1.001 px line, the link's too, whose own stroke is none: a
/// flat look never changes the size, and a link takes the plain body's
/// line where it draws none at rest.
#[test]
fn each_kind_pads_and_floors_its_content_as_its_body() -> TestResult {
    let mut wrong = Vec::new();
    let mut check = |what: &str, r: &ResolvedTheme| -> TestResult {
        for kind in KINDS {
            let ours: Ours = Button::new(r, kind, iced_widget::text("A"))?;
            // A tool button showing its text alone is a push button where
            // the theme says so (`toolbar.text_button_as_push_button`).
            let drawn = if kind == ButtonKind::Toolbar
                && r.toolbar.text_button_as_push_button == Some(true)
            {
                ButtonKind::Plain
            } else {
                kind
            };
            let padding = button_kind_padding(r, drawn);
            let content = button_kind_content_min_size(r, drawn);
            let floor = ours
                .min
                .iter()
                .zip([padding.x(), padding.y()])
                .map(|(min, pad)| min.map(|min| (min - pad).max(0.0)))
                .collect::<Vec<_>>();
            // The floor's two sums of the 1.001 pen's paddings may round
            // apart in the last bit of an f32.
            let same = |a: Option<f32>, b: Option<f32>| match (a, b) {
                (Some(a), Some(b)) => (a - b).abs() <= 1e-4,
                (a, b) => a == b,
            };
            let floors_agree =
                floor.len() == content.len() && floor.iter().zip(content).all(|(a, b)| same(*a, b));
            if padding != ours.padding || !floors_agree {
                wrong.push(format!(
                    "{what}, {kind:?}: {padding:?} and {content:?}, the button's {:?} and \
                     {floor:?}",
                    ours.padding
                ));
            }
        }
        Ok(())
    };
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&ctx);
            check(&format!("{preset:?}"), &r)?;
        }
    }
    let body = |pad: f32, width: f32, height: f32| {
        format!(
            "body.padding = {{ top = {pad}, right = {pad}, bottom = {pad}, left = {pad} }}\n\
             body.min_size = [{width}, {height}]\n"
        )
    };
    let patch = native_theme::ThemePatch::from_toml(&format!(
        "[[widgets.button.rules]]\n{}\n\
         [[widgets.button.rules]]\nvariant = \"primary\"\n{}\n\
         [[widgets.button.rules]]\nvariant = \"destructive\"\n{}\n\
         [[widgets.button.rules]]\nstates = [\"default\"]\n{}\n\
         [[widgets.button.rules]]\nvariant = \"link\"\n{}body.stroke = \"none\"\n",
        body(2.0, 60.0, 20.0),
        body(3.0, 70.0, 24.0),
        body(4.0, 80.0, 28.0),
        body(5.0, 90.0, 32.0),
        body(6.0, 100.0, 36.0),
    ))?;
    let patched = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    check("patched", &patched)?;
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // kde-breeze's frame pen, 1.001 (probe FP).
    let native_theme::Stroke::Uniform { width: line, .. } =
        patched.button.body(WidgetState::NONE).stroke
    else {
        return Err("kde-breeze's body states one line".into());
    };
    assert_eq!(line, 1.001);
    for (kind, (pad, width, height)) in [
        (ButtonKind::Plain, (2.0, 60.0, 20.0)),
        (ButtonKind::Success, (2.0, 60.0, 20.0)),
        (ButtonKind::Primary, (3.0, 70.0, 24.0)),
        (ButtonKind::Danger, (4.0, 80.0, 28.0)),
        (ButtonKind::Default, (5.0, 90.0, 32.0)),
        (ButtonKind::Link, (6.0, 100.0, 36.0)),
    ] {
        let padding = Padding::new(pad + line);
        assert_eq!(
            button_kind_padding(&patched, kind),
            padding,
            "patched, {kind:?}"
        );
        let [w, h] = button_kind_content_min_size(&patched, kind);
        let near = |got: Option<f32>, want: f32| got.is_some_and(|got| (got - want).abs() <= 1e-4);
        assert!(
            near(w, width - padding.x()) && near(h, height - padding.y()),
            "patched, {kind:?}: {w:?} x {h:?}"
        );
    }
    Ok(())
}
