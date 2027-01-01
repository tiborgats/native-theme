//! Labels written with Qt's `&` marks, which [`Item::mnemonic`], [`SubMenu::mnemonic`] and
//! [`BarTitle::mnemonic`] opt in to (the mnemonics ruling, slice 1), and the labelled controls
//! [`Button::mnemonic`], [`CheckBox::mnemonic`], [`RadioButton::mnemonic`] and
//! [`group_box_mnemonic`] (slice 2): the text they show, the line under the characters they mark,
//! and the keys that reach them, by core's shared rules (`native_theme::fonts`, kde-more.md K171,
//! K580, K588 to K646, K707 to K709).
//! One answer a pass for the whole window ([`window_key`]): its controls, its bar's titles and
//! the shortcuts handed in, as core's `fonts::mnemonic_in_window` takes them, worked out before
//! the pass by a plugin ([`MnemonicKeys`]) that takes the key it answers from the input, so no
//! widget sees it.
//!
//! [`Item::mnemonic`]: super::Item::mnemonic
//! [`SubMenu::mnemonic`]: super::SubMenu::mnemonic
//! [`BarTitle::mnemonic`]: super::BarTitle::mnemonic
//! [`Button::mnemonic`]: crate::button::Button::mnemonic
//! [`CheckBox::mnemonic`]: crate::check_box::CheckBox::mnemonic
//! [`RadioButton::mnemonic`]: crate::radio_button::RadioButton::mnemonic
//! [`group_box_mnemonic`]: crate::group_box::group_box_mnemonic

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::layers::ShapeIdx;
use native_theme_egui::egui::{self, Id};
use native_theme_egui::native_theme::fonts::{
    self, MnemonicAction, MnemonicControl, MnemonicControlKind, MnemonicEffect, MnemonicItem,
    MnemonicKey, MnemonicTarget,
};
use native_theme_egui::native_theme::{Direction, MnemonicLinePlacement, ResolvedTheme};

use super::current::Bar;
use crate::indicator::GRID;
use crate::text;

/// A label written with Qt's `&` marks.
#[derive(Clone, Debug)]
pub(crate) struct Marked(egui::RichText);

/// Where a label whose pieces are shaped apart keeps its place, as Qt lays it (K638): from its
/// start, or centred on the width it is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keep {
    /// A label laid from its left end.
    Left,
    /// A label laid from its right end (a row from right to left).
    Right,
    /// A centred label (a title of a bar, a push button's label, K707).
    Centre,
}

impl Marked {
    pub(crate) fn new(label: impl Into<egui::RichText>) -> Self {
        Self(label.into())
    }

    /// The character its label marks first, its key (`fonts::qt_mnemonic`).
    pub(crate) fn mark(&self) -> Option<char> {
        fonts::qt_mnemonic(self.0.text()).map(|(mark, _)| mark)
    }

    /// The text it shows: its marks stripped (`fonts::qt_strip_mnemonics`).
    pub(crate) fn shown(&self) -> String {
        fonts::qt_strip_mnemonics(self.0.text()).into_owned()
    }

    /// The label as a text egui lays in `ui`, its marks stripped, in `fallback` where it names
    /// no font: for a widget that lays its text itself.
    pub(crate) fn stripped(
        &self,
        ui: &egui::Ui,
        fallback: egui::FontSelection,
    ) -> egui::WidgetText {
        egui::WidgetText::from(self.job(ui, fallback, None))
    }

    /// The label laid in `ui`, in `fallback` where it names no font, its marks stripped; where
    /// `shown` (the mnemonic's line shows) under a theme `r` that states the line
    /// `MnemonicLinePlacement::QtBand`, Qt's drawing, its pieces shaped apart, so that a kerning
    /// pair across the mark is lost (`fonts::qt_mnemonic_pieces`, K637), the galley as wide as the
    /// text laid whole, Qt's laid-out width, and its glyphs moved by `keep`'s share of what the
    /// split adds (K638): none for a label laid from its left end, all of it from its right end,
    /// half for a centred one (K638: `&Tools` from 10.2031 to 9.75 in a title 52 wide). The
    /// glyphs keep their fraction of a device pixel: the move's whole device pixels move the row,
    /// what is left is laid as the row's leading space, which egui places the glyphs by. Under
    /// any other line the label is laid whole.
    pub(crate) fn galley(
        &self,
        ui: &egui::Ui,
        r: &ResolvedTheme,
        fallback: egui::FontSelection,
        shown: bool,
        keep: Keep,
    ) -> Arc<egui::Galley> {
        let split = shown && r.typography.mnemonic_line == Some(MnemonicLinePlacement::QtBand);
        let lay = |pieces: Option<&[std::ops::Range<usize>]>, lead: f32| {
            let mut job = self.job(ui, fallback.clone(), pieces);
            if let Some(section) = job.sections.first_mut() {
                section.leading_space = lead;
            }
            ui.ctx().fonts_mut(|f| f.layout_job(job))
        };
        let whole = lay(None, 0.0);
        let pieces = fonts::qt_mnemonic_pieces(self.0.text()).filter(|p| p.len() > 1);
        let Some(pieces) = pieces.filter(|_| split) else {
            return whole;
        };
        let drawn = lay(Some(&pieces), 0.0);
        // the pen's advance over the text, which egui's rectangle gives only to whole pixels
        let advance = |galley: &egui::Galley| -> f32 {
            galley
                .rows
                .iter()
                .flat_map(|row| row.row.glyphs.iter().map(|glyph| glyph.advance_width))
                .sum()
        };
        let extra = advance(&drawn) - advance(&whole);
        let by = -match keep {
            Keep::Left => 0.0,
            Keep::Right => extra,
            Keep::Centre => 0.5 * extra,
        };
        let ppp = ui.ctx().pixels_per_point();
        let row_by = (by * ppp).floor() / ppp;
        let mut drawn = if by == 0.0 {
            drawn
        } else {
            lay(Some(&pieces), (by - row_by).max(0.0))
        };
        let laid = Arc::make_mut(&mut drawn);
        laid.rect.max.x = laid.rect.min.x + whole.rect.width();
        for row in &mut laid.rows {
            row.pos.x += row_by;
        }
        laid.mesh_bounds = laid.mesh_bounds.translate(egui::vec2(row_by, 0.0));
        drawn
    }

    /// The label's text and format as egui lays it in `ui`, its marks stripped, one section a
    /// piece where `pieces` names them (each section shaped apart), one for the whole text
    /// otherwise.
    fn job(
        &self,
        ui: &egui::Ui,
        fallback: egui::FontSelection,
        pieces: Option<&[std::ops::Range<usize>]>,
    ) -> egui::text::LayoutJob {
        use egui::text::{ByteIndex, LayoutSection};
        let laid = egui::WidgetText::from(self.0.clone()).into_layout_job(
            ui.style(),
            fallback,
            ui.text_valign(),
        );
        let format = laid
            .sections
            .first()
            .map(|section| section.format.clone())
            .unwrap_or_default();
        let shown = self.shown();
        let section = |piece: &std::ops::Range<usize>| {
            LayoutSection::new(ByteIndex(piece.start)..ByteIndex(piece.end), format.clone())
        };
        let mut job = (*laid).clone();
        job.sections = match pieces {
            Some(pieces) => pieces.iter().map(section).collect(),
            None => vec![section(&(0..shown.len()))],
        };
        job.text = shown;
        job.wrap = egui::text::TextWrapping::no_max_width();
        job
    }

