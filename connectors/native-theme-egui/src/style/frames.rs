//! The thirteen `Surface` frames (spec §3.4, §4.4, §5.2, §5.6).
//!
//! Each frame starts from the frame egui builds for that container over the scheme's base
//! style and sets only the fields its surface's rows state; every other field keeps the
//! preset's value, and through it whatever the base style holds (§3.4). A stroke keeps its
//! widget's own colour, the final line colour (the model folds `layout.border_opacity`
//! into every border colour, and nothing applies it again);
//! the shadow gate keeps egui's geometry (§6.14) unless the theme states the surface's shadow,
//! which is drawn as stated (`base::DropShadow`); a padding side the theme leaves unstated
//! keeps the preset's, and a stated one is rounded to a whole point, saturating
//! (`convert::to_margin`, §7.2).
//!
//! The frames read a [`FrameSource`], which `mapping::build::frame_source` fills from the 0.8.0
//! model's homes, each value `None` where the theme
//! states none, and the frame then keeps the preset's there (0.8.0 spec §10, rule 0). A stroke that
//! lies over the frame's fill (`Inside`, `Center`) is drawn over that fill (`style::line`).

use super::base::{DropShadow, Read, Sides, length, margin_of, radius};
use super::line::{Line, LineAlign};
use crate::convert::{Rgba, i8_from_f32_saturating, to_color32, to_shadow};
use crate::style::{push_note, saturates_i8};
use crate::{Note, PanelSide, Surface};

