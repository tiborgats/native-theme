//! The theme-drawn button (G3): its body in every state of every variant,
//! a checked button under the pointer, its ring, its icon and gap, its fade
//! while disabled, what it tells a screen reader, and a toolbar's button
//! that takes no focus.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Modifiers, MouseButton};
use native_theme::{ButtonQuery, ButtonVariant, PartStated};

use super::disabled_icons::{ink, inked_in};
use super::scene_read::{scene_quad_pieces, scene_quads};
use super::*;
use crate::widgets::{Button, ButtonLook};

/// The variants the theme has a rule for, which every state is drawn in; the
/// others are gpui-component's (`silent.rs`,
/// `a_variant_without_a_rule_is_components`).
const VARIANTS: [ButtonVariant; 3] = [
    ButtonVariant::Standard,
    ButtonVariant::Primary,
    ButtonVariant::Flat,
];

/// The states set by the builder: at rest, disabled, checked and default.
#[derive(Clone, Copy, Debug)]
enum Held {
    Rest,
    Disabled,
    Checked,
    Default,
}

const HELD: [Held; 4] = [Held::Rest, Held::Disabled, Held::Checked, Held::Default];

impl Held {
    fn on(self, button: Button) -> Button {
        match self {
            Held::Rest => button,
            Held::Disabled => button.disabled(true),
            Held::Checked => button.toggled(true),
            Held::Default => button.default_button(true),
        }
    }

    fn state(self) -> WidgetState {
        match self {
            Held::Rest => WidgetState::NONE,
            Held::Disabled => WidgetState::DISABLED,
            Held::Checked => WidgetState::CHECKED,
            Held::Default => WidgetState::DEFAULT,
        }
    }
}

/// The debug selector of the button of the `v`th variant in the `h`th state.
fn selector(v: usize, h: usize) -> &'static str {
    const NAMES: [[&str; 4]; 3] = [
        ["b00", "b01", "b02", "b03"],
        ["b10", "b11", "b12", "b13"],
        ["b20", "b21", "b22", "b23"],
    ];
    NAMES
        .get(v)
        .and_then(|row| row.get(h))
        .copied()
        .unwrap_or("b00")
}

/// `c` faded by `by`.
fn faded(c: Hsla, by: f32) -> Hsla {
    Hsla { a: c.a * by, ..c }
}

/// Whether `a` and `b` are the same colour within a step of 255.
pub(super) fn same(a: Hsla, b: Hsla) -> bool {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 1.5 / 255.0)
}

/// The quads painted on the box `b` (logical), edge to edge within a pixel.
pub(super) fn quads_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                let e = q.bounds;
                (e.origin.x.0 - b.origin.x.0).abs() <= 1.0
                    && (e.origin.y.0 - b.origin.y.0).abs() <= 1.0
                    && (e.size.width.0 - b.size.width.0).abs() <= 2.0
                    && (e.size.height.0 - b.size.height.0).abs() <= 2.0
            })
            .collect()
    })
}

/// The quads painted inside the box `b` (logical), within a pixel, as they
/// were recorded: a side's band is not read as a piece of the fill.
pub(super) fn quads_within(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let slack = 1.0;
        let b = b.scale(window.scale_factor());
        scene_quad_pieces(window)
            .into_iter()
            .filter(|q| {
                let e = q.bounds;
                e.origin.x.0 >= b.origin.x.0 - slack
                    && e.origin.y.0 >= b.origin.y.0 - slack
                    && e.origin.x.0 + e.size.width.0 <= b.origin.x.0 + b.size.width.0 + slack
                    && e.origin.y.0 + e.size.height.0 <= b.origin.y.0 + b.size.height.0 + slack
            })
            .collect()
    })
}

/// What the body of `part` paints, the whole faded by `whole`: its fill and
/// its line's colour, where stated.
fn wanted(part: &native_theme::PartStyle, whole: f32) -> (Option<Hsla>, Option<Hsla>) {
    let by = part.opacity.clamp(0.0, 1.0) * whole;
    let fill = crate::fill_of(part, "button.body").ok().flatten();
    let line = crate::line_of(part, "button.body")
        .filter(|(width, _)| *width > 0.0)
        .map(|(_, colour)| colour);
    (fill.map(|f| faded(f, by)), line.map(|l| faded(l, by)))
}

/// How far inside the body's box its fill ends: under the whole line, under
/// its outer half or before it, as `StrokeAlign` says.
fn fill_inset(part: &native_theme::PartStyle) -> f32 {
    use native_theme::{Stroke, StrokeAlign};
    let width = crate::line_of(part, "button.body").map_or(0.0, |(width, _)| width);
    let align = match &part.stroke {
        Stroke::Uniform { align, .. } => *align,
        Stroke::Complex(sides) => sides.align,
        _ => StrokeAlign::Inside,
    };
    match align {
        StrokeAlign::Center => width / 2.0,
        StrokeAlign::Outside => width,
        _ => 0.0,
    }
}

/// The frame of a part whose box is `b`: the box less the part's margin
/// (`button.body`'s, kde-more.md K180, K262).
pub(super) fn inside_margin(b: Bounds<Pixels>, part: &native_theme::PartStyle) -> Bounds<Pixels> {
    let m = part.margin;
    Bounds::from_corners(
        point(b.left() + px(m.left), b.top() + px(m.top)),
        point(b.right() - px(m.right), b.bottom() - px(m.bottom)),
    )
}

/// Checks the quads on `b`, the part's box, against `part`, faded by
/// `whole`.
pub(super) fn check_body(
    cx: &mut VisualTestContext,
    b: Bounds<Pixels>,
    part: &native_theme::PartStyle,
    whole: f32,
    what: &str,
) {
    check_body_ringed(cx, b, part, whole, what, None);
}

/// [`check_body`] of a focused button whose ring, a line in `ring`, may lie
/// on the body's box: that line is not read as the body's.
fn check_body_ringed(
    cx: &mut VisualTestContext,
    b: Bounds<Pixels>,
    part: &native_theme::PartStyle,
    whole: f32,
    what: &str,
    ring: Option<Hsla>,
) {
    check_quads(cx, inside_margin(b, part), part, whole, what, ring);
}

/// Checks the quads on `b`, the part's frame, against `part`, faded by
/// `whole`: for a part whose widget lays its margin outside the box it is
/// read by.
pub(super) fn check_frame(
    cx: &mut VisualTestContext,
    b: Bounds<Pixels>,
    part: &native_theme::PartStyle,
    whole: f32,
    what: &str,
) {
    check_quads(cx, b, part, whole, what, None);
}

/// [`check_frame`], a line in `ring` not read as the part's.
fn check_quads(
    cx: &mut VisualTestContext,
    b: Bounds<Pixels>,
    part: &native_theme::PartStyle,
    whole: f32,
    what: &str,
    ring: Option<Hsla>,
) {
    let quads: Vec<_> = quads_on(cx, b)
        .into_iter()
        .filter(|q| ring.is_none_or(|ring| !same(q.border_color, ring)))
        .collect();
    let (fill, line) = wanted(part, whole);
    // An opaque line of the fill's colour is the fill, drawn to the edge.
    let opaque = crate::line_of(part, "button.body").is_some_and(|(_, line)| line.a >= 1.0);
    let one_colour = line.is_some_and(|line| opaque && fill == Some(line));
    let line = line.filter(|_| !one_colour);
    if let Some(fill) = fill.filter(|f| f.a > 0.0) {
        let inset = if one_colour { 0.0 } else { fill_inset(part) };
        let filled = quads_on(cx, b.inset(px(inset)));
        assert!(
            filled
                .iter()
                .any(|q| q.background.as_solid().is_some_and(|c| same(c, fill))),
            "{what}: the fill {fill:?} in {filled:?}"
        );
    }
    let by = part.opacity.clamp(0.0, 1.0) * whole;
    let sides = crate::widgets::stroke_sides_of(part, "button.body").unwrap_or_default();
    let per_side = sides.iter().flatten().any(|side| Some(*side) != sides[0]);
    // Beside a round corner the prevailing line, which `line_of` reads, is
    // the corners' too, a side of another colour a line on its own edge.
    let round = crate::radius_of(part).is_some_and(|radius| radius > 0.0);
    if per_side && round {
        if let Some(line) = line.filter(|l| l.a > 0.0) {
            let near = quads_within(cx, b);
            assert!(
                near.iter()
                    .any(|q| q.border_widths.top.0 > 0.0 && same(q.border_color, line)),
                "{what}: the prevailing line {line:?} in {near:?}"
            );
        }
        return;
    }
    if per_side {
        // One quad per side that draws one (L28), inside the body's box.
        // A band inside the edge is drawn over the fill, composited.
        let inside = quads_within(cx, b);
        let ground = crate::fill_of(part, "button.body").ok().flatten();
        let inside_edge = matches!(
            part.stroke,
            native_theme::Stroke::Complex(ref s) if s.align == native_theme::StrokeAlign::Inside
        );
        for (colour, _) in sides
            .iter()
            .flatten()
            .filter(|(c, w)| c.a > 0.0 && *w > 0.0)
        {
            let colour = match ground {
                Some(fill) if inside_edge => crate::colors::over(fill, *colour),
                _ => *colour,
            };
            let colour = faded(colour, by);
            assert!(
                inside.iter().any(|q| {
                    let edged = [q.border_widths.top, q.border_widths.bottom]
                        .iter()
                        .chain([q.border_widths.left, q.border_widths.right].iter())
                        .any(|w| w.0 > 0.0);
                    (edged && same(q.border_color, colour))
                        || q.background.as_solid().is_some_and(|c| same(c, colour))
                }),
                "{what}: a side in {colour:?} in {inside:?}"
            );
        }
        return;
    }
    match line.filter(|l| l.a > 0.0) {
        Some(line) => {
            let near = quads_within(cx, b);
            assert!(
                near.iter()
                    .any(|q| q.border_widths.top.0 > 0.0 && same(q.border_color, line)),
                "{what}: the line {line:?} in {near:?}"
            );
        }
        None => assert!(
            quads
                .iter()
                .all(|q| q.border_widths.top.0 <= 0.0 || q.border_color.is_transparent()),
            "{what}: no line where none is stated, {quads:?}"
        ),
    }
}

/// Every variant in every state the builder sets draws `button.body` at its
/// query, light and dark, under kde-breeze, adwaita and windows-11.
#[gpui::test]
fn every_button_state_draws_its_body(cx: &mut TestAppContext) {
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let cx = window_with_resolved(
                cx,
                preset,
                ctx.clone(),
                |_| {},
                Box::new(|_, _| {
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(4.))
                        .children(VARIANTS.iter().enumerate().flat_map(|(v, variant)| {
                            HELD.iter().enumerate().map(move |(h, held)| {
                                held.on(Button::new(selector(v, h)).label("B").variant(*variant))
                                    .into_any_element()
                            })
                        }))
                        .into_any_element()
                }),
            );
            away(cx);
            for (v, variant) in VARIANTS.iter().enumerate() {
                for (h, held) in HELD.iter().enumerate() {
                    let q = ButtonQuery::from(*variant).state(held.state());
                    let part = r.button.body(q);
                    let whole = match held {
                        Held::Disabled => r.button.disabled_opacity.unwrap_or(1.0),
                        _ => 1.0,
                    };
                    let b = bounds(cx, selector(v, h));
                    let what = format!("{preset:?} {:?} {variant:?} {held:?}", ctx.scheme);
                    check_body(cx, b, &part, whole, &what);
                }
            }
        }
    }
}

