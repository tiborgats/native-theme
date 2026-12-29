//! How gpui applies each theme home an element of docs/showcase-elements.toml
//! lists (its `homes`): the muted line Widget Info shows under each
//! `<home> <value>` row (the round-11 brief, section B). A line names the
//! route the value takes -- the connector's `ThemeColor` field (`colors.rs`),
//! its `native_theme_gpui::geometry::` builder, its `widgets::` control, or the showcase helper
//! that sets it -- or says "not reachable" with the upstream line that keeps
//! it out. Where the showcase could apply a home and does not, the line says
//! so and names what is drawn instead. Upstream citations are to
//! gpui-component 1.1.0, gpui-base 1.1.0 and gpui 0.3.0, but where one
//! names its version.

/// Each line as (element-id prefix, homes, line). The first entry whose
/// prefix the hovered element's id starts with and whose homes hold the home
/// asked for wins; the prefix "" matches every element, so an element's own
/// entries come before the generic one for the same home.
pub const HOW: &[(&str, &[&str], &str)] = &[
    // --- button: the toggle button that is on --------------------------------
    (
        "basic.buttons.toggle_on",
        &["button.body(CHECKED).fill"],
        "gpui: native_theme_gpui::geometry::button_checked's bg, replayed over the selected Button's style (demo::toggle_button)",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.label(CHECKED).color"],
        "gpui: native_theme_gpui::geometry::button_checked's text colour, over the selected Button's style (demo::toggle_button)",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.body(PRESSED).fill"],
        "gpui: where no rule states button.body(CHECKED).fill, ThemeColor button_active, which native_theme_gpui::apply sets from button.body(PRESSED).fill: gpui-component's own selected fill, themed, since native_theme_gpui::geometry::button_checked then sets no fill (0.8.0 spec §10, rule 0a; button/button.rs, ButtonVariant::selected; demo::toggle_button); where one does, that checked fill over it",
    ),
    (
        "basic.buttons.toggle_on",
        &[
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
        ],
        "not reachable: a selected Button takes no hover or press style, so the toggle that is on draws no hover border (gpui-component/button/button.rs, RenderOnce for Button)",
    ),
    (
        "basic.buttons.toggle_on",
        &[
            "button.body(HOVER|CHECKED).fill",
            "button.body(PRESSED|CHECKED).fill",
            "button.label(HOVER|CHECKED).color",
            "button.label(PRESSED|CHECKED).color",
            "button.label(PRESSED).color",
        ],
        "not reachable: a selected Button takes no hover or press style, so the toggle that is on keeps native_theme_gpui::geometry::button_checked's fill and text colour under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected; native-theme-gpui README, Limits)",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.body(CHECKED).stroke.color"],
        "gpui: native_theme_gpui::geometry::button_checked's border colour where a rule states the stroke for CHECKED, at native_theme_gpui::geometry::button's width, replayed over the selected Button's style (demo::toggle_button); where none does, native_theme_gpui::geometry::button's button.body(NONE).stroke.color stands",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.body(CHECKED).stroke.width"],
        "gpui: native_theme_gpui::geometry::button_checked draws the checked border at native_theme_gpui::geometry::button's width, which the selected Button keeps; where the stated checked width is another, it is not mapped (0.8.0 spec §10, rule 4) and the builder is not applied, its checked fill, label and border with it (gpui's border takes layout space; native-theme-gpui README, Limits)",
    ),
    (
        "basic.buttons.toggle_on",
        &[
            "button.body(HOVER|CHECKED).stroke.color",
            "button.body(HOVER|CHECKED).stroke.width",
            "button.body(PRESSED|CHECKED).stroke.color",
            "button.body(PRESSED|CHECKED).stroke.width",
        ],
        "not reachable: a selected Button takes no hover or press style, so the toggle that is on keeps native_theme_gpui::geometry::button_checked's border under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected; native-theme-gpui README, Limits)",
    ),
    // --- button: a dialog's default button, native_theme_gpui::variants::default_button ----------
    (
        "basic.buttons.dialog_default",
        &[
            "button.body(NONE; variant=Primary).stroke.color",
            "button.body(NONE; variant=Primary).stroke.width",
            "button.body(HOVER; variant=Primary).stroke.color",
            "button.body(HOVER; variant=Primary).stroke.width",
            "button.body(PRESSED; variant=Primary).stroke.color",
            "button.body(PRESSED; variant=Primary).stroke.width",
            "button.body(NONE; variant=Primary).corners",
        ],
        "gpui: not applied — where the theme states no button.body(DEFAULT).fill the Button is .primary(), rounded by native_theme_gpui::geometry::button's button.body(NONE) and edged by it at rest, no variant asked (native-theme-gpui mapping/builders.rs, button), and under the pointer and pressed in the primary token (gpui-component 1.1.0 button/button.rs:1174, primary); where it states one, native_theme_gpui::variants::default_button's frame",
    ),
    (
        "basic.buttons.dialog_default",
        &[
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.width",
        ],
        "not drawn: gpui-component styles a focused Button after the caller's style and gives no hook for it, so the focused default button, a Primary Button or one on the default button's own custom variant, is bordered in ThemeColor ring where it has a border width, and where it has none in a 1 px line inside it in its text colour at 60 %, with the band round it where the band is on (gpui-component 1.1.0 button/button.rs:1006-1008, focus_style; styled.rs:270-330, focus_style; native-theme-gpui README, Limits), and only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(DEFAULT).fill"],
        "gpui: native_theme_gpui::geometry::default_button_rest's bg at rest, laid over the Button's own geometry refinement, and native_theme_gpui::variants::default_button's hover fill; where unstated the Button is .primary(), ThemeColor primary",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.label(DEFAULT).color"],
        "gpui: native_theme_gpui::variants::default_button's foreground, in every state; where the theme states no button.body(DEFAULT).fill the Primary Button's button_primary_foreground",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(DEFAULT).stroke.color"],
        "gpui: native_theme_gpui::geometry::default_button_rest's border colour at rest, after native_theme_gpui::geometry::button; under the pointer and pressed native_theme_gpui::variants::default_button's color, button.body(HOVER).stroke.color where stated",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(NONE).stroke.color"],
        "gpui: native_theme_gpui::geometry::button's border colour at rest where the Button is .primary(); where the theme states button.body(DEFAULT).fill, the fallback of native_theme_gpui::geometry::default_button_rest's frame and of native_theme_gpui::variants::default_button's colour where button.body(DEFAULT).stroke.color and button.body(HOVER).stroke.color are unstated",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(HOVER).stroke.color"],
        "gpui: native_theme_gpui::variants::default_button's color, the border under the pointer and pressed, where the theme states button.body(DEFAULT).fill; elsewhere the Button is .primary(), whose hover and press border is the primary token (gpui-component 1.1.0 button/button.rs:1174, primary) and whose rest border is native_theme_gpui::geometry::button's button.body(NONE).stroke.color (native-theme-gpui/mapping/builders.rs:51, line_of)",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER).stroke.color's, native_theme_gpui::variants::default_button's color (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant); elsewhere the Button is .primary(), whose press border is the primary token (gpui-component 1.1.0 button/button.rs:1174, primary)",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.label(NONE).color"],
        "gpui: native_theme_gpui::variants::default_button_states's label where the theme states button.body(DEFAULT).fill and no button.label(DEFAULT).color, the variant's foreground in every state; elsewhere the Button is .primary(), lettered in ThemeColor button_primary_foreground (gpui-component 1.1.0 button/button.rs:1125, button_primary_foreground)",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(PRESSED).fill"],
        "gpui: native_theme_gpui::variants::default_button's active, ThemeColor button_active (colors.rs), the pressed fill, where the theme states button.body(DEFAULT).fill; elsewhere the Button is .primary(), pressed in ThemeColor button_primary_active (gpui-component 1.1.0 button/button.rs:1342, button_primary_active), which the connector sets to primary_active, a shade of primary (colors.rs)",
    ),
    // --- button: the Basic page's buttons, native_theme_gpui::variants::bordered_button -----------
    (
        "basic.buttons.default",
        &["button.body(HOVER).stroke.color"],
        "gpui: native_theme_gpui::variants::bordered_button's colour, the border hovered and pressed, where the theme states one; at rest, selected and disabled the border is native_theme_gpui::geometry::button's button.body(NONE).stroke.color, which upstream replays over those states (gpui-component/button/button.rs, RenderOnce for Button); else the Button is upstream's Default (demo::ButtonKind)",
    ),
    (
        "basic.buttons.default",
        &["button.body(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER).stroke.color's, native_theme_gpui::variants::bordered_button's colour (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "basic.buttons.tooltip",
        &["button.body(HOVER).stroke.color"],
        "gpui: native_theme_gpui::variants::bordered_button's colour, the border hovered and pressed, where the theme states one; at rest, selected and disabled the border is native_theme_gpui::geometry::button's button.body(NONE).stroke.color, which upstream replays over those states (gpui-component/button/button.rs, RenderOnce for Button); else the Button is upstream's Default (demo::ButtonKind)",
    ),
    (
        "basic.buttons.tooltip",
        &["button.body(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER).stroke.color's, native_theme_gpui::variants::bordered_button's colour (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "basic.buttons.toggle_off",
        &["button.body(HOVER).stroke.color"],
        "gpui: native_theme_gpui::variants::bordered_button's colour, the border hovered and pressed, where the theme states one; at rest, selected and disabled the border is native_theme_gpui::geometry::button's button.body(NONE).stroke.color, which upstream replays over those states (gpui-component/button/button.rs, RenderOnce for Button); else the Button is upstream's Default (demo::ButtonKind)",
    ),
    (
        "basic.buttons.toggle_off",
        &["button.body(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER).stroke.color's, native_theme_gpui::variants::bordered_button's colour (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "basic.buttons.primary",
        &[
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
        ],
        "not reachable: a Primary Button's hover and press border is the primary token (gpui-component 1.1.0 button/button.rs:1174, primary); at rest it is native_theme_gpui::geometry::button's button.body(NONE).stroke.color (native-theme-gpui/mapping/builders.rs:51, line_of)",
    ),
    (
        "basic.buttons.primary",
        &[
            "button.body(HOVER; variant=Primary).stroke.color",
            "button.body(PRESSED; variant=Primary).stroke.color",
        ],
        "not reachable: a Primary Button's hover and press border is the primary token (gpui-component 1.1.0 button/button.rs:1174, primary)",
    ),
    (
        "basic.buttons.primary",
        &[
            "button.body(NONE; variant=Primary).stroke.color",
            "button.body(NONE; variant=Primary).corners",
            "button.body(NONE; variant=Primary).stroke.width",
            "button.body(HOVER; variant=Primary).stroke.width",
            "button.body(PRESSED; variant=Primary).stroke.width",
        ],
        "gpui: not applied — native_theme_gpui::geometry::button edges and rounds the Primary Button as every Button, by button.body(NONE), no variant asked (native-theme-gpui mapping/builders.rs, button)",
    ),
    (
        "basic.buttons.primary",
        &[
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.width",
        ],
        "not drawn: gpui-component styles a focused Button after the caller's style and gives no hook for it, so a focused Primary Button's border is ThemeColor ring where it has a border width, and where it has none a 1 px line inside it in its text colour at 60 %, with the band round it where the band is on (gpui-component 1.1.0 button/button.rs:1006-1008, focus_style; styled.rs:270-330, focus_style; native-theme-gpui README, Limits), and only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)",
    ),
    // --- button: Widget Info's Copy, native_theme_gpui::variants::ghost_button ---------------
    (
        "chrome.info.copy",
        &["button.body(HOVER; variant=Flat).fill"],
        FLAT_GHOST_HOVER_FILL,
    ),
    (
        "chrome.info.copy",
        &["button.body(PRESSED; variant=Flat).fill"],
        FLAT_GHOST_PRESSED_FILL,
    ),
    ("chrome.info.copy", COPY_LABEL_HOMES, COPY_PANEL_LABEL),
    (
        "chrome.info.copy",
        &["button.body(HOVER; variant=Flat).stroke.color"],
        "gpui: native_theme_gpui::variants::ghost_button's colour, the border under the pointer and pressed, button.body(HOVER; variant=Flat).stroke.color where a rule states it, laid out by native_theme_gpui::geometry::ghost_button_rest_own_padding around upstream's own padding and hidden at rest (inspector.rs, listed_info; support::ghost_variant)",
    ),
    (
        "chrome.info.copy",
        FLAT_PRESSED_EDGE_HOMES,
        FLAT_ONE_BORDER_COLOUR,
    ),
    (
        "chrome.info.copy",
        &["button.body(HOVER; variant=Flat).stroke.width"],
        "gpui: native_theme_gpui::geometry::ghost_button_rest_own_padding's border width, the hovered flat body's, where a rule states button.body(HOVER; variant=Flat).stroke.color, transparent at rest and coloured under the pointer and pressed, around upstream's own padding (native-theme-gpui mapping/builders.rs, ghost_rest_within; inspector.rs, listed_info)",
    ),
    (
        "chrome.info.copy",
        &["button.body(PRESSED; variant=Flat).stroke.width"],
        "not reachable: the Copy button's border is native_theme_gpui::geometry::ghost_button_rest_own_padding's in every state, the hovered flat body's width, which native_theme_gpui::variants::ghost_button colours under the pointer and pressed (native-theme-gpui mapping/builders.rs, ghost_rest_within)",
    ),
    ("chrome.info.copy", FLAT_FOCUS_HOMES, FLAT_FOCUS_RING),
    (
        "chrome.info.copy",
        &[
            "button.body(NONE).corners",
            "button.body(NONE; variant=Flat).corners",
        ],
        "not drawn: the Copy button is rounded by upstream's ButtonRounded::Medium, Theme::radius, which the connector sets from layout.corner_radius (gpui-component 0.10.0 button/button.rs, RenderOnce for Button; native-theme-gpui native-theme-gpui/mapping.rs, theme_scalars)",
    ),
    (
        "chrome.info.copy",
        &["layout.corner_radius"],
        "gpui: upstream's ButtonRounded::Medium, Theme::radius, which the connector sets from layout.corner_radius, rounds the Copy button, a Button whose refinement sets no corners (gpui-component 0.10.0 button/button.rs, RenderOnce for Button; native-theme-gpui native-theme-gpui/mapping.rs, theme_scalars; native-theme-gpui mapping/builders.rs, ghost_rest_within)",
    ),
    (
        "chrome.info.copy",
        &[
            "button.body(NONE).padding.top",
            "button.body(NONE).padding.right",
            "button.body(NONE).padding.bottom",
            "button.body(NONE).padding.left",
        ],
        COPY_OWN_PADDING,
    ),
    ("chrome.info.copy", TOOL_FLAT_PADDING, COPY_OWN_PADDING),
    // --- button: the pages menu, a flat widgets::Button -----------------------------------
    (
        "chrome.page_tabs.menu.icon",
        &["button.label(NONE; variant=Flat).color"],
        "gpui: the icon's colour at rest where no rule states button.icon(NONE; variant=Flat).color, widgets::Button's (ButtonLook::of)",
    ),
    (
        "chrome.page_tabs.menu.icon",
        &[
            "button.icon(NONE; variant=Flat).color",
            "button.icon(HOVER; variant=Flat).color",
            "button.icon(PRESSED; variant=Flat).color",
        ],
        "gpui: widgets::Button's icon colour in the state, where stated, else its label's there; an icon set's image takes no tint (ButtonLook::of)",
    ),
    (
        "chrome.page_tabs.menu",
        &[
            "button.label(NONE).color",
            "button.label(HOVER).color",
            "button.label(PRESSED).color",
            "button.body(HOVER).fill",
            "button.body(PRESSED).fill",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
            "button.body(NONE).corners",
            "button.body(NONE).padding.top",
            "button.body(NONE).padding.right",
            "button.body(NONE).padding.bottom",
            "button.body(NONE).padding.left",
        ],
        "gpui: through the flat variant alone, which a rule that names no variant states too: widgets::Button reads button.body and button.label at variant Flat (ButtonLook::of; demo::native_tab_bar)",
    ),
    (
        "chrome.page_tabs.menu",
        &[
            "button.body(HOVER; variant=Flat).fill",
            "button.body(PRESSED; variant=Flat).fill",
            "button.body(HOVER; variant=Flat).stroke.color",
            "button.body(HOVER; variant=Flat).stroke.width",
            "button.body(PRESSED; variant=Flat).stroke.color",
            "button.body(PRESSED; variant=Flat).stroke.width",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
        ],
        "gpui: widgets::Button's body frame in the state, the pressed one while its menu is open too (native-theme-gpui widgets/button.rs, Button::built; widgets/frame.rs, PartFrame::answering)",
    ),
    (
        "chrome.page_tabs.menu",
        &[
            "button.label(NONE; variant=Flat).color",
            "button.label(HOVER; variant=Flat).color",
            "button.label(PRESSED; variant=Flat).color",
        ],
        "gpui: the icon's colour in the state where no rule states button.icon's, the button having no label (ButtonLook::of)",
    ),
    (
        "chrome.page_tabs.menu",
        &["button.body(NONE; variant=Flat).corners"],
        "gpui: widgets::Button's body radius (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "chrome.page_tabs.menu",
        TOOL_FLAT_PADDING,
        "gpui: widgets::Button pads the icon by the stated side, the resting framed button's line added (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(HOVER).stroke.color"],
        "gpui: native_theme_gpui::variants::ghost_button's colour, the border under the pointer and pressed while the side panel is closed, button.body(HOVER; variant=Flat).stroke.color where a rule states it, laid out by native_theme_gpui::geometry::ghost_button_rest; while it is open the toggle is selected, and a selected Button takes no hover or press style (demo::panel_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER; variant=Flat).stroke.color's, native_theme_gpui::variants::ghost_button's colour (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "chrome.page_tabs.menu",
        &["icons.sizes.small"],
        "gpui: the set's ChevronDown Icon::with_size (demo::native_tab_bar)",
    ),
    (
        "chrome.page_tabs.menu",
        &["icons.theme"],
        "gpui: the ChevronDown of the chosen freedesktop theme (Showcase::sample_icon)",
    ),
    (
        "chrome.page_tabs.menu",
        &["icons.set"],
        "gpui: the ChevronDown of the chosen set, none mixed in (Showcase::sample_icon)",
    ),
    // --- button: the icon-only buttons, native_theme_gpui::variants::toolbar_button and ghost_button
    // Save, the disabled one (demo::icon_button, `disabled`).
    (
        "basic.icons.save",
        &["toolbar.button(DISABLED).fill"],
        "gpui: native_theme_gpui::geometry::toolbar_button_disabled's bg, where a rule states it for DISABLED, over native_theme_gpui::geometry::toolbar_button_rest's, both replayed over gpui-component's disabled style (demo::icon_button; native-theme-gpui mapping/builders.rs, toolbar_button_disabled; gpui-component 1.1.0 button/button.rs:900-916, styles)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button(DISABLED).corners"],
        "gpui: native_theme_gpui::geometry::toolbar_button_disabled's corner radius, where a rule states it for DISABLED, over native_theme_gpui::geometry::toolbar_button_rest's, both replayed over gpui-component's disabled style (demo::icon_button; native-theme-gpui mapping/builders.rs, toolbar_button_disabled; gpui-component 1.1.0 button/button.rs:900-916, styles)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button(NONE).fill"],
        "gpui: native_theme_gpui::geometry::toolbar_button_rest's bg, where stated, over the outline's transparent one, replayed over gpui-component's disabled style, toolbar.button(DISABLED).fill laid over it where a rule states that; where none is, the disabled style's own, the variant's colour at 15 % (native-theme-gpui mapping/builders.rs, toolbar_capsule; gpui-component 1.1.0 button/button.rs:900-916, styles; :1445-1454, ButtonVariant::disabled)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button(NONE).corners"],
        "gpui: native_theme_gpui::geometry::toolbar_button_rest's corner radius, where stated, replayed over gpui-component's disabled style, toolbar.button(DISABLED).corners laid over it where a rule states that (native-theme-gpui mapping/builders.rs, toolbar_capsule; gpui-component 1.1.0 button/button.rs:900-916, styles)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button(HOVER).stroke.color"],
        "gpui: where a rule states it, native_theme_gpui::geometry::toolbar_button_rest lays out a transparent border of button.body(NONE).stroke.width, each stated padding side less it; its colour is not drawn: a disabled Button takes no hover style (gpui-component 1.1.0 button/button.rs:781, disabled)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button_label(NONE).color"],
        "not drawn: no builder reads the toolbar's label at rest, and a disabled Button is lettered in its disabled text colour, toolbar.button_label(DISABLED).color where a rule states it, else gpui-component's own (demo::icon_button; gpui-component 1.1.0 button/button.rs:1445-1456, ButtonVariant::disabled)",
    ),
    (
        "basic.icons.",
        &["toolbar.button_label(NONE).color"],
        "not drawn: no builder of a tool Button reads the toolbar's label at rest; the Button is lettered in its variant's foreground, native_theme_gpui::variants::toolbar_button's, the ghost's ThemeColor secondary_foreground, which its untinted Icon takes (demo::icon_button; gpui-component/button/button.rs:1309-1315, text_color)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button_label(DISABLED).color"],
        "gpui: native_theme_gpui::geometry::toolbar_button_disabled's text colour, where a rule states it for DISABLED, replayed over gpui-component's disabled style: the label's where the set has no icon for the button, and the icon's where no rule states toolbar.button_icon(DISABLED).color, an untinted Icon taking the Button's text colour (demo::icon_button; native-theme-gpui mapping/builders.rs, toolbar_button_disabled; gpui-component 1.1.0 button/button.rs:900-916, styles; src/icon.rs, into_svg)",
    ),
    (
        "basic.icons.save",
        &["colors.window.foreground_muted"],
        "gpui: ThemeColor muted_foreground, which native_theme_gpui::apply sets from it: where no rule states toolbar.button_label(DISABLED).color, gpui-component letters a disabled Button in it at half alpha, the label's colour where the set has no icon for it and the icon's where no rule tints it for DISABLED (gpui-component 1.1.0 button/button.rs:1445-1456, ButtonVariant::disabled; src/icon.rs, into_svg)",
    ),
    (
        "basic.icons.save",
        &["colors.disabled_opacity", "button.disabled_opacity"],
        "not drawn: gpui-component dims a disabled Button by its own disabled colours, not by an opacity, and native_theme_gpui::geometry::button_disabled, which fades by button.disabled_opacity, is the push button's (gpui-component 1.1.0 button/button.rs:1445-1456, ButtonVariant::disabled; demo::icon_button)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button_icon(DISABLED).color"],
        "gpui: the SVG Icon's colour, native_theme_gpui::geometry::toolbar_button_icon_color in DISABLED, where a rule states it for DISABLED; else the disabled Button's text colour, toolbar.button_label(DISABLED).color where a rule states it (native_theme_gpui::geometry::toolbar_button_disabled), else muted_foreground at half alpha (demo::tool_icon_tinted; gpui-component 1.1.0 src/icon.rs, into_svg; button/button.rs:1445-1456, ButtonVariant::disabled)",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button(CHECKED).fill"],
        "gpui: toolbar.button(CHECKED).fill, native_theme_gpui::geometry::toolbar_button_checked's bg, over the selected toolbar Button; where that refinement cannot be built (no 0.8.0 theme, or a home it reads stated in a form gpui cannot take, which Widget Info names), it is not applied and the selected Button keeps native_theme_gpui::geometry::toolbar_button_rest's fill where that applies, toolbar.button(NONE).fill where stated, else its transparent one where the toolbar's outline is stated, and otherwise its variant's selected fill (button/button.rs, ButtonVariant::selected); its corners are toolbar.button(NONE).corners where stated, which that rest refinement sets",
    ),
    (
        "basic.icons.edit",
        &["button.label(CHECKED).color"],
        "gpui: toolbar.button_label(CHECKED).color where a rule states it for CHECKED, else button.label(CHECKED).color, native_theme_gpui::geometry::toolbar_button_checked's text colour, where a rule states the toolbar's checked fill, toolbar.button(CHECKED).fill; where neither label is stated, none, the variant's own foreground; where that refinement cannot be built (no 0.8.0 theme, or a home it reads stated in a form gpui cannot take, which Widget Info names), the variant's own foreground too",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button(CHECKED).stroke.color"],
        "gpui: toolbar.button(CHECKED).stroke.color, native_theme_gpui::geometry::toolbar_button_checked's border colour, at native_theme_gpui::geometry::toolbar_button_rest's width, kept under the pointer and pressed: a selected Button takes no hover or press style (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected)",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button_label(CHECKED).color"],
        "gpui: native_theme_gpui::geometry::toolbar_button_checked's text colour while the switch is on, where a rule states it for CHECKED, before button.label(CHECKED).color; where neither label is stated, the variant's own foreground (native-theme-gpui mapping/builders.rs, toolbar_button_checked)",
    ),
    (
        "basic.icons.edit",
        &[
            "toolbar.button(HOVER|CHECKED).fill",
            "toolbar.button(PRESSED|CHECKED).fill",
            "toolbar.button_label(HOVER|CHECKED).color",
            "toolbar.button_label(PRESSED|CHECKED).color",
        ],
        "not reachable: a selected Button takes no hover or press style, so the switch while on keeps its checked fill and label under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected)",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button_icon(NONE).color"],
        "gpui: while the switch is off, the SVG Icon's colour, native_theme_gpui::geometry::toolbar_button_icon_color at rest, where stated; else the Button's text colour (demo::tool_icon_tinted; gpui-component 0.10.0 src/icon.rs, into_svg); while it is on, toolbar.button_icon(CHECKED).color's instead",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button_icon(CHECKED).color"],
        "gpui: while the switch is on, the SVG Icon's colour, native_theme_gpui::geometry::toolbar_button_icon_color in CHECKED, where a rule states it for CHECKED; else the selected Button's text colour (demo::tool_icon_tinted; gpui-component 0.10.0 src/icon.rs, into_svg)",
    ),
    (
        "basic.icons.edit",
        &[
            "toolbar.button_icon(HOVER|CHECKED).color",
            "toolbar.button_icon(PRESSED|CHECKED).color",
        ],
        CHECKED_ICON_STATE_TINT,
    ),
    (
        "basic.icons.edit",
        &[
            "toolbar.button_icon(HOVER).color",
            "toolbar.button_icon(PRESSED).color",
        ],
        "not reachable: an Icon takes one colour, the tint of the state its Button is built in, so it stays under the pointer and pressed: while the switch is off the tint at rest, toolbar.button_icon(NONE).color's where stated; while it is on toolbar.button_icon(CHECKED).color's where a rule states it for CHECKED; else the Button's text colour (gpui-component 0.10.0 src/icon.rs, Styled for Icon; demo::tool_icon_tinted; native-theme-gpui README, Limits)",
    ),
    (
        "basic.icons.edit",
        &["toolbar.button(CHECKED).stroke.width"],
        "not drawn: native_theme_gpui::geometry::toolbar_button_checked's border is drawn at native_theme_gpui::geometry::toolbar_button_rest's width, button.body(NONE).stroke.width (native-theme-gpui mapping/builders.rs, toolbar_button_checked)",
    ),
    (
        "basic.icons.edit",
        &[
            "toolbar.button(HOVER|CHECKED).stroke.width",
            "toolbar.button(PRESSED|CHECKED).stroke.color",
            "toolbar.button(PRESSED|CHECKED).stroke.width",
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.color",
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.width",
        ],
        "not reachable: a selected Button takes no hover or press style, so the switch while on keeps toolbar.button(CHECKED).stroke.color at native_theme_gpui::geometry::toolbar_button_rest's width under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected)",
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(NONE).fill"],
        TOOL_REST_FILL,
    ),
    (
        "basic.icons.",
        &["toolbar.button(NONE).fill"],
        TOOL_REST_FILL,
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(NONE).corners"],
        TOOL_REST_CORNERS,
    ),
    (
        "basic.icons.",
        &["toolbar.button(NONE).corners"],
        TOOL_REST_CORNERS,
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button_icon(NONE).color"],
        TOOL_ICON_REST,
    ),
    (
        "basic.icons.",
        &["toolbar.button_icon(NONE).color"],
        TOOL_ICON_REST,
    ),
    ("chrome.toolbar.", TOOL_ICON_STATES, TOOL_ICON_STATE_TINT),
    ("basic.icons.", TOOL_ICON_STATES, TOOL_ICON_STATE_TINT),
    ("chrome.toolbar.", TOOL_REST_EDGE_HOMES, TOOL_REST_EDGE),
    ("basic.icons.", TOOL_REST_EDGE_HOMES, TOOL_REST_EDGE),
    ("chrome.toolbar.", TOOL_STATE_WIDTHS, TOOL_STATE_WIDTH),
    ("basic.icons.", TOOL_STATE_WIDTHS, TOOL_STATE_WIDTH),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(CHECKED; variant=Flat).stroke.color",
            "button.body(CHECKED; variant=Flat).stroke.width",
        ],
        "gpui: native_theme_gpui::geometry::ghost_button_checked's border, its colour and width, while the side panel is open, where a rule states it for CHECKED, each stated padding side less the width; kept under the pointer and pressed, a selected Button taking no hover or press style (demo::panel_toggle; gpui-component 1.1.0 button/button.rs:781, selected)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(HOVER|CHECKED; variant=Flat).stroke.color",
            "button.body(HOVER|CHECKED; variant=Flat).stroke.width",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.color",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.width",
        ],
        "not reachable: a selected Button takes no hover or press style, so the open toggle keeps native_theme_gpui::geometry::ghost_button_checked's border under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(FOCUS_VISIBLE|CHECKED; variant=Flat).stroke.color",
            "button.body(FOCUS_VISIBLE|CHECKED; variant=Flat).stroke.width",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
        ],
        "not reachable: a focused Button's border is gpui-component's own focus style, ThemeColor ring, not a stroke the theme states for the state (styled.rs, focus_style), drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(HOVER; variant=Flat).stroke.width"],
        "gpui: native_theme_gpui::geometry::ghost_button_rest's border width while the side panel is closed, the hovered flat body's, where a rule states button.body(HOVER; variant=Flat).stroke.color, transparent at rest and coloured under the pointer and pressed, each stated padding side less it; while it is open the toggle is selected and edged by native_theme_gpui::geometry::ghost_button_checked instead (native-theme-gpui mapping/builders.rs, ghost_rest_within; demo::panel_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(HOVER|CHECKED; variant=Flat).fill",
            "button.body(PRESSED|CHECKED; variant=Flat).fill",
            "button.label(HOVER|CHECKED; variant=Flat).color",
            "button.label(PRESSED|CHECKED; variant=Flat).color",
        ],
        "not reachable: a selected Button takes no hover or press style, so the open toggle keeps demo::ghost_checked_variant's fill and text colour under the pointer and pressed (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected; native-theme-gpui README, Limits)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.icon(NONE; variant=Flat).color",
            "button.icon(CHECKED; variant=Flat).color",
        ],
        "gpui: the SVG Icon's colour, native_theme_gpui::geometry::ghost_button_icon_color in the state the toggle is built in, while the side panel is closed button.icon(NONE; variant=Flat).color where stated, while it is open button.icon(CHECKED; variant=Flat).color where a rule states it for CHECKED; else the Button's text colour (demo::tool_icon_tinted, demo::panel_toggle; gpui-component 0.10.0 src/icon.rs, into_svg)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.icon(HOVER|CHECKED; variant=Flat).color",
            "button.icon(PRESSED|CHECKED; variant=Flat).color",
        ],
        CHECKED_ICON_STATE_TINT,
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.icon(HOVER; variant=Flat).color",
            "button.icon(PRESSED; variant=Flat).color",
        ],
        "not reachable: an Icon takes one colour, so the closed toggle's icon keeps the tint of the state it is built in, button.icon(NONE; variant=Flat).color's, under the pointer and pressed (demo::tool_icon_tinted; gpui-component 0.10.0 src/icon.rs, Styled for Icon; native-theme-gpui README, Limits)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(CHECKED).fill"],
        "not drawn: demo::ghost_checked_variant fills the open toggle with the flat button's button.body(CHECKED; variant=Flat).fill in its place, not the push button's (demo::panel_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(CHECKED).color"],
        "not drawn: demo::ghost_checked_variant letters the open toggle in the flat button's button.label(CHECKED; variant=Flat).color in its place, not the push button's (demo::panel_toggle)",
    ),
    (
        "chrome.toolbar.",
        &["button.label(NONE).color"],
        "gpui: toolkit::variants::ghost_button's foreground, ThemeColor secondary_foreground",
    ),
    (
        "basic.icons.",
        &["button.label(NONE).color"],
        "gpui: toolkit::variants::ghost_button's foreground, ThemeColor secondary_foreground",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(NONE).color"],
        "gpui: toolkit::variants::ghost_button's foreground, ThemeColor secondary_foreground",
    ),
    (
        "chrome.toolbar.",
        &["button.body(HOVER).fill"],
        "gpui: native_theme_gpui::variants::toolbar_button's hover where no rule states toolbar.button(HOVER).fill, ThemeColor secondary_hover (colors.rs)",
    ),
    (
        "basic.icons.",
        &["button.body(HOVER).fill"],
        "gpui: native_theme_gpui::variants::toolbar_button's hover where no rule states toolbar.button(HOVER).fill, ThemeColor secondary_hover (colors.rs)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(HOVER).fill"],
        "gpui: toolkit::variants::ghost_button's hover, ThemeColor secondary_hover (colors.rs)",
    ),
    (
        "chrome.toolbar.",
        &["button.label(HOVER).color"],
        TOOL_PUSH_HOVER_LABEL,
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button_label(HOVER).color"],
        TOOL_HOVER_LABEL,
    ),
    (
        "basic.icons.",
        &["button.label(HOVER).color"],
        TOOL_PUSH_HOVER_LABEL,
    ),
    (
        "basic.icons.",
        &["toolbar.button_label(HOVER).color"],
        TOOL_HOVER_LABEL,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(HOVER).color"],
        GHOST_PUSH_HOVER_LABEL,
    ),
    (
        "chrome.toolbar.",
        &["button.body(PRESSED).fill"],
        "gpui: native_theme_gpui::variants::toolbar_button's active where no rule states toolbar.button(PRESSED).fill, ThemeColor secondary_active (colors.rs)",
    ),
    (
        "basic.icons.",
        &["button.body(PRESSED).fill"],
        "gpui: native_theme_gpui::variants::toolbar_button's active where no rule states toolbar.button(PRESSED).fill, ThemeColor secondary_active (colors.rs)",
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).corners"],
        "gpui: button.body(NONE).corners rounds the tool button's box where stated (demo::tool_button_box)",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).corners"],
        "gpui: button.body(NONE).corners rounds the tool button's box where stated (demo::tool_button_box)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE).corners"],
        "gpui: button.body(NONE).corners rounds the tool button's box where stated (demo::tool_button_box)",
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).padding.top"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).padding.right"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).padding.bottom"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).padding.left"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).padding.top"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).padding.right"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).padding.bottom"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).padding.left"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    ("chrome.toolbar.", TOOL_FLAT_PADDING, TOOL_PADDING_NOT_FLAT),
    ("basic.icons.", TOOL_FLAT_PADDING, TOOL_PADDING_NOT_FLAT),
    (
        "chrome.status_bar.toggle",
        TOOL_FLAT_PADDING,
        FLAT_PADDING_AS_TOOL,
    ),
    (
        "chrome.toolbar.",
        &["button.body(NONE).stroke.width"],
        "gpui: button.body(NONE).stroke.width, native_theme_gpui::geometry::toolbar_button_rest's border width, where a rule states toolbar.button(HOVER).stroke.color",
    ),
    (
        "basic.icons.",
        &["button.body(NONE).stroke.width"],
        "gpui: button.body(NONE).stroke.width, native_theme_gpui::geometry::toolbar_button_rest's border width, where a rule states toolbar.button(HOVER).stroke.color",
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(HOVER).fill"],
        "gpui: toolbar.button(HOVER).fill, native_theme_gpui::variants::toolbar_button's hover",
    ),
    (
        "basic.icons.",
        &["toolbar.button(HOVER).fill"],
        "gpui: toolbar.button(HOVER).fill, native_theme_gpui::variants::toolbar_button's hover",
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(PRESSED).fill"],
        "gpui: toolbar.button(PRESSED).fill, native_theme_gpui::variants::toolbar_button's pressed fill",
    ),
    (
        "basic.icons.",
        &["toolbar.button(PRESSED).fill"],
        "gpui: toolbar.button(PRESSED).fill, native_theme_gpui::variants::toolbar_button's pressed fill",
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(HOVER).stroke.color"],
        "gpui: toolbar.button(HOVER).stroke.color, native_theme_gpui::variants::toolbar_button's edge under the pointer",
    ),
    (
        "chrome.toolbar.",
        &["toolbar.button(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, toolbar.button(HOVER).stroke.color's, native_theme_gpui::variants::toolbar_button's edge (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "basic.icons.",
        &["toolbar.button(HOVER).stroke.color"],
        "gpui: toolbar.button(HOVER).stroke.color, native_theme_gpui::variants::toolbar_button's edge under the pointer",
    ),
    (
        "basic.icons.",
        &["toolbar.button(PRESSED).stroke.color"],
        "not reachable: a custom variant has one border colour for hover and press, toolbar.button(HOVER).stroke.color's, native_theme_gpui::variants::toolbar_button's edge (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)",
    ),
    (
        "basic.icons.",
        &["toolbar.button(HOVER|CHECKED).stroke.color"],
        "not reachable: a selected Button takes no hover or press style, so the checked tool button keeps toolbar.button(CHECKED).stroke.color under the pointer (gpui-component 1.1.0 button/button.rs:781, selected; gpui-component 1.1.0 button/button.rs:819, selected)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE).padding.top"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE).padding.right"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE).padding.bottom"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE).padding.left"],
        "gpui: button.body(NONE)'s padding side pads the icon, where stated, for the Size's own (demo::tool_button_box)",
    ),
    // --- button: the flat buttons' own states, native_theme_gpui::variants::ghost_button ----------
    (
        "chrome.status_bar.toggle",
        &["button.body(HOVER; variant=Flat).fill"],
        "gpui: the ghost variant's hover while the side panel is closed, ThemeColor secondary_hover, which native_theme_gpui::apply sets from button.body(HOVER; variant=Flat).fill where a rule states it for HOVER, else gpui-component's own (native-theme-gpui native-theme-gpui/mapping.rs, flat_button_states; demo::panel_toggle); while it is open the toggle is selected, and a selected Button takes no hover or press style (gpui-component 1.1.0 button/button.rs:781, selected)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(PRESSED; variant=Flat).fill"],
        "gpui: the ghost variant's active while the side panel is closed, ThemeColor secondary_active, which native_theme_gpui::apply sets from button.body(PRESSED; variant=Flat).fill where a rule states it for PRESSED, else gpui-component's own (native-theme-gpui native-theme-gpui/mapping.rs, flat_button_states; demo::panel_toggle); while it is open the toggle is selected, and a selected Button takes no hover or press style (gpui-component 1.1.0 button/button.rs:781, selected)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(HOVER; variant=Flat).color"],
        FLAT_HOVER_LABEL,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(PRESSED; variant=Flat).color"],
        PRESSED_KEEPS_TEXT,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(HOVER; variant=Flat).stroke.color"],
        "gpui: native_theme_gpui::variants::ghost_button's colour, the border under the pointer and pressed while the side panel is closed, button.body(HOVER; variant=Flat).stroke.color where a rule states it, laid out by native_theme_gpui::geometry::ghost_button_rest; while it is open the toggle is selected, and a selected Button takes no hover or press style (demo::panel_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        FLAT_PRESSED_EDGE_HOMES,
        FLAT_ONE_BORDER_COLOUR,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(PRESSED; variant=Flat).stroke.width"],
        FLAT_PRESSED_WIDTH,
    ),
    // The icon of the flat button, before its button's lines.
    (
        "chrome.status_bar.toggle.icon",
        &["button.label(NONE; variant=Flat).color"],
        "not drawn: no builder reads the flat button's label at rest; while the side panel is closed, where no rule states button.icon(NONE; variant=Flat).color, the toggle's icon is untinted and takes the Ghost Button's text colour, toolkit::variants::ghost_button's foreground, ThemeColor secondary_foreground, which the connector sets from the push button's button.label(NONE).color (demo::panel_toggle; gpui-component/button/button.rs:1309-1315, text_color; native-theme-gpui native-theme-gpui/mapping.rs, slice_colors)",
    ),
    (
        "chrome.status_bar.toggle.icon",
        &["button.label(CHECKED; variant=Flat).color"],
        "gpui: demo::ghost_checked_variant's foreground, the open toggle's text colour, button.label(CHECKED; variant=Flat).color where a rule states it for CHECKED, else gpui-component's own selected ghost's, ThemeColor secondary_foreground, which the toggle's icon takes while the side panel is open where no rule states button.icon(CHECKED; variant=Flat).color for CHECKED (demo::panel_toggle, demo::tool_icon_tinted; gpui-component/button/button.rs:1309-1315, text_color)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(NONE; variant=Flat).color"],
        FLAT_GHOST_REST_LABEL,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(CHECKED; variant=Flat).fill"],
        "gpui: demo::ghost_checked_variant's active, the selected toggle's fill while the side panel is open, button.body(CHECKED; variant=Flat).fill where a rule states it for CHECKED; else gpui-component's own selected ghost's, ThemeColor secondary_active (gpui-component 1.1.0 button/button.rs:1424, active; demo::panel_toggle); and that same selected ghost's where the checked variant cannot be built (no 0.8.0 theme, or a home it reads stated in a form gpui cannot take, which Widget Info names; demo::checked_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.label(CHECKED; variant=Flat).color"],
        "gpui: demo::ghost_checked_variant's foreground, the selected toggle's text colour while the side panel is open, button.label(CHECKED; variant=Flat).color where a rule states it for CHECKED; else gpui-component's own selected ghost's, ThemeColor secondary_foreground (demo::panel_toggle); and that same selected ghost's where the checked variant cannot be built (no 0.8.0 theme, or a home it reads stated in a form gpui cannot take, which Widget Info names; demo::checked_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE; variant=Flat).corners"],
        FLAT_TOOL_BOX_CORNERS,
    ),
    // --- button: a Default Button refined by native_theme_gpui::geometry::button ------------------
    (
        "",
        &["button.body(PRESSED).fill"],
        "gpui: ThemeColor button_active, laid over the fill source-over (colors.rs, over); the pressed fill",
    ),
    (
        "",
        &[
            "button.label(PRESSED).color",
            "toolbar.button_label(PRESSED).color",
        ],
        PRESSED_KEEPS_TEXT,
    ),
    (
        "",
        &["button.body(NONE).fill"],
        "gpui: ThemeColor button (colors.rs, assign_buttons): a Default Button's fill",
    ),
    (
        "",
        &["button.body(NONE).stroke.color"],
        "gpui: native_theme_gpui::geometry::button's border colour",
    ),
    (
        "",
        &["button.body(NONE).corners"],
        "gpui: native_theme_gpui::geometry::button's corner radius",
    ),
    (
        "",
        &["button.body(NONE).stroke.width"],
        "gpui: native_theme_gpui::geometry::button's border width",
    ),
    (
        "",
        &["button.body(NONE).padding.top"],
        "gpui: native_theme_gpui::geometry::button pads the stated side",
    ),
    (
        "",
        &["button.body(NONE).padding.right"],
        "gpui: native_theme_gpui::geometry::button pads the stated side",
    ),
    (
        "",
        &["button.body(NONE).padding.bottom"],
        "gpui: native_theme_gpui::geometry::button pads the stated side",
    ),
    (
        "",
        &["button.body(NONE).padding.left"],
        "gpui: native_theme_gpui::geometry::button pads the stated side",
    ),
    (
        "",
        &["button.body(NONE).shadows"],
        "not reachable: only a Custom variant takes a shadow (gpui-component/button/button.rs:1221-1226, shadow)",
    ),
    (
        "",
        &["button.body(DISABLED).fill"],
        "gpui: native_theme_gpui::geometry::button_disabled fills a disabled Button with it",
    ),
    (
        "",
        &["button.disabled_opacity"],
        "gpui: native_theme_gpui::geometry::button_disabled fades a disabled Button by it",
    ),
    (
        "",
        &["button.label(DISABLED).color"],
        "gpui: native_theme_gpui::geometry::button_disabled letters a disabled Button in it",
    ),
    (
        "",
        &["button.body(FOCUS_VISIBLE).stroke.color"],
        "not reachable: with gpui-component's band off, a focused Button's border is ThemeColor ring where it has a border width, and where it has none a 1 px line: inside it in its text colour at 60 %, but just outside it in ring on a link or a text Button and on its edge in ring on an upstream ghost Button; with the band on, its border is ring and the band is drawn round it (styled.rs, focus_style); either only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)",
    ),
    (
        "",
        &["button.label(NONE)"],
        "gpui: `native_theme_gpui::geometry::button_label` gives the label, the Button's child, `button.label(NONE)`'s family, size, weight and style (demo::labelled); a `.label()` would be upstream's `text_sm` at Medium (gpui-component/sizing.rs:337-343, button_text_size)",
    ),
    (
        "",
        &["button.label(NONE).color"],
        "gpui: ThemeColor button_foreground (colors.rs): the label's colour",
    ),
    (
        "",
        &["button.body(HOVER).fill"],
        "gpui: ThemeColor button_hover, laid over the fill source-over (colors.rs, over): the hover fill",
    ),
    (
        "",
        &["button.label(HOVER).color"],
        "gpui: native_theme_gpui::variants::bordered_button's hover_foreground, where the variant is built and a rule states the colour for the state (demo::bordered); where the theme states no hovered stroke the Button is the stock Default variant, which keeps its text colour under the pointer (gpui-component/button/button.rs:1309-1315, text_color)",
    ),
    (
        "",
        &["button.body(NONE).min_size[1]"],
        "gpui: native_theme_gpui::geometry::button's height, by the control-height rule",
    ),
    (
        "",
        &["button.body(NONE).min_size[0]"],
        "gpui: native_theme_gpui::geometry::button's min_w",
    ),
    (
        "",
        &["button.body(NONE; variant=Primary).fill"],
        "gpui: ThemeColor primary → button_primary (colors.rs): the Primary Button's fill",
    ),
    (
        "",
        &["button.label(NONE; variant=Primary).color"],
        "gpui: ThemeColor primary_foreground → button_primary_foreground (colors.rs)",
    ),
    // --- card: demo::card, a Fill GroupBox --------------------------------------
    (
        "",
        &["card.container(NONE).fill"],
        "gpui: card.container(NONE).fill, native_theme_gpui::geometry::group_box_content's bg",
    ),
    (
        "",
        &["card.container(NONE).stroke.color"],
        "gpui: card.container(NONE).stroke.color, native_theme_gpui::geometry::group_box_content's border colour",
    ),
    (
        "",
        &["card.container(NONE).corners"],
        "gpui: card.container(NONE).corners, native_theme_gpui::geometry::group_box_content's corner radius",
    ),
    (
        "",
        &["card.container(NONE).stroke.width"],
        "gpui: card.container(NONE).stroke.width, native_theme_gpui::geometry::group_box_content's border width",
    ),
    (
        "",
        &["card.container(NONE).padding.top"],
        "gpui: card.container(NONE)'s padding side, native_theme_gpui::geometry::group_box_content pads the stated side; container_margin the rest (demo::card)",
    ),
    (
        "",
        &["card.container(NONE).padding.right"],
        "gpui: card.container(NONE)'s padding side, native_theme_gpui::geometry::group_box_content pads the stated side; container_margin the rest (demo::card)",
    ),
    (
        "",
        &["card.container(NONE).padding.bottom"],
        "gpui: card.container(NONE)'s padding side, native_theme_gpui::geometry::group_box_content pads the stated side; container_margin the rest (demo::card)",
    ),
    (
        "",
        &["card.container(NONE).padding.left"],
        "gpui: card.container(NONE)'s padding side, native_theme_gpui::geometry::group_box_content pads the stated side; container_margin the rest (demo::card)",
    ),
    (
        "",
        &["card.container(NONE).shadows"],
        "gpui: not applied — the GroupBox draws no shadow (group_box.rs)",
    ),
    // --- checkbox: widgets::Checkbox and widgets::Radio -------------------------
    (
        "",
        &[
            "checkbox.indicator(NONE).fill",
            "radio.indicator(NONE).fill",
        ],
        "gpui: checkbox.indicator(NONE).fill (radio.indicator(NONE).fill), the unchecked indicator's fill (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "checkbox.indicator(CHECKED).stroke.color",
            "radio.indicator(CHECKED).stroke.color",
        ],
        "gpui: checkbox.indicator(CHECKED).stroke.color (radio.indicator(CHECKED)), the checked indicator's border (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.indicator(NONE).corners"],
        "gpui: checkbox.indicator(NONE).corners, the box's corner radius (CheckboxLook::of; a radio is round)",
    ),
    (
        "",
        &[
            "checkbox.indicator(NONE).stroke.width",
            "radio.indicator(NONE).stroke.width",
        ],
        "gpui: checkbox.indicator(NONE).stroke.width (radio.indicator(NONE)), the indicator's border width (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.indicator(NONE).padding.top"],
        "gpui: checkbox.indicator(NONE).padding, the stated side, insets the check mark in the box (CheckboxLook::of, CheckboxLook::mark_size)",
    ),
    (
        "",
        &["checkbox.indicator(NONE).padding.right"],
        "gpui: checkbox.indicator(NONE).padding, the stated side, insets the check mark in the box (CheckboxLook::of, CheckboxLook::mark_size)",
    ),
    (
        "",
        &["checkbox.indicator(NONE).padding.bottom"],
        "gpui: checkbox.indicator(NONE).padding, the stated side, insets the check mark in the box (CheckboxLook::of, CheckboxLook::mark_size)",
    ),
    (
        "",
        &["checkbox.indicator(NONE).padding.left"],
        "gpui: checkbox.indicator(NONE).padding, the stated side, insets the check mark in the box (CheckboxLook::of, CheckboxLook::mark_size)",
    ),
    (
        "",
        &["checkbox.checkmark(NONE).stroke_width"],
        "gpui: checkbox.checkmark(NONE).stroke_width, the check mark's stroke (CheckboxLook::of, stroked_check)",
    ),
    (
        "",
        &[
            "checkbox.indicator(CHECKED).fill",
            "radio.indicator(CHECKED).fill",
        ],
        "gpui: checkbox.indicator(CHECKED).fill (radio.indicator(CHECKED).fill), the checked indicator's fill (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.indicator(DISABLED|CHECKED).fill"],
        "gpui: checkbox.indicator(DISABLED).fill (DISABLED|CHECKED checked; radio.indicator), a disabled indicator's fill where a rule states it (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.disabled_opacity"],
        "gpui: checkbox.disabled_opacity (radio.disabled_opacity), fades the whole disabled control (CheckboxLook::of)",
    ),
    (
        "basic.checkboxes.disabled.mark",
        &["checkbox.label(DISABLED|CHECKED).color"],
        "not drawn: a disabled checked box's mark is checkbox.checkmark(DISABLED|CHECKED).color where a rule states it for DISABLED, else the checked mark faded by DISABLED_INDICATOR_ALPHA, never the label's colour (native-theme-gpui widgets/checkbox.rs, checked_disabled_mark)",
    ),
    (
        "basic.checkboxes.disabled",
        &["checkbox.label(DISABLED|CHECKED).color"],
        "gpui: the disabled checked box's label, checkbox.label(DISABLED|CHECKED).color where a rule states it for DISABLED by 0.8.0 spec §2's two queries; else gpui-component's own muted_foreground, colors.window.foreground_muted (CheckboxLook::of; native-theme-gpui widgets/checkbox.rs, disabled_label)",
    ),
    (
        "",
        &["checkbox.label(DISABLED).color"],
        "gpui: checkbox.label(DISABLED).color (radio.label(DISABLED)), a disabled control's label where a rule states it for DISABLED; else gpui-component's own muted_foreground, colors.window.foreground_muted (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.label(NONE)", "radio.label(NONE)"],
        "gpui: checkbox.label(NONE) (radio.label(NONE)), the label's family, size, weight and style (widgets::Checkbox, widgets::Radio)",
    ),
    (
        "",
        &["checkbox.label(NONE).color", "radio.label(NONE).color"],
        "gpui: checkbox.label(NONE).color (radio.label(NONE).color), the label's colour (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "checkbox.indicator(HOVER).fill",
            "radio.indicator(HOVER).fill",
        ],
        "gpui: checkbox.indicator(HOVER).fill (radio.indicator(HOVER).fill), over the unchecked fill under the pointer where a rule states it; else the fill at rest (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "checkbox.indicator(HOVER).stroke.color",
            "checkbox.indicator(HOVER|CHECKED).stroke.color",
            "radio.indicator(HOVER|CHECKED).stroke.color",
            "radio.indicator(HOVER).stroke.color",
        ],
        "gpui: checkbox.indicator(HOVER).stroke.color (HOVER|CHECKED checked; radio.indicator), the indicator's edge under the pointer where a rule states it; else the edge at rest (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "checkbox.checkmark(CHECKED).color",
            "radio.dot(CHECKED).fill",
        ],
        "gpui: checkbox.checkmark(CHECKED).color and radio.dot(CHECKED).fill, the check mark's and the radio dot's colour (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "checkbox.indicator(NONE).min_size[0]",
            "checkbox.indicator(NONE).max_size[0]",
            "checkbox.indicator(NONE).min_size[1]",
            "checkbox.indicator(NONE).max_size[1]",
        ],
        "gpui: checkbox.indicator(NONE).min_size[0], the box's side; a radio's circle is radio.indicator(NONE).min_size[0] (CheckboxLook::of)",
    ),
    (
        "",
        &["checkbox.label_gap", "radio.label_gap"],
        "gpui: checkbox.label_gap (radio.label_gap), the gap between indicator and label (CheckboxLook::of)",
    ),
    (
        "",
        &[
            "radio.dot(NONE).min_size[0]",
            "radio.dot(NONE).max_size[0]",
            "radio.dot(NONE).min_size[1]",
            "radio.dot(NONE).max_size[1]",
        ],
        "gpui: radio.dot(NONE).min_size[0], the selected radio's dot (CheckboxLook::radio)",
    ),
    (
        "",
        &[
            "radio.indicator(NONE).min_size[0]",
            "radio.indicator(NONE).max_size[0]",
            "radio.indicator(NONE).min_size[1]",
            "radio.indicator(NONE).max_size[1]",
        ],
        "gpui: radio.indicator(NONE).min_size[0], the radio's circle (CheckboxLook::radio)",
    ),
    (
        "",
        &[
            "checkbox.indicator(NONE).stroke.color",
            "radio.indicator(NONE).stroke.color",
        ],
        "gpui: checkbox.indicator(NONE).stroke.color (radio.indicator(NONE)), the unchecked indicator's border (CheckboxLook::of)",
    ),
    // --- combo_box: the drop-downs, widgets::DropDown ----------------------------
    (
        "",
        &["combo_box.arrow_area_width"],
        "gpui: widgets::DropDown's arrow column, as wide, at the field line's inner edge, the trailing padding between it and the label (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    (
        "",
        &["combo_box.chevron(NONE).size"],
        "gpui: widgets::DropDown's arrow, marks.arrow at this size where the mark and the chevron's stroke are stated, else gpui-component's ChevronDown at it (DropDownLook::of)",
    ),
    (
        "",
        &[
            "combo_box.field(NONE).fill",
            "combo_box.field(NONE).stroke.color",
            "combo_box.field(NONE).stroke.width",
            "combo_box.field(NONE).shadows",
        ],
        "gpui: widgets::DropDown's field frame at rest: fill, line and shadows (DropDownLook::of; native-theme-gpui widgets/frame.rs, PartFrame::answering)",
    ),
    (
        "",
        &[
            "combo_box.field(HOVER).fill",
            "combo_box.field(HOVER).stroke.color",
        ],
        "gpui: widgets::DropDown's field frame under the pointer (DropDownLook::of; native-theme-gpui widgets/frame.rs, PartFrame::answering)",
    ),
    (
        "",
        &[
            "combo_box.field(OPEN).fill",
            "combo_box.field(OPEN|HOVER).fill",
            "combo_box.field(OPEN).stroke.color",
            "combo_box.field(OPEN|HOVER).stroke.color",
        ],
        "gpui: widgets::DropDown's field frame while its list is open, at rest and under the pointer (DropDownLook::of; native-theme-gpui widgets/frame.rs, PartFrame::answering)",
    ),
    (
        "",
        &["combo_box.field(NONE).corners"],
        "gpui: widgets::DropDown's field radius at the trigger's state (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    (
        "",
        &[
            "combo_box.field(NONE).padding.top",
            "combo_box.field(NONE).padding.bottom",
            "combo_box.field(NONE).padding.left",
        ],
        "gpui: widgets::DropDown pads the label inside the field's line by the stated side (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    (
        "",
        &["combo_box.field(NONE).padding.right"],
        "gpui: widgets::DropDown pads the label inside the field's line by it, between the label and the arrow's column where combo_box.arrow_area_width is stated (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    (
        "",
        &["combo_box.label(NONE)"],
        "gpui: widgets::DropDown's label, its family, size, weight and style (DropDownLook::of)",
    ),
    (
        "",
        &["combo_box.label(NONE).color"],
        "gpui: widgets::DropDown's label colour at the trigger's state (DropDownLook::of)",
    ),
    (
        "",
        &["combo_box.field(NONE).min_size[1]"],
        "gpui: widgets::DropDown's field min height (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    (
        "",
        &["combo_box.field(NONE).min_size[0]"],
        "gpui: widgets::DropDown's min width (native-theme-gpui widgets/drop_down.rs, themed)",
    ),
    // --- defaults ----------------------------------------------------------------
    (
        "",
        &["colors.window.border"],
        "gpui: frames the swatch (inspector.rs)",
    ),
    (
        "basic.list.scrollbar",
        &["layout.corner_radius"],
        "gpui: the thumb's corner radius written onto gpui-base, thumb_radius (base_layer::scrollbar_geometry)",
    ),
    (
        "",
        &["layout.corner_radius"],
        "gpui: the swatch's corner radius (inspector.rs)",
    ),
    (
        "chrome.menu.",
        &["layout.border_width"],
        "not applied: the highlighted row's outline is the stroke a rule states for menu.item(HOVER), at that stroke's own width (MenuLook::of, MenuBar::popup)",
    ),
    (
        "basic.list.",
        &["layout.border_width"],
        "gpui: the width of an unselected row's outline under the pointer in list.highlight(HOVER).stroke.color (demo::ListRow)",
    ),
    (
        "basic.table",
        &["layout.border_width"],
        "gpui: none: an unselected row's outline under the pointer is list.highlight(HOVER)'s stroke at its own width (demo::files_table, TableLook)",
    ),
    (
        "",
        &["layout.border_width"],
        "gpui: the swatch's frame width (inspector.rs)",
    ),
    (
        "",
        &["focus_ring.stroke.color"],
        "gpui: the ring the theme-drawn Checkbox, Radio, Slider and Switch draw over the control, as stated, and the TabBar inside its focused tab (widgets/mod.rs, FocusRing::of, FocusRing::indicator), each in place of a part's own ring where the theme states one, PartStyle.focus of checkbox.indicator, radio.indicator, switch.track, slider.thumb or tab.tab (widgets/mod.rs, part_focus); and ThemeColor ring (colors.rs, ring_colour: opaque where the band is off): a focused Input's edge and ring, which focus_ring_style hands to focus_style (gpui-component/styled.rs:188-193, focus_ring_style; :263-323, focus_style). gpui-component's widgets draw that ring 3px wide with its alpha set to 0.5, whatever the colour's own (gpui-component/styled.rs:14, FOCUS_RING_OPACITY; :263-323, focus_style), and the Tab draws another, 2px inset at the full colour, on keyboard focus only (gpui-component/tab/tab.rs:970, ring; :1002-1011, focus_visible)",
    ),
    (
        "",
        &["focus_ring.offset"],
        "gpui: the theme-drawn Checkbox, Radio, Slider and Switch's ring, a band of its width outward from the control's edge moved out by the offset, drawn over the control, inside its edge too where the offset is negative (widgets/mod.rs, FocusRing::indicator, FocusRing::draw), a part's own ring's by its own offset (widgets/mod.rs, part_focus); the TabBar's ring, a band over the tab's fills, lies against the tab's edge inside it whatever the offset, which it reports not mapped (widgets/tab_bar.rs, TabLook::ring_unmapped); upstream's own widgets' ring lies against the border, no offset (styled.rs, focus_ring)",
    ),
    (
        "",
        &["focus_ring.trigger"],
        "gpui: when gpui-component's band is drawn (Theme::focus_ring off where true, native-theme-gpui/colors.rs, focus_band; on there for a focus that followed a key press in a window under Root, native-theme-gpui/lib.rs, FocusBand), and whether the theme-drawn Checkbox, Radio, Slider and Switch (widgets/mod.rs, focus_seen, ThemeSource::ring) and the TabBar's focused tab (widgets/mod.rs, focus_followed_key, ThemeSource::ring) ring a focus that did not follow a key; a part's own ring by its own trigger (widgets/mod.rs, part_focus). gpui-component's own Button, Toggle, Checkbox, Radio and Switch draw their focus look, band or line, only while the last input was the keyboard, so after a key press and until the next pointer move or press, whatever the band's flag (gpui-component/styled.rs, is_focus_visible)",
    ),
    (
        "",
        &["focus_ring.stroke.width"],
        "gpui: the theme-drawn Checkbox, Radio, Slider and Switch's ring and the TabBar's band ring, this wide, none where it is not positive (widgets/mod.rs, FocusRing::of, FocusRing::indicator), a part's own ring by its own width (widgets/mod.rs, part_focus); upstream's own widgets' ring is FOCUS_RING_WIDTH, 3px (gpui-component/styled.rs:13, FOCUS_RING_WIDTH), and a width > 0 turns it on where the theme does not say keyboard only (native-theme-gpui/colors.rs, focus_band)",
    ),
    (
        "basic.typography.body",
        &["typography.body"],
        "gpui: family, size, line box, weight and slant on the Label, each where stated (demo::type_line)",
    ),
    (
        "",
        &["typography.body"],
        "gpui: the window's font, Theme::font_family and font_size (config.rs; gpui-component/root.rs:990, font_size; :1001, font_family)",
    ),
    (
        "basic.typography",
        &["typography.body.color"],
        "gpui: the Label's text colour (demo::type_line)",
    ),
    (
        "",
        &["typography.body.color"],
        "gpui: the Label paints `foreground`, colors.window.foreground (gpui-component/label.rs:265, foreground)",
    ),
    (
        "basic.typography",
        &["typography.body.family"],
        "gpui: font_family on the Label (demo::type_line)",
    ),
    (
        "",
        &["typography.body.family"],
        "gpui: the window's font, Theme::font_family (config.rs), set by gpui-component's WindowState root plugin (gpui-component/root.rs:1001, font_family)",
    ),
    (
        "basic.icons.large",
        &["icons.sizes.large"],
        "gpui: icons.sizes.large, native_theme_gpui::geometry::icon_size_large sizes the icon (demo::sized_icon)",
    ),
    (
        "basic.icons",
        &["icons.sizes.small"],
        "gpui: icons.sizes.small, native_theme_gpui::geometry::icon_size_small sizes the icon (demo::sized_icon)",
    ),
    (
        "",
        &["icons.sizes.small"],
        "gpui: native_theme_gpui::geometry::icon_size_small sizes the icon",
    ),
    (
        "",
        &["icons.sizes.toolbar"],
        "gpui: native_theme_gpui::geometry::icon_size_toolbar, toolbar.button_icon(NONE).size",
    ),
    (
        "basic.spinner",
        &["icons.theme"],
        "gpui: widgets::Spinner draws that theme's own loading indicator (spinner.rs)",
    ),
    (
        "",
        &["icons.theme"],
        "gpui: the freedesktop theme the icon-theme Select names, by default the theme's (app.rs)",
    ),
    (
        "basic.buttons",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::button's line height (control-height rule)",
    ),
    (
        "basic.checkboxes",
        &["typography.line_height_multiplier"],
        "gpui: the label's line height (widgets::Checkbox)",
    ),
    (
        "basic.radios",
        &["typography.line_height_multiplier"],
        "gpui: the label's line height (widgets::Radio)",
    ),
    (
        "basic.switches",
        &["typography.line_height_multiplier"],
        "gpui: widgets::Switch's label, one line of its font's size by it",
    ),
    (
        "basic.switches",
        &["switch.label_gap"],
        "gpui: widgets::Switch's gap between the track and the label where stated, gpui-component's own gap_2 (widgets/switch.rs, LABEL_GAP) where not; the two at the row's ends where switch.label_gap_stretches is true (SwitchLook::of)",
    ),
    (
        "basic.text_inputs",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::input's line height (control-height rule)",
    ),
    (
        "basic.text_inputs",
        &["input.text(NONE).line_height"],
        "gpui: native_theme_gpui::geometry::input's line height where the theme states it, in logical pixels, else typography.line_height_multiplier's multiple of the size (toolkit/geometry.rs, line_height_of)",
    ),
    (
        "basic.number_input",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::input's line height (control-height rule)",
    ),
    (
        "basic.text_area",
        &["text_area.text(NONE).line_height"],
        "gpui: native_theme_gpui::geometry::text_area's line height where the theme states it, in logical pixels, else typography.line_height_multiplier's multiple of the size (toolkit/geometry.rs, line_height_of)",
    ),
    (
        "basic.drop_down",
        &["typography.line_height_multiplier"],
        "gpui: widgets::DropDown's label line, combo_box.label(NONE)'s size by it where no line height is stated (DropDownLook::of)",
    ),
    (
        "chrome.side_panel.settings.theme_label",
        &["typography.line_height_multiplier"],
        "gpui: the label's line box, the installed 0.8.0 theme's sidebar.item_label(NONE) line_height where stated, else its size by typography.line_height_multiplier (demo::text_in)",
    ),
    (
        "chrome.side_panel.settings.palette_label",
        &["typography.line_height_multiplier"],
        "gpui: the label's line box, the installed 0.8.0 theme's sidebar.item_label(NONE) line_height where stated, else its size by typography.line_height_multiplier (demo::text_in)",
    ),
    (
        "chrome.side_panel.settings.mode_label",
        &["typography.line_height_multiplier"],
        "gpui: the label's line box, the installed 0.8.0 theme's sidebar.item_label(NONE) line_height where stated, else its size by typography.line_height_multiplier (demo::text_in)",
    ),
    (
        "chrome.side_panel.settings.icon_theme_label",
        &["typography.line_height_multiplier"],
        "gpui: the label's line box, the installed 0.8.0 theme's sidebar.item_label(NONE) line_height where stated, else its size by typography.line_height_multiplier (demo::text_in)",
    ),
    (
        "chrome.side_panel.settings.theme",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::combobox's line height (control-height rule)",
    ),
    (
        "chrome.side_panel.settings",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::select's line height (control-height rule)",
    ),
    (
        "chrome.side_panel.inspector_tabs",
        &["typography.line_height_multiplier"],
        "gpui: widgets::TabBar's label, tab.label(NONE)'s size by it",
    ),
    (
        "chrome.page_tabs",
        &["typography.line_height_multiplier"],
        "gpui: widgets::TabBar's label, tab.label(NONE)'s size by it",
    ),
    (
        "basic.tabs",
        &["typography.line_height_multiplier"],
        "gpui: widgets::TabBar's label, tab.label(NONE)'s size by it",
    ),
    (
        "basic.segmented",
        &["typography.line_height_multiplier"],
        "gpui: a segment's line box, segmented_control.label(NONE)'s line_height where stated, else its size by typography.line_height_multiplier (widgets::SegmentedControl, ThemeSource::label_font)",
    ),
    (
        "basic.list",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::list_item's line height (control-height rule)",
    ),
    (
        "basic.table",
        &["typography.line_height_multiplier"],
        "gpui: typography.line_height_multiplier, each row's line box, its label's size by it where the label states no line height (demo::files_table, demo::text_in)",
    ),
    (
        "basic.typography.link",
        &["typography.line_height_multiplier"],
        "gpui: the Link's line height, link.label(NONE)'s size by it (demo::link)",
    ),
    (
        "basic.typography",
        &["typography.line_height_multiplier"],
        "gpui: the line box, the font's size by it (demo::type_line)",
    ),
    (
        "basic.expander",
        &["typography.line_height_multiplier"],
        "gpui: the title's line box, expander.header_label(NONE)'s size by it (demo::text_in), and the body Label's (demo::body_label)",
    ),
    (
        "basic.card",
        &["typography.line_height_multiplier"],
        "gpui: the Label's line height (demo::body_label)",
    ),
    (
        "chrome.menu.theme.preferences.shortcut",
        &["typography.line_height_multiplier"],
        "gpui: typography.line_height_multiplier, the row's line height as native_theme_gpui::geometry::menu_item sets it, which the plain Kbd text inherits (MenuLook::of; gpui-component/kbd.rs:234-236, appearance)",
    ),
    (
        "chrome.menu.",
        &["typography.line_height_multiplier"],
        "gpui: typography.line_height_multiplier, the row's line height as native_theme_gpui::geometry::menu_item sets it (MenuLook::of)",
    ),
    (
        "chrome.menu_bar.",
        &["typography.line_height_multiplier"],
        "gpui: typography.line_height_multiplier, the title's line height as native_theme_gpui::geometry::menu_item sets it (MenuLook::title)",
    ),
    (
        "chrome.status_bar",
        &["typography.line_height_multiplier"],
        "gpui: native_theme_gpui::geometry::status_bar's line height, status_bar.label's size by it, which the bar's text takes (demo::status_bar)",
    ),
    (
        "chrome.info",
        &["typography.line_height_multiplier"],
        "gpui: the line box of every Widget Info line (inspector.rs)",
    ),
    (
        "",
        &["typography.monospace"],
        "gpui: family, size, line box, weight and slant on the Label, each where stated (demo::type_line)",
    ),
    (
        "",
        &["typography.monospace.color"],
        "gpui: the Label's text colour (demo::type_line)",
    ),
    (
        "",
        &["colors.window.foreground_muted"],
        "gpui: the colour of the hint and the how lines (inspector.rs)",
    ),
    // --- expander: native-theme-gpui widgets::Expander -------------------------
    (
        "",
        &["expander.arrow(NONE).color"],
        "gpui: expander.arrow(NONE).color, the arrow's colour; upstream's muted_foreground where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.arrow_gap"],
        "gpui: expander.arrow_gap, the header's gap between arrow and title (widgets::Expander)",
    ),
    (
        "",
        &["expander.arrow(NONE).size"],
        "gpui: expander.arrow(NONE).size, the arrow's size; upstream's xsmall where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.arrow_side"],
        "gpui: expander.arrow_side, the arrow before or after the title (widgets::Expander)",
    ),
    (
        "",
        &["expander.container(NONE).stroke.color"],
        "gpui: expander.container(NONE).stroke.color, the frame and the line between items, where framed; upstream's border where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.container(NONE).corners"],
        "gpui: expander.container(NONE).corners, the frame's corner radius, where framed; upstream's radius_lg where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.container(NONE).stroke.width"],
        "gpui: expander.container(NONE).stroke.width, the frame's and the item line's width, where framed; upstream's border_1 where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.container(NONE).fill"],
        "gpui: expander.container(NONE).fill, the frame's fill, where framed; each item upstream's accordion where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.container(NONE).shadows"],
        "gpui: expander.container(NONE).shadows, every layer as the frame's PartFrame draws it, where framed; none where unstated, as upstream's Accordion casts none (widgets::Expander, PartFrame)",
    ),
    (
        "",
        &["expander.header(NONE).padding.top"],
        "gpui: expander.header(NONE)'s padding side, pads the header where stated; upstream's py_2 where not (widgets::Expander)",
    ),
    (
        "",
        &["expander.header(NONE).padding.right"],
        "gpui: expander.header(NONE)'s padding side, pads the header where stated; upstream's px_3 where not (widgets::Expander)",
    ),
    (
        "",
        &["expander.header(NONE).padding.bottom"],
        "gpui: expander.header(NONE)'s padding side, pads the header where stated; upstream's py_2 where not (widgets::Expander)",
    ),
    (
        "",
        &["expander.header(NONE).padding.left"],
        "gpui: expander.header(NONE)'s padding side, pads the header where stated; upstream's px_3 where not (widgets::Expander)",
    ),
    (
        "",
        &["expander.content_indent"],
        "gpui: expander.content_indent, the body's indent from the leading edge (widgets::Expander)",
    ),
    (
        "",
        &["expander.header_label(NONE)"],
        "gpui: expander.header_label(NONE), the title's family, size, weight and style (widgets::Expander, LabelFont)",
    ),
    (
        "",
        &["expander.header_label(NONE).color"],
        "gpui: expander.header_label(NONE).color, the header's text colour; upstream's foreground on an open title where unstated (widgets::Expander, ExpanderLook)",
    ),
    (
        "",
        &["expander.frame_enabled"],
        "gpui: expander.frame_enabled, frames the items and parts them unless false (widgets::Expander)",
    ),
    (
        "",
        &["expander.header(NONE).min_size[1]"],
        "gpui: expander.header(NONE).min_size[1], each header's least height, growing with its text (widgets::Expander)",
    ),
    (
        "",
        &["expander.header(HOVER).fill"],
        "gpui: expander.header(HOVER).fill, the header's fill under the pointer where a rule states it for HOVER (widgets::Expander, PartFrame::answering)",
    ),
    // --- input: the Basic page's fields ----------------------------------------
    (
        "basic.number_input",
        &["input.field(NONE).fill"],
        "gpui: the frame's fill (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "",
        &["input.field(NONE).fill", "text_area.field(NONE).fill"],
        "gpui: the field's fill (native_theme_gpui::widgets::TextField; without the widgets feature native_theme_gpui::geometry::input_fill)",
    ),
    (
        "basic.number_input",
        &["input.field(NONE).stroke.color"],
        "gpui: the frame's edge (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "",
        &["input.field(NONE).stroke.color"],
        "gpui: the frame's edge (native_theme_gpui::widgets::TextField)",
    ),
    (
        "",
        &["input.field(NONE).corners"],
        "gpui: native_theme_gpui::geometry::input's corner radius",
    ),
    (
        "",
        &["input.field(NONE).stroke.width"],
        "gpui: native_theme_gpui::geometry::input's border width",
    ),
    (
        "basic.number_input",
        &["input.field(NONE).padding.top"],
        "gpui: native_theme_gpui::geometry::input pads the value's Input left of the step buttons (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "basic.number_input",
        &["input.field(NONE).padding.right"],
        "gpui: native_theme_gpui::geometry::input pads the value's Input left of the step buttons (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "basic.number_input",
        &["input.field(NONE).padding.bottom"],
        "gpui: native_theme_gpui::geometry::input pads the value's Input left of the step buttons (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "basic.number_input",
        &["input.field(NONE).padding.left"],
        "gpui: native_theme_gpui::geometry::input pads the value's Input left of the step buttons (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "",
        &["input.field(NONE).padding.top"],
        "gpui: native_theme_gpui::geometry::input pads the stated side",
    ),
    (
        "",
        &["input.field(NONE).padding.right"],
        "gpui: native_theme_gpui::geometry::input pads the stated side",
    ),
    (
        "",
        &["input.field(NONE).padding.bottom"],
        "gpui: native_theme_gpui::geometry::input pads the stated side",
    ),
    (
        "",
        &["input.field(NONE).padding.left"],
        "gpui: native_theme_gpui::geometry::input pads the stated side",
    ),
    (
        "",
        &["input.field(NONE).shadows"],
        "gpui: not applied — the Input draws no shadow (input/input.rs)",
    ),
    (
        "",
        &["colors.caret"],
        "gpui: ThemeColor caret (colors.rs): the Input's caret",
    ),
    (
        "",
        &["caret.blink_on_ms"],
        "gpui: Theme::cursor_blink, which apply installs (lib.rs, caret_blink): each phase half of caret_blink_on and caret_blink_off together, as gpui-base blinks in equal phases (gpui-base/input/base/blink_cursor.rs, CursorBlink::blinking); upstream's 500ms where the theme states no blink",
    ),
    (
        "",
        &["caret.blink_off_ms"],
        "gpui: Theme::cursor_blink: steady where it is 0 (CursorBlink::steady), else its half of the phase; upstream's 500ms where the theme states no blink",
    ),
    (
        "",
        &["caret.blink_timeout_ms"],
        "gpui: Theme::cursor_blink's idle time-out (CursorBlink::with_idle_timeout): the caret stops blinking, shown, that long after the last focus, edit or movement; it never stops where unstated",
    ),
    (
        "",
        &["input.field(DISABLED).fill"],
        "gpui: native_theme_gpui::geometry::input_fill's fill for a disabled field",
    ),
    (
        "",
        &["input.disabled_opacity"],
        "gpui: native_theme_gpui::geometry::input_fill fades a disabled field by it",
    ),
    (
        "",
        &["input.text(DISABLED).color"],
        "gpui: native_theme_gpui::geometry::input_fill's text colour for a disabled field, which gpui-base draws at half its alpha (gpui-base/input/base/element.rs:4303, opacity)",
    ),
    (
        "",
        &["input.field(FOCUSED).stroke.color"],
        "not reachable: a focused Input edges itself in `ring` after the caller's style (gpui-component/input/input.rs:938-941, ring)",
    ),
    (
        "basic.text_area",
        &["text_area.text(NONE)"],
        "gpui: native_theme_gpui::geometry::text_area's family, size, weight and style",
    ),
    (
        "",
        &["input.text(NONE)", "text_area.text(NONE)"],
        "gpui: native_theme_gpui::geometry::input's family, size, weight and style",
    ),
    (
        "",
        &["input.text(NONE).color", "text_area.text(NONE).color"],
        "gpui: native_theme_gpui::geometry::input's text colour, over the `foreground` Input sets on itself before the caller's style (gpui-component/input/input.rs:969, text_color)",
    ),
    (
        "basic.number_input",
        &["input.field(HOVER).stroke.color"],
        "gpui: the frame's edge under the pointer (native_theme_gpui::widgets::TextField::number)",
    ),
    (
        "",
        &[
            "input.field(HOVER).stroke.color",
            "text_area.field(HOVER).stroke.color",
        ],
        "gpui: the frame's edge under the pointer (native_theme_gpui::widgets::TextField)",
    ),
    (
        "",
        &["input.field(NONE).min_size[1]"],
        "gpui: native_theme_gpui::geometry::input's height, by the control-height rule",
    ),
    (
        "",
        &["input.placeholder(NONE).color"],
        "not reachable: the placeholder is muted_foreground (gpui-component/input/input.rs:708, muted_foreground)",
    ),
    // --- layout -------------------------------------------------------------------
    (
        "chrome.menu_bar",
        &["layout.container_margin"],
        "gpui: the menu bar's side padding (demo::menu_bar)",
    ),
    (
        "chrome.side_panel.inspector_tabs",
        &["layout.container_margin"],
        "gpui: the tab bar's side inset where sidebar.container(NONE) states no padding side (none where that is unstated); where it states any, the side panel's padding insets it (demo::native_tab_bar)",
    ),
    (
        "chrome.side_panel.inspector",
        &["layout.container_margin"],
        "gpui: pads the inspector's content where sidebar.container(NONE) states no padding side (none where that is unstated); where it states any, the side panel's padding pads it (inspector.rs)",
    ),
    (
        "chrome.status_bar",
        &["layout.container_margin"],
        "gpui: not applied — an unstated side keeps StatusBar's px_2 py_1 (gpui-component/status_bar.rs:98-99, px_2), the padding's",
    ),
    (
        "basic.card",
        &["layout.container_margin"],
        "gpui: pads a side card.container(NONE).padding leaves unstated (demo::card)",
    ),
    (
        "",
        &["layout.container_margin"],
        "gpui: the margin (none where that is unstated) pads the theme settings where sidebar.container(NONE) states no padding side, and where it states any, a side of the side panel the padding leaves unstated (demo::side_panel)",
    ),
    (
        "chrome.info",
        &["layout.section_gap"],
        "gpui: the space before a Widget Info section (inspector.rs)",
    ),
    (
        "basic.page",
        &["layout.section_gap"],
        "gpui: the gap between the columns (pages/basic.rs)",
    ),
    (
        "",
        &["layout.section_gap"],
        "gpui: the gap between the column's groups (pages/basic.rs)",
    ),
    (
        "chrome.info",
        &["layout.widget_gap"],
        "gpui: the space between Widget Info rows (inspector.rs)",
    ),
    (
        "chrome.side_panel.inspector",
        &["layout.widget_gap"],
        "gpui: the gap between the inspector's rows (inspector.rs)",
    ),
    (
        "chrome.side_panel",
        &["layout.widget_gap"],
        "gpui: the gap between the settings' rows (demo::theme_settings)",
    ),
    (
        "chrome.status_bar",
        &["layout.widget_gap"],
        "gpui: the gap between the side-panel toggle and the environment text, one item of StatusBar's middle region (demo::status_bar)",
    ),
    (
        "chrome.status_bar",
        &["status_bar.item_gap"],
        "gpui: status_bar.item_gap, the gap between the side-panel toggle and the environment text, one item of StatusBar's middle region, where stated; layout.widget_gap where unstated, none where both are (demo::status_bar)",
    ),
    (
        "",
        &["layout.widget_gap"],
        "gpui: the gap between a group's heading and rows (pages/basic.rs)",
    ),
    (
        "chrome.content",
        &["layout.window_margin"],
        "gpui: each page pads itself by it (pages/basic.rs)",
    ),
    (
        "",
        &["layout.window_margin"],
        "gpui: the page's padding (pages/basic.rs)",
    ),
    // --- link: demo::link, upstream's Link -------------------------------------
    (
        "",
        &["link.label(PRESSED).color"],
        "not reachable: a pressed Link is `link` at 0.6 opacity (gpui-component/link.rs:92-93, active)",
    ),
    (
        "",
        &["link.container(NONE).fill"],
        "gpui: native_theme_gpui::geometry::link's fill, link.container(NONE).fill, where the Link paints none (gpui-component/link.rs:75-99, render)",
    ),
    (
        "",
        &["link.label(NONE)"],
        "gpui: native_theme_gpui::geometry::link's family, size, weight and style, link.label(NONE)'s",
    ),
    (
        "",
        &["link.label(NONE).color"],
        "gpui: ThemeColor link (colors.rs): the Link's text (gpui-component/link.rs:82, link)",
    ),
    (
        "",
        &["link.container(HOVER).fill"],
        "not reachable: the Link's hover style is upstream's, no fill (gpui-component/link.rs:87-91, hover)",
    ),
    (
        "",
        &["link.label(HOVER).color"],
        "not reachable: a hovered Link is `link` at 0.8 opacity (gpui-component/link.rs:87-88, hover)",
    ),
    (
        "",
        &["link.label(NONE).decoration"],
        "gpui: native_theme_gpui::geometry::link removes upstream's underline where link.label(NONE).decoration is none",
    ),
    // --- list: the Basic page's table, demo::files_table ------------------------
    (
        "basic.table",
        &["list.header(NONE).min_size[1]"],
        "gpui: list.header(NONE).min_size[1] through native_theme_gpui::geometry::list_header_height, the header row's height where stated, else a row's (demo::files_table)",
    ),
    (
        "basic.table.header",
        &["list.row(NONE).min_size[1]"],
        "gpui: list.row(NONE).min_size[1], the header row's height where list.header(NONE).min_size[1] is unstated and this is stated, else padding and line (demo::files_table)",
    ),
    (
        "basic.table",
        &["list.container(NONE).fill"],
        "gpui: list.container(NONE).fill through native_theme_gpui::geometry::list, the table's fill (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.container(NONE).stroke.color"],
        "gpui: list.container(NONE).stroke.color through native_theme_gpui::geometry::list, the table's frame (demo::files_table, TableLook)",
    ),
    (
        "basic.table.header",
        &["list.container(NONE).corners"],
        "gpui: the header's fill takes the frame's inner radius, list.container(NONE).corners less its stroke width, on its top corners (demo::files_table, list_inner_radius)",
    ),
    (
        "basic.table.header",
        &["list.container(NONE).stroke.width"],
        "gpui: list.container(NONE).stroke.width, the frame's line, which the header lies inside; taken off the frame's radius for the inner radius of the fill's top corners (demo::files_table, list_inner_radius)",
    ),
    (
        "basic.table.row_",
        &["list.container(NONE).corners"],
        "gpui: the last row's fill takes the frame's inner radius, list.container(NONE).corners less its stroke width, on its bottom corners (demo::files_table, list_inner_radius)",
    ),
    (
        "basic.table.row_",
        &["list.container(NONE).stroke.width"],
        "gpui: list.container(NONE).stroke.width, the frame's line, which the row lies inside; taken off the frame's radius for the inner radius of the last row's bottom corners (demo::files_table, list_inner_radius)",
    ),
    (
        "basic.table.row_",
        &[
            "list.item_focus(FOCUSED).fill",
            "list.item_focus(FOCUSED).stroke.color",
            "list.item_focus(FOCUSED).stroke.width",
            "list.item_focus(FOCUSED).margin.top",
            "list.item_focus(FOCUSED).margin.right",
            "list.item_focus(FOCUSED).margin.bottom",
            "list.item_focus(FOCUSED).margin.left",
            "list.item_focus(FOCUSED).corners",
        ],
        "not drawn: the Basic table is drawn row by row, takes no focus and has no current cell (demo::files_table); the Data page's table frames its current, unselected cell in list.item_focus(FOCUSED) while it has the focus, its fill and line in the cell's box inset by the margin, less the grid's line, with its corners (native_theme_gpui::widgets::TableParts::cell, current_ring)",
    ),
    (
        "basic.list.row_",
        &[
            "list.item_focus(FOCUSED).fill",
            "list.item_focus(FOCUSED).stroke.color",
            "list.item_focus(FOCUSED).stroke.width",
            "list.item_focus(FOCUSED).margin.top",
            "list.item_focus(FOCUSED).margin.right",
            "list.item_focus(FOCUSED).margin.bottom",
            "list.item_focus(FOCUSED).margin.left",
            "list.item_focus(FOCUSED).corners",
        ],
        "gpui: list.item_focus(FOCUSED), the current row's frame while the List has the focus, over the highlight: its fill and line in the row's rectangle inset by its margin, with its corners, at the row's state with FOCUSED, at rest, under the pointer and pressed (native_theme_gpui::widgets::ListRow::current, support::SampleListDelegate); none in a build without widgets, where the row is gpui-component's ListItem",
    ),
    (
        "basic.list.row_",
        &[
            "list.item_focus(FOCUSED|DISABLED).fill",
            "list.item_focus(FOCUSED|DISABLED).stroke.color",
            "list.item_focus(FOCUSED|DISABLED).stroke.width",
            "list.item_focus(FOCUSED|DISABLED).margin.top",
            "list.item_focus(FOCUSED|DISABLED).margin.right",
            "list.item_focus(FOCUSED|DISABLED).margin.bottom",
            "list.item_focus(FOCUSED|DISABLED).margin.left",
            "list.item_focus(FOCUSED|DISABLED).corners",
        ],
        "gpui: list.item_focus(FOCUSED|DISABLED), the frame a disabled current row takes while its view has the focus, as list.item_focus(FOCUSED) is drawn, at rest alone (kde-more.md K275 (5); native_theme_gpui::widgets::ListRow::current); not drawn here: the Basic list makes its disabled third row current neither by a key nor by a press (support::SampleListDelegate, CurrentItem::seen_skipping), and a build without widgets draws gpui-component's ListItem",
    ),
    (
        "basic.table",
        &["list.container(NONE).corners"],
        "gpui: list.container(NONE).corners through native_theme_gpui::geometry::list, the frame's corner radius (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.container(NONE).stroke.width"],
        "gpui: list.container(NONE).stroke.width through native_theme_gpui::geometry::list, the frame's width (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &[
            "list.row(NONE).padding.top",
            "list.row(NONE).padding.right",
            "list.row(NONE).padding.bottom",
            "list.row(NONE).padding.left",
        ],
        "gpui: list.row(NONE).padding, as native_theme_gpui::geometry::list_item pads a List row, pads each cell, gpui-component's own table cell padding where unstated (demo::files_table)",
    ),
    (
        "basic.table",
        &[
            "list.highlight(NONE).margin.top",
            "list.highlight(NONE).margin.right",
            "list.highlight(NONE).margin.bottom",
            "list.highlight(NONE).margin.left",
        ],
        "not drawn: the highlight's inset from the row's rectangle; a row's fill covers the whole row (demo::files_table), and the margin is no padding of the cells, which list.row(NONE).padding holds",
    ),
    (
        "basic.table",
        &["list.highlight(HOVER).fill"],
        "gpui: list.highlight(HOVER).fill, an unselected row's fill under the pointer; upstream's list_hover, which a hovered ListItem paints, where unstated (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.item_label(HOVER).color"],
        "gpui: list.item_label(HOVER).color where a rule states it for HOVER, an unselected row's text under the pointer; else the row keeps its text, as a hovered ListItem does (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.highlight(HOVER).stroke.color"],
        "gpui: list.highlight(HOVER)'s stroke where a rule states it for HOVER and its width is above 0, an unselected row's outline under the pointer, a box over the row, square but on the last row's bottom corners; none where not, as upstream draws none (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.item_label(NONE)"],
        "gpui: list.item_label(NONE), each row's family, size, weight and style (demo::files_table, demo::text_in)",
    ),
    (
        "basic.table",
        &["list.item_label(NONE).color"],
        "gpui: list.item_label(NONE).color, an unselected row's text (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.row(NONE).min_size[1]"],
        "gpui: list.row(NONE).min_size[1], each row's height where stated, else padding and line, as upstream's table row sets none (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.highlight(SELECTED).fill"],
        "gpui: list.highlight(SELECTED).fill, the selected row's fill, a table's in a view without the focus, SELECTED|UNFOCUSED_VIEW (demo::files_table, selection_pair)",
    ),
    (
        "basic.table",
        &["list.item_label(SELECTED).color"],
        "gpui: list.item_label(SELECTED).color, the selected row's text, a table's in a view without the focus, SELECTED|UNFOCUSED_VIEW (demo::files_table, selection_pair)",
    ),
    (
        "basic.table.",
        &["list.header(HOVER).fill"],
        "gpui: list.header(HOVER).fill where a rule states it, demo::files_table's header cells' .hover(..) bg: gpui-component's own table header has no hover style (gpui-component/table/state.rs:2905-2951, render_th; demo::SectionFills)",
    ),
    (
        "basic.table.",
        &["list.header(PRESSED).fill"],
        "gpui: list.header(PRESSED).fill where a rule states it, else the hovered fill, demo::files_table's header cells' .active(..) bg: gpui-component's own table header has no press style (gpui-component/table/state.rs:2905-2951, render_th; demo::SectionFills)",
    ),
    (
        "basic.table",
        &["list.header_separator(NONE).fill"],
        "gpui: list.header_separator(NONE).fill, the header's line on the first section's trailing edge and along its bottom, laid over the header's and a section's fill; list.grid_color where unstated (demo::files_table, TableLook)",
    ),
    (
        "basic.table.frame",
        &["list.rows_end_at_last_column"],
        "gpui: nothing to place here: demo::files_table's two columns each take half the width inside the frame, so no part of the view lies beside the last column, where the rows would end or run on; the Data page's table takes it, native_theme_gpui::widgets::TablePlace's box ending at the last column where it is true, its rows running across the room after it, as gpui-component lays them, where it is false or unstated, and at the last column right to left whatever it says (native-theme-gpui README, Limits)",
    ),
    (
        "basic.table.frame",
        &["list.grid_line_after_last_column"],
        "gpui: where it is true, the grid's line down the last column's right edge too, in the body rows, which is the frame's inner edge, as demo::files_table's two columns fill the width inside it; none there where it is false or unstated (demo::files_table, TableLook); on the Data page native_theme_gpui::widgets::TableParts draws the grid's line on each column's far edge, the last one's too, true and unstated alike, and where the grid is shown and it is false the table look is not mapped (TableLook::of)",
    ),
    (
        "basic.table.",
        &["colors.selection.unfocused_background"],
        "gpui: colors.selection.unfocused_background, demo::files_table's selected row's fill while the window is not active, where it differs from colors.selection.background (selection_pair, inactive_selection_differs)",
    ),
    (
        "basic.table.",
        &["colors.selection.unfocused_foreground"],
        "gpui: colors.selection.unfocused_foreground, demo::files_table's selected row's text while the window is not active and colors.selection.unfocused_background differs from colors.selection.background; list.item_label(SELECTED).color where unstated (selection_pair)",
    ),
    (
        "",
        &["list.grid_color"],
        "gpui: the column line, and the header's lines where list.header_separator(NONE).fill is unstated; none where list.grid_shown is false (demo::files_table)",
    ),
    (
        "",
        &["list.header(NONE).fill"],
        "gpui: the header row's fill (demo::files_table)",
    ),
    (
        "",
        &["list.header_label(NONE)"],
        "gpui: the header row's family, size, weight and style (demo::files_table)",
    ),
    (
        "",
        &["list.header_label(NONE).color"],
        "gpui: the header row's text (demo::files_table)",
    ),
    // --- list: the List, demo::list and demo::ListRow ---------------------------
    (
        "basic.list.",
        &["colors.selection.unfocused_background"],
        "not reachable: a ListItem paints its selected fill list_active after the caller's style, whatever the window's state (gpui-component/list/list_item.rs:270-277, list_active), and a text colour without its fill is no pair",
    ),
    (
        "basic.list.",
        &["colors.selection.unfocused_foreground"],
        "not reachable: a ListItem paints its selected fill list_active after the caller's style, whatever the window's state (gpui-component/list/list_item.rs:270-277, list_active), and a text colour without its fill is no pair",
    ),
    (
        "basic.list.",
        &["list.highlight(HOVER).stroke.color"],
        "gpui: list.highlight(HOVER).stroke, an unselected row's outline under the pointer, a box over the row in its suffix, on the corners of its fill (demo::ListRow)",
    ),
    (
        "basic.list.row_3",
        &["list.item_label(DISABLED).color"],
        "gpui: list.item_label(DISABLED).color, the disabled row's label, never selected, in a List that is not disabled, dimmed by colors.disabled_opacity where that is the resting colour (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.highlight(HOVER|DISABLED).fill"],
        "gpui: list.highlight(HOVER|DISABLED).fill, the disabled row's fill under the pointer, inset by the highlight's margin (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.highlight(HOVER|DISABLED).stroke.color"],
        "gpui: list.highlight(HOVER|DISABLED).stroke.color, the disabled row's outline under the pointer (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.item_label(HOVER|DISABLED).color"],
        "gpui: list.item_label(HOVER|DISABLED).color, the disabled row's label under the pointer (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_",
        &["list.container(NONE).corners"],
        "gpui: list.container(NONE).corners, the first row's fill takes the frame's inner radius, this less list.container(NONE).stroke.width, on its top corners and the last row's on its bottom corners (demo::ListRow)",
    ),
    (
        "basic.list.row_",
        &["list.container(NONE).stroke.width"],
        "gpui: list.container(NONE).stroke.width, native_theme_gpui::geometry::list's line, which the rows lie inside; taken off the frame's radius for the inner radius of the first and last rows' corners (demo::ListRow)",
    ),
    (
        "",
        &["list.container(NONE).fill"],
        "gpui: list.container(NONE).fill, native_theme_gpui::geometry::list's fill",
    ),
    (
        "",
        &["list.container(NONE).stroke.color"],
        "gpui: list.container(NONE).stroke.color, native_theme_gpui::geometry::list's border colour",
    ),
    (
        "",
        &["list.container(NONE).corners"],
        "gpui: list.container(NONE).corners, native_theme_gpui::geometry::list's corner radius",
    ),
    (
        "",
        &["list.container(NONE).stroke.width"],
        "gpui: list.container(NONE).stroke.width, native_theme_gpui::geometry::list's border width",
    ),
    (
        "",
        &[
            "list.row(NONE).padding.top",
            "list.row(NONE).padding.right",
            "list.row(NONE).padding.bottom",
            "list.row(NONE).padding.left",
        ],
        "gpui: list.row(NONE).padding, native_theme_gpui::geometry::list_item pads each row by the stated side",
    ),
    (
        "",
        &[
            "list.highlight(NONE).margin.top",
            "list.highlight(NONE).margin.right",
            "list.highlight(NONE).margin.bottom",
            "list.highlight(NONE).margin.left",
        ],
        "gpui: the highlight's inset from the row's rectangle, the ListItem's margin on the stated side, as its selected and hovered fill covers its whole box (list/list_item.rs, RenderOnce for ListItem); its padding there list.row(NONE).padding less the margin, so the content keeps its place (demo::RowBox)",
    ),
    (
        "",
        &["list.highlight(HOVER).fill"],
        "gpui: ThemeColor list_hover (colors.rs): a ListItem's hover fill",
    ),
    (
        "",
        &["list.item_label(HOVER).color"],
        "gpui: list.item_label(HOVER).color, the label's colour under the pointer (demo::ListRow)",
    ),
    (
        "",
        &["list.item_label(NONE)"],
        "gpui: list.item_label(NONE), native_theme_gpui::geometry::list_item's family, size, weight and style",
    ),
    (
        "",
        &["list.item_label(NONE).color"],
        "gpui: list.item_label(NONE).color, native_theme_gpui::geometry::list_item's text colour",
    ),
    (
        "",
        &["list.row(NONE).min_size[1]"],
        "gpui: list.row(NONE).min_size[1], native_theme_gpui::geometry::list_item's height where stated (control-height rule)",
    ),
    (
        "",
        &["list.highlight(SELECTED).fill"],
        "gpui: ThemeColor list_active (colors.rs): the selected ListItem's fill",
    ),
    (
        "",
        &["list.item_label(SELECTED).color"],
        "gpui: list.item_label(SELECTED).color, native_theme_gpui::geometry::list_item_selected's text colour on the selected row (demo::ListRow)",
    ),
    // --- menu: the showcase's MenuBar (demo::MenuTitle, MenuBar::popup) ---------
    (
        "chrome.menu.theme.preferences.shortcut",
        &["menu.item_label(NONE)"],
        "gpui: menu.item_label(NONE), the row's font as native_theme_gpui::geometry::menu_item sets it, which the plain Kbd text inherits (MenuLook::of; gpui-component/kbd.rs:234-236, appearance)",
    ),
    (
        "chrome.menu.theme.preferences.shortcut",
        &["menu.shortcut(NONE).color"],
        "gpui: menu.shortcut(NONE).color, the shortcut's text on a row at rest, on a box round the plain Kbd text, which takes no style of its own (gpui-component/kbd.rs:234-236, appearance); on the highlighted row menu.shortcut(HOVER).color and while it is pressed menu.shortcut(PRESSED).color where a rule states each; where unstated, the row's text of that state (MenuLook::of, MenuRowsLook::shortcut, MenuBar::popup)",
    ),
    (
        "chrome.menu_bar",
        &["menu_bar.bar(NONE).fill"],
        "gpui: menu_bar.bar(NONE).fill, the menu bar's fill (demo::menu_bar)",
    ),
    (
        "chrome.menu_bar",
        &[
            "menu_bar.bar(NONE).padding.top",
            "menu_bar.bar(NONE).padding.bottom",
        ],
        "gpui: menu_bar.bar(NONE)'s padding side, round the titles inside the bar, where stated (kde-breeze 0, kde-more.md K809); none where unstated (native-theme-gpui widgets/menu.rs, MenuBar)",
    ),
    (
        "chrome.menu_bar",
        &[
            "menu_bar.bar(NONE).padding.left",
            "menu_bar.bar(NONE).padding.right",
        ],
        "gpui: menu_bar.bar(NONE)'s padding side, round the titles inside the bar, where stated (kde-breeze 0, kde-more.md K809), and the row round the bar takes it in place of its borrowed inset; where unstated, none inside the bar and the row's inset is layout.container_margin, MENU_BAR_PADDING where that is unstated too (native-theme-gpui widgets/menu.rs, MenuBar; demo::menu_bar)",
    ),
    (
        "chrome.menu_bar",
        &["menu_bar.item_gap"],
        "gpui: menu_bar.item_gap, the gap between neighbouring titles, where stated (kde-breeze 0, kde-more.md K809); none where unstated (native-theme-gpui widgets/menu.rs, MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).padding.top"],
        "gpui: menu.item(NONE)'s padding side pads the title where menu_bar.item(NONE) states none, else MENU_TITLE_PADDING_Y (MenuLook::title, demo::MenuTitle)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).padding.right"],
        "gpui: menu.item(NONE)'s padding side pads the title where menu_bar.item(NONE) states none, else MENU_TITLE_PADDING_X (MenuLook::title, demo::MenuTitle)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).padding.bottom"],
        "gpui: menu.item(NONE)'s padding side pads the title where menu_bar.item(NONE) states none, else MENU_TITLE_PADDING_Y (MenuLook::title, demo::MenuTitle)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).padding.left"],
        "gpui: menu.item(NONE)'s padding side pads the title where menu_bar.item(NONE) states none, else MENU_TITLE_PADDING_X (MenuLook::title, demo::MenuTitle)",
    ),
    (
        "chrome.menu_bar.",
        &[
            "menu_bar.item(NONE).padding.left",
            "menu_bar.item(NONE).padding.right",
        ],
        "gpui: menu_bar.item(NONE)'s left and right padding pads the title, over menu.item(NONE)'s (MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &[
            "menu_bar.item(NONE).padding.top",
            "menu_bar.item(NONE).padding.bottom",
        ],
        "gpui: menu_bar.item(NONE)'s top and bottom padding pads the title, over menu.item(NONE)'s (MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(HOVER).fill"],
        "gpui: menu.item(HOVER).fill where a rule states it for the hover state (else gpui-component's own accent, demo::menu_hover_of), the title's fill under the pointer where no rule states menu_bar.item(HOVER).fill (MenuLook::of, demo::MenuTitle), with widgets where the theme states no look of a title in any state (MenuBar, title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item_label(HOVER).color"],
        "gpui: menu.item_label(HOVER).color where a rule states it for the hover state (else as demo::menu_hover_of gives it), the title's text under the pointer where no rule states menu_bar.item_label(HOVER).color (MenuLook::of, demo::MenuTitle), with widgets where the theme states no look of a title in any state (MenuBar, title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item(HOVER).fill"],
        "gpui: menu_bar.item(HOVER).fill where a rule states it, the title's fill under the pointer (MenuLook::of, MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item(OPEN).fill"],
        "gpui: menu_bar.item(OPEN).fill where a rule states it, the title's fill while its menu is open, under the pointer too; where none states it, gpui-component's own open title, a selected Ghost's secondary_active (gpui-component 0.10.0 menu/app_menu_bar.rs AppMenu::render, button/button.rs ButtonVariant::selected; MenuLook::of, MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(NONE).color"],
        "gpui: menu_bar.item_label(NONE).color where a rule states it, the title's text at rest (kde-breeze: the Header text, kde-more.md K809); where the theme states no look of a title in any state, menu.item_label(NONE).color; where it states one and not this, the colour the title inherits, and native_theme_gpui::widgets::menu_bar_title_unmapped names the home (MenuBar, title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(HOVER).color"],
        "gpui: menu_bar.item_label(HOVER).color where a rule states it, the title's text under the pointer (MenuLook::of, MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(OPEN).color"],
        "gpui: menu_bar.item_label(OPEN).color where a rule states it, the title's text while its menu is open, under the pointer too; where none states it, the title's text at rest, as a selected Ghost keeps its text (gpui-component 0.10.0 button/button.rs ButtonVariant::selected; MenuLook::of, MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).corners"],
        "gpui: menu.item(NONE).corners rounds the title's fill where stated (MenuLook::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.panel(NONE).corners"],
        "gpui: menu.panel(NONE).corners rounds the frame of the popup the title opens, where stated, else popover.panel.corners, else popover_style's radius; not the title's fill (MenuRowsLook::of, MenuBar::popup)",
    ),
    (
        "chrome.menu.",
        &["menu.item(NONE).corners"],
        "gpui: menu.item(NONE).corners rounds the highlighted row's fill and its outline where stated (MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.panel(NONE).corners"],
        "gpui: menu.panel(NONE).corners rounds the popup's frame where stated, else popover.panel.corners, else popover_style's radius; not the row's fill (MenuRowsLook::of, MenuBar::popup)",
    ),
    (
        "chrome.menu.",
        &["menu.item(HOVER).stroke.color"],
        "gpui: menu.item(HOVER).stroke.color where a rule states it, the highlighted row's outline, a box over the row and its padding, so nothing moves (MenuLook::of, MenuBar::popup)",
    ),
    (
        "chrome.menu.theme",
        &[
            "menu.panel(NONE).padding.left",
            "menu.panel(NONE).padding.right",
        ],
        "gpui: menu.panel(NONE)'s left and right padding insets the rows inside the popup's frame line, over popover.panel's (MenuLook::of, MenuBar::popup)",
    ),
    (
        "chrome.menu.theme",
        &[
            "menu.panel(NONE).padding.top",
            "menu.panel(NONE).padding.bottom",
        ],
        "gpui: menu.panel(NONE)'s top and bottom padding insets the rows inside the popup's frame line, over popover.panel's, and leaves no gap between them (MenuLook::of, MenuBar::popup)",
    ),
    (
        "chrome.menu.",
        &["menu.item(NONE).min_size[1]"],
        "gpui: menu.item(NONE).min_size[1], the row's least height where menu.item(NONE).max_size[1] is unstated, the content growing past it (native_theme_gpui::geometry::menu_item)",
    ),
    (
        "chrome.menu.",
        &["menu.icon_text_gap"],
        "not reachable: the Theme menu's items show no icon, and the popup spaces an item's label and its shortcut by MENU_SHORTCUT_GAP instead (MenuBar::popup)",
    ),
    (
        "chrome.menu.",
        &["menu.item(PRESSED).fill"],
        "gpui: menu.item(PRESSED).fill where a rule states it for the pressed state, the row's fill while the mouse button is held on it (MenuLook::of, MenuLook::pressed)",
    ),
    (
        "chrome.menu.",
        &["menu.item_label(PRESSED).color"],
        "gpui: menu.item_label(PRESSED).color where a rule states it for the pressed state, the row's text while the mouse button is held on it, its shortcut's too where no rule states menu.shortcut(PRESSED).color (MenuLook::of, MenuLook::pressed, MenuRowsLook::shortcut)",
    ),
    (
        "",
        &["menu.panel(NONE).fill"],
        "gpui: menu.panel(NONE).fill, the popup's fill (MenuLook::of, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(NONE).padding.top"],
        "gpui: menu.item(NONE)'s padding side pads the row where stated (native_theme_gpui::geometry::menu_item, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(NONE).padding.right"],
        "gpui: menu.item(NONE)'s padding side pads the row where stated (native_theme_gpui::geometry::menu_item), else MENU_ROW_PADDING_X (MenuLook::row, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(NONE).padding.bottom"],
        "gpui: menu.item(NONE)'s padding side pads the row where stated (native_theme_gpui::geometry::menu_item, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(NONE).padding.left"],
        "gpui: menu.item(NONE)'s padding side pads the row where stated (native_theme_gpui::geometry::menu_item), else MENU_ROW_PADDING_X (MenuLook::row, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item_label(NONE)"],
        "gpui: menu.item_label(NONE)'s family, size, weight and style as native_theme_gpui::geometry::menu_item sets them (demo::MenuTitle, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item_label(NONE).color"],
        "gpui: menu.item_label(NONE).color, the text colour from MenuLook::of (demo::MenuTitle, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(HOVER).fill"],
        "gpui: menu.item(HOVER).fill where a rule states it for the hover state, the highlighted row's fill, else gpui-component's own accent (MenuLook::of, demo::menu_hover_of, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item_label(HOVER).color"],
        "gpui: menu.item_label(HOVER).color where a rule states it for the hover state, the highlighted row's text, else over a stated hover fill menu.item_label(NONE).color, else gpui-component's own accent_foreground (MenuLook::of, demo::menu_hover_of, MenuBar::popup)",
    ),
    (
        "",
        &["menu.item(NONE).max_size[1]"],
        "gpui: menu.item(NONE).max_size[1], the row's height by native_theme_gpui::geometry::menu_item's control-height rule where stated: the height at a text scale of 1 or less, a minimum above (MenuBar::popup)",
    ),
    (
        "",
        &["menu.separator(NONE).fill"],
        "gpui: menu.separator(NONE).fill, the separator row's fill (MenuLook::of)",
    ),
    // --- popover: the Theme menu's popup ----------------------------------------
    (
        "",
        &["popover.panel.stroke.color"],
        "gpui: the popup's edge (MenuLook, MenuBar::popup)",
    ),
    (
        "",
        &["popover.panel.corners"],
        "gpui: the popup's corner radius (MenuLook)",
    ),
    (
        "",
        &["popover.panel.stroke.width"],
        "gpui: the popup's border width (MenuLook)",
    ),
    (
        "",
        &["popover.panel.padding.top"],
        "gpui: pads the popup's rows; upstream's p_1 where unstated (MenuLook, MenuBar::popup)",
    ),
    (
        "",
        &["popover.panel.padding.right"],
        "gpui: pads the popup's rows; upstream's p_1 where unstated (MenuLook, MenuBar::popup)",
    ),
    (
        "",
        &["popover.panel.padding.bottom"],
        "gpui: pads the popup's rows; upstream's p_1 where unstated (MenuLook, MenuBar::popup)",
    ),
    (
        "",
        &["popover.panel.padding.left"],
        "gpui: pads the popup's rows; upstream's p_1 where unstated (MenuLook, MenuBar::popup)",
    ),
    (
        "",
        &["popover.panel.shadows"],
        "gpui: the popup's shadow in colors.shadow, upstream's layers, or none (MenuLook)",
    ),
    // --- progress_bar: widgets::ProgressBar -------------------------------------
    (
        "",
        &["progress_bar.track(NONE).stroke.color"],
        "gpui: progress_bar.track(NONE).stroke.color, the track's edge (ProgressBarLook::of)",
    ),
    (
        "",
        &["progress_bar.track(NONE).corners"],
        "gpui: progress_bar.track(NONE).corners, the track's and the fill's corner radius (ProgressBarLook::of)",
    ),
    (
        "",
        &["progress_bar.track(NONE).stroke.width"],
        "gpui: progress_bar.track(NONE).stroke.width, the track's border width (ProgressBarLook::of)",
    ),
    (
        "",
        &["progress_bar.fill(NONE).fill"],
        "gpui: progress_bar.fill(NONE).fill, widgets::ProgressBar's fill (ProgressBarLook::of)",
    ),
    (
        "",
        &["progress_bar.track(NONE).min_size[0]"],
        "gpui: progress_bar.track(NONE).min_size[0], the bar's min_w (ProgressBarLook::of)",
    ),
    (
        "",
        &["progress_bar.track(NONE).fill"],
        "gpui: progress_bar.track(NONE).fill, the track's fill (ProgressBarLook::of)",
    ),
    (
        "",
        &[
            "progress_bar.track(NONE).min_size[1]",
            "progress_bar.track(NONE).max_size[1]",
        ],
        "gpui: progress_bar.track(NONE).min_size[1], the bar's height (ProgressBarLook::of)",
    ),
    // --- scrollbar: gpui-base's, through base_layer -----------------------------
    (
        "basic.list.scrollbar",
        &[
            "scrollbar.thumb(NONE).corners",
            "scrollbar.thumb(UNFOCUSED_VIEW).corners",
        ],
        "gpui: not applied — gpui-base's thumb is rounded by layout.corner_radius (native-theme-gpui native-theme-gpui/mapping.rs, scrollbar_geometry)",
    ),
    (
        "",
        &[
            "scrollbar.track(NONE; orientation=Vertical).min_size[0]",
            "scrollbar.track(NONE; orientation=Vertical).max_size[0]",
        ],
        "gpui: the track width written onto gpui-base (base_layer::scrollbar_geometry)",
    ),
    (
        "",
        &["scrollbar.min_thumb_length"],
        "gpui: the thumb's shortest length on gpui-base (base_layer::scrollbar_geometry)",
    ),
    (
        "",
        &["scrollbar.overlay_mode"],
        "gpui: Theme::scrollbar_mode, always shown where false (lib.rs, apply)",
    ),
    (
        "",
        &["scrollbar.thumb(PRESSED).fill"],
        "gpui: gpui-base's dragged thumb, the hover colour where unstated (base_layer)",
    ),
    (
        "",
        &[
            "scrollbar.thumb(NONE).fill",
            "scrollbar.thumb(UNFOCUSED_VIEW).fill",
        ],
        "gpui: gpui-base's thumb at rest is scrollbar.thumb(UNFOCUSED_VIEW).fill, the handle of a view without the focus, which is the plain thumb, scrollbar.thumb(NONE).fill, on a theme with no rule for that state, where the theme states it; where it does not, gpui-component's own scrollbar_thumb (native-theme-gpui native-theme-gpui/mapping.rs, thumb_at_rest; base_layer::scrollbar_styles)",
    ),
    (
        "",
        &["scrollbar.thumb(HOVER).fill"],
        "gpui: gpui-base's thumb under the pointer (base_layer::scrollbar_styles)",
    ),
    (
        "",
        &[
            "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]",
            "scrollbar.thumb(NONE; orientation=Vertical).max_size[0]",
        ],
        "gpui: gpui-base's thumb width in every state (base_layer::scrollbar_geometry)",
    ),
    (
        "",
        &["scrollbar.track(NONE).fill"],
        "gpui: gpui-base's track in every state (base_layer::scrollbar_styles)",
    ),
    // --- segmented_control: widgets::SegmentedControl ---------------------------
    (
        "",
        &["segmented_control.segment(SELECTED).fill"],
        "gpui: segmented_control.segment(SELECTED).fill, the selected segment's fill; none where unstated (widgets::SegmentedControl, PartFrame)",
    ),
    (
        "",
        &["segmented_control.label(SELECTED).color"],
        "gpui: segmented_control.label(SELECTED).color, the selected segment's text; upstream's tab_active_foreground where unstated (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.track(NONE).fill"],
        "gpui: segmented_control.track(NONE).fill, the control's fill; none where unstated, a track drawn only where stated (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "basic.segmented.divider_",
        &["segmented_control.separator(NONE).fill"],
        "gpui: segmented_control.separator(NONE).fill, the line left of each segment after the first; none where unstated, as upstream's segmented TabBar draws none (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "basic.segmented.divider_",
        &["segmented_control.track(NONE).stroke.color"],
        "gpui: not applied — the line between two segments is drawn in segmented_control.separator(NONE).fill, not in the frame's colour (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.track(NONE).stroke.color"],
        "gpui: segmented_control.track(NONE).stroke.color, the frame, none where unstated as upstream's; the lines between segments in segmented_control.separator(NONE).fill, none where unstated, as upstream's segmented TabBar draws none (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.track(NONE).corners"],
        "gpui: segmented_control.track(NONE).corners, the frame's corner radius; upstream's radius_lg where unstated (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.track(NONE).stroke.width"],
        "gpui: segmented_control.track(NONE).stroke.width, the frame's width; none where unstated, as upstream's (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &[
            "segmented_control.track(NONE).padding.top",
            "segmented_control.track(NONE).padding.bottom",
        ],
        "gpui: segmented_control.track(NONE)'s padding side, pads the segments inside the frame where stated; none where not, as upstream's (widgets::SegmentedControl, SegmentedLook::drawn_track_padding)",
    ),
    (
        "",
        &[
            "segmented_control.track(NONE).padding.right",
            "segmented_control.track(NONE).padding.left",
        ],
        "gpui: segmented_control.track(NONE)'s padding side, pads the segments inside the frame, SEGMENTED_TRACK_PADDING, upstream's, where unstated (widgets::SegmentedControl, SegmentedLook::drawn_track_padding)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).corners"],
        "gpui: segmented_control.segment at each segment's state and position, the corners of its fill and line; where unstated an end segment's outer corners concentric with the frame and the others square (widgets::SegmentedControl, SegmentedLook::segment_corners)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).padding.top"],
        "gpui: segmented_control.segment(NONE)'s padding side, pads each segment inside its line where stated; none where not, as upstream's (widgets::SegmentedControl)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).padding.right"],
        "gpui: segmented_control.segment(NONE)'s padding side, pads each segment inside its line, SEGMENT_PADDING, upstream's, where unstated (widgets::SegmentedControl)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).padding.bottom"],
        "gpui: segmented_control.segment(NONE)'s padding side, pads each segment inside its line where stated; none where not, as upstream's (widgets::SegmentedControl)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).padding.left"],
        "gpui: segmented_control.segment(NONE)'s padding side, pads each segment inside its line, SEGMENT_PADDING, upstream's, where unstated (widgets::SegmentedControl)",
    ),
    (
        "",
        &["segmented_control.label(NONE)"],
        "gpui: segmented_control.label(NONE), each label's family, size, weight and slant; upstream's text_sm where gpui can take none (widgets::SegmentedControl, ThemeSource::label_font)",
    ),
    (
        "",
        &["segmented_control.label(NONE).color"],
        "gpui: segmented_control.label(NONE).color, an unselected segment's text; upstream's tab_foreground where unstated (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.segment(HOVER).fill"],
        "gpui: segmented_control.segment(HOVER).fill, a segment's fill under the pointer, where a rule states it (widgets::SegmentedControl, PartFrame)",
    ),
    (
        "",
        &["segmented_control.segment(NONE).min_size[1]"],
        "gpui: segmented_control.segment(NONE).min_size[1], each segment's min_h; SEGMENT_HEIGHT, upstream's, where unstated (widgets::SegmentedControl, SegmentedLook)",
    ),
    (
        "",
        &["segmented_control.separator_width"],
        "gpui: segmented_control.separator_width, the line left of each segment after the first, where segmented_control.separator(NONE).fill states its colour (widgets::SegmentedControl)",
    ),
    (
        "chrome.page_tabs",
        &[
            "tab.bar(NONE).padding.top",
            "tab.bar(NONE).padding.right",
            "tab.bar(NONE).padding.bottom",
            "tab.bar(NONE).padding.left",
        ],
        "gpui: the page row's widgets::TabBar, over its pages, framed (demo::native_tab_bar, TabPages::Framed), lays tab.bar's padding side where stated, the tabs from it: under tab.layout QTabBar tab.bar(NONE)'s (kde-breeze's framed bar 1 at the left, its first tab 1 in from the widget's edge, kde-more.md K814), and none where tab.bar draws no line at its bottom; under tab.layout GtkNotebook tab.bar(NONE)'s, none at an end with a scroll button (gnome-black-box.md GN-77, GN-80); under no stated layout none (native-theme-gpui widgets/tab_bar/line.rs, BarLine)",
    ),
    (
        "chrome.page_tabs.rule",
        &["tab.bar(NONE).stroke.color", "tab.bar(NONE).stroke.width"],
        "gpui: the page row's line, the one its widgets::TabBar stands on (Part::TabBarLine), over its pages, framed (demo::native_tab_bar, TabPages::Framed): under tab.layout QTabBar the bottom side of tab.bar(NONE)'s stroke, in its colour, as thick as it states in logical px, on the row under the tabs from the bar's leading padding on, open under the selected tab (kde-more.md K249, K813, K814), no line where it states none at the bottom; under tab.layout GtkNotebook the bottom side of tab.bar(NONE)'s stroke, as thick as it states, across the whole bar (gnome-black-box.md GN-46); under no stated layout not applied: the bar draws no line and a widgets::Separator parts it from the page (native-theme-gpui widgets/tab_bar/line.rs, BarLine; demo::tab_bar_draws_its_line)",
    ),
    // --- separator ------------------------------------------------------------------
    (
        "chrome.page_tabs.rule",
        &["separator.color"],
        "gpui: under no stated tab.layout the page row's rule, a widgets::Separator laid under the tab strip, its line's colour (demo::native_tab_bar); under a stated one not applied — the line is the one the widgets::TabBar stands on (Part::TabBarLine), over its pages, framed (TabPages::Framed): under tab.layout QTabBar tab.bar(NONE)'s stroke at its bottom, on the row under the tabs, open under the selected tab (kde-more.md K249, K813, K814); under tab.layout GtkNotebook tab.bar's stroke at its bottom across the whole bar (gnome-black-box.md GN-46)",
    ),
    (
        "basic.table",
        &["separator.thickness"],
        "gpui: separator.thickness, the width of the header's bottom line and the column line where the theme states none of theirs, in list.grid_color, the header's in list.header_separator(NONE).fill where stated; no such line where list.grid_shown is false and the header states none of its own (demo::files_table, TableLineWidths)",
    ),
    (
        "chrome.page_tabs.rule",
        &["separator.thickness"],
        "gpui: under no stated tab.layout the page row's rule, a widgets::Separator laid under the tab strip, its line's thickness, one device pixel at least (demo::native_tab_bar); under a stated one not applied — the line is the one the widgets::TabBar stands on (Part::TabBarLine), over its pages, framed (TabPages::Framed): under tab.layout QTabBar tab.bar(NONE)'s stroke's width at its bottom, in logical px (kde-more.md K813, K814); under tab.layout GtkNotebook tab.bar's stroke's width at its bottom, in logical px (gnome-black-box.md GN-46)",
    ),
    (
        "chrome.menu.",
        &["separator.thickness"],
        "gpui: the separator row's height (MenuLook)",
    ),
    (
        "",
        &["separator.color"],
        "gpui: widgets::Separator's line (SeparatorLook)",
    ),
    (
        "",
        &["separator.thickness"],
        "gpui: widgets::Separator's thickness (SeparatorLook)",
    ),
    // --- sidebar ----------------------------------------------------------------
    (
        "",
        &["sidebar.container(NONE).fill"],
        "gpui: sidebar.container(NONE).fill, ThemeColor sidebar (native-theme-gpui/mapping.rs): the side panel's fill (demo::side_panel)",
    ),
    (
        "",
        &["sidebar.container(NONE).padding.top"],
        "gpui: sidebar.container(NONE)'s padding side pads the side panel where any side is stated, a side it leaves unstated by layout.container_margin (none where that is unstated); where no side is stated, layout.container_margin pads the settings, the inspector's tab row and its content (none where that is unstated) (demo::side_panel)",
    ),
    (
        "",
        &["sidebar.container(NONE).padding.right"],
        "gpui: sidebar.container(NONE)'s padding side pads the side panel where any side is stated, a side it leaves unstated by layout.container_margin (none where that is unstated); where no side is stated, layout.container_margin pads the settings, the inspector's tab row and its content (none where that is unstated) (demo::side_panel)",
    ),
    (
        "",
        &["sidebar.container(NONE).padding.bottom"],
        "gpui: sidebar.container(NONE)'s padding side pads the side panel where any side is stated, a side it leaves unstated by layout.container_margin (none where that is unstated); where no side is stated, layout.container_margin pads the settings, the inspector's tab row and its content (none where that is unstated) (demo::side_panel)",
    ),
    (
        "",
        &["sidebar.container(NONE).padding.left"],
        "gpui: sidebar.container(NONE)'s padding side pads the side panel where any side is stated, a side it leaves unstated by layout.container_margin (none where that is unstated); where no side is stated, layout.container_margin pads the settings, the inspector's tab row and its content (none where that is unstated) (demo::side_panel)",
    ),
    (
        "chrome.info",
        &["sidebar.item_label(NONE)"],
        "gpui: size and family of every Widget Info line (inspector.rs)",
    ),
    (
        "",
        &["sidebar.item_label(NONE)"],
        "gpui: the label's family, size, weight and style, at sidebar.item_label(NONE) of the installed 0.8.0 theme (demo::sidebar_label)",
    ),
    (
        "chrome.info",
        &["sidebar.item_label(NONE).color"],
        "gpui: the Widget Info text colour (inspector.rs)",
    ),
    (
        "",
        &["sidebar.item_label(NONE).color"],
        "gpui: ThemeColor sidebar_foreground (colors.rs): the side panel's text (demo::side_panel)",
    ),
    // --- slider: widgets::Slider --------------------------------------------------
    (
        "",
        &["slider.active_track(NONE).fill"],
        "gpui: slider.active_track(NONE).fill (DISABLED disabled), the rail's filled stretch (SliderLook::of)",
    ),
    (
        "",
        &["slider.thumb(NONE).fill"],
        "gpui: slider.thumb(NONE).fill (DISABLED disabled), the thumb's fill (SliderLook::of)",
    ),
    (
        "",
        &[
            "slider.thumb(NONE).min_size[0]",
            "slider.thumb(NONE).max_size[0]",
            "slider.thumb(NONE).min_size[1]",
            "slider.thumb(NONE).max_size[1]",
        ],
        "gpui: slider.thumb(NONE).min_size[0], the thumb's size (SliderLook::of)",
    ),
    (
        "",
        &["slider.thumb(HOVER).fill"],
        "gpui: slider.thumb(HOVER).fill, over the thumb under the pointer where a rule states it; else the thumb at rest (SliderLook::of)",
    ),
    (
        "",
        &["slider.track(NONE).fill"],
        "gpui: slider.track(NONE).fill (DISABLED disabled), the rail's fill (SliderLook::of)",
    ),
    (
        "",
        &[
            "slider.track(NONE; orientation=Horizontal).min_size[1]",
            "slider.track(NONE; orientation=Horizontal).max_size[1]",
        ],
        "gpui: slider.track(NONE).min_size[1], the rail's height (SliderLook::of)",
    ),
    (
        "basic.slider.control",
        &["slider.thumb(NONE).stroke.color"],
        "gpui: slider.thumb(NONE).stroke.color, the band inside the thumb at rest, in place of upstream's ring (ThumbOutline::of)",
    ),
    (
        "basic.slider.control",
        &["slider.thumb(NONE).stroke.width"],
        "gpui: slider.thumb(NONE).stroke.width, the width of the band inside the thumb; 0, or a stroke stated as none, draws none, upstream's ring included (ThumbOutline::of)",
    ),
    (
        "basic.slider.control",
        &[
            "slider.thumb(HOVER).stroke.color",
            "slider.thumb(PRESSED).stroke.color",
            "slider.thumb(HOVER|FOCUSED).stroke.color",
        ],
        "gpui: slider.thumb(HOVER).stroke.color, the band with the pointer on the thumb, over the focus colour, not while it is dragged (ThumbOutline::of)",
    ),
    (
        "basic.slider.control",
        &["slider.thumb(FOCUSED).stroke.color"],
        "gpui: slider.thumb(FOCUSED).stroke.color, the band on the end thumb while the slider has the focus (ThumbOutline::of)",
    ),
    // --- spinner: widgets::Spinner --------------------------------------------------
    (
        "",
        &["spinner.diameter"],
        "gpui: spinner.diameter, the indicator's size at Medium, and the anchor of the other sizes, gpui-component's own ratios to it (SpinnerLook::of_size)",
    ),
    (
        "",
        &["spinner.color"],
        "gpui: spinner.color, the arc, and a monochrome set's indicator tint (SpinnerLook::of_size, widgets::Spinner)",
    ),
    (
        "",
        &["spinner.min_diameter"],
        "gpui: spinner.min_diameter, the floor under the indicator's size, at every Size (SpinnerLook::of_size)",
    ),
    (
        "",
        &["spinner.stroke_width"],
        "gpui: spinner.stroke_width, the arc's stroke, for a set with no indicator (SpinnerLook::of_size)",
    ),
    (
        "",
        &["spinner.kind"],
        "gpui: spinner.kind, where it is Icon the set's busy icon turned in place of the arc (SpinnerLook::of_size, widgets::Spinner)",
    ),
    (
        "",
        &["spinner.room"],
        "gpui: spinner.room, the square the spinner stands in at Medium, what it draws centred in it (SpinnerLook::of_size, widgets::Spinner)",
    ),
    (
        "",
        &["spinner.period_ms"],
        "gpui: spinner.period_ms, one turn of the busy icon at an even speed; still under reduced motion (SpinnerLook::of_size, widgets::Spinner)",
    ),
    (
        "",
        &["spinner.fade"],
        "gpui: spinner.fade, the opacity over which widgets::Spinner fades out as it stops and in as it starts (Spinner::running); this sample always runs, so it shows no fade",
    ),
    // --- splitter: widgets::splitter_handle -----------------------------------------
    (
        "",
        &["splitter.handle(NONE).fill"],
        "gpui: the line at rest (widgets::splitter_handle), and gpui-base's resize handle colour (base_layer::resizable_theme)",
    ),
    (
        "",
        &["splitter.divider_width"],
        "gpui: the line's width (widgets::splitter_handle, widgets::splitter_reserve)",
    ),
    (
        "",
        &["splitter.handle(HOVER).fill"],
        "gpui: the line under the pointer (widgets::splitter_handle), and gpui-base's while dragged (base_layer::resizable_theme)",
    ),
    // --- status_bar: upstream's StatusBar, demo::status_bar -----------------------
    (
        "",
        &["status_bar.bar.fill"],
        "gpui: ThemeColor status_bar (colors.rs): the bar's fill (gpui-component/status_bar.rs:102, status_bar)",
    ),
    (
        "",
        &["status_bar.bar.stroke.color"],
        "gpui: ThemeColor status_bar_border (colors.rs), the top edge's colour (gpui-component/status_bar.rs:101, status_bar_border); native_theme_gpui::geometry::status_bar draws status_bar.bar's stroke on each side it states and none on the others",
    ),
    (
        "",
        &["status_bar.bar.stroke.width"],
        "gpui: the top edge's width (demo::status_bar)",
    ),
    (
        "",
        &["status_bar.bar.padding.top"],
        "gpui: native_theme_gpui::geometry::status_bar pads the stated side; upstream's py_1 the rest",
    ),
    (
        "",
        &["status_bar.bar.padding.right"],
        "gpui: native_theme_gpui::geometry::status_bar pads the stated side; upstream's px_2 the rest",
    ),
    (
        "",
        &["status_bar.bar.padding.bottom"],
        "gpui: native_theme_gpui::geometry::status_bar pads the stated side; upstream's py_1 the rest",
    ),
    (
        "",
        &["status_bar.bar.padding.left"],
        "gpui: native_theme_gpui::geometry::status_bar pads the stated side; upstream's px_2 the rest",
    ),
    (
        "",
        &["status_bar.label"],
        "gpui: native_theme_gpui::geometry::status_bar'sfamily, size, weight and style",
    ),
    (
        "",
        &["status_bar.label.color"],
        "gpui: native_theme_gpui::geometry::status_bar'stext colour",
    ),
    // --- switch: widgets::Switch ---------------------------------------------------
    (
        "",
        &["switch.label(NONE)"],
        "gpui: switch.label(NONE), the label's family, size, weight and slant, each where stated; else gpui-component's own, text_sm in the window's font (SwitchLabelFont::of)",
    ),
    (
        "",
        &["switch.label(NONE).color"],
        "gpui: switch.label(NONE).color, the off label's colour where stated; else gpui-component's own, the window's text, colors.window.foreground (SwitchLook::of)",
    ),
    (
        "",
        &["switch.label(CHECKED).color"],
        "gpui: switch.label(CHECKED).color, the on label's colour where stated; else gpui-component's own, the window's text, colors.window.foreground (SwitchLook::of)",
    ),
    (
        "",
        &["switch.label(DISABLED|CHECKED).color"],
        "gpui: switch.label(DISABLED|CHECKED).color, a disabled switch's label when on (SwitchLabelHome::DisabledChecked), where a rule for DISABLED states the colour, asked with DISABLED alone; else gpui-component's own muted_foreground, colors.window.foreground_muted (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(CHECKED).fill"],
        "gpui: switch.track(CHECKED).fill, the track's fill when on (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(DISABLED|CHECKED).fill"],
        "gpui: switch.track(DISABLED|CHECKED).fill, a disabled switch's track when on, where a rule states it for DISABLED; else gpui-component's own, the enabled track at half alpha (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(CHECKED).stroke.color"],
        "gpui: switch.track(CHECKED).stroke.color, the on track's outline, switch.track(NONE).stroke.width wide, where stated (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(DISABLED|CHECKED).stroke.color"],
        "gpui: switch.track(DISABLED|CHECKED).stroke.color, a disabled on track's outline, where stated (SwitchLook::of)",
    ),
    (
        "",
        &["switch.disabled_opacity"],
        "gpui: switch.disabled_opacity, fades the whole disabled switch (SwitchLook::of, SwitchLook::faded_over)",
    ),
    (
        "",
        &["switch.thumb(DISABLED|CHECKED).fill"],
        "gpui: switch.thumb(DISABLED).fill (DISABLED|CHECKED on), a disabled switch's thumb (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(HOVER|CHECKED).fill"],
        "gpui: switch.track(HOVER|CHECKED).fill, over the on track under the pointer where it differs from switch.track(CHECKED).fill; else the track at rest (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(HOVER).fill"],
        "gpui: switch.track(HOVER).fill, over the off track under the pointer where a rule states it; else the track at rest (SwitchLook::of)",
    ),
    (
        "",
        &["switch.thumb(CHECKED).fill"],
        "gpui: switch.thumb(CHECKED).fill, the on thumb's fill (SwitchLook::of)",
    ),
    (
        "",
        &[
            "switch.thumb(NONE).stroke.color",
            "switch.thumb(CHECKED).stroke.color",
        ],
        "gpui: switch.thumb(NONE).stroke.color (CHECKED on, DISABLED disabled), the thumb's outline, switch.thumb(NONE).stroke.width wide, where stated (SwitchLook::of)",
    ),
    (
        "",
        &["switch.thumb(NONE).stroke.width"],
        "gpui: switch.thumb(NONE).stroke.width, the thumb outline's width, inside the thumb (SwitchLook::of)",
    ),
    (
        "",
        &[
            "switch.thumb(CHECKED).min_size[0]",
            "switch.thumb(CHECKED).max_size[0]",
            "switch.thumb(CHECKED).min_size[1]",
            "switch.thumb(CHECKED).max_size[1]",
        ],
        "gpui: switch.thumb(CHECKED).min_size[0], the on thumb's size, centred on the track's axis; a thumb taller than its track flush with its ends (SwitchLook::of)",
    ),
    (
        "",
        &["switch.thumb(NONE).fill"],
        "gpui: switch.thumb(NONE).fill, the off thumb's fill (SwitchLook::of)",
    ),
    (
        "",
        &[
            "switch.thumb(NONE).min_size[0]",
            "switch.thumb(NONE).max_size[0]",
            "switch.thumb(NONE).min_size[1]",
            "switch.thumb(NONE).max_size[1]",
        ],
        "gpui: switch.thumb(NONE).min_size[0], the off thumb's size (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(NONE).stroke.width"],
        "gpui: switch.track(NONE).stroke.width, the track outline's width, inside the track (SwitchLook::of)",
    ),
    (
        "",
        &[
            "switch.track(NONE).min_size[1]",
            "switch.track(NONE).max_size[1]",
        ],
        "gpui: switch.track(NONE).min_size[1], the track's height (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(NONE).corners"],
        "gpui: switch.track(NONE).corners, the track's corner radius (SwitchLook::of)",
    ),
    (
        "",
        &[
            "switch.track(NONE).min_size[0]",
            "switch.track(NONE).max_size[0]",
        ],
        "gpui: switch.track(NONE).min_size[0], the track's width (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(NONE).fill"],
        "gpui: switch.track(NONE).fill, the track's fill when off (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(NONE).stroke.color"],
        "gpui: switch.track(NONE).stroke.color, the off track's outline, switch.track(NONE).stroke.width wide, where stated (SwitchLook::of)",
    ),
    // --- tab: widgets::TabBar ----------------------------------------------------
    // The selected tabs before their bars, whose ids are prefixes of theirs.
    (
        "basic.tabs.one",
        &["tab.active_outward_corner_radius"],
        "gpui: the selected tab's outward corners, painted after the tabs (TabLook::outward_radius)",
    ),
    (
        "chrome.page_tabs.basic",
        &["tab.active_outward_corner_radius"],
        "gpui: the selected tab's outward corners, painted after the tabs (TabLook::outward_radius)",
    ),
    (
        "chrome.side_panel.inspector_tabs.widget",
        &["tab.active_outward_corner_radius"],
        "gpui: the selected tab's outward corners, painted after the tabs (TabLook::outward_radius)",
    ),
    (
        "basic.tabs.bar",
        &["tab.active_outward_corner_radius"],
        "gpui: the tabs' inset at the row's ends (TabLook::outward_radius)",
    ),
    (
        "chrome.page_tabs",
        &["tab.active_outward_corner_radius"],
        "gpui: the tabs' inset at the row's ends (TabLook::outward_radius)",
    ),
    (
        "chrome.side_panel.inspector_tabs",
        &["tab.active_outward_corner_radius"],
        "gpui: the tabs' inset at the row's ends (TabLook::outward_radius)",
    ),
    (
        "basic.page",
        &["tab.active_outward_corner_radius"],
        "gpui: room for both flares in the column rule (basic_column_count)",
    ),
    (
        "",
        &["tab.tab(SELECTED).fill"],
        "gpui: the selected tab's fill (TabLook)",
    ),
    (
        "",
        &["tab.label(SELECTED).color"],
        "gpui: the selected tab's text (TabLook)",
    ),
    (
        "",
        &["tab.tab(NONE).fill"],
        "gpui: an unselected tab's fill (TabLook)",
    ),
    (
        "",
        &["tab.bar(NONE).fill"],
        "gpui: the tab bar's fill (widgets::TabBar)",
    ),
    (
        "",
        &["tab.tab(SELECTED).stroke.color"],
        "gpui: the selected tab's outline (TabLook)",
    ),
    (
        "",
        &["tab.tab(SELECTED).corners"],
        "gpui: the selected tab's top corners (TabLook)",
    ),
    (
        "",
        &["tab.tab(SELECTED).stroke.width"],
        "gpui: every tab's border width, shown on the selected one (widgets::TabBar)",
    ),
    (
        "",
        &["tab.tab(NONE).padding.top"],
        "gpui: pads each tab by the stated side (TabLook)",
    ),
    (
        "",
        &["tab.tab(NONE).padding.right"],
        "gpui: pads each tab, gpui-component's 0.75 rem at the theme's font size where unstated (TabLook)",
    ),
    (
        "",
        &["tab.tab(NONE).padding.bottom"],
        "gpui: pads each tab by the stated side (TabLook)",
    ),
    (
        "",
        &["tab.tab(NONE).padding.left"],
        "gpui: pads each tab, gpui-component's 0.75 rem at the theme's font size where unstated (TabLook)",
    ),
    (
        "",
        &["tab.label(NONE)"],
        "gpui: each label's family, size, weight and style (widgets::TabBar)",
    ),
    (
        "",
        &["tab.label(NONE).color"],
        "gpui: an unselected tab's text (TabLook)",
    ),
    (
        "",
        &["tab.tab(HOVER).fill"],
        "gpui: an unselected tab's fill under the pointer, over the bar (TabLook)",
    ),
    (
        "",
        &["tab.label(HOVER).color"],
        "gpui: an unselected tab's text under the pointer where a rule states it for HOVER; else the selected tab's, gpui-component's own (TabLook)",
    ),
    (
        "",
        &["tab.item_gap"],
        "gpui: the gap between tabs (TabLook)",
    ),
    (
        "",
        &["tab.indicator(SELECTED).fill"],
        "gpui: the selected tab's line (TabLook, TabIndicator)",
    ),
    (
        "",
        &["tab.indicator_side"],
        "gpui: the edge the selected tab's line lies along (TabIndicator)",
    ),
    (
        "",
        &[
            "tab.indicator(SELECTED).min_size[1]",
            "tab.indicator(SELECTED).max_size[1]",
        ],
        "gpui: the selected tab's line's thickness (TabIndicator)",
    ),
    (
        "",
        &["tab.tab(NONE).min_size[1]"],
        "gpui: each tab's min_h (TabLook)",
    ),
    (
        "",
        &["tab.tab(NONE).min_size[0]"],
        "gpui: each tab's min_w (TabLook)",
    ),
    // --- text_area: demo::rows_textarea ------------------------------------------
    (
        "",
        &["text_area.field(NONE).stroke.color"],
        "gpui: the frame's edge (native_theme_gpui::widgets::TextField::area)",
    ),
    (
        "",
        &["text_area.field(NONE).corners"],
        "gpui: native_theme_gpui::geometry::text_area's corner radius",
    ),
    (
        "",
        &["text_area.field(NONE).stroke.width"],
        "gpui: native_theme_gpui::geometry::text_area's border width",
    ),
    (
        "",
        &["text_area.field(NONE).padding.top"],
        "gpui: native_theme_gpui::geometry::text_area pads past the editor's own padding",
    ),
    (
        "",
        &["text_area.field(NONE).padding.right"],
        "gpui: native_theme_gpui::geometry::text_area pads past the editor's own padding",
    ),
    (
        "",
        &["text_area.field(NONE).padding.bottom"],
        "gpui: native_theme_gpui::geometry::text_area pads past the editor's own padding",
    ),
    (
        "",
        &["text_area.field(NONE).padding.left"],
        "gpui: native_theme_gpui::geometry::text_area pads past the editor's own padding",
    ),
    (
        "",
        &["text_area.field(NONE).shadows"],
        "gpui: not applied — the Textarea draws no shadow (input/input.rs)",
    ),
    // --- text_scale ------------------------------------------------------------------
    (
        "",
        &["typography.caption"],
        "gpui: family, size, line box, weight, slant and colour on the Label, each where stated, typography.caption laid over typography.body, each property it leaves unstated the body's (Typography::over_body; demo::type_line)",
    ),
    (
        "",
        &["typography.title1"],
        "gpui: family, size, line box, weight, slant and colour on the Label, each where stated, typography.title1 laid over typography.body, each property it leaves unstated the body's (Typography::over_body; demo::type_line)",
    ),
    (
        "basic.typography.section_heading",
        &["typography.headline"],
        "gpui: family, size, line box, weight, slant and colour on the Label, each where stated, typography.headline laid over typography.body, each property it leaves unstated the body's (Typography::over_body; demo::type_line)",
    ),
    (
        "",
        &["typography.headline"],
        "gpui: size, line box and weight on the heading Label, each where stated, typography.headline laid over typography.body (Typography::over_body); its family and colour are the Label's own, not read (demo::heading)",
    ),
    // --- theme_variant ---------------------------------------------------------------
    (
        "basic.spinner",
        &["icons.set"],
        "gpui: widgets::Spinner draws that set's own loading indicator (spinner.rs)",
    ),
    (
        "",
        &["icons.set"],
        "gpui: the set the icon-theme Select names, by default the theme's (app.rs)",
    ),
    // --- toolbar -----------------------------------------------------------------------
    (
        "chrome.toolbar.",
        &["toolbar.button_label(NONE)"],
        "gpui: toolbar.button_label(NONE), set on the row (native_theme_gpui::geometry::toolbar); the button draws an icon only",
    ),
    (
        "",
        &["menu_bar.bar(NONE).fill", "toolbar.bar(NONE).fill"],
        "gpui: toolbar.bar(NONE).fill, native_theme_gpui::geometry::toolbar's fill",
    ),
    (
        "",
        &["toolbar.bar(NONE).min_size[1]"],
        "gpui: toolbar.bar(NONE).min_size[1], native_theme_gpui::geometry::toolbar's min_h where stated",
    ),
    (
        "",
        &["toolbar.bar(NONE).stroke.color"],
        "gpui: toolbar.bar(NONE).stroke.color, native_theme_gpui::geometry::toolbar's edge colour, on each side the stroke states",
    ),
    (
        "",
        &["toolbar.bar(NONE).stroke.width"],
        "gpui: toolbar.bar(NONE).stroke.width, native_theme_gpui::geometry::toolbar's edges, on each side the stroke states, inside the bar",
    ),
    (
        "",
        &["toolbar.bar(NONE).padding.top"],
        "gpui: toolbar.bar(NONE)'s padding side, native_theme_gpui::geometry::toolbar pads the stated side; layout.container_margin the rest (demo::toolbar)",
    ),
    (
        "",
        &["toolbar.bar(NONE).padding.right"],
        "gpui: toolbar.bar(NONE)'s padding side, native_theme_gpui::geometry::toolbar pads the stated side; layout.container_margin the rest (demo::toolbar)",
    ),
    (
        "",
        &["toolbar.bar(NONE).padding.bottom"],
        "gpui: toolbar.bar(NONE)'s padding side, native_theme_gpui::geometry::toolbar pads the stated side; layout.container_margin the rest (demo::toolbar)",
    ),
    (
        "",
        &["toolbar.bar(NONE).padding.left"],
        "gpui: toolbar.bar(NONE)'s padding side, native_theme_gpui::geometry::toolbar pads the stated side; layout.container_margin the rest (demo::toolbar)",
    ),
    (
        "",
        &["toolbar.button_icon(NONE).size"],
        "gpui: toolbar.button_icon(NONE).size, native_theme_gpui::geometry::icon_size_toolbar sizes the icon",
    ),
    (
        "",
        &["toolbar.item_gap"],
        "gpui: toolbar.item_gap, native_theme_gpui::geometry::toolbar's gap where stated, else layout.widget_gap (demo::toolbar)",
    ),
    // --- tooltip: demo::built_tooltip_button --------------------------------------
    (
        "",
        &["tooltip.panel.fill"],
        "gpui: native_theme_gpui::geometry::tooltip's fill",
    ),
    (
        "",
        &["tooltip.panel.stroke.color"],
        "gpui: native_theme_gpui::geometry::tooltip's border colour",
    ),
    (
        "",
        &["tooltip.panel.corners"],
        "gpui: native_theme_gpui::geometry::tooltip's corner radius",
    ),
    (
        "",
        &["tooltip.panel.stroke.width"],
        "gpui: native_theme_gpui::geometry::tooltip's border width",
    ),
    (
        "",
        &["tooltip.panel.padding.top"],
        "gpui: native_theme_gpui::geometry::tooltip pads the stated side",
    ),
    (
        "",
        &["tooltip.panel.padding.right"],
        "gpui: native_theme_gpui::geometry::tooltip pads the stated side",
    ),
    (
        "",
        &["tooltip.panel.padding.bottom"],
        "gpui: native_theme_gpui::geometry::tooltip pads the stated side",
    ),
    (
        "",
        &["tooltip.panel.padding.left"],
        "gpui: native_theme_gpui::geometry::tooltip pads the stated side",
    ),
    (
        "",
        &["tooltip.panel.shadows"],
        "gpui: native_theme_gpui::geometry::tooltip's shadow: shadow_md's layers in colors.shadow, or none",
    ),
    (
        "",
        &["tooltip.text"],
        "gpui: native_theme_gpui::geometry::tooltip's family, size, weight and style",
    ),
    (
        "",
        &["tooltip.text.color"],
        "gpui: native_theme_gpui::geometry::tooltip's text colour",
    ),
    (
        "",
        &["tooltip.panel.max_size[0]"],
        "gpui: native_theme_gpui::geometry::tooltip_content, less the bubble's padding and border",
    ),
    (
        "",
        &["timings.tooltip_show_ms"],
        "gpui: tooltip_show_delay on the element of gpui's own tooltip where stated, else gpui's 500ms (demo::built_tooltip_button); with widgets, native_theme_gpui::widgets::hosted_tooltip on the Overlays page's tooltip.panel frame (frames::Tipped)",
    ),
    // --- window ---------------------------------------------------------------------------
    (
        "",
        &["window.frame(normal).fill"],
        "gpui: ThemeColor background (colors.rs): the window's fill (Showcase::render)",
    ),
];

