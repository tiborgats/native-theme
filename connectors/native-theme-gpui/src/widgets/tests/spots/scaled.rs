//! The parts of [`super`] at a fractional scale, and a disabled dot.

use super::*;

/// The sizes of the boxes filled with [`INK`], in device pixels of `scale`.
fn device_sizes(cx: &mut VisualTestContext, scale: f32) -> Vec<[f32; 2]> {
    ink_boxes(cx)
        .into_iter()
        .map(|[_, _, width, height]| [width, height].map(|side| side * scale))
        .collect()
}

/// At 1.25, 1.5 and 1.75 a slider's dot, the line under a segment, the bar
/// beside a row and a tab's separator are each as many device pixels wide
/// wherever the window puts them. Each of their edges rounded on its own,
/// some were a pixel wider than others.
#[gpui::test]
fn a_spot_is_as_wide_at_every_place_and_scale(cx: &mut TestAppContext) {
    let at = WidgetState::SELECTED;
    let hidden = ThemePatch::new().tab(TabRule::new().states(at).separator(clear()));
    let r = patched(
        windows(),
        [
            ThemePatch::new()
                .slider(SliderRule::new().thumb_dot(inked(Some(11.0), Some(11.0))))
                .tab(TabRule::new().separator(inked(Some(1.0), None))),
            ThemePatch::new()
                .segmented_control(
                    SegmentedControlRule::new()
                        .states(at)
                        .indicator(inked(Some(17.0), Some(3.0))),
                )
                .list(
                    ListRule::new()
                        .states(at)
                        .selection_indicator(inked(Some(3.0), Some(15.0))),
                ),
            hidden,
        ],
    );
    // By scale: the dot's side, the line's and the bar's two and the
    // separator's width.
    let wanted = [
        (1.25, 14.0, [21.0, 4.0], [4.0, 19.0], 1.0),
        (1.5, 16.0, [25.0, 4.0], [4.0, 22.0], 1.0),
        (1.75, 19.0, [30.0, 5.0], [5.0, 26.0], 2.0),
    ];
    for (scale, dot, line, bar, separator) in wanted {
        for step in 0..6_u8 {
            let aside = px(10.0 + f32::from(step) * 0.37);
            let mut app = cx.clone();
            let state = app.new(|_| SliderState::new().default_value(50.));
            let cx = shown(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    div()
                        .pl(aside)
                        .pt(aside)
                        .flex()
                        .flex_col()
                        .child(Slider::new(&state).w(px(140.)))
                        .child(
                            SegmentedControl::new("s")
                                .segments(["one", "two", "three"].map(Segment::new))
                                .selected(1),
                        )
                        .child(ListRow::new("row").child("Row").selected(true))
                        .child(
                            TabBar::new("t")
                                .w(px(390.))
                                .children(["a", "b", "c", "d"].map(Tab::new))
                                .selected_index(1),
                        )
                        .into_any_element()
                }),
            );
            cx.simulate_scale_factor_change(scale);
            repaint(cx);
            let sizes = device_sizes(cx, scale);
            let what = format!("x {scale}, {aside:?} aside: {sizes:?}");
            let same = |a: f32, b: f32| (a - b).abs() < 0.01;
            for [width, height] in [[dot, dot], line, bar] {
                let found = sizes
                    .iter()
                    .filter(|[w, h]| same(*w, width) && same(*h, height));
                assert_eq!(found.count(), 1, "one {width} by {height}: {what}");
            }
            // Between the last two tabs alone, as high as they are.
            let thin = sizes.iter().filter(|[w, _]| same(*w, separator));
            assert_eq!(thin.count(), 1, "one separator: {what}");
            assert_eq!(sizes.len(), 4, "{what}");
        }
    }
}

/// A disabled slider's dot: in the colour and the size the theme states for
/// `DISABLED`, whatever it is under the pointer. Without its state the dot
/// at rest's.
#[gpui::test]
fn a_disabled_handle_shows_its_own_dot(cx: &mut TestAppContext) {
    let rule =
        |states, part| ThemePatch::new().slider(SliderRule::new().states(states).thumb_dot(part));
    let grey = PartPatch::new()
        .fill(Paint::Solid(Color::rgb(0.5, 0.5, 0.5)))
        .min_size([Some(12.0), Some(12.0)]);
    let r = patched(
        windows(),
        [
            rule(WidgetState::NONE, grey),
            rule(WidgetState::DISABLED, inked(Some(8.0), Some(8.0))),
        ],
    );
    for disabled in [false, true] {
        let mut app = cx.clone();
        let state = app.new(|_| SliderState::new().default_value(50.));
        let cx = shown(
            &mut app,
            &r,
            Box::new(move |_, _| {
                div()
                    .p(px(20.))
                    .child(Slider::new(&state).w(px(140.)).disabled(disabled))
                    .into_any_element()
            }),
        );
        if !disabled {
            assert_eq!(ink_boxes(cx), Vec::<[f32; 4]>::new(), "enabled");
            continue;
        }
        let thumb = bounds(cx, "native-slider-thumb");
        let own = in_the_middle(thumb, 8.0, 8.0);
        assert_one(&ink_boxes(cx), own, "disabled");
        cx.simulate_mouse_move(centre(thumb), None, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_one(&ink_boxes(cx), own, "disabled, under the pointer");
    }
}
