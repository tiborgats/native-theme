//! `RoleVariant::Selected`, `RoleVariant::Disabled` and `RoleVariant::SelectedDisabled` cells
//! (spec §6.2, §6.3).
//!
//! Each cell starts from its role's `Normal` cell, a `SelectedDisabled` one from its `Selected`
//! cell, and writes only the variant's leaves (§3.4). A role with no variant data returns
//! `None`, and `compile` then shares the `Normal` `Arc`, for `SelectedDisabled` the `Disabled`
//! one.
//!
//! The cells read a [`VariantSource`]: [`VariantSource::old`] fills it from the 0.7.2 model,
//! `next::build::variant_source` from the 0.8.0 model's homes, each value `None` where the
//! theme states none for the state, and the cell then keeps its `Normal` cell's value there
//! (spec §10, rule 0): egui's own checked box is its unchecked one with the mark
//! (`egui/src/widget_style.rs:182-188`), and egui dims a disabled widget by `disabled_alpha`
//! alone (egui 0.37.0 `src/ui.rs:523-529`, `Ui::disable`).

use egui::style::WidgetVisuals;

use super::base::{Read, length, radius, stroke};
use super::cells::Capsule;
use super::line::{Line, LineAlign};
use super::roles::CellInput;
use super::states::{
    FillField, FillSource, Layer, OpenFrom, StateLine, StateSource, TextSource, Unstated,
    state_borders, write_states_with,
};
use crate::convert::{Rgba, to_color32};
use crate::style::note_transparent_fill;
use crate::{Note, ResolvedTheme, Role};

/// A role's disabled look: its label's or text's colour, its fill with the place a note names
/// it by, and the role's resting outline that fill is drawn under, with where it lies.
pub(crate) struct Disabled {
    pub text: Option<Rgba>,
    pub fill: Read<Rgba>,
    pub outline: Option<Rgba>,
    pub align: LineAlign,
    /// The outline a rule states for the disabled state, and where it lies: the button's and the
    /// check box's; `None` where none does, and the resting outline stays.
    pub border: Option<(StateLine, LineAlign)>,
}

/// A box a state flag marks, the checked one or the mixed one: its fill, outline width and
/// outline colour at rest, where its stroke lies, its fill and outline under the pointer and
/// pressed, and its mark's width at rest, under the pointer and pressed.
pub(crate) struct MarkedBox {
    pub fill: Read<Rgba>,
    pub width: Read<f32>,
    pub outline: Option<Rgba>,
    pub align: LineAlign,
    /// The hovered and the pressed box's fill.
    pub state_fill: [Read<Rgba>; 2],
    /// The hovered and the pressed box's outline.
    pub state_border: [Option<StateLine>; 2],
    /// The resting, the hovered and the pressed box's mark width.
    pub mark_width: [Read<f32>; 3],
}

/// The checked box.
pub(crate) struct CheckedBox {
    pub look: MarkedBox,
    /// The checked box's fill where the theme states a disabled fill.
    pub disabled_fill: Read<Rgba>,
    /// The checked box's mark where the theme states a disabled mark.
    pub disabled_mark: Option<Rgba>,
    /// The checked box's outline, and where it lies, where the theme states a disabled outline.
    pub disabled_border: Option<(StateLine, LineAlign)>,
    /// The disabled checked box's label: the checked one's where the theme states a disabled
    /// label for it, else the unchecked disabled box's.
    pub disabled_label: Option<Rgba>,
}

/// The primary button's disabled look: its fill where the theme states one, and the label
/// that fill is lettered in.
pub(crate) struct PrimaryDisabled {
    pub fill: Option<Rgba>,
    pub text: Option<Rgba>,
}

/// Every variant cell's reads.
pub(crate) struct VariantSource {
    pub button: Disabled,
    pub primary: PrimaryDisabled,
    pub combo_box: Disabled,
    pub checkbox: Disabled,
    pub checked: CheckedBox,
    pub input: Disabled,
    pub slider_track: Read<Rgba>,
    pub slider_fill: Option<Rgba>,
    /// The unchecked and the checked switch's track.
    pub switch: [Option<Rgba>; 2],
    pub menu: Option<Rgba>,
    pub list: Option<Rgba>,
    pub link: Option<Rgba>,
    /// The disabled tool button's capsule, each value where a rule states it for the state.
    pub toolbar: Capsule,
    /// The disabled tool button's label, where a rule states it for the state.
    pub toolbar_label: Option<Rgba>,
}

impl VariantSource {
    /// The 0.7.2 model's reads: a disabled fill the model leaves `None` is the role's own
    /// (§6.3), and every outline lies `Outside`, drawn as given.
    pub(crate) fn old(t: &ResolvedTheme) -> Self {
        let disabled = |text, fill| Disabled {
            text: Some(text),
            fill: Some(fill),
            outline: None,
            align: LineAlign::Outside,
            border: None,
        };
        let k = &t.checkbox;
        Self {
            button: disabled(
                t.button.disabled_text_color,
                (
                    t.button
                        .disabled_background
                        .unwrap_or(t.button.background_color),
                    "button.disabled_background",
                ),
            ),
            primary: PrimaryDisabled {
                fill: t.button.disabled_background,
                text: Some(t.button.disabled_text_color),
            },
            combo_box: disabled(
                t.combo_box.disabled_text_color,
                (
                    t.combo_box
                        .disabled_background
                        .unwrap_or(t.combo_box.background_color),
                    "combo_box.disabled_background",
                ),
            ),
            checkbox: disabled(
                k.disabled_text_color,
                match (k.disabled_background, k.unchecked_background) {
                    (Some(c), _) => (c, "checkbox.disabled_background"),
                    (None, Some(c)) => (c, "checkbox.unchecked_background"),
                    (None, None) => (k.background_color, "checkbox.background_color"),
                },
            ),
            checked: CheckedBox {
                look: MarkedBox {
                    fill: Some((k.checked_background, "checkbox.checked_background")),
                    width: None,
                    outline: Some(k.border.color),
                    align: LineAlign::Outside,
                    state_fill: [None; 2],
                    state_border: [StateLine::colour(k.hover_border_color); 2],
                    mark_width: [None; 3],
                },
                disabled_fill: k
                    .disabled_background
                    .map(|c| (c, "checkbox.disabled_background")),
                disabled_mark: None,
                disabled_border: None,
                disabled_label: Some(k.disabled_text_color),
            },
            input: disabled(
                t.input.disabled_text_color,
                (
                    t.input
                        .disabled_background
                        .unwrap_or(t.input.background_color),
                    "input.disabled_background",
                ),
            ),
            slider_track: Some(match t.slider.disabled_track_color {
                Some(c) => (c, "slider.disabled_track_color"),
                None => (t.slider.track_color, "slider.track_color"),
            }),
            slider_fill: Some(t.slider.disabled_fill_color.unwrap_or(t.slider.fill_color)),
            switch: [
                Some(
                    t.switch
                        .disabled_unchecked_background
                        .unwrap_or(t.switch.unchecked_background),
                ),
                Some(
                    t.switch
                        .disabled_checked_background
                        .unwrap_or(t.switch.checked_background),
                ),
            ],
            menu: Some(t.menu.disabled_text_color),
            list: Some(t.list.disabled_text_color),
            link: Some(t.link.disabled_text_color),
            // the 0.7.2 model states no disabled tool button
            toolbar: Capsule::default(),
            toolbar_label: None,
        }
    }
}

