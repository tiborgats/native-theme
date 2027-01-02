//! The dialog (the 0.8.3 spec, E16; kde-more.md K62, K63, K65 to K67, K135, K136, K189), on a
//! clock set by hand.

use std::cell::Cell;

use super::motion::{enter, press};
use super::*;

use crate::dialog::{Choice, Dialog, DialogButton, buttons, role_buttons};
use native_theme_egui::native_theme::{DialogButtonRole, DialogButtonShares, Direction};

mod content;
mod grows;
mod row;

/// A window of 800 x 600 with one button, and a dialog over it.
struct Stage {
    ctx: egui::Context,
    open: Cell<bool>,
    /// Whether the dialog has an `on_close`, and whether it was called.
    closes: bool,
    closed: Cell<bool>,
    title: Option<&'static str>,
    window: egui::Vec2,
    body: egui::Vec2,
    footer: bool,
    /// Clicks on the window's button, and the places of the body and of the two buttons.
    clicks: Cell<u32>,
    body_at: Cell<egui::Rect>,
    choice: Cell<Option<Choice>>,
    /// The footer's buttons by their roles ([`role_buttons`]) in place of the two, and the index
    /// of the one pressed.
    roles: Option<Vec<DialogButton>>,
    pressed: Cell<Option<usize>>,
    frames: std::cell::RefCell<Vec<egui::Rect>>,
}

impl Stage {
    fn on(ctx: egui::Context) -> Self {
        Self {
            ctx,
            open: Cell::new(true),
            closes: true,
            closed: Cell::new(false),
            title: Some("Title"),
            window: egui::vec2(800.0, 600.0),
            body: egui::vec2(300.0, 60.0),
            footer: true,
            clicks: Cell::new(0),
            body_at: Cell::new(egui::Rect::NOTHING),
            choice: Cell::new(None),
            roles: None,
            pressed: Cell::new(None),
            frames: std::cell::RefCell::new(Vec::new()),
        }
    }

    fn of(theme: &NtTheme) -> Self {
        Self::on(installed(theme))
    }

    /// One pass `ms` milliseconds in, `events` done.
    fn pass(&self, ms: f64, events: Vec<egui::Event>) -> Frame {
        let input = egui::RawInput {
            time: Some(10.0 + ms / 1000.0),
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.window)),
            events,
            focused: true,
            ..Default::default()
        };
        let mut panel = None;
        let out = pass(&self.ctx, input, |ui| {
            let behind = ui.button("Behind");
            if behind.clicked() {
                behind.request_focus();
                self.clicks.set(self.clicks.get() + 1);
            }
            let mut dialog = Dialog::new(egui::Id::unique("dialog")).open(self.open.get());
            if let Some(title) = self.title {
                dialog = dialog.title(title);
            }
            if self.closes {
                dialog = dialog.on_close(|| self.closed.set(true));
            }
            let shown = dialog.show(
                ui.ctx(),
                |ui| {
                    let (rect, _) = ui.allocate_exact_size(self.body, egui::Sense::hover());
                    self.body_at.set(rect);
                },
                |ui| {
                    if let Some(roles) = &self.roles {
                        let row = role_buttons(ui, roles);
                        self.pressed.set(row.pressed);
                        self.frames.replace(row.frames);
                    } else if self.footer {
                        self.choice.set(buttons(ui, "Yes", "No"));
                    }
                },
            );
            panel = shown.map(|shown| shown.response.rect);
        });
        Frame { out, panel }
    }

    /// The dialog whole, after its way in.
    fn settled(&self) -> Frame {
        for ms in [-3000.0, -2990.0, -2000.0] {
            let _ = self.pass(ms, vec![]);
        }
        self.pass(-1000.0, vec![])
    }
}

/// What a pass painted of the dialog.
struct Frame {
    out: egui::FullOutput,
    /// The panel's place, where the dialog is there; the way it rises not counted.
    panel: Option<egui::Rect>,
}

impl Frame {
    fn place(&self) -> Result<egui::Rect, &'static str> {
        self.panel.ok_or("no dialog")
    }

    /// Every rectangle with how far down it was moved after it was laid out.
    fn moved(&self) -> Vec<(egui::epaint::RectShape, f32)> {
        self.out
            .shapes
            .iter()
            .flat_map(|clipped| {
                let down = clipped.transform_after_tessellation.translation.y;
                flat_shape(clipped.shape.clone())
                    .into_iter()
                    .filter_map(move |s| match s {
                        egui::Shape::Rect(r) => Some((r, down)),
                        _ => None,
                    })
            })
            .collect()
    }

    /// The panel's alpha, 0 to 1, and how far down it stands.
    fn drawn(&self) -> Option<(f32, f32)> {
        let place = self.panel?;
        self.moved()
            .into_iter()
            .find(|(r, _)| r.rect == place && r.stroke.width > 0.0)
            .map(|(r, down)| (f32::from(r.fill.a()) / 255.0, down))
    }

    /// The scrim's colour and how far down it stands.
    fn scrim(&self) -> Option<(egui::Color32, f32)> {
        self.moved()
            .into_iter()
            .find(|(r, _)| r.rect.min == egui::Pos2::ZERO && r.fill.a() > 0 && r.fill.a() < 255)
            .map(|(r, down)| (r.fill, down))
    }

    /// Where the text `text` stands.
    fn text(&self, text: &str) -> Option<egui::Rect> {
        flat(&self.out.shapes).into_iter().find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(t.galley.rect.translate(t.pos.to_vec2()))
            }
            _ => None,
        })
    }

    /// Whether the text `text` was cut off with an ellipsis.
    fn elided(&self, text: &str) -> Option<bool> {
        flat(&self.out.shapes).into_iter().find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == text => Some(t.galley.elided),
            _ => None,
        })
    }

    /// The accessible widget `name`, its role and its place.
    fn named(&self, name: &str) -> Option<(egui::accesskit::Role, egui::Rect)> {
        let update = self.out.platform_output.accesskit_update.as_ref()?;
        update
            .nodes
            .iter()
            .map(|(_, node)| node)
            .filter(|node| node.label() == Some(name))
            .find_map(|node| {
                let b = node.bounds()?;
                let [x0, y0, x1, y1] = [b.x0, b.y0, b.x1, b.y1].map(|v| v as f32);
                let rect = egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
                Some((node.role(), rect))
            })
    }

    fn button(&self, name: &str) -> Result<egui::Rect, String> {
        match self.named(name) {
            Some((egui::accesskit::Role::Button, rect)) => Ok(rect),
            other => Err(format!("{name}: {other:?}")),
        }
    }
}

fn click(stage: &Stage, ms: f64, at: egui::Pos2) -> Frame {
    let _ = stage.pass(ms, enter(at));
    let _ = stage.pass(ms, press(at, true));
    stage.pass(ms, press(at, false))
}

fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// K135, K136, K142: the header's padding is 8, 8, 9, 8 and the footer's 8 from the panel's outer
/// edge (K255), the body's 8 inside the line, with the footer's alone between the body and the
/// buttons' boxes, each frame 1 inside its box (K261); the
/// title's line is 25 (K173); the panel is centred on whole points, the half an odd room leaves
/// rounded up (K269), as wide as its widest area, in a 1 px line.
#[test]
fn the_three_areas_have_their_own_paddings() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut stage = Stage::of(&theme);
    stage.closes = false;
    let shown = stage.settled();
    let panel = shown.place()?;
    let body = stage.body_at.get();
    let title = shown.text("Title").ok_or("no title")?;
    let yes = shown.button("Yes")?;
    let no = shown.button("No")?;
    assert_eq!(panel.center().x, 400.0);
    assert!((panel.center().y - 300.0).abs() <= 0.5, "{panel:?}");
    assert_eq!(panel.width(), 1.0 + 8.0 + 300.0 + 8.0 + 1.0);
    assert!(
        close_to(title.left(), panel.left() + 8.0),
        "{title:?} {panel:?}"
    );
    assert!(
        close_to(title.top(), panel.top() + 8.0),
        "{title:?} {panel:?}"
    );
    assert!(close_to(title.height(), 25.0), "{title:?}");
    assert!(
        close_to(body.top(), title.bottom() + 9.0 + 8.0),
        "{body:?} {title:?}"
    );
    assert!(
        close_to(body.left(), panel.left() + 9.0),
        "{body:?} {panel:?}"
    );
    assert!(close_to(yes.top(), body.bottom() + 9.0), "{yes:?} {body:?}");
    assert!(
        close_to(panel.bottom(), yes.bottom() + 9.0),
        "{yes:?} {panel:?}"
    );
    // K66: OK left of Cancel at the right end, 6 between their boxes, 8 between their frames
    assert!(close_to(no.left(), yes.right() + 8.0), "{yes:?} {no:?}");
    assert!(
        close_to(no.right(), panel.right() - 9.0),
        "{no:?} {panel:?}"
    );
    Ok(())
}

