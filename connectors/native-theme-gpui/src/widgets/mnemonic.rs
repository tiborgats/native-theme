//! A window's mnemonics (design ruling on mnemonics, §4 "Each lane", slices
//! 1 and 2): the controls read with mnemonics ([`super::Button::mnemonics`],
//! [`super::Checkbox::mnemonics`], [`super::Radio::mnemonics`],
//! [`super::TabBar::mnemonics`]), a group box's title read with them
//! ([`super::group_box_mnemonic`]) and the menu bar read with them
//! ([`super::MenuBar::mnemonics`]) offer their marks here while they are
//! drawn, and one keystroke interceptor asks core's
//! `native_theme::fonts::mnemonic_in_window` what an Alt+letter does with
//! the window's menus closed, as KDE's Qt Widgets do (kde-more.md K171,
//! K590, K605, K616 to K626, K644, K647 to K658).
//!
//! A control's offer lives as long as gpui keeps its element state, that
//! is while it is drawn: a control on a tab not shown, which gpui does not
//! draw, neither reacts nor counts in a tie, as Qt's hidden control (K624).
//! The controls take their turns in the order they were last drawn in, the
//! layout's order, which was Qt's creation order in every probe (K660); a
//! control drawn again after it was gone takes its place in it again. A
//! binding of the application's keymap that takes the Alt+letter is the
//! window's own shortcut, which shares its letter as a control does (K691).

use std::borrow::Cow;
use std::collections::HashMap;
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
use std::ops::Range;
use std::rc::Rc;

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
use gpui::{AnyElement, Bounds, Hsla, IntoElement, Pixels, StyledText, TextLayout, point, px};
use gpui::{
    AnyWindowHandle, App, ElementId, Entity, FocusHandle, Global, GlobalElementId, Keystroke,
    SharedString, Subscription, WeakEntity, Window,
};
use native_theme::fonts::{
    MnemonicAction, MnemonicControl, MnemonicControlKind, MnemonicEffect, MnemonicItem,
    MnemonicKey, MnemonicTarget, mnemonic_in_window, mnemonic_keys_active, qt_mnemonic,
    qt_strip_mnemonics,
};
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
use native_theme::{
    FontHinting, MnemonicUnderline,
    fonts::{
        MnemonicLineHost, QtMnemonicLine, mnemonic_line_shown, qt_line_ascent,
        qt_line_ascent_hinted, qt_mark_kerns, qt_mnemonic_line, qt_mnemonic_line_hinted,
        qt_mnemonic_pieces, qt_mnemonic_underlines,
    },
};

use super::{Menu, MenuBar, ThemeSource, keys};

/// The homes of `r` the mnemonic's line of Qt's band
/// (`typography.mnemonic_line` `QtBand`) is laid without: the system's font
/// hinting, `typography.rendering.hinting`, where the theme read none, as
/// under the bundled presets, which read no system. The line is then laid
/// by Qt's light rules (`fonts::qt_line_ascent`, `fonts::qt_mnemonic_line`),
/// never left out, as KDE always draws it: slight, the hinting they follow,
/// is the one K783's probe session read; under medium or full hinting at a
/// scale of 1 Qt lays it a whole-pixel descent away (K783, K1024), which
/// the line follows where the hinting is read
/// (`fonts::qt_line_ascent_hinted`, `fonts::qt_mnemonic_line_hinted`).
/// Empty where the theme places no band or read the hinting. The same
/// report as the iced connector's of the same name.
#[must_use]
pub fn mnemonic_line_unmapped(r: &native_theme::ResolvedTheme) -> Vec<crate::Unmapped> {
    let band = r.typography.mnemonic_line == Some(native_theme::MnemonicLinePlacement::QtBand);
    if band && r.typography.rendering.hinting.is_none() {
        vec![crate::Unmapped("typography.rendering.hinting")]
    } else {
        Vec::new()
    }
}

/// What a control does with the effect its mnemonic has on it.
pub(super) type Act = Rc<dyn Fn(MnemonicEffect, &mut Window, &mut App)>;

/// A control's mark as the keys see it, kept while the control is drawn.
pub(super) struct Offer {
    window: AnyWindowHandle,
    /// Its place among the window's elements, which starts with that of the
    /// group box it is drawn in.
    path: GlobalElementId,
    control: MnemonicControl,
    /// Its focus, by which a dialog's controls are told from those under it.
    focus: Option<FocusHandle>,
    act: Act,
}

/// The element state a bar read with mnemonics is drawn with: alive while
/// the bar is drawn.
struct BarDrawn;

/// A bar read with mnemonics as the keys see it.
struct DrawnBar {
    window: AnyWindowHandle,
    bar: WeakEntity<MenuBar>,
    /// Its element state, alive while it is drawn.
    drawn: WeakEntity<BarDrawn>,
    /// When it was last drawn, in the order of the window's offers.
    made: u64,
}

/// What a letter's previous press went to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    /// The control whose offer this is.
    Control(gpui::EntityId),
    /// The bar's title at this index.
    Title(usize),
    /// The window's own shortcut on the letter at this index among those
    /// taking it ([`shortcuts_on`]).
    Shortcut(usize),
}

/// The application's mnemonics: every window's offers and bars, and each
/// letter's previous press, kept for the whole process, as K605 measured
/// the titles' turns going on in a new window.
#[derive(Default)]
struct Mnemonics {
    made: u64,
    /// The offers in the order their controls take turns: as they were
    /// drawn, an offer drawn again placed right after the one drawn before
    /// it in the same frame ([`offer`]).
    offers: Vec<WeakEntity<Offer>>,
    /// The window drawing now and the offer it drew last, cleared once its
    /// frame is drawn.
    drawing: Option<(AnyWindowHandle, Option<WeakEntity<Offer>>)>,
    bars: Vec<DrawnBar>,
    /// The open menus read with mnemonics, whichever has the focus taking
    /// its letters before any binding does.
    menus: Vec<WeakEntity<Menu>>,
    last: HashMap<char, Last>,
    keys: Option<Subscription>,
}

impl Global for Mnemonics {}

