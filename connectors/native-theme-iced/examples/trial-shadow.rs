//! The shadow trial (the KDE plan's T3; the iced part's I1, "Open" O1 and
//! O2): a stated shadow drawn as I1's way (a), plain quads, on iced's
//! renderers, compared per pixel with the formula of
//! `docs/archive/todo_v0.8.3_kde-spec.md` §4 (`native_theme_test_fixtures::shadow`),
//! and timed. The way taken; (b), four corner pictures, was tried beside it
//! and left out (the spec's O1 and O2 say why).
//!
//! Each cell's layers are laid into one colour and one alpha, rounded to a
//! step of 1/255; neighbours of one colour are joined into rectangles, each
//! a `fill_quad` with `snap`, no border and no shadow. A cell is a logical
//! pixel (`a-logical`, as I1 first stated it) or a physical one
//! (`a-physical`, the cells that meet §4).
//!
//! The quads are drawn straight on `iced::Renderer`, the renderer
//! iced_test's simulator takes, made by `Headless::new` for `wgpu` or
//! `tiny-skia`, and read back by `Headless::screenshot` at the scale to try.
//!
//! ```text
//! cargo run --release -p native-theme-iced --example trial-shadow -- compare
//! cargo run --release -p native-theme-iced --example trial-shadow -- frames
//! cargo run --release -p native-theme-iced --example trial-shadow -- rescaled
//! ```
//!
//! `rescaled` opens a window for two seconds and prints every window event
//! it gets, with the time since the start: whether `window::Event::Rescaled`
//! comes at the start.

use std::collections::HashMap;
use std::error::Error;
use std::time::{Duration, Instant};

use iced::advanced::Renderer as _;
use iced::advanced::renderer::{Headless, Quad};
use iced::{Background, Color, Font, Pixels, Point, Rectangle, Size};
use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// A cell's colour: red, green, blue (sRGB) and alpha, straight, 0 to 255.
type Rgba = [u8; 4];

/// No shadow.
const CLEAR: Rgba = [0; 4];

/// The renderers iced_test's `ICED_TEST_BACKEND` names.
const BACKENDS: [&str; 2] = ["wgpu", "tiny-skia"];

/// The scales O2 asks for.
const SCALES: [f32; 3] = [1.0, 1.25, 2.0];

/// S §4's bound: one step of 255.
const BOUND: f64 = 1.0;

/// The trial's probe beside a part's box: a colour no shadow of a case
/// holds, so a pixel of it in the shadow's place shows the shadow drawn
/// over its neighbour.
const NEIGHBOUR: Color = Color::from_rgb8(255, 0, 0);

/// The trial's probe ground and box: white, the ground the formula's
/// pixels are composited on in `compare`, and the boxes the timing loop
/// draws its shadows under.
const PROBE_WHITE: Color = Color::WHITE;

/// A part's box and shadows, in logical pixels.
#[derive(Clone, Debug)]
struct Case {
    name: &'static str,
    width: f64,
    height: f64,
    radius: f64,
    layers: Vec<Layer>,
}

/// A black layer `(x, y, blur, spread, alpha)`.
fn black(x: f64, y: f64, blur: f64, spread: f64, alpha: f64) -> Layer {
    Layer {
        offset_x: x,
        offset_y: y,
        blur,
        spread,
        color: [0.0, 0.0, 0.0, alpha],
        inset: false,
    }
}

