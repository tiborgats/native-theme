//! The text marks pass (`--text`): an `NSTextView` in its scroll view
//! (`+[NSTextView scrollableTextView]`) in a titled window, its insets,
//! padding and link attributes read, and the marks AppKit draws over text
//! captured from the screen: a link at rest and hovered, the spelling
//! checker's mark, marked text's composition underline, and the find
//! indicator every 20 ms while it bounces.

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearanceCustomization, NSFont, NSScrollView, NSSpellChecker, NSSpellingState,
    NSTextInputClient, NSTextView, NSWindow,
};
use objc2_foundation::{NSNotFound, NSPoint, NSRange, NSRect, NSSize, NSURL};
use toml::{Table, Value};

use super::shots::{self, Session};
use super::{SETTLE_STEPS, ffi, ns, point_text, rect, rect_text, size};
use crate::out;

/// The window: its content frame on the screen, and the scroll view's
/// frame in it.
const WINDOW_FRAME: NSRect = NSRect::new(NSPoint::new(80.0, 300.0), NSSize::new(520.0, 200.0));
const SCROLL_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 20.0), NSSize::new(480.0, 160.0));

/// The text, its size, and the words the marks are put on.
const TEXT: &str = "The quick brwon fox jumps https://example.com";
const FONT_SIZE: f64 = 13.0;
const MISSPELT: &str = "brwon";
const FOUND: &str = "fox";
const LINK: &str = "https://example.com";

/// The marked text an input method would send, put at the text's end.
const MARKED: &str = "marked";

/// How the spelling checker is waited for, and how the find indicator is
/// sampled.
const SPELL_POLL: Duration = Duration::from_millis(50);
const SPELL_LIMIT: Duration = Duration::from_secs(5);
const FIND_STEP: Duration = Duration::from_millis(20);
const FIND_LIMIT: Duration = Duration::from_millis(1500);

/// How long the cursor rests on the link before the hovered capture.
const HOVER_WAIT: Duration = Duration::from_millis(400);

/// How far round the scroll view the captures reach, in points.
const CAPTURE_MARGIN: f64 = 8.0;

/// Run D: the incremental match highlight's rectangle and its canvas, in
/// points.
const MATCH_RECT: NSRect = NSRect::new(NSPoint::new(10.0, 10.0), NSSize::new(40.0, 20.0));
const MATCH_CANVAS: NSSize = NSSize::new(60.0, 40.0);

/// `[macos.text]`.
pub(super) fn text_marks_table(session: &Session<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    for (key, name, appearance) in shots::appearances() {
        let Some(appearance) = appearance else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        let mut c = Table::new();
        match View::new(session) {
            Ok(view) => {
                view.window.setAppearance(Some(&appearance));
                case(session, &view, key, &mut c);
                view.window.orderOut(None);
                view.window.close();
            }
            Err(reason) => out::put(&mut c, "error", out::unavailable(reason)),
        }
        out::put_table(&mut t, key, c);
    }
    t
}

/// The window, its scroll view and text view.
struct View {
    window: Retained<NSWindow>,
    scroll: Retained<NSScrollView>,
    text: Retained<NSTextView>,
}

impl View {
    fn new(session: &Session<'_>) -> Result<Self, String> {
        let window = ffi::titled_window(session.mtm, WINDOW_FRAME)?;
        window.setTitle(&ns("Text"));
        let content = window
            .contentView()
            .ok_or_else(|| "no content view".to_owned())?;
        let scroll = NSTextView::scrollableTextView(session.mtm);
        scroll.setFrame(SCROLL_FRAME);
        let text = scroll
            .documentView()
            .and_then(|v| v.downcast::<NSTextView>().ok())
            .ok_or_else(|| {
                "the scrollable text view's document view is no NSTextView".to_owned()
            })?;
        content.addSubview(&scroll);
        Ok(Self {
            window,
            scroll,
            text,
        })
    }
}

/// The character range of `word` in `TEXT`.
fn range_of(word: &str) -> Option<NSRange> {
    let at = TEXT.find(word)?;
    Some(NSRange::new(
        TEXT.get(..at)?.encode_utf16().count(),
        word.encode_utf16().count(),
    ))
}

