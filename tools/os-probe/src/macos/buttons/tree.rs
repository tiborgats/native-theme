//! The trees of the last cases: what an `NSOutlineView` of the plain and of
//! the source list style shows, its folders open and closed (`last-tree`),
//! and a folder opened and closed by a click, recorded (`last-tree-motion`).

use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearanceCustomization, NSAutoresizingMaskOptions, NSImageView, NSOutlineView, NSScreen,
    NSScrollView, NSTableCellView, NSTableColumn, NSTableView, NSTableViewStyle, NSTextField,
    NSUserInterfaceLayoutDirection, NSView, NSWindow,
};
use objc2_core_graphics::CGEventFlags;
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::controls::{CONTROLS_ORIGIN, close};
use super::interaction::keys::direction_text;
use super::interaction::quartz_in;
use super::last::{Folder, Parts, arrived, grab, looks, picture};
use super::remaining::appearance;
use super::{Parking, Pass, sheet_window, symbol_image, timeline};
use crate::macos::{SETTLE_STEPS, dialogs, ffi, ns, point_text, reads, rect, shots, size};
use crate::out;

const CONTENT: NSSize = NSSize::new(460.0, 460.0);
const TREE: NSSize = NSSize::new(200.0, 200.0);

/// The trees: name, whether it is a source list, whether its cells have an
/// image, origin.
const TREES: [(&str, bool, bool, NSPoint); 4] = [
    ("plain", false, false, NSPoint::new(20.0, 240.0)),
    ("plain_image", false, true, NSPoint::new(240.0, 240.0)),
    ("source_list", true, false, NSPoint::new(20.0, 20.0)),
    ("source_list_image", true, true, NSPoint::new(240.0, 20.0)),
];

/// The items, a folder's children by their indices, and the roots.
const ITEMS: [(&str, &[usize]); 8] = [
    ("Folder A", &[1, 3]),
    ("Folder B", &[2]),
    ("Leaf C", &[]),
    ("Leaf D", &[]),
    ("Folder E", &[5, 6]),
    ("Leaf F", &[]),
    ("Leaf G", &[]),
    ("Leaf H", &[]),
];
const ROOTS: [usize; 3] = [0, 4, 7];

/// The rows: with every folder open, with Folder E closed, and with each
/// closed; the open and the closed folder of the second.
const ROWS_OPEN: isize = 8;
const ROWS: isize = 6;
const ROWS_CLOSED: isize = 3;
const OPEN_ROW: usize = 0;
const CLOSED_ROW: usize = 4;

const IMAGE: f64 = 16.0;
const CELL_HEIGHT: f64 = 17.0;

const KEY_LEFT: u16 = 0x7B;
const KEY_RIGHT: u16 = 0x7C;

/// A tree in its scroll view, and what fills it.
struct Tree {
    name: &'static str,
    scroll: Retained<NSScrollView>,
    outline: Retained<NSOutlineView>,
    _source: Retained<ffi::OutlineSource>,
}

