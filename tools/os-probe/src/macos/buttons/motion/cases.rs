//! The motion cases (`--button-pass --remaining motion-…`): the changes of
//! the controls the motion pass leaves out, recorded as that pass records
//! its own ([`timeline`]), one group of controls a process: text fields, a
//! tab view and a toolbar button (`motion-fields`), lists and a menu
//! (`motion-lists`), a slider and a progress bar (`motion-slider`), scrollers
//! (`motion-scrollers`), a tool tip (`motion-tooltip`) and the title bar's
//! buttons (`motion-caption`). Every recording begins before the first
//! change and holds each change twice.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Instant;

use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearanceCustomization, NSBezelStyle, NSBox, NSButton, NSButtonType, NSComboBox, NSControl,
    NSControlSize, NSMenu, NSMenuItem, NSPopUpButton, NSProgressIndicator,
    NSProgressIndicatorStyle, NSScreen, NSScrollerPart, NSScrollerStyle, NSSlider, NSTabView,
    NSTabViewItem, NSTableView, NSTableViewStyle, NSTextField, NSTextView, NSView, NSWindow,
    NSWindowButton,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::{CROP_MARGIN, KEY_ESCAPE, TICKER_FRAME, WINDOW_FRAME, union};
use crate::macos::buttons::controls::{
    scroll_in, scroll_to_middle, tab_rects, toolbar_with_button,
};
use crate::macos::buttons::interaction::keys::{list_menus, window_numbers};
use crate::macos::buttons::interaction::{list_in, quartz_in, row_point};
use crate::macos::buttons::remaining::appearance;
use crate::macos::buttons::timeline::{
    self, Action, Post, Posted, Recording, action, click, drag_line, grown, key, post,
    quartz_centre, screen_frame,
};
use crate::macos::buttons::{Parking, Pass, park_text};
use crate::macos::{APPEARANCES, SETTLE_STEPS, control_common, ffi, ns, rect_text, state_value};
use crate::out;

const TOOLBAR_ID: &str = "NativeThemeOsProbeMotionCases";
const TABS: [&str; 3] = ["One", "Two", "Three"];
const MENU_ITEMS: u8 = 3;

/// How far a pressed knob is dragged, in points.
const DRAG: f64 = 40.0;

/// How far round its button the tool tip's recording is cut.
const TIP_MARGIN: f64 = 60.0;

/// One recording and its key.
type Take = (&'static str, Recording<'static>);

