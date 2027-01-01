//! Each status of iced's own widgets against the gradient the theme states
//! for it.

use std::sync::Arc;

use iced_core::{Background, Color};
use iced_widget::{button, checkbox, toggler};
use native_theme::{
    ButtonRule, ButtonVariant, CheckboxRule, Color as Model, GradientStop, InputRule, MenuRule,
    Paint, PaintLayer, PartPatch, Preset, RadioRule, ResolvedTheme, SegmentedControlRule, Stroke,
    SwitchRule, TextPatch, Theme, ThemeContext, ThemePatch, ToolbarRule, WidgetState,
};

use super::super::super::ramp::Ramp;
use super::super::super::{to_color, to_theme};
use super::super::SegmentPosition;
use crate::toolkit::styles as old;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOP: Model = Model::new(0.2, 0.6, 1.0, 1.0);
const FOOT: Model = Model::new(0.0, 0.4, 0.8, 1.0);

/// A gradient from `top` down to `foot`.
fn down(top: Model, foot: Model) -> Paint {
    Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(
            [(0.0, top), (1.0, foot)].map(|(offset, color)| GradientStop { offset, color }),
        ),
        blend: Default::default(),
    }])
}

fn fill(paint: Paint) -> PartPatch {
    PartPatch::new().fill(paint)
}

fn adwaita(patch: ThemePatch) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The colours of `background`'s stops in order; `None` for one colour.
fn stops(background: Background) -> Option<Vec<Color>> {
    let Background::Gradient(iced_core::Gradient::Linear(linear)) = background else {
        return None;
    };
    Some((linear.stops.iter().flatten()).map(|s| s.color).collect())
}

/// The two stops, each as `to` makes it.
fn both(top: Model, foot: Model, to: impl Fn(Color) -> Color) -> Option<Vec<Color>> {
    Some([top, foot].map(|stop| to(to_color(stop))).to_vec())
}

/// A button, a toggle that is on and a switch whose pressed gradient is the
/// one at rest turned round, as macOS 15's pressed blue is near to, draw
/// each in its own status, and a hovered fill of one colour stays flat where
/// it is the colour halfway along the gradient at rest. With one list of
/// gradients for every status, looked up by that colour, each of the three
/// was the gradient at rest.
#[test]
fn a_status_draws_its_own_gradient() -> TestResult {
    use button::Status;
    let middle = Ramp::of(&down(TOP, FOOT)).ok_or("no gradient")?.middle();
    let flat = Paint::Solid(Model::new(middle.r, middle.g, middle.b, middle.a));
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let at = |state: WidgetState, paint: &Paint| {
        ThemePatch::new()
            .button(ButtonRule::new().states(state).body(fill(paint.clone())))
            .switch(SwitchRule::new().states(state).track(fill(paint.clone())))
    };
    let on = WidgetState::CHECKED;
    let themes = Theme::preset(Preset::Adwaita)
        .with_patch(at(WidgetState::NONE, &down(TOP, FOOT)))
        .with_patch(at(hover, &flat))
        .with_patch(at(pressed, &down(FOOT, TOP)))
        .with_patch(at(on, &down(TOP, FOOT)))
        .with_patch(at(on | hover, &flat))
        .with_patch(at(on | pressed, &down(FOOT, TOP)));
    let r = themes.resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let want = [
        (Status::Active, both(TOP, FOOT, |c| c)),
        (Status::Hovered, None),
        (Status::Pressed, both(FOOT, TOP, |c| c)),
    ];
    let (plain, checked) = (
        super::super::button(&r)?,
        super::super::button_toggle(&r, true)?,
    );
    for (status, want) in want {
        for style in [plain(&theme, status), checked(&theme, status)] {
            let background = style.background.ok_or("no fill")?;
            assert_eq!(stops(background), want, "{status:?}");
        }
    }
    let held = |also| super::super::toggler_pressed_over(&r, Color::WHITE, also);
    let (by_key, by_pointer) = (held(WidgetState::FOCUS_VISIBLE)?, held(hover)?);
    let pointed = super::super::toggler(&r)?;
    for is_toggled in [false, true] {
        for background in [
            by_key(&theme, is_toggled).background,
            by_pointer(&theme, is_toggled).background,
        ] {
            assert_eq!(stops(background), both(FOOT, TOP, |c| c), "{is_toggled}");
        }
        let hovered = pointed(&theme, toggler::Status::Hovered { is_toggled });
        assert_eq!(stops(hovered.background), None, "{is_toggled}");
    }
    Ok(())
}

