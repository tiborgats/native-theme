//! The atlas handle, its builder and its diagnostics (spec §4.2, §4.3): `Note`, `ThemeAtlas`,
//! `AtlasInner`, `SchemeStyles`, `Builder`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use native_theme::{LayoutMetrics, ListInteraction, ResolvedTheme, Scheme};

use crate::fonts::FontPlan;
use crate::style::base::sanitised_size;
use crate::style::{SchemeInput, Sources, compile_from, egui_preset};
use crate::{AccessibilityPreferences, IconSet, Role, RoleVariant, Surface};

/// A non-fatal observation made while compiling a [`ThemeAtlas`]. Eight variants.
///
/// `#[non_exhaustive]` on the *enum* keeps adding a variant non-breaking; it does **not**
/// protect a variant's payload, which stays exhaustively patternable downstream (verified with
/// a two-crate probe on rustc 1.97.1). Since the diagnostics channel is the surface most
/// likely to be enriched, each struct variant carries its own `#[non_exhaustive]`, so a
/// downstream `match` must spell `{ path, .. }` and adding a field stays additive.
/// [`Surface::Panel`] and both [`fonts::FontBytes`](crate::fonts::FontBytes) tuple variants are deliberately left
/// exhaustive: `#[non_exhaustive]` on a *tuple* variant makes it unconstructible outside this
/// crate (`E0603`, verified), and constructing them is the documented call shape.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Note {
    /// A theme value was non-finite, or a text size not a positive normal `f32`, and was
    /// replaced by the documented fallback.
    /// `path` is the native-theme field path, e.g. `"button.body(NONE).corners"`.
    #[non_exhaustive]
    ValueSanitised {
        /// The native-theme leaf path whose value was replaced (spec §7.2: the leaf, never the egui sink).
        path: &'static str,
    },
    /// A length saturated at the bound of an epaint integer field this crate writes from theme
    /// data: an `i8` side of `epaint::Margin`, or an `i8` offset or a `u8` blur or spread of
    /// `epaint::Shadow`, which the 0.8.0 model's stated shadow geometry reaches
    /// (`style::base::DropShadow`). **Real data loss.** `u8` saturation of corner radii is
    /// benign and is deliberately **not** reported; see spec §7.2.
    #[non_exhaustive]
    ValueSaturated {
        /// The native-theme leaf path whose length saturated.
        path: &'static str,
    },
    /// The theme asked for a font family for which the plan holds no bytes — or, from
    /// `font_plan_from_system`, which the OS has no face of under that name (compared
    /// case-insensitively, spec §8.2).
    /// From `font_plan_from_system`, the family the platform draws in its place —
    /// `native_theme::fonts::substitute_family_cached`, fontconfig's best match on Linux, the
    /// system's own font on macOS and, with the `native` feature, on Windows, asked once per
    /// family per process — is drawn instead where the OS has a face of it, and named in
    /// `substitute`; otherwise egui's own face stays in that family's place.
    #[non_exhaustive]
    FontFamilyUnavailable {
        /// The family the theme asked for.
        family: std::sync::Arc<str>,
        /// The family drawn in its place, as fontdb records the face drawn
        /// (`native_theme::fonts::SystemFace::family`); `None` where egui's own face stays.
        substitute: Option<std::sync::Arc<str>>,
    },
    /// The face chosen for a family has no `wght` axis — `FontData::variation_axes()`
    /// (`epaint/src/text/fonts.rs:153-173`) reports none — and either its own weight differs
    /// from the one the theme asked for, or it was registered with
    /// [`fonts::FontPlan::variable_face`](crate::fonts::FontPlan::variable_face). The face renders at its own weight (spec §8.2).
    #[non_exhaustive]
    FontWeightAxisUnsupported {
        /// The family the face was chosen for.
        family: std::sync::Arc<str>,
    },
    /// A native colour with alpha `0` was written, as given, to a `WidgetVisuals::bg_fill`,
    /// which egui documents as "Must never be `Color32::TRANSPARENT`"
    /// (`egui/src/style.rs:1292-1294`). Nothing is substituted — a substitute would be a
    /// colour no platform stated — so the widget paints no background in that state (spec §6.4).
    #[non_exhaustive]
    TransparentFill {
        /// The native-theme leaf path of the colour with alpha `0`.
        path: &'static str,
    },
    /// A registered face's bytes failed the parse epaint makes when it loads a face —
    /// `skrifa::FontRef::from_index(data, index)`, the only fallible step of epaint's
    /// `FontFace::new` (`epaint/src/text/font.rs:386-388`), whose failure epaint turns into a
    /// panic in release builds too (`epaint/src/text/fonts.rs:990`) — or they parsed with a zero
    /// `unitsPerEm`, which epaint divides by (spec §8.2). The face was dropped and
    /// the family falls back to the next face in its chain, egui's own if no other. `family`
    /// is the name the face was registered under.
    #[non_exhaustive]
    FontDataInvalid {
        /// The family name the face was registered under.
        family: std::sync::Arc<str>,
    },
    /// A 0.8.0 theme states a value in a form egui cannot draw, and egui's own stays in its
    /// place (0.8.0 spec §10, rule 2): corners whose radii differ corner by corner, or concentric
    /// ones (egui rounds a widget by one radius, [`crate::radius_of`]), or a stroke
    /// stated per side that `Stroke::prevailing` does not reduce (egui strokes a widget by one
    /// `egui::Stroke`). A whole-theme failure,
    /// such as a focus indicator that is not a ring, is [`crate::Unmapped`] instead.
    #[non_exhaustive]
    Unmapped {
        /// The value's home in the 0.8.0 model, as [`crate::Unmapped`] names it
        /// (`"button.body(NONE).corners"`).
        path: &'static str,
    },
    /// Two parts whose frames egui's own widgets draw lie on different paths (their stated
    /// stroke insets or corners differ), but the atlas wrote both frames with one line width,
    /// one corner radius, one line colour and one fill. Below scale 1, where the theme states
    /// `layout.raster_rule` `QtRaster`, the install plugin names a frame's part by its line, and
    /// by its fill where the line is shared, to lay its line on the part's stated path; it cannot
    /// tell these two apart, so a frame drawn with them keeps egui's place, its line half its
    /// width inside the box and egui's whole radius. At every scale the same holds of two frames
    /// whose parts differ in what the plugin draws of a box in egui's place (a linear gradient, a
    /// continuous corner, sides of their own, [`part_box`](crate::part_box())): a frame drawn
    /// with them keeps egui's rectangle.
    #[non_exhaustive]
    FramePathShared {
        /// The homes of the two parts, as `"menu.item"` and `"combo_box.item"`.
        parts: [&'static str; 2],
    },
    /// A value the theme's reader did not read (`None` in the resolved theme) that a line the
    /// crate lays depends on, laid as its documentation states in its place:
    /// `typography.rendering.hinting` where the theme lays a mnemonic's line as KDE's Qt does
    /// (`typography.mnemonic_line` `QtBand`), the line then laid under the light functions'
    /// metrics ([`fonts::mnemonic_line`](crate::fonts::mnemonic_line) says why); and the colour
    /// of a menu bar's title at rest or disabled where the theme leaves it unstated, a Header
    /// text the reader could not read or a theme that states none, the title then drawn in the
    /// menu rows' resting text
    /// ([`widgets::menu_bar_title_unmapped`](crate::widgets::menu_bar_title_unmapped) says how).
    #[non_exhaustive]
    Unread {
        /// The value's home in the 0.8.0 model (`"typography.rendering.hinting"`,
        /// `"menu_bar.item_label(NONE).color"`).
        path: &'static str,
    },
}

impl Note {
    /// [`Note::Unmapped`] at `path`, for a companion crate that draws a 0.8.0 theme's value
    /// beside the atlas and reports one it cannot draw on the same channel.
    #[must_use]
    pub const fn unmapped(path: &'static str) -> Self {
        Self::Unmapped { path }
    }
}

/// The builder's stored style patch (spec §4.3): a named type, because the spelled-out
/// `Option<Box<dyn Fn(&mut egui::Style) + 'a>>` is `clippy::type_complexity`.
pub(crate) type StylePatch<'a> = Box<dyn Fn(&mut egui::Style) + 'a>;

/// The focus ring of one scheme (spec §6.18): stroke and offset from `focus_ring.*`,
/// built by `plugin::build_focus_ring_from`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FocusRing {
    pub(crate) stroke: egui::Stroke,
    /// The distance of its inner edge above and below.
    pub(crate) offset: f32,
    /// The distance at the left and right, `offset` where the theme states no other.
    pub(crate) sides: f32,
    pub(crate) keyboard_only: bool,
    /// The second ring inside the first, where the theme states one.
    pub(crate) inner: Option<egui::Stroke>,
    /// The corners of the ring's inner edge where the theme states the ring's own, finite,
    /// laid on the ring at its draw (`plugin::ring_corners`); `None` keeps the widget's grown
    /// by the offset.
    pub(crate) corners: Option<crate::plugin::RingCorners>,
    /// The corners of the part that states a ring round the whole control, a check box's and a
    /// radio button's `container`: the ring then goes round the widget, its label included, not
    /// round its indicator, and where it has no corners of its own these grow by the offset.
    pub(crate) around: Option<crate::plugin::RingCorners>,
    /// How long, in seconds, the ring of a focus that followed a key stays after the last key
    /// press, where the theme states a time.
    pub(crate) timeout: Option<f64>,
    /// How far outside their place its outer and its inner edge begin as it comes, and where they
    /// go as it goes, each by the share of its opacity.
    pub(crate) travel: [f32; 2],
    /// How the ring comes; `None`: at once.
    pub(crate) motion: Option<crate::Motion>,
    /// How it goes; `None`: at once.
    pub(crate) exit: Option<crate::Motion>,
}