/// KDE's layers of S §4's test, each from its row of
/// `docs/todo_v0.8.3_correct-values-facts/kde-more.md`, the blurs of K11 to
/// K13 as S §4 fits them; the corners are `Frame_FrameRadius` 5 (kde.md
/// U25). The sizes of K1, K6 and K11 to K13 are those their rows fit at; a
/// button's, a slider handle's and a segment's are the trial's own.
fn cases() -> Vec<Case> {
    let case = |name, width, height, radius, layers| Case {
        name,
        width,
        height,
        radius,
        layers,
    };
    let grey = f64::from(0xe8_u8) / 255.0;
    let k14 = Layer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 0.0,
        spread: 0.0,
        color: [grey, grey, grey, 0.6],
        inset: false,
    };
    vec![
        case(
            "K1 menu 200x250",
            200.0,
            250.0,
            5.0,
            vec![
                black(0.0, 5.0, 20.0, -2.0, 0.22),
                black(0.0, 2.0, 10.0, -2.0, 0.12),
            ],
        ),
        case(
            "K6 window 400x250",
            400.0,
            250.0,
            5.0,
            vec![
                black(0.0, 12.0, 48.0, -3.0, 0.8),
                black(0.0, 6.0, 24.0, -3.0, 0.2),
            ],
        ),
        case(
            "K7 button 100x30",
            100.0,
            30.0,
            5.0,
            vec![black(0.0, 1.0, 0.0, 0.0, 0.125)],
        ),
        case(
            "K8 handle 20x20",
            20.0,
            20.0,
            10.0,
            vec![black(0.71, 0.71, 0.0, 0.0, 0.125)],
        ),
        case(
            "K11 popover 300x200",
            300.0,
            200.0,
            5.0,
            vec![black(0.0, 4.0, 4.2, 0.0, 0.3)],
        ),
        case(
            "K12 dialog 400x250",
            400.0,
            250.0,
            5.0,
            vec![black(0.0, 1.0, 5.1, 0.0, 0.3)],
        ),
        case(
            "K13+K14 card 300x150",
            300.0,
            150.0,
            5.0,
            vec![black(0.0, 2.0, 10.7, 0.0, 0.05), k14],
        ),
        case(
            "K31 segment 80x30",
            80.0,
            30.0,
            5.0,
            vec![black(0.0, 1.0, 0.0, 0.0, 0.1)],
        ),
    ]
}

/// How far a case's shadow reaches past its box, in logical pixels, a
/// multiple of 4 so that the box lies on a physical pixel at every scale of
/// [`SCALES`].
fn margin(case: &Case) -> f64 {
    let reach = case
        .layers
        .iter()
        .map(|l| 3.5 * l.blur + l.offset_x.abs().max(l.offset_y.abs()) + l.spread.max(0.0))
        .fold(0.0, f64::max);
    ((reach + 4.0) / 4.0).ceil() * 4.0
}

/// The case's box and layers multiplied by `k`: in cells of `1 / k` logical
/// pixels, the box at `(at, at)` logical.
fn shadow_in(case: &Case, at: f64, k: f64) -> Result<Shadow> {
    let part = RoundedBox {
        x: at * k,
        y: at * k,
        width: case.width * k,
        height: case.height * k,
        radii: [case.radius * k; 4],
    };
    let layers: Vec<Layer> = case
        .layers
        .iter()
        .map(|l| Layer {
            offset_x: l.offset_x * k,
            offset_y: l.offset_y * k,
            blur: l.blur * k,
            spread: l.spread * k,
            ..*l
        })
        .collect();
    Ok(Shadow::new(part, &layers)?)
}

/// The layers at the cell `(x, y)` laid over each other into one colour and
/// one alpha, so that drawn over any background they give the formula's
/// colour there; [`CLEAR`] on and inside the part's box.
fn cell(shadow: &Shadow, layers: &[Layer], x: i32, y: i32) -> Rgba {
    if shadow.place(x, y) != Place::Outside {
        return CLEAR;
    }
    let Some(alphas) = shadow.alphas(x, y) else {
        return CLEAR;
    };
    let mut premultiplied = [0.0_f64; 3];
    let mut alpha = 0.0_f64;
    for (layer, a) in layers.iter().zip(alphas).rev() {
        for (channel, c) in premultiplied.iter_mut().zip(layer.color) {
            *channel = c * a + *channel * (1.0 - a);
        }
        alpha = a + alpha * (1.0 - a);
    }
    if alpha <= 0.0 {
        return CLEAR;
    }
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let [r, g, b] = premultiplied.map(|c| byte(c / alpha));
    let a = byte(alpha);
    if a == 0 { CLEAR } else { [r, g, b, a] }
}

