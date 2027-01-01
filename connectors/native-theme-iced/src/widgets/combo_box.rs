//! [`ComboBox`]: the platform's editable combo box, a [`TextField`] with
//! the arrow's column at its end and [`super::DropDown`]'s list under it
//! (spec I8).

use std::cell::RefCell;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::text;
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Padding, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, mouse, overlay, svg, touch, window,
};
use iced_widget::text_input::{self, Value, cursor};
use native_theme::{ResolvedTheme, WidgetState};

use super::drop_down::edit::{Draft, Edit};
use super::drop_down::rule::Rule;
use super::drop_down::winui::{self, OnClosed};
use super::drop_down::{
    DropDownLook, ListKeys, ListOverlay, ListState, Swatches, draw_arrow, drop_down_look, field_in,
    field_margin, focus_flags, moved, row_for_key, text_size,
};
use super::mark::faded_paint;
use super::text_field::{
    ICED_FIELD_RADIUS, TextField, field_rings, input_of, state_mut, state_of, theme_text_line,
    with_corners,
};
use crate::fade::{Fades, PartFade};
use crate::focus_ring::{Focus, FocusRing, RingLook, Side, rings_stay};
use crate::opacity::ink;
use crate::{Mapped, RingHomes};

mod corners;
#[cfg(test)]
mod tests;

/// An editable combo box in the theme's look: a [`TextField`] whose text
/// stands in the text field's padding, as the model states an editable
/// combo box's (`native_theme`'s `ComboBoxWidget` docs: its padding and its
/// line the text field's), its corners `combo_box.edit_field`'s, or
/// `combo_box.field`'s where the theme states none of its own, laid short of the arrow's column (`combo_box.arrow_area_width`, the
/// field's trailing padding grown by it; where `combo_box.edit_arrow_inset`
/// is stated, the text runs to the column, which stands that far from the
/// trailing edge), the arrow drawn centred in it
/// (`marks.arrow` at `combo_box.chevron(NONE)`'s size and stroke, in
/// `combo_box.edit_chevron`'s colour at rest, with the pointer on the
/// column and disabled; the field's text colour where it states none), and
/// the list of [`super::DropDown`] under it, where the theme states
/// `combo_box.edit_list_as_plain` where a drop-down of the same size has its
/// own (kde-breeze, kde-more.md K909). From right to left the arrow
/// stands at the field's left; the text it edits stays left-aligned, as
/// Qt's does. The focus ring round the whole widget is
/// `combo_box.edit_focus`'s where the theme states it (kde-breeze: the
/// `QFocusFrame`'s band, for a focus by Tab alone, kde-more.md K948, K949),
/// else the plain box's, `combo_box.field`'s, as [`super::DropDown`]
/// draws it. Where the theme states `combo_box.edit_arrow_focus` (adwaita,
/// gnome-rows.md GN-92.28) the arrow is a part of its own at the field's end
/// and that ring goes round it alone while it has the focus, the other round
/// the rest while the text has it, and there is none while the list is open.
/// Behind the arrow stands `combo_box.edit_arrow_button` where the theme states
/// it (windows-11, under the pointer and pressed, windows-rows.md W-129;
/// adwaita, these and while the list is open, GN-92.28), its fill and its
/// line going to the next state's by its fades, else by its transition; else
/// `combo_box.arrow_button`, its look of each state at once. The arrow has
/// `combo_box.edit_chevron`'s look with the pointer on its column, pressed
/// there and with the focus in the box.
///
/// It shows the rows the application passes and filters nothing: an
/// application that filters passes the rows that match the text
/// [`Self::on_input`] tells, and every row again once an option is taken or
/// that text is the chosen option's, which Escape brings back. Where the theme
/// states `combo_box.interaction` `QComboBox`, typing, Alt+Down, F4 and a
/// press on the arrow's column open the list, a press on the column closes
/// it; closed, Up, Down, Page Up and Page Down choose another option
/// without opening it, as Qt's editable combo box does; while it is
/// open Up and Down move its current row, Enter and Return take it (and
/// still pass on to the window where `combo_box.list_enter_reaches_parent`
/// is true) and Escape closes the list; Space, Home,
/// End and letters stay the field's, and Enter and Return pass on to the
/// window while it is closed. Under `NsPopUpButton`, AppKit's editable box,
/// Down and a press on the column open it, Alt+Down and typing do not;
/// while it is open Down and Up move its current row, stopping at the ends,
/// Enter takes it and Escape closes the list. Under `WinUiComboBox` Down and
/// Up, with Alt or without, and F4 open it, and so does a click on the
/// column, and typing does not: it completes the text with the first option
/// that begins so, the added part selected. The press on the column moves
/// nothing and its release gives the field the focus, all of its text
/// selected, or with a finger the caret at its end (W-127). Enter takes the option the text
/// is, Escape brings back the text last taken, or the one at the focus, and
/// Tab takes the option and goes on, as does every other loss of the focus,
/// the window's own aside; a text that is no option stays the application's,
/// told by [`Self::on_input`] alone, and an empty one gives way to the one
/// last taken. A second click on the column closes the list at its release
/// as the first opened it. While the list is open Down and Up, with
/// Alt or without, write the row they move to into the text, Enter, F4 and
/// Tab close the list and take the option the text is, and Escape closes it
/// and brings back the text last taken. Another text written in the place of
/// the one there is selected whole. What is completed or moved to
/// stands in the field alone, the application hearing of what is typed and,
/// by `on_select`, of the option taken. With the pointer over the closed
/// box that has the focus the wheel chooses another option. Under
/// `GtkDropDown`, whose editable box is the older `GtkComboBox` (GN-92.22 to
/// GN-92.35), the press on the column takes the focus from the field to the
/// arrow, with its ring where a key was pressed last before it, and the
/// release there opens the list, its first row the current one
/// and alone marked, whatever is chosen, from which Up, Down and the pointer
/// go on and which Enter takes, a press on a row at once; let go beside the
/// arrow the press opens and takes nothing. As the list
/// closes, by a row taken, Escape or a press anywhere beside it, the field
/// has the focus, all of its text selected. That press reaches nothing else
/// where it is the left button's or a finger's; another button's goes on,
/// which was not measured. The arrow is the focus's next stop after the
/// field: there Space, Enter and Alt+Down open the list, in the field
/// Alt+Down alone, where Space is typed and Enter passes on to the window.
/// In both Up and Down take the option before and after without opening it,
/// none at the ends, Page Up and Page Down the first and the last, and on
/// the arrow Home and End do too, which in the field move the caret; the
/// caret is then at the start, and the focus stays. A typed text is no
/// option, where it is one's own text or none at all neither: Down then takes
/// the first and Up the last. One the application sets is the option whose
/// text it is.
/// Where it states none the list shows as
/// iced's own `ComboBox`'s: while the field holds the focus and it has
/// options, through a press on the field or the column and the window's
/// loss of the focus; it closes when the options become none; taking a row
/// gives the focus up and closes it, and so do Escape and a press
/// elsewhere, which take the field's focus.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// text and svgs.
pub struct ComboBox<'a, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    field: Box<TextField<'a, Message, Renderer>>,
    value: String,
    options: &'a [T],
    texts: Vec<String>,
    selected: Option<usize>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
    placeholder: Option<String>,
    width: Option<Length>,
    id: Option<widget::Id>,
    font: Option<Renderer::Font>,
    look: Box<DropDownLook>,
    padding: Padding,
    /// The rings of the text's part and of the arrow's, in place of one
    /// round the whole box ([`PartRings`]).
    parts: Option<PartRings>,
}

