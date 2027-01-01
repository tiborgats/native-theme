use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::focusable;
use iced_core::{Point, keyboard::key};
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Timed, Window, assert_between, kde};

mod gtk;
mod pressed;
mod reveal;
mod ring_tests;
mod switch_pressed;
mod switch_track;
mod thumb_inset;
mod winui;

const SIZE: Size = Size::new(240.0, 60.0);
const ID: &str = "check";
const PAD: f32 = 10.0;

/// `control` in a container padded so that its ring falls inside the
/// window.
fn framed(control: impl Into<El<'static>>) -> El<'static> {
    iced_widget::container(control.into()).padding(PAD).into()
}

/// A check box of `r` in `checked`, labelled "Label", with a message where
/// `enabled`.
fn checkbox(r: &ResolvedTheme, checked: Checked, enabled: bool) -> Mapped<El<'static>> {
    Ok(framed(
        Checkbox::new(r, iced_widget::text("Label").size(14.0), checked)?
            .on_toggle_maybe(enabled.then_some(|_| ()))
            .id(ID),
    ))
}

/// The control's bounds in the window: the container's child.
fn bounds(window: &Window<'_>) -> Option<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .map(|control| control.bounds())
}

/// The indicator's bounds in the window.
fn indicator(window: &Window<'_>) -> Option<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()?
        .children()
        .next()
        .map(|indicator| indicator.bounds())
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

/// A press of `named` and its release: what the two publish.
fn tap(window: &mut Window<'_>, named: key::Named) -> usize {
    let none = mouse::Cursor::Unavailable;
    window.event(key_press(named, false), none).published
        + window.event(key_release(named), none).published
}

/// The states a check box is asked in: at rest, hovered, pressed,
/// disabled, focused by the pointer, focused by a key.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    Rest,
    Hovered,
    Pressed,
    Disabled,
    FocusedByPointer,
    FocusedByKey,
}

impl Shown {
    const ALL: [Self; 6] = [
        Self::Rest,
        Self::Hovered,
        Self::Pressed,
        Self::Disabled,
        Self::FocusedByPointer,
        Self::FocusedByKey,
    ];

    /// The flags the theme is asked with.
    fn flags(self) -> WidgetState {
        match self {
            Self::Rest => WidgetState::NONE,
            Self::Hovered => WidgetState::HOVER,
            Self::Pressed => WidgetState::HOVER | WidgetState::PRESSED,
            Self::Disabled => WidgetState::DISABLED,
            Self::FocusedByPointer => WidgetState::FOCUSED,
            Self::FocusedByKey => WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
        }
    }

    /// The window brought into this state and redrawn.
    fn bring(self, window: &mut Window<'_>) -> Option<()> {
        let b = bounds(window)?;
        let over = mouse::Cursor::Available(b.center());
        let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let cursor = match self {
            Self::Rest | Self::Disabled => away,
            Self::Hovered => over,
            Self::Pressed => {
                let _ = window.event(press, over);
                over
            }
            Self::FocusedByPointer => {
                let _ = window.event(press, over);
                let _ = window.event(release, over);
                away
            }
            Self::FocusedByKey => {
                let _ = window.event(key_press(key::Named::Tab, false), away);
                window.focus(ID);
                away
            }
        };
        let _ = window.event(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            cursor,
        );
        Some(())
    }
}

/// Whether `pixel` is `color` over white within two steps a channel.
fn near(pixel: Option<[u8; 3]>, color: Color) -> bool {
    let over = composite_over(color, Color::WHITE);
    let want = [over.r, over.g, over.b].map(|c| (c * 255.0).round());
    pixel.is_some_and(|got| {
        got.iter()
            .zip(want)
            .all(|(&got, want)| (f32::from(got) - want).abs() <= 2.0)
    })
}

/// The 18 states of a check box (off, on and mixed, each at rest, hovered,
/// pressed, disabled, focused by the pointer and focused by a key) on
/// kde-breeze: the box filled and outlined as `checkbox.indicator` states
/// it for the state (Breeze changes the line under the pointer, not the
/// fill), and the mark in `checkbox.checkmark`'s colour where the box is on
/// (the check's corner) or mixed (the first square), none where it is off.
#[test]
fn checkbox_states() -> TestResult {
    let r = kde();
    let look = toggle_look(&r, Control::Checkbox)?;
    assert_eq!(look.size, 16.0, "S §3.1: a box of 16");
    assert_eq!(look.gap, 6.0, "S §3.1: a gap of 6");
    for checked in [Checked::Off, Checked::On, Checked::Mixed] {
        let check = match checked {
            Checked::Off => WidgetState::NONE,
            Checked::On => WidgetState::CHECKED,
            Checked::Mixed => WidgetState::INDETERMINATE,
        };
        let mut looks = Vec::new();
        for shown in Shown::ALL {
            let enabled = shown != Shown::Disabled;
            let mut window = Window::new(checkbox(&r, checked, enabled)?, SIZE)?;
            shown.bring(&mut window).ok_or("no control")?;
            let shot = window.shot(1.0);
            let b = indicator(&window).ok_or("no indicator")?;
            let q = check | shown.flags();
            let fill = crate::fill_of(&r.checkbox.indicator(q), "checkbox.indicator")?
                .ok_or("kde-breeze fills the box")?;
            let at = |x: f32, y: f32| window.pixel(&shot, 1.0, (b.x + x) as u32, (b.y + y) as u32);
            assert!(
                near(at(2.0, 13.0), fill),
                "{checked:?} {shown:?}: the box's fill {:?}",
                at(2.0, 13.0)
            );
            // The box's line, which Breeze changes under the pointer where
            // it keeps the fill: its left column, midway (the box lies on
            // whole columns, not rows), over the fill.
            assert_eq!(b.x.fract(), 0.0, "{b:?}");
            let line = crate::stroke_color_of(&r.checkbox.indicator(q))
                .ok_or("kde-breeze outlines the box")?;
            let shown_line = composite_over(line, composite_over(fill, Color::WHITE));
            looks.push((fill, shown_line));
            assert!(
                near(at(0.0, 8.0), shown_line),
                "{checked:?} {shown:?}: the box's line {:?}, not {shown_line:?}",
                at(0.0, 8.0)
            );
            let mark = to_color(r.checkbox.checkmark(q).color);
            let corner = at(6.0, 10.0);
            let square = at(3.0, 7.0);
            match checked {
                Checked::Off => {
                    assert!(near(corner, fill) && near(square, fill), "{shown:?}");
                }
                Checked::On => assert!(near(corner, mark), "{shown:?}: {corner:?}"),
                Checked::Mixed => {
                    assert!(near(square, mark), "{shown:?}: {square:?}");
                    assert!(near(corner, fill), "{shown:?}: {corner:?}");
                }
            }
        }
        // So a box drawn at rest in every state fails: some state's fill
        // or line is not the rest's.
        let rest = looks.first().copied().ok_or("no states")?;
        assert!(
            looks.iter().any(|look| *look != rest),
            "{checked:?}: every state looks as at rest"
        );
    }
    Ok(())
}

/// From mixed to checked and back Breeze starts no animation
/// (`drawIndicatorCheckBoxPrimitive`, measured 2026-12-15): the first
/// frame after the change shows the end state's mark whole, as a box
/// built in that state draws it.
#[test]
fn mixed_and_checked_swap_at_once() -> TestResult {
    let r = kde();
    for (from, to) in [(Checked::Mixed, Checked::On), (Checked::On, Checked::Mixed)] {
        let now = Instant::now();
        let mut window = Window::new(checkbox(&r, from, true)?, SIZE)?;
        let _ = window.redraw_at(now);
        window.rebuild(checkbox(&r, to, true)?);
        let _ = window.redraw_at(now);
        let changed = window.shot(1.0);
        let mut fresh = Window::new(checkbox(&r, to, true)?, SIZE)?;
        let _ = fresh.redraw_at(now);
        assert!(
            changed == fresh.shot(1.0),
            "{from:?} to {to:?}: the first frame is not the end state"
        );
    }
    Ok(())
}

/// On unchecking, from on or from mixed, Breeze draws no mark from the
/// first frame and its line is the unchecked one at once (`renderCheckBox`,
/// measured 2026-12-15): neither the check's corner nor the first square
/// shows the mark, and the line's column is the unchecked box's, an opaque
/// line that no fill under it shows through.
#[test]
fn unchecking_drops_the_mark_and_the_line_at_once() -> TestResult {
    let r = kde();
    let off = r.checkbox.indicator(WidgetState::NONE);
    let line = crate::stroke_color_of(&off).ok_or("kde-breeze outlines the box")?;
    assert_eq!(line.a, 1.0, "the unchecked line is opaque");
    let mark = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let now = Instant::now();
    let mut fresh = Window::new(checkbox(&r, Checked::Off, true)?, SIZE)?;
    let _ = fresh.redraw_at(now);
    let fresh_shot = fresh.shot(1.0);
    let b = indicator(&fresh).ok_or("no indicator")?;
    let fresh_line = fresh.pixel(&fresh_shot, 1.0, b.x as u32, (b.y + 8.0) as u32);
    for from in [Checked::On, Checked::Mixed] {
        let mut window = Window::new(checkbox(&r, from, true)?, SIZE)?;
        let _ = window.redraw_at(now);
        window.rebuild(checkbox(&r, Checked::Off, true)?);
        let _ = window.redraw_at(now);
        let shot = window.shot(1.0);
        let at = |x: f32, y: f32| window.pixel(&shot, 1.0, (b.x + x) as u32, (b.y + y) as u32);
        assert!(
            !near(at(6.0, 10.0), mark) && !near(at(3.0, 7.0), mark),
            "{from:?} to off: a mark in the first frame"
        );
        assert_eq!(
            at(0.0, 8.0),
            fresh_line,
            "{from:?} to off: the line is not the unchecked one"
        );
    }
    Ok(())
}

/// K111: a checked box under the pointer takes the hovered line, which
/// Breeze's colours hide (the hover line is the checked one); a rule for
/// `HOVER` in another colour shows it on a checked box too.
#[test]
fn checked_hover_takes_hover_check() -> TestResult {
    use native_theme::{CheckboxRule, PartPatch, Stroke, ThemePatch};
    let line = native_theme::Color::new(0.9, 0.1, 0.2, 1.0);
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new().checkbox(
                CheckboxRule::new()
                    .states(WidgetState::HOVER)
                    .indicator(PartPatch::new().stroke(Stroke::uniform(1.0, line))),
            ),
        )
        .resolve(&ThemeContext::light());
    let look = toggle_look(&r, Control::Checkbox)?;
    let at = |check: usize, pointer: usize| {
        look.states
            .get(check)
            .and_then(|row| row.get(pointer))
            .and_then(|row| row.first())
            .map(|state| state.indicator.clone())
    };
    let hovered = Look::of(
        &r.checkbox
            .indicator(WidgetState::CHECKED | WidgetState::HOVER),
        "checkbox.indicator",
        None,
    )?;
    assert_eq!(at(1, 1), Some(hovered.clone()));
    assert_ne!(at(1, 0), Some(hovered));
    let mixed = Look::of(
        &r.checkbox
            .indicator(WidgetState::INDETERMINATE | WidgetState::HOVER),
        "checkbox.indicator",
        None,
    )?;
    assert_eq!(at(2, 1), Some(mixed.clone()));
    assert_ne!(at(2, 0), Some(mixed));
    Ok(())
}

/// How many pixels of `shot` in the column range `xs` are `color`.
fn count_in(window: &Window<'_>, shot: &[u8], xs: std::ops::Range<u32>, color: Color) -> usize {
    (0..SIZE.height as u32)
        .flat_map(|y| xs.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| near(window.pixel(shot, 1.0, x, y), color))
        .count()
}

