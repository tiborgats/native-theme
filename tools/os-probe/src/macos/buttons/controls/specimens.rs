//! The specimens pass (`--button-pass --specimens`, run E): one window of
//! the controls that are painted with the accent, with the plain ones beside
//! them, its text field focused and its toolbar holding a plain and a
//! toggled-on button, captured as the controls sheet is (at rest and
//! highlighted over every backdrop, the slider's knob, a switch and the
//! selected segment pressed); every `NSColor` as the process reports it; and
//! a menu with one row highlighted. It is short, so the workflow starts it
//! once per accent of System Settings and once per accessibility switch.

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadOnly, Message};
use objc2_app_kit::{
    NSBezelStyle, NSButton, NSButtonType, NSControl, NSControlSize, NSControlStateValueMixed,
    NSPopUpButton, NSProgressIndicator, NSProgressIndicatorStyle, NSSegmentedControl, NSSlider,
    NSSwitch, NSTextField, NSToolbar, NSToolbarItem, NSView,
};
use objc2_foundation::{NSOperatingSystemVersion, NSPoint, NSSize};
use toml::Table;

use super::{
    CHECK_TITLE, COLUMN_X, CONTROLS_ORIGIN, FIELD_TEXT, POPUP_ITEMS, Part, Pending, RADIO_TITLE,
    ROW_STEP, Reset, SEGMENT_WIDTH, SEGMENTS, SLIDER_VALUE, SLIDER_WIDTH, TITLE, TOOLBAR_SPECIMENS,
    appearances, close, first_responder, place_targets, sheet_reads, specimen_button,
    toolbar_view_item,
};
use crate::macos::buttons::{
    self, BUTTON_MARGIN, Case, Pass, Sheet, extras, from_top_left, sheet_window,
};
use crate::macos::shots::Session;
use crate::macos::{
    SETTLE_STEPS, colors_table, control_common, ffi, menus, ns, point_text, rect, state_value,
};
use crate::out;

/// The sheet's content size, in points.
const CONTENT: NSSize = NSSize::new(900.0, 280.0);

/// The progress bar's and the text field's widths.
const BAR_WIDTH: f64 = 150.0;
const FIELD_WIDTH: f64 = 100.0;

/// The selected segment: the middle one, the part `Part::MiddleThird` finds.
const SELECTED_SEGMENT: isize = 1;

const TOOLBAR_ID: &str = "NativeThemeOsProbeSpecimens";

/// The toolbar states sheet's specimens this sheet's toolbar holds.
const TOOLBAR_NAMES: [&str; 4] = [
    "toolbar_button",
    "toolbar_toggle_on",
    "toolbar_image",
    "toolbar_image_on",
];

/// The toolbar's image items, after the buttons: identifier and isBordered.
const IMAGE_ITEMS: [(&str, bool); 2] = [("item_plain", false), ("item_bordered", true)];

/// What the pass reads and must keep alive while the sheet is captured.
struct Keep {
    field: Retained<NSTextField>,
    bar: Retained<NSProgressIndicator>,
    _delegate: Retained<ffi::ToolbarDelegate>,
}

/// `[macos.button_pass.specimens]`.
pub(in crate::macos::buttons) fn specimens_table(
    pass: &Pass<'_>,
    version: &NSOperatingSystemVersion,
) -> Table {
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
    sheet_reads(&mut t, &sheet);
    let frame = window.frame().size;
    let mut views = Table::new();
    out::put(&mut views, "bar_50", rect(from_top_left(&keep.bar, frame)));
    let mut items: Vec<Retained<NSView>> = Vec::new();
    if let Some(root) = ffi::superview(&sheet.content) {
        extras::collect_image_item_views(&root, 0, &mut items);
    }
    out::put(
        &mut views,
        "toolbar_image_items",
        out::array(
            items
                .iter()
                .map(|view| rect(from_top_left(view, frame)))
                .collect(),
        ),
    );
    out::put_table(&mut t, "views_from_top_left_xywh", views);
    let mut placed = Table::new();
    let targets = place_targets(pending, &[], &sheet, &mut placed, &|_, _| {});
    out::put_table(&mut t, "targets", placed);

    let focus = |row: &mut Table| {
        out::put(
            row,
            "makeFirstResponder_field",
            out::boolean(window.makeFirstResponder(Some(&keep.field))),
        );
        out::put(row, "firstResponder_class", first_responder(window));
    };
    appearances(pass, &sheet, &targets, &focus, &mut t);
    close(window, other);
    window.setToolbar(None);
    drop(keep);

    out::put_table(&mut t, "colors", colors_table(Some(pass.mtm)));
    let session = Session {
        mtm: pass.mtm,
        app: pass.app,
        out_dir: pass.out_dir,
        os_version: format!(
            "{}.{}.{}",
            version.majorVersion, version.minorVersion, version.patchVersion
        ),
        primary_height: pass.primary_height,
    };
    out::put_table(&mut t, "menu", menus::highlighted_row_table(&session));
    t
}