fn tree(
    pass: &Pass<'_>,
    content: &NSView,
    name: &'static str,
    source_list: bool,
    image: bool,
    origin: NSPoint,
) -> Result<Tree, String> {
    let mtm = pass.mtm;
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), NSRect::new(origin, TREE));
    let outline = NSOutlineView::new(mtm);
    outline.setStyle(if source_list {
        NSTableViewStyle::SourceList
    } else {
        NSTableViewStyle::Plain
    });
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("outline"));
    column.setWidth(TREE.width);
    outline.addTableColumn(&column);
    ffi::set_outline_column(&outline, &column);
    outline.setHeaderView(None);
    let mirrored =
        pass.app.userInterfaceLayoutDirection() == NSUserInterfaceLayoutDirection::RightToLeft;
    let mut margins =
        NSAutoresizingMaskOptions::ViewMinYMargin | NSAutoresizingMaskOptions::ViewMaxYMargin;
    if mirrored {
        margins |= NSAutoresizingMaskOptions::ViewMinXMargin;
    }
    let from_leading = |view: &NSView, x: f64| {
        let width = view.frame().size.width;
        let x = if mirrored { TREE.width - x - width } else { x };
        view.setFrameOrigin(NSPoint::new(x, 0.0));
        view.setAutoresizingMask(margins);
    };
    let node = |title: &str, children: &[usize]| -> Result<ffi::OutlineNode, String> {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(TREE.width, CELL_HEIGHT));
        let cell = NSTableCellView::initWithFrame(NSTableCellView::alloc(mtm), frame);
        let label = NSTextField::labelWithString(&ns(title), mtm);
        label.sizeToFit();
        if image {
            let view = NSImageView::imageViewWithImage(&*symbol_image()?, mtm);
            view.setFrameSize(NSSize::new(IMAGE, IMAGE));
            from_leading(&view, 0.0);
            cell.addSubview(&view);
            ffi::set_image_view(&cell, &view);
        }
        from_leading(&label, if image { IMAGE } else { 0.0 });
        cell.addSubview(&label);
        ffi::set_text_field(&cell, &label);
        Ok(ffi::OutlineNode {
            item: ns(title),
            view: Retained::into_super(cell),
            group: false,
            children: children.to_vec(),
        })
    };
    let nodes = ITEMS
        .iter()
        .map(|(title, children)| node(title, children))
        .collect::<Result<Vec<_>, _>>()?;
    let source = ffi::OutlineSource::new(mtm, nodes, ROOTS.to_vec());
    ffi::set_outline_source(&outline, Some(&source));
    scroll.setDocumentView(Some(&outline));
    content.addSubview(&scroll);
    outline.reloadData();
    scroll.tile();
    outline.sizeLastColumnToFit();
    Ok(Tree {
        name,
        scroll,
        outline,
        _source: source,
    })
}

/// A window, its content view and its trees.
type Trees = (Retained<NSWindow>, Retained<NSView>, Vec<Tree>);