/// One colour scheme's compiled styles (spec §3.4).
pub(crate) struct SchemeStyles {
    pub(crate) base: Arc<egui::Style>,
    /// `cells[role.index()][variant.index()]`; a cell with no data of its own shares its
    /// `Normal` `Arc` (spec §3.4), and a `SelectedDisabled` one its `Disabled` `Arc`, but the
    /// toolbar's, whose fade may be another.
    pub(crate) cells: [[Arc<egui::Style>; 4]; 27],
    /// Each cell with its caret shown for an endless time (`caret::shown`), made when a pass
    /// first asks for it ([`SchemeStyles::cell_for`]).
    pub(crate) caret_cells: [[OnceLock<Arc<egui::Style>>; 4]; 27],
    /// `frames[surface.index()]`.
    pub(crate) frames: [egui::Frame; 13],
    /// Whether a panel framed by `frames[surface.index()]` shows no separator line
    /// (`style::frames::draws_bar_line`).
    pub(crate) bar_lines: [bool; 13],
    /// The ring the install plugin paints (spec §6.18); `None` for a zero or non-finite width or a
    /// non-finite offset, which paints no ring.
    pub(crate) focus_ring: Option<FocusRing>,
    /// `part_rings[role.index()][variant.index()]`: the ring the part a role's cell reads states
    /// of its own, which the install plugin paints in place of `focus_ring` round a widget in
    /// that cell's scope.
    pub(crate) part_rings: [[crate::plugin::PartRings; 4]; 27],
    /// The rings of an editable combo box's field ([`crate::ring_as_editable_combo_box`]):
    /// `combo_box.edit_focus` where the theme states it, else the plain combo box's part's
    /// (`part_rings`, `Role::ComboBox`, `Normal`), as the model's `ComboBox::edit_focus` says.
    pub(crate) edit_rings: crate::plugin::PartRings,
    /// The rings of its arrow alone, `combo_box.edit_arrow_focus`; `None` where the theme states
    /// none.
    pub(crate) edit_arrow_rings: Option<crate::plugin::PartRings>,
    /// The rings of a text area ([`crate::text_area_frame`]), `text_area.field`'s, in place of
    /// the single-line field's its `Role::Input` scope holds.
    pub(crate) area_rings: crate::plugin::PartRings,
    /// What [`ThemeAtlas::menu_bar_modifier`] writes over the `Role::Menu` cell.
    pub(crate) menu_bar: crate::style::roles::MenuBarTitles,
    /// The carrier of every frame and style of the scheme, and what the install plugin draws for
    /// each (`shadow::carrier`, the 0.8.3 spec's E10).
    pub(crate) carriers: crate::shadow::carrier::Carriers,
    /// The frames egui's own widgets draw from the scheme's styles, each by the width, corners
    /// and colour the atlas wrote, with its part's stated path, which the install plugin lays
    /// their thin lines on below scale 1 (`style::frame_paths`, audit 152); empty where the
    /// theme states no `layout.raster_rule` `QtRaster`.
    pub(crate) frame_paths: crate::pixels::FramePaths,
    /// The same frames whose parts state a linear gradient, continuous corners or sides of their
    /// own, which the install plugin draws in egui's rectangle's place (`style::frame_looks`);
    /// empty where none does.
    pub(crate) frame_looks: crate::style::frame_looks::FrameLooks,
}

impl SchemeStyles {
    /// The cell of a role in a variant. The indices are below 27 and 4 by construction
    /// (`ROLES`, `VARIANTS`); the base style is the fallback the lint-free `get` needs, never
    /// reached.
    pub(crate) fn cell(&self, role: Role, variant: RoleVariant) -> &Arc<egui::Style> {
        self.cells
            .get(role.index())
            .and_then(|row| row.get(variant.index()))
            .unwrap_or(&self.base)
    }

    /// The cell a scope of a role in a variant takes in the pass `ctx` runs: with its caret shown
    /// for an endless time while the blink of the window's focused text field is the install
    /// plugin's ([`crate::caret`]).
    pub(crate) fn cell_for(
        &self,
        ctx: &egui::Context,
        role: Role,
        variant: RoleVariant,
    ) -> Arc<egui::Style> {
        let cell = self.cell(role, variant);
        self.caret_cells
            .get(role.index())
            .and_then(|row| row.get(variant.index()))
            .filter(|_| crate::caret::held(ctx))
            .map_or_else(
                || Arc::clone(cell),
                |slot| Arc::clone(slot.get_or_init(|| crate::caret::shown(cell))),
            )
    }

    /// The rings of a role's part in a variant ([`SchemeStyles::part_rings`]); the indices are
    /// below 27 and 4 by construction, and the scheme's ring is the fallback the lint-free `get`
    /// needs, never reached.
    pub(crate) fn part_rings(&self, role: Role, variant: RoleVariant) -> crate::plugin::PartRings {
        self.part_rings
            .get(role.index())
            .and_then(|row| row.get(variant.index()))
            .copied()
            .unwrap_or_default()
    }

    /// The frame of a surface; the index is below 13 by construction (`SURFACES`), and
    /// egui's own preset over the base is the fallback the lint-free `get` needs.
    pub(crate) fn frame(&self, surface: Surface) -> egui::Frame {
        self.frames
            .get(surface.index())
            .copied()
            .unwrap_or_else(|| egui_preset(surface, &self.base))
    }

    /// Whether a panel framed by [`SchemeStyles::frame`]`(surface)` shows egui's separator line:
    /// not where the frame draws the bar's stated stroke itself, nor where the toolbar's scope
    /// holds the toolbar separator's line ([`SchemeStyles::bar_lines`]).
    pub(crate) fn separator_line(&self, surface: Surface) -> bool {
        !self
            .bar_lines
            .get(surface.index())
            .copied()
            .unwrap_or_default()
    }
}

/// What a `ThemeAtlas` holds (spec §4.2 names every field's type, which is what makes the handle
/// `Send + Sync`).
pub(crate) struct AtlasInner {
    pub(crate) name: String,
    pub(crate) light: Box<ResolvedTheme>,
    pub(crate) dark: Box<ResolvedTheme>,
    /// The themes for a window that is not active, light then dark.
    pub(crate) inactive: [Box<ResolvedTheme>; 2],
    /// The active window's styles, light then dark.
    pub(crate) schemes: [Arc<SchemeStyles>; 2],
    /// The styles of a window that is not active, light then dark: the active window's own
    /// `Arc` where its theme equals the active one but for its context (E9).
    pub(crate) inactive_schemes: [Arc<SchemeStyles>; 2],
    pub(crate) accessibility: AccessibilityPreferences,
    pub(crate) layout: LayoutMetrics,
    pub(crate) os_mode: Option<Scheme>,
    pub(crate) icon_set: IconSet,
    pub(crate) icon_theme: [Option<String>; 2],
    /// The definitions `install` sets (spec §10.3 step 1); `None` when no plan was given.
    pub(crate) fonts: Option<egui::FontDefinitions>,
    /// The families `install` hands the `Context`'s font provider (the 0.8.3 spec, E2): one
    /// for each text style of the four themes drawn in a face of its own; none without a plan.
    pub(crate) names: crate::fonts::FontNames,
    /// The largest glyph of the faces the atlas installs (`fonts::largest_glyph_of`): the
    /// plan's definitions, or `egui::FontDefinitions::default()` with no plan, and the faces of
    /// `names`; `None` when no face gives one.
    pub(crate) largest_glyph: Option<crate::fonts::LargestGlyph>,
    /// [`ThemeAtlas::text_size_cap`] as `f32` bits, `f32::INFINITY` until the install plugin
    /// derives it (M7-04).
    pub(crate) text_size_cap: AtomicU32,
    /// Whether the install plugin leaves egui's `InputOptions::max_click_duration` in force
    /// for the mouse too ([`Builder::keep_click_limit`]); set on a `ThemeWatcher`'s rebuilt
    /// atlas where the installed one has it.
    pub(crate) keep_click_limit: AtomicBool,
    pub(crate) notes: Vec<Note>,
}

impl AtlasInner {
    /// One scheme's styles: `schemes[0]` is `Light`, `schemes[1]` is `Dark`, as `build` stores them.
    pub(crate) fn scheme(&self, theme: egui::Theme) -> &SchemeStyles {
        match theme {
            egui::Theme::Light => &self.schemes[0],
            egui::Theme::Dark => &self.schemes[1],
        }
    }

    /// The theme one scheme was built from.
    pub(crate) fn source(&self, theme: egui::Theme) -> &ResolvedTheme {
        match theme {
            egui::Theme::Light => &self.light,
            egui::Theme::Dark => &self.dark,
        }
    }

