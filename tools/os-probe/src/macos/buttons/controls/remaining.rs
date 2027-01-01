//! The remaining cases that are sheets (`--button-pass --remaining`, run F):
//! the destructive button hovered and really pressed beside the plain and
//! the default one (`destructive`); what no run drew disabled, beside itself
//! enabled: a text view, a scroller, fields, a combo box, a segmented
//! control (`disabled`); the controls at every control size, a sheet a size
//! (`sizes`); the overlay scroller's handle over every backdrop
//! (`overlay-handle`); and the dividing line of a split view controller's
//! side bar (`sidebar-divider`).

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{MainThreadOnly, Message};
use objc2_app_kit::{
    NSAppearanceCustomization, NSBezelStyle, NSButton, NSButtonType, NSComboBox, NSControl,
    NSControlSize, NSPopUpButton, NSProgressIndicator, NSProgressIndicatorStyle, NSScrollView,
    NSScrollerKnobStyle, NSScrollerPart, NSScrollerStyle, NSSearchField, NSSegmentedControl,
    NSSlider, NSSplitViewController, NSSplitViewItem, NSStepper, NSSwitch, NSTextField, NSTextView,
    NSView, NSViewController,
};
use objc2_foundation::{NSOperatingSystemVersion, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::{
    CHECK_TITLE, COLUMN_X, CONTROLS_ORIGIN, FIELD_TEXT, POPUP_ITEMS, Part, Pending, RADIO_TITLE,
    ROW_STEP, SEGMENT_WIDTH, SEGMENTS, SLIDER_VALUE, SLIDER_WIDTH, TITLE, appearances, close,
    place_targets, scroll_in, scroll_to_middle, scroller_style_name, sheet_reads,
};
use crate::macos::buttons::remaining::{appearance, line_colours, text_reads};
use crate::macos::buttons::{
    self, BUTTON_SIZES, Backdrop, Case, Parking, Pass, Sheet, from_top_left, sheet_window, timeline,
};
use crate::macos::layer::Rgba;
use crate::macos::{
    APPEARANCES, SETTLE_STEPS, control_common, ffi, ns, point_text, pump, rect, rect_text, shots,
    state_value,
};
use crate::out;

/// The width the fields, combo boxes and progress bars are given: what
/// `sizeToFit` leaves narrow or sizes by its text.
const WIDE: f64 = 130.0;

/// A sheet with what its captures need: the targets to hover and press, and
/// the views that are no case (read by name).
struct Stage {
    sheet: Sheet,
    pending: Vec<Pending>,
    views: Vec<(&'static str, Retained<NSView>)>,
}

/// An empty sheet `name` whose content is `content` in size.
fn stage(pass: &Pass<'_>, name: &'static str, size: NSSize) -> Result<Stage, String> {
    let (window, content, backdrop) = sheet_window(pass.mtm, CONTROLS_ORIGIN, size, false)?;
    let mut notes = Table::new();
    out::put(
        &mut notes,
        "content_size_wh",
        out::floats(&[size.width, size.height]),
    );
    Ok(Stage {
        sheet: Sheet {
            name,
            window,
            content,
            backdrop,
            cases: Vec::new(),
            pointer_states: false,
            settled: false,
            notes,
        },
        pending: Vec::new(),
        views: Vec::new(),
    })
}

impl Stage {
    /// Place `control`, given the control size `size` and its system font,
    /// sized to fit in column `x` and row `row`, `wide` pt wide where it is
    /// given, as the case `name`.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        name: &'static str,
        setup: &'static str,
        control: &NSControl,
        button: Option<Retained<NSButton>>,
        size: NSControlSize,
        (x, row): (f64, f64),
        wide: Option<f64>,
    ) {
        control_common(control, size);
        let height = self.sheet.content.bounds().size.height;
        buttons::place(control, &self.sheet.content, x, row, height);
        if let Some(width) = wide {
            control.setFrameSize(NSSize::new(width, control.frame().size.height));
        }
        self.sheet.cases.push(Case {
            name: name.to_owned(),
            size,
            kind: name,
            setup,
            control: control.retain(),
            button,
            clickable: false,
            focus: false,
        });
    }

    /// Add `view` at its own frame, its frame read as `name`.
    fn add_view(&mut self, name: &'static str, view: &NSView) {
        self.sheet.content.addSubview(view);
        self.views.push((name, view.retain()));
    }

    /// The sheet shown, read and captured per appearance; `reads` is called
    /// once each appearance is set.
    fn run(&mut self, pass: &Pass<'_>, reads: &dyn Fn(&Sheet, &mut Table), t: &mut Table) {
        let pending = std::mem::take(&mut self.pending);
        let sheet = &self.sheet;
        let window = &sheet.window;
        let other = pass.present(window, t);
        pass.settle(window, SETTLE_STEPS);
        sheet_reads(t, sheet);
        let frame = window.frame().size;
        let mut frames = Table::new();
        for (name, view) in &self.views {
            out::put(&mut frames, name, rect(from_top_left(view, frame)));
        }
        out::put_table(t, "views_from_top_left_xywh", frames);
        let mut placed = Table::new();
        let targets = place_targets(pending, &[], sheet, &mut placed, &|_, _| {});
        out::put_table(t, "targets", placed);
        let read = |row: &mut Table| reads(sheet, row);
        appearances(pass, sheet, &targets, &read, t);
        close(window, other);
    }
}

/// A push button titled `TITLE`, destructive, disabled and the default one
/// (`keyEquivalent` Return) as asked.
fn push(pass: &Pass<'_>, destructive: bool, default: bool, enabled: bool) -> Retained<NSButton> {
    let b = NSButton::new(pass.mtm);
    b.setButtonType(NSButtonType::MomentaryPushIn);
    b.setBezelStyle(NSBezelStyle::Push);
    b.setTitle(&ns(TITLE));
    b.setHasDestructiveAction(destructive);
    if default {
        b.setKeyEquivalent(&ns("\r"));
    }
    b.setEnabled(enabled);
    b
}

/// A button of `kind`, titled `title`, its state on where `on`.
fn toggle(pass: &Pass<'_>, kind: NSButtonType, title: &str, on: bool) -> Retained<NSButton> {
    let b = NSButton::new(pass.mtm);
    b.setButtonType(kind);
    b.setTitle(&ns(title));
    b.setState(state_value(on));
    b
}

/// A segmented control of `SEGMENTS`, the first selected.
fn segmented(pass: &Pass<'_>) -> Result<Retained<NSSegmentedControl>, String> {
    let s = NSSegmentedControl::new(pass.mtm);
    s.setSegmentCount(isize::try_from(SEGMENTS.len()).map_err(|e| e.to_string())?);
    for (i, label) in (0_isize..).zip(SEGMENTS) {
        s.setLabel_forSegment(&ns(label), i);
        s.setWidth_forSegment(SEGMENT_WIDTH, i);
    }
    s.setSelectedSegment(0);
    Ok(s)
}

/// A combo box without items, `POPUP_ITEMS`' first its text.
fn combo(pass: &Pass<'_>) -> Retained<NSComboBox> {
    let c = NSComboBox::new(pass.mtm);
    if let Some(first) = POPUP_ITEMS.first() {
        c.setStringValue(&ns(first));
    }
    c
}

/// A bezeled editable text field holding `text`.
fn field(pass: &Pass<'_>, text: &str) -> Retained<NSTextField> {
    let f = NSTextField::new(pass.mtm);
    f.setBezeled(true);
    f.setEditable(true);
    f.setStringValue(&ns(text));
    f
}

fn no_reads(_: &Sheet, _: &mut Table) {}

// ── The destructive button ──────────────────────────────────────────────────

const DESTRUCTIVE_CONTENT: NSSize = NSSize::new(900.0, 220.0);

/// `[macos.button_pass.remaining]`, case `destructive`.
pub(in crate::macos::buttons) fn destructive_table(
    pass: &Pass<'_>,
    version: &NSOperatingSystemVersion,
) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt content from {}) of push buttons (\"{TITLE}\", regular) over the button pass's backdrop box: row 0 destructive (setHasDestructiveAction: YES), push (plain), push_default (keyEquivalent \\r), destructive_default (both), destructive_disabled; row 1 push_disabled and, on macOS 26 and later, glass and glass_destructive (NSBezelStyleGlass); per appearance the controls sheet's states: normal and highlighted (highlight: YES on every button) over every backdrop, and every enabled button hovered (hovered-<name>) and really pressed (clicked-<name>: a mouse-down posted over it and the window captured during the press) over every backdrop, each state's layer solved from the black and the white capture (<state>.layer, -layer.png)",
            DESTRUCTIVE_CONTENT.width,
            DESTRUCTIVE_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
        )),
    );
    let mut stage = match stage(pass, "destructive", DESTRUCTIVE_CONTENT) {
        Ok(stage) => stage,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let mut buttons = vec![
        (
            "destructive",
            "NSBezelStylePush, hasDestructiveAction",
            push(pass, true, false, true),
            (c0, 0.0),
        ),
        (
            "push",
            "NSBezelStylePush",
            push(pass, false, false, true),
            (c1, 0.0),
        ),
        (
            "push_default",
            "NSBezelStylePush, keyEquivalent \\r",
            push(pass, false, true, true),
            (c2, 0.0),
        ),
        (
            "destructive_default",
            "NSBezelStylePush, hasDestructiveAction, keyEquivalent \\r",
            push(pass, true, true, true),
            (c3, 0.0),
        ),
        (
            "destructive_disabled",
            "NSBezelStylePush, hasDestructiveAction, disabled",
            push(pass, true, false, false),
            (c4, 0.0),
        ),
        (
            "push_disabled",
            "NSBezelStylePush, disabled",
            push(pass, false, false, false),
            (c0, 1.0),
        ),
    ];
    if version.majorVersion >= 26 {
        for (name, setup, destructive, x) in [
            ("glass", "NSBezelStyleGlass", false, c1),
            (
                "glass_destructive",
                "NSBezelStyleGlass, hasDestructiveAction",
                true,
                c2,
            ),
        ] {
            let b = push(pass, destructive, false, true);
            b.setBezelStyle(NSBezelStyle::Glass);
            buttons.push((name, setup, b, (x, 1.0)));
        }
    } else {
        out::put(&mut t, "glass", out::unavailable("needs macOS 26"));
    }
    for (name, setup, b, at) in buttons {
        stage.add(
            name,
            setup,
            &b,
            Some(b.clone()),
            NSControlSize::Regular,
            at,
            None,
        );
        if b.isEnabled() {
            stage.pending.push(Pending {
                name,
                view: Retained::into_super(Retained::into_super(b)),
                part: Part::Bounds,
                hover: true,
                press: true,
                escape: false,
                reset: Box::new(|_| {}),
            });
        }
    }
    stage.run(pass, &no_reads, &mut t);
    t
}

