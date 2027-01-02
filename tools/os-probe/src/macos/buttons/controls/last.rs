//! The last cases that are sheets and bars (`--button-pass --remaining
//! last-…`): the room at a toolbar's leading end, the gap of two neighbours
//! and an image item's width (`last-toolbar`); the selected row of a table
//! with stripes, with grid lines, with both and of a source list
//! (`last-tables`); the spinner's sizes (`last-spinners`); the knobs of
//! switches and sliders, enabled and disabled, on the screen and at 2x
//! (`last-knobs`); the scrollers' grooves, upright and flat
//! (`last-scrollers`); the controls painted with the accent
//! (`last-accents`); and a tab view reached by Tab (`last-tab-focus`).

use std::iter::once;

use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSAppearanceCustomization, NSBezelStyle, NSButton, NSButtonType, NSControl, NSControlSize,
    NSImage, NSPopUpButton, NSProgressIndicator, NSProgressIndicatorStyle, NSScrollView,
    NSScroller, NSScrollerPart, NSScrollerStyle, NSSlider, NSSwitch, NSTabView, NSTabViewItem,
    NSTableView, NSTableViewGridLineStyle, NSTableViewStyle, NSToolbar, NSToolbarDisplayMode,
    NSToolbarItem, NSView, NSWindow, NSWindowTitleVisibility, NSWindowToolbarStyle,
};
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation, CGScrollEventUnit};
use objc2_foundation::{
    NSData, NSIndexSet, NSOperatingSystemVersion, NSPoint, NSRect, NSSize, NSString,
};
use toml::{Table, Value};

use super::remaining::{Stage, no_reads, push, segmented, stage, toggle};
use super::{
    CHECK_TITLE, COLUMN_X, CONTROLS_ORIGIN, POPUP_ITEMS, Part, Pending, RADIO_TITLE, ROW_STEP,
    SLIDER_VALUE, SLIDER_WIDTH, TITLE, close, first_responder, from_top_left_rect, scroll_in,
    scroller_style_name, tab_rects, table_in, toolbar_bezel_button, toolbar_view_item,
};
use crate::macos::buttons::last::{Folder, Parts, arrived, grab, looks, picture};
use crate::macos::buttons::remaining::{line_colours, text_reads};
use crate::macos::buttons::{
    BUTTON_SIZES, Backdrop, Parking, Pass, Sheet, extras, from_top_left, sheet_window, timeline,
};
use crate::macos::{
    APPEARANCES, SETTLE_STEPS, control_common, ffi, ns, point_text, reads, rect, shots, size,
    state_value, window,
};
use crate::out;

// ── The toolbar without a title ─────────────────────────────────────────────

const BAR_CONTENT: NSSize = NSSize::new(640.0, 40.0);
const BAR_ID: &str = "NativeThemeOsProbeLast";

/// How high the drawn images are.
const IMAGE_HEIGHT: usize = 16;

/// An item of a bar: a titled button's view or one of an image of this many
/// points wide and no title, an image item without a view of ours (an image
/// drawn this wide, or a symbol), or a flexible space.
#[derive(Clone, Copy)]
enum Item {
    Button,
    ImageButton(usize),
    Image(usize),
    Symbol(&'static str),
    Space,
}

/// The bars: name, style and items.
const BARS: [(&str, NSWindowToolbarStyle, &[Item]); 9] = [
    (
        "leading_button",
        NSWindowToolbarStyle::Unified,
        &[Item::Button],
    ),
    (
        "leading_image",
        NSWindowToolbarStyle::Unified,
        &[Item::Symbol("star")],
    ),
    (
        "leading_button_compact",
        NSWindowToolbarStyle::UnifiedCompact,
        &[Item::Button],
    ),
    (
        "leading_button_expanded",
        NSWindowToolbarStyle::Expanded,
        &[Item::Button],
    ),
    (
        "leading_image_expanded",
        NSWindowToolbarStyle::Expanded,
        &[Item::Symbol("star")],
    ),
    (
        "neighbours",
        NSWindowToolbarStyle::Unified,
        &[
            Item::Button,
            Item::Button,
            Item::Symbol("star"),
            Item::Symbol("star"),
            Item::ImageButton(16),
            Item::ImageButton(16),
        ],
    ),
    (
        "image_widths",
        NSWindowToolbarStyle::Unified,
        &[
            Item::Image(8),
            Item::Space,
            Item::Image(16),
            Item::Space,
            Item::Image(24),
            Item::Space,
            Item::Image(32),
            Item::Space,
            Item::Image(48),
        ],
    ),
    (
        "symbol_widths",
        NSWindowToolbarStyle::Unified,
        &[
            Item::Symbol("chevron.left"),
            Item::Space,
            Item::Symbol("star"),
            Item::Space,
            Item::Symbol("sidebar.left"),
            Item::Space,
            Item::Symbol("textformat.size"),
            Item::Space,
            Item::Symbol("rectangle.split.3x1"),
        ],
    ),
    (
        "image_button_widths",
        NSWindowToolbarStyle::Unified,
        &[
            Item::ImageButton(8),
            Item::Space,
            Item::ImageButton(16),
            Item::Space,
            Item::ImageButton(24),
            Item::Space,
            Item::ImageButton(32),
            Item::Space,
            Item::ImageButton(48),
        ],
    ),
];

/// A bar's window, its items' views as far as they are ours, what each item
/// is, and the toolbar's delegate.
struct Bar {
    window: Retained<NSWindow>,
    items: Vec<(String, Option<Retained<NSView>>, NSSize)>,
    _delegate: Retained<ffi::ToolbarDelegate>,
}

/// A black template image `width` points wide.
fn drawn_image(width: usize) -> Result<Retained<NSImage>, String> {
    let pixels = [0, 0, 0, u8::MAX].repeat(width.saturating_mul(IMAGE_HEIGHT));
    let png = ffi::rgba_png(width, IMAGE_HEIGHT, &pixels)?;
    let image = NSImage::initWithData(
        <NSImage as objc2::AnyThread>::alloc(),
        &NSData::with_bytes(&png),
    )
    .ok_or_else(|| format!("initWithData: of the image {width} wide is nil"))?;
    image.setTemplate(true);
    Ok(image)
}

fn symbol(name: &str) -> Result<Retained<NSImage>, String> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns(name), None)
        .ok_or_else(|| format!("imageWithSystemSymbolName: \"{name}\" is nil"))
}

