//! What a menu, a popover, an alert and the title bar look like while Reduce
//! Transparency is off, which is how macOS comes: panels of a translucent
//! material, each in its fill's own alpha, and a title bar in another opaque
//! fill. macOS blurs what lies behind them, so this look stands only where
//! the application does (`ThemeContext::backdrop_blur`) and Reduce
//! Transparency (`ThemeContext::reduced_transparency`) is off; the opaque
//! look is the scheme's own ([`SchemeColors`]). The blur itself is not
//! stated: it was not measured (measured/macos.md O12).
//!
//! The text of a menu needs no colour of its own: each colour read there is
//! the scheme's translucent text over the panel (measured/macos-rows.md
//! MAC-58.17 to MAC-58.19).

use super::{FieldEdge, PanelRim, SchemeColors, srgb8};
use crate::color::Color;

/// The translucent look of one scheme. A panel's line is its edge's pixels as
/// read, the fill under them included.
#[derive(Clone, Copy)]
pub(super) struct TranslucentLook {
    pub(super) menu_background: Color,
    pub(super) menu_rim: PanelRim,
    /// As [`SchemeColors::menu_row`].
    pub(super) menu_row: Option<Color>,
    pub(super) popover_background: Color,
    pub(super) popover_rim: PanelRim,
    /// The popover's of [`SchemeColors::contrast_outer_lines`], where it is
    /// another than the opaque look's.
    pub(super) popover_outer_line: Option<f32>,
    /// The alert's: a sheet's fill and line are others, and one field holds
    /// both (measured/macos-rows.md MAC-18.3, MAC-18.8, MAC-58.2).
    pub(super) dialog_background: Color,
    pub(super) dialog_rim: PanelRim,
    pub(super) title_bar_background: Color,
    pub(super) title_bar_inactive_background: Option<Color>,
    pub(super) title_bar_line: Color,
    /// The tooltip's fill and line; `None` where the opaque look's are its
    /// own here too.
    pub(super) tooltip: Option<(Color, PanelRim)>,
    /// The same of a toolbar button's fill at rest and held.
    pub(super) toolbar_button: Option<(Color, Color)>,
    /// The same of the window's line, key and not.
    pub(super) window_rims: Option<(PanelRim, PanelRim)>,
}

/// A line read at a panel's top and its left side. Its right side is taken as
/// the left one and its bottom, which was not read, as the sides, as the
/// window's line is on macOS 15 and 26 with Reduce Transparency on
/// (measured/macos-rows.md MAC-59.1, MAC-59.3).
pub(super) const fn lit_top(top: u32, side: u32) -> PanelRim {
    PanelRim::Line(FieldEdge {
        top: srgb8(top),
        side: srgb8(side),
        bottom: srgb8(side),
    })
}

/// The same on macOS 27, whose panels have the top's line at the bottom too
/// with Reduce Transparency on (measured/macos-rows.md MAC-59.4).
pub(super) const fn lit_ends(ends: u32, side: u32) -> PanelRim {
    PanelRim::Line(FieldEdge {
        top: srgb8(ends),
        side: srgb8(side),
        bottom: srgb8(ends),
    })
}

/// Lays the translucent look over `c`'s opaque one.
pub(super) fn lay_translucent_over(c: &mut SchemeColors) {
    let TranslucentLook {
        menu_background,
        menu_rim,
        menu_row,
        popover_background,
        popover_rim,
        popover_outer_line,
        dialog_background,
        dialog_rim,
        title_bar_background,
        title_bar_inactive_background,
        title_bar_line,
        tooltip,
        toolbar_button,
        window_rims,
    } = c.translucent;
    c.menu_background = menu_background;
    c.menu_rim = menu_rim;
    c.menu_row = menu_row;
    c.popover_background = popover_background;
    c.popover_background_end = None;
    c.popover_rim = popover_rim;
    c.contrast_outer_lines = c
        .contrast_outer_lines
        .map(|[menu, popover, dialog]| [menu, popover_outer_line.unwrap_or(popover), dialog]);
    c.dialog_background = dialog_background;
    c.dialog_rim = dialog_rim;
    c.title_bar_background = title_bar_background;
    c.title_bar_inactive_background = title_bar_inactive_background;
    c.title_bar_line = title_bar_line;
    if let Some((background, rim)) = tooltip {
        c.tooltip_background = background;
        c.tooltip_rim = rim;
    }
    if let Some((rest, held)) = toolbar_button {
        c.toolbar_button_rest = Some(rest);
        c.toolbar_button_pressed = held;
    }
    if let Some((key, inactive)) = window_rims {
        c.window_rim = key;
        c.window_inactive_rim = inactive;
    }
}

