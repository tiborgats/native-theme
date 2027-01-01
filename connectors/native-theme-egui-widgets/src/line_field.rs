//! [`LineField`]: a single line of text in the theme's field
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K957).

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui;
use native_theme_egui::native_theme::InputInteraction;

use crate::field::{self, Field};

/// The passes before a Tab's within which a [`LineField`] that held the focus is taken to hold
/// it still: egui lets the only focus stop's focus go in the Tab's pass and gives it back in the
/// next (`Focus::begin_pass`).
const HELD_PASSES: u64 = 2;

/// A field of one line of text.
///
/// **Tier W.** egui's `TextEdit` in `input.field`'s frame, its line fading as the field's
/// ([`connector::input_frame`](native_theme_egui::input_frame)), its text on the row the theme
/// lays a field's text on (`input.text`'s line and baseline, `input.text_box_height`), as the
/// [`spin_box::SpinBox`](crate::spin_box::SpinBox)'s field. Where the theme states
/// `input.interaction` `QLineEdit`, Tab or Shift+Tab into the field, the wrap round past either
/// end of the focus chain too, selects all its text, as KDE's `QLineEdit` does in a dialog
/// (kde-more.md K957; Shift+Tab and the wrap: K1157), so that what is typed then replaces it, and
/// Escape passes on and leaves the focus and the text in the field (K264); a Tab that lands on
/// the field already focused, its window's only focus stop, changes nothing, its caret and its
/// selection kept (K1163); a field that takes the focus another way (a click, the application)
/// keeps egui's caret. Where it states `input.caret_typing` `SolidUntilRelease`, the caret stays
/// shown while keys come and its blink starts again, shown, at each key's release, a modifier's
/// press leaving it alone (K806, K954, K955), as an egui `TextEdit`'s does in a
/// [`Role::Input`](native_theme_egui::Role::Input) scope of the connector. Where the theme states
/// `input.interaction` `GtkEntry` (gnome-rows.md GN-23) or `NsTextField`, Escape alone is answered
/// so (F2I-1.7), and under `NsTextField` Home and End leave the caret (F2I-1.1).
/// Where it states none, or `WinUiTextBox`, whose Escape no source reads (windows.md E67), egui's `TextEdit` keeps its own: the caret at the end of the
/// text, and Escape lets go of the focus. An egui `TextEdit` the application adds itself keeps
/// egui's own, as no plugin can tell a field of one line from a text area.
///
/// Unless [`Self::width`] is set, egui's `Spacing::text_edit_width`. With no atlas installed it
/// is egui's own `TextEdit::singleline`.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::line_field::LineField;
///
/// fn name(ui: &mut egui::Ui, name: &mut String) {
///     ui.add(LineField::new(name));
/// }
/// ```
pub struct LineField<'a> {
    text: &'a mut String,
    id: Option<egui::Id>,
    id_salt: Option<egui::IdSalt>,
    hint: Option<egui::WidgetText>,
    width: Option<f32>,
    enabled: bool,
}

impl<'a> LineField<'a> {
    /// A field of `text`.
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            id: None,
            id_salt: None,
            hint: None,
            width: None,
            enabled: true,
        }
    }

    /// The field's id, as egui's `TextEdit::id`; it goes before [`Self::id_salt`].
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// What the field's state is kept under, in place of an id by its place in the `Ui`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// What the empty field shows, as egui's `TextEdit::hint_text`.
    pub fn hint_text(mut self, hint: impl Into<egui::WidgetText>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// The width of the field with its frame.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// `false` shows the platform's disabled field and takes no input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl std::fmt::Debug for LineField<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LineField")
            .field("text", &self.text)
            .field("width", &self.width)
            .field("enabled", &self.enabled)
            .finish_non_exhaustive()
    }
}

impl egui::Widget for LineField<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
            let mut edit = egui::TextEdit::singleline(self.text);
            if let Some(id) = self.id {
                edit = edit.id(id);
            } else if let Some(salt) = self.id_salt {
                edit = edit.id_salt(salt);
            }
            if let Some(hint) = self.hint {
                edit = edit.hint_text(hint);
            }
            if let Some(width) = self.width {
                edit = edit.desired_width(width);
            }
            return ui.add_enabled(self.enabled, edit);
        };
        let qt = r.input.interaction == Some(InputInteraction::QLineEdit);
        let id = match (self.id, self.id_salt) {
            (Some(id), _) => id,
            (None, Some(salt)) => ui.make_persistent_id(salt),
            (None, None) => ui.next_auto_id().with("LineField"),
        };
        let field = Field {
            id,
            width: Some(self.width.unwrap_or(ui.spacing().text_edit_width)),
            enabled: self.enabled,
            trailing: 0.0,
            bare: None,
            least: None,
            corners: None,
            escape: field::keeps_escape(r),
        };
        let (response, _) = field.show_hinted(ui, self.text, &[], self.hint, |_, _, _| {});
        // egui gives a field the focus by Tab or Shift+Tab while it lays it, the wrap round
        // past either end too, and puts its caret at the end: the whole text selected from the
        // next pass on (K957; Shift+Tab and the wrap: K1157)
        let by_tab = matches!(
            response.focused_via(),
            Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
        );
        // a Tab move that lands on the field already focused, its window's only focus stop,
        // changes nothing (kde-more.md K1163): egui lets the focus go in
        // that pass and gives it back by Tab in the next, so the field held it two passes ago,
        // and its selection, which egui cuts to the cursor while the field is without the
        // focus, is given back as it was then
        let ctx = ui.ctx().clone();
        let held_key = id.with("native_theme_egui_widgets::line_field::held");
        let pass = ctx.cumulative_pass_nr();
        let held = ctx
            .data(|d| d.get_temp::<(u64, Option<egui::text::CCursorRange>)>(held_key))
            .filter(|(at, _)| at.saturating_add(HELD_PASSES) >= pass);
        if qt && response.gained_focus() && by_tab {
            match held {
                None => field::select_all(&ctx, id, self.text),
                Some((_, kept)) => {
                    let mut state =
                        egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                    state.cursor.set_char_range(kept);
                    state.store(&ctx, id);
                }
            }
            ctx.request_repaint();
        }
        if response.has_focus() {
            let range = egui::text_edit::TextEditState::load(&ctx, id)
                .and_then(|state| state.cursor.char_range());
            ctx.data_mut(|d| d.insert_temp(held_key, (pass, range)));
        } else if held.is_some_and(|(at, _)| at.saturating_add(1) == pass) {
            // the focus let go in this pass: held only where a Tab let it go
            let tabbed = ui.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: egui::Key::Tab,
                            pressed: true,
                            ..
                        }
                    )
                })
            });
            if !tabbed {
                ctx.data_mut(|d| d.remove::<(u64, Option<egui::text::CCursorRange>)>(held_key));
            }
        }
        response
    }
}
