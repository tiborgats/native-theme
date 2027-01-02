//! The 27 `Normal` role cells (§3.4, §4.4): a copy of the base style plus the role's writes.

use egui::style::Widgets;
use egui::{FontFamily, FontId, TextStyle};

use super::base::{
    Read, Sides, button_padding_of, button_padding_of_lines, length, line_spacing, margin_of,
    opacity, radius, sanitised_size, stroke,
};
use super::cells::{CellSource, CheckboxCell, ComboBoxListCell, Outline, PanelEdge, RowLook, Text};
use super::frames::{SurfaceSource, hold_lines};
use super::push_note;
use super::states::{
    BorderEntries, BorderSource, FillField, FillSource, Layer, OpenFrom, StateLine, StateSource,
    TextSource, Unstated, state_borders, write_states_with,
};
use super::variants::mark_widths;
use crate::convert::{
    Rgba, button_padding_outside, clamp_length, padding_with_line, padding_with_lines, to_color32,
    to_corner_radius,
};
use crate::fonts::FontFamilies;
use crate::{Note, Role};

/// What a role cell is built with besides its source: the scheme, epaint's Body row (§6.15),
/// and the font definitions a stated row height is fitted on ([`fit_row_padding`]). A hover or
/// press the source leaves `None` takes egui's own treatment (0.8.0 spec §10, rule 0).
pub(crate) struct CellInput<'a> {
    pub scheme: egui::Theme,
    pub row_height: Option<f32>,
    pub defs: Option<&'a egui::FontDefinitions>,
    /// The families the atlas named for the scheme's texts (the 0.8.3 spec, E2).
    pub families: Option<&'a FontFamilies>,
}

/// A [`CellInput`] with the treatment of an unstated state resolved.
struct Cx<'a> {
    scheme: egui::Theme,
    row_height: Option<f32>,
    defs: Option<&'a egui::FontDefinitions>,
    families: Option<&'a FontFamilies>,
    scaled_up: bool,
    unstated: Unstated<'a>,
    /// How a control's hovered, pressed and open fills reach their entries.
    layer: Layer,
}

/// One role's `Normal` cell: `base` copied, then the role's writes from `src` (§3.4).
pub(crate) fn role_cell_from(
    role: Role,
    base: &egui::Style,
    src: &CellSource,
    input: &CellInput<'_>,
    notes: &mut Vec<Note>,
) -> egui::Style {
    let own = input.scheme.default_style();
    let cx = Cx {
        scheme: input.scheme,
        row_height: input.row_height,
        defs: input.defs,
        families: input.families,
        scaled_up: src.scaled_up,
        unstated: Unstated::Egui(&own.visuals.widgets),
        layer: Layer::AsGiven,
    };
    let mut s = base.clone();
    match role {
        Role::Window | Role::Card => {} // no entry, no field (§6.1): the surfaces carry them
        Role::Splitter => {}            // its three strokes are D7 (§6.9), in `derived::apply_role`
        Role::Button => button(&mut s, base, src, &cx, notes),
        Role::Input => input_role(&mut s, base, src, &cx, notes),
        Role::Checkbox => checkbox(&mut s, base, &src.checkbox, &cx, notes),
        Role::Radio => checkbox(&mut s, base, &src.radio, &cx, notes),
        Role::Menu => menu(&mut s, base, src, &cx, notes),
        Role::Tooltip => surface_text(&mut s, base, &src.tooltip, &cx, notes),
        Role::Scrollbar => scrollbar(&mut s, base, src, &cx, notes),
        Role::Slider => slider(&mut s, base, src, &cx, notes),
        Role::ProgressBar => progress_bar(&mut s, base, src, notes),
        Role::Tab => tab(&mut s, base, src, &cx, notes),
        Role::Sidebar => sidebar(&mut s, base, src, &cx, notes),
        Role::Toolbar => toolbar(&mut s, base, src, &cx, notes),
        Role::StatusBar => status_bar(&mut s, base, src, &cx, notes),
        Role::List => list(&mut s, base, src, &cx, notes),
        Role::Popover => surface_text(&mut s, base, &src.popover, &cx, notes),
        Role::Separator => separator(&mut s, base, src, notes),
        Role::Switch => switch(&mut s, base, src, &cx, notes),
        Role::Dialog => dialog(&mut s, base, src, &cx, notes),
        Role::Spinner => spinner(&mut s, src),
        Role::ComboBox => combo_box(&mut s, base, src, &cx, notes),
        Role::SegmentedControl => segmented_control(&mut s, base, src, &cx, notes),
        Role::Expander => expander(&mut s, base, src, &cx, notes),
        Role::Link => link(&mut s, src, &cx, notes),
        Role::ComboBoxList => combo_box_list(&mut s, base, src, &cx, notes),
    }
    if keeps_resting_stroke(role, src) {
        let w = &mut s.visuals.widgets;
        w.hovered.bg_stroke.color = w.inactive.bg_stroke.color;
        w.active.bg_stroke.color = w.inactive.bg_stroke.color;
    }
    crate::style::derived::apply_role(role, &mut s, src, cx.row_height, cx.unstated, notes);
    s
}

/// The roles whose cells keep their resting stroke when hovered or pressed: the button's
/// hover and focus outline is not theirs, a toolbar's or a list's buttons and the controls
/// inside a slider's or a switch's scope among them (D5; the backlog decides the others).
/// Each passes `border: None` to `write_states`. A toolbar whose theme states its
/// buttons' outline (`toolbar.button(HOVER).stroke.color`) keeps the one `toolbar`
/// writes (D7).
fn keeps_resting_stroke(role: Role, src: &CellSource) -> bool {
    match role {
        Role::Toolbar => src.toolbar.button_border.iter().all(Option::is_none),
        Role::Scrollbar
        | Role::Slider
        | Role::Sidebar
        | Role::StatusBar
        | Role::List
        | Role::Switch => true,
        _ => false,
    }
}

/// B3 (§8.5): the role's font size on `override_font_id`, in `Proportional` or the family
/// the atlas named for the text whose size it is (the 0.8.3 spec, E2); a size that is not a
/// positive normal `f32` writes no override and is reported.
/// The size is already scaled by the text scale; an unstated one writes nothing.
fn override_font(s: &mut egui::Style, size: Read<f32>, cx: &Cx<'_>, notes: &mut Vec<Note>) {
    let Some((scaled, path)) = size else {
        return;
    };
    if scaled.is_normal() && scaled > 0.0 {
        let family = FontFamilies::of(cx.families, path, &FontFamily::Proportional);
        s.override_font_id = Some(FontId::new(scaled, family));
    } else {
        push_note(notes, Note::ValueSanitised { path });
    }
}

/// A role's font size, already scaled, into one `text_styles` slot (§8.5's rule over the
/// base's value there), with the family of the text whose size it is (the 0.8.3 spec, E2;
/// [`FontFamilies::of`]); an unstated one writes nothing.
fn slot_size(
    s: &mut egui::Style,
    slot: TextStyle,
    size: Read<f32>,
    own: &egui::Style,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    if let (Some(font), Some(own_font), Some((size, path))) = (
        s.text_styles.get_mut(&slot),
        own.text_styles.get(&slot),
        size,
    ) {
        font.size = sanitised_size(path, size, own_font.size, notes);
        font.family = FontFamilies::of(cx.families, path, &font.family);
    }
}

/// A length sink written where `read` is stated, over `own`.
fn set_length(sink: &mut f32, read: Read<f32>, own: f32, notes: &mut Vec<Note>) {
    if let Some((v, path)) = read {
        *sink = length(path, v, own, notes);
    }
}

/// `disabled_alpha` where `read` is stated.
fn set_opacity(s: &mut egui::Style, read: Read<f32>, own: &egui::Style, notes: &mut Vec<Note>) {
    if let Some((v, path)) = read {
        s.visuals.disabled_alpha = opacity(path, v, own.visuals.disabled_alpha, notes);
    }
}

/// A colour sink written where `c` is stated.
fn set_color(sink: &mut egui::Color32, c: Option<Rgba>) {
    if let Some(c) = c {
        *sink = to_color32(c);
    }
}

/// The selected look `button_style` reads (§6.2): `selection.bg_fill` and its text colour.
fn set_selection(s: &mut egui::Style, fill: Option<Rgba>, text: Option<Rgba>) {
    set_color(&mut s.visuals.selection.bg_fill, fill);
    set_color(&mut s.visuals.selection.stroke.color, text);
}

/// `Spacing::button_padding` from a widget's padding and its outline's width, over the base's.
fn padding_of(
    sides: &Sides,
    outline: &Outline,
    own: &egui::Style,
    notes: &mut Vec<Note>,
) -> egui::Vec2 {
    button_padding_of(
        sides.paths,
        sides.values,
        outline.edge.width,
        own.spacing.button_padding,
        notes,
    )
}

/// A border into every entry.
fn border_all(outline: &Outline) -> Option<BorderSource> {
    Some(BorderSource {
        border: outline.edge,
        paths: outline.paths,
        entries: BorderEntries::All,
        align: outline.align,
    })
}

/// A row height the theme may leave unstated — `menu.item(NONE).max_size[1]`,
/// `list.row(NONE).min_size[1]`, `toolbar.bar(NONE).min_size[1]`, the three `soft_option` claimants of `interact_size.y` (§1.3, §5.11) —
/// into the cell's `interact_size.y`: stated, its length; unstated, egui's own value for the
/// scheme (`Theme::default_style`, which the base style starts from), so egui's own value
/// stands as §2 *Unstated sizes* promises. A cell is a copy of the base style, whose
/// `interact_size.y` is `button.body(NONE).min_size[1]` (§5.9), and leaving that there would make a row
/// the platform sizes to its content (`docs/platform-facts.md` §2.6, §2.13, §2.15) at least a
/// push button tall. The toolbar's stated height is §6.10's, written after this. A stated menu
/// or list row height is a row's least height to egui, so the cell's vertical padding is fitted
/// to it once the cell's font is written ([`fit_row_padding`]). The menu's `min_row_height`, a
/// least height the row grows past, goes into `interact_size.y` in its place where
/// `menu.item(NONE).max_size[1]` is unstated (`menu`), and fits no padding.
fn row_height(s: &mut egui::Style, v: Read<f32>, cx: &Cx<'_>, notes: &mut Vec<Note>) {
    let own = cx.scheme.default_style().spacing.interact_size.y;
    s.spacing.interact_size.y = v.map_or(own, |(v, path)| length(path, v, own, notes));
}

/// A stated row height (`menu.item(NONE).max_size[1]`, `list.row(NONE).min_size[1]`,
/// `expander.header(NONE).min_size[1]`) as the
/// drawn height of a one-line row at a text scale of 1 or less (not the menu's
/// `min_row_height`, a least height, which egui's `Button` takes as it is), as gpui
/// (`geometry::with_height_rule`'s fixed `h`, `geometry::accordion_title`'s) and iced
/// (`Length::Fixed`) draw it. egui's `Button` takes `interact_size.y`, where [`row_height`]
/// writes the stated height, as its least height and grows to its label and vertical padding
/// (`egui/src/widgets/button.rs:306-309`, `src/atomics/atom_layout.rs:409`), and its
/// `CollapsingHeader` its header the same way (`egui/src/containers/collapsing_header.rs:531-532`),
/// so the cell's vertical `button_padding` is narrowed until a one-line label in the cell's
/// `slot` font (Body for a menu or list row, Button for the header's title) — epaint's row at
/// that size (`fonts::body_row_height`) and `extra_text_line_spacing`
/// (`egui/src/widget_text.rs:775-776`) — fits the stated height with it: floored to whole
/// points, as egui rounds the margin (`epaint/src/margin.rs:115-119`), and never widened. A
/// stated height that is not finite fits nothing, as `interact_size.y` keeps egui's own there.
/// A row that already fits is unchanged: egui centres the label in the room the height leaves
/// (`atom_layout.rs:599`, `:619`; `collapsing_header.rs:536-539`). Where the label alone is
/// taller than the stated height the padding goes to 0 and the row is the label's height. Above
/// a text scale of 1 the theme's padding stands: the row grows past the stated height to hold
/// its scaled text, as gpui's menu and list rows do (`min_h`), and keeps its padding round it.
/// The same fit as the widgets crate's segmented control (`native-theme-egui-widgets`
/// `segmented_control.rs`, `fit_height`).
fn fit_row_padding(s: &mut egui::Style, stated: Read<f32>, slot: TextStyle, cx: &Cx<'_>) {
    let (Some(_), Some(defs)) = (stated.filter(|(h, _)| h.is_finite()), cx.defs) else {
        return;
    };
    if cx.scaled_up {
        return;
    }
    let Some(font) = s.text_styles.get(&slot) else {
        return;
    };
    let Some(row) = FontFamilies::row_height(cx.families, defs, font) else {
        return;
    };
    // `interact_size.y` holds the stated height as `row_height` wrote it, sanitised
    let label = row + s.spacing.extra_text_line_spacing;
    let fit = ((s.spacing.interact_size.y - label) / 2.0).floor().max(0.0);
    if fit.is_finite() && fit < s.spacing.button_padding.y {
        s.spacing.button_padding.y = fit;
    }
}

/// A role's text colour in all five entries (the roles §6.1 names that state a text colour)
/// and the hovered and pressed colours the theme states, an unstated one what [`Unstated`]
/// gives. With none stated, the entries keep theirs.
fn text_states(idle: Option<Rgba>, [hover, active]: [Option<Rgba>; 2]) -> Option<TextSource> {
    (idle.is_some() || hover.is_some() || active.is_some()).then_some(TextSource {
        idle,
        hover,
        active,
        in_noninteractive: true,
    })
}

/// A panel role's border: the separator line `noninteractive.bg_stroke` strokes
/// (`egui/src/containers/panel.rs:911`), and no radius, which is the `Surface::Panel`
/// frame's (§5.6, §6.1); each of colour and width where stated.
fn panel_edge(s: &mut egui::Style, own: &egui::Style, edge: &PanelEdge, notes: &mut Vec<Note>) {
    let own_line = own.visuals.widgets.noninteractive.bg_stroke;
    let line = &mut s.visuals.widgets.noninteractive.bg_stroke;
    if let Some((width, path)) = edge.width {
        line.width = stroke(path, own_line, own_line.color, width, notes).width;
    }
    set_color(&mut line.color, edge.color);
}

fn button(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let b = &src.button;
    let st = &b.states;
    let [idle, hover, active] = st.fill;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle,
                hover,
                active,
                layer: cx.layer,
            }),
            text: Some(TextSource {
                idle: st.label[0],
                hover: st.label[1],
                active: b.pressed_label,
                in_noninteractive: true, // `button.label(NONE).color` → {noninteractive,inactive,open} «Button» (§5.3)
            }),
            border: Some(BorderSource {
                border: st.border,
                paths: st.border_paths,
                align: st.align,
                entries: BorderEntries::All, // the `{5}` rows
            }),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // the hovered and the focused button's border, as the base writes them (`base_style`)
    state_borders(
        &mut s.visuals.widgets,
        st.state_border,
        st.align,
        Some(FillField::Weak),
        cx.unstated,
        notes,
    );
    // the selected (primary) button: `button_style` reads `selection.*` regardless of state (§6.2)
    set_selection(s, b.primary_fill, b.primary_text);
    set_length(
        &mut s.spacing.interact_size.y,
        b.min_height,
        own.spacing.interact_size.y,
        notes,
    );
    set_length(
        &mut s.spacing.icon_spacing,
        b.icon_gap,
        own.spacing.icon_spacing,
        notes,
    );
    s.spacing.button_padding = button_padding_of(
        b.padding.paths,
        b.padding.values,
        st.border.width,
        own.spacing.button_padding,
        notes,
    );
    set_opacity(s, b.disabled_opacity, own, notes);
    override_font(s, b.size, cx, notes);
}

fn menu(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let m = &src.menu;
    // egui's own menu look first (§3.4): item padding vec2(2.0, 0.0), no item outlines, a
    // transparent resting item (`egui/src/containers/menu.rs:22-29`)
    egui::containers::menu::menu_style(s);
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: None, // menu_style's transparent item stands: no resting fill leaf (§6.1)
                hover: m.hover_fill,
                active: None,          // copies hovered
                layer: Layer::AsGiven, // a row highlight over the menu's own frame (C17)
            }),
            text: Some(TextSource {
                idle: m.text[0],
                hover: m.text[1],
                active: None,
                in_noninteractive: true, // `menu.item_label(NONE).color` → {noninteractive,inactive}
            }),
            border: Some(BorderSource {
                border: m.outline.edge,
                paths: m.outline.paths,
                align: m.outline.align,
                entries: BorderEntries::Interactive, // the item's outline; nothing into the frame's
            }),
            // `active` copies `hovered`, so `menu.item(PRESSED).fill` and
            // `menu.item_label(PRESSED).color` are not drawn: egui draws a focused widget in `active`
            // (egui-0.37.0/src/widget_style/mod.rs:212-222) and moves the focus along a menu's
            // items with the arrow keys (src/containers/menu.rs:233-288), where Breeze's pressed
            // look would stay on every keyboard-selected item (S6)
            open: OpenFrom::Hovered, // the open item stays highlighted (`menu.rs:382-384`)
        },
        cx.unstated,
        notes,
    );
    // S6 whatever the theme states of the pressed item: `active` is the hover look, not
    // egui's own pressed one, which a keyboard-selected item would show
    let w = &mut s.visuals.widgets;
    w.active.weak_bg_fill = w.hovered.weak_bg_fill;
    w.active.fg_stroke.color = w.hovered.fg_stroke.color;
    // E1: the base's `window_stroke.width` is `layout.border_width`, sanitised; egui lays
    // the stroke inside the padding (egui-0.37.0/src/theme/default_style.rs:68-71): nothing moves.
    // Unstated, the item keeps its resting outline in every state: egui's own menu entries
    // (`menu_style`) stroke no item in any state, so rule 0 keeps the rest (0.8.0 spec §10); a
    // stated width is laid over, an unstated one the window stroke's
    if let Some(StateLine {
        color: Some(c),
        width,
    }) = m.hover_border
    {
        let frame = own.visuals.window_stroke;
        let line = match width {
            Some((w, path)) => stroke(path, frame, to_color32(c), w, notes),
            None => egui::Stroke::new(frame.width, to_color32(c)),
        };
        let w = &mut s.visuals.widgets;
        (w.hovered.bg_stroke, w.open.bg_stroke) = (line, line); // open: a submenu shown, S4
        w.active.bg_stroke = line; // `active` stays the hover look (S6)
    }
    // E3: `menu_bar_titles` keeps the cell's padding on a non-finite bar side; reported here,
    // where the atlas is built
    for (side, path) in m.bar_padding.into_iter().flatten() {
        if !side.is_finite() {
            push_note(notes, Note::ValueSanitised { path });
        }
    }
    set_color(
        &mut s.visuals.widgets.noninteractive.bg_stroke.color,
        m.separator,
    ); // `separator_style` (§5.2)
    // egui's `Button::shortcut_text` draws its text weak (egui-0.37.0/src/widgets/button.rs:253-260):
    // one weak colour for the scope, so other weak text inside the menu takes it too
    if let Some(c) = m.shortcut {
        s.visuals.weak_text_color = Some(to_color32(c));
    }
    // the item padding over menu_style's vec2(2.0, 0.0), the unstated side's target (§5.2)
    let after_menu_style = s.spacing.button_padding;
    s.spacing.button_padding = button_padding_of(
        m.padding.paths,
        m.padding.values,
        m.outline.edge.width,
        after_menu_style,
        notes,
    );
    // E4: egui has one `button_padding.x` for both sides of an item: `menu.item(NONE).padding.left`
    // where stated, the shortcut and a submenu's arrow then that far from the right edge too
    // (README, *Limits*); else the pair's mean
    let [top, right, bottom, left] = m.padding.values;
    let items = [top, left.filter(|v| v.is_finite()).or(right), bottom, left];
    let items = match m.outline.edge.width {
        Some(width) => padding_with_line(items, width),
        None => padding_with_line(items, 0.0),
    };
    s.spacing.button_padding.x = button_padding_outside(after_menu_style, items).x;
    // E4: a stated row height is drawn exactly and wins (S2); else a least height, which egui's
    // Button grows past (egui-0.37.0/src/theme/default_style.rs:97-101,
    // src/widgets/button.rs:351); else egui's own
    match (m.row_height, m.min_row_height) {
        (None, Some((least, path))) => {
            s.spacing.interact_size.y = length(
                path,
                least,
                cx.scheme.default_style().spacing.interact_size.y,
                notes,
            );
        }
        (_, least) => {
            // a non-finite least height is reported though the row height wins over it
            if let Some((v, path)) = least
                && !v.is_finite()
            {
                push_note(notes, Note::ValueSanitised { path });
            }
            row_height(s, m.row_height, cx, notes);
        }
    }
    // E4: the panel's inset of its items, where egui frames a menu's popup: `MenuConfig::style`
    // styles a menu's and a submenu's popup (egui-0.37.0/src/containers/menu.rs:457, :714), and
    // `Popup::show` frames it with `Frame::popup`, whose inner margin is `spacing.menu_margin`
    // (src/containers/popup.rs:650-651, src/containers/frame.rs:214-220). Physical sides, as
    // every egui frame pads, in a right-to-left layout too.
    popup_frame(s, own, &m.frame, notes);
    set_length(
        &mut s.spacing.icon_spacing,
        m.icon_gap,
        own.spacing.icon_spacing,
        notes,
    );
    slot_size(s, TextStyle::Body, m.size, own, cx, notes); // items read Body (B3)
    fit_row_padding(s, m.row_height, TextStyle::Body, cx);
}