/// K255: Kirigami's header counts its padding from the panel's outer edge, the panel's 1 px line
/// inside it: kde-breeze's close button, a flat tool button whose box is 34 x 34 (K149: its frame
/// 32 x 32, 1 in from the box a side), stands 8 below the panel's outer top and 8 in from its
/// outer end edge, the icon or the cross alike, the title 8 in from the outer start edge,
/// and the header is 8 + 34 + 9 = 51 high, the body's own 8 under it; with no close button, the
/// title's line 25 high, the header is 8 + 25 + 9 = 42; left to right and right to left.
#[test]
fn the_header_is_kirigamis_with_and_without_its_close_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut wrong = Vec::new();
    for direction in [Direction::Ltr, Direction::Rtl] {
        let atlas = atlas_of(&theme, |ctx| ctx.with_direction(direction));
        for closes in [true, false] {
            let at = format!("{direction:?}, close button {closes}");
            let mut stage = Stage::on(installed_atlas(&atlas));
            stage.closes = closes;
            let shown = stage.settled();
            let panel = shown.place()?;
            let body = stage.body_at.get();
            let title = shown.text("Title").ok_or("no title")?;
            let rtl = direction == Direction::Rtl;
            // from the panel's outer start and end edges
            let start = |rect: egui::Rect| {
                if rtl {
                    panel.right() - rect.right()
                } else {
                    rect.left() - panel.left()
                }
            };
            let end = |rect: egui::Rect| {
                if rtl {
                    rect.left() - panel.left()
                } else {
                    panel.right() - rect.right()
                }
            };
            let mut check = |what: &str, got: f32, want: f32| {
                if !close_to(got, want) {
                    wrong.push(format!("{at}: {what} {got}, want {want}"));
                }
            };
            check("the title from the start edge", start(title), 8.0);
            let header = if closes {
                // the button's own rectangle is its visible frame, 32 x 32, 1 in from its box on
                // each side (K149)
                let close = shown.button("Close")?;
                check("the close button's width", close.width(), 32.0);
                check("the close button's height", close.height(), 32.0);
                check(
                    "the close button from the top",
                    close.top() - panel.top(),
                    8.0 + 1.0,
                );
                check("the close button from the end edge", end(close), 8.0 + 1.0);
                51.0
            } else {
                42.0
            };
            check(
                "the body from the top",
                body.top() - panel.top(),
                header + 8.0,
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K269: the panel stands at half the room its window leaves on each axis rounded to a whole
/// point, the half up (JS `Math.round`), never on the half: in windows 800 x 600, 801 x 601 and
/// 799 x 599, with the close button and without, at scales 1 and 2; and the title beside the
/// close button is centred in the button's 34 high box with the odd point above, 25 high 5 below
/// the header's top where it is at the top with no button: its text 5 lower than without the
/// button, at scale 2 too (10 device rows), where egui's centring puts it 4.5 lower.
#[test]
fn the_panel_and_the_title_stand_on_whole_points_the_half_up() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut wrong = Vec::new();
    for ppp in [1.0, 2.0] {
        for window in [(800.0, 600.0), (801.0, 601.0), (799.0, 599.0)] {
            let mut tops = [0.0; 2];
            for (closes, top) in [true, false].into_iter().zip(&mut tops) {
                let at = format!("scale {ppp}, window {window:?}, close button {closes}");
                let mut stage = Stage::of(&theme);
                stage.ctx.set_pixels_per_point(ppp);
                stage.window = egui::vec2(window.0, window.1);
                stage.closes = closes;
                let shown = stage.settled();
                let panel = shown.place()?;
                let title = shown.text("Title").ok_or("no title")?;
                let spare = stage.window - panel.size();
                let want = egui::pos2((0.5 * spare.x + 0.5).floor(), (0.5 * spare.y + 0.5).floor());
                if panel.min != want {
                    wrong.push(format!("{at}: the panel at {:?}, want {want:?}", panel.min));
                }
                *top = title.top() - panel.top();
            }
            let [with, without] = tops;
            if !close_to(with - without, 5.0) {
                wrong.push(format!(
                    "scale {ppp}, window {window:?}: the title {with} below the panel's top with \
                     the close button, {without} without it, want 5 more"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K754: a title of a fractional height `h` beside the close button's box of 34 at y 8 stands at
/// `8 + floor((34 − h) / 2 + 0.5)` ([`half_up`] of the spare height, which the dialog's title
/// line takes under `RoundedHalfUp`), Q33's y for every `h` it read, not `ceil((34 − h) / 2)`,
/// which misses 25.01, 25.4, 25.5, 25.9 and 27.3 (25.5: 4 below the box's top, not 5).
#[test]
fn a_title_of_a_fractional_height_stands_where_q33_read_it() {
    use crate::dialog::half_up;
    let read = [
        (24.2, 13.0),
        (24.6, 13.0),
        (25.01, 12.0),
        (25.4, 12.0),
        (25.5, 12.0),
        (25.9, 12.0),
        (26.5, 12.0),
        (27.3, 11.0),
        (30.7, 10.0),
    ];
    let mut ceil_misses = 0;
    for (h, y) in read {
        let f32_h: f32 = h;
        assert_eq!(8.0 + half_up(34.0 - f32_h), y, "h {h}");
        ceil_misses += usize::from(8.0 + ((34.0 - f32_h) / 2.0).ceil() != y);
    }
    assert_eq!(
        ceil_misses, 5,
        "K754: ceil misses 25.01, 25.4, 25.5, 25.9 and 27.3"
    );
}

/// Review AF minor 5, core round 54: a title beside the close button stands by
/// `dialog.title_placement`. Where the theme states `RoundedHalfUp` (kde-breeze; adwaita by a
/// patch) the close button moves the title down by whole points, the odd point of the spare
/// height above it (K269), at scales 1 and 2; where it states none (kde-breeze with the datum
/// taken away; adwaita, its close button stated by a patch), egui's own centring, which at
/// scale 2 moves it half a point less on the odd spare height kde-breeze's 25 high and adwaita's
/// 23 high titles leave beside the button's box of 34.
#[test]
fn the_title_beside_the_close_button_stands_by_the_title_placement() -> TestResult {
    let closes = "[widgets.dialog]\nclose_button = true\n";
    let placed = format!("{closes}title_placement = \"rounded_half_up\"\n");
    let pairs = [
        (
            "kde-breeze",
            NtTheme::preset(Preset::KdeBreeze),
            NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.dialog.title_placement = None),
        ),
        (
            "adwaita",
            patched_theme(Preset::Adwaita, &placed),
            patched_theme(Preset::Adwaita, closes),
        ),
    ];
    let mut wrong = Vec::new();
    for ppp in [1.0_f32, 2.0] {
        for (name, stated, unstated) in &pairs {
            // how much lower the title stands with the close button than without it
            let mut downs = [0.0; 2];
            for (theme, down) in [stated, unstated].into_iter().zip(&mut downs) {
                let mut tops = [0.0; 2];
                for (closes, top) in [true, false].into_iter().zip(&mut tops) {
                    let mut stage = Stage::of(theme);
                    stage.ctx.set_pixels_per_point(ppp);
                    stage.closes = closes;
                    let shown = stage.settled();
                    let panel = shown.place()?;
                    let title = shown.text("Title").ok_or("no title")?;
                    *top = title.top() - panel.top();
                }
                *down = tops[0] - tops[1];
            }
            let [kirigami, egui] = downs;
            if !close_to(kirigami, kirigami.round()) {
                wrong.push(format!(
                    "{name} at {ppp}: Kirigami's title {kirigami} lower"
                ));
            }
            if ppp == 2.0 && !close_to(kirigami - egui, 0.5) {
                wrong.push(format!(
                    "{name} at {ppp}: egui's centring {egui} lower, Kirigami's {kirigami}, want \
                     half a point less"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K412, K408 (core round 44): where the theme states `layout.overlay_dialog_placement`
/// `RoundedHalfUp` (kde-breeze), the panel stands at half the spare room of the overlay as the
/// window holds it, `r(r(s × L) / s)`, the half rounded up: a window 302 x 452 device pixels at 0.75
/// (402.67 x 602.67 points) is an overlay of 403 x 603, on which egui's room of 402.67 puts the
/// panel a point before; egui lays the area on the nearest device pixel, and the panel is drawn at
/// Kirigami's place, its fill from the device column `ceil(s × (x + 1))` (at 0.5 in a window 301
/// wide, x 197: column 99, where egui's pixel puts it at 100); a theme that states no placement
/// (adwaita) keeps egui's own centring
/// across, the area's place on the device pixel nearest the room's centre less half the panel: in
/// a window 290 device pixels wide at 0.6 its panel 372 wide at 33 device pixels, where the half
/// rounded up would put it at 34.
#[test]
fn the_panel_stands_by_the_overlay_dialog_placement_where_stated() -> TestResult {
    let mut wrong = Vec::new();
    for (preset, scale, device) in [
        (Preset::KdeBreeze, 0.75, egui::vec2(302.0, 452.0)),
        (Preset::KdeBreeze, 0.5, egui::vec2(301.0, 452.0)),
        (Preset::Adwaita, 0.6, egui::vec2(290.0, 452.0)),
    ] {
        let window = device / scale;
        let theme = NtTheme::preset(preset);
        let mut stage = Stage::of(&theme);
        stage.ctx.set_pixels_per_point(scale);
        stage.window = window;
        stage.body = egui::vec2(190.0, 60.0);
        let shown = stage.settled();
        let panel = shown.place()?;
        let on_device = |v: f32| (v * scale).round() / scale;
        let want = if preset == Preset::KdeBreeze {
            let held = |l: f32| (l + 0.5).floor();
            let at = |l: f32, d: f32| (0.5 * (held(l) - d) + 0.5).floor();
            // the fill's first whole device column inside the line, `ceil(s × (x + 1))`
            let picture = super::pixels::Picture::of(&stage.ctx, shown.out.shapes.clone());
            let ground = egui::Color32::TRANSPARENT;
            let y = panel.center().y;
            let inside = picture.at(ground, egui::pos2(panel.left() + 4.0, y));
            let from = (scale * panel.left()).floor() - 2.0;
            let first = (0..8u8).map(|i| from + f32::from(i)).find(|column| {
                let got = picture.at(ground, egui::pos2((column + 0.5) / scale, y));
                super::pixels::apart(got, inside) <= 1
            });
            let kirigami = (scale * (at(window.x, panel.width()) + 1.0)).ceil();
            if first != Some(kirigami) {
                wrong.push(format!(
                    "{preset:?} at {scale}: the fill from column {first:?}, want {kirigami}"
                ));
            }
            egui::pos2(
                on_device(at(window.x, panel.width())),
                on_device(at(window.y, panel.height())),
            )
        } else {
            let x = on_device(0.5 * (window.x - panel.width()));
            egui::pos2(x, panel.min.y)
        };
        // egui lays a `Ui`'s rectangle on 1/32 of a point (`GuiRounding::round_ui`)
        if (panel.min - want).abs().max_elem() > 1.0 / 32.0 {
            wrong.push(format!(
                "{preset:?}: the panel at {:.4?}, want {want:.4?}, {:.4?} wide",
                panel.min,
                panel.width()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K334 (the design triage's M56 (3)): the title beside the close button stands
/// ceil((34 - h) / 2) lower than with no button, never higher, h the title's height, the odd
/// point above, at the seven fonts measured (7, 8, 9, 11, 12, 13.5 and 14 pt) at scale 1, and at
/// 9, 11 and 13.5 pt at scale 2 the same; the text's own place on its line cancels out, the two
/// titles one height. The height is the theme's `dialog.title` line, which this test does not
/// check: on 2026-12-23 20 for K334's 21 at 8 pt and 30 for its 29 at 12 pt, the others K334's.
#[test]
fn the_title_beside_the_close_button_stands_by_kdes_rule() -> TestResult {
    let mut wrong = Vec::new();
    for (points, scales) in [
        (7.0, &[1.0][..]),
        (8.0, &[1.0]),
        (9.0, &[1.0, 2.0]),
        (11.0, &[1.0, 2.0]),
        (12.0, &[1.0]),
        (13.5, &[1.0, 2.0]),
        (14.0, &[1.0]),
    ] {
        for &ppp in scales {
            let mut tops = [(0.0, 0.0); 2];
            for (closes, top) in [true, false].into_iter().zip(&mut tops) {
                let mut stage = Stage::of(&super::rows::breeze(points));
                stage.ctx.set_pixels_per_point(ppp);
                stage.closes = closes;
                let shown = stage.settled();
                let panel = shown.place()?;
                let title = shown.text("Title").ok_or("no title")?;
                *top = (title.top() - panel.top(), title.height());
            }
            let [(with, high), (without, _)] = tops;
            let lower = (0.5 * (34.0 - high)).ceil().max(0.0);
            if !close_to(with - without, lower) {
                wrong.push(format!(
                    "{points} pt at {ppp}: the title, {high} high, {with} below the panel's top \
                     with the close button, {without} without it, want {lower} more"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K255: Kirigami's footer counts its padding from the panel's outer edge too, the panel's 1 px
/// line inside it, and reaches the buttons' boxes, each frame 1 inside its box (`button.body`'s
/// margin, K261): kde-breeze's buttons' frames stand 9 above the outer bottom and 9 in from the
/// outer trailing edge, 8 apart (the gap 6 between the boxes), the footer their boxes' height and
/// 8 above and below them, left to right and right to left; a dialog whose button row is its
/// widest area is the row's boxes and 8 a side wide.
#[test]
fn the_footer_counts_from_the_outer_edge() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut wrong = Vec::new();
    for direction in [Direction::Ltr, Direction::Rtl] {
        let atlas = atlas_of(&theme, |ctx| ctx.with_direction(direction));
        let mut stage = Stage::on(installed_atlas(&atlas));
        stage.title = None;
        stage.closes = false;
        stage.body = egui::vec2(20.0, 20.0);
        let shown = stage.settled();
        let panel = shown.place()?;
        let body = stage.body_at.get();
        let [yes, no] = [shown.button("Yes")?, shown.button("No")?];
        let row = yes.union(no);
        let trailing = if direction == Direction::Rtl {
            row.left() - panel.left()
        } else {
            panel.right() - row.right()
        };
        let leading = if direction == Direction::Rtl {
            panel.right() - row.right()
        } else {
            row.left() - panel.left()
        };
        let mut check = |what: &str, got: f32, want: f32| {
            if !close_to(got, want) {
                wrong.push(format!("{direction:?}: {what} {got}, want {want}"));
            }
        };
        check("the frames from the trailing edge", trailing, 9.0);
        check("the frames from the leading edge", leading, 9.0);
        check(
            "the frames from the bottom",
            panel.bottom() - row.bottom(),
            9.0,
        );
        let apart = yes.left().max(no.left()) - yes.right().min(no.right());
        check("the frames apart", apart, 8.0);
        check(
            "the footer",
            panel.bottom() - body.bottom(),
            9.0 + row.height() + 9.0,
        );
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Where the theme says the header's and the footer's paddings do not count from the panel's
/// outer edge (`dialog.header_footer_from_outer_edge` `Some(false)`; unstated likewise), they
/// count from the line's inner edge: under kde-breeze so patched the title and the buttons' boxes
/// stand 8 inside the 1 px line, 9 from the outer edge, the buttons' frames 10, and the close
/// button's box 9 below the outer top.
#[test]
fn paddings_from_the_lines_inner_edge_where_the_theme_says_so() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\nheader_footer_from_outer_edge = false\n",
    );
    assert_eq!(
        light(&theme).dialog.header_footer_from_outer_edge,
        Some(false)
    );
    let stage = Stage::of(&theme);
    let shown = stage.settled();
    let panel = shown.place()?;
    let title = shown.text("Title").ok_or("no title")?;
    let close = shown.button("Close")?;
    let no = shown.button("No")?;
    assert!(close_to(title.left(), panel.left() + 9.0), "{title:?}");
    assert!(close_to(close.top(), panel.top() + 9.0 + 1.0), "{close:?}");
    assert!(
        close_to(close.right(), panel.right() - 9.0 - 1.0),
        "{close:?}"
    );
    assert!(close_to(no.right(), panel.right() - 10.0), "{no:?}");
    assert!(close_to(panel.bottom(), no.bottom() + 10.0), "{no:?}");
    Ok(())
}

/// A dialog as wide as its content whose title is its widest area is wide enough for the title
/// and the close button's whole box, its margin with it (K149, K255): under kde-breeze the title
/// is drawn whole, and the box stands 8 from the outer end edge, its frame 1 in from it.
#[test]
fn a_long_title_and_the_close_button_fit() -> TestResult {
    const TITLE: &str = "A title that is wider than the body and the two buttons";
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(light(&theme).dialog.width_from_content, Some(true));
    let mut stage = Stage::of(&theme);
    stage.title = Some(TITLE);
    stage.body = egui::vec2(40.0, 20.0);
    let shown = stage.settled();
    let panel = shown.place()?;
    let title = shown.text(TITLE).ok_or("no title")?;
    let close = shown.button("Close")?;
    assert_eq!(shown.elided(TITLE), Some(false), "{title:?} {panel:?}");
    assert!(
        close_to(close.right(), panel.right() - 8.0 - 1.0),
        "{close:?} {panel:?}"
    );
    assert!(title.right() <= close.left() - 1.0, "{title:?} {close:?}");
    Ok(())
}

/// The title ends `dialog.title_close_gap` before the close button's box (kde-breeze, K833: 4;
/// 30 by a patch), whole in a dialog as wide as its title, and cut off there in a window too
/// narrow for it; the box is the frame's with its margin of 1 (K149, K255).
#[test]
fn the_title_ends_the_stated_gap_before_the_close_button() -> TestResult {
    const TITLE: &str = "A title that is wider than the body and the two buttons";
    let mut wrong = Vec::new();
    for (patch, gap) in [
        ("", 4.0),
        ("[widgets.dialog]\ntitle_close_gap = 30.0\n", 30.0),
    ] {
        let theme = patched_theme(Preset::KdeBreeze, patch);
        assert_eq!(
            light(&theme).dialog.title_close_gap,
            Some(gap),
            "the premise"
        );
        for window in [800.0, 360.0] {
            let mut stage = Stage::of(&theme);
            stage.title = Some(TITLE);
            stage.body = egui::vec2(40.0, 20.0);
            stage.window = egui::vec2(window, 600.0);
            let shown = stage.settled();
            let title = shown.text(TITLE).ok_or("no title")?;
            let close = shown.button("Close")?;
            let room = close.left() - 1.0 - gap;
            let cut = shown.elided(TITLE).ok_or("no title")?;
            let case = format!("{gap} in {window}: {title:?} {close:?}, cut {cut}");
            let ends = if cut {
                title.right() <= room + 0.01
            } else {
                (title.right() - room).abs() <= 1.0
            };
            if !ends || cut != (window < 500.0) {
                wrong.push(case);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A footer that adds nothing takes no room, and the body has its own padding below it.
#[test]
fn a_dialog_without_buttons_has_no_footer() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut stage = Stage::of(&theme);
    stage.footer = false;
    let panel = stage.settled().place()?;
    let body = stage.body_at.get();
    assert!(
        close_to(panel.bottom(), body.bottom() + 9.0),
        "{body:?} {panel:?}"
    );
    Ok(())
}

/// The body keeps its own padding over the footer, as far from the buttons as each platform has it
/// (gnome-rows.md GN-92.18, macos-rows.md F2D-2.3, windows-rows.md W-39 with its line, kde-more.md
/// K136, whose button's box is 1 round its frame), and without a title or a footer it stands as
/// far in there as the panel's ends are. Without the body's own over a footer, adwaita's were 12
/// and windows-11's 25.
#[test]
fn the_body_keeps_its_own_padding_over_the_footer() -> TestResult {
    for (preset, apart, [top, bottom]) in [
        (Preset::KdeBreeze, 9.0, [8.0, 8.0]),
        (Preset::Adwaita, 21.0, [32.0, 24.0]),
        (Preset::MacosTahoe, 16.0, [20.0, 16.0]),
        (Preset::Windows11, 49.0, [24.0, 24.0]),
    ] {
        let theme = NtTheme::preset(preset);
        let mut stage = Stage::of(&theme);
        let yes = stage.settled().button("Yes")?;
        let gap = yes.top() - stage.body_at.get().bottom();
        assert!(close_to(gap, apart), "{preset:?}: {gap}, not {apart}");

        stage.title = None;
        stage.closes = false;
        stage.footer = false;
        // high enough to be over every theme's least height
        stage.body.y = 300.0;
        let panel = stage.settled().place()?;
        let body = stage.body_at.get();
        let line = native_theme_egui::stroke_width_of(&light(&theme).dialog.panel)
            .ok_or(format!("{preset:?} states no line"))?;
        let ends = [body.top() - panel.top(), panel.bottom() - body.bottom()];
        for (got, own) in ends.into_iter().zip([top, bottom]) {
            assert!(close_to(got, own + line), "{preset:?}: {got}, not {own}");
        }
    }
    Ok(())
}

/// Where the theme states no padding of the header and the footer, `dialog.panel`'s goes round
/// the whole dialog once: windows-11's without the two.
#[test]
fn without_area_paddings_one_goes_round_the_whole() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11).with_transform(|r| {
        r.dialog.header_padding = None;
        r.dialog.footer_padding = None;
    });
    let r = light(&theme);
    assert_eq!(r.dialog.header_padding.zip(r.dialog.footer_padding), None);
    let stage = Stage::of(&theme);
    let shown = stage.settled();
    let (panel, body) = (shown.place()?, stage.body_at.get());
    let mut frame = egui::Frame::NONE;
    let _ = stage.ctx.run_ui(at(9.0), |ui| {
        frame = ui.native_frame(native_theme_egui::Surface::Dialog);
    });
    assert_eq!(
        Some(f32::from(frame.inner_margin.left)),
        r.dialog.content_padding(true, true)[3]
    );
    let left = f32::from(frame.inner_margin.left) + frame.stroke.width;
    assert!(
        close_to(body.left(), panel.left() + left),
        "{body:?} {panel:?}"
    );
    let title = shown.text("Title").ok_or("no title")?;
    assert!(close_to(title.left(), panel.left() + left), "{title:?}");
    Ok(())
}

/// K136: a body higher than its room scrolls between a line under the header, in its ninth row,
/// and one above the footer, in its first, over the whole width; a short one has neither.
#[test]
fn a_tall_body_scrolls_between_two_lines() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let color = match light(&theme).dialog.area_line {
        Some(native_theme_egui::native_theme::Stroke::Uniform { color, .. }) => {
            crate::reads::to_color32(color)
        }
        other => return Err(format!("{other:?}").into()),
    };
    assert_eq!(color, egui::Color32::from_rgb(0xc2, 0xc5, 0xc9));
    for (tall, lines) in [(60.0, 0), (900.0, 2)] {
        let mut stage = Stage::of(&theme);
        stage.body.y = tall;
        let shown = stage.settled();
        let panel = shown.place()?;
        let drawn: Vec<egui::Rect> = rects(&shown.out)
            .into_iter()
            .filter(|r| r.fill == color)
            .map(|r| r.rect)
            .collect();
        assert_eq!(drawn.len(), lines, "{tall}: {drawn:?}");
        for line in &drawn {
            assert!(close_to(line.height(), 1.0), "{line:?}");
            assert!(close_to(line.left(), panel.left() + 1.0), "{line:?}");
            assert!(close_to(line.right(), panel.right() - 1.0), "{line:?}");
        }
        if let [under, over] = drawn.as_slice() {
            let yes = shown.button("Yes")?;
            // the footer's padding to the button's box, its frame 1 inside (K261)
            assert!(close_to(over.top(), yes.top() - 9.0), "{over:?} {yes:?}");
            let title = shown.text("Title").ok_or("no title")?;
            let close = shown.button("Close")?;
            // the header's last row: 8 + 34 + 9 = 51 from the panel's outer top (K255)
            assert!(close_to(under.bottom(), panel.top() + 51.0), "{under:?}");
            assert!((close.center().y - title.center().y).abs() <= 0.5);
            assert_eq!(panel.height(), 600.0 - 16.0, "8 to each edge");
        }
    }
    Ok(())
}

/// GN-92.11: where `dialog.area_line_placement` is `FooterOverMore` the line stands on the last
/// row above the footer while the body has more below, at its top and in its middle, and is gone
/// at its end; none under the header.
#[test]
fn the_line_above_the_footer_goes_at_the_bodys_end() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\narea_line_placement = \"footer_over_more\"\n",
    );
    let color = egui::Color32::from_rgb(0xc2, 0xc5, 0xc9);
    let mut stage = Stage::of(&theme);
    stage.body.y = 900.0;
    let first = stage.settled();
    let over = first.place()?.center();
    for (ms, by, more) in [
        (0.0, 0.0, true),
        (2000.0, -100.0, true),
        (4000.0, -5000.0, false),
    ] {
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = stage.pass(ms, enter(over));
        let _ = stage.pass(ms + 20.0, vec![wheel]);
        // the wheel's way runs out over some passes
        for i in 2..60 {
            let _ = stage.pass(ms + 20.0 * f64::from(i), vec![]);
        }
        let shown = stage.pass(ms + 1500.0, vec![]);
        let drawn: Vec<egui::Rect> = rects(&shown.out)
            .into_iter()
            .filter(|r| r.fill == color)
            .map(|r| r.rect)
            .collect();
        assert_eq!(drawn.len(), usize::from(more), "{by}: {drawn:?}");
        for line in &drawn {
            let yes = shown.button("Yes")?;
            // the footer's padding to the button's box, its frame 1 inside (K261)
            assert!(close_to(line.bottom(), yes.top() - 9.0), "{line:?} {yes:?}");
            assert!(close_to(line.height(), 1.0), "{line:?}");
        }
    }
    Ok(())
}

/// Over the footer's line its colour runs out into nothing `dialog.area_line_shade` above it, as
/// wide as the line, and only while the line is there. Without the code the line stands alone.
#[test]
fn the_footers_line_runs_out_upwards() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\narea_line_placement = \"footer_over_more\"\narea_line_shade = 4.0\n",
    );
    let color = egui::Color32::from_rgb(0xc2, 0xc5, 0xc9);
    for (tall, stands) in [(900.0, true), (60.0, false)] {
        let mut stage = Stage::of(&theme);
        stage.body.y = tall;
        let shown = stage.settled();
        let shades: Vec<egui::Mesh> = flat(&shown.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Mesh(mesh) if mesh.vertices.iter().any(|v| v.color == color) => {
                    Some((*mesh).clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(shades.len(), usize::from(stands), "{tall}");
        let Some(shade) = shades.first() else {
            continue;
        };
        let line = rects(&shown.out)
            .into_iter()
            .find(|r| r.fill == color)
            .ok_or("no line")?
            .rect;
        let over = shade.calc_bounds();
        assert!(close_to(over.bottom(), line.top()), "{over:?} {line:?}");
        assert!(close_to(over.height(), 4.0), "{over:?}");
        assert!(close_to(over.width(), line.width()), "{over:?} {line:?}");
        for v in &shade.vertices {
            let at_line = close_to(v.pos.y, line.top());
            let wanted = if at_line {
                color
            } else {
                egui::Color32::TRANSPARENT
            };
            assert_eq!(v.color, wanted, "{v:?}");
        }
    }
    Ok(())
}

/// The line goes in the pass that paints the body at its end, not in the one before it, which has
/// the wheel's way and paints the body where it was: in each pass it stands while the body's end
/// is painted below the edge it scrolls under.
#[test]
fn the_line_above_the_footer_goes_with_the_painted_body() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\narea_line_placement = \"footer_over_more\"\n",
    );
    let color = egui::Color32::from_rgb(0xc2, 0xc5, 0xc9);
    let mut stage = Stage::of(&theme);
    stage.body.y = 900.0;
    let over = stage.settled().place()?.center();
    let _ = stage.pass(0.0, enter(over));
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -5000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    let mut wheel = vec![wheel];
    let mut stood = Vec::new();
    for i in 1..60 {
        let shown = stage.pass(20.0 * f64::from(i), std::mem::take(&mut wheel));
        // the footer's padding to the button's box, its frame 1 inside (K261)
        let edge = shown.button("Yes")?.top() - 9.0;
        let below = stage.body_at.get().bottom() - edge >= 0.5;
        let drawn = rects(&shown.out).iter().any(|r| r.fill == color);
        assert_eq!(drawn, below, "pass {i}: {:?}, {edge}", stage.body_at.get());
        stood.push(drawn);
    }
    assert!(stood.contains(&true) && stood.contains(&false), "{stood:?}");
    Ok(())
}

/// windows-rows.md W-16, W-39: windows-11's line stands above the command area alone, in a dialog
/// whose body scrolls and in one whose body does not, in a row of its own over the area's fill,
/// 24 above the buttons; drawn while the body scrolls alone, the second had none.
#[test]
fn windows_line_stands_over_the_command_area_always() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let r = light(&theme);
    let color = match r.dialog.area_line {
        Some(native_theme_egui::native_theme::Stroke::Uniform { color, .. }) => {
            crate::reads::to_color32(color)
        }
        other => return Err(format!("{other:?}").into()),
    };
    let row = match r.dialog.button_row.fill {
        native_theme_egui::native_theme::Paint::Solid(fill) => crate::reads::to_color32(fill),
        ref other => return Err(format!("{other:?}").into()),
    };
    let pad = r.dialog.footer_padding.ok_or("no footer padding")?.top;
    for tall in [60.0, 900.0] {
        let mut stage = Stage::of(&theme);
        stage.body.y = tall;
        let shown = stage.settled();
        let panel = shown.place()?;
        let lines: Vec<egui::Rect> = rects(&shown.out)
            .into_iter()
            .filter(|r| r.fill == color && close_to(r.rect.height(), 1.0))
            .map(|r| r.rect)
            .collect();
        let [line] = lines.as_slice() else {
            return Err(format!("{tall}: {lines:?}").into());
        };
        assert!(close_to(line.left(), panel.left() + 1.0), "{line:?}");
        assert!(close_to(line.right(), panel.right() - 1.0), "{line:?}");
        // the panel's whole shape, cut at the footer's top (`Panel::fill_row`)
        let over_fill = shown.out.shapes.iter().any(|s| {
            let mut shapes = flat_shape(s.shape.clone()).into_iter();
            close_to(s.clip_rect.top(), line.top())
                && shapes.any(|s| as_rect(&s).is_some_and(|r| r.fill == row))
        });
        assert!(over_fill, "{tall}: {line:?}");
        let gap = shown.button("Yes")?.top() - line.bottom();
        assert!(close_to(gap, pad), "{tall}: {gap}, not {pad}");
    }
    Ok(())
}

/// K189: the panel keeps 8 from the edges of a window smaller than its content, and its body
/// scrolls; the scrim still covers the whole window.
#[test]
fn the_dialog_keeps_eight_from_a_small_window() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let mut stage = Stage::of(&theme);
    stage.window = egui::vec2(200.0, 120.0);
    stage.body = egui::vec2(400.0, 300.0);
    stage.footer = false;
    let shown = stage.settled();
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, stage.window);
    let panel = shown.place()?;
    assert_eq!(panel, window.shrink(8.0));
    assert_eq!(stage.body_at.get().size(), stage.body, "the body scrolls");
    let scrim = rects(&shown.out)
        .into_iter()
        .find(|r| r.fill.a() > 0 && r.fill.a() < 255 && r.rect.min == egui::Pos2::ZERO)
        .ok_or("no scrim")?;
    assert_eq!(scrim.rect, window);
    Ok(())
}

/// K62: the dialog comes in over 200 ms, ease-in-out quad, from 36 px below its place, its
/// scrim with it and at its place.
#[test]
fn the_dialog_rises_and_fades_in() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let stage = Stage::of(&theme);
    // the pass egui measures it in
    let _ = stage.pass(0.0, vec![]);
    for (ms, s) in [
        (0.0, 0.0),
        (50.0, 0.125),
        (100.0, 0.5),
        (150.0, 0.875),
        (200.0, 1.0),
    ] {
        let shown = stage.pass(ms, vec![]);
        // at no opacity the layer paints nothing (`draw_layer_at`)
        if s == 0.0 {
            assert_eq!(shown.drawn(), None, "{ms}: unseen");
            continue;
        }
        let (alpha, down) = shown.drawn().ok_or("no panel")?;
        assert!((alpha - s).abs() <= 1.0 / 255.0, "{ms}: {alpha}");
        assert!(close_to(down, 36.0 * (1.0 - s)), "{ms}: {down}");
        let (scrim, still) = shown.scrim().unwrap_or((egui::Color32::TRANSPARENT, 0.0));
        let dark = f32::from(scrim.a()) / 255.0;
        assert!((dark - 0.3 * s).abs() <= 1.0 / 255.0, "{ms}: {scrim:?}");
        assert!(close_to(still, 0.0), "{ms}: the scrim moved {still}");
        if ms < 200.0 {
            assert!(super::busy::repaint_delay(&shown.out)?.is_zero(), "{ms}");
        }
    }
    // egui paints one frame more than it is asked for
    let _ = stage.pass(210.0, vec![]);
    let still = super::busy::repaint_delay(&stage.pass(220.0, vec![]).out)?;
    assert!(!still.is_zero(), "nothing changes any more");
    Ok(())
}

/// K189: closed, the dialog leaves the way it came, half gone after 100 of 200 ms, and keeps
/// the window under it out of reach and itself shut until it is gone; the window's focus comes
/// back then.
#[test]
fn the_dialog_leaves_backwards_and_keeps_the_window_until_gone() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let stage = Stage::of(&theme);
    stage.open.set(false);
    let behind = {
        let _ = stage.pass(-4000.0, vec![]);
        stage.pass(-4000.0, vec![]).button("Behind")?.center()
    };
    let _ = click(&stage, -3900.0, behind);
    assert_eq!(stage.clicks.get(), 1);
    let focused = stage.ctx.memory(|m| m.focused()).ok_or("no focus")?;
    stage.open.set(true);
    let shown = stage.settled();
    // Kirigami's dialog has the focus itself, on none of its widgets (K234, K377)
    let inside = stage.ctx.memory(|m| m.focused());
    assert_eq!(inside, None, "the dialog's now");
    let yes = shown.button("Yes")?.center();
    stage.open.set(false);
    let start = stage.pass(0.0, vec![]);
    assert_eq!(start.drawn(), Some((1.0, 0.0)), "the first frame");
    let half = stage.pass(100.0, vec![]);
    let (alpha, down) = half.drawn().ok_or("gone too early")?;
    assert!((alpha - 0.5).abs() <= 1.0 / 255.0, "{alpha}");
    assert!(close_to(down, 18.0), "{down}");
    let (scrim, _) = half.scrim().ok_or("no scrim")?;
    assert!(
        (f32::from(scrim.a()) / 255.0 - 0.15).abs() <= 1.0 / 255.0,
        "{scrim:?}"
    );
    let _ = click(&stage, 120.0, behind);
    let _ = click(&stage, 140.0, yes);
    assert_eq!((stage.clicks.get(), stage.choice.get()), (1, None));
    assert!(
        !stage.closed.get(),
        "a dialog that leaves is not closed again"
    );
    let gone = stage.pass(200.0, vec![]);
    assert!(gone.panel.is_none() && gone.scrim().is_none());
    assert_eq!(stage.ctx.memory(|m| m.focused()), Some(focused));
    let _ = stage.pass(210.0, vec![]);
    let _ = click(&stage, 220.0, behind);
    assert_eq!(stage.clicks.get(), 2, "the window is back");
    Ok(())
}

/// Open again on its way out, the dialog turns back from where it stands.
#[test]
fn a_dialog_opened_again_turns_back() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let stage = Stage::of(&theme);
    let _ = stage.settled();
    stage.open.set(false);
    let _ = stage.pass(0.0, vec![]);
    let _ = stage.pass(100.0, vec![]);
    stage.open.set(true);
    let (turned, _) = stage.pass(100.0, vec![]).drawn().ok_or("no panel")?;
    assert!((turned - 0.5).abs() <= 1.0 / 255.0, "{turned}");
    assert_eq!(stage.pass(200.0, vec![]).drawn(), Some((1.0, 0.0)));
    Ok(())
}

/// Under less motion than full, and where the theme states no way, the dialog is there in the
/// first pass egui draws it in, unseen in the one it is closed in, which lays it out once so
/// that a field in it sees the focus leave (kde-more.md K270), and gone in the next. `ScaleFade`
/// with no scale stated is drawn as a fade.
#[test]
fn no_motion_and_a_fade_alone() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let still = installed_still(&theme);
    let none = installed(&patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\nentrance = \"none\"\n",
    ));
    for ctx in [still, none] {
        let stage = Stage::on(ctx);
        let _ = stage.pass(0.0, vec![]);
        assert_eq!(stage.pass(0.0, vec![]).drawn(), Some((1.0, 0.0)));
        stage.open.set(false);
        // the hidden pass lays it out and paints nothing (`draw_layer_at` at no opacity)
        let hidden = stage.pass(10.0, vec![]);
        assert!(hidden.panel.is_some(), "laid out once more");
        assert_eq!(hidden.drawn(), None, "unseen");
        assert!(stage.pass(10.0, vec![]).panel.is_none());
    }
    let scaled = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\nentrance = \"scale_fade\"\n",
    );
    let stage = Stage::of(&scaled);
    let _ = stage.pass(0.0, vec![]);
    let (alpha, down) = stage.pass(100.0, vec![]).drawn().ok_or("no panel")?;
    assert!(
        (alpha - 0.5).abs() <= 1.0 / 255.0 && down == 0.0,
        "{alpha} {down}"
    );
    Ok(())
}

/// K136, K189: Escape, a click outside the panel and the close button close a dialog that can be
/// closed, a click in the panel does not; one that cannot has no close button.
#[test]
fn escape_and_a_click_outside_close_it() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let stage = Stage::of(&theme);
    let shown = stage.settled();
    let panel = shown.place()?;
    let close = shown.button("Close")?;
    assert!(
        close_to(close.right(), panel.right() - 9.0),
        "{close:?} {panel:?}"
    );
    let escape = || {
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let _ = click(&stage, 0.0, stage.body_at.get().center());
    assert!(!stage.closed.get(), "in the panel");
    let outside = egui::pos2(20.0, 580.0);
    let _ = stage.pass(100.0, enter(outside));
    let _ = stage.pass(100.0, press(outside, true));
    assert!(!stage.closed.get(), "the press alone");
    let _ = stage.pass(100.0, press(outside, false));
    assert!(stage.closed.replace(false), "outside");
    let _ = stage.pass(200.0, escape());
    assert!(stage.closed.replace(false), "Escape");
    let _ = click(&stage, 300.0, close.center());
    assert!(stage.closed.replace(false), "the close button");

    let mut held = Stage::of(&theme);
    held.closes = false;
    let shown = held.settled();
    assert!(shown.named("Close").is_none());
    let _ = held.pass(0.0, escape());
    let _ = click(&held, 0.0, outside);
    assert!(held.pass(10.0, vec![]).panel.is_some());
    Ok(())
}

/// The close button keeps its place and size while the pointer is on it (its size is from its
/// framed look at rest).
#[test]
fn the_close_button_does_not_grow() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let stage = Stage::of(&theme);
    let close = stage.settled().button("Close")?;
    let _ = stage.pass(0.0, enter(close.center()));
    let _ = stage.pass(50.0, vec![]);
    assert_eq!(stage.pass(300.0, vec![]).button("Close")?, close);
    Ok(())
}

/// The close button lays its icon in the square of the icon's side, the picture in its own shape
/// in the middle of it: with its image served square, then wider than it is tall and taller than
/// wide ([`Shaped`]), the button is one size and the picture keeps the shape served, never
/// stretched to the square as egui paints an image atom of a size of its own
/// (`Atom::atom_size`) across that size. Under kde-breeze with the bundled Material set, whose
/// `IconRole::WindowClose` the button shows; an SF Symbol's raster is no square.
#[cfg(feature = "material-icons")]
#[test]
fn the_close_buttons_icon_keeps_its_shape_in_its_square() -> TestResult {
    use native_theme_egui::native_theme::icons::IconSet;
    let theme =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.icons.set = IconSet::Material);
    let mut boxes = [egui::Rect::NOTHING; 3];
    let mut pictures: [Vec<egui::Rect>; 3] = Default::default();
    for (i, wide) in [None, Some(true), Some(false)].into_iter().enumerate() {
        let stage = Stage::of(&theme);
        stage
            .ctx
            .add_image_loader(std::sync::Arc::new(Shaped { wide }));
        let shown = stage.settled();
        boxes[i] = shown.button("Close")?;
        pictures[i] = pictures_in(&shown.out, boxes[i]);
    }
    let [square, wide, tall] = &pictures;
    let misses = keeps_its_shape("Close", boxes, [square, wide, tall]);
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// An image loader for the tests: every image a white square, so that a button's tint is what is
/// drawn.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
struct Square;

#[cfg(all(target_os = "linux", feature = "system-icons"))]
impl egui::load::ImageLoader for Square {
    fn id(&self) -> &'static str {
        "native_theme_egui_widgets::tests::dialog::Square"
    }

    fn load(
        &self,
        _ctx: &egui::Context,
        _uri: &str,
        _size_hint: egui::SizeHint,
    ) -> egui::load::ImageLoadResult {
        let image = egui::ColorImage::filled([16, 16], egui::Color32::WHITE);
        Ok(egui::load::ImagePoll::Ready {
            image: std::sync::Arc::new(image),
        })
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

/// K67, K136: the icons by name. The close button has `window-close-symbolic` at rest and
/// `window-close` under the pointer, which is also the icon of its role where the theme has no
/// symbolic one; OK and Cancel have `dialog-ok` and `dialog-cancel`, or none, which in Breeze's
/// form are loaded white and tinted in light and in dark. The icon themes (kde-breeze's `breeze`
/// and `breeze-dark`) are fixtures in a child process; an image with no loader, as here, is
/// drawn as its name.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_icons_are_found_by_name() -> TestResult {
    use native_theme_test_fixtures::{
        Child, follow_color_scheme, in_child, run, write_scalable_theme,
    };
    const NAME: &str = "tests::dialog::the_icons_are_found_by_name";
    const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M0 0h16v16H0z"/></svg>"#;
    // one colour as Breeze writes it, its stylesheet's `ColorScheme-Text` class
    const BREEZE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><style id="current-color-scheme">.ColorScheme-Text { color:#010203; }</style><path class="ColorScheme-Text" style="fill:currentColor" d="M2 8l4 4 8-8z"/></svg>"#;
    fn icons(shown: &Frame) -> Vec<String> {
        flat(&shown.out.shapes)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Text(t) => t.galley.text().strip_prefix("\u{26a0}\u{fe0f}"),
                _ => None,
            })
            .map(str::to_owned)
            .collect()
    }
    if in_child() {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let stage = Stage::of(&theme);
        let shown = stage.settled();
        let close = shown.button("Close")?.center();
        let rest = icons(&shown);
        let _ = stage.pass(0.0, enter(close));
        let _ = stage.pass(10.0, vec![]);
        let hot = icons(&stage.pass(500.0, vec![]));
        let full = native_theme_test_fixtures::icons_dir()
            .ok_or("no fixture")?
            .join("breeze/scalable/dialog-ok.svg")
            .exists();
        if full {
            let row = ["dialog-ok", "dialog-cancel"];
            assert_eq!(rest, ["window-close-symbolic", row[0], row[1]]);
            assert_eq!(hot, ["window-close", row[0], row[1]]);
            // round O's report: the icon of one colour is white, for its button to tint, in
            // Breeze's form (its stylesheet's `ColorScheme-Text`) in light and in dark, where
            // the tint follows the scheme (review P, should 3)
            let mut by_scheme = Vec::new();
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let stage = Stage::of(&theme);
                stage.ctx.set_theme(scheme);
                stage.ctx.add_image_loader(std::sync::Arc::new(Square));
                let _ = stage.settled();
                let shown = stage.pass(1000.0, vec![]);
                by_scheme.push(yes_and_no(&stage, &shown, scheme)?);
            }
            assert_ne!(by_scheme[0], by_scheme[1], "the tint follows the scheme");
        } else {
            let role = native_theme_egui::native_theme::icons::IconRole::WindowClose;
            assert_eq!(rest, [role.name()]);
            assert_eq!(hot, ["window-close"]);
        }
        return Ok(());
    }
    run(NAME, Child::kde("breeze"), |icons| {
        for name in ["breeze", "breeze-dark"] {
            write_scalable_theme(
                icons,
                name,
                &[
                    ("window-close-symbolic", ICON),
                    ("window-close", ICON),
                    ("dialog-ok", BREEZE),
                    ("dialog-cancel", BREEZE),
                ],
            )?;
            follow_color_scheme(icons, name)?;
        }
        Ok(())
    })?;
    run(NAME, Child::kde("breeze"), |icons| {
        write_scalable_theme(icons, "breeze", &[("window-close", ICON)])
    })?;
    Ok(())
}

/// The tints of the pictures on the buttons Yes and No of `shown`, a pass of `stage` in
/// `scheme`, each one picture loaded white and tinted in another colour.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn yes_and_no(
    stage: &Stage,
    shown: &Frame,
    scheme: egui::Theme,
) -> Result<Vec<egui::Color32>, Box<dyn std::error::Error>> {
    let mut all = Vec::new();
    for name in ["Yes", "No"] {
        let button = shown.button(name)?;
        let mut tints = Vec::new();
        for shape in flat(&shown.out.shapes) {
            let egui::Shape::Rect(shape) = shape else {
                continue;
            };
            let Some(brush) = shape.brush.as_ref() else {
                continue;
            };
            if !button.contains_rect(shape.rect) {
                continue;
            }
            tints.push(shape.fill);
            let manager = stage.ctx.tex_manager();
            let meta = manager.read().meta(brush.fill_texture_id).cloned();
            let uri = meta.ok_or("the image's texture")?.name;
            let bytes = stage.ctx.try_load_bytes(&uri).map_err(|e| e.to_string())?;
            let egui::load::BytesPoll::Ready { bytes, .. } = bytes else {
                return Err(format!("{uri}: no bytes").into());
            };
            let svg = String::from_utf8_lossy(&bytes);
            assert!(svg.contains("#ffffff"), "{scheme:?} {name}: {svg}");
            assert!(!svg.contains("currentColor"), "{scheme:?} {name}: {svg}");
        }
        assert_eq!(tints.len(), 1, "{scheme:?} {name}: one picture");
        assert!(
            tints
                .iter()
                .all(|t| *t != egui::Color32::WHITE && t.a() > 0),
            "{scheme:?} {name}: tinted, {tints:?}"
        );
        all.extend(tints);
    }
    Ok(all)
}

/// A press on a button answers with it, in the order the theme states: K66 for KDE, the primary
/// last for GNOME.
#[test]
fn the_buttons_answer_and_stand_in_the_themes_order() -> TestResult {
    for (preset, accept_first) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        let stage = Stage::of(&NtTheme::preset(preset));
        let shown = stage.settled();
        let [yes, no] = [shown.button("Yes")?, shown.button("No")?];
        assert_eq!(yes.left() < no.left(), accept_first, "{preset:?}");
        let _ = click(&stage, 0.0, yes.center());
        assert_eq!(stage.choice.get(), Some(Choice::Accept), "{preset:?}");
        let _ = click(&stage, 100.0, no.center());
        assert_eq!(stage.choice.get(), Some(Choice::Reject), "{preset:?}");
    }
    Ok(())
}

/// Right to left, the dialog is mirrored: the buttons at the left end, OK right of Cancel, the
/// title at the right and the close button at the left.
#[test]
fn the_buttons_mirror_right_to_left() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl));
    let stage = Stage::on(installed_atlas(&atlas));
    let shown = stage.settled();
    let panel = shown.place()?;
    let [yes, no] = [shown.button("Yes")?, shown.button("No")?];
    // the footer's padding from the panel's outer edge (K255) and the gap reach the buttons'
    // boxes, each frame 1 inside its box (K261)
    assert!(close_to(no.left(), panel.left() + 9.0), "{no:?} {panel:?}");
    assert!(close_to(yes.left(), no.right() + 8.0), "{yes:?} {no:?}");
    let title = shown.text("Title").ok_or("no title")?;
    // the header's padding from the panel's outer edge (K255); the close button's frame 1 in
    // from its box (K149)
    assert!(
        close_to(title.right(), panel.right() - 8.0),
        "{title:?} {panel:?}"
    );
    assert!(close_to(
        shown.button("Close")?.left(),
        panel.left() + 8.0 + 1.0
    ));
    Ok(())
}

/// The buttons of a row of roles in the application's order: Cancel, Apply, OK and Help.
fn four_roles() -> Vec<DialogButton> {
    [
        (DialogButtonRole::Reject, "Cancel"),
        (DialogButtonRole::Apply, "Apply"),
        (DialogButtonRole::Accept, "OK"),
        (DialogButtonRole::Help, "Help"),
    ]
    .into_iter()
    .map(|(role, text)| DialogButton::new(role, text))
    .collect()
}

/// K66, K375, K376: a row of roles stands in the order `dialog.button_places` gives, kde-breeze's
/// Help, OK, Apply and Cancel, at the row's right end, `dialog.button_gap` apart, mirrored right
/// to left; a press answers with the button's index in the application's order. Where the theme
/// places none of them (adwaita), the application's order.
#[test]
fn a_row_of_roles_stands_in_the_themes_order_of_roles() -> TestResult {
    let names = ["Cancel", "Apply", "OK", "Help"];
    let roles = four_roles();
    let row = |stage: &Stage| -> Result<Vec<egui::Rect>, String> {
        let shown = stage.settled();
        names.iter().map(|name| shown.button(name)).collect()
    };
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let gap = r.dialog.button_gap;
    let mut stage = Stage::of(&theme);
    stage.roles = Some(roles.clone());
    let panel = stage.settled().place()?;
    let [cancel, apply, ok, help] =
        <[egui::Rect; 4]>::try_from(row(&stage)?).map_err(|_| "four buttons")?;
    // each frame 1 inside its box (K261), the boxes `gap` apart
    for (before, after) in [(help, ok), (ok, apply), (apply, cancel)] {
        assert!(
            close_to(after.left(), before.right() + gap + 2.0),
            "{before:?} {after:?}"
        );
    }
    assert!(
        close_to(cancel.right(), panel.right() - 9.0),
        "{cancel:?} {panel:?}"
    );
    // each button's frame by its index in the application's order, as assistive technology
    // reads it
    let frames = stage.frames.borrow().clone();
    assert_eq!(frames.len(), 4, "a frame a button");
    for (frame, read) in frames.iter().zip([cancel, apply, ok, help]) {
        assert!(
            close_to(frame.left(), read.left()) && close_to(frame.right(), read.right()),
            "{frame:?} {read:?}"
        );
    }
    let _ = click(&stage, 0.0, apply.center());
    assert_eq!(stage.pressed.get(), Some(1), "Apply");
    let _ = click(&stage, 100.0, help.center());
    assert_eq!(stage.pressed.get(), Some(3), "Help");

    let atlas = atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl));
    let mut stage = Stage::on(installed_atlas(&atlas));
    stage.roles = Some(roles.clone());
    let panel = stage.settled().place()?;
    let [cancel, apply, ok, help] =
        <[egui::Rect; 4]>::try_from(row(&stage)?).map_err(|_| "four buttons")?;
    assert!(cancel.right() < apply.left() && apply.right() < ok.left());
    assert!(ok.right() < help.left());
    assert!(
        close_to(cancel.left(), panel.left() + 9.0),
        "{cancel:?} {panel:?}"
    );

    let adwaita = NtTheme::preset(Preset::Adwaita);
    let places = light(&adwaita).dialog.button_places(
        &roles
            .iter()
            .map(|_| DialogButtonRole::Help)
            .collect::<Vec<_>>(),
    );
    assert_eq!(places, None, "the premise: adwaita places no Help");
    let mut stage = Stage::of(&adwaita);
    stage.roles = Some(roles);
    let [cancel, apply, ok, help] =
        <[egui::Rect; 4]>::try_from(row(&stage)?).map_err(|_| "four buttons")?;
    assert!(cancel.right() < apply.left() && apply.right() < ok.left());
    assert!(ok.right() < help.left());
    Ok(())
}

/// The fills of the rectangles `frame` painted inside `rect`.
fn fills_in(frame: &Frame, rect: egui::Rect) -> Vec<egui::Color32> {
    flat(&frame.out.shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(r) if rect.expand(1.0).contains_rect(r.rect) && r.fill.a() > 0 => {
                Some(r.fill)
            }
            _ => None,
        })
        .collect()
}

/// K66, K374: where the theme's `dialog.default_button` names a role, the first button of that
/// role in the application's order is drawn as the default button (`button.body(DEFAULT)`'s
/// fill), the others not; where no button has that role, or the theme states none (kde-breeze,
/// K377), none is. Fails on a row that does not read the role `dialog.default_button` names.
#[test]
fn a_row_of_roles_takes_the_themes_default_button() -> TestResult {
    use native_theme_egui::fill_of;
    use native_theme_egui::native_theme::{DialogDefaultButton, WidgetState};
    let names = ["Cancel", "Apply", "OK", "Help"];
    let base = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&base);
    let default = fill_of(&r.button.body(WidgetState::DEFAULT), "default")
        .ok()
        .flatten()
        .ok_or("a default button's fill")?;
    let plain = fill_of(&r.button.body(WidgetState::NONE), "plain")
        .ok()
        .flatten()
        .ok_or("a button's fill")?;
    assert_ne!(
        default, plain,
        "the premise: the default button is drawn apart"
    );
    assert_eq!(
        r.dialog.default_button,
        Some(DialogDefaultButton::None),
        "the premise: kde-breeze states none (K377)"
    );
    let cases: [(Option<DialogDefaultButton>, Option<&str>); 4] = [
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Accept)),
            Some("OK"),
        ),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Apply)),
            Some("Apply"),
        ),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Reset)),
            None,
        ),
        (Some(DialogDefaultButton::None), None),
    ];
    for (stated, want) in cases {
        let theme = base
            .clone()
            .with_transform(move |r| r.dialog.default_button = stated);
        let mut stage = Stage::of(&theme);
        stage.roles = Some(four_roles());
        let shown = stage.settled();
        for name in names {
            let fills = fills_in(&shown, shown.button(name)?);
            let drawn = fills.contains(&default);
            assert_eq!(drawn, want == Some(name), "{stated:?}: {name} {fills:?}");
        }
    }
    Ok(())
}

