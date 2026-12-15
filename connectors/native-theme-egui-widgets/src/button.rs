//! [`Button`]: egui's button in the theme's look of the state it is in, on or off.

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    ButtonQuery, IconStyle, PartStyle, ResolvedTheme as NtResolvedTheme, TextStyle, WidgetState,
};
use native_theme_egui::stroke_color_over;
use native_theme_egui::{Note, Role, ThemeAtlas};

use crate::{look, reads, scope};

/// Which button a [`Button`] is: which of the theme's parts it is drawn from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonKind {
    /// A push button: `button.body`, `.label` and `.icon`.
    #[default]
    Push,
    /// The default button of a dialog: the push button's parts asked with `DEFAULT`.
    Default,
    /// A primary button: the push button's parts in the `Primary` variant.
    Primary,
    /// A flat button: the push button's parts in the `Flat` variant, its frame hidden at rest
    /// while it is off.
    Flat,
    /// A tool bar's button: `toolbar.button`, `.button_label` and `.button_icon`, its frame
    /// hidden at rest while it is off, and out of the Tab order where the theme says
    /// (`toolbar.button_takes_focus`).
    Tool,
}

/// A button whose fill, outline, corners, label and icon colour are the theme's in the state it
/// is drawn in, whether it is on (selected) or not.
///
/// **Tier W.** egui's own `Button` in the role's scope (`Role::Button`, or `Role::Toolbar` for
/// [`ButtonKind::Tool`]; `Selected` while on, `Disabled` while disabled), prepared for the pass:
/// the state is read from the button's response of the previous pass, where egui reads it
/// (`Context::read_response`), and the theme's look at that state, with `CHECKED` while on and
/// `DEFAULT` for [`ButtonKind::Default`], is written into the scope's `widgets.inactive`,
/// `.hovered` and `.active`, and while on into its `selection`, which egui's selected button is
/// painted from. egui's default style paints a selected button in `selection.bg_fill` and
/// `selection.stroke` in every state, and picks one look for a press and a focus alike
/// (`Response::widget_state`); this button takes each state's own: a press `PRESSED`, a focus
/// that followed a key `FOCUS_VISIBLE`, any other focus `FOCUSED`
/// ([`native_theme_egui::focus_by_key`]). Each value the theme does not state keeps the
/// scope's own for that state. `Button::selected` is called where the application said the
/// button is on or off, so a screen reader hears it as a toggle; layout, interaction and the
/// rest of its accessibility are egui's.
///
/// A disabled button opens the role's `Disabled` scope and is faded by egui, the crate's default
/// (see *Disabled* in the crate's documentation).
///
/// With no atlas installed, it renders plain `egui::Button`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Button<'a> {
    atoms: egui::Atoms<'a>,
    kind: ButtonKind,
    selected: Option<bool>,
    enabled: bool,
    small: bool,
    min_size: egui::Vec2,
    image_tint_follows_icon_color: bool,
}

impl<'a> Button<'a> {
    /// A push button showing `atoms`: a text, an image, or both, as `egui::Button::new` takes
    /// them.
    pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            atoms: atoms.into_atoms(),
            kind: ButtonKind::Push,
            selected: None,
            enabled: true,
            small: false,
            min_size: egui::Vec2::ZERO,
            image_tint_follows_icon_color: false,
        }
    }

    /// Which button it is; [`ButtonKind::Push`] unless set.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Whether the button is on: drawn in the theme's look with `CHECKED`, and reported to
    /// assistive technology as a toggle in that state (`egui::Button::selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// `false` shows the disabled button and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// As high as the text, as `egui::Button::small`.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// The least size, as `egui::Button::min_size`.
    pub fn min_size(mut self, min_size: egui::Vec2) -> Self {
        self.min_size = min_size;
        self
    }

    /// Whether an image in the button takes the state's icon colour (`button.icon`, or
    /// `toolbar.button_icon`) as its tint, where the theme states one. Off by default, as egui's
    /// own `Button::image_tint_follows_text_color`: egui's tint multiplies, so switch it on only
    /// for an image of one colour loaded white (`icons::IconKey::tint(Color32::WHITE)` in the
    /// connector). An image with a tint of its own, not `Color32::WHITE`, keeps it.
    pub fn image_tint_follows_icon_color(mut self, follows: bool) -> Self {
        self.image_tint_follows_icon_color = follows;
        self
    }
}

