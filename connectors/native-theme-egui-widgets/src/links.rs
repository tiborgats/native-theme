//! **Tier W**: egui's `Link` and `Hyperlink` in the theme's `link` colours, and
//! [`text_link`], a link inside a text that is no Tab stop.
//!
//! The text takes `link.label`'s colour for the link's state, each where the theme states
//! it: disabled in a disabled `Ui`; else, by the link's interaction in the previous pass,
//! pressed or hovered; else visited for a visited [`hyperlink`], else at rest. The scope's
//! `hyperlink_color` is set to the same colour, so egui's own hover underline matches it. The
//! text is underlined at rest where `link.label(NONE)`'s stated decoration is an underline,
//! and its background is `link.container(NONE)`'s fill, `link.container(HOVER)`'s while
//! hovered where a rule for `HOVER` states it. A text of one line stands on the row of pixels
//! `link.label`'s `centre_baseline` gives.
//!
//! What stays egui's: `Link` underlines itself on hover or focus whatever the resting
//! underline states, a bare [`link`] carries no URL, so it has no visited colour, and a link
//! wrapped over several rows answers on its first row only.
//!
//! With no atlas installed, [`link`] and [`hyperlink`] render egui's own widget unchanged, and
//! [`text_link`] egui's `Link` as it draws itself, sensing clicks alone.

use std::collections::BTreeSet;
use std::sync::Arc;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    DecorationKind, ResolvedTheme as NtResolvedTheme, TextStated, WidgetState,
};
use native_theme_egui::{NativeThemeUiExt as _, Note, Role, RoleVariant, ThemeAtlas};

use crate::{fade, reads, text};

/// The passes after a [`text_link`]'s click within which the focus is given back: the click's
/// release pass may hold more pointer events, so the one after it too.
const BACK_PASSES: u64 = 2;

/// The URLs a [`hyperlink`] of this `Context` was clicked for: its visited set, kept in
/// `Context` data for the life of the `Context`. Shared, so a read clones the `Arc` and not the
/// set (`IdTypeMap::get_temp` clones the value it finds, `egui/src/util/id_type_map.rs:448-450`);
/// a click copies it only while a read still holds it.
#[derive(Clone, Default)]
struct Visited(Arc<BTreeSet<String>>);

fn visited_key() -> egui::Id {
    egui::Id::unique("native-theme-egui-widgets::visited")
}

/// What a link reads of a theme, every colour read in one place, so the crate's colour-leaf
/// coverage test sees the widget's reads. Each is `None` where the theme states none: the
/// text keeps egui's own colour there, the background none, the hovered one the rest's, and the
/// underline egui's own (spec §10, rule 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `link.label(NONE)`'s colour: the text at rest.
    pub(crate) text_color: Option<egui::Color32>,
    pub(crate) background_color: Option<egui::Color32>,
    /// The hovered background's whole fill: the theme's stated fill as it is.
    pub(crate) hover_background: Option<egui::Color32>,
    pub(crate) hover_text_color: Option<egui::Color32>,
    pub(crate) active_text_color: Option<egui::Color32>,
    pub(crate) visited_text_color: Option<egui::Color32>,
    pub(crate) disabled_text_color: Option<egui::Color32>,
    pub(crate) underline_enabled: Option<bool>,
}

impl Look {
    /// The look of a link of a 0.8.0 theme: `link.label`'s colour at `NONE`, `HOVER`, `PRESSED`, `VISITED` and `DISABLED`,
    /// `link.container(NONE)`'s fill, the hovered fill `link.container(HOVER)`'s where a
    /// rule for `HOVER` states it (spec §2, `from_state`), and the underline at rest, whether
    /// `link.label(NONE)`'s stated decoration is an underline.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self::noted(r, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at each fill's home the
    /// theme states as layers that are all gradients, read as unstated ([`reads::fill`]).
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Self {
        let l = &r.link;
        let label = |s: WidgetState| reads::text_color_of(&l.label(s));
        let rest = l.label(WidgetState::NONE);
        let hover = l.container(WidgetState::HOVER);
        Self {
            text_color: reads::text_color_of(&rest),
            background_color: reads::fill(
                &l.container(WidgetState::NONE),
                "link.container(NONE).fill",
                unmapped,
            ),
            hover_background: reads::ruled_fill(
                &hover,
                &hover,
                "link.container(HOVER).fill",
                unmapped,
            ),
            hover_text_color: label(WidgetState::HOVER),
            active_text_color: label(WidgetState::PRESSED),
            visited_text_color: label(WidgetState::VISITED),
            disabled_text_color: label(WidgetState::DISABLED),
            underline_enabled: rest
                .stated
                .contains(TextStated::DECORATION)
                .then_some(rest.decoration.kind == DecorationKind::Underline),
        }
    }

