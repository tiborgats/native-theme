//! Font registration: a face enters epaint only as bytes, never by an OS family name (spec §8.2);
//! the face matching the light theme's `typography.body` heads `FontFamily::Proportional` and
//! the one matching its `typography.monospace` heads `FontFamily::Monospace` (spec §8.1, §8.3);
//! every other text style of the atlas's four themes that asks for another family, weight or
//! slant, and that the plan has a face for, is drawn in a `FontFamily::Name` of its own, that
//! face followed by the chain it replaces, which a font provider of this crate hands epaint
//! (`ThemeFonts`, the 0.8.3 spec, E2); and every face is validated with epaint's own parse before epaint sees it, so epaint's
//! release-mode parse panic is unreachable (spec §8.2). This crate reads no file itself: the bytes
//! come from the application ([`FontPlan::face`]) or, with feature `system-fonts`, from
//! native-theme (`font_plan_from_system`, a plain name: an intra-doc link to a feature-gated
//! item breaks the documentation built without the feature).

use std::sync::Arc;

use egui::epaint::text::{Tag, VariationCoords};
use egui::{FontData, FontDefinitions, FontFamily};
use native_theme::FontStyle;
use native_theme::fonts::{FaceTraits, select_face};

use crate::Note;
use crate::style::push_note;

mod bounding;

pub(crate) use bounding::release_dropped_faces;
pub use bounding::{
    advance_units, advance_width, bounding_width, line_ascent, mark_kerns, mnemonic_line,
    natural_width, space_advance,
};

/// A byte buffer for one font face.
#[derive(Clone)]
#[non_exhaustive]
pub enum FontBytes {
    /// `&'static [u8]`, typically `include_bytes!`. Registered with `FontData::from_static`
    /// (`epaint-0.37.0/src/text/font_data.rs:31`), which wraps the reference and copies no
    /// byte.
    Static(&'static [u8]),
    /// A shared owned buffer. Handed to epaint as a `Blob` that holds a clone of the `Arc`
    /// (`FontData::from_blob`, `epaint-0.37.0/src/text/font_data.rs:40`), so neither
    /// [`crate::font_definitions`] nor epaint's face store (`epaint-0.37.0/src/text/face_store.rs:69`)
    /// copies the bytes. The `Arc` serves a [`FontPlan`] reused across rebuilds and
    /// `native_theme::fonts::SystemFace`'s `Arc<[u8]>`.
    Shared(std::sync::Arc<[u8]>),
}

/// One registered face. `weight` is `Some` for a [`FontPlan::face`], the face's own weight,
/// and `None` for a [`FontPlan::variable_face`], which is described to `select_face` at the
/// weight asked for. `index` is the face's index in a collection file: `0` for an
/// application face, `SystemFace::index` for a system one.
#[derive(Clone)]
pub(crate) struct PlannedFace {
    pub(crate) family: Arc<str>,
    pub(crate) weight: Option<u16>,
    pub(crate) style: FontStyle,
    pub(crate) bytes: FontBytes,
    pub(crate) index: u32,
}

impl PlannedFace {
    fn bytes(&self) -> &[u8] {
        match &self.bytes {
            FontBytes::Static(bytes) => bytes,
            FontBytes::Shared(bytes) => bytes,
        }
    }
}

/// Which faces the application has bytes for, and the choice among them.
///
/// The choice is made by `native_theme::fonts::select_face` (spec §8.2), the pure function
/// native-theme exports without a feature and `native_theme::fonts::system_face` also uses:
/// each registered face is described to it as a `native_theme::fonts::FaceTraits` (its
/// family, weight and style as registered, and width `5`, normal, since a registered face
/// states no width), and it applies CSS Fonts Level 4 §5.1 caseless
/// family matching, never substituting another family, then CSS Fonts §5.2's width, style and weight
/// steps. So an application's faces and the system's are matched by one rule. A
/// request with no face of its family is a [`crate::Note::FontFamilyUnavailable`] in
/// [`crate::ThemeAtlas::notes`]; nothing is ever invented. Faces registered beyond the two
/// the theme selects are unused and cost nothing.
#[derive(Clone, Default)]
#[must_use]
pub struct FontPlan {
    faces: Vec<PlannedFace>,
    base: Option<FontDefinitions>,
    /// The lookup notes of `font_plan_from_system`, returned by
    /// [`crate::font_definitions`].
    notes: Vec<Note>,
}

/// The `font_data` key of the face this crate prepends to a chain: one label per chain, so the
/// two can never collide with each other, and a name no egui default uses.
const PROPORTIONAL_KEY: &str = "native-theme-egui/proportional";
const MONOSPACE_KEY: &str = "native-theme-egui/monospace";

impl FontPlan {
    /// An empty plan. An atlas built with it installs the plan's base alone (spec §10.3 step 1).
    pub fn new() -> Self {
        Self::default()
    }

    /// Register one face at its CSS `weight` (`100..=900`; values outside that
    /// range are clamped, never rejected) and `style`. `family` is matched
    /// against the theme's requested families (`typography.body.family`,
    /// `typography.monospace.family`) by the rule on [`FontPlan`].
    pub fn face(self, family: &str, weight: u16, style: FontStyle, bytes: FontBytes) -> Self {
        // `100..=900`: values outside the range are clamped into it, never rejected (§4.9).
        self.face_at(family, Some(weight.clamp(100, 900)), style, bytes, 0)
    }

    /// Register one **variable** face, letting this crate set the `wght` axis to the weight the
    /// theme asks for instead of requiring one file per weight. It is described to
    /// `select_face` at the weight asked for, which its axis reaches, so within its family and
    /// style it matches exactly. The coordinate is applied through `FontTweak::coords`
    /// (`epaint/src/text/fonts.rs:250`) with the infallible `Tag::new(b"wght")` (spec §8.3). A face
    /// registered here that has no `wght` axis (spec §8.3) renders at its own weight and is a
    /// [`crate::Note::FontWeightAxisUnsupported`].
    pub fn variable_face(self, family: &str, style: FontStyle, bytes: FontBytes) -> Self {
        self.face_at(family, None, style, bytes, 0)
    }

    /// Register a face at a collection `index`; the route `font_plan_from_system` takes for a
    /// `SystemFace`, and the one T6 (b) uses to address a single face at index `1`.
    pub(crate) fn face_at(
        mut self,
        family: &str,
        weight: Option<u16>,
        style: FontStyle,
        bytes: FontBytes,
        index: u32,
    ) -> Self {
        self.faces.push(PlannedFace {
            family: Arc::from(family),
            weight,
            style,
            bytes,
            index,
        });
        self
    }