/// `egui::Button` of `atoms` with the button's own settings: `selected` where given, the frame
/// hidden at rest for a flat or tool button that is not on, `small` and `min_size`.
fn egui_button<'a>(
    atoms: egui::Atoms<'a>,
    kind: ButtonKind,
    selected: Option<bool>,
    small: bool,
    min_size: egui::Vec2,
) -> egui::Button<'a> {
    let mut button = egui::Button::new(atoms).min_size(min_size);
    if small {
        button = button.small();
    }
    if let Some(selected) = selected {
        button = button.selected(selected);
    }
    if matches!(kind, ButtonKind::Flat | ButtonKind::Tool) && selected != Some(true) {
        button = button.frame_when_inactive(false);
    }
    button
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self {
            mut atoms,
            kind,
            selected,
            enabled,
            small,
            min_size,
            image_tint_follows_icon_color,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
            return ui.add_enabled(enabled, egui_button(atoms, kind, selected, small, min_size));
        };
        let on = selected == Some(true);
        let role = match kind {
            ButtonKind::Tool => Role::Toolbar,
            _ => Role::Button,
        };
        let skips_tab = kind == ButtonKind::Tool && r.toolbar.button_takes_focus == Some(false);
        scope::open_selected(ui, role, on, enabled, |ui| {
            // The id egui's `Button::atom_ui` styles the button by: the scope's next.
            let id = ui.next_auto_id();
            let mut state = look::pass_state(ui, id);
            if on {
                state |= WidgetState::CHECKED;
            }
            if kind == ButtonKind::Default {
                state |= WidgetState::DEFAULT;
            }
            let look = Look::of(r, kind, state, &mut Vec::new());
            look.lay(ui.visuals_mut(), state, on);
            if image_tint_follows_icon_color && let Some(icon) = look.icon {
                atoms.map_images(|image| {
                    if image.image_options().tint == egui::Color32::WHITE {
                        image.tint(icon)
                    } else {
                        image
                    }
                });
            }
            let mut button = egui_button(atoms, kind, selected, small, min_size);
            if skips_tab {
                button = button.sense(egui::Sense::CLICK);
            }
            ui.add(button)
        })
    }
}

/// The theme's look of a button at one state: each value where the theme states it.
#[derive(Debug)]
pub(crate) struct Look {
    body: PartStyle,
    fill: Option<egui::Color32>,
    stroke_color: Option<egui::Color32>,
    stroke_width: Option<f32>,
    corners: Option<f32>,
    label: Option<egui::Color32>,
    icon: Option<egui::Color32>,
}

impl Look {
    /// The parts a button of `kind` is drawn from at `state`.
    fn parts(
        r: &NtResolvedTheme,
        kind: ButtonKind,
        state: WidgetState,
    ) -> (PartStyle, TextStyle, IconStyle) {
        let b = &r.button;
        let of = |q: ButtonQuery| (b.body(q), b.label(q), b.icon(q));
        match kind {
            ButtonKind::Push | ButtonKind::Default => of(ButtonQuery::new(state)),
            ButtonKind::Primary => of(ButtonQuery::primary().state(state)),
            ButtonKind::Flat => of(ButtonQuery::flat().state(state)),
            ButtonKind::Tool => {
                let t = &r.toolbar;
                (t.button(state), t.button_label(state), t.button_icon(state))
            }
        }
    }

    /// The homes of a button's fill and corners, which a [`Note::Unmapped`] names, on or off.
    fn homes(kind: ButtonKind, on: bool) -> (&'static str, &'static str) {
        match (kind, on) {
            (ButtonKind::Push, false) => ("button.body(NONE).fill", "button.body(NONE).corners"),
            (ButtonKind::Push, true) => {
                ("button.body(CHECKED).fill", "button.body(CHECKED).corners")
            }
            (ButtonKind::Default, false) => {
                ("button.body(DEFAULT).fill", "button.body(DEFAULT).corners")
            }
            (ButtonKind::Default, true) => (
                "button.body(DEFAULT|CHECKED).fill",
                "button.body(DEFAULT|CHECKED).corners",
            ),
            (ButtonKind::Primary, false) => (
                "button.body(NONE; variant=Primary).fill",
                "button.body(NONE; variant=Primary).corners",
            ),
            (ButtonKind::Primary, true) => (
                "button.body(CHECKED; variant=Primary).fill",
                "button.body(CHECKED; variant=Primary).corners",
            ),
            (ButtonKind::Flat, false) => (
                "button.body(NONE; variant=Flat).fill",
                "button.body(NONE; variant=Flat).corners",
            ),
            (ButtonKind::Flat, true) => (
                "button.body(CHECKED; variant=Flat).fill",
                "button.body(CHECKED; variant=Flat).corners",
            ),
            (ButtonKind::Tool, false) => {
                ("toolbar.button(NONE).fill", "toolbar.button(NONE).corners")
            }
            (ButtonKind::Tool, true) => (
                "toolbar.button(CHECKED).fill",
                "toolbar.button(CHECKED).corners",
            ),
        }
    }

