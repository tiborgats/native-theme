//! A menu's panel and a menu bar in the theme's look, on `iced_aw`'s
//! `Menu` and `MenuBar`, which keep opening, closing and placing the menus:
//! [`panel`] lays out [`Entry`]s, [`bar`] a row of titles, each opening a
//! panel, and [`context`] a context menu on `iced_aw`'s `ContextMenu`. The rows, separators and headings are the crate's own: each row
//! draws `menu.item`, `menu.item_label`, `menu.shortcut`, `menu.icon` and
//! `menu.submenu_arrow` in its state (at rest, hovered, pressed, disabled),
//! a check box or radio button where it is checkable, and the first entry
//! drawn of a menu paints the panel, its shadow with it (spec I9).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use iced_aw::menu::{Item, Menu, MenuBar};
use iced_core::layout::{self, Layout};
use iced_core::text::{self, Paragraph as _};
use iced_core::time::Instant;
use iced_core::widget::{self, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Padding, Pixels, Point,
    Rectangle, Shell, Size, Theme, Vector, Widget, alignment, image, keyboard, mouse, overlay,
    renderer, svg, touch, window,
};
use native_theme::fonts::{
    MnemonicAction, MnemonicItem, MnemonicKey, MnemonicLineHost, QtMnemonicLine,
};
use native_theme::{
    Corners, Direction, IconStated, MenuCheckStyle, PartStated, PartStyle, ResolvedTheme,
    TextStyle, WidgetState,
};

use super::baseline::{Baseline, line_top};
use super::button::{Button, Icon};
use super::checkbox::{Control, IndicatorFades, ToggleLook, draw_indicator, toggle_look};
use super::drop_down::{line_text, text_size};
use super::mark::{MarkPaint, Turn, Written};
use super::scroll::reaches_disabled;
use super::text_field::{state_mut, state_of};
use crate::opacity::ink;
use crate::paint::{Look, PenAt, paint_part, pen_drawn};
use crate::toolkit::styles::in_state;
use crate::{Mapped, padding_of, radius_of, state_fill_of, state_text_color_of, text_color_of};

/// The padding `iced_aw` gives a menu's panel round its rows where the
/// application sets none: `Padding::new(5.0)` in `Menu::new` (iced_aw
/// 0.14.1 `src/widget/menu/menu_tree.rs`), which it keeps in no constant.
const AW_MENU_PADDING: f32 = 5.0;

/// What a checkable row shows: a check box, checked or not, or a radio
/// button, selected or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckKind {
    /// A check box, checked where `true`.
    Check(bool),
    /// A radio button, selected where `true`.
    Radio(bool),
}

impl CheckKind {
    /// The control the mark is of.
    fn control(self) -> Control {
        match self {
            Self::Check(_) => Control::Checkbox,
            Self::Radio(_) => Control::Radio,
        }
    }

    fn checked(self) -> bool {
        match self {
            Self::Check(on) | Self::Radio(on) => on,
        }
    }
}

/// One entry of a menu: a row, a separator ([`separator`]) or a heading
/// ([`section`]).
pub struct Entry<'a, Message, Renderer> {
    kind: Kind<'a, Message, Renderer>,
    id: Option<widget::Id>,
    renderer: Marker<'a, Renderer>,
}

/// What [`Entry`] holds of its lifetime and renderer: its submenu's.
type Marker<'a, Renderer> = PhantomData<(&'a (), fn() -> Renderer)>;

/// A menu bar's menu: its title and its entries.
type Titled<'a, Message, Renderer> = (
    Element<'a, Message, Theme, Renderer>,
    Vec<Entry<'a, Message, Renderer>>,
);

enum Kind<'a, Message, Renderer> {
    Row(Row<'a, Message, Renderer>),
    Separator,
    Section(String),
}

struct Row<'a, Message, Renderer> {
    label: String,
    marks: Option<Marks>,
    icon: Option<Icon>,
    shortcut: Option<String>,
    check: Option<CheckKind>,
    on_press: Option<Message>,
    submenu: Vec<Entry<'a, Message, Renderer>>,
}

/// What a label read as KDE's Qt reads it marks ([`Entry::mnemonic`],
/// [`mnemonic_bar`]): its key, the byte ranges of the characters it
/// underlines in the text it shows, and the pieces Qt draws that text in
/// while the line shows, `None` where it marks several, whose pieces were
/// not measured (`native_theme::fonts`, kde-more.md K599 to K602, K637).
#[derive(Clone, Debug, Default, PartialEq)]
struct Marks {
    key: Option<char>,
    lines: Vec<std::ops::Range<usize>>,
    pieces: Option<Vec<std::ops::Range<usize>>>,
}

impl Marks {
    /// The text `label` shows and what it marks.
    fn read(label: &str) -> (String, Self) {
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

impl<Message, Renderer> Entry<'_, Message, Renderer> {
    /// A row showing `label` read as KDE's Qt reads a label with
    /// mnemonics, as [`Self::new`] otherwise: `&x` marks x, the first mark
    /// its key, and `&&` is a literal `&`; the marks are not shown
    /// (kde-more.md K257, K599 to K602). Where the theme states a mnemonic
    /// mode (`typography.mnemonic_underline`) the marked characters are
    /// underlined as it says and, in a [`mnemonic_bar`]'s or a [`bar`]'s
    /// open menu, the key triggers the row, or opens its submenu with the
    /// submenu's first row current (K580, K591, K642); where it states
    /// none, no line shows and no key reacts.
    #[must_use]
    pub fn mnemonic(r: &ResolvedTheme, label: &str) -> Self {
        let (shown, marks) = Marks::read(label);
        let mut entry = Self::new(r, &shown);
        if let Kind::Row(row) = &mut entry.kind {
            row.marks = Some(marks);
        }
        entry
    }

    /// A row showing `label` on one line, for a menu of the theme `_r`
    /// ([`panel`] reads the theme): disabled until
    /// [`Self::on_press_maybe`] gives it a message or [`Self::submenu`] a
    /// menu.
    #[must_use]
    pub fn new(_r: &ResolvedTheme, label: &str) -> Self {
        Self {
            kind: Kind::Row(Row {
                label: label.to_owned(),
                marks: None,
                icon: None,
                shortcut: None,
                check: None,
                on_press: None,
                submenu: Vec::new(),
            }),
            id: None,
            renderer: PhantomData,
        }
    }

    /// The entry's id, which an operation over the open menu finds: a
    /// row's or a heading's box, or a separator's line, as a container of
    /// that id, and in it a row's label and shortcut, each as a text in
    /// its line box.
    #[must_use]
    pub fn id(mut self, id: widget::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// The row's icon, drawn before its label; every row of a menu one of
    /// whose rows has an icon keeps the icon's room.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.icon = Some(icon);
        }
        self
    }

    /// The row's key binding, drawn at its trailing end.
    #[must_use]
    pub fn shortcut(mut self, shortcut: &str) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.shortcut = Some(shortcut.to_owned());
        }
        self
    }

    /// A check box or a radio button on the row, `None` for none.
    #[must_use]
    pub fn check(mut self, check: Option<CheckKind>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.check = check;
        }
        self
    }

    /// The message a click on the row publishes; `None` leaves a row with
    /// no submenu disabled.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.on_press = message;
        }
        self
    }

    /// The menu the row opens, its arrow drawn at the row's trailing end.
    #[must_use]
    pub fn submenu(mut self, entries: Vec<Self>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.submenu = entries;
        }
        self
    }
}

/// A separator between a menu's rows, for a menu of the theme `_r`.
#[must_use]
pub fn separator<'a, Message, Renderer>(_r: &ResolvedTheme) -> Entry<'a, Message, Renderer> {
    Entry {
        kind: Kind::Separator,
        id: None,
        renderer: PhantomData,
    }
}

/// A heading of a menu's next rows: `label` in `menu.section_label`, then
/// the separator's line after it, for a menu of the theme `_r`.
#[must_use]
pub fn section<'a, Message, Renderer>(
    _r: &ResolvedTheme,
    label: &str,
) -> Entry<'a, Message, Renderer> {
    Entry {
        kind: Kind::Section(label.to_owned()),
        id: None,
        renderer: PhantomData,
    }
}

/// A text style as a menu draws it: its size, line and font where stated,
/// the renderer's own where not.
#[derive(Clone, Copy, Debug)]
struct TextLook {
    size: Option<f32>,
    line: Option<f32>,
    multiplier: f32,
    whole_pixels: bool,
    font: Option<iced_core::Font>,
    baseline: Option<Baseline>,
}

impl TextLook {
    fn of(r: &ResolvedTheme, style: &TextStyle) -> Self {
        #[cfg(feature = "system-fonts")]
        let font = crate::font(style).ok();
        #[cfg(not(feature = "system-fonts"))]
        let font = None;
        Self {
            size: text_size(style),
            line: crate::stated_line(style),
            multiplier: r.typography.line_height_multiplier,
            whole_pixels: r.typography.font_whole_pixels == Some(true),
            font,
            baseline: Baseline::of(style),
        }
    }

    /// `style`'s look where it states its size, line or face, `base`'s
    /// where it does not.
    fn stated_over(r: &ResolvedTheme, style: &TextStyle, base: Self) -> Self {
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

    fn size<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.size.unwrap_or(renderer.default_size().0)
    }

    /// The line box: the line the style states, else its size by the
    /// theme's multiplier, whole where the theme's fonts measure whole.
    fn line(&self, size: f32) -> f32 {
        self.line.unwrap_or_else(|| {
            let line = size * self.multiplier;
            if self.whole_pixels { line.ceil() } else { line }
        })
    }

    fn font<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
    ) -> iced_core::Font {
        self.font.unwrap_or_else(|| renderer.default_font())
    }

    fn width<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        content: &str,
    ) -> f32 {
        let size = self.size(renderer);
        Renderer::Paragraph::with_text(line_text(
            content,
            size,
            self.line(size),
            self.font(renderer),
        ))
        .min_width()
    }

    /// The middle [`Self::draw`] centres the label on so that it stands
    /// where KDE's Qt lays a menu entry's: Breeze centres the text line in
    /// the entry inside its padding by whole pixels, the odd pixel above
    /// the line in the room the stated paddings leave (kde-more.md K181),
    /// and `qt_format_text` lays the line box in that line, its offset cut
    /// to 1/64 px, the unrounded baseline the line box's top plus the
    /// face's ascent (K188, K173, `fonts::qt_line_ascent`): the ascent being
    /// whole 1/64 px, that is half the line plus `centre_baseline` below the
    /// line's top, cut to 1/64 px. QU's entries
    /// (`native-theme/tests/fixtures/qt-mnemonic-line.txt`) have their
    /// baselines so: Noto Sans 13 px 14.046875 below the line's top
    /// (20675/64 in its window), 12 px 13.140625, 15 px 16.3125. `top` is
    /// the top of the room the entry's stated paddings leave, `room` its
    /// height. `None` where the style states no baseline: the label is then
    /// centred in the entry. A theme stating the baseline
    /// (`TextStyle::centre_baseline`, kde-breeze's alone among the presets)
    /// opts into this layout by that datum: it is Qt's, and a theme file
    /// that restates the baseline takes it with it (review 40, minor 5).
    fn entry_middle<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        top: f32,
        room: f32,
    ) -> Option<f32> {
        let below = self.baseline?.below_middle();
        let line = self.line(self.size(renderer));
        let line_top = top + ((room - line) / 2.0).ceil();
        let baseline = line_top + ((line / 2.0 + below) * 64.0).floor() / 64.0;
        Some(baseline - below)
    }

    /// `content` on one line centred on `at.y`, from `at.x`.
    fn draw<Renderer: text::Renderer<Font = iced_core::Font>>(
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
    /// ([`Self::underline`]). While the line shows Qt draws the
    /// text in the pieces [`Marks::pieces`] holds, each shaped by itself,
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
    fn draw_marked<Renderer: text::Renderer<Font = iced_core::Font>>(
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
            Some(pieces) if line.is_some() => pieces,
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
        let kerns = line.is_some() && {
            let size = self.size(renderer);
            let (height, font) = (self.line(size), self.font(renderer));
            let key = Found::key(content, font, &[size, height, drawn, unsplit]);
            let kerns = found(&KERNS, key, || {
                let paragraph =
                    Renderer::Paragraph::with_text(line_text(content, size, height, font));
                super::drop_down::bounding::mark_kerns(&paragraph, drawn, unsplit)
            });
            kerns == Some(true)
        };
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
                };
                self.underline(renderer, under, color, clip);
            }
            x += width;
        }
    }

    /// A mnemonic's line under the marked piece `under` describes, in
    /// `color`: where KDE's Qt draws it ([`qt_line_of`]) where the theme
    /// states the label's baseline and the face can be read; else from the
    /// whole pixel the piece's start lies in to the one its end lies in
    /// (kde-more.md K639), one pixel high where iced's own underline lies
    /// (iced_widget 0.14.2 `src/text/rich.rs`, `draw`: the line's top a
    /// size and half the leading below the line box's top, less 0.08 of the
    /// size), on the whole pixel row nearest it, the model stating no place
    /// for it without the baseline.
    fn underline<Renderer: text::Renderer<Font = iced_core::Font>>(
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
    /// that was not measured leaves the line whole). `None` where the theme
    /// states no baseline, no scale is stated, the face cannot be read, or
    /// the core gives none. Found once for a piece at a place
    /// ([`found`]), not shaped and read again at every frame.
    fn qt_line_of<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        under: &Under<'_>,
    ) -> Option<(QtMnemonicLine, f32)> {
        let baseline = self.baseline?;
        let scale = crate::scale::stated()?;
        let size = self.size(renderer);
        let (height, font) = (self.line(size), self.font(renderer));
        let at = under.middle - crate::scale::scrolled() + baseline.below_middle();
        let (from, to) = under.pen;
        let (start, end) = under.label.unwrap_or((f32::NAN, f32::NAN));
        let figures = [size, height, scale, at, from, to, start, end];
        let mut key = Found::key(under.text, font, &figures);
        key.host = Some(under.host);
        let line = found(&LINES, key, || {
            let paragraph =
                Renderer::Paragraph::with_text(line_text(under.text, size, height, font));
            let line = super::drop_down::bounding::mnemonic_line(
                &paragraph,
                scale,
                under.host,
                at,
                from..to,
            )?;
            Some(match under.label {
                Some((start, end)) => line
                    .cut_to_label(start * scale, end * scale)
                    .unwrap_or(line),
                None => line,
            })
        })?;
        Some((line, scale))
    }
}

/// What decides what [`found`] keeps: a text, its font, the figures it was
/// found from, as their bits, the label's host where it matters, and the
/// fonts loaded then.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Found {
    text: String,
    font: iced_core::Font,
    figures: Vec<u32>,
    host: Option<MnemonicLineHost>,
    fonts: super::drop_down::bounding::Fonts,
}

