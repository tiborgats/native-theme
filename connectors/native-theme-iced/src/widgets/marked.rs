//! A label read as KDE's Qt reads one with mnemonics ([`Marks`]) and the
//! text look that draws it with its marked characters underlined
//! ([`TextLook::draw_marked`]): a menu's titles and entries draw it, and a
//! [`super::MnemonicLine`], a control's label.

use std::cell::RefCell;
use std::collections::HashMap;

use iced_core::text::{self, Paragraph as _};
use iced_core::{Color, Point, Rectangle, renderer};
use native_theme::fonts::{MnemonicLineHost, QtMnemonicLine};
use native_theme::{ResolvedTheme, TextStyle};

use super::baseline::{Baseline, line_top};
use super::drop_down::{line_text, text_size};

/// The homes of `r` the mnemonic's line of Qt's band
/// (`typography.mnemonic_line` `QtBand`) is laid without: the system's font
/// hinting, `typography.rendering.hinting`, where the theme read none, as
/// under the bundled presets, which read no system. The line is then laid
/// by the light functions (`native_theme::fonts::qt_mnemonic_line`), as
/// KDE always draws it: slight, the hinting they follow, is the one K783's
/// probe session read; under medium or full hinting at a scale of 1 Qt
/// lays it a whole-pixel descent away (K783, K1024). Empty where the theme
/// places no band or read the hinting.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn mnemonic_line_unmapped(r: &ResolvedTheme) -> Vec<crate::Unmapped> {
    let band = matches!(
        r.typography.mnemonic_line,
        Some(native_theme::MnemonicLinePlacement::QtBand)
    );
    if band && r.typography.rendering.hinting.is_none() {
        vec![crate::Unmapped("typography.rendering.hinting")]
    } else {
        Vec::new()
    }
}

/// What a label read as KDE's Qt reads it marks (`menu::Entry::mnemonic`,
/// `menu::mnemonic_bar`, [`super::MnemonicLine`]): its key, the byte
/// ranges of the characters it underlines in the text it shows, and the
/// pieces Qt draws that text in while the line shows, `None` where it
/// marks several, whose pieces were not measured (`native_theme::fonts`,
/// kde-more.md K599 to K602, K637).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    pub(crate) key: Option<char>,
    pub(crate) lines: Vec<std::ops::Range<usize>>,
    pub(crate) pieces: Option<Vec<std::ops::Range<usize>>>,
}

impl Marks {
    /// The text `label` shows and what it marks.
    pub(crate) fn read(label: &str) -> (String, Self) {
        use native_theme::fonts;
        (
            fonts::qt_strip_mnemonics(label).into_owned(),
            Self {
                key: fonts::qt_mnemonic(label).map(|(key, _)| key),
                lines: fonts::qt_mnemonic_underlines(label),
                pieces: fonts::qt_mnemonic_pieces(label),
            },
        )
    }
}

/// A text style as a menu draws it: its size, line and font where stated,
/// the renderer's own where not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextLook {
    pub(crate) size: Option<f32>,
    pub(crate) line: Option<f32>,
    pub(crate) multiplier: f32,
    pub(crate) whole_pixels: bool,
    pub(crate) font: Option<iced_core::Font>,
    pub(crate) baseline: Option<Baseline>,
    /// Whether the theme places a mnemonic's line as Qt's band
    /// (`typography.mnemonic_line` `QtBand`, [`Self::qt_line_of`]).
    pub(crate) qt_band: bool,
    /// The system's font hinting the theme read
    /// (`typography.rendering.hinting`), which places the band's line
    /// ([`Self::qt_line_of`]).
    pub(crate) hinting: Option<native_theme::FontHinting>,
}

impl TextLook {
    pub(crate) fn of(r: &ResolvedTheme, style: &TextStyle) -> Self {
        #[cfg(feature = "system-fonts")]
        let font = crate::font(style).ok();
        #[cfg(not(feature = "system-fonts"))]
        let font = None;
        Self {
            size: text_size(style),
            line: crate::stated_line(style),
            multiplier: r.typography.line_height_multiplier,
            whole_pixels: super::drop_down::bounding::whole_pixels(r),
            font,
            baseline: Baseline::of(r, style),
            qt_band: matches!(
                r.typography.mnemonic_line,
                Some(native_theme::MnemonicLinePlacement::QtBand)
            ),
            hinting: r.typography.rendering.hinting,
        }
    }