/// Review of G2 G3, item 2: every variant hovered, pressed and focused by a
/// key draws `button.body` at that query, light and dark, under kde-breeze,
/// adwaita and windows-11 (the states the builder sets are
/// [`every_button_state_draws_its_body`]'s). A press focuses the button by
/// the pointer, so the pressed query holds the focus flag the theme's
/// trigger shows for such a focus.
#[gpui::test]
fn every_variant_answers_the_pointer_and_the_key(cx: &mut TestAppContext) {
    const IDS: [&str; 3] = ["v0", "v1", "v2"];
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let cx = window_with_resolved(
                cx,
                preset,
                ctx.clone(),
                |_| {},
                Box::new(|_, _| {
                    div()
                        .flex()
                        .gap(px(4.))
                        .children(IDS.iter().zip(VARIANTS).map(|(id, variant)| {
                            Button::new(*id)
                                .label("B")
                                .variant(variant)
                                .into_any_element()
                        }))
                        .child(Button::new("other").label("Other"))
                        .into_any_element()
                }),
            );
            away(cx);
            // `button/button.rs`, `ButtonVariant::hovered` and `active`.
            let [under_pointer, held] = cx.update(|_, cx| {
                let t = gpui_component::ActiveTheme::theme(cx);
                [t.button_primary_hover, t.button_primary_active]
            });
            for (id, variant) in IDS.iter().zip(VARIANTS) {
                let q = ButtonQuery::from(variant);
                // The pointer's fills, gpui-component's where no rule states
                // them: a primary button's under all but kde-breeze.
                let at = |s: WidgetState| {
                    let part = r.button.body(q.state(s));
                    let pointed = s & (WidgetState::HOVER | WidgetState::PRESSED);
                    let ruled = r.button.body(q.state(pointed)).from_state;
                    if pointed == WidgetState::NONE || ruled.contains(PartStated::FILL) {
                        return part;
                    }
                    let fill = if s.contains(WidgetState::PRESSED) {
                        held
                    } else {
                        under_pointer
                    };
                    let fill = gpui::Rgba::from(fill);
                    let fill = native_theme::Color::new(fill.r, fill.g, fill.b, fill.a);
                    let mut part = part;
                    part.fill = native_theme::Paint::Solid(fill);
                    part
                };
                let what = format!("{preset:?} {:?} {variant:?}", ctx.scheme);
                let b = bounds(cx, id);
                cx.simulate_mouse_move(b.center(), None, Modifiers::default());
                settle(cx);
                check_body(
                    cx,
                    b,
                    &at(WidgetState::HOVER),
                    1.0,
                    &format!("{what} hovered"),
                );
                cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
                settle(cx);
                let by_pointer = crate::widgets::shown_focus(
                    &r,
                    false,
                    crate::widgets::OwnTrigger::KeyboardOnly,
                    |r, s| r.button.body(q.state(s)),
                    crate::widgets::RingHomes::BUTTON,
                );
                check_body(
                    cx,
                    b,
                    &at(WidgetState::PRESSED | by_pointer),
                    1.0,
                    &format!("{what} pressed"),
                );
                cx.simulate_mouse_up(b.center(), MouseButton::Left, Modifiers::default());
                away(cx);
                cx.simulate_keystrokes("tab");
                cx.update(|window, cx| window.focus_next(cx));
                redraw(cx);
                cx.simulate_keystrokes("shift-tab");
                cx.update(|window, cx| window.focus_prev(cx));
                settle(cx);
                let shown = at(WidgetState::FOCUS_VISIBLE);
                let ring =
                    crate::widgets::part_focus(&r, &shown, crate::widgets::RingHomes::BUTTON)
                        .and_then(|(f, _)| crate::widgets::ring_stroke_color_of(&f.stroke));
                check_body_ringed(cx, b, &shown, 1.0, &format!("{what} by Tab"), ring);
            }
        }
    }
}

/// A primary button's line, and its line, label and icon pressed apart from
/// those under the pointer, each in the colour the theme states for that
/// state (L32, L35, L37): gpui-component's own button has one line colour
/// for both, no line on a primary one and one colour for its icon.
#[gpui::test]
fn a_pressed_button_has_its_own_line_label_and_icon(cx: &mut TestAppContext) {
    use native_theme::{ButtonRule, Color, IconPatch, PartPatch, Stroke, TextPatch, ThemePatch};
    let states = [
        (WidgetState::NONE, Color::rgb(0.75, 0.125, 0.125)),
        (WidgetState::HOVER, Color::rgb(0.125, 0.625, 0.125)),
        (WidgetState::PRESSED, Color::rgb(0.125, 0.125, 0.75)),
    ];
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (state, colour) in states {
        r.apply_patch(
            &ThemePatch::new().button(
                ButtonRule::new()
                    .variant(ButtonVariant::Primary)
                    .states(state)
                    .body(PartPatch::new().stroke(Stroke::uniform(1.0, colour)))
                    .label(TextPatch::new().color(colour))
                    .icon(IconPatch::new().color(colour)),
            ),
        );
    }
    let look = ButtonLook::of(&r, ButtonQuery::from(ButtonVariant::Primary), false);
    let look = look.expect("the button maps");
    let drawn = Rc::new(std::cell::Cell::new(None));
    let seen = drawn.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let seen = seen.clone();
            let icon = gpui::canvas(
                |_, _, _| {},
                move |_, (), window, _| seen.set(Some(window.text_style().color)),
            )
            .size_full();
            Button::new("b")
                .label("B")
                .icon(icon.into_any_element())
                .variant(ButtonVariant::Primary)
                .into_any_element()
        }),
    );
    let b = bounds(cx, "b");
    let labels = [look.label.rest, look.label.hovered, look.label.pressed];
    for ((state, colour), label) in states.into_iter().zip(labels) {
        if state == WidgetState::NONE {
            away(cx);
        } else if state == WidgetState::HOVER {
            cx.simulate_mouse_move(b.center(), None, Modifiers::default());
        } else {
            cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
        }
        settle(cx);
        let want = crate::hsla(colour);
        assert!(same(label, want), "{state:?}: the label in {label:?}");
        let icon = drawn.get().expect("the icon is painted");
        assert!(same(icon, want), "{state:?}: the icon in {icon:?}");
        let near = quads_within(cx, b);
        assert!(
            near.iter()
                .any(|q| q.border_widths.top.0 > 0.0 && same(q.border_color, want)),
            "{state:?}: the line in {near:?}"
        );
    }
}

/// A window of one button `b` built by `build` under `preset`.
fn one_button(
    cx: &mut TestAppContext,
    preset: Preset,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    build: fn() -> Button,
) -> &mut VisualTestContext {
    one_button_in(cx, preset, ThemeContext::light(), edit, build)
}

/// [`one_button`] under `ctx`.
fn one_button_in(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    build: fn() -> Button,
) -> &mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        preset,
        ctx,
        edit,
        Box::new(move |_, _| {
            div()
                .flex()
                .child(build())
                .child(Button::new("other").label("Other"))
                .into_any_element()
        }),
    );
    away(cx);
    cx
}

/// The pointer moved off every button, which the window's first pointer
/// position, its top left, lies on, and the looks settled.
pub(super) fn away(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    settle(cx);
}

/// Lets a look's transition end.
pub(super) fn settle(cx: &mut VisualTestContext) {
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(2000));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
}

/// Hovered and pressed, a standard and a primary button draw
/// `button.body(HOVER)` and `button.body(PRESSED)`; a checked one draws
/// `button.body(CHECKED | HOVER)` under the pointer and `CHECKED | PRESSED`
/// pressed (L33: a checked button answers the pointer).
#[gpui::test]
fn a_checked_button_answers_the_pointer(cx: &mut TestAppContext) {
    let builds: [(ButtonQuery, fn() -> Button); 3] = [
        (ButtonQuery::from(ButtonVariant::Standard), || {
            Button::new("b").label("B")
        }),
        (ButtonQuery::from(ButtonVariant::Primary), || {
            Button::new("b").label("B").variant(ButtonVariant::Primary)
        }),
        (
            ButtonQuery::from(ButtonVariant::Standard).state(WidgetState::CHECKED),
            || Button::new("b").label("B").toggled(true),
        ),
    ];
    for (query, build) in builds {
        let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let cx = one_button(cx, Preset::KdeBreeze, |_| {}, build);
        let b = bounds(cx, "b");
        let at = |extra: WidgetState| r.button.body(query.state(query.state | extra));
        check_body(cx, b, &at(WidgetState::NONE), 1.0, "at rest");
        cx.simulate_mouse_move(b.center(), None, Modifiers::default());
        settle(cx);
        check_body(cx, b, &at(WidgetState::HOVER), 1.0, "hovered");
        cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
        settle(cx);
        check_body(cx, b, &at(WidgetState::PRESSED), 1.0, "pressed");
        cx.simulate_mouse_up(b.center(), MouseButton::Left, Modifiers::default());
    }
}

/// Whether the button draws a focus ring now.
fn ringed(cx: &mut VisualTestContext) -> bool {
    redraw(cx);
    cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
        .is_some()
}

/// 5369: under kde-breeze, which says keyboard only, a click focuses the
/// button with no ring; a Tab rings it, and the ring stays while the pointer
/// moves over it and away, until the focus moves.
#[gpui::test]
fn the_ring_stays_until_the_focus_moves(cx: &mut TestAppContext) {
    let cx = one_button(
        cx,
        Preset::KdeBreeze,
        |_| {},
        || Button::new("b").label("B"),
    );
    let b = bounds(cx, "b");
    assert!(!ringed(cx), "no ring at rest");
    cx.simulate_click(b.center(), Modifiers::default());
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "a click focuses it"
    );
    assert!(!ringed(cx), "no ring after a click, keyboard only");
    // The harness binds no Tab: the key is pressed, and the focus moved as
    // the key would move it.
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    redraw(cx);
    cx.simulate_keystrokes("shift-tab");
    cx.update(|window, cx| window.focus_prev(cx));
    assert!(ringed(cx), "a ring after a key");
    let ring = bounds(cx, crate::widgets::FOCUS_RING_SELECTOR);
    assert!(ring.contains(&b.center()), "round the button");
    cx.simulate_mouse_move(b.center(), None, Modifiers::default());
    assert!(ringed(cx), "the ring stays as the pointer comes");
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    assert!(ringed(cx), "and goes");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    redraw(cx);
    assert!(
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .is_none_or(|ring| !ring.contains(&b.center())),
        "the ring moved on with the focus"
    );
}

/// The window made inactive and the ring asked for, then made active again.
fn inactive_then_active(cx: &mut VisualTestContext) -> bool {
    cx.deactivate_window();
    let inactive = ringed(cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    inactive
}

/// K949, K1009, K1010: under kde-breeze, whose trigger is keyboard only, a
/// window made inactive keeps the ring a Tab gave; made active again, it
/// gives the focus back as no key's, so the ring is gone while the button
/// keeps the focus, until a key moves the focus. Under adwaita, which
/// states no trigger, the toolkit's own answer stands: the ring stays.
#[gpui::test]
fn a_window_made_active_again_gives_the_focus_back_with_no_ring(base: &mut TestAppContext) {
    let cx = one_button(
        base,
        Preset::KdeBreeze,
        |_| {},
        || Button::new("b").label("B"),
    );
    activate(cx);
    tab_onto_first(cx);
    assert!(ringed(cx), "a ring after a key");
    assert!(inactive_then_active(cx), "inactive: the ring kept");
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "the focus given back"
    );
    assert!(!ringed(cx), "active again: no ring");
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    assert!(!ringed(cx), "a pointer move brings none");
    tab_onto_first(cx);
    assert!(ringed(cx), "a key moving the focus rings it again");

    let cx = one_button(
        base,
        Preset::Adwaita,
        |_| {},
        || Button::new("b").label("B"),
    );
    activate(cx);
    tab_onto_first(cx);
    assert!(ringed(cx), "adwaita: a ring after a key");
    assert!(inactive_then_active(cx), "adwaita: inactive, the ring kept");
    assert!(ringed(cx), "adwaita: active again, the ring kept");
}

