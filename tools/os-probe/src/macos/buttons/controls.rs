//! The controls pass (`--button-pass --controls`): the controls other than
//! the push buttons (check boxes and radio buttons, enabled and disabled,
//! disclosure buttons, a pop-up, a text field, a segmented control, a
//! switch, a slider, two scroll views whose scrollers' knobs, legacy and
//! overlay, are the targets, two tables, a tab view, a split view, a box and
//! a toolbar button), one sheet of them in a titled window made key, each
//! enabled one hovered by a posted mouse-moved event and pressed by a real
//! mouse-down captured during the press, as the button pass
//! hovers and clicks its push buttons; then the toolbar sheet, the toolbar
//! button again in a window whose content view lies under its transparent
//! title bar; then the toolbar items sheet, that window with three image
//! items in its toolbar, the selected one, an unselected one and a disabled
//! one; then the toolbar states sheet, the toolbar button again over an
//! opaque title bar beside itself disabled, as a toggle on and off, and with
//! an image and no title or beside its title, those on and disabled too.
//! Every state is captured over the window's own background and
//! the three opaque backdrops, so each state's layer is solved
//! ([`super::layer`]). The analysis reads each control's part from the
//! layers at the rects this pass records.

pub(super) mod last;
pub(super) mod remaining;
pub(super) mod specimens;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadOnly, Message};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAttributedStringNSStringDrawing, NSBezelStyle,
    NSBox, NSBoxType, NSButton, NSButtonType, NSCellImagePosition, NSClipView, NSColorSpace,
    NSControl, NSControlSize, NSEvent, NSImage, NSPopUpButton, NSScrollView, NSScroller,
    NSScrollerPart, NSScrollerStyle, NSSegmentedControl, NSSlider, NSSliderCell, NSSplitView,
    NSSwitch, NSTabView, NSTabViewItem, NSTableCellView, NSTableColumn, NSTableView,
    NSTableViewStyle, NSTextField, NSTitlePosition, NSToolbar, NSToolbarItem, NSView,
    NSVisualEffectBlendingMode, NSVisualEffectView, NSWindow, NSWindowStyleMask,
};
use objc2_core_graphics::{CGEvent, CGEventTapLocation, CGScrollEventUnit};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize, NSString};
use toml::{Table, Value};

use super::{
    Backdrop, Case, DIFF_MARGIN, NO_WINDOW, Parking, Pass, Sheet, case_table, diff_table,
    from_top_left, px_ratio, sheet_window,
};
use crate::macos::layer::{PxRect, Rgba};
use crate::macos::{
    APPEARANCES, SETTLE_STEPS, control_common, ffi, ns, pixel_index, point_text, rect, rect_text,
    state_value,
};
use crate::out;

/// The sheet's window origin, in AppKit's screen points.
pub(super) const CONTROLS_ORIGIN: NSPoint = NSPoint::new(40.0, 60.0);

/// The sheet's content size, in points.
const CONTROLS_CONTENT: NSSize = NSSize::new(900.0, 540.0);

/// The rows of single controls, from the content's top: each row's height
/// (`place`'s).
const ROW_STEP: f64 = super::BUTTON_ROW_STEP;

/// The x of each column of the single controls' rows.
const COLUMN_X: [f64; 5] = [20.0, 180.0, 340.0, 520.0, 700.0];

/// The tables' scroll views, the tab view, the split view and the box, in
/// the content view's points.
const TABLE_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 20.0), NSSize::new(200.0, 120.0));
const SOURCE_LIST_FRAME: NSRect = NSRect::new(NSPoint::new(240.0, 20.0), NSSize::new(200.0, 120.0));
const TAB_VIEW_FRAME: NSRect = NSRect::new(NSPoint::new(460.0, 20.0), NSSize::new(260.0, 200.0));
const SPLIT_FRAME: NSRect = NSRect::new(NSPoint::new(740.0, 20.0), NSSize::new(140.0, 120.0));
const BOX_FRAME: NSRect = NSRect::new(NSPoint::new(740.0, 160.0), NSSize::new(140.0, 80.0));

/// The scroll views, a vertical scroller in the legacy style and one in the
/// overlay style, between the tables and the slider's row.
const SCROLL_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 180.0), NSSize::new(200.0, 120.0));
const OVERLAY_SCROLL_FRAME: NSRect =
    NSRect::new(NSPoint::new(240.0, 180.0), NSSize::new(200.0, 120.0));

/// The scroll views' document height, as a multiple of the scroll view's.
const SCROLL_DOCUMENT_FACTOR: f64 = 3.0;

/// The lines of each scroll `reveal` posts (down, then as many up), and the
/// run-loop steps after each.
const REVEAL_LINES: i32 = 1;
const REVEAL_STEPS: u32 = 2;

/// The toolbar sheet's content size, in points (its window at
/// `CONTROLS_ORIGIN`, the controls sheet's window closed by then): the
/// controls sheet's width, at which macOS 26 shows the toolbar's item in the
/// toolbar (at 320 pt it put the item in the overflow menu).
const TOOLBAR_CONTENT: NSSize = NSSize::new(CONTROLS_CONTENT.width, 120.0);

/// The toolbars' identifiers: one each, so AppKit does not keep the two in
/// step.
const CONTROLS_TOOLBAR_ID: &str = "NativeThemeOsProbeControls";
const TOOLBAR_SHEET_ID: &str = "NativeThemeOsProbeControlsToolbar";
const TOOLBAR_ITEMS_SHEET_ID: &str = "NativeThemeOsProbeControlsToolbarItems";
const TOOLBAR_STATES_SHEET_ID: &str = "NativeThemeOsProbeControlsToolbarStates";

/// One of the toolbar states sheet's specimens: the controls sheet's
/// toolbar button (`toolbar_bezel_button`) of `button_type`, set on or off,
/// enabled or not, and given the button pass's symbol image at `image`'s
/// position where it is set: in place of its title at `ImageOnly` (the title
/// set empty), beside it at `ImageLeading`.
struct Specimen {
    name: &'static str,
    setup: &'static str,
    button_type: NSButtonType,
    on: bool,
    enabled: bool,
    image: Option<NSCellImagePosition>,
    hover: bool,
    press: bool,
}

/// The toolbar states sheet's specimens, left to right, each the view of an
/// item of its own, a flexible space item between each two.
const TOOLBAR_SPECIMENS: [Specimen; 9] = [
    Specimen {
        name: "toolbar_button",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, the view of an NSToolbarItem (the controls sheet's toolbar button)",
        button_type: NSButtonType::MomentaryPushIn,
        on: false,
        enabled: true,
        image: None,
        hover: true,
        press: true,
    },
    Specimen {
        name: "toolbar_button_disabled",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, setEnabled: NO, the view of an NSToolbarItem",
        button_type: NSButtonType::MomentaryPushIn,
        on: false,
        enabled: false,
        image: None,
        hover: false,
        press: false,
    },
    Specimen {
        name: "toolbar_toggle_on",
        setup: "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleToolbar, state on, the view of an NSToolbarItem",
        button_type: NSButtonType::PushOnPushOff,
        on: true,
        enabled: true,
        image: None,
        hover: true,
        press: true,
    },
    Specimen {
        name: "toolbar_toggle_off",
        setup: "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleToolbar, state off, the view of an NSToolbarItem",
        button_type: NSButtonType::PushOnPushOff,
        on: false,
        enabled: true,
        image: None,
        hover: false,
        press: false,
    },
    Specimen {
        name: "toolbar_image",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, the symbol image, empty title, NSImageOnly, the view of an NSToolbarItem",
        button_type: NSButtonType::MomentaryPushIn,
        on: false,
        enabled: true,
        image: Some(NSCellImagePosition::ImageOnly),
        hover: true,
        // Pressed in run C (macOS 34: the pressed unchecked image-only
        // toolbar button).
        press: true,
    },
    Specimen {
        name: "toolbar_image_on",
        setup: "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleToolbar, state on, the symbol image, empty title, NSImageOnly, the view of an NSToolbarItem",
        button_type: NSButtonType::PushOnPushOff,
        on: true,
        enabled: true,
        image: Some(NSCellImagePosition::ImageOnly),
        hover: true,
        press: true,
    },
    Specimen {
        name: "toolbar_image_disabled",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, setEnabled: NO, the symbol image, empty title, NSImageOnly, the view of an NSToolbarItem",
        button_type: NSButtonType::MomentaryPushIn,
        on: false,
        enabled: false,
        image: Some(NSCellImagePosition::ImageOnly),
        hover: false,
        press: false,
    },
    Specimen {
        name: "toolbar_titled_image_on",
        setup: "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleToolbar, state on, the symbol image beside the title, NSImageLeading, the view of an NSToolbarItem",
        button_type: NSButtonType::PushOnPushOff,
        on: true,
        enabled: true,
        image: Some(NSCellImagePosition::ImageLeading),
        hover: true,
        press: true,
    },
    Specimen {
        name: "toolbar_titled_image_disabled",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, setEnabled: NO, the symbol image beside the title, NSImageLeading, the view of an NSToolbarItem",
        button_type: NSButtonType::MomentaryPushIn,
        on: false,
        enabled: false,
        image: Some(NSCellImagePosition::ImageLeading),
        hover: false,
        press: false,
    },
];

/// The toolbar items sheet's image items, left to right: identifier and
/// label. Every one is selectable; the first is made the selected one, the
/// last is disabled.
const TOOLBAR_ITEMS: [(&str, &str); 3] = [
    ("selected", "Selected"),
    ("unselected", "Unselected"),
    ("disabled", "Disabled"),
];

/// How deep the walk below an item's view goes for its label fields.
const ITEM_LABEL_DEPTH: u32 = 4;

/// The tables' rows and the column width.
const TABLE_ROWS: usize = 3;
const TABLE_COLUMN_WIDTH: f64 = 180.0;

/// The row the pass hovers and presses in each table.
const TABLE_TARGET_ROW: isize = 1;

/// The segmented control's segments, each this wide, segment 0 selected:
/// with three segments of one width the middle one's centre is the
/// control's.
const SEGMENTS: [&str; 3] = ["One", "Two", "Six"];
const SEGMENT_WIDTH: f64 = 60.0;

/// The titled disclosure button's width after it is sized to fit (which
/// leaves it the triangle's width): room for the triangle and the whole
/// title within its column.
const DISCLOSURE_WIDTH: f64 = 160.0;

/// The slider's width after it is sized to fit, its range and value.
const SLIDER_WIDTH: f64 = 160.0;
const SLIDER_VALUE: f64 = 50.0;

/// The tab view's tabs, the first selected; the pass hovers and presses
/// the second.
const TABS: [&str; 3] = ["One", "Two", "Three"];
const TAB_TARGET: usize = 1;

/// The step, in points, of the scan that finds each tab's rect with
/// `tabViewItemAtPoint:`.
const TAB_SCAN_STEP: f64 = 1.0;

/// The titles the controls show.
const TITLE: &str = "Button";
const CHECK_TITLE: &str = "Check";
const RADIO_TITLE: &str = "Radio";

/// The targets whose title is read (`title_reads`): the titled disclosure
/// button, the check boxes and the radio buttons.
const TITLED_TARGETS: [&str; 9] = [
    "disclosure",
    "checkbox_off",
    "checkbox_on",
    "radio_off",
    "radio_on",
    "checkbox_disabled_off",
    "checkbox_disabled_on",
    "radio_disabled_off",
    "radio_disabled_on",
];
const DISCLOSURE_TITLE: &str = "Details";

/// The link's text and address, and the untitled disclosure triangle's
/// left edge (row 4, right of the scroll views, above the tab view).
const LINK_TEXT: &str = "Link";
const LINK_URL: &str = "https://example.com";
const TRIANGLE_X: f64 = 460.0;
const FIELD_TEXT: &str = "Text";
const POPUP_ITEMS: [&str; 2] = ["Option", "Other"];
const ROW_TEXT: &str = "Row";

/// One place the pass hovers and presses.
struct Target {
    name: &'static str,
    /// The view the target lies in.
    view: Retained<NSView>,
    /// The part the target is, in the view's own coordinates.
    part: NSRect,
    /// Whether the backdrop shows behind the part (`place_targets`).
    over_backdrop: bool,
    /// Whether the pass hovers it.
    hover: bool,
    /// Whether the pass presses it.
    press: bool,
    /// Whether an Escape follows the mouse-up (the pop-up's menu).
    escape: bool,
    /// What the control is set back to after each press, with what it
    /// reads back into the press's table.
    reset: Reset,
    /// The scroll view whose scroller's knob the target is: its scrollers
    /// are flashed before each hovered and pressed capture.
    scroll: Option<Retained<NSScrollView>>,
}

/// A target's reset (`Target::reset`).
type Reset = Box<dyn Fn(&mut Table)>;

/// A target as `build` makes it: its part is found in its view
/// (`locate`) once the window is shown and settled.
struct Pending {
    name: &'static str,
    view: Retained<NSView>,
    part: Part,
    hover: bool,
    press: bool,
    escape: bool,
    reset: Reset,
}

/// How a target's part is found in its view.
#[derive(Clone, Copy)]
enum Part {
    /// The view's bounds.
    Bounds,
    /// A check box's indicator: its cell's `imageRectForBounds:`.
    Indicator,
    /// A titled button's triangle and title (`titled_part`).
    Titled,
    /// The middle segment of a segmented control of segments of one width.
    MiddleThird,
    /// A slider's knob: its cell's `knobRectFlipped:`.
    Knob,
    /// A table's row `TABLE_TARGET_ROW`: `rectOfRow:`.
    Row,
    /// The tab view's tab `TAB_TARGET` (`tab_rects`).
    Tab,
    /// A split view's divider: from the first pane's right edge,
    /// `dividerThickness` wide, the view's height.
    Divider,
    /// A scroll view's vertical scroller's knob: the scroller's
    /// `rectForPart:` of `NSScrollerKnob`, in the scroll view's coordinates.
    ScrollerKnob,
}

/// The tab view and each tab's rect in its coordinates, where found.
struct Tabs {
    view: Retained<NSTabView>,
    rects: Vec<Option<NSRect>>,
}

/// The objects the sheet's views need alive while it is captured, and the
/// views read once the window is shown.
struct Keep {
    _sources: Vec<Retained<ffi::TableSource>>,
    tables: Vec<Retained<NSTableView>>,
    _delegate: Retained<ffi::ToolbarDelegate>,
    tab_view: Retained<NSTabView>,
    /// The scroll views, each with its target's name and requested style.
    scrolls: Vec<(&'static str, NSScrollerStyle, Retained<NSScrollView>)>,
}

/// `--button-pass --controls`: the controls sheet, made key, captured per
/// appearance at rest, each target hovered and each target pressed.
pub(super) fn controls_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let (sheet, pending, keep) = match build(pass) {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    let mut shown = Table::new();
    for (name, style, scroll) in &keep.scrolls {
        out::put(
            &mut shown,
            name,
            out::text(scroller_style_name(scroll.scrollerStyle())),
        );
        scroll.setScrollerStyle(*style);
        scroll.tile();
        scroll_to_middle(scroll);
    }
    pass.settle(window, SETTLE_STEPS);

    sheet_reads(&mut t, &sheet);
    let frame_size = window.frame().size;
    let tabs = Tabs {
        rects: tab_rects(&keep.tab_view),
        view: keep.tab_view.clone(),
    };
    let mut placed = Table::new();
    let targets = place_targets(pending, &tabs.rects, &sheet, &mut placed, &|target, row| {
        if TITLED_TARGETS.contains(&target.name)
            && let Some(button) = target.view.downcast_ref::<NSButton>()
        {
            title_reads(row, button, frame_size);
        }
    });
    out::put_table(&mut t, "targets", placed);
    out::put_table(&mut t, "tabs", tabs_table(&tabs, frame_size));
    out::put_table(&mut t, "scroll_views", {
        let mut scroll_views = scroll_views_table(pass, &keep.scrolls);
        out::put_table(&mut scroll_views, "scrollerStyle_when_shown", shown);
        scroll_views
    });

    let scroll_reads = |row: &mut Table| {
        let mut styles = Table::new();
        for (name, style, scroll) in &keep.scrolls {
            let mut s = Table::new();
            out::put(
                &mut s,
                "scrollerStyle_read",
                out::text(scroller_style_name(scroll.scrollerStyle())),
            );
            scroll.setScrollerStyle(*style);
            scroll.tile();
            scroll_to_middle(scroll);
            out::put(
                &mut s,
                "scrollerStyle_after_set",
                out::text(scroller_style_name(scroll.scrollerStyle())),
            );
            out::put_table(&mut styles, name, s);
        }
        out::put_table(row, "scroll_views", styles);
    };
    appearances(pass, &sheet, &targets, &scroll_reads, &mut t);
    close(window, other);
    for table in &keep.tables {
        ffi::set_table_source(table, None);
    }
    window.setToolbar(None);
    drop(keep);
    out::put_table(&mut t, "toolbar_sheet", toolbar_sheet_table(pass));
    out::put_table(
        &mut t,
        "toolbar_items_sheet",
        toolbar_items_sheet_table(pass),
    );
    out::put_table(
        &mut t,
        "toolbar_states_sheet",
        toolbar_states_sheet_table(pass),
    );
    out::put_table(&mut t, "controls_more", more_sheet_table(pass));
    out::put_table(&mut t, "new_table_defaults", new_table_defaults(pass));
    out::put_table(&mut t, "scroll_edge", scroll_edge_table(pass));
    t
}

/// The scroll edge window's toolbar identifier, its document's stripes
/// (count and height in points) and how far the second capture scrolls.
const SCROLL_EDGE_TOOLBAR_ID: &str = "NativeThemeOsProbeScrollEdge";
const SCROLL_EDGE_STRIPES: u32 = 60;
const SCROLL_EDGE_STRIPE: f64 = 8.0;
const SCROLL_EDGE_SCROLL: f64 = 37.0;

/// Run C: a new NSTableView's and NSOutlineView's grid and stripe
/// defaults, as `init` leaves them (`list.grid_shown`, `alternate_rows`).
fn new_table_defaults(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(
            "NSTableView new and NSOutlineView new (no column, no data source, not in a window): gridStyleMask (raw bits), usesAlternatingRowBackgroundColors, style (raw), rowSizeStyle (raw), intercellSpacing, rowHeight",
        ),
    );
    let table = NSTableView::new(pass.mtm);
    let outline = objc2_app_kit::NSOutlineView::new(pass.mtm);
    let outline_table: &NSTableView = &outline;
    for (name, view) in [("NSTableView", &*table), ("NSOutlineView", outline_table)] {
        let mut r = Table::new();
        out::put(
            &mut r,
            "gridStyleMask_raw",
            super::raw(view.gridStyleMask().0),
        );
        out::put(
            &mut r,
            "usesAlternatingRowBackgroundColors",
            out::boolean(view.usesAlternatingRowBackgroundColors()),
        );
        out::put(&mut r, "style_raw", super::raw(view.style().0));
        out::put(
            &mut r,
            "rowSizeStyle_raw",
            super::raw(view.rowSizeStyle().0),
        );
        out::put(
            &mut r,
            "intercellSpacing_wh",
            crate::macos::size(view.intercellSpacing()),
        );
        out::put(&mut r, "rowHeight", out::float(view.rowHeight()));
        out::put_table(&mut t, name, r);
    }
    t
}

/// Run C's scroll edge (`layout.scroll_edge_fade`): a titled window whose
/// content view lies under its title bar (`FullSizeContentView`, the title
/// bar left opaque as AppKit draws it) with the toolbar sheet's toolbar
/// button in its toolbar, and an NSScrollView over the whole content view
/// whose document is `SCROLL_EDGE_STRIPES` stripes `SCROLL_EDGE_STRIPE` pt
/// high, black and white in turn; per appearance the window captured as
/// AppKit lays the scroll view out, and again with the clip view scrolled
/// `SCROLL_EDGE_SCROLL` pt further up the document.
fn scroll_edge_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(scroll_edge_method_text()));
    let mtm = pass.mtm;
    let (window, content, _backdrop) =
        match sheet_window(mtm, CONTROLS_ORIGIN, TOOLBAR_CONTENT, false) {
            Ok(parts) => parts,
            Err(reason) => {
                out::put(&mut t, "error", out::unavailable(reason));
                return t;
            }
        };
    window.setStyleMask(window.styleMask() | NSWindowStyleMask::FullSizeContentView);
    let (_button, delegate) = toolbar_with_button(mtm, &window, SCROLL_EDGE_TOOLBAR_ID);
    let bounds = content.bounds();
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), bounds);
    scroll.setHasVerticalScroller(true);
    let height = SCROLL_EDGE_STRIPE * f64::from(SCROLL_EDGE_STRIPES);
    let document = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(bounds.size.width, height),
        ),
    );
    for i in 0..SCROLL_EDGE_STRIPES {
        let stripe = NSBox::initWithFrame(
            NSBox::alloc(mtm),
            NSRect::new(
                NSPoint::new(0.0, f64::from(i) * SCROLL_EDGE_STRIPE),
                NSSize::new(bounds.size.width, SCROLL_EDGE_STRIPE),
            ),
        );
        stripe.setBoxType(NSBoxType::Custom);
        stripe.setTitlePosition(NSTitlePosition::NoTitle);
        stripe.setBorderWidth(0.0);
        let fill = if i % 2 == 0 {
            objc2_app_kit::NSColor::blackColor()
        } else {
            objc2_app_kit::NSColor::whiteColor()
        };
        stripe.setFillColor(&fill);
        document.addSubview(&stripe);
    }
    scroll.setDocumentView(Some(&document));
    content.addSubview(&scroll);
    let other = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    out::put(&mut t, "window_frame_xywh", rect(window.frame()));
    out::put(
        &mut t,
        "contentLayoutRect_xywh",
        rect(window.contentLayoutRect()),
    );
    out::put(&mut t, "content_bounds_xywh", rect(content.bounds()));
    out::put(
        &mut t,
        "automaticallyAdjustsContentInsets",
        out::boolean(scroll.automaticallyAdjustsContentInsets()),
    );
    let insets = scroll.contentInsets();
    out::put(
        &mut t,
        "contentInsets_tlbr",
        out::floats(&[insets.top, insets.left, insets.bottom, insets.right]),
    );
    let clip = scroll.contentView();
    for (key, name) in APPEARANCES {
        let Some(appearance) = NSAppearance::appearanceNamed(&ns(name)) else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        window.setAppearance(Some(&appearance));
        pass.settle(&window, SETTLE_STEPS);
        let dir = pass.out_dir.join(key).join("scroll_edge");
        let rel = format!("{key}/scroll_edge");
        let mut per = Table::new();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            out::put(
                &mut per,
                "error",
                out::unavailable(format!("cannot create {}: {e}", dir.display())),
            );
            out::put_table(&mut t, key, per);
            continue;
        }
        let _ = pass.park(&window, Parking::Controls);
        let start = clip.bounds().origin;
        for (state, dy) in [("laid_out", 0.0), ("scrolled", SCROLL_EDGE_SCROLL)] {
            clip.scrollToPoint(NSPoint::new(start.x, start.y + dy));
            scroll.reflectScrolledClipView(&clip);
            pass.settle(&window, SETTLE_STEPS);
            let mut s = Table::new();
            out::put(&mut s, "clip_bounds_xywh", rect(clip.bounds()));
            let _ = pass.shot(&window, &mut s, &dir, &rel, &format!("{state}.png"));
            out::put_table(&mut per, state, s);
        }
        clip.scrollToPoint(start);
        scroll.reflectScrolledClipView(&clip);
        out::put_table(&mut t, key, per);
    }
    window.setAppearance(None);
    close(&window, other);
    window.setToolbar(None);
    drop(delegate);
    t
}

