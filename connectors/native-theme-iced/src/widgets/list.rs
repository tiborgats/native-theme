//! [`List`]: the platform's list view, a framed column of rows of which one
//! may be chosen.

use std::sync::Arc;

use iced_core::widget;
use iced_core::{Length, Padding, image, svg, text};
use native_theme::{Direction, PartStated, ResolvedTheme, WidgetState};

use super::mark::MarkPaint;
use super::part_rings::{RowRing, view_rings};
use super::row::{Dim, Fitted, RowLook, RowMoves, part_opacity, pointed, selection_bar};
use super::rows::layers::{LayerMoves, focus_place_of, frame_states, place_of, view_states};
use super::rows::rule::Rule;
use super::rows::{
    FOCUS, FOCUS_STATES, FrameLook, Keys, ListRow, RowPaint, RowsLook, RowsView, STATES, VIEW,
    focus_frame, focus_homes,
};
use super::scroll::{DISABLED_VIEW, ScrollLook, asked, scroll_look, scroll_looks};
use super::selection::Selection;
use crate::paint::Look;
use crate::{Mapped, RingHomes, Unmapped};

/// A row's padding on a side `list.row(NONE)` leaves unstated: iced has no
/// list, and this is what `iced_aw` gives the rows of its `SelectionList`
/// built without one (`SelectionList::new`, iced_aw 0.14.1
/// `src/widget/selection_list.rs`), which it keeps in no constant.
pub(super) const AW_ROW_PADDING: f32 = 5.0;

/// The pointer's states a list row is read in: at rest, hovered, and
/// pressed while hovered.
const POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
];

/// The homes of `list.container` in the states of
/// [`super::rows::FRAME`].
const FRAME_HOMES: [&str; 4] = [
    "list.container(NONE)",
    "list.container(HOVER)",
    "list.container(FOCUSED)",
    "list.container(FOCUSED|HOVER)",
];

/// [`FRAME_HOMES`] of a disabled list, which never holds the focus.
const DISABLED_FRAME_HOMES: [&str; 4] = [
    "list.container(DISABLED)",
    "list.container(HOVER|DISABLED)",
    "list.container(FOCUSED|DISABLED)",
    "list.container(FOCUSED|HOVER|DISABLED)",
];

/// The states a list row is read in, in the order of [`RowsLook::rows`],
/// each with its flags and a name for the contract's rows.
pub(crate) fn row_states() -> Vec<(WidgetState, String)> {
    let mut states = Vec::with_capacity(STATES);
    for (selected, chosen) in [
        (WidgetState::NONE, "unselected"),
        (WidgetState::SELECTED, "selected"),
    ] {
        for (pointer, at) in POINTER.iter().zip(["rest", "hovered", "pressed"]) {
            for (view, held) in VIEW.iter().zip(["", ", unfocused view"]) {
                states.push((selected | *pointer | *view, format!("{chosen}, {at}{held}")));
            }
        }
    }
    states
}

/// The states the current row's frame is read in, in the order of
/// [`RowsLook::focus`]: a row's own in a view that holds the focus, each
/// with the focus a pointer gave and one a key gave.
pub(crate) fn focus_states() -> Vec<WidgetState> {
    let mut states = Vec::with_capacity(FOCUS_STATES);
    for selected in [WidgetState::NONE, WidgetState::SELECTED] {
        for pointer in POINTER {
            for focus in FOCUS {
                states.push(selected | pointer | focus);
            }
        }
    }
    states
}