/// One surface's reads: its fill, its outline's colour, width and where it lies, its corner
/// radius, its padding, whether it casts a shadow, and the shadow where the theme states one.
#[derive(Clone, Copy)]
pub(crate) struct SurfaceSource {
    pub fill: Option<Rgba>,
    pub stroke: Option<Rgba>,
    pub width: Read<f32>,
    pub align: LineAlign,
    pub radius: Read<f32>,
    pub padding: Sides,
    pub shadow: bool,
    pub drop: Option<DropShadow>,
    /// Each side's line width, top, right, bottom, left, where the install plugin draws the
    /// part's stroke side by side (`shadow::carrier::sided`), with the stroke width's home: the
    /// frame strokes none and its inner margin holds each side's line (the 0.8.3 spec, E10).
    pub lines: Option<([Option<f32>; 4], &'static str)>,
}

impl SurfaceSource {
    /// This surface, each property it does not state `other`'s: the fill, the line's colour
    /// (with where it lies), its width, the corners, each side of the padding, and the shadow
    /// (a surface states its shadow where it has a drop shadow or states that it has none).
    pub(crate) fn or(self, other: Self) -> Self {
        let (stroke, align) = match self.stroke {
            Some(c) => (Some(c), self.align),
            None => (other.stroke, other.align),
        };
        let mut padding = self.padding;
        for ((value, path), (other_value, other_path)) in padding
            .values
            .iter_mut()
            .zip(padding.paths.iter_mut())
            .zip(other.padding.values.iter().zip(other.padding.paths))
        {
            if value.is_none() {
                *value = *other_value;
                *path = other_path;
            }
        }
        let (shadow, drop) = if self.drop.is_some() || !self.shadow {
            (self.shadow, self.drop)
        } else {
            (other.shadow, other.drop)
        };
        let lines = if self.stroke.is_some() || self.width.is_some() {
            self.lines
        } else {
            self.lines.or(other.lines)
        };
        Self {
            lines,
            fill: self.fill.or(other.fill),
            stroke,
            width: self.width.or(other.width),
            align,
            radius: self.radius.or(other.radius),
            padding,
            shadow,
            drop,
        }
    }
}

/// Every surface frame's reads.
pub(crate) struct FrameSource {
    pub window: SurfaceSource,
    /// Whether `window.frame(normal)` states its stroke: where it does not (core round 88: the
    /// outline of a title bar the system's colours leave unknown), the window's frames stroke
    /// none, no colour standing in.
    pub window_lined: bool,
    /// The title bar's fill on a window that is not active.
    pub title_bar: Option<Rgba>,
    /// The title bar's line, its colour, its width with the width's home, and where it lies,
    /// each `None` where unstated: the window frame's then, as egui's title frame is.
    pub title_bar_line: (Option<Rgba>, Read<f32>, LineAlign),
    pub dialog: SurfaceSource,
    pub popover: SurfaceSource,
    pub tooltip: SurfaceSource,
    pub card: SurfaceSource,
    pub group_box: SurfaceSource,
    pub sidebar: SurfaceSource,
    pub toolbar: SurfaceSource,
    /// The toolbar's, its fill the window's where the bar states none
    /// (`mapping::build::ground_under_foot_bar`).
    pub toolbar_at_foot: SurfaceSource,
    pub status_bar: SurfaceSource,
    /// Whether a panel framed as the toolbar and as the status bar shows no separator line, in
    /// that order: the frame draws the bar's stated stroke itself
    /// (`mapping::build::bar_frame_draws`), or, the toolbar's, the scope's line is the toolbar
    /// separator's (`mapping::build::toolbar_panel_unlined`).
    pub bar_lines: [bool; 2],
    /// The colour of a popup surface's shadow.
    pub shadow_color: Rgba,
    /// The central panel's inner margin on all four sides.
    pub window_margin: Option<f32>,
}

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

/// Where the install plugin draws the surface's stroke side by side ([`SurfaceSource::lines`]):
/// no stroke of egui's, and the lines in the inner margin ([`hold_lines`]).
fn side_lines(f: &mut egui::Frame, s: &SurfaceSource, notes: &mut Vec<Note>) {
    if s.lines.is_some() {
        f.stroke = egui::Stroke::NONE;
        hold_lines(&mut f.inner_margin, s, notes);
    }
}

/// Each side's line of [`SurfaceSource::lines`] in `m` beside its padding, as a field's (the
/// 0.8.3 spec, E8, E10), each sum rounded to a whole point, saturating, reported at the stroke
/// width's home where it saturates.
pub(super) fn hold_lines(m: &mut egui::Margin, s: &SurfaceSource, notes: &mut Vec<Note>) {
    let Some(([top, right, bottom, left], path)) = s.lines else {
        return;
    };
    for (side, line) in [
        (&mut m.top, top),
        (&mut m.right, right),
        (&mut m.bottom, bottom),
        (&mut m.left, left),
    ] {
        if let Some(w) = line {
            let sum = f32::from(*side) + w;
            if saturates_i8(sum) {
                push_note(notes, Note::ValueSaturated { path });
            }
            *side = i8_from_f32_saturating(sum);
        }
    }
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
    // `popup_shadow`, which `layout.shadow_enabled` gates; a stated shadow as stated
    let own = scheme.default_style().visuals.popup_shadow;
    f.shadow = match &s.drop {
        Some(d) if s.shadow => d.shadow(own, notes),
        _ => to_shadow(own, shadow_color, s.shadow),
    };
    corners_and_padding(&mut f, s, notes);
    side_lines(&mut f, s, notes);
    f
}

/// A side panel's surface over `Frame::side_top_panel` (`egui/src/containers/frame.rs:185-189`,
/// `egui/src/containers/panel.rs:948-950`): fill, radius and padding; no stroke, because a
/// panel's separator line is painted from the parent `Ui`'s style (`panel.rs:906-911`, §4.4).
fn panel_like(base: &egui::Style, s: &SurfaceSource, notes: &mut Vec<Note>) -> egui::Frame {
    let mut f = egui::Frame::side_top_panel(base);
    fill(&mut f, s);
    corners_and_padding(&mut f, s, notes);
    drop_shadow(&mut f, s, notes);
    f
}

/// A bar's surface, the toolbar's or the status bar's: [`panel_like`], and the stroke the bar
/// states where its frame draws it (`mapping::build::bar_surface`), its outline or its sided
/// lines, which the install plugin draws; none where the panel's separator line draws it.
fn bar_like(base: &egui::Style, s: &SurfaceSource, notes: &mut Vec<Note>) -> egui::Frame {
    let mut f = egui::Frame::side_top_panel(base);
    fill(&mut f, s);
    outline(&mut f, s, notes);
    corners_and_padding(&mut f, s, notes);
    side_lines(&mut f, s, notes);
    drop_shadow(&mut f, s, notes);
    f
}

/// Whether the install plugin draws the sided lines of `surface`'s frame: the five surfaces'
/// (`shadow::carrier::Part::lines_drawn`), and a bar's where its frame draws its stroke side by
/// side (`mapping::build::bar_surface`).
pub(crate) fn lines_drawn(surface: Surface, src: &FrameSource) -> bool {
    match surface {
        Surface::Panel(PanelSide::Top) => src.toolbar.lines.is_some(),
        Surface::ToolbarAtFoot => src.toolbar_at_foot.lines.is_some(),
        Surface::Panel(PanelSide::Bottom) => src.status_bar.lines.is_some(),
        _ => crate::shadow::carrier::Part::lines_drawn(surface),
    }
}

/// Whether a panel on `surface` shows no separator line (`NativeThemeUiExt::native_separator_line`,
/// [`FrameSource::bar_lines`]): the toolbar's and the status bar's frames where they draw the
/// bar's stated stroke themselves, its outline or its sided lines
/// (`mapping::build::bar_surface`), and the toolbar's where its scope's line is the toolbar
/// separator's.
pub(crate) fn draws_bar_line(surface: Surface, src: &FrameSource) -> bool {
    let [toolbar, status_bar] = src.bar_lines;
    match surface {
        Surface::Panel(PanelSide::Top) | Surface::ToolbarAtFoot => toolbar,
        Surface::Panel(PanelSide::Bottom) => status_bar,
        _ => false,
    }
}

/// A box in the page, `Card` or `GroupBox`, through `Frame::show` (`frame.rs:404`) over
/// `Frame::group` (`:178-183`), which has no fill and no shadow; the shadow stays `NONE` unless the
/// part's `shadows` state an outset layer, which is drawn as stated.
fn group_like(base: &egui::Style, s: &SurfaceSource, notes: &mut Vec<Note>) -> egui::Frame {
    let mut f = egui::Frame::group(base);
    fill(&mut f, s);
    outline(&mut f, s, notes);
    corners_and_padding(&mut f, s, notes);
    side_lines(&mut f, s, notes);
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
            if !src.window_lined {
                f.stroke = egui::Stroke::NONE;
            }
            outline(&mut f, &src.window, notes);
            side_lines(&mut f, &src.window, notes);
            f
        }
        // `Window::title_frame` (`window.rs:272`): the window frame with the inactive title-bar
        // fill; egui paints the active title bar's fill from `widgets.open.weak_bg_fill` instead
        // (`window.rs:1426-1428`, §5.2), so this fill shows on a window that is not topmost.
        // egui strokes the title frame round the title bar (`window.rs:1466-1476`): the title
        // bar's own line where stated, `window.title_bar(normal).stroke`, else the window frame's,
        // none where that states none.
        Surface::WindowTitleBar => {
            let mut f = egui::Frame::window(base);
            if let Some(c) = src.title_bar {
                f.fill = to_color32(c);
            }
            if !src.window_lined {
                f.stroke = egui::Stroke::NONE;
            }
            let (color, width, align) = src.title_bar_line;
            if let Some((w, path)) = width {
                f.stroke.width = length(path, w, f.stroke.width, notes);
            }
            if let Some(c) = color {
                f.stroke.color = Line {
                    color: to_color32(c),
                    align,
                }
                .over(Some(f.fill));
            }
            f
        }
        Surface::Dialog => popup_like(base, &src.dialog, src.shadow_color, scheme, notes),
        Surface::Popover => popup_like(base, &src.popover, src.shadow_color, scheme, notes),
        Surface::Tooltip => popup_like(base, &src.tooltip, src.shadow_color, scheme, notes),
        Surface::Card => group_like(base, &src.card, notes),
        Surface::GroupBox => group_like(base, &src.group_box, notes),
        Surface::Panel(PanelSide::Left | PanelSide::Right) => panel_like(base, &src.sidebar, notes),
        Surface::Panel(PanelSide::Top) => bar_like(base, &src.toolbar, notes),
        Surface::ToolbarAtFoot => bar_like(base, &src.toolbar_at_foot, notes),
        Surface::Panel(PanelSide::Bottom) => bar_like(base, &src.status_bar, notes),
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
    use native_theme::{
        PartStyle, Preset, ResolvedTheme, Theme, ThemeContext, WidgetState, WindowState,
    };

