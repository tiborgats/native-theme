//! `group_box_mnemonic`: a group box's title read with mnemonics, whose
//! letter gives the focus to its first child (kde-more.md K619, K650, K652,
//! K657).

use gpui_component::input::{Input, InputState};
use native_theme::WidgetState;

use super::*;
use crate::widgets::group_box::styles;
use crate::widgets::{TextField, group_box_mnemonic};

/// A push button of `label`, whose label marks nothing, logging its clicks.
fn logging(id: &'static str, label: &'static str, log: &Log) -> Button {
    let log = log.clone();
    Button::new(id)
        .label(label)
        .on_click(move |_, _, _| log.borrow_mut().push(label))
}

/// `content` in a group box `Gro&up` of `r` in `state`.
fn grouped(r: &ResolvedTheme, state: WidgetState, content: impl IntoElement) -> AnyElement {
    group_box_mnemonic(r, state, "Gro&up", content).expect("the group box maps")
}

fn focused(cx: &mut VisualTestContext, on: &FocusHandle) -> bool {
    cx.update(|window, _| on.is_focused(window))
}

/// K619, K657: Alt and the letter of a group box's title give the focus to
/// its first child, which is not clicked: Space then clicks it. Pressed
/// again, from the second child too, the letter gives it to the first one
/// again. A button before the box, the window's first Tab stop, is passed
/// over, and a label in the box too.
#[gpui::test]
fn a_group_boxs_letter_focuses_its_first_child(cx: &mut TestAppContext) {
    let (r, log) = (kde(), Log::default());
    let (own, shared) = (r.clone(), log.clone());
    let (cx, anchor) = stage(cx, &r, move |_, _| {
        let content = div()
            .child("A label")
            .child(logging("first", "First", &shared))
            .child(logging("second", "Second", &shared));
        div()
            .child(logging("before", "Before", &shared))
            .child(grouped(&own, WidgetState::NONE, content))
            .into_any_element()
    });
    key(cx, "u");
    assert!(
        focused(cx, &anchor),
        "K625: the letter alone moved the focus"
    );
    key(cx, "alt-u");
    assert!(!focused(cx, &anchor), "K619: the focus stayed where it was");
    assert!(log.borrow().is_empty(), "K657: the letter clicked a child");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["First"], "K619: not the first child");
    key(cx, "alt-u");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["First"; 2], "K619: pressed again");
    key(cx, "tab");
    key(cx, "alt-u");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["First"; 3], "from the second child");
}

/// K657: a group box with no child that takes the focus changes nothing, and
/// so does a disabled one's letter, which is none.
#[gpui::test]
fn a_group_box_with_nothing_to_focus_changes_nothing(base: &mut TestAppContext) {
    for (what, state, child) in [
        ("only a label", WidgetState::NONE, false),
        ("a disabled box", WidgetState::DISABLED, true),
    ] {
        let (r, log) = (kde(), Log::default());
        let (own, shared) = (r.clone(), log.clone());
        let mut app = base.new_app();
        let (cx, anchor) = stage(&mut app, &r, move |_, _| {
            let content = div()
                .child("A label")
                .children(child.then(|| logging("in", "In", &shared)));
            div()
                .child(logging("before", "Before", &shared))
                .child(grouped(&own, state, content))
                .into_any_element()
        });
        for press in 1..=2 {
            key(cx, "alt-u");
            assert!(
                focused(cx, &anchor),
                "{what}: press {press} moved the focus"
            );
        }
    }
}

/// What stands in the box of [`a_disabled_child_in_front_stops_the_letter`]
/// before its enabled button.
#[derive(Clone, Copy, Debug)]
enum Front {
    Button,
    Marked,
    Checkbox,
    Radio,
    Field,
}

/// K657: a disabled child in front of the first one that takes the focus
/// stops the letter, nothing taking the focus: a push button whose label
/// marks a letter or not, a check box, a radio button and a text field.
/// Each enabled takes it, and a disabled one after it, or before the box,
/// stops nothing.
#[gpui::test]
fn a_disabled_child_in_front_stops_the_letter(base: &mut TestAppContext) {
    let front = |front: Front, off: bool, window: &mut Window, cx: &mut App| match front {
        Front::Button => Button::new("front")
            .label("Front")
            .disabled(off)
            .into_any_element(),
        Front::Marked => Button::new("front")
            .label("&Front")
            .mnemonics()
            .disabled(off)
            .into_any_element(),
        Front::Checkbox => Checkbox::new("front")
            .label("Front")
            .disabled(off)
            .into_any_element(),
        Front::Radio => Radio::new("front")
            .label("Front")
            .disabled(off)
            .into_any_element(),
        Front::Field => {
            let state = window.use_keyed_state("front", cx, InputState::new);
            TextField::input(&state, Input::new(&state))
                .disabled(off)
                .into_any_element()
        }
    };
    for kind in [
        Front::Button,
        Front::Marked,
        Front::Checkbox,
        Front::Radio,
        Front::Field,
    ] {
        for off in [true, false] {
            let (r, log) = (kde(), Log::default());
            let (own, shared) = (r.clone(), log.clone());
            let mut app = base.new_app();
            let (cx, anchor) = stage(&mut app, &r, move |window, cx| {
                let content = div()
                    .child(front(kind, off, window, cx))
                    .child(logging("next", "Next", &shared))
                    .child(Button::new("after").label("After").disabled(true));
                div()
                    .child(Button::new("outside").label("Outside").disabled(true))
                    .child(grouped(&own, WidgetState::NONE, content))
                    .into_any_element()
            });
            key(cx, "alt-u");
            assert_eq!(
                focused(cx, &anchor),
                off,
                "K657: {kind:?}, disabled {off}: the focus"
            );
            key(cx, "space");
            assert!(
                log.borrow().is_empty(),
                "K657: {kind:?}, disabled {off}: the second child took the focus"
            );
        }
    }
}

