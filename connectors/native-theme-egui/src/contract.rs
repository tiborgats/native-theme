//! The mapping contract (spec §13 T10, T10b, T10c, T12; §13.1): `mapping.toml` checked against what
//! the atlas publishes, over every bundled preset in both modes, and the contrast of every
//! text-on-fill pair egui paints against the native pair it was assembled from.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Style, Theme, Vec2};
use native_theme::PartStated;
use native_theme_showcase_support::values::Styled;

use crate::convert;
use crate::mapping_doc::{Manifest, Row, Sink, Verdict, surface_by_key};
use crate::mapping_tests::{built_from, covers, no_row_write, role_by_key, variant_by_key};
use crate::style_diff::{
    all_frame_paths, all_frames, all_style_paths, all_styles, frame_diff, self_equal, style_diff,
};
use crate::{Role, RoleVariant, Surface, ThemeAtlas};

mod homes;
mod t2;
mod t4;

// ---- the combinations (C6), on the 0.8.0 build ----------------------------------------------

/// One bundled preset in one scheme on the 0.8.0 path: the atlas `ThemeAtlas::builder`
/// builds from the preset resolved in both schemes, for an active and an inactive window, with
/// no plan; the theme the scheme draws, and its serialised form (`values::theme_json`), in which
/// T10 reads every home that is no ruled or window part's ([`at_home`]).
struct Combination {
    key: &'static str,
    scheme: Theme,
    atlas: ThemeAtlas,
    /// Boxed, as the inactive theme is: a `ResolvedTheme` is some 34 KB, and the harness moves
    /// combinations by value through arrays and `Case`s on libtest's 2 MiB test thread.
    resolved: Box<native_theme::ResolvedTheme>,
    /// The theme resolved for the scheme's window without the focus, which the
    /// `WindowTitleBar` frame fills from (`mapping::build::frame_source`).
    inactive: Box<native_theme::ResolvedTheme>,
    json: serde_json::Value,
}

impl Combination {
    fn label(&self) -> String {
        format!(
            "{}/{}",
            self.key,
            match self.scheme {
                Theme::Light => "light",
                Theme::Dark => "dark",
            }
        )
    }
    fn styles(&self) -> &crate::atlas::SchemeStyles {
        self.atlas.scheme(self.scheme)
    }
    fn cell(&self, role: Role, variant: RoleVariant) -> &Style {
        self.styles().cell(role, variant)
    }
    /// epaint's Body row at `size` over the definitions the atlas installs — the plan's
    /// (`ThemeAtlas::fonts`), else egui's default —, as `compile_scheme` measures it (§6.15).
    fn row_height_at(&self, size: f32) -> Option<f32> {
        match self.atlas.fonts() {
            Some(defs) => crate::fonts::body_row_height(defs, size),
            None => crate::fonts::body_row_height(&egui::FontDefinitions::default(), size),
        }
    }
    /// The thickness of the underline of the atlas's `Proportional` face at `size`, as
    /// `compile_from` measures it: the bundled presets' atlases have no plan, so no text has a
    /// family of its own.
    fn underline_at(&self, size: f32) -> Option<f32> {
        let own = egui::FontDefinitions::default();
        let defs = self.atlas.fonts().unwrap_or(&own);
        crate::fonts::FontFamilies::underline_thickness(
            None,
            defs,
            &egui::FontId::proportional(size),
        )
    }
    /// [`Self::row_height_at`] at the Body size the base style holds.
    fn row_height(&self) -> Option<f32> {
        let body = self.styles().base.text_styles.get(&egui::TextStyle::Body)?;
        self.row_height_at(body.size)
    }
}

/// `theme` in both schemes, named `key`: one atlas carrying both, as [`combinations`]
/// builds a bundled preset's.
fn pair(
    key: &'static str,
    theme: &native_theme::Theme,
) -> Result<[Combination; 2], Box<dyn std::error::Error>> {
    use native_theme::ThemeContext;
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| Box::new(theme.resolve(&ctx)));
    pair_of(key, [light, light_inactive, dark, dark_inactive])
}

/// The pair [`pair`] builds, from the theme already resolved for the four contexts it
/// names: light, light without the focus, dark, dark without the focus.
fn pair_of(
    key: &'static str,
    [light, light_inactive, dark, dark_inactive]: [Box<native_theme::ResolvedTheme>; 4],
) -> Result<[Combination; 2], Box<dyn std::error::Error>> {
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    let one = |scheme,
               resolved: Box<native_theme::ResolvedTheme>,
               inactive: Box<native_theme::ResolvedTheme>|
     -> Result<Combination, String> {
        Ok(Combination {
            key,
            scheme,
            json: native_theme_showcase_support::values::theme_json(&resolved)?,
            atlas: atlas.clone(),
            resolved,
            inactive,
        })
    };
    Ok([
        one(Theme::Light, light, light_inactive)?,
        one(Theme::Dark, dark, dark_inactive)?,
    ])
}

/// Every bundled preset (`Preset::ALL`) in both schemes, one atlas per preset carrying both.
fn combinations() -> Result<Vec<Combination>, Box<dyn std::error::Error>> {
    use native_theme::{Preset, Theme as NtTheme};
    let mut out = Vec::new();
    for preset in Preset::ALL {
        out.extend(pair(preset.as_str(), &NtTheme::preset(*preset))?);
    }
    if out.len() != 2 * Preset::ALL.len() {
        return Err(format!("{} combinations, two per preset", out.len()).into());
    }
    Ok(out)
}

// ---- the manifest (§13.1): the typed reader, `mapping_tests::Manifest::load()` ----------------

// ---- reading a sink at its location ---------------------------------------------------------

/// The value at one sink, typed as the field is. `PartialEq` on `f32` is what T10 wants: a `NaN`
/// anywhere fails the self-comparison below.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Val {
    F32(f32),
    OptF32(Option<f32>),
    Bool(bool),
    Color(Color32),
    OptColor(Option<Color32>),
    Radius(CornerRadius),
    Vec2(Vec2),
    Stroke(Stroke),
    Shadow(Shadow),
    Offset([i8; 2]),
    Handle(egui::style::HandleShape),
    Easing(egui::emath::easing::Easing),
    Transfer(egui::epaint::FontColorTransferFunction),
}

fn widget_entry<'a>(
    w: &'a egui::style::Widgets,
    state: &str,
) -> Option<&'a egui::style::WidgetVisuals> {
    Some(match state {
        "noninteractive" => &w.noninteractive,
        "inactive" => &w.inactive,
        "hovered" => &w.hovered,
        "active" => &w.active,
        "open" => &w.open,
        _ => return None,
    })
}

fn margin_side(m: Margin, side: &str) -> Option<Val> {
    Some(Val::F32(f32::from(match side {
        "left" => m.left,
        "right" => m.right,
        "top" => m.top,
        "bottom" => m.bottom,
        _ => return None,
    })))
}

/// One field of a `Shadow` by §13.1's spelling (`epaint/src/shadow.rs:13-30`).
fn shadow_field(s: Shadow, field: &str) -> Option<Val> {
    Some(match field {
        "color" => Val::Color(s.color),
        "offset" => Val::Offset(s.offset),
        "blur" => Val::F32(f32::from(s.blur)),
        "spread" => Val::F32(f32::from(s.spread)),
        _ => return None,
    })
}

/// Read a `Style` field by §13.1's sink path — the spelling `style_diff` emits — for every
/// field the manifest writes. A path this reader lacks fails the test naming it; extend the
/// reader, never skip the row.
fn read_style(style: &Style, path: &str) -> Option<Val> {
    let seg: Vec<&str> = path.split('.').collect();
    let v = &style.visuals;
    let sp = &style.spacing;
    Some(match seg.as_slice() {
        ["visuals", "widgets", state, rest @ ..] => {
            let e = widget_entry(&v.widgets, state)?;
            match rest {
                ["bg_fill"] => Val::Color(e.bg_fill),
                ["weak_bg_fill"] => Val::Color(e.weak_bg_fill),
                ["bg_stroke", "color"] => Val::Color(e.bg_stroke.color),
                ["bg_stroke", "width"] => Val::F32(e.bg_stroke.width),
                ["bg_stroke"] => Val::Stroke(e.bg_stroke),
                ["fg_stroke", "color"] => Val::Color(e.fg_stroke.color),
                ["fg_stroke", "width"] => Val::F32(e.fg_stroke.width),
                ["fg_stroke"] => Val::Stroke(e.fg_stroke),
                ["corner_radius"] => Val::Radius(e.corner_radius),
                ["expansion"] => Val::F32(e.expansion),
                _ => return None,
            }
        }
        ["visuals", "selection", "bg_fill"] => Val::Color(v.selection.bg_fill),
        ["visuals", "selection", "stroke", "color"] => Val::Color(v.selection.stroke.color),
        ["visuals", "selection", "stroke", "width"] => Val::F32(v.selection.stroke.width),
        ["visuals", "panel_fill"] => Val::Color(v.panel_fill),
        ["visuals", "window_fill"] => Val::Color(v.window_fill),
        ["visuals", "extreme_bg_color"] => Val::Color(v.extreme_bg_color),
        ["visuals", "faint_bg_color"] => Val::Color(v.faint_bg_color),
        ["visuals", "hyperlink_color"] => Val::Color(v.hyperlink_color),
        ["visuals", "error_fg_color"] => Val::Color(v.error_fg_color),
        ["visuals", "warn_fg_color"] => Val::Color(v.warn_fg_color),
        ["visuals", "override_text_color"] => Val::OptColor(v.override_text_color),
        ["visuals", "text_edit_bg_color"] => Val::OptColor(v.text_edit_bg_color),
        ["visuals", "weak_text_color"] => Val::OptColor(v.weak_text_color),
        ["visuals", "disabled_alpha"] => Val::F32(v.disabled_alpha),
        ["visuals", "window_corner_radius"] => Val::Radius(v.window_corner_radius),
        ["visuals", "menu_corner_radius"] => Val::Radius(v.menu_corner_radius),
        ["visuals", "window_stroke", "color"] => Val::Color(v.window_stroke.color),
        ["visuals", "window_stroke", "width"] => Val::F32(v.window_stroke.width),
        ["visuals", "window_shadow"] => Val::Shadow(v.window_shadow),
        ["visuals", "window_shadow", field] => shadow_field(v.window_shadow, field)?,
        ["visuals", "popup_shadow"] => Val::Shadow(v.popup_shadow),
        ["visuals", "popup_shadow", field] => shadow_field(v.popup_shadow, field)?,
        ["visuals", "text_cursor", "stroke", "color"] => Val::Color(v.text_cursor.stroke.color),
        ["visuals", "text_cursor", "stroke", "width"] => Val::F32(v.text_cursor.stroke.width),
        ["visuals", "text_options", "font_hinting"] => Val::Bool(v.text_options.font_hinting),
        ["visuals", "text_options", "color_transfer_function"] => {
            Val::Transfer(v.text_options.color_transfer_function)
        }
        ["visuals", "code", "bg_color"] => Val::Color(v.code.bg_color),
        ["visuals", "code", "stroke", "width"] => Val::F32(v.code.stroke.width),
        ["visuals", "code", "stroke", "color"] => Val::Color(v.code.stroke.color),
        ["visuals", "code", "text_color"] => Val::OptColor(v.code.text_color),
        ["visuals", "code", "corner_radius"] => Val::Radius(v.code.corner_radius),
        ["visuals", "code", "margin", side] => margin_side(v.code.margin, side)?,
        ["visuals", "ime_composition", stroke, field] => {
            let stroke = match *stroke {
                "active_underline_stroke" => v.ime_composition.active_underline_stroke,
                "inactive_underline_stroke" => v.ime_composition.inactive_underline_stroke,
                _ => return None,
            };
            match *field {
                "width" => Val::F32(stroke.width),
                "color" => Val::Color(stroke.color),
                _ => return None,
            }
        }
        ["visuals", "text_cursor", "blink"] => Val::Bool(v.text_cursor.blink),
        ["visuals", "text_cursor", "on_duration"] => Val::F32(v.text_cursor.on_duration),
        ["visuals", "text_cursor", "off_duration"] => Val::F32(v.text_cursor.off_duration),
        ["visuals", "table", "header_fill"] => Val::Color(v.table.header_fill),
        ["visuals", "table", "hovered_row_fill"] => Val::OptColor(v.table.hovered_row_fill),
        ["visuals", "table", "selected_row_fill"] => Val::OptColor(v.table.selected_row_fill),
        ["visuals", "table", "stripe_fill"] => Val::OptColor(v.table.stripe_fill),
        ["visuals", "table", "header_stroke", "color"] => Val::Color(v.table.header_stroke.color),
        ["visuals", "table", "header_stroke", "width"] => Val::F32(v.table.header_stroke.width),
        ["visuals", "table", "column_stroke", "color"] => Val::Color(v.table.column_stroke.color),
        ["visuals", "table", "column_stroke", "width"] => Val::F32(v.table.column_stroke.width),
        ["visuals", "table", "resize_stroke", "color"] => {
            Val::OptColor(v.table.resize_stroke.map(|s| s.color))
        }
        ["visuals", "table", "resize_stroke", "width"] => {
            Val::OptF32(v.table.resize_stroke.map(|s| s.width))
        }
        ["visuals", "table", "cell_margin", side] => margin_side(v.table.cell_margin, side)?,
        ["visuals", "table", "row_stroke", "color"] => Val::Color(v.table.row_stroke.color),
        ["visuals", "table", "row_stroke", "width"] => Val::F32(v.table.row_stroke.width),
        ["visuals", "table", "striped"] => Val::Bool(v.table.striped),
        ["visuals", "slider_trailing_fill"] => Val::Bool(v.slider_trailing_fill),
        ["visuals", "collapsing_header_frame"] => Val::Bool(v.collapsing_header_frame),
        ["visuals", "handle_shape"] => Val::Handle(v.handle_shape),
        ["spacing", "interact_size", "x"] => Val::F32(sp.interact_size.x),
        ["spacing", "interact_size", "y"] => Val::F32(sp.interact_size.y),
        ["spacing", "button_padding"] => Val::Vec2(sp.button_padding),
        ["spacing", "button_padding", "x"] => Val::F32(sp.button_padding.x),
        ["spacing", "button_padding", "y"] => Val::F32(sp.button_padding.y),
        ["spacing", "item_spacing", "x"] => Val::F32(sp.item_spacing.x),
        ["spacing", "item_spacing", "y"] => Val::F32(sp.item_spacing.y),
        ["spacing", "window_margin", side] => margin_side(sp.window_margin, side)?,
        ["spacing", "menu_margin", side] => margin_side(sp.menu_margin, side)?,
        ["spacing", "icon_width"] => Val::F32(sp.icon_width),
        ["spacing", "icon_width_inner"] => Val::F32(sp.icon_width_inner),
        ["spacing", "indent"] => Val::F32(sp.indent),
        ["spacing", "icon_spacing"] => Val::F32(sp.icon_spacing),
        ["spacing", "slider_rail_height"] => Val::F32(sp.slider_rail_height),
        ["spacing", "combo_width"] => Val::F32(sp.combo_width),
        ["spacing", "combo_height"] => Val::F32(sp.combo_height),
        ["spacing", "tooltip_width"] => Val::F32(sp.tooltip_width),
        ["spacing", "extra_text_line_spacing"] => Val::F32(sp.extra_text_line_spacing),
        ["spacing", "scroll", "bar_width"] => Val::F32(sp.scroll.bar_width),
        ["spacing", "scroll", "handle_min_length"] => Val::F32(sp.scroll.handle_min_length),
        ["spacing", "scroll", "bar_inner_margin"] => Val::F32(sp.scroll.bar_inner_margin),
        ["spacing", "scroll", "bar_outer_margin"] => Val::F32(sp.scroll.bar_outer_margin),
        ["spacing", "scroll", "floating_width"] => Val::F32(sp.scroll.floating_width),
        ["spacing", "scroll", "floating_allocated_width"] => {
            Val::F32(sp.scroll.floating_allocated_width)
        }
        ["spacing", "scroll", "floating"] => Val::Bool(sp.scroll.floating),
        ["spacing", "scroll", "foreground_color"] => Val::Bool(sp.scroll.foreground_color),
        ["spacing", "scroll", "dormant_background_opacity"] => {
            Val::F32(sp.scroll.dormant_background_opacity)
        }
        ["spacing", "scroll", "active_background_opacity"] => {
            Val::F32(sp.scroll.active_background_opacity)
        }
        ["spacing", "scroll", "interact_background_opacity"] => {
            Val::F32(sp.scroll.interact_background_opacity)
        }
        [slot, "size"] if slot.starts_with("text_styles[") => {
            let name = slot
                .trim_start_matches("text_styles[")
                .trim_end_matches(']');
            let key = match name {
                "Small" => egui::TextStyle::Small,
                "Body" => egui::TextStyle::Body,
                "Monospace" => egui::TextStyle::Monospace,
                "Button" => egui::TextStyle::Button,
                "Heading" => egui::TextStyle::Heading,
                _ => return None,
            };
            Val::F32(style.text_styles.get(&key)?.size)
        }
        // `None` in egui's own `Style` (`egui/src/style.rs:1432`): an optional size.
        ["override_font_id", "size"] => {
            Val::OptF32(style.override_font_id.as_ref().map(|f| f.size))
        }
        ["spacing", "scroll", "fade", "strength"] => Val::F32(sp.scroll.fade.strength),
        ["spacing", "scroll", "kinetic", "rubber_band"] => Val::Bool(sp.scroll.kinetic.rubber_band),
        ["animation_time"] => Val::F32(style.animation_time),
        ["hover_highlight", "delay"] => Val::F32(style.hover_highlight.delay),
        ["hover_highlight", "easing"] => Val::Easing(style.hover_highlight.easing),
        ["interaction", "tooltip_delay"] => Val::F32(style.interaction.tooltip_delay),
        ["interaction", "tooltip_grace_time"] => Val::F32(style.interaction.tooltip_grace_time),
        ["interaction", "resize_grab_radius_side"] => {
            Val::F32(style.interaction.resize_grab_radius_side)
        }
        _ => return None,
    })
}

/// Read a `Frame` field by §13.1's `Frame` spelling.
fn read_frame(frame: &egui::Frame, path: &str) -> Option<Val> {
    let seg: Vec<&str> = path.split('.').collect();
    Some(match seg.as_slice() {
        ["fill"] => Val::Color(frame.fill),
        ["stroke"] => Val::Stroke(frame.stroke),
        ["stroke", "color"] => Val::Color(frame.stroke.color),
        ["stroke", "width"] => Val::F32(frame.stroke.width),
        ["corner_radius"] => Val::Radius(frame.corner_radius),
        ["shadow"] => Val::Shadow(frame.shadow),
        ["shadow", field] => shadow_field(frame.shadow, field)?,
        ["inner_margin", side] => margin_side(frame.inner_margin, side)?,
        ["outer_margin", side] => margin_side(frame.outer_margin, side)?,
        _ => return None,
    })
}

/// The `Style` a sink's location starts from before any row writes it — §3.4's inheritance,
/// §13.1's *Inheritance*: egui's own `Style` for the base style, the base style for a role's
/// `Normal` cell (with egui's `menu_style` applied for `Role::Menu`, §3.4), and for a role's
/// other cells the cell each is built from (`mapping_tests::built_from`). With
/// `AccessibilityPreferences::default()` and no patch, the stored base style is the one the
/// cells were derived from.
fn inherited_style(c: &Combination, sink: &Sink) -> Style {
    match (sink.scope.as_deref(), sink.variant.as_deref()) {
        (None, _) => c.scheme.default_style(), // egui/src/memory/theme.rs:24-29
        (Some(scope), None | Some("normal")) => {
            let mut s = Style::clone(&c.styles().base);
            if scope == "menu" {
                egui::containers::menu::menu_style(&mut s); // egui/src/containers/menu.rs:22
            }
            s
        }
        (Some(scope), Some(variant)) => {
            let role = role_by_key(scope);
            let from = built_from(role, variant_by_key(variant)).unwrap_or(RoleVariant::Normal);
            Style::clone(c.cell(role, from))
        }
    }
}

/// The value the atlas publishes at `sink` (§13.1's location rule), and the value the location
/// inherits there (`inherited_style`; for a `Surface` frame, egui's preset frame over the base
/// style, §3.4).
fn read_sink(c: &Combination, sink: &Sink) -> (Option<Val>, Option<Val>) {
    match (&sink.scope, &sink.surface) {
        (Some(scope), _) => {
            let cell = c.cell(
                role_by_key(scope),
                variant_by_key(sink.variant.as_deref().unwrap_or("normal")),
            );
            (
                read_style(cell, &sink.path),
                read_style(&inherited_style(c, sink), &sink.path),
            )
        }
        (None, Some(surface)) => {
            let surface = surface_by_key(surface);
            let frame = c.styles().frame(surface);
            let preset = crate::style::egui_preset(surface, &c.styles().base); // §3.4, the §4.5 table
            (
                read_frame(&frame, &sink.path),
                read_frame(&preset, &sink.path),
            )
        }
        (None, None) => (
            read_style(&c.styles().base, &sink.path),
            read_style(&inherited_style(c, sink), &sink.path),
        ),
    }
}

/// The `Style` a sink that is no `Surface` frame's is read from: its role's cell, else the base
/// style.
fn location<'a>(c: &'a Combination, sink: &Sink) -> &'a Style {
    match &sink.scope {
        Some(scope) => c.cell(
            role_by_key(scope),
            variant_by_key(sink.variant.as_deref().unwrap_or("normal")),
        ),
        None => &c.styles().base,
    }
}

