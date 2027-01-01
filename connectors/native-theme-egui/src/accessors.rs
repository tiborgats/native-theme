//! What spec §4.7's free accessors (the crate root's) share: egui's own text size for a
//! slot, the default button's look, the field margins and frames, and the expander's arrow.

use native_theme::{FlagFade, PartStated, ResolvedTheme, Transition, WidgetState};

use crate::convert::{
    button_padding_outside, clamp_length, finite_or, padding_with_line, to_corner_radius, to_margin,
};
use crate::fades::{FlagFades, Motion, fade};

/// egui's own size for a stock `TextStyle` slot (`egui/src/style.rs:1414-1424`); `None` only
/// for a key those five never lack.
fn stock_text_size(slot: &egui::TextStyle) -> Option<f32> {
    egui::style::default_text_styles()
        .get(slot)
        .map(|id| id.size)
}

/// Spec §8.5's rule for a size this crate hands out as a `FontId`: `scaled` when it is a positive
/// normal `f32`, else egui's own size for `slot` — and the degenerate value itself only where
/// egui's stock styles lack the slot, which they never do (nothing is invented).
pub(crate) fn text_size_or_stock(scaled: f32, slot: &egui::TextStyle) -> f32 {
    if scaled.is_normal() && scaled > 0.0 {
        scaled
    } else {
        stock_text_size(slot).unwrap_or(scaled)
    }
}

/// A dialog's default button where the theme gives it a look of its own:
/// the fill, label colour and frame to hand `Button::fill`, `RichText::color`
/// and `Button::stroke` at the call site ([`crate::default_button`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct DefaultButton {
    /// `button.body(DEFAULT).fill`.
    pub fill: egui::Color32,
    /// `button.label(DEFAULT).color`, else egui's own resting button's text colour.
    pub text: egui::Color32,
    /// `button.body(DEFAULT)`'s stroke colour at its width, each egui's own resting
    /// button's where the theme states none.
    pub stroke: egui::Stroke,
    /// The frame under the pointer and while pressed: `button.body(HOVER)`'s stroke colour
    /// and width, each by rule 0 where the theme states none.
    pub hover_stroke: egui::Stroke,
    /// The frame while it has the keyboard focus: `button.body(FOCUS_VISIBLE)`'s stroke
    /// colour and width, each by rule 0 where the theme states none.
    pub focus_stroke: egui::Stroke,
    /// The fill while pressed: `button.body(DEFAULT | PRESSED).fill` where a rule states it;
    /// `None`: hand `Button` no fill, so that egui draws the scope's pressed button.
    pub pressed_fill: Option<egui::Color32>,
    /// The label's colour while pressed: `button.label(DEFAULT | PRESSED).color` where a rule
    /// states it; `None`: the scope's pressed button's.
    pub pressed_text: Option<egui::Color32>,
}

/// What [`crate::default_button`] hands [`default_button_from`]: the default button's
/// fill, label colour, frame width and colour, and the hovered and focused frame colours and
/// widths where the theme states them.
pub(crate) struct DefaultButtonSource {
    pub fill: egui::Color32,
    pub text: egui::Color32,
    pub width: f32,
    pub frame: egui::Color32,
    pub hover: Option<egui::Color32>,
    pub focus: Option<egui::Color32>,
    pub hover_width: Option<f32>,
    pub focus_width: Option<f32>,
    pub pressed_fill: Option<egui::Color32>,
    pub pressed_text: Option<egui::Color32>,
}

/// [`DefaultButton`] from its source: a hovered or focused frame colour or width the theme
/// states none of what `unstated` gives for egui's hovered and `active` (focused) entries;
/// each width 0 where it is not finite.
pub(crate) fn default_button_from(
    src: &DefaultButtonSource,
    unstated: crate::style::states::Unstated<'_>,
) -> DefaultButton {
    let own = |e: &egui::style::WidgetVisuals| e.bg_stroke.color;
    let hover = src
        .hover
        .unwrap_or_else(|| unstated.hovered(src.frame, own));
    let focus = src.focus.unwrap_or_else(|| unstated.active(src.frame, own));
    let own_width = |e: &egui::style::WidgetVisuals| e.bg_stroke.width;
    let hover_width = src
        .hover_width
        .unwrap_or_else(|| unstated.hovered(src.width, own_width));
    let focus_width = src
        .focus_width
        .unwrap_or_else(|| unstated.active(src.width, own_width));
    let line = |width: f32, color| egui::Stroke::new(clamp_length(finite_or(width, 0.0)), color);
    DefaultButton {
        fill: src.fill,
        text: src.text,
        stroke: line(src.width, src.frame),
        hover_stroke: line(hover_width, hover),
        focus_stroke: line(focus_width, focus),
        pressed_fill: src.pressed_fill,
        pressed_text: src.pressed_text,
    }
}

