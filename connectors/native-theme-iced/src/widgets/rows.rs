//! The rows of a list and a side bar ([`ListRow`]), and the view that
//! shows them: a framed panel that holds the focus and answers the keys,
//! round a scroll area of the rows, each drawn by the row painter in its
//! state.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, image, keyboard, mouse, renderer, svg, text, touch, window,
};
use native_theme::{ResolvedTheme, WidgetState};

use super::button::Icon;
use super::drop_down::{Reveal, moved};
use super::mark::MarkPaint;
use super::row::{Fitted, RowLook, inside, paint_row};
use super::scroll::{
    Scroll, ScrollLook, offset_of, operate_disabled, reaches_disabled, scroll_with,
    unfocus_disabled,
};
use super::text_field::{state_mut, state_of};
use crate::fade::{Fades, FlagRuns, faded_look};
use crate::focus_ring::{Focus, RingLook, key_or_pointer};
use crate::opacity::ink;
use crate::paint::{Look, paint_part};

/// The homes of the row part `$part` in the states a row is read in, in
/// their order (selected or not, then the pointer's, then the view's
/// state: [`super::list::row_states`]), each `$part(<flags>$query)`.
macro_rules! row_homes {
    ($part:literal, $query:literal) => {
        [
            concat!($part, "(NONE", $query, ")"),
            concat!($part, "(UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(HOVER", $query, ")"),
            concat!($part, "(HOVER|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(PRESSED", $query, ")"),
            concat!($part, "(PRESSED|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED", $query, ")"),
            concat!($part, "(SELECTED|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED|HOVER", $query, ")"),
            concat!($part, "(SELECTED|HOVER|UNFOCUSED_VIEW", $query, ")"),
            concat!($part, "(SELECTED|PRESSED", $query, ")"),
            concat!($part, "(SELECTED|PRESSED|UNFOCUSED_VIEW", $query, ")"),
        ]
    };
}
pub(crate) use row_homes;

/// The homes of the current item's frame `$part` in the states it is read
/// in, in their order (selected or not, then the pointer's state, then the
/// focus a pointer gave and one a key gave: [`focus_index`]), each
/// `$part(<flags>$query)`.
macro_rules! focus_homes {
    ($part:literal, $query:literal) => {
        [
            concat!($part, "(FOCUSED", $query, ")"),
            concat!($part, "(FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(HOVER|FOCUSED", $query, ")"),
            concat!($part, "(HOVER|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(PRESSED|FOCUSED", $query, ")"),
            concat!($part, "(PRESSED|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|FOCUSED", $query, ")"),
            concat!($part, "(SELECTED|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|HOVER|FOCUSED", $query, ")"),
            concat!($part, "(SELECTED|HOVER|FOCUSED|FOCUS_VISIBLE", $query, ")"),
            concat!($part, "(SELECTED|PRESSED|FOCUSED", $query, ")"),
            concat!(
                $part,
                "(SELECTED|PRESSED|FOCUSED|FOCUS_VISIBLE",
                $query,
                ")"
            ),
        ]
    };
}
pub(crate) use focus_homes;

/// The focus the current item's frame is read in: one a pointer gave, and
/// one a key gave.
pub(crate) const FOCUS: [WidgetState; 2] = [
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// How many states the current item's frame is read in: unselected and
/// selected, each in every pointer's state and focus.
pub(crate) const FOCUS_STATES: usize = 2 * POINTER.len() * FOCUS.len();

/// The index in [`RowsLook::focus`] of the frame of a current item
/// selected or not, in the pointer's state `pointer` (an index into its
/// table), in a view a key gave the focus to where `key`.
pub(crate) fn focus_index(selected: bool, pointer: usize, key: bool) -> Option<usize> {
    usize::from(selected)
        .checked_mul(POINTER.len())?
        .checked_add(pointer)?
        .checked_mul(FOCUS.len())?
        .checked_add(usize::from(key))
}

/// The frame of the current item `part` at `home`, where it states a fill
/// or a line; none where it states neither.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
pub(crate) fn focus_frame(
    part: &native_theme::PartStyle,
    home: &'static str,
) -> crate::Mapped<Option<RowLook>> {
    if part
        .stated
        .intersects(native_theme::PartStated::FILL | native_theme::PartStated::STROKE)
    {
        RowLook::of(part, home, None).map(Some)
    } else {
        Ok(None)
    }
}

/// The current row a list or a table keeps, as Qt's item views keep their
/// current index (kde-more.md K267, K271): the chosen row while one is
/// chosen, and the row last current while none is, kept while the
/// selection is cleared and while the focus is away. A view given the
/// focus with none current makes its first row current, unselected (the
/// first not disabled, K274), whatever gave the focus (a key, Shift+Tab
/// too, the application, the window's activation), but a press that falls
/// on no row (under the rows, on the scroll bar, K273 (2); on a disabled
/// row, K274 (6)), which leaves none current until a key or the window's
/// activation. Where the count of rows changes, whether the
/// application replaces them or adds or removes a row, none is current,
/// and none is made current while the view keeps the focus, until a key
/// (K273 (5), for replaced rows: a count is all the view is told, so a row
/// added, where Qt keeps the current index, is taken as a replacement).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Current {
    /// The row last current.
    row: Option<usize>,
    /// Whether a press on no row, or a change of the rows, left the view
    /// that holds the focus with no row current.
    bare: bool,
    /// The count of rows the last [`Self::follow`] saw; none before it.
    count: Option<usize>,
}

impl Current {
    /// The current row of a view of `count` rows whose first not disabled
    /// is `first`, the one at `selected` chosen, with the focus `focus`:
    /// the chosen row, else the row last current, else `first` where the
    /// view holds the focus (also before [`Self::follow`] has seen the
    /// focus an operation gave); none in a view of no rows, in one a press
    /// on no row gave the focus with none current, and, but the chosen row,
    /// where the count of rows is not the one [`Self::follow`] saw last.
    pub(crate) fn row(
        &self,
        selected: Option<usize>,
        (count, first): (usize, Option<usize>),
        focus: &Focus,
    ) -> Option<usize> {
        let valid = |row: &usize| *row < count;
        let chosen = selected.filter(valid);
        if self.count.is_some_and(|seen| seen != count) {
            return chosen;
        }
        let held = focus.field && focus.window && !self.bare;
        chosen
            .or(self.row.filter(valid))
            .or_else(|| first.filter(|_| held).filter(valid))
    }

