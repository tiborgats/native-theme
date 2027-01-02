//! A menu that slides out from where it opened, `menu.unroll`.

use iced_core::time::Instant;
use native_theme::{MenuRule, PanelUnroll, PartPatch, ThemePatch, Timing, Transition};

use super::*;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// kde-breeze with a red menu and blue separators, which unrolls as `unroll`
/// says.
fn slid(unroll: Option<PanelUnroll>) -> ResolvedTheme {
    let solid = |[r, g, b]: [u8; 3]| {
        native_theme::Paint::solid(native_theme::Color::from_srgb8(r, g, b, u8::MAX))
    };
    let menu = MenuRule::new()
        .panel(PartPatch::new().fill(solid(RED)))
        .separator(PartPatch::new().fill(solid(BLUE)));
    let mut r = kde();
    r.apply_patch(&ThemePatch::new().menu(menu));
    r.menu.unroll = unroll;
    r
}

fn rows(r: &ResolvedTheme) -> Vec<Entry<'static, (), iced::Renderer>> {
    vec![
        Entry::new(r, "First").on_press_maybe(Some(())),
        separator(r),
        Entry::new(r, "Second").on_press_maybe(Some(())),
        Entry::new(r, "Third").on_press_maybe(Some(())),
    ]
}

/// The menu opened in `window`, a bar's or a context menu, at `point`, and
/// how far down it `shot` has the blue of its separator, each pixel row's
/// number counted from its top, and how many of its rows are drawn.
struct Menu {
    window: Window<'static>,
    point: Point,
    items: Rectangle,
}

impl Menu {
    fn of(r: &ResolvedTheme, bar: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let (window, point, items) = if bar {
            let mut window = bar_of(r, rows(r))?;
            let file = *titles(&window).first().ok_or("no title")?;
            let _ = click(&mut window, file.center());
            let menu = open(&mut window).into_iter().next().ok_or("not open")?;
            (window, file.center(), menu.items)
        } else {
            let mut window = context_window_of(r, rows(r))?;
            let point = Point::new(100.0, 80.0);
            right_click(&mut window, point);
            let (menu, _) = context_open(&mut window).ok_or("not open")?;
            (window, point, menu)
        };
        Ok(Self {
            window,
            point,
            items,
        })
    }

    /// How many pixel rows of the menu's entries' box are the panel's or the
    /// separator's in the frame at `now`, not its shadow's, and the one from
    /// its top that is blue, down a line past the texts.
    fn at(&mut self, now: Instant) -> (usize, Option<usize>) {
        let redraw = Event::Window(window::Event::RedrawRequested(now));
        let _ = send(&mut self.window, redraw, at(self.point));
        let shot = shot(&mut self.window, at(self.point));
        let x = (self.items.x + self.items.width - 12.0) as u32;
        let top = self.items.y.round() as u32;
        let column: Vec<[u8; 3]> = (0..self.items.height as u32)
            .filter_map(|row| self.window.pixel(&shot, 1.0, x, top + row))
            .collect();
        (
            (column.iter())
                .filter(|pixel| near(**pixel, RED) || near(**pixel, BLUE))
                .count(),
            column.iter().position(|pixel| near(*pixel, BLUE)),
        )
    }
}

/// A bar's menu and a context menu begin with 20 of their height cut off at
/// the foot, moved up by as much, so that what shows is their lower part;
/// half way both are 10; at the end the menu is whole at its place. Their
/// entries' box, where the pointer meets them, is the whole menu's from the
/// first. Without the unrolling the separator stands at its place in every
/// frame.
#[test]
fn a_menu_slides_out_from_its_opening_edge() -> TestResult {
    for bar in [true, false] {
        let plain = slid(None);
        let mut whole = Menu::of(&plain, bar)?;
        let (rows, separator) = whole.at(Instant::now());
        let separator = separator.ok_or("no separator")?;
        assert!(separator > 21, "{separator}");

        let look = menu_look(&plain)?;
        let (pads, _) = look.pads(0);
        let high = whole.items.height + if bar { pads.iter().sum::<f32>() } else { 0.0 };
        let linear = Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let mut menu = Menu::of(
            &slid(Some(PanelUnroll::new(20.0 / high, true, linear))),
            bar,
        )?;
        assert_eq!(menu.items, whole.items, "the whole menu's place");
        // The first frame after the opening, whenever it is, is the start.
        let start = Instant::now();
        for (ms, back) in [(0, 20), (100, 10), (200, 0)] {
            let now = start + std::time::Duration::from_millis(ms);
            let (shown, moved) = menu.at(now);
            assert_eq!(moved, separator.checked_sub(back), "bar {bar}, {ms} ms in");
            assert_eq!(shown < rows, back > 0, "bar {bar}, {ms} ms in: {shown}");
        }
    }
    Ok(())
}
