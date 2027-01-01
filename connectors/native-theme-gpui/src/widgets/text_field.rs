//! [`TextField`]: gpui-component's text fields framed, ringed and lettered
//! by the installed theme (0.8.3 spec, the gpui part, G4): a layer round
//! component's field, not a field of our own, so its tokens, overlays,
//! lists, menus and paste stay component's.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, Focusable as _, HighlightStyle, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Refineable as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px, relative,
};
use gpui_base::input::{DiagnosticColors, InputEditorStyle, TextDecoration};
use gpui_base::{LayoutDirection, Placement, TimeFieldState, TimeSegment};
use gpui_component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_component::{ActiveTheme as _, Disableable as _, IconName, Sizable as _};
use native_theme::{
    FocusIndicator, IconStated, IconStyle, PartStyle, ResolvedTheme, StepButtons, WidgetState,
};

use super::NumberFieldState;
use super::dim::Dim;
use super::frame::{Fading, Spot, Tint};
use super::interaction::Toolkit;
use super::ring_part::RingPart;
use super::text_row::{Laid, TextRow, on_row};
use super::{
    FocusRing, FrameParts, Mark, MenuBuilder, OwnTrigger, PartFrame, RingHomes, ThemeSource,
    at_opacity, caret, colour_at, focus_seen, focus_state,
};
use crate::icons::OwnColours;

mod area_edge;
mod press;
mod step_box;

use step_box::StepBox;

/// A text field of gpui-component drawn by the installed theme: a single
/// line ([`TextField::input`]), several ([`TextField::area`]), a number
/// with its step buttons ([`TextField::number`], KDE's spin box
/// [`TextField::number_field`]) or a time
/// ([`TextField::time`]).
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
///   `input.text`. A single line stands at its own direction's side, an
///   empty one's caret at the left; an empty field's placeholder that reads
///   right to left is drawn by the field itself at the right where the
///   `Input` takes `geometry::input`'s refinement, gpui-base laying the
///   placeholder and the caret with one alignment (kde-more.md K246); this
///   where the theme states Qt's line edit (`input.interaction`
///   `QLineEdit`), elsewhere the text and the placeholder at gpui-base's
///   own side.
/// * **The caret:** none in a focused read-only field (the `Input`'s
///   `readonly`) where `caret.shown_in_read_only` is false (K803); where
///   `input.caret_typing` is `SolidUntilRelease`, a single-line field's
///   blink starts again, shown, at each key's press and release (K806).
///   Where the theme states another width than gpui-base's 1 px
///   (`caret.width`), a fade (`caret.fade_ms`), unequal times
///   (`caret.blink_on_ms`, `caret.blink_off_ms`) or a blink that answers
///   keys as GTK's do (`Unaffected`, `RestartsAtKey`), a caret of the
///   field's own in gpui-base's place: as wide as stated, on whole device
///   pixels, shown and hidden for the stated times, fading at the end of
///   each, and shown for good `caret.blink_timeout_ms` after the last key,
///   edit, movement or focus; its blink starts again at each of these. Where
///   `input.caret_typing` (a text area's `text_area.caret_typing`) is
///   `SolidUntilRelease`, it starts again at a key's release too; where it
///   is `ShownAtPress`, at the focus alone, and a key shows the caret until
///   the blink's next turn; where it is `Unaffected`, an arrow key starts it
///   again, its next fade a whole cycle less one fade later, and every other
///   key leaves it as it is, its end too; where it is `RestartsAtKey`,
///   every key does what the arrow does. Under these two a press in the field
///   leaves the blink's phase and counts its time-out anew, and after the
///   blink's end a key or a press that moves the caret starts it again, in a
///   text area a press at the caret's own place too. A text area with several
///   carets keeps gpui-base's, and so does an application that set
///   `Theme::cursor_blink` itself, but for the width. Elsewhere gpui-base's
///   own.
/// * **The text's row** in a single-line, a number and a time field: where
///   the theme states `input.text_box_height` and the text's
///   `centre_baseline`, the baseline they give, the placeholder's by its
///   own; the content moves there as a whole, a prefix and a suffix of the
///   `Input` too, one device pixel at most in a field of the platform's
///   height. The `Input` has to take `geometry::input`'s refinement, which
///   lays its text in the theme's font.
/// * **A press beside the text:** in the frame's line or padding, puts the
///   caret at the place in the text nearest to the pointer, and a drag from
///   there selects from it, where component's field gives the focus alone. In
///   a text area it goes on scrolling while the pointer rests past the top or
///   the bottom, as gpui-base's own drag does and as fast.
/// * **Selected text:** one decoration over the selection, in
///   `colors.text_selection.foreground`, beside the application's own
///   ([`TextField::decorations`]): the state holds one list. A masked field
///   draws none (gpui-base): its whole text takes that colour while all of
///   it is selected; a part of it selected keeps the text's colour.
/// * **Disabled:** each part dimmed once by the field's `disabled_opacity`
///   where the theme states no other look for it at `DISABLED`: the frame,
///   the letters, the step arrows and the application's decorations.
///   gpui-base halves the alpha of the text, the placeholder and a
///   decoration's letters in a disabled field; it is handed those colours at
///   twice their alpha, so exactly these are drawn. The `Input`'s prefix,
///   suffix and buttons are faded by component, by half in their own boxes.
/// * **Text area:** at `Size::XSmall`, which pads the editor by 4 across
///   and 0 down; `geometry::text_area_xsmall` adds the rest outside, and a
///   side `text_area.field` states nearer than 4 is laid there.
/// * **Number:** gpui-base's `NumberInput` with its step buttons in a column
///   at the trailing end (the left in a right-to-left layout,
///   `LayoutDirection::global`), the increment above, each lettered with
///   `marks.arrow` in `input.step_arrow`'s colour at its state (the field's
///   text colour where unstated), at `input.step_arrow`'s size and stroke;
///   the column placed as `input.step_buttons`' `Column` states. Without
///   `marks.arrow` or `input.step_arrow`'s size or stroke, component's
///   chevrons at their own size, at most a step tall where the theme states
///   the step's height ([`TextField::step_arrow_unmapped`]). Where
///   `input.step_buttons` is `Row` the two stand beside each other, each as
///   large as it states, touching, the decrement before the increment in the
///   reading direction, lettered with a minus and a plus, icons and no marks.
///   Under each glyph is `input.step_button`'s box, its fill and its line,
///   where the theme states them ([`TextField::step_button_unmapped`]). The
///   value takes `geometry::input`'s refinement, as a single-line field's
///   caller hands it: `number` takes no `Input` to refine.
/// * **Time:** gpui-base's `TimeField`, with `geometry::input`'s refinement
///   too, the part being edited filled and lettered as selected text.
///
/// Without an installed theme, or where the field's part has a value the
/// frame cannot draw, the field is component's own.
pub struct TextField {
    field: Field,
    own: Own,
    trailing: Option<AnyElement>,
}

/// What the application set on a field beside component's own element.
#[derive(Default)]
struct Own {
    decorations: Vec<TextDecoration>,
    disabled: bool,
    #[cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]
    menu: Option<MenuRows>,
    /// The arrow beside an editable combo box's text, where the field is one,
    /// ringed by `combo_box.edit_focus` where the theme states it
    /// ([`EDIT_RINGS`]).
    edit: Option<Beside>,
    /// Whether a control of the connector's may lie in the padding at the
    /// trailing end: a combo box's arrow, a number's steps, a text area's
    /// scroll bar.
    controls: bool,
    /// Whether the text is invalid ([`TextField::invalid`]).
    invalid: bool,
}

/// The homes of an editable combo box's ring, `combo_box.edit_focus`, in
/// place of `input.field`'s where the theme states it.
const EDIT_RINGS: RingHomes = RingHomes {
    kind: "combo_box.edit_focus.kind",
    stroke: "combo_box.edit_focus.stroke.color",
    inner_stroke: "combo_box.edit_focus.inner_stroke.color",
    corners: "combo_box.edit_focus.corners",
    offset: "combo_box.edit_focus.offset",
};

/// The same of its arrow's ring, `combo_box.edit_arrow_focus`.
const ARROW_RINGS: RingHomes = RingHomes {
    kind: "combo_box.edit_arrow_focus.kind",
    stroke: "combo_box.edit_arrow_focus.stroke.color",
    inner_stroke: "combo_box.edit_arrow_focus.inner_stroke.color",
    corners: "combo_box.edit_arrow_focus.corners",
    offset: "combo_box.edit_arrow_focus.offset",
};

/// An editable combo box's arrow as the field it lies in draws it.
#[derive(Default)]
pub(super) struct Beside {
    /// Where the theme rings the arrow alone
    /// (`combo_box.edit_arrow_focus`), how wide its part of the field is, and
    /// its ring in this frame; the text's ring then stands round the rest.
    pub(super) apart: Option<(f32, Option<FocusRing>)>,
    /// Whether the arrow has the focus.
    pub(super) focused: bool,
    /// Whether the list is open, while which neither of two rings is drawn.
    pub(super) open: bool,
    /// The box behind the arrow, `combo_box.edit_arrow_button`.
    pub(super) area: Option<Spot>,
}

/// The ring `focus` states, whose fields have the `homes`, by `theme`'s
/// rules, its control focused by a key where `by_key`.
fn stated_ring(
    theme: ThemeSource<'_>,
    by_key: bool,
    focus: &FocusIndicator,
    homes: RingHomes,
) -> Option<FocusRing> {
    let part = |_: &ResolvedTheme, _: WidgetState| {
        let mut part = PartStyle::default();
        part.focus = Some(std::sync::Arc::new(focus.clone()));
        part.stated |= native_theme::PartStated::FOCUS;
        part
    };
    theme.ring(by_key, OwnTrigger::AnyFocus, part, homes)
}

/// The ring of an editable combo box's arrow, focused by a key where
/// `by_key`; `None` where the theme states none that shows.
pub(super) fn arrow_ring(theme: ThemeSource<'_>, by_key: bool) -> Option<FocusRing> {
    let ThemeSource::Next(r) = theme;
    let focus = r.combo_box.edit_arrow_focus.as_ref()?;
    stated_ring(theme, by_key, focus, ARROW_RINGS)
}

/// What an application makes of a field's context menu rows
/// ([`TextField::context_menu`]).
type MenuRows = Rc<dyn Fn(MenuBuilder, &mut Window, &mut App) -> MenuBuilder>;

enum Field {
    Input(Entity<InputState>, Box<Input>),
    Area(Entity<TextareaState>, Box<Textarea>),
    Number(Entity<InputState>, Option<SharedString>),
    Spin(Entity<NumberFieldState>, Option<SharedString>),
    Time(Entity<TimeFieldState>),
}

impl TextField {
    /// The single-line `input` over `state`. Its own `Input::context_menu`
    /// opens only where the menu is the system's (macOS, Windows) or the
    /// field is component's own; a themed field's rows are given by
    /// [`context_menu`](Self::context_menu), as component hands out neither
    /// the builder an `Input` holds nor the rows it builds.
    pub fn input(state: &Entity<InputState>, input: Input) -> Self {
        Self::of(Field::Input(state.clone(), Box::new(input)))
    }

    /// The text area `area` over `state`, sized `Size::XSmall`, so `area`
    /// takes [`geometry::text_area_xsmall`](crate::geometry::text_area_xsmall)'s
    /// refinement; its own `Textarea::context_menu` opens where
    /// [`input`](Self::input)'s does.
    pub fn area(state: &Entity<TextareaState>, area: Textarea) -> Self {
        Self::of(Field::Area(state.clone(), Box::new(area)))
    }

    /// A number field over `state`, with the `min` and `max` of the state:
    /// a step button at its bound is drawn disabled.
    pub fn number(state: &Entity<InputState>) -> Self {
        Self::of(Field::Number(state.clone(), None))
    }

