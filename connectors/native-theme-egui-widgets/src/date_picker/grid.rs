//! The grid of a month's days under its row of weekday names: its dates, its look and its
//! painting.

use jiff::Span;
use jiff::civil::{Date, Weekday};

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    CalendarDay, DateTablePlacement, DevicePixels, Direction, ListQuery, ListWidget, PartStyle,
    ResolvedTheme, StyleQuery, TextStated, TextStyle, WidgetState, qt_aliased_rect,
};
use native_theme_egui::pixels::{device_scale, device_span_at};
use native_theme_egui::{
    Note, ThemeAtlas, disabled_label, padding_of, register_focus_shape, to_color32,
};

use super::day::{Day, Days};
use crate::highlight::Highlight;
use crate::{fade, reads, scope, text};

/// The grid's columns, the days of a week.
pub(super) const COLUMNS: usize = 7;
/// A week in days.
pub(super) const WEEK: i64 = COLUMNS as i64;
/// The rows of `KDateTable`, the names' and the weeks', as a float.
fn kde_rows() -> f64 {
    f64::from(DateTablePlacement::KDateTable.rows())
}

/// The pen of `KDateTable`'s cells and of the line under its names, in logical pixels.
fn kde_pen() -> f64 {
    f64::from(DateTablePlacement::KDateTable.names_line_width())
}

/// The height of each row of a `KDatePicker` alone in a window `window` high where its table is
/// at its own height, at the scale `scale`, the rows being `row` high, as Qt lays `KDateTable`
/// there (probe Q4, K484 to K487, 264 runs at 22 scales and six fonts; K778): the table's own
/// height is its seven rows, 7 (h + 6) with h the font's height, which the theme's rows are
/// (kde-breeze's `calendar.cell_min_height`); the window is round(s × window) device pixels
/// high, so round(device / s) logical, both rounded half up; the table takes all that the
/// window has over or under `window`, and its rows each a seventh of it. At 1 and above `row`.
/// The probes' readings of the names' row were taken so; the crate's calendar is a date field's
/// popup, a `KDateComboBox`'s, whose table is its own height at every scale (K778), so the
/// readings' heights are the tests'.
#[cfg(test)]
pub(crate) fn row_height(scale: f64, row: f32, window: f64) -> f64 {
    if scale >= 1.0 {
        return f64::from(row);
    }
    let rows = kde_rows();
    let device = (scale * window).round();
    let laid = (device / scale).round();
    (rows * f64::from(row) + laid - window) / rows
}

/// The cells of a names' row `width` wide, each one's place from the table's left edge, column
/// by column from the leading side, the order KDE paints them in, and the cell's width: from
/// left to right the cell added once more for each column, from right to left six cells in one
/// product for the right one, the cell taken off once for each column after it and the left one
/// at 0 (kde-more.md K384: Qt's own doubles, recorded).
fn cells(width: f64, rtl: bool) -> ([f64; COLUMNS], f64) {
    let cell = width / COLUMNS as f64;
    let mut places = [0.0; COLUMNS];
    if rtl {
        let mut at = (COLUMNS as f64 - 1.0) * cell;
        for place in &mut places {
            *place = at;
            at -= cell;
        }
        if let Some(left) = places.last_mut() {
            *left = 0.0;
        }
    } else {
        let mut at = 0.0;
        for place in &mut places {
            *place = at;
            at += cell;
        }
    }
    (places, cell)
}

/// The last device column the names' ground and line paint at a scale `scale` of 1 or more,
/// counted from the popup panel's left edge, in a table `width` wide whose left edge stands
/// `left` inside the panel: column j is painted where j + 0.5 <= s × E, E = ((x0 + S) + c) −
/// 0.5, c the cell and S the right cell's place (kde-more.md K334: every reading at 1, 1.25,
/// 1.5 and 2, both ways, K356, K357).
pub(crate) fn names_last_from_one(scale: f64, width: f64, left: f64, rtl: bool) -> f64 {
    let (places, cell) = cells(width, rtl);
    let right = places.iter().copied().fold(0.0, f64::max);
    let edge = ((left + right) + cell) - 0.5;
    (scale * edge - 0.5).floor()
}

/// What a layer of the names' row below scale 1 is laid in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ink {
    /// The names' ground, the window's.
    Ground,
    /// The line under the names.
    Line,
}

/// A box of whole device pixels of the names' row below scale 1, counted from the popup panel's
/// corner: the columns `left` to `right` and the rows `top` to `bottom`, both ends included,
/// laid in `ink` at `alpha` over what is under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layer {
    pub(crate) left: f64,
    pub(crate) right: f64,
    pub(crate) top: f64,
    pub(crate) bottom: f64,
    pub(crate) ink: Ink,
    pub(crate) alpha: f64,
}