/// `keystroke` as the mnemonics see it: a key that types one character, not
/// a control character (Enter's, Tab's), with Alt and Shift held or not;
/// `None` for any other key and with Control, the platform key or Fn held,
/// which were not measured as mnemonic keys. The character read is the one
/// the key types (`key_char`), so AltGr's, which holds no Alt under X11 and
/// Wayland, is its own.
pub(super) fn mnemonic_key(keystroke: &Keystroke) -> Option<MnemonicKey> {
    let held = keystroke.modifiers;
    if held.control || held.platform || held.function {
        return None;
    }
    let one = |text: &str| {
        let mut chars = text.chars();
        chars.next().filter(|_| chars.next().is_none())
    };
    let ch = match keystroke.key_char.as_deref() {
        Some(typed) => one(typed),
        None if keystroke.key == "space" => Some(' '),
        None => one(&keystroke.key),
    }
    .filter(|ch| !ch.is_control())?;
    Some(MnemonicKey::Char {
        ch,
        alt: held.alt,
        shift: held.shift,
    })
}

/// Whether the installed theme's labels take mnemonic keys: it states a
/// mnemonic mode ([`mnemonic_keys_active`]).
pub(super) fn mnemonic_keys_on(cx: &App) -> bool {
    ThemeSource::of(cx)
        .is_some_and(|ThemeSource::Next(r)| mnemonic_keys_active(r.typography.mnemonic_underline))
}

/// `label` as shown where it is read with mnemonics (`read`): its marks
/// stripped (`qt_strip_mnemonics`); else as written.
pub(super) fn shown(label: &SharedString, read: bool) -> SharedString {
    if !read {
        return label.clone();
    }
    match qt_strip_mnemonics(label) {
        Cow::Borrowed(_) => label.clone(),
        Cow::Owned(text) => text.into(),
    }
}

/// The character `label` marks, by Qt's rule (`qt_mnemonic`).
pub(super) fn mark_of(label: &str) -> Option<char> {
    qt_mnemonic(label).map(|(mark, _)| mark)
}

/// `label`'s shown text with the line under the character it marks, as
/// KDE's Qt draws it (`fonts::qt_mnemonic_line`, kde-more.md K667 to K674),
/// to stand where the shown text would: the line is painted in the text's
/// colour over the text while it shows (`fonts::mnemonic_line_shown`: the
/// theme's mode and Alt held, K593), and Alt pressed or released asks for a
/// new frame. `None` where the theme states no mode that shows a line, or
/// `label` marks no character or several (K599's: the rule was measured
/// under one), or holds more than one line.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
pub(super) fn line_under(label: &str, host: MnemonicLineHost, cx: &App) -> Option<AnyElement> {
    let marked = Marked::of(label, line_mode(cx))?;
    let text = StyledText::new(marked.shown.clone());
    let laid = (text.layout().clone(), text.into_any_element(), false);
    Some(Underlined::new(marked, host, laid).into_any_element())
}

/// The installed theme's mnemonic mode (`typography.mnemonic_underline`),
/// as [`lined`] takes it, where the theme places the line as Qt's band
/// (`typography.mnemonic_line` `MnemonicLinePlacement::QtBand`, K667 to
/// K673), the one line the connector draws; `None` without a theme or
/// that placement, as gpui and gpui-component draw no line under a
/// mnemonic of their own.
pub(super) fn line_mode(cx: &App) -> Option<Option<native_theme::MnemonicUnderline>> {
    ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
        (r.typography.mnemonic_line == Some(native_theme::MnemonicLinePlacement::QtBand))
            .then_some(r.typography.mnemonic_underline)
    })
}

/// The control a label read with mnemonics belongs to, which says where its
/// split label stands and where its line is cut (probe Q26, K707 to K710).
#[cfg_attr(
    not(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    )),
    allow(dead_code, reason = "no line is drawn without the system's faces")
)]
pub(super) enum LabelOwner {
    /// A push button, whose label is centred on the width drawn and whose
    /// line is cut at its rect less 2 logical pixels on each side
    /// (`QtMnemonicLine::cut_to_push_button`, K707, K708): the rect, the
    /// button's box with its margin as Qt counts it in the widget (K149),
    /// as the button records it while it is laid.
    PushButton(Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>),
    /// A check box or a radio button: the label keeps its start, and while
    /// it is drawn wider than laid out its glyphs and line are clipped to
    /// its start plus its laid-out width rounded up (K670, K709).
    CheckBox,
    /// A tab, whose label is centred on the width drawn: `&Tabs`, whose mark
    /// kerns, moves 1 px left as its line shows (K615, K628). Nothing of it
    /// is cut: whether Qt cuts one reaching past the tab's own room for it,
    /// by half of what the split adds, was not measured.
    Tab,
    /// A group box's title, centred on the width drawn where the theme
    /// centres it, as every label Qt centres (K638), else keeping its start.
    /// Nothing of it is cut: whether Qt cuts its line was not measured.
    Title {
        /// Whether the theme centres it (`group_box.title_align`).
        centred: bool,
    },
}

impl LabelOwner {
    /// Whether the label is centred in its control, and so on the width
    /// drawn while it is split.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    fn centres(&self) -> bool {
        match self {
            Self::PushButton(_) | Self::Tab => true,
            Self::CheckBox => false,
            Self::Title { centred } => *centred,
        }
    }
}

/// A control's label `text`, the element that lays the shown text of
/// `label` ([`shown`]) in `shaped` and centres it in its own box where
/// `centred` (`paragraph::laid`), with the line under its mark as
/// [`line_under`] draws a menu's (its host `MnemonicLineHost::Control`,
/// K667 to K669, K674) under the theme's mode `mode` ([`line_mode`]), placed
/// and cut as its `owner`'s; `text` alone in [`line_under`]'s cases of
/// `None`.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
pub(super) fn lined(
    label: &str,
    (text, shaped, centred): (AnyElement, TextLayout, bool),
    mode: Option<Option<MnemonicUnderline>>,
    owner: LabelOwner,
) -> AnyElement {
    match Marked::of(label, mode) {
        Some(marked) => {
            let mut lined =
                Underlined::new(marked, MnemonicLineHost::Control, (shaped, text, centred));
            lined.owner = Some(owner);
            lined.into_any_element()
        }
        None => text,
    }
}

