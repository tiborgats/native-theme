//! §6.1: the five `WidgetVisuals` entries from one widget's leaves.

use egui::style::{WidgetVisuals, Widgets};

use native_theme::theme::ResolvedWidgetBorder;

use super::base::{Read, radius, stroke};
use super::line::{Line, LineAlign};
use super::note_transparent_fill;
use crate::Note;
use crate::convert::{Rgba, composite_over, to_color32};

/// Which field a widget paints its fill from (§5.3 B1): `weak_bg_fill` for a `Button` and
/// everything built from one, `bg_fill` for a checkbox box, a slider rail, a scrollbar thumb.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FillField {
    Weak,
    Bg,
}

/// How a stated hover or pressed colour reaches its entry (§6.1): a state layer composited
/// over the idle fill (C17), or a row highlight, a thumb colour and a 0.8.0 theme's state fill
/// written as given.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Layer {
    Composite,
    AsGiven,
}

impl Layer {
    /// How a control's hovered and pressed fills reach their entries: on the 0.7.2 model, layers
    /// composited over the idle fill (C17); on the 0.8.0 model (`rule_0`), each state's whole
    /// fill, written as given (spec §9, step 2).
    pub(crate) fn of_states(rule_0: bool) -> Self {
        if rule_0 {
            Self::AsGiven
        } else {
            Self::Composite
        }
    }

    /// `color` as its entry takes it: composited over `idle` where it is a layer over it.
    pub(crate) fn paint(self, color: Rgba, idle: Option<Rgba>) -> egui::Color32 {
        match (self, idle) {
            (Self::Composite, Some(idle)) => composite_over(color, idle),
            _ => to_color32(color),
        }
    }
}

/// What `open` copies: `inactive` for every role but `Menu`, whose open item stays
/// highlighted as on hover (`egui/src/containers/menu.rs:382-384`).
#[derive(Clone, Copy, Debug)]
pub(crate) enum OpenFrom {
    Inactive,
    Hovered,
}

/// The entries a role's border reaches (§6.1, *Which entries a role writes*).
#[derive(Clone, Copy, Debug)]
pub(crate) enum BorderEntries {
    /// `inactive`, `hovered`, `active`, `open`: the base style, `Role::Menu`'s items.
    Interactive,
    /// All five: the `{5}` rows.
    All,
}