/// kde-breeze states a focus on `checkbox.indicator` (S §2.3): a focus by
/// key rings the box alone, and nothing past it beside the label.
#[test]
fn ring_round_the_box_alone_where_the_indicator_states_focus() -> TestResult {
    let r = kde();
    let look = toggle_look(&r, Control::Checkbox)?;
    assert!(look.ring_on_indicator);
    let ring = look
        .rings
        .1
        .ok_or("kde-breeze rings a box focused by key")?;
    let mut window = Window::new(checkbox(&r, Checked::Off, true)?, SIZE)?;
    Shown::FocusedByKey.bring(&mut window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let b = indicator(&window).ok_or("no indicator")?;
    let edge = (b.x + b.width) as u32 + 6;
    assert!(count_in(&window, &shot, 0..edge, ring.color) > 0);
    assert_eq!(
        count_in(&window, &shot, edge..SIZE.width as u32, ring.color),
        0
    );
    Ok(())
}

/// Where `checkbox.indicator` states no focus the global ring goes round
/// the whole control, past the label's end. The presets that state so
/// state no `button.interaction`, under which the box takes no focus, as
/// iced's: the theme here states Qt's.
#[test]
fn ring_round_the_row_otherwise() -> TestResult {
    let Some(mut r) = Preset::ALL.iter().find_map(|&preset| {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let look = toggle_look(&r, Control::Checkbox).ok()?;
        (!look.ring_on_indicator && look.rings.1.is_some()).then_some(r)
    }) else {
        return Err("a preset rings a check box's row".into());
    };
    r.button.interaction = Some(native_theme::ButtonInteraction::QAbstractButton);
    let look = toggle_look(&r, Control::Checkbox)?;
    let ring = look.rings.1.ok_or("no ring")?;
    let mut window = Window::new(checkbox(&r, Checked::Off, true)?, SIZE)?;
    Shown::FocusedByKey.bring(&mut window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let b = bounds(&window).ok_or("no control")?;
    let past_label = (b.x + b.width - 2.0) as u32;
    assert!(
        count_in(&window, &shot, past_label..SIZE.width as u32, ring.color) > 0,
        "the ring runs past the label"
    );
    Ok(())
}

/// Space and Select toggle the focused box once for each press, at the
/// key's release, as Qt's `QAbstractButton` clicks on them; a repeat is
/// passed over; an unfocused box takes neither. Enter is no key of a check
/// box: it goes on, uncaptured, to the dialog's default button. A click on
/// a mixed box asks `true`, on an on one `false`.
#[test]
fn space_toggles_once() -> TestResult {
    let r = kde();
    let mut window = Window::new(checkbox(&r, Checked::Off, true)?, SIZE)?;
    let none = mouse::Cursor::Unavailable;
    let space = |repeat| key_press(key::Named::Space, repeat);
    assert_eq!(tap(&mut window, key::Named::Space), 0);
    window.focus(ID);
    let pressed = window.event(space(false), none);
    assert_eq!(pressed.published, 0, "toggled at the press");
    assert!(pressed.captured);
    assert_eq!(window.event(space(true), none).published, 0);
    let released = window.event(key_release(key::Named::Space), none);
    assert_eq!(released.published, 1);
    assert!(released.captured);
    assert_eq!(
        window.event(key_release(key::Named::Space), none).published,
        0
    );
    assert_eq!(tap(&mut window, key::Named::Select), 1);
    let enter = window.event(key_press(key::Named::Enter, false), none);
    assert_eq!(enter.published, 0);
    assert!(!enter.captured);
    let enter = window.event(key_release(key::Named::Enter), none);
    assert_eq!(enter.published, 0);
    assert!(!enter.captured);

    for (checked, asks) in [
        (Checked::Off, true),
        (Checked::On, false),
        (Checked::Mixed, true),
    ] {
        let asked = std::rc::Rc::new(std::cell::Cell::new(None));
        let record = std::rc::Rc::clone(&asked);
        let box_: El<'static> = framed(
            Checkbox::new(&r, "Label", checked)?
                .on_toggle_maybe(Some(move |on| record.set(Some(on)))),
        );
        let mut window = Window::new(box_, SIZE)?;
        let over = mouse::Cursor::Available(bounds(&window).ok_or("no box")?.center());
        let _ = window.event(
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            over,
        );
        let released = window.event(
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            over,
        );
        assert_eq!(released.published, 1);
        assert_eq!(asked.get(), Some(asks), "{checked:?}");
    }
    Ok(())
}

/// While Space is held on a focused check box or radio button, the
/// pointer away, the indicator shows its pressed look; the release acts
/// once; Escape, or the focus leaving, while it is held lets it go without
/// acting (`QAbstractButton`, all-lanes item 8: Breeze draws the pressed
/// fill from the first frame and toggles at the release).
#[test]
fn a_held_space_presses_and_escape_or_focus_loss_cancels() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    for control in [Control::Checkbox, Control::Radio] {
        let element = || -> Mapped<El<'static>> {
            Ok(match control {
                Control::Checkbox => framed(
                    Checkbox::new(&r, "Label", Checked::Off)?
                        .on_toggle_maybe(Some(|_| ()))
                        .id(ID),
                ),
                Control::Radio => framed(
                    Radio::new(&r, "Label", false)?
                        .on_press_maybe(Some(()))
                        .id(ID),
                ),
            })
        };
        let (rest, held) = match control {
            Control::Checkbox => (
                r.checkbox.indicator(WidgetState::NONE),
                r.checkbox.indicator(
                    WidgetState::HOVER
                        | WidgetState::PRESSED
                        | WidgetState::FOCUSED
                        | WidgetState::FOCUS_VISIBLE,
                ),
            ),
            Control::Radio => (
                r.radio.indicator(WidgetState::NONE),
                r.radio.indicator(
                    WidgetState::HOVER
                        | WidgetState::PRESSED
                        | WidgetState::FOCUSED
                        | WidgetState::FOCUS_VISIBLE,
                ),
            ),
        };
        let rest = crate::fill_of(&rest, "indicator(NONE).fill")?.ok_or("no fill")?;
        let held = crate::fill_of(&held, "indicator(PRESSED).fill")?.ok_or("no pressed fill")?;
        assert_ne!(rest, held, "{control:?}: kde-breeze fills a pressed box");
        let mut window = Window::new(element()?, SIZE)?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.focus(ID);
        let b = indicator(&window).ok_or("no indicator")?;
        let centre = (b.center_x() as u32, b.center_y() as u32);
        let redraw = |window: &mut Window<'_>| {
            let _ = window.event(
                Event::Window(window::Event::RedrawRequested(Instant::now())),
                away,
            );
        };

        assert_eq!(
            window
                .event(key_press(key::Named::Space, false), away)
                .published,
            0
        );
        redraw(&mut window);
        let shot = window.shot(1.0);
        assert!(
            near(window.pixel(&shot, 1.0, centre.0, centre.1), held),
            "{control:?}: held, {:?}",
            window.pixel(&shot, 1.0, centre.0, centre.1)
        );
        assert_eq!(
            window.event(key_release(key::Named::Space), away).published,
            1,
            "{control:?}: one action at the release"
        );
        redraw(&mut window);
        let shot = window.shot(1.0);
        assert!(
            !near(window.pixel(&shot, 1.0, centre.0, centre.1), held),
            "{control:?}: let go"
        );

        let mut window = Window::new(element()?, SIZE)?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.focus(ID);
        let _ = window.event(key_press(key::Named::Space, false), away);
        let escape = window.event(key_press(key::Named::Escape, false), away);
        assert!(escape.captured, "{control:?}: Escape taken while held");
        redraw(&mut window);
        let shot = window.shot(1.0);
        assert!(
            !near(window.pixel(&shot, 1.0, centre.0, centre.1), held),
            "{control:?}: Escape lets it go"
        );
        assert_eq!(
            window.event(key_release(key::Named::Space), away).published,
            0,
            "{control:?}: Escape cancels"
        );

        let mut window = Window::new(element()?, SIZE)?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.focus(ID);
        let _ = window.event(key_press(key::Named::Space, false), away);
        let _ = window.event(Event::Window(window::Event::Unfocused), away);
        let _ = window.event(Event::Window(window::Event::Focused), away);
        assert_eq!(
            window.event(key_release(key::Named::Space), away).published,
            0,
            "{control:?}: the focus leaving cancels"
        );
    }
    Ok(())
}

/// While Space alone holds a check box or radio button, the pointer away,
/// it is read `PRESSED` without `HOVER`: Breeze draws the hover pen only
/// for `State_MouseOver`, a key's press sets `State_Sunken` alone (all-lanes
/// item 8a). Under kde-breeze with a `HOVER` line in red, the indicator's
/// edge shows no red while the key holds it, and red once the pointer is
/// over it too.
#[test]
fn a_held_space_draws_no_hover_line_with_the_pointer_away() -> TestResult {
    use native_theme::{CheckboxRule, PartPatch, RadioRule, Stroke, ThemePatch};
    let red = native_theme::Color::new(0.9, 0.1, 0.2, 1.0);
    let line = || PartPatch::new().stroke(Stroke::uniform(1.0, red));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .checkbox(
                    CheckboxRule::new()
                        .states(WidgetState::HOVER)
                        .indicator(line()),
                )
                .radio(
                    RadioRule::new()
                        .states(WidgetState::HOVER)
                        .indicator(line()),
                ),
        )
        .resolve(&ThemeContext::light());
    let none = mouse::Cursor::Unavailable;
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    for control in [Control::Checkbox, Control::Radio] {
        let element: El<'static> = match control {
            Control::Checkbox => framed(
                Checkbox::new(&r, "Label", Checked::Off)?
                    .on_toggle_maybe(Some(|_| ()))
                    .id(ID),
            ),
            Control::Radio => framed(
                Radio::new(&r, "Label", false)?
                    .on_press_maybe(Some(()))
                    .id(ID),
            ),
        };
        let mut window = Window::new(element, SIZE)?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.focus(ID);
        let b = indicator(&window).ok_or("no indicator")?;
        let edge = (b.x as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        // Each look once its fade is over.
        let mut now = Instant::now();
        let mut edge_at = |window: &mut Window<'_>, cursor: mouse::Cursor| {
            for _ in 0..2 {
                now += Duration::from_secs(1);
                let _ = window.frame(now, cursor);
            }
            let shot = window.shot(1.0);
            window.pixel(&shot, 1.0, edge.0, edge.1)
        };
        let _ = window.event(key_press(key::Named::Space, false), away);
        let held = edge_at(&mut window, away);
        assert!(
            !near(held, to_color(red)),
            "{control:?}: held, the pointer away: {held:?}"
        );
        let _ = window.event(
            Event::Mouse(mouse::Event::CursorMoved {
                position: b.center(),
            }),
            over,
        );
        let hovered = edge_at(&mut window, over);
        // The circle's edge pixel is the line in part: nearer the red than
        // the held one, where the box's is the red.
        let off_red = |pixel: Option<[u8; 3]>| {
            let want = composite_over(to_color(red), Color::WHITE);
            pixel.map_or(f32::INFINITY, |got| {
                got.iter()
                    .zip([want.r, want.g, want.b])
                    .map(|(&got, want)| (f32::from(got) - want * 255.0).abs())
                    .sum()
            })
        };
        assert!(
            off_red(hovered) < off_red(held),
            "{control:?}: held, the pointer over it: {hovered:?}, away {held:?}"
        );
        if control == Control::Checkbox {
            assert!(near(hovered, to_color(red)), "the box's edge: {hovered:?}");
        }
    }
    Ok(())
}

