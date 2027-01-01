//! The open list's greatest height and its chosen row's mark.

use native_theme::{IconPatch, MarkShape, RowCheckPlacement};

use super::*;

const RED: [u8; 3] = [0xff, 0, 0];

/// kde-breeze with a mark 10 square that fills its square, in red, standing
/// in `place`.
fn marked(place: RowCheckPlacement, direction: Direction) -> ResolvedTheme {
    let check = IconPatch::new()
        .size(10.0)
        .color(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let patch = ThemePatch::new().combo_box(ComboBoxRule::new().item_check(check));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_direction(direction));
    r.combo_box.item_check_placement = Some(place);
    r.marks.check = Some(MarkShape::Boxes {
        boxes: std::sync::Arc::from([[0.0, 0.0, 1.0, 1.0]]),
        corner_radius: 0.0,
    });
    r
}

/// The open list of a drop-down 200 wide over `all`, its second option
/// chosen, under `cursor`: its pixels and its rows' area.
fn open_second(
    r: &ResolvedTheme,
    all: &[String],
    to: Option<Vector>,
) -> Result<(Vec<u8>, Rectangle), Box<dyn std::error::Error>> {
    let picked = Picked::default();
    let drop = drop_down(r, all, all.get(1), &picked)?.width(200.0);
    let mut window = Window::new(framed(drop, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (_, area) = list(&mut window).ok_or("no list")?;
    if let Some(to) = to {
        let position = area.position() + to;
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        let _ = send(&mut window, moved, mouse::Cursor::Available(position));
    }
    Ok((shot(&mut window), area))
}

/// The columns from the rows' left edge that are red at `y` below their top:
/// the first and how many.
fn reds(shot: &[u8], area: Rectangle, y: f32) -> (Option<u32>, usize) {
    let red: Vec<u32> = (0..area.width as u32)
        .filter(|x| {
            px(shot, area.x + *x as f32, area.y + y)
                .is_some_and(|px| px.iter().zip(RED).all(|(a, b)| a.abs_diff(b) <= 2))
        })
        .collect();
    (red.first().copied(), red.len())
}

/// A mark in a column before the rows stands `inset` from the chosen row's
/// leading edge, 10 wide, in the middle of its height (kde-breeze's rows 31
/// and 30 high, so 46 below the first's top), and every row's text starts
/// `room` later, an unchosen one's too; from right to left it is the mirror
/// image. The mark stays where the choice is while the pointer is on another
/// row. Without the reader nothing is red.
#[test]
fn the_chosen_rows_mark_stands_in_its_column() -> TestResult {
    let all = options(3);
    let place = RowCheckPlacement::Leading {
        inset: 8.0,
        room: 30.0,
    };
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = marked(place, direction);
        let (shot, area) = open_second(&r, &all, None)?;
        let wide = area.width as u32;
        let first = match direction {
            Direction::Rtl => wide - 18,
            _ => 8,
        };
        assert_eq!(reds(&shot, area, 46.0), (Some(first), 10), "{direction:?}");
        for y in [15.0, 38.0, 54.0, 76.0] {
            assert_eq!(reds(&shot, area, y).1, 0, "{direction:?}: {y}");
        }
        let (away, _) = open_second(&r, &all, Some(Vector::new(40.0, 76.0)))?;
        assert_eq!(reds(&away, area, 46.0), (Some(first), 10), "{direction:?}");

        let mut plain = r.clone();
        plain.combo_box.item_check_placement = None;
        let (plain, _) = open_second(&plain, &all, None)?;
        assert_eq!(reds(&plain, area, 46.0).1, 0, "{direction:?}: no place");
        // The third row, its text from 4 to 84 after the row's start.
        for x in 4..84 {
            for y in 64..88 {
                let (before, after) = match direction {
                    Direction::Rtl => (wide - x - 1, wide - x - 31),
                    _ => (x, x + 30),
                };
                let at = |shot: &[u8], x: u32| px(shot, area.x + x as f32, area.y + y as f32);
                assert_eq!(
                    at(&shot, after),
                    at(&plain, before),
                    "{direction:?}: {x}, {y}"
                );
            }
        }
    }
    Ok(())
}

/// A list whose items state a margin, 5 at the left and 3 at the right:
/// the mark's column counts from the item's box, as a menu's does, so the
/// mark stands 13 from the row's left edge, and 11 from its right one from
/// right to left. Without the margin it stands 8 from either.
#[test]
fn the_marks_column_counts_from_the_items_box() -> TestResult {
    let all = options(3);
    let place = RowCheckPlacement::Leading {
        inset: 8.0,
        room: 30.0,
    };
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut r = marked(place, direction);
        let item = PartPatch::new().margin(Edges::new(0.0, 3.0, 0.0, 5.0));
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item(item)));
        let margin = r.combo_box.item(WidgetState::NONE).margin;
        assert_eq!((margin.left, margin.right), (5.0, 3.0), "{direction:?}");
        let (shot, area) = open_second(&r, &all, None)?;
        let first = match direction {
            Direction::Rtl => area.width as u32 - 21,
            _ => 13,
        };
        assert_eq!(reds(&shot, area, 46.0), (Some(first), 10), "{direction:?}");
    }
    Ok(())
}

