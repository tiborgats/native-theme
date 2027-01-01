//! [`TextField`]: iced's single-line `TextInput` with the theme's text,
//! caret and selection painted over it.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced_core::alignment;
use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::text::{self, Paragraph as _, paragraph};
use iced_core::time::Instant;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Padding, Pixels, Point,
    Rectangle, Shell, Size, Theme, Vector, Widget, input_method, keyboard, mouse, window,
};
use iced_widget::text_input::{self, Status, TextInput, Value, cursor};
use native_theme::{
    CaretDirectionMark, CaretTyping, Corners, PartStated, PartStyle, ResolvedTheme, ShadowLayer,
    TextStated, TextStyle, WidgetState,
};

use super::baseline::FieldText;
use super::blink::{Blink, Typed, places_the_caret};
use super::caret_flag::{caret_flag, draw_flag};
use super::tab_moves::TabFocus;
use super::text_area::on_device_columns;
use crate::LineAlign;
use crate::fade::{PartFade, PartMoves};
use crate::focus_ring::{FocusRing, RingLook};
use crate::mapping::borders::corner_radii;
use crate::mapping::ramp::Ramp;
use crate::opacity::{Faded as _, ink};
use crate::paint::form::Form;
use crate::paint::{Look, paint_part};
use crate::styles::disabled_hint;
use crate::toolkit::styles::painted;
use crate::widgets::button::line_align_of;
use crate::{Mapped, RingHomes, Unmapped, part_ring_look, radius_of, text_color_of, to_color};

pub(crate) mod keys;

/// iced's own caret width, 1 logical pixel (iced_widget 0.14.2
/// `src/text_input.rs`, `draw`; `src/text_editor.rs`, `draw`): the width a
/// theme that leaves `caret.width` unstated is drawn with.
pub(crate) const ICED_CARET_WIDTH: f32 = 1.0;

/// iced's own field's and text editor's corner radius, 2 (iced_widget
/// 0.14.2 `src/text_input.rs` and `src/text_editor.rs`, `default`): the
/// curve a focus ring follows where the theme states none for the field.
pub(crate) const ICED_FIELD_RADIUS: f32 = 2.0;

/// How far inside the right edge iced keeps the caret when it scrolls a
/// field's text, 5 (iced_widget 0.14.2 `src/text_input.rs`,
/// `measure_cursor_and_scroll_offset`).
const ICED_CARET_MARGIN: f32 = 5.0;

/// What the field and the area paint of their text beyond iced's style:
/// the caret, its width and its blink, the selected text's colour, and the
/// selection's colours while the window is in the background.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextLook {
    /// `colors.caret`.
    pub(crate) caret: Color,
    /// `caret.width`; iced's own 1 where unstated.
    pub(crate) caret_width: f32,
    /// `caret.blink_on_ms`, `blink_off_ms`, `blink_timeout_ms`, `fade_ms`.
    pub(crate) blink: Blink,
    /// `caret.direction_mark`; iced's own caret, with no flag, where
    /// `None`.
    pub(crate) direction_mark: Option<CaretDirectionMark>,
    /// `colors.text_selection.foreground`.
    pub(crate) selected: Color,
    /// The selection's fill while the window is in the background:
    /// `colors.text_selection.unfocused_background`; the focused fill,
    /// `colors.text_selection.background`, where it is unstated, which is
    /// iced's own behaviour (iced draws one selection colour whatever the
    /// window's focus): the toolkit's own where the theme states none, rule
    /// 0 (0.8.0 spec §10). A list's selection (`colors.selection`) is not a
    /// text's.
    pub(crate) unfocused_background: Color,
    /// The selected text's colour then, the same way from
    /// `unfocused_foreground`, else `colors.text_selection.foreground`.
    pub(crate) unfocused_foreground: Color,
}

/// The [`TextLook`] of `r`.
///
/// # Errors
///
/// [`Unmapped`] at `caret.width` where the theme states a width that is not
/// positive and finite.
pub(crate) fn text_look(r: &ResolvedTheme) -> Mapped<TextLook> {
    let caret_width = match r.caret.width {
        None => ICED_CARET_WIDTH,
        Some(width) if width.is_finite() && width > 0.0 => width,
        Some(_) => return Err(Unmapped("caret.width")),
    };
    let text = &r.colors.text_selection;
    Ok(TextLook {
        caret: to_color(r.colors.caret),
        caret_width,
        blink: Blink::of(&r.caret),
        direction_mark: r.caret.direction_mark,
        selected: to_color(text.foreground),
        unfocused_background: to_color(text.unfocused_background.unwrap_or(text.background)),
        unfocused_foreground: to_color(text.unfocused_foreground.unwrap_or(text.foreground)),
    })
}

/// The focus rings a field of `part` draws, read at `FOCUSED` and at
/// `FOCUS_VISIBLE` (spec §2, `FocusIndicator`'s trigger contract), round
/// its corners at rest, iced's own where the theme states none.
pub(crate) fn field_rings(
    r: &ResolvedTheme,
    part: impl Fn(WidgetState) -> native_theme::PartStyle,
    homes: RingHomes,
) -> Mapped<(Option<RingLook>, Option<RingLook>)> {
    let radius = radius_of(&part(WidgetState::NONE)).unwrap_or(ICED_FIELD_RADIUS);
    Ok((
        part_ring_look(r, &part(WidgetState::FOCUSED), homes, radius)?,
        part_ring_look(r, &part(WidgetState::FOCUS_VISIBLE), homes, radius)?,
    ))
}

/// `tree`'s state, read through its variant: `tree::State`'s own downcasts
/// panic on a state of another type.
pub(crate) fn state_of<T: 'static>(tree: &Tree) -> Option<&T> {
    match &tree.state {
        tree::State::Some(state) => state.downcast_ref::<T>(),
        tree::State::None => None,
    }
}

/// [`state_of`], mutable.
pub(crate) fn state_mut<T: 'static>(tree: &mut Tree) -> Option<&mut T> {
    match &mut tree.state {
        tree::State::Some(state) => state.downcast_mut::<T>(),
        tree::State::None => None,
    }
}

/// What iced paints of a field's box: its fill and its line.
pub(crate) type FieldBox = (Background, Border);

/// How a field goes from one state's look to the next's, by its fades, else
/// by its transition, whose frame iced paints from a style closure: the
/// closure answers the fill and the line on their way in place of the
/// style's own ([`Self::faded`]).
pub(crate) struct FieldFades {
    moves: Option<PartMoves>,
    drawn: Rc<Cell<Option<FieldBox>>>,
}

impl FieldFades {
    /// The changes of a field, `part` its style by state, stated at `homes`.
    fn of(
        r: &ResolvedTheme,
        homes: (&'static str, &'static str),
        part: impl Fn(WidgetState) -> native_theme::PartStyle,
    ) -> Self {
        let states = [
            field_state(true, false, false),
            field_state(true, false, true),
            field_state(true, true, false),
            field_state(true, true, true),
            field_state(false, false, false),
        ];
        Self {
            moves: PartMoves::of(r, homes, states, part),
            drawn: Rc::new(Cell::new(None)),
        }
    }