/// A control's label `text` ([`lined`] where the system's faces are read):
/// no line is drawn without them.
#[cfg(not(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
)))]
pub(super) fn lined(
    _: &str,
    (text, _, _): (gpui::AnyElement, gpui::TextLayout, bool),
    _: Option<Option<native_theme::MnemonicUnderline>>,
    _: LabelOwner,
) -> gpui::AnyElement {
    text
}

/// What a label read with mnemonics shows and marks, for the line under
/// its mark: the theme's mode, where one shows a line, the shown text of
/// one line, the one marked character's bytes in it and the pieces KDE's
/// Qt draws it in while the line shows.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
struct Marked {
    shown: SharedString,
    mark: Range<usize>,
    pieces: Vec<Range<usize>>,
    mode: Option<MnemonicUnderline>,
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
impl Marked {
    /// `label` as [`line_under`] reads it under the theme's mode `mode`
    /// ([`line_mode`]); `None` in its cases.
    fn of(label: &str, mode: Option<Option<MnemonicUnderline>>) -> Option<Self> {
        let mode = mode?;
        if !mnemonic_line_shown(mode, true) {
            return None;
        }
        let [mark] = <[Range<usize>; 1]>::try_from(qt_mnemonic_underlines(label)).ok()?;
        let pieces = qt_mnemonic_pieces(label)?;
        let shown = SharedString::from(qt_strip_mnemonics(label).into_owned());
        if shown.contains('\n') {
            return None;
        }
        Some(Self {
            shown,
            mark,
            pieces,
            mode,
        })
    }
}

/// A label's text and the line under its mark ([`line_under`], [`lined`]).
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
struct Underlined {
    /// The element that lays the label's text in `shaped` and paints it.
    text: AnyElement,
    shaped: TextLayout,
    /// Whether `text` centres the line in its box itself.
    centred: bool,
    /// The label as shown.
    shown: SharedString,
    /// The marked character's bytes in the shown text.
    mark: Range<usize>,
    /// The pieces of the shown text KDE's Qt draws the label in.
    pieces: Vec<Range<usize>>,
    host: MnemonicLineHost,
    mode: Option<MnemonicUnderline>,
    /// A control's label's owner; `None` for a menu's.
    owner: Option<LabelOwner>,
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
impl gpui::Element for Underlined {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        (self.text.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let alt = window.modifiers().alt;
        window.on_modifiers_changed(move |event, window, _| {
            if event.modifiers.alt != alt {
                window.refresh();
            }
        });
        if !mnemonic_line_shown(self.mode, alt) {
            self.text.paint(window, cx);
            return;
        }
        let hinting =
            ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| r.typography.rendering.hinting);
        match self.split(window) {
            Some(split) => {
                // A check box's or a radio button's label drawn wider than
                // laid out is clipped to its rect (K709).
                let clip =
                    matches!(self.owner, Some(LabelOwner::CheckBox)) && split.drawn > split.unsplit;
                let mut draw = |window: &mut Window| {
                    if split.paint(window, cx) {
                        self.paint_line(Some(&split), hinting, window);
                    }
                };
                if clip {
                    let rect = Bounds::from_corners(
                        point(px(split.left), px(0.0)),
                        point(
                            px(split.left + split.unsplit.ceil()),
                            window.viewport_size().height,
                        ),
                    );
                    window.with_content_mask(Some(gpui::ContentMask { bounds: rect }), draw);
                } else {
                    draw(window);
                }
            }
            None => {
                self.text.paint(window, cx);
                self.paint_line(None, hinting, window);
            }
        }
    }
}

/// A label's text as KDE's Qt draws it while its mnemonic's line shows
/// (`fonts::qt_mnemonic_pieces`, K637): each piece shaped apart, the next
/// one's pen where the one before it ends.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
struct Split {
    /// Each piece's pen from the window's left edge, and the piece.
    pieces: Vec<(f32, gpui::ShapedLine)>,
    /// The index in `pieces` of the marked character's.
    mark: usize,
    /// Where the unsplit text starts, from the window's left edge.
    left: f32,
    /// The top of the line box the pieces are painted in, and its height.
    top: f32,
    line_height: Pixels,
    /// The unsplit text's width as gpui lays it, and the pieces' summed.
    unsplit: f32,
    drawn: f32,
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
impl Split {
    /// Paints the pieces; whether every one painted.
    fn paint(&self, window: &mut Window, cx: &mut App) -> bool {
        let mut painted = true;
        for (pen, piece) in &self.pieces {
            let at = point(px(*pen), px(self.top));
            let done = piece.paint(
                at,
                self.line_height,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
            painted &= done.is_ok();
        }
        painted
    }
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
impl Underlined {
    /// `marked`'s text, laid by `text` in `shaped` and centred in its box by
    /// it where `centred`, with the line under its mark in `host`.
    fn new(
        marked: Marked,
        host: MnemonicLineHost,
        (shaped, text, centred): (TextLayout, AnyElement, bool),
    ) -> Self {
        let Marked {
            shown,
            mark,
            pieces,
            mode,
        } = marked;
        Self {
            text,
            shaped,
            centred,
            shown,
            mark,
            pieces,
            host,
            mode,
            owner: None,
        }
    }

    /// The left edge and the top of the line box gpui paints the laid text
    /// `laid` in: the place its text element was prepainted at, the line
    /// moved along it as gpui aligns it in that box (text_system/line.rs,
    /// `aligned_origin_x`, in its order of operations), by the text's own
    /// centring where `centred`, else by the style's alignment.
    fn origin(&self, laid: &gpui::LineLayout, window: &Window) -> (f32, f32) {
        let at = self.shaped.bounds();
        let align = if self.centred {
            gpui::TextAlign::Center
        } else {
            window.text_style().text_align
        };
        let [left, top, room, width] =
            [at.left(), at.top(), at.size.width, laid.width].map(f32::from);
        let left = match align {
            gpui::TextAlign::Left => left,
            gpui::TextAlign::Center => (left + left + room - width) / 2.0,
            gpui::TextAlign::Right => left + room - width,
        };
        (left, top)
    }

    /// The label split as KDE's Qt draws it while the line shows (K637):
    /// its pieces (`fonts::qt_mnemonic_pieces`) shaped apart in the text's
    /// style, laid one after another from where the unsplit text starts,
    /// the unsplit text's laid-out width unchanged (K638); a menu bar's
    /// title, a push button's label and a tab's, which Qt centres in their
    /// rects, centred on the width drawn, so moved left by half what the
    /// split adds (K615, K638, K707: `fonts::qt_centred_pen_x`'s halving
    /// toward zero at 1/64 px draws the same pixels as the half not cut, its
    /// doc says), a label
    /// laid from its start keeping it (K638, K709). `None` where the label
    /// is one piece, and where
    /// gpui does not lay its glyphs from left to right in the text's order:
    /// a right-to-left or mixed label, whose pieces bidi places and whose
    /// joined letters Qt keeps across the split (K640), which shaping the
    /// pieces apart would break, is drawn whole.
    fn split(&self, window: &Window) -> Option<Split> {
        if self.pieces.len() < 2 {
            return None;
        }
        let line = self.shaped.line_layouts().first().cloned()?;
        let laid = &line.unwrapped_layout;
        let mut glyphs = laid.runs.iter().flat_map(|run| run.glyphs.iter());
        let mut before = glyphs.next()?;
        for glyph in glyphs {
            if glyph.index <= before.index || glyph.position.x < before.position.x {
                return None;
            }
            before = glyph;
        }
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let mut shaped = Vec::with_capacity(self.pieces.len());
        for piece in &self.pieces {
            let text = SharedString::from(self.shown.get(piece.clone())?.to_owned());
            let runs = [style.to_run(text.len())];
            #[allow(
                clippy::disallowed_methods,
                reason = "the piece holds no newline (`Marked::of` refuses a label of more than \
                          one line) and its one run is the whole piece, so it neither splits a \
                          character nor runs past the text, the cases the ban names"
            )]
            shaped.push(window.text_system().shape_line(text, size, &runs, None));
        }
        let mark = self
            .pieces
            .iter()
            .position(|piece| piece.start == self.mark.start)?;
        let (left, top) = self.origin(laid, window);
        let unsplit = f32::from(laid.width);
        let drawn: f32 = shaped.iter().map(|piece| f32::from(piece.width())).sum();
        let centred = matches!(self.host, MnemonicLineHost::MenuBarTitle)
            || self.owner.as_ref().is_some_and(LabelOwner::centres);
        let start = if centred {
            left - (drawn - unsplit) / 2.0
        } else {
            left
        };
        let mut pen = start;
        let pieces = shaped
            .into_iter()
            .map(|piece| {
                let at = pen;
                pen += f32::from(piece.width());
                (at, piece)
            })
            .collect();
        Some(Split {
            pieces,
            mark,
            left,
            top,
            line_height: self.shaped.line_height(),
            unsplit,
            drawn,
        })
    }