    /// What of a number field's step arrows `r` leaves to gpui-component,
    /// by its homes: `marks.arrow`, `input.step_arrow(NONE).size` and
    /// `input.step_arrow(NONE).stroke_width`, each where it is unstated,
    /// the steps then lettered with component's chevrons. Empty where the
    /// arrows are the theme's mark. Steps the theme states beside each other
    /// (`input.step_buttons` `Row`) are lettered with a plus and a minus,
    /// which the theme has as icons and not as marks: their size alone.
    #[must_use]
    pub fn step_arrow_unmapped(r: &ResolvedTheme) -> Vec<crate::Unmapped> {
        let rest = r.input.step_arrow(WidgetState::NONE);
        let row = step_box::is_row(r);
        let stroke = rest
            .stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(rest.stroke_width)
            .flatten();
        [
            ("marks.arrow", row || r.marks.arrow.is_some()),
            (
                "input.step_arrow(NONE).size",
                rest.stated.contains(IconStated::SIZE),
            ),
            (
                "input.step_arrow(NONE).stroke_width",
                row || stroke.is_some(),
            ),
        ]
        .into_iter()
        .filter(|(_, stated)| !stated)
        .map(|(home, _)| crate::Unmapped(home))
        .collect()
    }

    /// `input.step_button` where `r` states the step buttons' box in a form
    /// gpui cannot draw, in one of the field's states: the buttons are then
    /// drawn as where the theme states none. `None` where the box is the
    /// theme's or the theme states none.
    #[must_use]
    pub fn step_button_unmapped(r: &ResolvedTheme) -> Option<crate::Unmapped> {
        let row = step_box::is_row(r);
        [
            WidgetState::NONE,
            WidgetState::FOCUSED,
            WidgetState::DISABLED,
        ]
        .into_iter()
        .find_map(|state| Steps::boxed(r, state)?.drawable(row).err())
    }

    /// The number field of `state`, KDE's spin box: drawn as
    /// [`number`](Self::number) over its input, its typed text, steps,
    /// keys and wheel taken as [`NumberFieldState`] says. Under a native
    /// theme its arrows are its own, drawn at their bound where the number
    /// stands at that end of the range and held to repeat; without one,
    /// gpui-base's, judged by the text. The wheel over it steps
    /// where the theme states `input.wheel_steps` true, unless it is
    /// disabled, which hands the wheel on; it listens in the wheel's
    /// capture phase, before a scroll area round it moves.
    pub fn number_field(state: &Entity<NumberFieldState>) -> Self {
        Self::of(Field::Spin(state.clone(), None))
    }

    /// A time, edited part by part, over `state`, which holds its precision
    /// and its hour cycle.
    pub fn time(state: &Entity<TimeFieldState>) -> Self {
        Self::of(Field::Time(state.clone()))
    }

    /// The name a screen reader gives a number field, which draws no text
    /// of its own to be named by; a single-line field or a text area takes
    /// its name from the `Input` or `Textarea` handed in.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        if let Field::Number(_, own) | Field::Spin(_, own) = &mut self.field {
            *own = Some(label.into());
        }
        self
    }

    fn of(field: Field) -> Self {
        Self {
            field,
            own: Own::default(),
            trailing: None,
        }
    }

    /// The rows of the themed context menu (where the menu is not the
    /// system's: every system but macOS and Windows): `f` is handed the
    /// field's own ([`InputMenuLabels`]) to add to, or to leave for rows of
    /// the application's. A menu `f` leaves without rows does not open.
    #[must_use]
    pub fn context_menu(
        mut self,
        f: impl Fn(MenuBuilder, &mut Window, &mut App) -> MenuBuilder + 'static,
    ) -> Self {
        self.own.menu = Some(Rc::new(f));
        self
    }

    /// `element` inside the frame after the text, drawn as it is given in a
    /// disabled field too; dropped where the field is component's own
    /// ([`Self::frames`]).
    pub(crate) fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// The field as an editable combo box's with this `arrow`, ringed by
    /// `combo_box.edit_focus` where the theme states it, else by
    /// `input.field`'s focus.
    pub(super) fn editing_beside(mut self, arrow: Beside) -> Self {
        self.own.edit = Some(arrow);
        self
    }

    /// Whether the text is invalid: the frame's line is then drawn in
    /// gpui-component's `danger`, as its search panel draws the field of an
    /// invalid regular expression (`input/search.rs`, `Render for
    /// SearchPanel`).
    pub(super) fn invalid(mut self, invalid: bool) -> Self {
        self.own.invalid = invalid;
        self
    }

    /// The application's own decorations of the text, kept beside the
    /// selected text's.
    #[must_use]
    pub fn decorations(mut self, decorations: Vec<TextDecoration>) -> Self {
        self.own.decorations = decorations;
        self
    }

    /// Disabled or not; a field the application disabled on its state is
    /// drawn disabled too.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.own.disabled = disabled;
        self
    }

    /// Whether the theme `r` frames a single-line field, or a text area
    /// where `area`: its part (`input.field`, `text_area.field`) states
    /// every look the field can be in, at rest, focused, focused by a key
    /// and disabled, each hovered and pressed too, in a form a
    /// [`PartFrame`] draws. Where it does not, the field is component's
    /// own.
    #[must_use]
    pub fn frames(r: &ResolvedTheme, area: bool) -> bool {
        if area { Kind::Area } else { Kind::Line }.frames(r)
    }
}

