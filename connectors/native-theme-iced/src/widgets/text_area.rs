//! [`TextArea`]: iced's multi-line `TextEditor`, its text coloured by a
//! highlighter of ours and its caret by our clock.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::text::{self, highlighter};
use iced_core::time::{Duration, Instant};
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, InputMethod, Length, Padding, Pixels, Point, Rectangle,
    Shell, Size, Theme, Widget, alignment, keyboard, mouse, window,
};
use iced_widget::text_editor::{self, Content, Position, Status, TextEditor};
use iced_widget::text_input;
use native_theme::{CaretDirectionMark, CaretTyping, InputInteraction, ResolvedTheme, WidgetState};

use super::blink::{Typed, places_the_caret};
use super::caret_flag::{
    LineFlag, WrapMove, caret_line, draw_flag, filled_bytes, first_highlighted, highlight_start,
    line_caret_flag, qt_wrap_press, visual_lines,
};
use super::text_field::keys::escape_goes_on;
use super::text_field::{
    BoxLine, FieldFades, TextLook, area_lines, field_rings, field_state, field_status, frame_look,
    state_mut, state_of, text_look,
};
use crate::fade::PartFade;
use crate::focus_ring::{FocusRing, RingLook};
use crate::opacity::ink;
use crate::paint::paint_part;
use crate::toolkit::styles::{InputSource, text_editor_from};
use crate::{Mapped, RingHomes};

mod keys;

/// iced's own text editor padding, 5 on every side (iced_widget 0.14.2
/// `src/text_editor.rs`, `TextEditor::new`).
const ICED_EDITOR_PADDING: f32 = 5.0;

/// A style function of iced's text editor.
type AreaStyle = Rc<dyn Fn(&Theme, Status) -> text_editor::Style>;

/// A moment in iced's own blink at which it hides its caret: 750 ms after
/// the clock's start, the middle of the hidden half of its 500 ms on, 500
/// ms off (iced_widget 0.14.2 `src/text_editor.rs`, `Focus`,
/// `is_cursor_visible`).
const ICED_HIDDEN: Duration = Duration::from_millis(750);

/// `stem`, a caret's bar, on whole device pixels across at the scale
/// [`crate::window_scale`] states (1 where it states none): its left edge
/// down to one, its width the nearest count of them, one at least (K804: 1
/// device pixel at 1, 2 at 2). iced reports the caret at a fraction of a
/// pixel, which would spread it over two columns.
pub(super) fn on_device_columns(stem: Rectangle) -> Rectangle {
    let scale = crate::scale::current();
    Rectangle {
        x: (stem.x * scale).floor() / scale,
        width: (stem.width * scale).round().max(1.0) / scale,
        ..stem
    }
}

/// The status iced's area is drawn in at `state`.
fn editor_status(state: WidgetState) -> Status {
    match field_status(state) {
        text_input::Status::Active => Status::Active,
        text_input::Status::Hovered => Status::Hovered,
        text_input::Status::Focused { is_hovered } => Status::Focused { is_hovered },
        text_input::Status::Disabled => Status::Disabled,
    }
}

/// What a run of the area's text is painted in: the area's text colour,
/// the style's value as [`crate::styles::text_editor`] gives it for the
/// theme the area is drawn under (`disabled` the area's), or the selected
/// text's colour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ink {
    Text {
        source: Rc<InputSource>,
        disabled: bool,
    },
    Selected(Color),
}

/// The colour of `ink` under `theme`, as the run's format.
fn ink_format<Font>(ink: &Ink, theme: &Theme) -> highlighter::Format<Font> {
    let color = match ink {
        Ink::Text { source, disabled } => {
            let status = if *disabled {
                Status::Disabled
            } else {
                Status::Active
            };
            text_editor_from(source)(theme, status).value
        }
        Ink::Selected(color) => *color,
    };
    highlighter::Format {
        color: Some(color),
        font: None,
    }
}

/// No format: iced's plain text's.
fn plain_format<Font>(_: &(), _: &Theme) -> highlighter::Format<Font> {
    highlighter::Format::default()
}

/// What [`Paint`] colours by: the text's ink, the selected text's colour,
/// and the selected range, from its start to its end, while the area holds
/// the focus (none while it does not, as iced then paints no selection);
/// on the range's first and last lines and on the lines between that run
/// both ways, where laid, the selected bytes iced fills ([`filled_bytes`]),
/// as iced draws no fill under the others (a part of a right-to-left run
/// that ends its visual line, a visual line of a run against its
/// paragraph's direction alone), where the selected colour would stand on
/// nothing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Settings {
    text: Ink,
    selected: Color,
    range: Option<(Position, Position)>,
    filled: Vec<(usize, Vec<Range<usize>>)>,
}

impl Settings {
    /// The bytes of line `index` painted in the selected colour, in order,
    /// `usize::MAX` standing for the line's end: on the lines
    /// [`Self::filled`] holds those iced fills, else the selected bytes.
    fn selected_bytes(&self, index: usize) -> Vec<Range<usize>> {
        let Some((start, end)) = self.range else {
            return Vec::new();
        };
        if index < start.line || index > end.line {
            return Vec::new();
        }
        if let Some((_, filled)) = self.filled.iter().find(|(line, _)| *line == index) {
            return filled.clone();
        }
        let from = if index == start.line { start.column } else { 0 };
        let to = if index == end.line {
            end.column
        } else {
            usize::MAX
        };
        std::iter::once(from..to.max(from)).collect()
    }

    /// The first line `self` colours otherwise than `other`; `usize::MAX`
    /// where none does. The colouring of a range is the same on every line
    /// before its first, on every line between its first and last but those
    /// with bytes iced fills of their own ([`Self::filled`]), and on every
    /// line after its last, so the first line that differs is a first line,
    /// the line after it, a last line or the line after that, of either
    /// range, or a line with filled bytes of its own in either.
    fn first_change(&self, other: &Self) -> usize {
        if self.text != other.text || self.selected != other.selected {
            return 0;
        }
        let mut lines: Vec<usize> = [self.range, other.range]
            .into_iter()
            .flatten()
            .flat_map(|(start, end)| {
                [
                    start.line,
                    start.line.saturating_add(1),
                    end.line,
                    end.line.saturating_add(1),
                ]
            })
            .chain((self.filled.iter().chain(&other.filled)).map(|(line, _)| *line))
            .collect();
        lines.sort_unstable();
        (lines.into_iter())
            .find(|&line| self.selected_bytes(line) != other.selected_bytes(line))
            .unwrap_or(usize::MAX)
    }
}

/// The highlighter that colours every byte of the area's text: the text's
/// ink, and the selected range in the selected colour. The positions'
/// columns are bytes, as the editor's are (iced_graphics 0.14.0
/// `src/text/editor.rs`, `cursor`: cosmic-text's `Cursor::index`), and so
/// are the ranges a highlighter yields.
pub(crate) struct Paint {
    settings: Settings,
    line: usize,
}

impl text::Highlighter for Paint {
    type Settings = Settings;
    type Highlight = Ink;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Ink)>;

    fn new(settings: &Settings) -> Self {
        Self {
            settings: settings.clone(),
            line: 0,
        }
    }

    /// Lays the text again from the first line whose colouring changed
    /// ([`Settings::first_change`]), not from the first line: a drag in a
    /// long text changes the selection at every frame (review 61 S4).
    fn update(&mut self, settings: &Settings) {
        let first = self.settings.first_change(settings);
        self.settings = settings.clone();
        self.line = self.line.min(first);
    }

    fn change_line(&mut self, line: usize) {
        self.line = self.line.min(line);
    }

    fn highlight_line(&mut self, text: &str) -> Self::Iterator<'_> {
        let index = self.line;
        self.line = self.line.saturating_add(1);
        let len = text.len();
        let ink = &self.settings.text;
        let mut runs = Vec::new();
        let mut at = 0;
        for selected in self.settings.selected_bytes(index) {
            let (from, to) = (selected.start.min(len), selected.end.min(len));
            if from > at {
                runs.push((at..from, ink.clone()));
                at = from;
            }
            if to > at {
                runs.push((at..to, Ink::Selected(self.settings.selected)));
                at = to;
            }
        }
        if at < len {
            runs.push((at..len, ink.clone()));
        }
        runs.into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

/// Whether the paragraph `text` holds characters of both directions, as
/// the Unicode bidirectional algorithm resolves their levels
/// (`unicode_bidi`, as [`crate::widgets::caret_flag`] reads a line's).
fn runs_both_ways(text: &str) -> bool {
    let info = unicode_bidi::BidiInfo::new(text, None);
    let rtl = |level: &unicode_bidi::Level| level.is_rtl();
    info.levels.iter().any(rtl) && !info.levels.iter().all(rtl)
}

