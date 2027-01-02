//! Where a dialog's header and footer count their paddings from, and where
//! the dialog stands.

use super::*;

/// Above the footer's line its colour runs out to nothing over the height the
/// theme states (`dialog.area_line_shade`, GN-92.11), over the content that
/// scrolls: of a black line over content of white the four pixels above it
/// are an eighth, three, five and seven eighths white from the line up, the
/// fifth is white. A line without a shade has white next to it.
#[test]
fn the_footers_line_has_its_shade() -> TestResult {
    for height in [None, Some(4.0)] {
        let mut r = kde();
        r.dialog.area_line = Some(Stroke::uniform(1.0, native_theme::Color::BLACK));
        r.dialog.area_line_placement = Some(DialogAreaLinePlacement::FooterOverMore);
        r.dialog.area_line_shade = height;
        r.dialog.panel.fill = Paint::solid(native_theme::Color::WHITE);
        let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 600.0)))?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        // The footer begins 8 above the buttons, the line on the row above.
        let (x, line) = (at.x + 60.0, ok.y - 9.0);
        assert_eq!(stage.px(x, line), [0; 3]);
        for (up, white) in [(1.0, 0.125), (2.0, 0.375), (3.0, 0.625), (4.0, 0.875)] {
            let share = height.map_or(1.0, |_| white);
            let what = format!("{height:?}: {up} up");
            assert_between(stage.px(x, line - up), [0; 3], [255; 3], share, &what);
        }
        assert_eq!(stage.px(x, line - 5.0), [255; 3], "{height:?}");
    }
    Ok(())
}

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

/// The content keeps its own padding over the buttons, as far from them as
/// each platform has it: kde-breeze's 0 and the footer's 8 (kde-more.md
/// K136), adwaita's 9 and 12 (gnome-rows.md GN-92.18), macOS' 0 and 16
/// (macos-rows.md F2D-2.3), windows-11's 24 on either side of its line
/// (windows-rows.md W-39). Without the content's own, adwaita's were 12 and
/// windows-11's 25. Content alone is as far in above and below as the
/// header and the footer would be.
#[test]
fn the_content_keeps_its_own_padding_over_the_footer() -> TestResult {
    for (preset, between, [top, bottom]) in [
        (Preset::KdeBreeze, 8.0, [8.0, 8.0]),
        (Preset::Adwaita, 21.0, [32.0, 24.0]),
        (Preset::MacosTahoe, 16.0, [20.0, 16.0]),
        (Preset::Windows11, 49.0, [24.0, 24.0]),
    ] {
        let r = Model::preset(preset).resolve(&ThemeContext::light());
        let pads = Paddings::of(&r);
        let [_, around, below] = pads.laid(true, true);
        assert_eq!(around.bottom + below.top, between, "{preset:?}");
        let [_, alone, _] = pads.laid(false, false);
        let ends = [alone.top, alone.bottom];
        assert_eq!(ends, [top, bottom].map(|v| v + pads.line), "{preset:?}");

        let mut app = App::new(r, Content::Form);
        // higher than every preset's dialog, so that no content scrolls
        app.size = Size::new(600.0, 600.0);
        let mut stage = Stage::new(app)?;
        let (inner, ok) = (stage.bounds("inner")?, stage.bounds("ok")?);
        let gap = ok.y - inner.y - inner.height;
        assert!(gap >= between - 0.01, "{preset:?}: {gap}, not {between}");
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