/// K66: the row stands where `dialog.button_align` puts it: at the footer's leading end, its
/// first button the footer's padding (9) from the panel's left, or centred along it; kde-breeze's
/// own `End` is [`a_row_of_roles_stands_in_the_themes_order_of_roles`]'s. Fails on a row that
/// stands at the trailing end whatever the theme states.
#[test]
fn a_row_of_roles_stands_where_the_theme_aligns_it() -> TestResult {
    use native_theme_egui::native_theme::DialogButtonAlign;
    for align in [DialogButtonAlign::Start, DialogButtonAlign::Center] {
        let theme = NtTheme::preset(Preset::KdeBreeze)
            .with_transform(move |r| r.dialog.button_align = Some(align));
        let mut stage = Stage::of(&theme);
        stage.roles = Some(four_roles());
        // a body wider than the row, so that the row has room to stand in
        stage.body = egui::vec2(600.0, 60.0);
        let shown = stage.settled();
        let panel = shown.place()?;
        // kde-breeze's order: Help first, Cancel last
        let (first, last) = (shown.button("Help")?, shown.button("Cancel")?);
        match align {
            DialogButtonAlign::Start => assert!(
                close_to(first.left(), panel.left() + 9.0),
                "{align:?}: {first:?} {panel:?}"
            ),
            _ => {
                let middle = 0.5 * (first.left() + last.right());
                assert!(
                    (middle - panel.center().x).abs() <= 1.0,
                    "{align:?}: {first:?} to {last:?} in {panel:?}"
                );
            }
        }
        assert!(
            last.right() < panel.right() - 9.0 - 1.0,
            "{align:?}: not at the trailing end, {last:?} {panel:?}"
        );
    }
    Ok(())
}