// --- the tool buttons' lines, one text for the toolbar's and the Basic page's ---------------

/// A tool button's fill at rest.
const TOOL_REST_FILL: &str = "gpui: native_theme_gpui::geometry::toolbar_button_rest's bg at rest, where stated, over the outline's transparent one; upstream replays it over the selected and disabled styles and lays its hover and press styles over it (native-theme-gpui mapping/builders.rs, toolbar_capsule; gpui-component 1.1.0 button/button.rs:900-916, styles)";

/// A tool button's corners.
const TOOL_REST_CORNERS: &str = "gpui: native_theme_gpui::geometry::toolbar_button_rest's corner radius, where stated, which upstream replays over every state (native-theme-gpui mapping/builders.rs, toolbar_capsule; gpui-component 1.1.0 button/button.rs:900-916, styles)";

/// A tool button's icon colour at rest.
const TOOL_ICON_REST: &str = "gpui: the SVG Icon's colour, native_theme_gpui::geometry::toolbar_button_icon_color at rest, where stated; else the Button's text colour, which under the pointer is the hovered label where the variant has one (demo::tool_icon_tinted; gpui-component 0.10.0 src/icon.rs, into_svg)";

/// A tool button's icon colours under the pointer and pressed.
const TOOL_ICON_STATES: &[&str] = &[
    "toolbar.button_icon(HOVER).color",
    "toolbar.button_icon(PRESSED).color",
];