/// `entry`'s outline, `outline` where it lies over the fill the entry paints (`painted`), drawn
/// over that fill ([`Line::over`]); an outline that lies `Outside` or none stays as written.
fn outline_over(
    entry: &mut WidgetVisuals,
    outline: Option<Rgba>,
    align: LineAlign,
    painted: FillField,
) {
    if let Some(color) = outline {
        let fill = match painted {
            FillField::Bg => entry.bg_fill,
            FillField::Weak => entry.weak_bg_fill,
        };
        entry.bg_stroke.color = Line {
            color: to_color32(color),
            align,
        }
        .over(Some(fill));
    }
}

/// `entry`'s outline where a rule states one for the disabled state (`line`, lying at `align`):
/// its width over the entry's ([`stroke`]) and its colour drawn over the fill the entry paints
/// (`painted`, [`Line::over`]), each where stated.
fn stated_outline(
    entry: &mut WidgetVisuals,
    (line, align): (StateLine, LineAlign),
    painted: FillField,
    notes: &mut Vec<Note>,
) {
    if let Some((width, path)) = line.width {
        entry.bg_stroke = stroke(path, entry.bg_stroke, entry.bg_stroke.color, width, notes);
    }
    if let Some(color) = line.color {
        let fill = match painted {
            FillField::Bg => entry.bg_fill,
            FillField::Weak => entry.weak_bg_fill,
        };
        entry.bg_stroke.color = Line {
            color: to_color32(color),
            align,
        }
        .over(Some(fill));
    }
}

/// A fill read as egui's colour, reported where its alpha is `0` (§6.4).
fn noted(read: Read<Rgba>, notes: &mut Vec<Note>) -> Option<egui::Color32> {
    read.map(|(c, path)| {
        let c = to_color32(c);
        note_transparent_fill(c, path, notes);
        c
    })
}

/// A disabled label's colour, where stated, in the entries a disabled widget's and a plain
/// label's text are painted from: `inactive` and `noninteractive`.
fn labels(w: &mut egui::style::Widgets, text: Option<Rgba>) {
    if let Some(text) = text.map(to_color32) {
        w.inactive.fg_stroke.color = text;
        w.noninteractive.fg_stroke.color = text;
    }
}

/// The `Selected` cell of `role`, or `None` where the role's selected look lives in its
/// `Normal` cell (`Button`, `Tab`, `SegmentedControl`, `Switch`, §6.2) or the role has none.
pub(crate) fn selected_cell(
    role: Role,
    normal: &egui::Style,
    src: &VariantSource,
    input: &CellInput<'_>,
    notes: &mut Vec<Note>,
) -> Option<egui::Style> {
    if role != Role::Checkbox {
        return None;
    }
    let mut style = normal.clone();
    // The checked box: `checkbox_style` fills from the state's `bg_fill`
    // (`egui/src/widget_style.rs:182`) and outlines from `bg_stroke` (`:184`), and its hover
    // outline, where stated, under the pointer; the mark keeps `indicator_color` in `fg_stroke`
    // (§5.3). `checkbox.hover_background` is the unchecked box's hover fill, so the hovered
    // entry holds the checked fill too (§6.4).
    let own = input.scheme.default_style();
    let unstated = if input.rule_0 {
        Unstated::Egui(&own.visuals.widgets)
    } else {
        Unstated::Copy
    };
    marked_box(
        &mut style.visuals.widgets,
        &src.checked.look,
        unstated,
        notes,
    );
    Some(style)
}

/// The box a state flag marks, `k`, laid over `w`, the unchecked box's entries: its outline's
/// width at rest in every entry ([`stroke`]); its fill in every entry; under the pointer and
/// pressed the fill the theme states for that state, else what `unstated` gives for the fill at
/// rest; its outline colour drawn over the fill of each entry ([`Line::over`]), and under the
/// pointer and pressed the outline the theme states for that state, else what `unstated` gives
/// ([`state_borders`]); its mark's width at rest, and under the pointer and pressed the width
/// the theme states for that state, else what `unstated` gives for the width at rest (§6.1).
pub(crate) fn marked_box(
    w: &mut egui::style::Widgets,
    k: &MarkedBox,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    if let Some((width, path)) = k.width {
        for e in every_entry(w) {
            e.bg_stroke = stroke(path, e.bg_stroke, e.bg_stroke.color, width, notes);
        }
    }
    if let Some(fill) = noted(k.fill, notes) {
        for entry in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            entry.bg_fill = fill;
        }
        // Under the pointer and on a press, the fill the theme states for the state, else what
        // `unstated` gives for the fill at rest.
        let own_fill = |e: &WidgetVisuals| e.bg_fill;
        let [hover, press] = k.state_fill;
        let hovered = noted(hover, notes).unwrap_or_else(|| unstated.hovered(fill, own_fill));
        w.active.bg_fill =
            noted(press, notes).unwrap_or_else(|| unstated.active(fill, hovered, own_fill));
        w.hovered.bg_fill = hovered;
    }
    for entry in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        outline_over(entry, k.outline, k.align, FillField::Bg);
    }
    state_borders(
        w,
        k.state_border,
        k.align,
        Some(FillField::Bg),
        unstated,
        notes,
    );
    // The mark is a line in the state's `fg_stroke` (`egui/src/widgets/checkbox.rs:151-158`).
    let [rest, hover, press] = k.mark_width;
    let rest = rest.map(|(width, path)| length(path, width, w.inactive.fg_stroke.width, notes));
    mark_widths(w, rest, [hover, press], unstated, notes);
}

/// A check mark's width laid over `w`, the mark a line in the state's `fg_stroke`: `rest` at
/// rest; under the pointer and pressed the width the theme states for the state, else what
/// `unstated` gives for the width at rest; with no width at rest, only the stated ones.
pub(crate) fn mark_widths(
    w: &mut egui::style::Widgets,
    rest: Option<f32>,
    [hover, press]: [Read<f32>; 2],
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    let own_width = |e: &WidgetVisuals| e.fg_stroke.width;
    let hovered = match hover {
        Some((width, path)) => Some(length(path, width, w.hovered.fg_stroke.width, notes)),
        None => rest.map(|rest| unstated.hovered(rest, own_width)),
    };
    let active = match press {
        Some((width, path)) => Some(length(path, width, w.active.fg_stroke.width, notes)),
        None => rest.map(|rest| unstated.active(rest, hovered.unwrap_or(rest), own_width)),
    };
    if let Some(rest) = rest {
        for e in [&mut w.noninteractive, &mut w.inactive, &mut w.open] {
            e.fg_stroke.width = rest;
        }
    }
    if let Some(hovered) = hovered {
        w.hovered.fg_stroke.width = hovered;
    }
    if let Some(active) = active {
        w.active.fg_stroke.width = active;
    }
}

/// The mixed check box: the [`MarkedBox`] of the mixed state and its mark's colour at rest,
/// under the pointer and pressed, each where a rule states it.
pub(crate) struct MixedBox {
    pub look: MarkedBox,
    pub mark: [Option<Rgba>; 3],
}