/// K1070 (probe Q47, `Kirigami.Dialog`): each standard button of a footer is
/// `min(natural, floor((F − left − right − gap (n − 1)) / n))` wide, `F` the footer's width,
/// with no least width, the row ending at the right padding: OK keeps its own width beside a
/// cut Restore Defaults, and the room it leaves goes to no other, in a window too narrow for
/// the row as at the dialog's own width, where sharing only a row that does not fit would cut
/// none. Each width counted on the button's box, its frame 1 inside (K261).
#[test]
fn a_kirigami_footer_gives_each_button_a_share_up_to_its_own() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert_eq!(
        r.dialog.button_row_shares,
        Some(DialogButtonShares::EqualUpToNatural),
        "the premise"
    );
    let padding = r.dialog.footer_padding.ok_or("no footer padding")?;
    let gap = r.dialog.button_gap;
    let names = ["OK", "Cancel", "Restore Defaults"];
    let roles: Vec<DialogButton> = [
        DialogButtonRole::Accept,
        DialogButtonRole::Reject,
        DialogButtonRole::Reset,
    ]
    .into_iter()
    .zip(names)
    .map(|(role, text)| DialogButton::new(role, text))
    .collect();
    let laid = |window: f32, body: f32| -> Result<(egui::Rect, Vec<egui::Rect>), String> {
        let mut stage = Stage::of(&theme);
        stage.window = egui::vec2(window, 600.0);
        stage.body = egui::vec2(body, 40.0);
        stage.roles = Some(roles.clone());
        let shown = stage.settled();
        let frames: Result<Vec<egui::Rect>, String> =
            names.iter().map(|name| shown.button(name)).collect();
        Ok((shown.place()?, frames?))
    };
    // a body so wide that the widest button has no more than its share
    let (_, natural) = laid(800.0, 500.0)?;
    let own = |frame: &egui::Rect| frame.width() + 2.0;
    // the dialog as wide as its content, the row its widest: under kde-breeze the boxes are 84,
    // 84 and 114 with two gaps of 6 (294), a share of 94; then a window that leaves the row less
    // than its own width, but a share wider than OK's box: one of 312 leaves it 280, a share of 89
    for window in [800.0, 312.0] {
        let (panel, shared) = laid(window, 40.0)?;
        let room = panel.width() - padding.left - padding.right - gap - gap;
        let share = (room / 3.0).floor();
        let case = format!("{panel:?}, share {share}, {natural:?}, {shared:?}");
        let (ok, defaults) = (natural.first(), natural.last());
        assert!(
            ok.is_some_and(|ok| own(ok) < share) && defaults.is_some_and(|d| own(d) > share),
            "the premise: OK within its share, Restore Defaults past it: {case}"
        );
        let whole: f32 = natural.iter().map(own).sum();
        assert_eq!(whole <= room, window > 400.0, "the premise: {case}");
        for (wide, cut) in natural.iter().zip(&shared) {
            assert!(
                close_to(own(cut), own(wide).min(share)),
                "{wide:?} {cut:?}: {case}"
            );
            // the label cut on its one line, not wrapped onto a second
            assert!(
                close_to(cut.height(), wide.height()),
                "{wide:?} {cut:?}: {case}"
            );
        }
        let mut boxes = shared.clone();
        boxes.sort_by(|a, b| a.left().total_cmp(&b.left()));
        for pair in boxes.windows(2) {
            if let [before, after] = pair {
                assert!(close_to(after.left(), before.right() + gap + 2.0), "{case}");
            }
        }
        let last = boxes.last().ok_or("no button")?;
        assert!(
            close_to(last.right() + 1.0, panel.right() - padding.right),
            "the row's end: {case}"
        );
    }
    // a custom action of the application's own in the row: no button narrows
    let mut with_action = roles.clone();
    with_action.push(DialogButton::new(DialogButtonRole::Action, "Act"));
    let mut stage = Stage::of(&theme);
    stage.window = egui::vec2(312.0, 600.0);
    stage.body = egui::vec2(40.0, 40.0);
    stage.roles = Some(with_action);
    let shown = stage.settled();
    for (name, wide) in names.iter().zip(&natural) {
        let kept = shown.button(name)?;
        assert!(
            close_to(own(&kept), own(wide)),
            "{name} with an action beside: {kept:?}, not narrowed from {wide:?}"
        );
    }
    Ok(())
}