/// Where the theme states no `button.interaction`, the check
/// box, the radio button and the switch answer as iced's own `checkbox`,
/// `radio` and `toggler` (iced_widget 0.14.2: each toggles at a left
/// press): a left press toggles, its release does nothing, the press gives
/// no focus, they are no Tab stops and take no focus, and they take no
/// Space, Select or Enter.
#[test]
fn without_an_interaction_the_toggles_are_iceds_own() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.button.interaction = None;
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let keys = [key::Named::Space, key::Named::Select, key::Named::Enter];
    for (what, element) in [
        ("the check box", control(&r, Control::Checkbox, false, 1.0)?),
        ("the radio button", control(&r, Control::Radio, false, 1.0)?),
    ] {
        let mut window = Window::new(element, SIZE)?;
        let (_, b, _) = placed(&window).ok_or("no control")?;
        let at = mouse::Cursor::Available(b.center());
        assert_eq!(window.event(press.clone(), at).published, 1, "{what}");
        assert_eq!(window.event(release.clone(), at).published, 0, "{what}");
        assert_eq!(window.focused(), None, "{what}");
        window.operate_chained(focusable::focus_next());
        assert_eq!(window.focused(), None, "{what}: Tab passes it");
        window.focus(ID);
        assert_eq!(window.focused(), None, "{what}: it takes no focus");
        for key in keys {
            assert_eq!(tap(&mut window, key), 0, "{what}: {key:?}");
        }
    }
    let mut window = Window::new(switch(&r, false)?, SIZE)?;
    let at = mouse::Cursor::Available(bounds(&window).ok_or("no switch")?.center());
    assert_eq!(window.event(press, at).published, 1, "the switch");
    assert_eq!(window.event(release, at).published, 0, "the switch");
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), None, "the switch: Tab passes it");
    for key in keys {
        assert_eq!(tap(&mut window, key), 0, "the switch pressed: {key:?}");
    }
    Ok(())
}

/// `focus_next` reaches the check box, the radio button and the switch in
/// order, and passes a disabled check box over.
#[test]
fn tab_reaches_checkbox_radio_switch() -> TestResult {
    let r = kde();
    let row = iced_widget::Row::new()
        .push(Element::from(
            Checkbox::new(&r, "Off", Checked::Off)?.id("disabled"),
        ))
        .push(Element::from(
            Checkbox::new(&r, "Box", Checked::On)?
                .on_toggle_maybe(Some(|_| ()))
                .id("box"),
        ))
        .push(Element::from(
            Radio::new(&r, "Radio", true)?
                .on_press_maybe(Some(()))
                .id("radio"),
        ))
        .push(crate::switch::<(), iced::Renderer>(&r, true, Some(()))?);
    let mut window = Window::new(row.into(), Size::new(600.0, 60.0))?;
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new("box")));
    window.operate_chained(focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new("radio")));
    window.operate_chained(focusable::focus_next());
    // The switch has no id; the focus has left the radio button.
    assert_eq!(window.focused(), None);
    let mut count = focusable::count();
    window.operate(&mut widget::operation::black_box(&mut count));
    match widget::operation::Operation::finish(&count) {
        widget::operation::Outcome::Some(count) => assert_eq!(count.total, 3),
        _ => return Err("no count".into()),
    }
    Ok(())
}

/// L142: a disabled radio button draws `radio.indicator(DISABLED)` and,
/// selected, `radio.dot(DISABLED | CHECKED)`.
#[test]
fn disabled_radio_draws_disabled_parts() -> TestResult {
    let r = kde();
    let radio: El<'static> = framed(Radio::new(&r, "Label", true)?.id(ID));
    let mut window = Window::new(radio, SIZE)?;
    Shown::Disabled.bring(&mut window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let b = indicator(&window).ok_or("no indicator")?;
    let q = WidgetState::DISABLED | WidgetState::CHECKED;
    let fill = crate::fill_of(&r.radio.indicator(q), "radio.indicator")?
        .ok_or("a disabled circle's fill")?;
    let dot = crate::fill_of(&r.radio.dot(q), "radio.dot")?.ok_or("a disabled dot's fill")?;
    let at = |x: f32, y: f32| window.pixel(&shot, 1.0, (b.x + x) as u32, (b.y + y) as u32);
    assert!(near(at(8.0, 8.0), dot), "{:?}", at(8.0, 8.0));
    assert!(near(at(8.0, 3.0), fill), "{:?}", at(8.0, 3.0));
    Ok(())
}

/// A disabled check box's mark and a disabled radio button's dot take the
/// disabled label's colour where the theme states the indicator's disabled
/// fill and neither of them disabled (macos-monterey dark, its mark stated
/// for every state alike), as 0.8.2's check box drew its mark; a disabled
/// mark the theme states stands (macos-monterey light), and an enabled one
/// is the theme's.
#[test]
fn an_unstated_disabled_mark_takes_the_labels_colour() -> TestResult {
    let monterey = native_theme::Theme::preset(Preset::MacosMonterey);
    let white = native_theme::Color::rgb(1.0, 1.0, 1.0);
    let mark = native_theme::IconPatch::new().color(white);
    let dot = native_theme::PartPatch::new().fill(Paint::solid(white));
    let alike = native_theme::ThemePatch::new()
        .checkbox(native_theme::CheckboxRule::new().checkmark(mark))
        .radio(native_theme::RadioRule::new().dot(dot));
    let light = monterey.clone().resolve(&ThemeContext::light());
    let dark = monterey.with_patch(alike).resolve(&ThemeContext::dark());
    let off = WidgetState::DISABLED | WidgetState::CHECKED;
    let stated = to_color(light.checkbox.checkmark(off).color);
    let label = text_color_of(&dark.checkbox.label(off)).ok_or("no disabled label")?;
    for (r, want) in [(&light, stated), (&dark, label)] {
        let look = toggle_look(r, Control::Checkbox)?;
        let mark = |look: Option<&StateLook>| look.and_then(|look| look.mark.color);
        let on = Control::Checkbox
            .checks()
            .iter()
            .position(|check| *check == WidgetState::CHECKED);
        let on = on.ok_or("no checked state")?;
        assert_eq!(mark(look.disabled.get(on)), Some(want));
        let enabled = look.states.get(on).map(|[[rest, ..], ..]| rest);
        let own = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
        assert_eq!(mark(enabled), Some(own));
    }
    let mut own = dark.radio.dot(off);
    own.fill = Paint::solid(dark.radio.label(off).color);
    own.stated |= PartStated::FILL;
    let radio = toggle_look(&dark, Control::Radio)?;
    let drawn = radio.disabled.get(1).and_then(|look| look.dot.clone());
    let drawn = drawn.ok_or("no disabled dot")?;
    let want = Look::of(&rounded_or(own, drawn.width() / 2.0), "radio.dot", None)?;
    assert!(*drawn.look() == want, "the disabled dot's look");
    Ok(())
}

/// The side of `look`'s dot selected and with the flags `state`.
fn dot_side(look: &ToggleLook, state: WidgetState) -> Option<f32> {
    let look = look.at(state | WidgetState::CHECKED)?;
    look.dot.as_ref().map(Bar::width)
}

/// The radio button's dot is `radio.dot`'s least size across, centred:
/// 6 on kde-breeze.
#[test]
fn radio_dot_at_its_size() -> TestResult {
    let r = kde();
    let look = toggle_look(&r, Control::Radio)?;
    assert_eq!(dot_side(&look, WidgetState::NONE), Some(6.0));
    let radio: El<'static> = framed(Radio::new(&r, "Label", true)?.on_press_maybe(Some(())));
    let mut window = Window::new(radio, SIZE)?;
    Shown::Rest.bring(&mut window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let b = indicator(&window).ok_or("no indicator")?;
    let fill = crate::fill_of(&r.radio.indicator(WidgetState::CHECKED), "radio.indicator")?
        .ok_or("a circle's fill")?;
    let row = (b.y + 8.0) as u32;
    let across: Vec<u32> = (2..14)
        .filter(|x| !near(window.pixel(&shot, 1.0, b.x as u32 + x, row), fill))
        .collect();
    assert_eq!(across, [5, 6, 7, 8, 9, 10], "the px of the dot");
    Ok(())
}

/// Review 55, MUST: under no raster rule (adwaita) at 1.25 a selected
/// radio's dot, drawn on its box wherever that lies
/// (`paint::paint_part_at`), is handed to the renderer on that box, centred
/// in the indicator laid between device pixels, and snapped as iced snaps
/// its own quads (`Quad::default().snap`), as is every quad of the
/// indicator.
#[test]
fn a_radio_dot_under_no_rule_is_snapped_as_iceds_own() -> TestResult {
    use crate::widgets::text_line::tests::Pens;
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(r.layout.raster_rule, None);
    assert!(
        renderer::Quad::default().snap,
        "iced's `crisp` is on in the tests"
    );
    let toggle = toggle_look(&r, Control::Radio)?;
    let side = dot_side(&toggle, WidgetState::NONE).ok_or("no dot")?;
    assert!(side > 0.0, "adwaita's radio states a dot");
    let bounds = Rectangle::new(Point::new(10.3, 10.3), Size::new(16.0, 16.0));
    let mut pens = Pens::default();
    crate::scale::with_scale(Some(1.25), || {
        draw_indicator(
            &mut pens,
            bounds,
            (&toggle, Control::Radio),
            (WidgetState::CHECKED, &IndicatorFades::default()),
            |state| toggle.at(state).cloned(),
            Color::BLACK,
            &Rectangle::with_size(Size::new(100.0, 100.0)),
        );
    });
    let quads = &pens.2;
    let centre = bounds.center();
    let dot = Rectangle::new(
        Point::new(centre.x - side / 2.0, centre.y - side / 2.0),
        Size::new(side, side),
    );
    let on = |quad: &&renderer::Quad| {
        let b = quad.bounds;
        [
            (b.x, dot.x),
            (b.y, dot.y),
            (b.width, dot.width),
            (b.height, dot.height),
        ]
        .iter()
        .all(|(got, want)| (got - want).abs() < 1e-4)
    };
    let found: Vec<_> = quads.iter().filter(on).collect();
    assert!(
        !found.is_empty(),
        "no quad on the dot's box {dot:?}: {quads:?}"
    );
    assert!(
        quads.iter().all(|quad| quad.snap),
        "unsnapped: {:?}",
        quads.iter().filter(|quad| !quad.snap).collect::<Vec<_>>()
    );
    Ok(())
}

/// The colour of a focused switch's track's line, which shows the focus
/// under kde-breeze (kde-more.md K1010, K1294).
fn focus_line(r: &ResolvedTheme) -> Result<Color, String> {
    match &r.switch.track(WidgetState::FOCUS_VISIBLE).stroke {
        native_theme::Stroke::Uniform { color, .. } => Ok(to_color(*color)),
        other => Err(format!("{other:?}")),
    }
}

/// A switch focused by a key is ringed where the theme rings one:
/// material-3, whose ring is the theme's own, given an interaction, without
/// which a switch takes no focus.
#[test]
fn a_switch_has_the_theme_s_ring() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    r.button.interaction = Some(native_theme::ButtonInteraction::QAbstractButton);
    let (_, by_key) = crate::mapping::switch_rings(&r)?;
    let ring = by_key.ok_or("material-3 rings a switch")?;
    let switch = crate::switch::<(), iced::Renderer>(&r, false, Some(()))?;
    let mut window = Window::new(framed(switch), SIZE)?;
    let all = 0..SIZE.width as u32;
    let shot = window.shot(1.0);
    assert_eq!(
        count_in(&window, &shot, all.clone(), ring.color),
        0,
        "at rest"
    );
    let _ = window.event(
        key_press(key::Named::Tab, false),
        mouse::Cursor::Unavailable,
    );
    window.operate_chained(focusable::focus_next());
    let shot = window.shot(1.0);
    assert!(
        count_in(&window, &shot, all, ring.color) > 0,
        "focused by a key"
    );
    Ok(())
}

/// The switch takes the focus at a press, shows it in its track's line
/// while focused by a key, toggles at the release of Space or Select and
/// lets Enter go on, and a disabled one holds none.
#[test]
fn switch_takes_focus_and_its_line() -> TestResult {
    let r = kde();
    let line = focus_line(&r)?;
    let switch = |enabled: bool| -> Mapped<El<'static>> {
        Ok(framed(crate::switch::<(), iced::Renderer>(
            &r,
            false,
            enabled.then_some(()),
        )?))
    };
    let mut window = Window::new(switch(true)?, SIZE)?;
    let none = mouse::Cursor::Unavailable;
    assert_eq!(
        window
            .event(key_press(key::Named::Space, false), none)
            .published,
        0
    );
    let _ = window.event(key_press(key::Named::Tab, false), none);
    window.operate_chained(focusable::focus_next());
    let shot = window.shot(1.0);
    assert!(count_in(&window, &shot, 0..SIZE.width as u32, line) > 0);
    assert_eq!(
        window
            .event(key_press(key::Named::Space, false), none)
            .published,
        0,
        "toggled at the press"
    );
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
    assert_eq!(tap(&mut window, key::Named::Select), 1);
    for event in [
        key_press(key::Named::Enter, false),
        key_release(key::Named::Enter),
    ] {
        let enter = window.event(event, none);
        assert_eq!(enter.published, 0);
        assert!(!enter.captured, "Enter is the dialog's");
    }

    let mut window = Window::new(switch(false)?, SIZE)?;
    window.operate_chained(focusable::focus_next());
    let shot = window.shot(1.0);
    assert_eq!(count_in(&window, &shot, 0..SIZE.width as u32, line), 0);
    Ok(())
}