/// What the layer reads and sets of a field's state: gpui-component's
/// single-line and multi-line states, which share gpui-base's engine.
trait FieldState: gpui::Focusable + Sized {
    fn is_off(&self) -> bool;
    fn is_read_only(&self) -> bool;
    /// Starts the caret's blink again, shown, where the field has the
    /// focus (gpui-base's `InputState::focus`, which does so).
    fn restart_blink(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn selection_focused(&self, window: &Window, cx: &App) -> bool;
    fn selected(&self) -> std::ops::Range<usize>;
    /// What starts the caret's blink again; not whether the field is enabled
    /// and its window active.
    fn caret_seen(&self, window: &Window, cx: &App) -> caret::Seen;
    /// Where gpui-base laid the caret in this frame, once it laid the field.
    fn caret_box(&self) -> Option<caret::CaretBox>;
    /// Whether the field is empty, so that its placeholder is drawn.
    fn shows_placeholder(&self) -> bool;
    /// The placeholder the field draws itself ([`placeholder_apart`]).
    fn placeholder_apart(&self) -> Option<SharedString>;
    /// Whether the field masks its text and the whole of it is selected.
    fn masked_all_selected(&self) -> bool;
    fn restyle(&mut self, style: InputEditorStyle);
    fn decorate(&mut self, decorations: Vec<TextDecoration>, cx: &mut Context<Self>);
    /// Sets what a right click on the field opens in place of component's
    /// menu.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn menu_on_right_click(&mut self, handler: field_menu::Handler);
    /// The misspelled word the context menu was opened on.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn misspelling(&self, cx: &App) -> Option<gpui_base::input::Misspelling>;
}

impl FieldState for InputState {
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn menu_on_right_click(&mut self, handler: field_menu::Handler) {
        self.on_context_menu(handler);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn misspelling(&self, cx: &App) -> Option<gpui_base::input::Misspelling> {
        self.context_menu_misspelling(cx)
    }
    fn is_off(&self) -> bool {
        self.presentation().is_disabled()
    }
    fn is_read_only(&self) -> bool {
        self.presentation().is_readonly()
    }
    fn restart_blink(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.focus_handle(cx).is_focused(window) {
            self.focus(window, cx);
        }
    }
    fn selection_focused(&self, window: &Window, cx: &App) -> bool {
        self.has_selection_focus(window, cx)
    }
    fn selected(&self) -> std::ops::Range<usize> {
        self.selected_range()
    }
    fn caret_seen(&self, window: &Window, cx: &App) -> caret::Seen {
        caret::Seen {
            focused: self.focus_handle(cx).is_focused(window),
            selected: self.selected_range(),
            length: self.text().len(),
            carets: self.selections().len(),
        }
    }
    fn caret_box(&self) -> Option<caret::CaretBox> {
        self.prepaint_caret_geometry()
            .map(|caret| (caret.cursor_bounds(), caret.input_bounds()))
    }
    fn shows_placeholder(&self) -> bool {
        self.text().len() == 0
    }
    fn placeholder_apart(&self) -> Option<SharedString> {
        placeholder_apart(self)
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
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn menu_on_right_click(&mut self, handler: field_menu::Handler) {
        self.on_context_menu(handler);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn misspelling(&self, cx: &App) -> Option<gpui_base::input::Misspelling> {
        self.context_menu_misspelling(cx)
    }
    fn is_off(&self) -> bool {
        self.presentation().is_disabled()
    }
    fn is_read_only(&self) -> bool {
        self.presentation().is_readonly()
    }
    fn restart_blink(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.focus_handle(cx).is_focused(window) {
            self.focus(window, cx);
        }
    }
    fn selection_focused(&self, window: &Window, cx: &App) -> bool {
        self.has_selection_focus(window, cx)
    }
    fn selected(&self) -> std::ops::Range<usize> {
        self.selected_range()
    }
    fn caret_seen(&self, window: &Window, cx: &App) -> caret::Seen {
        caret::Seen {
            focused: self.focus_handle(cx).is_focused(window),
            selected: self.selected_range(),
            length: self.text().len(),
            carets: self.selections().len(),
        }
    }
    fn caret_box(&self) -> Option<caret::CaretBox> {
        self.prepaint_caret_geometry()
            .map(|caret| (caret.cursor_bounds(), caret.input_bounds()))
    }
    fn shows_placeholder(&self) -> bool {
        self.text().len() == 0
    }
    /// None: a text area keeps its text at the left, Hebrew too (K246).
    fn placeholder_apart(&self) -> Option<SharedString> {
        None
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

/// An application's decorations, a disabled field's dimmed by `opacity`;
/// their letters' colour at twice that, the one gpui-base halves. gpui lays
/// a letters' colour below full alpha over the field's own
/// (`TextStyle::highlight`), so where twice `opacity` is below it the text
/// they cover fades out instead ([`dimming_fades`]); a colour the
/// application gave translucent lies over the field's disabled one, which is
/// dimmed already. `selected` is the selected text and the alpha its own
/// letters, which lie over these, fade to.
fn dimmed_decorations(
    mut decorations: Vec<TextDecoration>,
    selected: Option<(&std::ops::Range<usize>, f32)>,
    opacity: Option<f32>,
) -> Vec<TextDecoration> {
    // Twice it, as gpui-base halves a disabled field's letters.
    let share = match opacity {
        Some(opacity) => 2.0 * opacity,
        None => 1.0,
    };
    let fading = share < 1.0 || selected.is_some_and(|(_, alpha)| alpha < 1.0);
    let fades = if fading {
        dimming_fades(&decorations, selected, share.min(1.0))
    } else {
        Vec::new()
    };
    for TextDecoration { style, .. } in &mut decorations {
        if fading {
            style.fade_out = None;
        }
        let Some(opacity) = opacity else { continue };
        let at = |colour: Hsla| colour.opacity(opacity);
        if share >= 1.0
            && let Some(colour) = style.color.as_mut().filter(|colour| colour.a >= 1.0)
        {
            *colour = doubled(at(*colour));
        }
        style.background_color = style.background_color.map(at);
        if let Some(line) = style.underline.as_mut() {
            line.color = line.color.map(at);
        }
        if let Some(line) = style.strikethrough.as_mut() {
            line.color = line.color.map(at);
        }
    }
    decorations.extend(fades);
    decorations
}

/// What fades the text `decorations` cover out to `share` of its colour
/// where one of them letters it, on top of what the decorations fade it
/// themselves, each stretch once: gpui joins the fades of two decorations
/// over one text (`HighlightStyle::highlight`), which would dim it twice. The
/// text `selected` covers fades to the alpha told with it instead, or only as
/// the decorations do themselves where that is 1 or more.
fn dimming_fades(
    decorations: &[TextDecoration],
    selected: Option<(&std::ops::Range<usize>, f32)>,
    share: f32,
) -> Vec<TextDecoration> {
    let mut ends: Vec<usize> = decorations
        .iter()
        .map(|decoration| &decoration.range)
        .chain(selected.map(|(range, _)| range))
        .flat_map(|range| [range.start, range.end])
        .collect();
    ends.sort_unstable();
    ends.dedup();
    let stretches = ends.iter().zip(ends.iter().skip(1));
    stretches
        .filter_map(|(&start, &end)| {
            let over = decorations
                .iter()
                .filter(|over| over.range.start <= start && over.range.end >= end)
                .map(|over| over.style);
            let chosen = selected
                .filter(|(range, _)| range.start <= start && range.end >= end)
                .map(|(_, alpha)| alpha);
            let lettered = over
                .clone()
                .any(|style| style.color.is_some_and(|colour| colour.a >= 1.0));
            let own = over
                .fold(HighlightStyle::default(), HighlightStyle::highlight)
                .fade_out;
            // What is left of the text's colour, where anything but the
            // decorations' own fades takes from it.
            let left = match chosen {
                Some(alpha) => Some(alpha).filter(|alpha| *alpha < 1.0),
                None => Some(share).filter(|_| lettered),
            };
            let faded = match (left, own) {
                (Some(left), Some(faded)) => 1.0 - (1.0 - faded) * left,
                (Some(left), None) => 1.0 - left,
                (None, own) => own?,
            };
            let style = HighlightStyle {
                fade_out: Some(faded),
                ..HighlightStyle::default()
            };
            Some(TextDecoration::new(start..end, style))
        })
        .collect()
}

/// Which field's parts a frame and its letters are read from.
#[derive(Clone, Copy)]
enum Kind {
    Line,
    /// An editable combo box's: the line's, with its own corners
    /// (`super::drop_down::edit_corners`).
    Edit,
    Area,
}

impl Kind {
    fn part(self, r: &ResolvedTheme, state: WidgetState) -> PartStyle {
        match self {
            Self::Line => r.input.field(state),
            Self::Edit => {
                let mut part = r.input.field(state);
                if let Some(own) = super::drop_down::edit_corners(r, state) {
                    part.corners = own;
                    part.stated |= native_theme::PartStated::CORNERS;
                }
                part
            }
            Self::Area => r.text_area.field(state),
        }
    }

    fn home(self) -> &'static str {
        match self {
            Self::Line | Self::Edit => "input.field",
            Self::Area => "text_area.field",
        }
    }

    /// [`TextField::frames`].
    fn frames(self, r: &ResolvedTheme) -> bool {
        [
            WidgetState::NONE,
            WidgetState::FOCUSED,
            WidgetState::FOCUS_VISIBLE,
            WidgetState::DISABLED,
        ]
        .into_iter()
        .all(|state| {
            PartFrame::answering(
                self.home(),
                &FrameParts::of(state, |s| self.part(r, s)),
                self.home(),
            )
            .is_ok()
        })
    }

    /// What dims a disabled field's parts.
    fn dim(self, r: &ResolvedTheme) -> Dim {
        let opacity = match self {
            Self::Line | Self::Edit => r.input.disabled_opacity,
            Self::Area => r.text_area.disabled_opacity,
        };
        Dim::by(r, opacity)
    }

    /// [`Self::part`] as it is drawn.
    fn drawn(self, r: &ResolvedTheme, state: WidgetState) -> PartStyle {
        self.dim(r).part(state, |s| self.part(r, s))
    }

    /// The frame's looks at `state` and the fades between them; a disabled
    /// field's stays at rest but where the theme states Qt's line edit
    /// (`input.interaction` `QLineEdit`), as gpui-component's `Input` has no
    /// hovered look. In each the line is in `line`, where given, in place of
    /// its own.
    fn looks(
        self,
        r: &ResolvedTheme,
        state: WidgetState,
        line: Option<Hsla>,
    ) -> (FrameParts, Option<Fading>) {
        let drawn = move |r: &ResolvedTheme, s: WidgetState| {
            let part = self.drawn(r, s);
            match line {
                Some(colour) => super::frame::lined_in(part, colour),
                None => part,
            }
        };
        let part = |s| drawn(r, s);
        if state.contains(WidgetState::DISABLED) && Toolkit::input(r) != Some(Toolkit::Qt) {
            return (FrameParts::inert(state, false, part), None);
        }
        (FrameParts::of(state, part), Fading::of(r, state, drawn))
    }

    /// `dim` for what stands on the field's fill at `state`, over the window's
    /// background.
    fn on_field(self, dim: Dim, r: &ResolvedTheme, state: WidgetState) -> Dim {
        dim.on(state, r.colors.window.background, |s| self.part(r, s))
    }

    /// [`Self::on_field`] for the selected text, which stands on the
    /// selection's fill in the field.
    fn on_selection(self, r: &ResolvedTheme, state: WidgetState) -> Dim {
        let field = super::dim::ground_of(r, [self.drawn(r, state)]);
        let fill = crate::hsla(r.colors.text_selection.background);
        self.dim(r).on(state, field, |_| {
            super::frame::or_filled(PartStyle::default(), fill)
        })
    }

    /// [`Self::text`]'s colour as it is drawn.
    fn ink(self, r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
        let dim = self.on_field(self.dim(r), r, state);
        crate::text_color_of(&dim.text(state, |s| self.text(r, s)))
    }

    fn rings(self) -> RingHomes {
        match self {
            Self::Line | Self::Edit => RingHomes::INPUT,
            Self::Area => RingHomes::TEXT_AREA,
        }
    }

    fn text(self, r: &ResolvedTheme, state: WidgetState) -> native_theme::TextStyle {
        match self {
            Self::Line | Self::Edit => r.input.text(state),
            Self::Area => r.text_area.text(state),
        }
    }

    fn placeholder(self, r: &ResolvedTheme, state: WidgetState) -> native_theme::TextStyle {
        match self {
            Self::Line | Self::Edit => r.input.placeholder(state),
            Self::Area => r.text_area.placeholder(state),
        }
    }
}

/// The colours the layer letters a field at `state` with, a disabled
/// field's [`doubled`]: the text's and the placeholder's, each `None` where
/// the theme states none, the selected text's, the caret's and a misspelled
/// word's wave's where stated, the wave's before `dim`.
struct Letters {
    /// What dims a disabled field's selection and its waves, which no theme
    /// states a disabled look of.
    dim: Option<f32>,
    /// The row the text the field shows stands on, its placeholder's own
    /// while it is empty.
    row: Option<TextRow>,
    text: Option<Hsla>,
    placeholder: Option<Hsla>,
    /// The selected text's as `dim` leaves it on the selection's fill
    /// ([`Kind::on_selection`]).
    selected_drawn: Hsla,
    caret: Hsla,
    spelling: Option<Hsla>,
    /// The placeholder the field draws itself and its colour, as gpui-base
    /// would draw it ([`placeholder_apart`]).
    apart: Option<(SharedString, Hsla)>,
}

impl Letters {
    fn of(r: &ResolvedTheme, kind: Kind, state: WidgetState, empty: bool) -> Self {
        let off = state.contains(WidgetState::DISABLED);
        let shown = |colour: Hsla| if off { doubled(colour) } else { colour };
        let row = match kind {
            Kind::Line | Kind::Edit if empty => TextRow::of(&r.input, &kind.placeholder(r, state)),
            Kind::Line | Kind::Edit => TextRow::of(&r.input, &kind.text(r, state)),
            Kind::Area => None,
        };
        let dim = kind.on_field(kind.dim(r), r, state);
        let placeholder = dim.text(state, |s| kind.placeholder(r, s));
        let dim = dim.at(state);
        let selected = crate::hsla(r.colors.text_selection.foreground);
        Self {
            dim,
            row,
            text: kind.ink(r, state).map(shown),
            placeholder: crate::text_color_of(&placeholder).map(shown),
            selected_drawn: shown(kind.on_selection(r, state).faded_at(state, selected)),
            caret: crate::hsla(r.colors.caret),
            spelling: r.colors.spelling_error.map(crate::hsla),
            apart: None,
        }
    }

    /// `own`, the application's decorations, and the one that letters the
    /// selected text, `selected`, over them. At full alpha its colour takes
    /// the place of any under it (gpui's `Hsla::blend`), so a translucent
    /// one is given opaque, and the text it covers fades out to its alpha.
    fn decorations(
        &self,
        own: Vec<TextDecoration>,
        selected: Option<std::ops::Range<usize>>,
    ) -> Vec<TextDecoration> {
        let alpha = self.selected_drawn.a;
        let chosen = selected.as_ref().map(|range| (range, alpha));
        let mut all = dimmed_decorations(own, chosen, self.dim);
        all.extend(selected.map(|range| {
            let style = HighlightStyle {
                color: Some(Hsla {
                    a: alpha.max(1.0),
                    ..self.selected_drawn
                }),
                ..HighlightStyle::default()
            };
            TextDecoration::new(range, style)
        }));
        all
    }

    /// gpui-component's editor style (`Input::render`) with these colours
    /// over it.
    fn style(&self, cx: &App) -> InputEditorStyle {
        let t = cx.theme();
        let status = &t.highlight_theme.style.status;
        let at = |colour| colour_at(colour, self.dim);
        InputEditorStyle {
            foreground: t.foreground,
            muted_foreground: self.placeholder.unwrap_or(t.muted_foreground),
            background: t
                .highlight_theme
                .style
                .editor_background
                .unwrap_or_else(|| t.input_background()),
            border: t.border,
            selection: at(t.selection),
            caret: self.caret,
            diagnostics: DiagnosticColors {
                error: at(self.spelling.unwrap_or_else(|| status.error(cx))),
                warning: at(status.warning(cx)),
                info: at(status.info(cx)),
                hint: at(status.hint(cx)),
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
    /// Whether the two stand beside each other, a plus and a minus in the
    /// arrows' places.
    row: bool,
    /// The plus's and the minus's stated size.
    sign: Option<f32>,
    /// The buttons' boxes, where the theme states them.
    face: Option<StepBox>,
    rest: Option<Hsla>,
    hovered: Option<Hsla>,
    pressed: Option<Hsla>,
    bound: Option<Hsla>,
    /// Where the two stand, and their sizes.
    buttons: Option<StepButtons>,
    /// The most component's chevron is drawn at where no mark is:
    /// [`chevron_side`].
    chevron: Option<f32>,
    /// The fades the theme states for the arrow's colour, drawn where it is
    /// a mark.
    fades: Option<Tint>,
    /// How a disabled field's chevron of several colours is drawn.
    own: OwnColours,
    /// Where the arrow states no colour.
    ground: Option<StepGround>,
}

/// What component's step button is filled with (`input/number_input.rs`,
/// `RenderOnce for NumberInput`): its `input`, which the field's line of one
/// colour is ([`crate::input_color`]), at [`STEP_HOVER`] under the pointer
/// and [`STEP_ACTIVE`] pressed, its outer corner inside the field's.
struct StepGround {
    line: Hsla,
    radius: Pixels,
}

const STEP_HOVER: f32 = 0.4;
const STEP_ACTIVE: f32 = 0.6;

impl StepGround {
    fn of(r: &ResolvedTheme) -> Option<Self> {
        let stated = |state| r.input.step_arrow(state).stated;
        if stated(WidgetState::NONE).contains(IconStated::COLOR) {
            return None;
        }
        let field = r.input.field(WidgetState::NONE);
        let radius = crate::radius_of(&field).filter(|radius| radius.is_finite());
        let line = line_width(&field).filter(|width| width.is_finite());
        Some(Self {
            line: crate::input_color(r)?,
            radius: px((radius? - line?).max(0.0)),
        })
    }
}

/// The width of the line of `field`, the widest side's where they differ
/// (macos-monterey's in the dark, a colour a side); `None` where the theme
/// states no line.
fn line_width(field: &PartStyle) -> Option<f32> {
    crate::stroke_width_of(field).or_else(|| {
        let sides = crate::stroke_sides(field, "input.field").ok()??;
        sides
            .into_iter()
            .flatten()
            .map(|(_, width)| width)
            .reduce(f32::max)
    })
}

/// The colours of a step's arrow under `r` at rest, hovered and pressed. The
/// tests' read: a chevron is a picture their windows have no assets for.
#[cfg(test)]
pub(super) fn step_inks(r: &ResolvedTheme) -> [Option<Hsla>; 3] {
    let steps = Steps::of(r, WidgetState::NONE);
    [steps.rest, steps.hovered, steps.pressed]
}

/// The colours of a step's arrow in a field at `state` under `r`, at rest and
/// at its bound. The tests' read, as [`step_inks`].
#[cfg(test)]
pub(super) fn bound_inks(r: &ResolvedTheme, state: WidgetState) -> [Option<Hsla>; 2] {
    let steps = Steps::of(r, state);
    [steps.rest, steps.bound]
}

/// The most component's chevron is drawn at in a step button under `r`:
/// the step's height, so no chevron overflows its step; a step half the
/// column's height where `input.step_buttons` states one, else half the
/// field's stated height inside its line. `None` where `r` states neither: no
/// limit. Where the steps stand beside each other, a button's whole height,
/// at most its width.
fn chevron_side(r: &ResolvedTheme) -> Option<f32> {
    match r.input.step_buttons {
        Some(StepButtons::Row {
            button_width,
            button_height,
            ..
        }) => Some(button_height.min(button_width)),
        Some(StepButtons::Column { height, .. }) => Some(height / 2.0),
        _ => {
            let field = r.input.field(WidgetState::NONE);
            field.min_size[1]
                .zip(line_width(&field))
                .map(|(height, line)| (height - line - line).max(0.0) / 2.0)
        }
    }
}

/// Component's chevron `name` at its own size, the size of the text it is
/// drawn in (gpui-component's `Icon`), at most `limit` where given: the
/// theme's icon set's where an installed `WidgetIcons` handle serves it, a
/// picture as an image in its own colours (`WidgetIcons::icon`), drawn as
/// `own` says, else component's glyph.
fn chevron(name: IconName, limit: Option<f32>, own: OwnColours) -> gpui::AnyElement {
    StepChevron { name, limit, own }.into_any_element()
}

/// [`chevron`]'s element, which reads the text size it is drawn in.
#[derive(IntoElement)]
struct StepChevron {
    name: IconName,
    limit: Option<f32>,
    own: OwnColours,
}

impl RenderOnce for StepChevron {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let own = window.text_style().font_size.to_pixels(window.rem_size());
        let side = self.limit.map_or(own, |limit| own.min(px(limit)));
        crate::icons::WidgetIcons::icon(self.name, side).own_colours(self.own)
    }
}

/// The size and the stroke `input.step_arrow` states for its arrow at rest
/// (`arrow`); `None` where it states either not.
fn step_arrow_size(arrow: &IconStyle) -> Option<(f32, f32)> {
    let size = arrow
        .stated
        .contains(IconStated::SIZE)
        .then_some(arrow.size)?;
    let stroke = arrow
        .stated
        .contains(IconStated::STROKE_WIDTH)
        .then_some(arrow.stroke_width)
        .flatten()?;
    Some((size, stroke))
}

impl Steps {
    fn of(r: &ResolvedTheme, state: WidgetState) -> Self {
        let kind = Kind::Line;
        // An enabled field's fill is not dimmed under an arrow at its bound.
        let off = state.contains(WidgetState::DISABLED);
        let stand = move |dim: Dim, r: &ResolvedTheme, at: WidgetState| match off {
            true => Kind::Line.on_field(dim, r, at),
            false => dim,
        };
        // A disabled field's opacity lies over its buttons' own fade.
        let over = move |dim: Dim| if off { dim.over_fades() } else { dim };
        let arrow = move |r: &ResolvedTheme, state: WidgetState| {
            let dim = over(stand(Kind::Line.dim(r), r, state));
            dim.icon_beside(state, |s| r.input.step_arrow(s), |s| r.input.text(s))
        };
        let colour = |extra: WidgetState| {
            let icon = arrow(r, state | extra);
            // component's button's, where the arrow has none: a button's at
            // rest does not answer the pointer on its label.
            let text = || {
                let at = (state | extra) & WidgetState::DISABLED;
                let dim = stand(Dim::by(r, r.button.disabled_opacity), r, at);
                crate::text_color_of(&dim.text(at, |s| r.button.label(s)))
            };
            icon.stated
                .contains(IconStated::COLOR)
                .then(|| crate::icon_color(&icon))
                .or_else(|| text().map(|text| crate::at_icon_opacity(&icon, text)))
        };
        let rest = arrow(r, state);
        let own = if state.contains(WidgetState::DISABLED) {
            over(kind.dim(r)).own_colours(state, |s| r.input.step_arrow(s))
        } else {
            OwnColours::default()
        };
        let row = step_box::is_row(r);
        // The arrow is no sign of a row's buttons.
        let arrow_mark = r.marks.arrow.clone().filter(|_| !row);
        let mark = match (arrow_mark, step_arrow_size(&rest)) {
            (Some(mark), Some((size, stroke))) => Some((mark, size, stroke)),
            _ => None,
        };
        let marked = mark.is_some();
        // One gpui cannot draw is named (`TextField::step_button_unmapped`).
        let face = Self::boxed(r, state).filter(|face| face.drawable(row).is_ok());
        Self {
            mark,
            row,
            sign: Some(rest.size)
                .filter(|size| *size > 0.0 && row && rest.stated.contains(IconStated::SIZE)),
            // A box the theme states stands in the place of component's.
            ground: StepGround::of(r).filter(|_| face.is_none()),
            face,
            rest: colour(WidgetState::NONE),
            hovered: colour(WidgetState::HOVER),
            pressed: colour(WidgetState::PRESSED),
            bound: colour(WidgetState::DISABLED),
            buttons: r.input.step_buttons,
            chevron: chevron_side(r),
            fades: Tint::of(r, state, arrow)
                .filter(|_| marked && rest.stated.contains(IconStated::COLOR))
                .map(Tint::disabled_by_text),
            own,
        }
    }

    /// The buttons' boxes `r` states for a field at `state`, a disabled
    /// field's opacity over their own fade, as over the arrows'.
    fn boxed(r: &ResolvedTheme, state: WidgetState) -> Option<StepBox> {
        let off = state.contains(WidgetState::DISABLED);
        StepBox::of(r, state, |at| {
            let dim = Kind::Line.dim(r);
            let dim = if off {
                Kind::Line.on_field(dim, r, at).over_fades()
            } else {
                dim
            };
            dim.part(at, |s| r.input.step_button(s))
        })
    }

    /// The room the buttons take from the value at the trailing end: the
    /// column's width, or both of a row's, and its distance from the field's
    /// edge where stated, else a button's `w_8`, component's `min_w_8`.
    fn room(&self) -> gpui::Length {
        match self.buttons {
            Some(StepButtons::Column { inset, width, .. }) => px(inset + width).into(),
            Some(StepButtons::Row {
                inset,
                button_width,
                ..
            }) => px(inset + button_width + button_width).into(),
            _ => gpui::rems(2.).into(),
        }
    }

    /// `button` lettered with its arrow pointing `to`, placed in the column:
    /// out of base's flow, at the trailing end of the box base lays its
    /// parts in, the right or where `rtl` the left, the increment above the
    /// middle and the decrement below it, in the column's place and size
    /// where stated, else a step each half the box's height, `w_8` wide.
    /// Base lays its column of `controls_right` in a row it does not mirror
    /// (`number_input.rs`, `RenderOnce for NumberInput`). Where the theme
    /// states the two beside each other it is lettered with a plus or a
    /// minus, as an icon of the application's set or component's own, and
    /// placed as [`step_box::beside`] says.
    fn letter(&self, button: gpui_base::Button, to: Placement, rtl: bool) -> gpui_base::Button {
        let name = match (self.row, to) {
            (false, Placement::Top) => IconName::ChevronUp,
            (false, _) => IconName::ChevronDown,
            (true, Placement::Top) => IconName::Plus,
            (true, _) => IconName::Minus,
        };
        let glyph = match (&self.mark, self.sign) {
            (Some((mark, size, stroke)), _) => Mark::in_text_colour(mark, px(*size), px(*stroke))
                .pointing(to)
                .into_any_element(),
            (None, Some(size)) => crate::icons::WidgetIcons::icon(name, px(size))
                .own_colours(self.own)
                .into_any_element(),
            (None, None) => chevron(name, self.chevron, self.own),
        };
        // By its fades the arrow takes its own colour as it is painted, and
        // the button's tells it only whether it stands at its bound
        // ([`Tint::disabled_by_text`]).
        let (rest, hovered, pressed) = match self.fades {
            Some(_) => (Some(gpui::transparent_black()), None, None),
            None => (self.rest, self.hovered, self.pressed),
        };
        let bound = self.bound;
        let (selector, glyph_selector) = match to {
            Placement::Top => ("native-step-up", "native-step-up-glyph"),
            _ => ("native-step-down", "native-step-down-glyph"),
        };
        let glyph = div()
            .flex()
            .debug_selector(move || glyph_selector.into())
            .child(glyph);
        let glyph = match &self.fades {
            Some(tint) => PartFrame::clear("ink")
                .tinting(tint.clone())
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(glyph)
                .into_any_element(),
            None => glyph.into_any_element(),
        };
        button
            .debug_selector(move || selector.into())
            .flex()
            .items_center()
            .justify_center()
            .when_some(rest, |button, colour| button.text_color(colour))
            .map(|button| {
                let fill = |share| self.ground.as_ref().map(|own| own.line.opacity(share));
                let (under, down) = (fill(STEP_HOVER), fill(STEP_ACTIVE));
                button
                    .when_some(hovered, |button, colour| {
                        button.hover(move |style| match under {
                            Some(fill) => style.text_color(colour).bg(fill),
                            None => style.text_color(colour),
                        })
                    })
                    .when_some(pressed, |button, colour| {
                        button.active(move |style| match down {
                            Some(fill) => style.text_color(colour).bg(fill),
                            None => style.text_color(colour),
                        })
                    })
            })
            .when_some(self.ground.as_ref(), |button, own| match (to, rtl) {
                // The last of a row is at both of the field's end corners.
                (Placement::Top, false) if self.row => button.rounded_r(own.radius),
                (Placement::Top, true) if self.row => button.rounded_l(own.radius),
                _ if self.row => button,
                (Placement::Top, false) => button.rounded_tr(own.radius),
                (Placement::Top, true) => button.rounded_tl(own.radius),
                (_, false) => button.rounded_br(own.radius),
                (_, true) => button.rounded_bl(own.radius),
            })
            .when_some(bound, |button, colour| {
                button.styles(move |styles| styles.disabled(|style| style.text_color(colour)))
            })
            .when(self.face.is_some(), |button| {
                button.styles(|styles| styles.disabled(step_box::at_bound))
            })
            .map(|button| match self.buttons {
                Some(StepButtons::Row {
                    inset,
                    button_width,
                    button_height,
                }) => step_box::beside(button, to, rtl, [inset, button_width, button_height]),
                _ => self.above(button, to, rtl),
            })
            .children(
                self.face
                    .as_ref()
                    .map(|face| face.of_button(to, rtl, self.row)),
            )
            .child(glyph)
    }

    /// `button` in the column, above or below the other one.
    fn above(&self, button: gpui_base::Button, to: Placement, rtl: bool) -> gpui_base::Button {
        let button = match to {
            Placement::Top => button.absolute().bottom(relative(0.5)),
            _ => button.absolute().top(relative(0.5)),
        };
        match self.buttons {
            Some(StepButtons::Column {
                inset,
                width,
                height,
            }) => {
                let button = button.w(px(width)).h(px(height / 2.0)).max_h(relative(0.5));
                if rtl {
                    button.left(px(inset))
                } else {
                    button.right(px(inset))
                }
            }
            _ => {
                let button = match to {
                    Placement::Top => button.top_0(),
                    _ => button.bottom_0(),
                }
                .w_8();
                if rtl {
                    button.left_0()
                } else {
                    button.right_0()
                }
            }
        }
    }
}

/// Under `input.interaction` `QLineEdit` a focus by Tab selects all the
/// single-line field's text (kde-more.md K957: Tab into a `QLineEdit`
/// selected its whole text), and so does Shift+Tab, the wrap round past
/// the last or the first stop included (K1157); a Tab or Shift+Tab that
/// lands on the field already focused changes nothing (K1163), as no focus
/// comes. Only Tab or Shift+Tab, the last keystroke before the focus, with no
/// other modifier: a click, Escape handing the focus back from a popup, a
/// mnemonic's buddy and the other ways in keep gpui-component's own caret.
fn tab_selects_all(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    let stated = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
        r.input.interaction == Some(native_theme::InputInteraction::QLineEdit)
    });
    if !stated {
        return;
    }
    let key = ElementId::NamedInteger("native-tab-selects-all".into(), state.entity_id().as_u64());
    window.use_keyed_state(key, cx, |window, cx| {
        let by_tab = Rc::new(Cell::new(false));
        let seen = by_tab.clone();
        // Heard before the keystroke is dispatched, so before the focus it
        // moves.
        let keys = cx.intercept_keystrokes(move |event, _, _| {
            let modifiers = event.keystroke.modifiers;
            let plain = !modifiers.modified() || modifiers == gpui::Modifiers::shift();
            seen.set(event.keystroke.key == "tab" && plain);
        });
        let focus = cx.subscribe_in(
            state,
            window,
            move |_, input: &Entity<InputState>, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Focus)
                    && window.last_input_was_keyboard()
                    && by_tab.get()
                {
                    let length = input.read(cx).value().len();
                    input.update(cx, |input, cx| input.set_selected_range(0..length, cx));
                }
            },
        );
        (keys, focus)
    });
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            own,
            trailing,
        } = self;
        let disabled = own.disabled;
        match field {
            Field::Time(state) => time_field(&state, disabled, window, cx),
            Field::Input(state, input) => {
                tab_selects_all(&state, window, cx);
                let mut input = (*input)
                    .bordered(false)
                    .focus_bordered(false)
                    .disabled(disabled);
                let rtl = LayoutDirection::global(cx).is_rtl();
                let apart = states_font(input.style());
                let side = own_side(&state, apart, cx);
                let own = Own {
                    controls: trailing.is_some(),
                    ..own
                };
                let appkit = Toolkit::installed(cx, Toolkit::input) == Some(Toolkit::AppKit);
                if appkit {
                    super::keys::claim(cx);
                }
                let kind = match own.edit {
                    Some(_) => Kind::Edit,
                    None => Kind::Line,
                };
                layered(&state, kind, own, apart, window, cx, |letters| {
                    let mut input = input
                        .bg(gpui::transparent_black())
                        .border_color(gpui::transparent_black())
                        .when_some(letters.and_then(|l| l.text), |input, colour| {
                            input.text_color(colour)
                        });
                    if let Some(side) = side.filter(|_| letters.is_some()) {
                        input.text_style().text_align.get_or_insert(side);
                    }
                    let style = input.style().clone();
                    let row = letters.and_then(|l| l.row);
                    let input = on_row(input, &style, Laid::Editor, row);
                    let apart = letters.and_then(|l| l.apart.clone());
                    let input = with_placeholder_apart(input, &state, &style, apart);
                    let input = if appkit {
                        moving_as_macos(input)
                    } else {
                        input
                    };
                    match trailing.filter(|_| letters.is_some()) {
                        Some(trailing) => div()
                            .flex()
                            .when(rtl, |row| row.flex_row_reverse())
                            .w_full()
                            .child(div().flex_1().min_w_0().child(input))
                            .child(trailing)
                            .into_any_element(),
                        None => input,
                    }
                })
            }
            Field::Area(state, area) => {
                let mut area = (*area)
                    .with_size(area_edge::SIZE)
                    .bordered(false)
                    .disabled(disabled);
                let nearer = ThemeSource::of(cx)
                    .and_then(|ThemeSource::Next(r)| area_edge::Nearer::of(r, &mut area));
                let own = Own {
                    controls: true,
                    ..own
                };
                layered(&state, Kind::Area, own, false, window, cx, |letters| {
                    let area = area
                        .bg(gpui::transparent_black())
                        .border_color(gpui::transparent_black())
                        .when_some(letters.and_then(|l| l.text), |area, colour| {
                            area.text_color(colour)
                        });
                    match nearer.filter(|_| letters.is_some()) {
                        Some(nearer) => nearer.lay(&state, area),
                        None => area.into_any_element(),
                    }
                })
            }
            Field::Number(state, label) => number_field(&state, label, None, own, window, cx),
            Field::Spin(spin, label) => {
                spin.update(cx, |spin, cx| spin.sync(window, cx));
                let state = spin.read(cx).input().clone();
                number_field(&state, label, Some(spin), own, window, cx)
            }
        }
    }
}

/// The side the text of the field over `state` and its caret stand at: the
/// text's own direction's ([`reads_right_to_left`]); the left where it has
/// no strong letter, an empty field's too. Qt's line edit takes its
/// direction from its text, not from the layout, so Latin and figures stay
/// at the left from right to left too, and so does an empty field's caret,
/// as the placeholder is no text of the line's: `QLineEdit` draws it
/// apart, by its own direction (kde-more.md K246), and so does the field
/// where it can (`apart`, [`placeholder_apart`]). Where it cannot, an empty
/// field stands at its placeholder's side, the caret with it. All of it
/// where the theme states Qt's line edit ([`line_edit`]); elsewhere `None`,
/// gpui-base's own side.
fn own_side(state: &Entity<InputState>, apart: bool, cx: &App) -> Option<gpui::TextAlign> {
    if !line_edit(cx) {
        return None;
    }
    let state = state.read(cx);
    let text = state.value();
    let right = if text.is_empty() && !apart {
        reads_right_to_left(state.presentation().placeholder())
    } else {
        reads_right_to_left(&text)
    };
    Some(if right {
        gpui::TextAlign::Right
    } else {
        gpui::TextAlign::Left
    })
}

/// Whether the theme states a single-line field as Qt's line edit
/// (`input.interaction` `QLineEdit`, kde-breeze's; K246, K264).
pub(super) fn line_edit(cx: &App) -> bool {
    ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
        r.input.interaction == Some(native_theme::InputInteraction::QLineEdit)
    })
}