    /// The text's colour in a state: disabled, pressed, hovered, visited or at rest, each
    /// where the theme states it.
    fn text(
        &self,
        enabled: bool,
        pressed: bool,
        hovered: bool,
        visited: bool,
    ) -> Option<egui::Color32> {
        if !enabled {
            self.disabled_text_color
        } else if pressed {
            self.active_text_color
        } else if hovered {
            self.hover_text_color
        } else if visited {
            self.visited_text_color
        } else {
            self.text_color
        }
    }
}

/// `ui`'s link look, from the installed atlas in the scheme egui is drawing, for the window
/// whose pass runs; `None` without one.
fn link_theme(ui: &egui::Ui) -> Option<Look> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx())?;
    atlas.resolved(ui.ctx()).map(Look::of)
}

/// egui's `Link` in `link.*`'s colours. `ui` is read for the atlas and the scheme only.
pub fn link<'a>(ui: &egui::Ui, text: impl Into<egui::WidgetText>) -> impl egui::Widget + 'a {
    let theme = link_theme(ui);
    let text = text.into();
    move |ui: &mut egui::Ui| match theme {
        Some(l) => themed(ui, &l, text, Kind::Link).0,
        None => ui.add(egui::Link::new(text)),
    }
}

/// A link inside a text, as Kirigami's link in a `Text`: egui's `Link` in `link.*`'s colours
/// that senses clicks alone, so it is no Tab stop and no key reaches it, where [`link`] and
/// [`hyperlink`] are Tab stops, as Kirigami's `UrlButton` (kde-more.md K989, K990). What its
/// click does is the application's
/// ([`egui::Response::clicked`](native_theme_egui::egui::Response::clicked)); in a
/// [`crate::dialog::Dialog`] whose theme states `dialog.interaction` `KirigamiDialog` the focus
/// is then on the accept button of [`crate::dialog::buttons`]; in one whose theme states
/// `QDialog` it stays where it was, where egui takes it from the focused widget at a click
/// elsewhere (`SurrenderFocusOn`): the focus goes there in the pass after the click, and not
/// later. Elsewhere egui's own: the focus let go. `ui` is read for the atlas and the scheme
/// only.
pub fn text_link<'a>(ui: &egui::Ui, text: impl Into<egui::WidgetText>) -> impl egui::Widget + 'a {
    let theme = link_theme(ui);
    let text = text.into();
    move |ui: &mut egui::Ui| {
        let key = ui
            .next_auto_id()
            .with("native_theme_egui_widgets::links::focus");
        let (held_key, back_key) = (key.with("held"), key.with("back"));
        let ctx = ui.ctx().clone();
        let pointer = ui.input(|i| i.pointer.any_released() || i.pointer.any_pressed());
        let pass = ctx.cumulative_pass_nr();
        if !pointer
            && let Some((at, back)) = ctx
                .data_mut(|d| d.remove_temp::<Option<(u64, egui::Id)>>(back_key))
                .flatten()
            // given back in the passes right after the click alone, never later
            && at.saturating_add(BACK_PASSES) >= pass
        {
            ctx.memory_mut(|m| m.request_focus(back));
        }
        let response = match theme {
            Some(l) => themed(ui, &l, text, Kind::InText).0,
            None => ui.add(in_text(text)),
        };
        if response.clicked() {
            // the focus where it was in a dialog of Qt Widgets' rules alone
            let held = crate::dialog::in_qdialog(ui)
                .then(|| {
                    ctx.data(|d| d.get_temp::<Option<egui::Id>>(held_key))
                        .flatten()
                })
                .flatten();
            if let Some(back) = crate::dialog::accept_after_link(ui).or(held) {
                ctx.data_mut(|d| d.insert_temp(back_key, Some((pass, back))));
            }
        } else if !pointer {
            let focused = ctx.memory(egui::Memory::focused);
            ctx.data_mut(|d| d.insert_temp(held_key, focused));
        }
        response
    }
}

/// egui's `Link` sensing clicks alone, so no Tab stop: a `Label` in the `hyperlink_color` with
/// no text selection, underlined while hovered, the pointing hand over it, as `Link` draws itself
/// (egui-0.38.0 `src/widgets/hyperlink.rs`, `Link::ui`, whose `Sense::click()` is focusable).
fn in_text(words: egui::WidgetText) -> impl egui::Widget {
    move |ui: &mut egui::Ui| {
        let label = egui::Label::new(words)
            .selectable(false)
            .sense(egui::Sense::CLICK);
        let (pos, galley, response) = label.layout_in_ui(ui);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), galley.text())
        });
        if ui.is_rect_visible(response.rect) {
            let color = ui.visuals().hyperlink_color;
            let underline = if response.hovered() {
                egui::Stroke::new(ui.style().interact(&response).fg_stroke.width, color)
            } else {
                egui::Stroke::NONE
            };
            let line = egui::epaint::TextShape::new(pos, galley, color).with_underline(underline);
            ui.painter().add(line);
            if response.hovered() {
                ui.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        response
    }
}