    /// `style`'s look where it states its size, line or face, `base`'s
    /// where it does not.
    #[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
    pub(crate) fn stated_over(r: &ResolvedTheme, style: &TextStyle, base: Self) -> Self {
        use native_theme::TextStated;
        let own = Self::of(r, style);
        let face = TextStated::FAMILY | TextStated::WEIGHT | TextStated::STYLE | TextStated::WIDTH;
        Self {
            size: own.size.or(base.size),
            line: own.line.or(base.line),
            font: if style.stated.intersects(face) {
                own.font.or(base.font)
            } else {
                base.font
            },
            // It belongs to the face and the size.
            baseline: if style.stated.intersects(face | TextStated::SIZE_PX) {
                own.baseline
            } else {
                base.baseline
            },
            ..base
        }
    }

    pub(crate) fn size<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.size.unwrap_or(renderer.default_size().0)
    }

    /// The line box: the line the style states, else its size by the
    /// theme's multiplier, whole where the theme's fonts measure whole.
    pub(crate) fn line(&self, size: f32) -> f32 {
        self.line.unwrap_or_else(|| {
            let line = size * self.multiplier;
            if self.whole_pixels { line.ceil() } else { line }
        })
    }

    pub(crate) fn font<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
    ) -> iced_core::Font {
        self.font.unwrap_or_else(|| renderer.default_font())
    }

    pub(crate) fn width<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        content: &str,
    ) -> f32 {
        self.paragraph(renderer, content).min_width()
    }

    /// `content` on one line, laid out in this look.
    pub(crate) fn paragraph<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        content: &str,
    ) -> Renderer::Paragraph {
        let size = self.size(renderer);
        Renderer::Paragraph::with_text(line_text(
            content,
            size,
            self.line(size),
            self.font(renderer),
        ))
    }

    /// The middle [`Self::draw`] centres the label on so that it stands
    /// where KDE's Qt lays a menu entry's: where `whole`
    /// (`menu.label_centring` `OddPixelBelow`), the line's top
    /// `floor((room − line) / 2)` below `top`, the odd pixel under the line,
    /// `room` being the entry less its top padding at each end (the
    /// formula `menu.label_centring` states, kde-more.md K181), else the
    /// line at the exact half of the room the stated paddings leave; and
    /// `qt_format_text` lays the line box in that line, its offset cut
    /// to 1/64 px, the unrounded baseline the line box's top plus the
    /// face's ascent (K188, K173, `fonts::qt_line_ascent`): the ascent being
    /// whole 1/64 px, that is half the line plus `centre_baseline` below the
    /// line's top, cut to 1/64 px. QU's entries
    /// (`native-theme/tests/fixtures/qt-mnemonic-line.txt`) have their
    /// baselines so: Noto Sans 13 px 14.046875 below the line's top
    /// (20675/64 in its window), 12 px 13.140625, 15 px 16.3125. `top` is
    /// the entry's top padding below its top, `room` the room's height.
    /// `None` where the style states no baseline: the label is then
    /// centred in the entry. A theme stating the baseline
    /// (`TextStyle::centre_baseline`, kde-breeze's alone among the presets)
    /// and `typography.text_metrics` `QtFontMetrics` opts into this layout
    /// by those data ([`super::baseline::Baseline::of`]): it is Qt's, and a
    /// theme file that restates both takes it with it (review 40, minor 5).
    #[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
    pub(crate) fn entry_middle<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        top: f32,
        room: f32,
        whole: bool,
    ) -> Option<f32> {
        let below = self.baseline?.below_middle();
        let line = self.line(self.size(renderer));
        let half = (room - line) / 2.0;
        let line_top = top + if whole { half.floor() } else { half };
        let baseline = line_top + ((line / 2.0 + below) * 64.0).floor() / 64.0;
        Some(baseline - below)
    }

    /// `content` on one line centred on `at.y`, from `at.x`.
    pub(crate) fn draw<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &mut Renderer,
        content: &str,
        at: Point,
        color: Color,
        clip: Rectangle,
    ) {
        let size = self.size(renderer);
        let line = self.line(size);
        let text = line_text(content, size, line, self.font(renderer));
        renderer.fill_text(
            text::Text {
                content: content.to_owned(),
                bounds: text.bounds,
                size: text.size,
                line_height: text.line_height,
                font: text.font,
                align_x: text.align_x,
                align_y: text.align_y,
                shaping: text.shaping,
                wrapping: text.wrapping,
            },
            Point::new(at.x, line_top(self.baseline, at.y, line)),
            color,
            clip,
        );
    }

    /// `content`, which `marks` marks, laid out as [`Self::draw`] lays it
    /// from `at.x` and placed in that room by `place`; with its marked
    /// characters underlined where `line` names the label's host
    /// ([`Self::underline`]). Where the theme places the line as Qt's band
    /// (`typography.mnemonic_line` `QtBand`), while the line shows Qt draws
    /// the text in the pieces [`Marks::pieces`] holds, each shaped by itself,
    /// wider than the unsplit text where the mark breaks a kerned pair
    /// (kde-more.md K637, K638): a label aligned to its start keeps the
    /// start, one aligned to its end the end, and a centred one is centred
    /// on the drawn width (K638: `&Tools` 0.45 further left). A text whose
    /// first strong letter is written right to left lays its pieces from
    /// the right (K640); the line lies under the marked piece where KDE's
    /// Qt lays it ([`Self::underline`]: K667 to K671), cut at the label's
    /// rect where the pieces are drawn wider than it (K670). A
    /// label marking several characters, whose pieces were not measured,
    /// is drawn unsplit, each marked character underlined where the unsplit
    /// text lays it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_marked<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &mut Renderer,
        (content, marks): (&str, &Marks),
        line: Option<MnemonicLineHost>,
        at: Point,
        place: Place,
        color: Color,
        clip: Rectangle,
    ) {
        let backwards = content
            .chars()
            .find(|c| c.is_alphabetic())
            .is_some_and(right_to_left);
        let pieces = match &marks.pieces {
            Some(pieces) if line.is_some() && self.qt_band => pieces,
            _ => {
                self.draw(renderer, content, at, color, clip);
                if let Some(host) = line {
                    let whole = if backwards {
                        self.width(renderer, content)
                    } else {
                        0.0
                    };
                    for marked in &marks.lines {
                        let before = content.get(..marked.start).unwrap_or_default();
                        let through = content.get(..marked.end).unwrap_or_default();
                        let [start, end] = [before, through].map(|text| self.width(renderer, text));
                        let (from, to) = if backwards {
                            (at.x + whole - end, at.x + whole - start)
                        } else {
                            (at.x + start, at.x + end)
                        };
                        let text = content.get(marked.clone()).unwrap_or_default();
                        let under = Under {
                            text,
                            pen: (from, to),
                            middle: at.y,
                            host,
                            label: None,
                            button: push_button(host),
                        };
                        self.underline(renderer, under, color, clip);
                    }
                }
                return;
            }
        };
        let widths: Vec<f32> = pieces
            .iter()
            .map(|piece| self.width(renderer, content.get(piece.clone()).unwrap_or_default()))
            .collect();
        let drawn: f32 = widths.iter().sum();
        let unsplit = self.width(renderer, content);
        // Where the mark kerns, the pieces drawn wider than the unsplit
        // label by more than the float noise of summing (core's
        // `fonts::qt_mark_kerns`: half a font unit), Qt cuts the line at the
        // label's rect (K670): a title's at its left edge, an entry's at its
        // right, its laid-out width rounded up to a whole pixel, as a title's
        // content rect ends; an entry aligned to its right end was not
        // measured.
        let kerns = line.is_some() && self.mark_kerns(renderer, content, drawn, unsplit);
        let label = kerns.then(|| place.label(at.x, unsplit)).flatten();
        let mut x = place.start(at.x, unsplit, drawn);
        let mut order: Vec<usize> = (0..pieces.len()).collect();
        if backwards {
            order.reverse();
        }
        for index in order {
            let (Some(piece), Some(width)) = (pieces.get(index), widths.get(index)) else {
                continue;
            };
            let text = content.get(piece.clone()).unwrap_or_default();
            self.draw(renderer, text, Point::new(x, at.y), color, clip);
            if let (Some(host), true) = (line, marks.lines.first() == Some(piece)) {
                let under = Under {
                    text,
                    pen: (x, x + width),
                    middle: at.y,
                    host,
                    label,
                    button: push_button(host),
                };
                self.underline(renderer, under, color, clip);
            }
            x += width;
        }
    }

    /// Whether the mark of `content`, drawn in pieces `drawn` wide against
    /// its unsplit width `unsplit`, kerns, so that Qt cuts its line at the
    /// label's rect ([`Self::draw_marked`]): core's rule on the face the
    /// label is shaped in (`fonts::qt_mark_kerns`), not a comparison of the
    /// two sums, which float noise sets apart. Found once for a label at a
    /// size ([`found`]).
    pub(crate) fn mark_kerns<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        content: &str,
        drawn: f32,
        unsplit: f32,
    ) -> bool {
        let size = self.size(renderer);
        let (height, font) = (self.line(size), self.font(renderer));
        let key = Found::key(content, font, &[size, height, drawn, unsplit]);
        let kerns = found(&KERNS, key, || {
            let paragraph = Renderer::Paragraph::with_text(line_text(content, size, height, font));
            super::drop_down::bounding::mark_kerns(&paragraph, drawn, unsplit)
        });
        kerns == Some(true)
    }

    /// A mnemonic's line under the marked piece `under` describes, in
    /// `color`: where KDE's Qt draws it ([`Self::qt_line_of`]) where the
    /// theme states the label's baseline and the face can be read; else from
    /// the whole pixel the piece's start lies in to the one its end lies in
    /// (kde-more.md K639), one pixel high where iced's own underline lies
    /// (iced_widget 0.14.2 `src/text/rich.rs`, `draw`: the line's top a
    /// size and half the leading below the line box's top, less 0.08 of the
    /// size), on the whole pixel row nearest it, the model stating no place
    /// for it without the baseline.
    pub(crate) fn underline<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &mut Renderer,
        under: Under<'_>,
        color: Color,
        clip: Rectangle,
    ) {
        if let Some((line, scale)) = self.qt_line_of(renderer, &under) {
            draw_qt_line(renderer, (line, scale), color, clip);
            return;
        }
        let Under {
            pen: (from, to),
            middle: centre,
            ..
        } = under;
        let size = self.size(renderer);
        let line = self.line(size);
        let top = line_top(self.baseline, centre, line) + size + (line - size) / 2.0 - size * 0.08;
        let scale = crate::scale::stated();
        let whole = |x: f32| scale.map_or(x.floor(), |scale| (x * scale).floor() / scale);
        let row = |y: f32| scale.map_or(y.round(), |scale| (y * scale).round() / scale);
        let (from, to, top) = (whole(from), whole(to), row(top));
        let bounds = Rectangle {
            x: from,
            y: top,
            width: (to - from).max(0.0),
            height: 1.0,
        };
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                },
                color,
            );
        });
    }

    /// Where KDE's Qt draws the line `under` describes
    /// ([`native_theme::fonts::qt_mnemonic_line`], kde-more.md K667 to
    /// K673), and the scale it is drawn at: in the face iced draws the
    /// marked piece in, at its size, on the label's unrounded baseline (the
    /// middle less a scroll area's offset plus the style's
    /// `centre_baseline`), at the scale a [`crate::window_scale`] states,
    /// cut to the label's rect where the mark kerns (K670; a cut of a kind
    /// that was not measured leaves the line whole). Under the system's font
    /// hinting where the theme read it (`typography.rendering.hinting`:
    /// medium or full at a scale of 1 rounds the face's descent, K783,
    /// K1024, and its ascent, the baseline then the hinted ascent below the
    /// line box's top); where it read none, by the light functions, as KDE always
    /// draws the line: the bundled preset reads no system, and slight, which
    /// they follow, is the hinting K783's session read (core round 83's
    /// ruling, 2026-12-27); [`crate::widgets::mnemonic_line_unmapped`]
    /// reports the hinting not read. `None` where the theme
    /// places no line as Qt's band (`typography.mnemonic_line`) or states no
    /// baseline, no scale is stated, the face cannot be read, or
    /// the core gives none. Found once for a piece at a place
    /// ([`found`]), not shaped and read again at every frame.
    pub(crate) fn qt_line_of<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        under: &Under<'_>,
    ) -> Option<(QtMnemonicLine, f32)> {
        if !self.qt_band {
            return None;
        }
        let baseline = self.baseline?;
        let scale = crate::scale::stated()?;
        let size = self.size(renderer);
        let (height, font) = (self.line(size), self.font(renderer));
        let at = under.middle - crate::scale::scrolled() + baseline.below_middle();
        let (from, to) = under.pen;
        let (start, end) = under.label.unwrap_or((f32::NAN, f32::NAN));
        let (left, right) = under.button.unwrap_or((f32::NAN, f32::NAN));
        let figures = [size, height, scale, at, from, to, start, end, left, right];
        let mut key = Found::key(under.text, font, &figures);
        key.host = Some(under.host);
        key.hinting = self.hinting;
        let line = found(&LINES, key, || {
            let paragraph =
                Renderer::Paragraph::with_text(line_text(under.text, size, height, font));
            let line = super::drop_down::bounding::mnemonic_line(
                &paragraph,
                (scale, self.hinting),
                under.host,
                at,
                from..to,
            )?;
            // A push button's line is cut at its rect less 2 px each side,
            // kerned or not (K708), not at its label's.
            Some(match (under.button, under.label) {
                (Some((left, right)), _) => line
                    .cut_to_push_button(left * scale, right * scale, scale)
                    .unwrap_or(line),
                (None, Some((start, end))) => line
                    .cut_to_label(start * scale, end * scale)
                    .unwrap_or(line),
                (None, None) => line,
            })
        })?;
        Some((line, scale))
    }
}

