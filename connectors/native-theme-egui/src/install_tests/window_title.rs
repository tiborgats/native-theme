//! A window's title at the theme's place along its title bar (`window.title_place`,
//! `crate::window_title`).

use egui::{Color32, Rect, pos2, vec2};
use native_theme::{Direction, Preset, ResolvedTheme, ThemeContext};

use super::{TestResult, pass, patched, theme_atlas};

/// The theme whose title stands at `place`, as a patch names it; its own where `None`.
fn placed(
    place: Option<&str>,
    direction: Direction,
) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    let patch = match place {
        Some(place) => format!("[window]\ntitle_place = \"{place}\"\n"),
        None => String::new(),
    };
    let theme = patched(Preset::KdeBreeze, &patch)?;
    Ok(theme.resolve(&ThemeContext::light().with_direction(direction)))
}

/// A window 300 wide titled `title`, `own` handing it to egui as it is: its box, its id and its
/// title's text as painted.
fn shown(
    r: &ResolvedTheme,
    title: &str,
    own: bool,
) -> Result<(Rect, egui::Id, egui::epaint::TextShape), Box<dyn std::error::Error>> {
    let ctx = egui::Context::default();
    theme_atlas(&patched(Preset::KdeBreeze, "")?)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut window = None;
    let mut out = egui::FullOutput::default();
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            ..Default::default()
        };
        out = pass(&ctx, input, |ui| {
            let title = if own {
                egui::Atoms::new(title)
            } else {
                crate::window_title(r, title)
            };
            window = egui::Window::new(title)
                .default_width(300.0)
                .collapsible(false)
                .show(ui.ctx(), |ui| ui.set_min_height(50.0))
                .map(|shown| (shown.response.rect, shown.response.id));
        });
    }
    let (rect, id) = window.ok_or("no window")?;
    let visible = |text: &egui::epaint::TextShape| {
        let mut sections = text.galley.job.sections.iter();
        sections.any(|section| section.format.color != Color32::TRANSPARENT)
    };
    let text = out
        .shapes
        .into_iter()
        .find_map(|clipped| match clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == title && visible(&text) => Some(text),
            _ => None,
        })
        .ok_or("no title")?;
    Ok((rect, id, text))
}

/// From the window's left edge to its title and from the title to the right edge.
fn room(r: &ResolvedTheme, own: bool) -> Result<[f32; 2], Box<dyn std::error::Error>> {
    let (rect, _, text) = shown(r, "Title", own)?;
    let left = text.pos.x - rect.left();
    Ok([left, rect.width() - left - text.galley.size().x])
}

/// The title stands at the window's leading end or at its trailing one, as far from the edge in
/// both, and in the middle for `center`; from right to left the ends are the other ones. Without
/// `window_title` all stand in the middle; with the unseen atom that names the window on the
/// title's own side, a title on the right would stand a gap further from its edge.
#[test]
fn a_windows_title_stands_where_the_theme_says() -> TestResult {
    for (direction, ends) in [
        (Direction::Ltr, ["start", "end"]),
        (Direction::Rtl, ["end", "start"]),
    ] {
        let [left, right] = ends;
        let [before, after] = room(&placed(Some(left), direction)?, false)?;
        assert!(before < 0.25 * after, "{direction:?}: {before}, {after}");
        let mirrored = room(&placed(Some(right), direction)?, false)?;
        let apart = (mirrored[1] - before).abs() + (mirrored[0] - after).abs();
        assert!(apart < 2.5, "{direction:?}: {mirrored:?}, {before}");
        // kde-breeze's own place is the middle (kde-more.md K915)
        for place in [Some("center"), None] {
            let [before, after] = room(&placed(place, direction)?, false)?;
            assert!((before - after).abs() < 2.5, "{place:?}: {before}, {after}");
        }
    }
    Ok(())
}

/// A theme that states no place (material-3) leaves the title as egui places it.
#[test]
fn a_silent_theme_leaves_the_title_to_egui() -> TestResult {
    let r = patched(Preset::Material3, "")?.resolve(&ThemeContext::light());
    assert_eq!(r.window.title_place, None, "the case");
    assert_eq!(room(&r, false)?, room(&r, true)?);
    Ok(())
}

/// The width of a window 300 wide titled "Title" once collapsed, `own` handing the title to egui
/// as it is.
fn collapsed(r: &ResolvedTheme, own: bool) -> Result<f32, Box<dyn std::error::Error>> {
    use egui::collapsing_header::CollapsingState;
    let ctx = egui::Context::default();
    theme_atlas(&patched(Preset::KdeBreeze, "")?)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut window = None;
    for n in 0..60_u8 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(0.05 * f64::from(n)),
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            let title = if own {
                egui::Atoms::new("Title")
            } else {
                crate::window_title(r, "Title")
            };
            window = egui::Window::new(title)
                .default_width(300.0)
                .show(ui.ctx(), |ui| ui.set_min_size(vec2(280.0, 50.0)))
                .map(|shown| (shown.response.rect.width(), shown.response.layer_id.id));
        });
        if n == 5 {
            let (open, id) = window.ok_or("no window")?;
            assert!(open > 270.0, "{open}");
            let state = CollapsingState::load(&ctx, id.with("collapsing"));
            let mut state = state.ok_or("no state")?;
            state.set_open(false);
            state.store(&ctx);
        }
    }
    Ok(window.ok_or("no window")?.0)
}

/// A collapsed window is as wide as its title and its button, as egui's own but for the one gap
/// more of the unseen atom that names it; filling the room there is, the placed title would
/// keep it as wide as it was open.
#[test]
fn a_collapsed_window_is_as_wide_as_its_placed_title() -> TestResult {
    for place in ["start", "end"] {
        let r = placed(Some(place), Direction::Ltr)?;
        let (own, placed) = (collapsed(&r, true)?, collapsed(&r, false)?);
        assert!(own < 200.0, "the case: {own}");
        assert!((placed - own).abs() < 20.0, "{place}: {placed}, {own}");
    }
    Ok(())
}

/// A title longer than its room is cut there and the window as wide as with a short one; each
/// title still makes a window of its own, named by it. With the placed text alone among the
/// title's atoms every window without an id would be the same one, without a name.
#[test]
fn a_placed_title_keeps_the_windows_width_id_and_name() -> TestResult {
    let r = placed(Some("start"), Direction::Ltr)?;
    let long = "A title much longer than the window is wide ".repeat(4);
    let (short_box, short_id, _) = shown(&r, "Title", false)?;
    let (long_box, long_id, text) = shown(&r, &long, false)?;
    assert!((long_box.width() - short_box.width()).abs() < 1.0);
    assert!(text.galley.elided, "{:?}", text.galley.size());
    assert!(text.pos.x + text.galley.size().x <= long_box.right());
    assert_ne!(short_id, long_id);
    assert_eq!(shown(&r, "Title", true)?.1, short_id);
    let title = crate::window_title(&r, "Title");
    assert_eq!(title.text().as_deref(), Some("Title"));
    Ok(())
}