    /// One scheme's styles for an active window, or for one that is not active.
    pub(crate) fn scheme_in(&self, theme: egui::Theme, active: bool) -> &SchemeStyles {
        match (theme, active) {
            (_, true) => self.scheme(theme),
            (egui::Theme::Light, false) => &self.inactive_schemes[0],
            (egui::Theme::Dark, false) => &self.inactive_schemes[1],
        }
    }

    /// The theme one scheme was built from, for an active window or for one that is not.
    pub(crate) fn source_in(&self, theme: egui::Theme, active: bool) -> &ResolvedTheme {
        match (theme, active) {
            (_, true) => self.source(theme),
            (egui::Theme::Light, false) => &self.inactive[0],
            (egui::Theme::Dark, false) => &self.inactive[1],
        }
    }
}

/// Every `TextStyle::Name` key of `from` that `into` lacks, with its font (spec §7.5).
fn missing_name_keys<'a>(
    from: &'a egui::Style,
    into: &egui::Style,
) -> Vec<(&'a egui::TextStyle, &'a egui::FontId)> {
    from.text_styles
        .iter()
        .filter(|(key, _)| {
            matches!(key, egui::TextStyle::Name(_)) && !into.text_styles.contains_key(*key)
        })
        .collect()
}

/// `into` with every `TextStyle::Name` key of `from` that it lacks (spec §7.5): `into`'s own `Arc`
/// when there is none — an application without named styles pays nothing — and a copy with
/// the keys inserted otherwise. The five stock keys always keep `into`'s values.
pub(crate) fn carry_name_keys(from: &egui::Style, into: &Arc<egui::Style>) -> Arc<egui::Style> {
    let missing = missing_name_keys(from, into);
    if missing.is_empty() {
        return Arc::clone(into);
    }
    let mut style = egui::Style::clone(into);
    for (key, font) in missing {
        style.text_styles.insert(key.clone(), font.clone());
    }
    Arc::new(style)
}

/// The `Context` data key under which [`ThemeAtlas::install`] publishes the atlas
/// (spec §10.3 step 3) and [`ThemeAtlas::from_ctx`] reads it back.
pub(crate) fn atlas_key() -> egui::Id {
    egui::Id::unique("native-theme-egui/atlas")
}

/// A complete egui theme compiled from native-theme data.
///
/// `Arc`-backed: cloning is one atomic increment, exactly like [`egui::Context`].
/// `Send + Sync + 'static`, so it can be built on a watcher thread and published into
/// [`egui::Context::data_mut`] (`egui/src/context.rs:1033`). This is the one load-bearing
/// auto-trait claim in the crate, so its ground is named: the atlas holds nothing but
/// `Arc<egui::Style>`, `egui::Frame`, [`Note`], [`AccessibilityPreferences`], four
/// [`ResolvedTheme`]s, its [`LayoutMetrics`], its name (`String`), the
/// OS [`Scheme`] (`Option`), the
/// [`IconSet`] and the icon-theme name per `egui::Theme` (`Option<String>` each) it carries, the
/// focus ring per `egui::Theme` (spec §6.18: an `Option` of an `egui::Stroke`, an `f32` offset
/// and a `bool`, whether it shows for keyboard focus only),
/// and the `egui::FontDefinitions` [`Builder::build`] made from its [`fonts::FontPlan`](crate::fonts::FontPlan) for
/// [`ThemeAtlas::install`] (none when no plan was given), which are `BTreeMap`s of `String`,
/// `FontFamily` (an `Arc<str>` in `Name`) and `Arc<FontData>`
/// (`epaint-0.37.0/src/text/font_definitions.rs:47-60`), a `FontData` being a `Blob`,
/// `Arc<dyn AsRef<[u8]> + Send + Sync>`, a `u32` and a `FontTweak` of plain values
/// (`epaint-0.37.0/src/text/font_data.rs:10-28`, `font_tweak.rs:6-62`) —
/// [`Builder::style_patch`]'s closure is applied at build and not kept; the largest glyph of
/// those faces (plain `f32`s) and the [`ThemeAtlas::text_size_cap`] the install plugin
/// derives from it (an `AtomicU32`, shared by every clone); whether the install plugin keeps
/// egui's click limit ([`Builder::keep_click_limit`], an `AtomicBool`); and a [`ResolvedTheme`] is
/// `Send + Sync` (the atlas's own test `the_atlas_is_send_and_sync` holds it at compile time).
///
/// It carries, per `egui::Theme` (Light and Dark), for an active window and for one that is
/// not active (one set serving both where their themes are equal but for their context):
/// * one base [`egui::Style`],
/// * one [`egui::Style`] per ([`Role`], [`RoleVariant`]),
/// * one [`egui::Frame`] per [`Surface`],
/// * one focus ring, or none where the theme states no ring (spec §6.18),
///
/// plus the four [`ResolvedTheme`]s it was built from. The styles reach widgets through
/// [`ThemeAtlas::install`] (the base styles), [`NativeThemeUiExt`](crate::NativeThemeUiExt) and
/// [`ThemeAtlas::role_modifier`] (the role styles) and [`ThemeAtlas::surface_frame`] (the
/// frames). No raw role or base `Arc<Style>` is handed out: installed raw, it would drop the
/// application's `TextStyle::Name` keys, on which `TextStyle::resolve` panics in release
/// (`egui/src/style.rs:112-120`, spec §14 item 30), and every seam of spec §3.3 is covered by those
/// calls.
#[derive(Clone)]
pub struct ThemeAtlas(Arc<AtlasInner>);

impl std::fmt::Debug for ThemeAtlas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeAtlas")
            .field("name", &self.0.name)
            .field("notes", &self.0.notes.len())
            .finish_non_exhaustive()
    }
}

impl ThemeAtlas {
    /// Whether the two are one atlas.
    pub(crate) fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// The source [`ResolvedTheme`] for an `egui::Theme`, the one for an active window: pass
    /// `ctx.theme()` for the colour scheme egui is currently drawing, or ask
    /// [`ThemeAtlas::resolved`] for the theme of the window whose pass runs. Always returns
    /// `Some` for any atlas built with [`to_theme`](crate::to_theme) or [`Builder`].
    #[must_use]
    pub fn resolved_for(&self, theme: egui::Theme) -> Option<&ResolvedTheme> {
        Some(self.0.source(theme))
    }

    /// The source [`ResolvedTheme`] the window whose pass runs is drawn in: of the colour
    /// scheme egui draws (`ctx.theme()`), and for an active window or, where the window has
    /// no keyboard focus (`RawInput::focused`), for one that is not active. The install plugin
    /// sets the base styles of the same pair before egui builds the pass's root `Ui`. Between
    /// passes it answers for the root viewport, whose input `ctx.input` reads once egui's
    /// `end_pass` has popped the viewport stack, whichever window ran last; before the first pass
    /// for an active window. Always returns `Some` for any atlas built with [`to_theme`](crate::to_theme) or
    /// [`Builder`].
    #[must_use]
    pub fn resolved(&self, ctx: &egui::Context) -> Option<&ResolvedTheme> {
        Some(
            self.0
                .source_in(ctx.theme(), crate::plugin::window_active(ctx)),
        )
    }

    /// The accessibility preferences derived from the light theme's
    /// [`ThemeContext`](native_theme::ThemeContext).
    ///
    /// Every text size returned by crate-root accessors (such as
    /// [`font_size`](crate::font_size) and
    /// [`text_role_font`](crate::text_role_font)) is already scaled by
    /// `text_scaling_factor` during theme resolution — do not scale those
    /// sizes a second time.
    #[must_use]
    pub fn accessibility(&self) -> &AccessibilityPreferences {
        &self.0.accessibility
    }

    /// The layout metrics of the light theme the atlas was built from (its
    /// `layout`). Read `container_margin` and `section_gap` here — the two
    /// per-call values no `egui::Style` field carries — so an atlas of the OS
    /// theme needs no second OS read.
    #[must_use]
    pub fn layout(&self) -> &LayoutMetrics {
        &self.0.layout
    }

    /// The OS colour mode the atlas carries: the value given to [`Builder::os_mode`], or
    /// `None` without that call. The install plugin feeds it to egui where the integration
    /// reports no OS scheme (spec §3.2, §10.3).
    #[must_use]
    pub fn os_mode(&self) -> Option<Scheme> {
        self.0.os_mode
    }

    /// The theme's icon set, so icon code — a spinner drawing the set's animated indicator
    /// (`native_theme::icons::load_icon_indicator_with_scheme`, given this set,
    /// [`Self::icon_theme`] of `ctx.theme()`, the system's where it is `None`, and
    /// `IconColors::from_theme` of [`Self::resolved_for`] the same scheme, in whose colours
    /// Breeze's is drawn), an
    /// [`icons::IconKey`](crate::icons::IconKey) — follows the theme
    /// with no second input. It is the light theme's `icons.set`.
    #[must_use]
    pub fn icon_set(&self) -> IconSet {
        self.0.icon_set
    }

