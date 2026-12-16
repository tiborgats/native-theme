//! How a panel over the window comes and goes: [`Appear`], its opacity,
//! running from nothing to whole by its entrance and back by its exit
//! (kde-more.md K59, K60, K62), and [`transitions_unmapped`], the
//! transitions of a theme no curve draws.

use iced_core::time::Instant;
use iced_core::window;
use iced_core::{Event, Shell};
use native_theme::{DialogEntranceStyle, Orientation, ResolvedTheme, Transition, WidgetState};

use super::checkbox::Control;
use crate::Unmapped;
use crate::fade::{Fade, Motion};

/// The motions a panel comes and goes by, at once where `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Comings {
    pub(crate) enter: Option<Motion>,
    pub(crate) exit: Option<Motion>,
}

impl Comings {
    /// The motions of an entrance and an exit, each with its home
    /// ([`Motion::of`]).
    pub(crate) fn of(
        r: &ResolvedTheme,
        (enter, enter_home): (Option<Transition>, &'static str),
        (exit, exit_home): (Option<Transition>, &'static str),
    ) -> Self {
        Self {
            enter: Motion::of(r, enter, enter_home),
            exit: Motion::of(r, exit, exit_home),
        }
    }

    /// The popover's: its panel's transition and `popover.exit_transition`.
    pub(crate) fn popover(r: &ResolvedTheme) -> Self {
        Self::of(
            r,
            (r.popover.panel.transition, "popover.panel.transition"),
            (r.popover.exit_transition, "popover.exit_transition"),
        )
    }

    /// The tooltip's: its panel's transition and `tooltip.exit_transition`.
    pub(crate) fn tooltip(r: &ResolvedTheme) -> Self {
        Self::of(
            r,
            (r.tooltip.panel.transition, "tooltip.panel.transition"),
            (r.tooltip.exit_transition, "tooltip.exit_transition"),
        )
    }

    /// The drop-down list's: `combo_box.list(NONE)`'s transition, or
    /// `menu.panel(NONE)`'s where the theme states no list, as its panel is
    /// then the menu's, and `combo_box.list_exit_transition`.
    pub(crate) fn list(r: &ResolvedTheme) -> Self {
        let list = r.combo_box.list(WidgetState::NONE);
        let enter = if list.stated.is_empty() {
            let panel = r.menu.panel(WidgetState::NONE);
            (panel.transition, "menu.panel(NONE).transition")
        } else {
            (list.transition, "combo_box.list(NONE).transition")
        };
        Self::of(
            r,
            enter,
            (
                r.combo_box.list_exit_transition,
                "combo_box.list_exit_transition",
            ),
        )
    }

    /// The dialog's: `dialog.entrance_transition` and
    /// `dialog.exit_transition`, at once where the theme states no entrance
    /// or the one without motion.
    pub(crate) fn dialog(r: &ResolvedTheme) -> Self {
        let d = &r.dialog;
        match d.entrance {
            None | Some(DialogEntranceStyle::None) => Self::default(),
            Some(_) => Self::of(
                r,
                (d.entrance_transition, "dialog.entrance_transition"),
                (d.exit_transition, "dialog.exit_transition"),
            ),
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

/// The homes of the transitions and fades of `r` whose timing's parameters
/// draw no curve, each once: a `Timing::CubicBezier` whose `x1` or `x2`
/// lies outside 0 to 1, a `Timing::Spring` without a positive mass and
/// stiffness or with a negative damping, or a timing this version does not
/// know. A part with one changes at once and keeps the rest of its look.
///
/// Requires the `widgets` feature (on by default).
#[must_use]
pub fn transitions_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let homes = crate::fade::undrawn(|| {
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
        #[cfg(feature = "iced_aw")]
        let _ = super::mark::step_arrow_fades(r);
        let _ = crate::mapping::switch_slide(r);
        let _ = Motion::of(r, r.spinner.fade, "spinner.fade");
        let _ = Comings::popover(r);
        let _ = Comings::tooltip(r);
        let _ = Comings::dialog(r);
    });
    homes.into_iter().map(Unmapped).collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use native_theme::{MotionPreference, Preset, Theme, ThemeContext, Timing};

    use super::*;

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

    /// Each transition the crate draws by is named where no curve draws it,
    /// and none of a preset's is.
    #[test]
    fn each_undrawn_transition_is_named() {
        let broken = |transition: &mut Option<Transition>| {
            if let Some(transition) = transition {
                transition.timing = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
            }
        };
        let mut r = kde(MotionPreference::Full);
        assert_eq!(transitions_unmapped(&r), []);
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
        assert_eq!(named.len(), 8);
    }
}