/// Whether `row` holds on the preset `key`: its `only_on` names it, or is empty, and its
/// `not_on` does not.
fn holds_on(row: &Row, key: &str) -> bool {
    (row.only_on.is_empty() || row.only_on.iter().any(|k| k == key))
        && !row.not_on.iter().any(|k| k == key)
}

/// Whether two sinks name one field at one location.
fn same_place(a: &Sink, b: &Sink) -> bool {
    a.path == b.path && a.scope == b.scope && a.variant == b.variant && a.surface == b.surface
}

// ---- the value at a home ----------------------------------------------------------------------

/// A home's value on the 0.8.0 theme, by the kind of its property.
#[derive(Clone, Debug, PartialEq)]
enum Native {
    Color(Color32),
    Number(f32),
    Bool(bool),
    /// The theme states nothing there; under a query with a state, nothing for that state.
    Null,
    /// A value no sink takes as it is (a shadow, a family, a per-side stroke): a formula of
    /// `expected` reads it, else T10 reports it.
    Other(String),
}

/// `home` split as a ruled or window part's, `<widget>.<part>(<query>).<property>`: the widget,
/// the part, the query and the property (empty for a text style named whole); `None` for every
/// other home.
fn ruled_home(home: &str) -> Option<[&str; 4]> {
    let (head, after) = home.split_once('(')?;
    let (query, property) = after.split_once(')')?;
    let (widget, part) = head.split_once('.')?;
    Some([
        widget,
        part,
        query,
        property.strip_prefix('.').unwrap_or(property),
    ])
}

/// The style a ruled or window part's home names, as its query returns it, unmasked, and the
/// query's state (`values::ruled_style`; a window part `WindowChrome`'s getter at
/// `WindowState::default()`, the query written `normal`). The selected tab is the tab as a tab
/// bar draws it (`mapping::build::drawn_tab`, the build's `tab_outline`; kde-more.md K249).
fn styled_at(
    c: &Combination,
    [widget, part, query, _]: [&str; 4],
) -> Result<(Styled, native_theme::WidgetState), String> {
    use native_theme::{WidgetState, WindowState};
    if widget != "window" {
        let styled =
            native_theme_showcase_support::values::ruled_style(&c.resolved, widget, part, query)?
                .ok_or_else(|| format!("`{widget}.{part}` is no ruled part"))?;
        return Ok(match styled {
            (Styled::Part(p), state) if (widget, part, query) == ("tab", "tab", "SELECTED") => {
                (Styled::Part(crate::mapping::build::drawn_tab(&p)), state)
            }
            other => other,
        });
    }
    let (w, normal) = (&c.resolved.window, WindowState::default());
    let styled = match part {
        "frame" => Styled::Part(w.frame(normal)),
        "title_bar" => Styled::Part(w.title_bar(normal)),
        "tools_area" => Styled::Part(w.tools_area(normal)),
        "title" => Styled::Text(w.title(normal)),
        other => return Err(format!("`window.{other}` is no getter of `WindowChrome`")),
    };
    Ok((styled, WidgetState::NONE))
}

/// The value `home` holds on `c`'s theme, as T10 holds a sink to it: a ruled part's property in
/// the style its query returns, a window part's in `WindowChrome`'s getter ([`styled_at`]), every
/// other home walked in the serialised form ([`walked`]). Under a query with a state, a property
/// no rule requiring a state wrote is `Null` (0.8.0 spec §2, `from_state`): the theme states
/// nothing for that state, and egui's own treatment stands there (0.8.0 spec §10, rule 0) — Widget
/// Info marks such a value stated at rest.
fn at_home(c: &Combination, home: &str) -> Result<Native, String> {
    use native_theme::WidgetState;
    if let Some(native) = panel_line(c, home) {
        return Ok(native);
    }
    if home == "list.header(NONE).stroke.width" || home == "list.header(NONE).stroke.color" {
        // the line under the table's header, its stroke's bottom side
        // (`mapping::build::bottom_line_width`, `bottom_line_color`)
        let header =
            c.resolved
                .list
                .header(native_theme::ListQuery::new(WidgetState::NONE).variant(
                    native_theme::ListKind {
                        variant: native_theme::ListVariant::Table,
                        alternate: false,
                    },
                ));
        if home.ends_with(".color") {
            return Ok(crate::mapping::build::bottom_line_color(&header)
                .map_or(Native::Null, |x| Native::Color(convert::to_color32(x))));
        }
        return Ok(
            crate::mapping::build::bottom_line_width(&header).map_or(Native::Null, Native::Number)
        );
    }
    if let Some((part, property)) = static_part(c, home) {
        return part_value(part, property)
            .ok_or_else(|| format!("`{home}`: T10 reads no `{property}` of this part"));
    }
    let Some(split) = ruled_home(home) else {
        return walked(&c.json, home);
    };
    let (styled, state) = styled_at(c, split)?;
    let masked = state != WidgetState::NONE && !READ_WHOLE.contains(&home);
    let property = split[3];
    let value = match styled {
        Styled::Part(mut p) => {
            if masked {
                p.stated &= p.from_state;
                if !p.from_state.contains(PartStated::MIN_SIZE) {
                    p.min_size = [None, None];
                }
                if !p.from_state.contains(PartStated::MAX_SIZE) {
                    p.max_size = [None, None];
                }
            }
            part_value(&p, property)
        }
        Styled::Text(mut t) => {
            if masked {
                t.stated &= t.from_state;
            }
            text_value(&t, property)
        }
        Styled::Icon(mut i) => {
            if masked {
                i.stated &= i.from_state;
            }
            icon_value(&i, property)
        }
    };
    value.ok_or_else(|| format!("`{home}`: T10 reads no `{property}` of this part"))
}

/// A panel's line stated on the one side egui paints the panel's separator on, its width or
/// colour as the build reads it (`mapping::build::panel_edge`); `None` for another home, or a
/// stroke that is no such line.
fn panel_line(c: &Combination, home: &str) -> Option<Native> {
    use native_theme::WidgetState as S;
    let r = &c.resolved;
    let (panel, part, property) = [
        ("sidebar.container(NONE).", "sidebar"),
        ("toolbar.bar(NONE).", "toolbar"),
        ("status_bar.bar.", "status_bar"),
    ]
    .into_iter()
    .find_map(|(head, panel)| home.strip_prefix(head).map(|property| (panel, property)))
    .map(|(panel, property)| {
        let part = match panel {
            "sidebar" => r.sidebar.container(S::NONE),
            "toolbar" => r.toolbar.bar(S::NONE),
            _ => r.status_bar.bar.clone(),
        };
        (panel, part, property)
    })?;
    let (width, colour) = crate::mapping::build::panel_facing_line(&part, panel)?;
    match property {
        "stroke.width" => Some(Native::Number(width)),
        "stroke.color" => Some(Native::Color(crate::convert::to_color32(colour))),
        _ => None,
    }
}

/// A static part's home (`tooltip.panel.fill`) split into the part and the property, read as a
/// part's property ([`part_value`]) rather than walked in the serialised form, whose corners
/// and strokes are their stated shapes.
fn static_part<'a, 'h>(
    c: &'a Combination,
    home: &'h str,
) -> Option<(&'a native_theme::PartStyle, &'h str)> {
    let r = &c.resolved;
    [
        ("tooltip.panel.", &r.tooltip.panel),
        ("popover.panel.", &r.popover.panel),
        ("dialog.panel.", &r.dialog.panel),
        ("status_bar.bar.", &r.status_bar.bar),
    ]
    .into_iter()
    .find_map(|(head, part)| home.strip_prefix(head).map(|property| (part, property)))
}

/// A part's outline colour as a border drawn for a state takes it (`mapping::build::line_of`):
/// transparent for a stroke stated as none (0.8.0 spec §10, rule 2), else its one colour; `None`
/// where the part states no stroke, or one egui cannot draw.
fn line_colour(part: &native_theme::PartStyle) -> Option<Color32> {
    match part.stroke.prevailing() {
        native_theme::Stroke::None if part.stated.contains(PartStated::STROKE) => {
            Some(Color32::TRANSPARENT)
        }
        _ => crate::stroke_color_of(part),
    }
}

/// The border colour a rule states for the state of `home`'s query (`<part>(<query>)`, its
/// `from_state` stroke bit; `mapping::build::state_line`), as egui is handed it over `fill`: drawn
/// where the resting outline `rest` lies (`style::states::state_borders` takes the resting
/// outline's alignment); `None` where no rule states the stroke for the state.
fn state_outline(
    c: &Combination,
    home: &str,
    rest: &str,
    fill: Option<Color32>,
) -> Result<Option<Color32>, String> {
    let part = |h: &str| -> Result<native_theme::PartStyle, String> {
        let split = ruled_home(h).ok_or_else(|| format!("`{h}` is no ruled part"))?;
        match styled_at(c, split)?.0 {
            Styled::Part(part) => Ok(part),
            _ => Err(format!("`{h}` is no part")),
        }
    };
    let state = part(home)?;
    if !state.from_state.contains(PartStated::STROKE) {
        return Ok(None);
    }
    let rest = part(rest)?;
    Ok(line_colour(&state).map(|x| crate::stroke_color_over(&rest, x, fill)))
}

/// The selected tab in `state` as a tab bar draws it, where a rule states a tab's outline for the
/// state, by the two queries: the tab scope holds one outline for a state, the selected tab's
/// (`mapping::build::selected_tab_line`).
fn selected_tab_in(
    r: &native_theme::ResolvedTheme,
    state: native_theme::WidgetState,
) -> Option<native_theme::PartStyle> {
    use native_theme::{TabQuery, WidgetState};
    let own = r
        .tab
        .tab(TabQuery::new(state | WidgetState::SELECTED).asking(state));
    let alone = r.tab.tab(state);
    [&alone, &own]
        .iter()
        .any(|part| part.from_state.contains(PartStated::STROKE))
        .then(|| crate::mapping::build::drawn_tab(&own))
}

/// The homes under a query with a state that the 0.8.0 build reads whole, with what the query's
/// style states at rest: a part the widget draws in that state alone (`mapping::build`), so its
/// look at rest is its look there — the selected tab's outline and fill (`cell_source`, the table
/// of homes' `tab.border` rows), the check mark of a checked box and the dot of a checked radio, the
/// outline of either (`marked_box`, `line_of`), the text of an open list's chosen row
/// (`combo_box_list`), and the scroll bar thumb of a view without the focus, where a theme
/// with no rule for that state draws its plain thumb (`base_source`).
const READ_WHOLE: &[&str] = &[
    "combo_box.item_label(SELECTED).color",
    "tab.tab(SELECTED).corners",
    "tab.tab(SELECTED).fill",
    "tab.tab(SELECTED).stroke.color",
    "tab.tab(SELECTED).stroke.width",
    "checkbox.checkmark(CHECKED).color",
    "checkbox.indicator(CHECKED).stroke.color",
    "radio.dot(CHECKED).fill",
    "radio.indicator(CHECKED).stroke.color",
    "scrollbar.thumb(UNFOCUSED_VIEW).fill",
];

fn number_or_null(v: Option<f32>) -> Native {
    v.map_or(Native::Null, Native::Number)
}

/// A part's property as the connector's readers give it (`mapping::reads`, `fill_color`,
/// `stroke_color_of`, `stroke_width_of`, `radius_of`, `padding_of`).
fn part_value(p: &native_theme::PartStyle, property: &str) -> Option<Native> {
    let [top, right, bottom, left] = crate::padding_of(p);
    let stated = |bit: PartStated| p.stated.contains(bit);
    Some(match property {
        "fill" => match crate::fill_color(p) {
            Some(x) => Native::Color(x),
            None if stated(PartStated::FILL) => Native::Other("a fill of gradients".to_owned()),
            None => Native::Null,
        },
        // a stroke stated as none gives an outline at rest no colour (`mapping::build::edge`); a
        // state's border takes it as transparent ([`line_colour`]); sides that differ give egui's
        // one line nothing, as they give it no width
        "stroke.color" => crate::stroke_color_of(p).map_or(Native::Null, Native::Color),
        "stroke.width" => number_or_null(crate::stroke_width_of(p)),
        "corners" => number_or_null(crate::radius_of(p)),
        "padding.top" => number_or_null(top),
        "padding.right" => number_or_null(right),
        "padding.bottom" => number_or_null(bottom),
        "padding.left" => number_or_null(left),
        "margin.top" => number_or_null(stated(PartStated::MARGIN_TOP).then_some(p.margin.top)),
        "margin.right" => {
            number_or_null(stated(PartStated::MARGIN_RIGHT).then_some(p.margin.right))
        }
        "margin.bottom" => {
            number_or_null(stated(PartStated::MARGIN_BOTTOM).then_some(p.margin.bottom))
        }
        "margin.left" => number_or_null(stated(PartStated::MARGIN_LEFT).then_some(p.margin.left)),
        "min_size[0]" => number_or_null(p.min_size[0]),
        "min_size[1]" => number_or_null(p.min_size[1]),
        "max_size[0]" => number_or_null(p.max_size[0]),
        "max_size[1]" => number_or_null(p.max_size[1]),
        "opacity" => number_or_null(stated(PartStated::OPACITY).then_some(p.opacity)),
        "shadows" if stated(PartStated::SHADOWS) => Native::Other("shadows".to_owned()),
        "shadows" => Native::Null,
        "transition" => match p.transition.filter(|_| stated(PartStated::TRANSITION)) {
            Some(transition) => Native::Other(format!("{transition:?}")),
            None => Native::Null,
        },
        "fades" => match p.fades.as_ref().filter(|_| stated(PartStated::FADES)) {
            Some(fades) => Native::Other(format!("{fades:?}")),
            None => Native::Null,
        },
        _ => return None,
    })
}

/// A text style's property, where stated.
fn text_value(t: &native_theme::TextStyle, property: &str) -> Option<Native> {
    use native_theme::TextStated;
    let stated = |bit: TextStated| t.stated.contains(bit);
    Some(match property {
        "color" => crate::text_color_of(t).map_or(Native::Null, Native::Color),
        "size_px" => number_or_null(stated(TextStated::SIZE_PX).then_some(t.size_px)),
        "weight" => number_or_null(stated(TextStated::WEIGHT).then_some(f32::from(t.weight))),
        "line_height" => number_or_null(stated(TextStated::LINE_HEIGHT).then_some(t.line_height)),
        "" | "family" | "style" | "defined_size" => Native::Other(format!("the text's {property}")),
        _ => return None,
    })
}

/// An icon's property, where stated.
fn icon_value(i: &native_theme::IconStyle, property: &str) -> Option<Native> {
    use native_theme::IconStated;
    let stated = |bit: IconStated| i.stated.contains(bit);
    Some(match property {
        "color" => crate::mapping::reads::icon(i)
            .map_or(Native::Null, |x| Native::Color(crate::to_color32(x))),
        "size" => number_or_null(stated(IconStated::SIZE).then_some(i.size)),
        "stroke_width" => number_or_null(
            stated(IconStated::STROKE_WIDTH)
                .then_some(i.stroke_width)
                .flatten(),
        ),
        "opacity" => number_or_null(stated(IconStated::OPACITY).then_some(i.opacity)),
        _ => return None,
    })
}

/// `home`'s value in the serialised form `json`, segment by segment, an item of a list by its
/// index (`max_size[0]`): `Null` where the theme states nothing — a `null`, a size of `"none"`,
/// a property the form leaves out below a part —, an error where the home names nothing the
/// form has. A colour is its text, parsed back with `Color::from_str`.
fn walked(json: &serde_json::Value, home: &str) -> Result<Native, String> {
    let mut cur = json;
    for (depth, segment) in home.split('.').enumerate() {
        if cur.is_null() {
            return Ok(Native::Null);
        }
        let (key, index) = match segment.split_once('[') {
            Some((key, rest)) => (
                key,
                Some(
                    rest.trim_end_matches(']')
                        .parse::<usize>()
                        .map_err(|e| format!("`{home}`: {e}"))?,
                ),
            ),
            None => (segment, None),
        };
        let Some(next) = cur.get(key) else {
            return if depth >= 2 {
                Ok(Native::Null)
            } else {
                Err(format!("`{home}` names nothing the theme has"))
            };
        };
        cur = match index {
            Some(i) => next
                .get(i)
                .ok_or_else(|| format!("`{home}`: no item {i}"))?,
            None => next,
        };
    }
    Ok(match cur {
        serde_json::Value::Null => Native::Null,
        serde_json::Value::Bool(b) => Native::Bool(*b),
        serde_json::Value::Number(n) => n.as_f64().map_or_else(
            || Native::Other(n.to_string()),
            |f| Native::Number(f as f32),
        ),
        // a hinting of `None` is a stated value, where a size of `"none"` is none
        serde_json::Value::String(s) if s == "none" && home != "typography.rendering.hinting" => {
            Native::Null
        }
        serde_json::Value::String(s) => native_theme::Color::from_str(s).map_or_else(
            |_| Native::Other(s.clone()),
            |x| Native::Color(crate::to_color32(x)),
        ),
        other => Native::Other(other.to_string()),
    })
}

/// `home`'s colour, `None` where the theme states none there.
fn colour_at(c: &Combination, home: &str) -> Result<Option<Color32>, String> {
    match at_home(c, home)? {
        Native::Color(x) => Ok(Some(x)),
        Native::Null => Ok(None),
        other => Err(format!("`{home}` holds {other:?}, no colour")),
    }
}

/// `home`'s number, `None` where the theme states none there.
fn number_at(c: &Combination, home: &str) -> Result<Option<f32>, String> {
    match at_home(c, home)? {
        Native::Number(x) => Ok(Some(x)),
        Native::Null => Ok(None),
        other => Err(format!("`{home}` holds {other:?}, no number")),
    }
}

/// A table's column line width as `style::roles::list` writes it: `list.grid_width` where it is
/// finite, else egui_extras' own column line.
fn grid_width(c: &Combination) -> f32 {
    let own = c.scheme.default_style().visuals.table.column_stroke.width;
    convert::clamp_length(
        c.resolved
            .list
            .grid_width
            .filter(|w| w.is_finite())
            .unwrap_or(own),
    )
}

/// The width of the table's lines where the theme states nothing of a grid, neither
/// `list.grid_shown` nor `list.grid_width`: `separator.thickness`, as in 0.8.2; `None` where it
/// states either.
fn separated_width(c: &Combination) -> Option<f32> {
    let r = &c.resolved;
    if r.list.grid_shown.is_some() || r.list.grid_width.is_some() {
        return None;
    }
    let own = c.scheme.default_style().visuals.table.column_stroke.width;
    let width = Some(r.separator.thickness).filter(|w| w.is_finite());
    Some(convert::clamp_length(width.unwrap_or(own)))
}

/// The outline colour `home` (a part's `stroke.color` under a query) states, as egui is handed
/// it on an entry painting `fill`: composited over the fill where it is translucent and lies
/// inside the box or across its edge (`stroke_color_over`, `style::line`); `None` where
/// the theme states none there.
fn outline_at(
    c: &Combination,
    home: &str,
    fill: Option<Color32>,
) -> Result<Option<Color32>, String> {
    let Some(color) = colour_at(c, home)? else {
        return Ok(None);
    };
    let part = part_of(c, home)?.ok_or_else(|| format!("`{home}` is no part's outline"))?;
    Ok(Some(crate::stroke_color_over(&part, color, fill)))
}

/// The part a part's `stroke.color` home names: a ruled or window part as its query returns it
/// ([`styled_at`]), or a static part (`tooltip.panel`); `None` for a home of no part (a colour
/// of `colors.*`, a widget's metric).
fn part_of(c: &Combination, home: &str) -> Result<Option<native_theme::PartStyle>, String> {
    if let Some(split) = ruled_home(home) {
        return Ok(match styled_at(c, split)?.0 {
            Styled::Part(part) => Some(part),
            _ => None,
        });
    }
    Ok(static_part(c, home).map(|(part, _)| part.clone()))
}

/// The fill an entry at `state` of `scope`'s cell paints under its outline (§5.3 B1):
/// `bg_fill` for a check box, a slider rail and a scroll bar thumb, `weak_bg_fill` for a
/// `Button` and everything built from one; none for a text field, whose fill is
/// `text_edit_bg_color` (`style::roles::input_role` writes no entry fill), nor for a panel's
/// separator line (`style::roles::panel_edge` writes it as stated). The base style's `open`
/// outline is drawn over the button's resting fill, which `open` held before the title bar's
/// fill was written there (`style::base::base_style_from`).
fn entry_fill(style: &Style, state: &str, scope: Option<&str>) -> Option<Color32> {
    let state = if scope.is_none() && state == "open" {
        "inactive"
    } else {
        state
    };
    let e = widget_entry(&style.visuals.widgets, state)?;
    match scope {
        Some("input") => None,
        Some("toolbar" | "status_bar" | "sidebar") if state == "noninteractive" => None,
        Some("checkbox" | "radio" | "slider" | "scrollbar") => Some(e.bg_fill),
        _ => Some(e.weak_bg_fill),
    }
}

/// The first outset layer of `part`'s shadows where it states them (0.8.0 spec §10, rule 2), as
/// `mapping::build::drop_shadow` takes it.
fn drop_layer(part: &native_theme::PartStyle) -> Option<&native_theme::ShadowLayer> {
    if !part.stated.contains(PartStated::SHADOWS) {
        return None;
    }
    part.shadows.as_deref()?.iter().find(|layer| !layer.inset)
}