/// What decides what [`found`] keeps: a text, its font, the figures it was
/// found from, as their bits, the label's host and the hinting where they
/// matter, and the fonts loaded then.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Found {
    text: String,
    font: iced_core::Font,
    figures: Vec<u32>,
    host: Option<MnemonicLineHost>,
    hinting: Option<native_theme::FontHinting>,
    fonts: super::drop_down::bounding::Fonts,
}

impl Found {
    /// The key of `text` in `font` from `figures`, no host, no hinting.
    fn key(text: &str, font: iced_core::Font, figures: &[f32]) -> Self {
        Self {
            text: text.to_owned(),
            font,
            figures: figures.iter().map(|figure| figure.to_bits()).collect(),
            host: None,
            hinting: None,
            fonts: super::drop_down::bounding::fonts_loaded(),
        }
    }
}

/// How many results each of [`found`]'s stores holds before it starts
/// anew: what a window's open menus and bar show at once and then some.
const FOUND_KEPT: usize = 256;

thread_local! {
    /// The mnemonic lines [`TextLook::qt_line_of`] found.
    static LINES: RefCell<HashMap<Found, Option<QtMnemonicLine>>> =
        RefCell::new(HashMap::new());
    /// Whether a marked label's mark kerns, as [`TextLook::draw_marked`]
    /// found it.
    static KERNS: RefCell<HashMap<Found, Option<bool>>> = RefCell::new(HashMap::new());
}

