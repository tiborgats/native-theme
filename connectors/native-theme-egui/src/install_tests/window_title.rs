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
        let [before, after] = room(&placed(Some("center"), direction)?, false)?;
        assert!((before - after).abs() < 2.5, "{before}, {after}");
    }
    Ok(())
}

/// A theme that states no place leaves the title as egui places it.
#[test]
fn a_silent_theme_leaves_the_title_to_egui() -> TestResult {
    let r = placed(None, Direction::Ltr)?;
    assert_eq!(r.window.title_place, None, "the case");
    assert_eq!(room(&r, false)?, room(&r, true)?);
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
