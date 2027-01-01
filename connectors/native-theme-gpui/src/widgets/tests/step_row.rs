//! A number field's step buttons beside each other, each in a box of its
//! own (gnome.md E22, gnome-rows.md GN-39).

use gpui_base::LayoutDirection;
use gpui_component::input::InputState;
use native_theme::{
    Color, InputRule, Paint, PartPatch, ResolvedTheme, StepButtons, Stroke, StrokeAlign,
    StrokeSide, ThemePatch,
};

use super::button::{quads_on, quads_within, same};
use super::*;
use crate::widgets::{NumberFieldState, TextField};

const FIELD: &str = "row-field";
const UP: &str = "native-step-up";
const DOWN: &str = "native-step-down";
const BOX: &str = "native-step-box";

/// GN-39's button width, here at 2 from the field's edge and 20 high.
const PLACE: [f32; 3] = [2.0, 33.0, 20.0];

const FILL: Color = Color::rgb(1.0, 0.0, 1.0);
const OFF: Color = Color::rgb(0.0, 1.0, 0.0);
const LINE: Color = Color::rgb(0.0, 0.0, 1.0);

/// adwaita with its step buttons in a row at `place`, `patch` over it.
fn in_a_row(place: Option<[f32; 3]>, patch: ThemePatch) -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.input.step_buttons = Some(StepButtons::Row);
    r.input.step_column = place;
    r
}

/// The step buttons' box filled in [`FILL`], in [`OFF`] where disabled, with
/// a line 1 wide in [`LINE`] at its start side.
fn boxed() -> ThemePatch {
    let side = StrokeSide {
        width: 1.0,
        paint: Paint::solid(LINE),
    };
    let none = StrokeSide::default;
    let stroke = Stroke::sides(none(), none(), none(), side, StrokeAlign::Inside);
    let off = PartPatch::new()
        .fill(Paint::solid(OFF))
        .stroke(stroke.clone());
    ThemePatch::new()
        .input(
            InputRule::new().step_button(PartPatch::new().fill(Paint::solid(FILL)).stroke(stroke)),
        )
        .input(
            InputRule::new()
                .states(WidgetState::DISABLED)
                .step_button(off),
        )
}

/// A window under `r` with a number field 160 wide holding 5 of 0 to 5: its
/// own state's where `spin`, else the application's input's; the former's
/// state.
fn drawn<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    spin: bool,
) -> (&'a mut VisualTestContext, Entity<NumberFieldState>) {
    drawn_as(cx, r, spin, false)
}

/// [`drawn`], the field disabled where `off`.
fn drawn_as<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    spin: bool,
    off: bool,
) -> (&'a mut VisualTestContext, Entity<NumberFieldState>) {
    let held: Rc<RefCell<Option<Entity<NumberFieldState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let own = window.use_keyed_state("row-state", cx, |window, cx| {
                NumberFieldState::new(5.0, 0.0..=5.0, window, cx)
            });
            *kept.borrow_mut() = Some(own.clone());
            let input = window.use_keyed_state("row-input", cx, |window, cx| {
                InputState::new(window, cx)
                    .min(0.)
                    .max(5.)
                    .default_value("5")
            });
            let field = match spin {
                true => TextField::number_field(&own),
                false => TextField::number(&input),
            };
            div()
                .w(px(160.))
                .debug_selector(|| FIELD.into())
                .child(field.disabled(off))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let state = held.borrow().clone().expect("the field was built");
    (cx, state)
}