/// Under kde-breeze a check box ringed for a focus by Tab draws no ring,
/// and a switch no focus' line, once the window is made inactive and active
/// again, the focus kept (K949; K1009 a `QCheckBox`, K1010 Kirigami's
/// `Switch`); a radio button keeps its ring, as its behaviour is not
/// measured.
#[test]
fn the_window_s_focus_regained_takes_a_toggle_s_ring() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let reactivate = |window: &mut Window<'_>| {
        for event in [window::Event::Unfocused, window::Event::Focused] {
            let _ = window.event(Event::Window(event), none);
        }
        let _ = window.event(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            none,
        );
    };
    for (control, gone) in [(Control::Checkbox, true), (Control::Radio, false)] {
        let ring = (toggle_look(&r, control)?.rings.1).ok_or("kde-breeze rings it")?;
        let mut window = Window::new(super::tests::control(&r, control, false, 1.0)?, SIZE)?;
        Shown::FocusedByKey.bring(&mut window).ok_or("no control")?;
        let shot = window.shot(1.0);
        let all = 0..SIZE.width as u32;
        assert!(
            count_in(&window, &shot, all.clone(), ring.color) > 0,
            "{control:?}"
        );
        reactivate(&mut window);
        let shot = window.shot(1.0);
        assert_eq!(
            count_in(&window, &shot, all, ring.color) == 0,
            gone,
            "{control:?}: the window active again"
        );
    }

    let line = focus_line(&r)?;
    let switch = framed(crate::switch::<(), iced::Renderer>(&r, false, Some(()))?);
    let mut window = Window::new(switch, SIZE)?;
    let _ = window.event(key_press(key::Named::Tab, false), none);
    window.operate_chained(focusable::focus_next());
    let all = 0..SIZE.width as u32;
    let shot = window.shot(1.0);
    assert!(
        count_in(&window, &shot, all.clone(), line) > 0,
        "the switch"
    );
    reactivate(&mut window);
    let shot = window.shot(1.0);
    assert_eq!(
        count_in(&window, &shot, all, line),
        0,
        "the switch: the window active again"
    );
    Ok(())
}

/// The lines of a switch's thumb and of its track, off and on, are those
/// the theme states for its state: at rest, under the pointer, with the
/// keyboard's focus and disabled, under the pointer too (kde.md D39, D40,
/// kde-more.md K223).
#[test]
fn a_switch_s_lines_follow_its_state() -> TestResult {
    let r = kde();
    let look = crate::mapping::switch_look(&r);
    let none = mouse::Cursor::Unavailable;
    let line = |part: &native_theme::PartStyle| match &part.stroke {
        native_theme::Stroke::Uniform { color, .. } => Ok(to_color(*color)),
        other => Err(format!("{other:?}")),
    };
    let mut wrong = Vec::new();
    for (state, pointed, focused) in [
        (WidgetState::NONE, false, false),
        (WidgetState::HOVER, true, false),
        (WidgetState::FOCUS_VISIBLE, false, true),
        (WidgetState::DISABLED, false, false),
        (WidgetState::DISABLED | WidgetState::HOVER, true, false),
    ] {
        for on in [false, true] {
            let enabled = !state.contains(WidgetState::DISABLED);
            let mut window = Window::new(
                framed(crate::switch::<(), iced::Renderer>(
                    &r,
                    on,
                    enabled.then_some(()),
                )?),
                SIZE,
            )?;
            let b = bounds(&window).ok_or("no switch")?;
            if focused {
                let _ = window.event(key_press(key::Named::Tab, false), none);
                window.operate_chained(focusable::focus_next());
            }
            if pointed {
                let _ = window.event(
                    Event::Mouse(mouse::Event::CursorMoved {
                        position: b.center(),
                    }),
                    mouse::Cursor::Available(b.center()),
                );
            }
            // At scale 4 the round thumb's line has a whole pixel at its top.
            let over = if pointed {
                mouse::Cursor::Available(b.center())
            } else {
                none
            };
            let shot = window.shot_under(4.0, over);
            let diameter = if on {
                look.thumb_diameter
            } else {
                look.unchecked_thumb_diameter
            };
            let (track, thumb) = crate::switch_parts(b, look.track_height, diameter, on);
            let own = if on {
                state | WidgetState::CHECKED
            } else {
                state
            };
            // The track's top row between its far end and the thumb.
            let free = if on {
                f32::midpoint(track.x, thumb.x)
            } else {
                f32::midpoint(thumb.x + thumb.width, track.x + track.width)
            };
            for (part, color, x, y) in [
                ("thumb", r.switch.thumb(own), thumb.center_x(), thumb.y),
                ("track", r.switch.track(own), free, track.y),
            ] {
                let found = window.pixel(&shot, 4.0, (x * 4.0) as u32, (y * 4.0) as u32 + 2);
                if !near(found, line(&color)?) {
                    wrong.push(format!(
                        "{part} {own:?}: {found:?}, not {:?}",
                        line(&color)?
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// While Space holds a focused switch, the pointer away, its track shows
/// `switch.track(PRESSED)`'s look from the first frame (a red fill patched
/// on kde-breeze, whose own pressed track is its track at rest); the
/// release toggles it once; Escape, or the focus leaving, while it is
/// held lets it go untoggled (all-lanes items 8 and 8a).
#[test]
fn a_held_space_presses_the_switch() -> TestResult {
    use native_theme::{PartPatch, SwitchRule, ThemePatch};
    let red = native_theme::Color::new(0.9, 0.1, 0.2, 1.0);
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new().switch(
                SwitchRule::new()
                    .states(WidgetState::PRESSED)
                    .track(PartPatch::new().fill(native_theme::Paint::solid(red))),
            ),
        )
        .resolve(&ThemeContext::light());
    let look = crate::mapping::switch_look(&r);
    let none = mouse::Cursor::Unavailable;
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    let focused = || -> Result<Window<'static>, Box<dyn std::error::Error>> {
        let mut window = Window::new(
            framed(crate::switch::<(), iced::Renderer>(&r, false, Some(()))?),
            SIZE,
        )?;
        let _ = window.event(key_press(key::Named::Tab, false), none);
        window.operate_chained(focusable::focus_next());
        Ok(window)
    };
    // A point of the track between the off thumb and the track's far end.
    let red_at = |window: &mut Window<'_>| -> Result<bool, Box<dyn std::error::Error>> {
        let b = bounds(window).ok_or("no switch")?;
        let (track, thumb) =
            crate::switch_parts(b, look.track_height, look.unchecked_thumb_diameter, false);
        let free = Rectangle {
            x: thumb.x + thumb.width,
            width: track.x + track.width - (thumb.x + thumb.width),
            ..track
        };
        let _ = window.event(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            away,
        );
        let shot = window.shot(1.0);
        Ok(near(
            window.pixel(&shot, 1.0, free.center_x() as u32, free.center_y() as u32),
            to_color(red),
        ))
    };
    let mut window = focused()?;
    assert!(!red_at(&mut window)?, "at rest");
    let held = window.event(key_press(key::Named::Space, false), away);
    assert!(held.captured && held.published == 0);
    assert!(red_at(&mut window)?, "held");
    assert_eq!(
        window.event(key_release(key::Named::Space), away).published,
        1
    );
    assert!(!red_at(&mut window)?, "let go");

    let mut window = focused()?;
    let _ = window.event(key_press(key::Named::Space, false), away);
    assert!(
        window
            .event(key_press(key::Named::Escape, false), away)
            .captured
    );
    assert!(!red_at(&mut window)?, "Escape lets it go");
    assert_eq!(
        window.event(key_release(key::Named::Space), away).published,
        0
    );

    let mut window = focused()?;
    let _ = window.event(key_press(key::Named::Space, false), away);
    let _ = window.event(Event::Window(window::Event::Unfocused), away);
    let _ = window.event(Event::Window(window::Event::Focused), away);
    assert_eq!(
        window.event(key_release(key::Named::Space), away).published,
        0,
        "the focus leaving cancels"
    );
    Ok(())
}

/// A check box or a radio button of `r`, on or off, its label a line of
/// 18, for a window at `scale`.
fn control(r: &ResolvedTheme, control: Control, on: bool, scale: f32) -> Mapped<El<'static>> {
    let label = iced_widget::text("Label")
        .size(14.0)
        .line_height(Pixels(18.0));
    let element: El<'static> = match control {
        Control::Checkbox => {
            let checked = if on { Checked::On } else { Checked::Off };
            framed(
                Checkbox::new(r, label, checked)?
                    .on_toggle_maybe(Some(|_| ()))
                    .id(ID),
            )
        }
        Control::Radio => framed(Radio::new(r, label, on)?.on_press_maybe(Some(())).id(ID)),
    };
    Ok(crate::window_scale(Some(scale), element))
}

/// The bounds of the control, its indicator and its label ([`control`]).
fn placed(window: &Window<'_>) -> Option<(Rectangle, Rectangle, Rectangle)> {
    let mut node = Layout::new(&window.node);
    while node.children().count() == 1 {
        node = node.children().next()?;
    }
    let mut children = node.children();
    let (indicator, label) = (children.next()?, children.next()?);
    Some((node.bounds(), indicator.bounds(), label.bounds()))
}

/// K183: the control is its label's line and 2 above and below it high, its
/// indicator 2 in, centred, its label 24 in; with no label 20 by 20.
#[test]
fn the_container_is_the_labels_line_and_its_padding() -> TestResult {
    let r = kde();
    for which in [Control::Checkbox, Control::Radio] {
        let window = Window::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (whole, indicator, label) = placed(&window).ok_or("no control")?;
        assert_eq!((whole.x, whole.y), (PAD, PAD));
        assert_eq!(whole.height, 22.0);
        assert_eq!(whole.width, 24.0 + label.width);
        assert_eq!((indicator.x, indicator.y), (PAD + 2.0, PAD + 3.0));
        assert_eq!((label.x, label.y), (PAD + 24.0, PAD + 2.0));
    }
    let bare = Checkbox::new(&r, iced_widget::space(), Checked::Off)?;
    let bare = framed(bare.on_toggle_maybe(Some(|_| ())));
    let window = Window::new(bare, SIZE)?;
    let whole = bounds(&window).ok_or("no control")?;
    assert_eq!(whole.size(), Size::new(20.0, 20.0));
    Ok(())
}

/// From right to left, beside a label of a fractional width and with no
/// window scale stated, the indicator starts on a whole pixel of the
/// control, its padding or less than a pixel more from the right edge.
#[test]
fn from_right_to_left_the_indicator_is_on_a_whole_pixel() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    for which in [Control::Checkbox, Control::Radio] {
        let label = iced_widget::text("Label")
            .size(14.0)
            .line_height(Pixels(18.0));
        let element: El<'static> = match which {
            Control::Checkbox => {
                framed(Checkbox::new(&rtl, label, Checked::Off)?.on_toggle_maybe(Some(|_| ())))
            }
            Control::Radio => framed(Radio::new(&rtl, label, false)?.on_press_maybe(Some(()))),
        };
        let window = Window::new(element, SIZE)?;
        let (whole, indicator, label) = placed(&window).ok_or("no control")?;
        assert_ne!(label.width.fract(), 0.0, "{which:?}: a whole label");
        assert_eq!(
            (indicator.x - whole.x).fract(),
            0.0,
            "{which:?}: {indicator:?}"
        );
        let room = whole.x + whole.width - indicator.x - indicator.width;
        assert!((2.0..3.0).contains(&room), "{which:?}: {room}");
    }
    Ok(())
}