impl Found {
    /// The key of `text` in `font` from `figures`, no host.
    fn key(text: &str, font: iced_core::Font, figures: &[f32]) -> Self {
        Self {
            text: text.to_owned(),
            font,
            figures: figures.iter().map(|figure| figure.to_bits()).collect(),
            host: None,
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
struct Under<'a> {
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
}

/// Draws `line` ([`TextLook::qt_line_of`]) at `scale` in `color`: an
/// antialiased band row by row over every column it overlaps, each device
/// row in `color` at the band's cover of it; else solid on the rows and
/// columns Qt paints. A scroll area's offset is added back.
fn draw_qt_line<Renderer: iced_core::Renderer>(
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
fn certain_columns(line: &QtMnemonicLine) -> Option<std::ops::Range<i64>> {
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
enum Place {
    /// Aligned to its start on the left: it keeps its left edge.
    Start,
    /// Aligned to its start on the right: it keeps its right edge.
    End,
    /// Centred: on the width it is drawn at (K638).
    Centre,
}

impl Place {
    /// Where pieces drawn `drawn` wide start in the room from `x` that the
    /// unsplit text, `unsplit` wide, is laid out in.
    fn start(self, x: f32, unsplit: f32, drawn: f32) -> f32 {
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
    fn label(self, x: f32, unsplit: f32) -> Option<(f32, f32)> {
        match self {
            Self::Start | Self::Centre => Some((x, x + unsplit.ceil())),
            Self::End => None,
        }
    }
}

/// Whether `c` is a letter written right to left: Hebrew's and Arabic's
/// blocks and their presentation forms (Unicode's blocks U+0590 to U+08FF,
/// U+FB1D to U+FDFF, U+FE70 to U+FEFF).
fn right_to_left(c: char) -> bool {
    matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

/// A row's states, by index: at rest, hovered, pressed (asked alone: a
/// query of `HOVER` and `PRESSED` would take a `HOVER` rule's values as
/// the pressed row's), disabled.
const STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::DISABLED,
];

/// What a menu's entries draw, read once from the theme ([`menu_look`]).
pub(crate) struct MenuLook {
    /// The row's part by state ([`STATES`]), rounded by `menu.item`'s
    /// corners, else `menu.panel(NONE)`'s.
    rows: [Look; 4],
    /// The label's, the shortcut's, the icon's and the arrow's colour by
    /// state, each where stated.
    labels: [Option<Color>; 4],
    shortcuts: [Option<Color>; 4],
    icons: [MarkPaint; 4],
    arrows: [MarkPaint; 4],
    label: TextLook,
    /// The shortcut's text: `menu.shortcut(NONE)`'s size, line and face
    /// where stated, the label's where not.
    shortcut: TextLook,
    /// The row's padding: `menu.item(NONE).padding`'s stated sides, iced's
    /// button padding on the others.
    padding: Padding,
    /// `menu.item(NONE)`'s height (`max_size[1]`) and least height.
    height: [Option<f32>; 2],
    text_scale: f32,
    /// The space between the label and the shortcut, `layout.widget_gap`.
    gap: Option<f32>,
    icon_size: Option<f32>,
    icon_gap: f32,
    arrow: Option<Written>,
    arrow_size: Option<f32>,
    check_style: Option<MenuCheckStyle>,
    check_column: Option<[f32; 2]>,
    label_inset: Option<f32>,
    arrow_column: Option<[f32; 2]>,
    /// The check box's and the radio button's looks.
    toggles: (ToggleLook, ToggleLook),
    /// The panel's side padding and its line, left and right, which each
    /// entry insets itself by.
    inset: [f32; 2],
    /// The panel's top and bottom padding and its line, which `iced_aw`
    /// pads the panel by.
    pub(crate) vertical: [f32; 2],
    separator: SeparatorLook,
    section: SectionLook,
    /// The panel's shadows and corners alone, which the panel is painted
    /// with ([`paint_panel`]); `None` where the theme states no shadow.
    shadow: Option<Look>,
    /// How far inside the panel's edge its line's centre lies, where the
    /// theme states it (`PartStyle::stroke_inset`).
    panel_inset: Option<f32>,
    /// What `iced_aw`'s style reads from the theme: a menu paints its
    /// panel's fill and line as that style gives them ([`paint_panel`]).
    source: crate::toolkit::styles::aw::MenuSource,
    submenu_offset: Option<[f32; 2]>,
    /// The context's direction is right to left: a row's parts stand from
    /// its right edge, and a bar's first title is at its right.
    rtl: bool,
    /// When a mnemonic's line shows, `typography.mnemonic_underline`;
    /// mnemonics take no key where unstated.
    mnemonic: Option<native_theme::MnemonicUnderline>,
    /// `layout.popup_placement`: how a menu, a window of its own, is put on
    /// the device grid ([`crate::scale::on_window`]).
    popup_placement: Option<native_theme::PopupPlacement>,
}

/// A separator's look: its line's colour and height and its margins, top,
/// right, bottom and left.
struct SeparatorLook {
    fill: Option<Color>,
    line: f32,
    margin: [f32; 4],
}

/// A heading's look.
struct SectionLook {
    text: TextLook,
    color: Option<Color>,
    /// Inside the item's width, top, right, bottom and left.
    padding: [f32; 4],
    min_height: Option<f32>,
    gap: f32,
}

/// The sides of `part`'s padding it states, `own`'s on the others.
fn stated_sides(part: &PartStyle, own: Padding) -> Padding {
    let [top, right, bottom, left] = padding_of(part);
    Padding {
        top: top.unwrap_or(own.top),
        right: right.unwrap_or(own.right),
        bottom: bottom.unwrap_or(own.bottom),
        left: left.unwrap_or(own.left),
    }
}

/// The sides of `part`'s margin it states, none on the others.
fn stated_margin(part: &PartStyle) -> [f32; 4] {
    let side = |flag: PartStated, value: f32| {
        if part.stated.contains(flag) && value.is_finite() {
            value
        } else {
            0.0
        }
    };
    [
        side(PartStated::MARGIN_TOP, part.margin.top),
        side(PartStated::MARGIN_RIGHT, part.margin.right),
        side(PartStated::MARGIN_BOTTOM, part.margin.bottom),
        side(PartStated::MARGIN_LEFT, part.margin.left),
    ]
}

/// `iced_aw`'s own menu style at rest, for the values the theme leaves
/// unstated.
fn aw_own() -> iced_aw::style::menu_bar::Style {
    iced_aw::style::menu_bar::primary(&Theme::Light, iced_aw::style::Status::Active)
}

/// [`MenuLook`] of the theme `r`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part, a check box or a
/// radio button in a form the painter cannot draw.
pub(crate) fn menu_look(r: &ResolvedTheme) -> Mapped<MenuLook> {
    let m = &r.menu;
    let row = |state: WidgetState, home: &'static str| {
        let mut part = m.item(state);
        if !part.stated.contains(PartStated::CORNERS)
            && let Some(radius) = radius_of(&m.panel(WidgetState::NONE))
        {
            part.corners = Corners::uniform(radius);
            part.stated |= PartStated::CORNERS;
        }
        Look::of(&part, home, None)
    };
    let rows = [
        row(WidgetState::NONE, "menu.item(NONE)")?,
        row(WidgetState::HOVER, "menu.item(HOVER)")?,
        row(WidgetState::PRESSED, "menu.item(PRESSED)")?,
        row(WidgetState::DISABLED, "menu.item(DISABLED)")?,
    ];
    let source = crate::mapping::styles::aw::menu_source(r)?;
    let own = aw_own();
    let line = source.frame_width.unwrap_or(own.menu_border.width);
    let [top, right, bottom, left] = padding_of(&m.panel(WidgetState::NONE));
    let [p_top, p_right, p_bottom, p_left] = padding_of(&r.popover.panel);
    let side = |panel: Option<f32>, popup: Option<f32>| match panel.or(popup) {
        Some(pad) => pad + line,
        None => AW_MENU_PADDING,
    };
    let separator_part = m.separator(WidgetState::NONE);
    let separator = SeparatorLook {
        fill: crate::fill_of(&separator_part, "menu.separator(NONE).fill")?,
        line: separator_part.min_size[1]
            .filter(|h| h.is_finite() && *h >= 0.0)
            .unwrap_or(r.separator.thickness),
        margin: stated_margin(&separator_part),
    };
    let item = m.item(WidgetState::NONE);
    let padding = stated_sides(&item, iced_widget::button::DEFAULT_PADDING);
    let section = match &m.section {
        Some(s) => SectionLook {
            text: TextLook::of(r, &m.section_label),
            color: text_color_of(&m.section_label),
            padding: [
                s.padding.top,
                s.padding.right,
                s.padding.bottom,
                s.padding.left,
            ],
            min_height: Some(s.min_height),
            gap: s.gap,
        },
        None => SectionLook {
            text: TextLook::of(r, &m.section_label),
            color: text_color_of(&m.section_label),
            padding: [
                padding.top,
                separator.margin[1],
                padding.bottom,
                separator.margin[3],
            ],
            min_height: item.min_size[1],
            gap: separator.margin[3],
        },
    };
    let shadow = {
        let panel = m.panel(WidgetState::NONE);
        let from = if panel.stated.contains(PartStated::SHADOWS) {
            Some(panel)
        } else if r.popover.panel.stated.contains(PartStated::SHADOWS) {
            Some(r.popover.panel.clone())
        } else {
            None
        };
        match from {
            Some(mut part) => {
                let radius = source
                    .frame_radius
                    .unwrap_or(own.menu_border.radius.top_left);
                part.corners = Corners::uniform(radius);
                part.stated = PartStated::CORNERS | PartStated::SHADOWS;
                let look = Look::of(&part, "menu.panel(NONE).shadows", None)?;
                look.has_shadows().then_some(look)
            }
            None => None,
        }
    };
    let icon = m.icon(WidgetState::NONE);
    let arrow_style = m.submenu_arrow(WidgetState::NONE);
    let sized =
        |stated: bool, size: f32| Some(size).filter(|s| stated && s.is_finite() && *s > 0.0);
    let label = TextLook::of(r, &m.item_label(WidgetState::NONE));
    let rtl = r.context.direction == Direction::Rtl;
    Ok(MenuLook {
        rows,
        labels: STATES.map(|q| text_color_of(&m.item_label(q))),
        shortcuts: STATES.map(|q| text_color_of(&m.shortcut(q))),
        icons: STATES.map(|q| MarkPaint::of(&m.icon(q))),
        arrows: STATES.map(|q| MarkPaint::of(&m.submenu_arrow(q))),
        label,
        shortcut: TextLook::stated_over(r, &m.shortcut(WidgetState::NONE), label),
        padding,
        height: [item.max_size[1], item.min_size[1]],
        text_scale: r.context.text_scale,
        gap: r.layout.widget_gap,
        icon_size: sized(icon.stated.contains(IconStated::SIZE), icon.size),
        icon_gap: m.icon_text_gap,
        arrow: r.marks.arrow.as_ref().and_then(|shape| {
            let turn = if rtl { Turn::Left } else { Turn::Right };
            Written::of(shape, &arrow_style, turn).ok()
        }),
        arrow_size: sized(
            arrow_style.stated.contains(IconStated::SIZE),
            arrow_style.size,
        ),
        check_style: m.check_style,
        check_column: m.check_column,
        label_inset: m.label_inset,
        arrow_column: m.arrow_column,
        toggles: (
            toggle_look(r, Control::Checkbox)?,
            toggle_look(r, Control::Radio)?,
        ),
        inset: [side(left, p_left), side(right, p_right)],
        vertical: [side(top, p_top), side(bottom, p_bottom)],
        separator,
        section,
        shadow,
        panel_inset: crate::paint::stroke_inset_of(
            &m.panel(WidgetState::NONE),
            "menu.panel(NONE).stroke_inset",
        )?,
        source,
        submenu_offset: m.submenu_offset,
        rtl,
        mnemonic: r.typography.mnemonic_underline,
        popup_placement: r.layout.popup_placement,
    })
}

/// The texts of one entry, which the menu's width is measured from.
#[derive(Clone, Debug)]
enum Texts {
    Row {
        label: String,
        shortcut: Option<String>,
    },
    Separator,
    Section(String),
}

/// What the entries of one menu share: what they are, the menu's width,
/// each entry's height as laid out, and the entry drawn last with how far
/// the panel laid as a window moved and widened the rows ([`Shift`]).
struct Shared {
    texts: Vec<Texts>,
    icons: bool,
    checks: bool,
    submenus: bool,
    width: Option<f32>,
    heights: Vec<f32>,
    /// The index of the entry drawn last and the foot of its node: an
    /// entry that is not the next one, laid out at or below that foot, is
    /// the first of a frame, as a menu draws its entries top down and one
    /// after another; so is the next one where a scroll moved the slice
    /// drawn past the last frame's, as it lies above that foot then.
    last: Option<(usize, f32)>,
    /// The rows' move and widening as last drawn, which a press and the
    /// pointer are tested against; none before a draw.
    shift: Option<Shift>,
    /// How many menus lie above this one: 0 for a title's.
    depth: usize,
    /// The padding `iced_aw` gives the menu above and below its entries.
    pad: [f32; 2],
    /// The room above the first entry inside its node
    /// ([`MenuLook::submenu_top`]).
    lead: f32,
    /// Where a bar's rows record themselves as drawn, for its wait
    /// ([`Delayed`]), and where the bar records the menu's entries' box.
    spots: Option<Spots>,
}

/// What a bar's open menus record as they are drawn: each row, each
/// open menu's entries' box as `iced_aw` laid it out, by depth, each open
/// menu's panel as drawn, laid as a window, by depth, and how far that
/// moved it from where `iced_aw` laid it, whether the menu's panel is
/// painted yet in the frame, and each entry's item box as laid out and as
/// drawn, with its menu's depth; and what the bar's overlay tells the rows
/// of a press and a release ([`Delayed`]): which press is the last, whether
/// the button is still down, the depth of the menu whose row under the
/// pointer acts on the release being handed on, and whether a row acted on
/// it. And which row opened each open submenu, by its menu's depth, while
/// the overlay asks for it ([`Delayed::opener`]), and of the frame being
/// drawn the depth of the deepest open menu under the pointer and the row
/// whose submenu waits to close. And the row the keys made current in each
/// open menu, by depth, while the keys lead ([`Keyed`]), and the row a key
/// triggers, by its menu's depth and its index.
#[derive(Debug, Default)]
struct Record {
    /// Whether Alt is held, which shows a mnemonic's line under
    /// `MnemonicUnderline::WhileAltHeld` (kde-more.md K593).
    alt: bool,
    keyed: Option<Vec<Option<usize>>>,
    trigger: Option<(usize, usize)>,
    rows: Vec<Spot>,
    panels: Vec<Option<Rectangle>>,
    menus: Vec<Option<Rectangle>>,
    moves: Vec<Option<Shift>>,
    painted: Vec<bool>,
    items: Vec<Placed>,
    press: u64,
    down: bool,
    release: Option<usize>,
    acted: bool,
    openers: Option<Vec<(usize, Rectangle)>>,
    pointed: Option<usize>,
    waiting: Option<Rectangle>,
}

/// A bar's [`Record`], shared by its menus and its overlay.
type Spots = Rc<RefCell<Record>>;

impl Record {
    /// The open menus of a frame about to be drawn, each one's entries' box
    /// in `panels` by depth: each panel as `look` lays it as a window, how
    /// far that moved it, none painted yet, and the deepest under `cursor`.
    fn lay(&mut self, panels: Vec<Option<Rectangle>>, look: &MenuLook, cursor: mouse::Cursor) {
        self.panels = panels;
        let laid: Vec<_> = (self.panels.iter().enumerate())
            .map(|(depth, items)| {
                items.map(|items| {
                    let (panel, window) = panel_of(items, look.pads(depth).0, look.popup_placement);
                    (items, window, Shift::of(panel, window))
                })
            })
            .collect();
        self.menus = laid
            .iter()
            .map(|laid| laid.map(|(_, window, _)| window))
            .collect();
        self.moves = (laid.iter())
            .map(|laid| laid.map(|(_, _, shift)| shift))
            .collect();
        self.painted = vec![false; laid.len()];
        self.pointed = laid.iter().rposition(|laid| {
            laid.is_some_and(|(items, _, shift)| cursor.is_over(shift.shown(items)))
        });
    }

    /// `cursor` where `iced_aw` laid out what is drawn under it: in the
    /// deepest open menu as drawn ([`Record::menus`]), moved back by that
    /// menu's move and no farther right than its entries' box as laid out,
    /// whose rows are drawn as much wider as the panel laid as a window;
    /// elsewhere, and before a draw has recorded the menus, as it is. So
    /// `iced_aw` opens the submenu of the row drawn under the pointer, and
    /// a row of a bar's menu meets it where it is laid out.
    fn back(&self, cursor: mouse::Cursor) -> mouse::Cursor {
        let Some(point) = cursor.position() else {
            return cursor;
        };
        let deepest =
            (self.menus.iter()).rposition(|menu| menu.is_some_and(|menu| menu.contains(point)));
        let laid = deepest.and_then(|depth| {
            let shift = self.moves.get(depth).copied().flatten()?;
            let items = self.panels.get(depth).copied().flatten()?;
            let right = (items.x + items.width).next_down();
            Some(Point::new(
                (point.x - shift.moved.x).min(right),
                point.y - shift.moved.y,
            ))
        });
        laid.map_or(cursor, mouse::Cursor::Available)
    }

    /// What `event` does as the release of the left button, as
    /// `QMenu::mouseReleaseEvent` and `QMenuPrivate::mouseEventTaken`
    /// (qtbase v6.12.1 `src/widgets/widgets/qmenu.cpp`) have it, `pressed`
    /// the depth of the menu a press of it went down in, which a press
    /// sets and a release takes. The press went down in the deepest open
    /// menu under the pointer. The release goes to the deepest open menu,
    /// or to the one the press went down in where the pointer is over that
    /// one and not over the deepest. A release in another menu than the
    /// press's does nothing; in the press's menu, over an item that
    /// publishes a message it acts on that item, whichever the press went
    /// down on, and closes the menus; over no item (the panel's padding and
    /// line, outside the menu) it closes them without acting; over a
    /// separator, a disabled row or a submenu's row it does nothing. A
    /// release no press in a menu came before does nothing. `iced_aw`
    /// would close the menus at the release after any press on a row that
    /// publishes, wherever the release is, and on the panel's padding not
    /// at all.
    fn release(
        &self,
        pressed: &mut Option<usize>,
        event: &Event,
        cursor: mouse::Cursor,
    ) -> Release {
        let inside = |depth: usize, point: Point| {
            self.menus
                .get(depth)
                .copied()
                .flatten()
                .is_some_and(|panel| panel.contains(point))
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                *pressed = cursor.position().and_then(|point| {
                    (0..self.menus.len())
                        .rev()
                        .find(|depth| inside(*depth, point))
                });
                Release::Keep
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let (Some(down), Some(point), Some(deepest)) = (
                    pressed.take(),
                    cursor.position(),
                    self.menus.iter().rposition(Option::is_some),
                ) else {
                    return Release::Keep;
                };
                let menu = if !inside(deepest, point) && inside(down, point) {
                    down
                } else {
                    deepest
                };
                if menu != down {
                    return Release::Keep;
                }
                let on_item = self
                    .items
                    .iter()
                    .any(|item| item.depth == menu && item.shown.contains(point));
                let acts = self
                    .rows
                    .iter()
                    .any(|spot| spot.depth == menu && spot.acts && spot.shown.contains(point));
                match (on_item, acts) {
                    (false, _) => Release::Close,
                    (true, true) => Release::Act(menu),
                    (true, false) => Release::Keep,
                }
            }
            _ => Release::Keep,
        }
    }
}

/// A row as drawn: its bounds as `iced_aw` laid it out, which tells one
/// row from another and is where `iced_aw` hands the pointer, its box as
/// drawn, which the pointer is tested against, the depth of its menu,
/// whether it opens a submenu and whether it publishes a message; and its
/// index among its menu's entries and whether a key can make it current.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    bounds: Rectangle,
    shown: Rectangle,
    depth: usize,
    submenu: bool,
    acts: bool,
    index: usize,
    enabled: bool,
}

/// An entry's item box as `iced_aw` laid it out and as drawn, and the depth
/// of its menu.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    laid: Rectangle,
    shown: Rectangle,
    depth: usize,
}

/// How far a menu's panel laid as a window (rule WIN) moved its rows from
/// where `iced_aw` laid them, and how much wider it drew them, so that they
/// span the panel inside its side padding and line.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shift {
    moved: Vector,
    wider: f32,
}

impl Shift {
    /// The panel `window` as drawn of the panel `panel` laid out.
    fn of(panel: Rectangle, window: Rectangle) -> Self {
        Self {
            moved: Vector::new(window.x - panel.x, window.y - panel.y),
            wider: window.width - panel.width,
        }
    }

    /// `laid`, a box of the menu as laid out, as drawn: moved, and as much
    /// wider as the panel.
    fn shown(self, laid: Rectangle) -> Rectangle {
        Rectangle {
            x: laid.x + self.moved.x,
            y: laid.y + self.moved.y,
            width: laid.width + self.wider,
            height: laid.height,
        }
    }
}

/// The panel round a menu's entries' box `items`, `pad` above and below
/// them as `iced_aw` pads it, and that panel as the theme's `placement`
/// lays a window at the scale stated now ([`crate::scale::on_window`]).
fn panel_of(
    items: Rectangle,
    [above, below]: [f32; 2],
    placement: Option<native_theme::PopupPlacement>,
) -> (Rectangle, Rectangle) {
    let panel = Rectangle {
        y: items.y - above,
        height: items.height + above + below,
        ..items
    };
    (
        panel,
        crate::scale::on_window(panel, crate::scale::current(), placement),
    )
}

/// The panel of a menu of `look` on `window`, its fill and line as
/// `iced_aw`'s style gives them and the theme's shadow, in a layer cut to
/// what it paints: a menu reaches out of the viewport `iced_aw` hands its
/// entries, over the bar.
fn paint_panel<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    theme: &Theme,
    look: &MenuLook,
    window: Rectangle,
) {
    let style =
        crate::toolkit::styles::aw::menu_from(&look.source)(theme, iced_aw::style::Status::Active);
    let shadows = (look.shadow.as_ref()).map_or_else(|| Arc::from([]), Look::shadows);
    let drawn = Look::of_style(
        Some(style.menu_background),
        style.menu_border,
        shadows,
        crate::LineAlign::Inside,
    )
    .with_inset(look.panel_inset);
    let reach = crate::paint::painted_bounds(window, &drawn);
    renderer.with_layer(reach, |renderer| {
        crate::scale::with_widget(window, || paint_part(renderer, window, &drawn));
    });
}

/// Where a row's parts stand, from the item's leading edge.
struct Columns {
    indicator: f32,
    icon: f32,
    text: f32,
}

impl MenuLook {
    /// The row's padding at its leading and at its trailing edge.
    fn sides(&self) -> [f32; 2] {
        if self.rtl {
            [self.padding.right, self.padding.left]
        } else {
            [self.padding.left, self.padding.right]
        }
    }