    /// Paints the line under the mark of the laid text, the band
    /// from core's rule (`fonts::qt_mnemonic_line`): on Qt's unrounded
    /// baseline (K673), the line box gpui centres in the line (its ascent
    /// and descent, text_system/line.rs `paint_line`) lowered by Qt's ascent
    /// of the label's face (`fonts::qt_line_ascent`, K672); in the face gpui
    /// shaped the marked character in (K640); under the marked piece of
    /// the `split` label from its pen to its own advance (K639, K669), or,
    /// drawn whole, under the marked character's glyphs from their left
    /// edge to their right as gpui lays them, in either direction (K639);
    /// cut at the label's rect where the mark kerns (`fonts::qt_mark_kerns`
    /// of the pieces' width summed against the unsplit text's,
    /// `QtMnemonicLine::cut_to_label`, K670), a title's from its left edge,
    /// an entry's or a control's to its left edge plus its width rounded up
    /// to a whole pixel, and not cut where no rule says whether it kerns (a
    /// label drawn whole) nor in a tab or a group box's title
    /// ([`LabelOwner::Tab`], [`LabelOwner::Title`]); a push button's,
    /// kerning or not, at its rect less 2 logical pixels on each side
    /// (`QtMnemonicLine::cut_to_push_button`, K708), the rect the button's prepaint recorded before this paint;
    /// antialiased row by row by its cover, or solid on its rows and columns.
    ///
    /// Nothing where a face is not known or the core cannot follow the rule
    /// for it, the size or the scale, a fallback face among them (gpui names
    /// no face for the id of one it falls back to); where the marked
    /// character is drawn in more than one face; and where the core does not
    /// say which columns to paint or how to cut.
    fn paint_line(&self, split: Option<&Split>, hinting: Option<FontHinting>, window: &mut Window) {
        let Some(line) = self.shaped.line_layouts().first().cloned() else {
            return;
        };
        let laid = &line.unwrapped_layout;
        let (left, top) = self.origin(laid, window);
        let mark = match split {
            Some(split) => split.pieces.get(split.mark).and_then(|(pen, piece)| {
                let (_, font) = marked(piece, &(0..piece.len()))?;
                Some((*pen..pen + f32::from(piece.width()), font))
            }),
            None => marked(laid, &self.mark)
                .map(|(piece, font)| (left + piece.start..left + piece.end, font)),
        };
        let Some((piece, mark_font)) = mark else {
            return;
        };
        let style = window.text_style();
        let size = f32::from(style.font_size.to_pixels(window.rem_size()));
        let Some(label) = face_key(&style.font()) else {
            return;
        };
        let Some(mark) = window
            .text_system()
            .get_font_for_id(mark_font)
            .and_then(|font| face_key(&font))
        else {
            return;
        };
        let scale = window.scale_factor();
        let Some((label_data, label_index)) = super::bounding::face_data(as_key(&label)) else {
            return;
        };
        let Some((data, index)) = super::bounding::face_data(as_key(&mark)) else {
            return;
        };
        let kerns = split
            .and_then(|split| qt_mark_kerns(&data, index, size, split.drawn, split.unsplit))
            == Some(true);
        let [width, high, ascent, descent] = [
            laid.width,
            self.shaped.line_height(),
            laid.ascent,
            laid.descent,
        ]
        .map(f32::from);
        let line = qt_line(
            LineFaces {
                label: (label_data.as_ref(), label_index),
                mark: (data.as_ref(), index),
            },
            size,
            scale,
            hinting,
            self.host,
            top + (high - ascent - descent) / 2.0,
            piece,
        );
        let Some(line) = line else {
            return;
        };
        let line = if let Some(LabelOwner::PushButton(rect)) = &self.owner {
            let rect = rect.get();
            rect.and_then(|rect| {
                let [l, r] = [rect.left(), rect.right()].map(|v| f32::from(v) * scale);
                line.cut_to_push_button(l, r, scale)
            })
        } else if !kerns || matches!(self.owner, Some(LabelOwner::Tab | LabelOwner::Title { .. })) {
            Some(line)
        } else if line.antialiased {
            line.cut_to_label(left * scale, f32::INFINITY)
        } else {
            line.cut_to_label(f32::NEG_INFINITY, (left + width.ceil()) * scale)
        };
        let Some(line) = line else {
            return;
        };
        let colour = style.color;
        let mut band = |[left, top, right, bottom]: [f32; 4], cover: f32| {
            let at = Bounds::from_corners(
                point(px(left / scale), px(top / scale)),
                point(px(right / scale), px(bottom / scale)),
            );
            window.paint_quad(gpui::fill(
                at,
                Hsla {
                    a: colour.a * cover,
                    ..colour
                },
            ));
        };
        let bottom = line.top + line.height;
        if line.antialiased {
            let (left, right) = (line.left.floor(), line.right.ceil());
            let mut row = line.top.floor();
            while row < bottom {
                let cover = (row + 1.0).min(bottom) - row.max(line.top);
                if cover > 0.0 {
                    band([left, row, right, row + 1.0], cover);
                }
                row += 1.0;
            }
        } else if let (Some(rows), Some(columns)) = (line.aliased_rows(), line.aliased_columns())
            && !rows.is_empty()
            && !columns.is_empty()
        {
            // a device pixel's index lies far inside f32's exact integers
            #[allow(clippy::cast_precision_loss)]
            let edges = [columns.start, rows.start, columns.end, rows.end].map(|at| at as f32);
            band(edges, 1.0);
        }
    }
}

/// The faces a mnemonic's line is laid in, each a face's file and its index
/// in it: the label's, whose ascent places the baseline (K672), and the
/// marked character's, whose figures place the line (K640, K1025).
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
pub(super) struct LineFaces<'a> {
    pub(super) label: (&'a [u8], u32),
    pub(super) mark: (&'a [u8], u32),
}

/// The mnemonic's line of Qt's band under the marked piece `piece` (its
/// left and right edges in logical pixels from the window's left edge) of
/// a label in `faces` at `size` px, whose line box's top lies at
/// `line_top`, at the device-pixel ratio `scale`, by the rules the system's
/// font hinting `hinting` takes: where it is read, the hinted ones
/// (`fonts::qt_line_ascent_hinted`, `fonts::qt_mnemonic_line_hinted`; K783,
/// K1024); where it is not, Qt's light ones (`fonts::qt_line_ascent`,
/// `fonts::qt_mnemonic_line`), those of slight hinting, which K783's
/// session read ([`mnemonic_line_unmapped`] reports the hinting). The
/// baseline lies the label's Qt ascent below the line box's top (K672).
/// `None` where the core refuses a face or a figure.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
pub(super) fn qt_line(
    faces: LineFaces<'_>,
    size: f32,
    scale: f32,
    hinting: Option<FontHinting>,
    host: MnemonicLineHost,
    line_top: f32,
    piece: Range<f32>,
) -> Option<QtMnemonicLine> {
    let (face, index) = faces.label;
    let ascent = match hinting {
        Some(hinting) => qt_line_ascent_hinted(face, index, size, scale, Some(hinting)),
        None => qt_line_ascent(face, index, size),
    }?;
    let baseline = line_top + ascent;
    let (face, index) = faces.mark;
    match hinting {
        Some(hinting) => qt_mnemonic_line_hinted(
            face,
            index,
            size,
            scale,
            Some(hinting),
            host,
            baseline,
            piece,
        ),
        None => qt_mnemonic_line(face, index, size, scale, host, baseline, piece),
    }
}

/// The left and right edges, from the line's start, of the glyphs gpui
/// shaped the characters `mark` of `laid`'s text into, whichever way they
/// run: a glyph from where it stands to where the next glyph to its right
/// does, or the line's end; and the font they are drawn in. `None` where the
/// line holds none of them, or they are drawn in more than one font.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn marked(laid: &gpui::LineLayout, mark: &Range<usize>) -> Option<(Range<f32>, gpui::FontId)> {
    let glyphs = || {
        laid.runs.iter().flat_map(|run| {
            run.glyphs
                .iter()
                .map(move |glyph| (f32::from(glyph.position.x), glyph.index, run.font_id))
        })
    };
    let end = f32::from(laid.width);
    let mut font = None;
    let mut edges: Option<Range<f32>> = None;
    for (x, _, id) in glyphs().filter(|(_, at, _)| mark.contains(at)) {
        if font.is_some_and(|font| font != id) {
            return None;
        }
        font = Some(id);
        let right = glyphs()
            .map(|(other, _, _)| other)
            .filter(|other| *other > x)
            .fold(end, f32::min);
        edges = Some(match edges {
            Some(edges) => edges.start.min(x)..edges.end.max(right),
            None => x..right,
        });
    }
    Some((edges?, font?))
}

/// A face as `bounding` keys it: a family, a weight and a slant.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
type FaceKey = (std::sync::Arc<str>, u16, native_theme::FontStyle);

/// `key` as `bounding`'s functions take it.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn as_key(key: &FaceKey) -> (&std::sync::Arc<str>, u16, native_theme::FontStyle) {
    (&key.0, key.1, key.2)
}

/// The family, weight and slant of `font`; `None` where its weight is not
/// one of `u16`.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn face_key(font: &gpui::Font) -> Option<FaceKey> {
    let weight = font.weight.0.round();
    if !(0.0..=f32::from(u16::MAX)).contains(&weight) {
        return None;
    }
    // checked to lie in u16's range, and whole
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let weight = weight as u16;
    let slant = match font.style {
        gpui::FontStyle::Normal => native_theme::FontStyle::Normal,
        gpui::FontStyle::Italic => native_theme::FontStyle::Italic,
        gpui::FontStyle::Oblique => native_theme::FontStyle::Oblique,
    };
    Some((std::sync::Arc::from(font.family.as_ref()), weight, slant))
}

