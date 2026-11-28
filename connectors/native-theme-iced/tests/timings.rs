//! Wall-clock timings of the connector's theme switch, a preset resolved and converted by
//! `next::to_theme`, for every bundled preset in both schemes. Ignored by default; run on the
//! release profile, before and after a perf fix:
//!
//! `cargo test -p native-theme-iced --release --all-features --test timings -- --ignored --nocapture --test-threads=1`

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use native_theme::next::{Preset, Theme, ThemeContext};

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

/// The theme switch to `preset` in `ctx`'s scheme.
fn switch(preset: Preset, ctx: &ThemeContext) -> bool {
    native_theme_iced::next::to_theme(&Theme::preset(preset).resolve(ctx)).is_ok()
}

#[test]
#[ignore = "timing probe; run with --ignored --nocapture"]
fn to_theme_every_bundled_preset() {
    let (light, dark) = (ThemeContext::light(), ThemeContext::dark());
    for &preset in Preset::ALL {
        let start = Instant::now();
        let first = switch(preset, &light);
        let cold = start.elapsed();
        let to_light = median(21, || switch(preset, &light));
        let to_dark = median(21, || switch(preset, &dark));
        println!(
            "timing to_theme {}: first {cold:?} (ok: {first}), light {to_light:?}, dark {to_dark:?}",
            preset.as_str()
        );
    }
}