/// The selected range of `content`, from its start to its end, in bytes of
/// its lines, as cosmic-text 0.15 bounds it (`src/edit/mod.rs`,
/// `Edit::selection_bounds`): a plain selection from its anchor to the
/// caret; a word selection (iced's `Action::SelectWord`) widened at its
/// start to the last word start before it and at its end to the first word
/// end after it, by `unicode_word_indices`; a line selection (iced's
/// `Action::SelectLine`) the whole lines from the anchor's to the caret's.
/// iced reports the anchor but not the kind (iced_graphics 0.14.0
/// `src/text/editor.rs`, `cursor`), so the kind is the one whose text is
/// the selected text (`Content::selection`); the three ranges nest, so
/// equal texts are the same range.
fn selection_of<R: text::Renderer>(content: &Content<R>) -> Option<(Position, Position)> {
    use unicode_segmentation::UnicodeSegmentation;
    let cursor = content.cursor();
    let anchor = cursor.selection?;
    let caret = cursor.position;
    let key = |p: Position| (p.line, p.column);
    let (start, end) = if key(anchor) < key(caret) {
        (anchor, caret)
    } else {
        (caret, anchor)
    };
    let selected = content.selection()?;
    let first = content.line(start.line)?.text.into_owned();
    let last = content.line(end.line)?.text.into_owned();
    let word = (
        Position {
            line: start.line,
            column: first
                .unicode_word_indices()
                .rev()
                .map(|(at, _)| at)
                .find(|&at| at < start.column)
                .unwrap_or_default(),
        },
        Position {
            line: end.line,
            column: last
                .unicode_word_indices()
                .map(|(at, word)| at.saturating_add(word.len()))
                .find(|&at| at > end.column)
                .unwrap_or(last.len()),
        },
    );
    let line = (
        Position {
            line: start.line,
            column: 0,
        },
        Position {
            line: end.line,
            column: last.len(),
        },
    );
    [(start, end), word, line]
        .into_iter()
        .find(|&(from, to)| text_between(content, from, to).as_deref() == Some(selected.as_str()))
}

/// The text of `content` from `from` to `to`, its lines joined by `\n`, as
/// cosmic-text 0.15 copies a selection (`src/edit/editor.rs`,
/// `copy_selection`); `None` where a position is outside its line or not
/// at a character's start.
fn text_between<R: text::Renderer>(
    content: &Content<R>,
    from: Position,
    to: Position,
) -> Option<String> {
    if from.line == to.line {
        return content
            .line(from.line)?
            .text
            .get(from.column..to.column)
            .map(str::to_owned);
    }
    let mut text = content.line(from.line)?.text.get(from.column..)?.to_owned();
    for index in from.line.saturating_add(1)..to.line {
        text.push('\n');
        text.push_str(&content.line(index)?.text);
    }
    text.push('\n');
    text.push_str(content.line(to.line)?.text.get(..to.column)?);
    Some(text)
}

/// The area's own state: the window's focus, the caret's clock, and where
/// iced reported the caret.
struct State {
    /// Whether the window holds the OS's focus, from
    /// `window::Event::Focused` and `Unfocused`, and held anew each time
    /// the area gains the focus, as iced's area takes it.
    window: bool,
    /// Whether the area held the focus when last seen.
    focused: bool,
    /// The focus and the window's focus the highlighter was last given.
    laid: (bool, bool),
    /// The last change of text, cursor or focus, where the blink starts.
    changed: Instant,
    /// What typing did to the caret since (`text_area.caret_typing`).
    typed: Typed,
    /// The frame's time, from the last `window::Event::RedrawRequested`.
    now: Instant,
    /// The caret iced reported to the input method at the last redraw
    /// request (`Shell::input_method`).
    caret_at: Option<Rectangle>,
    /// The caret's flag as the last redraw request laid it.
    flag: Option<Flagged>,
    /// The area's state at the last redraw request, as iced keeps its own
    /// status, and its line's fades.
    shown: Option<WidgetState>,
    fades: PartFade,
    /// The last left press in the area, as iced's editor counts its clicks.
    last_click: Option<mouse::Click>,
    /// End's press still to come, at the next redraw request
    /// ([`EndPending`]).
    end_pending: Option<EndPending>,
    /// The area sent a scroll or another action since the last redraw
    /// request, which the application performs only after the events of
    /// the same batch (iced_winit 0.14.1 `src/lib.rs`, `run_instance`,
    /// `AboutToWait`): the caret that request reported, and the cursor and
    /// the selection the area holds, may no longer stand where they will
    /// (review 63 S2).
    moved: bool,
    /// The bytes iced fills on the lines last laid for them.
    filled: FilledLines,
}

/// The selected bytes iced fills on each line [`TextArea::filled`] laid,
/// kept while the text's size, line height and width are those it was
/// laid at (`laid`, their debug form), the font the renderer's default,
/// so that a layout that changes
/// none of a line's text, its selected bytes and those lays it no more
/// (review 63 minor 3): by the line's number, its text and the selected
/// bytes' start and end.
#[derive(Debug, Default)]
struct FilledLines {
    laid: String,
    lines: HashMap<(usize, String, usize, usize), Vec<Range<usize>>>,
}

/// What End does ([`TextArea::end_plan`], [`TextArea::caret_end`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum EndPlan {
    /// iced's own End.
    Own,
    /// A press at this point of the text box after iced's End, the editor
    /// scrolled this many lines first ([`in_view`]).
    At(i32, Point),
    /// The selection collapsed to the cursor by this motion in place of
    /// iced's End, the press at the next redraw request.
    Collapse(text_editor::Motion),
    /// The editor scrolled this many lines in place of iced's End, the
    /// press at the next redraw request.
    Scroll(i32),
    /// iced's `Move(Right)` in place of its End, to the end of the
    /// paragraph a triple click chose ([`TextArea::line_end`]).
    Line,
    /// End after a scroll or another action the application has not
    /// performed yet ([`State::moved`]): a scroll of no line in place of
    /// iced's End, which moves nothing, and End taken at the next redraw
    /// request from the cursor, the selection and the caret as they stand
    /// there ([`EndPending::waited`]).
    Wait,
}

/// End's press still to come ([`TextArea::update`]): the cursor it goes
/// from and its line's text, both as they stood at the key; whether it
/// goes from a caret ([`TextArea::caret_press`]) or from a selection's
/// cursor ([`TextArea::selected_end_at`]); and whether the editor was
/// scrolled for it already.
#[derive(Clone, Debug, PartialEq)]
struct EndPending {
    position: Position,
    text: String,
    from_caret: bool,
    scrolled: bool,
    /// End itself still to be taken ([`EndPlan::Wait`]): from the cursor
    /// as it stands at the redraw request, the rest of these unused.
    waited: bool,
}

/// How iced's editor takes a press, in the actions it performs before it
/// lays its text again ([`TextArea::reach`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reach {
    /// At this point of the text box, the editor scrolled this many lines
    /// first.
    Now(i32, Point),
    /// Not before it is scrolled this many lines and has laid its text
    /// again: the press lies on a line wholly above the box, and the editor
    /// finds no line above the first it shows until it lays its text again
    /// (cosmic-text 0.15 `src/buffer.rs`, `LayoutRunIter`, which starts at
    /// `scroll.line`, and `shape_until_scroll`, which moves it back).
    Later(i32),
}

/// A press at `point` of a text box `height` high, its visual lines
/// `line_height` high, as iced's editor can take it: where the point lies
/// above or below the box, the lines the editor is scrolled first, down
/// for more than 0, and the point after that scroll, inside the box, where
/// the editor finds its visual line (cosmic-text 0.15 `src/buffer.rs`,
/// `hit`, which finds only lines inside the box); `None` where no scroll
/// puts it inside, the box less high than a line.
fn in_view(point: Point, height: f32, line_height: f32) -> Option<(i32, Point)> {
    let lines = if point.y < 0.0 {
        (point.y / line_height).floor()
    } else if point.y > height {
        ((point.y - height) / line_height).ceil()
    } else {
        0.0
    };
    let y = (point.y - lines * line_height).trunc();
    (0.0..=height)
        .contains(&y)
        .then_some((lines as i32, Point::new(point.x, y)))
}

/// The caret's flag ([`TextArea::flag`]) and what it was laid for: the
/// cursor's place, its line's text, the text box's width and iced's
/// caret's offset from its visual line's start. The theme's
/// `caret.direction_mark`, the font, and the text's size and line height
/// are not kept: a new area, built under another theme, font or size,
/// clears it ([`TextArea::diff`]).
#[derive(Clone, Debug, PartialEq)]
struct Flagged {
    position: Position,
    line: String,
    width: f32,
    iced_x: f32,
    flag: Option<LineFlag>,
}

impl State {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            window: true,
            focused: false,
            laid: (false, false),
            changed: now,
            typed: Typed::default(),
            now,
            caret_at: None,
            flag: None,
            shown: None,
            fades: PartFade::default(),
            last_click: None,
            end_pending: None,
            moved: false,
            filled: FilledLines::default(),
        }
    }

    /// What the highlighter depends on: the focus, and while the area holds
    /// it, the window's.
    fn key(&self) -> (bool, bool) {
        (self.focused, self.focused && self.window)
    }
}

/// Whether `binding` changes the text: a read-only area takes none.
fn edits<Message>(binding: &text_editor::Binding<Message>) -> bool {
    use text_editor::Binding;
    match binding {
        Binding::Cut
        | Binding::Paste
        | Binding::Insert(_)
        | Binding::Enter
        | Binding::Backspace
        | Binding::Delete => true,
        Binding::Sequence(bindings) => bindings.iter().any(edits),
        _ => false,
    }
}

/// How many lines of the text a walk from the caret's may lay, in
/// `text_box`, lines `height` high: those the box shows, and one.
fn walk_cap(text_box: Rectangle, height: f32) -> Option<usize> {
    let shown = (text_box.height / height).ceil();
    (shown.is_finite() && shown >= 0.0)
        .then_some(shown as usize)?
        .checked_add(1)
}

/// Whether iced's area in `tree`, the first child of ours, holds the focus.
fn focused(tree: &Tree) -> bool {
    tree.children
        .first()
        .and_then(state_of::<text_editor::State<Paint>>)
        .is_some_and(text_editor::State::is_focused)
}