    /// Paints in `ui` the line under each character the label marks, under the text `galley`
    /// was painted as in `ui`'s layer since `first`, in the text's colour. Where the theme `r`
    /// states no `typography.mnemonic_line`, egui's own underline: the line of one point epaint
    /// lays under the glyphs of an underlined section (`epaint::text::text_layout`,
    /// `add_row_hline`), from the marked glyphs' place to their advance at their face's bottom.
    /// Where it states `MnemonicLinePlacement::QtBand`, as KDE's Qt draws it under a label of
    /// `host`: the band `native_theme_egui::fonts::mnemonic_line` gives
    /// for the face the marked character is drawn in (K640) and its section's size (K667 to
    /// K673), under Qt's unrounded baseline, the label's face's ascent
    /// (`native_theme_egui::fonts::line_ascent`) below the top of the row the galley is laid
    /// at, whatever device row the glyphs stand on (K672, K673), both under the theme's
    /// `typography.rendering.hinting` (whole metrics at medium or full at 1, K783; a hinting not
    /// read lays it by the light functions, as `native_theme_egui::fonts::mnemonic_line` says
    /// why, and the atlas reports it, `Note::Unread`), across the
    /// marked character's
    /// pen and advance; a split label drawn wider than the
    /// unsplit text it is laid out by (its mark kerns) cuts the band as Qt cuts it at the
    /// label's rect, its start plus that text's advance rounded up to a whole logical pixel
    /// (`QtMnemonicLine::cut_to_label`, K670), and keeps it whole where that cut was not
    /// measured. Spread over the device rows it covers where Qt
    /// antialiases it (a title of a bar: two rows at scale 1, K612, K671), else painted solid on
    /// the device rows and columns whose centre it holds (a menu's entry: one row, K613). No line
    /// where the rule does not reach the face or the band (the core's `qt_mnemonic_line` and its
    /// `aliased_columns` say where; K674).
    pub(crate) fn underline(
        &self,
        ui: &egui::Ui,
        r: &ResolvedTheme,
        first: ShapeIdx,
        galley: &Arc<egui::Galley>,
        host: fonts::MnemonicLineHost,
    ) {
        self.underline_cut(ui, r, (first, galley), host, Cut::Label);
    }

    /// [`Self::underline`] for a check box's or a radio button's label, laid from its left end:
    /// where its mark kerns, the pieces drawn wider than the text laid whole, its glyphs are cut
    /// at its rect as its line is, from its start to its laid-out width rounded up to a whole
    /// logical pixel (K709). Laid from its right end, from right to left, they are not cut (not
    /// measured).
    pub(crate) fn underline_clipped(
        &self,
        ui: &egui::Ui,
        r: &ResolvedTheme,
        (first, galley): (ShapeIdx, &Arc<egui::Galley>),
    ) {
        let host = fonts::MnemonicLineHost::Control;
        let how = if r.context.direction == Direction::Rtl {
            Cut::Label
        } else {
            Cut::LabelAndGlyphs
        };
        self.underline_cut(ui, r, (first, galley), host, how);
    }

    /// [`Self::underline`] for a push button's label, whose band is cut at the button's rect
    /// `button` (Qt's widget rect, its margin within) less 2 logical pixels on each side, whether
    /// or not the mark kerns (`QtMnemonicLine::cut_to_push_button`, K708), and kept whole where
    /// the core refuses that cut.
    pub(crate) fn underline_in_button(
        &self,
        ui: &egui::Ui,
        r: &ResolvedTheme,
        (first, galley): (ShapeIdx, &Arc<egui::Galley>),
        button: egui::Rect,
    ) {
        let host = fonts::MnemonicLineHost::Control;
        self.underline_cut(ui, r, (first, galley), host, Cut::PushButton(button));
    }

    /// [`Self::underline`], the band cut as `how` says.
    fn underline_cut(
        &self,
        ui: &egui::Ui,
        r: &ResolvedTheme,
        (first, galley): (ShapeIdx, &Arc<egui::Galley>),
        host: fonts::MnemonicLineHost,
        how: Cut,
    ) {
        let mut painted = None;
        text::each_shape(ui, first, |shape| {
            if let egui::Shape::Text(t) = shape
                && same_text(&t.galley, galley)
            {
                let own = t.galley.job.sections.first().map(|s| s.format.color);
                let colour = t.override_text_color.unwrap_or_else(|| {
                    own.filter(|c| *c != egui::Color32::PLACEHOLDER)
                        .unwrap_or(t.fallback_color)
                });
                // the ui's own opacity, which `opacity_factor` holds, the painter gives again
                painted = Some((t.pos, colour));
            }
        });
        let Some((pos, colour)) = painted else {
            return;
        };
        let ppp = ui.ctx().pixels_per_point();
        // the tessellator lays the galley at whole device pixels
        let left = (pos.x * ppp).round() / ppp;
        let shown = self.shown();
        // every piece is laid in the label's one format ([`Self::job`])
        let (Some(row), Some(section)) = (galley.rows.first(), galley.job.sections.first()) else {
            return;
        };
        // a label cut with an ellipsis draws the characters before it alone
        let drawn_chars = row.row.glyphs.len().saturating_sub(1);
        let mut marks = fonts::qt_mnemonic_underlines(self.0.text());
        marks.retain(|range| {
            let before = shown.get(..range.start).map(|s| s.chars().count());
            !galley.elided || before.is_some_and(|before| before < drawn_chars)
        });
        if r.typography.mnemonic_line != Some(MnemonicLinePlacement::QtBand) {
            Self::own_underline(ui, (pos, colour), row, &shown, marks);
            return;
        }
        let (lead, font) = (section.leading_space, &section.format.font_id);
        // the pen's place before each glyph: epaint draws a glyph's fraction of a device pixel
        // apart from its place (`Glyph::pos` is whole), so the advances give it
        let pen_before = |at: usize| -> f32 {
            let before: f32 = row
                .row
                .glyphs
                .iter()
                .take(at)
                .map(|g| g.advance_width)
                .sum();
            left + row.pos.x + lead + before
        };
        // the pen's advance over the pieces drawn and over the unsplit text the label is laid
        // out by; egui's rectangle holds the latter only on its 1/32 grid
        let drawn: f32 = row.row.glyphs.iter().map(|g| g.advance_width).sum();
        let whole: f32 = {
            let job = self.job(ui, egui::FontSelection::FontId(font.clone()), None);
            let laid = ui.ctx().fonts_mut(|f| f.layout_job(job));
            laid.rows
                .iter()
                .flat_map(|row| row.row.glyphs.iter().map(|g| g.advance_width))
                .sum()
        };
        // the label's rect: from its start, its laid-out width to 1/1024 px (frame-pen design
        // §5) rounded up to a whole logical pixel (K670: `T&o` 14.1719 wide from 24 ends at 39)
        let to_grid = |v: f32| (v * GRID).round() / GRID;
        let start = left + galley.rect.left();
        let end = start + to_grid(whole).ceil();
        // Qt's baseline, unrounded: the line box's top, where the galley's row is laid (before
        // the tessellator moves it to a whole device pixel, as Qt's glyphs move and its line
        // does not), and the label's face's ascent below it (K672, K673)
        // the label's faces, in a family of the `Context`'s definitions or one an atlas named
        let Some(defs) = native_theme_egui::fonts::family_definitions(ui.ctx(), &font.family)
        else {
            return;
        };
        let hinting = r.typography.rendering.hinting;
        let Some(ascent) = native_theme_egui::fonts::line_ascent(&defs, font, ppp, hinting) else {
            return;
        };
        let baseline = pos.y + row.pos.y + ascent;
        for range in marks {
            let (Some(from), Some(count)) = (
                shown.get(..range.start).map(|s| s.chars().count()),
                shown.get(range.clone()).map(|s| s.chars().count()),
            ) else {
                continue;
            };
            let Some(glyph) = row.row.glyphs.get(from) else {
                continue;
            };
            let piece = pen_before(from)..pen_before(from.saturating_add(count));
            let line = native_theme_egui::fonts::mnemonic_line(
                &defs, font, glyph.chr, ppp, hinting, host, baseline, piece,
            );
            let Some(mut line) = line else {
                continue;
            };
            // the mark kerns with a neighbour, so the pieces are drawn wider than the text is
            // laid out (K637, K670), in the face the mark is drawn in; a case no rule covers is
            // not cut
            let wider =
                native_theme_egui::fonts::mark_kerns(&defs, font, glyph.chr, (drawn, whole))
                    == Some(true);
            let cut = match how {
                // a push button cuts its line inside its rect, kerning or not (K708)
                Cut::PushButton(button) => {
                    line.cut_to_push_button(button.left() * ppp, button.right() * ppp, ppp)
                }
                Cut::Label | Cut::LabelAndGlyphs if wider => {
                    line.cut_to_label(start * ppp, end * ppp)
                }
                Cut::Label | Cut::LabelAndGlyphs => None,
            };
            if wider && how == Cut::LabelAndGlyphs {
                // a check box's or a radio button's glyphs are cut at its rect too (K709)
                clip_glyphs(ui, first, galley, end);
            }
            if let Some(cut) = cut {
                line = cut;
            }
            let band = if line.antialiased {
                egui::Rect::from_min_max(
                    egui::pos2(line.left, line.top),
                    egui::pos2(line.right, line.top + line.height),
                )
            } else {
                let (Some(rows), Some(columns)) = (line.aliased_rows(), line.aliased_columns())
                else {
                    continue;
                };
                // a band's whole device pixels lie far inside f32's exact integers
                #[allow(clippy::cast_precision_loss, reason = "whole device pixels")]
                let [x0, y0, x1, y1] =
                    [columns.start, rows.start, columns.end, rows.end].map(|v| v as f32);
                egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
            };
            if !band.is_positive() {
                continue;
            }
            let rect = egui::Rect::from_min_max(
                egui::pos2(band.min.x / ppp, band.min.y / ppp),
                egui::pos2(band.max.x / ppp, band.max.y / ppp),
            );
            ui.painter().add(
                egui::epaint::RectShape::filled(rect, egui::CornerRadius::ZERO, colour)
                    .with_round_to_pixels(false),
            );
        }
    }

