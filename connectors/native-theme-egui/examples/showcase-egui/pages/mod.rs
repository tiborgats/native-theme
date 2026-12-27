//! The Basic page, the ten palette pages (spec §10.4) and the Theme Map.

pub(crate) mod basic;
pub(crate) mod buttons;
pub(crate) mod colour;
pub(crate) mod containers;
pub(crate) mod data;
pub(crate) mod icons;
pub(crate) mod inputs;
pub(crate) mod overlays;
pub(crate) mod range;
pub(crate) mod selection;
pub(crate) mod text;
pub(crate) mod theme_map;

use crate::app::{App, Page};
use crate::demo::{self, Registry};
use native_theme_egui::ThemeAtlas;

/// The date the date picker starts from: a datum, evaluated at compile time, so a date
/// `Date::constant` rejected would fail the build, never the run.
const DEMO_DATE: jiff::civil::Date = jiff::civil::Date::constant(2026, 9, 26);

/// What `CodeTheme::from_style` reads from a style: whether it is dark, and the font
/// (`egui_extras/src/syntax_highlighting.rs:237-248`).
pub(crate) type CodeThemeKey = (bool, egui::FontId);

/// What the pages edit; the datum on display, never a theme value. Not `Debug`:
/// egui_extras's `CodeTheme` is not.
pub(crate) struct DemoState {
    pub checked: bool,
    pub indeterminate: bool,
    pub toggle: bool,
    pub switch: bool,
    pub segment: usize,
    pub selectable: usize,
    pub radio: usize,
    pub combo: usize,
    pub fruit: String,
    pub listed_colour: usize,
    pub text: String,
    pub hint: String,
    pub completion: String,
    pub line: String,
    pub multiline: String,
    pub password: String,
    pub code: String,
    pub number: f32,
    pub copies: f64,
    pub ratio: f64,
    pub angle: f32,
    pub date: jiff::civil::Date,
    pub slider: f64,
    pub vertical: f64,
    /// The range slider's two ends.
    pub range_low: f64,
    pub range_high: f64,
    pub progress: f32,
    pub colour: egui::Color32,
    pub hsva: egui::ecolor::Hsva,
    pub srgb: [u8; 3],
    pub rgb: [f32; 3],
    pub srgba_premultiplied: [u8; 4],
    pub srgba_unmultiplied: [u8; 4],
    pub rgba_premultiplied: [f32; 4],
    pub rgba_unmultiplied: [f32; 4],
    /// The code view's theme, with the scheme and `Monospace` font it was made from.
    pub code_theme: Option<(CodeThemeKey, egui_extras::syntax_highlighting::CodeTheme)>,
    pub table_selected: Option<usize>,
    /// The Data page's checkable list: each row's check, and the row selected.
    pub check_rows: ([bool; 3], Option<usize>),
    /// The Data page's lists (`list::List`): the rows each draws selected, one row at a time
    /// and several, as the list last kept them or the application chose them.
    pub lists_selected: (Vec<usize>, Vec<usize>),
    /// The Data page's column-selecting table: the columns it draws selected.
    pub columns_selected: Vec<usize>,
    pub window_open: bool,
    pub modal_open: bool,
    /// Whether the dialog of four roles is open (`overlays::ROLE_DIALOG_BUTTONS`, K66).
    pub role_dialog_open: bool,
    /// The part of the `Scene` in view; `Rect::ZERO` lets the scene fit its contents first.
    pub scene_rect: egui::Rect,
    /// The drag-and-drop demo: the items, and which column each sits in.
    pub dnd_columns: [Vec<&'static str>; 2],
    /// The Theme Map's verdict filter; `None` lists every row.
    pub theme_map_filter: Option<crate::info::Verdict>,
    /// The Basic page's radio button, text fields, text area, drop-down, slider, tab, segment
    /// and list row.
    pub basic_radio: usize,
    /// Whether the Basic page's edit-mode switch, the checked tool button, is on: on at start,
    /// a click switches it.
    pub basic_edit: bool,
    pub basic_hint: String,
    pub basic_text: String,
    pub basic_area: String,
    pub basic_combo: usize,
    pub basic_slider: f64,
    pub basic_tab: usize,
    pub basic_segment: usize,
    /// The Basic page's list row selected, none where a Ctrl+click took the selection away.
    pub basic_list: Option<usize>,
    /// The Basic list's current item, the row the keys act on (kde-more.md K271).
    pub basic_list_current: Option<usize>,
    /// Whether a row of the Basic page's list had the keyboard focus in an active window in the
    /// last pass.
    pub basic_list_focused: bool,
    /// Whether the pointer went down on the Basic list in the last pass.
    pub basic_list_pressed: bool,
    /// When the wait a press on a row of the Basic list started ends, in egui's time: the first
    /// pass at or after it scrolls the current row into view (kde-more.md K303,
    /// K348); a key the list receives or a scroll of the list ends it with no scroll (K362,
    /// K363).
    pub basic_list_wait: Option<f64>,
    /// The presses the Basic list has seen, paired as Qt pairs them (K549 to K553):
    /// a press of the same button less than the theme's double-click interval after the last
    /// and within its double-click distance of it on each axis (kde-breeze's 5 points), the
    /// last no double-click press itself, is one
    /// (K447, K460, K500, K505, K537, K541, K542), as the widgets crate's table and side bar.
    pub basic_list_presses: native_theme_egui_widgets::views::Presses,
    /// Whether the last press on the Basic list was a double click's second, of any button,
    /// whose click chooses nothing and which leaves the current row where it is, a key's place
    /// since the first press too (K504; probe Q13).
    pub basic_list_second: bool,
    /// The Basic list's scroll offset as the last pass left it: a change while the wait runs is
    /// a scroll, which ends it (K362).
    pub basic_list_offset: Option<f32>,
    /// The Basic list's scroll offset where the last move half a device pixel or more left it,
    /// or the wait's press: slower moves add up from it (review T, should 7).
    pub basic_list_moved_from: Option<f32>,
    /// Whether the Basic list was moving as the wait began and has moved, or egui has smoothed
    /// a wheel's notch, in every pass since, no wheel, press or drag of the user's in between:
    /// that scroll ends no wait (review S, question (a)).
    pub basic_list_coasting: bool,
    /// One page of the Basic list as the last pass laid it: its rows wholly in view less one
    /// (kde-more.md K275 (3)).
    pub basic_list_page: usize,
    /// The Basic page's number input, its focused field, and whether that field was given the
    /// keyboard focus yet (once, at the start).
    pub basic_number: f64,
    pub basic_focused: String,
    pub basic_focus_given: bool,
    /// The content panel's width this pass, which the Basic page counts its columns from.
    pub content_width: f32,
    /// The Basic Segmented control's width as egui last laid it out, which the page's column
    /// count holds (M9-166); 0 until it is first drawn.
    pub segmented_width: f32,
    /// The Overlays page menu's checkable item, on at start, and which of its two choices is
    /// chosen.
    pub menu_checked: bool,
    pub menu_choice: usize,
    /// The Containers page side bar's page, the first at start.
    pub sidebar_page: usize,
    /// Whether the Containers page side bar had the keyboard focus in the last pass.
    pub sidebar_focused: bool,
}

impl Default for DemoState {
    fn default() -> Self {
        let colour = demo_colour();
        let rgba = egui::Rgba::from(colour);
        let [r, g, b, a] = colour.to_srgba_unmultiplied();
        let unmultiplied = [rgba.r(), rgba.g(), rgba.b(), rgba.a()];
        Self {
            checked: true,
            indeterminate: false,
            toggle: false,
            switch: true,
            segment: 0,
            selectable: 0,
            radio: 0,
            combo: 0,
            fruit: "Apple".to_owned(),
            listed_colour: 14,
            text: "Single line".to_string(),
            hint: String::new(),
            completion: String::new(),
            line: "Line field".to_owned(),
            multiline: "First line\nSecond line".to_string(),
            password: "secret".to_string(),
            code: "fn main() {\n    println!(\"hello\");\n}".to_string(),
            number: 42.0,
            copies: 1.0,
            ratio: 0.5,
            angle: std::f32::consts::FRAC_PI_4,
            date: DEMO_DATE,
            slider: 40.0,
            vertical: 60.0,
            range_low: 40.0,
            range_high: 60.0,
            progress: 0.4,
            colour,
            hsva: egui::ecolor::Hsva::from(colour),
            srgb: [r, g, b],
            rgb: [rgba.r(), rgba.g(), rgba.b()],
            srgba_premultiplied: colour.to_array(),
            srgba_unmultiplied: [r, g, b, a],
            rgba_premultiplied: rgba.to_array(),
            rgba_unmultiplied: unmultiplied,
            code_theme: None,
            table_selected: Some(1),
            check_rows: ([true, false, false], Some(1)),
            lists_selected: (vec![1], vec![0, 2]),
            columns_selected: Vec::new(),
            window_open: false,
            modal_open: false,
            role_dialog_open: false,
            scene_rect: egui::Rect::ZERO,
            dnd_columns: [vec!["First", "Second"], vec!["Third"]],
            theme_map_filter: None,
            basic_radio: 0,
            basic_edit: true,
            basic_hint: String::new(),
            basic_text: "Text".to_string(),
            basic_area: basic::AREA_TEXT.to_string(),
            basic_combo: 0,
            basic_slider: 40.0,
            basic_tab: 0,
            basic_segment: 1,
            basic_list: Some(1),
            basic_list_current: None,
            basic_list_focused: false,
            basic_list_pressed: false,
            basic_list_wait: None,
            basic_list_presses: native_theme_egui_widgets::views::Presses::default(),
            basic_list_second: false,
            basic_list_offset: None,
            basic_list_moved_from: None,
            basic_list_coasting: false,
            basic_list_page: 0,
            basic_number: basic::NUMBER,
            basic_focused: "Focused".to_string(),
            basic_focus_given: false,
            content_width: 0.0,
            segmented_width: 0.0,
            menu_checked: true,
            menu_choice: 0,
            sidebar_page: 0,
            sidebar_focused: false,
        }
    }
}

/// The colour the Colour page's editors start from: the datum on display, not a style value.
fn demo_colour() -> egui::Color32 {
    egui::Color32::from_rgb(0x3d, 0x8b, 0xd1)
}

/// A heading above a group of items, as the gpui showcase's `demo::heading` and the iced
/// showcase's section titles: the theme's section-heading role, in the text colour
/// (`demo::heading_text`), not `ui.strong`, whose colour is the active-state text colour
/// (`egui/src/style.rs:1147-1149`); a `Label` in the base style, recorded like any other. Every
/// heading but a page's first is `layout.section_gap` below the section before it, where the
/// theme states that gap: the theme's space between sections (parity item 11). A Basic group's
/// heading is the first of its group's own `Ui`, and `basic::show` puts the gap between the
/// groups.
pub(crate) fn caption(reg: &mut Registry, ui: &mut egui::Ui, text: &str) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let section_gap = atlas.as_ref().and_then(|atlas| atlas.layout().section_gap);
    let first = ui.min_rect().height() <= 0.0;
    if let Some(gap) = section_gap.filter(|_| !first) {
        // The layout puts `item_spacing` between the section above and the heading already.
        let space = gap - ui.spacing().item_spacing.y;
        if space > 0.0 {
            ui.add_space(space);
        }
    }
    demo::base(reg, ui, "heading", |ui| {
        let heading = demo::heading_text(ui, text);
        ui.label(heading)
    })
}