    /// The freedesktop icon-theme name the theme names for one colour scheme, for
    /// [`icons::IconKey::icon_theme`](crate::icons::IconKey::icon_theme); pass `ctx.theme()` for the scheme egui is drawing.
    /// Per scheme because the schemes may differ (`kde-breeze` names `breeze` for light and
    /// `breeze-dark` for dark), and egui draws either style whenever the scheme changes, so one
    /// name would be wrong for the other. It is that scheme's theme's `icons.theme`; `None`
    /// where the theme states none for that scheme; nothing is invented.
    #[must_use]
    pub fn icon_theme(&self, theme: egui::Theme) -> Option<&str> {
        match theme {
            egui::Theme::Light => self.0.icon_theme[0].as_deref(),
            egui::Theme::Dark => self.0.icon_theme[1].as_deref(),
        }
    }

    /// One role's style in one appearance variant, packaged as an `egui::style::StyleModifier`
    /// (declared at `egui/src/style.rs:194`; **not** re-exported at egui's root —
    /// `egui/src/lib.rs:488` re-exports only
    /// `style::{FontSelection, Spacing, Style, TextStyle, Visuals}`).
    ///
    /// Feed to `Popup::style` (`egui/src/containers/popup.rs:417`), `MenuConfig::style`
    /// (`egui/src/containers/menu.rs:107`), `MenuBar::style` (`:241`) or
    /// `ComboBox::popup_style` (`egui/src/containers/combo_box.rs:199`) — the only four
    /// acceptors in egui 0.36.2 and in 0.37.0 (spec §3.2); `Tooltip` reaches `Popup::style` through its public
    /// `popup` field (`egui/src/containers/tooltip.rs:9`).
    ///
    /// For menus this is required, not convenient: without it a menu's style is the
    /// `Context`'s passed through egui's `menu_style` (`egui/src/containers/menu.rs:22`),
    /// which overwrites `spacing.button_padding` (`:23`), **four** `bg_stroke`s — `active`
    /// (`:24`), `open` (`:25`), `hovered` (`:26`), `inactive` (`:28`) — and
    /// `widgets.inactive.weak_bg_fill` (`:27`) and carries none of the menu's own values;
    /// the `Role::Menu` cell applies the same function and then those values (spec §3.4). It is
    /// also the menu's chrome: egui builds every menu's frame from the style
    /// the modifier produces ([`Surface`] gives the detail), so the fill, stroke, radius,
    /// shadow and margins of a menu are the ones the `Role::Menu` cell inherits from the base
    /// style, and its items' border, radius and padding the cell's own (spec §5.2).
    ///
    /// The modifier replaces the whole `Style`, like `impl From<Style> for StyleModifier`
    /// (`egui/src/style.rs:211-215`), except that every `TextStyle::Name` key of the style it
    /// receives is carried into the replacement — the closure is handed that style
    /// (`egui/src/style.rs:194`, `:225-229`), so this costs nothing when there is none — and
    /// that every text size above [`ThemeAtlas::text_size_cap`], read when the closure runs, is
    /// lowered to it. Its closure captures the atlas handle, one `Arc`.
    ///
    /// The style is the active window's; the free [`crate::role_modifier`] gives the style of
    /// the window whose pass runs.
    #[must_use]
    pub fn role_modifier(
        &self,
        theme: egui::Theme,
        role: Role,
        variant: RoleVariant,
    ) -> egui::style::StyleModifier {
        self.role_modifier_in(theme, true, role, variant)
    }

    /// [`ThemeAtlas::role_modifier`] for an active window, or for one that is not active.
    pub(crate) fn role_modifier_in(
        &self,
        theme: egui::Theme,
        active: bool,
        role: Role,
        variant: RoleVariant,
    ) -> egui::style::StyleModifier {
        let atlas = self.clone();
        egui::style::StyleModifier::new(move |style: &mut egui::Style| {
            let cell = atlas.scheme_in(theme, active).cell(role, variant);
            let mut next = egui::Style::clone(cell);
            for (key, font) in missing_name_keys(style, cell) {
                next.text_styles.insert(key.clone(), font.clone());
            }
            if let Some(cap) = atlas.text_size_cap() {
                crate::plugin::clamp_text_sizes(&mut next, cap);
            }
            *style = next;
        })
    }

    /// A menu bar's style, for `MenuBar::style`: starts from the `Role::Menu`
    /// cell ([`ThemeAtlas::role_modifier`]) and applies the theme's menu-bar
    /// titles (`menu_bar.item(HOVER)`'s and `(OPEN)`'s fills,
    /// `menu_bar.item_label(HOVER)`'s and `(OPEN)`'s colours, `menu_bar.item(NONE)`'s
    /// corners and padding): a title under the pointer or keyboard-focused takes the hover look,
    /// an open title the open look, and no title draws the item outline. Where the theme states
    /// no look of a title in any state (a fill, a line, corners or a label colour), the titles
    /// keep the cell's, the menu rows'; where it states some (kde-breeze), the rest is egui's
    /// own, not the menu rows'. Non-finite padding sides keep the
    /// cell's padding and are reported via [`Note::ValueSanitised`]. Menus
    /// opened from the bar still use [`ThemeAtlas::role_modifier`] via
    /// `MenuConfig::style`.
    ///
    /// The titles touch only where the application sets `spacing.item_spacing.x` and
    /// `spacing.interact_size.y` to 0 over this style, as the showcase does: the modifier leaves
    /// them the cell's.
    ///
    /// egui's `MenuButton` draws a title from its pointer state alone
    /// (`egui-0.37.0/src/containers/menu.rs:430`); only a `SubMenuButton` draws its `open` look
    /// while its menu shows (`:543-549`). The open fill reaches a bar title where the application
    /// swaps `widgets.open` into the title's style while its menu is open, the same way.
    ///
    /// The style is the active window's; the free [`crate::menu_bar_modifier`] gives the style
    /// of the window whose pass runs.
    #[must_use]
    pub fn menu_bar_modifier(&self, theme: egui::Theme) -> egui::style::StyleModifier {
        self.menu_bar_modifier_in(theme, true)
    }

    /// [`ThemeAtlas::menu_bar_modifier`] for an active window, or for one that is not active.
    pub(crate) fn menu_bar_modifier_in(
        &self,
        theme: egui::Theme,
        active: bool,
    ) -> egui::style::StyleModifier {
        let titles = self.scheme_in(theme, active).menu_bar;
        let cell = self.role_modifier_in(theme, active, Role::Menu, RoleVariant::Normal);
        egui::style::StyleModifier::new(move |style: &mut egui::Style| {
            cell.apply(style);
            crate::style::menu_bar_titles(&titles, style);
        })
    }

    /// The [`egui::Frame`] recipe for one container surface.
    ///
    /// Feed to `Panel::frame` (`egui/src/containers/panel.rs:413`), `CentralPanel::frame`
    /// (`:1206`), `Window::frame` (`egui/src/containers/window.rs:265`), `Window::title_frame`
    /// (`:272`), `Modal::frame` (`egui/src/containers/modal.rs:53`), `Popup::frame`
    /// (`egui/src/containers/popup.rs:369`) or `Frame::show`
    /// (`egui/src/containers/frame.rs:404`).
    ///
    /// This is the **only** way to theme container margins: five of egui's eight `Frame`
    /// presets hardcode their inner margin and read no `Style::spacing` (spec §3.2).
    ///
    /// The frame is the active window's; [`NativeThemeUiExt::native_frame`](crate::NativeThemeUiExt::native_frame)
    /// gives the frame of the window whose pass runs.
    #[must_use = "this returns the frame recipe; hand it to a container's `.frame(..)`"]
    pub fn surface_frame(&self, theme: egui::Theme, surface: Surface) -> egui::Frame {
        self.scheme(theme).frame(surface)
    }