/// Whether `style`, a field's, states the size and the line of its text, as
/// `geometry::input`'s does: the field can then draw its placeholder in the
/// font gpui-base lays its text in, which it cannot read otherwise
/// (component's `Input::render` sizes the text by the field's own `Size`).
fn states_font(style: &gpui::StyleRefinement) -> bool {
    style.text.font_size.is_some() && style.text.line_height.is_some()
}

/// Whether `text` reads right to left: the Unicode bidirectional class of
/// its first strong letter is right to left (the rule by which KDE's field
/// takes a mixed text's direction: K1077, the first strong letter decides;
/// K246 read texts of one direction).
fn reads_right_to_left(text: &str) -> bool {
    use unicode_bidi::{BidiClass, bidi_class};
    let first = text.chars().find_map(|c| match bidi_class(c) {
        BidiClass::L => Some(false),
        BidiClass::R | BidiClass::AL => Some(true),
        _ => None,
    });
    first == Some(true)
}

/// The placeholder of the empty field over `state` where it reads right to
/// left, which the field draws itself at the right end of the text's box
/// ([`with_placeholder_apart`]): gpui-base lays a single line's placeholder
/// and its caret with one alignment (`input/base/element.rs`,
/// `TextElement::prepaint`, each line's `align` the state's `text_align`),
/// where Qt draws the placeholder by its own direction and the caret by the
/// empty line's (K246).
fn placeholder_apart(state: &InputState) -> Option<SharedString> {
    if state.text().len() != 0 {
        return None;
    }
    let placeholder = state.presentation().placeholder().clone();
    reads_right_to_left(&placeholder).then_some(placeholder)
}

