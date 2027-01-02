//! What the pages share: sample content, layout helpers, icon loading, and the list and table delegates.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Context, Div, Entity, ImageSource, IntoElement, Pixels, SharedString, Stateful,
    StyleRefinement, Styled, Task, Window, px,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use gpui_component::{
    ActiveTheme, IconName, IconNamed as _, IndexPath, Selectable as _, StyledExt,
    attachment::AttachmentStatus,
    button::ButtonCustomVariant,
    list::{ListDelegate, ListState},
    searchable_list::{SearchableListDelegate, SearchableListItem},
    table::{Column, ColumnSort, TableEvent, TableState},
};

#[cfg(target_os = "linux")]
use native_theme::detect::system_icon_theme;
use native_theme::icons::IconSet;
use native_theme::icons::{
    FreedesktopLoader, IconData, IconRole, IconSetChoice, LucideLoader, MaterialLoader,
    SegoeFluentLoader, SfSymbolsLoader,
};
use native_theme::{Contrast, Palette, Preset, ThemeContext};
use native_theme_gpui::Mapped;
use native_theme_gpui::icons::{IconUse, load_gpui_icon_with_scheme, mask_drawable};
use native_theme_gpui::{AccessibilityPreferences, ActiveNativeTheme};
use native_theme_showcase_support::rows;

use crate::demo::{self, BodyRow};
use crate::info::InfoRegistry;
use crate::info::buttons::ToolVariant;

// ---------------------------------------------------------------------------
// Sample content (Carousel slides, code editor, Markdown)
// ---------------------------------------------------------------------------

/// The three Carousel slides of the Layout page, as (title, caption).
pub(crate) const CAROUSEL_SLIDES: &[(&str, &str)] = &[
    (
        "Native geometry",
        "Control heights, corner radii and line widths come from the platform theme.",
    ),
    (
        "Native colors",
        "Every ThemeColor field is derived from the resolved native palette.",
    ),
    (
        "Native icons",
        "IconRole maps to the desktop icon theme; icon themes are never mixed.",
    ),
];

/// How many pages the Data page's `Pagination` navigates, at ten rows each.
pub(crate) const PAGE_COUNT: usize = 12;

/// One row of the Data page's chat thread: who sent it and what it says.
#[derive(Clone)]
pub(crate) struct ChatMessage {
    pub(crate) outgoing: bool,
    pub(crate) sender: SharedString,
    pub(crate) text: SharedString,
}

/// The thread the `MessageScroller` starts with; the Send button appends.
pub(crate) fn initial_chat_messages() -> Vec<ChatMessage> {
    [
        (false, "Dana", "Does the palette follow the desktop?"),
        (true, "You", "It does — kdeglobals is read on every change."),
        (false, "Dana", "And the icons?"),
        (
            true,
            "You",
            "The icon theme the preset names, never a mixture of sets.",
        ),
        (false, "Dana", "Good. What about dark mode?"),
    ]
    .into_iter()
    .map(|(outgoing, sender, text)| ChatMessage {
        outgoing,
        sender: sender.into(),
        text: text.into(),
    })
    .collect()
}

/// The next lifecycle state the Attachment card steps to when it is clicked.
pub(crate) fn next_attachment_status(status: AttachmentStatus) -> AttachmentStatus {
    match status {
        AttachmentStatus::Pending => AttachmentStatus::Uploading,
        AttachmentStatus::Uploading => AttachmentStatus::Processing,
        AttachmentStatus::Processing => AttachmentStatus::Complete,
        AttachmentStatus::Complete => AttachmentStatus::Failed,
        AttachmentStatus::Failed => AttachmentStatus::Pending,
    }
}

/// The steps the Layout page's `Stepper` walks through.
pub(crate) const STEPPER_STEPS: &[(&str, IconName)] = &[
    ("Read the OS", IconName::Search),
    ("Resolve the theme", IconName::Settings),
    ("Apply to gpui", IconName::CircleCheck),
];

/// One card of the Layout page's `GridLayout`: its id, which is the item's,
/// its area's and its card's selector, its label, and its area in grid cells.
#[derive(Clone, Copy)]
pub(crate) struct GridCard {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) col: usize,
    pub(crate) row: usize,
    pub(crate) col_span: usize,
    pub(crate) row_span: usize,
}

/// The cards of the Layout page's `GridLayout` in its 12 columns: two side by
/// side over one as wide as both.
pub(crate) const GRID_LAYOUT_ITEMS: [GridCard; 3] = [
    GridCard {
        id: "layout-grid-item-one",
        label: "One",
        col: 0,
        row: 0,
        col_span: 6,
        row_span: 2,
    },
    GridCard {
        id: "layout-grid-item-two",
        label: "Two",
        col: 6,
        row: 0,
        col_span: 6,
        row_span: 2,
    },
    GridCard {
        id: "layout-grid-item-three",
        label: "Three",
        col: 0,
        row: 2,
        col_span: 12,
        row_span: 2,
    },
];

/// The source the code editor holds — the connector's own install sequence.
pub(crate) const EDITOR_SAMPLE: &str = r#"use gpui::App;
use native_theme::Theme;
use native_theme_gpui::apply;

/// Install the desktop's colors, fonts and geometry into gpui-component.
fn install(cx: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::from_system()?;
    let resolved = theme.resolve_current();
    println!("{} {}px", resolved.typography.body.family, resolved.typography.body.size_px);
    apply(&resolved, cx)?;
    Ok(())
}
"#;

/// Who draws the frame of a window granted server-side decorations, on the
/// platform `os` names (`std::env::consts::OS`): the system on macOS and
/// Windows, whose title bar gpui's default window options keep
/// (`window_options`), and the window manager on Linux.
pub(crate) fn frame_drawer(os: &str) -> &'static str {
    match os {
        "macos" | "windows" => "the system",
        _ => "the window manager",
    }
}

/// The patch the Typography page's `Diff` shows: one Rust file, with
/// removed, added and context lines.
pub(crate) const DIFF_SAMPLE: &str = r#"diff --git a/src/install.rs b/src/install.rs
--- a/src/install.rs
+++ b/src/install.rs
@@ -1,12 +1,20 @@
 use gpui::App;
-use native_theme::Theme;
+use native_theme::{Scheme, Theme};
 use native_theme_gpui::apply;

 /// Install the desktop's colors, fonts and geometry into gpui-component.
 fn install(cx: &mut App) -> Result<(), Box<dyn std::error::Error>> {
     let theme = Theme::from_system()?;
-    let resolved = theme.resolve_current();
-    println!("{} {}px", resolved.typography.body.family, resolved.typography.body.size_px);
-    apply(&resolved, cx)?;
+    let mut os = theme.context().clone();
+    os.display_backend = native_theme_gpui::display_backend(cx);
+    let light = theme.resolve(&os.clone().with_scheme(Scheme::Light));
+    let dark = theme.resolve(&os.clone().with_scheme(Scheme::Dark));
+    let (other, shown) = if os.scheme == Scheme::Dark {
+        (&light, &dark)
+    } else {
+        (&dark, &light)
+    };
+    apply(other, cx)?;
+    apply(shown, cx)?;
     Ok(())
 }
"#;

/// The file of DIFF_SAMPLE as `DiffFile::path` gives it, and the line of its
/// modified side the Typography page's `Diff` decorates: `let theme =
/// Theme::from_system()?;`, which both sides keep, so the decoration lies
/// over no change fill, and which the Diff shows at rest.
pub(crate) const DIFF_DECORATED_PATH: &str = "src/install.rs";
pub(crate) const DIFF_DECORATED_LINE: usize = 7;

/// The line of DIFF_SAMPLE's modified side whose span the Typography page's
/// `Diff` highlights (`DiffSpanHighlight`), `fn install(cx: &mut App) ->
/// Result<(), Box<dyn std::error::Error>> {`, and the span, the bytes of
/// `install` in it.
pub(crate) const DIFF_SPAN_LINE: usize = 6;
pub(crate) const DIFF_SPAN_RANGE: std::ops::Range<usize> = 3..10;

/// The Markdown source rendered by the `TextView` of the Typography page.
pub(crate) const MARKDOWN_SAMPLE: &str = r#"## What native-theme maps

The connector copies the resolved desktop theme into gpui-component's `Theme`;
see the [project README](https://github.com/tiborgats/native-theme) for the
full list.

```rust
let theme = Theme::from_system_or_default();
let mut os = theme.context().clone();
os.display_backend = display_backend(cx);
apply(&theme.resolve(&os), cx)?;
```

> A preset is never mixed with another platform's: a Linux desktop gets a
> Linux preset, with the matching icon set.

The model's lengths are logical pixels (px<sub>logical</sub>), its areas px<sup>2</sup>.[^1]

[^1]: A footnote: its number links here, and the arrow links back.

| ResolvedTheme | gpui-component Theme |
| --- | --- |
| `layout.corner_radius` | `radius` |
| `typography.monospace.family` | `mono_font_family` |
| `input.field(NONE).min_size[1]` | `geometry::input` height |

- [x] Resolve the desktop's theme
- [ ] Apply it with `native_theme_gpui::apply`
"#;

/// The Markdown source of the HTML tags gpui-base reads in Markdown, under
/// [`MARKDOWN_SAMPLE`]; its picture is not there, so its alt text shows.
pub(crate) const MARKDOWN_HTML_SAMPLE: &str = r#"HTML in Markdown: <code>code</code>, <kbd>Ctrl+C</kbd>, <samp>sample output</samp>, <ins>inserted</ins>, a <var>variable</var> and <a href="https://github.com/tiborgats/native-theme">a link</a>.

<p align="center">A centred paragraph</p>

<dl>
<dt>Preset</dt>
<dd>The theme of one platform</dd>
<dt>Connector</dt>
<dd>The crate that applies a theme to a toolkit</dd>
</dl>

![A picture that is not there](no-such-picture.png)
"#;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// The 0.8.0 theme of the installed choice resolved for an inactive window
/// (`ThemeContext::window_active` false), beside the one installed, for the
/// views of an inactive window (`native_theme_gpui::geometry::title_bar_inactive`).
pub(crate) struct Inactive(pub(crate) Rc<native_theme::ResolvedTheme>);

impl gpui::Global for Inactive {}

/// The system's colours the installed choice was resolved from, for its
/// scheme and contrast (`SystemOverrides::colors_for`); `None` for a preset
/// read without the system's colours.
#[cfg(feature = "widgets")]
pub(crate) struct SystemColors(pub(crate) Option<Rc<native_theme::OsColors>>);

#[cfg(feature = "widgets")]
impl gpui::Global for SystemColors {}

/// [`SystemColors`] of the installed choice: what `TitleBar::system_colors`
/// reads.
#[cfg(feature = "widgets")]
pub(crate) fn system_colors(cx: &App) -> Option<Rc<native_theme::OsColors>> {
    resolved(cx)?;
    cx.try_global::<SystemColors>()
        .and_then(|colors| colors.0.clone())
}

/// What the installed 0.8.0 theme was asked for (`Showcase::try_install`):
/// the context it was resolved in (`Showcase::context`) and the
/// preferences that context was made with -- the OS's with the user's over
/// them (`demo::PreferenceOverrides`) -- which the Preferences sheet and the
/// status bar show, why the theme's contrast is lower than they ask, where
/// it is, and the palette chosen that High contrast set aside, where it set
/// one aside. The connector reads back the context the theme was resolved
/// to (`NativeTheme::accessibility`), whose contrast level the theme may have
/// lowered (docs/archive/v0.8.0-spec.md §6, resolution step 1).
pub(crate) struct Requested {
    pub(crate) context: ThemeContext,
    pub(crate) preferences: AccessibilityPreferences,
    pub(crate) contrast_held: Option<ContrastHeld>,
    pub(crate) palette_set_aside: Option<&'static str>,
}

impl gpui::Global for Requested {}

/// A contrast level the installed 0.8.0 theme was asked for and not resolved
/// at (docs/archive/v0.8.0-spec.md §6, resolution step 1): the level asked, the one
/// used, and whether the palette laid over the theme holds `High` back,
/// which the theme without it reaches in the palette's scheme. Otherwise the
/// theme defines the level asked for in none of its sources, its preset's
/// levels or the system's settings, for the scheme resolved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ContrastHeld {
    pub(crate) asked: Contrast,
    pub(crate) used: Contrast,
    pub(crate) by_palette: bool,
}

impl ContrastHeld {
    /// The sentence the Preferences sheet's High contrast switch says it in.
    pub(crate) fn text(&self) -> String {
        let Self {
            asked,
            used,
            by_palette,
        } = self;
        let why = if *by_palette {
            "the palette laid over the theme holds High back: a palette stays where High is not \
             taken, and the theme without it has High in the palette's scheme"
        } else {
            "the theme defines no such level for the scheme it is resolved in -- neither its \
             preset nor the system's settings state one -- so the nearest level below it is used"
        };
        format!(
            "the theme is resolved at {used:?} contrast, not the {asked:?} asked for: {why} \
             (docs/archive/v0.8.0-spec.md §6, resolution step 1)"
        )
    }
}

/// The accessibility preferences the installed 0.8.0 theme was asked for
/// ([`Requested`]); `None` before a theme was installed.
pub(crate) fn requested_preferences(cx: &App) -> Option<AccessibilityPreferences> {
    cx.native_theme()?.resolved(cx)?;
    cx.try_global::<Requested>()
        .map(|requested| requested.preferences.clone())
}

/// The context the installed 0.8.0 theme was asked to be resolved in
/// ([`Requested`]); `None` before a theme was installed.
pub(crate) fn requested_context(cx: &App) -> Option<&ThemeContext> {
    cx.native_theme()?.resolved(cx)?;
    cx.try_global::<Requested>()
        .map(|requested| &requested.context)
}

/// Why the installed 0.8.0 theme's contrast is lower than its preferences
/// ask ([`Requested`]); `None` where it is not, or no 0.8.0 theme is
/// installed.
pub(crate) fn contrast_held(cx: &App) -> Option<&ContrastHeld> {
    cx.native_theme()?.resolved(cx)?;
    cx.try_global::<Requested>()?.contrast_held.as_ref()
}