    /// `input.field`'s.
    pub(crate) fn input(r: &ResolvedTheme) -> Self {
        let homes = ("input.field(NONE).transition", "input.field(NONE).fades");
        Self::of(r, homes, |state| r.input.field(state))
    }

    /// `text_area.field`'s.
    pub(crate) fn text_area(r: &ResolvedTheme) -> Self {
        let homes = (
            "text_area.field(NONE).transition",
            "text_area.field(NONE).fades",
        );
        Self::of(r, homes, |state| r.text_area.field(state))
    }

    /// The look at `state` of a field whose look at any state `look`
    /// gives, as `way` shows it.
    pub(crate) fn look(
        &self,
        way: &PartFade,
        state: WidgetState,
        look: impl Fn(WidgetState) -> Look,
    ) -> Look {
        way.look(self.moves.as_ref(), state, &look)
            .unwrap_or_else(|| look(state))
    }

    /// What a style closure answers for its fill and its line in place of
    /// `own`: those [`Self::draw`] last gave, where it gave any, at the
    /// opacity drawn at now.
    pub(crate) fn faded(&self) -> impl Fn(FieldBox) -> FieldBox + use<> {
        let drawn = Rc::clone(&self.drawn);
        move |own| {
            let (fill, line) = drawn.get().unwrap_or(own);
            let line = Border {
                color: ink(line.color),
                ..line
            };
            (fill.faded(), line)
        }
    }

    /// The frame at `now` of a field at `state`, `way` taken on, asking for
    /// the next one while it runs.
    pub(crate) fn frame<Message>(
        &self,
        way: &mut PartFade,
        state: WidgetState,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        if way.frame(self.moves.as_ref(), state, now) {
            shell.request_redraw();
        }
    }

    /// Gives the closure the fill and the line of a field at `state`,
    /// `own` giving the style's at any state.
    pub(crate) fn draw(
        &self,
        way: &PartFade,
        state: WidgetState,
        own: impl Fn(WidgetState) -> FieldBox,
    ) {
        self.drawn.set(self.moves.as_ref().map(|_| {
            let look = self.look(way, state, |x| {
                let (fill, line) = own(x);
                Look::of_style(Some(fill), line, Arc::from([]), crate::LineAlign::Inside)
            });
            let fill = look.background().unwrap_or_else(|| own(state).0);
            (fill, look.border())
        }));
    }

    /// Gives the closure a field with no fill and no line: the widget has
    /// drawn them under iced's.
    pub(crate) fn drawn_under(&self) {
        let none = Background::Color(Color::TRANSPARENT);
        self.drawn.set(Some((none, Border::default())));
    }
}

/// The line of a field's text, `input.text(NONE)`'s, as the theme `r`
/// states it, or its size times the theme's line height multiplier; `None`
/// where the theme states no size for it.
pub(crate) fn theme_text_line(r: &ResolvedTheme) -> Option<f32> {
    let label = r.input.text(WidgetState::NONE);
    if !label.stated.contains(TextStated::SIZE_PX) {
        return None;
    }
    Some(crate::stated_line(&label).unwrap_or(label.size_px * r.typography.line_height_multiplier))
}

/// The state of a field enabled or not, holding the focus or not, the
/// pointer over it or not.
pub(crate) fn field_state(enabled: bool, focused: bool, over: bool) -> WidgetState {
    if !enabled {
        return WidgetState::DISABLED;
    }
    let mut state = WidgetState::NONE;
    if focused {
        state |= WidgetState::FOCUSED;
    }
    if over {
        state |= WidgetState::HOVER;
    }
    state
}

/// The status iced's field is drawn in at `state`.
pub(crate) fn field_status(state: WidgetState) -> Status {
    let is_hovered = state.contains(WidgetState::HOVER);
    if state.contains(WidgetState::DISABLED) {
        Status::Disabled
    } else if state.contains(WidgetState::FOCUSED) {
        Status::Focused { is_hovered }
    } else if is_hovered {
        Status::Hovered
    } else {
        Status::Active
    }
}

/// A style function of iced's field.
type StyleFn<'a> = Rc<dyn Fn(&Theme, Status) -> text_input::Style + 'a>;

/// What of a field's frame at one state no style of iced's holds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BoxLine {
    /// Where the field's line lies.
    align: LineAlign,
    /// Its centre's inset where the part states it.
    inset: Option<f32>,
    /// The form of its line and corners.
    form: Form,
    /// Whether its fill is a gradient.
    ramped: bool,
    shadows: Arc<[ShadowLayer]>,
}

impl BoxLine {
    /// That of `field`, the part at `home`.
    fn of(field: &native_theme::PartStyle, home: &'static str) -> Mapped<Self> {
        Ok(Self {
            align: line_align_of(field, home)?,
            inset: crate::paint::stroke_inset_of(field, home)?,
            form: Form::of(field),
            ramped: Ramp::of(&field.fill).is_some(),
            shadows: crate::paint::shadows_of(field, home)?,
        })
    }

    /// Whether iced's fill and border draw the whole frame, but for where a
    /// fill ends under an opaque line.
    fn is_iceds(&self) -> bool {
        self.form.is_plain() && !self.ramped && self.shadows.is_empty()
    }

    /// This frame, a disabled field's, its line and its shadows at the
    /// field's `opacity` where they are `rest`'s, the enabled one's.
    fn dimmed(mut self, rest: &Self, opacity: Option<f32>) -> Self {
        self.form = self.form.dimmed(&rest.form, opacity);
        if let Some(opacity) = opacity.filter(|o| o.is_finite() && *o < 1.0)
            && self.shadows == rest.shadows
        {
            self.shadows = (rest.shadows.iter())
                .map(|layer| {
                    let mut layer = *layer;
                    layer.color.a *= opacity;
                    layer
                })
                .collect();
        }
        self
    }
}

/// The states iced paints a field at ([`field_status`]), each with where
/// the theme states its line.
const BOX_STATES: [(WidgetState, &str); 5] = [
    (WidgetState::NONE, "input.field(NONE).stroke"),
    (WidgetState::HOVER, "input.field(HOVER).stroke"),
    (WidgetState::FOCUSED, "input.field(FOCUSED).stroke"),
    (
        WidgetState::FOCUSED.union(WidgetState::HOVER),
        "input.field(FOCUSED | HOVER).stroke",
    ),
    (WidgetState::DISABLED, "input.field(DISABLED).stroke"),
];

