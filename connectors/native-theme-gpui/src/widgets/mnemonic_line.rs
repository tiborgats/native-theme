//! When the line under a label's mark shows (`typography.mnemonic_underline`,
//! `typography.mnemonic_delay_ms`), and that line as gpui underlines text,
//! for a theme that states when it shows and not where it lies
//! (`typography.mnemonic_line`).

use std::cell::Cell;
use std::ops::Range;
use std::time::Duration;

use gpui::{
    AnyElement, AnyWindowHandle, App, Bounds, ElementId, Global, InteractiveElement, IntoElement,
    ModifiersChangedEvent, Pixels, StyledText, Task, TextLayout, UnderlineStyle, Window, point, px,
};
use native_theme::fonts::{mnemonic_line_shown, qt_mnemonic_underlines, qt_strip_mnemonics};
use native_theme::{MnemonicLinePlacement, MnemonicUnderline};

use super::ThemeSource;

/// What the installed theme states of the line under a label's mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LineMode {
    /// When it shows (`typography.mnemonic_underline`).
    pub(super) mode: MnemonicUnderline,
    /// Where it lies (`typography.mnemonic_line`); gpui's own place for an
    /// underline where unstated.
    pub(super) placed: Option<MnemonicLinePlacement>,
}

impl LineMode {
    /// The installed theme's; `None` without a theme, or where it states no
    /// mnemonic mode.
    pub(super) fn installed(cx: &App) -> Option<Self> {
        ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
            Some(Self {
                mode: r.typography.mnemonic_underline?,
                placed: r.typography.mnemonic_line,
            })
        })
    }
}

/// Alt held since it went down in the window that saw it, where the theme
/// waits before the lines show (`typography.mnemonic_delay_ms`); `None`
/// while it is up.
#[derive(Default)]
struct AltDown(Option<Held>);

impl Global for AltDown {}

struct Held {
    window: AnyWindowHandle,
    /// Whether the wait is over.
    over: bool,
    /// The wait, ended with the hold.
    _wait: Task<()>,
}

/// `root`, the element round everything a window shows, drawing the window
/// anew as Alt goes down and up, so the lines under its labels' marks come
/// and go with it where the theme shows them while Alt is held
/// (`typography.mnemonic_underline` `WhileAltHeld`), after
/// `typography.mnemonic_delay_ms` where stated.
///
/// gpui tells a modifier pressed or released to the elements round the
/// focused one alone (`Window::on_modifiers_changed`), which a label is not,
/// so the application gives the element that stands round them all; in a
/// window where nothing has the focus gpui tells none. Without it a line
/// comes and goes with the next frame drawn for another reason. Under a
/// theme of another mode, or none, it does nothing.
pub fn mnemonic_line_root<E: InteractiveElement>(root: E, window: &Window) -> E {
    let held = Cell::new(window.modifiers().alt);
    root.on_modifiers_changed(move |event: &ModifiersChangedEvent, window, cx| {
        let alt = event.modifiers.alt;
        let changed = held.replace(alt) != alt;
        let shown_by_alt = LineMode::installed(cx)
            .is_some_and(|line| line.mode == MnemonicUnderline::WhileAltHeld);
        if !changed || !shown_by_alt {
            return;
        }
        if alt {
            waited(window, cx);
        } else {
            let_go(window, cx);
        }
        window.refresh();
    })
}

/// Whether Alt is held for a line being painted: down for
/// `typography.mnemonic_delay_ms` where the theme states it, else at once.
/// The wait's end asks for a new frame. An Alt whose press
/// [`mnemonic_line_root`] did not hear counts from the first frame that
/// draws a label with a mark.
pub(super) fn alt_held(window: &mut Window, cx: &mut App) -> bool {
    if window.modifiers().alt {
        waited(window, cx)
    } else {
        let_go(window, cx);
        false
    }
}

/// Whether Alt, held in `window`, has been down as long as the theme waits:
/// the wait is started where none runs for this hold.
fn waited(window: &mut Window, cx: &mut App) -> bool {
    let delay = ThemeSource::of(cx)
        .and_then(|ThemeSource::Next(r)| r.typography.mnemonic_delay_ms)
        .filter(|delay| *delay > 0);
    let Some(delay) = delay else {
        return true;
    };
    let handle = window.window_handle();
    if let Some(held) = hold_of(handle, cx) {
        return held.over;
    }
    let wait = window.spawn(cx, async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(delay.into()))
            .await;
        // An error is a window gone, and the wait with it.
        let _ = cx.update(|window, cx| {
            if let Some(held) = &mut cx.default_global::<AltDown>().0 {
                held.over = true;
            }
            window.refresh();
        });
    });
    cx.default_global::<AltDown>().0 = Some(Held {
        window: handle,
        over: false,
        _wait: wait,
    });
    false
}

/// Alt is up in `window`: its hold, if any, is over.
fn let_go(window: &Window, cx: &mut App) {
    if hold_of(window.window_handle(), cx).is_some() {
        cx.default_global::<AltDown>().0 = None;
    }
}

