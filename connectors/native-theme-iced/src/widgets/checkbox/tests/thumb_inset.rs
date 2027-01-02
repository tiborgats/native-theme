//! Where a switch's thumb stands along its track (`switch.thumb_inset`).

use native_theme::{Direction, PartPatch, SwitchRule, Theme as NativeTheme, ThemePatch};

use super::*;

/// The first and the last column of the thumb on the switch's middle row,
/// counted from the switch's left end, the thumb painted red.
fn thumb_columns(r: &ResolvedTheme, on: bool) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let mut window = Window::new(
        framed(crate::switch::<(), iced::Renderer>(r, on, Some(()))?),
        SIZE,
    )?;
    let b = bounds(&window).ok_or("no switch")?;
    let shot = window.shot(1.0);
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    let (from, to) = (b.x as u32, (b.x + b.width) as u32);
    let mut columns =
        (from..to).filter(|x| near(window.pixel(&shot, 1.0, *x, b.center_y() as u32), red));
    let first = columns.next().ok_or("no thumb")?;
    let last = columns.next_back().ok_or("a thumb of one column")?;
    Ok((first as f32 - b.x, last as f32 + 1.0 - b.x))
}

fn themed(inset: Option<f32>, direction: Direction) -> ResolvedTheme {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let mut r = NativeTheme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().switch(
            SwitchRule::new().thumb(PartPatch::new().fill(native_theme::Paint::solid(red))),
        ))
        .resolve(&ThemeContext::light().with_direction(direction));
    r.switch.thumb_inset = inset;
    r
}

/// The thumb stands the stated distance from the track's end, off at the
/// leading one and on at the trailing one, whatever the two heights are.
/// Without the reader it stands 3 in, half what adwaita's 26 track is
/// taller than its 20 thumb.
#[test]
fn a_thumb_stands_the_stated_inset_from_its_end() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        for on in [false, true] {
            let at_right = on == (direction == Direction::Ltr);
            for inset in [0.0, 8.0] {
                let r = themed(Some(inset), direction);
                let look = crate::mapping::switch_look(&r);
                let (first, last) = thumb_columns(&r, on)?;
                let found = if at_right {
                    look.track_width - last
                } else {
                    first
                };
                let case = format!("{direction:?}, on {on}, {inset}: {first} to {last}");
                assert!((found - inset).abs() <= 1.0, "{case}");
                assert!((last - first - look.thumb_diameter).abs() <= 2.0, "{case}");
            }
        }
    }
    Ok(())
}

/// A theme that states no inset has the thumb half the difference of the
/// heights from the end, and kde-breeze's stated 0 is where its overhanging
/// thumb stands without it.
#[test]
fn an_unstated_inset_leaves_the_thumb_where_it_was() -> TestResult {
    let r = themed(None, Direction::Ltr);
    let look = crate::mapping::switch_look(&r);
    let own = (look.track_height - look.thumb_diameter) / 2.0;
    assert!(own > 0.0, "{look:?}");
    let (first, _) = thumb_columns(&r, false)?;
    assert!((first - own).abs() <= 1.0, "{first}, not {own}");
    assert_eq!(kde().switch.thumb_inset, Some(0.0));
    Ok(())
}