/// What `store` holds for `key`, else what `find` finds, kept there: a
/// piece is shaped and its face read once, not at every frame. A store
/// that holds [`FOUND_KEPT`] results is emptied first.
fn found<T: Clone + 'static>(
    store: &'static std::thread::LocalKey<RefCell<HashMap<Found, T>>>,
    key: Found,
    find: impl FnOnce() -> T,
) -> T {
    let kept = store
        .try_with(|store| store.try_borrow().ok()?.get(&key).cloned())
        .ok()
        .flatten();
    if let Some(kept) = kept {
        return kept;
    }
    let value = find();
    let _ = store.try_with(|store| {
        if let Ok(mut store) = store.try_borrow_mut() {
            if store.len() >= FOUND_KEPT {
                store.clear();
            }
            store.insert(key, value.clone());
        }
    });
    value
}

/// A marked piece a mnemonic's line lies under ([`TextLook::underline`]).
pub(crate) struct Under<'a> {
    /// The piece's text.
    text: &'a str,
    /// The pen's start and end of the piece, in logical pixels.
    pen: (f32, f32),
    /// The middle of the label's line the text is centred on.
    middle: f32,
    /// What the label belongs to.
    host: MnemonicLineHost,
    /// The label's rect, left and right, where the pieces are drawn wider
    /// than it and Qt's cut of the line is measured.
    label: Option<(f32, f32)>,
    /// The push button's rect, left and right, whose label this is: Qt cuts
    /// its line there, kerned or not ([`push_button`], K708).
    button: Option<(f32, f32)>,
}

