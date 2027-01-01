//! [`CheckBox`]: egui's check box with the theme's check mark and half-checked mark.

use native_theme_egui::egui;
use native_theme_egui::egui::widget_style::{CheckboxStyle, StyleArgs};
use native_theme_egui::native_theme::fonts::{MnemonicControlKind, MnemonicEffect};
use native_theme_egui::native_theme::{
    Direction, IconStated, MarkReveal, MarkShape, ResolvedTheme, WidgetState,
};
use native_theme_egui::{
    Motion, Role, ThemeAtlas, mixed_checkbox_state, needs_part_box, stroke_color_over,
};

use crate::contained::{self, Room};
use crate::fade::OwnParts;
use crate::indicator::{self, Indicator, Outline};
use crate::menu::mnemonic::{self, Keep, Marked};
use crate::parts::Parts;
use crate::{fade, focus_line, keys, layers, look, marks, reads, scope, text};

/// The home of the time a check mark is drawn along in.
pub(crate) const CHECK_REVEAL: &str = "checkbox.check_reveal_transition";

/// A check box: egui's own in the `Role::Checkbox` scope, its mark the theme's.
///
/// **Tier W**, overlaid (the 0.8.3 spec, E12). egui's `Checkbox` in the `Role::Checkbox` scope
/// (`Selected` while checked, `Disabled` or `SelectedDisabled` while disabled), its mixed state
/// laid over the unchecked box as the connector's [`mixed_checkbox`] lays it: the checked box
/// where the theme states nothing for a mixed one. Where the theme
/// states the mark for the state shown, `marks.check` while checked or `marks.mixed` while
/// mixed, egui's own mark is made transparent and the theme's painted over the box
/// ([`marks::shape`]), in a square of `checkbox.checkmark`'s size centred on the box (the box's
/// own size where unstated), in the pen and the colour egui would have drawn its own mark in
/// (`check_stroke`, which the connector writes from `checkbox.checkmark`'s colour and stroke
/// width). The label keeps its colour (`Visuals::override_text_color`, where nothing set it,
/// the colour egui letters it in). Layout, interaction and accessibility (`Role::CheckBox`)
/// remain egui's. A disabled check box is faded as one widget over [`Self::backdrop`], by
/// `checkbox.disabled_opacity`, and in a disabled `Ui` by that `Ui`'s fade where the theme gives
/// the disabled label no colour of its own.
///
/// Where the theme states how the box changes between its states (`checkbox.indicator`'s
/// transition or fades, `checked_fill_alpha`, `hover_line_over`), egui's box is made transparent
/// too and the box painted here, in the passes [`FlagFades::indicator_passes`] gives: the mark is
/// drawn along and fades in as the box is checked, the half-checked squares standing at the
/// change's end, where the theme states `checkbox.check_reveal` `DrawnAlong`, and is whole at
/// once elsewhere; an unchecked box has no mark while its fill leaves. Where the theme states
/// `checkbox.check_reveal_transition` beside that, the mark is drawn along by it, at its whole
/// opacity, whichever way the box changes, and the half-checked mark is there at once.
///
/// Where `checkbox.container` states a padding or a least size, the box and the label stand in
/// it, as high as the label's stated line and the padding at least, the box a whole number of
/// points below the top; else they are laid out by egui's `Checkbox`, which has no such room.
/// From right to left (`ThemeContext::direction`) the whole is mirrored, the box at the right of
/// its label, the mark unturned (kde-more.md K246).
///
/// Where `checkbox.container` states its focus as a line under the label
/// (`FocusKind::Underline`), the line is painted here, cut to the widget's rectangle, and comes
/// and goes by the fades the part states. Where it states a ring (`FocusKind::Ring`), the
/// connector's ring goes round the whole widget, in place of the box's (`checkbox.indicator`'s).
///
/// [`FlagFades::indicator_passes`]: native_theme_egui::FlagFades::indicator_passes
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
    /// The label written with Qt's `&` marks, where it opted in ([`CheckBox::mnemonic`]).
    marked: Option<Marked>,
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
            marked: None,
        }
    }

    /// A check box of `checked` labelled `label` written with Qt's mnemonics, as
    /// [`crate::menu::Item::mnemonic`] reads it: `&x` marks x, `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`, K599 to K602), shown with its marks stripped. Where
    /// the theme states a mode (`typography.mnemonic_underline`, kde-breeze), the marked character
    /// is underlined while the mode shows the line, one solid row in the label's colour at scale
    /// 1 and two at 2 (K627; Qt's band where the theme states `typography.mnemonic_line`
    /// `qt_band`, K667 to K669), the label then shaped in pieces split at its mark, keeping its
    /// start, its line and, left to right, its glyphs cut at its laid-out width rounded up where
    /// the mark kerns (K670, K709);
    /// and Alt with its letter, while every menu is closed, toggles it and gives it the focus
    /// (K617), or, where other controls, titles of the window's bar or shortcuts handed in
    /// (`menu::alt_shortcuts`) share the letter, gives it the focus alone on its turn, nothing
    /// toggled (K621, K622), by core's `fonts::mnemonic_in_window`. A disabled check box takes no
    /// letter and leaves every tie (K623), as one not laid does (K624). Where the theme states no
    /// mode, the marks are stripped alone, no line and no key.
    pub fn mnemonic(checked: &'a mut bool, label: impl Into<egui::RichText>) -> Self {
        let mut check_box = Self::new(checked, ());
        check_box.marked = Some(Marked::new(label));
        check_box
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
            mut atoms,
            indeterminate,
            enabled,
            backdrop,
            marked,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        if let Some(marked) = marked.as_ref().filter(|_| resolved.is_none()) {
            // its marks stripped where no theme gives it a line or a key
            atoms = egui::Atoms::new(marked.stripped(ui, egui::FontSelection::Default));
        }
        let Some(atlas) = atlas else {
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
        let own = own_parts(r, *checked, indeterminate);
        let over = |ui: &mut egui::Ui, disabled: bool| {
            if indeterminate {
                let scheme = ui.ctx().theme();
                let _ = native_theme_egui::mixed_checkbox(r, scheme, ui.visuals_mut());
                if disabled {
                    mixed_disabled(r, ui.visuals_mut());
                }
            }
        };
        let mark = mark_of(r, indeterminate);
        let size = r.checkbox.checkmark(WidgetState::NONE);
        let size = size
            .stated
            .contains(IconStated::SIZE)
            .then_some(size.size)
            .and_then(scope::length);
        // a check box of disabled colours in a disabled `Ui` fades as one disabled here does
        let alpha = r.checkbox.disabled_opacity.filter(|_| {
            let label = |q| r.checkbox.label(q);
            !ui.is_enabled() && fade::own_disabled_label(WidgetState::DISABLED, label).is_some()
        });
        let under = ground.map(|ground| (ground, own));
        fade::refaded(ui, alpha, |ui| {
            scope::open_faded_with(ui, Role::Checkbox, selected, enabled, under, over, |ui| {
                let id = ui.next_auto_id();
                keys::add(ui, id, keys::Enter::Passes, |ui, press| {
                    // Alt and its letter of this pass, before the box is laid: toggled and focused
                    // alone (K617), focused alone in a tie (K621)
                    let effect = marked.as_ref().and_then(|_| mnemonic::control_key(ui, id));
                    let toggled = effect == Some(MnemonicEffect::ToggleAndFocus) && ui.is_enabled();
                    if toggled {
                        *checked = !*checked;
                    }
                    if toggled || effect == Some(MnemonicEffect::Focus) {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    // the keypad's signs, on one of two states alone
                    let signed = if ui.is_enabled() && !indeterminate {
                        keys::sign(ui.ctx(), id, r).filter(|on| on != &*checked)
                    } else {
                        None
                    };
                    if let Some(on) = signed {
                        *checked = on;
                    }
                    let last = ui.ctx().read_response(id);
                    let mut held = WidgetState::PRESSED;
                    if indeterminate {
                        held |= mixed_checkbox_state(r);
                    } else if *checked {
                        held |= WidgetState::CHECKED;
                    }
                    keys::lay(&mut ui.visuals_mut().widgets, last.as_ref(), press, |v| {
                        pressed_alone(v, &r.checkbox.indicator(held))
                    });
                    let mut state = look::pass_state(ui, id);
                    if press.held {
                        state |= WidgetState::PRESSED;
                    }
                    let ground = (ground, own);
                    let painted = Painted { r, state, ground };
                    let mut response = add_box(
                        ui,
                        id,
                        (checked, atoms, indeterminate),
                        (mark, size),
                        (&painted, marked.as_ref()),
                    );
                    keys::focus_at_press(&response, r);
                    let let_go = keys::click_let_go(&mut response, r, false);
                    if let_go {
                        *checked = !*checked;
                        ui.ctx().request_repaint();
                    }
                    if toggled || let_go || signed.is_some() {
                        response.mark_changed();
                    }
                    if let Some(marked) = &marked {
                        let offered = (marked.mark(), response.enabled());
                        mnemonic::offer(ui, response.id, offered, MnemonicControlKind::CheckBox);
                    }
                    response
                })
            })
        })
    }
}

/// The parts of a disabled check box, `checked` or not, half checked where `indeterminate`, the
/// theme gives a colour of their own.
fn own_parts(r: &ResolvedTheme, checked: bool, indeterminate: bool) -> OwnParts {
    let c = &r.checkbox;
    let shown = match (indeterminate, checked) {
        (true, _) => mixed_checkbox_state(r),
        (false, true) => WidgetState::CHECKED,
        (false, false) => WidgetState::NONE,
    };
    OwnParts::of(
        WidgetState::DISABLED | shown,
        |q| c.indicator(q),
        |q| reads::icon(&c.checkmark(q)),
        |q| c.label(q),
    )
}

/// The half-checked box of a disabled check box over `visuals`, the `Disabled` cell with
/// [`native_theme_egui::mixed_checkbox`]'s look: the fill, the line and the mark's colour the
/// theme gives a disabled half-checked box of its own ([`fade::own_disabled`]), and where it
/// gives the mark none, the enabled one's, for the fade to dim.
fn mixed_disabled(r: &ResolvedTheme, visuals: &mut egui::Visuals) {
    let c = &r.checkbox;
    let mixed = mixed_checkbox_state(r);
    let state = WidgetState::DISABLED | mixed;
    let part = c.indicator(state);
    let fill = fade::own_disabled(state, |q| {
        reads::fill_of(
            &c.indicator(q),
            "checkbox.indicator(DISABLED|INDETERMINATE).fill",
        )
        .ok()
        .flatten()
    });
    let line = fade::own_disabled(state, |q| reads::stroke_color_of(&c.indicator(q)));
    let mark = |q| reads::icon(&c.checkmark(q));
    let mark = fade::own_disabled(state, mark).or_else(|| mark(mixed));
    let label = visuals.widgets.inactive.text_color();
    visuals.override_text_color.get_or_insert(label);
    let widgets = &mut visuals.widgets;
    for cell in [&mut widgets.noninteractive, &mut widgets.inactive] {
        if let Some(fill) = fill {
            cell.bg_fill = fill;
            cell.weak_bg_fill = fill;
        }
        if let Some(line) = line {
            cell.bg_stroke.color = stroke_color_over(&part, line, Some(cell.bg_fill));
        }
        if let Some(mark) = mark {
            cell.fg_stroke.color = mark;
        }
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

/// What a check box paints itself by where the theme states how its indicator is painted or how
/// it changes ([`indicator::stated`]), or corners between two whole points.
struct Painted<'a> {
    r: &'a ResolvedTheme,
    /// The box's state but for its check.
    state: WidgetState,
    /// The colour under it, and the parts of a disabled one that take no fade over it.
    ground: (Option<egui::Color32>, OwnParts),
}

/// egui's check box of `checked`, labelled `atoms`, half checked where `indeterminate`, added
/// to `ui` as widget `id` with the theme's `mark` drawn over it in a square of `size` (the box's
/// where unstated), and its parts recorded. Labelled `marked` in its place where one is given
/// ([`CheckBox::mnemonic`]): laid in the label's font, split at its mark and keeping its start
/// while its line shows (K637, K709), and the line under its mark painted.
fn add_box(
    ui: &mut egui::Ui,
    id: egui::Id,
    (checked, mut atoms, indeterminate): (&mut bool, egui::Atoms<'_>, bool),
    (mark, size): (Option<&MarkShape>, Option<f32>),
    (painted, marked): (&Painted<'_>, Option<&Marked>),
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
    let rtl = painted.r.context.direction == Direction::Rtl;
    let mut underlined = None;
    if let Some(marked) = marked {
        let font = egui::FontSelection::FontId(style.atom_layout.text_style.font_id.clone());
        let shown = mnemonic::line_shown(ui, painted.r);
        let keep = if rtl { Keep::Right } else { Keep::Left };
        let galley = marked.galley(ui, painted.r, font, shown, keep);
        atoms = egui::Atoms::new(egui::WidgetText::from(galley.clone()));
        underlined = shown.then_some((marked, galley));
    }
    let checkbox = &painted.r.checkbox;
    let first = text::next_shape(ui);
    let rest = checkbox.indicator(WidgetState::NONE);
    let stated = (checkbox.checked_fill_alpha, checkbox.hover_line_over);
    // egui lays its box's line half its width inside the edge: a line the theme lays on another
    // inset is the crate's to draw (K215, probe FP)
    let width = match rest.stroke {
        native_theme_egui::native_theme::Stroke::Uniform { width, .. } => Some(width),
        _ => None,
    };
    let inset_off = indicator::line_inset(&rest)
        .zip(width)
        .is_some_and(|(at, width)| width > 0.0 && indicator::off_half(at, width));
    let own_box = indicator::stated(&rest, stated)
        || indicator::fractional_radius(&rest).is_some()
        || indicator::past_eguis_corner(&rest, style.checkbox_frame.corner_radius)
        || [
            WidgetState::NONE,
            WidgetState::CHECKED,
            mixed_checkbox_state(painted.r),
        ]
        .into_iter()
        .map(|check| checkbox.indicator(painted.state | check))
        .any(|part| needs_part_box(&part) || layers::stated(&part))
        || inset_off;
    // egui's own mark is hidden wherever the theme's would stand, also on the box a click
    // in this pass empties or fills (egui paints the value after the click)
    let label = style.atom_layout.text_style.color;
    let words = checkbox.label(painted.state);
    let room = Room::of(painted.r, &checkbox.container(WidgetState::NONE), &words);
    let mut margin = style.atom_layout.frame.total_margin();
    if let Some(room) = room {
        let room = room.margin();
        margin.left += room.left;
        margin.right += room.right;
        margin.top += room.top;
        margin.bottom += room.bottom;
    } else if own_box {
        indicator::hide(ui, label);
    } else if mark.is_some() {
        indicator::hide_mark(ui, label);
    }
    let past = keys::passed_by(painted.r);
    let response = text::settled(ui, Some(&words), |ui| {
        let Some(room) = room else {
            return keys::passing_by(ui, past, id, |ui| {
                ui.add(egui::Checkbox::new(&mut *checked, atoms).indeterminate(indeterminate))
            });
        };
        let name = atoms.text().map(String::from).unwrap_or_default();
        let layout = (style.atom_layout.clone(), keys::sense(ui, id, past));
        let mut response = room.add(ui, atoms, style.checkbox_size, layout);
        if response.clicked() {
            *checked = !*checked;
            response.mark_changed();
        }
        let (on, enabled) = (*checked, ui.is_enabled());
        response.widget_info(|| {
            let kind = egui::accesskit::Role::CheckBox;
            if indeterminate {
                egui::WidgetInfo::labeled(kind, enabled, &name)
            } else {
                egui::WidgetInfo::selected(kind, enabled, on, &name)
            }
        });
        response
    });
    // where egui placed the box: its icon atom first in the row, inside the layout's
    // frame, the box centred on it (`egui/src/widgets/checkbox.rs`, `big_icon_rect`)
    let inner = crate::parts::inside(response.rect, margin);
    let contents = crate::parts::block(ui, &response, style.atom_layout.align2, margin);
    let mut box_rect = egui::Rect::from_center_size(
        egui::pos2(
            contents.left() + 0.5 * style.checkbox_size,
            contents.center().y,
        ),
        egui::Vec2::splat(style.checkbox_size),
    );
    if room.is_some() {
        box_rect = contained::on_points(box_rect, response.rect);
        // the box egui paints (`egui/src/widgets/checkbox.rs`), transparent where it is painted
        // below: the connector's focus ring stands round it
        let mut frame = style.checkbox_frame;
        if own_box {
            frame.fill = egui::Color32::TRANSPARENT;
            frame.stroke.color = egui::Color32::TRANSPARENT;
        }
        ui.painter().rect(
            box_rect.expand(frame.inner_margin.left.into()),
            frame.corner_radius,
            frame.fill,
            frame.stroke,
            egui::StrokeKind::Inside,
        );
    }
    let mut parts = Parts::default();
    parts.push("indicator", box_rect);
    let shown = *checked || indeterminate;
    let mut on_its_way = None;
    if own_box {
        let mut state = painted.state;
        if indeterminate {
            state |= mixed_checkbox_state(painted.r);
        } else if *checked {
            state |= WidgetState::CHECKED;
        }
        let now = checkbox.indicator(state);
        let drawn = Indicator::of(ui.ctx(), id, painted.r, (&rest, &now), state, stated);
        let own = egui::style::WidgetVisuals {
            bg_fill: style.checkbox_frame.fill,
            bg_stroke: style.checkbox_frame.stroke,
            ..ui.visuals().widgets.inactive
        };
        let look = |state| {
            let part = checkbox.indicator(state);
            indicator::look_of(ui, &part, &own, painted.ground)
        };
        let corners = style.checkbox_frame.corner_radius;
        let outline = Outline::stated_box(box_rect, &now, corners);
        // the box's own layers, the outer ones under it, the inner ones over its fill
        let (fill, line) = look(state);
        let rounded = reads::radius_of(&now)
            .map(|radius| native_theme_egui::convert::to_corner_radius(corners, radius));
        let boxed = egui::style::WidgetVisuals {
            weak_bg_fill: fill,
            bg_stroke: line,
            corner_radius: rounded.unwrap_or(corners),
            ..own
        };
        let boxed = layers::Drawn::boxed(box_rect, &boxed);
        let (ground, _) = painted.ground;
        let casting = indicator::casting(ui, &now, boxed, ground);
        layers::paint_outer(ui, &now, casting);
        drawn.paint(ui.painter(), outline, &now, look);
        layers::paint_inner(ui, &now, casting);
        // a mark with no stated reveal is whole at once, as egui's own is
        on_its_way =
            (drawn.check).filter(|_| checkbox.check_reveal == Some(MarkReveal::DrawnAlong));
    }
    // by its own transition the mark is drawn along at its whole opacity, beside the box's fade
    let own_way = checkbox
        .check_reveal_transition
        .filter(|_| checkbox.check_reveal == Some(MarkReveal::DrawnAlong))
        .map(|transition| {
            let way = Motion::of(painted.r, Some(transition), CHECK_REVEAL)
                .ok()
                .flatten()
                .filter(|_| *checked && !indeterminate);
            let end = if shown { 1.0 } else { 0.0 };
            native_theme_egui::fade(ui.ctx(), id.with("native_theme_check_mark"), end, way)
        });
    if own_way.is_some() {
        on_its_way = None;
    }
    let mut pen = style.check_stroke;
    if let Some(c) = on_its_way {
        pen.color = pen.color.gamma_multiply(c);
    }
    if let Some(mark) = mark.filter(|_| shown) {
        let square = egui::Rect::from_center_size(
            box_rect.center(),
            egui::Vec2::splat(size.unwrap_or(style.checkbox_size)),
        );
        // where the theme states `checkbox.check_reveal` `DrawnAlong`, a line mark is drawn
        // along by `c` pens of its length as it fades in, so the pen of 2 draws it whole by
        // half-way (kde-more.md K178: at 67 ms the whole mark at 0.50, at 50 ms 0.30 up to x 8);
        // one of boxes stands at the end only (K178)
        let mark = match (on_its_way, own_way) {
            (Some(c), _) => marks::along(mark, (c * pen.width).min(1.0)),
            (None, Some(way)) if way < 1.0 => {
                marks::along(mark, way.max(0.0)).or_else(|| Some(mark.clone()))
            }
            (None, _) => Some(mark.clone()),
        };
        if let Some(shape) = mark.and_then(|m| marks::shape(ui.ctx(), square, &m, 0.0, pen)) {
            ui.painter().add(shape);
        }
        parts.push("mark", square);
    } else if shown {
        let square =
            egui::Rect::from_center_size(box_rect.center(), egui::Vec2::splat(style.check_size));
        if own_box || room.is_some() {
            // egui's own mark is not there, or lies under the box painted here: the same one over
            // it (`egui/src/widgets/checkbox.rs`)
            ui.painter().add(if indeterminate {
                egui::Shape::hline(square.x_range(), square.center().y, pen)
            } else {
                egui::Shape::line(
                    vec![
                        square.left_center(),
                        square.center_bottom(),
                        square.right_top(),
                    ],
                    pen,
                )
            });
        }
        parts.push("mark", square);
    }
    let label_left = box_rect.right() + style.atom_layout.gap;
    // the label's rows as egui painted them, its galleys' boxes; the row's inside where it
    // painted none
    let mut words_box: Option<egui::Rect> = None;
    text::each_shape(ui, first, |shape| {
        if let egui::Shape::Text(line) = shape {
            let drawn = line.galley.rect.translate(line.pos.to_vec2());
            words_box = Some(words_box.map_or(drawn, |w| w.union(drawn)));
        }
    });
    let rows = words_box.map_or(inner.y_range(), |w| w.y_range());
    parts.push(
        "label",
        egui::Rect::from_x_y_ranges(label_left..=contents.right(), rows),
    );
    // the focus line under the label: its one row's box, or all its rows'
    let row = ui.fonts_mut(|f| f.row_height(&style.atom_layout.text_style.font_id));
    let one_row = 0.5 * contents.height() < row;
    let text = egui::Rect::from_center_size(
        egui::pos2(0.5 * (label_left + contents.right()), contents.center().y),
        egui::vec2(
            contents.right() - label_left,
            if one_row { row } else { contents.height() },
        ),
    );
    if text.is_positive() {
        let text = focus_line::text_box(&checkbox.label(WidgetState::NONE), text, one_row);
        let part = |state| checkbox.container(state);
        let at = (text, response.rect.union(text));
        if let Some(line) = focus_line::shape(ui, id, painted.r, part, painted.state, at) {
            ui.painter().add(line);
        }
    }
    // laid from the left as egui lays it, then mirrored as a whole: the box at the right
    if rtl {
        crate::parts::mirror_shapes(ui, first, response.rect);
        parts.mirror(response.rect);
        // the connector's ring goes round the box where it is now painted, on the pixels
        use egui::emath::GuiRounding as _;
        let ppp = ui.ctx().pixels_per_point();
        let by = crate::parts::across(box_rect, response.rect, ppp);
        let ring = box_rect.translate(egui::vec2(by, 0.0)).round_to_pixels(ppp);
        let corners = style.checkbox_frame.corner_radius;
        let (ctx, chosen) = (ui.ctx(), *checked && !indeterminate);
        if contained::rings_indicator(ctx, response.id, chosen, |s| checkbox.indicator(s)) {
            native_theme_egui::register_focus_shape(ctx, response.id, ring, corners);
        }
    }
    // the line under the label's mark, where the text stands now (K627, K709)
    if let Some((marked, galley)) = &underlined {
        marked.underline_clipped(ui, painted.r, (first, galley));
    }
    parts.store(ui.ctx(), response.id);
    response
}
