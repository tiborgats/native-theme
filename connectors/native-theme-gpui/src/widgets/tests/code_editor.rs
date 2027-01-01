//! The editor's search panel (0.8.3 spec, the gpui part, G12, 2990 and
//! *Open* 5): ours opens in place of gpui-component's and searches through
//! the same session.

use gpui::Focusable as _;
use gpui_component::input::{Editor, EditorState};
use native_theme::{ButtonQuery, ButtonVariant};

use super::overlay::{fill_on, settle, shown};
use super::*;
use crate::widgets::{CodeEditor, SearchWords};

const PANEL: &str = "native-search-panel";
const TEXT: &str = "foo Foo food\nbar foo";

/// Ctrl+F and Ctrl+H, as the platform writes them.
#[cfg(target_os = "macos")]
const KEYS: [&str; 2] = ["cmd-f", "cmd-shift-f"];
#[cfg(not(target_os = "macos"))]
const KEYS: [&str; 2] = ["ctrl-f", "ctrl-h"];

/// gpui-component's key of the regular expression in its own panel.
#[cfg(target_os = "macos")]
const REGEX: &str = "cmd-alt-r";
#[cfg(not(target_os = "macos"))]
const REGEX: &str = "alt-r";

/// A window 800 wide with a focused editor of [`TEXT`], 300 high with its
/// panel.
fn window(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
    searchable: bool,
) -> (&mut VisualTestContext, Entity<EditorState>) {
    worded(cx, theme, searchable, SearchWords::default())
}

/// [`window`], the panel's words `words`.
fn worded(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
    searchable: bool,
    words: SearchWords,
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
                .child(
                    CodeEditor::new(&state, Editor::new(&state))
                        .height(px(300.))
                        .words(words.clone()),
                )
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

/// The toggle and its key take the query as a regular expression and back,
/// the toggle a checked flat button while it is one. Without the toggle the
/// query stays a text, which finds nothing; without the binding of ours the
/// key does nothing, gpui-component's being its own panel's.
#[gpui::test]
fn the_query_is_a_regular_expression_by_the_toggle_and_its_key(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let flat = || ButtonQuery::from(ButtonVariant::Flat);
    let checked = crate::fill_color(&r.button.body(flat().state(WidgetState::CHECKED)));
    assert!(checked.is_some(), "kde-breeze fills a checked flat button");
    let (cx, state) = window(cx, breeze(), true);
    keys(cx, KEYS[0]);
    cx.simulate_input("f.o");
    settle(cx);
    assert_eq!(count(cx, &state), "0/0", "as a text");
    keys(cx, REGEX);
    assert_eq!(count(cx, &state), "1/4", "by the key");
    let toggle = bounds(cx, "search-regex");
    let frame = super::button::inside_margin(toggle, &r.button.body(flat()));
    assert_eq!(fill_on(cx, frame), checked, "the toggle is on");
    keys(cx, REGEX);
    assert_eq!(count(cx, &state), "0/0", "by the key again");
    assert_ne!(fill_on(cx, frame), checked, "the toggle is off");
    click(cx, "search-regex");
    assert_eq!(count(cx, &state), "1/4", "by the toggle");
}

/// The replacing text takes what a group of the expression found.
#[gpui::test]
fn a_regular_expressions_group_is_put_in_the_replacing_text(cx: &mut TestAppContext) {
    let (cx, state) = window(cx, breeze(), true);
    keys(cx, KEYS[1]);
    cx.simulate_input("b(a)r");
    keys(cx, REGEX);
    keys(cx, "tab");
    cx.simulate_input("$1$1");
    settle(cx);
    click(cx, "search-replace-all");
    state.read_with(cx, |state, _| {
        assert_eq!(state.value(), "foo Foo food\naa foo");
    });
}

/// An expression not yet whole finds nothing: the panel says so in place of
/// the count, and the field's line is `danger` until the expression is whole
/// or is taken as a text. Without it the panel counts 0/0 in a field lined
/// as ever, as for a query that is found nowhere. The word is read by its
/// width, more than the count's least (64 px).
#[gpui::test]
fn an_invalid_regular_expression_is_told_from_one_found_nowhere(cx: &mut TestAppContext) {
    use gpui_component::ActiveTheme as _;
    let words = SearchWords {
        invalid: "An invalid regular expression".into(),
        ..SearchWords::default()
    };
    let (cx, state) = worded(cx, breeze(), true, words);
    let danger = cx.update(|_, cx| cx.theme().danger);
    let told = |cx: &mut VisualTestContext| {
        let field = bounds(cx, "search-find");
        let worded = bounds(cx, "search-count").size.width > px(64.);
        (super::fades::lined(cx, field, danger), worded)
    };
    keys(cx, KEYS[0]);
    cx.simulate_input("nowhere");
    settle(cx);
    assert_eq!(told(cx), (false, false), "found nowhere");
    cx.dispatch_action(gpui_base::input::SelectAll);
    cx.simulate_input("(fo");
    settle(cx);
    assert_eq!(told(cx), (false, false), "as a text");
    keys(cx, REGEX);
    assert_eq!(told(cx), (true, true), "an expression not yet whole");
    assert_eq!(count(cx, &state), "0/0");
    cx.simulate_input(")");
    settle(cx);
    assert_eq!(told(cx), (false, false), "whole");
    assert_eq!(count(cx, &state), "1/4");
    keys(cx, "backspace");
    assert_eq!(told(cx), (true, true), "not whole again");
    keys(cx, REGEX);
    assert_eq!(told(cx), (false, false), "as a text again");
}

/// The line of an invalid field keeps the width of each side the theme's
/// part draws, and a part without a line has gpui-component's 1 px all
/// round; recoloured alone, that field would show nothing.
#[test]
fn an_invalid_fields_line_keeps_the_parts_widths() {
    use native_theme::{Color, Paint, PartStated, PartStyle, Stroke, StrokeAlign, StrokeSide};
    let danger = gpui::hsla(0., 1., 0.5, 1.);
    let drawn = |stroke: Stroke| {
        let mut part = PartStyle::default();
        part.stroke = stroke;
        part.stated |= PartStated::STROKE;
        crate::widgets::stroke_sides_of(&crate::widgets::frame::lined_in(part, danger), "field")
    };
    let black = Color::new(0., 0., 0., 1.);
    let line = |width: f32| Some((danger, width));
    assert_eq!(
        drawn(Stroke::uniform(2., black)),
        Ok([line(2.); 4]),
        "one line"
    );
    let bottom = StrokeSide {
        width: 2.,
        paint: Paint::solid(black),
    };
    let none = StrokeSide::default;
    assert_eq!(
        drawn(Stroke::sides(
            none(),
            none(),
            bottom,
            none(),
            StrokeAlign::Inside
        )),
        Ok([None, None, line(2.), None]),
        "a line below"
    );
    assert_eq!(drawn(Stroke::None), Ok([line(1.); 4]), "no line");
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
