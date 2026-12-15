//! [`TextField`]: gpui-component's text fields framed, ringed and lettered
//! by the installed theme (0.8.3 spec, the gpui part, G4): a layer round
//! component's field, not a field of our own, so its tokens, overlays,
//! lists, menus and paste stay component's.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, HighlightStyle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Refineable as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};
use gpui_base::Placement;
use gpui_base::input::{DiagnosticColors, InputEditorStyle, TextDecoration};
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, Size};
use native_theme::{IconStated, IconStyle, PartStyle, ResolvedTheme, WidgetState};

use super::{
    FocusRing, FrameParts, Mark, OwnTrigger, PartFrame, RingHomes, ThemeSource, focus_seen,
    focus_state,
};

/// A text field of gpui-component drawn by the installed theme: a single
/// line ([`TextField::input`]), several ([`TextField::area`]) or a number
/// with its step buttons ([`TextField::number`]).
///
/// * **Frame:** `input.field` (a text area's `text_area.field`) at rest,
///   focused or disabled, each with its hovered and pressed look, through
///   [`PartFrame::answering`]; the field itself is drawn without its own
///   fill, line or focus line, and the theme's ring goes round the frame.
/// * **Text:** the editor's style is set once more after component's
///   `Input::render` and before the text is shaped, by a `canvas` laid
///   before the field in the same box: the placeholder in
///   `input.placeholder`, the caret in `colors.caret`, a misspelled word's
///   wave in `colors.spelling_error` where stated. The entered text takes
///   `input.text`.
/// * **Selected text:** one decoration over the selection, in
///   `colors.text_selection.foreground`, beside the application's own
///   ([`TextField::decorations`]): the state holds one list. A masked field
///   draws none (gpui-base): its whole text takes that colour while all of
///   it is selected; a part of it selected keeps the text's colour.
/// * **Disabled:** the frame, the letters and the step arrows faded by the
///   field's `disabled_opacity` where stated, each on its own: gpui has no
///   group opacity, so the text is faded over the faded fill, not the field
///   as one. gpui-base halves the alpha of the text, the placeholder and
///   every decoration of a disabled field; they are handed to it at twice
///   that alpha, so exactly it is drawn.
/// * **Text area:** at `Size::XSmall`, which pads the editor by 4 across
///   and 0 down; `geometry::text_area` adds the rest outside.
/// * **Number:** gpui-base's `NumberInput` with its step buttons in a column
///   at the trailing end, the increment above, each lettered with
///   `marks.arrow` in `input.step_arrow`'s colour at its state (the field's
///   text colour where unstated), at `input.step_arrow`'s size and stroke
///   (`combo_box.chevron`'s where unstated); the column placed by
///   `input.step_column` where stated. Without `marks.arrow` or a stroke
///   for it, component's chevrons at `icons.sizes.small`, or a step's
///   height where the step is shorter. The value takes `geometry::input`'s
///   refinement, as a single-line field's caller hands it: `number` takes
///   no `Input` to refine.
///
/// Without an installed theme, or where the field's part has a value the
/// frame cannot draw, the field is component's own.
pub struct TextField {
    field: Field,
    decorations: Vec<TextDecoration>,
    disabled: bool,
}

enum Field {
    Input(Entity<InputState>, Input),
    Area(Entity<TextareaState>, Textarea),
    Number(Entity<InputState>, Option<SharedString>),
}

impl TextField {
    /// The single-line `input` over `state`.
    pub fn input(state: &Entity<InputState>, input: Input) -> Self {
        Self::of(Field::Input(state.clone(), input))
    }

    /// The text area `area` over `state`, sized `Size::XSmall`.
    pub fn area(state: &Entity<TextareaState>, area: Textarea) -> Self {
        Self::of(Field::Area(state.clone(), area))
    }

    /// A number field over `state`, with the `min` and `max` of the state:
    /// a step button at its bound is drawn disabled.
    pub fn number(state: &Entity<InputState>) -> Self {
        Self::of(Field::Number(state.clone(), None))
    }

