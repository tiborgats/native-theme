//! A text style of the theme as egui lays it: its face, its size and its line box.

use std::sync::Arc;

use native_theme_egui::egui;
use native_theme_egui::egui::layers::ShapeIdx;
use native_theme_egui::native_theme::{TextMetrics, TextStated, TextStyle};
use native_theme_egui::{ThemeAtlas, text_color_of};

use crate::scope;

/// The steps per point of the grid a button's width and its icon's are put on before Qt's places
/// are taken from them ([`icon_beside_text`]): egui's layout leaves a width a few ulps off
/// (16.000002 at 1.5), which Qt's whole widths would take for one more pixel.
const ICON_GRID: f32 = 64.0;

/// The units of a pixel Qt's advances are in ([`QtWidth::Advance`]).
const UNITS_PER_PIXEL: f32 = 64.0;

/// The steps Qt rounds a font's pixel size to before it rounds it to a whole pixel: hundredths
/// (kde-more.md K251).
#[cfg(feature = "tables")]
const PIXEL_SIZE_STEPS: f64 = 100.0;

/// `text`'s font in `ui`: its size where stated, lowered to the atlas's `text_size_cap`, else the
/// `Body` slot's of the `Ui`'s style, in the family the atlas draws it in
/// (`ThemeAtlas::font_family`).
pub(crate) fn font(ui: &egui::Ui, atlas: &ThemeAtlas, text: &TextStyle) -> egui::FontId {
    let size = text
        .stated
        .contains(TextStated::SIZE_PX)
        .then_some(text.size_px)
        .and_then(scope::length)
        .filter(|size| *size > 0.0)
        .map(|size| atlas.text_size_cap().map_or(size, |cap| size.min(cap)));
    let size = size.unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()).size);
    egui::FontId::new(size, atlas.font_family(text))
}

/// The font egui letters a button in: `ButtonStyle`'s
/// (`egui-0.38.0/src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`), the style's
/// `override_font_id`, else its Body.
pub(crate) fn button_font(style: &egui::Style) -> egui::FontId {
    let own = style.override_font_id.clone();
    own.unwrap_or_else(|| egui::TextStyle::Body.resolve(style))
}

/// `words` in `text`'s font, its line box where stated, and its colour where stated (else the
/// text colour it is painted in).
pub(crate) fn rich(
    ui: &egui::Ui,
    atlas: &ThemeAtlas,
    text: &TextStyle,
    words: impl Into<String>,
) -> egui::RichText {
    let rich = egui::RichText::new(words)
        .font(font(ui, atlas, text))
        .line_height(line_height(text));
    match text_color_of(text) {
        Some(color) => rich.color(color),
        None => rich,
    }
}

/// `text`'s line box where stated.
pub(crate) fn line_height(text: &TextStyle) -> Option<f32> {
    text.stated
        .contains(TextStated::LINE_HEIGHT)
        .then_some(text.line_height)
        .and_then(scope::length)
}

/// `words` for egui's `Label` or `Link` in `ui`, which lays a plain text in its face's row: in
/// `text`'s line box where it states one; as they are where the application has formatted them, and
/// in a row that wraps, beside the labels of which a link stands.
pub(crate) fn lined(
    ui: &egui::Ui,
    words: egui::WidgetText,
    text: Option<&TextStyle>,
) -> egui::WidgetText {
    match (words, text.and_then(line_height)) {
        (egui::WidgetText::Text(words), Some(line)) if !wraps(ui) => {
            egui::RichText::new(words).line_height(Some(line)).into()
        }
        (words, _) => words,
    }
}

/// Whether `ui` is a row that wraps.
fn wraps(ui: &egui::Ui) -> bool {
    ui.layout().main_wrap() && ui.layout().is_horizontal()
}

/// What `text` states between two lines of a paragraph, where that is not nothing.
pub(crate) fn line_gap(text: Option<&TextStyle>) -> Option<f32> {
    let gap = text.and_then(|text| text.line_gap);
    gap.filter(|gap| gap.is_finite() && *gap != 0.0)
}