/// Offers the control keyed `id` to its window's mnemonics while it is
/// drawn: its mark, state and kind (`control`), its focus, and what it does
/// with an effect (`act`). Its turn comes in the order the controls are
/// drawn, as KDE's Qt's come in the order they were made (K660): an offer
/// drawn after another in the same frame is placed right after it, and one
/// drawn first in its frame keeps its place, a new one coming last. So a
/// cached view gpui does not draw again keeps its controls' places among
/// those drawn round it. One in a panel on its way out is offered no more:
/// its letter does nothing, or is another control's.
pub(super) fn offer(
    id: impl Into<ElementId>,
    control: MnemonicControl,
    focus: Option<&FocusHandle>,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) {
    if super::popup::leaving() {
        return;
    }
    let at = window.window_handle();
    let id = id.into();
    let path = window.with_global_id(id.clone(), |path, _| path.clone());
    let offer: Entity<Offer> = window.use_keyed_state(id, cx, |_, _| Offer {
        window: at,
        path,
        control,
        focus: focus.cloned(),
        act: act.clone(),
    });
    let own = offer.downgrade();
    let all = cx.default_global::<Mnemonics>();
    all.offers.retain(|held| held.upgrade().is_some());
    let before = match all.drawing.take() {
        Some((window, before)) if window == at => before,
        _ => {
            cx.defer(|cx| cx.default_global::<Mnemonics>().drawing = None);
            None
        }
    };
    let all = cx.default_global::<Mnemonics>();
    match before.filter(|before| *before != own && all.offers.contains(before)) {
        Some(before) => {
            all.offers.retain(|held| *held != own);
            if let Some(ix) = all.offers.iter().position(|held| *held == before) {
                all.offers.insert(ix.saturating_add(1), own.clone());
            }
        }
        None if !all.offers.contains(&own) => all.offers.push(own.clone()),
        None => {}
    }
    all.drawing = Some((at, Some(own)));
    offer.update(cx, |offer, _| {
        offer.control = control;
        offer.focus = focus.cloned();
        offer.act = act;
    });
    hear(cx);
}

