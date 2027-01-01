//! What a table's rows leave of its frame's line, and of the current cell's
//! frame.

use native_theme::{PartPatch, Stroke, ThemePatch};

use super::*;

/// A selected row's fill leaves a frame half a logical
/// pixel wide, as it is without the row selected, at the left, the right and
/// the bottom, at every scale stated and at 1 and 2 where none is. Without
/// the room [`off_the_line`] gives it the fill lay over the line's pixel at
/// the right and at the bottom at scale 1.
#[test]
fn a_selected_row_leaves_a_half_pixel_frame() -> TestResult {
    let gray = native_theme::Color::rgb(0.5, 0.5, 0.5);
    let framed = native_theme::PartPatch::new().stroke(native_theme::Stroke::uniform(0.5, gray));
    let framed = native_theme::ThemePatch::new().list(ListRule::new().container(framed));
    for preset in [Preset::MacosTahoe, Preset::MacosMonterey] {
        let r = native_theme::Theme::preset(preset)
            .with_patch(framed.clone())
            .resolve(&ThemeContext::light());
        let look = table_look(&r, true)?;
        assert_eq!(look.frame.rest().line_sides(), [0.5; 4], "{preset:?}");
        for (stated, scale) in [
            (None, 1.0_f32),
            (None, 2.0),
            (Some(1.0), 1.0),
            (Some(1.25), 1.25),
            (Some(1.5), 1.5),
            (Some(2.0), 2.0),
        ] {
            let what = format!("{preset:?} at {scale}, stated {stated:?}");
            let shown = |rows, selected, height| {
                let spec = Spec {
                    widths: vec![Length::Fill, Length::Fill],
                    rows,
                    selected,
                    height,
                    scale: stated,
                    ..Spec::default()
                };
                let (mut window, _) = table_of(&r, spec)?;
                let shot = window.shot(scale);
                Ok::<_, Box<dyn std::error::Error>>((window, shot))
            };
            let pixel = |(window, shot): &(Window<'_>, Vec<u8>), x: f32, y: f32| {
                window.pixel(shot, scale, x as u32, y as u32)
            };

            let chosen = shown(3, Some(1), Length::Shrink)?;
            let plain = shown(3, None, Length::Shrink)?;
            let (table, _, rows) = nodes(&chosen.0);
            let row = *rows.get(1).and_then(|row| row.first()).ok_or("no row")?;
            let (middle, right) = (row.center_y() * scale, table.width * scale - 1.0);
            for x in [0.0, right] {
                assert_eq!(
                    pixel(&chosen, x, middle),
                    pixel(&plain, x, middle),
                    "{what}: the frame at {x}"
                );
            }
            assert_ne!(
                pixel(&chosen, 20.0 * scale, middle),
                pixel(&plain, 20.0 * scale, middle),
                "{what}: the selected row's fill"
            );

            // The frame's foot about the middle of the third row, on a
            // device row's edge at every scale.
            let third = *rows.get(2).and_then(|row| row.first()).ok_or("no row")?;
            let foot = (third.center_y() / 4.0).round() * 4.0;
            let height = Length::Fixed(foot);
            let plain = shown(8, None, height)?;
            let chosen = shown(8, Some(2), height)?;
            let x = 40.0 * scale;
            assert_eq!(
                pixel(&chosen, x, foot * scale - 1.0),
                pixel(&plain, x, foot * scale - 1.0),
                "{what}: the frame's foot"
            );
            let above = (foot - 3.0) * scale;
            assert_ne!(
                pixel(&chosen, x, above),
                pixel(&plain, x, above),
                "{what}: the selected row's fill at the foot"
            );
        }
    }
    Ok(())
}

/// The current cell's frame, red, is the same whether the pointer is away,
/// on the row above or on the row below, whose hover is filled blue: no
/// hover reaches a device row of another row, under Qt's raster rule
/// (kde-breeze) a row's being those it holds the centres of.
#[test]
fn a_hovered_neighbour_leaves_the_current_cells_frame() -> TestResult {
    let (red, blue) = (
        native_theme::Color::rgb(1.0, 0.0, 0.0),
        native_theme::Color::rgb(0.0, 0.0, 1.0),
    );
    let patch = ThemePatch::new()
        .list(
            ListRule::new()
                .states(WidgetState::FOCUSED)
                .item_focus(PartPatch::new().stroke(Stroke::uniform(1.0, red))),
        )
        .list(
            ListRule::new()
                .states(WidgetState::HOVER)
                .highlight(PartPatch::new().fill(native_theme::Paint::solid(blue))),
        );
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        let r = native_theme::Theme::preset(preset)
            .with_patch(patch.clone())
            .resolve(&ThemeContext::light());
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let what = format!("{preset:?} at {scale}");
            let columns = vec![Column::new(label("Name")).width(Length::Fixed(100.0))];
            let rows = (0..3).map(|_| vec![label("Cell")]).collect();
            let table: El<'static> = Table::new(&r, columns, rows, Some(1), |_| ())?
                .grid(false)
                .id(widget::Id::new(ID))
                .into();
            let rule = r.layout.raster_rule;
            let element = match rule {
                Some(_) => crate::widgets::window_scale_ruled(Some(scale), rule, table),
                None => crate::widgets::window_scale(Some(scale), table),
            };
            let mut window = Window::new(element, SIZE)?;
            window.focus(ID);
            let (_, _, rows) = nodes(&window);
            let cells: Vec<Rectangle> = (rows.iter().flatten()).copied().collect();
            let [above, current, below] = cells.as_slice() else {
                return Err("three cells".into());
            };
            let rest = window.shot_under(scale, mouse::Cursor::Unavailable);
            let (top, foot) = (current.y * scale, (current.y + current.height) * scale);
            let (from, to) = match rule {
                Some(_) => ((top + 0.5).floor(), (foot + 0.5).floor()),
                None => (top.ceil(), foot.floor()),
            };
            let (left, right) = (current.x * scale, (current.x + current.width) * scale);
            let ringed = (from as u32..to as u32)
                .flat_map(|y| (left as u32..right as u32).map(move |x| (x, y)))
                .filter(|(x, y)| {
                    let at = window.pixel(&rest, scale, *x, *y);
                    near(at, Color::from_rgb(1.0, 0.0, 0.0), 40.0)
                })
                .count();
            assert!(ringed > 20, "{what}: {ringed} pixels of the frame");
            for (side, neighbour) in [("above", above), ("below", below)] {
                let cursor = at(neighbour.center());
                let hovered = window.shot_under(scale, cursor);
                let inside = (
                    (neighbour.center_x() * scale) as u32,
                    ((neighbour.y + 4.0) * scale) as u32,
                );
                assert_ne!(
                    window.pixel(&rest, scale, inside.0, inside.1),
                    window.pixel(&hovered, scale, inside.0, inside.1),
                    "{what}: the row {side} is lit"
                );
                let changed: Vec<(u32, u32)> = (from as u32..to as u32)
                    .flat_map(|y| (left as u32..right as u32).map(move |x| (x, y)))
                    .filter(|(x, y)| {
                        window.pixel(&rest, scale, *x, *y) != window.pixel(&hovered, scale, *x, *y)
                    })
                    .collect();
                assert!(
                    changed.is_empty(),
                    "{what}, the row {side} hovered: {} pixels of the current row's {from} to \
                     {to} changed, {:?} first",
                    changed.len(),
                    changed.first()
                );
            }
        }
    }
    Ok(())
}
