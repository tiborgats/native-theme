//! [`SideBar`]: the platform's side bar, a panel of rows of which one is
//! chosen.

use std::sync::Arc;

use iced_core::widget;
use iced_core::{Element, Font, Length, Padding, Theme, image, svg, text};
use iced_widget::button::DEFAULT_PADDING;
use native_theme::{
    Direction, IconStated, Paint, PartStated, PartStyle, ResolvedTheme, SidebarWidth, Stroke,
    StrokeSide, TextStyle, WidgetState,
};

use super::list::{focus_states, frame_room};
use super::mark::MarkPaint;
use super::part_rings::{RowRing, view_rings};
use super::row::{Dim, RowLook, RowMoves, part_opacity, pointed, selection_bar};
use super::rows::layers::{LayerMoves, focus_place_of, frame_states, place_of, view_states};
use super::rows::rule::Rule;
use super::rows::{
    FrameLook, Keys, ListRow, POINTER, RowPaint, RowsLook, RowsView, STATES, VIEW, focus_frame,
    focus_homes,
};
use super::scroll::{DISABLED_VIEW, ScrollLook, asked, scroll_look, scroll_looks};
use super::text_line::TextLine;
use crate::{Mapped, RingHomes, text_color_of};

#[cfg(test)]
use super::rows::content;

/// The states a row is read in, in the order of [`RowsLook::rows`], each
/// with its flags and a name for the contract's rows.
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

/// The homes of `sidebar.container` in the states of
/// [`FRAME`](super::rows::FRAME).
const FRAME_HOMES: [&str; 4] = [
    "sidebar.container(NONE)",
    "sidebar.container(HOVER)",
    "sidebar.container(FOCUSED)",
    "sidebar.container(FOCUSED|HOVER)",
];

/// [`FRAME_HOMES`] of a disabled side bar, which never holds the focus.
const DISABLED_FRAME_HOMES: [&str; 4] = [
    "sidebar.container(DISABLED)",
    "sidebar.container(HOVER|DISABLED)",
    "sidebar.container(FOCUSED|DISABLED)",
    "sidebar.container(FOCUSED|HOVER|DISABLED)",
];

/// What a [`SideBar`] reads of the theme, once ([`side_bar_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SideBarLook {
    /// The view: `sidebar.container` by the pointer and the focus, the
    /// rows' room inside it, each row state of [`row_states`], a row's
    /// content inside `sidebar.item`'s margin and padding (iced's button
    /// padding on a side it leaves unstated), its icon, the rows' gap,
    /// the section headers' colour and the ring.
    pub(crate) view: RowsLook,
    /// `sidebar.item`'s margin, on each side it states one.
    pub(crate) margin: Padding,
    /// `sidebar.item`'s padding, iced's button padding on a side it
    /// leaves unstated.
    pub(crate) padding: Padding,
    /// `sidebar.width`, where stated.
    pub(crate) width: Option<SidebarWidth>,
}

/// `part`, the panel, its line on the edge towards the content alone, the
/// left one where `rtl`, where the theme states one for every side alike,
/// the general border's with no word of sides; a line stated by sides as
/// stated.
fn edged(mut part: PartStyle, rtl: bool) -> PartStyle {
    if let Stroke::Uniform {
        width,
        color,
        align,
    } = part.stroke
    {
        let line = StrokeSide {
            width,
            paint: Paint::Solid(color),
        };
        let none = StrokeSide::default;
        let (left, right) = if rtl { (line, none()) } else { (none(), line) };
        part.stroke = Stroke::sides(none(), right, none(), left, align);
    }
    part
}