fn scroll_edge_method_text() -> String {
    format!(
        "after the other sheets, a titled NSWindow ({} x {} pt content from {}, empty title) made as the controls sheet's, then given NSWindowStyleMaskFullSizeContentView (its content view under the title bar, titlebarAppearsTransparent left NO) and an NSToolbar (identifier {SCROLL_EDGE_TOOLBAR_ID}) holding the toolbar sheet's toolbar button; an NSScrollView over the content view's bounds (hasVerticalScroller, AppKit's content insets: automaticallyAdjustsContentInsets and contentInsets read) whose document view, as wide and {SCROLL_EDGE_STRIPES} x {SCROLL_EDGE_STRIPE} pt high, holds {SCROLL_EDGE_STRIPES} NSBoxes (custom, no border, no title) {SCROLL_EDGE_STRIPE} pt high, black (blackColor) from the document's origin and white (whiteColor) in turn; the window presented as the controls sheet's and read (frame, contentLayoutRect, content bounds); per appearance the cursor parked, then the window captured (screencapture -o -l, <appearance>/scroll_edge/laid_out.png) with the clip view as AppKit laid it out, and again (scrolled.png) after scrollToPoint: {SCROLL_EDGE_SCROLL} pt further in y and reflectScrolledClipView:, the clip view's bounds read with each; the clip view put back after",
        TOOLBAR_CONTENT.width,
        TOOLBAR_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
    )
}

/// The toolbar states sheet: the controls sheet's toolbar button beside
/// itself disabled, as a toggle on and off, and with the symbol image in
/// place of its title or beside it, on and disabled too, in a toolbar over
/// an opaque title bar as the
/// controls sheet's, captured as the toolbar sheet is.
fn toolbar_states_sheet_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(toolbar_states_method_text()));
    let (sheet, pending, buttons, delegate) = match build_toolbar_states_sheet(pass) {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    out::put(
        &mut t,
        "styleMask_fullSizeContentView",
        out::boolean(
            window
                .styleMask()
                .contains(NSWindowStyleMask::FullSizeContentView),
        ),
    );
    out::put(
        &mut t,
        "titlebarAppearsTransparent",
        out::boolean(window.titlebarAppearsTransparent()),
    );
    sheet_reads(&mut t, &sheet);
    let mut placed = Table::new();
    let targets = place_targets(pending, &[], &sheet, &mut placed, &|_, _| {});
    out::put_table(&mut t, "targets", placed);

    let button_reads = |row: &mut Table| {
        let mut states = Table::new();
        for (name, button) in &buttons {
            let mut s = Table::new();
            out::put(&mut s, "state", out::int_isize(button.state()));
            out::put(&mut s, "isEnabled", out::boolean(button.isEnabled()));
            out::put_table(&mut states, name, s);
        }
        out::put_table(row, "specimens", states);
    };
    appearances(pass, &sheet, &targets, &button_reads, &mut t);
    close(window, other);
    window.setToolbar(None);
    drop(delegate);
    t
}

/// The toolbar items sheet: the toolbar sheet's window with image items in
/// its toolbar, one of them the selected one and one disabled, captured as
/// the toolbar sheet is.
fn toolbar_items_sheet_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(toolbar_items_method_text()));
    let (sheet, toolbar, items, delegate) = match build_toolbar_items_sheet(pass) {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    sheet.backdrop.setFrame(sheet.content.bounds());
    pass.settle(window, SETTLE_STEPS);

    out::put(
        &mut t,
        "selectedItemIdentifier_when_shown",
        selected_identifier(&toolbar),
    );
    out::put(
        &mut t,
        "displayMode_raw",
        super::raw(toolbar.displayMode().0),
    );
    out::put(
        &mut t,
        "toolbarStyle_raw",
        super::raw(window.toolbarStyle().0),
    );
    let mut item_rows = Table::new();
    for item in &items {
        let mut row = Table::new();
        out::put(&mut row, "label", out::text(item.label().to_string()));
        out::put(&mut row, "isEnabled", out::boolean(item.isEnabled()));
        out::put(&mut row, "isBordered", out::boolean(item.isBordered()));
        out::put_table(&mut item_rows, &item.itemIdentifier().to_string(), row);
    }
    out::put_table(&mut t, "items", item_rows);
    sheet_reads(&mut t, &sheet);
    let frame_size = window.frame().size;
    let mut placed = Table::new();
    let views = item_views(window, frame_size);
    let targets = match &views {
        Ok(views) => {
            let pending = TOOLBAR_ITEMS
                .iter()
                .zip(views)
                .map(|((id, _), view)| {
                    let selected = *id == TOOLBAR_ITEMS[0].0;
                    let reselect = toolbar.clone();
                    Pending {
                        name: id,
                        view: view.clone(),
                        part: Part::Bounds,
                        hover: *id != TOOLBAR_ITEMS[2].0,
                        press: selected,
                        escape: false,
                        reset: Box::new(move |row: &mut Table| {
                            reselect.setSelectedItemIdentifier(Some(&ns(TOOLBAR_ITEMS[0].0)));
                            out::put(
                                row,
                                "selectedItemIdentifier_after_reset",
                                selected_identifier(&reselect),
                            );
                        }),
                    }
                })
                .collect();
            place_targets(pending, &[], &sheet, &mut placed, &|_, _| {})
        }
        Err(reason) => {
            out::put(&mut placed, "error", out::unavailable(reason.clone()));
            Vec::new()
        }
    };
    out::put_table(&mut t, "targets", placed);

    let label_reads = |row: &mut Table| {
        out::put(row, "selectedItemIdentifier", selected_identifier(&toolbar));
        if let Ok(views) = &views {
            out::put_table(row, "labels", label_fields(window, views, frame_size));
        }
    };
    appearances(pass, &sheet, &targets, &label_reads, &mut t);
    close(window, other);
    window.setToolbar(None);
    drop(delegate);
    t
}

/// The toolbar's `selectedItemIdentifier`, or `none`.
fn selected_identifier(toolbar: &NSToolbar) -> Value {
    out::text(
        toolbar
            .selectedItemIdentifier()
            .map_or_else(|| "none".to_owned(), |id| id.to_string()),
    )
}

/// The views AppKit made for the toolbar's image items (each
/// `NSToolbarImageView`'s superview), left to right, one per item of
/// `TOOLBAR_ITEMS`; an error naming what was found where their number is
/// not the items'.
fn item_views(window: &NSWindow, frame: NSSize) -> Result<Vec<Retained<NSView>>, String> {
    let root = window
        .contentView()
        .and_then(|c| ffi::superview(&c))
        .ok_or("the content view has no superview")?;
    let mut found = Vec::new();
    super::extras::collect_image_item_views(&root, 0, &mut found);
    let mut placed: Vec<(f64, Retained<NSView>)> = found
        .into_iter()
        .map(|view| (from_top_left(&view, frame).origin.x, view))
        .collect();
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    if placed.len() == TOOLBAR_ITEMS.len() {
        Ok(placed.into_iter().map(|(_, view)| view).collect())
    } else {
        Err(format!(
            "{} views with an NSToolbarImageView found for {} image items: {}",
            placed.len(),
            TOOLBAR_ITEMS.len(),
            placed
                .iter()
                .map(|(_, view)| describe_view(view, frame))
                .collect::<Vec<_>>()
                .join("; ")
        ))
    }
}

/// Per item, every NSTextField below its view (`ITEM_LABEL_DEPTH` deep):
/// its stringValue, isEnabled, frame and textColor resolved in sRGB under
/// the window's effective appearance (performAsCurrentDrawingAppearance:).
fn label_fields(window: &NSWindow, views: &[Retained<NSView>], frame: NSSize) -> Table {
    fn collect(view: &NSView, depth: u32, fields: &mut Vec<Retained<NSTextField>>) {
        if depth > ITEM_LABEL_DEPTH {
            return;
        }
        for sub in view.subviews().iter() {
            if let Some(field) = sub.downcast_ref::<NSTextField>() {
                fields.push(field.retain());
            }
            collect(&sub, depth.saturating_add(1), fields);
        }
    }
    let resolved = std::cell::RefCell::new(Table::new());
    {
        let block = block2::RcBlock::new(|| {
            let srgb = NSColorSpace::sRGBColorSpace();
            for ((id, _), view) in TOOLBAR_ITEMS.iter().zip(views) {
                let mut fields = Vec::new();
                collect(view, 0, &mut fields);
                let rows: Vec<Value> = fields
                    .iter()
                    .map(|field| {
                        let mut row = Table::new();
                        out::put(
                            &mut row,
                            "stringValue",
                            out::text(field.stringValue().to_string()),
                        );
                        out::put(&mut row, "isEnabled", out::boolean(field.isEnabled()));
                        out::put(
                            &mut row,
                            "frame_in_window_from_top_left_xywh",
                            rect(from_top_left(field, frame)),
                        );
                        out::put(
                            &mut row,
                            "textColor",
                            field.textColor().map_or_else(
                                || out::text("none"),
                                |colour| crate::macos::color_value(&colour, &srgb),
                            ),
                        );
                        Value::Table(row)
                    })
                    .collect();
                out::put(&mut resolved.borrow_mut(), id, out::array(rows));
            }
        });
        window
            .effectiveAppearance()
            .performAsCurrentDrawingAppearance(&block);
    }
    resolved.into_inner()
}

/// The toolbar sheet: a window whose content view lies under its
/// transparent title bar, so that the backdrop box lies under the toolbar
/// too and the toolbar button's layer is solved from the black and white
/// captures as the controls' are; the controls sheet's toolbar button,
/// captured as the controls sheet's targets are.
fn toolbar_sheet_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(toolbar_method_text()));
    let (sheet, pending, delegate) = match build_toolbar_sheet(pass) {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    sheet.backdrop.setFrame(sheet.content.bounds());
    pass.settle(window, SETTLE_STEPS);

    out::put(
        &mut t,
        "styleMask_fullSizeContentView",
        out::boolean(
            window
                .styleMask()
                .contains(NSWindowStyleMask::FullSizeContentView),
        ),
    );
    out::put(
        &mut t,
        "titlebarAppearsTransparent",
        out::boolean(window.titlebarAppearsTransparent()),
    );
    out::put(
        &mut t,
        "content_in_window_from_top_left_xywh",
        rect(from_top_left(&sheet.content, window.frame().size)),
    );
    sheet_reads(&mut t, &sheet);
    let mut placed = Table::new();
    let targets = place_targets(pending, &[], &sheet, &mut placed, &|_, _| {});
    out::put_table(&mut t, "targets", placed);

    appearances(pass, &sheet, &targets, &|_| {}, &mut t);
    close(window, other);
    window.setToolbar(None);
    drop(delegate);
    t
}

/// The sheet's cases (`controls`), the window's backing scale and frame, and
/// the point the backdrop is read at.
fn sheet_reads(t: &mut Table, sheet: &Sheet) {
    let window = &sheet.window;
    let frame_size = window.frame().size;
    let mut buttons = Table::new();
    for case in &sheet.cases {
        out::put_table(&mut buttons, &case.name, case_table(case, frame_size));
    }
    out::put_table(t, "controls", buttons);
    out::put(
        t,
        "window_backingScaleFactor",
        out::float(window.backingScaleFactor()),
    );
    out::put(t, "window_frame_xywh", rect(window.frame()));
    out::put(
        t,
        "backdrop_point_xy",
        out::floats(&[sheet.backdrop_point().x, sheet.backdrop_point().y]),
    );
}

