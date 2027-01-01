//! [`scroll`]: an area that scrolls its content as iced's `Scrollable` does
//! and draws its own scroll bars in the theme's look: the groove with its
//! line, the handle at least `scrollbar.min_thumb_length` long in
//! `scrollbar.thumb`'s state, beside the content or floating over it.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::time::Instant;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, Scrollable as Scrolled};
use iced_core::widget::operation::{Focusable, TextInput};
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, keyboard, mouse, overlay, text, touch, window,
};
use iced_widget::scrollable::{self, Scrollable, Scrollbar, Viewport};
use native_theme::{
    Direction, Orientation, Paint, PartStated, PartStyle, ResolvedTheme, Stroke, StrokeSide,
    StyleQuery, WidgetState, scrollbar_thumb_line_states,
};

use super::row::{
    at_a_frames_corner, fill_inside, over_the_parts, paint_inside, part_opacity, pointed,
};
use super::text_field::{state_mut, state_of};
use crate::fade::{Fade, FadedPart, Fades, MIXED, Motion, PartFade, PartMoves, looks};
use crate::mapping::{ICED_SCROLLBAR_WIDTH, ICED_SCROLLER_WIDTH};
use crate::opacity::with_opacity;
use crate::paint::{Look, paint_part, rounded_or};
use crate::scale::with_scrolled;
use crate::{Mapped, Unmapped};

mod reveal;
use reveal::{After, Reveal, Shown};

/// Which ways a [`ScrollArea`] scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    /// Up and down.
    Vertical,
    /// Left and right.
    Horizontal,
    /// Both ways.
    Both,
}

impl Scroll {
    fn vertical(self) -> bool {
        matches!(self, Self::Vertical | Self::Both)
    }

    fn horizontal(self) -> bool {
        matches!(self, Self::Horizontal | Self::Both)
    }
}

/// The pointer's part of a handle's query, by index: off the bar, on the
/// groove, on the handle, holding the handle, which keeps both hovers until
/// the release, wherever the pointer is, as Breeze's does (design run 9,
/// ruling 7).
const POINTER: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER_WITHIN,
    WidgetState::HOVER_WITHIN.union(WidgetState::HOVER),
    WidgetState::HOVER_WITHIN
        .union(WidgetState::HOVER)
        .union(WidgetState::PRESSED),
];

/// The pointer's part of a groove's query, by [`POINTER`]'s index: a pointer
/// on the handle is on the groove too.
const ON_GROOVE: [WidgetState; 4] = {
    let [off, _, on, held] = POINTER;
    [off, on, on, held]
};

/// The groove's state with the pointer's index into [`POINTER`].
fn groove_state(pointer: usize) -> WidgetState {
    ON_GROOVE.get(pointer).copied().unwrap_or_default()
}

/// The index into [`POINTER`] of a groove's or a handle's `state`.
fn place(state: WidgetState) -> usize {
    POINTER
        .iter()
        .rposition(|flags| state.contains(*flags))
        .unwrap_or_default()
}

/// The homes of the groove's looks, by [`POINTER`]'s index.
const TRACK_HOMES: [&str; 4] = [
    "scrollbar.track(NONE)",
    "scrollbar.track(HOVER|HOVER_WITHIN)",
    "scrollbar.track(HOVER|HOVER_WITHIN)",
    "scrollbar.track(HOVER|PRESSED|HOVER_WITHIN)",
];

/// [`TRACK_HOMES`] in a disabled view.
const DISABLED_TRACK_HOMES: [&str; 4] = [
    "scrollbar.track(DISABLED)",
    "scrollbar.track(HOVER|DISABLED|HOVER_WITHIN)",
    "scrollbar.track(HOVER|DISABLED|HOVER_WITHIN)",
    "scrollbar.track(HOVER|PRESSED|DISABLED|HOVER_WITHIN)",
];

/// The flags a handle's fades draw it from.
const THUMB_FLAGS: [WidgetState; 4] = [
    WidgetState::HOVER_WITHIN,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::UNFOCUSED_VIEW,
];

/// The homes of the handle's looks, by [`POINTER`]'s index, in a view that
/// holds the focus.
const FOCUSED_HOMES: [&str; 4] = [
    "scrollbar.thumb(NONE)",
    "scrollbar.thumb(HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|PRESSED|HOVER_WITHIN)",
];

/// [`FOCUSED_HOMES`] in a view without the focus.
const UNFOCUSED_HOMES: [&str; 4] = [
    "scrollbar.thumb(UNFOCUSED_VIEW)",
    "scrollbar.thumb(UNFOCUSED_VIEW|HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|UNFOCUSED_VIEW|HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|PRESSED|UNFOCUSED_VIEW|HOVER_WITHIN)",
];

/// [`FOCUSED_HOMES`] in a disabled view, whose bar nothing holds.
const DISABLED_HOMES: [&str; 4] = [
    "scrollbar.thumb(DISABLED)",
    "scrollbar.thumb(DISABLED|HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|DISABLED|HOVER_WITHIN)",
    "scrollbar.thumb(HOVER|PRESSED|DISABLED|HOVER_WITHIN)",
];

/// A disabled view, which never holds the focus.
pub(crate) const DISABLED_VIEW: WidgetState =
    WidgetState::DISABLED.union(WidgetState::UNFOCUSED_VIEW);

/// What every part of a view or a bar is asked with beside its own flags:
/// `DISABLED` where it is not `enabled`.
pub(crate) fn asked(enabled: bool) -> WidgetState {
    if enabled {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    }
}

/// Whether `event` reaches a disabled view: what tells it of the window, of
/// the pointer's place and of the modifiers held. No press, key or turn of
/// the wheel does; each goes on to what lies round the view.
pub(crate) fn reaches_disabled(event: &Event) -> bool {
    matches!(
        event,
        Event::Window(_)
            | Event::Mouse(
                mouse::Event::CursorEntered
                    | mouse::Event::CursorLeft
                    | mouse::Event::CursorMoved { .. }
            )
            | Event::Keyboard(keyboard::Event::ModifiersChanged(_))
    )
}

/// `operate` on what lies in a disabled view with `operation`: all of it but
/// the focus, which no control in the view takes and one that held it loses.
pub(crate) fn operate_disabled(
    operation: &mut dyn Operation,
    operate: impl FnOnce(&mut dyn Operation),
) {
    operate(&mut Unfocused(operation));
}

/// Takes the focus from what `operate` reaches in a disabled view, which
/// held it when the view was disabled.
pub(crate) fn unfocus_disabled(operate: impl FnOnce(&mut dyn Operation)) {
    /// Asks nothing of what it meets.
    struct Nothing;

    impl Operation for Nothing {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
    }

    operate_disabled(&mut Nothing, operate);
}

/// The operation it holds in a disabled view ([`operate_disabled`]).
struct Unfocused<'a>(&'a mut dyn Operation);

impl Operation for Unfocused<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        self.0
            .traverse(&mut |operation| operate(&mut Unfocused(operation)));
    }

    fn container(&mut self, id: Option<&widget::Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&widget::Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrolled,
    ) {
        self.0
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        if state.is_focused() {
            state.unfocus();
        }
    }

    fn text_input(
        &mut self,
        id: Option<&widget::Id>,
        bounds: Rectangle,
        state: &mut dyn TextInput,
    ) {
        self.0.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&widget::Id>, bounds: Rectangle, state: &mut dyn Any) {
        self.0.custom(id, bounds, state);
    }
}

/// A thickness across the bar, and the motion by which the part goes to it
/// from another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Width {
    pub(crate) across: f32,
    motion: Option<Motion>,
}

/// [`BarLook::thicknesses`].
type Thicknesses = ([Width; 4], [Width; 4], [Option<Width>; 4]);