/// The [`SideBarLook`] of `r`, every part drawn asked with `DISABLED` too
/// where not `enabled` ([`pointed`] by `sidebar.interaction`), the current
/// row's frame too, which a disabled row
/// of an enabled side bar draws; the room it lays its rows in is the
/// enabled side bar's.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the panel, a row, the
/// current row's frame or the panel's focus in a form iced cannot draw.
pub(crate) fn side_bar_look(r: &ResolvedTheme, enabled: bool) -> Mapped<SideBarLook> {
    let s = &r.sidebar;
    let always = asked(enabled);
    let off = WidgetState::DISABLED;
    let qt = matches!(
        s.interaction,
        Some(native_theme::SidebarInteraction::KPageView)
    );
    let rule = Rule::of_side_bar(s.interaction);
    let at = |flags: WidgetState| pointed(flags | always, qt);
    let (frame_homes, item_homes) = if enabled {
        (FRAME_HOMES, super::rows::row_homes!("sidebar.item", ""))
    } else {
        (
            DISABLED_FRAME_HOMES,
            super::rows::row_homes!("sidebar.item", "|DISABLED"),
        )
    };
    let motion = (
        "sidebar.container(NONE).transition",
        "sidebar.container(NONE).fades",
    );
    let rtl = r.context.direction == Direction::Rtl;
    let container = |flags| edged(s.container(pointed(flags, qt)), rtl);
    let frame = FrameLook::of(r, always, frame_homes, motion, container)?;
    // The rows keep the room of the line as stated, on every side it has one.
    let rest = s.container(WidgetState::NONE);
    let (inset, _) = frame_room(&rest, "sidebar.container(NONE)")?;
    let (_, inner_radius) = frame_room(&edged(rest, rtl), "sidebar.container(NONE)")?;
    let [radius, _, _, _] = frame.rest().radii();
    let dim = Dim::of(
        r,
        always,
        |state| s.item_label(state),
        |state| s.item_icon(state),
    );
    let rows = row_states()
        .into_iter()
        .zip(item_homes)
        .map(|((flags, _), home)| {
            let item_dim = part_opacity(r, always, flags, |state| s.item(state), home)?;
            let bar = |state| s.selection_indicator(pointed(state, s.interaction.is_some()));
            let bar = selection_bar(r, always, flags, bar, "sidebar.selection_indicator(..)")?;
            let flags = at(flags);
            let parts = |state| [s.container(state & off), s.item(state)];
            Ok(RowPaint {
                under: None,
                look: RowLook::of(&s.item(flags), home, Some(&s.item_label(flags)))?
                    .at_opacity(item_dim)
                    .with_bar(bar),
                dim: dim.on(r, flags, parts),
                dim_in_enabled: dim.on_enabled(r, flags, parts),
                icon: MarkPaint::of(&s.item_icon(flags)),
            })
        })
        .collect::<Mapped<Vec<_>>>()?;
    let focus_homes = if enabled {
        focus_homes!("sidebar.item_focus", "")
    } else {
        focus_homes!("sidebar.item_focus", "|DISABLED")
    };
    let focus = focus_states()
        .into_iter()
        .zip(focus_homes)
        .map(|(flags, home)| focus_frame(&s.item_focus(at(flags)), home))
        .collect::<Mapped<Vec<_>>>()?;
    // A pressed row is read without the pointer's flag.
    let read = |state: WidgetState| {
        if state.contains(WidgetState::PRESSED) {
            state.difference(WidgetState::HOVER)
        } else {
            state
        }
    };
    let painted = |state| -> Option<&RowPaint> { rows.get(place_of(state)?) };
    let moves = LayerMoves {
        under: None,
        highlight: RowMoves::of(
            r,
            ("sidebar.item(NONE).transition", "sidebar.item(NONE).fades"),
            &view_states(always, qt),
            |state| s.item(read(state)),
            |state| Some(painted(state)?.look.clone()),
        ),
        focus: RowMoves::of(
            r,
            (
                "sidebar.item_focus(NONE).transition",
                "sidebar.item_focus(NONE).fades",
            ),
            &frame_states(always, qt),
            |state| s.item_focus(read(state)),
            |state| focus.get(focus_place_of(state)?)?.clone(),
        ),
    };
    let item = s.item(WidgetState::NONE);
    let side = |bit: PartStated, v: f32| if item.stated.contains(bit) { v } else { 0.0 };
    let m = &item.margin;
    let margin = Padding {
        top: side(PartStated::MARGIN_TOP, m.top),
        right: side(PartStated::MARGIN_RIGHT, m.right),
        bottom: side(PartStated::MARGIN_BOTTOM, m.bottom),
        left: side(PartStated::MARGIN_LEFT, m.left),
    };
    let padding = crate::padding_with(&item, 0.0, DEFAULT_PADDING);
    let icon = s.item_icon(WidgetState::NONE);
    // The header's style, an item's where it states no colour.
    let header = |state: WidgetState| {
        let header = s.section_header(state);
        match text_color_of(&header) {
            Some(_) => header,
            None => s.item_label(state),
        }
    };
    // The items have a current one where the theme states the side bar's
    // keys.
    let row_ring = if qt || rule.is_some() {
        let homes = (RingHomes::SIDEBAR_ITEM, "sidebar.item");
        RowRing::of(r, |flags| s.item(flags), homes, margin)?
    } else {
        None
    };
    let (double_click, double_distance) = super::rows::pairing(r, qt);
    Ok(SideBarLook {
        view: RowsLook {
            frame,
            inset,
            inner_radius,
            rows,
            focus,
            moves,
            content: Padding {
                top: margin.top + padding.top,
                right: margin.right + padding.right,
                bottom: margin.bottom + padding.bottom,
                left: margin.left + padding.left,
            },
            min_height: item.min_size[1].map(|least| margin.top + least + margin.bottom),
            icon_x: s.icon_inset.map(|inset| margin.left + inset),
            icon_size: icon.stated.contains(IconStated::SIZE).then_some(icon.size),
            icon_gap: s.icon_text_gap.unwrap_or_default(),
            icon_room: s.icon_room.unwrap_or_default(),
            gap: s.item_gap.unwrap_or_default(),
            header: text_color_of(&header(always)),
            header_dim: Dim::of(r, always, header, |state| s.item_icon(state)).on(
                r,
                always,
                |state| [s.container(state & off)],
            ),
            ring: view_rings(
                r,
                |flags| s.container(flags),
                (RingHomes::SIDEBAR, radius),
                row_ring.as_ref(),
            )?,
            row_ring,
            rtl,
            keys: Keys::SideBar,
            qt,
            rule,
            press_focuses: true,
            selects_at_press: s.selects_at_press,
            double_click,
            double_distance,
            reveal_wait: super::rows::reveal_wait(r, qt || rule.is_some_and(Rule::waits)),
        },
        margin,
        padding,
        width: s.width,
    })
}