/// Each pending target's part found (`locate`): the targets found, and in
/// `placed` each target's place (with `extra`'s reads) or its error.
fn place_targets(
    pending: Vec<Pending>,
    tab_rects: &[Option<NSRect>],
    sheet: &Sheet,
    placed: &mut Table,
    extra: &dyn Fn(&Target, &mut Table),
) -> Vec<Target> {
    let frame_size = sheet.window.frame().size;
    let backdrop_rect = from_top_left(&sheet.backdrop, frame_size);
    let mut targets: Vec<Target> = Vec::new();
    let mut rows: Vec<(&'static str, Table)> = Vec::new();
    for p in pending {
        match locate(&p, tab_rects) {
            Ok(part) => {
                let knob = matches!(p.part, Part::ScrollerKnob);
                let (behind, described) = behind_part(
                    &p.view,
                    part,
                    &sheet.content,
                    &sheet.backdrop,
                    knob,
                    frame_size,
                );
                let covered = covering(&behind);
                let over_backdrop = contains(backdrop_rect, in_window(&p.view, part, frame_size))
                    && covered.is_empty();
                let target = Target {
                    name: p.name,
                    scroll: if knob {
                        p.view
                            .downcast_ref::<NSScrollView>()
                            .map(|scroll| scroll.retain())
                    } else {
                        None
                    },
                    view: p.view,
                    part,
                    over_backdrop,
                    hover: p.hover,
                    press: p.press,
                    escape: p.escape,
                    reset: p.reset,
                };
                let mut row = target_table(&target, frame_size);
                out::put(&mut row, "over_backdrop", out::boolean(over_backdrop));
                if !covered.is_empty() {
                    out::put(
                        &mut row,
                        "backdrop_covered_by",
                        out::array(covered.into_iter().map(out::text).collect()),
                    );
                }
                out::put(&mut row, "behind_part", out::array(described));
                if let Some(table) = target.view.downcast_ref::<NSTableView>()
                    && let Some(scroll) = table.enclosingScrollView()
                {
                    out::put(
                        &mut row,
                        "enclosing_scroll_view_tree",
                        out::array(view_tree(&scroll, frame_size)),
                    );
                }
                extra(&target, &mut row);
                rows.push((target.name, row));
                targets.push(target);
            }
            Err(reason) => {
                let mut row = Table::new();
                out::put(
                    &mut row,
                    "class",
                    out::text(p.view.class().name().to_string_lossy()),
                );
                out::put(
                    &mut row,
                    "view_in_window_from_top_left_xywh",
                    if p.view.window().is_some() {
                        rect(from_top_left(&p.view, frame_size))
                    } else {
                        out::unavailable(NO_WINDOW)
                    },
                );
                out::put(&mut row, "error", out::unavailable(reason));
                out::put_table(placed, p.name, row);
            }
        }
    }
    for (name, row) in rows {
        out::put_table(placed, name, row);
    }
    targets
}

/// Per appearance, `reads` (what the sheet reads once the appearance is
/// set, before its states) and the sheet's states (`appearance_table`).
fn appearances(
    pass: &Pass<'_>,
    sheet: &Sheet,
    targets: &[Target],
    reads: &dyn Fn(&mut Table),
    t: &mut Table,
) {
    let window = &sheet.window;
    for (key, name) in APPEARANCES {
        let Some(appearance) = NSAppearance::appearanceNamed(&ns(name)) else {
            out::put(
                t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        window.setAppearance(Some(&appearance));
        sheet.content.setNeedsDisplay(true);
        pass.settle(window, SETTLE_STEPS);
        let mut read = Table::new();
        reads(&mut read);
        pass.settle(window, SETTLE_STEPS);
        let mut states = appearance_table(pass, sheet, targets, key);
        for (k, v) in read {
            states.insert(k, v);
        }
        out::put_table(t, key, states);
    }
    window.setAppearance(None);
}

/// The sheet's window and the mode's other window, if any, ordered out and
/// closed.
pub(super) fn close(window: &NSWindow, other: Option<Retained<NSWindow>>) {
    window.orderOut(None);
    window.close();
    if let Some(other) = other {
        other.orderOut(None);
        other.close();
    }
}

/// Each scroll view's scroller style, requested and read back, and its
/// vertical scroller's state once the window is shown and settled; and the
/// system's preferred scroller style.
fn scroll_views_table(
    pass: &Pass<'_>,
    scrolls: &[(&'static str, NSScrollerStyle, Retained<NSScrollView>)],
) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "NSScroller_preferredScrollerStyle",
        out::text(scroller_style_name(NSScroller::preferredScrollerStyle(
            pass.mtm,
        ))),
    );
    for (name, requested, scroll) in scrolls {
        let mut row = Table::new();
        out::put(
            &mut row,
            "scrollerStyle_requested",
            out::text(scroller_style_name(*requested)),
        );
        out::put(
            &mut row,
            "scrollerStyle",
            out::text(scroller_style_name(scroll.scrollerStyle())),
        );
        out::put(
            &mut row,
            "drawsBackground",
            out::boolean(scroll.drawsBackground()),
        );
        out::put(
            &mut row,
            "contentView_drawsBackground",
            out::boolean(scroll.contentView().drawsBackground()),
        );
        match scroll.verticalScroller() {
            Some(scroller) => {
                out::put(
                    &mut row,
                    "verticalScroller_scrollerStyle",
                    out::text(scroller_style_name(scroller.scrollerStyle())),
                );
                out::put(
                    &mut row,
                    "verticalScroller_isHidden",
                    out::boolean(scroller.isHidden()),
                );
                out::put(
                    &mut row,
                    "verticalScroller_alphaValue",
                    out::float(scroller.alphaValue()),
                );
                out::put(
                    &mut row,
                    "verticalScroller_knobProportion",
                    out::float(scroller.knobProportion()),
                );
                out::put(
                    &mut row,
                    "verticalScroller_doubleValue",
                    out::float(scroller.doubleValue()),
                );
            }
            None => out::put(
                &mut row,
                "verticalScroller",
                out::unavailable("the scroll view has no vertical scroller"),
            ),
        }
        out::put_table(&mut t, name, row);
    }
    t
}

/// A scroller style's name.
fn scroller_style_name(style: NSScrollerStyle) -> String {
    match style {
        NSScrollerStyle::Legacy => "NSScrollerStyleLegacy".to_owned(),
        NSScrollerStyle::Overlay => "NSScrollerStyleOverlay".to_owned(),
        NSScrollerStyle(other) => format!("unknown ({other})"),
    }
}

/// One appearance: normal, highlighted (`highlight:` on the NSButtons), and
/// per target hovered and pressed, each over every backdrop.
fn appearance_table(pass: &Pass<'_>, sheet: &Sheet, targets: &[Target], key: &str) -> Table {
    let mut t = Table::new();
    let (dir, rel) = sheet.folder(pass.out_dir, key);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        out::put(
            &mut t,
            "error",
            out::unavailable(format!("cannot create {}: {e}", dir.display())),
        );
        return t;
    }
    let window = &sheet.window;
    let all: Vec<&Case> = sheet.cases.iter().collect();

    let mut normal = Table::new();
    out::put_table(&mut normal, "cursor", pass.park(window, Parking::Controls));
    let normal_shots = pass.shots(sheet, &mut normal, &dir, &rel, "normal", &all, false, None);
    out::put_table(
        &mut normal,
        "backdrop_shows",
        backdrop_shows(
            targets,
            normal_shots.black.as_ref(),
            normal_shots.white.as_ref(),
            window.frame().size,
        ),
    );
    let normal_rgba = normal_shots.window;
    out::put_table(&mut t, "normal", normal);

    let mut highlighted = Table::new();
    for case in &sheet.cases {
        if let Some(b) = &case.button
            && b.window().is_some()
        {
            b.highlight(true);
        }
    }
    pass.settle(window, SETTLE_STEPS);
    let lit: Vec<Value> = sheet
        .cases
        .iter()
        .filter(|c| {
            c.button
                .as_ref()
                .and_then(|b| b.cell())
                .is_some_and(|cell| cell.isHighlighted())
        })
        .map(|c| out::text(c.name.clone()))
        .collect();
    out::put(&mut highlighted, "cells_highlighted", out::array(lit));
    pass.shots(
        sheet,
        &mut highlighted,
        &dir,
        &rel,
        "highlighted",
        &all,
        false,
        None,
    );
    for case in &sheet.cases {
        if let Some(b) = &case.button {
            b.highlight(false);
        }
    }
    pass.settle(window, SETTLE_STEPS);
    out::put_table(&mut t, "highlighted", highlighted);

    let frame = window.frame().size;
    let mut hovered = Table::new();
    for target in targets.iter().filter(|target| target.hover) {
        let stem = format!("hovered-{}", target.name);
        let (mut h, rgba) = if target.scroll.is_some() {
            over_backdrops(pass, sheet, &dir, &rel, &stem, &|sub, file| {
                out::put_table(
                    sub,
                    "cursor",
                    pass.move_cursor(window, screen_point(window, target)),
                );
                reveal(pass, window, target, sub);
                pass.shot(window, sub, &dir, &rel, file)
            })
        } else {
            let mut h = Table::new();
            out::put_table(
                &mut h,
                "cursor",
                pass.move_cursor(window, screen_point(window, target)),
            );
            let rgba = pass
                .shots(sheet, &mut h, &dir, &rel, &stem, &[], false, None)
                .window;
            (h, rgba)
        };
        knob_drawn(&mut h, target, rgba.as_ref(), frame);
        out::put(
            &mut h,
            "diff_from_normal",
            compare(normal_rgba.as_ref(), rgba.as_ref(), target, frame),
        );
        out::put_table(&mut hovered, target.name, h);
    }
    out::put_table(
        &mut hovered,
        "cursor_parked",
        pass.park(window, Parking::Controls),
    );
    out::put_table(&mut t, "hovered", hovered);

    let mut pressed = Table::new();
    for target in targets.iter().filter(|target| target.press) {
        let p = press_table(pass, sheet, target, &dir, &rel, normal_rgba.as_ref());
        out::put_table(&mut pressed, target.name, p);
    }
    out::put_table(
        &mut pressed,
        "cursor_parked",
        pass.park(window, Parking::Controls),
    );
    out::put_table(&mut t, "pressed", pressed);
    t
}

/// One target pressed over every backdrop in turn (a press per backdrop,
/// the control set back after each), and the press's layer solved from the
/// black and white captures.
fn press_table(
    pass: &Pass<'_>,
    sheet: &Sheet,
    target: &Target,
    dir: &std::path::Path,
    rel: &str,
    normal: Option<&Rgba>,
) -> Table {
    let window = &sheet.window;
    let frame = window.frame().size;
    let stem = format!("clicked-{}", target.name);
    let (mut t, window_rgba) = over_backdrops(pass, sheet, dir, rel, &stem, &|sub, file| {
        let at = screen_point(window, target);
        out::put_table(sub, "cursor", pass.move_cursor(window, at));
        reveal(pass, window, target, sub);
        let rgba = pass.click_at(
            sub,
            window,
            dir,
            rel,
            file,
            pass.quartz(at),
            target.escape,
            sheet.settled,
        );
        out::put(
            sub,
            "firstResponder_class_after_press",
            first_responder(window),
        );
        (target.reset)(sub);
        rgba
    });
    knob_drawn(&mut t, target, window_rgba.as_ref(), frame);
    out::put(
        &mut t,
        "diff_from_normal",
        compare(normal, window_rgba.as_ref(), target, frame),
    );
    t
}

/// One state captured over every backdrop in turn: per backdrop the
/// backdrop shown, then `capture`, given the backdrop's table and the file
/// (`<stem>[-over-<backdrop>].png`), sets the state and takes the capture,
/// in which the backdrop is then read; and the state's layer solved from
/// the black and white captures. The state's table and its capture over the
/// window's background.
fn over_backdrops(
    pass: &Pass<'_>,
    sheet: &Sheet,
    dir: &std::path::Path,
    rel: &str,
    stem: &str,
    capture: &dyn Fn(&mut Table, &str) -> Option<Rgba>,
) -> (Table, Option<Rgba>) {
    let window = &sheet.window;
    let frame = window.frame().size;
    let point = sheet.backdrop_point();
    let mut t = Table::new();
    let mut captured: Vec<(Backdrop, Option<Rgba>, Option<[u8; 4]>)> = Vec::new();
    for backdrop in Backdrop::ALL {
        sheet.show(backdrop);
        pass.settle(window, SETTLE_STEPS);
        let mut sub = Table::new();
        if let Some(b) = backdrop.byte() {
            out::put(
                &mut sub,
                "requested",
                out::text(crate::macos::layer::hex([b, b, b, 0xff])),
            );
        }
        if sheet.settled {
            out::put(&mut sub, "backdrop", out::text(backdrop.key()));
        }
        let file = format!("{stem}{}.png", backdrop.suffix());
        let rgba = capture(&mut sub, &file);
        pass.settle(window, SETTLE_STEPS);
        let sampled = rgba.as_ref().and_then(|rgba| {
            let ratio = px_ratio(rgba.width, frame.width);
            let x = pixel_index(point.x, ratio, isize::try_from(rgba.width).ok()?)?;
            let y = pixel_index(point.y, ratio, isize::try_from(rgba.height).ok()?)?;
            rgba.pixel(usize::try_from(x).ok()?, usize::try_from(y).ok()?)
        });
        match sampled {
            Some(raw) => out::put(
                &mut sub,
                "backdrop_raw",
                out::text(crate::macos::layer::hex(raw)),
            ),
            None => out::put(
                &mut sub,
                "backdrop_raw",
                out::unavailable("no capture, or the point lies outside it"),
            ),
        }
        out::put_table(&mut t, backdrop.key(), sub);
        captured.push((backdrop, rgba, sampled));
    }
    sheet.show(Backdrop::Window);
    pass.settle(window, SETTLE_STEPS);

    let find = |b: Backdrop| {
        captured
            .iter()
            .find(|(k, _, _)| *k == b)
            .and_then(|(_, rgba, raw)| Some((rgba.as_ref()?, (*raw)?)))
    };
    let layer = match (find(Backdrop::Black), find(Backdrop::White)) {
        (Some(black), Some(white)) => {
            pass.layer(
                sheet,
                dir,
                rel,
                stem,
                &[],
                false,
                [black, white],
                [find(Backdrop::Grey), find(Backdrop::Window)],
                None,
            )
            .0
        }
        _ => {
            let mut l = Table::new();
            out::put(
                &mut l,
                "error",
                out::unavailable("the black or white capture or its backdrop is missing"),
            );
            l
        }
    };
    out::put_table(&mut t, "layer", layer);
    let window_rgba = captured
        .into_iter()
        .find(|(k, _, _)| *k == Backdrop::Window)
        .and_then(|(_, rgba, _)| rgba);
    (t, window_rgba)
}

/// The class of the window's first responder, or "nil".
fn first_responder(window: &NSWindow) -> Value {
    match window.firstResponder() {
        Some(responder) => out::text(responder.class().name().to_string_lossy()),
        None => out::text("nil"),
    }
}

/// Show the scrollers of the target's scroll view, where it has one, for
/// the capture that follows (an overlay scroller's knob is drawn only while
/// shown): with the cursor over it, where the window under the cursor is the
/// probe's (read before each scroll; where it is not, that scroll is not
/// posted and is the reveal's error), a scroll of `REVEAL_LINES` lines with
/// a positive `wheel1` and one of as many with a negative one posted at the
/// cursor, each followed by `REVEAL_STEPS` steps and the vertical
/// scroller's `doubleValue` read; then the scroll view scrolled to its
/// middle again and `flashScrollers`; into `t.reveal`.
fn reveal(pass: &Pass<'_>, window: &NSWindow, target: &Target, t: &mut Table) {
    let Some(scroll) = &target.scroll else {
        return;
    };
    let mut r = Table::new();
    match scroll.verticalScroller() {
        Some(scroller) => out::put(
            &mut r,
            "verticalScroller_doubleValue_before",
            out::float(scroller.doubleValue()),
        ),
        None => out::put(
            &mut r,
            "error",
            out::unavailable("the scroll view has no vertical scroller"),
        ),
    }
    let mut scrolls = Vec::new();
    for lines in [REVEAL_LINES, -REVEAL_LINES] {
        let mut s = Table::new();
        out::put(&mut s, "wheel1", out::int(i64::from(lines)));
        let under = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(
            NSEvent::mouseLocation(),
            0,
            pass.mtm,
        );
        let ours = under == window.windowNumber();
        out::put(&mut s, "window_under_cursor_is_ours", out::boolean(ours));
        if ours {
            let event =
                CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, lines, 0, 0);
            out::put(&mut s, "created", out::boolean(event.is_some()));
            match event.as_deref() {
                Some(event) => {
                    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(event));
                    pass.settle(window, REVEAL_STEPS);
                }
                None => out::put(
                    &mut s,
                    "error",
                    out::unavailable("the scroll-wheel CGEvent is NULL: the scroll is not posted"),
                ),
            }
        } else {
            out::put(
                &mut s,
                "error",
                out::unavailable(format!(
                    "the window under the cursor is window {under}, not the probe's {}: the scroll is not posted",
                    window.windowNumber()
                )),
            );
        }
        if let Some(scroller) = scroll.verticalScroller() {
            out::put(
                &mut s,
                "verticalScroller_doubleValue_after",
                out::float(scroller.doubleValue()),
            );
        }
        scrolls.push(Value::Table(s));
    }
    out::put(&mut r, "scrolls", out::array(scrolls));
    scroll_to_middle(scroll);
    scroll.flashScrollers();
    out::put_table(t, "reveal", r);
}

/// For a scroller knob's target, whether its knob is drawn in `capture`
/// (the state's capture over the window's background): the pixels of the
/// knob's own rect (the vertical scroller's `rectForPart:` of
/// `NSScrollerKnob`, read now, the view scrolled as at the capture) that
/// differ from the scroll view's background, read at the middle of the
/// scroll view's clip view, into `t.knob_drawn`; where none does, the
/// target's `error` in `t`.
fn knob_drawn(t: &mut Table, target: &Target, capture: Option<&Rgba>, frame: NSSize) {
    let Some(scroll) = &target.scroll else {
        return;
    };
    let Some(rgba) = capture else {
        out::put(t, "knob_drawn", out::unavailable("no capture"));
        return;
    };
    let Some(scroller) = scroll.verticalScroller() else {
        let reason = out::unavailable("the scroll view has no vertical scroller");
        out::put(t, "knob_drawn", reason.clone());
        out::put(t, "error", reason);
        return;
    };
    let knob = in_window(
        &target.view,
        scroller.convertRect_toView(
            scroller.rectForPart(NSScrollerPart::Knob),
            Some(&target.view),
        ),
        frame,
    );
    let clip = scroll.contentView().frame();
    let middle = in_window(
        &target.view,
        NSRect::new(
            NSPoint::new(
                clip.origin.x + clip.size.width / 2.0,
                clip.origin.y + clip.size.height / 2.0,
            ),
            NSSize::new(0.0, 0.0),
        ),
        frame,
    )
    .origin;
    let ratio = px_ratio(rgba.width, frame.width);
    let background = (|| {
        let x = pixel_index(middle.x, ratio, isize::try_from(rgba.width).ok()?)?;
        let y = pixel_index(middle.y, ratio, isize::try_from(rgba.height).ok()?)?;
        rgba.pixel(usize::try_from(x).ok()?, usize::try_from(y).ok()?)
    })();
    let part =
        ratio.and_then(|ratio| PxRect::from_points(knob, 0.0, ratio, rgba.width, rgba.height));
    let (Some(background), Some(part)) = (background, part) else {
        let reason =
            out::unavailable("the background point or the knob's rect lies outside the capture");
        out::put(t, "knob_drawn", reason.clone());
        out::put(t, "error", reason);
        return;
    };
    let differing = differing_from(rgba, &part, background);
    let mut k = Table::new();
    out::put(&mut k, "knob_in_window_from_top_left_xywh", rect(knob));
    out::put(
        &mut k,
        "background_in_window_from_top_left_xy",
        out::floats(&[middle.x, middle.y]),
    );
    out::put(
        &mut k,
        "background_raw",
        out::text(crate::macos::layer::hex(background)),
    );
    out::put(&mut k, "part_px_xywh", part.value());
    out::put(&mut k, "differing_pixels", out::int(differing));
    out::put_table(t, "knob_drawn", k);
    if differing == 0 {
        out::put(
            t,
            "error",
            out::unavailable(
                "the knob is not drawn: no pixel of its rect differs from the scroll view's background",
            ),
        );
    }
}

/// The pixels of `part` in `rgba` that differ from `colour`.
fn differing_from(rgba: &Rgba, part: &PxRect, colour: [u8; 4]) -> i64 {
    let mut differing: i64 = 0;
    for y in part.y0..part.y1 {
        for x in part.x0..part.x1 {
            if rgba.pixel(x, y).is_some_and(|p| p != colour) {
                differing = differing.saturating_add(1);
            }
        }
    }
    differing
}

/// The pixels of `part` that both `a` and `b` hold, and those of them that
/// differ between the two.
fn differing_between(a: &Rgba, b: &Rgba, part: &PxRect) -> (i64, i64) {
    let (mut pixels, mut differing): (i64, i64) = (0, 0);
    for y in part.y0..part.y1 {
        for x in part.x0..part.x1 {
            if let (Some(p), Some(q)) = (a.pixel(x, y), b.pixel(x, y)) {
                pixels = pixels.saturating_add(1);
                if p != q {
                    differing = differing.saturating_add(1);
                }
            }
        }
    }
    (pixels, differing)
}

/// Per target, the pixels of its part that differ between the normal
/// captures over the black and the white backdrop (where the backdrop shows
/// through, they do), beside its `over_backdrop`; where `over_backdrop` is
/// true and none differs, the target's `error`: something opaque the
/// covering set misses lies behind the part, or the part itself is drawn
/// opaque over its whole rect.
fn backdrop_shows(
    targets: &[Target],
    black: Option<&Rgba>,
    white: Option<&Rgba>,
    frame: NSSize,
) -> Table {
    let mut t = Table::new();
    let (Some(black), Some(white)) = (black, white) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the normal capture over the black or the white backdrop is missing"),
        );
        return t;
    };
    let ratio = px_ratio(black.width, frame.width);
    for target in targets {
        let mut row = Table::new();
        out::put(
            &mut row,
            "over_backdrop",
            out::boolean(target.over_backdrop),
        );
        let part = ratio.and_then(|ratio| {
            PxRect::from_points(
                in_window(&target.view, target.part, frame),
                0.0,
                ratio,
                black.width,
                black.height,
            )
        });
        match part {
            Some(part) => {
                let (pixels, differing) = differing_between(black, white, &part);
                out::put(&mut row, "part_px_xywh", part.value());
                out::put(&mut row, "pixels", out::int(pixels));
                out::put(&mut row, "differing_pixels", out::int(differing));
                if target.over_backdrop && differing == 0 {
                    out::put(
                        &mut row,
                        "error",
                        out::unavailable(
                            "over_backdrop is true, yet no pixel of the part differs between the black and white captures: either something opaque that the covering set misses lies behind it, or the part itself is drawn opaque over its whole rect",
                        ),
                    );
                }
            }
            None => out::put(
                &mut row,
                "error",
                out::unavailable("the part lies outside the captures"),
            ),
        }
        out::put_table(&mut t, target.name, row);
    }
    t
}

/// The two captures compared inside the target's view's frame grown by
/// `DIFF_MARGIN`.
fn compare(a: Option<&Rgba>, b: Option<&Rgba>, target: &Target, frame: NSSize) -> Value {
    match (a, b) {
        (Some(a), Some(b)) => diff_table(a, b, from_top_left(&target.view, frame), frame),
        _ => out::unavailable("a capture is missing"),
    }
}

/// The target's part's centre in AppKit's screen points.
fn screen_point(window: &NSWindow, target: &Target) -> NSPoint {
    let p = &target.part;
    let local = NSPoint::new(
        p.origin.x + p.size.width / 2.0,
        p.origin.y + p.size.height / 2.0,
    );
    window.convertPointToScreen(target.view.convertPoint_toView(local, None))
}

/// `r`, in `view`'s coordinates, in the window frame's points from its top
/// left.
fn in_window(view: &NSView, r: NSRect, frame: NSSize) -> NSRect {
    let w = view.convertRect_toView(r, None);
    NSRect::new(
        NSPoint::new(w.origin.x, frame.height - w.origin.y - w.size.height),
        w.size,
    )
}

