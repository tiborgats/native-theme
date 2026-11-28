//! The eleven `Surface` frames (spec §3.4, §4.4, §5.2, §5.6).
//!
//! Each frame starts from the frame egui builds for that container over the scheme's base
//! style and sets only the fields its surface's rows state; every other field keeps the
//! preset's value, and through it whatever the base style holds (§3.4). A stroke keeps its
//! widget's own colour, the final line colour (the model folds `defaults.border.opacity`
//! into every border colour, and nothing applies it again);
//! the shadow gate keeps egui's geometry (§6.14) unless the theme states the surface's shadow,
//! which is drawn as stated (`base::DropShadow`); a padding side the theme leaves unstated
//! keeps the preset's, and a stated one is rounded to a whole point, saturating
//! (`convert::to_margin`, §7.2).
//!
//! The frames read a [`FrameSource`]: [`FrameSource::old`] fills it from the 0.7.2 model,
//! `next::build::frame_source` from the 0.8.0 model's homes, each value `None` where the theme
//! states none, and the frame then keeps the preset's there (spec §10, rule 0). A stroke that
//! lies over the frame's fill (`Inside`, `Center`) is drawn over that fill (`style::line`).

use native_theme::theme::ResolvedWidgetBorder;

use super::base::{DropShadow, Read, Sides, length, margin_of, radius};
use super::line::{Line, LineAlign};
use crate::convert::{Rgba, i8_from_f32_saturating, to_color32, to_shadow};
use crate::style::{push_note, saturates_i8};
use crate::{LayoutTheme, Note, PanelSide, ResolvedTheme, Surface};

/// One surface's reads: its fill, its outline's colour, width and where it lies, its corner
/// radius, its padding, whether it casts a shadow, and the shadow where the theme states one.
pub(crate) struct SurfaceSource {
    pub fill: Option<Rgba>,
    pub stroke: Option<Rgba>,
    pub width: Read<f32>,
    pub align: LineAlign,
    pub radius: Read<f32>,
    pub padding: Sides,
    pub shadow: bool,
    pub drop: Option<DropShadow>,
}

/// Every surface frame's reads.
pub(crate) struct FrameSource {
    pub window: SurfaceSource,
    /// The title bar's fill on a window that is not active.
    pub title_bar: Option<Rgba>,
    pub dialog: SurfaceSource,
    pub popover: SurfaceSource,
    pub tooltip: SurfaceSource,
    pub card: SurfaceSource,
    pub sidebar: SurfaceSource,
    pub toolbar: SurfaceSource,
    pub status_bar: SurfaceSource,
    /// The colour of a popup surface's shadow.
    pub shadow_color: Rgba,
    /// The central panel's inner margin on all four sides.
    pub window_margin: Option<f32>,
}

impl FrameSource {
    /// The 0.7.2 model's reads, every value stated but the padding sides and the window
    /// margin, which the 0.7.2 model leaves optional; every outline lies `Outside`.
    pub(crate) fn old(t: &ResolvedTheme, layout: &LayoutTheme) -> Self {
        Self {
            window: old_surface(t.window.background_color, &t.window.border, &WINDOW),
            title_bar: Some(t.window.inactive_title_bar_background),
            dialog: old_surface(t.dialog.background_color, &t.dialog.border, &DIALOG),
            popover: old_surface(t.popover.background_color, &t.popover.border, &POPOVER),
            tooltip: old_surface(t.tooltip.background_color, &t.tooltip.border, &TOOLTIP),
            card: old_surface(t.card.background_color, &t.card.border, &CARD),
            sidebar: old_surface(t.sidebar.background_color, &t.sidebar.border, &SIDEBAR),
            toolbar: old_surface(t.toolbar.background_color, &t.toolbar.border, &TOOLBAR),
            status_bar: old_surface(
                t.status_bar.background_color,
                &t.status_bar.border,
                &STATUS_BAR,
            ),
            shadow_color: t.defaults.shadow_color,
            window_margin: layout.window_margin,
        }
    }
}