/// The style of a section header's text: `sidebar.section_header(NONE)` laid
/// over the body, a row's label's where the theme states no header.
fn header_text(r: &ResolvedTheme) -> TextStyle {
    let header = r.sidebar.section_header(WidgetState::NONE);
    if header.stated.is_empty() {
        r.sidebar.item_label(WidgetState::NONE)
    } else {
        r.typography.over_body(Some(&header))
    }
}

/// The platform's side bar: a panel of rows, the one at `selected` chosen
/// (none where it is past the last), with section headers between them.
///
/// The panel is `sidebar.container`, read `FOCUSED` while it holds the
/// focus and `HOVER` while the pointer is over it. A line the theme states
/// for every side alike (`Stroke::Uniform`) is drawn on the edge towards the
/// content alone, the right one, the left one from right to left, the rows
/// keeping its room on every side; one stated by sides is drawn as stated
/// (kde-breeze's on that same edge). A line on that edge alone is drawn as
/// none where a corner it ends at is round, which the painter cannot end it
/// in. Each row is `sidebar.item` in its state, selected, hovered
/// and pressed together, so the theme's rules decide, read `UNFOCUSED_VIEW`
/// while the side bar lacks the focus, as a list's rows are; its highlight
/// inset by the item's margin and drawn by the crate's row painter; its
/// label in `sidebar.item_label`'s colour. A row's content lies inside the
/// item's margin and padding (iced's button padding on a side it leaves
/// unstated); an icon at `sidebar.icon_inset` from the margin where stated
/// (else at the padding), `sidebar.item_icon`'s size where stated (else
/// the svg's own), the label `sidebar.icon_text_gap` after it; the row as
/// high as the higher of its label and icon, plus `sidebar.icon_room` for
/// a row with an icon, its padding and margin, and at least
/// `sidebar.item(NONE).min_size[1]` inside its margin where stated; rows `sidebar.item_gap`
/// apart; all mirrored from right to left. The rows start at the panel's
/// inside, its line and its padding where stated; rows past its end
/// scroll in the crate's scroll area ([`super::scroll()`]) inside the
/// panel's line and padding, as an item view's rows scroll in its frame,
/// whose bars are drawn as a view's without the focus while the side bar
/// lacks it.
///
/// The width is `width()` where set, else `sidebar.width` where the theme
/// states one, else the widest row's: one stated as a part of the window's
/// width is that part of the width the innermost [`crate::window_scale`]
/// was laid in, the window's where it wraps the window's view, else of the
/// room the side bar is laid in, which iced gives where nothing tells the
/// window's. The height fills its room, as
/// `iced_aw`'s side bar does. A side bar without a fixed width (no
/// `width()`, no fixed `sidebar.width`), in a row of shrinking height
/// (inside a scrollable) beside an item that fills the row's width, is laid
/// at no height, and draws and takes nothing: iced lays it against the
/// height the row has reached before it lays the item that sets that
/// height (iced_core 0.14.0 `layout/flex.rs`, `resolve`). Give the row a
/// height there.
///
/// A press on a row chooses it and gives the side bar the focus, as an
/// item view takes it, as a press on its scroll bar does, of the left
/// button or another, as a [`super::List`]'s; a right or
/// middle press as a list's ([`super::List`]; kde-more.md K300; on KDE's
/// page list probe Q1, K467), going on to what is round the side bar
/// after it (the middle one's going on: not measured), and outside the
/// side bar taking no focus away from it; a press under the rows takes the
/// focus and chooses nothing (K467). A press scrolls nothing; one
/// double-click interval (`timings.double_click_ms`) later, counted from
/// the first frame iced draws after it, the side bar scrolls the least
/// that shows the chosen row then whole, as a list does and KDE's page
/// list (kde-more.md K303, K348; K466), a key, a change of its scroll or
/// a double click ending that wait as a list's do (K464, K465). While
/// it holds the focus Up, Down, Home and End choose the row above, below,
/// the first and the last, and Page Up and Page Down the row a page up or
/// down, a page being the whole rows the panel shows less one, as a
/// list's, with Control as without (K469: 5 rows of 26 in a view 161
/// high), on every press, repeats too, and scroll it into view. The focus shows as the panel's focused look and as
/// `sidebar.container(FOCUSED)`'s ring round the panel where the theme
/// states one (none on KDE, whose item views draw none). Where the theme
/// states a focus for `sidebar.item` and the side bar's keys
/// (`sidebar.interaction`), that ring goes round the current item inside
/// its margin, by its own offset, for an item a key reached where the ring
/// is a key's alone. Where it states neither, the theme's `focus_ring` goes
/// round the panel.
///
/// The current row, the one the keys act on, is the chosen one. While the
/// side bar holds the focus it is asked `sidebar.item_focus` with its row's
/// flags and `FOCUSED`, `FOCUS_VISIBLE` too where a key gave the focus,
/// `DISABLED` too where the row is disabled, and the fill and line it
/// states are drawn over the row's highlight, label and icon, in the
/// item's box inset by the part's margin and rounded by its corners where
/// stated: the row, its margin included, which with an icon begins the
/// item's leading margin and padding before the label, the icon outside
/// it, as a [`super::List`] frames its current row. KDE's page list draws
/// that frame round an unselected current item alone (kde-more.md K278),
/// and kde-breeze states none on a chosen one. Ctrl+Space, and a press with
/// Control on the chosen row at its release on that row, leave it chosen
/// and unselected, the page unchanged and nothing sent, as KDE's page list
/// does (K278; at the release, as its single choice has it, probe Q11): the side
/// bar keeps that itself, and draws the row without `SELECTED`, framed in
/// #23262a under kde-breeze dark while it holds the focus (in light
/// nothing shows, K267); a second Ctrl+Space or press with Control, Space
/// (which sends the row's choice, the same page, and on a selected row
/// does nothing, kde-more.md K360), a press on the row, a key that moves
/// to another row, or another `selected` select again (a key that cannot
/// move, Up, Home or Page Up on the first row, Down or End on the last,
/// leaves it unselected and the page unchanged, K301). Enter and Return
/// change neither the selection nor the page and go on to what is round
/// the side bar, as KDE's page list lets them go on to the dialog's
/// default button after its activation (K360, K364; the side bar has no
/// message of the activation). A disabled chosen row is drawn
/// unselected too,
/// framed in #222528 in dark, the list's (K275 (5), K311: KDE's page list
/// frames its disabled current item so), whether disabled later or from
/// the start (from the start the frame not measured: KDE's page list makes
/// a disabled item named by code current and unselected, K311).
///
/// Those are the keys and presses of `sidebar.interaction` `KPageView`.
/// Under `GtkListBox` they are an `AdwSidebar`'s (gnome-rows.md GN-83.19,
/// GN-89.13, GN-89.14): a [`super::List`]'s under its `GtkListBox`, but
/// Ctrl+Space chooses the current row too, Tab and Shift+Tab leave the side
/// bar, and Down and Page Down on the last row and Up and Page Up on the
/// first give the focus to the next control and the one before, the choice
/// staying, where a [`crate::window_scale`] lies round the window, and else
/// go on; the Menu key and Shift+F10 open the context menu round the side
/// bar at the chosen row. Under `NsOutlineView` they are a list's under
/// `NsTableView`. Under `WinUiNavigationView` (windows.md E45 to E49) Up, Down, Home and End move the current row
/// alone, the page staying; Enter and Space choose it, not again while
/// held; the release of a click chooses its row and gives the focus; the
/// focus, gone and come back, is on the chosen row, and with none chosen on
/// the first row, by Shift+Tab on the last (E108). Any other key goes on.
/// `sidebar.selects_at_press` states by itself when a row is chosen, as a
/// list's does.
///
/// A section header is laid like a row without an icon: a text
/// ([`Self::section_text`]), lettered as the theme letters one, or the
/// caller's element ([`Self::section`]); in `sidebar.section_header(NONE)`'s
/// colour where the theme states one, else `sidebar.item_label(NONE)`'s; it
/// takes no pointer and no selection.
pub struct SideBar<'a, Message, Renderer> {
    rows: Vec<ListRow<'a, Message, Renderer>>,
    headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    /// A section header's text ([`Self::section_text`]), without its words.
    header: TextLine<'a>,
    selected: usize,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    width: Length,
    /// The theme's width as a part of the window's, in place of `width`.
    share: Option<SidebarWidth>,
    id: Option<widget::Id>,
    look: Arc<RowsLook>,
    /// The bars' look while the bar holds the focus and while it lacks it.
    scroll: [ScrollLook; 2],
    /// The look and the bars' look while not `enabled`.
    disabled: (Arc<RowsLook>, ScrollLook),
    enabled: bool,
}

