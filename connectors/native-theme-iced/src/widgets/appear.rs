//! How a panel over the window comes and goes: [`Appear`], its opacity,
//! running from nothing to whole by its entrance and back by its exit
//! (kde-more.md K59, K60, K62), [`transitions_unmapped`], the
//! transitions of a theme no curve draws, and [`fades_unmapped`], the fades
//! the widgets do not draw as stated.

use iced_core::time::Instant;
use iced_core::window;
use iced_core::{Event, Shell};
use native_theme::{
    DialogEntranceStyle, DotReveal, IconStyle, Orientation, PartStyle, ResolvedTheme, StatusKind,
    StatusQuery, WidgetState,
};

use super::checkbox::Control;
use super::table::table_query;
use crate::fade::{Fade, Motion};
use crate::{RingHomes, Unmapped};

pub(crate) mod unroll;

use unroll::Unroll;

/// The motions a panel comes and goes by, at once where `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Comings {
    pub(crate) enter: Option<Motion>,
    /// What the opacity comes by: `enter` but where the theme times the fade
    /// apart.
    pub(crate) fade_in: Option<Motion>,
    /// What the scrim behind it comes by: `fade_in` but where the theme times
    /// it apart.
    pub(crate) scrim_in: Option<Motion>,
    pub(crate) exit: Option<Motion>,
    /// How it unrolls as it comes, and how it rolls up beside `exit`.
    pub(crate) unrolls: [Option<Unroll>; 2],
}

impl Comings {
    /// Those of a panel whose opacity comes by `enter` too.
    fn new(enter: Option<Motion>, exit: Option<Motion>) -> Self {
        Self {
            enter,
            fade_in: enter,
            scrim_in: enter,
            exit,
            unrolls: [None; 2],
        }
    }

    /// The popover's: its panel's transition ([`Motion::of_part`]) and
    /// `popover.exit_transition`.
    pub(crate) fn popover(r: &ResolvedTheme) -> Self {
        let p = &r.popover;
        let homes = ("popover.panel.transition", "popover.panel.fades");
        Self::new(
            Motion::of_part(r, &p.panel, homes),
            Motion::of(r, p.exit_transition, "popover.exit_transition"),
        )
    }

    /// The tooltip's: its panel's transition ([`Motion::of_part`]) and
    /// `tooltip.exit_transition`.
    pub(crate) fn tooltip(r: &ResolvedTheme) -> Self {
        let t = &r.tooltip;
        let homes = ("tooltip.panel.transition", "tooltip.panel.fades");
        Self::new(
            Motion::of_part(r, &t.panel, homes),
            Motion::of(r, t.exit_transition, "tooltip.exit_transition"),
        )
    }

    /// The date picker's calendar's: `calendar.popup`'s transition
    /// ([`Motion::of_part`]), none where the theme states no popup. It goes at
    /// once: `iced_aw` keeps nothing of a closed calendar to draw.
    #[cfg(feature = "iced_aw")]
    pub(crate) fn calendar(r: &ResolvedTheme) -> Self {
        let homes = ("calendar.popup.transition", "calendar.popup.fades");
        Self::new(Motion::of_part(r, &r.calendar.popup, homes), None)
    }

    /// The drop-down list's: `combo_box.list(NONE)`'s transition, or
    /// `menu.panel(NONE)`'s where the theme states no list, as its panel is
    /// then the menu's ([`Motion::of_part`]), and
    /// `combo_box.list_exit_transition`, and how it unrolls and rolls up,
    /// `combo_box.list_unroll` and `combo_box.list_exit_unroll`.
    pub(crate) fn list(r: &ResolvedTheme) -> Self {
        let list = r.combo_box.list(WidgetState::NONE);
        let enter = if list.stated.is_empty() {
            let panel = r.menu.panel(WidgetState::NONE);
            let homes = ("menu.panel(NONE).transition", "menu.panel(NONE).fades");
            Motion::of_part(r, &panel, homes)
        } else {
            let homes = (
                "combo_box.list(NONE).transition",
                "combo_box.list(NONE).fades",
            );
            Motion::of_part(r, &list, homes)
        };
        let exit = r.combo_box.list_exit_transition;
        let c = &r.combo_box;
        let homes = [
            (c.list_unroll, "combo_box.list_unroll.transition"),
            (c.list_exit_unroll, "combo_box.list_exit_unroll.transition"),
        ];
        Self {
            unrolls: homes.map(|(stated, home)| Unroll::of(r, stated, home)),
            ..Self::new(enter, Motion::of(r, exit, "combo_box.list_exit_transition"))
        }
    }

    /// The dialog's: `dialog.entrance_transition`, its opacity's
    /// `dialog.entrance_fade_transition` where the theme states one, its
    /// scrim's `dialog.scrim_transition` where it states that, and
    /// `dialog.exit_transition`, at once, the scrim too, where the theme
    /// states no entrance or the one without motion.
    pub(crate) fn dialog(r: &ResolvedTheme) -> Self {
        let d = &r.dialog;
        match d.entrance {
            None | Some(DialogEntranceStyle::None) => Self::default(),
            Some(_) => {
                let enter = Motion::of(r, d.entrance_transition, "dialog.entrance_transition");
                let fade = d.entrance_fade_transition;
                let fade_in = if fade.is_some() {
                    Motion::of(r, fade, "dialog.entrance_fade_transition")
                } else {
                    enter
                };
                let scrim = d.scrim_transition;
                Self {
                    enter,
                    fade_in,
                    scrim_in: if scrim.is_some() {
                        Motion::of(r, scrim, "dialog.scrim_transition")
                    } else {
                        fade_in
                    },
                    exit: Motion::of(r, d.exit_transition, "dialog.exit_transition"),
                    unrolls: [None; 2],
                }
            }
        }
    }

    /// The motion towards open or towards gone.
    fn towards(&self, open: bool) -> Option<Motion> {
        if open { self.enter } else { self.exit }
    }

    /// The opacity's motion towards open or towards gone.
    fn fades_towards(&self, open: bool) -> Option<Motion> {
        if open { self.fade_in } else { self.exit }
    }

    /// The scrim's motion towards open or towards gone.
    fn scrim_towards(&self, open: bool) -> Option<Motion> {
        if open { self.scrim_in } else { self.exit }
    }
}

/// The index of the overlay of a panel that is `open` or on its way out:
/// iced's own for an overlay, and one below it, so that a leaving panel is
/// drawn under one that has opened meanwhile.
pub(crate) fn overlay_index(open: bool) -> f32 {
    if open { 1.0 } else { 0.0 }
}

/// How far a panel has come on its way in or out and its opacity, kept in a
/// widget's tree. The widget says at each call whether the panel is open; the
/// clock of a change starts at the first frame that shows it. A change of
/// direction sets off from what was last shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Appear(Option<Run>);

/// The panel's way since a frame took the last change.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    /// How far the panel has come.
    way: Fade<f32>,
    /// Its opacity.
    fade: Fade<f32>,
    /// Its scrim's share.
    scrim: Fade<f32>,
    /// The part of its height cut off ([`unroll`]), where the theme has it
    /// unroll.
    cut: Option<Fade<f32>>,
    /// Whether it runs towards open.
    open: bool,
    /// The last frame.
    at: Instant,
}

impl Run {
    fn opacity(&self) -> f32 {
        self.fade.look(self.at).clamp(0.0, 1.0)
    }

    fn scrim(&self) -> f32 {
        self.scrim.look(self.at).clamp(0.0, 1.0)
    }

    /// How far the panel has come as the curve has it, past its end where the
    /// curve passes it.
    fn progress(&self) -> f32 {
        self.way.look(self.at)
    }

