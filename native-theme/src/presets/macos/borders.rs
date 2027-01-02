//! What macOS 27 draws more while "Show borders" is on
//! (`ThemeContext::button_shapes`): a line 1 wide just inside the edge of
//! every control, and other lines on a tool button, a menu, a popover, an
//! alert and a tooltip. No text, no fill and no size changes
//! (measured/macos-rows.md MAC-65.2 to MAC-65.10).
//!
//! Two rules give the controls' lines: a grey fill's has 0x20 of 255 more
//! alpha than the fill, and an accent's moves each channel of the fill by
//! 0x20, down in light and up in dark; under Increase Contrast by 0xa6 both.
//! They were read with the default accent alone and are carried to the others.
//! A line stated here as a colour is the pixel read, the fill included.

use super::accents::{self, AccentPaints};
use super::contrast;
use super::{
    ContrastEdges, FieldEdge, PanelRim, SchemeColors, lay_outer_lines_over, layer_above, srgb8,
};
use crate::color::Color;
use crate::paint::Paint;
use crate::query::{Contrast, Scheme};

/// The lines over what holds the accent.
#[derive(Clone, Copy)]
struct OnAccent {
    /// What moves each channel of the fill, of 0 to 255.
    line: f32,
    /// The same over the selected segment, where the track's own line lies
    /// with it.
    segment: f32,
    /// A tool button's that is on.
    tool_button: f32,
    /// Disabled, and the line's alpha; the selected segment's.
    disabled: (f32, f32),
    segment_disabled: (f32, f32),
    /// The disabled box's that is on, which holds no accent.
    check_disabled: Color,
}

/// The panels' lines: a menu's, a popover's, an alert's and a tooltip's, read
/// with Reduce Transparency off alone.
#[derive(Clone, Copy)]
struct Panels {
    menu: PanelRim,
    popover: PanelRim,
    dialog: PanelRim,
    /// As [`SchemeColors::contrast_outer_lines`].
    outer: Option<[f32; 3]>,
    tooltip: PanelRim,
    /// As [`SchemeColors::contrast_tooltip_line`].
    tooltip_outer: f32,
}

/// The lines of one scheme at one contrast level.
#[derive(Clone, Copy)]
pub(super) struct Lines {
    edges: ContrastEdges,
    segmented: Color,
    /// The box's, off and disabled.
    check: [Color; 2],
    input: Color,
    tool_button: FieldEdge,
    /// Hovered and held, where it is another than at rest.
    tool_button_active: Option<[Color; 2]>,
    on_accent: OnAccent,
    panels: Panels,
}

impl Lines {
    /// Those of `scheme` at `contrast`.
    pub(super) fn new(scheme: Scheme, contrast: Contrast) -> &'static Self {
        match (contrast, scheme) {
            (Contrast::Normal, Scheme::Light) => &LIGHT,
            (Contrast::Normal, Scheme::Dark) => &DARK,
            (_, Scheme::Light) => &INCREASED_LIGHT,
            (_, Scheme::Dark) => &INCREASED_DARK,
        }
    }

    /// Lays them over `c`. Under a palette a field, a tool button and the
    /// panels keep its border; the panels' own lines are laid over the
    /// translucent look alone, where they were read.
    pub(super) fn lay_over(&self, c: &mut SchemeColors, palette: bool, opaque: bool) {
        c.contrast_edges = self.edges;
        c.segmented_rim = Some(FieldEdge::all(self.segmented));
        let [off, disabled] = self.check;
        c.checkbox_unchecked_border = FieldEdge::all(off);
        c.checkbox_disabled_border = FieldEdge::all(disabled);
        c.toolbar_checked_edge = Some(accents::line(c.accent, 1.0, self.on_accent.tool_button));
        if palette {
            return;
        }
        c.input_edge = FieldEdge::all(self.input);
        c.toolbar_button_edge = Some(self.tool_button);
        c.toolbar_button_active_edges = self.tool_button_active;
        if opaque {
            return;
        }
        let Panels {
            menu,
            popover,
            dialog,
            outer,
            tooltip,
            tooltip_outer,
        } = self.panels;
        c.menu_rim = menu;
        c.popover_rim = popover;
        c.dialog_rim = dialog;
        c.tooltip_rim = tooltip;
        c.contrast_outer_lines = outer.or(c.contrast_outer_lines);
        c.contrast_tooltip_line = Some(tooltip_outer);
        lay_outer_lines_over(c);
    }

    /// Gives `paints` the lines of what holds the accent, each from the fill
    /// under it.
    pub(super) fn lay_over_accent(&self, paints: &mut AccentPaints) {
        let OnAccent {
            line,
            segment,
            disabled: (disabled, disabled_alpha),
            segment_disabled: (segment_disabled, segment_disabled_alpha),
            check_disabled,
            ..
        } = self.on_accent;
        let moved = |fill: &Paint, by: f32| match fill {
            Paint::Solid(color) => Some(accents::line(*color, 1.0, by)),
            _ => None,
        };
        let faint = |fill: &Paint, by: f32, alpha: f32| {
            moved(fill, by).map(|color| color.with_alpha(alpha))
        };
        paints.edge = moved(&paints.slider, line);
        paints.button_edge = moved(&paints.button, line);
        paints.check_edge = moved(&paints.check, line);
        paints.edge_disabled = faint(&paints.toggle_disabled, disabled, disabled_alpha);
        paints.switch_edge_disabled = faint(&paints.switch_disabled, disabled, disabled_alpha);
        paints.check_edge_disabled = Some(check_disabled);
        paints.segment_edge = paints
            .segment
            .as_ref()
            .and_then(|fill| moved(fill, segment));
        paints.segment_edge_pressed = paints
            .segment_pressed
            .as_ref()
            .and_then(|fill| moved(fill, segment));
        paints.segment_edge_disabled = paints
            .segment_disabled
            .as_ref()
            .and_then(|fill| faint(fill, segment_disabled, segment_disabled_alpha));
    }
}