/// Where a target lies: its view's class and frame and its part, in the
/// window frame's points from its top left.
fn target_table(target: &Target, frame: NSSize) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "class",
        out::text(target.view.class().name().to_string_lossy()),
    );
    out::put(
        &mut t,
        "view_in_window_from_top_left_xywh",
        rect(from_top_left(&target.view, frame)),
    );
    out::put(
        &mut t,
        "part_in_window_from_top_left_xywh",
        rect(in_window(&target.view, target.part, frame)),
    );
    out::put(&mut t, "hovered", out::boolean(target.hover));
    out::put(&mut t, "pressed", out::boolean(target.press));
    t
}

/// A view drawn behind a target's part, as `covering` reads it.
#[derive(Debug, Clone, PartialEq)]
enum Behind {
    /// A scroll view or clip view, and whether it draws its background.
    Background { class: String, draws: bool },
    /// A visual effect view: its material is drawn behind the part.
    Effect { class: String },
    /// A table view and the alpha, in sRGB, of the background colour it
    /// draws behind its rows; `None` where the colour has no sRGB form.
    Table { class: String, alpha: Option<f64> },
    /// The scroller whose knob is the part, and whether its style is
    /// legacy: a legacy scroller draws its knob slot behind its knob.
    Scroller { class: String, legacy: bool },
    /// Any other view.
    Other { class: String },
}

/// The views of `behind` that are drawn over the backdrop where the part
/// lies, each by its class (with what of it is drawn): where any is, the
/// backdrop does not show behind the part as it is, and the part's layer is
/// the composite over them.
fn covering(behind: &[Behind]) -> Vec<String> {
    behind
        .iter()
        .filter_map(|b| match b {
            Behind::Background { class, draws: true } => Some(class.clone()),
            Behind::Effect { class } => Some(class.clone()),
            Behind::Table {
                class,
                alpha: Some(alpha),
            } if *alpha > 0.0 => Some(format!("{class} (backgroundColor)")),
            Behind::Table { class, alpha: None } => Some(format!(
                "{class} (backgroundColor, not convertible to sRGB)"
            )),
            Behind::Scroller {
                class,
                legacy: true,
            } => Some(format!("{class} (legacy knob slot)")),
            _ => None,
        })
        .collect()
}

/// What is drawn behind `part` (in `view`'s coordinates), each with its
/// reads for the record: `view` itself; with a scroll view its clip view and,
/// where `knob`, its vertical scroller; then each view up from `view` to
/// `content` (left out) and, under the view above it in that chain, its
/// visible subviews that overlap the part, with theirs; and the content
/// view's own subviews under the chain's top that overlap the part, the
/// sheet's `backdrop` box left out, each read as the rest.
fn behind_part(
    view: &NSView,
    part: NSRect,
    content: &NSView,
    backdrop: &NSView,
    knob: bool,
    frame: NSSize,
) -> (Vec<Behind>, Vec<Value>) {
    let mut found = vec![read_behind(view, frame)];
    if let Some(scroll) = view.downcast_ref::<NSScrollView>() {
        found.push(read_behind(&scroll.contentView(), frame));
        if knob && let Some(scroller) = scroll.verticalScroller() {
            let legacy = scroller.scrollerStyle() == NSScrollerStyle::Legacy;
            found.push((
                Behind::Scroller {
                    class: scroller.class().name().to_string_lossy().into_owned(),
                    legacy,
                },
                out::text(format!(
                    "{} (the knob's own scroller) scrollerStyle {}",
                    describe_view(&scroller, frame),
                    scroller_style_name(scroller.scrollerStyle()),
                )),
            ));
        }
    }
    let Some(up) = chain(view, content) else {
        found.push((
            Behind::Other {
                class: "none".to_owned(),
            },
            out::unavailable("the view does not lie under the content view"),
        ));
        return found.into_iter().unzip();
    };
    for pair in up.windows(2) {
        let [child, parent] = pair else {
            continue;
        };
        found.push(read_behind(parent, frame));
        for sub in subviews_under(parent, child) {
            below(&sub, view, part, frame, &mut found);
        }
    }
    if let Some(top) = up.last() {
        found.push((
            Behind::Other {
                class: content.class().name().to_string_lossy().into_owned(),
            },
            out::text(format!(
                "{} (the content view; its subviews under the target's that overlap the part follow, the backdrop box left out)",
                describe_view(content, frame),
            )),
        ));
        for sub in subviews_under(content, top) {
            if !std::ptr::eq(&*sub, backdrop) {
                below(&sub, view, part, frame, &mut found);
            }
        }
    }
    found.into_iter().unzip()
}

/// `parent`'s subviews drawn under `child` (those before it in its
/// subviews); none where `child` is not among them.
fn subviews_under(parent: &NSView, child: &NSView) -> Vec<Retained<NSView>> {
    let subviews: Vec<Retained<NSView>> = parent.subviews().iter().collect();
    match subviews.iter().position(|s| std::ptr::eq(&**s, child)) {
        Some(at) => subviews.into_iter().take(at).collect(),
        None => Vec::new(),
    }
}

/// `sub` and its subviews, where visible and overlapping `part` (in
/// `view`'s coordinates), into `found`.
fn below(
    sub: &NSView,
    view: &NSView,
    part: NSRect,
    frame: NSSize,
    found: &mut Vec<(Behind, Value)>,
) {
    if sub.isHidden() || !intersects(sub.bounds(), view.convertRect_toView(part, Some(sub))) {
        return;
    }
    found.push(read_behind(sub, frame));
    for s in sub.subviews().iter() {
        below(&s, view, part, frame, found);
    }
}

/// One view behind a part, read as `covering` takes it, and described.
fn read_behind(v: &NSView, frame: NSSize) -> (Behind, Value) {
    let class = v.class().name().to_string_lossy().into_owned();
    let at = describe_view(v, frame);
    if let Some(scroll) = v.downcast_ref::<NSScrollView>() {
        let draws = scroll.drawsBackground();
        (
            Behind::Background { class, draws },
            out::text(format!("{at} drawsBackground {draws}")),
        )
    } else if let Some(clip) = v.downcast_ref::<NSClipView>() {
        let draws = clip.drawsBackground();
        (
            Behind::Background { class, draws },
            out::text(format!("{at} drawsBackground {draws}")),
        )
    } else if let Some(effect) = v.downcast_ref::<NSVisualEffectView>() {
        let blending = effect.blendingMode();
        let blending = if blending == NSVisualEffectBlendingMode::BehindWindow {
            "behindWindow".to_owned()
        } else if blending == NSVisualEffectBlendingMode::WithinWindow {
            "withinWindow".to_owned()
        } else {
            format!("unknown ({})", blending.0)
        };
        (
            Behind::Effect { class },
            out::text(format!(
                "{at} material {} blendingMode {blending} state {}",
                effect.material().0,
                crate::macos::effect_state_name(effect.state())
            )),
        )
    } else if let Some(table) = v.downcast_ref::<NSTableView>() {
        let colour = table.backgroundColor();
        let srgb = NSColorSpace::sRGBColorSpace();
        let alpha = colour
            .colorUsingColorSpace(&srgb)
            .map(|c| c.alphaComponent());
        (
            Behind::Table { class, alpha },
            out::text(format!(
                "{at} backgroundColor {} usesAlternatingRowBackgroundColors {} style {} effectiveStyle {}",
                crate::macos::color_value(&colour, &srgb),
                table.usesAlternatingRowBackgroundColors(),
                table.style().0,
                table.effectiveStyle().0
            )),
        )
    } else {
        (Behind::Other { class }, out::text(at))
    }
}

/// A view's class, frame in the window frame's points from its top left,
/// and `isOpaque`.
fn describe_view(v: &NSView, frame: NSSize) -> String {
    format!(
        "{} frame_in_window_from_top_left {} isOpaque {}",
        v.class().name().to_string_lossy(),
        rect_text(from_top_left(v, frame)),
        v.isOpaque()
    )
}

/// The subview tree of `view`, a line per view: its path of subview
/// indices, `describe_view` and whether it is hidden.
fn view_tree(view: &NSView, frame: NSSize) -> Vec<Value> {
    fn walk(v: &NSView, path: &str, frame: NSSize, rows: &mut Vec<Value>) {
        for (i, sub) in v.subviews().iter().enumerate() {
            let at = format!("{path}{i}");
            rows.push(out::text(format!(
                "{at}: {} isHidden {}",
                describe_view(&sub, frame),
                sub.isHidden()
            )));
            walk(&sub, &format!("{at}."), frame, rows);
        }
    }
    let mut rows = vec![out::text(format!("-: {}", describe_view(view, frame)))];
    walk(view, "", frame, &mut rows);
    rows
}

/// The views from `view` (included) up its superviews to `top` (left
/// out); `None` where `top` is not among them.
fn chain(view: &NSView, top: &NSView) -> Option<Vec<Retained<NSView>>> {
    path_up(
        view.retain(),
        |v| std::ptr::eq(&**v, top),
        |v| ffi::superview(v),
    )
}

/// From `start` (included) up through `parent` to the first item `is_top`
/// takes (left out); `None` where the chain ends before one.
fn path_up<T>(
    start: T,
    is_top: impl Fn(&T) -> bool,
    parent: impl Fn(&T) -> Option<T>,
) -> Option<Vec<T>> {
    let mut path = Vec::new();
    let mut at = start;
    while !is_top(&at) {
        let next = parent(&at)?;
        path.push(at);
        at = next;
    }
    Some(path)
}

/// Whether `a` and `b` overlap in an area.
fn intersects(a: NSRect, b: NSRect) -> bool {
    a.origin.x < b.origin.x + b.size.width
        && b.origin.x < a.origin.x + a.size.width
        && a.origin.y < b.origin.y + b.size.height
        && b.origin.y < a.origin.y + a.size.height
}

/// Whether `inner` lies within `outer`, edges included.
fn contains(outer: NSRect, inner: NSRect) -> bool {
    inner.origin.x >= outer.origin.x
        && inner.origin.y >= outer.origin.y
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
}

/// A pending target's part in its view's coordinates, read now (the window
/// shown and settled); an error where the view cannot give it, where it is
/// empty, or where it does not lie within the view's bounds.
fn locate(p: &Pending, tab_rects: &[Option<NSRect>]) -> Result<NSRect, String> {
    let view = &*p.view;
    let b = view.bounds();
    let part = match p.part {
        Part::Bounds => b,
        Part::Indicator => view
            .downcast_ref::<NSButton>()
            .and_then(|button| button.cell())
            .map(|cell| cell.imageRectForBounds(b))
            .ok_or("the check box or radio button has no button cell")?,
        Part::Titled => titled_part(
            view.downcast_ref::<NSButton>()
                .ok_or("the view is not an NSButton")?,
        )?,
        Part::MiddleThird => NSRect::new(
            NSPoint::new(b.origin.x + b.size.width / 3.0, b.origin.y),
            NSSize::new(b.size.width / 3.0, b.size.height),
        ),
        Part::Knob => {
            let slider = view
                .downcast_ref::<NSSlider>()
                .ok_or("the view is not an NSSlider")?;
            slider
                .cell()
                .and_then(|cell| {
                    cell.downcast_ref::<NSSliderCell>()
                        .map(|c| c.knobRectFlipped(slider.isFlipped()))
                })
                .ok_or("the slider's cell is not an NSSliderCell")?
        }
        Part::Row => view
            .downcast_ref::<NSTableView>()
            .map(|table| table.rectOfRow(TABLE_TARGET_ROW))
            .ok_or("the view is not an NSTableView")?,
        Part::Tab => tab_rects
            .get(TAB_TARGET)
            .copied()
            .flatten()
            .ok_or("tabViewItemAtPoint: found no rect for the target tab")?,
        Part::Divider => {
            let split = view
                .downcast_ref::<NSSplitView>()
                .ok_or("the view is not an NSSplitView")?;
            let first = split
                .subviews()
                .iter()
                .next()
                .map(|v| v.frame())
                .ok_or("the split view has no subview")?;
            NSRect::new(
                NSPoint::new(first.origin.x + first.size.width, b.origin.y),
                NSSize::new(split.dividerThickness(), b.size.height),
            )
        }
        Part::ScrollerKnob => {
            let scroller = view
                .downcast_ref::<NSScrollView>()
                .ok_or("the view is not an NSScrollView")?
                .verticalScroller()
                .ok_or("the scroll view has no vertical scroller")?;
            scroller.convertRect_toView(scroller.rectForPart(NSScrollerPart::Knob), Some(view))
        }
    };
    if view.window().is_none() {
        return Err("the view is in no window".to_owned());
    }
    if part.size.width <= 0.0 || part.size.height <= 0.0 {
        return Err(format!("the part {} is empty", rect_text(part)));
    }
    if !contains(b, part) {
        return Err(format!(
            "the part {} does not lie within the view's bounds {}",
            rect_text(part),
            rect_text(b)
        ));
    }
    Ok(part)
}

/// A titled button's triangle and title as drawn: its bounds from the left
/// edge to the end of the cell's `titleRectForBounds:` (the slot the title is
/// drawn in, clipped to it where the title is wider), so the part's centre
/// falls on the button's drawing, not on the room right of it; an error
/// where the button has no cell.
fn titled_part(button: &NSButton) -> Result<NSRect, String> {
    let b = button.bounds();
    let cell = button.cell().ok_or("the titled button has no cell")?;
    Ok(titled_rect(b, cell.titleRectForBounds(b)))
}

/// `bounds` from its left edge to the end of `title`, within `bounds`.
fn titled_rect(bounds: NSRect, title: NSRect) -> NSRect {
    let end = title.origin.x + title.size.width;
    NSRect::new(
        bounds.origin,
        NSSize::new(
            (end - bounds.origin.x).clamp(0.0, bounds.size.width),
            bounds.size.height,
        ),
    )
}

/// A titled button's title (`TITLED_TARGETS`): the cell's
/// `titleRectForBounds:` in the button's coordinates and in the window
/// frame's points from its top left, and the attributed title's own size
/// (the title is drawn whole where the rect is at least that wide).
fn title_reads(t: &mut Table, button: &NSButton, frame: NSSize) {
    let Some(cell) = button.cell() else {
        out::put(
            t,
            "title_rect_xywh",
            out::unavailable("the button has no cell"),
        );
        return;
    };
    let title = cell.titleRectForBounds(button.bounds());
    out::put(t, "title_rect_xywh", rect(title));
    out::put(
        t,
        "title_in_window_from_top_left_xywh",
        rect(in_window(button, title, frame)),
    );
    let size = button.attributedTitle().size();
    out::put(t, "title_size_wh", out::floats(&[size.width, size.height]));
}

