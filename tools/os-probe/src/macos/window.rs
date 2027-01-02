//! The window pass (`--window`): titled windows without a toolbar, with
//! one in each toolbar style, with each title bar separator style, and two
//! windows in one tab group; per case the traffic lights' frames, the
//! title's view, the title bar's height and every view of the frame view
//! read, and the window captured over a black and a white backdrop
//! ([`super::shots::pair`]) key and then not key.

use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSAppearanceCustomization, NSButton, NSTitlebarSeparatorStyle, NSToolbar, NSToolbarDisplayMode,
    NSToolbarItem, NSWindow, NSWindowButton, NSWindowOrderingMode, NSWindowTabbingMode,
    NSWindowToolbarStyle,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::dialogs::{from_top_left, subviews_value};
use super::shots::{self, Backdrop, PairAt, Session};
use super::{SETTLE_STEPS, ffi, ns, point_text, rect, rect_text};
use crate::out;

/// The window's content frame on the screen, and the other window's that
/// is made key for the not-key captures.
const WINDOW_FRAME: NSRect = NSRect::new(NSPoint::new(120.0, 260.0), NSSize::new(480.0, 280.0));
/// Run D: the other window moved from x 700 to 800, clear of the region the
/// pairs are now taken of (the window's frame grown by `WINDOW_MARGIN`).
const OTHER_FRAME: NSRect = NSRect::new(NSPoint::new(800.0, 40.0), NSSize::new(200.0, 120.0));

/// Run D: how far round the window its pair is captured, in points (run C's
/// 40 pt cut the shadow off).
const WINDOW_MARGIN: f64 = 100.0;

/// The title, and the toolbar's identifier and one item's.
const TITLE: &str = "Window Title";
const TOOLBAR_ID: &str = "NativeThemeOsProbeWindowToolbar";
const ITEM_ID: &str = "item";
const TABBING_ID: &str = "NativeThemeOsProbeWindowTabs";

