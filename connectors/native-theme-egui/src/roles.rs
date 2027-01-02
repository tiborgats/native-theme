//! The two axes of the atlas — a widget's *content* style (`Role`, `RoleVariant`) and a
//! container's *chrome* (`Surface`, `PanelSide`) — and the text-scale roles (spec §4.4, §4.7).

/// A widget role: the *content* style for one kind of widget.
///
/// **Exactly one variant per widget field of
/// [`ResolvedTheme`](native_theme::ResolvedTheme)**, `text_area` and
/// `menu_bar` aside: a multi-line `TextEdit` is drawn in `Role::Input`, and its own border
/// reaches it through [`text_area_margin`](crate::text_area_margin) and
/// [`text_area_frame`](crate::text_area_frame); a menu bar's titles are drawn in `Role::Menu`'s
/// cell with the bar's own fields. And `ComboBoxList`, the open list of `combo_box`, which egui styles apart from the
/// field (`ComboBox::popup_style`).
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
    /// The open list of a combo box: `ResolvedTheme::combo_box`'s `list` and `item`, for
    /// `ComboBox::popup_style`. Its frame is `combo_box.list`'s, each property the menu's panel's,
    /// then the popover's, where the list states none; a row has no gap to the next, the padding
    /// `combo_box.row_padding`, else `combo_box.item`'s margin and padding, else `list.row`'s
    /// padding, the hovered and pressed look of `combo_box.item`, and a chosen row the fill of
    /// `combo_box.item(SELECTED)`, else the hovered row's, and the colour of
    /// `combo_box.item_label(SELECTED)`, each where stated. `native-theme-egui-widgets`'
    /// `ComboBox`, plain and editable, lays its open list in this role where the theme states
    /// `combo_box.list` or `combo_box.item`; where it states neither, in `Role::ComboBox`, the
    /// drop-down's own, as before 0.8.3: each row at least as tall as the field, padded as the
    /// field, the base style's gap between rows and its popup frame (that crate's
    /// `combo_box::list_role` gives the choice for egui's own `ComboBox`).
    ComboBoxList,
    /// The radio button: `ResolvedTheme::radio`. A `RadioButton` in it has the stated circle,
    /// its line inside its width, and the stated dot.
    Radio,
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
    /// The checked appearance of a `Checkbox` or `RadioButton` (which takes no
    /// selected flag of its own), drawn from `checkbox.indicator(CHECKED)` and
    /// `radio.indicator(CHECKED)`.
    /// Primary buttons, active tabs/segments, and on switches use their
    /// `Normal` cells via `Button::selected(..)`; every role but `Checkbox` and
    /// `Radio` has its `Normal` cell as its `Selected` one. A disabled checked
    /// control uses [`SelectedDisabled`](Self::SelectedDisabled).
    Selected,
    /// The platform's disabled appearance, written into `inactive` alongside
    /// the role's `disabled_opacity` as `Visuals::disabled_alpha`, which
    /// `Ui::disable` fades on top of those colours. Platforms dim by either
    /// disabled colours or opacity (leaving the other an identity); a link or a
    /// tool button the theme letters in a disabled colour of its own is not
    /// faded.
    Disabled,
    /// The disabled appearance of a checked `Checkbox` or `RadioButton`:
    /// `checkbox.indicator(DISABLED | CHECKED)` and
    /// `checkbox.label(DISABLED)`, or `radio`'s. Where the theme states no
    /// disabled fill for a checked box or circle, it keeps its checked fill and
    /// its mark faded by `disabled_alpha`; where it states one, it takes that
    /// fill and the mark the label's disabled colour (or a disabled mark colour
    /// the theme states). Every other role's `SelectedDisabled` cell is its
    /// `Disabled` one, a `Toolbar`'s always faded by the theme's opacity: use
    /// it for egui's `Button` that is on and disabled in a tool bar, which egui
    /// draws in the enabled one's colours.
    SelectedDisabled,
}