/// The sheet, its targets, the tab view's tab rects and what must stay
/// alive.
fn build(pass: &Pass<'_>) -> Result<(Sheet, Vec<Pending>, Keep), String> {
    let mtm = pass.mtm;
    let count = isize::try_from(SEGMENTS.len()).map_err(|e| e.to_string())?;
    let (window, content, backdrop) = sheet_window(mtm, CONTROLS_ORIGIN, CONTROLS_CONTENT, false)?;
    let height = CONTROLS_CONTENT.height;
    let size = NSControlSize::Regular;
    let mut cases: Vec<Case> = Vec::new();
    let mut targets: Vec<Pending> = Vec::new();

    let place = |control: &NSControl, x: f64, row: f64| {
        super::place(control, &content, x, row, height);
    };
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let view = |v: &NSView| -> Retained<NSView> { v.retain() };

    // Row 0: the check boxes, the disclosure buttons and a push button.
    let check = |on: bool| {
        let b = NSButton::new(mtm);
        b.setButtonType(NSButtonType::Switch);
        b.setTitle(&ns(CHECK_TITLE));
        b.setState(state_value(on));
        control_common(&b, size);
        b
    };
    let check_off = check(false);
    let check_on = check(true);
    let disclosure = NSButton::new(mtm);
    disclosure.setButtonType(NSButtonType::PushOnPushOff);
    disclosure.setBezelStyle(NSBezelStyle::Disclosure);
    disclosure.setTitle(&ns(DISCLOSURE_TITLE));
    disclosure.setState(state_value(false));
    control_common(&disclosure, size);
    let push_disclosure = NSButton::new(mtm);
    push_disclosure.setButtonType(NSButtonType::PushOnPushOff);
    push_disclosure.setBezelStyle(NSBezelStyle::PushDisclosure);
    push_disclosure.setTitle(&ns(""));
    push_disclosure.setState(state_value(false));
    control_common(&push_disclosure, size);
    let push = NSButton::new(mtm);
    push.setButtonType(NSButtonType::MomentaryPushIn);
    push.setBezelStyle(NSBezelStyle::Push);
    push.setTitle(&ns(TITLE));
    control_common(&push, size);
    for (x, b) in [
        (c0, &check_off),
        (c1, &check_on),
        (c2, &disclosure),
        (c3, &push_disclosure),
        (c4, &push),
    ] {
        place(b, x, 0.0);
    }
    disclosure.setFrameSize(NSSize::new(
        DISCLOSURE_WIDTH,
        disclosure.frame().size.height,
    ));
    for (name, b, on) in [
        ("checkbox_off", &check_off, false),
        ("checkbox_on", &check_on, true),
    ] {
        let reset_button = b.retain();
        targets.push(Pending {
            name,
            view: view(b),
            part: Part::Indicator,
            hover: true,
            press: true,
            escape: false,
            reset: Box::new(move |_| reset_button.setState(state_value(on))),
        });
    }
    for (name, b, part) in [
        ("disclosure", &disclosure, Part::Titled),
        ("push_disclosure", &push_disclosure, Part::Bounds),
    ] {
        let reset_button = b.retain();
        targets.push(Pending {
            name,
            view: view(b),
            part,
            hover: true,
            press: true,
            escape: false,
            reset: Box::new(move |_| reset_button.setState(state_value(false))),
        });
    }
    targets.push(Pending {
        name: "push",
        view: view(&push),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(|_| {}),
    });

    // Row 1: the pop-up button, the text field, the segmented control and
    // the switch.
    let popup = NSPopUpButton::new(mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    control_common(&popup, size);
    place(&popup, c0, 1.0);
    let field = NSTextField::new(mtm);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns(FIELD_TEXT));
    control_common(&field, size);
    place(&field, c1, 1.0);
    let segmented = NSSegmentedControl::new(mtm);
    segmented.setSegmentCount(count);
    for (i, label) in (0_isize..).zip(SEGMENTS) {
        segmented.setLabel_forSegment(&ns(label), i);
        segmented.setWidth_forSegment(SEGMENT_WIDTH, i);
    }
    segmented.setSelectedSegment(0);
    control_common(&segmented, size);
    place(&segmented, c2, 1.0);
    let switch = NSSwitch::new(mtm);
    switch.setState(state_value(false));
    control_common(&switch, size);
    place(&switch, c4, 1.0);
    let popup_button: Retained<NSButton> = Retained::into_super(popup.retain());
    let reset_popup = popup.retain();
    targets.push(Pending {
        name: "popup",
        view: view(&popup),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: true,
        reset: Box::new(move |_| reset_popup.selectItemAtIndex(0)),
    });
    let reset_field = field.retain();
    let reset_field_window = window.retain();
    targets.push(Pending {
        name: "text_field",
        view: view(&field),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |t| {
            reset_field_window.makeFirstResponder(None);
            out::put(
                t,
                "firstResponder_class_after_reset",
                first_responder(&reset_field_window),
            );
            reset_field.setStringValue(&ns(FIELD_TEXT));
        }),
    });
    let reset_segmented = segmented.retain();
    targets.push(Pending {
        name: "segment",
        view: view(&segmented),
        part: Part::MiddleThird,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_segmented.setSelectedSegment(0)),
    });
    let reset_switch = switch.retain();
    targets.push(Pending {
        name: "switch_off",
        view: view(&switch),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_switch.setState(state_value(false))),
    });

    // Row 2: the slider.
    let slider = NSSlider::new(mtm);
    slider.setVertical(false);
    slider.setMinValue(0.0);
    slider.setMaxValue(2.0 * SLIDER_VALUE);
    slider.setDoubleValue(SLIDER_VALUE);
    control_common(&slider, size);
    place(&slider, c0, 2.0);
    slider.setFrameSize(NSSize::new(SLIDER_WIDTH, slider.frame().size.height));
    let reset_slider = slider.retain();
    targets.push(Pending {
        name: "slider_knob",
        view: view(&slider),
        part: Part::Knob,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_slider.setDoubleValue(SLIDER_VALUE)),
    });

    // Row 2, beside the slider: a radio button off and one on (no action,
    // so the two form no group); row 3: a check box and a radio button,
    // each off and on, disabled.
    let radio = |on: bool| {
        let b = NSButton::new(mtm);
        b.setButtonType(NSButtonType::Radio);
        b.setTitle(&ns(RADIO_TITLE));
        b.setState(state_value(on));
        control_common(&b, size);
        b
    };
    let radio_off = radio(false);
    let radio_on = radio(true);
    place(&radio_off, c2, 2.0);
    place(&radio_on, c3, 2.0);
    for (name, b, on) in [
        ("radio_off", &radio_off, false),
        ("radio_on", &radio_on, true),
    ] {
        let reset_button = b.retain();
        targets.push(Pending {
            name,
            view: view(b),
            part: Part::Indicator,
            hover: true,
            press: true,
            escape: false,
            reset: Box::new(move |_| reset_button.setState(state_value(on))),
        });
    }
    let disabled = [
        ("checkbox_disabled_off", "checkbox", check(false), false),
        ("checkbox_disabled_on", "checkbox", check(true), true),
        ("radio_disabled_off", "radio", radio(false), false),
        ("radio_disabled_on", "radio", radio(true), true),
    ];
    for ((name, kind, b, on), x) in disabled.iter().zip(COLUMN_X) {
        let (name, kind, on) = (*name, *kind, *on);
        b.setEnabled(false);
        place(b, x, 3.0);
        targets.push(Pending {
            name,
            view: view(b),
            part: Part::Indicator,
            hover: false,
            press: false,
            escape: false,
            reset: Box::new(|_| {}),
        });
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind,
            setup: match (kind, on) {
                ("radio", false) => "NSButton, NSButtonTypeRadio, state off, disabled",
                ("radio", true) => "NSButton, NSButtonTypeRadio, state on, disabled",
                (_, false) => "NSButton, NSButtonTypeSwitch, state off, disabled",
                (_, true) => "NSButton, NSButtonTypeSwitch, state on, disabled",
            },
            control: Retained::into_super(b.retain()),
            button: Some(b.retain()),
            clickable: false,
            focus: false,
        });
    }
    for (name, setup, b) in [
        (
            "radio_off",
            "NSButton, NSButtonTypeRadio, state off",
            &radio_off,
        ),
        (
            "radio_on",
            "NSButton, NSButtonTypeRadio, state on",
            &radio_on,
        ),
    ] {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: "radio",
            setup,
            control: Retained::into_super(b.retain()),
            button: Some(b.retain()),
            clickable: false,
            focus: false,
        });
    }

    // Row 2's last column: the switch on; row 3's: a link (a selectable
    // label whose text carries NSLinkAttributeName, Apple's QA1487; hovered
    // only, a press would open it); row 4, right of the scroll views: the
    // disclosure triangle without a title.
    let switch_on = NSSwitch::new(mtm);
    switch_on.setState(state_value(true));
    control_common(&switch_on, size);
    place(&switch_on, c4, 2.0);
    let reset_switch_on = switch_on.retain();
    targets.push(Pending {
        name: "switch_on",
        view: view(&switch_on),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_switch_on.setState(state_value(true))),
    });
    let link = NSTextField::labelWithString(&ns(LINK_TEXT), mtm);
    if let Some(url) = objc2_foundation::NSURL::URLWithString(&ns(LINK_URL)) {
        link.setAllowsEditingTextAttributes(true);
        link.setSelectable(true);
        link.setAttributedStringValue(&ffi::link_string(&ns(LINK_TEXT), &url));
    }
    control_common(&link, size);
    place(&link, c4, 3.0);
    targets.push(Pending {
        name: "link",
        view: view(&link),
        part: Part::Bounds,
        hover: true,
        press: false,
        escape: false,
        reset: Box::new(|_| {}),
    });
    let triangle = NSButton::new(mtm);
    triangle.setButtonType(NSButtonType::PushOnPushOff);
    triangle.setBezelStyle(NSBezelStyle::Disclosure);
    triangle.setTitle(&ns(""));
    triangle.setState(state_value(false));
    control_common(&triangle, size);
    place(&triangle, TRIANGLE_X, 4.0);
    let reset_triangle = triangle.retain();
    targets.push(Pending {
        name: "disclosure_triangle",
        view: view(&triangle),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_triangle.setState(state_value(false))),
    });
    cases.push(Case {
        name: "disclosure_triangle".to_owned(),
        size,
        kind: "disclosure",
        setup: "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleDisclosure, empty title, state off",
        control: Retained::into_super(triangle.retain()),
        button: Some(triangle.retain()),
        clickable: false,
        focus: false,
    });
    for (name, setup, control) in [
        (
            "switch_on",
            "NSSwitch, state on",
            Retained::into_super(switch_on.retain()),
        ),
        (
            "link",
            "NSTextField labelWithString:, selectable, allowsEditingTextAttributes, attributedStringValue with NSLinkAttributeName over all of it",
            Retained::into_super(link.retain()),
        ),
    ] {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup,
            control,
            button: None,
            clickable: false,
            focus: false,
        });
    }

    // The scroll views: a vertical scroller in each style, its knob in the
    // middle of its track.
    let mut scrolls = Vec::new();
    for (name, frame, style) in [
        (
            "scroller_knob_legacy",
            SCROLL_FRAME,
            NSScrollerStyle::Legacy,
        ),
        (
            "scroller_knob_overlay",
            OVERLAY_SCROLL_FRAME,
            NSScrollerStyle::Overlay,
        ),
    ] {
        let scroll = scroll_in(mtm, frame, style);
        content.addSubview(&scroll);
        scroll.tile();
        scroll_to_middle(&scroll);
        let reset_scroll = scroll.retain();
        targets.push(Pending {
            name,
            view: view(&scroll),
            part: Part::ScrollerKnob,
            hover: true,
            press: true,
            escape: false,
            reset: Box::new(move |_| scroll_to_middle(&reset_scroll)),
        });
        scrolls.push((name, style, scroll));
    }

    // The tables: one in the default style, one in the source-list style.
    let mut sources = Vec::new();
    let mut tables = Vec::new();
    for (name, frame, style) in [
        ("table_row", TABLE_FRAME, None),
        (
            "source_list_row",
            SOURCE_LIST_FRAME,
            Some(NSTableViewStyle::SourceList),
        ),
    ] {
        let (scroll, table, source) = table_in(mtm, frame, style);
        content.addSubview(&scroll);
        table.reloadData();
        scroll.tile();
        table.tile();
        sources.push(source);
        tables.push(table.retain());
        let reset_table = table.retain();
        let reset_window = window.retain();
        targets.push(Pending {
            name,
            view: view(&table),
            part: Part::Row,
            hover: true,
            press: true,
            escape: false,
            reset: Box::new(move |t| {
                reset_table.selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
                reset_window.makeFirstResponder(None);
                out::put(
                    t,
                    "firstResponder_class_after_reset",
                    first_responder(&reset_window),
                );
            }),
        });
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup: if style.is_some() {
                "NSTableView, style NSTableViewStyleSourceList"
            } else {
                "NSTableView, default style"
            },
            control: Retained::into_super(table),
            button: None,
            clickable: false,
            focus: false,
        });
    }

    // The tab view, the split view and the box.
    let tab_view = NSTabView::new(mtm);
    tab_view.setFrame(TAB_VIEW_FRAME);
    for label in TABS {
        let item = NSTabViewItem::new();
        item.setLabel(&ns(label));
        tab_view.addTabViewItem(&item);
    }
    tab_view.selectTabViewItemAtIndex(0);
    content.addSubview(&tab_view);
    let reset_tabs = tab_view.retain();
    targets.push(Pending {
        name: "tab",
        view: view(&tab_view),
        part: Part::Tab,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| reset_tabs.selectTabViewItemAtIndex(0)),
    });

    let split = NSSplitView::new(mtm);
    split.setFrame(SPLIT_FRAME);
    split.setVertical(true);
    for _ in 0..2 {
        let pane = NSView::new(mtm);
        split.addSubview(&pane);
    }
    split.adjustSubviews();
    content.addSubview(&split);
    let divider_position = split.subviews().iter().next().map(|pane| {
        let f = pane.frame();
        f.origin.x + f.size.width
    });
    let reset_split = split.retain();
    targets.push(Pending {
        name: "split_divider",
        view: view(&split),
        part: Part::Divider,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(move |_| {
            if let Some(position) = divider_position {
                reset_split.setPosition_ofDividerAtIndex(position, 0);
            }
        }),
    });

    let card = NSBox::initWithFrame(NSBox::alloc(mtm), BOX_FRAME);
    card.setBoxType(NSBoxType::Primary);
    card.setTitlePosition(NSTitlePosition::NoTitle);
    content.addSubview(&card);
    targets.push(Pending {
        name: "box",
        view: view(&card),
        part: Part::Bounds,
        hover: true,
        press: false,
        escape: false,
        reset: Box::new(|_| {}),
    });

    // A button in a toolbar item.
    let (toolbar_button, delegate) = toolbar_with_button(mtm, &window, CONTROLS_TOOLBAR_ID);
    targets.push(Pending {
        name: "toolbar_button",
        view: view(&toolbar_button),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(|_| {}),
    });

    for (name, kind, setup, b) in [
        (
            "checkbox_off",
            "checkbox",
            "NSButton, NSButtonTypeSwitch, state off",
            &check_off,
        ),
        (
            "checkbox_on",
            "checkbox",
            "NSButton, NSButtonTypeSwitch, state on",
            &check_on,
        ),
        (
            "disclosure",
            "disclosure",
            "NSButton, NSButtonTypePushOnPushOff, NSBezelStyleDisclosure, titled, state off, widened to show its whole title",
            &disclosure,
        ),
        (
            "popup",
            "popup",
            "NSPopUpButton, two items, the first selected",
            &popup_button,
        ),
        (
            "push_disclosure",
            "push_disclosure",
            "NSButton, NSButtonTypePushOnPushOff, NSBezelStylePushDisclosure, empty title, state off",
            &push_disclosure,
        ),
        (
            "push",
            "push",
            "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStylePush",
            &push,
        ),
        (
            "toolbar_button",
            "toolbar_button",
            "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, the view of an NSToolbarItem",
            &toolbar_button,
        ),
    ] {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind,
            setup,
            control: Retained::into_super(b.retain()),
            button: Some(b.retain()),
            clickable: false,
            focus: false,
        });
    }
    for (name, setup, control) in [
        (
            "text_field",
            "NSTextField, bezeled, editable",
            Retained::into_super(field.retain()),
        ),
        (
            "segmented",
            "NSSegmentedControl, three segments of one width, segment 0 selected",
            Retained::into_super(segmented.retain()),
        ),
        (
            "switch_off",
            "NSSwitch, state off",
            Retained::into_super(switch.retain()),
        ),
        (
            "slider",
            "NSSlider, horizontal, 0 to 100 at 50",
            Retained::into_super(slider.retain()),
        ),
    ] {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup,
            control,
            button: None,
            clickable: false,
            focus: false,
        });
    }

    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[CONTROLS_CONTENT.width, CONTROLS_CONTENT.height]),
    );
    let sheet = Sheet {
        name: "controls",
        window,
        content,
        backdrop,
        cases,
        pointer_states: false,
        settled: false,
        notes,
    };
    Ok((
        sheet,
        targets,
        Keep {
            _sources: sources,
            tables,
            _delegate: delegate,
            tab_view,
            scrolls,
        },
    ))
}

/// An NSButton (NSBezelStyleToolbar, `TITLE`) as the view of the one item of
/// an NSToolbar (identifier `id`) given to `window`; the button and the
/// toolbar's delegate, which must stay alive while the toolbar is shown.
pub(super) fn toolbar_with_button(
    mtm: objc2::MainThreadMarker,
    window: &NSWindow,
    id: &str,
) -> (Retained<NSButton>, Retained<ffi::ToolbarDelegate>) {
    let button = toolbar_bezel_button(mtm, NSButtonType::MomentaryPushIn);
    let item = toolbar_view_item(mtm, "button", &button);
    let delegate = ffi::ToolbarDelegate::new(mtm, vec![item]);
    let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(id));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.setToolbar(Some(&toolbar));
    (button, delegate)
}

/// An NSButton of `button_type`, NSBezelStyleToolbar, titled `TITLE`,
/// sized to fit.
fn toolbar_bezel_button(
    mtm: objc2::MainThreadMarker,
    button_type: NSButtonType,
) -> Retained<NSButton> {
    let button = NSButton::new(mtm);
    button.setButtonType(button_type);
    button.setBezelStyle(NSBezelStyle::Toolbar);
    button.setTitle(&ns(TITLE));
    button.sizeToFit();
    button
}

/// An NSToolbarItem (identifier `id`, autovalidates NO, enabled) whose view
/// is `button`.
fn toolbar_view_item(
    mtm: objc2::MainThreadMarker,
    id: &str,
    button: &NSButton,
) -> Retained<NSToolbarItem> {
    let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), &ns(id));
    item.setAutovalidates(false);
    item.setEnabled(true);
    let v: &NSView = button;
    item.setView(Some(v));
    item
}

/// The toolbar sheet: a titled window whose content view is given the whole
/// window (`NSWindowStyleMaskFullSizeContentView`) under a transparent title
/// bar (`titlebarAppearsTransparent`), its backdrop box made to follow the
/// content view, and the controls sheet's toolbar button in its toolbar.
fn build_toolbar_sheet(
    pass: &Pass<'_>,
) -> Result<(Sheet, Vec<Pending>, Retained<ffi::ToolbarDelegate>), String> {
    let mtm = pass.mtm;
    let (window, content, backdrop) = sheet_window(mtm, CONTROLS_ORIGIN, TOOLBAR_CONTENT, false)?;
    window.setStyleMask(window.styleMask() | NSWindowStyleMask::FullSizeContentView);
    window.setTitlebarAppearsTransparent(true);
    let (button, delegate) = toolbar_with_button(mtm, &window, TOOLBAR_SHEET_ID);
    backdrop.setFrame(content.bounds());
    let button_view: &NSView = &button;
    let pending = vec![Pending {
        name: "toolbar_button",
        view: button_view.retain(),
        part: Part::Bounds,
        hover: true,
        press: true,
        escape: false,
        reset: Box::new(|_| {}),
    }];
    let cases = vec![Case {
        name: "toolbar_button".to_owned(),
        size: NSControlSize::Regular,
        kind: "toolbar_button",
        setup: "NSButton, NSButtonTypeMomentaryPushIn, NSBezelStyleToolbar, the view of an NSToolbarItem, in a window whose content view lies under its transparent title bar",
        control: Retained::into_super(button.retain()),
        button: Some(button),
        clickable: false,
        focus: false,
    }];
    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[TOOLBAR_CONTENT.width, TOOLBAR_CONTENT.height]),
    );
    let sheet = Sheet {
        name: "controls_toolbar",
        window,
        content,
        backdrop,
        cases,
        pointer_states: false,
        settled: true,
        notes,
    };
    Ok((sheet, pending, delegate))
}

/// The toolbar button of `specimen`, its state set and `image` given where it
/// takes one; enabled.
fn specimen_button(
    mtm: objc2::MainThreadMarker,
    specimen: &Specimen,
    image: &NSImage,
) -> Retained<NSButton> {
    let button = toolbar_bezel_button(mtm, specimen.button_type);
    button.setState(state_value(specimen.on));
    if let Some(position) = specimen.image {
        if position == NSCellImagePosition::ImageOnly {
            button.setTitle(&ns(""));
        }
        button.setImage(Some(image));
        button.setImagePosition(position);
        button.sizeToFit();
    }
    button
}

/// The toolbar states sheet's window, its pending targets, its specimens'
/// buttons (by target name) and the toolbar's delegate.
type StatesSheet = (
    Sheet,
    Vec<Pending>,
    Vec<(&'static str, Retained<NSButton>)>,
    Retained<ffi::ToolbarDelegate>,
);

/// The toolbar states sheet: a titled window as the controls sheet's (its
/// title bar opaque, the content view below it), whose NSToolbar holds
/// `TOOLBAR_SPECIMENS`, each the view of an item of its own, a flexible
/// space item between each two.
fn build_toolbar_states_sheet(pass: &Pass<'_>) -> Result<StatesSheet, String> {
    let mtm = pass.mtm;
    let image = super::symbol_image()?;
    let (window, content, backdrop) = sheet_window(mtm, CONTROLS_ORIGIN, TOOLBAR_CONTENT, false)?;
    let mut items: Vec<Retained<NSToolbarItem>> = Vec::new();
    let mut pending: Vec<Pending> = Vec::new();
    let mut buttons: Vec<(&'static str, Retained<NSButton>)> = Vec::new();
    let mut cases: Vec<Case> = Vec::new();
    for (i, specimen) in TOOLBAR_SPECIMENS.iter().enumerate() {
        let button = specimen_button(mtm, specimen, &image);
        if i > 0 {
            items.push(NSToolbarItem::initWithItemIdentifier(
                NSToolbarItem::alloc(mtm),
                ffi::toolbar_flexible_space_identifier(),
            ));
        }
        let item = toolbar_view_item(mtm, specimen.name, &button);
        item.setEnabled(specimen.enabled);
        button.setEnabled(specimen.enabled);
        items.push(item);
        let reset_button = button.clone();
        let on = specimen.on;
        let button_view: &NSView = &button;
        pending.push(Pending {
            name: specimen.name,
            view: button_view.retain(),
            part: Part::Bounds,
            hover: specimen.hover,
            press: specimen.press,
            escape: false,
            reset: Box::new(move |row: &mut Table| {
                reset_button.setState(state_value(on));
                out::put(
                    row,
                    "state_after_reset",
                    out::int_isize(reset_button.state()),
                );
            }),
        });
        cases.push(Case {
            name: specimen.name.to_owned(),
            size: NSControlSize::Regular,
            kind: "toolbar_button",
            setup: specimen.setup,
            control: Retained::into_super(button.retain()),
            button: Some(button.clone()),
            clickable: false,
            focus: false,
        });
        buttons.push((specimen.name, button));
    }
    let delegate = ffi::ToolbarDelegate::new(mtm, items);
    let toolbar =
        NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(TOOLBAR_STATES_SHEET_ID));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.setToolbar(Some(&toolbar));
    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[TOOLBAR_CONTENT.width, TOOLBAR_CONTENT.height]),
    );
    let sheet = Sheet {
        name: "controls_toolbar_states",
        window,
        content,
        backdrop,
        cases,
        pointer_states: false,
        settled: true,
        notes,
    };
    Ok((sheet, pending, buttons, delegate))
}

/// The toolbar items sheet's window, toolbar, items and delegate.
type ItemsSheet = (
    Sheet,
    Retained<NSToolbar>,
    Vec<Retained<NSToolbarItem>>,
    Retained<ffi::ToolbarDelegate>,
);

