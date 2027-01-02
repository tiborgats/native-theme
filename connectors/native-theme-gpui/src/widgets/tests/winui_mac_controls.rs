//! The keys and presses of WinUI 3's and AppKit's push button, check box,
//! radio, switch, group of toggles, group of radios and slider
//! (`button.interaction` `WinUiButton` and `NsButton`, `slider.interaction`
//! `WinUiSlider` and `NsSlider`), and the controls Tab passes by
//! (`button.takes_tab`).

use gpui::MouseButton;
use gpui_component::IndexPath;
use gpui_component::searchable_list::SearchableVec;
use native_theme::{ButtonInteraction, SliderInteraction};

use super::button::{key_down, key_up};
use super::gnome_buttons::{
    Asked, CONTROLS, Control, check_box, control_window, has_focus, said, segments, switch,
};
use super::*;
use crate::widgets::RadioGroup;

const WINUI: ButtonInteraction = ButtonInteraction::WinUiButton;
const MAC: ButtonInteraction = ButtonInteraction::NsButton;
const NOTHING: [bool; 0] = [];

/// What the press of Space or Enter asks of the control at `selector`: Tab
/// came to the first of the segments.
fn wanted(selector: &str) -> bool {
    selector != "second"
}

/// WinUI's Space asks nothing at its press nor at a repeat, and acts at its
/// release. Under GNOME's rules, and by a key read as any platform's, the
/// press would ask.
#[gpui::test]
fn winuis_controls_act_at_the_release_of_space(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        let mut base = base.clone();
        let (cx, asked) = control_window(&mut base, WINUI, build, false);
        focus_next(cx);
        redraw(cx);
        key_down(cx, "space", false);
        redraw(cx);
        key_down(cx, "space", true);
        redraw(cx);
        assert_eq!(said(&asked), NOTHING, "{selector}: held");
        key_up(cx, "space");
        assert_eq!(said(&asked), [wanted(selector)], "{selector}: let go");
    }
}

/// Under windows-11 a switch held by Space looks as at rest and changes at
/// the release, where a check box held so is drawn pressed. Drawn by its
/// hold the switch would take `switch.track(PRESSED)`.
#[gpui::test]
fn winuis_space_draws_no_switch_pressed(base: &mut TestAppContext) {
    use native_theme::MotionPreference::Reduced;
    let r = preset_resolved(
        Preset::Windows11,
        &ThemeContext::light().with_motion(Reduced),
    );
    assert_eq!(r.button.interaction, Some(WINUI), "precondition");
    let fill = |state| r.switch.track(state).fill;
    assert_ne!(
        fill(WidgetState::PRESSED),
        fill(WidgetState::NONE),
        "precondition"
    );
    let builds: [(Control, &str, bool); 2] =
        [(switch, "switch", false), (check_box, "check box", true)];
    for (build, what, pressed) in builds {
        let mut base = base.clone();
        let asked = Asked::default();
        let noted = asked.clone();
        let cx = window_with_preset_resolved(
            &mut base,
            &r,
            Box::new(move |_, _| build(false, noted.clone())),
        );
        // At rest with its ring, as after a Tab.
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        let [rest, held] = super::button::space_held_look(cx);
        assert_eq!(held != rest, pressed, "{what}: Space held");
        assert_eq!(said(&asked), [true], "{what}: the release");
    }
}

/// Another key pressed while Space is held drops the press: its release asks
/// nothing. By gpui's own keyboard click the release after another key's
/// whole press would ask nothing either, but that after a repeat of Space
/// would.
#[gpui::test]
fn another_key_drops_winuis_held_press(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        let mut base = base.clone();
        let (cx, asked) = control_window(&mut base, WINUI, build, false);
        focus_next(cx);
        redraw(cx);
        key_down(cx, "space", false);
        redraw(cx);
        key_down(cx, "a", false);
        redraw(cx);
        key_down(cx, "space", true);
        redraw(cx);
        key_up(cx, "space");
        redraw(cx);
        assert_eq!(said(&asked), NOTHING, "{selector}: dropped");
        key_down(cx, "space", false);
        redraw(cx);
        key_up(cx, "space");
        assert_eq!(said(&asked), [wanted(selector)], "{selector}: pressed anew");
    }
}