// --- geometry with no Style sink ----------------------------------------------
/// The «input» cell's `spacing.button_padding` as the margin egui's own `TextEdit` frame takes
/// from it, `Margin::from(Vec2)` (`egui-0.37.0/src/theme/default_style.rs`,
/// `StyleProvider<TextEditStyle>`): the field's padding under spec §5's pair rule over the base
/// style's `button_padding`, which is the button's under the same rule over egui's own
/// `Spacing::default().button_padding` (`egui-0.37.0/src/style.rs:1568`), as the atlas writes
/// the two cells ([`convert::button_padding_outside`](crate::convert::button_padding_outside)).
fn input_cell_margin(button: &Padded, input: &Padded) -> egui::Margin {
    let base = button_padding_outside(
        egui::style::Spacing::default().button_padding,
        button.outside(),
    );
    egui::Margin::from(button_padding_outside(base, input.outside()))
}

/// A widget's padding as the field margins read it: its four sides, top, right, bottom,
/// left, each `None` where unstated, and its border's line width, `None` where the theme
/// states no stroke or one egui cannot draw as one; and where that border is a line on some
/// sides only ([`crate::edge_strokes_of`]), its width side by side, `None` on a side with no
/// line.
pub(crate) struct Padded {
    pub sides: [Option<f32>; 4],
    pub line_width: Option<f32>,
    pub edges: Option<[Option<f32>; 4]>,
}

impl Padded {
    /// The padding measured from the outside of the border
    /// ([`padding_with_line`]); a stroke the theme states none of adds no width, and neither
    /// does one on some sides only, as the atlas's cells take it.
    fn outside(&self) -> [Option<f32>; 4] {
        match self.line_width {
            Some(width) => padding_with_line(self.sides, width),
            None => padding_with_line(self.sides, 0.0),
        }
    }

    /// [`Self::outside`], but for a border on some sides only each side's own line, which the
    /// frame leaves to the caller to paint inside its margin.
    fn framed(&self) -> [Option<f32>; 4] {
        let Some([top, right, bottom, left]) = self.edges else {
            return self.outside();
        };
        let one = |side: Option<f32>, line: Option<f32>| {
            let [side, ..] = match line {
                Some(width) => padding_with_line([side, None, None, None], width),
                None => padding_with_line([side, None, None, None], 0.0),
            };
            side
        };
        let [t, r, b, l] = self.sides;
        [one(t, top), one(r, right), one(b, bottom), one(l, left)]
    }
}

/// [`crate::input_margin`] from the button's and the single-line field's paddings.
pub(crate) fn input_margin_from(button: &Padded, input: &Padded) -> egui::Margin {
    to_margin(input_cell_margin(button, input), input.framed())
}

/// `margin` with its top and bottom each raised by the same whole points, so that the two are
/// together twice `cell`, the «input» cell's `button_padding.y`, where they are less: the cell
/// raises it where the theme's padding leaves the text above the middle of the least height
/// (`style::roles`, `field_height`), which a frame handed to the field would not follow.
pub(crate) fn in_field_height(margin: egui::Margin, cell: f32) -> egui::Margin {
    let lacks = 2.0 * cell - (margin.topf() + margin.bottomf());
    let raise = (lacks / 2.0).floor().max(0.0);
    let raised = [
        Some(margin.topf() + raise),
        None,
        Some(margin.bottomf() + raise),
        None,
    ];
    to_margin(margin, raised)
}

/// [`crate::text_area_margin`] from [`crate::input_margin`] and the multi-line
/// field's padding, with its line side by side where it lies on some sides only.
pub(crate) fn text_area_margin_from(input: egui::Margin, text_area: &Padded) -> egui::Margin {
    to_margin(input, text_area.framed())
}