thread_local! {
    /// The push button's rect, left and right, whose label is being drawn
    /// ([`with_push_button`]).
    static PUSH_BUTTON: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

/// `draw` with `bounds` stated as the push button's rect whose label it
/// draws: a mnemonic's line under it is cut as Qt cuts a push button's
/// (`QtMnemonicLine::cut_to_push_button`, kde-more.md K708).
pub(crate) fn with_push_button<R>(bounds: Rectangle, draw: impl FnOnce() -> R) -> R {
    let edges = Some((bounds.x, bounds.x + bounds.width));
    let before = PUSH_BUTTON.with(|cell| cell.replace(edges));
    let drawn = draw();
    PUSH_BUTTON.with(|cell| cell.set(before));
    drawn
}

/// The push button's rect [`with_push_button`] states now, for a control's
/// label.
fn push_button(host: MnemonicLineHost) -> Option<(f32, f32)> {
    match host {
        MnemonicLineHost::Control => PUSH_BUTTON.with(std::cell::Cell::get),
        _ => None,
    }
}

/// Draws `line` ([`TextLook::qt_line_of`]) at `scale` in `color`: an
/// antialiased band row by row over every column it overlaps, each device
/// row in `color` at the band's cover of it; else solid on the rows and
/// columns Qt paints. A scroll area's offset is added back.
pub(crate) fn draw_qt_line<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    (line, scale): (QtMnemonicLine, f32),
    color: Color,
    clip: Rectangle,
) {
    let scrolled = crate::scale::scrolled();
    let quad = |left: f32, top: f32, width: f32, height: f32| renderer::Quad {
        bounds: Rectangle {
            x: left / scale,
            y: top / scale + scrolled,
            width: width / scale,
            height: height / scale,
        },
        ..renderer::Quad::default()
    };
    let mut quads = Vec::new();
    if line.antialiased {
        let (left, right) = (line.left.floor(), line.right.ceil());
        let bottom = line.top + line.height;
        // Whole rows counted apart from the band's `f32`s, which a row far
        // down a long view could no longer step by one.
        for row in (line.top.floor() as i64)..(bottom.ceil() as i64) {
            let row = row as f32;
            let cover = (row + 1.0).min(bottom) - row.max(line.top);
            if cover > 0.0 {
                quads.push((quad(left, row, right - left, 1.0), color.scale_alpha(cover)));
            }
        }
    } else if let (Some(rows), Some(columns)) = (
        line.aliased_rows(),
        line.aliased_columns().or_else(|| certain_columns(&line)),
    ) {
        let (top, left) = (rows.start as f32, columns.start as f32);
        let high = rows.end as f32 - top;
        let wide = columns.end as f32 - left;
        if high > 0.0 && wide > 0.0 {
            quads.push((quad(left, top, wide, high), color));
        }
    }
    if quads.is_empty() {
        return;
    }
    renderer.with_layer(clip, |renderer| {
        for (quad, color) in quads {
            renderer.fill_quad(quad, color);
        }
    });
}