    /// `row` made current.
    pub(crate) fn set(&mut self, row: usize) {
        self.row = Some(row);
        self.bare = false;
    }

    /// The current row after an event, the one at `selected` chosen among
    /// `count`, the first not disabled `first`, with the view's focus
    /// `focus` after it: `empty_press` where the event was a press on no
    /// row, `activated` where it was the window's activation.
    pub(crate) fn follow(
        &mut self,
        (selected, count, first): (Option<usize>, usize, Option<usize>),
        focus: &Focus,
        empty_press: bool,
        activated: bool,
    ) {
        if self.count.is_some_and(|seen| seen != count) {
            self.row = None;
            self.bare = true;
        }
        self.count = Some(count);
        if let Some(row) = selected.filter(|row| *row < count) {
            self.set(row);
        }
        self.row = self.row.filter(|row| *row < count);
        if !focus.field || activated {
            self.bare = false;
        }
        if empty_press && self.row.is_none() {
            self.bare = true;
        }
        self.row = self.row(selected, (count, first), focus);
    }
}

/// What a key does to the current row of a list or a table: the row to make
/// current and choose, where it chooses one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    /// The key is not the view's, or the view has no rows.
    Pass,
    /// The key is the view's but moves to where the current row already is,
    /// which it leaves as it is (K271: Up and Home on the first row after
    /// Tab leave it current and unselected).
    Stay,
    /// The row made current and chosen.
    To(usize),
}

/// What `key` does in a view whose current row is `from` (none where a
/// press under the rows gave it the focus), among the rows at `rows`, those
/// `disabled` passed over ([`enabled_target`]), as [`key_target`] says:
/// from no current row every moving key makes the first row not disabled
/// current and chosen (K271: Down, Up, Home, End and Page Down alike); from
/// one, the row it moves to, or nothing where that is the current row
/// itself or no row past a disabled one is left. `moved` says whether the
/// key moves the current cell along its row, as a table's Home and End do.
pub(crate) fn key_move(
    key: (keyboard::key::Named, bool),
    keys: Keys,
    from: Option<usize>,
    (rows, page, grid): (&[Rectangle], Option<f32>, f32),
    disabled: &[bool],
    moved: bool,
) -> Move {
    let count = rows.len();
    let Some(at) = from else {
        return first_enabled(count, disabled).map_or(Move::Pass, Move::To);
    };
    let Some(next) = key_target(key, keys, Some(at), rows, page, grid) else {
        return Move::Pass;
    };
    match enabled_target(key.0, next, count, disabled) {
        Some(next) if next != at || moved => Move::To(next),
        None if moved => Move::To(at),
        _ => Move::Stay,
    }
}

/// Whether `event` is a press of Space with no modifier.
pub(crate) fn is_space(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            modifiers,
            ..
        }) if modifiers.is_empty()
    )
}

/// Whether `event` is a press of Space with Control alone.
pub(crate) fn is_control_space(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            modifiers,
            ..
        }) if *modifiers == keyboard::Modifiers::CTRL
    )
}

/// The message Control with Space sends in a view whose current row is
/// `current`, the one at `selected` chosen: the current row's choice
/// cleared where it is the chosen one (none where the view has no
/// `on_deselect`), else the current row chosen, as Ctrl+Space toggles the
/// current item's selection in a Qt item view, leaving it current
/// (kde-more.md K271 (2), K273 (4)).
pub(crate) fn toggled<Message>(
    current: usize,
    selected: Option<usize>,
    on_select: &dyn Fn(usize) -> Message,
    on_deselect: Option<&dyn Fn() -> Message>,
) -> Option<Message> {
    if selected == Some(current) {
        on_deselect.map(|deselect| deselect())
    } else {
        Some(on_select(current))
    }
}

/// The pointer's states a row is read in: at rest, hovered, pressed.
pub(crate) const POINTER: [WidgetState; 3] =
    [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

/// The view's states a row is read in: the view holding the focus, and
/// lacking it.
pub(crate) const VIEW: [WidgetState; 2] = [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW];

/// The states the frame is read in, in the order of [`FrameLook::looks`].
pub(crate) const FRAME: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::HOVER),
];

/// The frame round a view's rows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameLook {
    /// By [`FRAME`]: at rest, under the pointer, with the focus, and both.
    pub(crate) looks: [Look; 4],
    /// The frame's fades, where the theme states them.
    runs: Option<FlagRuns>,
}