/// The sheet, its pressed targets and what must stay alive.
fn build(pass: &Pass<'_>) -> Result<(Sheet, Vec<Pending>, Keep), String> {
    let mtm = pass.mtm;
    let size = NSControlSize::Regular;
    let segments = isize::try_from(SEGMENTS.len()).map_err(|e| e.to_string())?;
    let (window, content, backdrop) = sheet_window(mtm, CONTROLS_ORIGIN, CONTENT, false)?;
    let mut cases: Vec<Case> = Vec::new();
    let mut add = |name: &'static str,
                   setup: &'static str,
                   control: &NSControl,
                   button: Option<Retained<NSButton>>| {
        cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup,
            control: control.retain(),
            button,
            clickable: false,
            focus: false,
        });
    };
    let place = |control: &NSControl, x: f64, row: f64| {
        buttons::place(control, &content, x, row, CONTENT.height);
    };
    let [c0, c1, c2, c3, c4] = COLUMN_X;

    // Row 0: the default and a plain push button, the check boxes.
    let button = |button_type: NSButtonType, title: &str, state: isize| {
        let b = NSButton::new(mtm);
        b.setButtonType(button_type);
        b.setTitle(&ns(title));
        b.setState(state);
        control_common(&b, size);
        b
    };
    let push = |default: bool| {
        let b = button(NSButtonType::MomentaryPushIn, TITLE, 0);
        b.setBezelStyle(NSBezelStyle::Push);
        if default {
            b.setKeyEquivalent(&ns("\r"));
        }
        b
    };
    let check = |state: isize| {
        let b = button(NSButtonType::Switch, CHECK_TITLE, 0);
        b.setAllowsMixedState(state == NSControlStateValueMixed);
        b.setState(state);
        b
    };
    let radio = |on: bool| button(NSButtonType::Radio, RADIO_TITLE, state_value(on));
    let disabled = |b: Retained<NSButton>| {
        b.setEnabled(false);
        b
    };
    let titled = [
        (
            "push_default",
            "NSButton, NSBezelStylePush, keyEquivalent \\r",
            push(true),
            c0,
            0.0,
        ),
        ("push", "NSButton, NSBezelStylePush", push(false), c1, 0.0),
        (
            "checkbox_on",
            "NSButton, NSButtonTypeSwitch, state on",
            check(state_value(true)),
            c2,
            0.0,
        ),
        (
            "checkbox_mixed",
            "NSButton, NSButtonTypeSwitch, allowsMixedState, state mixed",
            check(NSControlStateValueMixed),
            c3,
            0.0,
        ),
        (
            "checkbox_off",
            "NSButton, NSButtonTypeSwitch, state off",
            check(state_value(false)),
            c4,
            0.0,
        ),
        // Row 1's first two and row 3's two between the bar and the switch.
        (
            "radio_on",
            "NSButton, NSButtonTypeRadio, state on",
            radio(true),
            c0,
            1.0,
        ),
        (
            "radio_off",
            "NSButton, NSButtonTypeRadio, state off",
            radio(false),
            c1,
            1.0,
        ),
        (
            "checkbox_disabled_on",
            "NSButton, NSButtonTypeSwitch, state on, disabled",
            disabled(check(state_value(true))),
            c1,
            3.0,
        ),
        (
            "radio_disabled_on",
            "NSButton, NSButtonTypeRadio, state on, disabled",
            disabled(radio(true)),
            c2,
            3.0,
        ),
    ];
    for (name, setup, b, x, row) in titled {
        place(&b, x, row);
        add(name, setup, &b, Some(b.clone()));
    }

    // Row 1: the switches and the pop-up button; row 3's switch.
    let switch = |on: bool, enabled: bool| {
        let s = NSSwitch::new(mtm);
        s.setState(state_value(on));
        s.setEnabled(enabled);
        control_common(&s, size);
        s
    };
    let switch_on = switch(true, true);
    for (name, setup, s, x, row) in [
        ("switch_on", "NSSwitch, state on", &switch_on, c2, 1.0),
        (
            "switch_off",
            "NSSwitch, state off",
            &switch(false, true),
            c3,
            1.0,
        ),
        (
            "switch_disabled_on",
            "NSSwitch, state on, disabled",
            &switch(true, false),
            c3,
            3.0,
        ),
    ] {
        place(s, x, row);
        add(name, setup, s, None);
    }
    let popup = NSPopUpButton::new(mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    control_common(&popup, size);
    place(&popup, c4, 1.0);
    add(
        "popup",
        "NSPopUpButton, two items, the first selected",
        &popup,
        Some(Retained::into_super(popup.clone())),
    );

    // Row 2: the slider, the segmented control and the text field; row 3's
    // last: the slider disabled.
    let slider = |enabled: bool, x: f64, row: f64| {
        let s = NSSlider::new(mtm);
        s.setVertical(false);
        s.setMinValue(0.0);
        s.setMaxValue(2.0 * SLIDER_VALUE);
        s.setDoubleValue(SLIDER_VALUE);
        s.setEnabled(enabled);
        control_common(&s, size);
        place(&s, x, row);
        s.setFrameSize(NSSize::new(SLIDER_WIDTH, s.frame().size.height));
        s
    };
    let slider_on = slider(true, c0, 2.0);
    add(
        "slider",
        "NSSlider, 0 to 100 at 50, 160 pt wide",
        &slider_on,
        None,
    );
    add(
        "slider_disabled",
        "NSSlider, 0 to 100 at 50, 160 pt wide, disabled",
        &slider(false, c4, 3.0),
        None,
    );
    let segmented = NSSegmentedControl::new(mtm);
    segmented.setSegmentCount(segments);
    for (i, label) in (0_isize..).zip(SEGMENTS) {
        segmented.setLabel_forSegment(&ns(label), i);
        segmented.setWidth_forSegment(SEGMENT_WIDTH, i);
    }
    segmented.setSelectedSegment(SELECTED_SEGMENT);
    control_common(&segmented, size);
    place(&segmented, c2, 2.0);
    add(
        "segmented",
        "NSSegmentedControl, three segments each 60 pt wide, the middle one selected",
        &segmented,
        None,
    );
    let field = NSTextField::new(mtm);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns(FIELD_TEXT));
    control_common(&field, size);
    place(&field, c4, 2.0);
    field.setFrameSize(NSSize::new(FIELD_WIDTH, field.frame().size.height));
    add(
        "text_field_focused",
        "NSTextField, bezeled, editable, 100 pt wide, the window's first responder, its text selected",
        &field,
        None,
    );

    // Row 3's first: a determinate progress bar at half.
    let bar = NSProgressIndicator::new(mtm);
    bar.setStyle(NSProgressIndicatorStyle::Bar);
    bar.setIndeterminate(false);
    bar.setMinValue(0.0);
    bar.setMaxValue(100.0);
    bar.setDoubleValue(50.0);
    bar.setControlSize(size);
    bar.sizeToFit();
    let bar_height = bar.frame().size.height;
    bar.setFrameSize(NSSize::new(BAR_WIDTH, bar_height));
    bar.setFrameOrigin(NSPoint::new(
        c0,
        (CONTENT.height - BUTTON_MARGIN - 4.0 * ROW_STEP + (ROW_STEP - bar_height) / 2.0).floor(),
    ));
    content.addSubview(&bar);

    // The toolbar: four of the toolbar states sheet's buttons and two image
    // items, a flexible space item between each two.
    let image = buttons::symbol_image()?;
    let mut items: Vec<Retained<NSToolbarItem>> = Vec::new();
    let spaced = |items: &mut Vec<Retained<NSToolbarItem>>, item: Retained<NSToolbarItem>| {
        if !items.is_empty() {
            items.push(NSToolbarItem::initWithItemIdentifier(
                NSToolbarItem::alloc(mtm),
                ffi::toolbar_flexible_space_identifier(),
            ));
        }
        items.push(item);
    };
    for specimen in TOOLBAR_SPECIMENS
        .iter()
        .filter(|specimen| TOOLBAR_NAMES.contains(&specimen.name))
    {
        let b = specimen_button(mtm, specimen, &image);
        spaced(&mut items, toolbar_view_item(mtm, specimen.name, &b));
        add(specimen.name, specimen.setup, &b, Some(b.clone()));
    }
    for (id, bordered) in IMAGE_ITEMS {
        let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), &ns(id));
        item.setImage(Some(&image));
        item.setBordered(bordered);
        item.setAutovalidates(false);
        item.setEnabled(true);
        spaced(&mut items, item);
    }
    let delegate = ffi::ToolbarDelegate::new(mtm, items);
    let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(TOOLBAR_ID));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.setToolbar(Some(&toolbar));

    let press = |name: &'static str, view: &NSView, part: Part, reset: Reset| Pending {
        name,
        view: view.retain(),
        part,
        hover: false,
        press: true,
        escape: false,
        reset,
    };
    let (reset_slider, reset_switch, reset_segmented) =
        (slider_on.clone(), switch_on.clone(), segmented.clone());
    let pending = vec![
        press(
            "slider_knob",
            &slider_on,
            Part::Knob,
            Box::new(move |_| reset_slider.setDoubleValue(SLIDER_VALUE)),
        ),
        press(
            "switch_on",
            &switch_on,
            Part::Bounds,
            Box::new(move |_| reset_switch.setState(state_value(true))),
        ),
        press(
            "segment_selected",
            &segmented,
            Part::MiddleThird,
            Box::new(move |_| reset_segmented.setSelectedSegment(SELECTED_SEGMENT)),
        ),
    ];

    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[CONTENT.width, CONTENT.height]),
    );
    Ok((
        Sheet {
            name: "specimens",
            window,
            content,
            backdrop,
            cases,
            pointer_states: false,
            settled: false,
            notes,
        },
        pending,
        Keep {
            field,
            bar,
            _delegate: delegate,
        },
    ))
}