/// Whether a quad on the box `b` draws a line in `colour`.
fn lined_on(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    quads_on(cx, b)
        .iter()
        .any(|q| q.border_widths.top.0 > 0.0 && same(q.border_color, colour))
}

/// The focus moved onto `b`, the first of two buttons, by the keyboard: off
/// it with Tab and back with Shift+Tab, a frame between, as the keys would
/// move it (the harness binds neither).
fn tab_onto_first(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    redraw(cx);
    cx.simulate_keystrokes("shift-tab");
    cx.update(|window, cx| window.focus_prev(cx));
    settle(cx);
}

/// Review of G2 G3, item 1: under kde-breeze, which states the focused
/// body for a focus that followed a key (`button.body(FOCUS_VISIBLE)`: the
/// Highlight line, and a flat button's own), a standard and a flat button
/// focused by Tab draw that body, light and dark; focused by a click, which
/// the theme's keyboard-only trigger does not show, they draw the rest look.
#[gpui::test]
fn a_focus_by_key_draws_the_focused_body(cx: &mut TestAppContext) {
    let builds: [(ButtonVariant, fn() -> Button); 2] = [
        (ButtonVariant::Standard, || Button::new("b").label("B")),
        (ButtonVariant::Flat, || {
            Button::new("b").label("B").variant(ButtonVariant::Flat)
        }),
    ];
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for (variant, build) in builds {
            let what = format!("{:?} {variant:?}", ctx.scheme);
            let at = |s: WidgetState| r.button.body(ButtonQuery::from(variant).state(s));
            let rest = at(WidgetState::NONE);
            let shown = at(WidgetState::FOCUS_VISIBLE);
            let focus_line = wanted(&shown, 1.0).1.filter(|l| l.a > 0.0);
            assert!(
                focus_line.is_some() && wanted(&rest, 1.0).1 != focus_line,
                "{what}: the theme no longer tells the focused body apart"
            );
            let cx = one_button_in(cx, Preset::KdeBreeze, ctx.clone(), |_| {}, build);
            let b = bounds(cx, "b");
            cx.simulate_click(b.center(), Modifiers::default());
            away(cx);
            assert!(
                cx.update(|window, cx| window.focused(cx).is_some()),
                "{what}: a click focuses it"
            );
            check_body(cx, b, &rest, 1.0, &format!("{what} clicked"));
            let frame = inside_margin(b, &rest);
            if let Some(line) = focus_line {
                assert!(
                    !lined_on(cx, frame, line),
                    "{what}: no focused line after a click"
                );
            }
            tab_onto_first(cx);
            check_body(cx, b, &shown, 1.0, &format!("{what} by Tab"));
            if let Some(line) = focus_line {
                assert!(
                    lined_on(cx, frame, line),
                    "{what}: the focused line after Tab"
                );
            }
        }
    }
}

/// 4734, 3148: the icon stands at `button.icon`'s size, else 1 rem, and the
/// label `button.icon_text_gap` after it.
#[gpui::test]
fn icon_and_label_gap_and_icon_size(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = one_button(
        cx,
        Preset::KdeBreeze,
        |_| {},
        || {
            Button::new("b")
                .icon(gpui_component::IconName::Check)
                .label("Save")
        },
    );
    let (icon, label) = (bounds(cx, "b-icon"), bounds(cx, "b-label"));
    let look = ButtonLook::of(&r, ButtonQuery::default(), false).ok();
    let rem = cx.update(|window, _| window.rem_size());
    let size = look
        .as_ref()
        .and_then(|look| look.icon_size)
        .unwrap_or_else(|| crate::widgets::BUTTON_ICON_SIZE.to_pixels(rem));
    assert_eq!(icon.size, gpui::size(size, size), "the icon's size");
    assert_eq!(
        label.left() - icon.right(),
        px(r.button.icon_text_gap),
        "the gap"
    );
}

/// K246: right to left a push button's icon stands right of its label, the
/// two centred together as left to right, the gap the same.
#[gpui::test]
fn right_to_left_the_icon_stands_right_of_the_label(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = one_button(
        cx,
        Preset::KdeBreeze,
        |_| {},
        || {
            Button::new("b")
                .icon(gpui_component::IconName::Check)
                .label("Save")
        },
    );
    let (b, icon, label) = (bounds(cx, "b"), bounds(cx, "b-icon"), bounds(cx, "b-label"));
    assert_eq!(
        icon.left() - label.right(),
        px(r.button.icon_text_gap),
        "the icon right of the label: {icon:?} {label:?}"
    );
    let (lead, trail) = (label.left() - b.left(), b.right() - icon.right());
    assert!(
        (f32::from(lead) - f32::from(trail)).abs() <= 1.0,
        "centred together: {lead:?} and {trail:?} in {b:?}"
    );
}

/// `button.disabled_opacity` fades a disabled button whose look the theme
/// states at rest alone (adwaita), and not one it states disabled colours
/// for (kde-breeze).
#[gpui::test]
fn a_disabled_button_fades_by_its_opacity(cx: &mut TestAppContext) {
    for (preset, shown) in [(Preset::Adwaita, 0.75), (Preset::KdeBreeze, 1.0)] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let part = r.button.body(WidgetState::DISABLED);
        assert_eq!(
            part.fill == r.button.body(WidgetState::NONE).fill,
            preset == Preset::Adwaita,
            "precondition: {preset:?}"
        );
        let cx = one_button(
            cx,
            preset,
            |r| r.button.disabled_opacity = Some(0.75),
            || Button::new("b").label("B").disabled(true),
        );
        let b = bounds(cx, "b");
        check_body(cx, b, &part, shown, &format!("{preset:?}, disabled"));
    }
}

/// kde-more.md K224 (measured): a disabled button's icon of one colour is
/// #8a8a8a on its body in light and #929395 in dark, its grey at half its
/// alpha: the colour the icon is drawn in, read while it is painted.
#[gpui::test]
fn a_disabled_buttons_icon_is_grey_at_half_its_alpha(cx: &mut TestAppContext) {
    for (ctx, want) in [
        (ThemeContext::light(), [0x8a, 0x8a, 0x8a]),
        (ThemeContext::dark(), [0x92, 0x93, 0x95]),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let body = r.button.body(WidgetState::DISABLED);
        let Ok(Some(body)) = crate::fill_of(&body, "button.body(DISABLED)") else {
            panic!("kde-breeze states the disabled button's fill");
        };
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx)),
            Box::new(move |_, _| {
                Button::new("b")
                    .icon(ink())
                    .disabled(true)
                    .into_any_element()
            }),
        );
        redraw(cx);
        let icon = inked_in(cx, "b-icon").to_rgb();
        let ground = body.to_rgb();
        let got = [(icon.r, ground.r), (icon.g, ground.g), (icon.b, ground.b)]
            .map(|(over, under)| ((over * icon.a + under * (1.0 - icon.a)) * 255.0).round() as u8);
        assert!(
            got.iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) <= 1),
            "{got:02x?} where {want:02x?} was measured"
        );
    }
}

/// kde-more.md K268 (measured): KDE draws a hovered or pressed tool
/// button's one-colour icon lightened, #232629 as #595d61 in light and
/// #fcfcfc as #fdfdfd in dark; kde-breeze states that colour with
/// `Lightened`, and it is painted as stated, not lightened again. Under the
/// pointer, the colour the icon is drawn in, read while it is painted.
#[gpui::test]
fn a_hovered_tool_buttons_icon_takes_its_lightened_colour(cx: &mut TestAppContext) {
    let rgb8 = |c: gpui::Hsla| {
        let c = c.to_rgb();
        [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8)
    };
    for (ctx, rest, lit) in [
        (
            ThemeContext::light(),
            [0x23, 0x26, 0x29],
            [0x59, 0x5d, 0x61],
        ),
        (ThemeContext::dark(), [0xfc, 0xfc, 0xfc], [0xfd, 0xfd, 0xfd]),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let look = ButtonLook::of(&r, ButtonQuery::default(), true).expect("a look");
        assert_eq!(rgb8(look.icon.rest), rest, "{ctx:?}: at rest");
        assert_eq!(rgb8(look.icon.hovered), lit, "{ctx:?}: under the pointer");
        assert_eq!(rgb8(look.icon.pressed), lit, "{ctx:?}: pressed");
        let drawn = Rc::new(std::cell::Cell::new(None));
        let seen = drawn.clone();
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx.clone())),
            Box::new(move |_, _| {
                let seen = seen.clone();
                let icon = gpui::canvas(
                    |_, _, _| {},
                    move |_, (), window, _| seen.set(Some(window.text_style().color)),
                )
                .size_full();
                // Away from the window's corner, where the pointer starts.
                div()
                    .p(px(50.))
                    .child(
                        Button::new("b")
                            .toolbar()
                            .icon(icon.into_any_element())
                            .accessibility_label("New"),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let painted = drawn.get().expect("the icon is painted");
        assert_eq!(rgb8(painted), rest, "{ctx:?}: painted at rest");
        let middle = bounds(cx, "b").center();
        cx.simulate_mouse_move(middle, None, Modifiers::default());
        redraw(cx);
        let painted = drawn.get().expect("the icon is painted");
        assert_eq!(rgb8(painted), lit, "{ctx:?}: painted under the pointer");
    }
}

/// `IconRenderingMode::Lightened`'s contract: an icon of one colour whose
/// style states no colour takes its label's lightened, one whose style
/// states its colour takes it as stated, and either at the stated opacity.
#[test]
fn a_one_colour_icon_is_lightened_where_its_colour_is_the_labels() {
    use native_theme::{Color, IconRenderingMode, IconStated, IconStyle};
    let rgb8 = |c: gpui::Hsla| {
        let c = c.to_rgb();
        ([c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8), c.a)
    };
    let mut icon = IconStyle::default();
    icon.rendering_mode = IconRenderingMode::Lightened;
    icon.opacity = 0.5;
    icon.stated |= IconStated::RENDERING_MODE | IconStated::OPACITY;
    let label = Color::from_srgb8(0x23, 0x26, 0x29, 0xff);
    let drawn = crate::at_icon_opacity(&icon, crate::hsla(label));
    assert_eq!(
        rgb8(drawn),
        ([0x59, 0x5d, 0x61], 0.5),
        "the label's, lightened"
    );
    icon.color = Color::from_srgb8(0x59, 0x5d, 0x61, 0xff);
    icon.stated |= IconStated::COLOR;
    let drawn = crate::icon_color(&icon);
    assert_eq!(
        rgb8(drawn),
        ([0x59, 0x5d, 0x61], 0.5),
        "the stated, as it is"
    );
}

/// K268 (measured): KDE lightens each channel of a hovered tool button's
/// icon in its own colours, ⌊255 (v / 255)^(1 / 1.9)⌋: #f67400 as #faa800,
/// #232629 as #595d61. A picture on a kde-breeze tool button is drawn so
/// under the pointer and pressed (`icons::lightened_icon`), also where the
/// file is one that refuses (a style sheet that could select the group it
/// adds), and as it is at rest.
#[test]
fn a_pictures_colours_are_lightened_on_a_hovered_tool_button() {
    use super::disabled::{assert_close, no_gpu, pixels_held};
    use native_theme::icons::IconData;
    if no_gpu() {
        return;
    }
    let square = |colour: &str, more: &str| {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">{more}<rect width="16" height="16" fill="{colour}"/></svg>"#
        );
        IconData::Svg(svg.into_bytes().into())
    };
    let refused = "<style>*{stroke:none}</style>";
    assert!(native_theme::icons::lightened_icon(&square("#f67400", refused)).is_err());
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (colour, rest, lit) in [
        ("#f67400", 0xf67400, 0xfaa800),
        ("#232629", 0x232629, 0x595d61),
    ] {
        for more in ["", refused] {
            let on = Some([14.0, 16.0]);
            for (pointer, held, want) in [(None, false, rest), (on, false, lit), (on, true, lit)] {
                let icon = square(colour, more);
                let build: Build = Box::new(move |_, _| {
                    let button = Button::new("b").toolbar().icon(icon.clone());
                    div().w(px(40.)).h(px(40.)).child(button).into_any_element()
                });
                let at = pixels_held(&r, false, pointer, held, build);
                let what = format!("{colour} {more} {pointer:?}, held {held}");
                assert_close(at(14, 16), want, &what);
            }
        }
    }
}

