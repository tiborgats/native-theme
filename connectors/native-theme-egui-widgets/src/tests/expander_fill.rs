//! The fill of an expander's header, at rest and in its states.

use super::*;

use native_theme_egui::native_theme::WidgetState as S;

/// The fill painted over an expander's header, as large as it, in the last of the passes fed
/// `inputs`; `None` where no rectangle but a transparent one is.
fn header_fill(
    theme: &NtTheme,
    enabled: bool,
    inputs: impl Fn(egui::Pos2) -> Vec<egui::RawInput>,
) -> Option<egui::Color32> {
    let ctx = installed_still(theme);
    let show = |ui: &mut egui::Ui| {
        Expander::new("Details")
            .enabled(enabled)
            .show(ui, |_| ())
            .header_response
    };
    let (mut out, header) = response(&ctx, at(0.0), show);
    for input in inputs(header.rect.center()) {
        out = response(&ctx, input, show).0;
    }
    rects(&out)
        .iter()
        .find(|b| b.rect == header.rect && b.fill != egui::Color32::TRANSPARENT)
        .map(|b| b.fill)
}

/// Where a theme fills the resting header its fill lies under the title at rest, hovered,
/// pressed and disabled, each state's own where a rule states one and the resting one where none
/// does: Windows 11's card (`docs/platform-facts.md` §2.27), and kde-breeze patched, whose
/// header has none. Read at `DISABLED` alone, and hovered and pressed from the role's cell, the
/// resting header had no fill and the patched theme's states had egui's own.
#[test]
fn the_headers_fill_is_drawn_at_rest_and_in_every_state() -> TestResult {
    let red = |rules: &str| {
        let base = "[[widgets.expander.rules]]\nstates = []\nheader.fill = \"#ff0000\"\n";
        patched_theme(Preset::KdeBreeze, &format!("{base}{rules}"))
    };
    let pressed = "[[widgets.expander.rules]]\nstates = [\"pressed\"]\nheader.fill = \"#0000ff\"\n";
    for (name, theme) in [
        ("windows-11", NtTheme::preset(Preset::Windows11)),
        ("one fill", red("")),
        ("a pressed fill", red(pressed)),
    ] {
        let r = light(&theme);
        let stated = |state| {
            native_theme_egui::fill_of(&r.expander.header(state), "expander.header")
                .ok()
                .flatten()
                .ok_or(format!("{name}: the theme fills no header at {state:?}"))
        };
        let rest = header_fill(&theme, true, |_| vec![idle()]);
        assert_eq!(rest, Some(stated(S::NONE)?), "{name}, at rest");
        let hover = header_fill(&theme, true, |p| vec![moved(p), moved(p)]);
        assert_eq!(hover, Some(stated(S::HOVER)?), "{name}, hovered");
        let press = header_fill(&theme, true, |p| vec![moved(p), pointer(p, true)]);
        assert_eq!(press, Some(stated(S::PRESSED)?), "{name}, pressed");
        // a disabled header is the same colour faded by the scope's `disabled_alpha`, if any
        let off = header_fill(&theme, false, |_| vec![idle()]);
        assert!(off.is_some(), "{name}: no fill on a disabled header");
    }
    Ok(())
}

/// A theme that fills no resting header draws none there: kde-breeze's, and adwaita's row on its
/// card, whose hovered fill stays the one its rule states.
#[test]
fn a_header_without_a_fill_has_none_at_rest() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let rest = header_fill(&NtTheme::preset(preset), true, |_| vec![idle()]);
        assert_eq!(rest, None, "{preset:?}");
    }
    let theme = NtTheme::preset(Preset::Adwaita);
    let part = light(&theme).expander.header(S::HOVER);
    let want = native_theme_egui::fill_of(&part, "expander.header(HOVER).fill")
        .ok()
        .flatten()
        .ok_or("adwaita states no hovered fill")?;
    let hover = header_fill(&theme, true, |p| vec![moved(p), moved(p)]);
    assert_eq!(hover, Some(want));
    Ok(())
}
