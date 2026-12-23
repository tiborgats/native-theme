//! The path fill description's third part, checked on its vectors
//! (`tests/vectors/qt_path_fill_4.txt`): aliased rectangles (V).

use super::*;
use crate::{QtRectCall, qt_fill_rect};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The third part's vector table.
const VECTORS: &str = include_str!("../../tests/vectors/qt_path_fill_4.txt");

/// The numbers in `text` (integers or decimals), in order.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// The rows of the table whose first field is `tag` and a number, split at ` | `.
fn rows(tag: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    VECTORS
        .lines()
        .filter(move |line| {
            line.strip_prefix(tag)
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .map(|line| line.split(" | ").collect())
}

/// Section V: 190 aliased rectangle calls on a 24 by 20 image, each Qt's pixels one solid
/// rectangle: `fillRect` of a `QRectF` and of a `QRect` round the edges, the far one recomputed
/// from the mapped width (V154 to V189); `drawRect` of a `QRect` moves by the truncated offset at
/// scale 1 (V16); `drawRect` of a `QRectF` is the rectangle route (V4).
#[test]
fn aliased_rectangles_per_call_are_qt_s() -> TestResult {
    let device = DevicePixels::new(0, 0, 23, 19);
    let (mut cases, mut wrong) = (0, Vec::new());
    for f in rows("V") {
        let [case, call, rect, transform, qt, ..] = f[..] else {
            return Err(format!("not a V row: {f:?}").into());
        };
        let call = match call {
            "fillRect(QRectF)" | "fillRect(QRect)" => QtRectCall::FillRect,
            "drawRect(QRect)" | "drawRects([QRect])" => QtRectCall::DrawIntegerRect,
            "drawRect(QRectF)" => QtRectCall::DrawRect,
            _ => return Err(format!("no call: {call}").into()),
        };
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let [s, dx, dy] = numbers(transform)[..] else {
            return Err(format!("no transform: {transform}").into());
        };
        let want = match &numbers(&qt.replace("..", " "))[..] {
            [] if qt == "Qt: nothing" => DevicePixels::new(0, 0, -1, -1),
            &[l, r, t, b] => DevicePixels::new(l as i64, t as i64, r as i64, b as i64),
            _ => return Err(format!("no pixels: {qt}").into()),
        };
        let got =
            qt_fill_rect(rect, call, s, [dx, dy], false, device).ok_or(format!("None: {case}"))?;
        let filled = got.covered();
        let solid = (filled.top..=filled.bottom)
            .all(|y| (filled.left..=filled.right).all(|x| got.at(x, y) == Some(255)));
        if filled != want && !(filled.is_empty() && want.is_empty()) || !solid {
            wrong.push(format!("{case}: {filled:?}, Qt {want:?}"));
        }
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(cases, 190);
    Ok(())
}