/// What one scroll bar draws, read once from the theme ([`scroll_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BarLook {
    /// The groove by [`POINTER`]'s index.
    pub(crate) tracks: [Look; 4],
    /// The handle by [`POINTER`]'s index.
    pub(crate) thumbs: [Look; 4],
    /// The handle's fades, where the theme states them.
    fades: Option<FadedPart>,
    /// How the groove goes from one state's look to the next's, and how the
    /// handle does where it states no fades.
    moves: [Option<PartMoves>; 2],
    /// The groove's thickness by [`POINTER`]'s index.
    pub(crate) grooves: [Width; 4],
    /// The thickness the groove's fill and line are painted in, in the
    /// middle of it, where the theme states one narrower than a groove of
    /// [`Self::grooves`] (`scrollbar.track_painted_width`).
    pub(crate) painted: Option<f32>,
    /// How far inside the bar's start and end the painted groove begins and
    /// ends, the handle running within it ([`end_margins`]).
    pub(crate) ends: [f32; 2],
    /// The room inside the painted groove's start and end the handle does
    /// not enter ([`end_padding`]).
    pub(crate) room: [f32; 2],
    /// How much of the handle's length is not drawn at its start and at its
    /// end by [`POINTER`]'s index ([`end_margins`]).
    pub(crate) undrawn: [[f32; 2]; 4],
    /// The handle's thickness by [`POINTER`]'s index.
    pub(crate) handles: [Width; 4],
    /// How far the handle stands from the groove's side at the area's edge
    /// ([`handle_margin`]) by [`POINTER`]'s index, gone to by the handle's
    /// motion; `None` where the theme states no such margin, the handle then
    /// in the middle ([`Self::middle`]).
    pub(crate) margins: [Option<Width>; 4],
    /// How much further the middle of what the groove's line leaves of it is
    /// from the area's edge than the groove's own middle.
    lean: f32,
}

impl BarLook {
    /// The groove's thickness, the handle's and its distance from the area's
    /// edge with the pointer off the bar.
    pub(crate) fn at_rest(&self) -> [f32; 3] {
        let ([groove, ..], [handle, ..], [margin, ..]) =
            (&self.grooves, &self.handles, &self.margins);
        let middle = self.middle(groove.across, handle.across);
        let margin = margin.map_or(middle, |margin| margin.across);
        [groove.across, handle.across, margin]
    }

    /// [`Self::at_rest`]'s three with the pointer's index into [`POINTER`],
    /// the third, where the theme states none, at once.
    fn widths(&self, pointer: usize) -> Option<[Width; 3]> {
        let (groove, handle) = (*self.grooves.get(pointer)?, *self.handles.get(pointer)?);
        let margin = self.margins.get(pointer)?.unwrap_or(Width {
            across: self.middle(groove.across, handle.across),
            motion: None,
        });
        Some([groove, handle, margin])
    }

    /// The frame at `now` of the groove and of the handle with the pointer's
    /// index into [`POINTER`], the handle's state `thumb`, on their `ways`:
    /// whether either still changes after it.
    fn frame(
        &self,
        ways: &mut [PartFade; 2],
        pointer: usize,
        thumb: WidgetState,
        now: Instant,
    ) -> bool {
        let [track_way, thumb_way] = ways;
        let [track_moves, thumb_moves] = &self.moves;
        let groove = track_way.frame(track_moves.as_ref(), groove_state(pointer), now);
        thumb_way.frame(thumb_moves.as_ref(), thumb, now) || groove
    }

    /// The groove with the pointer's index into [`POINTER`], on its `way`
    /// there.
    fn track(&self, pointer: usize, way: &PartFade) -> Option<Look> {
        let own = self.tracks.get(pointer)?;
        let [moves, _] = &self.moves;
        let way = way.look(moves.as_ref(), groove_state(pointer), |state| {
            self.tracks.get(place(state)).unwrap_or(own).clone()
        });
        Some(way.unwrap_or_else(|| own.clone()))
    }

    /// How far from the area's edge a handle `handle` thick stands in the
    /// middle of what the groove's line leaves of a groove `groove` thick.
    fn middle(&self, groove: f32, handle: f32) -> f32 {
        (groove - handle) / 2.0 + self.lean
    }

    /// What its glides go between: the groove's thickness, the handle's and
    /// the handle's margin in every state.
    fn thicknesses(&self) -> Thicknesses {
        (self.grooves, self.handles, self.margins)
    }

    /// Where the groove of a bar, `vertical` or not, is painted of `long`,
    /// it between its ends ([`Bar::painted`]).
    fn strip(&self, long: Rectangle, vertical: bool) -> Rectangle {
        match self.painted {
            Some(width) if vertical && width < long.width => Rectangle {
                x: long.x + (long.width - width) / 2.0,
                width,
                ..long
            },
            Some(height) if !vertical && height < long.height => Rectangle {
                y: long.y + (long.height - height) / 2.0,
                height,
                ..long
            },
            _ => long,
        }
    }
}

/// `part` of a bar, `vertical` or not, less `start` and `end` at its two
/// ends along the bar.
fn shortened(part: Rectangle, [start, end]: [f32; 2], vertical: bool) -> Rectangle {
    if vertical {
        Rectangle {
            y: part.y + start,
            height: (part.height - start - end).max(0.0),
            ..part
        }
    } else {
        Rectangle {
            x: part.x + start,
            width: (part.width - start - end).max(0.0),
            ..part
        }
    }
}

/// What a [`ScrollArea`] draws and how it lays out, read once from the
/// theme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ScrollLook {
    /// The vertical bar's look and the horizontal one's.
    pub(crate) bars: Box<[BarLook; 2]>,
    /// The handle's least length along the bar.
    pub(crate) min_thumb_length: f32,
    /// Whether the bars float over the content.
    pub(crate) overlay: bool,
    /// What shows floating bars, where the theme states that; else the
    /// pointer over the area.
    reveal: Option<Reveal>,
    /// Whether the vertical bar stands at the left, from right to left.
    pub(crate) rtl: bool,
    /// `layout.scroll_chaining`.
    pub(crate) chaining: Option<bool>,
    /// The view it is for: `NONE` or `UNFOCUSED_VIEW`.
    view: WidgetState,
    /// Whether the view is disabled: every part is read so, and the area
    /// answers nothing.
    disabled: bool,
    /// `scrollbar.idle_line_weight`.
    idle_line_weight: Option<f32>,
}

impl ScrollLook {
    /// [`BarLook::at_rest`] of each bar, the vertical one's first.
    fn at_rest(&self) -> [[f32; 3]; 2] {
        let [vertical, horizontal] = &*self.bars;
        [vertical.at_rest(), horizontal.at_rest()]
    }

    /// [`BarLook::thicknesses`] of each bar, the vertical one's first, and
    /// the view they are for: others for the same view are another theme's.
    fn glided(&self) -> (WidgetState, bool, [Thicknesses; 2]) {
        let [vertical, horizontal] = &*self.bars;
        let bars = [vertical.thicknesses(), horizontal.thicknesses()];
        (self.view, self.disabled, bars)
    }

    /// The state of a handle with the pointer's index into [`POINTER`].
    fn thumb_state(&self, pointer: usize) -> WidgetState {
        self.view | POINTER.get(pointer).copied().unwrap_or_default()
    }

    /// The handle of `bar` with the pointer's index into [`POINTER`], drawn
    /// by `fades`: its fill as [`crate::fade::faded_look`] says, its line
    /// from [`native_theme::scrollbar_thumb_line_states`]; where it states no
    /// fades, on its `way` there.
    fn thumb(
        &self,
        bar: &BarLook,
        pointer: usize,
        (fades, way): (&Fades, &PartFade),
    ) -> Option<Look> {
        let now = bar.thumbs.get(pointer)?;
        let state = self.thumb_state(pointer);
        let Some(part) = &bar.fades else {
            let [_, moves] = &bar.moves;
            let way = way.look(moves.as_ref(), state, |state| {
                bar.thumbs.get(place(state)).unwrap_or(now).clone()
            });
            return Some(way.unwrap_or_else(|| now.clone()));
        };
        let drawn = fades.drawn(&part.runs, state);
        if drawn.iter().all(Option::is_none) {
            return Some(now.clone());
        }
        let at = |states: &[(WidgetState, f32)]| {
            looks(states, |state| part.at(state).unwrap_or(now).clone())
        };
        let line =
            scrollbar_thumb_line_states(part.runs.fades(), state, &drawn, self.idle_line_weight);
        Some(now.clone().mixed(
            &at(&fades.states(&part.runs, state, PartStated::FILL)),
            &at(&line),
        ))
    }
}

/// The fill of iced's own scroller at rest, which
/// [`crate::styles::scrollable`] too draws a handle in where the theme
/// states none.
fn iced_scroller(theme: &Theme) -> Option<Color> {
    match iced_rail(theme).scroller.background {
        Background::Color(color) => Some(color),
        Background::Gradient(_) => None,
    }
}