    /// The look of a button of `kind` at `state`, each fill or corners the theme states in a
    /// form egui cannot draw read as unstated and noted in `unmapped` ([`reads::fill`],
    /// [`reads::corners`]).
    pub(crate) fn of(
        r: &NtResolvedTheme,
        kind: ButtonKind,
        state: WidgetState,
        unmapped: &mut Vec<Note>,
    ) -> Self {
        let (body, label, icon) = Self::parts(r, kind, state);
        let (fill_home, corners_home) = Self::homes(kind, state.contains(WidgetState::CHECKED));
        Self {
            fill: reads::fill(&body, fill_home, unmapped),
            stroke_color: reads::stroke_color_of(&body),
            stroke_width: reads::stroke_width_of(&body),
            corners: reads::corners(&body, corners_home, unmapped),
            label: reads::text_color_of(&label),
            icon: reads::icon(&icon),
            body,
        }
    }

    /// Every kind of button, on and off, at rest: a [`Note::Unmapped`] in `unmapped` at each
    /// fill or corners the theme states in a form egui cannot draw.
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
        for kind in [
            ButtonKind::Push,
            ButtonKind::Default,
            ButtonKind::Primary,
            ButtonKind::Flat,
            ButtonKind::Tool,
        ] {
            let rest = match kind {
                ButtonKind::Default => WidgetState::DEFAULT,
                _ => WidgetState::NONE,
            };
            for state in [rest, rest | WidgetState::CHECKED] {
                let _ = Self::of(r, kind, state, unmapped);
            }
        }
    }

    /// Write this look into `visuals`: one look in `widgets.inactive`, `.hovered` and
    /// `.active`, so egui's own pick of a slot from its `widget_state` draws it, starting from
    /// the slot egui would draw `state` in (a press or a focus `active`, the pointer over it
    /// `hovered`, else `inactive`), each stated value over it; and where the button is `on`, the
    /// fill and the label's colour into `selection`, which egui paints a selected button's fill
    /// and label from. The outline is composited over the fill drawn, as the connector hands
    /// egui a translucent one ([`stroke_color_over`]).
    fn lay(&self, visuals: &mut egui::Visuals, state: WidgetState, on: bool) {
        let widgets = &visuals.widgets;
        let mut slot = if state
            .intersects(WidgetState::PRESSED | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)
        {
            widgets.active
        } else if state.contains(WidgetState::HOVER) {
            widgets.hovered
        } else {
            widgets.inactive
        };
        if let Some(fill) = self.fill {
            slot.weak_bg_fill = fill;
            slot.bg_fill = fill;
        }
        let drawn = match (on, self.fill) {
            (true, None) => visuals.selection.bg_fill,
            _ => slot.weak_bg_fill,
        };
        if let Some(color) = self.stroke_color {
            slot.bg_stroke.color = stroke_color_over(&self.body, color, Some(drawn));
        }
        if let Some(width) = self.stroke_width {
            slot.bg_stroke.width = width;
        }
        if let Some(radius) = self.corners {
            slot.corner_radius = to_corner_radius(slot.corner_radius, radius);
        }
        if let Some(label) = self.label {
            slot.fg_stroke.color = label;
        }
        visuals.widgets.inactive = slot;
        visuals.widgets.hovered = slot;
        visuals.widgets.active = slot;
        if on {
            if let Some(fill) = self.fill {
                visuals.selection.bg_fill = fill;
            }
            if let Some(label) = self.label {
                visuals.selection.stroke.color = label;
            }
        }
    }
}
