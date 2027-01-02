//! The indicators of the check box and the radio button painted pass by pass, and their check's
//! and hover line's way (the 0.8.3 shared specification's §2.5; kde-more.md K178, K179, K186,
//! K196, K208, K211), on a clock set by hand and read pixel by pixel ([`Picture`]).

use std::cell::Cell;

use super::marks::squares;
use super::motion::{Scene, enter, leave, press};
use super::pixels::{Picture, apart};
use super::*;

use crate::check_box::CheckBox;
use crate::indicator::Outline;
use native_theme_egui::Blend as _;
use native_theme_egui::native_theme::{PartStyle, Timing, Transition, WidgetState as S};

/// An indicator as its passes drew it: the last fill that shows but the mark's or the dot's, the
/// first line that shows, and how far it reaches across its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Drawn {
    pub(super) fill: Option<egui::Color32>,
    pub(super) line: Option<egui::Stroke>,
    pub(super) across: f32,
}

/// The box or the circle `out` drew round `centre`.
pub(super) fn drawn(out: &egui::FullOutput, centre: egui::Pos2) -> Drawn {
    let shapes: Vec<(f32, egui::Color32, egui::Stroke)> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Circle(c) if c.center.distance(centre) < 0.5 => {
                Some((2.0 * (c.radius + c.stroke.width), c.fill, c.stroke))
            }
            other => as_rect(&other)
                .filter(|r| r.rect.center().distance(centre) < 0.5)
                .map(|r| (r.rect.width(), r.fill, r.stroke)),
        })
        .filter(|(_, fill, line)| fill.a() > 0 || (line.width > 0.0 && line.color.a() > 0))
        .collect();
    let across = shapes
        .iter()
        .map(|(across, ..)| *across)
        .fold(0.0, f32::max);
    let shown = |line: &egui::Stroke| line.width > 0.0 && line.color.a() > 0;
    Drawn {
        fill: shapes
            .iter()
            .filter(|(own, fill, _)| fill.a() > 0 && *own > 0.5 * across)
            .map(|(_, fill, _)| *fill)
            .next_back(),
        line: shapes.iter().map(|(.., line)| *line).find(shown),
        across,
    }
}

/// The dot `out` drew, the last circle that shows and has no line.
pub(super) fn dot(out: &egui::FullOutput) -> Option<egui::epaint::CircleShape> {
    circles(out)
        .into_iter()
        .rfind(|c| c.fill.a() > 0 && c.stroke.is_empty())
}

/// What an indicator shows: unchecked, checked or half checked.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Check {
    Off,
    On,
    Mixed,
}

fn check_box(shown: &Cell<Check>) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| {
        let mut on = shown.get() == Check::On;
        let mixed = shown.get() == Check::Mixed;
        ui.add(CheckBox::new(&mut on, "Check").indeterminate(mixed))
    }
}

fn radio(shown: &Cell<Check>) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| ui.add(RadioButton::new(shown.get() == Check::On, "Radio"))
}

/// kde-breeze with the labels of its check boxes and radio buttons `size` high in a line of
/// `line`.
fn lettered(size: f32, line: f32) -> NtTheme {
    let rule = |widget: &str| {
        format!(
            "[[widgets.{widget}.rules]]\nstates = []\n\
             label = {{ size_px = {size:?}, line_height = {line:?} }}\n"
        )
    };
    let patch = rule("checkbox") + &rule("radio");
    patched_theme(Preset::KdeBreeze, &patch)
}

/// K183, as measured in Noto Sans at 9, 10 and 13.5 pt: a check box and a radio button are as
/// high as their label's line and 4 more, the indicator 2 in, centred with the odd point below
/// it, the label 24 in; without a label they are 20 x 20. The room is theirs to press.
#[test]
fn a_check_box_and_a_radio_button_stand_in_their_container() -> TestResult {
    for (pt, line, height, top) in [
        (9.0, 17.0, 21.0, 2.0),
        (10.0, 18.0, 22.0, 3.0),
        (13.5, 25.0, 29.0, 6.0),
    ] {
        let theme = lettered(pt * 96.0 / 72.0, line);
        for radio in [false, true] {
            for label in ["Label", ""] {
                let at = format!("{pt} pt, radio {radio}, {label:?}");
                let on = Cell::new(false);
                let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                    let mut checked = on.get();
                    let response = if radio {
                        let response = ui.add(RadioButton::new(checked, label));
                        checked |= response.clicked();
                        response
                    } else {
                        ui.add(CheckBox::new(&mut checked, label))
                    };
                    on.set(checked);
                    response
                });
                let (_, shown) = scene.at(0.0, vec![]);
                let rect = shown.rect;
                let parts = Parts::of(&shown).ok_or("no parts")?;
                let box_at = parts.get("indicator").ok_or("no indicator")?;
                let box_at = box_at.translate(-rect.min.to_vec2());
                let size = egui::Vec2::splat(16.0);
                if label.is_empty() {
                    assert_eq!(rect.size(), egui::Vec2::splat(20.0), "{at}");
                    let want = egui::Rect::from_min_size(egui::pos2(2.0, 2.0), size);
                    assert_eq!(box_at, want, "{at}");
                } else {
                    assert_eq!(rect.height(), height, "{at}");
                    let want = egui::Rect::from_min_size(egui::pos2(2.0, top), size);
                    assert_eq!(box_at, want, "{at}");
                    let label = parts.get("label").ok_or("no label")?;
                    assert_eq!(label.left() - rect.left(), 24.0, "{at}");
                    assert_eq!(label.right(), rect.right(), "{at}");
                }
                let corner = rect.min + egui::vec2(0.5, 0.5);
                let _ = scene.at(10.0, enter(corner));
                let _ = scene.at(20.0, press(corner, true));
                let _ = scene.at(30.0, press(corner, false));
                assert!(on.get(), "{at}");
            }
        }
    }
    Ok(())
}

/// Right to left, where the theme resolves the padding to the other side, the indicator stands
/// at the right of its label, 2 in from the right edge as from the left one left to right, the
/// label 24 from that edge, and the control 22 high (K183, K246).
#[test]
fn the_container_s_sides_go_with_the_indicator() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    for radio in [false, true] {
        let (_, shown) = response(&ctx, idle(), |ui| {
            if radio {
                ui.add(RadioButton::new(false, "Label"))
            } else {
                ui.add(CheckBox::new(&mut false, "Label"))
            }
        });
        let parts = Parts::of(&shown).ok_or("no parts")?;
        let place = parts.get("indicator").ok_or("no indicator")?;
        assert_eq!(shown.rect.right() - place.right(), 2.0, "radio {radio}");
        let label = parts.get("label").ok_or("no label")?;
        assert_eq!(shown.rect.right() - label.right(), 24.0, "radio {radio}");
        assert_eq!(shown.rect.height(), 22.0, "radio {radio}");
    }
    Ok(())
}