/// Why [`TOOL_ICON_STATES`] are not drawn.
const TOOL_ICON_STATE_TINT: &str = "not reachable: an Icon takes one colour, so the tint at rest stays under the pointer and pressed (gpui-component 0.10.0 src/icon.rs, Styled for Icon; native-theme-gpui README, Limits)";

/// A tool button's own outline at rest.
const TOOL_REST_EDGE_HOMES: &[&str] = &[
    "toolbar.button(NONE).stroke.color",
    "toolbar.button(NONE).stroke.width",
];

/// Why [`TOOL_REST_EDGE_HOMES`] are not drawn.
const TOOL_REST_EDGE: &str = "not drawn: native_theme_gpui::geometry::toolbar_button_rest's border at rest is transparent, button.body(NONE).stroke.width wide, where a rule states toolbar.button(HOVER).stroke.color, and none elsewhere; no builder reads the toolbar button's own outline at rest (native-theme-gpui mapping/builders.rs, toolbar_button_rest)";

/// A tool button's outline widths under the pointer and pressed.
const TOOL_STATE_WIDTHS: &[&str] = &[
    "toolbar.button(HOVER).stroke.width",
    "toolbar.button(PRESSED).stroke.width",
];

/// Why [`TOOL_STATE_WIDTHS`] are not drawn.
const TOOL_STATE_WIDTH: &str = "not drawn: a tool button's border is native_theme_gpui::geometry::toolbar_button_rest's in every state, button.body(NONE).stroke.width wide, which native_theme_gpui::variants::toolbar_button colours under the pointer and pressed (native-theme-gpui mapping/builders.rs, toolbar_button_rest); Edit while on is a selected Button, which takes no hover or press style (gpui-component 1.1.0 button/button.rs:781, selected)";