/// `galley` with `text`'s [`line_gap`] between each two of its lines, in whole pixels from the
/// first line's top, the first line where it was and the last one's room its own.
pub(crate) fn gapped(mut galley: Arc<egui::Galley>, text: Option<&TextStyle>) -> Arc<egui::Galley> {
    let Some(gap) = line_gap(text).filter(|_| galley.rows.len() > 1) else {
        return galley;
    };
    let ppp = galley.pixels_per_point;
    let laid = Arc::make_mut(&mut galley);
    let (mut down, mut moved) = (0.0, 0.0);
    let mut painted = egui::Rect::NOTHING;
    for (at, row) in laid.rows.iter_mut().enumerate() {
        if at > 0 {
            down += gap;
            moved = (down * ppp).round() / ppp;
        }
        row.pos.y += moved;
        painted |= row.visuals.mesh_bounds.translate(row.pos.to_vec2());
    }
    laid.rect.max.y += moved;
    laid.mesh_bounds = painted;
    galley
}

/// `words` for a widget of egui's that lays its text in `ui` by itself: laid here with `text`'s
/// [`line_gap`] where they take several lines, in `mode` (`None`, the `Ui`'s own) and, where they
/// name no font, in `font`; as they are otherwise, and in a row that wraps, whose texts egui
/// begins beside the widget before them.
pub(crate) fn several(
    ui: &egui::Ui,
    words: egui::WidgetText,
    text: Option<&TextStyle>,
    mode: Option<egui::TextWrapMode>,
    font: impl Into<egui::FontSelection>,
) -> egui::WidgetText {
    if line_gap(text).is_none() || wraps(ui) {
        return words;
    }
    let galley = words
        .clone()
        .into_galley(ui, mode, ui.available_width(), font);
    if galley.rows.len() <= 1 {
        return words;
    }
    gapped(galley, text).into()
}

/// The top `galley` is painted at in a box whose middle is at `middle`: its own middle on it, and,
/// where `text`, the style it is drawn in, states `centre_baseline`, moved by whole pixels from
/// there onto the row Qt lays the text's baseline on (kde-more.md K188).
pub(crate) fn centred(
    ctx: &egui::Context,
    galley: &egui::Galley,
    middle: f32,
    text: Option<&TextStyle>,
) -> f32 {
    let top = middle - 0.5 * galley.size().y;
    let on_row = text.and_then(|text| on_row(ctx.pixels_per_point(), galley, top, middle, text));
    on_row.unwrap_or(top)
}

/// What `add` adds to `ui`, each line of text it paints there in `text`'s size moved by whole
/// pixels onto the row of `text`'s `centre_baseline`, counted from the line's own middle, where
/// egui has put the middle of the box it is in ([`centred`]); as egui paints it where `text`
/// states none.
pub(crate) fn settled<R>(
    ui: &mut egui::Ui,
    text: Option<&TextStyle>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    settled_round(ui, text, |middle| middle, add).0
}

/// [`settled`], counted from what `middle` makes of a line's own middle; and how far down the
/// last line went.
pub(crate) fn settled_round<R>(
    ui: &mut egui::Ui,
    text: Option<&TextStyle>,
    middle: impl Fn(f32) -> f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, f32) {
    let first = next_shape(ui);
    let out = add(ui);
    let mut down = 0.0;
    if let Some(text) = text.filter(|text| text.centre_baseline.is_some()) {
        let ppp = ui.ctx().pixels_per_point();
        each_shape(ui, first, |shape| {
            if let egui::Shape::Text(line) = shape {
                let top = line.pos.y;
                let middle = middle(top + 0.5 * line.galley.size().y);
                if let Some(to) = on_row(ppp, &line.galley, top, middle, text) {
                    line.pos.y = to;
                    down = to - top;
                }
            }
        });
    }
    (out, down)
}