    /// How many faces the plan registers (T6 (c)); test-only, as no library code asks.
    #[cfg(all(test, feature = "system-fonts"))]
    pub(crate) fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// [`crate::font_plan_from_system`] for the faces `requests` asks for, each once.
    #[cfg(feature = "system-fonts")]
    pub(crate) fn from_system_for(requests: &[FaceRequest<'_>]) -> Self {
        let mut plan = Self::new();
        let mut asked: Vec<FaceKey> = Vec::new();
        for spec in requests {
            let key = spec.key();
            if asked.contains(&key) {
                continue;
            }
            asked.push(key);
            let face = match native_theme::fonts::system_face(spec.family, spec.weight, spec.style)
            {
                Some(face) => Some(face),
                None => {
                    let substituted = native_theme::fonts::substitute_family_cached(spec.family)
                        .and_then(|substitute| {
                            native_theme::fonts::system_face(&substitute, spec.weight, spec.style)
                        });
                    push_note(
                        &mut plan.notes,
                        Note::FontFamilyUnavailable {
                            family: Arc::clone(spec.family),
                            substitute: substituted.as_ref().map(|face| Arc::clone(&face.family)),
                        },
                    );
                    substituted
                }
            };
            // Registered under the family the theme asked for — `system_face` already
            // matched it, or its substitute — at the face's own weight and style (§8.2), so
            // `font_definitions`' `select_face` pass finds it again and reports no second note;
            // fontdb's own name for the face (`.SF NS` for "SF Pro") need not equal the theme's.
            if let Some(face) = face {
                plan = plan.face_at(
                    spec.family,
                    Some(face.weight),
                    face.style,
                    FontBytes::Shared(face.data),
                    face.index,
                );
            }
        }
        plan
    }

    /// The `FontDefinitions` the plan's faces are prepended to — by [`crate::ThemeAtlas::install`]
    /// (spec §10.3 step 1) and by [`crate::Builder::build`]'s row height (spec §6.15). Without this call:
    /// `egui::FontDefinitions::default()` under the application's egui features (spec §8.1): egui
    /// 0.37 adds its two emoji faces to it only under `monochrome_emoji_fonts`
    /// (`epaint-0.37.0/src/text/font_definitions.rs:111-171`).
    /// `Context::set_fonts` overwrites the whole definition (`egui/src/context.rs:2105-2106`), so
    /// an application's own fonts — a `FontFamily::Name` family its code names, a script
    /// fallback — survive an install of another atlas only in this base; an `add_font` still
    /// pending at the next pass is applied on top of them (`egui/src/context.rs:556-574`). An
    /// install of the atlas already installed sets no fonts, so the fonts the application added
    /// since stay too. A dropped `Name` family
    /// panics in release at the first text that names it (`epaint/src/text/fonts.rs:1025`). The base cannot be
    /// recovered from the `Context` instead: `Context::fonts` panics before the first pass
    /// (`egui/src/context.rs:1097-1106`), and a face re-added with `Context::add_font` after an
    /// install is skipped while the loaded definitions still hold its name (`:2133-2143`).
    pub fn with_base(self, base: FontDefinitions) -> Self {
        Self {
            base: Some(base),
            ..self
        }
    }
}

/// The face a theme asks one chain for: its family, weight and style.
pub(crate) struct FaceRequest<'a> {
    pub(crate) family: &'a Arc<str>,
    pub(crate) weight: u16,
    pub(crate) style: FontStyle,
}

impl FaceRequest<'_> {
    /// The request, owned.
    pub(crate) fn key(&self) -> FaceKey {
        FaceKey {
            family: Arc::clone(self.family),
            weight: self.weight,
            style: self.style,
        }
    }
}

/// The faces a theme asks the `Proportional` and the `Monospace` chain for, in that order;
/// `None` for a chain that keeps egui's own face.
pub(crate) type FaceRequests<'a> = [Option<FaceRequest<'a>>; 2];

/// A text style's family, weight and slant, owned: what [`FontNames`] names a family for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FaceKey {
    pub(crate) family: Arc<str>,
    pub(crate) weight: u16,
    pub(crate) style: FontStyle,
}

impl FaceKey {
    /// The request of this key, borrowed.
    fn request(&self) -> FaceRequest<'_> {
        FaceRequest {
            family: &self.family,
            weight: self.weight,
            style: self.style,
        }
    }
}

/// Which of egui's two chains a text style's family replaces: the monospace slot's
/// `typography.monospace` the `Monospace` chain, every other text the `Proportional` one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Chain {
    Proportional,
    Monospace,
}

impl Chain {
    /// egui's family of the chain.
    pub(crate) fn family(self) -> FontFamily {
        match self {
            Self::Proportional => FontFamily::Proportional,
            Self::Monospace => FontFamily::Monospace,
        }
    }
}

/// A family the atlas named for a text style: the name, the slant of the face it is drawn in,
/// and that face, the head of its chain, which epaint measures the family's row by
/// (`epaint-0.38.0/src/text/fonts.rs`, `Fonts::row_height`).
#[derive(Clone)]
pub(crate) struct Named {
    pub(crate) family: FontFamily,
    pub(crate) style: FontStyle,
    head: FontData,
}

/// The families an atlas names (the 0.8.3 spec, E2): one `FontFamily::Name` for each text
/// style whose family, weight and slant are not those its chain was built from (the light
/// theme's body for the `Proportional` chain, its monospace text for the `Monospace` one) and
/// that a face of the plan serves; and each name's faces, the text's own face first, then the
/// chain it replaces, for [`ThemeFonts`].
#[derive(Clone, Default)]
pub(crate) struct FontNames {
    by_key: std::collections::HashMap<(FaceKey, Chain), Named>,
    chains: Vec<(Arc<str>, Vec<egui::epaint::text::FontInsert>)>,
}

impl FontNames {
    /// The family named for `key` in `chain`, where one is.
    pub(crate) fn get(&self, key: &FaceKey, chain: Chain) -> Option<&Named> {
        self.by_key.get(&(key.clone(), chain))
    }

    /// Each name with its faces.
    pub(crate) fn chains(&self) -> &[(Arc<str>, Vec<egui::epaint::text::FontInsert>)] {
        &self.chains
    }

    /// The families of one theme's texts, by the home of each text's size: `texts` as
    /// `mapping::build::texts` lists them.
    pub(crate) fn families(
        &self,
        texts: &[(&'static str, Option<FaceKey>, Chain)],
    ) -> FontFamilies {
        let mut families = FontFamilies::default();
        for (home, key, chain) in texts {
            let Some(key) = key else { continue };
            families.chains.insert(*home, *chain);
            if let Some(named) = self.get(key, *chain) {
                families.named.insert(*home, named.clone());
            }
        }
        families
    }
}

/// One theme's families, by the home of the size of the text each is for
/// (`"menu.item_label(NONE).size_px"`): what a cell writes beside the size it reads there.
#[derive(Clone, Default)]
pub(crate) struct FontFamilies {
    /// The names.
    named: std::collections::HashMap<&'static str, Named>,
    /// The chain of every text whose family, weight and slant the theme states.
    chains: std::collections::HashMap<&'static str, Chain>,
}

impl FontFamilies {
    /// The family of the text whose size is read at `home`: the one the atlas named for it; else
    /// its chain, whatever face the slot it is written in holds for another text; `own` where the
    /// theme leaves its face unstated.
    pub(crate) fn of(families: Option<&Self>, home: &str, own: &FontFamily) -> FontFamily {
        families
            .and_then(|f| {
                let named = f.named.get(home).map(|named| named.family.clone());
                named.or_else(|| f.chains.get(home).map(|chain| chain.family()))
            })
            .unwrap_or_else(|| own.clone())
    }

    /// egui's row height for `font` ([`body_row_height`]): measured on the head face of its
    /// family where that is one of these names, on the head of `defs`' `Proportional` chain
    /// otherwise.
    pub(crate) fn row_height(
        families: Option<&Self>,
        defs: &FontDefinitions,
        font: &egui::FontId,
    ) -> Option<f32> {
        row_height_of(Self::head(families, defs, font)?, font.size)
    }

    /// The thickness of the underline of `font`, as Qt Widgets draws it (K94): what the `post`
    /// table of the face [`Self::row_height`] measures gives at the font's size, rounded, at
    /// least 1, in points. `None` for a face that does not parse or states none.
    pub(crate) fn underline_thickness(
        families: Option<&Self>,
        defs: &FontDefinitions,
        font: &egui::FontId,
    ) -> Option<f32> {
        use skrifa::MetadataProvider as _;
        let data = Self::head(families, defs, font)?;
        let face = skrifa::FontRef::from_index(data.bytes(), data.index).ok()?;
        let size = skrifa::instance::Size::new(font.size * data.tweak.scale);
        let underline = face
            .metrics(size, &drawn_location(&face, data))
            .underline?
            .thickness;
        underline.is_finite().then(|| underline.round().max(1.0))
    }

    /// The face `font` is drawn in: the head of its family where that is one of these names,
    /// of `defs`' `Proportional` chain otherwise.
    fn head<'a>(
        families: Option<&'a Self>,
        defs: &'a FontDefinitions,
        font: &egui::FontId,
    ) -> Option<&'a FontData> {
        match families.and_then(|f| f.named.values().find(|n| n.family == font.family)) {
            Some(named) => Some(&named.head),
            None => proportional_head(defs),
        }
    }
}