/// iced's own rail at rest.
fn iced_rail(theme: &Theme) -> scrollable::Rail {
    let at_rest = scrollable::Status::Active {
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    scrollable::default(theme, at_rest).vertical_rail
}

/// The look of `part` at `home`, its corners rounded by `radius`, iced's
/// own, where the theme states none; but square where a line it states on
/// some of the sides alone would end in a round corner (kde-breeze's
/// groove).
fn rail_look(part: PartStyle, radius: f32, home: &'static str) -> Mapped<Look> {
    let round = Look::of(&rounded_or(part.clone(), radius), home, None)?;
    if round.line_ends_round() {
        Look::of(&part, home, None)
    } else {
        Ok(round)
    }
}

/// The margin `thumb` states on the side at the area's edge of a bar,
/// vertical or not, in a theme that reads `direction`: the right one of a
/// vertical bar, the left one from right to left, the bottom one of a
/// horizontal bar. `None` where it states none there.
fn handle_margin(thumb: &PartStyle, vertical: bool, direction: Direction) -> Option<f32> {
    let margin = &thumb.margin;
    let (side, distance) = match (vertical, direction) {
        (true, Direction::Rtl) => (PartStated::MARGIN_LEFT, margin.left),
        (true, _) => (PartStated::MARGIN_RIGHT, margin.right),
        (false, _) => (PartStated::MARGIN_BOTTOM, margin.bottom),
    };
    thumb.stated.contains(side).then_some(distance)
}

/// The margins `part` states at the two ends of a bar, vertical or not: the
/// top and the bottom one of a vertical bar, the left and the right one of a
/// horizontal bar. One it leaves unstated is none.
///
/// # Errors
///
/// [`Unmapped`] at `home` where one is below 0 or not finite.
fn end_margins(part: &PartStyle, vertical: bool, home: &'static str) -> Mapped<[f32; 2]> {
    let margin = &part.margin;
    let ends = if vertical {
        [
            (PartStated::MARGIN_TOP, margin.top),
            (PartStated::MARGIN_BOTTOM, margin.bottom),
        ]
    } else {
        [
            (PartStated::MARGIN_LEFT, margin.left),
            (PartStated::MARGIN_RIGHT, margin.right),
        ]
    };
    stated_ends(part, ends, home)
}

/// The padding `track` states at the two ends of a bar, vertical or not, as
/// [`end_margins`] reads a margin.
///
/// # Errors
///
/// As [`end_margins`].
fn end_padding(track: &PartStyle, vertical: bool, home: &'static str) -> Mapped<[f32; 2]> {
    let padding = &track.padding;
    let ends = if vertical {
        [
            (PartStated::PADDING_TOP, padding.top),
            (PartStated::PADDING_BOTTOM, padding.bottom),
        ]
    } else {
        [
            (PartStated::PADDING_LEFT, padding.left),
            (PartStated::PADDING_RIGHT, padding.right),
        ]
    };
    stated_ends(track, ends, home)
}

/// The two distances of `ends`, each 0 where `part` does not state its side.
fn stated_ends(
    part: &PartStyle,
    ends: [(PartStated, f32); 2],
    home: &'static str,
) -> Mapped<[f32; 2]> {
    let ends = ends.map(|(side, distance)| {
        let stated = part.stated.contains(side).then_some(distance);
        stated.unwrap_or_default()
    });
    if ends.iter().all(|end| end.is_finite() && *end >= 0.0) {
        Ok(ends)
    } else {
        Err(Unmapped(home))
    }
}

/// How far the line of the groove `track` of a bar, vertical or not, reaches
/// into it at each end across the bar, left and right of a vertical bar, top
/// and bottom of a horizontal one: it lies inside the groove's edge,
/// whatever its alignment.
fn line_inside(track: &PartStyle, vertical: bool) -> [f32; 2] {
    if !track.stated.contains(PartStated::STROKE) {
        return [0.0; 2];
    }
    let drawn = |side: &StrokeSide| match side.paint {
        Paint::None => 0.0,
        _ => side.width.max(0.0),
    };
    match track.stroke.prevailing() {
        Stroke::Uniform { width, .. } => [width; 2],
        Stroke::Complex(sides) => {
            let (start, end) = if vertical {
                (&sides.left, &sides.right)
            } else {
                (&sides.top, &sides.bottom)
            };
            [drawn(start), drawn(end)]
        }
        _ => [0.0; 2],
    }
}

/// The [`ScrollLook`] of `r` in the view `view` says: `view` is read for
/// `UNFOCUSED_VIEW`, as `styles::scrollable` reads it, and for `DISABLED`,
/// which every part of a disabled view's bars is asked with ([`pointed`] by
/// `scrollbar.interaction`). Each bar's
/// groove is `scrollbar.track` asked with its orientation, off the bar, on
/// it (`HOVER` and `HOVER_WITHIN`) and with the handle held (`PRESSED` with
/// both), its line drawn on the sides the theme states (KDE: the inner
/// edge); its handle
/// `scrollbar.thumb` with the orientation and the view, off the bar, on the
/// groove (`HOVER_WITHIN`), on the handle (`HOVER` with it) and held
/// (`PRESSED` with both), drawn by its fades where the theme states them;
/// each in iced's own corners where the theme states none ([`rail_look`]).
/// The groove's thickness and the handle's are their least sizes across
/// the bar in the same states, iced's own 10 where unstated
/// (`Scrollbar::default`), gone to by the part's transition, at once where
/// it states its fades; the handle as far from the groove's side at the
/// area's edge as its margin there says ([`handle_margin`]), in the middle of
/// the groove where unstated; the groove shorter than the bar by its margins
/// at the bar's ends, the handle's run shorter than the groove by its padding
/// there and the handle drawn shorter than it is by its own margins there; the
/// handle at least `scrollbar.min_thumb_length` long; the bars float where
/// `scrollbar.overlay_mode` says; the vertical bar at the left from right
/// to left; the wheel at an inner area's end as `layout.scroll_chaining`
/// says.
///
/// # Errors
///
/// [`Unmapped`] where the theme states a value the painter cannot draw, or
/// a least handle length that is negative or not finite.
pub(crate) fn scroll_look(r: &ResolvedTheme, view: WidgetState) -> Mapped<ScrollLook> {
    scroll_look_with(r, view, None)
}

/// [`scroll_look`] in a view that holds the focus and in one without it,
/// for an area that shows both ([`ScrollArea::following`]).
///
/// # Errors
///
/// As [`scroll_look`].
pub(crate) fn scroll_looks(r: &ResolvedTheme) -> Mapped<[ScrollLook; 2]> {
    let focused = scroll_look(r, WidgetState::NONE)?;
    let unfocused = scroll_look_with(r, WidgetState::UNFOCUSED_VIEW, Some(&focused))?;
    Ok([focused, unfocused])
}

/// [`scroll_look`], the handles' fades and the looks they mix, which are
/// the same in either view, those of `other`, `r`'s in the other view.
fn scroll_look_with(
    r: &ResolvedTheme,
    view: WidgetState,
    other: Option<&ScrollLook>,
) -> Mapped<ScrollLook> {
    let s = &r.scrollbar;
    let disabled = view.contains(WidgetState::DISABLED);
    let (view, homes) = if view.contains(WidgetState::UNFOCUSED_VIEW) {
        (WidgetState::UNFOCUSED_VIEW, UNFOCUSED_HOMES)
    } else {
        (WidgetState::NONE, FOCUSED_HOMES)
    };
    let (always, homes, track_homes) = if disabled {
        (WidgetState::DISABLED, DISABLED_HOMES, DISABLED_TRACK_HOMES)
    } else {
        (WidgetState::NONE, homes, TRACK_HOMES)
    };
    let iced = iced_rail(&Theme::Light);
    let [track_radius, thumb_radius] =
        [iced.border, iced.scroller.border].map(|border| border.radius.top_left);
    let bar = |orientation: Orientation| -> Mapped<BarLook> {
        let along = |flags: WidgetState| StyleQuery::new(flags).orientation(orientation);
        let q = |flags: WidgetState| along(pointed(always | flags, s.interaction.is_some()));
        let vertical = orientation == Orientation::Vertical;
        let across = |[width, height]: [Option<f32>; 2]| if vertical { width } else { height };
        let width = |part: PartStyle, home: &'static str, own: f32| Width {
            across: across(part.min_size).unwrap_or(own),
            motion: if part.stated_fades().is_some() {
                None
            } else {
                Motion::of(r, part.transition, home)
            },
        };
        let grooves = ON_GROOVE.map(|flags| {
            let home = "scrollbar.track(NONE).transition";
            width(s.track(q(flags)), home, ICED_SCROLLBAR_WIDTH)
        });
        let handles = POINTER.map(|flags| {
            let home = "scrollbar.thumb(NONE).transition";
            width(s.thumb(q(view | flags)), home, ICED_SCROLLER_WIDTH)
        });
        let [rest, groove, handle, held] = homes;
        let thumb = |flags: WidgetState, home: &'static str| {
            let flags = view | flags;
            let dim = part_opacity(r, always, flags, |state| s.thumb(along(state)), home)?;
            rail_look(s.thumb(q(flags)), thumb_radius, home).map(|look| look.at_opacity(dim))
        };
        let track = |flags: WidgetState, home: &'static str| {
            let dim = part_opacity(r, always, flags, |state| s.track(along(state)), home)?;
            rail_look(s.track(q(flags)), track_radius, home).map(|look| look.at_opacity(dim))
        };
        let [off_home, beside_home, on_home, held_home] = track_homes;
        let [off, beside, on, pressed] = ON_GROOVE;
        let track_at_rest = track(off, off_home)?;
        let painted = (s.track_painted_width)
            .filter(|width| *width >= 0.0 && grooves.iter().any(|groove| *width < groove.across));
        // A handle whose margin is unstated is in the middle of what the
        // line of the groove at rest leaves of it; in the middle of the
        // groove where that is painted narrower than it is.
        let [before, after] = if track_at_rest.draws_line() && painted.is_none() {
            line_inside(&s.track(q(WidgetState::NONE)), vertical)
        } else {
            [0.0; 2]
        };
        let direction = r.context.direction;
        let lean = if vertical && direction == Direction::Rtl {
            (before - after) / 2.0
        } else {
            (after - before) / 2.0
        };
        let margin = |flags: WidgetState, handle: &Width| {
            let stated = handle_margin(&s.thumb(q(view | flags)), vertical, direction);
            stated.map(|across| Width { across, ..*handle })
        };
        let [h_off, h_beside, h_on, h_held] = &handles;
        let margins = [
            margin(POINTER[0], h_off),
            margin(POINTER[1], h_beside),
            margin(POINTER[2], h_on),
            margin(POINTER[3], h_held),
        ];
        let groove_at_rest = s.track(q(WidgetState::NONE));
        let undrawn = |flags: WidgetState| {
            let thumb = s.thumb(q(view | flags));
            end_margins(&thumb, vertical, "scrollbar.thumb.margin")
        };
        let fades = match other.map(|look| &*look.bars) {
            Some([of, _]) if vertical => of.fades.clone(),
            Some([_, of]) => of.fades.clone(),
            None => FadedPart::of(
                r,
                &s.thumb(q(WidgetState::NONE)),
                ("scrollbar.thumb(NONE).fades", MIXED),
                &THUMB_FLAGS,
                |flags| rail_look(s.thumb(q(flags)), thumb_radius, "scrollbar.thumb"),
            )?,
        };
        let motion_homes = (
            "scrollbar.track(NONE).transition",
            "scrollbar.track(NONE).fades",
        );
        let moves = [
            PartMoves::of(r, motion_homes, ON_GROOVE, |flags| s.track(q(flags))),
            PartMoves::by_transition(
                r,
                "scrollbar.thumb(NONE).transition",
                POINTER.map(|flags| view | flags),
                |flags| s.thumb(q(flags)),
            ),
        ];
        Ok(BarLook {
            moves,
            tracks: [
                track_at_rest,
                track(beside, beside_home)?,
                track(on, on_home)?,
                track(pressed, held_home)?,
            ],
            thumbs: [
                thumb(POINTER[0], rest)?,
                thumb(POINTER[1], groove)?,
                thumb(POINTER[2], handle)?,
                thumb(POINTER[3], held)?,
            ],
            fades,
            grooves,
            painted,
            ends: end_margins(&groove_at_rest, vertical, "scrollbar.track(NONE).margin")?,
            room: end_padding(&groove_at_rest, vertical, "scrollbar.track(NONE).padding")?,
            undrawn: [
                undrawn(POINTER[0])?,
                undrawn(POINTER[1])?,
                undrawn(POINTER[2])?,
                undrawn(POINTER[3])?,
            ],
            handles,
            margins,
            lean,
        })
    };
    if !(s.min_thumb_length.is_finite() && s.min_thumb_length >= 0.0) {
        return Err(Unmapped("scrollbar.min_thumb_length"));
    }
    Ok(ScrollLook {
        bars: Box::new([bar(Orientation::Vertical)?, bar(Orientation::Horizontal)?]),
        min_thumb_length: s.min_thumb_length,
        overlay: s.overlay_mode,
        reveal: Reveal::of(r)?,
        rtl: r.context.direction == Direction::Rtl,
        chaining: r.layout.scroll_chaining,
        view,
        disabled,
        idle_line_weight: s.idle_line_weight,
    })
}