/// What [`crate::input_frame`] and [`crate::text_area_frame`] read: the margin
/// before the state's `expansion − stroke.width`, the focused stroke's colour where the theme
/// states one, the field's own border, where it has one, its fill in a state, whether the frame
/// strokes no side in any
/// state, and whether in the focused one, the field's line there lying on some sides only, which
/// the caller paints, and the theme with what
/// its line and fill change by: the fades the field states at its base
/// (`PartStyle::stated_fades`), or,
/// where it says nothing of them, the transition it states in the state it goes to.
pub(crate) struct FieldFrameSource<'a> {
    pub margin: egui::Margin,
    pub focus: Option<egui::Color32>,
    pub own: Option<OwnBorder>,
    pub fill: &'a dyn Fn(WidgetState) -> OwnFill,
    pub strokeless: [bool; 2],
    pub theme: &'a ResolvedTheme,
    pub fades: Option<&'a [FlagFade]>,
    pub transition: &'a dyn Fn(WidgetState) -> Option<Transition>,
}

/// A field's own border: its width in every state, its resting colour and its corner radius,
/// each `None` where the theme states none, the scope's then standing.
pub(crate) struct OwnBorder {
    pub width: Option<f32>,
    pub color: Option<egui::Color32>,
    pub radius: Option<f32>,
}

/// A field's own fill in a state it takes input in and disabled, and beside each what the scope
/// it is drawn in holds there, the text field's at rest and disabled; `None` where the theme
/// states none.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OwnFill {
    pub scope: [Option<egui::Color32>; 2],
    pub own: [Option<egui::Color32>; 2],
}

/// The fill [`field_frame`] paints a field with where its scope holds `held`: `fill`'s own in
/// place of what the theme gave the scope, by `disabled` where the scope's two states hold one
/// fill; else `held`, a fill the application gave the scope.
pub(crate) fn field_fill(held: egui::Color32, fill: &OwnFill, disabled: bool) -> egui::Color32 {
    let ([rest, off], [own, own_off]) = (fill.scope, fill.own);
    let states = match disabled {
        true => [(off, own_off), (rest, own)],
        false => [(rest, own), (off, own_off)],
    };
    states
        .into_iter()
        .find(|(scope, _)| scope.is_none_or(|scope| scope == held))
        .and_then(|(_, own)| own)
        .unwrap_or(held)
}

/// The frame [`crate::input_frame`] and [`crate::text_area_frame`] build from
/// their source.
pub(crate) fn field_frame(ui: &egui::Ui, id: egui::Id, src: &FieldFrameSource<'_>) -> egui::Frame {
    let ctx = ui.ctx();
    // This pass's interaction, before the field is added (`egui/src/context.rs:1350-1355`).
    let response = ctx.read_response(id);
    // `Response::has_focus`'s own body (`egui/src/response.rs:349-351`), whether or not a
    // response exists yet; two accessors in sequence, never one inside the other (§10.3).
    let focused = ctx.input(|i| i.focused) && ctx.memory(|m| m.has_focus(id));
    let style = ui.style();
    let widgets = &style.visuals.widgets;
    let mut state = WidgetState::NONE;
    if focused {
        state |= WidgetState::FOCUSED;
    }
    if let Some(r) = &response {
        let given = style.interact(r);
        if std::ptr::eq(given, &widgets.noninteractive) {
            state |= WidgetState::DISABLED;
        } else if std::ptr::eq(given, &widgets.active) && !focused {
            state |= WidgetState::PRESSED;
        }
        if r.hovered() || std::ptr::eq(given, &widgets.hovered) {
            state |= WidgetState::HOVER;
        }
    }
    let line = |state: WidgetState| field_line(widgets, src.focus, src.own.as_ref(), state);
    let held = style.visuals.text_edit_bg_color();
    let disabled = !ui.is_enabled() || response.is_some_and(|r| !r.enabled());
    // an enabled field that takes no input is filled as at rest
    let fill = |state: WidgetState| {
        let state = if disabled || state.contains(WidgetState::DISABLED) {
            WidgetState::NONE
        } else {
            state
        };
        field_fill(held, &(src.fill)(state), disabled)
    };
    let (stroke, fill) = if let Some(fades) = src.fades {
        let fades = FlagFades::of(ctx, (id, None), src.theme, fades, state);
        let stroke = fades.line(|state| Some(line(state)));
        let filled = fades.color(PartStated::FILL, |state| Some(fill(state)));
        (
            stroke.unwrap_or_else(|| line(state)),
            filled.unwrap_or_else(|| fill(state)),
        )
    } else {
        let motion = Motion::of(src.theme, (src.transition)(state), "");
        fade(ctx, id, (line(state), fill(state)), motion.ok().flatten())
    };
    let [strokeless, focused_strokeless] = src.strokeless;
    let stroke = if strokeless || focused && focused_strokeless {
        egui::Stroke::NONE
    } else {
        stroke
    };
    let corner_radius = field_corners(widgets, src.own.as_ref(), state);
    let state = entry_in(widgets, state);
    // egui's own frame for a mutable text, built as `StyleProvider<TextEditStyle>` builds it
    // (`egui-0.37.0/src/theme/default_style.rs`)
    egui::Frame {
        fill,
        corner_radius,
        inner_margin: src.margin,
        ..Default::default()
    }
    .apply_stroke_and_expansion_without_layout_shift(stroke, state.expansion)
}

