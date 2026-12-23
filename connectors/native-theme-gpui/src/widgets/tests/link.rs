//! The theme-drawn link (3334): its text and underline in each state, the
//! address it opens by a click and by Enter, and its ring after a key.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Modifiers, MouseButton};

use super::scene_read::scene_underlines;
use super::*;

const ADDRESS: &str = "https://example.com/settings";

/// A link to [`ADDRESS`] reading "Settings", in a box `link-box` as wide as
/// the column; `disabled` as given; an activation counted in `activated`.
fn link_window<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    disabled: bool,
    activated: Rc<RefCell<usize>>,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let activated = activated.clone();
            div()
                .debug_selector(|| "link-box".into())
                .child(
                    Link::new("link")
                        .href(ADDRESS)
                        .disabled(disabled)
                        .on_click(move |_, _, _| *activated.borrow_mut() += 1)
                        .child("Settings"),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    cx
}

/// The underlines the last frame painted with a thickness, as their colours.
fn underline_colours(cx: &mut VisualTestContext) -> Vec<gpui::Hsla> {
    cx.update(|window, _| {
        scene_underlines(window)
            .into_iter()
            .filter(|u| u.thickness > gpui::ScaledPixels(0.0))
            .map(|u| u.color)
            .collect()
    })
}

/// Under kde-breeze, light and dark, the link's underline is
/// `link.label(state)`'s colour at rest, hovered and pressed, and a
/// disabled link, whose decoration is none, draws none.
#[gpui::test]
fn a_link_letters_each_state(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let look = LinkLook::of(&r);
        assert!(look.is_ok(), "kde-breeze's link maps: {look:?}");
        let Ok(look) = look else { return };
        assert!(f32::from(look.rest.underline) > 0.0, "underlined at rest");
        assert_eq!(look.disabled.underline, px(0.), "no line when disabled");
        let cx = link_window(cx, &r, false, Rc::default());
        let link = bounds(cx, "link-box");
        let far = point(link.right() + px(100.), link.bottom() + px(100.));
        cx.simulate_mouse_move(far, None, Modifiers::default());
        redraw(cx);
        assert_eq!(underline_colours(cx), [look.rest.color], "at rest");
        cx.simulate_mouse_move(centre(link), None, Modifiers::default());
        redraw(cx);
        assert_eq!(underline_colours(cx), [look.hovered.color], "hovered");
        cx.simulate_mouse_down(centre(link), MouseButton::Left, Modifiers::default());
        redraw(cx);
        assert_eq!(underline_colours(cx), [look.pressed.color], "pressed");
        cx.simulate_mouse_up(centre(link), MouseButton::Left, Modifiers::default());
        let cx = link_window(cx, &r, true, Rc::default());
        assert_eq!(underline_colours(cx), [], "disabled");
    }
}

/// A click and Enter on the focused link both open its address and run its
/// action; a disabled link does neither.
#[gpui::test]
fn a_link_opens_its_address_by_click_and_by_enter(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let activated = Rc::new(RefCell::new(0));
    let cx = link_window(cx, &r, false, activated.clone());
    let link = bounds(cx, "link-box");
    cx.simulate_click(centre(link), Modifiers::default());
    assert_eq!(cx.opened_url().as_deref(), Some(ADDRESS), "by a click");
    assert_eq!(*activated.borrow(), 1, "the action ran at the click");

    let activated = Rc::new(RefCell::new(0));
    let cx = link_window(cx, &r, false, activated.clone());
    focus_next(cx);
    redraw(cx);
    activate_key(cx, "enter");
    assert_eq!(*activated.borrow(), 1, "the action ran at Enter");
    assert_eq!(cx.opened_url().as_deref(), Some(ADDRESS), "by Enter");

    let activated = Rc::new(RefCell::new(0));
    let cx = link_window(cx, &r, true, activated.clone());
    let link = bounds(cx, "link-box");
    cx.simulate_click(centre(link), Modifiers::default());
    assert_eq!(*activated.borrow(), 0, "a disabled link runs nothing");
}

/// Under kde-breeze, whose ring shows for a focus that followed a key: the
/// focused link draws the ring where a key came before the focus, and none
/// where the focus came by a click. The ring reads the focus gpui-base's
/// `Link` keeps, so this fails the day it keys that state otherwise.
#[gpui::test]
fn a_link_draws_the_ring_after_tab(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = link_window(cx, &r, false, Rc::default());
    assert!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
        "no ring at first"
    );
    cx.simulate_keystrokes("shift");
    focus_next(cx);
    redraw(cx);
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR);
    let link = bounds(cx, "link-box");
    assert!(
        ring.is_some_and(|ring| ring.contains(&centre(link))),
        "the ring round the link: {ring:?}"
    );

    let cx = link_window(cx, &r, false, Rc::default());
    let link = bounds(cx, "link-box");
    cx.simulate_click(centre(link), Modifiers::default());
    redraw(cx);
    let focused = cx.update(|window, cx| window.focused(cx).is_some());
    assert!(focused, "the click focused the link");
    assert!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
        "no ring for a click's focus"
    );
}
