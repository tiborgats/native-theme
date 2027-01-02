//! The leading icons of the open list's rows (kde-more.md K993, K1282).

use native_theme::{ComboBoxPatch, IconPatch, ListRule, WidgetPatchMap};

use super::*;
use crate::widgets::Icon;

/// A red square in its own colours, or one painted in the row's.
fn icon(own: bool) -> Icon {
    let handle = svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><path fill="#ff0000" d="M0 0h10v10H0z"/></svg>"##
            .as_slice(),
    );
    if own {
        Icon::in_own_colors(handle)
    } else {
        Icon::in_text_color(handle)
    }
}

/// A window with its list open, its picture, the list's panel and its rows'
/// area.
type Opened<'a> = (Window<'a>, Vec<u8>, Rectangle, Rectangle);

/// The open list of `options`, the odd ones (the second, the fourth…) with
/// an [`icon`], as it stands a second after it opened, with its panel and
/// its rows' area.
fn opened<'a>(
    r: &ResolvedTheme,
    options: &'a [String],
    picked: &Picked,
    own: bool,
    icons: bool,
) -> Result<Opened<'a>, Box<dyn std::error::Error>> {
    let drop = drop_down(r, options, None, picked)?;
    let drop = if icons {
        drop.row_icon(|option: &String| {
            matches!(option.as_str(), "Option 2" | "Option 4").then(|| icon(own))
        })
    } else {
        drop
    };
    let mut window = Window::new(framed(drop, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let start = Instant::now();
    let _ = frame(&mut window, start);
    let shot = frame(&mut window, start + Duration::from_secs(1));
    let (panel, area) = list(&mut window).ok_or("no list")?;
    Ok((window, shot, panel, area))
}

fn is_red(pixel: Option<[u8; 3]>) -> bool {
    pixel.is_some_and(|[r, g, b]| r > 250 && g < 5 && b < 5)
}

/// K1282: a row with an icon of 16 is `combo_box.item_icon_room` higher (32
/// beside 30), the icon at the row's padding, centred down the row's
/// content, its text `combo_box.item_icon_text_gap` after it; the rows
/// below it lie lower, and a press takes the row that is drawn under it.
/// From right to left the icon stands at the row's right. Without the
/// reader no icon is drawn and all rows are 30.
#[test]
fn a_row_with_an_icon_is_as_k1282_reads() -> TestResult {
    let all = options(4);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let look = drop_down_look(&r)?;
        let row = look.row_height(look.list.text_size.ok_or("no row text size")?);
        let pad = look.list.row_padding;
        let first = look.list.first_row_padding;
        let extra = first.top + first.bottom - pad.top - pad.bottom;
        let side = r.list.icon_size.ok_or("kde-breeze's icons")?;
        let gap = r.combo_box.item_icon_text_gap.ok_or("K1282's gap")?;
        let high = row + r.combo_box.item_icon_room.ok_or("K1282's room")?;
        assert_eq!((row, high, side, gap), (30.0, 32.0, 16.0, 6.0));

        // The second row's top and foot, the fourth's.
        let tops = [
            0.0,
            row + extra,
            row + extra + high,
            2.0 * row + extra + high,
            2.0 * row + extra + 2.0 * high,
        ];
        let picked = Picked::default();
        let (_, shot, panel, area) = opened(&r, &all, &picked, true, true)?;
        let list_pad = look.list.padding;
        assert_eq!(
            panel.height,
            tops[4] + list_pad.top + list_pad.bottom,
            "{direction:?}: the panel"
        );
        let left = if direction == Direction::Rtl {
            area.x + area.width - pad.right - side
        } else {
            area.x + pad.left
        };
        for top in [tops[1], tops[3]] {
            let content = high - pad.top - pad.bottom;
            let y = area.y + top + pad.top + (content - side) / 2.0;
            for (x, y, red) in [
                (left + 1.0, y + 1.0, true),
                (left + side - 2.0, y + side - 2.0, true),
                (left + side / 2.0, y - 2.0, false),
                (left + side / 2.0, y + side + 1.0, false),
                (left - 2.0, y + side / 2.0, false),
                (left + side + 1.0, y + side / 2.0, false),
            ] {
                assert_eq!(
                    is_red(px(&shot, x, y)),
                    red,
                    "{direction:?}: {x}, {y} of {area:?}"
                );
            }
        }
        for (index, option) in all.iter().enumerate() {
            let picked = Picked::default();
            let (mut window, _, _, area) = opened(&r, &all, &picked, true, true)?;
            let top = tops.get(index).ok_or("no row")?;
            let _ = press(&mut window, Point::new(area.center_x(), area.y + top + 1.0));
            assert_eq!(*picked.borrow(), [option.as_str()], "{direction:?}");
        }
    }
    Ok(())
}

/// `combo_box.item_icon` states the icon's size and colour; what it leaves
/// unstated is the list's: with both of its own stated it is drawn so,
/// with its own colour alone at `list.icon_size`.
#[test]
fn the_drop_downs_own_icon_wins_over_the_lists() -> TestResult {
    let blue = native_theme::Color::rgb(0.0, 0.0, 1.0);
    let green = native_theme::Color::rgb(0.0, 1.0, 0.0);
    let all = options(2);
    for (own_size, want) in [(Some(20.0), 20.0), (None, 16.0)] {
        let mut own = IconPatch::new().color(blue);
        if let Some(size) = own_size {
            own = own.size(size);
        }
        let patch = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new()))
            .list(ListRule::new().item_icon(IconPatch::new().color(green)))
            .combo_box(ComboBoxRule::new().item_icon(own));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let picked = Picked::default();
        let (_, shot, _, area) = opened(&r, &all, &picked, false, true)?;
        let look = drop_down_look(&r)?;
        let (pad, left) = (
            look.list.first_row_padding,
            area.x + look.list.row_padding.left,
        );
        let top =
            look.row_height(look.list.text_size.ok_or("no row text size")?) + pad.top + pad.bottom
                - look.list.row_padding.top
                - look.list.row_padding.bottom;
        let blues = (0..40)
            .filter(|x| {
                let y = area.y + top + 16.0;
                px(&shot, left + *x as f32, y).is_some_and(|[r, g, b]| b > 250 && r < 5 && g < 5)
            })
            .count();
        assert_eq!(blues as f32, want, "{own_size:?}");
    }
    Ok(())
}

/// A drop-down whose application gives no icon is drawn as before, as is
/// one none of whose options has one.
#[test]
fn rows_without_icons_stay_as_they_are() -> TestResult {
    let r = kde();
    let all = ["Echo", "Wolf"].map(str::to_owned);
    let picked = Picked::default();
    let (_, without, ..) = opened(&r, &all, &picked, true, false)?;
    let (_, none, ..) = opened(&r, &all, &picked, true, true)?;
    assert!(without == none);
    Ok(())
}