/// K186: the hover line comes in over 100 ms and is gone in the first
/// frame after the pointer leaves, on a check box and a radio button.
#[test]
fn the_hover_line_fades_in_and_leaves_at_once() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (_, b, _) = placed(&t.window).ok_or("no control")?;
        let line = (b.x as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        let rest = t.at(0, none).px(line);
        assert!(!t.redraw, "{which:?}: at rest");
        assert_eq!(t.at(100, over).px(line), rest, "{which:?}: just on it");
        assert!(t.redraw, "{which:?}");
        let half = t.at(150, over).px(line);
        let hovered = t.at(200, over).px(line);
        assert!(!t.redraw, "{which:?}: settled");
        assert_ne!(hovered, rest, "{which:?}");
        assert_between(half, rest, hovered, 0.5, "half-way");
        assert_eq!(t.at(300, none).px(line), rest, "{which:?}: left");
    }
    Ok(())
}

/// K196: the hover line's progress runs back while it is not shown: entered
/// again 35 ms after the pointer left, its first frame stands at 0.6.
#[test]
fn the_hover_line_comes_back_from_its_hidden_progress() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (_, b, _) = placed(&t.window).ok_or("no control")?;
        let line = (b.x as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        let rest = t.at(0, none).px(line);
        let _ = t.at(100, over);
        let hovered = t.at(300, over).px(line);
        assert_eq!(t.at(400, none).px(line), rest, "{which:?}: left");
        assert_between(t.at(435, over).px(line), rest, hovered, 0.6, "back");
        assert_eq!(t.at(500, over).px(line), hovered, "{which:?}: whole");
    }
    Ok(())
}

/// Resolved for less motion than full, the hover line and the label's line
/// come whole in one frame.
#[test]
fn less_motion_changes_the_lines_at_once() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_motion(native_theme::MotionPreference::Reduced));
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (_, b, _) = placed(&t.window).ok_or("no control")?;
        let line = (b.x as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        let rest = t.at(0, mouse::Cursor::Unavailable).px(line);
        let hovered = t.at(100, over).px(line);
        assert!(!t.redraw, "{which:?}");
        assert_ne!(hovered, rest, "{which:?}");
        t.window.focus(ID);
        let _ = t.at(200, over);
        assert!(!t.redraw, "{which:?}: focused");
    }
    Ok(())
}

/// K205: any focus draws a line in the focus colour under the label, clipped
/// to the control: at scale 1 its row is the first below the control and
/// nothing shows, at scale 2 its upper device row does, from half a pixel
/// left of the label to the control's end at the label's. It fades in.
#[test]
fn the_labels_focus_line_is_clipped_to_the_control() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for (which, scale) in [
        (Control::Checkbox, 1.0),
        (Control::Checkbox, 2.0),
        (Control::Radio, 1.0),
        (Control::Radio, 2.0),
    ] {
        let color = Focus::of(WidgetState::FOCUSED)
            .underlined(ContainerLook::of(&r, which)?.underlines)
            .ok_or("no line")?
            .color;
        let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round() as u8);
        let mut t = Timed::new(control(&r, which, false, scale)?, SIZE)?;
        let (whole, _, label) = placed(&t.window).ok_or("no control")?;
        let label = text_box(label);
        let _ = t.at(0, none);
        let before = t.window.shot(scale);
        t.window.focus(ID);
        let _ = t.at(100, none);
        let _ = t.at(150, none);
        let half = t.window.shot(scale);
        let _ = t.at(200, none);
        assert!(!t.redraw);
        let after = t.window.shot(scale);
        let device = |logical: f32| (logical * scale) as u32;
        let changed: Vec<(u32, u32)> = (0..device(SIZE.height))
            .flat_map(|y| (0..device(SIZE.width)).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                t.window.pixel(&before, scale, x, y) != t.window.pixel(&after, scale, x, y)
            })
            .collect();
        if scale == 1.0 {
            assert!(changed.is_empty(), "{which:?}: {changed:?}");
            continue;
        }
        let row = device(whole.y + whole.height) - 1;
        let wanted: Vec<(u32, u32)> = (device(label.x) - 1..device(label.x + label.width))
            .map(|x| (x, row))
            .collect();
        assert_eq!(changed, wanted, "{which:?}");
        for (x, y) in wanted {
            let at = |shot: &[u8]| t.window.pixel(shot, scale, x, y);
            assert_eq!(at(&after), Some(want));
            let (Some(half), Some(before)) = (at(&half), at(&before)) else {
                return Err("no pixel".into());
            };
            assert_between(half, before, want, 0.5, "half-way");
        }
    }
    Ok(())
}

/// A theme's `container` fill and line are painted round the indicator and
/// the label, which stand inside the line and the padding; under the
/// pointer they take the hovered state's, by the container's own fades.
#[test]
fn the_container_is_painted_where_the_theme_states_it() -> TestResult {
    use native_theme::{
        CheckboxRule, Color as Native, Paint, PartPatch, RadioRule, Stroke, ThemePatch,
    };
    let part = |line, fill| {
        PartPatch::new()
            .fill(Paint::Solid(fill))
            .stroke(Stroke::uniform(2.0, line))
    };
    let [rest, hovered] = [
        part(Native::rgb(0.0, 0.0, 1.0), Native::rgb(1.0, 1.0, 0.0)),
        part(Native::rgb(1.0, 0.0, 0.0), Native::rgb(0.0, 1.0, 0.0)),
    ];
    let hover = WidgetState::HOVER;
    let patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().container(rest.clone()))
        .checkbox(CheckboxRule::new().states(hover).container(hovered.clone()))
        .radio(RadioRule::new().container(rest))
        .radio(RadioRule::new().states(hover).container(hovered));
    let boxed = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let plain = kde();
    let none = mouse::Cursor::Unavailable;
    for which in [Control::Checkbox, Control::Radio] {
        let bare = Window::new(control(&plain, which, false, 1.0)?, SIZE)?;
        let (_, bare, _) = placed(&bare).ok_or("no control")?;
        let mut t = Timed::new(control(&boxed, which, false, 1.0)?, SIZE)?;
        let (whole, indicator, label) = placed(&t.window).ok_or("no control")?;
        assert_eq!(indicator.x, bare.x + 2.0, "{which:?}: inside the line");
        let line = (whole.x as u32 + 1, whole.center_y() as u32);
        let gap = (
            ((indicator.x + indicator.width + label.x) / 2.0) as u32,
            whole.center_y() as u32,
        );
        let t = t.at(0, none);
        assert_eq!(t.px(line), [0, 0, 255], "{which:?}");
        assert_eq!(t.px(gap), [255, 255, 0], "{which:?}");
        let over = mouse::Cursor::Available(whole.center());
        let mut t = Timed::new(control(&boxed, which, false, 1.0)?, SIZE)?;
        let _ = t.at(0, none);
        let _ = t.at(100, over);
        let _ = t.at(1000, over);
        assert_eq!(t.px(line), [255, 0, 0], "{which:?}");
        assert_eq!(t.px(gap), [0, 255, 0], "{which:?}");
    }
    Ok(())
}

/// The pixels of the indicator of a control ([`control`]) of `r` settled at
/// rest, row by row.
fn indicator_pixels(
    r: &ResolvedTheme,
    which: Control,
    on: bool,
) -> Result<Vec<[u8; 3]>, Box<dyn std::error::Error>> {
    let mut t = Timed::new(control(r, which, on, 1.0)?, SIZE)?;
    let (_, b, _) = placed(&t.window).ok_or("no control")?;
    let t = t.at(0, mouse::Cursor::Unavailable);
    let (x, y) = (b.x as u32, b.y as u32);
    let (width, height) = (b.width as u32, b.height as u32);
    Ok((y..y + height)
        .flat_map(|y| (x..x + width).map(move |x| (x, y)))
        .map(|at| t.px(at))
        .collect())
}

/// K211: Breeze lays the line twice on a checked indicator. On each pixel
/// the line covers in part, what is drawn is the picture of one stroke
/// (`checked_fill_alpha` unstated) with the line laid over it once more at
/// the pixel's own coverage, read from a black line on white.
#[test]
fn a_checked_indicators_line_is_laid_twice() -> TestResult {
    use native_theme::{CheckboxRule, Paint, PartPatch, RadioRule, Stroke, ThemePatch};
    let r = kde();
    // The black line is as wide as the theme's own (the 1.001 pen), so its
    // centre lies where the theme's does (`stroke_inset`, else half it).
    let width = |part: native_theme::PartStyle| match part.stroke {
        Stroke::Uniform { width, .. } => Ok(width),
        _ => Err("a uniform line"),
    };
    let part = |width: f32| {
        PartPatch::new()
            .fill(Paint::Solid(native_theme::Color::WHITE))
            .stroke(Stroke::uniform(width, native_theme::Color::BLACK))
    };
    let black = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .checkbox(
                    CheckboxRule::new()
                        .indicator(part(width(r.checkbox.indicator(WidgetState::NONE))?)),
                )
                .radio(
                    RadioRule::new().indicator(part(width(r.radio.indicator(WidgetState::NONE))?)),
                ),
        )
        .resolve(&ThemeContext::light());
    let mut single = kde();
    single.checkbox.checked_fill_alpha = None;
    single.radio.checked_fill_alpha = None;
    for which in [Control::Checkbox, Control::Radio] {
        let (style, _) = parts(&r, which, WidgetState::CHECKED);
        let line = crate::stroke_color_of(&style).ok_or("a checked line")?;
        let cover = indicator_pixels(&black, which, false)?;
        let one = indicator_pixels(&single, which, true)?;
        let two = indicator_pixels(&r, which, true)?;
        let mut told = 0;
        for ((cover, one), two) in cover.into_iter().zip(one).zip(two) {
            let [share, ..] = cover.map(|c| 1.0 - f32::from(c) / 255.0);
            if !(0.1..0.9).contains(&share) {
                continue;
            }
            for ((one, two), line) in one.into_iter().zip(two).zip([line.r, line.g, line.b]) {
                let (one, two) = (f32::from(one), f32::from(two));
                let again = one + (line * 255.0 - one) * share;
                assert!((two - again).abs() <= 2.0, "{which:?}: {two}, not {again}");
                if (again - one).abs() > 4.0 {
                    told += 1;
                }
            }
        }
        assert!(told >= 8, "{which:?}: {told} channels tell the two apart");
    }
    Ok(())
}