/// WinUI's Enter works a push button and a toggle button as Space does, and
/// does nothing to a check box, a radio and a switch, which gpui-base's
/// answer with it.
#[gpui::test]
fn winuis_enter_presses_a_button_alone(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        let mut base = base.clone();
        let (cx, asked) = control_window(&mut base, WINUI, build, false);
        focus_next(cx);
        redraw(cx);
        key_down(cx, "enter", false);
        redraw(cx);
        assert_eq!(said(&asked), NOTHING, "{selector}: the press");
        key_up(cx, "enter");
        let asked = said(&asked);
        if matches!(selector, "control" | "second") {
            assert_eq!(asked, [wanted(selector)], "{selector}: the release");
        } else {
            assert_eq!(asked, NOTHING, "{selector}: Enter");
        }
    }
}

/// The keypad's `+` checks an unchecked box and its `-` unchecks a checked
/// one, each at its press and neither the other way.
#[gpui::test]
fn winuis_check_box_takes_the_keypads_signs(base: &mut TestAppContext) {
    let cases: [(&str, bool, &[bool]); 4] = [
        ("add", false, &[true]),
        ("subtract", false, &[]),
        ("add", true, &[]),
        ("subtract", true, &[false]),
    ];
    for (key, on, want) in cases {
        let mut base = base.clone();
        let (cx, asked) = control_window(&mut base, WINUI, check_box, on);
        focus_next(cx);
        redraw(cx);
        key_down(cx, key, false);
        assert_eq!(said(&asked), want, "{key}, checked {on}");
    }
}

/// A left press gives WinUI's controls the focus and AppKit's none, and both
/// act at the release. gpui-base's check box and radio take none, its button
/// and switch do.
#[gpui::test]
fn a_press_gives_the_focus_under_winui_and_never_under_appkit(base: &mut TestAppContext) {
    for (interaction, takes) in [(WINUI, true), (MAC, false)] {
        for (build, selector) in CONTROLS {
            let mut base = base.clone();
            let (cx, asked) = control_window(&mut base, interaction, build, false);
            let at = centre(bounds(cx, selector));
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            redraw(cx);
            assert_eq!(has_focus(cx), takes, "{selector} under {interaction:?}");
            assert_eq!(said(&asked), NOTHING, "{selector}: the press");
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            assert_eq!(said(&asked), [true], "{selector}: the release");
        }
    }
}

/// The radio of a group at `ix`, chosen where `chosen` says so, which it sets
/// as it is chosen.
fn radio_at(ix: usize, chosen: &Rc<Cell<usize>>) -> Radio {
    let chosen = chosen.clone();
    Radio::new(("radio", ix))
        .label("Label")
        .checked(chosen.get() == ix)
        .on_change(move |_, window, _| {
            chosen.set(ix);
            window.refresh();
        })
}

/// Three radios of a group, the middle one chosen, each noting its index.
fn radios(chosen: Rc<Cell<usize>>) -> AnyElement {
    RadioGroup::new("g")
        .children([0, 1, 2].map(|ix| radio_at(ix, &chosen)))
        .into_any_element()
}

/// Five radios of a group in two columns, its last row one alone.
fn radios_in_columns(chosen: Rc<Cell<usize>>) -> AnyElement {
    RadioGroup::new("g")
        .axis(gpui::Axis::Horizontal)
        .flex_wrap()
        .w(px(200.))
        .children([0, 1, 2, 3, 4].map(|ix| radio_at(ix, &chosen).w(px(100.))))
        .into_any_element()
}

/// A window of `radios` with `edit` made to kde-breeze's theme, its group
/// reached by Tab where it can be.
fn radio_window(
    cx: &mut TestAppContext,
    radios: fn(Rc<Cell<usize>>) -> AnyElement,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Rc<Cell<usize>>) {
    let chosen = Rc::new(Cell::new(1));
    let kept = chosen.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| radios(kept.clone())),
    );
    settle(cx);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    (cx, chosen)
}

/// Draws the frame after, which gpui-base's group asks for to move its Tab
/// stop (`radio_group.rs`, `RadioGroupScope`).
fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    redraw(cx);
}

