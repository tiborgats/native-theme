//! Each bundled palette over each preset, in the palette's own scheme
//! (docs/todo.md, backlog 3649). These themes have no snapshot: with the
//! environment variable [`FOLDER`] naming a folder, the test writes each there
//! as `<preset>+<palette>.json`, in a snapshot's form, and
//! `scripts/check_contrast.py --palettes` reads them.

use std::path::PathBuf;

use native_theme::{Palette, Preset, Scheme, Theme, ThemeContext};

/// A test's result.
type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The environment variable that names the folder the themes are written to.
const FOLDER: &str = "NATIVE_THEME_PALETTE_THEMES";

/// Without the lock a dark palette would be laid over the light scheme of the
/// context, and the contrasts read from these files would be of a theme no
/// application shows.
#[test]
fn each_palette_over_each_preset() -> TestResult {
    let folder = std::env::var_os(FOLDER).map(PathBuf::from);
    if let Some(folder) = &folder {
        std::fs::create_dir_all(folder)?;
    }
    assert_eq!(Palette::BUNDLED_NAMES.len(), 15, "the bundled palettes");
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let scheme = palette.scheme;
        let other = match scheme {
            Scheme::Light => ThemeContext::dark(),
            Scheme::Dark => ThemeContext::light(),
        };
        for preset in Preset::ALL {
            let over = format!("{}+{name}", preset.as_str());
            let theme = Theme::preset(*preset)
                .with_palette(palette.clone())
                .resolve(&other);
            assert_eq!(theme.context.scheme, scheme, "{over}");
            assert_eq!(theme.name, palette.name, "{over}");
            if let Some(folder) = &folder {
                let mut text = serde_json::to_string_pretty(&theme)?;
                text.push('\n');
                std::fs::write(folder.join(format!("{over}.json")), text)?;
            }
        }
    }
    Ok(())
}