/// K650: a group box sharing its letter with a push button focuses its first
/// child on its turn, the button the next one, neither clicked.
#[gpui::test]
fn a_group_box_takes_its_turn_in_a_tie(cx: &mut TestAppContext) {
    let (r, log) = (kde(), Log::default());
    let (own, shared) = (r.clone(), log.clone());
    let (cx, _) = stage(cx, &r, move |_, _| {
        div()
            .child(grouped(
                &own,
                WidgetState::NONE,
                logging("in", "In", &shared),
            ))
            .child(logging("push", "P&ush", &shared).mnemonics())
            .into_any_element()
    });
    for (press, expected) in [(1, "In"), (2, "P&ush"), (3, "In")] {
        log.borrow_mut().clear();
        key(cx, "alt-u");
        assert!(log.borrow().is_empty(), "K650: press {press} clicked");
        key(cx, "space");
        assert_eq!(*log.borrow(), vec![expected], "K650: press {press}");
    }
}

/// Two boxes of one window, each with its own letter and its own child: the
/// letter reaches its own box's.
#[gpui::test]
fn each_boxs_letter_reaches_its_own_child(cx: &mut TestAppContext) {
    let (r, log) = (kde(), Log::default());
    let (own, shared) = (r.clone(), log.clone());
    let (cx, _) = stage(cx, &r, move |_, _| {
        let boxed = |title: &'static str, id: &'static str| {
            group_box_mnemonic(&own, WidgetState::NONE, title, logging(id, id, &shared))
                .expect("the group box maps")
        };
        div()
            .child(boxed("&View", "view"))
            .child(boxed("&Edit", "edit"))
            .into_any_element()
    });
    for (letter, child) in [("alt-e", "edit"), ("alt-v", "view")] {
        log.borrow_mut().clear();
        key(cx, letter);
        key(cx, "space");
        assert_eq!(*log.borrow(), vec![child], "{letter}");
    }
}

/// Under a theme that states no mnemonic mode (`material-3`) the letter does
/// nothing (K595).
#[gpui::test]
fn without_a_stated_mode_a_group_boxs_letter_does_nothing(cx: &mut TestAppContext) {
    let silent = preset_resolved(Preset::Material3, &ThemeContext::light());
    let (own, log) = (silent.clone(), Log::default());
    let (cx, anchor) = stage(cx, &silent, move |_, _| {
        grouped(&own, WidgetState::NONE, logging("in", "In", &log))
    });
    key(cx, "alt-u");
    assert!(focused(cx, &anchor), "the letter moved the focus");
}

/// The box is `geometry::group_box`'s at rest; disabled it is what
/// `group_box.container(DISABLED)` and `title(DISABLED)` state, which
/// `colors.disabled_opacity` dims no more.
#[test]
fn a_disabled_group_box_has_its_own_look_once() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
        assert_eq!(
            styles(&r, WidgetState::NONE),
            crate::geometry::group_box(&r),
            "at rest"
        );
        let [rest, off] = [WidgetState::NONE, WidgetState::DISABLED]
            .map(|state| styles(&r, state).expect("the group box maps"));
        let stated = r.group_box.title(WidgetState::DISABLED).color;
        assert_eq!(off.title.text.color, Some(crate::hsla(stated)));
        assert_ne!(off.title.text.color, rest.title.text.color, "the title");
        assert_ne!(off.root.background, rest.root.background, "the frame");

        r.colors.disabled_opacity = 0.5;
        let stated = styles(&r, WidgetState::DISABLED).expect("the group box maps");
        assert_eq!(
            (stated.title.text.color, stated.root.background),
            (off.title.text.color, off.root.background),
            "a stated disabled look is dimmed no more"
        );
    }
}

/// K638: the title, which kde-breeze centres, is drawn in pieces centred on
/// the width drawn while its line shows: under a text system that kerns
/// `AV` by 3 px the line under the `V` of `A&V` lies where it does without
/// the kern, the text 3 px narrower and its pieces 3 px wider than it, each
/// centred. Kept at its start, it would lie 1.5 px further right. Skipped as
/// `the_mnemonic_line_shows_while_alt_is_held` is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_centred_titles_split_label_is_centred_on_the_width_drawn(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    let titled: fn() -> AnyElement = || {
        group_box_mnemonic(&kde(), WidgetState::NONE, "A&V", div().child("Text"))
            .expect("the group box maps")
    };
    let column = |rows: &[Band], what: &str| -> [f32; 2] {
        match rows {
            [([l, _, r, _], _)] => [*l, *r],
            _ => panic!("{what}: the line is not one quad: {rows:?}"),
        }
    };
    let names = ("native-group-box-title", "native-group-box-title");
    for scale in [1.0_f32, 2.0] {
        let (plain, _, _) = control_line(base, scale, 0.0, names, titled);
        let (kerned, _, _) = control_line(base, scale, 3.0, names, titled);
        let [plain_l, plain_r] = column(&plain, &format!("{scale}: plain"));
        let [l, r] = column(&kerned, &format!("{scale}: kerned"));
        assert!(
            (l - plain_l).abs() <= 1.0 && (r - plain_r).abs() <= 1.0,
            "{scale}: the V's line moved with the kern: {l}..{r} against {plain_l}..{plain_r}"
        );
    }
}
