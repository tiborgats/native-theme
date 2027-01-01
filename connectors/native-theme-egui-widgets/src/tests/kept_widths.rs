//! The widths `text::qt_width` keeps from pass to pass.

use std::sync::Arc;

use super::*;

use native_theme_egui::fonts::{FontBytes, FontPlan};
use native_theme_egui::native_theme::{ListKind, ListQuery, ListVariant, WidgetState};

use crate::text::{QtWidth, kept_widths, qt_width};

/// A pass of `ctx` at `time` that asks for the natural width of one label in `font`: the width,
/// and what is kept after it ([`kept_widths`]).
fn measured(ctx: &egui::Context, font: &egui::FontId, time: f64) -> (Option<f32>, (usize, usize)) {
    let mut width = None;
    let _ = pass(ctx, at(time), |ui| {
        width = qt_width(ui.ctx(), font, "Modified date", QtWidth::Natural);
    });
    (width, kept_widths(ctx))
}

/// A label measured in a family an atlas named (kde-breeze's bold title, in a face of its own) is
/// not shaped again in the next pass: the width kept is found again and moves to this pass's.
/// Found by the `FontData` the family's definitions hold, made anew at each call, it was measured
/// in every pass, and the last pass's width stood beside the new one.
#[test]
fn a_width_in_a_family_an_atlas_named_is_kept() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let label = |state| {
        light
            .list
            .header_label(ListQuery::new(state).variant(ListKind {
                variant: ListVariant::Table,
                alternate: false,
            }))
    };
    let (rest, bold) = (label(WidgetState::NONE), label(WidgetState::SELECTED));
    let own = egui::FontDefinitions::default();
    let bytes = |name: &str| FontBytes::Shared(Arc::from(own.font_data[name].bytes()));
    let plan = FontPlan::new()
        .face(&rest.family, rest.weight, rest.style, bytes("Ubuntu-Light"))
        .face(&bold.family, bold.weight, bold.style, bytes("Hack"));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(plan)
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let font = egui::FontId::new(13.0, atlas.font_family(&bold));
    assert!(
        matches!(font.family, egui::FontFamily::Name(_)),
        "the case: {font:?}"
    );
    let ctx = installed_atlas(&atlas);
    let (first, kept) = measured(&ctx, &font, 1.0);
    assert!(first.is_some(), "not measured");
    assert_eq!(kept, (1, 0), "the first pass");
    for time in [1.1, 1.2] {
        let (again, kept) = measured(&ctx, &font, time);
        assert_eq!(again, first, "at {time}");
        assert_eq!(kept, (1, 0), "measured again at {time}");
    }
    Ok(())
}

/// A width is not kept where the application replaces the data of a face under the same name,
/// the second of the family's too, which may draw a letter the first has not: kept by the first
/// one's data alone, it was the old face's.
#[test]
fn a_width_follows_every_face_of_its_family() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let font = crate::text::button_font(&ctx.style_of(egui::Theme::Light));
    let _ = pass(&ctx, at(0.0), |_| {});
    let own = egui::FontDefinitions::default();
    let with_second = |face: &str| -> Result<egui::FontDefinitions, String> {
        let mut defs = ctx.fonts(|f| f.definitions().clone());
        let data = own.font_data.get(face).ok_or("no such face")?;
        defs.font_data.insert("second".to_owned(), data.clone());
        let names = defs.families.get_mut(&font.family).ok_or("no family")?;
        names.retain(|name| name != "second");
        names.insert(1, "second".to_owned());
        Ok(defs)
    };
    ctx.set_fonts(with_second("Hack")?);
    let _ = pass(&ctx, at(0.5), |_| {});
    let (first, kept) = measured(&ctx, &font, 1.0);
    assert!(first.is_some(), "not measured");
    assert_eq!(kept, (1, 0), "the first pass");
    assert_eq!(measured(&ctx, &font, 1.1).1, (1, 0), "kept");
    ctx.set_fonts(with_second("Ubuntu-Light")?);
    let _ = pass(&ctx, at(1.2), |_| {});
    let (_, kept) = measured(&ctx, &font, 1.3);
    assert_eq!(kept, (1, 1), "the width of the old second face kept");
    Ok(())
}
