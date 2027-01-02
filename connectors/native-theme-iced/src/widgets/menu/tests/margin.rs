//! `menu.item`'s margin: a row's box stands inside its place.

use native_theme::{Edges, MenuRule, PartPatch, Preset, ThemeContext, ThemePatch, WidgetState};

use super::*;

const RED: [u8; 3] = [255, 0, 0];

/// adwaita, which states no margin of a menu's row, its row with `margin`
/// and lit red.
fn with_margin(margin: Edges) -> ResolvedTheme {
    let red = native_theme::Color::from_srgb8(255, 0, 0, u8::MAX);
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .menu(MenuRule::new().item(PartPatch::new().margin(margin)))
            .menu(
                MenuRule::new()
                    .states(WidgetState::HOVER)
                    .item(PartPatch::new().fill(native_theme::Paint::Solid(red))),
            ),
    );
    r
}

/// The box of the red pixels of the menu opened under `r`, its second row
/// lit, and that row's place.
fn lit(r: &ResolvedTheme) -> Result<(Rectangle, Rectangle), Box<dyn std::error::Error>> {
    let entries = vec![
        Entry::new(r, "First").on_press_maybe(Some(())),
        Entry::new(r, "Second").on_press_maybe(Some(())),
        Entry::new(r, "Third").on_press_maybe(Some(())),
    ];
    let mut window = bar_of(r, entries)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    let row = *menu.rows.get(1).ok_or("no row")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    hover(&mut window, row.center());
    let shot = shot(&mut window, at(row.center()));
    let mut seen: Option<[u32; 4]> = None;
    for x in 0..SIZE.width as u32 {
        for y in 0..SIZE.height as u32 {
            if window.pixel(&shot, 1.0, x, y) == Some(RED) {
                let [x0, y0, x1, y1] = seen.unwrap_or([x, y, x, y]);
                seen = Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)]);
            }
        }
    }
    let [x0, y0, x1, y1] = seen.ok_or("no lit row")?.map(|at| at as f32);
    let red = Rectangle::new(Point::new(x0, y0), Size::new(x1 - x0 + 1.0, y1 - y0 + 1.0));
    Ok((red, row))
}

/// A row with a margin of 2 above, 7 on the right, 3 below and 5 on the
/// left is 5 higher and 12 wider than one without, and its lit box as large
/// as that one's, so much inside its place: on macOS a lit row ends 5 off
/// the menu's edge (measured/macos.md A4), on Windows 4, and 2 from the next
/// one (windows.md W-45). Without the margin read the box filled the place.
#[test]
fn a_rows_box_stands_inside_its_margin() -> TestResult {
    let (plain, place) = lit(&with_margin(Edges::new(0.0, 0.0, 0.0, 0.0)))?;
    let (red, row) = lit(&with_margin(Edges::new(2.0, 7.0, 3.0, 5.0)))?;
    assert_eq!(row.height, place.height + 5.0);
    assert_eq!(row.width, place.width + 12.0);
    assert_eq!(red.size(), plain.size());
    let from = |red: Rectangle, row: Rectangle| [red.x - row.x, red.y - row.y];
    let ([x, y], [inset, top]) = (from(red, row), from(plain, place));
    let what = format!("{red:?} in {row:?}, {plain:?} in {place:?}");
    assert_eq!([x - inset, y - top], [5.0, 2.0], "{what}");
    Ok(())
}