/// One appearance's case into `c`.
fn case(session: &Session<'_>, view: &View, key: &str, c: &mut Table) {
    let text = &view.text;
    let font = NSFont::systemFontOfSize(FONT_SIZE);
    text.setString(&ns(TEXT));
    text.setFont(Some(&font));
    let mut p = Table::new();
    session.present(&view.window, &mut p);
    session.settle(&view.window, SETTLE_STEPS);
    out::put_table(c, "present", p);
    out::put(
        c,
        "textLayoutManager_before_reads",
        out::boolean(text.textLayoutManager().is_some()),
    );
    let mut r = Table::new();
    out::put(
        &mut r,
        "textContainerInset_wh",
        size(text.textContainerInset()),
    );
    let origin = text.textContainerOrigin();
    out::put(
        &mut r,
        "textContainerOrigin_xy",
        out::floats(&[origin.x, origin.y]),
    );
    out::put(
        &mut r,
        "scroll_borderType_raw",
        out::int(i64::try_from(view.scroll.borderType().0).unwrap_or(i64::MAX)),
    );
    out::put(&mut r, "scroll_frame_xywh", rect(view.scroll.frame()));
    out::put(&mut r, "text_frame_xywh", rect(text.frame()));
    out::put(
        &mut r,
        "drawsBackground",
        out::boolean(text.drawsBackground()),
    );
    out::put(
        &mut r,
        "linkTextAttributes",
        dictionary_value(text.linkTextAttributes()),
    );
    out::put(
        &mut r,
        "markedTextAttributes",
        dictionary_value(text.markedTextAttributes()),
    );
    let kit = match ffi::text_kit(text) {
        Ok(kit) => kit,
        Err(reason) => {
            out::put(&mut r, "error", out::unavailable(reason));
            out::put_table(c, "reads", r);
            return;
        }
    };
    out::put(
        &mut r,
        "lineFragmentPadding",
        out::float(kit.container.lineFragmentPadding()),
    );
    out::put(
        &mut r,
        "textLayoutManager_after_layoutManager",
        out::boolean(text.textLayoutManager().is_some()),
    );
    out::put_table(c, "reads", r);
    session.header(c, &view.window);

    let dir = session.out_dir.join(key);
    let region = session.quartz_rect(shots::grown(
        shots::screen_frame(&view.scroll),
        CAPTURE_MARGIN,
    ));
    out::put(
        c,
        "capture_region_quartz_xywh",
        rect(shots::whole_rect(region)),
    );
    let grab = |name: &str| -> Value {
        match shots::screen_rep(region) {
            Ok(rep) => shots::write_rep(&rep, &dir, key, &format!("text-{name}.png")),
            Err(reason) => out::unavailable(reason),
        }
    };
    out::put(c, "rest_plain", grab("rest-plain"));

    let Some(link) = range_of(LINK) else {
        out::put(c, "error", out::unavailable("the link is not in the text"));
        return;
    };
    match NSURL::URLWithString(&ns(LINK)) {
        Some(url) => ffi::add_link(&kit, &url, link),
        None => out::put(c, "link_error", out::unavailable("URLWithString is nil")),
    }
    session.settle(&view.window, SETTLE_STEPS);
    out::put(c, "rest_link", grab("rest-link"));
    let link_rect = word_screen_rect(view, &kit, link);
    out::put(c, "link_screen_xywh", rect(link_rect));
    let centre = session.quartz(NSPoint::new(
        link_rect.origin.x + link_rect.size.width / 2.0,
        link_rect.origin.y + link_rect.size.height / 2.0,
    ));
    out::put(
        c,
        "link_hover_quartz_xy",
        out::floats(&[centre.x, centre.y]),
    );
    out::put(
        c,
        "link_hover_move_made",
        out::boolean(session.move_to(centre)),
    );
    session.pump_for(HOVER_WAIT);
    out::put(c, "link_hover", grab("link-hover"));
    let away = session.quartz(NSPoint::new(
        WINDOW_FRAME.origin.x + 4.0,
        WINDOW_FRAME.origin.y + 4.0,
    ));
    let _ = session.move_to(away);
    session.pump_for(HOVER_WAIT);

    out::put_table(c, "spelling", spelling(session, view, &kit, &grab));
    out::put_table(c, "marked", marked(session, view, &grab));
    text.setString(&ns(TEXT));
    text.setFont(Some(&font));
    session.settle(&view.window, SETTLE_STEPS);
    out::put_table(c, "find_indicator", find(session, view, &dir, key, region));
    out::put_table(
        c,
        "incremental_match_highlight",
        match_highlight(&view.window, &dir, key),
    );
}