/// The palette chosen that High contrast set aside in the installed 0.8.0
/// theme ([`Requested`]): `High` was asked for and the theme has it for the
/// scheme asked, so the theme is resolved without the palette, which comes
/// back once High contrast is off (docs/archive/v0.8.0-spec.md §6, resolution step
/// 1). `None` where no palette is set aside, or no 0.8.0 theme is installed.
pub(crate) fn palette_set_aside(cx: &App) -> Option<&'static str> {
    cx.native_theme()?.resolved(cx)?;
    cx.try_global::<Requested>()?.palette_set_aside
}

/// The sentence the palette Select and the High contrast switch say that
/// High contrast set `palette` aside in ([`palette_set_aside`]).
pub(crate) fn palette_set_aside_text(palette: &str) -> String {
    format!(
        "the palette {palette} is set aside while High contrast is on: the theme has a High \
         level for the scheme asked, and a palette is not laid over it there, so the theme is \
         drawn in its own High contrast colours; {palette} is laid over it again once High \
         contrast is off (docs/archive/v0.8.0-spec.md §6, resolution step 1)"
    )
}

/// The installed 0.8.0 theme for the styled theme's mode, or `None` before
/// `native_theme_gpui::apply` ran.
pub(crate) fn resolved(cx: &App) -> Option<&native_theme::ResolvedTheme> {
    cx.native_theme()?.resolved(cx)
}

/// The tool buttons' variant for the installed 0.8.0 theme,
/// `native_theme_gpui::variants::toolbar_button`; where no theme is installed, or it
/// states a home the builder reads in a form gpui cannot take,
/// `toolkit::variants::ghost_button`, the variant that builder starts from, with no
/// state of the theme's over it. With it, what it is built from, which the
/// tool button's info claims its colours by and which says the home lacked
/// (`info::buttons::ToolVariant`). The fallback is not the flat button's
/// 0.8.0 look ([`ghost_variant`]): it runs only where the toolbar's own homes
/// cannot be drawn, and reports that, and the flat button's outline would
/// draw another element's homes on a tool button.
pub(crate) fn toolbar_variant(cx: &App) -> (ButtonCustomVariant, ToolVariant) {
    match resolved(cx).map(|r| native_theme_gpui::variants::toolbar_button(r, cx)) {
        Some(Ok(variant)) => (variant, ToolVariant::Toolbar),
        Some(Err(unstated)) => (
            native_theme_gpui::toolkit::variants::ghost_button(cx),
            ToolVariant::Ghost(Some(unstated)),
        ),
        None => (
            native_theme_gpui::toolkit::variants::ghost_button(cx),
            ToolVariant::Ghost(None),
        ),
    }
}

/// The flat buttons' variant for the installed 0.8.0 theme,
/// `native_theme_gpui::variants::ghost_button`, edged in the flat button's hovered
/// outline and lettered in its hovered label under the pointer where a rule
/// states each; where no theme is installed, or it states that outline or
/// that label in a form gpui cannot take, `toolkit::variants::ghost_button`, the
/// variant that builder starts from. A Button of it is refined by
/// `native_theme_gpui::geometry::ghost_button_rest` after its box, which fails for the
/// same home and then says so in the Button's info.
pub(crate) fn ghost_variant(cx: &App) -> ButtonCustomVariant {
    resolved(cx)
        .and_then(|r| native_theme_gpui::variants::ghost_button(r, cx).ok())
        .unwrap_or_else(|| native_theme_gpui::toolkit::variants::ghost_button(cx))
}

/// The installed 0.8.0 theme resolved for an inactive window
/// ([`Inactive`]), or `None` before `native_theme_gpui::apply` ran.
pub(crate) fn inactive(cx: &App) -> Option<&native_theme::ResolvedTheme> {
    resolved(cx)?;
    cx.try_global::<Inactive>().map(|inactive| &*inactive.0)
}

/// [`inactive`], shared: what `TitleBar::inactive` keeps.
#[cfg(feature = "widgets")]
pub(crate) fn inactive_shared(cx: &App) -> Option<Rc<native_theme::ResolvedTheme>> {
    resolved(cx)?;
    cx.try_global::<Inactive>()
        .map(|inactive| inactive.0.clone())
}

/// The page's ground, the installed 0.8.0 theme's `colors.window.background`,
/// which a framed view's round corners stand on (`widgets::ViewFrame::ground`);
/// `None` before `native_theme_gpui::apply` ran or where the theme states none.
#[cfg(feature = "widgets")]
pub(crate) fn page_ground(cx: &App) -> Option<gpui::Hsla> {
    value(cx, |r| r.colors.window.background)
        .flatten()
        .map(native_theme_gpui::to_hsla)
}

/// The value `build` gives for the installed 0.8.0 theme, or `None` before
/// `native_theme_gpui::apply` ran.
pub(crate) fn value<T, F: FnOnce(&native_theme::ResolvedTheme) -> T>(
    cx: &App,
    build: F,
) -> Option<T> {
    resolved(cx).map(build)
}

/// One of the four layout metrics of the installed 0.8.0 theme, as `build`
/// (`native_theme_gpui::geometry::widget_gap`, `container_margin`, `window_margin` or
/// `section_gap`) reads it: `None` where the platform specifies none
/// (platform-facts §2.20), and before `native_theme_gpui::apply` ran.
pub(crate) fn metric(
    cx: &App,
    build: fn(&native_theme::ResolvedTheme) -> Mapped<Option<Pixels>>,
) -> Option<Pixels> {
    value(cx, build).and_then(Result::ok).flatten()
}

/// The space between two sections of a page under `r`: `layout.section_gap`,
/// and where the theme states none (macos-tahoe) one line of its body text,
/// the three showcases' own (`native_theme_showcase_support::section_gap`).
pub(crate) fn section_gap_of(r: &native_theme::ResolvedTheme) -> Pixels {
    let stated = native_theme_gpui::geometry::section_gap(r).ok().flatten();
    let line = crate::demo::line_box(&r.typography, &r.typography.body);
    gpui::px(native_theme_showcase_support::section_gap(
        stated.map(f32::from),
        line,
    ))
}

/// [`section_gap_of`] the installed 0.8.0 theme; `None` before
/// `native_theme_gpui::apply` ran.
pub(crate) fn section_gap(cx: &App) -> Option<Pixels> {
    value(cx, section_gap_of)
}

/// How the section gap reads in the showcase's own labels, one the theme
/// does not state as the showcase's own.
pub(crate) fn section_gap_text(cx: &App) -> String {
    let drawn = layout_value(section_gap(cx));
    match metric(cx, native_theme_gpui::geometry::section_gap) {
        Some(_) => drawn,
        None => format!("{drawn}, a line of the body's text, the showcase's own"),
    }
}

/// The refinement a builder of
/// `native_theme_gpui::geometry` produces for the installed 0.8.0
/// theme, or the source it lacks (`Unmapped`); `None` before
/// `native_theme_gpui::apply` ran.
pub(crate) fn geometry<F: FnOnce(&native_theme::ResolvedTheme) -> Mapped<StyleRefinement>>(
    cx: &App,
    build: F,
) -> Option<Mapped<StyleRefinement>> {
    resolved(cx).map(build)
}

/// The colour `pick` gives for the
/// installed 0.8.0 theme, as gpui paints it; `None` before
/// `native_theme_gpui::apply` ran, or where the theme states no such
/// colour (`pick` gives `None`).
#[cfg_attr(
    not(all(test, feature = "gpui-fast", not(feature = "widgets"))),
    expect(
        dead_code,
        reason = "the page groups call it as they move to the 0.8.0 model"
    )
)]
pub(crate) fn color<F: FnOnce(&native_theme::ResolvedTheme) -> Option<native_theme::Color>>(
    cx: &App,
    pick: F,
) -> Option<gpui::Hsla> {
    value(cx, pick).flatten().map(|color| {
        gpui::Hsla::from(gpui::Rgba {
            r: color.r,
            g: color.g,
            b: color.b,
            a: color.a,
        })
    })
}

/// The home a drawing site hands the connector's fill readers. A drawing
/// site draws gpui-component's own where the reader is `Unmapped` and shows
/// no error, so the home is not read there; Widget Info names it.
const DRAWN_FILL: &str = "a fill a showcase drawing site reads";

/// A part's fill as the page draws it: `native_theme_gpui::fill_of`'s colour where the
/// theme states one, `None` where it is unstated, or stated as layers that
/// are all gradients (`Unmapped`, 0.8.0 spec §10 rule 4), gpui-component's own
/// then drawn there.
pub(crate) fn drawn_fill(part: &native_theme::PartStyle) -> Option<gpui::Hsla> {
    native_theme_gpui::fill_of(part, DRAWN_FILL).ok().flatten()
}

/// A part's fill as the page draws it in a state a rule states it for,
/// `native_theme_gpui::state_fill_of`'s colour; `None` where no rule states it, or it is
/// `Unmapped` (0.8.0 spec §10 rule 4), gpui-component's own then drawn there.
pub(crate) fn drawn_state_fill(part: &native_theme::PartStyle) -> Option<gpui::Hsla> {
    native_theme_gpui::state_fill_of(part, DRAWN_FILL)
        .ok()
        .flatten()
}

/// Applies a geometry refinement when one is available; the widget keeps
/// upstream's geometry otherwise.
/// `.native(cx, native_theme_gpui::geometry::button)`: the builder's refinement when
/// the native theme is installed, nothing otherwise. Called straight after
/// the constructor, so any style the call site sets afterwards still wins.
///
/// Every widget in this showcase that has a `geometry` builder takes it, with
/// three kinds of exception, each marked where it occurs: the "Button Sizes"
/// row, which exists to show upstream's own size scale; `ButtonGroup` and
/// `DropdownButton` children, whose joined corners the group manages; and
/// widgets that are not `Styled` (`OtpInput`). `ButtonGroup` and
/// `DropdownButton` children still take `geometry::button_label` on their
/// label; it is their frame the group manages.
pub(crate) trait NativeStyled: Styled + Sized {
    /// `.native(cx, native_theme_gpui::geometry::button)`: the builder's
    /// refinement when a 0.8.0 theme is
    /// installed and states what the builder needs; nothing otherwise, so
    /// the widget keeps upstream's geometry where the theme states none
    /// (0.8.0 spec §10, rule 0).
    fn native(
        self,
        cx: &App,
        build: fn(&native_theme::ResolvedTheme) -> Mapped<StyleRefinement>,
    ) -> Self {
        refined(self, geometry(cx, build).and_then(Result::ok).as_ref())
    }

    /// In a column, at the edge a line starts from: `self_start`, which is
    /// the left whatever the layout direction, or right to left `self_end`.
    fn self_start_dir(self, cx: &App) -> Self {
        if LayoutDirection::global(cx).is_rtl() {
            self.self_end()
        } else {
            self.self_start()
        }
    }

    /// The children of a column at the edge a line starts from, as
    /// [`self_start_dir`](Self::self_start_dir) places one.
    fn items_start_dir(self, cx: &App) -> Self {
        if LayoutDirection::global(cx).is_rtl() {
            self.items_end()
        } else {
            self.items_start()
        }
    }

    /// A box narrower than the column or the block it stands in, which lays
    /// it at the left: right to left at the right, by the room before it.
    fn narrow_dir(self, cx: &App) -> Self {
        if LayoutDirection::global(cx).is_rtl() {
            self.ml_auto()
        } else {
            self
        }
    }

    /// `.demo_frame(cx)`: the one frame this showcase draws around a
    /// demonstration.
    ///
    /// Every card, box and bordered row the showcase draws for its own
    /// purposes goes through this, so they agree with one another and follow
    /// the selected theme instead of a number someone typed once: the colour
    /// is `Theme::border` (the connector fills it from
    /// `colors.window.border`), the radius is `Theme::radius` (from
    /// `layout.corner_radius`), and the line width is the platform's
    /// `layout.border_width` — 0.5 px on macOS and iOS, 1 px
    /// elsewhere. It clips a child that paints its own background to the
    /// edge: on GPUI Fast to the rounded inside (gpui-fast 0.1.15
    /// `src/fast/rounded_clip.rs:68-104`), on official GPUI to the box's rectangle
    /// (gpui-pre 0.3.12 `src/window.rs:2453-2461`, `ContentMask`), where such a
    /// child's square corner shows past the rounded ones.
    ///
    /// A box that stands for a widget takes that widget's border instead —
    /// the List and the Tree take `geometry::list`.
    fn demo_frame(self, cx: &App) -> Self {
        let theme = cx.theme();
        let (colour, radius) = (theme.border, theme.radius);
        self.border(demo_border_width(cx))
            .border_color(colour)
            .rounded(radius)
            .overflow_hidden()
    }
}
impl<W: Styled> NativeStyled for W {}

/// The line width of a frame the showcase draws: the installed 0.8.0
/// theme's `layout.border_width`, or the 1 px `border_1()` asks for where no
/// native theme is installed yet. The fallback is gpui's own width, never a
/// theme value.
pub(crate) fn demo_border_width(cx: &App) -> Pixels {
    value(cx, |r| px(r.layout.border_width)).unwrap_or(px(1.0))
}

/// Hand the images a cache is about to replace back to gpui.
///
/// The connector returns decoded icons (`ImageSource::Render`), which is what
/// keeps an animated icon from blinking through its first pass; each one takes
/// a tile in the window's sprite atlas from the first frame that draws it.
/// On official GPUI 0.3.0 and GPUI Fast 0.1.23 gpui frees an image's tiles once
/// its last handle is dropped and no frame paints it (`src/window.rs`,
/// `WindowImageAtlasCache`); where a handle is kept, `App::drop_image` frees
/// them: at once where no frame paints the image, else once frames stop
/// painting it. The showcase rebuilds these caches on every icon-set change
/// and on every colour change that re-colorizes the icons, and hands each
/// replaced source to `drop_image` here. The other `ImageSource` variants are
/// released through their own `remove_asset`, so a future source shape is
/// handled too.
pub(crate) fn release_sources(
    sources: impl IntoIterator<Item = ImageSource>,
    window: &mut Window,
    cx: &mut App,
) {
    for source in sources {
        match source {
            ImageSource::Render(image) => cx.drop_image(image, Some(window)),
            other => other.remove_asset(cx),
        }
    }
}