/// Where a theme states no room round them, a check box and a radio button are laid out as
/// egui's own in the same scope.
#[test]
fn without_a_container_the_layout_is_egui_s() {
    let theme = NtTheme::preset(Preset::Ios13);
    let r = light(&theme);
    for container in [r.checkbox.container(S::NONE), r.radio.container(S::NONE)] {
        assert_eq!(container.min_size, [None; 2]);
        assert!(
            native_theme_egui::padding_of(&container)
                .iter()
                .all(Option::is_none)
        );
    }
    for radio in [false, true] {
        let drawn = |own: bool| {
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                let mut on = false;
                let role = if radio { Role::Radio } else { Role::Checkbox };
                match (own, radio) {
                    (true, true) => ui.add(RadioButton::new(false, "Label")),
                    (true, false) => ui.add(CheckBox::new(&mut on, "Label")),
                    (false, _) => {
                        ui.native_scope(role, RoleVariant::Normal, |ui| {
                            if radio {
                                ui.radio(false, "Label")
                            } else {
                                ui.checkbox(&mut on, "Label")
                            }
                        })
                        .inner
                    }
                }
            });
            scene.at(0.0, vec![]).1.rect
        };
        assert_eq!(drawn(true), drawn(false), "radio {radio}");
    }
}

/// A pass: its shapes, its picture, the indicator's place and the window's colour.
struct Shot {
    shapes: Vec<egui::Shape>,
    picture: Picture,
    place: egui::Rect,
    ground: egui::Color32,
}

impl Shot {
    /// The pixel `x`, `y` points from the indicator's corner.
    fn pixel(&self, x: f32, y: f32) -> egui::Color32 {
        self.picture
            .at(self.ground, self.place.min + egui::vec2(x, y))
    }

    /// The fill, beside the mark and the dot.
    fn fill(&self) -> egui::Color32 {
        self.pixel(4.5, 3.5)
    }

    /// The line, on a pixel a box's covers whole and a circle's all but a little.
    fn line(&self) -> egui::Color32 {
        self.pixel(0.5, 8.5)
    }

    /// The mesh of the check mark: the right end it reaches from the indicator's left, and its
    /// strongest alpha.
    fn mark(&self) -> Option<(f32, u8)> {
        self.shapes.iter().find_map(|s| match s {
            egui::Shape::Mesh(m) => {
                let alpha = m.vertices.iter().map(|v| v.color.a()).max()?;
                Some((m.calc_bounds().right() - self.place.left(), alpha))
            }
            _ => None,
        })
    }
}

fn shot<A>(scene: &mut Scene<A>, r: &Resolved, ms: f64, events: Vec<egui::Event>) -> Shot
where
    A: FnMut(&mut egui::Ui) -> egui::Response,
{
    let (out, response) = scene.at(ms, events);
    let place = Parts::of(&response)
        .and_then(|parts| parts.get("indicator"))
        .expect("the indicator's place");
    Shot {
        shapes: flat(&out.shapes),
        picture: Picture::of(&scene.ctx, out.shapes),
        place,
        ground: crate::reads::window_background(r).expect("the window's colour"),
    }
}

fn fill(part: &PartStyle) -> egui::Color32 {
    let fill = crate::reads::fill_of(part, "indicator").expect("one colour");
    fill.expect("kde-breeze states it")
}

fn line(part: &PartStyle) -> egui::Color32 {
    crate::reads::stroke_color_of(part).expect("kde-breeze states it")
}

/// kde-breeze's check box at `place`, its corners' radius of 4.5005 as stated: the path's 4 and
/// its inset, half the 1.001 pen (kde.md D27, the frame pen's probe FP, K215).
fn box_outline(r: &Resolved, place: egui::Rect) -> Outline {
    let part = r.checkbox.indicator(S::NONE);
    let outline = Outline::stated_box(place, &part, egui::CornerRadius::ZERO);
    assert!(
        matches!(outline, Outline::Rounded(_, 4.5005)),
        "kde.md D27: {outline:?}"
    );
    outline
}