/// The device columns an aliased `line` is painted on with certainty where
/// core leaves its columns open (`QtMnemonicLine::aliased_columns`: its left
/// edge on a half pixel, the line thicker than a pixel, K669): by core's own
/// rule, those whose centre lies right of the left edge and not right of
/// the right, which leaves out the column the left edge halves, the one
/// K669 saw both painted and not.
pub(crate) fn certain_columns(line: &QtMnemonicLine) -> Option<std::ops::Range<i64>> {
    let column = |edge: f32| {
        let floor = (f64::from(edge) - 0.5).floor();
        (floor.is_finite() && floor.abs() < f64::from(i32::MAX))
            .then(|| (floor as i64).checked_add(1))
            .flatten()
    };
    let (first, end) = (column(line.left)?, column(line.right)?);
    (!line.antialiased && first < end).then_some(first..end)
}

/// Where a marked label drawn in pieces lies in the room its unsplit text
/// is laid out in ([`TextLook::draw_marked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// Aligned to its start on the left: it keeps its left edge.
    Start,
    /// Aligned to its start on the right: it keeps its right edge.
    #[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
    End,
    /// Centred: on the width it is drawn at (K638).
    Centre,
}

impl Place {
    /// Where pieces drawn `drawn` wide start in the room from `x` that the
    /// unsplit text, `unsplit` wide, is laid out in.
    pub(crate) fn start(self, x: f32, unsplit: f32, drawn: f32) -> f32 {
        match self {
            Self::Start => x,
            Self::End => x + unsplit - drawn,
            Self::Centre => x - (drawn - unsplit) / 2.0,
        }
    }

    /// The label's rect across, from `x` where its unsplit text, `unsplit`
    /// wide, is laid out, which a kerned mark's line is cut at (K670): its
    /// laid-out width rounded up to a whole pixel, as a title's content rect
    /// ends; `None` for a label aligned to its end, which was not measured.
    pub(crate) fn label(self, x: f32, unsplit: f32) -> Option<(f32, f32)> {
        match self {
            Self::Start | Self::Centre => Some((x, x + unsplit.ceil())),
            Self::End => None,
        }
    }
}

/// Whether `c` is a letter written right to left: Hebrew's and Arabic's
/// blocks and their presentation forms (Unicode's blocks U+0590 to U+08FF,
/// U+FB1D to U+FDFF, U+FE70 to U+FEFF).
pub(crate) fn right_to_left(c: char) -> bool {
    matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}
