//! Wall-clock timings of the connector's theme switch, a preset resolved and converted by
//! `native_theme_gpui::to_theme`, and of its conversion step alone, `native_theme_gpui::to_theme`, for every bundled preset
//! in both schemes, and of the icon conversions that hand gpui a decoded image. Ignored by
//! default; run on the release profile, before and after a perf fix:
//!
//! `cargo test -p native-theme-gpui --release --test timings -- --ignored --nocapture --test-threads=1`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use std::time::{Duration, Instant};

use native_theme::icons::{IconData, IconSet, load_icon};
use native_theme::{Preset, Theme, ThemeContext};
use native_theme_gpui::icons::{into_image_source, to_image_source};
use native_theme_gpui::to_theme;

fn median<T>(runs: usize, mut f: impl FnMut() -> T) -> Duration {
    let mut times: Vec<Duration> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            std::hint::black_box(f());
            start.elapsed()
        })
        .collect();
    times.sort();
    times.get(runs / 2).copied().unwrap_or_default()
}

/// `preset` resolved for `ctx` and converted, as a theme switch does.
fn switch(preset: Preset, ctx: &ThemeContext) -> bool {
    to_theme(&Theme::preset(preset).resolve(ctx)).is_ok()
}

#[test]
#[ignore = "timing probe; run with --ignored --nocapture"]
fn switch_every_bundled_preset() {
    let (light_ctx, dark_ctx) = (ThemeContext::light(), ThemeContext::dark());
    for &preset in Preset::ALL {
        let key = preset.as_str();
        let start = Instant::now();
        let first = switch(preset, &light_ctx);
        let cold = start.elapsed();
        let light = median(21, || switch(preset, &light_ctx));
        let dark = median(21, || switch(preset, &dark_ctx));
        println!(
            "timing switch {key}: first {cold:?} (ok: {first}), light {light:?}, dark {dark:?}"
        );
    }
}

#[test]
#[ignore = "timing probe; run with --ignored --nocapture"]
fn to_theme_every_bundled_preset() {
    for &preset in Preset::ALL {
        let key = preset.as_str();
        let theme = Theme::preset(preset);
        let [light, dark] = [ThemeContext::light(), ThemeContext::dark()].map(|ctx| {
            let resolved = theme.resolve(&ctx);
            median(21, || to_theme(&resolved))
        });
        println!("timing to_theme {key}: light {light:?}, dark {dark:?}");
    }
}

/// An owned `IconData::Rgba` of `side` × `side` pixels handed to `into_image_source`, each run
/// with a buffer of its own built before the clock starts.
fn into_image_source_rgba(side: u32) -> Duration {
    const RUNS: usize = 21;
    let len = (side * side * 4) as usize;
    let pixels: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    let icon = IconData::rgba(side, side, pixels).unwrap();
    let mut inputs: Vec<IconData> = (0..RUNS).map(|_| icon.clone()).collect();
    median(RUNS, || {
        into_image_source(inputs.pop().unwrap(), None, None).unwrap()
    })
}

#[test]
#[ignore = "timing probe; run with --ignored --nocapture"]
fn icon_conversions() {
    for side in [512, 48] {
        let time = into_image_source_rgba(side);
        println!("timing into_image_source rgba {side}x{side}: {time:?}");
    }
    let svg = load_icon("search", IconSet::Lucide).unwrap();
    let time = median(21, || to_image_source(&svg, None, Some(48)).unwrap());
    println!("timing to_image_source svg 48: {time:?}");
}
