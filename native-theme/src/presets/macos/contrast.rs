//! The schemes under Increase Contrast (`Contrast::Increased`): the colours
//! AppKit reports then, `macos-golden-gate`'s being `macos-tahoe`'s
//! (measured/macos-rows.md MAC-58.55), and the lines and fills read of its
//! controls and panels. What it paints from the accent is
//! [`super::accents`]'s.
//!
//! What was not read under it keeps the normal level's value; but a hovered
//! or pressed look that would then be weaker than the new one at rest is the
//! one at rest.
//!
//! On macOS 15 and 26 System Settings switches Reduce Transparency on with
//! it: that look, in which a menu, a popover, an alert, a tooltip and a title
//! bar are opaque in fills and lines of their own, is the scheme's own
//! (measured/macos-rows.md MAC-65.15 to MAC-65.18), and the one of Increase
//! Contrast alone its `translucent` one. On macOS 27 it switches Increase
//! Contrast on alone (MAC-65.1), and with both the panels but the tooltip are
//! not opaque and have no contrast line, only the glass's
//! (measured/macos-rows.md MAC-68.2, MAC-68.3, MAC-68.6).
//!
//! "probe-ic" in the citations is the OS probe's report with Increase
//! Contrast on, `docs/evidence/os-probe/2026-10-26-run-40348854007/`
//! `os-probe-macos-15/increase-contrast-on/probe.toml` for `macos-monterey`
//! and `os-probe-macos-26/`'s for `macos-tahoe`; a colour shared by the
//! presets is the same in both.

use super::translucent::{self, TranslucentLook, lit_ends, lit_top};
use super::{
    CalendarColors, ContrastEdges, FieldEdge, PanelRim, SchemeColors, SourceList, layer_above,
    panel_shadow, srgb8,
};

/// What the three presets share in light, laid over `normal`.
const fn light(normal: SchemeColors) -> SchemeColors {
    SchemeColors {
        // `roles.text`, `roles.selection_inactive.fg`: `labelColor` (probe-ic, `aqua`)
        foreground: srgb8(0x0000_00ff),
        selection_inactive_foreground: srgb8(0x0000_00ff),
        // `secondaryLabelColor` (probe-ic, `aqua`)
        muted: srgb8(0x0000_00c1),
        // `separatorColor` (probe-ic, `aqua`); the table's grid is drawn in it: #a6a6a6 over white,
        // #999999 over an alternate row (measured, measured/macos-rows.md MAC-CTC-4.1)
        border: srgb8(0x0000_0059),
        list_grid: srgb8(0x0000_0059),
        // `controlAccentColor`, `selectedContentBackgroundColor`, `textInsertionPointColor`
        // (probe-ic, `aqua`)
        accent: srgb8(0x0040_ddff),
        selection_background: srgb8(0x0040_ddff),
        caret: srgb8(0x0040_ddff),
        // `selectedTextBackgroundColor` (probe-ic, `aqua`)
        text_selection_background: srgb8(0xb3c6_f5ff),
        // `keyboardFocusIndicatorColor` (probe-ic, `aqua`)
        focus_ring: srgb8(0x0022_afff),
        // `disabledControlTextColor` (probe-ic, `aqua`)
        disabled_text: srgb8(0x0000_00c1),
        // the stripe, the line under the header and between its sections (measured,
        // measured/macos-rows.md MAC-CTC-4.1)
        list_alternate: srgb8(0xebeb_ebff),
        list_header_line: srgb8(0x5959_59ff),
        list_header_separator: srgb8(0x5959_59ff),
        // `menu.separator.fill`: black at 0.65, which over the three menus gives the #404040eb,
        // #545454fa and #484848e7 read (measured, measured/macos-rows.md RUNA-1.3, RUNA-1.7)
        menu_separator: Some(srgb8(0x0000_00a6)),
        // `tree.arrow`: its strongest pixel, on all three (measured, measured/macos-rows.md
        // MAC-60.71)
        tree_arrow: Some(srgb8(0x6c6c_6cff)),
        // the source list, the held arrow of an editable combo box and the calendar's own colours
        // were read on the normal level alone, most of them on its accent
        sidebar_selected: None,
        source_list: SourceList::NONE,
        combo_edit_held: None,
        calendar: CalendarColors::NONE,
        ..normal
    }
}

/// What the three presets share in dark, laid over `normal`; each value from
/// [`light`]'s source, `darkAqua`.
const fn dark(normal: SchemeColors) -> SchemeColors {
    SchemeColors {
        foreground: srgb8(0xffff_ffff),
        selection_inactive_foreground: srgb8(0xffff_ffff),
        muted: srgb8(0xffff_ffb2),
        border: srgb8(0xffff_ff4c),
        list_grid: srgb8(0xffff_ff4c),
        // the border, over macOS 15's menu #797979cf (measured, measured/macos-rows.md RUNA-1.3)
        menu_separator: Some(srgb8(0xffff_ff4c)),
        // `tree.arrow`: its strongest pixel, on all three (measured, measured/macos-rows.md
        // MAC-60.71)
        tree_arrow: Some(srgb8(0x8b8b_8bff)),
        sidebar_selected: None,
        source_list: SourceList::NONE,
        combo_edit_held: None,
        calendar: CalendarColors::NONE,
        // `controlBackgroundColor`, `textBackgroundColor` (probe-ic, `darkAqua`;
        // measured/macos-rows.md TEXTC-1.2)
        surface: srgb8(0x2020_20ff),
        list_background: srgb8(0x2020_20ff),
        list_header_background: srgb8(0x2020_20ff),
        text_area_background: srgb8(0x2020_20ff),
        accent: srgb8(0x1774_daff),
        selection_background: srgb8(0x1774_daff),
        caret: srgb8(0x1774_daff),
        text_selection_background: srgb8(0x4662_80ff),
        focus_ring: srgb8(0x469a_f5ff),
        disabled_text: srgb8(0xffff_ff7f),
        // `controlTextColor` (probe-ic, `darkAqua`); light's is the normal level's
        button_foreground: srgb8(0xffff_ffff),
        combo_foreground: srgb8(0xffff_ffff),
        // #313131 over #1b1b1b
        list_alternate: srgb8(0xffff_ff19),
        list_header_line: srgb8(0x8282_82ff),
        list_header_separator: srgb8(0x6060_60ff),
        ..normal
    }
}