/// Run D: the rectangle `MATCH_RECT` (in a bitmap of `MATCH_CANVAS`
/// points, transparent) drawn with NSTextFinder's class method
/// `drawIncrementalMatchHighlightInRect:` (the default highlight of an
/// incremental match, the steady one the find bar's matches show), under
/// the window's effective appearance, at 1 and 2 pixels a point
/// (`text-match-highlight-<scale>.png`).
fn match_highlight(window: &NSWindow, dir: &std::path::Path, key: &str) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "rect_in_canvas_xywh", rect(MATCH_RECT));
    out::put(&mut t, "canvas_wh", size(MATCH_CANVAS));
    let appearance = window.effectiveAppearance();
    out::put(
        &mut t,
        "appearance_name",
        out::text(appearance.name().to_string()),
    );
    let result = std::cell::RefCell::new(Table::new());
    {
        let block = block2::RcBlock::new(|| {
            let mut r = Table::new();
            for (scale_name, scale) in [("1x", 1.0), ("2x", 2.0)] {
                let file = format!("text-match-highlight-{scale_name}.png");
                let value = super::bitmap_at_scale(MATCH_CANVAS, scale).and_then(|rep| {
                    let ctx =
                        objc2_app_kit::NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)
                            .ok_or_else(|| "graphicsContextWithBitmapImageRep: is nil".to_owned())?;
                    objc2_app_kit::NSGraphicsContext::saveGraphicsState_class();
                    objc2_app_kit::NSGraphicsContext::setCurrentContext(Some(&ctx));
                    objc2_app_kit::NSTextFinder::drawIncrementalMatchHighlightInRect(MATCH_RECT);
                    ctx.flushGraphics();
                    objc2_app_kit::NSGraphicsContext::restoreGraphicsState_class();
                    shots::ensure_dir(dir)?;
                    let png = ffi::png_data(&rep)?;
                    let path = dir.join(&file);
                    std::fs::write(&path, png)
                        .map_err(|e| format!("cannot write {}: {e}", path.display()))
                });
                out::put(
                    &mut r,
                    scale_name,
                    match value {
                        Ok(()) => out::text(format!("{key}/{file}")),
                        Err(reason) => out::unavailable(reason),
                    },
                );
            }
            *result.borrow_mut() = r;
        });
        appearance.performAsCurrentDrawingAppearance(&block);
    }
    out::put_table(&mut t, "renders", result.into_inner());
    t
}

/// The characters `range`'s glyph rectangle in AppKit's screen points.
fn word_screen_rect(view: &View, kit: &ffi::TextKit, range: NSRange) -> NSRect {
    let r = ffi::char_range_rect(kit, range);
    let o = view.text.textContainerOrigin();
    let in_view = NSRect::new(NSPoint::new(r.origin.x + o.x, r.origin.y + o.y), r.size);
    let in_window = view.text.convertRect_toView(in_view, None);
    view.window.convertRectToScreen(in_window)
}