/// The primary button, the flat and the toolbar button, off and on, and the
/// radio button draw each status's own gradient too, the hovered one that at
/// rest turned round, so that the two are one colour halfway along. Handed
/// their colours alone, each status was one colour; looked up by it, the
/// hovered gradient was the one at rest.
#[test]
fn every_other_button_draws_its_statuses_gradients() -> TestResult {
    use button::Status;
    use iced_widget::radio;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let (on, off) = (WidgetState::CHECKED, WidgetState::DISABLED);
    let gradients = [
        (WidgetState::NONE, TOP, FOOT),
        (hover, FOOT, TOP),
        (pressed, FOOT, Model::WHITE),
        (off, Model::WHITE, TOP),
    ];
    let mut themes = Theme::preset(Preset::Adwaita);
    for flag in [WidgetState::NONE, on] {
        for (state, top, foot) in gradients {
            let paint = || fill(down(top, foot));
            let states = flag | state;
            let button = |variant| {
                ButtonRule::new()
                    .variant(variant)
                    .states(states)
                    .body(paint())
            };
            themes = themes.with_patch(
                ThemePatch::new()
                    .button(button(ButtonVariant::Primary))
                    .button(button(ButtonVariant::Flat))
                    .toolbar(ToolbarRule::new().states(states).button(paint()))
                    .radio(RadioRule::new().states(states).indicator(paint())),
            );
        }
    }
    let mut r = themes.resolve(&ThemeContext::light());
    r.button.disabled_opacity = Some(0.5);
    let theme = to_theme(&r)?;
    let [rest, hovered, held, disabled] = gradients.map(|(_, top, foot)| both(top, foot, |c| c));
    let halved = both(TOP, FOOT, |c| old::faded(c, 0.5));

    let primary = super::super::button_primary(&r)?;
    let [flat, flat_on] = [
        super::super::button_flat(&r, false)?,
        super::super::button_flat(&r, true)?,
    ];
    let [tool, tool_on] = [
        super::super::toolbar_button(&r, false)?,
        super::super::toolbar_button(&r, true)?,
    ];
    let statuses = [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
    ];
    let shown = |style: button::Style| style.background.and_then(stops);
    // The disabled primary button is the plain one's fill, which adwaita
    // states none of, so its own at rest, faded; a flat button has no fill
    // at rest, and a disabled one is drawn unchecked.
    assert_eq!(
        statuses.map(|status| shown(primary(&theme, status))),
        [rest.clone(), hovered.clone(), held.clone(), halved],
        "primary"
    );
    assert_eq!(
        statuses.map(|status| shown(flat(&theme, status))),
        [None, hovered.clone(), held.clone(), None],
        "flat"
    );
    assert_eq!(
        statuses.map(|status| shown(flat_on(&theme, status))),
        [rest.clone(), hovered.clone(), held.clone(), None],
        "flat, on"
    );
    assert_eq!(
        statuses.map(|status| shown(tool(&theme, status))),
        [
            rest.clone(),
            hovered.clone(),
            held.clone(),
            disabled.clone()
        ],
        "toolbar"
    );
    assert_eq!(
        statuses.map(|status| shown(tool_on(&theme, status))),
        [rest.clone(), hovered.clone(), held, disabled],
        "toolbar, on"
    );
    let circle = super::super::radio(&r)?;
    for is_selected in [false, true] {
        let active = circle(&theme, radio::Status::Active { is_selected });
        assert_eq!(stops(active.background), rest, "radio, {is_selected}");
        let pointed = circle(&theme, radio::Status::Hovered { is_selected });
        assert_eq!(stops(pointed.background), hovered, "radio, {is_selected}");
    }
    Ok(())
}