    /// The largest text size, in points, whose every glyph epaint draws in the pass in
    /// progress, and the size every larger one this atlas hands egui is lowered to (M7-04).
    /// epaint rasterises a glyph at its full size and skips one wider or taller than
    /// [`egui::epaint::text::MAX_GLYPH_SIZE`], 1024 px
    /// (`epaint-0.38.0/src/text/glyph_atlas.rs:392-394`), so text above the cap would be
    /// invisible; it asserts that a glyph fits its font atlas
    /// (`epaint-0.38.0/src/texture_atlas.rs:226-231`), a panic in release builds too, whose
    /// width is `max_texture_side` (`epaint-0.38.0/src/text/glyph_atlas.rs:221`), and a full
    /// atlas writes the next glyph from a third of its height down, where one taller than a
    /// third of an atlas under 2048 px wide can reach past the image's end, a panic too. So the
    /// cap is `floor((s − 2 − (1/2 + 1/128) × u) / (pixels_per_point × e))`, `s` 1024 where
    /// `max_texture_side` is at least 2048 and a third of it below, the lower of its value for
    /// the widest glyph and for the tallest: that side, less the two
    /// pixels by which epaint rounds a glyph's outline box out
    /// (`epaint-0.38.0/src/text/font_face.rs:147-149`) and the growth of a glyph `u` em long
    /// when TrueType hinting rounds its pixels per em up to an integer
    /// (`skrifa-0.44.0/src/outline/glyf/mod.rs:175-186`), over the extent at one point of `e`,
    /// the width of the widest glyph (the height of the tallest) of the faces the atlas
    /// installs in em of the font size, `u` the same before `FontTweak::scale`
    /// ([`Builder::fonts`] names the faces). Per face: a TrueType face whose outlines do not
    /// vary — static, or with `fvar` but no `gvar` — gives its `head` box (skrifa's
    /// `Metrics::bounds`, `skrifa-0.44.0/src/metrics.rs:72-102`), which the `head` table states
    /// over all its glyphs; a `gvar`, `CFF` or `CFF2` face, whose `head` box bounds the default
    /// instance only and need not hold a CFF outline's control box, gives the widest and the
    /// tallest control box of its glyphs' outlines at the location the face is drawn at — the
    /// faces skrifa draws for a glyph's bounds too (`skrifa-0.44.0/src/metrics.rs:352-356`) —
    /// worked out once per face and location for the process.
    ///
    /// Both inputs are the GPU's and the monitor's, known only at run time, so the install
    /// plugin derives the cap before every pass from that pass's `RawInput::max_texture_side`
    /// (`egui/src/data/input/raw_input.rs:45`; the last pass's where the integration gives
    /// none) and `pixels_per_point` (`native_pixels_per_point × zoom_factor`, egui's own
    /// product, `egui/src/context.rs:451-455`) — again at the start of a `Context::run_ui`
    /// pass in which a zoom set in the last pass took effect, and by [`ThemeAtlas::install`]
    /// once a pass has run — and lowers to it every `text_styles` size above it in both base
    /// styles the `Context` holds;
    /// [`NativeThemeUiExt`](crate::NativeThemeUiExt)'s role styles and
    /// [`ThemeAtlas::role_modifier`]'s are lowered the same way when they are handed over. A
    /// size is only ever lowered: a cap that rises again — the window moved to a monitor of
    /// fewer pixels per point — restores nothing until the next [`ThemeAtlas::install`].
    ///
    /// `None` until a pass has run with the atlas installed (an install into a `Context` that
    /// has run one derives it at once), where no face of the atlas gives a width, and where
    /// the derivation gives less than one point — an atlas too narrow for the slack, or a
    /// `pixels_per_point` that is not a positive finite number — in which case nothing is
    /// lowered. It is the cap of the pass in progress: an immediate viewport's pass, run inside
    /// its parent's, puts the parent's back when it ends; an atlas installed into several
    /// `Context`s reports the last pass's. A size handed to
    /// egui by the application — from [`text_role_font`](crate::text_role_font),
    /// [`window_title_bar_font`](crate::window_title_bar_font) or
    /// [`list_header_font`](crate::list_header_font) — is the application's to clamp to
    /// it.
    /// Not bounded by it: the vertical fitting of hinting, the horizontal hinting epaint's
    /// default target still allows — a TrueType `ISECT` instruction, the autohinter's
    /// non-default script groups (CJK, Indic) — and any under a `FontTweak::hinting_target` the
    /// application changed, a `TextFormat::coords` variation the application sets on a run, and
    /// a face the application adds to the `Context` itself. Where `max_texture_side` is at
    /// least 2048, a glyph one of them makes larger than 1024 px is not drawn; the program goes
    /// on.
    #[must_use]
    pub fn text_size_cap(&self) -> Option<f32> {
        let cap = f32::from_bits(self.0.text_size_cap.load(Ordering::Relaxed));
        cap.is_finite().then_some(cap)
    }

    /// The family this atlas draws text of the style `text` in (the 0.8.3 spec, E2): where
    /// `text` states its family, weight and slant, they are not the light theme's body's, and
    /// the atlas's font plan has a face of that family, the `FontFamily::Name` the atlas made
    /// of that face, with the body's chain after it for the glyphs it lacks; otherwise
    /// `FontFamily::Monospace` for a text in the light theme's `typography.monospace` face where
    /// that is not the body's (egui's monospace chain is built from it), and
    /// `FontFamily::Proportional`, the body's face, for any other. The atlas names a family for
    /// each text
    /// style of its four themes this crate and `native-theme-egui-widgets` draw (a widget's
    /// label, a menu's heading, a window's title, the switch's label among them), so an
    /// application's own text in one of them can ask here too: `RichText::font(FontId::new(size,
    /// atlas.font_family(&text)))`. Another text style is in a family the atlas never named,
    /// and gets `Proportional`. Text in a named family is drawn from the first pass after
    /// [`ThemeAtlas::install`]; an application that replaces egui's font providers
    /// (`Context::set_font_providers`) removes the one that serves the names, and such text is
    /// then drawn as boxes.
    #[must_use]
    pub fn font_family(&self, text: &native_theme::TextStyle) -> egui::FontFamily {
        if let Some(named) = self.named(text) {
            return named.family.clone();
        }
        let key = |t: &native_theme::TextStyle| crate::mapping::face_request(t).map(|r| r.key());
        let typography = &self.0.source(egui::Theme::Light).typography;
        let mono = key(&typography.monospace);
        if mono != key(&typography.body) && key(text).is_some_and(|k| Some(k) == mono) {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        }
    }

    /// The family the atlas named for `text`, where it named one.
    fn named(&self, text: &native_theme::TextStyle) -> Option<&crate::fonts::Named> {
        let key = crate::mapping::face_request(text)?.key();
        self.0.names.get(&key, crate::fonts::Chain::Proportional)
    }

    /// [`crate::window_title_bar_font`] of the scheme's theme, in the family the atlas draws
    /// the title in ([`ThemeAtlas::font_family`] of `window.title(normal)`).
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states no title size.
    pub fn window_title_bar_font(&self, theme: egui::Theme) -> crate::Mapped<egui::FontId> {
        let r = self.0.source(theme);
        let font = crate::window_title_bar_font(r)?;
        let text = r.window.title(native_theme::WindowState::default());
        Ok(egui::FontId::new(font.size, self.font_family(&text)))
    }

    /// [`crate::list_header_font`] of the scheme's theme, in the family the atlas draws a
    /// column header in ([`ThemeAtlas::font_family`] of `list.header_label(NONE)`).
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states no header size.
    pub fn list_header_font(&self, theme: egui::Theme) -> crate::Mapped<egui::FontId> {
        let r = self.0.source(theme);
        let font = crate::list_header_font(r)?;
        let text = r.list.header_label(crate::mapping::table_header());
        Ok(egui::FontId::new(font.size, self.font_family(&text)))
    }

    /// [`crate::text_role_font`] of the scheme's theme, in the family the atlas draws the
    /// role's text style in ([`ThemeAtlas::font_family`]).
    #[must_use]
    pub fn text_role_font(&self, theme: egui::Theme, role: crate::TextRole) -> egui::FontId {
        let r = self.0.source(theme);
        let font = crate::text_role_font(r, role);
        let text = crate::mapping::text_role_style(r, role);
        egui::FontId::new(font.size, self.font_family(&text))
    }

    /// Whether text in `role` needs egui's synthetic slant, `RichText::italics`, to show the
    /// slant the scheme's theme asks for: where the atlas draws the role's text in a face of
    /// its own ([`ThemeAtlas::font_family`]), `true` when the text is stated slanted and that
    /// face is upright (a family with no slanted face is answered with an upright one);
    /// otherwise as [`crate::role_font_is_italic`], which answers for the body's face.
    #[must_use]
    pub fn role_font_is_italic(&self, theme: egui::Theme, role: Role) -> bool {
        let r = self.0.source(theme);
        let (text, _) = crate::mapping::role_text(r, role);
        match self.named(&text) {
            Some(named) => {
                crate::mapping::is_slanted(&text) && named.style == native_theme::FontStyle::Normal
            }
            None => crate::role_font_is_italic(r, role),
        }
    }