/// The name in the element id of a group box read with mnemonics, by which a
/// control drawn in one is told ([`offer_in_box`]).
pub(super) const GROUP_BOX: &str = "native-mnemonic-group-box";

/// Offers the control keyed `id`, which marks no letter, where it is drawn in
/// a group box read with mnemonics, so that the box's letter finds it among
/// its children, disabled or not ([`stopped_before`]); nothing elsewhere.
pub(super) fn offer_in_box(
    id: impl Into<ElementId>,
    enabled: bool,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    if !mnemonic_keys_on(cx) {
        return;
    }
    let id = id.into();
    let boxed = window.with_global_id(id.clone(), |path, _| {
        path.iter()
            .any(|id| matches!(id, ElementId::NamedChild(_, name) if **name == *GROUP_BOX))
    });
    if boxed {
        let control = MnemonicControl::new(None, enabled, true, MnemonicControlKind::Button);
        offer(id, control, Some(focus), Rc::new(|_, _, _| {}), window, cx);
    }
}

/// Whether a push button, a check box, a radio button or a text field of the
/// connector's that is disabled stands before the one that has `found` among
/// those drawn in the group box at `path`, in the order they are drawn: it
/// stops the box's letter (K657). Not where `found` is no such control's,
/// whose place among them nothing tells. A child's path holds the box's own
/// id, the last in `path`, after the id of gpui-component's `GroupBox`,
/// which draws the box.
pub(super) fn stopped_before(
    found: &FocusHandle,
    path: &GlobalElementId,
    window: &Window,
    cx: &App,
) -> bool {
    let (Some(all), Some((own, round))) = (cx.try_global::<Mnemonics>(), path.split_last()) else {
        return false;
    };
    let inside = |at: &GlobalElementId| {
        at.strip_prefix(round)
            .is_some_and(|within| within.contains(own))
    };
    let at = window.window_handle();
    let mut stopped = false;
    for offer in all.offers.iter().filter_map(WeakEntity::upgrade) {
        let offer = offer.read(cx);
        let child = matches!(
            offer.control.kind,
            MnemonicControlKind::Button
                | MnemonicControlKind::CheckBox
                | MnemonicControlKind::Radio { .. }
        );
        if !child || offer.window != at || !inside(&offer.path) {
            continue;
        }
        if offer.focus.as_ref() == Some(found) {
            return stopped;
        }
        stopped |= !offer.control.enabled;
    }
    false
}

/// Takes `bar`, read with mnemonics, as its window's bar for the keys
/// while it is drawn: its offer lives as long as gpui keeps the element
/// state it is drawn with, as a control's does, so a bar the application
/// keeps but no longer draws takes no key, as a hidden `QMenuBar`'s
/// shortcuts do not fire (K688, K689); of several, the one drawn last takes
/// them. A bar drawn again after it was not takes its letters at once, every
/// letter's turns starting again ([`bar_back`]). One in a panel on its way
/// out takes none.
pub(super) fn offer_bar(bar: WeakEntity<MenuBar>, window: &mut Window, cx: &mut App) {
    if super::popup::leaving() {
        return;
    }
    let at = window.window_handle();
    let drawn = window
        .use_keyed_state("native-mnemonic-bar", cx, |_, _| BarDrawn)
        .downgrade();
    let all = cx.default_global::<Mnemonics>();
    all.made = all.made.saturating_add(1);
    let made = all.made;
    all.bars.retain(|held| held.bar.upgrade().is_some());
    match all.bars.iter_mut().find(|held| held.bar == bar) {
        Some(held) => {
            if held.drawn != drawn {
                all.last.clear();
            }
            held.window = at;
            held.drawn = drawn;
            held.made = made;
        }
        None => all.bars.push(DrawnBar {
            window: at,
            bar,
            drawn,
            made,
        }),
    }
    hear(cx);
}