/// Which of Qt's widths of a text [`qt_width`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum QtWidth {
    /// `QFontMetrics::boundingRect(text).width()` (K251), what a drop-down sizes its rows by
    /// (`native_theme_egui::fonts::bounding_width`).
    Bounding,
    /// `QFontMetrics::size(Qt::TextShowMnemonic, text).width()` (K257), what a tab and a text
    /// tool button size their label by (`native_theme_egui::fonts::natural_width`).
    Natural,
    /// `QFontMetrics::horizontalAdvance(u' ')` (K258), the space a text tool button keeps two of
    /// beside its label (`native_theme_egui::fonts::space_advance`), whatever the text.
    Space,
    /// `QFontMetrics::size(0, text).width()`, the widest line's, logical: the same at every
    /// scale (K1117), what a header section sized to its contents measures its label by in the
    /// bold copy of the header's font, each line's [`QtWidth::Natural`] at scale 1 with every
    /// `&` shown, a line with Hebrew letters by [`hebrew_width`], with the `tables` feature.
    #[cfg(feature = "tables")]
    Section,
    /// `QFontMetricsF::horizontalAdvance(text)`, of one line, in 1/64 px, logical: what KDE's Qt
    /// centres a text by (`native_theme_egui::fonts::advance_units`, K325, K350).
    Advance,
}

/// The widths [`qt_width`] measured in the last pass and in this one, by rule, faces (the names
/// and the data of the whole family's), size, scale and text: a text measured in neither is
/// shaped again, so the store holds the texts of two passes at most, as egui's own cache of laid
/// texts.
#[derive(Clone, Default)]
struct Measured {
    pass: u64,
    now: std::collections::HashMap<egui::Id, Option<f32>>,
    last: std::collections::HashMap<egui::Id, Option<f32>>,
}

/// The key of a `Context`'s [`Measured`].
fn measured_id() -> egui::Id {
    egui::Id::unique("native_theme_egui_widgets::text::Measured")
}

/// How many widths `ctx` keeps of the pass [`qt_width`] was last called in, and how many of the
/// pass before it that nothing has asked for again.
#[cfg(test)]
pub(crate) fn kept_widths(ctx: &egui::Context) -> [usize; 2] {
    ctx.data_mut(|d| {
        let measured = d.get_temp_mut_or_default::<Measured>(measured_id());
        [measured.now.len(), measured.last.len()]
    })
}

/// Whether the theme installed in `ctx` states that texts are measured as Qt measures them
/// (`typography.text_metrics` `TextMetrics::QtFontMetrics`).
pub(crate) fn qt_metrics(ctx: &egui::Context) -> bool {
    ThemeAtlas::from_ctx(ctx)
        .and_then(|atlas| atlas.resolved(ctx).map(|r| r.typography.text_metrics))
        .flatten()
        == Some(TextMetrics::QtFontMetrics)
}