/// [`BOX_STATES`] of a multi-line field.
const AREA_STATES: [(WidgetState, &str); 5] = [
    (WidgetState::NONE, "text_area.field(NONE).stroke"),
    (WidgetState::HOVER, "text_area.field(HOVER).stroke"),
    (WidgetState::FOCUSED, "text_area.field(FOCUSED).stroke"),
    (
        WidgetState::FOCUSED.union(WidgetState::HOVER),
        "text_area.field(FOCUSED | HOVER).stroke",
    ),
    (WidgetState::DISABLED, "text_area.field(DISABLED).stroke"),
];

/// `part` with `corners` in place of its own where given, which the theme
/// states at the home beside them.
pub(crate) fn with_corners(
    mut part: PartStyle,
    corners: Option<(Corners, &'static str)>,
) -> PartStyle {
    if let Some((corners, _)) = corners {
        part.corners = corners;
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// What [`frame_lines`] gives of `text_area.field`, where iced's editor
/// cannot draw the frame by itself at some state: a side of its own, the
/// continuous corner or a shadow; else `None`.
///
/// # Errors
///
/// As [`frame_lines`].
pub(crate) fn area_lines(r: &ResolvedTheme) -> Mapped<Option<[BoxLine; 5]>> {
    let a = &r.text_area;
    let lines = frame_lines(|state| a.field(state), a.disabled_opacity, AREA_STATES)?;
    Ok((!lines.iter().all(BoxLine::is_iceds)).then_some(lines))
}

/// Where the line of a field whose part in a state is `field`'s lies at each
/// of `states`, which says where the field's fill ends under an opaque one:
/// kde-breeze's at the pen's centre line (kde-more.md K215), and how far
/// inside the edge that centre lies where the part states it
/// (`PartStyle::stroke_inset`: probe FP's 0.5005); its [`Form`], the line
/// under WinUI's focused field among it; and its shadows; a disabled field's
/// at `opacity`.
///
/// # Errors
///
/// [`Unmapped`] where the theme states an alignment iced has no form for,
/// an inset core refuses or a shadow the painter cannot draw.
fn frame_lines(
    field: impl Fn(WidgetState) -> PartStyle,
    opacity: Option<f32>,
    states: [(WidgetState, &'static str); 5],
) -> Mapped<[BoxLine; 5]> {
    let [rest, hover, focus, both, disabled] =
        states.map(|(state, home)| BoxLine::of(&field(state), home));
    let rest = rest?;
    let disabled = disabled?.dimmed(&rest, opacity);
    Ok([rest, hover?, focus?, both?, disabled])
}

/// A field's fill and line at `state` in `theme`: `style`'s, by the fades'
/// progress in `progress`, the fill ending under an opaque line where
/// `aligns` ([`frame_lines`]) lay the line at that state.
pub(crate) fn box_look(
    style: &StyleFn<'_>,
    fades: &FieldFades,
    aligns: &[BoxLine; 5],
    theme: &Theme,
    progress: &PartFade,
    state: WidgetState,
) -> Look {
    frame_look(fades, aligns, progress, state, |x| {
        let own = style(theme, field_status(x));
        (own.background, own.border)
    })
}

/// [`box_look`] of a field whose style gives `own` at any state.
pub(crate) fn frame_look(
    fades: &FieldFades,
    lines: &[BoxLine; 5],
    progress: &PartFade,
    state: WidgetState,
    own: impl Fn(WidgetState) -> FieldBox,
) -> Look {
    fades.look(progress, state, |x| {
        let (background, border) = own(x);
        let line = box_align(lines, x);
        let fill = painted(Some(background));
        Look::of_style(
            Some(background),
            border,
            Arc::clone(&line.shadows),
            line.align,
        )
        .with_inset(line.inset)
        .with_form(&line.form, fill)
    })
}

/// Of `aligns` ([`frame_lines`]), the one at `state`.
fn box_align(aligns: &[BoxLine; 5], state: WidgetState) -> &BoxLine {
    let [rest, hover, focus, both, disabled] = aligns;
    match field_status(state) {
        Status::Active => rest,
        Status::Hovered => hover,
        Status::Focused { is_hovered: false } => focus,
        Status::Focused { is_hovered: true } => both,
        Status::Disabled => disabled,
    }
}

/// The message of a change of a field's text.
type OnInput<'a, Message> = Rc<dyn Fn(String) -> Message + 'a>;

/// iced's field showing `value`, and `placeholder` while it is empty, in
/// `style` with its fill, line, value, placeholder and selection
/// transparent, as the field paints them.
fn input_of_style<'a, Message, Renderer>(
    placeholder: &str,
    value: &str,
    style: &StyleFn<'a>,
) -> TextInput<'a, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer,
{
    let inner = Rc::clone(style);
    TextInput::new(placeholder, value).style(move |theme, status| {
        let own = inner(theme, status);
        text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border {
                color: Color::TRANSPARENT,
                ..own.border
            },
            icon: ink(own.icon),
            placeholder: Color::TRANSPARENT,
            value: Color::TRANSPARENT,
            selection: Color::TRANSPARENT,
        }
    })
}

/// A single-line text field in the theme's look: iced's `TextInput`, which
/// keeps the editing, the pointer, the clipboard and the input method, with
/// the theme's text, caret and selection painted over it.
///
/// iced paints a field's caret in the text's colour, 1 px wide, blinking
/// 500 ms on and off, and the selected text in the text's colour too. This
/// field hands iced a style with a transparent value, placeholder and
/// selection and paints them itself, where iced places and scrolls them, the
/// text and the placeholder on the row of pixels `input.text_box_height` and
/// each's `centre_baseline` put their baselines on (where the theme states
/// them, the field's text is as large as the theme's and
/// [`crate::window_scale`] states the window's scale): the text in the field
/// style's value colour ([`crate::styles::text_input`]), the selected
/// run in `colors.text_selection.foreground` over
/// `colors.text_selection.background` (the run drawn apart from the rest,
/// so no dark edge of the unselected glyphs shows round the light ones), and
/// the caret `caret.width` wide (iced's 1 where unstated) in `colors.caret`,
/// both as high as the text's line to the nearest device pixel, whatever
/// the field's least height, and on whole device pixels as the caret is across,
/// blinking by `caret.blink_on_ms` and `blink_off_ms` (iced's 500 ms each
/// where unstated) from the last change of text, cursor or focus, steady
/// where `blink_off_ms` is 0, and shown for good once `blink_timeout_ms`
/// has passed, as GTK keeps it; it fades out over the last `caret.fade_ms`
/// of the time it shows and in over the last of the time it hides, where the
/// theme states that and both times. Where the theme states `input.caret_typing`
/// (kde-breeze's `SolidUntilRelease`, K806, K954, K955), typing holds the
/// caret as it states: the blink starting again, shown, at each key's
/// press, a repeat's too, and at each release, a modifier's press leaving
/// its phase; or shown at a press, the blink keeping its phase
/// (`ShownAtPress`, K807); or as GTK's entry does (`Unaffected`, GN-86): a
/// letter leaves the blink and its end as they are, an arrow starts it
/// again, the next fade a whole cycle less one fade after the key, and a
/// press of the pointer leaves the phase and puts the end off. The field has no read-only state: iced's
/// `TextInput` has none, and one with no [`Self::on_input`] is disabled and
/// takes no focus, so `caret.shown_in_read_only` reaches no field of this
/// crate's. While the window is in the background a
/// selection keeps its place, in `colors.text_selection.unfocused_background`
/// and `unfocused_foreground` (the focused selection's, each, where the
/// theme leaves them unstated, as iced draws it), and no caret shows. The theme's focus ring is
/// drawn round the field while it holds the focus, as
/// [`crate::focus_rings_with`] draws it, so it needs no ring round it.
/// Where the theme states `input.interaction` `QLineEdit`, the focus that
/// Tab or Shift+Tab gives the field ([`super::focus_next_by_tab`] and
/// [`super::focus_previous_by_tab`], which the application runs for the
/// keys), the wrap-round from the last widget to the first and back too,
/// selects all its text, as Qt's line edit (K957, K1157); a move that
/// lands on the field already focused changes nothing (K1163). Any other way in
/// (iced's own `focus_next`, a focus by code, a press), and under any other
/// theme, the caret stands at the end, as iced puts it.
///
/// Requires the `widgets` feature (on by default).
pub struct TextField<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    input: TextInput<'a, Message, Theme, Renderer>,
    placeholder: String,
    value: Value,
    secure: bool,
    width: Option<Length>,
    id: Option<widget::Id>,
    padding: Option<Padding>,
    font: Option<Renderer::Font>,
    size: Option<Pixels>,
    line_height: text::LineHeight,
    /// The theme's line of a field's text ([`theme_text_line`]) as a part of
    /// the text's size: as high as the caret and the selection are where the
    /// line the field lays the text on is higher; that line where `None`.
    own_line: Option<f32>,
    align_x: alignment::Horizontal,
    /// [`Self::on_input`]'s; a field without one is disabled.
    on_input: Option<OnInput<'a, Message>>,
    on_submit: Option<Message>,
    style: StyleFn<'a>,
    fades: Box<FieldFades>,
    /// Where the field's line lies at each state iced paints it at, and
    /// its centre's inset where the part states it, and its form.
    aligns: Box<[BoxLine; 5]>,
    look: Box<TextLook>,
    /// Where the text and the placeholder stand, where the theme says.
    place: Option<FieldText>,
    ring: Option<RingLook>,
    key_ring: Option<RingLook>,
    /// `input.interaction`, whose keys [`keys`] has where they are not
    /// iced's.
    rule: Option<native_theme::InputInteraction>,
    /// `input.interaction` `QLineEdit`: Enter submits as Qt's line edit's
    /// (K234, K585, K586); else iced's field takes it.
    qt_keys: bool,
    /// `input.caret_typing`; iced's own where `None`.
    typing: Option<CaretTyping>,
}

impl<'a, Message, Renderer> TextField<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + 'a,
{
    /// A field showing `value`, and `placeholder` while `value` is empty,
    /// in the theme `r`'s field ([`crate::styles::text_input`]), text,
    /// caret, selection and focus ring (`input.field`'s own where the theme
    /// states one, else `focus_ring`). Disabled until [`Self::on_input`].
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme states the field, its caret width or
    /// its focus ring in a form iced cannot draw.
    pub fn new(r: &ResolvedTheme, placeholder: &str, value: &str) -> Mapped<Self> {
        Self::cornered(r, placeholder, value, |_| None)
    }

    /// [`Self::new`] of a field with the corners `corners` gives in a state,
    /// `input.field`'s where it gives none.
    pub(crate) fn cornered(
        r: &ResolvedTheme,
        placeholder: &str,
        value: &str,
        corners: impl Fn(WidgetState) -> Option<(Corners, &'static str)>,
    ) -> Mapped<Self> {
        let own = crate::styles::text_input(r)?;
        let style: StyleFn<'a> = match corners(WidgetState::NONE) {
            None => Rc::new(own),
            Some((corners, home)) => {
                let radius = corner_radii(&corners, home)?;
                Rc::new(move |theme: &Theme, status| {
                    let own = own(theme, status);
                    text_input::Style {
                        border: Border {
                            radius,
                            ..own.border
                        },
                        ..own
                    }
                })
            }
        };
        let field = |state| with_corners(r.input.field(state), corners(state));
        let (ring, key_ring) = field_rings(r, field, RingHomes::INPUT)?;
        let fades = Box::new(FieldFades::input(r));
        Ok(Self {
            input: input_of_style(placeholder, value, &style),
            aligns: Box::new(frame_lines(field, r.input.disabled_opacity, BOX_STATES)?),
            placeholder: placeholder.to_owned(),
            value: Value::new(value),
            secure: false,
            width: None,
            id: None,
            padding: None,
            font: None,
            size: None,
            line_height: text::LineHeight::default(),
            own_line: theme_text_line(r).map(|line| line / r.input.text(WidgetState::NONE).size_px),
            align_x: alignment::Horizontal::Left,
            on_input: None,
            on_submit: None,
            style,
            fades,
            look: Box::new(text_look(r)?),
            place: FieldText::of(r),
            ring,
            key_ring,
            rule: r.input.interaction,
            qt_keys: matches!(
                r.input.interaction,
                Some(native_theme::InputInteraction::QLineEdit)
            ),
            typing: r.input.caret_typing,
        })
    }

    /// This field with `placeholder` in place of its own.
    pub(crate) fn with_placeholder(mut self, placeholder: &str) -> Self {
        placeholder.clone_into(&mut self.placeholder);
        self.remake();
        self
    }

    /// The placeholder's colour the field's style gives at rest.
    #[cfg(test)]
    pub(crate) fn placeholder_ink(&self) -> iced_core::Color {
        (self.style)(&Theme::Light, Status::Active).placeholder
    }

    /// This field with its placeholder in `placeholder`'s colour by state,
    /// dimmed in a disabled field ([`disabled_hint`]), where it states one at
    /// rest, in place of `input.placeholder`'s.
    pub(crate) fn placeholder_in(
        mut self,
        r: &ResolvedTheme,
        placeholder: impl Fn(WidgetState) -> TextStyle,
    ) -> Self {
        if let Some(rest) = text_color_of(&placeholder(WidgetState::NONE)) {
            let hint = disabled_hint(r, placeholder);
            let style = Rc::clone(&self.style);
            self.style = Rc::new(move |theme, status| text_input::Style {
                placeholder: match status {
                    Status::Disabled => hint.over(rest),
                    _ => rest,
                },
                ..style(theme, status)
            });
            self.remake();
        }
        self
    }

    /// This field with its text padded by `padding`, in the size the theme
    /// `r` states for a field's text and on a line as high as the theme
    /// states it, or as `input.field`'s least height leaves; the renderer's
    /// size and iced's line where the theme states no size.
    pub(crate) fn in_theme_text(self, r: &ResolvedTheme, padding: Padding) -> Self {
        let field = self.padding(padding);
        let label = r.input.text(WidgetState::NONE);
        let Some(own) = theme_text_line(r) else {
            return field;
        };
        let line = match r.input.field(WidgetState::NONE).min_size {
            [_, Some(min)] => own.max(min - padding.top - padding.bottom),
            [_, None] => own,
        };
        field
            .size(Pixels(label.size_px))
            .line_height(text::LineHeight::Absolute(Pixels(line)))
    }

    /// The field's text.
    pub(crate) fn value(&self) -> &Value {
        &self.value
    }

    /// Shows `value` in place of its own; the caret and the selection, the
    /// tree's, stay. It is laid out at the next layout.
    pub(crate) fn set_value(&mut self, value: &str) {
        self.value = Value::new(value);
        self.remake();
    }

    /// iced's field made again with the settings of this one: it takes its
    /// placeholder and its value only when it is made.
    fn remake(&mut self) {
        let value = self.value.to_string();
        let mut input = input_of_style(&self.placeholder, &value, &self.style)
            .secure(self.secure)
            .line_height(self.line_height)
            .align_x(self.align_x);
        if let Some(width) = self.width {
            input = input.width(width);
        }
        if let Some(id) = &self.id {
            input = input.id(id.clone());
        }
        if let Some(padding) = self.padding {
            input = input.padding(padding);
        }
        if let Some(font) = self.font {
            input = input.font(font);
        }
        if let Some(size) = self.size {
            input = input.size(size);
        }
        if let Some(on_input) = &self.on_input {
            let on_input = Rc::clone(on_input);
            input = input.on_input(move |text| on_input(text));
        }
        if let Some(on_submit) = &self.on_submit {
            input = input.on_submit(on_submit.clone());
        }
        self.input = input;
    }

    /// The focus rings round this field, for any focus and for one that
    /// followed a key ([`field_rings`]).
    pub(crate) fn rings(&self) -> (Option<RingLook>, Option<RingLook>) {
        (self.ring, self.key_ring)
    }

    /// This field with `rings` round it in place of the field's own: for
    /// any focus and for one that followed a key.
    #[must_use]
    pub(crate) fn with_rings(mut self, rings: (Option<RingLook>, Option<RingLook>)) -> Self {
        (self.ring, self.key_ring) = rings;
        self
    }

    /// The text's colour at rest, or disabled, as the field's style gives
    /// it.
    pub(crate) fn text_color(&self, theme: &Theme) -> Color {
        let status = if self.on_input.is_some() {
            Status::Active
        } else {
            Status::Disabled
        };
        (self.style)(theme, status).value
    }

    /// The message a change of the text sends; a field without one is
    /// disabled (iced's `TextInput::on_input`).
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        let on_input: OnInput<'a, Message> = Rc::new(on_input);
        let inner = Rc::clone(&on_input);
        self.input = self.input.on_input(move |text| inner(text));
        self.on_input = Some(on_input);
        self
    }

    /// The message Enter sends while the field holds the focus: where the
    /// theme states `input.interaction` `QLineEdit`, Enter and Shift+Enter
    /// send it and pass the key on, Ctrl with the keypad's Enter sends it
    /// too, and Ctrl+Return neither sends it nor is kept (K234, K585,
    /// K586); else iced's `TextInput`'s rule.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.input = self.input.on_submit(message.clone());
        self.on_submit = Some(message);
        self
    }

    /// Whether the field hides its text, as a password field does.
    #[must_use]
    pub fn secure(mut self, secure: bool) -> Self {
        self.input = self.input.secure(secure);
        self.secure = secure;
        self
    }

    /// The field's width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        let width = width.into();
        self.input = self.input.width(width);
        self.width = Some(width);
        self
    }

    /// The field's id, by which iced's focus and text operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        let id = id.into();
        self.input = self.input.id(id.clone());
        self.id = Some(id);
        self
    }

    /// The room between the field's edge and its text.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        let padding = padding.into();
        self.input = self.input.padding(padding);
        self.padding = Some(padding);
        self
    }

    /// The text's font; the renderer's default where unset.
    #[must_use]
    pub fn font(mut self, font: Renderer::Font) -> Self {
        self.input = self.input.font(font);
        self.font = Some(font);
        self
    }

    /// The text's size; the renderer's default where unset.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        let size = size.into();
        self.input = self.input.size(size);
        self.size = Some(size);
        self
    }

    /// The text's line height, which is the height of the field's text box.
    #[must_use]
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        let line_height = line_height.into();
        self.input = self.input.line_height(line_height);
        self.line_height = line_height;
        self
    }

    /// Where the text lies in the field while it fits.
    #[must_use]
    pub fn align_x(mut self, align_x: impl Into<alignment::Horizontal>) -> Self {
        let align_x = align_x.into();
        self.input = self.input.align_x(align_x);
        self.align_x = align_x;
        self
    }
}