fn open_bar(
    pass: &Pass<'_>,
    name: &str,
    style: NSWindowToolbarStyle,
    items: &[Item],
) -> Result<Bar, String> {
    let mtm = pass.mtm;
    let (window, _, _) = sheet_window(mtm, CONTROLS_ORIGIN, BAR_CONTENT, false)?;
    window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    window.setToolbarStyle(style);
    let none = NSSize::new(0.0, 0.0);
    let mut made = Vec::new();
    let mut listed = Vec::new();
    for (n, item) in items.iter().enumerate() {
        let id = format!("item_{n}");
        match *item {
            Item::Space => made.push(NSToolbarItem::initWithItemIdentifier(
                NSToolbarItem::alloc(mtm),
                ffi::toolbar_flexible_space_identifier(),
            )),
            Item::Button | Item::ImageButton(_) => {
                let button = toolbar_bezel_button(mtm, NSButtonType::MomentaryPushIn);
                let (what, image_size) = if let Item::ImageButton(width) = *item {
                    let image = drawn_image(width)?;
                    button.setTitle(&ns(""));
                    button.setImage(Some(&image));
                    button.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageOnly);
                    button.sizeToFit();
                    (format!("button of an image {width} wide"), image.size())
                } else {
                    (format!("button \"{TITLE}\""), none)
                };
                made.push(toolbar_view_item(mtm, &id, &button));
                let view: Retained<NSView> = Retained::into_super(Retained::into_super(button));
                listed.push((what, Some(view), image_size));
            }
            Item::Image(_) | Item::Symbol(_) => {
                let (what, image) = match *item {
                    Item::Symbol(name) => (format!("symbol {name}"), symbol(name)?),
                    Item::Image(width) => (format!("image {width} wide"), drawn_image(width)?),
                    _ => return Err(format!("{name}: the item {n} has no image")),
                };
                let item =
                    NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), &ns(&id));
                item.setImage(Some(&image));
                item.setBordered(true);
                item.setAutovalidates(false);
                item.setEnabled(true);
                made.push(item);
                listed.push((what, None, image.size()));
            }
        }
    }
    let delegate = ffi::ToolbarDelegate::new(mtm, made);
    let toolbar =
        NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(&format!("{BAR_ID}{name}")));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
    window.setToolbar(Some(&toolbar));
    Ok(Bar {
        window,
        items: listed,
        _delegate: delegate,
    })
}

