//! The body's weight and slant on a window's root (4130): `root_text`
//! gives them, and the connector's root plugin sets them on every `Root`.

use native_theme::{FontStyle, TextStated};

use super::*;

/// kde-breeze light with its body text at weight 600 and italic, both stated.
fn heavy_italic_body() -> native_theme::ResolvedTheme {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let body = &mut r.typography.body;
    body.weight = 600;
    body.style = FontStyle::Italic;
    body.stated |= TextStated::WEIGHT | TextStated::STYLE;
    r
}

#[test]
fn root_text_carries_the_body_weight_and_slant() -> crate::Mapped<()> {
    let style = crate::root_text(&heavy_italic_body())?;
    assert_eq!(style.text.font_weight, Some(gpui::FontWeight(600.)));
    assert_eq!(style.text.font_style, Some(gpui::FontStyle::Italic));
    let mut r = heavy_italic_body();
    r.typography.body.stated = TextStated::default();
    let none = crate::root_text(&r)?;
    assert_eq!(
        (none.text.font_weight, none.text.font_style),
        (None, None),
        "an unstated weight and slant stay the toolkit's"
    );
    Ok(())
}

/// The text style a child of the window's `Root` is laid in.
struct ReadsTextStyle(Rc<RefCell<Option<(gpui::FontWeight, gpui::FontStyle)>>>);

impl gpui::Render for ReadsTextStyle {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let seen = self.0.clone();
        div().size_full().child(
            gpui::canvas(
                move |_, window, _| {
                    let text = window.text_style();
                    *seen.borrow_mut() = Some((text.font_weight, text.font_style));
                },
                |_, _, _, _| {},
            )
            .size_full(),
        )
    }
}

/// A text under a `Root` that sets no weight or slant of its own is laid in
/// the body's, through the plugin `apply` registers.
#[gpui::test]
fn a_root_lays_its_texts_in_the_body_weight_and_slant(cx: &mut TestAppContext) {
    let r = heavy_italic_body();
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let seen = Rc::new(RefCell::new(None));
    let s = seen.clone();
    let handle = cx.add_window(move |window, cx| {
        let view = cx.new(|_| ReadsTextStyle(s));
        gpui_component::Root::new(view, window, cx)
    });
    let cx = &mut VisualTestContext::from_window(handle.into(), cx);
    redraw(cx);
    assert_eq!(
        *seen.borrow(),
        Some((gpui::FontWeight(600.), gpui::FontStyle::Italic))
    );
}