/// A container surface: the chrome (fill, stroke, corner radius, margins,
/// shadow) of one egui container.
///
/// Each surface frame starts from egui's default frame for that container
/// (built from the base style of the same colour scheme) and overrides only
/// the fields the theme states for that surface.
///
/// There is one variant per egui container chrome that accepts an
/// [`egui::Frame`] (`Popover` and `Tooltip` both attach to `Popup::frame` with
/// distinct native widgets). `TextEdit::frame` and `WidgetAtom::frame` are
/// widget-level rather than container surfaces, and menus are styled via
/// [`ThemeAtlas::role_modifier`](crate::ThemeAtlas::role_modifier) for
/// [`Role::Menu`] (which configures `menu.panel` and `menu.item` visuals on
/// the popup's `Style`). `Surface::Panel` carries a [`PanelSide`] matching
/// egui 0.37's unified `egui::Panel`.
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
    /// squared while the window is expanded (`:1429-1432`); egui 0.38.0, this crate's floor,
    /// does the same (`egui-0.38.0/src/containers/window.rs:638-639`), where egui 0.36.1 fell back
    /// to `Frame::window(&style)`. Hand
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
    /// `CentralPanel::frame` (`egui/src/containers/panel.rs:1206`): the base style's
    /// `panel_fill`, `colors.window.background`, with `layout.window_margin`
    /// ([`LayoutMetrics::window_margin`](native_theme::LayoutMetrics::window_margin))
    /// as its inner margin on all four sides —
    /// the gap between the window's edge and its content, which is what the application's
    /// `CentralPanel` is. Where `window_margin` is `None` (spec §2, *Unstated sizes*) the inner
    /// margin stays `Frame::central_panel`'s own `8` (`egui/src/containers/frame.rs:192`).
    CentralPanel,
    /// `Frame::show`, as [`Surface::Card`], in `group_box.container(NONE)`: the frame of a box of
    /// related controls. Its inner margin is the content's room on all four sides; the `group_box`
    /// of `native-theme-egui-widgets` lays a title in it as the theme states.
    GroupBox,
    /// `Panel::bottom(..).frame(..)` of a tool bar at the window's foot: `toolbar.bar(NONE)` as
    /// [`Surface::Panel`]`(`[`PanelSide::Top`]`)` frames it, but where the bar states its fill
    /// `Paint::None` the panel shows the window's own colour, `window.frame(normal)`'s fill (a
    /// bottom tool bar under kde-breeze, kde-more.md K971: #eff0f1 light, #202326 dark): the
    /// tools area a placement states (K950) lies at the top only. `Panel(Bottom)` stays the
    /// status bar's frame.
    ToolbarAtFoot,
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
/// (`native_theme::Typography`), laid over the body's, or the body's where the theme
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
pub(crate) const ROLES: [Role; 27] = [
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
    Role::ComboBoxList,
    Role::Radio,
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
    /// [`ResolvedTheme`](native_theme::ResolvedTheme) field name; `ComboBoxList`'s is the model's
    /// path of the part, `combo_box.list`.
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
            Self::ComboBoxList => "combo_box.list",
            Self::Radio => "radio",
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
pub(crate) const SURFACES: [Surface; 13] = [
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
    Surface::GroupBox,
    Surface::ToolbarAtFoot,
];

impl Surface {
    /// Every surface known to this build, panel sides expanded — 13 entries.
    #[must_use]
    pub fn all() -> &'static [Self] {
        &SURFACES
    }

    /// The stable identifier a `mapping.toml` sink's `surface` names (spec §13.1), one per entry
    /// of [`Surface::all`]: `"window"`, `"window_title_bar"`, `"dialog"`, `"popover"`,
    /// `"tooltip"`, `"card"`, `"panel_left"`, `"panel_right"`, `"panel_top"`,
    /// `"panel_bottom"`, `"central_panel"`, `"group_box"`, `"toolbar_at_foot"`.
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
            Self::GroupBox => "group_box",
            Self::ToolbarAtFoot => "toolbar_at_foot",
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
            Self::GroupBox => 11,
            Self::ToolbarAtFoot => 12,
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
    use native_theme::{Preset, Theme, ThemeContext};
    use std::collections::BTreeSet;

    /// The fields of the 0.8.0 `ResolvedTheme` that are no widget: the theme's identity and
    /// context, its global tokens and the application's own tokens.
    const GLOBAL_FIELDS: [&str; 15] = [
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
        "marks",
        "custom_colors",
        "custom_metrics",
    ];

    /// The widget fields of the 0.8.0 `ResolvedTheme` that are no role of their own, each with
    /// the cell that draws it.
    const WIDGETS_WITHOUT_A_ROLE: [(&str, &str); 10] = [
        (
            "text_area",
            "a multi-line `TextEdit` is drawn in `Role::Input`; its own border reaches it \
             through `text_area_margin` and `text_area_frame`",
        ),
        (
            "menu_bar",
            "a menu bar's titles are drawn in `Role::Menu`'s cell with the bar's own fields \
             (`MenuBarTitles`, `ThemeAtlas::menu_bar_modifier`)",
        ),
        (
            "group_box",
            "egui's group box is `Ui::group`, a frame and no style: the frame is \
             `Surface::GroupBox`, its title `native-theme-egui-widgets`' `group_box`'s, and its \
             content is drawn in the scope it stands in",
        ),
        (
            "message",
            "egui has no message and neither crate of ours draws one: an application's own \
             reads `message` with the public readers (`fill_of`, `padding_of`, …)",
        ),
        (
            "tag",
            "egui has no tag and neither crate of ours draws one: an application's own reads \
             `tag` with the public readers (`fill_of`, `padding_of`, …)",
        ),
        (
            "badge",
            "egui has no badge and neither crate of ours draws one: an application's own \
             reads `badge` with the public readers (`fill_of`, `padding_of`, …)",
        ),
        (
            "breadcrumb",
            "egui has no breadcrumb and neither crate of ours draws one: an application's own \
             reads `breadcrumb` with the public readers (`fill_of`, `padding_of`, …)",
        ),
        (
            "calendar",
            "egui has no calendar; the date picker's (the 0.8.3 spec, E19) is a popup in \
             `Role::Menu`'s cell, as KDE's date field opens a menu, reading `calendar` with the \
             public readers",
        ),
        (
            "tree",
            "egui has no tree and neither crate of ours draws one: an application's own reads \
             `tree` with the public readers (`fill_of`, `padding_of`, …)",
        ),
        (
            "rich_text",
            "egui lays no document, list or quote and neither crate of ours renders one: its \
             inline code (`Ui::code`, `RichText::code`) is text in any widget's scope, boxed by \
             the base style's `visuals.code`, which reads `rich_text.code` and \
             `rich_text.code_label`; an application's document view reads `rich_text` \
             with the public readers",
        ),
    ];

    /// The roles of a part of a widget field rather than of the field, each with its field and
    /// the reason it is a role of its own.
    const ROLES_OF_A_PART: [(Role, &str, &str); 1] = [(
        Role::ComboBoxList,
        "combo_box",
        "egui styles a combo box's open list apart from its field (`ComboBox::popup_style`)",
    )];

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
        let parts: BTreeSet<Role> = ROLES_OF_A_PART.iter().map(|(r, _, _)| *r).collect();
        let keys: BTreeSet<&str> = Role::all()
            .iter()
            .filter(|r| !parts.contains(r))
            .map(|r| r.key())
            .collect();
        assert_eq!(keys, fields);
        for (role, field, reason) in ROLES_OF_A_PART {
            assert!(
                keys.contains(field),
                "{field} is a widget field with a role"
            );
            let part = role
                .key()
                .strip_prefix(field)
                .and_then(|p| p.strip_prefix('.'));
            assert!(
                part.is_some_and(|p| !p.is_empty() && !p.contains('.')),
                "{role:?}'s key is `{field}.<part>`"
            );
            assert!(!reason.is_empty(), "{role:?} has its reason");
        }
        let all_keys: BTreeSet<&str> = Role::all().iter().map(|r| r.key()).collect();
        assert_eq!(Role::all().len(), 27);
        assert_eq!(all_keys.len(), 27, "keys are distinct");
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

    /// §4.4: thirteen surfaces, panel sides expanded, with the thirteen keys of `Surface::key`.
    #[test]
    fn surfaces_are_thirteen_with_distinct_keys_and_stable_indices() {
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
                "central_panel",
                "group_box",
                "toolbar_at_foot"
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