/// Over every preset, light and dark, enabled and disabled, a half checked box whose theme states
/// nothing for one (material-3, macOS) is filled as the checked box, not as the unchecked one, and
/// its dash is seen on it.
#[test]
fn a_mixed_box_the_theme_is_silent_on_is_the_checked_one() -> TestResult {
    let (mut silent, mut wrong) = (Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            for off in [false, true] {
                let ctx = installed_still(&theme);
                ctx.set_theme(scheme);
                let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
                let r = atlas.resolved(&ctx).ok_or("no theme")?;
                if native_theme_egui::mixed_checkbox_state(r) == S::INDETERMINATE {
                    continue;
                }
                silent.push(preset);
                let ground = crate::reads::window_background(r).ok_or("no background")?;
                // the box's fill beside the mark and the colour in its middle
                let read = |check: Check| -> Result<[egui::Color32; 2], String> {
                    let shown = Cell::new(check);
                    let mut add = check_box(&shown);
                    let mut show = |ui: &mut egui::Ui| {
                        if off {
                            ui.disable();
                        }
                        add(ui)
                    };
                    let _ = response(&ctx, idle(), &mut show);
                    let _ = response(&ctx, idle(), &mut show);
                    let (out, laid) = response(&ctx, idle(), &mut show);
                    let place = Parts::of(&laid)
                        .and_then(|parts| parts.get("indicator"))
                        .ok_or("no indicator")?;
                    let picture = Picture::of(&ctx, out.shapes);
                    let beside = place.center_top() + egui::vec2(0.0, 3.5);
                    Ok([beside, place.center()].map(|p| picture.at(ground, p)))
                };
                let case = format!("{preset:?} {scheme:?}, disabled {off}");
                let (mixed, on) = (read(Check::Mixed)?, read(Check::On)?);
                let (unchecked, [fill, dash]) = (read(Check::Off)?, mixed);
                // macos-monterey fills a disabled box alike, checked or not
                let alike = apart(on[0], unchecked[0]) <= 1;
                if apart(fill, on[0]) > 1 || !alike && apart(fill, unchecked[0]) <= 1 {
                    wrong.push(format!(
                        "{case}: {fill:?}, checked {on:?}, not {unchecked:?}"
                    ));
                }
                if apart(dash, fill) <= 8 {
                    wrong.push(format!("{case}: the dash {dash:?} on {fill:?}"));
                }
            }
        }
    }
    assert!(silent.contains(&Preset::Material3), "the case: {silent:?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Corners of 4.5 are drawn so in a theme that states no motion of its check box too (material-3).
#[test]
fn a_fractional_corner_needs_no_motion() {
    let patch = "[[widgets.checkbox.rules]]\nstates = []\nindicator.corners = { radius = 4.5 }\n";
    let theme = patched_theme(Preset::Material3, patch);
    let r = light(&theme);
    let rest = r.checkbox.indicator(S::NONE);
    let stated = (r.checkbox.checked_fill_alpha, r.checkbox.hover_line_over);
    assert!(!crate::indicator::stated(&rest, stated));
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let drawn = shot(&mut scene, &r, 0.0, vec![]);
    let paths = drawn.shapes.iter().filter(|shape| {
        matches!(shape, egui::Shape::Path(path)
            if path.closed && drawn.place.expand(1.0).contains_rect(shape.visual_bounding_rect()))
    });
    assert!(paths.count() > 0, "{:?}", drawn.shapes);
}

/// A check box whose line the theme lays on an inset off half its width is drawn by the crate,
/// on the path at that inset, not by egui inside by its stroke kind (K215, probe FP); on half
/// the width egui's own box stands (limits, 2026-12-23: a check box's frame where nothing is
/// stated). Under material-3, which states no motion of its box: one that does (windows-11, every
/// state at once, windows.md E132) is the crate's whatever the inset.
#[test]
fn a_check_box_line_on_a_stated_inset_is_the_crate_s() {
    for (inset, own) in [(1.5, true), (1.0, false)] {
        let patch = format!(
            "[[widgets.checkbox.rules]]\nstates = []\n\
             indicator.stroke = {{ width = 2.0, color = \"#00ff00\", align = \"inside\" }}\n\
             indicator.stroke_inset = {inset}\n"
        );
        let theme = patched_theme(Preset::Material3, &patch);
        let r = light(&theme);
        let rest = r.checkbox.indicator(S::NONE);
        let stated = (r.checkbox.checked_fill_alpha, r.checkbox.hover_line_over);
        assert!(!crate::indicator::stated(&rest, stated), "the premise");
        let shown = Cell::new(Check::Off);
        let mut scene = Scene::new(&theme, check_box(&shown));
        let drawn = shot(&mut scene, &r, 0.0, vec![]);
        let paths = drawn.shapes.iter().filter(|shape| {
            matches!(shape, egui::Shape::Path(path)
                if path.closed && drawn.place.expand(1.0).contains_rect(shape.visual_bounding_rect()))
        });
        assert_eq!(paths.count() > 0, own, "inset {inset}: {:?}", drawn.shapes);
    }
}

/// K211: a checked indicator's line is laid twice, so on a pixel it covers partly, at a box's
/// corner or along a circle, the pixel is the one two strokes give and not the one of one.
#[test]
fn a_pixel_the_line_covers_partly_shows_two_strokes() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let shown = Cell::new(Check::On);
    let mut boxed = Scene::new(&theme, check_box(&shown));
    let mut round = Scene::new(&theme, radio(&shown));
    let box_shot = shot(&mut boxed, &r, 0.0, vec![]);
    let round_shot = shot(&mut round, &r, 0.0, vec![]);
    let outlines = [
        (
            &boxed.ctx,
            &box_shot,
            box_outline(&r, box_shot.place),
            r.checkbox.indicator(S::CHECKED),
        ),
        (
            &round.ctx,
            &round_shot,
            Outline::Circle(round_shot.place.center(), 0.5 * round_shot.place.width()),
            r.radio.indicator(S::CHECKED),
        ),
    ];
    for (ctx, drawn, outline, part) in outlines {
        let width = crate::reads::stroke_width_of(&part).expect("a line");
        let white = egui::Color32::WHITE;
        let black = egui::Color32::BLACK;
        let alone = |shape: egui::Shape| {
            let shape = egui::epaint::ClippedShape::new(egui::Rect::EVERYTHING, shape);
            Picture::of(ctx, vec![shape])
        };
        let inset = crate::indicator::under_line(&part) * width;
        let fills = alone(outline.filled(inset, white));
        let lines = alone(outline.lined(egui::Stroke::new(width, white)));
        let share = |picture: &Picture, at| f32::from(picture.at(black, at).r()) / 255.0;
        let mut told = 0;
        for at in drawn.picture.centres(drawn.place) {
            let covered = share(&lines, at);
            if !(0.1..0.9).contains(&covered) {
                continue;
            }
            let under = drawn.ground.part_way(&fill(&part), share(&fills, at));
            let once = under.part_way(&line(&part), covered);
            let twice = once.part_way(&line(&part), covered);
            if apart(once, twice) < 10 {
                continue;
            }
            let pixel = drawn.picture.at(drawn.ground, at);
            assert!(
                apart(pixel, twice) <= 3,
                "{at:?}: {pixel:?}, once {once:?}, twice {twice:?}"
            );
            told += 1;
        }
        assert!(told > 4, "{outline:?}: {told} pixels tell");
    }
}

/// The fill ends where the line's `align` says: under the whole line, at its middle, or at its
/// inner edge; what shows through a see-through line is the fill or the ground.
#[test]
fn the_fill_ends_where_the_lines_align_says() {
    let (fill, line) = (
        egui::Color32::from_rgb(0xff, 0x00, 0xff),
        egui::Color32::from_rgba_unmultiplied(0x00, 0xff, 0x00, 0x80),
    );
    for (align, under) in [
        ("inside", [true, true]),
        ("center", [false, true]),
        ("outside", [false, false]),
    ] {
        let patch = format!(
            "[[widgets.checkbox.rules]]\nstates = []\nindicator.fill = \"#ff00ff\"\n\
             indicator.stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}\n"
        );
        let theme = patched_theme(Preset::KdeBreeze, &patch);
        let r = light(&theme);
        let shown = Cell::new(Check::Off);
        let mut scene = Scene::new(&theme, check_box(&shown));
        let drawn = shot(&mut scene, &r, 0.0, vec![]);
        for (x, filled) in [0.5, 1.5].into_iter().zip(under) {
            let want = if filled { fill } else { drawn.ground }.blend(line);
            let got = drawn.pixel(x, 8.5);
            assert!(apart(got, want) <= 1, "{align} {x}: {got:?} {want:?}");
        }
        assert_eq!(drawn.fill(), fill, "{align}");
    }
}