    /// Whether the panel, its opacity, its scrim or its cut still changes
    /// after the last frame.
    fn is_running(&self) -> bool {
        self.way.is_running(self.at)
            || self.fade.is_running(self.at)
            || self.scrim.is_running(self.at)
            || self.cut.is_some_and(|cut| cut.is_running(self.at))
    }

    /// The part of the height cut off at the last frame of a panel that is
    /// `open` or not: one that opens once it is gone begins anew.
    fn hidden(&self, open: bool, comings: &Comings) -> Option<f32> {
        if open && !self.open && !self.is_running() {
            comings.begins_hidden()
        } else {
            self.cut.map(|cut| cut.look(self.at))
        }
    }

    /// Sets the cut off at `now` towards a panel that is `open` or gone; a
    /// theme that states none towards gone leaves it where it is.
    fn go_cut(&mut self, open: bool, comings: &Comings, now: Instant) {
        match comings.unrolls_towards(open) {
            Some(unroll) => {
                let (from, to) = if open {
                    (unroll.hidden, 0.0)
                } else {
                    (0.0, unroll.hidden)
                };
                let cut = self.cut.get_or_insert_with(|| Fade::new(from, now));
                cut.go(to, Some(unroll.motion), now);
            }
            None if open => self.cut = None,
            None => {}
        }
    }
}

impl Appear {
    /// The frame at `now` (a `RedrawRequested`'s instant) of a panel that is
    /// `open` or not: whether another frame follows.
    pub(crate) fn frame(&mut self, open: bool, comings: &Comings, now: Instant) -> bool {
        let run = self.0.get_or_insert_with(|| Run {
            way: Fade::new(0.0, now),
            fade: Fade::new(0.0, now),
            scrim: Fade::new(0.0, now),
            cut: (comings.unrolls_towards(false)).map(|unroll| Fade::new(unroll.hidden, now)),
            open: false,
            at: now,
        });
        if run.open != open {
            run.cut = (run.hidden(open, comings)).map(|hidden| Fade::new(hidden, now));
            run.way = Fade::new(run.progress(), now);
            run.fade = Fade::new(run.fade.look(run.at), now);
            run.scrim = Fade::new(run.scrim.look(run.at), now);
            run.open = open;
        }
        let end = if open { 1.0 } else { 0.0 };
        run.way.go(end, comings.towards(open), now);
        run.fade.go(end, comings.fades_towards(open), now);
        run.scrim.go(end, comings.scrim_towards(open), now);
        run.go_cut(open, comings, now);
        run.at = now;
        run.is_running()
    }

    /// The frame `event` is, if it is one, of a panel that is `open` or
    /// not: asks `shell` for the next while the panel changes, and for
    /// the layout anew where the panel is gone with this one.
    pub(crate) fn update<Message>(
        &mut self,
        open: bool,
        comings: &Comings,
        event: &Event,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let shown = self.is_shown(open, comings);
            if self.frame(open, comings, *now) {
                shell.request_redraw();
            }
            if shown && !self.is_shown(open, comings) {
                shell.invalidate_layout();
            }
        }
    }

    /// The panel's opacity at the last frame; before the first frame after a
    /// change to a side that is reached at once, that side's. A panel that
    /// goes by rolling up alone stays whole on its way.
    pub(crate) fn opacity(&self, open: bool, comings: &Comings) -> f32 {
        if !open && comings.exit.is_none() && comings.unrolls_towards(false).is_some() {
            return 1.0;
        }
        self.shown(open, comings.fades_towards(open), Run::opacity)
    }

    /// How much of its scrim the panel has at the last frame, as
    /// [`Self::opacity`] has the panel's.
    pub(crate) fn scrim(&self, open: bool, comings: &Comings) -> f32 {
        self.shown(open, comings.scrim_towards(open), Run::scrim)
    }

    /// How far the panel has come at the last frame, as the curve of its
    /// motion has it: above 1 where a spring passes its end.
    pub(crate) fn progress(&self, open: bool, comings: &Comings) -> f32 {
        self.shown(open, comings.towards(open), Run::progress)
    }

    /// The part of the panel's height cut off at the last frame, before the
    /// first one where it begins; `None` where the theme has it not unroll.
    pub(crate) fn hidden(&self, open: bool, comings: &Comings) -> Option<f32> {
        match &self.0 {
            Some(run) => run.hidden(open, comings),
            None if open => comings.begins_hidden(),
            None => None,
        }
    }

    /// What `of` reads of the last frame, its motion to the side `open` says
    /// `motion`; before the first frame after a change to a side that is
    /// reached at once, that side's.
    fn shown(&self, open: bool, motion: Option<Motion>, of: fn(&Run) -> f32) -> f32 {
        match &self.0 {
            Some(run) if run.open == open || motion.is_some() => of(run),
            None if motion.is_some() => 0.0,
            _ if open => 1.0,
            _ => 0.0,
        }
    }

    /// Whether a panel that is `open` or not is there: open, or on its way
    /// out.
    pub(crate) fn is_shown(&self, open: bool, comings: &Comings) -> bool {
        open || self.0.as_ref().is_some_and(|run| {
            if run.open {
                (comings.exit.is_some() || comings.unrolls_towards(false).is_some())
                    && run.opacity() > 0.0
            } else {
                run.is_running()
            }
        })
    }
}

/// The homes of the transitions and fades of `r` the widgets do not draw,
/// each once: one whose timing's parameters draw no curve (a
/// `Timing::CubicBezier` whose `x1` or `x2` lies outside 0 to 1, a
/// `Timing::Spring` without a positive mass and stiffness or with a
/// negative damping, or a timing this version does not know), whatever
/// motion `r` was resolved for; and where `r` was resolved for
/// `MotionPreference::Full`, of a part the widgets draw without motion
/// that states no fades, a `transition` of more than 0 ms in any state (a
/// segmented control's segment, a menu's items, a list's rows and
/// highlight, …), and with the `iced_aw` feature `menu.exit_transition` where
/// the theme states `calendar.popup`, as the date picker's calendar closes at
/// once where the widgets' menus fade out. Under less motion a connector
/// animates nothing, so none of these is named. A radio button's dot is drawn
/// without motion but
/// where the theme states `radio.dot_reveal` `BreezeGrow` and the dot's
/// transition is its indicator's in every state: the dot then grows and
/// fades by the indicator's transition. A part with one changes at once
/// and keeps the rest of its look. Under `kde-breeze` at
/// `MotionPreference::Full`: `segmented_control.segment(NONE).transition`
/// (100 ms, kde-more.md K34) and, with `iced_aw`, `menu.exit_transition`.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn transitions_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let homes = crate::fade::undrawn(|| read_motions(r));
    homes.into_iter().map(Unmapped).collect()
}

/// The fades of `r` a widget does not draw as stated (`PartStyle::fades`,
/// `IconStyle::fades`; native-theme's shared specification §2.5, R13), by
/// their homes, each once, of the parts the widgets draw (a button in every
/// kind): a list with a fade whose transition's parameters draw no curve,
/// as [`transitions_unmapped`] names it too, or, where `r` was resolved
/// for `MotionPreference::Full`, one that names a property its part does
/// not mix, such as its corners or its padding (under less motion a
/// connector animates nothing, so that is no gap), and the list
/// of a part drawn by its `transition` alone, which draws none of it: the
/// popover's, the tooltip's, the drop-down list's and a menu's panel, with
/// the `iced_aw` feature the date picker's (`calendar.popup`), a switch's
/// track and thumb, a progress bar's fill. Every part and icon the
/// widgets draw without motion mixes nothing, so where `r` was resolved for
/// `MotionPreference::Full` any fade of it that names a property is named:
/// a combo box's field, rows and arrow, a menu's items, separators and
/// icons, a menu bar's bar and items, a segmented control's segments,
/// an expander's frame, header and arrow, a list's and a table's rows,
/// highlight and focus frame, a radio button's dot, a splitter's handle, a
/// slider's and a scroll bar's groove, a tool bar, a status bar, a
/// dialog's panel, a link's box, the window's frame, with the `iced_aw`
/// feature a badge, and every other part a
/// widget draws whose look no fade or transition changes, each asked at
/// rest. Any other
/// part mixes its fill and its line; a check box's and a radio button's
/// indicator and box, and a tab, their focus indicator too; an icon (a
/// number field's arrows, an editable combo box's arrow) its colour and its
/// opacity. What is named changes at once,
/// and so does all of a part that states an empty list, which is drawn as
/// stated and not named. Of the presets only `kde-breeze` states fades, and
/// every one is drawn: empty under each of them.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn fades_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let homes = crate::fade::unshown(|| read_motions(r));
    homes.into_iter().map(Unmapped).collect()
}