/// The `FontData` of `face` for a text asking for `weight`: its bytes, its index in a
/// collection, and the weight's `wght` coordinate (spec §8.3); a face that cannot reach the
/// weight, its own being another and it having no `wght` axis, is a
/// [`Note::FontWeightAxisUnsupported`].
fn face_data(face: &PlannedFace, weight: u16, notes: &mut Vec<Note>) -> FontData {
    let mut data = match &face.bytes {
        FontBytes::Static(bytes) => FontData::from_static(bytes),
        FontBytes::Shared(bytes) => FontData::from_blob(Arc::new(Arc::clone(bytes)), face.index),
    };
    data.index = face.index;
    let own_weight_serves = face.weight == Some(weight);
    if !own_weight_serves && !supports_weight_axis(&data) {
        push_note(
            notes,
            Note::FontWeightAxisUnsupported {
                family: Arc::clone(&face.family),
            },
        );
    }
    data.tweak.coords = weight_coords(weight);
    data
}

/// A face's name by its content, for epaint's face store, which keeps the first face installed
/// under a name (`epaint-0.38.0/src/text/face_store.rs`, `FaceStore::install`): its file's
/// length, its index, its table directory (each table's tag, checksum and length, as
/// [`LargestGlyphKey`] reads it) and its tweak. So another face, or the same face drawn at
/// another weight, is another name, and a name never draws the face an earlier atlas put under
/// it.
fn content_name(data: &FontData) -> String {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.bytes().len().hash(&mut hasher);
    data.index.hash(&mut hasher);
    if let Ok(face) = skrifa::FontRef::from_index(data.bytes(), data.index) {
        for t in face.table_directory.table_records() {
            (t.tag(), t.checksum(), t.length()).hash(&mut hasher);
        }
    }
    format!("{:?}", data.tweak).hash(&mut hasher);
    format!("native-theme-egui/face/{:016x}", hasher.finish())
}

/// [`FontNames`] for the texts `wanted` asks for, each a text style's family, weight and slant
/// with the chain it replaces, from the faces of `plan`; `defs`, the definitions
/// [`definitions_for`] made of the plan, hold the chains; `base` is what each chain was built
/// from (the light theme's body and monospace text). A text equal to its chain's base keeps the
/// chain, and so does one whose face is the chain's own head without a `wght` axis (it would be
/// drawn the same; a weight the face cannot reach is noted); one with no face of its family in
/// the plan keeps it too and is a
/// [`Note::FontFamilyUnavailable`], as [`definitions_for`] reports the body's; an empty plan
/// names nothing and notes nothing, as it asks for nothing (spec §4.9).
pub(crate) fn name_faces(
    wanted: &[(FaceKey, Chain)],
    plan: &FontPlan,
    defs: &FontDefinitions,
    base: &[Option<FaceKey>; 2],
) -> (FontNames, Vec<Note>) {
    use egui::epaint::text::FontInsert;
    let mut names = FontNames::default();
    let mut notes = Vec::new();
    if plan.faces.is_empty() {
        return (names, notes);
    }
    let all: Vec<&PlannedFace> = plan.faces.iter().collect();
    let valid: Vec<&PlannedFace> = plan
        .faces
        .iter()
        .filter(|face| parses(face.bytes(), face.index))
        .collect();
    let mut seen: Vec<(&FaceKey, Chain)> = Vec::new();
    for (key, chain) in wanted {
        let [proportional, monospace] = base;
        let built_from = match chain {
            Chain::Proportional => proportional,
            Chain::Monospace => monospace,
        };
        if built_from.as_ref() == Some(key) || seen.contains(&(key, *chain)) {
            continue;
        }
        seen.push((key, *chain));
        let spec = key.request();
        if select(&all, &spec).is_none() {
            push_note(
                &mut notes,
                Note::FontFamilyUnavailable {
                    family: Arc::clone(&key.family),
                    substitute: None,
                },
            );
            continue;
        }
        // `None` here: every face of the family failed the parse, and `definitions_for` noted
        // each.
        let Some(face) = select(&valid, &spec) else {
            continue;
        };
        let head = face_data(face, key.weight, &mut notes);
        // The face that heads the chain, with no `wght` axis to draw another weight with: the
        // text is drawn as the chain draws it, and a name would load the face twice.
        let heads_chain = built_from
            .as_ref()
            .and_then(|from| select(&valid, &from.request()))
            .is_some_and(|from| std::ptr::eq(from, face));
        if heads_chain && !supports_weight_axis(&head) {
            continue;
        }
        let mut faces = vec![FontInsert {
            name: content_name(&head),
            data: head.clone(),
            families: Vec::new(),
        }];
        let rest = defs.families.get(&chain.family()).into_iter().flatten();
        faces.extend(rest.filter_map(|name| {
            let data = defs.font_data.get(name)?;
            parses(data.bytes(), data.index).then_some(())?;
            Some(FontInsert {
                name: content_name(data),
                data: FontData::clone(data),
                families: Vec::new(),
            })
        }));
        let name: Arc<str> = {
            use std::hash::{Hash as _, Hasher as _};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            for face in &faces {
                face.name.hash(&mut hasher);
            }
            format!(
                "native-theme-egui/{} {} {:?}/{:016x}",
                key.family,
                key.weight,
                key.style,
                hasher.finish()
            )
            .into()
        };
        names.by_key.insert(
            (key.clone(), *chain),
            Named {
                family: FontFamily::Name(Arc::clone(&name)),
                style: face.style,
                head,
            },
        );
        names.chains.push((name, faces));
    }
    (names, notes)
}