fn method_text() -> String {
    format!(
        "one titled NSWindow ({} x {} pt content from {}, empty title) holding the button pass's backdrop box and, at the regular control size, sized to fit and centred in rows {ROW_STEP} pt apart from the content's top in columns at x {COLUMN_X:?}: row 0 a default push button (keyEquivalent \\r), a plain one, a check box on, one mixed and one off; row 1 a radio button on and one off, a switch on and one off, a pop-up button ({POPUP_ITEMS:?}, the first selected); row 2 a slider (0 to {} at {SLIDER_VALUE}, {SLIDER_WIDTH} pt wide), in the third column a segmented control ({SEGMENTS:?}, each {SEGMENT_WIDTH} pt wide, segment {SELECTED_SEGMENT} (0-based) selected), in the fifth a bezeled editable text field (\"{FIELD_TEXT}\", {FIELD_WIDTH} pt wide); row 3 a determinate progress bar at 50 of 100 ({BAR_WIDTH} pt wide; views_from_top_left_xywh.bar_50), a check box and a radio button on and disabled, a switch on and disabled, the slider disabled; its NSToolbar, under an opaque title bar, holds the toolbar states sheet's {TOOLBAR_NAMES:?} and two image items without a view of ours (setImage:, setBordered: NO and YES; views_from_top_left_xywh.toolbar_image_items, left to right), a flexible space item between each two; the window made key as a button sheet's; per appearance the text field made first responder (which selects its text) and then the controls sheet's states: normal and highlighted over every backdrop (the cursor parked {}), and the slider's knob (slider_knob), the switch that is on (switch_on) and the selected segment (segment_selected) pressed over every backdrop, each set back after; no target is hovered; colors: every NSColor of the probe's colours section, read in this process; menu: a menu with one row highlighted (its own method)",
        CONTENT.width,
        CONTENT.height,
        point_text(CONTROLS_ORIGIN),
        2.0 * SLIDER_VALUE,
        buttons::park_text(buttons::Parking::Controls),
    )
}

/// The specimens sheet's window, for the test that the park point lies
/// outside its captures' regions.
#[cfg(test)]
pub(in crate::macos::buttons) fn park_case() -> buttons::ParkCase {
    let left = COLUMN_X.iter().copied().fold(CONTENT.width, f64::min);
    buttons::ParkCase {
        parking: buttons::Parking::Controls,
        window: "specimens",
        content: CONTENT,
        crops: vec![(
            "every control",
            buttons::from_origin(NSPoint::new(left, 0.0), CONTENT, buttons::DIFF_MARGIN),
        )],
    }
}