/// The entry `Widgets::style` gives a response in `state` (`egui/src/style.rs:1273-1282`).
fn entry_in(widgets: &egui::style::Widgets, state: WidgetState) -> &egui::style::WidgetVisuals {
    if state.contains(WidgetState::DISABLED) {
        &widgets.noninteractive
    } else if state.intersects(WidgetState::PRESSED | WidgetState::FOCUSED) {
        &widgets.active
    } else if state.contains(WidgetState::HOVER) {
        &widgets.hovered
    } else {
        &widgets.inactive
    }
}

/// The line [`field_frame`] draws round a field in `state` over `widgets`, before any fade:
/// focused, `focus` at the state's own width, else the resting stroke; otherwise the state's
/// entry's; then `own`'s width in every state and its colour at rest and disabled, where it
/// states them. The install plugin's table of frames reads it too (`style::frame_paths`).
pub(crate) fn field_line(
    widgets: &egui::style::Widgets,
    focus: Option<egui::Color32>,
    own: Option<&OwnBorder>,
    state: WidgetState,
) -> egui::Stroke {
    let stroke = if state.contains(WidgetState::FOCUSED) {
        match focus {
            // at the state's own width, so the frame's total margin never changes on focus
            Some(color) => egui::Stroke::new(entry_in(widgets, state).bg_stroke.width, color),
            // the resting stroke where the soft option is `None`: the border does not change
            None => widgets.inactive.bg_stroke,
        }
    } else {
        entry_in(widgets, state).bg_stroke
    };
    let Some(own) = own else {
        return stroke;
    };
    // `own`'s width in every state, its colour at rest and disabled
    let resting = state.contains(WidgetState::DISABLED)
        || !state.intersects(WidgetState::HOVER | WidgetState::PRESSED);
    egui::Stroke::new(
        own.width
            .map_or(stroke.width, |w| clamp_length(finite_or(w, 0.0))),
        match own.color {
            Some(color) if resting && !state.contains(WidgetState::FOCUSED) => color,
            _ => stroke.color,
        },
    )
}

/// The corners [`field_frame`] rounds a field by in `state` over `widgets`: `own`'s radius over
/// the state's entry's where it states one, else the entry's.
pub(crate) fn field_corners(
    widgets: &egui::style::Widgets,
    own: Option<&OwnBorder>,
    state: WidgetState,
) -> egui::CornerRadius {
    let entry = entry_in(widgets, state);
    match own {
        Some(OwnBorder {
            radius: Some(r), ..
        }) => to_corner_radius(entry.corner_radius, *r),
        _ => entry.corner_radius,
    }
}

/// [`crate::expander_icon`]'s closure, painting in `arrow` of the header's response, or egui's
/// own arrow where it is `None` (spec §6.19: the soft option decides whether egui's own arrow
/// colour stands).
pub(crate) fn expander_icon_from(
    arrow: impl Fn(&egui::Response) -> Option<egui::Color32> + 'static,
) -> impl Fn(&mut egui::Ui, f32, &egui::Response) + 'static {
    move |ui: &mut egui::Ui, openness: f32, response: &egui::Response| match arrow(response) {
        None => egui::collapsing_header::paint_default_icon(ui, openness, response),
        Some(color) => {
            let saved = std::sync::Arc::clone(ui.style());
            let widgets = &mut ui.style_mut().visuals.widgets;
            for state in [
                &mut widgets.noninteractive,
                &mut widgets.inactive,
                &mut widgets.hovered,
                &mut widgets.active,
                &mut widgets.open,
            ] {
                state.fg_stroke.color = color;
            }
            egui::collapsing_header::paint_default_icon(ui, openness, response);
            ui.set_style(saved);
        }
    }
}
