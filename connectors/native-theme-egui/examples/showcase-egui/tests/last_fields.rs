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
