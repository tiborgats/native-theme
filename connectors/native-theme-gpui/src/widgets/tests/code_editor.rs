//! The editor's search panel (0.8.3 spec, the gpui part, G12, 2990 and
//! *Open* 5): ours opens in place of gpui-component's and searches through
//! the same session.

use gpui::Focusable as _;
use gpui_component::input::{Editor, EditorState};
use native_theme::{ButtonQuery, ButtonVariant};

use super::overlay::{fill_on, settle, shown};
use super::*;
use crate::widgets::CodeEditor;

const PANEL: &str = "native-search-panel";
const TEXT: &str = "foo Foo food\nbar foo";

/// Ctrl+F and Ctrl+H, as the platform writes them.
#[cfg(target_os = "macos")]
const KEYS: [&str; 2] = ["cmd-f", "cmd-shift-f"];
#[cfg(not(target_os = "macos"))]
const KEYS: [&str; 2] = ["ctrl-f", "ctrl-h"];

/// A window 800 wide with a focused editor of [`TEXT`], 300 high with its
/// panel.
fn window(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
    searchable: bool,
) -> (&mut VisualTestContext, Entity<EditorState>) {
    let held: Rc<RefCell<Option<Entity<EditorState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        theme,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("code", cx, |window, cx| {
                EditorState::new(window, cx)
                    .default_value(TEXT)
                    .searchable(searchable)
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(800.))
                .debug_selector(|| "whole".into())
                // Escape is bound round it, as in a dialog.
                .key_context("Dialog")
                .on_action(|_: &gpui_base::actions::Cancel, _, _| {})
                .child(CodeEditor::new(&state, Editor::new(&state)).height(px(300.)))
                .into_any_element()
        }),
    );
    let Some(state) = held.borrow().clone() else {
        panic!("the editor was not built");
    };
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    settle(cx);
    (cx, state)
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

/// The matches and the current one, as the panel counts them.
fn count(cx: &VisualTestContext, state: &Entity<EditorState>) -> String {
    state.read_with(cx, |state, _| state.search_session().matcher.label())
}

fn breeze() -> Option<(Preset, ThemeContext)> {
    Some((Preset::KdeBreeze, ThemeContext::light()))
}

/// Escape on a button of the panel closes it, not the dialog round it.
#[gpui::test]
fn escape_on_a_button_closes_the_panel(cx: &mut TestAppContext) {
    let (cx, _) = window(cx, breeze(), true);
    keys(cx, KEYS[1]);
    cx.simulate_input("foo");
    settle(cx);
    let field = cx.update(|window, cx| window.focused(cx));
    cx.simulate_keystrokes("tab");
    settle(cx);
    let other = cx.update(|window, cx| window.focused(cx));
    assert!(
        other.is_some() && other != field,
        "Tab goes to the other field"
    );
    focus_next(cx);
    let button = cx.update(|window, cx| window.focused(cx));
    assert!(button != other && button != field, "a button has the focus");
    assert!(shown(cx, PANEL));
    keys(cx, "escape");
    assert!(!shown(cx, PANEL));
}

/// The key opens our panel and never gpui-component's; what is typed is
/// searched, Enter and Shift+Enter step, and Escape closes and gives the
/// editor the focus back.
#[gpui::test]
fn the_search_key_opens_our_panel_and_not_components(cx: &mut TestAppContext) {
    let (cx, state) = window(cx, breeze(), true);
    assert!(!shown(cx, PANEL));
    keys(cx, KEYS[0]);
    assert!(shown(cx, PANEL));
    state.read_with(cx, |state, _| {
        assert!(!state.search_session().open, "component's panel is shut");
    });
    assert_eq!(
        bounds(cx, "whole").size.height,
        px(300.),
        "the panel takes its room from the editor"
    );

    cx.simulate_input("foo");
    settle(cx);
    assert_eq!(count(cx, &state), "1/4");
    keys(cx, "enter");
    assert_eq!(count(cx, &state), "2/4");
    keys(cx, "shift-enter");
    assert_eq!(count(cx, &state), "1/4");
    click(cx, "search-next");
    assert_eq!(count(cx, &state), "2/4");
    click(cx, "search-previous");
    assert_eq!(count(cx, &state), "1/4");

    keys(cx, KEYS[0]);
    keys(cx, "escape");
    assert!(!shown(cx, PANEL));
    state.read_with(cx, |state, _| {
        assert!(!state.search_session().is_active(), "no match is marked");
    });
    let focused = cx.update(|window, cx| state.focus_handle(cx).is_focused(window));
    assert!(focused, "the editor has the focus");
    state.read_with(cx, |state, _| assert_eq!(state.value(), TEXT));
}