    /// The left edge of a part `width` wide that starts `from` the leading
    /// edge of `item`.
    /// The middle a row's text in `style` is centred on in the row `item`:
    /// where KDE's Qt lays it between the row's paddings
    /// ([`TextLook::entry_middle`]) where the style states its baseline,
    /// else the row's middle.
    fn text_middle<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        style: &TextLook,
        item: Rectangle,
    ) -> f32 {
        let top = item.y + self.padding.top;
        let room = item.height - self.padding.top - self.padding.bottom;
        style
            .entry_middle(renderer, top, room)
            .unwrap_or(item.center_y())
    }

    fn part_x(&self, item: Rectangle, from: f32, width: f32) -> f32 {
        if self.rtl {
            item.x + item.width - from - width
        } else {
            item.x + from
        }
    }

    /// A submenu's padding above its entries, as `iced_aw` pads it, and the
    /// room above its first entry: its panel `submenu_offset`'s second
    /// number below the top of the row that opened it, its first row the
    /// panel's top padding and line below the panel's top. `iced_aw` lays
    /// a submenu's first entry level with that row, so a number above
    /// minus the panel's top padding and line, which would lift the first
    /// row above it, and an unstated one leave the first row there.
    fn submenu_top(&self) -> (f32, f32) {
        let [top, _] = self.vertical;
        match self.submenu_offset {
            Some([_, y]) if y.is_finite() && top + y >= 0.0 => (-y, top + y),
            _ => (top, 0.0),
        }
    }

    /// The padding `iced_aw` gives a menu `depth` menus below a title's above
    /// and below its entries, and the room above its first entry inside that
    /// entry's node ([`Self::submenu_top`]).
    fn pads(&self, depth: usize) -> ([f32; 2], f32) {
        let [top, bottom] = self.vertical;
        let (above, lead) = if depth > 0 {
            self.submenu_top()
        } else {
            (top, 0.0)
        };
        ([above, bottom], lead)
    }

    /// The row's height for a line `line` tall: `menu.item(NONE)`'s
    /// height, exact at a text scale of 1 or less and grown above it to
    /// hold the line and the padding; else at least its least height,
    /// grown to the line and padding; else the line and padding.
    fn row_height(&self, line: f32) -> f32 {
        let content = line + self.padding.top + self.padding.bottom;
        let scale = self.text_scale;
        match self.height {
            [Some(h), _] if scale.is_finite() && scale > 1.0 => h.max(content.ceil()),
            [Some(h), _] => h,
            [None, Some(min)] => min.max(content),
            [None, None] => content,
        }
    }

    /// The side of a checkable row's mark (`check_style` `Mark`) or box.
    fn check_side(&self) -> f32 {
        let (check, _) = &self.toggles;
        match (
            self.check_style,
            check.marks.first().and_then(Option::as_ref),
        ) {
            (Some(MenuCheckStyle::Mark), Some(mark)) => mark.size,
            _ => check.size,
        }
    }

    fn icon_side<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.icon_size.unwrap_or_else(|| self.label.size(renderer))
    }

    /// The columns of a row of a menu with `icons` and `checks`: the box
    /// at `check_column`'s first number, and icon and text moved by its
    /// second; where it is unstated the box at the leading padding and
    /// icon and text after it and `menu.icon_text_gap`; the text after the
    /// icon's room where any row has an icon, else at `label_inset`, else
    /// at the leading padding.
    fn columns<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        icons: bool,
        checks: bool,
    ) -> Columns {
        let [lead, _] = self.sides();
        let (indicator, room) = match (checks, self.check_column) {
            (false, _) => (lead, 0.0),
            (true, Some([at, width])) => (at, width),
            (true, None) => (lead, self.check_side() + self.icon_gap),
        };
        let text = if icons {
            lead + self.icon_side(renderer) + self.icon_gap
        } else {
            self.label_inset.unwrap_or(lead)
        };
        Columns {
            indicator,
            icon: lead + room,
            text: text + room,
        }
    }

    fn arrow_side<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.arrow
            .as_ref()
            .map(|arrow| arrow.size)
            .or(self.arrow_size)
            .unwrap_or_else(|| self.label.size(renderer))
    }

    /// The room a submenu's arrow takes before the trailing padding, with
    /// `layout.widget_gap` before it: none where the theme states its
    /// column, which lies over the padding.
    fn arrow_room<Renderer: text::Renderer>(&self, renderer: &Renderer, submenus: bool) -> f32 {
        match (submenus, self.arrow_column, self.gap) {
            (true, None, Some(gap)) => self.arrow_side(renderer) + gap,
            (true, None, None) => self.arrow_side(renderer),
            _ => 0.0,
        }
    }

    /// The width of the menu's items, inside the panel's side padding and
    /// line: the widest entry, to the next whole pixel.
    fn measure<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        shared: &Shared,
    ) -> f32 {
        let columns = self.columns(renderer, shared.icons, shared.checks);
        let [_, trailing] = self.sides();
        let trail = self.arrow_room(renderer, shared.submenus) + trailing;
        let widest = shared
            .texts
            .iter()
            .map(|texts| match texts {
                Texts::Row { label, shortcut } => {
                    let shortcut = match (shortcut, self.gap) {
                        (Some(shortcut), Some(gap)) => {
                            gap + self.shortcut.width(renderer, shortcut)
                        }
                        (Some(shortcut), None) => self.shortcut.width(renderer, shortcut),
                        (None, _) => 0.0,
                    };
                    columns.text + self.label.width(renderer, label) + shortcut + trail
                }
                Texts::Separator => 0.0,
                Texts::Section(label) => {
                    let [_, right, _, left] = self.section.padding;
                    left + self.section.text.width(renderer, label) + self.section.gap + right
                }
            })
            .fold(0.0, f32::max);
        widest.ceil()
    }

    fn entry_height<Renderer: text::Renderer>(&self, renderer: &Renderer, texts: &Texts) -> f32 {
        match texts {
            Texts::Row { .. } => {
                let size = self.label.size(renderer);
                self.row_height(self.label.line(size))
            }
            Texts::Separator => {
                let [top, _, bottom, _] = self.separator.margin;
                top + self.separator.line + bottom
            }
            Texts::Section(_) => {
                let size = self.section.text.size(renderer);
                let [top, _, bottom, _] = self.section.padding;
                let content = top + self.section.text.line(size) + bottom;
                match self.section.min_height {
                    Some(min) => min.max(content),
                    None => content,
                }
            }
        }
    }
}

/// What an entry draws.
#[derive(Clone)]
enum Drawn<Message> {
    Row {
        label: String,
        marks: Option<Marks>,
        icon: Option<Icon>,
        shortcut: Option<String>,
        check: Option<CheckKind>,
        on_press: Option<Message>,
        submenu: bool,
    },
    Separator,
    Section(String),
}

/// One entry of a menu, laid out as wide as the menu's widest, inset by
/// the panel's side padding and line.
struct EntryWidget<Message> {
    index: usize,
    /// The room above the entry, inside its node, where a submenu's first
    /// entry stands lower than `iced_aw` lays it ([`MenuLook::submenu_top`]).
    lead: f32,
    id: Option<widget::Id>,
    drawn: Drawn<Message>,
    look: Rc<MenuLook>,
    shared: Rc<RefCell<Shared>>,
}

/// A row's own state; in a bar's menu, the press it was pressed by.
#[derive(Default)]
struct RowState {
    pressed: bool,
    press: Option<u64>,
    /// The pointer was over the row at the last redraw request, as
    /// `iced_aw` hands the row of an open submenu one at its centre.
    hovered: bool,
}

impl<Message> EntryWidget<Message> {
    fn enabled(&self) -> bool {
        match &self.drawn {
            Drawn::Row {
                on_press, submenu, ..
            } => on_press.is_some() || *submenu,
            Drawn::Separator | Drawn::Section(_) => false,
        }
    }