    /// egui's own underline under each of the characters `marks` of `shown`, the label's text
    /// without its marks, the galley's `row` painted at `pos` in `colour`: as epaint's
    /// `add_row_hline` lays an underlined section's (`epaint::text::text_layout`), a line of one
    /// point from the first marked glyph's place to the last one's advance, at the first one's
    /// face's bottom, its centre on a device pixel's, the galley moved to whole device pixels as
    /// the tessellator moves it.
    fn own_underline(
        ui: &egui::Ui,
        (pos, colour): (egui::Pos2, egui::Color32),
        row: &egui::epaint::text::PlacedRow,
        shown: &str,
        marks: Vec<std::ops::Range<usize>>,
    ) {
        let ppp = ui.ctx().pixels_per_point();
        let whole = |v: f32| (v * ppp).round() / ppp;
        let corner = egui::vec2(whole(pos.x), whole(pos.y));
        let stroke = egui::Stroke::new(1.0, colour);
        for range in marks {
            let (Some(from), Some(count)) = (
                shown.get(..range.start).map(|s| s.chars().count()),
                shown.get(range.clone()).map(|s| s.chars().count()),
            ) else {
                continue;
            };
            let glyphs = row
                .row
                .glyphs
                .get(from..from.saturating_add(count))
                .unwrap_or_default();
            let (Some(head), Some(tail)) = (glyphs.first(), glyphs.last()) else {
                continue;
            };
            let mut y = corner.y + row.pos.y + head.font_rect().bottom();
            stroke.round_center_to_pixel(ppp, &mut y);
            let x = corner.x + row.pos.x;
            ui.painter().line_segment(
                [
                    egui::pos2(x + head.pos.x, y),
                    egui::pos2(x + tail.max_x(), y),
                ],
                stroke,
            );
        }
    }
}

/// Where a label's line is cut ([`Marked::underline`] and its kin).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    /// At the label's rect, where the mark kerns (K670).
    Label,
    /// At the label's rect, where the mark kerns, its glyphs too (K709).
    LabelAndGlyphs,
    /// At this push button's rect less 2 logical pixels on each side (K708).
    PushButton(egui::Rect),
}

/// Whether `painted` is `galley` as laid: the same job, a control kept in its stated line laying
/// a copy of the galley (`contained::Room::add`).
fn same_text(painted: &Arc<egui::Galley>, galley: &Arc<egui::Galley>) -> bool {
    Arc::ptr_eq(&painted.job, &galley.job)
}

/// Cuts the text `galley` was painted as in `ui`'s layer since `first` at `end`, its glyphs drawn
/// up to it only (K709).
fn clip_glyphs(ui: &egui::Ui, first: ShapeIdx, galley: &Arc<egui::Galley>, end: f32) {
    let layer = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        for at in first.0..list.next_idx().0 {
            list.mutate_shape(ShapeIdx(at), |clipped| {
                let ours = matches!(
                    &clipped.shape,
                    egui::Shape::Text(t) if same_text(&t.galley, galley)
                );
                if ours {
                    clipped.clip_rect.max.x = clipped.clip_rect.max.x.min(end);
                }
            });
        }
    });
}

/// Whether the theme `r` gives labels mnemonic keys (`fonts::mnemonic_keys_active`): under a
/// mode it states, none where it states none.
pub(super) fn keys(r: &ResolvedTheme) -> bool {
    fonts::mnemonic_keys_active(r.typography.mnemonic_underline)
}

/// Whether the mnemonic's line shows in `ui` under the theme `r`: by its mode and Alt held
/// (`fonts::mnemonic_line_shown`; K593: on the titles and an open menu's entries alike), for
/// `typography.mnemonic_delay_ms` where the theme states it (GN-84.14), a pass asked for at the
/// end of that time.
pub(crate) fn line_shown(ui: &egui::Ui, r: &ResolvedTheme) -> bool {
    let mode = r.typography.mnemonic_underline;
    let alt = ui.input(|i| i.modifiers.alt);
    let waits = r.typography.mnemonic_delay_ms.filter(|_| {
        alt && fonts::mnemonic_line_shown(mode, true) && !fonts::mnemonic_line_shown(mode, false)
    });
    let Some(ms) = waits else {
        return fonts::mnemonic_line_shown(mode, alt);
    };
    let now = ui.input(|i| i.time);
    let since = alt_since(ui.ctx()).unwrap_or(now);
    let due = since + Duration::from_millis(u64::from(ms)).as_secs_f64();
    if now < due {
        ui.ctx().request_repaint_after_secs((due - now) as f32);
    }
    now >= due
}