/// What `macos-tahoe` and `macos-golden-gate` share in light: the fills of
/// the controls (measured, measured/macos-rows.md MAC-57.28).
const fn glass_light(normal: SchemeColors) -> SchemeColors {
    SchemeColors {
        // `placeholderTextColor` (probe-ic, `aqua`)
        placeholder: srgb8(0x0000_00c1),
        // `systemRedColor`, `systemOrangeColor`, `systemGreenColor`, `systemBlueColor` (probe-ic,
        // `aqua`)
        error: srgb8(0xe915_2dff),
        warning: srgb8(0xc553_00ff),
        success: srgb8(0x0089_32ff),
        info: srgb8(0x1e6e_f4ff),
        button_background: srgb8(0x0000_002c),
        button_pressed: Some(srgb8(0x0000_0076)),
        button_disabled: srgb8(0x0000_0017),
        combo_background: srgb8(0x0000_002c),
        combo_pressed: srgb8(0x0000_0076),
        combo_disabled: srgb8(0x0000_0017),
        segmented_track: srgb8(0x0000_002c),
        // the normal level's colours, `secondaryLabelColor`, `labelColor` and
        // `disabledControlTextColor`, at this one (probe-ic, `aqua`)
        button_flat_foreground: Some((
            srgb8(0x0000_00c1),
            srgb8(0x0000_00ff),
            Some(srgb8(0x0000_00c1)),
        )),
        checkbox_unchecked: [srgb8(0x0000_0059); 2],
        checkbox_pressed: srgb8(0x0000_0059),
        checkbox_disabled: srgb8(0x0000_002d),
        // the groove, enabled and disabled (measured, measured/macos-rows.md MAC-60.26)
        slider_track: srgb8(0x0000_0059),
        // the off track (measured, measured/macos-rows.md MAC-60.28); held it was read on macOS 27
        // alone, whose switch is filled as macOS 26's in every other look
        switch_unchecked: srgb8(0x0000_0059),
        switch_pressed_unchecked: srgb8(0x0000_0093),
        switch_disabled_unchecked: srgb8(0x0000_002d),
        // `scrollbar.thumb.fill`, its one knob colour as on the normal level: over the track it
        // gives the #000000ca read (derived, measured/macos-rows.md MAC-CTC-4.4, MAC-60.56); the
        // overlay style's was read on macOS 27 alone, whose bar is macOS 26's in every other look
        scrollbar_thumb_legacy: srgb8(0x0000_00c1),
        scrollbar_thumb_legacy_active: srgb8(0x0000_00c1),
        scrollbar_thumb_overlay: srgb8(0x0000_00c1),
        // `scrollbar.track.fill`, legacy style and, with the pointer on it, overlay style (measured,
        // measured/macos-rows.md MAC-60.56): #d9d9d9 over white (TEXTC-1.6)
        scrollbar_track_legacy: srgb8(0x0000_0026),
        scrollbar_track_overlay_active: srgb8(0x0000_0026),
        ..light(normal)
    }
}

/// What `macos-tahoe` and `macos-golden-gate` share in dark, each value from
/// [`glass_light`]'s source.
const fn glass_dark(normal: SchemeColors) -> SchemeColors {
    SchemeColors {
        // `windowBackgroundColor` (probe-ic, `darkAqua`); light's is the normal level's
        background: srgb8(0x2020_20ff),
        placeholder: srgb8(0xffff_ffb2),
        error: srgb8(0xff61_65ff),
        warning: srgb8(0xffa0_56ff),
        success: srgb8(0x4ad9_68ff),
        info: srgb8(0x5cb8_ffff),
        button_background: srgb8(0xffff_ff2d),
        button_pressed: Some(srgb8(0xffff_ff6c)),
        button_disabled: srgb8(0xffff_ff17),
        combo_background: srgb8(0xffff_ff2d),
        combo_pressed: srgb8(0xffff_ff6c),
        combo_disabled: srgb8(0xffff_ff17),
        segmented_track: srgb8(0xffff_ff2d),
        button_flat_foreground: Some((
            srgb8(0xffff_ffb2),
            srgb8(0xffff_ffff),
            Some(srgb8(0xffff_ff7f)),
        )),
        checkbox_unchecked: [srgb8(0xffff_ff4c); 2],
        checkbox_pressed: srgb8(0xffff_ff4c),
        checkbox_disabled: srgb8(0xffff_ff26),
        slider_track: srgb8(0xffff_ff4c),
        switch_unchecked: srgb8(0xffff_ff4c),
        switch_pressed_unchecked: srgb8(0xfdfd_fd81),
        switch_disabled_unchecked: srgb8(0xffff_ff26),
        // over the off track, the one that is on and the disabled one it gives the #ffffffe4, the
        // #dfecfa and the #ffffffdf read there, over the disabled one that is on macOS 27's #dfe8f2
        // within 1 of 255 and macOS 26's #dce2e8 within 3 (derived, measured/macos-rows.md
        // MAC-60.28)
        switch_thumb: srgb8(0xffff_ffd9),
        switch_disabled_thumb: Some(srgb8(0xffff_ffd9)),
        // over the track it gives the #ffffffbe read (derived, measured/macos-rows.md MAC-60.56)
        scrollbar_thumb_legacy: srgb8(0xffff_ffb3),
        scrollbar_thumb_legacy_active: srgb8(0xffff_ffb3),
        scrollbar_thumb_overlay: srgb8(0xffff_ffb3),
        // (measured, measured/macos-rows.md MAC-60.56)
        scrollbar_track_legacy: srgb8(0xffff_ff26),
        scrollbar_track_overlay_active: srgb8(0xffff_ff26),
        ..dark(normal)
    }
}