/// Reads every look of `r` the widgets draw: their transitions and their
/// fades, and those of the parts drawn without motion.
fn read_motions(r: &ResolvedTheme) {
    for kind in super::button::KINDS {
        let _ = super::button::button_look(r, kind);
    }
    for control in [Control::Checkbox, Control::Radio] {
        let _ = super::checkbox::toggle_look(r, control);
    }
    for orientation in [Orientation::Horizontal, Orientation::Vertical] {
        let _ = super::slider::slider_look(r, orientation);
    }
    for view in [
        WidgetState::NONE,
        WidgetState::UNFOCUSED_VIEW,
        WidgetState::DISABLED,
    ] {
        let _ = super::scroll::scroll_look(r, view);
    }
    for enabled in [true, false] {
        let _ = super::list::list_look(r, enabled);
        let _ = super::table::table_look(r, enabled);
        let _ = super::side_bar::side_bar_look(r, enabled);
        let _ = super::tab_bar::tab_bar_look(r, enabled);
        let _ = super::progress_bar::progress_bar_look(r, enabled);
    }
    let _ = super::drop_down::drop_down_look(r);
    let _ = Comings::menus(r);
    let _ = super::text_field::FieldFades::input(r);
    let _ = super::text_field::FieldFades::text_area(r);
    let _ = super::steps::step_arrow_fades(r);
    let _ = crate::mapping::switch_slide(r);
    let _ = crate::mapping::switch_rings(r);
    let _ = crate::ring_look(r, 0.0);
    let _ = crate::mapping::edit_focus_rings(r, 0.0);
    let _ = crate::mapping::edit_arrow_ring(r, 0.0);
    for (field, homes) in [
        (r.input.field(WidgetState::FOCUS_VISIBLE), RingHomes::INPUT),
        (
            r.text_area.field(WidgetState::FOCUS_VISIBLE),
            RingHomes::TEXT_AREA,
        ),
    ] {
        let _ = crate::part_ring_look(r, &field, homes, 0.0);
    }
    let _ = Motion::of(r, r.spinner.fade, "spinner.fade");
    let _ = Comings::popover(r);
    let _ = Comings::tooltip(r);
    let _ = Comings::dialog(r);
    let states: Vec<WidgetState> = FLAGS
        .into_iter()
        .flat_map(|flags| POINTERS.map(|pointer| flags.union(pointer)))
        .collect();
    for (homes, part) in STILL_PARTS {
        crate::fade::drawn_at_once(r, |state| part(r, state), &states, homes);
    }
    if r.switch.slide_fill.is_some() {
        let track = |state| r.switch.track(state);
        crate::fade::drawn_at_once(r, track, &states, crate::switch_track::HOMES);
    }
    let dot = |state: WidgetState| r.radio.dot(state);
    let grows = matches!(r.radio.dot_reveal, Some(DotReveal::BreezeGrow));
    let with_indicator =
        |state: &WidgetState| dot(*state).transition == r.radio.indicator(*state).transition;
    // A dot that grows by its indicator's transition has its own drawn.
    let dot_states: &[WidgetState] = if grows && states.iter().all(with_indicator) {
        &[]
    } else {
        &states
    };
    crate::fade::drawn_at_once(r, dot, dot_states, RADIO_DOT);
    for (kind, homes) in MESSAGE_KINDS {
        let part = |state| r.message.container(StatusQuery::new(state).variant(kind));
        crate::fade::drawn_at_once(r, part, &states, homes);
    }
    #[cfg(feature = "iced_aw")]
    {
        let _ = Comings::calendar(r);
        // A stated popup is a menu's, which goes as a menu does.
        if !r.calendar.popup.stated.is_empty() {
            let exit = r.menu.exit_transition;
            crate::fade::transition_not_drawn(r, exit, "menu.exit_transition");
        }
        for (kind, homes) in BADGE_KINDS {
            let part = |state| r.badge.container(StatusQuery::new(state).variant(kind));
            crate::fade::drawn_at_once(r, part, &states, homes);
        }
    }
    for (home, icon) in STILL_ICONS {
        crate::fade::icon_drawn_at_once(r, &icon(r, WidgetState::NONE), home);
    }
}

/// The homes of a radio button's dot's transition and fades, a part drawn
/// without motion but where it grows by its indicator's transition.
const RADIO_DOT: (&str, &str) = ("radio.dot(NONE).transition", "radio.dot(NONE).fades");

/// The kinds `crate::styles::container_status` draws `message.container`
/// in, each by the homes of its transition and its fades.
const MESSAGE_KINDS: [(StatusKind, (&str, &str)); 3] = [
    (
        StatusKind::Success,
        (
            "message.container(NONE; variant=Success).transition",
            "message.container(NONE; variant=Success).fades",
        ),
    ),
    (
        StatusKind::Warning,
        (
            "message.container(NONE; variant=Warning).transition",
            "message.container(NONE; variant=Warning).fades",
        ),
    ),
    (
        StatusKind::Error,
        (
            "message.container(NONE; variant=Error).transition",
            "message.container(NONE; variant=Error).fades",
        ),
    ),
];

/// The kinds of `badge.container`, each by the homes of its transition and
/// its fades: `crate::styles::aw::badge` draws any.
#[cfg(feature = "iced_aw")]
const BADGE_KINDS: [(StatusKind, (&str, &str)); 4] = [
    (
        StatusKind::Error,
        (
            "badge.container(NONE; variant=Error).transition",
            "badge.container(NONE; variant=Error).fades",
        ),
    ),
    (
        StatusKind::Warning,
        (
            "badge.container(NONE; variant=Warning).transition",
            "badge.container(NONE; variant=Warning).fades",
        ),
    ),
    (
        StatusKind::Success,
        (
            "badge.container(NONE; variant=Success).transition",
            "badge.container(NONE; variant=Success).fades",
        ),
    ),
    (
        StatusKind::Information,
        (
            "badge.container(NONE; variant=Information).transition",
            "badge.container(NONE; variant=Information).fades",
        ),
    ),
];

/// A part of a theme in a state.
type Part = fn(&ResolvedTheme, WidgetState) -> PartStyle;

/// An icon of a theme in a state.
type Icon = fn(&ResolvedTheme, WidgetState) -> IconStyle;

/// The states [`STILL_PARTS`]' transitions are asked in, each alone, at
/// rest, under the pointer and pressed ([`POINTERS`]).
const FLAGS: [WidgetState; 7] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::SELECTED,
    WidgetState::CHECKED,
    WidgetState::INDETERMINATE,
    WidgetState::OPEN,
    WidgetState::DISABLED,
];

/// At rest, under the pointer and pressed.
const POINTERS: [WidgetState; 3] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