/// A check box of kde-breeze with a label of its own, in `checked`.
fn checked_box(r: &ResolvedTheme, checked: Checked) -> Mapped<El<'static>> {
    Ok(framed(
        Checkbox::new(r, iced_widget::text("Label").size(14.0), checked)?
            .on_toggle_maybe(Some(|_| ())),
    ))
}

/// How far `got` stands from `a` to `b`, by the channel they differ most in.
fn part_of(got: [u8; 3], a: [u8; 3], b: [u8; 3]) -> f32 {
    let mut most = (0.0_f32, 0.0_f32);
    for ((got, a), b) in got.into_iter().zip(a).zip(b) {
        let (got, a, b) = (f32::from(got), f32::from(a), f32::from(b));
        if (b - a).abs() > most.0.abs() {
            most = (b - a, (got - a) / (b - a));
        }
    }
    most.1
}

/// K178: the fill fades in from the old one, shown whole in the first
/// frame, and out again over 100 ms, on a check box and a radio button; a
/// check turned back half-way returns from where it stands.
#[test]
fn the_checked_fill_fades_in_and_out() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (whole, b, _) = placed(&t.window).ok_or("no control")?;
        // Clear of the mark, the dot and the line.
        let fill = (b.x as u32 + 8, b.y as u32 + 3);
        let off = t.at(0, none).px(fill);
        t.window.rebuild(control(&r, which, true, 1.0)?);
        assert_eq!(t.at(100, none).px(fill), off, "{which:?}: the first frame");
        assert!(t.redraw, "{which:?}");
        let half = t.at(150, none).px(fill);
        assert_eq!(placed(&t.window).map(|(at, ..)| at), Some(whole));
        let on = t.at(200, none).px(fill);
        assert!(!t.redraw, "{which:?}: settled");
        assert_ne!(on, off, "{which:?}");
        assert_between(half, off, on, 0.5, "checking");
        t.window.rebuild(control(&r, which, false, 1.0)?);
        // Two passes, which wgpu rounds one step off the settled one's.
        assert_between(t.at(300, none).px(fill), off, on, 1.0, "the first frame");
        // 10 steps, the progress cut down to its step both ways (K49).
        assert_between(t.at(325, none).px(fill), off, on, 0.7, "unchecking");
        t.window.rebuild(control(&r, which, true, 1.0)?);
        assert_between(t.at(325, none).px(fill), off, on, 0.7, "turned back");
        assert_between(t.at(335, none).px(fill), off, on, 0.8, "on its way back");
        assert_eq!(t.at(350, none).px(fill), on, "{which:?}: back");
        assert!(!t.redraw, "{which:?}: settled");
    }
    Ok(())
}

/// kde-more.md K319 (1), M41: a disabled box fades as an enabled one: its
/// fill shown as before in the first frame after it is checked, half-way
/// 50 ms on, settled at 100 ms, on a check box and a radio button.
#[test]
fn a_disabled_box_fades_as_an_enabled_one() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let disabled = |which: Control, on: bool| -> Mapped<El<'static>> {
        let label = iced_widget::text("Label")
            .size(14.0)
            .line_height(Pixels(18.0));
        Ok(match which {
            Control::Checkbox => {
                let checked = if on { Checked::On } else { Checked::Off };
                framed(Checkbox::new(&r, label, checked)?.id(ID))
            }
            Control::Radio => framed(Radio::new(&r, label, on)?.id(ID)),
        })
    };
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(disabled(which, false)?, SIZE)?;
        let (_, b, _) = placed(&t.window).ok_or("no control")?;
        let fill = (b.x as u32 + 8, b.y as u32 + 3);
        let off = t.at(0, none).px(fill);
        t.window.rebuild(disabled(which, true)?);
        assert_eq!(t.at(100, none).px(fill), off, "{which:?}: the first frame");
        assert!(t.redraw, "{which:?}: a fade runs");
        let half = t.at(150, none).px(fill);
        let on = t.at(200, none).px(fill);
        assert!(!t.redraw, "{which:?}: settled");
        assert_ne!(on, off, "{which:?}");
        assert_between(half, off, on, 0.5, "checking, disabled");
    }
    Ok(())
}

/// K178: towards partially checked the squares come only at the end; away
/// from it they are gone in the first frame.
#[test]
fn off_to_mixed_squares_only_at_the_end() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let b = indicator(&t.window).ok_or("no indicator")?;
    // In the middle square, and between two of them.
    let square = (b.x as u32 + 8, b.y as u32 + 8);
    let between = (b.x as u32 + 8, b.y as u32 + 4);
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::Mixed)?);
    for ms in [100, 150, 199] {
        let t = t.at(ms, none);
        assert_eq!(t.px(square), t.px(between), "{ms}: a square");
        assert!(t.redraw, "{ms}");
    }
    let mark = to_color(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    assert!(near(Some(t.at(200, none).px(square)), mark), "no square");
    assert!(!t.redraw);
    t.window.rebuild(checked_box(&r, Checked::Off)?);
    let t = t.at(300, none);
    assert_eq!(t.px(square), t.px(between), "a square while unchecking");
    Ok(())
}

/// A box changed from checked to partially checked while its check still
/// fades in goes on from where it stands, the squares at the end of that
/// fade, as Breeze starts its animation on checked or not alone.
#[test]
fn a_running_check_goes_on_to_mixed() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let b = indicator(&t.window).ok_or("no indicator")?;
    let square = (b.x as u32 + 8, b.y as u32 + 8);
    // Clear of every mark and of the line.
    let fill = (b.x as u32 + 8, b.y as u32 + 3);
    let off = t.at(0, none).px(fill);
    let mut settled = Timed::new(checked_box(&r, Checked::Mixed)?, SIZE)?;
    let on = settled.at(0, none).px(fill);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let _ = t.at(100, none);
    let _ = t.at(150, none);
    t.window.rebuild(checked_box(&r, Checked::Mixed)?);
    for (ms, part) in [(150, 0.5), (185, 0.8)] {
        let t = t.at(ms, none);
        assert_between(t.px(fill), off, on, part, "the fill");
        assert_eq!(t.px(square), t.px(fill), "{ms}: a square");
        assert!(t.redraw, "{ms}");
    }
    let t = t.at(200, none);
    assert!(!t.redraw);
    let mark = to_color(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    assert!(near(Some(t.px(square)), mark), "no square");
    Ok(())
}

/// K178: from unchecked the check mark is drawn along its line while it
/// fades in: none in the first frame; 30 ms on (c 0.3, 0.6 of the line at
/// Breeze's pen of 2) the left arm stands off the fill and the right end
/// does not; 50 ms on the whole line at half; whole at 100 ms. From
/// partially checked it is whole at once.
#[test]
fn the_check_mark_is_drawn_along_while_it_fades_in() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let b = indicator(&t.window).ok_or("no indicator")?;
    let size = r.checkbox.checkmark(WidgetState::CHECKED).size;
    let centre = b.center();
    let x0 = (centre.x - size.round() / 2.0).round() as u32;
    let y0 = (centre.y - size.round() / 2.0).round() as u32;
    // On the line (4, 8) to (7, 11) to (12.5, 5.5) of 16: the pixels whose
    // centres lie 2.1 and 10.6 along its 12.0.
    let left = (x0 + 5, y0 + 9);
    let end = (x0 + 11, y0 + 6);
    // Clear of every mark and of the line.
    let fill = (b.x as u32 + 8, b.y as u32 + 3);
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let first = t.at(100, none);
    assert_eq!(first.px(left), first.px(fill), "a mark in the first frame");
    assert_eq!(first.px(end), first.px(fill), "a mark in the first frame");
    let early = t.at(130, none);
    assert_ne!(early.px(left), early.px(fill), "the left arm at 30 ms");
    assert_eq!(early.px(end), early.px(fill), "the right end at 30 ms");
    let half = t.at(150, none);
    assert_ne!(half.px(end), half.px(fill), "the right end at 50 ms");
    let mark = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
    assert!(!near(Some(half.px(end)), mark), "whole at 50 ms");
    let whole = t.at(200, none);
    assert!(near(Some(whole.px(end)), mark), "the right end at 100 ms");
    assert!(near(Some(whole.px(left)), mark), "the left arm at 100 ms");
    assert!(!t.redraw);

    let mut t = Timed::new(checked_box(&r, Checked::Mixed)?, SIZE)?;
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let at_once = t.at(100, none);
    assert!(
        near(Some(at_once.px(end)), mark),
        "from mixed, the right end"
    );
    assert!(
        near(Some(at_once.px(left)), mark),
        "from mixed, the left arm"
    );
    Ok(())
}

/// A theme that states no `checkbox.check_reveal` (kde-breeze's other data
/// kept): from unchecked the check mark is whole in its own colour from the
/// first frame on, while the box still changes (gnome-rows.md GN-92.9), and
/// so are the squares towards partially checked.
#[test]
fn the_check_mark_is_whole_at_once_where_no_reveal_is_stated() -> TestResult {
    let mut r = kde();
    r.checkbox.check_reveal = None;
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let b = indicator(&t.window).ok_or("no indicator")?;
    let size = r.checkbox.checkmark(WidgetState::CHECKED).size;
    let centre = b.center();
    let x0 = (centre.x - size.round() / 2.0).round() as u32;
    let y0 = (centre.y - size.round() / 2.0).round() as u32;
    let left = (x0 + 5, y0 + 9);
    let end = (x0 + 11, y0 + 6);
    let mark = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    for ms in [100, 130] {
        let shot = t.at(ms, none);
        assert!(shot.redraw, "the box still changes at {ms} ms");
        assert!(near(Some(shot.px(left)), mark), "the left arm at {ms} ms");
        assert!(near(Some(shot.px(end)), mark), "the right end at {ms} ms");
    }

    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let square = (b.x as u32 + 8, b.y as u32 + 8);
    let between = (b.x as u32 + 8, b.y as u32 + 4);
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::Mixed)?);
    let first = t.at(100, none);
    assert_ne!(
        first.px(square),
        first.px(between),
        "a square in the first frame"
    );
    Ok(())
}

/// kde-breeze whose check box, radio button and switch move by `timing`
/// over 100 ms.
fn moved_by(timing: native_theme::Timing) -> ResolvedTheme {
    use native_theme::{CheckboxRule, PartPatch, RadioRule, SwitchRule, ThemePatch, Transition};
    let part = PartPatch::new().transition(Some(Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing,
    }));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .checkbox(CheckboxRule::new().indicator(part.clone()))
                .radio(RadioRule::new().indicator(part.clone()))
                .switch(SwitchRule::new().thumb(part)),
        )
        .resolve(&ThemeContext::light())
}