/// Whether `part` casts a shadow: unless the theme states it has none, or none egui draws (only
/// inset layers) (`mapping::build::shadowed`).
fn shadowed(part: &native_theme::PartStyle) -> bool {
    !part.stated.contains(PartStated::SHADOWS) || drop_layer(part).is_some()
}

/// egui's `Shadow` cast under §6.14 on the 0.8.0 model: none where `enabled` is false; a drop
/// layer the theme states as stated, each length rounded into its field (an `i8` offset, a `u8`
/// blur and spread, saturated) and a non-finite one `own`'s; else `own`'s geometry in the theme's
/// shadow colour (`style::base::DropShadow::shadow`, `convert::to_shadow`).
fn shadow_of(
    own: Shadow,
    colour: Color32,
    drop: Option<&native_theme::ShadowLayer>,
    enabled: bool,
) -> Shadow {
    if !enabled {
        return Shadow::NONE;
    }
    let Some(layer) = drop else {
        return Shadow {
            color: colour,
            ..own
        };
    };
    let finite = |v: f32| v.is_finite().then_some(v);
    Shadow {
        offset: [
            finite(layer.offset_x).map_or(own.offset[0], convert::i8_from_f32_saturating),
            finite(layer.offset_y).map_or(own.offset[1], convert::i8_from_f32_saturating),
        ],
        blur: finite(layer.blur).map_or(own.blur, convert::u8_from_f32_saturating),
        spread: finite(layer.spread).map_or(own.spread, convert::u8_from_f32_saturating),
        color: crate::to_color32(layer.color),
    }
}

/// The shadow every popup of egui's casts by the base style, and the part it is: the menu's
/// panel's where it states its shadows, else the popover's where that does, else egui's own
/// geometry, under `layout.shadow_enabled` (`mapping::build::base_source`).
fn popup_cast(c: &Combination) -> (crate::shadow::carrier::Part, Shadow) {
    use crate::shadow::carrier::Part;
    let r = &c.resolved;
    let menu = r.menu.panel(native_theme::WidgetState::NONE);
    let states = |p: &native_theme::PartStyle| p.stated.contains(PartStated::SHADOWS);
    let (drop, part) = if states(&menu) {
        (drop_layer(&menu), Part::Menu)
    } else if states(&r.popover.panel) {
        (drop_layer(&r.popover.panel), Part::Popover)
    } else {
        (None, Part::Menu)
    };
    let own = c.scheme.default_style().visuals.popup_shadow; // egui/src/memory/theme.rs:24-29
    let colour = crate::to_color32(r.colors.shadow);
    (part, shadow_of(own, colour, drop, r.layout.shadow_enabled))
}

/// The lines of the popup's frame of `scope`'s cell, `menu` or `combo_box.list`, top, right,
/// bottom, left, where the first of the panels it falls back through that states a stroke states
/// it side by side (`style::roles::popup_frame`): egui strokes none, and each line lies in the
/// margin.
fn popup_sides(c: &Combination, scope: &str) -> Result<Option<[Option<egui::Stroke>; 4]>, String> {
    for panel in popup_panels(scope) {
        if let Some(part) = part_of(c, &format!("{panel}.stroke.width"))?
            && part.stated.contains(PartStated::STROKE)
        {
            return Ok(crate::shadow::carrier::sided(&part).then(|| crate::edge_strokes_of(&part)));
        }
    }
    Ok(None)
}

/// The panels the popup's frame of `scope`'s cell takes each property from, the first that states
/// it (the 0.8.3 spec's E3).
fn popup_panels(scope: &str) -> &'static [&'static str] {
    if scope == "menu" {
        &["menu.panel(NONE)", "popover.panel"]
    } else {
        &["combo_box.list(NONE)", "menu.panel(NONE)", "popover.panel"]
    }
}

/// The carrier a frame or style of `c`'s atlas holds where §6.14 casts `shadow` for `part` (the
/// 0.8.3 spec, E10): `shadow` itself, and where it casts none, the part's transparent carrier in
/// the compiled theme's number, the active window's 0 for light and 1 for dark
/// (`shadow::carrier`, `atlas::Builder::build`); its blur raised where an earlier part of the
/// theme has the same carrier and draws otherwise (`Carriers::raised`). `surface`: a surface's
/// frame, else a style.
fn carried(
    c: &Combination,
    (part, surface): (crate::shadow::carrier::Part, bool),
    shadow: Shadow,
) -> Shadow {
    let number = match c.scheme {
        Theme::Light => 0,
        Theme::Dark => 1,
    };
    let start = if shadow == Shadow::NONE {
        crate::shadow::carrier::transparent(part, number)
    } else {
        shadow
    };
    c.styles().carriers.raised(part, surface, start)
}

/// What a hovered or pressed entry holds of a property the theme states nothing for there (0.8.0
/// spec §10, rule 0, as `style::states::Unstated::Egui` gives it): egui's own value for the state
/// where egui's own entries for the scheme change the property between rest and that state, else
/// the location's value at rest, its `inactive` entry's.
/// The field is the one at `path` in `sink`'s location: the sink's own, or the entry an entry
/// copies (S6).
fn rule_0(c: &Combination, sink: &Sink, path: &str) -> Result<Val, String> {
    let rest = path
        .replacen(".hovered.", ".inactive.", 1)
        .replacen(".active.", ".inactive.", 1);
    let own = own_style(location(c, sink));
    let read = |s: &Style, path: &str| {
        read_style(s, path).ok_or_else(|| format!("the reader lacks `{path}`"))
    };
    let own_state = read(&own, path)?;
    if own_state == read(&own, &rest)? {
        read(location(c, sink), &rest)
    } else {
        Ok(own_state)
    }
}

// ---- the oracle -----------------------------------------------------------------------------

fn is_text_size(path: &str) -> bool {
    (path.starts_with("text_styles[") || path.starts_with("override_font_id"))
        && path.ends_with(".size")
}

/// §7.2's conversion of a home's value into `sink`, by the sink's own type (T10's rule for
/// `direct` and `scoped` rows). `Ok(None)` for a `Null` value: the location keeps what it
/// inherits (§13.1, *Inheritance*).
fn converted(native: Native, sink: &Sink, inherited: Val) -> Result<Option<Val>, String> {
    let size = |x: f32| {
        if is_text_size(&sink.path) {
            x // the resolve has scaled it by the context's text scale (§8.6)
        } else {
            convert::clamp_length(x)
        }
    };
    Ok(Some(match (native, inherited) {
        (Native::Null, _) => return Ok(None),
        (Native::Color(x), Val::Color(_)) => Val::Color(x),
        (Native::Color(x), Val::OptColor(_)) => Val::OptColor(Some(x)),
        (Native::Number(x), Val::F32(base)) => Val::F32(if sink.path == "visuals.disabled_alpha" {
            convert::unit_interval(x)
        } else if sink.path.ends_with("stroke.width") {
            convert::finite_or(x, base).max(0.0) // the stroke width rule (§7.2)
        } else if sink.path.contains("_margin.") || sink.path.starts_with("visuals.code.margin.") {
            f32::from(convert::i8_from_f32_saturating(x)) // an `i8` margin side (§7.2)
        } else {
            size(x)
        }),
        (Native::Number(x), Val::OptF32(_)) => Val::OptF32(Some(size(x))),
        (Native::Number(x), Val::Radius(base)) => Val::Radius(convert::to_corner_radius(base, x)),
        (Native::Bool(b), Val::Bool(_)) => Val::Bool(b),
        (native, inherited) => {
            return Err(format!(
                "no conversion from {native:?} into {inherited:?}; add the sink's formula to `expected`"
            ));
        }
    }))
}

/// An overlay scroll bar whose stated track is fully transparent: egui paints no groove there
/// (`egui/src/containers/scroll_area.rs:1485-1511`).
fn no_groove(c: &Combination) -> Result<bool, String> {
    Ok(
        matches!(at_home(c, "scrollbar.overlay_mode")?, Native::Bool(true))
            && colour_at(c, "scrollbar.track(NONE).fill")?.is_some_and(|x| x.a() == 0),
    )
}

/// The part whose `HOVER` and `PRESSED` queries hold the hovered and pressed fill or outline
/// (`field`: `weak_bg_fill`, `bg_fill`, `bg_stroke`) of `scope`'s `Normal` cell, or of the base
/// style (`mapping::build::base_source`, `cell_source`); `None` where no state of a part reaches
/// them.
fn state_part(scope: Option<&str>, field: &str) -> Option<&'static str> {
    Some(match (scope, field) {
        (None | Some("button"), "weak_bg_fill" | "bg_stroke") => "button.body",
        (None | Some("scrollbar"), "bg_fill") => "scrollbar.thumb",
        (Some("combo_box"), "weak_bg_fill" | "bg_stroke") => "combo_box.field",
        (Some("input"), "bg_stroke") => "input.field",
        (Some("checkbox"), "bg_fill" | "bg_stroke") => "checkbox.indicator",
        (Some("radio"), "bg_fill" | "bg_stroke") => "radio.indicator",
        (Some("tab"), "weak_bg_fill") => "tab.tab",
        (Some("segmented_control"), "weak_bg_fill" | "bg_stroke") => "segmented_control.segment",
        (Some("switch"), "weak_bg_fill") => "switch.track",
        (Some("slider"), "bg_fill") => "slider.thumb",
        (Some("expander"), "weak_bg_fill") => "expander.header",
        (Some("list"), "bg_fill") => "list.highlight",
        (Some("sidebar"), "weak_bg_fill") => "sidebar.item",
        _ => return None,
    })
}

/// The part and query of the resting outline of `scope`'s `Normal` cell, whose alignment a
/// hovered or pressed border is drawn in (`style::states::state_borders`): the segmented
/// control's is its track's.
fn rest_outline(scope: Option<&str>) -> Option<&'static str> {
    Some(match scope {
        None | Some("button") => "button.body(NONE)",
        Some("combo_box") => "combo_box.field(NONE)",
        Some("input") => "input.field(NONE)",
        Some("checkbox") => "checkbox.indicator(NONE)",
        Some("radio") => "radio.indicator(NONE)",
        Some("segmented_control") => "segmented_control.track(NONE)",
        _ => return None,
    })
}

