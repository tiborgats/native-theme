//! A side bar's panel at the theme's width (`sidebar.width`, `crate::sidebar_panel`).

use egui::{Rect, pos2, vec2};
use native_theme::{Preset, ResolvedTheme, Theme, ThemeContext};

use super::{TestResult, pass, patched, theme_atlas};

/// The width of `panel`, whose contents take all of it, as egui's panel is as wide as those.
fn shown(ui: &mut egui::Ui, panel: egui::Panel) -> f32 {
    let shown = panel.show(ui, |ui| ui.take_available_width());
    shown.response.rect.width()
}

/// A window whose width a test sets, with a left panel sized by the theme.
struct Window {
    ctx: egui::Context,
    theme: ResolvedTheme,
}

impl Window {
    fn of(theme: &Theme) -> Result<Self, crate::Unmapped> {
        let ctx = egui::Context::default();
        theme_atlas(theme)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let theme = theme.resolve(&ThemeContext::light());
        Ok(Self { ctx, theme })
    }

    /// The panel's width in the second pass of a window `width` wide, `events` in the first.
    fn panel(&self, width: f32, beside: f32, mut events: Vec<egui::Event>) -> f32 {
        let mut panel = 0.0;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0))),
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            let _ = pass(&self.ctx, input, |ui| {
                let side = egui::Panel::left("side").resizable(true);
                let key = ("side", beside);
                let side = crate::sidebar_panel(ui, side, key, self.theme.sidebar.width);
                panel = shown(ui, side);
            });
        }
        panel
    }

    /// Drags the panel's edge from `from` to `to` in a window `width` wide: the panel's width.
    fn drag(&self, width: f32, (from, to): (f32, f32)) -> f32 {
        let at = |x: f32| pos2(x, 200.0);
        let button = |x: f32, pressed: bool| egui::Event::PointerButton {
            pos: at(x),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.panel(width, 0.0, vec![egui::Event::PointerMoved(at(from))]);
        self.panel(width, 0.0, vec![button(from, true)]);
        self.panel(width, 0.0, vec![egui::Event::PointerMoved(at(to))]);
        self.panel(width, 0.0, vec![button(to, false)])
    }
}

/// kde-breeze with the side bar's width `width`, as a patch writes it.
fn with_width(width: &str) -> Result<Theme, Box<dyn std::error::Error>> {
    patched(
        Preset::KdeBreeze,
        &format!("[widgets.sidebar]\nwidth = {width}\n"),
    )
}

/// A width that is a part of the window's is that part in every window, within its two bounds,
/// and again as the window's width changes, the user's own size kept while it does not. Read as
/// the width the panel opens at alone, the panel would stay as wide as in the first window.
#[test]
fn a_side_bars_share_of_the_window_follows_the_window() -> TestResult {
    let share = "{ fraction = { of_window = 0.25, least = 180.0, greatest = 280.0 } }";
    let window = Window::of(&with_width(share)?)?;
    assert_eq!(window.panel(1000.0, 0.0, vec![]), 250.0);
    assert_eq!(window.panel(1000.0, 0.0, vec![]), 250.0);
    assert_eq!(window.panel(800.0, 0.0, vec![]), 200.0, "narrower");
    assert_eq!(window.panel(400.0, 0.0, vec![]), 180.0, "the least");
    assert_eq!(window.panel(2000.0, 0.0, vec![]), 280.0, "the greatest");
    assert_eq!(window.drag(2000.0, (280.0, 320.0)), 320.0, "the user's own");
    assert_eq!(window.panel(1900.0, 0.0, vec![]), 320.0, "the same share");
    assert_eq!(window.panel(1000.0, 0.0, vec![]), 250.0, "another share");
    Ok(())
}

/// A window resized while the panel is hidden, and while it slides, gives it the new window's
/// share when it is shown whole again, and the user's own size is then kept as before. Counted
/// as given in a pass egui did not lay the panel out in, the width would be the old window's.
#[test]
fn a_hidden_side_bar_takes_the_new_windows_share() -> TestResult {
    let share = "{ fraction = { of_window = 0.25, least = 180.0, greatest = 280.0 } }";
    let window = Window::of(&with_width(share)?)?;
    let time = std::cell::Cell::new(0.0);
    let frame = |width: f32, mut open: bool| {
        time.set(time.get() + 0.02);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0))),
            time: Some(time.get()),
            ..Default::default()
        };
        let mut panel = None;
        let _ = pass(&window.ctx, input, |ui| {
            let side = egui::Panel::left("side").resizable(true);
            let stated = window.theme.sidebar.width;
            let side = crate::sidebar_panel(ui, side, ("side", 0.0), stated);
            panel = side
                .show_collapsible(ui, &mut open, |ui| ui.take_available_width())
                .map(|shown| shown.response.rect.width());
        });
        panel
    };
    let settled = |width: f32, open: bool| (0..60).map(|_| frame(width, open)).last().flatten();
    assert_eq!(settled(1000.0, true), Some(250.0));
    assert_eq!(settled(1000.0, false), None, "hidden");
    assert_eq!(settled(800.0, false), None);
    assert_eq!(settled(800.0, true), Some(200.0), "resized while hidden");
    let _ = (frame(800.0, false), frame(1000.0, false));
    assert_eq!(settled(1000.0, true), Some(250.0), "while it slid");
    Ok(())
}

/// A fixed width is the one the panel opens at, the room beside it on top, in every window; the
/// user's own stays as the window changes.
#[test]
fn a_side_bars_fixed_width_is_the_one_it_opens_at() -> TestResult {
    let theme = with_width("{ fixed = 230.0 }")?;
    assert_eq!(Window::of(&theme)?.panel(1000.0, 1.0, vec![]), 231.0);
    let window = Window::of(&theme)?;
    assert_eq!(window.panel(1000.0, 0.0, vec![]), 230.0);
    assert_eq!(window.drag(1000.0, (230.0, 260.0)), 260.0);
    assert_eq!(window.panel(700.0, 0.0, vec![]), 260.0);
    Ok(())
}

/// Under a theme that states no width the panel is as the application made it, egui's own.
#[test]
fn a_silent_theme_leaves_the_side_panel_alone() -> TestResult {
    let theme = Theme::preset(Preset::Windows11);
    let window = Window::of(&theme)?;
    assert_eq!(window.theme.sidebar.width, None, "the case");
    let mut own = 0.0;
    let _ = pass(&window.ctx, egui::RawInput::default(), |ui| {
        let side = egui::Panel::left("another").resizable(true);
        own = shown(ui, side);
    });
    assert_eq!(window.panel(1000.0, 1.0, vec![]), own);
    Ok(())
}