/// A bar shown or enabled again: every letter's turns start again, as
/// KDE's Qt's do after presses made while the bar was hidden (K692: Alt+F
/// had clicked a button alone twice; shown, the bar's next press went to
/// the button again, the tie's first turn). Whether a turn kept from before
/// the bar was hidden lasts through it was not measured: it starts again
/// too.
pub(super) fn bar_back(cx: &mut App) {
    cx.default_global::<Mnemonics>().last.clear();
}

/// Takes `menu`, open and read with mnemonics, for the keys: the one with
/// the focus takes its letters, and the bar's titles' (K642, K643), as
/// they are pressed, before gpui hands them to a binding (`window.rs`,
/// `dispatch_key_event`: interceptors, then bindings, then the elements'
/// listeners), as a popup that has the keyboard keeps them on the desktop.
pub(super) fn offer_menu(menu: WeakEntity<Menu>, cx: &mut App) {
    let all = cx.default_global::<Mnemonics>();
    all.menus.retain(|held| held.upgrade().is_some());
    if !all.menus.contains(&menu) {
        all.menus.push(menu);
    }
    hear(cx);
}

/// Does what `keystroke` does to the open menu with the focus, read with
/// mnemonics (`Menu::mnemonic`); whether it took the key.
fn pressed_in_menu(keystroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
    let menus: Vec<Entity<Menu>> = match cx.try_global::<Mnemonics>() {
        Some(all) => all.menus.iter().filter_map(WeakEntity::upgrade).collect(),
        None => return false,
    };
    menus
        .into_iter()
        .any(|menu| menu.update(cx, |menu, cx| menu.mnemonic(keystroke, window, cx)))
}

/// The window's bar read with mnemonics that is drawn, the one drawn last
/// where several are, where it has one and it is enabled: a disabled
/// `QMenuBar`'s titles take no key and leave every tie, the letter going on
/// (K690), so its titles are passed to `mnemonic_in_window` as none, not
/// each disabled.
fn bar_of(window: &Window, cx: &App) -> Option<Entity<MenuBar>> {
    let at = window.window_handle();
    cx.try_global::<Mnemonics>()?
        .bars
        .iter()
        .filter(|held| held.window == at && held.drawn.upgrade().is_some())
        .max_by_key(|held| held.made)
        .and_then(|held| held.bar.upgrade())
        .filter(|bar| !bar.read(cx).is_disabled())
}

/// The titles of the window's bar read with mnemonics, for a menu that
/// takes them as a bar's menu does (K643); none without such a bar.
pub(super) fn bar_titles(window: &Window, cx: &App) -> Rc<[MnemonicItem]> {
    bar_of(window, cx).map_or_else(|| Rc::from([]), |bar| bar.read(cx).mnemonic_titles())
}

/// How many bindings of the application's keymap take `keystroke` now,
/// each action handled along the focus's path or globally, as gpui would
/// run it (`Keymap::bindings_for_input` at the window's context stack,
/// `Window::is_action_available`): the window's own shortcuts on Alt and
/// the letter, each as a `QShortcut` of the window is (K691; two on one
/// key, K699). None where the keymap cannot be read, being changed.
fn shortcuts_on(keystroke: &Keystroke, window: &Window, cx: &App) -> usize {
    let keymap = cx.key_bindings();
    let Ok(keymap) = keymap.try_borrow() else {
        return 0;
    };
    let (bindings, _) =
        keymap.bindings_for_input(std::slice::from_ref(keystroke), &window.context_stack());
    bindings
        .iter()
        .filter(|binding| window.is_action_available(binding.action(), cx))
        .count()
}

/// Installs the interceptor once.
fn hear(cx: &mut App) {
    if cx.default_global::<Mnemonics>().keys.is_some() {
        return;
    }
    let keys = cx.intercept_keystrokes(|event, window, cx| {
        if event.keystroke.is_modifier_key() {
            return;
        }
        if pressed_in_menu(&event.keystroke, window, cx) || pressed(&event.keystroke, window, cx) {
            window.prevent_default();
            cx.stop_propagation();
        }
    });
    cx.default_global::<Mnemonics>().keys = Some(keys);
}