/// A case's recordings for an appearance's key, the cursor's rest at a point
/// (Quartz's); it owns what they use.
type Takes = Box<dyn Fn(&Pass<'_>, &str, NSPoint) -> Result<Vec<Take>, String>>;

/// `[macos.button_pass.remaining]`, case `case`: per appearance each
/// recording, as `timeline::record` writes it.
pub(in crate::macos::buttons) fn motion_case_table(pass: &Pass<'_>, case: &str) -> Table {
    let mut t = Table::new();
    let window = match ffi::titled_window(pass.mtm, WINDOW_FRAME) {
        Ok(window) => window,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    window.setTitle(&ns(""));
    let Some(content) = window.contentView() else {
        out::put(&mut t, "error", out::unavailable("no content view"));
        return t;
    };
    let (what, takes) = match case {
        "motion-fields" => (FIELDS, fields(pass, &window, &content)),
        "motion-lists" => (LISTS, lists(pass, &content)),
        "motion-slider" => (SLIDER, slider(pass, &content)),
        "motion-scrollers" => (SCROLLERS, scrollers(pass, &content)),
        "motion-tooltip" => (TOOLTIP, tooltip(pass, &content)),
        "motion-caption" => (CAPTION, caption(&window)),
        other => ("", Err(format!("no motion case is named {other}"))),
    };
    out::put(
        &mut t,
        "method",
        out::text(format!("{}{what}", method_text())),
    );
    let takes = match takes {
        Ok(takes) => takes,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let ticker = timeline::ticker(pass, &content, TICKER_FRAME);
    let _ = pass.present(&window, &mut t);
    let scale = NSScreen::mainScreen(pass.mtm).map(|s| s.backingScaleFactor());
    out::put(
        &mut t,
        "mainScreen_backingScaleFactor",
        scale.map_or_else(|| out::unavailable("mainScreen is nil"), out::float),
    );
    for (key, _) in APPEARANCES {
        let recorded = recorded(pass, &window, &ticker, scale, &takes, key);
        match recorded {
            Ok(per) => out::put_table(&mut t, key, per),
            Err(reason) => {
                let mut per = Table::new();
                out::put(&mut per, "error", out::unavailable(reason));
                out::put_table(&mut t, key, per);
            }
        }
    }
    window.setAppearance(None);
    window.orderOut(None);
    window.close();
    t
}

/// The recordings of `takes` under the appearance `key`.
fn recorded(
    pass: &Pass<'_>,
    window: &NSWindow,
    ticker: &Retained<NSBox>,
    scale: Option<f64>,
    takes: &Takes,
    key: &str,
) -> Result<Table, String> {
    window.setAppearance(Some(&*appearance(key)?));
    pass.settle(window, SETTLE_STEPS);
    let mut per = Table::new();
    out::put_table(&mut per, "cursor", pass.park(window, Parking::Motion));
    let park = pass.park_quartz(window, Parking::Motion)?;
    for (name, rec) in takes(pass, key, park)? {
        let _ = window.makeFirstResponder(None);
        pass.settle(window, SETTLE_STEPS);
        let r = timeline::record(pass, window, ticker, scale, pass.out_dir, rec);
        out::put_table(&mut per, name, r);
    }
    Ok(per)
}

/// The recording `name` of `view`, cut to `crop`.
fn take(
    key: &str,
    name: &'static str,
    view: &NSView,
    crop: NSRect,
    seconds: u32,
    actions: Vec<Action<'static>>,
    posts: Vec<Post>,
) -> Take {
    (
        name,
        Recording {
            stem: format!("{key}/{name}"),
            crop,
            seconds,
            cursor: false,
            actions,
            posts,
            sample: Some(objc2::Message::retain(view)),
            sample_cursor: false,
        },
    )
}

/// When each of a recording's two rounds begins, in milliseconds.
const ROUNDS: [u64; 2] = [2000, 6500];

/// Twice, from each of `ROUNDS`: onto `at`, held from 1 to 1.6 s later, off
/// it at 3 s.
fn visits(at: NSPoint, park: NSPoint) -> Vec<Post> {
    let mut posts = Vec::new();
    for start in ROUNDS {
        posts.push(post(start, "move in", Posted::Move(at)));
        click(
            &mut posts,
            start.saturating_add(1000),
            600,
            at,
            "held press",
        );
        posts.push(post(
            start.saturating_add(3000),
            "move out",
            Posted::Move(park),
        ));
    }
    posts
}

/// Twice, there and back: onto the knob at `at`, held from 1 s later,
/// dragged by `by` between 1.6 and 2 s, let go at 2.6 s, off it at 3.5 s.
fn drags(at: NSPoint, by: (f64, f64), park: NSPoint) -> Vec<Post> {
    let to = NSPoint::new(at.x + by.0, at.y + by.1);
    let mut posts = Vec::new();
    for (start, (from, to)) in ROUNDS.into_iter().zip([(at, to), (to, at)]) {
        let after = |ms: u64| start.saturating_add(ms);
        posts.push(post(start, "move in", Posted::Move(from)));
        posts.push(post(after(1000), "press", Posted::Down(from)));
        drag_line(&mut posts, after(1600), after(2000), from, to, "drag");
        posts.push(post(after(2600), "release", Posted::Up(to)));
        posts.push(post(after(3500), "move out", Posted::Move(park)));
    }
    posts
}

/// The window's first responder resigned 3.5 s into each round.
fn blurs(window: &Retained<NSWindow>) -> Vec<Action<'static>> {
    ROUNDS
        .into_iter()
        .map(|start| {
            let window = window.clone();
            action(
                start.saturating_add(3500),
                "makeFirstResponder nil",
                move || out::boolean(window.makeFirstResponder(None)),
            )
        })
        .collect()
}

/// `control`, regular, sized to fit at `origin` in `content`, `width` wide.
fn place(control: &NSControl, content: &NSView, origin: NSPoint, width: f64) {
    control_common(control, NSControlSize::Regular);
    control.sizeToFit();
    control.setFrameSize(NSSize::new(width, control.frame().size.height));
    control.setFrameOrigin(origin);
    content.addSubview(control);
}

// ── Fields, a tab view and a toolbar button ─────────────────────────────────

const FIELDS: &str = ". The controls: text-field, an editable bezeled NSTextField; combo-box, an editable NSComboBox of two items, clicked in its text; text-view, NSTextView's scrollableTextView; popup, an NSPopUpButton, a click in place of the held press and Escape 1.2 s after it; tabs, an NSTabView, tab Two clicked at 3 s, One at 4.5 s, Two at 6 s, One at 7.5 s, each press held 300 ms, the cursor on Two from 2 s; toolbar-button, an NSButton (bezel style toolbar) as a toolbar item's view. makeFirstResponder: nil 3.5 s into each round of the text controls";

fn fields(pass: &Pass<'_>, window: &Retained<NSWindow>, content: &NSView) -> Result<Takes, String> {
    let mtm = pass.mtm;
    let field = NSTextField::new(mtm);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns("Text"));
    place(&field, content, NSPoint::new(20.0, 250.0), 160.0);
    let combo = NSComboBox::new(mtm);
    for item in ["Option", "Other"] {
        ffi::combo_add_item(&combo, &ns(item));
    }
    combo.setStringValue(&ns("Option"));
    place(&combo, content, NSPoint::new(20.0, 200.0), 160.0);
    let popup = NSPopUpButton::new(mtm);
    for item in ["Option", "Other"] {
        popup.addItemWithTitle(&ns(item));
    }
    place(&popup, content, NSPoint::new(20.0, 150.0), 160.0);
    let area = NSTextView::scrollableTextView(mtm);
    area.setFrame(NSRect::new(
        NSPoint::new(210.0, 200.0),
        NSSize::new(120.0, 72.0),
    ));
    content.addSubview(&area);
    let tabs = NSTabView::new(mtm);
    tabs.setFrame(NSRect::new(
        NSPoint::new(320.0, 50.0),
        NSSize::new(190.0, 120.0),
    ));
    for label in TABS {
        let item = NSTabViewItem::new();
        item.setLabel(&ns(label));
        tabs.addTabViewItem(&item);
    }
    tabs.selectTabViewItemAtIndex(0);
    content.addSubview(&tabs);
    let (button, delegate) = toolbar_with_button(mtm, window, TOOLBAR_ID);
    let window = window.clone();
    Ok(Box::new(move |pass, appearance, park| {
        let _ = &delegate;
        let mut list = Vec::new();
        let text: [(&'static str, &NSView); 3] = [
            ("text-field", &field),
            ("combo-box", &combo),
            ("text-view", &area),
        ];
        for (name, view) in text {
            let frame = screen_frame(view);
            let at = timeline::quartz_at(pass, view, 30.0, frame.size.height / 2.0);
            list.push(take(
                appearance,
                name,
                view,
                grown(frame, CROP_MARGIN),
                12,
                blurs(&window),
                visits(at, park),
            ));
        }

        let at = quartz_centre(pass, &popup);
        let mut posts = Vec::new();
        for start in ROUNDS {
            posts.push(post(start, "move in", Posted::Move(at)));
            click(&mut posts, start.saturating_add(1000), 100, at, "click");
            key(&mut posts, start.saturating_add(2200), KEY_ESCAPE, "Escape");
            posts.push(post(
                start.saturating_add(3000),
                "move out",
                Posted::Move(park),
            ));
        }
        list.push(take(
            appearance,
            "popup",
            &popup,
            grown(screen_frame(&popup), CROP_MARGIN),
            11,
            Vec::new(),
            posts,
        ));

        let rects = tab_rects(&tabs);
        let tab = |i: usize| {
            let r = rects
                .get(i)
                .copied()
                .flatten()
                .ok_or_else(|| format!("tab {i} has no rect"))?;
            Ok::<NSPoint, String>(quartz_in(
                pass,
                &tabs,
                NSPoint::new(
                    r.origin.x + r.size.width / 2.0,
                    r.origin.y + r.size.height / 2.0,
                ),
            ))
        };
        let (one, two) = (tab(0)?, tab(1)?);
        let mut posts = vec![post(2000, "move onto Two", Posted::Move(two))];
        for (at_ms, at, label) in [
            (3000, two, "Two"),
            (4500, one, "One"),
            (6000, two, "Two"),
            (7500, one, "One"),
        ] {
            click(&mut posts, at_ms, 300, at, label);
        }
        posts.push(post(9000, "move out", Posted::Move(park)));
        list.push(take(
            appearance,
            "tabs",
            &tabs,
            grown(screen_frame(&tabs), CROP_MARGIN),
            11,
            Vec::new(),
            posts,
        ));

        list.push(take(
            appearance,
            "toolbar-button",
            &button,
            grown(screen_frame(&button), CROP_MARGIN),
            11,
            Vec::new(),
            visits(quartz_centre(pass, &button), park),
        ));
        Ok(list)
    }))
}

// ── Lists and a menu ────────────────────────────────────────────────────────

const LISTS: &str = ". The lists: header, a click-and-hold on the one column's header (title \"Name\") of a view-based NSTableView; rows, in that table, and source-list, in one of NSTableViewStyleSourceList without a header: the cursor onto row 1 at 2 s, then row 1, row 3, row 1 and row 3 pressed for 600 ms at 3, 4.5, 6 and 7.5 s, the cursor off at 9 s, the selection cleared and makeFirstResponder: nil at 9.5 s; menu, an NSMenu of three items popped up (popUpMenuPositioningItem:atLocation:inView:) at 2.5 and 7 s, the cursor onto items 1, 2, 3 and 1 from 0.8 s later, 0.6 s apart, then Escape 3.2 s after the first popUp and a click on item 1 as long after the second";

/// Where the menu's top left is put in the content view.
const MENU_AT: NSPoint = NSPoint::new(20.0, 110.0);

fn lists(pass: &Pass<'_>, content: &NSView) -> Result<Takes, String> {
    let mtm = pass.mtm;
    let size = NSSize::new(200.0, 150.0);
    let (table, source) = list_in(
        pass,
        content,
        NSRect::new(NSPoint::new(20.0, 130.0), size),
        None,
    );
    let header = NSTableView::new(mtm)
        .headerView()
        .ok_or("a new NSTableView has no header view")?;
    table.setHeaderView(Some(&header));
    if let Some(column) = table.tableColumns().iter().next() {
        column.setTitle(&ns("Name"));
    }
    if let Some(scroll) = table.enclosingScrollView() {
        scroll.tile();
    }
    let (sidebar, sidebar_source) = list_in(
        pass,
        content,
        NSRect::new(NSPoint::new(270.0, 130.0), size),
        Some(NSTableViewStyle::SourceList),
    );
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
    menu.setAutoenablesItems(false);
    for i in 1..=MENU_ITEMS {
        let item = NSMenuItem::new(mtm);
        item.setTitle(&ns(&format!("Item {i}")));
        item.setEnabled(true);
        menu.addItem(&item);
    }
    let content = objc2::Message::retain(content);
    Ok(Box::new(move |pass, appearance, park| {
        let _ = (&source, &sidebar_source);
        let mut list = Vec::new();
        let title = header.headerRectOfColumn(0);
        let at = quartz_in(
            pass,
            &header,
            NSPoint::new(
                title.origin.x + title.size.width / 2.0,
                title.origin.y + title.size.height / 2.0,
            ),
        );
        list.push(take(
            appearance,
            "header",
            &header,
            grown(screen_frame(&header), CROP_MARGIN),
            11,
            Vec::new(),
            visits(at, park),
        ));
        for (name, table) in [("rows", &table), ("source-list", &sidebar)] {
            table.scrollRowToVisible(0);
            let scroll = table
                .enclosingScrollView()
                .ok_or("the table has no scroll view")?;
            let (first, other) = (row_point(pass, table, 1), row_point(pass, table, 3));
            let mut posts = vec![post(2000, "move onto row 1", Posted::Move(first))];
            for (at_ms, at, label) in [
                (3000, first, "row 1"),
                (4500, other, "row 3"),
                (6000, first, "row 1"),
                (7500, other, "row 3"),
            ] {
                click(&mut posts, at_ms, 600, at, label);
            }
            posts.push(post(9000, "move out", Posted::Move(park)));
            let cleared = table.clone();
            let clear = action(9500, "selection cleared, first responder nil", move || {
                cleared.selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
                cleared.window().map_or_else(
                    || out::unavailable("the table is in no window"),
                    |w| out::boolean(w.makeFirstResponder(None)),
                )
            });
            list.push(take(
                appearance,
                name,
                &scroll,
                grown(screen_frame(&scroll), CROP_MARGIN),
                11,
                vec![clear],
                posts,
            ));
        }

        let size = menu.size();
        if size.height <= 0.0 {
            return Err(format!("the menu's size reads {size:?}"));
        }
        let frame = content
            .window()
            .ok_or("the content view is in no window")?
            .convertRectToScreen(content.convertRect_toView(
                NSRect::new(NSPoint::new(MENU_AT.x, MENU_AT.y - size.height), size),
                None,
            ));
        let item = |i: f64| {
            pass.quartz(NSPoint::new(
                frame.origin.x + frame.size.width / 2.0,
                frame.origin.y + frame.size.height * (1.0 - (i - 0.5) / f64::from(MENU_ITEMS)),
            ))
        };
        let mut posts = vec![post(2000, "move off the menu", Posted::Move(park))];
        let mut actions = Vec::new();
        for (start, clicked) in [(2500_u64, false), (7000, true)] {
            let after = |ms: u64| start.saturating_add(ms);
            let (menu, content) = (menu.clone(), content.clone());
            actions.push(action(start, "popUp", move || {
                out::boolean(menu.popUpMenuPositioningItem_atLocation_inView(
                    None,
                    MENU_AT,
                    Some(&content),
                ))
            }));
            for (at_ms, i) in [(800, 1.0), (1400, 2.0), (2000, 3.0), (2600, 1.0)] {
                posts.push(post(
                    after(at_ms),
                    &format!("move onto item {i}"),
                    Posted::Move(item(i)),
                ));
            }
            if clicked {
                click(&mut posts, after(3200), 60, item(1.0), "item 1");
            } else {
                key(&mut posts, after(3200), KEY_ESCAPE, "Escape");
                posts.push(post(after(4000), "move off the menu", Posted::Move(park)));
            }
        }
        list.push(take(
            appearance,
            "menu",
            &content,
            grown(frame, CROP_MARGIN),
            12,
            actions,
            posts,
        ));
        Ok(list)
    }))
}

// ── A slider and a progress bar ─────────────────────────────────────────────

const SLIDER: &str = ". slider-press: an NSSlider, 0 to 100 at 50, its knob in place of the held press pressed, held, dragged to the right, let go, and in the second round back; slider-value: its value set (setDoubleValue:) to 20, 80, 20, 80 and 50 at 2, 3.5, 5, 6.5 and 8 s; progress-value: a determinate NSProgressIndicator bar, 0 to 100 at 20, set to 80, 20, 80 and 20 at 3, 5, 7 and 9 s";

fn slider(pass: &Pass<'_>, content: &NSView) -> Result<Takes, String> {
    let mtm = pass.mtm;
    let slider = NSSlider::new(mtm);
    slider.setMinValue(0.0);
    slider.setMaxValue(100.0);
    slider.setDoubleValue(50.0);
    place(&slider, content, NSPoint::new(20.0, 230.0), 200.0);
    let bar = NSProgressIndicator::initWithFrame(
        NSProgressIndicator::alloc(mtm),
        NSRect::new(NSPoint::new(20.0, 150.0), NSSize::new(200.0, 20.0)),
    );
    bar.setStyle(NSProgressIndicatorStyle::Bar);
    bar.setIndeterminate(false);
    bar.setMinValue(0.0);
    bar.setMaxValue(100.0);
    bar.setDoubleValue(20.0);
    content.addSubview(&bar);
    Ok(Box::new(move |pass, appearance, park| {
        let crop = grown(screen_frame(&slider), CROP_MARGIN);
        let press = take(
            appearance,
            "slider-press",
            &slider,
            crop,
            12,
            Vec::new(),
            drags(quartz_centre(pass, &slider), (DRAG, 0.0), park),
        );
        let values = [
            (2000, 20.0),
            (3500, 80.0),
            (5000, 20.0),
            (6500, 80.0),
            (8000, 50.0),
        ]
        .into_iter()
        .map(|(at_ms, value)| {
            let slider = slider.clone();
            action(at_ms, &format!("setDoubleValue {value}"), move || {
                slider.setDoubleValue(value);
                out::float(slider.doubleValue())
            })
        })
        .collect();
        let value = take(
            appearance,
            "slider-value",
            &slider,
            crop,
            10,
            values,
            Vec::new(),
        );
        let steps = [(3000, 80.0), (5000, 20.0), (7000, 80.0), (9000, 20.0)]
            .into_iter()
            .map(|(at_ms, value)| {
                let bar = bar.clone();
                action(at_ms, &format!("setDoubleValue {value}"), move || {
                    bar.setDoubleValue(value);
                    out::float(bar.doubleValue())
                })
            })
            .collect();
        let progress = take(
            appearance,
            "progress-value",
            &bar,
            grown(screen_frame(&bar), CROP_MARGIN),
            11,
            steps,
            Vec::new(),
        );
        Ok(vec![press, value, progress])
    }))
}

// ── Scrollers ───────────────────────────────────────────────────────────────

const SCROLLERS: &str = ". legacy: a scroll view's vertical NSScroller of NSScrollerStyleLegacy, its knob in place of the held press pressed, held, dragged down, let go, and in the second round back; overlay: one of NSScrollerStyleOverlay, twice, from 2 and 9 s: the cursor over the content, three lines of the wheel 0.5 s later (the scroller comes and goes), three more at 3.5 s, the cursor onto the scroller at 3.8 s and off the view at 5.3 s. Both styles set again before each appearance's recordings; scrollerStyle and the scroller's alphaValue read at 0 s";

/// When a scroll's lines of the wheel are posted, in milliseconds.
const WHEEL_LINES_MS: [u64; 3] = [0, 50, 100];

fn scrollers(pass: &Pass<'_>, content: &NSView) -> Result<Takes, String> {
    let views = [
        ("legacy", NSScrollerStyle::Legacy, 20.0),
        ("overlay", NSScrollerStyle::Overlay, 260.0),
    ]
    .map(|(name, style, x)| {
        let scroll = scroll_in(
            pass.mtm,
            NSRect::new(NSPoint::new(x, 80.0), NSSize::new(200.0, 180.0)),
            style,
        );
        content.addSubview(&scroll);
        (name, style, scroll)
    });
    Ok(Box::new(move |pass, appearance, park| {
        let mut list = Vec::new();
        for (name, style, scroll) in &views {
            scroll.setScrollerStyle(*style);
            scroll.tile();
            scroll_to_middle(scroll);
            let scroller = scroll
                .verticalScroller()
                .ok_or("the scroll view has no vertical scroller")?;
            let knob = scroller.rectForPart(NSScrollerPart::Knob);
            let at = quartz_in(
                pass,
                &scroller,
                NSPoint::new(
                    knob.origin.x + knob.size.width / 2.0,
                    knob.origin.y + knob.size.height / 2.0,
                ),
            );
            let (seconds, posts) = if *style == NSScrollerStyle::Legacy {
                (12, drags(at, (0.0, DRAG), park))
            } else {
                let middle = quartz_centre(pass, scroll);
                let mut posts = Vec::new();
                for start in [2000_u64, 9000] {
                    let after = |ms: u64| start.saturating_add(ms);
                    posts.push(post(start, "move over the content", Posted::Move(middle)));
                    for (from, lines) in [(500, -1), (3500, 1)] {
                        for gap in WHEEL_LINES_MS {
                            let at_ms = after(from).saturating_add(gap);
                            posts.push(post(at_ms, "wheel", Posted::Wheel(lines)));
                        }
                    }
                    posts.push(post(
                        after(3800),
                        "move onto the scroller",
                        Posted::Move(at),
                    ));
                    posts.push(post(after(5300), "move out", Posted::Move(park)));
                }
                (17, posts)
            };
            let read = {
                let scroll = scroll.clone();
                let scroller = scroller.clone();
                action(0, "scrollerStyle, alphaValue", move || {
                    out::array(vec![
                        out::int_isize(scroll.scrollerStyle().0),
                        out::float(scroller.alphaValue()),
                    ])
                })
            };
            list.push(take(
                appearance,
                name,
                &scroller,
                grown(screen_frame(scroll), CROP_MARGIN),
                seconds,
                vec![read],
                posts,
            ));
        }
        Ok(list)
    }))
}

// ── A tool tip ──────────────────────────────────────────────────────────────

const TOOLTIP: &str = ". tool-tip: a push button with the tool tip \"Tip\", the cursor onto it at 2 and 11 s and off it 5 s later; the action `windows listed` ends a second thread started at 0 s by the action `listing begun`, which lists the process's windows that were not on the screen then every 5 ms: [ms since that action began, number@alpha] at each change";

/// The thread that lists the tip's window, and what ends it.
type Listing = (Arc<AtomicBool>, JoinHandle<Vec<Value>>);

fn tooltip(pass: &Pass<'_>, content: &NSView) -> Result<Takes, String> {
    let button = NSButton::new(pass.mtm);
    button.setButtonType(NSButtonType::MomentaryPushIn);
    button.setBezelStyle(NSBezelStyle::Push);
    button.setTitle(&ns("Button"));
    button.setState(state_value(false));
    button.setToolTip(Some(&ns("Tip")));
    place(&button, content, NSPoint::new(200.0, 180.0), 100.0);
    Ok(Box::new(move |pass, appearance, park| {
        let at = quartz_centre(pass, &button);
        let mut posts = Vec::new();
        for start in [2000_u64, 11_000] {
            posts.push(post(start, "move in", Posted::Move(at)));
            posts.push(post(
                start.saturating_add(5000),
                "move out",
                Posted::Move(park),
            ));
        }
        let listing = std::rc::Rc::new(RefCell::new(None::<Listing>));
        let begun = listing.clone();
        let actions = vec![
            action(0, "listing begun", move || match window_numbers() {
                Ok(base) => {
                    let ended = Arc::new(AtomicBool::new(false));
                    let thread = list_menus(base, Instant::now(), &ended);
                    *begun.borrow_mut() = Some((ended, thread));
                    out::text("done")
                }
                Err(reason) => out::unavailable(reason),
            }),
            action(18_000, "windows listed", move || {
                let Some((ended, thread)) = listing.borrow_mut().take() else {
                    return out::unavailable("the listing did not begin");
                };
                ended.store(true, Ordering::Release);
                thread.join().map_or_else(
                    |_| out::unavailable("the listing thread panicked"),
                    out::array,
                )
            }),
        ];
        Ok(vec![take(
            appearance,
            "tool-tip",
            &button,
            grown(screen_frame(&button), TIP_MARGIN),
            19,
            actions,
            posts,
        )])
    }))
}

// ── The title bar's buttons ─────────────────────────────────────────────────

const CAPTION: &str = ". The window's own close, minimise and zoom buttons (standardWindowButton:): group, the cursor onto the middle one at 2 and 6 s and off it 2.5 s later, each button drawn with cacheDisplayInRect:toBitmapImageRep: at 2 pixels a point at 1 s (rest) and 3.5 s (hover; <appearance>/caption-<button>-<state>-2x.png); held-close and held-minimise, the cursor onto the button at 2 s, pressed at 3 s, dragged off it at 4 s, back onto it at 5 s, off it at 6 s and let go there at 6.5 s, so that it does nothing (read at 7.5 s: isVisible, isMiniaturized). The zoom button is not held: it opens a menu";

const CAPTION_SCALE: f64 = 2.0;

fn caption(window: &Retained<NSWindow>) -> Result<Takes, String> {
    let button = |which: NSWindowButton| {
        window
            .standardWindowButton(which)
            .ok_or_else(|| "standardWindowButton: is nil".to_owned())
    };
    let buttons = [
        ("close", button(NSWindowButton::CloseButton)?),
        ("minimise", button(NSWindowButton::MiniaturizeButton)?),
        ("zoom", button(NSWindowButton::ZoomButton)?),
    ];
    let window = window.clone();
    Ok(Box::new(move |pass, appearance, park| {
        let [(_, close), (_, minimise), (_, zoom)] = &buttons;
        let crop = grown(union(screen_frame(close), screen_frame(zoom)), CROP_MARGIN);
        let middle = quartz_centre(pass, minimise);
        let mut posts = Vec::new();
        for start in [2000_u64, 6000] {
            posts.push(post(start, "move in", Posted::Move(middle)));
            posts.push(post(
                start.saturating_add(2500),
                "move out",
                Posted::Move(park),
            ));
        }
        let draws = [(1000, "rest"), (3500, "hover")]
            .into_iter()
            .map(|(at_ms, state)| {
                let buttons = buttons.clone();
                let (dir, key) = (pass.out_dir.join(appearance), appearance.to_owned());
                action(at_ms, &format!("drawn at {state}"), move || {
                    let mut t = Table::new();
                    for (name, button) in &buttons {
                        let file = format!("caption-{name}-{state}-2x.png");
                        out::put(
                            &mut t,
                            name,
                            crate::macos::reads::render_value(
                                button,
                                CAPTION_SCALE,
                                &dir.join(&file),
                                &format!("{key}/{file}"),
                            ),
                        );
                    }
                    Value::Table(t)
                })
            })
            .collect();
        let mut list = vec![take(appearance, "group", minimise, crop, 10, draws, posts)];
        for (name, held) in [("held-close", close), ("held-minimise", minimise)] {
            let at = quartz_centre(pass, held);
            let posts = vec![
                post(2000, "move in", Posted::Move(at)),
                post(3000, "press", Posted::Down(at)),
                post(4000, "drag off", Posted::Drag(park)),
                post(5000, "drag back", Posted::Drag(at)),
                post(6000, "drag off", Posted::Drag(park)),
                post(6500, "release off the button", Posted::Up(park)),
            ];
            let window = window.clone();
            let read = action(7500, "isVisible, isMiniaturized", move || {
                out::array(vec![
                    out::boolean(window.isVisible()),
                    out::boolean(window.isMiniaturized()),
                ])
            });
            list.push(take(appearance, name, held, crop, 9, vec![read], posts));
        }
        Ok(list)
    }))
}

fn method_text() -> String {
    format!(
        "a titled window (content {} at the motion pass's place on the screen) made key; per appearance (the window's appearance set) the cursor parked {} and one recording after the other, made as the motion pass makes its own (`screencapture -x -v` of the main display begun first, every time counted from it, posted events from a second thread, a ticker in the window flipped every 5 ms, the named view's alpha and presentation layers sampled as often, <name>.crop for the frames). Where no other script is named, twice, from 2 and 6.5 s: the cursor onto the control, pressed 1 s later and held 600 ms, the cursor off it 3 s after the round's beginning (a drag: 400 ms long, by {DRAG} pt, 600 ms after the press, the release 600 ms after it)",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
        park_text(Parking::Motion),
    )
}
