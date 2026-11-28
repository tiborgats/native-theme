//! The two axes of the atlas — a widget's *content* style (`Role`, `RoleVariant`) and a
//! container's *chrome* (`Surface`, `PanelSide`) — and the text-scale roles (spec §4.4, §4.7).

/// A widget role: the *content* style for one kind of widget.
///
/// **Exactly one variant per widget field of
/// [`ResolvedTheme`](native_theme::next::ResolvedTheme)**, `text_area`, `radio` and
/// `menu_bar` aside: a multi-line `TextEdit` is drawn in `Role::Input`, and its own border
/// reaches it through [`text_area_margin`](crate::next::text_area_margin) and
/// [`text_area_frame`](crate::next::text_area_frame); a `RadioButton` is drawn in its
/// scope's cell; a menu bar's titles are drawn in `Role::Menu`'s cell with the bar's own
/// fields.
/// When native-theme grows a widget, this enum grows one variant and `mapping.toml`
/// grows one section; nothing else in this crate's API changes.
///
/// Role names are **native-theme's vocabulary**: each one is a `ResolvedTheme` field name.
/// [`Surface`] is the other axis — container *chrome* — and its names are **attachment
/// points**, not egui type names: egui 0.36.2 has no `Dialog`, `Popover` or `Card` type at all
/// (a recursive grep over `egui-0.36.2/src` returns one hit, `egui/src/viewport.rs:998`, an
/// unrelated window-type hint), and five of `Surface`'s eight names — `Window`, `Dialog`,
/// `Popover`, `Tooltip`, `Card` — are spelled identically to a `Role` variant. The two axes are
/// separate because they track two different moving sides, not because they use different
/// vocabularies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Role {
    /// The window: `ResolvedTheme::window`.
    Window,
    /// The button: `ResolvedTheme::button`.
    Button,
    /// The input: `ResolvedTheme::input`.
    Input,
    /// The checkbox: `ResolvedTheme::checkbox`.
    Checkbox,
    /// The menu: `ResolvedTheme::menu`.
    Menu,
    /// The tooltip: `ResolvedTheme::tooltip`.
    Tooltip,
    /// The scrollbar: `ResolvedTheme::scrollbar`.
    Scrollbar,
    /// The slider: `ResolvedTheme::slider`.
    Slider,
    /// The progress bar: `ResolvedTheme::progress_bar`.
    ProgressBar,
    /// The tab: `ResolvedTheme::tab`.
    Tab,
    /// The sidebar: `ResolvedTheme::sidebar`.
    Sidebar,
    /// The toolbar: `ResolvedTheme::toolbar`. Its hovered and
    /// pressed states are a flat tool button's, the toolbar's `button_*` fields where the
    /// theme states them: make the button flat with `Button::frame_when_inactive(false)`, or
    /// in a scope whose resting fill and border colour are transparent; both keep its size.
    /// A framed button keeps its fill at rest.
    Toolbar,
    /// The status bar: `ResolvedTheme::status_bar`.
    StatusBar,
    /// The list: `ResolvedTheme::list`.
    List,
    /// The popover: `ResolvedTheme::popover`.
    Popover,
    /// The splitter: `ResolvedTheme::splitter`.
    Splitter,
    /// The separator: `ResolvedTheme::separator`.
    Separator,
    /// The switch: `ResolvedTheme::switch`.
    Switch,
    /// The dialog: `ResolvedTheme::dialog`.
    Dialog,
    /// The spinner: `ResolvedTheme::spinner`.
    Spinner,
    /// The combo box: `ResolvedTheme::combo_box`.
    ComboBox,
    /// The segmented control: `ResolvedTheme::segmented_control`.
    SegmentedControl,
    /// The card: `ResolvedTheme::card`.
    Card,
    /// The expander: `ResolvedTheme::expander`.
    Expander,
    /// The link: `ResolvedTheme::link`.
    Link,
}