pub(crate) fn refined<W: Styled>(widget: W, style: Option<&StyleRefinement>) -> W {
    match style {
        Some(s) => widget.refine_style(s),
        None => widget,
    }
}

/// A row of the showcase's own: gpui-component's `h_flex`, its first child at
/// the edge a line starts from (`LayoutDirection::global`), so right to left
/// its children run from the right.
#[track_caller]
pub(crate) fn h_row(cx: &App) -> Div {
    gpui_component::h_flex().flex_row_dir(cx)
}

/// `v_flex`/[`h_row`] sized by one of the layout accessors, which are `None`
/// wherever the platform specifies nothing (platform-facts §2.20). Where it
/// is `None` no gap is set, so none is drawn: nothing native is known to
/// set, and the showcase invents none, but between sections
/// ([`section_gap_of`]). Every bundled preset states
/// `widget_gap` and `window_margin`; macos-tahoe and macos-golden-gate state no
/// `section_gap` (nor `container_margin`).
pub(crate) fn with_gap<W: Styled>(widget: W, gap: Option<Pixels>) -> W {
    match gap {
        Some(g) => widget.gap(g),
        None => widget,
    }
}

/// A box `id` that scrolls `content` vertically: the structure
/// gpui-component's `Scrollable` builds (scroll/scrollable.rs:155-229, a
/// root the caller sizes, a scroll area filling it, the content at least the
/// area's height, the scrollbar laid over the root; this one leaves out the root's flex
/// column, :205-209, and the `gpui_base::ScrollBounce` 0.9.1 wraps the area in, :211-217),
/// on the application's own `handle`, so the content keeps `native_theme_gpui::geometry::scrollbar_gutter`'s
/// strip of the installed 0.8.0 theme free only while it overflows the area;
/// none where the theme states no scroll bar the builder can take, as
/// upstream's `Scrollable` keeps none (0.8.0 spec §10, rule 0). gpui-base hides the bar while the
/// content fits (gpui-base src/scrollbar.rs:1570-1575), and the platform's
/// bar then takes no room either. The strip follows the last layout's
/// overflow; a frame whose layout changes it calls `relayout`, which asks
/// the view for another frame. Right to left the bar and the strip are at
/// the left, the bar gpui-base's own placed there
/// (`gpui_base::Scrollbar::placement`), laid over the root as
/// gpui-component's (`ScrollableElement::vertical_scrollbar`), which takes no
/// placement.
pub(crate) fn gutter_scroll(
    id: &'static str,
    handle: &gpui::ScrollHandle,
    content: Div,
    relayout: impl Fn(&mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    use gpui::{InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _};
    use gpui_base::{Scrollbar, ScrollbarAxis, ScrollbarPlacement};
    use gpui_component::{InteractiveElementExt as _, scroll::ScrollableElement as _};
    let overflows = |h: &gpui::ScrollHandle| h.max_offset().y > px(0.);
    let reserved = overflows(handle);
    let rtl = LayoutDirection::global(cx).is_rtl();
    let content = if reserved {
        let mut gutter = geometry(cx, native_theme_gpui::geometry::scrollbar_gutter)
            .and_then(Result::ok)
            .unwrap_or_default();
        if rtl {
            gutter.padding.left = gutter.padding.right.take();
        }
        refined(content, Some(&gutter))
    } else {
        content
    };
    let watched = handle.clone();
    // Clipped on the scrolled axis, as upstream's root (scrollable.rs:271-306):
    // a flex item that is not keeps its content's height as its minimum and
    // grows to it instead of scrolling.
    let area = gpui::div().id(id).relative().overflow_y_hidden().child(
        gpui::div()
            .id("scroll-area")
            .size_full()
            .flex()
            .flex_col()
            .track_scroll(handle)
            .overflow_y_scroll()
            .lock_scroll_axis()
            .child(content.flex_none().h_auto().min_h_full()),
    );
    let area = if rtl {
        let bar = Scrollbar::vertical(handle)
            .id("scrollbar")
            .placement(ScrollbarPlacement::BottomLeft)
            .viewport_from_layout();
        Scrollbar::bind_scroll_parent(area, Rc::new(handle.clone()), ScrollbarAxis::Vertical)
            .child(gpui::div().absolute().inset_0().child(bar))
    } else {
        area.vertical_scrollbar(handle)
    };
    area.child(
        gpui::canvas(
            move |_, _, cx| {
                if overflows(&watched) != reserved {
                    relayout(cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0(),
    )
}

/// `widget` padded on every side by one of the layout accessors, and not at
/// all where it is `None`, as [`with_gap`] spaces.
pub(crate) fn with_padding<W: Styled>(widget: W, padding: Option<Pixels>) -> W {
    match padding {
        Some(p) => widget.p(p),
        None => widget,
    }
}

/// How a layout accessor's value reads in the showcase's own labels.
pub(crate) fn layout_value(value: Option<Pixels>) -> String {
    match value {
        Some(v) => format!("{}px", v.as_f32()),
        None => "unspecified by the platform".into(),
    }
}

// ---------------------------------------------------------------------------
// Icon loading helper
// ---------------------------------------------------------------------------

/// Where an icon was loaded from.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum IconSource {
    /// Loaded from the OS/desktop icon theme (e.g. Breeze, Adwaita, SF Symbols).
    System,
    /// Bundled icon set (material or lucide) used directly.
    Bundled,
    /// The set has no icon for it. No other set's icon stands in: the
    /// loaders return `None` rather than substitute one.
    NotFound,
}

/// Parse a dropdown display string back into an `IconSetChoice`.
///
/// The GPUI dropdown gives us a display string, and we need to reconstruct
/// the corresponding `IconSetChoice`.  The "gpui-component built-in (Lucide)"
/// entry is GPUI-specific and maps to `Lucide` (the caller handles the
/// gpui-builtin distinction separately via display string check).
pub(crate) fn parse_icon_set_choice(display: &str) -> IconSetChoice {
    if let Some(inner) = display
        .strip_prefix("default (")
        .and_then(|s| s.strip_suffix(')'))
    {
        IconSetChoice::Default(inner.to_string())
    } else if display.starts_with("system (") {
        IconSetChoice::System
    } else if display == "gpui-component built-in (Lucide)" || display == "Lucide (bundled)" {
        IconSetChoice::Lucide
    } else if display == "Material (bundled)" {
        IconSetChoice::Material
    } else {
        // Bare name = installed freedesktop theme (e.g. "breeze", "Papirus")
        IconSetChoice::Freedesktop(display.to_string())
    }
}

/// Whether `set` is one of the platforms' own icon sets -- freedesktop, SF
/// Symbols, Segoe Fluent -- whose loaders colour a symbolic icon as they
/// load it (`color_opt`), where a bundled set's SVGs are coloured as they
/// are drawn (`Showcase::rebuild_icon_caches`).
pub(crate) fn is_system_set(set: IconSet) -> bool {
    matches!(
        set,
        IconSet::Freedesktop | IconSet::SfSymbols | IconSet::SegoeFluent
    )
}

/// The desktop's settings, read: `native_theme_gpui::Theme::from_system`, which
/// `default` installs. Counted in the self-tests (`SYSTEM_READS`).
pub(crate) fn read_system_theme() -> native_theme::Result<native_theme::Theme> {
    #[cfg(test)]
    SYSTEM_READS.with(|reads| reads.set(reads.get().saturating_add(1)));
    native_theme::Theme::from_system()
}

#[cfg(test)]
thread_local! {
    /// How often the showcase read the desktop's theme
    /// (`read_system_theme`) on this thread; a test reads how much an action
    /// adds to it.
    pub(crate) static SYSTEM_READS: Cell<usize> = const { Cell::new(0) };
    /// How often the showcase loaded a set's icons (`load_all_icons`) on
    /// this thread; a test reads how much an action adds to it.
    pub(crate) static ICON_LOADS: Cell<usize> = const { Cell::new(0) };
}

/// Pre-load the icon of each of the 42 `IconRole`s from the given icon set,
/// tracking its source.
///
/// `theme`: the freedesktop theme a freedesktop set loads from
/// (`Showcase::freedesktop_theme`), the system's own where `None`; the
/// loader looks each role's name up itself (native-theme
/// `FreedesktopLoader::load`), which loads nothing off Linux.
/// `scheme_colors`: the installed theme's colours for a freedesktop icon's
/// `current-color-scheme` style sheet (`IconColors::from_theme`, shared spec
/// §3.4), the method `native_theme_gpui::icons::themed_icon_to_image_source`
/// loads with, here for the set and icon theme the page's row chooses.
pub(crate) fn load_all_icons(
    icon_set: IconSet,
    theme: Option<&str>,
    fg_color: Option<native_theme::Color>,
    scheme_colors: Option<native_theme::icons::IconColors>,
) -> Vec<(IconRole, Option<IconData>, IconSource)> {
    #[cfg(test)]
    ICON_LOADS.with(|loads| loads.set(loads.get().saturating_add(1)));
    let is_system_set = is_system_set(icon_set);

    IconRole::ALL
        .iter()
        .map(|role| {
            let data = role_icon(*role, icon_set, theme, fg_color, scheme_colors);
            let source = match (&data, is_system_set) {
                (None, _) => IconSource::NotFound,
                (Some(_), false) => IconSource::Bundled,
                (Some(_), true) => IconSource::System,
            };
            (*role, data, source)
        })
        .collect()
}

/// `role`'s icon of `icon_set`, as [`load_all_icons`] loads it.
fn role_icon(
    role: IconRole,
    icon_set: IconSet,
    theme: Option<&str>,
    fg_color: Option<native_theme::Color>,
    scheme_colors: Option<native_theme::icons::IconColors>,
) -> Option<IconData> {
    match icon_set {
        IconSet::Freedesktop => {
            let mut loader = FreedesktopLoader::new(role).color_opt(fg_color);
            if let Some(colors) = scheme_colors {
                loader = loader.scheme_colors(colors);
            }
            match theme {
                Some(theme) => loader.theme(theme).load(),
                None => loader.load(),
            }
        }
        IconSet::Material => MaterialLoader::new(role).load(),
        IconSet::Lucide => LucideLoader::new(role).load(),
        IconSet::SfSymbols => SfSymbolsLoader::new(role).color_opt(fg_color).load(),
        IconSet::SegoeFluent => SegoeFluentLoader::new(role).color_opt(fg_color).load(),
        _ => None,
    }
}

/// What a mask makes of each of `icons`, [`load_all_icons`]' for the same
/// set, theme and colours, in their order: judged as loaded in `fg_color`
/// made opaque ([`for_a_mask`]), so loaded once more where it is translucent.
pub(crate) fn role_icon_masks(
    icons: &[(IconRole, Option<IconData>, IconSource)],
    icon_set: IconSet,
    theme: Option<&str>,
    fg_color: Option<native_theme::Color>,
    scheme_colors: Option<native_theme::icons::IconColors>,
) -> Vec<IconMask> {
    let opaque = for_a_mask(icon_set, fg_color);
    icons
        .iter()
        .map(|(role, data, _)| match opaque {
            Some(_) => role_icon(*role, icon_set, theme, opaque, scheme_colors)
                .as_ref()
                .map(IconMask::of),
            None => data.as_ref().map(IconMask::of),
        })
        .map(Option::unwrap_or_default)
        .collect()
}

/// `fg_color` made opaque, where a system set's loaders would lay its alpha
/// in the icon: the text colour a mask is drawn in lays it, so an icon loaded
/// for a mask holds none. `None` where the icon drawn as an image serves a
/// mask too.
pub(crate) fn for_a_mask(
    icon_set: IconSet,
    fg_color: Option<native_theme::Color>,
) -> Option<native_theme::Color> {
    fg_color
        .filter(|color| is_system_set(icon_set) && color.a < 1.0)
        .map(|color| color.with_alpha(1.0))
}

/// Check if the given icon set name matches the current platform.
pub(crate) fn is_native_icon_set(name: &str) -> bool {
    match name {
        "freedesktop" => cfg!(target_os = "linux"),
        "sf-symbols" => cfg!(any(target_os = "macos", target_os = "ios")),
        "segoe-fluent" => cfg!(target_os = "windows"),
        "material" | "lucide" | "gpui-builtin" => true, // bundled, always available
        _ => false,
    }
}

/// The `IconRole` the gallery shows `icon` under, and loads it by: the
/// first of `IconRole::ALL` whose `native_theme_gpui::icons::icon_name` is
/// `icon`, so where two roles map to one icon (`DialogError` and
/// `StatusError` to `CircleX`) the first listed wins; `None` where no role
/// maps to it. `IconName` has no `PartialEq`, so the two are compared by
/// their asset paths.
pub(crate) fn role_for_gpui_icon(icon: &IconName) -> Option<IconRole> {
    let path = icon.clone().path();
    IconRole::ALL.iter().copied().find(|role| {
        native_theme_gpui::icons::icon_name(*role).is_some_and(|named| named.path() == path)
    })
}

/// The 108 gpui-component 1.2.0 IconName variants shown in the gallery.
pub(crate) const GPUI_ICONS: &[(&str, IconName)] = &[
    ("ALargeSmall", IconName::ALargeSmall),
    ("ArrowDown", IconName::ArrowDown),
    ("ArrowLeft", IconName::ArrowLeft),
    ("ArrowRight", IconName::ArrowRight),
    ("ArrowUp", IconName::ArrowUp),
    ("Asterisk", IconName::Asterisk),
    ("Ban", IconName::Ban),
    ("Battery", IconName::Battery),
    ("BatteryCharging", IconName::BatteryCharging),
    ("BatteryFull", IconName::BatteryFull),
    ("BatteryLow", IconName::BatteryLow),
    ("BatteryMedium", IconName::BatteryMedium),
    ("BatteryWarning", IconName::BatteryWarning),
    ("Bell", IconName::Bell),
    ("BookOpen", IconName::BookOpen),
    ("Bot", IconName::Bot),
    ("Building2", IconName::Building2),
    ("Calendar", IconName::Calendar),
    ("CaseSensitive", IconName::CaseSensitive),
    ("ChartPie", IconName::ChartPie),
    ("Check", IconName::Check),
    ("ChevronDown", IconName::ChevronDown),
    ("ChevronLeft", IconName::ChevronLeft),
    ("ChevronRight", IconName::ChevronRight),
    ("ChevronsUpDown", IconName::ChevronsUpDown),
    ("ChevronUp", IconName::ChevronUp),
    ("CircleAlert", IconName::CircleAlert),
    ("CircleCheck", IconName::CircleCheck),
    ("CircleUser", IconName::CircleUser),
    ("CircleX", IconName::CircleX),
    ("Close", IconName::Close),
    ("Copy", IconName::Copy),
    ("Cpu", IconName::Cpu),
    ("Dash", IconName::Dash),
    ("Delete", IconName::Delete),
    ("Ellipsis", IconName::Ellipsis),
    ("EllipsisVertical", IconName::EllipsisVertical),
    ("ExternalLink", IconName::ExternalLink),
    ("Eye", IconName::Eye),
    ("EyeOff", IconName::EyeOff),
    ("File", IconName::File),
    ("FileText", IconName::FileText),
    ("Folder", IconName::Folder),
    ("FolderClosed", IconName::FolderClosed),
    ("FolderOpen", IconName::FolderOpen),
    ("Frame", IconName::Frame),
    ("GalleryVerticalEnd", IconName::GalleryVerticalEnd),
    ("Github", IconName::Github),
    ("Globe", IconName::Globe),
    ("HardDrive", IconName::HardDrive),
    ("Heart", IconName::Heart),
    ("HeartOff", IconName::HeartOff),
    ("Inbox", IconName::Inbox),
    ("Info", IconName::Info),
    ("Inspector", IconName::Inspector),
    ("LayoutDashboard", IconName::LayoutDashboard),
    ("Loader", IconName::Loader),
    ("LoaderCircle", IconName::LoaderCircle),
    ("Map", IconName::Map),
    ("Maximize", IconName::Maximize),
    ("MemoryStick", IconName::MemoryStick),
    ("Menu", IconName::Menu),
    ("Mic", IconName::Mic),
    ("Minimize", IconName::Minimize),
    ("Minus", IconName::Minus),
    ("Moon", IconName::Moon),
    ("Network", IconName::Network),
    ("Palette", IconName::Palette),
    ("PanelBottom", IconName::PanelBottom),
    ("PanelBottomOpen", IconName::PanelBottomOpen),
    ("PanelLeft", IconName::PanelLeft),
    ("PanelLeftClose", IconName::PanelLeftClose),
    ("PanelLeftOpen", IconName::PanelLeftOpen),
    ("PanelRight", IconName::PanelRight),
    ("PanelRightClose", IconName::PanelRightClose),
    ("PanelRightOpen", IconName::PanelRightOpen),
    ("Pause", IconName::Pause),
    ("Play", IconName::Play),
    ("Plus", IconName::Plus),
    ("Redo", IconName::Redo),
    ("Redo2", IconName::Redo2),
    ("RefreshCw", IconName::RefreshCw),
    ("Regex", IconName::Regex),
    ("Replace", IconName::Replace),
    ("ResizeCorner", IconName::ResizeCorner),
    ("RotateCw", IconName::RotateCw),
    ("Search", IconName::Search),
    ("Settings", IconName::Settings),
    ("Settings2", IconName::Settings2),
    ("SortAscending", IconName::SortAscending),
    ("SortDescending", IconName::SortDescending),
    ("Square", IconName::Square),
    ("SquareTerminal", IconName::SquareTerminal),
    ("Star", IconName::Star),
    ("StarFill", IconName::StarFill),
    ("StarOff", IconName::StarOff),
    ("Sun", IconName::Sun),
    ("ThumbsDown", IconName::ThumbsDown),
    ("ThumbsUp", IconName::ThumbsUp),
    ("TriangleAlert", IconName::TriangleAlert),
    ("Undo", IconName::Undo),
    ("Undo2", IconName::Undo2),
    ("User", IconName::User),
    ("WindowClose", IconName::WindowClose),
    ("WindowMaximize", IconName::WindowMaximize),
    ("WindowMinimize", IconName::WindowMinimize),
    ("WindowRestore", IconName::WindowRestore),
    ("WholeWord", IconName::WholeWord),
];

/// Pre-load native-theme icons for gpui-component IconName variants that have a
/// corresponding IconRole. Returns (name, IconName, Option<role>, Option<data>, source).
pub(crate) type IconEntry = (
    &'static str,
    IconName,
    Option<IconRole>,
    Option<IconData>,
    IconSource,
);

/// What a mask of one colour, which an `Icon` is drawn as, makes of a loaded
/// icon, judged once, where the icon is loaded. The default is an icon no
/// mask carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct IconMask {
    /// The SVG a mask carries the icon by: its own, or one with its pixels
    /// in it (`native_theme_gpui::icons::mask_svg`).
    pub(crate) svg: Option<Cow<'static, [u8]>>,
    /// Whether the icon's one colour is its own
    /// (`native_theme_gpui::icons::has_own_colour`), which a mask takes from
    /// it, so it is drawn as an image where an image is taken.
    pub(crate) own_colour: bool,
    /// The SVG an icon drawn as an image is rasterized from, at the size it
    /// is drawn at ([`RasterIcon::at`]); `None` for one a mask draws, and for
    /// pixels, which have a size of their own.
    pub(crate) image: Option<Cow<'static, [u8]>>,
}

impl IconMask {
    /// The judgement of `data`. An SVG not judged, in a build without
    /// `svg-rasterize`, counts as one a mask carries.
    pub(crate) fn of(data: &IconData) -> Self {
        let svg = match data {
            IconData::Svg(svg) if mask_drawable(data) != Some(false) => Some(svg.clone()),
            #[cfg(feature = "svg-rasterize")]
            IconData::Rgba(_) => {
                native_theme_gpui::icons::mask_svg(data).map(|svg| Cow::Owned(svg.into_owned()))
            }
            _ => None,
        };
        #[cfg(feature = "svg-rasterize")]
        let own_colour = native_theme_gpui::icons::has_own_colour(data);
        #[cfg(not(feature = "svg-rasterize"))]
        let own_colour = false;
        let image = match data {
            IconData::Svg(image) if own_colour || svg.is_none() => Some(image.clone()),
            _ => None,
        };
        Self {
            svg,
            own_colour,
            image,
        }
    }
}

/// The gallery's entries as `load_gpui_icons` loads them, and, in the same
/// order, what a mask makes of each.
pub(crate) type GpuiIconsLoad = (Vec<IconEntry>, Vec<IconMask>);

/// The size an SF Symbol, in points, and a Segoe Fluent glyph, in pixels for
/// a display of two to one, are loaded at for a mask, which gpui draws at
/// twice the device pixels it is shown at (gpui svg_renderer.rs,
/// `SMOOTH_SVG_SCALE_FACTOR`): that of an icon of 24 px; a smaller one is
/// scaled down from it, a larger one up.
const SYMBOL_MASK_SIZE: u32 = 48;
const GLYPH_MASK_SIZE: u32 = 96;

/// Pre-load native-theme icons for gpui-component IconName variants, and
/// judge each.
///
/// The lookup is the connector's
/// (`native_theme_gpui::icons::load_gpui_icon_with_scheme`): each name by the
/// connector's table, at the page's size (the loader's own), any icon the
/// set has. An SF Symbol and a Segoe Fluent glyph, which are pixels, are
/// looked up once more as a mask draws them, and a system set's icon in a
/// translucent `fg_color` in that colour made opaque ([`for_a_mask`]).
/// `theme`: the freedesktop theme a freedesktop set loads from
/// (`Showcase::freedesktop_theme`), the system's own where `None`, and
/// `scheme_colors` the installed theme's colours for a freedesktop icon's
/// style sheet, as `load_all_icons` takes both: a light theme's icons are
/// drawn in its text colour whichever of the light and dark icon themes the
/// files come from.
pub(crate) fn load_gpui_icons(
    icon_set: Option<IconSet>,
    theme: Option<&str>,
    fg_color: Option<native_theme::Color>,
    scheme_colors: Option<native_theme::icons::IconColors>,
) -> GpuiIconsLoad {
    let Some(icon_set) = icon_set else {
        // "gpui-builtin" — no native-theme data loaded
        let entries = GPUI_ICONS
            .iter()
            .map(|(name, icon)| {
                let role = role_for_gpui_icon(icon);
                (*name, icon.clone(), role, None, IconSource::Bundled)
            })
            .collect();
        return (entries, vec![IconMask::default(); GPUI_ICONS.len()]);
    };

    let is_system_set = is_system_set(icon_set);
    let source_of = |data: &Option<IconData>| match data {
        None => IconSource::NotFound,
        Some(_) if is_system_set => IconSource::System,
        Some(_) => IconSource::Bundled,
    };

    // On Linux with freedesktop, pick the theme once for the whole batch:
    // `theme`, else the system's. No theme where the system's cannot be
    // detected: then no icon loads.
    #[cfg(target_os = "linux")]
    let fd_theme = if icon_set == IconSet::Freedesktop {
        theme
            .map(|s| s.to_string())
            .or_else(|| system_icon_theme().ok())
    } else {
        None
    };
    #[cfg(not(target_os = "linux"))]
    let fd_theme: Option<String> = {
        let _ = theme;
        None
    };
    let no_theme = icon_set == IconSet::Freedesktop && fd_theme.is_none();
    let opaque = for_a_mask(icon_set, fg_color);

    GPUI_ICONS
        .iter()
        .map(|(name, icon)| {
            let role = role_for_gpui_icon(icon);
            let look = |size: Option<u32>, color, usage| {
                if no_theme {
                    return None;
                }
                load_gpui_icon_with_scheme(
                    icon.clone(),
                    icon_set,
                    fd_theme.as_deref(),
                    size,
                    color,
                    scheme_colors,
                    usage,
                )
                .map(|found| found.data)
            };
            let data = look(None, fg_color, IconUse::Any);
            let mask_size = match icon_set {
                IconSet::SfSymbols => Some(SYMBOL_MASK_SIZE),
                IconSet::SegoeFluent => Some(GLYPH_MASK_SIZE),
                _ => None,
            };
            let for_mask = match mask_size {
                Some(_) => look(mask_size, opaque.or(fg_color), IconUse::Mask),
                None if opaque.is_some() => look(None, opaque, IconUse::Any),
                None => data.clone(),
            };
            let mask = for_mask.as_ref().map(IconMask::of).unwrap_or_default();
            let source = source_of(&data);
            ((*name, icon.clone(), role, data, source), mask)
        })
        .unzip()
}

/// One of the chrome's own icons -- a toolbar button's, the status bar's
/// side-panel toggle's, a command-palette entry's, a Layout page Sidebar
/// sample item's -- as the chosen icon theme gives it. Icon themes are never
/// mixed: where the chosen one has no icon for it, nothing is drawn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ChromeIcon {
    /// gpui-component's own icon of this name, its built-in set being the
    /// one chosen: its IconName's name, or its asset path where the gallery
    /// does not list it.
    Builtin(SharedString),
    /// The chosen set's icon for the IconName of this name as an SVG a mask
    /// of one colour carries (`IconMask::svg`): the SVG the Icons page loads
    /// (`load_gpui_icons`), or one with the pixels of an SF Symbol, a Segoe
    /// Fluent glyph or a raster icon of one colour in it.
    Loaded(&'static str, Cow<'static, [u8]>),
    /// The chosen set's icon for the IconName of this name that keeps its own
    /// colours: in several, as pixels (a stock icon of Windows, a freedesktop
    /// theme's raster icon) or as an SVG, which a mask would show as a
    /// silhouette
    /// (native_theme_gpui::icons::mask_drawable), or in one that is not the
    /// text's (native_theme_gpui::icons::has_own_colour). It is
    /// the Icons page's decoded image of it (`Showcase::gpui_icon_sources`,
    /// `loaded_icon_sources`), drawn as that page draws one, with
    /// `gpui::img`: an `Icon` takes a path or SVG bytes alone (icon.rs,
    /// `IconSource`).
    Raster(&'static str, RasterIcon),
    /// The chosen set holds no icon for the IconName of this name: none at
    /// all, or pixels that did not decode into an image.
    Missing(&'static str),
    /// An IconName, by its asset path, that the Icons page's gallery does
    /// not list, so no set other than gpui-component's own was asked for it.
    Unlisted(SharedString),
}

/// A raster icon as gpui draws it: the decoded image the Icons page keeps
/// for it (`Showcase::rebuild_icon_caches`), which a rebuild of that cache
/// releases. A chrome icon is looked up again every frame, so it never
/// holds an image past that rebuild. Beside it the SVG a mask carries the
/// icon by, where its one colour is its own: what a widget that takes an
/// `Icon` and nothing else draws it by (`ChromeIcon::svg_only`). Last the
/// SVG it is rasterized from at the size it is drawn at (`IconMask::image`).
#[derive(Clone)]
pub(crate) struct RasterIcon(
    ImageSource,
    Option<Cow<'static, [u8]>>,
    Option<Cow<'static, [u8]>>,
);

impl RasterIcon {
    /// Its image drawn `side` wide and high in `window`: an SVG rasterized
    /// at that many device pixels, kept in [`SizedImages`]. The Icons page's
    /// image shrunk to a third of its side would lose the lines gpui takes
    /// no sample of: all of Breeze's trash can at 16 px but two dots.
    pub(crate) fn at(&self, side: Pixels, window: &Window, cx: &mut App) -> ImageSource {
        let Some(svg) = self.2.as_ref().filter(|_| cfg!(feature = "svg-rasterize")) else {
            return self.0.clone();
        };
        let device = (side.as_f32() * window.scale_factor()).round().max(1.) as u32;
        let images = &mut cx.default_global::<SizedImages>().0;
        images
            .entry((svg.clone(), device))
            .or_insert_with(|| {
                let svg = IconData::Svg(svg.clone());
                native_theme_gpui::icons::to_image_source(&svg, None, Some(device))
            })
            .clone()
            .unwrap_or_else(|| self.0.clone())
    }
}

/// The images [`RasterIcon::at`] made, by their SVG and their side in device
/// pixels, until `Showcase::rebuild_icon_caches` releases them.
#[derive(Default)]
pub(crate) struct SizedImages(HashMap<(Cow<'static, [u8]>, u32), Option<ImageSource>>);

impl gpui::Global for SizedImages {}

impl SizedImages {
    /// Every image kept so far, which are kept no longer.
    pub(crate) fn take(cx: &mut App) -> impl Iterator<Item = ImageSource> + use<> {
        std::mem::take(cx.default_global::<Self>())
            .0
            .into_values()
            .flatten()
    }
}

impl PartialEq for RasterIcon {
    /// The same decoded image: gpui's sources compare by nothing else.
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (ImageSource::Render(a), ImageSource::Render(b)) => std::sync::Arc::ptr_eq(a, b),
            (ImageSource::Image(a), ImageSource::Image(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl std::fmt::Debug for RasterIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RasterIcon")
    }
}

impl ChromeIcon {
    /// The chrome's icon for `icon`: `icons` are the chosen set's, as
    /// `load_gpui_icons` loaded them, `sources` their decoded images and
    /// `masks` their judgements in the same order
    /// (`Showcase::gpui_icon_sources`, `Showcase::gpui_icon_masks`), and
    /// `builtin` is whether that set is gpui-component's own. With another
    /// set chosen, an IconName the
    /// gallery does not list is `Unlisted`: nothing was loaded for it.
    pub(crate) fn of(
        icons: &[IconEntry],
        sources: &[Option<ImageSource>],
        masks: &[IconMask],
        builtin: bool,
        icon: &IconName,
    ) -> Self {
        let path = icon.clone().path();
        let listed = icons
            .iter()
            .enumerate()
            .find(|(_, (_, i, ..))| i.clone().path() == path);
        match listed {
            Some((_, (name, ..))) if builtin => Self::Builtin((*name).into()),
            None if builtin => Self::Builtin(path),
            Some((ix, (name, _, _, Some(_), _))) => Self::loaded(name, sources, masks, ix),
            Some((_, (name, ..))) => Self::Missing(name),
            None => Self::Unlisted(path),
        }
    }

    /// The loaded icon `name` at `ix` of the decoded images `sources` and
    /// their judgements `masks`: as a mask draws it, or, where none carries
    /// it or its one colour is its own, its image; `Missing` where that did
    /// not decode.
    pub(crate) fn loaded(
        name: &'static str,
        sources: &[Option<ImageSource>],
        masks: &[IconMask],
        ix: usize,
    ) -> Self {
        let mask = masks.get(ix).cloned().unwrap_or_default();
        match (mask.svg, sources.get(ix)) {
            (Some(svg), _) if !mask.own_colour => Self::Loaded(name, svg),
            (svg, Some(Some(source))) => {
                Self::Raster(name, RasterIcon(source.clone(), svg, mask.image))
            }
            (Some(svg), _) => Self::Loaded(name, svg),
            (None, _) => Self::Missing(name),
        }
    }

    /// Whether the chosen set gives an icon to draw.
    pub(crate) fn shown(&self) -> bool {
        !matches!(self, Self::Missing(_) | Self::Unlisted(_))
    }

    /// Whether the icon is drawn as an image, in its own colours, not as a
    /// mask in its widget's text colour.
    pub(crate) fn is_raster(&self) -> bool {
        matches!(self, Self::Raster(..))
    }

    /// This icon on a disabled button: one whose one colour is its own as a
    /// mask, in the button's disabled colour as its other icons are, since an
    /// image would stay in its full colour; one in several colours stays one.
    pub(crate) fn disabled(self) -> Self {
        match self {
            Self::Raster(name, RasterIcon(_, Some(svg), _)) => Self::Loaded(name, svg),
            other => other,
        }
    }

    /// This icon for a widget that takes an `Icon` and nothing else -- a
    /// `Toggle`'s, a `CommandItem`'s, an `Alert`'s, a `StepperItem`'s, a
    /// `SidebarMenuItem`'s, a `Button`'s icon beside its label
    /// (`ButtonIcon`): an icon in several colours is `Missing` there, since an
    /// `Icon` draws a path or SVG bytes alone (icon.rs, `IconSource`), as a
    /// mask of one colour, and the
    /// widget shows what it shows where the set has none. An icon whose one
    /// colour is its own is drawn there in the widget's.
    pub(crate) fn svg_only(self) -> Self {
        match self {
            Self::Raster(name, RasterIcon(_, Some(svg), _)) => Self::Loaded(name, svg),
            Self::Raster(name, _) => Self::Missing(name),
            other => other,
        }
    }
}

/// An icon a page sample shows: gpui-component's `icon` as the chosen icon
/// theme, named `set`, gives it (`drawn`), looked up as the chrome's icons
/// are (`Showcase::sample_icon`). Where that theme has none, the sample
/// draws none and its info says so -- never another icon theme's.
#[derive(Clone)]
pub(crate) struct SampleIcon {
    pub(crate) icon: IconName,
    pub(crate) drawn: ChromeIcon,
    pub(crate) set: SharedString,
}

impl SampleIcon {
    /// Whether the chosen icon theme gives the sample an icon to draw.
    pub(crate) fn shown(&self) -> bool {
        self.drawn.shown()
    }

    /// Whether the sample's icon is drawn as an image, in its own colours
    /// (`ChromeIcon::is_raster`).
    pub(crate) fn is_raster(&self) -> bool {
        self.drawn.is_raster()
    }

    /// What the sample's info says its icon is, `absent` being what the
    /// sample shows where the chosen icon theme has none.
    pub(crate) fn note(&self, absent: &str) -> String {
        crate::info::chrome::chrome_icon_note(&self.drawn, &self.set, absent)
    }
}

/// The icons of the Overlays page's dialogs, of the chosen icon theme: the
/// Dialog's beside its description and the AlertDialog's.
pub(crate) struct DialogIcons {
    pub(crate) dialog: SampleIcon,
    pub(crate) alert: SampleIcon,
}

/// The dialogs' icons as the view last set them, which it does as each
/// frame starts: gpui-component's `WindowState` root plugin builds a dialog
/// anew for every frame, from a builder that cannot borrow the view (root.rs,
/// `WindowState::dialog_layer`), so
/// this is how a dialog shows the icon theme installed now, not the one it
/// opened under.
#[derive(Clone, Default)]
pub(crate) struct SharedDialogIcons(Rc<Cell<Option<Rc<DialogIcons>>>>);

impl SharedDialogIcons {
    pub(crate) fn set(&self, icons: DialogIcons) {
        self.0.set(Some(Rc::new(icons)));
    }

    /// The icons last set; `None` before the first frame.
    pub(crate) fn get(&self) -> Option<Rc<DialogIcons>> {
        let icons = self.0.take();
        self.0.set(icons.clone());
        icons
    }
}

// ---------------------------------------------------------------------------
// Sample Table Delegate (for Data page)
// ---------------------------------------------------------------------------

/// The Data page's table state: with the `widgets` feature over
/// `widgets::TableMirror`, which lays the columns from the right while the
/// showcase is laid out from right to left
/// (`demo::set_layout_direction`), else as the delegate gives them.
#[cfg(feature = "widgets")]
pub(crate) type SampleTableState =
    TableState<native_theme_gpui::widgets::TableMirror<SampleTableDelegate>>;
/// The Data page's table state.
#[cfg(not(feature = "widgets"))]
pub(crate) type SampleTableState = TableState<SampleTableDelegate>;

/// The Data page's table's delegate in `state`.
pub(crate) fn sample_table(state: &SampleTableState) -> &SampleTableDelegate {
    #[cfg(feature = "widgets")]
    {
        state.delegate().source()
    }
    #[cfg(not(feature = "widgets"))]
    {
        state.delegate()
    }
}

/// The Data page's table's delegate in `state`, to change.
pub(crate) fn sample_table_mut(state: &mut SampleTableState) -> &mut SampleTableDelegate {
    #[cfg(feature = "widgets")]
    {
        state.delegate_mut().source_mut()
    }
    #[cfg(not(feature = "widgets"))]
    {
        state.delegate_mut()
    }
}

/// The Data page's `DataTable`'s disabled row, by its place in the rows as
/// given (`SampleTableDelegate::unsorted`): the fourth, whose person is
/// offline.
pub(crate) const DISABLED_TABLE_ROW: usize = 3;

/// The Data page's `DataTable` rows, and what the table's events said about
/// them.
///
/// A row's info has to say what the table paints on it, and the table
/// renders its rows from inside its own update, so the delegate cannot ask
/// it (table/state.rs, `TableState::render_table_row`). The showcase keeps
/// these fields in step with the table's events instead
/// (`SampleTableDelegate::follow`).
pub(crate) struct SampleTableDelegate {
    pub(crate) ui: Entity<InfoRegistry>,
    pub(crate) columns: Vec<Column>,
    /// The rows in the order the table shows them.
    pub(crate) rows: Vec<[SharedString; 3]>,
    /// The rows in the order they were given, which an unsorted column
    /// restores.
    pub(crate) unsorted: Vec<[SharedString; 3]>,
    /// The place in `unsorted` of each row in `rows`.
    pub(crate) order: Vec<usize>,
    /// The table's selected row (`TableState::selected_row`).
    pub(crate) selected_row: Option<usize>,
    /// Whether the table selects rows rather than a column, so paints its
    /// selected row as one.
    pub(crate) selection_shown: bool,
    /// The column of the table's selected column or cell, whose title a
    /// `QTableView` draws as a selected section's (kde-more.md K248).
    pub(crate) selected_column: Option<usize>,
    pub(crate) right_clicked_row: Option<usize>,
    /// The column the rows are sorted by, by its key, and the way: the
    /// header cells' own sort (`widgets::TableParts`), which one click on a
    /// cell steps as a Qt header does (`SampleTableDelegate::step_sort`).
    #[cfg(feature = "widgets")]
    pub(crate) sort: Option<(SharedString, ColumnSort)>,
    /// The table's focus, whose absence draws the selected row as a view
    /// without the focus does (`widgets::TableParts::view_focused`).
    #[cfg(feature = "widgets")]
    pub(crate) focus: Option<gpui::FocusHandle>,
    /// Whether the table had not the focus when its header was last drawn.
    #[cfg(feature = "widgets")]
    pub(crate) unfocused: bool,
    /// The parts of the theme installed when the header was last drawn
    /// (`SampleTableDelegate::render_header`), which its cells and rows
    /// share in that frame.
    #[cfg(feature = "widgets")]
    pub(crate) parts: native_theme_gpui::widgets::TableParts,
}

/// The size the Data page's `DataTable` is drawn at: `geometry::data_table_size`
/// where the installed theme gives one, else gpui-component's own
/// (`demo::data_table`).
#[cfg(feature = "widgets")]
pub(crate) fn data_table_size(cx: &App) -> gpui_component::Size {
    value(cx, native_theme_gpui::geometry::data_table_size)
        .and_then(Result::ok)
        .unwrap_or_default()
}

/// Whether the Data page's `DataTable` stripes its rows: with the `widgets`
/// feature where the installed theme states `list.alternate_rows` true
/// (`widgets::TableParts::stripes`), else always, as it did before.
pub(crate) fn data_table_stripes(cx: &App) -> bool {
    #[cfg(feature = "widgets")]
    {
        native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx)).stripes()
    }
    #[cfg(not(feature = "widgets"))]
    {
        let _ = cx;
        true
    }
}

impl SampleTableDelegate {
    /// Sort the rows by `keys`, first key first; no key restores the rows as
    /// given, and a key no column holds is skipped. Returns each row's new
    /// place at its old one, as `widgets::TableMirror::rows_reordered`
    /// takes it.
    fn sort_rows(&mut self, keys: &[(SharedString, ColumnSort)]) -> Vec<usize> {
        let keys: Vec<(usize, ColumnSort)> = keys
            .iter()
            .filter_map(|(key, sort)| {
                self.columns
                    .iter()
                    .position(|column| &column.key == key)
                    .map(|ix| (ix, *sort))
            })
            .collect();
        let mut order: Vec<usize> = (0..self.unsorted.len()).collect();
        let unsorted = &self.unsorted;
        order.sort_by(|&a, &b| {
            let (a, b) = (unsorted.get(a), unsorted.get(b));
            keys.iter()
                .map(|&(ix, sort)| {
                    let (a, b) = (a.and_then(|a| a.get(ix)), b.and_then(|b| b.get(ix)));
                    match sort {
                        ColumnSort::Ascending => a.cmp(&b),
                        ColumnSort::Descending => b.cmp(&a),
                        ColumnSort::Default => std::cmp::Ordering::Equal,
                    }
                })
                .find(|order| order.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut to = vec![0; order.len()];
        for (new, &given) in order.iter().enumerate() {
            if let Some(old) = self.order.iter().position(|&shown| shown == given)
                && let Some(slot) = to.get_mut(old)
            {
                *slot = new;
            }
        }
        self.rows = order
            .iter()
            .filter_map(|&given| unsorted.get(given).cloned())
            .collect();
        self.order = order;
        to
    }

    /// The next step of column `col_ix`'s sort, as a click on a Qt header
    /// section steps it: ascending from unsorted or another column's sort,
    /// then the other way at each click, never back to unsorted (not
    /// measured), the rows sorted to match. Returns each row's new place at
    /// its old one, which
    /// the table's mirror is told (`widgets::TableMirror::rows_reordered`),
    /// so that its current cell and selection follow their row, as a Qt
    /// view's do through a sort (kde-more.md K289); none where `col_ix` is
    /// no column.
    #[cfg(feature = "widgets")]
    pub(crate) fn step_sort(&mut self, col_ix: usize) -> Option<Vec<usize>> {
        let key = self.columns.get(col_ix).map(|column| column.key.clone())?;
        let next = match &self.sort {
            Some((sorted, ColumnSort::Ascending)) if *sorted == key => ColumnSort::Descending,
            _ => ColumnSort::Ascending,
        };
        self.sort = Some((key, next));
        let keys: Vec<_> = self.sort.iter().cloned().collect();
        Some(self.sort_rows(&keys))
    }

    /// Whether the table's view had not the focus when its header was last
    /// drawn (`SampleTableDelegate::render_header`); always `false` without
    /// the `widgets` feature, whose rows draw no such state.
    fn unfocused(&self) -> bool {
        #[cfg(feature = "widgets")]
        {
            self.unfocused
        }
        #[cfg(not(feature = "widgets"))]
        {
            false
        }
    }

    /// Whether the row shown at `row_ix` is the disabled one
    /// ([`DISABLED_TABLE_ROW`]), wherever a sort put it; always `false`
    /// without the `widgets` feature, whose table knows no disabled row.
    fn row_off(&self, row_ix: usize) -> bool {
        cfg!(feature = "widgets") && self.order.get(row_ix) == Some(&DISABLED_TABLE_ROW)
    }

    /// Whether row `row_ix` is the selected row the table paints as one
    /// (`BodyRow::selection_shown`).
    #[cfg(feature = "widgets")]
    fn row_shown_selected(&self, row_ix: usize) -> bool {
        self.selection_shown && self.selected_row == Some(row_ix)
    }

    /// Column `col_ix`'s sort, where the rows are sorted by it.
    #[cfg(feature = "widgets")]
    fn sort_of(&self, col_ix: usize) -> Option<ColumnSort> {
        let column = self.columns.get(col_ix)?;
        self.sort
            .as_ref()
            .filter(|(key, _)| *key == column.key)
            .map(|(_, sort)| *sort)
    }
    /// Keep the delegate's copy of the table's selection in step with
    /// `event`, its columns the delegate's own
    /// (`widgets::TableMirror::follow`): every change to it is emitted
    /// (table/state.rs, `TableState::set_selected_row`, `set_selected_col`,
    /// `set_selected_cell`, `clear_selection`, `on_row_right_click`,
    /// `on_cell_right_click`). A moved column keeps no selection of its
    /// own: the table's stays at its place (`TableState::move_column`).
    pub(crate) fn follow(&mut self, event: &TableEvent) {
        match event {
            TableEvent::SelectRow(ix) => {
                self.selected_row = Some(*ix);
                self.selection_shown = true;
                self.selected_column = None;
            }
            TableEvent::SelectColumn(col) | TableEvent::SelectCell(_, col) => {
                self.selection_shown = false;
                self.selected_column = Some(*col);
            }
            TableEvent::ClearSelection => {
                self.selected_row = None;
                self.selection_shown = true;
                self.selected_column = None;
            }
            TableEvent::RightClickedRow(row) => self.right_clicked_row = *row,
            // A right-clicked cell clears the right-clicked row (table/
            // state.rs:2021). Only a `cell_selectable` table emits it.
            TableEvent::RightClickedCell(..) => self.right_clicked_row = None,
            _ => {}
        }
    }
}

/// The Data page's table's methods, given once: with the `widgets` feature
/// `widgets::TableSource`'s, under the mirror, else gpui-component's
/// `TableDelegate`'s, which ask for them alike.
macro_rules! sample_table_delegate {
    ($($methods:tt)*) => {
        #[cfg(feature = "widgets")]
        impl native_theme_gpui::widgets::TableSource for SampleTableDelegate {
            $($methods)*
        }
        #[cfg(not(feature = "widgets"))]
        impl gpui_component::table::TableDelegate for SampleTableDelegate {
            $($methods)*
        }
    };
}

sample_table_delegate! {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    /// The size the table is drawn at (`data_table_size`), by which the
    /// mirror places it.
    #[cfg(feature = "widgets")]
    fn size(&self, cx: &App) -> gpui_component::Size {
        data_table_size(cx)
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.rows.len()
    }

    #[cfg(feature = "widgets")]
    fn row_disabled(&self, row_ix: usize, _cx: &App) -> bool {
        self.row_off(row_ix)
    }

    /// Upstream asks only for the columns `columns_count` gives it
    /// (table/state.rs, `TableState::prepare_col_groups`); an index past them
    /// gets upstream's own `Column::default()` rather than a panic.
    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        self.columns.get(col_ix).cloned().unwrap_or_default()
    }

    /// The header row's element; with the `widgets` feature it first takes
    /// the parts of the theme installed now, for the table's header row
    /// height (`demo::data_table`) and its focus, which every cell and row
    /// of this frame draws with: the header is drawn before them
    /// (table/state.rs, `TableState::render`).
    fn render_header(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<SampleTableState>,
    ) -> Stateful<Div> {
        #[cfg(feature = "widgets")]
        {
            let focused = _window.is_window_active()
                && self
                    .focus
                    .as_ref()
                    .is_some_and(|focus| focus.contains_focused(_window, cx));
            let header = value(cx, native_theme_gpui::geometry::list_header_height)
                .and_then(Result::ok)
                .flatten();
            self.unfocused = !focused;
            self.parts = native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx))
                .header_row_height(header)
                .view_focused(focused);
        }
        let names: Vec<&str> = self.columns.iter().map(|c| c.name.as_ref()).collect();
        let header = demo::data_table_header(&self.ui, cx, &names.join(", "));
        // The header beyond its last section (`widgets::TableParts::header`).
        #[cfg(feature = "widgets")]
        let header = self.parts.header(header);
        header
    }

    /// Sort the rows by the sort keys the table holds, first key first:
    /// upstream only keeps the keys, and with `multi_sort` on asks for this
    /// alone (table/state.rs, `TableState::perform_sort`). No key restores
    /// the rows as given; each key is found among `columns` by its key, and
    /// one no column holds is skipped.
    fn perform_multi_sort(
        &mut self,
        keys: &[(SharedString, ColumnSort)],
        _window: &mut Window,
        _cx: &mut Context<SampleTableState>,
    ) {
        self.sort_rows(keys);
    }

    /// The header cell of column `col_ix`: `widgets::TableParts::head_cell`
    /// holding the column's name, sorted by the delegate's own sort, a click
    /// stepping it (`SampleTableDelegate::step_sort`); the last ends with no
    /// separator, and with a row selected every section is a selected
    /// column's, with a column or a cell selected that column's, as a
    /// `QTableView` highlights its sections (kde-more.md K248).
    #[cfg(feature = "widgets")]
    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<SampleTableState>,
    ) -> impl IntoElement {
        let name = self
            .columns
            .get(col_ix)
            .map(|column| column.name.clone())
            .unwrap_or_default();
        self.parts
            .head_cell(col_ix, name)
            .sorted(self.sort_of(col_ix))
            .last(col_ix.saturating_add(1) == self.columns.len())
            .selected(
                (self.selection_shown && self.selected_row.is_some())
                    || self.selected_column == Some(col_ix),
            )
            .on_sort(cx.listener(move |table, _: &gpui::ClickEvent, _, cx| {
                if let Some(to) = sample_table_mut(table).step_sort(col_ix) {
                    native_theme_gpui::widgets::TableMirror::rows_reordered(table, &to, cx);
                }
                cx.notify();
            }))
    }

    /// Move column `col_ix` to `to_ix` with its cells, in `rows` and in
    /// `unsorted`, as upstream asks (table/delegate.rs, `move_column`): the
    /// table moves only its own header (table/state.rs,
    /// `TableState::move_column`), and asks the delegate for each cell and
    /// each sort by the column's new index.
    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<SampleTableState>,
    ) {
        move_item(&mut self.columns, col_ix, to_ix);
        for row in self.rows.iter_mut().chain(self.unsorted.iter_mut()) {
            move_item(row, col_ix, to_ix);
        }
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        cx: &mut Context<SampleTableState>,
    ) -> Stateful<Div> {
        // Where `demo::data_table` stripes the table, it shades its odd rows
        // (table/state.rs, `TableState::render_table_row`).
        #[cfg(feature = "widgets")]
        let stripes = self.parts.stripes();
        #[cfg(not(feature = "widgets"))]
        let stripes = data_table_stripes(cx);
        let row = BodyRow {
            striped: stripes && !row_ix.is_multiple_of(2),
            last: row_ix.saturating_add(1) == self.rows.len(),
            selected: self.selected_row == Some(row_ix),
            selection_shown: self.selection_shown,
            right_clicked: self.right_clicked_row == Some(row_ix),
            disabled: self.row_off(row_ix),
            unfocused: self.unfocused(),
        };
        let cells = self.rows.get(row_ix).map(|cells| cells.join(", "));
        let tr = demo::data_table_row(&self.ui, cx, row_ix, row, cells);
        // A row of data outlined under the pointer and its grid as the theme
        // states them (`widgets::TableParts::row_in`).
        #[cfg(feature = "widgets")]
        let tr = self
            .parts
            .row_in(row_ix, tr, self.row_shown_selected(row_ix), window);
        #[cfg(not(feature = "widgets"))]
        let _ = window;
        tr
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<SampleTableState>,
    ) -> impl IntoElement {
        let text = self
            .rows
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .cloned()
            .unwrap_or_default();
        let text = cell_middle(format!("data-table-cell-{row_ix}-{col_ix}"), text);
        // Plain text, not a Label: `Label::render` paints foreground and
        // this showcase's text_sm on its own element (label.rs:244), over what
        // the table gives the row. With the `widgets` feature, in a cell of
        // `widgets::TableParts`: the selected row's and column's text in
        // `list.item_label(SELECTED)`, and the grid's line down its right edge.
        #[cfg(feature = "widgets")]
        let text = self.parts.cell(
            text,
            self.row_shown_selected(row_ix) || self.selected_column == Some(col_ix),
        );
        text
    }
}

/// `content` in the middle of its table cell's height: gpui-component's cell
/// lays what a delegate gives it at the top, under the padding of the
/// table's Size, whatever the row's height (table/state.rs,
/// `TableState::render_cell`), so a row taller than its line and paddings
/// would show its text high. `id` is its place's debug selector, its
/// content's that with `-text` after it.
pub(crate) fn cell_middle(id: String, content: impl IntoElement) -> Div {
    use gpui::{InteractiveElement as _, ParentElement as _};
    let text = format!("{id}-text");
    gpui::div()
        .size_full()
        .flex()
        .items_center()
        .debug_selector(move || id)
        .child(
            gpui::div()
                .w_full()
                .min_w_0()
                .debug_selector(move || text)
                .child(content),
        )
}

/// The Layout page's disabled `DataTable`: two columns of two rows, every
/// part of it `widgets::TableParts`' at `DISABLED`
/// (`demo::disabled_widgets`).
#[cfg(feature = "widgets")]
pub(crate) struct DisabledTableDelegate {
    /// The parts of the theme installed when the header was last drawn.
    parts: native_theme_gpui::widgets::TableParts,
}

#[cfg(feature = "widgets")]
impl DisabledTableDelegate {
    const COLUMNS: [&'static str; 2] = ["Name", "Version"];
    const ROWS: [[&'static str; 2]; 2] = [["native-theme", "0.8"], ["gpui-kit", "1.0"]];

    pub(crate) fn new(cx: &App) -> Self {
        let parts = native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx));
        Self { parts }
    }
}

#[cfg(feature = "widgets")]
impl native_theme_gpui::widgets::TableSource for DisabledTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        Self::COLUMNS.len()
    }

    fn size(&self, cx: &App) -> gpui_component::Size {
        data_table_size(cx)
    }

    fn rows_count(&self, _cx: &App) -> usize {
        Self::ROWS.len()
    }

    /// Each column component's default width, 100 (`table/column.rs`,
    /// `Column`'s `Default`), as a default `QTableView`'s sections are 100
    /// wide under Breeze 6.8.4 (kde-more.md K170).
    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        Self::COLUMNS
            .get(col_ix)
            .map(|name| Column::new(*name, *name))
            .unwrap_or_default()
    }

    fn render_header(
        &mut self,
        _window: &mut Window,
        cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> Stateful<Div> {
        use gpui::InteractiveElement as _;
        self.parts = native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx))
            .disabled(true)
            .striped(data_table_stripes(cx));
        self.parts.header(gpui::div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> impl IntoElement {
        let name = Self::COLUMNS.get(col_ix).copied().unwrap_or_default();
        self.parts
            .head_cell(col_ix, name)
            .last(col_ix.saturating_add(1) == Self::COLUMNS.len())
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> Stateful<Div> {
        use gpui::InteractiveElement as _;
        self.parts
            .row(row_ix, gpui::div().id(("row", row_ix)), row_ix == 0)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> impl IntoElement {
        let text = Self::ROWS
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .copied()
            .unwrap_or_default();
        let text = cell_middle(format!("disabled-table-cell-{row_ix}-{col_ix}"), text);
        self.parts.cell(text, row_ix == 0)
    }
}

/// The Data page's small tables that select as a Qt item view under a
/// selection mode (`demo::selection_tables`): the connector's crates and the
/// toolkit each draws, kept selected by the mirror itself under
/// `list.interaction` `QtItemView` (`widgets::TableSource::selection_mode`;
/// kde-more.md K1172, K1173, K1182 to K1184).
#[cfg(feature = "widgets")]
pub(crate) struct ModeTableDelegate {
    /// The parts of the theme installed when the header was last drawn.
    parts: native_theme_gpui::widgets::TableParts,
    /// The selection mode and what it selects.
    mode: (
        native_theme_gpui::widgets::SelectionMode,
        native_theme_gpui::widgets::SelectionUnit,
    ),
    /// Where the Menu key opens the context menu round the table's place.
    slot: native_theme_gpui::widgets::KeyMenuSlot,
}

#[cfg(feature = "widgets")]
impl ModeTableDelegate {
    const COLUMNS: [&'static str; 2] = ["Crate", "Toolkit"];
    const ROWS: [[&'static str; 2]; 5] = [
        ["native-theme", "none"],
        ["native-theme-gpui", "gpui"],
        ["native-theme-iced", "iced"],
        ["native-theme-egui", "egui"],
        ["native-theme-egui-widgets", "egui"],
    ];

    pub(crate) fn new(
        mode: (
            native_theme_gpui::widgets::SelectionMode,
            native_theme_gpui::widgets::SelectionUnit,
        ),
        cx: &App,
    ) -> Self {
        let parts = native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx));
        Self {
            parts,
            mode,
            slot: native_theme_gpui::widgets::KeyMenuSlot::new(),
        }
    }

    /// Where the Menu key opens the context menu round the table's place
    /// (`widgets::NativeContextMenu::key_menu`).
    pub(crate) fn slot(&self) -> &native_theme_gpui::widgets::KeyMenuSlot {
        &self.slot
    }
}

#[cfg(feature = "widgets")]
impl native_theme_gpui::widgets::TableSource for ModeTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        Self::COLUMNS.len()
    }

    fn size(&self, cx: &App) -> gpui_component::Size {
        data_table_size(cx)
    }

    fn rows_count(&self, _cx: &App) -> usize {
        Self::ROWS.len()
    }

    /// Each column component's default width, 100, as
    /// [`DisabledTableDelegate`]'s.
    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        Self::COLUMNS
            .get(col_ix)
            .map(|name| Column::new(*name, *name))
            .unwrap_or_default()
    }

    fn selection_mode(
        &self,
        _cx: &App,
    ) -> Option<(
        native_theme_gpui::widgets::SelectionMode,
        native_theme_gpui::widgets::SelectionUnit,
    )> {
        Some(self.mode)
    }

    /// The context menu round the table's place, at the point the mirror
    /// computes (kde-more.md K1185, K1186, K1218 to K1223).
    fn menu_key(
        &mut self,
        menu: native_theme_gpui::widgets::KeyMenuPlace,
        window: &mut Window,
        cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> bool {
        self.slot.open(menu, window, cx)
    }

    fn render_header(
        &mut self,
        _window: &mut Window,
        cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> Stateful<Div> {
        use gpui::InteractiveElement as _;
        self.parts = native_theme_gpui::widgets::TableParts::of(cx, data_table_size(cx))
            .striped(data_table_stripes(cx));
        self.parts.header(gpui::div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> impl IntoElement {
        let name = Self::COLUMNS.get(col_ix).copied().unwrap_or_default();
        self.parts
            .head_cell(col_ix, name)
            .last(col_ix.saturating_add(1) == Self::COLUMNS.len())
    }

    /// The mirror tells the row whether it is selected
    /// (`widgets::TableParts::row`).
    fn render_tr(
        &mut self,
        row_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> Stateful<Div> {
        use gpui::InteractiveElement as _;
        self.parts
            .row(row_ix, gpui::div().id(("row", row_ix)), false)
    }

    /// The mirror tells the cell whether it is selected
    /// (`widgets::TableParts::cell`).
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut native_theme_gpui::widgets::TableCx<'_, Self>,
    ) -> impl IntoElement {
        let text = Self::ROWS
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .copied()
            .unwrap_or_default();
        let text = cell_middle(format!("mode-table-cell-{row_ix}-{col_ix}"), text);
        self.parts.cell(text, false)
    }
}

/// The Data page's list that selects several rows as a Qt list view under
/// `ExtendedSelection` (`demo::selection_tables`; kde-more.md K1172,
/// K1173, K1258 to K1279): gpui-component's `List` over this delegate,
/// drawn through `widgets::SelectingList`, which keeps the current row and
/// the selection in the delegate's `widgets::RowSelection`: a click selects
/// a row alone, Control and a click turn one over, Shift and a click select
/// the range from the anchor; Up, Down, Home, End and the page keys move
/// the current row and select it alone, with Shift the range, with Control
/// the current row alone; Space adds the current row, Control and Space
/// turn it over; Ctrl+A selects every row; the Menu key opens the context
/// menu round the list. Its rows are `widgets::ListRow`s
/// (`widgets::SelectRow`), each selected one inset by its own margin
/// (KQ-63.2). Under another theme the `List` selects one row, as its own.
#[cfg(feature = "widgets")]
pub(crate) struct SelectListDelegate {
    rows: native_theme_gpui::widgets::RowSelection,
    /// Where the Menu key opens the context menu round the list.
    slot: native_theme_gpui::widgets::KeyMenuSlot,
}

#[cfg(feature = "widgets")]
impl SelectListDelegate {
    const LABELS: [&'static str; 6] = [
        "Home",
        "Documents",
        "Downloads",
        "Pictures",
        "Music",
        "Videos",
    ];

    pub(crate) fn new() -> Self {
        Self {
            rows: native_theme_gpui::widgets::RowSelection::new(
                native_theme_gpui::widgets::SelectionMode::Extended,
            ),
            slot: native_theme_gpui::widgets::KeyMenuSlot::new(),
        }
    }

    /// Where the Menu key opens the context menu round the list
    /// (`widgets::NativeContextMenu::key_menu`).
    pub(crate) fn slot(&self) -> &native_theme_gpui::widgets::KeyMenuSlot {
        &self.slot
    }
}

#[cfg(feature = "widgets")]
impl ListDelegate for SelectListDelegate {
    type Item = native_theme_gpui::widgets::SelectRow;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        Self::LABELS.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        use gpui::ParentElement as _;
        let label = Self::LABELS.get(ix.row)?;
        let row = native_theme_gpui::widgets::ListRow::new(("data-select-list-row", ix.row))
            .child(*label);
        Some(native_theme_gpui::widgets::SelectRow::new(
            self, ix, row, cx,
        ))
    }

    /// The selection is the delegate's `widgets::RowSelection`; the List's
    /// own selected row follows its current row.
    fn set_selected_index(
        &mut self,
        _ix: Option<IndexPath>,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) {
    }
}

#[cfg(feature = "widgets")]
impl native_theme_gpui::widgets::SelectingListDelegate for SelectListDelegate {
    fn row_selection(&self) -> &native_theme_gpui::widgets::RowSelection {
        &self.rows
    }

    fn row_selection_mut(&mut self) -> &mut native_theme_gpui::widgets::RowSelection {
        &mut self.rows
    }

    /// The context menu round the list, at the current row's centre
    /// (kde-more.md K1218 to K1223).
    fn menu_key(
        &mut self,
        menu: native_theme_gpui::widgets::KeyMenuPlace,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> bool {
        self.slot.open(menu, window, cx)
    }
}

/// Move the item at `from` to `to`, the items between shifting over by one;
/// nothing where either index is past `items`.
pub(crate) fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        if let Some(span) = items.get_mut(from..=to) {
            span.rotate_left(1);
        }
    } else if let Some(span) = items.get_mut(to..=from) {
        span.rotate_right(1);
    }
}

// ---------------------------------------------------------------------------
// Sample List Delegate (for Data page)
// ---------------------------------------------------------------------------

pub(crate) struct SampleListDelegate {
    pub(crate) ui: Entity<InfoRegistry>,
    /// Each row's info id and debug selector is this and its index,
    /// `{id_prefix}-{ix}`.
    pub(crate) id_prefix: &'static str,
    pub(crate) items: Vec<SharedString>,
    pub(crate) selected: Option<usize>,
    /// The List's scroll, which says whether its rows are more than it
    /// shows: only then does its last row end at the frame
    /// (`demo::ListRow::at_edges`), and above empty room it is as the
    /// others.
    pub(crate) scroll: Option<gpui::ScrollHandle>,
    /// The List's focus, whose absence draws its rows as a view without
    /// the focus does (`demo::ListRow::view_focused`).
    #[cfg(feature = "widgets")]
    pub(crate) focus: Option<gpui::FocusHandle>,
    /// The List's current row, kept apart from its selection as a Qt view
    /// keeps its current index (kde-more.md K271): the focus with none
    /// makes the first row current, a chosen row is current, and the keys
    /// move it (`list_key`).
    #[cfg(feature = "widgets")]
    pub(crate) current: native_theme_gpui::widgets::CurrentItem,
    /// The wait a press on an enabled row started (`start_list_wait`): its
    /// timer, and the List's scroll it saw drawn last (`list_drawn`).
    #[cfg(feature = "widgets")]
    pub(crate) wait: Option<(gpui::Task<()>, native_theme_gpui::widgets::ScrollSeen)>,
    /// The row a Control press on the chosen row left to unselect at the
    /// release of its button over that row, and the button (probe Q11,
    /// K554).
    #[cfg(feature = "widgets")]
    pub(crate) unselect: Option<(usize, gpui::MouseButton)>,
    /// The last press in the List, on the row that took it (`list_pressed`,
    /// `widgets::PressSeen::doubled`).
    #[cfg(feature = "widgets")]
    pub(crate) last_press: Option<native_theme_gpui::widgets::PressSeen>,
    /// Escape on the focused List with a row selected: the List clears its
    /// selection as it goes on (`ListState::on_action_cancel`), which the
    /// delegate keeps and puts back (`cancel`), the current row as it was,
    /// as KDE's views change nothing on Escape (kde-more.md K381).
    #[cfg(feature = "widgets")]
    pub(crate) escaping: bool,
    /// The row drawn disabled, where one is: never selected nor made
    /// current by a press, which gives the List the focus alone, and
    /// stepped over by the keys (kde-more.md K274 (6), K275). Without the
    /// `widgets` feature the List's own keys move by one row and cannot
    /// pass it: the List selects the row they reach, and the disabled one
    /// is refused (`set_selected_index`).
    pub(crate) disabled: Option<usize>,
}

/// `key` pressed in the List over `list`: its current row moves
/// (`widgets::CurrentItem::key`) and the List selects the row it moves to,
/// a page being the rows wholly in its view.
#[cfg(feature = "widgets")]
pub(crate) fn list_key(
    list: &mut ListState<SampleListDelegate>,
    key: native_theme_gpui::widgets::CurrentKey,
    window: &mut Window,
    cx: &mut Context<ListState<SampleListDelegate>>,
) {
    use native_theme_gpui::widgets::{CurrentAct, CurrentView};
    let delegate = list.delegate();
    let rows = delegate.items.len();
    let selected = delegate
        .current
        .get()
        .is_some_and(|(row, _)| delegate.selected == Some(row));
    let view = CurrentView {
        rows,
        columns: 1,
        table: false,
        page: list_page(list, rows),
        right_to_left: LayoutDirection::global(cx).is_rtl(),
        selected,
        whole_rows: false,
    };
    let delegate = list.delegate_mut();
    let disabled = delegate.disabled;
    let act = delegate
        .current
        .key_skipping(key, view, |row| disabled == Some(row));
    match act {
        CurrentAct::Select(row, _) => {
            let ix = IndexPath::default().row(row);
            list.set_selected_index(Some(ix), window, cx);
            show_list_row(list, row, window, cx);
        }
        CurrentAct::Unselect => list.set_selected_index(None, window, cx),
        CurrentAct::MovedUnselect(row, _) => {
            list.set_selected_index(None, window, cx);
            show_list_row(list, row, window, cx);
        }
        CurrentAct::Nothing | CurrentAct::Leave { .. } => {}
    }
    cx.notify();
}

/// A press `event` of any button anywhere in the List, before a row takes
/// it: it pairs with the press before it, on a row or not, or not
/// (`widgets::PressSeen::new`; probe Q10, K537; probe Q11, K549,
/// K550).
#[cfg(feature = "widgets")]
pub(crate) fn list_pressed(
    list: &mut ListState<SampleListDelegate>,
    event: &gpui::MouseDownEvent,
    cx: &App,
) {
    let delegate = list.delegate_mut();
    delegate.unselect = None;
    delegate.last_press = Some(native_theme_gpui::widgets::PressSeen::new(
        cx.background_executor().now(),
        event.position,
        event.button,
        delegate.last_press,
        &list_timings(cx),
    ));
}

/// The theme's timings, none stated where no theme is set.
#[cfg(feature = "widgets")]
pub(crate) fn list_timings(cx: &App) -> native_theme::UiTimings {
    use native_theme_gpui::ActiveNativeTheme as _;
    cx.native_theme()
        .and_then(|theme| theme.resolved(cx))
        .map(|r| r.timings)
        .unwrap_or_default()
}

/// Whether the installed theme states the List's keys and presses as a Qt
/// item view's (`list.interaction` `QtItemView`, kde-more.md K267): its
/// current row, keys, presses and waits below; under any other theme the
/// List answers its keys and presses itself.
#[cfg(feature = "widgets")]
pub(crate) fn qt_list(cx: &App) -> bool {
    use native_theme_gpui::ActiveNativeTheme as _;
    cx.native_theme()
        .and_then(|theme| theme.resolved(cx))
        .is_some_and(|r| r.list.interaction == Some(native_theme::ListInteraction::QtItemView))
}

/// Starts the wait after a press on an enabled row of `list` anew: the
/// theme's double-click interval (`timings.double_click_ms`) and its
/// `timings.row_reveal_extra_ms` more, kde-breeze's 100
/// (`timings.row_reveal_wait_ms()`), at
/// whose end the row then current is scrolled into view as the keys scroll
/// it, unless a key (`end_list_wait`) or a scroll (`list_drawn`) came in
/// between, as KDE's views do (kde-more.md K348, K303, K362, K363); none
/// where the theme states no interval.
#[cfg(feature = "widgets")]
pub(crate) fn start_list_wait(
    list: &mut ListState<SampleListDelegate>,
    window: &mut Window,
    cx: &mut Context<ListState<SampleListDelegate>>,
) {
    use native_theme_gpui::ActiveNativeTheme as _;
    let length = cx
        .native_theme()
        .and_then(|theme| theme.resolved(cx))
        .and_then(|r| r.timings.row_reveal_wait_ms());
    let at = native_theme_gpui::widgets::ScrollSeen::at(Some(list.scroll_handle().offset()));
    list.delegate_mut().wait = length.map(|ms| {
        let end = cx.spawn_in(window, async move |list, cx| {
            let wait = std::time::Duration::from_millis(u64::from(ms));
            cx.background_executor().timer(wait).await;
            // An error is a List gone, and its wait with it.
            let _ = list.update_in(cx, |list, window, cx| {
                if list.delegate_mut().wait.take().is_none() {
                    return;
                }
                if let Some((row, _)) = list.delegate().current.get() {
                    show_list_row(list, row, window, cx);
                    cx.notify();
                }
            });
        });
        (end, at)
    });
}

/// The List drawn at `scale`: a scroll since its wait last saw it drawn
/// ends the wait with nothing scrolled at its end, by the table's rule
/// (`widgets::ScrollSeen::drawn`).
#[cfg(feature = "widgets")]
pub(crate) fn list_drawn(list: &mut ListState<SampleListDelegate>, scale: f32) {
    let now = Some(list.scroll_handle().offset());
    let scrolled = list
        .delegate_mut()
        .wait
        .as_mut()
        .is_some_and(|(_, seen)| seen.drawn(now, scale));
    if scrolled {
        list.delegate_mut().wait = None;
    }
}

/// A key the List received with the focus: it ends the wait a press
/// started (`start_list_wait`; kde-more.md K363).
#[cfg(feature = "widgets")]
pub(crate) fn end_list_wait(list: &mut ListState<SampleListDelegate>) {
    list.delegate_mut().wait = None;
}

/// Whether `now` holds a modifier `before` did not: a modifier pressed, not
/// only let go of, which alone ends the wait (`end_list_wait`).
#[cfg(feature = "widgets")]
pub(crate) fn modifier_added(before: gpui::Modifiers, now: gpui::Modifiers) -> bool {
    (now.control && !before.control)
        || (now.alt && !before.alt)
        || (now.shift && !before.shift)
        || (now.platform && !before.platform)
        || (now.function && !before.function)
}

/// Scrolls `list` the least that shows `row` whole, as the keys scroll it;
/// a row taller than the view stands with its top at the view's top, from
/// above, from below and where it covers the view, as Qt reveals one
/// (probe Q10, K540), where gpui-base's list would bring a row below
/// the view to the view's bottom, its top cut (`VirtualList`'s nearest
/// edge).
#[cfg(feature = "widgets")]
fn show_list_row(
    list: &mut ListState<SampleListDelegate>,
    row: usize,
    window: &mut Window,
    cx: &mut Context<ListState<SampleListDelegate>>,
) {
    use gpui_base::ScrollbarHandle as _;
    let rows = list.delegate().items.len();
    let handle = list.scroll_handle();
    let content = f32::from(handle.content_size().height);
    let view = f32::from(handle.bounds().size.height);
    let high = if rows > 0 { content / rows as f32 } else { 0.0 };
    if high > view && view > 0.0 && high.is_finite() {
        let base = handle.base_handle();
        let at = base.offset();
        base.set_offset(gpui::point(at.x, px(-(row as f32) * high)));
        cx.notify();
        return;
    }
    let ix = IndexPath::default().row(row);
    list.scroll_to_item(ix, gpui::ScrollStrategy::Nearest, window, cx);
}

/// How many of `list`'s `rows`, as high as each other, its view holds
/// whole, at least one.
#[cfg(feature = "widgets")]
fn list_page(list: &ListState<SampleListDelegate>, rows: usize) -> usize {
    use gpui_base::ScrollbarHandle as _;
    let handle = list.scroll_handle();
    let content = f64::from(f32::from(handle.content_size().height));
    let view = f64::from(f32::from(handle.bounds().size.height));
    let count = rows as f64;
    if !(content > 0. && count > 0. && view.is_finite()) {
        return 1;
    }
    // A thousandth of a row: the sizes are `f32` pixels, so a view as high
    // as its rows may come out a rounding short of them.
    let whole = (view / (content / count) + 1e-3).floor().clamp(1., count);
    whole as usize
}

impl ListDelegate for SampleListDelegate {
    type Item = demo::ListRow;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.items.len()
    }

    fn render_item(
        &mut self,
        ix: gpui_component::IndexPath,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let label = self.items.get(ix.row)?.clone();
        let disabled = self.disabled == Some(ix.row);
        let filled = self
            .scroll
            .as_ref()
            .is_some_and(|scroll| scroll.max_offset().y > px(0.));
        let last = filled && Some(ix.row) == self.items.len().checked_sub(1);
        let row = demo::ListRow::new(&self.ui, self.id_prefix, ix.row, label)
            .at_edges(ix.row == 0, last)
            .selected(!disabled && self.selected == Some(ix.row))
            .disabled(disabled);
        // The current row is framed while the List has the focus; with none
        // the focus makes the first enabled one current, unselected, as a
        // Qt view does (kde-more.md K267, K271, K275 (2)). Control and a
        // press on the selected row unselect it at the release over it,
        // as a view that selects one row (probe Q11, K554), and it stays
        // current (K271 (3)); a press on the disabled row gives the List the focus
        // and changes nothing else (K274 (6), K276 (3)). A right or a middle
        // press on an enabled row chooses it as a left one, the List keeping
        // its own right press for its context menu (K293, K300), with
        // Control too as Control and a left press (K300's rule; Control with
        // another button not measured). A press of any button on an
        // enabled row scrolls nothing at once: it starts the wait after
        // which the current row is shown (`start_list_wait`), unless it
        // makes a double click with the press before
        // (`widgets::PressSeen::doubled`). All of it where the theme states
        // a Qt item view (`qt_list`); elsewhere the List's own.
        #[cfg(feature = "widgets")]
        let row = {
            let focused = _window.is_window_active()
                && self
                    .focus
                    .as_ref()
                    .is_some_and(|focus| focus.contains_focused(_window, _cx));
            if !qt_list(_cx) {
                return Some(row.view_focused(focused));
            }
            let off = self.disabled;
            self.current
                .seen_skipping(focused, self.items.len(), |row| off == Some(row));
            let list = _cx.entity().downgrade();
            let released = list.clone();
            let at = ix.row;
            row.view_focused(focused)
                .current(focused && self.current.is(at, 0))
                .on_press(Rc::new(
                    move |event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
                        let left = event.button == gpui::MouseButton::Left;
                        let control = event.modifiers.secondary(cx);
                        let stated =
                            native_theme_gpui::widgets::PressSeen::stated(&list_timings(cx));
                        list.update(cx, |list, cx| {
                            // A double click changes neither the current row
                            // nor the selection and starts no wait; of the
                            // left button it ends the wait with nothing
                            // shown (probe Q6, K501, K504), of the right
                            // or the middle it leaves the wait the first
                            // press started, the right press going on to
                            // the List's context menu (probe Q11,
                            // K552). A press on the disabled row pairs
                            // and spends a pair as any other (K550).
                            let delegate = list.delegate_mut();
                            let last = delegate.last_press.map(|seen| seen.on((at, 0)));
                            delegate.last_press = last;
                            let double = if stated {
                                last.is_some_and(|seen| seen.doubled())
                            } else {
                                event.click_count == 2
                            };
                            if double && !disabled {
                                if left {
                                    end_list_wait(list);
                                }
                                list.focus(window, cx);
                                cx.notify();
                                return left;
                            }
                            if !disabled {
                                start_list_wait(list, window, cx);
                            }
                            let chosen = list.selected_index().map(|ix| ix.row) == Some(at);
                            // Control on the chosen row unselects it at the
                            // release over it, as KDE's views that select
                            // one row (probe Q11, K554).
                            if control && chosen && !disabled {
                                list.delegate_mut().unselect = Some((at, event.button));
                                list.focus(window, cx);
                                cx.notify();
                                return left;
                            }
                            if !left && !disabled {
                                let ix = IndexPath::default().row(at);
                                list.set_selected_index(Some(ix), window, cx);
                                list.focus(window, cx);
                                cx.notify();
                                return false;
                            }
                            if !(left && disabled) {
                                return false;
                            }
                            list.focus(window, cx);
                            cx.notify();
                            true
                        })
                        .unwrap_or(false)
                    },
                ))
                .on_release(Rc::new(
                    move |event: &gpui::MouseUpEvent, window: &mut Window, cx: &mut App| {
                        let _ = released.update(cx, |list, cx| {
                            if list.delegate_mut().unselect.take() == Some((at, event.button)) {
                                list.set_selected_index(None, window, cx);
                                cx.notify();
                            }
                        });
                    },
                ))
        };
        Some(row)
    }

    fn set_selected_index(
        &mut self,
        ix: Option<gpui_component::IndexPath>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        // The List selects any row a press or its own keys reach; the
        // disabled one is never chosen (kde-more.md K275 (1)), and the List
        // is put back on the row chosen before.
        if ix.is_some_and(|ix| self.disabled == Some(ix.row)) {
            let back = self.selected.map(|row| IndexPath::default().row(row));
            cx.defer_in(window, move |list, window, cx| {
                list.set_selected_index(back, window, cx);
                cx.notify();
            });
            return;
        }
        // Escape's clearing is kept from the row (`escaping`), and the row
        // put back is selected again with the current row left where it is.
        #[cfg(feature = "widgets")]
        if self.escaping {
            if ix.is_some() {
                self.escaping = false;
                self.selected = ix.map(|i| i.row);
            }
            return;
        }
        self.selected = ix.map(|i| i.row);
        // Recorded under every theme, so a Qt view stated later starts from
        // the row chosen last; nothing else reads or draws it.
        #[cfg(feature = "widgets")]
        if let Some(ix) = ix {
            self.current.chosen(ix.row, 0);
        }
    }

    #[cfg(feature = "widgets")]
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        if !self.escaping {
            return;
        }
        let back = self.selected.map(|row| IndexPath::default().row(row));
        cx.defer_in(window, move |list, window, cx| {
            list.set_selected_index(back, window, cx);
            list.delegate_mut().escaping = false;
            cx.notify();
        });
    }

    fn perform_search(
        &mut self,
        _query: &str,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        Task::ready(())
    }
}

