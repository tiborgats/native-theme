//! The last cases (`--button-pass --remaining last-…`): what the passes
//! before them left unread for 0.8.4, one case a process. The sheets and
//! bars (`last-toolbar`, `last-tables`, `last-spinners`, `last-knobs`,
//! `last-scrollers`, `last-accents`, `last-tab-focus`) are
//! [`controls::last`], the panels (`last-alerts`, `last-calendar`,
//! `last-zoomed`) [`panels`], a tool tip's neighbour (`last-tooltips`)
//! [`interaction::neighbour`], the trees (`last-tree`, `last-tree-motion`)
//! [`tree`]; this module starts them and holds the list of parts a case is
//! checked by.

use std::path::{Path, PathBuf};

use objc2_app_kit::{NSAppearanceCustomization, NSWindow};
use objc2_foundation::{NSOperatingSystemVersion, NSRect};
use toml::{Table, Value};

use super::remaining::appearance;
use super::{Pass, controls, interaction, panels, tree};
use crate::macos::layer::Rgba;
use crate::macos::{APPEARANCES, SETTLE_STEPS, rect, shots};
use crate::out;

/// The parts of a case, each what it read or why it was not read; `planned`
/// beside them tells a part that is not there.
pub(super) struct Parts {
    planned: i64,
    parts: Table,
}

impl Parts {
    pub(super) fn new() -> Self {
        Parts {
            planned: 0,
            parts: Table::new(),
        }
    }

    /// Add the part `name`: a failed one holds its reason as `error`.
    pub(super) fn add(&mut self, name: &str, part: Result<Table, String>) {
        self.planned = self.planned.saturating_add(1);
        let table = part.unwrap_or_else(|reason| {
            let mut t = Table::new();
            out::put(&mut t, "error", out::unavailable(reason));
            t
        });
        out::put_table(&mut self.parts, name, table);
    }

    pub(super) fn into_table(self, method: String) -> Table {
        let mut t = Table::new();
        out::put(&mut t, "method", out::text(method));
        out::put(&mut t, "planned", out::int(self.planned));
        out::put_table(&mut t, "parts", self.parts);
        t
    }
}

/// `[macos.button_pass.remaining]`, the last case `case`.
pub(super) fn last_table(pass: &Pass<'_>, version: &NSOperatingSystemVersion, case: &str) -> Table {
    match case {
        "last-toolbar" => controls::last::toolbar_table(pass),
        "last-alerts" => panels::alerts_table(pass),
        "last-tables" => controls::last::tables_table(pass),
        "last-tooltips" => interaction::neighbour::tooltips_table(pass),
        "last-calendar" => panels::calendar_table(pass),
        "last-zoomed" => panels::zoomed_table(pass),
        "last-spinners" => controls::last::spinners_table(pass, version),
        "last-knobs" => controls::last::knobs_table(pass),
        "last-scrollers" => controls::last::scrollers_table(pass),
        "last-accents" => controls::last::accents_table(pass),
        "last-tab-focus" => controls::last::tab_focus_table(pass),
        "last-tree" => tree::tree_table(pass),
        "last-tree-motion" => tree::tree_motion_table(pass),
        other => {
            let mut t = Table::new();
            out::put(
                &mut t,
                "error",
                out::unavailable(format!("no last case is named {other}")),
            );
            t
        }
    }
}

/// Where a case's pictures of one appearance go: the folder, made, and its
/// name from the output directory.
pub(super) struct Folder {
    pub(super) dir: PathBuf,
    pub(super) rel: String,
}

impl Folder {
    pub(super) fn new(out_dir: &Path, key: &str) -> Result<Self, String> {
        let dir = out_dir.join(key);
        shots::ensure_dir(&dir)?;
        Ok(Folder {
            dir,
            rel: key.to_owned(),
        })
    }
}

/// `read` for each appearance, which `window` is given first; it is given
/// the appearance's key and folder. The parts are named `<key>_<name>`.
pub(super) fn looks(
    pass: &Pass<'_>,
    window: &NSWindow,
    parts: &mut Parts,
    name: &str,
    mut read: impl FnMut(&str, &Folder) -> Result<Table, String>,
) {
    for (key, _) in APPEARANCES {
        let part = appearance(key).and_then(|look| {
            window.setAppearance(Some(&look));
            pass.settle(window, SETTLE_STEPS);
            read(key, &Folder::new(pass.out_dir, key)?)
        });
        parts.add(&format!("{key}_{name}"), part);
    }
    window.setAppearance(None);
}

/// `window` captured as `<stem>.png` into `t.<stem>`; no capture is an error.
pub(super) fn picture(
    pass: &Pass<'_>,
    window: &NSWindow,
    t: &mut Table,
    folder: &Folder,
    stem: &str,
) -> Result<Rgba, String> {
    let mut shot = Table::new();
    let file = format!("{stem}.png");
    let rgba = pass.shot(window, &mut shot, &folder.dir, &folder.rel, &file);
    let taken = rgba.ok_or_else(|| format!("{file}: {}", Value::Table(shot.clone())));
    out::put_table(t, stem, shot);
    taken
}

/// `region` (AppKit's screen points) as the screen shows it, one pixel a
/// point, written as `<stem>.png` into `t.<stem>`.
pub(super) fn grab(
    pass: &Pass<'_>,
    region: NSRect,
    t: &mut Table,
    folder: &Folder,
    stem: &str,
) -> Result<Rgba, String> {
    let quartz = shots::quartz_rect(pass.primary_height, region);
    let rep = shots::screen_rep(quartz)?;
    let rgba = Rgba::from_rep(&rep)?;
    let file = format!("{stem}.png");
    let mut shot = Table::new();
    out::put(
        &mut shot,
        "region_quartz_xywh",
        rect(shots::whole_rect(quartz)),
    );
    out::put(
        &mut shot,
        "file",
        shots::write_rep(&rep, &folder.dir, &folder.rel, &file),
    );
    out::put(
        &mut shot,
        "pixels_wh",
        out::array(vec![super::raw(rgba.width), super::raw(rgba.height)]),
    );
    out::put_table(t, stem, shot);
    Ok(rgba)
}

/// What `move_cursor` or `park` read, an error where the cursor did not end
/// where it was sent.
pub(super) fn arrived(cursor: Table) -> Result<Table, String> {
    match cursor.get("error") {
        Some(reason) => Err(format!("the cursor: {reason}")),
        None => Ok(cursor),
    }
}
