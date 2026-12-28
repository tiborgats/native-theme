//! How a panel over the window comes and goes: [`Appear`], its opacity,
//! running from nothing to whole by its entrance and back by its exit
//! (kde-more.md K59, K60, K62), [`transitions_unmapped`], the
//! transitions of a theme no curve draws, and [`fades_unmapped`], the fades
//! the widgets do not draw as stated.

use iced_core::time::Instant;
use iced_core::window;
use iced_core::{Event, Shell};
use native_theme::{
    DialogEntranceStyle, IconStyle, Orientation, PartStyle, ResolvedTheme, WidgetState,
};

use super::checkbox::Control;
use super::table::table_query;
use crate::Unmapped;
use crate::fade::{Fade, Motion};

/// The motions a panel comes and goes by, at once where `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Comings {
    pub(crate) enter: Option<Motion>,
    pub(crate) exit: Option<Motion>,
}

impl Comings {
    /// The popover's: its panel's transition ([`Motion::of_part`]) and
    /// `popover.exit_transition`.
    pub(crate) fn popover(r: &ResolvedTheme) -> Self {
        let p = &r.popover;
        Self {
            enter: Motion::of_part(
                r,
                &p.panel,
                ("popover.panel.transition", "popover.panel.fades"),
            ),
            exit: Motion::of(r, p.exit_transition, "popover.exit_transition"),
        }
    }

    /// The tooltip's: its panel's transition ([`Motion::of_part`]) and
    /// `tooltip.exit_transition`.
    pub(crate) fn tooltip(r: &ResolvedTheme) -> Self {
        let t = &r.tooltip;
        Self {
            enter: Motion::of_part(
                r,
                &t.panel,
                ("tooltip.panel.transition", "tooltip.panel.fades"),
            ),
            exit: Motion::of(r, t.exit_transition, "tooltip.exit_transition"),
        }
    }

    /// The drop-down list's: `combo_box.list(NONE)`'s transition, or
    /// `menu.panel(NONE)`'s where the theme states no list, as its panel is
    /// then the menu's ([`Motion::of_part`]), and
    /// `combo_box.list_exit_transition`.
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
        Self {
            enter,
            exit: Motion::of(r, exit, "combo_box.list_exit_transition"),
        }
    }

    /// The dialog's: `dialog.entrance_transition` and
    /// `dialog.exit_transition`, at once where the theme states no entrance
    /// or the one without motion.
    pub(crate) fn dialog(r: &ResolvedTheme) -> Self {
        let d = &r.dialog;
        match d.entrance {
            None | Some(DialogEntranceStyle::None) => Self::default(),
            Some(_) => Self {
                enter: Motion::of(r, d.entrance_transition, "dialog.entrance_transition"),
                exit: Motion::of(r, d.exit_transition, "dialog.exit_transition"),
            },
        }
    }

    /// The motion towards open or towards gone.
    fn towards(&self, open: bool) -> Option<Motion> {
        if open { self.enter } else { self.exit }
    }
}

/// The index of the overlay of a panel that is `open` or on its way out:
/// iced's own for an overlay, and one below it, so that a leaving panel is
/// drawn under one that has opened meanwhile.
pub(crate) fn overlay_index(open: bool) -> f32 {
    if open { 1.0 } else { 0.0 }
}

/// A panel's opacity on its way in or out, kept in a widget's tree. The
/// widget says at each call whether the panel is open; the clock of a
/// change starts at the first frame that shows it. A change of direction
/// sets off from the opacity last shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Appear(Option<Run>);

/// The opacity's way since a frame took the last change.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    fade: Fade<f32>,
    /// Whether it runs towards open.
    open: bool,
    /// The last frame.
    at: Instant,
}

impl Run {
    fn opacity(&self) -> f32 {
        self.fade.look(self.at).clamp(0.0, 1.0)
    }
}

impl Appear {
    /// The frame at `now` (a `RedrawRequested`'s instant) of a panel that is
    /// `open` or not: whether another frame follows.
    pub(crate) fn frame(&mut self, open: bool, comings: &Comings, now: Instant) -> bool {
        let run = self.0.get_or_insert_with(|| Run {
            fade: Fade::new(0.0, now),
            open: false,
            at: now,
        });
        if run.open != open {
            run.fade = Fade::new(run.opacity(), now);
            run.open = open;
        }
        let end = if open { 1.0 } else { 0.0 };
        run.fade.go(end, comings.towards(open), now);
        run.at = now;
        run.fade.is_running(now)
    }

    /// The frame `event` is, if it is one, of a panel that is `open` or
    /// not: asks `shell` for the next while the opacity changes, and for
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
    /// change to a side that is reached at once, that side's.
    pub(crate) fn opacity(&self, open: bool, comings: &Comings) -> f32 {
        match &self.0 {
            Some(run) if run.open == open || comings.towards(open).is_some() => run.opacity(),
            None if comings.towards(open).is_some() => 0.0,
            _ if open => 1.0,
            _ => 0.0,
        }
    }

    /// Whether a panel that is `open` or not is there: open, or on its way
    /// out.
    pub(crate) fn is_shown(&self, open: bool, comings: &Comings) -> bool {
        open || self.0.as_ref().is_some_and(|run| {
            if run.open {
                comings.exit.is_some() && run.opacity() > 0.0
            } else {
                run.fade.is_running(run.at)
            }
        })
    }
}