/// `macos-monterey`'s light scheme, read on macOS 15.
pub(super) const MONTEREY_LIGHT: SchemeColors = {
    // `window.title_bar.stroke` (measured, measured/macos-rows.md MAC-60.25), in the opaque look too
    // (MAC-65.18)
    let title_bar_line = srgb8(0x0000_00ff);
    SchemeColors {
        // `windowBackgroundColor`, `placeholderTextColor`, `systemRedColor`, `systemOrangeColor`,
        // `systemGreenColor`, `systemBlueColor` (probe-ic, `aqua`)
        background: srgb8(0xf6f6_f6ff),
        placeholder: srgb8(0x0000_007f),
        error: srgb8(0xd700_15ff),
        warning: srgb8(0xc934_00ff),
        success: srgb8(0x007d_1bff),
        info: srgb8(0x0040_ddff),
        // the normal level's `secondaryLabelColor` and `labelColor` at this one (probe-ic, `aqua`)
        button_flat_foreground: Some((srgb8(0x0000_00c1), srgb8(0x0000_00ff), None)),
        on_accent_pressed: None,
        segmented_active_foreground: Some(srgb8(0x0000_00ff)),
        tab_selected_off_accent: Some((srgb8(0xffff_ffff), srgb8(0x0000_00ff))),
        // the switch's knob pressed (measured, measured/macos-rows.md MAC-60.30), and disabled
        // #ffffff80 over the window's #f6f6f6: #fbfbfb (measured, MAC-60.30)
        switch_pressed_thumb: Some(srgb8(0xd9d9_d9ff)),
        switch_disabled_thumb: Some(srgb8(0xfbfb_fbff)),
        // `tertiaryLabelColor`, pressed `secondaryLabelColor` (probe-ic, `aqua`)
        expander_arrow: srgb8(0x0000_008e),
        expander_arrow_pressed: Some(srgb8(0x0000_00c1)),
        contrast_edges: ContrastEdges {
            // the push button's and the pop-up button's alike, the disabled pop-up button's the
            // other (measured, measured/macos-rows.md MAC-60.27)
            control: Some([
                FieldEdge {
                    top: srgb8(0x0000_00a6),
                    side: srgb8(0x0000_00a8),
                    bottom: srgb8(0x0000_00af),
                },
                FieldEdge {
                    top: srgb8(0x0000_0053),
                    side: srgb8(0x0000_0054),
                    bottom: srgb8(0x0000_0058),
                },
            ]),
            segmented_disabled: None,
            // the track's end away from the knob, black over the fill; over the accent's the same
            // black (measured, measured/macos-rows.md MAC-60.28)
            switch: Some([
                FieldEdge::all(srgb8(0x0000_00ab)),
                FieldEdge::all(srgb8(0x0000_0056)),
            ]),
            switch_on: Some([
                layer_above(srgb8(0x0000_00ab), srgb8(0x0000_001a)),
                layer_above(srgb8(0x0000_0056), srgb8(0x0000_0007)),
            ]),
            // the side in the track, above and below the knob's own rows, each with the track's
            // fill under it; disabled, above and below it is within 3 levels the knob's white
            // (derived, measured/macos-rows.md MAC-60.28)
            switch_thumb: Some([
                FieldEdge {
                    top: layer_above(srgb8(0xb7b7_b7e7), srgb8(0x0000_001a)),
                    side: layer_above(srgb8(0x0000_00ae), srgb8(0x0000_001a)),
                    bottom: layer_above(srgb8(0xbaba_baec), srgb8(0x0000_001a)),
                },
                FieldEdge {
                    top: srgb8(0xffff_ff80),
                    side: layer_above(srgb8(0x0000_0058), srgb8(0x0000_0007)),
                    bottom: srgb8(0xffff_ff80),
                },
            ]),
            slider_track: None,
            // at scale 2, where its two rows hold it whole (measured, measured/macos-rows.md
            // MAC-60.26)
            slider_thumb: Some([
                FieldEdge::all(srgb8(0x0000_00a6)),
                FieldEdge::all(srgb8(0x0000_0053)),
            ]),
            // (measured, measured/macos-rows.md MAC-CTC-4.3); at its ends the groove's own fill
            progress_bar: Some(FieldEdge {
                top: srgb8(0x0000_0046),
                side: srgb8(0x0000_0026),
                bottom: srgb8(0x0000_0046),
            }),
            ..ContrastEdges::NONE
        },
        // `window.frame.shadows`, its line, in a window that is not key too (measured,
        // measured/macos-rows.md MAC-63.30); the alert's own line is `contrast_outer_lines`'
        window_shadow: panel_shadow(0.70, 0.4, 40.0, 18.0),
        window_inactive_shadow: panel_shadow(0.70, 0.25, 24.0, 8.0),
        dialog_shadow: Some(super::MONTEREY_LIGHT.window_shadow),
        // `window.frame.stroke`: #f9f9f9 to #fafafa (measured, measured/macos-rows.md MAC-63.30)
        window_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf9f9_f9ff))),
        window_inactive_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf9f9_f9ff))),
        progress_bar_track: srgb8(0x0000_0026),
        // the groove, and disabled, the filled part, which adds nothing to it (measured,
        // measured/macos-rows.md MAC-60.26)
        slider_track: srgb8(0x0000_0080),
        slider_disabled_track: Some(srgb8(0x0000_0040)),
        slider_disabled_fill: layer_above(srgb8(0x0000_0040), srgb8(0x0000_0040)),
        // (measured, measured/macos-rows.md MAC-CTC-2.1), the lower line, not read, the sides'; the
        // disabled one's (measured, measured/macos-rows.md MAC-60.27)
        input_edge: FieldEdge::all(srgb8(0x0000_00a6)),
        input_disabled_edge: Some(FieldEdge::all(srgb8(0x0000_0053))),
        // the box's; the circle's was read as #000000a1 (measured, measured/macos-rows.md
        // MAC-CTC-2.2), disabled as #00000051 on average (the same file, MAC-60.27)
        checkbox_unchecked_border: FieldEdge::all(srgb8(0x0000_00a6)),
        checkbox_disabled_border: FieldEdge::all(srgb8(0x0000_0053)),
        // #555555c0 with the disabled fill's #ffffff80 under it (derived, measured/macos-rows.md
        // MAC-60.27)
        checkbox_disabled_mark: Some(layer_above(srgb8(0x5555_55c0), srgb8(0xffff_ff80))),
        checkbox_pressed_border: None,
        radio_pressed_border: None,
        // (measured, measured/macos-rows.md MAC-CTC-2.4); the line of a tab, #414141, is on a side
        // the row does not name
        segmented_track: srgb8(0xbfbf_bfff),
        segmented_rim: Some(FieldEdge::all(srgb8(0x4141_41ff))),
        // (measured, measured/macos-rows.md MAC-CTC-4.2)
        card_fill: srgb8(0x0000_0005),
        card_border: Some(srgb8(0x0000_0069)),
        // (measured, measured/macos-rows.md MAC-CTC-4.4); the track's fill stays (TEXTC-1.6)
        scrollbar_thumb_legacy: srgb8(0x9090_90ff),
        // `scrollbar.track.stroke`, legacy style (measured, measured/macos-rows.md TEXTC-1.6)
        scrollbar_track_legacy_lines: Some([srgb8(0xc8c8_c8ff); 2]),
        // hovered and held alike, the legacy knob; the overlay one, black at 0.64, in a line of
        // white at 0.15, and its groove, which keeps the normal level's fill, with its two lines
        // (measured, measured/macos-rows.md MAC-65.20)
        scrollbar_thumb_legacy_active: srgb8(0x5757_57ff),
        scrollbar_thumb_overlay_active: Some((srgb8(0x0000_00a3), srgb8(0xffff_ff26))),
        scrollbar_track_overlay_active: srgb8(0xfafa_fabf),
        scrollbar_track_overlay_lines: Some([srgb8(0xb2b2_b2c7), srgb8(0xeeee_eec0)]),
        // `toolbar.button`, fill and stroke: a line round every one, with a title or an image
        // alone, held too, black at 0.65, in dark white (MAC-65.19); hovered as at rest; on, the
        // line's colour, its hover not read (measured, measured/macos-rows.md MAC-64.23,
        // MAC-CTC-5.2); its label and its icon
        toolbar_button_shape: None,
        toolbar_button_edge: Some(FieldEdge::all(srgb8(0x0000_00a6))),
        toolbar_button_hover: srgb8(0x0000_0000),
        toolbar_button_pressed: srgb8(0xcfcf_cfff),
        toolbar_checked_off_accent: Some((
            srgb8(0x5252_52ff),
            srgb8(0x5252_52ff),
            srgb8(0x3b3b_3bff),
        )),
        toolbar_label: srgb8(0x3838_38ff),
        toolbar_label_hover: None,
        toolbar_label_pressed: srgb8(0x0000_00ff),
        toolbar_checked_label: (srgb8(0xffff_ffff), srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
        toolbar_icon: (srgb8(0x4242_42ff), srgb8(0x4242_42ff)),
        toolbar_icon_pressed: Some(srgb8(0x0b0b_0bff)),
        toolbar_checked_icon: (srgb8(0xf6f6_f6ff), srgb8(0xf6f6_f6ff), srgb8(0xf6f6_f6ff)),
        // the text of a disabled button, field, segment and menu item, and a menu's shortcuts and
        // headings: `tertiaryLabelColor`, in dark the disabled text's own #ffffff7f (measured,
        // measured/macos-rows.md MAC-64.21, MAC-64.22). The chosen segment's, white there on its
        // white, is the others' here
        control_disabled_text: Some(srgb8(0x0000_008e)),
        // `input.placeholder(DISABLED).color`: the same, in dark as at rest (measured,
        // measured/macos-rows.md MAC-64.21)
        placeholder_disabled: Some(srgb8(0x0000_008e)),
        segment_disabled_label: srgb8(0x0000_008e),
        // `window.title.color` in a window that is not key (measured, measured/macos-rows.md
        // MAC-66.21)
        title_inactive: Some(srgb8(0x7272_72ff)),
        // `tooltip.text`, `tooltip.panel`, stroke and the first layer of its shadows, black at 0.71
        // above and 0.74 below it (derived, the shadow's own share taken off,
        // measured/macos-rows.md MAC-64.16)
        tooltip_foreground: Some(srgb8(0x0000_00ff)),
        contrast_tooltip_line: Some(0.70),
        // it was measured on the normal level's accent
        tag_fill: None,
        // the opaque panels, Reduce Transparency on with it: the fills of the menu, the alert, the
        // popover from its top to its bottom, and the tooltip, none the normal level's opaque one,
        // the title bar's, key and not, and the menu's row, on the default accent (measured,
        // measured/macos-rows.md MAC-65.15, MAC-65.18, MAC-65.17)
        menu_background: srgb8(0xf0f0_f0ff),
        dialog_background: srgb8(0xe6e6_e6ff),
        popover_background: srgb8(0xfdfd_fdff),
        popover_background_end: Some(srgb8(0xeded_edff)),
        tooltip_background: srgb8(0xfafa_faff),
        title_bar_background: srgb8(0xfdfd_fdff),
        title_bar_inactive_background: Some(srgb8(0xf0f0_f0ff)),
        menu_row: Some(srgb8(0x002d_c1ff)),
        // and the line inside the edge of each (measured, measured/macos-rows.md MAC-65.16)
        menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfafa_faff))),
        popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfdfd_fdff))),
        dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf8f8_f8ff))),
        tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfefe_feff))),
        // each from the pixels outside the left and the top edge, #000000bd and #000000b7,
        // #000000bc and #000000b6, #000000c1 and #000000b8 (derived, the shadow's own share taken
        // off, measured/macos-rows.md RUNA-1.2, RUNA-1.11, RUNA-1.10); outside the opaque panels it
        // is the same (measured, measured/macos-rows.md MAC-65.16)
        contrast_outer_lines: Some([0.70, 0.70, 0.70]),
        // the three fills are the normal level's (the same rows, RUNA-1.1, RUNA-1.9), and the
        // tooltip's
        translucent: TranslucentLook {
            // `menu.item(HIGHLIGHTED).fill` (measured, measured/macos-rows.md RUNA-1.3)
            menu_row: Some(srgb8(0x0b82_ffbf)),
            // the contrast line inside the edge (measured, measured/macos-rows.md RUNA-1.2,
            // RUNA-1.10, RUNA-1.11), the tooltip's (MAC-64.16)
            menu_rim: lit_top(0xf4f4_f4ee, 0xf6f6_f6ed),
            popover_rim: lit_top(0xf8f8_f8e4, 0xf5f5_f5e5),
            dialog_rim: lit_top(0xf8f8_f8eb, 0xf6f6_f6e4),
            tooltip: Some((
                super::MONTEREY_LIGHT.tooltip_background,
                PanelRim::Line(FieldEdge::all(srgb8(0xf4f4_f4f8))),
            )),
            title_bar_line,
            ..translucent::MONTEREY_LIGHT
        },
        title_bar_line,
        ..light(super::MONTEREY_LIGHT)
    }
};

