//! The remaining cases (`--button-pass --remaining <case>`, run F): what the
//! runs before left unread, one case a process, so a case AppKit ends the
//! process in costs no other case its numbers. The sheets (`destructive`,
//! `disabled`, `sizes`, `overlay-handle`, `sidebar-divider`) are
//! [`controls::remaining`], the posted trials (`tooltip`, `cmd-click`,
//! `type-select`, `drag-axes`) [`interaction::trials`], the keys and presses
//! of a list, a tree, a menu, a pop-up button and text fields (`keys-…`)
//! [`interaction::keys`], the recordings (`motion-…`) [`motion::cases`], the
//! tool tip's and the half-hidden row's times (`times-…`)
//! [`interaction::times`], the menus (`menu-…`) [`menus`], the ring after a
//! click (`click-focus`) [`focus_rings`]; this module starts them, reads the
//! switch of the toolbar buttons' shapes (`toolbar-shapes`) and holds the
//! reads they share.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::CStr;

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyClass;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSColor, NSColorSpace, NSTextField, NSTextView, NSView,
};
use objc2_core_foundation::{CFPreferencesCopyAppValue, CFString};
use objc2_foundation::{NSBundle, NSOperatingSystemVersion, NSPoint, NSSize, NSUserDefaults};
use toml::{Table, Value};

use super::{Pass, controls, focus_rings, interaction, motion, px_ratio};
use crate::macos::layer::{Rgba, hex};
use crate::macos::{
    APPEARANCES, accessibility_table, color_value, default_value, font_table, menus, ns,
    pixel_index, rect,
};
use crate::out;

/// How deep `text_reads` walks a window's views.
const TEXT_DEPTH: u32 = 12;

/// `[macos.button_pass.remaining]`: the case `case` names.
pub(super) fn remaining_table(
    pass: &Pass<'_>,
    version: &NSOperatingSystemVersion,
    case: &str,
) -> Table {
    let mut t = match case {
        "tooltip" => interaction::trials::tooltip_table(pass),
        "cmd-click" => interaction::trials::cmd_click_table(pass),
        "type-select" => interaction::trials::type_select_table(pass),
        "drag-axes" => interaction::trials::drag_axes_table(pass),
        "destructive" => controls::remaining::destructive_table(pass, version),
        "disabled" => controls::remaining::disabled_table(pass),
        "sizes" => controls::remaining::sizes_table(pass, version),
        "overlay-handle" => controls::remaining::overlay_handle_table(pass),
        "sidebar-divider" => controls::remaining::sidebar_divider_table(pass),
        "menu-row" => menus::highlighted_row_table(&pass.session(version)),
        "menu-scales" => menus::scales_table(&pass.session(version)),
        "toolbar-shapes" => toolbar_shapes_table(),
        "click-focus" => focus_rings::click_focus_table(pass),
        "times-tooltip" => interaction::times::tooltip_times_table(pass),
        "times-reveal" => interaction::times::reveal_times_table(pass),
        motion if motion.starts_with("motion-") => motion::cases::motion_case_table(pass, motion),
        keys if keys.starts_with("keys-") => interaction::keys::keys_table(pass, keys),
        other => {
            let mut t = Table::new();
            out::put(
                &mut t,
                "error",
                out::unavailable(format!("no remaining case is named {other}")),
            );
            t
        }
    };
    out::put(&mut t, "case", out::text(case));
    t
}

/// The preferences domain of System Settings' Accessibility pane, the switch
/// that shows the toolbar buttons' shapes, and two others of the domain: a
/// read that is refused leaves out all three.
const ACCESSIBILITY_DOMAIN: &str = "com.apple.universalaccess";
const ACCESSIBILITY_KEYS: [&str; 3] = [
    "showToolbarButtonShapes",
    "increaseContrast",
    "reduceTransparency",
];

/// The classes whose own instance methods are searched for one that tells of
/// the shapes.
const SHAPE_CLASSES: [&CStr; 6] = [
    c"NSWorkspace",
    c"NSApplication",
    c"NSAppearance",
    c"NSToolbar",
    c"NSToolbarItem",
    c"NSWindow",
];

/// `[macos.button_pass.remaining]`, case `toolbar-shapes`: whether an
/// application can read "Show toolbar button shapes" from its own process.
fn toolbar_shapes_table() -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "in this process, per key of {ACCESSIBILITY_KEYS:?}: NSUserDefaults initWithSuiteName: {ACCESSIBILITY_DOMAIN:?} objectForKey: (suite) and CFPreferencesCopyAppValue of that domain (cfpreferences), absent where nil; main_bundle: NSBundle mainBundle's identifier; accessibilityDisplay: NSWorkspace's four switches; selectors: per class of {SHAPE_CLASSES:?} its own instance methods (class_copyMethodList) whose name holds \"hape\", or that the class is absent"
        )),
    );
    out::put(
        &mut t,
        "main_bundle",
        NSBundle::mainBundle()
            .bundleIdentifier()
            .map_or_else(|| out::text("nil"), |id| out::text(id.to_string())),
    );
    let suite =
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&ns(ACCESSIBILITY_DOMAIN)));
    let mut read = Table::new();
    let mut copied = Table::new();
    for key in ACCESSIBILITY_KEYS {
        out::put(
            &mut read,
            key,
            match &suite {
                Some(suite) => suite
                    .objectForKey(&ns(key))
                    .map_or_else(|| out::text("absent"), |value| default_value(&value)),
                None => out::unavailable("initWithSuiteName: is nil"),
            },
        );
        let value = CFPreferencesCopyAppValue(
            &CFString::from_static_str(key),
            &CFString::from_static_str(ACCESSIBILITY_DOMAIN),
        );
        out::put(
            &mut copied,
            key,
            value.map_or_else(|| out::text("absent"), |v| out::text(format!("{v:?}"))),
        );
    }
    out::put_table(&mut t, "suite", read);
    out::put_table(&mut t, "cfpreferences", copied);
    out::put_table(&mut t, "accessibilityDisplay", accessibility_table());
    let mut selectors = Table::new();
    for name in SHAPE_CLASSES {
        let found = AnyClass::get(name).map_or_else(
            || out::text("absent"),
            |class| {
                out::array(
                    class
                        .instance_methods()
                        .iter()
                        .map(|m| m.name().name().to_string_lossy())
                        .filter(|m| m.contains("hape"))
                        .map(out::text)
                        .collect(),
                )
            },
        );
        out::put(&mut selectors, &name.to_string_lossy(), found);
    }
    out::put_table(&mut t, "selectors", selectors);
    t
}

