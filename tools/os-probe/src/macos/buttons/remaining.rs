//! The remaining cases (`--button-pass --remaining <case>`, run F): what the
//! runs before left unread, one case a process, so a case AppKit ends the
//! process in costs no other case its numbers. The sheets (`destructive`,
//! `disabled`, `sizes`, `overlay-handle`, `sidebar-divider`) are
//! [`controls::remaining`], the posted trials (`tooltip`, `cmd-click`,
//! `type-select`, `drag-axes`) [`interaction::trials`], the keys and presses
//! of a list, a tree, a menu, a pop-up button and text fields (`keys-…`)
//! [`interaction::keys`], the last cases (`last-…`) [`last`]; this module
//! starts them and holds the reads they share.

use std::cell::RefCell;
use std::collections::BTreeMap;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSColor, NSColorSpace, NSTextField, NSTextView, NSView,
};
use objc2_foundation::{NSOperatingSystemVersion, NSPoint, NSSize};
use toml::{Table, Value};

use super::{Pass, controls, interaction, last, px_ratio};
use crate::macos::layer::{Rgba, hex};
use crate::macos::{APPEARANCES, color_value, font_table, ns, pixel_index, rect};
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
        keys if keys.starts_with("keys-") => interaction::keys::keys_table(pass, keys),
        last if last.starts_with("last-") => last::last_table(pass, version, last),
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