/// The toolbar items sheet: the toolbar sheet's window, its NSToolbar
/// given `TOOLBAR_ITEMS` as image items (the button pass's symbol image),
/// all selectable, the first selected and the last disabled.
fn build_toolbar_items_sheet(pass: &Pass<'_>) -> Result<ItemsSheet, String> {
    let mtm = pass.mtm;
    let image = super::symbol_image()?;
    let (window, content, backdrop) = sheet_window(mtm, CONTROLS_ORIGIN, TOOLBAR_CONTENT, false)?;
    window.setStyleMask(window.styleMask() | NSWindowStyleMask::FullSizeContentView);
    window.setTitlebarAppearsTransparent(true);
    let items: Vec<Retained<NSToolbarItem>> = TOOLBAR_ITEMS
        .iter()
        .map(|(id, label)| {
            let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), &ns(id));
            item.setLabel(&ns(label));
            item.setImage(Some(&image));
            item.setAutovalidates(false);
            item.setEnabled(*id != TOOLBAR_ITEMS[2].0);
            item
        })
        .collect();
    let selectable = items.iter().map(|item| item.itemIdentifier()).collect();
    let delegate = ffi::ToolbarDelegate::with_selectable(mtm, items.clone(), selectable);
    let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(TOOLBAR_ITEMS_SHEET_ID));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.setToolbar(Some(&toolbar));
    toolbar.setSelectedItemIdentifier(Some(&ns(TOOLBAR_ITEMS[0].0)));
    backdrop.setFrame(content.bounds());
    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[TOOLBAR_CONTENT.width, TOOLBAR_CONTENT.height]),
    );
    let sheet = Sheet {
        name: "controls_toolbar_items",
        window,
        content,
        backdrop,
        cases: Vec::new(),
        pointer_states: false,
        settled: true,
        notes,
    };
    Ok((sheet, toolbar, items, delegate))
}

/// A scroll view at `frame` with a vertical scroller in `style`, never
/// hidden, whose document view (an empty NSView) is `SCROLL_DOCUMENT_FACTOR`
/// times its height; neither the scroll view nor its clip view draws a
/// background, so the backdrop shows behind the scroller.
fn scroll_in(
    mtm: objc2::MainThreadMarker,
    frame: NSRect,
    style: NSScrollerStyle,
) -> Retained<NSScrollView> {
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
    scroll.setHasVerticalScroller(true);
    scroll.setAutohidesScrollers(false);
    scroll.setScrollerStyle(style);
    scroll.setDrawsBackground(false);
    scroll.contentView().setDrawsBackground(false);
    let document = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(frame.size.width, frame.size.height * SCROLL_DOCUMENT_FACTOR),
        ),
    );
    scroll.setDocumentView(Some(&document));
    scroll
}

/// Scroll `scroll`'s document so the middle of it is shown (the knob in the
/// middle of its track).
fn scroll_to_middle(scroll: &NSScrollView) {
    let Some(document) = scroll.documentView() else {
        return;
    };
    let clip = scroll.contentView();
    let y = ((document.frame().size.height - clip.bounds().size.height) / 2.0).max(0.0);
    clip.scrollToPoint(NSPoint::new(0.0, y));
    scroll.reflectScrolledClipView(&clip);
}

/// A view-based table of `TABLE_ROWS` rows of one column, each cell a label,
/// no header, no row selected, in a scroll view at `frame`.
pub(super) fn table_in(
    mtm: objc2::MainThreadMarker,
    frame: NSRect,
    style: Option<NSTableViewStyle>,
) -> (
    Retained<NSScrollView>,
    Retained<NSTableView>,
    Retained<ffi::TableSource>,
) {
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
    let table = NSTableView::new(mtm);
    if let Some(style) = style {
        table.setStyle(style);
    }
    table.setHeaderView(None);
    let id = ns("column");
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &id);
    column.setWidth(TABLE_COLUMN_WIDTH);
    table.addTableColumn(&column);
    let rows: Vec<Vec<Retained<NSView>>> = (0..TABLE_ROWS)
        .map(|_| {
            let cell = NSTableCellView::initWithFrame(
                NSTableCellView::alloc(mtm),
                NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(TABLE_COLUMN_WIDTH, table.rowHeight()),
                ),
            );
            let label = NSTextField::labelWithString(&ns(ROW_TEXT), mtm);
            label.sizeToFit();
            cell.addSubview(&label);
            ffi::set_text_field(&cell, &label);
            vec![Retained::into_super(cell)]
        })
        .collect();
    let ids: Vec<Retained<NSString>> = vec![id];
    let source = ffi::TableSource::new(mtm, ids, rows);
    ffi::set_table_source(&table, Some(&source));
    scroll.setDocumentView(Some(&table));
    (scroll, table, source)
}

/// Each tab's rect in the tab view's coordinates: the bounds of the points,
/// on a `TAB_SCAN_STEP` grid over the tab view's bounds, at which
/// `tabViewItemAtPoint:` gives that tab's item, widened by one step on its
/// far sides.
fn tab_rects(tab_view: &NSTabView) -> Vec<Option<NSRect>> {
    let bounds = tab_view.bounds();
    let items: Vec<Retained<NSTabViewItem>> = tab_view.tabViewItems().iter().collect();
    let mut found: Vec<Option<(f64, f64, f64, f64)>> = vec![None; items.len()];
    let mut y = bounds.origin.y;
    while y < bounds.origin.y + bounds.size.height {
        let mut x = bounds.origin.x;
        while x < bounds.origin.x + bounds.size.width {
            if let Some(hit) = tab_view.tabViewItemAtPoint(NSPoint::new(x, y))
                && let Some(i) = items
                    .iter()
                    .position(|item| Retained::as_ptr(item) == Retained::as_ptr(&hit))
                && let Some(slot) = found.get_mut(i)
            {
                *slot = Some(match *slot {
                    None => (x, y, x, y),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                });
            }
            x += TAB_SCAN_STEP;
        }
        y += TAB_SCAN_STEP;
    }
    found
        .iter()
        .map(|f| {
            f.map(|(x0, y0, x1, y1)| {
                NSRect::new(
                    NSPoint::new(x0, y0),
                    NSSize::new(x1 - x0 + TAB_SCAN_STEP, y1 - y0 + TAB_SCAN_STEP),
                )
            })
        })
        .collect()
}

/// The tab view's tabs: each tab's rect in the tab view's coordinates and in
/// the window frame's points from its top left (the window frame `frame`).
fn tabs_table(tabs: &Tabs, frame: NSSize) -> Table {
    let tab_view = &*tabs.view;
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "tabViewItemAtPoint: at every point of a {TAB_SCAN_STEP} pt grid over the tab view's bounds; a tab's rect is the bounds of the points that give its item, widened by one step on its far sides; rects in the tab view's coordinates (rect_xywh) and in the window frame's points from its top left (in_window_from_top_left_xywh); the tab view's frame {}",
            point_text(TAB_VIEW_FRAME.origin)
        )),
    );
    for ((label, r), selected) in TABS
        .iter()
        .zip(&tabs.rects)
        .zip((0_usize..).map(|i| i == 0))
    {
        let mut row = Table::new();
        match r {
            Some(r) => {
                out::put(&mut row, "rect_xywh", rect(*r));
                out::put(
                    &mut row,
                    "in_window_from_top_left_xywh",
                    rect(in_window(tab_view, *r, frame)),
                );
            }
            None => out::put(
                &mut row,
                "rect_xywh",
                out::unavailable("tabViewItemAtPoint: gave this tab at no point"),
            ),
        }
        out::put(&mut row, "selected", out::boolean(selected));
        out::put_table(&mut t, label, row);
    }
    t
}

/// The second sheet's window: its content frame on the screen.
const MORE_ORIGIN: NSPoint = NSPoint::new(40.0, 40.0);
const MORE_CONTENT: NSSize = NSSize::new(900.0, 600.0);

/// The second sheet's views below its rows (content view, bottom-left
/// origin; the graphical date picker is sized to fit at its origin).
const MORE_CALENDAR_ORIGIN: NSPoint = NSPoint::new(20.0, 20.0);
const MORE_OVERLAY_FRAME: NSRect =
    NSRect::new(NSPoint::new(20.0, 200.0), NSSize::new(160.0, 100.0));
const MORE_TABLE_FRAME: NSRect = NSRect::new(NSPoint::new(200.0, 20.0), NSSize::new(300.0, 200.0));
const MORE_OUTLINE_FRAME: NSRect =
    NSRect::new(NSPoint::new(520.0, 20.0), NSSize::new(180.0, 200.0));
const MORE_DARK_FRAME: NSRect = NSRect::new(NSPoint::new(720.0, 20.0), NSSize::new(70.0, 200.0));
const MORE_LIGHT_FRAME: NSRect = NSRect::new(NSPoint::new(810.0, 20.0), NSSize::new(70.0, 200.0));
const MORE_BOX_FRAME: NSRect = NSRect::new(NSPoint::new(520.0, 240.0), NSSize::new(360.0, 110.0));

/// The widths the second sheet's wide controls are given.
const MORE_WIDE: f64 = 150.0;
const MORE_STEPPER_FIELD_WIDTH: f64 = 60.0;

/// The legacy scrollers' document height (the least knob length).
const LONG_DOCUMENT: f64 = 100_000.0;

/// The table's columns and rows, the row selected, the sorted column.
const MORE_COLUMNS: [&str; 3] = ["Name", "Kind", "Size"];
const MORE_ROWS: usize = 6;
const MORE_SELECTED_ROW: usize = 1;
const MORE_SORTED_COLUMN: usize = 1;

/// The date the pickers show: 2026-01-01 00:00 UTC, in seconds since 1970.
const MORE_DATE: f64 = 1_767_225_600.0;

/// The indeterminate bar's frames, and the overlay scroller's trial. Run D:
/// 188 grabs 16 ms apart (3 s; run C's 20 grabs 50 ms apart fell 12 to
/// 165 ms apart, the run loop pumped in 50 ms steps between them), the run
/// loop now run in `BAR_PUMP` steps while it waits.
const BAR_FRAMES: u32 = 188;
const BAR_STEP: std::time::Duration = std::time::Duration::from_millis(16);
const BAR_PUMP: std::time::Duration = std::time::Duration::from_millis(2);
const KNOB_STEP: std::time::Duration = std::time::Duration::from_millis(50);
const KNOB_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);
const KNOB_LINES: i32 = -3;

/// What the second sheet's views need alive, and the views its per
/// appearance reads use.
struct MoreKeep {
    _sources: Vec<Retained<ffi::TableSource>>,
    _outline_source: Retained<ffi::OutlineSource>,
    outline: Retained<objc2_app_kit::NSOutlineView>,
    tables: Vec<Retained<NSTableView>>,
    bar: Retained<objc2_app_kit::NSProgressIndicator>,
    overlay: Retained<NSScrollView>,
    views: Vec<(&'static str, Retained<NSView>)>,
}

/// The second controls sheet (`controls_more`): the controls the first
/// lacks, captured as the first is, and per appearance the indeterminate
/// bar's frames and the overlay scroller's knob after a scroll.
fn more_sheet_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(more_method_text()));
    let (sheet, keep) = match build_more_sheet(pass) {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    sheet_reads(&mut t, &sheet);
    let frame_size = window.frame().size;
    let mut views = Table::new();
    for (name, view) in &keep.views {
        let mut v = Table::new();
        out::put(
            &mut v,
            "class",
            out::text(view.class().name().to_string_lossy()),
        );
        out::put(
            &mut v,
            "frame_from_top_left_xywh",
            rect(from_top_left(view, frame_size)),
        );
        out::put(
            &mut v,
            "intrinsicContentSize_wh",
            crate::macos::size(view.intrinsicContentSize()),
        );
        if let Some(scroll) = view.downcast_ref::<NSScrollView>()
            && let Some(scroller) = scroll.verticalScroller()
        {
            out::put(
                &mut v,
                "scrollerKnobStyle_raw",
                out::int_isize(scroll.scrollerKnobStyle().0),
            );
            out::put(
                &mut v,
                "knob_rect_xywh",
                rect(scroller.rectForPart(NSScrollerPart::Knob)),
            );
            out::put(
                &mut v,
                "knob_slot_rect_xywh",
                rect(scroller.rectForPart(NSScrollerPart::KnobSlot)),
            );
            out::put(&mut v, "scroller_frame_xywh", rect(scroller.frame()));
        }
        if let Some(table) = view.downcast_ref::<NSTableView>() {
            out::put(&mut v, "rowHeight", out::float(table.rowHeight()));
            out::put(
                &mut v,
                "intercellSpacing_wh",
                crate::macos::size(table.intercellSpacing()),
            );
            out::put(&mut v, "selectedRow", out::int_isize(table.selectedRow()));
            out::put(
                &mut v,
                "gridStyleMask_raw",
                out::int(i64::try_from(table.gridStyleMask().0).unwrap_or(i64::MAX)),
            );
            if let Some(header) = table.headerView() {
                out::put(
                    &mut v,
                    "header_frame_from_top_left_xywh",
                    rect(from_top_left(&header, frame_size)),
                );
            }
            let rows: Vec<Value> = (0..table.numberOfRows())
                .map(|r| rect(from_top_left_rect(table, table.rectOfRow(r), frame_size)))
                .collect();
            out::put(&mut v, "rows_from_top_left_xywh", out::array(rows));
        }
        out::put_table(&mut views, name, v);
    }
    out::put_table(&mut t, "views", views);
    let reads = |row: &mut Table| {
        out::put_table(row, "indeterminate_bar", bar_frames(pass, &keep.bar, row));
        out::put_table(
            row,
            "overlay_scroll",
            overlay_knob(pass, window, &keep.overlay),
        );
    };
    appearances(pass, &sheet, &[], &reads, &mut t);
    close(window, other);
    for table in &keep.tables {
        ffi::set_table_source(table, None);
    }
    ffi::set_outline_source(&keep.outline, None);
    drop(keep);
    t
}

/// `r` (in `view`'s coordinates) in its window's points from the window
/// frame's top left.
fn from_top_left_rect(view: &NSView, r: NSRect, frame: NSSize) -> NSRect {
    let w = view.convertRect_toView(r, None);
    NSRect::new(
        NSPoint::new(w.origin.x, frame.height - w.origin.y - w.size.height),
        w.size,
    )
}

/// The indeterminate bar's screen region grabbed `BAR_FRAMES` times
/// `BAR_STEP` apart (`CGWindowListCreateImage`), written under the
/// appearance's folder; `row` names the appearance's files.
fn bar_frames(pass: &Pass<'_>, bar: &objc2_app_kit::NSProgressIndicator, _row: &Table) -> Table {
    let mut t = Table::new();
    let Some(window) = bar.window() else {
        out::put(&mut t, "error", out::unavailable(NO_WINDOW));
        return t;
    };
    let appearance = window
        .appearance()
        .map(|a| a.name().to_string())
        .unwrap_or_default();
    let key = APPEARANCES
        .iter()
        .find(|(_, name)| *name == appearance)
        .map_or("unknown", |(k, _)| *k);
    let dir = pass.out_dir.join(key).join("controls_more");
    let rel = format!("{key}/controls_more");
    let region = crate::macos::shots::quartz_rect(
        pass.primary_height,
        crate::macos::shots::grown(crate::macos::shots::screen_frame(bar), 4.0),
    );
    out::put(&mut t, "region_quartz_xywh", rect(region));
    let start = std::time::Instant::now();
    let mut frames = Vec::new();
    for n in 0..BAR_FRAMES {
        let due = BAR_STEP.saturating_mul(n);
        while start.elapsed() < due {
            let until =
                objc2_foundation::NSDate::dateWithTimeIntervalSinceNow(BAR_PUMP.as_secs_f64());
            while let Some(event) = pass.app.nextEventMatchingMask_untilDate_inMode_dequeue(
                objc2_app_kit::NSEventMask::Any,
                Some(&until),
                ffi::default_run_loop_mode(),
                true,
            ) {
                pass.app.sendEvent(&event);
            }
        }
        let at = start.elapsed();
        let file = match crate::macos::shots::screen_rep(region) {
            Ok(rep) => crate::macos::shots::write_rep(
                &rep,
                &dir,
                &rel,
                &format!("bar-indeterminate-{n:03}.png"),
            ),
            Err(reason) => out::unavailable(reason),
        };
        let mut f = Table::new();
        out::put(&mut f, "ms", out::float(at.as_secs_f64() * 1000.0));
        out::put(&mut f, "file", file);
        frames.push(Value::Table(f));
    }
    out::put(&mut t, "frames", out::array(frames));
    t
}

/// The overlay scroll view's knob: its scroller strip grabbed at rest, then
/// a line scroll posted with the cursor over the content (not the bar) and
/// the strip grabbed every `KNOB_STEP` until it is the rest grab's again,
/// for at most `KNOB_LIMIT`.
fn overlay_knob(pass: &Pass<'_>, window: &NSWindow, scroll: &NSScrollView) -> Table {
    let mut t = Table::new();
    let appearance = window
        .appearance()
        .map(|a| a.name().to_string())
        .unwrap_or_default();
    let key = APPEARANCES
        .iter()
        .find(|(_, name)| *name == appearance)
        .map_or("unknown", |(k, _)| *k);
    let dir = pass.out_dir.join(key).join("controls_more");
    let rel = format!("{key}/controls_more");
    scroll_to_middle(scroll);
    pass.settle(window, SETTLE_STEPS);
    let f = crate::macos::shots::screen_frame(scroll);
    let Some(scroller) = scroll.verticalScroller() else {
        out::put(&mut t, "error", out::unavailable("no vertical scroller"));
        return t;
    };
    let width = scroller.frame().size.width;
    out::put(
        &mut t,
        "scrollerStyle",
        out::text(scroller_style_name(scroll.scrollerStyle())),
    );
    let strip = NSRect::new(
        NSPoint::new(f.origin.x + f.size.width - width, f.origin.y),
        NSSize::new(width, f.size.height),
    );
    let region = crate::macos::shots::quartz_rect(pass.primary_height, strip);
    out::put(&mut t, "strip_quartz_xywh", rect(region));
    let over = pass.quartz(NSPoint::new(
        f.origin.x + 20.0,
        f.origin.y + f.size.height / 2.0,
    ));
    out::put(&mut t, "cursor_quartz_xy", out::floats(&[over.x, over.y]));
    if let Some(reason) = pass.posts_error(window, &[over], false) {
        out::put(&mut t, "error", out::unavailable(reason));
        return t;
    }
    let grab = || {
        crate::macos::shots::screen_rep(region)
            .and_then(|rep| Rgba::from_rep(&rep).map(|rgba| (rep, rgba)))
    };
    let rest = match grab() {
        Ok((rep, rgba)) => {
            out::put(
                &mut t,
                "rest",
                crate::macos::shots::write_rep(&rep, &dir, &rel, "knob-rest.png"),
            );
            rgba
        }
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let _ = crate::macos::shots::post_mouse(
        objc2_core_graphics::CGEventType::MouseMoved,
        over,
        objc2_core_graphics::CGMouseButton::Left,
        1,
    );
    let _ = objc2_core_graphics::CGWarpMouseCursorPosition(over);
    pass.settle(window, 4);
    let event =
        CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, KNOB_LINES, 0, 0);
    let Some(event) = event else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the scroll-wheel CGEvent is NULL"),
        );
        return t;
    };
    let start = std::time::Instant::now();
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    let mut frames = Vec::new();
    let mut seen = false;
    let mut back = None;
    let mut n = 0u32;
    while start.elapsed() < KNOB_LIMIT {
        let due = KNOB_STEP.saturating_mul(n);
        while start.elapsed() < due {
            pass.settle(window, 1);
        }
        let at = start.elapsed();
        let mut fr = Table::new();
        out::put(&mut fr, "ms", out::float(at.as_secs_f64() * 1000.0));
        match grab() {
            Ok((rep, rgba)) => {
                let same = rgba.width == rest.width
                    && rgba.height == rest.height
                    && (0..rgba.height)
                        .all(|y| (0..rgba.width).all(|x| rgba.pixel(x, y) == rest.pixel(x, y)));
                out::put(&mut fr, "same_as_rest", out::boolean(same));
                out::put(
                    &mut fr,
                    "file",
                    crate::macos::shots::write_rep(&rep, &dir, &rel, &format!("knob-{n:03}.png")),
                );
                if !same {
                    seen = true;
                } else if seen {
                    back = Some(at);
                }
            }
            Err(reason) => out::put(&mut fr, "error", out::unavailable(reason)),
        }
        frames.push(Value::Table(fr));
        n = n.saturating_add(1);
        if back.is_some() {
            break;
        }
    }
    out::put(&mut t, "knob_shown", out::boolean(seen));
    out::put(
        &mut t,
        "strip_back_to_rest_after_ms",
        back.map_or_else(
            || {
                out::unavailable(format!(
                    "the strip was not its rest grab again within {} ms",
                    KNOB_LIMIT.as_millis()
                ))
            },
            |d| out::float(d.as_secs_f64() * 1000.0),
        ),
    );
    out::put(&mut t, "frames", out::array(frames));
    let _ = pass.park(window, Parking::Controls);
    scroll_to_middle(scroll);
    t
}