/// Which appearance of a [`Role`] to use.
///
/// This is a *value*, not a taxonomy: `RoleVariant::Selected` is passed as data
/// (`ui.native_scope(Role::Checkbox, RoleVariant::from_selected(self.notify), ..)`),
/// so widget state stays where the state already lives and a mis-typed variant cannot silently
/// invert a condition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum RoleVariant {
    /// Resting appearance.
    #[default]
    Normal,
    /// The checked appearance of a `Checkbox` or `RadioButton`, which takes no selected flag
    /// of its own: `checkbox.checked_background` and `checkbox.border.color` (spec §6.2). A
    /// button's suggested action, the active tab and segment and the switched-on switch are
    /// carried by their `Normal` cells, which the `Button`'s own `.selected(..)` flag picks
    /// from; their `Selected` cell is the `Normal` one. A checked control that is disabled
    /// takes [`SelectedDisabled`](Self::SelectedDisabled).
    Selected,
    /// The platform's disabled appearance, written into the `inactive` entry, with the role's
    /// `disabled_opacity` as `Visuals::disabled_alpha`, which `Ui::disable` fades the widget by
    /// on top of those colours. A platform dims by one of the two, and its data makes the other
    /// an identity (docs/platform-facts.md §2.1.6). See spec §6.3.
    Disabled,
    /// The disabled appearance of a checked `Checkbox` or `RadioButton`, beside `Selected`: the
    /// checked box, its outline `checkbox.border.color`, and the label in
    /// `checkbox.disabled_text_color`. Where the theme states no `checkbox.disabled_background`
    /// the platform dims by opacity alone, and the box keeps its checked fill and its
    /// `indicator_color` mark, which `disabled_alpha` fades; where it states one, the box takes
    /// that fill and the mark `disabled_text_color`, as the `Disabled` cell's box does
    /// (docs/platform-facts.md §2.1.6). Every other role's is its `Disabled` cell.
    SelectedDisabled,
}