/// An area of `r` that scrolls `content` the ways `direction` says, in the
/// view `view` says: `NONE` where the area is itself the view that holds
/// the keyboard focus (a list, a text area), `UNFOCUSED_VIEW` otherwise and
/// in an inactive window, as Breeze asks the scroll area's own focus;
/// `DISABLED` with either where the view is disabled: its bars are drawn so,
/// and no press, key or turn of the wheel reaches it or its content.
///
/// iced's `Scrollable` scrolls, clips and answers the wheel and the keys;
/// the area lays it out smaller by a groove where the content is larger
/// than the view in a way that scrolls, and draws its bars there: the
/// vertical one at the right (at the left from right to left), the
/// horizontal one at the bottom, the square between them in the groove's
/// fill. Where `scrollbar.overlay_mode` is set the bars float over the
/// content while the pointer is over the area or a handle is held; where
/// `scrollbar.reveal` and `timings.scrollbar_auto_hide_ms` are stated too,
/// while a handle is held or the pointer is on a bar that shows, and that
/// long after either, after the content last moved and, with
/// `ScrollOrPointer`, after the pointer last moved in the area; with
/// `ScrollOrBar` the pointer on a hidden bar's strip shows it. Such a bar
/// comes by `scrollbar.reveal_transition` and goes by
/// `scrollbar.hide_transition`, the groove's opacity and the handle's one,
/// turned round from where it stands by what shows it. A groove
/// and a handle are as thick as the theme states them off the bar, on the
/// groove, on the handle and held (GNOME's floating bar widens under the
/// pointer): a bar grows from the area's edge over the content, whose room
/// stays what the bar at rest leaves it. The handle stands as far from the
/// area's edge as `scrollbar.thumb`'s margin on that side says in each of
/// these states, in the middle of the groove where it is unstated. The
/// groove begins and ends `scrollbar.track`'s margins at the bar's two ends
/// inside them, and the handle runs within it, `scrollbar.track`'s padding
/// there from its ends; `scrollbar.thumb`'s margins there are the handle's
/// own room, which counts in its length and takes the pointer but is not
/// drawn; the pointer finds the bar to its very ends. The groove, and the
/// handle where it states no fades, go to their state's look by their
/// transition. A press
/// on the handle holds it where it was pressed, in a floating bar one beside
/// it too, at any place across the bar; a press on the groove moves
/// the handle's middle there and holds it; a handle as long as its run has
/// no way to go, and no press or drag of it moves the content; the wheel
/// over a bar scrolls the area as over its content. Where
/// `layout.scroll_chaining`
/// is `Some(true)`, a notch of the wheel that moves nothing in the area
/// goes on to the area round it at once; `Some(false)` keeps every notch
/// over the area that scrolls the way the wheel moves; unstated, iced's
/// own way.
///
/// # Errors
///
/// [`Unmapped`] where the theme states a value the bars cannot draw.
pub fn scroll<'a, Message, Renderer>(
    r: &ResolvedTheme,
    view: WidgetState,
    direction: Scroll,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<ScrollArea<'a, Message, Renderer>>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    Ok(scroll_with(scroll_look(r, view)?, direction, content))
}