/// A grid of cells, row by row.
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Rgba>,
}

impl Grid {
    /// The case's cells over its whole canvas, in cells of `1 / k` logical
    /// pixels.
    fn of(case: &Case, k: f64) -> Result<Self> {
        let at = margin(case);
        let width = ((case.width + 2.0 * at) * k).ceil() as usize;
        let height = ((case.height + 2.0 * at) * k).ceil() as usize;
        let shadow = shadow_in(case, at, k)?;
        let mut cells = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                cells.push(cell(&shadow, &case.layers, x as i32, y as i32));
            }
        }
        Ok(Self {
            width,
            height,
            cells,
        })
    }

    fn at(&self, x: usize, y: usize) -> Rgba {
        self.cells.get(y * self.width + x).copied().unwrap_or(CLEAR)
    }
}

/// A rectangle of cells, `[x, y, width, height]`, and its colour.
type Cells = ([usize; 4], Rgba);

/// The grid's cells of one colour joined into rectangles, the runs of each
/// row first and then equal runs of consecutive rows.
fn joined(grid: &Grid) -> Vec<Cells> {
    let mut done = Vec::new();
    let mut open: HashMap<(usize, usize, Rgba), (usize, usize)> = HashMap::new();
    for y in 0..grid.height {
        let mut runs = Vec::new();
        let mut x = 0;
        while x < grid.width {
            let v = grid.at(x, y);
            let start = x;
            while x < grid.width && grid.at(x, y) == v {
                x += 1;
            }
            if v != CLEAR {
                runs.push((start, x, v));
            }
        }
        let mut next = HashMap::with_capacity(runs.len());
        for run in runs {
            let (top, rows) = open.remove(&run).unwrap_or((y, 0));
            next.insert(run, (top, rows + 1));
        }
        for ((x0, x1, v), (top, rows)) in open.drain() {
            done.push(([x0, top, x1 - x0, rows], v));
        }
        open = next;
    }
    for ((x0, x1, v), (top, rows)) in open {
        done.push(([x0, top, x1 - x0, rows], v));
    }
    done
}

/// `rect` in cells of `1 / k` logical pixels, moved by `origin`, in logical
/// pixels.
fn logical(rect: [usize; 4], k: f64, origin: Point) -> Rectangle {
    let [x, y, w, h] = rect.map(|v| v as f64 / k);
    Rectangle::new(
        Point::new(origin.x + x as f32, origin.y + y as f32),
        Size::new(w as f32, h as f32),
    )
}

/// `rgba` as iced's colour.
fn color(rgba: Rgba) -> Color {
    let [r, g, b, a] = rgba;
    Color::from_rgba8(r, g, b, f32::from(a) / 255.0)
}

/// Draws the rectangles `cells` as plain quads.
fn draw_cells(renderer: &mut iced::Renderer, cells: &[Cells], k: f64, origin: Point) {
    for (rect, v) in cells {
        renderer.fill_quad(
            Quad {
                bounds: logical(*rect, k, origin),
                snap: true,
                ..Quad::default()
            },
            Background::Color(color(*v)),
        );
    }
}

/// A case's shadow as quads, built once for a scale.
struct Drawn {
    cells: Vec<Cells>,
    k: f64,
}

impl Drawn {
    fn draw(&self, renderer: &mut iced::Renderer, origin: Point) {
        draw_cells(renderer, &self.cells, self.k, origin);
    }

    fn describe(&self) -> String {
        format!("{} quads", self.cells.len())
    }
}

/// The cells tried: logical pixels, as I1 states them, and physical pixels,
/// which need the scale.
const WAYS: [&str; 2] = ["a-logical", "a-physical"];

fn build(way: &str, case: &Case, scale: f64) -> Result<Drawn> {
    let k = if way == "a-logical" { 1.0 } else { scale };
    Ok(Drawn {
        cells: joined(&Grid::of(case, k)?),
        k,
    })
}

