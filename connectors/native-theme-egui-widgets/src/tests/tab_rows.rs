//! A tab's label on Qt's baseline row (`tab::label_on_row`, kde-more.md K259), and a text-only
//! tab's width (`tab::least_width`, K257).

use super::*;

use native_theme_egui::native_theme::{ResolvedTheme, WidgetState};

use super::rows::{breeze, row_of};
use crate::tab::{label, label_on_row, least_width};

/// The room round a resting tab's label, top, right, bottom, left: the tab's padding and, side by
/// side, the width of the selected tab's line, whose room every tab keeps (S §2, `TabWidget`).
fn room(r: &ResolvedTheme) -> [f32; 4] {
    let padding = r.tab.tab(WidgetState::NONE).padding;
    let line = native_theme_egui::convert::part_line_widths(&r.tab.tab(WidgetState::SELECTED));
    let [top, right, bottom, left] = line;
    [
        padding.top + top,
        padding.right + right,
        padding.bottom + bottom,
        padding.left + left,
    ]
}

/// The scales K259 measured at.
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// The tab's tops in the window K259 measured at, in logical pixels.
const TOPS: [f32; 5] = [0.0, 37.0, 38.0, 39.0, 40.0];

/// K259's device rows of a `QTabBar`'s first tab's baseline, "First", at each of its sizes in
/// points, by scale ([`SCALES`]) and the tab's top ([`TOPS`]): `kde-measure/tab-label-rows/`
/// (Breeze 6.8.4, Qt 6.12.1, offscreen, light; 540 readings of 540, the bar's three tabs alike).
const ROWS: [(f32, [[f32; 5]; 4]); 9] = [
    (
        7.0,
        [
            [18.0, 55.0, 56.0, 57.0, 58.0],
            [23.0, 69.0, 71.0, 72.0, 73.0],
            [28.0, 83.0, 85.0, 86.0, 88.0],
            [37.0, 111.0, 113.0, 115.0, 117.0],
        ],
    ),
    (
        8.0,
        [
            [19.0, 56.0, 57.0, 58.0, 59.0],
            [24.0, 70.0, 72.0, 73.0, 74.0],
            [29.0, 84.0, 86.0, 87.0, 89.0],
            [39.0, 113.0, 115.0, 117.0, 119.0],
        ],
    ),
    (
        9.0,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [25.0, 71.0, 72.0, 73.0, 75.0],
            [29.0, 85.0, 86.0, 88.0, 89.0],
            [39.0, 113.0, 115.0, 117.0, 119.0],
        ],
    ),
    (
        10.0,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [25.0, 71.0, 73.0, 74.0, 75.0],
            [30.0, 86.0, 87.0, 89.0, 90.0],
            [40.0, 114.0, 116.0, 118.0, 120.0],
        ],
    ),
    (
        10.5,
        [
            [20.0, 57.0, 58.0, 59.0, 60.0],
            [26.0, 72.0, 73.0, 74.0, 76.0],
            [31.0, 86.0, 88.0, 89.0, 91.0],
            [41.0, 115.0, 117.0, 119.0, 121.0],
        ],
    ),
    (
        11.0,
        [
            [21.0, 58.0, 59.0, 60.0, 61.0],
            [26.0, 72.0, 74.0, 75.0, 76.0],
            [31.0, 87.0, 88.0, 90.0, 91.0],
            [42.0, 116.0, 118.0, 120.0, 122.0],
        ],
    ),
    (
        12.0,
        [
            [21.0, 58.0, 59.0, 60.0, 61.0],
            [27.0, 73.0, 74.0, 75.0, 77.0],
            [32.0, 87.0, 89.0, 90.0, 92.0],
            [42.0, 116.0, 118.0, 120.0, 122.0],
        ],
    ),
    (
        13.5,
        [
            [23.0, 60.0, 61.0, 62.0, 63.0],
            [29.0, 75.0, 76.0, 77.0, 79.0],
            [34.0, 90.0, 91.0, 93.0, 94.0],
            [46.0, 120.0, 122.0, 124.0, 126.0],
        ],
    ),
    (
        14.0,
        [
            [24.0, 61.0, 62.0, 63.0, 64.0],
            [30.0, 77.0, 78.0, 79.0, 80.0],
            [37.0, 92.0, 94.0, 95.0, 97.0],
            [49.0, 123.0, 125.0, 127.0, 129.0],
        ],
    ),
];