/// The font provider of the atlases installed in one `Context` (the 0.8.3 spec, E2): for a
/// family an atlas named ([`FontNames`]), its faces, the text's own first; for every other
/// family nothing, so `FontDefinitions` answers alone. Registered once, by the install plugin's
/// `setup` (`Context::add_font_provider`); `ThemeAtlas::install` adds each atlas's names before
/// it sets a style that names them, and keeps the older ones, so text a style still draws in
/// one is drawn. epaint asks for a family once until its fonts load again
/// (`epaint-0.38.0/src/text/fonts.rs`, `FontsImpl::family_key`), while the `Context` is locked,
/// so the provider holds its own map and never asks the `Context`. A poisoned lock is
/// recovered: the map holds whole values.
#[derive(Clone, Default)]
pub(crate) struct ThemeFonts(
    Arc<
        std::sync::RwLock<std::collections::HashMap<Arc<str>, Vec<egui::epaint::text::FontInsert>>>,
    >,
);

impl ThemeFonts {
    /// The provider of `ctx`: the one the install plugin registered and keeps
    /// (`plugin::NativeThemePlugin::fonts`), which outlives a reset of egui's memory; before the
    /// plugin is registered, the one in `ctx`'s data ([`ThemeFonts::in_data`]), which its
    /// `setup` registers. Not to be called while the plugin is locked (inside its hooks).
    pub(crate) fn of(ctx: &egui::Context) -> Self {
        ctx.with_plugin::<crate::plugin::NativeThemePlugin, _>(|p| p.fonts.clone())
            .flatten()
            .unwrap_or_else(|| Self::in_data(ctx))
    }

    /// The provider kept in `ctx`'s data, made there where it has none.
    pub(crate) fn in_data(ctx: &egui::Context) -> Self {
        let key = egui::Id::unique("native-theme-egui/fonts");
        ctx.data_mut(|data| data.get_temp_mut_or_default::<Self>(key).clone())
    }

    /// Add `names`' families, keeping the ones added before.
    pub(crate) fn add(&self, names: &FontNames) {
        if names.chains().is_empty() {
            return;
        }
        let mut map = self
            .0
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (name, faces) in names.chains() {
            map.entry(Arc::clone(name)).or_insert_with(|| faces.clone());
        }
    }

    /// The names it has, for the tests.
    #[cfg(test)]
    pub(crate) fn names(&self) -> Vec<Arc<str>> {
        self.0
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .keys()
            .cloned()
            .collect()
    }
}

impl egui::epaint::text::FontProvider for ThemeFonts {
    fn fonts_for_family(&self, family: &FontFamily) -> Vec<egui::epaint::text::FontInsert> {
        let FontFamily::Name(name) = family else {
            return Vec::new();
        };
        self.0
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(name)
            .cloned()
            .unwrap_or_default()
    }
}

/// The face among `faces` that `select_face` picks for `spec`, by the rule on [`FontPlan`]:
/// every face described at width `5`, its own weight, or the asked weight for a variable face.
fn select<'a>(faces: &[&'a PlannedFace], spec: &FaceRequest<'_>) -> Option<&'a PlannedFace> {
    let names: Vec<[&str; 1]> = faces.iter().map(|f| [&*f.family]).collect();
    let traits: Vec<FaceTraits<'_>> = names
        .iter()
        .zip(faces)
        .map(|(families, face)| FaceTraits {
            families,
            width: 5,
            style: face.style,
            weight: face.weight.unwrap_or(spec.weight),
        })
        .collect();
    select_face(&traits, spec.family, spec.weight, spec.style)
        .and_then(|i| faces.get(i))
        .copied()
}

/// [`crate::font_definitions`] for the faces `requests` asks for: a chain whose request
/// is `None` keeps the base's.
pub(crate) fn definitions_for(
    requests: &FaceRequests<'_>,
    plan: &FontPlan,
) -> (FontDefinitions, Vec<Note>) {
    let mut defs = plan.base.clone().unwrap_or_default();
    let mut notes = plan.notes.clone();
    // `entry(..).or_default()`, never `get_mut`, and before anything can return: the result
    // binds both families even when the base did not and no face of the plan survives (§4.9).
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        defs.families.entry(family).or_default();
    }
    if plan.faces.is_empty() {
        // An empty plan asks for nothing: the base alone, no note (§4.9, §8.2's first row).
        return (defs, notes);
    }
    // Every face is validated before one is chosen (§8.2), so a face that fails the parse
    // never hides a valid one of its family and is reported even when no spec asks for it.
    let all: Vec<&PlannedFace> = plan.faces.iter().collect();
    let mut valid = Vec::with_capacity(all.len());
    for &face in &all {
        if parses(face.bytes(), face.index) {
            valid.push(face);
        } else {
            push_note(
                &mut notes,
                Note::FontDataInvalid {
                    family: Arc::clone(&face.family),
                },
            );
        }
    }
    let [proportional, monospace] = requests;
    for (family, spec, key) in [
        (FontFamily::Proportional, proportional, PROPORTIONAL_KEY),
        (FontFamily::Monospace, monospace, MONOSPACE_KEY),
    ] {
        let Some(spec) = spec else {
            continue;
        };
        if select(&all, spec).is_none() {
            // `push_note`: a `from_system` plan already carries this note for a family the OS
            // has no face of and no substitute for (§4.9); it is reported once. A family drawn
            // in a substitute never gets here: its face is registered under the family's name.
            push_note(
                &mut notes,
                Note::FontFamilyUnavailable {
                    family: Arc::clone(spec.family),
                    substitute: None,
                },
            );
            continue;
        }
        // `None` here: every face of the family failed the parse, and each has its note.
        let Some(face) = select(&valid, spec) else {
            continue;
        };
        let data = face_data(face, spec.weight, &mut notes);
        defs.font_data.insert(key.to_owned(), Arc::new(data));
        // Prepend without an index: the rest of the chain follows.
        let chain = defs.families.entry(family).or_default();
        let rest = std::mem::take(chain);
        chain.push(key.to_owned());
        chain.extend(rest);
    }
    (defs, notes)
}

/// The parse epaint makes when it loads a face — `skrifa::FontRef::from_index`
/// (`epaint/src/text/font.rs:386-388`) — plus the zero-`unitsPerEm` check epaint does not
/// make: its `px_scale_factor` divides by `units_per_em` (`epaint/src/text/font.rs:215-218`; spec §8.2).
fn parses(bytes: &[u8], index: u32) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::from_index(bytes, index).is_ok_and(|font| {
        font.metrics(
            skrifa::instance::Size::unscaled(),
            skrifa::instance::LocationRef::default(),
        )
        .units_per_em
            != 0
    })
}

/// Whether the face has a `wght` axis. `false` for a static font and for bytes that do not
/// parse alike: `FontData::variation_axes` (`epaint/src/text/fonts.rs:153-173`) answers an
/// empty list for both, and no public epaint API tells them apart (spec §8.3).
pub(crate) fn supports_weight_axis(data: &FontData) -> bool {
    data.variation_axes()
        .iter()
        .any(|axis| axis.tag == Tag::new(b"wght"))
}

/// The `wght` coordinate for a CSS weight (100–900), as the `VariationCoords` that egui takes
/// where it sets axes for a whole face or run: `FontTweak::coords`
/// (`epaint/src/text/fonts.rs:250`) of a face an application registers in a `FontDefinitions`
/// of its own rather than through a [`FontPlan`], and `TextFormat::coords`
/// (`epaint/src/text/text_layout_types.rs:505`) of a `LayoutJob` section. The counterpart of
/// iced's `to_iced_weight` (spec §4.7). Built with the infallible `Tag::new(b"wght")` (spec §8.3).
#[must_use]
pub fn weight_coords(css_weight: u16) -> VariationCoords {
    // `Tag::new` is the infallible `const fn` (§8.3); the `[u8; 4]` / `&str` `IntoTag` impls
    // `expect` and are never used.
    VariationCoords::new([(Tag::new(b"wght"), f32::from(css_weight))])
}