impl FrameLook {
    /// The frame of `r` in the states of [`FRAME`], the part `part` gives
    /// for each, at `homes`, with its fades at `fades`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at a state's home where its part is one iced
    /// cannot draw ([`Look::of`]).
    pub(crate) fn of(
        r: &ResolvedTheme,
        homes: [&'static str; 4],
        fades: &'static str,
        part: impl Fn(WidgetState) -> native_theme::PartStyle,
    ) -> crate::Mapped<Self> {
        let [rest, hovered, focused, both] = homes;
        let [s0, s1, s2, s3] = FRAME;
        let at_rest = part(s0);
        Ok(Self {
            looks: [
                Look::of(&at_rest, rest, None)?,
                Look::of(&part(s1), hovered, None)?,
                Look::of(&part(s2), focused, None)?,
                Look::of(&part(s3), both, None)?,
            ],
            runs: FlagRuns::of(r, at_rest.stated_fades(), fades),
        })
    }

    /// The frame at rest.
    pub(crate) fn rest(&self) -> &Look {
        let [rest, ..] = &self.looks;
        rest
    }

    /// The frame at `now` of a view with the focus or not, the pointer over
    /// it or not: its fades turned, the next frame asked for while one is
    /// drawn.
    pub(crate) fn frame<Message>(
        &self,
        fades: &mut Fades,
        (focused, over): (bool, bool),
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(runs) = &self.runs
            && fades.frame(runs, frame_state(focused, over), now).1
        {
            shell.request_redraw();
        }
    }

    /// The frame of a view with the focus or not, the pointer over it or
    /// not, drawn by `fades`.
    pub(crate) fn look(&self, fades: &Fades, focused: bool, over: bool) -> Look {
        faded_look(
            self.runs.as_ref(),
            fades,
            frame_state(focused, over),
            |state| {
                FRAME
                    .iter()
                    .zip(&self.looks)
                    .find_map(|(at, look)| (*at == state).then_some(look))
                    .unwrap_or_else(|| self.rest())
                    .clone()
            },
        )
    }
}

/// The state of [`FRAME`] of a view with the focus or not, the pointer over
/// it or not.
fn frame_state(focused: bool, over: bool) -> WidgetState {
    let [rest, hovered, held, both] = FRAME;
    match (focused, over) {
        (false, false) => rest,
        (false, true) => hovered,
        (true, false) => held,
        (true, true) => both,
    }
}

/// How many states a row is read in: unselected and selected, each in
/// every pointer's and view's state.
pub(crate) const STATES: usize = 2 * POINTER.len() * VIEW.len();

/// The index in [`RowsLook::rows`] of a row selected or not, in the
/// pointer's state `pointer` and the view's `view`, each an index into its
/// table.
pub(crate) fn index_of(selected: bool, pointer: usize, view: usize) -> Option<usize> {
    usize::from(selected)
        .checked_mul(POINTER.len())?
        .checked_add(pointer)?
        .checked_mul(VIEW.len())?
        .checked_add(view)
}

/// One row of a list or a side bar: a label, the caller's element, and an
/// optional icon before it.
pub struct ListRow<'a, Message, Renderer> {
    pub(crate) label: Element<'a, Message, Theme, Renderer>,
    pub(crate) icon: Option<Icon>,
    pub(crate) enabled: bool,
}

impl<'a, Message, Renderer> ListRow<'a, Message, Renderer> {
    /// A row of `label`, with no icon, enabled.
    pub fn new(label: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            enabled: true,
        }
    }

    /// The row with `icon` before its label: in the row's icon colour, the
    /// label's where the theme states none, for [`Icon::in_text_color`];
    /// in its own colours for [`Icon::in_own_colors`].
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the row can be chosen, as a Qt item's `ItemIsEnabled` flag
    /// says. A disabled row is drawn as a disabled view's rows are, its
    /// part, highlight, label and icon asked with `DISABLED` too; a press
    /// on it chooses nothing and gives the view the focus with no row
    /// current, as a press under the rows does, and the keys pass over it,
    /// Up and Down to the row beyond it (kde-more.md K274 (6), (7), KDE's
    /// list and table; a side bar's alike, not measured); a control in it
    /// takes no press, no key and no focus.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Whether `disabled`, which holds a flag for each row, marks row `row`
/// disabled; a row past its end is not.
pub(crate) fn is_disabled(disabled: &[bool], row: usize) -> bool {
    disabled.get(row).is_some_and(|off| *off)
}

/// The first of `count` rows not `disabled`.
pub(crate) fn first_enabled(count: usize, disabled: &[bool]) -> Option<usize> {
    (0..count).find(|row| !is_disabled(disabled, *row))
}

/// The row a key `named` whose target is `target` makes current among
/// `count` rows, those `disabled` passed over: `target` where it is not
/// disabled, else the nearest row past it in the key's way that is not,
/// down for Down, Page Down and Home, up for Up, Page Up and End (K274 (6):
/// Down from row 0 to row 2 past a disabled row 1, Up back to row 0); none
/// where there is none.
pub(crate) fn enabled_target(
    named: keyboard::key::Named,
    target: usize,
    count: usize,
    disabled: &[bool],
) -> Option<usize> {
    use keyboard::key::Named;
    let last = count.checked_sub(1)?;
    let enabled = |row: &usize| !is_disabled(disabled, *row);
    if matches!(named, Named::ArrowDown | Named::PageDown | Named::Home) {
        (target..=last).find(enabled)
    } else {
        (0..=target.min(last)).rev().find(enabled)
    }
}

impl<'a, Message, Renderer> From<Element<'a, Message, Theme, Renderer>>
    for ListRow<'a, Message, Renderer>
{
    fn from(label: Element<'a, Message, Theme, Renderer>) -> Self {
        Self::new(label)
    }
}

/// What a row draws in one state: its own part under the highlight where
/// the theme states one, its highlight and label colour ([`RowLook`]), and
/// its icon's paint.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowPaint {
    pub(crate) under: Option<Fitted>,
    pub(crate) look: RowLook,
    pub(crate) icon: MarkPaint,
}

/// How far a row's last pixel row stands above its foot: Qt's
/// `QRect::bottom()` is `top() + height() - 1` (qrect.h at qtbase
/// v6.12.1), and Page Up measures from it.
const QT_RECT_BOTTOM: f32 = 1.0;

/// The keys a view answers while it holds the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keys {
    /// Up, Down, Home and End; Up, Down and Home choose the first row and
    /// End the last where none is chosen.
    SideBar,
    /// Up, Down, Home, End, Page Up and Page Down; [`key_move`] makes the
    /// first row current where none is (qtableview.cpp `moveCursor`, K271).
    List,
    /// A table's that selects rows, as `QTableView::moveCursor` moves its
    /// current cell: Up, Down, Page Up and Page Down move the row; Control
    /// with Home or End chooses the first or the last row; Home and End
    /// alone move the column, which leaves the row as it is; [`key_move`]
    /// makes the first row current where none is.
    Table,
}