/// The node the button `button` writes as it renders, theme-drawn.
fn node_of(button: Button, window: &mut Window, cx: &mut gpui::App) -> accesskit::Node {
    let built = button.built(None, window, cx).ok();
    assert!(built.is_some(), "theme-drawn under kde-breeze");
    a11y_node(accesskit::Role::Button, built, window, cx)
}

/// A button's name is its accessibility label, else its label, its tooltip
/// its description; an icon-only one is named by its tooltip; a toggle
/// button tells its state.
#[gpui::test]
fn the_accessibility_tree_names_a_button(cx: &mut TestAppContext) {
    let nodes: Rc<RefCell<Vec<accesskit::Node>>> = Rc::default();
    let n = nodes.clone();
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let n = n.clone();
            gpui::canvas(
                move |_, window, cx| {
                    *n.borrow_mut() = vec![
                        node_of(
                            Button::new("a").label("Save").tooltip("Saves the file"),
                            window,
                            cx,
                        ),
                        node_of(
                            Button::new("b")
                                .icon(gpui_component::IconName::Check)
                                .tooltip("Saves the file"),
                            window,
                            cx,
                        ),
                        node_of(Button::new("c").label("Bold").toggled(true), window, cx),
                        node_of(Button::new("e").label("Italic").toggled(false), window, cx),
                        node_of(
                            Button::new("d")
                                .label("Shown")
                                .accessibility_label("Announced"),
                            window,
                            cx,
                        ),
                    ];
                },
                |_, (), _, _| {},
            )
            .size_full()
            .into_any_element()
        }),
    );
    let nodes = nodes.take();
    let read: Vec<_> = nodes
        .iter()
        .map(|node| {
            (
                node.label().map(str::to_owned),
                node.description().map(str::to_owned),
                node.toggled(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                Some("Save".to_owned()),
                Some("Saves the file".to_owned()),
                None
            ),
            (Some("Saves the file".to_owned()), None, None),
            (
                Some("Bold".to_owned()),
                None,
                Some(accesskit::Toggled::True)
            ),
            (
                Some("Italic".to_owned()),
                None,
                Some(accesskit::Toggled::False)
            ),
            (Some("Announced".to_owned()), None, None),
        ]
    );
}

/// Review of G2 G3, item 4: a loading button is faded to
/// `LOADING_OPACITY` as a whole, shows the spinner in the icon's place,
/// swallows a click and stays a Tab stop.
#[gpui::test]
fn a_loading_button_is_inert_faded_and_a_tab_stop(cx: &mut TestAppContext) {
    let clicks: Rc<RefCell<usize>> = Rc::default();
    let c = clicks.clone();
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let c = c.clone();
            Button::new("l")
                .icon(gpui_component::IconName::Check)
                .label("Saving")
                .loading(true)
                .on_click(move |_, _, _| *c.borrow_mut() += 1)
                .into_any_element()
        }),
    );
    redraw(cx);
    let b = bounds(cx, "l");
    check_body(
        cx,
        b,
        &r.button.body(WidgetState::NONE),
        crate::widgets::LOADING_OPACITY,
        "loading",
    );
    let icon = bounds(cx, "l-icon");
    assert!(
        cx.debug_bounds("native-spinner")
            .is_some_and(|s| icon.contains(&s.center())),
        "the spinner in the icon's place"
    );
    cx.simulate_click(b.center(), Modifiers::default());
    redraw(cx);
    assert_eq!(*clicks.borrow(), 0, "the click is swallowed");
    cx.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
    });
    redraw(cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "still a Tab stop"
    );
}

/// `toolbar.text_button_as_push_button` (adwaita: true, gnome-black-box.md
/// GN-51): a toolbar's button showing a text and no icon is drawn with
/// `button.body`'s fill at rest, a push button's; an icon button beside it
/// keeps `toolbar.button`'s look, which fills nothing at rest; with the
/// datum unstated the text button keeps the toolbar's look too.
#[gpui::test]
fn a_toolbar_text_button_is_drawn_as_a_push_button_where_stated(cx: &mut TestAppContext) {
    let stated = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(stated.toolbar.text_button_as_push_button, Some(true));
    let push = match crate::fill(&stated.button.body(ButtonQuery::default()), "button.body") {
        Ok(fill) => fill,
        Err(e) => panic!("adwaita states a push button's fill: {e:?}"),
    };
    let mut unstated = stated.clone();
    unstated.toolbar.text_button_as_push_button = None;
    for (r, want) in [(stated, true), (unstated, false)] {
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .child(Button::new("text").toolbar().label("Save"))
                    .child(
                        Button::new("icon")
                            .toolbar()
                            .icon(gpui_component::IconName::Close)
                            .accessibility_label("Close"),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        // The fill fades as the pointer leaves (gnome-rows.md GN-30).
        settle(cx);
        let filled = |cx: &mut VisualTestContext, name: &'static str| {
            let b = bounds(cx, name);
            cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                scene_quads(window).iter().any(|q| {
                    q.background.as_solid() == Some(push) && b.contains(&q.bounds.center())
                })
            })
        };
        assert_eq!(filled(cx, "text"), want, "the text button, datum {want}");
        assert!(!filled(cx, "icon"), "the icon button, datum {want}");
    }
}

/// MAC-57.16: a tool button 36 by 36 with the continuous curve at 18 is a
/// circle, one quad of radius 18; one 50 wide keeps the curve, drawn as a
/// path. Without the check the square one is a path too.
#[gpui::test]
fn a_square_tool_button_is_a_circle(cx: &mut TestAppContext) {
    use crate::widgets::frame::take_paths;
    use native_theme::{Color, Corners, Edges, Paint, PartPatch, ThemePatch, ToolbarRule};
    let fill = Color::new(0.8, 0.1, 0.1, 1.0);
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let body = PartPatch::new()
        .fill(Paint::Solid(fill))
        .corners(Corners::continuous(18.0))
        .margin(Edges::ZERO)
        .padding(Edges::ZERO)
        .min_size([None, Some(36.0)]);
    r.apply_patch(&ThemePatch::new().toolbar(ToolbarRule::new().button(body)));
    for (width, circle) in [(36.0, true), (50.0, false)] {
        r.toolbar.image_button_width = Some(width);
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                let button = Button::new("b")
                    .toolbar()
                    .icon(gpui_component::IconName::Close);
                div().flex().child(button).into_any_element()
            }),
        );
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        // The fill fades as the pointer leaves (gnome-rows.md GN-30).
        settle(cx);
        take_paths();
        repaint(cx);
        assert_eq!(
            bounds(cx, "b").size,
            gpui::size(px(width), px(36.)),
            "precondition"
        );
        let red = |drawn| super::dimmed::same(drawn, crate::hsla(fill));
        let paths = take_paths();
        assert_eq!(
            paths.iter().any(|(_, _, drawn)| red(*drawn)),
            !circle,
            "{width} wide, as a path"
        );
        let radius = cx.update(|window, _| {
            let scale = window.scale_factor();
            scene_quads(window)
                .into_iter()
                .find(|quad| quad.background.as_solid().is_some_and(red))
                .map(|quad| quad.corner_radii.top_left.0 / scale)
        });
        assert_eq!(radius, circle.then_some(18.0), "{width} wide, as a quad");
    }
}

/// `toolbar.text_button_stroke` (macos-rows.md MAC-54.2): under
/// macos-monterey a toolbar's button that shows a text has a line 1 wide
/// inside its edge, #dfdfdf light and #414141 dark; one of an icon alone has
/// none, and a line `toolbar.button` states as none under the pointer takes
/// the text's away. Without the field the text's had none either.
#[gpui::test]
fn a_tool_button_with_a_text_has_its_line(base: &mut TestAppContext) {
    use native_theme::{Color, PartPatch, Stroke, ThemePatch, ToolbarRule};
    for (ctx, grey) in [
        (ThemeContext::light(), 0xdf as f32 / 255.0),
        (ThemeContext::dark(), 0x41 as f32 / 255.0),
    ] {
        let line = Color::new(grey, grey, grey, 1.0);
        let mut r = preset_resolved(Preset::MacosMonterey, &ctx);
        r.toolbar.text_button_stroke = Some(Stroke::uniform(1.0, line));
        let none = PartPatch::new().stroke(Stroke::None);
        r.apply_patch(
            &ThemePatch::new().toolbar(ToolbarRule::new().states(WidgetState::HOVER).button(none)),
        );
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .child(Button::new("text").toolbar().label("Save"))
                    .child(
                        Button::new("icon")
                            .toolbar()
                            .icon(gpui_component::IconName::Close)
                            .accessibility_label("Close"),
                    )
                    .into_any_element()
            }),
        );
        let lined = |cx: &mut VisualTestContext, name: &'static str| {
            settle(cx);
            let b = bounds(cx, name);
            let scale = cx.update(|window, _| window.scale_factor());
            quads_on(cx, b)
                .iter()
                .find(|q| same(q.border_color, crate::hsla(line)) && q.border_widths.top.0 > 0.0)
                .map(|q| q.border_widths.top.0 / scale)
        };
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        assert_eq!(lined(cx, "text"), Some(1.0), "{grey}: with a text");
        assert_eq!(lined(cx, "icon"), None, "{grey}: an icon alone");
        let over = bounds(cx, "text").center();
        cx.simulate_mouse_move(over, None, Modifiers::default());
        assert_eq!(lined(cx, "text"), None, "{grey}: under the pointer");
    }
}

/// Under kde-breeze, whose toolbar buttons take no focus (K140), a
/// toolbar's button is no Tab stop and a press leaves the focus where it
/// is, and the press still acts.
#[gpui::test]
fn a_toolbar_button_takes_no_focus_under_kde(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.toolbar.button_focus,
        Some(native_theme::ToolbarButtonFocus::Never)
    );
    let clicks: Rc<RefCell<usize>> = Rc::default();
    let c = clicks.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let c = c.clone();
            Button::new("t")
                .toolbar()
                .label("T")
                .on_click(move |_, _, _| *c.borrow_mut() += 1)
                .into_any_element()
        }),
    );
    redraw(cx);
    cx.update(|window, cx| window.focus_next(cx));
    assert!(
        cx.update(|window, cx| window.focused(cx).is_none()),
        "no Tab stop"
    );
    let b = bounds(cx, "t");
    cx.simulate_click(b.center(), Modifiers::default());
    redraw(cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_none()),
        "no focus at a press"
    );
    assert_eq!(*clicks.borrow(), 1, "the press acts");
}