// ---------------------------------------------------------------------------
// The theme settings' preset Combobox
// ---------------------------------------------------------------------------

/// One row of the preset Combobox: a preset, by key and display name.
#[derive(Clone)]
pub(crate) struct PresetItem {
    pub(crate) key: SharedString,
    pub(crate) display_name: SharedString,
}

/// The presets the showcase offers, in the order it offers them: the shared
/// crate's rows (`rows::preset_rows`), the desktop's own theme first, keyed
/// `default` and labelled with `default_preset`, the preset it builds on
/// (`Showcase::default_preset`), then the platform presets meant for this
/// platform: those of the shared rows the 0.8.0 model has a [`Preset`] of.
/// The ten community presets of the 0.7.2 model are not offered: their
/// colours are palettes in the 0.8.0 model, chosen in the palette Select
/// ([`palette_rows`]) over any preset. The theme settings' preset switch and
/// the command palette both list these, so neither can offer a preset the
/// other does not.
pub(crate) fn preset_items(default_preset: &str) -> Vec<PresetItem> {
    rows::preset_rows(default_preset)
        .into_iter()
        .filter(|row| row.key == "default" || Preset::from_name(&row.key).is_some())
        .map(|row| PresetItem {
            key: row.key.into(),
            display_name: row.display_name.into(),
        })
        .collect()
}

