//! A disabled text field that keeps the window's focus, its painted glyphs
//! read from gpui-fast's scene.

use gpui::Hsla;
use gpui_component::input::{Input, InputState};

use super::*;
use crate::widgets::TextField;

/// What the glyphs of a disabled field are painted in while it keeps the
/// focus and all of its text is selected, `masked` or not.
fn selected_inks(cx: &mut TestAppContext, masked: bool) -> Vec<Hsla> {
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let off = Rc::new(Cell::new(false));
    let (kept, disabled) = (held.clone(), off.clone());
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                InputState::new(window, cx)
                    .masked(masked)
                    .default_value("secret")
            });
            *kept.borrow_mut() = Some(state.clone());
            TextField::input(&state, Input::new(&state))
                .disabled(disabled.get())
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone().expect("the field was built");
    cx.update(|window, cx| {
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        off.set(true);
        window.refresh();
    });
    redraw(cx);
    redraw(cx);
    cx.update(|window, cx| {
        let focused = state.read(cx).has_selection_focus(window, cx);
        assert!(focused, "precondition: the disabled field keeps the focus");
        scene_read::scene_glyphs(window)
            .into_iter()
            .map(|(_, colour)| colour)
            .collect()
    })
}

/// A disabled field that keeps the focus is filled as selected (gpui-base),
/// and its text is the selected text's colour, a password's bullets as the
/// letters of a plain field. Without it the bullets keep the disabled
/// text's colour on the selection's fill.
#[gpui::test]
fn a_disabled_passwords_bullets_are_lettered_as_selected(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let text = crate::text_color_of(&r.input.text(WidgetState::DISABLED));
    let plain = selected_inks(&mut app, false);
    let ink = plain.first().copied();
    assert!(ink.is_some(), "the letters are painted");
    assert_ne!(ink.map(rgba8), text.map(rgba8), "precondition");
    let masked = selected_inks(&mut app, true);
    assert!(!masked.is_empty(), "the bullets are painted");
    for bullet in masked {
        assert_eq!(Some(rgba8(bullet)), ink.map(rgba8));
    }
}