/// The parts the widgets draw without motion, each by the homes of its
/// transition and its fades ([`crate::fade::drawn_at_once`]): every part a
/// widget draws whose look does not change by a fade or a transition, but
/// a radio button's dot ([`RADIO_DOT`]), a message's box
/// ([`MESSAGE_KINDS`]) and the parts only `iced_aw`'s widgets draw, read
/// beside them.
const STILL_PARTS: [((&str, &str), Part); 45] = [
    (
        (
            "input.step_button(NONE).transition",
            "input.step_button(NONE).fades",
        ),
        |r, s| r.input.step_button(s),
    ),
    (
        (
            "card.container(NONE).transition",
            "card.container(NONE).fades",
        ),
        |r, s| r.card.container(s),
    ),
    (("dialog.panel.transition", "dialog.panel.fades"), |r, _| {
        r.dialog.panel.clone()
    }),
    (
        (
            "expander.container(NONE).transition",
            "expander.container(NONE).fades",
        ),
        |r, s| r.expander.container(s),
    ),
    (
        (
            "link.container(NONE).transition",
            "link.container(NONE).fades",
        ),
        |r, s| r.link.container(s),
    ),
    (
        ("rich_text.code.transition", "rich_text.code.fades"),
        |r, _| r.rich_text.code.clone(),
    ),
    (
        ("rich_text.bullet.transition", "rich_text.bullet.fades"),
        |r, _| r.rich_text.bullet.clone(),
    ),
    (
        ("rich_text.quote.transition", "rich_text.quote.fades"),
        |r, _| r.rich_text.quote.clone(),
    ),
    (
        ("status_bar.bar.transition", "status_bar.bar.fades"),
        |r, _| r.status_bar.bar.clone(),
    ),
    (
        ("toolbar.bar(NONE).transition", "toolbar.bar(NONE).fades"),
        |r, s| r.toolbar.bar(s),
    ),
    (("window.frame.transition", "window.frame.fades"), |r, _| {
        r.window.frame(native_theme::WindowState::default())
    }),
    (
        (
            "combo_box.field(NONE).transition",
            "combo_box.field(NONE).fades",
        ),
        |r, s| r.combo_box.field(s),
    ),
    (
        (
            "combo_box.item(NONE).transition",
            "combo_box.item(NONE).fades",
        ),
        |r, s| r.combo_box.item(s),
    ),
    (
        (
            "combo_box.edit_arrow_button(NONE).transition",
            "combo_box.edit_arrow_button(NONE).fades",
        ),
        |r, s| r.combo_box.edit_arrow_button(s),
    ),
    (
        (
            "expander.header(NONE).transition",
            "expander.header(NONE).fades",
        ),
        |r, s| r.expander.header(s),
    ),
    (
        (
            "group_box.container(NONE).transition",
            "group_box.container(NONE).fades",
        ),
        |r, s| r.group_box.container(s),
    ),
    (
        ("list.row(NONE).transition", "list.row(NONE).fades"),
        |r, s| r.list.row(s),
    ),
    (
        (
            "list.highlight(NONE).transition",
            "list.highlight(NONE).fades",
        ),
        |r, s| r.list.highlight(s),
    ),
    (
        (
            "list.item_focus(NONE).transition",
            "list.item_focus(NONE).fades",
        ),
        |r, s| r.list.item_focus(s),
    ),
    (
        (
            "list.item_check(NONE).transition",
            "list.item_check(NONE).fades",
        ),
        |r, s| r.list.item_check(s),
    ),
    (
        (
            "list.row(NONE; table).transition",
            "list.row(NONE; table).fades",
        ),
        |r, s| r.list.row(table_query(s, false)),
    ),
    (
        (
            "list.highlight(NONE; table).transition",
            "list.highlight(NONE; table).fades",
        ),
        |r, s| r.list.highlight(table_query(s, false)),
    ),
    (
        (
            "list.item_focus(NONE; table).transition",
            "list.item_focus(NONE; table).fades",
        ),
        |r, s| r.list.item_focus(table_query(s, false)),
    ),
    (
        (
            "list.header_separator(NONE; table).transition",
            "list.header_separator(NONE; table).fades",
        ),
        |r, s| r.list.header_separator(table_query(s, false)),
    ),
    (
        (
            "list.header_rest(NONE; table).transition",
            "list.header_rest(NONE; table).fades",
        ),
        |r, s| r.list.header_rest(table_query(s, false)),
    ),
    (
        ("menu.item(NONE).transition", "menu.item(NONE).fades"),
        |r, s| r.menu.item(s),
    ),
    (
        (
            "menu.separator(NONE).transition",
            "menu.separator(NONE).fades",
        ),
        |r, s| r.menu.separator(s),
    ),
    (
        (
            "menu.scroller(NONE).transition",
            "menu.scroller(NONE).fades",
        ),
        |r, s| r.menu.scroller(s),
    ),
    (
        ("menu_bar.bar(NONE).transition", "menu_bar.bar(NONE).fades"),
        |r, s| r.menu_bar.bar(s),
    ),
    (
        (
            "menu_bar.item(NONE).transition",
            "menu_bar.item(NONE).fades",
        ),
        |r, s| r.menu_bar.item(s),
    ),
    (
        (
            "progress_bar.track(NONE).transition",
            "progress_bar.track(NONE).fades",
        ),
        |r, s| r.progress_bar.track(s),
    ),
    (
        (
            "scrollbar.track(NONE).transition",
            "scrollbar.track(NONE).fades",
        ),
        |r, s| r.scrollbar.track(s),
    ),
    (
        (
            "segmented_control.track(NONE).transition",
            "segmented_control.track(NONE).fades",
        ),
        |r, s| r.segmented_control.track(s),
    ),
    (
        (
            "segmented_control.segment(NONE).transition",
            "segmented_control.segment(NONE).fades",
        ),
        |r, s| r.segmented_control.segment(s),
    ),
    (
        (
            "segmented_control.separator(NONE).transition",
            "segmented_control.separator(NONE).fades",
        ),
        |r, s| r.segmented_control.separator(s),
    ),
    (
        ("sidebar.item(NONE).transition", "sidebar.item(NONE).fades"),
        |r, s| r.sidebar.item(s),
    ),
    (
        (
            "sidebar.item_focus(NONE).transition",
            "sidebar.item_focus(NONE).fades",
        ),
        |r, s| r.sidebar.item_focus(s),
    ),
    (
        ("slider.track(NONE).transition", "slider.track(NONE).fades"),
        |r, s| r.slider.track(s),
    ),
    (
        (
            "slider.active_track(NONE).transition",
            "slider.active_track(NONE).fades",
        ),
        |r, s| r.slider.active_track(s),
    ),
    (
        ("slider.tick(NONE).transition", "slider.tick(NONE).fades"),
        |r, s| r.slider.tick(s),
    ),
    (
        (
            "splitter.handle(NONE).transition",
            "splitter.handle(NONE).fades",
        ),
        |r, s| r.splitter.handle(s),
    ),
    (
        ("tab.bar(NONE).transition", "tab.bar(NONE).fades"),
        |r, s| r.tab.bar(s),
    ),
    (
        (
            "tab.indicator(NONE).transition",
            "tab.indicator(NONE).fades",
        ),
        |r, s| r.tab.indicator(s),
    ),
    (
        (
            "tab.scroll_button(NONE).transition",
            "tab.scroll_button(NONE).fades",
        ),
        |r, s| r.tab.scroll_button(s),
    ),
    (
        ("window.tools_area.transition", "window.tools_area.fades"),
        |r, _| r.window.tools_area(native_theme::WindowState::default()),
    ),
];

