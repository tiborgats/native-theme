//! A tooltip drawn as the theme states it (0.8.3 spec, the gpui part, G1):
//! `tooltip.panel` in a [`PartFrame`] with `tooltip.text` in it.

mod host;

use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_component::StyledExt as _;
use native_theme::ResolvedTheme;

use super::frame::{Fade, Motion, padding_inside};
use super::{PartFrame, ThemeSource, shadows};
use crate::Mapped;
use crate::toolkit::geometry;

pub use host::hosted_tooltip;
pub(crate) use host::{Tips, undescribed};

/// `tooltip.panel` in a [`PartFrame`], its shadows, fill, line and corners
/// as the theme states them, with `tooltip.text` in it: a view for gpui's
/// `.tooltip()`, which gives it its own timing, as gpui-component's
/// `Tooltip` has none of its own (`tooltip.rs`, `Tooltip`).
/// [`hosted_tooltip`] shows it at the theme's times.
///
/// Its padding is the panel's stated sides, gpui-component's where one is
/// unstated, inside the panel's line, its text the text's font and colour,
/// and the text wraps at the panel's outer width less its padding and line
/// (`geometry::tooltip_content`). It keeps gpui-component's margin round the
/// panel (`.m_3()`, `tooltip.rs`, `Render for Tooltip`), which keeps it off
/// the pointer. Without a native theme, or where the theme states what it
/// cannot draw, it renders gpui-component's `Tooltip`.
pub struct Tooltip {
    text: SharedString,
    /// How it comes and goes, where the window's host shows it.
    fade: Option<Fade>,
    /// On its way out, over `tooltip.exit_transition`.
    leaves: bool,
    /// Vanished: nothing is drawn of it any more.
    gone: bool,
}

impl Tooltip {
    /// A tooltip saying `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            fade: None,
            leaves: false,
            gone: false,
        }
    }

    /// One that fades in over `tooltip.panel`'s `transition`, or that stands
    /// `whole` at once.
    fn appearing(text: SharedString, whole: bool) -> Self {
        let fade = if whole {
            Fade::whole()
        } else {
            Fade::default()
        };
        Self {
            fade: Some(fade),
            ..Self::new(text)
        }
    }

    /// Sends it on its way out.
    fn vanish(&mut self, cx: &mut Context<Self>) {
        self.leaves = true;
        cx.notify();
    }

    /// The tooltip as the view gpui's `.tooltip()` takes.
    pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }
}

/// The room round the text where the theme states none, top, right, bottom,
/// left, in rems: gpui-component's `py_0p5` and `px_2` (`tooltip.rs`,
/// `Render for Tooltip`).
const PADDING: [f32; 4] = [0.125, 0.5, 0.125, 0.5];

/// The panel, the text's refinement and the gap between its lines of a
/// theme `r`.
fn look(r: &ResolvedTheme) -> Mapped<(PartFrame, StyleRefinement, Option<Pixels>)> {
    let panel = &r.tooltip.panel;
    let frame = PartFrame::new(panel, "tooltip.panel")?.casting(panel, shadows::tooltip(r));
    // The rem `apply` installs.
    let rem = r.typography.body.size_px;
    let room = padding_inside(panel, PADDING.map(|side| side * rem), "tooltip.panel");
    // A theme may state the font without its colour; the colour is the body's.
    let stated = r.typography.over_body(Some(&r.tooltip.text));
    let text = geometry::coloured_text(
        geometry::padding(StyleRefinement::default(), room.map(Some)),
        &crate::font(&stated, "tooltip.text")?,
        crate::line_height(r),
    );
    Ok((frame, text, super::paragraph::line_gap(&r.tooltip.text)))
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let leaves = self.leaves;
        let theme = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok((look(r)?, crate::geometry::tooltip_content(r)?))));
        let share = match &mut self.fade {
            Some(fade) => {
                // gpui-component's tooltip, which cannot be drawn in part,
                // comes and goes at once.
                let motion = ThemeSource::of(cx).filter(|_| theme.is_some()).and_then(
                    |ThemeSource::Next(r)| {
                        Motion::drawn(if leaves {
                            r.tooltip.exit_transition
                        } else {
                            r.tooltip.panel.transition
                        })
                    },
                );
                let Some(share) = fade.sample(leaves, motion, window, cx) else {
                    self.gone = true;
                    return div().into_any_element();
                };
                Some(share)
            }
            None => None,
        };
        let text = self.text.clone();
        let tip = div().id("tooltip").when(!leaves, |tip| {
            tip.role(Role::Tooltip).aria_label(text.clone())
        });
        match theme {
            Some(((frame, refinement, gap), content)) => {
                let frame = match share {
                    Some(share) => frame.shown_by(share),
                    None => frame,
                };
                let label = div()
                    .debug_selector(|| "native-tooltip-text".into())
                    .child(super::paragraph::paragraph(text, gap))
                    .refine_style(&content);
                let panel = div()
                    .m_3()
                    .debug_selector(move || {
                        if leaves {
                            "native-tooltip-vanishing".into()
                        } else {
                            "native-tooltip".into()
                        }
                    })
                    .child(frame.refine_style(&refinement).child(label));
                tip.child(panel).into_any_element()
            }
            None => tip
                .child(cx.new(|_| gpui_component::tooltip::Tooltip::new(text)))
                .into_any_element(),
        }
    }
}