/// The line a padded part's padding is counted from ([`padded_part`]).
#[derive(Clone, Copy)]
enum PaddedLine {
    /// One line width, at this home, on every side (§5's pair rule,
    /// `style::base::button_padding_of`).
    Own(&'static str),
    /// The selected tab's line, each side its own width (S §2, `TabWidget`).
    SelectedTab,
}

/// The part whose padding the pair rule makes `scope`'s `button_padding` of, and the line it
/// counts that padding from.
fn padded_part(scope: Option<&str>) -> Option<(&'static str, PaddedLine)> {
    use PaddedLine::{Own, SelectedTab};
    Some(match scope {
        None | Some("button") => ("button.body(NONE)", Own("button.body(NONE).stroke.width")),
        Some("combo_box") => (
            "combo_box.field(NONE)",
            Own("combo_box.field(NONE).stroke.width"),
        ),
        Some("input") => ("input.field(NONE)", Own("input.field(NONE).stroke.width")),
        Some("tab") => ("tab.tab(NONE)", SelectedTab),
        Some("toolbar") => (
            "toolbar.button(NONE)",
            Own("toolbar.button(NONE).stroke.width"),
        ),
        Some("segmented_control") => (
            "segmented_control.segment(NONE)",
            Own("segmented_control.track(NONE).stroke.width"),
        ),
        _ => return None,
    })
}

/// `part`'s four padding sides (`<part>.padding.<side>`), top, right, bottom, left, each `None`
/// where unstated.
fn sides_at(c: &Combination, part: &str) -> Result<[Option<f32>; 4], String> {
    let side = |s: &str| number_at(c, &format!("{part}.padding.{s}"));
    Ok([side("top")?, side("right")?, side("bottom")?, side("left")?])
}

/// `sides` measured from the outside of a line of `width` (`convert::padding_with_line`), a
/// `None` width left out of the sum, as `style::base::button_padding_of` counts it; a
/// non-finite side `None`.
fn with_line(sides: [Option<f32>; 4], width: Option<f32>) -> [Option<f32>; 4] {
    match width {
        Some(width) => convert::padding_with_line(sides, width),
        None => sides.map(|side| side.filter(|v| v.is_finite())),
    }
}

/// The padding of `scope`'s padded part ([`padded_part`]) counted from its edge: a tab's from
/// the inner edge of the selected tab's line, each side with that line's width on it (S §2,
/// `TabWidget`: every tab keeps that line's room), any other part's from the outside of its own
/// line ([`with_line`]).
fn padded(c: &Combination, scope: Option<&str>) -> Result<[Option<f32>; 4], String> {
    let (part, line) = padded_part(scope).ok_or("a padded part")?;
    let sides = sides_at(c, part)?;
    match line {
        PaddedLine::Own(width) => Ok(with_line(sides, number_at(c, width)?)),
        PaddedLine::SelectedTab => {
            // the stroke as the theme states it, not as a tab bar draws it ([`styled_at`])
            let styled = native_theme_showcase_support::values::ruled_style(
                &c.resolved,
                "tab",
                "tab",
                "SELECTED",
            )?;
            let Some((Styled::Part(selected), _)) = styled else {
                return Err("no selected tab".to_owned());
            };
            Ok(convert::padding_with_lines(
                sides,
                convert::part_line_widths(&selected),
            ))
        }
    }
}

/// The padding of a row of the drop-down's open list, each side: `combo_box.row_padding` where
/// stated, else `combo_box.item(NONE)`'s margin and padding where it states either, else
/// `list.row(NONE)`'s (`mapping::build::combo_box_list`).
fn list_padding(c: &Combination) -> Result<[Option<f32>; 4], String> {
    if let Some(e) = c.resolved.combo_box.row_padding {
        return Ok([Some(e.top), Some(e.right), Some(e.bottom), Some(e.left)]);
    }
    let mut item = sides_at(c, "combo_box.item(NONE)")?;
    for (at, side) in item.iter_mut().zip(["top", "right", "bottom", "left"]) {
        if let Some(margin) = number_at(c, &format!("combo_box.item(NONE).margin.{side}"))? {
            *at = Some(at.map_or(margin, |padding| margin + padding));
        }
    }
    if item == [None; 4] {
        return sides_at(c, "list.row(NONE)");
    }
    Ok(item)
}

/// The height of a row of the drop-down's open list (`style::roles::list_row`): its top and
/// bottom padding by §5's pair rule, epaint's Body row and `extra_text_line_spacing`, at least
/// the base style's `interact_size.y` where no vertical padding is stated.
fn list_row(c: &Combination) -> Result<Option<f32>, String> {
    let base = &c.styles().base;
    let padding = list_padding(c)?;
    let [top, _, bottom, _] = padding;
    let Some(text) = c.row_height() else {
        return Ok(None);
    };
    let y = convert::button_padding_outside(base.spacing.button_padding, padding).y;
    let row = 2.0 * y + text + base.spacing.extra_text_line_spacing;
    Ok(Some(if top.is_some() || bottom.is_some() {
        row
    } else {
        row.max(base.spacing.interact_size.y)
    }))
}

/// A tab's height from its label's line (`tab.label(NONE).line_height`) and the padding above
/// and below it, each counted from the inner edge of the selected tab's line on its side
/// (`style::roles::tab_height`, [`padded`]); `None` where the theme states no finite line or
/// either side.
fn tab_height(c: &Combination) -> Result<Option<f32>, String> {
    let line = number_at(c, "tab.label(NONE).line_height")?.filter(|l| l.is_finite());
    let sides = padded(c, Some("tab"))?;
    Ok(match (line, sides) {
        (Some(line), [Some(top), _, Some(bottom), _]) => {
            Some(convert::clamp_length(line + top + bottom))
        }
        _ => None,
    })
}

/// The expander's line width as its padding counts it: its container's where the frame is drawn
/// (`expander.frame_enabled`), else none (`mapping::build::cell_source`, `ExpanderCell::framed`).
fn expander_line(c: &Combination) -> Result<Option<f32>, String> {
    if c.resolved.expander.frame_enabled == Some(true) {
        number_at(c, "expander.container(NONE).stroke.width")
    } else {
        Ok(None)
    }
}

/// What `sink`, a sink of the row at `home`, must hold on the 0.8.0 build (§5, §6): `Ok(Some(v))`,
/// or `Ok(None)` where the location keeps what it inherits (§13.1, *Inheritance*: a sink moves
/// only where its home is stated). Where a formula of [`formula`] fills the location, every row
/// that declares a sink there is held to it (T10: "for a `when` sink the formula of the row that
/// writes it"). Elsewhere the sink is its own home's value through §7.2's conversion: an outline
/// colour drawn over the fill its entry paints, and a hovered or pressed value the theme states
/// nothing for egui's own (0.8.0 spec §10, rule 0). A `derived` row, or a `when` sink at a location
/// another row declares too, that no formula covers is an `Err`: add its formula, never skip it.
fn expected(
    c: &Combination,
    rows: &BTreeMap<String, Row>,
    (home, row): (&str, &Row),
    sink: &Sink,
    inherited: Val,
) -> Result<Option<Val>, String> {
    if let Some(want) = formula(c, sink, inherited)? {
        return Ok(want);
    }
    let declaring: Vec<&str> = rows
        .iter()
        .filter(|(_, r)| holds_on(r, c.key) && r.sinks.iter().any(|s| same_place(s, sink)))
        .map(|(h, _)| h.as_str())
        .collect();
    // an outline drawn over the fill this row states (`stroke_color_over`): the value the
    // row of that outline's colour, the one that writes it, holds there
    let over_fill = sink.path.ends_with("bg_stroke.color")
        || (sink.surface.is_some() && sink.path == "stroke.color");
    if sink.when.is_some() && over_fill && !home.ends_with(".stroke.color") {
        let writers: Vec<(&str, &Row, &Sink)> = declaring
            .iter()
            .filter(|h| h.ends_with(".stroke.color"))
            .filter_map(|h| {
                let r = rows.get(*h)?;
                r.sinks
                    .iter()
                    .find(|s| same_place(s, sink))
                    .map(|s| (*h, r, s))
            })
            .collect();
        if let [(outline, outline_row, outline_sink)] = writers.as_slice() {
            return expected(c, rows, (outline, outline_row), outline_sink, inherited);
        }
    }
    if row.verdict == Verdict::Derived || (sink.when.is_some() && declaring.len() > 1) {
        return Err(format!(
            "no formula for this location, declared by {declaring:?}; add it to `formula`"
        ));
    }
    let p = sink.path.as_str();
    let state = p
        .strip_prefix("visuals.widgets.")
        .and_then(|rest| rest.split('.').next())
        .unwrap_or("");
    let native = at_home(c, home)?;
    if native == Native::Null && matches!(state, "hovered" | "active") {
        return Ok(Some(rule_0(c, sink, p)?));
    }
    // an outline drawn over the fill of its entry, or of its surface's frame
    let under = match (&sink.surface, p) {
        (None, p) if p.ends_with(".bg_stroke.color") => {
            Some(entry_fill(location(c, sink), state, sink.scope.as_deref()))
        }
        (Some(surface), "stroke.color") => {
            Some(Some(c.styles().frame(surface_by_key(surface)).fill))
        }
        _ => None,
    };
    if let (Native::Color(_), Some(fill)) = (&native, under)
        && part_of(c, home)?.is_some()
    {
        return Ok(outline_at(c, home, fill)?.map(Val::Color));
    }
    converted(native, sink, inherited)
}

/// The formula that fills `sink`'s location, where one does (§6 on the 0.8.0 build):
/// `Some(Some(v))` the value, `Some(None)` where the location keeps what it inherits, `None`
/// where no formula fills it and the sink is its own home's value ([`expected`]).
fn formula(c: &Combination, sink: &Sink, inherited: Val) -> Result<Option<Option<Val>>, String> {
    use native_theme::{PartStyle, StyleQuery, WidgetState as S};
    let r = &c.resolved;
    let p = sink.path.as_str();
    let scope = sink.scope.as_deref();
    let variant = sink.variant.as_deref().unwrap_or("normal");
    let surface = sink.surface.as_deref();
    let state = p
        .strip_prefix("visuals.widgets.")
        .and_then(|r| r.split('.').next())
        .unwrap_or("");
    let hover_or_press = matches!(state, "hovered" | "active");
    // a hovered or pressed home's query
    let flag = if state == "hovered" {
        "HOVER"
    } else {
        "PRESSED"
    };
    let field = p
        .strip_prefix("visuals.widgets.")
        .and_then(|rest| rest.split_once('.'))
        .map_or("", |(_, field)| field);
    // the kind of entry field, as `state_part` names it
    let kind = if field.starts_with("bg_stroke.") {
        "bg_stroke"
    } else {
        field
    };
    let loc = location(c, sink);
    let c32 = Val::Color;
    let or_rule_0 = |v: Option<Val>, path: &str| v.map_or_else(|| rule_0(c, sink, path), Ok);
    let inherited_style = || inherited_style(c, sink);
    let cell = || scope.map(|s| c.cell(role_by_key(s), variant_by_key(variant)));
    // the two queries (0.8.0 spec §2, `from_state`): a property stated for `flag` of `own`, the
    // part at `flag` with other flags asking `flag`, where `alone` (the part at `flag` alone) or
    // `own` states it
    let stated_for = |alone: &PartStyle, own: &PartStyle, bit: PartStated| {
        alone.from_state.contains(bit) || own.from_state.contains(bit)
    };
    // the check box's box or the radio's circle, which egui draws from the same fields
    let indicator = |query: StyleQuery| match scope {
        Some("radio") => r.radio.indicator(query),
        _ => r.checkbox.indicator(query),
    };
    let box_at = |flag: S, with: S| indicator(StyleQuery::new(flag | with).asking(flag));
    // the same pressed with the pointer over it and `with`, where a rule states its outline for
    // either flag (`mapping::build::pressed_line`)
    let pressed_box = |with: S| {
        let query = StyleQuery::new(S::PRESSED | S::HOVER | with);
        [S::PRESSED, S::HOVER]
            .into_iter()
            .any(|flag| {
                let asked = indicator(query.asking(flag));
                stated_for(&indicator(flag.into()), &asked, PartStated::STROKE)
            })
            .then(|| indicator(query))
    };
    // a bar whose frame draws its stated stroke (`mapping::build::bar_frame_draws`): the bar's
    // part, by its scope or its frame
    let bar = match (scope, surface) {
        (Some("toolbar"), None) | (None, Some("panel_top" | "toolbar_at_foot")) => {
            Some(("toolbar", r.toolbar.bar(S::NONE)))
        }
        (Some("status_bar"), None) | (None, Some("panel_bottom")) => {
            Some(("status_bar", r.status_bar.bar.clone()))
        }
        _ => None,
    };
    let frame_draws = bar
        .as_ref()
        .is_some_and(|(panel, part)| crate::mapping::build::bar_frame_draws_stroke(part, panel));
    // a surface whose sides the install plugin draws (`style::frames::side_lines`): its part's
    // home and each side's line
    let sided = match surface {
        Some("window") => Some((
            "window.frame(normal)",
            r.window.frame(native_theme::WindowState::default()),
        )),
        Some("dialog") => Some(("dialog.panel", r.dialog.panel.clone())),
        Some("popover") => Some(("popover.panel", r.popover.panel.clone())),
        Some("tooltip") => Some(("tooltip.panel", r.tooltip.panel.clone())),
        Some("card") => Some(("card.container(NONE)", r.card.container(S::NONE))),
        Some("group_box") => Some(("group_box.container(NONE)", r.group_box.container(S::NONE))),
        _ => None,
    }
    .filter(|(_, part)| crate::shadow::carrier::sided(part))
    .map(|(home, part)| (home, crate::edge_strokes_of(&part)));
    let separator = r.toolbar.separator(S::NONE);
    let separator_takes = scope == Some("toolbar")
        && crate::mapping::build::separator_takes(&r.toolbar.bar(S::NONE), &separator);
    Ok(Some(match (scope, variant, surface, p) {
        // ---- the toolbar scope's line where it is the toolbar separator's
        // (`mapping::build::toolbar_edge`): its fill and its least width ----
        (Some("toolbar"), _, None, "visuals.widgets.noninteractive.bg_stroke.color")
            if separator_takes =>
        {
            crate::fill_color(&separator).map(c32)
        }
        (Some("toolbar"), _, None, "visuals.widgets.noninteractive.bg_stroke.width")
            if separator_takes =>
        {
            separator.min_size[0].map(Val::F32)
        }
        // ---- the top panel's fill where its bar paints none: what lies under it
        // (`mapping::build::ground_under_top_bar`, datums-decision §16.4), else the bar's ----
        (None, _, Some("panel_top"), "fill") => {
            match crate::mapping::build::ground_under_top_bar(
                r,
                &r.toolbar.bar(S::NONE),
                &mut Vec::new(),
            ) {
                Some(ground) => Some(c32(convert::to_color32(ground))),
                None => converted(at_home(c, "toolbar.bar(NONE).fill")?, sink, inherited)?,
            }
        }
        // ---- a tool bar's at the foot: the window's where its bar paints none
        // (`mapping::build::ground_under_foot_bar`, K971), else the bar's ----
        (None, _, Some("toolbar_at_foot"), "fill") => {
            match crate::mapping::build::ground_under_foot_bar(
                r,
                &r.toolbar.bar(S::NONE),
                &mut Vec::new(),
            ) {
                Some(ground) => Some(c32(convert::to_color32(ground))),
                None => converted(at_home(c, "toolbar.bar(NONE).fill")?, sink, inherited)?,
            }
        }
        // else the bar's own line, as its row reads it
        (
            Some("toolbar"),
            _,
            None,
            w @ ("visuals.widgets.noninteractive.bg_stroke.width"
            | "visuals.widgets.noninteractive.bg_stroke.color"),
        ) if !frame_draws => {
            let home = if w.ends_with(".width") {
                "toolbar.bar(NONE).stroke.width"
            } else {
                "toolbar.bar(NONE).stroke.color"
            };
            converted(at_home(c, home)?, sink, inherited)?
        }
        // ---- a bar's line (`mapping::build::bar_edge`, `bar_surface`): where its frame draws
        // the stated stroke, the scope's line the base's (the panel shows no separator line,
        // datums-decision §15), the frame's outline as stated, or none where the plugin draws
        // its sides; else the separator, the frame stroking none ----
        (
            Some(_),
            _,
            None,
            "visuals.widgets.noninteractive.bg_stroke.width"
            | "visuals.widgets.noninteractive.bg_stroke.color",
        ) if frame_draws => None,
        (None, _, Some(_), "stroke.width" | "stroke.color")
            if frame_draws
                && bar
                    .as_ref()
                    .is_some_and(|(_, part)| crate::shadow::carrier::sided(part)) =>
        {
            Some(match p {
                "stroke.width" => Val::F32(egui::Stroke::NONE.width),
                _ => c32(egui::Stroke::NONE.color),
            })
        }
        (None, _, Some(_), "stroke.width" | "stroke.color") if bar.is_some() && !frame_draws => {
            None
        }
        // ---- a surface whose sides the install plugin draws (`style::frames::side_lines`): no
        // stroke of egui's, and each side's line in the margin beside its padding; the dialog's
        // padding is that of content with neither header nor footer, sided or not
        // (`DialogWidget::content_padding`) ----
        (None, _, Some(_), "stroke.width") if sided.is_some() => {
            Some(Val::F32(egui::Stroke::NONE.width))
        }
        (None, _, Some(_), "stroke.color") if sided.is_some() => {
            Some(c32(egui::Stroke::NONE.color))
        }
        (None, _, Some(owner), p)
            if (sided.is_some() || owner == "dialog") && p.starts_with("inner_margin.") =>
        {
            let (home, [top, right, bottom, left]) = sided.unwrap_or(("dialog.panel", [None; 4]));
            let side = p.trim_start_matches("inner_margin.");
            let whole = r.dialog.content_padding(false, false);
            let (line, dialog) = match side {
                "top" => (top, whole[0]),
                "right" => (right, whole[1]),
                "bottom" => (bottom, whole[2]),
                _ => (left, whole[3]),
            };
            let padding = if owner == "dialog" {
                number_or_null(dialog)
            } else {
                at_home(c, &format!("{home}.padding.{side}"))?
            };
            let margin = converted(padding, sink, inherited)?;
            match (margin.unwrap_or(inherited), line) {
                (Val::F32(margin), Some(line)) => Some(Val::F32(f32::from(
                    convert::i8_from_f32_saturating(margin + line.width),
                ))),
                _ => margin,
            }
        }
        (None, _, Some(owner), "stroke.color") if frame_draws => {
            let home = match bar.as_ref().map(|(panel, _)| *panel) {
                Some("toolbar") => "toolbar.bar(NONE).stroke.color",
                _ => "status_bar.bar.stroke.color",
            };
            let fill = c.styles().frame(surface_by_key(owner)).fill;
            outline_at(c, home, Some(fill))?.map(c32)
        }
        // ---- E1 on the 0.8.0 model (`style::roles::menu`): the hovered item's fill and text,
        // which `active` copies (S6) and `open` takes (S4); its outline the one a rule states
        // for `HOVER`, at the base's window stroke width where it states none, else the resting
        // one in every interactive entry ----
        (Some("menu"), "normal", None, p)
            if matches!(state, "hovered" | "active" | "open")
                && matches!(field, "weak_bg_fill" | "fg_stroke.color") =>
        {
            let hovered = p.replacen(&format!(".{state}."), ".hovered.", 1);
            let stated = if field == "weak_bg_fill" {
                colour_at(c, "menu.item(HOVER).fill")?
            } else {
                colour_at(c, "menu.item_label(HOVER).color")?
            };
            Some(or_rule_0(stated.map(c32), &hovered)?)
        }
        (Some("menu"), "normal", None, _)
            if matches!(state, "hovered" | "active" | "open")
                && field.starts_with("bg_stroke.") =>
        {
            match (colour_at(c, "menu.item(HOVER).stroke.color")?, field) {
                (Some(x), "bg_stroke.color") => Some(c32(x)),
                (Some(_), _) => Some(Val::F32(
                    match number_at(c, "menu.item(HOVER).stroke.width")? {
                        Some(w) => convert::clamp_length(w),
                        None => c.styles().base.visuals.window_stroke.width,
                    },
                )),
                (None, "bg_stroke.color") => outline_at(
                    c,
                    "menu.item(NONE).stroke.color",
                    entry_fill(loc, state, scope),
                )?
                .map(c32),
                (None, _) => number_at(c, "menu.item(NONE).stroke.width")?
                    .map(|w| Val::F32(convert::clamp_length(w))),
            }
        }
        // §6.1: the header draws no outline; a stated frame is the companion crate's.
        (Some("expander"), _, None, p)
            if !state.is_empty()
                && state != "noninteractive"
                && p.ends_with(".bg_stroke.width") =>
        {
            Some(Val::F32(0.0))
        }
        // and keeps the frame's colour in that outline, hovered and pressed as at rest
        (Some("expander"), "normal", None, _) if hover_or_press && field == "bg_stroke.color" => {
            outline_at(
                c,
                "expander.container(NONE).stroke.color",
                entry_fill(loc, state, scope),
            )?
            .map(c32)
        }
        // ---- the checked box (`mapping::build::marked_box`, `style::variants::marked_box`): the
        // fill and the outline width a rule states for `CHECKED`, in every entry; the outline the
        // `CHECKED` query's, drawn over each entry's fill; under the pointer and pressed the
        // combined state's where a rule states it for `HOVER` or `PRESSED` (the two queries),
        // else egui's own (rule 0) ----
        (Some(w @ ("checkbox" | "radio")), "selected", None, _)
            if matches!(field, "bg_fill" | "bg_stroke.color" | "bg_stroke.width") =>
        {
            let checked = indicator(S::CHECKED.into());
            let at = if state == "hovered" {
                S::HOVER
            } else {
                S::PRESSED
            };
            let (alone, own) = (indicator(at.into()), box_at(at, S::CHECKED));
            // the combined state's part where a rule states its outline
            let outlined = match state {
                "hovered" => stated_for(&alone, &own, PartStated::STROKE).then(|| own.clone()),
                "active" => pressed_box(S::CHECKED),
                _ => None,
            };
            let fill = entry_fill(loc, state, scope);
            match field {
                "bg_fill" => {
                    let Some(rest) = colour_at(c, &format!("{w}.indicator(CHECKED).fill"))? else {
                        return Ok(Some(None));
                    };
                    if hover_or_press {
                        let stated = stated_for(&alone, &own, PartStated::FILL)
                            .then(|| crate::fill_color(&own))
                            .flatten();
                        Some(or_rule_0(stated.map(c32), p)?)
                    } else {
                        Some(c32(rest))
                    }
                }
                "bg_stroke.color" => {
                    // both drawn where the checked box's outline lies (`marked_box`'s `align`)
                    let stated = outlined
                        .and_then(|own| line_colour(&own))
                        .map(|x| crate::stroke_color_over(&checked, x, fill));
                    let rest =
                        line_colour(&checked).map(|x| crate::stroke_color_over(&checked, x, fill));
                    match (hover_or_press, stated) {
                        (_, Some(x)) => Some(c32(x)),
                        (true, None) => Some(rule_0(c, sink, p)?),
                        (false, None) => rest.map(c32),
                    }
                }
                _ => {
                    let rest = checked
                        .from_state
                        .contains(PartStated::STROKE)
                        .then(|| crate::stroke_width_of(&checked))
                        .flatten();
                    let stated = outlined.and_then(|own| crate::stroke_width_of(&own));
                    match (hover_or_press, stated) {
                        (true, None) => Some(rule_0(c, sink, p)?),
                        (_, w) => w.or(rest).map(|w| Val::F32(convert::clamp_length(w))),
                    }
                }
            }
        }
        // ---- the radio's dot, which egui draws in the checked cells' `fg_stroke`: the colour
        // `radio.dot` states, hovered, pressed and disabled the one a rule states for the state
        // (the two queries), else under the pointer and pressed the one at rest; disabled,
        // the disabled label's with a stated disabled circle, else the checked dot's. The label
        // is held to its colour at rest where a dot is stated (`style::variants::mark_colours`)
        (Some("radio"), "selected", None, _) if field == "fg_stroke.color" => {
            let dot = |query: StyleQuery| crate::fill_color(&r.radio.dot(query));
            let Some(rest) = dot(S::CHECKED.into()) else {
                return Ok(Some(None));
            };
            if hover_or_press {
                let at = if state == "hovered" {
                    S::HOVER
                } else {
                    S::PRESSED
                };
                let own = StyleQuery::new(at | S::CHECKED).asking(at);
                let stated = stated_for(&r.radio.dot(at), &r.radio.dot(own), PartStated::FILL)
                    .then(|| dot(own))
                    .flatten();
                Some(c32(stated.unwrap_or(rest)))
            } else {
                Some(c32(rest))
            }
        }
        (Some("radio"), "selected_disabled", None, "visuals.widgets.inactive.fg_stroke.color") => {
            let off_on = StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED);
            let own = r.radio.dot(off_on);
            let dot = stated_for(&r.radio.dot(S::DISABLED), &own, PartStated::FILL)
                .then(|| crate::fill_color(&own))
                .flatten();
            let fill = stated_for(
                &indicator(S::DISABLED.into()),
                &indicator(off_on),
                PartStated::FILL,
            );
            let (label_off, label) = (r.radio.label(S::DISABLED), r.radio.label(off_on));
            let label = if label_off
                .from_state
                .contains(native_theme::TextStated::COLOR)
                || label.from_state.contains(native_theme::TextStated::COLOR)
            {
                crate::text_color_of(&label)
            } else {
                crate::state_text_color_of(&label_off)
            };
            dot.or(label.filter(|_| fill)).map(c32)
        }
        // the radio's dot's size, and its circle's outer edge held by each entry's expansion
        // (`style::derived::mark_size`, `hold_circle`)
        (Some("radio"), "normal", None, "spacing.icon_width_inner") => {
            number_at(c, "radio.dot(NONE).min_size[0]")?
                .filter(|d| d.is_finite())
                .map(|d| Val::F32(convert::clamp_length(1.5 * d)))
        }
        (Some("radio"), _, None, p) if p.ends_with(".expansion") => {
            let cell = cell().ok_or("a scoped sink")?;
            let w = widget_entry(&cell.visuals.widgets, state).ok_or("a widget entry")?;
            Some(Val::F32(-w.bg_stroke.width))
        }
        // ---- D7: a tool button's hovered and pressed fill, the one a rule states for the state,
        // else the cell's own; its outline, each of colour and width the one
        // a rule states for `HOVER` or `PRESSED`, as stated, else egui's own (rule 0); where the
        // theme states neither, the toolbar keeps its resting stroke (`style::roles::toolbar`) ----
        (Some("toolbar"), "normal", None, _) if hover_or_press && field == "weak_bg_fill" => {
            colour_at(c, &format!("toolbar.button({flag}).fill"))?.map(c32)
        }
        (Some("toolbar"), "normal", None, _) if hover_or_press && kind == "bg_stroke" => {
            let at = |q: &str| -> Result<native_theme::PartStyle, String> {
                match styled_at(c, ["toolbar", "button", q, ""])?.0 {
                    Styled::Part(part) => Ok(part),
                    _ => Err("the tool button is a part".to_owned()),
                }
            };
            let [hover, press] = [at("HOVER")?, at("PRESSED")?];
            let line =
                |part: &native_theme::PartStyle| part.from_state.contains(PartStated::STROKE);
            let part = if state == "hovered" { &hover } else { &press };
            if !(line(&hover) || line(&press)) {
                if field != "bg_stroke.color" {
                    return Ok(Some(None));
                }
                let rest = p.replacen(&format!(".{state}."), ".inactive.", 1);
                Some(read_style(loc, &rest).ok_or("the reader lacks the resting stroke")?)
            } else if !line(part) {
                Some(rule_0(c, sink, p)?)
            } else if field == "bg_stroke.color" {
                Some(or_rule_0(line_colour(part).map(c32), p)?)
            } else {
                Some(or_rule_0(
                    crate::stroke_width_of(part).map(|w| Val::F32(convert::clamp_length(w))),
                    p,
                )?)
            }
        }
        // ---- a role's hovered and pressed text, which it letters itself (`style::states::
        // write_states_with`, `TextSource`): the colour a rule states for the state, else egui's
        // own (rule 0); the status bar states none. The check mark's width likewise
        // (`style::variants::mark_widths`), with no width at rest only the stated ones ----
        (
            Some(
                w @ ("checkbox" | "combo_box" | "expander" | "segmented_control" | "sidebar"
                | "toolbar" | "status_bar" | "tab"),
            ),
            "normal",
            None,
            _,
        ) if hover_or_press
            && field == "fg_stroke.color"
            && !(w == "tab" && state == "hovered") =>
        {
            let text = match w {
                "checkbox" => Some("checkbox.checkmark"),
                "combo_box" => Some("combo_box.label"),
                "expander" => Some("expander.header_label"),
                "segmented_control" => Some("segmented_control.label"),
                "sidebar" => Some("sidebar.item_label"),
                "toolbar" => Some("toolbar.button_label"),
                "tab" => Some("tab.label"),
                _ => None,
            };
            let stated = match text {
                Some(t) => colour_at(c, &format!("{t}({flag}).color"))?,
                None => None,
            };
            Some(or_rule_0(stated.map(c32), p)?)
        }
        (Some("checkbox"), "normal", None, _) if hover_or_press && field == "fg_stroke.width" => {
            let stated = number_at(c, &format!("checkbox.checkmark({flag}).stroke_width"))?;
            if stated.is_none() && number_at(c, "checkbox.checkmark(NONE).stroke_width")?.is_none()
            {
                return Ok(Some(None));
            }
            Some(or_rule_0(
                stated.map(|w| Val::F32(convert::clamp_length(w))),
                p,
            )?)
        }
        // ---- the roles that keep their resting stroke when hovered or pressed (D5,
        // `style::roles::keeps_resting_stroke`): `hovered` and `active` take `inactive`'s colour ----
        (
            Some("scrollbar" | "slider" | "sidebar" | "status_bar" | "list" | "switch"),
            "normal",
            None,
            _,
        ) if hover_or_press && field == "bg_stroke.color" => {
            let rest = p.replacen(&format!(".{state}."), ".inactive.", 1);
            Some(read_style(loc, &rest).ok_or("the reader lacks the resting stroke")?)
        }
        // ---- the pressed box's outline, and the radio's: pressed with the pointer over it, as
        // egui draws it (`mapping::build::pressed_line`) ----
        (Some("checkbox" | "radio"), "normal", None, _)
            if state == "active" && kind == "bg_stroke" =>
        {
            let own = pressed_box(S::NONE);
            let stated = if field == "bg_stroke.width" {
                own.and_then(|own| crate::stroke_width_of(&own))
                    .map(|w| Val::F32(convert::clamp_length(w)))
            } else {
                let (rest, fill) = (indicator(S::NONE.into()), entry_fill(loc, state, scope));
                own.and_then(|own| line_colour(&own))
                    .map(|x| c32(crate::stroke_color_over(&rest, x, fill)))
            };
            Some(or_rule_0(stated, p)?)
        }
        // ---- a hovered or pressed tab's outline is the selected tab's in that state
        // ([`selected_tab_in`]); like a segmented control's, the base's stays where the theme
        // states none, at rest or for either state (`style::roles::role_state_borders`) ----
        (Some("tab"), "normal", None, p) if hover_or_press && kind == "bg_stroke" => {
            let rest = crate::mapping::build::drawn_tab(&r.tab.tab(S::SELECTED));
            let [hovered, pressed] = [S::HOVER, S::PRESSED].map(|s| selected_tab_in(r, s));
            let of_width = field == "bg_stroke.width";
            let fill = entry_fill(loc, state, scope);
            let own = |part: &PartStyle| {
                if of_width {
                    crate::stroke_width_of(part).map(|w| Val::F32(convert::clamp_length(w)))
                } else {
                    line_colour(part).map(|x| c32(crate::stroke_color_over(&rest, x, fill)))
                }
            };
            let at_rest = if of_width {
                crate::stroke_width_of(&rest).is_some()
            } else {
                crate::stroke_color_of(&rest).is_some()
            };
            let [hovered, pressed] = [hovered, pressed].map(|part| part.as_ref().and_then(&own));
            if !at_rest && hovered.is_none() && pressed.is_none() {
                return Ok(Some(None));
            }
            let stated = if state == "hovered" { hovered } else { pressed };
            Some(or_rule_0(stated, p)?)
        }
        // a disabled tab's: the selected tab's at rest drawn over a stated disabled fill, then
        // the selected tab's disabled one (`mapping::build::disabled_tabs`) ----
        (Some("tab"), "disabled", None, _) if state == "inactive" && kind == "bg_stroke" => {
            let own = selected_tab_in(r, S::DISABLED);
            let fill = entry_fill(loc, state, scope);
            if field == "bg_stroke.width" {
                return Ok(Some(
                    own.and_then(|own| crate::stroke_width_of(&own))
                        .map(|w| Val::F32(convert::clamp_length(w))),
                ));
            }
            let rest = crate::mapping::build::drawn_tab(&r.tab.tab(S::SELECTED));
            let over_fill = colour_at(c, "tab.tab(DISABLED).fill")?
                .and(crate::stroke_color_of(&rest))
                .map(|x| crate::stroke_color_over(&rest, x, fill));
            own.and_then(|own| line_colour(&own).map(|x| crate::stroke_color_over(&own, x, fill)))
                .or(over_fill)
                .map(c32)
        }
        // ---- §6.1 on the 0.8.0 model (0.8.0 spec §6, step 2): a hovered or pressed fill or
        // outline is the state's own, as given (an outline drawn over its entry's fill); one the
        // theme states nothing for, egui's own (rule 0). egui's `active` takes the pressed border
        // alone; a keyboard focus is the install plugin's ring (`mapping::build::button_states`) ----
        (_, "normal", None, p)
            if hover_or_press
                && state_part(scope, kind).is_some()
                && matches!(
                    field,
                    "weak_bg_fill" | "bg_fill" | "bg_stroke.color" | "bg_stroke.width"
                ) =>
        {
            let part = state_part(scope, kind).ok_or("a stateful part")?;
            let at = |q: &str| format!("{part}({q})");
            // a segmented control, drawn as buttons, keeps the base's hovered and pressed outline
            // colour (width) where the theme states none, at rest or for either state
            // (`style::roles::role_state_borders`)
            if kind == "bg_stroke" && scope == Some("segmented_control") {
                let rest = rest_outline(scope).ok_or("a resting outline")?;
                let property = field.strip_prefix("bg_").unwrap_or(field);
                let none = |h: &str| -> Result<bool, String> {
                    Ok(at_home(c, &format!("{h}.{property}"))? == Native::Null)
                };
                // a state's border colour as `state_line` reads it, a stroke stated as none
                // transparent
                let no_state = |q: &str| -> Result<bool, String> {
                    if property == "stroke.color" {
                        Ok(state_outline(c, &at(q), rest, None)?.is_none())
                    } else {
                        none(&at(q))
                    }
                };
                if none(rest)? && no_state("HOVER")? && no_state("PRESSED")? {
                    return Ok(Some(None));
                }
            }
            let stated = match field {
                "bg_stroke.color" => {
                    let fill = entry_fill(loc, state, scope);
                    let rest = rest_outline(scope).ok_or("a resting outline")?;
                    state_outline(c, &at(flag), rest, fill)?.map(c32)
                }
                "bg_stroke.width" => number_at(c, &format!("{}.stroke.width", at(flag)))?
                    .map(|w| Val::F32(convert::clamp_length(w))),
                _ => colour_at(c, &format!("{}.fill", at(flag)))?.map(c32),
            };
            Some(or_rule_0(stated, p)?)
        }
        // An open combo box's fill: the one a rule states for `OPEN`, else the resting one
        // `open` copies (§6.1).
        (Some("combo_box"), "normal", None, "visuals.widgets.open.weak_bg_fill") => {
            match colour_at(c, "combo_box.field(OPEN).fill")? {
                Some(x) => Some(c32(x)),
                None => colour_at(c, "combo_box.field(NONE).fill")?.map(c32),
            }
        }
        // E10: an open combo box's outline, the one a rule states for `OPEN` as stated, else the
        // resting one drawn over the open entry's fill (`style::roles::combo_box`).
        (Some("combo_box"), "normal", None, "visuals.widgets.open.bg_stroke.color") => {
            match colour_at(c, "combo_box.field(OPEN).stroke.color")? {
                Some(x) => Some(c32(x)),
                None => outline_at(
                    c,
                    "combo_box.field(NONE).stroke.color",
                    entry_fill(loc, state, scope),
                )?
                .map(c32),
            }
        }
        // The unchecked box at rest, and `open`, which copies it (§6.1): its fill, and its outline
        // drawn over its entry's fill, each where stated.
        (Some(w @ ("checkbox" | "radio")), "normal", None, _)
            if matches!(state, "inactive" | "open") && field == "bg_fill" =>
        {
            colour_at(c, &format!("{w}.indicator(NONE).fill"))?.map(c32)
        }
        (Some(w @ ("checkbox" | "radio")), "normal", None, _)
            if matches!(state, "noninteractive" | "inactive" | "open")
                && field == "bg_stroke.color" =>
        {
            outline_at(
                c,
                &format!("{w}.indicator(NONE).stroke.color"),
                entry_fill(loc, state, scope),
            )?
            .map(c32)
        }
        // The scroll bar thumb's corners, in its trough's and thumb's entries
        // (`style::derived::scrollbar_radii`); unstated, the base style's.
        (Some("scrollbar"), "normal", None, _)
            if matches!(state, "inactive" | "hovered" | "active") && field == "corner_radius" =>
        {
            let Val::Radius(base) = inherited else {
                return Err("a radius sink".to_owned());
            };
            number_at(c, "scrollbar.thumb(NONE).corners")?
                .map(|radius| Val::Radius(convert::to_corner_radius(base, radius)))
        }
        // ---- §6.14 on the 0.8.0 model: the window's shadow from its frame, a popup's from the
        // menu's panel where it states its shadows, else the popover's, under
        // `layout.shadow_enabled`; a surface's from its own part; a stated drop layer as stated,
        // else egui's geometry in `colors.shadow` (`mapping::build::base_source`, `frame_source`) ----
        (None, _, None, p)
            if p.starts_with("visuals.window_shadow.")
                || p.starts_with("visuals.popup_shadow.") =>
        {
            use crate::shadow::carrier::Part;
            let colour = crate::to_color32(r.colors.shadow);
            let own = c.scheme.default_style().visuals; // egui/src/memory/theme.rs:24-29
            let shadow = if p.starts_with("visuals.window_shadow.") {
                let frame = r.window.frame(native_theme::WindowState::default());
                let shadow = shadow_of(
                    own.window_shadow,
                    colour,
                    drop_layer(&frame),
                    shadowed(&frame),
                );
                carried(c, (Part::Window, false), shadow)
            } else {
                let (part, shadow) = popup_cast(c);
                carried(c, (part, false), shadow)
            };
            Some(shadow_field(shadow, p.rsplit('.').next().unwrap_or("")).ok_or("a shadow field")?)
        }
        (None, _, Some(owner @ ("dialog" | "popover" | "tooltip")), p)
            if p.starts_with("shadow.") =>
        {
            use crate::shadow::carrier::Part;
            let (part, carrier) = match owner {
                "dialog" => (&r.dialog.panel, Part::Dialog),
                "popover" => (&r.popover.panel, Part::Popover),
                _ => (&r.tooltip.panel, Part::Tooltip),
            };
            let own = c.scheme.default_style().visuals.popup_shadow; // egui/src/memory/theme.rs:24-29
            let shadow = shadow_of(
                own,
                crate::to_color32(r.colors.shadow),
                drop_layer(part),
                shadowed(part),
            );
            let shadow = carried(c, (carrier, true), shadow);
            Some(shadow_field(shadow, p.rsplit('.').next().unwrap_or("")).ok_or("a shadow field")?)
        }
        // the window surface's frame: `Frame::window`'s, the base style's window shadow
        // (`style::compile_from`), which the base's arm above gives
        (None, _, Some("window"), p) if p.starts_with("shadow.") => {
            use crate::shadow::carrier::Part;
            let own = c.scheme.default_style().visuals; // egui/src/memory/theme.rs:24-29
            let frame = r.window.frame(native_theme::WindowState::default());
            let shadow = shadow_of(
                own.window_shadow,
                crate::to_color32(r.colors.shadow),
                drop_layer(&frame),
                shadowed(&frame),
            );
            let shadow = carried(c, (Part::Window, true), shadow);
            Some(shadow_field(shadow, p.rsplit('.').next().unwrap_or("")).ok_or("a shadow field")?)
        }
        // a surface egui's preset frame casts no shadow for: a drop layer the theme states for
        // its part as stated, else the preset's (`style::frames::drop_shadow`)
        (
            None,
            _,
            Some(
                owner @ ("card" | "group_box" | "panel_left" | "panel_right" | "panel_top"
                | "toolbar_at_foot" | "panel_bottom"),
            ),
            p,
        ) if p.starts_with("shadow.") => {
            let part = match owner {
                "card" => r.card.container(S::NONE),
                "group_box" => r.group_box.container(S::NONE),
                "panel_left" | "panel_right" => r.sidebar.container(S::NONE),
                "panel_top" | "toolbar_at_foot" => r.toolbar.bar(S::NONE),
                _ => r.status_bar.bar.clone(),
            };
            let surface = surface_by_key(owner);
            let own = crate::style::egui_preset(surface, &c.styles().base).shadow; // §3.4
            let shadow = match drop_layer(&part) {
                Some(layer) => shadow_of(own, own.color, Some(layer), true),
                None => own,
            };
            let part = crate::shadow::carrier::Part::of_surface(surface);
            let shadow = carried(c, (part, true), shadow);
            Some(shadow_field(shadow, p.rsplit('.').next().unwrap_or("")).ok_or("a shadow field")?)
        }
        // The title bar's frame, drawn for a window without the focus: the title bar's fill in
        // the theme resolved for one (`mapping::build::frame_source`).
        (None, _, Some("window_title_bar"), "fill") => crate::fill_color(
            &c.inactive
                .window
                .title_bar(native_theme::WindowState::default()),
        )
        .map(c32),
        // ---- a disabled cell's outline (`style::variants::disabled_cell`): the resting one drawn
        // over a stated disabled fill (`outline_over`), then the one a rule states for
        // `DISABLED`, colour and width, drawn where it lies (`stated_outline`); with neither, the
        // cell it is built from stands; the slider's is the box of its number, a push button ----
        (
            Some(w @ ("button" | "checkbox" | "radio" | "combo_box" | "slider")),
            "disabled",
            None,
            _,
        ) if state == "inactive" && kind == "bg_stroke" => {
            let fill = match w {
                "slider" => widget_entry(&loc.visuals.widgets, state).map(|e| e.weak_bg_fill),
                _ => entry_fill(loc, state, scope),
            };
            let (w, name) = match w {
                "button" | "slider" => ("button", "body"),
                "checkbox" | "radio" => (w, "indicator"),
                _ => (w, "field"),
            };
            let part = format!("{w}.{name}");
            let [Styled::Part(rest), Styled::Part(off)] = [
                styled_at(c, [w, name, "NONE", ""])?.0,
                styled_at(c, [w, name, "DISABLED", ""])?.0,
            ] else {
                return Err(format!("`{part}` is a part"));
            };
            let stated = off.from_state.contains(PartStated::STROKE);
            if field == "bg_stroke.width" {
                return Ok(Some(
                    stated
                        .then(|| crate::stroke_width_of(&off))
                        .flatten()
                        .map(|w| Val::F32(convert::clamp_length(w))),
                ));
            }
            let over_fill = colour_at(c, &format!("{part}(DISABLED).fill"))?
                .and(crate::stroke_color_of(&rest))
                .map(|x| crate::stroke_color_over(&rest, x, fill));
            let own = stated
                .then(|| line_colour(&off))
                .flatten()
                .map(|x| crate::stroke_color_over(&off, x, fill));
            own.or(over_fill).map(c32)
        }
        (Some("checkbox" | "radio"), "selected_disabled", None, _)
            if state == "inactive" && kind == "bg_stroke" =>
        {
            let (alone, own) = (
                indicator(S::DISABLED.into()),
                box_at(S::DISABLED, S::CHECKED),
            );
            let checked = indicator(S::CHECKED.into());
            let stated = stated_for(&alone, &own, PartStated::STROKE);
            let fill = entry_fill(loc, state, scope);
            if field == "bg_stroke.width" {
                return Ok(Some(
                    stated
                        .then(|| crate::stroke_width_of(&own))
                        .flatten()
                        .map(|w| Val::F32(convert::clamp_length(w))),
                ));
            }
            let over_fill = (stated_for(&alone, &own, PartStated::FILL)
                && crate::fill_color(&own).is_some())
            .then(|| line_colour(&checked))
            .flatten()
            .map(|x| crate::stroke_color_over(&checked, x, fill));
            let disabled = stated
                .then(|| line_colour(&own))
                .flatten()
                .map(|x| crate::stroke_color_over(&own, x, fill));
            disabled.or(over_fill).map(c32)
        }
        // ---- the splitter's strokes (`style::derived::splitter_strokes`): hovered, the colour a
        // rule states for `HOVER`, else the entry's own; dragged, the one for `PRESSED`, else
        // egui's own (rule 0) ----
        (Some("splitter"), "normal", None, "visuals.widgets.hovered.fg_stroke.color") => {
            colour_at(c, "splitter.handle(HOVER).fill")?.map(c32)
        }
        (Some("splitter"), "normal", None, "visuals.widgets.active.fg_stroke.color") => Some(
            or_rule_0(colour_at(c, "splitter.handle(PRESSED).fill")?.map(c32), p)?,
        ),
        // the strip the splitter is taken hold of in (`style::derived::splitter_grab`): half of it
        // to each side, and at least the divider's own width
        (Some("splitter"), "normal", None, "interaction.resize_grab_radius_side") => {
            let divider = number_at(c, "splitter.divider_width")?;
            number_at(c, "splitter.grab_width")?
                .map(|strip| divider.map_or(strip, |width| strip.max(width)))
                .map(|strip| Val::F32(0.5 * convert::clamp_length(strip)))
        }
        // ---- §6.3 on the 0.8.0 model (`mapping::build::variant_source`): a disabled cell's fill is
        // the one a rule states for `DISABLED`, else the cell it is built from stands ----
        (
            Some(w @ ("button" | "combo_box" | "checkbox" | "radio" | "slider" | "switch")),
            "disabled",
            None,
            "visuals.widgets.inactive.weak_bg_fill" | "visuals.widgets.inactive.bg_fill",
        ) => {
            let part = match w {
                "button" => "button.body",
                "combo_box" => "combo_box.field",
                "checkbox" => "checkbox.indicator",
                "radio" => "radio.indicator",
                // the box of the slider's number, a push button, and the rail
                "slider" if field == "weak_bg_fill" => "button.body",
                "slider" => "slider.track",
                _ => "switch.track",
            };
            colour_at(c, &format!("{part}(DISABLED).fill"))?.map(c32)
        }
        (Some("input"), "disabled", None, "visuals.text_edit_bg_color") => {
            colour_at(c, "input.field(DISABLED).fill")?.map(|x| Val::OptColor(Some(x)))
        }
        (Some("slider"), "disabled", None, "visuals.selection.bg_fill") => {
            colour_at(c, "slider.active_track(DISABLED).fill")?.map(c32)
        }
        (Some("switch"), "disabled", None, "visuals.selection.bg_fill") => {
            let own = r
                .switch
                .track(StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED));
            stated_for(&r.switch.track(S::DISABLED), &own, PartStated::FILL)
                .then(|| crate::fill_color(&own))
                .flatten()
                .map(c32)
        }
        // The primary button in a disabled scope (§6.2): the fill and label a rule states for
        // `DISABLED` of the primary variant, the label only with the fill.
        (Some("button"), "disabled", None, "visuals.selection.bg_fill") => {
            colour_at(c, "button.body(DISABLED; variant=Primary).fill")?.map(c32)
        }
        (Some("button"), "disabled", None, "visuals.selection.stroke.color") => {
            if colour_at(c, "button.body(DISABLED; variant=Primary).fill")?.is_some() {
                colour_at(c, "button.label(DISABLED; variant=Primary).color")?.map(c32)
            } else {
                None
            }
        }
        // The disabled checked box (`style::variants::selected_disabled_cell`): the fill stated
        // for `DISABLED` of the checked box (the two queries), else its checked self; its mark
        // the disabled mark where stated, else the disabled label with that fill.
        (
            Some("checkbox" | "radio"),
            "selected_disabled",
            None,
            "visuals.widgets.inactive.bg_fill",
        ) => {
            let own = box_at(S::DISABLED, S::CHECKED);
            stated_for(&indicator(S::DISABLED.into()), &own, PartStated::FILL)
                .then(|| crate::fill_color(&own))
                .flatten()
                .map(c32)
        }
        (
            Some("checkbox"),
            "selected_disabled",
            None,
            "visuals.widgets.inactive.fg_stroke.color",
        ) => {
            let k = &r.checkbox;
            let off_on = StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED);
            let (mark_off, mark) = (k.checkmark(S::DISABLED), k.checkmark(off_on));
            let mark = (mark_off
                .from_state
                .contains(native_theme::IconStated::COLOR)
                || mark.from_state.contains(native_theme::IconStated::COLOR))
            .then(|| crate::mapping::reads::icon(&mark))
            .flatten();
            let own = box_at(S::DISABLED, S::CHECKED);
            let fill = stated_for(&k.indicator(S::DISABLED), &own, PartStated::FILL);
            let (label_off, label) = (k.label(S::DISABLED), k.label(off_on));
            let label = if label_off
                .from_state
                .contains(native_theme::TextStated::COLOR)
                || label.from_state.contains(native_theme::TextStated::COLOR)
            {
                crate::text_color_of(&label)
            } else {
                crate::state_text_color_of(&label_off)
            };
            match (mark, fill, label) {
                (Some(mark), _, _) => Some(c32(crate::to_color32(mark))),
                (None, true, Some(text)) => Some(c32(text)),
                _ => None,
            }
        }
        // a disabled text of its own, which no fade dims once more (`style::variants::own_text`)
        (Some("link"), "disabled", None, "visuals.disabled_alpha") => {
            let own = colour_at(c, "link.label(DISABLED).color")?;
            let rest = colour_at(c, "link.label(NONE).color")?;
            own.filter(|_| own != rest).map(|_| Val::F32(1.0))
        }
        (Some("toolbar"), "disabled", None, "visuals.disabled_alpha") => {
            let rest = inherited_style().visuals.widgets.inactive.fg_stroke.color;
            crate::state_text_color_of(&r.toolbar.button_label(S::DISABLED))
                .filter(|own| *own != rest)
                .map(|_| Val::F32(1.0))
        }
        // the selected tool button's fade (`style::variants::selected_from_disabled`)
        (Some("toolbar"), "selected_disabled", None, "visuals.disabled_alpha") => {
            number_at(c, "colors.disabled_opacity")?.map(|v| Val::F32(convert::unit_interval(v)))
        }
        // §6.3: the role's own `disabled_opacity`, which egui fades a disabled widget by on top
        // of its disabled colours (docs/platform-facts.md §2.1.6); unstated, the base style's
        (Some(w), _, None, "visuals.disabled_alpha") => {
            number_at(c, &format!("{w}.disabled_opacity"))?
                .map(|v| Val::F32(convert::unit_interval(v)))
        }
        // ---- §5.9: `slider.active_track(NONE).fill` is invisible without the trailing fill ----
        (None, _, None, "visuals.slider_trailing_fill") => Some(Val::Bool(true)),
        // §5.9, §6.6: a diameter's knob is round, in the base style and every slider cell.
        (_, _, None, "visuals.handle_shape") => Some(Val::Handle(egui::style::HandleShape::Circle)),
        // §5.5, §5.9: the scroll handle reads `bg_fill`, never `fg_stroke`.
        (None, _, None, "spacing.scroll.foreground_color") => Some(Val::Bool(false)),
        // inline code's fill, transparent where stated as none (the serialised theme holds no
        // colour for it), else egui's own
        (None, _, None, "visuals.code.bg_color") => crate::fill_color(&r.rich_text.code).map(c32),
        // inline code's colour: `rich_text.code_label`'s where it is not the window's text,
        // else none, the colour of the `Ui` it stands in
        (None, _, None, "visuals.code.text_color") => {
            let text = colour_at(c, "colors.window.foreground")?;
            Some(Val::OptColor(
                crate::text_color_of(&r.rich_text.code_label).filter(|&own| Some(own) != text),
            ))
        }
        // §6.1: the expander's hover fill lies in the collapsing-header frame.
        (Some("expander"), _, None, "visuals.collapsing_header_frame") => Some(Val::Bool(true)),
        // ---- §6.5 D1: the scroll fields, from the vertical bar's groove and thumb widths, an
        // overlay bar's under the pointer too, and overlay_mode ----
        (
            None,
            _,
            None,
            p @ ("spacing.scroll.floating"
            | "spacing.scroll.bar_width"
            | "spacing.scroll.bar_inner_margin"
            | "spacing.scroll.bar_outer_margin"
            | "spacing.scroll.floating_width"
            | "spacing.scroll.floating_allocated_width"),
        ) => {
            let (Some(g), Some(tw)) = (
                number_at(c, "scrollbar.track(NONE; orientation=Vertical).min_size[0]")?,
                number_at(c, "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]")?,
            ) else {
                return Ok(Some(None));
            };
            if !(g.is_finite() && tw.is_finite()) {
                return Ok(Some(None));
            }
            // the bar under the pointer, the resting one where no rule states it
            let wide = number_at(
                c,
                "scrollbar.track(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
            )?
            .map_or(g, |wide| wide);
            let wide_thumb = number_at(
                c,
                "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
            )?
            .map_or(tw, |wide| wide);
            let overlay = matches!(at_home(c, "scrollbar.overlay_mode")?, Native::Bool(true));
            if overlay && !(wide.is_finite() && wide_thumb.is_finite()) {
                return Ok(Some(None));
            }
            let g = convert::clamp_length(g);
            let tw = convert::clamp_length(tw).min(g);
            let wide = convert::clamp_length(wide);
            let wide_thumb = convert::clamp_length(wide_thumb).min(wide);
            // the thumb's margin at the view's edge, an overlay bar's under the pointer; the
            // middle of the groove where none is stated
            let rest = number_at(
                c,
                "scrollbar.thumb(NONE; orientation=Vertical).margin.right",
            )?;
            let margin = if overlay {
                number_at(
                    c,
                    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).margin.right",
                )?
                .or(rest)
            } else {
                rest
            };
            let free = if overlay { wide - wide_thumb } else { g - tw };
            let middle = free * 0.5;
            let (inner, outer) =
                margin
                    .filter(|margin| margin.is_finite())
                    .map_or((middle, middle), |margin| {
                        let outer = convert::clamp_length(margin).min(free);
                        (free - outer, outer)
                    });
            match (overlay, p) {
                (_, "spacing.scroll.floating") => Some(Val::Bool(overlay)),
                (false, "spacing.scroll.bar_width") => Some(Val::F32(tw)),
                (_, "spacing.scroll.bar_inner_margin") => Some(Val::F32(inner)),
                (_, "spacing.scroll.bar_outer_margin") => Some(Val::F32(outer)),
                (true, "spacing.scroll.floating_width") => Some(Val::F32(tw)),
                (true, "spacing.scroll.bar_width") => Some(Val::F32(wide_thumb)),
                (true, "spacing.scroll.floating_allocated_width") => Some(Val::F32(0.0)),
                _ => None, // the other branch's fields: not written
            }
        }
        // ---- the groove's slot: an overlay bar with a fully transparent track has no groove
        // (`egui/src/containers/scroll_area.rs:1485-1511`), so its opacities are 0 and the slot
        // holds the input background (`egui/src/style.rs:1513`) ----
        (None, "normal", None, "visuals.extreme_bg_color") => if no_groove(c)? {
            colour_at(c, "input.field(NONE).fill")?
        } else {
            colour_at(c, "scrollbar.track(NONE).fill")?
        }
        .map(c32),
        (Some("scrollbar"), "normal", None, "visuals.extreme_bg_color") => {
            colour_at(c, "scrollbar.track(NONE).fill")?.map(c32)
        }
        (
            None,
            "normal",
            None,
            "spacing.scroll.dormant_background_opacity"
            | "spacing.scroll.active_background_opacity"
            | "spacing.scroll.interact_background_opacity",
        ) => no_groove(c)?.then_some(Val::F32(0.0)),
        // ---- §6.6 D2: the slider's row and knob, of the knob's diameter ----
        (Some("slider"), "normal", None, "spacing.interact_size.y") => {
            number_at(c, "slider.thumb(NONE).min_size[0]")?
                .filter(|d| d.is_finite())
                .map(|d| Val::F32(convert::clamp_length(1.25 * d)))
        }
        // each entry's expansion less its own outline width, which egui widens in a state the
        // theme states no width for (rule 0), so the knob keeps its diameter there
        (Some("slider"), _, None, p) if p.ends_with(".expansion") => {
            let cell = cell().ok_or("a scoped sink")?;
            let Some(d) = number_at(c, "slider.thumb(NONE).min_size[0]")? else {
                return Ok(Some(None));
            };
            let w = widget_entry(&cell.visuals.widgets, state)
                .ok_or("a widget entry")?
                .fg_stroke
                .width;
            Some(Val::F32(match c.row_height() {
                Some(h) if d.is_finite() => {
                    let thickness = h.max(cell.spacing.interact_size.y); // egui/src/widgets/slider.rs:957-959
                    ((convert::clamp_length(d) - 0.8 * thickness) * 0.5).min(0.0) - w
                }
                _ => -w,
            }))
        }
        // ---- §6.7 D3: the spinner's size ----
        (Some("spinner"), "normal", None, "spacing.interact_size.y") => {
            let Val::F32(base_y) = inherited else {
                return Err("an f32 sink".to_owned());
            };
            let (Some(d), Some(m)) = (
                number_at(c, "spinner.diameter")?,
                number_at(c, "spinner.min_diameter")?,
            ) else {
                return Ok(Some(None));
            };
            let d = convert::finite_or(d, base_y);
            let m = convert::finite_or(m, 0.0);
            Some(Val::F32(convert::clamp_length(d.max(m))))
        }
        // ---- §6.8 D4: the slider's radius, `slider.track(NONE).corners` capped at half the
        // rail; unstated, egui's own ----
        (Some("slider"), "normal", None, "visuals.widgets.inactive.corner_radius") => {
            let Val::Radius(base) = inherited else {
                return Err("a radius sink".to_owned());
            };
            let cell = cell().ok_or("a scoped sink")?;
            let own = c
                .scheme
                .default_style()
                .visuals
                .widgets
                .inactive
                .corner_radius;
            match number_at(c, "slider.track(NONE).corners")? {
                Some(radius) if radius.is_finite() => {
                    let cap = cell.spacing.slider_rail_height * 0.5;
                    Some(Val::Radius(convert::to_corner_radius(
                        base,
                        radius.max(0.0).min(cap),
                    )))
                }
                // unstated or not finite
                _ => Some(Val::Radius(own)),
            }
        }
        // the box of the slider's number in its other states: egui's own there too where the
        // rail's radius is unstated, else the base style's
        (
            Some("slider"),
            "normal",
            None,
            path @ ("visuals.widgets.hovered.corner_radius"
            | "visuals.widgets.active.corner_radius"
            | "visuals.widgets.open.corner_radius"),
        ) => {
            let own = c.scheme.default_style().visuals.widgets;
            let own = match path {
                "visuals.widgets.hovered.corner_radius" => own.hovered,
                "visuals.widgets.active.corner_radius" => own.active,
                _ => own.open,
            };
            match number_at(c, "slider.track(NONE).corners")? {
                Some(radius) if radius.is_finite() => Some(inherited),
                _ => Some(Val::Radius(own.corner_radius)),
            }
        }
        // ---- §2 *Unstated sizes*: an unstated row height leaves egui's own `interact_size.y`,
        // never the base style's `button.body(NONE).min_size[1]` (`style::roles::row_height`) ----
        // E4: the menu's least row height where no row height is stated (S2: the row wins)
        (Some(w @ ("menu" | "list")), "normal", None, "spacing.interact_size.y") => {
            let own = c.scheme.default_style().spacing.interact_size.y; // egui/src/memory/theme.rs:24-29
            let stated = if w == "menu" {
                match number_at(c, "menu.item(NONE).max_size[1]")? {
                    Some(h) => Some(h),
                    None => number_at(c, "menu.item(NONE).min_size[1]")?,
                }
            } else {
                number_at(c, "list.row(NONE).min_size[1]")?
            };
            Some(Val::F32(
                stated
                    .filter(|h| h.is_finite())
                    .map_or(own, convert::clamp_length),
            ))
        }
        // ---- §6.10 R-BAR: the toolbar's bar height less its frame ----
        (Some("toolbar"), "normal", None, "spacing.interact_size.y") => {
            // Unstated or non-finite: egui's own (§2 *Unstated sizes*, `style::roles::row_height`).
            let Some(h) = number_at(c, "toolbar.bar(NONE).min_size[1]")?.filter(|h| h.is_finite())
            else {
                return Ok(Some(Some(Val::F32(
                    c.scheme.default_style().spacing.interact_size.y, // egui/src/memory/theme.rs:24-29
                ))));
            };
            let bar = Surface::Panel(crate::PanelSide::Top);
            let frame = c.styles().frame(bar);
            let cell = cell().ok_or("a scoped sink")?;
            // the separator's room, none where the panel shows no separator line
            let separator = if c.styles().separator_line(bar) {
                f32::from(convert::i8_from_f32_saturating(
                    cell.visuals.widgets.noninteractive.bg_stroke.width,
                ))
            } else {
                0.0
            };
            let total_v = f32::from(frame.inner_margin.top)
                + f32::from(frame.inner_margin.bottom)
                + 2.0 * frame.stroke.width
                + f32::from(frame.outer_margin.top)
                + f32::from(frame.outer_margin.bottom)
                + separator;
            Some(Val::F32(convert::clamp_length(h - total_v)))
        }
        // ---- §6.11 R-ARROW, and the checkbox's inset in the same field ----
        (Some("expander"), "normal", None, "spacing.icon_width_inner") => {
            number_at(c, "expander.arrow(NONE).size")?
                .filter(|s| s.is_finite())
                .map(|s| Val::F32(convert::clamp_length(s * (4.0 / 3.0))))
        }
        // the expander's leading padding: the arrow, centred on `indent / 2`, starts the stated
        // padding in, plus the line's width where the frame is drawn
        (Some("expander"), "normal", None, "spacing.indent") => {
            let [_, _, _, left] =
                with_line(sides_at(c, "expander.header(NONE)")?, expander_line(c)?);
            match (left, number_at(c, "expander.arrow(NONE).size")?) {
                (Some(left), Some(arrow)) if arrow.is_finite() => {
                    Some(Val::F32(convert::clamp_length(2.0 * left + arrow)))
                }
                _ => None,
            }
        }
        // ---- K824: a check box's and a radio button's row (`style::roles::check_row`): the
        // container's least height, or its padding round the label's line, the larger; unstated,
        // the indicator's width, else egui's own ----
        (Some(w @ ("checkbox" | "radio")), "normal", None, "spacing.interact_size.y") => {
            let own = egui::style::Spacing::default().interact_size.y;
            let indicator = number_at(c, &format!("{w}.indicator(NONE).min_size[0]"))?;
            let sane = |v: f32, or: f32| convert::clamp_length(if v.is_finite() { v } else { or });
            let least =
                number_at(c, &format!("{w}.container(NONE).min_size[1]"))?.map(|v| sane(v, own));
            let top = number_at(c, &format!("{w}.container(NONE).padding.top"))?;
            let bottom = number_at(c, &format!("{w}.container(NONE).padding.bottom"))?;
            let cell = cell().ok_or("a scoped sink")?;
            let size = match &cell.override_font_id {
                Some(font) => Some(font.size),
                None => cell
                    .text_styles
                    .get(&egui::TextStyle::Body)
                    .map(|font| font.size),
            };
            let around = match (top, bottom, size.and_then(|size| c.row_height_at(size))) {
                (Some(top), Some(bottom), Some(line)) => Some(
                    line + cell.spacing.extra_text_line_spacing
                        + sane(top, 0.0)
                        + sane(bottom, 0.0),
                ),
                _ => None,
            };
            Some(Val::F32(match (least, around) {
                (Some(a), Some(b)) => a.max(b),
                (a, b) => a
                    .or(b)
                    .or(indicator.map(|_| cell.spacing.icon_width))
                    .unwrap_or(own),
            }))
        }
        (Some("checkbox"), "normal", None, "spacing.icon_width_inner") => {
            let cell = cell().ok_or("a scoped sink")?;
            match sides_at(c, "checkbox.indicator(NONE)")? {
                [Some(tp), Some(right), Some(b), Some(l)]
                    if l.is_finite() && right.is_finite() && tp.is_finite() && b.is_finite() =>
                {
                    Some(Val::F32(convert::clamp_length(
                        cell.spacing.icon_width - (f32::midpoint(l, right) + f32::midpoint(tp, b)),
                    )))
                }
                _ => None,
            }
        }
        // ---- §6.12: the combo box's arrow area ----
        (Some("combo_box"), "normal", None, "spacing.icon_spacing") => {
            let Some(w) = number_at(c, "combo_box.arrow_area_width")?.filter(|w| w.is_finite())
            else {
                return Ok(Some(None));
            };
            let cell = cell().ok_or("a scoped sink")?;
            Some(Val::F32(convert::clamp_length(w - cell.spacing.icon_width)))
        }
        // ---- a stated row height drawn as the row's height at a text scale of 1 or less: the
        // menu's or the expander's pair-rule padding, or the list's inherited one, narrowed
        // until a one-line label (Body; the expander's title, Button) and its padding fit the
        // row, floored, never widened (`style::roles::fit_row_padding`) ----
        (Some(w @ ("menu" | "list" | "expander")), "normal", None, "spacing.button_padding.y") => {
            let own = inherited_style().spacing.button_padding;
            let (unfitted, stated, slot) = match w {
                "menu" => (
                    convert::button_padding_outside(
                        own,
                        with_line(
                            sides_at(c, "menu.item(NONE)")?,
                            number_at(c, "menu.item(NONE).stroke.width")?,
                        ),
                    )
                    .y,
                    number_at(c, "menu.item(NONE).max_size[1]")?,
                    egui::TextStyle::Body,
                ),
                "list" => (
                    own.y,
                    number_at(c, "list.row(NONE).min_size[1]")?,
                    egui::TextStyle::Body,
                ),
                _ => (
                    convert::button_padding_outside(
                        own,
                        with_line(sides_at(c, "expander.header(NONE)")?, expander_line(c)?),
                    )
                    .y,
                    number_at(c, "expander.header(NONE).min_size[1]")?,
                    egui::TextStyle::Button,
                ),
            };
            let cell = cell().ok_or("a scoped sink")?;
            let label = cell
                .text_styles
                .get(&slot)
                .and_then(|font| c.row_height_at(font.size))
                .map(|row| row + cell.spacing.extra_text_line_spacing);
            Some(Val::F32(match (stated.filter(|h| h.is_finite()), label) {
                (Some(h), Some(label)) if r.context.text_scale <= 1.0 => {
                    let fit = ((convert::clamp_length(h) - label) / 2.0).floor().max(0.0);
                    fit.min(unfitted)
                }
                _ => unfitted,
            }))
        }
        // ---- §5's pair rule (`style::base::button_padding_of`): four sides and the line width.
        // The expander reads `.x` on its trailing side only, so its `.x` is that side alone
        // (§7.4). ----
        (Some("expander"), "normal", None, "spacing.button_padding.x") => {
            let [_, right, _, _] =
                with_line(sides_at(c, "expander.header(NONE)")?, expander_line(c)?);
            right.map(|right| Val::F32(convert::clamp_length(right)))
        }
        // E4: a menu item's one horizontal padding is its stated left side, else the pair's
        (Some("menu"), "normal", None, "spacing.button_padding.x") => {
            let [top, right, bottom, left] = sides_at(c, "menu.item(NONE)")?;
            let items = with_line(
                [top, left.filter(|v| v.is_finite()).or(right), bottom, left],
                number_at(c, "menu.item(NONE).stroke.width")?,
            );
            Some(Val::F32(
                convert::button_padding_outside(inherited_style().spacing.button_padding, items).x,
            ))
        }
        // E4, E3: a popup's frame (`style::roles::popup_frame`), each property the first of the
        // parts it falls back through that states it — the menu's panel, then the popover's;
        // the drop-down's list before both: the inset of its items a side per padding side
        // (`i8`, §7.2), the line's colour and width, the corners; stated side by side, no line of
        // egui's and each side's in the margin beside the inset
        (Some(scope @ ("menu" | "combo_box.list")), "normal", None, p)
            if p.starts_with("spacing.menu_margin.")
                || p.starts_with("visuals.window_stroke.")
                || p == "visuals.menu_corner_radius" =>
        {
            let sides = popup_sides(c, scope)?;
            let property = match p {
                "visuals.window_stroke.color" => "stroke.color".to_owned(),
                "visuals.window_stroke.width" => "stroke.width".to_owned(),
                "visuals.menu_corner_radius" => "corners".to_owned(),
                _ => format!("padding.{}", p.rsplit('.').next().unwrap_or("")),
            };
            let mut first = Native::Null;
            for part in popup_panels(scope) {
                first = at_home(c, &format!("{part}.{property}"))?;
                if first != Native::Null {
                    break;
                }
            }
            let line = sides.and_then(|[top, right, bottom, left]| match p.rsplit('.').next() {
                Some("top") => top,
                Some("right") => right,
                Some("bottom") => bottom,
                Some("left") => left,
                _ => None,
            });
            match (first, p, line) {
                (_, "visuals.window_stroke.width", _) if sides.is_some() => {
                    Some(Val::F32(egui::Stroke::NONE.width))
                }
                (_, "visuals.window_stroke.color", _) if sides.is_some() => {
                    Some(c32(egui::Stroke::NONE.color))
                }
                (first, _, Some(line)) => {
                    let inset = match (first, inherited) {
                        (Native::Number(v), _) => f32::from(convert::i8_from_f32_saturating(v)),
                        (_, Val::F32(own)) => own,
                        (other, _) => return Err(format!("`{p}` from {other:?}")),
                    };
                    Some(Val::F32(f32::from(convert::i8_from_f32_saturating(
                        inset + line.width,
                    ))))
                }
                (Native::Null, _, None) => None,
                (Native::Color(x), _, None) => Some(c32(x)),
                (Native::Number(v), "visuals.menu_corner_radius", None) => {
                    let Val::Radius(own) = inherited else {
                        return Err("a radius sink".to_owned());
                    };
                    Some(Val::Radius(convert::to_corner_radius(own, v)))
                }
                (Native::Number(v), "visuals.window_stroke.width", None) => {
                    Some(Val::F32(convert::clamp_length(v)))
                }
                (Native::Number(v), _, None) => {
                    Some(Val::F32(f32::from(convert::i8_from_f32_saturating(v))))
                }
                (other, _, None) => return Err(format!("`{p}` from {other:?}")),
            }
        }
        // ---- E3: the drop-down's list (`style::roles::combo_box_list`): its fill and its shadow
        // where the list states them; its rows' padding, `combo_box.row_padding` else
        // `list.row(NONE)`'s, each side, by §5's pair rule, and their height where a vertical
        // padding is stated; the current row's look, `combo_box.item(HOVER)`, pressed
        // `(HOVER|PRESSED)`, its fill also the chosen row's where `combo_box.item(SELECTED)`
        // states none ----
        (Some("combo_box.list"), "normal", None, "visuals.window_fill") => {
            colour_at(c, "combo_box.list(NONE).fill")?.map(c32)
        }
        // a popup whose lines the plugin draws side by side has a carrier of its own for the shadow
        // it casts (`style::compile_from`, `Carriers::carry_popup`), which the menu's cell takes
        // after the base style: `raised`'s later one
        (Some(scope @ ("menu" | "combo_box.list")), "normal", None, p)
            if p.starts_with("visuals.popup_shadow.") =>
        {
            use crate::shadow::carrier::Part;
            let sided = popup_sides(c, scope)?.is_some();
            let list = r.combo_box.list(S::NONE);
            let base = c.styles().base.visuals.popup_shadow;
            let own_shadow = scope == "combo_box.list"
                && !crate::shadow::carrier::casts_none(base)
                && list.stated.contains(PartStated::SHADOWS);
            let shadow = if own_shadow {
                Some(shadow_of(
                    base,
                    base.color,
                    drop_layer(&list),
                    shadowed(&list),
                ))
            } else {
                sided.then(|| popup_cast(c).1)
            };
            let part = if scope == "menu" {
                Part::Menu
            } else {
                Part::ComboBoxList
            };
            match shadow {
                Some(shadow) => Some(
                    shadow_field(
                        carried(c, (part, scope == "menu"), shadow),
                        p.rsplit('.').next().unwrap_or(""),
                    )
                    .ok_or("a shadow field")?,
                ),
                None => None,
            }
        }
        (
            Some("combo_box.list"),
            "normal",
            None,
            p @ ("spacing.button_padding.x" | "spacing.button_padding.y"),
        ) => {
            let padding = list_padding(c)?;
            let padding =
                convert::button_padding_outside(inherited_style().spacing.button_padding, padding);
            Some(Val::F32(if p.ends_with(".x") {
                padding.x
            } else {
                padding.y
            }))
        }
        (Some("combo_box.list"), "normal", None, "spacing.interact_size.y") => {
            let [top, _, bottom, _] = list_padding(c)?;
            if top.is_none() && bottom.is_none() {
                None
            } else {
                list_row(c)?.map(Val::F32)
            }
        }
        (Some("combo_box"), "normal", None, "spacing.combo_height") => {
            match (r.combo_box.max_rows, list_row(c)?) {
                (Some(n), Some(row)) => Some(Val::F32(n as f32 * row)),
                _ => None,
            }
        }
        (Some("combo_box.list"), "normal", None, p)
            if p.starts_with("visuals.widgets.hovered.")
                || p.starts_with("visuals.widgets.active.")
                || p == "visuals.selection.bg_fill" =>
        {
            let query = if p.starts_with("visuals.widgets.active.") {
                "HOVER|PRESSED"
            } else if p == "visuals.selection.bg_fill"
                && colour_at(c, "combo_box.item(SELECTED).fill")?.is_some()
            {
                "SELECTED"
            } else {
                "HOVER"
            };
            let home = |property: &str| format!("combo_box.item({query}).{property}");
            match field {
                "weak_bg_fill" | "bg_fill" | "" => colour_at(c, &home("fill"))?.map(c32),
                "bg_stroke.color" => match at_home(c, &home("stroke.color"))? {
                    Native::Color(x) => Some(c32(x)),
                    Native::Null => {
                        let part =
                            part_of(c, &home("stroke.color"))?.ok_or("combo_box.item is a part")?;
                        (part.from_state.contains(PartStated::STROKE)
                            && matches!(part.stroke, native_theme::Stroke::None))
                        .then_some(c32(Color32::TRANSPARENT))
                    }
                    other => return Err(format!("`{p}` from {other:?}")),
                },
                "bg_stroke.width" => {
                    number_at(c, &home("stroke.width"))?.map(|w| Val::F32(convert::clamp_length(w)))
                }
                "corner_radius" => {
                    let entry = widget_entry(&inherited_style().visuals.widgets, state)
                        .ok_or("an entry")?
                        .corner_radius;
                    number_at(c, &home("corners"))?
                        .map(|v| Val::Radius(convert::to_corner_radius(entry, v)))
                }
                _ => None,
            }
        }
        // ---- a tab's height from its label's line and the padding above and below it
        // (`style::roles::tab_height`; kde-more.md K252): at least the least height, and the
        // pair rule's vertical padding half a point less, floored, so the label fits in it ----
        (Some("tab"), "normal", None, "spacing.interact_size.y") => {
            let Val::F32(kept) = inherited else {
                return Err("an f32 sink".to_owned());
            };
            let least = match number_at(c, "tab.tab(NONE).min_size[1]")? {
                Some(h) if h.is_finite() => convert::clamp_length(h),
                Some(_) => c.scheme.default_style().spacing.interact_size.y, // egui/src/memory/theme.rs:24-29
                None => kept,
            };
            Some(Val::F32(match tab_height(c)? {
                Some(h) => least.max(h),
                None => least,
            }))
        }
        (Some("tab"), "normal", None, "spacing.button_padding.y") => {
            let y = convert::button_padding_outside(
                inherited_style().spacing.button_padding,
                padded(c, scope)?,
            )
            .y;
            Some(Val::F32(if tab_height(c)?.is_some() {
                (y - 0.5).floor().max(0.0)
            } else {
                y
            }))
        }
        // ---- a field's, and the slider's number's, which is a push button: at least half of
        // what the line leaves of the least height, in whole points (`style::roles::field_height`,
        // `style::roles::slider`) ----
        (Some(w @ ("input" | "slider")), "normal", None, "spacing.button_padding.y") => {
            let base = inherited_style().spacing;
            let cell = cell().ok_or("a scoped sink")?;
            let row = cell
                .text_styles
                .get(&egui::TextStyle::Body)
                .and_then(|font| c.row_height_at(font.size))
                .ok_or("a measured row")?;
            let left = base.interact_size.y - row - cell.spacing.extra_text_line_spacing;
            let (y, room) = if w == "input" {
                let pair = convert::button_padding_outside(base.button_padding, padded(c, scope)?);
                (pair.y, (left / 2.0).floor())
            } else {
                (base.button_padding.y, (left / 2.0).ceil())
            };
            Some(Val::F32(y.max(convert::clamp_length(room))))
        }
        // ---- a field's least height: the button's the base holds, and where the field's line is
        // spaced at least that line and the padding, in whole points as egui pads by
        // (`style::roles::field_height`) ----
        (Some("input"), "normal", None, "spacing.interact_size.y") => {
            let cell = cell().ok_or("a scoped sink")?;
            let row = cell
                .text_styles
                .get(&egui::TextStyle::Body)
                .and_then(|font| c.row_height_at(font.size))
                .ok_or("a measured row")?;
            let spaced = cell.spacing.extra_text_line_spacing;
            let height = (row + spaced + 2.0 * cell.spacing.button_padding.y.round()).ceil();
            (spaced > 0.0).then(|| {
                let least = inherited_style().spacing.interact_size.y;
                Val::F32(least.max(convert::clamp_length(height)))
            })
        }
        (_, "normal", None, p @ ("spacing.button_padding.x" | "spacing.button_padding.y"))
            if padded_part(scope).is_some() =>
        {
            let padding = convert::button_padding_outside(
                inherited_style().spacing.button_padding,
                padded(c, scope)?,
            );
            Some(Val::F32(if p.ends_with(".x") {
                padding.x
            } else {
                padding.y
            }))
        }
        // ---- a field's own line box (`style::roles::field_line`; kde-more.md K253), over the
        // row of the field's font; the body's where the field states none ----
        (Some("input"), _, None, "spacing.extra_text_line_spacing") => {
            let text = r.input.text(S::NONE);
            let row = cell()
                .ok_or("a scoped sink")?
                .text_styles
                .get(&egui::TextStyle::Body)
                .and_then(|font| c.row_height_at(font.size));
            match row {
                Some(row) if text.stated.contains(native_theme::TextStated::LINE_HEIGHT) => {
                    Some(Val::F32(if text.line_height.is_finite() {
                        convert::clamp_length(text.line_height - row)
                    } else {
                        0.0
                    }))
                }
                _ => None,
            }
        }
        // ---- §6.15: the line spacing, from the row height the build measured ----
        // 0.8.3 (S §3.1): a body that states its line box gets it as it is
        (None, _, None, "spacing.extra_text_line_spacing")
            if r.typography
                .body
                .stated
                .contains(native_theme::TextStated::LINE_HEIGHT) =>
        {
            let line = r.typography.body.line_height;
            Some(Val::F32(match c.row_height() {
                Some(row) if line.is_finite() => convert::clamp_length(line - row),
                _ => 0.0,
            }))
        }
        (None, _, None, "spacing.extra_text_line_spacing") => {
            let size = c
                .styles()
                .base
                .text_styles
                .get(&egui::TextStyle::Body)
                .map(|f| f.size);
            let line_height = number_at(c, "typography.line_height_multiplier")?;
            Some(Val::F32(match (c.row_height(), size, line_height) {
                (Some(row), Some(size), Some(lh)) if lh.is_finite() => {
                    convert::clamp_length(lh * size - row)
                }
                _ => 0.0,
            }))
        }
        // ---- the tooltip delay: the theme's milliseconds as egui's seconds ----
        (None, _, None, "interaction.tooltip_delay") => r
            .timings
            .tooltip_show_ms
            .map(|ms| Val::F32((f64::from(ms) / 1000.0) as f32)),
        // E3: the window after a tooltip in which the next one shows without the delay
        (None, _, None, "interaction.tooltip_grace_time") => r
            .timings
            .tooltip_reshow_ms
            .map(|ms| Val::F32((f64::from(ms) / 1000.0) as f32)),
        // E16: how long egui's own fades last
        (None, _, None, "animation_time") => r
            .motion_tokens
            .fast
            .map(|fast| Val::F32((f64::from(fast.duration_ms) / 1000.0) as f32)),
        // E13: the views' ends and edges, and how egui fades a scroll bar's hovered handle in
        (None, _, None, "spacing.scroll.kinetic.rubber_band") => r.layout.overscroll.map(Val::Bool),
        (None, _, None, "spacing.scroll.fade.strength") => r
            .layout
            .scroll_edge_fade
            .filter(|fades| !fades)
            .map(|_| Val::F32(0.0)),
        (
            Some("scrollbar"),
            _,
            None,
            "animation_time" | "hover_highlight.delay" | "hover_highlight.easing",
        ) => {
            use egui::emath::easing::Easing;
            use native_theme::Timing;
            let thumb = r.scrollbar.thumb(StyleQuery::new(S::NONE));
            let seconds = |ms: u32| Some(Val::F32((f64::from(ms) / 1000.0) as f32));
            thumb.transition.and_then(|t| match (p, t.timing) {
                ("animation_time", _) => seconds(t.duration_ms),
                ("hover_highlight.delay", _) => seconds(t.delay_ms),
                (_, Timing::Linear) => Some(Val::Easing(Easing::Linear)),
                (_, Timing::QuadInOut) => Some(Val::Easing(Easing::QuadraticInOut)),
                _ => None,
            })
        }
        // ---- the caret's blink: the theme's milliseconds as egui's seconds, written only where
        // the theme states a hidden duration ----
        (None, _, None, "visuals.text_cursor.blink") => {
            r.caret.blink_off_ms.map(|off| Val::Bool(off != 0))
        }
        (None, _, None, "visuals.text_cursor.off_duration") => r
            .caret
            .blink_off_ms
            .map(|off| Val::F32((f64::from(off) / 1000.0) as f32)),
        (None, _, None, "visuals.text_cursor.on_duration") => {
            match (r.caret.blink_on_ms, r.caret.blink_off_ms) {
                (Some(on), Some(_)) => Some(Val::F32((f64::from(on) / 1000.0) as f32)),
                _ => None,
            }
        }
        // ---- E15: the hinting, off where the theme states none of it, and the line under
        // composed text (`style::base::compose_lines`): its colour, else the field's text's; its
        // thickness, else the underline's of the face the field's text is drawn in ----
        (None, _, None, "visuals.text_options.font_hinting") => (r.typography.rendering.hinting
            == Some(native_theme::FontHinting::None))
        .then_some(Val::Bool(false)),
        // ---- the coverage's curve under the theme's own text colour
        // (`style::coverage::transfer`) ----
        (None, _, None, "visuals.text_options.color_transfer_function") => r
            .typography
            .rendering
            .coverage
            .zip(r.colors.window.foreground)
            .and_then(|(coverage, text)| {
                let text = convert::Rgba::from(text);
                crate::style::coverage::transfer(coverage, [text.r, text.g, text.b])
            })
            .map(Val::Transfer),
        (None, _, None, p) if p.starts_with("visuals.ime_composition.") => {
            use native_theme::DecorationKind;
            let line = r.typography.composition_underline.as_ref();
            let colour = p.ends_with(".color");
            match line.map(|line| (line.kind, line)) {
                Some((DecorationKind::None, _)) if colour => Some(c32(egui::Stroke::NONE.color)),
                Some((DecorationKind::None, _)) => Some(Val::F32(egui::Stroke::NONE.width)),
                Some((DecorationKind::Underline, line)) if colour => match line.color {
                    Some(stated) => Some(c32(crate::to_color32(stated))),
                    None => colour_at(c, "input.text(NONE).color")?.map(c32),
                },
                Some((DecorationKind::Underline, line)) => match line.thickness {
                    Some(stated) => Some(Val::F32(convert::clamp_length(stated))),
                    None => number_at(c, "input.text(NONE).size_px")?
                        .and_then(|size| c.underline_at(size))
                        .map(Val::F32),
                },
                _ => None,
            }
        }
        // ---- the table's line under its header (`style::roles::list`): the bottom side of the
        // header's stroke, else the grid's where the theme states nothing of one, else
        // egui_extras' own ----
        (Some("list"), _, None, "visuals.table.header_stroke.color") => {
            match colour_at(c, "list.header(NONE).stroke.color")? {
                Some(x) => Some(c32(x)),
                None if separated_width(c).is_some() => colour_at(c, "list.grid_color")?.map(c32),
                None => None,
            }
        }
        // ---- the table's cells (`style::roles::list`): the padding of a table's own row, which a
        // theme may state apart from the plain list's ----
        (Some("list"), _, None, p) if p.starts_with("visuals.table.cell_margin.") => {
            let side = p.rsplit('.').next().unwrap_or("");
            number_at(c, &format!("list.row(NONE; variant=Table).padding.{side}"))?
                .map(|v| Val::F32(f32::from(convert::i8_from_f32_saturating(v))))
        }
        // ---- E7: the table's grid and stripes (`style::roles::list`): shown, the row lines are
        // the column lines; hidden, neither is drawn; unstated, as inherited ----
        (Some("list"), _, None, "visuals.table.striped") => r.list.alternate_rows.map(Val::Bool),
        (Some("list"), _, None, "visuals.table.row_stroke.width") => match r.list.grid_shown {
            Some(true) => Some(Val::F32(grid_width(c))),
            Some(false) => Some(Val::F32(egui::Stroke::NONE.width)),
            None => None,
        },
        (Some("list"), _, None, "visuals.table.row_stroke.color") => match r.list.grid_shown {
            Some(true) => colour_at(c, "list.grid_color")?.map(c32),
            Some(false) => Some(c32(egui::Stroke::NONE.color)),
            None => None,
        },
        // the lines' widths: `list.grid_width` and the header's bottom line, else the separator's
        // where the theme states nothing of a grid, else egui_extras' own, which the base style
        // keeps
        (Some("list"), _, None, "visuals.table.column_stroke.width") => match r.list.grid_shown {
            Some(false) => Some(Val::F32(egui::Stroke::NONE.width)),
            _ => r
                .list
                .grid_width
                .map(|_| grid_width(c))
                .or(separated_width(c))
                .map(Val::F32),
        },
        (Some("list"), _, None, "visuals.table.header_stroke.width") => {
            let own = c.scheme.default_style().visuals.table.header_stroke.width;
            number_at(c, "list.header(NONE).stroke.width")?
                .map(|w| convert::clamp_length(if w.is_finite() { w } else { own }))
                .or(separated_width(c))
                .map(Val::F32)
        }
        (Some("list"), _, None, "visuals.table.column_stroke.color") => match r.list.grid_shown {
            Some(false) => Some(c32(egui::Stroke::NONE.color)),
            _ => colour_at(c, "list.grid_color")?.map(c32),
        },
        // the resize line at rest: the column line where the grid's width is stated or is the
        // separator's, none where the grid is hidden, else egui's own `None` (review AI, S1)
        (Some("list"), _, None, "visuals.table.resize_stroke.width") => {
            match (r.list.grid_shown, r.list.grid_width) {
                (Some(false), _) => Some(Val::OptF32(Some(egui::Stroke::NONE.width))),
                (_, Some(_)) => Some(Val::OptF32(Some(grid_width(c)))),
                (_, None) => separated_width(c).map(|w| Val::OptF32(Some(w))),
            }
        }
        (Some("list"), _, None, "visuals.table.resize_stroke.color") => {
            match (r.list.grid_shown, r.list.grid_width.or(separated_width(c))) {
                (Some(false), _) => Some(Val::OptColor(Some(egui::Stroke::NONE.color))),
                (_, Some(_)) => colour_at(c, "list.grid_color")?.map(|x| Val::OptColor(Some(x))),
                (_, None) => None,
            }
        }
        // ---- §6.16: the layout gap ----
        (None, _, None, "spacing.item_spacing.x" | "spacing.item_spacing.y") => {
            match r.layout.widget_gap {
                Some(g) if g.is_finite() => Some(Val::F32(convert::clamp_length(g))),
                _ => None,
            }
        }
        _ => return Ok(None),
    }))
}

