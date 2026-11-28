//! Wall-clock timings of the icon conversions that hand gpui a decoded image. Ignored by default;
//! run on the release profile, before and after a perf fix:
//!
//! `cargo test -p native-theme-gpui --release --test timings -- --ignored --nocapture --test-threads=1`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use std::time::{Duration, Instant};

use native_theme::icons::{IconData, IconSet, load_icon};
use native_theme_gpui::icons::{into_image_source, to_image_source};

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
