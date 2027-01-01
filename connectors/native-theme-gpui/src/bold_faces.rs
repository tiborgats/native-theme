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

use gpui::{App, FontWeight, Global, SharedString, TextSystem};
use native_theme::fonts::{SystemFace, system_face};
use native_theme::{FontStyle, ResolvedTheme};

mod instance;
#[cfg(test)]
mod tests;

/// The weight a variable family's file is asked for at.
const REGULAR: u16 = 400;
/// gpui's `FontWeight::BOLD`, asked for under every theme.
///
/// gpui-component's own widgets letter in 500 and 600 too (`font_medium`,
/// `font_semibold`), which are not asked for: with these two faces alone
/// gpui takes the regular one for 500 and the bold one for 600 (zed-font-kit
/// 0.14.1 src/matching.rs, `find_best_match`). A face says its weight to
/// cosmic-text, which looks in that weight for a letter the family lacks,
/// and takes another family's face only where it has exactly that weight, or
/// an axis that reaches it (cosmic-text 0.19 src/font/fallback/mod.rs,
/// `FontFallbackIter::next_item`): many a family has a bold face, few a 500
/// or a 600.
const BOLD: u16 = 700;

/// The families gpui draws text in where it can draw none in the one asked
/// for (gpui 0.3.0 src/text_system.rs, `TextSystem::new`), but Zed's own.
const FALLBACKS: [&str; 8] = [
    "Helvetica",
    "Segoe UI",
    "Ubuntu",
    "Adwaita Sans",
    "Cantarell",
    "Noto Sans",
    "DejaVu Sans",
    "Arial",
];

/// The families looked at in this application, each with the weights asked
/// for so far; `None` for one with a bold face of its own.
#[derive(Default)]
struct Asked(BTreeMap<SharedString, Option<BTreeSet<u16>>>);

impl Global for Asked {}

/// Gives gpui the bold weight of the interface's family and those `r`
/// letters in, where gpui has that family without a bold face and the
/// system has it as a variable file. Each weight of a family is asked for
/// once in the application's life.
pub(crate) fn provide(r: &ResolvedTheme, cx: &mut App) {
    let family = crate::font_family(&r.typography.body.family);
    provide_from(&family, &weights_of(r), cx, |weight| {
        system_face(&family, weight, FontStyle::Normal)
    });
}

/// The weights the text of `r`'s typography stands in, and [`BOLD`].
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
    .chain([BOLD])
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
    let known = cx
        .try_global::<Asked>()
        .and_then(|asked| asked.0.get(family).cloned());
    let asked = match known {
        Some(None) => return,
        Some(Some(asked)) => asked,
        None => {
            let names = cx.text_system().all_font_names();
            if !names.iter().any(|name| name.as_str() == family.as_ref()) {
                return;
            }
            if has_bold(cx.text_system(), family, &names) {
                cx.default_global::<Asked>().0.insert(family.clone(), None);
                return;
            }
            BTreeSet::new()
        }
    };
    let missing: Vec<u16> = weights.difference(&asked).copied().collect();
    if missing.is_empty() {
        return;
    }
    let asked = asked.into_iter().chain(missing.iter().copied()).collect();
    cx.default_global::<Asked>()
        .0
        .insert(family.clone(), Some(asked));
    let faces = written(&missing, system);
    if !faces.is_empty() {
        // Refused, they leave the letters as they were without them.
        let _ = cx.text_system().add_fonts(faces);
    }
}

/// Whether gpui, which has the families `names`, `family` among them, takes
/// another face of it for bold letters than for regular ones: a family with
/// a bold face, as most are, is told by gpui's own fonts, without loading
/// the system's a second time. `false` too where it cannot be asked: gpui
/// panics for a family it has no usable face of where none of
/// [`FALLBACKS`] is installed.
fn has_bold(text: &TextSystem, family: &SharedString, names: &[String]) -> bool {
    let falls_back = names.iter().any(|name| FALLBACKS.contains(&name.as_str()));
    #[allow(
        clippy::disallowed_methods,
        reason = "asked only where a family gpui falls back to is installed, so the font or a \
                  fallback resolves, the case the ban names being that neither does"
    )]
    let face = |weight: u16| {
        text.resolve_font(&gpui::Font {
            weight: FontWeight(f32::from(weight)),
            ..gpui::font(family.clone())
        })
    };
    falls_back && face(REGULAR) != face(BOLD)
}

/// The faces to add for `weights` of a family, where `system` gives the
/// system's upright face nearest a weight: one for each the system has no
/// face of, where its regular face is a variable file.
///
/// The slow part, the loading of the system's fonts in `system` included.
/// It holds nothing of gpui's, so it can run on the background executor,
/// its result added afterwards.
fn written(weights: &[u16], system: impl Fn(u16) -> Option<SystemFace>) -> Vec<Cow<'static, [u8]>> {
    // A family of italic faces alone has no upright one to write out.
    let Some(face) = system(REGULAR).filter(|face| {
        face.style == FontStyle::Normal && instance::has_weights(&face.data, face.index)
    }) else {
        return Vec::new();
    };
    let missing: Vec<u16> = weights
        .iter()
        .copied()
        .filter(|&weight| weight != face.weight)
        .filter(|&weight| system(weight).is_none_or(|own| own.weight != weight))
        .collect();
    instances(&face, &missing)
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
