//! What a press on a tool bar's button does to the keyboard focus (`toolbar.button_focus`).

use super::*;

/// kde-breeze whose tool buttons are given the focus by `rule`.
fn bar(rule: &str) -> NtTheme {
    patched_theme(
        Preset::KdeBreeze,
        &format!("[widgets.toolbar]\nbutton_focus = \"{rule}\"\n"),
    )
}

/// A focused text field and a button of `kind` beside it, the field laid first or last, and what
/// a click on the button left: the focused widget as of the press and as of the release, and
/// whether the field lost the focus in between.
struct Left {
    field: egui::Id,
    button: egui::Id,
    pressed: Option<egui::Id>,
    released: Option<egui::Id>,
    lost: bool,
}

fn click_beside(ctx: &egui::Context, kind: ButtonKind, (first, enabled): (bool, bool)) -> Left {
    let mut text = String::from("text");
    let mut ids = [egui::Id::NULL; 2];
    let mut lost = false;
    let mut clicked = false;
    let mut centre = egui::Pos2::ZERO;
    let mut show = |input: egui::RawInput, focus: bool| {
        let _ = pass(ctx, input, |ui| {
            for field in [first, !first] {
                if field {
                    let response = ui.text_edit_singleline(&mut text);
                    if focus {
                        response.request_focus();
                    }
                    lost |= response.lost_focus();
                    ids[0] = response.id;
                } else {
                    let response = ui.add(Button::new("Bold").kind(kind).enabled(enabled));
                    clicked |= response.clicked();
                    centre = response.rect.center();
                    ids[1] = response.id;
                }
            }
        });
        (ctx.memory(|m| m.focused()), centre, clicked)
    };
    show(idle(), true);
    let (_, at, _) = show(idle(), false);
    let (pressed, _, _) = show(pointer(at, true), false);
    show(pointer(at, false), false);
    let (released, _, clicked) = show(idle(), false);
    assert_eq!(clicked, enabled, "the button is clicked");
    let [field, button] = ids;
    Left {
        field,
        button,
        pressed,
        released,
        lost,
    }
}

/// Under `never` and `tab` a click on a tool button leaves the focus in the field, which never
/// loses it in between, wherever the field is laid. Without the button's word to the plugin egui
/// takes the focus from the field at the release.
#[test]
fn a_press_on_a_tool_button_leaves_the_focus_in_the_field() {
    for rule in ["never", "tab"] {
        for first in [true, false] {
            let ctx = installed(&bar(rule));
            let left = click_beside(&ctx, ButtonKind::Tool, (first, true));
            let case = format!("{rule}, the field first {first}");
            assert_eq!(left.pressed, Some(left.field), "{case}: pressed");
            assert_eq!(left.released, Some(left.field), "{case}: released");
            assert!(!left.lost, "{case}: the field kept it throughout");
            assert_eq!(
                ctx.options(|o| o.input_options.surrender_focus_on),
                egui::SurrenderFocusOn::default(),
                "{case}: the application's own rule stands after the pass"
            );
        }
    }
}

/// An application whose widgets give up the focus at the press itself, not at the click, has it
/// kept too: egui's rule is read in the pass of the press.
#[test]
fn the_focus_stays_under_the_rule_of_a_press_too() {
    let ctx = installed(&bar("tab"));
    let rule = egui::SurrenderFocusOn::Presses;
    ctx.options_mut(|o| o.input_options.surrender_focus_on = rule);
    let left = click_beside(&ctx, ButtonKind::Tool, (true, true));
    assert_eq!(left.released, Some(left.field));
    assert!(!left.lost);
    assert_eq!(ctx.options(|o| o.input_options.surrender_focus_on), rule);
}

/// Under `tab_and_click` the button has the focus from the press on. Without the request the
/// field keeps it until the release and nothing has it after.
#[test]
fn a_press_on_a_tool_button_gives_it_the_focus_where_the_theme_says_so() {
    for first in [true, false] {
        let ctx = installed(&bar("tab_and_click"));
        let left = click_beside(&ctx, ButtonKind::Tool, (first, true));
        assert_eq!(left.pressed, Some(left.button), "the field first {first}");
        assert_eq!(left.released, Some(left.button), "the field first {first}");
    }
}

/// Under a theme that states nothing, for a push button and for a disabled tool button egui's own
/// rule stands: the click takes the focus from the field and gives it to none.
#[test]
fn elsewhere_eguis_own_rule_stands() {
    let silent = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&silent).toolbar.button_focus, None, "the case");
    for (theme, kind, enabled) in [
        (silent, ButtonKind::Tool, true),
        (bar("never"), ButtonKind::Push, true),
        (bar("never"), ButtonKind::Tool, false),
    ] {
        let ctx = installed(&theme);
        let left = click_beside(&ctx, kind, (true, enabled));
        assert_eq!(left.released, None, "{kind:?}, enabled {enabled}");
        assert!(left.lost, "{kind:?}, enabled {enabled}");
    }
}