/// Why a checked button's icon colours under the pointer and pressed, Edit's and the
/// side-panel toggle's, are not drawn.
const CHECKED_ICON_STATE_TINT: &str = "not reachable: an Icon takes one colour, the tint of the state its Button is built in, and a selected Button takes no hover or press style (gpui-component 0.10.0 src/icon.rs, Styled for Icon; gpui-component 1.1.0 button/button.rs:781, selected; native-theme-gpui README, Limits)";

/// The flat button's own label colours, which Widget Info's Copy does not letter its label in.
const COPY_LABEL_HOMES: &[&str] = &[
    "button.label(NONE; variant=Flat).color",
    "button.label(HOVER; variant=Flat).color",
    "button.label(PRESSED; variant=Flat).color",
];

/// Why [`COPY_LABEL_HOMES`] are not drawn.
const COPY_PANEL_LABEL: &str = "not drawn: the Copy button's label is the panel's text, lettered in sidebar.item_label(NONE).color, else upstream's sidebar_foreground, in every state, over the ghost variant's foreground (inspector.rs, listed_info; PanelLook::text)";

/// A flat button's fill under the pointer, the Pages menu button's.
const FLAT_GHOST_HOVER_FILL: &str = "gpui: the ghost variant's hover, ThemeColor secondary_hover, which native_theme_gpui::apply sets from button.body(HOVER; variant=Flat).fill where a rule states it for HOVER, else gpui-component's own (native-theme-gpui native-theme-gpui/mapping.rs, flat_button_states)";