/// When the Alt held in this pass went down in the window of `ctx`, as its passes saw it; `None`
/// where it is up. Kept from pass to pass, and begun by [`MnemonicKeys`] as the pass begins, so
/// that a label first laid while Alt is held waits for no time of its own.
fn alt_since(ctx: &egui::Context) -> Option<f64> {
    let key = Id::unique((
        "native_theme_egui_widgets::menu::mnemonic::alt_since",
        ctx.viewport_id(),
    ));
    let (alt, now) = ctx.input(|i| (i.modifiers.alt, i.time));
    ctx.data_mut(|d| {
        if alt {
            Some(*d.get_temp_mut_or_insert_with(key, || now))
        } else {
            d.remove::<f64>(key);
            None
        }
    })
}

/// An item of a menu or a title of a bar, as the keys see it: its id (a row's, a title's menu's),
/// its mark and state, and whether its label opted in.
#[derive(Clone, Copy, Debug)]
struct Kept {
    id: Id,
    item: MnemonicItem,
    opted: bool,
}

/// The items each menu and each bar of a viewport laid in a pass and in the one before, by the
/// menu's or the bar's id, and which of them are bars.
#[derive(Clone, Debug, Default)]
struct Laid {
    pass: u64,
    this: Pass,
    /// The pass `last` was laid in.
    last_pass: u64,
    last: Pass,
}

/// What [`Laid`] keeps of one pass: the bars disabled whole among them.
#[derive(Clone, Debug, Default)]
struct Pass {
    items: HashMap<Id, Vec<Kept>>,
    bars: Vec<Id>,
    disabled: Vec<Id>,
}

/// Where [`Laid`] is kept: one per viewport, as egui counts passes per viewport
/// (`Context::cumulative_pass_nr`).
fn laid_key(viewport: egui::ViewportId) -> Id {
    Id::unique(("native_theme_egui_widgets::menu::mnemonic::laid", viewport))
}

/// Records that the menu `holder` lays the item `id` in this pass, marking `mark` where its
/// label opted in (`Some`), enabled or not, opening a menu that holds entries or not.
pub(super) fn lay(
    ctx: &egui::Context,
    holder: Id,
    id: Id,
    mark: Option<Option<char>>,
    shape: (bool, bool),
) {
    lay_in(ctx, (holder, None), id, mark, shape);
}

/// Whether the bar a title is added to in `ui` is disabled whole: `ui` is the bar's own and
/// disabled. A title disabled in a `Ui` of its own inside the bar is that title's state alone.
pub(super) fn bar_off(ui: &egui::Ui) -> bool {
    let own = ui.stack().unique_id == egui::containers::menu::find_menu_root(ui).unique_id;
    own && !ui.is_enabled()
}

/// [`lay`] for the bar `bar`'s title `id`, the bar disabled whole where `off` ([`bar_off`]).
pub(super) fn lay_title(
    ctx: &egui::Context,
    (bar, off): (Id, bool),
    id: Id,
    mark: Option<Option<char>>,
    shape: (bool, bool),
) {
    lay_in(ctx, (bar, Some(off)), id, mark, shape);
}

/// Records the item `id` of `holder`, a bar where `bar_off` is `Some` (disabled whole where it
/// is `true`). A bar hidden (not laid) or disabled whole takes no key ([`before`]), so no press
/// moves a letter's turn meanwhile (K692, K693) and the turns are kept through it as they were,
/// as Qt keeps a turn taken before the hide or the disable (probe Q29, K733).
fn lay_in(
    ctx: &egui::Context,
    (holder, bar_off): (Id, Option<bool>),
    id: Id,
    mark: Option<Option<char>>,
    (enabled, entries): (bool, bool),
) {
    if mark.is_some() {
        hook(ctx);
    }
    let pass = ctx.cumulative_pass_nr();
    let key = laid_key(ctx.viewport_id());
    ctx.data_mut(|d| {
        let laid = d.get_temp_mut_or_default::<Laid>(key);
        if laid.pass != pass {
            laid.last_pass = laid.pass;
            laid.pass = pass;
            laid.last = std::mem::take(&mut laid.this);
        }
        if let Some(off) = bar_off {
            if !laid.this.bars.contains(&holder) {
                laid.this.bars.push(holder);
            }
            if off && !laid.this.disabled.contains(&holder) {
                laid.this.disabled.push(holder);
            }
        }
        let items = laid.this.items.entry(holder).or_default();
        if !items.iter().any(|kept| kept.id == id) {
            items.push(Kept {
                id,
                item: MnemonicItem::new(mark.flatten(), enabled, entries),
                opted: mark.is_some(),
            });
        }
    });
}

/// What every menu and bar of the viewport laid in the last pass before this one that laid any.
fn before(ctx: &egui::Context) -> Pass {
    let (pass, key) = (ctx.cumulative_pass_nr(), laid_key(ctx.viewport_id()));
    let laid = ctx.data(|d| d.get_temp::<Laid>(key)).unwrap_or_default();
    let mut before = if laid.pass == pass {
        laid.last
    } else {
        laid.this
    };
    // a bar disabled whole hands the keys no titles: its letters go on (K689, K690), not used
    // up as a disabled title's are
    for bar in &before.disabled {
        before.items.remove(bar);
    }
    before
}

/// The items `holder` laid in the pass before, where one of them opted in.
fn laid_before(ctx: &egui::Context, holder: Id) -> Option<Vec<Kept>> {
    let items = before(ctx).items.remove(&holder)?;
    items.iter().any(|kept| kept.opted).then_some(items)
}

/// The bar of the window `viewport` as it laid its titles in the pass just before its pass
/// `pass`, and the titles, each by its id ([`Kept::id`]): the first bar laid there one of whose
/// titles opted in. None where no bar was laid in that pass, a hidden one, or only bars disabled
/// whole (K688 to K690), whose titles take no letter.
fn window_titles(
    ctx: &egui::Context,
    (viewport, pass): (egui::ViewportId, u64),
) -> Option<(Id, Vec<(Id, MnemonicItem)>)> {
    let key = laid_key(viewport);
    let laid = ctx.data(|d| d.get_temp::<Laid>(key)).unwrap_or_default();
    let (at, mut before) = if laid.pass == pass {
        (laid.last_pass, laid.last)
    } else {
        (laid.pass, laid.this)
    };
    if at.saturating_add(1) != pass {
        return None;
    }
    for bar in &before.disabled {
        before.items.remove(bar);
    }
    before.bars.iter().find_map(|bar| {
        let titles = before.items.get(bar)?;
        let opted = titles.iter().any(|kept| kept.opted);
        opted.then(|| {
            (
                *bar,
                titles.iter().map(|kept| (kept.id, kept.item)).collect(),
            )
        })
    })
}

/// The titles an open menu `menu` hands Alt and a letter to, as their bar laid them in the pass
/// before: the bar's whose title opened `menu` or the menu it was opened from (a submenu, K642),
/// else, for a context menu, the viewport's bar's (K643: Alt and a title's letter is used up
/// there); none where the viewport lays no bar, or several and none opened `menu`.
fn titles_of(ctx: &egui::Context, menu: Id) -> Vec<MnemonicItem> {
    let mut laid = before(ctx);
    let owner = laid
        .bars
        .iter()
        .find(|bar| {
            laid.items.get(bar).is_some_and(|titles| {
                titles
                    .iter()
                    .any(|kept| super::current::chain(ctx, kept.id).contains(&menu))
            })
        })
        .copied();
    let bar = owner.or(match laid.bars.as_slice() {
        [only] => Some(*only),
        _ => None,
    });
    bar.and_then(|bar| laid.items.remove(&bar))
        .map(|titles| titles.iter().map(|kept| kept.item).collect())
        .unwrap_or_default()
}