/// `text` in `font` as Qt measures it by `rule` at the scale it is drawn at, `ctx`'s pixels per
/// point, kept from pass to pass while it is asked for, where the installed theme states
/// `typography.text_metrics` `TextMetrics::QtFontMetrics`; `None` where it states none, the
/// toolkit's own measure, or the rule does not reach the text or its face (the connector's
/// `fonts` module says where).
pub(crate) fn qt_width(
    ctx: &egui::Context,
    font: &egui::FontId,
    text: &str,
    rule: QtWidth,
) -> Option<f32> {
    if !qt_metrics(ctx) {
        return None;
    }
    // the faces by their names, and each by its data too, which an application may replace under
    // the same name: where its bytes lie, which every `FontData` of them shares, a family an
    // atlas named having new ones at each call, and what of it a width depends on
    let defs = native_theme_egui::fonts::family_definitions(ctx, &font.family)?;
    let faces = defs.families.get(&font.family)?.clone();
    let data: Vec<_> = faces
        .iter()
        .filter_map(|name| defs.font_data.get(name))
        .map(|data| {
            let tweak = &data.tweak;
            let bytes = data.bytes().as_ptr();
            (bytes, data.index, tweak.scale.to_bits(), &tweak.coords)
        })
        .collect();
    let scale = ctx.pixels_per_point();
    let key = egui::Id::unique((rule, faces, data, font, scale.to_bits(), text));
    let store = measured_id();
    let pass = ctx.cumulative_pass_nr();
    let known = ctx.data_mut(|d| {
        let measured = d.get_temp_mut_or_default::<Measured>(store);
        if measured.pass != pass {
            measured.last = std::mem::take(&mut measured.now);
            measured.pass = pass;
        }
        let known = measured.now.get(&key).copied();
        known.or_else(|| {
            let last = measured.last.remove(&key)?;
            measured.now.insert(key, last);
            Some(last)
        })
    });
    if let Some(known) = known {
        return known;
    }
    let width = match rule {
        QtWidth::Bounding => native_theme_egui::fonts::bounding_width(&defs, font, text, scale),
        QtWidth::Natural => native_theme_egui::fonts::natural_width(&defs, font, text, scale),
        QtWidth::Space => native_theme_egui::fonts::space_advance(&defs, font),
        // an advance in 1/64 px lies far inside f32's exact integers
        QtWidth::Advance => {
            native_theme_egui::fonts::advance_units(&defs, font, text).map(|units| units as f32)
        }
        #[cfg(feature = "tables")]
        QtWidth::Section => text.split('\n').try_fold(0.0, |widest: f32, line| {
            let label = as_qt_label(line);
            native_theme_egui::fonts::natural_width(&defs, font, &label, 1.0)
                .or_else(|| hebrew_width(ctx, &defs, font, line))
                .map(|width| widest.max(width))
        }),
    };
    ctx.data_mut(|d| {
        let measured = d.get_temp_mut_or_default::<Measured>(store);
        measured.now.insert(key, width);
    });
    width
}

/// The width of `line`, a header's label with Hebrew letters in it, as Qt sizes a section by it
/// (kde-more.md K1280): the advances of its glyphs summed, each in the face that draws it, and
/// rounded up to a whole pixel. Each Hebrew letter is measured in the first face of `font`'s
/// family that has it, a header face without Hebrew leaving it to a fallback one, in the weight
/// that face is; what lies between them, spaces, digits, brackets and Latin words, in the
/// header's own face (`native_theme_egui::fonts::advance_units`).
///
/// `None` for a line with no Hebrew letter, one that holds anything else the header's own face
/// does not measure, as a letter with points (K1280 did not measure them), and where no face has
/// a letter.
#[cfg(feature = "tables")]
fn hebrew_width(
    ctx: &egui::Context,
    defs: &egui::FontDefinitions,
    font: &egui::FontId,
    line: &str,
) -> Option<f32> {
    let hebrew = |c: char| ('א'..='ת').contains(&c);
    if !line.contains(hebrew) {
        return None;
    }
    let between = line
        .split(hebrew)
        .filter(|run| !run.is_empty())
        .try_fold(0, |sum: u32, run| {
            sum.checked_add(native_theme_egui::fonts::advance_units(defs, font, run)?)
        })?;
    let units = line
        .chars()
        .filter(|&c| hebrew(c))
        .try_fold(between, |sum, c| {
            sum.checked_add(letter_units(ctx, defs, font, c)?)
        })?;
    // an advance in 1/64 px lies far inside f32's exact integers
    Some((units as f32 / UNITS_PER_PIXEL).ceil())
}

