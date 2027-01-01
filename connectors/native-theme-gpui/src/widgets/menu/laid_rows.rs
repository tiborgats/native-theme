//! A menu's separator and rows laid in a popup that is no menu: a date
//! field's rows of dates (`calendar.popup_date_actions`, kde-more.md K859,
//! K978).

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    MouseButton, ParentElement as _, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, rems,
};
use gpui_base::{ElementExt as _, LayoutDirection};

use super::{KIT_ROW_GAP, MenuItem, RowParts, Skin, keys, row_state, separator};
use crate::widgets::ThemeSource;
use crate::widgets::scroll_bar::reveal_focused;

type Choose = Rc<dyn Fn(&mut Window, &mut App)>;

/// The label of a row and what choosing it does.
pub(in crate::widgets) struct LaidRow {
    pub(in crate::widgets) label: SharedString,
    pub(in crate::widgets) choose: Choose,
}

/// What a row keeps between frames, by its place among all the rows there
/// may be, so that one that is absent moves no other's.
struct Kept<const N: usize> {
    focus: [FocusHandle; N],
    /// The row that had the focus as the rows were last drawn.
    at: Option<usize>,
    /// The row the pointer moved on last, until it leaves it or the focus
    /// comes to a row.
    over: Option<usize>,
    /// The row pressed.
    pressed: Option<usize>,
}

/// A menu's separator and below it those of `rows` that there are, drawn as
/// a menu's without icons, checks or shortcuts and as wide as what holds
/// them. One row alone is highlighted: the one the pointer moved onto or the
/// one Tab gave the focus, whichever came last; a press gives none the focus.
/// A click on a row chooses it, and Enter, while one of them has the focus,
/// the highlighted one. Where `reveal` is an area the rows lie in, it
/// scrolls the row that has the focus into view.
pub(in crate::widgets) fn laid_rows<const N: usize>(
    id: &ElementId,
    rows: [Option<LaidRow>; N],
    reveal: Option<&ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let kept = window.use_keyed_state((id.clone(), "rows"), cx, |_, cx| Kept::<N> {
        focus: std::array::from_fn(|_| cx.focus_handle()),
        at: None,
        over: None,
        pressed: None,
    });
    let skin = Skin::of(cx);
    let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r.clone());
    let rtl = LayoutDirection::global(cx).is_rtl();
    let rem = window.rem_size();
    let (focus, at, over, pressed) = kept.update(cx, |kept, _| {
        let at = kept.focus.iter().position(|focus| focus.is_focused(window));
        if at.is_some() && at != kept.at {
            kept.over = None;
        }
        kept.at = at;
        (kept.focus.clone(), at, kept.over, kept.pressed)
    });
    let there = |ix: &usize| rows.get(*ix).is_some_and(Option::is_some);
    let lit = over.filter(there).or(at);
    let acts: Rc<[Option<Choose>]> = rows
        .iter()
        .map(|row| row.as_ref().map(|row| row.choose.clone()))
        .collect();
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
        let (moved, left, down, up) = (kept.clone(), kept.clone(), kept.clone(), kept.clone());
        let (clicked, keyed, acts) = (kept.clone(), kept.clone(), acts.clone());
        let reveal = reveal.map(|area| (area.clone(), focus.clone()));
        drawn.push(
            div()
                .id(("native-laid-row", ix))
                .debug_selector(move || format!("native-laid-row-{ix}"))
                .role(Role::MenuItem)
                .aria_label(label)
                .track_focus(&focus.tab_stop(true))
                .key_context(keys::LINK)
                .on_mouse_move(move |_, _, cx| {
                    moved.update(cx, |kept, cx| {
                        if kept.over != Some(ix) {
                            kept.over = Some(ix);
                            cx.notify();
                        }
                    });
                })
                .on_hover(move |on, _, cx| {
                    left.update(cx, |kept, cx| {
                        if !*on && kept.over == Some(ix) {
                            kept.over = None;
                            cx.notify();
                        }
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
                        let lit = keyed.read(cx).over.and_then(|over| acts.get(over)?.clone());
                        if let Some(choose) = lit.or_else(|| acts.get(ix)?.clone()) {
                            choose(window, cx);
                        }
                    }
                })
                .child(look)
                .when_some(reveal, |row, (area, focus)| {
                    row.on_prepaint(move |bounds, window, cx| {
                        reveal_focused(&area, &focus, bounds, window, cx);
                    })
                })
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
