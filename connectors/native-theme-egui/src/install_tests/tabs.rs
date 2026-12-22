//! A tab in an application's own `Role::Tab` scope at every font size (kde-more.md K252).

use native_theme::{FontSize, OsFont, Preset, SystemOverrides, Theme, ThemeContext, WidgetState};

use super::{pass, theme_atlas};
use crate::{NativeThemeUiExt, Role, RoleVariant};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The general font's sizes K252 measured, and 10.5 pt, in points.
const POINTS: [f32; 9] = [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0];

/// The scales K252 measured, in pixels per point.
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// The layouts an application lays a tab in: a row as `Ui::horizontal`'s, and right to left;
/// top down as `Ui::vertical`'s, centred and justified; bottom up. egui centres a button's content
/// in it by the `Ui`'s vertical alignment (`Layout::align2`, which `AtomLayout` takes where the
/// button's style states none), the main alignment of a top-down layout, `Align::Center` unless
/// the application sets another, and the cross alignment of a row.
fn layouts() -> [(&'static str, egui::Layout); 6] {
    use egui::{Align, Layout};
    [
        ("a row", Layout::left_to_right(Align::Center)),
        ("a row right to left", Layout::right_to_left(Align::Center)),
        ("top down", Layout::top_down(Align::Min)),
        ("top down centred", Layout::top_down(Align::Center)),
        ("top down justified", Layout::top_down_justified(Align::Min)),
        ("bottom up", Layout::bottom_up(Align::Min)),
    ]
}

/// kde-breeze on a system whose font is `points` large.
fn breeze(points: f32) -> Theme {
    let mut system = SystemOverrides::default();
    system.ui_font = Some(OsFont::new(
        None,
        Some(FontSize::Pt(points)),
        None,
        None,
        None,
    ));
    Theme::preset(Preset::KdeBreeze).with_system_overrides(system)
}

/// A tab, egui's `Button` in a `Role::Tab` scope as an application lays one, selected or not,
/// under kde-breeze at 7 to 14 pt and 1, 1.25, 1.5 and 2 pixels per point, is Breeze's height,
/// H = max(30, F + 8) with F the font height (kde-more.md K252; F the line kde-breeze states for
/// a field's text, K253), its label's text centred in it to within a device pixel, in a row and
/// top down ([`layouts`]). The scope's half-point padding made it 31 at 8 pt.
#[test]
fn a_tab_in_its_scope_is_breezes_height_at_every_size() -> Res<()> {
    let mut wrong = Vec::new();
    for points in POINTS {
        let theme = breeze(points);
        let r = theme.resolve(&ThemeContext::light());
        let font_height = r.input.text(WidgetState::NONE).line_height;
        let want = (font_height + 8.0).max(30.0);
        let atlas = theme_atlas(&theme)?;
        for (ppp, (name, layout)) in SCALES
            .into_iter()
            .flat_map(|ppp| layouts().map(|layout| (ppp, layout)))
        {
            for selected in [true, false] {
                let ctx = egui::Context::default();
                atlas.install(&ctx);
                ctx.set_theme(egui::Theme::Light);
                ctx.set_pixels_per_point(ppp);
                let mut tab = None;
                let mut out = None;
                for _ in 0..3 {
                    out = Some(pass(&ctx, egui::RawInput::default(), |ui| {
                        ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                            ui.with_layout(layout, |ui| {
                                tab = Some(ui.add(egui::Button::new("First").selected(selected)));
                            });
                        });
                    }));
                }
                let at = format!("{points} pt at {ppp} in {name}, selected {selected}");
                let (tab, out) = (tab.ok_or("the pass ran")?, out.ok_or("the pass ran")?);
                let height = tab.rect.height();
                if height != want {
                    wrong.push(format!(
                        "{at}: {height} high, want {want} (F {font_height})"
                    ));
                }
                let text = out
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) if text.galley.text() == "First" => Some(text),
                        _ => None,
                    })
                    .ok_or_else(|| format!("{at}: no label painted"))?;
                let above = text.pos.y - tab.rect.top();
                let below = tab.rect.bottom() - (text.pos.y + text.galley.size().y);
                if (above - below).abs() * ppp > 1.0 {
                    wrong.push(format!(
                        "{at}: the label {above} below the top, {below} above the bottom"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}