/// The advance of the letter `c` in the face epaint draws it in for `font`, in 1/64 px, cut to a
/// whole one, at the whole pixel size Qt takes for `font.size`, `trunc(advance x px x 64 / units
/// per em)` (kde-more.md K1280); `None` where no face has it. The face is one of `defs`, the
/// faces of `font`'s family, or one egui found for the letter by itself.
#[cfg(feature = "tables")]
fn letter_units(
    ctx: &egui::Context,
    defs: &egui::FontDefinitions,
    font: &egui::FontId,
    c: char,
) -> Option<u32> {
    let (advance, per_em) = ctx.fonts_mut(|fonts| {
        // asked first: egui looks for a face only then, where the family has none
        if !fonts.has_glyph(font, c) {
            return None;
        }
        let name = fonts.characters(&font.family).get(&c)?.first()?.clone();
        let per_em = |data: &egui::FontData| {
            native_theme_egui::native_theme::fonts::units_per_em(data.bytes(), data.index)
        };
        let per_em = match defs.font_data.get(&name) {
            Some(data) => per_em(data)?,
            None => {
                let found = fonts.discovered_fonts();
                per_em(&found.iter().find(|face| face.name == name)?.data)?
            }
        };
        // at as many pixels as the face has units to an em the advance is in those units
        let whole = egui::FontId::new(f32::from(per_em), font.family.clone());
        Some((f64::from(fonts.glyph_width(&whole, c)), f64::from(per_em)))
    })?;
    let hundredths = (f64::from(font.size) * PIXEL_SIZE_STEPS).round();
    let px = (hundredths / PIXEL_SIZE_STEPS).round();
    let units = (advance * px * f64::from(UNITS_PER_PIXEL) / per_em).trunc();
    // a letter's advance lies far inside u32; what is no number measures nothing
    (units.is_finite() && units >= 0.0).then_some(units as u32)
}

/// The advance of `text` in `font` as Qt's integer `QFontMetrics::horizontalAdvance` gives it,
/// what a menu adds to its items for its widest shortcut: [`QtWidth::Advance`] to the nearest
/// whole pixel, a half up (kde-more.md K1053). `None` as [`qt_width`] says.
pub(crate) fn whole_advance(ctx: &egui::Context, font: &egui::FontId, text: &str) -> Option<f32> {
    let units = qt_width(ctx, font, text, QtWidth::Advance)?;
    Some((units / UNITS_PER_PIXEL + 0.5).floor())
}

/// The natural width of `galley`'s text as Qt sizes a label ([`QtWidth::Natural`]), in the font
/// of its first section, each `&` counted as egui draws it ([`as_qt_label`]); `None` where the
/// rule does not reach that face or the text, or `galley` has no section.
pub(crate) fn natural_width(ctx: &egui::Context, galley: &egui::Galley) -> Option<f32> {
    let font = &galley.job.sections.first()?.format.font_id;
    qt_width(ctx, font, &as_qt_label(galley.text()), QtWidth::Natural)
}

/// Where the pen of `galley`, one line of one font laid centred across `room`, starts where KDE's
/// Qt starts the pen of a text it centres, where the theme installed in `ctx` states
/// `typography.text_metrics` `QtFontMetrics`: `native_theme::fonts::qt_centred_pen_x` across
/// `room` on the text's advance as Qt gives it ([`QtWidth::Advance`]), not egui's width
/// (kde-more.md K325, K350). `None` where it states none, `galley` is not one line of one font,
/// or the rule does not reach its face or text: egui's own centring then.
pub(crate) fn qt_centred_x(
    ctx: &egui::Context,
    galley: &egui::Galley,
    room: egui::Rect,
) -> Option<f32> {
    let [section] = galley.job.sections.as_slice() else {
        return None;
    };
    if galley.rows.len() != 1 {
        return None;
    }
    let advance = qt_width(
        ctx,
        &section.format.font_id,
        galley.text(),
        QtWidth::Advance,
    )?;
    // an advance in 1/64 px, read from a u32, is a whole number f32 holds exactly
    let advance = advance as u32;
    Some(native_theme_egui::native_theme::fonts::qt_centred_pen_x(
        room.left(),
        room.width(),
        advance,
    ))
}

/// Where the left of `galley`, laid centred across `room`, stands: Qt's pen where
/// [`qt_centred_x`] gives one, else its middle on `room`'s.
pub(crate) fn centred_x(ctx: &egui::Context, galley: &egui::Galley, room: egui::Rect) -> f32 {
    qt_centred_x(ctx, galley, room).unwrap_or(room.center().x - 0.5 * galley.size().x)
}