/// The character the first key of this pass types and the modifiers held, as the mnemonics see
/// it (`MnemonicKey::Char`); none where Ctrl, Cmd or Meta is held (not measured as mnemonics).
fn typed(ui: &egui::Ui) -> Option<(MnemonicKey, char)> {
    ui.input(|i| {
        let m = i.modifiers;
        if m.ctrl || m.command || m.mac_cmd {
            return None;
        }
        let ch = i.events.iter().find_map(|event| match event {
            egui::Event::Text(text) => text.chars().next(),
            _ => None,
        })?;
        Some((
            MnemonicKey::Char {
                ch,
                alt: m.alt,
                shift: m.shift,
            },
            ch,
        ))
    })
}

/// [`typed`] for the events of a window's input before its pass, `modifiers` held before them:
/// the modifiers as egui's pass will hold them once it has read the events
/// (`InputState::begin_pass`: a change of the modifiers, a window losing the focus clearing
/// them).
fn typed_in(modifiers: egui::Modifiers, events: &[egui::Event]) -> Option<(MnemonicKey, char)> {
    let m = events.iter().fold(modifiers, |held, event| match event {
        egui::Event::ModifiersChanged(now) => *now,
        egui::Event::WindowFocused(false) => egui::Modifiers::default(),
        _ => held,
    });
    if m.ctrl || m.command || m.mac_cmd {
        return None;
    }
    let ch = events.iter().find_map(|event| match event {
        egui::Event::Text(text) => text.chars().next(),
        _ => None,
    })?;
    Some((
        MnemonicKey::Char {
            ch,
            alt: m.alt,
            shift: m.shift,
        },
        ch,
    ))
}

/// Takes the key that typed `ch` from the pass's input: its text and its key press.
fn take(ui: &egui::Ui, ch: char) {
    ui.input_mut(|i| take_from(&mut i.events, ch));
}

/// Takes the key that typed `ch` from `events`: its text and its key press.
fn take_from(events: &mut Vec<egui::Event>, ch: char) {
    let key = egui::Key::from_name(&ch.to_uppercase().to_string());
    let (mut text_taken, mut key_taken) = (false, false);
    events.retain(|event| match event {
        egui::Event::Text(text) if !text_taken && text.starts_with(ch) => {
            text_taken = true;
            false
        }
        egui::Event::Key {
            key: pressed,
            pressed: true,
            ..
        } if !key_taken && Some(*pressed) == key => {
            key_taken = true;
            false
        }
        _ => true,
    });
}

/// A window's own shortcut on Alt and a letter, as Qt's `QShortcut` of the window, handed to the
/// window's menu bar ([`alt_shortcuts`]) so that it shares its letter with the bar's titles as
/// KDE's Qt shares it (kde-more.md K691, K696 to K700).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltShortcut {
    /// The letter pressed with Alt.
    pub letter: char,
    /// Whether the shortcut is enabled: a disabled one leaves a tie with one other owner of its
    /// letter (K700).
    pub enabled: bool,
}

impl AltShortcut {
    /// The shortcut on Alt and `letter`, enabled or not.
    #[must_use]
    pub fn new(letter: char, enabled: bool) -> Self {
        Self { letter, enabled }
    }
}

/// What the window's menu bar did with a press of Alt and an [`AltShortcut`]'s letter
/// ([`alt_shortcut_press`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShortcutPress {
    /// The shortcut at this index of the list handed in is activated, as Qt's `activated`: no
    /// title or other shortcut marks its letter (K688, K690).
    Activated(usize),
    /// The shortcut at this index is told the key is ambiguous, as Qt's `activatedAmbiguously`,
    /// not activated: on its turn where a title or another shortcut shares its letter (K691,
    /// K696 to K699).
    Ambiguous(usize),
}

/// The shortcuts handed in for a pass of one window.
#[derive(Clone)]
struct Handed {
    pass: u64,
    shortcuts: Vec<AltShortcut>,
}

/// What the bar did with a shortcut in a pass of one window.
#[derive(Clone, Copy)]
struct Pressed {
    pass: u64,
    press: ShortcutPress,
}

/// The key of the shortcuts handed in for `viewport`'s pass.
fn handed_key(viewport: egui::ViewportId) -> Id {
    Id::unique(("native_theme_egui_widgets::menu::alt_shortcuts", viewport))
}

/// The key of what the bar did with a shortcut in `viewport`'s pass.
fn pressed_key(viewport: egui::ViewportId) -> Id {
    Id::unique((
        "native_theme_egui_widgets::menu::alt_shortcut_press",
        viewport,
    ))
}

/// Hands the window's own Alt and letter shortcuts, `shortcuts`, to its menu bar and its controls
/// read with mnemonics (`Button::mnemonic` and its kin): call it each pass, and test the
/// shortcuts after the bar's titles and those controls as the application tests a key. The list
/// handed in a pass is the one the next pass's key reaches, as the bar's titles and the controls
/// laid in a pass are, and [`alt_shortcut_press`]'s index is into it. Where the installed theme
/// gives labels their letters and every menu is closed, a shortcut whose letter a control, a
/// title of the bar or another shortcut marks takes its turn among them, the shortcuts' turns
/// after the controls' and before the titles', and a shortcut alone on its letter is activated:
/// the window takes the key from the pass's input before any widget sees it, so the
/// application's own test does not see it, and says what it did ([`alt_shortcut_press`])
/// (kde-more.md K688, K690, K691, K696 to K700). A press the window does not take, where the
/// theme gives no letters, no title or control read with mnemonics is shown, a modal dialog
/// stands over the window (K622, K625) or a popup is open, is left in the input for the
/// application's test, but for a menu's: its own keys take the letter (K694), and no test sees it
/// (K1300).
pub fn alt_shortcuts(ctx: &egui::Context, shortcuts: &[AltShortcut]) {
    let key = handed_key(ctx.viewport_id());
    let pass = ctx.cumulative_pass_nr();
    let handed = Handed {
        pass,
        shortcuts: shortcuts.to_vec(),
    };
    ctx.data_mut(|d| d.insert_temp(key, handed));
}

/// What the window did in this pass with a press of a shortcut handed to it ([`alt_shortcuts`]);
/// `None` where it took no press for one. Read it after the bar's titles and the controls read
/// with mnemonics.
#[must_use]
pub fn alt_shortcut_press(ctx: &egui::Context) -> Option<ShortcutPress> {
    let key = pressed_key(ctx.viewport_id());
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<Pressed>(key))
        .filter(|pressed| pressed.pass == pass)
        .map(|pressed| pressed.press)
}

/// The shortcuts handed in for the window `viewport` in the pass just before its pass `pass`
/// ([`alt_shortcuts`]).
fn handed(ctx: &egui::Context, (viewport, pass): (egui::ViewportId, u64)) -> Vec<AltShortcut> {
    let key = handed_key(viewport);
    ctx.data(|d| d.get_temp::<Handed>(key))
        .filter(|handed| handed.pass.saturating_add(1) == pass)
        .map(|handed| handed.shortcuts)
        .unwrap_or_default()
}

