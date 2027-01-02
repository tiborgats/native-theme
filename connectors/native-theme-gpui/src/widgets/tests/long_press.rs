//! A mouse button held on a control however long and released inside it
//! clicks once (kde-more.md K759, gnome-rows.md GN-24, macos-rows.md
//! F2I-6.1): gpui's click has no time limit, so `timings.long_press_clicks`
//! needs no rule of this crate.

use std::time::Duration;

use gpui::MouseButton;

use super::*;

/// How long the button is held, as K759's holds, in ms.
const HOLDS: [u64; 4] = [100, 1_000, 3_000, 10_000];

/// Released inside it is one click at every hold, and outside none, where
/// the theme states `timings.long_press_clicks` and where it does not. A
/// limit that came with an engine's release would read 0 at the longest
/// holds.
#[gpui::test]
fn a_press_held_however_long_clicks_once(base: &mut TestAppContext) {
    for stated in [Some(true), None] {
        for ms in HOLDS {
            for inside in [true, false] {
                let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
                r.timings.long_press_clicks = stated;
                let clicks = Rc::new(Cell::new((0, 0)));
                let count = clicks.clone();
                let build: Build = Box::new(move |_, _| {
                    let (pushed, checked) = (count.clone(), count.clone());
                    div()
                        .child(div().debug_selector(|| "push".into()).child(
                            Button::new("go").label("Go").on_click(move |_, _, _| {
                                let (a, b) = pushed.get();
                                pushed.set((a + 1, b));
                            }),
                        ))
                        .child(
                            div().debug_selector(|| "check".into()).child(
                                Checkbox::new("wrap")
                                    .label("Wrap")
                                    .on_change(move |_, _, _| {
                                        let (a, b) = checked.get();
                                        checked.set((a, b + 1));
                                    }),
                            ),
                        )
                        .into_any_element()
                });
                let mut app = base.new_app();
                let cx = window_with_preset_resolved(&mut app, &r, build);
                for selector in ["push", "check"] {
                    let b = bounds(cx, selector);
                    let at = gpui::point(b.left() + px(8.), b.center().y);
                    cx.simulate_mouse_move(at, None, Modifiers::default());
                    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
                    cx.executor().advance_clock(Duration::from_millis(ms));
                    cx.run_until_parked();
                    redraw(cx);
                    let up = if inside {
                        at
                    } else {
                        let away = gpui::point(b.right() + px(100.), b.bottom() + px(100.));
                        cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
                        away
                    };
                    cx.simulate_mouse_up(up, MouseButton::Left, Modifiers::default());
                    cx.run_until_parked();
                }
                let once = usize::from(inside);
                assert_eq!(
                    clicks.get(),
                    (once, once),
                    "{stated:?}: held {ms} ms, released inside: {inside}"
                );
            }
        }
    }
}