/// The least size of a `Button` a page builds: `button.body(NONE).min_size[0]` of the installed
/// 0.8.0 theme `r`, which egui's `Button` never reads from the style, per call (connector spec
/// §5.3, `Button::min_size`), and where the theme states none, egui's own, none
/// (`Button::min_size` starts at `Vec2::ZERO`, egui-0.37.0 `src/widgets/button.rs:67`); and no
/// least height of the page's own: a `Button` raises its height to `interact_size.y`, the
/// button scope's, unless it is small (egui 0.36.2 `src/widgets/button.rs:306-309`).
pub(crate) fn button_min_size(r: Option<&native_theme::ResolvedTheme>) -> egui::Vec2 {
    let [width, _] = r.map_or([None, None], |r| {
        r.button.body(native_theme::WidgetState::NONE).min_size
    });
    egui::vec2(width.unwrap_or_default(), 0.0)
}

/// The least size of a `TextEdit` a page builds: `input.field(NONE).min_size[1]` of the installed
/// 0.8.0 theme `r`, which a `TextEdit` never reads from the style: one row plus its margin tall,
/// at least its per-instance `min_size` (connector spec §5.4), which starts at `Vec2::ZERO`, egui's
/// own where the theme states none (egui-0.37.0 `src/widgets/text_edit/builder.rs:156`); and no
/// least width of the page's own: a `TextEdit` is its `desired_width` wide,
/// `spacing.text_edit_width` unless given one.
pub(crate) fn input_min_size(r: Option<&native_theme::ResolvedTheme>) -> egui::Vec2 {
    let [_, height] = r.map_or([None, None], |r| {
        r.input.field(native_theme::WidgetState::NONE).min_size
    });
    egui::vec2(0.0, height.unwrap_or_default())
}