/// iced's area `editor`, its tree `child`, given a redraw request with its
/// own caret hidden, in a shell of its own: its caret clock restarted (a
/// `window::Event::Focused` handed to it alone), then the request
/// `ICED_HIDDEN` later; what it asks of the input method, its caret where
/// it holds the focus.
#[allow(clippy::too_many_arguments)]
fn hidden_redraw<Message, Renderer: iced_core::Renderer>(
    editor: &mut dyn Widget<Message, Theme, Renderer>,
    child: &mut Tree,
    layout: Layout<'_>,
    cursor: mouse::Cursor,
    renderer: &Renderer,
    clipboard: &mut dyn Clipboard,
    viewport: &Rectangle,
) -> InputMethod {
    let mut dropped = Vec::new();
    let mut own = Shell::new(&mut dropped);
    editor.update(
        child,
        &Event::Window(window::Event::Focused),
        layout,
        cursor,
        renderer,
        clipboard,
        &mut own,
        viewport,
    );
    let restarted = Instant::now();
    let at = restarted.checked_add(ICED_HIDDEN).unwrap_or(restarted);
    let mut own = Shell::new(&mut dropped);
    editor.update(
        child,
        &Event::Window(window::Event::RedrawRequested(at)),
        layout,
        cursor,
        renderer,
        clipboard,
        &mut own,
        viewport,
    );
    own.input_method().clone()
}

/// An operation that gives every focusable it reaches the focus (`true`)
/// or takes it.
struct Focusing(bool);

impl Operation for Focusing {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn widget::operation::Focusable,
    ) {
        if self.0 {
            state.focus();
        } else {
            state.unfocus();
        }
    }
}

/// A multi-line text field in the theme's look: iced's `TextEditor`, which
/// keeps the editing, the pointer, the clipboard, the scrolling and the
/// input method, its text coloured by a highlighter of ours.
///
/// iced paints an area's text and caret in one colour, the selected text in
/// it too, and blinks the caret 500 ms on and off. This area colours its
/// text with a highlighter: the text in the area style's value colour
/// ([`crate::styles::text_editor`]) and, while it holds the focus, the
/// selected run in `colors.text_selection.foreground` over iced's
/// selection in `colors.text_selection.background` (iced paints a selection
/// only while the area holds the focus, so a run left white without it
/// would be white on white). The caret is painted in `colors.caret`,
/// `caret.width` wide (iced's 1 where unstated), blinking by
/// `caret.blink_on_ms` and `blink_off_ms` (iced's 500 ms each where
/// unstated) from the last change of text, cursor or focus, steady where
/// `blink_off_ms` is 0, and shown for good once `blink_timeout_ms` has
/// passed; it fades out over the last `caret.fade_ms` of the time it shows
/// and in over the last of the time it hides, where the theme states that
/// and both times. Where the theme states `text_area.caret_typing`, typing holds
/// the caret as it states (kde-breeze's `ShownAtPress`, K807: a key's
/// press shows it, the blink keeping its phase; `RestartsAtKey`, GTK's
/// text view, GN-86: every key starts the blink again, the next fade a whole
/// cycle less one fade after it, a press of the pointer leaving the phase
/// and putting the end off). [`Self::read_only`] keeps
/// the text from every edit, its caret not drawn where the theme states
/// `caret.shown_in_read_only` `false` (K803). Where the theme states
/// `caret.direction_mark` `QtFlag` (kde-breeze, K808), the caret in a line
/// holding a right-to-left character (both directions, K808, or Hebrew
/// alone, K1094) stands where the text before it ends, a flag at its
/// top, as [`super::TextField`]'s does: pointing against the paragraph's
/// direction only where the characters on both sides of the caret run
/// against it, else the paragraph's way, at the text's end the way of the
/// text before it (K1031); a line that wraps flagged as the same line
/// unwrapped, its caret on the visual line where the text before it ends
/// (K1031), the caret after the space a line wraps at on the next line
/// (K1093). There, too, End stays on the visual line the caret is drawn
/// on: on a visual line that wraps at one space it stops before the space
/// (K1093), on a wrapped paragraph's last visual line it goes to the
/// paragraph's end (K1147 to K1149); with a selection End goes as from a
/// caret at the cursor alone, on the visual line Qt shows the cursor on
/// (after a wrapped space, the next line's start), the anchor playing no
/// part, and drops the selection (K1158 to K1162): End collapses the
/// selection to the cursor, and the press that puts the caret at Qt's
/// place comes at the next redraw request, from the caret iced reports
/// there, before anything is drawn (iced_winit 0.14.1 hands a redraw
/// request to the interface again while it publishes messages, three times
/// at most, before it draws); where no place is found there, iced's own
/// End from the collapsed cursor. Where Qt's place lies below the box, or
/// above it on a line the box shows in part, the area sends an
/// `Action::Scroll` that brings it inside before the press, as iced's
/// editor finds a press inside the box alone; on a line wholly above the
/// box, which the editor finds only once it has laid its text again, the
/// scroll comes first (in place of iced's End, from a caret) and the press
/// at the next redraw request. A shell that draws a redraw request's
/// frame before it performs that request's messages shows the collapsed
/// cursor, or the scroll alone, for one frame. A line or a word a click chose, its anchor at its
/// cursor, or one Shift moved on, whose highlight starts before its anchor
/// and its cursor, keeps iced's own End (iced's triple click leaves the
/// cursor inside the paragraph, Qt's at its end). A single press past the
/// line's trailing end puts the caret before the space in a left-to-right
/// paragraph, after the space in a right-to-left one (K1095): the area
/// sends [`Self::on_action`] an `Action::Click` at a point that puts iced's
/// caret there, after iced's own End, and for a press in place of iced's
/// own `Action::Click` (in a right-to-left paragraph with an
/// `Action::Move` over the space after it), so that no frame shows iced's
/// place (the line under the press found from the caret iced reports
/// before it). The press is iced's own after a double or a triple click
/// and such a selection extended with Shift, where iced's highlight does
/// not start at the caret it reports, and where the caret is more lines
/// from the press than the box shows, and one. While the
/// window is in the background a selection is painted in
/// `colors.text_selection.unfocused_background` and `unfocused_foreground`
/// (the focused selection's, each, where the theme leaves them unstated, as
/// iced draws it), and no caret shows. The theme's focus ring is drawn round the area while it
/// holds the focus, so it needs no ring round it.
///
/// Where the theme states `text_area.interaction`, Escape is left to the
/// area's parent, as Qt's text edits leave it: the area keeps the focus, its
/// text, cursor and selection, and a [`super::Dialog`] round it closes at
/// the first press. Enter, Return and Shift+Return start a line; under
/// `QLineEdit` Ctrl+Enter is left to the parent too, a dialog that it
/// accepts. Under `QLineEdit` and `WinUiTextBox` Ctrl+Insert, Shift+Insert
/// and Shift+Delete copy, paste and cut; under `NsTextField` Home and End
/// move no caret and with Shift select to the text's start and end, and Up
/// on the first line goes to its start. Every other key is iced's.
///
/// An application's own highlighter and these colours exclude each other:
/// with its own, the area is iced's `TextEditor` in
/// [`crate::styles::text_editor`].
///
/// Requires the `widgets` feature (on by default).
pub struct TextArea<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    editor: Option<TextEditor<'a, Paint, Message, Theme, Renderer>>,
    content: &'a Content<Renderer>,
    source: Rc<InputSource>,
    /// [`crate::styles::text_editor`]'s, the frame's.
    style: AreaStyle,
    look: TextLook,
    enabled: bool,
    /// Whether the editor's style is asked for the disabled look: `!enabled`,
    /// told to the style function the editor was given before a message.
    shown_disabled: Rc<Cell<bool>>,
    padding: Padding,
    /// The selection's fill while the window is in the background; iced's
    /// style's own while it is not.
    selection: Rc<Cell<Option<Color>>>,
    /// The line's fades.
    fades: Box<FieldFades>,
    /// The area's frame, drawn under iced's editor, where iced's fill and
    /// border cannot hold it ([`area_lines`]).
    frame: Option<Box<[BoxLine; 5]>>,
    ring: Option<RingLook>,
    key_ring: Option<RingLook>,
    /// `text_area.caret_typing`; iced's own where `None`.
    typing: Option<CaretTyping>,
    /// Whether Up on the text's first line goes to its start, as AppKit's
    /// does ([`keys::bound`]), and whether the caret is on that line: set
    /// while the editor takes the key.
    up_to_start: bool,
    on_first_line: Rc<Cell<bool>>,
    /// [`Self::read_only`]'s, which the key bindings read.
    read_only: Rc<Cell<bool>>,
    /// Whether a read-only area shows its caret: not where the theme states
    /// `caret.shown_in_read_only` `false`.
    caret_in_read_only: bool,
    /// The text's font, size and line height as the editor is given them
    /// (the renderer's font and size where unset), by which a line of both
    /// directions is laid for its caret's flag.
    font: Option<Renderer::Font>,
    text_size: Option<Pixels>,
    line_height: text::LineHeight,
    /// [`Self::on_action`]'s, by which the area sends the press that puts
    /// the caret where Qt does at a wrapped line's end ([`qt_wrap_press`]).
    on_action: Option<Rc<dyn Fn(text_editor::Action) -> Message + 'a>>,
    /// The point a single press hands iced's editor in place of its own,
    /// where Qt puts the caret at a wrapped line's end ([`qt_wrap_press`]):
    /// set while the editor takes the press, its `Action::Click` changed
    /// before the application performs it.
    press_to: Rc<Cell<Option<Point>>>,
    /// The action iced's End is changed to, where End collapses a
    /// selection first ([`EndPlan::Collapse`]) or scrolls the editor first
    /// ([`EndPlan::Scroll`]): set while the editor takes the key.
    end_to: Rc<Cell<Option<text_editor::Action>>>,
}

