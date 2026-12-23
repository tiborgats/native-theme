//! The README's install recipe on a thread as small as a Windows program's main one.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Preset, Theme, ThemeContext};

/// The main thread's stack where a Windows linker is told no other.
const WINDOWS_MAIN_STACK: usize = 1024 * 1024;

fn install(ctx: &egui::Context) -> Result<(), native_theme_egui::Unmapped> {
    let theme = Theme::preset(Preset::KdeBreeze);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|context| Box::new(theme.resolve(&context)));
    native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive)?.install(ctx);
    Ok(())
}

/// The README says what it needs in an unoptimised build, measured with `--config
/// profile.dev.opt-level=0` by halving this thread's stack; a thread too small aborts the test.
#[test]
fn the_install_recipe_fits_the_main_thread_of_windows() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = egui::Context::default();
    let recipe = std::thread::Builder::new()
        .stack_size(WINDOWS_MAIN_STACK)
        .spawn(move || install(&ctx).map_err(|unmapped| unmapped.to_string()))?;
    recipe.join().map_err(|_| "the recipe panicked")??;
    Ok(())
}