/// The frame `build` (`native_theme_egui::input_frame`) makes of the installed 0.8.0 theme `r` for the field
/// `id`; `None`, egui's own frame, where the theme states none egui can take
/// (`native_theme_egui::Unmapped`) or no 0.8.0 theme is installed.
pub(crate) fn field_frame(
    ui: &egui::Ui,
    id: egui::Id,
    r: Option<&native_theme::ResolvedTheme>,
    build: fn(
        &egui::Ui,
        egui::Id,
        &native_theme::ResolvedTheme,
    ) -> native_theme_egui::Mapped<egui::Frame>,
) -> Option<egui::Frame> {
    r.and_then(|r| build(ui, id, r).ok())
}

/// [`field_frame`] of `native_theme_egui::text_area_frame`, the multi-line field's, with the notes it returns
/// on values it draws otherwise than stated; no note where it gives no frame.
pub(crate) fn text_area_frame(
    ui: &egui::Ui,
    id: egui::Id,
    r: Option<&native_theme::ResolvedTheme>,
) -> (Option<egui::Frame>, Vec<native_theme_egui::Note>) {
    match r.and_then(|r| native_theme_egui::text_area_frame(ui, id, r).ok()) {
        Some((frame, notes)) => (Some(frame), notes),
        None => (None, Vec::new()),
    }
}