    /// The name a screen reader gives a number field, which draws no text
    /// of its own to be named by; a single-line field or a text area takes
    /// its name from the `Input` or `Textarea` handed in.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        if let Field::Number(_, own) = &mut self.field {
            *own = Some(label.into());
        }
        self
    }

    fn of(field: Field) -> Self {
        Self {
            field,
            decorations: Vec::new(),
            disabled: false,
        }
    }

    /// The application's own decorations of the text, kept beside the
    /// selected text's.
    #[must_use]
    pub fn decorations(mut self, decorations: Vec<TextDecoration>) -> Self {
        self.decorations = decorations;
        self
    }

    /// Disabled or not; a field the application disabled on its state is
    /// drawn disabled too.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// What the layer reads and sets of a field's state: gpui-component's
/// single-line and multi-line states, which share gpui-base's engine.
trait FieldState: 'static + Sized {
    fn is_off(&self) -> bool;
    fn selection_focused(&self, window: &Window, cx: &App) -> bool;
    fn selected(&self) -> std::ops::Range<usize>;
    /// Whether the field masks its text and the whole of it is selected.
    fn masked_all_selected(&self) -> bool;
    fn restyle(&mut self, style: InputEditorStyle);
    fn decorate(&mut self, decorations: Vec<TextDecoration>, cx: &mut Context<Self>);
}

impl FieldState for InputState {
    fn is_off(&self) -> bool {
        self.presentation().is_disabled()
    }
    fn selection_focused(&self, window: &Window, cx: &App) -> bool {
        self.has_selection_focus(window, cx)
    }
    fn selected(&self) -> std::ops::Range<usize> {
        self.selected_range()
    }
    fn masked_all_selected(&self) -> bool {
        let range = self.selected_range();
        self.presentation().is_masked() && range.start == 0 && range.end == self.text().len()
    }
    fn restyle(&mut self, style: InputEditorStyle) {
        self.set_editor_style(style);
    }
    fn decorate(&mut self, decorations: Vec<TextDecoration>, cx: &mut Context<Self>) {
        self.set_decorations(decorations, cx);
    }
}

impl FieldState for TextareaState {
    fn is_off(&self) -> bool {
        self.presentation().is_disabled()
    }
    fn selection_focused(&self, window: &Window, cx: &App) -> bool {
        self.has_selection_focus(window, cx)
    }
    fn selected(&self) -> std::ops::Range<usize> {
        self.selected_range()
    }
    fn masked_all_selected(&self) -> bool {
        let range = self.selected_range();
        self.presentation().is_masked() && range.start == 0 && range.end == self.text().len()
    }
    fn restyle(&mut self, style: InputEditorStyle) {
        self.set_editor_style(style);
    }
    fn decorate(&mut self, decorations: Vec<TextDecoration>, cx: &mut Context<Self>) {
        self.set_decorations(decorations, cx);
    }
}

/// `colour` at twice its alpha, which gpui-base halves in a disabled field
/// (`input/base/element.rs`, `TextElement::prepaint`); `Hsla::opacity`
/// limits the factor, not the result, so the stated alpha is what is drawn.
fn doubled(colour: Hsla) -> Hsla {
    Hsla {
        a: 2.0 * colour.a,
        ..colour
    }
}

/// Which field's parts a frame and its letters are read from.
#[derive(Clone, Copy)]
enum Kind {
    Line,
    Area,
}

impl Kind {
    fn part(self, r: &ResolvedTheme, state: WidgetState) -> PartStyle {
        match self {
            Self::Line => r.input.field(state),
            Self::Area => r.text_area.field(state),
        }
    }

    fn home(self) -> &'static str {
        match self {
            Self::Line => "input.field",
            Self::Area => "text_area.field",
        }
    }

    /// The opacity the whole disabled field is drawn at, where stated.
    fn disabled_opacity(self, r: &ResolvedTheme) -> Option<f32> {
        match self {
            Self::Line => r.input.disabled_opacity,
            Self::Area => r.text_area.disabled_opacity,
        }
    }

    /// The part at `state`, a disabled one faded by
    /// [`Kind::disabled_opacity`] where stated.
    fn faded_part(self, r: &ResolvedTheme, state: WidgetState) -> PartStyle {
        let mut part = self.part(r, state);
        if let (true, Some(fade)) = (
            state.contains(WidgetState::DISABLED),
            self.disabled_opacity(r),
        ) {
            part.opacity *= fade;
        }
        part
    }

    fn rings(self) -> RingHomes {
        match self {
            Self::Line => RingHomes::INPUT,
            Self::Area => RingHomes::TEXT_AREA,
        }
    }

    fn text(self, r: &ResolvedTheme, state: WidgetState) -> native_theme::TextStyle {
        match self {
            Self::Line => r.input.text(state),
            Self::Area => r.text_area.text(state),
        }
    }

    fn placeholder(self, r: &ResolvedTheme, state: WidgetState) -> native_theme::TextStyle {
        match self {
            Self::Line => r.input.placeholder(state),
            Self::Area => r.text_area.placeholder(state),
        }
    }
}