/// K1070 with every button as wide as the theme's least width (kde-breeze's OK and Cancel, 84
/// each with their margin): a share below that keeps each button at the share, under its least
/// width, and stays laid so: pass after pass the same places, and no repaint asked for.
#[test]
fn a_kirigami_footer_share_below_the_least_width_holds_still() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let padding = r.dialog.footer_padding.ok_or("no footer padding")?;
    let gap = r.dialog.button_gap;
    let names = ["OK", "Cancel"];
    let roles: Vec<DialogButton> = [DialogButtonRole::Accept, DialogButtonRole::Reject]
        .into_iter()
        .zip(names)
        .map(|(role, text)| DialogButton::new(role, text))
        .collect();
    let stage_at = |window: f32| {
        let mut stage = Stage::of(&theme);
        stage.window = egui::vec2(window, 600.0);
        stage.body = egui::vec2(40.0, 40.0);
        stage.roles = Some(roles.clone());
        stage
    };
    let own = |frame: &egui::Rect| frame.width() + 2.0;
    let wide = stage_at(800.0).settled();
    let natural: Vec<egui::Rect> = names
        .iter()
        .map(|name| wide.button(name))
        .collect::<Result<_, _>>()?;
    let least = natural.iter().map(own).fold(f32::INFINITY, f32::min);
    // the narrowest window whose share is still 6 under the least width
    let mut found = None;
    for window in (150_u16..400).rev() {
        let stage = stage_at(f32::from(window));
        let panel = stage.settled().place()?;
        let share = ((panel.width() - padding.left - padding.right - gap) / 2.0).floor();
        if share <= least - 6.0 {
            found = Some((stage, share));
            break;
        }
    }
    let (stage, share) = found.ok_or("no window gives a share under the least width")?;
    let mut seen = Vec::new();
    for ms in [0.0, 10.0, 20.0, 30.0] {
        let shown = stage.pass(ms, vec![]);
        let boxes: Vec<egui::Rect> = names
            .iter()
            .map(|name| shown.button(name))
            .collect::<Result<_, _>>()?;
        let repaint = shown
            .out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay);
        seen.push((boxes, repaint));
    }
    for (boxes, repaint) in &seen {
        for frame in boxes {
            assert!(
                close_to(own(frame), share),
                "each at the share {share}, under {least}: {seen:?}"
            );
        }
        assert_eq!(
            *repaint,
            Some(std::time::Duration::MAX),
            "no repaint asked for: {seen:?}"
        );
    }
    assert!(
        seen.windows(2).all(|pair| pair[0].0 == pair[1].0),
        "the same places pass after pass: {seen:?}"
    );
    Ok(())
}