const fn all(rgba: u32) -> FieldEdge {
    FieldEdge::all(srgb8(rgba))
}

const fn rim(rgba: u32) -> PanelRim {
    PanelRim::Line(all(rgba))
}

const LIGHT: Lines = Lines {
    edges: ContrastEdges {
        // the push and the pop-up button's, disabled half of it (measured, measured/macos-rows.md
        // MAC-65.2); the segmented control's is the same disabled (run 53230247411,
        // `show-borders/borders/disabled/`)
        control: Some([all(0x0000_0033), all(0x0000_001a)]),
        segmented_disabled: None,
        // at the end away from the knob (measured, MAC-65.4); disabled it was not read, and is the
        // box's
        switch: Some([all(0x0000_0036), all(0x0000_001b)]),
        switch_on: None,
        switch_thumb: None,
        // the groove's empty part, disabled too; its filled part's then is #00000053 with the
        // groove's under it (measured, MAC-65.4)
        slider_track: Some(all(0x0000_0036)),
        slider_filled_disabled: Some(FieldEdge::all(layer_above(
            srgb8(0x0000_0053),
            srgb8(0x0000_0036),
        ))),
        slider_thumb: None,
        // the knob's lies outside it, and with its shadow gives the black at 0.16 to 0.26 read
        // there (derived, MAC-65.4)
        thumbs_outside: Some([srgb8(0x0000_0020); 2]),
        progress_bar: None,
        // the push and the pop-up button's; the box's is #00000048, the circle's #0000003f
        // (measured, MAC-65.7)
        held: Some(srgb8(0x0000_004a)),
        held_on_accent: Some(-32.0),
        held_in_bars: None,
    },
    segmented: srgb8(0x0000_0033),
    // the box's off (measured, measured/macos-rows.md MAC-65.2), the circle's being #00000033;
    // disabled it was read on alone, where it adds 0x0e to the fill, as it does here
    check: [srgb8(0x0000_0038), srgb8(0x0000_001b)],
    // (measured, measured/macos-rows.md MAC-65.5)
    input: srgb8(0x0000_0033),
    // (measured, measured/macos-rows.md MAC-65.6), held within 3 levels of it
    tool_button: FieldEdge {
        top: srgb8(0xcecd_ceff),
        side: srgb8(0xcbca_cbff),
        bottom: srgb8(0xcccb_ccff),
    },
    tool_button_active: None,
    on_accent: OnAccent {
        line: -32.0,
        // #003db6 over #0077f9, and held #0036a5 over #006be0 (measured, MAC-65.3, MAC-65.7)
        segment: -62.0,
        // #006dea at its sides (measured, MAC-65.6)
        tool_button: -17.0,
        // the switch's #005bd7b3 and the selected segment's #002b97d1 (measured, MAC-65.3)
        disabled: (-26.0, 179.0 / 255.0),
        segment_disabled: (-78.0, 209.0 / 255.0),
        check_disabled: srgb8(0x0000_0021),
    },
    // (measured, measured/macos-rows.md MAC-65.9); the tooltip's are those of Increase Contrast
    // alone (MAC-65.10)
    panels: Panels {
        menu: rim(0xecec_ece3),
        popover: rim(0xeeee_eee2),
        dialog: rim(0xecec_ece4),
        outer: None,
        tooltip: rim(0xf6f6_f6f7),
        tooltip_outer: 0.125,
    },
};