/// The faces epaint draws `ctx`'s text in `family` in, in a `FontDefinitions` of their own that
/// binds `family` alone, for the measures of this module ([`bounding_width`], [`advance_width`]
/// and the others), which read a family's faces from definitions: the chain of `ctx`'s
/// `FontDefinitions`, then the faces this crate's font provider hands a family an atlas named
/// (`ThemeFonts`), as epaint builds a family's chain, the configured fonts first and then each
/// provider's (`epaint-0.38.0/src/text/family.rs`, `Family::new`). A family an atlas named is
/// in no `FontDefinitions`, so the `Context`'s definitions alone reach none of its faces. `None`
/// where neither has a face for `family`. Not to be called inside `Context::fonts`, nor inside
/// the install plugin's hooks.
#[must_use]
pub fn family_definitions(ctx: &egui::Context, family: &FontFamily) -> Option<FontDefinitions> {
    let mut one = ctx.fonts(|f| {
        let defs = f.definitions();
        let mut one = FontDefinitions::empty();
        let mut names = Vec::new();
        for name in defs.families.get(family).into_iter().flatten() {
            if let Some(data) = defs.font_data.get(name) {
                one.font_data.insert(name.clone(), Arc::clone(data));
                names.push(name.clone());
            }
        }
        one.families.insert(family.clone(), names);
        one
    });
    let provided = egui::epaint::text::FontProvider::fonts_for_family(&ThemeFonts::of(ctx), family);
    for insert in provided {
        if one.font_data.contains_key(&insert.name) {
            continue;
        }
        one.families
            .entry(family.clone())
            .or_default()
            .push(insert.name.clone());
        one.font_data.insert(insert.name, Arc::new(insert.data));
    }
    one.families
        .get(family)
        .is_some_and(|names| !names.is_empty())
        .then_some(one)
}

/// egui's row height for the head face of `defs`' `Proportional` chain at `size` points,
/// computed as epaint computes it (spec §6.15): the face's unscaled metrics at the default
/// variation location (`epaint/src/text/font.rs:397-400`), scaled by
/// `size · tweak.scale / units_per_em` (`:561`, `:215-218`); ascent, descent and line gap each
/// rounded with `round_ui` (`:563-565`) and summed (`:587`). epaint measures a family by the
/// first face of its chain (`:697-702`, `epaint/src/text/fonts.rs:865-875`). `None` for an
/// empty chain, a face epaint cannot parse, or a row that is not finite and positive (a zero
/// `units_per_em`, which spec §8.2 drops before it gets here; kept for totality).
pub(crate) fn body_row_height(defs: &egui::FontDefinitions, size: f32) -> Option<f32> {
    row_height_of(proportional_head(defs)?, size)
}

/// The head face of `defs`' `Proportional` chain.
fn proportional_head(defs: &egui::FontDefinitions) -> Option<&FontData> {
    let name = defs
        .families
        .get(&egui::FontFamily::Proportional)?
        .first()?;
    defs.font_data.get(name).map(|data| &**data)
}

/// [`body_row_height`] of the face `data` at `size` points.
fn row_height_of(data: &FontData, size: f32) -> Option<f32> {
    use egui::emath::GuiRounding as _;
    use skrifa::MetadataProvider as _;

    let face = skrifa::FontRef::from_index(data.bytes(), data.index).ok()?;
    let m = face.metrics(
        skrifa::instance::Size::unscaled(),
        skrifa::instance::LocationRef::default(),
    );
    let k = size * data.tweak.scale / f32::from(m.units_per_em);
    let row = (m.ascent * k).round_ui() - (m.descent * k).round_ui() + (m.leading * k).round_ui();
    (row.is_finite() && row > 0.0).then_some(row)
}

/// One extent, the width or the height, of the largest glyph of a set of faces (M7-04), the
/// maximum over the faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlyphExtent {
    /// In em of the font size: per face, times its `FontTweak::scale`, since epaint draws a
    /// glyph at `font_size × tweak.scale × pixels_per_point` (`epaint/src/text/font.rs:567`).
    pub(crate) em: f32,
    /// In em of the face's own pixels per em, without `FontTweak::scale`: what a whole pixel
    /// more per em, as TrueType hinting can round to, adds to the glyph's extent.
    pub(crate) unscaled_em: f32,
}

impl GlyphExtent {
    /// The larger of `self` and `other`, each field by itself.
    fn max(self, other: Self) -> Self {
        Self {
            em: self.em.max(other.em),
            unscaled_em: self.unscaled_em.max(other.unscaled_em),
        }
    }
}

/// The width of the widest glyph and the height of the tallest of a set of faces (M7-04, the
/// egui part of the 0.8.3 spec, E1), which need not be one glyph or one face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LargestGlyph {
    pub(crate) width: GlyphExtent,
    pub(crate) height: GlyphExtent,
}

/// The largest glyph any face of `defs` can draw (M7-04): the maximum over the faces of
/// [`face_largest_glyph`]. A face that does not parse or gives no finite positive width and
/// height is passed over; `None` when no face gives them.
#[cfg(test)]
pub(crate) fn largest_glyph(defs: &egui::FontDefinitions) -> Option<LargestGlyph> {
    largest_glyph_of(defs, &FontNames::default())
}

/// `largest_glyph` over the faces of `defs` and those `names` hands the provider (the 0.8.3
/// spec, E2: the cap covers every face a text can be drawn in).
pub(crate) fn largest_glyph_of(
    defs: &egui::FontDefinitions,
    names: &FontNames,
) -> Option<LargestGlyph> {
    let named = names
        .chains()
        .iter()
        .flat_map(|(_, faces)| faces.iter().map(|face| &face.data));
    defs.font_data
        .values()
        .map(|data| &**data)
        .chain(named)
        .filter_map(face_largest_glyph)
        .reduce(|a, b| LargestGlyph {
            width: a.width.max(b.width),
            height: a.height.max(b.height),
        })
}

/// A face's identity for [`largest_glyph_memo`]: its file's length, its index in a
/// collection, its table directory — each table's tag, checksum and length
/// (`read-fonts-0.41.0/generated/font.rs:162-171`), the checksum computed over the table's
/// bytes — and the normalised coordinates of the location it is drawn at. By content, not by
/// address: one face's file in two buffers, such as a [`FontBytes::Static`] and a
/// [`FontBytes::Shared`] copy of it, is one entry. The checksums are the
/// file's own statement, trusted as its `head` box is for a static face; reading them costs
/// one pass over the directory where hashing the bytes would read the whole file.
#[derive(Clone, PartialEq, Eq, Hash)]
struct LargestGlyphKey {
    len: usize,
    index: u32,
    tables: Vec<(skrifa::Tag, u32, u32)>,
    location: Vec<i16>,
}