/// At a fractional scale, 1.25, the fill is scale 1's in every frame of the check, and the
/// line's outermost pixel, which the line covers whole and the fill reaches under by what half
/// the line leaves of it, is the one the passes give there.
#[test]
fn at_a_fractional_scale_the_check_fades_by_the_same_passes() -> TestResult {
    const SCALE: f32 = 1.25;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (off, on) = (
        r.checkbox.indicator(S::NONE),
        r.checkbox.indicator(S::CHECKED),
    );
    let alpha = r.checkbox.checked_fill_alpha.ok_or("no alpha")?;
    let width = crate::reads::stroke_width_of(&off).ok_or("no line")?;
    let filled = 1.0 - crate::indicator::under_line(&off) * width * SCALE;
    assert!((0.1..0.9).contains(&filled), "{filled}");
    let shown = Cell::new(Check::Off);
    for is_box in [true, false] {
        let mut fills = Vec::new();
        for scale in [1.0, SCALE] {
            let (mut box_of, mut circle_of) = (check_box(&shown), radio(&shown));
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| match is_box {
                true => box_of(ui),
                false => circle_of(ui),
            });
            scene.ctx.set_pixels_per_point(scale);
            shown.set(Check::Off);
            let _ = scene.at(-100.0, vec![]);
            for (ms, check, come) in [
                (0.0, Check::Off, 0.0),
                (10.0, Check::On, 0.0),
                (60.0, Check::On, 0.5),
                (100.0, Check::On, 0.9),
            ] {
                shown.set(check);
                let drawn = shot(&mut scene, &r, ms, vec![]);
                fills.push(drawn.fill());
                if !is_box || scale == 1.0 {
                    continue;
                }
                let outer = drawn.picture.centres(drawn.place.expand(1.0)).into_iter();
                let row = outer.filter(|at| (at.y - drawn.place.center().y).abs() < 1.0 / scale);
                let of_box = row
                    .filter(|at| drawn.picture.at(egui::Color32::BLACK, *at).r() > 0)
                    .min_by(|a, b| a.x.total_cmp(&b.x));
                let at = of_box.ok_or("no pixel")?;
                let got = drawn.picture.at(drawn.ground, at);
                let rest = line(&off);
                let want = rest
                    .part_way(&line(&on), filled * alpha * come)
                    .part_way(&rest, come);
                assert!(apart(got, want) <= 2, "{ms}: {got:?} {want:?}");
            }
        }
        let (whole, fractional) = fills.split_at(4);
        let alike = whole.iter().zip(fractional);
        assert!(
            alike.clone().all(|(a, b)| apart(*a, *b) <= 1),
            "box {is_box}: {whole:?} {fractional:?}"
        );
        assert!(apart(whole[0], whole[3]) > 10, "{whole:?}");
    }
    Ok(())
}

/// K178: while the box is being checked its fill goes from the unchecked to the checked, its
/// line stays the unchecked one's on its outer half, and the mark is drawn along by `c` pens of
/// its length at opacity `c`: whole from `c` = 0.5.
#[test]
fn checking_draws_the_mark_along_and_fades_it_in() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (off, on) = (
        r.checkbox.indicator(S::NONE),
        r.checkbox.indicator(S::CHECKED),
    );
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let rest = shot(&mut scene, &r, 0.0, vec![]);
    assert_eq!(rest.fill(), fill(&off));
    assert_eq!(rest.line(), line(&off));
    shown.set(Check::On);
    let first = shot(&mut scene, &r, 10.0, vec![]);
    assert_eq!(first.fill(), fill(&off), "the first frame");
    assert_eq!(first.mark().map_or(0, |(_, alpha)| alpha), 0);
    let reach: Vec<f32> = [20.0, 40.0, 60.0, 90.0, 110.0]
        .into_iter()
        .map(|ms| {
            let c = ((ms - 10.0) / 100.0) as f32;
            let drawn = shot(&mut scene, &r, ms, vec![]);
            let want = fill(&off).part_way(&fill(&on), c);
            assert!(
                apart(drawn.fill(), want) <= 2,
                "{ms}: {:?} {want:?}",
                drawn.fill()
            );
            let (right, alpha) = drawn.mark().expect("the mark on its way");
            assert!((f32::from(alpha) - 255.0 * c).abs() <= 1.0, "{ms}: {alpha}");
            right
        })
        .collect();
    // K36 ends at 12.5, 5.5 of 16: whole from c = 0.4995 on, and before that shorter
    assert!(reach[0] < reach[1] && reach[1] < reach[2], "{reach:?}");
    assert!((reach[2] - reach[4]).abs() < 0.01, "{reach:?}");
    assert!((reach[3] - reach[4]).abs() < 0.01, "{reach:?}");
    let end = shot(&mut scene, &r, 110.0, vec![]);
    assert_eq!((end.fill(), end.line()), (fill(&on), line(&on)));
}

/// Where the theme states a time of the mark's own it is drawn along in that, at its whole
/// opacity, and goes on once the box's fill has come; the half-checked mark is there at once.
/// Without the code it is whole half-way through the box's fade, and faint till its end.
#[test]
fn the_mark_is_drawn_along_in_its_own_time() {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.checkbox.check_reveal_transition = Some(Transition {
            duration_ms: 400,
            delay_ms: 0,
            timing: Timing::Linear,
        });
    });
    let r = light(&theme);
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let _ = shot(&mut scene, &r, 0.0, vec![]);
    shown.set(Check::On);
    let _ = shot(&mut scene, &r, 10.0, vec![]);
    let reach: Vec<f32> = [110.0, 210.0, 310.0, 410.0]
        .into_iter()
        .map(|ms| {
            let drawn = shot(&mut scene, &r, ms, vec![]);
            assert_eq!(drawn.fill(), fill(&r.checkbox.indicator(S::CHECKED)));
            let (right, alpha) = drawn.mark().expect("the mark on its way");
            assert_eq!(alpha, 255, "{ms}");
            right
        })
        .collect();
    assert!(reach.windows(2).all(|two| two[0] < two[1]), "{reach:?}");

    shown.set(Check::Off);
    let _ = shot(&mut scene, &r, 1000.0, vec![]);
    let _ = shot(&mut scene, &r, 2000.0, vec![]);
    shown.set(Check::Mixed);
    let mixed = shot(&mut scene, &r, 2010.0, vec![]);
    assert_eq!(squares(&mixed.shapes, mixed.place), 3, "at once");
}

