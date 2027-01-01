//! The line between an editable box's text and its arrow's part
//! (`combo_box.edit_arrow_button`'s stroke).

use native_theme::{
    CornerCurve, CornerRadius, Corners, Edges, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide,
};

use super::*;

/// A line stated on the side of the arrow's part that meets the text alone,
/// 1 wide inside the part, whose other end is rounded, is drawn over the
/// part's height in the part's first column there and in no other: the left
/// one, from right to left the right one. Drawn round the part it would show
/// in each of its outermost columns.
#[test]
fn the_arrows_line_stands_on_its_one_side() -> TestResult {
    let red = StrokeSide {
        width: 1.0,
        paint: Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)),
    };
    let blue = Paint::solid(native_theme::Color::rgb(0.0, 0.0, 1.0));
    for rtl in [false, true] {
        let none = StrokeSide::default;
        let ((left, right), radii) = if rtl {
            ((none(), red.clone()), (9.0, 0.0))
        } else {
            ((red.clone(), none()), (0.0, 9.0))
        };
        let part = PartPatch::new()
            .fill(blue.clone())
            .stroke(Stroke::sides(
                none(),
                right,
                none(),
                left,
                StrokeAlign::Inside,
            ))
            .corners(Corners {
                radius: CornerRadius::PerCorner {
                    top_left: radii.0,
                    top_right: radii.1,
                    bottom_right: radii.1,
                    bottom_left: radii.0,
                },
                curve: CornerCurve::Circular,
            })
            .margin(Edges::ZERO)
            .min_size([Some(36.0), None]);
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().combo_box(ComboBoxRule::new().edit_arrow_button(part)))
            .resolve(&ThemeContext::light().with_direction(direction));
        let all = fruit();
        let ours = combo_box(&r, &all, "", &Picked::default(), &Picked::default())?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let shot = shot(&mut window);
        let columns = |y: f32, want: [u8; 3]| -> Vec<u32> {
            (0..at.width as u32)
                .filter(|x| px(&shot, at.x + *x as f32, y) == Some(want))
                .collect()
        };
        let line = if rtl { 35 } else { at.width as u32 - 36 };
        for y in [at.y + 1.0, (at.y + 4.0).floor(), at.y + at.height - 2.0] {
            assert_eq!(columns(y, [255, 0, 0]), [line], "rtl {rtl}, row {y}");
        }
        let blue = columns((at.y + 4.0).floor(), [0, 0, 255]);
        let beside = if rtl { blue.last() } else { blue.first() };
        let want = if rtl { line - 1 } else { line + 1 };
        assert_eq!(beside, Some(&want), "rtl {rtl}: the fill beside it");
    }
    Ok(())
}