impl<'a, T, Message, Renderer> ComboBox<'a, T, Message, Renderer>
where
    T: ToString + PartialEq + Clone,
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    /// An editable combo box of the theme `r` over `options`, its text
    /// `value`, sending `on_select` of the option taken from the list. The
    /// list opens on the option whose text is `value`, where one is.
    /// Disabled until [`Self::on_input`]. The field is
    /// `combo_box.edit_height` high where the theme states it (kde-breeze:
    /// max(text line + 2, 20) + 12, kde-more.md K254), its text centred in
    /// it; the text field's height where it does not.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the field, its caret, its
    /// ring, the list's panel, its rows or its scroll bars in a form iced
    /// cannot draw, where the list stands as a drop-down's
    /// (`combo_box.edit_list_as_plain`) a margin of `combo_box.field` that
    /// is no room, or a `combo_box.edit_height` that leaves inside the
    /// field's padding less than the text's own line, which would clip it.
    pub fn new(
        r: &ResolvedTheme,
        options: &'a [T],
        value: &str,
        on_select: impl Fn(T) -> Message + 'a,
    ) -> Mapped<Self> {
        let corners = |state| corners::edit_corners(r, state);
        let mut look = Box::new(drop_down_look(r)?);
        if r.combo_box.edit_list_as_plain == Some(true) {
            look.margin = field_margin(r)?;
        }
        let texts: Vec<String> = options.iter().map(ToString::to_string).collect();
        let base = crate::input_padding(r)?;
        let label = r.input.text(WidgetState::NONE);
        let size = look.text_size.or_else(|| text_size(&label));
        // Beside an arrow that is a part of its own the text stands in the
        // padding of its own part.
        let end = |own: f32| match look.edit_end_of(size).filter(|_| look.edit_apart) {
            Some(arrow) => own + arrow,
            None => look
                .column_of(size)
                .map_or(own, |column| look.edit_inset.unwrap_or(own) + column),
        };
        let padding = if look.rtl {
            base.left(end(base.left))
        } else {
            base.right(end(base.right))
        };
        let rest = with_corners(r.input.field(WidgetState::NONE), corners(WidgetState::NONE));
        let radius = crate::radius_of(&rest).unwrap_or(ICED_FIELD_RADIUS);
        let rings = match crate::mapping::edit_focus_rings(r, radius)? {
            Some(rings) => rings,
            None => {
                let field = |state| with_corners(r.combo_box.field(state), corners(state));
                field_rings(r, field, RingHomes::COMBO_BOX)?
            }
        };
        let parts = crate::mapping::edit_arrow_ring(r, radius)?
            .map(|arrow| PartRings::new(rings, arrow, look.rtl));
        let rings = if parts.is_some() { (None, None) } else { rings };
        let field = TextField::cornered(r, "", value, corners)?
            .with_rings(rings)
            .in_theme_text(r, padding)
            .placeholder_in(r, |state| r.combo_box.placeholder(state));
        // `combo_box.edit_height`, where stated, the whole field: the text's
        // line what the padding leaves of it.
        let field = match r.combo_box.edit_height {
            None => field,
            Some(height) => {
                let line = edit_line(height, padding, theme_text_line(r))
                    .ok_or(crate::Unmapped("combo_box.edit_height"))?;
                field.line_height(text::LineHeight::Absolute(line.into()))
            }
        };
        Ok(Self {
            selected: texts.iter().position(|text| text == value),
            value: value.to_owned(),
            texts,
            field: Box::new(field),
            options,
            on_select: Box::new(on_select),
            on_input: None,
            placeholder: None,
            width: None,
            id: None,
            font: None,
            look,
            padding,
            parts,
        })
    }

    /// The message a text typed sends, and one that Escape brings back under
    /// `WinUiComboBox`; a combo box without one is disabled.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Box::new(on_input));
        self
    }

    /// The text shown while the field is empty, in
    /// `combo_box.placeholder(NONE)`'s colour (kde-breeze #707d8a, K820),
    /// else the text field's.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The field's width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The field's id, by which iced's focus and text operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The text's font, in the field and in the list; the renderer's
    /// default where unset.
    #[must_use]
    pub fn font(mut self, font: Renderer::Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The combo box as a widget: the field with its settings.
    fn built(self) -> Combo<'a, T, Message, Renderer> {
        let mut field = *self.field;
        if let Some(font) = self.font {
            field = field.font(font);
        }
        if let Some(placeholder) = &self.placeholder {
            field = field.with_placeholder(placeholder);
        }
        field = field.padding(self.padding);
        let enabled = self.on_input.is_some();
        let typed = Rc::new(RefCell::new(None));
        let mut edited = None;
        match self.on_input {
            Some(on_input) if matches!(self.look.rule, Some(Rule::Win | Rule::Gtk)) => {
                let on_input: Rc<dyn Fn(String) -> Message + 'a> = Rc::from(on_input);
                let (inner, text) = (Rc::clone(&on_input), Rc::clone(&typed));
                field = field.on_input(move |now| {
                    *text.borrow_mut() = Some(now.clone());
                    inner(now)
                });
                if self.look.rule == Some(Rule::Win) {
                    edited = Some(Edited {
                        on_input,
                        value: self.value,
                    });
                }
            }
            Some(on_input) => field = field.on_input(on_input),
            None => {}
        }
        if let Some(width) = self.width {
            field = field.width(width);
        }
        if let Some(id) = self.id {
            field = field.id(id);
        }
        Combo {
            field,
            options: self.options,
            texts: self.texts,
            selected: self.selected,
            on_select: self.on_select,
            enabled,
            typed,
            edited,
            font: self.font,
            look: self.look,
            parts: self.parts,
        }
    }
}