/// The icons the widgets draw without motion, each by the home of its
/// fades ([`crate::fade::icon_drawn_at_once`]).
const STILL_ICONS: [(&str, Icon); 12] = [
    ("button.icon(NONE).fades", |r, s| r.button.icon(s)),
    ("toolbar.button_icon(NONE).fades", |r, s| {
        r.toolbar.button_icon(s)
    }),
    ("checkbox.checkmark(NONE).fades", |r, s| {
        r.checkbox.checkmark(s)
    }),
    ("combo_box.chevron(NONE).fades", |r, s| {
        r.combo_box.chevron(s)
    }),
    ("expander.arrow(NONE).fades", |r, s| r.expander.arrow(s)),
    ("list.item_icon(NONE).fades", |r, s| r.list.item_icon(s)),
    ("list.sort_arrow(NONE; table).fades", |r, s| {
        r.list.sort_arrow(table_query(s, false))
    }),
    ("menu.icon(NONE).fades", |r, s| r.menu.icon(s)),
    ("menu.submenu_arrow(NONE).fades", |r, s| {
        r.menu.submenu_arrow(s)
    }),
    ("menu.scroller_arrow(NONE).fades", |r, s| {
        r.menu.scroller_arrow(s)
    }),
    ("sidebar.item_icon(NONE).fades", |r, s| {
        r.sidebar.item_icon(s)
    }),
    ("tab.scroll_arrow(NONE).fades", |r, s| r.tab.scroll_arrow(s)),
];

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iced_core::{Size, mouse};
    use native_theme::{
        CheckboxRule, ComboBoxRule, MenuRule, MotionPreference, PartPatch, PopoverPatch, Preset,
        RadioRule, SwitchRule, Theme, ThemeContext, ThemePatch, Timing, TooltipPatch, Transition,
        WidgetPatchMap,
    };

    use super::*;
    use crate::widgets::text_field::tests::{El, TestResult, Timed, Window};

    fn kde(motion: MotionPreference) -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(motion))
    }

    /// A list comes in over 150 ms, evenly, its clock started by its first
    /// frame; closed half-way it goes from the opacity shown, over 600 ms by
    /// the exit's quartic curve, and opened again it turns from there.
    #[test]
    fn a_turn_sets_off_from_the_opacity_shown() {
        let comings = Comings::list(&kde(MotionPreference::Full));
        let mut appear = Appear::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        assert!(!appear.is_shown(false, &comings) && appear.is_shown(true, &comings));
        assert_eq!(appear.opacity(true, &comings), 0.0);
        assert!(appear.frame(true, &comings, at(0)));
        assert_eq!(appear.opacity(true, &comings), 0.0);
        assert!(appear.frame(true, &comings, at(75)));
        assert_eq!(appear.opacity(true, &comings), 0.5);

        assert!(appear.is_shown(false, &comings));
        assert_eq!(appear.opacity(false, &comings), 0.5);
        assert!(appear.frame(false, &comings, at(100)));
        assert_eq!(appear.opacity(false, &comings), 0.5);
        assert!(appear.frame(false, &comings, at(400)));
        assert_eq!(appear.opacity(false, &comings), 0.5 * 0.0625);
        assert!(appear.frame(true, &comings, at(410)));
        assert_eq!(appear.opacity(true, &comings), 0.5 * 0.0625);
        assert!(!appear.frame(true, &comings, at(560)));
        assert_eq!(appear.opacity(true, &comings), 1.0);

        assert!(appear.frame(false, &comings, at(1000)));
        assert!(!appear.frame(false, &comings, at(1600)));
        assert!(!appear.is_shown(false, &comings));
    }

    /// A dialog's opacity runs along `dialog.entrance_fade_transition` beside
    /// its growth, whole at 100 of the growth's 200 ms; along the growth's
    /// own where the theme states none, held at 1; at once where it states
    /// 0 ms, while it still grows. Both leave along the exit. Without the code
    /// the opacity follows the growth.
    #[test]
    fn a_dialogs_opacity_runs_along_its_own_transition() {
        let linear = |duration_ms| Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let mut r = kde(MotionPreference::Full);
        r.dialog.entrance_transition = Some(linear(200));
        r.dialog.exit_transition = Some(linear(100));
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for (fade, opacities) in [
            (Some(linear(100)), [0.0, 0.5, 1.0, 1.0]),
            (None, [0.0, 0.25, 0.5, 1.0]),
            (Some(linear(0)), [1.0; 4]),
        ] {
            r.dialog.entrance_fade_transition = fade;
            let comings = Comings::dialog(&r);
            let mut appear = Appear::default();
            let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
            for (ms, opacity) in [0, 50, 100, 200].into_iter().zip(opacities) {
                assert_eq!(appear.frame(true, &comings, at(ms)), ms < 200, "{ms}");
                let got = appear.opacity(true, &comings);
                assert!(near(got, opacity), "{fade:?} at {ms}: {got}");
                let got = appear.progress(true, &comings);
                assert!(near(got, ms as f32 / 200.0), "{fade:?} at {ms}: {got}");
            }
            assert!(appear.frame(false, &comings, at(300)));
            assert!(appear.frame(false, &comings, at(350)));
            assert!(near(appear.opacity(false, &comings), 0.5));
            assert!(near(appear.progress(false, &comings), 0.5));
            assert!(!appear.frame(false, &comings, at(400)));
            assert!(!appear.is_shown(false, &comings));
        }
    }

    /// Under less motion, and for a transition whose curve draws none, the
    /// panel is whole in its first frame, before it too, and gone in the
    /// frame that closes it.
    #[test]
    fn without_a_motion_it_is_at_once() {
        for motion in [MotionPreference::Reduced, MotionPreference::None] {
            let comings = Comings::popover(&kde(motion));
            assert_eq!(comings, Comings::default());
            let mut appear = Appear::default();
            assert_eq!(appear.opacity(true, &comings), 1.0);
            assert!(!appear.frame(true, &comings, Instant::now()));
            assert_eq!(appear.opacity(true, &comings), 1.0);
            assert!(!appear.is_shown(false, &comings));
            assert_eq!(appear.opacity(false, &comings), 0.0);
        }
    }

    /// An entrance or an exit whose timing draws no curve costs the panel
    /// that motion alone: the other one runs, and the panel's box, the
    /// drop-down's field and its list look as under the theme's own timing.
    #[test]
    fn an_undrawable_timing_costs_a_panel_its_motion_alone() -> TestResult {
        let mut r = kde(MotionPreference::Full);
        let whole = (Comings::popover(&r), Comings::list(&r));
        let look = super::super::drop_down::drop_down_look(&r)?;
        for exit in [
            &mut r.popover.exit_transition,
            &mut r.combo_box.list_exit_transition,
        ] {
            let exit = exit.as_mut().ok_or("kde-breeze states an exit")?;
            exit.timing = Timing::Steps(0);
        }
        for (comings, whole) in [
            (Comings::popover(&r), whole.0),
            (Comings::list(&r), whole.1),
        ] {
            assert!(whole.enter.is_some() && whole.exit.is_some());
            assert_eq!((comings.enter, comings.exit), (whole.enter, None));
        }
        let mut broken = super::super::drop_down::drop_down_look(&r)?;
        assert_ne!(broken.list.comings, look.list.comings);
        broken.list.comings = look.list.comings;
        assert_eq!(broken, look);

        let drawn = |r: &ResolvedTheme| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
            let content = iced_widget::container("text").padding(10.0);
            let popover: El<'_> = super::super::Popover::new(r, content)?.into();
            let mut window = Window::new(popover, Size::new(120.0, 80.0))?;
            let start = Instant::now();
            let none = mouse::Cursor::Unavailable;
            let _ = window.frame(start, none);
            let _ = window.frame(start + Duration::from_secs(1), none);
            Ok(window.shot(1.0))
        };
        assert!(drawn(&r)? == drawn(&kde(MotionPreference::Full))?);
        Ok(())
    }

    /// Breeze's theme with `patch` over it.
    fn patched(patch: ThemePatch) -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light())
    }

    /// A part that states no fades, and a transition of 200 ms.
    fn without_fades() -> PartPatch {
        let transition = Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        PartPatch::new().transition(Some(transition)).fades(None)
    }

    /// The shared specification's §2.5: a part that states no fades changes
    /// at once, its transition not read. The line of a combo box's field
    /// under the pointer is whole in the first frame.
    #[test]
    fn a_combo_boxes_field_without_fades_changes_in_one_frame() -> TestResult {
        let r = patched(ThemePatch::new().combo_box(ComboBoxRule::new().field(without_fades())));
        let field = r.combo_box.field(WidgetState::NONE);
        assert_eq!(field.stated_fades(), Some(&[][..]));
        assert!(field.transition.is_some_and(|t| t.duration_ms == 200));
        let options = ["One".to_owned(), "Two".to_owned()];
        let ours = super::super::DropDown::new(&r, &options[..], None::<&String>, |_| ())?;
        let mut t = Timed::new(ours.into(), Size::new(200.0, 60.0))?;
        // The line is drawn `combo_box.field`'s margin inside the box.
        let margin = super::super::drop_down::field_margin(&r)?;
        let bounds = t.window.node.bounds().shrink(margin);
        let line = (bounds.x as u32, bounds.center_y() as u32);
        let over = mouse::Cursor::Available(bounds.center());
        let rest = t.at(0, mouse::Cursor::Unavailable).px(line);
        let first = t.at(100, over).px(line);
        assert!(!t.redraw);
        assert_ne!(first, rest);
        assert_eq!(t.at(400, over).px(line), first);
        Ok(())
    }

    /// So does a panel, by which it comes in, and a switch's thumb; the way
    /// out, a transition of the widget's and no part's, runs on.
    #[test]
    fn a_panel_or_a_thumb_without_fades_reads_no_transition() {
        let r = patched(
            ThemePatch::new()
                .widget_rules(
                    WidgetPatchMap::new()
                        .popover(PopoverPatch::new().panel(without_fades()))
                        .tooltip(TooltipPatch::new().panel(without_fades())),
                )
                .combo_box(ComboBoxRule::new().list(without_fades()))
                .menu(MenuRule::new().panel(without_fades()))
                .switch(SwitchRule::new().thumb(without_fades())),
        );
        let full = kde(MotionPreference::Full);
        for (name, comings, own) in [
            ("popover", Comings::popover(&r), Comings::popover(&full)),
            ("tooltip", Comings::tooltip(&r), Comings::tooltip(&full)),
            ("list", Comings::list(&r), Comings::list(&full)),
        ] {
            assert!(own.enter.is_some() && own.exit.is_some(), "{name}");
            assert_eq!((comings.enter, comings.exit), (None, own.exit), "{name}");
        }
        let motions = |r| crate::mapping::switch_slide(r).motions;
        assert!(motions(&full).iter().flatten().all(Option::is_some));
        assert!(motions(&r).iter().flatten().all(Option::is_none));
    }

    /// A check box's and a radio button's check still runs by its
    /// indicator's transition where the indicator states no fades, as the
    /// same section keeps it.
    #[test]
    fn a_check_runs_by_the_transition_without_fades() -> TestResult {
        let r = patched(
            ThemePatch::new()
                .checkbox(CheckboxRule::new().indicator(without_fades()))
                .radio(RadioRule::new().indicator(without_fades())),
        );
        for control in [Control::Checkbox, Control::Radio] {
            let look = super::super::checkbox::toggle_look(&r, control)?;
            for state in [WidgetState::NONE, WidgetState::CHECKED] {
                let check = look.at(state).and_then(|look| look.check);
                assert!(check.is_some(), "{control:?} {state:?}");
            }
        }
        Ok(())
    }

    /// The transitions kde-breeze states on what the widgets draw without
    /// motion, sorted: the segment's (K34) and with `iced_aw` the menu's
    /// exit, which the date picker's calendar does not take.
    fn breeze_still() -> Vec<&'static str> {
        #[allow(unused_mut, reason = "the iced_aw part is added with its feature")]
        let mut homes = vec!["segmented_control.segment(NONE).transition"];
        #[cfg(feature = "iced_aw")]
        homes.push("menu.exit_transition");
        homes.sort_unstable();
        homes
    }

    /// `homes` sorted.
    fn sorted(mut homes: Vec<Unmapped>) -> Vec<Unmapped> {
        homes.sort_by_key(|unmapped| unmapped.0);
        homes
    }

    /// Each transition the crate draws by is named where no curve draws it;
    /// of kde-breeze's only those of what is drawn without motion are, and
    /// only under full motion, as under less a connector animates nothing.
    #[test]
    fn each_undrawn_transition_is_named() {
        let broken = |transition: &mut Option<Transition>| {
            if let Some(transition) = transition {
                transition.timing = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
            }
        };
        assert_eq!(transitions_unmapped(&kde(MotionPreference::None)), []);
        assert_eq!(transitions_unmapped(&kde(MotionPreference::Reduced)), []);
        let mut r = kde(MotionPreference::Full);
        let still: Vec<Unmapped> = breeze_still().into_iter().map(Unmapped).collect();
        assert_eq!(sorted(transitions_unmapped(&r)), still);
        broken(&mut r.popover.panel.transition);
        broken(&mut r.popover.exit_transition);
        broken(&mut r.combo_box.list_exit_transition);
        broken(&mut r.spinner.fade);
        broken(&mut r.tooltip.panel.transition);
        broken(&mut r.tooltip.exit_transition);
        r.dialog.entrance_fade_transition = r.dialog.entrance_transition;
        r.dialog.scrim_transition = r.dialog.entrance_transition;
        broken(&mut r.dialog.scrim_transition);
        broken(&mut r.dialog.entrance_transition);
        broken(&mut r.dialog.entrance_fade_transition);
        broken(&mut r.dialog.exit_transition);
        broken(&mut r.menu.exit_transition);
        #[allow(unused_mut, reason = "the iced_aw part is added with its feature")]
        let mut homes = vec![
            "popover.panel.transition",
            "popover.exit_transition",
            "combo_box.list_exit_transition",
            "spinner.fade",
            "tooltip.panel.transition",
            "tooltip.exit_transition",
            "dialog.entrance_transition",
            "dialog.entrance_fade_transition",
            "dialog.scrim_transition",
            "dialog.exit_transition",
            "menu.exit_transition",
        ];
        #[cfg(feature = "iced_aw")]
        {
            broken(&mut r.calendar.popup.transition);
            homes.push("calendar.popup.transition");
        }
        let mut expected: Vec<Unmapped> = homes.into_iter().map(Unmapped).chain(still).collect();
        expected.sort_by_key(|unmapped| unmapped.0);
        expected.dedup();
        assert_eq!(sorted(transitions_unmapped(&r)), expected);
        let panel = PartPatch::new().transition(Some(Transition {
            duration_ms: 150,
            delay_ms: 0,
            timing: Timing::CubicBezier(2.0, 0.0, 0.5, 1.0),
        }));
        let r = patched(ThemePatch::new().menu(MenuRule::new().panel(panel)));
        let named = transitions_unmapped(&r);
        let panel = Unmapped("menu.panel(NONE).transition");
        assert!(named.contains(&panel), "{named:?}");
    }

    /// adwaita's editable combo box's arrow changes at once, its 200 ms
    /// named under full motion alone.
    #[test]
    fn adwaitas_editable_arrow_names_its_transition() {
        let arrow = Unmapped("combo_box.edit_arrow_button(NONE).transition");
        for (motion, named) in [
            (MotionPreference::Full, true),
            (MotionPreference::Reduced, false),
        ] {
            let context = ThemeContext::light().with_motion(motion);
            let r = Theme::preset(Preset::Adwaita).resolve(&context);
            assert_eq!(transitions_unmapped(&r).contains(&arrow), named);
        }
    }

    /// A part or an icon the widgets draw without motion names every fade
    /// it states that names a property, and, where it states none, its
    /// transition: a segment's fade, which keeps its K34 transition unread,
    /// the menu's panel's, which comes by its transition alone, at once where
    /// it states fades, and the fades of a combo box's field and
    /// arrow, a radio button's dot, a list's highlight, a menu bar's item,
    /// an expander's header and a splitter's handle; a splitter's handle
    /// with a transition and no fades names the transition.
    #[test]
    fn a_part_drawn_without_motion_names_its_fades_and_transition() {
        use native_theme::{
            ExpanderRule, FadeDrawn, FlagFade, IconPatch, IconStated, ListRule, MenuBarRule,
            PartStated, SegmentedControlRule, SplitterRule,
        };
        let transition = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let on_hover = |properties| {
            FlagFade::new(
                WidgetState::HOVER,
                WidgetState::NONE,
                properties,
                FadeDrawn::Both,
                transition,
            )
        };
        let fill = || PartPatch::new().fades(Some([on_hover(PartStated::FILL)].into()));
        let r = patched(
            ThemePatch::new()
                .segmented_control(SegmentedControlRule::new().segment(fill()))
                .menu(MenuRule::new().panel(fill()))
                .combo_box(
                    ComboBoxRule::new().field(fill()).chevron(
                        IconPatch::new().fades(Some(
                            [FlagFade::new(
                                WidgetState::HOVER,
                                WidgetState::NONE,
                                IconStated::COLOR,
                                FadeDrawn::Both,
                                transition,
                            )]
                            .into(),
                        )),
                    ),
                )
                .radio(RadioRule::new().dot(fill()))
                .list(ListRule::new().highlight(fill()))
                .menu_bar(MenuBarRule::new().item(fill()))
                .expander(ExpanderRule::new().header(fill()))
                .splitter(SplitterRule::new().handle(fill())),
        );
        let named = fades_unmapped(&r);
        for home in [
            "segmented_control.segment(NONE).fades",
            "menu.panel(NONE).fades",
            "combo_box.field(NONE).fades",
            "combo_box.chevron(NONE).fades",
            "radio.dot(NONE).fades",
            "list.highlight(NONE).fades",
            "menu_bar.item(NONE).fades",
            "expander.header(NONE).fades",
            "splitter.handle(NONE).fades",
        ] {
            assert!(named.contains(&Unmapped(home)), "{home} in {named:?}");
        }
        let moved = transitions_unmapped(&r);
        for home in [
            "segmented_control.segment(NONE).transition",
            "menu.panel(NONE).transition",
            "radio.dot(NONE).transition",
            "splitter.handle(NONE).transition",
        ] {
            assert!(!moved.contains(&Unmapped(home)), "{home} in {moved:?}");
        }
        let handle = || PartPatch::new().transition(Some(transition));
        let r = patched(ThemePatch::new().splitter(SplitterRule::new().handle(handle())));
        assert_eq!(r.splitter.handle(WidgetState::NONE).stated_fades(), None);
        assert!(transitions_unmapped(&r).contains(&Unmapped("splitter.handle(NONE).transition")));
        assert!(!fades_unmapped(&r).contains(&Unmapped("splitter.handle(NONE).fades")));
        // A part that states that it has no fades reads no transition.
        let r =
            patched(ThemePatch::new().splitter(SplitterRule::new().handle(handle().fades(None))));
        assert!(!transitions_unmapped(&r).contains(&Unmapped("splitter.handle(NONE).transition")));
    }

    /// A transition of 100 ms on a linear curve, or on `timing`.
    fn hundred_ms(timing: Timing) -> Transition {
        Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing,
        }
    }

    /// A part that states one fade of its fill under the pointer by
    /// `transition`.
    fn fill_fade(transition: Transition) -> PartPatch {
        use native_theme::{FadeDrawn, FlagFade, PartStated};
        let fade = FlagFade::new(
            WidgetState::HOVER,
            WidgetState::NONE,
            PartStated::FILL,
            FadeDrawn::Both,
            transition,
        );
        PartPatch::new().fades(Some([fade].into()))
    }

    /// The parts iced draws only at rest, or whose look changes at once,
    /// name a transition and a fade they state: a tool bar, a status bar, a
    /// dialog's panel, rich text's code, bullets and quotes, a link's box,
    /// an expander's frame, a message's box of each kind
    /// `styles::container_status` draws, and with `iced_aw` a badge of each
    /// kind. The window's frame, which no patch reaches, is in the table.
    #[test]
    fn each_part_drawn_at_rest_names_its_transition_and_fades() {
        use native_theme::{
            DialogPatch, ExpanderRule, LinkRule, MessageRule, RichTextPatch, StatusBarPatch,
            ToolbarRule,
        };
        let on_parts = |p: &dyn Fn() -> PartPatch| {
            let patch = ThemePatch::new()
                .toolbar(ToolbarRule::new().bar(p()))
                .expander(ExpanderRule::new().container(p()))
                .link(LinkRule::new().container(p()))
                .message(MessageRule::new().container(p()));
            #[cfg(feature = "iced_aw")]
            let patch = patch.badge(native_theme::BadgeRule::new().container(p()));
            let mut patch = patch;
            let widgets = std::mem::take(&mut patch.widget_rules)
                .status_bar(StatusBarPatch::new().bar(p()))
                .dialog(DialogPatch::new().panel(p()))
                .rich_text(RichTextPatch::new().code(p()).bullet(p()).quote(p()));
            patch.widget_rules(widgets)
        };
        #[allow(unused_mut, reason = "the iced_aw parts are added with its feature")]
        let mut homes = vec![
            "toolbar.bar(NONE)",
            "status_bar.bar",
            "dialog.panel",
            "rich_text.code",
            "rich_text.bullet",
            "rich_text.quote",
            "link.container(NONE)",
            "expander.container(NONE)",
            "message.container(NONE; variant=Success)",
            "message.container(NONE; variant=Warning)",
            "message.container(NONE; variant=Error)",
        ];
        #[cfg(feature = "iced_aw")]
        homes.extend([
            "badge.container(NONE; variant=Error)",
            "badge.container(NONE; variant=Warning)",
            "badge.container(NONE; variant=Success)",
            "badge.container(NONE; variant=Information)",
        ]);
        let moving = || PartPatch::new().transition(Some(hundred_ms(Timing::Linear)));
        let moved = transitions_unmapped(&patched(on_parts(&moving)));
        let fading = || fill_fade(hundred_ms(Timing::Linear));
        let faded = fades_unmapped(&patched(on_parts(&fading)));
        for home in homes {
            let named =
                |list: &[Unmapped], what| list.iter().any(|u| u.0 == format!("{home}.{what}"));
            assert!(named(&moved, "transition"), "{home} in {moved:?}");
            assert!(named(&faded, "fades"), "{home} in {faded:?}");
        }
        let frame = ("window.frame.transition", "window.frame.fades");
        assert!(STILL_PARTS.iter().any(|(homes, _)| *homes == frame));
    }

    /// The date picker's calendar comes by its popup's transition, which is
    /// not named, and goes at once, so the menu's exit, by which the theme
    /// closes a stated popup, is; a theme with no popup names none, and a
    /// popup's fades, which it comes without, are named.
    #[cfg(feature = "iced_aw")]
    #[test]
    fn a_calendar_names_the_exit_it_does_not_take() {
        let exit = Unmapped("menu.exit_transition");
        let mut r = kde(MotionPreference::Full);
        let named = transitions_unmapped(&r);
        assert!(named.contains(&exit), "{named:?}");
        assert!(!named.contains(&Unmapped("calendar.popup.transition")));
        r.calendar.popup.stated = native_theme::PartStated::default();
        assert!(!transitions_unmapped(&r).contains(&exit));

        let popup = native_theme::CalendarPatch::new().popup(fill_fade(hundred_ms(Timing::Linear)));
        let r = patched(ThemePatch::new().widget_rules(WidgetPatchMap::new().calendar(popup)));
        let named = fades_unmapped(&r);
        let fades = Unmapped("calendar.popup.fades");
        assert!(named.contains(&fades), "{named:?}");
    }

    /// A radio button's dot that grows by its indicator's transition
    /// (kde-breeze's `BreezeGrow`, the two transitions the same, K53) is
    /// drawn as stated; one whose transition is not the indicator's, or
    /// that is whole from the change's first frame, is named.
    #[test]
    fn a_dot_names_its_transition_only_where_it_does_not_grow_by_the_indicators() {
        let dot = Unmapped("radio.dot(NONE).transition");
        let r = kde(MotionPreference::Full);
        assert_eq!(r.radio.dot_reveal, Some(DotReveal::BreezeGrow));
        let stated = r.radio.dot(WidgetState::NONE).transition;
        assert!(stated.is_some_and(|t| t.duration_ms > 0));
        assert!(!transitions_unmapped(&r).contains(&dot));
        let mut whole = r;
        whole.radio.dot_reveal = None;
        assert!(transitions_unmapped(&whole).contains(&dot));
        let other = Transition {
            duration_ms: 200,
            ..hundred_ms(Timing::Linear)
        };
        let own = PartPatch::new().transition(Some(other));
        let r = patched(ThemePatch::new().radio(RadioRule::new().dot(own)));
        assert_eq!(r.radio.dot_reveal, Some(DotReveal::BreezeGrow));
        assert!(transitions_unmapped(&r).contains(&dot));
    }

    /// Under less motion a connector animates nothing, so a part or an
    /// icon drawn without motion names neither a transition nor a fade of a
    /// property; one whose curve draws none is named all the same.
    #[test]
    fn under_less_motion_a_still_part_names_only_an_undrawable_curve() {
        use native_theme::{FadeDrawn, FlagFade, IconPatch, IconStated, SplitterRule};
        let reduced = |patch: ThemePatch| {
            let context = ThemeContext::light().with_motion(MotionPreference::Reduced);
            Theme::preset(Preset::KdeBreeze)
                .with_patch(patch)
                .resolve(&context)
        };
        let handle = |p: PartPatch| ThemePatch::new().splitter(SplitterRule::new().handle(p));
        let chevron = |timing| {
            let fade = FlagFade::new(
                WidgetState::HOVER,
                WidgetState::NONE,
                IconStated::COLOR,
                FadeDrawn::Both,
                hundred_ms(timing),
            );
            let icon = IconPatch::new().fades(Some([fade].into()));
            ThemePatch::new().combo_box(ComboBoxRule::new().chevron(icon))
        };
        let moving = |timing| handle(PartPatch::new().transition(Some(hundred_ms(timing))));
        let fading = |timing| handle(fill_fade(hundred_ms(timing)));
        let transition = Unmapped("splitter.handle(NONE).transition");
        let fades = Unmapped("splitter.handle(NONE).fades");
        let icon = Unmapped("combo_box.chevron(NONE).fades");
        assert!(!transitions_unmapped(&reduced(moving(Timing::Linear))).contains(&transition));
        assert!(!fades_unmapped(&reduced(fading(Timing::Linear))).contains(&fades));
        assert!(!fades_unmapped(&reduced(chevron(Timing::Linear))).contains(&icon));
        let broken = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
        assert!(transitions_unmapped(&reduced(moving(broken))).contains(&transition));
        assert!(fades_unmapped(&reduced(fading(broken))).contains(&fades));
        assert!(fades_unmapped(&reduced(chevron(broken))).contains(&icon));
        // The same under full motion are named.
        assert!(transitions_unmapped(&patched(moving(Timing::Linear))).contains(&transition));
        assert!(fades_unmapped(&patched(fading(Timing::Linear))).contains(&fades));
        assert!(fades_unmapped(&patched(chevron(Timing::Linear))).contains(&icon));
    }

    /// So does a part drawn with motion: under less motion a fade of a
    /// property it does not mix (a field's corners) is not named, one whose
    /// curve draws none is.
    #[test]
    fn under_less_motion_an_unmixed_property_is_no_gap() {
        use native_theme::{FadeDrawn, FlagFade, InputRule, PartStated};
        let corners = |timing| {
            let fade = FlagFade::new(
                WidgetState::HOVER,
                WidgetState::NONE,
                PartStated::CORNERS,
                FadeDrawn::Both,
                hundred_ms(timing),
            );
            let field = PartPatch::new().fades(Some([fade].into()));
            ThemePatch::new().input(InputRule::new().field(field))
        };
        let at = |motion, patch| {
            let context = ThemeContext::light().with_motion(motion);
            let r = Theme::preset(Preset::KdeBreeze)
                .with_patch(patch)
                .resolve(&context);
            fades_unmapped(&r).contains(&Unmapped("input.field(NONE).fades"))
        };
        let broken = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
        for motion in [MotionPreference::Reduced, MotionPreference::None] {
            assert!(!at(motion, corners(Timing::Linear)), "{motion:?}");
            assert!(at(motion, corners(broken)), "{motion:?}");
        }
        assert!(at(MotionPreference::Full, corners(Timing::Linear)));
    }

    /// Every fade the presets state is drawn; one that no curve draws, one
    /// that names what its part does not mix and one of a part drawn by its
    /// transition alone are named, and one of a property its part mixes is
    /// not.
    #[test]
    fn a_fade_that_is_not_drawn_is_named() {
        use native_theme::{
            FadeDrawn, FlagFade, IconStated, InputRule, PartStated, SliderRule, ThemePatch,
        };
        for preset in Preset::ALL {
            for context in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Theme::preset(*preset).resolve(&context);
                assert_eq!(fades_unmapped(&r), [], "{preset:?}");
            }
        }
        fn on_hover<P>(properties: P, timing: Timing) -> FlagFade<P> {
            let transition = Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing,
            };
            FlagFade::new(
                WidgetState::HOVER,
                WidgetState::NONE,
                properties,
                FadeDrawn::Both,
                transition,
            )
        }
        let fade = on_hover::<PartStated>;
        let patch = |fade: FlagFade| PartPatch::new().fades(Some([fade].into()));
        let r = patched(
            ThemePatch::new()
                .widget_rules(WidgetPatchMap::new().popover(
                    PopoverPatch::new().panel(patch(fade(PartStated::OPACITY, Timing::Linear))),
                ))
                .input(
                    InputRule::new()
                        .field(patch(fade(PartStated::CORNERS, Timing::Linear)))
                        .step_arrow(
                            native_theme::IconPatch::new()
                                .fades(Some([on_hover(IconStated::SIZE, Timing::Linear)].into())),
                        ),
                )
                .text_area(
                    InputRule::new().field(patch(fade(PartStated::PADDING_LEFT, Timing::Linear))),
                )
                .slider(SliderRule::new().thumb(patch(fade(PartStated::FILL, Timing::Steps(0)))))
                .checkbox(
                    CheckboxRule::new()
                        .indicator(patch(fade(PartStated::FOCUS, Timing::Linear)))
                        .container(patch(fade(PartStated::FOCUS, Timing::Linear))),
                )
                .switch(SwitchRule::new().thumb(patch(fade(PartStated::FILL, Timing::Linear)))),
        );
        let mut named = fades_unmapped(&r);
        named.sort_by_key(|unmapped| unmapped.0);
        assert_eq!(
            named,
            [
                "input.field(NONE).fades",
                "input.step_arrow(NONE).fades",
                "popover.panel.fades",
                "slider.thumb(NONE).fades",
                "switch.thumb.fades",
                "text_area.field(NONE).fades",
            ]
            .map(Unmapped)
        );
        let moved = breeze_still()
            .into_iter()
            .chain(["slider.thumb(NONE).fades"])
            .map(Unmapped)
            .collect();
        assert_eq!(sorted(transitions_unmapped(&r)), sorted(moved));
    }
}