/// The bar's items and the gaps between neighbours, read and captured.
fn bar_reads(pass: &Pass<'_>, bar: &Bar, folder: &Folder, name: &str) -> Result<Table, String> {
    let mut t = Table::new();
    let frame = bar.window.frame().size;
    let mut images: Vec<Retained<NSView>> = Vec::new();
    if let Some(root) = bar.window.contentView().and_then(|c| ffi::superview(&c)) {
        extras::collect_image_item_views(&root, 0, &mut images);
    }
    images.sort_by(|a, b| {
        let x = |v: &NSView| from_top_left(v, frame).origin.x;
        x(a).total_cmp(&x(b))
    });
    let asked = bar.items.iter().filter(|(_, v, _)| v.is_none()).count();
    let found = images.len();
    let mut images = images.into_iter();
    let mut rows = Vec::new();
    let mut last: Option<NSRect> = None;
    let mut gaps = Vec::new();
    for (what, view, image_size) in &bar.items {
        let mut row = Table::new();
        out::put(&mut row, "item", out::text(what.clone()));
        if image_size.width > 0.0 {
            out::put(&mut row, "image_size_wh", size(*image_size));
        }
        if let Some(view) = view.clone().or_else(|| images.next()) {
            let r = from_top_left(&view, frame);
            out::put(
                &mut row,
                "class",
                out::text(view.class().name().to_string_lossy()),
            );
            out::put(&mut row, "frame_from_top_left_xywh", rect(r));
            if let Some(l) = last {
                gaps.push(r.origin.x - (l.origin.x + l.size.width));
            }
            last = Some(r);
        } else {
            out::put(&mut row, "error", out::unavailable("no view was found"));
        }
        rows.push(Value::Table(row));
    }
    out::put(&mut t, "items", out::array(rows));
    out::put(&mut t, "gaps", out::floats(&gaps));
    if found != asked {
        out::put(
            &mut t,
            "image_item_views",
            out::unavailable(format!("{found} found for {asked} image items")),
        );
    }
    out::put_table(&mut t, "window", window::reads(&bar.window));
    picture(pass, &bar.window, &mut t, folder, name)?;
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-toolbar`.
pub(in crate::macos::buttons) fn toolbar_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    for (name, style, items) in BARS {
        let bar = match open_bar(pass, name, style, items) {
            Ok(bar) => bar,
            Err(reason) => {
                parts.add(name, Err(reason));
                continue;
            }
        };
        let other = pass.present(&bar.window, &mut Table::new());
        pass.settle(&bar.window, SETTLE_STEPS);
        looks(pass, &bar.window, &mut parts, name, |_, folder| {
            bar_reads(pass, &bar, folder, name)
        });
        bar.window.setToolbar(None);
        close(&bar.window, other);
    }
    parts.into_table(format!(
        "per bar a titled window ({} x {} pt content from {}) whose title is hidden (titleVisibility), its NSToolbar of displayMode iconOnly and the toolbarStyle the name tells (unified where it tells none): leading_* one item and nothing else, a titled NSButton (NSBezelStyleToolbar) as the item's view or an image item without a view of ours (setImage: of the symbol star, setBordered: YES), its frame's x the room at the leading end beside the window's own buttons (window.*_button_from_top_left_xywh); neighbours two titled buttons, two image items and two buttons of an image, no space item between any two (gaps, in points, between the frames of neighbouring items); image_widths, symbol_widths and image_button_widths items of images of 8 to 48 pt ({IMAGE_HEIGHT} pt high, black, template) or of symbols of different widths, a flexible space item between each two; items: each item's view (an image item's: the view AppKit's toolbar image view stands in, by x), its frame from the window frame's top left; window: the window pass's reads, every view with its frame among them; per appearance one capture of the window",
        BAR_CONTENT.width,
        BAR_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
    ))
}

// ── A table's selected row ──────────────────────────────────────────────────

const TABLES_CONTENT: NSSize = NSSize::new(680.0, 250.0);
const TABLE_SIZE: NSSize = NSSize::new(200.0, 100.0);

/// The tables: name, whether they have stripes and grid lines, their style
/// (none: AppKit's own choice) and their origin.
type TableCase = (&'static str, bool, bool, Option<NSTableViewStyle>, NSPoint);
const TABLES: [TableCase; 5] = [
    ("plain", false, false, None, NSPoint::new(20.0, 135.0)),
    ("stripes", true, false, None, NSPoint::new(240.0, 135.0)),
    ("grid", false, true, None, NSPoint::new(460.0, 135.0)),
    (
        "stripes_and_grid",
        true,
        true,
        None,
        NSPoint::new(20.0, 15.0),
    ),
    (
        "source_list",
        false,
        false,
        Some(NSTableViewStyle::SourceList),
        NSPoint::new(240.0, 15.0),
    ),
];

/// The chosen row, and how many points of it are read from each end.
const CHOSEN_ROW: isize = 1;
const CHOSEN_INDEX: usize = 1;
const ROW_END: u32 = 24;

struct Lists {
    window: Retained<NSWindow>,
    tables: Vec<(&'static str, Retained<NSScrollView>, Retained<NSTableView>)>,
    sources: Vec<Retained<ffi::TableSource>>,
}

fn open_lists(pass: &Pass<'_>) -> Result<Lists, String> {
    let (window, content, _) = sheet_window(pass.mtm, CONTROLS_ORIGIN, TABLES_CONTENT, false)?;
    let mut lists = Lists {
        window,
        tables: Vec::new(),
        sources: Vec::new(),
    };
    for (name, stripes, grid, style, origin) in TABLES {
        let (scroll, table, source) = table_in(pass.mtm, NSRect::new(origin, TABLE_SIZE), style);
        table.setUsesAlternatingRowBackgroundColors(stripes);
        if grid {
            table.setGridStyleMask(
                NSTableViewGridLineStyle::SolidHorizontalGridLineMask
                    | NSTableViewGridLineStyle::SolidVerticalGridLineMask,
            );
        }
        content.addSubview(&scroll);
        table.reloadData();
        scroll.tile();
        lists.tables.push((name, scroll, table));
        lists.sources.push(source);
    }
    Ok(lists)
}

fn list_reads(table: &NSTableView, frame: NSSize) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "effectiveStyle_raw",
        out::int_isize(table.effectiveStyle().0),
    );
    out::put(
        &mut t,
        "gridStyleMask_raw",
        super::super::raw(table.gridStyleMask().0),
    );
    out::put(
        &mut t,
        "usesAlternatingRowBackgroundColors",
        out::boolean(table.usesAlternatingRowBackgroundColors()),
    );
    out::put(&mut t, "rowHeight", out::float(table.rowHeight()));
    out::put(
        &mut t,
        "intercellSpacing_wh",
        size(table.intercellSpacing()),
    );
    out::put(
        &mut t,
        "chosen_row_from_top_left_xywh",
        rect(from_top_left_rect(
            table,
            table.rectOfRow(CHOSEN_ROW),
            frame,
        )),
    );
    if let Some(cell) = table.viewAtColumn_row_makeIfNecessary(0, CHOSEN_ROW, false) {
        out::put(&mut t, "chosen_cell", text_reads(&cell));
    }
    t
}

/// The lists captured with none of them focused and each focused in turn.
fn lists_look(pass: &Pass<'_>, lists: &Lists, folder: &Folder) -> Result<Table, String> {
    let window = &lists.window;
    let frame = window.frame().size;
    let mut t = Table::new();
    let parked = arrived(pass.park(window, Parking::Controls))?;
    out::put_table(&mut t, "cursor", parked);
    for focused in once(None).chain(lists.tables.iter().map(Some)) {
        let (stem, name, to) = match focused {
            Some((name, _, table)) => (format!("tables-{name}-focused"), Some(*name), Some(table)),
            None => ("tables-none-focused".to_owned(), None, None),
        };
        let taken = window.makeFirstResponder(to.map(|table| {
            let responder: &objc2_app_kit::NSResponder = table;
            responder
        }));
        if !taken {
            return Err(format!("{stem}: makeFirstResponder returned NO"));
        }
        pass.settle(window, SETTLE_STEPS);
        let mut state = Table::new();
        out::put(&mut state, "first_responder", first_responder(window));
        let rgba = picture(pass, window, &mut state, folder, &stem)?;
        for (table_name, scroll, table) in &lists.tables {
            if name.is_some_and(|name| name != *table_name) {
                continue;
            }
            let mut row = list_reads(table, frame);
            let seen = from_top_left(scroll, frame);
            let chosen = from_top_left_rect(table, table.rectOfRow(CHOSEN_ROW), frame);
            let y = chosen.origin.y + chosen.size.height / 2.0;
            for (end, x) in [
                ("left_end", seen.origin.x),
                (
                    "right_end",
                    seen.origin.x + seen.size.width - f64::from(ROW_END),
                ),
            ] {
                out::put(
                    &mut row,
                    end,
                    line_colours(&rgba, frame, NSPoint::new(x, y), ROW_END),
                );
            }
            out::put_table(&mut state, table_name, row);
        }
        out::put_table(&mut t, name.unwrap_or("none"), state);
    }
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-tables`.
pub(in crate::macos::buttons) fn tables_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match open_lists(pass) {
        Ok(lists) => {
            let other = pass.present(&lists.window, &mut Table::new());
            for (_, _, table) in &lists.tables {
                table.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(CHOSEN_INDEX),
                    false,
                );
            }
            pass.settle(&lists.window, SETTLE_STEPS);
            looks(pass, &lists.window, &mut parts, "tables", |_, folder| {
                lists_look(pass, &lists, folder)
            });
            for (_, _, table) in &lists.tables {
                ffi::set_table_source(table, None);
            }
            close(&lists.window, other);
            drop(lists.sources);
        }
        Err(reason) => parts.add("tables", Err(reason)),
    }
    parts.into_table(format!(
        "a titled window ({} x {} pt content from {}) of five view-based tables of three rows, one column and no header, each {} x {} pt, row {CHOSEN_ROW} (0-based) selected through the API, the window key: plain, stripes (usesAlternatingRowBackgroundColors), grid (gridStyleMask solid horizontal and vertical), stripes_and_grid, each of the style AppKit chooses (effectiveStyle_raw), and source_list (NSTableViewStyleSourceList); per appearance the window captured with no first responder (none) and with each table the first responder in turn; per table its reads, the chosen row's rect, its cell's text colour as the field reports it, and left_end and right_end: the colours of {ROW_END} points, 1 pt apart, inside the scroll view's left and right edge at the row's middle; the corners are in the captures",
        TABLES_CONTENT.width,
        TABLES_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        TABLE_SIZE.width,
        TABLE_SIZE.height,
    ))
}