/// kde-more.md K149: under kde-breeze a toolbar's button is 34 square round
/// its 22 px icon, `toolbar.button(NONE).margin` (1 a side) its own room, so
/// two of them stand 34 apart, the icon 6 inside the widget's edge (the
/// margin 1, the line 1, the padding 4), and a press on the margin acts, as
/// Qt counts the margin in the widget's size.
#[gpui::test]
fn a_toolbar_button_keeps_its_margin_round_its_box(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let rest = r.toolbar.button(WidgetState::NONE);
    assert_eq!(rest.margin, native_theme::Edges::all(1.0));
    assert_eq!(r.toolbar.button_icon(WidgetState::NONE).size, 22.0);
    let clicks: Rc<RefCell<usize>> = Rc::default();
    let c = clicks.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let c = c.clone();
            div()
                .flex()
                .child(
                    Button::new("t1")
                        .toolbar()
                        .icon(gpui_component::IconName::Close)
                        .accessibility_label("T1")
                        .on_click(move |_, _, _| *c.borrow_mut() += 1),
                )
                .child(
                    Button::new("t2")
                        .toolbar()
                        .icon(gpui_component::IconName::Close)
                        .accessibility_label("T2"),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let (first, second) = (bounds(cx, "t1"), bounds(cx, "t2"));
    assert_eq!(
        (first.size.width, first.size.height),
        (px(34.), px(34.)),
        "the widget box"
    );
    assert_eq!(second.left() - first.left(), px(34.), "the pitch");
    let icon = bounds(cx, "t1-icon");
    assert_eq!(
        (icon.left() - first.left(), icon.top() - first.top()),
        (px(6.), px(6.)),
        "the icon inside the margin, the line and the padding"
    );
    assert_eq!(icon.size.width, px(22.), "the icon");
    cx.simulate_click(
        point(first.left() + px(0.5), first.center().y),
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(*clicks.borrow(), 1, "a press on the margin acts");
}

/// `toolbar.button(NONE).min_size` (adwaita: 34 x 34, gnome-black-box.md
/// GN-51, an image button): a toolbar's button showing an icon alone is at
/// least that wide and high, where its icon and padding come to less (16
/// and 5 a side, 26); under kde-breeze, which states no least size, it
/// keeps the box its icon, padding, line and margin make (kde-more.md K149:
/// 34 x 34).
#[gpui::test]
fn an_icon_tool_button_is_at_least_its_stated_size(base: &mut TestAppContext) {
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let rest = adwaita.toolbar.button(WidgetState::NONE);
    assert_eq!(
        rest.min_size,
        [Some(34.0), Some(34.0)],
        "GN-51: an image button 34 x 34"
    );
    assert_eq!(
        rest.margin,
        native_theme::Edges::all(0.0),
        "adwaita's tool button keeps a margin, which this test does not add"
    );
    let icon = adwaita.toolbar.button_icon(WidgetState::NONE).size;
    let [top, right, bottom, left] = crate::padding_of(&rest).map(Option::unwrap_or_default);
    assert!(
        icon + left + right < 34.0 && icon + top + bottom < 34.0,
        "adwaita's icon and padding come to the least size, so this test proves nothing"
    );
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        kde.toolbar.button(WidgetState::NONE).min_size,
        [None, None],
        "kde-breeze now states a tool button's least size"
    );
    for (preset, want) in [(Preset::Adwaita, 34.0), (Preset::KdeBreeze, 34.0)] {
        let mut app = base.clone();
        let cx = window_with(
            &mut app,
            Some((preset, ThemeContext::light())),
            Box::new(|_, _| {
                div()
                    .flex()
                    .items_start()
                    .child(
                        Button::new("t")
                            .toolbar()
                            .icon(gpui_component::IconName::Close)
                            .accessibility_label("T"),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let b = bounds(cx, "t");
        assert_eq!(
            (b.size.width, b.size.height),
            (px(want), px(want)),
            "{preset:?}: the icon tool button's box"
        );
    }
}

/// `build` drawn at the start of a row under `r`, its box and its icon's.
fn tool_box(
    base: &TestAppContext,
    r: &native_theme::ResolvedTheme,
    build: fn() -> Button,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let mut app = base.clone();
    let cx = window_with_preset_resolved(
        &mut app,
        r,
        Box::new(move |_, _| div().flex().items_start().child(build()).into_any_element()),
    );
    redraw(cx);
    (bounds(cx, "t"), bounds(cx, "t-icon"))
}

/// A toolbar's button showing an icon alone.
fn icon_tool() -> Button {
    Button::new("t")
        .toolbar()
        .icon(gpui_component::IconName::Close)
        .accessibility_label("T")
}

/// `toolbar.image_button_width` (macos-rows.md MAC-60.59): a toolbar's
/// button showing its icon alone, or its spinner, is 36 square under
/// macos-golden-gate and 40 by 22 under macos-monterey, the icon in its
/// middle; its 12 and 7 a side, which stand beside a title, made it 46 and
/// 34. Under macos-tahoe and kde-breeze, which state no such width, the
/// padding round the icon holds: 20 and 8 a side, 36, and K149's 34.
#[gpui::test]
fn a_tool_button_of_an_icon_alone_has_its_stated_width(base: &mut TestAppContext) {
    let builds: [fn() -> Button; 2] = [icon_tool, || icon_tool().loading(true)];
    for (preset, stated, want, high) in [
        (Preset::MacosGoldenGate, Some(36.0), 36.0, 36.0),
        (Preset::MacosMonterey, Some(40.0), 40.0, 22.0),
        (Preset::MacosTahoe, None, 36.0, 36.0),
        (Preset::KdeBreeze, None, 34.0, 34.0),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            assert_eq!(r.toolbar.image_button_width, stated, "{preset:?}");
            for build in builds {
                let (b, icon) = tool_box(base, &r, build);
                assert_eq!(b.size.width, px(want), "{preset:?}: the width");
                assert_eq!(b.size.height, px(high), "{preset:?}: the height");
                assert_eq!(
                    icon.left() - b.left(),
                    b.right() - icon.right(),
                    "{preset:?}: the icon in the middle"
                );
            }
        }
    }
}

/// A width stated for a toolbar's button of an icon alone never cuts the
/// icon: one 50 wide makes the button 52 under macos-golden-gate, its line 1
/// on either side of it, and 50 under macos-monterey, which draws no line.
#[gpui::test]
fn a_tool_button_is_as_wide_as_a_wide_icon_asks(base: &mut TestAppContext) {
    for (preset, want) in [
        (Preset::MacosGoldenGate, 52.0),
        (Preset::MacosMonterey, 50.0),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let (b, icon) = tool_box(base, &r, || icon_tool().icon_sized(px(50.)));
        assert_eq!(icon.size.width, px(50.), "{preset:?}: the icon");
        assert_eq!(b.size.width, px(want), "{preset:?}: the button");
    }
}

/// `toolbar.image_button_width` is the width of an icon alone: with a label
/// beside it the button is as wide as with none stated.
#[gpui::test]
fn a_labelled_tool_button_keeps_its_padding(base: &mut TestAppContext) {
    for preset in [Preset::MacosGoldenGate, Preset::MacosMonterey] {
        let stated = preset_resolved(preset, &ThemeContext::light());
        let mut unstated = stated.clone();
        unstated.toolbar.image_button_width = None;
        let labelled = || icon_tool().label("Reply to all");
        let [with, without] =
            [&stated, &unstated].map(|r| tool_box(base, r, labelled).0.size.width);
        assert_eq!(with, without, "{preset:?}");
    }
}

/// K266: in gpui-component's `Toolbar` refined by `geometry::toolbar`, under
/// kde-breeze with Noto Sans at 9, 10, 10.5, 11, 12, 13.5 and 14 pt, a
/// text-only tool button is the text line + 12 high (29, 30, 32, 33, 34,
/// 37, 38) and a bar of them the button + 12 (6 above it, 5 below and the
/// bar's line 1); beside a button round the 22 px icon (34) a text button
/// keeps its height, not stretched, centred in the row with an odd spare
/// pixel below, and the bar is the row + 12 (46 up to 12 pt, 49 and 50).
/// Each item a `ToolbarItem`, the same in logical pixels at scales 1 and 2,
/// also where the spare room is odd at scale 2 and in a bar whose parent
/// lies half a logical pixel off the pixel grid: the item's top half the
/// spare room rounded down to a whole logical pixel, K266's odd spare pixel
/// below, not gpui-component's centre on the half.
#[gpui::test]
fn a_text_tool_button_keeps_its_height_in_a_tool_bar(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::ToolbarItem;
    use gpui_component::StyledExt as _;
    const HIGH: [(f32, f32); 7] = [
        (9.0, 29.0),
        (10.0, 30.0),
        (10.5, 32.0),
        (11.0, 33.0),
        (12.0, 34.0),
        (13.5, 37.0),
        (14.0, 38.0),
    ];
    let (mut off, mut halves) = (Vec::new(), Vec::new());
    for (points, high) in HIGH {
        let r = breeze_spaced(points, 0);
        for (beside, shift) in [(false, 0.0_f32), (true, 0.0), (true, 0.5)] {
            let bar = crate::geometry::toolbar(&r).expect("kde-breeze's tool bar maps");
            let mut app = base.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    let toolbar = gpui_component::toolbar::Toolbar::new("bar")
                        .refine_style(&bar)
                        .content(ToolbarItem::new(
                            Button::new("save").toolbar().label("Save"),
                        ))
                        .content(ToolbarItem::new(Button::new("w").toolbar().label("W")));
                    let toolbar = if beside {
                        toolbar.content(ToolbarItem::new(
                            Button::new("new")
                                .toolbar()
                                .icon(gpui_component::IconName::Plus)
                                .accessibility_label("New"),
                        ))
                    } else {
                        toolbar
                    };
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .pt(px(shift))
                        .child(div().debug_selector(|| "the-bar".to_owned()).child(toolbar))
                        .into_any_element()
                }),
            );
            let row = if beside { high.max(34.0) } else { high };
            for scale in [1.0_f32, 2.0] {
                cx.simulate_scale_factor_change(scale);
                redraw(cx);
                let at = format!("{points} pt at {scale}, beside an icon: {beside}, {shift} down");
                let the_bar = bounds(cx, "the-bar");
                let top = |b: Bounds<Pixels>| f32::from(b.top() - the_bar.top());
                let height = f32::from(the_bar.size.height);
                if height != row + 12.0 {
                    off.push(format!("{at}: the bar {height}, KDE's {}", row + 12.0));
                }
                let mut check = |name: &str, b: Bounds<Pixels>, high: f32| {
                    let want = 6.0 + ((row - high) / 2.0).floor();
                    let got = (f32::from(b.size.height), top(b));
                    if got == (high, want) {
                        return;
                    }
                    let half = scale == 2.0 && got == (high, want + 0.5);
                    let to = if half { &mut halves } else { &mut off };
                    to.push(format!(
                        "{at}: {name} {got:?} high and down, KDE's ({high}, {want})"
                    ));
                };
                for name in ["save", "w"] {
                    check(name, bounds(cx, name), high);
                }
                if beside {
                    check("the icon button", bounds(cx, "new"), 34.0);
                }
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
    assert!(halves.is_empty(), "{halves:#?}");
}

/// K266's Hack row: under kde-breeze with Hack 10 pt as the system's UI
/// font, its line metrics the face's (2048, 1901 and 483, K175), a
/// text-only tool button is 28 high, K174's text line + 12, and a bar of
/// them 40, the button 6 below its top, at scales 1 and 2. The height is
/// the theme's, so the face need not be installed.
#[gpui::test]
fn a_text_tool_button_in_hack_is_k266s_28_high(cx: &mut TestAppContext) {
    use crate::widgets::ToolbarItem;
    use gpui_component::StyledExt as _;
    use native_theme::{FaceLineMetrics, FontSize, OsFont, SystemOverrides};
    let mut system = SystemOverrides::default();
    system.ui_font = Some(
        OsFont::new(
            Some(std::sync::Arc::from("Hack")),
            Some(FontSize::Pt(10.0)),
            None,
            None,
            None,
        )
        .with_line_metrics(FaceLineMetrics::new(2048, 1901, 483)),
    );
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light());
    let bar = crate::geometry::toolbar(&r).expect("kde-breeze's tool bar maps");
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let toolbar = gpui_component::toolbar::Toolbar::new("bar")
                .refine_style(&bar)
                .content(ToolbarItem::new(
                    Button::new("save").toolbar().label("Save"),
                ))
                .content(ToolbarItem::new(Button::new("w").toolbar().label("W")));
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(div().debug_selector(|| "the-bar".to_owned()).child(toolbar))
                .into_any_element()
        }),
    );
    for scale in [1.0_f32, 2.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let the_bar = bounds(cx, "the-bar");
        assert_eq!(f32::from(the_bar.size.height), 40.0, "the bar at {scale}");
        for name in ["save", "w"] {
            let b = bounds(cx, name);
            assert_eq!(
                (f32::from(b.size.height), f32::from(b.top() - the_bar.top())),
                (28.0, 6.0),
                "{name} at {scale}"
            );
        }
    }
}