/// A container surface: the *chrome* (fill, stroke, corner radius, margins, shadow) of one
/// egui container.
///
/// A surface's frame is egui's own default frame for that container, built from the base
/// style of the same colour scheme, with the fields the theme states for that surface set on
/// it; every field the theme does not state keeps the preset's value (spec §3.4). The preset for
/// each surface is the one [`NativeThemeUiExt::native_frame`](crate::NativeThemeUiExt::native_frame) names.
///
/// The rule: **exactly one variant per container chrome in egui 0.37.0 to which an
/// application can attach an [`egui::Frame`]**. `Popover` and `Tooltip`
/// are two chromes behind one attachment point, `Popup::frame`, fed from different native
/// widgets. Two `Frame` setters are deliberately not surfaces, because they belong to widgets,
/// not containers: `TextEdit::frame` (`egui/src/widgets/text_edit/builder.rs:306`), whose
/// custom frame replaces egui's whole per-state painting — no hover or focus stroke
/// (`:734-735`) — and `WidgetAtom::frame` (`egui-0.37.0/src/atomics/container_atom.rs:334`),
/// the layout engine `Button` and `TextEdit` build on. egui has one `Panel` type
/// (`egui/src/containers/panel.rs:206`) with
/// four constructors (`left` `:249`, `right` `:256`, `top` `:265`, `bottom` `:274`), so the
/// panel case is one variant carrying the side. `egui::SidePanel` and `egui::TopBottomPanel`
/// **do not exist** in 0.37.0 and must never be named in this crate or its docs.
///
/// Menu chrome has no variant, because no menu builder takes a frame: `MenuButton`,
/// `SubMenuButton` and `MenuBar` have no `.frame(..)`, and `MenuConfig` carries no frame field
/// (`egui/src/containers/menu.rs:65-76`). egui builds the frame itself, after applying the
/// menu's `StyleModifier`: a top-level menu is a `Popup::menu` with no frame (`:325-331`), so
/// `Popup::show` applies the modifier and then builds `Frame::popup(ui.style())`
/// (`egui-0.37.0/src/containers/popup.rs:650-651`); a submenu is a `Popup` given the menu's
/// `MenuConfig::style` and no frame too (`egui-0.37.0/src/containers/menu.rs:707-720`), framed
/// the same way (`Frame::menu` at `:598` only measures its offset). The popup frame reads five
/// `Style` fields (spec §3.2), and the base style carries all five for every menu, which the
/// `Role::Menu` cell inherits: `window_fill` from `menu.background_color`, `window_stroke`,
/// `menu_corner_radius` and the `popup_shadow` gate from `defaults.border`, and `menu_margin`,
/// egui's own (spec §5.9) where the menu states no `menu.panel_padding_horizontal` or
/// `panel_padding_vertical`, which the cell writes there.
/// What [`ThemeAtlas::role_modifier`](crate::ThemeAtlas::role_modifier) for `Role::Menu`, fed to `MenuConfig::style`
/// (`:107`), adds is the items' look: `menu.border`'s item border, radius and padding over
/// `menu_style`'s (spec §5.2, §6.1), and the panel padding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Surface {
    /// `Window::frame` (`egui/src/containers/window.rs:265`).
    ///
    /// A `Window` given this frame and **no** `title_frame` paints its title bar with the same
    /// frame: `title_frame.unwrap_or(window_frame)` (`egui/src/containers/window.rs:630-631`),
    /// taken before the window's own inner margin is zeroed (`:634-635`). The title bar then
    /// uses this frame's inner margin as its padding (`:1352`) and paints its fill, stroke and
    /// corner radius without the shadow (`:1425`), the fill replaced by
    /// `widgets.open.weak_bg_fill` on the top-most window (`:1426-1428`) and the bottom corners
    /// squared while the window is expanded (`:1429-1432`); egui 0.37.0, this crate's floor,
    /// does the same (`egui-0.37.0/src/containers/window.rs:631`), where egui 0.36.1 fell back to
    /// `Frame::window(&style)`. Hand
    /// [`Surface::WindowTitleBar`] to `title_frame` to give the title bar its own chrome.
    Window,
    /// `Window::title_frame` (`egui/src/containers/window.rs:272`). Without it the title bar
    /// takes the window's frame; see [`Surface::Window`].
    WindowTitleBar,
    /// `Modal::frame` (`egui/src/containers/modal.rs:53`).
    Dialog,
    /// `Popup::frame` (`egui/src/containers/popup.rs:369`).
    Popover,
    /// The manual tooltip path: `Tooltip::popup` is a public field
    /// (`egui/src/containers/tooltip.rs:9`), so the frame is set in place and the tooltip
    /// still shown through `Tooltip::show` (`:101`), which does the tooltip bookkeeping:
    /// `let mut t = Tooltip::for_enabled(&r); t.popup = t.popup.frame(..); t.show(..)`.
    /// **`for_enabled`** (`:53-59`), which opens the popup only while the enabled widget is
    /// hovered long enough (`should_show_tooltip`, `:57`) — never `for_widget` (`:39`), which
    /// is "Always open (as long as this function is called)" (`:38`) and would pin the tooltip
    /// on screen. `for_disabled` (`:62`) is the same for a disabled widget.
    /// `Response::on_hover_text` does **not** take a frame — see spec §14 item 3.
    Tooltip,
    /// `Frame::show` (`egui/src/containers/frame.rs:404`) — the frame-taking spelling of
    /// `Ui::group`, which builds `Frame::group(self.style())` itself and takes no frame
    /// (`egui/src/ui.rs:2147-2148`).
    Card,
    /// `Panel::{left,right,top,bottom}(..).frame(..)` (`egui/src/containers/panel.rs:413`).
    Panel(PanelSide),
    /// `CentralPanel::frame` (`egui/src/containers/panel.rs:1206`): `defaults` chrome with
    /// `layout.window_margin`
    /// ([`LayoutMetrics::window_margin`](native_theme::next::LayoutMetrics::window_margin))
    /// as its inner margin on all four sides —
    /// the gap between the window's edge and its content, which is what the application's
    /// `CentralPanel` is. Where `window_margin` is `None` (spec §2, *Unstated sizes*) the inner
    /// margin stays `Frame::central_panel`'s own `8` (`egui/src/containers/frame.rs:192`).
    CentralPanel,
}