/// Where KDE's Qt lays the icon and starts the pen of a button of one icon `icon` wide and one
/// line `galley`, `gap` between them, in a button `width` wide, each from the button's left edge
/// in logical px, where the theme installed in `ctx` states `typography.text_metrics`
/// `QtFontMetrics` (kde-more.md K350): a tool button's (`tool`, its text beside its icon) by
/// `native_theme::fonts::qt_tool_button_with_icon_x` on the text's natural width
/// ([`QtWidth::Natural`]), a push button's by `qt_push_button_with_icon_x` on that width and the
/// text's advance ([`QtWidth::Advance`]). `None` where it states none, `galley` is not one line
/// of one font, or the rule does not reach its face or text.
fn qt_icon_places(
    ctx: &egui::Context,
    galley: &egui::Galley,
    (width, icon, gap): (f32, f32, f32),
    tool: bool,
) -> Option<(f32, f32)> {
    let [section] = galley.job.sections.as_slice() else {
        return None;
    };
    if galley.rows.len() != 1 {
        return None;
    }
    // both widths are whole numbers a u32 held, which f32 holds exactly
    let natural = natural_width(ctx, galley)? as u32;
    if tool {
        return Some(
            native_theme_egui::native_theme::fonts::qt_tool_button_with_icon_x(
                width, icon, gap, natural,
            ),
        );
    }
    let font = &section.format.font_id;
    let advance = qt_width(ctx, font, galley.text(), QtWidth::Advance)? as u32;
    Some(
        native_theme_egui::native_theme::fonts::qt_push_button_with_icon_x(
            width, icon, gap, natural, advance,
        ),
    )
}

/// What `add` adds to `ui`, a button of one icon and one text beside it, its icon laid and its
/// text's pen started where KDE's Qt lays them across the response's rect ([`qt_icon_places`]:
/// a tool button's where `tool`, else a push button's; kde-more.md K350), the gap between them
/// `ui`'s `icon_spacing`, the icon's left edge on the device pixel Qt starts its run at,
/// `floor(x × s + 0.5)`; as egui paints it where the theme states no `typography.text_metrics`
/// `QtFontMetrics`, and where it paints other than one image and one text.
pub(crate) fn icon_beside_text(
    ui: &mut egui::Ui,
    tool: bool,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let gap = ui.spacing().icon_spacing;
    let first = next_shape(ui);
    let response = add(ui);
    if !qt_metrics(ui.ctx()) {
        return response;
    }
    let mut icons = Vec::new();
    let mut lines = Vec::new();
    each_shape(ui, first, |shape| match shape {
        egui::Shape::Rect(image) if image.brush.is_some() => icons.push(image.rect),
        egui::Shape::Text(line) => lines.push(Arc::clone(&line.galley)),
        _ => {}
    });
    let ([icon], [galley]) = (icons.as_slice(), lines.as_slice()) else {
        return response;
    };
    let room = response.rect;
    let on_grid = |v: f32| (v * ICON_GRID).round() / ICON_GRID;
    let places = (on_grid(room.width()), on_grid(icon.width()), gap);
    let Some((icon_x, pen)) = qt_icon_places(ui.ctx(), galley, places, tool) else {
        return response;
    };
    let s = ui.ctx().pixels_per_point();
    let icon_left = ((room.left() + icon_x) * s + 0.5).floor() / s;
    let icon_move = egui::vec2(icon_left - icon.left(), 0.0);
    each_shape(ui, first, |shape| match shape {
        egui::Shape::Rect(image) if image.brush.is_some() => {
            image.rect = image.rect.translate(icon_move);
        }
        egui::Shape::Text(line) => line.pos.x = room.left() + pen,
        _ => {}
    });
    response
}