/// `macos-monterey`'s light scheme, read on macOS 15.
pub(super) const MONTEREY_LIGHT: TranslucentLook = TranslucentLook {
    // `menu.panel.fill`: #d8d8d8 at alpha 0.776 (measured, measured/macos-rows.md MENUS-1.1,
    // MAC-23.5)
    menu_background: srgb8(0xd8d8_d8c6),
    // `menu.panel.stroke` (measured, measured/macos-rows.md MENUS-1.2, RUNA-1.2)
    menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xdcdc_dccc))),
    menu_row: None,
    // `popover.panel.fill`: #d7d7d7 at alpha 0.655 (measured, measured/macos-rows.md MAC-18.4)
    popover_background: srgb8(0xd7d7_d7a7),
    // `popover.panel.stroke` (measured, measured/macos-rows.md RUNA-1.11)
    popover_rim: lit_top(0xdcdc_dcb0, 0xdfdf_dfaf),
    // `dialog.panel.fill`: the popover's (measured, measured/macos-rows.md F2D-4.1)
    dialog_background: srgb8(0xd7d7_d7a7),
    // `dialog.panel.stroke` (measured, measured/macos-rows.md RUNA-1.10)
    dialog_rim: lit_top(0xe9e9_e9c4, 0xe0e0_e0af),
    // `window.title_bar.fill`, of the active window and of an inactive one (measured,
    // measured/macos-rows.md F2W-4.1)
    title_bar_background: srgb8(0xecec_ecff),
    title_bar_inactive_background: Some(srgb8(0xe4e4_e4ff)),
    // `window.title_bar.stroke`, its lower side, of the active window and of an inactive one
    // (measured, measured/macos-rows.md F2W-4.4)
    title_bar_line: srgb8(0xc4c4_c4ff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};

/// `macos-monterey`'s dark scheme, each value from [`MONTEREY_LIGHT`]'s row.
pub(super) const MONTEREY_DARK: TranslucentLook = TranslucentLook {
    // #292929 at alpha 0.729
    menu_background: srgb8(0x2929_29ba),
    // #606060c7 in MENUS-1.2, #606060c8 in RUNA-1.2
    menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0x6060_60c8))),
    menu_row: None,
    // #2b2b2b at alpha 0.635
    popover_background: srgb8(0x2b2b_2ba2),
    popover_rim: lit_top(0x6767_67b5, 0x6767_67b4),
    dialog_background: srgb8(0x2b2b_2ba2),
    dialog_rim: lit_top(0x7b7b_7bbd, 0x6767_67b5),
    title_bar_background: srgb8(0x3434_34ff),
    title_bar_inactive_background: Some(srgb8(0x2424_24ff)),
    title_bar_line: srgb8(0x0000_00ff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};

/// `macos-tahoe`'s light scheme.
pub(super) const TAHOE_LIGHT: TranslucentLook = TranslucentLook {
    // `menu.panel.fill`: #f8f8f8 at alpha 0.698 (measured, measured/macos-rows.md MENUS-1.1,
    // MAC-23.5)
    menu_background: srgb8(0xf8f8_f8b3),
    // `menu.panel.stroke` (measured, measured/macos-rows.md MENUS-1.2, MAC-58.13)
    menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xffff_ffd7))),
    menu_row: None,
    // `popover.panel.fill`: #f9f9f9 at alpha 0.706 (measured, measured/macos-rows.md MAC-18.9,
    // MAC-58.3)
    popover_background: srgb8(0xf9f9_f9b4),
    // `popover.panel.stroke` (measured, measured/macos-rows.md MAC-58.4)
    popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xffff_ffd6))),
    // `dialog.panel.fill`: the most frequent value, #f7f7f7 at alpha 0.725 (measured,
    // measured/macos-rows.md F2D-4.3, MAC-58.1)
    dialog_background: srgb8(0xf7f7_f7b9),
    // `dialog.panel.stroke` (measured, measured/macos-rows.md MAC-58.4)
    dialog_rim: lit_top(0xffff_ffdd, 0xfefe_fede),
    // `window.title_bar.fill`, active or not (measured, measured/macos-rows.md F2W-4.3, MAC-58.25)
    title_bar_background: srgb8(0xffff_ffff),
    title_bar_inactive_background: None,
    // `window.title_bar.stroke`, its lower side (measured, measured/macos-rows.md F2W-4.4)
    title_bar_line: srgb8(0xe6e6_e6ff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};