    /// Non-fatal observations made while compiling this atlas: sanitised values, saturated
    /// margins, font requests that could not be met. Inspect or log; never match exhaustively.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.0.notes
    }

    /// Install into an [`egui::Context`]: the atlas's fonts, both colour schemes' base styles
    /// for the window whose pass runs, active or not ([`ThemeAtlas::resolved`])
    /// (keeping the application's own `TextStyle::Name` keys, and, once a pass has run, each
    /// text size lowered to [`ThemeAtlas::text_size_cap`]), the atlas into `Context` data, the
    /// install plugin, the icon-cache flush and a repaint — spec §10.3 lists the steps, their order
    /// and what each must not touch. The plugin supplies the OS colour scheme where the
    /// integration reports none, paints the focus ring (spec §6.18) and keeps the OS title bar on the
    /// scheme the UI is drawn in (spec §10.3).
    ///
    /// Run it on every application start, even when egui memory is persisted:
    /// `Options::dark_style` and `light_style` are `#[serde(skip)]`
    /// (`egui/src/memory/mod.rs:195`, `:199`). Safe to call at any time, including inside a
    /// pass; the new theme reaches the whole UI on the next pass. Inside a pass, the base
    /// styles change at once; `Context::set_fonts` applies the fonts at once while no text has
    /// been laid out in the pass, and at the next pass after that
    /// (`egui-0.37.0/src/context.rs:2505-2520`; `apply_font_changes_now_if_unused`, `:2561-2572`).
    /// So once the pass has laid text out, text drawn later in it is set in the previous faces
    /// at sizes lowered for the new faces' largest glyph — a previous face larger than the new
    /// largest is not bounded by the cap for the rest of that pass.
    ///
    /// **Installing the installed atlas again is cheap.** For the atlas [`ThemeAtlas::from_ctx`]
    /// returns, or a clone of it, `install` restores both base styles — so a style the
    /// application reset is the atlas's again, its text sizes lowered to the cap — and does
    /// nothing else: it sets no fonts, forgets no icon — the icons
    /// [`icons::custom_icon_to_image_source`](crate::icons::custom_icon_to_image_source) loaded
    /// are kept, not loaded again — and requests no repaint, so an application that installs
    /// in every pass still lets egui idle. Fonts the application set
    /// after the install stay as it set them; [`ThemeAtlas::clear`] then `install` runs the
    /// whole sequence.
    ///
    /// **An icon lives until another atlas is installed.** Installing another atlas, and
    /// [`ThemeAtlas::clear`], forget the icons this crate cached
    /// ([`icons::forget_icons`](crate::icons::forget_icons)): the texture a raster icon's
    /// `ImageSource::Texture` from [`icons::to_image_source`](crate::icons::to_image_source)
    /// names is freed then, an SVG icon's `ImageSource::Bytes` keeps the previous colour, and
    /// an icon [`icons::custom_icon_to_image_source`](crate::icons::custom_icon_to_image_source)
    /// loaded is loaded again at its next call, a freedesktop one from disk.
    /// Call `to_image_source` or [`icons::to_image`](crate::icons::to_image) in each pass rather
    /// than keeping the result: the crate caches the texture, so a pass that finds it uploads
    /// nothing.
    ///
    /// **A long mouse press clicks.** Where the theme states `timings.long_press_clicks` `true`
    /// (kde-breeze), a mouse press clicks at its release however long it was held, and the
    /// widget stays pressed while it is held, as Qt's buttons do (K759: a push button, a tool
    /// button and a check box at every hold of 0.1 to 10 s; K474: a view's row; K193: a held
    /// press's fill). egui ends a click after `InputOptions::max_click_duration` (0.8 s); while
    /// such an atlas is installed, the install plugin sets that limit aside for every pass in which no finger
    /// touches the window and puts it back at the pass's end, so the application reads its own
    /// value between passes, and a value it sets is the one put back. A drag then starts only
    /// once the pointer moves or leaves the widget. A touch keeps the limit: held still that
    /// long it is egui's `Response::long_touched` (a context menu), not a click. A mouse press
    /// already held when a finger touches stays a click; where the integration makes a press of
    /// the touch, as egui-winit does, the press is then the finger's. An atlas built
    /// with [`Builder::keep_click_limit`] keeps it for the mouse too.
    ///
    /// **A drag starts past the theme's distance.** A press that moves more than
    /// `timings.drag_threshold_px` from where it went down is a drag and no click, as in KDE's
    /// views (a move greater than `[KDE] StartDragDist`, not one equal to it; kde-more.md K544).
    /// egui decides click or drag by one distance, `InputOptions::max_click_dist` (6 points), so
    /// while an atlas is installed the install plugin sets the theme's distance there for every
    /// pass and puts the application's back at the pass's end, as the click limit. It decides
    /// click or drag for every egui widget, as KDE's setting does for Qt's views: a press on any
    /// widget that moved past it is no click, and a widget that senses both clicks and drags
    /// (`Sense::click_and_drag`) starts its drag there; one that senses drags alone starts it at
    /// the press, as egui does (egui 0.38.0 `src/interaction.rs`). KDE measures the move as
    /// `|dx| + |dy|` from the press (K565, K566: at 10 a move of (6, 6), 8.49 straight, drags),
    /// egui as a straight line, so in a pass where a move goes farther than the distance across
    /// plus down the plugin sets the distance over √2, which that move's straight line exceeds,
    /// and egui starts the drag there. egui counts a second click within its distance of the
    /// first, as a straight line, as its double click. Where the theme states no distance, or one that is negative or not finite
    /// (reported, `Note::ValueSanitised`), the application's stays.
    ///
    /// **Three passes a frame.** The first `install` into a `Context` of an atlas whose theme
    /// states Qt's item view (`list.interaction` `QtItemView`, in either scheme) raises
    /// `Options::max_passes` (egui's own 2) to three where the application has fewer; more are
    /// kept: a view's key shows the row it reaches in the key's own frame, as KDE's view
    /// (kde-more.md K569), which takes egui a pass for the key, one laid at its scroll and, for
    /// a row taller than the view, one at the offset that shows its top. The cost: a frame in
    /// which a pass asks to run again (`Context::request_discard`) runs up to three passes in
    /// place of two; one that asks for none runs one. An atlas whose theme states no item view
    /// leaves the passes alone. To keep a value of its own, the application sets it after that
    /// first `install`: no later `install` (of this atlas or another, after
    /// [`ThemeAtlas::clear`] too) touches it again.
    ///
    /// **The colour-scheme choice stays egui's.** `install` never touches
    /// `Options::theme_preference`, which is serde-persisted (`egui/src/memory/mod.rs:206`
    /// has no `serde(skip)`), so the user's in-app Light/Dark choice survives a restart.
    /// Follow the OS with `ctx.set_theme(egui::ThemePreference::System)`; pin a scheme with
    /// `ctx.set_theme(egui::ThemePreference::Dark)` or `Light`. The trap: `Context::set_theme`
    /// takes `impl Into<ThemePreference>` (`egui/src/context.rs:2170`) and
    /// `From<Theme> for ThemePreference` exists (`egui/src/memory/theme.rs:79-86`), so
    /// `ctx.set_theme(egui::Theme::Dark)` compiles and *pins* dark — it never means "follow".
    /// "The OS" is what the integration reports in `RawInput::system_theme` and, where it
    /// reports `None` (Linux under winit 0.30.13), this atlas's [`ThemeAtlas::os_mode`].
    ///
    /// `Options::fallback_theme` (`egui/src/memory/mod.rs:212`, default `Theme::Dark` at
    /// `:331`) and `Options::sync_window_theme` (`:229`, default `true` at `:333`) are egui's
    /// too and `install` leaves them alone: set them with
    /// `ctx.options_mut(|o| o.fallback_theme = ..)` (`egui/src/context.rs:1135`).
    ///
    /// **The window background stays the application's.** eframe paints `App::clear_color`
    /// behind every panel (eframe `src/epi.rs:173`; the default is `rgba(12, 12, 12, 180)`,
    /// `:248-252`), and a panel fill the theme states translucent or transparent
    /// (`windows-11`'s sidebar) lies over it: return
    /// `visuals.panel_fill.to_normalized_gamma_f32()`, the theme's
    /// `colors.window.background`, from `clear_color`, as the README's *Window background*
    /// shows.
    pub fn install(&self, ctx: &egui::Context) {
        // The atlas already published: step 2 alone, so a style the application reset is the
        // atlas's again; the fonts, the plugin and the published atlas are already this atlas's,
        // and the icons it coloured are still its colours (M7-01).
        if ThemeAtlas::from_ctx(ctx).is_some_and(|installed| installed.is(self)) {
            self.install_base_styles(ctx);
            return;
        }
        // §10.3 step 1: the plan's fonts, whenever the atlas was built with a plan — even one in
        // which no face was found — so a family the plan has no face for is egui's own again, not
        // the previous install's; an atlas built with no plan leaves the `Context`'s fonts alone.
        // `set_fonts`, never `add_font`, which de-duplicates by name only (`egui/src/context.rs:2106`).
        if let Some(defs) = self.fonts() {
            ctx.set_fonts(defs.clone());
        }
        // The families of the texts drawn in faces of their own (the 0.8.3 spec, E2), handed
        // to the font provider before any style names them; the install plugin registers the
        // provider (`plugin::NativeThemePlugin::setup`).
        crate::fonts::ThemeFonts::of(ctx).add(&self.0.names);
        // 2. Both base styles.
        self.install_base_styles(ctx);
        // 3. The atlas published into `Context` data (`egui/src/context.rs:1033`).
        let published = self.clone();
        ctx.data_mut(|data| {
            data.insert_temp(atlas_key(), published);
        });
        // 4. The install plugin (`egui/src/context.rs:2047`).
        ctx.add_plugin(crate::plugin::NativeThemePlugin::default());
        let item_view = [egui::Theme::Light, egui::Theme::Dark]
            .into_iter()
            .any(|theme| {
                self.resolved_for(theme)
                    .is_some_and(|r| r.list.interaction == Some(ListInteraction::QtItemView))
            });
        if item_view {
            crate::plugin::raise_passes(ctx);
        }
        // 5. The icons this crate cached: a recoloured icon has new bytes and a URI of its own,
        //    and egui drops a URI's texture and bytes only when told to (§10.3 step 5).
        crate::icons::forget_icons(ctx);
        // 6. The repaint, last (`egui/src/context.rs:1821`).
        ctx.request_repaint();
    }

    /// The atlas most recently published into this `Context` by [`ThemeAtlas::install`], or
    /// `None` when none is (never installed, or removed by [`ThemeAtlas::clear`]).
    #[must_use]
    pub fn from_ctx(ctx: &egui::Context) -> Option<Self> {
        let key = atlas_key();
        ctx.data(|data| data.get_temp::<Self>(key))
    }

    /// Remove the atlas from `Context` data (`IdTypeMap::remove`,
    /// `egui/src/util/id_type_map.rs:572`). The install plugin then finds nothing and does
    /// nothing, except that a window it told the OS mode's scheme gets egui's own
    /// `SetTheme(SystemTheme::SystemDefault)` back once at the next pass's end, and
    /// [`NativeThemeUiExt`](crate::NativeThemeUiExt) degrades as it does when nothing was installed. The
    /// `Style`s already written into `Options` are left alone; call
    /// `ctx.set_style_of(t, t.default_style())` (`egui/src/memory/theme.rs:24-29`) for each
    /// `egui::Theme` `t`, and `ctx.set_fonts(egui::FontDefinitions::default())` if the atlas
    /// installed a font plan, to get stock egui back. The icons this crate cached go with the
    /// atlas ([`icons::forget_icons`](crate::icons::forget_icons)): their URIs are forgotten,
    /// the textures of raster icons freed and the icons
    /// [`icons::custom_icon_to_image_source`](crate::icons::custom_icon_to_image_source) loaded
    /// dropped. A later [`ThemeAtlas::install`] of any atlas,
    /// the one removed too, runs its whole sequence.
    pub fn clear(ctx: &egui::Context) {
        let key = atlas_key();
        ctx.data_mut(|data| data.remove::<Self>(key));
        crate::icons::forget_icons(ctx);
    }

    /// Spec §10.3 step 2: both base styles, each first given the `Name` keys of the style it
    /// replaces — `style_of` (`egui/src/context.rs:2221`) then `set_style_of` (`:2250`); spec §7.5 —
    /// and then lowered to the text-size cap at once once a pass has run, not at the plugin's
    /// next `input_hook`: a `Window` or popup opened later in this pass builds its `Ui` from
    /// these styles (`egui/src/ui.rs:136`). M7-04; `plugin::cap_at_install` says why not
    /// before the first pass.
    /// The pair set is the one of the window whose pass runs (E9, [`ThemeAtlas::resolved`]),
    /// and each style set is recorded as the atlas's own (`plugin::set_base_style`).
    fn install_base_styles(&self, ctx: &egui::Context) {
        let active = crate::plugin::window_active(ctx);
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            crate::plugin::set_base_style(ctx, self, theme, active);
        }
        crate::plugin::cap_at_install(ctx, self);
    }

    /// One scheme's compiled styles for an active window: the store every seam and every test
    /// module reads cells through (`base`, `cell(role, variant)`, `frame(surface)`).
    pub(crate) fn scheme(&self, theme: egui::Theme) -> &SchemeStyles {
        self.0.scheme(theme)
    }

    /// One scheme's compiled styles for an active window, or for one that is not active (E9).
    pub(crate) fn scheme_in(&self, theme: egui::Theme, active: bool) -> &SchemeStyles {
        self.0.scheme_in(theme, active)
    }

    /// The compiled styles of the window whose pass runs, in the scheme egui draws
    /// ([`ThemeAtlas::resolved`]'s pair).
    pub(crate) fn styles(&self, ctx: &egui::Context) -> &SchemeStyles {
        self.scheme_in(ctx.theme(), crate::plugin::window_active(ctx))
    }

    /// The `FontDefinitions` `Builder::build` made from the atlas's plan (spec §10.3 step 1), or
    /// `None` when the atlas was built with no plan.
    pub(crate) fn fonts(&self) -> Option<&egui::FontDefinitions> {
        self.0.fonts.as_ref()
    }
}