/// A flat button's fill pressed, the Pages menu button's.
const FLAT_GHOST_PRESSED_FILL: &str = "gpui: the ghost variant's active, ThemeColor secondary_active, which native_theme_gpui::apply sets from button.body(PRESSED; variant=Flat).fill where a rule states it for PRESSED, else gpui-component's own (native-theme-gpui native-theme-gpui/mapping.rs, flat_button_states)";

/// A flat button's pressed outline colour, which a custom variant does not draw.
const FLAT_PRESSED_EDGE_HOMES: &[&str] = &["button.body(PRESSED; variant=Flat).stroke.color"];

/// Why [`FLAT_PRESSED_EDGE_HOMES`] are not drawn.
const FLAT_ONE_BORDER_COLOUR: &str = "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER; variant=Flat).stroke.color's, native_theme_gpui::variants::ghost_button's colour (gpui-component 1.1.0 button/button.rs:1204, Custom: border_color's arm for a custom variant)";

/// Why a flat button's pressed outline width is not drawn.
const FLAT_PRESSED_WIDTH: &str = "not reachable: a flat button's border is native_theme_gpui::geometry::ghost_button_rest's in every state, the hovered flat body's width, which native_theme_gpui::variants::ghost_button colours under the pointer and pressed (native-theme-gpui mapping/builders.rs, ghost_rest_within)";