// ── Disabled ────────────────────────────────────────────────────────────────

const DISABLED_CONTENT: NSSize = NSSize::new(900.0, 600.0);
const LIST_SIZE: NSSize = NSSize::new(200.0, 110.0);
const SCROLL_SIZE: NSSize = NSSize::new(90.0, 110.0);

/// The frames' rows from the content view's bottom.
const LOW_Y: f64 = 20.0;
const HIGH_Y: f64 = 150.0;

/// `[macos.button_pass.remaining]`, case `disabled`.
pub(in crate::macos::buttons) fn disabled_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt content from {}) of controls and, beside each, the same one disabled (setEnabled: NO), regular, over the button pass's backdrop box: in rows from the top a segmented control (the first segment selected), a disabled pop-up button; a combo box, a search field; text fields (\"{FIELD_TEXT}\"; field_empty_disabled holds no text and the placeholder \"{FIELD_TEXT}\") and a stepper; a switch off and one on; lower, in views_from_top_left_xywh, a scrollable NSTextView (text_view) and one neither editable nor selectable (text_view_disabled: an NSTextView has no enabled state), and two legacy scrollers scrolled to the middle (scroller, scroller_disabled, whose vertical NSScroller is setEnabled: NO after every layout); per appearance the controls sheet's states normal and highlighted over every backdrop; scrollers: isEnabled read back and the knob's rect; scrollers_after: isEnabled once the last capture is done, an error where it changed; text: every view under each text view with its text's colour. The disabled list stands in the cmd-click case, whose table is there anyway. An NSProgressIndicator and an NSTabView have no enabled state",
            DISABLED_CONTENT.width,
            DISABLED_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
        )),
    );
    let built = build_disabled(pass);
    let (mut stage, scrollers) = match built {
        Ok(built) => built,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let texts: Vec<(&'static str, Retained<NSView>)> = stage.views.clone();
    let reads = |sheet: &Sheet, row: &mut Table| {
        let frame = sheet.window.frame().size;
        let mut s = Table::new();
        for (name, scroll, enabled) in &scrollers {
            scroll.tile();
            scroll_to_middle(scroll);
            let mut r = Table::new();
            match scroll.verticalScroller() {
                Some(scroller) => {
                    scroller.setEnabled(*enabled);
                    out::put(&mut r, "isEnabled", out::boolean(scroller.isEnabled()));
                    out::put(
                        &mut r,
                        "knob_from_top_left_xywh",
                        rect(part_from_top_left(
                            &scroller,
                            scroller.rectForPart(NSScrollerPart::Knob),
                            frame,
                        )),
                    );
                }
                None => out::put(&mut r, "error", out::unavailable("no vertical scroller")),
            }
            out::put_table(&mut s, name, r);
        }
        out::put_table(row, "scrollers", s);
        let mut read = Table::new();
        for (name, view) in &texts {
            out::put(&mut read, name, text_reads(view));
        }
        out::put_table(row, "text", read);
    };
    stage.run(pass, &reads, &mut t);
    // A layout during the captures could have enabled a scroller again.
    let mut after = Table::new();
    for (name, scroll, enabled) in &scrollers {
        let mut r = Table::new();
        match scroll.verticalScroller().map(|s| s.isEnabled()) {
            Some(read) => {
                out::put(&mut r, "isEnabled", out::boolean(read));
                if read != *enabled {
                    out::put(
                        &mut r,
                        "error",
                        out::unavailable("isEnabled changed during the captures"),
                    );
                }
            }
            None => out::put(&mut r, "error", out::unavailable("no vertical scroller")),
        }
        out::put_table(&mut after, name, r);
    }
    out::put_table(&mut t, "scrollers_after", after);
    t
}

/// `part` of `view`, in the view's own coordinates, in the window frame's
/// points from its top left.
fn part_from_top_left(view: &NSView, part: NSRect, frame: NSSize) -> NSRect {
    let r = view.convertRect_toView(part, None);
    NSRect::new(
        NSPoint::new(r.origin.x, frame.height - r.origin.y - r.size.height),
        r.size,
    )
}

/// The disabled sheet and its scroll views, each with whether its scroller
/// stays enabled.
type DisabledParts = (Stage, Vec<(&'static str, Retained<NSScrollView>, bool)>);

fn build_disabled(pass: &Pass<'_>) -> Result<DisabledParts, String> {
    let mtm = pass.mtm;
    let regular = NSControlSize::Regular;
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let mut s = stage(pass, "disabled", DISABLED_CONTENT)?;

    for (name, setup, enabled, x) in [
        ("segmented", "NSSegmentedControl", true, c0),
        (
            "segmented_disabled",
            "NSSegmentedControl, disabled",
            false,
            c2,
        ),
    ] {
        let control = segmented(pass)?;
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 0.0), None);
    }
    let popup = NSPopUpButton::new(mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    popup.setEnabled(false);
    s.add(
        "popup_disabled",
        "NSPopUpButton, disabled",
        &popup,
        Some(Retained::into_super(popup.clone())),
        regular,
        (c4, 0.0),
        None,
    );

    for (name, setup, enabled, x) in [
        ("combo", "NSComboBox", true, c0),
        ("combo_disabled", "NSComboBox, disabled", false, c1),
    ] {
        let control = combo(pass);
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 1.0), Some(WIDE));
    }
    for (name, setup, enabled, x) in [
        ("search", "NSSearchField", true, c2),
        ("search_disabled", "NSSearchField, disabled", false, c3),
    ] {
        let control = NSSearchField::new(mtm);
        control.setStringValue(&ns(FIELD_TEXT));
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 1.0), Some(WIDE));
    }

    for (name, setup, text, enabled, x) in [
        (
            "field",
            "NSTextField, bezeled, editable",
            FIELD_TEXT,
            true,
            c0,
        ),
        (
            "field_disabled",
            "NSTextField, bezeled, editable, disabled",
            FIELD_TEXT,
            false,
            c1,
        ),
        (
            "field_empty_disabled",
            "NSTextField, bezeled, editable, no text, a placeholder, disabled",
            "",
            false,
            c2,
        ),
    ] {
        let control = field(pass, text);
        control.setPlaceholderString(Some(&ns(FIELD_TEXT)));
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 2.0), Some(WIDE));
    }
    for (name, setup, enabled, x) in [
        ("stepper", "NSStepper", true, c3),
        ("stepper_disabled", "NSStepper, disabled", false, c4),
    ] {
        let control = NSStepper::new(mtm);
        control.setMaxValue(10.0);
        control.setDoubleValue(5.0);
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 2.0), None);
    }
    for (name, setup, on, enabled, x) in [
        ("switch_off", "NSSwitch, off", false, true, c0),
        (
            "switch_off_disabled",
            "NSSwitch, off, disabled",
            false,
            false,
            c1,
        ),
        ("switch_on", "NSSwitch, on", true, true, c2),
        (
            "switch_on_disabled",
            "NSSwitch, on, disabled",
            true,
            false,
            c3,
        ),
    ] {
        let control = NSSwitch::new(mtm);
        control.setState(state_value(on));
        control.setEnabled(enabled);
        s.add(name, setup, &control, None, regular, (x, 3.0), None);
    }

    for (name, x, enabled) in [
        ("text_view", 460.0, true),
        ("text_view_disabled", 680.0, false),
    ] {
        let scroll = NSTextView::scrollableTextView(mtm);
        scroll.setFrame(NSRect::new(NSPoint::new(x, LOW_Y), LIST_SIZE));
        let view = scroll
            .documentView()
            .and_then(|v| v.downcast::<NSTextView>().ok())
            .ok_or_else(|| {
                "the scrollable text view's document view is no NSTextView".to_owned()
            })?;
        view.setString(&ns(FIELD_TEXT));
        view.setEditable(enabled);
        view.setSelectable(enabled);
        s.add_view(name, &scroll);
    }
    let mut scrollers = Vec::new();
    for (name, x, enabled) in [
        ("scroller", 680.0, true),
        ("scroller_disabled", 790.0, false),
    ] {
        let scroll = scroll_in(
            mtm,
            NSRect::new(NSPoint::new(x, HIGH_Y), SCROLL_SIZE),
            NSScrollerStyle::Legacy,
        );
        s.add_view(name, &scroll);
        scrollers.push((name, scroll, enabled));
    }
    Ok((s, scrollers))
}