/// Disabled at half its opacity, a button, a toggle that is on, a check
/// box, a switch and the chosen segment draw the gradient at rest with each
/// stop faded as their style fades a fill of one colour; a gradient of the
/// theme's own for the disabled button is drawn as stated. Each was the
/// faded colour halfway along: the faded fill is no longer the gradient's
/// middle colour it was looked up by.
#[test]
fn a_disabled_gradient_is_faded_stop_by_stop() -> TestResult {
    let blue = || fill(down(TOP, FOOT));
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(blue()))
        .checkbox(CheckboxRule::new().indicator(blue()))
        .switch(SwitchRule::new().track(blue()))
        .segmented_control(
            SegmentedControlRule::new()
                .states(WidgetState::SELECTED)
                .segment(blue()),
        );
    let halved = |patch: ThemePatch| {
        let mut r = adwaita(patch);
        r.button.disabled_opacity = Some(0.5);
        r.checkbox.disabled_opacity = Some(0.5);
        r.switch.disabled_opacity = Some(0.5);
        r.segmented_control.disabled_opacity = Some(0.5);
        r
    };
    let r = halved(patch.clone());
    let theme = to_theme(&r)?;
    let off = button::Status::Disabled;
    let alone = both(TOP, FOOT, |c| old::faded(c, 0.5));
    for style in [
        super::super::button(&r)?(&theme, off),
        super::super::button_toggle(&r, true)?(&theme, off),
        super::super::button_primary(&r)?(&theme, off),
    ] {
        assert_eq!(stops(style.background.ok_or("no fill")?), alone);
    }
    let over = both(TOP, FOOT, |c| {
        old::faded_as_one(Color::WHITE, Color::WHITE, c, 0.5)
    });
    for on in [false, true] {
        let check = super::super::checkbox_over(&r, Color::WHITE)?;
        let style = check(&theme, checkbox::Status::Disabled { is_checked: on });
        assert_eq!(stops(style.background), over, "check box, {on}");
        let switch = super::super::toggler_over(&r, Color::WHITE)?;
        let style = switch(&theme, toggler::Status::Disabled { is_toggled: on });
        assert_eq!(stops(style.background), over, "switch, {on}");
    }
    let chosen = super::super::segment(&r, true, SegmentPosition::Only)?(&theme, off);
    let window = (r.colors.window.background)
        .map(to_color)
        .ok_or("no window")?;
    let Paint::Solid(track) = r.segmented_control.track(WidgetState::NONE).fill else {
        return Err("a track of no one colour".into());
    };
    let group = old::composite_over(to_color(track), window);
    assert_eq!(
        stops(chosen.background.ok_or("no fill")?),
        both(TOP, FOOT, |c| old::faded_as_one(window, group, c, 0.5)),
        "the chosen segment"
    );

    let own = ButtonRule::new()
        .states(WidgetState::DISABLED)
        .body(fill(down(FOOT, Model::WHITE)));
    let r = halved(patch.button(own));
    let style = super::super::button(&r)?(&to_theme(&r)?, off);
    assert_eq!(
        stops(style.background.ok_or("no fill")?),
        both(FOOT, Model::WHITE, |c| c)
    );
    Ok(())
}

/// A disabled gradient that is the one at rest turned round is a fill of its
/// own, though the two are one colour halfway along: a button, a toggle that
/// is on, the primary button, a text field and a text area draw it as
/// stated, their line faded once and laid over it, a button's label faded
/// alone. Compared by that colour it was the fill at rest, and was faded
/// with its line and its label.
#[test]
fn a_disabled_gradient_of_its_own_is_drawn_as_stated() -> TestResult {
    use button::Status;
    use iced_widget::{text_editor, text_input};
    let turned = down(FOOT, TOP);
    let middle = |paint: &Paint| Ramp::of(paint).map(|ramp| ramp.middle());
    let halfway = middle(&turned).ok_or("no gradient")?;
    assert_eq!(middle(&down(TOP, FOOT)), Some(halfway));
    let (line, ink) = (
        Model::new(1.0, 0.0, 0.0, 0.5),
        Model::new(0.1, 0.2, 0.3, 1.0),
    );
    let rest = || fill(down(TOP, FOOT)).stroke(Stroke::uniform(1.0, line));
    let off = WidgetState::DISABLED;
    let field = || InputRule::new().field(rest());
    let field_off = || InputRule::new().states(off).field(fill(turned.clone()));
    let mut r = adwaita(
        ThemePatch::new()
            .button(
                ButtonRule::new()
                    .body(rest())
                    .label(TextPatch::new().color(ink)),
            )
            .button(ButtonRule::new().states(off).body(fill(turned.clone())))
            .input(field())
            .input(field_off())
            .text_area(field())
            .text_area(field_off()),
    );
    r.button.disabled_opacity = Some(0.5);
    r.input.disabled_opacity = Some(0.5);
    r.text_area.disabled_opacity = Some(0.5);
    let theme = to_theme(&r)?;
    let as_stated = both(FOOT, TOP, |c| c);
    let over = old::composite_over(old::faded(to_color(line), 0.5), halfway);
    for (name, style) in [
        (
            "button",
            super::super::button(&r)?(&theme, Status::Disabled),
        ),
        (
            "toggle",
            super::super::button_toggle(&r, true)?(&theme, Status::Disabled),
        ),
        (
            "primary",
            super::super::button_primary(&r)?(&theme, Status::Disabled),
        ),
    ] {
        let background = style.background.ok_or("no fill")?;
        assert_eq!(stops(background), as_stated, "{name}");
        assert_eq!(style.border.color, over, "{name}");
        assert_eq!(style.text_color, old::faded(to_color(ink), 0.5), "{name}");
    }
    let style = super::super::text_input(&r)?(&theme, text_input::Status::Disabled);
    assert_eq!(stops(style.background), as_stated, "field");
    assert_eq!(style.border.color, over, "field");
    let style = super::super::text_editor(&r)?(&theme, text_editor::Status::Disabled);
    assert_eq!(stops(style.background), as_stated, "area");
    assert_eq!(style.border.color, over, "area");
    Ok(())
}

