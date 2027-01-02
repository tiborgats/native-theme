//! What gives a toolbar's button the focus (`toolbar.button_focus`).

use native_theme::ToolbarButtonFocus;

use super::button::{key_down, key_up};
use super::*;
use crate::widgets::Button;

const TOOL: &str = "tool";

/// A window under kde-breeze whose theme states `by`, with a toolbar's
/// button; how often it was pressed.
fn tool(
    cx: &mut TestAppContext,
    by: Option<ToolbarButtonFocus>,
) -> (&mut VisualTestContext, Rc<Cell<usize>>) {
    let clicks = Rc::new(Cell::new(0));
    let heard = clicks.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.toolbar.button_focus = by,
        Box::new(move |_, _| {
            let heard = heard.clone();
            Button::new(TOOL)
                .toolbar()
                .label("Open")
                .on_click(move |_, _, _| heard.set(heard.get() + 1))
                .into_any_element()
        }),
    );
    redraw(cx);
    (cx, clicks)
}

/// Whether anything in the window has the focus.
fn focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.focused(cx).is_some())
}

/// A press with the left or the right button gives a tool button the focus
/// only under `TabAndClick`, and where the theme states nothing, as gpui
/// does; the left one acts in every case. Without the reader a press gives
/// it under `Tab` too.
#[gpui::test]
fn a_press_gives_a_tool_button_the_focus_where_the_theme_says(cx: &mut TestAppContext) {
    for (by, takes) in [
        (Some(ToolbarButtonFocus::Never), false),
        (Some(ToolbarButtonFocus::Tab), false),
        (Some(ToolbarButtonFocus::TabAndClick), true),
        (None, true),
    ] {
        let (cx, clicks) = tool(cx, by);
        let at = centre(bounds(cx, TOOL));
        for button in [gpui::MouseButton::Right, gpui::MouseButton::Left] {
            cx.update(|window, cx| window.blur(cx));
            redraw(cx);
            cx.simulate_mouse_down(at, button, Modifiers::default());
            cx.simulate_mouse_up(at, button, Modifiers::default());
            redraw(cx);
            assert_eq!(focused(cx), takes, "{by:?} {button:?}");
        }
        assert_eq!(clicks.get(), 1, "{by:?}: the press acts");
    }
}

/// The Tab key reaches a tool button but under `Never`, and Space and Enter
/// then press it.
#[gpui::test]
fn the_tab_key_reaches_a_tool_button_where_the_theme_says(cx: &mut TestAppContext) {
    for (by, takes) in [
        (Some(ToolbarButtonFocus::Never), false),
        (Some(ToolbarButtonFocus::Tab), true),
        (Some(ToolbarButtonFocus::TabAndClick), true),
        (None, true),
    ] {
        let (cx, clicks) = tool(cx, by);
        cx.update(|window, cx| window.focus_next(cx));
        redraw(cx);
        assert_eq!(focused(cx), takes, "{by:?}");
        for (key, presses) in [("space", 1), ("enter", 2)] {
            key_down(cx, key, false);
            key_up(cx, key);
            redraw(cx);
            let want = if takes { presses } else { 0 };
            assert_eq!(clicks.get(), want, "{by:?}: {key}");
        }
    }
}