impl<Message, Renderer> TextField<'_, Message, Renderer>
where
    Renderer: text::Renderer,
{
    /// The top and the height of the caret and the selection in the text box
    /// `bounds`, on whole device pixels of the window at the scale
    /// [`crate::window_scale`] states (1 where it states none): as many of
    /// them as the text's own line ([`Self::own_line`]), no higher than the
    /// box, is nearest to, in the box's middle, an odd one left over below
    /// them, and none above the box's first.
    fn text_rows(&self, renderer: &Renderer, bounds: Rectangle) -> (f32, f32) {
        use crate::scale::WHOLE;
        let size = self.size.unwrap_or_else(|| renderer.default_size()).0;
        let own = (self.own_line.map(|line| line * size))
            .filter(|own| *own > 0.0 && *own < bounds.height)
            .unwrap_or(bounds.height);
        let (scale, scrolled) = (crate::scale::current(), crate::scale::scrolled());
        let rows = (own * scale + WHOLE).round().max(1.0);
        let device = |y: f32| (y - scrolled) * scale + WHOLE;
        let first = (device(bounds.center_y()) - rows / 2.0).floor();
        let first = first.max(device(bounds.y).floor());
        (first / scale + scrolled, rows / scale)
    }

    /// The text iced lays out and draws: the value, its secure form where
    /// the field hides it.
    fn shown(&self) -> Value {
        if self.secure {
            self.value.secure()
        } else {
            self.value.clone()
        }
    }
}