/// The appearance of `APPEARANCES`' key `key`, or why there is none.
pub(super) fn appearance(key: &str) -> Result<Retained<NSAppearance>, String> {
    let (_, name) = APPEARANCES
        .iter()
        .find(|(k, _)| *k == key)
        .ok_or_else(|| format!("no appearance has the key {key}"))?;
    NSAppearance::appearanceNamed(&ns(name))
        .ok_or_else(|| format!("appearanceNamed({name}) is nil"))
}

/// The `most` commonest colours of `rgba`, the commonest first:
/// `[#rrggbbaa, pixels]`, the bytes as the capture holds them.
pub(super) fn top_colours(rgba: &Rgba, most: usize) -> Value {
    let mut counts: BTreeMap<[u8; 4], i64> = BTreeMap::new();
    for y in 0..rgba.height {
        for x in 0..rgba.width {
            if let Some(p) = rgba.pixel(x, y) {
                let n = counts.entry(p).or_insert(0);
                *n = n.saturating_add(1);
            }
        }
    }
    let mut rows: Vec<([u8; 4], i64)> = counts.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    out::array(
        rows.into_iter()
            .take(most)
            .map(|(c, n)| out::array(vec![out::text(hex(c)), out::int(n)]))
            .collect(),
    )
}

/// The colours of `rgba`, a capture of a window whose frame is `frame`, at
/// `points` points one apart from `from` (the window frame's points, from
/// its top left), to the right.
pub(super) fn line_colours(rgba: &Rgba, frame: NSSize, from: NSPoint, points: u32) -> Value {
    let ratio = px_ratio(rgba.width, frame.width);
    let pixel = |x: f64, y: f64| -> Option<[u8; 4]> {
        let px = pixel_index(x, ratio, isize::try_from(rgba.width).ok()?)?;
        let py = pixel_index(y, ratio, isize::try_from(rgba.height).ok()?)?;
        rgba.pixel(usize::try_from(px).ok()?, usize::try_from(py).ok()?)
    };
    out::array(
        (0..points)
            .map(|i| {
                pixel(from.x + f64::from(i), from.y).map_or_else(
                    || out::unavailable("the point lies outside the capture"),
                    |c| out::text(hex(c)),
                )
            })
            .collect(),
    )
}

/// `color` in sRGB as it resolves under `view`'s effective appearance.
fn resolved(view: &NSView, color: &NSColor) -> Value {
    let srgb = NSColorSpace::sRGBColorSpace();
    let result = RefCell::new(out::unavailable("the block was not called"));
    {
        let block = RcBlock::new(|| {
            *result.borrow_mut() = color_value(color, &srgb);
        });
        view.effectiveAppearance()
            .performAsCurrentDrawingAppearance(&block);
    }
    result.into_inner()
}

/// `root` and every view below it, `TEXT_DEPTH` deep: depth, class, frame
/// in its superview and isHidden; of a text field or text view also its
/// string, its text colour resolved under its own effective appearance, and
/// its font.
pub(in crate::macos) fn text_reads(root: &NSView) -> Value {
    let mut rows = Vec::new();
    collect_texts(root, 0, &mut rows);
    out::array(rows)
}

fn collect_texts(view: &NSView, depth: u32, rows: &mut Vec<Value>) {
    if depth > TEXT_DEPTH {
        return;
    }
    let mut r = Table::new();
    out::put(&mut r, "depth", out::int(i64::from(depth)));
    out::put(
        &mut r,
        "class",
        out::text(view.class().name().to_string_lossy()),
    );
    out::put(&mut r, "frame_xywh", rect(view.frame()));
    out::put(&mut r, "isHidden", out::boolean(view.isHidden()));
    let text = if let Some(field) = view.downcast_ref::<NSTextField>() {
        Some((field.stringValue(), field.textColor(), field.font()))
    } else {
        view.downcast_ref::<NSTextView>()
            .map(|v| (v.string(), v.textColor(), v.font()))
    };
    if let Some((string, color, font)) = text {
        let start: String = string.to_string().chars().take(48).collect();
        out::put(&mut r, "string_start", out::text(start));
        out::put(
            &mut r,
            "textColor",
            color.map_or_else(|| out::unavailable("nil"), |c| resolved(view, &c)),
        );
        match font {
            Some(font) => out::put_table(&mut r, "font", font_table(&font)),
            None => out::put(&mut r, "font", out::unavailable("nil")),
        }
    }
    rows.push(Value::Table(r));
    for sub in view.subviews().iter() {
        collect_texts(&sub, depth.saturating_add(1), rows);
    }
}
