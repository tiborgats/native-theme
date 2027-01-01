//! Where a dialog's header and footer count their paddings from, and where
//! the dialog stands.

use super::*;

/// From the panel's outer edge the line lies inside the paddings
/// (Kirigami, K255); else they count from the line's inner edge, as a
/// part's: with a line of 3, the header's content lies 3 further down and
/// in, the footer's 3 further up and in, and the room towards the content
/// is the same. Without the reader both are laid from the outer edge.
#[test]
fn an_areas_padding_counts_from_the_lines_inner_edge() -> TestResult {
    let mut r = kde();
    let pad = native_theme::Edges {
        top: 10.0,
        right: 11.0,
        bottom: 12.0,
        left: 13.0,
    };
    r.dialog.header_padding = Some(pad);
    r.dialog.footer_padding = Some(pad);
    let width = 3.0;
    let grey = native_theme::Color::rgb(0.5, 0.5, 0.5);
    r.dialog.panel.stroke = Stroke::uniform(width, grey);
    let sides = |p: Padding| [p.top, p.right, p.bottom, p.left];
    for (from, line) in [(Some(true), 0.0), (Some(false), width), (None, width)] {
        r.dialog.header_footer_from_outer_edge = from;
        for direction in [Direction::Ltr, Direction::Rtl] {
            r.context.direction = direction;
            let (right, left) = match direction {
                Direction::Rtl => (pad.left, pad.right),
                _ => (pad.right, pad.left),
            };
            let (header, footer) = Paddings::of(&r).ends.ok_or("both are stated")?;
            assert_eq!(
                sides(header),
                [10.0 + line, right + line, 12.0, left + line],
                "{from:?} {direction:?}, the header"
            );
            assert_eq!(
                sides(footer),
                [10.0, right + line, 12.0 + line, left + line],
                "{from:?} {direction:?}, the footer"
            );
        }
        // And as laid: the buttons above the panel's outer bottom edge.
        r.context.direction = Direction::Ltr;
        let mut stage = Stage::new(App::new(r.clone(), Content::Form))?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        assert_about(at.y + at.height - ok.y - ok.height, 12.0 + line);
    }
    Ok(())
}

/// A dialog stands in the middle of its window where the theme states
/// `dialog.placement` `Centered` and where it states no place, as iced has
/// none of its own: the dialog reads no such field, and one it came to read
/// would have to leave these two alike.
#[test]
fn a_centred_dialog_and_one_with_no_stated_place_stand_alike() -> TestResult {
    let mut at = Vec::new();
    for place in [Some(native_theme::DialogPlacement::Centered), None] {
        let mut r = kde();
        r.dialog.placement = place;
        r.layout.overlay_dialog_placement = None;
        let mut stage = Stage::new(App::new(r, Content::Box(101.0, 40.0)))?;
        let (window, panel) = (stage.app.size, panel(&mut stage)?);
        assert_eq!(panel.center_x(), window.width / 2.0, "{place:?}");
        assert_eq!(panel.center_y(), window.height / 2.0, "{place:?}");
        at.push(panel);
    }
    assert_eq!(at.first(), at.last());
    Ok(())
}