/// The homes of the transitions and fades of `r` the widgets do not draw,
/// each once: one whose timing's parameters draw no curve (a
/// `Timing::CubicBezier` whose `x1` or `x2` lies outside 0 to 1, a
/// `Timing::Spring` without a positive mass and stiffness or with a
/// negative damping, or a timing this version does not know), and, of a
/// part the widgets draw without motion that states no fades, a
/// `transition` of more than 0 ms in any state (a segmented control's
/// segment, a radio button's dot, a menu's panel and items, a list's rows
/// and highlight, …), and `menu.exit_transition`, as a menu comes and goes
/// at once, whatever motion `r` was resolved for. A part with one changes
/// at once and keeps the rest of its look. Under `kde-breeze`, but for
/// `MotionPreference::None`, for which it states each 0 ms long:
/// `segmented_control.segment(NONE).transition` (100 ms, kde-more.md K34),
/// `radio.dot(NONE).transition`, `menu.panel(NONE).transition` and
/// `menu.exit_transition`.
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
/// as [`transitions_unmapped`] names it too, or one that names a property
/// its part does not mix, such as its corners or its padding, and the list
/// of a part drawn by its `transition` alone, which draws none of it: the
/// popover's, the tooltip's and the drop-down list's panel, a switch's
/// thumb, a progress bar's fill. Every part and icon the widgets draw
/// without motion mixes nothing, so any fade of it that names a property
/// is named: a combo box's field, rows and arrow, a menu's panel, items,
/// separators and icons, a menu bar's bar and items, a segmented control's
/// segments, an expander's header and arrow, a list's and a table's rows,
/// highlight and focus frame, a radio button's dot, a splitter's handle, a
/// slider's and a scroll bar's groove, and every other part a widget draws
/// whose look no fade or transition changes, each asked at rest. Any other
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
    let _ = super::text_field::FieldFades::input(r);
    let _ = super::text_field::FieldFades::text_area(r);
    let _ = super::steps::step_arrow_fades(r);
    let _ = crate::mapping::switch_slide(r);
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
    for (home, icon) in STILL_ICONS {
        crate::fade::icon_drawn_at_once(r, &icon(r, WidgetState::NONE), home);
    }
    crate::fade::transition_not_drawn(r.menu.exit_transition, "menu.exit_transition");
}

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
/// widget draws whose look does not change by a fade or a transition.
const STILL_PARTS: [((&str, &str), Part); 37] = [
    (
        (
            "card.container(NONE).transition",
            "card.container(NONE).fades",
        ),
        |r, s| r.card.container(s),
    ),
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
        ("menu.panel(NONE).transition", "menu.panel(NONE).fades"),
        |r, s| r.menu.panel(s),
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
        ("radio.dot(NONE).transition", "radio.dot(NONE).fades"),
        |r, s| r.radio.dot(s),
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
        ("switch.track(NONE).transition", "switch.track(NONE).fades"),
        |r, s| r.switch.track(s),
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
    /// motion: the segment's (K34), the radio button's dot's, and the
    /// menu's panel's and exit.
    const BREEZE_STILL: [&str; 4] = [
        "menu.exit_transition",
        "menu.panel(NONE).transition",
        "radio.dot(NONE).transition",
        "segmented_control.segment(NONE).transition",
    ];

    /// `homes` sorted.
    fn sorted(mut homes: Vec<Unmapped>) -> Vec<Unmapped> {
        homes.sort_by_key(|unmapped| unmapped.0);
        homes
    }

    /// Each transition the crate draws by is named where no curve draws it;
    /// of kde-breeze's only those of what is drawn without motion are, under
    /// every motion it is resolved for.
    #[test]
    fn each_undrawn_transition_is_named() {
        let broken = |transition: &mut Option<Transition>| {
            if let Some(transition) = transition {
                transition.timing = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
            }
        };
        assert_eq!(transitions_unmapped(&kde(MotionPreference::None)), []);
        assert_eq!(
            sorted(transitions_unmapped(&kde(MotionPreference::Reduced))),
            BREEZE_STILL.map(Unmapped)
        );
        let mut r = kde(MotionPreference::Full);
        assert_eq!(sorted(transitions_unmapped(&r)), BREEZE_STILL.map(Unmapped));
        broken(&mut r.popover.panel.transition);
        broken(&mut r.popover.exit_transition);
        broken(&mut r.combo_box.list_exit_transition);
        broken(&mut r.spinner.fade);
        broken(&mut r.tooltip.panel.transition);
        broken(&mut r.tooltip.exit_transition);
        broken(&mut r.dialog.entrance_transition);
        broken(&mut r.dialog.exit_transition);
        let named = transitions_unmapped(&r);
        for home in [
            "popover.panel.transition",
            "popover.exit_transition",
            "combo_box.list_exit_transition",
            "spinner.fade",
            "tooltip.panel.transition",
            "tooltip.exit_transition",
            "dialog.entrance_transition",
            "dialog.exit_transition",
        ] {
            assert!(named.contains(&Unmapped(home)), "{home} in {named:?}");
        }
        assert_eq!(named.len(), 8 + BREEZE_STILL.len());
    }

    /// A part or an icon the widgets draw without motion names every fade
    /// it states that names a property, and, where it states none, its
    /// transition: a segment's fade, which keeps its K34 transition unread,
    /// the menu's panel's, drawn at once by the menu though the drop-down's
    /// list is kde-breeze's own, and the fades of a combo box's field and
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
        let moved = BREEZE_STILL
            .into_iter()
            .chain(["slider.thumb(NONE).fades"])
            .map(Unmapped)
            .collect();
        assert_eq!(sorted(transitions_unmapped(&r)), sorted(moved));
    }
}