/// The look of a row's own part `part` at `home`, where it states a fill
/// or a line; none where it states neither.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
pub(crate) fn row_under(
    part: &native_theme::PartStyle,
    home: &'static str,
) -> Mapped<Option<Fitted>> {
    if part
        .stated
        .intersects(PartStated::FILL | PartStated::STROKE)
    {
        Fitted::of(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// The frame's line on each side plus its padding where stated, and the
/// radius of its inside, of a view whose enabled frame at rest is `part`, at
/// `home`.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part is one iced cannot draw.
pub(crate) fn frame_room(
    part: &native_theme::PartStyle,
    home: &'static str,
) -> Mapped<([f32; 4], f32)> {
    let rest = Look::of(part, home, None)?;
    let lines = rest.line_sides();
    let mut inset = lines;
    for (side, pad) in inset.iter_mut().zip(crate::padding_of(part)) {
        *side += pad.unwrap_or_default();
    }
    let [line_top, _, _, line_left] = lines;
    let [radius, _, _, _] = rest.radii();
    Ok((inset, (radius - line_top.max(line_left)).max(0.0)))
}

/// What a [`List`] reads of the theme, once, every part drawn asked with
/// `DISABLED` too where not `enabled` ([`pointed`] by `list.interaction`),
/// the current row's frame too, which a
/// disabled row of an enabled list draws; the room it lays its rows in is
/// the enabled list's.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the frame, a row or the
/// frame's focus in a form iced cannot draw.
pub(crate) fn list_look(r: &ResolvedTheme, enabled: bool) -> Mapped<RowsLook> {
    let l = &r.list;
    let always = asked(enabled);
    let off = WidgetState::DISABLED;
    let qt = matches!(
        l.interaction,
        Some(native_theme::ListInteraction::QtItemView)
    );
    let rule = Rule::of_list(l.interaction);
    let at = |flags: WidgetState| pointed(flags | always, qt);
    let (frame_homes, row_homes, highlight_homes) = if enabled {
        (
            FRAME_HOMES,
            super::rows::row_homes!("list.row", ""),
            super::rows::row_homes!("list.highlight", ""),
        )
    } else {
        (
            DISABLED_FRAME_HOMES,
            super::rows::row_homes!("list.row", "|DISABLED"),
            super::rows::row_homes!("list.highlight", "|DISABLED"),
        )
    };
    let motion = (
        "list.container(NONE).transition",
        "list.container(NONE).fades",
    );
    let container = |flags| l.container(pointed(flags, qt));
    let frame = FrameLook::of(r, always, frame_homes, motion, container)?;
    let (inset, inner_radius) =
        frame_room(&l.container(WidgetState::NONE), "list.container(NONE)")?;
    let [radius, _, _, _] = frame.rest().radii();
    let dim = Dim::of(
        r,
        always,
        |state| l.item_label(state),
        |state| l.item_icon(state),
    );
    let rows = row_states()
        .into_iter()
        .zip(row_homes)
        .zip(highlight_homes)
        .map(|(((flags, _), row_home), highlight_home)| {
            let under_dim = part_opacity(r, always, flags, |state| l.row(state), row_home)?;
            let highlight = |state| l.highlight(state);
            let highlight_dim = part_opacity(r, always, flags, highlight, highlight_home)?;
            let bar = |state| l.selection_indicator(pointed(state, l.interaction.is_some()));
            let bar = selection_bar(r, always, flags, bar, "list.selection_indicator(..)")?;
            let flags = at(flags);
            let parts = |state| [l.container(state & off), l.row(state), highlight(state)];
            Ok(RowPaint {
                under: row_under(&l.row(flags), row_home)?.map(|under| under.at_opacity(under_dim)),
                look: RowLook::of(
                    &l.highlight(flags),
                    highlight_home,
                    Some(&l.item_label(flags)),
                )?
                .at_opacity(highlight_dim)
                .with_bar(bar),
                dim: dim.on(r, flags, parts),
                dim_in_enabled: dim.on_enabled(r, flags, parts),
                icon: MarkPaint::of(&l.item_icon(flags)),
            })
        })
        .collect::<Mapped<Vec<_>>>()?;
    let focus_homes = if enabled {
        focus_homes!("list.item_focus", "")
    } else {
        focus_homes!("list.item_focus", "|DISABLED")
    };
    let focus = focus_states()
        .into_iter()
        .zip(focus_homes)
        .map(|(flags, home)| focus_frame(&l.item_focus(at(flags)), home))
        .collect::<Mapped<Vec<_>>>()?;
    let states = view_states(always, qt);
    let painted = |state| -> Option<&RowPaint> { rows.get(place_of(state)?) };
    let moves = LayerMoves {
        under: RowMoves::of(
            r,
            ("list.row(NONE).transition", "list.row(NONE).fades"),
            &states,
            |state| l.row(state),
            |state| painted(state)?.under.as_ref().map(Fitted::as_row),
        ),
        highlight: RowMoves::of(
            r,
            (
                "list.highlight(NONE).transition",
                "list.highlight(NONE).fades",
            ),
            &states,
            |state| l.highlight(state),
            |state| Some(painted(state)?.look.clone()),
        ),
        focus: RowMoves::of(
            r,
            (
                "list.item_focus(NONE).transition",
                "list.item_focus(NONE).fades",
            ),
            &frame_states(always, qt),
            |state| l.item_focus(state),
            |state| focus.get(focus_place_of(state)?)?.clone(),
        ),
    };
    let row = l.row(WidgetState::NONE);
    // The rows have a current one where the theme states the view's keys.
    let row_ring = if qt || rule.is_some() {
        let homes = (RingHomes::LIST_ROW, "list.row");
        RowRing::of(r, |flags| l.row(flags), homes, Padding::ZERO)?
    } else {
        None
    };
    let (double_click, double_distance) = super::rows::pairing(r, qt);
    Ok(RowsLook {
        frame,
        inset,
        inner_radius,
        rows,
        focus,
        moves,
        content: crate::padding_with(&row, 0.0, Padding::new(AW_ROW_PADDING)),
        min_height: row.min_size[1],
        icon_x: l.icon_inset,
        icon_size: l.icon_size,
        icon_gap: l.icon_text_gap.unwrap_or_default(),
        icon_room: l.icon_room.unwrap_or_default(),
        gap: 0.0,
        header: None,
        header_dim: Dim::default(),
        ring: view_rings(
            r,
            |flags| l.container(flags),
            (RingHomes::LIST, radius),
            row_ring.as_ref(),
        )?,
        row_ring,
        rtl: r.context.direction == Direction::Rtl,
        keys: Keys::List,
        qt,
        rule,
        press_focuses: l.takes_focus_at_press != Some(false),
        selects_at_press: l.selects_at_press,
        double_click,
        double_distance,
        reveal_wait: super::rows::reveal_wait(r, qt || rule.is_some_and(Rule::waits)),
    })
}

/// The platform's list view: a frame round a column of rows, the one at
/// `selected` chosen (none where it is `None` or past the last).
///
/// The frame is `list.container`, read `FOCUSED` while the list holds the
/// focus in an active window and `HOVER` while the pointer is over it (a
/// KDE list's line turns the accent colour with the focus, its hover colour
/// under the pointer); its ring is `list.container(FOCUSED)`'s where the
/// theme states one (none on KDE, whose item views draw none). Where the
/// theme states a focus for `list.row` and the list's keys
/// (`list.interaction`), that ring goes round the current row, by its own
/// offset, for a row a key reached where the ring is a key's alone. Where
/// it states neither, the theme's `focus_ring` goes round the frame. The
/// rows lie inside the frame's line and
/// `list.container`'s padding, in the crate's scroll area
/// ([`super::scroll()`]), whose bars are drawn as a view's without the focus
/// while the list lacks it.
///
/// Each row is drawn by the crate's row painter: `list.row` in its state
/// where it states a fill or a line, then `list.highlight` inset by its
/// margin, rounded by its corners where stated and cut by the view; the
/// row's state selected, hovered, pressed while hovered and, while the list
/// lacks the focus or the window is in the background, `UNFOCUSED_VIEW`,
/// together, so the theme's rules decide. A row's label is drawn in
/// `list.item_label`'s colour for its state; a text with its own colour
/// keeps it, and the font and size are the caller's. Its content lies
/// inside `list.row(NONE)`'s padding (`iced_aw`'s 5 on a side it leaves unstated),
/// centred down the row, which is at least `list.row(NONE).min_size[1]`
/// high where stated. A row's icon ([`ListRow::icon`]) stands
/// `list.icon_inset` from the row's side where stated (else at the
/// padding), `list.icon_size` large, its label `list.icon_text_gap` after
/// it, and the row's content is the higher of the label and the icon plus
/// `list.icon_room` where stated, drawn in `list.item_icon`'s colour where
/// stated (else the label's), at its opacity; all mirrored from right to
/// left.
///
/// The current row, the one the keys act on, is the chosen one, else the
/// one last current: it stays current, unselected, where the application
/// clears the choice and while the focus is away, as a KDE list keeps it
/// (K271). Where none is current and the list gains the focus (Tab,
/// Shift+Tab, the application, the window's activation), the first row not
/// disabled is made current, unselected (K267, K271, K275 (2)); a press on
/// no row, under the rows, on the scroll bar or on a disabled row, gives
/// the focus with none current (K271, K273 (2), K274 (6)), and with a row
/// current keeps it, chosen or not (K276 (3) to (5)). Where the rows change, the current
/// row is found again by its key where the rows have keys
/// ([`ListRow::key`], K275 (7), K277; through a sort or a move too, K289),
/// and keeps its number where they have none, none being current where that lies past the last row. While the
/// list holds
/// the focus its current row is asked `list.item_focus` with its
/// highlight's flags and `FOCUSED`, `FOCUS_VISIBLE` too where a key gave
/// the focus, and the fill and line it states are drawn over the row's
/// highlight, label and icon, in the item's box inset by the part's margin
/// and rounded by its corners where stated: the row, which with an icon
/// begins the row's leading padding before the label, the icon outside it.
///
/// A press on a row chooses it and gives the list the focus, at the press,
/// before its release (kde-more.md K300), as a press on the scroll bar
/// gives it, of the right or the middle button as of the
/// left, on a row and on no row (kde-more.md K293, K300), which then goes
/// on to what is round the list, as KDE's view sends its context menu event
/// after the right one (the middle one's going on: not measured; a press
/// of another button outside the list takes no focus away from it: not
/// measured). The press scrolls nothing; one double-click
/// interval later (`timings.double_click_ms`), counted from the first frame
/// iced draws after it, the list scrolls the least that shows the row
/// current then whole, as KDE's views do (kde-more.md K303, K348), so a
/// change of the rows made before that moment is followed to the current
/// row's new place, also one wholly out of view; a press while the wait
/// runs starts it anew, but a second press of the same button on the same
/// row, a double click, ends it with nothing shown (probe Q1, K465), and
/// any key the focused list receives, also one
/// that changes nothing, or any change of its scroll ends it with nothing
/// shown (kde-more.md K362, K363); the focus leaving the list (Tab, which
/// the list leaves to what is round it, the application's, the window's)
/// and a press on the bar's handle that moves nothing do not, and where
/// the theme states no interval a press scrolls nothing and a wait ends
/// (what is not measured: the README's *Limits*).
/// With Control, on the
/// chosen row, it sends
/// [`List::on_deselect`]'s message at its release on that row, the row
/// staying current (K271; at the release, as KDE's list of one chosen row
/// has it, K447). While
/// the list holds the focus, Up, Down, Home,
/// End, Page Up and Page Down choose the row above, below, the first, the
/// last, or the row a page up or down from the current row, a page being
/// the whole rows the view holds less one (K275 (3): from row 8 at 6.5
/// rows in view Page Up to row 3), on every press, repeats too, and scroll
/// it into view; a key that would stay
/// on the current row chooses nothing (Up on the first row Tab made
/// current); with no row current each of them chooses the first, and so do
/// Left and Right, with Control and without, which a list with a row
/// current passes on, changing nothing (K293, K349; probe Q35, K790). Space
/// chooses the current row; with none current it is left to what is round
/// the list (K271). Control with Space chooses the current row, and on the
/// chosen row sends [`List::on_deselect`]'s message, the row staying
/// current (K271, K273). Control with Up, Down, Home, End, Page Up or Page
/// Down chooses as without (K277: Ctrl+Down and Ctrl+Up; the others not
/// measured in a list). Tab is not the list's: the focus
/// moves on. A row [`ListRow::enabled`] makes disabled keeps the view's
/// ground, its parts asked with `DISABLED`, never chosen; a press on it
/// chooses nothing; Up and Down pass over it, and Home, End, Page Up and
/// Page Down stop at the nearest row not disabled short of their target
/// (K274 (7), K275 (2); KDE's list does nothing there, a defect not
/// copied).
///
/// Those are the keys and presses of `list.interaction` `QtItemView`. Under
/// `GtkListBox` (gnome-rows.md GN-29, GN-83.22, GN-89.1 to GN-89.9) the
/// release of a click chooses its row, shows it whole and gives the focus,
/// the press not, and none once the pointer has left the row pressed; Up,
/// Down, Home, End and the page keys choose, with Shift too, and with
/// Control, or both, move the current row alone; Space and Enter choose it, Enter's
/// activation having no message, and Ctrl+Space turns its choice over; Tab
/// and Shift+Tab choose the next row and the one before, and from the last
/// and the first go on, as Ctrl+Tab does; into the list Tab goes to the
/// chosen row, with none chosen to the first, which is then chosen, and
/// Shift+Tab to the last. GTK gives a disabled row the choice, and forgets a
/// press held longer than the double-click time: neither is copied. Under
/// `NsTableView` (macos-rows.md F2I-3.1 to F2I-3.4, MAC-48.1) Up and Down
/// choose, End shows the last row and keeps the choice, letters choose the
/// first row whose text begins with them, and a part-shown row pressed is
/// shown whole after `UiTimings::row_reveal_wait_ms` where the theme gives
/// it. Under `WinUiListView` (windows.md E36 to E44) Up, Down, Home and End
/// choose, at an end scroll what is left of the view and go on; the page
/// keys go to the last or the first row wholly shown, from there on by a
/// page; with Control each moves the current row alone; Space and Enter
/// choose it, and Ctrl+Space turns its choice over; the release of a click
/// chooses its row, or with Control clears the choice of the chosen one,
/// shows it whole and gives the focus, the press not; the right button
/// gives a row the focus alone; the focus, gone and come back, is on the
/// chosen row, with none chosen on the one it left (E107); Shift with a key
/// does nothing of its own (E109); Shift+F10 at its press and the Menu key
/// at its release open the context menu round the list at the current row.
/// Any other key goes on. Where `list.takes_focus_at_press` is `false` a
/// press chooses and gives no focus. `list.selects_at_press` states by
/// itself when a row is chosen: `true` at the press, `false` (macOS 27,
/// macos-rows.md MAC-57.22) at the release on the same row, the row held
/// drawn as at rest and the one chosen before as it was.
///
/// The list fills the width it is given; its height is `height()`, the
/// rows' by default.
pub struct List<'a, Message, Renderer> {
    rows: Vec<ListRow<'a, Message, Renderer>>,
    selected: Option<usize>,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    on_deselect: Option<Box<dyn Fn() -> Message + 'a>>,
    many: Option<Selection<'a, Message>>,
    height: Length,
    id: Option<widget::Id>,
    look: Arc<RowsLook>,
    scroll: [ScrollLook; 2],
    disabled: (Arc<RowsLook>, ScrollLook),
    enabled: bool,
}

impl<'a, Message, Renderer> List<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    /// The list of the theme `r` showing `rows`, the one at `selected`
    /// chosen; `on_select` makes the message that chooses a row.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the frame, a row, the
    /// frame's focus or the scroll bar in a form iced cannot draw, and at
    /// `list.icon_size` or `list.icon_text_gap` where a row has an icon and
    /// the theme leaves that unstated.
    pub fn new<R>(
        r: &ResolvedTheme,
        rows: impl IntoIterator<Item = R>,
        selected: Option<usize>,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self>
    where
        R: Into<ListRow<'a, Message, Renderer>>,
    {
        let rows: Vec<ListRow<'a, Message, Renderer>> = rows.into_iter().map(Into::into).collect();
        if rows.iter().any(|row| row.icon.is_some()) {
            if r.list.icon_size.is_none() {
                return Err(Unmapped("list.icon_size"));
            }
            if r.list.icon_text_gap.is_none() {
                return Err(Unmapped("list.icon_text_gap"));
            }
        }
        Ok(Self {
            rows,
            selected,
            on_select: Box::new(on_select),
            on_deselect: None,
            many: None,
            height: Length::Shrink,
            id: None,
            look: Arc::new(list_look(r, true)?),
            scroll: scroll_looks(r)?,
            disabled: (
                Arc::new(list_look(r, false)?),
                scroll_look(r, DISABLED_VIEW)?,
            ),
            enabled: true,
        })
    }

    /// Whether the list takes the pointer and the keys. A disabled one asks
    /// each part it draws, the frame, the rows, their highlights, labels and
    /// icons and the scroll bars, with `DISABLED` too, its chosen row with
    /// `SELECTED` as ever, and what is under the pointer with `HOVER` only
    /// where the theme says it behaves as Qt's (`list.interaction`
    /// `QtItemView`, the handles by `scrollbar.interaction`: kde-breeze); it
    /// chooses nothing, does not scroll and is no Tab stop, nor is a control
    /// in it, also where its current row is removed ([`ListRow::key`]; not
    /// measured).
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The list's height: the rows' by default.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The list's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The message that clears the choice, which Ctrl+Space on the chosen
    /// row and Ctrl+click on it send, the row staying current (K271,
    /// K273). Without it they leave the choice as it is.
    #[must_use]
    pub fn on_deselect(mut self, message: Message) -> Self
    where
        Message: Clone,
    {
        self.on_deselect = Some(Box::new(move || message.clone()));
        self
    }

    /// Several rows selected, those at `rows`, in place of the one chosen
    /// row of [`List::new`]; `on_change` makes the message that hands over
    /// the rows selected after a press or a key, in order. The list keeps
    /// the anchor a range runs from and the rows a Control press left
    /// selected, as a KDE list under `ExtendedSelection` does (kde-more.md
    /// K281, K1173; probes Q63 and Q77), each found again by its
    /// row's key where the rows change ([`ListRow::key`]: through a sort, an
    /// insert or a removal; one whose row is gone dropped, not measured),
    /// and of those rows only the ones the application still holds
    /// selected: a plain press or a plain moving key selects the row it
    /// reaches alone, the anchor there; Shift with either selects the range
    /// from the anchor to it, beside the rows a Control press or Control
    /// with Space left selected (Shift+Home and Shift+End to the first and
    /// the last row, Shift with Up, Down and the page keys, K1268), where
    /// no anchor was set yet from the current row, and with none current
    /// from the row at the view's top (K1266: after a Tab in, Shift+Down
    /// selects rows 0 and 1); a Control press turns its row's selection
    /// over, the anchor there; Control with a moving key, Shift too, moves
    /// the current row alone, the selection kept, the anchor at the row it
    /// reaches, the rows selected before the last Control press kept beside
    /// a later range (K1275: Ctrl+Shift+Home and Ctrl+Shift+End act as
    /// Ctrl+Home and Ctrl+End; K1268: Control with Up, Down and the page
    /// keys; Control and Shift together with those not measured); Control
    /// with Space turns the current row's selection alone over, the anchor
    /// there; Space selects the current row besides, and on a selected row
    /// changes nothing (K281, K1260, K1273), the anchor and the rows a
    /// Control press left kept (not measured); Ctrl+A selects
    /// every row, the anchor kept, with none current making none current
    /// (K1269). A plain left or middle press on a selected row keeps the
    /// selection, the row made current and the anchor, and its release on
    /// that row selects it alone (K446, K474, K1261). A plain right press on
    /// a selected row keeps the selection, the row made current and the
    /// anchor (K1224, K1267), on another selects it alone; with
    /// Shift or Control held it moves the current row alone, the selection
    /// as it was (K1263); the middle button presses as the left (K1261),
    /// with Shift or Control too (not measured). A
    /// disabled row is never selected, by a range or Ctrl+A either (K281),
    /// and a row index past the last row is left out. Several selected rows
    /// are each drawn as one selected row alone (K1172). Where the current
    /// row is removed, the row above it is made current, unselected, and
    /// `on_change` hands over the rows then selected, the removed row
    /// dropped and the others found again by their keys, where they differ
    /// from `rows` (K1262). Not measured: Shift+Space and Ctrl+Shift+Space,
    /// which do nothing; the anchor after the application changes the
    /// selection, kept. Under `NsTableView` a press with Shift selects the
    /// range from the row pressed before and one with Command (Control off
    /// macOS) adds its row (macos-rows.md F2I-3.4), and a key selects its
    /// row alone; under `GtkListBox` the list is a `GtkListView` that selects
    /// several (gnome-rows.md GN-89.2 to GN-89.9): a press gives its row the
    /// focus and its release, wherever it is, selects it alone, with Control
    /// turns it over, with Shift selects the range from the anchor alone and
    /// with both beside the rest; a moving key selects its row alone, with
    /// Shift the range, with Control moves the current row alone; Space and
    /// Ctrl+Space turn the current row over, with Shift they select it
    /// beside the others, Ctrl+A selects every row and
    /// Ctrl+Shift+A none, Tab and Shift+Tab move the current row alone, and
    /// Enter goes on. Where Ctrl+Down left the current row unselected, GTK's
    /// plain moving key selects that row and does not move, and with Shift
    /// ranges to it (GN-89.2, GN-89.3): not copied, here it goes on to the
    /// next. Under `WinUiListView`, as in WinUI's mode Extended
    /// (windows.md E43), a click, a moving key and Space select their row
    /// alone, Shift with a click, a moving key, Space or Enter the range from
    /// the anchor alone, or with Control beside the rest, Control with a click or Space
    /// turns a row over and Ctrl+A selects every row, or none where every
    /// one is selected; where no `list.interaction` is stated the keys are not
    /// the list's and every press selects its row alone.
    #[must_use]
    pub fn selection(
        mut self,
        rows: impl IntoIterator<Item = usize>,
        on_change: impl Fn(Vec<usize>) -> Message + 'a,
    ) -> Self {
        self.many = Some(Selection::new(rows, on_change));
        self
    }
}

impl<'a, Message, Renderer> From<List<'a, Message, Renderer>>
    for iced_core::Element<'a, Message, iced_core::Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    fn from(list: List<'a, Message, Renderer>) -> Self {
        let off = Arc::clone(&list.disabled.0);
        let (look, scroll, unfocused) = if list.enabled {
            let [focused, unfocused] = list.scroll;
            (list.look, focused, Some(unfocused))
        } else {
            let (look, scroll) = list.disabled;
            (look, scroll, None)
        };
        RowsView {
            look,
            off,
            rows: list.rows,
            headers: Vec::new(),
            selected: list.selected,
            on_select: list.on_select,
            on_deselect: list.on_deselect,
            many: list.many,
            width: Length::Fill,
            share: None,
            height: list.height,
            id: list.id,
            scroll,
            unfocused,
            enabled: list.enabled,
        }
        .into()
    }
}

#[cfg(test)]
pub(crate) mod tests;