/// What each letter's last press in a tie went to ([`Last`]), kept for the letter's next press:
/// one for the context, as Qt keeps the cycle's place for the process, across windows (K605),
/// another letter between leaving it.
fn last_key() -> Id {
    Id::unique("native_theme_egui_widgets::menu::mnemonic::last")
}

/// What a letter's last press in a tie went to ([`last_key`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    /// The control laid as this id ([`offer`]).
    Control(Id),
    /// The shortcut at this index of those handed in ([`alt_shortcuts`]).
    Shortcut(usize),
    /// The bar's title of this id ([`Kept::id`]).
    Title(Id),
}

/// A control laid with a mnemonic in a pass ([`offer`]): its id, its layer and what the keys see
/// of it.
#[derive(Clone, Copy, Debug)]
struct Offer {
    id: Id,
    layer: egui::LayerId,
    control: MnemonicControl,
}

/// The controls a viewport laid with mnemonics in a pass and in the one before, each list with
/// the pass it was laid in.
#[derive(Clone, Debug, Default)]
struct Offers {
    pass: u64,
    this: Vec<Offer>,
    last_pass: u64,
    last: Vec<Offer>,
}

/// Where [`Offers`] is kept: one per viewport, as egui counts passes per viewport.
fn offers_key(viewport: egui::ViewportId) -> Id {
    Id::unique((
        "native_theme_egui_widgets::menu::mnemonic::offers",
        viewport,
    ))
}

/// Records that the control `id` is laid in `ui` in this pass, its label marking `mark`, enabled
/// or not, of `kind`, shown where `ui` is visible: the window's key of the next pass reaches it
/// ([`window_key`]). A control not laid in a pass is hidden for the next one's key, which it
/// neither takes nor shares, as Qt's control on a tab not shown (K624); a disabled one takes none
/// and leaves every tie (K623).
pub(crate) fn offer(
    ui: &egui::Ui,
    id: Id,
    (mark, enabled): (Option<char>, bool),
    kind: MnemonicControlKind,
) {
    let ctx = ui.ctx();
    hook(ctx);
    let (pass, key) = (ctx.cumulative_pass_nr(), offers_key(ctx.viewport_id()));
    let offer = Offer {
        id,
        layer: ui.layer_id(),
        control: MnemonicControl::new(mark, enabled, ui.is_visible(), kind),
    };
    ctx.data_mut(|d| {
        let offers = d.get_temp_mut_or_default::<Offers>(key);
        if offers.pass != pass {
            offers.last_pass = offers.pass;
            offers.pass = pass;
            offers.last = std::mem::take(&mut offers.this);
        }
        if !offers.this.iter().any(|laid| laid.id == id) {
            offers.this.push(offer);
        }
    });
}

/// The controls the window `viewport` laid with mnemonics in the pass just before its pass
/// `pass`, in the order they were laid, which a tie takes its turns in (K621: Qt's order of
/// making, the layout's in every probe, K660); none where that pass laid none.
fn offered_before(ctx: &egui::Context, (viewport, pass): (egui::ViewportId, u64)) -> Vec<Offer> {
    let key = offers_key(viewport);
    let offers = ctx.data(|d| d.get_temp::<Offers>(key)).unwrap_or_default();
    let (at, before) = if offers.pass == pass {
        (offers.last_pass, offers.last)
    } else {
        (offers.pass, offers.this)
    };
    if at.saturating_add(1) == pass {
        before
    } else {
        Vec::new()
    }
}

/// What the window's key of a pass does ([`window_key`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Went {
    /// The control laid as this id takes this effect.
    Control(Id, MnemonicEffect),
    /// The bar `bar`'s title `title`: its menu opens (`Some(true)`), it is lit with no menu
    /// (`Some(false)`), or, disabled, it takes the press and nothing shows (`None`).
    Title {
        bar: Id,
        title: Id,
        opens: Option<bool>,
    },
    /// The key is taken and nothing changes here: a shortcut handed in, answered through
    /// [`alt_shortcut_press`], or a press the core uses up.
    Nothing,
}

/// The window's answer to a pass's key, worked out before the pass ([`MnemonicKeys`]), and
/// whether a title of the bar it went to applied it ([`claim`]).
#[derive(Clone, Copy, Debug, Default)]
struct Answered {
    pass: u64,
    went: Option<Went>,
    applied: bool,
}

/// Where [`Answered`] is kept: one per viewport.
fn answered_key(viewport: egui::ViewportId) -> Id {
    Id::unique((
        "native_theme_egui_widgets::menu::mnemonic::answered",
        viewport,
    ))
}

/// The plugin that answers a window's Alt and letter before its pass begins, so that no widget
/// sees a key a mnemonic takes, a focused text field laid before the control included (K616,
/// K626: Qt's field gets no letter a mnemonic took, and gets one none took). Registered by the
/// first title, entry or control read with mnemonics that is laid ([`hook`]); it reads what the
/// window laid in the pass before, as the keys always have.
#[derive(Debug, Default)]
pub(crate) struct MnemonicKeys {
    /// The window whose pass is ending: its end ([`egui::Plugin::on_end_pass`]) comes before
    /// egui's memory ends the pass, its output ([`egui::Plugin::output_hook`]) after.
    ending: Option<(egui::ViewportId, (bool, Option<egui::LayerId>))>,
    /// The window whose pass ended last: egui's memory outside a pass is that window's.
    ended_last: Option<egui::ViewportId>,
    /// Whether a popup was open and the modal layer, as each window's last pass ended them.
    ended: HashMap<egui::ViewportId, (bool, Option<egui::LayerId>)>,
}

impl egui::Plugin for MnemonicKeys {
    fn debug_name(&self) -> &'static str {
        "native-theme-egui-widgets::mnemonics"
    }

    /// Keeps since when Alt is held ([`line_shown`]), in a pass that lays no label too.
    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let _ = alt_since(ui.ctx());
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let read = (
            egui::Popup::is_any_open(ctx),
            ctx.memory(|m| m.top_modal_layer()),
        );
        self.ending = Some((ctx.viewport_id(), read));
    }

    /// After egui's memory ended the window's pass, which takes this pass's modal layer as the
    /// top one (`Memory::end_pass`): its state as the window's next pass begins, so that another
    /// window's pass between does not leave it a pass old. A window shown inside another's pass
    /// (`Context::show_viewport_immediate`) hands egui's memory back to that one as its pass
    /// ends, before this hook: its state is then the one read as its pass ended, a pass old.
    fn output_hook(&mut self, ctx: &egui::Context, _: &mut egui::FullOutput) {
        let Some((viewport, at_end)) = self.ending.take() else {
            return;
        };
        if ctx.viewport_id() == viewport {
            let open = egui::Popup::is_any_open(ctx);
            let modal = ctx.memory(|m| m.top_modal_layer());
            self.ended_last = Some(viewport);
            self.ended.insert(viewport, (open, modal));
        } else {
            self.ended.insert(viewport, at_end);
        }
    }

    /// The window's answer to the pass's key ([`answer`]), kept for the pass, the key taken from
    /// the pass's input where it reached something. Whether a popup is open and the modal layer
    /// are egui's memory's where the pass that ended last was this window's (egui's own
    /// `Memory::top_modal_layer`, the pass before's); else as this window's last pass ended.
    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let viewport = input.viewport_id;
        // no pass ended since the plugin was registered: egui's memory is still the window's
        // whose pass registered it
        let around = if self.ended_last.is_none_or(|last| last == viewport) {
            let open = egui::Popup::is_any_open(ctx);
            (open, ctx.memory(|m| m.top_modal_layer()))
        } else {
            self.ended.get(&viewport).copied().unwrap_or((false, None))
        };
        let pass = ctx.cumulative_pass_nr_for(viewport);
        let went = answer(ctx, input, (viewport, pass), around);
        let answered = Answered {
            pass,
            went,
            applied: false,
        };
        ctx.data_mut(|d| d.insert_temp(answered_key(viewport), answered));
    }
}