/// `floor(v + 0.5)`.
fn nearest(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The names' row at a scale `scale` below 1 of a table `width` wide whose corner stands `left`
/// and `top` inside the popup's panel, its rows `height` high, as Qt lays
/// KDE's recorded paint commands there (kde-more.md K383 to K387,
/// reviews/design-below-scale-1-part2 §5), in the order it lays them. Each cell is a rectangle
/// c − 1 by h − 1 under a transform of scale s moved to l = s × (x0 + X), t = s × top, so that
/// its far edges are r = fma(s, c − 1, l) and b = fma(s, h − 1, t), painted as Qt's raster
/// engine paints it ([`qt_aliased_rect`]): a fill of the ground, clipped to the table, about
/// the columns from floor(l + 0.5) to floor(r − 0.5) and the rows from floor(t + 0.5) to
/// floor(b − 0.5), a column on a tie of Qt's doubles taken as KDE's build of Qt takes it
/// (K386); a pen of one device pixel round it on floor(l), floor(r), floor(t) and floor(b), at
/// the pen's coverage c / 255, c = trunc(255 × trunc(256 s) / 256); and the line under the
/// names at that coverage on the pen's lower row from floor(l) to floor(r). Everything is cut
/// to the table's device columns, from r(s × x0) to r(fma(s, W, s × x0)) − 1 (a child widget's
/// span, K409 with the fused sum of the ruling's part 2 §1), and to its rows from r(s × top) to
/// r(fma(s, 7h, s × top)) − 1, r(v) being floor(v + 0.5). So the ground and the line end on the
/// right cell's floor(r), cut to the table (K383; at 0.4 to 0.2, where the cut decides, K400),
/// and below 0.5, in KDE's table 167 high, the line lies on ceil(s × (top + 23)) − 1 (the draft
/// rows K424, K425).
pub(crate) fn names_below_one(
    scale: f64,
    width: f64,
    left: f64,
    top: f64,
    height: f64,
    rtl: bool,
) -> Vec<Layer> {
    let (places, cell) = cells(width, rtl);
    let (rows, pen) = (kde_rows(), kde_pen());
    let (Some((first, end)), Some((top_row, bottom_end))) = (
        device_span_at(left, width, scale),
        device_span_at(top, rows * height, scale),
    ) else {
        return Vec::new();
    };
    let last = end - 1.0;
    let upper = scale * top;
    let lower = scale.mul_add(height - pen, upper);
    let table = DevicePixels::new(
        first as i64,
        top_row as i64,
        last as i64,
        (bottom_end - 1.0) as i64,
    );
    let mut layers = Vec::new();
    let mut lay = |left: f64, right: f64, top: f64, bottom: f64, ink: Ink, alpha: f64| {
        let (left, right, top) = (left.max(first), right.min(last), top.max(top_row));
        if left <= right && top <= bottom {
            layers.push(Layer {
                left,
                right,
                top,
                bottom,
                ink,
                alpha,
            });
        }
    };
    for place in places {
        let near = scale * (left + place);
        let far = scale.mul_add(cell - pen, near);
        let size = [cell - pen, height - pen];
        let painted = qt_aliased_rect(scale, [near, upper], size, true, Some(table), None);
        match painted {
            Some(painted) => {
                if let Some(fill) = painted.fill {
                    lay(
                        fill.left as f64,
                        fill.right as f64,
                        fill.top as f64,
                        fill.bottom as f64,
                        Ink::Ground,
                        1.0,
                    );
                }
            }
            None => lay(
                nearest(near),
                (far - 0.5).floor(),
                nearest(upper),
                (lower - 0.5).floor(),
                Ink::Ground,
                1.0,
            ),
        }
        // the pen's outline and coverage as Qt's raster engine strokes them; where it gives
        // none, Qt's aliased pen as measured, alpha s on floor(l), floor(r), floor(t) and
        // floor(b) (K389)
        let (outline, alpha) = match painted.and_then(|painted| painted.pen) {
            Some(pen) => {
                let o = pen.outline;
                let outline = [o.left, o.right, o.top, o.bottom].map(|v| v as f64);
                (outline, f64::from(pen.coverage) / f64::from(u8::MAX))
            }
            None => ([near, far, upper, lower].map(f64::floor), scale),
        };
        let [pen_left, pen_right, pen_top, pen_bottom] = outline;
        lay(pen_left, pen_right, pen_top, pen_top, Ink::Ground, alpha);
        lay(
            pen_left,
            pen_right,
            pen_bottom,
            pen_bottom,
            Ink::Ground,
            alpha,
        );
        for side in [pen_left, pen_right] {
            lay(
                side,
                side,
                pen_top + 1.0,
                pen_bottom - 1.0,
                Ink::Ground,
                alpha,
            );
        }
        lay(
            pen_left,
            pen_right,
            pen_bottom,
            pen_bottom,
            Ink::Line,
            alpha,
        );
    }
    layers
}

/// The corner of the popup's panel `ui` is in: the outermost frame round it, its content's room
/// less its inner margin and line, or where there is none, the layer's own corner.
fn panel_corner(ui: &egui::Ui) -> egui::Pos2 {
    let (mut panel, mut layer) = (None, ui.max_rect().min);
    for stack in ui.stack().iter() {
        if stack.kind() == Some(egui::UiKind::Frame) {
            let frame = stack.frame();
            let (margin, line) = (frame.inner_margin, frame.stroke.width);
            panel = Some(egui::pos2(
                stack.max_rect.left() - margin.leftf() - line,
                stack.max_rect.top() - margin.topf() - line,
            ));
        }
        layer = stack.max_rect.min;
    }
    panel.unwrap_or(layer)
}

/// `date` and `days` more; `None` where jiff holds no such date.
pub(super) fn days_on(date: Date, days: i64) -> Option<Date> {
    let span = Span::new().try_days(days).ok()?;
    date.checked_add(span).ok()
}

/// `date` and `months` more, the day cut to the month's last; `None` where jiff holds no such
/// date.
pub(super) fn months_on(date: Date, months: i64) -> Option<Date> {
    let span = Span::new().try_months(months).ok()?;
    date.checked_add(span).ok()
}

/// `date` in the year `year`, the day cut to the month's last; `None` where jiff holds no such
/// date.
pub(super) fn in_year(date: Date, year: i16) -> Option<Date> {
    let years = i64::from(year).checked_sub(i64::from(date.year()))?;
    let span = Span::new().try_years(years).ok()?;
    date.checked_add(span).ok()
}

/// The dates of the grid that shows `date`'s month, row by row, the first column `first`;
/// `None` where jiff holds no such date. Under `table`, its week rows, the month starting in
/// the first row, in the second where its first day is the first column's
/// (`DateTablePlacement::KDateTable`: kde-more.md K926); under no placement egui_extras' own,
/// the weeks from the one of the month's first day to the one of its last
/// (egui_extras-0.38.0 `src/datepicker/mod.rs`, `month_data`), from `first` in place of its
/// Monday.
pub(super) fn dates(
    date: Date,
    first: Weekday,
    table: Option<DateTablePlacement>,
) -> Vec<Option<Date>> {
    let start = date.first_of_month();
    let since = i64::from(start.weekday().since(first));
    let (before, weeks) = match table {
        Some(table) => {
            let before = if since == 0 { WEEK } else { since };
            (before, i64::from(table.rows().saturating_sub(1)))
        }
        None => {
            let cells = since
                .saturating_add(i64::from(start.days_in_month()))
                .saturating_add(WEEK.saturating_sub(1));
            let Some(weeks) = cells.checked_div(WEEK) else {
                return Vec::new();
            };
            (since, weeks)
        }
    };
    let mut offset = before.saturating_neg();
    let mut out = Vec::new();
    for _ in 0..weeks.saturating_mul(WEEK) {
        out.push(days_on(start, offset));
        offset = offset.saturating_add(1);
    }
    out
}

/// A text's face, line box and colour.
#[derive(Clone, Debug)]
pub(super) struct Letters {
    font: egui::FontId,
    line: Option<f32>,
    pub(super) color: egui::Color32,
    /// The style they are of.
    pub(super) style: Option<TextStyle>,
}

impl Letters {
    /// `style` of the theme of `atlas`, else the body text of `ui`; in `own` where the style
    /// states no colour.
    pub(super) fn of(
        ui: &egui::Ui,
        atlas: Option<&ThemeAtlas>,
        style: Option<&TextStyle>,
        own: egui::Color32,
    ) -> Self {
        match atlas.zip(style) {
            Some((atlas, style)) => Self {
                font: text::font(ui, atlas, style),
                line: text::line_height(style),
                color: reads::text_color_of(style).unwrap_or(own),
                style: Some(style.clone()),
            },
            None => Self {
                font: egui::TextStyle::Body.resolve(ui.style()),
                line: None,
                color: own,
                style: None,
            },
        }
    }

    pub(super) fn rich(&self, words: impl Into<String>) -> egui::RichText {
        self.plain(words).color(self.color)
    }

    /// [`Self::rich`] in the colour of the widget it is on.
    pub(super) fn plain(&self, words: impl Into<String>) -> egui::RichText {
        egui::RichText::new(words)
            .font(self.font.clone())
            .line_height(self.line)
    }

    /// The size of `words` on one line.
    pub(super) fn size(&self, ui: &egui::Ui, words: &str) -> egui::Vec2 {
        text::line(ui, self.rich(words), f32::INFINITY).size()
    }

    /// `words` centred in the cell `cell` less `less` at its right and bottom, where given, in
    /// `color`.
    fn paint(
        &self,
        ui: &egui::Ui,
        cell: egui::Rect,
        words: &str,
        color: egui::Color32,
        less: Option<f32>,
    ) {
        let galley = text::line(ui, self.rich(words).color(color), f32::INFINITY);
        let size = galley.size();
        let room = match less {
            Some(less) => egui::vec2(cell.width() - less, cell.height() - less),
            None => cell.size(),
        };
        let centre = egui::Rect::from_min_size(cell.min, room);
        let centre = centre.center();
        let top = text::centred(ui.ctx(), &galley, centre.y, self.style.as_ref());
        let at = egui::pos2(centre.x - 0.5 * size.x, top);
        ui.painter().galley(at, galley, color);
    }
}

/// The highlight's distance from each edge of its cell, where stated.
#[derive(Clone, Copy, Debug, Default)]
struct Margin {
    top: Option<f32>,
    right: Option<f32>,
    bottom: Option<f32>,
    left: Option<f32>,
    /// Whether the highlight's size is made whole (`calendar.highlight_margin`'s).
    whole: bool,
}

/// How a month is drawn: each value where the theme states it, else egui's own.
#[derive(Clone, Debug)]
pub(super) struct Look {
    names_ground: egui::Color32,
    names: Letters,
    names_line: egui::Color32,
    ground: egui::Color32,
    day: Letters,
    today: Letters,
    today_color: egui::Color32,
    chosen_color: egui::Color32,
    off_color: egui::Color32,
    holiday: Option<egui::Color32>,
    chosen: Highlight,
    chosen_hovered: Highlight,
    hovered: Highlight,
    /// A day that cannot be chosen, at rest and under the pointer, where the theme states its
    /// fill; its text is then as another day's.
    refused: Option<(Highlight, Highlight)>,
    margin: Margin,
    /// Each row's height: the theme's `calendar.cell_min_height`, KDE's `KDateTable`'s h + 6,
    /// at every scale, as a `KDateComboBox`'s popup lays its table at its own height (K778);
    /// else egui's.
    row: f32,
    extra: Option<f32>,
    /// The room between two controls of a row, and between the rows of controls and the days.
    apart: egui::Vec2,
    /// The date table's placement where the theme states `KDateTable`'s
    /// (`calendar.table_placement`): its week rows ([`dates`]), the end of the names' ground and line
    /// ([`names_last_from_one`], [`names_below_one`]), the line's pen, the names' and today's
    /// weights, the room the texts leave in their cells and the gap between the groups above the
    /// days; else egui_extras' picker's: the weeks the month spans, the rows their own height,
    /// the names' ground over the row and egui_extras' line under a table's header in a gap of
    /// its own under it, the texts in their style's weight centred in their cells, and between
    /// the groups [`Self::apart`].
    table: Option<DateTablePlacement>,
    rtl: bool,
    /// The theme's own look of a day.
    days: Option<Days>,
}

/// The look of a day of the plain list at `q`, the grid asking as a list with the focus
/// (K187: KDateTable is no item view).
fn highlight(list: &ListWidget, q: WidgetState) -> PartStyle {
    list.highlight(q)
}

/// `style` at the weight `weight`.
fn weighted(style: &TextStyle, weight: u16) -> TextStyle {
    let mut out = style.clone();
    out.weight = weight;
    out.stated = out.stated.union(TextStated::WEIGHT);
    out
}

/// The text colour of a day out of reach, a disabled list row's in a calendar that is not: what
/// `list.item_label` states for `DISABLED`, else the resting label dimmed as the theme dims what
/// is disabled, by `colors.disabled_opacity`, or, where that is 1, in its disabled text
/// (`native_theme_egui::disabled_label`).
fn off_color(r: &ResolvedTheme) -> Option<egui::Color32> {
    let off = WidgetState::DISABLED;
    let alpha = r.colors.disabled_opacity;
    let ground = egui::Color32::TRANSPARENT;
    let row = |q: StyleQuery| ListQuery::new(q.state).asking(q.asked);
    let part = |q| r.list.highlight(row(q));
    let label = disabled_label(r, off, alpha, ground, part, |q| r.list.item_label(row(q)));
    let color = reads::text_color_of(&label)?;
    let own = fade::own_disabled_label(off, |q| r.list.item_label(q));
    Some(own.unwrap_or(color.gamma_multiply(alpha)))
}

impl Look {
    pub(super) fn of(
        ui: &egui::Ui,
        atlas: Option<&ThemeAtlas>,
        r: Option<&ResolvedTheme>,
        unmapped: &mut Vec<Note>,
    ) -> Self {
        let v = ui.visuals();
        let color =
            |c: Option<Option<native_theme_egui::native_theme::Color>>| c.flatten().map(to_color32);
        let window = r.map(|r| &r.colors.window);
        let view = r.map(|r| &r.colors.view);
        let label = r.map(|r| r.list.item_label(WidgetState::NONE));
        let table = r
            .and_then(|r| r.calendar.table_placement)
            .filter(|table| *table == DateTablePlacement::KDateTable);
        // the names and today at the placement's weights, else at the label's own, as
        // egui_extras' picker labels them
        let weigh = |weight: fn(DateTablePlacement) -> u16| match (table, label.as_ref()) {
            (Some(table), Some(label)) => Some(weighted(label, weight(table))),
            _ => label.clone(),
        };
        let names_style = weigh(DateTablePlacement::names_weight);
        let today_style = weigh(DateTablePlacement::today_weight);
        let words = v.text_color();
        let window_text = color(window.map(|w| w.foreground)).unwrap_or(words);
        let of = |style: Option<TextStyle>, own: egui::Color32| {
            style.as_ref().and_then(reads::text_color_of).unwrap_or(own)
        };
        let day = Letters::of(ui, atlas, label.as_ref(), words);
        let part = |q: WidgetState| r.map(|r| highlight(&r.list, q));
        let selected = Highlight {
            fill: Some(v.selection.bg_fill),
            line: egui::Stroke::NONE,
            corners: v.widgets.inactive.corner_radius,
            under_line: 0.0,
        };
        let pointed = Highlight {
            fill: Some(v.widgets.hovered.weak_bg_fill),
            ..selected
        };
        let mut look =
            |q: WidgetState, own: Highlight| Highlight::of(part(q).as_ref(), own, unmapped);
        let chosen = look(WidgetState::SELECTED, selected);
        let chosen_hovered = look(WidgetState::SELECTED.union(WidgetState::HOVER), selected);
        let hovered = look(WidgetState::HOVER, pointed);
        let refused = r.and_then(|r| {
            let rest = r.calendar.refused_day_fill?;
            let over = r.calendar.refused_day_hover_fill.unwrap_or(rest);
            let filled = |fill| Highlight {
                fill: Some(to_color32(fill)),
                line: egui::Stroke::NONE,
                ..chosen
            };
            Some((filled(rest), filled(over)))
        });
        let margin = match r.and_then(|r| r.calendar.highlight_margin) {
            Some(m) => Margin {
                top: scope::length(m.top),
                right: scope::length(m.right),
                bottom: scope::length(m.bottom),
                left: scope::length(m.left),
                whole: true,
            },
            None => part(WidgetState::NONE)
                .map(|part| margin_of(&part))
                .unwrap_or_default(),
        };
        let line = day.size(ui, "0").y;
        // a list row: its padding round the text, its least height at least; without either, egui's
        // own row at least, not the popup's, which is a menu item's
        let own = egui::Style::default().spacing.interact_size.y;
        let own_row = r.map_or(line.max(own), |r| {
            let row = r.list.row(WidgetState::NONE);
            let [top, _, bottom, _] = padding_of(&row);
            let sides = [top, bottom].map(|side| side.and_then(scope::length));
            let padded = sides
                .into_iter()
                .flatten()
                .fold(line, |height, side| height + side);
            let least = row.min_size[1].and_then(scope::length);
            let own = matches!(sides, [None, _] | [_, None]).then_some(own);
            least.or(own).map_or(padded, |least| padded.max(least))
        });
        let stated_row = r
            .and_then(|r| r.calendar.cell_min_height)
            .and_then(scope::length);
        let days = Days::of(atlas, r);
        let row = stated_row.map_or(own_row, |row| row.max(line));
        let row = match &days {
            Some(days) => row.max(days.size(ui, &day).y),
            None => row,
        };
        // `KDateTable`'s colours under its placement (K133, K187); under none egui_extras'
        // picker's: no ground of its own under the names or the days, the names in the label's
        // own colour, the line under them egui_extras' header line ([`Self::paint_names`])
        let (names_ground, names, ground) = match table {
            Some(_) => (
                color(window.map(|w| w.background)).unwrap_or(v.panel_fill),
                Letters {
                    color: window_text,
                    ..Letters::of(ui, atlas, names_style.as_ref(), window_text)
                },
                color(view.map(|w| w.background)).unwrap_or(v.extreme_bg_color),
            ),
            None => {
                let own = Letters::of(ui, atlas, names_style.as_ref(), words);
                let names = match &days {
                    Some(days) => days.names(ui, own),
                    None => own,
                };
                (
                    egui::Color32::TRANSPARENT,
                    names,
                    egui::Color32::TRANSPARENT,
                )
            }
        };
        let row = match table {
            Some(_) => row,
            None => row.max(names.size(ui, "0").y),
        };
        Self {
            names_ground,
            names,
            names_line: color(view.map(|w| w.foreground)).unwrap_or(words),
            ground,
            today: Letters::of(ui, atlas, today_style.as_ref(), words),
            today_color: of(
                r.map(|r| r.link.label(WidgetState::VISITED)),
                v.hyperlink_color,
            ),
            chosen_color: of(
                r.map(|r| r.list.item_label(WidgetState::SELECTED)),
                v.selection.stroke.color,
            ),
            off_color: r.and_then(off_color).unwrap_or(v.weak_text_color()),
            holiday: r.and_then(|r| r.calendar.holiday).map(to_color32),
            chosen,
            chosen_hovered,
            hovered,
            refused,
            margin,
            row,
            extra: r
                .and_then(|r| r.calendar.cell_extra_width)
                .and_then(scope::length),
            apart: match table {
                Some(_) => egui::Vec2::ZERO,
                None => r
                    .and_then(|r| r.layout.widget_gap)
                    .and_then(scope::length)
                    .map_or(
                        egui::Style::default().spacing.item_spacing,
                        egui::Vec2::splat,
                    ),
            },
            table,
            rtl: r.is_some_and(|r| r.context.direction == Direction::Rtl),
            days,
            day,
        }
    }

    pub(super) fn rtl(&self) -> bool {
        self.rtl
    }

    /// The room between the groups of the row above the days, in logical pixels, where the
    /// theme states the date table's placement (`DateTablePlacement::group_gap`); under none
    /// [`Self::apart`], as between any two controls.
    pub(super) fn group_gap(&self) -> f32 {
        self.table
            .map_or(self.apart.x, DateTablePlacement::group_gap)
    }

    /// The room between two controls of a row, on x, and between the rows of controls and the
    /// days, on y: none where the theme states the date table's placement, whose parts adjoin
    /// (kde-more.md K187); under none `layout.widget_gap`, egui's own item spacing where the
    /// theme states none.
    pub(super) fn apart(&self) -> egui::Vec2 {
        self.apart
    }

    /// What a cell's text is centred in less the cell, at its right and bottom, where the theme
    /// states the date table's placement (`DateTablePlacement::cell_text_less`); under none the
    /// text is centred in the whole cell, as egui_extras' picker centres it
    /// (`Layout::centered_and_justified`).
    fn text_less(&self) -> Option<f32> {
        self.table.map(DateTablePlacement::cell_text_less)
    }

    /// The gap under the names' row where the theme states no date table's placement: the
    /// width of the line egui_extras draws under a table's header, `ui`'s
    /// `visuals.table.header_stroke` (egui_extras-0.38.0 `src/layout.rs`,
    /// `StripLayout::add_row_line`); none under a placement, whose line lies in the row.
    fn names_gap(&self, ui: &egui::Ui) -> Option<f32> {
        match self.table {
            Some(_) => None,
            None => Some(ui.visuals().table.header_stroke.width),
        }
    }

    /// The least size of a cell under the names `names`.
    pub(super) fn cell(&self, ui: &egui::Ui, names: &[String; COLUMNS]) -> egui::Vec2 {
        let widest = names
            .iter()
            .map(|name| self.names.size(ui, name).x)
            .fold(0.0, f32::max);
        let column = self.extra.map_or(widest, |extra| widest + extra);
        let day = match &self.days {
            Some(days) => days.size(ui, &self.day).x,
            None => self.day.size(ui, "88").x,
        };
        egui::vec2(column.max(day), self.row)
    }

    /// The colour `calendar.day_label` states for `day`, the day `which` of the month; `None`
    /// where another rule's holds: a date table's placement for today and another month's days,
    /// the holiday colour for a `free` day. Dimmed ([`Days::off_color`]) where the day is `off`.
    fn stated_color(
        &self,
        ui: &egui::Ui,
        day: &Day,
        which: CalendarDay,
        (free, off): (bool, bool),
    ) -> Option<egui::Color32> {
        let placed = self.table.is_some() && which != CalendarDay::InMonth;
        let holiday = self.holiday.is_some() && free && which != CalendarDay::OtherMonth;
        if placed || holiday {
            None
        } else if off {
            self.days.as_ref()?.off_color(ui, which)
        } else {
            day.color()
        }
    }

    /// The colour of `date`'s text in the month of `shown`, `known` telling the days that can be
    /// chosen; the chosen day's its own on its highlight, which nothing dims, where it cannot be
    /// chosen too.
    fn color(&self, date: Date, shown: Date, today: Option<Date>, known: bool) -> egui::Color32 {
        let refused = !known && date != shown && self.refused.is_none();
        if date.month() != shown.month() || refused {
            return self.off_color;
        }
        if let Some(holiday) = self.holiday.filter(|_| date.weekday() == Weekday::Sunday) {
            holiday
        } else if date == shown {
            self.chosen_color
        } else if today == Some(date) {
            self.today_color
        } else {
            self.day.color
        }
    }

    /// The row of names over `rect`, the first column's day `first`, the days `free` in the
    /// holiday colour.
    fn paint_names(&self, ui: &egui::Ui, rect: egui::Rect, month: &Month<'_>, height: f64) {
        let painter = ui.painter();
        let none = egui::CornerRadius::ZERO;
        // what the names' ground and the line leave of the row is the view's ground, as the
        // days' (K265: the table's Base)
        painter.rect_filled(rect, none, self.ground);
        let ppp = ui.pixels_per_point();
        let scale = device_scale(ppp);
        let panel = panel_corner(ui);
        // the panel's corner on a whole device pixel, as egui lays a popup's, and the table's
        // whole logical pixels from it, as Qt's are, not the sums' rounding of its cells
        let origin = (
            (f64::from(panel.x) * scale).round(),
            (f64::from(panel.y) * scale).round(),
        );
        let width = f64::from(rect.right().round() - rect.left().round());
        let left = f64::from(rect.left().round() - panel.x.round());
        let to_points = |device: f64| (device / scale) as f32;
        let mut line = None;
        match self.table {
            Some(_) if scale < 1.0 => {
                let top = f64::from(rect.top().round() - panel.y.round());
                for layer in names_below_one(scale, width, left, top, height, self.rtl) {
                    let place = egui::Rect::from_min_max(
                        egui::pos2(
                            to_points(origin.0 + layer.left),
                            to_points(origin.1 + layer.top),
                        ),
                        egui::pos2(
                            to_points(origin.0 + layer.right + 1.0),
                            to_points(origin.1 + layer.bottom + 1.0),
                        ),
                    );
                    let ink = match layer.ink {
                        Ink::Ground => self.names_ground,
                        Ink::Line => self.names_line,
                    };
                    painter.rect_filled(place, none, ink.gamma_multiply(layer.alpha as f32));
                }
            }
            Some(table) => {
                // a pen round its centre above the row's foot: the rows of pixels whose middle
                // it covers, its lower edge included
                let on_pixel = |at: f32| (at * ppp + 0.5).floor() / ppp;
                // the ground and the line end on KDE's last column ([`names_last_from_one`]),
                // never short of the table's left edge
                let last = names_last_from_one(scale, width, left, self.rtl);
                let right = to_points(origin.0 + last + 1.0).max(rect.left());
                let middle = rect.bottom() - table.names_line_centre();
                let half = 0.5 * table.names_line_width();
                let pen = egui::Rect::from_min_max(
                    egui::pos2(rect.left(), on_pixel(middle - half)),
                    egui::pos2(right, on_pixel(middle + half)),
                );
                // the names' ground down to the line's lower edge (K265: at scale 2 the device
                // row under the line is the view's)
                let ground = egui::Rect::from_min_max(rect.min, egui::pos2(right, pen.bottom()));
                painter.rect_filled(ground, none, self.names_ground);
                line = Some(pen);
            }
            None => {
                // egui_extras' table header: the names' ground over the row, and under it the
                // line egui_extras draws under a header, in a gap of its width
                // (egui_extras-0.38.0 `src/table.rs`, `TableBuilder::header`;
                // `src/layout.rs`, `StripLayout::add_row_line`)
                painter.rect_filled(rect, none, self.names_ground);
                let stroke = ui.visuals().table.header_stroke;
                if !stroke.is_empty() {
                    let across = egui::Rangef::new(rect.left(), rect.right());
                    painter.hline(across, rect.bottom() + 0.5 * stroke.width, stroke);
                }
            }
        }
        for (column, day) in month.first.cycle_forward().take(COLUMNS).enumerate() {
            let at = usize::try_from(day.to_monday_zero_offset()).ok();
            let Some(name) = at.and_then(|at| month.names.get(at)) else {
                continue;
            };
            let color = match self.holiday {
                Some(holiday) if month.free.contains(&day) => holiday,
                _ => self.names.color,
            };
            self.names
                .paint(ui, self.column(rect, column), name, color, self.text_less());
        }
        if let Some(line) = line {
            painter.rect_filled(line, none, self.names_line);
        }
    }

    /// The column `column` of the row `rect`, counted from the leading side.
    fn column(&self, rect: egui::Rect, column: usize) -> egui::Rect {
        let width = rect.width() / COLUMNS as f32;
        let from = column as f32 * width;
        let left = if self.rtl {
            rect.right() - from - width
        } else {
            rect.left() + from
        };
        egui::Rect::from_min_max(
            egui::pos2(left, rect.top()),
            egui::pos2(left + width, rect.bottom()),
        )
    }

    /// The highlight's place in `cell`: where the margin is `calendar.highlight_margin`, its size
    /// the cell's less the margins made whole in logical pixels, a half up, from its left and top
    /// edges, as KDE draws it in a cell of any width (kde-more.md K265: x + 2 to
    /// x + 2 + round(w - 5) in a cell at x and w wide), from right to left too.
    fn inside(&self, cell: egui::Rect) -> egui::Rect {
        let Margin {
            top,
            right,
            bottom,
            left,
            whole,
        } = self.margin;
        let mut lit = cell;
        if let Some(top) = top {
            lit.min.y += top;
        }
        if let Some(right) = right {
            lit.max.x -= right;
        }
        if let Some(bottom) = bottom {
            lit.max.y -= bottom;
        }
        if let Some(left) = left {
            lit.min.x += left;
        }
        if whole {
            let made = |length: f32| (length + 0.5).floor().max(0.0);
            if left.is_some() && right.is_some() {
                lit.max.x = lit.min.x + made(lit.width());
            }
            if top.is_some() && bottom.is_some() {
                lit.max.y = lit.min.y + made(lit.height());
            }
        }
        lit
    }
}

/// `part`'s margin, where stated.
fn margin_of(part: &PartStyle) -> Margin {
    use native_theme_egui::native_theme::PartStated as S;
    let m = part.margin;
    let stated = |bit: S, side: f32| {
        part.stated
            .contains(bit)
            .then_some(side)
            .and_then(scope::length)
    };
    Margin {
        top: stated(S::MARGIN_TOP, m.top),
        right: stated(S::MARGIN_RIGHT, m.right),
        bottom: stated(S::MARGIN_BOTTOM, m.bottom),
        left: stated(S::MARGIN_LEFT, m.left),
        whole: false,
    }
}

/// What a grid shows.
pub(super) struct Month<'a> {
    /// The chosen day, in the month shown.
    pub(super) shown: Date,
    pub(super) today: Option<Date>,
    pub(super) first: Weekday,
    /// The days' names, Monday's first.
    pub(super) names: &'a [String; COLUMNS],
    pub(super) free: &'a [Weekday],
    /// Whether a date can be chosen.
    pub(super) choosable: &'a dyn Fn(Date) -> bool,
    /// A date as a screen reader hears it.
    pub(super) words: &'a dyn Fn(Date) -> String,
    /// Whether the theme runs the picker as KDE's `KDatePicker` (`calendar.interaction`): the
    /// day table's keys ([`keys`]); under no such rule it binds none, as egui_extras' picker.
    pub(super) keys: bool,
}