/// The field whose part [`paint_field_edges`] reads: the single-line one (`input.field`) or the
/// multi-line one (`text_area.field`).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Field {
    Input,
    TextArea,
}

/// The line of a field the installed 0.8.0 theme `r` lines on some sides only, which no one
/// `egui::Stroke` holds: `native_theme_egui::input_frame` and `text_area_frame` then stroke no
/// side, and the line of the state `field` is in (`DISABLED` disabled, `FOCUSED` with the focus,
/// `HOVER` under the pointer, else at rest; the theme's answer for that state) is painted here
/// side by side over its rect (`native_theme_egui::paint_edges`; 0.8.3 spec, the egui part,
/// E8). Nothing where `framed` is false, the field in egui's own frame, or where the theme does
/// not line the field at rest on some sides only, by the frames' own test: a line alike on every
/// side, which the frame strokes, or none.
pub(crate) fn paint_field_edges(
    ui: &egui::Ui,
    field: &egui::Response,
    r: Option<&native_theme::ResolvedTheme>,
    (which, framed): (Field, bool),
) {
    use native_theme::WidgetState as S;
    let Some(r) = r.filter(|_| framed) else {
        return;
    };
    let part = |state| match which {
        Field::Input => r.input.field(state),
        Field::TextArea => r.text_area.field(state),
    };
    // the frames' own test (`input_frame`, `text_area_frame`): a line on some sides only, which
    // no one `egui::Stroke` holds, so that the frame strokes no side
    let rest = part(S::NONE);
    let by_side = native_theme_egui::stroke_width_of(&rest).is_none()
        && native_theme_egui::edge_strokes_of(&rest)
            .iter()
            .any(Option::is_some);
    if !by_side {
        return;
    }
    let state = if !field.enabled() {
        S::DISABLED
    } else if field.has_focus() {
        S::FOCUSED
    } else if field.hovered() {
        S::HOVER
    } else {
        S::NONE
    };
    native_theme_egui::paint_edges(ui.painter(), field.rect, &part(state));
}

