//! The platforms' check marks and mixed marks as the facts fit them (fits.md
//! M1, M2, M5, M7, M9, M10, M12, M13), stated by a patch on a preset that
//! states none and read from the painted frame (0.8.4 spec, K2).

use std::sync::Arc;

use native_theme::{CheckboxRule, IconPatch, MarkShape, MarksPatch, ThemePatch};

use super::*;

/// A check box under Adwaita with `patch`, half checked where `mixed`, else
/// checked.
fn box_window(cx: &mut TestAppContext, patch: ThemePatch, mixed: bool) -> &mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |r| r.apply_patch(&patch),
        Box::new(move |_, _| {
            Checkbox::new("c")
                .label("Label")
                .checked(!mixed)
                .indeterminate(mixed)
                .into_any_element()
        }),
    );
    redraw(cx);
    cx
}

/// A mark of `size` and `stroke` in a check box.
fn sized(size: f32, stroke: f32) -> CheckboxRule {
    CheckboxRule::new().checkmark(IconPatch::new().size(size).stroke_width(Some(stroke)))
}

/// GNOME's, Windows' and macOS's check marks: three points each in a square
/// centred in the box, round ends and corners. Official GPUI hands no path to
/// a test; there the mark's place alone is read.
#[gpui::test]
fn each_platforms_check_mark_lies_where_it_was_fitted(cx: &mut TestAppContext) {
    for (row, size, stroke, points) in [
        (
            "M1",
            20.,
            2.,
            [[0.25, 0.501], [0.451, 0.699], [0.75, 0.301]],
        ),
        (
            "M5",
            12.,
            1.23,
            [[0.12, 0.557], [0.376, 0.803], [0.885, 0.3]],
        ),
        (
            "M9",
            14.,
            2.,
            [[0.233, 0.56], [0.429, 0.787], [0.76, 0.291]],
        ),
        (
            "M12",
            16.,
            2.,
            [[0.25, 0.545], [0.432, 0.755], [0.736, 0.293]],
        ),
    ] {
        let shape = MarkShape::Lines {
            lines: Arc::from([Arc::from(points)]),
            round: true,
        };
        let patch = ThemePatch::new()
            .marks(MarksPatch::new().check(shape))
            .checkbox(sized(size, stroke));
        let mut app = cx.clone();
        let cx = box_window(&mut app, patch, false);
        let indicator = bounds(cx, "native-checkbox-indicator");
        let mark = bounds(cx, "native-checkbox-mark");
        assert_eq!(mark.center(), indicator.center(), "{row}: its square");
        #[cfg(feature = "gpui-fast")]
        {
            let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
            let colour = crate::hsla(
                r.checkbox
                    .checkmark(native_theme::WidgetState::CHECKED)
                    .color,
            );
            let scale = cx.update(|window, _| window.scale_factor());
            let (x0, y0) = (
                f32::from(indicator.center().x) - size / 2.,
                f32::from(indicator.center().y) - size / 2.,
            );
            let half = stroke / 2.;
            let mut want = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for [x, y] in points.map(|[x, y]| [x0 + x * size, y0 + y * size]) {
                want = [
                    want[0].min(x - half),
                    want[1].min(y - half),
                    want[2].max(x + half),
                    want[3].max(y + half),
                ];
            }
            let want = want.map(|edge| edge * scale);
            let got = super::toggles::paths_in(cx, colour);
            assert_eq!(got.len(), 1, "{row}: one line: {got:?}");
            for (g, w) in got[0].iter().zip(want) {
                assert!((g - w).abs() < 0.3, "{row}: {got:?} against {want:?}");
            }
        }
        let _ = points;
    }
}

/// Their mixed marks: one bar each, its corners round, centred as the check
/// marks are.
#[gpui::test]
fn each_platforms_mixed_mark_lies_where_it_was_fitted(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let colour = crate::hsla(
        r.checkbox
            .checkmark(native_theme::WidgetState::INDETERMINATE)
            .color,
    );
    for (row, size, bar, radius) in [
        ("M2", 20., [0.201, 0.4, 0.597, 0.2], 0.1),
        ("M7", 12., [0.156, 0.448, 0.692, 0.104], 0.052),
        ("M10", 14., [0.157, 0.411, 0.695, 0.179], 0.089),
        ("M13", 16., [0.298, 0.438, 0.404, 0.125], 0.062),
    ] {
        let shape = MarkShape::Boxes {
            boxes: Arc::from([bar]),
            corner_radius: radius,
        };
        let patch = ThemePatch::new()
            .marks(MarksPatch::new().mixed(shape))
            .checkbox(sized(size, 2.));
        let mut app = cx.clone();
        let cx = box_window(&mut app, patch, true);
        let middle = bounds(cx, "native-checkbox-indicator").center();
        let scale = cx.update(|window, _| window.scale_factor());
        let [left, top, width, height] = bar.map(|part: f32| part * size);
        let (x0, y0) = (
            f32::from(middle.x) - size / 2.,
            f32::from(middle.y) - size / 2.,
        );
        // gpui lays a quad's edges on whole device pixels.
        let want = [x0 + left, y0 + top, width, height].map(|v| v * scale);
        let near = |a: f32, b: f32| (a - b).abs() < 1.01;
        let found = cx.update(|window, _| {
            scene_quads(window).into_iter().any(|q| {
                let b = q.bounds;
                let got = [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0];
                got.into_iter().zip(want).all(|(g, w)| near(g, w))
                    && near(q.corner_radii.top_left.0, radius * size * scale)
                    && q.background.as_solid() == Some(colour)
            })
        });
        assert!(found, "{row}: a bar at {want:?}");
    }
}