/// The drawing along is the theme's `checkbox.check_reveal`, not its mark's and fade's shape:
/// kde-breeze with the datum taken away has the whole mark in its own colour from the first
/// frame on, while the box's fill is on its way (gnome-rows.md GN-92.9).
#[test]
fn without_the_reveal_stated_the_mark_is_whole_at_once() {
    let theme =
        NtTheme::preset(Preset::KdeBreeze).with_transform(|r| r.checkbox.check_reveal = None);
    let r = light(&theme);
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let _ = shot(&mut scene, &r, 0.0, vec![]);
    shown.set(Check::On);
    let first = shot(&mut scene, &r, 10.0, vec![]);
    let off = fill(&r.checkbox.indicator(S::NONE));
    assert_eq!(first.fill(), off, "the first frame");
    let reach: Vec<(f32, u8)> = std::iter::once(first)
        .chain([20.0, 40.0, 90.0, 200.0].map(|ms| shot(&mut scene, &r, ms, vec![])))
        .map(|drawn| drawn.mark().expect("the mark, whole"))
        .collect();
    assert!(
        reach
            .iter()
            .all(|(right, alpha)| (right - reach[4].0).abs() < 0.01 && *alpha == 255),
        "{reach:?}"
    );
}

/// Half checked while the check still comes in, the box goes on with the running fade; at rest
/// the one follows the other at once.
#[test]
fn half_checked_in_mid_fade_the_fade_goes_on() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let part = |state| fill(&r.checkbox.indicator(state));
    let (off, mixed) = (part(S::NONE), part(S::INDETERMINATE));
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let _ = shot(&mut scene, &r, 0.0, vec![]);
    shown.set(Check::On);
    let _ = shot(&mut scene, &r, 10.0, vec![]);
    let _ = shot(&mut scene, &r, 40.0, vec![]);
    shown.set(Check::Mixed);
    for ms in [41.0, 60.0, 90.0] {
        let drawn = shot(&mut scene, &r, ms, vec![]);
        let want = off.part_way(&mixed, ((ms - 10.0) / 100.0) as f32);
        assert!(
            apart(drawn.fill(), want) <= 2,
            "{ms}: {:?} {want:?}",
            drawn.fill()
        );
        assert!(drawn.mark().is_none(), "{ms}: the check is gone");
    }
    let end = shot(&mut scene, &r, 112.0, vec![]);
    assert_eq!(end.fill(), mixed);
    assert_eq!(squares(&end.shapes, end.place), 3);
}

/// K178: unchecked, the box has no mark from the first frame on while its fill fades out.
#[test]
fn unchecking_fades_the_fill_out_with_no_mark() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for from in [Check::On, Check::Mixed] {
        let shown = Cell::new(from);
        let (flag, off) = match from {
            Check::Mixed => (S::INDETERMINATE, S::NONE),
            _ => (S::CHECKED, S::NONE),
        };
        let [on, off] = [flag, off].map(|state| fill(&r.checkbox.indicator(state)));
        let mut scene = Scene::new(&theme, check_box(&shown));
        assert_eq!(shot(&mut scene, &r, 0.0, vec![]).fill(), on);
        shown.set(Check::Off);
        for (ms, c) in [(10.0, 1.0), (60.0, 0.5), (90.0, 0.2), (110.0, 0.0)] {
            let drawn = shot(&mut scene, &r, ms, vec![]);
            let want = off.part_way(&on, c);
            assert!(apart(drawn.fill(), want) <= 2, "{from:?} {ms}");
            assert!(drawn.mark().is_none(), "{from:?} {ms}");
            assert_eq!(squares(&drawn.shapes, drawn.place), 0, "{from:?} {ms}");
        }
    }
}

/// K178: half checked, the squares stand only at the fade's end.
#[test]
fn unchecked_to_partial_shows_the_squares_at_the_end() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    shown.set(Check::Mixed);
    for (ms, count) in [(10.0, 0), (60.0, 0), (99.0, 0), (110.0, 3)] {
        let drawn = shot(&mut scene, &r, ms, vec![]);
        assert_eq!(squares(&drawn.shapes, drawn.place), count, "{ms}");
    }
}

/// K179: the radio's dot grows and shrinks as it fades, `c` of its radius at opacity `c`, both
/// ways.
#[test]
fn the_radio_dot_shrinks_and_fades_together() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let [Some(across), _] = r.radio.dot(S::CHECKED).min_size else {
        panic!("kde-breeze states the dot's size");
    };
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, radio(&shown));
    let mut dot = |ms: f64| {
        let drawn = shot(&mut scene, &r, ms, vec![]);
        let dot = drawn
            .shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Circle(c) if c.fill.a() > 0 && c.radius <= 0.5 * across => Some(c),
                _ => None,
            })
            .next_back()
            .map_or((0.0, 0), |c| (c.radius, c.fill.a()));
        (dot, drawn)
    };
    let expect = |(radius, alpha): (f32, u8), c: f32| {
        assert!((radius - 0.5 * across * c).abs() < 1e-3, "{radius} at {c}");
        assert!(
            (f32::from(alpha) - 255.0 * c).abs() <= 1.0,
            "{alpha} at {c}"
        );
    };
    expect(dot(0.0).0, 0.0);
    shown.set(Check::On);
    for (ms, c) in [(10.0, 0.0), (40.0, 0.3), (80.0, 0.7), (110.0, 1.0)] {
        expect(dot(ms).0, c);
    }
    shown.set(Check::Off);
    for (ms, c) in [(200.0, 1.0), (230.0, 0.7), (270.0, 0.3), (300.0, 0.0)] {
        let (now, drawn) = dot(ms);
        expect(now, c);
        let [off, on] = [S::NONE, S::CHECKED].map(|state| fill(&r.radio.indicator(state)));
        assert!(apart(drawn.fill(), off.part_way(&on, c)) <= 2, "{ms}");
    }
}

