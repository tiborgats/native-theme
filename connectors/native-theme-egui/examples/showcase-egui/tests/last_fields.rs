//! What the showcase draws of the model's last fields itself, as neither egui nor the companion
//! crate does (the 0.8.4 spec, §2.1): each stated by a patch and read in what is drawn.

use super::*;

/// The atlas's theme with `patch`, a file of the patch format, laid over it.
fn open_with(page: Page, patch: &'static str) -> Result<Harness<'static, App>, String> {
    let read = native_theme::ThemePatch::from_toml(patch).map_err(|e| e.to_string())?;
    let (harness, _) = open_patched(page, egui::Theme::Light, "kde-breeze", |_| Some(read))?;
    Ok(harness)
}

/// The place of the widget recorded as `kind`.
fn place(harness: &Harness<'_, App>, kind: &str) -> Result<egui::Rect, String> {
    (harness.state().registry.records().iter())
        .find(|record| record.info.kind == kind)
        .map(|record| record.rect)
        .ok_or_else(|| format!("no {kind} recorded"))
}

/// A message's icon is drawn in the theme's colour where the theme draws it in one, as
/// windows-11's disc, whose symbol is then the set's own picture on it, in its own colour;
/// kde-breeze's stays as its icon theme draws it, and no other set has a picture to lay on one.
/// Without the code the disc is a plain square of the text's colour, and nothing stands on it.
#[test]
fn a_messages_icon_is_a_disc_with_its_symbol() {
    use crate::chrome::Picture;
    use native_theme::icons::{IconSet, message_symbol_name};
    use native_theme::{Preset, StatusKind, Theme, ThemeContext};
    use native_theme_egui::to_color32;
    for kind in [
        StatusKind::Error,
        StatusKind::Warning,
        StatusKind::Success,
        StatusKind::Information,
    ] {
        let of = |preset| {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            (r.message.icon(kind), r.message.symbol(kind))
        };
        let (icon, symbol) = of(Preset::Windows11);
        for style in [&icon, &symbol] {
            let stated = Some(Picture {
                size: style.size,
                colour: Some(to_color32(style.color)),
            });
            assert_eq!(Picture::of(style), stated, "{kind:?}");
        }
        assert_ne!(icon.color, symbol.color, "{kind:?}");
        assert!(message_symbol_name(kind, IconSet::SegoeFluent).is_some());
        assert_eq!(message_symbol_name(kind, IconSet::Material), None);
        let (icon, symbol) = of(Preset::KdeBreeze);
        assert_eq!(Picture::of(&icon).map(|p| p.colour), Some(None), "{kind:?}");
        assert_eq!(Picture::of(&symbol), None, "{kind:?}");
    }
}

/// The text of the theme error's message is where `message.label_align` has it: in the middle of
/// what the icon leaves, or at its end; at its start where the theme states none or `start`.
/// Without the code it stands at the start in all four.
#[test]
fn a_message_s_text_stands_where_the_theme_says() -> Result<(), String> {
    let mut places = Vec::new();
    for patch in [
        "",
        "[widgets.message]\nlabel_align = \"start\"\n",
        "[widgets.message]\nlabel_align = \"center\"\n",
        "[widgets.message]\nlabel_align = \"end\"\n",
    ] {
        let mut harness = open_with(Page::Basic, patch)?;
        harness.state_mut().theme_error = Some("an error".to_owned());
        harness.run_steps(SETTLE);
        places.push(place(&harness, "theme error text")?);
    }
    let &[silent, start, center, end] = &places[..] else {
        return Err("four places".to_owned());
    };
    assert_eq!(silent, start);
    let far = end.left() - start.left();
    assert!(far > 100.0, "the message is much wider than its text");
    let middle = center.left() - start.left();
    assert!((middle - 0.5 * far).abs() <= 1.0, "{middle} of {far}");
    assert!((end.width() - start.width()).abs() <= 1.0);
    Ok(())
}