impl ThemeAtlas {
    /// The focus ring of one scheme, or `None` where the theme states none (spec §6.18).
    pub(crate) fn focus_ring(&self, theme: egui::Theme) -> Option<&FocusRing> {
        self.0.scheme(theme).focus_ring.as_ref()
    }

    /// The text colour of one scheme's theme, `colors.window.foreground`, `None` where that
    /// theme states none.
    pub(crate) fn text_color(&self, theme: egui::Theme) -> Option<crate::convert::Rgba> {
        self.0
            .source(theme)
            .colors
            .window
            .foreground
            .map(crate::mapping::build::rgba)
    }

    /// The largest glyph of the faces the atlas installs (M7-04).
    pub(crate) fn largest_glyph(&self) -> Option<crate::fonts::LargestGlyph> {
        self.0.largest_glyph
    }

    /// Store the cap the install plugin derived for a pass; `None` is no cap.
    pub(crate) fn set_text_size_cap(&self, cap: Option<f32>) {
        let bits = cap.unwrap_or(f32::INFINITY).to_bits();
        self.0.text_size_cap.store(bits, Ordering::Relaxed);
    }

    /// Whether the install plugin leaves egui's click limit in force for the mouse too
    /// ([`Builder::keep_click_limit`]).
    pub(crate) fn keeps_click_limit(&self) -> bool {
        self.0.keep_click_limit.load(Ordering::Relaxed)
    }

    /// Keep egui's click limit for the mouse too, as [`Builder::keep_click_limit`] does.
    #[cfg(feature = "watch")]
    pub(crate) fn keep_click_limit(&self) {
        self.0.keep_click_limit.store(true, Ordering::Relaxed);
    }
}

/// One scheme's styles, with spec §6.15's Body row measured on `defs` at the Body size `base_style`
/// writes. The throw-away `Vec` is deliberate: `base_style` reports the size's leaf; this call
/// only needs the same sanitised size.
/// A Body size the theme states none of measures no row, and `extra_text_line_spacing` stays
/// egui's.
fn compile_scheme(
    scheme: egui::Theme,
    sources: &Sources,
    prefs: &AccessibilityPreferences,
    (defs, families): (&egui::FontDefinitions, &crate::fonts::FontFamilies),
    notes: &mut Vec<Note>,
    patch: Option<&dyn Fn(&mut egui::Style)>,
) -> SchemeStyles {
    compile_from(
        &SchemeInput {
            scheme,
            prefs,
            row_height: row_height(scheme, sources, defs, Some(families)),
            defs: Some(defs),
            families: Some(families),
            patch,
        },
        sources,
        notes,
    )
}

/// A copy of `theme` on the heap, made in a function of its own: a theme is about 46 KB, and four
/// copies in [`Builder::build`]'s own frame would stand beside all it calls, on a main thread that
/// has 1 MiB of stack on Windows.
#[inline(never)]
fn boxed(theme: &ResolvedTheme) -> Box<ResolvedTheme> {
    Box::new(theme.clone())
}

/// Whether `inactive` equals `active` but for the context each was resolved for, which holds
/// `window_active` (E9). A value that is not equal to itself, a NaN, makes them differ, and
/// costs one compilation more.
fn alike_but_context(active: &ResolvedTheme, inactive: &ResolvedTheme) -> bool {
    let mut alike = inactive.clone();
    alike.context = active.context.clone();
    alike == *active
}

/// The Body row [`compile_scheme`] measures on `defs` for one scheme's sources, in the face
/// the Body slot is drawn in: the one `families` names for the body text, if any.
pub(crate) fn row_height(
    scheme: egui::Theme,
    sources: &Sources,
    defs: &egui::FontDefinitions,
    families: Option<&crate::fonts::FontFamilies>,
) -> Option<f32> {
    let [_, body, ..] = sources.base.sizes;
    scheme
        .default_style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .zip(body)
        .and_then(|(own, (size, path))| {
            let size = sanitised_size(path, size, own.size, &mut Vec::new());
            let family = crate::fonts::FontFamilies::of(families, path, &own.family);
            crate::fonts::FontFamilies::row_height(families, defs, &egui::FontId::new(size, family))
        })
}

/// Additive builder for a [`ThemeAtlas`] of 0.8.0 themes ([`ThemeAtlas::builder`]). Every
/// optional input is a method here, so a future optional input never changes an existing
/// signature. A 0.8.0 theme carries as its own values the name, the layout gaps, the
/// accessibility preferences (the theme's context), the icon set and each scheme's icon theme.
/// What it does not carry is a method here: the application's font plan, the OS colour mode
/// and the style patch.
#[must_use = "call `build()` to produce the atlas"]
pub struct Builder<'a> {
    light: &'a native_theme::ResolvedTheme,
    light_inactive: &'a native_theme::ResolvedTheme,
    dark: &'a native_theme::ResolvedTheme,
    dark_inactive: &'a native_theme::ResolvedTheme,
    fonts: Option<FontPlan>,
    os_mode: Option<Scheme>,
    style_patch: Option<StylePatch<'a>>,
    keep_click_limit: bool,
}

impl ThemeAtlas {
    /// Start building from 0.8.0 themes: `light` for the light scheme and `dark` for the dark
    /// one, each beside the same theme resolved for a window that is not active
    /// (`ThemeContext::window_active` false), which its `WindowTitleBar` frame fills from.
    /// [`crate::to_theme`] is the shortcut with the OS's faces for the theme's text.
    #[must_use = "this starts the builder; call `build()` to produce the atlas"]
    pub fn builder<'a>(
        light: &'a native_theme::ResolvedTheme,
        light_inactive: &'a native_theme::ResolvedTheme,
        dark: &'a native_theme::ResolvedTheme,
        dark_inactive: &'a native_theme::ResolvedTheme,
    ) -> Builder<'a> {
        Builder {
            light,
            light_inactive,
            dark,
            dark_inactive,
            fonts: None,
            os_mode: None,
            style_patch: None,
            keep_click_limit: false,
        }
    }
}