/// What `add` adds to `ui`, each text it paints whose middle egui put within half a point of the
/// middle of the response's rect started where [`qt_centred_x`] starts it across that rect; as
/// egui paints it where the theme states no `typography.text_metrics` `QtFontMetrics`, and every
/// text not centred so (beside an icon, or laid at an end).
pub(crate) fn pens_centred(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let first = next_shape(ui);
    let response = add(ui);
    if !qt_metrics(ui.ctx()) {
        return response;
    }
    let room = response.rect;
    let mut lines = Vec::new();
    each_shape(ui, first, |shape| {
        if let egui::Shape::Text(line) = shape {
            lines.push((line.pos.x, Arc::clone(&line.galley)));
        }
    });
    let ctx = ui.ctx().clone();
    let mut to = lines
        .iter()
        .map(|(left, galley)| {
            let middle = left + 0.5 * galley.size().x;
            ((middle - room.center().x).abs() < 0.5)
                .then(|| qt_centred_x(&ctx, galley, room))
                .flatten()
        })
        .collect::<Vec<_>>()
        .into_iter();
    each_shape(ui, first, |shape| {
        if let egui::Shape::Text(line) = shape
            && let Some(Some(left)) = to.next()
        {
            line.pos.x = left;
        }
    });
    response
}

/// `text` as egui draws it, written as a Qt label: each `&` doubled, which Qt shows as one, as
/// egui shows every `&` it is given ([`QtWidth::Natural`] drops a single one, a mnemonic).
pub(crate) fn as_qt_label(text: &str) -> String {
    text.replace('&', "&&")
}

/// The index of the next shape painted in `ui`'s layer.
pub(crate) fn next_shape(ui: &egui::Ui) -> ShapeIdx {
    ui.ctx()
        .graphics_mut(|graphics| graphics.entry(ui.layer_id()).next_idx())
}

/// Hands `change` each shape painted in `ui`'s layer since `first` was the next.
pub(crate) fn each_shape(ui: &egui::Ui, first: ShapeIdx, mut change: impl FnMut(&mut egui::Shape)) {
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(ui.layer_id());
        for at in first.0..list.next_idx().0 {
            list.mutate_shape(ShapeIdx(at), |clipped| change(&mut clipped.shape));
        }
    });
}

/// `top`, where `galley` would be painted, moved by whole pixels so that its baseline is on the
/// pixel row `text`'s `centre_baseline` below `middle` falls on, the nearest, a half the lower
/// one, below scale 1 too, as Qt lays a check box's, a radio button's and a label's there
/// (`RasterRule::QtRaster`, its bullet on a text's row below scale 1; kde-more.md K1068). `None`
/// where `text` states none, or `galley` is not one line in `text`'s size, which the figure
/// belongs to.
pub(crate) fn on_row(
    ppp: f32,
    galley: &egui::Galley,
    top: f32,
    middle: f32,
    text: &TextStyle,
) -> Option<f32> {
    on_row_by(ppp, galley, top, middle, text, |v| (v + 0.5).floor())
}

/// [`on_row`], the baseline's device row taken from the exact one by `round`: Qt's line edit
/// below scale 1 rounds its exact halves up the screen, `ceil(v - 1/2)`, where the theme states
/// Qt's raster engine (`RasterRule::QtRaster`, its bullet on a text's row below scale 1;
/// kde-more.md K1068).
pub(crate) fn on_row_by(
    ppp: f32,
    galley: &egui::Galley,
    top: f32,
    middle: f32,
    text: &TextStyle,
    round: impl Fn(f32) -> f32,
) -> Option<f32> {
    let below = text.centre_baseline.filter(|below| below.is_finite())?;
    let [row] = galley.rows.as_slice() else {
        return None;
    };
    let glyph = row.glyphs.first()?;
    if galley.job.sections.first()?.format.font_id.size != text.size_px {
        return None;
    }
    // epaint paints a galley from the whole pixel its top is nearest to
    let from = (top * ppp).round();
    let own = from + (row.pos.y + glyph.pos.y) * ppp;
    let wanted = round((middle + below) * ppp);
    Some((from + (wanted - own).round()) / ppp)
}

/// `rich` laid as one line, cut with an ellipsis at `width`.
pub(crate) fn line(ui: &egui::Ui, rich: egui::RichText, width: f32) -> Arc<egui::Galley> {
    egui::WidgetText::from(rich).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        width,
        egui::FontSelection::Default,
    )
}