/// The colours the layer letters a field at `state` with, a disabled
/// field's faded by [`Kind::disabled_opacity`] where stated and
/// [`doubled`]: the text's and the placeholder's, each `None` where the
/// theme states none, the selected text's, the caret's and a misspelled
/// word's wave's where stated.
struct Letters {
    text: Option<Hsla>,
    placeholder: Option<Hsla>,
    selected: Hsla,
    caret: Hsla,
    spelling: Option<Hsla>,
}

impl Letters {
    fn of(r: &ResolvedTheme, kind: Kind, state: WidgetState) -> Self {
        let off = state.contains(WidgetState::DISABLED);
        let fade = kind.disabled_opacity(r).filter(|_| off);
        let shown = |colour: Hsla| {
            let colour = match fade {
                Some(fade) => colour.opacity(fade),
                None => colour,
            };
            if off { doubled(colour) } else { colour }
        };
        Self {
            text: crate::text_color_of(&kind.text(r, state)).map(shown),
            placeholder: crate::text_color_of(&kind.placeholder(r, state)).map(shown),
            selected: shown(crate::hsla(r.colors.text_selection.foreground)),
            caret: crate::hsla(r.colors.caret),
            spelling: r.colors.spelling_error.map(crate::hsla),
        }
    }

    /// gpui-component's editor style (`Input::render`) with these colours
    /// over it.
    fn style(&self, cx: &App) -> InputEditorStyle {
        let t = cx.theme();
        let status = &t.highlight_theme.style.status;
        InputEditorStyle {
            foreground: t.foreground,
            muted_foreground: self.placeholder.unwrap_or(t.muted_foreground),
            background: t
                .highlight_theme
                .style
                .editor_background
                .unwrap_or_else(|| t.input_background()),
            border: t.border,
            selection: t.selection,
            caret: self.caret,
            diagnostics: DiagnosticColors {
                error: self.spelling.unwrap_or_else(|| status.error(cx)),
                warning: status.warning(cx),
                info: status.info(cx),
                hint: status.hint(cx),
            },
            highlight_styles: t.highlight_theme.clone(),
            editor_invisible: t.highlight_theme.style.editor_invisible,
            editor_active_line: t.highlight_theme.style.editor_active_line,
            editor_gutter_background: t.highlight_theme.style.editor_gutter_background,
            fold_icon_renderer: None,
        }
    }
}

/// A number field's step arrows: `marks.arrow` at its size and stroke where
/// it can be drawn, its colour at rest, hovered, pressed and at a bound, and
/// the column's place.
struct Steps {
    mark: Option<(native_theme::MarkShape, f32, f32)>,
    rest: Option<Hsla>,
    hovered: Option<Hsla>,
    pressed: Option<Hsla>,
    bound: Option<Hsla>,
    column: Option<[f32; 3]>,
    /// The side component's chevron is drawn at where no mark is:
    /// [`chevron_side`].
    chevron: Option<f32>,
}

/// The side component's chevron is drawn at in a step button under `r`:
/// `icons.sizes.small`, or where a step is shorter, the step's height, so
/// no chevron overflows its step; a step half `input.step_column`'s height
/// where stated, else half the field's stated height inside its line.
/// `None` where `icons.sizes.small` is unstated: component's own size.
fn chevron_side(r: &ResolvedTheme) -> Option<f32> {
    let small = r.icons.sizes.small?;
    let field = r.input.field(WidgetState::NONE);
    let step = match r.input.step_column {
        Some([_, _, height]) => Some(height / 2.0),
        None => field.min_size[1]
            .zip(crate::stroke_width_of(&field))
            .map(|(height, line)| (height - line - line).max(0.0) / 2.0),
    };
    Some(step.map_or(small, |step| small.min(step)))
}