/// One case: the window's toolbar and separator style, or a tab group.
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    toolbar: Option<(NSWindowToolbarStyle, &'static str)>,
    separator: Option<(NSTitlebarSeparatorStyle, &'static str)>,
    tabs: bool,
    /// Run D: the toolbar's display mode set explicitly (`None`: AppKit's).
    display: Option<(NSToolbarDisplayMode, &'static str)>,
}

const CASES: [Case; 11] = [
    Case {
        name: "plain",
        toolbar: None,
        separator: None,
        tabs: false,
        display: None,
    },
    Case {
        name: "toolbar_unified",
        toolbar: Some((NSWindowToolbarStyle::Unified, "unified")),
        separator: None,
        tabs: false,
        display: None,
    },
    Case {
        name: "toolbar_unified_compact",
        toolbar: Some((NSWindowToolbarStyle::UnifiedCompact, "unifiedCompact")),
        separator: None,
        tabs: false,
        display: None,
    },
    Case {
        name: "toolbar_expanded",
        toolbar: Some((NSWindowToolbarStyle::Expanded, "expanded")),
        separator: None,
        tabs: false,
        display: None,
    },
    Case {
        name: "separator_line",
        toolbar: Some((NSWindowToolbarStyle::Unified, "unified")),
        separator: Some((NSTitlebarSeparatorStyle::Line, "line")),
        tabs: false,
        display: None,
    },
    Case {
        name: "separator_shadow",
        toolbar: Some((NSWindowToolbarStyle::Unified, "unified")),
        separator: Some((NSTitlebarSeparatorStyle::Shadow, "shadow")),
        tabs: false,
        display: None,
    },
    Case {
        name: "tab_group",
        toolbar: None,
        separator: None,
        tabs: true,
        display: None,
    },
    Case {
        name: "toolbar_unified_icon_only",
        toolbar: Some((NSWindowToolbarStyle::Unified, "unified")),
        separator: None,
        tabs: false,
        display: Some((NSToolbarDisplayMode::IconOnly, "iconOnly")),
    },
    Case {
        name: "toolbar_unified_icon_and_label",
        toolbar: Some((NSWindowToolbarStyle::Unified, "unified")),
        separator: None,
        tabs: false,
        display: Some((NSToolbarDisplayMode::IconAndLabel, "iconAndLabel")),
    },
    Case {
        name: "toolbar_expanded_icon_only",
        toolbar: Some((NSWindowToolbarStyle::Expanded, "expanded")),
        separator: None,
        tabs: false,
        display: Some((NSToolbarDisplayMode::IconOnly, "iconOnly")),
    },
    Case {
        name: "toolbar_expanded_icon_and_label",
        toolbar: Some((NSWindowToolbarStyle::Expanded, "expanded")),
        separator: None,
        tabs: false,
        display: Some((NSToolbarDisplayMode::IconAndLabel, "iconAndLabel")),
    },
];

impl Case {
    fn setup(&self) -> String {
        let mut parts = vec![format!("a titled window \"{TITLE}\"")];
        if let Some((_, style)) = self.toolbar {
            parts.push(format!(
                "an NSToolbar with one item (a push button \"Item\") and toolbarStyle {style}"
            ));
        }
        if let Some((_, mode)) = self.display {
            parts.push(format!("the toolbar's displayMode set to {mode}"));
        }
        if let Some((_, style)) = self.separator {
            parts.push(format!("titlebarSeparatorStyle {style}"));
        }
        if self.tabs {
            parts.push(format!(
                "tabbingMode preferred, tabbingIdentifier {TABBING_ID}, a second such window \"Second Tab\" added with addTabbedWindow:ordered: above, the first selected"
            ));
        }
        parts.join(", ")
    }
}

/// `[macos.window]`.
pub(super) fn window_table(session: &Session<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let mtm = session.mtm;
    let backdrop = match Backdrop::new(mtm) {
        Ok(b) => b,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let other = match ffi::titled_window(mtm, OTHER_FRAME) {
        Ok(w) => w,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    other.setTitle(&ns("Other"));
    for (key, name, appearance) in shots::appearances() {
        let Some(appearance) = appearance else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        let dir = session.out_dir.join(key);
        let mut per = Table::new();
        for case in CASES {
            let mut c = Table::new();
            out::put(&mut c, "setup", out::text(case.setup()));
            match build(session, case) {
                Ok(built) => {
                    for w in built.windows() {
                        w.setAppearance(Some(&appearance));
                    }
                    let window = &built.window;
                    session.present(window, &mut c);
                    session.settle(window, SETTLE_STEPS);
                    for (state, key_window) in [("key", true), ("not_key", false)] {
                        let mut s = Table::new();
                        if !key_window {
                            other.setAppearance(Some(&appearance));
                            let mut o = Table::new();
                            session.present(&other, &mut o);
                            session.settle(window, SETTLE_STEPS);
                            out::put_table(&mut s, "other_present", o);
                        }
                        session.header(&mut s, window);
                        out::put(&mut s, "isMainWindow", out::boolean(window.isMainWindow()));
                        out::put_table(&mut s, "reads", reads(window));
                        if let Some(group) = window.tabGroup() {
                            out::put_table(&mut s, "tab_group", tab_group(&group));
                        }
                        out::put_table(
                            &mut s,
                            "capture",
                            shots::pair_with_margin(
                                session.primary_height,
                                &backdrop,
                                &PairAt {
                                    frame: window.frame(),
                                    below: Some(window.windowNumber()),
                                    level: window.level(),
                                    dir: &dir,
                                    rel: key,
                                    stem: &format!("window-{}-{state}", case.name),
                                },
                                WINDOW_MARGIN,
                            ),
                        );
                        out::put_table(&mut c, state, s);
                    }
                    other.orderOut(None);
                    for w in built.windows() {
                        w.orderOut(None);
                        w.close();
                    }
                }
                Err(reason) => out::put(&mut c, "error", out::unavailable(reason)),
            }
            out::put_table(&mut per, case.name, c);
        }
        out::put_table(&mut t, key, per);
    }
    other.close();
    t
}

/// A case's windows and the toolbar's delegate, which the toolbar does not
/// retain.
struct Built {
    window: Retained<NSWindow>,
    second: Option<Retained<NSWindow>>,
    _delegate: Option<Retained<ffi::ToolbarDelegate>>,
}

impl Built {
    fn windows(&self) -> Vec<&NSWindow> {
        let mut v: Vec<&NSWindow> = vec![&self.window];
        if let Some(s) = &self.second {
            v.push(s);
        }
        v
    }
}

fn build(session: &Session<'_>, case: Case) -> Result<Built, String> {
    let mtm = session.mtm;
    let window = ffi::titled_window(mtm, WINDOW_FRAME)?;
    window.setTitle(&ns(TITLE));
    let mut delegate = None;
    if let Some((style, _)) = case.toolbar {
        let button = ffi::standard_button(mtm, &ns("Item"));
        button.sizeToFit();
        let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), &ns(ITEM_ID));
        item.setAutovalidates(false);
        item.setEnabled(true);
        let view: &objc2_app_kit::NSView = &button;
        item.setView(Some(view));
        let d = ffi::ToolbarDelegate::new(mtm, vec![item]);
        let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(TOOLBAR_ID));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*d)));
        if let Some((mode, _)) = case.display {
            toolbar.setDisplayMode(mode);
        }
        window.setToolbar(Some(&toolbar));
        window.setToolbarStyle(style);
        delegate = Some(d);
    }
    if let Some((style, _)) = case.separator {
        window.setTitlebarSeparatorStyle(style);
    }
    let mut second = None;
    if case.tabs {
        window.setTabbingMode(NSWindowTabbingMode::Preferred);
        window.setTabbingIdentifier(&ns(TABBING_ID));
        let s = ffi::titled_window(mtm, WINDOW_FRAME)?;
        s.setTitle(&ns("Second Tab"));
        s.setTabbingMode(NSWindowTabbingMode::Preferred);
        s.setTabbingIdentifier(&ns(TABBING_ID));
        window.makeKeyAndOrderFront(None);
        window.addTabbedWindow_ordered(&s, NSWindowOrderingMode::Above);
        second = Some(s);
    }
    Ok(Built {
        window,
        second,
        _delegate: delegate,
    })
}