/// The focus rings of a box whose arrow has its own
/// (`combo_box.edit_arrow_focus`): each round the part with the focus, the
/// text's or the arrow's, without curves where the two meet (gnome-rows.md
/// GN-92.28).
#[derive(Clone, Copy, Debug)]
struct PartRings {
    /// The text's, for any focus and for one that followed a key.
    text: (Option<RingLook>, Option<RingLook>),
    arrow: Option<RingLook>,
}

impl PartRings {
    fn new(
        (any, key): (Option<RingLook>, Option<RingLook>),
        arrow: Option<RingLook>,
        rtl: bool,
    ) -> Self {
        let (of_text, of_arrow) = if rtl {
            (Side::Left, Side::Right)
        } else {
            (Side::Right, Side::Left)
        };
        let text = |ring: Option<RingLook>| ring.map(|ring| ring.squared_at(of_text));
        Self {
            text: (text(any), text(key)),
            arrow: arrow.map(|ring| ring.squared_at(of_arrow)),
        }
    }

    /// The pairs of both parts, as [`State::rings`] has their focus.
    fn pairs(&self) -> [(Option<RingLook>, Option<RingLook>); 2] {
        [self.text, (self.arrow, self.arrow)]
    }

    /// The places of both parts in the box at `bounds`, `arrow` the arrow's.
    fn places(bounds: Rectangle, arrow: Rectangle, rtl: bool) -> [Rectangle; 2] {
        let text = if rtl {
            let x = arrow.x + arrow.width;
            Rectangle {
                x,
                width: bounds.x + bounds.width - x,
                ..bounds
            }
        } else {
            Rectangle {
                width: arrow.x - bounds.x,
                ..bounds
            }
        };
        [text, arrow]
    }
}

/// The text of a box whose keys write it: under WinUI's rule.
struct Edited<'a, Message> {
    on_input: Rc<dyn Fn(String) -> Message + 'a>,
    /// The application's text; the field may show another ([`Draft`]).
    value: String,
}

/// A text typed in the box under GTK's rule, which is no option's, one's own
/// text neither, until an option is taken or the application sets another
/// (gnome-rows.md GN-92.32).
struct TypedText {
    text: String,
    /// The application's text as it was typed, until the application has the
    /// typed one.
    over: Option<String>,
}

/// A [`ComboBox`] with its settings in its field.
struct Combo<'a, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    field: TextField<'a, Message, Renderer>,
    options: &'a [T],
    texts: Vec<String>,
    selected: Option<usize>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    enabled: bool,
    /// The text the field last told a change to, under WinUI's rule and
    /// GTK's.
    typed: Rc<RefCell<Option<String>>>,
    edited: Option<Edited<'a, Message>>,
    font: Option<Renderer::Font>,
    look: Box<DropDownLook>,
    parts: Option<PartRings>,
}

/// The combo box's own state; the field's is its child's.
struct State<P: text::Paragraph> {
    list: ListState<P>,
    /// The field's text under WinUI's rule.
    draft: Draft,
    /// The text typed last under GTK's rule, while it is the box's.
    typed: Option<TypedText>,
    /// Whether the left button went down on the arrow's column and is held:
    /// where the theme's rule says so its release opens the list.
    pressed: bool,
    /// Where the box has the focus beside its field, under GTK's rule.
    beside: Beside,
    /// Whether the pointer is on the arrow's column.
    on_column: bool,
    /// The arrow's fades.
    arrow: Fades,
    /// The change of the box behind it.
    end: PartFade,
    /// The focus of the whole box, in its text or on its arrow, as the arrow
    /// shows it.
    focus: Focus,
    /// The focus of the text's part and of the arrow's, as their rings show
    /// it ([`PartRings`]).
    rings: [Focus; 2],
}

/// Where GTK's editable box has the focus beside its field (GN-92.22). To
/// iced's focus operations the arrow is a widget after the field, as it is
/// the next Tab stop there (GN-92.26).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Beside {
    #[default]
    Nowhere,
    /// On the arrow, from its press on.
    Arrow,
    /// In the open list.
    List,
}