/// Where no row padding is stated a row's box stands in its item's margin
/// and its text in the item's padding inside that box, and the mark counts
/// from inside the box: 7 and 5 from the row's edge, the text 7 and 10 and
/// the mark's room of 20 from it; the row is as high as the item states, 40,
/// and its margin of 1 above and below. Without the item read, rows were
/// padded as iced's button.
#[test]
fn a_row_stands_in_its_items_margin_and_padding() -> TestResult {
    let all = options(3);
    let place = RowCheckPlacement::Leading {
        inset: 5.0,
        room: 20.0,
    };
    let stated = |item: PartPatch, row: Option<Edges>| {
        let mut r = marked(place, Direction::Ltr);
        (r.combo_box.row_padding, r.combo_box.first_row_padding) = (row, None);
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item(item)));
        r
    };
    let item = PartPatch::new().padding(Edges::new(3.0, 10.0, 3.0, 10.0));
    let r = stated(item.clone().margin(Edges::new(1.0, 7.0, 1.0, 7.0)), None);
    assert!(drop_down_rows_unmapped(&r).is_empty());
    let look = drop_down_look(&r)?;
    let pad = look.list.row_padding;
    let sides = [pad.top, pad.right, pad.bottom, pad.left];
    assert_eq!(sides, [4.0, 17.0, 4.0, 17.0]);
    assert_eq!(look.list.first_row_padding, pad);
    let (shot, area) = open_second(&r, &all, None)?;
    let row = look.row_height(look.list.text_size.ok_or("no text size")?);
    assert_eq!(reds(&shot, area, 1.5 * row), (Some(12), 10));
    // The third row's text, as with the same room stated for every row.
    let (same, _) = open_second(
        &stated(PartPatch::new(), Some(Edges::new(4.0, 17.0, 4.0, 17.0))),
        &all,
        None,
    )?;
    let mut inked = None;
    for x in 0..area.width as u32 {
        for y in (2.0 * row) as u32 + 2..(3.0 * row) as u32 - 2 {
            let at = |shot: &[u8]| px(shot, area.x + x as f32, area.y + y as f32);
            assert_eq!(at(&shot), at(&same), "{x}, {y}");
            let ink = at(&shot).is_some_and(|px| px.iter().any(|channel| *channel < 128));
            inked = inked.or(ink.then_some(x));
        }
    }
    let first = inked.ok_or("no text in the third row")?;
    assert!((37..41).contains(&first), "the text starts at {first}");

    let high = stated(
        item.margin(Edges::new(1.0, 7.0, 1.0, 7.0))
            .min_size([None, Some(40.0)]),
        None,
    );
    let (_, area) = open_second(&high, &all, None)?;
    assert_eq!(area.height, 3.0 * 42.0);
    Ok(())
}