/// `macos-monterey`'s dark scheme, each value from [`MONTEREY_LIGHT`]'s row.
pub(super) const MONTEREY_DARK: SchemeColors = {
    // white at alpha 131/255, which over the window's #242424 gives it
    let title_bar_line = srgb8(0x9595_95ff);
    SchemeColors {
        background: srgb8(0x3232_32ff),
        placeholder: srgb8(0xffff_ff7f),
        error: srgb8(0xff69_61ff),
        warning: srgb8(0xffb3_40ff),
        success: srgb8(0x31de_4bff),
        info: srgb8(0x409c_ffff),
        button_flat_foreground: Some((srgb8(0xffff_ffb2), srgb8(0xffff_ffff), None)),
        on_accent: Some(srgb8(0xffff_ffff)),
        contrast_edges: ContrastEdges {
            control: Some([
                FieldEdge::all(srgb8(0xffff_ffa6)),
                FieldEdge::all(srgb8(0xffff_ff53)),
            ]),
            segmented_disabled: None,
            switch: Some([
                FieldEdge::all(srgb8(0xffff_ff8a)),
                FieldEdge::all(srgb8(0xffff_ff44)),
            ]),
            switch_on: Some([
                layer_above(srgb8(0xffff_ff8a), srgb8(0xffff_ff1a)),
                layer_above(srgb8(0xffff_ff44), srgb8(0xffff_ff07)),
            ]),
            // at rest the knob's own white
            switch_thumb: Some([
                FieldEdge::all(srgb8(0xffff_ffff)),
                FieldEdge::all(layer_above(srgb8(0xffff_ff51), srgb8(0xffff_ff07))),
            ]),
            slider_track: None,
            slider_thumb: Some([
                FieldEdge::all(srgb8(0xffff_ffa6)),
                FieldEdge::all(srgb8(0xffff_ff53)),
            ]),
            progress_bar: Some(FieldEdge {
                top: srgb8(0xffff_ff46),
                side: srgb8(0xffff_ff26),
                bottom: srgb8(0xffff_ff46),
            }),
            ..ContrastEdges::NONE
        },
        window_shadow: panel_shadow(0.69, 0.7, 40.0, 18.0),
        window_inactive_shadow: panel_shadow(0.69, 0.45, 24.0, 8.0),
        dialog_shadow: Some(super::MONTEREY_DARK.window_shadow),
        window_rim: lit_top(0xd2d2_d2ff, 0xbdbd_bdff),
        window_inactive_rim: lit_top(0x9d9d_9dff, 0x7c7c_7cff),
        progress_bar_track: srgb8(0xffff_ff26),
        input_edge: FieldEdge {
            top: srgb8(0xeeee_eed2),
            side: srgb8(0xffff_ffcf),
            bottom: srgb8(0xffff_ffcf),
        },
        input_disabled_edge: Some(FieldEdge {
            top: srgb8(0xefef_ef5f),
            side: srgb8(0xffff_ff5d),
            bottom: srgb8(0xffff_ff5f),
        }),
        slider_track: srgb8(0xffff_ff80),
        slider_disabled_track: Some(srgb8(0xffff_ff40)),
        slider_disabled_fill: layer_above(srgb8(0xffff_ff40), srgb8(0xffff_ff40)),
        checkbox_unchecked: [srgb8(0xffff_ff40); 2],
        // the circle's was read as #ffffffb7
        checkbox_unchecked_border: FieldEdge::all(srgb8(0xffff_ffbc)),
        checkbox_disabled: srgb8(0xffff_ff20),
        checkbox_disabled_border: FieldEdge::all(srgb8(0xffff_ff53)),
        checkbox_checked_disabled: Some(srgb8(0xffff_ff20)),
        // #ffffff90 over it
        checkbox_disabled_mark: Some(layer_above(srgb8(0xffff_ff90), srgb8(0xffff_ff20))),
        // the knob, opaque, pressed #e6e6e6 (measured, measured/macos-rows.md MAC-60.28, MAC-60.30),
        // and disabled #ffffff20 with no track under it: over the window's #323232 #4c4c4c (derived,
        // MAC-60.30)
        switch_thumb: srgb8(0xffff_ffff),
        switch_pressed_thumb: Some(srgb8(0xe6e6_e6ff)),
        switch_disabled_thumb: Some(srgb8(0x4c4c_4cff)),
        slider_thumb: Some(srgb8(0xffff_ff40)),
        // the track's line was not read; the label on the white segment and the white tab neither:
        // black, as an explicit accent's text on white is (`text_on_accent`)
        segmented_track: srgb8(0xffff_ff40),
        segmented_active: Some((srgb8(0xffff_ffff), srgb8(0xffff_ffff))),
        segmented_active_foreground: Some(srgb8(0x0000_00ff)),
        tab_selected_off_accent: Some((srgb8(0xffff_ffff), srgb8(0x0000_00ff))),
        card_border: Some(srgb8(0xffff_ff80)),
        scrollbar_thumb_legacy: srgb8(0xc8c8_c8ff),
        scrollbar_thumb_legacy_active: srgb8(0xffff_ffff),
        scrollbar_thumb_overlay_active: Some((srgb8(0xffff_ffb3), srgb8(0x0000_001a))),
        // the far line as the groove
        scrollbar_track_overlay_active: srgb8(0x4646_46f2),
        scrollbar_track_overlay_lines: Some([srgb8(0x8c8c_8cf2), srgb8(0x4646_46f2)]),
        // `scrollbar.thumb.shadows`: black at 0.10 round the legacy knob, where the normal level
        // has 0.18 (measured, measured/macos-rows.md MAC-60.56); the overlay one's at rest, as at
        // the normal level, was not read
        scrollbar_thumb_lines: [Some(srgb8(0x0000_001a)), Some(srgb8(0x0000_002e))],
        // (measured, measured/macos-rows.md MAC-CTC-4.4, TEXTC-1.6)
        scrollbar_track_legacy: srgb8(0x4646_46ff),
        scrollbar_track_legacy_lines: Some([srgb8(0x5454_54ff), srgb8(0x4d4d_4dff)]),
        toolbar_button_shape: None,
        toolbar_button_edge: Some(FieldEdge::all(srgb8(0xffff_ffa6))),
        toolbar_button_hover: srgb8(0x0000_0000),
        toolbar_button_pressed: srgb8(0x7d7d_7dff),
        toolbar_checked_off_accent: Some((
            srgb8(0xaeae_aeff),
            srgb8(0xaeae_aeff),
            srgb8(0xc6c6_c6ff),
        )),
        // on, in the line as drawn over the bar
        toolbar_checked_edge: Some(srgb8(0xb8b8_b8ff)),
        toolbar_label: srgb8(0xc2c2_c2ff),
        toolbar_label_hover: None,
        toolbar_label_pressed: srgb8(0xffff_ffff),
        toolbar_checked_label: (srgb8(0x0000_00ff), srgb8(0x0000_00ff), srgb8(0x0000_00ff)),
        toolbar_icon: (srgb8(0xbbbb_bbff), srgb8(0xbbbb_bbff)),
        toolbar_icon_pressed: Some(srgb8(0xf8f8_f8ff)),
        toolbar_checked_icon: (srgb8(0x0909_09ff), srgb8(0x0909_09ff), srgb8(0x0909_09ff)),
        segment_disabled_label: srgb8(0xffff_ff7f),
        title_inactive: Some(srgb8(0xcbcb_cbff)),
        tooltip_foreground: Some(srgb8(0xffff_ffff)),
        contrast_tooltip_line: Some(0.70),
        tag_fill: None,
        menu_background: srgb8(0x1414_14ff),
        dialog_background: srgb8(0x1414_14ff),
        popover_background: srgb8(0x3737_37ff),
        tooltip_background: srgb8(0x2828_28ff),
        title_bar_background: srgb8(0x3838_38ff),
        title_bar_inactive_background: Some(srgb8(0x2828_28ff)),
        menu_row: Some(srgb8(0x1170_d3ff)),
        menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb8b8_b8ff))),
        popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xc3c3_c3ff))),
        dialog_rim: lit_top(0xcaca_caff, 0xb8b8_b8ff),
        tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0xbebe_beff))),
        // #000000bd and #000000b7, #000000bc and #000000b8, #000000ce and #000000be
        contrast_outer_lines: Some([0.69, 0.69, 0.71]),
        translucent: TranslucentLook {
            menu_row: Some(srgb8(0x177b_e4bf)),
            menu_rim: lit_top(0xcbcb_cbeb, 0xcccc_ccea),
            popover_rim: lit_top(0xd2d2_d2e2, 0xd1d1_d1e3),
            dialog_rim: lit_top(0xdcdc_dceb, 0xd2d2_d2e2),
            tooltip: Some((
                super::MONTEREY_DARK.tooltip_background,
                PanelRim::Line(FieldEdge::all(srgb8(0xc7c7_c7f1))),
            )),
            title_bar_line,
            ..translucent::MONTEREY_DARK
        },
        title_bar_line,
        ..dark(super::MONTEREY_DARK)
    }
};