/// The layouts a tab is laid in: an `Area`'s own, top down, which centres a button's label; and
/// a row as high as the tab aligned to its top and to its bottom, where egui lays the label at
/// the button's top or bottom, the room its whole-point padding leaves all on one side.
fn layouts() -> [(&'static str, Option<egui::Layout>); 3] {
    use egui::{Align, Layout};
    [
        ("an area", None),
        (
            "a row aligned to its top",
            Some(Layout::left_to_right(Align::Min)),
        ),
        (
            "a row aligned to its bottom",
            Some(Layout::left_to_right(Align::Max)),
        ),
    ]
}

/// A tab, egui's `Button` in the `Role::Tab` scope, laid with its top `top` down the window in
/// `layout` ([`layouts`]), in a row `high` tall, its label on its row by [`label_on_row`],
/// selected or not, after three passes at `ppp`.
fn tab(
    theme: &NtTheme,
    (ppp, top): (f32, f32),
    (layout, high): (Option<egui::Layout>, f32),
    selected: bool,
) -> (egui::FullOutput, egui::Response) {
    rows::settled(theme, ppp, |ui| {
        egui::Area::new(egui::Id::unique("tab"))
            .fixed_pos(egui::pos2(0.0, top))
            .show(ui.ctx(), |ui| {
                ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                    let add = |ui: &mut egui::Ui| {
                        label_on_row(ui, selected, |ui| {
                            ui.add(egui::Button::new("First").selected(selected))
                        })
                    };
                    match layout {
                        None => add(ui),
                        Some(layout) => {
                            let size = egui::vec2(ui.available_width(), high);
                            ui.allocate_ui_with_layout(size, layout, add).inner
                        }
                    }
                })
                .inner
            })
            .inner
    })
}