/// A `TextEdit` in the frame [`field_frame`] gives, or in egui's own where it gives none.
pub(crate) trait Framed {
    fn framed(self, frame: Option<egui::Frame>) -> Self;
}

impl Framed for egui::TextEdit<'_> {
    fn framed(self, frame: Option<egui::Frame>) -> Self {
        match frame {
            Some(frame) => self.frame(frame),
            None => self,
        }
    }
}

/// What the page draws above its `ScrollArea`, which never scrolls: the Containers page's
/// nested panels, which egui does not clip to a scrolled page (`containers::nested_panels`).
/// Whether the page shown draws something fixed above its scrolling part ([`show_fixed`]).
pub(crate) fn has_fixed(app: &App) -> bool {
    app.settings.page == Page::Containers
}

pub(crate) fn show_fixed(app: &mut App, ui: &mut egui::Ui) {
    if app.settings.page == Page::Containers {
        let chosen = app.chosen_icons();
        containers::nested_panels(&mut app.registry, &mut app.demo_state, &chosen, ui);
    }
}

pub(crate) fn show(app: &mut App, ui: &mut egui::Ui) {
    let chosen = app.chosen_icons();
    let preset = app.preset_key().to_string();
    // Disjoint borrows: the registry, the demo state and the atlas are separate fields (§10.4's fourth rule).
    let App {
        registry,
        demo_state,
        icon_cache,
        atlas,
        settings,
        manifest,
        json,
        detect_icon_theme,
        ..
    } = app;
    match settings.page {
        Page::Basic => basic::show(registry, demo_state, atlas, ui, &chosen),
        Page::Buttons => buttons::show(registry, demo_state, atlas, ui, &chosen),
        Page::Selection => selection::show(registry, demo_state, atlas, ui),
        Page::Inputs => inputs::show(registry, demo_state, atlas, ui),
        Page::Range => range::show(registry, demo_state, atlas, ui),
        Page::Text => text::show(registry, demo_state, atlas, ui),
        Page::Colour => colour::show(registry, demo_state, atlas, ui),
        Page::Containers => containers::show(registry, demo_state, atlas, ui),
        Page::Data => data::show(registry, demo_state, atlas, ui),
        Page::Overlays => overlays::show(registry, demo_state, atlas, ui, &chosen),
        Page::Icons => icons::show(
            registry,
            demo_state,
            icon_cache,
            atlas,
            ui,
            &chosen,
            *detect_icon_theme,
        ),
        Page::ThemeMap => {
            theme_map::show(registry, demo_state, atlas, manifest, (json, &preset), ui)
        }
    }
}
