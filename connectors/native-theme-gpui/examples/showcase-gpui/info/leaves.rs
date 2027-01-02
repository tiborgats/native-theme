//! How gpui applies each theme home an element of docs/showcase-elements.toml
//! lists (its `homes`): the muted line Widget Info shows under each
//! `<home> <value>` row (the round-11 brief, section B). A line names the
//! route the value takes -- the connector's `ThemeColor` field (`colors.rs`),
//! its `native_theme_gpui::geometry::` builder, its `widgets::` control, or the showcase helper
//! that sets it -- or says "not reachable" with the upstream line that keeps
//! it out. Where the showcase could apply a home and does not, the line says
//! so and names what is drawn instead. The lines are of the showcase with
//! the `widgets` feature, the default; without it [`shown`] gives
//! [`NO_WIDGETS`] in place of one that names a theme-drawn control. Upstream
//! citations are to
//! gpui-component 1.2.0, gpui-base 1.2.0 and gpui 0.3.0, but where one
//! names its version.

#[cfg(test)]
mod tests;

/// Each line as (element-id prefix, homes, line). The first entry whose
/// prefix the hovered element's id starts with and whose homes hold the home
/// asked for wins; the prefix "" matches every element, so an element's own
/// entries come before the generic one for the same home.
pub const HOW: &[(&str, &[&str], &str)] = &[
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
        "not drawn: the Copy button is rounded by upstream's ButtonRounded::Medium, Theme::radius, which the connector sets from layout.corner_radius (gpui-component 0.10.0 button/button.rs, RenderOnce for Button; native-theme-gpui/mapping.rs, theme_scalars)",
    ),
    (
        "chrome.info.copy",
        &["layout.corner_radius"],
        "gpui: upstream's ButtonRounded::Medium, Theme::radius, which the connector sets from layout.corner_radius, rounds the Copy button, a Button whose refinement sets no corners (gpui-component 0.10.0 button/button.rs, RenderOnce for Button; native-theme-gpui/mapping.rs, theme_scalars; native-theme-gpui mapping/builders.rs, ghost_rest_within)",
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
        "gpui: widgets::Button's icon colour at rest, where no rule states button.icon(NONE; variant=Flat).color; else not drawn (ButtonLook::of)",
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
    // --- button: the icon-only tool buttons, widgets::Button::toolbar ------------------------
    (
        "basic.icons.save",
        &["toolbar.button(HOVER).stroke.color"],
        "not drawn: a disabled widgets::Button answers no pointer (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "basic.icons.save",
        &["colors.window.foreground_muted", "colors.disabled_opacity"],
        "not drawn: the disabled widgets::Button takes toolbar.button_label's and toolbar.button_icon's colour for DISABLED, but for Save's icon where the theme greys it (kde-breeze), which takes button.icon(DISABLED).color (demo::stand_alone_disabled_grey), and button.disabled_opacity where stated (ButtonLook::of)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button_icon(DISABLED).color"],
        "gpui: widgets::Button's icon colour while disabled, where stated, else its label's there (ButtonLook::of); where the theme greys a disabled tool button's icon (kde-breeze), not drawn: it is the grey of an icon in a tool bar, and Save, which stands alone, shows button.icon(DISABLED).color, the grey of its enabled colour, at toolbar.button_icon(DISABLED).opacity (demo::stand_alone_disabled_grey, kde-more.md K224)",
    ),
    (
        "basic.icons.save",
        &["toolbar.button_label(NONE).color"],
        "gpui: through DISABLED alone: the disabled widgets::Button takes toolbar.button_label(DISABLED).color, which is this one only where no rule states another for the state, for its icon where toolbar.button_icon(DISABLED) states no colour (ButtonLook::of)",
    ),
    (
        "basic.icons.save",
        &[
            "toolbar.button(NONE).fill",
            "toolbar.button(NONE).stroke.color",
            "toolbar.button(NONE).corners",
        ],
        AT_DISABLED,
    ),
    (
        "basic.icons.save",
        &["toolbar.button(NONE).stroke.width"],
        LAID_WIDTH,
    ),
    ("chrome.toolbar.", TOOL_PUSH_HOMES, TOOL_PUSH_NOT_READ),
    ("basic.icons.", TOOL_PUSH_HOMES, TOOL_PUSH_NOT_READ),
    ("chrome.toolbar.", PUSH_BOX_HOMES, TOOL_PUSH_BOX),
    ("basic.icons.", PUSH_BOX_HOMES, TOOL_PUSH_BOX),
    ("chrome.toolbar.", TOOL_FLAT_PADDING, TOOL_PADDING_NOT_FLAT),
    ("basic.icons.", TOOL_FLAT_PADDING, TOOL_PADDING_NOT_FLAT),
    (
        "",
        &[
            "toolbar.button(NONE).fill",
            "toolbar.button(NONE).stroke.color",
            "toolbar.button(HOVER).stroke.color",
            "toolbar.button(PRESSED).stroke.color",
            "toolbar.button(CHECKED).stroke.color",
            "toolbar.button(HOVER|CHECKED).stroke.color",
            "toolbar.button(PRESSED|CHECKED).stroke.color",
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.color",
            "toolbar.button(DISABLED).fill",
        ],
        BODY_IN_STATE,
    ),
    (
        "",
        &["toolbar.button(HOVER).fill", "toolbar.button(PRESSED).fill"],
        "gpui: widgets::Button's fill in the state, where a rule states it for that state; else not drawn, the button filled as gpui-component's own toolbar button, in accent under the pointer, half as opaque in dark, and in button_active pressed (native-theme-gpui widgets/button/variant.rs, pointed_fill)",
    ),
    (
        "",
        &[
            "toolbar.button(CHECKED).fill",
            "toolbar.button(HOVER|CHECKED).fill",
            "toolbar.button(PRESSED|CHECKED).fill",
        ],
        ON_FLAT_FILL,
    ),
    (
        "",
        &[
            "toolbar.button(NONE).stroke.width",
            "toolbar.button(HOVER).stroke.width",
            "toolbar.button(PRESSED).stroke.width",
            "toolbar.button(CHECKED).stroke.width",
            "toolbar.button(HOVER|CHECKED).stroke.width",
            "toolbar.button(PRESSED|CHECKED).stroke.width",
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.width",
        ],
        BODY_LINE_WIDTH,
    ),
    (
        "",
        &[
            "toolbar.button(NONE).padding.top",
            "toolbar.button(NONE).padding.bottom",
        ],
        "gpui: widgets::Button::toolbar's padding side, inside the resting line, where stated, else the push button's button.body(NONE) (native-theme-gpui widgets/button.rs, padded_and_rounded_as)",
    ),
    (
        "",
        &[
            "toolbar.button(NONE).padding.right",
            "toolbar.button(NONE).padding.left",
        ],
        "gpui: widgets::Button::toolbar's padding side, inside the resting line, where stated, else the push button's button.body(NONE) (native-theme-gpui widgets/button.rs, padded_and_rounded_as); beside an icon alone not counted where the theme states toolbar.image_button_width (Button::built)",
    ),
    (
        "",
        &["toolbar.button(NONE).min_size[0]"],
        "gpui: widgets::Button::toolbar's least width, its margin not counted, with an icon alone too (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "",
        &["toolbar.button(NONE).min_size[1]"],
        "gpui: widgets::Button::toolbar's least height, its margin not counted; where unstated, no padding above or below stated either, gpui-component's own height (native-theme-gpui widgets/button.rs, Button::built, BUTTON_HEIGHT)",
    ),
    (
        "",
        &["toolbar.image_button_width"],
        "gpui: widgets::Button::toolbar's least width with an icon alone, which stands in its middle with no padding beside it counted; not read where the set has no icon and the button shows its label (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "",
        &[
            "toolbar.button(NONE).corners",
            "toolbar.button(DISABLED).corners",
        ],
        "gpui: widgets::Button's body radius in the state, where stated, else button.body(NONE).corners (native-theme-gpui widgets/button.rs, padded_and_rounded_as)",
    ),
    (
        "",
        &["toolbar.button_label(HOVER).color"],
        "gpui: widgets::Button's label colour in the state, the label shown where the set has no icon for the button, and the icon's where toolbar.button_icon states none there (ButtonLook::of), where a rule states it for that state; else not drawn where no rule fills the button there either, the label then in gpui-component's accent_foreground on its fill (native-theme-gpui widgets/button/variant.rs, pointed_label)",
    ),
    (
        "",
        &[
            "toolbar.button_label(NONE).color",
            "toolbar.button_label(PRESSED).color",
            "toolbar.button_label(CHECKED).color",
            "toolbar.button_label(HOVER|CHECKED).color",
            "toolbar.button_label(PRESSED|CHECKED).color",
            "toolbar.button_label(DISABLED).color",
        ],
        "gpui: widgets::Button's label colour in the state, the label shown where the set has no icon for the button, and the icon's where toolbar.button_icon states none there (ButtonLook::of)",
    ),
    (
        "",
        &[
            "toolbar.button_icon(NONE).color",
            "toolbar.button_icon(HOVER).color",
            "toolbar.button_icon(PRESSED).color",
            "toolbar.button_icon(CHECKED).color",
            "toolbar.button_icon(HOVER|CHECKED).color",
            "toolbar.button_icon(PRESSED|CHECKED).color",
            "toolbar.button_icon(DISABLED).color",
        ],
        ICON_IN_STATE,
    ),
    // --- button: the side panel's toggle, a flat widgets::Button, toggled --------------------
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(HOVER).fill",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
            "button.body(CHECKED).fill",
            "button.body(NONE).corners",
            "button.body(NONE).padding.top",
            "button.body(NONE).padding.right",
            "button.body(NONE).padding.bottom",
            "button.body(NONE).padding.left",
            "button.label(NONE).color",
            "button.label(HOVER).color",
            "button.label(CHECKED).color",
        ],
        "gpui: through the flat variant alone, which a rule that names no variant states too: widgets::Button reads button.body and button.label at variant Flat (ButtonLook::of; demo::panel_toggle)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(CHECKED; variant=Flat).fill",
            "button.body(HOVER|CHECKED; variant=Flat).fill",
            "button.body(PRESSED|CHECKED; variant=Flat).fill",
        ],
        ON_FLAT_FILL,
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(HOVER; variant=Flat).fill",
            "button.body(HOVER; variant=Flat).stroke.color",
            "button.body(PRESSED; variant=Flat).fill",
            "button.body(PRESSED; variant=Flat).stroke.color",
            "button.body(CHECKED; variant=Flat).stroke.color",
            "button.body(HOVER|CHECKED; variant=Flat).stroke.color",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.color",
        ],
        BODY_IN_STATE,
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(HOVER; variant=Flat).stroke.width",
            "button.body(PRESSED; variant=Flat).stroke.width",
            "button.body(CHECKED; variant=Flat).stroke.width",
            "button.body(HOVER|CHECKED; variant=Flat).stroke.width",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.width",
        ],
        BODY_LINE_WIDTH,
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
            "button.body(FOCUS_VISIBLE|CHECKED; variant=Flat).stroke.color",
            "button.body(FOCUS_VISIBLE|CHECKED; variant=Flat).stroke.width",
        ],
        BODY_FOCUSED,
    ),
    (
        "chrome.status_bar.toggle",
        &["button.body(NONE; variant=Flat).corners"],
        "gpui: widgets::Button's body radius (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "chrome.status_bar.toggle",
        TOOL_FLAT_PADDING,
        "gpui: widgets::Button pads the icon by the stated side, the resting framed button's line added (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.label(NONE; variant=Flat).color",
            "button.label(HOVER; variant=Flat).color",
            "button.label(PRESSED; variant=Flat).color",
            "button.label(CHECKED; variant=Flat).color",
            "button.label(HOVER|CHECKED; variant=Flat).color",
            "button.label(PRESSED|CHECKED; variant=Flat).color",
        ],
        "gpui: widgets::Button's label colour in the state, the label shown where the set has no icon for the button, and the icon's where button.icon states none there (ButtonLook::of)",
    ),
    (
        "chrome.status_bar.toggle",
        &[
            "button.icon(NONE; variant=Flat).color",
            "button.icon(HOVER; variant=Flat).color",
            "button.icon(PRESSED; variant=Flat).color",
            "button.icon(CHECKED; variant=Flat).color",
            "button.icon(HOVER|CHECKED; variant=Flat).color",
            "button.icon(PRESSED|CHECKED; variant=Flat).color",
        ],
        ICON_IN_STATE,
    ),
    // --- button: the Basic page's push buttons, widgets::Button --------------------------
    (
        "basic.buttons.toggle_on",
        &[
            "button.body(CHECKED).fill",
            "button.body(HOVER|CHECKED).fill",
            "button.body(PRESSED|CHECKED).fill",
        ],
        "gpui: widgets::Button's fill in the state, where a rule states a fill for CHECKED; else button.body(PRESSED).fill, which a button that is on keeps under the pointer and pressed, gpui-component's own only where no rule states that either (native-theme-gpui widgets/button.rs, body_at; native-theme-gpui/mapping.rs, selected_fill)",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.body(PRESSED).fill"],
        "gpui: widgets::Button's fill while it is on, where no rule states button.body(CHECKED).fill, as gpui-component fills a selected button as a pressed one; else not drawn (native-theme-gpui widgets/button.rs, body_at; native-theme-gpui/mapping.rs, selected_fill)",
    ),
    (
        "basic.buttons.toggle_on",
        &[
            "button.body(NONE).stroke.color",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
            "button.body(FOCUS_VISIBLE).stroke.color",
            "button.body(NONE).corners",
            "button.body(NONE).shadows",
            "button.label(PRESSED).color",
        ],
        "gpui: through CHECKED alone: the widgets::Button that is on draws the state's look with CHECKED added, which is this one only where no rule states another for it (ButtonLook::of)",
    ),
    (
        "basic.buttons.disabled",
        &[
            "button.body(NONE).stroke.color",
            "button.body(NONE).corners",
            "button.body(NONE).shadows",
        ],
        AT_DISABLED,
    ),
    (
        "basic.buttons.primary",
        &[
            "button.body(NONE).stroke.color",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
            "button.body(FOCUS_VISIBLE).stroke.color",
            "button.body(NONE).corners",
            "button.body(NONE).shadows",
        ],
        "gpui: through the primary variant alone, which a rule that names no variant states too: widgets::Button reads button.body at variant Primary (ButtonLook::of)",
    ),
    (
        "basic.buttons.dialog_default",
        &[
            "button.body(NONE).stroke.color",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).stroke.color",
            "button.body(FOCUS_VISIBLE).stroke.color",
            "button.body(NONE).corners",
            "button.body(NONE).shadows",
            "button.label(NONE).color",
            "button.label(PRESSED).color",
        ],
        "gpui: through DEFAULT alone where a rule states button.body(DEFAULT).fill, else through the primary variant alone: widgets::Button draws the state's look with DEFAULT added, or at variant Primary, which is this one only where no rule states another for it (demo::dialog_default_button; ButtonLook::of)",
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(PRESSED).fill"],
        "gpui: through DEFAULT alone where a rule states button.body(DEFAULT).fill: widgets::Button's fill with DEFAULT added; else not drawn, the button being the primary one, pressed in gpui-component's own button_primary_active where no rule states that one's (demo::dialog_default_button; native-theme-gpui widgets/button/variant.rs, pointed_fill)",
    ),
    (
        "basic.buttons.toggle_on",
        &["button.body(NONE).stroke.width"],
        LAID_WIDTH,
    ),
    (
        "basic.buttons.disabled",
        &["button.body(NONE).stroke.width"],
        LAID_WIDTH,
    ),
    (
        "basic.buttons.primary",
        &["button.body(NONE).stroke.width"],
        LAID_WIDTH,
    ),
    (
        "basic.buttons.dialog_default",
        &["button.body(NONE).stroke.width"],
        LAID_WIDTH,
    ),
    (
        "basic.buttons.dialog_default",
        &[
            "button.body(DEFAULT).fill",
            "button.body(DEFAULT).stroke.color",
            "button.label(DEFAULT).color",
        ],
        "gpui: widgets::Button's fill, line and label at DEFAULT, where a rule states button.body(DEFAULT).fill; else not drawn, the button being the primary one (demo::dialog_default_button)",
    ),
    (
        "basic.buttons.dialog_default",
        &[
            "button.body(NONE; variant=Primary).fill",
            "button.body(NONE; variant=Primary).stroke.color",
            "button.body(NONE; variant=Primary).stroke.width",
            "button.body(NONE; variant=Primary).corners",
            "button.body(HOVER; variant=Primary).stroke.color",
            "button.body(HOVER; variant=Primary).stroke.width",
            "button.body(PRESSED; variant=Primary).stroke.color",
            "button.body(PRESSED; variant=Primary).stroke.width",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.width",
            "button.label(NONE; variant=Primary).color",
        ],
        "gpui: widgets::Button's look in the state, where no rule states button.body(DEFAULT).fill, the button then being the primary one; else not drawn, the button being the standard one at DEFAULT (demo::dialog_default_button)",
    ),
    (
        "",
        &[
            "button.body(NONE).fill",
            "button.body(NONE).stroke.color",
            "button.body(HOVER).fill",
            "button.body(HOVER).stroke.color",
            "button.body(PRESSED).fill",
            "button.body(PRESSED).stroke.color",
            "button.body(CHECKED).stroke.color",
            "button.body(HOVER|CHECKED).stroke.color",
            "button.body(PRESSED|CHECKED).stroke.color",
            "button.body(DISABLED).fill",
            "button.body(NONE; variant=Primary).fill",
            "button.body(NONE; variant=Primary).stroke.color",
            "button.body(HOVER; variant=Primary).stroke.color",
            "button.body(PRESSED; variant=Primary).stroke.color",
        ],
        BODY_IN_STATE,
    ),
    (
        "",
        &[
            "button.body(NONE).stroke.width",
            "button.body(CHECKED).stroke.width",
            "button.body(HOVER|CHECKED).stroke.width",
            "button.body(PRESSED|CHECKED).stroke.width",
            "button.body(NONE; variant=Primary).stroke.width",
            "button.body(HOVER; variant=Primary).stroke.width",
            "button.body(PRESSED; variant=Primary).stroke.width",
        ],
        BODY_LINE_WIDTH,
    ),
    (
        "",
        &[
            "button.body(FOCUS_VISIBLE).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.color",
            "button.body(FOCUS_VISIBLE; variant=Primary).stroke.width",
        ],
        BODY_FOCUSED,
    ),
    (
        "",
        &[
            "button.body(NONE).corners",
            "button.body(NONE; variant=Primary).corners",
        ],
        "gpui: widgets::Button's body radius (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "",
        &[
            "button.body(NONE).padding.top",
            "button.body(NONE).padding.right",
            "button.body(NONE).padding.bottom",
            "button.body(NONE).padding.left",
        ],
        "gpui: widgets::Button pads its label by the stated side, the resting button's line added; an unstated right or left is BUTTON_PADDING_X (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "",
        &["button.body(NONE).shadows"],
        "gpui: widgets::Button's shadows, painted by its frame (native-theme-gpui widgets/frame.rs, PartFrame)",
    ),
    (
        "",
        &["button.disabled_opacity"],
        "gpui: where stated, fades each part of the disabled widgets::Button that the theme gives no other look for DISABLED (native-theme-gpui widgets/dim.rs, Dim)",
    ),
    (
        "",
        &["button.label(NONE)"],
        "gpui: widgets::Button's label font, its family, size, weight and style (ButtonLook::of)",
    ),
    (
        "",
        &[
            "button.label(NONE).color",
            "button.label(HOVER).color",
            "button.label(PRESSED).color",
            "button.label(CHECKED).color",
            "button.label(HOVER|CHECKED).color",
            "button.label(PRESSED|CHECKED).color",
            "button.label(DISABLED).color",
            "button.label(NONE; variant=Primary).color",
        ],
        "gpui: widgets::Button's label colour, as button.label states it for the button's variant and state (ButtonLook::of)",
    ),
    (
        "",
        &["button.body(NONE).min_size[1]"],
        "gpui: widgets::Button's least height, its margin outside it (native-theme-gpui widgets/button.rs, Button::built)",
    ),
    (
        "",
        &["button.body(NONE).min_size[0]"],
        "gpui: the least width of a widgets::Button that shows a label, its margin outside it (native-theme-gpui widgets/button.rs, Button::built)",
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
        "not drawn: a disabled checked box's mark is checkbox.checkmark(DISABLED|CHECKED).color where a rule states it for DISABLED, else the checked mark dimmed once, never the label's colour (native-theme-gpui widgets/checkbox.rs, checked_disabled_mark)",
    ),
    (
        "basic.checkboxes.disabled",
        &["checkbox.label(DISABLED|CHECKED).color"],
        "gpui: the disabled checked box's label, checkbox.label(DISABLED|CHECKED).color where a rule states it for DISABLED by 0.8.0 spec §2's two queries; else the enabled label dimmed once (CheckboxLook::of; native-theme-gpui widgets/checkbox.rs, disabled_label)",
    ),
    (
        "",
        &["checkbox.label(DISABLED).color"],
        "gpui: checkbox.label(DISABLED).color (radio.label(DISABLED)), a disabled control's label where a rule states it for DISABLED; else the enabled label dimmed once (CheckboxLook::of)",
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
        "not applied: the highlighted row's outline is the stroke a rule states for menu.item(HOVER), at that stroke's own width (widgets::MenuBar; MenuLook::of)",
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
        "gpui: the ring the theme-drawn Checkbox, Radio, Slider and Switch draw over the control, as stated, and the TabBar inside its focused tab (widgets/mod.rs, FocusRing::of, FocusRing::indicator), each in place of a part's own ring where the theme states one, PartStyle.focus of checkbox.indicator, radio.indicator, switch.track, slider.thumb, slider.container or tab.tab (widgets/mod.rs, part_focus); and ThemeColor ring (colors.rs, ring_colour: opaque where the band is off): a focused Input's edge and ring, which focus_ring_style hands to focus_style (gpui-component/styled.rs:313-318, focus_ring_style; :395-455, focus_style). gpui-component's widgets draw that ring 3px wide with its alpha set to 0.5, whatever the colour's own (gpui-component/styled.rs:15, FOCUS_RING_OPACITY; :395-455, focus_style), and the Tab draws another, 2px inset at the full colour, on keyboard focus only (gpui-component/tab/tab.rs:987, ring; :1019-1028, focus_visible)",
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
        "gpui: the theme-drawn Checkbox, Radio, Slider and Switch's ring and the TabBar's band ring, this wide, none where it is not positive (widgets/mod.rs, FocusRing::of, FocusRing::indicator), a part's own ring by its own width (widgets/mod.rs, part_focus); upstream's own widgets' ring is FOCUS_RING_WIDTH, 3px (gpui-component/styled.rs:14, FOCUS_RING_WIDTH), and a width > 0 turns it on where the theme does not say keyboard only (native-theme-gpui/colors.rs, focus_band)",
    ),
    (
        "basic.typography.body",
        &["typography.body"],
        "gpui: family, size, line box, weight and slant on the Label, each where stated (demo::type_line)",
    ),
    (
        "",
        &["typography.body"],
        "gpui: the window's font, Theme::font_family and font_size (config.rs; gpui-component/root.rs:1057, font_size; :1068, font_family)",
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
        "gpui: the window's font, Theme::font_family (config.rs), set by gpui-component's WindowState root plugin (gpui-component/root.rs:1068, font_family)",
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
        "basic.buttons.tooltip.bubble",
        &["typography.line_height_multiplier"],
        "gpui: the bubble's text's line height, tooltip.text's size by it where that states no line height (native_theme_gpui::geometry::tooltip)",
    ),
    (
        "basic.buttons",
        &["typography.line_height_multiplier"],
        "gpui: the label's line height (widgets::Button, ButtonLook::of)",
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
        "gpui: the chosen row's line height (widgets::DropDown)",
    ),
    (
        "chrome.side_panel.settings",
        &["typography.line_height_multiplier"],
        "gpui: the chosen row's line height (widgets::DropDown)",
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
        "gpui: the row's line height (widgets::ListRow)",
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
        "gpui: the row's line height, which its shortcut takes (widgets::MenuBar)",
    ),
    (
        "chrome.menu.",
        &["typography.line_height_multiplier"],
        "gpui: the row's line height (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["typography.line_height_multiplier"],
        "gpui: the title's line height (widgets::MenuBar)",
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
        "gpui: the frame's corner radius (native_theme_gpui::widgets::TextField)",
    ),
    (
        "",
        &["input.field(NONE).stroke.width"],
        "gpui: the width of the frame's edge (native_theme_gpui::widgets::TextField)",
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
        "gpui: the frame's shadows (native_theme_gpui::widgets::TextField; widgets/frame.rs, PartFrame)",
    ),
    (
        "",
        &["colors.caret"],
        "gpui: colors.caret, the caret of native_theme_gpui::widgets::TextField",
    ),
    (
        "",
        &["caret.blink_on_ms"],
        "gpui: Theme::cursor_blink, which apply installs (lib.rs, caret_blink): each phase half of caret_blink_on and caret_blink_off together, as gpui-base blinks in equal phases (gpui-base/input/base/blink_cursor.rs, CursorBlink::blinking); native_theme_gpui::widgets::TextField shows its caret for the stated time itself where the two differ or the theme states a fade (widgets/caret.rs, Blink); upstream's 500ms where the theme states no blink",
    ),
    (
        "",
        &["caret.blink_off_ms"],
        "gpui: Theme::cursor_blink: steady where it is 0 (CursorBlink::steady), else its half of the phase; native_theme_gpui::widgets::TextField hides its caret for the stated time itself where the two differ or the theme states a fade (widgets/caret.rs, Blink); upstream's 500ms where the theme states no blink",
    ),
    (
        "",
        &["caret.blink_timeout_ms"],
        "gpui: Theme::cursor_blink's idle time-out (CursorBlink::with_idle_timeout): the caret stops blinking, shown, that long after the last focus, edit or movement; it never stops where unstated",
    ),
    (
        "",
        &["input.field(DISABLED).fill"],
        "gpui: the disabled field's frame's fill (native_theme_gpui::widgets::TextField::disabled)",
    ),
    (
        "",
        &["input.disabled_opacity"],
        "gpui: where stated, fades once each part of the disabled field that the theme gives no other look for DISABLED (native_theme_gpui::widgets::TextField::disabled; native-theme-gpui widgets/dim.rs, Dim)",
    ),
    (
        "",
        &["input.text(DISABLED).color"],
        "gpui: the disabled field's text, handed to gpui-base at twice its alpha, which it draws at half (native_theme_gpui::widgets::TextField::disabled)",
    ),
    (
        "",
        &["input.field(FOCUSED).stroke.color"],
        "gpui: the focused field's frame's edge (native_theme_gpui::widgets::TextField)",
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
        "gpui: the entered text's colour (native_theme_gpui::widgets::TextField)",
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
        "gpui: the placeholder's colour, set on the editor after gpui-component's own (native_theme_gpui::widgets::TextField)",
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
        "gpui: the space before a Widget Info section; where unstated a line of the body's text, the showcase's own (inspector.rs, support::section_gap_of)",
    ),
    (
        "basic.page",
        &["layout.section_gap"],
        "gpui: the gap between the columns; where unstated a line of the body's text, the showcase's own (pages/basic.rs, support::section_gap_of)",
    ),
    (
        "",
        &["layout.section_gap"],
        "gpui: the gap between the column's groups; where unstated a line of the body's text, the showcase's own (pages/basic.rs, support::section_gap_of)",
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
    // --- link: demo::link, widgets::Link ----------------------------------------
    (
        "",
        &["link.container(NONE).fill"],
        "gpui: the fill behind the link's text, where stated (widgets::Link)",
    ),
    (
        "",
        &["link.container(HOVER).fill"],
        "not drawn: widgets::Link keeps link.container(NONE).fill under the pointer (native-theme-gpui widgets/link.rs, LinkLook)",
    ),
    (
        "",
        &["link.label(NONE)"],
        "gpui: the link's family, size, weight and style (widgets::Link)",
    ),
    (
        "",
        &[
            "link.label(NONE).color",
            "link.label(HOVER).color",
            "link.label(PRESSED).color",
        ],
        "gpui: the link's text in the state (widgets::Link; native-theme-gpui widgets/link.rs, LinkLook::of)",
    ),
    (
        "",
        &["link.label(NONE).decoration"],
        "gpui: the link's underline at rest, none where stated as none (widgets::Link; native-theme-gpui widgets/link.rs, LinkText)",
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
        "gpui: list.highlight(HOVER).fill, an unselected row's fill under the pointer, its cell's alone where the theme states list.interaction QtItemView; upstream's list_hover, which a hovered ListItem paints, where unstated (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.item_label(HOVER).color"],
        "gpui: list.item_label(HOVER).color where a rule states it for HOVER, an unselected row's text under the pointer, its cell's alone where the theme states list.interaction QtItemView; else the row keeps its text, as a hovered ListItem does (demo::files_table, TableLook)",
    ),
    (
        "basic.table",
        &["list.highlight(HOVER).stroke.color"],
        "gpui: list.highlight(HOVER)'s stroke where a rule states it for HOVER and its width is above 0, an unselected row's outline under the pointer, a box over the row, or over its cell alone where the theme states list.interaction QtItemView, square but on the last row's bottom corners; none where not, as upstream draws none (demo::files_table, TableLook)",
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
        "gpui: list.header(HOVER).fill where a rule states it, demo::files_table's header cells' .hover(..) bg: gpui-component's own table header has no hover style (gpui-component/table/state.rs:3512-3633, render_th; demo::SectionFills)",
    ),
    (
        "basic.table.",
        &["list.header(PRESSED).fill"],
        "gpui: list.header(PRESSED).fill where a rule states it, else the hovered fill, demo::files_table's header cells' .active(..) bg: gpui-component's own table header has no press style (gpui-component/table/state.rs:3512-3633, render_th; demo::SectionFills)",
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
    // --- list: the List, demo::list, its rows widgets::ListRow ------------------
    (
        "basic.list.",
        &[
            "colors.selection.unfocused_background",
            "colors.selection.unfocused_foreground",
        ],
        "not read: widgets::ListRow takes list.highlight's fill and list.item_label's colour for SELECTED|UNFOCUSED_VIEW while the list lacks the focus, not the colour roles (native-theme-gpui widgets/list_row.rs, ListRowLook::of)",
    ),
    (
        "basic.list.",
        &["list.highlight(HOVER).stroke.color"],
        "gpui: list.highlight(HOVER).stroke, an unselected row's outline under the pointer (widgets::ListRow)",
    ),
    (
        "basic.list.row_3",
        &["list.item_label(DISABLED).color"],
        "gpui: list.item_label(DISABLED).color, the disabled row's label, never selected, in a List that is not disabled, dimmed by colors.disabled_opacity where that is the resting colour (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.highlight(HOVER|DISABLED).fill"],
        "gpui: list.highlight(HOVER|DISABLED).fill, the disabled row's fill under the pointer where the theme states list.interaction QtItemView, inset by the highlight's margin (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.highlight(HOVER|DISABLED).stroke.color"],
        "gpui: list.highlight(HOVER|DISABLED).stroke.color, the disabled row's outline under the pointer where the theme states list.interaction QtItemView (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
    ),
    (
        "basic.list.row_3",
        &["list.item_label(HOVER|DISABLED).color"],
        "gpui: list.item_label(HOVER|DISABLED).color, the disabled row's label under the pointer where the theme states list.interaction QtItemView (widgets::ListRow::disabled; kde-more.md K275 (1)); without the widgets feature not read: gpui-component's disabled ListItem draws the row (demo::ListRow::disabled)",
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
        "gpui: list.row(NONE).padding, the row's padding on each stated side, gpui-component's own on the others (widgets::ListRow)",
    ),
    (
        "",
        &[
            "list.highlight(NONE).margin.top",
            "list.highlight(NONE).margin.right",
            "list.highlight(NONE).margin.bottom",
            "list.highlight(NONE).margin.left",
        ],
        "gpui: the highlight's inset from the row's rectangle on the stated side; the content keeps its place (widgets::ListRow)",
    ),
    (
        "",
        &["list.highlight(HOVER).fill"],
        "gpui: the highlight's fill under the pointer on an unselected row (widgets::ListRow)",
    ),
    (
        "",
        &["list.item_label(HOVER).color"],
        "gpui: list.item_label(HOVER).color, the label's colour under the pointer (widgets::ListRow)",
    ),
    (
        "",
        &["list.item_label(NONE)"],
        "gpui: the label's family, size, weight and style (widgets::ListRow)",
    ),
    (
        "",
        &["list.item_label(NONE).color"],
        "gpui: the label's colour on an unselected row (widgets::ListRow)",
    ),
    (
        "",
        &["list.row(NONE).min_size[1]"],
        "gpui: list.row(NONE).min_size[1], the row's least height where stated (widgets::ListRow)",
    ),
    (
        "",
        &["list.highlight(SELECTED).fill"],
        "gpui: the highlight's fill on the selected row while the list has the focus; list.highlight(SELECTED|UNFOCUSED_VIEW).fill is drawn while it lacks it (widgets::ListRow)",
    ),
    (
        "",
        &["list.item_label(SELECTED).color"],
        "gpui: the label's colour on the selected row while the list has the focus; list.item_label(SELECTED|UNFOCUSED_VIEW).color is drawn while it lacks it (widgets::ListRow)",
    ),
    // --- menu: widgets::MenuBar, its titles, popup and rows ---------------------
    (
        "chrome.menu.theme.preferences.shortcut",
        &["menu.item_label(NONE)"],
        "gpui: menu.item_label(NONE), the row's font, which its shortcut takes (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.theme.preferences.shortcut",
        &["menu.shortcut(NONE).color"],
        "gpui: menu.shortcut(NONE).color, the shortcut's text on a row at rest, in another state menu.shortcut's colour for it; where unstated, the row's label's colour in that state (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu_bar",
        &["menu_bar.bar(NONE).fill"],
        "gpui: menu_bar.bar(NONE).fill, the menu bar's fill (demo::menu_bar)",
    ),
    (
        "chrome.menu_bar",
        &[
            "menu_bar.bar(NONE).stroke.width",
            "menu_bar.bar(NONE).stroke.color",
        ],
        "gpui: menu_bar.bar(NONE).stroke, the bar's own line on each side the theme states one, outside the titles and the padding, the bar higher or wider by it (adwaita: 1px below the titles, gnome-black-box.md GN-48); none where unstated; drawn with the bar's fill by the row round the titles (demo::menu_bar, widgets::PartFrame), which widgets::MenuBar::unfilled leaves both to",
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
        &[
            "menu.item(NONE).padding.top",
            "menu.item(NONE).padding.right",
            "menu.item(NONE).padding.bottom",
            "menu.item(NONE).padding.left",
        ],
        "gpui: menu.item(NONE)'s padding side pads the title where menu_bar.item(NONE) states none, else gpui-component's own (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &[
            "menu_bar.item(NONE).padding.top",
            "menu_bar.item(NONE).padding.right",
            "menu_bar.item(NONE).padding.bottom",
            "menu_bar.item(NONE).padding.left",
        ],
        "gpui: menu_bar.item(NONE)'s padding side pads the title, over menu.item(NONE)'s (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(HOVER).fill", "menu.item_label(HOVER).color"],
        "gpui: the title's fill and text under the pointer where the theme states no look of a title in any state (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item(HOVER).fill"],
        "gpui: menu_bar.item(HOVER).fill where a rule states it, the title's fill under the pointer (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item(OPEN).fill"],
        "gpui: menu_bar.item(OPEN).fill where a rule states it, the title's fill while its menu is open, under the pointer too; where none states it, gpui-component's own open title, a selected Ghost's secondary_active, but menu.item(OPEN).fill where a rule states that and the theme states no look of a title in any state (gpui-component 0.10.0 menu/app_menu_bar.rs AppMenu::render, button/button.rs ButtonVariant::selected; native-theme-gpui widgets/menu.rs, MenuBar::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(NONE).color"],
        "gpui: menu_bar.item_label(NONE).color where a rule states it, the title's text at rest (kde-breeze: the Header text, kde-more.md K809); where the theme states no look of a title in any state, menu.item_label(NONE).color; where it states one and not this, the colour the title inherits, and native_theme_gpui::widgets::menu_bar_title_unmapped names the home (MenuBar, title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(HOVER).color"],
        "gpui: menu_bar.item_label(HOVER).color where a rule states it, the title's text under the pointer (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu_bar.item_label(OPEN).color"],
        "gpui: menu_bar.item_label(OPEN).color where a rule states it, the title's text while its menu is open, under the pointer too; where none states it, the title's text at rest where the theme states the open title's fill or no look of a title in any state, else gpui-component's own on its own open fill, a selected Ghost's secondary_foreground (gpui-component 0.10.0 button/button.rs ButtonVariant::selected; native-theme-gpui widgets/menu.rs, MenuBar::title)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.item(NONE).corners"],
        "gpui: menu.item(NONE).corners rounds the title's fill where stated, where the theme states no look of a title in any state (widgets::MenuBar)",
    ),
    (
        "chrome.menu_bar.",
        &["menu.panel(NONE).corners"],
        "gpui: menu.panel(NONE).corners rounds the frame of the popup the title opens, where stated, else popover.panel.corners; not the title's fill (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.item(NONE).corners"],
        "gpui: menu.item(NONE).corners rounds the highlighted row's fill and its outline where stated (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.panel(NONE).corners"],
        "gpui: menu.panel(NONE).corners rounds the popup's frame where stated, else popover.panel.corners; not the row's fill (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.item(HOVER).stroke.color"],
        "gpui: menu.item(HOVER).stroke.color where a rule states it, the highlighted row's outline, inside its box, so nothing moves (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.theme",
        &[
            "menu.panel(NONE).padding.top",
            "menu.panel(NONE).padding.right",
            "menu.panel(NONE).padding.bottom",
            "menu.panel(NONE).padding.left",
        ],
        "gpui: menu.panel(NONE)'s padding side insets the rows inside the popup's frame line, over popover.panel's (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.item(NONE).min_size[1]"],
        "gpui: menu.item(NONE).min_size[1], the row's least height, the content growing past it; not read where max_size[1] states the exact one (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.icon_text_gap"],
        "not drawn: the Theme menu's items show no icon (widgets::MenuBar)",
    ),
    (
        "chrome.menu.",
        &["menu.item(PRESSED).fill"],
        "gpui: menu.item(PRESSED).fill where a rule states it for the pressed state, the row's fill while the mouse button is held on it (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "chrome.menu.",
        &["menu.item_label(PRESSED).color"],
        "gpui: menu.item_label(PRESSED).color where a rule states it for the pressed state, the row's text while the mouse button is held on it, its shortcut's too where menu.shortcut states no colour (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.panel(NONE).fill"],
        "gpui: menu.panel(NONE).fill, the popup's fill (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &[
            "menu.item(NONE).padding.top",
            "menu.item(NONE).padding.right",
            "menu.item(NONE).padding.bottom",
            "menu.item(NONE).padding.left",
        ],
        "gpui: menu.item(NONE)'s padding side pads the row where stated (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.item_label(NONE)"],
        "gpui: menu.item_label(NONE)'s family, size, weight and style (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.item_label(NONE).color"],
        "gpui: menu.item_label(NONE).color, the row's text at rest, and a title's where the theme states no look of a title in any state (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.item(HOVER).fill", "menu.item_label(HOVER).color"],
        "gpui: the highlighted row's fill and text (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.item(NONE).max_size[1]"],
        "gpui: menu.item(NONE).max_size[1], the row's exact height at a text scale of 1 or less, its least above 1 (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["menu.separator(NONE).fill"],
        "gpui: menu.separator(NONE).fill, the separator row's fill (widgets::MenuBar; MenuLook::of)",
    ),
    // --- popover: the Theme menu's popup, each where menu.panel(NONE) states none
    (
        "",
        &["popover.panel.stroke.color", "popover.panel.stroke.width"],
        "gpui: the popup's edge, where menu.panel(NONE) states none (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["popover.panel.corners"],
        "gpui: the popup's corner radius, where menu.panel(NONE) states none (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &[
            "popover.panel.padding.top",
            "popover.panel.padding.right",
            "popover.panel.padding.bottom",
            "popover.panel.padding.left",
        ],
        "gpui: pads the popup's rows, where menu.panel(NONE) states the side none (widgets::MenuBar; MenuLook::of)",
    ),
    (
        "",
        &["popover.panel.shadows"],
        "gpui: the popup's shadows, where menu.panel(NONE) states none (widgets::MenuBar; MenuLook::of)",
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
        "gpui: not applied — gpui-base's thumb is rounded by layout.corner_radius (native-theme-gpui/mapping.rs, scrollbar_geometry)",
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
        "gpui: Theme::scrollbar_mode, always shown where false; where true the bar hides, and scrollbar.reveal says what shows it, timings.scrollbar_auto_hide_ms for how long (lib.rs, apply; widgets/scroll_bar/reveal.rs, Reveal)",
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
        "gpui: gpui-base's thumb at rest is scrollbar.thumb(UNFOCUSED_VIEW).fill, the handle of a view without the focus, which is the plain thumb, scrollbar.thumb(NONE).fill, on a theme with no rule for that state, where the theme states it; where it does not, gpui-component's own scrollbar_thumb (native-theme-gpui/mapping.rs, thumb_at_rest; base_layer::scrollbar_styles)",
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
        "gpui: spinner.min_diameter, the floor under the indicator's size, at every Size, as spinner.max_diameter is the most of it where stated (SpinnerLook::of_size)",
    ),
    (
        "",
        &["spinner.stroke_width"],
        "gpui: spinner.stroke_width, the arc's stroke, for a set with no indicator, grown with the arc where the theme states spinner.stroke_scales (SpinnerLook::of_size)",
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
        "gpui: switch.label(DISABLED|CHECKED).color, a disabled switch's label when on (SwitchLabelHome::DisabledChecked), where a rule for DISABLED states the colour, asked with DISABLED alone; else the enabled label dimmed once (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(CHECKED).fill"],
        "gpui: switch.track(CHECKED).fill, the track's fill when on (SwitchLook::of)",
    ),
    (
        "",
        &["switch.track(DISABLED|CHECKED).fill"],
        "gpui: switch.track(DISABLED|CHECKED).fill, a disabled switch's track when on, where a rule states it for DISABLED; else the enabled track dimmed once (SwitchLook::of)",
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
        "gpui: the frame's corner radius (native_theme_gpui::widgets::TextField::area)",
    ),
    (
        "",
        &["text_area.field(NONE).stroke.width"],
        "gpui: the width of the frame's edge (native_theme_gpui::widgets::TextField::area)",
    ),
    (
        "",
        &["text_area.field(NONE).padding.top"],
        "gpui: native_theme_gpui::geometry::text_area_xsmall pads past the editor's own padding, 0 down",
    ),
    (
        "",
        &["text_area.field(NONE).padding.right"],
        "gpui: native_theme_gpui::geometry::text_area_xsmall pads past the editor's own 4; a side below it is laid nearer the frame (native_theme_gpui::widgets::TextField::area)",
    ),
    (
        "",
        &["text_area.field(NONE).padding.bottom"],
        "gpui: native_theme_gpui::geometry::text_area_xsmall pads past the editor's own padding, 0 down",
    ),
    (
        "",
        &["text_area.field(NONE).padding.left"],
        "gpui: native_theme_gpui::geometry::text_area_xsmall pads past the editor's own 4; a side below it is laid nearer the frame (native_theme_gpui::widgets::TextField::area)",
    ),
    (
        "",
        &["text_area.field(NONE).shadows"],
        "gpui: the frame's shadows (native_theme_gpui::widgets::TextField::area; widgets/frame.rs, PartFrame)",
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
        "gpui: toolbar.button_icon(NONE).size, the icon's size in widgets::Button (ButtonLook::of)",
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
        "gpui: native_theme_gpui::geometry::tooltip's shadow: the layers as stated, none where stated as none; where unstated, shadow_md's layers in colors.shadow",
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

// --- the lines of more than one element's button, one text each ------------------------------

/// A theme-drawn button's fill and line in a state.
const BODY_IN_STATE: &str = "gpui: widgets::Button's body in the state, its fill and its line (native-theme-gpui widgets/button.rs, Button::built; widgets/frame.rs, PartFrame::answering)";

/// What a flat or a tool button that is on is filled with, at rest, under the
/// pointer and pressed.
const ON_FLAT_FILL: &str = "gpui: widgets::Button's fill in the state while it is on, where a rule states a fill for CHECKED or button.body(PRESSED; variant=Flat).fill is none; else button.body(PRESSED; variant=Flat).fill, which a button that is on keeps under the pointer and pressed, gpui-component's own only where no rule states that either (native-theme-gpui widgets/button.rs, body_at; native-theme-gpui/mapping.rs, selected_fill)";

/// How a disabled button takes a home of the enabled one's body.
const AT_DISABLED: &str = "gpui: through DISABLED alone: the disabled widgets::Button draws its body at DISABLED, which is this one only where no rule states another for the state (ButtonLook::of)";

/// What the resting line's width is to a button drawn in another look.
const LAID_WIDTH: &str = "gpui: lays out the box: each stated padding side of widgets::Button lies inside the resting framed button's line, so no state moves it; the line itself is drawn as wide as the button's own state and variant state it (native-theme-gpui widgets/button.rs, Button::built)";

/// The width of a theme-drawn button's line in a state.
const BODY_LINE_WIDTH: &str = "gpui: the width of widgets::Button's line in the state, drawn inside its box, which is laid out by the resting framed button's line, so no state moves it (native-theme-gpui widgets/button.rs, Button::built)";

/// A theme-drawn button's line while a key has given it the focus.
const BODY_FOCUSED: &str = "gpui: widgets::Button's line while it has the focus from a key, and its ring where the theme draws one (native-theme-gpui widgets/button.rs, Button::built; widgets/mod.rs, shown_focus and ThemeSource::ring)";

/// A theme-drawn button's icon colour in a state.
const ICON_IN_STATE: &str = "gpui: widgets::Button's icon colour in the state, where stated, else its label's there; an icon set's image takes no tint (ButtonLook::of)";

/// The push button's looks a tool button lists for the showcases that read them.
const TOOL_PUSH_HOMES: &[&str] = &[
    "button.body(HOVER).fill",
    "button.body(PRESSED).fill",
    "button.body(NONE).stroke.width",
    "button.label(NONE).color",
    "button.label(HOVER).color",
    "button.label(PRESSED).color",
    "button.label(CHECKED).color",
];

/// Why [`TOOL_PUSH_HOMES`] are not drawn.
const TOOL_PUSH_NOT_READ: &str = "not drawn: widgets::Button::toolbar reads toolbar.button and toolbar.button_label in their place (ButtonLook::of), but where the theme states toolbar.text_button_as_push_button and the set has no icon for the button, which is then drawn as a push button";

/// The push button's padding sides and corners.
const PUSH_BOX_HOMES: &[&str] = &[
    "button.body(NONE).corners",
    "button.body(NONE).padding.top",
    "button.body(NONE).padding.right",
    "button.body(NONE).padding.bottom",
    "button.body(NONE).padding.left",
];

/// How a tool button takes [`PUSH_BOX_HOMES`].
const TOOL_PUSH_BOX: &str = "gpui: widgets::Button::toolbar's padding side and corners where toolbar.button(NONE) states none (native-theme-gpui widgets/button.rs, padded_and_rounded_as)";

/// The flat button's own label colours, which Widget Info's Copy does not letter its label in.
const COPY_LABEL_HOMES: &[&str] = &[
    "button.label(NONE; variant=Flat).color",
    "button.label(HOVER; variant=Flat).color",
    "button.label(PRESSED; variant=Flat).color",
];

/// Why [`COPY_LABEL_HOMES`] are not drawn.
const COPY_PANEL_LABEL: &str = "not drawn: the Copy button's label is the panel's text, lettered in sidebar.item_label(NONE).color, else upstream's sidebar_foreground, in every state, over the ghost variant's foreground (inspector.rs, listed_info; PanelLook::text)";

/// A flat button's fill under the pointer, the Pages menu button's.
const FLAT_GHOST_HOVER_FILL: &str = "gpui: the ghost variant's hover, ThemeColor secondary_hover, which native_theme_gpui::apply sets from button.body(HOVER; variant=Flat).fill where a rule states it for HOVER, else gpui-component's own (native-theme-gpui/mapping.rs, flat_button_states)";

/// A flat button's fill pressed, the Pages menu button's.
const FLAT_GHOST_PRESSED_FILL: &str = "gpui: the ghost variant's active, ThemeColor secondary_active, which native_theme_gpui::apply sets from button.body(PRESSED; variant=Flat).fill where a rule states it for PRESSED, else gpui-component's own (native-theme-gpui/mapping.rs, flat_button_states)";

/// A flat button's pressed outline colour, which a custom variant does not draw.
const FLAT_PRESSED_EDGE_HOMES: &[&str] = &["button.body(PRESSED; variant=Flat).stroke.color"];

/// Why [`FLAT_PRESSED_EDGE_HOMES`] are not drawn.
const FLAT_ONE_BORDER_COLOUR: &str = "not reachable: a custom variant has one border colour for hover and press, button.body(HOVER; variant=Flat).stroke.color's, native_theme_gpui::variants::ghost_button's colour (gpui-component 1.2.0 button/button.rs:1229, Custom: border_color's arm for a custom variant)";

/// A flat button's focused outline.
const FLAT_FOCUS_HOMES: &[&str] = &[
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
];

/// The flat button's padding sides, which a tool button, the Pages menu
/// button, the side-panel toggle and Widget Info's Copy list for the
/// showcases that pad them by them.
const TOOL_FLAT_PADDING: &[&str] = &[
    "button.body(NONE; variant=Flat).padding.top",
    "button.body(NONE; variant=Flat).padding.right",
    "button.body(NONE; variant=Flat).padding.bottom",
    "button.body(NONE; variant=Flat).padding.left",
];

/// Why [`TOOL_FLAT_PADDING`] are not drawn on a tool button.
const TOOL_PADDING_NOT_FLAT: &str = "not drawn: widgets::Button::toolbar is padded by toolbar.button(NONE)'s side, else the push button's button.body(NONE), not the flat variant's (native-theme-gpui widgets/button.rs, padded_and_rounded_as)";

/// Why Widget Info's Copy is padded by no padding home of the theme's.
const COPY_OWN_PADDING: &str = "not drawn: the Copy button is a Size::Small Button, which keeps upstream's padding, px_2 at the sides and none above and below, h_6 tall, as the unlisted Copy (gpui-component 0.10.0 button/button.rs, RenderOnce for Button, the Size::Small arm; inspector.rs, COPY_HEIGHT)";

/// Why [`FLAT_FOCUS_HOMES`] are not drawn.
const FLAT_FOCUS_RING: &str = "not reachable: a focused Button's border is gpui-component's own focus style, ThemeColor ring, not a stroke the theme states for the state (styled.rs, focus_style), drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)";

/// The line of a home whose own names a theme-drawn control, in a build that
/// has none.
const NO_WIDGETS: &str = "gpui: this build has no `widgets` feature: gpui-component's own control, or the showcase's, stands here in place of the theme-drawn one, and takes the value only where ThemeColor, which native_theme_gpui::apply sets, a builder of native_theme_gpui::geometry or ::variants, or the showcase's own drawing carries it";

/// The names a line of [`HOW`] cites the `widgets` module's code by.
const OF_WIDGETS: &[&str] = &[
    "widgets::",
    "widgets/",
    "ButtonLook",
    "CheckboxLook",
    "DropDownLook",
    "MenuLook",
    "ProgressBarLook",
    "SeparatorLook",
    "SliderLook",
    "ThumbOutline",
    "SpinnerLook",
    "SwitchLook",
    "SwitchLabelFont",
    "TabLook",
    "TabIndicator",
    "demo::native_tab_bar",
];

/// What a line that says how both builds apply its home names the feature by.
const OF_BOTH: &[&str] = &[
    "without the widgets feature",
    "without widgets",
    "with widgets",
];

/// The line Widget Info shows for `home` of the element `element`: [`how`]'s,
/// or [`NO_WIDGETS`] in a build without the `widgets` feature where that is
/// of a theme-drawn control alone.
pub fn shown(element: &str, home: &str) -> Option<&'static str> {
    let names = |line: &str, names: &[&str]| names.iter().any(|name| line.contains(name));
    how(element, home).map(|line| {
        if cfg!(feature = "widgets") || !names(line, OF_WIDGETS) || names(line, OF_BOTH) {
            line
        } else {
            NO_WIDGETS
        }
    })
}

/// The line for `home` of the element `element`, per [`HOW`].
pub fn how(element: &str, home: &str) -> Option<&'static str> {
    HOW.iter()
        .find(|(prefix, homes, _)| homes.contains(&home) && element.starts_with(prefix))
        .map(|(_, _, line)| *line)
}