async fn renderer(backend: &str) -> Option<iced::Renderer> {
    <iced::Renderer as Headless>::new(Font::DEFAULT, Pixels(16.0), Some(backend)).await
}

/// The physical size of a logical canvas at `scale`.
fn physical(width: f64, height: f64, scale: f64) -> Size<u32> {
    Size::new(
        (width * scale).round() as u32,
        (height * scale).round() as u32,
    )
}

/// The screenshot's red, green and blue at `(x, y)`.
fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> Option<[u8; 3]> {
    let i = ((y * width + x) * 4) as usize;
    Some([*rgba.get(i)?, *rgba.get(i + 1)?, *rgba.get(i + 2)?])
}

/// What a comparison found.
#[derive(Default)]
struct Found {
    /// The largest difference from the formula outside the box, in steps of
    /// 255.
    max: f64,
    /// Where it is, in physical pixels.
    at: (u32, u32),
    /// The pixels outside the box more than [`BOUND`] off.
    over: usize,
    /// The pixels inside the box that are not the background.
    inside_touched: usize,
    /// The pixels of a neighbour drawn after the shadow that are not its
    /// colour.
    neighbour_covered: usize,
}

/// Draws `drawn` for `case` at `scale` on `renderer` over [`PROBE_WHITE`],
/// then a [`NEIGHBOUR`] 12 logical pixels wide, about 8 right of the box's
/// right edge, within the shadow's reach, and compares the screenshot with
/// the formula.
fn compare(renderer: &mut iced::Renderer, case: &Case, drawn: &Drawn, scale: f64) -> Result<Found> {
    let at = margin(case);
    let (width, height) = (case.width + 2.0 * at, case.height + 2.0 * at);
    let size = physical(width, height, scale);
    renderer.reset(Rectangle::new(
        Point::ORIGIN,
        Size::new(width as f32, height as f32),
    ));
    drawn.draw(renderer, Point::ORIGIN);
    // On whole physical pixels at every scale of `SCALES`: a multiple of 4
    // logical pixels.
    let quarter = |v: f64| (v / 4.0).floor() * 4.0;
    let neighbour = Rectangle::new(
        Point::new(
            quarter(at + case.width + 8.0) as f32,
            quarter(at + case.height / 2.0) as f32,
        ),
        Size::new(12.0, quarter(case.height / 2.0).max(8.0) as f32),
    );
    renderer.fill_quad(
        Quad {
            bounds: neighbour,
            snap: true,
            ..Quad::default()
        },
        Background::Color(NEIGHBOUR),
    );
    let rgba = renderer.screenshot(size, scale as f32, PROBE_WHITE);
    let shadow = shadow_in(case, at, scale)?;
    let mut found = Found::default();
    let n = [
        (f64::from(neighbour.x) * scale).round() as u32,
        (f64::from(neighbour.y) * scale).round() as u32,
        (f64::from(neighbour.x + neighbour.width) * scale).round() as u32,
        (f64::from(neighbour.y + neighbour.height) * scale).round() as u32,
    ];
    for y in 0..size.height {
        for x in 0..size.width {
            let Some(got) = pixel(&rgba, size.width, x, y) else {
                return Err(format!("the screenshot has no pixel at {x}, {y}").into());
            };
            if x >= n[0] && x < n[2] && y >= n[1] && y < n[3] {
                let [r, g, b, _] = NEIGHBOUR.into_rgba8();
                if got != [r, g, b] {
                    found.neighbour_covered += 1;
                }
                continue;
            }
            match shadow.place(x as i32, y as i32) {
                Place::Inside => {
                    if got != [255, 255, 255] {
                        found.inside_touched += 1;
                    }
                }
                Place::Edge => {}
                Place::Outside => {
                    let ground = [PROBE_WHITE.r, PROBE_WHITE.g, PROBE_WHITE.b].map(f64::from);
                    let Some(want) = shadow.over(ground, x as i32, y as i32) else {
                        continue;
                    };
                    let off = got
                        .iter()
                        .zip(want)
                        .map(|(g, w)| (f64::from(*g) - w * 255.0).abs())
                        .fold(0.0, f64::max);
                    if off > BOUND {
                        found.over += 1;
                    }
                    if off > found.max {
                        found.max = off;
                        found.at = (x, y);
                    }
                }
            }
        }
    }
    Ok(found)
}