/// `macos-tahoe`'s light scheme.
pub(super) const TAHOE_LIGHT: SchemeColors = {
    // `window.title_bar.stroke` (measured, measured/macos-rows.md MAC-57.31, MAC-58.54), in the
    // opaque look too (MAC-65.18)
    let title_bar_line = srgb8(0xa6a6_a6ff);
    SchemeColors {
        contrast_edges: ContrastEdges {
            // (measured, measured/macos-rows.md MAC-57.27)
            control: Some([
                FieldEdge::all(srgb8(0x0000_00d2)),
                FieldEdge::all(srgb8(0x0000_006a)),
            ]),
            segmented_disabled: Some(FieldEdge::all(srgb8(0x0000_006a))),
            // (measured, measured/macos-rows.md MAC-CTC-3.4), the lower line, not read, the sides';
            // disabled, at the end away from the knob and where the lines above and below are
            // straight (the same file, MAC-65.21)
            switch: Some([
                FieldEdge {
                    top: srgb8(0x0000_00ff),
                    side: srgb8(0x0000_00ee),
                    bottom: srgb8(0x0000_00ee),
                },
                FieldEdge {
                    top: srgb8(0x0000_007e),
                    side: srgb8(0x0000_0078),
                    bottom: srgb8(0x0000_007f),
                },
            ]),
            switch_on: None,
            // the knob's line, opaque, on and off, enabled and disabled (measured,
            // measured/macos-rows.md MAC-60.28)
            switch_thumb: Some([FieldEdge::all(srgb8(0x5959_59ff)); 2]),
            // the groove's, enabled and disabled, and the knob's (measured, measured/macos-rows.md
            // MAC-60.26)
            slider_track: Some(FieldEdge::all(srgb8(0x0000_00ff))),
            slider_thumb: Some([FieldEdge::all(srgb8(0x5959_59ff)); 2]),
            // the groove is the normal level's (measured, measured/macos-rows.md MAC-CTC-4.3)
            progress_bar: None,
            // every held control's, opaque (measured, measured/macos-rows.md MAC-62.14, MAC-62.15)
            held: Some(srgb8(0x0000_00ff)),
            held_in_bars: Some(srgb8(0x0000_00ff)),
            ..ContrastEdges::NONE
        },
        // `window.frame.shadows`, its line, 0.67 to 0.68, in a window that is not key too (measured,
        // measured/macos-rows.md MAC-63.30); the alert's own line is `contrast_outer_lines`'. No
        // line inside the edge can be told from the fill
        window_shadow: panel_shadow(0.675, 0.4, 40.0, 18.0),
        window_inactive_shadow: panel_shadow(0.675, 0.25, 24.0, 8.0),
        dialog_shadow: Some(super::TAHOE_LIGHT.window_shadow),
        // a box and a circle, a segment with the track's #0000002c under it and a tab, held
        // (measured, measured/macos-rows.md MAC-62.14, MAC-62.15)
        checkbox_pressed: srgb8(0x0000_0093),
        segment_pressed: layer_above(srgb8(0x0000_00a6), srgb8(0x0000_002c)),
        tab_pressed: srgb8(0x0000_00a6),
        // an unselected tab at rest, the segment's fill with a line above and below (measured,
        // measured/macos-rows.md MAC-62.15); the sides' as the one above
        tab_fill: srgb8(0x0000_002c),
        tab_edge: Some(FieldEdge {
            top: srgb8(0x0000_00d2),
            side: srgb8(0x0000_00d2),
            bottom: srgb8(0x0000_00d9),
        }),
        // as `macos-monterey`'s (measured, measured/macos-rows.md MAC-64.21, MAC-64.22, MAC-64.16);
        // the second, faint line inside the tooltip's edge has no field
        control_disabled_text: Some(srgb8(0x0000_008e)),
        segment_disabled_label: srgb8(0x0000_008e),
        // as `macos-monterey`'s (measured, measured/macos-rows.md MAC-66.21)
        title_inactive: Some(srgb8(0x7f7f_7fff)),
        tooltip_foreground: Some(srgb8(0x0000_00ff)),
        contrast_tooltip_line: Some(0.70),
        // `sidebar.item(PRESSED).fill`, on the default accent (measured, measured/macos-rows.md
        // MAC-62.17)
        sidebar_pressed: Some(srgb8(0x002f_ccff)),
        // the floating panel's line was not read here, and white is none on a light fill: the
        // border's is drawn
        sidebar_line: Some(srgb8(0x0000_0059)),
        segmented_rim: Some(FieldEdge::all(srgb8(0x0000_00d2))),
        // (measured, measured/macos-rows.md MAC-57.27)
        checkbox_unchecked_border: FieldEdge::all(srgb8(0x0000_00f9)),
        // the box's; the circle's was read as #00000073, in dark #ffffff6d (measured,
        // measured/macos-rows.md MAC-60.27)
        checkbox_disabled_border: FieldEdge::all(srgb8(0x0000_007d)),
        // (measured, measured/macos-rows.md MAC-57.29)
        input_edge: FieldEdge::all(srgb8(0x0000_00a7)),
        // #000000b5 with the track's #0000002c under it (measured, measured/macos-rows.md MAC-57.30,
        // MAC-CTC-3.1)
        segment_separator: layer_above(srgb8(0x0000_00b5), srgb8(0x0000_002c)),
        // `slider.active_track(DISABLED).fill`: #979797 over the window's #ffffff, black at alpha
        // 104/255 (measured, measured/macos-rows.md MAC-58.51) with the groove under it
        slider_disabled_fill: layer_above(srgb8(0x0000_0068), srgb8(0x0000_0059)),
        // the selected tab and the token, both on the default accent (measured,
        // measured/macos-rows.md MAC-57.30, MAC-57.29)
        tab_selected: Some(srgb8(0x003b_caff)),
        tag_fill: Some(srgb8(0xbbd3_fbff)),
        // on the default accent (measured, measured/macos-rows.md MAC-62.16)
        toolbar_checked_hover: Some(srgb8(0x0036_bcff)),
        // `toolbar.button`, fill and stroke, at rest, hovered and held, its label and its icon
        // (measured, measured/macos-rows.md MAC-57.32, MAC-62.16)
        // and, at rest and held with Reduce Transparency on, MAC-65.14
        toolbar_button_rest: Some(srgb8(0xf1f1_f1ff)),
        toolbar_button_hover: srgb8(0xd3d3_d3ff),
        toolbar_button_pressed: srgb8(0x9d9d_9dff),
        toolbar_button_edge: Some(FieldEdge::all(srgb8(0x0d0d_0dff))),
        toolbar_button_active_edges: Some([srgb8(0x0b0b_0bff), srgb8(0x0909_09ff)]),
        toolbar_label: srgb8(0x0000_00ff),
        toolbar_label_hover: None,
        toolbar_label_pressed: srgb8(0x0000_00ff),
        toolbar_label_disabled: srgb8(0x6e6e_6eff),
        toolbar_icon: (srgb8(0x0000_00ff), srgb8(0x0000_00ff)),
        toolbar_icon_pressed: None,
        toolbar_icon_disabled: srgb8(0x6e6e_6eff),
        // the opaque panels, as `macos-monterey`'s; the title bar's fill is the normal level's
        // opaque one (measured, measured/macos-rows.md MAC-65.15 to MAC-65.18)
        menu_background: srgb8(0xfefe_feff),
        dialog_background: srgb8(0xfefe_feff),
        popover_background: srgb8(0xfefe_feff),
        tooltip_background: srgb8(0xfafa_faff),
        menu_row: Some(srgb8(0x002d_c1ff)),
        menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb6b6_b6ff))),
        popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb8b8_b8ff))),
        dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb6b6_b6ff))),
        tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfefe_feff))),
        // #000000b9 and #000000b5, #000000bc and #000000b8, #000000bc and #000000b2 (derived,
        // measured/macos-rows.md RUNA-1.6, RUNA-1.13), outside the opaque panels too (measured,
        // MAC-65.16)
        contrast_outer_lines: Some([0.69, 0.70, 0.67]),
        translucent: TranslucentLook {
            // (measured, measured/macos-rows.md RUNA-1.5, MAC-58.15)
            menu_background: srgb8(0xf8f8_f8f1),
            // (measured, measured/macos-rows.md RUNA-1.6, RUNA-1.13, MAC-58.7), the tooltip's
            // (MAC-64.16)
            menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb6b6_b6ff))),
            popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb9b9_b9ff))),
            dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xb6b6_b6ff))),
            tooltip: Some((
                super::TAHOE_LIGHT.tooltip_background,
                PanelRim::Line(FieldEdge::all(srgb8(0xf6f6_f6f7))),
            )),
            toolbar_button: Some((srgb8(0xf8f8_f8ff), srgb8(0xa1a1_a1ff))),
            // (measured, measured/macos-rows.md RUNA-1.7)
            menu_row: Some(srgb8(0x0b82_ffbf)),
            // (measured, measured/macos-rows.md RUNA-1.12, MAC-58.6)
            popover_background: srgb8(0xf8f8_f8ef),
            dialog_background: srgb8(0xf7f7_f7ed),
            title_bar_line,
            ..translucent::TAHOE_LIGHT
        },
        title_bar_line,
        ..glass_light(super::TAHOE_LIGHT)
    }
};