/// Where the theme states no `radio.dot_reveal`, the dot is there at once, whole, as egui draws
/// it, while the circle fades: adwaita, patched to a 100 ms indicator transition so this crate
/// paints the circle, states none.
#[test]
fn under_none_the_radio_dot_is_there_at_once() {
    let way = "{ duration_ms = 100, delay_ms = 0, timing = \"linear\" }";
    let theme = patched_theme(
        Preset::Adwaita,
        &format!("[[widgets.radio.rules]]\nstates = []\nindicator.transition = {way}\n"),
    );
    let r = light(&theme);
    assert_eq!(r.radio.dot_reveal, None, "adwaita states no dot reveal");
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, radio(&shown));
    let _ = shot(&mut scene, &r, 0.0, vec![]);
    shown.set(Check::On);
    let mut radii = Vec::new();
    for ms in [10.0, 40.0, 80.0, 150.0] {
        let drawn = shot(&mut scene, &r, ms, vec![]);
        let dot = drawn
            .shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Circle(c) if c.fill.a() > 0 => Some(c.radius),
                _ => None,
            })
            .fold(f32::INFINITY, f32::min);
        radii.push(dot);
    }
    let settled = radii.last().copied().unwrap_or(f32::NAN);
    assert!(settled.is_finite(), "a dot at rest: {radii:?}");
    assert!(
        radii.iter().all(|r| (r - settled).abs() < 1e-3),
        "the dot grows: {radii:?}"
    );
}

/// kde-more.md K319 (1), M41: a disabled box fades as an enabled one: checked, its fill is the
/// unchecked one's in the first frame, half-way 50 ms on and the checked one's at 100 ms, from
/// `DISABLED` to `DISABLED | CHECKED`; unchecked, it fades back the same way, the check box's
/// mark gone in the first frame (K318). The radio button the same.
#[test]
fn a_disabled_box_fades_as_an_enabled_one() {
    fn fades<A: FnMut(&mut egui::Ui) -> egui::Response>(
        theme: &NtTheme,
        shown: &Cell<Check>,
        add: A,
        [off, on]: [egui::Color32; 2],
        what: &str,
    ) {
        let r = light(theme);
        let mut scene = Scene::new(theme, add);
        assert_eq!(shot(&mut scene, &r, 0.0, vec![]).fill(), off, "{what}");
        shown.set(Check::On);
        for (ms, c) in [(10.0, 0.0), (60.0, 0.5), (110.0, 1.0)] {
            let drawn = shot(&mut scene, &r, ms, vec![]);
            let want = off.part_way(&on, c);
            assert!(apart(drawn.fill(), want) <= 2, "{what}, checking, {ms}");
        }
        shown.set(Check::Off);
        for (ms, c) in [(200.0, 1.0), (250.0, 0.5), (300.0, 0.0)] {
            let drawn = shot(&mut scene, &r, ms, vec![]);
            let want = off.part_way(&on, c);
            assert!(apart(drawn.fill(), want) <= 2, "{what}, unchecking, {ms}");
            if what == "check box" {
                assert!(drawn.mark().is_none(), "{what}, unchecking, {ms}");
            }
        }
    }
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let states = [S::DISABLED, S::DISABLED | S::CHECKED];
    let boxes = states.map(|state| fill(&r.checkbox.indicator(state)));
    let radios = states.map(|state| fill(&r.radio.indicator(state)));
    assert_ne!(boxes[0], boxes[1]);
    assert_ne!(radios[0], radios[1]);
    let shown = Cell::new(Check::Off);
    let mut add = check_box(&shown);
    let disabled = |ui: &mut egui::Ui| {
        ui.disable();
        add(ui)
    };
    fades(&theme, &shown, disabled, boxes, "check box");
    let shown = Cell::new(Check::Off);
    let mut add = radio(&shown);
    let disabled = |ui: &mut egui::Ui| {
        ui.disable();
        add(ui)
    };
    fades(&theme, &shown, disabled, radios, "radio button");
}

/// K186: the hover line fades in over 100 ms and is gone in the first frame after the pointer;
/// K196: back within them it goes on from where the hidden fade stands. A press darkens the box
/// in the first frame. The radio button the same.
#[test]
fn the_hover_line_resumes_from_its_hidden_progress() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let shown = Cell::new(Check::Off);
    type Add<'a> = Box<dyn FnMut(&mut egui::Ui) -> egui::Response + 'a>;
    let scenes = [
        (
            Box::new(check_box(&shown)) as Add<'_>,
            r.checkbox.indicator(S::NONE),
            r.checkbox.indicator(S::HOVER),
            r.checkbox.indicator(S::HOVER | S::PRESSED),
        ),
        (
            Box::new(radio(&shown)),
            r.radio.indicator(S::NONE),
            r.radio.indicator(S::HOVER),
            r.radio.indicator(S::HOVER | S::PRESSED),
        ),
    ];
    // the circle's line leaves a little of its pixel to the ground
    for ((add, rest, hovered, pressed), off) in scenes.into_iter().zip([1, 8]) {
        let (rest_line, hover_line) = (line(&rest), line(&hovered));
        assert_ne!(rest_line, hover_line);
        let mut scene = Scene::new(&theme, add);
        let place = shot(&mut scene, &r, -900.0, vec![]).place.center();
        let mut at = |ms, events| shot(&mut scene, &r, ms, events);
        let mut is = |ms, events, share, why| {
            let (got, want) = (
                at(ms, events).line(),
                rest_line.part_way(&hover_line, share),
            );
            assert!(apart(got, want) <= off, "{ms} {why}: {got:?} {want:?}");
        };
        is(0.0, vec![], 0.0, "at rest");
        is(0.0, enter(place), 0.0, "it fades in");
        is(50.0, vec![], 0.5, "half way");
        is(100.0, vec![], 1.0, "there");
        is(300.0, leave(), 0.0, "gone at once");
        is(330.0, enter(place), 0.7, "back");
        is(500.0, vec![], 1.0, "there again");
        let down = at(600.0, press(place, true));
        assert_eq!(down.fill(), fill(&pressed), "a press at once");
    }
}

/// R2: while the check is on its way under the pointer, its hover line stands at the check's
/// progress, not at its own.
#[test]
fn a_click_draws_the_hover_line_at_the_check_progress() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let [rest, hovered] = [S::NONE, S::HOVER].map(|state| line(&r.checkbox.indicator(state)));
    let shown = Cell::new(Check::Off);
    let mut scene = Scene::new(&theme, check_box(&shown));
    let place = shot(&mut scene, &r, -900.0, vec![]).place.center();
    let mut at = |ms, events| shot(&mut scene, &r, ms, events);
    let _ = at(0.0, enter(place));
    assert_eq!(at(300.0, vec![]).line(), hovered);
    shown.set(Check::On);
    let _ = at(300.0, vec![]);
    let early = at(330.0, vec![]).line();
    // the layer under the line at 0.3 tints at most its inner half
    assert!(
        apart(early, rest.part_way(&hovered, 0.3)) <= 12,
        "{early:?}"
    );
    assert!(apart(early, hovered) > 40, "{early:?}");
    assert_eq!(at(400.0, vec![]).line(), hovered, "at the end");
}