/// A fill and the model's hover and pressed leaves for it. Each colour carries its leaf
/// path for the notes. `idle: None` leaves the resting entry as it stands — `menu_style`'s
/// transparent item — and copies from it.
pub(crate) struct FillSource {
    pub field: FillField,
    pub idle: Option<(Rgba, &'static str)>,
    /// `None`: the model has no hover leaf for this field, so `hovered` copies `inactive`.
    pub hover: Option<(Rgba, &'static str)>,
    /// `None`: no pressed leaf, so `active` copies `hovered`.
    pub active: Option<(Rgba, &'static str)>,
    pub layer: Layer,
}

/// A text colour: into `inactive` (and `noninteractive` where the role's labels take it),
/// the hover and pressed colours or else what [`Unstated`] gives. `idle: None` leaves the
/// resting entries' colour as it stands.
pub(crate) struct TextSource {
    pub idle: Option<Rgba>,
    pub hover: Option<Rgba>,
    pub active: Option<Rgba>,
    pub in_noninteractive: bool,
}

/// A border's values: its colour as stated — the final line colour, into which the model has
/// already folded the border opacity —, its width and its corner radius, each `None` where
/// the theme states none, which leaves each entry's own (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edge {
    pub color: Option<Rgba>,
    pub width: Option<f32>,
    pub radius: Option<f32>,
}

impl Edge {
    /// A 0.7.2 border, whose values are always set.
    pub(crate) fn old(border: &ResolvedWidgetBorder) -> Self {
        Self {
            color: Some(border.color),
            width: Some(border.line_width),
            radius: Some(border.corner_radius),
        }
    }
}

/// A border into `entries`. `paths` are the corner-radius and line-width leaves. `align` is
/// where the stroke lies: each entry is handed the colour composited over the fill that entry
/// paints ([`Line::over`]), the 0.7.2 model's `Outside` stroke as given.
pub(crate) struct BorderSource {
    pub border: Edge,
    pub paths: [&'static str; 2],
    pub entries: BorderEntries,
    pub align: LineAlign,
}

pub(crate) struct StateSource {
    pub fill: Option<FillSource>,
    pub text: Option<TextSource>,
    pub border: Option<BorderSource>,
    pub open: OpenFrom,
}

/// What a hover or pressed value a source leaves `None` takes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Unstated<'a> {
    /// The 0.7.2 model's (§6.1): a hover the model has no leaf for copies the resting value, a
    /// press the hovered one.
    Copy,
    /// Spec §10, rule 0: per property, egui's own value for the state where egui's own
    /// entries for the scheme (these) change the property between rest and that state, else
    /// the value at rest.
    Egui(&'a Widgets),
}

impl Unstated<'_> {
    /// The hovered value of a property `own` reads from an entry, the theme stating none.
    pub(crate) fn hovered<T: PartialEq>(self, rest: T, own: impl Fn(&WidgetVisuals) -> T) -> T {
        match self {
            Self::Copy => rest,
            Self::Egui(stock) => changed(stock, &stock.hovered, rest, own),
        }
    }

    /// The pressed value of a property `own` reads from an entry, the theme stating none;
    /// `hovered` is the hovered value the entries hold.
    pub(crate) fn active<T: PartialEq>(
        self,
        rest: T,
        hovered: T,
        own: impl Fn(&WidgetVisuals) -> T,
    ) -> T {
        match self {
            Self::Copy => hovered,
            Self::Egui(stock) => changed(stock, &stock.active, rest, own),
        }
    }
}

/// `entry`'s own value of a property where it differs from egui's resting one, else `rest`.
fn changed<T: PartialEq>(
    stock: &Widgets,
    entry: &WidgetVisuals,
    rest: T,
    own: impl Fn(&WidgetVisuals) -> T,
) -> T {
    let v = own(entry);
    if v == own(&stock.inactive) { rest } else { v }
}

fn fill_of(entry: &WidgetVisuals, field: FillField) -> egui::Color32 {
    match field {
        FillField::Weak => entry.weak_bg_fill,
        FillField::Bg => entry.bg_fill,
    }
}

fn set_fill(entry: &mut WidgetVisuals, field: FillField, color: egui::Color32) {
    match field {
        FillField::Weak => entry.weak_bg_fill = color,
        FillField::Bg => entry.bg_fill = color,
    }
}

/// §6.4: only a `bg_fill` carries egui's "never transparent" invariant; `weak_bg_fill` may be
/// transparent (`egui/src/style.rs:1292-1300`).
fn note_transparent(
    field: FillField,
    written: egui::Color32,
    path: &'static str,
    notes: &mut Vec<Note>,
) {
    if matches!(field, FillField::Bg) {
        note_transparent_fill(written, path, notes);
    }
}

/// Apply §6.1's policy for one widget to `widgets`: each `Some` of `src` writes the entries
/// its kind names and nothing else, so a field the role states no value for keeps what the
/// entry holds. `expansion` is never written. A hover or press the source leaves `None`
/// takes what `unstated` gives.
pub(crate) fn write_states_with(
    widgets: &mut Widgets,
    src: &StateSource,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    if let Some(f) = &src.fill {
        let idle = match f.idle {
            Some((c, path)) => {
                let written = to_color32(c);
                note_transparent(f.field, written, path, notes);
                set_fill(&mut widgets.inactive, f.field, written);
                written
            }
            None => fill_of(&widgets.inactive, f.field),
        };
        let over = |layer: Rgba| f.layer.paint(layer, f.idle.map(|(c, _)| c));
        let own = |e: &WidgetVisuals| fill_of(e, f.field);
        let hovered = match f.hover {
            Some((c, path)) => {
                let written = over(c);
                note_transparent(f.field, written, path, notes);
                written
            }
            None => unstated.hovered(idle, own),
        };
        let active = match f.active {
            Some((c, path)) => {
                let written = over(c);
                note_transparent(f.field, written, path, notes);
                written
            }
            None => unstated.active(idle, hovered, own),
        };
        set_fill(&mut widgets.hovered, f.field, hovered);
        set_fill(&mut widgets.active, f.field, active);
        // `open` copies what the role writes into `inactive` (§6.1): with no resting fill of
        // its own the role writes none, and `open` keeps what it holds
        match (src.open, f.idle) {
            (OpenFrom::Inactive, Some(_)) => set_fill(&mut widgets.open, f.field, idle),
            (OpenFrom::Inactive, None) => {}
            (OpenFrom::Hovered, _) => set_fill(&mut widgets.open, f.field, hovered),
        }
    }

    if let Some(t) = &src.text {
        let idle = t.idle.map_or(widgets.inactive.fg_stroke.color, to_color32);
        let own = |e: &WidgetVisuals| e.fg_stroke.color;
        let hovered = t
            .hover
            .map_or_else(|| unstated.hovered(idle, own), to_color32);
        let active = t
            .active
            .map_or_else(|| unstated.active(idle, hovered, own), to_color32);
        if t.in_noninteractive && t.idle.is_some() {
            widgets.noninteractive.fg_stroke.color = idle;
        }
        widgets.inactive.fg_stroke.color = idle;
        widgets.hovered.fg_stroke.color = hovered;
        widgets.active.fg_stroke.color = active;
        widgets.open.fg_stroke.color = match src.open {
            OpenFrom::Inactive => idle,
            OpenFrom::Hovered => hovered,
        };
    }

    if let Some(b) = &src.border {
        let [radius_path, width_path] = b.paths;
        let line = b.border.color.map(|c| Line {
            color: to_color32(c),
            align: b.align,
        });
        let painted = src.fill.as_ref().map(|f| f.field);
        // one width and one radius per kind of entry, each over its resting entry's own:
        // egui's stock entries differ (`egui/src/style.rs:1693-1720`), and a hover that
        // fell back to its own would show egui's look, not the platform's (§6.1)
        let over = |own: &WidgetVisuals, notes: &mut Vec<Note>| {
            (
                b.border.width.map(|w| {
                    stroke(width_path, own.bg_stroke, own.bg_stroke.color, w, notes).width
                }),
                b.border
                    .radius
                    .map(|r| radius(radius_path, own.corner_radius, r, notes)),
            )
        };
        let write = |entry: &mut WidgetVisuals, (width, corner_radius): (Option<f32>, _)| {
            if let Some(width) = width {
                entry.bg_stroke.width = width;
            }
            if let Some(line) = line {
                entry.bg_stroke.color = line.over(painted.map(|f| fill_of(entry, f)));
            }
            if let Some(corner_radius) = corner_radius {
                entry.corner_radius = corner_radius;
            }
        };
        if matches!(b.entries, BorderEntries::All) {
            let written = over(&widgets.noninteractive, notes);
            write(&mut widgets.noninteractive, written);
        }
        let written = over(&widgets.inactive, notes);
        for entry in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            write(entry, written);
        }
    }
}

/// A hovered or pressed border the theme states for its state: its colour and its width, each
/// `None` where it states none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StateLine {
    pub color: Option<Rgba>,
    pub width: Read<f32>,
}