/// The process-wide memo of the outline-bound faces' largest glyph, `[width, height]` in font
/// units: `compute` runs once per [`LargestGlyphKey`], as native-theme loads its font database once per process
/// (`native-theme/src/fonts.rs:158-165`). It is never evicted: it grows by one entry per face
/// and location the process builds an atlas with — nothing for a fixed set of themes after
/// each one's first build, but without bound under a font picker or a continuous weight
/// control. An entry holds no font bytes; its key is 12 bytes per table of the face's
/// directory (a few dozen tables) and 2 per variation axis, a few hundred bytes in all. A
/// poisoned lock is recovered: the map holds plain values, written whole.
fn largest_glyph_memo(
    key: LargestGlyphKey,
    compute: impl FnOnce() -> Option<[f32; 2]>,
) -> Option<[f32; 2]> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock, PoisonError};
    static MEMO: OnceLock<Mutex<HashMap<LargestGlyphKey, Option<[f32; 2]>>>> = OnceLock::new();
    let memo = MEMO.get_or_init(Mutex::default);
    if let Some(size) = memo
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
    {
        return *size;
    }
    let size = compute();
    memo.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key, size);
    size
}

/// One face's largest glyph, the width of its widest and the height of its tallest. Parsed as
/// [`body_row_height`] parses its face.
///
/// * A face with `gvar`, `CFF` or `CFF2` — the faces whose outlines skrifa itself draws for a
///   glyph's bounds (`skrifa-0.44.0/src/metrics.rs:352-356`): [`largest_control_box`] of all its
///   glyphs at the location the face is drawn at, its `FontTweak::coords` through
///   `AxisCollection::location`, as epaint forms it (`epaint/src/text/font.rs:574-578`). A
///   `gvar` face's `head` box bounds its default instance only, and a CFF outline's control
///   box need not lie inside `head`'s. Every glyph is drawn once for this, so the size is
///   kept for the process per face content and location ([`largest_glyph_memo`]). The first
///   build with a face pays for every glyph: measured on the maintainer's Linux host in a
///   release build, about 2 ms for Adwaita Sans (2 937 glyphs, `gvar`), 60 ms for Source Han
///   Sans JP (17 944, `CFF`) and 0.3 s for Noto Sans CJK SC (65 535, `CFF`), at a load average
///   of 52; a CJK desktop's system face costs that once per process, face and weight.
/// * Any other face — static TrueType, and a TrueType face with `fvar` but no `gvar`, whose
///   outlines do not vary: its `head` box, skrifa's `Metrics::bounds`
///   (`skrifa-0.44.0/src/metrics.rs:72-102`, read from `head` at `:116-122`), which the
///   OpenType `head` table defines over all glyph bounding boxes.
fn face_largest_glyph(data: &FontData) -> Option<LargestGlyph> {
    use skrifa::MetadataProvider as _;
    use skrifa::raw::TableProvider as _;

    let face = skrifa::FontRef::from_index(data.bytes(), data.index).ok()?;
    let metrics = face.metrics(
        skrifa::instance::Size::unscaled(),
        skrifa::instance::LocationRef::default(),
    );
    let outline_bound = face.gvar().is_ok() || face.cff().is_ok() || face.cff2().is_ok();
    let [width, height] = if outline_bound {
        let location = drawn_location(&face, data);
        let key = LargestGlyphKey {
            len: data.bytes().len(),
            index: data.index,
            tables: face
                .table_directory
                .table_records()
                .iter()
                .map(|t| (t.tag(), t.checksum(), t.length()))
                .collect(),
            location: location.coords().iter().map(|c| c.to_bits()).collect(),
        };
        largest_glyph_memo(key, || {
            let outlines = face.outline_glyphs();
            largest_control_box(outlines.iter().map(|(_, glyph)| glyph), &location)
        })?
    } else {
        let bounds = metrics.bounds?;
        [bounds.x_max - bounds.x_min, bounds.y_max - bounds.y_min]
    };
    let extent = |units: f32| {
        let unscaled_em = units / f32::from(metrics.units_per_em);
        let em = unscaled_em * data.tweak.scale;
        (unscaled_em.is_finite() && unscaled_em > 0.0 && em.is_finite() && em > 0.0)
            .then_some(GlyphExtent { em, unscaled_em })
    };
    Some(LargestGlyph {
        width: extent(width)?,
        height: extent(height)?,
    })
}

/// The variation location epaint draws `data`'s face at: its `FontTweak::coords` through
/// `AxisCollection::location` (`epaint/src/text/font.rs:574-578`), before a run's own
/// `TextFormat::coords`.
fn drawn_location(face: &skrifa::FontRef<'_>, data: &FontData) -> skrifa::instance::Location {
    use skrifa::MetadataProvider as _;
    face.axes().location(data.tweak.coords.as_ref())
}