/// The 0.8.3 spec's E3: the frame `Popup::show` draws round a popup shown in this cell's style,
/// `Frame::popup` (egui-0.38.0/src/containers/popup.rs, `Popup::show`;
/// src/containers/frame.rs, `Frame::popup`), from `frame`: the line's colour and width into
/// `window_stroke`, the corners into `menu_corner_radius`, the padding into `menu_margin`;
/// each where stated, the base style's otherwise. Where the line is stated side by side
/// ([`SurfaceSource::lines`]), egui strokes none and the margin holds each side's line, as a
/// surface's frame: the install plugin draws them by the popup's carrier
/// (`shadow::carrier::Carriers::carry_popup`). The fill and the shadow stay the base style's
/// `window_fill` and `popup_shadow`, which `menu.panel(NONE)` already writes.
fn popup_frame(
    s: &mut egui::Style,
    own: &egui::Style,
    frame: &SurfaceSource,
    notes: &mut Vec<Note>,
) {
    let v = &mut s.visuals;
    if let Some((w, path)) = frame.width {
        v.window_stroke.width = length(path, w, own.visuals.window_stroke.width, notes);
    }
    if let Some(c) = frame.stroke {
        v.window_stroke.color = to_color32(c); // as the base style writes it (§5.1)
    }
    if let Some((r, path)) = frame.radius {
        v.menu_corner_radius = radius(path, own.visuals.menu_corner_radius, r, notes);
    }
    s.spacing.menu_margin = margin_of(
        frame.padding.paths,
        own.spacing.menu_margin,
        frame.padding.values,
        notes,
    );
    if frame.lines.is_some() {
        s.visuals.window_stroke = egui::Stroke::NONE;
        hold_lines(&mut s.spacing.menu_margin, frame, notes);
    }
}

/// E3: a menu bar's titles over the `Role::Menu` cell ([`ThemeAtlas::menu_bar_modifier`]).
/// Where the theme states any look of a title in any state (`MenuCell::bar_own`; kde-breeze),
/// what it leaves unstated is egui's own: a menu bar's of egui's `menu_style` in the base style,
/// so that a colour the system's reader could not read is not hidden by the menu row's. Where it
/// states none, the titles are the cell's, the menu rows' look. A title's line under the pointer
/// and open is `menu_bar.item(HOVER)`'s and `menu_bar.item(OPEN)`'s stroke where a rule states it
/// (`hovered` and `active` the hovered one's), else egui's own menu bar's, none (egui-0.38.0
/// `src/containers/menu.rs`, `menu_style`), never the menu item's outline (E1) the cell holds. A
/// title at rest, `inactive`, takes `menu_bar.item_label(NONE).color`. `hovered` and `active`
/// (also egui's keyboard-focused state, which stays on a closed title, S6) take
/// `menu_bar.item(HOVER).fill` and `menu_bar.item_label(HOVER).color`, `open`
/// `menu_bar.item(OPEN).fill` and `menu_bar.item_label(OPEN).color`, all four
/// `menu_bar.item(NONE)`'s corners; the title's padding is `menu_bar.item(NONE)`'s left and top
/// padding, a finite side through [`clamp_length`] (a title has no line); a non-finite side keeps
/// the cell's padding and is reported when the atlas is built (`menu`). Each where stated.
///
/// [`ThemeAtlas::menu_bar_modifier`]: crate::ThemeAtlas::menu_bar_modifier
pub(crate) fn menu_bar_titles(m: &MenuBarTitles, s: &mut egui::Style) {
    let w = &mut s.visuals.widgets;
    if let Some(own) = m.own {
        [w.inactive, w.hovered, w.active, w.open] = own;
    }
    if let Some(radius) = m.radius {
        for e in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            e.corner_radius = to_corner_radius(e.corner_radius, radius);
        }
    }
    let [hover_line, open_line] = m.line;
    for (e, line) in [
        (&mut w.hovered, hover_line),
        (&mut w.active, hover_line),
        (&mut w.open, open_line),
    ] {
        e.bg_stroke = line.unwrap_or(egui::Stroke::NONE);
    }
    if let Some(text) = m.rest_text {
        w.inactive.fg_stroke.color = to_color32(text);
    }
    let [hover_fill, open_fill] = m.fill.map(|c| c.map(to_color32));
    let [hover_text, open_text] = m.text.map(|c| c.map(to_color32));
    for (e, fill, text) in [
        (&mut w.hovered, hover_fill, hover_text),
        (&mut w.active, hover_fill, hover_text),
        (&mut w.open, open_fill, open_text),
    ] {
        if let Some(fill) = fill {
            e.weak_bg_fill = fill;
        }
        if let Some(text) = text {
            e.fg_stroke.color = text;
        }
    }
    let [x, y] = m.padding;
    let padding = &mut s.spacing.button_padding;
    if let Some(x) = x.filter(|x| x.is_finite()) {
        padding.x = clamp_length(x);
    }
    if let Some(y) = y.filter(|y| y.is_finite()) {
        padding.y = clamp_length(y);
    }
}

/// What [`menu_bar_titles`] writes, kept with a scheme's compiled styles: the titles' fill and
/// text under the pointer and open, their text at rest, their corners, and their horizontal and
/// vertical padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MenuBarTitles {
    /// egui's own titles at rest, hovered, pressed and open, which the stated values are laid
    /// over, where the theme states any look of a title; `None`: over the cell's.
    pub own: Option<[egui::style::WidgetVisuals; 4]>,
    pub radius: Option<f32>,
    pub fill: [Option<Rgba>; 2],
    pub text: [Option<Rgba>; 2],
    pub rest_text: Option<Rgba>,
    pub line: [Option<egui::Stroke>; 2],
    pub padding: [Option<f32>; 2],
}

impl MenuBarTitles {
    /// The titles of a menu cell's reads: a stated line's colour, transparent for one stated as
    /// none, at its stated width, a finite one through [`clamp_length`], else egui's own hovered
    /// widget's line width (`Visuals::default`); egui's own titles those of `base`, the base
    /// style.
    pub(crate) fn of(m: &super::cells::MenuCell, base: &egui::Style) -> Self {
        let titles = m.bar_own.then(|| {
            let mut style = base.clone();
            egui::containers::menu::menu_style(&mut style);
            let w = &style.visuals.widgets;
            [w.inactive, w.hovered, w.active, w.open]
        });
        let own = egui::Visuals::default().widgets.hovered.bg_stroke.width;
        let line = |line: Option<super::states::StateLine>| {
            let line = line?;
            let color = line.color?;
            let width = line
                .width
                .map(|(w, _)| w)
                .filter(|w| w.is_finite())
                .map_or(own, clamp_length);
            Some(egui::Stroke::new(width, to_color32(color)))
        };
        Self {
            own: titles,
            radius: m.bar_radius,
            fill: m.bar_fill,
            text: m.bar_text,
            rest_text: m.bar_rest_text,
            line: m.bar_line.map(line),
            padding: m.bar_padding.map(|side| side.map(|(v, _)| v)),
        }
    }
}

fn input_role(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let i = &src.input;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: None,
            text: text_states(i.text[0], [i.text[1], i.text[2]]),
            border: border_all(&i.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // the hovered and pressed field's border (§6.4: `None` copies `border.color`)
    state_borders(
        &mut s.visuals.widgets,
        i.state_border,
        i.outline.align,
        None,
        cx.unstated,
        notes,
    );
    if let Some(c) = i.placeholder {
        s.visuals.weak_text_color = Some(to_color32(c));
    }
    set_selection(s, i.selection, i.selection_text);
    s.spacing.button_padding = padding_of(&i.padding, &i.outline, own, notes);
    slot_size(s, TextStyle::Body, i.size, own, cx, notes);
    field_line(s, i.line, cx, notes);
    field_height(s, cx);
    set_opacity(s, i.disabled_opacity, own, notes);
}

/// The field's vertical room. Its padding above and below the text is at least half of what its
/// line leaves of the least height (`interact_size.y`), floored to the whole points egui pads by:
/// egui lays a field's text at the top of its box (`TextEditStyle`, `align2`, egui 0.38.1
/// `src/theme/default_style.rs`), where a theme that states a small padding or none (adwaita)
/// and a least height has it in the middle. And where the field's line is spaced, the least height
/// is at least the field's, its line and its padding: a `DragValue` at rest is a button whose text
/// has no line spacing, and would be less high than the field it turns into at a click. Nothing
/// where no row is measured.
fn field_height(s: &mut egui::Style, cx: &Cx<'_>) {
    let Some(row) = body_row(s, cx) else {
        return;
    };
    let line = row + s.spacing.extra_text_line_spacing;
    let room = clamp_length(((s.spacing.interact_size.y - line) / 2.0).floor());
    s.spacing.button_padding.y = s.spacing.button_padding.y.max(room);
    if s.spacing.extra_text_line_spacing > 0.0 {
        let height = (line + 2.0 * s.spacing.button_padding.y.round()).ceil();
        s.spacing.interact_size.y = s.spacing.interact_size.y.max(clamp_length(height));
    }
}

/// The row epaint lays a text in the cell's Body font in, without line spacing; `None` where none
/// is measured.
fn body_row(s: &egui::Style, cx: &Cx<'_>) -> Option<f32> {
    let font = s.text_styles.get(&TextStyle::Body)?;
    FontFamilies::row_height(cx.families, cx.defs?, font)
}

/// The field's own line box where the theme states one (`input.text(NONE).line_height`), in
/// place of the body's: Qt lays a `QLineEdit`'s and a `QSpinBox`'s text at the font height, not
/// the text line (kde-more.md K174, K253), so its height follows the field's line. Written as the
/// base writes the body's (§6.15), the line less epaint's row of the cell's Body font, floored at
/// `0.0`; a stated line that is not finite writes `0.0`, as the base style does for the body's,
/// and is noted (`Note::ValueSanitised`). The body's spacing stays where the theme states no
/// field line or no row is measured.
fn field_line(s: &mut egui::Style, line: Read<f32>, cx: &Cx<'_>, notes: &mut Vec<Note>) {
    let (Some((line, path)), Some(row)) = (line, body_row(s, cx)) else {
        return;
    };
    if !line.is_finite() {
        push_note(notes, Note::ValueSanitised { path });
    }
    s.spacing.extra_text_line_spacing = line_spacing(line, 1.0, Some(row));
}

/// The check box's cell, and the radio button's: egui draws the circle from the fields it draws
/// the box from.
fn checkbox(
    s: &mut egui::Style,
    own: &egui::Style,
    k: &CheckboxCell,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Bg,
                idle: k.fill[0],
                hover: k.fill[1],
                active: k.fill[2],
                layer: cx.layer,
            }),
            text: text_states(k.mark[0], [k.mark[1], k.mark[2]]), // the check mark is `fg_stroke` (§5.3)
            border: border_all(&k.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // the hovered and pressed box's outline where stated (§6.4: `None` keeps the unchecked
    // border `write_states` copied); `active` is also egui's keyboard-focused state, so a box
    // reached by Tab shows the hover outline, which Breeze draws under the pointer only
    state_borders(
        &mut s.visuals.widgets,
        k.state_border,
        k.outline.align,
        Some(FillField::Bg),
        cx.unstated,
        notes,
    );
    // The check mark is a line in the state's `fg_stroke` (`egui/src/widgets/checkbox.rs:151-158`,
    // `check_stroke` from `widget_style.rs:131`, `:188`), so its width is the stroke width, under
    // the pointer and pressed the width the theme states for the state, else what `unstated`
    // gives for the width at rest (§6.1); the radio's dot takes only the stroke's colour
    // (`radio_button.rs:97-103`).
    let [rest, hover, press] = k.mark_width;
    let rest =
        rest.map(|(v, path)| length(path, v, own.visuals.widgets.inactive.fg_stroke.width, notes));
    mark_widths(
        &mut s.visuals.widgets,
        rest,
        [hover, press],
        cx.unstated,
        notes,
    );
    if let Some(c) = k.label.color {
        s.visuals.override_text_color = Some(to_color32(c)); // the label (B4)
    }
    override_font(s, k.label.size, cx, notes);
    if let Some((v, path)) = k.indicator {
        s.spacing.icon_width = length(path, v, own.spacing.icon_width, notes);
    }
    // The row: `Checkbox` and `RadioButton` take their minimum size from
    // `Vec2::splat(interact_size.y)` (`widgets/checkbox.rs:85`, `widgets/radio_button.rs:54`),
    // which the base style fills from `button.body(NONE).min_size[1]`, and lay the label with no
    // margin of their own. The container states the row (K824): its least height, and its
    // padding above and below round the label's line, so `interact_size.y` is the larger of the
    // two and the row grows round a taller label as egui lays it out. Unstated, the indicator's
    // stated width, as in 0.8.2 (the windows and macos presets); where that is unstated too,
    // egui's own, `Spacing::default().interact_size.y` (egui-0.38.0 `src/style/spacing.rs`),
    // never a button's height.
    let indicator = k.indicator.map(|_| s.spacing.icon_width);
    s.spacing.interact_size.y = check_row(s, k, cx, notes)
        .or(indicator)
        .unwrap_or(egui::style::Spacing::default().interact_size.y);
    set_length(
        &mut s.spacing.icon_spacing,
        k.label_gap,
        own.spacing.icon_spacing,
        notes,
    );
    set_opacity(s, k.disabled_opacity, own, notes);
}

/// A check box's or radio button's row as its container states it: the least height, and the
/// label's line (epaint's row in the cell's label font, the Body slot where the theme states no
/// size, and `extra_text_line_spacing`, as [`fit_row_padding`] measures it) with the padding
/// above and below; the larger of what is stated, `None` where neither is.
fn check_row(s: &egui::Style, k: &CheckboxCell, cx: &Cx<'_>, notes: &mut Vec<Note>) -> Option<f32> {
    let own = egui::style::Spacing::default().interact_size.y;
    let least = k.row.map(|(v, path)| length(path, v, own, notes));
    let around = match (k.row_padding, cx.defs) {
        ([Some((top, top_path)), Some((bottom, bottom_path))], Some(defs)) => {
            let font = s
                .override_font_id
                .clone()
                .or_else(|| s.text_styles.get(&TextStyle::Body).cloned());
            font.and_then(|font| FontFamilies::row_height(cx.families, defs, &font))
                .map(|line| {
                    line + s.spacing.extra_text_line_spacing
                        + length(top_path, top, 0.0, notes)
                        + length(bottom_path, bottom, 0.0, notes)
                })
        }
        _ => None,
    };
    match (least, around) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

/// A surface role's text (§6.1): `noninteractive`'s colour and the Body size.
fn surface_text(
    s: &mut egui::Style,
    own: &egui::Style,
    text: &Text,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    set_color(
        &mut s.visuals.widgets.noninteractive.fg_stroke.color,
        text.color,
    );
    slot_size(s, TextStyle::Body, text.size, own, cx, notes);
}

fn dialog(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let d = &src.dialog;
    surface_text(s, own, &d.body, cx, notes);
    slot_size(s, TextStyle::Heading, d.title_size, own, cx, notes);
    set_length(
        &mut s.spacing.item_spacing.x,
        d.button_gap,
        own.spacing.item_spacing.x,
        notes,
    );
}

fn scrollbar(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let sb = &src.scrollbar;
    // the base's own rows again, in the cell (§5.5, §5.9)
    set_color(&mut s.visuals.extreme_bg_color, sb.track);
    let [idle, hover, _] = sb.thumb;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Bg,
                idle,
                hover,
                active: None, // the pressed thumb is D5 (§6.9), in `derived::apply_role`
                layer: Layer::AsGiven,
            }),
            text: None,
            border: None,
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    set_length(
        &mut s.spacing.scroll.handle_min_length,
        sb.min_thumb,
        own.spacing.scroll.handle_min_length,
        notes,
    );
    if let Some(fade) = sb.transition {
        s.animation_time = fade.duration;
        s.hover_highlight.delay = fade.delay;
        if let Some(easing) = fade.easing {
            s.hover_highlight.easing = easing;
        }
    }
}

fn slider(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let sl = &src.slider;
    set_color(&mut s.visuals.selection.bg_fill, sl.fill); // `slider_trailing_fill` is already on (§5.9)
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Bg,
                idle: sl.track, // I1: the rail
                hover: None,    // the hovered and pressed handle: D6 (§6.9), `derived::apply_role`
                active: None,
                layer: Layer::AsGiven,
            }),
            text: None,
            border: None,
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    if sl.radius.is_none_or(|(r, _)| !r.is_finite()) {
        // the rail's radius unstated, or not finite (`derived::slider_rail_radius` then keeps
        // the sink's value): egui's own, not the base style's button corners (§6.8); in every
        // state, as egui draws the box of the slider's number in the state's
        let own = cx.scheme.default_style().visuals.widgets;
        let w = &mut s.visuals.widgets;
        w.inactive.corner_radius = own.inactive.corner_radius;
        w.hovered.corner_radius = own.hovered.corner_radius;
        w.active.corner_radius = own.active.corner_radius;
        w.open.corner_radius = own.open.corner_radius;
    }
    // the line spacing of the body is a field's too, and the box of the slider's number, a button
    // at rest, whose text has none, would grow by it at a click and move what lies under it
    s.spacing.extra_text_line_spacing = 0.0;
    // that box has the push button's least height by its padding, in whole points as a field
    // pads: `interact_size.y` becomes the rail's own (`derived::slider_geometry`)
    if let Some(row) = body_row(s, cx) {
        let room = clamp_length(((s.spacing.interact_size.y - row) / 2.0).ceil());
        s.spacing.button_padding.y = s.spacing.button_padding.y.max(room);
    }
    set_opacity(s, sl.disabled_opacity, own, notes);
}

fn progress_bar(s: &mut egui::Style, own: &egui::Style, src: &CellSource, notes: &mut Vec<Note>) {
    let p = &src.progress_bar;
    set_color(&mut s.visuals.selection.bg_fill, p.fill);
    set_color(&mut s.visuals.extreme_bg_color, p.track);
    set_length(
        &mut s.spacing.interact_size.y,
        p.height,
        own.spacing.interact_size.y,
        notes,
    );
    set_length(
        &mut s.spacing.item_spacing.x,
        p.gap,
        own.spacing.item_spacing.x,
        notes,
    );
}

/// A role's hovered and pressed outline over its fill (`weak_bg_fill`), each property apart, as
/// [`state_borders`] writes it, except that a property the role states at none of rest, hover
/// and press keeps the base's in both entries (M4.E2c); one it states at any of them is
/// [`state_borders`]' in both, an unstated state's by rule 0.
fn role_state_borders(
    widgets: &mut Widgets,
    lines: [Option<StateLine>; 2],
    outline: &Outline,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    let base = [widgets.hovered.bg_stroke, widgets.active.bg_stroke];
    state_borders(
        widgets,
        lines,
        outline.align,
        Some(FillField::Weak),
        unstated,
        notes,
    );
    let lines = lines.map(Option::unwrap_or_default);
    let no_color = outline.edge.color.is_none() && lines.iter().all(|l| l.color.is_none());
    let no_width = outline.edge.width.is_none() && lines.iter().all(|l| l.width.is_none());
    let entries = [&mut widgets.hovered, &mut widgets.active];
    for (entry, base) in entries.into_iter().zip(base) {
        if no_color {
            entry.bg_stroke.color = base.color;
        }
        if no_width {
            entry.bg_stroke.width = base.width;
        }
    }
}

