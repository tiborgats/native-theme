//! A tab and a segment drawn off the place they take (`tab.tab`'s and
//! `segmented_control.segment`'s `margin`).

use gpui::size;
use native_theme::{
    Color, Edges, Paint, PartPatch, SegmentedControlRule, Stroke, TabRule, ThemePatch,
};

use super::overlay::{fills, settle};
use super::*;
use crate::widgets::frame::off_place::drawn_box;

const CHOSEN: Color = Color::rgb(0.8, 0.0, 0.1);
const HOVERED: Color = Color::rgb(0.0, 0.5, 0.1);

/// `colour` as a part's fill and no line.
fn plain(colour: Color) -> PartPatch {
    PartPatch::new()
        .fill(Paint::Solid(colour))
        .stroke(Stroke::None)
}

/// How far the one box filled in `colour` lies inside `place`, from its
/// top, right, bottom and left side, to a hundredth.
fn inside(cx: &mut VisualTestContext, colour: Color, place: Bounds<Pixels>) -> Vec<[f32; 4]> {
    let colour = crate::hsla(colour);
    let whole = |v: Pixels| (f32::from(v) * 100.0).round() / 100.0;
    fills(cx)
        .into_iter()
        .filter(|(_, fill)| *fill == colour)
        .map(|(b, _)| {
            [
                whole(b.top() - place.top()),
                whole(place.right() - b.right()),
                whole(place.bottom() - b.bottom()),
                whole(b.left() - place.left()),
            ]
        })
        .collect()
}

/// A box of 100 by 30 at (10, 20), 1 inside its top and 2 inside its
/// bottom, 1 over its right side and 3 over its left, is 104 by 27 at
/// (7, 21); 60 inside both sides it is nothing wide.
#[test]
fn a_box_lies_off_its_place_by_its_margin() {
    let at = |x: f32, y: f32, w: f32, h: f32| Bounds {
        origin: point(px(x), px(y)),
        size: size(px(w), px(h)),
    };
    let place = at(10., 20., 100., 30.);
    assert_eq!(drawn_box(place, [1., -1., 2., -3.]), at(7., 21., 104., 27.));
    assert_eq!(drawn_box(place, [0., 60., 0., 60.]).size.width, px(0.));
}

/// The chosen tab's box reaches 1 over each side, the fill under the pointer
/// stands 2, 3, 4 and 5 inside the tab, and with either the tabs and their
/// labels stand as without. Without the reader both fills are on the tab.
#[gpui::test]
fn a_tabs_box_is_drawn_off_its_place(base: &mut TestAppContext) {
    for preset in [Preset::Windows11, Preset::Material3, Preset::Adwaita] {
        let mut stood = Vec::new();
        for stated in [false, true] {
            let margin = |top: f32, right: f32, bottom: f32, left: f32| {
                let margin = Edges {
                    top,
                    right,
                    bottom,
                    left,
                };
                if stated { margin } else { Edges::ZERO }
            };
            let mut r = preset_resolved(preset, &ThemeContext::light());
            r.apply_patch(
                &ThemePatch::new()
                    .tab(
                        TabRule::new()
                            .states(WidgetState::SELECTED)
                            .tab(plain(CHOSEN).margin(margin(0., -1., 0., -1.))),
                    )
                    .tab(
                        TabRule::new()
                            .states(WidgetState::HOVER)
                            .not_states(WidgetState::SELECTED)
                            .tab(plain(HOVERED).margin(margin(2., 3., 4., 5.))),
                    ),
            );
            let cx = window_with_preset_resolved(
                base,
                &r,
                Box::new(|_, _| {
                    // Wide enough for the three, windows-11's each at least
                    // 100: the strip's edge hides a tab from the pointer.
                    div()
                        .w(px(600.))
                        .child(
                            TabBar::new("t")
                                .child(Tab::new("One").debug_selector(|| "one".into()))
                                .child(Tab::new("Two").debug_selector(|| "two".into()))
                                .child(Tab::new("Three").debug_selector(|| "three".into()))
                                .selected_index(1),
                        )
                        .into_any_element()
                }),
            );
            cx.update(|_, cx| cx.set_reduce_motion(true));
            let (chosen, last) = (bounds(cx, "two"), bounds(cx, "three"));
            let bar = bounds(cx, "native-tab-bar");
            assert!(last.right() <= bar.right(), "{preset:?}: precondition");
            cx.simulate_mouse_move(last.center(), None, Modifiers::default());
            settle(cx);
            let of = |a: [f32; 4]| if stated { a } else { [0.; 4] };
            assert_eq!(
                inside(cx, CHOSEN, chosen),
                [of([0., -1., 0., -1.])],
                "{preset:?}: the chosen tab"
            );
            assert_eq!(
                inside(cx, HOVERED, last),
                [of([2., 3., 4., 5.])],
                "{preset:?}: under the pointer"
            );
            stood.push((
                chosen,
                last,
                bounds(cx, "two-label"),
                bounds(cx, "three-label"),
            ));
        }
        assert_eq!(stood[0], stood[1], "{preset:?}: nothing else moves");
    }
}