/// The mixed box `m` laid over `v`, the visuals of the unchecked box's scope: egui draws a mixed
/// box as its unchecked one with a dash in the mark's stroke (egui 0.37.0
/// `src/widgets/checkbox.rs:135-141`). [`marked_box`] lays the box and its mark's width over the
/// entries, as the checked box's cell does; the mark's colours go into `fg_stroke` as the
/// unchecked box's cell writes its check mark ([`write_states_with`]), an unstated hovered or
/// pressed one what `unstated` gives. Where it states a mark, the label is first held to the
/// colour it has at rest: egui letters a check box's label in the mark's `fg_stroke` where
/// `override_text_color` is unset (egui 0.37.0 `src/theme/default_style.rs:182-186`,
/// `src/widget_text.rs:831-835`).
pub(crate) fn mixed_cell(
    v: &mut egui::Visuals,
    m: &MixedBox,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    marked_box(&mut v.widgets, &m.look, unstated, notes);
    let [idle, hover, active] = m.mark;
    if idle.is_some() || hover.is_some() || active.is_some() {
        if v.override_text_color.is_none() {
            v.override_text_color = Some(v.widgets.inactive.fg_stroke.color);
        }
        write_states_with(
            &mut v.widgets,
            &StateSource {
                fill: None,
                text: Some(TextSource {
                    idle,
                    hover,
                    active,
                    in_noninteractive: true,
                }),
                border: None,
                open: OpenFrom::Inactive,
            },
            unstated,
            notes,
        );
    }
}

/// The flat button under the pointer and pressed or focused (egui's `active` entry is both):
/// the body's fill and the label's colour of each state, and the hovered and the pressed or
/// focused border, each where a rule states it for the state.
pub(crate) struct FlatButton {
    pub fill: [Read<Rgba>; 2],
    pub label: [Option<Rgba>; 2],
    pub state_border: [Option<StateLine>; 2],
    pub align: LineAlign,
}

/// The flat button `f` laid over `w`, the entries of the scope a flat button is drawn in: its
/// hovered and `active` fill, label colour and border, each unstated one what `unstated`
/// gives. The resting entry is left as it stands: egui draws a
/// `Button::frame_when_inactive(false)` unframed at rest (egui 0.37.0
/// `src/theme/default_style.rs:77-87`). egui lays a button out at the inner margin
/// `button_padding + expansion − bg_stroke.width` of its state (`src/theme/default_style.rs:54-71`,
/// `src/containers/frame.rs:313-323`), so a state's outline narrower than the resting one grows
/// the button by the difference. A hovered or pressed outline of no width is therefore a
/// transparent one of the resting entry's width, which keeps the box, and either pen paints
/// nothing. One of a width between none and the resting one is drawn at its stated width and
/// the button grows: egui has no per-state room to keep the box by (one `button_padding` for
/// every state, and `expansion` grows the painted rect too), an egui limit the README records
/// (spec §10, rule 4); no bundled preset states such a width.
pub(crate) fn flat_cell(
    w: &mut egui::style::Widgets,
    f: &FlatButton,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    let [hover, active] = f.fill;
    let [hover_text, active_text] = f.label;
    write_states_with(
        w,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: None,
                hover,
                active,
                layer: Layer::AsGiven,
            }),
            text: Some(TextSource {
                idle: None,
                hover: hover_text,
                active: active_text,
                in_noninteractive: false,
            }),
            border: None,
            open: OpenFrom::Inactive,
        },
        unstated,
        notes,
    );
    state_borders(
        w,
        f.state_border,
        f.align,
        Some(FillField::Weak),
        unstated,
        notes,
    );
    let rest = w.inactive.bg_stroke.width;
    for entry in [&mut w.hovered, &mut w.active] {
        if entry.bg_stroke.width <= 0.0 && rest > 0.0 {
            entry.bg_stroke = egui::Stroke::new(rest, egui::Color32::TRANSPARENT);
        }
    }
}

/// The five entries of `w`.
fn every_entry(w: &mut egui::style::Widgets) -> [&mut WidgetVisuals; 5] {
    [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ]
}

/// The `SelectedDisabled` cell of `role`, from its `Selected` cell `selected`, or `None` where
/// the role's checked look is not a cell of its own: every role but `Checkbox`, whose
/// `SelectedDisabled` cell is its `Disabled` one.
pub(crate) fn selected_disabled_cell(
    role: Role,
    selected: &egui::Style,
    src: &VariantSource,
    notes: &mut Vec<Note>,
) -> Option<egui::Style> {
    if role != Role::Checkbox {
        return None;
    }
    let k = &src.checked;
    let mut style = selected.clone();
    let v = &mut style.visuals;
    // The label in the disabled checked box's own disabled text colour where the theme states
    // one for it, else in the `Disabled` cell's (§6.3).
    let text = k.disabled_label.map(to_color32);
    if text.is_some() {
        v.override_text_color = text;
    }
    // The disabled rule (docs/platform-facts.md §2.1.6): where the theme states a disabled
    // fill the box takes it, and the mark the disabled text colour, as the `Disabled` cell's
    // box does; where it states none the platform dims by opacity alone, and the box is its
    // checked self, `checked_background` and the `indicator_color` mark, which
    // `disabled_alpha` fades. The outline stays the checked box's, `checkbox.border.color`,
    // drawn over the disabled fill where it lies over it, unless the theme states an outline
    // for the disabled state, which the box then takes; with none, egui dims the checked
    // outline by `disabled_alpha` alone (egui 0.37.0 `src/ui.rs:523-529`, `Ui::disable`).
    if let Some((fill, path)) = k.disabled_fill {
        let fill = to_color32(fill);
        note_transparent_fill(fill, path, notes);
        v.widgets.inactive.bg_fill = fill;
        if let Some(text) = text {
            v.widgets.inactive.fg_stroke.color = text;
        }
        outline_over(
            &mut v.widgets.inactive,
            k.look.outline,
            k.look.align,
            FillField::Bg,
        );
    }
    if let Some(border) = k.disabled_border {
        stated_outline(&mut v.widgets.inactive, border, FillField::Bg, notes);
    }
    // A disabled mark the theme states is drawn in its own colour. egui 0.37.0 letters the
    // label in the mark's `fg_stroke` where `override_text_color` is unset
    // (`src/theme/default_style.rs:183-201`, `src/widget_text.rs:831-835`), so the label is
    // first held to the colour it had.
    if let Some(mark) = k.disabled_mark {
        let w = &mut v.widgets.inactive;
        if v.override_text_color.is_none() {
            v.override_text_color = Some(w.fg_stroke.color);
        }
        w.fg_stroke.color = to_color32(mark);
    }
    Some(style)
}