/// `macos-tahoe`'s dark scheme, each value from [`TAHOE_LIGHT`]'s row.
pub(super) const TAHOE_DARK: SchemeColors = {
    // #5f5f5f in MAC-57.31's capture, #616161 in MAC-58.54's
    let title_bar_line = srgb8(0x5f5f_5fff);
    SchemeColors {
        contrast_edges: ContrastEdges {
            control: Some([
                FieldEdge::all(srgb8(0xffff_ffd3)),
                FieldEdge::all(srgb8(0xffff_ff6a)),
            ]),
            segmented_disabled: Some(FieldEdge::all(srgb8(0xffff_ff6a))),
            switch: Some([
                FieldEdge::all(srgb8(0xf3f3_f3e2)),
                FieldEdge {
                    top: srgb8(0xfbfb_fb78),
                    side: srgb8(0xffff_ff71),
                    bottom: srgb8(0xf7f7_f779),
                },
            ]),
            switch_on: None,
            switch_thumb: Some([FieldEdge::all(srgb8(0xffff_ffff)); 2]),
            slider_track: Some(FieldEdge::all(srgb8(0xffff_fff2))),
            slider_thumb: Some([FieldEdge::all(srgb8(0xffff_ffff)); 2]),
            progress_bar: None,
            held: Some(srgb8(0xffff_ffff)),
            held_in_bars: Some(srgb8(0xffff_ffff)),
            ..ContrastEdges::NONE
        },
        window_shadow: panel_shadow(0.675, 0.7, 40.0, 18.0),
        window_inactive_shadow: panel_shadow(0.675, 0.45, 24.0, 8.0),
        dialog_shadow: Some(super::TAHOE_DARK.window_shadow),
        window_rim: lit_top(0xcccc_ccff, 0xbbbb_bbff),
        window_inactive_rim: lit_top(0x9898_98ff, 0x7676_76ff),
        checkbox_pressed: srgb8(0xffff_ff81),
        segment_pressed: layer_above(srgb8(0xffff_ff98), srgb8(0xffff_ff2d)),
        tab_pressed: srgb8(0xffff_ff98),
        tab_fill: srgb8(0xffff_ff2d),
        tab_edge: Some(FieldEdge {
            top: srgb8(0xffff_ffd3),
            side: srgb8(0xffff_ffd3),
            bottom: srgb8(0xffff_ffd9),
        }),
        segment_disabled_label: srgb8(0xffff_ff7f),
        title_inactive: Some(srgb8(0xc8c8_c8ff)),
        tooltip_foreground: Some(srgb8(0xffff_ffff)),
        contrast_tooltip_line: Some(0.70),
        sidebar_pressed: Some(srgb8(0x3895_fbff)),
        sidebar_line: Some(srgb8(0xffff_ff4c)),
        segmented_rim: Some(FieldEdge::all(srgb8(0xffff_ffd3))),
        checkbox_unchecked_border: FieldEdge::all(srgb8(0xffff_ffec)),
        checkbox_disabled_border: FieldEdge::all(srgb8(0xffff_ff77)),
        input_edge: FieldEdge::all(srgb8(0xf2f2_f2af)),
        segment_separator: layer_above(srgb8(0xffff_ffb6), srgb8(0xffff_ff2d)),
        // #6c6c6c over the window's #1b1b1b
        slider_disabled_fill: layer_above(srgb8(0xffff_ff5b), srgb8(0xffff_ff4c)),
        tab_selected: Some(srgb8(0x297f_ddff)),
        tag_fill: Some(srgb8(0x314c_62ff)),
        toolbar_checked_hover: Some(srgb8(0x3a89_dfff)),
        toolbar_button_rest: Some(srgb8(0x1515_15ff)),
        toolbar_button_hover: srgb8(0x3838_38ff),
        toolbar_button_pressed: srgb8(0x5b5b_5bff),
        toolbar_button_edge: Some(FieldEdge::all(srgb8(0xe8e8_e8ff))),
        toolbar_button_active_edges: Some([srgb8(0xebeb_ebff), srgb8(0xefef_efff)]),
        toolbar_label: srgb8(0xffff_ffff),
        toolbar_label_hover: None,
        toolbar_label_pressed: srgb8(0xffff_ffff),
        toolbar_label_disabled: srgb8(0x8a8a_8aff),
        toolbar_icon: (srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
        toolbar_icon_pressed: None,
        toolbar_icon_disabled: srgb8(0x8a8a_8aff),
        menu_background: srgb8(0x1515_15ff),
        dialog_background: srgb8(0x1515_15ff),
        popover_background: srgb8(0x1515_15ff),
        tooltip_background: srgb8(0x2828_28ff),
        menu_row: Some(srgb8(0x1170_d3ff)),
        menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf8f8_f8ff))),
        popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf8f8_f8ff))),
        dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf8f8_f8ff))),
        tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0xbfbf_bfff))),
        // #000000bb and #000000b6, #000000be and #000000b9, #000000c8 and #000000b6
        contrast_outer_lines: Some([0.69, 0.70, 0.67]),
        translucent: TranslucentLook {
            menu_background: srgb8(0x1515_15f6),
            menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf8f8_f8ff))),
            menu_row: Some(srgb8(0x1769_e6bf)),
            popover_background: srgb8(0x1111_11db),
            popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xf6f6_f6fe))),
            dialog_background: srgb8(0x0b0b_0bbd),
            dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfafa_fafd))),
            tooltip: Some((
                super::TAHOE_DARK.tooltip_background,
                PanelRim::Line(FieldEdge::all(srgb8(0xc8c8_c8f1))),
            )),
            title_bar_line,
            ..translucent::TAHOE_DARK
        },
        title_bar_line,
        ..glass_dark(super::TAHOE_DARK)
    }
};