// ---- T10 --------------------------------------------------------------------------------------

/// T10 (C6), on the 0.8.0 build (`combinations`): every declared sink of a row, on every
/// preset the row holds on (`only_on`, `not_on`), holds the value at its home or its location's
/// formula gives (`expected`), in both schemes; a home the theme states nothing for leaves the
/// value the location inherits, and a hovered or pressed one egui's own (0.8.0 spec §10, rule 0);
/// `exceptions` are the only relaxation.
#[test]
fn t10_every_sink_holds_the_leafs_value() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest::load();
    let combinations = combinations()?;
    let mut failures = Vec::new();
    let mut stale = Vec::new();
    for c in &combinations {
        let label = c.label();
        for (home, row) in &manifest.rows {
            if row.verdict == Verdict::Unmappable
                || row.tested_by.is_some()
                || !holds_on(row, c.key)
            {
                continue;
            }
            for sink in &row.sinks {
                let at = (&sink.scope, &sink.variant, &sink.surface);
                let (got, inherited) = read_sink(c, sink);
                let (Some(got), Some(inherited)) = (got, inherited) else {
                    failures.push(format!(
                        "{label}: `{home}` → `{}` at {at:?}: the reader lacks this path",
                        sink.path
                    ));
                    continue;
                };
                let want = match expected(c, &manifest.rows, (home, row), sink, inherited) {
                    Ok(want) => want.unwrap_or(inherited), // unstated: the location keeps what it inherits
                    Err(why) => {
                        failures.push(format!(
                            "{label}: `{home}` → `{}` at {at:?}: {why}",
                            sink.path
                        ));
                        continue;
                    }
                };
                match row
                    .exceptions
                    .iter()
                    .find(|(preset, _)| preset.as_str() == c.key)
                {
                    Some((_, why)) => {
                        if got == want {
                            stale.push(format!("{label}: `{home}` → `{}` is excepted ({why}) yet holds the expected value", sink.path));
                        }
                    }
                    None => {
                        if got != want {
                            failures.push(format!(
                                "{label}: `{home}` → `{}` at {at:?}: got {got:?}, want {want:?}",
                                sink.path
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} sink(s) differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        stale.is_empty(),
        "{} stale exception(s):\n{}",
        stale.len(),
        stale.join("\n")
    );
    Ok(())
}

/// T10's expander arm (`spacing.button_padding.y` in the expander cell, the fit of
/// `style::roles::fit_row_padding`) on a case that needs the fit, which no bundled preset is:
/// every one's header holds its title and padding, so the bundled presets hold the arm only as
/// the theme's padding. material-3 with its 48 px header (`expander.header(NONE).min_size[1]`)
/// lowered to 24 by a patch, as
/// `a_stated_header_height_is_the_drawn_header_at_a_text_scale_of_one` builds it: each sink the
/// manifest declares there holds the arm's value, and that value is narrower than the pair-rule
/// padding the theme states, so an arm that left the padding unfitted fails.
#[test]
fn t10_the_expander_arm_holds_a_fitted_header() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{Preset, Theme as NtTheme, ThemePatch};
    const HEADER: &str = "expander.header(NONE).min_size[1]";
    let manifest = Manifest::load();
    let [m3, _] = pair("material-3", &NtTheme::preset(Preset::Material3))?;
    assert_eq!(
        number_at(&m3, HEADER)?,
        Some(48.0),
        "material-3's stated header"
    );
    let low = NtTheme::preset(Preset::Material3).with_patch(ThemePatch::from_toml(
        "[[widgets.expander.rules]]\nheader.min_size = [\"none\", 24.0]\n",
    )?);
    let [c, _] = pair("material-3", &low)?;
    assert_eq!(number_at(&c, HEADER)?, Some(24.0), "material-3 at 24");
    let mut checked = Vec::new();
    for (home, row) in &manifest.rows {
        let sinks = row.sinks.iter().filter(|sink| {
            sink.scope.as_deref() == Some("expander")
                && sink.variant.as_deref().unwrap_or("normal") == "normal"
                && sink.path == "spacing.button_padding.y"
        });
        for sink in sinks {
            let (Some(got), Some(inherited)) = read_sink(&c, sink) else {
                return Err(
                    format!("`{home}`: the reader lacks the expander cell's padding").into(),
                );
            };
            let want = expected(&c, &manifest.rows, (home, row), sink, inherited)
                .map_err(|why| format!("`{home}`: {why}"))?
                .unwrap_or(inherited);
            assert_eq!(
                got, want,
                "`{home}` → the expander cell's spacing.button_padding.y"
            );
            let unfitted = convert::button_padding_outside(
                inherited_style(&c, sink).spacing.button_padding,
                with_line(sides_at(&c, "expander.header(NONE)")?, expander_line(&c)?),
            )
            .y;
            assert!(
                matches!(want, Val::F32(fit) if fit < unfitted),
                "`{home}`: {want:?} is not narrower than the theme's {unfitted}"
            );
            checked.push(home.as_str());
        }
    }
    assert!(
        checked.contains(&HEADER),
        "the manifest declares the fit at {HEADER}: {checked:?}"
    );
    Ok(())
}

/// The §6.11 rule T10 names, through the atlas: where a bundled preset states all four sides of
/// `checkbox.indicator(NONE).padding`, the checkbox cell's `icon_width_inner` is its box less
/// the mean of both pairs, `clamp_length`'s floor below; where it states none, egui's own
/// value stands. At least one preset states them, so the stated arm is met; the cases the old
/// test made by editing adwaita's padding (pairs set apart, every side above half the box) are
/// `style::derived`'s `the_checkbox_inset_is_the_box_less_the_mean_of_both_pairs`.
#[test]
fn t10_a_none_leaf_keeps_eguis_value() -> Result<(), Box<dyn std::error::Error>> {
    let egui_own = Theme::Light.default_style().spacing.icon_width_inner; // 8.0, egui/src/style.rs:1467
    let mut stated = Vec::new();
    for c in combinations()? {
        let cell = c.cell(Role::Checkbox, RoleVariant::Normal);
        let part = c
            .resolved
            .checkbox
            .indicator(native_theme::WidgetState::NONE);
        let got = cell.spacing.icon_width_inner;
        match crate::padding_of(&part) {
            [Some(top), Some(right), Some(bottom), Some(left)] => {
                let want = convert::clamp_length(
                    cell.spacing.icon_width
                        - (f32::midpoint(left, right) + f32::midpoint(top, bottom)),
                );
                assert_eq!(got, want, "{}: the box less the inset", c.label());
                stated.push(c.label());
            }
            [None, None, None, None] => {
                assert_eq!(got, egui_own, "{}: egui's own", c.label());
            }
            some => {
                return Err(format!("{}: a padding stated in part, {some:?}", c.label()).into());
            }
        }
    }
    assert!(
        !stated.is_empty(),
        "no bundled preset states the checkbox padding"
    );
    Ok(())
}

/// T10b: every path `style_diff` can emit, and every `Frame` field of every `Surface`, is a
/// sink of at least one row or a key of `[unwritten]`, and never both.
#[test]
fn t10b_every_style_path_is_a_sink_or_unwritten() {
    let manifest = Manifest::load();
    let declared: BTreeSet<String> = manifest
        .rows
        .values()
        .flat_map(|r| {
            r.sinks.iter().map(|s| match &s.surface {
                Some(surface) => format!("{surface}.{}", s.path),
                None => s.path.clone(),
            })
        })
        .collect();
    let mut missing = Vec::new();
    let mut both = Vec::new();
    let mut check = |path: String| match (
        declared.contains(&path),
        manifest.unwritten.contains_key(&path),
    ) {
        (true, true) => both.push(path),
        (false, false) => missing.push(path),
        _ => {}
    };
    for path in all_style_paths() {
        check(path);
    }
    // Every `Frame` field of every `Surface`, in `frame_diff`'s spelling — the same list the
    // sinks' `path`s are written in (§13.1) — prefixed with the surface's key.
    let frame_paths = all_frame_paths();
    for surface in Surface::all() {
        for field in &frame_paths {
            check(format!("{}.{field}", surface.key()));
        }
    }
    assert!(
        missing.is_empty(),
        "{} field(s) neither a sink nor `[unwritten]`:\n{}",
        missing.len(),
        missing.join("\n")
    );
    assert!(
        both.is_empty(),
        "{} field(s) both a sink and `[unwritten]`:\n{}",
        both.len(),
        both.join("\n")
    );
}

/// egui's own `Style` for the scheme `style` is drawn in (`Visuals::dark_mode`), which every
/// style the atlas builds starts from (`egui/src/memory/theme.rs:24-29`): the scheme the theme
/// was resolved in, which a palette may lock to the other one than the slot's.
fn own_style(style: &Style) -> Style {
    if style.visuals.dark_mode {
        Theme::Dark.default_style()
    } else {
        Theme::Light.default_style()
    }
}

/// Whether `sinks` name `path`, with an `override_font_id` taken as one `FontId`: its family
/// moves together with its declared size (`Option<FontId>`, `egui/src/style.rs:249`).
fn names(sinks: &[&Sink], path: &str) -> bool {
    let unit = |p: &str| {
        if covers("override_font_id", p) {
            "override_font_id".to_owned()
        } else {
            p.to_owned()
        }
    };
    sinks
        .iter()
        .any(|s| covers(&s.path, path) || covers(&unit(&s.path), &unit(path)))
}

/// T10c: every field of every location that no row declares there — the `[unwritten]` paths and
/// every field no sink at that location names — holds the value the location inherits (§3.4;
/// §13.1, *Inheritance*): egui's own `Style` for the base style, the base style for a role's
/// `Normal` cell (with egui's `menu_style` for `Role::Menu`), for a role's other cells the cell
/// each is built from (`mapping_tests::built_from`), and egui's preset frame over the base
/// style for a `Surface`.
/// §6's no-row writes in a cell (`mapping_tests::no_row_write`) count as declared there. On the
/// 0.8.0 build (`combinations`): the base style writes no field without a row, an unstated
/// hover or press keeping egui's own value (the 0.8.0 spec §10, rule 0).
#[test]
fn t10c_every_undeclared_field_holds_its_inherited_value() -> Result<(), Box<dyn std::error::Error>>
{
    let manifest = Manifest::load();
    let sinks: Vec<&Sink> = manifest.rows.values().flat_map(|r| &r.sinks).collect();
    let at = |scope: Option<&str>, variant: &str, surface: Option<&str>| -> Vec<&Sink> {
        sinks
            .iter()
            .copied()
            .filter(|s| {
                s.scope.as_deref() == scope
                    && s.variant.as_deref().unwrap_or("normal") == variant
                    && s.surface.as_deref() == surface
            })
            .collect()
    };
    let mut failures = Vec::new();
    for c in &combinations()? {
        let label = c.label();
        let base = &c.styles().base;
        let mut check = |location: String, declared: &[&Sink], moved: Vec<String>| {
            for path in moved {
                if !names(declared, &path) {
                    failures.push(format!("{label}: {location}: `{path}`"));
                }
            }
        };
        check(
            "base".to_owned(),
            &at(None, "normal", None),
            style_diff(&c.scheme.default_style(), base) // egui/src/memory/theme.rs:24-29
                .into_iter()
                // always Body, whatever the theme states (the manifest's `[unwritten]`)
                .filter(|p| p != "drag_value_text_style")
                .collect(),
        );
        for role in Role::all() {
            let mut inherited = Style::clone(base);
            if *role == Role::Menu {
                egui::containers::menu::menu_style(&mut inherited); // egui/src/containers/menu.rs:22
            }
            let normal = c.cell(*role, RoleVariant::Normal);
            for variant in RoleVariant::all() {
                let (from, cell) = match built_from(*role, *variant) {
                    None => (&inherited, normal),
                    Some(from) => (c.cell(*role, from), c.cell(*role, *variant)),
                };
                let moved: Vec<String> = style_diff(from, cell)
                    .into_iter()
                    .filter(|p| !no_row_write(*role, *variant, p))
                    .collect();
                check(
                    format!("{}/{}", role.key(), variant.key()),
                    &at(Some(role.key()), variant.key(), None),
                    moved,
                );
            }
        }
        for surface in Surface::all() {
            // §3.4, the §4.5 table; a preset that casts no shadow holds the surface's carrier
            // (the 0.8.3 spec, E10)
            let mut preset = crate::style::egui_preset(*surface, base);
            let part = crate::shadow::carrier::Part::of_surface(*surface);
            preset.shadow = carried(c, (part, true), preset.shadow);
            check(
                format!("surface {}", surface.key()),
                &at(None, "normal", Some(surface.key())),
                frame_diff(&preset, &c.styles().frame(*surface)),
            );
        }
    }
    assert!(
        failures.is_empty(),
        "{} undeclared field(s) moved from the value their location inherits:\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}

/// T10's `NaN` sweep over the 0.8.0 path's combinations (`combinations`): `Style` derives `PartialEq` (`egui/src/style.rs:241`)
/// and one `NaN` anywhere makes a value unequal to itself; `number_formatter` compares by
/// `Arc::ptr_eq` (`:57-62`) and always equals itself. `self_equal` spells `v == v` so
/// that `clippy::eq_op`, deny-by-default, does not fire on it. One atlas per preset holds both
/// schemes, so the even combinations cover every style.
#[test]
fn t10_every_style_equals_itself() -> Result<(), Box<dyn std::error::Error>> {
    for c in combinations()?.iter().filter(|c| c.scheme == Theme::Light) {
        for (loc, s) in all_styles(&c.atlas) {
            assert!(self_equal(&*s), "{}: {loc:?} is not equal to itself", c.key);
        }
        for (loc, frame) in all_frames(&c.atlas) {
            assert!(
                self_equal(&frame),
                "{}: {loc:?} is not equal to itself",
                c.key
            );
        }
    }
    Ok(())
}

// ---- T12 (C8) ---------------------------------------------------------------------------------

/// Straight-alpha sRGB in `0.0..=1.0`. A `Color32` is gamma-space sRGBA with *premultiplied*
/// alpha (`ecolor/src/color32.rs:8`), unmultiplied at this boundary (`:248`), before any blend.
#[derive(Clone, Copy, Debug)]
struct Straight {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

fn straight(c: Color32) -> Straight {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    Straight {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    }
}

/// `top` over `bottom`, straight-alpha source-over — the siblings' composite
/// (`native_theme::Color::composite_over`; an opaque `top`, or any `top` over a
/// transparent `bottom`, is `top`, and a transparent `top` is `bottom`, as given).
fn over(top: Straight, bottom: Straight) -> Straight {
    if top.a >= 1.0 {
        return top;
    }
    if top.a <= 0.0 {
        return bottom;
    }
    if bottom.a <= 0.0 {
        return top;
    }
    let native_theme::Color { r, g, b, a } = native_theme::Color::new(top.r, top.g, top.b, top.a)
        .composite_over(native_theme::Color::new(
            bottom.r, bottom.g, bottom.b, bottom.a,
        ));
    Straight { r, g, b, a }
}

/// WCAG 2.1 relative luminance and contrast ratio, as the iced connector's test-only
/// `contrast_ratio` computes them (`connectors/native-theme-iced/src/extended.rs:52-58`).
fn luminance(c: Straight) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}
fn contrast_ratio(a: Straight, b: Straight) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (lighter, darker) = if la > lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}
/// Contrast of `fg` on `bg`, every layer composited first: `bg` over the `surface` it is
/// painted on, `fg` over the result.
fn pair_ratio(fg: Straight, bg: Straight, surface: Straight) -> f32 {
    let bg = over(bg, surface);
    contrast_ratio(over(fg, bg), bg)
}

/// The rounding floor of a pair whose fill is a translucent layer (§13 T12): the lowest ratio
/// over every fill composite whose red, green and blue each differ from the exact composite by
/// at most one `u8` step — what `composite_over`'s rounding to `u8` (§7.2) can cost, and no more.
fn rounding_floor(fg: Straight, bg: Straight, surface: Straight) -> f32 {
    let exact = over(bg, surface);
    let step = 1.0 / 255.0;
    let nudged = |v: f32, k: f32| (v + k * step).clamp(0.0, 1.0);
    let steps = [-1.0, 0.0, 1.0];
    let mut floor = f32::INFINITY;
    for kr in steps {
        for kg in steps {
            for kb in steps {
                let fill = Straight {
                    r: nudged(exact.r, kr),
                    g: nudged(exact.g, kg),
                    b: nudged(exact.b, kb),
                    a: exact.a,
                };
                floor = floor.min(contrast_ratio(over(fg, fill), fill));
            }
        }
    }
    floor
}

struct Pair {
    what: &'static str,
    /// The egui painting site that combines the two.
    site: &'static str,
    /// The connector's colours: text, fill, and the surface under the fill.
    emitted: fn(&Combination) -> (Color32, Color32, Color32),
    /// The native pair `mapping.toml` names as their sources, on the same surface: the three
    /// homes, each a row of it, read on the 0.8.0 theme (`native_colour`).
    native: [&'static str; 3],
    /// Both colours from one native widget's pair (§13 T12): asserted; else printed.
    asserted: bool,
    /// `[("preset/mode", "why")]`: a combination on which the pair may fall below the native
    /// ratio by the `u8` rounding of `composite_over` or of `Color32`'s premultiplied channels
    /// alone; it is held to its `rounding_floor`.
    exceptions: &'static [(&'static str, &'static str)],
}

fn base(c: &Combination) -> &Style {
    &c.atlas.scheme(c.scheme).base
}

/// The colour `home` has on `c`'s theme, as Widget Info reads it (showcase-support's
/// `home_value`, a state's colour stated at rest being the rest colour), straight, through
/// `Color::to_srgb8` as egui receives it, a layered fill's the one colour it has for a toolkit of
/// one (`Paint::fallback_color`, 0.8.0 spec §10, rule 2); an error where `mapping.toml` has no row
/// of the home or the home holds no colour.
fn native_colour(
    raw: &toml::Table,
    c: &Combination,
    json: &serde_json::Value,
    home: &str,
) -> Result<Straight, String> {
    if raw.get(home).and_then(toml::Value::as_table).is_none() {
        return Err(format!("`{home}` has no row"));
    }
    let value =
        native_theme_showcase_support::values::home_value(home, &c.resolved, json, &|_, font| {
            font.family.clone()
        })?;
    let layered = || {
        serde_json::from_str::<native_theme::Paint>(&value.text)
            .ok()
            .and_then(|paint| paint.fallback_color())
    };
    let colour = value
        .colour
        .or_else(layered)
        .ok_or_else(|| format!("`{home}` holds no colour: {}", value.text))?;
    let [r, g, b, a] = colour.to_srgb8();
    Ok(Straight {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    })
}

const PAIRS: &[Pair] = &[
    Pair {
        what: "TextEdit text on its background",
        site: "egui/src/widgets/text_edit/builder.rs:481-483, :739; egui/src/style.rs:1152-1153",
        emitted: |c| {
            let s = c.cell(Role::Input, RoleVariant::Normal);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.text_edit_bg_color(),
                s.visuals.panel_fill,
            )
        },
        native: [
            "input.text(NONE).color",
            "input.field(NONE).fill",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[(
            "adwaita/light",
            "the entry's fill is a translucent layer of the window text (libadwaita's \
             $button_color, the 0.8.0 adwaita preset), composited over the window to u8",
        )],
    },
    Pair {
        what: "Strong text on the panel",
        site: "egui/src/style.rs:1147-1149; egui/src/widget_text.rs:485",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.strong_text_color(),
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.window.foreground",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[],
    },
    Pair {
        what: "Button text on its resting fill",
        site: "egui/src/widget_style.rs:133-136, :159",
        emitted: |c| {
            let s = c.cell(Role::Button, RoleVariant::Normal);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.widgets.inactive.weak_bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "button.label(NONE).color",
            "button.body(NONE).fill",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[(
            "adwaita/light",
            "the push button's resting fill is a translucent layer of the window text \
             (libadwaita's table, the 0.8.0 adwaita preset), composited over the window to u8",
        )],
    },
    Pair {
        // a state's fill is whole: it replaces the resting one (0.8.0 spec §6, step 2)
        what: "Button text on its hovered fill",
        site: "egui/src/widget_style.rs:133-136, :159; §6.1",
        emitted: |c| {
            let s = c.cell(Role::Button, RoleVariant::Normal);
            (
                s.visuals.widgets.hovered.fg_stroke.color,
                s.visuals.widgets.hovered.weak_bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "button.label(HOVER).color",
            "button.body(HOVER).fill",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[],
    },
    Pair {
        what: "Label on a panel",
        site: "egui/src/widgets/label.rs:296-299; egui/src/style.rs:1136-1139; egui/src/containers/frame.rs:188",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.text_color(),
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.window.foreground",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[],
    },
    Pair {
        what: "Selected text on the selection fill",
        site: "egui/src/text_selection/visuals.rs:39-40",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.selection.stroke.color,
                s.visuals.selection.bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.selection.foreground",
            "colors.selection.background",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[(
            "adwaita/light",
            "the selection's fill is the accent at a quarter of its alpha, which egui holds \
             premultiplied in u8",
        )],
    },
    Pair {
        what: "The checkbox mark on the checked box",
        site: "egui/src/widget_style.rs:182, :188; egui/src/widgets/checkbox.rs:157",
        emitted: |c| {
            let s = c.cell(Role::Checkbox, RoleVariant::Selected);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.widgets.inactive.bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "checkbox.checkmark(CHECKED).color",
            "checkbox.indicator(CHECKED).fill",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[],
    },
    Pair {
        what: "The radio's dot on the checked circle",
        site: "egui 0.38.0 src/widgets/radio_button.rs",
        emitted: |c| {
            let s = c.cell(Role::Radio, RoleVariant::Selected);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.widgets.inactive.bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "radio.dot(CHECKED).fill",
            "radio.indicator(CHECKED).fill",
            "colors.window.background",
        ],
        asserted: true,
        exceptions: &[],
    },
    Pair {
        what: "Hyperlink on a panel",
        site: "egui/src/widgets/hyperlink.rs:47; egui/src/containers/frame.rs:188",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.hyperlink_color,
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.link",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "Warning text on a panel (C19: printed, never enforced)",
        site: "egui/src/style.rs:1056; egui/src/containers/frame.rs:188",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.warn_fg_color,
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.warning.fill",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "Error text on a panel (C19: printed, never enforced)",
        site: "egui/src/style.rs:1059; egui/src/containers/frame.rs:188",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.error_fg_color,
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.error.fill",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "An unscoped popup's or tooltip's label on the popup fill",
        site: "egui/src/containers/frame.rs:210, :219; egui/src/style.rs:1136-1139",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.text_color(),
                s.visuals.window_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.window.foreground",
            "menu.panel(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "An unscoped menu item's text on the menu fill (the item rests transparent)",
        site: "egui/src/containers/menu.rs:27; egui/src/widget_style.rs:133-136; egui/src/containers/frame.rs:210",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.window_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "button.label(NONE).color",
            "menu.panel(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "A scoped menu item's text on the menu fill",
        site: "egui/src/containers/menu.rs:27; egui/src/widget_style.rs:133-136",
        emitted: |c| {
            let s = c.cell(Role::Menu, RoleVariant::Normal);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.window_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "menu.item_label(NONE).color",
            "menu.panel(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The progress bar's label on its fill",
        site: "egui/src/widgets/progress_bar.rs:159, :197-199",
        emitted: |c| {
            let s = c.cell(Role::ProgressBar, RoleVariant::Normal);
            (
                s.visuals.selection.stroke.color,
                s.visuals.selection.bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.selection.foreground",
            "progress_bar.fill(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The progress bar's label on its track",
        site: "egui/src/widgets/progress_bar.rs:140, :197-199",
        emitted: |c| {
            let s = c.cell(Role::ProgressBar, RoleVariant::Normal);
            (
                s.visuals.selection.stroke.color,
                s.visuals.extreme_bg_color,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.selection.foreground",
            "progress_bar.track(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The window title, uncoloured, on the title-bar frame",
        site: "egui/src/style.rs:1136-1139; the Surface::WindowTitleBar frame (§5.2)",
        emitted: |c| {
            let s = base(c);
            (
                s.visuals.text_color(),
                c.atlas.scheme(c.scheme).frame(Surface::WindowTitleBar).fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.window.foreground",
            "window.title_bar(normal).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The checkbox label on the panel (B4)",
        site: "egui/src/widget_style.rs:133-136; egui/src/containers/frame.rs:188",
        emitted: |c| {
            let s = c.cell(Role::Checkbox, RoleVariant::Normal);
            (
                s.visuals.text_color(),
                s.visuals.panel_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "checkbox.label(NONE).color",
            "colors.window.background",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "A pressed list cell's text on its pressed fill",
        site: "egui/src/style.rs:1147-1149; egui/src/widget_style.rs:159",
        emitted: |c| {
            let s = c.cell(Role::List, RoleVariant::Normal);
            (
                s.visuals.strong_text_color(),
                s.visuals.widgets.active.weak_bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "list.header_label(NONE).color",
            "list.highlight(HOVER).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The switch substitute's label, checked, on the checked track",
        site: "egui/src/widget_style.rs:150-154",
        emitted: |c| {
            let s = c.cell(Role::Switch, RoleVariant::Normal);
            (
                s.visuals.selection.stroke.color,
                s.visuals.selection.bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.selection.foreground",
            "switch.track(CHECKED).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
    Pair {
        what: "The switch substitute's label, unchecked, on the unchecked track",
        site: "egui/src/widget_style.rs:133-136, :159",
        emitted: |c| {
            let s = c.cell(Role::Switch, RoleVariant::Normal);
            (
                s.visuals.widgets.inactive.fg_stroke.color,
                s.visuals.widgets.inactive.weak_bg_fill,
                s.visuals.panel_fill,
            )
        },
        native: [
            "colors.window.foreground",
            "switch.track(NONE).fill",
            "colors.window.background",
        ],
        asserted: false,
        exceptions: &[],
    },
];

const AA: f32 = 4.5;

/// T12 (C8), on the 0.8.0 path (`combinations`, each native colour read at its home,
/// `native_colour`; a home that holds no colour fails an asserted pair and is printed
/// for another): no assembled pair reads worse than the platform's own — asserted where the
/// connector chose both colours, printed where egui pairs a text colour with a fill from
/// another source; every pair below AA is printed, never asserted (rationale: the platform's own
/// data, `docs/archive/todo_v0.5.9_theme-contracts-rationale.md:526`).
#[test]
fn t12_no_pair_contrasts_worse_than_the_platforms_own() -> Result<(), Box<dyn std::error::Error>> {
    let raw = crate::mapping_doc::manifest();
    let combinations = combinations()?;
    let mut failures = Vec::new();
    let mut stale = Vec::new();
    let mut report = Vec::new();
    let mut below_aa = Vec::new();
    for c in &combinations {
        let label = c.label();
        let json = native_theme_showcase_support::values::theme_json(&c.resolved)?;
        for pair in PAIRS {
            let (fg, bg, surface) = (pair.emitted)(c);
            let emitted = pair_ratio(straight(fg), straight(bg), straight(surface));
            let [nfg, nbg, nsurface] =
                match pair.native.map(|home| native_colour(&raw, c, &json, home)) {
                    [Ok(fg), Ok(bg), Ok(surface)] => [fg, bg, surface],
                    unread => {
                        let why: Vec<String> = unread.into_iter().filter_map(Result::err).collect();
                        let line = format!("{label}: {}: {}", pair.what, why.join("; "));
                        if pair.asserted {
                            failures.push(line);
                        } else {
                            report.push(line);
                        }
                        continue;
                    }
                };
            let native = pair_ratio(nfg, nbg, nsurface);
            let line = format!(
                "{label}: {} — emitted {emitted:.3}, native {native:.3} ({})",
                pair.what, pair.site
            );
            if emitted < AA {
                below_aa.push(line.clone());
            }
            if !pair.asserted {
                report.push(line);
                continue;
            }
            match pair.exceptions.iter().find(|(key, _)| *key == label) {
                Some((_, why)) => {
                    let floor = rounding_floor(nfg, nbg, nsurface);
                    let line = format!("{line}, rounding floor {floor:.3}: excepted ({why})");
                    if emitted >= native {
                        stale.push(format!("{line} yet no longer degrades"));
                    } else if emitted < floor {
                        failures.push(line);
                    } else {
                        report.push(line);
                    }
                }
                None => {
                    if emitted < native {
                        failures.push(line);
                    }
                }
            }
        }
    }
    println!("printed pairs ({}):\n{}", report.len(), report.join("\n"));
    println!(
        "pairs below AA {AA} ({}):\n{}",
        below_aa.len(),
        below_aa.join("\n")
    );
    assert!(
        failures.is_empty(),
        "{} pair(s) read worse than the platform's own:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        stale.is_empty(),
        "{} stale exception(s):\n{}",
        stale.len(),
        stale.join("\n")
    );
    Ok(())
}