    /// The entry's box: its node's below the lead.
    fn own(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            y: bounds.y + self.lead,
            height: (bounds.height - self.lead).max(0.0),
            ..bounds
        }
    }

    /// The item's box: the entry's inside the inset.
    fn item(&self, bounds: Rectangle) -> Rectangle {
        let [left, right] = self.look.inset;
        let own = self.own(bounds);
        Rectangle {
            x: own.x + left,
            width: (own.width - left - right).max(0.0),
            ..own
        }
    }

    /// Whether the row under the pointer is held pressed: in a bar's menu
    /// while the button is down, whichever row it went down on, as
    /// `QMenu::initStyleOption` (qtbase v6.12.1
    /// `src/widgets/widgets/qmenu.cpp`) has the current row; alone, where
    /// the row itself was pressed.
    fn held(&self, state: &RowState) -> bool {
        let shared = self.shared.borrow();
        match &shared.spots {
            Some(spots) => spots.borrow().down,
            None => state.pressed,
        }
    }

    /// The state's index into [`STATES`]: hovered where the pointer `draw`
    /// gets is on the row (`over`), or was at the last redraw request and is
    /// not elsewhere now ([`Self::elsewhere`]): a menu has one highlighted
    /// row, as `QMenu`'s one `currentAction` is (`QMenu::initStyleOption`,
    /// qtbase v6.12.1), and the row of an open submenu is at rest while the
    /// submenu waits to close.
    fn state(&self, state: &RowState, over: bool, elsewhere: bool) -> usize {
        if !self.enabled() {
            3
        } else if over && self.held(state) {
            2
        } else if over || (state.hovered && !elsewhere) {
            1
        } else {
            0
        }
    }

    /// `laid`, a box of the menu as laid out, as last drawn ([`Shift`]);
    /// as laid out before a draw.
    fn shown(&self, laid: Rectangle) -> Rectangle {
        match self.shared.borrow().shift {
            Some(shift) => shift.shown(laid),
            None => laid,
        }
    }

    /// The box of `laid` the pointer an event brings is tested against: as
    /// laid out in a bar's menu (`in_bar`), whose overlay hands the menus
    /// the pointer moved back where `iced_aw` laid out what is drawn under
    /// it ([`Delayed::back`]); as drawn elsewhere ([`Self::shown`]).
    fn met(&self, laid: Rectangle, in_bar: bool) -> Rectangle {
        if in_bar { laid } else { self.shown(laid) }
    }

    /// Whether `cursor` is in the menu and off this entry, laid out at
    /// `bounds`, or the submenu open from it waits to close: the entry and
    /// the menu as drawn.
    fn elsewhere(&self, bounds: Rectangle, cursor: mouse::Cursor) -> bool {
        let own = self.own(bounds);
        if cursor.is_over(self.shown(own)) {
            return false;
        }
        let shared = self.shared.borrow();
        if let Some(spots) = &shared.spots {
            let record = spots.borrow();
            return record.pointed == Some(shared.depth) || record.waiting == Some(own);
        }
        // The entries above end where this one begins and those below begin
        // where it ends, also where `iced_aw` cuts this one to a slice.
        let heights = |entries: &[f32]| -> f32 { entries.iter().sum() };
        let (above, rest) = shared
            .heights
            .split_at_checked(self.index)
            .unwrap_or_default();
        let (above, below) = (heights(above), heights(rest.get(1..).unwrap_or_default()));
        let menu = Rectangle {
            y: own.y - above,
            height: above + own.height + below,
            ..own
        };
        cursor.is_over(shared.shift.map_or(menu, |shift| shift.shown(menu)))
    }

    /// The panel and the panel as drawn, laid as a window, of the menu of
    /// [`panel`] in an application's bar, from this entry laid out at
    /// `bounds`: that menu knows its entries alone, so its box is the
    /// entries' heights above and below this one, whichever of them
    /// `iced_aw` draws of a menu it cuts to a slice, padded as `iced_aw`
    /// pads it.
    fn own_panel(&self, bounds: Rectangle) -> (Rectangle, Rectangle) {
        let shared = self.shared.borrow();
        let sum = |entries: &[f32]| -> f32 { entries.iter().sum() };
        let above = sum(shared.heights.get(..self.index).unwrap_or_default());
        let own = self.own(bounds);
        let items = Rectangle {
            y: own.y - shared.lead - above,
            height: shared.lead + sum(&shared.heights),
            ..bounds
        };
        panel_of(items, shared.pad, self.look.popup_placement)
    }

    /// A separator's line in its item's box `item`: inside its margins,
    /// `line` tall.
    fn separator_line(&self, item: Rectangle) -> Rectangle {
        let s = &self.look.separator;
        let [top, right, _, left] = s.margin;
        Rectangle {
            x: item.x + left,
            y: item.y + top,
            width: (item.width - left - right).max(0.0),
            height: s.line,
        }
    }

    /// Where a row's shortcut starts: flush with the row's trailing padding,
    /// before the submenu arrow's room.
    fn shortcut_x<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        item: Rectangle,
        shortcut: &str,
    ) -> f32 {
        let look = &*self.look;
        let submenu = matches!(self.drawn, Drawn::Row { submenu: true, .. });
        let [_, trailing] = look.sides();
        let trail = look.arrow_room(renderer, submenu) + trailing;
        let width = look.shortcut.width(renderer, shortcut);
        look.part_x(item, item.width - trail - width, width)
    }

    /// A row's label and shortcut, each with its line box as drawn.
    fn texts<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        item: Rectangle,
    ) -> Vec<(Rectangle, String)> {
        let Drawn::Row {
            label, shortcut, ..
        } = &self.drawn
        else {
            return Vec::new();
        };
        let look = &*self.look;
        let (icons, checks) = {
            let shared = self.shared.borrow();
            (shared.icons, shared.checks)
        };
        let text = look.columns(renderer, icons, checks).text;
        let boxed = |x: f32, content: &str, style: &TextLook| {
            let line = style.line(style.size(renderer));
            (
                Rectangle {
                    x,
                    y: look.text_middle(renderer, style, item) - line / 2.0,
                    width: style.width(renderer, content),
                    height: line,
                },
                content.to_owned(),
            )
        };
        let x = look.part_x(item, text, look.label.width(renderer, label));
        let mut texts = vec![boxed(x, label, &look.label)];
        if let Some(shortcut) = shortcut {
            texts.push(boxed(
                self.shortcut_x(renderer, item, shortcut),
                shortcut,
                &look.shortcut,
            ));
        }
        texts
    }

    /// The row in its state `i` of [`STATES`].
    fn draw_row<Renderer>(
        &self,
        renderer: &mut Renderer,
        i: usize,
        item: Rectangle,
        text_color: Color,
        viewport: &Rectangle,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        let Drawn::Row {
            label,
            marks,
            icon,
            shortcut,
            check,
            submenu,
            ..
        } = &self.drawn
        else {
            return;
        };
        let look = &*self.look;
        let clip = viewport.intersection(&item).unwrap_or(item);
        if let Some(part) = look.rows.get(i) {
            // QMenu clips each item's painting to its rect.
            crate::scale::with_widget(item, || paint_part(renderer, item, part));
        }
        let pick = |colors: &[Option<Color>; 4]| colors.get(i).copied().flatten();
        let color = pick(&look.labels).map_or(text_color, ink);
        let centre = item.center_y();
        let (icons, checks) = {
            let shared = self.shared.borrow();
            (shared.icons, shared.checks)
        };
        let columns = look.columns(renderer, icons, checks);
        if let Some(check) = check {
            let control = check.control();
            let (boxes, circles) = &look.toggles;
            let toggle = match control {
                Control::Checkbox => boxes,
                Control::Radio => circles,
            };
            if look.check_style == Some(MenuCheckStyle::Mark) {
                let side = look.check_side();
                if check.checked()
                    && let Some(mark) = boxes.marks.first().and_then(Option::as_ref)
                {
                    let x = look.part_x(item, columns.indicator, side);
                    let at = Point::new(x + side / 2.0, centre);
                    mark.draw(renderer, at, color, None, *viewport);
                }
            } else {
                let on = if check.checked() {
                    WidgetState::CHECKED
                } else {
                    WidgetState::NONE
                };
                let state = match i {
                    1 | 2 => on | WidgetState::HOVER,
                    3 => on | WidgetState::DISABLED,
                    _ => on,
                };
                let at = Rectangle {
                    x: look.part_x(item, columns.indicator, toggle.size),
                    y: centre - toggle.size / 2.0,
                    width: toggle.size,
                    height: toggle.size,
                };
                draw_indicator(
                    renderer,
                    at,
                    (toggle, control),
                    (state, &IndicatorFades::default()),
                    |state| toggle.at(state).cloned(),
                    color,
                    viewport,
                );
            }
        }
        if let Some(icon) = icon {
            let side = look.icon_side(renderer);
            let at = Rectangle {
                x: look.part_x(item, columns.icon, side),
                y: centre - side / 2.0,
                width: side,
                height: side,
            };
            let paint = look.icons.get(i).copied().unwrap_or_default();
            let text = (!icon.own_colors).then_some(color);
            paint.draw_icon(renderer, &icon.handle, text, at, clip);
        }
        let width = if look.rtl {
            look.label.width(renderer, label)
        } else {
            0.0
        };
        let [label_middle, shortcut_middle] =
            [&look.label, &look.shortcut].map(|text| look.text_middle(renderer, text, item));
        let at = Point::new(look.part_x(item, columns.text, width), label_middle);
        match marks {
            Some(marks) => {
                let alt =
                    (self.shared.borrow().spots.as_ref()).is_some_and(|spots| spots.borrow().alt);
                let line = native_theme::fonts::mnemonic_line_shown(look.mnemonic, alt);
                let place = if look.rtl { Place::End } else { Place::Start };
                let line = line.then_some(MnemonicLineHost::MenuEntry);
                look.label
                    .draw_marked(renderer, (label, marks), line, at, place, color, clip);
            }
            None => look.label.draw(renderer, label, at, color, clip),
        }
        if let Some(shortcut) = shortcut {
            look.shortcut.draw(
                renderer,
                shortcut,
                Point::new(self.shortcut_x(renderer, item, shortcut), shortcut_middle),
                pick(&look.shortcuts).map_or(color, ink),
                clip,
            );
        }
        if *submenu {
            let side = look.arrow_side(renderer);
            let [_, trailing] = look.sides();
            let from_end = match look.arrow_column {
                Some([from, width]) => from + width / 2.0,
                None => trailing + side / 2.0,
            };
            let x = look.part_x(item, item.width - from_end, 0.0);
            let paint = look.arrows.get(i).copied().unwrap_or_default();
            let arrow_color = paint.over(color);
            match &look.arrow {
                Some(arrow) => arrow.draw(
                    renderer,
                    Point::new(x, centre),
                    arrow_color,
                    paint.opacity,
                    *viewport,
                ),
                None => renderer.fill_text(
                    text::Text {
                        content: if look.rtl {
                            Renderer::SCROLL_LEFT_ICON.to_string()
                        } else {
                            Renderer::SCROLL_RIGHT_ICON.to_string()
                        },
                        bounds: Size::new(side, side),
                        size: Pixels(side),
                        line_height: text::LineHeight::default(),
                        font: Renderer::ICON_FONT,
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Basic,
                        wrapping: text::Wrapping::None,
                    },
                    Point::new(x, centre),
                    arrow_color,
                    clip,
                ),
            }
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for EntryWidget<Message>
where
    Message: Clone,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut shared = self.shared.borrow_mut();
        let width = match shared.width {
            Some(width) if self.index != 0 => width,
            _ => {
                let width = self.look.measure(renderer, &shared);
                shared.width = Some(width);
                width
            }
        };
        let height = match shared.texts.get(self.index) {
            Some(texts) => self.look.entry_height(renderer, texts),
            None => return layout::Node::new(Size::ZERO),
        };
        if let Some(slot) = shared.heights.get_mut(self.index) {
            *slot = height;
        }
        let [left, right] = self.look.inset;
        layout::Node::new(limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(left + width + right, self.lead + height),
        ))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let item = self.item(layout.bounds());
        let bounds = match self.drawn {
            Drawn::Separator => self.separator_line(item),
            Drawn::Row { .. } | Drawn::Section(_) => item,
        };
        operation.container(self.id.as_ref(), bounds);
        let texts = self.texts(renderer, item);
        if !texts.is_empty() {
            operation.traverse(&mut |operation| {
                for (bounds, content) in &texts {
                    operation.text(None, *bounds, content);
                }
            });
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let enabled = self.enabled();
        let bounds = self.item(layout.bounds());
        let Drawn::Row { on_press, .. } = &self.drawn else {
            return;
        };
        let (spots, depth) = {
            let shared = self.shared.borrow();
            (shared.spots.clone(), shared.depth)
        };
        let Some(state) = state_mut::<RowState>(tree) else {
            return;
        };
        // A key triggers this row ([`Delayed::key`]) on the redraw the bar's
        // overlay hands every open menu's rows.
        if let Some(spots) = &spots {
            let fired = {
                let mut record = spots.borrow_mut();
                let fired = record.trigger == Some((depth, self.index));
                if fired {
                    record.trigger = None;
                }
                fired
            };
            if fired {
                if enabled && let Some(message) = on_press {
                    shell.publish(message.clone());
                    spots.borrow_mut().acted = true;
                }
                return;
            }
        }
        // `iced_aw` hands a redraw of the row whose submenu is open the
        // pointer at that row's centre as it laid the row out; a bar hands
        // its menus the pointer where the row drawn under it is laid out
        // ([`Delayed::back`]), and the menu of [`panel`] in an application's
        // bar is on a row where the row is drawn.
        let over = cursor.is_over(self.met(bounds, spots.is_some()));
        if let Some(spots) = &spots
            && let Some(openers) = &mut spots.borrow_mut().openers
        {
            if cursor.is_over(bounds) {
                openers.push((depth, self.own(layout.bounds())));
            }
            return;
        }
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => state.hovered = over,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if over && enabled && on_press.is_some() {
                    state.pressed = true;
                    state.press = spots.as_ref().map(|spots| spots.borrow().press);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if spots.is_some() => {
                if let Some(spots) = &spots {
                    let (chosen, held) = {
                        let record = spots.borrow();
                        let held =
                            state.pressed && record.down && Some(record.press) == state.press;
                        (record.release == Some(depth), held)
                    };
                    state.pressed = false;
                    let acts = over && enabled && (chosen || held);
                    if acts && let Some(message) = on_press {
                        shell.publish(message.clone());
                        spots.borrow_mut().acted = true;
                    }
                    if held || acts {
                        shell.capture_event();
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if state.pressed {
                    state.pressed = false;
                    if over && let Some(message) = on_press {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
            Event::Mouse(mouse::Event::CursorMoved { .. }) if over != state.hovered => {
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // KDE's menu is a window of its own, laid by rule WIN: its panel,
        // which `iced_aw` paints none of ([`style`]), at the window's box,
        // painted by the first entry drawn in a frame in a layer of its own,
        // and each entry in one after it, moved with the panel and as much
        // wider, as `iced_aw` cuts them to the entries' box. A bar's menu
        // takes its entries' box from the overlay's layout ([`Record`]), the
        // menu of [`panel`] in an application's bar from its entries.
        let laid = layout.bounds();
        let own_panel = self.own_panel(laid);
        let placed = {
            let mut shared = self.shared.borrow_mut();
            let first_of_own = !shared.last.is_some_and(|(last, foot)| {
                last.checked_add(1) == Some(self.index) && laid.y > foot - crate::scale::WHOLE
            });
            shared.last = Some((self.index, laid.y + laid.height));
            let spots = shared.spots.clone();
            let placed = match &spots {
                Some(spots) => {
                    let mut record = spots.borrow_mut();
                    let items = record.panels.get(shared.depth).copied().flatten();
                    items.map(|items| {
                        let (panel, window) =
                            panel_of(items, shared.pad, self.look.popup_placement);
                        let first = record
                            .painted
                            .get_mut(shared.depth)
                            .is_some_and(|painted| !std::mem::replace(painted, true));
                        (panel, window, first)
                    })
                }
                None => Some((own_panel.0, own_panel.1, first_of_own)),
            };
            let shift = placed.map(|(panel, window, _)| Shift::of(panel, window));
            shared.shift = shift;
            let shown = |laid: Rectangle| shift.map_or(laid, |shift| shift.shown(laid));
            if let Some(spots) = &spots {
                let mut record = spots.borrow_mut();
                if let Drawn::Row {
                    submenu, on_press, ..
                } = &self.drawn
                {
                    let own = self.own(laid);
                    record.rows.push(Spot {
                        bounds: own,
                        shown: shown(own),
                        depth: shared.depth,
                        submenu: *submenu,
                        acts: on_press.is_some() && !*submenu,
                        index: self.index,
                        enabled: on_press.is_some() || *submenu,
                    });
                }
                let item = self.item(laid);
                record.items.push(Placed {
                    laid: item,
                    shown: shown(item),
                    depth: shared.depth,
                });
            }
            let [above, below] = shared.pad;
            placed.map(|(panel, window, first)| {
                let items = Rectangle {
                    y: panel.y + above,
                    height: (panel.height - above - below).max(0.0),
                    ..panel
                };
                (Shift::of(panel, window), window, items, first)
            })
        };
        let laid_item = self.item(laid);
        // The item as drawn, before it is moved with the panel: as much
        // wider as the panel.
        let item = match placed {
            Some((shift, ..)) => Rectangle {
                width: laid_item.width + shift.wider,
                ..laid_item
            },
            None => laid_item,
        };
        let look = &*self.look;
        let clip = viewport.intersection(&item).unwrap_or(item);
        let rule = || iced_widget::rule::default(theme).color;
        let content = |renderer: &mut Renderer| match &self.drawn {
            Drawn::Row { .. } => {
                // A row under a deeper menu that lies over it is not under
                // the pointer there.
                let covered = {
                    let shared = self.shared.borrow();
                    let pointed = shared.spots.as_ref().and_then(|s| s.borrow().pointed);
                    pointed.is_some_and(|depth| depth > shared.depth)
                };
                let cursor = if covered {
                    mouse::Cursor::Unavailable
                } else {
                    cursor
                };
                // While the keys lead, the row they made current in each
                // open menu is the highlighted one, wherever the pointer is,
                // as `QMenu`'s one current action ([`Keyed`]).
                let keyed = {
                    let shared = self.shared.borrow();
                    let depth = shared.depth;
                    shared.spots.as_ref().and_then(|spots| {
                        let record = spots.borrow();
                        let levels = record.keyed.as_ref()?;
                        Some(levels.get(depth).copied().flatten() == Some(self.index))
                    })
                };
                if let Some(current) = keyed {
                    let i = match (self.enabled(), current) {
                        (false, _) => 3,
                        (true, true) => 1,
                        (true, false) => 0,
                    };
                    self.draw_row(renderer, i, item, style.text_color, viewport);
                } else if let Some(row) = state_of::<RowState>(tree) {
                    let elsewhere = self.elsewhere(laid, cursor);
                    let over = cursor.is_over(self.shown(laid_item));
                    let i = self.state(row, over, elsewhere);
                    self.draw_row(renderer, i, item, style.text_color, viewport);
                }
            }
            Drawn::Separator => {
                let (bounds, color) = pen_drawn(
                    self.separator_line(item),
                    false,
                    PenAt::Drawn,
                    look.separator.fill.unwrap_or_else(rule),
                );
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    },
                    ink(color),
                );
            }
            Drawn::Section(label) => {
                let s = &look.section;
                let [top, right, bottom, left] = s.padding;
                let inner = Rectangle {
                    x: item.x + left,
                    y: item.y + top,
                    width: (item.width - left - right).max(0.0),
                    height: (item.height - top - bottom).max(0.0),
                };
                let centre = inner.center_y();
                let color = s.color.map_or(style.text_color, ink);
                let width = s.text.width(renderer, label);
                let at = Point::new(look.part_x(inner, 0.0, width), centre);
                s.text.draw(renderer, label, at, color, clip);
                let from = width + s.gap;
                let long = (inner.width - from).max(0.0);
                let line = look.separator.line;
                let (bounds, color) = pen_drawn(
                    Rectangle {
                        x: look.part_x(inner, from, long),
                        y: centre - line / 2.0,
                        width: long,
                        height: line,
                    },
                    false,
                    PenAt::Drawn,
                    look.separator.fill.unwrap_or_else(rule),
                );
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    },
                    ink(color),
                );
            }
        };
        let Some((shift, window, items, first)) = placed else {
            content(renderer);
            return;
        };
        if first {
            paint_panel(renderer, theme, look, window);
        }
        renderer.with_layer(shift.shown(items), |renderer| {
            renderer.with_translation(shift.moved, content);
        });
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let pressable = matches!(
            &self.drawn,
            Drawn::Row {
                on_press: Some(_),
                ..
            }
        );
        let in_bar = self.shared.borrow().spots.is_some();
        if pressable && cursor.is_over(self.met(self.item(layout.bounds()), in_bar)) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// `entries` as one `iced_aw` menu of `look`, `offset` from the item that
/// opens it where set (`iced_aw`'s own, none, where not), `depth` menus
/// below a title's, its rows recorded in `spots` as drawn where set.
fn menu_of<'a, Message, Renderer>(
    look: &Rc<MenuLook>,
    entries: Vec<Entry<'a, Message, Renderer>>,
    offset: Option<f32>,
    (depth, spots): (usize, Option<&Spots>),
) -> Menu<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let texts: Vec<Texts> = entries
        .iter()
        .map(|entry| match &entry.kind {
            Kind::Row(row) => Texts::Row {
                label: row.label.clone(),
                shortcut: row.shortcut.clone(),
            },
            Kind::Separator => Texts::Separator,
            Kind::Section(label) => Texts::Section(label.clone()),
        })
        .collect();
    let rows = || {
        entries.iter().filter_map(|entry| match &entry.kind {
            Kind::Row(row) => Some(row),
            Kind::Separator | Kind::Section(_) => None,
        })
    };
    let count = texts.len();
    let ([pad_top, bottom], lead) = look.pads(depth);
    let shared = Rc::new(RefCell::new(Shared {
        icons: rows().any(|row| row.icon.is_some()),
        checks: rows().any(|row| row.check.is_some()),
        submenus: rows().any(|row| !row.submenu.is_empty()),
        texts,
        width: None,
        heights: vec![0.0; count],
        last: None,
        shift: None,
        depth,
        pad: [pad_top, bottom],
        lead,
        spots: spots.cloned(),
    }));
    let submenu_offset = look.submenu_offset.map(|[x, _]| x);
    let items = entries
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            let (drawn, submenu) = match entry.kind {
                Kind::Row(row) => {
                    let submenu = (!row.submenu.is_empty()).then_some(row.submenu);
                    (
                        Drawn::Row {
                            label: row.label,
                            marks: row.marks,
                            icon: row.icon,
                            shortcut: row.shortcut,
                            check: row.check,
                            on_press: row.on_press,
                            submenu: submenu.is_some(),
                        },
                        submenu,
                    )
                }
                Kind::Separator => (Drawn::Separator, None),
                Kind::Section(label) => (Drawn::Section(label), None),
            };
            // A click closes the menu on a row that publishes a message
            // and opens no menu, as Breeze's does, and on nothing else; in
            // a bar's menus the bar's overlay closes them ([`Delayed`]).
            let closes = spots.is_none()
                && matches!(
                    drawn,
                    Drawn::Row {
                        on_press: Some(_),
                        submenu: false,
                        ..
                    }
                );
            let widget = Element::new(EntryWidget {
                index,
                lead: if index == 0 { lead } else { 0.0 },
                id: entry.id,
                drawn,
                look: Rc::clone(look),
                shared: Rc::clone(&shared),
            });
            match submenu {
                Some(entries) => Item::with_menu(
                    widget,
                    menu_of(
                        look,
                        entries,
                        submenu_offset,
                        (depth.saturating_add(1), spots),
                    ),
                ),
                None => Item::new(widget),
            }
            .close_on_click(closes)
        })
        .collect();
    let menu = Menu::new(items).width(Length::Shrink).padding(Padding {
        top: pad_top,
        right: 0.0,
        bottom,
        left: 0.0,
    });
    match offset {
        Some(offset) => menu.offset(offset),
        None => menu,
    }
}

/// `entries` as the menu of a title: `iced_aw`'s `Menu`, its entries the
/// crate's ([`Entry`]), each as wide as the widest, with the panel's side
/// padding and line inside them and its top and bottom padding and line
/// `iced_aw`'s padding of the menu; its offset that top padding and line,
/// so the panel starts at its title's foot. A row's submenu lies
/// `menu.submenu_offset`'s first number from it (`iced_aw`'s own, none,
/// where unstated), its panel's top the second number below that row's
/// top; a number that lifts the panel above the row by more than its top
/// padding and line is drawn as that much, since `iced_aw` keeps the first
/// row no higher than the row that opened it. An application that hangs
/// the menu under a row of
/// its own sets [`Menu::offset`] on what it gets. Pair it with [`style`],
/// under which `iced_aw` paints no panel: the first entry drawn paints it,
/// its fill, line and shadow, from the entries' heights, and below scale 1
/// lays it as KDE lays a window, the entries moved with it (rule WIN). The
/// bar keeps `iced_aw`'s default `DrawPath::FakeHovering`: under
/// `DrawPath::Backdrop` the panel the first entry paints lies over the
/// backdrop `iced_aw` draws under the row whose submenu is open. No
/// entries give no menu (`None`): give such a title `Item::new`, as
/// `iced_aw` cannot lay out a menu with none (iced_aw 0.14.1
/// `Menu::layout` indexes its first entry), and [`bar`] opens no menu for
/// it. Its keys and its rows' letters are led by the connector's bar
/// ([`bar`], [`mnemonic_bar`]); in an application's own `iced_aw`
/// `MenuBar` no key reaches its rows, and a context menu is [`context`]'s.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menu in a form
/// the painter cannot draw.
pub fn panel<'a, Message, Renderer>(
    r: &ResolvedTheme,
    entries: Vec<Entry<'a, Message, Renderer>>,
) -> Mapped<Option<Menu<'a, Message, Theme, Renderer>>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let [top, _] = look.vertical;
    Ok((!entries.is_empty()).then(|| menu_of(&look, entries, Some(top), (0, None))))
}

/// The `MenuBar` style to pair with [`panel`]: `crate::styles::aw::menu`'s
/// with no panel, which the menu's entries paint ([`panel`]): no fill, no
/// line, and no `iced_aw` shadow under a panel whose shadow the theme
/// states.
///
/// # Errors
///
/// As `crate::styles::aw::menu`, or where the theme states the menu's
/// shadow in a form the painter cannot draw.
pub fn style(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style + Clone + use<>,
> {
    let mut source = crate::mapping::styles::aw::menu_source(r)?;
    if menu_look(r)?.shadow.is_some() {
        source.shadow = Some(iced_core::Shadow::default());
    }
    let style = crate::toolkit::styles::aw::menu_from(&source);
    Ok(
        move |theme: &Theme, status| iced_aw::style::menu_bar::Style {
            menu_background: Background::Color(Color::TRANSPARENT),
            menu_border: Border::default(),
            ..style(theme, status)
        },
    )
}

/// The style of a menu bar's title `index`: no fill at rest, its label
/// `menu.item_label(NONE).color`; under the pointer
/// `menu_bar.item(HOVER).fill`, else `menu.item(HOVER).fill`, lettered
/// `menu_bar.item_label(HOVER).color`, else `menu.item_label(HOVER).color`;
/// while its menu is open (`open`) or the title is pressed
/// `menu_bar.item(OPEN).fill`, else the hover fill, lettered
/// `menu_bar.item_label(OPEN).color`, else `menu.item_label(HOVER).color`;
/// in a disabled bar `menu_bar.item(DISABLED).fill`, lettered
/// `menu_bar.item_label(DISABLED).color`, else
/// `menu.item_label(DISABLED).color`, the title `open` names, there the one
/// under the pointer, asked with `HOVER` too; rounded by `menu.item(NONE).corners`, else `menu.panel(NONE)`'s; each
/// property a status leaves unstated iced's own flat button's
/// (`button::text`).
fn title_style(
    r: &ResolvedTheme,
    index: usize,
    open: Rc<Cell<Option<usize>>>,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    use iced_widget::button::{self, Status};
    let (m, b) = (&r.menu, &r.menu_bar);
    let label = text_color_of(&m.item_label(WidgetState::NONE));
    let hover = state_fill_of(&b.item(WidgetState::HOVER), "menu_bar.item(HOVER).fill")?.or(
        state_fill_of(&m.item(WidgetState::HOVER), "menu.item(HOVER).fill")?,
    );
    let open_fill =
        state_fill_of(&b.item(WidgetState::OPEN), "menu_bar.item(OPEN).fill")?.or(hover);
    let menu_lit = state_text_color_of(&m.item_label(WidgetState::HOVER));
    let hover_label = state_text_color_of(&b.item_label(WidgetState::HOVER)).or(menu_lit);
    let open_label = state_text_color_of(&b.item_label(WidgetState::OPEN)).or(menu_lit);
    let disabled = |state: WidgetState, home: &'static str| -> Mapped<_> {
        let label = state_text_color_of(&b.item_label(state))
            .or_else(|| state_text_color_of(&m.item_label(WidgetState::DISABLED)));
        Ok((state_fill_of(&b.item(state), home)?, label))
    };
    let disabled = [
        disabled(WidgetState::DISABLED, "menu_bar.item(DISABLED).fill")?,
        disabled(
            WidgetState::DISABLED | WidgetState::HOVER,
            "menu_bar.item(HOVER|DISABLED).fill",
        )?,
    ];
    let radius =
        radius_of(&m.item(WidgetState::NONE)).or_else(|| radius_of(&m.panel(WidgetState::NONE)));
    Ok(move |theme: &Theme, status: Status| {
        let shown = match status {
            Status::Disabled => status,
            _ if open.get() == Some(index) => Status::Pressed,
            _ => status,
        };
        let rest = button::text(theme, Status::Active);
        let own = button::text(theme, shown);
        let (fill, text) = match shown {
            Status::Active => (None, None),
            Status::Hovered => (hover, hover_label),
            Status::Pressed => (open_fill, open_label),
            Status::Disabled if open.get() == Some(index) => disabled[1],
            Status::Disabled => disabled[0],
        };
        button::Style {
            background: in_state(
                fill.map(|fill| Some(iced_core::Background::Color(fill))),
                None,
                (rest.background, own.background),
            ),
            text_color: in_state(
                text,
                label.unwrap_or(rest.text_color),
                (rest.text_color, own.text_color),
            ),
            border: match radius {
                Some(radius) => own.border.rounded(radius),
                None => own.border,
            },
            ..own
        }
    })
}

/// A menu bar of `menus`, each a title and the entries of its menu
/// ([`panel`]), in `iced_aw`'s `MenuBar` styled by [`style`]: each title
/// the crate's button in `menu_bar.item` and `.item_label`, padded by
/// `menu_bar.item(NONE).padding`'s stated sides, else the rows'; no title
/// is a Tab stop and none looks disabled ([`bar_disabled`] draws a disabled
/// bar). A submenu opens `timings.menu_hover_open_ms` after the pointer came
/// to rest on its row, and stays `timings.menu_hover_close_ms` after it went
/// elsewhere in that row's menu, unless it reached the submenu; each where
/// stated, else as `iced_aw` has it. The title whose menu is open is
/// drawn as the bar's current item whether or not the pointer is on it:
/// `iced_aw` keeps its open title to itself, so the bar is wrapped in a
/// widget that follows it by the bar's own rules and tells the titles
/// through a cell they share. A click in an open menu on none of its
/// items closes the menus, as Qt's menu does. A title with no entries
/// opens no menu, which `iced_aw` cannot lay out, and is lit as an open
/// title until another title's menu opens or, once a menu has opened since
/// the bar opened, Escape clears the bar, as KDE's (K555 to K557). Escape closes a title's open menu and clears the
/// bar (K556).
///
/// From right to left the first title is the rightmost and the rows are
/// mirrored, a submenu's arrow pointing left. `iced_aw` opens a menu and
/// its submenus towards the window's wider side of the title, so they open
/// to the left where the bar is in the window's right half.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menus or the
/// titles in a form the painter cannot draw.
pub fn bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<Titled<'a, Message, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    bar_recording(r, menus, Vec::new(), Spots::default())
}