fn build_more_sheet(pass: &Pass<'_>) -> Result<(Sheet, MoreKeep), String> {
    use objc2_app_kit::{
        NSDatePicker, NSDatePickerElementFlags, NSDatePickerStyle, NSOutlineView, NSPathControl,
        NSPathControlItem, NSProgressIndicator, NSProgressIndicatorStyle, NSScrollerKnobStyle,
        NSSearchField, NSSecureTextField, NSStepper, NSTableViewGridLineStyle, NSTokenField,
    };
    let mtm = pass.mtm;
    let (window, content, backdrop) = sheet_window(mtm, MORE_ORIGIN, MORE_CONTENT, false)?;
    let height = MORE_CONTENT.height;
    let size = NSControlSize::Regular;
    let place = |control: &NSControl, x: f64, row: f64| {
        super::place(control, &content, x, row, height);
    };
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let mut cases: Vec<Case> = Vec::new();
    let mut views: Vec<(&'static str, Retained<NSView>)> = Vec::new();
    let mut add_case = |name: &'static str, setup: &'static str, control: &NSControl| {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup,
            control: control.retain(),
            button: None,
            clickable: false,
            focus: false,
        });
    };

    // Row 0: the disabled pop-up and field, the stepper beside its field,
    // the secure and the search field.
    let popup = NSPopUpButton::new(mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    popup.setEnabled(false);
    control_common(&popup, size);
    place(&popup, c0, 0.0);
    add_case(
        "popup_disabled",
        "NSPopUpButton, two items, the first selected, disabled",
        &popup,
    );
    let field = |text: &str| {
        let f = NSTextField::new(mtm);
        f.setBezeled(true);
        f.setEditable(true);
        f.setStringValue(&ns(text));
        control_common(&f, size);
        f
    };
    let disabled_field = field(FIELD_TEXT);
    disabled_field.setEnabled(false);
    place(&disabled_field, c1, 0.0);
    add_case(
        "text_field_disabled",
        "NSTextField, bezeled, editable, disabled",
        &disabled_field,
    );
    let stepper_field = field("5");
    place(&stepper_field, c2, 0.0);
    stepper_field.setFrameSize(NSSize::new(
        MORE_STEPPER_FIELD_WIDTH,
        stepper_field.frame().size.height,
    ));
    let stepper = NSStepper::new(mtm);
    stepper.setMinValue(0.0);
    stepper.setMaxValue(10.0);
    stepper.setIncrement(1.0);
    stepper.setDoubleValue(5.0);
    control_common(&stepper, size);
    place(&stepper, c2 + MORE_STEPPER_FIELD_WIDTH + 4.0, 0.0);
    add_case(
        "stepper_field",
        "NSTextField, bezeled, editable, \"5\", 60 pt wide, beside the stepper",
        &stepper_field,
    );
    add_case(
        "stepper",
        "NSStepper, 0 to 10 by 1 at 5, 4 pt right of its field",
        &stepper,
    );
    let secure = NSSecureTextField::new(mtm);
    secure.setStringValue(&ns("secret"));
    control_common(&secure, size);
    place(&secure, c3, 0.0);
    secure.setFrameSize(NSSize::new(MORE_WIDE, secure.frame().size.height));
    add_case(
        "secure_field",
        "NSSecureTextField, stringValue \"secret\", 150 pt wide",
        &secure,
    );
    let search = NSSearchField::new(mtm);
    search.setStringValue(&ns("Search text"));
    control_common(&search, size);
    place(&search, c4, 0.0);
    search.setFrameSize(NSSize::new(MORE_WIDE, search.frame().size.height));
    add_case(
        "search_field",
        "NSSearchField, stringValue \"Search text\", 150 pt wide",
        &search,
    );

    // Row 1: the read-only selectable field, the token field, the path
    // control, the textual date picker and the indeterminate bar.
    let read_only = field(FIELD_TEXT);
    read_only.setEditable(false);
    read_only.setSelectable(true);
    place(&read_only, c0, 1.0);
    add_case(
        "text_field_read_only",
        "NSTextField, bezeled, not editable, selectable",
        &read_only,
    );
    let tokens = NSTokenField::new(mtm);
    let names = [ns("alpha"), ns("beta")];
    ffi::set_tokens(
        &tokens,
        &objc2_foundation::NSArray::from_retained_slice(&names),
    );
    control_common(&tokens, size);
    place(&tokens, c1, 1.0);
    tokens.setFrameSize(NSSize::new(MORE_WIDE, tokens.frame().size.height));
    add_case(
        "token_field",
        "NSTokenField, objectValue [\"alpha\", \"beta\"], 150 pt wide",
        &tokens,
    );
    let path = NSPathControl::new(mtm);
    let items: Vec<Retained<NSPathControlItem>> = ["Folder", "Subfolder", "File"]
        .iter()
        .map(|title| {
            let item = NSPathControlItem::new();
            item.setTitle(&ns(title));
            item
        })
        .collect();
    path.setPathItems(&objc2_foundation::NSArray::from_retained_slice(&items));
    control_common(&path, size);
    place(&path, c2, 1.0);
    path.setFrameSize(NSSize::new(MORE_WIDE, path.frame().size.height));
    add_case(
        "path_control",
        "NSPathControl, pathItems Folder, Subfolder, File (NSPathControlItem titles), 150 pt wide",
        &path,
    );
    let date = |style: NSDatePickerStyle| {
        let d = NSDatePicker::new(mtm);
        d.setDatePickerStyle(style);
        d.setDatePickerElements(NSDatePickerElementFlags::YearMonthDay);
        d.setTimeZone(Some(
            &objc2_foundation::NSTimeZone::timeZoneForSecondsFromGMT(0),
        ));
        d.setDateValue(&objc2_foundation::NSDate::dateWithTimeIntervalSince1970(
            MORE_DATE,
        ));
        control_common(&d, size);
        d
    };
    let date_text = date(NSDatePickerStyle::TextFieldAndStepper);
    place(&date_text, c3, 1.0);
    add_case(
        "date_picker_textual",
        "NSDatePicker, textFieldAndStepper, yearMonthDay, 2026-01-01 UTC",
        &date_text,
    );
    let date_calendar = date(NSDatePickerStyle::ClockAndCalendar);
    date_calendar.sizeToFit();
    date_calendar.setFrameOrigin(MORE_CALENDAR_ORIGIN);
    content.addSubview(&date_calendar);
    add_case(
        "date_picker_graphical",
        "NSDatePicker, clockAndCalendar, yearMonthDay, 2026-01-01 UTC",
        &date_calendar,
    );

    let bar = |indeterminate: bool, value: f64| {
        let b = NSProgressIndicator::new(mtm);
        b.setStyle(NSProgressIndicatorStyle::Bar);
        b.setIndeterminate(indeterminate);
        b.setMinValue(0.0);
        b.setMaxValue(100.0);
        b.setDoubleValue(value);
        b.setControlSize(size);
        b.sizeToFit();
        b.setFrameSize(NSSize::new(MORE_WIDE, b.frame().size.height));
        content.addSubview(&b);
        b
    };
    let row_mid = |row: f64, h: f64| {
        let bottom = height - super::BUTTON_MARGIN - (row + 1.0) * ROW_STEP;
        (bottom + (ROW_STEP - h) / 2.0).floor()
    };
    let indeterminate = bar(true, 0.0);
    indeterminate.setFrameOrigin(NSPoint::new(
        c4,
        row_mid(1.0, indeterminate.frame().size.height),
    ));
    ffi::start_animation(&indeterminate);
    views.push((
        "bar_indeterminate",
        Retained::into_super(indeterminate.retain()),
    ));
    for ((name, value), x) in [("bar_0", 0.0), ("bar_50", 50.0), ("bar_100", 100.0)]
        .into_iter()
        .zip([c0, c1, c2])
    {
        let b = bar(false, value);
        b.setFrameOrigin(NSPoint::new(x, row_mid(2.0, b.frame().size.height)));
        views.push((name, Retained::into_super(b)));
    }

    // The titled box, the table with its header, the outline view, the
    // overlay scroll view and the two legacy scrollers' knob styles.
    let card = NSBox::initWithFrame(NSBox::alloc(mtm), MORE_BOX_FRAME);
    card.setBoxType(NSBoxType::Primary);
    card.setTitle(&ns("Group"));
    card.setTitlePosition(NSTitlePosition::AtTop);
    content.addSubview(&card);
    views.push(("box_titled", Retained::into_super(card)));

    let mut sources = Vec::new();
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), MORE_TABLE_FRAME);
    scroll.setHasVerticalScroller(true);
    let table = NSTableView::new(mtm);
    let ids: Vec<Retained<NSString>> = MORE_COLUMNS.iter().map(|c| ns(c)).collect();
    let mut columns = Vec::new();
    for (id, title) in ids.iter().zip(MORE_COLUMNS) {
        let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), id);
        column.setTitle(&ns(title));
        column.setWidth((MORE_TABLE_FRAME.size.width - 30.0) / 3.0);
        table.addTableColumn(&column);
        columns.push(column);
    }
    let rows: Vec<Vec<Retained<NSView>>> = (0..MORE_ROWS)
        .map(|r| {
            MORE_COLUMNS
                .iter()
                .map(|c| {
                    Retained::into_super(Retained::into_super(NSTextField::labelWithString(
                        &ns(&format!("{c} {}", r.saturating_add(1))),
                        mtm,
                    )))
                })
                .collect()
        })
        .collect();
    let source = ffi::TableSource::new(mtm, ids, rows);
    ffi::set_table_source(&table, Some(&source));
    sources.push(source);
    table.setGridStyleMask(
        NSTableViewGridLineStyle::SolidVerticalGridLineMask
            | NSTableViewGridLineStyle::SolidHorizontalGridLineMask,
    );
    table.setUsesAlternatingRowBackgroundColors(true);
    if let Some(column) = columns.get(MORE_SORTED_COLUMN) {
        let arrow = objc2_app_kit::NSImage::imageNamed(&ns("NSAscendingSortIndicator"));
        table.setIndicatorImage_inTableColumn(arrow.as_deref(), column);
        table.setHighlightedTableColumn(Some(column));
    }
    scroll.setDocumentView(Some(&table));
    content.addSubview(&scroll);
    table.reloadData();
    table.selectRowIndexes_byExtendingSelection(
        &NSIndexSet::indexSetWithIndex(MORE_SELECTED_ROW),
        false,
    );
    scroll.tile();
    table.tile();
    views.push((
        "table",
        Retained::into_super(Retained::into_super(table.retain())),
    ));

    let outline_scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), MORE_OUTLINE_FRAME);
    let outline = NSOutlineView::new(mtm);
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("outline"));
    column.setWidth(MORE_OUTLINE_FRAME.size.width - 20.0);
    outline.addTableColumn(&column);
    ffi::set_outline_column(&outline, &column);
    outline.setHeaderView(None);
    let label = |text: &str| -> Retained<NSView> {
        let cell = NSTableCellView::initWithFrame(
            NSTableCellView::alloc(mtm),
            NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(MORE_OUTLINE_FRAME.size.width - 20.0, 17.0),
            ),
        );
        let l = NSTextField::labelWithString(&ns(text), mtm);
        l.sizeToFit();
        cell.addSubview(&l);
        ffi::set_text_field(&cell, &l);
        Retained::into_super(cell)
    };
    let node = |title: &str, group: bool, children: Vec<usize>| ffi::OutlineNode {
        item: ns(title),
        view: label(title),
        group,
        children,
    };
    let nodes = vec![
        node("Group", true, vec![1, 2]),
        node("Parent", false, vec![3]),
        node("Item", false, vec![]),
        node("Child", false, vec![]),
    ];
    let outline_source = ffi::OutlineSource::new(mtm, nodes, vec![0]);
    ffi::set_outline_source(&outline, Some(&outline_source));
    outline_scroll.setDocumentView(Some(&outline));
    content.addSubview(&outline_scroll);
    outline.reloadData();
    ffi::expand_all(&outline);
    outline_scroll.tile();
    views.push((
        "outline",
        Retained::into_super(Retained::into_super(Retained::into_super(outline.retain()))),
    ));

    let overlay = scroll_in(mtm, MORE_OVERLAY_FRAME, NSScrollerStyle::Overlay);
    content.addSubview(&overlay);
    overlay.tile();
    scroll_to_middle(&overlay);
    views.push(("overlay_scroll", Retained::into_super(overlay.retain())));
    for (name, frame, style) in [
        (
            "legacy_knob_dark",
            MORE_DARK_FRAME,
            NSScrollerKnobStyle::Dark,
        ),
        (
            "legacy_knob_light",
            MORE_LIGHT_FRAME,
            NSScrollerKnobStyle::Light,
        ),
    ] {
        let s = scroll_in(mtm, frame, NSScrollerStyle::Legacy);
        if let Some(document) = s.documentView() {
            document.setFrameSize(NSSize::new(frame.size.width, LONG_DOCUMENT));
        }
        s.setScrollerKnobStyle(style);
        content.addSubview(&s);
        s.tile();
        scroll_to_middle(&s);
        views.push((name, Retained::into_super(s)));
    }

    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[MORE_CONTENT.width, MORE_CONTENT.height]),
    );
    let sheet = Sheet {
        name: "controls_more",
        window,
        content,
        backdrop,
        cases,
        pointer_states: false,
        settled: false,
        notes,
    };
    Ok((
        sheet,
        MoreKeep {
            _sources: sources,
            _outline_source: outline_source,
            outline: outline.retain(),
            tables: vec![table],
            bar: indeterminate,
            overlay,
            views,
        },
    ))
}

fn more_method_text() -> String {
    format!(
        "a second sheet (controls_more), its window (content {} from {}) made key as the first's, captured per appearance as the first is (normal over every backdrop, highlighted; no target is hovered or pressed); row 0: an NSPopUpButton (Option, Other) disabled, a bezeled editable NSTextField disabled, a {MORE_STEPPER_FIELD_WIDTH} pt field \"5\" with an NSStepper (0 to 10 by 1 at 5) 4 pt right of it, an NSSecureTextField \"secret\" and an NSSearchField \"Search text\" each {MORE_WIDE} pt wide; row 1: a bezeled NSTextField not editable but selectable, an NSTokenField of the tokens alpha and beta, an NSPathControl of three NSPathControlItems (Folder, Subfolder, File), an NSDatePicker textFieldAndStepper and an indeterminate NSProgressIndicator bar (startAnimation:), each wide one {MORE_WIDE} pt; row 2: determinate bars at 0, 50 and 100 of 0 to 100; columns at x {COLUMN_X:?}; below: an NSDatePicker clockAndCalendar at {}, both pickers yearMonthDay of 2026-01-01 UTC; an NSScrollView overlay scroller {} over a document three times its height; a view-based NSTableView {} with its header, columns {MORE_COLUMNS:?}, {MORE_ROWS} rows of labels, the ascending sort indicator (imageNamed: NSAscendingSortIndicator) and highlightedTableColumn on column {MORE_SORTED_COLUMN} (0-based), gridStyleMask solid vertical and horizontal, usesAlternatingRowBackgroundColors, row {MORE_SELECTED_ROW} (0-based) selected; an NSOutlineView {} without a header, a group row Group (outlineView:isGroupItem: YES) holding Parent (holding Child) and Item, all expanded; two legacy scrollers {} and {} over documents {LONG_DOCUMENT} pt tall, scrollerKnobStyle dark and light; an NSBox primary titled Group {}; reads: each view's class, frame from the window frame's top left, intrinsicContentSize, a scroll view's knob style and its vertical scroller's knob and slot rects, the table's rowHeight, intercellSpacing, selectedRow, gridStyleMask, header frame and rows; per appearance: indeterminate_bar, the bar's screen frame grown by 4 pt grabbed with CGWindowListCreateImage {BAR_FRAMES} times {} ms apart, each due time counted from the first grab and the run loop run in its default mode in steps of 2 ms (nextEventMatchingMask:untilDate:inMode:dequeue:, every event sent) until it comes (run D; <appearance>/controls_more/bar-indeterminate-NNN.png, each grab's ms); overlay_scroll, the overlay scroll view's scroller strip grabbed at rest (knob-rest.png), the cursor warped and moved 20 pt in from the scroll view's left edge at half its height (over the content, not the bar), one scroll-wheel event of {KNOB_LINES} lines posted, the strip grabbed every {} ms (knob-NNN.png, same_as_rest) until it is the rest grab again after differing, at most {} ms",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), MORE_CONTENT)),
        point_text(MORE_ORIGIN),
        point_text(MORE_CALENDAR_ORIGIN),
        rect_text(MORE_OVERLAY_FRAME),
        rect_text(MORE_TABLE_FRAME),
        rect_text(MORE_OUTLINE_FRAME),
        rect_text(MORE_DARK_FRAME),
        rect_text(MORE_LIGHT_FRAME),
        rect_text(MORE_BOX_FRAME),
        BAR_STEP.as_millis(),
        KNOB_STEP.as_millis(),
        KNOB_LIMIT.as_millis(),
    )
}