/// The largest width and the largest height of `glyphs`' control boxes, `[width, height]` in
/// font units, each outline drawn unhinted at `location` into skrifa's `ControlBoundsPen` —
/// the box epaint measures (`epaint-0.38.0/src/text/font_face.rs:147`) and the one skrifa's
/// own `GlyphMetrics::bounds` takes for such a face (`skrifa-0.44.0/src/metrics.rs:384-393`),
/// from one outline collection rather than one per glyph. A glyph that fails to draw or draws
/// nothing is passed over.
pub(crate) fn largest_control_box<'a>(
    glyphs: impl IntoIterator<Item = skrifa::outline::OutlineGlyph<'a>>,
    location: &skrifa::instance::Location,
) -> Option<[f32; 2]> {
    glyphs
        .into_iter()
        .filter_map(|glyph| {
            let mut pen = skrifa::outline::pen::ControlBoundsPen::new();
            let settings = skrifa::outline::DrawSettings::unhinted(
                skrifa::instance::Size::unscaled(),
                location,
            );
            glyph.draw(settings, &mut pen).ok()?;
            let bounds = pen.bounding_box()?;
            Some([bounds.x_max - bounds.x_min, bounds.y_max - bounds.y_min])
        })
        .reduce(|[w, h], [x, y]| [w.max(x), h.max(y)])
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use crate::install_tests::pass;

    /// §6.15, T5's oracle: for egui's own faces the recomputation equals egui's `row_height`
    /// (`epaint/src/text/fonts.rs:865-875`) bit for bit. Fonts exist only after the first
    /// pass (`egui/src/context.rs:1114-1122`).
    #[test]
    fn body_row_height_is_egui_row_height_for_the_default_faces() {
        let ctx = egui::Context::default();
        let _ = pass(&ctx, egui::RawInput::default(), |_ui| {}); // fonts exist after one pass; `pass` clears its texture delta
        let defs = egui::FontDefinitions::default();
        for size in [9.0_f32, 13.0, 18.0, 26.0, 11.5] {
            let want = ctx.fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
            assert_eq!(body_row_height(&defs, size), Some(want), "size {size}");
        }
        assert_eq!(body_row_height(&egui::FontDefinitions::empty(), 13.0), None);
    }

    /// M7-04, E1: for egui's default faces, all static TrueType, the largest glyph is the
    /// widest and the tallest `head` box, read here from the table itself
    /// (`skrifa::raw::tables::head`), over `unitsPerEm`, and times the face's
    /// `FontTweak::scale` for `em`; a definitions with no face, or with bytes that do not parse,
    /// has none.
    #[test]
    fn largest_glyph_of_static_faces_is_the_largest_head_box() {
        use skrifa::raw::TableProvider as _;
        let defs = egui::FontDefinitions::default();
        let zero = GlyphExtent {
            em: 0.0,
            unscaled_em: 0.0,
        };
        let (mut width, mut height) = (zero, zero);
        for data in defs.font_data.values() {
            let parsed = skrifa::FontRef::from_index(data.bytes(), data.index);
            assert!(parsed.is_ok(), "egui's own face parses");
            let Ok(face) = parsed else { continue };
            assert!(face.fvar().is_err() && face.cff().is_err() && face.cff2().is_err());
            let head = face.head().unwrap();
            let upem = f32::from(head.units_per_em());
            let w = f32::from(head.x_max() - head.x_min()) / upem;
            let h = f32::from(head.y_max() - head.y_min()) / upem;
            width.unscaled_em = width.unscaled_em.max(w);
            width.em = width.em.max(w * data.tweak.scale);
            height.unscaled_em = height.unscaled_em.max(h);
            height.em = height.em.max(h * data.tweak.scale);
        }
        assert!(width.em > 0.0 && height.em > 0.0);
        assert_eq!(largest_glyph(&defs), Some(LargestGlyph { width, height }));
        assert_eq!(largest_glyph(&egui::FontDefinitions::empty()), None);
        let mut garbage = egui::FontDefinitions::empty();
        garbage.font_data.insert(
            "garbage".to_owned(),
            Arc::new(egui::FontData::from_static(b"garbage")),
        );
        assert_eq!(largest_glyph(&garbage), None);
    }

    /// M7-04, E1: a `gvar`, `CFF` or `CFF2` face's largest glyph is the widest and the
    /// tallest control box of its own outlines at the location it is drawn at, recomputed here
    /// with a pen of the test's own over every glyph's unhinted outline (`OutlineGlyph::draw`).
    /// Over the system faces the platform presets select (feature `system-fonts`), each at its
    /// plan's weight and at `wght` 100 and 900.
    ///
    /// That the location is applied is checked on `W`: `drawn_location` must be the location
    /// asked for, and `largest_control_box` of `W` there must equal the test's own box at that
    /// location; where the test's own widths at 100 and 900 differ, so must the production
    /// ones. Only a face whose `W` changes width with weight discriminates (a monospace face
    /// need not); on this host Adwaita Sans does, while its widest glyph (2.458 em) is the same
    /// at every weight. A host with no such face checks only the equalities and says so.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn largest_glyph_of_outline_bound_faces_is_the_largest_control_box_at_its_location()
    -> Result<(), Box<dyn std::error::Error>> {
        use native_theme::{Preset, Theme, ThemeContext};
        use skrifa::MetadataProvider as _;
        use skrifa::raw::TableProvider as _;
        /// The least and the largest `x` and `y` drawn, `[x_min, x_max, y_min, y_max]`.
        #[derive(Default)]
        struct BoxPen(Option<[f32; 4]>);
        impl BoxPen {
            fn at(&mut self, x: f32, y: f32) {
                let [x0, x1, y0, y1] = self.0.unwrap_or([x, x, y, y]);
                self.0 = Some([x0.min(x), x1.max(x), y0.min(y), y1.max(y)]);
            }
        }
        impl skrifa::outline::OutlinePen for BoxPen {
            fn move_to(&mut self, x: f32, y: f32) {
                self.at(x, y);
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.at(x, y);
            }
            fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
                self.at(cx, cy);
                self.at(x, y);
            }
            fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
                self.at(cx0, cy0);
                self.at(cx1, cy1);
                self.at(x, y);
            }
            fn close(&mut self) {}
        }
        /// The test's own `[width, height]` of `glyph` at `location`.
        fn own_box(
            glyph: &skrifa::outline::OutlineGlyph<'_>,
            location: &skrifa::instance::Location,
        ) -> Option<[f32; 2]> {
            let mut pen = BoxPen::default();
            let settings = skrifa::outline::DrawSettings::unhinted(
                skrifa::instance::Size::unscaled(),
                location,
            );
            glyph.draw(settings, &mut pen).ok()?;
            pen.0.map(|[x0, x1, y0, y1]| [x1 - x0, y1 - y0])
        }
        let (mut checked, mut discriminating) = (0, 0);
        for preset in [
            Preset::Adwaita,
            Preset::KdeBreeze,
            Preset::Windows11,
            Preset::MacosTahoe,
        ] {
            let key = preset.as_str();
            let t = Theme::preset(preset).resolve(&ThemeContext::light());
            let (defs, _) = crate::font_definitions(&t, &crate::font_plan_from_system(&t));
            for (name, plan_data) in &defs.font_data {
                let parsed = skrifa::FontRef::from_index(plan_data.bytes(), plan_data.index);
                assert!(parsed.is_ok(), "{name}: the plan's face parses");
                let Ok(face) = parsed else { continue };
                if face.gvar().is_err() && face.cff().is_err() && face.cff2().is_err() {
                    continue;
                }
                let outlines = face.outline_glyphs();
                let upem = f32::from(face.head().unwrap().units_per_em());
                let at = |wght: Option<f32>| {
                    let mut data = egui::FontData::clone(plan_data);
                    if let Some(w) = wght {
                        data.tweak.coords = VariationCoords::new([(Tag::new(b"wght"), w)]);
                    }
                    data
                };
                for wght in [None, Some(100.0), Some(900.0)] {
                    let data = at(wght);
                    let location = drawn_location(&face, &data);
                    let [width, height] = outlines
                        .iter()
                        .filter_map(|(_, glyph)| own_box(&glyph, &location))
                        .fold([0.0_f32; 2], |[w, h], [x, y]| [w.max(x), h.max(y)]);
                    let got = face_largest_glyph(&data).ok_or("the face's largest glyph")?;
                    for (extent, want) in [(got.width, width), (got.height, height)] {
                        assert_eq!(extent.unscaled_em, want / upem, "{key} {name} {wght:?}");
                        assert_eq!(
                            extent.em,
                            want / upem * data.tweak.scale,
                            "{key} {name} {wght:?}"
                        );
                    }
                    println!(
                        "largest glyph: {key} {name}: {} em wide, {} em tall at {:?}",
                        got.width.unscaled_em,
                        got.height.unscaled_em,
                        data.tweak.coords.as_ref()
                    );
                }
                checked += 1;
                if !face
                    .axes()
                    .iter()
                    .any(|axis| axis.tag() == Tag::new(b"wght"))
                {
                    continue;
                }
                let w = outlines.get(face.charmap().map('W').unwrap()).unwrap();
                let mut own = Vec::new();
                let mut production = Vec::new();
                for wght in [100.0, 900.0] {
                    let location = drawn_location(&face, &at(Some(wght)));
                    let asked = face.axes().location([(Tag::new(b"wght"), wght)]);
                    assert_eq!(location.coords(), asked.coords(), "{key} {name} {wght}");
                    own.push(own_box(&w, &asked).ok_or("the test's own box of W")?);
                    production
                        .push(largest_control_box([w.clone()], &location).ok_or("the box of W")?);
                }
                assert_eq!(production, own, "{key} {name}");
                if own.first() != own.last() {
                    assert_ne!(production.first(), production.last(), "{key} {name}");
                    discriminating += 1;
                }
            }
        }
        println!(
            "largest glyph: {checked} outline-bound faces checked, {discriminating} with a `W` that changes width with weight"
        );
        Ok(())
    }

    /// `weight_coords` is the `wght` axis at the CSS weight, built independently here.
    #[test]
    fn weight_coords_is_the_wght_axis_at_the_weight() {
        for (weight, value) in [(100_u16, 100.0), (400, 400.0), (900, 900.0)] {
            assert_eq!(
                weight_coords(weight),
                VariationCoords::new([(Tag::new(b"wght"), value)]),
                "{weight}"
            );
        }
    }

    /// T6 (a): `supports_weight_axis` is `false` for garbage bytes and for a static face,
    /// without panicking — `FontData::variation_axes` (`epaint/src/text/fonts.rs:153-173`)
    /// answers an empty list for both.
    #[test]
    fn supports_weight_axis_is_false_for_garbage_and_static_faces() {
        assert!(!supports_weight_axis(&egui::FontData::from_static(
            b"garbage"
        )));
        let defs = egui::FontDefinitions::default();
        assert!(!supports_weight_axis(defs.font_data.get("Hack").unwrap()));
    }

    #[cfg(feature = "system-fonts")]
    fn runner_themes() -> Result<Vec<(String, native_theme::ResolvedTheme)>, String> {
        use native_theme::{Preset, Scheme, Theme, ThemeContext};
        let mut themes = Vec::new();
        // The reader's path: the live theme, both schemes, in the desktop's own context. On
        // Linux it is never an error: a desktop with no reader is the `adwaita` preset alone
        // (`Theme::from_system`, 0.7.2's `linux_fallback`). Off Linux a build without a
        // reader feature has none, and the run says so.
        match Theme::from_system() {
            Ok(sys) => {
                for scheme in [Scheme::Light, Scheme::Dark] {
                    let ctx = sys.context().clone().with_scheme(scheme);
                    themes.push((format!("system {scheme:?}"), sys.resolve(&ctx)));
                }
            }
            Err(e) if !cfg!(target_os = "linux") => {
                eprintln!("no OS theme ({e}): the reader's path is not checked");
            }
            Err(e) => return Err(format!("Linux falls back to the platform preset: {e}")),
        }
        // The platform's bundled preset, the running version's generation's, both schemes.
        let preset = Preset::detect();
        for scheme in [Scheme::Light, Scheme::Dark] {
            let t = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
            themes.push((format!("{} {scheme:?}", preset.as_str()), t));
        }
        Ok(themes)
    }

    /// The names the readers and the presets give resolve — by name through fontdb, and on
    /// macOS for the system UI font by file through Core Text (§8.2). `typography.body`'s family is
    /// asserted on both platforms and `typography.monospace`'s on Windows; macOS's "SF Mono" is
    /// printed, not asserted (§8.8, §15). On macOS it also prints the faces the system UI
    /// font's file holds and the family each records (§15's collection question).
    #[cfg(feature = "system-fonts")]
    #[test]
    #[ignore = "runs on the macOS and Windows screenshot runners (`.github/workflows/screenshots.yml`)"]
    fn system_faces_resolve() -> Result<(), Box<dyn std::error::Error>> {
        use std::sync::Arc;
        for (label, t) in runner_themes()? {
            let plan = crate::font_plan_from_system(&t);
            let (_, notes) = crate::font_definitions(&t, &plan);
            let unavailable: Vec<Arc<str>> = notes
                .iter()
                .filter_map(|n| match n {
                    Note::FontFamilyUnavailable { family, .. } => Some(Arc::clone(family)),
                    _ => None,
                })
                .collect();
            let sans = &t.typography.body.family;
            let mono = &t.typography.monospace.family;
            assert!(
                !unavailable.iter().any(|f| f == sans),
                "{label}: {sans:?} has no system face; notes: {notes:?}"
            );
            let mono_resolves = !unavailable.iter().any(|f| f == mono);
            if cfg!(target_os = "windows") {
                assert!(
                    mono_resolves,
                    "{label}: {mono:?} has no system face; notes: {notes:?}"
                );
            } else {
                println!(
                    "system_faces_resolve: {label}: mono family {mono:?} resolves: {mono_resolves}"
                );
            }
            #[cfg(target_os = "macos")]
            if let Some(face) = native_theme::fonts::system_face(
                sans,
                t.typography.body.weight,
                match t.typography.body.style {
                    native_theme::FontStyle::Italic => FontStyle::Italic,
                    native_theme::FontStyle::Oblique => FontStyle::Oblique,
                    native_theme::FontStyle::Normal => FontStyle::Normal,
                    other => {
                        return Err(
                            format!("{label}: a slant egui has no face for: {other:?}").into()
                        );
                    }
                },
            ) {
                // skrifa's re-export of read-fonts: `FileRef` tells a collection from a single
                // face (read-fonts 0.41.0 `src/lib.rs` lines 224–233), `CollectionRef::len` and
                // `get` (lines 271, 281) walk it, and the family is name id 1 (skrifa 0.44.0
                // `src/lib.rs` line 29, `src/provider.rs` line 30).
                use skrifa::MetadataProvider as _;
                use skrifa::raw::FileRef;
                use skrifa::string::StringId;
                let family_of = |f: &skrifa::FontRef<'_>| {
                    f.localized_strings(StringId::FAMILY_NAME)
                        .english_or_first()
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                };
                match FileRef::new(&face.data) {
                    Ok(FileRef::Collection(c)) => {
                        println!(
                            "system_faces_resolve: {label}: {sans:?} is a collection of {} faces (chosen index {})",
                            c.len(),
                            face.index
                        );
                        for i in 0..c.len() {
                            if let Ok(f) = c.get(i) {
                                println!("  face {i}: family {:?}", family_of(&f));
                            }
                        }
                    }
                    Ok(FileRef::Font(f)) => {
                        println!(
                            "system_faces_resolve: {label}: {sans:?} is a single face, family {:?}",
                            family_of(&f)
                        );
                    }
                    Err(e) => println!(
                        "system_faces_resolve: {label}: {sans:?}: the file did not parse: {e}"
                    ),
                }
            }
        }
        Ok(())
    }

    /// §6.15's `want − row` with the platform's own Body face, printed, and the atlas's built
    /// `extra_text_line_spacing` asserted equal to T5's value for that face.
    #[cfg(feature = "system-fonts")]
    #[test]
    #[ignore = "runs on the macOS and Windows screenshot runners (`.github/workflows/screenshots.yml`)"]
    fn system_line_spacing() -> Result<(), Box<dyn std::error::Error>> {
        use egui::{FontId, TextStyle};
        for (label, t) in runner_themes()? {
            let plan = crate::font_plan_from_system(&t);
            let (defs, _) = crate::font_definitions(&t, &plan);
            let atlas = crate::ThemeAtlas::builder(&t, &t, &t, &t)
                .fonts(plan)
                .build()?;
            let ctx = egui::Context::default();
            ctx.set_fonts(defs);
            let _ = pass(&ctx, egui::RawInput::default(), |_| {});
            let base = &atlas.scheme(egui::Theme::Light).base;
            let size = base.text_styles.get(&TextStyle::Body).unwrap().size;
            let row = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(size)));
            let want = t.typography.line_height_multiplier * size;
            println!(
                "system_line_spacing: {label}: size {size}, row {row}, want - row = {}",
                want - row
            );
            assert_eq!(
                base.spacing.extra_text_line_spacing,
                crate::convert::clamp_length(want - row),
                "{label}"
            );
        }
        Ok(())
    }
}