/// What a view of rows draws and how it lays them out, read once from the
/// theme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowsLook {
    /// The frame.
    pub(crate) frame: FrameLook,
    /// The rows' room inside the frame, top, right, bottom, left: its line
    /// on each side plus its padding where stated.
    pub(crate) inset: [f32; 4],
    /// The corner radius of the frame's inside, which a row's highlight
    /// meets.
    pub(crate) inner_radius: f32,
    /// Each row state, by [`index_of`].
    pub(crate) rows: Vec<RowPaint>,
    /// The current row's frame while the view holds the focus, by
    /// [`focus_index`], where the theme states a fill or a line; empty in a
    /// view that never holds the focus.
    pub(crate) focus: Vec<Option<RowLook>>,
    /// The room between a row's edge and its content.
    pub(crate) content: Padding,
    /// A row's least height, where stated.
    pub(crate) min_height: Option<f32>,
    /// An icon's distance from the row's leading side, where stated; else
    /// it stands at the content's leading edge.
    pub(crate) icon_x: Option<f32>,
    /// An icon's size, where stated; else the svg's own.
    pub(crate) icon_size: Option<f32>,
    /// The space between an icon and its label.
    pub(crate) icon_gap: f32,
    /// What an icon adds to its row's height.
    pub(crate) icon_room: f32,
    /// The space between rows.
    pub(crate) gap: f32,
    /// A section header's colour, where stated.
    pub(crate) header: Option<Color>,
    /// The ring round the frame for a focus a pointer gave and one a key
    /// gave.
    pub(crate) ring: (Option<RingLook>, Option<RingLook>),
    /// The context's direction is right to left: the rows are mirrored.
    pub(crate) rtl: bool,
    /// The keys the view answers.
    pub(crate) keys: Keys,
}

/// A view of `rows` and `headers` drawn in `look`: the frame round a
/// scroll area of the rows, `width` by `height`, its bars in `scroll`
/// while it holds the focus and in `unfocused` (where given) while it
/// lacks it; `on_select` makes the message that chooses a row, and
/// `on_deselect`, where given, the one that clears the choice. Where not
/// `enabled` it answers no press, no key and no turn of the wheel, nor do
/// its rows' elements, and is no Tab stop; its looks are then a disabled
/// view's. A row not enabled ([`ListRow::enabled`]) is drawn in `off`, a
/// disabled view's look.
pub(crate) struct RowsView<'a, Message, Renderer> {
    pub(crate) look: Arc<RowsLook>,
    pub(crate) off: Arc<RowsLook>,
    pub(crate) rows: Vec<ListRow<'a, Message, Renderer>>,
    pub(crate) headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    pub(crate) selected: Option<usize>,
    pub(crate) on_select: Box<dyn Fn(usize) -> Message + 'a>,
    pub(crate) on_deselect: Option<Box<dyn Fn() -> Message + 'a>>,
    pub(crate) width: Length,
    pub(crate) height: Length,
    pub(crate) id: Option<widget::Id>,
    pub(crate) scroll: ScrollLook,
    pub(crate) unfocused: Option<ScrollLook>,
    pub(crate) enabled: bool,
}

impl<'a, Message, Renderer> From<RowsView<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    fn from(view: RowsView<'a, Message, Renderer>) -> Self {
        let RowsView {
            look,
            off,
            rows,
            headers,
            selected,
            on_select,
            on_deselect,
            width,
            height,
            id,
            scroll,
            unfocused,
            enabled,
        } = view;
        let shared = Rc::new(View {
            disabled: rows.iter().map(|row| !row.enabled).collect(),
            ..View::default()
        });
        let on_select: Rc<dyn Fn(usize) -> Message + 'a> = Rc::from(on_select);
        let on_deselect: Option<Rc<dyn Fn() -> Message + 'a>> = on_deselect.map(Rc::from);
        let inner = if width == Length::Shrink {
            Length::Shrink
        } else {
            Length::Fill
        };
        let count = rows.len();
        let content = Rows {
            rows,
            headers,
            selected,
            on_select: Rc::clone(&on_select),
            on_deselect: on_deselect.clone(),
            width: inner,
            look: Arc::clone(&look),
            off,
            view: Rc::clone(&shared),
            enabled,
        };
        let tall = if height == Length::Shrink {
            Length::Shrink
        } else {
            Length::Fill
        };
        let mut area = scroll_with(scroll, Scroll::Vertical, Element::new(content))
            .width(inner)
            .height(tall)
            .telling_presses(Rc::clone(&shared.hit))
            .framed(Rc::clone(&shared.frame), look.inner_radius);
        if let Some(unfocused) = unfocused {
            area = area.following(unfocused, Rc::clone(&shared.focused));
        }
        Element::new(Panel {
            area: area.into(),
            count,
            selected,
            on_select,
            on_deselect,
            width,
            height,
            id,
            look,
            view: shared,
            enabled,
        })
    }
}

/// What the view's panel and its rows share: whether the view holds the
/// focus, which its rows' view state and its bars follow, whether the last
/// press fell on a row or on a bar, and, as the panel was last drawn, the
/// frame's inside in the window, where the rows' corners round, the rows'
/// scroll translation, and the current row while the view holds the focus,
/// with whether a key gave it; the row the last press fell on; the
/// keyboard's modifiers, as the panel's [`State`] keeps them; which rows
/// are disabled, a flag a row.
#[derive(Debug, Default)]
struct View {
    focused: Rc<Cell<bool>>,
    hit: Rc<Cell<bool>>,
    pressed_row: Cell<Option<usize>>,
    frame: Rc<Cell<Rectangle>>,
    scrolled: Cell<Vector>,
    current: Cell<Option<(usize, bool)>>,
    modifiers: Cell<keyboard::Modifiers>,
    disabled: Vec<bool>,
}

/// The view as drawn: the frame, its focus and keys, round the scroll area
/// of its [`Rows`].
struct Panel<'a, Message, Renderer> {
    area: Element<'a, Message, Theme, Renderer>,
    count: usize,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    width: Length,
    height: Length,
    id: Option<widget::Id>,
    look: Arc<RowsLook>,
    view: Rc<View>,
    enabled: bool,
}