/// `#rrggbb` as `breeze_indicator.tsv` writes a colour.
fn hex(cell: &str) -> Result<egui::Color32, Box<dyn std::error::Error>> {
    let value = u32::from_str_radix(cell.trim_start_matches('#'), 16)?;
    let [_, r, g, b] = value.to_be_bytes();
    Ok(egui::Color32::from_rgb(r, g, b))
}

/// K211: the pixels Breeze's indicator covers partly (`breeze_indicator.tsv`), at rest, under
/// the pointer and while the check fades, on the pixels epaint covers alike: at scale 1 and 2,
/// the one whose own two shares, read with the shape and the line drawn alone, lie nearest the
/// row's. Where both are within `ALIKE` the pixel is Breeze's within 8 of 255, every row of the
/// radio button among them. The rest are corner pixels of the check box, which epaint covers by
/// the distance of their centre from the edge and Qt by area: there a share differs by up to 0.13
/// and the pixel by up to 15.
#[test]
fn partly_covered_pixels_are_breezes() -> TestResult {
    /// How far a share may lie from the row's: what is between changes a pixel of full
    /// contrast by 8 of 255.
    const ALIKE: f32 = 8.0 / 255.0;
    /// As far as a share of a corner pixel lies.
    const AT_A_CORNER: f32 = 0.13;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../native-theme/tests/vectors/breeze_indicator.tsv");
    let table = std::fs::read_to_string(path)?;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let mut rows = table.lines().filter(|line| !line.starts_with('#'));
    let _ = rows.next();
    let (mut alike, mut corners) = (0, 0);
    for row in rows {
        let cells: Vec<&str> = row.split('\t').collect();
        let [scheme, control, state, check, c, window, s, k, result] = cells.as_slice() else {
            return Err(format!("columns: {row}").into());
        };
        if state.contains("disabled") {
            // the one such row, its shares those of an enabled one's corner pixel
            continue;
        }
        let (shape, stroke, ground) = (s.parse::<f32>()?, k.parse::<f32>()?, hex(window)?);
        let (on, off) = (Check::On, Check::Off);
        let to = match (state.contains("checked"), state.contains("partial")) {
            (true, _) => on,
            (_, true) => Check::Mixed,
            _ => off,
        };
        let from = match (*check, to) {
            ("none", _) => to,
            (_, Check::Off) => on,
            _ => off,
        };
        let come = match *c {
            "none" => None,
            c => Some(c.parse::<f64>()?),
        };
        let share = come.map_or(5.0, |c| if to == off { 1.0 - c } else { c });
        let shown = Cell::new(from);
        let is_box = *control == "check";
        let part = match is_box {
            true => r.checkbox.indicator(S::NONE),
            false => r.radio.indicator(S::NONE),
        };
        let mut nearest: Option<(f32, egui::Color32)> = None;
        for scale in [1.0, 2.0] {
            shown.set(from);
            let (mut box_of, mut circle_of) = (check_box(&shown), radio(&shown));
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| match is_box {
                true => box_of(ui),
                false => circle_of(ui),
            });
            if *scheme == "dark" {
                scene.ctx.set_theme(egui::Theme::Dark);
            }
            scene.ctx.set_pixels_per_point(scale);
            let place = shot(&mut scene, &r, -900.0, vec![]).place;
            if state.contains("hover") {
                let _ = scene.at(-800.0, enter(place.center()));
            }
            let _ = scene.at(-300.0, vec![]);
            shown.set(to);
            let _ = scene.at(0.0, vec![]);
            let drawn = shot(&mut scene, &r, 100.0 * share, vec![]);
            let outline = match is_box {
                true => box_outline(&r, place),
                false => Outline::Circle(place.center(), 0.5 * place.width()),
            };
            let width = crate::reads::stroke_width_of(&part).ok_or("no line")?;
            let inset = crate::indicator::under_line(&part) * width;
            let (white, black) = (egui::Color32::WHITE, egui::Color32::BLACK);
            let [filled, lined] = [
                outline.filled(inset, white),
                outline.lined(egui::Stroke::new(width, white)),
            ]
            .map(|shape| {
                let shape = egui::epaint::ClippedShape::new(egui::Rect::EVERYTHING, shape);
                Picture::of(&scene.ctx, vec![shape])
            });
            for at in drawn.picture.centres(place.expand(1.0)) {
                let [own_s, own_k] =
                    [&filled, &lined].map(|alone| f32::from(alone.at(black, at).r()) / 255.0);
                let far = (own_s - shape).abs().max((own_k - stroke).abs());
                if nearest.is_none_or(|(before, _)| far < before) {
                    nearest = Some((far, drawn.picture.at(ground, at)));
                }
            }
        }
        let (far, got) = nearest.ok_or("no pixel")?;
        let (count, most) = if far <= ALIKE {
            (&mut alike, 8)
        } else {
            assert!(is_box && far <= AT_A_CORNER, "{row}: {far}");
            (&mut corners, 15)
        };
        *count += 1;
        let want = hex(result)?;
        assert!(apart(got, want) <= most, "{row}: {got:?} at {far}");
    }
    assert_eq!((alike, corners), (92, 37));
    Ok(())
}

/// E16: under less motion than full each state stands whole in its first pass.
#[test]
fn reduced_motion_shows_the_end_first() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let on = Cell::new(false);
    let add = |ui: &mut egui::Ui| {
        let mut value = on.get();
        ui.add(CheckBox::new(&mut value, "Check"))
    };
    let _ = response(&ctx, at(0.0), add);
    on.set(true);
    let (out, response) = response(&ctx, at(0.01), add);
    let place = Parts::of(&response)
        .and_then(|p| p.get("indicator"))
        .expect("the box");
    let drawn = Shot {
        shapes: flat(&out.shapes),
        picture: Picture::of(&ctx, out.shapes),
        place,
        ground: crate::reads::window_background(&r).expect("the window's colour"),
    };
    assert_eq!(drawn.fill(), fill(&r.checkbox.indicator(S::CHECKED)));
    assert_eq!(drawn.mark().map(|(_, alpha)| alpha), Some(255));
}