// ── Every control size ──────────────────────────────────────────────────────

const SIZES_CONTENT: NSSize = NSSize::new(900.0, 290.0);

/// The sheets' names, in `BUTTON_SIZES`' order.
const SIZE_SHEETS: [&str; 5] = [
    "sizes_mini",
    "sizes_small",
    "sizes_regular",
    "sizes_large",
    "sizes_extraLarge",
];

/// `[macos.button_pass.remaining]`, case `sizes`.
pub(in crate::macos::buttons) fn sizes_table(
    pass: &Pass<'_>,
    version: &NSOperatingSystemVersion,
) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "per control size (mini, small, regular, large; extraLarge on macOS 26) a titled window ({} x {} pt content from {}) over the button pass's backdrop box, each control given setControlSize: and the system font of systemFontSizeForControlSize: and sized to fit: row 0 a push button, a check box on, a radio button on, a switch off and one on; row 1 a pop-up button, a combo box ({WIDE} pt wide), a search field ({WIDE} pt), a text field ({WIDE} pt), a stepper; row 2 a segmented control (each segment {SEGMENT_WIDTH} pt), a slider ({SLIDER_WIDTH} pt) and a check box off; row 3 a determinate progress bar at 50 of 100 ({WIDE} pt; views_from_top_left_xywh.bar_50); per control (controls.<name>) its frame, alignment rect, font and a button's cell rects, which give the paddings; per appearance the controls sheet's states normal and highlighted over every backdrop, each control's layer measured",
            SIZES_CONTENT.width,
            SIZES_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
        )),
    );
    for ((size_name, size, needs), sheet_name) in BUTTON_SIZES.into_iter().zip(SIZE_SHEETS) {
        if version.majorVersion < needs {
            out::put(
                &mut t,
                size_name,
                out::unavailable(format!("{size_name} needs macOS {needs}")),
            );
            continue;
        }
        let mut per = Table::new();
        match build_size(pass, sheet_name, size) {
            Ok(mut stage) => stage.run(pass, &no_reads, &mut per),
            Err(reason) => out::put(&mut per, "error", out::unavailable(reason)),
        }
        out::put_table(&mut t, size_name, per);
    }
    t
}