/// `field`, the field over `state` laid with the style `style`, and over
/// it, where the field draws its placeholder itself (`apart`), that text in
/// its colour, ended at the right end of the box gpui-base lays the field's
/// text in (`InputState::text_bounds`), on that box's line in the field's
/// text style, as gpui-base lays a line aligned to the right
/// (`input/base/element.rs`, `TextElement::paint`).
fn with_placeholder_apart(
    field: AnyElement,
    state: &Entity<InputState>,
    style: &gpui::StyleRefinement,
    apart: Option<(SharedString, Hsla)>,
) -> AnyElement {
    let Some((placeholder, colour)) = apart else {
        return field;
    };
    let state = state.clone();
    let text = gpui::StyleRefinement {
        text: style.text.clone(),
        ..gpui::StyleRefinement::default()
    };
    div()
        .relative()
        .size_full()
        .child(field)
        .child(
            canvas(
                // After the field, whose text's box this frame laid.
                move |_, window, cx| {
                    let text_box = state.read(cx).text_bounds()?;
                    let mut line = div();
                    line.style().refine(&text);
                    let mut line = line
                        .w(text_box.size.width)
                        .whitespace_nowrap()
                        .text_right()
                        .text_color(colour)
                        .child(placeholder.clone())
                        .into_any_element();
                    line.layout_as_root(text_box.size.map(Into::into), window, cx);
                    line.prepaint_at(text_box.origin, window, cx);
                    Some((line, text_box))
                },
                // Cut to the text's box, as gpui-base's own text is.
                |_, line, window, cx| {
                    if let Some((mut line, text_box)) = line {
                        let mask = gpui::ContentMask { bounds: text_box };
                        window.with_content_mask(Some(mask), |window| line.paint(window, cx));
                    }
                },
            )
            .absolute()
            .size_0(),
        )
        .into_any_element()
}

/// `input`, a text field of one line, with the keys macOS's moves its caret
/// by where gpui-base's are other ones (macos-rows.md F2I-1.1, F2I-1.5): Home
/// and End do nothing, Up and Down go to the text's start and end.
fn moving_as_macos(input: AnyElement) -> AnyElement {
    use gpui_component::input::{MoveDown, MoveToEnd, MoveToStart, MoveUp};
    div()
        .w_full()
        .key_context(super::keys::MAC_FIELD)
        .capture_action(|_: &MoveUp, window, cx| {
            cx.stop_propagation();
            window.dispatch_action(Box::new(MoveToStart), cx);
        })
        .capture_action(|_: &MoveDown, window, cx| {
            cx.stop_propagation();
            window.dispatch_action(Box::new(MoveToEnd), cx);
        })
        .child(input)
        .into_any_element()
}

