//! A tooltip drawn as the theme states it (0.8.3 spec, the gpui part, G1):
//! `tooltip.panel` in a [`PartFrame`] with `tooltip.text` in it.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    StyleRefinement, Styled as _, Window, div,
};
use gpui_component::StyledExt as _;
use native_theme::ResolvedTheme;

use super::{PartFrame, ThemeSource};
use crate::Mapped;
use crate::toolkit::geometry;

/// `tooltip.panel` in a [`PartFrame`], its shadows, fill, line and corners
/// as the theme states them, with `tooltip.text` in it: a view for gpui's
/// `.tooltip()`, which gives it its own timing, as gpui-component's
/// `Tooltip` has none of its own (`tooltip.rs`, `Tooltip`).
///
/// Its padding is the panel's stated sides, its text the text's font and
/// colour, and the text wraps at the panel's outer width less its padding
/// and line (`geometry::tooltip_content`). It keeps gpui-component's
/// margin round the panel (`.m_3()`, `tooltip.rs`, `Render for
/// Tooltip`), which keeps it off the pointer. Without a native theme, or
/// where the theme states what it cannot draw, it renders gpui-component's
/// `Tooltip`.
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    /// A tooltip saying `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }

    /// The tooltip as the view gpui's `.tooltip()` takes.
    pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }
}

/// The panel and the text's refinement of a theme `r`.
fn look(r: &ResolvedTheme) -> Mapped<(PartFrame, StyleRefinement)> {
    let panel = &r.tooltip.panel;
    let frame = PartFrame::new(panel, "tooltip.panel")?;
    let text = geometry::coloured_text(
        geometry::padding(StyleRefinement::default(), crate::padding_of(panel)),
        &crate::font(&r.tooltip.text, "tooltip.text")?,
        crate::line_height(r),
    );
    Ok((frame, text))
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.text.clone();
        let theme = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok((look(r)?, crate::geometry::tooltip_content(r)?))));
        match theme {
            Some(((frame, refinement), content)) => {
                let label = div().child(text).refine_style(&content);
                div()
                    .child(frame.m_3().refine_style(&refinement).child(label))
                    .into_any_element()
            }
            None => cx
                .new(|_| gpui_component::tooltip::Tooltip::new(text))
                .into_any_element(),
        }
    }
}