fn tab(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let tb = &src.tab;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: tb.fill[0],
                hover: tb.fill[1],
                active: tb.fill[2],
                // a row highlight (C17): it replaces the idle tab's fill and lies over the tab
                // bar, as Breeze paints it (docs/platform-facts.md §2.11, `background_color`)
                layer: Layer::AsGiven,
            }),
            text: Some(TextSource {
                idle: tb.text[0],
                hover: tb.text[1],
                active: tb.text[2],
                in_noninteractive: true,
            }),
            border: border_all(&tb.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // a tab is drawn as a button (§6.2): its hovered and pressed outline as the button's
    role_state_borders(
        &mut s.visuals.widgets,
        tb.state_border,
        &tb.outline,
        cx.unstated,
        notes,
    );
    // the selected tab: `button_style` reads `selection.*` (§6.2)
    set_selection(s, tb.selected_fill, tb.selected_text);
    set_color(&mut s.visuals.panel_fill, tb.bar_fill);
    set_length(
        &mut s.spacing.interact_size.y,
        tb.min_height,
        own.spacing.interact_size.y,
        notes,
    );
    // the space between neighbouring tabs, which a tab row lays out in the scope
    set_length(
        &mut s.spacing.item_spacing.x,
        tb.item_gap,
        own.spacing.item_spacing.x,
        notes,
    );
    // every tab keeps the room of the selected tab's line: its padding counts from that line's
    // inner edge, side by side, so a label does not move when its tab is chosen (S §2,
    // `TabWidget`; kde-more.md K252: 8 from the sides under kde-breeze)
    s.spacing.button_padding = button_padding_of_lines(
        tb.padding.paths,
        tb.padding.values,
        tb.selected_line,
        own.spacing.button_padding,
        notes,
    );
    tab_height(s, tb, notes);
    slot_size(s, TextStyle::Body, tb.size, own, cx, notes);
}

/// The tab's height where the theme states its label's line (`tab.label(NONE).line_height`) and
/// the padding above and below it (`tab.tab(NONE).padding.top`, `.bottom`, each counted from the
/// inner edge of the selected tab's line on its side, S §2): the line and that room, at least the
/// least height
/// `interact_size.y` already holds (kde-breeze: max(30, F + 8), F the font height, the label's
/// line centred in it, kde-more.md K252). egui pads a button by whole points (`Margin::from`,
/// epaint 0.38.0 `margin.rs`) and lays a text row on whole device pixels, up to a device pixel
/// taller than its line, so the stated padding as it is would make the tab taller: the height is
/// written as the tab's least one, which egui centres the label in (`AtomLayout`), and the
/// vertical padding half a point less than the stated one, floored, which leaves that room. A
/// stated line that is not finite is noted and leaves the padding as the pair rule wrote it.
fn tab_height(s: &mut egui::Style, tb: &super::cells::TabCell, notes: &mut Vec<Note>) {
    let Some((line, path)) = tb.line else {
        return;
    };
    if !line.is_finite() {
        push_note(notes, Note::ValueSanitised { path });
        return;
    }
    let [Some(top), _, Some(bottom), _] = padding_with_lines(tb.padding.values, tb.selected_line)
    else {
        return;
    };
    let height = clamp_length(line + top + bottom);
    s.spacing.interact_size.y = s.spacing.interact_size.y.max(height);
    s.spacing.button_padding.y = (s.spacing.button_padding.y - 0.5).floor().max(0.0);
}

/// A panel role's fill, text and separator line (§6.1), after `fill` writes its entries' fills.
fn panel(
    s: &mut egui::Style,
    own: &egui::Style,
    p: &super::cells::PanelCell,
    fill: Option<FillSource>,
    text: [Option<Rgba>; 2],
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    set_color(&mut s.visuals.panel_fill, p.fill);
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill,
            text: text_states(p.text.color, text),
            border: None, // a container edge (§6.1)
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    panel_edge(s, own, &p.edge, notes);
    slot_size(s, TextStyle::Body, p.text.size, own, cx, notes);
}

fn sidebar(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let sb = &src.sidebar;
    set_selection(s, sb.selection, sb.selection_text);
    let fill = FillSource {
        field: FillField::Weak,
        idle: None,
        hover: sb.item_fill[0],
        active: sb.item_fill[1],
        layer: Layer::AsGiven, // a row highlight (§6.1)
    };
    panel(s, own, &sb.panel, Some(fill), sb.item_text, cx, notes);
}

fn toolbar(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let tb = &src.toolbar;
    if !tb.bar_height.is_some_and(|(h, _)| h.is_finite()) {
        // A stated height is R-BAR's (§6.10, `derived::apply_role`), which also reports a
        // non-finite one.
        row_height(s, None, cx, notes);
    }
    set_length(
        &mut s.spacing.item_spacing.x,
        tb.item_gap,
        own.spacing.item_spacing.x,
        notes,
    );
    panel(s, own, &tb.panel, None, tb.button_text, cx, notes);
    // a tool button's padding where stated, inside its line (§5 intro), the scope's own where not
    s.spacing.button_padding = padding_of(&tb.button_padding, &tb.button_outline, own, notes);
    // D7: a flat tool button's hovered and pressed states, each field where stated and as
    // stated, not composited; the rest is the button's own
    let w = &mut s.visuals.widgets;
    // a tool button at rest, where stated: egui fills a resting `Button` from `inactive`'s
    // `weak_bg_fill` and rounds it by the state's entry's `corner_radius` (egui 0.37.0
    // `src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`), one radius in every state
    set_color(&mut w.inactive.weak_bg_fill, tb.rest.fill.map(|(c, _)| c));
    if let Some((r, path)) = tb.rest.radius {
        let corner_radius = radius(path, w.inactive.corner_radius, r, notes);
        for entry in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            entry.corner_radius = corner_radius;
        }
    }
    let [hover, active] = tb.button_fill;
    set_color(&mut w.hovered.weak_bg_fill, hover);
    set_color(&mut w.active.weak_bg_fill, active);
    // the colour and the width each where stated and as stated, an unstated one what `unstated`
    // gives; `active` is also egui's keyboard-focused state, so a tool button reached by Tab
    // shows the outline, which a Qt toolbar button, taking no focus, never shows
    if tb.button_border.iter().any(Option::is_some) {
        let [hover, active] = tb.button_border.map(Option::unwrap_or_default);
        let own = |e: &egui::style::WidgetVisuals| e.bg_stroke.color;
        let rest = w.inactive.bg_stroke.color;
        let hovered = hover
            .color
            .map_or_else(|| cx.unstated.hovered(rest, own), to_color32);
        let pressed = active
            .color
            .map_or_else(|| cx.unstated.active(rest, own), to_color32);
        let own_width = |e: &egui::style::WidgetVisuals| e.bg_stroke.width;
        let mut width = |state: Read<f32>, entry: &egui::style::WidgetVisuals| {
            state.map(|(v, path)| {
                stroke(path, entry.bg_stroke, entry.bg_stroke.color, v, notes).width
            })
        };
        let hovered_width = width(hover.width, &w.hovered)
            .unwrap_or_else(|| cx.unstated.hovered(w.hovered.bg_stroke.width, own_width));
        // an unstated pressed width: what `unstated` gives over the active entry's own
        let resting = w.active.bg_stroke.width;
        let pressed_width = width(active.width, &w.active)
            .unwrap_or_else(|| cx.unstated.active(resting, own_width));
        w.hovered.bg_stroke = egui::Stroke::new(hovered_width, hovered);
        w.active.bg_stroke = egui::Stroke::new(pressed_width, pressed);
    }
}

fn status_bar(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    // the space between the bar's items where stated (kde-more.md K811), egui's own where not
    set_length(
        &mut s.spacing.item_spacing.x,
        src.status_bar_gap,
        own.spacing.item_spacing.x,
        notes,
    );
    panel(s, own, &src.status_bar, None, [None; 2], cx, notes);
}

fn list(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let l = &src.list;
    set_selection(s, l.selection, l.selection_text);
    // the table lines: `grid_color` as given, the list's width and radius (§5.4, §6.1)
    let own_edge = &own.visuals.widgets.noninteractive;
    let edge = &mut s.visuals.widgets.noninteractive;
    set_color(&mut edge.bg_stroke.color, l.grid);
    set_length(
        &mut edge.bg_stroke.width,
        l.width,
        own_edge.bg_stroke.width,
        notes,
    );
    if let Some((r, path)) = l.radius {
        edge.corner_radius = radius(path, own_edge.corner_radius, r, notes);
    }
    row_height(s, l.row_height, cx, notes);
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Bg,
                idle: None,
                hover: l.highlight[0],
                active: l.highlight[1],
                layer: Layer::AsGiven, // a row highlight (§6.1)
            }),
            text: None,
            border: None,
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    set_color(
        &mut s.visuals.widgets.noninteractive.fg_stroke.color,
        l.item.color,
    ); // the cells are `Label`s
    set_color(&mut s.visuals.widgets.active.fg_stroke.color, l.header_text); // `strong_text_color` (§5.4)
    slot_size(s, TextStyle::Body, l.item.size, own, cx, notes);
    fit_row_padding(s, l.row_height, TextStyle::Body, cx);
    // egui_extras' table (egui-0.38.0/src/style/table_style.rs, `TableStyle`)
    let own_table = &own.visuals.table;
    let table = &mut s.visuals.table;
    set_color(&mut table.header_fill, l.table_header);
    // the lines: the grid's, `list.grid_width` wide, and the header's, the bottom side of
    // `list.header(NONE)`'s stroke, its colour and width (kde.md B22, K818). Where the theme
    // states nothing of a grid, neither `list.grid_shown` nor `list.grid_width`, both are the
    // separator's width in `list.grid_color`, as in 0.8.2 (the windows, macos and material
    // presets); else, unstated, egui_extras' own, `Stroke::NONE`
    // (egui-0.38.0 `src/style/table_style.rs`, `TableStyle::default`)
    let separated = l.grid_shown.is_none() && l.grid_width.is_none();
    let second = src.separator.width.filter(|_| separated);
    for (line, own_line, color, width) in [
        (
            &mut table.header_stroke,
            own_table.header_stroke,
            l.table_header_line.or(l.grid.filter(|_| separated)),
            l.header_line_width.or(second),
        ),
        (
            &mut table.column_stroke,
            own_table.column_stroke,
            l.grid,
            l.grid_width.or(second),
        ),
    ] {
        set_color(&mut line.color, color);
        line.width = own_line.width;
        set_length(&mut line.width, width, own_line.width, notes);
    }
    // the grid (0.8.3, E7): shown, the row lines are the column lines; hidden, neither is drawn;
    // unstated, egui's own row line and the column line as written above
    match l.grid_shown {
        Some(true) => table.row_stroke = table.column_stroke,
        Some(false) => {
            table.row_stroke = egui::Stroke::NONE;
            table.column_stroke = egui::Stroke::NONE;
        }
        None => {}
    }
    if let Some(striped) = l.alternate_rows {
        table.striped = striped;
    }
    // the resize line at rest is the column line where the grid's width is stated or is the
    // separator's, so a resizable column sets aside the gap a fixed one does, none where the grid
    // is hidden; unstated, egui's own, `None`, which `Visuals::table_resize_stroke` draws as the
    // noninteractive line (egui-0.38.0 `src/style/visuals.rs`)
    table.resize_stroke = match (l.grid_shown, l.grid_width.or(second)) {
        (Some(false), _) => Some(egui::Stroke::NONE),
        (_, Some(_)) => Some(table.column_stroke),
        (_, None) => own_table.resize_stroke,
    };
    // a row's fill is written as given (§6.1)
    let [hovered, selected] = l.table_row;
    table.hovered_row_fill = hovered.map(to_color32);
    table.selected_row_fill = selected.map(to_color32);
    table.stripe_fill = l.table_stripe.map(to_color32);
    table.cell_margin = margin_of(
        l.table_padding.paths,
        own_table.cell_margin,
        l.table_padding.values,
        notes,
    );
}

fn separator(s: &mut egui::Style, own: &egui::Style, src: &CellSource, notes: &mut Vec<Note>) {
    let sp = &src.separator;
    // the line keeps its own colour: no opacity fold (§5.1)
    let line = &mut s.visuals.widgets.noninteractive.bg_stroke;
    set_length(
        &mut line.width,
        sp.width,
        own.visuals.widgets.noninteractive.bg_stroke.width,
        notes,
    );
    set_color(&mut line.color, sp.color);
}

fn switch(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let sw = &src.switch;
    set_color(&mut s.visuals.selection.bg_fill, sw.checked); // the checked track (§6.2)
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: sw.fill[0],
                hover: sw.fill[1],
                active: sw.fill[2],
                layer: cx.layer,
            }),
            text: None,
            border: None,
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    if let Some((r, path)) = sw.radius {
        let w = &mut s.visuals.widgets;
        for e in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            e.corner_radius = radius(path, e.corner_radius, r, notes);
        }
    }
    set_length(
        &mut s.spacing.interact_size.y,
        sw.height,
        own.spacing.interact_size.y,
        notes,
    );
    set_opacity(s, sw.disabled_opacity, own, notes);
}

fn spinner(s: &mut egui::Style, src: &CellSource) {
    // the arc: `strong_text_color`, `active.fg_stroke.color` (I2); its size is D3 (§6.7), in
    // `derived::apply_role`
    set_color(
        &mut s.visuals.widgets.active.fg_stroke.color,
        src.spinner.color,
    );
}

fn combo_box(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let cb = &src.combo_box;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: cb.fill[0],
                hover: cb.fill[1],
                active: cb.fill[2],
                layer: cx.layer,
            }),
            text: text_states(cb.text.color, cb.text_states),
            border: border_all(&cb.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // the hovered and pressed trigger's outline where stated (§6.4: `None` keeps the border
    // `write_states` copied); an open combo box is egui's `open` state, written below
    state_borders(
        &mut s.visuals.widgets,
        cb.state_border,
        cb.outline.align,
        Some(FillField::Weak),
        cx.unstated,
        notes,
    );
    // E10: an open combo box, drawn from `open` under `ComboBox::CLASS_OPEN` whatever the
    // pointer does (egui-0.37.0/src/theme/default_style.rs:41-45), as Breeze draws it: the fill
    // as the hover's reaches its entry, the border at the width `write_states` put there.
    // Unstated, `open` keeps the resting look.
    if let Some(fill) = cb.open_fill {
        s.visuals.widgets.open.weak_bg_fill = cx.layer.paint(fill);
    }
    set_color(&mut s.visuals.widgets.open.bg_stroke.color, cb.open_border);
    set_length(
        &mut s.spacing.interact_size.y,
        cb.min_height,
        own.spacing.interact_size.y,
        notes,
    );
    set_length(
        &mut s.spacing.icon_width,
        cb.arrow,
        own.spacing.icon_width,
        notes,
    );
    s.spacing.button_padding = padding_of(&cb.padding, &cb.outline, own, notes);
    set_opacity(s, cb.disabled_opacity, own, notes);
    // B3: egui 0.37 draws the selected text, and the popup's items, with `ButtonStyle`'s font,
    // `override_font_id` before Body (`egui-0.37.0/src/theme/default_style.rs`,
    // `StyleProvider<ButtonStyle>`; `AtomLayoutStyle::apply`,
    // `egui-0.37.0/src/widget_style/mod.rs`, replaces the `TextStyle::Button` fallback
    // `combo_box_dyn` sets)
    override_font(s, cb.text.size, cx, notes);
    // the 0.8.3 spec's E3: the open list as tall as `combo_box.max_rows` rows; `combo_box_dyn`
    // reads the height from the `Ui` the drop-down is shown in
    // (egui-0.38.0/src/containers/combo_box.rs, `combo_box_dyn`), which is this cell's
    let list = &src.combo_box_list;
    if let Some(n) = list.max_rows
        && let Some(row) = list_row(own, list, cx)
    {
        s.spacing.combo_height = n as f32 * row;
    }
}

/// The height of one row of a drop-down's open list ([`combo_box_list`]): its top and bottom
/// padding, the row of its Body text on the font definitions (epaint's, §6.15) and the
/// spacing egui adds to a line (`extra_text_line_spacing`); where the list states neither its
/// top nor its bottom padding, at least `interact_size.y`, which egui's `Button` floors a row
/// at. `None` without font definitions or where a value is not finite.
fn list_row(base: &egui::Style, list: &ComboBoxListCell, cx: &Cx<'_>) -> Option<f32> {
    let size = base.text_styles.get(&TextStyle::Body)?.size;
    let text = crate::fonts::body_row_height(cx.defs?, size)?;
    let padding = button_padding_of(
        list.padding.paths,
        list.padding.values,
        None,
        base.spacing.button_padding,
        &mut Vec::new(), // reported where the list's cell writes it
    );
    let row = 2.0 * padding.y + text + base.spacing.extra_text_line_spacing;
    let row = if stated_height(list) {
        row
    } else {
        row.max(base.spacing.interact_size.y)
    };
    row.is_finite().then_some(row)
}

/// Whether a list states its rows' top or bottom padding, which sets the row's height.
fn stated_height(list: &ComboBoxListCell) -> bool {
    let [top, _, bottom, _] = list.padding.values;
    top.is_some() || bottom.is_some()
}

/// The 0.8.3 spec's E3: the open list of a drop-down, the style `ComboBox::popup_style` lays
/// over the popup. Its frame: the line, corners and padding as [`popup_frame`] writes them, the
/// fill into `window_fill` and the shadow into `popup_shadow` where `combo_box.list(NONE)`
/// states them (a stated shadow under the base style's gate; the menu's own otherwise, which the
/// base style holds). Its rows: no gap between them (`item_spacing.y` 0), the padding into
/// `button_padding` and, where its top or bottom is stated, the row's height ([`list_row`])
/// into `interact_size.y`, which egui's `Button` floors a row at
/// (egui-0.38.0/src/theme/default_style.rs, `StyleProvider<ButtonStyle>`); the current row's
/// fill, line and corners into `hovered`, pressed into `active`, and the chosen row's fill, else
/// the current one's, into `selection.bg_fill`, which egui's chosen row takes in every state;
/// each where stated. The resting entry
/// keeps its line: a check box or a button put in the list would be lined with the current
/// row's. `combo_box::row` in the widgets crate draws the rest of a row's look.
fn combo_box_list(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let c = &src.combo_box_list;
    if let Some(fill) = c.own.fill {
        s.visuals.window_fill = to_color32(fill);
    }
    popup_frame(s, own, &c.frame, notes);
    if !crate::shadow::carrier::casts_none(s.visuals.popup_shadow) {
        match &c.own.drop {
            Some(d) if c.own.shadow => {
                s.visuals.popup_shadow = d.shadow(own.visuals.popup_shadow, notes);
            }
            None if !c.own.shadow => s.visuals.popup_shadow = egui::Shadow::NONE,
            _ => {}
        }
    }
    s.spacing.item_spacing.y = 0.0;
    // B3: the rows in the drop-down's label font, as its field
    override_font(s, src.combo_box.text.size, cx, notes);
    s.spacing.button_padding = button_padding_of(
        c.padding.paths,
        c.padding.values,
        None,
        own.spacing.button_padding,
        notes,
    );
    if stated_height(c)
        && let Some(row) = list_row(own, c, cx)
    {
        s.spacing.interact_size.y = row;
    }
    let w = &mut s.visuals.widgets;
    for (entry, look) in [(&mut w.hovered, &c.hovered), (&mut w.active, &c.pressed)] {
        row_look(entry, look, notes);
    }
    if let Some((fill, _)) = c.selection.or(c.hovered.fill) {
        s.visuals.selection.bg_fill = to_color32(fill);
    }
    // egui letters a chosen row in the selection's stroke (`Style::interact_selectable`)
    set_color(&mut s.visuals.selection.stroke.color, c.selection_text);
}

/// One state of a list's row ([`RowLook`]) into its entry: the fill into both fills, the line
/// over the entry's own (a stated width as stated, else the entry's), the corners; each where
/// stated.
fn row_look(entry: &mut egui::style::WidgetVisuals, look: &RowLook, notes: &mut Vec<Note>) {
    if let Some((fill, _)) = look.fill {
        entry.weak_bg_fill = to_color32(fill);
        entry.bg_fill = to_color32(fill);
    }
    if let Some(StateLine {
        color: Some(c),
        width,
    }) = look.line
    {
        entry.bg_stroke = match width {
            Some((w, path)) => stroke(path, entry.bg_stroke, to_color32(c), w, notes),
            None => egui::Stroke::new(entry.bg_stroke.width, to_color32(c)),
        };
    }
    if let Some((r, path)) = look.radius {
        entry.corner_radius = radius(path, entry.corner_radius, r, notes);
    }
}