/// The `Disabled` cell of `role`, or `None` where the role writes none of §6.3's fifteen leaves.
pub(crate) fn disabled_cell(
    role: Role,
    normal: &egui::Style,
    src: &VariantSource,
    notes: &mut Vec<Note>,
) -> Option<egui::Style> {
    let mut style = normal.clone();
    let v = &mut style.visuals;
    match role {
        // `button_style` fills a button from `weak_bg_fill` (`egui/src/widget_style.rs:159`) and
        // a selected one from `selection.*` regardless of state (`:150-155`), so the primary
        // button in a disabled scope takes the disabled pair too (§6.2) — where the platform
        // states a disabled fill. With none, it dims by opacity alone (docs/platform-facts.md
        // §2.1.6), and the primary button keeps its own pair. The button outlines from
        // `bg_stroke` (egui 0.37.0 `src/theme/default_style.rs:70`): the outline a rule states for the disabled state where one does,
        // else the resting one, which egui dims by `disabled_alpha` alone (spec §10, rule 0).
        Role::Button => {
            let d = &src.button;
            if let Some((fill, _)) = d.fill {
                v.widgets.inactive.weak_bg_fill = to_color32(fill);
                outline_over(&mut v.widgets.inactive, d.outline, d.align, FillField::Weak);
            }
            if let Some(border) = d.border {
                stated_outline(&mut v.widgets.inactive, border, FillField::Weak, notes);
            }
            labels(&mut v.widgets, d.text);
            if let Some(fill) = src.primary.fill {
                v.selection.bg_fill = to_color32(fill);
                if let Some(text) = src.primary.text {
                    v.selection.stroke.color = to_color32(text);
                }
            }
        }
        // `button_frame` fills the trigger from `weak_bg_fill` (`egui/src/containers/combo_box.rs:460`).
        Role::ComboBox => {
            let d = &src.combo_box;
            if let Some((fill, _)) = d.fill {
                v.widgets.inactive.weak_bg_fill = to_color32(fill);
                outline_over(&mut v.widgets.inactive, d.outline, d.align, FillField::Weak);
            }
            labels(&mut v.widgets, d.text);
        }
        // The box fills from `bg_fill` (`egui/src/widget_style.rs:182`); the label reads
        // `override_text_color` (`:133-136`) and the mark strokes `inactive.fg_stroke` (`:188`).
        // The box outlines from `bg_stroke` (egui 0.37.0 `src/theme/default_style.rs:198`): the
        // outline a rule states for the disabled state where one does, else the resting one,
        // which egui dims by `disabled_alpha` alone (`src/ui.rs:523-529`, `Ui::disable`).
        Role::Checkbox => {
            let d = &src.checkbox;
            if let Some((fill, path)) = d.fill {
                let fill = to_color32(fill);
                note_transparent_fill(fill, path, notes);
                v.widgets.inactive.bg_fill = fill;
                outline_over(&mut v.widgets.inactive, d.outline, d.align, FillField::Bg);
            }
            if let Some(border) = d.border {
                stated_outline(&mut v.widgets.inactive, border, FillField::Bg, notes);
            }
            if let Some(text) = d.text.map(to_color32) {
                v.override_text_color = Some(text);
                v.widgets.inactive.fg_stroke.color = text;
            }
        }
        // A `TextEdit` fills from `Visuals::text_edit_bg_color()`
        // (`egui/src/widgets/text_edit/builder.rs:739`) and takes its text colour from
        // `inactive` in every state (`:480-483`).
        Role::Input => {
            let d = &src.input;
            if let Some((fill, _)) = d.fill {
                v.text_edit_bg_color = Some(to_color32(fill));
            }
            labels(&mut v.widgets, d.text);
        }
        // The rail is always `inactive.bg_fill` (`egui/src/widgets/slider.rs:775`) and the
        // trailing fill `selection.bg_fill` (`:802`).
        Role::Slider => {
            if let Some((track, path)) = src.slider_track {
                let track = to_color32(track);
                note_transparent_fill(track, path, notes);
                v.widgets.inactive.bg_fill = track;
            }
            if let Some(fill) = src.slider_fill {
                v.selection.bg_fill = to_color32(fill);
            }
        }
        // The substitute `Button::new(..).selected(checked)`: unchecked it fills from the state's
        // `weak_bg_fill`, checked from `selection.bg_fill` in every state (§6.2, §6.3).
        Role::Switch => {
            let [unchecked, checked] = src.switch;
            if let Some(fill) = unchecked {
                v.widgets.inactive.weak_bg_fill = to_color32(fill);
            }
            if let Some(fill) = checked {
                v.selection.bg_fill = to_color32(fill);
            }
        }
        // A disabled item is a `Button` in `WidgetState::Inactive`; a plain label in the menu
        // reads `noninteractive` (§5.2).
        Role::Menu => labels(&mut v.widgets, src.menu),
        // Cells are `Label`s, painted from `Visuals::text_color()` (§5.4).
        Role::List => {
            if let Some(text) = src.list {
                v.widgets.noninteractive.fg_stroke.color = to_color32(text);
            }
        }
        // `Link::ui` paints with `hyperlink_color` alone (`egui/src/widgets/hyperlink.rs:47`).
        Role::Link => {
            if let Some(text) = src.link {
                v.hyperlink_color = to_color32(text);
            }
        }
        // A disabled tool button is a `Button` in `WidgetState::Inactive`, filled from
        // `weak_bg_fill` and rounded by `corner_radius` (egui 0.37.0
        // `src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`): the capsule a rule states
        // for the disabled state. It is lettered in `inactive`'s `fg_stroke`, and an icon loaded
        // in the scope's text colour takes `noninteractive`'s (`Visuals::text_color`): the label
        // a rule states for the disabled state, in both.
        Role::Toolbar => {
            let Capsule { fill, radius: r } = src.toolbar;
            let entry = &mut v.widgets.inactive;
            if let Some((fill, _)) = fill {
                entry.weak_bg_fill = to_color32(fill);
            }
            if let Some((r, path)) = r {
                entry.corner_radius = radius(path, entry.corner_radius, r, notes);
            }
            labels(&mut v.widgets, src.toolbar_label);
        }
        _ => return None,
    }
    // `disabled_alpha` stays the role's own, its `disabled_opacity` (or, for a role with none,
    // `defaults.disabled_opacity`, the base style's): `Ui::disable` multiplies painter opacity
    // by it (`egui/src/ui.rs:497-502`) on top of these colours. A platform dims by one of the
    // two, and the data makes the other an identity (docs/platform-facts.md §2.1.6).
    Some(style)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use std::sync::Arc;

    use egui::Theme;
    use native_theme::next::{
        IconStated, PartStated, PartStyle, Preset, ResolvedTheme, Stroke, StyleQuery, TextStated,
        Theme as NextTheme, ThemeContext, WidgetState as S,
    };

    use crate::convert::{Rgba, clamp_length, to_color32, unit_interval};
    use crate::next::build::sources;
    use crate::next::reads::icon;
    use crate::next::{
        Unmapped, fill_of, state_fill_of, state_text_color_of, stroke_color_of, stroke_color_over,
        text_color_of, to_color32 as color32,
    };
    use crate::style::states::StateLine;
    use crate::style::{SchemeInput, SchemeStyles, Sources, compile_from};
    use crate::{AccessibilityPreferences, Note, Role, RoleVariant};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn resolved(preset: Preset) -> ResolvedTheme {
        NextTheme::preset(preset).resolve(&ThemeContext::light())
    }

    /// The light scheme's styles of `src` on the 0.8.0 path, with every note the build made.
    fn build_from(src: &Sources) -> (SchemeStyles, Vec<Note>) {
        let prefs = AccessibilityPreferences::default();
        let input = SchemeInput {
            scheme: Theme::Light,
            prefs: &prefs,
            row_height: None,
            defs: None,
            patch: None,
        };
        let mut notes = Vec::new();
        let styles = compile_from(&input, src, &mut notes);
        (styles, notes)
    }

    /// [`build_from`] of `r`'s sources, with the notes their reads made too.
    fn build(r: &ResolvedTheme) -> Result<(SchemeStyles, Vec<Note>), Unmapped> {
        let mut notes = Vec::new();
        let src = sources(r, r, &mut notes)?;
        let (styles, more) = build_from(&src);
        notes.extend(more);
        Ok((styles, notes))
    }

    /// What rule 0 gives an entry the theme states nothing for: egui's own where its entry
    /// differs from its resting one, else `rest`.
    fn by_rule_0<T: PartialEq + Copy>(own: T, own_rest: T, rest: T) -> T {
        if own == own_rest { rest } else { own }
    }

    /// A part's stroke colour as a state's line: transparent for a stroke stated as none.
    fn line_color(part: &PartStyle) -> Option<egui::Color32> {
        match part.stroke.prevailing() {
            Stroke::None if part.stated.contains(PartStated::STROKE) => {
                Some(egui::Color32::TRANSPARENT)
            }
            _ => stroke_color_of(part),
        }
    }

    /// §6.2, §6.3: only Checkbox has a `Selected` cell of its own; only the nine roles §6.3
    /// lists and the toolbar, whose disabled tool button has a capsule of its own, have a
    /// `Disabled` cell of their own, an `Arc` of its own whatever the theme states for the
    /// disabled state. Every other slot is the `Normal` `Arc`.
    #[test]
    fn cells_without_variant_data_share_the_normal_arc() -> TestResult {
        for preset in Preset::ALL {
            cells_share_the_normal_arc(&build(&resolved(*preset))?.0);
        }
        Ok(())
    }

    fn cells_share_the_normal_arc(s: &SchemeStyles) {
        const DISABLED: [Role; 10] = [
            Role::Button,
            Role::ComboBox,
            Role::Checkbox,
            Role::Input,
            Role::Slider,
            Role::Switch,
            Role::Menu,
            Role::List,
            Role::Link,
            Role::Toolbar,
        ];
        for role in Role::all() {
            let normal = s.cell(*role, RoleVariant::Normal);
            let selected = s.cell(*role, RoleVariant::Selected);
            let disabled = s.cell(*role, RoleVariant::Disabled);
            assert_eq!(
                Arc::ptr_eq(normal, selected),
                *role != Role::Checkbox,
                "{role:?} Selected"
            );
            assert_eq!(
                Arc::ptr_eq(normal, disabled),
                !DISABLED.contains(role),
                "{role:?} Disabled"
            );
        }
    }

    /// The `SelectedDisabled` cell, per role: every role but `Checkbox` shares its `Disabled`
    /// `Arc`. The checkbox's is its `Selected` cell with the label in the disabled colour a rule
    /// states (for `DISABLED | CHECKED`, else `DISABLED`), and, where the theme states a
    /// disabled checked fill (every bundled preset), that fill and the mark in the label's
    /// disabled colour too, a stated disabled mark in its own; where it states none (a source
    /// stating none) the box keeps its checked fill and mark, which `disabled_alpha` fades
    /// (the disabled rule, docs/platform-facts.md §2.1.6).
    #[test]
    fn the_selected_disabled_cell_is_the_checked_box_disabled() -> TestResult {
        let (mut filled, mut faded) = (false, false);
        for preset in Preset::ALL.iter().copied() {
            let r = resolved(preset);
            let k = &r.checkbox;
            // the disabled checked box: the flag alone and the combined state asking it
            let off_on = StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED);
            let (box_off, box_off_on) = (k.indicator(S::DISABLED), k.indicator(off_on));
            let stated_for = |bit: PartStated| {
                box_off.from_state.contains(bit) || box_off_on.from_state.contains(bit)
            };
            let disabled_fill = if stated_for(PartStated::FILL) {
                fill_of(&box_off_on, "checkbox.indicator(DISABLED|CHECKED).fill")?
            } else {
                None
            };
            filled |= disabled_fill.is_some();
            faded |= disabled_fill.is_none();
            let (label_off, label_off_on) = (k.label(S::DISABLED), k.label(off_on));
            let text = if label_off.from_state.contains(TextStated::COLOR)
                || label_off_on.from_state.contains(TextStated::COLOR)
            {
                text_color_of(&label_off_on)
            } else {
                state_text_color_of(&label_off)
            };
            let mark_off_on = k.checkmark(off_on);
            let mark = (k
                .checkmark(S::DISABLED)
                .from_state
                .contains(IconStated::COLOR)
                || mark_off_on.from_state.contains(IconStated::COLOR))
            .then(|| icon(&mark_off_on).map(color32))
            .flatten();
            let (s, _) = build(&r)?;
            for role in Role::all() {
                let both = s.cell(*role, RoleVariant::SelectedDisabled);
                let disabled = s.cell(*role, RoleVariant::Disabled);
                assert_eq!(
                    Arc::ptr_eq(both, disabled),
                    *role != Role::Checkbox,
                    "{preset:?} {role:?}"
                );
            }
            let sel = s.cell(Role::Checkbox, RoleVariant::Selected);
            let both = s.cell(Role::Checkbox, RoleVariant::SelectedDisabled);
            let (w, sw) = (&both.visuals.widgets, &sel.visuals.widgets);
            // where the theme states a disabled fill the box takes it and the mark the label's
            // disabled colour; where it states none the box is its checked self, which
            // `disabled_alpha` fades; a disabled mark stated is drawn in its own colour
            let fill = disabled_fill.unwrap_or(sw.inactive.bg_fill);
            let lettered = match (disabled_fill, text) {
                (Some(_), Some(text)) => text,
                _ => sw.inactive.fg_stroke.color,
            };
            let label = text.or(sel.visuals.override_text_color);
            let label = match (mark, label) {
                (Some(_), None) => Some(lettered),
                _ => label,
            };
            assert_eq!(both.visuals.override_text_color, label, "{preset:?}");
            assert_eq!(w.inactive.bg_fill, fill, "{preset:?}");
            assert_eq!(
                w.inactive.fg_stroke.color,
                mark.unwrap_or(lettered),
                "{preset:?}"
            );
            // the checked outline over the fill, unless a rule states the disabled one
            let checked = k.indicator(S::CHECKED);
            let outline = if stated_for(PartStated::STROKE) {
                line_color(&box_off_on).map(|c| stroke_color_over(&box_off_on, c, Some(fill)))
            } else if disabled_fill.is_some() {
                line_color(&checked).map(|c| stroke_color_over(&checked, c, Some(fill)))
            } else {
                None
            };
            assert_eq!(
                w.inactive.bg_stroke.color,
                outline.unwrap_or(sw.inactive.bg_stroke.color),
                "{preset:?}: the checked outline"
            );
            assert_eq!(
                both.visuals.disabled_alpha,
                k.disabled_opacity
                    .map_or(sel.visuals.disabled_alpha, unit_interval),
                "{preset:?}"
            );
            for (e, se) in [
                (w.noninteractive, sw.noninteractive),
                (w.hovered, sw.hovered),
                (w.active, sw.active),
                (w.open, sw.open),
            ] {
                assert_eq!(e, se, "{preset:?}: only `inactive` moves");
            }
            assert_eq!(both.spacing, sel.spacing);
            assert_eq!(both.visuals.selection, sel.visuals.selection);
        }
        assert!(filled, "a preset states a disabled checked fill");
        // Every bundled preset states one: a theme that states none, its mark and outline
        // either, dims the checked box by opacity alone, the box its checked self.
        if !faded {
            let r = resolved(Preset::KdeBreeze);
            let mut src = sources(&r, &r, &mut Vec::new())?;
            let k = &mut src.variants.checked;
            (k.disabled_fill, k.disabled_mark, k.disabled_border) = (None, None, None);
            let label = k.disabled_label.map(to_color32);
            let (s, _) = build_from(&src);
            let sel = s.cell(Role::Checkbox, RoleVariant::Selected);
            let both = s.cell(Role::Checkbox, RoleVariant::SelectedDisabled);
            assert_eq!(
                both.visuals.override_text_color,
                label.or(sel.visuals.override_text_color)
            );
            let mut lettered = both.visuals.clone();
            lettered.override_text_color = sel.visuals.override_text_color;
            assert_eq!(
                lettered.widgets, sel.visuals.widgets,
                "the checked box itself"
            );
            assert_eq!(
                both.visuals.disabled_alpha,
                r.checkbox
                    .disabled_opacity
                    .map_or(sel.visuals.disabled_alpha, unit_interval)
            );
        }
        Ok(())
    }

    /// §6.2: the checked box fills from the checked indicator's fill in all five entries but a
    /// hovered or pressed one a rule states (none on kde-breeze, so rule 0 there); its outline
    /// is the checked indicator's in `noninteractive`, `inactive` and `open` and the hovered
    /// outline in `hovered` (a sentinel no entry of the unchecked box holds), `active` egui's
    /// own by rule 0; the mark keeps its colour, and nothing else moves.
    #[test]
    fn the_checkbox_selected_cell_fills_the_box_and_outlines_it() -> TestResult {
        let r = resolved(Preset::KdeBreeze);
        let mut src = sources(&r, &r, &mut Vec::new())?;
        let sentinel = Rgba {
            r: 0x12,
            g: 0x34,
            b: 0x56,
            a: 0xff,
        };
        let look = &mut src.variants.checked.look;
        look.state_border = [StateLine::colour(Some(sentinel)), None];
        let [hover_fill, press_fill] = look.state_fill.map(|f| f.map(|(c, _)| to_color32(c)));
        let (s, _) = build_from(&src);
        let normal = s.cell(Role::Checkbox, RoleVariant::Normal);
        let sel = s.cell(Role::Checkbox, RoleVariant::Selected);
        let checked = r.checkbox.indicator(S::CHECKED);
        let fill = fill_of(&checked, "checkbox.indicator(CHECKED).fill")?
            .ok_or("kde-breeze states the checked box's fill")?;
        let line = line_color(&checked).ok_or("kde-breeze states the checked box's outline")?;
        let outline = stroke_color_over(&checked, line, Some(fill));
        let hover = to_color32(sentinel);
        let entries =
            |w: &egui::style::Widgets| [w.noninteractive, w.inactive, w.hovered, w.active, w.open];
        for e in entries(&normal.visuals.widgets) {
            assert_ne!(
                e.bg_stroke.color, hover,
                "the sentinel is the hover outline's own"
            );
        }
        let own = Theme::Light.default_style().visuals.widgets;
        let hovered =
            hover_fill.unwrap_or(by_rule_0(own.hovered.bg_fill, own.inactive.bg_fill, fill));
        let fills = [
            fill,
            fill,
            hovered,
            press_fill.unwrap_or(by_rule_0(own.active.bg_fill, own.inactive.bg_fill, fill)),
            fill,
        ];
        assert_eq!(
            [hover_fill, press_fill],
            [S::HOVER, S::PRESSED].map(|s| {
                // the two queries: the state alone and the combined state asking it
                let own = r
                    .checkbox
                    .indicator(StyleQuery::new(s | S::CHECKED).asking(s));
                let stated = r
                    .checkbox
                    .indicator(s)
                    .from_state
                    .contains(PartStated::FILL)
                    || own.from_state.contains(PartStated::FILL);
                stated
                    .then(|| fill_of(&own, "checkbox.indicator(state|CHECKED).fill").ok())
                    .flatten()
                    .flatten()
            }),
            "the hovered and pressed checked box's homes"
        );
        let w = &sel.visuals.widgets;
        let pressed = by_rule_0(
            own.active.bg_stroke.color,
            own.inactive.bg_stroke.color,
            stroke_color_over(&checked, line, Some(w.active.bg_fill)),
        );
        for (((n, e), want), fill) in entries(&normal.visuals.widgets)
            .iter()
            .zip(entries(w))
            .zip([outline, outline, hover, pressed, outline])
            .zip(fills)
        {
            assert_eq!(e.bg_fill, fill);
            assert_eq!(e.bg_stroke.color, want);
            assert_eq!(
                e.fg_stroke.color, n.fg_stroke.color,
                "the mark keeps its colour"
            );
            assert_eq!(e.weak_bg_fill, n.weak_bg_fill);
            assert_eq!(e.corner_radius, n.corner_radius);
        }
        for (n, e) in [
            (normal.visuals.widgets.noninteractive, w.noninteractive),
            (normal.visuals.widgets.inactive, w.inactive),
            (normal.visuals.widgets.open, w.open),
        ] {
            assert_eq!(
                e.bg_stroke.width,
                src.variants
                    .checked
                    .look
                    .width
                    .map_or(n.bg_stroke.width, |(v, _)| clamp_length(v))
            );
        }
        assert_eq!(sel.spacing, normal.spacing);
        assert_eq!(sel.text_styles, normal.text_styles);
        assert_eq!(sel.visuals.selection, normal.visuals.selection);
        assert_eq!(
            sel.visuals.override_text_color,
            normal.visuals.override_text_color
        );
        assert_eq!(sel.visuals.disabled_alpha, normal.visuals.disabled_alpha);
        Ok(())
    }

    /// §6.3, §6.4: windows-11 states a fully transparent disabled checkbox fill, Fluent's
    /// `ControlFillColorDisabled` `#f9f9f900` (the preset's `control_fill_disabled`); it is
    /// written as given into the `Disabled` cell's `inactive.bg_fill` and reported once, for
    /// its home; the `Selected` cell's opaque checked box reports nothing.
    #[test]
    fn a_transparent_disabled_fill_is_written_and_noted_once() -> TestResult {
        let r = resolved(Preset::Windows11);
        let home = "checkbox.indicator(DISABLED).fill";
        let stated = state_fill_of(&r.checkbox.indicator(S::DISABLED), home)?
            .ok_or("windows-11 states it")?;
        assert_eq!(stated.a(), 0, "the preset states alpha 0");
        let (s, notes) = build(&r)?;
        let dis = s.cell(Role::Checkbox, RoleVariant::Disabled);
        assert_eq!(dis.visuals.widgets.inactive.bg_fill.a(), 0);
        let hits = notes
            .iter()
            .filter(|n| matches!(n, Note::TransparentFill { path } if *path == home))
            .count();
        assert_eq!(hits, 1);
        // The `Selected` cell's checked box is opaque on this preset and reports nothing.
        let sel = s.cell(Role::Checkbox, RoleVariant::Selected);
        assert_ne!(sel.visuals.widgets.inactive.bg_fill.a(), 0);
        assert!(!notes.iter().any(|n| matches!(n, Note::TransparentFill { path } if *path == "checkbox.indicator(CHECKED).fill")));
        Ok(())
    }

    /// §6.3: the Button `Disabled` cell — stated fills and text colour, the selection pair for a
    /// primary button, and the button's own `disabled_opacity` for egui to fade it by on top
    /// (docs/platform-facts.md §2.1.6); the `hovered` entry is untouched.
    #[test]
    fn the_button_disabled_cell_writes_what_a_disabled_button_reads() -> TestResult {
        let r = resolved(Preset::KdeBreeze);
        let mut src = sources(&r, &r, &mut Vec::new())?;
        let fill = Rgba {
            r: 1,
            g: 2,
            b: 3,
            a: 255,
        };
        let text = Rgba {
            r: 10,
            g: 20,
            b: 30,
            a: 255,
        };
        src.variants.button.fill = Some((fill, "button.body(DISABLED).fill"));
        src.variants.button.text = Some(text);
        src.variants.button.border = None;
        src.variants.primary.fill = Some(fill);
        src.variants.primary.text = Some(text);
        let (s, _) = build_from(&src);
        let normal = s.cell(Role::Button, RoleVariant::Normal);
        let dis = s.cell(Role::Button, RoleVariant::Disabled);
        let w = &dis.visuals.widgets;
        assert_eq!(w.inactive.weak_bg_fill, to_color32(fill));
        assert_eq!(dis.visuals.selection.bg_fill, to_color32(fill));
        assert_eq!(w.inactive.fg_stroke.color, to_color32(text));
        assert_eq!(w.noninteractive.fg_stroke.color, to_color32(text));
        assert_eq!(dis.visuals.selection.stroke.color, to_color32(text));
        assert_eq!(dis.visuals.disabled_alpha, normal.visuals.disabled_alpha);
        assert_eq!(
            dis.visuals.disabled_alpha,
            r.button
                .disabled_opacity
                .map_or(s.base.visuals.disabled_alpha, unit_interval)
        );
        assert_eq!(w.hovered, normal.visuals.widgets.hovered);
        // the resting outline, over the disabled fill where it lies over it
        let rest = r.button.body(S::NONE);
        let line = line_color(&rest).ok_or("kde-breeze states the button's outline")?;
        assert_eq!(
            w.inactive.bg_stroke,
            egui::Stroke::new(
                normal.visuals.widgets.inactive.bg_stroke.width,
                stroke_color_over(&rest, line, Some(to_color32(fill)))
            )
        );

        // A `None` disabled fill is the platform stating no distinct fill: the idle fill is
        // kept as given (§6.4, C16), never composited, and a primary button with none of its
        // own keeps its own pair, which `disabled_opacity` alone dims.
        src.variants.button.fill = None;
        src.variants.primary.fill = None;
        let (s, _) = build_from(&src);
        let normal = s.cell(Role::Button, RoleVariant::Normal);
        let dis = s.cell(Role::Button, RoleVariant::Disabled);
        assert_eq!(
            Some(dis.visuals.widgets.inactive.weak_bg_fill),
            fill_of(&rest, "button.body(NONE).fill")?
        );
        assert_eq!(dis.visuals.selection, normal.visuals.selection);
        Ok(())
    }

    /// §6.3: each of the other eight `Disabled` cells writes the field its widget reads.
    #[test]
    fn each_disabled_cell_writes_the_fields_its_widget_reads() -> TestResult {
        let t = resolved(Preset::KdeBreeze);
        let mut src = sources(&t, &t, &mut Vec::new())?;
        let c = |r: u8| Rgba {
            r,
            g: r,
            b: r,
            a: 255,
        };
        let v = &mut src.variants;
        v.combo_box.fill = Some((c(11), "combo_box.field(DISABLED).fill"));
        v.combo_box.text = Some(c(12));
        v.checkbox.fill = Some((c(21), "checkbox.indicator(DISABLED).fill"));
        v.checkbox.text = Some(c(22));
        v.input.fill = Some((c(31), "input.field(DISABLED).fill"));
        v.input.text = Some(c(32));
        v.slider_track = Some((c(41), "slider.track(DISABLED).fill"));
        v.slider_fill = Some(c(42));
        v.switch = [Some(c(51)), Some(c(52))];
        v.menu = Some(c(61));
        v.list = Some(c(71));
        v.link = Some(c(81));
        let (s, _) = build_from(&src);
        let cell = |r: Role| s.cell(r, RoleVariant::Disabled);

        let d = cell(Role::ComboBox);
        assert_eq!(d.visuals.widgets.inactive.weak_bg_fill, to_color32(c(11)));
        assert_eq!(
            d.visuals.widgets.inactive.fg_stroke.color,
            to_color32(c(12))
        );
        assert_eq!(
            d.visuals.widgets.noninteractive.fg_stroke.color,
            to_color32(c(12))
        );

        let d = cell(Role::Checkbox);
        assert_eq!(d.visuals.widgets.inactive.bg_fill, to_color32(c(21)));
        assert_eq!(d.visuals.override_text_color, Some(to_color32(c(22))));
        assert_eq!(
            d.visuals.widgets.inactive.fg_stroke.color,
            to_color32(c(22))
        );

        let d = cell(Role::Input);
        assert_eq!(d.visuals.text_edit_bg_color, Some(to_color32(c(31))));
        assert_eq!(
            d.visuals.widgets.inactive.fg_stroke.color,
            to_color32(c(32))
        );
        assert_eq!(
            d.visuals.widgets.noninteractive.fg_stroke.color,
            to_color32(c(32))
        );

        let d = cell(Role::Slider);
        assert_eq!(d.visuals.widgets.inactive.bg_fill, to_color32(c(41)));
        assert_eq!(d.visuals.selection.bg_fill, to_color32(c(42)));

        let d = cell(Role::Switch);
        assert_eq!(d.visuals.widgets.inactive.weak_bg_fill, to_color32(c(51)));
        assert_eq!(d.visuals.selection.bg_fill, to_color32(c(52)));

        let d = cell(Role::Menu);
        assert_eq!(
            d.visuals.widgets.inactive.fg_stroke.color,
            to_color32(c(61))
        );
        assert_eq!(
            d.visuals.widgets.noninteractive.fg_stroke.color,
            to_color32(c(61))
        );

        let d = cell(Role::List);
        assert_eq!(
            d.visuals.widgets.noninteractive.fg_stroke.color,
            to_color32(c(71))
        );

        let d = cell(Role::Link);
        assert_eq!(d.visuals.hyperlink_color, to_color32(c(81)));

        // Each keeps its role's `disabled_opacity`, and a role with none the theme's one, for
        // egui to fade it by on top of those colours (docs/platform-facts.md §2.1.6).
        let theme = unit_interval(t.colors.disabled_opacity);
        for (role, opacity) in [
            (Role::ComboBox, t.combo_box.disabled_opacity),
            (Role::Checkbox, t.checkbox.disabled_opacity),
            (Role::Input, t.input.disabled_opacity),
            (Role::Slider, t.slider.disabled_opacity),
            (Role::Switch, t.switch.disabled_opacity),
            (Role::Menu, None),
            (Role::List, None),
            (Role::Link, None),
        ] {
            assert_eq!(
                cell(role).visuals.disabled_alpha,
                opacity.map_or(theme, unit_interval),
                "{role:?}"
            );
        }
        Ok(())
    }

    /// The disabled rule on the platforms (docs/platform-facts.md §2.1.6): kde-breeze dims by
    /// its disabled colours with an opacity of 1.0, adwaita by its opacity of 0.5 with no
    /// disabled fill of its own, so each `Disabled` cell carries exactly one of the two.
    #[test]
    fn each_platform_dims_by_one_mechanism() -> TestResult {
        let kde = resolved(Preset::KdeBreeze);
        let (s, _) = build(&kde)?;
        let dis = s.cell(Role::Button, RoleVariant::Disabled);
        assert_eq!(dis.visuals.disabled_alpha, 1.0);
        assert_eq!(
            Some(dis.visuals.widgets.inactive.weak_bg_fill),
            state_fill_of(&kde.button.body(S::DISABLED), "button.body(DISABLED).fill")?,
            "kde-breeze states it"
        );

        let adw = resolved(Preset::Adwaita);
        let (s, _) = build(&adw)?;
        let normal = s.cell(Role::Button, RoleVariant::Normal);
        let dis = s.cell(Role::Button, RoleVariant::Disabled);
        assert_eq!(dis.visuals.disabled_alpha, 0.5);
        assert_eq!(
            state_fill_of(&adw.button.body(S::DISABLED), "button.body(DISABLED).fill")?,
            None
        );
        assert_eq!(
            dis.visuals.widgets.inactive.weak_bg_fill,
            normal.visuals.widgets.inactive.weak_bg_fill
        );
        assert_eq!(
            dis.visuals.widgets.inactive.fg_stroke.color,
            normal.visuals.widgets.inactive.fg_stroke.color
        );
        Ok(())
    }

    /// §6.3: with no disabled fill stated, each of the eight keeps the role's own fill for that
    /// part, its resting part's home.
    #[test]
    fn a_none_disabled_fill_copies_the_roles_own_fill() -> TestResult {
        let t = resolved(Preset::KdeBreeze);
        let mut src = sources(&t, &t, &mut Vec::new())?;
        let v = &mut src.variants;
        v.combo_box.fill = None;
        v.checkbox.fill = None;
        v.input.fill = None;
        v.slider_track = None;
        v.slider_fill = None;
        v.switch = [None, None];
        let (s, _) = build_from(&src);
        let cell = |r: Role| s.cell(r, RoleVariant::Disabled);
        let normal = |r: Role| s.cell(r, RoleVariant::Normal);
        for (drawn, own, home) in [
            (
                cell(Role::ComboBox).visuals.widgets.inactive.weak_bg_fill,
                fill_of(&t.combo_box.field(S::NONE), "combo_box.field(NONE).fill")?,
                "combo_box.field(NONE).fill",
            ),
            (
                cell(Role::Checkbox).visuals.widgets.inactive.bg_fill,
                fill_of(
                    &t.checkbox.indicator(S::NONE),
                    "checkbox.indicator(NONE).fill",
                )?,
                "checkbox.indicator(NONE).fill",
            ),
            (
                cell(Role::Slider).visuals.widgets.inactive.bg_fill,
                fill_of(&t.slider.track(S::NONE), "slider.track(NONE).fill")?,
                "slider.track(NONE).fill",
            ),
            (
                cell(Role::Slider).visuals.selection.bg_fill,
                fill_of(
                    &t.slider.active_track(S::NONE),
                    "slider.active_track(NONE).fill",
                )?,
                "slider.active_track(NONE).fill",
            ),
            (
                cell(Role::Switch).visuals.widgets.inactive.weak_bg_fill,
                fill_of(&t.switch.track(S::NONE), "switch.track(NONE).fill")?,
                "switch.track(NONE).fill",
            ),
            (
                cell(Role::Switch).visuals.selection.bg_fill,
                state_fill_of(&t.switch.track(S::CHECKED), "switch.track(CHECKED).fill")?,
                "switch.track(CHECKED).fill",
            ),
        ] {
            assert_eq!(Some(drawn), own, "{home}: kde-breeze states it");
        }
        assert_eq!(
            cell(Role::Input).visuals.text_edit_bg_color,
            fill_of(&t.input.field(S::NONE), "input.field(NONE).fill")?
        );
        for role in [Role::ComboBox, Role::Switch] {
            assert_eq!(
                cell(role).visuals.widgets.inactive.weak_bg_fill,
                normal(role).visuals.widgets.inactive.weak_bg_fill,
                "{role:?}"
            );
        }
        Ok(())
    }

    /// §6.3: a role that writes none of the disabled leaves keeps the theme's own alpha.
    #[test]
    fn every_other_role_keeps_the_themes_disabled_alpha() -> TestResult {
        let t = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::dark());
        let (s, _) = build(&t)?;
        for role in [
            Role::Tab,
            Role::Sidebar,
            Role::Toolbar,
            Role::Expander,
            Role::Card,
        ] {
            let d = s.cell(role, RoleVariant::Disabled);
            assert_eq!(
                d.visuals.disabled_alpha, s.base.visuals.disabled_alpha,
                "{role:?}"
            );
        }
        Ok(())
    }

    /// A flat button's hovered outline stated narrower than the resting one, but wider than
    /// none, is drawn at its stated width, the button then growing by the difference (the
    /// README's limits); a pressed outline stated as no width is a transparent one of the
    /// resting width.
    #[test]
    fn a_flat_buttons_narrower_state_outline_is_drawn_at_its_width() {
        use super::{FlatButton, flat_cell};
        use crate::style::line::LineAlign;
        use crate::style::states::{StateLine, Unstated};

        let mut w = Theme::Light.default_style().visuals.widgets;
        w.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::BLACK);
        let own = w.clone();
        let colour = Rgba {
            r: 255,
            g: 0,
            b: 255,
            a: 255,
        };
        let line = |width: f32, path| {
            Some(StateLine {
                color: Some(colour),
                width: Some((width, path)),
            })
        };
        let mut notes = Vec::new();
        flat_cell(
            &mut w,
            &FlatButton {
                fill: [None; 2],
                label: [None; 2],
                state_border: [line(0.5, "hovered"), line(0.0, "pressed")],
                align: LineAlign::Outside,
            },
            Unstated::Egui(&own),
            &mut notes,
        );
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(
            w.hovered.bg_stroke,
            egui::Stroke::new(0.5, to_color32(colour))
        );
        assert_eq!(
            w.active.bg_stroke,
            egui::Stroke::new(1.0, egui::Color32::TRANSPARENT)
        );
    }
}