impl StateLine {
    /// A stated colour alone, the width left to the entry: the 0.7.2 model's state borders.
    pub(crate) fn colour(color: Option<Rgba>) -> Option<Self> {
        color.map(|c| Self {
            color: Some(c),
            width: None,
        })
    }
}

/// The hovered and the pressed entry's border, over what [`write_states_with`] wrote there,
/// each property apart: a stated colour composited over the fill its entry paints (`painted`,
/// [`Line::over`]) and a stated width laid over the entry's; an unstated one what `unstated`
/// gives.
pub(crate) fn state_borders(
    widgets: &mut Widgets,
    [hover, active]: [Option<StateLine>; 2],
    align: LineAlign,
    painted: Option<FillField>,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    let line = |c: Rgba, entry: &WidgetVisuals| {
        Line {
            color: to_color32(c),
            align,
        }
        .over(painted.map(|f| fill_of(entry, f)))
    };
    let (hover, active) = (hover.unwrap_or_default(), active.unwrap_or_default());
    let own = |e: &WidgetVisuals| e.bg_stroke.color;
    let hovered = match hover.color {
        Some(c) => line(c, &widgets.hovered),
        None => unstated.hovered(widgets.hovered.bg_stroke.color, own),
    };
    let active_color = match active.color {
        Some(c) => line(c, &widgets.active),
        None => unstated.active(widgets.active.bg_stroke.color, hovered, own),
    };
    let own_width = |e: &WidgetVisuals| e.bg_stroke.width;
    let mut width = |state: Read<f32>, entry: &WidgetVisuals| {
        state.map(|(w, path)| stroke(path, entry.bg_stroke, entry.bg_stroke.color, w, notes).width)
    };
    let hovered_width = width(hover.width, &widgets.hovered)
        .unwrap_or_else(|| unstated.hovered(widgets.hovered.bg_stroke.width, own_width));
    let active_width = width(active.width, &widgets.active).unwrap_or_else(|| {
        unstated.active(widgets.active.bg_stroke.width, hovered_width, own_width)
    });
    widgets.hovered.bg_stroke = egui::Stroke::new(hovered_width, hovered);
    widgets.active.bg_stroke = egui::Stroke::new(active_width, active_color);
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
    use native_theme::next::{Preset, ResolvedTheme, Theme, ThemeContext, WidgetState};

    use super::*;
    use crate::Note;
    use crate::convert::{Rgba, clamp_length, to_color32, to_corner_radius};
    use crate::next::build::base_source;
    use crate::next::{
        fill_of, radius_of, state_fill_of, state_text_color_of, stroke_color_of, stroke_color_over,
        stroke_width_of, text_color_of,
    };
    use crate::style::base::{BaseSource, base_style_from};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn resolved(preset: Preset, scheme: egui::Theme) -> ResolvedTheme {
        Theme::preset(preset).resolve(&match scheme {
            egui::Theme::Light => ThemeContext::light(),
            egui::Theme::Dark => ThemeContext::dark(),
        })
    }

    fn source(r: &ResolvedTheme) -> BaseSource {
        base_source(r, &mut Vec::new())
    }

    /// The base style of `src` on the 0.8.0 path (rule 0), with its notes.
    fn base_of(scheme: egui::Theme, src: &BaseSource) -> (egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let s = base_style_from(scheme, None, src, true, &mut notes);
        (s, notes)
    }

    fn base(scheme: egui::Theme, r: &ResolvedTheme) -> (egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let src = base_source(r, &mut notes);
        let s = base_style_from(scheme, None, &src, true, &mut notes);
        (s, notes)
    }

    /// What rule 0 gives an entry the theme states nothing for: egui's own where its entry
    /// differs from its resting one, else `rest`.
    fn by_rule_0<T: PartialEq + Copy>(own: T, own_rest: T, rest: T) -> T {
        if own == own_rest { rest } else { own }
    }

    /// The 0.8.0 model states each state's whole fill (spec §9, step 2): a stated hovered
    /// fill is written as given, never composited over the resting one — adwaita's is
    /// translucent, so a composite would differ from it.
    #[test]
    fn a_stated_hovered_fill_is_written_as_given() -> TestResult {
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let hover = state_fill_of(
            &r.button.body(WidgetState::HOVER),
            "button.body(HOVER).fill",
        )?
        .ok_or("adwaita states its hovered button fill")?;
        assert!(hover.a() < 255, "adwaita's hovered fill is translucent");
        let (s, _) = base(egui::Theme::Light, &r);
        assert_eq!(s.visuals.widgets.hovered.weak_bg_fill, hover);
        Ok(())
    }

    /// Spec §10, rule 0: a pressed fill the theme states nothing for takes egui's own treatment.
    #[test]
    fn a_missing_pressed_fill_takes_egui_s_own_treatment() {
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let mut src = source(&r);
        src.button.fill[2] = None;
        let (s, _) = base_of(egui::Theme::Light, &src);
        let w = &s.visuals.widgets;
        let own = egui::Theme::Light.default_style().visuals.widgets;
        assert_eq!(
            w.active.weak_bg_fill,
            by_rule_0(
                own.active.weak_bg_fill,
                own.inactive.weak_bg_fill,
                w.inactive.weak_bg_fill
            )
        );
    }

    /// §6.1: a border the widget states no hover or pressed value for is `inactive`'s in every
    /// entry — egui's stock radius 3 (`egui/src/style.rs:1703-1704`) never appears; the text
    /// stroke's width, which the theme never states, is egui's own where egui's entries change
    /// it (rule 0). The button's hover and focus border, where stated, colour `hovered` and
    /// `active` (`base_style_from`).
    #[test]
    fn hover_and_active_keep_the_resting_stroke_and_radius() -> TestResult {
        for (preset, scheme) in [
            (Preset::Adwaita, egui::Theme::Light),
            (Preset::KdeBreeze, egui::Theme::Dark),
        ] {
            let r = resolved(preset, scheme);
            let src = source(&r);
            let (s, _) = base(scheme, &r);
            let w = &s.visuals.widgets;
            let own = scheme.default_style().visuals.widgets;
            let [hovered_line, active_line] = &src.button.state_border;
            for (e, line) in [
                (&w.hovered, hovered_line.as_ref()),
                (&w.active, active_line.as_ref()),
                (&w.open, None),
            ] {
                if line.is_none_or(|l| l.width.is_none()) {
                    assert_eq!(e.bg_stroke.width, w.inactive.bg_stroke.width, "{preset:?}");
                }
                assert_eq!(e.corner_radius, w.inactive.corner_radius, "{preset:?}");
            }
            let width = w.inactive.fg_stroke.width;
            assert_eq!(
                w.hovered.fg_stroke.width,
                by_rule_0(
                    own.hovered.fg_stroke.width,
                    own.inactive.fg_stroke.width,
                    width
                )
            );
            assert_eq!(
                w.active.fg_stroke.width,
                by_rule_0(
                    own.active.fg_stroke.width,
                    own.inactive.fg_stroke.width,
                    width
                )
            );
            assert_eq!(w.open.fg_stroke.width, width);
            assert_eq!(
                w.open.bg_stroke.color, w.inactive.bg_stroke.color,
                "{preset:?}"
            );
            let rest = r.button.body(WidgetState::NONE);
            let fill = fill_of(&rest, "button.body(NONE).fill")?;
            let color = stroke_color_of(&rest).ok_or("the button states its stroke")?;
            assert_eq!(
                w.inactive.bg_stroke.color,
                stroke_color_over(&rest, color, fill),
                "{preset:?}"
            );
            assert_eq!(
                Some(w.inactive.bg_stroke.width),
                stroke_width_of(&rest).map(clamp_length),
                "{preset:?}"
            );
            let corners = radius_of(&rest).ok_or("the button states its corners")?;
            assert_eq!(
                w.inactive.corner_radius,
                to_corner_radius(own.inactive.corner_radius, corners),
                "{preset:?}"
            );
        }
        Ok(())
    }

    /// §6.1 with a non-finite border: the fallback is `inactive`'s own stroke width and radius,
    /// taken once for every interactive entry, so egui's stock hovered radius `3` and its
    /// `0` / `1` stroke widths (`egui/src/style.rs:1693-1720`, `:1737-1765`) never reappear.
    #[test]
    fn a_non_finite_border_falls_back_to_one_value_in_every_interactive_entry() {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let r = resolved(Preset::Adwaita, egui::Theme::Light);
            let mut src = source(&r);
            src.button.border.radius = Some(f32::NAN);
            src.button.border.width = Some(f32::INFINITY);
            src.button.state_border = [None, None];
            let border = src.button.border;
            let (s, _) = base_of(scheme, &src);
            let w = &s.visuals.widgets;
            let stock = scheme.default_style().visuals.widgets;
            let rest = w.inactive.bg_stroke;
            // a hovered or pressed border the theme states nothing for is egui's own (rule 0)
            for (e, stock_e) in [(&w.hovered, &stock.hovered), (&w.active, &stock.active)] {
                let stock_rest = stock.inactive.bg_stroke;
                assert_eq!(
                    e.bg_stroke,
                    egui::Stroke::new(
                        by_rule_0(stock_e.bg_stroke.width, stock_rest.width, rest.width),
                        by_rule_0(stock_e.bg_stroke.color, stock_rest.color, rest.color)
                    ),
                    "{scheme:?}"
                );
            }
            assert_eq!(w.open.bg_stroke, rest, "{scheme:?}");
            for e in [&w.hovered, &w.active, &w.open] {
                assert_eq!(e.corner_radius, w.inactive.corner_radius, "{scheme:?}");
            }

            let mut widgets = scheme.default_style().visuals.widgets;
            let own = widgets.clone();
            let mut notes = Vec::new();
            write_states_with(
                &mut widgets,
                &StateSource {
                    fill: None,
                    text: None,
                    border: Some(BorderSource {
                        border,
                        paths: ["test.corner_radius", "test.line_width"],
                        entries: BorderEntries::All,
                        align: LineAlign::Outside,
                    }),
                    open: OpenFrom::Inactive,
                },
                Unstated::Egui(&own),
                &mut notes,
            );
            for e in [&widgets.hovered, &widgets.active, &widgets.open] {
                assert_eq!(e.bg_stroke, widgets.inactive.bg_stroke, "{scheme:?}");
                assert_eq!(
                    e.corner_radius, widgets.inactive.corner_radius,
                    "{scheme:?}"
                );
            }
            assert_eq!(
                widgets.inactive.corner_radius, own.inactive.corner_radius,
                "{scheme:?}"
            );
            assert_eq!(
                widgets.inactive.bg_stroke.width, own.inactive.bg_stroke.width,
                "{scheme:?}"
            );
            assert_eq!(
                widgets.noninteractive.corner_radius, own.noninteractive.corner_radius,
                "{scheme:?}"
            );
            assert_eq!(
                widgets.noninteractive.bg_stroke.width, own.noninteractive.bg_stroke.width,
                "{scheme:?}"
            );
            assert_eq!(
                notes,
                vec![
                    Note::ValueSanitised {
                        path: "test.line_width"
                    },
                    Note::ValueSanitised {
                        path: "test.corner_radius"
                    },
                ],
                "{scheme:?}"
            );
        }
    }

    /// §6.1: `open` is a field-wise copy of `inactive`, but its `weak_bg_fill` is the title
    /// bar's (`egui/src/containers/window.rs:1427`).
    #[test]
    fn open_copies_inactive_except_the_title_bar_fill() -> TestResult {
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let (s, _) = base(egui::Theme::Light, &r);
        let w = &s.visuals.widgets;
        let title_bar = fill_of(
            &r.window
                .title_bar(native_theme::next::WindowState::default()),
            "window.title_bar(normal).fill",
        )?
        .ok_or("adwaita states its title bar's fill")?;
        assert_eq!(w.open.weak_bg_fill, title_bar);
        assert_eq!(w.open.bg_fill, w.inactive.bg_fill);
        assert_eq!(w.open.fg_stroke, w.inactive.fg_stroke);
        assert_eq!(w.open.bg_stroke, w.inactive.bg_stroke);
        assert_eq!(w.open.corner_radius, w.inactive.corner_radius);
        Ok(())
    }

    /// §5.9: `inactive`, `open` and `hovered` `bg_fill` are the scrollbar thumb's, written as
    /// given; `active`'s is D5 (§6.9), the pressed thumb where stated; an unstated hover or
    /// press takes egui's own treatment (rule 0).
    #[test]
    fn the_thumb_colours_fill_bg_fill() -> TestResult {
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let [rest, hover, press] = source(&r).thumb;
        let rest = to_color32(rest.ok_or("adwaita states its thumb")?.0);
        let (s, _) = base(egui::Theme::Light, &r);
        let w = &s.visuals.widgets;
        let own = egui::Theme::Light.default_style().visuals.widgets;
        assert_eq!(w.inactive.bg_fill, rest);
        assert_eq!(w.open.bg_fill, rest);
        assert_eq!(
            w.hovered.bg_fill,
            hover.map_or(
                by_rule_0(own.hovered.bg_fill, own.inactive.bg_fill, rest),
                |(c, _)| to_color32(c)
            )
        );
        assert_eq!(
            w.active.bg_fill,
            press.map_or(
                by_rule_0(own.active.bg_fill, own.inactive.bg_fill, rest),
                |(c, _)| to_color32(c)
            )
        );
        Ok(())
    }

    /// §6.1's table: `noninteractive` takes the window's foreground, border and fill and the
    /// layout's border width and radius; the interactive entries take the button's label
    /// colours, but `active` the window's, which egui's strong text reads (§5.3).
    #[test]
    fn noninteractive_takes_the_defaults_and_the_interactive_entries_the_button() -> TestResult {
        let r = resolved(Preset::KdeBreeze, egui::Theme::Dark);
        let c = &r.colors.window;
        let own = egui::Theme::Dark.default_style().visuals.widgets;
        let (s, _) = base(egui::Theme::Dark, &r);
        let w = &s.visuals.widgets;
        let text = to_color32_of(c.foreground)?;
        assert_eq!(w.noninteractive.fg_stroke.color, text);
        assert_eq!(w.noninteractive.bg_stroke.color, to_color32_of(c.border)?);
        assert_eq!(
            w.noninteractive.bg_stroke.width,
            clamp_length(r.layout.border_width)
        );
        assert_eq!(
            w.noninteractive.corner_radius,
            to_corner_radius(own.noninteractive.corner_radius, r.layout.corner_radius)
        );
        let window = to_color32_of(c.background)?;
        assert_eq!(w.noninteractive.bg_fill, window);
        assert_eq!(w.noninteractive.weak_bg_fill, window);
        let b = &r.button;
        assert_eq!(
            Some(w.inactive.weak_bg_fill),
            fill_of(&b.body(WidgetState::NONE), "button.body(NONE).fill")?
        );
        let label = text_color_of(&b.label(WidgetState::NONE)).ok_or("kde-breeze's label")?;
        assert_eq!(w.inactive.fg_stroke.color, label);
        assert_eq!(
            w.hovered.fg_stroke.color,
            state_text_color_of(&b.label(WidgetState::HOVER)).unwrap_or(by_rule_0(
                own.hovered.fg_stroke.color,
                own.inactive.fg_stroke.color,
                label
            ))
        );
        assert_eq!(w.active.fg_stroke.color, text);
        assert_eq!(w.open.fg_stroke.color, label);
        for e in [
            &w.noninteractive,
            &w.inactive,
            &w.hovered,
            &w.active,
            &w.open,
        ] {
            assert_eq!(e.expansion, 0.0, "expansion is untouched (§6.1)");
        }
        Ok(())
    }

    /// A colour of the window's the test's preset states.
    fn to_color32_of(c: Option<native_theme::next::Color>) -> Result<egui::Color32, String> {
        c.map(crate::next::to_color32)
            .ok_or_else(|| "kde-breeze states the window's colours".to_owned())
    }

    /// §6.4: a `bg_fill` written with alpha 0 is written as given and reported at its home.
    #[test]
    fn a_transparent_bg_fill_is_written_and_reported() -> TestResult {
        let r = resolved(Preset::Adwaita, egui::Theme::Light);
        let mut src = source(&r);
        let (thumb, home) = src.thumb[0].ok_or("adwaita states its thumb")?;
        src.thumb[0] = Some((Rgba { a: 0, ..thumb }, home));
        let (s, notes) = base_of(egui::Theme::Light, &src);
        assert_eq!(
            s.visuals.widgets.inactive.bg_fill,
            egui::Color32::TRANSPARENT
        );
        assert_eq!(
            notes
                .iter()
                .filter(|n| **n == Note::TransparentFill { path: home })
                .count(),
            1
        );
        Ok(())
    }

    /// §6.4, §7.2: the base style's `noninteractive.bg_fill` is a `bg_fill` like any other, so a
    /// transparent `colors.window.background` is written as given and reported.
    #[test]
    fn a_transparent_panel_colour_in_noninteractive_is_reported() -> TestResult {
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        let window = r
            .colors
            .window
            .background
            .ok_or("adwaita states its window fill")?;
        r.colors.window.background = Some(native_theme::next::Color { a: 0.0, ..window });
        let (s, notes) = base(egui::Theme::Light, &r);
        assert_eq!(
            s.visuals.widgets.noninteractive.bg_fill,
            egui::Color32::TRANSPARENT
        );
        assert!(notes.contains(&Note::TransparentFill {
            path: "colors.window.background"
        }));
        Ok(())
    }

    /// `Role::Menu`'s rule: `open` copies `hovered` (`egui/src/containers/menu.rs:382-384`); a
    /// press the source leaves unstated takes egui's own treatment (rule 0).
    #[test]
    fn open_copies_hovered_when_asked() {
        let own = egui::style::Widgets::dark();
        let mut widgets = egui::style::Widgets::dark();
        let idle = Rgba {
            r: 10,
            g: 20,
            b: 30,
            a: 255,
        };
        let hover = Rgba {
            r: 40,
            g: 50,
            b: 60,
            a: 255,
        };
        let mut notes = Vec::new();
        write_states_with(
            &mut widgets,
            &StateSource {
                fill: Some(FillSource {
                    field: FillField::Weak,
                    idle: Some((idle, "test.idle")),
                    hover: Some((hover, "test.hover")),
                    active: None,
                    layer: Layer::AsGiven,
                }),
                text: None,
                border: None,
                open: OpenFrom::Hovered,
            },
            Unstated::Egui(&own),
            &mut notes,
        );
        assert_eq!(widgets.open.weak_bg_fill, to_color32(hover));
        assert_eq!(
            widgets.active.weak_bg_fill,
            by_rule_0(
                own.active.weak_bg_fill,
                own.inactive.weak_bg_fill,
                to_color32(idle)
            )
        );
        assert_eq!(widgets.inactive.weak_bg_fill, to_color32(idle));
        assert!(notes.is_empty());
    }
}