/// The panel's own state: its focus, whether the pointer was over it at the
/// last event, its frame's fades, a list's current row, and the keyboard's
/// modifiers as the last change of them left them, kept here, as the
/// [`View`] is new at each `view`.
struct State {
    focus: Focus,
    over: bool,
    fades: Fades,
    current: Current,
    modifiers: keyboard::Modifiers,
}

/// The rows' layout inside the panel's `layout`: the scroll area's
/// content.
pub(crate) fn content(layout: Layout<'_>) -> Option<Layout<'_>> {
    layout
        .children()
        .next()?
        .children()
        .next()?
        .children()
        .next()
}

/// The key of `event` a view answers: a press of Up, Down, Home, End, Page
/// Up or Page Down, repeats too; and whether Control is held with it.
pub(crate) fn view_key(event: &Event) -> Option<(keyboard::key::Named, bool)> {
    use keyboard::key::Named;
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key:
                keyboard::Key::Named(
                    named @ (Named::ArrowUp
                    | Named::ArrowDown
                    | Named::Home
                    | Named::End
                    | Named::PageUp
                    | Named::PageDown),
                ),
            modifiers,
            ..
        }) => Some((*named, modifiers.control())),
        _ => None,
    }
}

/// The row `key`, with Control held where `control`, chooses from
/// `selected` among the rows at `rows`, shown in a view `page` high whose
/// rows end in a grid line `grid` wide, for a view answering `keys`: the
/// one above, below, the first, the last, or a page up or down (the row
/// that holds the point one view's height above the selected row's last
/// pixel row, its visual rectangle less the grid line, or below its top,
/// else the first or the last: qtableview.cpp `moveCursor`, `MovePageUp`,
/// `MovePageDown` and `visualRect` at qtbase v6.12.1); with no row chosen,
/// the first for the keys [`Keys`] says.
pub(crate) fn key_target(
    (key, control): (keyboard::key::Named, bool),
    keys: Keys,
    selected: Option<usize>,
    rows: &[Rectangle],
    page: Option<f32>,
    grid: f32,
) -> Option<usize> {
    use keyboard::key::Named;
    let last = rows.len().checked_sub(1)?;
    let chosen = selected.filter(|at| *at <= last);
    let list = keys != Keys::SideBar;
    if keys == Keys::Table
        && !control
        && let (Named::Home | Named::End, Some(at)) = (key, chosen)
    {
        return Some(at);
    }
    let paged = matches!(key, Named::PageUp | Named::PageDown);
    if paged && !list {
        return None;
    }
    let Some(at) = chosen else {
        return match key {
            Named::End if !list => Some(last),
            _ => Some(0),
        };
    };
    let holding = |y: f32| {
        rows.iter()
            .position(|row| row.y <= y && y < row.y + row.height)
    };
    match key {
        Named::Home => Some(0),
        Named::End => Some(last),
        Named::ArrowUp => Some(at.saturating_sub(1)),
        Named::ArrowDown => Some(at.saturating_add(1).min(last)),
        Named::PageUp => page.and_then(|page| {
            rows.get(at)
                .and_then(|row| holding(row.y + row.height - grid - QT_RECT_BOTTOM - page))
                .or(Some(0))
        }),
        Named::PageDown => page.map(|page| {
            rows.get(at)
                .and_then(|row| holding(row.y + page))
                .unwrap_or(last)
        }),
        _ => None,
    }
}

/// The ring `focus` shows of `ring` round `bounds`, drawn in a layer over
/// `viewport`.
pub(crate) fn paint_ring<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    focus: &Focus,
    ring: (Option<RingLook>, Option<RingLook>),
    bounds: Rectangle,
    viewport: Rectangle,
) {
    let (pointer, key) = ring;
    if let Some(ring) = focus.shown(pointer, key) {
        let quads: Vec<_> = [ring.quad(bounds), ring.inner_quad(bounds)]
            .into_iter()
            .flatten()
            .collect();
        renderer.with_layer(viewport, |renderer| {
            for (quad, background) in quads {
                renderer.fill_quad(quad, background);
            }
        });
    }
}

/// The span `(top, bottom)` of row `row` of the content laid out at
/// `content`, from the content's top: what [`Reveal`] scrolls into view.
pub(crate) fn span_of(content: Rectangle, row: Rectangle) -> (f32, f32) {
    let top = row.y - content.y;
    (top, top + row.height)
}

