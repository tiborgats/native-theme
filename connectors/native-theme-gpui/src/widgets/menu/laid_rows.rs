//! A menu's separator and rows laid in a popup that is no menu: a date
//! field's rows of dates (`calendar.popup_date_actions`, kde-more.md K859,
//! K978).

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    MouseButton, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, rems,
};
use gpui_base::LayoutDirection;

use super::{KIT_ROW_GAP, MenuItem, RowParts, Skin, keys, row_state, separator};
use crate::widgets::ThemeSource;

/// The label of a row and what choosing it does.
pub(in crate::widgets) struct LaidRow {
    pub(in crate::widgets) label: SharedString,
    pub(in crate::widgets) choose: Rc<dyn Fn(&mut Window, &mut App)>,
}

/// What a row keeps between frames, by its place among all the rows there
/// may be, so that one that is absent moves no other's.
struct Kept<const N: usize> {
    focus: [FocusHandle; N],
    /// The row under the pointer.
    over: Option<usize>,
    /// The row pressed.
    pressed: Option<usize>,
}

/// A menu's separator and below it those of `rows` that there are, drawn as
/// a menu's without icons, checks or shortcuts and as wide as what holds
/// them. One row alone is highlighted: the one under the pointer, else the
/// one with the focus, which Tab gives it and a press does not. A click on a
/// row, or Enter on the one with the focus, chooses it.
pub(in crate::widgets) fn laid_rows<const N: usize>(
    id: &ElementId,
    rows: [Option<LaidRow>; N],
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let kept = window.use_keyed_state((id.clone(), "rows"), cx, |_, cx| Kept::<N> {
        focus: std::array::from_fn(|_| cx.focus_handle()),
        over: None,
        pressed: None,
    });
    let skin = Skin::of(cx);
    let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r.clone());
    let rtl = LayoutDirection::global(cx).is_rtl();
    let rem = window.rem_size();
    let (focus, over, pressed) = {
        let kept = kept.read(cx);
        (kept.focus.clone(), kept.over, kept.pressed)
    };
    let there = |ix: &usize| rows.get(*ix).is_some_and(Option::is_some);
    let lit = over
        .filter(there)
        .or_else(|| focus.iter().position(|focus| focus.is_focused(window)));
    let line = separator(skin.look(), window, cx);
    let mut drawn = Vec::with_capacity(N);
    for (ix, (row, focus)) in rows.into_iter().zip(focus).enumerate() {
        let Some(LaidRow { label, choose }) = row else {
            continue;
        };
        let item = MenuItem::new(label.clone());
        let highlighted = lit == Some(ix);
        let parts = RowParts {
            ix,
            depth: 0,
            item: &item,
            label: label.clone(),
            marked: None,
            submenu: false,
            state: row_state(highlighted, highlighted && pressed == Some(ix), false),
            shortcut: None,
            icons: false,
            checks: false,
            shortcuts: false,
            rtl,
            rem,
            report: None,
        };
        let look = match (&skin, &theme) {
            (Skin::Theme(look), Some(r)) => parts.themed(look, r, cx),
            _ => parts.kit(cx),
        };
        let (hovered, down, up) = (kept.clone(), kept.clone(), kept.clone());
        let (clicked, by_key) = (kept.clone(), choose.clone());
        drawn.push(
            div()
                .id(("native-laid-row", ix))
                .debug_selector(move || format!("native-laid-row-{ix}"))
                .role(Role::MenuItem)
                .aria_label(label)
                .track_focus(&focus.tab_stop(true))
                .key_context(keys::LINK)
                .on_hover(move |on, _, cx| {
                    let on = *on;
                    hovered.update(cx, |kept, cx| {
                        if on {
                            kept.over = Some(ix);
                        } else if kept.over == Some(ix) {
                            kept.over = None;
                        }
                        cx.notify();
                    });
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.prevent_default();
                    down.update(cx, |kept, cx| {
                        kept.pressed = Some(ix);
                        cx.notify();
                    });
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    up.update(cx, |kept, cx| {
                        if kept.pressed.take().is_some() {
                            cx.notify();
                        }
                    });
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        return;
                    }
                    clicked.update(cx, |kept, cx| {
                        (kept.over, kept.pressed) = (None, None);
                        cx.notify();
                    });
                    choose(window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let stroke = &event.keystroke;
                    if stroke.key == "enter" && !stroke.modifiers.modified() {
                        cx.stop_propagation();
                        by_key(window, cx);
                    }
                })
                .child(look)
                .into_any_element(),
        );
    }
    div()
        .flex()
        .flex_col()
        .when(skin.look().is_none_or(|look| look.spaced), |rows| {
            rows.gap(rems(KIT_ROW_GAP))
        })
        .child(line)
        .children(drawn)
}