/// The two options narrow the matches, each a checked flat button while it
/// is on, and no larger for it.
#[gpui::test]
fn the_options_are_checked_flat_buttons(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let checked = crate::fill_color(
        &r.button
            .body(ButtonQuery::from(ButtonVariant::Flat).state(WidgetState::CHECKED)),
    );
    assert!(checked.is_some(), "kde-breeze fills a checked flat button");
    let (cx, state) = window(cx, breeze(), true);
    keys(cx, KEYS[0]);
    cx.simulate_input("foo");
    settle(cx);
    let flat = r.button.body(ButtonQuery::from(ButtonVariant::Flat));
    for (name, after) in [("search-case", "1/3"), ("search-whole-word", "1/2")] {
        let rest = bounds(cx, name);
        let frame = super::button::inside_margin(rest, &flat);
        assert_ne!(fill_on(cx, frame), checked, "{name} is off");
        click(cx, name);
        cx.simulate_mouse_move(point(px(790.), px(290.)), None, Modifiers::default());
        settle(cx);
        assert_eq!(count(cx, &state), after, "{name}");
        assert_eq!(bounds(cx, name), rest, "{name}");
        assert_eq!(fill_on(cx, frame), checked, "{name} is on");
    }
    click(cx, "search-case");
    click(cx, "search-whole-word");
    assert_eq!(count(cx, &state), "1/4");
}

/// The replacing row: Tab goes between the fields, one match and then all
/// are replaced.
#[gpui::test]
fn the_replacing_row_replaces_one_and_all(cx: &mut TestAppContext) {
    let (cx, state) = window(cx, breeze(), true);
    keys(cx, KEYS[1]);
    assert!(shown(cx, "search-replace"));
    cx.simulate_input("foo");
    keys(cx, "tab");
    cx.simulate_input("x");
    settle(cx);
    click(cx, "search-replace");
    state.read_with(cx, |state, _| {
        assert_eq!(state.value(), "x Foo food\nbar foo")
    });
    click(cx, "search-replace-all");
    state.read_with(cx, |state, _| assert_eq!(state.value(), "x x xd\nbar x"));

    click(cx, "search-replace-mode");
    assert!(!shown(cx, "search-replace"), "the toggle hides the row");
    keys(cx, KEYS[1]);
    assert!(shown(cx, "search-replace"), "the key shows it again");
    click(cx, "search-close");
    assert!(!shown(cx, PANEL));
}

/// `EditorState::open_search` opens ours too, on the selected text.
#[gpui::test]
fn the_application_opens_our_panel_on_the_selected_text(cx: &mut TestAppContext) {
    let (cx, state) = window(cx, breeze(), true);
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.set_value("bar", window, cx);
            state.select_all(window, cx);
            state.open_search(false, cx);
        });
    });
    settle(cx);
    assert!(shown(cx, PANEL));
    state.read_with(cx, |state, _| {
        assert!(!state.search_session().open, "component's panel is shut");
        assert_eq!(state.search_session().query, "bar");
    });
    assert_eq!(count(cx, &state), "1/1");
}

/// An editor that is not searchable opens no panel, and one without a theme
/// opens gpui-component's.
#[gpui::test]
fn no_panel_where_not_searchable_and_components_without_a_theme(cx: &mut TestAppContext) {
    let (shut, state) = window(cx, breeze(), false);
    keys(shut, KEYS[0]);
    assert!(!shown(shut, PANEL));
    state.read_with(shut, |state, _| {
        assert!(!state.search_session().is_active());
    });
}

#[gpui::test]
fn without_a_theme_the_panel_is_components(cx: &mut TestAppContext) {
    let (cx, state) = window(cx, None, true);
    keys(cx, KEYS[0]);
    assert!(!shown(cx, PANEL));
    state.read_with(cx, |state, _| assert!(state.search_session().open));
}