fn run_compare() -> Result<()> {
    for backend in BACKENDS {
        let Some(mut renderer) = iced::futures::executor::block_on(renderer(backend)) else {
            println!("{backend}: no renderer");
            continue;
        };
        for way in WAYS {
            let mut worst: f64 = 0.0;
            for scale in SCALES {
                let scale = f64::from(scale);
                for case in cases() {
                    let drawn = build(way, &case, scale)?;
                    let found = compare(&mut renderer, &case, &drawn, scale)?;
                    worst = worst.max(found.max);
                    println!(
                        "{backend:9} {way:10} x{scale:<4} {:22} max {:6.2} at {:?}, {} px over 1, \
                         inside touched {}, neighbour covered {} ({})",
                        case.name,
                        found.max,
                        found.at,
                        found.over,
                        found.inside_touched,
                        found.neighbour_covered,
                        drawn.describe()
                    );
                }
            }
            println!(
                "{backend:9} {way:10} worst {worst:.2}: {}",
                if worst <= BOUND {
                    "meets S §4"
                } else {
                    "misses S §4"
                }
            );
        }
    }
    Ok(())
}

/// The median of `times`, in milliseconds.
fn median_ms(times: &mut [Duration]) -> f64 {
    times.sort_unstable();
    times
        .get(times.len() / 2)
        .map_or(f64::NAN, |t| t.as_secs_f64() * 1000.0)
}