/// A curve that leaves 0 to 1 is held to them: iced's software renderer
/// draws no colour outside them. Where it is past an end the fill, the dot
/// and the thumb are that end's.
#[test]
fn a_curve_past_its_ends_is_held_to_them() -> TestResult {
    use native_theme::Timing;
    let none = mouse::Cursor::Unavailable;
    let spring = Timing::Spring {
        mass: 1.0,
        stiffness: 4000.0,
        damping: 10.0,
    };
    for (timing, past_on) in [
        (Timing::CubicBezier(0.3, 2.0, 0.7, 2.0), Some(150)),
        (Timing::CubicBezier(0.3, -1.0, 0.7, 2.0), None),
        (spring, Some(150)),
    ] {
        let r = moved_by(timing);
        for which in [Control::Checkbox, Control::Radio] {
            let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
            let (_, b, _) = placed(&t.window).ok_or("no control")?;
            let points = [(8, 3), (8, 8)].map(|(x, y)| (b.x as u32 + x, b.y as u32 + y));
            let mut settled = Timed::new(control(&r, which, true, 1.0)?, SIZE)?;
            let settled = settled.at(0, none);
            let _ = t.at(0, none);
            for (on, start) in [(true, 100), (false, 300)] {
                t.window.rebuild(control(&r, which, on, 1.0)?);
                for ms in (0..100).step_by(5) {
                    let t = t.at(start + ms, none);
                    if on && past_on == Some(start + ms) {
                        for at in points {
                            let (got, want) = (t.px(at), settled.px(at));
                            assert_between(got, want, want, 0.0, &format!("{which:?} {timing:?}"));
                        }
                    }
                }
            }
        }
        let mut t = Timed::new(switch(&r, false)?, SIZE)?;
        let _ = t.at(0, none);
        t.window.rebuild(switch(&r, true)?);
        let _ = t.at(100, none);
        for ms in (0..100).step_by(5) {
            let moving = t.at(100 + ms, none);
            assert!(moving.redraw, "{timing:?} {ms}");
            if past_on == Some(100 + ms) {
                let b = bounds(&t.window).ok_or("no switch")?;
                let right = (b.x + b.width) as u32;
                let y = b.center_y() as u32;
                let window = t.px((right + 4, y));
                assert_eq!(t.px((right + 1, y)), window, "{timing:?}: past the track");
            }
        }
    }
    Ok(())
}

/// K179: the dot grows and fades in together, its side and its opacity the
/// check's progress, and goes the same way back.
#[test]
fn the_dot_grows_and_fades_together() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(control(&r, Control::Radio, true, 1.0)?, SIZE)?;
    let (_, b, _) = placed(&t.window).ok_or("no control")?;
    let side = dot_side(&toggle_look(&r, Control::Radio)?, WidgetState::NONE);
    assert_eq!((b.width, side), (16.0, Some(6.0)));
    let at = |x: u32, y: u32| (b.x as u32 + x, b.y as u32 + y);
    // The dot's centre, its rim (inside it at 6 wide, outside at 3), and
    // the fill alone.
    let (centre, rim, fill) = (at(8, 8), at(5, 8), at(8, 3));
    let dot = t.at(0, none).px(centre);
    assert_ne!(t.px(rim), t.px(fill));
    for (on, start) in [(false, 100), (true, 300)] {
        t.window.rebuild(control(&r, Control::Radio, on, 1.0)?);
        let first = t.at(start, none);
        let want = if on { first.px(fill) } else { dot };
        assert_eq!(first.px(centre), want, "{on}: the first frame");
        let half = t.at(start + 50, none);
        assert_between(half.px(centre), half.px(fill), dot, 0.5, "half-way");
        assert_eq!(half.px(rim), half.px(fill), "{on}: 3 wide");
        let end = t.at(start + 100, none);
        let want = if on { dot } else { end.px(fill) };
        assert_eq!(end.px(centre), want, "{on}: settled");
    }
    Ok(())
}

/// The dot grows only where the theme states `radio.dot_reveal`
/// `BreezeGrow` (K179): with it unstated, under kde-breeze's check
/// transition, the dot is whole from the first frame of checking and gone
/// from the first frame of unchecking, as iced's own radio, which has no
/// animation.
#[test]
fn the_dot_grows_only_where_its_reveal_is_stated() -> TestResult {
    let mut r = kde();
    assert_eq!(
        r.radio.dot_reveal,
        Some(native_theme::DotReveal::BreezeGrow)
    );
    r.radio.dot_reveal = None;
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(control(&r, Control::Radio, true, 1.0)?, SIZE)?;
    let (_, b, _) = placed(&t.window).ok_or("no control")?;
    let at = |x: u32, y: u32| (b.x as u32 + x, b.y as u32 + y);
    let centre = at(8, 8);
    let dot = t.at(0, none).px(centre);
    for (on, start) in [(false, 100), (true, 300)] {
        t.window.rebuild(control(&r, Control::Radio, on, 1.0)?);
        for ms in [0, 50] {
            let frame = t.at(start + ms, none);
            if on {
                assert_eq!(frame.px(centre), dot, "checking, {ms} ms: whole");
            } else {
                assert_ne!(frame.px(centre), dot, "unchecking, {ms} ms: gone");
            }
        }
    }
    Ok(())
}

/// A box and a circle that state no fades go from white to the red they have
/// under the pointer, and to the red they have on, evenly over their 100 ms,
/// asking for frames until they are there. Without the code the one under the
/// pointer is red at the first frame.
#[test]
fn an_indicator_goes_along_its_transition() -> TestResult {
    use crate::widgets::text_field::tests::reddened;
    use native_theme::{CheckboxRule, RadioRule};

    let away = mouse::Cursor::Unavailable;
    for state in [WidgetState::HOVER, WidgetState::CHECKED] {
        let r = reddened(Preset::Adwaita, state, |patch, states, part| {
            patch
                .checkbox(CheckboxRule::new().states(states).indicator(part.clone()))
                .radio(RadioRule::new().states(states).indicator(part))
        });
        for which in [Control::Checkbox, Control::Radio] {
            let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
            let (_, b, _) = placed(&t.window).ok_or("no control")?;
            // Inside the line, beside the mark and the dot.
            let inside = (b.x as u32 + 7, b.y as u32 + 4);
            let _ = t.at(0, away);
            let cursor = if state == WidgetState::HOVER {
                mouse::Cursor::Available(b.center())
            } else {
                t.window.rebuild(control(&r, which, true, 1.0)?);
                away
            };
            for (ms, share, runs) in [(1000, 0.0, true), (1050, 0.5, true), (1200, 1.0, false)] {
                let frame = t.at(ms, cursor);
                let what = format!("{which:?}, {state:?}, {ms}");
                assert_between(frame.px(inside), [255; 3], [255, 0, 0], share, &what);
                assert_eq!(frame.redraw, runs, "{what}");
            }
        }
    }
    Ok(())
}

/// Windows 11's dot, 12 wide at rest and 14 under the pointer, grows there
/// over its 250 ms and is small again at once, as the theme states 0 ms at
/// rest; the circle of a button that is not selected, which draws none, asks
/// for no frame. Without the code the dot is 12 wide under the pointer too.
#[test]
fn a_dot_goes_along_its_own_transition() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let look = toggle_look(&r, Control::Radio)?;
    let sides = [WidgetState::NONE, WidgetState::HOVER].map(|state| dot_side(&look, state));
    assert_eq!(sides, [Some(12.0), Some(14.0)]);
    let away = mouse::Cursor::Unavailable;
    let mut t = Timed::new(control(&r, Control::Radio, true, 1.0)?, SIZE)?;
    let (_, b, _) = placed(&t.window).ok_or("no control")?;
    let over = mouse::Cursor::Available(b.center());
    let _ = t.at(0, away);
    for (ms, cursor, large, runs) in [
        (1000, over, false, true),
        (1300, over, true, false),
        (2000, away, false, false),
    ] {
        let frame = t.at(ms, cursor);
        // The pixel the larger dot alone covers, and the one beside it.
        let [rim, beside] = [3, 2].map(|x| frame.px((b.x as u32 + x, b.y as u32 + 10)));
        assert_eq!(rim != beside, large, "{ms}: {rim:?}, {beside:?}");
        assert_eq!(frame.redraw, runs, "{ms}");
    }
    let mut t = Timed::new(control(&r, Control::Radio, false, 1.0)?, SIZE)?;
    let _ = t.at(0, away);
    assert!(!t.at(1000, over).redraw, "not selected");
    Ok(())
}

/// K186: a click under the resting pointer draws the hover line by the
/// check's progress: the unchecked line first, whole at the end; unchecking
/// the same with it falling, then the hover line whole.
#[test]
fn a_click_draws_the_hover_line_at_the_check_progress() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    for which in [Control::Checkbox, Control::Radio] {
        let mut t = Timed::new(control(&r, which, false, 1.0)?, SIZE)?;
        let (_, b, _) = placed(&t.window).ok_or("no control")?;
        let line = (b.x as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        let rest = t.at(0, none).px(line);
        let _ = t.at(100, over);
        let hovered = t.at(300, over).px(line);
        // The fill reaches under half the line (K208): at most 0.03 of the
        // way. The circle's line covers its pixel by less than the whole, so
        // that it shows more of itself where it is laid again (K211).
        let slack = match which {
            Control::Checkbox => 0.04,
            Control::Radio => 0.12,
        };
        let is = |got: [u8; 3], want: f32, what: &str| {
            let part = part_of(got, rest, hovered);
            assert!((part - want).abs() < slack, "{which:?} {what}: {part}");
        };
        t.window.rebuild(control(&r, which, true, 1.0)?);
        is(t.at(400, over).px(line), 0.0, "checking, the first frame");
        is(t.at(435, over).px(line), 0.3, "checking");
        is(t.at(500, over).px(line), 1.0, "checked");
        t.window.rebuild(control(&r, which, false, 1.0)?);
        is(t.at(600, over).px(line), 1.0, "unchecking, the first frame");
        is(t.at(665, over).px(line), 0.3, "unchecking");
        is(t.at(700, over).px(line), 1.0, "unchecked");
        assert!(!t.redraw, "{which:?}: settled");
    }
    Ok(())
}

/// K109: resolved for less motion a check changes in one frame, and one
/// that is running when the theme changes ends in the next.
#[test]
fn less_motion_changes_a_check_at_once() -> TestResult {
    let full = kde();
    let none = mouse::Cursor::Unavailable;
    for motion in [
        native_theme::MotionPreference::None,
        native_theme::MotionPreference::Reduced,
    ] {
        let less = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        for which in [Control::Checkbox, Control::Radio] {
            let settled = indicator_pixels(&full, which, true)?;
            for running in [false, true] {
                let first = if running { &full } else { &less };
                let mut t = Timed::new(control(first, which, false, 1.0)?, SIZE)?;
                let (_, b, _) = placed(&t.window).ok_or("no control")?;
                let _ = t.at(0, none);
                if running {
                    t.window.rebuild(control(&full, which, true, 1.0)?);
                    let _ = t.at(100, none);
                    assert!(t.at(150, none).redraw, "{which:?}: running");
                }
                t.window.rebuild(control(&less, which, true, 1.0)?);
                let t = t.at(160, none);
                assert!(!t.redraw, "{motion:?} {which:?} {running}");
                let (x, y) = (b.x as u32, b.y as u32);
                let drawn: Vec<[u8; 3]> = (y..y + 16)
                    .flat_map(|y| (x..x + 16).map(move |x| (x, y)))
                    .map(|at| t.px(at))
                    .collect();
                assert!(drawn == settled, "{motion:?} {which:?} {running}");
            }
        }
    }
    Ok(())
}

/// kde-breeze from `direction`, its switch's thumb clear, so that what the
/// track draws under it shows.
fn clear_thumb(direction: native_theme::Direction) -> ResolvedTheme {
    use native_theme::{Color as Native, Paint, PartPatch, Stroke, SwitchRule, ThemePatch};
    let clear = Native::new(0.0, 0.0, 0.0, 0.0);
    let thumb = PartPatch::new()
        .fill(Paint::solid(clear))
        .stroke(Stroke::None);
    let mut context = ThemeContext::light();
    context.direction = direction;
    let mut patch = ThemePatch::new();
    for state in [WidgetState::NONE, WidgetState::CHECKED] {
        patch = patch.switch(SwitchRule::new().states(state).thumb(thumb.clone()));
    }
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&context)
}

fn switch(r: &ResolvedTheme, on: bool) -> Mapped<El<'static>> {
    Ok(framed(crate::switch::<(), iced::Renderer>(
        r,
        on,
        Some(()),
    )?))
}