/// K1070 after a label changed while the share holds: the width a button has without the share
/// follows its label, so a row that fits once Restore Defaults reads Reset lays each button at its
/// own width again, as a row laid with Reset from the start (kde-breeze, a window of 312).
#[test]
fn a_kirigami_footer_share_ends_when_a_shorter_label_makes_the_row_fit() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let row = |last: &'static str| -> Vec<DialogButton> {
        [
            (DialogButtonRole::Accept, "OK"),
            (DialogButtonRole::Reject, "Cancel"),
            (DialogButtonRole::Reset, last),
        ]
        .into_iter()
        .map(|(role, text)| DialogButton::new(role, text))
        .collect()
    };
    let own = |frame: &egui::Rect| frame.width() + 2.0;
    let mut stage = Stage::of(&theme);
    stage.window = egui::vec2(312.0, 600.0);
    stage.body = egui::vec2(40.0, 40.0);
    stage.roles = Some(row("Restore Defaults"));
    let cut = stage.settled().button("Restore Defaults")?;
    let mut fresh = Stage::of(&theme);
    fresh.window = stage.window;
    fresh.body = stage.body;
    fresh.roles = Some(row("Reset"));
    let alone = fresh.settled().button("Reset")?;
    assert!(
        own(&alone) < own(&cut),
        "the premise: Reset laid alone narrower than the cut Restore Defaults: {alone:?} {cut:?}"
    );
    stage.roles = Some(row("Reset"));
    let mut after = egui::Rect::NOTHING;
    for ms in [0.0, 10.0, 20.0, 30.0, 40.0] {
        after = stage.pass(ms, vec![]).button("Reset")?;
    }
    assert!(
        close_to(own(&after), own(&alone)),
        "Reset at its own width: {after:?}, not {alone:?} (the cut was {cut:?})"
    );
    Ok(())
}

/// The dialog is told to assistive technology as one, under its title.
#[test]
fn the_dialog_is_named_by_its_title() -> TestResult {
    let stage = Stage::of(&NtTheme::preset(Preset::KdeBreeze));
    let shown = stage.settled();
    let update = shown.out.platform_output.accesskit_update.as_ref();
    let nodes = &update.ok_or("no tree")?.nodes;
    let dialogs: Vec<Option<&str>> = nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::Dialog)
        .map(|(_, node)| node.label())
        .collect();
    assert_eq!(dialogs, [Some("Title")]);
    Ok(())
}

/// With no atlas the dialog is egui's modal: its frame, its scrim, at once, its three areas one
/// under another; closed, gone at once.
#[test]
fn with_no_atlas_the_dialog_is_eguis_modal() -> TestResult {
    let stage = Stage::on(bare());
    let shown = stage.settled();
    let (alpha, down) = shown.drawn().ok_or("no panel")?;
    assert_eq!((alpha, down), (1.0, 0.0));
    let (scrim, _) = shown.scrim().ok_or("no scrim")?;
    assert_eq!(scrim, egui::Color32::from_black_alpha(100));
    stage.open.set(false);
    assert!(stage.pass(0.0, vec![]).panel.is_none());
    Ok(())
}