/// Registers [`MnemonicKeys`] on `ctx`, where it is not yet, so that no application registers it
/// by hand: it answers from the next pass on, a key of the pass the first control with a
/// mnemonic is laid in reaching no control, none being laid before it.
fn hook(ctx: &egui::Context) {
    let _ = ctx.plugin_or_default::<MnemonicKeys>();
}

/// What the key of this pass does to the window whose menus are all closed (core's
/// `fonts::mnemonic_in_window`, K616 to K626, K644, K647 to K700), worked out before the pass
/// ([`MnemonicKeys`]) and kept for it: the controls as they were laid in the pass before
/// ([`offer`]), the bar's titles ([`window_titles`]) and the shortcuts handed in then
/// ([`alt_shortcuts`]).
///
/// Alt and a letter one enabled, shown control marks gives it its effect alone: a button clicked,
/// the focus kept (K616), a check box toggled and focused (K617), a radio button checked and
/// focused, or focused where checked (K618). Controls sharing it take turns in the order they
/// were laid, each only focused (K621), the controls before the shortcuts and the titles (K622,
/// K691); a disabled control neither reacts nor counts (K623), nor one not laid (K624). A title's
/// turn opens its menu, its first enabled entry active (K590, K599, K655), or lights a title whose
/// menu holds no entries (K653); a disabled title takes the press and its turn and opens nothing
/// (K609, K680, K681). The turn a tie took is kept for the letter's next press (K605, K621,
/// K654); a press one owner took alone moves no turn, so the presses made while a bar was hidden
/// or disabled are no tie's turns (K692, K693) and a turn taken before them survives (K733).
///
/// The key is taken from the pass's input, before any widget sees it, where it reached
/// something. `None`, the key going on, where the theme gives no keys, the key is no Alt and
/// letter (K616, K625: nor Alt and Shift with one), a menu or a popup is open (its own keys,
/// K605, K643), or nothing marks the letter; under a modal dialog only the dialog's own controls
/// take a letter, and no title (K622, K625).
pub(crate) fn window_key(ctx: &egui::Context) -> Option<Went> {
    let (pass, key) = (ctx.cumulative_pass_nr(), answered_key(ctx.viewport_id()));
    ctx.data(|d| d.get_temp::<Answered>(key))
        .filter(|answered| answered.pass == pass)
        .and_then(|answered| answered.went)
}

/// Whether this pass's answer ([`window_key`]) is still to be applied by a title of its bar:
/// `true` once, for the first title that asks.
fn claim(ctx: &egui::Context) -> bool {
    let (pass, key) = (ctx.cumulative_pass_nr(), answered_key(ctx.viewport_id()));
    ctx.data_mut(|d| {
        let answered = d.get_temp_mut_or_default::<Answered>(key);
        let unapplied = answered.pass == pass && !answered.applied;
        if unapplied {
            answered.applied = true;
        }
        unapplied
    })
}

/// The effect the window's key of this pass ([`window_key`]) has on the control `id`, laid with
/// a mnemonic in `ui`; `None` where it reaches another or none.
pub(crate) fn control_key(ui: &egui::Ui, id: Id) -> Option<MnemonicEffect> {
    match window_key(ui.ctx())? {
        Went::Control(to, effect) if to == id => Some(effect),
        _ => None,
    }
}

/// [`window_key`]'s answer for the pass `pass` of the window `viewport`, worked out from its
/// `input` before the pass, a popup open or not and the modal layer as `around` holds them, the
/// key taken from `input` where it reached something.
fn answer(
    ctx: &egui::Context,
    input: &mut egui::RawInput,
    (viewport, pass): (egui::ViewportId, u64),
    (popup_open, modal): (bool, Option<egui::LayerId>),
) -> Option<Went> {
    let held = ctx.input_for(viewport, |i| i.modifiers);
    let (key, ch) = typed_in(held, &input.events)?;
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    // the mode is the theme's, whichever scheme and window state it is drawn in
    if !keys(atlas.resolved_for(ctx.theme())?) {
        return None;
    }
    if !matches!(
        key,
        MnemonicKey::Char {
            alt: true,
            shift: false,
            ..
        }
    ) {
        // a letter without Alt, or with Alt and Shift, goes on whatever the window holds (K616,
        // K625, K626)
        return None;
    }
    if popup_open {
        // a menu is open, the bar's or a context menu: its own keys (K605: Alt and a title's
        // letter does nothing there; K643)
        return None;
    }
    // a dialog over the window has no bar, and the window's bar under it takes no letter (K622,
    // K625): the dialog's own controls alone take one
    let mut offers = offered_before(ctx, (viewport, pass));
    offers.retain(|offer| modal.is_none_or(|modal| offer.layer == modal));
    let bar = window_titles(ctx, (viewport, pass)).filter(|_| modal.is_none());
    if offers.is_empty() && bar.is_none() {
        return None;
    }
    let titles: Vec<(Id, MnemonicItem)> = bar
        .as_ref()
        .map(|(_, titles)| titles.clone())
        .unwrap_or_default();
    let shortcuts = if modal.is_none() {
        handed(ctx, (viewport, pass))
    } else {
        Vec::new()
    };
    let mut controls: Vec<MnemonicControl> = offers.iter().map(|offer| offer.control).collect();
    // the window's own shortcuts handed in for the pass ([`alt_shortcuts`]), each a member of
    // its letter's tie, their turns after the controls' and before the titles' (K691, K696 to
    // K700)
    controls.extend(shortcuts.iter().map(|shortcut| {
        MnemonicControl::new(
            Some(shortcut.letter),
            shortcut.enabled,
            true,
            MnemonicControlKind::Shortcut,
        )
    }));
    let items: Vec<MnemonicItem> = titles.iter().map(|(_, item)| *item).collect();
    let letter: String = ch.to_lowercase().collect();
    let kept = ctx.data(|d| d.get_temp::<HashMap<String, Last>>(last_key()));
    let last = kept
        .and_then(|kept| kept.get(&letter).copied())
        .and_then(|last| match last {
            Last::Control(id) => offers
                .iter()
                .position(|offer| offer.id == id)
                .map(MnemonicTarget::Control),
            Last::Shortcut(nth) => (nth < shortcuts.len())
                .then(|| MnemonicTarget::Control(offers.len().saturating_add(nth))),
            Last::Title(id) => titles
                .iter()
                .position(|(title, _)| *title == id)
                .map(MnemonicTarget::Title),
        });
    let mut action = fonts::mnemonic_in_window(&controls, &items, key, last);
    if action.is_none() && last.is_some() {
        // a place none of the letter's sharers now holds, which the core answers `None`: asked
        // again without it, as at the letter's first press
        action = fonts::mnemonic_in_window(&controls, &items, key, None);
    }
    // whether several share the letter, as the core counts its owners: the enabled, shown
    // controls and every title marking it
    let marks =
        |mark: Option<char>| mark.is_some_and(|mark| mark.to_lowercase().eq(ch.to_lowercase()));
    let owning = controls
        .iter()
        .filter(|control| control.enabled && control.shown && marks(control.mark))
        .count();
    let titled = items.iter().filter(|item| marks(item.mark)).count();
    let tie = owning.saturating_add(titled) > 1;
    let keep = |went: Last| {
        if tie {
            ctx.data_mut(|d| {
                d.get_temp_mut_or_default::<HashMap<String, Last>>(last_key())
                    .insert(letter.clone(), went);
            });
        }
    };
    let to_title = |at: usize, opens: Option<bool>| {
        let (bar, _) = bar.as_ref()?;
        let (title, _) = titles.get(at)?;
        keep(Last::Title(*title));
        Some(Went::Title {
            bar: *bar,
            title: *title,
            opens,
        })
    };
    let went = match action? {
        MnemonicAction::Control(at, effect) => match offers.get(at) {
            Some(offer) => {
                keep(Last::Control(offer.id));
                Went::Control(offer.id, effect)
            }
            None => {
                let nth = at.checked_sub(offers.len())?;
                let press = match effect {
                    MnemonicEffect::Activate => ShortcutPress::Activated(nth),
                    MnemonicEffect::ActivateAmbiguously => ShortcutPress::Ambiguous(nth),
                    _ => return None,
                };
                keep(Last::Shortcut(nth));
                let pressed = Pressed { pass, press };
                let key = pressed_key(viewport);
                ctx.data_mut(|d| d.insert_temp(key, pressed));
                Went::Nothing
            }
        },
        MnemonicAction::OpenTitle(at) => to_title(at, Some(true))?,
        MnemonicAction::LightTitle(at) => to_title(at, Some(false))?,
        MnemonicAction::DisabledTitle(at) => to_title(at, None)?,
        MnemonicAction::Nothing => Went::Nothing,
        _ => return None,
    };
    take_from(&mut input.events, ch);
    Some(went)
}