    use super::*;
    use crate::convert::{clamp_length, to_shadow};
    use crate::{Note, PanelSide, Surface};
    use crate::{fill_of, radius_of, stroke_color_of, stroke_color_over, stroke_width_of};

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
        crate::mapping::build::frame_source(r, inactive, &mut Vec::new())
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
    /// from it in its fill and its stated line alone.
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
        // kde-breeze's title bar states no line (K914): the title frame strokes none
        let title_bar = r.window.title_bar(WindowState::default());
        assert_eq!(stroke_width_of(&title_bar), Some(0.0));
        assert_eq!(tb.stroke.width, 0.0);
        assert_eq!(
            egui::Frame {
                fill: own.fill,
                stroke: own.stroke,
                ..tb
            },
            own
        );
        Ok(())
    }

    /// Core round 88: a window frame that states no stroke (the outline of a title bar the
    /// system's colours leave unknown) strokes none, the window's frame and its title frame
    /// alike, where egui's own `window_stroke` would stand in; one that states it keeps the
    /// stroke the frames draw.
    #[test]
    fn a_window_frame_that_states_no_stroke_strokes_none() {
        let (r, inactive) = themes();
        let mut src = source(&r, &inactive);
        assert!(src.window_lined, "kde-breeze states its window's line");
        let (lined, _) = frame(Surface::Window, &src);
        let own = egui::Frame::window(&base()).stroke;
        if src.window.lines.is_none() {
            assert_ne!(lined.stroke, egui::Stroke::NONE, "the stated line");
        }
        // a stated stroke egui reads no colour or width of keeps egui's own, as before
        src.window.stroke = None;
        src.window.width = None;
        src.window.lines = None;
        let (kept, _) = frame(Surface::Window, &src);
        assert_eq!(kept.stroke, own, "egui's own");
        src.window_lined = false;
        src.title_bar_line = (None, None, src.title_bar_line.2);
        for surface in [Surface::Window, Surface::WindowTitleBar] {
            let (f, _) = frame(surface, &src);
            assert_eq!(f.stroke, egui::Stroke::NONE, "{surface:?}");
        }
    }

    /// Core round 88 (review AW, S3): kde-breeze under system colours whose title bar the reader
    /// does not read (`OsColors::kde_title_bar_unread`) states no window frame line, and the
    /// atlas strokes neither the window's frame nor its title frame, egui's own `window_stroke`
    /// not standing in.
    #[test]
    fn an_unread_title_bar_leaves_the_window_and_title_frames_unstroked() {
        use native_theme::{Contrast, OsColors, PartStated, Scheme, SystemOverrides};
        let mut colors = OsColors::default();
        colors.kde_title_bar_unread = [true, true];
        let mut system = SystemOverrides::default();
        system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
        let theme = Theme::preset(Preset::KdeBreeze).with_system_overrides(system);
        let r = theme.resolve(&ThemeContext::light());
        let inactive = theme.resolve(&ThemeContext::light().with_window_active(false));
        let window = r.window.frame(WindowState::default());
        assert!(
            !window.stated.contains(PartStated::STROKE),
            "no line stated"
        );
        let src = source(&r, &inactive);
        assert!(!src.window_lined);
        for surface in [Surface::Window, Surface::WindowTitleBar] {
            let (f, _) = frame(surface, &src);
            assert_eq!(f.stroke, egui::Stroke::NONE, "{surface:?}");
        }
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
    /// theme's fill, stroke, radius and padding are set, the shadow stays `NONE` where the theme
    /// states no drop layer for the card, and an unstated side keeps the preset's `6`.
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

    /// The 0.8.3 spec, E22: `Surface::GroupBox` takes `group_box.container(NONE)` as the card
    /// takes its own (kde-more.md K112, K114: a 1 px line, corners 5, padding 7, no shadow), and
    /// is `Frame::group` where the theme states nothing of it.
    #[test]
    fn the_group_box_writes_its_container_over_egui_s_group_preset() -> TestResult {
        let (r, inactive) = themes();
        let part = r.group_box.container(WidgetState::NONE);
        let (f, notes) = frame(Surface::GroupBox, &source(&r, &inactive));
        let fill = stated_fill(&part, "group_box.container(NONE).fill")?;
        assert_eq!(f.fill, fill);
        assert_eq!(f.stroke.color, stated_stroke(&part, fill)?);
        assert_eq!(f.stroke.width, 1.0);
        assert_eq!(f.corner_radius, egui::CornerRadius::same(5));
        assert_eq!(f.inner_margin, egui::Margin::same(7));
        assert_eq!(f.shadow, egui::Shadow::NONE);
        assert!(notes.is_empty());

        let theme = Theme::preset(Preset::Material3);
        let r = theme.resolve(&ThemeContext::light());
        assert_eq!(
            r.group_box.container(WidgetState::NONE),
            PartStyle::default()
        );
        let inactive = theme.resolve(&ThemeContext::light().with_window_active(false));
        let (f, _) = frame(Surface::GroupBox, &source(&r, &inactive));
        assert_eq!(f, egui::Frame::group(&base()));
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
        // kde-breeze's tool bar paints no fill: the top panel takes the tools area's under it
        // (datums-decision §16.4)
        let (top, _) = frame(Surface::Panel(PanelSide::Top), &src);
        let ground = crate::mapping::build::ground_under_top_bar(
            &r,
            &r.toolbar.bar(WidgetState::NONE),
            &mut Vec::new(),
        )
        .ok_or("kde-breeze's tool bar paints no fill")?;
        assert_eq!(top.fill, crate::convert::to_color32(ground));
        assert_eq!(top.inner_margin, own.inner_margin);
        let (bottom, _) = frame(Surface::Panel(PanelSide::Bottom), &src);
        assert_eq!(
            bottom.fill,
            stated_fill(&r.status_bar.bar, "status_bar.bar.fill")?
        );
        assert_eq!(bottom.inner_margin, own.inner_margin);
        Ok(())
    }

    /// A bar's frame draws the stroke its theme states, cutting none of its sides
    /// (datums-decision §11): a toolbar and a status bar patched with one line all round, which
    /// each frame draws as its outline with no sided lines; kde-breeze's state a line on the
    /// side facing the content alone, the panel's separator, which neither frame draws.
    #[test]
    fn a_bars_frame_draws_its_stated_stroke_on_every_side() -> TestResult {
        // a line all round each bar, which no bundled preset states since core round 67
        let line = "stroke = { width = 1.0, color = \"#ff00ff\" }";
        for (patch, side, home) in [
            (
                format!("[[widgets.toolbar.rules]]\nstates = []\nbar.{line}\n"),
                PanelSide::Top,
                "toolbar.bar(NONE).stroke",
            ),
            (
                format!("[widgets.status_bar]\nbar = {{ {line} }}\n"),
                PanelSide::Bottom,
                "status_bar.bar.stroke",
            ),
        ] {
            let preset = Preset::Adwaita;
            let theme =
                Theme::preset(preset).with_patch(native_theme::ThemePatch::from_toml(&patch)?);
            let (r, inactive) = (
                theme.resolve(&ThemeContext::light()),
                theme.resolve(&ThemeContext::light().with_window_active(false)),
            );
            let src = source(&r, &inactive);
            let part = match side {
                PanelSide::Top => r.toolbar.bar(WidgetState::NONE),
                _ => r.status_bar.bar.clone(),
            };
            let native_theme::Stroke::Uniform { width, .. } = part.stroke.prevailing() else {
                return Err(format!("{preset:?}'s {home} is no line all round").into());
            };
            let (f, _) = frame(Surface::Panel(side), &src);
            assert_eq!(f.stroke.width, width, "{side:?}");
            assert_eq!(
                f.stroke.color,
                stroke_color_over(
                    &part,
                    stroke_color_of(&part).ok_or("no stroke colour")?,
                    Some(f.fill)
                )
            );
            assert!(
                !lines_drawn(Surface::Panel(side), &src),
                "{side:?}: no sided lines"
            );
        }
        let (r, inactive) = themes();
        let src = source(&r, &inactive);
        for side in [PanelSide::Top, PanelSide::Bottom] {
            let (f, _) = frame(Surface::Panel(side), &src);
            assert_eq!(f.stroke, egui::Stroke::NONE, "kde-breeze {side:?}");
            assert!(
                !lines_drawn(Surface::Panel(side), &src),
                "kde-breeze {side:?}"
            );
        }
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