/// What the pointer or a key did to a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// The day became the chosen one of the grid.
    Move(Date),
    /// The day was taken.
    Accept(Date),
}

/// The grid `id` of `month`, as wide as `width`.
pub(super) fn show(
    ui: &mut egui::Ui,
    id: egui::Id,
    look: &Look,
    month: &Month<'_>,
    width: f32,
) -> Option<Act> {
    let mut act = keys(ui, id, month);
    let dates = dates(month.shown, month.first, look.table);
    let rows = dates.chunks(COLUMNS).len().saturating_add(1) as f32;
    let height = look.row;
    let exact = f64::from(height);
    let gap = look.names_gap(ui);
    let tall = match gap {
        Some(gap) => rows * height + gap,
        None => rows * height,
    };
    let (_, rect) = ui.allocate_space(egui::vec2(width, tall));
    let grid = ui.interact(rect, id, egui::Sense::focusable_noninteractive());
    let _ = ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(egui::accesskit::Role::Grid);
        node.set_label((month.words)(month.shown));
    });
    if month.keys && grid.has_focus() {
        let arrows = egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
    }
    // the week rows under the names' row and the gap under it
    let row = |n: usize| {
        let top = rect.top() + n as f32 * height;
        let top = match gap {
            Some(gap) if n > 0 => top + gap,
            _ => top,
        };
        egui::Rect::from_min_max(
            egui::pos2(rect.left(), top),
            egui::pos2(rect.right(), top + height),
        )
    };
    // the days' ground under the names' row, whose cells' lower pen below scale 1 can reach the
    // first device row the days' ground holds
    let days = egui::Rect::from_min_max(row(1).min, rect.max);
    ui.painter()
        .rect_filled(days, egui::CornerRadius::ZERO, look.ground);
    look.paint_names(ui, row(0), month, exact);
    for (week, dates) in dates.chunks(COLUMNS).enumerate() {
        for (column, date) in dates.iter().enumerate() {
            let Some(date) = *date else {
                continue;
            };
            let cell = look.column(row(week.saturating_add(1)), column);
            let known = (month.choosable)(date);
            let sense = if known {
                egui::Sense::CLICK
            } else {
                egui::Sense::hover()
            };
            let response = ui.interact(cell, id.with((week, column)), sense);
            let chosen = date == month.shown;
            response.widget_info(|| {
                let words = (month.words)(date);
                egui::WidgetInfo::selected(
                    egui::Role::Button,
                    ui.is_enabled() && known,
                    chosen,
                    words,
                )
            });
            if response.clicked() {
                act = Some(Act::Accept(date));
            }
            let over = response.hovered();
            let in_month = date.month() == month.shown.month();
            let which = if month.today == Some(date) {
                CalendarDay::Today
            } else if in_month {
                CalendarDay::InMonth
            } else {
                CalendarDay::OtherMonth
            };
            let mut state = WidgetState::NONE;
            if chosen {
                state |= WidgetState::SELECTED;
            }
            if !known {
                state |= WidgetState::DISABLED;
            } else if over {
                state |= WidgetState::HOVER;
                if response.is_pointer_button_down_on() {
                    state |= WidgetState::PRESSED;
                }
            }
            // a day that cannot be chosen has the fill the theme states for those
            let refused = !known && !chosen && look.refused.is_some();
            let own = look.days.as_ref().map(|days| days.at(which, state));
            let own = own.as_ref().filter(|_| !refused);
            let letters = if in_month && month.today == Some(date) {
                &look.today
            } else {
                &look.day
            };
            let stated = look.days.as_ref().zip(own);
            let stated = stated.and_then(|(days, day)| days.letters(ui, day, letters));
            let letters = stated.as_ref().unwrap_or(letters);
            let number = date.day().to_string();
            let inside = look.inside(cell);
            let place = own.map_or(inside, |day| {
                day.place(cell, inside, letters.size(ui, &number))
            });
            let lit = match (chosen, known && over) {
                (true, true) => Some(&look.chosen_hovered),
                (true, false) => Some(&look.chosen),
                (false, true) => Some(&look.hovered),
                (false, false) => {
                    let refused = look.refused.as_ref().filter(|_| !known);
                    refused.map(|(rest, lit)| if over { lit } else { rest })
                }
            };
            let lit = match own {
                Some(day) => day.highlight(lit.copied(), look.chosen.corners),
                None => lit.copied(),
            };
            if chosen {
                // a focus ring goes round the day the keys move, not round the whole month
                let corners = lit.map_or(look.chosen.corners, |lit| lit.corners);
                register_focus_shape(ui.ctx(), id, place, corners);
            }
            match (own, lit) {
                (Some(day), lit) => day.paint(ui, place, lit),
                (None, Some(lit)) => lit.paint(ui, place),
                (None, None) => {}
            }
            let free = date.weekday() == Weekday::Sunday;
            // what dims a day that cannot be chosen; the chosen one nothing does
            let off = !known && !chosen;
            let color = own.and_then(|day| look.stated_color(ui, day, which, (free, off)));
            let color = color.unwrap_or_else(|| look.color(date, month.shown, month.today, known));
            letters.paint(ui, cell, &number, color, look.text_less());
            if let Some(days) = look.days.as_ref().filter(|_| !known) {
                let color = days.strike_color(ui, (which, state), off);
                days.strike(ui, place, letters.font.size, color);
            }
        }
    }
    act
}