/// The key of this pass on the bar `on` whose menus are all closed, as the window answers it
/// ([`window_key`]): where it went to one of this bar's titles, the first of them laid in the
/// pass opens that title's menu the bar's own way ([`Bar::open`]), or lights it where its menu
/// holds no entries, the focus where it was and the bar taking no key (K653), or, for a disabled
/// title, does nothing (K609, K680, K681); a lit title with no entries leaves the bar closed, so
/// the keys act so then too (K610).
pub(super) fn bar_keys(ui: &egui::Ui, on: Bar) {
    let Some(Went::Title { bar, title, opens }) = window_key(ui.ctx()) else {
        return;
    };
    if bar != on.id() || !claim(ui.ctx()) {
        return;
    }
    match opens {
        Some(true) => on.open(ui, title),
        Some(false) => {
            // lit as a click lights it, the focus where it was, the bar taking no key (K653)
            on.set_lit(ui, Some((title, false)));
            ui.ctx().request_repaint();
        }
        // a disabled title takes the press and its turn, and opens nothing (K609, K680, K681)
        None => {}
    }
}

/// Whether `menu` is a bar's menu or one opened from it: the menu of a title a bar laid in the
/// pass before, or a submenu opened from one; else a context menu or one opened from it.
fn from_bar(ctx: &egui::Context, menu: Id) -> bool {
    let laid = before(ctx);
    laid.bars
        .iter()
        .filter_map(|bar| laid.items.get(bar))
        .flatten()
        .any(|title| super::current::chain(ctx, title.id).contains(&menu))
}

/// What a key of this pass does in the open menu `menu`, its active row `active` (the focused
/// one), under the theme `r` (`fonts::mnemonic_in_open_menu` in a bar's menu and the menus
/// opened from it, `fonts::mnemonic_in_context_menu` in a context menu and its submenus; K580,
/// K591, K605 to K608, K642, K643): the row it triggers, opens or makes active, and that it is
/// taken; `None` where no row opted in, the theme gives no keys or the key goes on. A key a
/// bar's menu passes on (`PassOn`) reaches no shortcut and no focused widget (K682: the field
/// stays empty; K694: the window's shortcut is not activated): egui's input carries both, so the
/// key is used up, and a plain key handler of the window, which Qt's key press reaches, does not
/// see it (limits.md).
pub(super) fn menu_key(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    menu: Id,
    active: Option<Id>,
) -> Option<MenuMove> {
    if !keys(r) {
        return None;
    }
    let rows = laid_before(ui.ctx(), menu)?;
    let (key, ch) = typed(ui)?;
    let items: Vec<MnemonicItem> = rows.iter().map(|kept| kept.item).collect();
    let titles = titles_of(ui.ctx(), menu);
    let active = active.and_then(|id| rows.iter().position(|kept| kept.id == id));
    let row = |at: usize| rows.get(at).map(|kept| kept.id);
    let answer = if from_bar(ui.ctx(), menu) {
        fonts::mnemonic_in_open_menu(&items, &titles, active, key)
    } else {
        fonts::mnemonic_in_context_menu(&items, &titles, active, key)
    };
    let moved = match answer? {
        // a key passed on reaches no shortcut and no focused widget (K682, K694); egui hands
        // the application's shortcuts and key handlers the same input, so it is used up there
        MnemonicAction::Nothing | MnemonicAction::PassOn => MenuMove::Nothing,
        MnemonicAction::Trigger(at) => MenuMove::Trigger(row(at)?),
        MnemonicAction::OpenSubmenu(at) => MenuMove::OpenSubmenu(row(at)?),
        MnemonicAction::Activate(at) => MenuMove::Activate(row(at)?),
        _ => return None,
    };
    take(ui, ch);
    Some(moved)
}

/// What a mnemonic does in an open menu ([`menu_key`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuMove {
    /// Nothing; the key is taken.
    Nothing,
    /// The row is triggered and every menu closes.
    Trigger(Id),
    /// The row becomes active and its submenu opens, its first entry active.
    OpenSubmenu(Id),
    /// The row becomes active.
    Activate(Id),
}

/// Where the row a mnemonic triggered or opened in a pass is kept: one per viewport, as egui
/// counts passes per viewport.
fn moved_key(ctx: &egui::Context) -> Id {
    Id::unique((
        "native_theme_egui_widgets::menu::mnemonic::moved",
        ctx.viewport_id(),
    ))
}

/// Keeps that a mnemonic triggered or opened the row `row` in this pass.
pub(super) fn set_moved(ctx: &egui::Context, row: Id) {
    let (pass, key) = (ctx.cumulative_pass_nr(), moved_key(ctx));
    ctx.data_mut(|d| d.insert_temp(key, (pass, row)));
}

/// Whether a mnemonic triggered or opened the row `row` in this pass.
pub(super) fn moved(ctx: &egui::Context, row: Id) -> bool {
    let (pass, key) = (ctx.cumulative_pass_nr(), moved_key(ctx));
    ctx.data(|d| d.get_temp::<(u64, Id)>(key)) == Some((pass, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A batch of two presses of the letter loses the first alone: its text and its key.
    #[test]
    fn taking_a_letter_twice_pressed_keeps_the_second_press() {
        let press = egui::Event::Key {
            key: egui::Key::G,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        };
        let text = egui::Event::Text("g".to_owned());
        let mut events = vec![press.clone(), text.clone(), press.clone(), text.clone()];
        take_from(&mut events, 'g');
        assert_eq!(events, vec![press, text]);
    }
}