fn build_size(pass: &Pass<'_>, name: &'static str, size: NSControlSize) -> Result<Stage, String> {
    let mtm = pass.mtm;
    let [c0, c1, c2, c3, c4] = COLUMN_X;
    let mut s = stage(pass, name, SIZES_CONTENT)?;
    for (name, setup, b, x, row) in [
        (
            "push",
            "NSButton, NSBezelStylePush",
            push(pass, false, false, true),
            c0,
            0.0,
        ),
        (
            "checkbox_on",
            "NSButton, NSButtonTypeSwitch, state on",
            toggle(pass, NSButtonType::Switch, CHECK_TITLE, true),
            c1,
            0.0,
        ),
        (
            "radio_on",
            "NSButton, NSButtonTypeRadio, state on",
            toggle(pass, NSButtonType::Radio, RADIO_TITLE, true),
            c2,
            0.0,
        ),
        (
            "checkbox_off",
            "NSButton, NSButtonTypeSwitch, state off",
            toggle(pass, NSButtonType::Switch, CHECK_TITLE, false),
            c4,
            2.0,
        ),
    ] {
        s.add(name, setup, &b, Some(b.clone()), size, (x, row), None);
    }
    for (name, setup, on, x) in [
        ("switch_off", "NSSwitch, state off", false, c3),
        ("switch_on", "NSSwitch, state on", true, c4),
    ] {
        let control = NSSwitch::new(mtm);
        control.setState(state_value(on));
        s.add(name, setup, &control, None, size, (x, 0.0), None);
    }
    let popup = NSPopUpButton::new(mtm);
    for item in POPUP_ITEMS {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    s.add(
        "popup",
        "NSPopUpButton",
        &popup,
        Some(Retained::into_super(popup.clone())),
        size,
        (c0, 1.0),
        None,
    );
    s.add(
        "combo",
        "NSComboBox",
        &combo(pass),
        None,
        size,
        (c1, 1.0),
        Some(WIDE),
    );
    let search = NSSearchField::new(mtm);
    search.setStringValue(&ns(FIELD_TEXT));
    s.add(
        "search",
        "NSSearchField",
        &search,
        None,
        size,
        (c2, 1.0),
        Some(WIDE),
    );
    s.add(
        "field",
        "NSTextField, bezeled, editable",
        &field(pass, FIELD_TEXT),
        None,
        size,
        (c3, 1.0),
        Some(WIDE),
    );
    let stepper = NSStepper::new(mtm);
    s.add(
        "stepper",
        "NSStepper",
        &stepper,
        None,
        size,
        (c4, 1.0),
        None,
    );
    let segments = segmented(pass)?;
    s.add(
        "segmented",
        "NSSegmentedControl, three segments, the first selected",
        &segments,
        None,
        size,
        (c0, 2.0),
        None,
    );
    let slider = NSSlider::new(mtm);
    slider.setVertical(false);
    slider.setMaxValue(2.0 * SLIDER_VALUE);
    slider.setDoubleValue(SLIDER_VALUE);
    s.add(
        "slider",
        "NSSlider, horizontal, in its middle",
        &slider,
        None,
        size,
        (c2, 2.0),
        Some(SLIDER_WIDTH),
    );
    let bar = NSProgressIndicator::new(mtm);
    bar.setStyle(NSProgressIndicatorStyle::Bar);
    bar.setIndeterminate(false);
    bar.setMinValue(0.0);
    bar.setMaxValue(100.0);
    bar.setDoubleValue(50.0);
    bar.setControlSize(size);
    bar.sizeToFit();
    let height = bar.frame().size.height;
    bar.setFrame(NSRect::new(
        NSPoint::new(
            c0,
            (SIZES_CONTENT.height - buttons::BUTTON_MARGIN - 4.0 * ROW_STEP
                + (ROW_STEP - height) / 2.0)
                .floor(),
        ),
        NSSize::new(WIDE, height),
    ));
    s.add_view("bar_50", &bar);
    Ok(s)
}

// ── The overlay scroller's handle ───────────────────────────────────────────

const HANDLE_CONTENT: NSSize = NSSize::new(600.0, 220.0);
const HANDLE_SIZE: NSSize = NSSize::new(150.0, 180.0);

/// The scroll views: name, knob style and x.
const HANDLES: [(&str, NSScrollerKnobStyle, f64); 3] = [
    ("default", NSScrollerKnobStyle::Default, 30.0),
    ("dark", NSScrollerKnobStyle::Dark, 210.0),
    ("light", NSScrollerKnobStyle::Light, 390.0),
];

/// How long after `flashScrollers` the window is captured: after the handle
/// has faded in, before it fades out.
const HANDLE_SHOWN: Duration = Duration::from_millis(250);

/// The points read across the scroller at the middle of its handle.
const HANDLE_ACROSS: u32 = 20;

/// `[macos.button_pass.remaining]`, case `overlay-handle`.
pub(in crate::macos::buttons) fn overlay_handle_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt content from {}) over the button pass's backdrop box with three overlay scroll views ({} x {} pt, no background, scrolled to the middle) whose scrollerKnobStyle is default, dark and light; per appearance and backdrop (window: the window's own background) the cursor parked, flashScrollers on each, the run loop pumped {} ms and the window's frame on the screen captured at one pixel a point with CGWindowListCreateImage (<appearance>/overlay-handle/rest-<backdrop>.png), captured_after_flash_ms after the last flash: in row MAC-CTL-10.2 a handle began to fade about 0.6 s after a wheel event, and how long a flash holds is not measured; per scroll view the knob's rect from the window frame's top left and across: the colours of {HANDLE_ACROSS} points, 1 pt apart, across the scroller at the knob's middle, from 2 pt left of the scroller. The handle at rest, drawn over black, over white and over grey, gives its colour and alpha",
            HANDLE_CONTENT.width,
            HANDLE_CONTENT.height,
            point_text(CONTROLS_ORIGIN),
            HANDLE_SIZE.width,
            HANDLE_SIZE.height,
            HANDLE_SHOWN.as_millis(),
        )),
    );
    let mut stage = match stage(pass, "overlay-handle", HANDLE_CONTENT) {
        Ok(stage) => stage,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let scrolls = HANDLES.map(|(name, knob, x)| {
        let scroll = scroll_in(
            pass.mtm,
            NSRect::new(NSPoint::new(x, 20.0), HANDLE_SIZE),
            NSScrollerStyle::Overlay,
        );
        scroll.setScrollerKnobStyle(knob);
        stage.add_view(name, &scroll);
        (name, scroll)
    });
    let sheet = &stage.sheet;
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    let frame = window.frame().size;
    for (key, _) in APPEARANCES {
        let look = match appearance(key) {
            Ok(look) => look,
            Err(reason) => {
                out::put(&mut t, key, out::unavailable(reason));
                continue;
            }
        };
        window.setAppearance(Some(&look));
        pass.settle(window, SETTLE_STEPS);
        let mut per = Table::new();
        let (dir, rel) = sheet.folder(pass.out_dir, key);
        if let Err(reason) = shots::ensure_dir(&dir) {
            out::put(&mut t, key, out::unavailable(reason));
            continue;
        }
        out::put_table(&mut per, "cursor", pass.park(window, Parking::Controls));
        for backdrop in Backdrop::ALL {
            let mut row = Table::new();
            sheet.show(backdrop);
            pass.settle(window, SETTLE_STEPS);
            // The screen is captured, not the window alone: nothing may lie
            // over the handles.
            let points: Vec<NSPoint> = scrolls
                .iter()
                .map(|(_, scroll)| timeline::quartz_centre(pass, scroll))
                .collect();
            if let Some(reason) = pass.posts_error(window, &points, false) {
                out::put(&mut row, "error", out::unavailable(reason));
                out::put_table(&mut per, backdrop.key(), row);
                continue;
            }
            for (_, scroll) in &scrolls {
                // A system set to always show scroll bars gives new scroll
                // views the legacy style back.
                scroll.setScrollerStyle(NSScrollerStyle::Overlay);
                scroll.tile();
                scroll_to_middle(scroll);
                scroll.flashScrollers();
            }
            let flashed = Instant::now();
            while flashed.elapsed() < HANDLE_SHOWN {
                let _ = pump(pass.app, 1, || false);
            }
            let before = (window.isKeyWindow(), pass.app.isActive());
            let taken = shots::screen_rep(shots::quartz_rect(pass.primary_height, window.frame()));
            let after_ms = flashed.elapsed().as_secs_f64() * 1000.0;
            let after = (window.isKeyWindow(), pass.app.isActive());
            pass.record_key(&mut row, before, after);
            out::put(&mut row, "captured_after_flash_ms", out::float(after_ms));
            let decoded = taken.and_then(|rep| {
                let file = format!("rest{}.png", backdrop.suffix());
                out::put(&mut row, "file", shots::write_rep(&rep, &dir, &rel, &file));
                Rgba::from_rep(&rep)
            });
            let rgba = match decoded {
                Ok(rgba) => {
                    out::put(
                        &mut row,
                        "pixels_wh",
                        out::array(vec![buttons::raw(rgba.width), buttons::raw(rgba.height)]),
                    );
                    Some(rgba)
                }
                Err(reason) => {
                    out::put(&mut row, "error", out::unavailable(reason));
                    None
                }
            };
            for (name, scroll) in &scrolls {
                let mut h = Table::new();
                out::put(
                    &mut h,
                    "scrollerStyle",
                    out::text(scroller_style_name(scroll.scrollerStyle())),
                );
                match scroll.verticalScroller() {
                    Some(scroller) => {
                        let strip = from_top_left(&scroller, frame);
                        let knob = part_from_top_left(
                            &scroller,
                            scroller.rectForPart(NSScrollerPart::Knob),
                            frame,
                        );
                        out::put(&mut h, "scroller_xywh", rect(strip));
                        out::put(&mut h, "knob_xywh", rect(knob));
                        out::put(
                            &mut h,
                            "scroller_alphaValue",
                            out::float(scroller.alphaValue()),
                        );
                        if let Some(rgba) = &rgba {
                            out::put(
                                &mut h,
                                "across",
                                line_colours(
                                    rgba,
                                    frame,
                                    NSPoint::new(
                                        strip.origin.x - 2.0,
                                        knob.origin.y + knob.size.height / 2.0,
                                    ),
                                    HANDLE_ACROSS,
                                ),
                            );
                        }
                    }
                    None => out::put(&mut h, "error", out::unavailable("no vertical scroller")),
                }
                out::put_table(&mut row, name, h);
            }
            out::put_table(&mut per, backdrop.key(), row);
        }
        sheet.show(Backdrop::Window);
        out::put_table(&mut t, key, per);
    }
    window.setAppearance(None);
    close(window, other);
    t
}