/// A menu bar as [`bar`] makes it, each title shown from a label read as
/// KDE's Qt reads a label with mnemonics, in `menu.item_label(NONE)`'s
/// text: `&x` marks x, the first mark its key, and `&&` is a literal `&`;
/// the marks are not shown (kde-more.md K257, K599 to K602). Its entries
/// read theirs where [`Entry::mnemonic`] made them.
///
/// Where the theme states a mnemonic mode (`typography.mnemonic_underline`:
/// KDE's `[Style] MnemonicsMode`), the marked characters of the titles and
/// of the open menus' rows are underlined while Alt is held, always or
/// never, as it says (K593 to K595), and the keys work under each mode
/// (K595): Alt and a title's letter opens its menu with its first row
/// current, titles sharing the letter in turn (K171, K590, K605); in an
/// open menu a row's letter, with Alt or not, triggers it and closes every
/// menu, or opens its submenu with the submenu's first row current, and
/// rows sharing a letter become current in turn (K580, K591, K606, K607,
/// K642); a letter no enabled row marks, another title's among them, does
/// nothing (K580, K608); Alt alone does nothing but show the line (K171,
/// K593). What each key does is `native_theme::fonts`' mnemonic functions'.
/// Where the theme states no mode, no line shows and no key reacts. The
/// application writes the `&`s, as in Qt: the connector chooses no letter
/// itself, as KDE's application framework does (K588, K589).
///
/// # Errors
///
/// As [`bar`].
pub fn mnemonic_bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<(&str, Vec<Entry<'a, Message, Renderer>>)>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    mnemonic_bar_recording(r, menus, Spots::default())
}

/// [`mnemonic_bar`], its open menus recording themselves in `spots`.
fn mnemonic_bar_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<(&str, Vec<Entry<'a, Message, Renderer>>)>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let text = TextLook::of(r, &r.menu.item_label(WidgetState::NONE));
    let mode = r.typography.mnemonic_underline;
    let mut marks = Vec::with_capacity(menus.len());
    let menus = menus
        .into_iter()
        .map(|(label, entries)| {
            let (shown, read) = Marks::read(label);
            marks.push(read.key);
            let title = MarkedTitle {
                text,
                shown,
                marks: read,
                mode,
                spots: Rc::clone(&spots),
            };
            (Element::new(title), entries)
        })
        .collect();
    bar_recording(r, menus, marks, spots)
}

/// [`bar`], its titles marking `marks` in the bar's order (none where
/// empty), its open menus recording themselves in `spots`.
fn bar_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<Titled<'a, Message, Renderer>>,
    marks: Vec<Option<char>>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let open = Rc::new(Cell::new(None));
    let [top, _] = look.vertical;
    let mut roots = Vec::with_capacity(menus.len());
    let mut empty = Vec::with_capacity(menus.len());
    let mut keys = Vec::with_capacity(menus.len());
    let marks = from_start(marks, look.rtl);
    for (index, (title, entries)) in from_start(menus, look.rtl).into_iter().enumerate() {
        let title = title_button(r, &look, (index, &open), title, true)?;
        empty.push(entries.is_empty());
        keys.push(key_entries(&entries));
        // A title with no entries opens no menu: `iced_aw` cannot lay one
        // out (`Menu::layout` indexes its first entry).
        roots.push(if entries.is_empty() {
            Item::new(title)
        } else {
            Item::with_menu(title, menu_of(&look, entries, Some(top), (0, Some(&spots))))
        });
    }
    // The menus paint their panels themselves, as KDE lays a window.
    let bar = MenuBar::new(roots).style(style(r)?);
    let wait = |ms: Option<u32>| ms.map(|ms| Duration::from_millis(u64::from(ms)));
    Ok(Element::new(Titles {
        content: bar.into(),
        open,
        empty,
        keys: keys.into(),
        marks: marks.into(),
        spots,
        delay: wait(r.timings.menu_hover_open_ms),
        close: wait(r.timings.menu_hover_close_ms),
        enabled: true,
        look: Some(look),
    }))
}

/// A [`mnemonic_bar`]'s title: the text its label shows, laid out as the
/// unsplit text (kde-more.md K638), in the colour its button hands it,
/// its marked characters underlined where the theme's mode `mode` and Alt
/// held say (`fonts::mnemonic_line_shown`, K593 to K595), Alt as the bar
/// records it. While the line shows, the pieces Qt draws it in are
/// centred on the width they are drawn at, in either direction (K638).
struct MarkedTitle {
    text: TextLook,
    shown: String,
    marks: Marks,
    mode: Option<native_theme::MnemonicUnderline>,
    spots: Spots,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MarkedTitle
where
    Renderer: text::Renderer<Font = iced_core::Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = self.text.size(renderer);
        let laid = Size::new(self.text.width(renderer, &self.shown), self.text.line(size));
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, laid))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let alt = self.spots.borrow().alt;
        let line = native_theme::fonts::mnemonic_line_shown(self.mode, alt);
        self.text.draw_marked(
            renderer,
            (&self.shown, &self.marks),
            line.then_some(MnemonicLineHost::MenuBarTitle),
            Point::new(bounds.x, bounds.center_y()),
            Place::Centre,
            style.text_color,
            *viewport,
        );
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        operation.text(None, layout.bounds(), &self.shown);
    }
}

/// A bar's `titles` as they stand from its left edge: the first one last in
/// a right-to-left context (`rtl`).
fn from_start<T>(mut titles: Vec<T>, rtl: bool) -> Vec<T> {
    if rtl {
        titles.reverse();
    }
    titles
}

/// A bar's title `title`, the `index`th, which reads the open one in
/// `open`.
fn title_button<'a, Message, Renderer>(
    r: &ResolvedTheme,
    look: &MenuLook,
    (index, open): (usize, &Rc<Cell<Option<usize>>>),
    title: Element<'a, Message, Theme, Renderer>,
    enabled: bool,
) -> Mapped<Button<'a, Message, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let padding = stated_sides(&r.menu_bar.item(WidgetState::NONE), look.padding);
    let style = title_style(r, index, Rc::clone(open))?;
    Ok(Button::of_style(style, padding, title, enabled))
}

/// A disabled menu bar of `titles`, laid out as [`bar`]: the bar in
/// `menu_bar.bar(DISABLED)`, each title in `menu_bar.item(DISABLED)` and
/// `.item_label(DISABLED)`, else `menu.item_label(DISABLED)`, with `HOVER`
/// beside it under the pointer. It opens no menu and takes no press and no
/// key.
///
/// # Errors
///
/// As [`bar`].
pub fn bar_disabled<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    bar_disabled_recording(r, titles, Spots::default())
}

/// A disabled menu bar as [`bar_disabled`] makes it, each title shown from
/// a label read as [`mnemonic_bar`] reads it. It takes no key: a letter a
/// title marks goes on past it to the window, as a disabled KDE bar's
/// (kde-more.md K690: the bar is passed to `native_theme::fonts`'
/// mnemonic functions with no titles, not as titles each disabled), and
/// where the theme states a mnemonic mode its titles' marked characters
/// are underlined as an enabled bar's, in the disabled title's colour,
/// while Alt is held, always or never, as it says (K609, K690).
///
/// # Errors
///
/// As [`bar`].
pub fn mnemonic_bar_disabled<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<&str>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let text = TextLook::of(r, &r.menu.item_label(WidgetState::NONE));
    let mode = r.typography.mnemonic_underline;
    let spots = Spots::default();
    let titles = titles
        .into_iter()
        .map(|label| {
            let (shown, marks) = Marks::read(label);
            Element::new(MarkedTitle {
                text,
                shown,
                marks,
                mode,
                spots: Rc::clone(&spots),
            })
        })
        .collect();
    bar_disabled_recording(r, titles, spots)
}

/// [`bar_disabled`], its titles reading Alt from `spots`.
fn bar_disabled_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<Element<'a, Message, Theme, Renderer>>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = menu_look(r)?;
    let pointed = Rc::new(Cell::new(None));
    let mut roots = Vec::with_capacity(titles.len());
    for (index, title) in from_start(titles, look.rtl).into_iter().enumerate() {
        let title = title_button(r, &look, (index, &pointed), title, false)?;
        roots.push(Item::new(title));
    }
    let mut source = crate::mapping::styles::aw::menu_source(r)?;
    source.bar = crate::fill_of(
        &r.menu_bar.bar(WidgetState::DISABLED),
        "menu_bar.bar(DISABLED).fill",
    )?;
    let bar = MenuBar::new(roots).style(crate::toolkit::styles::aw::menu_from(&source));
    Ok(Element::new(Titles {
        content: bar.into(),
        open: pointed,
        empty: Vec::new(),
        keys: Rc::from([]),
        marks: Rc::from([]),
        spots,
        delay: None,
        close: None,
        enabled: false,
        look: None,
    }))
}

/// A menu bar that tells its titles which one has its menu open.
///
/// `iced_aw`'s `MenuBar` keeps its open title to itself (`MenuBarState` is
/// private, iced_aw 0.14.1 `src/widget/menu/menu_bar.rs`) and styles only
/// the fill under it. This follows the bar by the bar's own rules: it is
/// open while it has an overlay; the release that opens it, and a pointer
/// move over the bar while it is open, make the title under the pointer
/// the open one (`menu_bar.rs`, `try_open_menu` in
/// `src/widget/menu/common.rs`), and a move onto the bar off every title
/// makes none the open one, as `iced_aw` then closes the menu: the title
/// drawn open is the one whose menu is shown, or one with no entries
/// (`empty`), which opens no menu. Such a title, clicked or reached from an
/// open menu, holds the bar open with no menu as KDE's bar does (K555 to
/// K557): a press or a click on it, a press off the bar and the pointer
/// leaving the bar leave it lit, the pointer onto another title opens that
/// title's menu, and Escape clears the bar once a menu has opened since
/// the bar opened. Its
/// open menus wait `timings.menu_hover_open_ms` before they open a submenu
/// under the pointer and `timings.menu_hover_close_ms` before they close
/// one it left ([`Delayed`]). Where not `enabled` it opens nothing, and the
/// cell holds the title under the pointer as drawn.
struct Titles<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    open: Rc<Cell<Option<usize>>>,
    /// Whether each title, from the bar's left edge, has no entries.
    empty: Vec<bool>,
    /// What each title's entries are to the keys, from the bar's left edge.
    keys: Rc<[Vec<KeyEntry>]>,
    /// Each title's mnemonic ([`mnemonic_bar`]), from the bar's left edge.
    marks: Rc<[Option<char>]>,
    spots: Spots,
    delay: Option<Duration>,
    close: Option<Duration>,
    enabled: bool,
    look: Option<Rc<MenuLook>>,
}

/// A bar's titles as the mnemonics see them, in the bar's order (its
/// first title the rightmost where `rtl`), from `marks` and `keys` as they
/// stand from its left edge.
fn title_items(marks: &[Option<char>], keys: &[Vec<KeyEntry>], rtl: bool) -> Vec<MnemonicItem> {
    let items = keys
        .iter()
        .enumerate()
        .map(|(index, entries)| {
            let mark = marks.get(index).copied().flatten();
            MnemonicItem::new(mark, true, !entries.is_empty())
        })
        .collect();
    from_start(items, rtl)
}

/// The title at `index` in a bar of `count` titles in the bar's order, as
/// it stands from the bar's left edge, or the other way: the same index
/// left to right, mirrored right to left.
fn bar_order(index: usize, count: usize, rtl: bool) -> Option<usize> {
    if rtl {
        count.checked_sub(1)?.checked_sub(index)
    } else {
        Some(index)
    }
}

/// The wait of a bar's open menus: the submenu row the pointer rests on
/// and the redraw at which it got there, the submenu row last let open,
/// with its menu's depth, the open submenu the pointer left, and the depth
/// of the menu the left button went down in. With it the title whose menu
/// is open, which a bar built anew while it is open takes from here, and
/// whether a menu has opened since the bar opened, which gives the bar the
/// keys (K555 to K557). And what the keys lead ([`Keyed`]), the title a
/// key moves to, which the bar opens at the next event it is handed
/// ([`Titles::switch`]), and whether the bar holds the keyboard focus, which
/// a key or the pointer moving it from one title to another gives it and a
/// press off the closed bar takes (K634, K635, K557).
#[derive(Debug, Default)]
struct Wait {
    title: Option<usize>,
    menued: bool,
    keyed: Option<Keyed>,
    switch: Option<usize>,
    focus: bool,
    /// Whether another widget held the keyboard focus at the last key
    /// press the bar took, as a [`crate::window_scale`] round the window
    /// found ([`crate::scale::focus_held`]); a key moving the bar then
    /// gives it no focus (KQ-W-4).
    others: bool,
    /// Whether Alt is held, which a bar made anew at a view hands its
    /// [`Record`] (kde-more.md K593: the line shows while Alt is held).
    alt: bool,
    resting: Option<(Rectangle, Option<Instant>)>,
    released: Option<(Rectangle, usize)>,
    left: Option<Closing>,
    pressed: Option<usize>,
}

impl Wait {
    /// A wait with nothing open, the bar's keyboard focus and another
    /// widget's and Alt's state kept.
    fn kept(&self) -> Self {
        Self {
            focus: self.focus,
            others: self.others,
            alt: self.alt,
            ..Self::default()
        }
    }
}

thread_local! {
    /// Each letter an Alt+letter last opened or lit a title with in any bar
    /// of the thread, in lower case, and that title, in its bar's order:
    /// the letter's next press takes the next title sharing it, whatever
    /// letters came between, and a bar made anew, in a new window too,
    /// takes the letter's turn on from there where that title shares the
    /// letter in it, as a new window's first Alt+F in the same process opens
    /// the title after the one the last Alt+F opened (kde-more.md K605). One
    /// state for the process's bars, as K605 measured; two windows' bars
    /// sharing it at once was not measured.
    static LAST_TITLES: RefCell<Vec<(char, usize)>> = const { RefCell::new(Vec::new()) };
}

/// `letter`'s last title in `letters`.
fn last_of(letters: &[(char, usize)], letter: char) -> Option<usize> {
    letters
        .iter()
        .find(|(each, _)| *each == letter)
        .map(|&(_, title)| title)
}

/// `letters` with `letter`'s last title `title`.
fn set_last(letters: &mut Vec<(char, usize)>, letter: char, title: usize) {
    match letters.iter_mut().find(|(each, _)| *each == letter) {
        Some(last) => last.1 = title,
        None => letters.push((letter, title)),
    }
}

/// The title `letter`'s Alt+letter last opened or lit in any bar of the
/// thread ([`LAST_TITLES`]), where it is one of `titles` that marks
/// `letter`: a bar's titles may change between its views, and a title that
/// does not mark the letter is dropped, not handed to core, which would
/// answer nothing and leave the letter dead.
fn last_title(titles: &[MnemonicItem], letter: char) -> Option<usize> {
    let marks = |last: &usize| {
        titles
            .get(*last)
            .and_then(|title| title.mark)
            .is_some_and(|mark| mark.to_lowercase().eq(letter.to_lowercase()))
    };
    LAST_TITLES
        .with(|letters| last_of(&letters.try_borrow().ok()?, letter))
        .filter(marks)
}

/// What a key meets of one entry of a bar's menu: whether a key can make it
/// current (a row that publishes a message or opens a submenu; not a
/// separator, a heading or a disabled row: K573), whether it publishes one,
/// its mnemonic ([`Entry::mnemonic`]) and its submenu's entries.
#[derive(Clone, Debug, Default, PartialEq)]
struct KeyEntry {
    enabled: bool,
    acts: bool,
    mark: Option<char>,
    submenu: Vec<KeyEntry>,
}

impl KeyEntry {
    /// The entry as the mnemonics see it.
    fn item(&self) -> MnemonicItem {
        MnemonicItem::new(self.mark, self.enabled, !self.submenu.is_empty())
    }
}