fn segmented_control(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let sc = &src.segmented_control;
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: sc.fill[0],
                hover: sc.fill[1],
                active: sc.fill[2],
                layer: cx.layer,
            }),
            text: text_states(sc.text.color, sc.text_states),
            border: border_all(&sc.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    role_state_borders(
        &mut s.visuals.widgets,
        sc.state_border,
        &sc.outline,
        cx.unstated,
        notes,
    );
    // the selected segment: `button_style` reads `selection.*` (§6.2)
    set_selection(s, sc.selected_fill, sc.selected_text);
    set_length(
        &mut s.spacing.interact_size.y,
        sc.height,
        own.spacing.interact_size.y,
        notes,
    );
    set_length(
        &mut s.spacing.item_spacing.x,
        sc.separator,
        own.spacing.item_spacing.x,
        notes,
    );
    override_font(s, sc.text.size, cx, notes);
    s.spacing.button_padding = padding_of(&sc.padding, &sc.outline, own, notes);
    set_opacity(s, sc.disabled_opacity, own, notes);
}

fn expander(
    s: &mut egui::Style,
    own: &egui::Style,
    src: &CellSource,
    cx: &Cx<'_>,
    notes: &mut Vec<Note>,
) {
    let x = &src.expander;
    // the header's one frame layer, with no resting fill (§6.1, `collapsing_header.rs:561-568`)
    s.visuals.collapsing_header_frame = true;
    s.visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    s.visuals.widgets.open.weak_bg_fill = egui::Color32::TRANSPARENT; // `open` copies it (§6.1)
    write_states_with(
        &mut s.visuals.widgets,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle: None,
                hover: x.fill[0],
                active: x.fill[1],
                layer: Layer::AsGiven, // over no idle fill of its own (§6.1)
            }),
            text: text_states(x.text.color, x.text_states),
            border: border_all(&x.outline),
            open: OpenFrom::Inactive,
        },
        cx.unstated,
        notes,
    );
    // The header draws no outline, whatever the theme states of `expander.frame_enabled`:
    // egui's frame layer strokes the header alone (`collapsing_header.rs:561-568`), a shape no
    // platform draws; a stated frame holds header and body together, the companion crate's
    // `Expander` drawing it in the `noninteractive` stroke, which keeps the border's width.
    let w = &mut s.visuals.widgets;
    for e in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        e.bg_stroke.width = 0.0;
    }
    set_length(
        &mut s.spacing.interact_size.y,
        x.header_height,
        own.spacing.interact_size.y,
        notes,
    );
    slot_size(s, TextStyle::Button, x.text.size, own, cx, notes);
    // `.y` by the pair rule; `.x` is read on the trailing side only (§5.6, §7.4), so the
    // right side alone; `.left` is `spacing.indent`, in `derived::apply_role`
    let [top, right, bottom, _] = x.padding.values;
    let [top_path, right_path, bottom_path, _] = x.padding.paths;
    for (side, path) in [(top, top_path), (right, right_path), (bottom, bottom_path)] {
        if side.is_some_and(|v| !v.is_finite()) {
            push_note(notes, Note::ValueSanitised { path });
        }
    }
    // a stated side lies inside the border only where the frame is drawn (M9-178)
    let own_padding = own.spacing.button_padding;
    let padding = x.outside_padding();
    let [_, outside_right, _, _] = padding;
    s.spacing.button_padding = egui::vec2(
        outside_right.map_or(own_padding.x, clamp_length),
        button_padding_outside(own_padding, padding).y,
    );
    // the header's title is laid out in the Button font
    // (`egui/src/containers/collapsing_header.rs:518-523`)
    fit_row_padding(s, x.header_height, TextStyle::Button, cx);
}