/// Continuous spell checking on, `checkTextInDocument:`, the misspelt
/// word's spelling state polled until set, captured, then cleared.
fn spelling(
    session: &Session<'_>,
    view: &View,
    kit: &ffi::TextKit,
    grab: &dyn Fn(&str) -> Value,
) -> Table {
    let mut t = Table::new();
    let Some(word) = range_of(MISSPELT) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the word is not in the text"),
        );
        return t;
    };
    out::put(
        &mut t,
        "word_screen_xywh",
        rect(word_screen_rect(view, kit, word)),
    );
    view.text.setContinuousSpellCheckingEnabled(true);
    out::put(
        &mut t,
        "isContinuousSpellCheckingEnabled",
        out::boolean(view.text.isContinuousSpellCheckingEnabled()),
    );
    ffi::check_text(&view.text);
    let mut next = Instant::now();
    let mut state = None;
    let found = session.pump_until(SPELL_LIMIT, || {
        if Instant::now() < next {
            return false;
        }
        next = Instant::now().checked_add(SPELL_POLL).unwrap_or(next);
        state = ffi::spelling_state(kit, word.location);
        state.is_some_and(|s| s != 0)
    });
    match (found, state) {
        (Some(after), Some(s)) => {
            out::put(
                &mut t,
                "marked_after_ms",
                out::float(after.as_secs_f64() * 1000.0),
            );
            out::put(&mut t, "spellingState", out::int_isize(s));
        }
        _ => out::put(
            &mut t,
            "marked_after_ms",
            out::unavailable(format!(
                "no spelling state over \"{MISSPELT}\" within {} ms",
                SPELL_LIMIT.as_millis()
            )),
        ),
    }
    session.settle(&view.window, SETTLE_STEPS);
    out::put(&mut t, "capture", grab("spelling"));
    // Run C: the spell checker asked directly, and the word then given the
    // spelling state by hand, so the mark AppKit draws for it is captured
    // even where the continuous check marks nothing (run 51618929382).
    let checker = NSSpellChecker::sharedSpellChecker();
    out::put(
        &mut t,
        "spellChecker_language",
        out::text(checker.language().to_string()),
    );
    let found = checker.checkSpellingOfString_startingAt(&ns(TEXT), 0);
    out::put(
        &mut t,
        "checkSpellingOfString_location_length",
        out::array(vec![
            out::int(i64::try_from(found.location).unwrap_or(i64::MAX)),
            out::int(i64::try_from(found.length).unwrap_or(i64::MAX)),
        ]),
    );
    out::put(
        &mut t,
        "word_location_length",
        out::array(vec![
            out::int(i64::try_from(word.location).unwrap_or(i64::MAX)),
            out::int(i64::try_from(word.length).unwrap_or(i64::MAX)),
        ]),
    );
    view.text
        .setSpellingState_range(NSSpellingState::SpellingFlag.0, word);
    session.settle(&view.window, SETTLE_STEPS);
    out::put(
        &mut t,
        "spellingState_after_set",
        ffi::spelling_state(kit, word.location).map_or_else(|| out::text("none"), out::int_isize),
    );
    out::put(&mut t, "capture_set", grab("spelling-set"));
    view.text.setContinuousSpellCheckingEnabled(false);
    view.text
        .setSpellingState_range(0, NSRange::new(0, TEXT.encode_utf16().count()));
    session.settle(&view.window, SETTLE_STEPS);
    t
}

/// `MARKED` set as marked text at the text's end, the selection after it,
/// read and captured, then unmarked.
fn marked(session: &Session<'_>, view: &View, grab: &dyn Fn(&str) -> Value) -> Table {
    let mut t = Table::new();
    let end = TEXT.encode_utf16().count();
    let len = MARKED.encode_utf16().count();
    view.text.setSelectedRange(NSRange::new(end, 0));
    let _ = view.window.makeFirstResponder(Some(&view.text));
    ffi::set_marked_text(
        &view.text,
        &ns(MARKED),
        NSRange::new(len, 0),
        NSRange::new(NSNotFound.unsigned_abs(), 0),
    );
    session.settle(&view.window, SETTLE_STEPS);
    out::put(
        &mut t,
        "hasMarkedText",
        out::boolean(view.text.hasMarkedText()),
    );
    let m = view.text.markedRange();
    out::put(
        &mut t,
        "markedRange",
        out::array(vec![
            out::int(i64::try_from(m.location).unwrap_or(i64::MAX)),
            out::int(i64::try_from(m.length).unwrap_or(i64::MAX)),
        ]),
    );
    out::put(&mut t, "capture", grab("marked"));
    view.text.unmarkText();
    session.settle(&view.window, SETTLE_STEPS);
    t
}

/// `showFindIndicatorForRange:` over `FOUND`, the region grabbed every
/// `FIND_STEP` for `FIND_LIMIT`; the probe's windows at the first grab.
fn find(
    session: &Session<'_>,
    view: &View,
    dir: &std::path::Path,
    key: &str,
    region: NSRect,
) -> Table {
    let mut t = Table::new();
    let Some(word) = range_of(FOUND) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the word is not in the text"),
        );
        return t;
    };
    if let Ok(kit) = ffi::text_kit(&view.text) {
        out::put(
            &mut t,
            "word_screen_xywh",
            rect(word_screen_rect(view, &kit, word)),
        );
    }
    let start = Instant::now();
    view.text.showFindIndicatorForRange(word);
    let mut frames = Vec::new();
    let mut next = start;
    let mut first = None;
    let mut k = 0u32;
    let _ = session.pump_until(FIND_LIMIT, || {
        if Instant::now() < next {
            return false;
        }
        let at = start.elapsed();
        k = k.saturating_add(1);
        next = start
            .checked_add(FIND_STEP.saturating_mul(k))
            .unwrap_or(next);
        if first.is_none() {
            first = Some(session.own_windows_value());
        }
        let file = match shots::screen_rep(region) {
            Ok(rep) => shots::write_rep(&rep, dir, key, &format!("text-find-{k:03}.png")),
            Err(reason) => out::unavailable(reason),
        };
        let mut f = Table::new();
        out::put(&mut f, "ms", out::float(at.as_secs_f64() * 1000.0));
        out::put(&mut f, "file", file);
        frames.push(Value::Table(f));
        false
    });
    if let Some(windows) = first {
        out::put(&mut t, "windows_at_first_frame", windows);
    }
    out::put(&mut t, "frames", out::array(frames));
    t
}