/// A flat button's focused outline.
const FLAT_FOCUS_HOMES: &[&str] = &[
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
];

/// Why a flat button's own label at rest is not drawn.
const FLAT_GHOST_REST_LABEL: &str = "not drawn: no builder reads the flat button's label at rest; a Ghost Button is lettered in toolkit::variants::ghost_button's foreground, ThemeColor secondary_foreground, which the connector sets from the push button's button.label(NONE).color (native-theme-gpui native-theme-gpui/mapping.rs, slice_colors)";

/// The flat button's padding sides, which a tool button, the Pages menu
/// button, the side-panel toggle and Widget Info's Copy list for the
/// showcases that pad them by them.
const TOOL_FLAT_PADDING: &[&str] = &[
    "button.body(NONE; variant=Flat).padding.top",
    "button.body(NONE; variant=Flat).padding.right",
    "button.body(NONE; variant=Flat).padding.bottom",
    "button.body(NONE; variant=Flat).padding.left",
];

/// Why [`TOOL_FLAT_PADDING`] are not drawn.
const TOOL_PADDING_NOT_FLAT: &str = "not drawn: the tool button's box is padded by the push button's button.body(NONE).padding sides, where stated, in its place, not the flat variant's (demo::tool_button_box)";

/// Why [`TOOL_FLAT_PADDING`] are not drawn on the Pages menu button and the side-panel toggle.
const FLAT_PADDING_AS_TOOL: &str = "not drawn: the button is padded as a tool button, by the push button's button.body(NONE).padding sides, where stated, in its place, not the flat variant's (demo::tool_button_box)";