/// What each entry of `entries` is to the keys.
fn key_entries<Message, Renderer>(entries: &[Entry<'_, Message, Renderer>]) -> Vec<KeyEntry> {
    entries
        .iter()
        .map(|entry| match &entry.kind {
            Kind::Row(row) => KeyEntry {
                enabled: row.on_press.is_some() || !row.submenu.is_empty(),
                acts: row.on_press.is_some() && row.submenu.is_empty(),
                mark: row.marks.as_ref().and_then(|marks| marks.key),
                submenu: key_entries(&row.submenu),
            },
            Kind::Separator | Kind::Section(_) => KeyEntry::default(),
        })
        .collect()
}

/// What a key pressed with `modifiers` is to the mnemonics: Alt alone, or
/// the character it types with Alt and Shift held or not (Space types a
/// space: K600); `None` with Ctrl or the logo key held, which were not
/// measured as mnemonic keys (`native_theme::fonts::MnemonicKey`), and for
/// every other key. The character is the one `modified` types, the key
/// with Shift and AltGr applied: iced_winit 0.14.1 hands `key` without
/// them and no AltGr flag, so AltGr+o, `ó` on a Polish layout, is no `o`
/// (review 38, S1); Alt does not change it.
fn mnemonic_key(
    key: &keyboard::Key,
    modified: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<MnemonicKey> {
    if modifiers.control() || modifiers.logo() {
        return None;
    }
    let ch = match (key, modified) {
        (keyboard::Key::Named(keyboard::key::Named::Alt), _) => return Some(MnemonicKey::Alt),
        (keyboard::Key::Named(keyboard::key::Named::Space), _) => ' ',
        (keyboard::Key::Character(_), keyboard::Key::Character(text)) => text.chars().next()?,
        _ => return None,
    };
    Some(MnemonicKey::Char {
        ch,
        alt: modifiers.alt(),
        shift: modifiers.shift(),
    })
}

/// The open menus as the keys lead them, as KDE's (K573 to K578): the row
/// each open submenu opened from, by its menu's depth, and the current row
/// of the deepest menu, none before a key made one current.
#[derive(Clone, Debug, Default, PartialEq)]
struct Keyed {
    chain: Vec<usize>,
    current: Option<usize>,
}

/// The first of `entries` a key can make current.
fn first_current(entries: &[KeyEntry]) -> Option<usize> {
    entries.iter().position(|entry| entry.enabled)
}

/// The entry a key can make current next after `from` in `entries`, or
/// before it (`down` false), round from the last to the first (K573: Down
/// and Up wrap); the first or the last where none is current.
fn next_current(entries: &[KeyEntry], from: Option<usize>, down: bool) -> Option<usize> {
    let count = entries.len();
    let Some(from) = from else {
        return if down {
            first_current(entries)
        } else {
            entries.iter().rposition(|entry| entry.enabled)
        };
    };
    (1..=count)
        .filter_map(|step| {
            let ahead = if down {
                Some(step)
            } else {
                count.checked_sub(step)
            };
            from.checked_add(ahead?)?.checked_rem(count)
        })
        .find(|at| entries.get(*at).is_some_and(|entry| entry.enabled))
}

/// An open submenu that waits to close: the row it opened from, the depth of
/// that row's menu and the redraw that found the pointer gone.
#[derive(Clone, Copy, Debug)]
struct Closing {
    opener: Rectangle,
    depth: usize,
    since: Option<Instant>,
}

/// The state of a disabled bar: whether Alt is held, which a bar made anew
/// at a view hands its [`Record`] (kde-more.md K690: a disabled bar's
/// titles show the line while Alt is held), and no [`Wait`], so that the
/// menus of a bar that is disabled while one is open are gone with the
/// bar's own state.
#[derive(Default)]
struct Disabled {
    alt: bool,
}

/// The pointer off an open submenu and the row it opened from: that row, its
/// menu's depth, and a place on that menu's side away from the submenu,
/// which no line from that row to the submenu crosses (`iced_aw` keeps a
/// submenu open while the pointer is in the triangle of the last place on
/// its row and the submenu's near side, `SafeTriangle` in iced_aw 0.14.1
/// `src/widget/menu/common.rs`). It is at the pointer's height while the
/// pointer is in the menu, and beside every row that opens a submenu while
/// it is outside the menus; a menu of such rows alone, with no padding above
/// or below them, has none.
struct Left {
    opener: Rectangle,
    depth: usize,
    aside: Option<Point>,
    /// Whether the submenu lies to the right of the menu.
    rightward: bool,
    /// Whether the pointer is in none of the open menus.
    outside: bool,
}

/// The `x` in `area` farthest from its right side, or from its left.
fn far_side(area: Rectangle, from_right: bool) -> f32 {
    if from_right {
        area.x
    } else {
        (area.x + area.width).next_down()
    }
}

/// The boxes `iced_aw` lays the open menus' entries in, outermost first, of
/// the overlay's `layout`: the bar, its titles, then one node per open menu,
/// whose second child is that box (iced_aw 0.14.1
/// `src/widget/menu/menu_bar_overlay.rs`, `layout`; `menu_tree.rs`,
/// `Menu::layout`).
fn open_menus(layout: Layout<'_>) -> Vec<Option<Rectangle>> {
    layout
        .children()
        .nth(2)
        .map(|menus| {
            menus
                .children()
                .map(|menu| menu.children().nth(1).map(|items| items.bounds()))
                .collect()
        })
        .unwrap_or_default()
}

/// The title of the bar laid out at `layout` under `cursor`: the bar's
/// titles are its layout's first child's children.
fn title_at(layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
    title_among(layout.children().next(), cursor)
}

/// Which of the `titles` laid out is under `cursor`.
fn title_among(titles: Option<Layout<'_>>, cursor: mouse::Cursor) -> Option<usize> {
    titles?
        .children()
        .position(|title| cursor.is_over(title.bounds()))
}

impl<Message, Renderer> Titles<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    /// Opens the title `target` as a key moved the bar to it (K575,
    /// K629, K630): the menus open close and `target`'s opens with its
    /// first row current, or, where it has no entries, it is lit with none
    /// open; the bar then holds the keyboard focus, but where another widget
    /// held it at the last key press the bar took ([`Wait::others`], KQ-W-4,
    /// K634: the bar takes no focus from a line edit; without a
    /// [`crate::window_scale`] round the window the bar cannot know and
    /// takes it). `iced_aw` opens a title
    /// at a click alone, so the bar is handed the pointer off itself, which
    /// closes its menus, and a click on `target` (iced_aw 0.14.1
    /// `MenuBar::update`), its messages none of the application's.
    #[allow(clippy::too_many_arguments)]
    fn switch(
        &mut self,
        tree: &mut Tree,
        target: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some(title) = layout
            .children()
            .next()
            .and_then(|titles| titles.children().nth(target))
            .map(|title| title.bounds().center())
        else {
            return;
        };
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        let bounds = layout.bounds();
        let off = Point::new(bounds.x, bounds.y + bounds.height);
        let mut none = Vec::new();
        let mut quiet = Shell::new(&mut none);
        let content = self.content.as_widget_mut();
        for (event, at) in [
            (
                Event::Mouse(mouse::Event::CursorMoved { position: off }),
                off,
            ),
            (
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                title,
            ),
            (
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                title,
            ),
        ] {
            let cursor = mouse::Cursor::Available(at);
            content.update(
                child, &event, layout, cursor, renderer, clipboard, &mut quiet, viewport,
            );
        }
        shell.invalidate_layout();
        shell.request_redraw();
        self.open.set(Some(target));
        let current = self
            .keys
            .get(target)
            .and_then(|entries| first_current(entries));
        if let Some(wait) = state_mut::<Wait>(tree) {
            *wait = Wait {
                title: Some(target),
                menued: true,
                focus: wait.focus || !wait.others,
                keyed: current.map(|current| Keyed {
                    chain: Vec::new(),
                    current: Some(current),
                }),
                ..wait.kept()
            };
        }
    }

    /// Takes Alt and a letter pressed while every menu is closed, a title
    /// with no entries lit or not, where the theme's mnemonics take keys:
    /// whether it took it. What it does is
    /// `native_theme::fonts::mnemonic_on_closed_bar`'s: the title the letter
    /// marks opens with its first row current (K171, K590, K599), or, where
    /// it has no entries, is lit with none open as a click lights it, the
    /// bar not taking the keyboard focus (K653); titles sharing it in turn,
    /// the lit ones among them (K605, K654); Alt alone, a disabled title's
    /// letter and a letter no title marks open nothing, and the key goes on.
    /// A title a mnemonic opens from a lit one gives the bar the keyboard
    /// focus (K610 (6)); from a bar with none lit it leaves the focus as it
    /// was: which it holds then was not measured.
    #[allow(clippy::too_many_arguments)]
    fn mnemonic(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> bool {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        let Some(look) = self.look.as_ref().map(Rc::clone) else {
            return false;
        };
        let lit = self.open.get();
        let menu_open = lit.is_some_and(|title| !self.empty.get(title).copied().unwrap_or(false));
        if !self.enabled || menu_open || !native_theme::fonts::mnemonic_keys_active(look.mnemonic) {
            return false;
        }
        let Some(key @ MnemonicKey::Char { ch, alt: true, .. }) =
            mnemonic_key(key, modified_key, *modifiers)
        else {
            return false;
        };
        let letter: char = ch.to_lowercase().next().unwrap_or(ch);
        let Some(wait) = state_of::<Wait>(tree) else {
            return false;
        };
        let focus = wait.focus;
        let titles = title_items(&self.marks, &self.keys, look.rtl);
        let last = last_title(&titles, letter);
        let action = native_theme::fonts::mnemonic_on_closed_bar(&titles, key, last);
        match action {
            Some(MnemonicAction::OpenTitle(index) | MnemonicAction::LightTitle(index)) => {
                let Some(target) = bar_order(index, titles.len(), look.rtl) else {
                    return false;
                };
                if lit != Some(target) {
                    self.switch(tree, target, layout, renderer, clipboard, shell, viewport);
                }
                let lights = matches!(action, Some(MnemonicAction::LightTitle(_)));
                if let Some(wait) = state_mut::<Wait>(tree) {
                    wait.focus = focus || (lit.is_some() && !lights && !wait.others);
                    if lights {
                        wait.menued = false;
                    }
                }
                LAST_TITLES.with(|letters| {
                    if let Ok(mut letters) = letters.try_borrow_mut() {
                        set_last(&mut letters, letter, index);
                    }
                });
                shell.capture_event();
                true
            }
            Some(MnemonicAction::Nothing) => {
                shell.capture_event();
                true
            }
            _ => false,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Titles<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        if self.enabled {
            tree::Tag::of::<Wait>()
        } else {
            tree::Tag::of::<Disabled>()
        }
    }

    fn state(&self) -> tree::State {
        if self.enabled {
            tree::State::new(Wait::default())
        } else {
            tree::State::new(Disabled::default())
        }
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        if let Some(wait) = state_mut::<Wait>(tree) {
            self.open.set(wait.title);
            self.spots.borrow_mut().alt = wait.alt;
        }
        if let Some(disabled) = state_mut::<Disabled>(tree) {
            self.spots.borrow_mut().alt = disabled.alt;
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.content.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if !self.enabled {
            self.open.set(title_at(layout, cursor));
        }
        if let Some(child) = tree.children.first() {
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !self.enabled && !reaches_disabled(event) {
            return;
        }
        if let (Some(held), Some(wait)) = (crate::scale::focus_held(), state_mut::<Wait>(tree)) {
            wait.others = held;
        }
        if let Some(target) = state_mut::<Wait>(tree).and_then(|wait| wait.switch.take()) {
            self.switch(tree, target, layout, renderer, clipboard, shell, viewport);
        }
        let closed_focus_lost = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && self.open.get().is_none()
            && !cursor.is_over(layout.bounds());
        if closed_focus_lost && let Some(wait) = state_mut::<Wait>(tree) {
            wait.focus = false;
        }
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            if let Some(wait) = state_mut::<Wait>(tree) {
                wait.alt = modifiers.alt();
            }
            if let Some(disabled) = state_mut::<Disabled>(tree) {
                disabled.alt = modifiers.alt();
            }
            let mut record = self.spots.borrow_mut();
            if record.alt != modifiers.alt() {
                record.alt = modifiers.alt();
                shell.request_redraw();
            }
        }
        if self.mnemonic(tree, event, layout, renderer, clipboard, shell, viewport) {
            return;
        }
        // A closed bar that holds the keyboard focus (K634) keeps a further
        // Escape, nothing changing (KQ-W-1); its other keys go on (KQ-W-2).
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        }) = event
            && self.enabled
            && self.open.get().is_none()
            && state_of::<Wait>(tree).is_some_and(|wait| wait.focus)
        {
            shell.capture_event();
            return;
        }
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        let content = self.content.as_widget_mut();
        let pointed = || title_at(layout, cursor);
        let was = self.open.get();
        let empty = |title: usize| self.empty.get(title).copied().unwrap_or(false);
        // A title with no entries drawn open holds the bar open with no menu,
        // as KDE's bar holds it (K555 to K557): a move off the bar, a press
        // or a click on that title leave it lit, which `iced_aw` would close
        // (iced_aw 0.14.1 `MenuBar::update`); a press off the bar reaches no
        // bar. Escape clears it where a menu has opened since the bar opened,
        // which gave the bar the keys, through the move off the bar
        // `iced_aw` closes it at; else it leaves it, as the bar's.
        let held = self.enabled
            && was.is_some_and(empty)
            && content
                .overlay(child, layout, renderer, viewport, Vector::ZERO)
                .is_some();
        if held {
            let menued = state_of::<Wait>(tree).is_some_and(|wait| wait.menued || wait.focus);
            let Some(child) = tree.children.first_mut() else {
                return;
            };
            match event {
                Event::Mouse(mouse::Event::CursorMoved { .. })
                    if !cursor.is_over(layout.bounds()) =>
                {
                    return;
                }
                Event::Mouse(
                    mouse::Event::ButtonPressed(mouse::Button::Left)
                    | mouse::Event::ButtonReleased(mouse::Button::Left),
                ) if pointed() == was => {
                    shell.capture_event();
                    return;
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if menued => {
                    let bounds = layout.bounds();
                    let off = Point::new(bounds.x, bounds.y + bounds.height);
                    content.update(
                        child,
                        &Event::Mouse(mouse::Event::CursorMoved { position: off }),
                        layout,
                        mouse::Cursor::Available(off),
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                    shell.capture_event();
                }
                _ => content.update(
                    child, event, layout, cursor, renderer, clipboard, shell, viewport,
                ),
            }
        } else {
            content.update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        if !self.enabled {
            // The title under the pointer, which the next draw records.
            if pointed() != self.open.get() {
                shell.request_redraw();
            }
            return;
        }
        let is_open = |content: &mut dyn Widget<Message, Theme, Renderer>, child: &mut Tree| {
            content
                .overlay(child, layout, renderer, viewport, Vector::ZERO)
                .is_some()
        };
        let bar_open = is_open(content, child);
        let open = match event {
            _ if !bar_open => None,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if was.is_none() => {
                pointed()
            }
            // On the bar off every title `iced_aw` closes the open menu, the
            // bar among the boxes a pointer leaves a menu for (iced_aw 0.14.1
            // `Menu::update`), and opens none.
            Event::Mouse(mouse::Event::CursorMoved { .. }) => match pointed() {
                Some(title) => Some(title),
                None if cursor.is_over(layout.bounds()) => None,
                None => was,
            },
            _ => was,
        };
        if open != was {
            self.open.set(open);
            // The pointer moving the bar from one title to another gives it
            // the keyboard focus (K557, K568).
            let moved = was.is_some()
                && open.is_some()
                && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
            if let Some(wait) = state_mut::<Wait>(tree) {
                *wait = Wait {
                    title: open,
                    menued: bar_open && (wait.menued || open.is_some_and(|title| !empty(title))),
                    focus: wait.focus || moved,
                    ..wait.kept()
                };
            }
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .content
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        if !self.enabled {
            return None;
        }
        let Tree {
            state, children, ..
        } = tree;
        let child = children.first_mut()?;
        let inner =
            self.content
                .as_widget_mut()
                .overlay(child, layout, renderer, viewport, translation)?;
        match (state, &self.look) {
            (tree::State::Some(state), Some(look)) => match state.downcast_mut::<Wait>() {
                Some(wait) => Some(overlay::Element::new(Box::new(Delayed {
                    inner,
                    look: Rc::clone(look),
                    spots: Rc::clone(&self.spots),
                    delay: self.delay,
                    close: self.close,
                    title: self.open.get(),
                    open: Rc::clone(&self.open),
                    keys: Rc::clone(&self.keys),
                    marks: Rc::clone(&self.marks),
                    wait,
                }))),
                None => Some(inner),
            },
            _ => Some(inner),
        }
    }
}

/// What a release of the left button does to a bar's open menus
/// ([`Delayed::release`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Release {
    /// Nothing: the menus stay open, no row acts.
    Keep,
    /// The menus close, no row acts.
    Close,
    /// The row under the pointer in the menu at this depth acts, and the
    /// menus close once a row has acted. A row pressed and released over
    /// itself acts too, where no draw has recorded the menus yet.
    Act(usize),
}

/// A bar's open menus, held back from a submenu row: while the pointer
/// rests on a row that opens a submenu not yet let open, for less than
/// `delay`, every event but a press reaches the menus with no pointer
/// (`iced_aw` then opens and closes nothing: `rec` in iced_aw 0.14.1
/// `src/widget/menu/menu_bar_overlay.rs`), so the menu open before stays
/// open. The wait starts at the first redraw after the pointer got there
/// and ends at a redraw `delay` later, which reaches the menus with the
/// pointer and opens the submenu; a press opens it at once. With no
/// `delay` nothing is held. Where `close` is stated, an open submenu whose
/// row the pointer left stays for `close` in the same way
/// ([`Delayed::handed`]), wherever the pointer is then, outside the menus
/// and the window too: the pointer reaching the submenu, or back on its
/// row, keeps it, a row with a submenu of its own opens that one in its
/// place after `delay`, and another title of the bar opens its menu at
/// once. With no `close` it closes as
/// `iced_aw` has it. A release of the left button acts and closes
/// the menus as Qt's does ([`Delayed::release`]): a click on none of a
/// menu's items (beside them in the panel's side padding or line, above a
/// submenu's first row, in the panel's top or bottom padding) closes them
/// without acting, and a press in one menu released in another does
/// nothing. Each draw starts the bar's [`Record`] anew: each open menu's
/// entries' box from the overlay's layout, its panel laid as a window and
/// how far that moved it, and the rows and items its entries record, each
/// as laid out and as drawn. The pointer is tested against the boxes as
/// drawn; `iced_aw`, which opens the submenus by its own layout, is handed
/// it where `iced_aw` laid the row drawn under it.
struct Delayed<'b, Message, Renderer> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
    look: Rc<MenuLook>,
    spots: Spots,
    delay: Option<Duration>,
    close: Option<Duration>,
    /// The title whose menu is open.
    title: Option<usize>,
    /// The bar's open title, which a close here clears.
    open: Rc<Cell<Option<usize>>>,
    /// What each title's entries are to the keys ([`Titles::keys`]).
    keys: Rc<[Vec<KeyEntry>]>,
    /// Each title's mnemonic ([`Titles::marks`]).
    marks: Rc<[Option<char>]>,
    wait: &'b mut Wait,
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Closes every open menu and clears the bar: `iced_aw` closes its menus
    /// on a resize (iced_aw 0.14.1 `src/widget/menu/menu_bar_overlay.rs`,
    /// `update`), the one way to close them from outside. The bar keeps the
    /// keyboard focus where it held it (K634), and its last mnemonic's
    /// place among the titles sharing a letter (K654).
    fn close_all(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
        self.inner
            .as_overlay_mut()
            .update(&resized, layout, cursor, renderer, clipboard, shell);
        *self.wait = self.wait.kept();
        self.open.set(None);
        shell.request_redraw();
        shell.capture_event();
    }

    /// The entries of the menu the open submenus `chain` lead to from the
    /// open title's.
    fn entries(&self, chain: &[usize]) -> Option<&[KeyEntry]> {
        let mut entries = self.keys.get(self.title?)?.as_slice();
        for at in chain {
            entries = entries.get(*at)?.submenu.as_slice();
        }
        Some(entries)
    }

    /// The row at `index` of the open menu at `depth`, as `iced_aw` laid it
    /// out, as last drawn ([`Record::rows`]).
    fn row(&self, depth: usize, index: usize) -> Option<Rectangle> {
        let record = self.spots.borrow();
        let spot = record
            .rows
            .iter()
            .find(|spot| spot.depth == depth && spot.index == index)?;
        Some(spot.bounds)
    }

    /// What the keys lead of the `open` menus: as last led, where the menus
    /// are the same; else from the menus as the pointer left them, each
    /// submenu's row ([`Self::opener`]), and the row under the pointer in
    /// the deepest menu as the current one. None where a row is not found.
    fn keyed_now(
        &mut self,
        open: usize,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Keyed> {
        let deepest = open.checked_sub(1)?;
        if let Some(keyed) = &self.wait.keyed
            && keyed.chain.len() == deepest
        {
            return Some(keyed.clone());
        }
        let mut chain = Vec::with_capacity(deepest);
        for depth in 0..deepest {
            let opener = self.opener(depth, layout, renderer, clipboard)?;
            let record = self.spots.borrow();
            let spot =
                (record.rows.iter()).find(|spot| spot.depth == depth && spot.bounds == opener)?;
            chain.push(spot.index);
        }
        let current = cursor.position().and_then(|point| {
            let record = self.spots.borrow();
            record
                .rows
                .iter()
                .find(|spot| spot.depth == deepest && spot.enabled && spot.shown.contains(point))
                .map(|spot| spot.index)
        });
        Some(Keyed { chain, current })
    }

    /// Hands the open menus the pointer moved to `point`, laid out, its
    /// messages none of the application's: `iced_aw` opens and closes
    /// submenus by the pointer alone.
    fn move_inner(
        &mut self,
        point: Point,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut none = Vec::new();
        let mut quiet = Shell::new(&mut none);
        self.inner.as_overlay_mut().update(
            &Event::Mouse(mouse::Event::CursorMoved { position: point }),
            layout,
            mouse::Cursor::Available(point),
            renderer,
            clipboard,
            &mut quiet,
        );
        self.wait.resting = None;
        self.wait.left = None;
        self.wait.released = None;
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Triggers the row at `index` of the open menu at `depth`, as Return
    /// or its mnemonic triggers it (K577, K580): the row publishes its
    /// message at a redraw the open menus are handed, and every menu
    /// closes. Whether it published.
    fn trigger(
        &mut self,
        (depth, index): (usize, usize),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.spots.borrow_mut().trigger = Some((depth, index));
        self.inner.as_overlay_mut().update(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.trigger = None;
            std::mem::take(&mut record.acted)
        };
        if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        }
        acted
    }

    /// Opens the submenu of the row at `index` of `entries`, the open menu
    /// at `depth`, its first row current, as Right, Return or its mnemonic
    /// opens it (K576, K580, K642): the pointer is handed to the row, laid
    /// out as last drawn ([`Self::row`]), which opens it at once.
    fn open_submenu(
        &mut self,
        keyed: &mut Keyed,
        (entries, depth, index): (&[KeyEntry], usize, usize),
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(row) = self.row(depth, index) else {
            return;
        };
        self.move_inner(row.center(), layout, renderer, clipboard, shell);
        keyed.chain.push(index);
        keyed.current = entries
            .get(index)
            .and_then(|entry| first_current(&entry.submenu));
    }

    /// Closes the deepest open menu, a submenu, as Left and Escape close it
    /// (K576, K578): the pointer is handed to its parent menu beside it,
    /// where no row opens a submenu and no line from the submenu's row to
    /// it crosses ([`Left::aside`]). Whether it closed.
    fn close_deepest(
        &mut self,
        depth: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let menus = open_menus(layout);
        let Some(parent_depth) = depth.checked_sub(1) else {
            return false;
        };
        let (Some(parent), Some(submenu)) = (
            menus.get(parent_depth).copied().flatten(),
            menus.get(depth).copied().flatten(),
        ) else {
            return false;
        };
        let Some(y) = self.beside(parent, parent_depth) else {
            return false;
        };
        let rightward = submenu.center_x() >= parent.center_x();
        let point = Point::new(far_side(parent, rightward), y);
        self.move_inner(point, layout, renderer, clipboard, shell);
        true
    }

    /// Takes a key pressed while the bar is open, as KDE's menus take it:
    /// whether it took it. In an open menu (K573 to K580): Down and Up move
    /// the current row to the next one a key can make current, round at the
    /// ends, from none to the first or the last; Home and End to the first
    /// and the last; Page Up and Page Down the same from a current row, and
    /// nothing from none; Return and Enter trigger the current row and close
    /// every menu, open its submenu with the first row current, and make the
    /// first row current where none is; the arrow towards a submenu opens
    /// the current row's, the other closes the deepest submenu, its row then
    /// current; Escape closes the deepest submenu; Right and Left elsewhere
    /// move the bar to the next title on the screen's right or left, round
    /// at the ends (K630); Space and every other plain key do nothing.
    /// On a title with no entries lit with none open, Right and Left move the
    /// bar where it holds the keys (K568, K635), and no other key is
    /// taken. Escape with no submenu open is the bar's close.
    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::key::Named;
        use native_theme::fonts::{self, BarKey, MenuBarAction};
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        let Some(title) = self.title else {
            return false;
        };
        let letter = mnemonic_key(key, modified_key, *modifiers)
            .filter(|key| matches!(key, MnemonicKey::Char { .. }))
            .filter(|_| fonts::mnemonic_keys_active(self.look.mnemonic));
        if !modifiers.is_empty() && letter.is_none() {
            return false;
        }
        let named = match key {
            keyboard::Key::Named(named) if modifiers.is_empty() => Some(*named),
            _ => None,
        };
        let count = self.keys.len();
        let walk = |right: bool| {
            let ahead = if right { 1 } else { count.saturating_sub(1) };
            title.checked_add(ahead)?.checked_rem(count)
        };
        let open = open_menus(layout).iter().flatten().count();
        if open == 0 {
            // A title lit with no menu open, as K635 measures it
            // (`fonts::menu_bar_key_on_lit_title`), the titles from the
            // bar's left edge, so that Right is the next on the screen's
            // right in either direction.
            let bar_key = match named {
                Some(Named::ArrowLeft) => BarKey::Left,
                Some(Named::ArrowRight) => BarKey::Right,
                Some(Named::ArrowDown) => BarKey::Down,
                Some(Named::Enter) => BarKey::Return,
                Some(Named::Escape) => BarKey::Escape,
                _ => return false,
            };
            let holds = self.wait.menued || self.wait.focus;
            let titles = title_items(&self.marks, &self.keys, false);
            return match fonts::menu_bar_key_on_lit_title(
                &titles,
                title,
                holds,
                Direction::Ltr,
                bar_key,
            ) {
                Some(MenuBarAction::OpenTitle(next)) => {
                    self.wait.switch = Some(next);
                    self.wait.keyed = None;
                    shell.request_redraw();
                    shell.capture_event();
                    true
                }
                Some(MenuBarAction::Unlight) => {
                    self.close_all(layout, cursor, renderer, clipboard, shell);
                    true
                }
                _ => false,
            };
        }
        let deepest = open.saturating_sub(1);
        if named == Some(Named::Escape) && deepest == 0 {
            return false;
        }
        let Some(mut keyed) = self.keyed_now(open, layout, cursor, renderer, clipboard) else {
            shell.capture_event();
            return true;
        };
        let Some(entries) = self.entries(&keyed.chain).map(<[KeyEntry]>::to_vec) else {
            shell.capture_event();
            return true;
        };
        let current = keyed.current;
        let at = |index: Option<usize>| index.and_then(|index| entries.get(index));
        let into = if self.look.rtl {
            Named::ArrowLeft
        } else {
            Named::ArrowRight
        };
        let opens = at(current).is_some_and(|entry| entry.enabled && !entry.submenu.is_empty());
        match named {
            Some(Named::ArrowDown) => keyed.current = next_current(&entries, current, true),
            Some(Named::ArrowUp) => keyed.current = next_current(&entries, current, false),
            Some(Named::Home) => keyed.current = first_current(&entries),
            Some(Named::End) => keyed.current = next_current(&entries, None, false),
            Some(Named::PageUp) if current.is_some() => keyed.current = first_current(&entries),
            Some(Named::PageDown) if current.is_some() => {
                keyed.current = next_current(&entries, None, false);
            }
            Some(Named::Enter) if current.is_none() => keyed.current = first_current(&entries),
            Some(Named::Enter) if at(current).is_some_and(|entry| entry.acts) => {
                if let Some(index) = current
                    && self.trigger((deepest, index), layout, cursor, renderer, clipboard, shell)
                {
                    return true;
                }
            }
            Some(key) if (key == Named::Enter || key == into) && opens => {
                if let Some(index) = current {
                    self.open_submenu(
                        &mut keyed,
                        (&entries, deepest, index),
                        layout,
                        renderer,
                        clipboard,
                        shell,
                    );
                }
            }
            Some(Named::Escape) => {
                if self.close_deepest(deepest, layout, renderer, clipboard, shell) {
                    keyed.current = keyed.chain.pop();
                }
            }
            Some(key @ (Named::ArrowLeft | Named::ArrowRight)) if key != into && deepest > 0 => {
                if self.close_deepest(deepest, layout, renderer, clipboard, shell) {
                    keyed.current = keyed.chain.pop();
                }
            }
            Some(key @ (Named::ArrowLeft | Named::ArrowRight)) => {
                self.wait.switch = walk(key == Named::ArrowRight);
                self.wait.keyed = None;
                shell.request_redraw();
                shell.capture_event();
                return true;
            }
            // A letter the open menu's mnemonics take, as
            // `fonts::mnemonic_in_open_menu` has it (K580, K591, K606 to
            // K608, K642); one it does not take (`MnemonicAction::PassOn`)
            // reaches no shortcut of the application and no focused widget
            // (K605, K682; probe Q25, KQ-25.2: KDE hands it on as a plain
            // key, no shortcut firing), and iced hands an application's
            // shortcuts and key handlers the same uncaptured key, so it is
            // used up here; every other key does nothing in an open menu.
            _ => {
                if let Some(letter) = letter {
                    let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
                    let titles = title_items(&self.marks, &self.keys, self.look.rtl);
                    match fonts::mnemonic_in_open_menu(&items, &titles, current, letter) {
                        Some(MnemonicAction::Trigger(index)) => {
                            if self.trigger(
                                (deepest, index),
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                            ) {
                                return true;
                            }
                        }
                        Some(MnemonicAction::OpenSubmenu(index)) => {
                            keyed.current = Some(index);
                            self.open_submenu(
                                &mut keyed,
                                (&entries, deepest, index),
                                layout,
                                renderer,
                                clipboard,
                                shell,
                            );
                        }
                        Some(MnemonicAction::Activate(index)) => keyed.current = Some(index),
                        _ => {}
                    }
                }
            }
        }
        if self.wait.keyed.as_ref() != Some(&keyed) {
            shell.request_redraw();
        }
        self.wait.keyed = Some(keyed);
        shell.capture_event();
        true
    }

    /// What `event` does as the release of the left button
    /// ([`Record::release`]).
    fn release(&mut self, event: &Event, cursor: mouse::Cursor) -> Release {
        (self.spots.borrow()).release(&mut self.wait.pressed, event, cursor)
    }

    /// The row whose submenu is open from the menu at `depth`. `iced_aw`
    /// keeps it to itself, but hands every entry of a menu with an open
    /// submenu a redraw with the pointer at that row's centre when the
    /// deepest menu takes an event without the pointer (`Op::RedrawUpdate`
    /// in iced_aw 0.14.1 `src/widget/menu/menu_tree.rs`): the entries answer
    /// such a redraw in [`Record::openers`] and do nothing else on it.
    fn opener(
        &mut self,
        depth: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Rectangle> {
        self.spots.borrow_mut().openers = Some(Vec::new());
        let mut messages = Vec::new();
        self.inner.as_overlay_mut().update(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            &mut Shell::new(&mut messages),
        );
        self.spots
            .borrow_mut()
            .openers
            .take()?
            .into_iter()
            .find_map(|(at, row)| (at == depth).then_some(row))
    }

    /// Where the pointer is while it is off an open submenu and that
    /// submenu's row, which counts as let open once the pointer is back on
    /// it: in the row's menu, or in none of the menus, then off the submenu
    /// already waiting to close, else off the outermost. A pointer on another
    /// title of the bar is off none, as that title's menu opens.
    fn left(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Left> {
        let menus = open_menus(layout);
        let open = |depth: usize| menus.get(depth).copied().flatten();
        let inside = cursor.position().and_then(|point| {
            let depth = self
                .spots
                .borrow()
                .menus
                .iter()
                .rposition(|menu| menu.is_some_and(|menu| menu.contains(point)))?;
            Some((depth, point))
        });
        let title = title_among(layout.children().nth(1), cursor);
        let depth = match (inside, self.wait.left) {
            (Some((depth, _)), _) => depth,
            (None, _) if title.is_some() && title != self.title => return None,
            (None, Some(left)) if open(left.depth.saturating_add(1)).is_some() => left.depth,
            (None, _) => 0,
        };
        let menu = open(depth)?;
        let submenu = open(depth.checked_add(1)?)?;
        let opener = self.opener(depth, layout, renderer, clipboard)?;
        let shift = self.spots.borrow().moves.get(depth).copied().flatten();
        let shown = shift.map_or(opener, |shift| shift.shown(opener));
        let y = match inside {
            Some((_, point)) if shown.contains(point) => {
                self.wait.released = Some((opener, depth));
                return None;
            }
            // At the row drawn under the pointer, where `iced_aw` laid it.
            Some((_, point)) => Some(match shift {
                Some(shift) => point.y - shift.moved.y,
                None => point.y,
            }),
            None => self.beside(menu, depth),
        };
        let rightward = submenu.center_x() >= menu.center_x();
        Some(Left {
            opener,
            depth,
            aside: y.map(|y| Point::new(far_side(menu, rightward), y)),
            rightward,
            outside: inside.is_none(),
        })
    }

    /// Whether `cursor` is in no open menu and not on the bar: each menu's
    /// panel as drawn, else, before a draw has recorded them, the box
    /// `iced_aw` lays its entries in.
    fn off_menus(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        let over = |menus: &[Option<Rectangle>]| menus.iter().flatten().any(|m| cursor.is_over(*m));
        let mut parts = layout.children();
        let on_bar = parts.next().is_some_and(|bar| cursor.is_over(bar.bounds()));
        !on_bar && !over(&self.spots.borrow().menus) && !over(&open_menus(layout))
    }

    /// A height in the menu at `depth`, whose entries' box is `menu`, at
    /// which no row opens a submenu: its padding above or below the entries,
    /// else an entry that opens none.
    fn beside(&self, menu: Rectangle, depth: usize) -> Option<f32> {
        let record = self.spots.borrow();
        let (pad, _) = self.look.pads(depth);
        let (panel, _) = panel_of(menu, pad, self.look.popup_placement);
        let foot = menu.y + menu.height;
        let below = panel.y + panel.height;
        if panel.y < menu.y {
            return Some(f32::midpoint(panel.y, menu.y));
        }
        if below > foot {
            return Some(f32::midpoint(foot, below));
        }
        let opens = |y: f32| {
            record.rows.iter().any(|row| {
                let end = row.bounds.y + row.bounds.height;
                row.depth == depth && row.submenu && row.bounds.y <= y && y < end
            })
        };
        record
            .items
            .iter()
            .filter(|item| item.depth == depth)
            .map(|item| item.laid.center_y())
            .find(|y| !opens(*y))
    }

    /// The pointer `event` reaches the menus with: none while it is held
    /// back ([`Self::holds`], [`Self::closes_later`]). Where the theme
    /// states how long a left submenu stays, the pointer off its row is
    /// handed on aside of it ([`Left::aside`]), so that it closes then, or
    /// another row's submenu opens in its place, and that a release reaches
    /// the item under the pointer, the submenu closed by it. A press leaves
    /// it open, and so does a release outside the menus, which reaches the
    /// bar alone. A pointer off the menus and the bar reaches none of them,
    /// so the menus stay until a press closes them, as Qt's do, where
    /// `iced_aw` closes them 50 pixels off.
    fn handed(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> mouse::Cursor {
        let left = match self.close {
            Some(close) => self
                .left(layout, cursor, renderer, clipboard)
                .map(|left| (close, left)),
            None => None,
        };
        let held = self.holds(event, cursor, shell);
        let laid = self.back(cursor);
        let Some((close, left)) = left else {
            self.wait.left = None;
            let away = self.close.is_some() && self.off_menus(layout, cursor);
            return if held || away {
                mouse::Cursor::Unavailable
            } else {
                laid
            };
        };
        let on = |area: Rectangle| cursor.is_over(area);
        let opens = {
            let record = self.spots.borrow();
            let spot = record.rows.iter().rev().find(|spot| on(spot.shown));
            spot.is_some_and(|spot| spot.submenu)
        };
        let aside = left.aside.map_or(laid, mouse::Cursor::Available);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => laid,
            Event::Mouse(mouse::Event::ButtonReleased(_)) if left.outside => {
                if self.off_menus(layout, cursor) {
                    mouse::Cursor::Unavailable
                } else {
                    laid
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                let record = self.spots.borrow();
                let item = record
                    .items
                    .iter()
                    .find(|item| item.depth == left.depth && on(item.shown));
                match item {
                    Some(item) => left.aside.map_or(laid, |aside| {
                        let x = far_side(item.laid, left.rightward);
                        mouse::Cursor::Available(Point::new(x, aside.y))
                    }),
                    None => laid,
                }
            }
            _ => {
                let stays = self.closes_later(event, &left, close, shell);
                let waits = if opens { held } else { stays };
                if waits {
                    mouse::Cursor::Unavailable
                } else {
                    aside
                }
            }
        }
    }

    /// `cursor` where `iced_aw` laid out what is drawn under it
    /// ([`Record::back`]).
    fn back(&self, cursor: mouse::Cursor) -> mouse::Cursor {
        self.spots.borrow().back(cursor)
    }

    /// Whether the submenu the pointer `left` is still to stay: until the
    /// first redraw `close` after the one that found the pointer gone.
    fn closes_later(
        &mut self,
        event: &Event,
        left: &Left,
        close: Duration,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let &Left { opener, depth, .. } = left;
        let closing = |since| {
            Some(Closing {
                opener,
                depth,
                since,
            })
        };
        let since = match self.wait.left {
            Some(left) if left.opener == opener && left.depth == depth => left.since,
            _ => None,
        };
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let start = since.unwrap_or(*now);
            self.wait.left = closing(Some(start));
            if now.saturating_duration_since(start) >= close {
                return false;
            }
            if let Some(at) = start.checked_add(close) {
                shell.request_redraw_at(at);
            }
        } else {
            self.wait.left = closing(since);
            // The row under the pointer changes at once.
            if since.is_none() || matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. })) {
                shell.request_redraw();
            }
        }
        true
    }

    /// Whether `event` reaches the menus without the pointer.
    fn holds(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some(delay) = self.delay else {
            return false;
        };
        let spot = cursor.position().and_then(|point| {
            self.spots
                .borrow()
                .rows
                .iter()
                .rev()
                .find(|spot| spot.shown.contains(point))
                .copied()
        });
        let Some(spot) = spot else {
            self.wait.resting = None;
            return false;
        };
        if let Some((bounds, depth)) = self.wait.released
            && bounds != spot.bounds
            && spot.depth <= depth
        {
            self.wait.released = None;
        }
        let released = self.wait.released.map(|(bounds, _)| bounds) == Some(spot.bounds);
        if !spot.submenu || released {
            self.wait.resting = None;
            return false;
        }
        let since = match self.wait.resting {
            Some((bounds, since)) if bounds == spot.bounds => since,
            _ => None,
        };
        let release = (spot.bounds, spot.depth);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                self.wait.resting = None;
                self.wait.released = Some(release);
                false
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let start = match since {
                    Some(since) if now.saturating_duration_since(since) >= delay => {
                        self.wait.resting = None;
                        self.wait.released = Some(release);
                        return false;
                    }
                    Some(since) => since,
                    None => {
                        self.wait.resting = Some((spot.bounds, Some(*now)));
                        *now
                    }
                };
                if let Some(at) = start.checked_add(delay) {
                    shell.request_redraw_at(at);
                }
                true
            }
            _ => {
                if since.is_none() {
                    self.wait.resting = Some((spot.bounds, None));
                    shell.request_redraw();
                }
                true
            }
        }
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Delayed<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        {
            let mut record = self.spots.borrow_mut();
            record.rows.clear();
            record.items.clear();
            record.waiting = self.wait.left.map(|left| left.opener);
            record.keyed = (self.wait.keyed.as_ref()).map(|keyed| {
                (keyed.chain.iter().copied().map(Some))
                    .chain([keyed.current])
                    .collect()
            });
            record.lay(open_menus(layout), &self.look, cursor);
        }
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        // Alt held shows the mnemonics' line under `WhileAltHeld`; the open
        // menus may take the change before the bar sees it.
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            self.wait.alt = modifiers.alt();
            let mut record = self.spots.borrow_mut();
            if record.alt != modifiers.alt() {
                record.alt = modifiers.alt();
                shell.request_redraw();
            }
        }
        // A title a key moved the bar to opens at the next event the bar is
        // handed ([`Titles::switch`]); a key before it is lost.
        if self.wait.switch.is_some() {
            if matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
                shell.capture_event();
            }
            return;
        }
        // The pointer, moved, pressed or scrolled, leads again.
        let pointer = matches!(event, Event::Mouse(_) | Event::Touch(_));
        if pointer && self.wait.keyed.take().is_some() {
            shell.request_redraw();
        }
        if self.key(event, layout, cursor, renderer, clipboard, shell) {
            return;
        }
        let release = self.release(event, cursor);
        // A press of any button, or of a finger, outside every open menu and
        // the bar closes the menus, as `QMenu::mousePressEvent` hides them up to the bar
        // (qtbase v6.12.1 `src/widgets/widgets/qmenu.cpp`,
        // `hideUpToMenuBar`); the press goes no further. A bar open with no
        // menu, its title one with no entries, stays open as KDE's (K555 to
        // K557; [`Titles`]).
        let pressed_outside = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && cursor.position().is_some()
            && open_menus(layout).iter().any(Option::is_some)
            && self.off_menus(layout, cursor);
        // Escape with a title's menu open, no submenu, closes it and clears
        // the bar, as KDE's (K556). What it does with a submenu open is not
        // measured: there it reaches `iced_aw`, which takes no key.
        let escaped = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            })
        ) && open_menus(layout).iter().flatten().count() == 1;
        if pressed_outside || escaped {
            self.close_all(layout, cursor, renderer, clipboard, shell);
            return;
        }
        // While the keys lead, the pointer at rest opens and closes nothing.
        if self.wait.keyed.is_some() {
            self.inner.as_overlay_mut().update(
                event,
                layout,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                shell,
            );
            return;
        }
        {
            let mut record = self.spots.borrow_mut();
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) {
                record.press = record.press.wrapping_add(1);
                record.down = true;
                // The row under the pointer is drawn pressed, also where
                // `iced_aw` hands it no press.
                shell.request_redraw();
            }
            record.release = match release {
                Release::Act(depth) => Some(depth),
                Release::Keep | Release::Close => None,
            };
        }
        let cursor = self.handed(event, layout, cursor, renderer, clipboard, shell);
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.release = None;
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
            ) {
                record.down = false;
                shell.request_redraw();
            }
            std::mem::take(&mut record.acted)
        };
        if acted || release == Release::Close {
            // `iced_aw` closes its menus on a resize, once the button is up
            // (iced_aw 0.14.1 `src/widget/menu/menu_bar_overlay.rs`,
            // `update`; `menu_bar.rs`, `close`), the one way to close them
            // from outside.
            let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
            self.inner
                .as_overlay_mut()
                .update(&resized, layout, cursor, renderer, clipboard, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, self.back(cursor), renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// A context menu in the theme's look over `underlay`: `iced_aw`'s
/// `ContextMenu`, which opens it at a press of the right button over the
/// underlay with its panel's corner at the pointer, flipped to stay in the
/// window, and closes it at a press outside it, its rows the crate's
/// ([`Entry`]) in one menu, its panel painted and laid as a bar's menu's
/// ([`panel`]). Its keys are a bar's menu's (kde-more.md K573 to K578):
/// Down, Up, Home, End, Page Up and Page Down move the current row, Return
/// triggers it and closes the menu, Escape closes it; a letter is taken as
/// `native_theme::fonts::mnemonic_in_context_menu` has it, the window bar's
/// titles `titles` (empty where the window has no bar) as core asks: a row's
/// letter, with Alt or not, triggers it, rows sharing a letter become
/// current in turn, and a letter no row takes is used up, not handed on to
/// the window (K643). A release of the left button acts as in a bar's menu
/// ([`Record::release`]). A row's submenu is not opened: the menu is one
/// level, and a row that only opens a submenu is drawn disabled.
pub struct Context<'a, Message, Renderer> {
    inner: Element<'a, Message, Theme, Renderer>,
    look: Rc<MenuLook>,
    spots: Spots,
    keys: Rc<[KeyEntry]>,
    titles: Rc<[MnemonicItem]>,
    id: Option<widget::Id>,
}

impl<Message, Renderer> Context<'_, Message, Renderer> {
    /// Names the open menu's panel, as drawn, to an operation.
    #[must_use]
    pub fn id(mut self, id: widget::Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, Message, Renderer> From<Context<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(context: Context<'a, Message, Renderer>) -> Self {
        Element::new(context)
    }
}

/// The context menu of `entries` over `underlay` ([`Context`]), its letters
/// shared with the window bar's titles `titles`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menu in a form
/// the painter cannot draw.
pub fn context<'a, Message, Renderer>(
    r: &ResolvedTheme,
    underlay: impl Into<Element<'a, Message, Theme, Renderer>>,
    entries: Vec<Entry<'a, Message, Renderer>>,
    titles: Vec<MnemonicItem>,
) -> Mapped<Context<'a, Message, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let spots = Spots::default();
    let mut keys = Vec::with_capacity(entries.len());
    let mut rows = Vec::with_capacity(entries.len());
    let mut texts = Vec::with_capacity(entries.len());
    let (mut icons, mut checks) = (false, false);
    for entry in entries {
        let (key, drawn, shown) = match entry.kind {
            Kind::Row(row) => {
                icons |= row.icon.is_some();
                checks |= row.check.is_some();
                let enabled = row.on_press.is_some();
                let key = KeyEntry {
                    enabled,
                    acts: enabled,
                    mark: row.marks.as_ref().and_then(|marks| marks.key),
                    submenu: Vec::new(),
                };
                let shown = Texts::Row {
                    label: row.label.clone(),
                    shortcut: row.shortcut.clone(),
                };
                let drawn = Drawn::Row {
                    label: row.label,
                    marks: row.marks,
                    icon: row.icon,
                    shortcut: row.shortcut,
                    check: row.check,
                    on_press: row.on_press,
                    submenu: false,
                };
                (key, drawn, shown)
            }
            Kind::Separator => (KeyEntry::default(), Drawn::Separator, Texts::Separator),
            Kind::Section(label) => (
                KeyEntry::default(),
                Drawn::Section(label.clone()),
                Texts::Section(label),
            ),
        };
        keys.push(key);
        rows.push((entry.id, drawn));
        texts.push(shown);
    }
    let panel = ContextRows {
        look: Rc::clone(&look),
        rows,
        texts,
        icons,
        checks,
        spots: Rc::clone(&spots),
    };
    // The panel is the rows' own ([`EntryWidget`]): `iced_aw` fills none.
    let inner = iced_aw::ContextMenu::new(underlay, move || panel.panel()).style(|_, _| {
        iced_aw::style::context_menu::Style {
            background: Background::Color(Color::TRANSPARENT),
        }
    });
    Ok(Context {
        inner: inner.into(),
        look,
        spots,
        keys: keys.into(),
        titles: titles.into(),
        id: None,
    })
}