/// What is chosen after each of `keys`.
fn steps(cx: &mut VisualTestContext, chosen: &Cell<usize>, keys: &[&'static str]) -> Vec<usize> {
    keys.iter()
        .map(|key| {
            activate_key(cx, key);
            settle(cx);
            chosen.get()
        })
        .collect()
}

/// windows.md E144: in two columns Right and Left choose the radio that lies
/// there, and none at a row's end, from right to left too, where a row's
/// first radio is its right one; Down and Up the next and the one before,
/// across the rows. By the group's order Right at a row's end would go on to
/// the next row.
#[gpui::test]
fn winuis_right_goes_to_the_radio_that_lies_there(base: &mut TestAppContext) {
    for (direction, want) in [
        (gpui_base::LayoutDirection::Ltr, [1, 0, 0, 1, 2, 3, 4, 4]),
        (gpui_base::LayoutDirection::Rtl, [0, 1, 1, 0, 1, 0, 1, 0]),
    ] {
        let mut base = base.clone();
        let (cx, chosen) = radio_window(&mut base, radios_in_columns, |r| {
            r.button.interaction = Some(WINUI);
        });
        cx.update(|_, cx| direction.set_global(cx));
        settle(cx);
        let keys = [
            "right", "left", "left", "right", "down", "right", "down", "right",
        ];
        let went = steps(cx, &chosen, &keys);
        cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
        assert_eq!(went, want, "{direction:?}");
    }
}

/// WinUI's Down and Up choose as they go and stop at the group's ends, where
/// gpui-base's go round, and Right and Left find none beside them in one
/// column; with Ctrl they move the focus alone, where gpui-base's do nothing.
#[gpui::test]
fn winuis_arrows_stop_at_a_radio_groups_ends(base: &mut TestAppContext) {
    let mut wrapped = base.clone();
    let keys = ["down", "right", "down", "up", "left", "up", "up"];
    let (cx, chosen) = radio_window(&mut wrapped, radios, |r| r.button.interaction = None);
    let want = [2, 0, 1, 0, 2, 1, 0];
    assert_eq!(steps(cx, &chosen, &keys), want, "gpui-base's");
    let (cx, chosen) = radio_window(base, radios, |r| r.button.interaction = Some(WINUI));
    let want = [2, 2, 2, 1, 1, 0, 0];
    assert_eq!(steps(cx, &chosen, &keys), want, "WinUI's");
    assert_eq!(steps(cx, &chosen, &["ctrl-down"]), [0], "the focus alone");
    assert_eq!(steps(cx, &chosen, &["space"]), [1], "where it went");
}

/// Where `button.takes_tab` is false Tab reaches no button, check box,
/// radio, switch, segment, group of radios, slider nor drop-down; where it
/// is true or unstated it reaches each.
#[gpui::test]
fn tab_passes_by_what_does_not_take_it(base: &mut TestAppContext) {
    fn slider() -> AnyElement {
        fn built(window: &mut Window, cx: &mut App) -> AnyElement {
            let state = window.use_keyed_state("slider", cx, |_, _| SliderState::new());
            Slider::new(&state).w(px(140.)).into_any_element()
        }
        Built(built).into_any_element()
    }
    fn drop_down() -> AnyElement {
        fn built(window: &mut Window, cx: &mut App) -> AnyElement {
            let state = window.use_keyed_state("drop-down", cx, |window, cx| {
                let rows = SearchableVec::new(vec!["One", "Two"]);
                DropDownState::new(rows, vec![IndexPath::default()], window, cx)
            });
            DropDown::new(&state).id("dd").into_any_element()
        }
        Built(built).into_any_element()
    }
    let asked = Asked::default();
    type Draws = Rc<dyn Fn() -> AnyElement>;
    let mut controls: Vec<(&str, Draws)> = vec![
        ("slider", Rc::new(slider)),
        ("drop-down", Rc::new(drop_down)),
        ("radios", Rc::new(|| radios(Rc::new(Cell::new(1))))),
    ];
    for (build, selector) in CONTROLS {
        let asked = asked.clone();
        controls.push((selector, Rc::new(move || build(false, asked.clone()))));
    }
    for (name, build) in controls {
        for (takes, want) in [(Some(false), false), (Some(true), true), (None, true)] {
            for interaction in [WINUI, MAC] {
                let (mut base, build) = (base.clone(), build.clone());
                let cx = window_with_resolved(
                    &mut base,
                    Preset::KdeBreeze,
                    ThemeContext::light(),
                    |r| {
                        r.button.interaction = Some(interaction);
                        r.button.takes_tab = takes;
                    },
                    Box::new(move |_, _| build()),
                );
                settle(cx);
                cx.update(|window, cx| window.focus_next(cx));
                assert_eq!(
                    has_focus(cx),
                    want,
                    "{name} under {interaction:?}, takes_tab {takes:?}"
                );
            }
        }
    }
}

/// An element built with the window at hand, as [`Build`]'s closures are.
#[derive(IntoElement)]
struct Built(fn(&mut Window, &mut App) -> AnyElement);

impl gpui::RenderOnce for Built {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

/// Under `takes_tab` false a group of toggles answers its arrows once the
/// focus is in it, and its segments stay pressable.
#[gpui::test]
fn what_tab_passes_by_still_answers_a_press(base: &mut TestAppContext) {
    let build: Control = segments;
    let asked = Asked::default();
    let noted = asked.clone();
    let cx = window_with_resolved(
        base,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            r.button.interaction = Some(MAC);
            r.button.takes_tab = Some(false);
        },
        Box::new(move |_, _| build(false, noted.clone())),
    );
    let second = centre(bounds(cx, "second"));
    cx.simulate_click(second, Modifiers::none());
    assert_eq!(said(&asked), [true]);
    assert!(!has_focus(cx));
}

/// A slider 140 wide from 0 to 100 by 1 at 50 under `interaction`, in
/// kde-breeze's look.
fn slider_under(
    cx: &mut TestAppContext,
    interaction: SliderInteraction,
) -> (&mut VisualTestContext, Entity<SliderState>) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let shown = state.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.slider.interaction = Some(interaction),
        Box::new(move |_, _| Slider::new(&shown).w(px(140.)).into_any_element()),
    );
    (cx, state)
}

