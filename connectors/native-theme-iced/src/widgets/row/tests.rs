use super::*;

/// A side the view cuts moves out by the cut, at most by the line's width,
/// and a side the view shows whole stays, each of the four alone.
#[test]
fn a_cut_side_moves_out_by_the_cut_up_to_the_line() {
    let edges = |r: Rectangle| [r.x, r.y, r.x + r.width, r.y + r.height];
    let row = Rectangle {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 20.0,
    };
    let [left, top, right, bottom] = edges(row);
    let line = 1.0;
    for (cut, out) in [
        (0.0, 0.0),
        (0.0005, 0.0),
        (0.4, 0.4),
        (1.0, 1.0),
        (5.0, 1.0),
    ] {
        for side in 0..4 {
            let at = |of: usize, edge: f32, inwards: f32| {
                if side == of { edge + inwards } else { edge }
            };
            let (x, y) = (at(0, left, cut), at(1, top, cut));
            let shown = Rectangle {
                x,
                y,
                width: at(2, right, -cut) - x,
                height: at(3, bottom, -cut) - y,
            };
            let want = [
                at(0, left, cut - out),
                at(1, top, cut - out),
                at(2, right, out - cut),
                at(3, bottom, out - cut),
            ];
            let got = edges(past_the_cut(shown, row, line));
            assert!(
                got.iter()
                    .zip(want)
                    .all(|(got, want)| (got - want).abs() < 1e-3),
                "side {side} cut by {cut}: {got:?}, expected {want:?}"
            );
        }
    }
}