fn method_text() -> String {
    format!(
        "one titled NSWindow ({} x {} pt content from {}, empty title) holding the button pass's backdrop box and, at the regular control size with systemFontOfSize: of systemFontSizeForControlSize:, sized to fit and centred in rows {ROW_STEP} pt apart from the content's top: row 0 a check box off and one on (title \"{CHECK_TITLE}\"), a disclosure button (titled \"{DISCLOSURE_TITLE}\", sized to fit, then widened to {DISCLOSURE_WIDTH} pt; its title is drawn in the cell's titleRectForBounds:, clipped to it where the title is wider; targets.disclosure: title_rect_xywh, that rect, title_size_wh, the attributed title's size) and a push disclosure button, both push-on-push-off and off, and a push button (\"{TITLE}\"); row 1 a pop-up button ({POPUP_ITEMS:?}, the first selected), an editable bezeled text field (\"{FIELD_TEXT}\"), a segmented control ({SEGMENTS:?}, each {SEGMENT_WIDTH} pt wide, segment 0 selected) and, in the fifth column, a switch, off; row 2 a horizontal slider, 0 to {} at {SLIDER_VALUE}, {SLIDER_WIDTH} pt wide, and in the third and fourth columns a radio button off and one on (\"{RADIO_TITLE}\", NSButtonTypeRadio, no action, so the two form no group; set back to off and on after each press) and, in the fifth column, a switch, on (switch_on; set back to on after each press); row 3 a check box off and one on and a radio button off and one on, each disabled (setEnabled: NO; neither hovered nor pressed: their states are the sheet's normal and highlighted ones; targets.<name>: the indicator's rect and title_rect_xywh as the disclosure button's, for every check box and radio button), and in the fifth column a link: a label \"{LINK_TEXT}\" (labelWithString:, selectable, allowsEditingTextAttributes) whose attributed string carries NSLinkAttributeName {LINK_URL} over all of it (hovered only: a press would open the URL); row 4 at x {TRIANGLE_X} a disclosure triangle (NSButtonTypePushOnPushOff, NSBezelStyleDisclosure, empty title, off; disclosure_triangle; set back to off after each press); under it two scroll views at {scroll} and {overlay} (x, y), each {} x {} pt with a vertical scroller (autohidesScrollers NO), the first set to NSScrollerStyleLegacy, the second to NSScrollerStyleOverlay, each document view an empty NSView {SCROLL_DOCUMENT_FACTOR} times the scroll view's height, scrolled to its middle, and neither the scroll view nor its clip view drawing a background (drawsBackground NO on both), so the backdrop shows behind the scroller; once the window is shown and settled each scroll view's style read (scroll_views.scrollerStyle_when_shown), set again and the scroll view tiled and scrolled to its middle again (scroll_views: the styles read back after that, drawsBackground and contentView_drawsBackground, each vertical scroller's isHidden, alphaValue, knobProportion and doubleValue, and NSScroller's preferredScrollerStyle), and so again once each appearance is set (<appearance>.scroll_views: scrollerStyle_read, then scrollerStyle_after_set); below them two view-based tables of {TABLE_ROWS} rows (one column {TABLE_COLUMN_WIDTH} pt, no header, each cell a label \"{ROW_TEXT}\", no row selected) in scroll views at {} (default style) and {} (NSTableViewStyleSourceList), an NSTabView at {} with tabs {TABS:?} (the first selected, its items without views), a vertical NSSplitView at {} with two empty panes, and an NSBox (NSBoxPrimary, no title) at {}; the window's NSToolbar holds one item whose view is an NSButton (NSBezelStyleToolbar, \"{TITLE}\"); the window made key as a button sheet's; per appearance: normal (the cursor parked {park}; so again after the hovered and the pressed states, cursor_parked), highlighted (highlight: YES on every NSButton, the pop-up button among them: each cell highlighted and the control redrawn, the pop-up's menu not opened), then per target the cursor moved to the centre of the target's part as the button pass's hovered state moves it, captured over every backdrop (hovered-<target>), and per pressed target, per backdrop, the cursor moved there and a real mouse-down captured during the press as the button pass's clicked state takes it (clicked-<target>[-over-<backdrop>].png; the mouse-up posted once the capture is done, on the main thread by a timer in the run loop's common modes, which fires in the control's tracking loop, where windowNumberAtPoint: at the press point, read just before it, gives the probe's window or another window its process owns (kCGWindowOwnerPID; the pop-up's menu), else to the probe's process alone (CGEventPostToPid) with the press's error (mouseUp_window_under, mouseUp_window_is_ours, mouseUp_posted_to); the pop-up's mouse-up followed {delay} s later by an Escape down and up, to the HID event tap where the probe's application is active, else to its process alone with the error (escape_NSApp_isActive, escape_posted_to); where the timer has posted no release {wait_steps} pump steps after the capture, the capture thread posts it to the probe's process alone (release_by_watchdog, the press's error); firstResponder_class_after_press, the class of the window's first responder read after the mouse-up, before the control is set back: the text field's press makes its field editor the first responder), the control set back after each press (the text field: makeFirstResponder: nil, the first responder's class read back (firstResponder_class_after_reset), and its text set again; the tables: the selection cleared and makeFirstResponder: nil, read back as the text field's; the split view: setPosition:ofDividerAtIndex: 0 to the first pane's right edge read when it was built; the scroll views: scrolled to their middle again); a press is posted only where windowNumberAtPoint: at the press point gives the probe's window (window_at_press_is_ours), else it is skipped and its error recorded; for the scroller knobs the hovered state is taken per backdrop as the press is, and before each hovered and pressed capture, once the cursor is over the knob, the scrollers are shown (an overlay scroller's knob is drawn only while shown; reveal): a scroll-wheel CGEvent of {REVEAL_LINES} line (wheel1 {REVEAL_LINES}) and one of as many with wheel1 negated posted at the cursor (kCGScrollEventUnitLine), each where windowNumberAtPoint: at the cursor, read just before it, gives the probe's window (else that scroll is not posted and is the reveal's error), each followed by {REVEAL_STEPS} steps and the vertical scroller's doubleValue read (reveal.verticalScroller_doubleValue_before, reveal.scrolls), then the scroll view scrolled to its middle again and its flashScrollers; knob_drawn: in the capture over the window's background, the pixels of the knob's own rect (the vertical scroller's rectForPart: NSScrollerKnob read after the state's captures, the view scrolled to its middle as at them; knob_in_window_from_top_left_xywh) that differ from the scroll view's background read at the middle of its clip view (background_raw), where none does the state's error (the knob is not drawn) (targets: their parts' rects, each read once the window is shown and settled, the cases' reads too; a part whose view is in no window, or that is empty or does not lie within its view's bounds, is the target's error and the target is neither hovered nor pressed; a case whose control is in no window gets an error for its geometry and its layer's measures and is not highlighted; behind_part: what is drawn behind the part, a line per view (class, frame, isOpaque and, for a scroll view or clip view, drawsBackground; for a visual effect view, material, blendingMode and state; for a table, backgroundColor in sRGB, usesAlternatingRowBackgroundColors, style and effectiveStyle): the target's view, with a scroll view its clip view and, for a knob, its vertical scroller, then each view up to the content view and, under the next one up, its visible subviews that overlap the part, with theirs, and the content view's subviews under the target's that overlap it, the backdrop box left out; a table's enclosing_scroll_view_tree, its scroll view's every subview; over_backdrop: whether the part lies within the backdrop box and nothing behind it covers it (backdrop_covered_by: a scroll view or clip view that draws its background, a visual effect view, a table whose backgroundColor has alpha above 0 or no sRGB form, a legacy scroller's knob slot behind its knob), where not its layer is the composite over what lies behind it; per appearance, normal.backdrop_shows: per target the pixels of its part that differ between the normal captures over the black and the white backdrop, and the target's error where over_backdrop is true and none does (the flag checked by the data; a covering view may be translucent, so a covered part's differing pixels are no error); the table rows: rectOfRow: {TABLE_TARGET_ROW}; the segment: the middle third; the slider: knobRectFlipped:; the disclosure button: from its left edge to the end of the cell's titleRectForBounds:, the slot its title is drawn in; the tab: tab {TAB_TARGET}'s rect from the tabs table; the split divider: from the first pane's right edge, dividerThickness wide; the scroller knobs: the vertical scroller's rectForPart: NSScrollerKnob, in the scroll view's coordinates); each layer is solved from the black and white captures as the button pass's (layer_method); diff_from_normal compares a state's capture over the window's background with the normal one inside the target's view frame grown by {DIFF_MARGIN} pt; then the toolbar sheet (toolbar_sheet, its method), the toolbar items sheet (toolbar_items_sheet, its method), the toolbar states sheet (toolbar_states_sheet, its method) and the second controls sheet (controls_more, its method)",
        CONTROLS_CONTENT.width,
        CONTROLS_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        2.0 * SLIDER_VALUE,
        SCROLL_FRAME.size.width,
        SCROLL_FRAME.size.height,
        point_text(TABLE_FRAME.origin),
        point_text(SOURCE_LIST_FRAME.origin),
        point_text(TAB_VIEW_FRAME.origin),
        point_text(SPLIT_FRAME.origin),
        point_text(BOX_FRAME.origin),
        scroll = point_text(SCROLL_FRAME.origin),
        overlay = point_text(OVERLAY_SCROLL_FRAME.origin),
        delay = super::CLICK_CAPTURE_DELAY.as_secs_f64(),
        wait_steps = super::CLICK_WAIT_STEPS,
        park = super::park_text(Parking::Controls),
    )
}

fn toolbar_method_text() -> String {
    format!(
        "after the controls sheet's window is closed, one titled NSWindow ({} x {} pt content from {}, empty title) given NSWindowStyleMaskFullSizeContentView and titlebarAppearsTransparent YES, so its content view lies under its title bar and toolbar, holding the button pass's backdrop box made the content view's bounds once the window is shown (styleMask_fullSizeContentView, titlebarAppearsTransparent and content_in_window_from_top_left_xywh read back); its NSToolbar (identifier {TOOLBAR_SHEET_ID}) holds one item whose view is an NSButton (NSBezelStyleToolbar, \"{TITLE}\"), as the controls sheet's; the window made key as a button sheet's; per appearance normal, highlighted (highlight: YES on the button), the button hovered and the button pressed, each over every backdrop, as the controls sheet's targets (targets.toolbar_button: its part the button's bounds; over_backdrop, behind_part, backdrop_covered_by and normal.backdrop_shows as the controls sheet's; the button lies in the toolbar, not under the content view, so behind_part says so and over_backdrop is whether it lies within the backdrop box); its captures in <appearance>/controls_toolbar/; each layer solved from the black and white captures as the button pass's (layer_method); every capture of the sheet taken settled, as its glass button's look follows what lies behind it: {} captures {} ms apart (a pressed state's during the press, from the capture thread) to <file stem>-try<n>.png, the first that is pixel for pixel the one before it copied to the state's file (settle: captures, files, settled_at, counted from 1), where none is the last read and the state's error; each capture's backdrop named (backdrop)",
        super::SETTLED_TRIES,
        crate::macos::PUMP_STEP
            .saturating_mul(super::SETTLED_GAP_STEPS)
            .as_millis(),
        TOOLBAR_CONTENT.width,
        TOOLBAR_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
    )
}

fn toolbar_items_method_text() -> String {
    let ids: Vec<&str> = TOOLBAR_ITEMS.iter().map(|(id, _)| *id).collect();
    format!(
        "after the toolbar sheet's window is closed, a window made as the toolbar sheet's (content view under its transparent title bar and toolbar, the backdrop box the content view's bounds once shown); its NSToolbar (identifier {TOOLBAR_ITEMS_SHEET_ID}, its display mode and the window's toolbarStyle left at their defaults and recorded: displayMode_raw, toolbarStyle_raw) holds the image items {TOOLBAR_ITEMS:?} (identifier, label), left to right, each with the button pass's symbol image, autovalidates NO, no target and no action, the last setEnabled: NO, the others YES (items: label, isEnabled and isBordered read back once shown); every item is in the delegate's toolbarSelectableItemIdentifiers:, and setSelectedItemIdentifier: {:?} once the toolbar is given to the window (selectedItemIdentifier_when_shown; per appearance selectedItemIdentifier); the targets are the views AppKit made for the image items (each NSToolbarImageView's superview in the window's frame view, ordered by x and matched to {ids:?}; another number of them is the targets' error), each its view's bounds; {:?} hovered and pressed, {:?} hovered only, {:?} neither (a disabled item is not hovered, as the controls sheet's disabled controls), after each press setSelectedItemIdentifier: {:?} again and read back (selectedItemIdentifier_after_reset); the window made key as a button sheet's; per appearance normal, highlighted (no NSButton of the probe's own here: the same as normal), hovered and pressed, each over every backdrop, as the toolbar sheet's (over_backdrop, behind_part, backdrop_covered_by, normal.backdrop_shows, settled captures, each capture's backdrop); per appearance labels.<item>: every NSTextField below the item's view, {ITEM_LABEL_DEPTH} levels deep (stringValue, isEnabled, frame in the window frame's points from its top left, textColor in sRGB resolved under the window's effective appearance with performAsCurrentDrawingAppearance:); its captures in <appearance>/controls_toolbar_items/; each layer solved from the black and white captures as the button pass's (layer_method)",
        TOOLBAR_ITEMS[0].0,
        TOOLBAR_ITEMS[0].0,
        TOOLBAR_ITEMS[1].0,
        TOOLBAR_ITEMS[2].0,
        TOOLBAR_ITEMS[0].0,
    )
}

/// The toolbar states sheet's method.
fn toolbar_states_method_text() -> String {
    let specimens: Vec<String> = TOOLBAR_SPECIMENS
        .iter()
        .map(|s| {
            format!(
                "{} ({}; {})",
                s.name,
                s.setup,
                match (s.hover, s.press) {
                    (true, true) => "hovered and pressed",
                    (true, false) => "hovered only",
                    (false, true) => "pressed only",
                    (false, false) => "neither hovered nor pressed",
                }
            )
        })
        .collect();
    format!(
        "after the toolbar items sheet's window is closed, one titled NSWindow ({} x {} pt content from {}, empty title) made as the controls sheet's, its title bar opaque and its content view below it (styleMask_fullSizeContentView and titlebarAppearsTransparent read back, both false), so the toolbar lies over no backdrop, as the controls sheet's; its NSToolbar (identifier {TOOLBAR_STATES_SHEET_ID}) holds, left to right, one item per specimen, each the item the controls sheet's toolbar button is given (autovalidates NO) whose view is an NSButton made as that one (setButtonType:, NSBezelStyleToolbar, \"{TITLE}\", sizeToFit), and a flexible space item (NSToolbarFlexibleSpaceItemIdentifier) between each two: {}; for an NSImageOnly specimen the title then set empty, and for each image specimen the button pass's symbol image set, imagePosition set (NSImageOnly, or NSImageLeading beside the title) and sizeToFit again; each disabled specimen's item and button setEnabled: NO; per appearance specimens.<target>: each button's state and isEnabled read before the states are captured; the window made key as a button sheet's; per appearance normal, highlighted (highlight: YES on every specimen's button), hovered and pressed, each over every backdrop, as the toolbar sheet's (targets.<target>: its part the button's bounds; settled captures, each capture's backdrop); after each press the pressed specimen set back to its state and that read back (state_after_reset); its captures in <appearance>/controls_toolbar_states/; each layer solved from the black and white captures as the button pass's (layer_method)",
        TOOLBAR_CONTENT.width,
        TOOLBAR_CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        specimens.join("; "),
    )
}

/// The controls sheet: every control placed from the first column's x, the
/// tables' and the scroll views' at theirs, each compared and read inside
/// its frame grown by `DIFF_MARGIN`. The toolbar sheet's one target lies in
/// the toolbar, a frame no constant gives, so it has no case.
#[cfg(test)]
pub(super) fn park_cases() -> Vec<super::ParkCase> {
    let left = COLUMN_X
        .iter()
        .copied()
        .chain([TABLE_FRAME.origin.x, SCROLL_FRAME.origin.x])
        .fold(CONTROLS_CONTENT.width, f64::min);
    vec![super::ParkCase {
        parking: Parking::Controls,
        window: "controls",
        content: CONTROLS_CONTENT,
        crops: vec![(
            "every control",
            super::from_origin(NSPoint::new(left, 0.0), CONTROLS_CONTENT, DIFF_MARGIN),
        )],
    }]
    .into_iter()
    .chain([specimens::park_case()])
    .chain(remaining::park_cases())
    .chain(last::park_cases())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree of four items by parent: 0 the root, 1 under it, 2 and 3
    /// under 1.
    const PARENTS: [Option<usize>; 4] = [None, Some(0), Some(1), Some(1)];

    fn parent(i: &usize) -> Option<usize> {
        PARENTS.get(*i).copied().flatten()
    }

    #[test]
    fn a_chain_runs_from_its_start_up_to_the_top_left_out() {
        assert_eq!(path_up(2, |i| *i == 0, parent), Some(vec![2, 1]));
        assert_eq!(path_up(3, |i| *i == 1, parent), Some(vec![3]));
        assert_eq!(path_up(1, |i| *i == 1, parent), Some(Vec::new()));
    }

    #[test]
    fn a_chain_whose_top_is_not_above_its_start_is_none() {
        assert_eq!(path_up(2, |i| *i == 3, parent), None);
        assert_eq!(path_up(0, |i| *i == 1, parent), None);
    }

    fn class(name: &str) -> String {
        name.to_owned()
    }

    #[test]
    fn only_what_draws_over_the_backdrop_covers_it() {
        let behind = [
            Behind::Other {
                class: class("NSTableView"),
            },
            Behind::Background {
                class: class("NSClipView"),
                draws: false,
            },
            Behind::Background {
                class: class("NSScrollView"),
                draws: true,
            },
            Behind::Table {
                class: class("NSTableView"),
                alpha: Some(0.0),
            },
            Behind::Table {
                class: class("NSOutlineView"),
                alpha: Some(1.0),
            },
            Behind::Table {
                class: class("NSTableView"),
                alpha: None,
            },
            Behind::Effect {
                class: class("NSVisualEffectView"),
            },
            Behind::Scroller {
                class: class("NSScroller"),
                legacy: false,
            },
            Behind::Scroller {
                class: class("NSScroller"),
                legacy: true,
            },
        ];
        assert_eq!(
            covering(&behind),
            vec![
                class("NSScrollView"),
                class("NSOutlineView (backgroundColor)"),
                class("NSTableView (backgroundColor, not convertible to sRGB)"),
                class("NSVisualEffectView"),
                class("NSScroller (legacy knob slot)"),
            ]
        );
    }

    #[test]
    fn nothing_drawn_behind_covers_nothing() {
        let behind = [
            Behind::Background {
                class: class("NSScrollView"),
                draws: false,
            },
            Behind::Scroller {
                class: class("NSScroller"),
                legacy: false,
            },
        ];
        assert!(covering(&behind).is_empty());
        assert!(covering(&[]).is_empty());
    }

    const GREY: [u8; 4] = [0x80, 0x80, 0x80, 0xff];
    const KNOB: [u8; 4] = [0x40, 0x40, 0x40, 0xff];

    /// A 4 x 3 capture, grey but for `KNOB` at (1, 1) and (2, 1).
    fn capture() -> Rgba {
        let mut pixels = vec![GREY; 12];
        for i in [5, 6] {
            if let Some(p) = pixels.get_mut(i) {
                *p = KNOB;
            }
        }
        Rgba::from_pixels(4, 3, pixels)
    }

    #[test]
    fn a_knob_is_counted_only_inside_its_rect() {
        let rgba = capture();
        let whole = PxRect {
            x0: 0,
            y0: 0,
            x1: 4,
            y1: 3,
        };
        let one = PxRect {
            x0: 2,
            y0: 0,
            x1: 4,
            y1: 3,
        };
        let none = PxRect {
            x0: 0,
            y0: 0,
            x1: 1,
            y1: 3,
        };
        assert_eq!(differing_from(&rgba, &whole, GREY), 2);
        assert_eq!(differing_from(&rgba, &one, GREY), 1);
        assert_eq!(differing_from(&rgba, &none, GREY), 0);
        assert_eq!(differing_from(&rgba, &whole, KNOB), 10);
    }

    #[test]
    fn pixels_beyond_a_capture_are_not_counted() {
        let rgba = capture();
        let beyond = PxRect {
            x0: 2,
            y0: 1,
            x1: 9,
            y1: 9,
        };
        assert_eq!(differing_from(&rgba, &beyond, GREY), 1);
        let other = Rgba::from_pixels(4, 3, vec![GREY; 12]);
        assert_eq!(differing_between(&rgba, &other, &beyond), (4, 1));
    }

    #[test]
    fn two_captures_differ_where_their_pixels_do() {
        let rgba = capture();
        let grey = Rgba::from_pixels(4, 3, vec![GREY; 12]);
        let whole = PxRect {
            x0: 0,
            y0: 0,
            x1: 4,
            y1: 3,
        };
        assert_eq!(differing_between(&rgba, &grey, &whole), (12, 2));
        assert_eq!(differing_between(&rgba, &capture(), &whole), (12, 0));
    }

    fn r(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }

    #[test]
    fn a_titled_part_ends_where_its_title_does_within_the_bounds() {
        let bounds = r(0.0, 0.0, 160.0, 20.0);
        assert_eq!(
            titled_rect(bounds, r(20.0, 2.0, 41.5, 16.0)),
            r(0.0, 0.0, 61.5, 20.0)
        );
        assert_eq!(
            titled_rect(bounds, r(20.0, 2.0, 400.0, 16.0)),
            r(0.0, 0.0, 160.0, 20.0)
        );
        assert_eq!(
            titled_rect(bounds, r(-30.0, 2.0, 10.0, 16.0)),
            r(0.0, 0.0, 0.0, 20.0)
        );
    }

    #[test]
    fn the_pass_checks_the_appearances_and_backdrops_the_probe_writes() {
        let appearances: Vec<&str> = crate::macos::APPEARANCES.iter().map(|(k, _)| *k).collect();
        assert_eq!(appearances, crate::CONTROLS_APPEARANCES);
        let backdrops: Vec<&str> = Backdrop::ALL
            .iter()
            .filter(|b| **b != Backdrop::Window)
            .map(|b| b.key())
            .collect();
        assert_eq!(backdrops, crate::OVER_BACKDROPS);
    }
}
