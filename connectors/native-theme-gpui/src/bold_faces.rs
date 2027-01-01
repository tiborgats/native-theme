//! Bold text in the interface's family on Linux, where the system has it as
//! a variable font file.
//!
//! Official GPUI takes each face of a family at one weight, the one its
//! `OS/2` table states, and lays out and draws it without a place on its
//! axes (gpui_renderer_wgpu 0.3.0 src/cosmic_text_system.rs, `load_family`
//! and `render_glyph_image`): a family of one variable file, as GNOME's
//! Adwaita Sans is, has no bold letters there. So the weights are written
//! out of that file as faces of their own, which GPUI takes as it takes an
//! application's (`TextSystem::add_fonts`). GPUI Fast draws a variable font
//! at the weight asked and needs none of it.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::thread;

use gpui::{App, Global, SharedString};
use native_theme::fonts::{SystemFace, system_face};
use native_theme::{FontStyle, ResolvedTheme};

mod instance;
#[cfg(test)]
mod tests;

/// The weight a variable family's file is asked for at.
const REGULAR: u16 = 400;
/// gpui's `FontWeight::BOLD`.
const BOLD: u16 = 700;

/// The weights gpui-component's own widgets letter in (`font_medium`,
/// `font_semibold`), and bold: with a bold face alone beside the regular
/// one, gpui takes the nearer of the two for the others.
const TOOLKIT: [u16; 3] = [500, 600, BOLD];

/// The families looked at in this application, each with the weights asked
/// for so far.
#[derive(Default)]
struct Asked(BTreeMap<SharedString, BTreeSet<u16>>);

impl Global for Asked {}

/// Gives gpui the weights `r` and gpui-component letter the interface's
/// family in, where the system has that family as a variable file and no
/// face of that weight. Each weight of a family is asked for once in the
/// application's life.
pub(crate) fn provide(r: &ResolvedTheme, cx: &mut App) {
    let family = crate::font_family(&r.typography.body.family);
    provide_from(&family, &weights_of(r), cx, |weight| {
        system_face(&family, weight, FontStyle::Normal)
    });
}

/// The weights the text of `r`'s typography stands in, and gpui-component's
/// own.
fn weights_of(r: &ResolvedTheme) -> BTreeSet<u16> {
    let t = &r.typography;
    [
        &t.display,
        &t.title1,
        &t.title2,
        &t.title3,
        &t.title4,
        &t.headline,
        &t.callout,
        &t.subheadline,
        &t.caption,
    ]
    .into_iter()
    .flatten()
    .chain([&t.body])
    .map(|style| style.weight)
    .chain(TOOLKIT)
    .collect()
}

/// [`provide`] for `family` in `weights`, where `system` gives the system's
/// upright face nearest a weight.
fn provide_from(
    family: &SharedString,
    weights: &BTreeSet<u16>,
    cx: &mut App,
    system: impl Fn(u16) -> Option<SystemFace>,
) {
    let asked = cx
        .try_global::<Asked>()
        .and_then(|asked| asked.0.get(family));
    let mut missing: Vec<u16> = weights
        .iter()
        .copied()
        .filter(|weight| !asked.is_some_and(|asked| asked.contains(weight)))
        .collect();
    let drawn = |name: &String| name.as_str() == family.as_ref();
    if missing.is_empty() || !cx.text_system().all_font_names().iter().any(drawn) {
        return;
    }
    cx.default_global::<Asked>()
        .0
        .entry(family.clone())
        .or_default()
        .extend(&missing);

    // A family of italic faces alone has no upright one to write out.
    let Some(face) = system(REGULAR).filter(|face| {
        face.style == FontStyle::Normal && instance::has_weights(&face.data, face.index)
    }) else {
        return;
    };
    missing.retain(|&weight| {
        weight != face.weight && system(weight).is_none_or(|own| own.weight != weight)
    });
    let faces = instances(&face, &missing);
    if !faces.is_empty() {
        // Refused, they leave the letters as they were without them.
        let _ = cx.text_system().add_fonts(faces);
    }
}

/// `face`'s file at each of `weights` its weight axis reaches, each written
/// on a thread of its own: a family has some thousands of letters.
fn instances(face: &SystemFace, weights: &[u16]) -> Vec<Cow<'static, [u8]>> {
    let at = |weight: u16| instance::instance(&face.data, face.index, weight);
    thread::scope(|scope| {
        let running: Vec<_> = weights
            .iter()
            .map(|&weight| {
                let started = thread::Builder::new().spawn_scoped(scope, move || at(weight));
                (weight, started)
            })
            .collect();
        running
            .into_iter()
            .filter_map(|(weight, started)| match started {
                Ok(thread) => thread.join().ok().flatten(),
                // The system starts no more threads.
                Err(_) => at(weight),
            })
            .map(Cow::Owned)
            .collect()
    })
}