impl<Message, Renderer> Panel<'_, Message, Renderer> {
    /// The count of rows and the first not disabled.
    fn rows(&self) -> (usize, Option<usize>) {
        (self.count, first_enabled(self.count, &self.view.disabled))
    }

    /// The current row of the view in `state`: a list's [`Current`]; a
    /// side bar's chosen row.
    fn current(&self, state: &State) -> Option<usize> {
        if self.look.keys == Keys::List {
            state.current.row(self.selected, self.rows(), &state.focus)
        } else {
            self.selected.filter(|row| *row < self.count)
        }
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Panel<'_, Message, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            over: false,
            fades: Fades::default(),
            current: Current::default(),
            modifiers: keyboard::Modifiers::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.area)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.area));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    /// One node: the scroll area inside the frame's line and padding.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [top, right, bottom, left] = self.look.inset;
        let limits = limits.width(self.width).height(self.height);
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(limits.resolve(self.width, self.height, Size::ZERO));
        };
        let area = self.area.as_widget_mut().layout(
            child,
            renderer,
            &limits.shrink(Size::new(left + right, top + bottom)),
        );
        let inner = area.size();
        let size = limits.resolve(
            self.width,
            self.height,
            Size::new(inner.width + left + right, inner.height + top + bottom),
        );
        layout::Node::with_children(size, vec![area.move_to(Point::new(left, top))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.enabled
            && let Some(state) = state_mut::<State>(tree)
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
            let (count, first) = self.rows();
            let rows = (self.selected, count, first);
            (state.current).follow(rows, &state.focus, false, false);
        }
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            let mut operate = |operation: &mut dyn Operation| {
                if let (Some(child), Some(area)) =
                    (tree.children.first_mut(), layout.children().next())
                {
                    self.area
                        .as_widget_mut()
                        .operate(child, area, renderer, operation);
                }
            };
            if self.enabled {
                operate(operation);
            } else {
                operate_disabled(operation, operate);
            }
        });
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
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        if let Some(key) = key_or_pointer(event) {
            state.focus.key_last = key;
        }
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            _ => {}
        }
        if !self.enabled {
            state.focus.unfocus();
            if !reaches_disabled(event) {
                return;
            }
            if let Event::Window(window::Event::RedrawRequested(_)) = event {
                unfocus_disabled(|operation| self.operate(tree, layout, renderer, operation));
            }
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        self.view
            .focused
            .set(state.focus.field && state.focus.window);
        self.view.hit.set(false);
        self.view.pressed_row.set(None);
        self.view.modifiers.set(state.modifiers);
        if let (Some(child), Some(area)) = (tree.children.first_mut(), layout.children().next()) {
            self.area.as_widget_mut().update(
                child, event, area, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let over = cursor.is_over(layout.bounds());
        let mut reveal = None;
        let mut empty_press = false;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if !over {
                    state.focus.unfocus();
                } else if self.view.hit.get() || !shell.is_event_captured() {
                    // On no row: under the rows or on the scroll bar
                    // (K273 (2)).
                    empty_press = self.view.pressed_row.get().is_none();
                    state.focus.focus();
                    shell.capture_event();
                }
            }
            _ => {}
        }
        if let Some(row) = self.view.pressed_row.get() {
            state.current.set(row);
        }
        let activated = matches!(event, Event::Window(window::Event::Focused));
        let (count, first) = self.rows();
        let rows_now = (self.selected, count, first);
        (state.current).follow(rows_now, &state.focus, empty_press, activated);
        let held = state.focus.field && state.focus.window && !shell.is_event_captured();
        if held && self.look.keys == Keys::List && is_space(event) {
            // Space chooses the current row (K271); with none current it
            // does nothing.
            if let Some(row) = self.current(state) {
                if Some(row) != self.selected {
                    shell.publish((self.on_select)(row));
                }
                shell.capture_event();
            }
        } else if held && self.look.keys == Keys::List && is_control_space(event) {
            // Ctrl+Space toggles the current row's choice, leaving it
            // current; with none current it does nothing, as Space.
            if let Some(row) = self.current(state) {
                let on_deselect = self.on_deselect.as_deref();
                if let Some(message) = toggled(row, self.selected, &*self.on_select, on_deselect) {
                    shell.publish(message);
                }
                shell.capture_event();
            }
        }
        if let Some(named) = view_key(event).filter(|_| held) {
            let page = layout
                .children()
                .next()
                .and_then(|area| area.children().next())
                .map(|view| view.bounds().height);
            let rows: Vec<Rectangle> = content(layout)
                .map(|rows| {
                    rows.children()
                        .take(self.count)
                        .map(|row| row.bounds())
                        .collect()
                })
                .unwrap_or_default();
            let from = self.current(state);
            let disabled = &self.view.disabled;
            let moved = if self.look.keys == Keys::List {
                key_move(named, Keys::List, from, (&rows, page, 0.0), disabled, false)
            } else {
                key_target(named, self.look.keys, from, &rows, page, 0.0).map_or(
                    Move::Pass,
                    |next| {
                        enabled_target(named.0, next, rows.len(), disabled)
                            .map_or(Move::Stay, Move::To)
                    },
                )
            };
            if let Move::To(next) = moved {
                if Some(next) != self.selected {
                    shell.publish((self.on_select)(next));
                }
                state.current.set(next);
                reveal = Some(next);
            }
            if moved != Move::Pass {
                shell.capture_event();
            }
        }
        let focus = state.focus;
        self.view.focused.set(focus.field && focus.window);
        if focus != before || over != state.over {
            shell.request_redraw();
        }
        state.over = over;
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let shown = (focus.field && focus.window, over);
            self.look.frame.frame(&mut state.fades, shown, *now, shell);
        }
        let span = reveal.and_then(|next| {
            let rows = content(layout)?;
            let row = rows.children().nth(next)?.bounds();
            Some(span_of(rows.bounds(), row))
        });
        if let (Some((top, bottom)), Some(child), Some(area)) =
            (span, tree.children.first_mut(), layout.children().next())
        {
            let mut reveal = Reveal {
                top,
                bottom,
                done: false,
            };
            self.area
                .as_widget_mut()
                .operate(child, area, renderer, &mut reveal);
            shell.request_redraw();
        }
    }

    /// The frame; the scroll area of its rows; the ring round the frame.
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
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let look = &*self.look;
        let bounds = layout.bounds();
        let focused = state.focus.field && state.focus.window;
        self.view.focused.set(focused);
        self.view.current.set(
            self.current(state)
                .filter(|_| focused)
                .map(|row| (row, state.focus.by_key)),
        );
        paint_part(
            renderer,
            bounds,
            &look.frame.look(&state.fades, focused, state.over),
        );
        if let (Some(child), Some(area)) = (tree.children.first(), layout.children().next()) {
            self.view
                .frame
                .set(inside(bounds, look.frame.rest().line_sides()));
            self.view
                .scrolled
                .set(offset_of(child).unwrap_or(Vector::ZERO));
            self.area
                .as_widget()
                .draw(child, renderer, theme, style, area, cursor, viewport);
        }
        paint_ring(renderer, &state.focus, look.ring, bounds, *viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(area)) => self
                .area
                .as_widget()
                .mouse_interaction(child, area, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
        }
    }
}

/// The view's rows and section headers, the content of its scroll area.
struct Rows<'a, Message, Renderer> {
    rows: Vec<ListRow<'a, Message, Renderer>>,
    headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Rc<dyn Fn() -> Message + 'a>>,
    width: Length,
    look: Arc<RowsLook>,
    /// The look of a row not enabled: a disabled view's.
    off: Arc<RowsLook>,
    view: Rc<View>,
    enabled: bool,
}