/// The chosen tab's box, reaching 1 over the hovered tab after it, is painted
/// after that one's fill, which lies on that tab's place. Painted in its
/// turn it would be before it, its last column covered. Read on official
/// GPUI, whose quads are in paint order.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn the_chosen_tab_is_painted_over_the_hovered_one_after_it(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let over = Edges {
        left: -1.,
        right: -1.,
        ..Edges::ZERO
    };
    r.apply_patch(
        &ThemePatch::new()
            .tab(
                TabRule::new()
                    .states(WidgetState::SELECTED)
                    .tab(plain(CHOSEN).margin(over)),
            )
            .tab(
                TabRule::new()
                    .states(WidgetState::HOVER)
                    .not_states(WidgetState::SELECTED)
                    .tab(plain(HOVERED).margin(Edges::ZERO)),
            ),
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            TabBar::new("t")
                .child(Tab::new("One"))
                .child(Tab::new("Two").debug_selector(|| "two".into()))
                .selected_index(0)
                .into_any_element()
        }),
    );
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let after = bounds(cx, "two").center();
    cx.simulate_mouse_move(after, None, Modifiers::default());
    settle(cx);
    let (chosen, hovered) = (crate::hsla(CHOSEN), crate::hsla(HOVERED));
    let painted: Vec<&str> = fills(cx)
        .into_iter()
        .filter_map(|(_, fill)| match fill {
            fill if fill == chosen => Some("chosen"),
            fill if fill == hovered => Some("hovered"),
            _ => None,
        })
        .collect();
    assert_eq!(painted, ["hovered", "chosen"]);
}

/// The curves at the feet of a chosen tab whose box reaches 1 over each
/// side, as windows-11's, meet that box's line, 1 further out than the
/// place's sides. Without the reader they stand at the place and part from
/// the line by 1.
#[gpui::test]
fn a_tabs_curves_meet_its_drawn_box(cx: &mut TestAppContext) {
    let over = Edges {
        left: -1.,
        right: -1.,
        ..Edges::ZERO
    };
    let (cx, look) = folder_window(
        cx,
        Some(4.),
        |r| {
            let chosen = TabRule::new().states(WidgetState::SELECTED);
            r.apply_patch(&ThemePatch::new().tab(chosen.tab(PartPatch::new().margin(over))));
        },
        Rc::new(RefCell::new(Vec::new())),
    );
    let Ok(look) = look else { return };
    let place = bounds(cx, "two");
    let drawn = Bounds {
        origin: point(place.left() - px(1.), place.top()),
        size: size(place.size.width + px(2.), place.size.height),
    };
    assert!(
        !selected_outline(cx, drawn, &look).is_empty(),
        "the line lies on the drawn box"
    );
    assert_flares_painted(cx, &tab_bar::flare_quads(drawn, &look), "over the sides");
}

/// The chosen segment's box stands 1 inside its place's top and bottom and
/// reaches 2 over its sides; the segments and the label stand as without.
/// Without the reader the fill is on the segment.
#[gpui::test]
fn a_segments_box_is_drawn_off_its_place(base: &mut TestAppContext) {
    let mut stood = Vec::new();
    for stated in [false, true] {
        let margin = if stated {
            Edges {
                top: 1.,
                right: -2.,
                bottom: 1.,
                left: -2.,
            }
        } else {
            Edges::ZERO
        };
        let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
        r.apply_patch(
            &ThemePatch::new().segmented_control(
                SegmentedControlRule::new()
                    .states(WidgetState::SELECTED)
                    .segment(plain(CHOSEN).margin(margin)),
            ),
        );
        let cx = window_with_preset_resolved(
            base,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .p(px(20.))
                    .child(
                        SegmentedControl::new("seg")
                            .segments(["One", "Two", "Three"].map(|label| {
                                Segment::new(label).debug_selector(move || format!("seg-{label}"))
                            }))
                            .selected(1),
                    )
                    .into_any_element()
            }),
        );
        settle(cx);
        let (chosen, after) = (bounds(cx, "seg-Two"), bounds(cx, "seg-Three"));
        let want = if stated { [1., -2., 1., -2.] } else { [0.; 4] };
        assert_eq!(inside(cx, CHOSEN, chosen), [want], "stated: {stated}");
        stood.push((chosen, after, bounds(cx, "native-segment-label-1")));
    }
    assert_eq!(stood[0], stood[1], "nothing else moves");
}