fn link(s: &mut egui::Style, src: &CellSource, cx: &Cx<'_>, notes: &mut Vec<Note>) {
    set_color(&mut s.visuals.hyperlink_color, src.link.color);
    override_font(s, src.link.size, cx, notes);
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
    use egui::{FontFamily, FontId, TextStyle};
    use native_theme::{
        ButtonQuery, Edges, IconStated, ListKind, ListQuery, ListRule, ListVariant, PartPatch,
        PartStated, PartStyle, Preset, ResolvedTheme, Stroke, TabQuery, TextStated,
        TextStyle as NtText, Theme, ThemeContext, ThemePatch, WidgetState as S,
    };

    use super::*;
    use crate::Note;
    use crate::convert::{i8_from_f32_saturating, to_corner_radius, unit_interval};
    use crate::known_notes::unknown;
    use crate::mapping::build::{base_source, cell_source};
    use crate::style::base::base_style_from;
    use crate::{
        fill_of, padding_of as sides_of, radius_of, state_fill_of, state_text_color_of,
        stroke_color_of, stroke_color_over, stroke_width_of, text_color_of, to_color32 as color32,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn resolved(preset: Preset, scheme: egui::Theme) -> ResolvedTheme {
        Theme::preset(preset).resolve(&match scheme {
            egui::Theme::Light => ThemeContext::light(),
            egui::Theme::Dark => ThemeContext::dark(),
        })
    }

    /// Every bundled preset in both schemes, so a row is met both stated and unstated.
    fn every() -> impl Iterator<Item = (Preset, egui::Theme)> {
        Preset::ALL
            .iter()
            .flat_map(|p| [(*p, egui::Theme::Light), (*p, egui::Theme::Dark)])
    }

    /// The base style of `r` on the 0.8.0 path (rule 0).
    fn base_of(scheme: egui::Theme, r: &ResolvedTheme, notes: &mut Vec<Note>) -> egui::Style {
        let src = base_source(r, notes);
        base_style_from(scheme, None, &src, notes)
    }

    /// `role`'s cell over `base` from `src`, a source a test may have changed, on the 0.8.0
    /// path (rule 0); `defs` the fonts a stated row height is fitted on.
    fn cell_from(
        scheme: egui::Theme,
        role: Role,
        base: &egui::Style,
        src: &CellSource,
        defs: Option<&egui::FontDefinitions>,
        notes: &mut Vec<Note>,
    ) -> egui::Style {
        let input = CellInput {
            scheme,
            row_height: None,
            defs,
            families: None,
        };
        role_cell_from(role, base, src, &input, notes)
    }

    /// (cell, base, notes) of one role on `r`, every note its reads and its build made.
    fn cell(
        r: &ResolvedTheme,
        scheme: egui::Theme,
        role: Role,
    ) -> (egui::Style, egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let base = base_of(scheme, r, &mut notes);
        let src = cell_source(r, &mut notes);
        let c = cell_from(scheme, role, &base, &src, None, &mut notes);
        (c, base, notes)
    }

    /// What rule 0 gives an entry the theme states nothing for: egui's own where its entry
    /// differs from its resting one, else `rest`.
    fn by_rule_0<T: PartialEq + Copy>(own: T, own_rest: T, rest: T) -> T {
        if own == own_rest { rest } else { own }
    }

    /// The `inactive`, `hovered` and `active` values of a property a role writes into its
    /// states (§6.1): the stated rest, else the base's `base_rest`; a stated hover or press as
    /// given, else egui's own `own` by rule 0 over the rest.
    fn states<T: PartialEq + Copy>(stated: [Option<T>; 3], base_rest: T, own: [T; 3]) -> [T; 3] {
        let [rest, hover, press] = stated;
        let [own_rest, own_hover, own_press] = own;
        let rest = rest.unwrap_or(base_rest);
        [
            rest,
            hover.unwrap_or(by_rule_0(own_hover, own_rest, rest)),
            press.unwrap_or(by_rule_0(own_press, own_rest, rest)),
        ]
    }

    /// The `inactive`, `hovered` and `active` values of one property of `w`.
    fn three<T>(w: &Widgets, f: impl Fn(&egui::style::WidgetVisuals) -> T) -> [T; 3] {
        [f(&w.inactive), f(&w.hovered), f(&w.active)]
    }

    /// A part's stroke colour at rest, as the connector hands it to egui over `fill`.
    fn line_over(part: &PartStyle, fill: egui::Color32) -> Option<egui::Color32> {
        stroke_color_of(part).map(|c| stroke_color_over(part, c, Some(fill)))
    }

    /// The stroke colour a rule states for the queried state, over `fill` laid as `rest`'s:
    /// transparent for a stroke stated as none (0.8.0 spec §10, rule 2).
    fn state_line_over(
        part: &PartStyle,
        rest: &PartStyle,
        fill: impl Into<Option<egui::Color32>>,
    ) -> Option<egui::Color32> {
        if !part.from_state.contains(PartStated::STROKE) {
            return None;
        }
        let color = match part.stroke.prevailing() {
            Stroke::None => egui::Color32::TRANSPARENT,
            _ => stroke_color_of(part)?,
        };
        Some(stroke_color_over(rest, color, fill.into()))
    }

    /// The fill an entry paints under its stroke, as the role writes it.
    fn painted_fill(
        painted: Option<FillField>,
        e: &egui::style::WidgetVisuals,
    ) -> Option<egui::Color32> {
        painted.map(|field| match field {
            FillField::Weak => e.weak_bg_fill,
            FillField::Bg => e.bg_fill,
        })
    }

    /// The border a role writes from `rest` into its five entries (`border_all`), and its
    /// hovered and pressed outline from `[hover, press]` where a rule states it, else egui's own
    /// by rule 0 (`state_borders`), each colour laid over the entry's `painted` fill;
    /// `keeps_base`: a colour or width stated at none of the three keeps the base's in
    /// `hovered` and `active` (`role_state_borders`).
    fn assert_borders(
        at: &str,
        scheme: egui::Theme,
        (c, base): (&egui::Style, &egui::Style),
        rest: &PartStyle,
        [hover, press]: [&PartStyle; 2],
        painted: Option<FillField>,
        keeps_base: bool,
    ) {
        assert_borders_open(
            at,
            scheme,
            (c, base),
            rest,
            [hover, press],
            painted,
            keeps_base,
            None,
        );
    }

    /// [`assert_borders`] of a role that writes the open entry's outline colour `open` where
    /// the theme states one (the combo box, E10).
    #[allow(clippy::too_many_arguments, reason = "one check's inputs")]
    fn assert_borders_open(
        at: &str,
        scheme: egui::Theme,
        (c, base): (&egui::Style, &egui::Style),
        rest: &PartStyle,
        [hover, press]: [&PartStyle; 2],
        painted: Option<FillField>,
        keeps_base: bool,
        open: Option<egui::Color32>,
    ) {
        let w = &c.visuals.widgets;
        let bw = &base.visuals.widgets;
        let own = scheme.default_style().visuals.widgets;
        let rest_color = |e: &egui::style::WidgetVisuals| {
            stroke_color_of(rest).map(|col| stroke_color_over(rest, col, painted_fill(painted, e)))
        };
        let width = stroke_width_of(rest).map(clamp_length);
        for (e, be, stated) in [
            (&w.noninteractive, &bw.noninteractive, None),
            (&w.inactive, &bw.inactive, None),
            (&w.open, &bw.open, open),
        ] {
            assert_eq!(
                e.bg_stroke.color,
                stated
                    .or_else(|| rest_color(e))
                    .unwrap_or(be.bg_stroke.color),
                "{at}"
            );
            assert_eq!(
                e.bg_stroke.width,
                width.unwrap_or(be.bg_stroke.width),
                "{at}"
            );
        }
        assert_eq!(
            w.noninteractive.corner_radius,
            corners_or(rest, bw.noninteractive.corner_radius),
            "{at}"
        );
        for e in [&w.inactive, &w.hovered, &w.active, &w.open] {
            assert_eq!(
                e.corner_radius,
                corners_or(rest, bw.inactive.corner_radius),
                "{at}"
            );
        }
        let colors = [hover, press].map(|part| state_line_over(part, rest, None));
        let no_color = stroke_color_of(rest).is_none() && colors.iter().all(Option::is_none);
        let no_width = width.is_none() && [hover, press].iter().all(|p| state_width(p).is_none());
        for (e, be, own_e, part) in [
            (&w.hovered, &bw.hovered, &own.hovered, hover),
            (&w.active, &bw.active, &own.active, press),
        ] {
            let color = if keeps_base && no_color {
                be.bg_stroke.color
            } else {
                state_line_over(part, rest, painted_fill(painted, e)).unwrap_or(by_rule_0(
                    own_e.bg_stroke.color,
                    own.inactive.bg_stroke.color,
                    rest_color(e).unwrap_or(be.bg_stroke.color),
                ))
            };
            assert_eq!(e.bg_stroke.color, color, "{at}");
            let stroke_width = if keeps_base && no_width {
                be.bg_stroke.width
            } else {
                state_width(part).unwrap_or(by_rule_0(
                    own_e.bg_stroke.width,
                    own.inactive.bg_stroke.width,
                    width.unwrap_or(be.bg_stroke.width),
                ))
            };
            assert_eq!(e.bg_stroke.width, stroke_width, "{at}");
        }
    }

    /// The stroke width a rule states for the queried state, as egui takes it.
    fn state_width(part: &PartStyle) -> Option<f32> {
        part.from_state
            .contains(PartStated::STROKE)
            .then(|| stroke_width_of(part).map(clamp_length))
            .flatten()
    }

    /// A text style's size where stated.
    fn size_of(text: &NtText) -> Option<f32> {
        text.stated
            .contains(TextStated::SIZE_PX)
            .then_some(text.size_px)
    }

    /// B3's override of a stated size, else the base's.
    fn font_or(text: &NtText, base: &egui::Style) -> Option<FontId> {
        size_of(text)
            .map(|size| FontId::new(size, FontFamily::Proportional))
            .or_else(|| base.override_font_id.clone())
    }

    /// The size a `text_styles` slot holds.
    fn slot(s: &egui::Style, slot: TextStyle) -> Option<f32> {
        s.text_styles.get(&slot).map(|font| font.size)
    }

    /// A length where stated, clamped as the sink takes it, else `own`.
    fn length_or(v: Option<f32>, own: f32) -> f32 {
        v.map_or(own, clamp_length)
    }

    /// A part's corners where stated, as egui rounds them over `own`, else `own`.
    fn corners_or(part: &PartStyle, own: egui::CornerRadius) -> egui::CornerRadius {
        radius_of(part).map_or(own, |r| to_corner_radius(own, r))
    }

    /// `Spacing::button_padding` of a part's stated sides measured from the outside of its
    /// stroke, over `own`.
    fn padding_or(part: &PartStyle, own: egui::Vec2) -> egui::Vec2 {
        padding_inside(part, part, own)
    }

    /// [`padding_or`] of `part`'s sides inside the stroke of `outline`.
    fn padding_inside(part: &PartStyle, outline: &PartStyle, own: egui::Vec2) -> egui::Vec2 {
        let sides = match stroke_width_of(outline) {
            Some(width) => padding_with_line(sides_of(part), width),
            None => sides_of(part),
        };
        button_padding_outside(own, sides)
    }

    /// The expander cell's padding counts the border's width inside a stated side only where
    /// a frame holds header and body (`expander.frame_enabled`), the frame the companion crate
    /// draws round them; elsewhere the header draws no outline (M9-178), and the side is the
    /// padding alone, as the iced connector's since M9-176 (round 4 review, item 17 minor 7):
    /// windows-11 states the header's left and right sides and a container border with a width.
    #[test]
    fn the_expander_padding_counts_the_border_only_where_the_frame_is_drawn() -> TestResult {
        let r = resolved(Preset::Windows11, egui::Theme::Light);
        let x = &r.expander;
        let width = stroke_width_of(&x.container(S::NONE)).ok_or("windows-11's border width")?;
        assert!(width > 0.0, "windows-11's expander border has a width");
        let arrow = x.arrow(S::NONE);
        assert!(arrow.stated.contains(IconStated::SIZE));
        let [_, right, _, left] = sides_of(&x.header(S::NONE));
        let (Some(left), Some(right)) = (left, right) else {
            return Err("windows-11 states the expander header's left and right padding".into());
        };
        let mut notes = Vec::new();
        let base = base_of(egui::Theme::Light, &r, &mut notes);
        let mut src = cell_source(&r, &mut notes);
        for (framed, inside) in [(true, width), (false, 0.0)] {
            src.expander.framed = framed;
            let c = cell_from(
                egui::Theme::Light,
                Role::Expander,
                &base,
                &src,
                None,
                &mut notes,
            );
            assert_eq!(
                c.spacing.indent,
                clamp_length(2.0 * (left + inside) + arrow.size),
                "framed {framed}: the leading padding"
            );
            assert_eq!(
                c.spacing.button_padding.x,
                clamp_length(right + inside),
                "framed {framed}: the trailing padding"
            );
        }
        assert_eq!(
            cell_source(&r, &mut notes).expander.framed,
            x.frame_enabled == Some(true)
        );
        Ok(())
    }

    /// The five entries, in `Widgets`' field order.
    fn all5(w: &egui::style::Widgets) -> [&egui::style::WidgetVisuals; 5] {
        [
            &w.noninteractive,
            &w.inactive,
            &w.hovered,
            &w.active,
            &w.open,
        ]
    }

    /// §5.3, §6.1: egui's strong text is `widgets.active.text_color()` (`egui/src/style.rs:1147-1149`),
    /// so the base style writes the panel's text colour there; windows-11 light's pressed-button
    /// label, a rule's for `PRESSED` and not its window text, stays in the Button cell.
    #[test]
    fn strong_text_is_the_panel_text_and_the_button_cell_keeps_its_pressed_pair() -> TestResult {
        let r = resolved(Preset::Windows11, egui::Theme::Light);
        let (c, base, _) = cell(&r, egui::Theme::Light, Role::Button);
        let text = r
            .colors
            .window
            .foreground
            .map(color32)
            .ok_or("windows-11 states its window text")?;
        let pressed = state_text_color_of(&r.button.label(S::PRESSED))
            .ok_or("windows-11 states its pressed button label")?;
        assert_ne!(text, pressed);
        assert_eq!(base.visuals.strong_text_color(), text);
        assert_eq!(base.visuals.widgets.active.fg_stroke.color, text);
        assert_eq!(c.visuals.widgets.active.fg_stroke.color, pressed);
        Ok(())
    }

    /// §6.4: a transparent box fill is reported under the home whose value it is, the resting
    /// indicator's, and not under the hovered or pressed box's, which kde-breeze states opaque.
    #[test]
    fn a_transparent_checkbox_fill_names_the_leaf_it_came_from() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let mut notes = Vec::new();
        let base = base_of(egui::Theme::Light, &r, &mut notes);
        let mut src = cell_source(&r, &mut notes);
        let (rest, home) = src.checkbox.fill[0].ok_or("kde-breeze states its indicator fill")?;
        assert_eq!(home, "checkbox.indicator(NONE).fill");
        src.checkbox.fill[0] = Some((Rgba { a: 0, ..rest }, home));
        let mut notes = Vec::new();
        let _ = cell_from(
            egui::Theme::Light,
            Role::Checkbox,
            &base,
            &src,
            None,
            &mut notes,
        );
        assert_eq!(notes, vec![Note::TransparentFill { path: home }]);
        Ok(())
    }

    /// §5.3's Button rows, each at the entries §6.1 names, plus `selection.*` (§6.2) and B3,
    /// on every preset in both schemes: the fills, labels and borders of `button.body` and
    /// `button.label` at rest, hovered and pressed (egui's `active` the `PRESSED` border, never
    /// the `FOCUS_VISIBLE` one), a state the theme leaves unstated egui's own
    /// (rule 0); and a source that states the hover border alone, which no preset does:
    /// `hovered` takes it, `active` egui's own.
    #[test]
    fn button_cell_writes_its_rows() -> TestResult {
        let mut cases = Vec::new();
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            let mut notes = Vec::new();
            let src = cell_source(&r, &mut notes);
            let unknown = crate::known_notes::unknown(preset, &notes);
            assert!(unknown.is_empty(), "{preset:?} {scheme:?}: {unknown:?}");
            cases.push((format!("{preset:?} {scheme:?}"), preset, scheme, r, src));
        }
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let mut hover_only = cell_source(&r, &mut Vec::new());
        let red = Rgba::rgb(255, 0, 0);
        hover_only.button.states.state_border = [StateLine::colour(Some(red)), None];
        cases.push((
            "adwaita, the hover border alone".to_owned(),
            Preset::Adwaita,
            egui::Theme::Light,
            r,
            hover_only,
        ));
        for (at, preset, scheme, r, src) in &cases {
            let (preset, scheme) = (*preset, *scheme);
            let mut notes = Vec::new();
            let base = base_of(scheme, r, &mut notes);
            let c = cell_from(scheme, Role::Button, &base, src, None, &mut notes);
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            let b = &r.button;
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| b.body(s));
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            // fills: idle into {inactive,open}, a stated hover or press as given (C17)
            let rest_fill = fill_of(&rest, "button.body(NONE).fill")?;
            let fills = states(
                [
                    rest_fill,
                    state_fill_of(&hover, "button.body(HOVER).fill")?,
                    state_fill_of(&press, "button.body(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(three(w, |e| e.weak_bg_fill), fills, "{at}");
            assert_eq!(
                w.open.weak_bg_fill,
                rest_fill.map_or(bw.open.weak_bg_fill, |_| fills[0]),
                "{at}: open copies inactive here, not the title bar"
            );
            // text: {noninteractive,inactive,open} the label at rest; hovered/active theirs
            let rest_text = text_color_of(&b.label(S::NONE));
            let texts = states(
                [
                    rest_text,
                    state_text_color_of(&b.label(S::HOVER)),
                    state_text_color_of(&b.label(S::PRESSED)),
                ],
                bw.inactive.fg_stroke.color,
                three(&own, |e| e.fg_stroke.color),
            );
            assert_eq!(three(w, |e| e.fg_stroke.color), texts, "{at}");
            assert_eq!(w.open.fg_stroke.color, texts[0], "{at}");
            assert_eq!(
                w.noninteractive.fg_stroke.color,
                rest_text.map_or(bw.noninteractive.fg_stroke.color, |_| texts[0]),
                "{at}"
            );
            // the border: the resting one in all five entries; hovered the hover border,
            // active the pressed one, each where stated, else rule 0
            let width = stroke_width_of(&rest).map(clamp_length);
            for (e, be) in [
                (&w.noninteractive, &bw.noninteractive),
                (&w.inactive, &bw.inactive),
                (&w.open, &bw.open),
            ] {
                let fill = e.weak_bg_fill;
                assert_eq!(
                    e.bg_stroke.color,
                    line_over(&rest, fill).unwrap_or(be.bg_stroke.color),
                    "{at}"
                );
                assert_eq!(
                    e.bg_stroke.width,
                    width.unwrap_or(be.bg_stroke.width),
                    "{at}"
                );
            }
            // egui's `active` is press and keyboard focus alike: the pressed border, never the
            // focus border, a keyboard focus being the install plugin's ring
            let pressing = &press;
            let alone = at.as_str() == "adwaita, the hover border alone";
            let (hover_color, hover_width, focus_color, focus_width) = if alone {
                (Some(to_color32(red)), None, None, None)
            } else {
                (
                    state_line_over(&hover, &rest, w.hovered.weak_bg_fill),
                    state_width(&hover),
                    state_line_over(pressing, &rest, w.active.weak_bg_fill),
                    state_width(pressing),
                )
            };
            assert_eq!(
                w.hovered.bg_stroke.color,
                hover_color.unwrap_or(by_rule_0(
                    own.hovered.bg_stroke.color,
                    own.inactive.bg_stroke.color,
                    line_over(&rest, w.hovered.weak_bg_fill).unwrap_or(bw.hovered.bg_stroke.color)
                )),
                "{at}"
            );
            assert_eq!(
                w.active.bg_stroke.color,
                focus_color.unwrap_or(by_rule_0(
                    own.active.bg_stroke.color,
                    own.inactive.bg_stroke.color,
                    line_over(&rest, w.active.weak_bg_fill).unwrap_or(bw.active.bg_stroke.color)
                )),
                "{at}"
            );
            assert_eq!(
                w.hovered.bg_stroke.width,
                hover_width.unwrap_or(by_rule_0(
                    own.hovered.bg_stroke.width,
                    own.inactive.bg_stroke.width,
                    width.unwrap_or(bw.hovered.bg_stroke.width)
                )),
                "{at}"
            );
            assert_eq!(
                w.active.bg_stroke.width,
                focus_width.unwrap_or(by_rule_0(
                    own.active.bg_stroke.width,
                    own.inactive.bg_stroke.width,
                    width.unwrap_or(bw.active.bg_stroke.width)
                )),
                "{at}"
            );
            for (e, be) in [
                (&w.noninteractive, &bw.noninteractive),
                (&w.inactive, &bw.inactive),
                (&w.hovered, &bw.inactive),
                (&w.active, &bw.inactive),
                (&w.open, &bw.inactive),
            ] {
                assert_eq!(e.corner_radius, corners_or(&rest, be.corner_radius), "{at}");
            }
            if preset == Preset::KdeBreeze {
                // Breeze's highlight (docs/platform-facts.md §2.3), its hover and focus outline
                let highlight = egui::Color32::from_rgb(0x3d, 0xae, 0xe9);
                assert_eq!(w.hovered.bg_stroke.color, highlight, "{at}");
                assert_eq!(w.active.bg_stroke.color, highlight, "{at}");
            }
            // the selected (primary) button (§6.2)
            let primary = ButtonQuery::primary();
            assert_eq!(
                c.visuals.selection.bg_fill,
                fill_of(&b.body(primary), "button.body(NONE; variant=Primary).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                text_color_of(&b.label(primary)).unwrap_or(base.visuals.selection.stroke.color),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.width,
                base.visuals.selection.stroke.width
            );
            // sizes and gaps
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(rest.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            assert_eq!(c.spacing.icon_spacing, clamp_length(b.icon_text_gap));
            assert_eq!(
                c.spacing.button_padding,
                padding_or(&rest, base.spacing.button_padding),
                "{at}"
            );
            assert_eq!(
                c.visuals.disabled_alpha,
                b.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
            // B3: the font travels on override_font_id, never on text_styles[Button]
            assert_eq!(
                c.override_font_id,
                font_or(&b.label(S::NONE), &base),
                "{at}"
            );
            assert_eq!(c.text_styles, base.text_styles);
            // inherited from the base, untouched (§3.4)
            assert_eq!(c.visuals.panel_fill, base.visuals.panel_fill);
            assert_eq!(c.visuals.window_fill, base.visuals.window_fill);
            assert_eq!(c.visuals.hyperlink_color, base.visuals.hyperlink_color);
            assert_eq!(
                c.spacing.extra_text_line_spacing,
                base.spacing.extra_text_line_spacing
            );
            assert_eq!(
                w.inactive.bg_fill, base.visuals.widgets.inactive.bg_fill,
                "the thumb colour stays"
            );
        }
        Ok(())
    }

    /// §5.2's Menu rows over `menu_style` (§3.4): the item's border, radius and padding, the
    /// hover highlight as given into {hovered,active,open}, its outline there where the theme
    /// states one (E1), and the frame left to the base.
    #[test]
    fn menu_cell_applies_menu_style_then_its_rows() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let (c, base, notes) = cell(&r, egui::Theme::Light, Role::Menu);
        let m = &r.menu;
        let w = &c.visuals.widgets;
        assert!(unknown(Preset::KdeBreeze, &notes).is_empty(), "{notes:?}");
        // menu_style's resting item stands: transparent, no outline unless the theme states one
        assert_eq!(w.inactive.weak_bg_fill, egui::Color32::TRANSPARENT);
        // the row highlight, as given (C17), in the three entries; open copies hovered
        let hover = state_fill_of(&m.item(S::HOVER), "menu.item(HOVER).fill")?
            .ok_or("kde-breeze states its hovered menu item")?;
        let hover_text = state_text_color_of(&m.item_label(S::HOVER))
            .ok_or("kde-breeze states its hovered menu label")?;
        for e in [&w.hovered, &w.active, &w.open] {
            assert_eq!(e.weak_bg_fill, hover);
            assert_eq!(e.fg_stroke.color, hover_text);
        }
        let text = text_color_of(&m.item_label(S::NONE)).ok_or("kde-breeze's menu label")?;
        for e in [&w.noninteractive, &w.inactive] {
            assert_eq!(e.fg_stroke.color, text);
        }
        // E1: the hovered, open and pressed item outlined in Breeze's `focusOutlineColor()`
        // at the line width (docs/platform-facts.md §2.6), the resting item's border
        // unchanged; the radius in the four interactive entries, 4.5 drawn 5
        let outline = egui::Stroke::new(1.0, egui::Color32::from_rgb(0x39, 0x9a, 0xcc));
        for e in [&w.hovered, &w.open, &w.active] {
            assert_eq!(e.bg_stroke, outline);
        }
        let mut styled = base.clone();
        egui::containers::menu::menu_style(&mut styled);
        let sw = &styled.visuals.widgets;
        let item = m.item(S::NONE);
        assert_eq!(
            w.inactive.bg_stroke.color,
            line_over(&item, w.inactive.weak_bg_fill).unwrap_or(sw.inactive.bg_stroke.color)
        );
        assert_eq!(
            w.inactive.bg_stroke.width,
            stroke_width_of(&item).map_or(sw.inactive.bg_stroke.width, clamp_length)
        );
        for e in [&w.inactive, &w.hovered, &w.active, &w.open] {
            assert_eq!(e.corner_radius, egui::CornerRadius::same(5));
        }
        assert_eq!(
            Some(w.noninteractive.bg_stroke.color),
            fill_of(&m.separator(S::NONE), "menu.separator(NONE).fill")?
        );
        // E2 is not drawn (S6): the pressed item is the hovered one, outline included, though
        // the theme states Breeze's pressed look
        assert!(m.item(S::PRESSED).from_state.contains(PartStated::FILL));
        assert!(state_text_color_of(&m.item_label(S::PRESSED)).is_some());
        // the text stroke's width, which the theme never states, is egui's own (rule 0)
        let own = egui::Theme::Light.default_style().visuals.widgets;
        assert_eq!(
            w.active.fg_stroke.width,
            by_rule_0(
                own.active.fg_stroke.width,
                own.inactive.fg_stroke.width,
                w.inactive.fg_stroke.width
            )
        );
        let mut active = w.active;
        active.fg_stroke.width = w.hovered.fg_stroke.width;
        assert_eq!(active, w.hovered);
        assert_eq!(c.spacing.icon_spacing, clamp_length(m.icon_text_gap));
        assert_eq!(
            slot(&c, TextStyle::Body),
            size_of(&m.item_label(S::NONE)).or(slot(&base, TextStyle::Body))
        );
        assert_eq!(c.override_font_id, None, "menu items read Body (B3)");
        // the frame is the base style's (§5.2, §5.9), its items inset by the panel padding (E4)
        assert_eq!(c.visuals.window_fill, base.visuals.window_fill);
        assert_eq!(c.visuals.window_stroke, base.visuals.window_stroke);
        assert_eq!(
            c.visuals.menu_corner_radius,
            base.visuals.menu_corner_radius
        );
        assert_eq!(c.visuals.popup_shadow, base.visuals.popup_shadow);
        assert_eq!(c.spacing.menu_margin, egui::Margin::same(3));
        // 4 above and 5 below (kde-more.md K181), egui's one vertical padding their mean (§5's pair rule)
        assert_eq!(c.spacing.button_padding, egui::vec2(14.0, 4.5));
        assert_eq!(c.spacing.interact_size.y, 29.0);

        // a theme that states no outline: the item's border, in the four interactive entries only
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let (c, base, notes) = cell(&r, egui::Theme::Light, Role::Menu);
        let m = &r.menu;
        assert!(unknown(Preset::Adwaita, &notes).is_empty(), "{notes:?}");
        assert!(
            !m.item(S::HOVER).from_state.contains(PartStated::STROKE),
            "adwaita states no hovered item outline"
        );
        let item = m.item(S::NONE);
        let w = &c.visuals.widgets;
        let mut styled = base.clone();
        egui::containers::menu::menu_style(&mut styled);
        let sw = &styled.visuals.widgets;
        for (e, se) in [
            (&w.inactive, &sw.inactive),
            (&w.hovered, &sw.hovered),
            (&w.active, &sw.active),
            (&w.open, &sw.open),
        ] {
            assert_eq!(
                e.bg_stroke.color,
                line_over(&item, e.weak_bg_fill).unwrap_or(se.bg_stroke.color)
            );
            assert_eq!(
                e.bg_stroke.width,
                stroke_width_of(&item).map_or(se.bg_stroke.width, clamp_length)
            );
            assert_eq!(
                e.corner_radius,
                corners_or(&item, sw.inactive.corner_radius)
            );
        }
        // the menu panel's own padding (adwaita, whose 6 is egui's own too, and windows-11), and
        // where the theme states none (material-3) the popover's (the 0.8.3 spec's E3)
        let windows = resolved(Preset::Windows11, egui::Theme::Light);
        let silent = resolved(Preset::Material3, egui::Theme::Light);
        for (r, own, as_egui) in [
            (&r, true, true),
            (&windows, true, false),
            (&silent, false, false),
        ] {
            let (c, base, _) = cell(r, egui::Theme::Light, Role::Menu);
            let panel = r.menu.panel(S::NONE);
            assert_eq!(
                panel
                    .stated
                    .intersects(PartStated::PADDING_TOP | PartStated::PADDING_LEFT),
                own
            );
            let p = if own {
                panel.padding
            } else {
                r.popover.panel.padding
            };
            assert_eq!(
                c.spacing.menu_margin,
                egui::Margin {
                    left: i8_from_f32_saturating(p.left),
                    right: i8_from_f32_saturating(p.right),
                    top: i8_from_f32_saturating(p.top),
                    bottom: i8_from_f32_saturating(p.bottom),
                }
            );
            assert_eq!(c.spacing.menu_margin == base.spacing.menu_margin, as_egui);
        }

        // over both: the item padding over menu_style's vec2(2.0, 0.0)
        // (`egui/src/containers/menu.rs:23`), its `x` the stated left side on both sides (E4),
        // else the pair's mean; the row the item's height it is held to, else its least
        // height, else egui's own (§2 *Unstated sizes*), not the base's button height
        for preset in [Preset::KdeBreeze, Preset::Adwaita] {
            let r = resolved(preset, egui::Theme::Light);
            let (c, base, _) = cell(&r, egui::Theme::Light, Role::Menu);
            let item = r.menu.item(S::NONE);
            let mut after_menu_style = base.clone();
            egui::containers::menu::menu_style(&mut after_menu_style);
            let pair = padding_or(&item, after_menu_style.spacing.button_padding);
            let [_, _, _, left] = sides_of(&item);
            let x = match (left, stroke_width_of(&item)) {
                (Some(left), Some(width)) => clamp_length(left + width),
                (Some(left), None) => clamp_length(left),
                (None, _) => pair.x,
            };
            assert_eq!(c.spacing.button_padding.x, x, "{preset:?}");
            if item.max_size[1].is_none() {
                assert_eq!(c.spacing.button_padding.y, pair.y, "{preset:?}");
            }
            let own = egui::Theme::Light.default_style().spacing.interact_size.y;
            let row = item.max_size[1]
                .or(item.min_size[1])
                .map_or(own, clamp_length);
            assert_eq!(c.spacing.interact_size.y, row, "{preset:?}");
        }
        Ok(())
    }

    /// `menu.shortcut(NONE).color` is the menu cell's weak text colour, which
    /// `Button::shortcut_text` draws in (egui-0.37.0/src/widgets/button.rs:253-260), on every
    /// bundled preset in both schemes that states it; one that states none keeps the base's.
    #[test]
    fn the_menu_cell_draws_the_shortcut_in_its_weak_text_colour() -> TestResult {
        let mut stated = 0;
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            let (c, base, _) = cell(&r, scheme, Role::Menu);
            let shortcut = text_color_of(&r.menu.shortcut(S::NONE));
            stated += usize::from(shortcut.is_some());
            assert_eq!(
                c.visuals.weak_text_color,
                shortcut.or(base.visuals.weak_text_color),
                "{preset:?} {scheme:?}"
            );
        }
        assert!(
            stated >= 2,
            "kde-breeze states the shortcut in both schemes"
        );
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let (c, base, _) = cell(&r, egui::Theme::Light, Role::Menu);
        let label = text_color_of(&r.menu.item_label(S::NONE)).ok_or("kde-breeze's menu label")?;
        assert_ne!(c.visuals.weak_text_color, Some(label));
        assert_ne!(c.visuals.weak_text_color, base.visuals.weak_text_color);
        Ok(())
    }

    /// E4: `menu.item(NONE).min_size[1]` is a least height in the menu cell's `interact_size.y`,
    /// which egui's `Button` grows past, and fits no padding; a stated
    /// `menu.item(NONE).max_size[1]` wins over it
    /// (S2) and is fitted as today; with neither, egui's own.
    #[test]
    fn the_menu_row_is_at_least_min_row_height_unless_a_row_height_is_stated() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let mut src = crate::mapping::build::sources(&r, &r, &mut Vec::new())?;
        let item = r.menu.item(S::NONE);
        assert_eq!((item.max_size[1], item.min_size[1]), (None, Some(29.0)));
        let s = compiled(&r, Role::Menu, &src);
        assert_eq!(s.spacing.interact_size.y, 29.0);
        assert_eq!(s.spacing.button_padding.y, 4.5);

        src.cells.menu.row_height = Some((24.0, "menu.item(NONE).max_size[1]"));
        let s = compiled(&r, Role::Menu, &src);
        assert_eq!(s.spacing.interact_size.y, 24.0, "row_height wins");
        let defs = egui::FontDefinitions::default();
        let size = slot(&s, TextStyle::Body).ok_or("the cell's Body slot")?;
        let label = crate::fonts::body_row_height(&defs, size).ok_or("a Body row")?
            + s.spacing.extra_text_line_spacing;
        let fitted = ((24.0 - label) / 2.0).floor().max(0.0);
        assert!(fitted < 4.0, "the 24 px row narrows the padding: {label}");
        assert_eq!(s.spacing.button_padding.y, fitted);

        src.cells.menu.row_height = None;
        src.cells.menu.min_row_height = None;
        let s = compiled(&r, Role::Menu, &src);
        assert_eq!(
            s.spacing.interact_size.y,
            egui::Theme::Light.default_style().spacing.interact_size.y
        );
        assert_eq!(s.spacing.button_padding.y, 4.5);
        Ok(())
    }

    /// E4: a non-finite left side of the menu item's padding is no stated left side, so the
    /// item's one horizontal padding keeps the finite right side, as an unstated left does.
    #[test]
    fn a_non_finite_left_menu_padding_keeps_the_right_side() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let stated = crate::mapping::build::sources(&r, &r, &mut Vec::new())?;
        let x =
            |src: &crate::style::Sources| compiled(&r, Role::Menu, src).spacing.button_padding.x;
        let [_, right, _, _] = stated.cells.menu.padding.values;
        assert!(right.is_some_and(f32::is_finite));
        let mut src = crate::mapping::build::sources(&r, &r, &mut Vec::new())?;
        let [_, _, _, left] = &mut src.cells.menu.padding.values;
        *left = None;
        let unstated = x(&src);
        let [_, right, _, _] = &mut src.cells.menu.padding.values;
        *right = None;
        let neither = x(&src);
        assert_ne!(unstated, neither, "the right side counts");
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut src = crate::mapping::build::sources(&r, &r, &mut Vec::new())?;
            let [_, _, _, left] = &mut src.cells.menu.padding.values;
            *left = Some(v);
            assert_eq!(x(&src), unstated, "{v}");
        }
        Ok(())
    }

    /// Review AH, S2: a non-finite slider rail radius, as an unstated one, leaves the rail egui's
    /// own `inactive.corner_radius`, not the base style's button corners.
    #[test]
    fn a_non_finite_rail_radius_is_eguis_own() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let own = egui::Theme::Light
            .default_style()
            .visuals
            .widgets
            .inactive
            .corner_radius;
        let base = compiled(
            &r,
            Role::Window,
            &*crate::mapping::build::sources(&r, &r, &mut Vec::new())?,
        );
        assert_ne!(base.visuals.widgets.inactive.corner_radius, own);
        for v in [None, Some(f32::NAN), Some(f32::INFINITY)] {
            let mut src = crate::mapping::build::sources(&r, &r, &mut Vec::new())?;
            src.cells.slider.radius = v.map(|v| (v, "slider.track(NONE).corners"));
            let rail = compiled(&r, Role::Slider, &src)
                .visuals
                .widgets
                .inactive
                .corner_radius;
            assert_eq!(rail, own, "{v:?}");
        }
        Ok(())
    }

    /// The `Normal` cell of `role` an atlas compiles of `src` for the light scheme, on egui's
    /// own fonts, as `ThemeAtlas::builder` builds without a font plan.
    fn compiled(r: &ResolvedTheme, role: Role, src: &crate::style::Sources) -> egui::Style {
        let defs = egui::FontDefinitions::default();
        let prefs = crate::accessibility_of(r);
        let scheme = egui::Theme::Light;
        let input = crate::style::SchemeInput {
            scheme,
            prefs: &prefs,
            row_height: crate::atlas::row_height(scheme, src, &defs, None),
            defs: Some(&defs),
            families: None,
            patch: None,
        };
        let styles = crate::style::compile_from(&input, src, &mut Vec::new());
        egui::Style::clone(styles.cell(role, crate::RoleVariant::Normal))
    }

    /// §6.1: `Window` and `Card` write no entry and no field; their cell is the base style.
    #[test]
    fn window_and_card_cells_equal_the_base() {
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            for role in [Role::Window, Role::Card] {
                let (c, base, _) = cell(&r, scheme, role);
                assert_eq!(c, base, "{preset:?} {scheme:?} {role:?}");
            }
        }
    }

    /// §8.1, §7.5: no cell adds or removes a `text_styles` key, and none names a family.
    #[test]
    fn no_cell_changes_the_text_style_keys() {
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            for role in Role::all() {
                let at = format!("{preset:?} {scheme:?} {role:?}");
                let (c, base, _) = cell(&r, scheme, *role);
                assert_eq!(c.text_styles.len(), base.text_styles.len(), "{at}");
                for (slot, font) in &c.text_styles {
                    assert_eq!(
                        Some(&font.family),
                        base.text_styles.get(slot).map(|f| &f.family),
                        "{at} {slot:?}"
                    );
                }
                if let Some(f) = &c.override_font_id {
                    assert_eq!(f.family, FontFamily::Proportional, "{at}");
                }
            }
        }
    }

    /// §5.4's Input rows: the text colour in all five entries, the border with the hover
    /// border colour in {hovered,active} (§6.4), the placeholder, the text selection.
    #[test]
    fn input_cell_writes_its_rows() {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Input);
            let i = &r.input;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_texts(
                &at,
                scheme,
                (&c, &base),
                [S::NONE, S::HOVER, S::PRESSED].map(|s| i.text(s)),
            );
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| i.field(s));
            assert_borders(
                &at,
                scheme,
                (&c, &base),
                &rest,
                [&hover, &press],
                None,
                false,
            );
            assert_eq!(
                c.visuals.weak_text_color,
                text_color_of(&i.placeholder(S::NONE)).or(base.visuals.weak_text_color),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.bg_fill,
                color32(r.colors.text_selection.background),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                color32(r.colors.text_selection.foreground),
                "{at}"
            );
            assert_eq!(
                slot(&c, TextStyle::Body),
                size_of(&i.text(S::NONE)).or(slot(&base, TextStyle::Body)),
                "{at}"
            );
            assert_eq!(
                c.visuals.disabled_alpha,
                i.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
            assert_eq!(
                c.spacing.button_padding,
                padding_or(&rest, base.spacing.button_padding),
                "{at}"
            );
            assert_eq!(
                c.visuals.text_edit_bg_color, base.visuals.text_edit_bg_color,
                "the base owner's; the Disabled cell writes its own"
            );
        }
    }

    /// §5.3's Checkbox rows: the box on `bg_fill` (idle `unchecked_background`, else
    /// `background_color`, §6.4), the hover layer composited over it (C17), the mark on
    /// `fg_stroke`, the unchecked border in all five but `hovered` and `active`, which take the
    /// outline stated for `HOVER` and for `PRESSED` with it, the label on `override_text_color`
    /// (B4).
    #[test]
    fn checkbox_cell_writes_its_rows() -> TestResult {
        use crate::mapping::reads::{icon, state_icon};
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Checkbox);
            let k = &r.checkbox;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| k.indicator(s));
            let rest_fill = fill_of(&rest, "checkbox.indicator(NONE).fill")?;
            let stated = [
                rest_fill,
                state_fill_of(&hover, "checkbox.indicator(HOVER).fill")?,
                state_fill_of(&press, "checkbox.indicator(PRESSED).fill")?,
            ];
            // The notes a preset may cause here: an unchecked box with no fill (material-3 at
            // rest, docs/platform-facts.md §2.5; adwaita at rest and hovered, gnome.md row 1.16),
            // a transparent fill written as given.
            let clear: Vec<Note> = stated
                .iter()
                .zip([
                    "checkbox.indicator(NONE).fill",
                    "checkbox.indicator(HOVER).fill",
                    "checkbox.indicator(PRESSED).fill",
                ])
                .filter(|(fill, _)| fill.is_some_and(|f| f.a() == 0))
                .map(|(_, path)| Note::TransparentFill { path })
                .collect();
            assert_eq!(
                unknown(preset, &notes),
                clear.iter().collect::<Vec<_>>(),
                "{at}"
            );
            let fills = states(stated, bw.inactive.bg_fill, three(&own, |e| e.bg_fill));
            assert_eq!(three(w, |e| e.bg_fill), fills, "{at}");
            assert_eq!(
                w.open.bg_fill,
                rest_fill.map_or(bw.open.bg_fill, |_| fills[0]),
                "{at}"
            );
            // the check mark is `fg_stroke`: its colour and its width
            let marks = [S::CHECKED, S::HOVER, S::PRESSED].map(|s| k.checkmark(s));
            let [mark_rest, mark_hover, mark_press] = &marks;
            let stated = [
                icon(mark_rest).map(color32),
                state_icon(mark_hover).map(color32),
                state_icon(mark_press).map(color32),
            ];
            if stated.iter().any(Option::is_some) {
                let colors = states(
                    stated,
                    bw.inactive.fg_stroke.color,
                    three(&own, |e| e.fg_stroke.color),
                );
                assert_eq!(three(w, |e| e.fg_stroke.color), colors, "{at}");
                assert_eq!(w.open.fg_stroke.color, colors[0], "{at}");
            }
            let state_mark = |s: S| {
                let m = k.checkmark(s);
                m.from_state
                    .contains(IconStated::STROKE_WIDTH)
                    .then_some(m.stroke_width)
                    .flatten()
                    .map(clamp_length)
            };
            let width_rest = k.checkmark(S::NONE).stroke_width.map(clamp_length);
            let widths = match width_rest {
                Some(width) => states(
                    [Some(width), state_mark(S::HOVER), state_mark(S::PRESSED)],
                    width,
                    three(&own, |e| e.fg_stroke.width),
                ),
                None => [
                    bw.inactive.fg_stroke.width,
                    state_mark(S::HOVER).unwrap_or(bw.hovered.fg_stroke.width),
                    state_mark(S::PRESSED).unwrap_or(bw.active.fg_stroke.width),
                ],
            };
            assert_eq!(
                three(w, |e| e.fg_stroke.width),
                widths,
                "{at}: the check mark's stroke"
            );
            // the pressed box has the pointer over it: kde-breeze states its hover line for a
            // press too (kde-more.md K166), which the query of `PRESSED` alone does not hold
            let press_over = k.indicator(S::PRESSED | S::HOVER);
            assert_borders(
                &at,
                scheme,
                (&c, &base),
                &rest,
                [&hover, &press_over],
                Some(FillField::Bg),
                false,
            );
            let label = k.label(S::NONE);
            assert_eq!(
                c.visuals.override_text_color,
                text_color_of(&label).or(base.visuals.override_text_color),
                "{at}"
            );
            assert_eq!(c.override_font_id, font_or(&label, &base), "{at}");
            // the row is the container's least height with no fonts to lay the label's line
            // on, else the indicator's width, else egui's own; never the base's button height
            let indicator = rest.min_size[0].map(clamp_length);
            assert_eq!(
                c.spacing.icon_width,
                indicator.unwrap_or(base.spacing.icon_width),
                "{at}"
            );
            assert_eq!(
                c.spacing.interact_size.y,
                k.container(S::NONE).min_size[1]
                    .map(clamp_length)
                    .or(indicator)
                    .unwrap_or(egui::style::Spacing::default().interact_size.y),
                "{at}"
            );
            assert_eq!(
                c.spacing.interact_size.x, base.spacing.interact_size.x,
                "{at}"
            );
            assert_eq!(c.spacing.icon_spacing, clamp_length(k.label_gap), "{at}");
            assert_eq!(
                c.visuals.disabled_alpha,
                k.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
            assert_eq!(c.text_styles, base.text_styles, "{at}");
        }
        Ok(())
    }

    /// §5.2 and §6.1's surface roles: `Tooltip` and `Popover` write their text colour into
    /// `noninteractive` alone and their size into Body; the interactive entries stay the base's.
    #[test]
    fn tooltip_and_popover_cells_write_their_rows() {
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            for role in [Role::Tooltip, Role::Popover] {
                let at = format!("{preset:?} {scheme:?} {role:?}");
                let (c, base, notes) = cell(&r, scheme, role);
                let text = if role == Role::Tooltip {
                    &r.tooltip.text
                } else {
                    &r.popover.text
                };
                assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
                let w = &c.visuals.widgets;
                let bw = &base.visuals.widgets;
                assert_eq!(
                    w.noninteractive.fg_stroke.color,
                    text_color_of(text).unwrap_or(bw.noninteractive.fg_stroke.color),
                    "{at}"
                );
                assert_eq!(
                    (&w.inactive, &w.hovered, &w.active, &w.open),
                    (&bw.inactive, &bw.hovered, &bw.active, &bw.open),
                    "{at}"
                );
                assert_eq!(
                    slot(&c, TextStyle::Body),
                    size_of(text).or(slot(&base, TextStyle::Body)),
                    "{at}"
                );
                assert_eq!(c.override_font_id, None, "{at}");
            }
        }
    }

    /// §5.2's Dialog rows: body text into `noninteractive`, body and title sizes into Body and
    /// Heading, the button gap into `item_spacing.x`.
    #[test]
    fn dialog_cell_writes_its_rows() {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Dialog);
            let d = &r.dialog;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.widgets.noninteractive.fg_stroke.color,
                text_color_of(&d.body)
                    .unwrap_or(base.visuals.widgets.noninteractive.fg_stroke.color),
                "{at}"
            );
            assert_eq!(
                c.visuals.widgets.inactive, base.visuals.widgets.inactive,
                "{at}"
            );
            assert_eq!(
                slot(&c, TextStyle::Body),
                size_of(&d.body).or(slot(&base, TextStyle::Body)),
                "{at}"
            );
            assert_eq!(
                slot(&c, TextStyle::Heading),
                size_of(&d.title).or(slot(&base, TextStyle::Heading)),
                "{at}"
            );
            assert_eq!(c.spacing.item_spacing.x, clamp_length(d.button_gap), "{at}");
            assert_eq!(
                c.spacing.item_spacing.y, base.spacing.item_spacing.y,
                "{at}"
            );
        }
    }

    /// §5.5's Scrollbar rows: the base's own thumb and track values again, the thumb at rest
    /// the handle of a view without the focus; the pressed thumb (D5) and the radius (§6.8) are
    /// `derived`'s, tested there.
    #[test]
    fn scrollbar_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Scrollbar);
            let sb = &r.scrollbar;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                Some(c.visuals.extreme_bg_color),
                fill_of(&sb.track(S::NONE), "scrollbar.track(NONE).fill")?
                    .or(Some(base.visuals.extreme_bg_color)),
                "{at}"
            );
            let rest = fill_of(
                &sb.thumb(S::UNFOCUSED_VIEW),
                "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            )?;
            let [idle, hovered, _] = states(
                [
                    rest,
                    state_fill_of(&sb.thumb(S::HOVER), "scrollbar.thumb(HOVER).fill")?,
                    None,
                ],
                bw.inactive.bg_fill,
                three(&own, |e| e.bg_fill),
            );
            assert_eq!(w.inactive.bg_fill, idle, "{at}");
            assert_eq!(
                w.open.bg_fill,
                rest.map_or(bw.open.bg_fill, |_| idle),
                "{at}"
            );
            assert_eq!(w.hovered.bg_fill, hovered, "{at}");
            assert_eq!(
                c.spacing.scroll.handle_min_length,
                clamp_length(sb.min_thumb_length),
                "{at}"
            );
            assert!(!c.spacing.scroll.foreground_color, "{at}");
        }
        Ok(())
    }

    /// §5.5's Slider rows the role function writes: the fill colour on `selection.bg_fill`, the
    /// rail on {inactive,open} `bg_fill`; the handle's hover and press (D6) are `derived`'s.
    #[test]
    fn slider_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Slider);
            let sl = &r.slider;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.selection.bg_fill,
                fill_of(&sl.active_track(S::NONE), "slider.active_track(NONE).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert!(c.visuals.slider_trailing_fill, "{at}");
            assert_eq!(
                c.visuals.handle_shape,
                egui::style::HandleShape::Circle,
                "{at}"
            );
            let rail = fill_of(&sl.track(S::NONE), "slider.track(NONE).fill")?;
            assert_eq!(
                w.inactive.bg_fill,
                rail.unwrap_or(bw.inactive.bg_fill),
                "{at}"
            );
            assert_eq!(w.open.bg_fill, rail.unwrap_or(bw.open.bg_fill), "{at}");
            // the rail's radius unstated: egui's own, not the base's button corners; stated,
            // `derived`'s (D4)
            if crate::radius_of(&sl.track(S::NONE)).is_none() {
                let own = scheme.default_style().visuals.widgets;
                assert_eq!(
                    w.inactive.corner_radius, own.inactive.corner_radius,
                    "{at}: egui's own rail radius"
                );
                // the box of the number keeps its shape under the pointer, pressed and typed in
                for (state, entry) in [("hovered", w.hovered), ("active", w.active)] {
                    assert_eq!(
                        entry.corner_radius, w.inactive.corner_radius,
                        "{at}: {state}"
                    );
                }
            }
            assert_eq!(
                c.visuals.disabled_alpha,
                sl.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
        }
        Ok(())
    }

    /// §5.5's ProgressBar rows: fill, track, height, and the label gap from the track's left
    /// padding.
    #[test]
    fn progress_bar_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::ProgressBar);
            let p = &r.progress_bar;
            let track = p.track(S::NONE);
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.selection.bg_fill,
                fill_of(&p.fill(S::NONE), "progress_bar.fill(NONE).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.extreme_bg_color,
                fill_of(&track, "progress_bar.track(NONE).fill")?
                    .unwrap_or(base.visuals.extreme_bg_color),
                "{at}"
            );
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(track.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            let [_, _, _, left] = sides_of(&track);
            assert_eq!(
                c.spacing.item_spacing.x,
                length_or(left, base.spacing.item_spacing.x),
                "{at}"
            );
        }
        Ok(())
    }

    /// kde-breeze with another font family: the core takes away the tab's padding above and below
    /// that it derived from Breeze's face (core round 8), and the tab's cell keeps egui's own there,
    /// the padding at its sides as unpatched, with no note of a missing row.
    #[test]
    fn after_a_face_patch_a_tab_keeps_egui_s_padding_above_and_below() -> TestResult {
        let patch = native_theme::ThemePatch::new().font_family("Some Other Sans");
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let r = resolved(Preset::KdeBreeze, scheme);
            let patched = Theme::preset(Preset::KdeBreeze)
                .with_patch(patch.clone())
                .resolve(&match scheme {
                    egui::Theme::Light => ThemeContext::light(),
                    egui::Theme::Dark => ThemeContext::dark(),
                });
            let [top, _, bottom, _] = sides_of(&patched.tab.tab(S::NONE));
            assert_eq!((top, bottom), (None, None), "{scheme:?}: the case");
            let (c, base, notes) = cell(&patched, scheme, Role::Tab);
            assert!(unknown(Preset::KdeBreeze, &notes).is_empty(), "{notes:?}");
            let (rest, _, _) = cell(&r, scheme, Role::Tab);
            assert_eq!(
                c.spacing.button_padding,
                egui::vec2(rest.spacing.button_padding.x, base.spacing.button_padding.y),
                "{scheme:?}"
            );
        }
        Ok(())
    }

    /// §5.6's Tab rows: the resting fill, the hover as given in its place (C17's row highlight), the
    /// hover text colour into {hovered,active}, the border in all five, the selected tab on
    /// `selection.*` (§6.2), the bar on `panel_fill`.
    #[test]
    fn tab_cell_writes_its_rows() -> TestResult {
        let mut lined = 0;
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Tab);
            let tb = &r.tab;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| tb.tab(s));
            let rest_fill = fill_of(&rest, "tab.tab(NONE).fill")?;
            let fills = states(
                [
                    rest_fill,
                    state_fill_of(&hover, "tab.tab(HOVER).fill")?,
                    state_fill_of(&press, "tab.tab(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(three(w, |e| e.weak_bg_fill), fills, "{at}");
            assert_eq!(
                w.open.weak_bg_fill,
                rest_fill.map_or(bw.open.weak_bg_fill, |_| fills[0]),
                "{at}"
            );
            let rest_text = text_color_of(&tb.label(S::NONE));
            let texts = states(
                [
                    rest_text,
                    state_text_color_of(&tb.label(S::HOVER)),
                    state_text_color_of(&tb.label(S::PRESSED)),
                ],
                bw.inactive.fg_stroke.color,
                three(&own, |e| e.fg_stroke.color),
            );
            assert_eq!(three(w, |e| e.fg_stroke.color), texts, "{at}");
            assert_eq!(w.open.fg_stroke.color, texts[0], "{at}");
            assert_eq!(
                w.noninteractive.fg_stroke.color,
                rest_text.map_or(bw.noninteractive.fg_stroke.color, |_| texts[0]),
                "{at}"
            );
            // the selected tab's outline is the tab's (the table of homes' `tab.border` rows), as
            // a tab bar draws it (K249), in a state too where the theme states a tab's for it
            let selected = tb.tab(S::SELECTED);
            let [hovered, pressed] =
                [(S::HOVER, &hover), (S::PRESSED, &press)].map(|(s, alone)| {
                    let mut own = tb.tab(TabQuery::new(s | S::SELECTED).asking(s));
                    if alone.from_state.contains(PartStated::STROKE) {
                        own.from_state = alone.from_state;
                    }
                    crate::mapping::build::drawn_tab(&own)
                });
            assert_borders(
                &at,
                scheme,
                (&c, &base),
                &crate::mapping::build::drawn_tab(&selected),
                [&hovered, &pressed],
                Some(FillField::Weak),
                true,
            );
            // the selected tab's fill as the theme states it for the query, by a rule for
            // `SELECTED` or the tab's own
            assert_eq!(
                c.visuals.selection.bg_fill,
                fill_of(&selected, "tab.tab(SELECTED).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                state_text_color_of(&tb.label(S::SELECTED))
                    .unwrap_or(base.visuals.selection.stroke.color),
                "{at}"
            );
            assert_eq!(
                c.visuals.panel_fill,
                fill_of(&tb.bar(S::NONE), "tab.bar(NONE).fill")?.unwrap_or(base.visuals.panel_fill),
                "{at}"
            );
            // where the label's line and the padding above and below it are stated, the tab is
            // the line and that padding high, at least its least height, and its vertical
            // padding half a point less, floored (K252, `tab_height`)
            let least = length_or(rest.min_size[1], base.spacing.interact_size.y);
            // every tab's padding counts from the inner edge of the selected tab's line, each
            // side with that line's own width (S §2, `TabWidget`)
            let line = crate::convert::part_line_widths(&tb.tab(S::SELECTED));
            let padding = button_padding_outside(
                base.spacing.button_padding,
                padding_with_lines(sides_of(&rest), line),
            );
            let label = tb.label(S::NONE);
            let sides = PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM;
            let (height, padding) =
                if label.stated.contains(TextStated::LINE_HEIGHT) && rest.stated.contains(sides) {
                    lined += 1;
                    (
                        least.max(label.line_height + 2.0 * padding.y),
                        egui::vec2(padding.x, (padding.y - 0.5).floor().max(0.0)),
                    )
                } else {
                    (least, padding)
                };
            assert_eq!(c.spacing.interact_size.y, height, "{at}");
            assert_eq!(c.spacing.button_padding, padding, "{at}");
            assert_eq!(
                c.spacing.item_spacing.x,
                length_or(tb.item_gap, base.spacing.item_spacing.x),
                "{at}: tab.item_gap, egui's own where unstated"
            );
            assert_eq!(
                slot(&c, TextStyle::Body),
                size_of(&tb.label(S::NONE)).or(slot(&base, TextStyle::Body)),
                "{at}"
            );
        }
        assert!(
            lined > 0,
            "no preset states a tab's line: the K252 arm proves nothing"
        );
        Ok(())
    }

    /// §5.6's three panel roles and §6.1's container-edge rule: the panel fill, the text colour
    /// in all five entries, the border stroke into `noninteractive` alone, no radius (§5.6).
    #[test]
    fn panel_role_cells_write_their_rows() {
        for (preset, scheme) in every() {
            let r = resolved(preset, scheme);
            for role in [Role::Sidebar, Role::Toolbar, Role::StatusBar] {
                let at = format!("{preset:?} {scheme:?} {role:?}");
                let (c, base, notes) = cell(&r, scheme, role);
                let (panel, text, [hover, press]) = match role {
                    Role::Sidebar => (
                        r.sidebar.container(S::NONE),
                        r.sidebar.item_label(S::NONE),
                        [S::HOVER, S::PRESSED]
                            .map(|s| state_text_color_of(&r.sidebar.item_label(s))),
                    ),
                    Role::Toolbar => (
                        r.toolbar.bar(S::NONE),
                        r.toolbar.button_label(S::NONE),
                        [S::HOVER, S::PRESSED]
                            .map(|s| state_text_color_of(&r.toolbar.button_label(s))),
                    ),
                    _ => (
                        r.status_bar.bar.clone(),
                        r.status_bar.label.clone(),
                        [None, None],
                    ),
                };
                let w = &c.visuals.widgets;
                let bw = &base.visuals.widgets;
                let own = scheme.default_style().visuals.widgets;
                assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
                assert_eq!(
                    Ok(Some(c.visuals.panel_fill)),
                    fill_of(&panel, "the panel's fill")
                        .map(|f| f.or(Some(base.visuals.panel_fill))),
                    "{at}"
                );
                let rest = text_color_of(&text);
                if rest.is_some() || hover.is_some() || press.is_some() {
                    let texts = states(
                        [rest, hover, press],
                        bw.inactive.fg_stroke.color,
                        three(&own, |e| e.fg_stroke.color),
                    );
                    assert_eq!(three(w, |e| e.fg_stroke.color), texts, "{at}");
                    assert_eq!(w.open.fg_stroke.color, texts[0], "{at}");
                }
                assert_eq!(
                    w.noninteractive.fg_stroke.color,
                    rest.unwrap_or(bw.noninteractive.fg_stroke.color),
                    "{at}"
                );
                // a line on the one side egui paints the separator on is that line (E8)
                let key = match role {
                    Role::Sidebar => "sidebar",
                    Role::Toolbar => "toolbar",
                    _ => "status_bar",
                };
                let facing = crate::mapping::build::panel_facing_line(&panel, key);
                // a bar whose frame draws its stated stroke keeps the base's line, the panel
                // showing none (datums-decision §15, `mapping::build::bar_frame_draws`)
                let framed = crate::mapping::build::bar_frame_draws_stroke(&panel, key);
                // a toolbar that draws no line of its own takes its separator's (review AK,
                // S4, `mapping::build::separator_takes`)
                let separator = r.toolbar.separator(S::NONE);
                let (line_color, line_width) = if role == Role::Toolbar
                    && crate::mapping::build::separator_takes(&panel, &separator)
                {
                    (crate::fill_color(&separator), separator.min_size[0])
                } else if framed {
                    (None, None)
                } else {
                    (
                        facing
                            .map(|(_, c)| crate::convert::to_color32(c))
                            .or_else(|| stroke_color_of(&panel)),
                        facing.map(|(w, _)| w).or_else(|| stroke_width_of(&panel)),
                    )
                };
                assert_eq!(
                    w.noninteractive.bg_stroke.color,
                    line_color.unwrap_or(bw.noninteractive.bg_stroke.color),
                    "{at}"
                );
                assert_eq!(
                    w.noninteractive.bg_stroke.width,
                    length_or(line_width, bw.noninteractive.bg_stroke.width),
                    "{at}"
                );
                assert_eq!(
                    w.noninteractive.corner_radius, bw.noninteractive.corner_radius,
                    "{at}: the radius is the Panel frame's"
                );
                // hovered and active keep the base's resting stroke colour, not the button's
                // hover and focus border; a toolbar's take its buttons' outline where stated
                // (D7, `toolbar_writes_its_buttons`)
                let outlined = role == Role::Toolbar
                    && [S::HOVER, S::PRESSED]
                        .iter()
                        .any(|s| r.toolbar.button(*s).from_state.contains(PartStated::STROKE));
                assert_eq!(w.inactive.bg_stroke, bw.inactive.bg_stroke, "{at}");
                assert_eq!(w.open.bg_stroke, bw.open.bg_stroke, "{at}");
                if !outlined {
                    for (e, be) in [(&w.hovered, &bw.hovered), (&w.active, &bw.active)] {
                        assert_eq!(
                            e.bg_stroke,
                            egui::Stroke::new(be.bg_stroke.width, bw.inactive.bg_stroke.color),
                            "{at}: no outline on the panel's buttons but the toolbar's"
                        );
                    }
                }
                // a tool button's corners where the theme states them, in the four entries
                let button = r.toolbar.button(S::NONE);
                for (e, be) in [
                    (&w.inactive, &bw.inactive),
                    (&w.hovered, &bw.hovered),
                    (&w.active, &bw.active),
                    (&w.open, &bw.open),
                ] {
                    let want = match radius_of(&button) {
                        Some(radius) if role == Role::Toolbar => {
                            to_corner_radius(bw.inactive.corner_radius, radius)
                        }
                        _ => be.corner_radius,
                    };
                    assert_eq!(e.corner_radius, want, "{at}");
                }
                assert_eq!(
                    slot(&c, TextStyle::Body),
                    size_of(&text).or(slot(&base, TextStyle::Body)),
                    "{at}"
                );
            }
        }
    }

    /// The panel roles' own rows beyond the shared ones: the sidebar's hover highlight and
    /// selection; the toolbar's item gap, its buttons' fill and corners at rest, their hover
    /// and pressed fills as given and their hover and pressed outline (D7), each where
    /// stated.
    #[test]
    fn sidebar_and_toolbar_write_their_own_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, _) = cell(&r, scheme, Role::Sidebar);
            let sb = &r.sidebar;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            let [_, hovered, active] = states(
                [
                    None,
                    state_fill_of(&sb.item(S::HOVER), "sidebar.item(HOVER).fill")?,
                    state_fill_of(&sb.item(S::PRESSED), "sidebar.item(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(w.hovered.weak_bg_fill, hovered, "{at}");
            assert_eq!(w.active.weak_bg_fill, active, "{at}");
            assert_eq!(w.inactive.weak_bg_fill, bw.inactive.weak_bg_fill, "{at}");
            assert_eq!(
                c.visuals.selection.bg_fill,
                state_fill_of(&sb.item(S::SELECTED), "sidebar.item(SELECTED).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                state_text_color_of(&sb.item_label(S::SELECTED))
                    .unwrap_or(base.visuals.selection.stroke.color),
                "{at}"
            );
            let (c, base, _) = cell(&r, scheme, Role::Toolbar);
            let tb = &r.toolbar;
            assert_eq!(
                c.spacing.item_spacing.x,
                length_or(tb.item_gap, base.spacing.item_spacing.x),
                "{at}"
            );
            // D7: a flat tool button's hover and pressed fills and its outline as given where
            // stated
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| tb.button(s));
            assert_eq!(
                c.spacing.button_padding,
                padding_inside(&rest, &rest, base.spacing.button_padding),
                "{at}: a tool button's padding inside its line, the base's where unstated"
            );
            assert_eq!(
                w.inactive.weak_bg_fill,
                fill_of(&rest, "toolbar.button(NONE).fill")?.unwrap_or(bw.inactive.weak_bg_fill),
                "{at}"
            );
            assert_eq!(
                w.hovered.weak_bg_fill,
                state_fill_of(&hover, "toolbar.button(HOVER).fill")?
                    .unwrap_or(bw.hovered.weak_bg_fill),
                "{at}"
            );
            assert_eq!(
                w.active.weak_bg_fill,
                state_fill_of(&press, "toolbar.button(PRESSED).fill")?
                    .unwrap_or(bw.active.weak_bg_fill),
                "{at}"
            );
            let stated = |p: &PartStyle| {
                if !p.from_state.contains(PartStated::STROKE) {
                    return None;
                }
                match p.stroke.prevailing() {
                    Stroke::None => Some(egui::Color32::TRANSPARENT),
                    _ => stroke_color_of(p),
                }
            };
            if [&hover, &press]
                .iter()
                .any(|p| p.from_state.contains(PartStated::STROKE))
            {
                let rest_color = w.inactive.bg_stroke.color;
                let hovered = stated(&hover).unwrap_or(by_rule_0(
                    own.hovered.bg_stroke.color,
                    own.inactive.bg_stroke.color,
                    rest_color,
                ));
                let pressed = stated(&press).unwrap_or(by_rule_0(
                    own.active.bg_stroke.color,
                    own.inactive.bg_stroke.color,
                    rest_color,
                ));
                assert_eq!(w.hovered.bg_stroke.color, hovered, "{at}");
                assert_eq!(w.active.bg_stroke.color, pressed, "{at}");
                assert_eq!(
                    w.hovered.bg_stroke.width,
                    state_width(&hover).unwrap_or(by_rule_0(
                        own.hovered.bg_stroke.width,
                        own.inactive.bg_stroke.width,
                        bw.hovered.bg_stroke.width
                    )),
                    "{at}"
                );
                assert_eq!(
                    w.active.bg_stroke.width,
                    state_width(&press).unwrap_or(by_rule_0(
                        own.active.bg_stroke.width,
                        own.inactive.bg_stroke.width,
                        bw.active.bg_stroke.width
                    )),
                    "{at}"
                );
            } else {
                assert_eq!(
                    w.hovered.bg_stroke.color, w.inactive.bg_stroke.color,
                    "{at}"
                );
                assert_eq!(w.active.bg_stroke.color, w.inactive.bg_stroke.color, "{at}");
            }
            assert_eq!(w.inactive.bg_fill, bw.inactive.bg_fill, "{at}");
            assert_eq!(w.inactive.bg_stroke, bw.inactive.bg_stroke, "{at}");
            assert_eq!(
                w.inactive.fg_stroke.color,
                text_color_of(&tb.button_label(S::NONE)).unwrap_or(bw.inactive.fg_stroke.color),
                "{at}"
            );
        }
        let breeze = resolved(Preset::KdeBreeze, egui::Theme::Dark).toolbar;
        assert!(
            breeze
                .button(S::HOVER)
                .from_state
                .contains(PartStated::FILL)
                && breeze
                    .button(S::HOVER)
                    .from_state
                    .contains(PartStated::STROKE)
                && breeze
                    .button(S::PRESSED)
                    .from_state
                    .contains(PartStated::FILL),
            "kde-breeze states the three, so the stated paths are met"
        );
        Ok(())
    }

    /// §5.4's List rows: the grid line on `noninteractive.bg_stroke` as given, the row height,
    /// the hover highlight on {hovered,active} `bg_fill`, the cell and header text colours.
    #[test]
    fn list_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::List);
            let l = &r.list;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            let highlight = [
                state_fill_of(&l.highlight(S::HOVER), "list.highlight(HOVER).fill")?,
                state_fill_of(&l.highlight(S::PRESSED), "list.highlight(PRESSED).fill")?,
            ];
            // The notes a preset may cause here: a clear row highlight (macos-monterey's
            // hovered row), a transparent fill written as given.
            let clear: Vec<Note> = highlight
                .iter()
                .zip(["list.highlight(HOVER).fill", "list.highlight(PRESSED).fill"])
                .filter(|(fill, _)| fill.is_some_and(|f| f.a() == 0))
                .map(|(_, path)| Note::TransparentFill { path })
                .collect();
            assert_eq!(
                unknown(preset, &notes),
                clear.iter().collect::<Vec<_>>(),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.bg_fill,
                state_fill_of(&l.highlight(S::SELECTED), "list.highlight(SELECTED).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                state_text_color_of(&l.item_label(S::SELECTED))
                    .unwrap_or(base.visuals.selection.stroke.color),
                "{at}"
            );
            assert_eq!(
                w.noninteractive.bg_stroke.color,
                color32(l.grid_color),
                "{at}"
            );
            let container = l.container(S::NONE);
            assert_eq!(
                w.noninteractive.bg_stroke.width,
                length_or(
                    stroke_width_of(&container),
                    bw.noninteractive.bg_stroke.width
                ),
                "{at}"
            );
            assert_eq!(
                w.noninteractive.corner_radius,
                corners_or(&container, bw.noninteractive.corner_radius),
                "{at}"
            );
            // §2 *Unstated sizes*: egui's own row where the theme states none
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(
                    l.row(S::NONE).min_size[1],
                    scheme.default_style().spacing.interact_size.y
                ),
                "{at}"
            );
            let [hover, press] = highlight;
            let [_, hovered, active] = states(
                [None, hover, press],
                bw.inactive.bg_fill,
                three(&own, |e| e.bg_fill),
            );
            assert_eq!(w.hovered.bg_fill, hovered, "{at}");
            assert_eq!(w.active.bg_fill, active, "{at}");
            assert_eq!(w.inactive.bg_fill, bw.inactive.bg_fill, "{at}");
            assert_eq!(
                w.noninteractive.fg_stroke.color,
                text_color_of(&l.item_label(S::NONE)).unwrap_or(bw.noninteractive.fg_stroke.color),
                "{at}"
            );
            assert_eq!(
                w.active.fg_stroke.color,
                text_color_of(&l.header_label(S::NONE)).unwrap_or(bw.active.fg_stroke.color),
                "{at}"
            );
            assert_eq!(
                slot(&c, TextStyle::Body),
                size_of(&l.item_label(S::NONE)).or(slot(&base, TextStyle::Body)),
                "{at}"
            );
        }
        Ok(())
    }

    /// A status bar's items are `status_bar.item_gap` apart where stated, the scope's
    /// `item_spacing.x` (kde-breeze's 6, kde-more.md K811, is the base's gap too, so a patch
    /// states another; adwaita's 4, gnome-black-box.md GN-76). The patch's 11 is test data, no
    /// platform's value.
    #[test]
    fn a_status_bars_items_are_its_stated_gap_apart() -> Result<(), String> {
        let patch = ThemePatch::from_toml("[widgets.status_bar]\nitem_gap = 11.0\n")
            .map_err(|e| e.to_string())?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut r = resolved(Preset::KdeBreeze, scheme);
            assert_eq!(r.status_bar.item_gap, Some(6.0), "kde-more.md K811");
            r.apply_patch(&patch);
            let (c, base, _) = cell(&r, scheme, Role::StatusBar);
            assert_eq!(c.spacing.item_spacing.x, 11.0, "{scheme:?}");
            assert_ne!(
                base.spacing.item_spacing.x, 11.0,
                "{scheme:?}: the test proves nothing"
            );
            let r = resolved(Preset::Adwaita, scheme);
            let gap = r
                .status_bar
                .item_gap
                .ok_or("adwaita states its gap (GN-76)")?;
            let (c, _, _) = cell(&r, scheme, Role::StatusBar);
            assert_eq!(c.spacing.item_spacing.x, gap, "{scheme:?}: adwaita");
        }
        Ok(())
    }

    /// A tool button's padding stated by a rule is the toolbar cell's `button_padding`, its
    /// resting line's width inside each side (§5 intro), not the push button's: kde-breeze with
    /// a padding and a line laid over its tool button. Test data, no platform's value.
    #[test]
    fn a_tool_buttons_stated_padding_is_the_toolbar_cells() {
        use native_theme::{ToolbarPatch, ToolbarRule, WidgetPatchMap};
        let line = Stroke::uniform(2.0, native_theme::Color::rgb(0.1, 0.2, 0.3));
        let padding = Edges::new(3.0, 7.0, 5.0, 9.0);
        let patch =
            ThemePatch::new().widget_rules(WidgetPatchMap::new().toolbar(
                ToolbarPatch::new().rule(
                    ToolbarRule::new().button(PartPatch::new().padding(padding).stroke(line)),
                ),
            ));
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut r = resolved(Preset::KdeBreeze, scheme);
            r.apply_patch(&patch);
            let (c, base, _) = cell(&r, scheme, Role::Toolbar);
            // the mean of each pair (§5's pair rule), with the 2 px line inside each side
            assert_eq!(
                c.spacing.button_padding,
                egui::vec2(f32::midpoint(7.0, 9.0) + 2.0, f32::midpoint(3.0, 5.0) + 2.0),
                "{scheme:?}"
            );
            let (push, _, _) = cell(&r, scheme, Role::Button);
            assert_ne!(
                c.spacing.button_padding, push.spacing.button_padding,
                "{scheme:?}: the test proves nothing"
            );
            assert_ne!(c.spacing.button_padding, base.spacing.button_padding);
        }
    }

    /// The table's cell margin under every bundled preset, kde-breeze among them, which states a
    /// padding of the table's rows apart from the plain list's: egui's own with each side the
    /// table's row states laid over it, rounded as `to_margin` rounds.
    #[test]
    fn the_list_cells_table_margin_is_the_table_rows_padding() {
        let mut stated = 0usize;
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, _, _) = cell(&r, scheme, Role::List);
            let own = scheme.default_style().visuals.table.cell_margin;
            let row = ListQuery::new(S::NONE).variant(ListKind {
                variant: ListVariant::Table,
                alternate: false,
            });
            let [top, right, bottom, left] = sides_of(&r.list.row(row));
            let side = |v: Option<f32>, own: i8| v.map_or(own, i8_from_f32_saturating);
            assert_eq!(
                c.visuals.table.cell_margin,
                egui::Margin {
                    left: side(left, own.left),
                    right: side(right, own.right),
                    top: side(top, own.top),
                    bottom: side(bottom, own.bottom),
                },
                "{at}"
            );
            if preset == Preset::KdeBreeze {
                assert!(
                    [top, right, bottom, left].iter().all(Option::is_some),
                    "{at}: the table's row states every side"
                );
                stated += 1;
            }
        }
        assert_eq!(stated, 2, "kde-breeze in both schemes");
    }

    /// The table's fills and its cell margin are the table's, not the plain list's: kde-breeze
    /// with rules for the table alone (`ListVariant::Table`), each of which states another of
    /// the plain list's fills, and the row's left and right padding above and below it.
    #[test]
    fn the_list_cells_table_is_read_with_the_tables_query() -> TestResult {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let plain = resolved(Preset::KdeBreeze, scheme);
            let l = &plain.list;
            let striped = ListQuery::new(S::NONE).variant(ListKind {
                variant: ListVariant::Plain,
                alternate: true,
            });
            // the header, its line, the hovered, the selected and the alternate row
            let parts = [
                l.header(S::NONE),
                l.header_separator(S::NONE),
                l.highlight(S::HOVER),
                l.highlight(S::SELECTED),
                l.row(striped),
            ];
            let color = |part: &PartStyle| {
                fill_of(part, "the plain list's fill")
                    .ok()
                    .flatten()
                    .ok_or("kde-breeze states the plain list's fill")
            };
            let [header, line, hovered, selected, stripe] = &parts;
            // the fill each of the table's rules states, the next part's
            let patched = [line, hovered, selected, stripe, header];
            for (part, other) in parts.iter().zip(patched) {
                assert_ne!(color(part)?, color(other)?, "{scheme:?}: the rule changes");
            }
            let [table_header, _, table_hovered, table_selected, table_stripe] =
                patched.map(|part| PartPatch::new().fill(part.fill.clone()));
            // the line under the header is the bottom side of the header's own stroke, not the
            // separator's fill, which the table's rules leave as the plain list's
            let line_color = hovered
                .fill
                .fallback_color()
                .ok_or("kde-breeze states the hovered row's fill")?;
            let table_header = table_header.stroke(Stroke::uniform(1.0, line_color));
            let row = l.row(S::NONE).padding;
            let padding = Edges::new(row.left, row.right, row.right, row.left);
            assert!(
                padding.top != row.top && padding.bottom != row.bottom,
                "{scheme:?}: the rule changes the padding"
            );
            let rule = |states: S| ListRule::new().variant(ListVariant::Table).states(states);
            let patch = ThemePatch::new()
                .list(
                    rule(S::NONE)
                        .header(table_header)
                        .row(PartPatch::new().padding(padding)),
                )
                .list(rule(S::HOVER).highlight(table_hovered))
                .list(rule(S::SELECTED).highlight(table_selected))
                .list(rule(S::NONE).alternate(true).row(table_stripe));
            let mut r = plain.clone();
            r.apply_patch(&patch);

            let (c, _, _) = cell(&r, scheme, Role::List);
            let table = c.visuals.table;
            let [header, line, hovered, selected, stripe] = patched;
            assert_eq!(table.header_fill, color(header)?, "{scheme:?}: the header");
            assert_eq!(
                table.header_stroke.color,
                color(line)?,
                "{scheme:?}: the line under the header"
            );
            assert_eq!(
                table.hovered_row_fill,
                Some(color(hovered)?),
                "{scheme:?}: the hovered row"
            );
            assert_eq!(
                table.selected_row_fill,
                Some(color(selected)?),
                "{scheme:?}: the selected row"
            );
            assert_eq!(
                table.stripe_fill,
                Some(color(stripe)?),
                "{scheme:?}: the alternate row"
            );
            assert_eq!(
                (table.cell_margin.top, table.cell_margin.bottom),
                (
                    i8_from_f32_saturating(padding.top),
                    i8_from_f32_saturating(padding.bottom)
                ),
                "{scheme:?}: the row's top and bottom padding"
            );
        }
        Ok(())
    }

    /// §5.5's Separator rows: the line's own colour, no opacity fold (§5.1), and its width.
    #[test]
    fn separator_cell_writes_its_rows() {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Separator);
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            let e = &c.visuals.widgets.noninteractive;
            assert_eq!(
                e.bg_stroke,
                egui::Stroke::new(
                    clamp_length(r.separator.thickness),
                    color32(r.separator.color)
                ),
                "{at}"
            );
            assert_eq!(
                c.visuals.widgets.inactive, base.visuals.widgets.inactive,
                "{at}"
            );
        }
    }

    /// §5.3's Switch rows: the checked track on `selection.bg_fill` (§6.2), the unchecked
    /// track with its hover layer composited (C17), the track radius in all five entries.
    #[test]
    fn switch_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Switch);
            let sw = &r.switch;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.selection.bg_fill,
                state_fill_of(&sw.track(S::CHECKED), "switch.track(CHECKED).fill")?
                    .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke, base.visuals.selection.stroke,
                "{at}"
            );
            let [rest, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| sw.track(s));
            let rest_fill = fill_of(&rest, "switch.track(NONE).fill")?;
            let fills = states(
                [
                    rest_fill,
                    state_fill_of(&hover, "switch.track(HOVER).fill")?,
                    state_fill_of(&press, "switch.track(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(three(w, |e| e.weak_bg_fill), fills, "{at}");
            assert_eq!(
                w.open.weak_bg_fill,
                rest_fill.map_or(bw.open.weak_bg_fill, |_| fills[0]),
                "{at}"
            );
            // hovered and active keep the base's resting stroke colour, not the button's hover
            // and focus border
            let strokes = [
                bw.noninteractive.bg_stroke,
                bw.inactive.bg_stroke,
                egui::Stroke::new(bw.hovered.bg_stroke.width, bw.inactive.bg_stroke.color),
                egui::Stroke::new(bw.active.bg_stroke.width, bw.inactive.bg_stroke.color),
                bw.open.bg_stroke,
            ];
            for ((e, be), stroke) in all5(w).into_iter().zip(all5(bw)).zip(strokes) {
                assert_eq!(e.corner_radius, corners_or(&rest, be.corner_radius), "{at}");
                assert_eq!(e.bg_stroke, stroke, "{at}: the switch draws no border");
            }
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(rest.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            assert_eq!(
                c.visuals.disabled_alpha,
                sw.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
        }
        Ok(())
    }

    /// §5.5's Spinner row the role function writes: the arc on `active.fg_stroke.color` (I2); the
    /// size (D3) is `derived`'s.
    #[test]
    fn spinner_cell_writes_its_rows() {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Spinner);
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.widgets.active.fg_stroke.color,
                color32(r.spinner.color),
                "{at}"
            );
            assert_eq!(
                c.visuals.widgets.inactive, base.visuals.widgets.inactive,
                "{at}"
            );
        }
    }

    /// §5.4's ComboBox and §5.3's SegmentedControl rows: a framed control's fill with its
    /// hover layer composited (C17), its text in all five entries, its border in all five, a
    /// combo box's `hovered` and `active` taking `combo_box.field(HOVER).stroke.color` where stated.
    #[test]
    fn combo_box_and_segmented_control_cells_write_their_rows() -> TestResult {
        // E10: kde-breeze light draws an open combo box as Breeze's pressed button, `Button`
        // mixed 0.3 towards `Highlight`, framed in `Highlight` (docs/platform-facts.md §2.24);
        // adwaita states neither, and its open box is its resting one
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let (c, _, _) = cell(&r, egui::Theme::Light, Role::ComboBox);
        let open = &c.visuals.widgets.open;
        assert_eq!(open.weak_bg_fill, egui::Color32::from_rgb(0xc3, 0xe5, 0xf6));
        assert_eq!(
            open.bg_stroke.color,
            egui::Color32::from_rgb(0x3d, 0xae, 0xe9)
        );
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let (c, _, _) = cell(&r, egui::Theme::Light, Role::ComboBox);
        assert_eq!(c.visuals.widgets.open, c.visuals.widgets.inactive);
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::ComboBox);
            let cb = &r.combo_box;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            let [rest, hover, press, opened] =
                [S::NONE, S::HOVER, S::PRESSED, S::OPEN].map(|s| cb.field(s));
            let rest_fill = fill_of(&rest, "combo_box.field(NONE).fill")?;
            let fills = states(
                [
                    rest_fill,
                    state_fill_of(&hover, "combo_box.field(HOVER).fill")?,
                    state_fill_of(&press, "combo_box.field(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(three(w, |e| e.weak_bg_fill), fills, "{at}");
            // E10: the open field as given where stated, else the resting one
            assert_eq!(
                w.open.weak_bg_fill,
                state_fill_of(&opened, "combo_box.field(OPEN).fill")?
                    .unwrap_or(rest_fill.map_or(bw.open.weak_bg_fill, |_| fills[0])),
                "{at}"
            );
            assert_texts(
                &at,
                scheme,
                (&c, &base),
                [S::NONE, S::HOVER, S::PRESSED].map(|s| cb.label(s)),
            );
            let open_border = opened
                .from_state
                .contains(PartStated::STROKE)
                .then(|| stroke_color_of(&opened))
                .flatten();
            assert_borders_open(
                &at,
                scheme,
                (&c, &base),
                &rest,
                [&hover, &press],
                Some(FillField::Weak),
                false,
                open_border,
            );
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(rest.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            let chevron = cb.chevron(S::NONE);
            assert_eq!(
                c.spacing.icon_width,
                length_or(
                    chevron
                        .stated
                        .contains(IconStated::SIZE)
                        .then_some(chevron.size),
                    base.spacing.icon_width
                ),
                "{at}"
            );
            assert_eq!(
                c.override_font_id,
                font_or(&cb.label(S::NONE), &base),
                "{at}"
            );
            assert_eq!(c.text_styles, base.text_styles, "{at}");
            assert_eq!(
                c.spacing.button_padding,
                padding_or(&rest, base.spacing.button_padding),
                "{at}"
            );
            assert_eq!(
                c.visuals.disabled_alpha,
                cb.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );

            let (c, base, notes) = cell(&r, scheme, Role::SegmentedControl);
            let sc = &r.segmented_control;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            let track = sc.track(S::NONE);
            let [segment, hover, press] = [S::NONE, S::HOVER, S::PRESSED].map(|s| sc.segment(s));
            let rest_fill = fill_of(&track, "segmented_control.track(NONE).fill")?;
            let fills = states(
                [
                    rest_fill,
                    state_fill_of(&hover, "segmented_control.segment(HOVER).fill")?,
                    state_fill_of(&press, "segmented_control.segment(PRESSED).fill")?,
                ],
                bw.inactive.weak_bg_fill,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(three(w, |e| e.weak_bg_fill), fills, "{at}");
            assert_texts(
                &at,
                scheme,
                (&c, &base),
                [S::NONE, S::HOVER, S::PRESSED].map(|s| sc.label(s)),
            );
            assert_borders(
                &at,
                scheme,
                (&c, &base),
                &track,
                [&hover, &press],
                Some(FillField::Weak),
                true,
            );
            assert_eq!(
                c.visuals.selection.bg_fill,
                state_fill_of(
                    &sc.segment(S::SELECTED),
                    "segmented_control.segment(SELECTED).fill"
                )?
                .unwrap_or(base.visuals.selection.bg_fill),
                "{at}"
            );
            assert_eq!(
                c.visuals.selection.stroke.color,
                state_text_color_of(&sc.label(S::SELECTED))
                    .unwrap_or(base.visuals.selection.stroke.color),
                "{at}"
            );
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(segment.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            assert_eq!(
                c.spacing.item_spacing.x,
                clamp_length(sc.separator_width),
                "{at}"
            );
            assert_eq!(
                c.override_font_id,
                font_or(&sc.label(S::NONE), &base),
                "{at}"
            );
            assert_eq!(
                c.spacing.button_padding,
                padding_inside(&segment, &track, base.spacing.button_padding),
                "{at}"
            );
            assert_eq!(
                c.visuals.disabled_alpha,
                sc.disabled_opacity
                    .map_or(base.visuals.disabled_alpha, unit_interval),
                "{at}"
            );
        }
        Ok(())
    }

    /// A role's text colours (`text_states`): where any of rest, hover and press is stated, the
    /// three states by [`states`], `open` and, where the rest is stated, `noninteractive` the
    /// resting one; else the base's.
    fn assert_texts(
        at: &str,
        scheme: egui::Theme,
        (c, base): (&egui::Style, &egui::Style),
        [rest, hover, press]: [NtText; 3],
    ) {
        let w = &c.visuals.widgets;
        let bw = &base.visuals.widgets;
        let own = scheme.default_style().visuals.widgets;
        let stated = [
            text_color_of(&rest),
            state_text_color_of(&hover),
            state_text_color_of(&press),
        ];
        if stated.iter().all(Option::is_none) {
            assert_eq!(
                three(w, |e| e.fg_stroke),
                three(bw, |e| e.fg_stroke),
                "{at}"
            );
            return;
        }
        let texts = states(
            stated,
            bw.inactive.fg_stroke.color,
            three(&own, |e| e.fg_stroke.color),
        );
        assert_eq!(three(w, |e| e.fg_stroke.color), texts, "{at}");
        assert_eq!(w.open.fg_stroke.color, texts[0], "{at}");
        assert_eq!(
            w.noninteractive.fg_stroke.color,
            stated[0].map_or(bw.noninteractive.fg_stroke.color, |_| texts[0]),
            "{at}"
        );
    }

    /// §5.6's Expander rows: the header frame on, no resting fill, the hover fill as given,
    /// the text and border in all five entries, the header height, the trailing padding.
    #[test]
    fn expander_cell_writes_its_rows() -> TestResult {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Expander);
            let x = &r.expander;
            let w = &c.visuals.widgets;
            let bw = &base.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert!(c.visuals.collapsing_header_frame, "{at}");
            let clear = egui::Color32::TRANSPARENT;
            assert_eq!(w.inactive.weak_bg_fill, clear, "{at}");
            assert_eq!(w.open.weak_bg_fill, clear, "{at}");
            let [_, hovered, active] = states(
                [
                    None,
                    state_fill_of(&x.header(S::HOVER), "expander.header(HOVER).fill")?,
                    state_fill_of(&x.header(S::PRESSED), "expander.header(PRESSED).fill")?,
                ],
                clear,
                three(&own, |e| e.weak_bg_fill),
            );
            assert_eq!(w.hovered.weak_bg_fill, hovered, "{at}");
            assert_eq!(w.active.weak_bg_fill, active, "{at}");
            assert_texts(
                &at,
                scheme,
                (&c, &base),
                [S::NONE, S::HOVER, S::PRESSED].map(|s| x.header_label(s)),
            );
            let container = x.container(S::NONE);
            for (e, be) in all5(w).into_iter().zip(all5(bw)) {
                assert_eq!(
                    e.bg_stroke.color,
                    line_over(&container, e.weak_bg_fill).unwrap_or(be.bg_stroke.color),
                    "{at}"
                );
            }
            assert_eq!(
                w.noninteractive.corner_radius,
                corners_or(&container, bw.noninteractive.corner_radius),
                "{at}"
            );
            for e in [&w.inactive, &w.hovered, &w.active, &w.open] {
                assert_eq!(
                    e.corner_radius,
                    corners_or(&container, bw.inactive.corner_radius),
                    "{at}"
                );
            }
            // the header draws no outline; the companion crate's frame keeps the width
            for e in [&w.inactive, &w.hovered, &w.active, &w.open] {
                assert_eq!(e.bg_stroke.width, 0.0, "{at}");
            }
            let width = stroke_width_of(&container);
            assert_eq!(
                w.noninteractive.bg_stroke.width,
                length_or(width, bw.noninteractive.bg_stroke.width),
                "{at}"
            );
            let header = x.header(S::NONE);
            assert_eq!(
                c.spacing.interact_size.y,
                length_or(header.min_size[1], base.spacing.interact_size.y),
                "{at}"
            );
            assert_eq!(
                slot(&c, TextStyle::Button),
                size_of(&x.header_label(S::NONE)).or(slot(&base, TextStyle::Button)),
                "{at}"
            );
            // a stated side lies inside the border only where the frame is drawn (M9-178)
            let outside = match width {
                Some(width) if x.frame_enabled == Some(true) => {
                    padding_with_line(sides_of(&header), width)
                }
                _ => padding_with_line(sides_of(&header), 0.0),
            };
            assert_eq!(
                c.spacing.button_padding.y,
                button_padding_outside(base.spacing.button_padding, outside).y,
                "{at}"
            );
            let [_, right, _, left] = outside;
            assert_eq!(
                c.spacing.button_padding.x,
                length_or(right, base.spacing.button_padding.x),
                "{at}"
            );
            // the leading padding: the arrow, centred on `indent / 2`, starts it plus the
            // border's width in; egui's own indent where the side or the arrow is unstated
            let arrow = x.arrow(S::NONE);
            let arrow = arrow
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow.size);
            assert_eq!(
                c.spacing.indent,
                match (left, arrow) {
                    (Some(l), Some(a)) => clamp_length(2.0 * l + a),
                    _ => base.spacing.indent,
                },
                "{at}"
            );
        }
        Ok(())
    }

    /// §5.3's Link rows: the colour on `hyperlink_color`, the size on the override (B3).
    #[test]
    fn link_cell_writes_its_rows() {
        for (preset, scheme) in every() {
            let at = format!("{preset:?} {scheme:?}");
            let r = resolved(preset, scheme);
            let (c, base, notes) = cell(&r, scheme, Role::Link);
            let label = r.link.label(S::NONE);
            assert!(unknown(preset, &notes).is_empty(), "{at}: {notes:?}");
            assert_eq!(
                c.visuals.hyperlink_color,
                text_color_of(&label).unwrap_or(base.visuals.hyperlink_color),
                "{at}"
            );
            assert_eq!(c.override_font_id, font_or(&label, &base), "{at}");
            assert_eq!(c.visuals.widgets, base.visuals.widgets, "{at}");
        }
    }

    /// 0.8.3 (E7): the list cell's table takes `list.grid_shown` and `list.alternate_rows`:
    /// a shown grid draws its row lines as its column lines, `grid_color` one width; a hidden
    /// one neither; unstated, the row line egui's own and the column line as before; the stripes
    /// as stated, egui's own where unstated.
    #[test]
    fn stripes_and_grid_for_some_true_some_false_none() {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let scheme = egui::Theme::Light;
        let mut notes = Vec::new();
        let base = base_of(scheme, &r, &mut notes);
        let own = scheme.default_style().visuals.table;
        let mut lines = |grid: Option<bool>, stripes: Option<bool>, widths: bool| {
            let mut src = cell_source(&r, &mut notes);
            src.list.grid_shown = grid;
            src.list.alternate_rows = stripes;
            if !widths {
                src.list.grid_width = None;
                src.list.header_line_width = None;
            }
            cell_from(scheme, Role::List, &base, &src, None, &mut notes)
                .visuals
                .table
        };
        let mut table = |grid, stripes| lines(grid, stripes, true);
        let unstated = table(None, None);
        assert_eq!(unstated.row_stroke, own.row_stroke, "no grid stated");
        assert_eq!(unstated.striped, own.striped, "no stripes stated");
        let grid = crate::mapping::to_color32(r.list.grid_color);
        assert_eq!(unstated.column_stroke.color, grid);
        assert_eq!(unstated.resize_stroke, Some(unstated.column_stroke));
        // K818: kde-breeze's grid and header lines are 1 wide
        let shown = table(Some(true), Some(true));
        assert_eq!(
            shown.column_stroke,
            egui::Stroke::new(1.0, grid),
            "a shown grid"
        );
        assert_eq!(shown.row_stroke, shown.column_stroke, "a shown grid");
        assert_eq!(shown.header_stroke.width, 1.0);
        assert_eq!(shown.resize_stroke, Some(shown.column_stroke));
        assert!(shown.striped);
        let hidden = table(Some(false), Some(false));
        assert_eq!(hidden.row_stroke, egui::Stroke::NONE, "a hidden grid");
        assert_eq!(hidden.column_stroke, egui::Stroke::NONE);
        assert!(!hidden.striped);
        // kde-breeze states a shown grid and no stripes (K75, K76)
        let mut more = Vec::new();
        let kde = cell_from(
            scheme,
            Role::List,
            &base,
            &cell_source(&r, &mut more),
            None,
            &mut more,
        );
        assert_eq!(kde.visuals.table.row_stroke, shown.row_stroke);
        assert!(!kde.visuals.table.striped);
        // a grid shown, no width stated: egui_extras' own, never the separator widget's
        let bare = lines(Some(true), None, false);
        assert_eq!(bare.column_stroke.width, own.column_stroke.width);
        assert_eq!(bare.row_stroke.width, own.column_stroke.width);
        assert_eq!(bare.header_stroke.width, own.header_stroke.width);
    }

    /// Where the theme states nothing of a grid, neither whether a table shows one nor how wide
    /// (windows-11, material-3), the line between two columns, the resize line at
    /// rest and the line under the header are the separator's width in `list.grid_color`, as in
    /// 0.8.2, and no line between two rows is drawn.
    #[test]
    fn a_table_without_a_stated_grid_is_lined_as_a_separator() {
        for preset in [Preset::Windows11, Preset::Material3] {
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let r = resolved(preset, scheme);
                assert_eq!((r.list.grid_shown, r.list.grid_width), (None, None));
                let mut notes = Vec::new();
                let base = base_of(scheme, &r, &mut notes);
                let src = cell_source(&r, &mut notes);
                let table = cell_from(scheme, Role::List, &base, &src, None, &mut notes)
                    .visuals
                    .table;
                let line = egui::Stroke::new(
                    r.separator.thickness,
                    crate::mapping::to_color32(r.list.grid_color),
                );
                let at = format!("{preset:?} {scheme:?}");
                assert!(
                    !line.is_empty(),
                    "{at}: no separator, so this proves nothing"
                );
                assert_eq!(table.column_stroke, line, "{at}: between two columns");
                assert_eq!(table.resize_stroke, Some(line), "{at}: the resize line");
                assert_eq!(table.header_stroke, line, "{at}: under the header");
                assert!(table.row_stroke.is_empty(), "{at}: between two rows");
            }
        }
    }

    /// K824: kde-breeze's check box and radio button rows are the container's padding, 2 above
    /// and 2 below, round the label's line, and at least its least height, 20; where the theme
    /// states no padding, the container's least height (windows-11's 32, windows-rows.md W-8);
    /// where it states neither, the indicator's width (material-3, ios-13: 0.8.2's rows), and
    /// egui's own row where that is unstated too.
    #[test]
    fn a_check_rows_height_is_its_containers() {
        let scheme = egui::Theme::Light;
        let defs = egui::FontDefinitions::default();
        let r = resolved(Preset::KdeBreeze, scheme);
        let mut notes = Vec::new();
        let base = base_of(scheme, &r, &mut notes);
        for role in [Role::Checkbox, Role::Radio] {
            let src = cell_source(&r, &mut notes);
            let c = cell_from(scheme, role, &base, &src, Some(&defs), &mut notes);
            let font = c
                .override_font_id
                .clone()
                .or_else(|| c.text_styles.get(&TextStyle::Body).cloned())
                .expect("a label font");
            let line = FontFamilies::row_height(None, &defs, &font).expect("a line")
                + c.spacing.extra_text_line_spacing;
            assert_eq!(
                c.spacing.interact_size.y,
                (line + 2.0 + 2.0).max(20.0),
                "{role:?}"
            );
            let mut src = cell_source(&r, &mut notes);
            for k in [&mut src.checkbox, &mut src.radio] {
                k.row = None;
                k.row_padding = [None, None];
                k.indicator = None;
            }
            let c = cell_from(scheme, role, &base, &src, Some(&defs), &mut notes);
            assert_eq!(
                c.spacing.interact_size.y,
                egui::style::Spacing::default().interact_size.y,
                "{role:?}"
            );
        }
        for (preset, stated) in [
            (Preset::Windows11, Some(32.0)),
            (Preset::Material3, None),
            (Preset::Ios13, None),
        ] {
            let r = resolved(preset, scheme);
            let mut notes = Vec::new();
            let base = base_of(scheme, &r, &mut notes);
            let src = cell_source(&r, &mut notes);
            for (role, container, indicator) in [
                (
                    Role::Checkbox,
                    r.checkbox.container(S::NONE),
                    r.checkbox.indicator(S::NONE),
                ),
                (
                    Role::Radio,
                    r.radio.container(S::NONE),
                    r.radio.indicator(S::NONE),
                ),
            ] {
                assert_eq!(container.min_size[1], stated, "{preset:?} {role:?}");
                let c = cell_from(scheme, role, &base, &src, Some(&defs), &mut notes);
                assert!(indicator.min_size[0].is_some(), "{preset:?} {role:?}");
                assert_eq!(
                    Some(c.spacing.interact_size.y),
                    stated.or(indicator.min_size[0]),
                    "{preset:?} {role:?}"
                );
            }
        }
    }
}