/// The rows' own state: the row the pointer holds pressed, and what was
/// shown at the last redraw.
struct RowsState {
    pressed: Option<usize>,
    shown: Option<Shown>,
}

/// What a redraw showed: the row hovered, the row pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl<Message, Renderer> Rows<'_, Message, Renderer> {
    /// The row under `cursor`.
    fn row_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        layout
            .children()
            .take(self.rows.len())
            .position(|row| cursor.is_over(row.bounds()))
    }

    /// The pointer's state on row `i` in `state`, an index into
    /// [`POINTER`], with the pointer over row `hovered`.
    fn pointer_on(state: &RowsState, i: usize, hovered: Option<usize>) -> usize {
        if state.pressed == Some(i) && hovered == Some(i) {
            2
        } else if hovered == Some(i) && state.pressed.is_none() {
            1
        } else {
            0
        }
    }

    /// The paint of row `i` in `state`, with the pointer over row `hovered`;
    /// a disabled view's where the row is not enabled.
    fn row_paint(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> Option<&RowPaint> {
        let pointer = Self::pointer_on(state, i, hovered);
        let view = usize::from(!self.view.focused.get());
        let look = if is_disabled(&self.view.disabled, i) {
            &self.off
        } else {
            &self.look
        };
        look.rows
            .get(index_of(self.selected == Some(i), pointer, view)?)
    }

    /// The row under `cursor` where it is enabled.
    fn enabled_row_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        self.row_at(layout, cursor)
            .filter(|row| !is_disabled(&self.view.disabled, *row))
    }

    /// The frame of row `i` in `state`, with the pointer over row
    /// `hovered`, where it is the current row of a view that holds the
    /// focus and the theme states one.
    fn focus_frame(&self, state: &RowsState, i: usize, hovered: Option<usize>) -> Option<&RowLook> {
        let (current, key) = self.view.current.get()?;
        if current != i {
            return None;
        }
        let pointer = Self::pointer_on(state, i, hovered);
        self.look
            .focus
            .get(focus_index(self.selected == Some(i), pointer, key)?)?
            .as_ref()
    }
}