/// Which side a `Panel` is anchored to. Exhaustive on purpose: four sides is a closed fact of
/// 2-D screen geometry, not an API taxonomy that can churn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PanelSide {
    /// Anchored to the left edge (`Panel::left`).
    Left,
    /// Anchored to the right edge (`Panel::right`).
    Right,
    /// Anchored to the top edge (`Panel::top`).
    Top,
    /// Anchored to the bottom edge (`Panel::bottom`).
    Bottom,
}

/// One of four text roles, each a style of the 0.8.0 model's typography
/// (`native_theme::next::Typography`), laid over the body's, or the body's where the theme
/// defines no such style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextRole {
    /// Caption / small label text: `typography.caption`.
    Caption,
    /// Section heading text: `typography.headline`.
    SectionHeading,
    /// Dialog title text: `typography.title1`.
    DialogTitle,
    /// Large display / hero text: `typography.display`.
    Display,
}

/// Every `Role`, in declaration order: the layout of the atlas's cells (`SchemeStyles::cells`).
pub(crate) const ROLES: [Role; 25] = [
    Role::Window,
    Role::Button,
    Role::Input,
    Role::Checkbox,
    Role::Menu,
    Role::Tooltip,
    Role::Scrollbar,
    Role::Slider,
    Role::ProgressBar,
    Role::Tab,
    Role::Sidebar,
    Role::Toolbar,
    Role::StatusBar,
    Role::List,
    Role::Popover,
    Role::Splitter,
    Role::Separator,
    Role::Switch,
    Role::Dialog,
    Role::Spinner,
    Role::ComboBox,
    Role::SegmentedControl,
    Role::Card,
    Role::Expander,
    Role::Link,
];

impl Role {
    /// Every variant known to this build, in declaration order. Provided because the enum is
    /// `#[non_exhaustive]` and callers cannot write their own exhaustive list.
    #[must_use]
    pub fn all() -> &'static [Self] {
        &ROLES
    }

    /// The stable identifier used in `mapping.toml` and the generated `src/mapping.md`, e.g.
    /// `"combo_box"`. Equals the corresponding
    /// [`ResolvedTheme`](native_theme::next::ResolvedTheme) field name.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::Button => "button",
            Self::Input => "input",
            Self::Checkbox => "checkbox",
            Self::Menu => "menu",
            Self::Tooltip => "tooltip",
            Self::Scrollbar => "scrollbar",
            Self::Slider => "slider",
            Self::ProgressBar => "progress_bar",
            Self::Tab => "tab",
            Self::Sidebar => "sidebar",
            Self::Toolbar => "toolbar",
            Self::StatusBar => "status_bar",
            Self::List => "list",
            Self::Popover => "popover",
            Self::Splitter => "splitter",
            Self::Separator => "separator",
            Self::Switch => "switch",
            Self::Dialog => "dialog",
            Self::Spinner => "spinner",
            Self::ComboBox => "combo_box",
            Self::SegmentedControl => "segmented_control",
            Self::Card => "card",
            Self::Expander => "expander",
            Self::Link => "link",
        }
    }

    /// Position in [`ROLES`]: a fieldless enum's discriminant, in declaration order.
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

/// Every `RoleVariant`, in declaration order.
pub(crate) const VARIANTS: [RoleVariant; 4] = [
    RoleVariant::Normal,
    RoleVariant::Selected,
    RoleVariant::Disabled,
    RoleVariant::SelectedDisabled,
];

impl RoleVariant {
    /// `Selected` when `selected`, `Normal` otherwise.
    #[must_use]
    pub const fn from_selected(selected: bool) -> Self {
        if selected {
            Self::Selected
        } else {
            Self::Normal
        }
    }

    /// Every variant known to this build, in declaration order, for the same reason as
    /// [`Role::all`].
    #[must_use]
    pub fn all() -> &'static [Self] {
        &VARIANTS
    }

    /// The stable identifier a `mapping.toml` sink's `variant` names (spec §13.1): `"normal"`,
    /// `"selected"`, `"disabled"`, `"selected_disabled"`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Selected => "selected",
            Self::Disabled => "disabled",
            Self::SelectedDisabled => "selected_disabled",
        }
    }

    /// Position in [`VARIANTS`].
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