/// `macos-golden-gate`'s light scheme: macOS 27 draws no contrast line, its
/// controls' fills alone change (measured/macos-rows.md MAC-57.27, MAC-58.7,
/// MAC-58.53).
pub(super) const GOLDEN_GATE_LIGHT: SchemeColors = SchemeColors {
    // (measured, measured/macos-rows.md MAC-57.29), in a window as the normal level's; a field drawn
    // offscreen shows #00000046, in dark #ffffff30 (MAC-58.53), stronger there than in a window as
    // on the normal level (MAC-57.3, MAC-58.43). The fill is the normal level's (MAC-58.42)
    input_edge: FieldEdge::all(srgb8(0x0000_0026)),
    // (measured, measured/macos-rows.md MAC-57.28)
    checkbox_checked_disabled: Some(srgb8(0x0000_003d)),
    // #000000a9 over it (derived, measured/macos-rows.md MAC-60.27)
    checkbox_disabled_mark: Some(layer_above(srgb8(0x0000_00a9), srgb8(0x0000_003d))),
    // #0000008d with the track's #0000002c under it
    segment_pressed: layer_above(srgb8(0x0000_008d), srgb8(0x0000_002c)),
    // (measured, measured/macos-rows.md MAC-57.30)
    segment_separator: srgb8(0x0000_00ff),
    tab_selected_off_accent: Some((srgb8(0xffff_ffeb), srgb8(0x0000_00ff))),
    // above and below it, and its shadow, as on the normal level (measured, measured/macos-rows.md
    // MAC-60.24)
    tab_selected_edge: Some(FieldEdge {
        top: srgb8(0x0000_000b),
        side: srgb8(0x0000_0073),
        bottom: srgb8(0x0000_000e),
    }),
    // `slider.active_track(DISABLED).fill`: #878787 over the window's #ffffff, black at alpha
    // 120/255 (measured, measured/macos-rows.md MAC-58.51) with the groove under it
    slider_disabled_fill: layer_above(srgb8(0x0000_0078), srgb8(0x0000_0059)),
    // the token (measured, measured/macos-rows.md MAC-57.29)
    tag_fill: Some(srgb8(0xb2ce_fbe5)),
    // measured on the normal level's accent
    toolbar_checked_hover: None,
    // `toolbar.button.fill` at rest and held (measured, measured/macos-rows.md MAC-68.8), its side
    // line, the other two the normal level's (MAC-57.32)
    toolbar_button_rest: Some(srgb8(0xffff_ffff)),
    toolbar_button_pressed: srgb8(0xebeb_ebff),
    toolbar_button_edge: Some(FieldEdge {
        top: srgb8(0xeded_edff),
        side: srgb8(0xc3c3_c3ff),
        bottom: srgb8(0xeaea_eaff),
    }),
    // from the black outside the left edge with Reduce Transparency on, 0.23 by the menu and the
    // popover, 0.29 by the alert (derived, measured/macos-rows.md MAC-68.3); off, the menu's and
    // the alert's are the same, #0000003a and #0000004b (MAC-58.15, MAC-58.7)
    contrast_outer_lines: Some([0.12, 0.12, 0.12]),
    // with Reduce Transparency on the panels' fills are not opaque, and the glass's line stays
    // (measured, measured/macos-rows.md MAC-68.2, MAC-68.3)
    menu_background: srgb8(0xffff_ffe5),
    menu_rim: lit_ends(0xffff_fffd, 0xffff_fff7),
    popover_background: srgb8(0xffff_ffe5),
    popover_rim: lit_ends(0xffff_fffd, 0xffff_fff6),
    dialog_background: srgb8(0xffff_ffe5),
    dialog_rim: lit_ends(0xffff_fffd, 0xffff_fff7),
    // the tooltip's are (measured, measured/macos-rows.md MAC-68.6)
    tooltip_background: srgb8(0xfafa_faff),
    tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfefe_feff))),
    // the text of a disabled button, field, segment and menu item, and a menu's shortcuts and
    // headings, in dark the disabled text's own #ffffff7f (measured, measured/macos-rows.md
    // MAC-65.12)
    control_disabled_text: Some(srgb8(0x0000_008e)),
    segment_disabled_label: srgb8(0x0000_008e),
    // `window.title.color` in a window that is not key (measured, measured/macos-rows.md MAC-66.21)
    title_inactive: Some(srgb8(0x7f7f_7fff)),
    // `tooltip.text` (measured, measured/macos-rows.md MAC-65.10), and the line outside the panel,
    // black at 0.20 and 0.22, of which the shadow has what the normal level's read 0.25 and 0.51
    // leave over the line stated there (derived, the same row), the same with Reduce Transparency
    // on (MAC-68.6)
    tooltip_foreground: Some(srgb8(0x0000_00ff)),
    contrast_tooltip_line: Some(0.125),
    // `window.frame.shadows`, its line, in a window that is not key too, fainter than the normal
    // level's (measured, measured/macos-rows.md MAC-66.20); the alert's own line is
    // `contrast_outer_lines`'
    window_shadow: panel_shadow(0.13, 0.4, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.13, 0.214, 15.5, 7.0),
    dialog_shadow: Some(super::GOLDEN_GATE_LIGHT.window_shadow),
    translucent: TranslucentLook {
        // (measured, measured/macos-rows.md MAC-58.15, MAC-65.11)
        menu_background: srgb8(0xffff_ffb9),
        menu_rim: lit_ends(0xffff_fff1, 0xfdfd_fdeb),
        // (measured, measured/macos-rows.md MAC-58.6, MAC-58.7)
        popover_background: srgb8(0xffff_ffbc),
        popover_rim: lit_ends(0xffff_fff3, 0xfdfd_fded),
        // from #0000004b, as the alert's (derived, measured/macos-rows.md MAC-58.7)
        popover_outer_line: Some(0.20),
        dialog_background: srgb8(0xffff_ffbf),
        dialog_rim: lit_ends(0xffff_fff3, 0xfdfd_fded),
        // `tooltip.panel.stroke` (measured, measured/macos-rows.md MAC-65.10)
        tooltip: Some((
            super::GOLDEN_GATE_LIGHT.tooltip_background,
            PanelRim::Line(FieldEdge::all(srgb8(0xf6f6_f6f7))),
        )),
        // at rest (measured, measured/macos-rows.md MAC-57.32), held the normal level's
        toolbar_button: Some((
            srgb8(0xfafa_faff),
            super::GOLDEN_GATE_LIGHT.toolbar_button_pressed,
        )),
        title_bar_line: srgb8(0x5959_59ff),
        ..translucent::GOLDEN_GATE_LIGHT
    },
    // `window.title_bar.stroke` (measured, measured/macos-rows.md MAC-57.31, MAC-58.54)
    title_bar_line: srgb8(0x5959_59ff),
    ..glass_light(super::GOLDEN_GATE_LIGHT)
};

