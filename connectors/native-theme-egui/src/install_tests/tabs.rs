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

/// A text-only tab, egui's `Button` in a `Role::Tab` scope at least `tab.tab(NONE).min_size[0]`
/// wide as an application lays one, selected or not, under kde-breeze at 7, 10 and 14 pt (the
/// sizes K257 measured) and 1 and 2 pixels per point, is max(80, W + 16) wide, W its label's
/// width as egui lays it: Breeze's least tab width and its room of 8 a side, the padding 6.999
/// inside the selected tab's line 1.001, which every tab keeps, no line at rest (kde-more.md K257,
/// K252, K440; S §2). A short label is 80 wide, a long one its text and the room, its text 8 from the tab's
/// left edge. The scope pads the tab so; the label's natural width as Qt sizes it, in place of
/// egui's laid width, is the widgets crate's `tab::least_width` and `tab::label`.
#[test]
fn a_text_tab_is_its_label_and_breezes_padding_wide() -> Res<()> {
    let mut wrong = Vec::new();
    let (mut least, mut padded) = (0, 0);
    for points in [7.0, 10.0, 14.0] {
        let theme = breeze(points);
        let r = theme.resolve(&ThemeContext::light());
        let part = r.tab.tab(WidgetState::NONE);
        let min_width = part.min_size[0].ok_or("no least width")?;
        assert_eq!(
            (min_width, part.padding.left, part.padding.right),
            (80.0, 6.999, 6.999),
            "{points} pt: K257's least width and the padding inside the selected tab's line"
        );
        let side = 8.0;
        let atlas = theme_atlas(&theme)?;
        for ppp in [1.0, 2.0] {
            for words in ["One", "A tab whose label runs long"] {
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
                                ui.horizontal(|ui| {
                                    let button = egui::Button::new(words)
                                        .selected(selected)
                                        .min_size(egui::vec2(min_width, 0.0));
                                    tab = Some(ui.add(button));
                                });
                            });
                        }));
                    }
                    let at = format!("{points} pt at {ppp}, {words:?}, selected {selected}");
                    let (tab, out) = (tab.ok_or("the pass ran")?, out.ok_or("the pass ran")?);
                    let text = out
                        .shapes
                        .iter()
                        .find_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(text) if text.galley.text() == words => Some(text),
                            _ => None,
                        })
                        .ok_or_else(|| format!("{at}: no label painted"))?;
                    let label = text.galley.size().x;
                    let want = min_width.max(label + 2.0 * side);
                    if want == min_width {
                        least += 1;
                    } else {
                        padded += 1;
                    }
                    let width = tab.rect.width();
                    if (width - want).abs() > 0.001 {
                        wrong.push(format!("{at}: {width} wide, want {want} (W {label})"));
                    }
                    let from = text.pos.x - tab.rect.left();
                    if want != min_width && (from - side).abs() > 0.001 {
                        wrong.push(format!("{at}: the label {from} from the left, want {side}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(least > 0 && padded > 0, "least {least}, padded {padded}");
    Ok(())
}