/// What a [`Context`]'s menu is built from each time it opens.
struct ContextRows<Message> {
    look: Rc<MenuLook>,
    rows: Vec<(Option<widget::Id>, Drawn<Message>)>,
    texts: Vec<Texts>,
    icons: bool,
    checks: bool,
    spots: Spots,
}

impl<Message: Clone> ContextRows<Message> {
    /// The open menu: its rows in a column padded above and below as a
    /// title's menu, recording themselves as drawn.
    fn panel<'a, Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>
            + 'a,
    {
        let ([top, bottom], lead) = self.look.pads(0);
        let shared = Rc::new(RefCell::new(Shared {
            texts: self.texts.clone(),
            icons: self.icons,
            checks: self.checks,
            submenus: false,
            width: None,
            heights: vec![0.0; self.texts.len()],
            last: None,
            shift: None,
            depth: 0,
            pad: [top, bottom],
            lead,
            spots: Some(Rc::clone(&self.spots)),
        }));
        let rows = self.rows.iter().enumerate().map(|(index, (id, drawn))| {
            Element::new(EntryWidget {
                index,
                lead: if index == 0 { lead } else { 0.0 },
                id: id.clone(),
                drawn: drawn.clone(),
                look: Rc::clone(&self.look),
                shared: Rc::clone(&shared),
            })
        });
        iced_widget::Column::with_children(rows)
            .padding(Padding {
                top,
                right: 0.0,
                bottom,
                left: 0.0,
            })
            .into()
    }
}