/// The hold of Alt `window` saw, where the theme waits.
fn hold_of(window: AnyWindowHandle, cx: &App) -> Option<&Held> {
    let held = cx.try_global::<AltDown>()?.0.as_ref();
    held.filter(|held| held.window == window)
}

/// `label`'s shown text with gpui's own underline under the character it
/// marks, to stand where the shown text would: `None` in [`over`]'s cases
/// of the text alone.
pub(super) fn under(label: &str, cx: &App) -> Option<AnyElement> {
    let (shown, mark, mode) = marked_in(label, LineMode::installed(cx))?;
    let text = StyledText::new(shown);
    Some(
        OwnLine {
            shaped: text.layout().clone(),
            text: text.into_any_element(),
            centred: false,
            mark,
            mode,
        }
        .into_any_element(),
    )
}

/// `text`, the element that lays the shown text of `label` in `shaped` and
/// centres it in its own box where `centred`, with gpui's own underline
/// under the character `label` marks while the line shows; `text` alone
/// where the theme states no mode that shows a line or places the line
/// itself, and where `label` marks no character or several, or holds more
/// than one line.
pub(super) fn over(
    label: &str,
    (text, shaped, centred): (AnyElement, TextLayout, bool),
    mode: Option<LineMode>,
) -> AnyElement {
    match marked_in(label, mode) {
        Some((_, mark, mode)) => OwnLine {
            text,
            shaped,
            centred,
            mark,
            mode,
        }
        .into_any_element(),
        None => text,
    }
}

/// `label` as shown, its one marked character's bytes there and when its
/// line shows; `None` in [`over`]'s cases of the text alone.
fn marked_in(
    label: &str,
    mode: Option<LineMode>,
) -> Option<(String, Range<usize>, MnemonicUnderline)> {
    let LineMode { mode, placed } = mode?;
    if placed.is_some() || !mnemonic_line_shown(Some(mode), true) {
        return None;
    }
    let [mark] = <[Range<usize>; 1]>::try_from(qt_mnemonic_underlines(label)).ok()?;
    let shown = qt_strip_mnemonics(label).into_owned();
    (!shown.contains('\n')).then_some((shown, mark, mode))
}

/// A label's text with gpui's own underline under its marked character.
struct OwnLine {
    /// The element that lays the label's text in `shaped` and paints it.
    text: AnyElement,
    shaped: TextLayout,
    /// Whether `text` centres the line in its box itself.
    centred: bool,
    /// The marked character's bytes in the shown text.
    mark: Range<usize>,
    mode: MnemonicUnderline,
}

impl OwnLine {
    /// Paints the line where gpui paints a text run's underline
    /// (`gpui::underline_y_offset`), as thick as `gpui::Styled::underline`
    /// makes one, in the text's colour. Nothing where the marked character
    /// is drawn in more than one font.
    fn paint_line(&self, window: &mut Window) {
        let Some(line) = self.shaped.line_layouts().first().cloned() else {
            return;
        };
        let laid = &line.unwrapped_layout;
        let Some((piece, _)) = marked(laid, &self.mark) else {
            return;
        };
        let (left, top) = line_origin(&self.shaped, self.centred, laid, window);
        let below = gpui::underline_y_offset(self.shaped.line_height(), laid.ascent, laid.descent);
        let style = UnderlineStyle {
            thickness: px(1.0),
            color: Some(window.text_style().color),
            wavy: false,
        };
        let at = point(px(left + piece.start), px(top + f32::from(below)));
        window.paint_underline(at, px(piece.end - piece.start), &style);
    }
}

impl gpui::Element for OwnLine {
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
        let held = alt_held(window, cx);
        self.text.paint(window, cx);
        if mnemonic_line_shown(Some(self.mode), held) {
            self.paint_line(window);
        }
    }
}

/// The left edge and the top of the line box gpui paints the laid text
/// `laid` of `shaped` in: the place its text element was prepainted at, the
/// line moved along it as gpui aligns it in that box (text_system/line.rs,
/// `aligned_origin_x`, in its order of operations), by the text's own
/// centring where `centred`, else by the style's alignment.
pub(super) fn line_origin(
    shaped: &TextLayout,
    centred: bool,
    laid: &gpui::LineLayout,
    window: &Window,
) -> (f32, f32) {
    let at = shaped.bounds();
    let align = if centred {
        gpui::TextAlign::Center
    } else {
        window.text_style().text_align
    };
    let [left, top, room, width] = [at.left(), at.top(), at.size.width, laid.width].map(f32::from);
    let left = match align {
        gpui::TextAlign::Left => left,
        gpui::TextAlign::Center => (left + left + room - width) / 2.0,
        gpui::TextAlign::Right => left + room - width,
    };
    (left, top)
}

/// The left and right edges, from the line's start, of the glyphs gpui
/// shaped the characters `mark` of `laid`'s text into, whichever way they
/// run: a glyph from where it stands to where the next glyph to its right
/// does, or the line's end; and the font they are drawn in. `None` where the
/// line holds none of them, or they are drawn in more than one font.
pub(super) fn marked(
    laid: &gpui::LineLayout,
    mark: &Range<usize>,
) -> Option<(Range<f32>, gpui::FontId)> {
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