impl Steps {
    fn of(r: &ResolvedTheme, state: WidgetState, text: Option<Hsla>) -> Self {
        let arrow = |extra: WidgetState| r.input.step_arrow(state | extra);
        let fade = Kind::Line
            .disabled_opacity(r)
            .filter(|_| state.contains(WidgetState::DISABLED));
        let colour = |icon: &IconStyle| {
            icon.stated
                .contains(IconStated::COLOR)
                .then(|| crate::hsla(icon.color))
                .or(text)
                .map(|colour| match fade {
                    Some(fade) => colour.opacity(fade),
                    None => colour,
                })
        };
        let rest = arrow(WidgetState::NONE);
        let chevron = r.combo_box.chevron(WidgetState::NONE);
        let size = if rest.stated.contains(IconStated::SIZE) {
            Some(rest.size)
        } else {
            chevron
                .stated
                .contains(IconStated::SIZE)
                .then_some(chevron.size)
        };
        let stroke = |icon: &IconStyle| {
            icon.stated
                .contains(IconStated::STROKE_WIDTH)
                .then_some(icon.stroke_width)
                .flatten()
        };
        let mark = match (
            r.marks.arrow.clone(),
            size,
            stroke(&rest).or(stroke(&chevron)),
        ) {
            (Some(mark), Some(size), Some(stroke)) => Some((mark, size, stroke)),
            _ => None,
        };
        Self {
            mark,
            rest: colour(&rest),
            hovered: colour(&arrow(WidgetState::HOVER)),
            pressed: colour(&arrow(WidgetState::PRESSED)),
            bound: colour(&arrow(WidgetState::DISABLED)),
            column: r.input.step_column,
            chevron: chevron_side(r),
        }
    }

    /// `button` lettered with its arrow pointing `to`, in the column's
    /// place and size where stated.
    fn letter(&self, button: gpui_base::Button, to: Placement) -> gpui_base::Button {
        let glyph = match &self.mark {
            Some((mark, size, stroke)) => Mark::in_text_colour(mark, px(*size), px(*stroke))
                .pointing(to)
                .into_any_element(),
            None => Icon::new(match to {
                Placement::Top => IconName::ChevronUp,
                _ => IconName::ChevronDown,
            })
            .when_some(self.chevron, |icon, side| {
                icon.with_size(Size::Size(px(side)))
            })
            .into_any_element(),
        };
        let (rest, hovered, pressed, bound) = (self.rest, self.hovered, self.pressed, self.bound);
        let (selector, glyph_selector) = match to {
            Placement::Top => ("native-step-up", "native-step-up-glyph"),
            _ => ("native-step-down", "native-step-down-glyph"),
        };
        let glyph = div()
            .flex()
            .debug_selector(move || glyph_selector.into())
            .child(glyph);
        button
            .debug_selector(move || selector.into())
            .flex()
            .items_center()
            .justify_center()
            .when_some(rest, |button, colour| button.text_color(colour))
            .when_some(hovered, |button, colour| {
                button.hover(move |style| style.text_color(colour))
            })
            .when_some(pressed, |button, colour| {
                button.active(move |style| style.text_color(colour))
            })
            .when_some(bound, |button, colour| {
                button.styles(move |styles| styles.disabled(|style| style.text_color(colour)))
            })
            .when_some(self.column, |button, [from_edge, width, height]| {
                let button = button
                    .w(px(width))
                    .max_h(px(height / 2.0))
                    .mr(px(from_edge));
                match to {
                    Placement::Top => button.mt_auto(),
                    _ => button.mb_auto(),
                }
            })
            .when(self.column.is_none(), |button| button.min_w_8())
            .child(glyph)
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            decorations,
            disabled,
        } = self;
        match field {
            Field::Input(state, input) => {
                let input = input
                    .bordered(false)
                    .focus_bordered(false)
                    .disabled(disabled);
                layered(
                    &state,
                    Kind::Line,
                    disabled,
                    decorations,
                    window,
                    cx,
                    |letters| {
                        input
                            .bg(gpui::transparent_black())
                            .border_color(gpui::transparent_black())
                            .when_some(letters.and_then(|l| l.text), |input, colour| {
                                input.text_color(colour)
                            })
                            .into_any_element()
                    },
                )
            }
            Field::Area(state, area) => {
                let area = area
                    .with_size(Size::XSmall)
                    .bordered(false)
                    .disabled(disabled);
                layered(
                    &state,
                    Kind::Area,
                    disabled,
                    decorations,
                    window,
                    cx,
                    |letters| {
                        area.bg(gpui::transparent_black())
                            .border_color(gpui::transparent_black())
                            .when_some(letters.and_then(|l| l.text), |area, colour| {
                                area.text_color(colour)
                            })
                            .into_any_element()
                    },
                )
            }
            Field::Number(state, label) => {
                let off = disabled || state.read(cx).is_off();
                let steps = ThemeSource::of(cx).map(|ThemeSource::Next(r)| {
                    let at = if off {
                        WidgetState::DISABLED
                    } else {
                        WidgetState::NONE
                    };
                    // The text's colour as stated, not doubled: base dims no
                    // step button's mark.
                    let text = crate::text_color_of(&Kind::Line.text(r, at));
                    Rc::new(Steps::of(r, at, text))
                });
                let refinement = ThemeSource::of(cx)
                    .and_then(|ThemeSource::Next(r)| crate::geometry::input(r).ok());
                let field = state.clone();
                layered(
                    &state,
                    Kind::Line,
                    disabled,
                    decorations,
                    window,
                    cx,
                    move |letters| {
                        let input = Input::new(&field)
                            .appearance(false)
                            .h_full()
                            .gap_0()
                            .rounded_none()
                            .disabled(disabled)
                            .when_some(refinement.as_ref(), |mut input, style| {
                                input.style().refine(style);
                                input
                            })
                            .when_some(letters.and_then(|l| l.text), |input, colour| {
                                input.text_color(colour)
                            });
                        let spin = gpui_base::NumberInput::new(&field)
                            .when_some(label, |spin, label| spin.accessibility_label(label))
                            .size_full()
                            .disabled(disabled)
                            .controls_right()
                            .input(input);
                        match steps {
                            Some(steps) => {
                                let down = steps.clone();
                                spin.increment_button(move |b| steps.letter(b, Placement::Top))
                                    .decrement_button(move |b| down.letter(b, Placement::Bottom))
                                    .into_any_element()
                            }
                            None => spin.into_any_element(),
                        }
                    },
                )
            }
        }
    }
}