// ── A side bar's dividing line ──────────────────────────────────────────────

const SPLIT_SIZE: NSSize = NSSize::new(600.0, 300.0);

/// The width the side bar is set to.
const SIDE_WIDTH: f64 = 200.0;

/// The points read across the side bar's far edge, half on each side, and
/// how far down the window's frame (0 to 1) each row of them lies.
const DIVIDER_ACROSS: u32 = 32;
const DIVIDER_ROWS: [f64; 3] = [0.3, 0.5, 0.8];

/// `[macos.button_pass.remaining]`, case `sidebar-divider`.
pub(in crate::macos::buttons) fn sidebar_divider_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window whose content view controller is an NSSplitViewController of a side bar item (sidebarWithViewController:) and a plain one (splitViewItemWithViewController:), each with an empty view, its content {} at {}, the divider set at {SIDE_WIDTH} pt; per appearance the window captured (<appearance>/sidebar-divider.png); dividerThickness, dividerStyle, both items' views from the window frame's top left, every view under the frame view (views) and across: per height ({DIVIDER_ROWS:?} of the frame) the colours of {DIVIDER_ACROSS} points, 1 pt apart, half of them left of the side bar's right edge",
            rect_text(NSRect::new(NSPoint::new(0.0, 0.0), SPLIT_SIZE)),
            point_text(CONTROLS_ORIGIN),
        )),
    );
    let mtm = pass.mtm;
    let window = match ffi::titled_window(mtm, NSRect::new(CONTROLS_ORIGIN, SPLIT_SIZE)) {
        Ok(window) => window,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    window.setTitle(&ns(""));
    let pane = || {
        let controller = NSViewController::new(mtm);
        controller.setView(&NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), SPLIT_SIZE),
        ));
        controller
    };
    let (side, main) = (pane(), pane());
    let split = NSSplitViewController::new(mtm);
    split.addSplitViewItem(&NSSplitViewItem::sidebarWithViewController(&side));
    split.addSplitViewItem(&NSSplitViewItem::splitViewItemWithViewController(&main));
    window.setContentViewController(Some(&split));
    window.setContentSize(SPLIT_SIZE);
    window.setFrameOrigin(CONTROLS_ORIGIN);
    let other = pass.present(&window, &mut t);
    let split_view = split.splitView();
    split_view.setPosition_ofDividerAtIndex(SIDE_WIDTH, 0);
    pass.settle(&window, SETTLE_STEPS);
    let frame = window.frame().size;
    let edge = from_top_left(&side.view(), frame);
    out::put(&mut t, "window_frame_xywh", rect(window.frame()));
    out::put(
        &mut t,
        "dividerThickness",
        out::float(split_view.dividerThickness()),
    );
    out::put(
        &mut t,
        "dividerStyle_raw",
        buttons::raw(split_view.dividerStyle().0),
    );
    out::put(&mut t, "sidebar_view_xywh", rect(edge));
    out::put(
        &mut t,
        "main_view_xywh",
        rect(from_top_left(&main.view(), frame)),
    );
    if let Some(root) = window.contentView().and_then(|c| ffi::superview(&c)) {
        out::put(&mut t, "views", text_reads(&root));
    }
    let left = edge.origin.x + edge.size.width - f64::from(DIVIDER_ACROSS) / 2.0;
    out::put(&mut t, "across_from_x", out::float(left));
    for (key, _) in APPEARANCES {
        let look = match appearance(key) {
            Ok(look) => look,
            Err(reason) => {
                out::put(&mut t, key, out::unavailable(reason));
                continue;
            }
        };
        window.setAppearance(Some(&look));
        pass.settle(&window, SETTLE_STEPS);
        let mut per = Table::new();
        let dir = pass.out_dir.join(key);
        if let Err(reason) = shots::ensure_dir(&dir) {
            out::put(&mut t, key, out::unavailable(reason));
            continue;
        }
        if let Some(rgba) = pass.shot(&window, &mut per, &dir, key, "sidebar-divider.png") {
            let rows: Vec<Value> = DIVIDER_ROWS
                .iter()
                .map(|part| {
                    line_colours(
                        &rgba,
                        frame,
                        NSPoint::new(left, frame.height * part),
                        DIVIDER_ACROSS,
                    )
                })
                .collect();
            out::put(&mut per, "across", out::array(rows));
        }
        out::put_table(&mut t, key, per);
    }
    window.setAppearance(None);
    close(&window, other);
    t
}

/// The sheets' windows, for the test that the park point lies outside their
/// captures' regions.
#[cfg(test)]
pub(in crate::macos::buttons) fn park_cases() -> Vec<buttons::ParkCase> {
    let left = COLUMN_X
        .iter()
        .copied()
        .fold(DISABLED_CONTENT.width, f64::min);
    [
        ("destructive", DESTRUCTIVE_CONTENT, left),
        ("disabled", DISABLED_CONTENT, left),
        ("sizes", SIZES_CONTENT, left),
        ("overlay-handle", HANDLE_CONTENT, 30.0),
    ]
    .into_iter()
    .map(|(window, content, x)| buttons::ParkCase {
        parking: Parking::Controls,
        window,
        content,
        crops: vec![(
            "every control",
            buttons::from_origin(NSPoint::new(x, 0.0), content, buttons::DIFF_MARGIN),
        )],
    })
    .collect()
}