impl Focusable for Beside {
    fn is_focused(&self) -> bool {
        *self != Self::Nowhere
    }

    fn focus(&mut self) {
        if *self == Self::Nowhere {
            *self = Self::Arrow;
        }
    }

    fn unfocus(&mut self) {
        *self = Self::Nowhere;
    }
}

impl<T, Message, Renderer> Combo<'_, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    fn row_size(&self, renderer: &Renderer) -> f32 {
        match self.look.list.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        }
    }

    fn font_of(&self, renderer: &Renderer) -> Renderer::Font {
        self.font.unwrap_or_else(|| renderer.default_font())
    }

    /// The arrow's state: `HOVER` with the pointer on its column, `PRESSED`
    /// too while it is pressed there, and the box's focus.
    fn arrow_state(&self, state: &State<Renderer::Paragraph>) -> WidgetState {
        if !self.enabled {
            return WidgetState::DISABLED;
        }
        let pointer = match (state.on_column, state.pressed) {
            (false, _) => WidgetState::NONE,
            (true, false) => WidgetState::HOVER,
            (true, true) => WidgetState::HOVER | WidgetState::PRESSED,
        };
        pointer | focus_flags(state.focus)
    }

    /// The state of the box behind the arrow: the arrow's, with `OPEN` while
    /// the list is open.
    fn end_state(&self, state: &State<Renderer::Paragraph>) -> WidgetState {
        let arrow = self.arrow_state(state);
        if state.list.open && self.enabled {
            arrow | WidgetState::OPEN
        } else {
            arrow
        }
    }

    /// The text under WinUI's rule, its state `draft`.
    fn edit<'s>(&'s mut self, draft: &'s mut Draft) -> Option<Edit<'s, T, Message>> {
        let edited = self.edited.as_mut()?;
        Some(Edit {
            draft,
            value: &mut edited.value,
            options: self.options,
            texts: &self.texts,
            on_select: &*self.on_select,
            on_input: &*edited.on_input,
        })
    }

    fn open(&mut self, state: &mut State<Renderer::Paragraph>, renderer: &Renderer)
    where
        T: Clone,
    {
        let size = self.row_size(renderer);
        let line = self.look.row_line(size);
        let mut selected = self.selected;
        if let Some(edit) = self.edit(&mut state.draft) {
            selected = edit.row();
        }
        state.list.open_on(
            match self.look.rule {
                Some(rule) => rule.current_at_opening(selected),
                None => selected,
            },
            &self.texts,
            self.font_of(renderer),
            size,
            line,
        );
    }
}

/// The text's line in a field `height` high inside `padding`, where it is
/// finite, more than none and holds the text's own line `own`, where
/// stated. A height stated as the line and the padding, summed in another
/// order, may miss it by the sums' rounding, a few float steps of the
/// height, which it is let.
fn edit_line(height: f32, padding: Padding, own: Option<f32>) -> Option<f32> {
    let line = height - padding.top - padding.bottom;
    let slack = height.abs() * 4.0 * f32::EPSILON;
    let holds = own.is_none_or(|own| line + slack >= own);
    (line.is_finite() && line > 0.0 && holds).then_some(line)
}

/// A typed text completed by a row (E58).
struct Completed {
    row: usize,
    /// The added part, in graphemes of the row's text.
    from: usize,
    to: usize,
}