/// [`scroll`] of a look read already.
pub(crate) fn scroll_with<'a, Message, Renderer>(
    look: ScrollLook,
    direction: Scroll,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> ScrollArea<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    let hidden = Scrollbar::hidden();
    let axes = match direction {
        Scroll::Vertical => scrollable::Direction::Vertical(hidden),
        Scroll::Horizontal => scrollable::Direction::Horizontal(hidden),
        Scroll::Both => scrollable::Direction::Both {
            vertical: hidden,
            horizontal: hidden,
        },
    };
    let scrollable = Scrollable::with_direction(content, axes).style(|theme, status| {
        let mut style = scrollable::default(theme, status);
        for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
            rail.background = None;
            rail.border = Border::default();
            rail.scroller.background = Color::TRANSPARENT.into();
            rail.scroller.border = Border::default();
        }
        style.gap = None;
        style
    });
    ScrollArea {
        scrollable,
        direction,
        look,
        unfocused: None,
        pressed: None,
        framed: None,
        from_right: false,
    }
}

impl<Message, Renderer> ScrollArea<'_, Message, Renderer>
where
    Renderer: text::Renderer,
{
    /// The area drawing its bars in `unfocused` while `focused` holds
    /// `false`: a view that holds the focus itself, its look built for one
    /// that does.
    pub(crate) fn following(mut self, unfocused: ScrollLook, focused: Rc<Cell<bool>>) -> Self {
        self.unfocused = Some((unfocused, focused));
        self
    }

    /// The area setting `pressed` at a press on its bars or their corner:
    /// a view that takes the focus from it as from a press inside it, as a
    /// press on a Qt view's bar gives the view the focus (K212).
    pub(crate) fn telling_presses(mut self, pressed: Rc<Cell<bool>>) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The area keeping its bars inside the rounded corners of its owner's
    /// frame: `frame` holds the frame's inside in the window at a draw, its
    /// corners rounded by `radius`.
    pub(crate) fn framed(mut self, frame: Rc<Cell<Rectangle>>, radius: f32) -> Self {
        self.framed = Some((frame, radius));
        self
    }

    /// The area opening at the content's right end and keeping to it, as
    /// iced's `Scrollable::anchor_right`: a view laid out from right to
    /// left.
    pub(crate) fn anchored_right(mut self) -> Self {
        self.scrollable = self.scrollable.anchor_right();
        self.from_right = true;
        self
    }
}

/// The widget [`scroll`] returns.
pub struct ScrollArea<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    scrollable: Scrollable<'a, Message, Theme, Renderer>,
    direction: Scroll,
    look: ScrollLook,
    /// The bars' look in a view without the focus, drawn while the view
    /// the cell follows lacks it, where the area's owner holds the focus.
    unfocused: Option<(ScrollLook, Rc<Cell<bool>>)>,
    /// Set at a press on the bars or their corner, where the area's owner
    /// takes the focus from one.
    pressed: Option<Rc<Cell<bool>>>,
    /// The inside of the owner's frame and its corners' radius, where the
    /// area stands in one ([`Self::framed`]).
    framed: Option<(Rc<Cell<Rectangle>>, f32)>,
    /// The content is anchored at its right end: iced's `Scrollable` then
    /// counts the horizontal offset it is moved to or by from there, the
    /// translation it reports still from the left.
    from_right: bool,
}

impl<'a, Message, Renderer> ScrollArea<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    /// The area's width, as iced's `Scrollable::width`.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.width(width);
        self
    }

    /// The area's height, as iced's `Scrollable::height`.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.height(height);
        self
    }

    /// The area's id, by which iced's `scroll_to`, `snap_to` and
    /// `scroll_by` operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.scrollable = self.scrollable.id(id);
        self
    }

    /// The message sent with the view whenever it moves, as iced's
    /// `Scrollable::on_scroll`.
    #[must_use]
    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.scrollable = self.scrollable.on_scroll(on_scroll);
        self
    }
}

/// One scroll bar where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    /// The whole groove, which takes the pointer.
    groove: Rectangle,
    /// The groove less its ends ([`BarLook::ends`]), in which it is painted.
    painted: Rectangle,
    /// What the handle runs in: [`Self::painted`] less [`BarLook::room`].
    run: Rectangle,
    /// The handle with what is not drawn of its length
    /// ([`BarLook::undrawn`]).
    handle: Rectangle,
    vertical: bool,
    /// The handle's room along the run: the run's length less the handle's.
    travel: f32,
    /// The furthest offset: the content's length less the view's.
    reach: f32,
}

impl Bar {
    /// How far along the run, from its start, `point` lies.
    fn along(&self, point: Point) -> f32 {
        if self.vertical {
            point.y - self.run.y
        } else {
            point.x - self.run.x
        }
    }

    /// Where the handle starts along the run.
    fn start(&self) -> f32 {
        if self.vertical {
            self.handle.y - self.run.y
        } else {
            self.handle.x - self.run.x
        }
    }

    /// The handle's length.
    fn length(&self) -> f32 {
        if self.vertical {
            self.handle.height
        } else {
            self.handle.width
        }
    }

    /// Whether the handle stands `along` the run.
    fn in_line(&self, along: f32) -> bool {
        (self.start()..self.start() + self.length()).contains(&along)
    }

    /// The offset that puts the handle's start at `start`, held to the
    /// content; `None` where the handle is as long as its run, and so has no
    /// way to go.
    fn offset_at(&self, start: f32) -> Option<f32> {
        (self.travel > 0.0).then(|| (start / self.travel * self.reach).clamp(0.0, self.reach))
    }
}

/// The bars shown, and the square between them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bars {
    vertical: Option<Bar>,
    horizontal: Option<Bar>,
    corner: Option<Rectangle>,
}

/// A handle held: its bar's, vertical or not; how far along the bar the
/// press and the last move that changed it were; and the offset the press
/// left ([`Bar::offset_at`]'s, as [`ScrollArea::drag_to`] takes it).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    vertical: bool,
    pressed: f32,
    last: f32,
    offset: f32,
}

impl Held {
    /// The offset the pointer `along` the bar gives: the press's moved by
    /// as much of the reach as `along` is of the travel from the press;
    /// `None` where the handle has no way to go ([`Bar::offset_at`]).
    fn offset_at(&self, bar: &Bar, along: f32) -> Option<f32> {
        (bar.travel > 0.0).then(|| {
            (self.offset + (along - self.pressed) / bar.travel * bar.reach).clamp(0.0, bar.reach)
        })
    }
}

/// The area's own state.
#[derive(Debug, Default)]
struct State {
    /// The content's translation the `Scrollable` last reported.
    offset: Vector,
    /// The handle held, where one is.
    held: Option<Held>,
    /// Whether the bars show, where [`ScrollLook::reveal`] says by what.
    shown: Shown,
    /// The pointer's index into [`POINTER`] on each bar, vertical first,
    /// and whether it is over the area, at the last frame; what the bars
    /// are drawn in.
    pointer: Option<([usize; 2], bool)>,
    /// Each handle's fades, the vertical bar's first.
    fades: [Fades; 2],
    /// Each bar's groove's and handle's thickness and the handle's distance
    /// from the area's edge on their way to the pointer's
    /// ([`BarLook::widths`]), the vertical bar's first.
    glides: [Option<[Fade<f32>; 3]>; 2],
    /// Those three at the last frame: what the bars are drawn in and answer
    /// the pointer by.
    widths: Option<[[f32; 3]; 2]>,
    /// What the glides go between, of the look at the last frame, and the
    /// view that look is for ([`ScrollLook::glided`]).
    glided: Option<(WidgetState, bool, [Thicknesses; 2])>,
    /// Each bar's groove's and handle's ways to the looks of the pointer's
    /// state ([`BarLook::moves`]), the vertical bar's first.
    ways: [[PartFade; 2]; 2],
    /// Whether Shift is held, which turns the wheel's axes.
    shift: bool,
    /// Whether an operation moved the content since [`take_operated`] last
    /// read it: one of the application's, not a change of the content's
    /// size that holds the translation to it.
    operated: bool,
}

/// The translation of the content of the area whose tree is `tree`, as
/// its `Scrollable` last reported it: where the content is drawn moved
/// against, so a point of the window lies at itself plus it in the
/// content's coordinates. `None` for a tree of another widget.
pub(crate) fn offset_of(tree: &Tree) -> Option<Vector> {
    state_of::<State>(tree).map(|state| state.offset)
}

/// Whether an operation moved the content of the area whose tree is
/// `tree` since this was last asked, the answer cleared: the translation
/// its `Scrollable` reports after the operation against the one it
/// reported just before, so that the content's size changed since the last
/// frame, which holds the translation to it, is no move. `false` for a
/// tree of another widget.
pub(crate) fn take_operated(tree: &mut Tree) -> bool {
    state_mut::<State>(tree).is_some_and(|state| std::mem::take(&mut state.operated))
}