/// What a [`Context`] keeps between events: whether its menu is open, as
/// `iced_aw`'s `ContextMenu` holds it (whose state is its own); while the
/// keys lead, the row they made current (`Some(None)` before one is); the
/// depth of the menu a press of the left button went down in
/// ([`Record::release`]); whether Alt is held.
#[derive(Debug, Default)]
struct ContextWait {
    open: bool,
    keyed: Option<Option<usize>>,
    pressed: Option<usize>,
    alt: bool,
}

impl ContextWait {
    /// The wait of a closed menu, Alt as it is.
    fn closed(&self) -> Self {
        Self {
            alt: self.alt,
            ..Self::default()
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Context<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ContextWait>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ContextWait::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.inner.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = tree.children.first() {
            self.inner
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.inner
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(wait) = state_mut::<ContextWait>(tree) {
            if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
                wait.alt = modifiers.alt();
            }
            // `iced_aw` opens the menu, or closes it, at the same press
            // (iced_aw 0.14.1 `src/widget/context_menu.rs`, `update`).
            if *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                && cursor.is_over(layout.bounds())
            {
                *wait = ContextWait {
                    open: !wait.open,
                    ..wait.closed()
                };
            }
        }
        if let Some(child) = tree.children.first_mut() {
            self.inner.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .inner
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let Tree {
            state, children, ..
        } = tree;
        let child = children.first_mut()?;
        let inner =
            self.inner
                .as_widget_mut()
                .overlay(child, layout, renderer, viewport, translation)?;
        let tree::State::Some(state) = state else {
            return Some(inner);
        };
        match state.downcast_mut::<ContextWait>() {
            Some(wait) if wait.open => Some(overlay::Element::new(Box::new(ContextLed {
                inner,
                look: Rc::clone(&self.look),
                spots: Rc::clone(&self.spots),
                keys: Rc::clone(&self.keys),
                titles: Rc::clone(&self.titles),
                id: self.id.clone(),
                wait,
            }))),
            _ => Some(inner),
        }
    }
}

/// A [`Context`]'s open menu: `iced_aw`'s overlay, which places the panel and
/// closes it at a press outside it, led by the keys and the release rule of
/// a bar's menu. Each draw starts the menu's [`Record`] anew, its panel laid
/// as a window from the rows' box, which the pointer is handed back into
/// ([`Record::back`]).
struct ContextLed<'b, Message, Renderer> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
    look: Rc<MenuLook>,
    spots: Spots,
    keys: Rc<[KeyEntry]>,
    titles: Rc<[MnemonicItem]>,
    id: Option<widget::Id>,
    wait: &'b mut ContextWait,
}

impl<Message, Renderer: iced_core::Renderer> ContextLed<'_, Message, Renderer> {
    /// The rows' box in the overlay laid out at `layout`: `iced_aw`'s
    /// content less the padding above and below the rows.
    fn items(&self, layout: Layout<'_>) -> Option<Rectangle> {
        let content = layout.children().next()?.bounds();
        let ([above, below], _) = self.look.pads(0);
        Some(Rectangle {
            y: content.y + above,
            height: (content.height - above - below).max(0.0),
            ..content
        })
    }

    /// Closes the menu: `iced_aw` closes it on a resize (iced_aw 0.14.1
    /// `src/widget/overlay/context_menu.rs`, `update`), as a bar's
    /// ([`Delayed::close_all`]).
    fn close_all(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
        self.inner
            .as_overlay_mut()
            .update(&resized, layout, cursor, renderer, clipboard, shell);
        *self.wait = self.wait.closed();
        shell.request_redraw();
        shell.capture_event();
    }

    /// Triggers the row at `index`, as Return or its letter triggers it: it
    /// publishes its message at a redraw the menu is handed, and the menu
    /// closes ([`Delayed::trigger`]). Whether it published.
    fn trigger(
        &mut self,
        index: usize,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.spots.borrow_mut().trigger = Some((0, index));
        self.inner.as_overlay_mut().update(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.trigger = None;
            std::mem::take(&mut record.acted)
        };
        if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        }
        acted
    }

    /// The current row as the keys find it: the one they made current while
    /// they lead, else the enabled row drawn under the pointer.
    fn current(&self, cursor: mouse::Cursor) -> Option<usize> {
        if let Some(current) = self.wait.keyed {
            return current;
        }
        let point = cursor.position()?;
        let record = self.spots.borrow();
        record
            .rows
            .iter()
            .find(|spot| spot.depth == 0 && spot.enabled && spot.shown.contains(point))
            .map(|spot| spot.index)
    }

    /// Takes a key pressed while the menu is open, as a bar's menu takes it
    /// ([`Delayed::key`]), and its letters as
    /// `fonts::mnemonic_in_context_menu` has them: whether it took it. A key
    /// with Ctrl or the logo key, or with Shift and no letter the mnemonics
    /// read, goes on, as from a bar's menu; what KDE's context menu does with
    /// one was not measured.
    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::key::Named;
        use native_theme::fonts;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        let mnemonic = mnemonic_key(key, modified_key, *modifiers)
            .filter(|_| fonts::mnemonic_keys_active(self.look.mnemonic));
        if !modifiers.is_empty() && mnemonic.is_none() {
            return false;
        }
        let named = match key {
            keyboard::Key::Named(named) if modifiers.is_empty() => Some(*named),
            _ => None,
        };
        let entries = Rc::clone(&self.keys);
        let current = self.current(cursor);
        let acts = |index: Option<usize>| {
            index
                .and_then(|index| entries.get(index))
                .is_some_and(|entry| entry.acts)
        };
        let mut keyed = current;
        match named {
            Some(Named::ArrowDown) => keyed = next_current(&entries, current, true),
            Some(Named::ArrowUp) => keyed = next_current(&entries, current, false),
            Some(Named::Home) => keyed = first_current(&entries),
            Some(Named::End) => keyed = next_current(&entries, None, false),
            Some(Named::PageUp) if current.is_some() => keyed = first_current(&entries),
            Some(Named::PageDown) if current.is_some() => {
                keyed = next_current(&entries, None, false);
            }
            Some(Named::Enter) if current.is_none() => keyed = first_current(&entries),
            Some(Named::Enter) if acts(current) => {
                if let Some(index) = current
                    && self.trigger(index, layout, cursor, renderer, clipboard, shell)
                {
                    return true;
                }
            }
            Some(Named::Escape) => {
                self.close_all(layout, cursor, renderer, clipboard, shell);
                return true;
            }
            // A letter, with Alt or not, its rows take or not (K643), and
            // Alt alone, which does nothing but show the line; every other
            // plain key does nothing in an open menu.
            _ => {
                if let Some(letter @ MnemonicKey::Char { .. }) = mnemonic {
                    let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
                    match fonts::mnemonic_in_context_menu(&items, &self.titles, current, letter) {
                        Some(MnemonicAction::Trigger(index)) => {
                            if self.trigger(index, layout, cursor, renderer, clipboard, shell) {
                                return true;
                            }
                        }
                        Some(
                            MnemonicAction::Activate(index) | MnemonicAction::OpenSubmenu(index),
                        ) => {
                            keyed = Some(index);
                        }
                        _ => {}
                    }
                }
            }
        }
        if self.wait.keyed != Some(keyed) {
            shell.request_redraw();
        }
        self.wait.keyed = Some(keyed);
        shell.capture_event();
        true
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for ContextLed<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        {
            let mut record = self.spots.borrow_mut();
            record.rows.clear();
            record.items.clear();
            record.waiting = None;
            record.alt = self.wait.alt;
            record.keyed = self.wait.keyed.map(|current| vec![current]);
            record.lay(vec![self.items(layout)], &self.look, cursor);
        }
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(items) = self.items(layout) {
            let (_, window) = panel_of(items, self.look.pads(0).0, self.look.popup_placement);
            operation.container(self.id.as_ref(), window);
        }
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event
            && self.wait.alt != modifiers.alt()
        {
            self.wait.alt = modifiers.alt();
            shell.request_redraw();
        }
        // The pointer, moved, pressed or scrolled, leads again.
        let pointer = matches!(event, Event::Mouse(_) | Event::Touch(_));
        if pointer && self.wait.keyed.take().is_some() {
            shell.request_redraw();
        }
        if self.key(event, layout, cursor, renderer, clipboard, shell) {
            return;
        }
        // A press outside the menu closes it in `iced_aw`, and goes on to
        // what lies under it.
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left | mouse::Button::Right
            )) | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let inside = layout
            .children()
            .next()
            .is_some_and(|content| cursor.is_over(content.bounds()));
        if pressed && !inside {
            self.inner
                .as_overlay_mut()
                .update(event, layout, cursor, renderer, clipboard, shell);
            *self.wait = self.wait.closed();
            return;
        }
        let release = (self.spots.borrow()).release(&mut self.wait.pressed, event, cursor);
        let left_release = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
        );
        // A release that keeps the menu open is not handed to `iced_aw`,
        // which closes it at every release of the left button; before a
        // draw has recorded the menu it is, and a row pressed and released
        // over itself acts.
        if left_release
            && release == Release::Keep
            && self.spots.borrow().menus.iter().any(Option::is_some)
        {
            self.spots.borrow_mut().down = false;
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        {
            let mut record = self.spots.borrow_mut();
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) {
                record.press = record.press.wrapping_add(1);
                record.down = true;
                shell.request_redraw();
            }
            record.release = match release {
                Release::Act(depth) => Some(depth),
                Release::Keep | Release::Close => None,
            };
        }
        let handed = self.spots.borrow().back(cursor);
        self.inner
            .as_overlay_mut()
            .update(event, layout, handed, renderer, clipboard, shell);
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.release = None;
            if left_release
                || matches!(
                    event,
                    Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
                )
            {
                record.down = false;
                shell.request_redraw();
            }
            std::mem::take(&mut record.acted)
        };
        if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        } else if left_release || matches!(event, Event::Window(window::Event::Resized(_))) {
            *self.wait = self.wait.closed();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let handed = self.spots.borrow().back(cursor);
        self.inner
            .as_overlay()
            .mouse_interaction(layout, handed, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// What a menu and a bar's titles draw of the theme `r`, each part by name
/// as text, for the contract's walk: a row's fill and its label's,
/// shortcut's, icon's and arrow's colours at rest, hovered, pressed and
/// disabled, the separator, the heading, the shadow, and a title's style
/// at rest, hovered, with its menu open and disabled.
#[cfg(test)]
pub(crate) fn walked(r: &ResolvedTheme) -> Vec<(String, String)> {
    use iced_widget::button::Status;
    let mut rows = Vec::new();
    let mut row = |part: &str, value: String| {
        rows.push((format!("crate::widgets::menu ({part})"), value));
    };
    match menu_look(r) {
        Err(unmapped) => row("look", unmapped.to_string()),
        Ok(look) => {
            for (i, state) in ["rest", "hovered", "pressed", "disabled"]
                .into_iter()
                .enumerate()
            {
                row(&format!("row, {state}"), format!("{:?}", look.rows.get(i)));
                row(
                    &format!("label, {state}"),
                    format!("{:?}", look.labels.get(i)),
                );
                row(
                    &format!("shortcut, {state}"),
                    format!("{:?}", look.shortcuts.get(i)),
                );
                row(
                    &format!("icon, {state}"),
                    format!("{:?}", look.icons.get(i)),
                );
                row(
                    &format!("arrow, {state}"),
                    format!("{:?}", look.arrows.get(i)),
                );
            }
            let s = &look.separator;
            row("separator", format!("{:?}", (s.fill, s.line, s.margin)));
            row("heading", format!("{:?}", look.section.color));
            row("shadow", format!("{:?}", look.shadow));
        }
    }
    for (status, name) in [
        (Status::Active, "rest"),
        (Status::Hovered, "hovered"),
        (Status::Pressed, "pressed"),
        (Status::Disabled, "disabled"),
    ] {
        let named = if status == Status::Disabled {
            ", under the pointer"
        } else {
            ", its menu open"
        };
        for (open, open_name) in [(None, ""), (Some(0), named)] {
            let style = title_style(r, 0, Rc::new(Cell::new(open)))
                .map(|style| style(&Theme::Light, status))
                .map(|style| (style.background, style.text_color));
            row(&format!("title, {name}{open_name}"), format!("{style:?}"));
        }
    }
    let bar = r.menu_bar.bar(WidgetState::DISABLED);
    row("bar, disabled", format!("{:?}", crate::fill_of(&bar, "")));
    rows
}

#[cfg(test)]
mod tests;