/// `macos-golden-gate`'s dark scheme, each value from [`GOLDEN_GATE_LIGHT`]'s
/// row.
pub(super) const GOLDEN_GATE_DARK: SchemeColors = SchemeColors {
    input_background: srgb8(0x0d0d_0df9),
    input_edge: FieldEdge::all(srgb8(0xffff_ff19)),
    checkbox_checked_disabled: Some(srgb8(0xffff_ff36)),
    checkbox_disabled_mark: Some(layer_above(srgb8(0xffff_ff9a), srgb8(0xffff_ff36))),
    segment_pressed: layer_above(srgb8(0xffff_ff85), srgb8(0xffff_ff2d)),
    segment_separator: srgb8(0xffff_ffff),
    tab_selected_off_accent: Some((srgb8(0x4444_44c8), srgb8(0xffff_ffff))),
    tab_selected_edge: Some(FieldEdge {
        top: srgb8(0x0000_0000),
        side: srgb8(0x1111_11dc),
        bottom: srgb8(0x0000_0000),
    }),
    // #767676 over the window's #1b1b1b
    slider_disabled_fill: layer_above(srgb8(0xffff_ff66), srgb8(0xffff_ff4c)),
    tag_fill: Some(srgb8(0x2846_5fe5)),
    toolbar_checked_hover: None,
    // the line under the header, two rows of a colour each: #868686, and #afafaf below it (measured,
    // measured/macos-rows.md MAC-57.31)
    list_header_line: srgb8(0xafaf_afff),
    list_header_line_above: Some(srgb8(0x8686_86ff)),
    toolbar_button_rest: Some(srgb8(0x1f1f_1fff)),
    // 20 levels above the one at rest, hovered and held alike
    toolbar_button_hover: srgb8(0x3333_33ff),
    toolbar_button_pressed: srgb8(0x3333_33ff),
    toolbar_button_pressed_still: None,
    // 0.25 by the menu and the popover, 0.42 by the alert; off, #00000040 and #0000006b
    contrast_outer_lines: Some([0.12, 0.12, 0.12]),
    menu_background: srgb8(0x1e1e_1eef),
    menu_rim: lit_ends(0x6f6f_6ff3, 0x4d4d_4df2),
    popover_background: srgb8(0x1d1d_1df5),
    popover_rim: lit_ends(0x6a6a_6af7, 0x4b4b_4bf4),
    dialog_background: srgb8(0x1d1d_1df5),
    dialog_rim: lit_ends(0x6d6d_6df7, 0x4c4c_4cf6),
    tooltip_background: srgb8(0x2828_28ff),
    tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0x4f4f_4fff))),
    segment_disabled_label: srgb8(0xffff_ff7f),
    title_inactive: Some(srgb8(0xcaca_caff)),
    tooltip_foreground: Some(srgb8(0xffff_ffff)),
    contrast_tooltip_line: Some(0.125),
    window_shadow: panel_shadow(0.135, 0.7, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.14, 0.465, 15.7, 6.6),
    dialog_shadow: Some(super::GOLDEN_GATE_DARK.window_shadow),
    // `window.frame.stroke`, key and not (measured, measured/macos-rows.md MAC-68.7)
    window_rim: PanelRim::Line(FieldEdge::all(srgb8(0x4b4b_4bff))),
    window_inactive_rim: PanelRim::Line(FieldEdge::all(srgb8(0x4747_47ff))),
    translucent: TranslucentLook {
        // (measured, measured/macos-rows.md MAC-66.20)
        window_rims: Some((
            lit_top(0x4f4f_4fff, 0x4949_49ff),
            lit_top(0x4b4b_4bff, 0x4444_44ff),
        )),
        tooltip: Some((
            super::GOLDEN_GATE_DARK.tooltip_background,
            PanelRim::Line(FieldEdge::all(srgb8(0x5858_58da))),
        )),
        menu_background: srgb8(0x1e1e_1eec),
        menu_rim: lit_ends(0x7070_70f1, 0x4e4e_4ef0),
        popover_background: srgb8(0x2020_20e4),
        // (measured, measured/macos-rows.md MAC-65.11)
        popover_rim: lit_ends(0x7171_71ec, 0x5050_50e9),
        // #0000006b
        popover_outer_line: Some(0.32),
        dialog_background: srgb8(0x2424_24d3),
        dialog_rim: lit_ends(0x7b7b_7bdf, 0x5656_56dc),
        title_bar_line: srgb8(0xafaf_afff),
        ..translucent::GOLDEN_GATE_DARK
    },
    title_bar_line: srgb8(0xafaf_afff),
    ..glass_dark(super::GOLDEN_GATE_DARK)
};