/// A tab's label has its baseline on K259's device row at 7 to 14 pt, scales 1, 1.25, 1.5 and 2,
/// with the tab's top 0, 37, 38, 39 and 40 down the window, selected or not, in an area and in a
/// row aligned to its top or its bottom ([`layouts`]): Qt centres the label on the font's ascent
/// and descent, floor(D × (y + H / 2 + `centre_baseline`) + ½), where egui centres its text line,
/// a device row off in some of them, or lays it at the top or the bottom of the tab in such a
/// row. egui lays an area on its own grid
/// (37 at 1.25 at 36.8125), so where the tab does not stand at the measured top, its label is on
/// the row the rule gives from the top its frame is painted at, the whole pixel nearest to that.
#[test]
fn a_tabs_label_stands_on_qts_row() -> TestResult {
    let mut wrong = Vec::new();
    let (mut moved, mut measured) = (0, 0);
    for (points, by_scale) in ROWS {
        let theme = breeze(points);
        let r = light(&theme);
        let (part, label) = (r.tab.tab(WidgetState::NONE), r.tab.label(WidgetState::NONE));
        let least = part.min_size[1].ok_or("no least height")?;
        let [above, _, under, _] = room(&r);
        let high = (above + label.line_height + under).max(least);
        let below = label.centre_baseline.ok_or("no baseline offset")?;
        for (ppp, rows) in SCALES.into_iter().zip(by_scale) {
            let tabs = TOPS.into_iter().zip(rows).flat_map(|top| {
                let laid = layouts().into_iter().map(move |layout| (top, layout));
                laid.flat_map(|(top, layout)| [false, true].map(|selected| (top, layout, selected)))
            });
            for ((top, table), (name, layout), selected) in tabs {
                let (out, tab) = tab(&theme, (ppp, top), (layout, high), selected);
                let (laid, tall) = (tab.rect.top(), tab.rect.height());
                if tall != high || (laid - top).abs() * ppp >= 1.0 {
                    wrong.push(format!(
                        "{points} pt at {ppp}, top {top} in {name}: the tab at {laid}, \
                         {tall} tall, not {high}"
                    ));
                    continue;
                }
                let want = if laid == top {
                    measured += 1;
                    table
                } else {
                    let painted = (laid * ppp).round() / ppp;
                    (ppp * (painted + 0.5 * high + below) + 0.5).floor()
                };
                let text = painted_text(&out, "First")?;
                let row = row_of(&text, ppp);
                if (row - want).abs() > 0.01 {
                    wrong.push(format!(
                        "{points} pt at {ppp}, top {top} in {name}, selected {selected}: on row \
                         {row}, not {want}"
                    ));
                }
                let own = tab.rect.center().y - 0.5 * text.galley.size().y;
                moved += usize::from((text.pos.y - own).abs() * ppp > 0.51);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(moved > 0, "egui's own rows all along");
    assert!(
        measured > ROWS.len() * TOPS.len(),
        "too few of K259's tops checked: {measured}"
    );
    Ok(())
}

/// A text-only tab, egui's `Button` of [`label`] in the `Role::Tab` scope at least
/// [`least_width`] wide, under kde-breeze at 7, 10 and 14 pt (the sizes K257 measured) and scales
/// 1, 1.25 and 2, selected or not, is max(80, W + 16) wide: Breeze's least tab width, and its
/// label's natural width W as Qt sizes it (`native_theme_egui::fonts::natural_width`, K257), not
/// egui's laid width, in its room of 8 a side (the padding 7 inside the selected tab's line 1,
/// which every tab keeps; no line at rest), where egui lays the label a fraction of a pixel wider
/// than W too. An `&` counts as egui draws it.
#[test]
fn a_text_tab_is_its_labels_natural_width_and_padding_wide() -> TestResult {
    let labels = ["One", "Second", "tOsmK oqL19l; 7FEiKő", "Save & Close"];
    let mut wrong = Vec::new();
    let (mut least, mut padded, mut unlike_eguis, mut wider) = (0, 0, 0, 0);
    for points in [7.0, 10.0, 14.0] {
        let theme = breeze(points);
        let r = light(&theme);
        let part = r.tab.tab(WidgetState::NONE);
        let min_width = part.min_size[0].ok_or("no least width")?;
        let [_, right, _, left] = room(&r);
        let sides = left + right;
        assert_eq!((min_width, sides), (80.0, 16.0), "{points} pt: K257's");
        for ppp in [1.0, 1.25, 2.0] {
            for words in labels {
                for selected in [false, true] {
                    let mut ctx = None;
                    let (out, tab) = rows::settled(&theme, ppp, |ui| {
                        ctx = Some(ui.ctx().clone());
                        ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                            ui.horizontal(|ui| {
                                let wide = least_width(ui, words).unwrap_or_default();
                                let button = egui::Button::new(label(ui, words))
                                    .selected(selected)
                                    .min_size(egui::vec2(wide, 0.0));
                                ui.add(button)
                            })
                            .inner
                        })
                        .inner
                    });
                    let ctx = ctx.ok_or("no pass")?;
                    let text = painted_text(&out, words)?;
                    let font = (text.galley.job.sections.first())
                        .map(|section| section.format.font_id.clone())
                        .ok_or("no section")?;
                    let shown = words.replace('&', "&&");
                    let natural = ctx
                        .fonts(|f| {
                            native_theme_egui::fonts::natural_width(
                                f.definitions(),
                                &font,
                                &shown,
                                ppp,
                            )
                        })
                        .ok_or_else(|| format!("{words:?}: no natural width"))?;
                    let laid = text.galley.size().x;
                    unlike_eguis += usize::from((natural - laid).abs() > 0.01);
                    let want = min_width.max(natural + sides);
                    wider += usize::from(want > min_width && laid > natural + 0.001);
                    if want == min_width {
                        least += 1;
                    } else {
                        padded += 1;
                    }
                    let width = tab.rect.width();
                    if (width - want).abs() > 0.001 {
                        wrong.push(format!(
                            "{points} pt at {ppp}, {words:?}, selected {selected}: {width} wide, \
                             want {want} (W {natural})"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(least > 0 && padded > 0, "least {least}, padded {padded}");
    assert!(
        unlike_eguis > 0,
        "the natural width is egui's own all along"
    );
    assert!(wider > 0, "egui lays no label wider than W in a padded tab");
    Ok(())
}

/// A label's natural width the crate keeps from pass to pass (`text::qt_width`) is measured again
/// where the application replaces the data of the face heading the label's family under the same
/// name (`Context::set_fonts`), here with the monospace family's face: the new face's width, not
/// the old one's.
#[test]
fn a_kept_width_follows_a_face_replaced_under_its_name() -> TestResult {
    use crate::text::{QtWidth, qt_width};
    let words = "tOsmK oqL19l; 7FEiKő";
    let ctx = installed_still(&breeze(10.0));
    let font = crate::text::button_font(&ctx.style_of(egui::Theme::Light));
    let measured = |ctx: &egui::Context, time: f64| {
        let mut width = None;
        let _ = pass(ctx, at(time), |ui| {
            width = qt_width(ui.ctx(), &font, words, QtWidth::Natural);
        });
        let fresh = ctx
            .fonts(|f| native_theme_egui::fonts::natural_width(f.definitions(), &font, words, 1.0));
        (width, fresh)
    };
    let (before, fresh) = measured(&ctx, 1.0);
    assert!(before.is_some() && before == fresh, "{before:?} {fresh:?}");
    let mut defs = ctx.fonts(|f| f.definitions().clone());
    let face = defs.families[&font.family][0].clone();
    let other = defs.families[&egui::FontFamily::Monospace][0].clone();
    let data = defs.font_data[&other].clone();
    defs.font_data.insert(face, data);
    ctx.set_fonts(defs);
    let _ = pass(&ctx, at(1.1), |_| {});
    let (after, fresh) = measured(&ctx, 1.2);
    assert_ne!(fresh, before, "the monospace face measures the label alike");
    assert_eq!(after, fresh, "the old face's width kept");
    Ok(())
}

/// Qt's measure of a text is the theme's `typography.text_metrics`, not an installed theme's
/// alone: under adwaita, which states none, the connector's Qt widths (`text::qt_width`, which
/// a tab's natural width, a drop-down's rows and a text tool button's spaces read) give `None`,
/// and a text-only tab is egui's laid width of its label in its padding; with
/// `qt_font_metrics` stated by a patch, each is the core's (`native_theme_egui::fonts`), and the
/// tab is its label's natural width in its padding (K251, K257, K258); at scales 1 and 1.25.
#[test]
fn a_text_is_measured_as_qt_measures_it_where_the_theme_states_it() -> TestResult {
    use crate::text::{QtWidth, qt_width};
    let words = "tOsmK oqL19l; 7FEiK";
    let mut unlike = 0;
    for stated in [false, true] {
        let metrics = if stated {
            "[typography]\ntext_metrics = \"qt_font_metrics\"\n"
        } else {
            "[typography]\n"
        };
        let theme = patched_theme(Preset::Adwaita, metrics);
        let least = light(&theme).tab.tab(WidgetState::NONE).min_size[0];
        for ppp in [1.0, 1.25] {
            let case = format!("{stated} at {ppp}");
            let mut seen = None;
            let (out, tab) = rows::settled(&theme, ppp, |ui| {
                ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                    let font = crate::text::button_font(ui.style());
                    let ctx = ui.ctx().clone();
                    let ours = [QtWidth::Bounding, QtWidth::Natural, QtWidth::Space]
                        .map(|rule| qt_width(&ctx, &font, words, rule));
                    let core = ctx.fonts(|f| {
                        let defs = f.definitions();
                        [
                            native_theme_egui::fonts::bounding_width(defs, &font, words, ppp),
                            native_theme_egui::fonts::natural_width(defs, &font, words, ppp),
                            native_theme_egui::fonts::space_advance(defs, &font),
                        ]
                    });
                    let margin =
                        crate::scope::button_margin(ui.style(), &ui.visuals().widgets.inactive);
                    seen = Some((ours, core, margin.sum().x));
                    let wide = least_width(ui, words).unwrap_or_default();
                    ui.add(egui::Button::new(label(ui, words)).min_size(egui::vec2(wide, 0.0)))
                })
                .inner
            });
            let (ours, core, sides) = seen.ok_or("no pass")?;
            let text = painted_text(&out, words)?;
            let natural = core[1].ok_or_else(|| format!("{case}: the core reaches the face"))?;
            let measured = if stated {
                assert_eq!(ours, core, "{case}: the core's widths");
                natural
            } else {
                assert_eq!(ours, [None; 3], "{case}: no Qt width");
                text.galley.size().x
            };
            unlike += usize::from((natural - text.galley.size().x).abs() > 0.01);
            let want = least.map_or(measured + sides, |least| least.max(measured + sides));
            assert!(
                (tab.rect.width() - want).abs() < 0.001,
                "{case}: {} wide, want {want}",
                tab.rect.width()
            );
        }
    }
    assert!(unlike > 0, "Qt's natural width and egui's differ somewhere");
    Ok(())
}