impl<T, Message, Renderer> Combo<'_, T, Message, Renderer>
where
    T: Clone,
    Renderer: text::Renderer,
    Renderer::Paragraph: 'static,
{
    /// Takes in, under WinUI's rule, what the focus and the open list did to
    /// the text in the combo box's `tree`. The focus lost takes the text,
    /// which `shell` hears of; without one the next event does it. And hands
    /// the focus back to the field from the list of GTK's that has closed.
    fn settle(&mut self, tree: &mut Tree, shell: Option<&mut Shell<'_, Message>>) {
        self.hand_back(tree);
        let focused = field_focused::<Renderer::Paragraph>(tree);
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        if self.edited.is_none() {
            state.draft = Draft::default();
        }
        let Some(mut edit) = self.edit(&mut state.draft) else {
            return;
        };
        if focused {
            edit.enter();
        } else if let Some(shell) = shell {
            edit.leave(shell);
        }
        if state.draft.take_selects()
            && let Some(input) = input_in::<Renderer::Paragraph>(tree)
        {
            input.select_all();
        }
    }

    /// Under GTK's rule, where the list that had the focus is closed, gives
    /// it to the field in `tree`, all of its text selected (GN-92.22).
    fn hand_back(&self, tree: &mut Tree) {
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        if !self.enabled || self.look.rule != Some(Rule::Gtk) {
            state.beside = Beside::Nowhere;
            return;
        }
        if state.list.open || state.beside != Beside::List {
            return;
        }
        state.beside = Beside::Nowhere;
        if let Some(input) = input_in::<Renderer::Paragraph>(tree) {
            input.focus();
            input.select_all();
        }
    }

    /// What `event` does to the text of a closed box under WinUI's rule
    /// (E58): Enter and Tab take the option the changed text is, Enter's then
    /// used up, Escape brings back the text last taken. Whether the field is
    /// not to have the key: iced's gives the focus up at Escape.
    fn text_key(&mut self, tree: &mut Tree, event: &Event, shell: &mut Shell<'_, Message>) -> bool {
        use keyboard::key::Named;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        if shell.is_event_captured() || !field_focused::<Renderer::Paragraph>(tree) {
            return false;
        }
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return false;
        };
        if state.list.open {
            return false;
        }
        let Some(mut edit) = self.edit(&mut state.draft) else {
            return false;
        };
        let changed = edit.is_changed();
        let plain = modifiers.is_empty();
        let kept = match named {
            Named::Escape if plain => {
                if changed {
                    edit.bring_back(shell);
                    shell.capture_event();
                }
                true
            }
            Named::Enter | Named::Tab
                if changed
                    && (plain
                        || (*named == Named::Tab && *modifiers == keyboard::Modifiers::SHIFT)) =>
            {
                let used = edit.take(shell) && *named == Named::Enter;
                if used {
                    shell.capture_event();
                }
                used
            }
            _ => false,
        };
        self.settle(tree, None);
        kept
    }

    /// What `event` does to the closed box under GTK's rule with the focus in
    /// its text or on its arrow (GN-92.26): Alt+Down opens the list, and
    /// Space and Enter from the arrow, Down and Up take the option after and
    /// before, none at the ends, or with none chosen the first and the last
    /// (GN-92.32), Page Up and Page Down the first and the last, as Home and
    /// End on the arrow (GN-92.31), the caret then at the start and the focus
    /// where it was. Whether the key is used up.
    fn gtk_key(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::key::Named;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modifiers,
            repeat,
            ..
        }) = event
        else {
            return false;
        };
        let gtk = self.enabled && self.look.rule == Some(Rule::Gtk);
        if !gtk || shell.is_event_captured() {
            return false;
        }
        let in_text = field_focused::<Renderer::Paragraph>(tree);
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return false;
        };
        let on_arrow = state.beside == Beside::Arrow;
        if state.list.open || !(in_text || on_arrow) {
            return false;
        }
        let plain = modifiers.is_empty();
        let opens = match named {
            Named::ArrowDown if *modifiers == keyboard::Modifiers::ALT => true,
            Named::Space | Named::Enter if plain && on_arrow => true,
            Named::ArrowDown | Named::ArrowUp | Named::PageUp | Named::PageDown if plain => false,
            Named::Home | Named::End if plain && on_arrow => false,
            _ => return false,
        };
        shell.capture_event();
        if opens {
            if !repeat && !self.texts.is_empty() {
                self.open(state, renderer);
                state.beside = Beside::List;
                if let Some(input) = input_in::<Renderer::Paragraph>(tree) {
                    input.unfocus();
                }
                shell.invalidate_layout();
                shell.request_redraw();
            }
            return true;
        }
        let last = self.options.len().checked_sub(1);
        let row = match (named, self.selected) {
            (Named::ArrowDown, Some(row)) => row.checked_add(1),
            (Named::ArrowUp, Some(row)) => row.checked_sub(1),
            (Named::ArrowUp | Named::PageDown | Named::End, _) => last,
            _ => Some(0),
        };
        if row != self.selected
            && let Some(row) = row
            && let Some(option) = self.options.get(row)
        {
            self.selected = Some(row);
            state.typed = None;
            shell.publish((self.on_select)(option.clone()));
            if let Some(input) = input_in::<Renderer::Paragraph>(tree) {
                input.move_cursor_to_front();
            }
            shell.request_redraw();
        }
        true
    }

    /// Gives the arrow and the rings of both parts the focus as it is in the
    /// combo box's `tree`: in the text, on the arrow, in the open list none.
    fn learn_focus(&self, tree: &mut Tree) {
        let in_text = field_focused::<Renderer::Paragraph>(tree);
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        let on_arrow = state.beside == Beside::Arrow;
        if in_text || on_arrow {
            state.focus.focus();
        } else {
            state.focus.unfocus();
        }
        if self.parts.is_none() {
            state.rings = [Focus::default(); 2];
            return;
        }
        let held = [in_text, on_arrow];
        for (focus, held) in state.rings.iter_mut().zip(held) {
            if held {
                focus.focus();
            } else {
                focus.unfocus();
            }
        }
    }

    /// Takes in `event` for the arrow's focus and the rings of both parts, as
    /// [`FocusRing`] does for the one round a whole widget; what it does to
    /// the focus the next event or frame takes in.
    fn run_focus(&self, tree: &mut Tree, event: &Event, shell: &mut Shell<'_, Message>) {
        let before = state_of::<State<Renderer::Paragraph>>(tree)
            .map(|state| (state.rings, focus_flags(state.focus)));
        self.learn_focus(tree);
        let (Some((before, flags)), Some(state)) =
            (before, state_mut::<State<Renderer::Paragraph>>(tree))
        else {
            return;
        };
        state.focus.see(event, &[], shell);
        if let Event::Window(event) = event {
            state.focus.window_event(event);
        }
        if focus_flags(state.focus) != flags {
            shell.request_redraw();
        }
        let Some(parts) = &self.parts else {
            return;
        };
        let rings = state.rings.iter_mut().zip(before);
        for ((focus, before), (any, key)) in rings.zip(parts.pairs()) {
            let stays = [rings_stay((any, key))];
            focus.see(event, &stays, shell);
            if let Event::Window(event) = event {
                focus.window_event(event);
            }
            focus.come_and_go(event, &stays, shell);
            if focus.shown(any, key) != before.shown(any, key) {
                shell.request_redraw();
            }
        }
    }

    /// The row that completes `typed`, the text `event` typed into the field
    /// in `field`, wherever its caret is (windows.md E123).
    fn completed(&self, field: &Tree, event: &Event, typed: &str) -> Option<Completed> {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            text: Some(letters),
            modifiers,
            ..
        }) = event
        else {
            return None;
        };
        // Ctrl with Alt is AltGr, which types.
        let shortcut = modifiers.logo() || (modifiers.control() && !modifiers.alt());
        if shortcut || letters.chars().any(char::is_control) {
            return None;
        }
        let value = Value::new(typed);
        let (_, caret) = input_of::<Renderer::Paragraph>(field)?;
        let cursor::State::Index(at) = caret.state(&value) else {
            return None;
        };
        let row = winui::completing(&self.texts, typed)?;
        Some(Completed {
            row,
            from: at,
            to: Value::new(self.texts.get(row)?).len(),
        })
    }
}