/// K266 with the items in a `ToolbarGroup` stretched to the row
/// (`self_stretch`): beside a 22 px icon button outside the group, the
/// group's text buttons keep their height, their top half the spare room
/// rounded down to a whole logical pixel, at scales 1 and 2.
#[gpui::test]
fn a_stretched_tool_bar_group_places_its_items_as_kde(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::ToolbarItem;
    use gpui_component::StyledExt as _;
    use gpui_component::toolbar::{Toolbar, ToolbarGroup};
    let mut off = Vec::new();
    for (points, high) in [(9.0_f32, 29.0_f32), (10.0, 30.0), (11.0, 33.0)] {
        let r = breeze_spaced(points, 0);
        let bar = crate::geometry::toolbar(&r).expect("kde-breeze's tool bar maps");
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let group = ToolbarGroup::new("group")
                    .label("Edit")
                    .self_stretch()
                    .content(ToolbarItem::new(
                        Button::new("save").toolbar().label("Save"),
                    ))
                    .content(ToolbarItem::new(Button::new("w").toolbar().label("W")));
                let toolbar = Toolbar::new("bar")
                    .refine_style(&bar)
                    .content(group)
                    .content(ToolbarItem::new(
                        Button::new("new")
                            .toolbar()
                            .icon(gpui_component::IconName::Plus)
                            .accessibility_label("New"),
                    ));
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(div().debug_selector(|| "the-bar".to_owned()).child(toolbar))
                    .into_any_element()
            }),
        );
        for scale in [1.0_f32, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let the_bar = bounds(cx, "the-bar");
            let want = 6.0 + ((34.0 - high) / 2.0).floor();
            for name in ["save", "w"] {
                let b = bounds(cx, name);
                let got = (f32::from(b.size.height), f32::from(b.top() - the_bar.top()));
                if got != (high, want) {
                    off.push(format!(
                        "{points} pt at {scale}: {name} {got:?} high and down, KDE's ({high}, {want})"
                    ));
                }
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// K266's gate: a `ToolbarItem` of 20 in a row of 35 stands 7 down where
/// the theme states `toolbar.item_centring` (kde-breeze), and 7.5 down,
/// gpui-component's centre, where it leaves it unstated (adwaita), at
/// scales 1 and 2.
#[gpui::test]
fn a_tool_bar_item_is_centred_by_the_toolkit_where_no_centring_is_stated(
    base: &mut TestAppContext,
) {
    use crate::widgets::ToolbarItem;
    for (preset, down) in [(Preset::KdeBreeze, 7.0_f32), (Preset::Adwaita, 7.5)] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(
            r.toolbar.item_centring.is_some(),
            preset == Preset::KdeBreeze,
            "precondition: kde-breeze alone states the centring"
        );
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .child(
                        div()
                            .debug_selector(|| "the-row".to_owned())
                            .flex()
                            .flex_row()
                            .h(px(35.0))
                            .child(ToolbarItem::new(
                                div()
                                    .debug_selector(|| "the-item".to_owned())
                                    .size(px(20.0)),
                            )),
                    )
                    .into_any_element()
            }),
        );
        for scale in [1.0_f32, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let top = bounds(cx, "the-item").top() - bounds(cx, "the-row").top();
            let want = if scale == 1.0 { down.floor() } else { down };
            assert_eq!(f32::from(top), want, "{preset:?} at {scale}");
        }
    }
}

/// K258: a kde-breeze text-only tool button is W + 2s + 12 wide: Qt's
/// natural width W of its text (K257), two of the space's advance s (2, 3,
/// 3, 3, 4, 4, 4, 5, 5 at 7, 8, 9, 10, 10.5, 11, 12, 13.5, 14 pt) and 6 a
/// side (`toolbar.button_label_spaces` 2, the margin 1, the line 1, the
/// padding 4): at 10 pt "First", "Second" and "Third" 45, 63 and 50; at 7
/// to 14 pt and scales 1, 1.25 and 2, within half a device pixel, where
/// gpui puts a box; skipped where the system's face is not static Noto Sans
/// Regular, its reason printed after "Noto Sans figures skipped:", on which
/// `scripts/check_release.sh` fails.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_text_tool_button_is_k258s_width_from_7_to_14_pt(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::bounding::tests::{K257, noto_sans};
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    const LABELS: [&str; 3] = ["First", "Second", "Third"];
    let mut off = Vec::new();
    for (points, widths, space) in K257 {
        let r = breeze_spaced(points, 0);
        assert_eq!(r.toolbar.button_label_spaces, Some(2.0));
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                div()
                    .flex()
                    .items_start()
                    .children(LABELS.map(|name| Button::new(name).toolbar().label(name)))
                    .into_any_element()
            }),
        );
        for scale in [1.0_f32, 1.25, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            for (name, w) in LABELS.into_iter().zip(widths) {
                let found = f32::from(bounds(cx, name).size.width);
                let want = w + 2.0 * space + 12.0;
                if (found - want).abs() * scale > 0.51 {
                    off.push(format!(
                        "{name:?} at {points} pt, {scale}: {found}, Qt {want}"
                    ));
                }
            }
        }
        if points == 10.0 {
            let at_ten = widths.map(|w| w + 2.0 * space + 12.0);
            assert_eq!(at_ten, [45.0, 63.0, 50.0], "K258's figures at 10 pt");
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// Keys and marks, item 8 (QAbstractButton's Space): under kde-breeze a
/// button focused by Tab and held down by Space draws its pressed body,
/// `button.body(FOCUS_VISIBLE | PRESSED)`, and acts once, at the release;
/// Escape while Space is held lifts it without acting.
#[gpui::test]
fn space_holds_the_button_down_and_acts_at_the_release(cx: &mut TestAppContext) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CLICKS: AtomicUsize = AtomicUsize::new(0);
    CLICKS.store(0, Ordering::SeqCst);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let at = |s: WidgetState| r.button.body(ButtonQuery::default().state(s));
    let shown = at(WidgetState::FOCUS_VISIBLE);
    let pressed = at(WidgetState::FOCUS_VISIBLE | WidgetState::PRESSED);
    assert!(
        wanted(&shown, 1.0) != wanted(&pressed, 1.0),
        "the theme no longer tells the pressed body apart"
    );
    let cx = one_button(
        cx,
        Preset::KdeBreeze,
        |_| {},
        || {
            Button::new("b").label("B").on_click(|_, _, _| {
                CLICKS.fetch_add(1, Ordering::SeqCst);
            })
        },
    );
    let b = bounds(cx, "b");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    let key = |name: &'static str| gpui::Keystroke::parse(name).expect("a keystroke");
    let down = |cx: &mut VisualTestContext, name: &'static str| {
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: key(name),
            is_held: false,
            prefer_character_input: false,
        });
        redraw(cx);
    };
    let up = |cx: &mut VisualTestContext, name: &'static str| {
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: key(name),
        });
        redraw(cx);
    };

    check_body(cx, b, &shown, 1.0, "focused by Tab");
    down(cx, "space");
    settle(cx);
    check_body(cx, b, &pressed, 1.0, "Space held");
    assert_eq!(CLICKS.load(Ordering::SeqCst), 0, "no action while held");
    up(cx, "space");
    settle(cx);
    assert_eq!(
        CLICKS.load(Ordering::SeqCst),
        1,
        "one action at the release"
    );
    check_body(cx, b, &shown, 1.0, "Space released");

    down(cx, "space");
    down(cx, "escape");
    settle(cx);
    check_body(cx, b, &shown, 1.0, "Escape while held");
    // Space up before Escape: gpui's own keyboard click would act here.
    up(cx, "space");
    up(cx, "escape");
    settle(cx);
    assert_eq!(
        CLICKS.load(Ordering::SeqCst),
        1,
        "Escape while held lifts it without acting"
    );
}

/// The gpui audit, row 2: Space's hold is kde-breeze's alone
/// (`button.interaction`, K177, K166). Under adwaita without it, a button
/// held by Space keeps its focused body, as gpui draws
/// no press from a key, and gpui's keyboard click acts at the release.
#[gpui::test]
fn without_interaction_space_held_draws_no_press(cx: &mut TestAppContext) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CLICKS: AtomicUsize = AtomicUsize::new(0);
    CLICKS.store(0, Ordering::SeqCst);
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let at = |s: WidgetState| r.button.body(ButtonQuery::default().state(s));
    let shown = at(WidgetState::FOCUS_VISIBLE);
    let pressed = at(WidgetState::FOCUS_VISIBLE | WidgetState::PRESSED);
    assert!(
        wanted(&shown, 1.0) != wanted(&pressed, 1.0),
        "adwaita no longer tells the pressed body apart"
    );
    let fills = |quads: Vec<gpui::Quad>| -> Vec<_> {
        quads
            .iter()
            .map(|q| (q.background.as_solid(), q.border_color))
            .collect()
    };
    let cx = one_button(
        cx,
        Preset::Adwaita,
        |r| r.button.interaction = None,
        || {
            Button::new("b").label("B").on_click(|_, _, _| {
                CLICKS.fetch_add(1, Ordering::SeqCst);
            })
        },
    );
    let b = bounds(cx, "b");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    let key = |name: &'static str| gpui::Keystroke::parse(name).expect("a keystroke");
    let focused = fills(quads_within(cx, b));
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: key("space"),
        is_held: false,
        prefer_character_input: false,
    });
    settle(cx);
    assert_eq!(
        fills(quads_within(cx, b)),
        focused,
        "Space held draws the focused button"
    );
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: key("space"),
    });
    settle(cx);
    assert_eq!(CLICKS.load(Ordering::SeqCst), 1, "the release clicks");
}

/// Review of G3b, item 4: under kde-breeze, Space held on a button focused
/// by Tab, then the focus moved off it and Space released, acts nowhere, and
/// the button is drawn at rest, not pressed (QAbstractButton's focus out
/// lifts it).
#[gpui::test]
fn space_held_and_the_focus_moved_off_does_not_act(cx: &mut TestAppContext) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CLICKS: AtomicUsize = AtomicUsize::new(0);
    CLICKS.store(0, Ordering::SeqCst);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let rest = r.button.body(ButtonQuery::default());
    let cx = one_button(
        cx,
        Preset::KdeBreeze,
        |_| {},
        || {
            Button::new("b").label("B").on_click(|_, _, _| {
                CLICKS.fetch_add(1, Ordering::SeqCst);
            })
        },
    );
    let b = bounds(cx, "b");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    let key = |name: &'static str| gpui::Keystroke::parse(name).expect("a keystroke");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: key("space"),
        is_held: false,
        prefer_character_input: false,
    });
    settle(cx);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: key("space"),
    });
    settle(cx);
    assert_eq!(
        CLICKS.load(Ordering::SeqCst),
        0,
        "Space released after the focus moved off acts"
    );
    check_body(
        cx,
        b,
        &rest,
        1.0,
        "the focus moved off while Space was held",
    );
}