/// The number field over `state`, its steps and wheel taken by `spin`
/// where given ([`TextField::number_field`]), else by gpui-base.
fn number_field(
    state: &Entity<InputState>,
    label: Option<SharedString>,
    spin: Option<Entity<NumberFieldState>>,
    own: Own,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let disabled = own.disabled;
    let off = disabled || state.read(cx).is_off();
    // A disabled field holds no arrow.
    if let Some(spin) = spin.as_ref().filter(|_| off) {
        spin.update(cx, |spin, _| spin.release());
    }
    let at_ends = spin
        .as_ref()
        .map_or((false, false), |spin| spin.read(cx).at_ends());
    let steps = ThemeSource::of(cx).map(|ThemeSource::Next(r)| {
        let at = if off {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        Rc::new(Steps::of(r, at))
    });
    let refinement =
        ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| crate::geometry::input(r).ok());
    let wheel = spin.clone().filter(|_| {
        !off && ThemeSource::of(cx)
            .is_some_and(|ThemeSource::Next(r)| r.input.wheel_steps == Some(true))
    });
    let field = state.clone();
    let rtl = LayoutDirection::global(cx).is_rtl();
    let apart = refinement.as_ref().is_some_and(states_font);
    let side = own_side(state, apart, cx);
    if spin.is_some() {
        super::keys::claim(cx);
    }
    let own = Own {
        controls: true,
        ..own
    };
    // The step modifier's keys step under Qt's rules alone; Up, Down, Page Up
    // and Page Down are the field's own under GNOME's and WinUI 3's, which
    // count the steps of a held key or take the typed text first, and
    // gpui-base's elsewhere. macOS's stepper was not measured.
    let toolkit = Toolkit::installed(cx, Toolkit::input);
    let qt = line_edit(cx);
    let winui = toolkit == Some(Toolkit::WinUi);
    let gtk = toolkit == Some(Toolkit::Gtk);
    let spin_keys = match toolkit {
        _ if qt => Some(super::keys::SPIN),
        Some(Toolkit::Gtk | Toolkit::WinUi) => Some(super::keys::SPIN_STEPS),
        _ => None,
    };
    layered(state, Kind::Line, own, apart, window, cx, move |letters| {
        let mut input = Input::new(&field)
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
        if let Some(side) = side.filter(|_| letters.is_some()) {
            input.text_style().text_align.get_or_insert(side);
        }
        let style = input.style().clone();
        let row = letters.and_then(|l| l.row);
        let input = on_row(input, &style, Laid::Editor, row);
        let apart = letters.and_then(|l| l.apart.clone());
        let input = with_placeholder_apart(input, &field, &style, apart);
        let spin_steps = spin.clone().map(|spin| {
            move |action: gpui_base::StepAction, window: &mut Window, cx: &mut App| {
                let count = NumberFieldState::steps_with(&window.modifiers(), cx);
                spin.update(cx, |spin, cx| {
                    let up = action == gpui_base::StepAction::Increment;
                    spin.step_asked(up, count, window, cx);
                });
            }
        });
        let number = gpui_base::NumberInput::new(&field)
            .when_some(label, |number, label| number.accessibility_label(label))
            .when_some(spin_steps, |number, steps| number.on_step(steps))
            .size_full()
            .disabled(disabled);
        let mut arrows = Vec::new();
        let places: Rc<ArrowPlaces> = Rc::default();
        let number = match steps {
            Some(steps) => {
                let room = steps.room();
                let value = div()
                    .debug_selector(|| "native-number-value".into())
                    .h_full()
                    .map(|value| if rtl { value.ml(room) } else { value.mr(room) })
                    .child(input);
                let number = number.input(value);
                match &spin {
                    // The field's own arrows, judged by its number: base
                    // judges its own by the text.
                    Some(spin) => {
                        let (high, low) = at_ends;
                        let arrow = |up, at_end| Arrow {
                            spin,
                            up,
                            off,
                            at_end,
                            gtk,
                            places: &places,
                        };
                        arrows.push(spin_arrow(&steps, arrow(true, high), rtl));
                        arrows.push(spin_arrow(&steps, arrow(false, low), rtl));
                        number.stepper(false).into_any_element()
                    }
                    None => {
                        let down = steps.clone();
                        number
                            .increment_button(move |b| steps.letter(b, Placement::Top, rtl))
                            .decrement_button(move |b| down.letter(b, Placement::Bottom, rtl))
                            .into_any_element()
                    }
                }
            }
            None => number.controls_right().input(input).into_any_element(),
        };
        let number = match wheel {
            Some(spin) => div()
                .relative()
                .size_full()
                .child(wheel_steps(spin).absolute().size_full())
                .child(number)
                .into_any_element(),
            None => number,
        };
        match spin {
            Some(spin) => div()
                .id(("native-spin", spin.entity_id()))
                .relative()
                .size_full()
                .when(!off, |field| keeps_before_deletions(field, &spin))
                .when_some(spin_keys.filter(|_| !off), |field, context| {
                    let keys = spin.clone();
                    field.key_context(context).on_key_down(
                        move |event: &gpui::KeyDownEvent, window, cx| {
                            if keys.update(cx, |spin, cx| spin.key(event, window, cx)) {
                                cx.stop_propagation();
                            }
                        },
                    )
                })
                // WinUI 3's Enter and Escape act as they are let go, and both
                // are the field's (windows.md E64).
                .when(!off && winui, |field| {
                    use gpui_component::input::{Enter, Escape};
                    let keys = spin.clone();
                    field
                        .capture_action(|_: &Enter, _, cx| cx.stop_propagation())
                        .capture_action(|_: &Escape, _, cx| cx.stop_propagation())
                        .on_key_up(move |event: &gpui::KeyUpEvent, window, cx| {
                            let key = event.keystroke.key.as_str();
                            if keys.update(cx, |spin, cx| spin.key_up(key, window, cx)) {
                                cx.stop_propagation();
                            }
                        })
                })
                .when(!off && qt, |field| {
                    let (ups, downs) = (spin.clone(), spin.clone());
                    field
                        .on_action(move |_: &super::keys::SpinLongUp, window, cx| {
                            ups.update(cx, |spin, cx| spin.long_step(true, window, cx));
                        })
                        .on_action(move |_: &super::keys::SpinLongDown, window, cx| {
                            downs.update(cx, |spin, cx| spin.long_step(false, window, cx));
                        })
                })
                .child(held_arrow(spin.clone(), places).absolute().size_full())
                .child(number)
                .children(arrows)
                .into_any_element(),
            None => number,
        }
    })
}

/// `field`, round a [`NumberFieldState`]'s text field, keeping its text and
/// selection before each deletion ([`NumberFieldState::edit_starts`]): in
/// the capture phase, ahead of the text field's own handling, and putting
/// the selection back after one the input's validator refused
/// ([`NumberFieldState::edit_ended`]).
fn keeps_before_deletions(
    field: gpui::Stateful<gpui::Div>,
    spin: &Entity<NumberFieldState>,
) -> gpui::Stateful<gpui::Div> {
    use gpui_component::input::{
        Backspace, Cut, Delete, DeleteToBeginningOfLine, DeleteToEndOfLine, DeleteToNextWordEnd,
        DeleteToPreviousWordStart,
    };
    fn keeps<A: gpui::Action>(
        field: gpui::Stateful<gpui::Div>,
        spin: &Entity<NumberFieldState>,
    ) -> gpui::Stateful<gpui::Div> {
        let spin = spin.clone();
        field.capture_action(move |_: &A, window, cx| {
            spin.update(cx, |spin, cx| spin.edit_starts(cx));
            let ended = spin.clone();
            window.defer(cx, move |_, cx| {
                ended.update(cx, |spin, cx| spin.edit_ended(cx));
            });
        })
    }
    let field = keeps::<Backspace>(field, spin);
    let field = keeps::<Delete>(field, spin);
    let field = keeps::<Cut>(field, spin);
    let field = keeps::<DeleteToBeginningOfLine>(field, spin);
    let field = keeps::<DeleteToEndOfLine>(field, spin);
    let field = keeps::<DeleteToNextWordEnd>(field, spin);
    keeps::<DeleteToPreviousWordStart>(field, spin)
}

/// Where a number field's up and down arrows were laid in the frame being
/// drawn.
#[derive(Default)]
struct ArrowPlaces {
    up: Cell<Option<gpui::Bounds<gpui::Pixels>>>,
    down: Cell<Option<gpui::Bounds<gpui::Pixels>>>,
}

impl ArrowPlaces {
    fn of(&self, up: bool) -> &Cell<Option<gpui::Bounds<gpui::Pixels>>> {
        if up { &self.up } else { &self.down }
    }

    /// The arrow under `at`: the up one (`Some(true)`), the down one
    /// (`Some(false)`) or neither.
    fn under(&self, at: gpui::Point<gpui::Pixels>) -> Option<bool> {
        let on = |up: bool| self.of(up).get().is_some_and(|b| b.contains(&at));
        if on(true) {
            Some(true)
        } else if on(false) {
            Some(false)
        } else {
            None
        }
    }
}

/// One arrow of a [`NumberFieldState`] `spin`: the up one or the down one
/// (`up`), in a field that is disabled (`off`) or not, standing at its end
/// of the range (`at_end`) or not, under GNOME's rules (`gtk`) or not, its
/// place kept in `places`.
struct Arrow<'a> {
    spin: &'a Entity<NumberFieldState>,
    up: bool,
    off: bool,
    at_end: bool,
    gtk: bool,
    places: &'a Rc<ArrowPlaces>,
}

/// A [`NumberFieldState`]'s arrow, lettered and placed as [`Steps::letter`]
/// does, drawn disabled where the field is or where it stands at its end
/// of the range; a press steps and holds it ([`NumberFieldState::press`]),
/// GNOME's other buttons a page and to the range's end
/// ([`NumberFieldState::to_end`]), and at its end gives the field the focus
/// alone (kde-more.md K243).
fn spin_arrow(steps: &Steps, arrow: Arrow<'_>, rtl: bool) -> gpui_base::Button {
    let Arrow {
        spin,
        up,
        off,
        at_end,
        gtk,
        places,
    } = arrow;
    let (to, id) = if up {
        (Placement::Top, "increment")
    } else {
        (Placement::Bottom, "decrement")
    };
    let (press, focus, place) = (spin.clone(), spin.clone(), places.clone());
    let disabled = off || at_end;
    steps
        .letter(gpui_base::Button::new(id), to, rtl)
        .focusable(false)
        .disabled(disabled)
        .when(!disabled, |arrow| {
            arrow.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                press.update(cx, |spin, cx| spin.press(up, window, cx));
            })
        })
        // GNOME's middle button steps a page at its press, the secondary goes
        // to the range's end at its release (gnome-rows.md GN-89.28).
        .when(gtk && !disabled, |arrow| {
            let (page, end) = (spin.clone(), spin.clone());
            arrow
                .on_mouse_down(gpui::MouseButton::Middle, move |_, window, cx| {
                    page.update(cx, |spin, cx| spin.long_step(up, window, cx));
                })
                .on_aux_click(move |event, window, cx| {
                    if event.is_right_click() {
                        end.update(cx, |spin, cx| spin.to_end(up, window, cx));
                    }
                })
        })
        // A disabled button stops the press in the bubble phase (gpui-base
        // `button.rs`, `RenderOnce for Button`): the focus is given before.
        .when(!off && at_end, |arrow| {
            arrow.capture_any_mouse_down(move |_, window, cx| {
                focus.update(cx, |spin, cx| spin.focus_field(window, cx));
            })
        })
        .child(
            canvas(
                move |bounds, _, _| place.of(up).set(Some(bounds)),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
}

/// What follows the pointer and the button while an arrow of `spin` is
/// held: a move is handed the arrow under the pointer, `places`'s
/// ([`NumberFieldState::pointer_over`]), in one listener for both arrows,
/// as Qt's spin box decides which part the pointer is over; the button
/// coming up anywhere in the window lets the arrow go. The frame drawing
/// it keeps the hold alive ([`NumberFieldState::drawn_with`]).
fn held_arrow(spin: Entity<NumberFieldState>, places: Rc<ArrowPlaces>) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |_, _, window, cx| {
            let token = Rc::new(());
            spin.update(cx, |spin, _| spin.drawn_with(&token));
            let moved = spin.clone();
            window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                let _drawn = &token;
                if phase == gpui::DispatchPhase::Capture {
                    let over = places.under(event.position);
                    moved.update(cx, |spin, cx| spin.pointer_over(over, window, cx));
                }
            });
            window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    spin.update(cx, |spin, _| spin.release());
                }
            });
        },
    )
}