/// Each value from [`LIGHT`]'s row.
const DARK: Lines = Lines {
    edges: ContrastEdges {
        control: Some([all(0xffff_ff33), all(0xffff_ff1a)]),
        segmented_disabled: None,
        switch: Some([all(0xffff_ff36), all(0xffff_ff1c)]),
        switch_on: None,
        // in dark the line is the knob's own edge
        switch_thumb: Some([all(0xffff_fff7); 2]),
        slider_track: Some(all(0xffff_ff36)),
        slider_filled_disabled: Some(FieldEdge::all(layer_above(
            srgb8(0xffff_ff53),
            srgb8(0xffff_ff36),
        ))),
        slider_thumb: Some([all(0xffff_fff8); 2]),
        thumbs_outside: None,
        progress_bar: None,
        held: Some(srgb8(0xffff_ff4a)),
        held_on_accent: Some(32.0),
        held_in_bars: None,
    },
    segmented: srgb8(0xffff_ff33),
    check: [srgb8(0xffff_ff38), srgb8(0xffff_ff1c)],
    input: srgb8(0xffff_ff2b),
    // above and below, and at the sides
    tool_button: FieldEdge {
        top: srgb8(0x7e7e_7eff),
        side: srgb8(0x8484_84ff),
        bottom: srgb8(0x7e7e_7eff),
    },
    tool_button_active: None,
    on_accent: OnAccent {
        line: 32.0,
        // #40adff over #067dff, held #50b6ff over #1f8aff
        segment: 52.0,
        // #3aacf8
        tool_button: 50.0,
        // #2191ffb3, #56b9ffd1
        disabled: (20.0, 179.0 / 255.0),
        segment_disabled: (60.0, 209.0 / 255.0),
        check_disabled: srgb8(0xffff_ff22),
    },
    panels: Panels {
        menu: rim(0xc2c2_c2b8),
        popover: rim(0xa8a8_a8d0),
        dialog: rim(0xacac_accf),
        outer: None,
        tooltip: rim(0x5858_58da),
        tooltip_outer: 0.125,
    },
};

/// With Increase Contrast, whose lines are macOS 26's there but where a row is
/// named (measured, measured/macos-rows.md MAC-65.8).
const INCREASED_LIGHT: Lines = Lines {
    edges: ContrastEdges {
        segmented_disabled: None,
        switch_thumb: None,
        slider_track: Some(all(0x0000_00f0)),
        slider_filled_disabled: Some(all(0x0000_00ff)),
        slider_thumb: None,
        // the slider's black at 0.67 to 0.70 with the shadow, the switch's opaque over its track
        // (derived and measured, the same row and run 53230247411,
        // `show-borders/contrast-borders-on/specimens/`)
        thumbs_outside: Some([srgb8(0x0000_00a6), srgb8(0x0000_00ff)]),
        held_in_bars: None,
        ..contrast::TAHOE_LIGHT.contrast_edges
    },
    segmented: srgb8(0x0000_00d2),
    check: [srgb8(0x0000_00f9), srgb8(0x0000_007d)],
    input: srgb8(0x0000_00cc),
    tool_button: all(0x0d0d_0dff),
    tool_button_active: Some([srgb8(0x0d0d_0dff), srgb8(0x0000_00ff)]),
    on_accent: OnAccent {
        line: -166.0,
        // opaque black
        segment: -255.0,
        // #00079a at its sides (run 53230247411, `show-borders/contrast-borders-on/specimens/`)
        tool_button: -62.0,
        // #000044dc; the selected segment's black (the same run, `contrast-borders-on/disabled/`)
        disabled: (-120.0, 220.0 / 255.0),
        segment_disabled: (-255.0, 1.0),
        check_disabled: srgb8(0x0000_008d),
    },
    // inside macOS 26's, outside black at 0.72 at the sides, of which the shadow has its share
    // (measured and derived, MAC-65.9); outside the tooltip 0.45 and 0.46 (MAC-65.10)
    panels: Panels {
        menu: rim(0xb6b6_b6ff),
        popover: rim(0xb9b9_b9ff),
        dialog: rim(0xb6b6_b6ff),
        outer: Some([0.68, 0.68, 0.65]),
        tooltip: rim(0xf6f6_f6f7),
        tooltip_outer: 0.40,
    },
};

/// Each value from [`INCREASED_LIGHT`]'s row.
const INCREASED_DARK: Lines = Lines {
    edges: ContrastEdges {
        segmented_disabled: None,
        slider_track: Some(all(0xffff_ffe4)),
        slider_filled_disabled: Some(all(0xffff_ffff)),
        held_in_bars: None,
        ..contrast::TAHOE_DARK.contrast_edges
    },
    segmented: srgb8(0xffff_ffd3),
    check: [srgb8(0xffff_ffec), srgb8(0xffff_ff77)],
    input: srgb8(0xffff_ffbf),
    tool_button: all(0xe9e9_e9ff),
    tool_button_active: Some([srgb8(0xe9e9_e9ff), srgb8(0xffff_ffff)]),
    on_accent: OnAccent {
        line: 166.0,
        segment: 255.0,
        // #a1f8fe
        tool_button: 135.0,
        // #93daffc8
        disabled: (90.0, 200.0 / 255.0),
        segment_disabled: (255.0, 1.0),
        check_disabled: srgb8(0xffff_ff87),
    },
    panels: Panels {
        menu: rim(0xf9f9_f9ff),
        popover: rim(0xf7f7_f7ff),
        dialog: rim(0xf9f9_f9ff),
        outer: Some([0.67, 0.67, 0.575]),
        tooltip: rim(0xc8c8_c8f1),
        tooltip_outer: 0.39,
    },
};