/// `macos-tahoe`'s dark scheme, each value from [`TAHOE_LIGHT`]'s row.
pub(super) const TAHOE_DARK: TranslucentLook = TranslucentLook {
    // #262626 at alpha 0.771
    menu_background: srgb8(0x2626_26c4),
    menu_rim: lit_top(0x7575_75cb, 0x7676_76c9),
    menu_row: None,
    // the most frequent value, at alpha 0.733
    popover_background: srgb8(0x1f1f_1fbb),
    popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0x7171_71bf))),
    dialog_background: srgb8(0x1616_16b1),
    dialog_rim: lit_top(0x7171_71b6, 0x7070_70b9),
    title_bar_background: srgb8(0x1b1b_1bff),
    title_bar_inactive_background: None,
    title_bar_line: srgb8(0x2323_23ff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};

/// `macos-golden-gate`'s light scheme. In dark a panel's top is lit over some
/// four rows, of which a line holds the first (measured/macos-rows.md
/// MAC-58.4, MAC-58.13).
pub(super) const GOLDEN_GATE_LIGHT: TranslucentLook = TranslucentLook {
    // `menu.panel.fill` (measured, measured/macos-rows.md MAC-58.12)
    menu_background: srgb8(0xfbfb_fb87),
    // `menu.panel.stroke` (measured, measured/macos-rows.md MAC-58.13)
    menu_rim: lit_ends(0xffff_ffab, 0xf3f3_f395),
    menu_row: None,
    // `popover.panel.fill` (measured, measured/macos-rows.md MAC-58.3)
    popover_background: srgb8(0xfdfd_fd87),
    // `popover.panel.stroke` (measured, measured/macos-rows.md MAC-58.4)
    popover_rim: lit_ends(0xffff_ffaa, 0xf6f6_f695),
    // `dialog.panel.fill` (measured, measured/macos-rows.md MAC-58.1)
    dialog_background: srgb8(0xfdfd_fd89),
    // `dialog.panel.stroke` (measured, measured/macos-rows.md MAC-58.4)
    dialog_rim: lit_ends(0xffff_ffaf, 0xf2f2_f29a),
    // `window.title_bar.fill`, active or not (measured, measured/macos-rows.md MAC-58.25)
    title_bar_background: srgb8(0xffff_ffff),
    title_bar_inactive_background: None,
    // `window.title_bar.stroke`, its lower side (measured, measured/macos-rows.md MAC-58.27)
    title_bar_line: srgb8(0xe5e5_e5ff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};

/// `macos-golden-gate`'s dark scheme, each value from [`GOLDEN_GATE_LIGHT`]'s
/// row.
pub(super) const GOLDEN_GATE_DARK: TranslucentLook = TranslucentLook {
    // the narrower of the two menus read; a wider one is denser, #3e3e3e83
    menu_background: srgb8(0x4848_4872),
    menu_rim: lit_ends(0xa2a2_a28f, 0x6767_6783),
    menu_row: None,
    popover_background: srgb8(0x3131_31a6),
    popover_rim: lit_ends(0x7b7b_7bb7, 0x4d4d_4daf),
    dialog_background: srgb8(0x3131_31a6),
    dialog_rim: lit_ends(0x8080_80b5, 0x5050_50aa),
    title_bar_background: srgb8(0x2323_23ff),
    title_bar_inactive_background: None,
    title_bar_line: srgb8(0x2b2b_2bff),
    tooltip: None,
    toolbar_button: None,
    window_rims: None,
    popover_outer_line: None,
};