/// Under `GtkDropDown` the mark stands on the row the keys marked
/// (gnome-rows.md GN-86.2), the chosen one at first though the focus is on
/// the first row: Home takes it there, before Enter chooses, and Tab, which
/// moves the focus alone, leaves it.
#[test]
fn gtks_mark_goes_with_the_keys() -> TestResult {
    use keyboard::key::Named;
    let all = options(3);
    let place = RowCheckPlacement::Leading {
        inset: 8.0,
        room: 30.0,
    };
    let mut r = marked(place, Direction::Ltr);
    r.combo_box.interaction = Some(native_theme::ComboBoxInteraction::GtkDropDown);
    for (keys, row) in [
        (&[][..], 1),
        (&[Named::Tab], 1),
        (&[Named::Home], 0),
        (&[Named::Home, Named::Tab], 0),
    ] {
        let picked = Picked::default();
        let drop = drop_down(&r, &all, all.get(1), &picked)?.width(200.0);
        let mut window = Window::new(framed(drop, None), SIZE)?;
        window.focus(ID);
        for named in std::iter::once(&Named::Space).chain(keys) {
            let event = key_event(keyboard::Key::Named(*named), None, false);
            let _ = send(&mut window, event, mouse::Cursor::Unavailable);
        }
        let (_, area) = list(&mut window).ok_or("no list")?;
        let shot = shot(&mut window);
        for (at, y) in [15.0, 46.0, 76.0].into_iter().enumerate() {
            let want = if at == row { (Some(8), 10) } else { (None, 0) };
            assert_eq!(reds(&shot, area, y), want, "{keys:?}: row {at}");
        }
        assert!(picked.borrow().is_empty(), "{keys:?}");
    }
    Ok(())
}

/// A mark after the text ends at the chosen row's trailing padding, and the
/// other rows' texts stand as without one; stated without a colour it is in
/// the row's text colour. Without the reader nothing is red.
#[test]
fn the_chosen_rows_mark_ends_at_the_padding() -> TestResult {
    let all = options(3);
    let r = marked(RowCheckPlacement::Trailing, Direction::Ltr);
    let (shot, area) = open_second(&r, &all, None)?;
    let pad = drop_down_look(&r)?.list.row_padding.right;
    let first = (area.width - pad - 10.0) as u32;
    assert_eq!(reds(&shot, area, 46.0), (Some(first), 10));
    assert_eq!(reds(&shot, area, 15.0).1, 0);

    let mut plain = r.clone();
    plain.combo_box.item_check_placement = None;
    let (without, _) = open_second(&plain, &all, None)?;
    for x in 0..area.width as u32 {
        for y in 62..90 {
            let at = |shot: &[u8]| px(shot, area.x + x as f32, area.y + y as f32);
            assert_eq!(at(&shot), at(&without), "{x}, {y}");
        }
    }

    let mut silent = kde();
    silent.combo_box.item_check_placement = Some(RowCheckPlacement::Trailing);
    silent.marks.check = r.marks.check.clone();
    let (shot, area) = open_second(&silent, &all, None)?;
    let text = silent.combo_box.item_label(WidgetState::HOVER).color;
    let [red, green, blue, _] = to_color(text).into_rgba8();
    let middle = px(&shot, area.x + area.width - pad - 5.0, area.y + 46.0);
    assert_eq!(middle, Some([red, green, blue]));
    Ok(())
}

/// A place whose lengths are none is reported, not drawn.
#[test]
fn a_mark_in_no_place_is_reported() {
    let place = RowCheckPlacement::Leading {
        inset: f32::NAN,
        room: 30.0,
    };
    let look = drop_down_look(&marked(place, Direction::Ltr));
    let home = look.err().map(|unmapped| unmapped.home());
    assert_eq!(home, Some("combo_box.item_check_placement"));
}

/// The open list is no higher than `combo_box.list`'s greatest height, its
/// padding in it, where that is lower than `combo_box.max_rows` leaves it;
/// where that is lower, that holds. Without the reader the first panel is
/// twelve rows high.
#[test]
fn the_list_is_no_higher_than_the_theme_says() -> TestResult {
    let all = options(12);
    let most = PartPatch::new().max_size([None, Some(100.0)]);
    let patch = ThemePatch::new().combo_box(ComboBoxRule::new().list(most));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for (rows, high) in [(10, None), (2, Some(61.0))] {
        r.combo_box.max_rows = Some(rows);
        let pad = drop_down_look(&r)?.list.padding;
        let picked = Picked::default();
        let drop = drop_down(&r, &all, None, &picked)?;
        let mut window = Window::new(framed(drop, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let _ = press(&mut window, at.center());
        let (panel, area) = list(&mut window).ok_or("no list")?;
        let (of_panel, of_rows) = match high {
            Some(rows) => (rows + pad.top + pad.bottom, rows),
            None => (100.0, 100.0 - pad.top - pad.bottom),
        };
        assert_eq!((panel.height, area.height), (of_panel, of_rows), "{rows}");
        assert_eq!(area.y - panel.y, pad.top, "{rows}");
    }
    Ok(())
}