impl<'a> Builder<'a> {
    /// Font bytes: the faces [`crate::font_definitions`] makes of the plan for the light
    /// theme's text, installed by [`ThemeAtlas::install`]. Without a plan the atlas maps font
    /// **sizes** only, leaves the `Context`'s fonts as they are and measures the Body row and
    /// the largest glyph on `egui::FontDefinitions::default()`'s faces. For the OS's own
    /// typefaces pass [`crate::font_plan_from_system`]'s plan (feature `system-fonts`),
    /// whose lookup notes then join [`ThemeAtlas::notes`].
    ///
    /// The faces of the `FontDefinitions` the plan makes — without a plan,
    /// `egui::FontDefinitions::default()`'s, the faces a `Context` keeps unless the
    /// application replaces them — are the ones whose largest glyph bounds
    /// [`ThemeAtlas::text_size_cap`].
    pub fn fonts(mut self, plan: FontPlan) -> Self {
        self.fonts = Some(plan);
        self
    }

    /// The OS colour mode, which the install plugin feeds to egui wherever the integration
    /// reports none — on Linux always, since winit 0.30.13 reports none there (spec §3.2).
    /// Without this call the atlas has none, and leaves the choice to egui's
    /// `Options::fallback_theme` on Linux.
    pub fn os_mode(mut self, mode: Scheme) -> Self {
        self.os_mode = Some(mode);
        self
    }

    /// An application-owned adjustment applied **last** to every style the atlas holds —
    /// the base styles and every role style of both schemes, for an active window and for one
    /// that is not active, after all theme data — for settings that are
    /// the application's, not the theme's (`Style::interaction`, `Style::debug` in a debug build, a
    /// `TextStyle::Name` key of its own, a `Spacing` value it wants fixed). It runs once per
    /// style at [`Builder::build`] and is not kept, so a `ThemeWatcher` rebuild keeps it only
    /// because the application's `rebuild` closure sets it again, as every builder input is
    /// set again. It can override a native value, deliberately: that is the application's
    /// decision, and nothing here second-guesses it. An application that installs fonts of
    /// its own instead of a plan sets `Spacing::extra_text_line_spacing` for them here. A
    /// second call replaces the first.
    pub fn style_patch(mut self, f: impl Fn(&mut egui::Style) + 'a) -> Self {
        self.style_patch = Some(Box::new(f));
        self
    }

    /// Keep egui's `InputOptions::max_click_duration` for the mouse too: a mouse press held
    /// longer is then no click, as in egui. Without this call, while the atlas is installed, a
    /// mouse press clicks at its release however long it was held, as a Qt button does
    /// ([`ThemeAtlas::install`], *A long mouse press clicks*); a touch keeps the limit either way.
    /// A `ThemeWatcher`'s rebuilt atlas (feature `watch`) keeps it where the installed atlas
    /// does.
    pub fn keep_click_limit(mut self) -> Self {
        self.keep_click_limit = true;
        self
    }

    /// Build: each scheme compiled with the preferences of its own theme's context
    /// (`accessibility_of`), on the faces the atlas installs. What the atlas holds once
    /// (its name, preferences, layout gaps, icon set and fonts) is the light theme's; its icon
    /// theme is each scheme's own. Every face of the font plan is validated here, once, with
    /// the parse epaint will make; each rejected face is a [`Note::FontDataInvalid`] in
    /// [`ThemeAtlas::notes`], and the `egui::FontDefinitions` made are kept for
    /// [`ThemeAtlas::install`] (spec §10.3).
    ///
    /// Also computed here, per scheme, is the body text's `Spacing::extra_text_line_spacing`
    /// (`egui/src/style.rs:424`), written into the base style, which every role style starts
    /// from (spec §3.4): the theme's Body line box less the row height epaint gives the
    /// `Proportional` face the atlas installs — the plan's face, or with no plan the head of
    /// `egui::FontDefinitions::default()`'s chain, egui's `Ubuntu-Light` — at that size,
    /// computed from the face's own metrics exactly as epaint does
    /// (`epaint/src/text/font.rs:397-400`, `:561-565`, `:587`), and floored at egui's `0.0`
    /// (spec §6.15). The row height does not depend on `pixels_per_point`
    /// (`epaint/src/text/font.rs:561-565` scales by the font size alone), so no zoom or DPI
    /// change invalidates it. Recorded here too, from the same faces, are the width of their
    /// widest glyph and the height of their tallest, which the install plugin turns into [`ThemeAtlas::text_size_cap`] at run
    /// time; for a `gvar`, `CFF` or `CFF2` face it draws every glyph's outline once per
    /// process, face and weight.
    ///
    /// With the context's `reduce_motion` set, every style gets `Style::animation_time = 0.0`
    /// (`egui/src/style.rs:318`) and `Style::scroll_animation = ScrollAnimation::none()`
    /// (`:338`, `:858`); `scroll_animation` is read from the `Ui`'s own style
    /// (`egui/src/ui.rs:1401`, `:1443`, `:1492`), which is why the role styles carry it too.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] `focus_ring.kind` where either theme's focus indicator is not a
    /// ring, or a value of the focus ring egui cannot draw. Every other value the mapping
    /// reads is optional, egui's own standing in where the
    /// theme states none.
    pub fn build(self) -> crate::Mapped<ThemeAtlas> {
        let (light, dark) = (self.light, self.dark);
        let mut notes = Vec::new();
        let fonts = match &self.fonts {
            Some(plan) => {
                let (defs, plan_notes) = crate::font_definitions(light, plan);
                notes.extend(plan_notes);
                Some(defs)
            }
            None => None,
        };
        let defs = fonts.clone().unwrap_or_default(); // egui's default faces for an atlas with no plan
        let themes = [light, self.light_inactive, dark, self.dark_inactive];
        let names = match &self.fonts {
            Some(plan) => {
                let wanted: Vec<_> = themes
                    .iter()
                    .flat_map(|r| crate::mapping::font_keys(r))
                    .filter_map(|(_, key, chain)| Some((key?, chain)))
                    .collect();
                let built_from = [&light.typography.body, &light.typography.monospace]
                    .map(|text| crate::mapping::face_request(text).map(|f| f.key()));
                let (names, name_notes) =
                    crate::fonts::name_faces(&wanted, plan, &defs, &built_from);
                for note in name_notes {
                    crate::style::push_note(&mut notes, note);
                }
                names
            }
            None => crate::fonts::FontNames::default(),
        };
        let largest_glyph = crate::fonts::largest_glyph_of(&defs, &names);
        let patch = self.style_patch.as_deref();
        // Each slot's style starts from egui's own style of the scheme its theme was resolved
        // in (`context.scheme`), not of the slot: a palette that locks the scheme
        // (`Theme::with_palette`) puts a dark theme in the light slot, which egui then draws as
        // dark (`Visuals::dark_mode`, the dark text transfer function).
        // `number`: the compiled theme's, which its transparent carriers hold (`shadow::carrier`)
        let mut compiled = |theme, inactive, number| {
            let prefs = crate::accessibility_of(theme);
            let mut sources = crate::mapping::build::sources(theme, inactive, &mut notes)?;
            sources.carriers.theme = number;
            let families = names.families(&crate::mapping::font_keys(theme));
            Ok(compile_scheme(
                crate::egui_scheme(theme),
                &sources,
                &prefs,
                (&defs, &families),
                &mut notes,
                patch,
            ))
        };
        let schemes = [
            Arc::new(compiled(light, self.light_inactive, 0)?),
            Arc::new(compiled(dark, self.dark_inactive, 1)?),
        ];
        // A window that is not active is drawn from its own theme, its title bar too; where
        // that theme equals the active one but for its context, the active styles serve it.
        let light_inactive = if alike_but_context(light, self.light_inactive) {
            Arc::clone(&schemes[0])
        } else {
            Arc::new(compiled(self.light_inactive, self.light_inactive, 2)?)
        };
        let dark_inactive = if alike_but_context(dark, self.dark_inactive) {
            Arc::clone(&schemes[1])
        } else {
            Arc::new(compiled(self.dark_inactive, self.dark_inactive, 3)?)
        };
        let inactive_schemes = [light_inactive, dark_inactive];
        let icon_theme = |t: &ResolvedTheme| t.icons.theme.as_deref().map(str::to_owned);
        Ok(ThemeAtlas(Arc::new(AtlasInner {
            name: light.name.to_string(),
            light: boxed(light),
            dark: boxed(dark),
            inactive: [boxed(self.light_inactive), boxed(self.dark_inactive)],
            schemes,
            inactive_schemes,
            accessibility: crate::accessibility_of(light),
            layout: light.layout.clone(),
            os_mode: self.os_mode,
            icon_set: light.icons.set,
            icon_theme: [icon_theme(light), icon_theme(dark)],
            fonts,
            names,
            largest_glyph,
            text_size_cap: AtomicU32::new(f32::INFINITY.to_bits()),
            keep_click_limit: AtomicBool::new(self.keep_click_limit),
            notes,
        })))
    }
}