/// Review of G3b, item 1 (S §2 "Sizes and states", K180): a button's box is
/// laid out with the resting framed button's line, so under kde-breeze a
/// standard, a flat and a checked flat button of one label are of one size.
#[gpui::test]
fn a_flat_and_a_checked_button_have_the_framed_size(cx: &mut TestAppContext) {
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(|_, _| {
            div()
                .flex()
                .items_start()
                .child(Button::new("s").label("Same"))
                .child(Button::new("f").label("Same").variant(ButtonVariant::Flat))
                .child(
                    Button::new("c")
                        .label("Same")
                        .variant(ButtonVariant::Flat)
                        .toggled(true),
                )
                .into_any_element()
        }),
    );
    away(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert!(
        crate::stroke_width_of(&r.button.body(ButtonQuery::default())).is_some_and(|w| w > 0.0)
            && crate::stroke_width_of(&r.button.body(ButtonQuery::flat()))
                != crate::stroke_width_of(&r.button.body(ButtonQuery::default())),
        "kde-breeze's flat button no longer differs from the framed one at rest, so this proves nothing"
    );
    let standard = bounds(cx, "s").size;
    assert_eq!(bounds(cx, "f").size, standard, "the flat button");
    assert_eq!(bounds(cx, "c").size, standard, "the checked flat button");
}

/// A button's line lies inside its box at every `StrokeAlign`, which says
/// only where the fill ends (design run 13, step 1), so it is added whole to
/// the padding: windows-11's push button, whose line is one width on every
/// side, is as high with that line outside, centred or inside, and lower by
/// both lines without it, with its least height patched off.
#[gpui::test]
fn a_buttons_line_is_added_to_the_padding_at_every_alignment(cx: &mut TestAppContext) {
    use native_theme::{ButtonRule, Paint, PartPatch, Stroke, StrokeAlign, ThemePatch};
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let body = r.button.body(ButtonQuery::default());
    let line = match &body.stroke {
        Stroke::Uniform {
            width,
            color,
            align: StrokeAlign::Outside,
        } if *width > 0.0 => Some((*width, *color)),
        Stroke::Complex(sides) if sides.align == StrokeAlign::Outside => {
            let width = sides.top.width;
            let even = [&sides.right, &sides.bottom, &sides.left]
                .iter()
                .all(|side| side.width == width);
            match &sides.top.paint {
                Paint::Solid(color) if even && width > 0.0 => Some((width, *color)),
                _ => None,
            }
        }
        _ => None,
    };
    assert!(
        line.is_some(),
        "windows-11's push button no longer has one line outside its edge: {:?}",
        body.stroke
    );
    let Some((width, colour)) = line else { return };
    let [top, _, bottom, _] = crate::padding_of(&body);
    assert!(
        top.is_some() && bottom.is_some(),
        "windows-11 no longer states its push button's top and bottom padding"
    );
    let mut heights = Vec::new();
    for (width, align) in [
        (width, StrokeAlign::Outside),
        (width, StrokeAlign::Center),
        (width, StrokeAlign::Inside),
        (0.0, StrokeAlign::Inside),
    ] {
        // The least height off, so the padding alone sizes the button.
        let cx = one_button_in(
            cx,
            Preset::Windows11,
            ThemeContext::light(),
            move |r| {
                r.apply_patch(
                    &ThemePatch::new().button(
                        ButtonRule::new().body(
                            PartPatch::new()
                                .stroke(Stroke::uniform_aligned(width, colour, align))
                                .min_size([None, Some(0.0)]),
                        ),
                    ),
                );
            },
            || Button::new("b").label("B"),
        );
        heights.push(bounds(cx, "b").size.height.as_f32());
    }
    let [outside, centred, inside, none] = heights[..] else {
        panic!("four heights: {heights:?}");
    };
    assert!(
        [outside, centred, inside]
            .iter()
            .all(|height| (height - none - 2.0 * width).abs() < 0.01),
        "a {width}px line outside, centred and inside, and none: {heights:?}"
    );
}

gpui::actions!(native_button_test, [Chosen]);

/// What the button of [`menu_button`] ran.
#[derive(Default)]
struct Ran {
    clicks: Cell<usize>,
    chosen: Cell<usize>,
}

/// A window under `theme`, or with no native theme, drawing a button with a
/// menu of two rows, after a button without one; `edit` is the last to see
/// the button.
fn menu_button(
    cx: &mut TestAppContext,
    theme: Option<ThemeContext>,
    edit: impl Fn(Button) -> Button + 'static,
) -> (&mut VisualTestContext, Rc<Ran>) {
    use crate::widgets::MenuItem;
    let ran: Rc<Ran> = Rc::default();
    let counted = ran.clone();
    let cx = window_with(
        cx,
        theme.map(|ctx| (Preset::KdeBreeze, ctx)),
        Box::new(move |_, _| {
            let (clicks, chosen) = (counted.clone(), counted.clone());
            div()
                .flex()
                .pt(px(20.))
                .pl(px(150.))
                .on_action(move |_: &Chosen, _, _| chosen.chosen.set(chosen.chosen.get() + 1))
                .child(Button::new("other").label("Other"))
                .child(
                    div()
                        .flex_none()
                        .debug_selector(|| "menu-button".into())
                        .child(edit(
                            Button::new("b")
                                .label("Pages")
                                .on_click(move |_, _, _| clicks.clicks.set(clicks.clicks.get() + 1))
                                .menu(|rows| {
                                    rows.item(MenuItem::new("First").action(Box::new(Chosen)))
                                        .item(MenuItem::new("Second"))
                                }),
                        )),
                )
                .into_any_element()
        }),
    );
    (cx, ran)
}

/// The panel of the menu a button opened.
fn opened(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    redraw(cx);
    redraw(cx);
    cx.debug_bounds("native-menu-panel-0")
}

pub(super) fn key_down(cx: &mut VisualTestContext, key: &'static str, is_held: bool) {
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a keystroke"),
        is_held,
        prefer_character_input: false,
    });
}

pub(super) fn key_up(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a keystroke"),
    });
}

/// The fills and lines of quads, in paint order.
pub(super) type Drawn = Vec<(Option<gpui::Hsla>, gpui::Hsla)>;

/// The fills and lines of the window's first 400 by 400 pixels with the
/// focused control at rest and while Space holds it, Space then released.
pub(super) fn space_held_look(cx: &mut VisualTestContext) -> [Drawn; 2] {
    let area = Bounds::new(gpui::point(px(0.), px(0.)), gpui::size(px(400.), px(400.)));
    let drawn = |cx: &mut VisualTestContext| -> Drawn {
        quads_within(cx, area)
            .iter()
            .map(|q| (q.background.as_solid(), q.border_color))
            .collect()
    };
    settle(cx);
    let rest = drawn(cx);
    key_down(cx, "space", false);
    settle(cx);
    let held = drawn(cx);
    key_up(cx, "space");
    settle(cx);
    [rest, held]
}

/// A button's menu, as `QPushButton::setMenu`'s (K1080; K558 its
/// place; `Button::menu`): under kde-breeze the menu opens at the press,
/// under the button at its left edge, no row highlighted, and stays at the
/// release; the button is drawn pressed while it is open, at rest once a
/// second press on it closed the menu, and has the focus again. Its
/// `on_click` never runs.
#[gpui::test]
fn a_buttons_menu_opens_under_it_at_the_press(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let at = |s: WidgetState| r.button.body(ButtonQuery::default().state(s));
    let (cx, ran) = menu_button(cx, Some(ThemeContext::light()), |b| b);
    let b = bounds(cx, "b");
    let left = MouseButton::Left;
    cx.simulate_mouse_down(b.center(), left, Modifiers::default());
    let Some(panel) = opened(cx) else {
        panic!("the press did not open the menu");
    };
    assert_eq!(
        (panel.left(), panel.top()),
        (b.left(), b.bottom()),
        "the menu is not under the button {b:?}"
    );
    cx.simulate_mouse_up(b.center(), left, Modifiers::default());
    assert!(opened(cx).is_some(), "the release closed the menu");
    cx.simulate_mouse_move(
        gpui::point(px(5.), px(300.)),
        None::<gpui::MouseButton>,
        Modifiers::default(),
    );
    settle(cx);
    let focused = WidgetState::FOCUSED;
    check_body_ringed(
        cx,
        b,
        &at(focused | WidgetState::PRESSED),
        1.0,
        "the menu open",
        None,
    );

    cx.simulate_mouse_down(b.center(), left, Modifiers::default());
    assert!(
        opened(cx).is_none(),
        "a press on the button left the menu open"
    );
    cx.simulate_mouse_up(b.center(), left, Modifiers::default());
    assert!(opened(cx).is_none(), "the release opened the menu again");
    cx.simulate_mouse_move(
        gpui::point(px(5.), px(300.)),
        None::<gpui::MouseButton>,
        Modifiers::default(),
    );
    settle(cx);
    check_body_ringed(cx, b, &at(focused), 1.0, "the menu closed", None);
    key_down(cx, "space", false);
    assert!(opened(cx).is_some(), "the button has not the focus again");
    assert_eq!(ran.clicks.get(), 0, "on_click ran");
}

/// D10's item (10), gated: where the theme leaves `menu.interaction`
/// unstated (kde-breeze's look kept), a button's menu opens at the left
/// press, as gpui-base's `Popover` opens a gpui-component button's menu
/// (the review of round 28, M1), a right or a middle press opens none and
/// closes an open one outside it, and Space's press opens nothing.
#[gpui::test]
fn without_qmenu_a_buttons_menu_opens_at_the_press(cx: &mut TestAppContext) {
    use crate::widgets::MenuItem;
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.menu.interaction = None,
        Box::new(|_, _| {
            div()
                .flex()
                .pt(px(20.))
                .pl(px(150.))
                .child(
                    Button::new("b")
                        .label("Pages")
                        .menu(|rows| rows.item(MenuItem::new("First"))),
                )
                .into_any_element()
        }),
    );
    let b = bounds(cx, "b");
    let left = MouseButton::Left;
    let outside = gpui::point(px(5.), px(300.));
    for button in [MouseButton::Right, MouseButton::Middle] {
        cx.simulate_mouse_down(b.center(), button, Modifiers::default());
        cx.simulate_mouse_up(b.center(), button, Modifiers::default());
        redraw(cx);
        assert!(opened(cx).is_none(), "{button:?} opened the menu");
        cx.simulate_mouse_down(b.center(), left, Modifiers::default());
        cx.simulate_mouse_up(b.center(), left, Modifiers::default());
        assert!(opened(cx).is_some(), "the left press did not open it");
        cx.simulate_mouse_down(outside, button, Modifiers::default());
        cx.simulate_mouse_up(outside, button, Modifiers::default());
        redraw(cx);
        assert!(opened(cx).is_none(), "{button:?} outside left it open");
    }
    cx.simulate_mouse_down(b.center(), left, Modifiers::default());
    assert!(opened(cx).is_some(), "the press did not open the menu");
    cx.simulate_mouse_up(b.center(), left, Modifiers::default());
    assert!(opened(cx).is_some(), "the release closed the menu");
    cx.simulate_click(b.center(), Modifiers::default());
    assert!(opened(cx).is_none(), "a second press left the menu open");
    let space = gpui::Keystroke::parse("space").expect("a keystroke");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: space,
        is_held: false,
        prefer_character_input: false,
    });
    redraw(cx);
    assert!(opened(cx).is_none(), "Space's press opened the menu");
}