/// The field's own state: the text as iced lays it out, to paint and
/// measure, the window's focus and the caret's clock.
struct State<P: text::Paragraph> {
    /// The value (its secure form where the field hides it), shaped as
    /// iced shapes it (iced_widget 0.14.2 `src/text_input.rs`, `layout`).
    value: paragraph::Plain<P>,
    /// The placeholder, the same way; iced aligns an empty field's caret by
    /// it.
    placeholder: paragraph::Plain<P>,
    /// Whether the window holds the OS's focus, as iced's field takes it:
    /// from `window::Event::Focused` and `Unfocused`, and held anew each
    /// time the field gains the focus (`text_input::State::focus`).
    window: bool,
    /// The last change of text, cursor or focus, where the blink starts.
    changed: Instant,
    /// What typing did to the caret since (`input.caret_typing`).
    typed: Typed,
    /// Whether a key's press that left the clock running published a
    /// change, whose text the next layout takes in without restarting it.
    typed_change: bool,
    /// The frame's time, from the last `window::Event::RedrawRequested`.
    now: Instant,
    /// The field's focus and cursor as last seen.
    seen: (bool, cursor::Cursor),
    /// The field's state at the last redraw request, as iced keeps its own
    /// status.
    shown: Option<WidgetState>,
    /// Whether the input method holds text not yet entered, during which
    /// iced shows no placeholder (iced_widget 0.14.2 `src/text_input.rs`,
    /// `draw`).
    composing: bool,
    /// The line's fades.
    fades: PartFade,
}