/// K190: the thumb slides in 90 ms, half-way at 45; the checked fill ends
/// at its far edge all the way, the first frame showing the old end; right
/// to left mirrored.
#[test]
fn the_on_fill_ends_at_the_thumbs_far_edge() -> TestResult {
    use native_theme::Direction;
    let none = mouse::Cursor::Unavailable;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = clear_thumb(direction);
        let look = crate::mapping::switch_look(&r);
        let (wide, thumb) = (look.track_width as u32, look.thumb_diameter as u32);
        let mut t = Timed::new(switch(&r, false)?, SIZE)?;
        let b = bounds(&t.window).ok_or("no switch")?;
        let y = b.center_y() as u32;
        // The pixel `at` in from the off end, on the track's middle row.
        let px = |t: &Timed<'_>, at: u32| {
            let left = b.x as u32;
            t.px(match direction {
                Direction::Rtl => (left + wide - 1 - at, y),
                _ => (left + at, y),
            })
        };
        let middle = wide / 2;
        let off = px(t.at(0, none), middle);
        t.window.rebuild(switch(&r, true)?);
        let fresh = {
            let mut t = Timed::new(switch(&r, true)?, SIZE)?;
            px(t.at(0, none), middle)
        };
        assert_ne!(off, fresh);
        // Where the fill ends is the thumb's far edge: its width in from the
        // off end, and half its travel further half-way.
        let travel = wide - thumb;
        for (toggled, start, ends) in [
            (true, 100, [thumb, thumb + travel / 2, wide]),
            (false, 400, [wide, thumb + travel / 2, thumb]),
        ] {
            if !toggled {
                t.window.rebuild(switch(&r, false)?);
            }
            for (ms, end) in [0, 45].into_iter().zip(ends) {
                let t = t.at(start + ms, none);
                assert!(t.redraw, "{direction:?} {toggled} {ms}");
                let what = format!("{direction:?} {toggled} {ms}");
                assert_between(px(t, 4), off, fresh, 1.0, &what);
                // Clear of the track's line where the fill ends with it.
                assert_between(px(t, end - 3), off, fresh, 1.0, &what);
                if end < wide {
                    assert_between(px(t, end + 1), off, fresh, 0.0, &what);
                }
            }
            let t = t.at(start + 90, none);
            assert!(!t.redraw, "{direction:?} {toggled}: settled");
            assert_eq!(px(t, middle), if toggled { fresh } else { off });
        }
    }
    Ok(())
}

/// Where the theme states no `switch.slide_fill`, the track takes the
/// target state's fill at once while the thumb slides by kde-breeze's
/// transition: the pixel 5 in from the on end, which the thumb reaches
/// last switching on and leaves first switching off, is the target's
/// settled colour from the first frame and half-way, as no fill follows
/// the thumb (K190's rule is the datum's).
#[test]
fn without_a_slide_fill_the_track_is_the_targets_at_once() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let mut r = clear_thumb(native_theme::Direction::Ltr);
    assert_eq!(
        r.switch.slide_fill,
        Some(native_theme::SlideFill::BreezeTrack)
    );
    r.switch.slide_fill = None;
    let wide = crate::mapping::switch_look(&r).track_width as u32;
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let b = bounds(&t.window).ok_or("no switch")?;
    let end = (b.x as u32 + wide - 5, b.center_y() as u32);
    let off = t.at(0, none).px(end);
    let on = {
        let mut t = Timed::new(switch(&r, true)?, SIZE)?;
        t.at(0, none).px(end)
    };
    assert_ne!(off, on);
    for (toggled, start, want) in [(true, 100, on), (false, 400, off)] {
        t.window.rebuild(switch(&r, toggled)?);
        for ms in [0, 45] {
            let frame = t.at(start + ms, none);
            assert_eq!(frame.px(end), want, "{toggled}, {ms} ms");
        }
    }
    Ok(())
}

/// K190: the thumb stands half-way at 45 of its 90 ms, the switch no larger
/// for it, and the track's line is the target's in the first frame.
#[test]
fn the_thumb_slides_and_the_tracks_line_is_the_targets() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let look = crate::mapping::switch_look(&r);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let b = bounds(&t.window).ok_or("no switch")?;
    let (off_track, off_thumb) =
        crate::switch_parts(b, look.track_height, look.unchecked_thumb_diameter, false);
    let (_, on_thumb) = crate::switch_parts(b, look.track_height, look.thumb_diameter, true);
    // Above the track only the thumb is drawn.
    let over = |x: f32| (x as u32, b.y as u32 + 2);
    let (left, right) = (off_thumb.center_x(), on_thumb.center_x());
    let line = |x: f32| (x as u32, off_track.y as u32);
    let window = t.at(0, none).px((b.x as u32 - 2, b.y as u32));
    let thumb = t.px(over(left));
    assert_ne!(thumb, window);
    assert_eq!(t.px(over(right)), window);
    let rest = t.px(line(right));
    t.window.rebuild(switch(&r, true)?);
    let first = t.at(100, none);
    assert_eq!(first.px(over(left)), thumb, "the first frame");
    let on_line = first.px(line(right));
    let half = t.at(145, none);
    assert_eq!(half.px(over((left + right) / 2.0)), thumb, "half-way");
    assert_eq!(half.px(over(left)), window);
    assert_eq!(half.px(over(right)), window);
    assert_eq!(bounds(&t.window), Some(b));
    let _ = t.at(190, none);
    assert!(!t.redraw);
    assert_eq!(t.px(over(right)), thumb);
    let mut on = Timed::new(switch(&r, true)?, SIZE)?;
    let settled = on.at(0, none).px(line(left));
    assert_eq!(on_line, settled, "the line of the first frame");
    assert_ne!(rest, settled);
    Ok(())
}

/// K109: resolved for less motion a switch changes in one frame, also one
/// whose thumb is sliding.
#[test]
fn less_motion_moves_the_thumb_at_once() -> TestResult {
    let full = kde();
    let less = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_motion(native_theme::MotionPreference::Reduced));
    let none = mouse::Cursor::Unavailable;
    let mut settled = Window::new(switch(&less, true)?, SIZE)?;
    let settled = settled.shot(1.0);
    for running in [false, true] {
        let first = if running { &full } else { &less };
        let mut t = Timed::new(switch(first, false)?, SIZE)?;
        let _ = t.at(0, none);
        if running {
            t.window.rebuild(switch(&full, true)?);
            let _ = t.at(100, none);
            assert!(t.at(145, none).redraw);
        }
        t.window.rebuild(switch(&less, true)?);
        assert!(!t.at(150, none).redraw, "{running}");
        assert!(t.window.shot(1.0) == settled, "{running}");
    }
    Ok(())
}

/// Under every preset, light and dark, a mixed box holds a mark in each
/// state: its middle is in the mark's colour, which stands off the box's
/// fill, where a theme that states no `marks.mixed` drew the fill alone; a
/// disabled one's stands off the fill too.
#[test]
fn a_mixed_box_shows_a_mark_under_every_preset() -> TestResult {
    const SCALE: f32 = 4.0;
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let ground = to_color(r.colors.window.background.ok_or("no window colour")?);
            for shown in Shown::ALL {
                let enabled = shown != Shown::Disabled;
                let boxed = |checked| -> Result<_, Box<dyn std::error::Error>> {
                    let control: Checkbox<'static, (), iced::Renderer> =
                        Checkbox::new(&r, iced_widget::text("Label").size(14.0), checked)?
                            .on_toggle_maybe(enabled.then_some(|_| ()))
                            .id(ID);
                    let on_ground = iced_widget::container(Element::from(control))
                        .padding(PAD)
                        .width(SIZE.width)
                        .height(SIZE.height)
                        .style(move |_| iced_widget::container::background(ground));
                    let mut window = Window::new(on_ground.into(), SIZE)?;
                    shown.bring(&mut window).ok_or("no control")?;
                    Ok(window)
                };
                let mut window = boxed(Checked::Mixed)?;
                let shot = window.shot(SCALE);
                let b = indicator(&window).ok_or("no indicator")?;
                let at = |x: f32, y: f32| {
                    window.pixel(
                        &shot,
                        SCALE,
                        ((b.x + x * b.width) * SCALE) as u32,
                        ((b.y + y * b.height) * SCALE) as u32,
                    )
                };
                // Between the middle and the box's line, clear of a mark
                // that is a line across or KDE's squares.
                let (middle, fill) = (at(0.5, 0.5), at(0.5, 0.3));
                let name = format!("{preset:?} {:?} {shown:?}", r.context.scheme);
                let mixed = r.checkbox.indicator(WidgetState::INDETERMINATE).from_state;
                let own = mixed.intersects(PartStated::FILL | PartStated::STROKE);
                let state = if own {
                    WidgetState::INDETERMINATE
                } else {
                    WidgetState::CHECKED
                };
                let look = |checked| -> Result<_, Box<dyn std::error::Error>> {
                    let mut window = boxed(checked)?;
                    let shot = window.shot(SCALE);
                    // Over the middle, clear of either mark.
                    let (x, y) = (b.x + 0.5 * b.width, b.y + 0.2 * b.height);
                    Ok(window.pixel(&shot, SCALE, (x * SCALE) as u32, (y * SCALE) as u32))
                };
                let (off, on) = (look(Checked::Off)?, look(Checked::On)?);
                let here = at(0.5, 0.2);
                if (enabled && here == off) || (!own && here != on) {
                    faults.push(format!("{name}: {here:?}, off {off:?}, on {on:?}"));
                }
                let (Some(middle), Some(fill)) = (middle, fill) else {
                    return Err("outside the window".into());
                };
                let mark = r.checkbox.checkmark(state | shown.flags());
                let [red, green, blue] = fill;
                let inked =
                    composite_over(to_color(mark.color), Color::from_rgb8(red, green, blue));
                if enabled && !near(Some(middle), inked) {
                    faults.push(format!("{name}: {middle:?}, the mark {:?}", mark.color));
                }
                if !middle.iter().zip(fill).any(|(a, b)| a.abs_diff(b) > 8) {
                    faults.push(format!("{name}: {middle:?} on {fill:?}"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// Without a `marks.mixed`, the mark of a mixed box is Lucide's `minus` at
/// the size and the stroke width the theme states for it, and where it
/// states none at the 0.7 of the box iced's own check takes.
#[test]
fn a_mixed_box_without_a_stated_mark_draws_a_minus() -> TestResult {
    let mut r = kde();
    r.marks.mixed = None;
    let look = toggle_look(&r, Control::Checkbox)?;
    let mark = |look: &ToggleLook| look.marks.get(1).cloned().flatten();
    let stated = r.checkbox.checkmark(WidgetState::INDETERMINATE);
    assert!(stated.stated.contains(IconStated::SIZE));
    let drawn = mark(&look).ok_or("no mark")?;
    assert_eq!(Some(drawn), minus(&stated, look.size), "at the stated size");
    let bare = native_theme::IconStyle::default();
    let shape = native_theme::MarkShape::Lines {
        lines: Arc::from([Arc::from([[5.0 / 24.0, 0.5], [19.0 / 24.0, 0.5]])]),
        round: true,
    };
    let own = Written::at(&shape, 14.0, Some(14.0 * (2.0 / 24.0)), Turn::Down);
    assert_eq!(minus(&bare, 20.0), own.ok(), "Lucide's own of a box of 20");
    Ok(())
}

/// A check box, a radio button and a switch focused under kde-breeze keep
/// no focus through a theme that states no `button.interaction`.
#[test]
fn a_theme_without_an_interaction_clears_the_toggles_focus() -> TestResult {
    use crate::widgets::text_field::tests::assert_no_interaction_clears_the_focus;
    assert_no_interaction_clears_the_focus("the check box", SIZE, |r| {
        control(r, Control::Checkbox, false, 1.0)
    })?;
    assert_no_interaction_clears_the_focus("the radio button", SIZE, |r| {
        control(r, Control::Radio, false, 1.0)
    })?;
    assert_no_interaction_clears_the_focus("the switch", SIZE, |r| switch(r, false))
}