/// The two touch, the decrement first in the reading direction, each as
/// large as the theme says, in the middle of the field's height, the value
/// clear of them; a press on each steps its way. Without the reader they
/// stand one above the other, half as high.
#[gpui::test]
fn the_step_buttons_stand_beside_each_other(cx: &mut TestAppContext) {
    let [gap, width, height] = PLACE;
    let r = in_a_row(Some(PLACE), ThemePatch::new());
    for (rtl, spin) in [(false, true), (false, false), (true, true), (true, false)] {
        let direction = if rtl {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        let (cx, state) = drawn(cx, &r, spin);
        let case = format!("rtl {rtl}, spin {spin}");
        let field = bounds(cx, FIELD);
        let (up, down) = (bounds(cx, UP), bounds(cx, DOWN));
        for button in [up, down] {
            assert_eq!(button.size, gpui::size(px(width), px(height)), "{case}");
            assert_eq!(centre(button).y, centre(field).y, "{case}");
        }
        let value = bounds(cx, "native-number-value");
        if rtl {
            assert_eq!(up.left() - field.left(), px(gap), "{case}");
            assert_eq!(down.left(), up.right(), "{case}");
            assert!(value.left() >= down.right(), "{case}: {value:?} {down:?}");
        } else {
            assert_eq!(field.right() - up.right(), px(gap), "{case}");
            assert_eq!(down.right(), up.left(), "{case}");
            assert!(value.right() <= down.left(), "{case}: {value:?} {down:?}");
        }
        if spin {
            for (button, now) in [(down, 4.0), (up, 5.0)] {
                cx.simulate_click(centre(button), Modifiers::default());
                redraw(cx);
                let value = cx.update(|_, cx| state.read(cx).value());
                assert_eq!(value, now, "{case}");
            }
        }
    }
}

/// Where the theme states no place each is as wide as component's button
/// and as high as the field, at its end.
#[gpui::test]
fn a_row_without_a_stated_place_is_as_high_as_the_field(cx: &mut TestAppContext) {
    let r = in_a_row(None, ThemePatch::new());
    let (cx, _) = drawn(cx, &r, true);
    let field = bounds(cx, FIELD);
    let (up, down) = (bounds(cx, UP), bounds(cx, DOWN));
    assert_eq!(up.right(), field.right());
    assert_eq!(down.right(), up.left());
    for button in [up, down] {
        assert_eq!(button.size.height, field.size.height);
    }
}

/// A box is filled as the theme states it, in its disabled fill where the
/// value stands at the button's bound, for the field's own state and for the
/// application's; its line stands at the start side alone, the left one or,
/// right to left, the right one. Both fade with the button there, adwaita's
/// at 0.3 (gnome-rows.md GN-89.31). Without the reader nothing is painted
/// there.
#[gpui::test]
fn a_step_buttons_box_is_the_themes(cx: &mut TestAppContext) {
    let r = in_a_row(Some(PLACE), boxed());
    let fade = r.input.step_button(WidgetState::DISABLED).opacity;
    assert_eq!(fade, 0.3, "precondition: GN-89.31");
    for (rtl, spin) in [(false, true), (false, false), (true, true)] {
        let direction = if rtl {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        let (cx, _) = drawn(cx, &r, spin);
        let case = format!("rtl {rtl}, spin {spin}");
        // At 5 of 0 to 5 the increment is at its bound.
        for (button, fill, by) in [(UP, OFF, fade), (DOWN, FILL, 1.0)] {
            let at = bounds(cx, button);
            let filled = |q: &gpui::Quad| {
                q.background
                    .as_solid()
                    .is_some_and(|c| same(c, crate::hsla(fill).opacity(by)))
            };
            assert!(
                quads_on(cx, at).iter().any(filled),
                "{case}: {button} in {fill:?}"
            );
            let edge = if rtl { at.right() } else { at.left() };
            let lines: Vec<_> = quads_within(cx, at)
                .into_iter()
                .filter(|q| {
                    q.background
                        .as_solid()
                        .is_some_and(|c| same(c, crate::hsla(LINE).opacity(by)))
                })
                .collect();
            assert!(!lines.is_empty(), "{case}: {button} has its line");
            let scale = cx.update(|window, _| window.scale_factor());
            for line in lines {
                let (left, right) = (
                    line.bounds.origin.x.0 / scale,
                    (line.bounds.origin.x.0 + line.bounds.size.width.0) / scale,
                );
                let near = if rtl { right } else { left };
                assert!((near - edge.as_f32()).abs() <= 0.5, "{case}: {line:?}");
                assert!(right - left <= 1.5, "{case}: {line:?}");
            }
        }
    }
}

/// An opacity stated for a box at `DISABLED` is that button's own fade
/// (gnome-rows.md GN-89.31): alone at its bound, and under the field's in a
/// disabled field. Were it the box's final look, the disabled field's boxes
/// would be as the one at its bound.
#[gpui::test]
fn a_disabled_fields_opacity_lies_over_its_step_boxes_own(base: &mut TestAppContext) {
    const OWN: f32 = 0.3;
    let fading = ThemePatch::new()
        .input(InputRule::new().step_button(PartPatch::new().fill(Paint::solid(FILL))))
        .input(
            InputRule::new()
                .states(WidgetState::DISABLED)
                .step_button(PartPatch::new().opacity(OWN)),
        );
    let r = in_a_row(Some(PLACE), fading);
    let field = r.input.disabled_opacity.expect("the field's opacity");
    assert!(field < 1.0, "precondition");
    // At 5 of 0 to 5 the increment is at its bound.
    for (off, up, down) in [(false, OWN, 1.0), (true, OWN * field, OWN * field)] {
        let mut base = base.clone();
        let (cx, _) = drawn_as(&mut base, &r, true, off);
        for (button, by) in [(UP, up), (DOWN, down)] {
            let at = bounds(cx, button);
            let want = crate::hsla(FILL).opacity(by);
            let fills: Vec<_> = quads_on(cx, at)
                .iter()
                .filter_map(|q| q.background.as_solid())
                .collect();
            assert!(
                fills.iter().any(|fill| same(*fill, want)),
                "disabled {off}: {button} faded by {by}: {fills:?}"
            );
        }
    }
}

/// A box gpui cannot draw, a line on one side round stated corners, is named
/// at its home, and the buttons are drawn as without one. Without the report
/// nothing says that the theme's box is missing, and an empty element stands
/// where component's fills would be.
#[gpui::test]
fn a_box_that_cannot_be_drawn_is_named(cx: &mut TestAppContext) {
    let good = in_a_row(Some(PLACE), boxed());
    assert_eq!(TextField::step_button_unmapped(&good), None);
    let round = boxed().input(
        InputRule::new().step_button(PartPatch::new().corners(native_theme::Corners::uniform(4.0))),
    );
    let bad = in_a_row(Some(PLACE), round);
    assert_eq!(
        TextField::step_button_unmapped(&bad).map(|unmapped| unmapped.home()),
        Some("input.step_button")
    );
    let (cx, _) = drawn(cx, &bad, true);
    assert!(cx.debug_bounds(BOX).is_none());
}

/// A theme that states neither keeps its column of arrows, with no box in
/// it: every preset but adwaita (gnome-rows.md GN-39), whose two stand beside
/// each other in theirs.
#[gpui::test]
fn adwaita_alone_has_a_row_and_a_box(cx: &mut TestAppContext) {
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        let row = r.input.step_buttons == Some(StepButtons::Row);
        assert_eq!(row, preset == Preset::Adwaita, "{preset:?}");
        let (cx, _) = drawn(cx, &r, true);
        let (up, down) = (bounds(cx, UP), bounds(cx, DOWN));
        if row {
            assert_eq!(down.right(), up.left(), "{preset:?}");
            assert!(cx.debug_bounds(BOX).is_some(), "{preset:?}");
            continue;
        }
        assert_eq!(up.left(), down.left(), "{preset:?}");
        assert!(up.top() < down.top(), "{preset:?}");
        assert!(cx.debug_bounds(BOX).is_none(), "{preset:?}");
    }
}
