//! An unselected `InputToken` chip refined with `geometry::input_token`
//! (design run 7, GD1): the tag's fill and line, not `Theme::muted`.

use gpui::Refineable as _;
use gpui_component::input::InputToken;

use super::scene_read::scene_quads;
use super::*;

/// A selected chip's letters are `colors.text_selection.foreground` where
/// the theme states another colour for its text: without the builder
/// gpui-component letters it in `Theme::foreground`, the same text on the
/// selection's fill as on the field's.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_selected_input_token_is_lettered_as_selected_text(base: &mut TestAppContext) {
    use gpui_component::Selectable as _;

    use super::scene_read::{PaintedGlyphs, scene_glyphs};

    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let selected = crate::hsla(r.colors.text_selection.foreground);
    let style = crate::geometry::input_token_selected(&r).expect("the chip maps");
    let cx = window_with_preset_resolved(
        &mut app,
        &r,
        Box::new(move |_, _| {
            let mut token = InputToken::label("token").selected(true);
            token.style().refine(&style);
            token.into_any_element()
        }),
    );
    redraw(cx);
    let (foreground, glyphs) = cx.update(|window, cx| {
        let own = gpui_component::Theme::global(cx).foreground;
        (own, scene_glyphs(window))
    });
    assert_ne!(rgba8(foreground), rgba8(selected), "precondition");
    assert!(!glyphs.is_empty(), "the letters are painted");
    for (_, colour) in glyphs {
        assert_eq!(rgba8(colour), rgba8(selected));
    }
}

/// Under kde-breeze, light and dark, an unselected chip refined with
/// `input_token` paints a quad of `tag.container(NONE)`'s fill edged in its
/// line, and no quad in the installed `muted`.
#[gpui::test]
fn an_input_token_is_painted_as_the_tag(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let chip = r.tag.container(WidgetState::NONE);
        let fill = crate::fill(&chip, "tag.container(NONE).fill");
        let edge = crate::stroke_color(&chip, "tag.container(NONE).stroke.color");
        assert!(
            fill.is_ok() && edge.is_ok(),
            "{:?}: kde-breeze states the tag's fill and line",
            ctx.scheme
        );
        let (Ok(fill), Ok(edge)) = (fill, edge) else {
            continue;
        };
        let style = crate::geometry::input_token(&r);
        assert!(style.is_ok(), "{:?}: the chip maps", ctx.scheme);
        let Ok(style) = style else {
            continue;
        };
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let mut token = InputToken::label("token");
                token.style().refine(&style);
                token.into_any_element()
            }),
        );
        redraw(cx);
        let (muted, quads) =
            cx.update(|window, cx| (gpui_component::Theme::global(cx).muted, scene_quads(window)));
        assert_ne!(
            muted, fill,
            "{:?}: no longer discriminates: the tag is filled in muted",
            ctx.scheme
        );
        // A core may record a box's fill and its edge as two quads of the
        // same bounds.
        let filled: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(fill))
            .map(|q| q.bounds)
            .collect();
        let edged: Vec<_> = quads
            .iter()
            .filter(|q| q.border_widths.top.0 > 0. && q.border_color == edge)
            .map(|q| q.bounds)
            .collect();
        assert!(
            filled.iter().any(|b| edged.contains(b)),
            "{:?}: no box filled {fill:?} and edged {edge:?}: filled {filled:?}, edged {edged:?}",
            ctx.scheme
        );
        assert!(
            quads.iter().all(|q| q.background.as_solid() != Some(muted)),
            "{:?}: a quad is filled in muted",
            ctx.scheme
        );
    }
}
