use iced_core::time::Instant;
use iced_core::widget::operation::focusable;
use iced_core::{Point, keyboard::key};
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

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
/// the whole control, past the label's end.
#[test]
fn ring_round_the_row_otherwise() -> TestResult {
    let Some(r) = Preset::ALL.iter().find_map(|&preset| {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let look = toggle_look(&r, Control::Checkbox).ok()?;
        (!look.ring_on_indicator && look.rings.1.is_some()).then_some(r)
    }) else {
        return Err("a preset rings a check box's row".into());
    };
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
        let edge_at = |window: &mut Window<'_>, cursor: mouse::Cursor| {
            let _ = window.event(
                Event::Window(window::Event::RedrawRequested(Instant::now())),
                cursor,
            );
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

/// The radio button's dot is `radio.dot`'s least size across, centred:
/// 6 on kde-breeze.
#[test]
fn radio_dot_at_its_size() -> TestResult {
    let r = kde();
    let look = toggle_look(&r, Control::Radio)?;
    assert_eq!(look.dot, 6.0);
    let radio: El<'static> = framed(Radio::new(&r, "Label", true)?.on_press_maybe(Some(())));
    let mut window = Window::new(radio, SIZE)?;
    Shown::Rest.bring(&mut window).ok_or("no control")?;
    let shot = window.shot(1.0);
    let b = indicator(&window).ok_or("no indicator")?;
    let dot =
        crate::fill_of(&r.radio.dot(WidgetState::CHECKED), "radio.dot")?.ok_or("a dot's fill")?;
    let row = (b.y + 8.0) as u32;
    let across = (b.x as u32..(b.x + b.width) as u32)
        .filter(|&x| near(window.pixel(&shot, 1.0, x, row), dot))
        .count();
    assert!((5..=6).contains(&across), "{across} px of dot");
    Ok(())
}

/// The switch takes the focus at a press, draws the ring while focused by
/// a key, toggles at the release of Space or Select and lets Enter go on,
/// and a disabled one holds none.
#[test]
fn switch_takes_focus_and_ring() -> TestResult {
    let r = kde();
    let (_, by_key) = crate::mapping::switch_rings(&r)?;
    let ring = by_key.ok_or("kde-breeze rings a switch")?;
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
    assert!(count_in(&window, &shot, 0..SIZE.width as u32, ring.color) > 0);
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
    assert_eq!(
        count_in(&window, &shot, 0..SIZE.width as u32, ring.color),
        0
    );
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