/// Why Widget Info's Copy is padded by no padding home of the theme's.
const COPY_OWN_PADDING: &str = "not drawn: the Copy button is a Size::Small Button, which keeps upstream's padding, px_2 at the sides and none above and below, h_6 tall, as the unlisted Copy (gpui-component 0.10.0 button/button.rs, RenderOnce for Button, the Size::Small arm; inspector.rs, COPY_HEIGHT)";

/// Why a flat button's own corners are not drawn.
const FLAT_TOOL_BOX_CORNERS: &str = "not drawn: the Button is rounded by the push button's corners, button.body(NONE).corners, where stated, else the Theme's radius (demo::tool_button_box)";

/// Why [`FLAT_FOCUS_HOMES`] are not drawn.
const FLAT_FOCUS_RING: &str = "not reachable: a focused Button's border is gpui-component's own focus style, ThemeColor ring, not a stroke the theme states for the state (styled.rs, focus_style), drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)";

/// A flat button's label under the pointer, the Pages menu button's and the
/// side-panel toggle's.
const FLAT_HOVER_LABEL: &str = "gpui: native_theme_gpui::variants::ghost_button's hover_foreground, where a rule states the colour for the state; with no theme installed, or a home gpui cannot take, the variant is toolkit::variants::ghost_button (support::ghost_variant) and the hovered label keeps the rest colour";