/// The page O1 asks for: 20 cards (K13 and K14) of 300 x 150 in five rows of
/// four, 40 apart, and a dialog (K12) in the middle, 400 x 250 and growing
/// by 2 x 2 each frame. Each frame draws the shadows (none for the
/// baseline), then each card's and the dialog's [`PROBE_WHITE`] box, on
/// kde-breeze's light window background; a frame is
/// `reset`, the drawing and `screenshot`.
fn run_frames() -> Result<()> {
    const FRAMES: usize = 40;
    let all = cases();
    let card = all
        .iter()
        .find(|c| c.name.starts_with("K13"))
        .ok_or("no card case")?;
    let dialog = all
        .iter()
        .find(|c| c.name.starts_with("K12"))
        .ok_or("no dialog case")?;
    // The page's ground: Breeze's light window.
    let window = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
        .resolve(&native_theme::ThemeContext::light())
        .colors
        .window
        .background
        .ok_or("kde-breeze states no light window background")?;
    let ground = Color::from_rgba(window.r, window.g, window.b, window.a);
    let (page_w, page_h) = (
        4.0 * 300.0 + 3.0 * 40.0 + 120.0,
        5.0 * 150.0 + 4.0 * 40.0 + 120.0,
    );
    let card_at = |i: usize| {
        Point::new(
            (60.0 + (i % 4) as f64 * 340.0) as f32,
            (60.0 + (i / 4) as f64 * 190.0) as f32,
        )
    };
    let white = |renderer: &mut iced::Renderer, at: Point, w: f64, h: f64| {
        renderer.fill_quad(
            Quad {
                bounds: Rectangle::new(at, Size::new(w as f32, h as f32)),
                border: iced::Border {
                    radius: 5.0.into(),
                    ..iced::Border::default()
                },
                snap: true,
                ..Quad::default()
            },
            Background::Color(PROBE_WHITE),
        );
    };
    for backend in BACKENDS {
        let Some(mut renderer) = iced::futures::executor::block_on(renderer(backend)) else {
            println!("{backend}: no renderer");
            continue;
        };
        for scale in SCALES {
            let scale = f64::from(scale);
            let size = physical(page_w, page_h, scale);
            for way in ["none"].into_iter().chain(WAYS) {
                let card_drawn = if way == "none" {
                    None
                } else {
                    let start = Instant::now();
                    let drawn = build(way, card, scale)?;
                    println!(
                        "{backend:9} x{scale:<4} {way:10} card built in {:.2} ms ({})",
                        start.elapsed().as_secs_f64() * 1000.0,
                        drawn.describe()
                    );
                    Some(drawn)
                };
                let card_margin = margin(card) as f32;
                let dialog_margin = margin(dialog) as f32;
                let mut frames = Vec::with_capacity(FRAMES);
                let mut builds = Vec::with_capacity(FRAMES);
                for frame in 0..FRAMES {
                    let grow = 2.0 * frame as f64;
                    let this = Case {
                        width: dialog.width + grow,
                        height: dialog.height + grow,
                        ..dialog.clone()
                    };
                    let start = Instant::now();
                    let dialog_drawn = if way == "none" {
                        None
                    } else {
                        let built = Instant::now();
                        let drawn = build(way, &this, scale)?;
                        builds.push(built.elapsed());
                        Some(drawn)
                    };
                    renderer.reset(Rectangle::new(
                        Point::ORIGIN,
                        Size::new(page_w as f32, page_h as f32),
                    ));
                    for i in 0..20 {
                        let at = card_at(i);
                        if let Some(drawn) = &card_drawn {
                            drawn.draw(
                                &mut renderer,
                                Point::new(at.x - card_margin, at.y - card_margin),
                            );
                        }
                        white(&mut renderer, at, card.width, card.height);
                    }
                    let dialog_at = Point::new(
                        ((page_w - this.width) / 2.0) as f32,
                        ((page_h - this.height) / 2.0) as f32,
                    );
                    if let Some(drawn) = &dialog_drawn {
                        drawn.draw(
                            &mut renderer,
                            Point::new(dialog_at.x - dialog_margin, dialog_at.y - dialog_margin),
                        );
                    }
                    white(&mut renderer, dialog_at, this.width, this.height);
                    let _ = renderer.screenshot(size, scale as f32, ground);
                    frames.push(start.elapsed());
                }
                let frame_ms = median_ms(&mut frames);
                let build_ms = median_ms(&mut builds);
                println!(
                    "{backend:9} x{scale:<4} {way:10} frame {frame_ms:7.2} ms (median of \
                     {FRAMES}), of it the dialog's build {build_ms:6.2} ms"
                );
            }
        }
    }
    Ok(())
}

/// Messages of the `rescaled` window.
#[derive(Clone, Debug)]
enum Message {
    Window(iced::window::Id, iced::window::Event),
    Scale(f32),
    Tick,
}

fn view(_: &()) -> iced::Element<'_, Message> {
    iced::widget::text("shadow trial").into()
}

fn run_rescaled() -> iced::Result {
    let start = Instant::now();
    let update = move |_: &mut (), message: Message| -> iced::Task<Message> {
        let ms = start.elapsed().as_millis();
        match message {
            Message::Window(id, event) => {
                println!("{ms:5} ms  {event:?}");
                if matches!(event, iced::window::Event::Opened { .. }) {
                    return iced::window::scale_factor(id).map(Message::Scale);
                }
            }
            Message::Scale(scale) => println!("{ms:5} ms  window::scale_factor() = {scale}"),
            Message::Tick => {
                if start.elapsed() > Duration::from_secs(2) {
                    return iced::exit();
                }
            }
        }
        iced::Task::none()
    };
    iced::application(|| (), update, view)
        .subscription(|_: &()| {
            iced::Subscription::batch([
                iced::window::events().map(|(id, event)| Message::Window(id, event)),
                iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick),
            ])
        })
        .run()
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("compare") => run_compare(),
        Some("frames") => run_frames(),
        Some("rescaled") => Ok(run_rescaled()?),
        _ => Err("usage: trial-shadow compare | frames | rescaled".into()),
    }
}