impl<P: text::Paragraph> State<P> {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            value: paragraph::Plain::default(),
            placeholder: paragraph::Plain::default(),
            window: true,
            changed: now,
            typed: Typed::default(),
            typed_change: false,
            now,
            seen: (false, cursor::Cursor::default()),
            shown: None,
            composing: false,
            fades: PartFade::default(),
        }
    }

    /// Takes in the focus and cursor `input` iced's field holds now: a
    /// change of either, or `changed`, a change iced published, restarts
    /// the blink, and a field gaining the focus holds the window's, as
    /// iced's does. Where `typed`, a key's press or a click that leaves the
    /// clock running or started it itself made the change, only a change of
    /// focus restarts it.
    fn observe(&mut self, input: Option<(bool, cursor::Cursor)>, changed: bool, typed: bool) {
        let seen = input.unwrap_or((false, cursor::Cursor::default()));
        if seen.0 && !self.seen.0 {
            self.window = true;
        }
        if !seen.0 {
            self.typed.clear();
        }
        if seen.0 != self.seen.0 || (!typed && (changed || seen != self.seen)) {
            self.changed = Instant::now();
            self.typed.clear();
        } else if typed && changed {
            self.typed_change = true;
        }
        self.seen = seen;
    }

    /// The opacity the blink gives the caret at the frame's time.
    fn caret_opacity(&self, blink: Blink) -> f32 {
        blink.opacity_at(self.changed, self.typed, self.now)
    }
}

/// What a field hands an operation after its focus (`Operation::custom`):
/// iced's focus moves the caret to the text's end, and no operation of
/// iced's reads where it was ([`super::Dialog`]).
pub(crate) struct CaretPlace {
    /// The caret or the selection, inside the field's value.
    pub(crate) now: cursor::State,
    /// Set by the operation to the one the field takes.
    pub(crate) set: Option<cursor::State>,
}

/// What iced's field is handed for the press of `key` with `modifiers`
/// held, where it is Ctrl+Insert, Shift+Insert or Shift+Delete, which Qt's
/// line edit takes as copy, paste and cut, as Ctrl+C, Ctrl+V and Ctrl+X
/// (kde-more.md K1171): iced's field takes those three by their letters
/// with the platform's command key (`Modifiers::command`, Control but on
/// macOS, where it is the Logo key) as it last saw the modifiers
/// (iced_widget 0.14.2 `src/text_input.rs`, `update`), so it is handed
/// that key, the letter, and the modifiers as they are (review 63 minor 2).
/// Shift+Delete with nothing selected (`selected` false) hands it nothing,
/// as Qt's deletes no character there and iced's Delete would; the key is
/// taken, as the text area's binding takes it (review 63 minor 1). `None`
/// for any other key.
fn clipboard_keys(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    selected: bool,
) -> Option<Vec<Event>> {
    use keyboard::key::Named;
    let letter = match (key.as_ref(), modifiers) {
        (keyboard::Key::Named(Named::Insert), keyboard::Modifiers::CTRL) => "c",
        (keyboard::Key::Named(Named::Insert), keyboard::Modifiers::SHIFT) => "v",
        (keyboard::Key::Named(Named::Delete), keyboard::Modifiers::SHIFT) if selected => "x",
        (keyboard::Key::Named(Named::Delete), keyboard::Modifiers::SHIFT) => {
            return Some(Vec::new());
        }
        _ => return None,
    };
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let letter = keyboard::Key::Character(letter.into());
    Some(vec![
        held(keyboard::Modifiers::COMMAND),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: letter.clone(),
            modified_key: letter,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::COMMAND,
            text: None,
            repeat: false,
        }),
        held(modifiers),
    ])
}

/// The focus and cursor of iced's field in its tree, the first child of
/// the field's.
pub(crate) fn input_of<P: text::Paragraph + 'static>(
    tree: &Tree,
) -> Option<(bool, cursor::Cursor)> {
    let input = tree
        .children
        .first()
        .and_then(state_of::<text_input::State<P>>)?;
    Some((input.is_focused(), input.cursor()))
}

/// The position of the caret before grapheme `index` in `paragraph`, from
/// its start, and the scroll that keeps it in a text box of `width`: iced's
/// own measure (iced_widget 0.14.2 `src/text_input.rs`,
/// `measure_cursor_and_scroll_offset`).
fn caret_and_scroll(paragraph: &impl text::Paragraph, width: f32, index: usize) -> (f32, f32) {
    let x = paragraph
        .grapheme_position(0, index)
        .unwrap_or(Point::ORIGIN)
        .x;
    (x, (x + ICED_CARET_MARGIN - width).max(0.0))
}

