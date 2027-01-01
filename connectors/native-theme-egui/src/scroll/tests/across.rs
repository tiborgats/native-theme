//! How wide a bar laid over the content, its groove and its handle are, and where the handle
//! lies, at rest and under the pointer.

use super::*;

/// A view of `preset` whose content goes on below it, or beside it where `horizontal`, its bar
/// shown by egui's own rule.
fn view_of(preset: Preset, horizontal: bool) -> (ResolvedTheme, View) {
    let mut r = Theme::preset(preset).resolve(&ThemeContext::light());
    r.scrollbar.reveal = None;
    let view = View {
        ctx: installed(&r),
        focused: true,
        content: if horizontal {
            vec2(600.0, 100.0)
        } else {
            vec2(100.0, 600.0)
        },
        id: egui::Id::NULL,
        offset: egui::Vec2::ZERO,
        pressed: false,
    };
    (r, view)
}

/// The groove and every box the handle is drawn with, `across` the bar: from and to, both from
/// the view's edge.
type Shown = ((f32, f32), Vec<(f32, f32)>);

/// The bar `ms` milliseconds in, after `events`.
fn shown(view: &mut View, horizontal: bool, ms: f64, events: Vec<Event>) -> Shown {
    let across = |rect: Rect| {
        if horizontal {
            (VIEW.bottom() - rect.bottom(), VIEW.bottom() - rect.top())
        } else {
            (VIEW.right() - rect.right(), VIEW.right() - rect.left())
        }
    };
    view.pass(ms, events);
    let shapes = view.pass(ms, vec![]);
    shapes
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(groove), Shape::Vec(handle)) => {
                let boxes = handle.iter().filter_map(|shape| match shape {
                    Shape::Rect(rect) => Some(across(rect.rect)),
                    Shape::Path(path) => Some(across(path_box(path).rect)),
                    _ => None,
                });
                Some((across(groove.rect), boxes.collect()))
            }
            _ => None,
        })
        .expect("a bar over the content")
}

/// The bar a second after the pointer went to `pos`.
fn settled(view: &mut View, horizontal: bool, ms: f64, pos: Pos2) -> Shown {
    view.pass(ms, to(pos));
    for n in 1..10 {
        view.pass(ms + 100.0 * f64::from(n), vec![]);
    }
    shown(view, horizontal, ms + 1000.0, vec![])
}

/// A point on the bar near the start of its handle, `from_edge` from the view's edge.
fn on_bar(horizontal: bool, from_edge: f32) -> Pos2 {
    if horizontal {
        pos2(VIEW.left() + 24.0, VIEW.bottom() - from_edge)
    } else {
        pos2(VIEW.right() - from_edge, VIEW.top() + 24.0)
    }
}