// ── The spinner's sizes ─────────────────────────────────────────────────────

/// `[macos.button_pass.remaining]`, case `last-spinners`.
pub(in crate::macos::buttons) fn spinners_table(
    pass: &Pass<'_>,
    version: &NSOperatingSystemVersion,
) -> Table {
    let mut parts = Parts::new();
    for (name, control_size, needs) in BUTTON_SIZES {
        let mut t = Table::new();
        if version.majorVersion < needs {
            out::put(
                &mut t,
                "not_read",
                out::text(format!("{name} needs macOS {needs}")),
            );
        } else {
            let spinner = NSProgressIndicator::new(pass.mtm);
            spinner.setStyle(NSProgressIndicatorStyle::Spinning);
            spinner.setControlSize(control_size);
            spinner.sizeToFit();
            out::put(&mut t, "sizeToFit_wh", size(spinner.frame().size));
            out::put(
                &mut t,
                "intrinsicContentSize_wh",
                size(spinner.intrinsicContentSize()),
            );
        }
        parts.add(name, Ok(t));
    }
    parts.into_table(
        "per control size an NSProgressIndicator of the spinning style, setControlSize: and sizeToFit, in no window: its frame's size and its intrinsicContentSize (-1: NSViewNoIntrinsicMetric)"
            .to_owned(),
    )
}

// ── The knobs ───────────────────────────────────────────────────────────────

const KNOBS_CONTENT: NSSize = NSSize::new(700.0, 152.0);

/// How far round a control the screen is captured.
const KNOB_MARGIN: f64 = 6.0;

fn slider(pass: &Pass<'_>, enabled: bool) -> Retained<NSSlider> {
    let s = NSSlider::new(pass.mtm);
    s.setVertical(false);
    s.setMaxValue(2.0 * SLIDER_VALUE);
    s.setDoubleValue(SLIDER_VALUE);
    s.setEnabled(enabled);
    s
}

fn switch(pass: &Pass<'_>, on: bool, enabled: bool) -> Retained<NSSwitch> {
    let s = NSSwitch::new(pass.mtm);
    s.setState(state_value(on));
    s.setEnabled(enabled);
    s
}

/// The sheet's knobs as the screen shows them, and its content view drawn
/// at 2x, under the appearance it now has.
fn knob_reads(pass: &Pass<'_>, sheet: &Sheet, t: &mut Table) {
    let look = sheet.window.effectiveAppearance().name().to_string();
    let Some((key, _)) = APPEARANCES.iter().find(|(_, name)| *name == look) else {
        out::put(
            t,
            "error",
            out::unavailable(format!("the window's appearance is {look}")),
        );
        return;
    };
    let (dir, rel) = sheet.folder(pass.out_dir, key);
    let folder = Folder { dir, rel };
    let read = || -> Result<Table, String> {
        let mut screen = Table::new();
        shots::ensure_dir(&folder.dir)?;
        arrived(pass.park(&sheet.window, Parking::Controls))?;
        for case in &sheet.cases {
            let region = timeline::grown(timeline::screen_frame(&case.control), KNOB_MARGIN);
            let stem = format!("screen-{}", case.name);
            grab(pass, region, &mut screen, &folder, &stem)?;
        }
        let file = "content-2x.png";
        let drawn = reads::render_value(
            &sheet.content,
            2.0,
            &folder.dir.join(file),
            &format!("{}/{file}", folder.rel),
        );
        if !drawn.is_table() {
            return Err(format!("{file}: {drawn}"));
        }
        out::put(&mut screen, "content_2x", drawn);
        Ok(screen)
    };
    let screen = read().unwrap_or_else(|reason| {
        let mut failed = Table::new();
        out::put(&mut failed, "error", out::unavailable(reason));
        failed
    });
    out::put_table(t, "screen", screen);
}