/// Which of the links [`themed`] adds.
#[derive(Clone, Copy, Debug)]
enum Kind<'u> {
    /// egui's `Link`.
    Link,
    /// egui's `Hyperlink` to the URL.
    To(&'u str),
    /// A link inside a text ([`in_text`]).
    InText,
}

/// egui's `Hyperlink` in `link.*`'s colours, with `link.label(VISITED)`'s at rest once this
/// `Context` has seen it clicked, and its AccessKit node marked visited then. `ui` is read for
/// the atlas and the scheme only.
pub fn hyperlink<'a>(
    ui: &egui::Ui,
    text: impl Into<egui::WidgetText>,
    url: impl ToString,
) -> impl egui::Widget + 'a {
    let theme = link_theme(ui);
    let text = text.into();
    let url = url.to_string();
    move |ui: &mut egui::Ui| match theme {
        Some(l) => {
            let (response, visited) = themed(ui, &l, text, Kind::To(&url));
            if response.clicked() && !visited {
                ui.ctx().data_mut(|d| {
                    Arc::make_mut(&mut d.get_temp_mut_or_default::<Visited>(visited_key()).0)
                        .insert(url);
                });
                ui.ctx().request_repaint();
            }
            response
        }
        None => ui.add(egui::Hyperlink::from_label_and_url(text, url)),
    }
}

/// Add the link of `kind` in the link scope with its colours; whether its URL, where it has one,
/// was visited.
fn themed(
    ui: &mut egui::Ui,
    l: &Look,
    words: egui::WidgetText,
    kind: Kind<'_>,
) -> (egui::Response, bool) {
    let url = match kind {
        Kind::To(url) => Some(url),
        Kind::Link | Kind::InText => None,
    };
    let faded = fade::outer_fade(ui);
    // laid in a wrapping row by the width it takes, as the crate's other scopes
    crate::scope::in_row(ui, crate::scope::Room::Row, |ui| {
        let shown = ui.native_scope(Role::Link, RoleVariant::Normal, |ui| {
            let visited = url.is_some_and(|url| {
                ui.ctx().data(|d| {
                    d.get_temp::<Visited>(visited_key())
                        .is_some_and(|v| v.0.contains(url))
                })
            });
            // The interaction of the previous pass, as `Checkbox` reads it
            // (`egui/src/widgets/checkbox.rs:72-73`): `Hyperlink` adds its `Link` first, and a
            // link inside a text its `Label`, so the link's id is the next one every way.
            let previous = ui.ctx().read_response(ui.next_auto_id());
            let hovered = previous.as_ref().is_some_and(egui::Response::hovered);
            let pressed = previous
                .as_ref()
                .is_some_and(egui::Response::is_pointer_button_down_on);
            let enabled = ui.is_enabled();
            let atlas = ThemeAtlas::from_ctx(ui.ctx());
            let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
            let label = r.map(|r| r.link.label(WidgetState::NONE));
            let mut words = text::lined(ui, words, label.as_ref());
            if let Some(colour) = l.text(enabled, pressed, hovered, visited) {
                ui.visuals_mut().hyperlink_color = colour;
                words = words.color(colour);
            }
            let hover = l.hover_background.filter(|_| hovered && enabled);
            let background = hover.or(l.background_color);
            if let Some(background) = background {
                words = words.background_color(background);
            }
            if l.underline_enabled == Some(true) {
                words = words.underline();
            }
            if text::line_gap(label.as_ref()).is_some() {
                // egui's `Label` lines a text of several lines up as its `Ui` does, a galley as laid
                let font = egui::FontSelection::Default;
                let job = words.into_layout_job(ui.style(), font.clone(), ui.text_valign());
                let mut job = Arc::unwrap_or_clone(job);
                job.halign = ui.layout().horizontal_placement();
                words = text::several(ui, job.into(), label.as_ref(), None, font);
            }
            let first = text::next_shape(ui);
            let response = text::settled(ui, label.as_ref(), |ui| match kind {
                Kind::To(url) => ui.add(egui::Hyperlink::from_label_and_url(words, url)),
                Kind::Link => ui.add(egui::Link::new(words)),
                Kind::InText => ui.add(in_text(words)),
            });
            if let Some(r) = r.filter(|_| faded.is_some() && matches!(kind, Kind::InText)) {
                let own = fade::own_disabled_label(WidgetState::DISABLED, |q| r.link.label(q));
                fade::settle(ui, first, faded, [own.map(fade::own)]);
            }
            if visited {
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_visited();
                });
            }
            (response, visited)
        });
        let width = shown.response.rect.width();
        (shown.inner, width)
    })
}