impl<'a, Message, Renderer> SideBar<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    /// The side bar of the theme `r` showing `rows`, the one at `selected`
    /// chosen; `on_select` makes the message that chooses a row.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the panel, a row, the
    /// panel's focus or the scroll bar in a form iced cannot draw.
    pub fn new<R>(
        r: &ResolvedTheme,
        rows: impl IntoIterator<Item = R>,
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self>
    where
        R: Into<ListRow<'a, Message, Renderer>>,
    {
        let look = side_bar_look(r, true)?;
        let (width, share) = match look.width {
            Some(SidebarWidth::Fixed(width)) => (Length::Fixed(width), None),
            share => (Length::Shrink, share),
        };
        Ok(Self {
            rows: rows.into_iter().map(Into::into).collect(),
            headers: Vec::new(),
            header: TextLine::new(r, &header_text(r), ""),
            selected,
            on_select: Box::new(on_select),
            width,
            share,
            id: None,
            look: Arc::new(look.view),
            scroll: scroll_looks(r)?,
            disabled: (
                Arc::new(side_bar_look(r, false)?.view),
                scroll_look(r, DISABLED_VIEW)?,
            ),
            enabled: true,
        })
    }

    /// Whether the side bar takes the pointer and the keys. A disabled one
    /// asks each part it draws, the panel, the rows, their labels and icons,
    /// the section headers and the scroll bars, with `DISABLED` too, its
    /// chosen row with `SELECTED` (but where Ctrl+Space or a press with
    /// Control left it unselected) as ever, and what is under the pointer
    /// with `HOVER` only where the theme says it behaves as Qt's
    /// (`sidebar.interaction` `KPageView`, the handles by
    /// `scrollbar.interaction`: kde-breeze); it chooses nothing, does not scroll and is no Tab
    /// stop, nor is a control in it.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The section header `words` before the row at `before_row`, after the
    /// last row where it is past the last: in the font, the size and the
    /// weight of `sidebar.section_header(NONE)`, each it leaves unstated the
    /// body's, and lettered as a row, in `sidebar.item_label(NONE)`, where the
    /// theme states no header.
    #[must_use]
    pub fn section_text(self, before_row: usize, words: impl text::IntoFragment<'a>) -> Self
    where
        Renderer: text::Renderer<Font = Font>,
    {
        let header = self.header.with_content(words);
        self.section(before_row, header)
    }

    /// A section header `header`, an element of the caller's, before the row
    /// at `before_row`; after the last row where it is past the last. Its
    /// font is the caller's: [`Self::section_text`] letters a text as the
    /// theme does.
    #[must_use]
    pub fn section(
        mut self,
        before_row: usize,
        header: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        self.headers.push((before_row, header.into()));
        self.headers.sort_by_key(|(before, _)| *before);
        self
    }

    /// The side bar's width, in place of the theme's.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self.share = None;
        self
    }

    /// The side bar's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, Message, Renderer> From<SideBar<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + image::Renderer<Handle = image::Handle> + text::Renderer + 'a,
{
    fn from(bar: SideBar<'a, Message, Renderer>) -> Self {
        let off = Arc::clone(&bar.disabled.0);
        let (look, scroll, unfocused) = if bar.enabled {
            let [focused, unfocused] = bar.scroll;
            (bar.look, focused, Some(unfocused))
        } else {
            let (look, scroll) = bar.disabled;
            (look, scroll, None)
        };
        RowsView {
            look,
            off,
            rows: bar.rows,
            headers: bar.headers,
            selected: Some(bar.selected),
            on_select: bar.on_select,
            on_deselect: None,
            many: None,
            width: bar.width,
            share: bar.share,
            height: Length::Fill,
            id: bar.id,
            scroll,
            unfocused,
            enabled: bar.enabled,
        }
        .into()
    }
}

#[cfg(test)]
mod tests;