/// The tree's state as `T`, and its one child's tree.
fn parts<T: 'static>(tree: &mut Tree) -> Option<(&mut T, &mut Tree)> {
    let Tree {
        state, children, ..
    } = tree;
    let state = match state {
        tree::State::Some(state) => state.downcast_mut::<T>()?,
        tree::State::None => return None,
    };
    Some((state, children.first_mut()?))
}

/// How [`Reach`] moves a `Scrollable`.
#[derive(Clone, Copy, Debug)]
enum Move {
    /// To an offset, on the axes it gives.
    To(AbsoluteOffset<Option<f32>>),
    /// By an offset, held to the content as iced holds a wheel's.
    By(AbsoluteOffset),
}

/// Reads a `Scrollable`'s report and moves it: the first scrollable it
/// meets records its translation and, where `to` holds a move, is moved;
/// it goes no deeper.
struct Reach {
    to: Option<Move>,
    seen: Option<Vector>,
}

impl Operation for Reach {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&widget::Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrolled,
    ) {
        if self.seen.is_none() {
            match self.to.take() {
                Some(Move::To(to)) => state.scroll_to(to),
                Some(Move::By(by)) => state.scroll_by(by, bounds, content_bounds),
                None => {}
            }
            self.seen = Some(translation);
        }
    }
}

/// iced's line of a wheel's notch, in pixels: what its `Scrollable` moves
/// by for one line (iced_widget 0.14.2 `src/scrollable.rs`, `update`).
const ICED_WHEEL_LINE: f32 = 60.0;

/// The offset iced's `Scrollable` moves by for the wheel's `delta`: a
/// line [`ICED_WHEEL_LINE`] pixels, pixels as given; with Shift held the
/// axes swapped (on macOS a line's axes swapped back, as the system swaps
/// them already).
fn wheel_offset(delta: mouse::ScrollDelta, shift: bool) -> AbsoluteOffset {
    let movement = match delta {
        mouse::ScrollDelta::Lines { x, y } => {
            let (x, y) = if cfg!(target_os = "macos") && shift {
                (y, x)
            } else {
                (x, y)
            };
            let (x, y) = if shift { (y, x) } else { (x, y) };
            Vector::new(x * -ICED_WHEEL_LINE, y * -ICED_WHEEL_LINE)
        }
        mouse::ScrollDelta::Pixels { x, y } => Vector::new(-x, -y),
    };
    AbsoluteOffset {
        x: movement.x,
        y: movement.y,
    }
}