/// A dictionary of attributes: each key with its value's description.
fn dictionary_value(
    dict: Option<
        Retained<
            objc2_foundation::NSDictionary<objc2_foundation::NSString, objc2::runtime::AnyObject>,
        >,
    >,
) -> Value {
    let Some(dict) = dict else {
        return out::text("nil");
    };
    let mut t = Table::new();
    for key in dict.allKeys().iter() {
        let value = dict
            .objectForKey(&key)
            .map_or_else(|| "nil".to_owned(), |v| ffi::describe(&v));
        out::put(&mut t, &key.to_string(), out::text(value));
    }
    Value::Table(t)
}

fn method_text() -> String {
    format!(
        "per appearance a titled window (\"Text\", content {} from {}, the appearance set) made key, holding +[NSTextView scrollableTextView] framed {} with the string \"{TEXT}\" in systemFontOfSize: {FONT_SIZE}; reads: textContainerInset, textContainerOrigin, the scroll view's borderType, drawsBackground, linkTextAttributes and markedTextAttributes (each key with its value's description), then the text view's layoutManager asked for (which moves a TextKit 2 view to TextKit 1: textLayoutManager_before_reads and _after_layoutManager say which it was) and lineFragmentPadding; every capture is CGWindowListCreateImage of the on-screen windows over the scroll view's screen frame grown by {CAPTURE_MARGIN} pt at nominal resolution, scale 1 (<appearance>/text-<name>.png): rest-plain; then NSLinkAttributeName with NSURL \"{LINK}\" added over the link's characters, rest-link; the cursor warped and a mouse-moved posted at the link's glyph rectangle's centre, {} ms, link-hover; continuousSpellCheckingEnabled YES and checkTextInDocument:, the layout manager's NSSpellingStateAttributeName temporary attribute at \"{MISSPELT}\"'s first character polled every {} ms for at most {} ms (marked_after_ms, spellingState), spelling; then (run C) +[NSSpellChecker sharedSpellChecker] asked directly (language; checkSpellingOfString:startingAt: 0 over the string, its range beside the word's), the word given NSSpellingStateSpellingFlag by hand (setSpellingState:range:), the run loop pumped {SETTLE_STEPS} steps, the state read back (spellingState_after_set), spelling-set; the checking turned off and the state cleared; the selection at the text's end, setMarkedText:\"{MARKED}\" selectedRange:{{6, 0}} replacementRange:{{NSNotFound, 0}} as an input method sends it, marked; unmarkText; the string reset, showFindIndicatorForRange: over \"{FOUND}\" and the region captured every {} ms for {} ms (find_indicator frames: ms after the call and file text-find-NNN.png; the probe's windows at the first frame). Run D adds incremental_match_highlight: +[NSTextFinder drawIncrementalMatchHighlightInRect:] of x 10, y 10, 40 x 20 pt in a transparent 60 x 40 pt 8-bit RGBA bitmap (an NSGraphicsContext of it made current), inside performAsCurrentDrawingAppearance: of the window's effectiveAppearance, at 1 and 2 pixels a point (<appearance>/text-match-highlight-<scale>.png)",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
        point_text(WINDOW_FRAME.origin),
        rect_text(SCROLL_FRAME),
        HOVER_WAIT.as_millis(),
        SPELL_POLL.as_millis(),
        SPELL_LIMIT.as_millis(),
        FIND_STEP.as_millis(),
        FIND_LIMIT.as_millis(),
    )
}