/// `[macos.button_pass.remaining]`, case `last-knobs`.
pub(in crate::macos::buttons) fn knobs_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt content from {}) over the button pass's backdrop box: in row 0 an NSSwitch on, one off and a slider in its middle ({SLIDER_WIDTH} pt), in row 1 the same disabled; per appearance, before the states, screen: each control's place on the screen grown by {KNOB_MARGIN} pt at one pixel a point (screen-<name>.png, CGWindowListCreateImage: the shadow as the screen shows it) and the content view drawn into a bitmap of 2 pixels a point (content-2x.png, cacheDisplayInRect:toBitmapImageRep:, an offscreen drawing, not a 2x display); then the controls sheet's states: normal and highlighted over every backdrop, each state's layer solved, and switch_on, switch_off and the slider's knob really pressed (clicked-<name>, the window captured while the button is held) over every backdrop. The environment's accessibility table says whether Differentiate Without Color was on",
            KNOBS_CONTENT.width,
            KNOBS_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
        )),
    );
    let mut stage = match stage(pass, "last-knobs", KNOBS_CONTENT) {
        Ok(stage) => stage,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let [c0, c1, c2, ..] = COLUMN_X;
    for (name, setup, on, enabled, at) in [
        ("switch_on", "NSSwitch, on", true, true, (c0, 0.0)),
        ("switch_off", "NSSwitch, off", false, true, (c1, 0.0)),
        (
            "switch_on_disabled",
            "NSSwitch, on, disabled",
            true,
            false,
            (c0, 1.0),
        ),
        (
            "switch_off_disabled",
            "NSSwitch, off, disabled",
            false,
            false,
            (c1, 1.0),
        ),
    ] {
        let control = switch(pass, on, enabled);
        stage.add(
            name,
            setup,
            &control,
            None,
            NSControlSize::Regular,
            at,
            None,
        );
        if enabled {
            let back = control.clone();
            stage.pending.push(pressed(
                name,
                &control,
                Part::Bounds,
                Box::new(move |_| back.setState(state_value(on))),
            ));
        }
    }
    for (name, setup, enabled, at) in [
        ("slider", "NSSlider, in its middle", true, (c2, 0.0)),
        (
            "slider_disabled",
            "NSSlider, in its middle, disabled",
            false,
            (c2, 1.0),
        ),
    ] {
        let control = slider(pass, enabled);
        stage.add(
            name,
            setup,
            &control,
            None,
            NSControlSize::Regular,
            at,
            Some(SLIDER_WIDTH),
        );
        if enabled {
            let back = control.clone();
            stage.pending.push(pressed(
                name,
                &control,
                Part::Knob,
                Box::new(move |_| back.setDoubleValue(SLIDER_VALUE)),
            ));
        }
    }
    stage.run(pass, &|sheet, row| knob_reads(pass, sheet, row), &mut t);
    t
}

/// A target pressed and not hovered.
fn pressed(
    name: &'static str,
    view: &NSView,
    part: Part,
    reset: Box<dyn Fn(&mut Table)>,
) -> Pending {
    Pending {
        name,
        view: objc2::Message::retain(view),
        part,
        hover: false,
        press: true,
        escape: false,
        reset,
    }
}

// ── The scrollers' grooves ──────────────────────────────────────────────────

const SCROLLERS_CONTENT: NSSize = NSSize::new(360.0, 200.0);
const SCROLLER_VIEW: NSSize = NSSize::new(140.0, 160.0);

/// How much wider than the view its document is.
const DOCUMENT_FACTOR: f64 = 3.0;

/// How far round a scroller the screen is captured, and the least of the
/// groove beside the handle the pointer is put on.
const STRIP_MARGIN: f64 = 2.0;
const LEAST_GROOVE: f64 = 4.0;

const SCROLLER_VIEWS: [(&str, NSScrollerStyle, f64); 2] = [
    ("legacy", NSScrollerStyle::Legacy, 30.0),
    ("overlay", NSScrollerStyle::Overlay, 190.0),
];

/// Where the pointer is for a capture of a scroller.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pointer {
    Away,
    Handle,
    Groove,
}

impl Pointer {
    fn name(self) -> &'static str {
        match self {
            Pointer::Away => "rest",
            Pointer::Handle => "on-handle",
            Pointer::Groove => "on-groove",
        }
    }
}

/// Scroll `scroll` to the middle of its document both ways.
fn centre_both_ways(scroll: &NSScrollView) {
    let Some(document) = scroll.documentView() else {
        return;
    };
    let clip = scroll.contentView();
    let (all, seen) = (document.frame().size, clip.bounds().size);
    clip.scrollToPoint(NSPoint::new(
        ((all.width - seen.width) / 2.0).max(0.0),
        ((all.height - seen.height) / 2.0).max(0.0),
    ));
    scroll.reflectScrolledClipView(&clip);
}