/// Space opens a button's menu at its press, held down too, and no row is
/// highlighted, so Enter takes the first; Enter opens it at its release. A
/// row's action goes to the button, which has the focus, and Escape closes
/// the menu alone.
#[gpui::test]
fn the_keys_open_a_buttons_menu(cx: &mut TestAppContext) {
    let (cx, ran) = menu_button(cx, Some(ThemeContext::light()), |b| b);
    for _ in 0..2 {
        cx.update(|window, cx| window.focus_next(cx));
    }
    redraw(cx);
    key_down(cx, "space", false);
    key_down(cx, "space", true);
    key_down(cx, "space", true);
    assert!(opened(cx).is_some(), "Space did not open the menu");
    key_up(cx, "space");
    assert!(opened(cx).is_some(), "Space released closed the menu");
    activate_key(cx, "enter");
    assert!(opened(cx).is_some(), "Enter with no row highlighted chose");
    assert_eq!(ran.chosen.get(), 0, "a row was highlighted at the opening");
    activate_key(cx, "enter");
    assert!(opened(cx).is_none(), "Enter on a row left the menu open");
    assert_eq!(
        ran.chosen.get(),
        1,
        "the row's action did not reach the button"
    );

    key_down(cx, "enter", false);
    key_down(cx, "enter", true);
    assert!(opened(cx).is_none(), "Enter opened the menu at its press");
    key_up(cx, "enter");
    assert!(opened(cx).is_some(), "Enter's release did not open it");
    activate_key(cx, "escape");
    assert!(opened(cx).is_none(), "Escape left the menu open");
    assert_eq!((ran.clicks.get(), ran.chosen.get()), (0, 1));
}

/// Right to left the menu's right edge lies at the button's (not measured).
#[gpui::test]
fn right_to_left_a_buttons_menu_ends_at_its_right_edge(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let ctx = ThemeContext::light().with_direction(native_theme::Direction::Rtl);
    let (cx, _) = menu_button(cx, Some(ctx), |b| b);
    let b = bounds(cx, "b");
    cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
    let Some(panel) = opened(cx) else {
        panic!("the press did not open the menu");
    };
    assert!(
        (f32::from(panel.right()) - f32::from(b.right())).abs() < 0.01,
        "the menu {panel:?} does not end at the button {b:?}"
    );
}

/// A disabled and a loading button open no menu, by press or key.
#[gpui::test]
fn an_inert_button_opens_no_menu(cx: &mut TestAppContext) {
    for (what, inert) in [
        ("disabled", (|b| b.disabled(true)) as fn(Button) -> Button),
        ("loading", |b| b.loading(true)),
    ] {
        let (cx, _) = menu_button(cx, Some(ThemeContext::light()), inert);
        let b = bounds(cx, "b");
        cx.simulate_click(b.center(), Modifiers::default());
        assert!(opened(cx).is_none(), "{what}: a click opened the menu");
        for _ in 0..2 {
            cx.update(|window, cx| window.focus_next(cx));
        }
        activate_key(cx, "space");
        activate_key(cx, "enter");
        assert!(opened(cx).is_none(), "{what}: a key opened the menu");
    }
}

/// Without a native theme gpui-component's button opens the same menu: at a
/// press, closed by a second one, its `on_click` never run.
#[gpui::test]
fn gpui_components_button_opens_the_menu_without_a_theme(cx: &mut TestAppContext) {
    let (cx, ran) = menu_button(cx, None, |b| b);
    let b = bounds(cx, "menu-button");
    cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
    let Some(panel) = opened(cx) else {
        panic!("the press did not open the menu");
    };
    assert_eq!((panel.left(), panel.top()), (b.left(), b.bottom()));
    cx.simulate_mouse_up(b.center(), MouseButton::Left, Modifiers::default());
    assert!(opened(cx).is_some(), "the release closed the menu");
    cx.simulate_click(b.center(), Modifiers::default());
    assert!(opened(cx).is_none(), "a second press left the menu open");
    assert_eq!(ran.clicks.get(), 0, "on_click ran");
}

/// A button gone with its menu open leaves no menu behind, as
/// gpui-component's `open_without_dismiss_releases_the_menu` has it of its
/// own (menu/dropdown_menu.rs); a context menu neither.
#[gpui::test]
fn an_element_gone_lets_go_of_its_open_menu(cx: &mut TestAppContext) {
    use crate::widgets::{ContextMenuExt as _, MenuItem};
    for (what, press) in [
        ("button", MouseButton::Left),
        ("context menu", MouseButton::Right),
    ] {
        // Each build of the menu holds this one; a menu kept holds its row.
        let held = Rc::new(());
        let (shown, token) = (Rc::new(Cell::new(true)), held.clone());
        let visible = shown.clone();
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                let token = token.clone();
                let rows = move |rows: crate::widgets::MenuBuilder| {
                    let token = token.clone();
                    rows.item(MenuItem::new("Row").on_click(move |_, _| {
                        let _ = &token;
                    }))
                };
                let of = div().size(px(60.));
                match (visible.get(), press) {
                    (false, _) => of.into_any_element(),
                    (true, MouseButton::Left) => of
                        .child(Button::new("b").label("B").menu(rows))
                        .into_any_element(),
                    (true, _) => of.native_context_menu(rows).into_any_element(),
                }
            }),
        );
        redraw(cx);
        let at = gpui::point(px(10.), px(10.));
        cx.simulate_mouse_down(at, press, Modifiers::default());
        cx.simulate_mouse_up(at, press, Modifiers::default());
        assert!(opened(cx).is_some(), "{what}: the menu did not open");
        shown.set(false);
        for _ in 0..3 {
            cx.update(|window, cx| {
                if let Some(Some(root)) = window.root::<Harness>() {
                    root.update(cx, |_, cx| cx.notify());
                }
            });
            redraw(cx);
        }
        cx.run_until_parked();
        // Held here and by the window's own closure.
        assert_eq!(Rc::strong_count(&held), 2, "{what}: the menu was kept");
    }
}

/// A button with a menu tells a screen reader whether it is open, as
/// gpui-component's `DropdownButton` does; one without tells nothing.
#[gpui::test]
fn a_button_tells_whether_its_menu_is_open(cx: &mut TestAppContext) {
    let nodes: Rc<RefCell<Vec<Option<bool>>>> = Rc::default();
    let n = nodes.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let menu = super::super::menu::ButtonMenu::of(
                "menu".into(),
                Rc::new(|rows: crate::widgets::MenuBuilder| rows),
                window,
                cx,
            );
            for menu in [None, Some(&menu)] {
                let built = Button::new("b").built(menu, window, cx).ok();
                let node = a11y_node(accesskit::Role::Button, built, window, cx);
                n.borrow_mut().push(node.is_expanded());
            }
            div().into_any_element()
        }),
    );
    redraw(cx);
    assert_eq!(nodes.borrow().get(..2), Some(&[None, Some(false)][..]));
}

/// A press in a kde-breeze push button's margin (1 a side, K180, K262) and
/// in a tool button's (1 a side, K149) presses it, as KDE's buttons take a
/// press in their margin, but for a push button's below its frame
/// (K1075);
/// through `geometry::button` and `geometry::toolbar_button_rest`
/// gpui-component's Button lays the margin as gpui's, outside the box gpui
/// tests a press against, and a press there does not reach it (README
/// Limits).
#[gpui::test]
fn a_press_in_a_buttons_margin_presses_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.button.body(ButtonQuery::default()).margin,
        native_theme::Edges::all(1.0),
        "kde-breeze's push button margin is no longer 1 a side, which this test reads"
    );
    assert_eq!(
        r.toolbar.button(WidgetState::NONE).margin,
        native_theme::Edges::all(1.0),
        "kde-breeze's tool button margin is no longer 1 a side, which this test reads"
    );
    let clicks: Rc<RefCell<[usize; 4]>> = Rc::default();
    let c = clicks.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, cx| {
            let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme");
            let style = crate::geometry::button(r).expect("the button maps");
            let tool_style = crate::geometry::toolbar_button_rest(r).expect("the tool maps");
            let (own, kit, own_tool, kit_tool) = (c.clone(), c.clone(), c.clone(), c.clone());
            let mut upstream = gpui_component::button::Button::new("kit")
                .label("Kit")
                .on_click(move |_, _, _| kit.borrow_mut()[1] += 1);
            gpui::Refineable::refine(gpui::Styled::style(&mut upstream), &style);
            let mut upstream_tool = gpui_component::button::Button::new("kit-tool")
                .label("Kit tool")
                .on_click(move |_, _, _| kit_tool.borrow_mut()[3] += 1);
            gpui::Refineable::refine(gpui::Styled::style(&mut upstream_tool), &tool_style);
            div()
                .flex()
                .items_start()
                .child(
                    div().flex().debug_selector(|| "own-box".into()).child(
                        Button::new("own")
                            .label("Own")
                            .on_click(move |_, _, _| own.borrow_mut()[0] += 1),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .debug_selector(|| "kit-box".into())
                        .child(upstream),
                )
                .child(
                    div().flex().debug_selector(|| "own-tool-box".into()).child(
                        Button::new("own-tool")
                            .toolbar()
                            .label("Own tool")
                            .on_click(move |_, _, _| own_tool.borrow_mut()[2] += 1),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .debug_selector(|| "kit-tool-box".into())
                        .child(upstream_tool),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    for selector in ["own-box", "kit-box", "own-tool-box", "kit-tool-box"] {
        let at = bounds(cx, selector);
        cx.simulate_click(
            point(at.left() + px(0.5), at.center().y),
            Modifiers::default(),
        );
        redraw(cx);
    }
    assert_eq!(
        *clicks.borrow(),
        [1, 0, 1, 0],
        "presses in the margins: widgets::Button's, geometry::button's, widgets::Button \
         toolbar()'s, geometry::toolbar_button_rest's"
    );
    for selector in ["kit-box", "kit-tool-box"] {
        let at = bounds(cx, selector);
        cx.simulate_click(at.center(), Modifiers::default());
        redraw(cx);
    }
    assert_eq!(
        (clicks.borrow()[1], clicks.borrow()[3]),
        (1, 1),
        "presses in geometry::button's and geometry::toolbar_button_rest's frames"
    );
    for selector in ["own-box", "own-tool-box"] {
        let at = bounds(cx, selector);
        cx.simulate_click(
            point(at.center().x, at.bottom() - px(0.5)),
            Modifiers::default(),
        );
        redraw(cx);
    }
    assert_eq!(
        (clicks.borrow()[0], clicks.borrow()[2]),
        (1, 2),
        "K1075: none in a push button's margin below its frame; K149: a tool button's"
    );
}

/// A push button lays the margin of its own variant's resting body round
/// its frame: under kde-breeze with a rule that gives the primary button 3
/// a side, its box at the least width is 4 wider than a standard button's,
/// whose body keeps kde-breeze's 1 (the row stretches both to one height).
#[gpui::test]
fn a_buttons_margin_is_its_variants(cx: &mut TestAppContext) {
    use native_theme::{ButtonRule, Edges, PartPatch, ThemePatch};
    let cx = one_button_in(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            r.apply_patch(
                &ThemePatch::new().button(
                    ButtonRule::new()
                        .variant(ButtonVariant::Primary)
                        .body(PartPatch::new().margin(Edges::all(3.0))),
                ),
            );
        },
        || Button::new("b").variant(ButtonVariant::Primary).label("B"),
    );
    let (primary, standard) = (bounds(cx, "b"), bounds(cx, "other"));
    assert_eq!(
        primary.size.width - standard.size.width,
        px(4.),
        "the primary button's box against the standard one's: {primary:?}, {standard:?}"
    );
}