/// Each toolkit's keys from 50: WinUI's page keys nothing, AppKit's Right a
/// twentieth of the range, with Option too, and its page keys to the ends;
/// its Left, which was not measured, gpui-base's single step, and with Option
/// nothing.
#[gpui::test]
fn a_sliders_keys_are_its_toolkits(base: &mut TestAppContext) {
    use SliderInteraction::{NsSlider, WinUiSlider};
    let cases: [(SliderInteraction, &[(&str, f32)]); 2] = [
        (
            WinUiSlider,
            &[
                ("right", 51.),
                ("up", 52.),
                ("left", 51.),
                ("down", 50.),
                ("pageup", 50.),
                ("pagedown", 50.),
                ("end", 100.),
                ("home", 0.),
            ],
        ),
        (
            NsSlider,
            &[
                ("right", 55.),
                ("alt-right", 60.),
                ("left", 59.),
                ("alt-left", 59.),
                ("pageup", 100.),
                ("pagedown", 0.),
            ],
        ),
    ];
    for (interaction, keys) in cases {
        let mut base = base.clone();
        let (cx, state) = slider_under(&mut base, interaction);
        focus_next(cx);
        for (key, want) in keys {
            cx.simulate_keystrokes(key);
            assert_eq!(
                slider_value(cx, &state),
                *want,
                "{key} under {interaction:?}"
            );
        }
    }
}

/// AppKit's Right was measured from left to right, alone and with Option:
/// from right to left it is gpui-base's step down, and with another modifier
/// nothing. With the twentieth taken there too the value would be 45.
#[gpui::test]
fn appkits_right_is_its_own_from_left_to_right_alone(cx: &mut TestAppContext) {
    let (cx, state) = slider_under(cx, SliderInteraction::NsSlider);
    focus_next(cx);
    for key in ["shift-right", "ctrl-right", "alt-shift-right"] {
        cx.simulate_keystrokes(key);
        assert_eq!(slider_value(cx, &state), 50., "{key}");
    }
    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    redraw(cx);
    cx.simulate_keystrokes("right");
    let mirrored = slider_value(cx, &state);
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    assert_eq!(mirrored, 49., "from right to left");
}

/// A left press on the rail and on the thumb itself: WinUI's gives the focus
/// and puts the thumb under the pointer both times, AppKit's gives none.
/// gpui-base's thumb keeps its place and gives no focus where it is pressed.
#[gpui::test]
fn a_press_on_a_slider_is_its_toolkits(base: &mut TestAppContext) {
    use SliderInteraction::{NsSlider, WinUiSlider};
    let mut winui = base.clone();
    let (cx, state) = slider_under(&mut winui, WinUiSlider);
    let thumb = bounds(cx, "native-slider-thumb");
    let off_centre = point(thumb.right() - px(2.), thumb.center().y);
    cx.simulate_mouse_move(off_centre, None, Modifiers::none());
    cx.simulate_mouse_down(off_centre, MouseButton::Left, Modifiers::none());
    assert!(has_focus(cx), "a press on WinUI's thumb");
    assert!(
        slider_value(cx, &state) > 50.,
        "the thumb goes under the pointer"
    );
    cx.simulate_mouse_up(off_centre, MouseButton::Left, Modifiers::none());
    let rail = bounds(cx, "native-slider-rail");
    let start = point(rail.left() + px(1.), rail.center().y);
    cx.simulate_mouse_move(start, None, Modifiers::none());
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    assert_eq!(slider_value(cx, &state), 0., "the rail's start");

    let (cx, _) = slider_under(base, NsSlider);
    for selector in ["native-slider-thumb", "native-slider-rail"] {
        let at = centre(bounds(cx, selector));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        assert!(!has_focus(cx), "AppKit's {selector}");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    }
}