/// An outline's line on its stated inset and its corners cut per axis (`native_theme::
/// CornerRadius`, Qt's `drawRoundedRect`): a box 8 by 40 with corners of 5 and a line 1 wide
/// half its width in runs its left side from 5 down, the corner 3.5 across and 4.5 along, not
/// from egui's circle's 4; the same line on an inset of 0.75 lies on that path, its corners cut
/// alike; a square box whose corners fit keeps egui's own rectangle. That is where the theme
/// states `layout.raster_rule` `QtRaster`, as kde-breeze does (core round 63); with no theme
/// the box is egui's own, and its line on the inset of 0.75 lies on a path whose corners epaint
/// cuts to half the shorter side, 4, on both axes.
#[test]
fn an_outline_s_line_lies_on_its_inset_and_its_corners_are_cut_per_axis() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&theme).layout.raster_rule,
        Some(native_theme_egui::native_theme::RasterRule::QtRaster)
    );
    let ctx = installed(&theme);
    let painter = egui::Painter::new(ctx, egui::LayerId::background(), egui::Rect::EVERYTHING);
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(8.0, 40.0));
    let line = egui::Stroke::new(1.0, egui::Color32::RED);
    let path_of = |shapes: Vec<egui::Shape>| -> Result<Vec<egui::Pos2>, String> {
        match shapes.as_slice() {
            [egui::Shape::Path(path)] if path.closed => Ok(path.points.clone()),
            other => Err(format!("{other:?}")),
        }
    };
    let corners = egui::CornerRadius::same(5);
    for (inset, side) in [(None, 0.5), (Some(0.75), 0.75)] {
        let points =
            path_of(Outline::Box(rect, corners).shapes_at(&painter, None, line, (0.0, inset)))?;
        let left: Vec<_> = points
            .iter()
            .filter(|p| (p.x - side).abs() < 1e-4)
            .collect();
        let top = left.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        // the corner's 5 less the inset along the bar, below the path's top at the inset
        let along = 5.0 - side;
        assert!(
            (top - (side + along)).abs() < 1e-4,
            "{inset:?}: {top}, {points:?}"
        );
        let right = points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
        assert!((right - (8.0 - side)).abs() < 1e-4, "{inset:?}: {right}");
    }
    let square = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(16.0, 16.0));
    let own = Outline::Box(square, corners).shapes_at(&painter, None, line, (0.0, None));
    assert!(matches!(own.as_slice(), [egui::Shape::Rect(_)]), "{own:?}");
    // no theme: egui's own box, and on the inset epaint's cut
    let ctx = egui::Context::default();
    let painter = egui::Painter::new(ctx, egui::LayerId::background(), egui::Rect::EVERYTHING);
    let own = Outline::Box(rect, corners).shapes_at(&painter, None, line, (0.0, None));
    assert!(matches!(own.as_slice(), [egui::Shape::Rect(_)]), "{own:?}");
    let side = 0.75;
    let points =
        path_of(Outline::Box(rect, corners).shapes_at(&painter, None, line, (0.0, Some(side))))?;
    let top = points
        .iter()
        .filter(|p| (p.x - side).abs() < 1e-4)
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min);
    let along = 0.5 * rect.width() - side;
    assert!(
        (top - (side + along)).abs() < 1e-4,
        "unstated: {top}, {points:?}"
    );
    Ok(())
}

/// Below scale 1, where the theme states Qt's raster (kde-breeze), a box is laid at its logical
/// place, not on the device pixels egui rounds it to, and painted cut to its device pixels as
/// Qt's painter clips a widget (kde-more.md K390: D42's list frame and K162's focus frame on one
/// logical place at 0.9 to 0.5; K449, K450, K451, probes G8 and G9: the paths at their logical
/// places, the clips on whole device pixels); at 1, and with no theme, on egui's pixels.
#[test]
fn below_one_a_box_lies_at_its_logical_place_cut_to_its_device_pixels() -> TestResult {
    use native_theme_egui::pixels::DeviceBox;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let line = egui::Stroke::new(1.0, egui::Color32::RED);
    let fill = egui::Color32::BLUE;
    // its edges on no device pixel at 1, 0.75 or 0.5
    let rect = egui::Rect::from_min_size(egui::pos2(10.3, 13.7), egui::vec2(40.6, 20.9));
    let outline = Outline::Box(rect, egui::CornerRadius::ZERO);
    for (ppp, themed, logical) in [
        (0.75_f32, true, true),
        (0.5, true, true),
        (1.0, true, false),
        (0.75, false, false),
    ] {
        let at_place = format!("{ppp}, themed {themed}");
        let ctx = if themed { installed(&theme) } else { bare() };
        ctx.set_pixels_per_point(ppp);
        let mut laid = Vec::new();
        let mut add = |ui: &mut egui::Ui| {
            let painter = ui.painter();
            laid = outline.shapes_at(painter, Some(fill), line, (0.0, None));
            outline.paint_at(painter, Some(fill), line, (0.0, None));
        };
        let _ = pass(&ctx, at(0.0), &mut add);
        let out = pass(&ctx, at(0.0), &mut add);
        let filled = laid
            .iter()
            .find_map(|shape| match shape {
                egui::Shape::Rect(r) if r.fill == fill => Some(r.rect),
                _ => None,
            })
            .ok_or_else(|| format!("{at_place}: no fill in {laid:?}"))?;
        assert_eq!(filled == rect, logical, "{at_place}: {filled:?}");
        let clips: Vec<egui::Rect> = out
            .shapes
            .iter()
            .filter(|c| matches!(&c.shape, egui::Shape::Rect(r) if r.fill == fill))
            .map(|c| c.clip_rect)
            .collect();
        let [clip] = clips[..] else {
            return Err(format!("{at_place}: {clips:?}").into());
        };
        if logical {
            let device = DeviceBox::of_widget(rect, ppp)
                .and_then(DeviceBox::to_rect)
                .ok_or("the box's device pixels")?;
            let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
            assert!(
                near(clip.min.x, device.min.x)
                    && near(clip.min.y, device.min.y)
                    && near(clip.max.x, device.max.x)
                    && near(clip.max.y, device.max.y),
                "{at_place}: the clip {clip:?}, the box's device pixels {device:?}"
            );
        } else {
            assert!(clip.contains_rect(rect), "{at_place}: the clip {clip:?}");
        }
    }
    Ok(())
}
