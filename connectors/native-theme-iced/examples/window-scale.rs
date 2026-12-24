//! The part painter on a real window (spec I1): the window's scale handed
//! in by `window_scale_changes` and `window_scale` (the README shows
//! `window_scale_ruled`, which also states the theme's raster rule; this
//! example reads the painter's pixels under no rule), a part whose shadow
//! is KDE's popover (K11), and each
//! `iced::window::screenshot` read back against S §4: its `scale_factor`
//! the scale handed in, the formula's shadow over white within one step at
//! every pixel outside the box, the inside untouched.
//!
//! ```text
//! cargo run -p native-theme-iced --example window-scale -- --expect 1.25[,1.5,…] [--app-scale 1.5]
//! ```
//!
//! `--expect` lists the scale of each screenshot, one per scale the window
//! is opened or rescaled at; `--app-scale` sets the application's own
//! `scale_factor`, which multiplies the window's. It prints a line per
//! screenshot and exits with 1 where one misses.

use std::collections::HashMap;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use iced::widget::{Space, container};
use iced::{Element, Size, Subscription, Task, Theme, window};
use native_theme::{Color, Corners, PartStated, PartStyle, ShadowLayer};
use native_theme_iced::widgets::part_box;
use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow};

/// The box: a popover of 300 × 200 (K11's row fits it at that size) at
/// `MARGIN` from the window's edges, its corners `Frame_FrameRadius` 5
/// (kde.md U25).
const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 200.0;
const RADIUS: f32 = 5.0;
/// K11's reach, as `examples/trial-shadow.rs`'s `margin` gives it.
const MARGIN: f32 = 24.0;

/// K11, `docs/todo_v0.8.3_correct-values-facts/kde-more.md`: offset 0, 4,
/// blur 4.2 as S §4 fits it, black at 0.3.
const K11: ShadowLayer = ShadowLayer {
    offset_x: 0.0,
    offset_y: 4.0,
    blur: 4.2,
    spread: 0.0,
    color: Color::new(0.0, 0.0, 0.0, 0.3),
    inset: false,
};

/// Whether a screenshot missed.
static MISSED: AtomicBool = AtomicBool::new(false);

fn main() -> ExitCode {
    let mut expect = Vec::new();
    let mut app_scale = 1.0_f32;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next();
        let parsed = match (arg.as_str(), value) {
            ("--expect", Some(list)) => list
                .split(',')
                .map(str::parse)
                .collect::<Result<Vec<f32>, _>>()
                .map(|list| expect = list),
            ("--app-scale", Some(scale)) => scale.parse().map(|scale| app_scale = scale),
            _ => {
                eprintln!("usage: window-scale --expect 1.25[,1.5,…] [--app-scale 1.5]");
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = parsed {
            eprintln!("window-scale: {e}");
            return ExitCode::FAILURE;
        }
    }
    if expect.is_empty() {
        eprintln!("window-scale: --expect names no scale");
        return ExitCode::FAILURE;
    }
    let boot = move || {
        let (_, opened) = window::open(window::Settings {
            size: Size::new(WIDTH + 2.0 * MARGIN, HEIGHT + 2.0 * MARGIN),
            resizable: false,
            ..window::Settings::default()
        });
        let state = State {
            scales: HashMap::new(),
            app_scale,
            expect: expect.clone(),
            shots: 0,
            pending: None,
        };
        (state, opened.discard())
    };
    let run = iced::daemon(boot, update, view)
        .subscription(subscription)
        .theme(theme)
        .scale_factor(scale_factor)
        .run();
    match run {
        Ok(()) if !MISSED.load(Ordering::Relaxed) => ExitCode::SUCCESS,
        Ok(()) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("window-scale: {e}");
            ExitCode::FAILURE
        }
    }
}

struct State {
    /// Each window's scale: the window's own times the application's.
    scales: HashMap<window::Id, f32>,
    app_scale: f32,
    expect: Vec<f32>,
    shots: usize,
    /// A window whose new scale is to be read back.
    pending: Option<window::Id>,
}

#[derive(Debug, Clone)]
enum Message {
    ScaleChanged(window::Id),
    Scaled(window::Id, f32),
    Tick,
    Shot(window::Screenshot),
}

/// White behind the box, the background S §4's formula lies over.
fn theme(_: &State, _: window::Id) -> Theme {
    Theme::Light
}

fn scale_factor(state: &State, _: window::Id) -> f32 {
    state.app_scale
}