/// A 0.7.2 surface: its fill and its `<widget>.border.*` leaves.
fn old_surface(fill: Rgba, border: &ResolvedWidgetBorder, paths: &BorderPaths) -> SurfaceSource {
    let p = &border.padding;
    SurfaceSource {
        fill: Some(fill),
        stroke: Some(border.color),
        width: Some((border.line_width, paths.line_width)),
        align: LineAlign::Outside,
        radius: Some((border.corner_radius, paths.corner_radius)),
        padding: Sides {
            values: [p.top, p.right, p.bottom, p.left],
            paths: paths.padding,
        },
        shadow: border.shadow_enabled,
        drop: None,
    }
}

/// The leaf paths of one widget's border, for `base`'s reporting helpers (§7.2's emission rule).
struct BorderPaths {
    line_width: &'static str,
    corner_radius: &'static str,
    /// top, right, bottom, left — `to_margin`'s order
    padding: [&'static str; 4],
}

/// The paths of `<widget>.border.*`, spelled once.
macro_rules! border_paths {
    ($w:literal) => {
        BorderPaths {
            line_width: concat!($w, ".border.line_width"),
            corner_radius: concat!($w, ".border.corner_radius"),
            padding: [
                concat!($w, ".border.padding.top"),
                concat!($w, ".border.padding.right"),
                concat!($w, ".border.padding.bottom"),
                concat!($w, ".border.padding.left"),
            ],
        }
    };
}

const WINDOW: BorderPaths = border_paths!("window");
const DIALOG: BorderPaths = border_paths!("dialog");
const POPOVER: BorderPaths = border_paths!("popover");
const TOOLTIP: BorderPaths = border_paths!("tooltip");
const CARD: BorderPaths = border_paths!("card");
const SIDEBAR: BorderPaths = border_paths!("sidebar");
const TOOLBAR: BorderPaths = border_paths!("toolbar");
const STATUS_BAR: BorderPaths = border_paths!("status_bar");

/// The surface's fill over the preset frame's, where stated.
fn fill(f: &mut egui::Frame, s: &SurfaceSource) {
    if let Some(c) = s.fill {
        f.fill = to_color32(c);
    }
}

/// The surface's stroke over the preset frame's, each part where stated: the width by §6's
/// rule (a non-finite one keeps the preset's, reported), the widget's own colour, the final
/// line colour, drawn over the frame's fill where it lies over it.
fn outline(f: &mut egui::Frame, s: &SurfaceSource, notes: &mut Vec<Note>) {
    if let Some((w, path)) = s.width {
        f.stroke.width = length(path, w, f.stroke.width, notes);
    }
    if let Some(c) = s.stroke {
        f.stroke.color = Line {
            color: to_color32(c),
            align: s.align,
        }
        .over(Some(f.fill));
    }
}

/// The surface's corner radius and padding over the preset frame's, each where stated.
fn corners_and_padding(f: &mut egui::Frame, s: &SurfaceSource, notes: &mut Vec<Note>) {
    if let Some((v, path)) = s.radius {
        f.corner_radius = radius(path, f.corner_radius, v, notes);
    }
    f.inner_margin = margin_of(s.padding.paths, f.inner_margin, s.padding.values, notes);
}

/// A popup-preset surface — `Dialog`, `Popover`, `Tooltip` (`egui/src/containers/modal.rs:100`,
/// `egui/src/containers/popup.rs:603`): fill, stroke, radius, the shadow gate and the padding
/// over `Frame::popup` (`egui/src/containers/frame.rs:214-221`).
fn popup_like(
    base: &egui::Style,
    s: &SurfaceSource,
    shadow_color: Rgba,
    scheme: egui::Theme,
    notes: &mut Vec<Note>,
) -> egui::Frame {
    let mut f = egui::Frame::popup(base);
    fill(&mut f, s);
    outline(&mut f, s, notes);
    // the surface's own gate over egui's own geometry (§6.14), not over the base style's
    // `popup_shadow`, which `defaults.border.shadow_enabled` gates; a stated shadow as stated
    let own = scheme.default_style().visuals.popup_shadow;
    f.shadow = match &s.drop {
        Some(d) if s.shadow => d.shadow(own, notes),
        _ => to_shadow(own, shadow_color, s.shadow),
    };
    corners_and_padding(&mut f, s, notes);
    f
}

/// A panel surface over `Frame::side_top_panel` (`egui/src/containers/frame.rs:185-189`,
/// `egui/src/containers/panel.rs:948-950`): fill, radius and padding; no stroke, because a
/// panel's separator line is painted from the parent `Ui`'s style (`panel.rs:906-911`, §4.4).
fn panel_like(base: &egui::Style, s: &SurfaceSource, notes: &mut Vec<Note>) -> egui::Frame {
    let mut f = egui::Frame::side_top_panel(base);
    fill(&mut f, s);
    corners_and_padding(&mut f, s, notes);
    drop_shadow(&mut f, s, notes);
    f
}

/// A shadow the theme states for a surface egui's preset frame casts none for (`Frame::group`,
/// `Frame::side_top_panel`), drawn as stated.
fn drop_shadow(f: &mut egui::Frame, s: &SurfaceSource, notes: &mut Vec<Note>) {
    if let Some(d) = s.drop.filter(|_| s.shadow) {
        f.shadow = d.shadow(f.shadow, notes);
    }
}

/// The frame of `surface` for one colour scheme, over that scheme's base style, from `src`
/// (§3.4).
pub(crate) fn surface_frame_from(
    surface: Surface,
    base: &egui::Style,
    src: &FrameSource,
    scheme: egui::Theme,
    notes: &mut Vec<Note>,
) -> egui::Frame {
    match surface {
        // `Window::frame` (`egui/src/containers/window.rs:265`): fill and stroke; the radius,
        // margin and shadow are `Frame::window`'s (`frame.rs:196-203`), which reads the base
        // style's `window_corner_radius`, `window_margin` and `window_shadow` — the window's own
        // DIRECT rows (§5.2).
        Surface::Window => {
            let mut f = egui::Frame::window(base);
            fill(&mut f, &src.window);
            outline(&mut f, &src.window, notes);
            f
        }
        // `Window::title_frame` (`window.rs:272`): the window frame with the inactive title-bar
        // fill; egui paints the active title bar's fill from `widgets.open.weak_bg_fill` instead
        // (`window.rs:1426-1428`, §5.2), so this fill shows on a window that is not topmost.
        Surface::WindowTitleBar => {
            let mut f = egui::Frame::window(base);
            if let Some(c) = src.title_bar {
                f.fill = to_color32(c);
            }
            f
        }
        Surface::Dialog => popup_like(base, &src.dialog, src.shadow_color, scheme, notes),
        Surface::Popover => popup_like(base, &src.popover, src.shadow_color, scheme, notes),
        Surface::Tooltip => popup_like(base, &src.tooltip, src.shadow_color, scheme, notes),
        // `Frame::show` (`frame.rs:404`) over `Frame::group` (`:178-183`), which has no fill and
        // no shadow; `card.border.shadow_enabled` is UNMAPPABLE (§5.2), so the shadow stays `NONE`
        // unless the theme states the card's shadow itself, which is drawn as stated.
        Surface::Card => {
            let mut f = egui::Frame::group(base);
            fill(&mut f, &src.card);
            outline(&mut f, &src.card, notes);
            corners_and_padding(&mut f, &src.card, notes);
            drop_shadow(&mut f, &src.card, notes);
            f
        }
        Surface::Panel(PanelSide::Left | PanelSide::Right) => panel_like(base, &src.sidebar, notes),
        Surface::Panel(PanelSide::Top) => panel_like(base, &src.toolbar, notes),
        Surface::Panel(PanelSide::Bottom) => panel_like(base, &src.status_bar, notes),
        // `CentralPanel::frame` (`egui/src/containers/panel.rs:1206`) over `Frame::central_panel`
        // (`frame.rs:191-193`), whose fill carries the base style's `panel_fill`; the inner margin
        // is `layout.window_margin` on all four sides, egui's own where the layout states none (§5.1).
        Surface::CentralPanel => {
            let mut f = egui::Frame::central_panel(base);
            match src.window_margin {
                Some(m) if m.is_finite() => {
                    if saturates_i8(m) {
                        push_note(
                            notes,
                            Note::ValueSaturated {
                                path: "layout.window_margin",
                            },
                        );
                    }
                    f.inner_margin = egui::Margin::same(i8_from_f32_saturating(m));
                }
                Some(_) => push_note(
                    notes,
                    Note::ValueSanitised {
                        path: "layout.window_margin",
                    },
                ),
                None => {}
            }
            f
        }
    }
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
    use native_theme::next::{
        PartStyle, Preset, ResolvedTheme, Theme, ThemeContext, WidgetState, WindowState,
    };

    use super::*;
    use crate::convert::{clamp_length, to_shadow};
    use crate::next::{fill_of, radius_of, stroke_color_of, stroke_color_over, stroke_width_of};
    use crate::{Note, PanelSide, Surface};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// kde-breeze light on the 0.8.0 model, for an active and for an inactive window.
    fn themes() -> (ResolvedTheme, ResolvedTheme) {
        let theme = Theme::preset(Preset::KdeBreeze);
        (
            theme.resolve(&ThemeContext::light()),
            theme.resolve(&ThemeContext::light().with_window_active(false)),
        )
    }

    /// The frames' sources the atlas reads of `themes()`.
    fn source(r: &ResolvedTheme, inactive: &ResolvedTheme) -> FrameSource {
        crate::next::build::frame_source(r, inactive, &mut Vec::new())
    }

    fn base() -> egui::Style {
        egui::Theme::Light.default_style()
    }

    fn frame(surface: Surface, src: &FrameSource) -> (egui::Frame, Vec<Note>) {
        let mut notes = Vec::new();
        let f = surface_frame_from(surface, &base(), src, egui::Theme::Light, &mut notes);
        (f, notes)
    }

    /// The part's fill, stated, as egui takes it.
    fn stated_fill(part: &PartStyle, home: &'static str) -> Result<egui::Color32, String> {
        fill_of(part, home)
            .map_err(|e| e.to_string())?
            .ok_or(format!("kde-breeze states {home}"))
    }

    /// The part's stroke colour, stated, as the connector hands it to egui over `fill`.
    fn stated_stroke(part: &PartStyle, fill: egui::Color32) -> Result<egui::Color32, String> {
        let color = stroke_color_of(part).ok_or("kde-breeze states the part's stroke")?;
        Ok(stroke_color_over(part, color, Some(fill)))
    }

    /// The part's corner radius, stated, as egui rounds it.
    fn stated_radius(part: &PartStyle) -> Result<egui::CornerRadius, String> {
        let r = radius_of(part).ok_or("kde-breeze states the part's corners")?;
        Ok(egui::CornerRadius::same(
            crate::convert::u8_from_f32_saturating(r),
        ))
    }

    fn sanitised(notes: &[Note], path: &str) -> usize {
        notes
            .iter()
            .filter(|n| matches!(n, Note::ValueSanitised { path: p, .. } if *p == path))
            .count()
    }

    fn saturated(notes: &[Note], path: &str) -> usize {
        notes
            .iter()
            .filter(|n| matches!(n, Note::ValueSaturated { path: p, .. } if *p == path))
            .count()
    }

    /// §5.2: `Surface::Window` writes fill and stroke; radius, margin and shadow are the
    /// preset's, which reads the base style's `window_*` fields. The title-bar frame differs
    /// from it in its fill alone.
    #[test]
    fn the_window_frames_write_fill_and_stroke_over_egui_s_window_preset() -> TestResult {
        let (r, inactive) = themes();
        let src = source(&r, &inactive);
        let part = r.window.frame(WindowState::default());
        let own = egui::Frame::window(&base());
        let (f, notes) = frame(Surface::Window, &src);
        let fill = stated_fill(&part, "window.frame(normal).fill")?;
        assert_eq!(f.fill, fill);
        assert_eq!(f.stroke.color, stated_stroke(&part, fill)?);
        assert_eq!(
            Some(f.stroke.width),
            stroke_width_of(&part).map(clamp_length)
        );
        assert_eq!(f.corner_radius, own.corner_radius);
        assert_eq!(f.inner_margin, own.inner_margin);
        assert_eq!(f.outer_margin, own.outer_margin);
        assert_eq!(f.shadow, own.shadow);
        assert!(notes.is_empty());

        let (tb, _) = frame(Surface::WindowTitleBar, &src);
        assert_eq!(
            tb.fill,
            stated_fill(
                &inactive.window.title_bar(WindowState::default()),
                "window.title_bar(normal).fill"
            )?
        );
        assert_eq!(
            egui::Frame {
                fill: own.fill,
                ..tb
            },
            own
        );
        Ok(())
    }

    /// §5.2: the three popup-preset surfaces write fill, stroke, radius, the shadow gate and
    /// the padding; an unstated side keeps the preset's `menu_margin` side.
    #[test]
    fn dialog_popover_and_tooltip_write_their_rows_over_egui_s_popup_preset() -> TestResult {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        let own = egui::Frame::popup(&base());
        src.dialog.padding.values = [None; 4];
        src.dialog.shadow = true;
        src.dialog.drop = None;
        src.popover.shadow = false;
        let [sr, sg, sb, sa] = r.colors.shadow.to_srgb8();
        assert_eq!(src.shadow_color, Rgba::new(sr, sg, sb, sa));
        let (d, notes) = frame(Surface::Dialog, &src);
        let fill = stated_fill(&r.dialog.panel, "dialog.panel.fill")?;
        assert_eq!(d.fill, fill);
        assert_eq!(d.stroke.color, stated_stroke(&r.dialog.panel, fill)?);
        assert_eq!(
            Some(d.stroke.width),
            stroke_width_of(&r.dialog.panel).map(clamp_length)
        );
        assert_eq!(d.corner_radius, stated_radius(&r.dialog.panel)?);
        assert_eq!(d.shadow, to_shadow(own.shadow, src.shadow_color, true));
        assert_eq!(
            d.shadow.blur, own.shadow.blur,
            "only the colour is replaced"
        );
        assert_eq!(
            d.inner_margin, own.inner_margin,
            "every side unstated keeps the preset's"
        );
        assert_eq!(d.outer_margin, own.outer_margin);
        assert!(notes.is_empty());

        let (p, _) = frame(Surface::Popover, &src);
        assert_eq!(p.fill, stated_fill(&r.popover.panel, "popover.panel.fill")?);
        assert_eq!(
            p.shadow,
            egui::Shadow::NONE,
            "the gate off is exactly no shadow"
        );

        let (tt, _) = frame(Surface::Tooltip, &src);
        let fill = stated_fill(&r.tooltip.panel, "tooltip.panel.fill")?;
        assert_eq!(tt.fill, fill);
        assert_eq!(tt.stroke.color, stated_stroke(&r.tooltip.panel, fill)?);
        Ok(())
    }

    /// §5.2: a stated side is rounded to a whole point and lands on its own side; the others
    /// keep the preset's.
    #[test]
    fn a_stated_padding_side_lands_on_its_side_alone() {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        let own = egui::Frame::popup(&base());
        src.popover.padding.values = [Some(9.0), None, Some(2.4), None];
        let (p, notes) = frame(Surface::Popover, &src);
        assert_eq!(p.inner_margin.top, 9);
        assert_eq!(p.inner_margin.bottom, 2);
        assert_eq!(p.inner_margin.right, own.inner_margin.right);
        assert_eq!(p.inner_margin.left, own.inner_margin.left);
        assert!(notes.is_empty());
    }

    /// §5.2: `Surface::Card` starts from `Frame::group`, which has no fill and no shadow; the
    /// theme's fill, stroke, radius and padding are set, the shadow stays `NONE` (its row is
    /// UNMAPPABLE), and an unstated side keeps the preset's `6`.
    #[test]
    fn the_card_writes_over_egui_s_group_preset_and_casts_no_shadow() -> TestResult {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        let own = egui::Frame::group(&base());
        src.card.padding.values = [None; 4];
        src.card.shadow = true;
        src.card.drop = None;
        let part = r.card.container(WidgetState::NONE);
        let (c, _) = frame(Surface::Card, &src);
        let fill = stated_fill(&part, "card.container(NONE).fill")?;
        assert_eq!(c.fill, fill);
        assert_eq!(c.stroke.color, stated_stroke(&part, fill)?);
        assert_eq!(
            Some(c.stroke.width),
            stroke_width_of(&part).map(clamp_length)
        );
        assert_eq!(c.inner_margin, own.inner_margin);
        assert_eq!(c.shadow, egui::Shadow::NONE);
        assert_eq!(c.outer_margin, own.outer_margin);
        Ok(())
    }

    /// §4.4, §5.6: the four panel sides are fed from sidebar, toolbar and status bar; a panel
    /// frame writes fill, radius and padding and no stroke — the separator line is the parent
    /// `Ui`'s style's, not the frame's.
    #[test]
    fn the_panels_take_their_side_s_native_struct() -> TestResult {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        let own = egui::Frame::side_top_panel(&base());
        src.sidebar.padding.values = [Some(4.0), Some(6.0), Some(4.0), Some(6.0)];
        src.sidebar.drop = None;
        src.toolbar.padding.values = [None; 4];
        src.status_bar.padding.values = [None; 4];
        let sidebar = r.sidebar.container(WidgetState::NONE);
        // kde-breeze's sidebar states no corners; a stated radius is written
        assert_eq!(src.sidebar.radius.map(|(v, _)| v), radius_of(&sidebar));
        src.sidebar.radius = Some((3.0, "sidebar.container(NONE).corners"));
        for side in [PanelSide::Left, PanelSide::Right] {
            let (f, notes) = frame(Surface::Panel(side), &src);
            assert_eq!(
                f.fill,
                stated_fill(&sidebar, "sidebar.container(NONE).fill")?,
                "{side:?}"
            );
            assert_eq!(
                f.inner_margin,
                egui::Margin {
                    left: 6,
                    right: 6,
                    top: 4,
                    bottom: 4
                }
            );
            assert_eq!(f.corner_radius, egui::CornerRadius::same(3));
            assert_eq!(f.stroke, own.stroke);
            assert_eq!(f.shadow, own.shadow);
            assert!(notes.is_empty());
        }
        let (top, _) = frame(Surface::Panel(PanelSide::Top), &src);
        assert_eq!(
            top.fill,
            stated_fill(&r.toolbar.bar(WidgetState::NONE), "toolbar.bar(NONE).fill")?
        );
        assert_eq!(top.inner_margin, own.inner_margin);
        let (bottom, _) = frame(Surface::Panel(PanelSide::Bottom), &src);
        assert_eq!(
            bottom.fill,
            stated_fill(&r.status_bar.bar, "status_bar.bar.fill")?
        );
        assert_eq!(bottom.inner_margin, own.inner_margin);
        Ok(())
    }

    /// §5.1: the central panel's inner margin is `layout.window_margin` on all four sides, and
    /// egui's own `central_panel` margin where the layout states none; its fill is the preset's,
    /// which carries the base style's `panel_fill`.
    #[test]
    fn the_central_panel_takes_the_layout_s_window_margin() {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        assert_eq!(src.window_margin, r.layout.window_margin);
        let own = egui::Frame::central_panel(&base());
        src.window_margin = None;
        let (f, notes) = frame(Surface::CentralPanel, &src);
        assert_eq!(f, own, "nothing stated: egui's own frame");
        assert!(notes.is_empty());

        src.window_margin = Some(12.0);
        let (f, _) = frame(Surface::CentralPanel, &src);
        assert_eq!(f.inner_margin, egui::Margin::same(12));
        assert_eq!(f.fill, own.fill);

        src.window_margin = Some(f32::NAN);
        let (f, notes) = frame(Surface::CentralPanel, &src);
        assert_eq!(f.inner_margin, own.inner_margin);
        assert_eq!(sanitised(&notes, "layout.window_margin"), 1);

        src.window_margin = Some(300.0);
        let (f, notes) = frame(Surface::CentralPanel, &src);
        assert_eq!(f.inner_margin, egui::Margin::same(127));
        assert_eq!(saturated(&notes, "layout.window_margin"), 1);
    }

    /// §6, §7.2: a non-finite width, radius or side keeps the preset's value and is reported for
    /// its leaf; a saturated side is reported as data loss.
    #[test]
    fn hostile_border_values_keep_the_preset_s_and_are_reported() -> TestResult {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        let own = egui::Frame::popup(&base());
        assert_eq!(
            (
                src.dialog.width.map(|(_, path)| path),
                src.dialog.radius.map(|(_, path)| path)
            ),
            (
                Some("dialog.panel.stroke.width"),
                Some("dialog.panel.corners")
            ),
            "kde-breeze states the dialog's width and corners"
        );
        src.dialog.width = Some((f32::NAN, "dialog.panel.stroke.width"));
        src.dialog.radius = Some((f32::INFINITY, "dialog.panel.corners"));
        src.dialog.padding.values = [
            Some(f32::NEG_INFINITY),
            Some(300.0),
            Some(-300.0),
            Some(3.0),
        ];
        assert_eq!(
            src.dialog.padding.paths,
            [
                "dialog.panel.padding.top",
                "dialog.panel.padding.right",
                "dialog.panel.padding.bottom",
                "dialog.panel.padding.left"
            ]
        );
        src.dialog.drop = None;
        let (d, notes) = frame(Surface::Dialog, &src);
        assert_eq!(d.stroke.width, own.stroke.width);
        let fill = stated_fill(&r.dialog.panel, "dialog.panel.fill")?;
        assert_eq!(
            d.stroke.color,
            stated_stroke(&r.dialog.panel, fill)?,
            "the colour is still written"
        );
        assert_eq!(d.corner_radius, own.corner_radius);
        assert_eq!(d.inner_margin.top, own.inner_margin.top);
        assert_eq!(d.inner_margin.right, 127);
        assert_eq!(d.inner_margin.bottom, -128);
        assert_eq!(d.inner_margin.left, 3);
        assert_eq!(sanitised(&notes, "dialog.panel.stroke.width"), 1);
        assert_eq!(sanitised(&notes, "dialog.panel.corners"), 1);
        assert_eq!(sanitised(&notes, "dialog.panel.padding.top"), 1);
        assert_eq!(saturated(&notes, "dialog.panel.padding.right"), 1);
        assert_eq!(saturated(&notes, "dialog.panel.padding.bottom"), 1);
        assert_eq!(saturated(&notes, "dialog.panel.padding.left"), 0);
        assert_eq!(notes.len(), 5);
        Ok(())
    }
}