/// The item's box of a row laid out at `row`, its label at `label`, in a
/// view whose rows' content stands `content` inside them, mirrored where
/// `rtl`: the row, which with an icon begins the row's leading padding
/// before the label.
fn item_box(
    row: Rectangle,
    label: Rectangle,
    content: Padding,
    icon: bool,
    rtl: bool,
) -> Rectangle {
    if !icon {
        return row;
    }
    let lead = if rtl {
        row.x + row.width - (label.x + label.width) - content.left
    } else {
        label.x - row.x - content.left
    }
    .max(0.0)
    .min(row.width);
    Rectangle {
        x: if rtl { row.x } else { row.x + lead },
        width: row.width - lead,
        ..row
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Rows<'_, Message, Renderer>
where
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowsState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowsState {
            pressed: None,
            shown: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> = self
            .rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .collect();
        tree.diff_children(&children);
        let count = self.rows.len();
        if let Some(state) = state_mut::<RowsState>(tree) {
            state.pressed = state.pressed.filter(|i| *i < count);
            state.shown = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    /// One node per row, the label's node inside it and the icon's after
    /// it, then one per section header, the header's node inside it.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(&self.look);
        let c = look.content;
        let limits = limits.width(self.width);
        let room = limits.max().width;
        let icon_x = look.icon_x.unwrap_or(c.left);
        let text_x = |icon: Option<Size>| match icon {
            Some(size) => icon_x + size.width + look.icon_gap,
            None => c.left,
        };
        let count = self.rows.len();
        let split = count.min(tree.children.len());
        let (row_trees, header_trees) = tree.children.split_at_mut(split);
        let mut rows: Vec<(layout::Node, Option<Size>)> = Vec::with_capacity(count);
        for (row, child) in self.rows.iter_mut().zip(row_trees.iter_mut()) {
            let icon = row.icon.as_ref().map(|icon| match look.icon_size {
                Some(size) => Size::new(size, size),
                None => {
                    let own = renderer.measure_svg(&icon.handle);
                    Size::new(own.width as f32, own.height as f32)
                }
            });
            let label_room = (room - text_x(icon) - c.right).max(0.0);
            let inner = layout::Limits::new(Size::ZERO, Size::new(label_room, f32::INFINITY));
            rows.push((
                row.label.as_widget_mut().layout(child, renderer, &inner),
                icon,
            ));
        }
        let header_room = (room - c.x()).max(0.0);
        let headers: Vec<layout::Node> = self
            .headers
            .iter_mut()
            .zip(header_trees.iter_mut())
            .map(|((_, header), child)| {
                header.as_widget_mut().layout(
                    child,
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(header_room, f32::INFINITY)),
                )
            })
            .collect();
        let natural_row = rows
            .iter()
            .map(|(label, icon)| text_x(*icon) + label.size().width + c.right)
            .chain(headers.iter().map(|h| h.size().width + c.x()))
            .fold(0.0, f32::max);
        let width = limits
            .resolve(self.width, Length::Shrink, Size::new(natural_row, 0.0))
            .width;
        let mirrored = |x: f32, w: f32| if look.rtl { width - x - w } else { x };
        let tall = |content: f32| {
            let height = content + c.y();
            look.min_height.map_or(height, |min| height.max(min))
        };
        let mut y = 0.0;
        let place = |node: layout::Node, y: &mut f32| {
            let inner = node.size();
            let height = tall(inner.height);
            let x = mirrored(c.left, inner.width);
            let top = c.top + (height - c.y() - inner.height) / 2.0;
            let placed = layout::Node::with_children(
                Size::new(width, height),
                vec![node.move_to(Point::new(x, top))],
            )
            .move_to(Point::new(0.0, *y));
            *y += height + look.gap;
            placed
        };
        let mut headers = headers
            .into_iter()
            .zip(self.headers.iter().map(|(before, _)| *before))
            .peekable();
        let mut row_nodes: Vec<layout::Node> = Vec::with_capacity(count);
        let mut header_nodes: Vec<layout::Node> = Vec::with_capacity(self.headers.len());
        for (i, (label, icon)) in rows.into_iter().enumerate() {
            while let Some((node, _)) = headers.next_if(|(_, before)| *before <= i) {
                header_nodes.push(place(node, &mut y));
            }
            let text = label.size();
            let content = icon.map_or(text.height, |icon| {
                text.height.max(icon.height) + look.icon_room
            });
            let height = tall(content);
            let middle = c.top + (height - c.y()) / 2.0;
            let mut children = vec![label.move_to(Point::new(
                mirrored(text_x(icon), text.width),
                middle - text.height / 2.0,
            ))];
            if let Some(size) = icon {
                children.push(layout::Node::new(size).move_to(Point::new(
                    mirrored(icon_x, size.width),
                    middle - size.height / 2.0,
                )));
            }
            row_nodes.push(
                layout::Node::with_children(Size::new(width, height), children)
                    .move_to(Point::new(0.0, y)),
            );
            y += height + look.gap;
        }
        for (node, _) in headers {
            header_nodes.push(place(node, &mut y));
        }
        row_nodes.extend(header_nodes);
        let end = row_nodes
            .iter()
            .map(|node| {
                let bounds = node.bounds();
                bounds.y + bounds.height
            })
            .fold(0.0, f32::max);
        layout::Node::with_children(Size::new(width, end), row_nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let elements = (self.rows.iter_mut())
            .map(|row| (&mut row.label, !row.enabled))
            .chain(self.headers.iter_mut().map(|(_, header)| (header, false)));
        for (((element, off), child), node) in elements
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(content) = node.children().next() {
                let mut operate = |operation: &mut dyn Operation| {
                    element
                        .as_widget_mut()
                        .operate(child, content, renderer, operation);
                };
                if off {
                    operate_disabled(operation, operate);
                } else {
                    operate(operation);
                }
            }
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
        let redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let elements = (self.rows.iter_mut())
            .map(|row| (&mut row.label, !row.enabled))
            .chain(self.headers.iter_mut().map(|(_, header)| (header, false)));
        for (((element, off), child), node) in elements
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if off && !reaches_disabled(event) {
                continue;
            }
            if let Some(content) = node.children().next() {
                if off && redraw {
                    // A control in a row disabled since the last frame
                    // loses the focus it held.
                    unfocus_disabled(|operation| {
                        element
                            .as_widget_mut()
                            .operate(child, content, renderer, operation);
                    });
                }
                element.as_widget_mut().update(
                    child, event, content, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        // A press on a disabled row falls on no row (K274 (6)).
        let hit = self.enabled_row_at(layout, cursor);
        let Some(state) = state_mut::<RowsState>(tree) else {
            return;
        };
        if !self.enabled {
            state.pressed = None;
        } else if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if let Some(i) = hit {
                        state.pressed = Some(i);
                        let control = self.view.modifiers.get().control();
                        if Some(i) != self.selected {
                            shell.publish((self.on_select)(i));
                        } else if control && let Some(deselect) = &self.on_deselect {
                            // Ctrl+click clears the chosen row's choice and
                            // leaves it current (K271 (3)).
                            shell.publish(deselect());
                        }
                        self.view.hit.set(true);
                        self.view.pressed_row.set(Some(i));
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) if state.pressed.is_some() => {
                    state.pressed = None;
                    shell.capture_event();
                }
                _ => {}
            }
        }
        let shown = Shown {
            hovered: self.row_at(layout, cursor),
            pressed: state.pressed,
        };
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            state.shown = Some(shown);
        } else if state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// The rows, each its own part, highlight, icon and label, and the
    /// section headers, in the view the scroll area shows; a row's
    /// highlight meets the view's edge as the frame's inside.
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
        let Some(state) = state_of::<RowsState>(tree) else {
            return;
        };
        let look = &*self.look;
        let clip = *viewport;
        // The rows draw in the scroll area's content coordinates, the
        // window's moved by its translation.
        let frame = moved(self.view.frame.get(), self.view.scrolled.get());
        let hovered = self.row_at(layout, cursor);
        let mut nodes = layout.children();
        let mut children = tree.children.iter();
        for (i, row) in self.rows.iter().enumerate() {
            let (Some(node), Some(child)) = (nodes.next(), children.next()) else {
                break;
            };
            let Some(paint) = self.row_paint(state, i, hovered) else {
                continue;
            };
            let bounds = node.bounds();
            if bounds.intersection(&clip).is_none() {
                continue;
            }
            if let Some(under) = &paint.under {
                under.paint(renderer, bounds, clip, frame, look.inner_radius);
            }
            paint_row(
                renderer,
                bounds,
                clip,
                frame,
                look.inner_radius,
                &paint.look,
            );
            let color = paint.look.text().map_or(style.text_color, ink);
            let mut parts = node.children();
            let label = parts.next();
            if let Some(label) = label {
                row.label.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    &renderer::Style { text_color: color },
                    label,
                    cursor,
                    &clip,
                );
            }
            if let (Some(icon), Some(at)) = (&row.icon, parts.next()) {
                let text = (!icon.own_colors).then_some(color);
                paint
                    .icon
                    .draw_icon(renderer, &icon.handle, text, at.bounds(), clip);
            }
            if let Some(focus) = self.focus_frame(state, i, hovered) {
                let item = label.map_or(bounds, |label| {
                    item_box(
                        bounds,
                        label.bounds(),
                        look.content,
                        row.icon.is_some(),
                        look.rtl,
                    )
                });
                paint_row(renderer, item, clip, frame, look.inner_radius, focus);
            }
        }
        let header_style = renderer::Style {
            text_color: look.header.map_or(style.text_color, ink),
        };
        for ((_, header), (node, child)) in self.headers.iter().zip(nodes.zip(children)) {
            if let Some(content) = node.children().next() {
                header.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    &header_style,
                    content,
                    cursor,
                    &clip,
                );
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled && self.enabled_row_at(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