/// iced's field in `tree`, the combo box's.
fn input_in<P: text::Paragraph + 'static>(tree: &mut Tree) -> Option<&mut text_input::State<P>> {
    tree.children
        .first_mut()
        .and_then(|field| field.children.first_mut())
        .and_then(state_mut::<text_input::State<P>>)
}

/// Whether the field in `tree`, the combo box's, holds the focus.
fn field_focused<P: text::Paragraph + 'static>(tree: &Tree) -> bool {
    tree.children
        .first()
        .and_then(input_of::<P>)
        .is_some_and(|(focused, _)| focused)
}

impl<'a, T, Message, Renderer> Widget<Message, Theme, Renderer> for Combo<'a, T, Message, Renderer>
where
    T: Clone,
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            list: ListState::new(),
            draft: Draft::default(),
            typed: None,
            pressed: false,
            beside: Beside::default(),
            on_column: false,
            arrow: Fades::default(),
            end: PartFade::default(),
            focus: Focus::default(),
            rings: [Focus::default(); 2],
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.field as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        let field: &dyn Widget<Message, Theme, Renderer> = &self.field;
        tree.diff_children(&[field]);
    }

    fn size(&self) -> Size<Length> {
        Widget::size(&self.field)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && let Some(mut edit) = self.edit(&mut state.draft)
        {
            let moved = edit.sync();
            if let Some(row) = moved.filter(|_| state.list.open) {
                state.list.go_to(row);
            }
            if self.field.value().to_string() != state.draft.text() {
                self.field.set_value(state.draft.text());
            }
        }
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && let Some(typed) = &mut state.typed
        {
            let value = self.field.value().to_string();
            if self.look.rule != Some(Rule::Gtk) || state.list.taken {
                state.typed = None;
            } else if typed.text == value {
                typed.over = None;
                self.selected = None;
            } else if typed.over.as_ref() != Some(&value) {
                state.typed = None;
            }
        }
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let node = Widget::layout(&mut self.field, child, renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(child), Some(field)) = (tree.children.first_mut(), layout.children().next()) {
            Widget::operate(&mut self.field, child, field, renderer, operation);
        }
        let size = match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        };
        let stop = self.enabled && self.look.rule == Some(Rule::Gtk);
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && (stop || state.beside.is_focused())
        {
            let arrow = self.look.edit_column_in(layout.bounds(), size);
            operation.focusable(None, arrow, &mut state.beside);
        }
        self.learn_focus(tree);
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
        let bounds = layout.bounds();
        let size = match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        };
        let column = self.look.edit_column_in(bounds, size);
        let on_column = self.enabled && cursor.is_over(column);
        let rule = self.look.rule;
        let at_release = rule.is_some_and(Rule::opens_at_release);
        let mut key_before = None;
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
            key_before = state.list.last_key.pressed();
            state.list.last_key.hear(event);
        }
        self.settle(tree, Some(&mut *shell));
        self.run_focus(tree, event, shell);
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
            if state.on_column != on_column {
                state.on_column = on_column;
                shell.request_redraw();
            }
            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                let shown = self.arrow_state(state);
                let fades = (self.look.edit_fades.as_ref())
                    .is_some_and(|runs| state.arrow.frame(runs, shown, *now).1);
                let end = self.end_state(state);
                let moves = self.look.edit_end_moves.as_ref();
                if state.end.frame(moves, end, *now) || fades {
                    shell.request_redraw();
                }
            }
            if !self.enabled && state.list.open {
                state.list.close();
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed
            && !on_column
            && let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && state.beside == Beside::Arrow
        {
            state.beside = Beside::Nowhere;
        }
        if pressed && on_column && !shell.is_event_captured() {
            let focused = field_focused::<Renderer::Paragraph>(tree);
            if let Some(input) = input_in::<Renderer::Paragraph>(tree) {
                // WinUI's press moves no focus (W-127), GTK's takes it to
                // the arrow (GN-92.22).
                match rule {
                    Some(Rule::Gtk) => input.unfocus(),
                    Some(Rule::Win) => {}
                    _ if !focused => input.focus(),
                    _ => {}
                }
            }
            if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
                if rule == Some(Rule::Gtk) {
                    state.beside = Beside::Arrow;
                    // Its ring shows where a key was pressed last before the
                    // press (GN-92.28).
                    if let Some(pressed) = key_before {
                        state.focus.focus_after_key(pressed);
                        if self.parts.is_some() {
                            let [_, arrow] = &mut state.rings;
                            arrow.focus_after_key(pressed);
                        }
                    }
                }
                state.pressed = true;
                // Qt's column closes an open list; iced's field keeps it.
                if !at_release {
                    if !state.list.open {
                        self.open(state, renderer);
                    } else if !self.look.edit_follows_the_focus() {
                        state.list.close();
                    }
                }
            }
            shell.invalidate_layout();
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        let released = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
        );
        let mut lets_go = false;
        if (released || matches!(event, Event::Touch(touch::Event::FingerLost { .. })))
            && let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree)
            && std::mem::take(&mut state.pressed)
        {
            shell.request_redraw();
            lets_go = released && on_column && at_release;
        }
        if lets_go {
            if rule == Some(Rule::Win)
                && let Some(input) = input_in::<Renderer::Paragraph>(tree)
            {
                input.focus();
                if matches!(event, Event::Mouse(_)) {
                    input.select_all();
                }
                self.settle(tree, None);
            }
            if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
                if state.list.open {
                    state.list.close();
                } else {
                    self.open(state, renderer);
                    if rule == Some(Rule::Gtk) {
                        state.beside = Beside::List;
                    }
                }
            }
            shell.invalidate_layout();
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        let focused = field_focused::<Renderer::Paragraph>(tree);
        if let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) {
            let over = cursor.is_over(bounds);
            let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
            // With the list open the wheel over the box is used up, nothing
            // chosen (E122).
            let wheel = wheel && over && focused && state.list.open && rule == Some(Rule::Win);
            if (state.list.keeps_escape(event, focused) || wheel) && !shell.is_event_captured() {
                shell.capture_event();
                return;
            }
            // AppKit's opens on Down alone, and not as it is typed in
            // (F2I-5.2); its field would take the key to the text's end.
            if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = event
                && self.enabled
                && focused
                && !state.list.open
                && !shell.is_event_captured()
                && rule.is_some_and(|rule| rule.opens(event, ListKeys::Arrows))
            {
                if !repeat {
                    self.open(state, renderer);
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                shell.capture_event();
                return;
            }
        }
        if self.text_key(tree, event, shell) || self.gtk_key(tree, event, renderer, shell) {
            return;
        }
        let (Some(child), Some(field)) = (tree.children.first_mut(), layout.children().next())
        else {
            return;
        };
        let mut messages = Vec::new();
        let mut inner = Shell::new(&mut messages);
        Widget::update(
            &mut self.field,
            child,
            event,
            field,
            cursor,
            renderer,
            clipboard,
            &mut inner,
            viewport,
        );
        let published = !inner.is_empty();
        shell.merge(inner, |message| message);
        let text = self.typed.borrow_mut().take();
        let completed = (text.as_deref())
            .filter(|_| self.edited.is_some())
            .and_then(|text| self.completed(child, event, text));
        if let Some(Completed { from, to, .. }) = completed
            && let Some(input) = input_in::<Renderer::Paragraph>(tree)
        {
            input.select_range(from, to);
        }
        let focused = field_focused::<Renderer::Paragraph>(tree);
        let Some(state) = state_mut::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        if let Some(text) = text {
            if rule == Some(Rule::Gtk) {
                self.selected = None;
                state.typed = Some(TypedText {
                    text: text.clone(),
                    over: Some(self.field.value().to_string()),
                });
            }
            let row = completed.map(|completed| completed.row);
            if let Some(mut edit) = self.edit(&mut state.draft) {
                edit.type_in(text, row);
            }
            if let Some(row) = row.filter(|_| state.list.open) {
                state.list.go_to(row);
            }
            shell.invalidate_layout();
            shell.request_redraw();
        }
        let typed = published && matches!(event, Event::Keyboard(_));
        if self.enabled && focused && !state.list.open {
            // Closed, as Qt's editable combo box (K185): Alt+Down and F4
            // open the list; Up, Down, Page Up and Page Down choose another
            // option without opening it; Space, Home, End, Enter and Return
            // stay the field's.
            let mut opens = typed && rule.is_none();
            if rule == Some(Rule::Win) && !shell.is_event_captured() {
                match event {
                    Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) => {
                        let keys = ListKeys::Arrows;
                        let word = &mut state.list.word;
                        let now = Instant::now();
                        if winui::closed(event, &self.texts, self.selected, keys, word, now)
                            == OnClosed::Open
                        {
                            opens = !repeat;
                            shell.capture_event();
                        }
                    }
                    Event::Mouse(mouse::Event::WheelScrolled { delta })
                        if cursor.is_over(bounds) =>
                    {
                        let count = self.texts.len();
                        if let Some(mut edit) = self.edit(&mut state.draft)
                            && let Some(to) = winui::wheeled(*delta, count, edit.row())
                        {
                            if let Some(row) = to {
                                edit.take_row(row, shell);
                            }
                            shell.capture_event();
                        }
                    }
                    _ => {}
                }
            }
            if let Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) = event
                && self.look.qt_keys
                && !shell.is_event_captured()
            {
                use keyboard::key::Named;
                if matches!(key, keyboard::Key::Named(Named::F4))
                    || (modifiers.alt() && *key == keyboard::Key::Named(Named::ArrowDown))
                {
                    opens = !repeat;
                    shell.capture_event();
                } else if let Some(row) = row_for_key(
                    &self.texts,
                    self.selected,
                    key,
                    None,
                    ListKeys::Arrows,
                    true,
                ) {
                    // A held key moves on every repeat, as Qt's does.
                    if self.selected != Some(row)
                        && let Some(option) = self.options.get(row)
                    {
                        self.selected = Some(row);
                        shell.publish((self.on_select)(option.clone()));
                    }
                    shell.capture_event();
                }
            }
            if opens {
                self.open(state, renderer);
                shell.invalidate_layout();
            }
        }
        // Where the theme states no model of these keys, iced's own
        // `ComboBox`'s rule: the list shows while the field holds the focus
        // and there are options, the window's focus aside, and a row taken
        // gives the focus up (iced_widget 0.14.2 `src/combo_box.rs`,
        // `overlay`).
        let taken = std::mem::take(&mut state.list.taken);
        if taken {
            state.typed = None;
        }
        let mut unfocus = false;
        let follows = self.look.edit_follows_the_focus();
        if follows && self.enabled {
            // A field that keeps its focus at Escape (`GtkEntry`) gives it
            // up here, as iced's own does.
            let escaped = matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
            ) && !shell.is_event_captured();
            if focused && escaped {
                unfocus = true;
                shell.capture_event();
            } else if focused && taken {
                unfocus = true;
            } else if focused && !state.list.open && !self.texts.is_empty() {
                self.open(state, renderer);
                shell.invalidate_layout();
            }
        }
        let window_lost = !follows && matches!(event, Event::Window(window::Event::Unfocused));
        let emptied = follows && self.texts.is_empty();
        let held = focused || state.beside == Beside::List;
        if state.list.open && (!held || unfocus || window_lost || emptied) {
            state.list.close();
            shell.invalidate_layout();
            shell.request_redraw();
        }
        state.list.appear(&self.look.list.comings, event, shell);
        if unfocus
            && let Some(input) = tree
                .children
                .first_mut()
                .and_then(|field| field.children.first_mut())
                .and_then(state_mut::<text_input::State<Renderer::Paragraph>>)
        {
            input.unfocus();
            shell.request_redraw();
        }
        self.settle(tree, Some(shell));
    }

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
        if let (Some(child), Some(field)) = (tree.children.first(), layout.children().next()) {
            Widget::draw(
                &self.field,
                child,
                renderer,
                theme,
                style,
                field,
                cursor,
                viewport,
            );
        }
        let Some(state) = state_of::<State<Renderer::Paragraph>>(tree) else {
            return;
        };
        let shown = self.arrow_state(state);
        let color = self.field.text_color(theme);
        let paint = faded_paint(
            self.look.edit_fades.as_ref(),
            &state.arrow,
            shown,
            color,
            |x| *self.look.edit_arrow.at(x),
        );
        let size = match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        };
        let bounds = layout.bounds();
        let arrow = self.look.edit_column_in(bounds, size);
        let end_state = self.end_state(state);
        let end = self.look.edit_end_at(end_state);
        let [rest, hover, disabled] = &self.look.edit_button;
        let button = match (self.enabled, state.on_column) {
            (false, _) => disabled,
            (true, true) => hover,
            (true, false) => rest,
        };
        let column = match (end, button) {
            (Some(end), _) => {
                let moves = self.look.edit_end_moves.as_ref();
                let way = state
                    .end
                    .look(moves, end_state, |x| match self.look.edit_end_at(x) {
                        Some(other) => other.look().clone(),
                        None => end.look().clone().cleared(),
                    });
                let look = way.as_ref().unwrap_or_else(|| end.look());
                end.paint(renderer, bounds, arrow, self.look.rtl, look);
                arrow
            }
            (None, Some(button)) => button.paint(renderer, arrow),
            (None, None) => arrow,
        };
        draw_arrow(renderer, &self.look, column, paint, ink(color), size);
        let Some(parts) = &self.parts else {
            return;
        };
        let places = PartRings::places(bounds, arrow, self.look.rtl);
        for ((focus, (any, key)), place) in state.rings.iter().zip(parts.pairs()).zip(places) {
            if let Some(ring) = focus.shown(any, key) {
                for (quad, background) in [ring.quad(place), ring.inner_quad(place)]
                    .into_iter()
                    .flatten()
                {
                    renderer.fill_quad(quad, background);
                }
            }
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
        let size = match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        };
        if self.enabled && cursor.is_over(self.look.edit_column_in(layout.bounds(), size)) {
            return mouse::Interaction::Pointer;
        }
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(field)) => {
                Widget::mouse_interaction(&self.field, child, field, cursor, viewport, renderer)
            }
            _ => mouse::Interaction::default(),
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let size = match self.look.text_size {
            Some(size) => size,
            None => renderer.default_size().0,
        };
        let arrow = self.look.edit_column_in(layout.bounds(), size);
        let size = self.row_size(renderer);
        let font = self.font_of(renderer);
        // A row the list took, which keeps its event from the field, gives
        // the focus up as iced's own `ComboBox`'s does, where the list
        // follows the focus as it does ([`ListState::taken`]).
        let follows = self.look.edit_follows_the_focus();
        self.settle(tree, None);
        let focused = field_focused::<Renderer::Paragraph>(tree);
        let state = state_mut::<State<Renderer::Paragraph>>(tree)?;
        let taken = std::mem::take(&mut state.list.taken);
        if taken {
            state.typed = None;
        }
        if follows
            && focused
            && taken
            && let Some(input) = tree
                .children
                .first_mut()
                .and_then(|field| field.children.first_mut())
                .and_then(state_mut::<text_input::State<Renderer::Paragraph>>)
        {
            input.unfocus();
        }
        let state = state_mut::<State<Renderer::Paragraph>>(tree)?;
        let emptied = follows && self.texts.is_empty();
        if (!self.enabled || emptied) && state.list.open {
            state.list.close();
        }
        if !state.list.is_shown(&self.look.list.comings) {
            return None;
        }
        let mut edit = None;
        if let Some(edited) = &mut self.edited {
            edit = Some(Edit {
                draft: &mut state.draft,
                value: &mut edited.value,
                options: self.options,
                texts: &self.texts,
                on_select: &*self.on_select,
                on_input: &*edited.on_input,
            });
        }
        let list = ListOverlay::new(
            &mut state.list,
            &self.look,
            moved(field_in(layout.bounds(), self.look.margin), translation),
            (self.options, &mut self.selected),
            &self.texts,
            Swatches::default(),
            &*self.on_select,
            None,
            size,
            font,
            ListKeys::Arrows,
            &[],
        )
        .editing(edit)
        .leaving(moved(arrow, translation));
        Some(overlay::Element::new(Box::new(list)))
    }
}

impl<'a, T, Message, Renderer> From<ComboBox<'a, T, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    T: ToString + PartialEq + Clone + 'a,
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    /// The box, and round it while it holds the focus, the theme's ring, as
    /// round a [`TextField`].
    fn from(combo_box: ComboBox<'a, T, Message, Renderer>) -> Self {
        let (ring, key_ring) = combo_box.field.rings();
        FocusRing::keyed(Element::new(combo_box.built()), ring, key_ring).into()
    }
}