/// A text field, a text area, a pick list's menu and a segmented control's
/// track draw their gradient, each in the status it is stated for, a
/// disabled one's stops faded as the style fades one colour. Each was the
/// colour halfway along.
#[test]
fn the_fields_the_menu_and_the_track_draw_their_gradient() -> TestResult {
    use iced_widget::{text_editor, text_input};
    let focused = || {
        InputRule::new()
            .states(WidgetState::FOCUSED)
            .field(fill(down(FOOT, TOP)))
    };
    let rest = || InputRule::new().field(fill(down(TOP, FOOT)));
    let patch = ThemePatch::new()
        .input(rest())
        .input(focused())
        .text_area(rest())
        .text_area(focused())
        .menu(MenuRule::new().panel(fill(down(TOP, FOOT))))
        .segmented_control(SegmentedControlRule::new().track(fill(down(TOP, FOOT))));
    let mut r = adwaita(patch);
    r.input.disabled_opacity = Some(0.5);
    r.text_area.disabled_opacity = Some(0.5);
    r.segmented_control.disabled_opacity = Some(0.5);
    let theme = to_theme(&r)?;
    let (as_stated, turned) = (both(TOP, FOOT, |c| c), both(FOOT, TOP, |c| c));
    let halved = both(TOP, FOOT, |c| old::faded(c, 0.5));
    let on = |is_hovered: bool| text_input::Status::Focused { is_hovered };
    for (status, want) in [
        (text_input::Status::Active, &as_stated),
        (on(false), &turned),
        (on(true), &turned),
        (text_input::Status::Disabled, &halved),
    ] {
        let style = super::super::text_input(&r)?(&theme, status);
        assert_eq!(&stops(style.background), want, "{status:?}");
    }
    for (status, want) in [
        (text_editor::Status::Active, &as_stated),
        (text_editor::Status::Focused { is_hovered: true }, &turned),
        (text_editor::Status::Disabled, &halved),
    ] {
        let style = super::super::text_editor(&r)?(&theme, status);
        assert_eq!(&stops(style.background), want, "{status:?}");
    }
    let menu = super::super::menu(&r)?(&theme);
    assert_eq!(stops(menu.background), as_stated, "the menu");
    let window = r
        .colors
        .window
        .background
        .map(to_color)
        .ok_or("no window")?;
    let over = both(TOP, FOOT, |c| old::faded_as_one(window, window, c, 0.5));
    for (disabled, want) in [(false, as_stated), (true, over)] {
        let track = super::super::segmented_control(&r, disabled)?(&theme);
        let background = track.background.ok_or("no track")?;
        assert_eq!(stops(background), want, "the track, disabled {disabled}");
    }
    Ok(())
}

/// A translucent gradient, macOS 15's disabled switch that is on, which
/// gives no colour in its place (`Paint::fallback_color`), is drawn as a
/// gradient of those translucent colours where the switch states no
/// opacity, and is no fill left out.
#[test]
fn a_translucent_gradient_is_drawn() -> TestResult {
    let half = |c: Model| Model::new(c.r, c.g, c.b, 0.5);
    let paint = down(half(TOP), half(FOOT));
    assert_eq!(paint.fallback_color(), None);
    let on = WidgetState::CHECKED | WidgetState::DISABLED;
    let mut r = adwaita(ThemePatch::new().switch(SwitchRule::new().states(on).track(fill(paint))));
    r.switch.disabled_opacity = None;
    let style = super::super::toggler(&r)?(
        &to_theme(&r)?,
        toggler::Status::Disabled { is_toggled: true },
    );
    assert_eq!(stops(style.background), both(half(TOP), half(FOOT), |c| c));
    Ok(())
}