fn close(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

/// A box moved to whole pixels, as `box_shape` lays the handle: its width stays, its place is
/// within half a pixel.
fn laid(boxes: &[(f32, f32)], want: (f32, f32)) -> bool {
    boxes.iter().any(|drawn| {
        ((drawn.1 - drawn.0) - (want.1 - want.0)).abs() < 0.01 && (drawn.0 - want.0).abs() <= 0.51
    })
}

/// The groove and the handle of every preset whose bars lie over the content, in both
/// directions: as wide as the theme states at rest and under the pointer, and where its
/// platform has them: adwaita's handle 3 in the middle of 11 and 8 in the middle of 24 on a
/// trough of 8 (gnome-rows.md GN-84.19), windows-11's 2 and 6, both 3 from the edge. Without the
/// code the handle under the pointer is as wide as the whole bar, and at the edge in both.
#[test]
fn a_floating_bar_is_as_wide_as_the_theme_states_at_rest_and_under_the_pointer() {
    let mut seen = Vec::new();
    for &preset in Preset::ALL {
        for horizontal in [false, true] {
            let (r, mut view) = view_of(preset, horizontal);
            if !r.scrollbar.overlay_mode {
                continue;
            }
            let (orientation, axis) = if horizontal {
                (Orientation::Horizontal, 1)
            } else {
                (Orientation::Vertical, 0)
            };
            let widths = |state: S| {
                let query = StyleQuery::new(state).orientation(orientation);
                let bar = r.scrollbar.track(query).min_size[axis].expect("a bar's width");
                let handle = r.scrollbar.thumb(query).min_size[axis].expect("a handle's");
                (bar, handle)
            };
            let (rest, wide) = (widths(S::NONE), widths(S::HOVER | S::HOVER_WITHIN));
            let wide_from = 0.5 * (wide.0 - wide.1);
            let rest_from = if rest.0 == wide.0 {
                wide_from
            } else {
                0.5 * (rest.0 - rest.1)
            };
            let groove = |bar: f32| {
                let painted = r
                    .scrollbar
                    .track_painted_width
                    .map_or(bar, |width| width.min(bar));
                (0.5 * (bar - painted), 0.5 * (bar + painted))
            };
            let at = format!("{preset:?}, horizontal {horizontal}");

            let (track, handle) = settled(&mut view, horizontal, 0.0, VIEW.center());
            let want = (rest_from, rest_from + rest.1);
            assert!(close(track, groove(rest.0)), "{at}, at rest: {track:?}");
            assert!(laid(&handle, want), "{at}, at rest: {handle:?}, {want:?}");

            // onto the bar, then along with its handle
            settled(&mut view, horizontal, 2000.0, on_bar(horizontal, 5.0));
            let on = on_bar(horizontal, wide_from + 0.5 * wide.1);
            let (track, handle) = settled(&mut view, horizontal, 4000.0, on);
            let want = (wide_from, wide_from + wide.1);
            assert!(close(track, groove(wide.0)), "{at}, pointed: {track:?}");
            assert!(laid(&handle, want), "{at}, pointed: {handle:?}, {want:?}");

            // and back
            let (_, handle) = settled(&mut view, horizontal, 6000.0, VIEW.center());
            let want = (rest_from, rest_from + rest.1);
            assert!(laid(&handle, want), "{at}, left: {handle:?}, {want:?}");

            if !horizontal {
                match preset {
                    Preset::Adwaita => {
                        assert_eq!((rest_from, rest.1), (4.0, 3.0));
                        assert_eq!((wide_from, wide.1), (8.0, 8.0));
                        assert_eq!(groove(wide.0), (8.0, 16.0));
                    }
                    Preset::Windows11 => {
                        assert_eq!((rest_from, rest.1), (3.0, 2.0));
                        assert_eq!((wide_from, wide.1), (3.0, 6.0));
                    }
                    _ => {}
                }
                seen.push(preset);
            }
        }
    }
    assert!(seen.contains(&Preset::Adwaita) && seen.contains(&Preset::Windows11));
}

/// The bar widens over the time the theme states for its handle, adwaita's 200 ms: between its
/// two widths on the way, and there at its end. Without the code the widths change at once.
#[test]
fn a_floating_bar_widens_over_the_stated_time() {
    let (r, mut view) = view_of(Preset::Adwaita, false);
    let query = StyleQuery::new(S::HOVER_WITHIN).orientation(Orientation::Vertical);
    let transition = r.scrollbar.thumb(query).transition.expect("a transition");
    assert_eq!((transition.duration_ms, transition.delay_ms), (200, 0));
    settled(&mut view, false, 0.0, VIEW.center());
    let bar_at = |((from, to), _): Shown| from + to;
    // the trough is as wide at rest as under the pointer, in the middle of the bar
    let start = bar_at(shown(&mut view, false, 2000.0, to(on_bar(false, 5.0))));
    assert_eq!(start, 11.0);
    let mut last = start;
    for ms in [2060.0, 2120.0, 2180.0] {
        let now = bar_at(shown(&mut view, false, ms, vec![]));
        assert!(now > last && now < 24.0, "{now} after {last} at {ms}");
        last = now;
    }
    let end = bar_at(shown(&mut view, false, 2220.0, vec![]));
    assert!((end - 24.0).abs() < 0.01, "{end}");
}