/// What the keys of this pass do to the grid `id` while it has the focus, where the theme states
/// `calendar.interaction` `KDatePicker` ([`Month::keys`]): Up and Down a week, Left and Right a
/// day, the same ways from right to left (kde-more.md K235); Minus and Plus a day, N today, Enter
/// and Return take the day (K925); each with any modifier as without (K925); Page Up, Page
/// Down, Home and End nothing. The keys are used; a step to a date jiff does not hold is none.
/// Under no such rule no key acts, as in egui_extras' picker.
fn keys(ui: &egui::Ui, id: egui::Id, month: &Month<'_>) -> Option<Act> {
    if !month.keys || !ui.is_enabled() || !ui.memory(|m| m.has_focus(id)) {
        return None;
    }
    let mut at = month.shown;
    let mut act = None;
    // out of egui's input meanwhile: the application's `choosable` may ask its context
    let mut events = ui.input_mut(|i| std::mem::take(&mut i.events));
    events.retain(|event| {
        let egui::Event::Key {
            key, pressed: true, ..
        } = event
        else {
            return true;
        };
        // K925 read every key here with any modifier as without, the arrows' too
        let to = match key {
            egui::Key::ArrowUp => days_on(at, WEEK.saturating_neg()),
            egui::Key::ArrowDown => days_on(at, WEEK),
            egui::Key::ArrowLeft | egui::Key::Minus => days_on(at, -1),
            egui::Key::ArrowRight | egui::Key::Plus => days_on(at, 1),
            egui::Key::N => month.today,
            egui::Key::Enter => {
                if (month.choosable)(at) {
                    act = Some(Act::Accept(at));
                }
                return false;
            }
            _ => return true,
        };
        if let Some(to) = to {
            at = to;
            act = Some(Act::Move(at));
        }
        false
    });
    ui.input_mut(|i| i.events = events);
    act
}

/// The fills of `list.highlight` egui cannot paint, for `crate::fills_unmapped`.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    for q in [
        WidgetState::SELECTED,
        WidgetState::SELECTED.union(WidgetState::HOVER),
        WidgetState::HOVER,
    ] {
        let _ = reads::fill(&highlight(&r.list, q), "list.highlight.fill", unmapped);
    }
}