/// A box that hands the wheel turned over it to `spin`, in the capture
/// phase of the wheel's dispatch, ahead of a scroll area round it, which
/// moves in that phase (gpui-base `scroll_bounce.rs`), and keeps it there
/// where the field took it ([`NumberFieldState::wheel`]).
fn wheel_steps(spin: Entity<NumberFieldState>) -> gpui::Canvas<gpui::Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture
                    && hitbox.should_handle_scroll(window)
                    && spin.update(cx, |spin, cx| spin.wheel(event, window, cx))
                {
                    cx.stop_propagation();
                }
            });
        },
    )
}

/// The labels of a themed text field's context menu, drawn as a
/// [`super::Menu`] where the menu is not the system's (Linux and the other
/// systems but macOS and Windows; 0.8.3 spec, the gpui part, G9). English,
/// as gpui-component's own `en` labels (locales/ui.yml, `Input`), unless
/// the application sets its own ([`InputMenuLabels::set_global`]):
/// component's translations are its own, and the rows it builds cannot be
/// read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InputMenuLabels {
    /// "Cut".
    pub cut: SharedString,
    /// "Copy".
    pub copy: SharedString,
    /// "Paste".
    pub paste: SharedString,
    /// "Select All".
    pub select_all: SharedString,
    /// "No Guesses Found", a misspelled word's row where the checker has
    /// none.
    pub no_guesses: SharedString,
    /// "Learn Spelling".
    pub learn_spelling: SharedString,
    /// "Go to Definition", in a code editor.
    pub go_to_definition: SharedString,
    /// "Show Code Actions", in a code editor.
    pub show_code_actions: SharedString,
}

impl Default for InputMenuLabels {
    fn default() -> Self {
        Self {
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            select_all: "Select All".into(),
            no_guesses: "No Guesses Found".into(),
            learn_spelling: "Learn Spelling".into(),
            go_to_definition: "Go to Definition".into(),
            show_code_actions: "Show Code Actions".into(),
        }
    }
}

impl gpui::Global for InputMenuLabels {}

macro_rules! label_setters {
    ($($(#[$doc:meta])* $name:ident;)*) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub fn $name(mut self, label: impl Into<SharedString>) -> Self {
                self.$name = label.into();
                self
            }
        )*
    };
}

impl InputMenuLabels {
    label_setters! {
        /// Sets the label of Cut.
        cut;
        /// Sets the label of Copy.
        copy;
        /// Sets the label of Paste.
        paste;
        /// Sets the label of Select All.
        select_all;
        /// Sets the label of the row a misspelled word with no guesses shows.
        no_guesses;
        /// Sets the label of Learn Spelling.
        learn_spelling;
        /// Sets the label of Go to Definition.
        go_to_definition;
        /// Sets the label of Show Code Actions.
        show_code_actions;
    }

    /// Makes `labels` the labels of every themed field's menu from its next
    /// opening.
    pub fn set_global(cx: &mut App, labels: Self) {
        cx.set_global(labels);
    }

    /// The labels set, else the English ones.
    pub fn global(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }
}

/// The context menu of a themed field where the menu is not the system's
/// (0.8.3 spec, the gpui part, G9): component's rows, in its order and
/// enabled as the field allows, lettered from [`InputMenuLabels`], drawn as
/// a [`super::Menu`] at the pointer.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod field_menu {
    use std::rc::Rc;

    use gpui::{App, DismissEvent, Entity, Pixels, Point, Subscription, Window};
    use gpui_base::input::{
        Copy, CorrectSpelling, Cut, GoToDefinition, InputContextMenuCapabilities, LearnSpelling,
        Misspelling, NativeMenu, Paste, SelectAll, ToggleCodeActions,
    };

    use super::super::menu::{Leaving, popup_at, vanishing_at};
    use super::super::{Menu, MenuBuilder, MenuItem, popup};
    use super::{InputMenuLabels, MenuRows};

    /// The rows component's field menu holds, in its order and enabled as
    /// it enables them (gpui-component input.rs, `spelling_context_menu` and
    /// `default_context_menu`), lettered from `labels`: a misspelled word's
    /// guesses (or "No Guesses Found", disabled) and "Learn Spelling"; a
    /// code editor's "Go to Definition" and "Show Code Actions"; Cut, Copy,
    /// Paste; Select All.
    pub(super) fn rows(
        b: MenuBuilder,
        labels: &InputMenuLabels,
        found: Option<&Misspelling>,
        capabilities: &InputContextMenuCapabilities,
    ) -> MenuBuilder {
        let b = match found {
            Some(found) => {
                let b = if found.guesses.is_empty() {
                    b.item(
                        MenuItem::new(labels.no_guesses.clone())
                            .action(Box::new(LearnSpelling))
                            .disabled(true),
                    )
                } else {
                    b
                };
                found
                    .guesses
                    .iter()
                    .fold(b, |b, guess| {
                        b.item(
                            MenuItem::new(guess.clone()).action(Box::new(CorrectSpelling {
                                replacement: guess.clone(),
                            })),
                        )
                    })
                    .separator()
                    .item(
                        MenuItem::new(labels.learn_spelling.clone())
                            .action(Box::new(LearnSpelling)),
                    )
                    .separator()
            }
            None => b,
        };
        let enabled = !capabilities.is_disabled();
        let editable = enabled && !capabilities.is_readonly();
        let b = if capabilities.is_code_editor() {
            b.item(
                MenuItem::new(labels.go_to_definition.clone())
                    .action(Box::new(GoToDefinition))
                    .disabled(!(enabled && capabilities.has_definition())),
            )
            .item(
                MenuItem::new(labels.show_code_actions.clone())
                    .action(Box::new(ToggleCodeActions))
                    .disabled(!(editable && capabilities.has_code_actions())),
            )
            .separator()
        } else {
            b
        };
        b.item(
            MenuItem::new(labels.cut.clone())
                .action(Box::new(Cut))
                .disabled(!(editable && capabilities.is_copyable())),
        )
        .item(
            MenuItem::new(labels.copy.clone())
                .action(Box::new(Copy))
                .disabled(!capabilities.is_copyable()),
        )
        .item(
            MenuItem::new(labels.paste.clone())
                .action(Box::new(Paste))
                .disabled(!editable),
        )
        .separator()
        .item(MenuItem::new(labels.select_all.clone()).action(Box::new(SelectAll)))
    }

    /// What gpui-base calls on a right click on the field, with the input
    /// released (`InputBaseState::on_context_menu`).
    pub(super) type Handler =
        Rc<dyn Fn(NativeMenu, InputContextMenuCapabilities, Point<Pixels>, &mut Window, &mut App)>;

    /// The field's open menu and where it opened.
    #[derive(Default)]
    pub(super) struct Open {
        menu: Option<(Entity<Menu>, Point<Pixels>, Subscription)>,
        leaving: Leaving<Point<Pixels>>,
    }

    /// The handler that opens the menu, kept in `open`, with the misspelled
    /// word `misspelling` reads where there is one, its rows as the
    /// application's `own` leaves them, at the press beside the text that
    /// asked for it (`press`), else where gpui-base says.
    pub(super) fn handler(
        open: Entity<Open>,
        own: Option<MenuRows>,
        press: super::press::MenuPress,
        misspelling: impl Fn(&App) -> Option<gpui_base::input::Misspelling> + 'static,
    ) -> Handler {
        Rc::new(move |_, capabilities, at, window, cx| {
            let at = press.take().unwrap_or(at);
            let found = misspelling(cx);
            let labels = InputMenuLabels::global(cx);
            let fields = rows(MenuBuilder::new(), &labels, found.as_ref(), &capabilities);
            let built = match &own {
                Some(own) => own(fields, window, cx),
                None => fields,
            };
            if built.is_empty() {
                return;
            }
            let menu = Menu::build(window, cx, |_| built);
            menu.update(cx, |menu, _| menu.as_context());
            let held = open.clone();
            let closed = window.subscribe(&menu, cx, move |_, _: &DismissEvent, _, cx| {
                held.update(cx, |open, cx| {
                    if let Some((menu, at, _)) = open.menu.take() {
                        open.leaving.add(menu, at, cx);
                    }
                    cx.notify();
                });
            });
            open.update(cx, |open, cx| {
                open.menu = Some((menu, at, closed));
                cx.notify();
            });
        })
    }

    /// The layers of the menus that vanish and of the open one.
    pub(super) fn drawn(open: &Entity<Open>, cx: &mut App) -> Vec<gpui::AnyElement> {
        if popup::leaving() {
            open.update(cx, |open, cx| {
                if let Some((menu, at, _)) = open.menu.take() {
                    menu.update(cx, |menu, cx| menu.leave(cx));
                    open.leaving.add(menu, at, cx);
                }
            });
        }
        let cx = &*cx;
        let open = open.read(cx);
        let mut layers = vanishing_at(&open.leaving, cx);
        if let Some((menu, at, _)) = &open.menu {
            layers.push(popup_at(menu.clone(), *at, true, cx));
        }
        layers
    }
}