impl<Message, Renderer> ScrollArea<'_, Message, Renderer>
where
    Renderer: text::Renderer,
{
    /// The look the bars are drawn in: the view's without the focus while
    /// the view the area follows lacks it.
    fn look_now(&self) -> &ScrollLook {
        match &self.unfocused {
            Some((unfocused, focused)) if !focused.get() => unfocused,
            _ => &self.look,
        }
    }

    /// The translation the `Scrollable` of `tree` laid out at `layout`
    /// reports, after moving it by `to` where given.
    fn reach(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        to: Option<Move>,
    ) -> Option<Vector> {
        let moved = to.is_some();
        let mut reach = Reach { to, seen: None };
        Widget::<Message, Theme, Renderer>::operate(
            &mut self.scrollable,
            tree,
            layout,
            renderer,
            &mut reach,
        );
        if moved && reach.to.is_none() {
            let mut again = Reach {
                to: None,
                seen: None,
            };
            Widget::<Message, Theme, Renderer>::operate(
                &mut self.scrollable,
                tree,
                layout,
                renderer,
                &mut again,
            );
            return again.seen;
        }
        reach.seen
    }

    /// The bars of the area `area` whose `Scrollable` shows `view` of
    /// content of `content`'s size at `offset`, each bar's groove and handle
    /// as thick and the handle as far from the area's edge as `widths` says
    /// ([`State::widths`]): a bar for each way the
    /// area scrolls and the content is larger than the view. A bar grows
    /// from the area's edge; its length and the square between two stay
    /// those of the bars at rest.
    fn bars(
        &self,
        area: Rectangle,
        view: Rectangle,
        content: Size,
        offset: Vector,
        widths: [[f32; 3]; 2],
    ) -> Bars {
        let [[v_rest, ..], [h_rest, ..]] = self.look.at_rest();
        let [
            [v_groove, v_handle, v_margin],
            [h_groove, h_handle, h_margin],
        ] = widths;
        let v = self.direction.vertical() && content.height > view.height;
        let h = self.direction.horizontal() && content.width > view.width;
        let gv = if v { v_rest } else { 0.0 };
        let gh = if h { h_rest } else { 0.0 };
        let room = if self.look.overlay { view } else { area };
        let x = |width: f32| {
            if self.look.rtl {
                room.x
            } else {
                room.x + room.width - width
            }
        };
        let y = |height: f32| room.y + room.height - height;
        let start = if self.look.rtl { room.x + gv } else { room.x };
        let vertical = v.then(|| {
            self.bar(
                Rectangle::new(
                    Point::new(x(v_groove), room.y),
                    Size::new(v_groove, room.height - gh),
                ),
                [v_handle, v_margin],
                (view.height, content.height, offset.y),
                true,
            )
        });
        let horizontal = h.then(|| {
            self.bar(
                Rectangle::new(
                    Point::new(start, y(h_groove)),
                    Size::new(room.width - gv, h_groove),
                ),
                [h_handle, h_margin],
                (view.width, content.width, offset.x),
                false,
            )
        });
        Bars {
            vertical,
            horizontal,
            corner: (v && h).then(|| Rectangle::new(Point::new(x(gv), y(gh)), Size::new(gv, gh))),
        }
    }

    /// The bar in `groove` with a handle `thumb` thick, `margin` from the
    /// groove's side at the area's edge, for a view `view` long over content
    /// `content` long at `offset`: the handle its share of its run
    /// ([`Bar::run`]), at least the least length and at most all of it, placed
    /// in it by the offset.
    fn bar(
        &self,
        groove: Rectangle,
        [thumb, margin]: [f32; 2],
        (view, content, offset): (f32, f32, f32),
        vertical: bool,
    ) -> Bar {
        let [v_look, h_look] = &*self.look.bars;
        let look = if vertical { v_look } else { h_look };
        let painted = shortened(groove, look.ends, vertical);
        let run = shortened(painted, look.room, vertical);
        let (length, across) = if vertical {
            (run.height, run.width)
        } else {
            (run.width, run.height)
        };
        let share = if content > 0.0 {
            length * view / content
        } else {
            length
        };
        let handle = share.max(self.look.min_thumb_length).min(length);
        let travel = (length - handle).max(0.0);
        let reach = (content - view).max(0.0);
        let start = if reach > 0.0 {
            travel * (offset / reach).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let over = if vertical && self.look.rtl {
            margin
        } else {
            across - margin - thumb
        };
        let handle = if vertical {
            Rectangle::new(
                Point::new(run.x + over, run.y + start),
                Size::new(thumb, handle),
            )
        } else {
            Rectangle::new(
                Point::new(run.x + start, run.y + over),
                Size::new(handle, thumb),
            )
        };
        Bar {
            groove,
            painted,
            run,
            handle,
            vertical,
            travel,
            reach,
        }
    }

    /// The bars of the area laid out at `layout`, as `state` holds their
    /// offset and their thicknesses, those at rest before the first frame.
    fn bars_at(&self, layout: Layout<'_>, state: &State) -> Option<Bars> {
        let inner = layout.children().next()?;
        let content = inner
            .children()
            .next()
            .map(|content| content.bounds().size())
            .unwrap_or_default();
        let widths = state.widths.unwrap_or_else(|| self.look.at_rest());
        Some(self.bars(
            layout.bounds(),
            inner.bounds(),
            content,
            state.offset,
            widths,
        ))
    }

    /// Whether the bars are drawn and answer the pointer: always, or where
    /// they float, while a handle is held and, as the theme says
    /// ([`ScrollLook::reveal`]), for a while or while the pointer is `over`
    /// the area.
    fn shown(&self, state: &State, over: bool) -> bool {
        let shows = if self.look.reveal.is_some() {
            state.shown.now()
        } else {
            over
        };
        !self.look.overlay || state.held.is_some() || shows
    }

    /// Moves the content of `bar`'s way to `offset` from its start, a view
    /// from right to left from its right end.
    fn drag_to(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        (bar, offset): (Bar, f32),
    ) -> Option<Vector> {
        let to = if bar.vertical {
            AbsoluteOffset {
                x: None,
                y: Some(offset),
            }
        } else {
            AbsoluteOffset {
                x: Some(if self.from_right {
                    bar.reach - offset
                } else {
                    offset
                }),
                y: None,
            }
        };
        self.reach(tree, layout, renderer, Some(Move::To(to)))
    }
}

/// The pointer's index into [`POINTER`] on each of `bars`, vertical first,
/// with `held` the bar whose handle is held, and whether `cursor` is over
/// `area`.
fn pointer_of(
    bars: &Bars,
    held: Option<Held>,
    cursor: mouse::Cursor,
    area: Rectangle,
) -> ([usize; 2], bool) {
    let of = |bar: Option<Bar>, vertical: bool| match bar {
        Some(_) if held.is_some_and(|held| held.vertical == vertical) => 3,
        Some(bar) if cursor.is_over(bar.handle) => 2,
        Some(bar) if cursor.is_over(bar.groove) => 1,
        _ => 0,
    };
    (
        [of(bars.vertical, true), of(bars.horizontal, false)],
        cursor.is_over(area),
    )
}

/// Whether `node` lays out content larger than itself vertically and
/// horizontally.
fn overflow(node: &layout::Node) -> (bool, bool) {
    let size = node.size();
    node.children().first().map_or((false, false), |content| {
        let content = content.size();
        (content.height > size.height, content.width > size.width)
    })
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ScrollArea<'_, Message, Renderer>
where
    Renderer: text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.scrollable as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.scrollable as &dyn Widget<Message, Theme, Renderer>]);
    }

    fn size(&self) -> Size<Length> {
        Widget::<Message, Theme, Renderer>::size(&self.scrollable)
    }

    fn size_hint(&self) -> Size<Length> {
        Widget::<Message, Theme, Renderer>::size_hint(&self.scrollable)
    }

    /// The `Scrollable` in the whole room, the area's width and height
    /// taken by the area with its bars; where the content is larger than it
    /// in a way that scrolls and the bars do not float, again in the room
    /// less that way's groove, and once more where that groove makes the
    /// content larger than the view the other way.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let own = Widget::<Message, Theme, Renderer>::size(&self.scrollable);
        let limits = limits.width(own.width).height(own.height);
        let mut inner = Widget::<Message, Theme, Renderer>::layout(
            &mut self.scrollable,
            child,
            renderer,
            &limits,
        );
        let mut room = Size::ZERO;
        if !self.look.overlay {
            let [[v_groove, ..], [h_groove, ..]] = self.look.at_rest();
            for _ in 0..3 {
                let (v, h) = overflow(&inner);
                let want = Size::new(
                    if v && self.direction.vertical() {
                        v_groove
                    } else {
                        0.0
                    },
                    if h && self.direction.horizontal() {
                        h_groove
                    } else {
                        0.0
                    },
                );
                let want = Size::new(want.width.max(room.width), want.height.max(room.height));
                if want == room {
                    break;
                }
                room = want;
                inner = Widget::<Message, Theme, Renderer>::layout(
                    &mut self.scrollable,
                    child,
                    renderer,
                    &limits.shrink(room),
                );
            }
        }
        let left = if self.look.rtl { room.width } else { 0.0 };
        let size = inner.size();
        layout::Node::with_children(
            Size::new(size.width + room.width, size.height + room.height),
            vec![inner.move_to(Point::new(left, 0.0))],
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some(inner) = layout.children().next() else {
            return;
        };
        let Some((state, child)) = parts::<State>(tree) else {
            return;
        };
        let before = self.reach(child, inner, renderer, None);
        Widget::<Message, Theme, Renderer>::operate(
            &mut self.scrollable,
            child,
            inner,
            renderer,
            operation,
        );
        let after = self.reach(child, inner, renderer, None);
        if let Some(offset) = after {
            state.offset = offset;
        }
        state.operated |= before != after;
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
        let Some(inner) = layout.children().next() else {
            return;
        };
        let Some((state, child)) = parts::<State>(tree) else {
            return;
        };
        if self.look.disabled {
            state.held = None;
            if !reaches_disabled(event) {
                return;
            }
        }
        let area = layout.bounds();
        if let Some(offset) = self.reach(child, inner, renderer, None) {
            state.offset = offset;
        }
        let bars = self.bars_at(layout, state).unwrap_or_default();
        let shown = self.shown(state, cursor.is_over(area));
        let mut ours = false;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if shown =>
            {
                if let Some(point) = cursor.position() {
                    if let Some(bar) = [bars.vertical, bars.horizontal]
                        .into_iter()
                        .flatten()
                        .find(|bar| bar.groove.contains(point))
                    {
                        // A press on the handle holds it where it is, in a
                        // floating bar one beside it too, at any place
                        // across the bar; one on the rest of the groove
                        // moves the handle's middle to the press, but holds
                        // a handle that has no way to go where it is.
                        let along = bar.along(point);
                        let on_handle =
                            bar.handle.contains(point) || (self.look.overlay && bar.in_line(along));
                        let held = |offset: f32| Held {
                            vertical: bar.vertical,
                            pressed: along,
                            last: along,
                            offset,
                        };
                        let to = (!on_handle)
                            .then(|| bar.offset_at(along - bar.length() / 2.0))
                            .flatten();
                        if let Some(offset) = to {
                            state.held = Some(held(offset));
                            if let Some(offset) =
                                self.drag_to(child, inner, renderer, (bar, offset))
                            {
                                state.offset = offset;
                            }
                        } else {
                            let shown = if bar.vertical {
                                state.offset.y
                            } else {
                                state.offset.x
                            };
                            let offset = bar.offset_at(bar.start()).unwrap_or(shown);
                            state.held = Some(held(offset));
                        }
                        shell.request_redraw();
                        ours = true;
                    } else if bars.corner.is_some_and(|corner| corner.contains(point)) {
                        ours = true;
                    }
                }
                if ours && let Some(pressed) = &self.pressed {
                    pressed.set(true);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                // A move that keeps the pointer as far along the bar as the
                // last one moves nothing, as Qt's bar takes its value from
                // that alone: an offset worked out again could come back
                // other by the rounding of its `f32`s.
                if let Some(held) = &mut state.held {
                    let bar = if held.vertical {
                        bars.vertical
                    } else {
                        bars.horizontal
                    };
                    if let Some(bar) = bar
                        && bar.along(*position) != held.last
                    {
                        let along = bar.along(*position);
                        held.last = along;
                        if let Some(offset) = held.offset_at(&bar, along)
                            && let Some(offset) =
                                self.drag_to(child, inner, renderer, (bar, offset))
                        {
                            state.offset = offset;
                        }
                    }
                    shell.request_redraw();
                    ours = true;
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.held.take().is_some() =>
            {
                shell.request_redraw();
                ours = true;
            }
            // iced's `Scrollable` lies beside the bars and takes no wheel
            // over them; a scroll bar scrolls on the wheel, as Qt's.
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if shown
                    && cursor.position().is_some_and(|point| {
                        [bars.vertical, bars.horizontal]
                            .into_iter()
                            .flatten()
                            .any(|bar| bar.groove.contains(point))
                    }) =>
            {
                let mut by = wheel_offset(*delta, state.shift);
                if self.from_right {
                    by.x = -by.x;
                }
                if let Some(offset) = self.reach(child, inner, renderer, Some(Move::By(by))) {
                    state.offset = offset;
                }
                shell.request_redraw();
                ours = true;
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.shift = modifiers.shift();
            }
            _ => {}
        }
        if ours {
            shell.capture_event();
        } else {
            let wheel = match event {
                Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(area) => {
                    Some(wheel_offset(*delta, state.shift))
                }
                _ => None,
            };
            // Whether the area scrolls the way the wheel moves.
            let along = wheel.is_some_and(|by| {
                (by.y != 0.0 && bars.vertical.is_some())
                    || (by.x != 0.0 && bars.horizontal.is_some())
            });
            match self.look.chaining.filter(|_| wheel.is_some()) {
                Some(true) => {
                    // A notch that moves nothing asks for no frame and sends
                    // no message: it goes on to the area round this one,
                    // also where iced keeps the wheel after its last move.
                    let mut messages = Vec::new();
                    let mut own = Shell::new(&mut messages);
                    Widget::<Message, Theme, Renderer>::update(
                        &mut self.scrollable,
                        child,
                        event,
                        inner,
                        cursor,
                        renderer,
                        clipboard,
                        &mut own,
                        viewport,
                    );
                    let moved =
                        !own.is_empty() || own.redraw_request() != window::RedrawRequest::Wait;
                    if moved {
                        shell.merge(own, |message| message);
                    } else {
                        if own.is_layout_invalid() {
                            shell.invalidate_layout();
                        }
                        if own.are_widgets_invalid() {
                            shell.invalidate_widgets();
                        }
                        shell.request_input_method(own.input_method());
                    }
                }
                chaining => {
                    Widget::<Message, Theme, Renderer>::update(
                        &mut self.scrollable,
                        child,
                        event,
                        inner,
                        cursor,
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                    if chaining == Some(false) && along {
                        shell.capture_event();
                    }
                }
            }
        }
        if let Some(offset) = self.reach(child, inner, renderer, None) {
            state.offset = offset;
        }
        let bars = self.bars_at(layout, state).unwrap_or_default();
        let pointer = pointer_of(&bars, state.held, cursor, area);
        if let Some(reveal) = self.look.reveal {
            let on = |bar: Option<Bar>| bar.is_some_and(|bar| cursor.is_over(bar.groove));
            let after = After {
                offset: state.offset,
                over: cursor.is_over(area),
                on_bar: on(bars.vertical) || on(bars.horizontal),
                held: state.held.is_some(),
            };
            state.shown.update(reveal, event, after, shell);
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.pointer = Some(pointer);
            let look = self.look_now();
            for ((bar, fades), at) in look.bars.iter().zip(&mut state.fades).zip(pointer.0) {
                if let Some(part) = &bar.fades {
                    let (_, running) = fades.frame(&part.runs, look.thumb_state(at), *now);
                    if running {
                        shell.request_redraw();
                    }
                }
            }
            // Another theme's bar is as thick as that theme states it at
            // once: a glide goes between two states, not two themes.
            let (view, disabled, bars) = self.look.glided();
            if let Some((of, was_disabled, last)) = state.glided
                && (of, was_disabled) == (view, disabled)
                && last != bars
            {
                state.glides = [None, None];
            }
            state.glided = Some((view, disabled, bars));
            let mut widths = look.at_rest();
            let drawn = state.glides.iter_mut().zip(&mut widths);
            for ((bar, (glides, widths)), at) in look.bars.iter().zip(drawn).zip(pointer.0) {
                let Some(asked) = bar.widths(at) else {
                    continue;
                };
                let glides =
                    glides.get_or_insert_with(|| asked.map(|asked| Fade::new(asked.across, *now)));
                for ((glide, asked), width) in glides.iter_mut().zip(asked).zip(widths.iter_mut()) {
                    glide.go(asked.across, asked.motion, *now);
                    glide.request_frames(*now, shell);
                    *width = glide.look(*now);
                }
                // With no margin stated the handle is in the middle of the
                // bar as thick as the two are now, each on its own way.
                if let Some(None) = bar.margins.get(at) {
                    let ([_, _, glide], [groove, handle, margin]) = (glides, widths);
                    *margin = bar.middle(*groove, *handle);
                    *glide = Fade::new(*margin, *now);
                }
            }
            state.widths = Some(widths);
            for ((bar, ways), at) in look.bars.iter().zip(&mut state.ways).zip(pointer.0) {
                if bar.frame(ways, at, look.thumb_state(at), *now) {
                    shell.request_redraw();
                }
            }
            // A part that grew or shrank may lie under the pointer now, or
            // no more.
            let bars = self.bars_at(layout, state).unwrap_or_default();
            if pointer_of(&bars, state.held, cursor, area) != pointer {
                shell.request_redraw();
            }
        } else if state.pointer.is_some_and(|last| last != pointer) {
            shell.request_redraw();
        }
    }

    /// The `Scrollable` with its content, then each bar shown: its groove
    /// and its handle in the pointer's state at the last frame; the square
    /// between two bars in the vertical groove's fill at rest.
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
        let (Some(inner), Some(child), Some(state)) = (
            layout.children().next(),
            tree.children.first(),
            state_of::<State>(tree),
        ) else {
            return;
        };
        with_scrolled(state.offset.y, || {
            Widget::<Message, Theme, Renderer>::draw(
                &self.scrollable,
                child,
                renderer,
                theme,
                style,
                inner,
                cursor,
                viewport,
            );
        });
        let area = layout.bounds();
        let (pointer, over) = state.pointer.unwrap_or_default();
        if !self.shown(state, over) {
            return;
        }
        let Some(bars) = self.bars_at(layout, state) else {
            return;
        };
        // What shows of the area: iced cuts a layer to its own bounds
        // alone, not to the area round this one.
        let Some(view) = area.intersection(viewport) else {
            return;
        };
        let look = self.look_now();
        let [v_look, _] = &*look.bars;
        let part = |renderer: &mut Renderer, bounds: Rectangle, look: &Look| match &self.framed {
            Some((frame, radius)) => {
                paint_inside(renderer, bounds, view, frame.get(), *radius, look);
            }
            None => paint_part(renderer, bounds, look),
        };
        let paint = |renderer: &mut Renderer| {
            for ((((bar, bar_look), at), fades), [track_way, thumb_way]) in
                [bars.vertical, bars.horizontal]
                    .into_iter()
                    .zip(look.bars.iter())
                    .zip(pointer)
                    .zip(&state.fades)
                    .zip(&state.ways)
            {
                let (Some(bar), Some(track)) = (bar, bar_look.track(at, track_way)) else {
                    continue;
                };
                // The scroll bar is a widget of its own, which KDE clips
                // its painting to.
                crate::scale::with_widget(bar.groove, || {
                    let strip = bar_look.strip(bar.painted, bar.vertical);
                    part(renderer, strip, &track);
                    let (Some(thumb), Some(shown), Some(undrawn)) = (
                        look.thumb(bar_look, at, (fades, thumb_way)),
                        bar.groove.intersection(&view),
                        bar_look.undrawn.get(at),
                    ) else {
                        return;
                    };
                    let handle = shortened(bar.handle, *undrawn, bar.vertical);
                    if handle.width <= 0.0 || handle.height <= 0.0 {
                        return;
                    }
                    let thumb = match (thumb.fill(), iced_scroller(theme)) {
                        (None, Some(own)) => thumb.with_fill(own),
                        _ => thumb,
                    };
                    let cornered = self.framed.as_ref().is_some_and(|(frame, radius)| {
                        track.draws()
                            && at_a_frames_corner(bar.groove, bar.groove, frame.get(), *radius)
                    });
                    over_the_parts(renderer, cornered, shown, |renderer| {
                        part(renderer, handle, &thumb);
                    });
                });
            }
            // Two grooves painted narrower or shorter than they are end
            // before the corner between them, and leave it empty.
            let whole = v_look.painted.is_none() && v_look.ends == [0.0; 2];
            let corner = bars.corner.filter(|_| whole);
            let [track, ..] = &v_look.tracks;
            if let (Some(corner), Some(fill)) = (corner, track.fill()) {
                let (frame, radius) = self
                    .framed
                    .as_ref()
                    .map_or((corner, 0.0), |(frame, radius)| (frame.get(), *radius));
                let fill = fill.scale_alpha(track.opacity());
                fill_inside(renderer, corner, view, frame, radius, fill);
            }
        };
        if self.look.overlay {
            if bars.vertical.is_some() || bars.horizontal.is_some() {
                let opacity = match self.look.reveal {
                    Some(_) => state.shown.opacity(),
                    None => 1.0,
                };
                with_opacity(opacity, || renderer.with_layer(view, paint));
            }
        } else {
            paint(renderer);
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
        match (layout.children().next(), tree.children.first()) {
            (Some(inner), Some(child)) => Widget::<Message, Theme, Renderer>::mouse_interaction(
                &self.scrollable,
                child,
                inner,
                cursor,
                viewport,
                renderer,
            ),
            _ => mouse::Interaction::default(),
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let inner = layout.children().next()?;
        let child = tree.children.first_mut()?;
        Widget::<Message, Theme, Renderer>::overlay(
            &mut self.scrollable,
            child,
            inner,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Renderer> From<ScrollArea<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    fn from(area: ScrollArea<'a, Message, Renderer>) -> Self {
        Element::new(area)
    }
}

#[cfg(test)]
mod tests;