/// Does what `keystroke` does to the window with its menus closed as a
/// mnemonic ([`mnemonic_in_window`]); whether it took the key. Only where
/// the theme states a mode, no menu of the bar is open and no popup has the
/// focus, which take their own keys. While a dialog or a sheet is open, as
/// Qt's dialog is a window of its own, only the controls in it count, and no
/// title.
fn pressed(keystroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
    if !mnemonic_keys_on(cx) || keys::within(keys::POPUP, window) {
        return false;
    }
    let Some(key) = mnemonic_key(keystroke) else {
        return false;
    };
    // A letter typed without Alt, or with Alt and Shift, goes on whatever
    // the window holds (`mnemonic_in_window`, K616, K625): not looked up.
    if matches!(
        key,
        MnemonicKey::Char { alt: false, .. } | MnemonicKey::Char { shift: true, .. }
    ) {
        return false;
    }
    let bar = bar_of(window, cx);
    if bar
        .as_ref()
        .is_some_and(|bar| bar.read(cx).open_menu().is_some())
    {
        return false;
    }
    let modal = super::overlay::modal_shown(window, cx);
    let holder = if modal {
        match super::overlay::modal_holder(window, cx) {
            Some(holder) => Some(holder),
            None => return false,
        }
    } else {
        None
    };
    let at = window.window_handle();
    let mut offers: Vec<Entity<Offer>> = match cx.try_global::<Mnemonics>() {
        Some(all) => all.offers.iter().filter_map(WeakEntity::upgrade).collect(),
        None => return false,
    };
    offers.retain(|offer| {
        let offer = offer.read(cx);
        offer.window == at
            && holder.as_ref().is_none_or(|holder| {
                offer
                    .focus
                    .as_ref()
                    .is_some_and(|focus| holder.contains(focus, window))
            })
    });
    let mut controls: Vec<MnemonicControl> = offers.iter().map(|o| o.read(cx).control).collect();
    let titles = match (&bar, modal) {
        (Some(bar), false) => bar.read(cx).mnemonic_titles(),
        _ => Rc::from([]),
    };
    let letter = match key {
        MnemonicKey::Char { ch, .. } => ch.to_lowercase().next(),
        _ => None,
    };
    // The window's own shortcuts on the letter, one member each, after the
    // controls: their turns come after theirs and before the titles' (K691,
    // K696 to K700).
    let shortcuts = if !modal && letter.is_some() {
        shortcuts_on(keystroke, window, cx)
    } else {
        0
    };
    let shortcut = |ix: usize| ix.checked_sub(offers.len()).filter(|&nth| nth < shortcuts);
    controls.extend(
        (0..shortcuts)
            .map(|_| MnemonicControl::new(letter, true, true, MnemonicControlKind::Shortcut)),
    );
    let held = letter.and_then(|letter| cx.try_global::<Mnemonics>()?.last.get(&letter).copied());
    let last = held.and_then(|held| match held {
        Last::Title(ix) => (ix < titles.len()).then_some(MnemonicTarget::Title(ix)),
        Last::Control(id) => offers
            .iter()
            .position(|offer| offer.entity_id() == id)
            .map(MnemonicTarget::Control),
        Last::Shortcut(nth) => {
            (nth < shortcuts).then(|| MnemonicTarget::Control(offers.len().saturating_add(nth)))
        }
    });
    let mut action = mnemonic_in_window(&controls, &titles, key, last);
    // A turn kept from sharers no longer here (another bar's, a control
    // gone) is no turn among these: core leaves that tie unmeasured, and
    // the letter starts its turns again, as at its first press.
    if action.is_none()
        && last.is_some()
        && let Some(letter) = letter
    {
        cx.default_global::<Mnemonics>().last.remove(&letter);
        action = mnemonic_in_window(&controls, &titles, key, None);
    }
    let remember = |went: Last, cx: &mut App| {
        if let Some(letter) = letter {
            cx.default_global::<Mnemonics>().last.insert(letter, went);
        }
    };
    let went = match action {
        // Activated, the key goes on to the binding, which runs it (K688,
        // K690); told it is ambiguous, the binding does not run (K691).
        Some(MnemonicAction::Control(ix, effect)) if let Some(nth) = shortcut(ix) => {
            remember(Last::Shortcut(nth), cx);
            return effect == MnemonicEffect::ActivateAmbiguously;
        }
        Some(MnemonicAction::OpenTitle(ix)) => match bar {
            Some(bar) => {
                bar.update(cx, |bar, cx| bar.open(ix, true, window, cx));
                Last::Title(ix)
            }
            None => return false,
        },
        Some(MnemonicAction::LightTitle(ix)) => match bar {
            Some(bar) => {
                bar.update(cx, |bar, cx| bar.light(ix, window, cx));
                Last::Title(ix)
            }
            None => return false,
        },
        // A disabled title takes the press, no menu opens and nothing
        // shows (K609, K680, K681).
        Some(MnemonicAction::DisabledTitle(ix)) if bar.is_some() => Last::Title(ix),
        Some(MnemonicAction::Control(ix, effect)) => match offers.get(ix) {
            Some(offer) => {
                let (act, id) = (offer.read(cx).act.clone(), offer.entity_id());
                act(effect, window, cx);
                Last::Control(id)
            }
            None => return false,
        },
        Some(MnemonicAction::Nothing) => return true,
        _ => return false,
    };
    remember(went, cx);
    true
}

#[cfg(all(
    test,
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
mod tests {
    use gpui::{FontId, GlyphId, LineLayout, ShapedGlyph, ShapedGlyphs, ShapedRun};

    use super::*;

    /// A line of glyphs standing at `xs` in paint order, each shaped from
    /// the character starting at the byte of its pair, in fonts by run.
    fn laid(runs: &[(u32, &[(f32, usize)])], width: f32) -> LineLayout {
        LineLayout {
            font_size: px(12.),
            width: px(width),
            ascent: px(10.),
            descent: px(3.),
            runs: runs
                .iter()
                .map(|(font, glyphs)| ShapedRun {
                    font_id: FontId(*font as usize),
                    glyphs: ShapedGlyphs::from_vec(
                        glyphs
                            .iter()
                            .map(|&(x, index)| ShapedGlyph {
                                id: GlyphId(1),
                                position: point(px(x), px(0.)),
                                index,
                                is_emoji: false,
                            })
                            .collect(),
                    ),
                })
                .collect(),
            len: 6,
        }
    }

    /// K639: the piece's edges are its glyphs' left and right as laid, in
    /// either direction. A right-to-left text of three two-byte characters
    /// is painted from its last: the middle one's glyph runs from 10 to the
    /// next glyph at 20, the first one's from 20 to the line's end, 30; a
    /// left-to-right one's from its pen to the next pen.
    #[test]
    fn the_piece_is_its_glyphs_visual_edges() {
        let rtl = laid(&[(1, &[(0., 4), (10., 2), (20., 0)])], 30.);
        assert_eq!(marked(&rtl, &(2..4)), Some((10.0..20.0, FontId(1))));
        assert_eq!(marked(&rtl, &(0..2)), Some((20.0..30.0, FontId(1))));
        let ltr = laid(&[(1, &[(0., 0), (7.5, 1), (15.25, 2)])], 22.);
        assert_eq!(marked(&ltr, &(1..2)), Some((7.5..15.25, FontId(1))));
        assert_eq!(marked(&ltr, &(5..6)), None, "no glyph of the mark");
        let split = laid(&[(1, &[(0., 0)]), (2, &[(6., 0)])], 12.);
        assert_eq!(marked(&split, &(0..1)), None, "the mark in two fonts");
        let fallback = laid(&[(1, &[(0., 0)]), (2, &[(6., 1)])], 12.);
        assert_eq!(
            marked(&fallback, &(1..2)),
            Some((6.0..12.0, FontId(2))),
            "K640: the font of the marked glyph's run"
        );
    }
}
