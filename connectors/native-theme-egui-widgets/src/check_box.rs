//! [`CheckBox`]: egui's check box with the theme's check mark and half-checked mark.

use native_theme_egui::egui;
use native_theme_egui::egui::widget_style::{CheckboxStyle, StyleArgs};
use native_theme_egui::native_theme::{IconStated, MarkShape, ResolvedTheme, WidgetState};
use native_theme_egui::{Role, ThemeAtlas};

use crate::parts::Parts;
use crate::{keys, marks, reads, scope};

/// A check box: egui's own in the `Role::Checkbox` scope, its mark the theme's.
///
/// **Tier W**, overlaid (the 0.8.3 spec, E12). egui's `Checkbox` in the `Role::Checkbox` scope
/// (`Selected` while checked, `Disabled` or `SelectedDisabled` while disabled), its mixed state
/// laid over the unchecked box as the connector's [`mixed_checkbox`] lays it. Where the theme
/// states the mark for the state shown, `marks.check` while checked or `marks.mixed` while
/// mixed, egui's own mark is made transparent and the theme's painted over the box
/// ([`marks::shape`]), in a square of `checkbox.checkmark`'s size centred on the box (the box's
/// own size where unstated), in the pen and the colour egui would have drawn its own mark in
/// (`check_stroke`, which the connector writes from `checkbox.checkmark`'s colour and stroke
/// width). The label keeps its colour (`Visuals::override_text_color`, where nothing set it,
/// the colour egui letters it in). Layout, interaction and accessibility (`Role::CheckBox`)
/// remain egui's. A disabled check box is faded as one widget over [`Self::backdrop`].
///
/// Without a mark of the theme's for the state shown, or one this version does not draw, it is
/// egui's own; with no atlas installed, plain `egui::Checkbox`.
///
/// [`mixed_checkbox`]: native_theme_egui::mixed_checkbox
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct CheckBox<'a> {
    checked: &'a mut bool,
    atoms: egui::Atoms<'a>,
    indeterminate: bool,
    enabled: bool,
    backdrop: Option<egui::Color32>,
}

impl<'a> CheckBox<'a> {
    /// A check box of `checked`, labelled `atoms`, as `egui::Checkbox::new`.
    pub fn new(checked: &'a mut bool, atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            checked,
            atoms: atoms.into_atoms(),
            indeterminate: false,
            enabled: true,
            backdrop: None,
        }
    }

    /// Show the box half checked, whatever `checked` holds, as
    /// `egui::Checkbox::indeterminate`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// `false` shows the disabled check box faded by `checkbox.disabled_opacity` as one widget
    /// over [`Self::backdrop`], and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour beneath the check box, used when fading a disabled control as one widget;
    /// defaults to `colors.window.background`.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// The mark the theme `r` states for a box `indeterminate` or not, where [`marks::shape`] draws
/// it: `marks.mixed` while half checked, else `marks.check`, drawn while checked; `None` where
/// the theme states none or one this version does not know.
fn mark_of(r: &ResolvedTheme, indeterminate: bool) -> Option<&MarkShape> {
    let mark = if indeterminate {
        r.marks.mixed.as_ref()
    } else {
        r.marks.check.as_ref()
    };
    mark.filter(|m| marks::known(m))
}

impl egui::Widget for CheckBox<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let CheckBox {
            checked,
            atoms,
            indeterminate,
            enabled,
            backdrop,
        } = self;
        let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
            return ui.add_enabled(
                enabled,
                egui::Checkbox::new(checked, atoms).indeterminate(indeterminate),
            );
        };
        let Some(r) = atlas.resolved(ui.ctx()) else {
            return scope::open_faded(ui, Role::Checkbox, *checked, enabled, None, |ui| {
                ui.add(egui::Checkbox::new(checked, atoms).indeterminate(indeterminate))
            });
        };
        let ground = backdrop.or(reads::window_background(r));
        let selected = *checked && !indeterminate;
        let over = |ui: &mut egui::Ui, _disabled: bool| {
            if indeterminate {
                let scheme = ui.ctx().theme();
                let _ = native_theme_egui::mixed_checkbox(r, scheme, ui.visuals_mut());
            }
        };
        let mark = mark_of(r, indeterminate);
        let size = r.checkbox.checkmark(WidgetState::NONE);
        let size = size
            .stated
            .contains(IconStated::SIZE)
            .then_some(size.size)
            .and_then(scope::length);
        scope::open_faded_with(ui, Role::Checkbox, selected, enabled, ground, over, |ui| {
            let id = ui.next_auto_id();
            keys::add(ui, id, |ui, press| {
                let last = ui.ctx().read_response(id);
                let mut held = WidgetState::PRESSED;
                if indeterminate {
                    held |= WidgetState::INDETERMINATE;
                } else if *checked {
                    held |= WidgetState::CHECKED;
                }
                keys::lay(&mut ui.visuals_mut().widgets, last.as_ref(), press, |v| {
                    pressed_alone(v, &r.checkbox.indicator(held))
                });
                add_box(ui, id, (checked, atoms, indeterminate), mark, size)
            })
        })
    }
}