impl<'a, Message, Renderer> TextArea<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    /// An area editing `content`, in the theme `r`'s text area
    /// ([`crate::styles::text_editor`]), text, caret, selection and focus
    /// ring (`text_area.field`'s own where the theme states one, else
    /// `focus_ring`). Disabled until [`Self::on_action`].
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the area, its caret
    /// width or its focus ring in a form iced cannot draw.
    pub fn new(r: &ResolvedTheme, content: &'a Content<Renderer>) -> Mapped<Self> {
        let source = Rc::new(crate::styles::text_area_source(r)?);
        let look = text_look(r)?;
        let (ring, key_ring) =
            field_rings(r, |state| r.text_area.field(state), RingHomes::TEXT_AREA)?;
        let selection = Rc::new(Cell::new(None));
        let fades = Box::new(FieldFades::text_area(r));
        let faded = fades.faded();
        let style: AreaStyle = Rc::new(crate::styles::text_editor(r)?);
        let frame_style = Rc::clone(&style);
        let shown_disabled = Rc::new(Cell::new(true));
        let disabled = Rc::clone(&shown_disabled);
        let fill = Rc::clone(&selection);
        // The value colours iced's caret alone, since every byte of the
        // text has the highlighter's colour, and iced's caret is kept hidden
        // ([`Self::update`]); it is opaque, as iced_tiny_skia fades each
        // glyph by the value's alpha (iced_tiny_skia 0.14.1 `src/text.rs`,
        // `draw`).
        let value = Color {
            a: Color::BLACK.a,
            ..look.caret
        };
        // iced's area gives up the focus at Escape; Qt's text edits leave
        // the key to their parent, a dialog that it closes, and keep the
        // focus, the text, the cursor and the selection (K264, measured on
        // Breeze 6.8.4, Qt 6.12.1). No binding takes the key, so iced
        // passes it on. iced's area also starts a line at Ctrl+Enter; Qt's
        // passes Ctrl+keypad Enter on, and a dialog takes Ctrl+Return before
        // it, to press its default button (K585). The first where the theme
        // states a `text_area.interaction` ([`escape_goes_on`]), the second
        // where that is `QLineEdit`; else iced's own bindings, and those of
        // the other platforms ([`keys::bound`]).
        let rule = r.text_area.interaction;
        let qt = rule == Some(InputInteraction::QLineEdit);
        let read_only = Rc::new(Cell::new(false));
        let reads = Rc::clone(&read_only);
        let on_first_line = Rc::new(Cell::new(false));
        let first = Rc::clone(&on_first_line);
        let editor = TextEditor::new(content)
            .key_binding(move |press| {
                let ctrl = press.modifiers.control();
                if let Some(binding) = keys::bound(rule, &press, first.get()) {
                    return (!(reads.get() && edits(&binding))).then_some(binding);
                }
                text_editor::Binding::from_key_press(press).filter(|binding| {
                    !(reads.get() && edits(binding))
                        && match binding {
                            text_editor::Binding::Unfocus => !escape_goes_on(rule),
                            text_editor::Binding::Enter => !qt || !ctrl,
                            _ => true,
                        }
                })
            })
            .style(move |theme, status| {
                // iced's editor with no message tells its style no
                // `Status::Disabled` (iced_widget 0.14.2
                // `src/text_editor.rs`, `update`, which returns before it
                // takes the status).
                let status = if disabled.get() {
                    Status::Disabled
                } else {
                    status
                };
                let own = style(theme, status);
                let (background, border) = faded((own.background, own.border));
                text_editor::Style {
                    background,
                    border,
                    value,
                    placeholder: ink(own.placeholder),
                    selection: ink(fill.get().unwrap_or(own.selection)),
                }
            })
            .highlight_with::<Paint>(
                Settings {
                    text: Ink::Text {
                        source: Rc::clone(&source),
                        disabled: true,
                    },
                    selected: look.selected,
                    range: None,
                    filled: Vec::new(),
                },
                ink_format::<Renderer::Font>,
            );
        Ok(Self {
            editor: Some(editor),
            content,
            source,
            style: frame_style,
            look,
            enabled: false,
            shown_disabled,
            padding: Padding::new(ICED_EDITOR_PADDING),
            selection,
            fades,
            frame: area_lines(r)?.map(Box::new),
            ring,
            key_ring,
            typing: r.text_area.caret_typing,
            up_to_start: rule == Some(InputInteraction::NsTextField),
            on_first_line,
            read_only,
            caret_in_read_only: r.caret.shown_in_read_only != Some(false),
            font: None,
            text_size: None,
            line_height: text::LineHeight::default(),
            on_action: None,
            press_to: Rc::new(Cell::new(None)),
            end_to: Rc::new(Cell::new(None)),
        })
    }

    /// `self` read-only: the area takes the focus, moves the cursor,
    /// selects, copies and scrolls, and no key, paste, cut or input method
    /// edits its text, whatever [`Self::on_action`] does with the actions.
    /// Its caret shows as an editable area's, except where the theme states
    /// `caret.shown_in_read_only` `false` (kde-breeze's: a focused read-only
    /// `QTextEdit` draws none, kde-more.md K803); where it is unstated, as
    /// iced's area draws its caret whatever its application lets it edit.
    #[must_use]
    pub fn read_only(self) -> Self {
        self.read_only.set(true);
        self
    }

    /// Whether the area draws its caret where it is focused: not where it is
    /// read-only and the theme states a read-only field shows none.
    fn draws_caret(&self) -> bool {
        self.enabled && (self.caret_in_read_only || !self.read_only.get())
    }

    /// Where the caret's flag stands, from the start of `text_box`, the
    /// area's text box, and of the visual line iced stands its caret on at
    /// `iced_x`, whether it points left and how far below that line its
    /// own lies ([`line_caret_flag`]): the caret's line laid in the
    /// editor's font, size, line height and width, shaped and wrapped as
    /// iced lays the editor's text; `laid` where it was laid for the same
    /// place, line, width and iced's caret.
    fn flag(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        iced_x: f32,
        laid: Option<&Flagged>,
    ) -> Flagged {
        let position = self.content.cursor().position;
        let line = (self.content.line(position.line))
            .map_or_else(String::new, |line| line.text.into_owned());
        let mark = self.look.direction_mark;
        let size = self.text_size.unwrap_or_else(|| renderer.default_size());
        if let Some(laid) = laid
            && laid.position == position
            && laid.width == text_box.width
            && laid.iced_x == iced_x
            && laid.line == line
        {
            return laid.clone();
        }
        let flag = line_caret_flag(
            mark,
            &line,
            position.column,
            (iced_x, text_box.width),
            || {
                <Renderer::Paragraph as text::Paragraph>::with_text(text::Text {
                    content: line.as_str(),
                    bounds: Size::new(text_box.width, f32::INFINITY),
                    size,
                    line_height: self.line_height,
                    font: self.font.unwrap_or_else(|| renderer.default_font()),
                    align_x: text::Alignment::Default,
                    align_y: alignment::Vertical::Top,
                    shaping: text::Shaping::Advanced,
                    wrapping: text::Wrapping::default(),
                })
            },
        );
        Flagged {
            position,
            line,
            width: text_box.width,
            iced_x,
            flag,
        }
    }

    /// The point of `text_box` a press at which puts iced's caret where Qt
    /// puts the caret End takes to the end of a visual line that wraps at
    /// one space ([`qt_wrap_press`]), the cursor's line laid as
    /// [`Self::flag`] lays it; iced's caret `caret`, the caret shown `below`
    /// its line.
    fn wrap_press(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
        below: f32,
    ) -> Option<Point> {
        let position = self.content.cursor().position;
        let (line, paragraph) = self.laid_line(renderer, position.line, text_box.width)?;
        qt_wrap_press(
            self.look.direction_mark,
            &line,
            position.column,
            (
                caret.x - text_box.x,
                caret.y - text_box.y,
                below,
                text_box.width,
            ),
            WrapMove::End,
            move || paragraph,
        )
        .map(|(_, point, _)| point)
    }

    /// The line of the area's text at `index`, laid as [`Self::flag`] lays
    /// the caret's line, `width` wide.
    fn laid_line(
        &self,
        renderer: &Renderer,
        index: usize,
        width: f32,
    ) -> Option<(String, Renderer::Paragraph)> {
        let line = self.content.line(index)?.text.into_owned();
        let size = self.text_size.unwrap_or_else(|| renderer.default_size());
        let paragraph = <Renderer::Paragraph as text::Paragraph>::with_text(text::Text {
            content: &line,
            bounds: Size::new(width, f32::INFINITY),
            size,
            line_height: self.line_height,
            font: self.font.unwrap_or_else(|| renderer.default_font()),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::default(),
        });
        Some((line, paragraph))
    }

    /// The point of `text_box` to hand iced's editor in place of a single
    /// press at `at`, before the editor takes it, and whether a step
    /// forward follows it, that put its caret where Qt puts it past a
    /// wrapped line's end ([`qt_wrap_press`], K1095):
    /// the line under the press found from `caret`, the caret iced reports
    /// for the cursor as it stands (on the cursor's visual line, or, with a
    /// selection, on the first visual line it highlights, as iced's editor
    /// reports either), the lines between laid as the editor lays them.
    /// `None` where the press is not such a press, or below the last line;
    /// where a selection's anchor is its caret, a line or a word a click
    /// chose (iced's `SelectLine`, `SelectWord`), whose caret iced reports
    /// on the highlight's first line, not the cursor's; where iced's
    /// selection does not start at the anchor or the caret, whichever comes
    /// first (such a line or word that Shift moved on, iced's highlight
    /// starting at the line's or the word's start), or the caret it reports
    /// is not where that highlight starts; and where reaching the line under the press from
    /// the caret's lays more lines than the text box shows, and one more.
    fn press_target(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
        at: Point,
    ) -> Option<(Point, bool)> {
        let width = text_box.width;
        let cursor = self.content.cursor();
        let lines_of = |index: usize| -> Option<(usize, f32)> {
            let (_, paragraph) = self.laid_line(renderer, index, width)?;
            let runs = visual_lines(&paragraph)?;
            Some((runs.len(), runs.first()?.line_height))
        };
        // The top of a line of the text in the box, from the caret, and how
        // many lines a walk from it may lay.
        let (mut index, mut top, cap) = match cursor.selection {
            None => self.caret_top(renderer, text_box, caret)?,
            Some(_) => self.selection_top(renderer, text_box, caret)?,
        };
        // The line under the press, and its top.
        let mut walked = 0_usize;
        let mut walk = || -> Option<()> {
            walked = walked.checked_add(1)?;
            (walked <= cap).then_some(())
        };
        while at.y < top {
            walk()?;
            index = index.checked_sub(1)?;
            let (count, height) = lines_of(index)?;
            top -= count as f32 * height;
        }
        loop {
            walk()?;
            let (count, height) = lines_of(index)?;
            let bottom = top + count as f32 * height;
            if at.y < bottom {
                break;
            }
            top = bottom;
            index = index.checked_add(1)?;
        }
        let (line, paragraph) = self.laid_line(renderer, index, width)?;
        qt_wrap_press(
            self.look.direction_mark,
            &line,
            0,
            (0.0, top, 0.0, width),
            WrapMove::Press(at),
            move || paragraph,
        )
        .map(|(_, point, step)| (point, step))
    }

    /// The selection's first line, the top in `text_box` of its first
    /// visual line, found from `caret`, the caret iced reports with a
    /// selection, on the first visual line it highlights, and how many
    /// lines a walk from there may lay ([`walk_cap`]). `None` without a
    /// selection, or one whose anchor is its caret; where iced's selection
    /// does not start at the anchor or the caret, whichever comes first (a
    /// line or a word a click chose and Shift moved on, iced's highlight
    /// starting at the line's or the word's start), or the caret it reports
    /// is not where that highlight starts; and where its first highlighted
    /// visual line lies more lines from the first than the walk may lay.
    fn selection_top(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
    ) -> Option<(usize, f32, usize)> {
        let width = text_box.width;
        let (start, end) = self.selection_from_start()?;
        let iced_x = caret.x - text_box.x;
        let mut before = 0_usize;
        let mut line = start.line;
        let mut limit = None;
        let height = loop {
            let (text, paragraph) = self.laid_line(renderer, line, width)?;
            let runs = visual_lines(&paragraph)?;
            let most = match limit {
                Some(most) => most,
                None => *limit.insert(walk_cap(text_box, runs.first()?.line_height)?),
            };
            if line.checked_sub(start.line)? > most {
                return None;
            }
            let from = if line == start.line { start.column } else { 0 };
            let to = if line == end.line {
                end.column
            } else {
                text.len()
            };
            if let Some(on) = first_highlighted(&runs, from, to) {
                let run = runs.get(on)?;
                // Half a pixel apart or more: a glyph apart, not the sums'
                // rounding.
                if (highlight_start(run, from, to) - iced_x).abs() >= 0.5 {
                    return None;
                }
                before = before.checked_add(on)?;
                break run.line_height;
            }
            if line >= end.line {
                return None;
            }
            before = before.checked_add(runs.len())?;
            line = line.checked_add(1)?;
        };
        Some((
            start.line,
            caret.y - text_box.y - before as f32 * height,
            walk_cap(text_box, height)?,
        ))
    }

    /// Whether End goes to the end of the paragraph a triple click chose
    /// (iced's `SelectLine`, not moved on: its anchor at its cursor and its
    /// text the whole paragraph's), as Qt's End from the paragraph its
    /// triple click chose stays at its end and drops the selection
    /// (kde-more.md K1160), under a theme stating `caret.direction_mark`
    /// `QtFlag`, which states Qt's End. iced's `Move(Right)` takes it
    /// there: with a selection it sets the cursor at the selection's end,
    /// which a line selection bounds at its last line's length, and drops
    /// the selection (iced_graphics 0.14.0 `src/text/editor.rs`, `perform`;
    /// cosmic-text 0.15 `src/edit/mod.rs`, `selection_bounds`).
    fn line_end(&self) -> bool {
        let cursor = self.content.cursor();
        self.look.direction_mark == Some(CaretDirectionMark::QtFlag)
            && cursor.selection == Some(cursor.position)
            && (self.content.selection())
                .zip(self.content.line(cursor.position.line))
                .is_some_and(|(chosen, line)| !chosen.is_empty() && chosen == line.text)
    }

    /// The selection's start and end, where its anchor is not its cursor
    /// and the text iced's selection holds starts at the start, whichever
    /// of the anchor and the cursor comes first: not a line or a word a
    /// click chose and Shift moved on, which holds more.
    fn selection_from_start(&self) -> Option<(Position, Position)> {
        let cursor = self.content.cursor();
        let anchor = cursor
            .selection
            .filter(|anchor| *anchor != cursor.position)?;
        let ends = |p: Position| (p.line, p.column);
        let (start, end) = if ends(anchor) < ends(cursor.position) {
            (anchor, cursor.position)
        } else {
            (cursor.position, anchor)
        };
        let first = self.content.line(start.line)?.text;
        let chosen = self.content.selection()?;
        let from_start = if start.line == end.line {
            first.get(start.column..end.column)? == chosen
        } else {
            chosen.split('\n').next() == first.get(start.column..)
        };
        from_start.then_some((start, end))
    }

    /// The cursor's line, the top in `text_box` of its first visual line,
    /// found from `caret`, the caret iced reports with no selection, on the
    /// cursor's visual line ([`caret_line`]), and how many lines a walk
    /// from there may lay ([`walk_cap`]).
    fn caret_top(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
    ) -> Option<(usize, f32, usize)> {
        let position = self.content.cursor().position;
        let (_, paragraph) = self.laid_line(renderer, position.line, text_box.width)?;
        let runs = visual_lines(&paragraph)?;
        let on = caret_line(&runs, position.column, caret.x - text_box.x)?;
        let height = runs.get(on)?.line_height;
        Some((
            position.line,
            caret.y - text_box.y - on as f32 * height,
            walk_cap(text_box, height)?,
        ))
    }

    /// Whether the caret, `caret` as iced last reported it, stands on the
    /// first visual line of the text, with nothing selected.
    fn is_on_first_line(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Option<Rectangle>,
    ) -> bool {
        let cursor = self.content.cursor();
        if cursor.position.line != 0 || cursor.selection.is_some_and(|at| at != cursor.position) {
            return false;
        }
        let on = || {
            let (_, paragraph) = self.laid_line(renderer, 0, text_box.width)?;
            let runs = visual_lines(&paragraph)?;
            caret_line(&runs, cursor.position.column, caret?.x - text_box.x)
        };
        on() == Some(0)
    }

    /// How high line `index` of the text stands, laid `width` wide as the
    /// editor lays it, and the height of one of its visual lines; `None`
    /// past the text's last line.
    fn line_extent(&self, renderer: &Renderer, index: usize, width: f32) -> Option<(f32, f32)> {
        let (_, paragraph) = self.laid_line(renderer, index, width)?;
        let runs = visual_lines(&paragraph)?;
        let height = runs.first()?.line_height;
        Some((runs.len() as f32 * height, height))
    }

    /// The point of `text_box` a press at which puts iced's caret where Qt
    /// puts the caret End takes from a selection whose cursor is at
    /// `position`, its line's top `top` below the box's: as from a caret at
    /// the cursor alone, on the visual line Qt shows the cursor on, the
    /// anchor playing no part (K1158 to K1162), under the rule End from a
    /// caret keeps ([`qt_wrap_press`]); `None` where that rule finds no
    /// place, whatever the top.
    fn selected_end_at(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        position: Position,
        top: f32,
    ) -> Option<Point> {
        let width = text_box.width;
        let (line, paragraph) = self.laid_line(renderer, position.line, width)?;
        qt_wrap_press(
            self.look.direction_mark,
            &line,
            position.column,
            (0.0, top, 0.0, width),
            WrapMove::SelectedEnd,
            move || paragraph,
        )
        .map(|(_, point, _)| point)
    }

    /// How iced's editor takes a press at `point` of `text_box` on line
    /// `index` of the text, the top of that line's first visual line `top`
    /// below the box's ([`Reach`]): scrolled first where the point lies
    /// outside the box ([`in_view`]), and later where the line lies wholly
    /// above the box (to half a pixel, the sums' rounding). `None` where no
    /// scroll puts the point inside the box.
    fn reach(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        index: usize,
        top: f32,
        point: Point,
    ) -> Option<Reach> {
        let (extent, line_height) = self.line_extent(renderer, index, text_box.width)?;
        let (lines, point) = in_view(point, text_box.height, line_height)?;
        Some(if lines < 0 && top + extent <= 0.5 {
            Reach::Later(lines)
        } else {
            Reach::Now(lines, point)
        })
    }

    /// The point of `text_box` a press at which puts iced's caret where Qt
    /// puts the caret End takes from a caret, iced's caret `caret`
    /// ([`Self::wrap_press`]), its flag as the redraw request that reported
    /// it laid it (`laid`), else laid now for the same caret, with none
    /// iced's own caret shown on its own line; and the top of the cursor's
    /// line's first visual line ([`Self::caret_top`]), where found.
    fn caret_press(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
        laid: Option<&Flagged>,
    ) -> Option<(Point, Option<f32>)> {
        let laid = match laid {
            Some(laid) => laid.flag,
            None => {
                self.flag(renderer, text_box, caret.x - text_box.x, None)
                    .flag
            }
        };
        let below = match laid {
            Some(flag) => flag.below,
            None => 0.0,
        };
        let point = self.wrap_press(renderer, text_box, caret, below)?;
        let top = (self.caret_top(renderer, text_box, caret)).map(|(_, top, _)| top);
        Some((point, top))
    }

    /// What End from a caret does, iced's caret `caret` and its flag `laid`
    /// as the last redraw request reported and laid them: a press where Qt
    /// puts the caret ([`Self::caret_press`]) after iced's End, the editor
    /// scrolled to it first where it lies outside the box; where it lies on
    /// a line wholly above the box ([`Reach::Later`]), the editor scrolled
    /// in place of iced's End and the press at the next redraw request
    /// ([`Self::end_plan`] says why no frame shows the scroll alone);
    /// iced's own End where the rule finds no place.
    fn caret_end(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
        laid: Option<&Flagged>,
    ) -> EndPlan {
        let Some((point, top)) = self.caret_press(renderer, text_box, caret, laid) else {
            return EndPlan::Own;
        };
        let line = self.content.cursor().position.line;
        let reach = match top {
            Some(top) => self.reach(renderer, text_box, line, top, point),
            None => Some(Reach::Now(0, point)),
        };
        match reach {
            Some(Reach::Now(lines, point)) => EndPlan::At(lines, point),
            Some(Reach::Later(lines)) => EndPlan::Scroll(lines),
            None => EndPlan::Own,
        }
    }

    /// End's press still to come (`pending`) as iced's editor takes it
    /// ([`Self::reach`]), from `caret`, the caret iced reports at this
    /// redraw request, and its flag `laid`: from the caret as End from one
    /// goes ([`Self::caret_press`]), or from the cursor alone as End from a
    /// selection goes ([`Self::selected_end_at`]), the cursor's line's top
    /// found from the caret ([`Self::caret_top`]). `None` where no place is
    /// found.
    fn pending_press(
        &self,
        renderer: &Renderer,
        text_box: Rectangle,
        caret: Rectangle,
        laid: Option<&Flagged>,
        pending: &EndPending,
    ) -> Option<Reach> {
        let (_, top, _) = self.caret_top(renderer, text_box, caret)?;
        let point = if pending.from_caret {
            self.caret_press(renderer, text_box, caret, laid)?.0
        } else {
            self.selected_end_at(renderer, text_box, pending.position, top)?
        };
        self.reach(renderer, text_box, pending.position.line, top, point)
    }

    /// What End does with a selection: the selection collapsed to the
    /// cursor in place of iced's End, and the press where Qt puts the caret
    /// ([`Self::selected_end_at`]) at the next redraw request, from the
    /// caret iced reports there ([`Self::pending_press`]). iced_winit
    /// 0.14.1 hands a redraw request to the interface again, the
    /// application's update run on its messages and the interface built
    /// again, while it publishes messages, three times at most, before it
    /// draws (`src/lib.rs`, `run_instance`, `RedrawRequested`), so no frame
    /// shows the collapsed cursor. iced's own End where the selection does
    /// not start at its anchor or its cursor
    /// ([`Self::selection_from_start`]), and where the rule finds no place
    /// (everywhere under a theme stating no `caret.direction_mark`
    /// `QtFlag`, [`qt_wrap_press`]).
    fn end_plan(&self, renderer: &Renderer, text_box: Rectangle) -> EndPlan {
        let Some((_, end)) = self.selection_from_start() else {
            return EndPlan::Own;
        };
        let position = self.content.cursor().position;
        if self
            .selected_end_at(renderer, text_box, position, 0.0)
            .is_none()
        {
            return EndPlan::Own;
        }
        EndPlan::Collapse(if position == end {
            text_editor::Motion::Right
        } else {
            text_editor::Motion::Left
        })
    }

    /// `self` with its editor changed by `change`.
    fn with(
        mut self,
        change: impl FnOnce(
            TextEditor<'a, Paint, Message, Theme, Renderer>,
        ) -> TextEditor<'a, Paint, Message, Theme, Renderer>,
    ) -> Self {
        self.editor = self.editor.take().map(change);
        self
    }

    /// What the highlighter is given while the area holds the focus or
    /// not (`focused`), in a window that holds the OS's or not (`window`).
    fn settings(
        &self,
        focused: bool,
        window: bool,
        laid: Option<(&Renderer, f32, &mut FilledLines)>,
    ) -> Settings {
        let range = if focused {
            selection_of(self.content)
        } else {
            None
        };
        let filled = match (range, laid) {
            (Some(range), Some((renderer, width, kept))) => {
                self.filled(renderer, width, range, kept)
            }
            _ => Vec::new(),
        };
        Settings {
            text: Ink::Text {
                source: Rc::clone(&self.source),
                disabled: !self.enabled,
            },
            selected: if window {
                self.look.selected
            } else {
                self.look.unfocused_foreground
            },
            range,
            filled,
        }
    }

    /// The selected bytes iced fills ([`filled_bytes`]) on the first and
    /// last lines of the selection from `start` to `end`, and on each line
    /// between whose text runs both ways ([`runs_both_ways`]), each laid
    /// `width` wide as the editor lays it; a line that cannot be laid left
    /// out (its selected bytes then all painted selected). A line between
    /// is selected whole, and iced fills a visual line of it from its
    /// leftmost glyph's start to its rightmost glyph's end, which is every
    /// glyph of it where the line runs one way; a visual line holding only
    /// a run against its paragraph's direction, whose glyphs stand in
    /// visual order, it may fill not at all (review 62 S1). A line laid
    /// before for the same text, bytes, size, line height and width is not
    /// laid again (`kept`, [`FilledLines`]) where the area lays its text in
    /// the renderer's default font, which the renderer keeps; with a font
    /// of its own, which the font's type does not let it compare, every
    /// line is laid anew.
    fn filled(
        &self,
        renderer: &Renderer,
        width: f32,
        (start, end): (Position, Position),
        kept: &mut FilledLines,
    ) -> Vec<(usize, Vec<Range<usize>>)> {
        let laid = format!(
            "{:?}",
            (
                width,
                self.text_size.unwrap_or_else(|| renderer.default_size()),
                self.line_height,
            )
        );
        if self.font.is_some() || kept.laid != laid {
            kept.laid = laid;
            kept.lines.clear();
        }
        let mut lines = vec![start.line];
        lines.extend((start.line.saturating_add(1)..end.line).filter(|&index| {
            (self.content.line(index)).is_some_and(|line| runs_both_ways(&line.text))
        }));
        if end.line != start.line {
            lines.push(end.line);
        }
        let mut now = HashMap::with_capacity(lines.len());
        let filled = (lines.into_iter())
            .filter_map(|index| {
                let text = self.content.line(index)?.text.into_owned();
                let from = if index == start.line { start.column } else { 0 };
                let to = if index == end.line {
                    end.column
                } else {
                    text.len()
                };
                let key = (index, text, from, to);
                let bytes = match kept.lines.remove(&key) {
                    Some(bytes) => bytes,
                    None => {
                        let (_, paragraph) = self.laid_line(renderer, index, width)?;
                        filled_bytes(&visual_lines(&paragraph)?, from, to)
                    }
                };
                now.insert(key, bytes.clone());
                Some((index, bytes))
            })
            .collect();
        kept.lines = now;
        filled
    }

    /// The message each edit, move or scroll sends; an area without one is
    /// disabled (iced's `TextEditor::on_action`).
    #[must_use]
    pub fn on_action(mut self, on_action: impl Fn(text_editor::Action) -> Message + 'a) -> Self {
        self.enabled = true;
        self.shown_disabled.set(false);
        let on_action: Rc<dyn Fn(text_editor::Action) -> Message + 'a> = Rc::new(on_action);
        self.on_action = Some(Rc::clone(&on_action));
        let press_to = Rc::clone(&self.press_to);
        let end_to = Rc::clone(&self.end_to);
        self.with(|editor| {
            editor.on_action(move |action| {
                on_action(match (action, press_to.take()) {
                    (text_editor::Action::Click(_), Some(point)) => {
                        text_editor::Action::Click(point)
                    }
                    (text_editor::Action::Move(text_editor::Motion::End), _) => end_to
                        .take()
                        .unwrap_or(text_editor::Action::Move(text_editor::Motion::End)),
                    (action, _) => action,
                })
            })
        })
    }

    /// The area's height.
    #[must_use]
    pub fn height(self, height: impl Into<Length>) -> Self {
        self.with(|editor| editor.height(height))
    }

    /// The area's width.
    #[must_use]
    pub fn width(self, width: impl Into<Pixels>) -> Self {
        self.with(|editor| editor.width(width))
    }

    /// The area's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(self, id: impl Into<widget::Id>) -> Self {
        let settings = self.settings(false, true, None);
        self.with(|editor| {
            editor
                .highlight_with::<highlighter::PlainText>((), plain_format::<Renderer::Font>)
                .id(id)
                .highlight_with::<Paint>(settings, ink_format::<Renderer::Font>)
        })
    }

    /// The room between the area's edge and its text.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        let padding = padding.into();
        self.padding = padding;
        self.with(|editor| editor.padding(padding))
    }

    /// The text's font; the renderer's default where unset.
    #[must_use]
    pub fn font(mut self, font: impl Into<Renderer::Font>) -> Self {
        let font = font.into();
        self.font = Some(font);
        self.with(|editor| editor.font(font))
    }

    /// The text's size; the renderer's default where unset.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        let size = size.into();
        self.text_size = Some(size);
        self.with(|editor| editor.size(size))
    }

    /// The text's line height.
    #[must_use]
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        let line_height = line_height.into();
        self.line_height = line_height;
        self.with(|editor| editor.line_height(line_height))
    }

    /// The text shown while the area is empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl text::IntoFragment<'a>) -> Self {
        self.with(|editor| editor.placeholder(placeholder))
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for TextArea<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        self.editor
            .iter()
            .map(|editor| Tree::new(editor as &dyn Widget<Message, Theme, Renderer>))
            .collect()
    }

    /// iced's editor diffed; the caret's flag laid again at the next
    /// redraw, as this area may be built in another font.
    fn diff(&self, tree: &mut Tree) {
        if let Some(editor) = &self.editor {
            let editor: &dyn Widget<Message, Theme, Renderer> = editor;
            tree.diff_children(&[editor]);
        }
        if let Some(state) = state_mut::<State>(tree) {
            state.flag = None;
        }
    }

    fn size(&self) -> Size<Length> {
        self.editor
            .as_ref()
            .map_or(Size::new(Length::Shrink, Length::Shrink), Widget::size)
    }

    /// iced's area, with the highlighter given the focus, the window's
    /// focus and the selection as they stand: iced compares a highlighter's
    /// settings only as it lays the area out (iced_widget 0.14.2
    /// `src/text_editor.rs`, `layout`), and a change of focus lays nothing
    /// out by itself, so [`Self::update`] asks for a layout on one.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let focused = focused(tree);
        if let Some(state) = state_mut::<State>(tree) {
            observe(state, focused, false);
            // The text box's width as iced's editor lays its text
            // (iced_widget 0.14.2 `src/text_editor.rs`, `layout`).
            let width = (self.editor.as_ref()).map(|editor| {
                limits
                    .width(Widget::size(editor).width)
                    .shrink(self.padding)
                    .max()
                    .width
            });
            let settings = self.settings(
                focused,
                state.window,
                width.map(|width| (renderer, width, &mut state.filled)),
            );
            state.laid = state.key();
            self.editor = self
                .editor
                .take()
                .map(|editor| editor.highlight_with(settings, ink_format::<Renderer::Font>));
        }
        match (self.editor.as_mut(), tree.children.first_mut()) {
            (Some(editor), Some(child)) => Widget::layout(editor, child, renderer, limits),
            _ => layout::Node::new(Size::ZERO),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(editor), Some(child)) = (self.editor.as_mut(), tree.children.first_mut()) {
            Widget::operate(editor, child, layout, renderer, operation);
        }
        let focused = focused(tree);
        if let Some(state) = state_mut::<State>(tree) {
            observe(state, focused, false);
        }
    }

    /// iced's area. Each redraw request, while the area holds the focus and
    /// the window the OS's, reaches it with its caret hidden: iced's own
    /// caret clock restarted (a `window::Event::Focused` handed to it
    /// alone), then the request `ICED_HIDDEN` later, in a shell of its own
    /// whose redraw request is dropped and whose input method is passed on;
    /// the area paints the caret itself where iced reports it. A
    /// layout is asked for where the focus or the window's focus changed
    /// what the highlighter colours. Only while the window holds the focus:
    /// the `Focused` also marks the window active in iced's state, and a
    /// window in the background would ask for the input method again.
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
        let was_focused = focused(tree);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let redraw = match event {
            Event::Window(window::Event::Focused) => {
                state.window = true;
                None
            }
            Event::Window(window::Event::Unfocused) => {
                state.window = false;
                None
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.now = *now;
                Some(*now)
            }
            _ => None,
        };
        // A press before the redraw request End's second step waits for: no
        // second step. A key or the input method that moves the cursor on or
        // changes its line leaves none either, as the second step checks
        // both; one that changes neither (a modifier) keeps it (review 62,
        // minor 2).
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_))) {
            state.end_pending = None;
        }
        // A key the focused area receives, as `text_area.caret_typing`
        // states it.
        let typed = if let Event::Keyboard(key) = event
            && self.typing.is_some()
            && was_focused
        {
            let now = Instant::now();
            let (blink, typed) = (self.look.blink, &mut state.typed);
            state.changed = blink.key(state.changed, typed, self.typing, key, now);
            shell.request_redraw();
            matches!(key, keyboard::Event::KeyPressed { .. })
                && !Typed::restarts_at_change(self.typing)
        } else {
            false
        };
        // End, put where Qt puts it at a wrapped line's end after iced's own
        // ([`Self::wrap_press`]), and a single left press, put there before
        // iced's editor takes it ([`Self::press_target`]), so that no frame
        // shows iced's place; a drag from the press selects from there.
        let mut end = false;
        let mut line_end = false;
        let mut press = None;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(at) = cursor.position_in(layout.bounds()) {
                    let at = Point::new(at.x - self.padding.left, at.y - self.padding.top);
                    let click = mouse::Click::new(at, mouse::Button::Left, state.last_click);
                    state.last_click = Some(click);
                    press = (click.kind() == mouse::click::Kind::Single).then_some(at);
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::End),
                modifiers,
                ..
            }) if was_focused && modifiers.is_empty() => {
                // A line or a word a click chose, not moved on, holds its
                // anchor at its cursor: iced's own End, but for a line
                // ([`Self::line_end`]).
                let at = self.content.cursor();
                end = at.selection.is_none_or(|anchor| anchor != at.position);
                line_end = !end && self.line_end();
            }
            _ => {}
        }
        // iced's own clock, set to hide its caret: the area paints its own
        // ([`Self::draw`]).
        let clock = redraw.is_some() && state.window && was_focused;
        // A read-only area composes and commits nothing.
        if self.read_only.get() && matches!(event, Event::InputMethod(_)) {
            return;
        }
        let text_box = layout.bounds().shrink(self.padding);
        // After an action of the same batch the caret is not where the
        // content holds it ([`State::moved`]): Up is iced's own then.
        let up = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                modified_key: keyboard::Key::Named(keyboard::key::Named::ArrowUp),
                ..
            })
        );
        self.on_first_line.set(
            self.up_to_start
                && up
                && !state.moved
                && self.is_on_first_line(renderer, text_box, state.caret_at),
        );
        // End with a selection ([`Self::end_plan`]), and from a caret, the
        // caret of the last redraw request, which iced reports there alone
        // ([`Self::caret_end`]).
        let cursor_now = self.content.cursor();
        let selected = (cursor_now.selection).is_some_and(|anchor| anchor != cursor_now.position);
        // After an action of the same batch End waits for the redraw
        // request, where the cursor stands as the action left it.
        let qt_end = self.on_action.is_some()
            && self.look.direction_mark == Some(CaretDirectionMark::QtFlag);
        let plan = match (end, state.caret_at) {
            (true, _) if state.moved && qt_end => EndPlan::Wait,
            (true, _) if selected => self.end_plan(renderer, text_box),
            (true, Some(caret)) => self.caret_end(renderer, text_box, caret, state.flag.as_ref()),
            _ if line_end => EndPlan::Line,
            _ => EndPlan::Own,
        };
        self.end_to.set(match plan {
            EndPlan::Line => Some(text_editor::Action::Move(text_editor::Motion::Right)),
            EndPlan::Collapse(motion) => Some(text_editor::Action::Move(motion)),
            EndPlan::Scroll(lines) => Some(text_editor::Action::Scroll { lines }),
            EndPlan::Wait => Some(text_editor::Action::Scroll { lines: 0 }),
            EndPlan::Own | EndPlan::At(..) => None,
        });
        // The caret iced reports for the cursor as it stands, before the
        // press moves it; an editor without the focus given it for the
        // asking, and the focus taken back.
        let before_press = match (press, self.editor.as_mut(), tree.children.first_mut()) {
            (Some(at), Some(editor), Some(child))
                if self.on_action.is_some()
                    && self.look.direction_mark == Some(CaretDirectionMark::QtFlag) =>
            {
                if !was_focused {
                    Widget::operate(editor, child, layout, renderer, &mut Focusing(true));
                }
                let reported =
                    hidden_redraw(editor, child, layout, cursor, renderer, clipboard, viewport);
                if !was_focused {
                    Widget::operate(editor, child, layout, renderer, &mut Focusing(false));
                }
                match reported {
                    InputMethod::Enabled { cursor, .. } => Some((at, cursor)),
                    InputMethod::Disabled => None,
                }
            }
            _ => None,
        };
        let target =
            (before_press).and_then(|(at, caret)| self.press_target(renderer, text_box, caret, at));
        self.press_to.set(target.map(|(point, _)| point));
        let (Some(editor), Some(child)) = (self.editor.as_mut(), tree.children.first_mut()) else {
            return;
        };
        let mut messages = Vec::new();
        let mut inner = Shell::new(&mut messages);
        if clock {
            let reported =
                hidden_redraw(editor, child, layout, cursor, renderer, clipboard, viewport);
            inner.request_input_method(&reported);
        } else {
            Widget::update(
                editor, child, event, layout, cursor, renderer, clipboard, &mut inner, viewport,
            );
        }
        // The press's own action took the point: then the step over the
        // space, where the press goes past it.
        let spent = target.is_some() && self.press_to.take().is_none();
        // iced's End took the collapse or the scroll in its place.
        let unused = self.end_to.take().is_some();
        let replaced = !unused
            && matches!(
                plan,
                EndPlan::Collapse(_) | EndPlan::Scroll(_) | EndPlan::Wait
            );
        if spent
            && let Some((_, true)) = target
            && let Some(on_action) = self.on_action.as_ref()
        {
            inner.publish(on_action(text_editor::Action::Move(
                text_editor::Motion::Left,
            )));
        }
        let caret_at = match inner.input_method() {
            InputMethod::Enabled { cursor, .. } => Some(*cursor),
            InputMethod::Disabled => None,
        };
        let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        let published = !inner.is_empty() && !wheel;
        let wheeled = !inner.is_empty() && wheel;
        shell.merge(inner, |message| message);

        let focused = focused(tree);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press that places the caret, also at its own place, starts GTK's
        // blink again only after its end (gnome-rows.md GN-86.5).
        let clicked = Typed::keeps_at_a_click(self.typing)
            && was_focused
            && focused
            && places_the_caret(event)
            && cursor.is_over(layout.bounds());
        observe(state, focused, published && !typed && !clicked);
        if clicked {
            let now = Instant::now();
            state.changed = (self.look.blink).click(state.changed, &mut state.typed, true, now);
            shell.request_redraw();
        }
        state.moved |= wheeled || published || matches!(plan, EndPlan::Scroll(_) | EndPlan::At(..));
        if state.key() != state.laid {
            shell.invalidate_layout();
            shell.request_redraw();
        }
        // End with a selection goes from the cursor alone, the selection
        // dropped (K1158 to K1162), after the collapse, at the next redraw
        // request; End from a caret on a line above the box, after the
        // scroll, at the next redraw request too.
        if replaced {
            let position = self.content.cursor().position;
            state.end_pending = (self.content.line(position.line)).map(|line| EndPending {
                position,
                text: line.text.into_owned(),
                from_caret: !selected,
                scrolled: matches!(plan, EndPlan::Scroll(_)),
                waited: plan == EndPlan::Wait,
            });
        }
        if let (EndPlan::At(lines, point), Some(on_action)) = (plan, self.on_action.as_ref()) {
            if lines != 0 {
                shell.publish(on_action(text_editor::Action::Scroll { lines }));
            }
            shell.publish(on_action(text_editor::Action::Click(point)));
        }
        let Some(now) = redraw else {
            return;
        };
        state.moved = false;
        state.caret_at = caret_at;
        state.flag = caret_at
            .map(|at| self.flag(renderer, text_box, at.x - text_box.x, state.flag.as_ref()));
        // End that waited for this redraw request ([`EndPlan::Wait`]), taken
        // from the cursor as the actions before it left it: with a selection
        // collapsed to the cursor now and the press at the next redraw
        // request, as [`Self::end_plan`] takes it; from a caret the press
        // below, from the caret reported here; iced's own End where the rule
        // finds no place for a selection.
        let mut collapsing = false;
        if state
            .end_pending
            .as_ref()
            .is_some_and(|pending| pending.waited)
        {
            state.end_pending = None;
            let at = self.content.cursor();
            let position = at.position;
            let selected = at.selection.is_some_and(|anchor| anchor != position);
            if focused
                && let Some(on_action) = self.on_action.as_ref()
                && let Some(line) = self.content.line(position.line)
            {
                let pending = EndPending {
                    position,
                    text: line.text.into_owned(),
                    from_caret: !selected,
                    scrolled: false,
                    waited: false,
                };
                if !selected {
                    state.end_pending = Some(pending);
                } else if let EndPlan::Collapse(motion) = self.end_plan(renderer, text_box) {
                    shell.publish(on_action(text_editor::Action::Move(motion)));
                    state.end_pending = Some(pending);
                    collapsing = true;
                } else {
                    shell.publish(on_action(text_editor::Action::Move(
                        text_editor::Motion::End,
                    )));
                }
            }
        }
        // End's second step, from the cursor End left, its line unchanged:
        // the press where Qt puts the caret ([`Self::pending_press`]); on a
        // line still wholly above the box, the editor scrolled to it first
        // and the press at the next redraw request, once; where no press is
        // found, iced's own End from that cursor. A collapse sent just now
        // keeps it for the next redraw request.
        if !collapsing
            && let Some(pending) = state.end_pending.take()
            && focused
            && self.content.selection().is_none()
            && self.content.cursor().position == pending.position
            && (self.content.line(pending.position.line))
                .is_some_and(|line| line.text.as_ref() == pending.text)
            && let Some(on_action) = self.on_action.as_ref()
        {
            let press = caret_at.and_then(|caret| {
                self.pending_press(renderer, text_box, caret, state.flag.as_ref(), &pending)
            });
            match press {
                Some(Reach::Now(lines, point)) => {
                    if lines != 0 {
                        shell.publish(on_action(text_editor::Action::Scroll { lines }));
                    }
                    shell.publish(on_action(text_editor::Action::Click(point)));
                }
                Some(Reach::Later(lines)) if !pending.scrolled => {
                    shell.publish(on_action(text_editor::Action::Scroll { lines }));
                    state.end_pending = Some(EndPending {
                        scrolled: true,
                        ..pending
                    });
                }
                _ => shell.publish(on_action(text_editor::Action::Move(
                    text_editor::Motion::End,
                ))),
            }
        }
        let shown = field_state(self.enabled, focused, cursor.is_over(layout.bounds()));
        state.shown = Some(shown);
        self.fades.frame(&mut state.fades, shown, now, shell);
        if focused && state.window && self.draws_caret() {
            self.look
                .blink
                .ask_redraw(state.changed, state.typed, now, shell);
        }
    }

    /// iced's area, its selection the background window's while the window
    /// is in the background; then, while the blink shows it, the caret,
    /// `caret.width` wide in `colors.caret`, where iced reported it, or in a
    /// line of both directions where Qt stands it, flagged (K808).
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
        let (Some(editor), Some(child), Some(state)) = (
            self.editor.as_ref(),
            tree.children.first(),
            state_of::<State>(tree),
        ) else {
            return;
        };
        let opacity = self
            .look
            .blink
            .opacity_at(state.changed, state.typed, state.now);
        let shown = focused(tree) && state.window && self.draws_caret() && opacity > 0.0;
        let caret_color = self.look.caret.scale_alpha(opacity);
        self.selection
            .set((!state.window).then_some(self.look.unfocused_background));
        let at = state.shown.unwrap_or(WidgetState::DISABLED);
        let own = |x| {
            let own = (self.style)(theme, editor_status(x));
            (own.background, own.border)
        };
        match &self.frame {
            Some(lines) => {
                let look = frame_look(&self.fades, lines, &state.fades, at, own);
                crate::scale::with_widget(layout.bounds(), || {
                    paint_part(renderer, layout.bounds(), &look);
                });
                self.fades.drawn_under();
            }
            None => self.fades.draw(&state.fades, at, own),
        }
        Widget::draw(
            editor, child, renderer, theme, style, layout, cursor, viewport,
        );
        let text_box = layout.bounds().shrink(self.padding);
        if shown
            && let Some(at) = state.caret_at
            && self.content.selection().is_none()
        {
            // In a line of both directions under `caret.direction_mark`
            // `QtFlag`, where Qt stands it, flagged (K808), on the visual
            // line the text before it ends on (K1031).
            let iced_x = at.x - text_box.x;
            let flag = (self.flag(renderer, text_box, iced_x, state.flag.as_ref())).flag;
            let at = match flag {
                Some(flag) => Rectangle {
                    x: (text_box.x + flag.x).floor(),
                    y: at.y + flag.below,
                    ..at
                },
                None => at,
            };
            let stem = on_device_columns(Rectangle {
                width: self.look.caret_width,
                ..at
            });
            // Cut to the text box's rows, and across to the area's box: a
            // caret Qt stands at a wrapped line's full width lies in its
            // margin (K1093), here the padding.
            let bounds = layout.bounds();
            let clip = Rectangle {
                x: bounds.x,
                width: bounds.width,
                ..text_box
            };
            if let Some(bar) = clip.intersection(&stem) {
                renderer.fill_quad(
                    Quad {
                        bounds: bar,
                        ..Quad::default()
                    },
                    ink(caret_color),
                );
                // At the stem's own top, cut as the stem is, where its line
                // is partly scrolled out.
                if let Some(flag) = flag {
                    renderer.with_layer(clip, |renderer| {
                        draw_flag(
                            renderer,
                            stem,
                            flag.left,
                            caret_color,
                            crate::scale::current(),
                        );
                    });
                }
            }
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
        match (self.editor.as_ref(), tree.children.first()) {
            (Some(editor), Some(child)) => {
                Widget::mouse_interaction(editor, child, layout, cursor, viewport, renderer)
            }
            _ => mouse::Interaction::None,
        }
    }
}

/// Takes in whether the area holds the focus now (`focused`): a change of
/// it, or `changed`, a change iced published, restarts the blink, and an
/// area gaining the focus holds the window's, as iced's does.
fn observe(state: &mut State, focused: bool, changed: bool) {
    if focused && !state.focused {
        state.window = true;
    }
    if !focused {
        state.typed.clear();
    }
    if changed || focused != state.focused {
        state.changed = Instant::now();
        state.typed.clear();
    }
    state.focused = focused;
}

impl<'a, Message, Renderer> From<TextArea<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    /// The area, and round it while it holds the focus, the theme's ring
    /// ([`crate::focus_rings_with`]).
    fn from(area: TextArea<'a, Message, Renderer>) -> Self {
        let (ring, key_ring) = (area.ring, area.key_ring);
        FocusRing::keyed(Element::new(area), ring, key_ring).into()
    }
}

#[cfg(test)]
mod tests;