/// The field `build` gives, over `state`, framed and ringed as `kind`'s
/// part at its state, its editor's style and decorations set by a `canvas`
/// before it. `build` is handed the colours to letter the field with, or
/// `None` where it is drawn as component's own.
fn layered<S: FieldState>(
    state: &Entity<S>,
    kind: Kind,
    disabled: bool,
    decorations: Vec<TextDecoration>,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(Option<&Letters>) -> AnyElement,
) -> AnyElement {
    let id = ElementId::from(("native-text-field", state.entity_id()));
    let read = state.read(cx);
    let off = disabled || read.is_off();
    let focused = !off && read.selection_focused(window, cx);
    // A masked field draws no decoration (gpui-base): its whole text takes
    // the selected text's colour while all of it is selected (*Open* 12).
    let masked_all = focused && !read.selected().is_empty() && read.masked_all_selected();
    let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
    let Some(theme) = ThemeSource::of(cx) else {
        return build(None);
    };
    let ThemeSource::Next(r) = theme;
    let at = if off {
        WidgetState::DISABLED
    } else {
        seen.map_or(WidgetState::NONE, focus_state)
    };
    let Ok(frame) = PartFrame::answering(
        (id.clone(), "field"),
        &FrameParts::of(at, |s| kind.faded_part(r, s)),
        kind.home(),
    ) else {
        return build(None);
    };
    let ring: Option<FocusRing> = seen.and_then(|by_key| {
        theme.ring(
            by_key,
            OwnTrigger::AnyFocus,
            move |r, s| kind.part(r, s),
            kind.rings(),
        )
    });
    let mut letters = Letters::of(r, kind, at);
    if masked_all {
        letters.text = Some(letters.selected);
    }
    let style = letters.style(cx);
    let selected = letters.selected;
    let field = build(Some(&letters));
    let state = state.clone();
    let editor = canvas(
        move |_, window, cx| {
            state.update(cx, |s, cx| {
                s.restyle(style);
                let mut all = decorations;
                let range = s.selected();
                if s.selection_focused(window, cx) && !range.is_empty() {
                    all.push(TextDecoration::new(
                        range,
                        HighlightStyle {
                            color: Some(selected),
                            ..HighlightStyle::default()
                        },
                    ));
                }
                s.decorate(all, cx);
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0();
    let framed = frame
        .relative()
        .flex()
        .child(editor)
        .child(div().flex_1().min_w_0().child(field));
    match ring {
        Some(ring) => ring.draw(framed, window).into_any_element(),
        None => framed.into_any_element(),
    }
}