/// Where text `min_width` wide starts in a text box `width` wide, aligned
/// `align`: iced's own (iced_widget 0.14.2 `src/text_input.rs`,
/// `alignment_offset`); at the start where it does not fit.
fn alignment_offset(width: f32, min_width: f32, align: alignment::Horizontal) -> f32 {
    if min_width > width {
        0.0
    } else {
        match align {
            alignment::Horizontal::Left => 0.0,
            alignment::Horizontal::Center => (width - min_width) / 2.0,
            alignment::Horizontal::Right => width - min_width,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for TextField<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph>::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.input as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        let input: &dyn Widget<Message, Theme, Renderer> = &self.input;
        tree.diff_children(&[input]);
    }

    fn size(&self) -> Size<Length> {
        Widget::size(&self.input)
    }

    fn size_hint(&self) -> Size<Length> {
        Widget::size_hint(&self.input)
    }

    /// iced's field, then the text shaped as iced shapes it, in the text
    /// box iced placed (iced_widget 0.14.2 `src/text_input.rs`, `layout`).
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let node = Widget::layout(&mut self.input, child, renderer, limits);
        let Some(height) = node.children().first().map(|text| text.bounds().height) else {
            return node;
        };
        let shown = self.shown().to_string();
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
            let placeholder = text::Text {
                content: self.placeholder.as_str(),
                bounds: Size::new(f32::INFINITY, height),
                size: self.size.unwrap_or_else(|| renderer.default_size()),
                line_height: self.line_height,
                font: self.font.unwrap_or_else(|| renderer.default_font()),
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::default(),
            };
            let _ = state.placeholder.update(placeholder);
            let typed = std::mem::take(&mut state.typed_change);
            if state.value.content() != shown && !typed {
                state.changed = Instant::now();
                state.typed.clear();
            }
            let _ = state.value.update(text::Text {
                content: shown.as_str(),
                ..placeholder
            });
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        if self.on_input.is_none() {
            let mut disabled = super::mnemonic::Disabled(self.id.clone());
            operation.custom(self.id.as_ref(), layout.bounds(), &mut disabled);
        }
        Widget::operate(&mut self.input, child, layout, renderer, operation);
        if let Some(input) = state_mut::<text_input::State<Renderer::Paragraph>>(child) {
            // Tab and Shift+Tab into the field select all its text (K957,
            // K1157), where the theme states `input.interaction`
            // `QLineEdit`: the focus that `focus_next_by_tab` or
            // `focus_previous_by_tab` has just given it. iced's field puts
            // the caret at the end, and keeps it there for any other way in.
            if self.qt_keys {
                let mut tab = TabFocus(None);
                operation.custom(None, layout.bounds(), &mut tab);
                if tab.0.is_some() && input.is_focused() {
                    input.select_all();
                }
            }
            let mut place = CaretPlace {
                now: input.cursor().state(&self.value),
                set: None,
            };
            operation.custom(None, layout.bounds(), &mut place);
            match place.set {
                Some(cursor::State::Index(at)) => input.move_cursor_to(at),
                Some(cursor::State::Selection { start, end }) => input.select_range(start, end),
                None => {}
            }
        }
        let input = input_of::<Renderer::Paragraph>(tree);
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
            state.observe(input, false, false);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window_event) = event
            && let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
        {
            match window_event {
                window::Event::Focused => state.window = true,
                // A key held as the window loses the focus sends no release
                // to the field.
                window::Event::Unfocused => {
                    state.window = false;
                    state.typed.clear();
                }
                window::Event::RedrawRequested(now) => state.now = *now,
                _ => {}
            }
        }
        // A key the focused field receives, as `input.caret_typing` states
        // it, before the field takes it or passes it on.
        let typed = if let Event::Keyboard(key) = event
            && self.typing.is_some()
            && input_of::<Renderer::Paragraph>(tree).is_some_and(|(focused, _)| focused)
            && let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
        {
            let now = Instant::now();
            let (blink, typed) = (self.look.blink, &mut state.typed);
            state.changed = blink.key(state.changed, typed, self.typing, key, now);
            shell.request_redraw();
            matches!(key, keyboard::Event::KeyPressed { .. })
                && !Typed::restarts_at_change(self.typing)
        } else {
            false
        };
        // iced's field gives up the focus at Escape and keeps the key; Qt's
        // passes it on, to a dialog that it closes (kde-more.md K264, K359:
        // a line edit ignores Escape, one press closes its `QDialog`), and
        // so do the fields of [`keys::escape_goes_on`].
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && keys::escape_goes_on(self.rule)
            && *key == keyboard::Key::Named(keyboard::key::Named::Escape)
        {
            return;
        }
        // iced's field keeps Enter where it submits; Qt's sends
        // `returnPressed` and passes the key on, to a dialog that then
        // presses its default button (K234, K586), with Shift too (K586)
        // and with Ctrl on the keypad's Enter (K585); Ctrl+Return reaches
        // the field not at all, the dialog's shortcut taking it (K585), where
        // the theme states `input.interaction` `QLineEdit`. Every other
        // modifier with Enter was not measured: iced's field has it.
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Enter),
            modifiers,
            location,
            ..
        }) = event
            && self.qt_keys
            && input_of::<Renderer::Paragraph>(tree).is_some_and(|(focused, _)| focused)
            && state_of::<State<Renderer::Paragraph>>(tree).is_some_and(|state| !state.composing)
        {
            let plain = modifiers.is_empty() || *modifiers == keyboard::Modifiers::SHIFT;
            let ctrl = *modifiers == keyboard::Modifiers::CTRL;
            let numpad = *location == keyboard::Location::Numpad;
            if plain || ctrl {
                if let Some(message) = self.on_submit.as_ref().filter(|_| plain || numpad) {
                    shell.publish(message.clone());
                }
                return;
            }
        }
        let focused = input_of::<Renderer::Paragraph>(tree).filter(|(focused, _)| *focused);
        let events = (self.rule.zip(focused))
            .and_then(|(rule, (_, caret))| {
                let selected =
                    matches!(caret.state(&self.shown()), cursor::State::Selection { .. });
                keys::handed(rule, event, selected)
            })
            .unwrap_or_else(|| vec![event.clone()]);
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        // iced's text input takes the focus from a press disabled too.
        let pointer = if self.on_input.is_some() {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        let mut messages = Vec::new();
        let mut inner = Shell::new(&mut messages);
        for event in &events {
            Widget::update(
                &mut self.input,
                child,
                event,
                layout,
                pointer,
                renderer,
                clipboard,
                &mut inner,
                viewport,
            );
        }
        let published = !inner.is_empty();
        shell.merge(inner, |message| message);
        if events.is_empty() {
            shell.capture_event();
        }

        let input = input_of::<Renderer::Paragraph>(tree);
        let value = self.shown();
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        let before = state.seen;
        let clicked = Typed::keeps_at_a_click(self.typing)
            && before.0
            && places_the_caret(event)
            && pointer.is_over(layout.bounds());
        state.observe(input, published, typed || clicked);
        // GTK's entry starts a blink that has ended again at a press that
        // moves its caret alone (gnome-rows.md GN-86.5).
        if clicked && state.seen.0 {
            let moved = state.seen != before;
            let now = Instant::now();
            state.changed = (self.look.blink).click(state.changed, &mut state.typed, moved, now);
            shell.request_redraw();
        }
        match event {
            Event::InputMethod(input_method::Event::Opened | input_method::Event::Closed) => {
                state.composing = false;
            }
            Event::InputMethod(input_method::Event::Preedit(content, _)) if state.seen.0 => {
                state.composing = !content.is_empty();
            }
            _ => {}
        }
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let (focused, caret) = state.seen;
        let enabled = self.on_input.is_some();
        let shown = field_state(enabled, focused, cursor.is_over(layout.bounds()));
        state.shown = Some(shown);
        self.fades.frame(&mut state.fades, shown, *now, shell);
        let index = matches!(caret.state(&value), cursor::State::Index(_));
        if focused && state.window && enabled && index {
            self.look
                .blink
                .ask_redraw(state.changed, state.typed, *now, shell);
        }
    }

    /// The field's fill and line by the fades, the fill ending under an
    /// opaque line where the theme's `input.field` lays it at the state
    /// (kde-more.md K215: Breeze's at the pen's centre line); iced's field,
    /// which paints its icon; then over it the text or the placeholder and
    /// the caret, or in a layer clipped to the text box the selection and
    /// the text in pieces, as iced would paint them and across where it
    /// would, up and down where the theme's baselines put them.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (Some(child), Some(state)) = (
            tree.children.first(),
            state_of::<State<Renderer::Paragraph>>(tree),
        ) else {
            return;
        };
        let shown = state.shown.unwrap_or(WidgetState::DISABLED);
        let look = box_look(
            &self.style,
            &self.fades,
            &self.aligns,
            theme,
            &state.fades,
            shown,
        );
        crate::scale::with_widget(layout.bounds(), || {
            paint_part(renderer, layout.bounds(), &look);
        });
        Widget::draw(
            &self.input,
            child,
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let (Some((focused, caret)), Some(text_layout)) = (
            input_of::<Renderer::Paragraph>(tree),
            layout.children().next(),
        ) else {
            return;
        };
        let bounds = text_layout.bounds();
        let colors = (self.style)(theme, field_status(shown));
        let text = ink(colors.value);
        let value = self.shown();
        let raw = state.value.raw();
        let caret = caret.state(&value);
        let end = match caret {
            cursor::State::Index(index) => index,
            cursor::State::Selection { end, .. } => end,
        };
        // iced's scroll, which its click measures by (`offset`): the
        // caret's, or the selection's moving end's, while the field holds
        // the focus.
        let scroll = if focused {
            caret_and_scroll(raw, bounds.width, end).1
        } else {
            0.0
        };
        let empty = value.is_empty();
        let laid = if empty { state.placeholder.raw() } else { raw };
        let shift = alignment_offset(bounds.width, laid.min_width(), self.align_x) - scroll;
        let line = laid.min_bounds().height;
        let top = match self.place {
            Some(place) => {
                let size = self.size.unwrap_or_else(|| renderer.default_size()).0;
                place.top(size, empty, layout.bounds().y, bounds.center_y(), line)
            }
            None => bounds.center_y() - line / 2.0,
        };
        let at = Point::new(bounds.x + shift, top);
        // The text box and the line where it is moved out of it.
        let clip = Rectangle {
            y: bounds.y.min(top),
            height: (bounds.y + bounds.height).max(top + line) - bounds.y.min(top),
            ..bounds
        };
        let draw_text = |renderer: &mut Renderer| {
            if !empty {
                renderer.fill_paragraph(raw, at, text, clip);
            } else if !state.composing {
                renderer.fill_paragraph(laid, at, ink(colors.placeholder), clip);
            }
        };
        let (fill, selected) = if state.window {
            (colors.selection, self.look.selected)
        } else {
            (
                self.look.unfocused_background,
                self.look.unfocused_foreground,
            )
        };
        let right = bounds.x + bounds.width;
        let column = |index| bounds.x + caret_and_scroll(raw, bounds.width, index).0 + shift;
        let (rows_top, rows) = self.text_rows(renderer, bounds);
        let strip = |from: f32, to: f32| Rectangle {
            x: from,
            y: rows_top,
            width: to - from,
            height: rows,
        };
        let opacity = state.caret_opacity(self.look.blink);
        let caret_shown = focused && state.window && self.on_input.is_some() && opacity > 0.0;
        let caret_color = self.look.caret.scale_alpha(opacity);

        match caret {
            cursor::State::Selection { start, end } if focused => {
                // The selection's rows reach up to a device pixel past a
                // text box that lies between two.
                let layer_top = clip.y.min(rows_top);
                let layer = Rectangle {
                    y: layer_top,
                    height: (clip.y + clip.height).max(rows_top + rows) - layer_top,
                    ..clip
                };
                renderer.with_layer(layer, |renderer| {
                    let (from, to) = (column(start.min(end)), column(start.max(end)));
                    renderer.with_translation(Vector::new(shift, 0.0), |renderer| {
                        renderer.fill_quad(
                            Quad {
                                bounds: strip(from - shift, to - shift),
                                ..Quad::default()
                            },
                            ink(fill),
                        );
                    });
                    if !empty {
                        let (from, to) = (from.clamp(bounds.x, right), to.clamp(bounds.x, right));
                        for (from, to, color) in [
                            (bounds.x, from, text),
                            (from, to, ink(selected)),
                            (to, right, text),
                        ] {
                            if to > from {
                                let piece = Rectangle {
                                    x: from,
                                    width: to - from,
                                    ..clip
                                };
                                renderer.fill_paragraph(raw, at, color, piece);
                            }
                        }
                    }
                })
            }
            // As iced draws a field with no selection: in its layer, the text
            // clipped to the text box and the caret not, which at the end of
            // text aligned right lies just past the box.
            cursor::State::Index(index) if caret_shown => {
                // On whole device pixels where it is drawn, the shift in it,
                // as the text area's. In a line of both directions under
                // `caret.direction_mark` `QtFlag`, where Qt stands it,
                // flagged (K808).
                let flag = caret_flag(self.look.direction_mark, raw, index);
                let x = match flag {
                    Some((from_start, _)) => (bounds.x + from_start).floor() + shift,
                    None => column(index),
                };
                let stem = on_device_columns(Rectangle {
                    x: x + crate::scale::WHOLE,
                    y: rows_top,
                    width: self.look.caret_width,
                    height: rows,
                });
                renderer.fill_quad(
                    Quad {
                        bounds: stem,
                        ..Quad::default()
                    },
                    ink(caret_color),
                );
                if let Some((_, left)) = flag {
                    draw_flag(renderer, stem, left, caret_color, crate::scale::current());
                }
                draw_text(renderer);
            }
            cursor::State::Index(_) | cursor::State::Selection { .. } => draw_text(renderer),
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        tree.children
            .first()
            .map_or(mouse::Interaction::None, |child| {
                Widget::mouse_interaction(&self.input, child, layout, cursor, viewport, renderer)
            })
    }
}

impl<'a, Message, Renderer> From<TextField<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + 'a,
{
    /// The field, and round it while it holds the focus, the theme's ring
    /// ([`crate::focus_rings_with`]).
    fn from(field: TextField<'a, Message, Renderer>) -> Self {
        let (ring, key_ring) = (field.ring, field.key_ring);
        FocusRing::keyed(Element::new(field), ring, key_ring).into()
    }
}

#[cfg(test)]
mod frame_tests;
#[cfg(test)]
pub(crate) mod tests;