/// The palette Select's row for no palette: the preset's own colours, the
/// value `--palette` takes for it.
pub(crate) use native_theme_showcase_support::cli::NO_PALETTE;

/// The palette Select's rows: [`NO_PALETTE`], then every bundled palette
/// (`Palette::BUNDLED_NAMES`), by its name.
pub(crate) fn palette_rows() -> Vec<SharedString> {
    std::iter::once(NO_PALETTE)
        .chain(Palette::BUNDLED_NAMES.iter().copied())
        .map(SharedString::from)
        .collect()
}

/// The bundled palette of the palette Select's row `row`, as `--palette`
/// takes it (`cli::palette_key`): `None` for [`NO_PALETTE`] and for a name
/// `Palette::BUNDLED_NAMES` does not hold.
pub(crate) fn palette_of_row(row: &str) -> Option<&'static str> {
    native_theme_showcase_support::cli::palette_key(row)
        .ok()
        .flatten()
}

impl SearchableListItem for PresetItem {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.display_name.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.key
    }

    /// The key is searchable too, so typing `kde` finds "KDE Breeze".
    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.display_name.to_lowercase().contains(&query)
            || self.key.to_lowercase().contains(&query)
    }
}

/// `Combobox` is generic over a `SearchableListDelegate` (`combobox.rs:831`),
/// so the theme settings' preset switch takes a delegate: [`preset_items`],
/// filtered as the user types.
pub(crate) struct PresetDelegate {
    items: Vec<PresetItem>,
    matched: Vec<PresetItem>,
}

impl PresetDelegate {
    /// The rows of [`preset_items`], `default` labelled with `default_preset`.
    pub(crate) fn new(default_preset: &str) -> Self {
        let items = preset_items(default_preset);
        Self {
            matched: items.clone(),
            items,
        }
    }
}

impl SearchableListDelegate for PresetDelegate {
    type Item = PresetItem;

    fn items_count(&self, _section: usize) -> usize {
        self.matched.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        self.matched.get(ix.row)
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.matched
            .iter()
            .position(|item| item.value() == value)
            .map(|row| IndexPath::default().row(row))
    }

    fn perform_search(&mut self, query: &str, _window: &mut Window, _cx: &mut App) -> Task<()> {
        self.matched = self
            .items
            .iter()
            .filter(|item| item.matches(query))
            .cloned()
            .collect();
        Task::ready(())
    }
}