/// The point of `scroller` the pointer is put on, in AppKit's screen points:
/// its handle's middle, or the middle of the groove before the handle.
fn scroller_point(
    window: &NSWindow,
    scroller: &NSScroller,
    upright: bool,
    pointer: Pointer,
) -> Result<NSPoint, String> {
    let slot = scroller.rectForPart(NSScrollerPart::KnobSlot);
    let knob = scroller.rectForPart(NSScrollerPart::Knob);
    let middle = NSPoint::new(
        knob.origin.x + knob.size.width / 2.0,
        knob.origin.y + knob.size.height / 2.0,
    );
    let before = if upright {
        knob.origin.y - slot.origin.y
    } else {
        knob.origin.x - slot.origin.x
    };
    if knob.size.width <= 0.0 || knob.size.height <= 0.0 {
        return Err("the scroller has no handle".to_owned());
    }
    let local = match pointer {
        Pointer::Away | Pointer::Handle => middle,
        Pointer::Groove if before < LEAST_GROOVE => {
            return Err(format!("the groove before the handle is {before} pt long"));
        }
        Pointer::Groove if upright => NSPoint::new(middle.x, slot.origin.y + before / 2.0),
        Pointer::Groove => NSPoint::new(slot.origin.x + before / 2.0, middle.y),
    };
    let at = window.convertPointToScreen(scroller.convertPoint_toView(local, None));
    Ok(NSPoint::new(at.x.floor(), at.y.floor()))
}

/// A line of the wheel down and one up, posted where the cursor is, which
/// show an overlay scroller.
fn wheel(pass: &Pass<'_>, window: &NSWindow, at: NSPoint) -> Result<(), String> {
    if let Some(reason) = pass.posts_error(window, &[pass.quartz(at)], false) {
        return Err(reason);
    }
    for lines in [-1, 1] {
        let event = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, lines, 0, 0)
            .ok_or_else(|| "the scroll-wheel CGEvent is NULL".to_owned())?;
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        pass.settle(window, 2);
    }
    Ok(())
}