/// The field `build` gives, over `state`, framed and ringed as `kind`'s
/// part at its state, its editor's style and decorations set by a `canvas`
/// before it. `build` is handed the colours to letter the field with, or
/// `None` where it is drawn as component's own; where `apart`, the
/// placeholder the field draws itself ([`placeholder_apart`]).
fn layered<S: press::Pressed>(
    state: &Entity<S>,
    kind: Kind,
    own: Own,
    apart: bool,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(Option<&Letters>) -> AnyElement,
) -> AnyElement {
    let (disabled, edit, controls) = (own.disabled, own.edit, own.controls);
    let id = ElementId::from(("native-text-field", state.entity_id()));
    let read = state.read(cx);
    let off = disabled || read.is_off();
    // gpui-base fills the selection of a field that keeps the focus, a
    // disabled one's too (`TextElement::layout_selections`).
    let selecting = read.selection_focused(window, cx);
    // One ring round the whole box is the arrow's too.
    let on_arrow = (edit.as_ref()).is_some_and(|arrow| arrow.focused && arrow.apart.is_none());
    let focused = !off && (selecting || on_arrow);
    // A masked field draws no decoration (gpui-base): its whole text takes
    // the selected text's colour while all of it is selected (*Open* 12).
    let masked_all = selecting && !read.selected().is_empty() && read.masked_all_selected();
    let empty = read.shows_placeholder();
    let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
    let fade = super::ring_fade::RingFade::of((id.clone(), "focus-ring"), window, cx);
    let focus = state.focus_handle(cx);
    super::mnemonic::offer_in_box((id.clone(), "mnemonic"), !off, &focus, window, cx);
    let menu_press = window
        .use_keyed_state((id.clone(), "menu-press"), cx, |_, _| {
            press::MenuPress::default()
        })
        .read(cx)
        .clone();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let (menu_handler, menu) = {
        let open = window.use_keyed_state((id.clone(), "context-menu"), cx, |_, _| {
            field_menu::Open::default()
        });
        let read = state.downgrade();
        let handler = field_menu::handler(open.clone(), own.menu, menu_press.clone(), move |cx| {
            read.upgrade().and_then(|s| s.read(cx).misspelling(cx))
        });
        (handler, field_menu::drawn(&open, cx))
    };
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let menu: Vec<AnyElement> = Vec::new();
    let caret_typing = ThemeSource::of(cx)
        .and_then(|t| {
            t.look(|r| {
                Ok(match kind {
                    Kind::Line | Kind::Edit => r.input.caret_typing,
                    Kind::Area => r.text_area.caret_typing,
                })
            })
        })
        .flatten();
    let solid = caret_typing == Some(native_theme::CaretTyping::SolidUntilRelease);
    let typing = matches!(kind, Kind::Line | Kind::Edit) && solid;
    if typing {
        typing_keeps_the_caret(state, &id, window, cx);
    }
    let Some(theme) = ThemeSource::of(cx) else {
        return build(None);
    };
    let ThemeSource::Next(r) = theme;
    let at = if off {
        WidgetState::DISABLED
    } else {
        seen.map_or(WidgetState::NONE, focus_state)
    };
    if !kind.frames(r) {
        return build(None);
    }
    let wrong = own.invalid.then(|| cx.theme().danger);
    let (parts, fading) = kind.looks(r, at, wrong);
    let Ok(frame) = PartFrame::answering((id.clone(), "field"), &parts, kind.home()) else {
        return build(None);
    };
    let frame = frame.fading(fading);
    let edit_focus = (r.combo_box.edit_focus.as_ref()).filter(|_| edit.is_some());
    let hidden = (edit.as_ref()).is_some_and(|arrow| arrow.open && arrow.apart.is_some());
    let shows = seen.filter(|_| !hidden);
    let ring: Option<FocusRing> = shows.and_then(|by_key| match edit_focus {
        Some(focus) => stated_ring(theme, by_key, focus, EDIT_RINGS),
        None => theme.ring(
            by_key,
            OwnTrigger::AnyFocus,
            move |r, s| kind.part(r, s),
            kind.rings(),
        ),
    });
    let ring = fade.drawn(ring, window, cx);
    let mut letters = Letters::of(r, kind, at, empty);
    if masked_all {
        letters.text = Some(letters.selected_drawn);
    }
    let mut style = letters.style(cx);
    // A focused read-only field draws no caret where the theme states so
    // (`caret.shown_in_read_only`, kde-more.md K803); gpui-base draws one.
    let caretless = r.caret.shown_in_read_only == Some(false) && state.read(cx).is_read_only();
    // The caret drawn here where gpui-base's cannot be the theme's; gpui-base
    // draws several carets itself.
    let mut seen = state.read(cx).caret_seen(window, cx);
    seen.focused &= !off && window.is_window_active();
    let look = caret::Look::of(r, caret_typing, cx).filter(|_| !caretless && seen.carets == 1);
    let own_caret = look.map(|look| (look, seen, style.caret));
    if caretless || own_caret.is_some() {
        style.caret = gpui::transparent_black();
    }
    // gpui-base draws its placeholder in the style's muted colour, halved
    // in a disabled field (`input/base/element.rs`, `TextElement::prepaint`):
    // the field draws it there itself, and gpui-base none.
    let drawn_apart = state
        .read(cx)
        .placeholder_apart()
        .filter(|_| apart && line_edit(cx));
    letters.apart = drawn_apart.map(|placeholder| {
        let colour = style.muted_foreground;
        style.muted_foreground = gpui::transparent_black();
        (placeholder, if off { colour.opacity(0.5) } else { colour })
    });
    let room = (!off).then(|| {
        let rest = kind.part(r, WidgetState::NONE);
        let [_, right, _, left] = super::frame::padding_inside(&rest, [0.0; 4], kind.home());
        match (controls, LayoutDirection::global(cx).is_rtl()) {
            (false, _) => [Some(left), Some(right)],
            (true, false) => [Some(left), None],
            (true, true) => [None, Some(right)],
        }
    });
    let decorations = own.decorations;
    let field = build(Some(&letters));
    let released = state.downgrade();
    let (clock, caret) = match own_caret {
        Some((look, seen, colour)) => {
            let laid = state.clone();
            let caret_box = move |cx: &App| laid.read(cx).caret_box();
            let (clock, caret) = caret::own(look, &id, seen, colour, caret_box, window, cx);
            (Some(clock.downgrade()), caret)
        }
        None => (None, None),
    };
    // A key's release starts a line's blink again, and that of a caret drawn
    // here in a text area too.
    let typing = typing || (solid && clock.is_some());
    // A press anywhere in the frame, its padding too, puts the end of a blink
    // it leaves alone off.
    let area = matches!(kind, Kind::Area);
    let pressed = clock.clone().filter(|_| caret::press_leaves(caret_typing));
    let pressed = pressed.map(|clock| {
        div()
            .absolute()
            .inset_0()
            .capture_any_mouse_down(move |event, _, cx| {
                if event.button == gpui::MouseButton::Left {
                    caret::pressed(&clock, area, cx);
                }
            })
    });
    let restart = move |window: &mut Window, cx: &mut App| {
        restart_blink(&released, window, cx);
        if let Some(clock) = &clock {
            caret::restart(clock, cx);
        }
    };
    let drag = window.use_keyed_state((id.clone(), "press"), cx, |_, _| press::Drag::default());
    if off {
        drag.update(cx, |drag, _| drag.end());
    }
    let beside = room.map(|room| press::area(state, room, drag, menu_press));
    let state = state.clone();
    let (apart, area) = edit.map_or((None, None), |arrow| (arrow.apart, arrow.area));
    let editor = canvas(
        move |_, window, cx| {
            state.update(cx, |s, cx| {
                s.restyle(style);
                // After component's `Input::render`, which sets its own
                // handler on every frame (input.rs, `Input::render`).
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                s.menu_on_right_click(menu_handler);
                let range = s.selected();
                let selected = Some(range)
                    .filter(|range| s.selection_focused(window, cx) && !range.is_empty());
                s.decorate(letters.decorations(decorations, selected), cx);
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0();
    let framed = frame
        .relative()
        .flex()
        .children(pressed)
        .children(beside)
        .children(area.map(Spot::over))
        .child(editor)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(typing, |field| {
                    let (lifted, held) = (restart.clone(), Rc::new(Cell::new(window.modifiers())));
                    field
                        .on_key_up(move |_, window, cx| restart(window, cx))
                        .on_modifiers_changed(move |event, window, cx| {
                            let before = held.replace(event.modifiers);
                            let let_go = [
                                (before.control, event.modifiers.control),
                                (before.alt, event.modifiers.alt),
                                (before.shift, event.modifiers.shift),
                                (before.platform, event.modifiers.platform),
                                (before.function, event.modifiers.function),
                            ]
                            .iter()
                            .any(|(was, is)| *was && !*is);
                            if let_go {
                                lifted(window, cx);
                            }
                        })
                })
                .child(field),
        )
        .children(caret)
        .children(menu);
    let Some((wide, arrows)) = apart else {
        return ringed(framed, ring, window);
    };
    let right = !LayoutDirection::global(cx).is_rtl();
    let rings = [(ring, true), (arrows, false)];
    rings
        .into_iter()
        // The arrow's part lies at the end, the text's at the start.
        .filter_map(|(ring, rest)| {
            let right = right != rest;
            Some((ring?, RingPart { right, wide, rest }))
        })
        .fold(framed, |framed, (ring, part)| {
            ring.draw_part(framed, part, window)
        })
        .into_any_element()
}

/// `input.caret_typing` `SolidUntilRelease` (kde-more.md K806, K828, K954,
/// K955): the caret's blink starts again, shown, at every key's press while
/// the field has the focus, a repeat of a held key included, so it stays
/// shown while keys come and while a key repeats, a held key blinking from
/// its press until it repeats; and (from the frame's `on_key_up` and
/// `on_modifiers_changed`) at each key's release, a modifier's too, its
/// first hide one shown half later. A modifier's press leaves the blink's
/// phase alone. gpui-base's own shows it for 300 ms after a press
/// (`BlinkCursor::pause`). A press is heard after its action, where the
/// frame's key listeners do not hear it (`App::observe_keystrokes`), by a
/// subscription kept while the field is drawn.
fn typing_keeps_the_caret<S: FieldState>(
    state: &Entity<S>,
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) {
    let pressed = state.downgrade();
    window.use_keyed_state((id.clone(), "caret-typing"), cx, move |_, cx| {
        App::observe_keystrokes(cx, move |event, window, cx| {
            if !event.keystroke.is_modifier_key() {
                restart_blink(&pressed, window, cx);
            }
        })
    });
}

fn restart_blink<S: FieldState>(state: &gpui::WeakEntity<S>, window: &mut Window, cx: &mut App) {
    if let Some(state) = state.upgrade() {
        state.update(cx, |s, cx| s.restart_blink(window, cx));
    }
}

/// gpui-base's time field over `state` in `input.field`'s frame, ringed as
/// a text field; gpui-component's own where the frame cannot be drawn.
fn time_field(
    state: &Entity<TimeFieldState>,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let kind = Kind::Line;
    let id = ElementId::from(("native-time-field", state.entity_id()));
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
    let fade = super::ring_fade::RingFade::of((id.clone(), "focus-ring"), window, cx);
    let upstream = |state| {
        gpui_component::time_field::TimeField::new(state)
            .disabled(disabled)
            .into_any_element()
    };
    let Some(theme) = ThemeSource::of(cx) else {
        return upstream(state);
    };
    let ThemeSource::Next(r) = theme;
    let at = if disabled {
        WidgetState::DISABLED
    } else {
        seen.map_or(WidgetState::NONE, focus_state)
    };
    let (parts, fading) = kind.looks(r, at, None);
    let frame = PartFrame::answering((id.clone(), "field"), &parts, kind.home())
        .ok()
        .map(|frame| frame.fading(fading));
    let (Some(frame), Ok(refinement)) =
        (frame.filter(|_| kind.frames(r)), crate::geometry::input(r))
    else {
        return upstream(state);
    };
    let ring = seen.and_then(|by_key| {
        theme.ring(
            by_key,
            OwnTrigger::AnyFocus,
            move |r, s| kind.part(r, s),
            kind.rings(),
        )
    });
    let ring = fade.drawn(ring, window, cx);
    let selection = &r.colors.text_selection;
    let chosen = colour_at(crate::hsla(selection.background), kind.dim(r).at(at));
    let chosen_text = kind
        .on_selection(r, at)
        .faded_at(at, crate::hsla(selection.foreground));
    let mut field = gpui_base::TimeField::new(id.clone(), state)
        .disabled(disabled)
        .font_features(tabular_figures())
        .render_segment(move |segment, state, _, _| {
            segment
                .when(state.segment() == TimeSegment::Period, |segment| {
                    segment.ml_1()
                })
                .when(state.is_selected(), |segment| {
                    segment.bg(chosen).text_color(chosen_text)
                })
                .into_any_element()
        });
    field.style().refine(&refinement);
    let text = kind.text(r, at);
    let field = field
        .flex()
        .w_full()
        .items_center()
        .border_color(gpui::transparent_black())
        .map(|field| match kind.ink(r, at) {
            Some(colour) => field.text_color(colour),
            None => at_opacity(field, kind.dim(r).at(at)),
        });
    let row = TextRow::of(&r.input, &text);
    let field = on_row(field, &refinement, Laid::Text, row);
    let framed = frame
        .relative()
        .flex()
        .child(div().flex_1().min_w_0().child(field));
    ringed(framed, ring, window)
}

/// Digits of equal width (OpenType `tnum`), as gpui-component sets its time
/// field (`time/time_field.rs`): a digit changed moves no other.
fn tabular_figures() -> gpui::FontFeatures {
    #[cfg(feature = "gpui-fast")]
    {
        gpui::FontFeatures::new(gpui::FontFeatureTag::new(*b"tnum").map(|tag| (tag, 1)))
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        gpui::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
    }
}

/// A field in its frame with the ring round it, where it has one.
fn ringed(framed: PartFrame, ring: Option<FocusRing>, window: &mut Window) -> AnyElement {
    match ring {
        Some(ring) => ring.draw(framed, window).into_any_element(),
        None => framed.into_any_element(),
    }
}