/// A tool button's label under the pointer.
const TOOL_HOVER_LABEL: &str = "gpui: native_theme_gpui::variants::toolbar_button's hover_foreground, where a rule states the colour for the state; with no theme installed, or a home gpui cannot take, the variant is toolkit::variants::ghost_button (support::toolbar_variant) and the hovered label keeps the rest colour";

/// Why the push button's label under the pointer is not drawn on a flat button.
const GHOST_PUSH_HOVER_LABEL: &str = "not drawn: the Button is native_theme_gpui::variants::ghost_button, which reads the flat button's hovered label, button.label(HOVER; variant=Flat).color, in its place (a rule that names no variant states it for the flat button too), where a rule states it for the state; the push button's is not drawn there. With no theme installed, or a home gpui cannot take, the variant is toolkit::variants::ghost_button (support::ghost_variant) and the hovered label keeps the rest colour";

/// Why the push button's label under the pointer is not drawn on a tool button.
const TOOL_PUSH_HOVER_LABEL: &str = "not drawn: the Button is native_theme_gpui::variants::toolbar_button, which reads the toolbar button's hovered label, toolbar.button_label(HOVER).color, in its place, where a rule states it for the state; the push button's is not drawn there. With no theme installed, or a home gpui cannot take, the variant is toolkit::variants::ghost_button (support::toolbar_variant) and the hovered label keeps the rest colour";

/// Why a pressed Button's label is not drawn.
const PRESSED_KEEPS_TEXT: &str = "not reachable: a pressed Button keeps its variant's text colour (gpui-component/button/button.rs:1386-1390, text_color)";

/// The line for `home` of the element `element`, per [`HOW`].
pub fn how(element: &str, home: &str) -> Option<&'static str> {
    HOW.iter()
        .find(|(prefix, homes, _)| homes.contains(&home) && element.starts_with(prefix))
        .map(|(_, _, line)| *line)
}