/// The window's frame, content layout rectangle, title bar height, the
/// three standard buttons and every view of its frame view.
pub(super) fn reads(window: &NSWindow) -> Table {
    let mut t = Table::new();
    let frame = window.frame();
    let layout = window.contentLayoutRect();
    out::put(&mut t, "frame_xywh", rect(frame));
    out::put(&mut t, "contentLayoutRect_xywh", rect(layout));
    out::put(
        &mut t,
        "titlebar_height",
        out::float(frame.size.height - (layout.origin.y + layout.size.height)),
    );
    if let Some(content) = window.contentView() {
        out::put(&mut t, "contentView_frame_xywh", rect(content.frame()));
    }
    out::put(
        &mut t,
        "toolbarStyle_raw",
        out::int_isize(window.toolbarStyle().0),
    );
    out::put(
        &mut t,
        "titlebarSeparatorStyle_raw",
        out::int_isize(window.titlebarSeparatorStyle().0),
    );
    out::put(&mut t, "hasShadow", out::boolean(window.hasShadow()));
    if let Some(toolbar) = window.toolbar() {
        out::put(
            &mut t,
            "toolbar_displayMode_raw",
            out::int(i64::try_from(toolbar.displayMode().0).unwrap_or(i64::MAX)),
        );
    }
    for (name, which) in [
        ("close", NSWindowButton::CloseButton),
        ("miniaturize", NSWindowButton::MiniaturizeButton),
        ("zoom", NSWindowButton::ZoomButton),
    ] {
        out::put(
            &mut t,
            &format!("{name}_button_from_top_left_xywh"),
            window.standardWindowButton(which).map_or_else(
                || out::unavailable("standardWindowButton: is nil"),
                |b: Retained<NSButton>| rect(from_top_left(&b, window)),
            ),
        );
    }
    out::put(&mut t, "subviews", subviews_value(window));
    t
}

/// The tab group's windows, the selected one and whether its bar shows.
fn tab_group(group: &objc2_app_kit::NSWindowTabGroup) -> Table {
    let mut t = Table::new();
    let windows: Vec<Value> = group
        .windows()
        .iter()
        .map(|w| out::text(w.title().to_string()))
        .collect();
    out::put(&mut t, "windows", out::array(windows));
    out::put(
        &mut t,
        "isTabBarVisible",
        out::boolean(group.isTabBarVisible()),
    );
    out::put(
        &mut t,
        "selectedWindow",
        group
            .selectedWindow()
            .map_or_else(|| out::text("nil"), |w| out::text(w.title().to_string())),
    );
    t
}

fn method_text() -> String {
    format!(
        "per appearance and case a titled window (content {} from {}, the appearance set; the case's setup) made key and the run loop pumped {SETTLE_STEPS} steps; key: read and captured; not_key: a second titled window (\"Other\", content {} from {}) made key, then the first read and captured again; reads: the frame, contentLayoutRect, titlebar_height (the frame's height less the content layout rectangle's top), the content view's frame, toolbarStyle, titlebarSeparatorStyle, hasShadow, standardWindowButton: close, miniaturize and zoom frames from the window frame's top left, every view under the window's frame view (class, frame from the top left; the title is the text field holding the title), the tab group's windows, selected window and isTabBarVisible; capture: {}. Run D: the pair's region is the window's frame grown by {WINDOW_MARGIN} pt (not 40), the other window moved to x 800; the toolbar's displayMode read (toolbar_displayMode_raw); the cases toolbar_unified_icon_only, toolbar_unified_icon_and_label, toolbar_expanded_icon_only and toolbar_expanded_icon_and_label set the toolbar's displayMode (setDisplayMode:, before setToolbar:)",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
        point_text(WINDOW_FRAME.origin),
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), OTHER_FRAME.size)),
        point_text(OTHER_FRAME.origin),
        shots::pair_text(),
    )
}