/// `pressed`, egui's pressed entry, with the fill and the line the theme states for the box
/// pressed without the pointer over it (`part`), where it states them.
fn pressed_alone(
    mut pressed: egui::style::WidgetVisuals,
    part: &native_theme_egui::native_theme::PartStyle,
) -> egui::style::WidgetVisuals {
    if let Some(fill) = reads::fill_of(part, "checkbox.indicator(PRESSED).fill")
        .ok()
        .flatten()
    {
        pressed.bg_fill = fill;
        pressed.weak_bg_fill = fill;
    }
    if let Some(width) = reads::stroke_width_of(part) {
        pressed.bg_stroke.width = width;
    }
    if let Some(colour) = reads::stroke_color_of(part) {
        pressed.bg_stroke.color = colour;
    }
    pressed
}

/// egui's check box of `checked`, labelled `atoms`, half checked where `indeterminate`, added
/// to `ui` as widget `id` with the theme's `mark` drawn over it in a square of `size` (the box's
/// where unstated), and its parts recorded.
fn add_box(
    ui: &mut egui::Ui,
    id: egui::Id,
    (checked, atoms, indeterminate): (&mut bool, egui::Atoms<'_>, bool),
    mark: Option<&MarkShape>,
    size: Option<f32>,
) -> egui::Response {
    // The style egui draws this pass's box from (`egui/src/widgets/checkbox.rs`): of the
    // state its last response left (`Ui::widget_style`).
    let state = ui
        .ctx()
        .read_response(id)
        .map(|r| r.widget_state())
        .unwrap_or_default();
    let style = ui.ctx().get_widget_style::<CheckboxStyle>(&StyleArgs {
        classes: &egui::class::Classes::default(),
        state,
        stack: ui.stack(),
        style: ui.style(),
        ctx: ui.ctx(),
    });
    // egui's own mark is hidden wherever the theme's would stand, also on the box a click
    // in this pass empties or fills (egui paints the value after the click)
    if mark.is_some() {
        let visuals = ui.visuals_mut();
        if visuals.override_text_color.is_none() {
            visuals.override_text_color = Some(style.atom_layout.text_style.color);
        }
        let w = &mut visuals.widgets;
        for entry in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            entry.fg_stroke.color = egui::Color32::TRANSPARENT;
        }
    }
    let response = ui.add(egui::Checkbox::new(&mut *checked, atoms).indeterminate(indeterminate));
    // where egui placed the box: its icon atom first in the row, inside the layout's
    // frame, the box centred on it (`egui/src/widgets/checkbox.rs`, `big_icon_rect`);
    // the row's contents a block aligned in that frame by the style's `align2`, else the
    // layout's, as wide as they are where they fit, the whole width where they wrap
    // (`egui/src/atomics/container_atom.rs`, `SizedContainerAtom::paint_at`)
    let margin = style.atom_layout.frame.total_margin();
    let inner = egui::Rect::from_min_max(
        egui::pos2(
            response.rect.min.x + margin.left,
            response.rect.min.y + margin.top,
        ),
        egui::pos2(
            response.rect.max.x - margin.right,
            response.rect.max.y - margin.bottom,
        ),
    );
    let align = style
        .atom_layout
        .align2
        .unwrap_or_else(|| ui.layout().align2());
    let block = match response.intrinsic_size() {
        Some(size) => {
            let [x, y] = [size.x - margin.sum().x, size.y - margin.sum().y];
            egui::vec2(x.min(inner.width()), y.min(inner.height()))
        }
        None => inner.size(),
    };
    let contents = align.align_size_within_rect(block, inner);
    let box_rect = egui::Rect::from_center_size(
        egui::pos2(
            contents.left() + 0.5 * style.checkbox_size,
            contents.center().y,
        ),
        egui::Vec2::splat(style.checkbox_size),
    );
    let mut parts = Parts::default();
    parts.push("indicator", box_rect);
    let shown = *checked || indeterminate;
    if let Some(mark) = mark.filter(|_| shown) {
        let square = egui::Rect::from_center_size(
            box_rect.center(),
            egui::Vec2::splat(size.unwrap_or(style.checkbox_size)),
        );
        if let Some(shape) = marks::shape(ui.ctx(), square, mark, 0.0, style.check_stroke) {
            ui.painter().add(shape);
        }
        parts.push("mark", square);
    } else if shown {
        parts.push(
            "mark",
            egui::Rect::from_center_size(box_rect.center(), egui::Vec2::splat(style.check_size)),
        );
    }
    let label_left = box_rect.right() + style.atom_layout.gap;
    parts.push(
        "label",
        egui::Rect::from_x_y_ranges(label_left..=contents.right(), inner.y_range()),
    );
    parts.store(ui.ctx(), response.id);
    response
}