/// A window with every tree of `TREES` whose name `wanted` takes.
fn window_of(pass: &Pass<'_>, wanted: impl Fn(&str) -> bool) -> Result<Trees, String> {
    let (window, content, _) = sheet_window(pass.mtm, CONTROLS_ORIGIN, CONTENT, false)?;
    let trees = TREES
        .into_iter()
        .filter(|(name, ..)| wanted(name))
        .map(|(name, source_list, image, origin)| {
            tree(pass, &content, name, source_list, image, origin)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((window, content, trees))
}

fn close_window(window: &NSWindow, other: Option<Retained<NSWindow>>, trees: &[Tree]) {
    for tree in trees {
        ffi::set_outline_source(&tree.outline, None);
    }
    close(window, other);
}

fn rows_error(tree: &Tree, wanted: isize) -> Result<(), String> {
    let rows = tree.outline.numberOfRows();
    if rows == wanted {
        Ok(())
    } else {
        Err(format!("{} has {rows} rows, not {wanted}", tree.name))
    }
}

fn focus(window: &NSWindow, tree: Option<&Tree>) -> Result<(), String> {
    let to = tree.map(|tree| {
        let table: &NSTableView = &tree.outline;
        table
    });
    let done = match to {
        Some(table) => window.makeFirstResponder(Some(table)),
        None => window.makeFirstResponder(None),
    };
    if done {
        Ok(())
    } else {
        Err("makeFirstResponder returned NO".to_owned())
    }
}

/// Select `row` alone in each tree, or nothing.
fn select(trees: &[Tree], row: Option<usize>) -> Result<(), String> {
    for tree in trees {
        let rows = row.map_or_else(NSIndexSet::new, NSIndexSet::indexSetWithIndex);
        tree.outline
            .selectRowIndexes_byExtendingSelection(&rows, false);
        let selected = tree.outline.numberOfSelectedRows();
        if selected != isize::from(row.is_some()) {
            return Err(format!("{} has {selected} rows selected", tree.name));
        }
    }
    Ok(())
}

/// Open every folder but Folder E, which a key closes: Left, and Right in a
/// right-to-left tree, where Left leaves it open.
fn open_folders(pass: &Pass<'_>, window: &NSWindow, trees: &[Tree]) -> Result<(), String> {
    for tree in trees {
        ffi::expand_all(&tree.outline);
        pass.settle(window, SETTLE_STEPS);
        rows_error(tree, ROWS_OPEN)?;
        select(std::slice::from_ref(tree), Some(CLOSED_ROW))?;
        focus(window, Some(tree))?;
        for code in [KEY_LEFT, KEY_RIGHT] {
            if tree.outline.numberOfRows() == ROWS {
                break;
            }
            if let Some(reason) = pass.posts_error(window, &[], true) {
                return Err(reason);
            }
            if !shots::post_key(code, CGEventFlags(0)) {
                return Err("a key CGEvent is NULL: not posted".to_owned());
            }
            pass.settle(window, SETTLE_STEPS.saturating_mul(2));
        }
        rows_error(tree, ROWS)?;
    }
    Ok(())
}

pub(super) fn holds(r: NSRect, p: NSPoint) -> bool {
    p.x >= r.origin.x
        && p.x < r.origin.x + r.size.width
        && p.y >= r.origin.y
        && p.y < r.origin.y + r.size.height
}

/// The middle of the arrow of `row`, on whole points, in Quartz's points.
fn arrow(pass: &Pass<'_>, tree: &Tree, row: usize) -> Result<NSPoint, String> {
    let row = isize::try_from(row).map_err(|e| e.to_string())?;
    let r = tree.outline.frameOfOutlineCellAtRow(row);
    if r.size.width <= 0.0 || r.size.height <= 0.0 {
        return Err(format!("{}: row {row} has no arrow", tree.name));
    }
    let middle = NSPoint::new(
        r.origin.x + r.size.width / 2.0,
        r.origin.y + r.size.height / 2.0,
    );
    if !holds(tree.outline.visibleRect(), middle) {
        return Err(format!("{}: row {row}'s arrow is not in view", tree.name));
    }
    let at = quartz_in(pass, &tree.outline, middle);
    Ok(NSPoint::new(at.x.floor(), at.y.floor()))
}

/// What the outline view and each of its rows report, every rect in the
/// outline view's coordinates.
fn tree_reads(tree: &Tree) -> Table {
    let o = &tree.outline;
    let mut t = Table::new();
    for (key, value) in [
        ("indentationPerLevel", o.indentationPerLevel()),
        ("rowHeight", o.rowHeight()),
    ] {
        out::put(&mut t, key, out::float(value));
    }
    out::put(&mut t, "intercellSpacing_wh", size(o.intercellSpacing()));
    out::put(&mut t, "style_raw", out::int_isize(o.style().0));
    out::put(
        &mut t,
        "effectiveStyle_raw",
        out::int_isize(o.effectiveStyle().0),
    );
    out::put(
        &mut t,
        "rowSizeStyle_raw",
        out::int_isize(o.rowSizeStyle().0),
    );
    out::put(
        &mut t,
        "effectiveRowSizeStyle_raw",
        out::int_isize(o.effectiveRowSizeStyle().0),
    );
    out::put(
        &mut t,
        "layout_direction",
        direction_text(o.userInterfaceLayoutDirection()),
    );
    out::put(
        &mut t,
        "scroll_view_screen_xywh",
        rect(timeline::screen_frame(&tree.scroll)),
    );
    let rows = (0..o.numberOfRows()).map(|row| {
        let mut r = Table::new();
        out::put(&mut r, "level", out::int_isize(o.levelForRow(row)));
        out::put(&mut r, "row_xywh", rect(o.rectOfRow(row)));
        out::put(
            &mut r,
            "outline_cell_xywh",
            rect(o.frameOfOutlineCellAtRow(row)),
        );
        out::put(&mut r, "cell_xywh", rect(o.frameOfCellAtColumn_row(0, row)));
        match o.viewAtColumn_row_makeIfNecessary(0, row, true) {
            Some(cell) => {
                for sub in cell.subviews().iter() {
                    let at = o.convertRect_fromView(sub.bounds(), Some(&sub));
                    if let Some(label) = sub.downcast_ref::<NSTextField>() {
                        out::put(&mut r, "text", out::text(label.stringValue().to_string()));
                        out::put(&mut r, "text_xywh", rect(at));
                        out::put(
                            &mut r,
                            "text_alignment_rect_xywh",
                            rect(o.convertRect_fromView(
                                label.alignmentRectForFrame(label.frame()),
                                Some(&cell),
                            )),
                        );
                    } else {
                        out::put(&mut r, "image_xywh", rect(at));
                    }
                }
            }
            None => out::put(&mut r, "text", out::unavailable("the row has no cell view")),
        }
        Value::Table(r)
    });
    out::put(&mut t, "rows", out::array(rows.collect()));
    t
}

/// The outline view drawn offscreen into a bitmap of 2 pixels a point.
fn drawn_2x(tree: &Tree, t: &mut Table, folder: &Folder, stem: &str) -> Result<(), String> {
    let stem = format!("{stem}-{}-2x", tree.name);
    let file = format!("{stem}.png");
    let drawn = reads::render_value(
        &tree.outline,
        2.0,
        &folder.dir.join(&file),
        &format!("{}/{file}", folder.rel),
    );
    if !drawn.is_table() {
        return Err(format!("{file}: {drawn}"));
    }
    out::put(t, &stem, drawn);
    Ok(())
}

/// Every state of the trees in the appearance the window has.
fn states(
    pass: &Pass<'_>,
    window: &NSWindow,
    trees: &[Tree],
    folder: &Folder,
) -> Result<Table, String> {
    let mut t = Table::new();
    let park = || arrived(pass.park(window, Parking::Controls)).map(|_| ());
    park()?;
    select(trees, None)?;
    focus(window, None)?;
    pass.settle(window, SETTLE_STEPS);
    for tree in trees {
        out::put_table(&mut t, tree.name, tree_reads(tree));
        drawn_2x(tree, &mut t, folder, "rest")?;
    }
    out::put(&mut t, "views", dialogs::subviews_value(window));
    picture(pass, window, &mut t, folder, "rest")?;

    for (name, row) in [("open", OPEN_ROW), ("closed", CLOSED_ROW)] {
        select(trees, Some(row))?;
        focus(window, None)?;
        pass.settle(window, SETTLE_STEPS);
        let stem = format!("selected-{name}-unfocused");
        picture(pass, window, &mut t, folder, &stem)?;
        for tree in trees {
            drawn_2x(tree, &mut t, folder, &stem)?;
        }
        for tree in trees {
            focus(window, Some(tree))?;
            pass.settle(window, SETTLE_STEPS);
            let stem = format!("selected-{name}-focused");
            drawn_2x(tree, &mut t, folder, &stem)?;
            let stem = format!("{stem}-{}", tree.name);
            picture(pass, window, &mut t, folder, &stem)?;
        }
    }
    select(trees, None)?;
    focus(window, None)?;

    for tree in trees {
        for (name, row) in [("open", OPEN_ROW), ("closed", CLOSED_ROW)] {
            let at = arrow(pass, tree, row)?;
            arrived(pass.move_cursor(window, pass.quartz(at)))?;
            let region = timeline::screen_frame(&tree.scroll);
            let stem = format!("pointer-{name}-{}", tree.name);
            grab(pass, region, &mut t, folder, &stem)?;
        }
    }
    for tree in trees {
        // The press on the closed folder opens it, the next one closes it.
        for (name, rows) in [("closed", ROWS_OPEN), ("open", ROWS)] {
            let at = arrow(pass, tree, CLOSED_ROW)?;
            let stem = format!("held-{name}-{}", tree.name);
            let file = format!("{stem}.png");
            let mut shot = Table::new();
            let taken = pass.click_at(
                &mut shot,
                window,
                &folder.dir,
                &folder.rel,
                &file,
                at,
                false,
                false,
            );
            if taken.is_none() {
                return Err(format!("{file}: {}", Value::Table(shot)));
            }
            out::put_table(&mut t, &stem, shot);
            pass.settle(window, SETTLE_STEPS.saturating_mul(3));
            rows_error(tree, rows)?;
        }
    }
    park()?;

    for tree in trees {
        tree.outline.setEnabled(false);
    }
    for (stem, row) in [("disabled", None), ("disabled-selected", Some(OPEN_ROW))] {
        select(trees, row)?;
        focus(window, None)?;
        pass.settle(window, SETTLE_STEPS);
        picture(pass, window, &mut t, folder, stem)?;
        for tree in trees {
            drawn_2x(tree, &mut t, folder, stem)?;
        }
    }
    for tree in trees {
        tree.outline.setEnabled(true);
    }
    select(trees, None)?;
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-tree`.
pub(super) fn tree_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match window_of(pass, |_| true) {
        Ok((window, _, trees)) => {
            let other = pass.present(&window, &mut Table::new());
            pass.settle(&window, SETTLE_STEPS);
            match open_folders(pass, &window, &trees) {
                Ok(()) => looks(pass, &window, &mut parts, "trees", |_, folder| {
                    states(pass, &window, &trees, folder)
                }),
                Err(reason) => parts.add("trees", Err(reason)),
            }
            close_window(&window, other, &trees);
        }
        Err(reason) => parts.add("trees", Err(reason)),
    }
    let mut t = parts.into_table(format!(
        "a titled window ({} x {} pt content from {}) of four view-based NSOutlineViews without a header, each in a scroll view of {} x {} pt (name, source list, image, origin: {TREES:?}): NSTableViewStylePlain or SourceList, each cell an NSTableCellView with a text field and, in the _image ones, before it an image view of {IMAGE} pt (a system symbol) as its imageView; both are placed at the cell's leading end side by side with no gap, so a place read back that is not so is AppKit's own layout. Items and children: {ITEMS:?}, roots {ROOTS:?}; every folder opened (expandItem:expandChildren:), then Folder E closed by a posted arrow key: row {OPEN_ROW} is an open folder, row {CLOSED_ROW} a closed one. Per appearance, per tree: its reads and its rows' rects in the outline view's coordinates (flipped); views: the window's views with their frames, the arrows' buttons among them; then the states, each a capture of the window (<state>.png) and, where named -2x, the outline view drawn into a bitmap of 2 pixels a point (cacheDisplayInRect:toBitmapImageRep:, offscreen, not a 2x display: what a visual effect view draws is not in it): rest; selected-<open or closed>-unfocused, that folder's row selected in each tree and no first responder, and -focused-<tree>, that tree the first responder; pointer-<open or closed>-<tree>: the cursor on that arrow, the tree's place on the screen at one pixel a point; held-<open or closed>-<tree>: row {CLOSED_ROW}'s arrow pressed, captured while the button is held, closed and, once the release opened it, open; disabled and disabled-selected (the open folder's row): setEnabled: NO",
        CONTENT.width,
        CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        TREE.width,
        TREE.height,
    ));
    out::put(
        &mut t,
        "application_layout_direction",
        direction_text(pass.app.userInterfaceLayoutDirection()),
    );
    t
}

// ── A folder opening and closing ────────────────────────────────────────────

/// When the recorded clicks press, how long they hold, and how long the
/// recording runs.
const OPEN_AT_MS: u64 = 1200;
const CLOSE_AT_MS: u64 = 3200;
const HOLD_MS: u64 = 60;
const SECONDS: u32 = 5;

/// The ticker's place, right of both trees.
const TICKER: NSRect = NSRect::new(NSPoint::new(440.0, 20.0), NSSize::new(8.0, 8.0));

/// `[macos.button_pass.remaining]`, case `last-tree-motion`.
pub(super) fn tree_motion_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match window_of(pass, |name| !name.ends_with("_image")) {
        Ok((window, content, trees)) => {
            let ticker = timeline::ticker(pass, &content, TICKER);
            let other = pass.present(&window, &mut Table::new());
            match appearance("aqua") {
                Ok(look) => window.setAppearance(Some(&look)),
                Err(reason) => parts.add("appearance", Err(reason)),
            }
            pass.settle(&window, SETTLE_STEPS);
            for tree in &trees {
                parts.add(tree.name, motion(pass, &window, &ticker, tree));
            }
            close_window(&window, other, &trees);
        }
        Err(reason) => parts.add("trees", Err(reason)),
    }
    parts.into_table(format!(
        "the trees plain and source_list of the case last-tree, in the same places and the light appearance, every folder closed (rows {ROWS_CLOSED}); per tree a recording (screencapture -v, {SECONDS} s, the cursor not shown, cut by the workflow to the tree's scroll view: aqua/tree-<tree>.mov) in which the first row's arrow is clicked {OPEN_AT_MS} ms after the recording's start, which opens it by two rows, and again at {CLOSE_AT_MS} ms, which closes it, each click held {HOLD_MS} ms; the ticker's box beside the trees flips so that every frame is a new one; the posts' measured times are in the recording's table. The environment's accessibility table says whether Reduce Motion was on",
    ))
}

fn motion(
    pass: &Pass<'_>,
    window: &NSWindow,
    ticker: &Retained<objc2_app_kit::NSBox>,
    tree: &Tree,
) -> Result<Table, String> {
    rows_error(tree, ROWS_CLOSED)?;
    let at = arrow(pass, tree, OPEN_ROW)?;
    arrived(pass.move_cursor(window, pass.quartz(at)))?;
    let mut posts = Vec::new();
    timeline::click(&mut posts, OPEN_AT_MS, HOLD_MS, at, "open");
    timeline::click(&mut posts, CLOSE_AT_MS, HOLD_MS, at, "close");
    let opened = std::cell::Cell::new(0);
    let rows = timeline::action(CLOSE_AT_MS.saturating_sub(200), "rows", || {
        opened.set(tree.outline.numberOfRows());
        out::int_isize(opened.get())
    });
    let scale = NSScreen::mainScreen(pass.mtm).map(|s| s.backingScaleFactor());
    let t = timeline::record(
        pass,
        window,
        ticker,
        scale,
        pass.out_dir,
        timeline::Recording {
            stem: format!("aqua/tree-{}", tree.name),
            crop: timeline::screen_frame(&tree.scroll),
            seconds: SECONDS,
            cursor: false,
            actions: vec![rows],
            posts,
            sample: None,
            sample_cursor: false,
        },
    );
    if t.get("recording").and_then(Value::as_str) != Some("exit 0") {
        return Err(format!("the recording: {}", Value::Table(t)));
    }
    let wanted = ROWS_CLOSED.saturating_add(2);
    if opened.get() != wanted {
        return Err(format!(
            "{} rows after the first click, not {wanted}: {}",
            opened.get(),
            Value::Table(t)
        ));
    }
    rows_error(tree, ROWS_CLOSED)?;
    Ok(t)
}

/// The tree's window, for the test that the park point lies outside what is
/// read of it.
#[cfg(test)]
pub(super) fn park_cases() -> Vec<super::ParkCase> {
    let left = TREES
        .iter()
        .map(|(_, _, _, origin)| origin.x)
        .fold(CONTENT.width, f64::min);
    vec![super::ParkCase {
        parking: Parking::Controls,
        window: "last-tree",
        content: CONTENT,
        crops: vec![(
            "every tree",
            super::from_origin(NSPoint::new(left, 0.0), CONTENT, 0.0),
        )],
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows the states press and select, by the items' table.
    #[test]
    fn the_rows_are_the_items_tables() {
        fn rows(item: usize, open: &dyn Fn(&str) -> bool, into: &mut Vec<&'static str>) {
            let Some((title, children)) = ITEMS.get(item) else {
                return;
            };
            into.push(title);
            if open(title) {
                for child in *children {
                    rows(*child, open, into);
                }
            }
        }
        let list = |open: &dyn Fn(&str) -> bool| {
            let mut all = Vec::new();
            for root in ROOTS {
                rows(root, open, &mut all);
            }
            all
        };
        let some = list(&|title| title != "Folder E");
        assert_eq!(isize::try_from(list(&|_| true).len()), Ok(ROWS_OPEN));
        assert_eq!(isize::try_from(list(&|_| false).len()), Ok(ROWS_CLOSED));
        assert_eq!(isize::try_from(some.len()), Ok(ROWS));
        assert_eq!(some.get(OPEN_ROW), Some(&"Folder A"));
        assert_eq!(some.get(CLOSED_ROW), Some(&"Folder E"));
    }
}
