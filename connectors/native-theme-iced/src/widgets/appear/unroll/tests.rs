use iced_core::time::Duration;
use iced_core::{Point, Size};
use native_theme::{MotionPreference, Preset, Theme, ThemeContext, Timing, Transition};

use super::*;

/// 100 wide and 200 high, its top at 50.
const PANEL: Rectangle = Rectangle {
    x: 10.0,
    y: 50.0,
    width: 100.0,
    height: 200.0,
};

fn linear(duration_ms: u32) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    }
}

/// kde-breeze for `motion`, its list coming from half its height in 200 ms
/// and going to 0.85 cut off in 100, its menu sliding out of half in 200,
/// nothing else of them in motion.
fn unrolling(motion: MotionPreference) -> ResolvedTheme {
    let context = ThemeContext::light().with_motion(motion);
    let mut r = Theme::preset(Preset::KdeBreeze).resolve(&context);
    r.combo_box.list_exit_transition = None;
    r.combo_box.list_unroll = Some(PanelUnroll::new(0.5, false, linear(200)));
    r.combo_box.list_exit_unroll = Some(PanelUnroll::new(0.85, false, linear(100)));
    r.menu.unroll = Some(PanelUnroll::new(0.5, true, linear(200)));
    r
}

/// A panel with a quarter cut off shows the other three, 150 of its 200, and
/// is not moved where it stands still, its far end lacking; where it slides
/// its opening edge lacks, as it stands a quarter back. Without the edge's
/// side the one opened upward would be cut at its opener.
#[test]
fn a_cut_shows_the_part_it_leaves() {
    for (moves, down, y, moved) in [
        (false, true, 50.0, 0.0),
        (false, false, 100.0, 0.0),
        (true, true, 50.0, -50.0),
        (true, false, 100.0, 50.0),
    ] {
        let cut = Cut {
            hidden: 0.25,
            down,
            moves,
        };
        let shown = Rectangle {
            y,
            height: 150.0,
            ..PANEL
        };
        assert_eq!(cut.shown(PANEL, PANEL), shown, "moves {moves}, down {down}");
        assert_eq!(cut.moved(PANEL), Vector::new(0.0, moved));
        let seen = cut.seen(PANEL, PANEL, Vector::ZERO);
        assert_eq!((seen.y, seen.height), (y - moved, 150.0));
    }
}

/// A list comes with half its height cut off, a quarter half way and none at
/// the end, and goes by its exit's cut alone, whole in its opacity, until
/// that has run. Without the unrolling it would be whole at once and gone in
/// the frame that closes it.
#[test]
fn a_list_unrolls_and_rolls_up() {
    let comings = Comings::list(&unrolling(MotionPreference::Full));
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut appear = Appear::default();
    let near = |got: Option<f32>, want: f32| got.is_some_and(|got| (got - want).abs() < 1e-4);
    assert!(near(appear.hidden(true, &comings), 0.5), "before a frame");
    for (ms, want) in [(0, 0.5), (100, 0.25), (200, 0.0)] {
        assert_eq!(appear.frame(true, &comings, at(ms)), ms < 200);
        assert!(near(appear.hidden(true, &comings), want), "{ms} ms in");
    }
    let hidden = appear.hidden(true, &comings);
    assert_eq!(comings.cut(true, hidden, true), None, "whole at the end");

    for (ms, want) in [(1000, 0.0), (1050, 0.425)] {
        assert!(appear.is_shown(false, &comings));
        assert!(appear.frame(false, &comings, at(ms)));
        assert!(near(appear.hidden(false, &comings), want), "{ms}");
        assert_eq!(appear.opacity(false, &comings), 1.0);
    }
    assert!(!appear.frame(false, &comings, at(1100)));
    assert!(!appear.is_shown(false, &comings), "gone at the end");

    assert!(appear.frame(true, &comings, at(2000)));
    assert!(near(appear.hidden(true, &comings), 0.5), "opened anew");
}

/// For a user who asks for less motion, and in a theme that states no
/// unrolling, the whole panel shows at once.
#[test]
fn less_motion_shows_the_whole_panel() {
    let still = unrolling(MotionPreference::Reduced);
    let unstated = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for r in [still, unstated] {
        for comings in [Comings::list(&r)].into_iter().chain(Comings::menus(&r)) {
            assert_eq!(comings.unrolls, [None; 2]);
            assert_eq!(Appear::default().hidden(true, &comings), None);
        }
    }
}

/// A submenu unrolls as its menu where the theme states none of its own, and
/// a menu that opens in the place of another begins anew. Told by the depth
/// alone, the second would stand where the first had come to.
#[test]
fn each_menu_unrolls_for_itself() {
    let mut r = unrolling(MotionPreference::Full);
    let [menu, submenu] = Comings::menus(&r);
    assert!(menu.unrolls == submenu.unrolls && menu.unrolls != [None; 2]);
    r.menu.submenu_unroll = Some(PanelUnroll::new(0.75, true, linear(200)));
    let comings = Comings::menus(&r);

    let opening = |of: usize| Some(Opening { of, down: true });
    let hidden = |cuts: Vec<Option<Cut>>| -> Vec<Option<f32>> {
        (cuts.into_iter())
            .map(|cut| cut.map(|cut| cut.hidden))
            .collect()
    };
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut unrolls = Unrolls::default();
    let first = [opening(0)];
    assert!(unrolls.frame(&first, &comings, at(0)));
    assert_eq!(hidden(unrolls.cuts(&first, &comings)), [Some(0.5)]);
    assert!(!unrolls.frame(&first, &comings, at(200)));
    assert_eq!(hidden(unrolls.cuts(&first, &comings)), [None]);

    let both = [opening(0), opening(3)];
    assert_eq!(
        hidden(unrolls.cuts(&both, &comings)),
        [None, Some(0.75)],
        "before a frame"
    );
    let _ = unrolls.frame(&both, &comings, at(300));
    assert!(!unrolls.frame(&both, &comings, at(500)));
    let other = [opening(0), opening(4)];
    assert!(unrolls.frame(&other, &comings, at(600)));
    assert_eq!(
        hidden(unrolls.cuts(&other, &comings)),
        [None, Some(0.75)],
        "another row's"
    );
}

/// A submenu of a submenu goes with the one it opened from, though the one
/// open in its place has a row at the same index. Told by its own row alone,
/// it would count as the one still open.
#[test]
fn a_submenu_goes_with_its_menu() {
    let r = unrolling(MotionPreference::Full);
    let comings = Comings::menus(&r);
    let opening = |of: usize| Some(Opening { of, down: true });
    let mut unrolls = Unrolls::default();
    let _ = unrolls.frame(
        &[opening(0), opening(1), opening(2)],
        &comings,
        Instant::now(),
    );
    let closed = unrolls.closed(&[opening(0), opening(3), opening(2)]);
    let depths: Vec<usize> = closed.iter().map(|(depth, _)| *depth).collect();
    assert_eq!(depths, [1, 2]);
}

/// A submenu laid level with its row opened downward, one whose foot is level
/// with the row's upward.
#[test]
fn a_submenu_opens_from_its_rows_level() {
    let rows = [100.0, 120.0].map(|y| Rectangle::new(Point::new(0.0, y), Size::new(50.0, 20.0)));
    let menu = |y: f32| Rectangle::new(Point::new(50.0, y), Size::new(50.0, 75.0));
    assert!(opens_down(menu(120.0), rows.into_iter()));
    assert!(!opens_down(menu(65.0), rows.into_iter()));
}