/// One scroller over one backdrop with the pointer at `pointer`.
fn scroller_shot(
    pass: &Pass<'_>,
    sheet: &Sheet,
    scroll: &NSScrollView,
    upright: bool,
    pointer: Pointer,
    folder: &Folder,
    stem: &str,
) -> Result<Table, String> {
    let window = &sheet.window;
    let scroller = || {
        if upright {
            scroll.verticalScroller()
        } else {
            scroll.horizontalScroller()
        }
        .ok_or_else(|| "the scroll view has no such scroller".to_owned())
    };
    let mut t = Table::new();
    if scroll.scrollerStyle() == NSScrollerStyle::Overlay {
        let f = timeline::screen_frame(&scroll.contentView());
        let inside = NSPoint::new(
            (f.origin.x + f.size.width / 2.0).floor(),
            (f.origin.y + f.size.height / 2.0).floor(),
        );
        arrived(pass.move_cursor(window, inside))?;
        wheel(pass, window, inside)?;
        scroll.flashScrollers();
    }
    centre_both_ways(scroll);
    if pointer != Pointer::Away {
        let at = scroller_point(window, &*scroller()?, upright, pointer)?;
        let cursor = arrived(pass.move_cursor(window, at))?;
        out::put_table(&mut t, "cursor", cursor);
    }
    let scroller = scroller()?;
    let strip = timeline::grown(timeline::screen_frame(&scroller), STRIP_MARGIN);
    grab(pass, strip, &mut t, folder, stem)?;
    let frame = window.frame().size;
    out::put(
        &mut t,
        "scrollerStyle",
        out::text(scroller_style_name(scroll.scrollerStyle())),
    );
    out::put(&mut t, "alphaValue", out::float(scroller.alphaValue()));
    out::put(
        &mut t,
        "scroller_from_top_left_xywh",
        rect(from_top_left(&scroller, frame)),
    );
    for (key, part) in [
        ("handle_from_top_left_xywh", NSScrollerPart::Knob),
        ("groove_from_top_left_xywh", NSScrollerPart::KnobSlot),
    ] {
        out::put(
            &mut t,
            key,
            rect(from_top_left_rect(
                &scroller,
                scroller.rectForPart(part),
                frame,
            )),
        );
    }
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-scrollers`.
pub(in crate::macos::buttons) fn scrollers_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match stage(pass, "last-scrollers", SCROLLERS_CONTENT) {
        Ok(stage) => {
            let sheet = &stage.sheet;
            let views = SCROLLER_VIEWS.map(|(name, style, x)| {
                let scroll = scroll_in(
                    pass.mtm,
                    NSRect::new(NSPoint::new(x, 20.0), SCROLLER_VIEW),
                    style,
                );
                scroll.setHasHorizontalScroller(true);
                if let Some(document) = scroll.documentView() {
                    document.setFrameSize(NSSize::new(
                        SCROLLER_VIEW.width * DOCUMENT_FACTOR,
                        SCROLLER_VIEW.height * DOCUMENT_FACTOR,
                    ));
                }
                scroll.tile();
                sheet.content.addSubview(&scroll);
                (name, style, scroll)
            });
            let other = pass.present(&sheet.window, &mut Table::new());
            pass.settle(&sheet.window, SETTLE_STEPS);
            looks(pass, &sheet.window, &mut parts, "scrollers", |_, folder| {
                let mut t = Table::new();
                for backdrop in [Backdrop::Window, Backdrop::Black, Backdrop::White] {
                    // The backdrop box lies over the park point.
                    sheet.show(Backdrop::Window);
                    arrived(pass.park(&sheet.window, Parking::Controls))?;
                    sheet.show(backdrop);
                    pass.settle(&sheet.window, SETTLE_STEPS);
                    for pointer in [Pointer::Away, Pointer::Handle, Pointer::Groove] {
                        for (name, style, scroll) in &views {
                            if pointer == Pointer::Away && *style == NSScrollerStyle::Overlay {
                                continue;
                            }
                            // A system set to always show scroll bars gives
                            // new scroll views the legacy style back.
                            scroll.setScrollerStyle(*style);
                            scroll.tile();
                            for (axis, upright) in [("upright", true), ("flat", false)] {
                                let stem = format!("{name}-{axis}-{}", pointer.name());
                                let file = format!("{stem}{}", backdrop.suffix());
                                let shot = scroller_shot(
                                    pass, sheet, scroll, upright, pointer, folder, &file,
                                )
                                .map_err(|reason| format!("{file}: {reason}"))?;
                                out::put_table(&mut t, &file, shot);
                            }
                        }
                    }
                }
                sheet.show(Backdrop::Window);
                Ok(t)
            });
            close(&sheet.window, other);
        }
        Err(reason) => parts.add("scrollers", Err(reason)),
    }
    parts.into_table(format!(
        "a titled window ({} x {} pt content from {}) over the button pass's backdrop box with two scroll views ({} x {} pt, no background, a document {DOCUMENT_FACTOR} times their size each way, in its middle), legacy and overlay, each with an upright and a flat scroller; per appearance, backdrop (none: the window's own), view and scroller: the legacy one at rest (the cursor parked), the pointer on the handle's middle, and on the middle of the groove before the handle; an overlay view's scrollers are shown first by a line of the wheel down and one up with the cursor over the content and flashScrollers; <file>: the scroller's strip on the screen grown by {STRIP_MARGIN} pt, one pixel a point, and, read right after it, the scroller's, its handle's and its groove's rects",
        SCROLLERS_CONTENT.width,
        SCROLLERS_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        SCROLLER_VIEW.width,
        SCROLLER_VIEW.height,
    ))
}

// ── The accent's controls ───────────────────────────────────────────────────

const ACCENTS_CONTENT: NSSize = NSSize::new(900.0, 210.0);

/// The progress bar's width.
const BAR_WIDTH: f64 = 130.0;

/// `[macos.button_pass.remaining]`, case `last-accents`.
pub(in crate::macos::buttons) fn accents_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt content from {}) over the button pass's backdrop box, regular controls: row 0 the default push button, a push button that stays on (NSButtonTypePushOnPushOff, on), a check box on, a radio button on, a segmented control (the first segment selected); row 1 a pop-up button, a slider in its middle ({SLIDER_WIDTH} pt), a switch on and one on and disabled; row 2 a determinate progress bar at 50 of 100 ({BAR_WIDTH} pt; views_from_top_left_xywh.bar_50); per appearance the controls sheet's states normal and highlighted over every backdrop, each state's layer solved. Increase Contrast and the accent are the process's (the environment tables)",
            ACCENTS_CONTENT.width,
            ACCENTS_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
        )),
    );
    match build_accents(pass) {
        Ok(mut stage) => stage.run(pass, &no_reads, &mut t),
        Err(reason) => out::put(&mut t, "error", out::unavailable(reason)),
    }
    t
}

fn build_accents(pass: &Pass<'_>) -> Result<Stage, String> {
    let regular = NSControlSize::Regular;
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let mut s = stage(pass, "last-accents", ACCENTS_CONTENT)?;
    let stays_on = toggle(pass, NSButtonType::PushOnPushOff, TITLE, true);
    stays_on.setBezelStyle(NSBezelStyle::Push);
    for (name, setup, b, at) in [
        (
            "push_default",
            "NSBezelStylePush, keyEquivalent \\r",
            push(pass, false, true, true),
            (c0, 0.0),
        ),
        (
            "push_on",
            "NSBezelStylePush, NSButtonTypePushOnPushOff, state on",
            stays_on,
            (c1, 0.0),
        ),
        (
            "checkbox_on",
            "NSButtonTypeSwitch, state on",
            toggle(pass, NSButtonType::Switch, CHECK_TITLE, true),
            (c2, 0.0),
        ),
        (
            "radio_on",
            "NSButtonTypeRadio, state on",
            toggle(pass, NSButtonType::Radio, RADIO_TITLE, true),
            (c3, 0.0),
        ),
    ] {
        s.add(name, setup, &b, Some(b.clone()), regular, at, None);
    }
    let segments = segmented(pass)?;
    s.add(
        "segmented",
        "NSSegmentedControl, the first segment selected",
        &segments,
        None,
        regular,
        (c4, 0.0),
        None,
    );
    let popup = NSPopUpButton::new(pass.mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    s.add(
        "popup",
        "NSPopUpButton",
        &popup,
        Some(Retained::into_super(popup.clone())),
        regular,
        (c0, 1.0),
        None,
    );
    s.add(
        "slider",
        "NSSlider, in its middle",
        &slider(pass, true),
        None,
        regular,
        (c1, 1.0),
        Some(SLIDER_WIDTH),
    );
    for (name, setup, enabled, x) in [
        ("switch_on", "NSSwitch, on", true, c3),
        ("switch_on_disabled", "NSSwitch, on, disabled", false, c4),
    ] {
        let control = switch(pass, true, enabled);
        s.add(name, setup, &control, None, regular, (x, 1.0), None);
    }
    let bar = NSProgressIndicator::new(pass.mtm);
    bar.setStyle(NSProgressIndicatorStyle::Bar);
    bar.setIndeterminate(false);
    bar.setMinValue(0.0);
    bar.setMaxValue(100.0);
    bar.setDoubleValue(50.0);
    bar.sizeToFit();
    let height = bar.frame().size.height;
    bar.setFrame(NSRect::new(
        NSPoint::new(c0, ROW_STEP / 2.0),
        NSSize::new(BAR_WIDTH, height),
    ));
    s.add_view("bar_50", &bar);
    Ok(s)
}

// ── A tab view reached by Tab ───────────────────────────────────────────────

const TABS_CONTENT: NSSize = NSSize::new(360.0, 200.0);
const TABS_FRAME: NSRect = NSRect::new(NSPoint::new(30.0, 20.0), NSSize::new(300.0, 120.0));
const TAB_LABELS: [&str; 3] = ["General", "Advanced", "About"];
const TAB_BUTTON: NSPoint = NSPoint::new(30.0, 150.0);

/// The Tab key's code, and how often it is pressed at most.
const KEY_TAB: u16 = 0x30;
const TABS_MOST: u32 = 4;

struct Tabbed {
    window: Retained<NSWindow>,
    button: Retained<NSButton>,
    tabs: Retained<NSTabView>,
}

fn open_tabbed(pass: &Pass<'_>) -> Result<Tabbed, String> {
    let (window, content, _) = sheet_window(pass.mtm, CONTROLS_ORIGIN, TABS_CONTENT, false)?;
    let button = push(pass, false, false, true);
    let control: &NSControl = &button;
    control_common(control, NSControlSize::Regular);
    button.sizeToFit();
    button.setFrameOrigin(TAB_BUTTON);
    content.addSubview(&button);
    let tabs = NSTabView::new(pass.mtm);
    tabs.setFrame(TABS_FRAME);
    for label in TAB_LABELS {
        let item = NSTabViewItem::new();
        let label: Retained<NSString> = ns(label);
        item.setLabel(&label);
        tabs.addTabViewItem(&item);
    }
    tabs.selectTabViewItemAtIndex(0);
    content.addSubview(&tabs);
    window.recalculateKeyViewLoop();
    Ok(Tabbed {
        window,
        button,
        tabs,
    })
}

/// The window captured before, then with the focus given to the button and
/// passed on by Tab until the tab view has it.
fn tab_focus_look(pass: &Pass<'_>, tabbed: &Tabbed, folder: &Folder) -> Result<Table, String> {
    let window = &tabbed.window;
    let frame = window.frame().size;
    let mut t = Table::new();
    arrived(pass.park(window, Parking::Controls))?;
    out::put(
        &mut t,
        "tabs_from_top_left_xywh",
        out::array(
            tab_rects(&tabbed.tabs)
                .into_iter()
                .map(|r| {
                    r.map_or_else(
                        || out::unavailable("not found"),
                        |r| rect(from_top_left_rect(&tabbed.tabs, r, frame)),
                    )
                })
                .collect(),
        ),
    );
    if !window.makeFirstResponder(None) {
        return Err("makeFirstResponder(nil) returned NO".to_owned());
    }
    pass.settle(window, SETTLE_STEPS);
    picture(pass, window, &mut t, folder, "tabs-unfocused")?;
    if !window.makeFirstResponder(Some(&tabbed.button)) {
        return Err("the button does not take the focus".to_owned());
    }
    pass.settle(window, SETTLE_STEPS);
    let in_tabs = || {
        window.firstResponder().is_some_and(|r| {
            r.downcast_ref::<NSView>()
                .is_some_and(|v| v.isDescendantOf(&tabbed.tabs))
        })
    };
    let mut way = vec![first_responder(window)];
    for _ in 0..TABS_MOST {
        if in_tabs() {
            break;
        }
        if let Some(reason) = pass.posts_error(window, &[], true) {
            return Err(reason);
        }
        if !shots::post_key(KEY_TAB, CGEventFlags(0)) {
            return Err("the Tab CGEvent is NULL: not posted".to_owned());
        }
        pass.settle(window, SETTLE_STEPS);
        way.push(first_responder(window));
    }
    out::put(&mut t, "first_responders", out::array(way.clone()));
    if !in_tabs() {
        return Err(format!(
            "the tab view did not take the focus: {}",
            out::array(way)
        ));
    }
    if let Some(view) = window
        .firstResponder()
        .and_then(|r| r.downcast::<NSView>().ok())
    {
        out::put(
            &mut t,
            "focusRingMaskBounds_from_top_left_xywh",
            rect(from_top_left_rect(&view, view.focusRingMaskBounds(), frame)),
        );
    }
    picture(pass, window, &mut t, folder, "tabs-focused")?;
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-tab-focus`.
pub(in crate::macos::buttons) fn tab_focus_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match open_tabbed(pass) {
        Ok(tabbed) => {
            let other = pass.present(&tabbed.window, &mut Table::new());
            pass.settle(&tabbed.window, SETTLE_STEPS);
            looks(pass, &tabbed.window, &mut parts, "tabs", |_, folder| {
                tab_focus_look(pass, &tabbed, folder)
            });
            close(&tabbed.window, other);
        }
        Err(reason) => parts.add("tabs", Err(reason)),
    }
    parts.into_table(format!(
        "a titled window ({} x {} pt content from {}) with a push button and an NSTabView of {TAB_LABELS:?} at {}, the first tab selected; per appearance the window captured with no first responder, then the button made first responder and Tab posted until the first responder is the tab view or a view in it ({TABS_MOST} times at most; first_responders: the class after each), and the window captured again. isFullKeyboardAccessEnabled stands in [macos.button_pass]",
        TABS_CONTENT.width,
        TABS_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        crate::macos::rect_text(TABS_FRAME),
    ))
}

/// The windows the cursor is parked in, for the test that the park point
/// lies outside what is read of them.
#[cfg(test)]
pub(in crate::macos::buttons) fn park_cases() -> Vec<crate::macos::buttons::ParkCase> {
    let column = COLUMN_X.iter().copied().fold(KNOBS_CONTENT.width, f64::min);
    [
        ("last-tables", TABLES_CONTENT, 20.0),
        ("last-knobs", KNOBS_CONTENT, column),
        ("last-scrollers", SCROLLERS_CONTENT, 30.0),
        ("last-accents", ACCENTS_CONTENT, column),
        ("last-tab-focus", TABS_CONTENT, TABS_FRAME.origin.x),
    ]
    .into_iter()
    .map(|(window, content, x)| crate::macos::buttons::ParkCase {
        parking: Parking::Controls,
        window,
        content,
        crops: vec![(
            "everything",
            crate::macos::buttons::from_origin(NSPoint::new(x, 0.0), content, KNOB_MARGIN),
        )],
    })
    .collect()
}