fn subscription(state: &State) -> Subscription<Message> {
    let scales = native_theme_iced::window_scale_changes().map(Message::ScaleChanged);
    match state.pending {
        // A frame at the new scale is drawn by then.
        Some(_) => Subscription::batch([
            scales,
            iced::time::every(Duration::from_millis(500)).map(|_| Message::Tick),
        ]),
        None => scales,
    }
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ScaleChanged(id) => {
            window::scale_factor(id).map(move |scale| Message::Scaled(id, scale))
        }
        Message::Scaled(id, scale) => {
            state.scales.insert(id, scale * state.app_scale);
            state.pending = Some(id);
            Task::none()
        }
        Message::Tick => match state.pending.take() {
            Some(id) => window::screenshot(id).map(Message::Shot),
            None => Task::none(),
        },
        Message::Shot(shot) => {
            let k = state.shots;
            state.shots += 1;
            let Some(&expected) = state.expect.get(k) else {
                return Task::none();
            };
            let handed = state.scales.values().next().copied();
            let missed = check(&shot, expected, handed);
            MISSED.fetch_or(missed, Ordering::Relaxed);
            if state.shots == state.expect.len() {
                iced::exit()
            } else {
                Task::none()
            }
        }
    }
}

fn view(state: &State, id: window::Id) -> Element<'_, Message> {
    let mut part = PartStyle::default();
    part.corners = Corners::uniform(RADIUS);
    part.shadows = Some([K11].into());
    part.stated = PartStated::CORNERS | PartStated::SHADOWS;
    let content = Space::new().width(WIDTH).height(HEIGHT);
    let boxed: Element<'_, Message> = match part_box(&part, "popover.panel", None, content) {
        Ok(boxed) => boxed,
        Err(e) => iced::widget::text(format!("{e}")).into(),
    };
    native_theme_iced::window_scale(
        state.scales.get(&id).copied(),
        container(boxed).padding(MARGIN),
    )
}

/// Prints what screenshot `shot` shows against `expected`, the scale it is
/// to be taken at, and against S §4; whether it missed.
fn check(shot: &window::Screenshot, expected: f32, handed: Option<f32>) -> bool {
    let scale = f64::from(shot.scale_factor);
    let s = |v: f32| f64::from(v) * scale;
    let part = RoundedBox {
        x: s(MARGIN),
        y: s(MARGIN),
        width: s(WIDTH),
        height: s(HEIGHT),
        radii: [s(RADIUS); 4],
    };
    let layer = Layer {
        offset_x: s(K11.offset_x),
        offset_y: s(K11.offset_y),
        blur: s(K11.blur),
        spread: s(K11.spread),
        color: [0.0, 0.0, 0.0, f64::from(K11.color.a)],
        inset: false,
    };
    let shadow = match Shadow::new(part, &[layer]) {
        Ok(shadow) => shadow,
        Err(e) => {
            println!("the reference refuses the box: {e}");
            return true;
        }
    };
    let (width, height) = (shot.size.width, shot.size.height);
    let (mut max, mut over, mut inside_touched) = (0.0_f64, 0_usize, 0_usize);
    for (i, pixel) in shot.rgba.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i % width as usize, i / width as usize);
        let (x, y) = (x as i32, y as i32);
        let [r, g, b, _] = *pixel;
        let rgb = [r, g, b];
        match shadow.place(x, y) {
            Place::Inside => inside_touched += usize::from(rgb != [255; 3]),
            Place::Edge => {}
            Place::Outside => {
                if let Some(want) = shadow.over([1.0; 3], x, y) {
                    let off = rgb
                        .iter()
                        .zip(want)
                        .map(|(g, w)| (f64::from(*g) - w * 255.0).abs())
                        .fold(0.0, f64::max);
                    max = max.max(off);
                    over += usize::from(off > 1.0);
                }
            }
        }
    }
    let scale_ok = (shot.scale_factor - expected).abs() < 1e-4
        && handed.is_some_and(|h| (h - shot.scale_factor).abs() < 1e-4);
    let met = over == 0 && inside_touched == 0;
    println!(
        "screenshot {width}x{height} at {}: expected {expected}, handed {handed:?} ({}); \
         S §4 {}: largest difference {max:.3} steps, {over} pixels over one step, \
         {inside_touched} inside touched",
        shot.scale_factor,
        if scale_ok { "ok" } else { "MISSED" },
        if met { "met" } else { "MISSED" },
    );
    !(scale_ok && met)
}