/// Every `Surface`, panel sides expanded, in the order of `Surface::key`'s list (spec §4.4).
pub(crate) const SURFACES: [Surface; 11] = [
    Surface::Window,
    Surface::WindowTitleBar,
    Surface::Dialog,
    Surface::Popover,
    Surface::Tooltip,
    Surface::Card,
    Surface::Panel(PanelSide::Left),
    Surface::Panel(PanelSide::Right),
    Surface::Panel(PanelSide::Top),
    Surface::Panel(PanelSide::Bottom),
    Surface::CentralPanel,
];

impl Surface {
    /// Every surface known to this build, panel sides expanded — 11 entries.
    #[must_use]
    pub fn all() -> &'static [Self] {
        &SURFACES
    }

    /// The stable identifier a `mapping.toml` sink's `surface` names (spec §13.1), one per entry
    /// of [`Surface::all`]: `"window"`, `"window_title_bar"`, `"dialog"`, `"popover"`,
    /// `"tooltip"`, `"card"`, `"panel_left"`, `"panel_right"`, `"panel_top"`,
    /// `"panel_bottom"`, `"central_panel"`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::WindowTitleBar => "window_title_bar",
            Self::Dialog => "dialog",
            Self::Popover => "popover",
            Self::Tooltip => "tooltip",
            Self::Card => "card",
            Self::Panel(PanelSide::Left) => "panel_left",
            Self::Panel(PanelSide::Right) => "panel_right",
            Self::Panel(PanelSide::Top) => "panel_top",
            Self::Panel(PanelSide::Bottom) => "panel_bottom",
            Self::CentralPanel => "central_panel",
        }
    }

    /// Position in [`SURFACES`]. A `match`, because `Panel` carries data and cannot be cast.
    pub(crate) fn index(self) -> usize {
        match self {
            Self::Window => 0,
            Self::WindowTitleBar => 1,
            Self::Dialog => 2,
            Self::Popover => 3,
            Self::Tooltip => 4,
            Self::Card => 5,
            Self::Panel(PanelSide::Left) => 6,
            Self::Panel(PanelSide::Right) => 7,
            Self::Panel(PanelSide::Top) => 8,
            Self::Panel(PanelSide::Bottom) => 9,
            Self::CentralPanel => 10,
        }
    }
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
    use native_theme::next::{Preset, Theme, ThemeContext};
    use std::collections::BTreeSet;

    /// The fields of the 0.8.0 `ResolvedTheme` that are no widget: the theme's identity and
    /// context, its global tokens and the application's own tokens.
    const GLOBAL_FIELDS: [&str; 14] = [
        "name",
        "preset",
        "context",
        "colors",
        "typography",
        "icons",
        "layout",
        "timings",
        "motion_tokens",
        "focus_ring",
        "caret",
        "elevations",
        "custom_colors",
        "custom_metrics",
    ];

    /// The widget fields of the 0.8.0 `ResolvedTheme` that are no role of their own, each with
    /// the cell that draws it.
    const WIDGETS_WITHOUT_A_ROLE: [(&str, &str); 3] = [
        (
            "text_area",
            "a multi-line `TextEdit` is drawn in `Role::Input`; its own border reaches it \
             through `next::text_area_margin` and `next::text_area_frame`",
        ),
        (
            "radio",
            "egui has no radio role: a `RadioButton` is drawn in its scope's cell and takes \
             its scope's ring; a ring the radio's indicator states is noted unmapped \
             (`next::build`)",
        ),
        (
            "menu_bar",
            "a menu bar's titles are drawn in `Role::Menu`'s cell with the bar's own fields \
             (`MenuBarTitles`, `ThemeAtlas::menu_bar_modifier`)",
        ),
    ];

    /// §4.4: exactly one `Role` per widget field of the 0.8.0 `ResolvedTheme`, and `key()` is
    /// that field's name; a widget field with no role is one of [`WIDGETS_WITHOUT_A_ROLE`],
    /// with the cell that draws it, so a widget the model gains fails here until it has a
    /// role or a reason. `serde_json`'s object keys are sorted, so the set is compared; the
    /// order is `ROLES`'s by construction.
    #[test]
    fn roles_are_the_widget_fields_of_resolved_theme() -> Result<(), Box<dyn std::error::Error>> {
        let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let value = serde_json::to_value(&resolved)?;
        let all: BTreeSet<&str> = value
            .as_object()
            .ok_or("a resolved theme serialises to an object")?
            .keys()
            .map(String::as_str)
            .collect();
        for global in GLOBAL_FIELDS {
            assert!(all.contains(global), "{global} is a field of ResolvedTheme");
        }
        let without: BTreeSet<&str> = WIDGETS_WITHOUT_A_ROLE.iter().map(|(f, _)| *f).collect();
        for (field, reason) in WIDGETS_WITHOUT_A_ROLE {
            assert!(all.contains(field), "{field} is a field of ResolvedTheme");
            assert!(!reason.is_empty(), "{field} has its reason");
        }
        let fields: BTreeSet<&str> = all
            .iter()
            .copied()
            .filter(|k| !GLOBAL_FIELDS.contains(k) && !without.contains(k))
            .collect();
        let keys: BTreeSet<&str> = Role::all().iter().map(|r| r.key()).collect();
        assert_eq!(keys, fields);
        assert_eq!(Role::all().len(), 25);
        assert_eq!(keys.len(), 25, "keys are distinct");
        for (i, r) in Role::all().iter().enumerate() {
            assert_eq!(r.index(), i, "{r:?}");
            assert_eq!(ROLES[i], *r);
        }
        Ok(())
    }

    #[test]
    fn role_variants_have_stable_keys_and_indices() {
        assert_eq!(
            RoleVariant::all(),
            &[
                RoleVariant::Normal,
                RoleVariant::Selected,
                RoleVariant::Disabled,
                RoleVariant::SelectedDisabled
            ]
        );
        assert_eq!(RoleVariant::Normal.key(), "normal");
        assert_eq!(RoleVariant::Selected.key(), "selected");
        assert_eq!(RoleVariant::Disabled.key(), "disabled");
        assert_eq!(RoleVariant::SelectedDisabled.key(), "selected_disabled");
        assert_eq!(RoleVariant::from_selected(true), RoleVariant::Selected);
        assert_eq!(RoleVariant::from_selected(false), RoleVariant::Normal);
        assert_eq!(RoleVariant::default(), RoleVariant::Normal);
        for (i, v) in RoleVariant::all().iter().enumerate() {
            assert_eq!(v.index(), i);
            assert_eq!(VARIANTS[i], *v);
        }
    }

    /// §4.4: eleven surfaces, panel sides expanded, with the eleven keys of `Surface::key`.
    #[test]
    fn surfaces_are_eleven_with_distinct_keys_and_stable_indices() {
        let keys: Vec<&str> = Surface::all().iter().map(|s| s.key()).collect();
        assert_eq!(
            keys,
            [
                "window",
                "window_title_bar",
                "dialog",
                "popover",
                "tooltip",
                "card",
                "panel_left",
                "panel_right",
                "panel_top",
                "panel_bottom",
                "central_panel"
            ]
        );
        for (i, s) in Surface::all().iter().enumerate() {
            assert_eq!(s.index(), i, "{s:?}");
            assert_eq!(SURFACES[i], *s);
        }
        assert_eq!(Surface::Panel(PanelSide::Top).key(), "panel_top");
    }

    /// §4.3: the two data-carrying `Note` variants are constructible and comparable.
    #[test]
    fn notes_carry_their_data() {
        let a = crate::Note::TransparentFill {
            path: "button.background",
        };
        let b = crate::Note::FontDataInvalid {
            family: "Inter".into(),
        };
        assert_ne!(a, b);
        assert_eq!(a.clone(), a);
        assert_eq!(format!("{b:?}"), "FontDataInvalid { family: \"Inter\" }");
    }
}
