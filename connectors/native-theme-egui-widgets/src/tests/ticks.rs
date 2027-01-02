//! E6: the slider's tick marks ([`Slider::ticks`]) and the range slider ([`RangeSlider`]).

use super::*;

use egui::accesskit;

use crate::slider::{Axis, Geometry, Look, RangeSlider, TickGeometry, TickSide, Ticks};

/// kde-breeze resolved light, with `slider.disabled_opacity` 1 where `opaque`: a disabled slider
/// painted in its stated colours, not faded.
fn kde(opaque: bool) -> NtTheme {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    if opaque {
        theme.with_transform(|r| r.slider.disabled_opacity = Some(1.0))
    } else {
        theme
    }
}

/// The tick marks a pass drew: the rects `t.width` wide and `t.length` or `t.above_only` tall.
fn marks(out: &egui::FullOutput, t: TickGeometry) -> Vec<egui::epaint::RectShape> {
    rects(out)
        .into_iter()
        .filter(|s| {
            (s.rect.width() - t.width).abs() < 1e-4
                && [t.length, t.above_only]
                    .iter()
                    .any(|l| (s.rect.height() - l).abs() < 1e-4)
        })
        .collect()
}

/// Where the knob's centre stands for `v` on a horizontal slider of `range` in `rect`:
/// Breeze's end marks stand 10 inside the slider's ends, half the handle's space of 20
/// (kde-more.md K130's measured row).
fn centre_of(rect: egui::Rect, v: f64, range: (f64, f64)) -> f32 {
    let travel = rect.x_range().shrink(10.0);
    let t = ((v - range.0) / (range.1 - range.0)) as f32;
    egui::lerp(travel.min..=travel.max, t)
}

/// kde-breeze's sizes and colours, checked to tell the marks apart.
fn kde_parts(theme: &NtTheme) -> Result<(Look, Geometry, TickGeometry), String> {
    let r = light(theme);
    let sl = Look::of(&r);
    let g = Geometry::of(&r, 1.0).ok_or("no geometry")?;
    let t = TickGeometry::of(&r, Axis::Horizontal).ok_or("no tick geometry")?;
    // K130: 9 long, 8 above alone, 1 from the groove, 0 beyond, 1 wide
    assert_eq!(
        (t.length, t.above_only, t.near, t.far, t.width),
        (9.0, 8.0, 1.0, 0.0, 1.0)
    );
    assert_ne!(sl.tick_color, sl.tick_passed_color, "K129: two colours");
    Ok((sl, g, t))
}

/// A mark for each value, below the rail, at kde-more.md K130's measured places: the slider 20
/// tall without marks (the handle's space) and 23 with them, the groove centred 10 from its
/// top, each mark at its value's handle centre (the end marks 10 inside the slider's ends), one
/// point wide, 9 long from 1 below the groove to the slider's last row; the values up to and
/// with the slider's in `slider.tick(CHECKED)`'s fill, the others in `slider.tick(NONE)`'s
/// (K129).
#[test]
fn a_mark_stands_at_each_values_handle_centre() -> TestResult {
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let mut value = 50.0;
    let values = [0.0, 25.0, 50.0, 100.0];
    let add = |ui: &mut egui::Ui, value: &mut f64| {
        ui.add(Slider::new(value, 0.0..=100.0).ticks(values, TickSide::Below))
    };
    let (out, r) = response(&ctx, at(0.0), |ui| add(ui, &mut value));
    let (_, plain) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let parts = Parts::of(&r).ok_or("no parts")?;
    let rail = parts.get("track").ok_or("no rail")?;
    assert_eq!(plain.rect.height(), 20.0, "{plain:?}");
    assert_eq!(r.rect.height(), 23.0, "{r:?}");
    assert!(
        (rail.center().y - (r.rect.top() + 10.0)).abs() < 1e-4,
        "the rail on the knob's row"
    );
    let drawn = marks(&out, t);
    assert_eq!(drawn.len(), values.len(), "{drawn:?}");
    assert!((drawn[0].rect.center().x - (r.rect.left() + 10.0)).abs() < 1e-4);
    assert!((drawn[3].rect.center().x - (r.rect.right() - 10.0)).abs() < 1e-4);
    for (mark, v) in drawn.iter().zip(values) {
        let x = centre_of(r.rect, v, (0.0, 100.0));
        assert!((mark.rect.center().x - x).abs() < 1e-4, "{v}: {mark:?}");
        assert!(
            (mark.rect.top() - (rail.bottom() + 1.0)).abs() < 1e-4,
            "{v}: {mark:?}"
        );
        assert_eq!(mark.rect.height(), 9.0, "{v}: {mark:?}");
        assert!(
            (mark.rect.bottom() - r.rect.bottom()).abs() < 1e-4,
            "{v}: {mark:?}"
        );
        let want = if v <= 50.0 {
            sl.tick_passed_color
        } else {
            sl.tick_color
        };
        assert_eq!(Some(mark.fill), want, "{v}");
    }
    let knob = parts.get("thumb").ok_or("no knob")?;
    assert!((drawn[2].rect.center().x - knob.center().x).abs() < 1e-4);
    assert!(
        r.rect.contains_rect(drawn[3].rect),
        "the marks lie inside the slider"
    );
    Ok(())
}

/// Above the rail the margin is mirrored, at kde-more.md K130's measured rows: marks above
/// alone are 8 long, from the slider's first row to 1 above the groove, the groove 9 from the
/// top, the slider 23 tall with its last row empty; on both sides a value has two marks, each
/// 9 long, from the first row and to the last, and the slider is 26 tall.
#[test]
fn marks_above_mirror_the_margin_and_both_sides_have_both() -> TestResult {
    let theme = kde(false);
    let (_, _, t) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let mut value = 50.0;
    for (side, per_value, height, long) in [
        (TickSide::Above, 1, 23.0, 8.0),
        (TickSide::Both, 2, 26.0, 9.0),
    ] {
        let (out, r) = response(&ctx, at(0.0), |ui| {
            ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([0.0, 100.0], side))
        });
        let rail = Parts::of(&r)
            .and_then(|p| p.get("track"))
            .ok_or("no rail")?;
        assert_eq!(r.rect.height(), height, "{side:?}: {r:?}");
        let drawn = marks(&out, t);
        assert_eq!(drawn.len(), 2 * per_value, "{side:?}: {drawn:?}");
        let above: Vec<_> = drawn
            .iter()
            .filter(|m| m.rect.bottom() <= rail.top())
            .collect();
        assert_eq!(above.len(), 2, "{side:?}");
        for mark in above {
            assert_eq!(mark.rect.height(), long, "{side:?}: {mark:?}");
            assert!(
                (mark.rect.bottom() - (rail.top() - 1.0)).abs() < 1e-4,
                "{mark:?}"
            );
            assert!(
                (mark.rect.top() - r.rect.top()).abs() < 1e-4,
                "{side:?}: from the first row: {mark:?}"
            );
        }
        if side == TickSide::Above {
            assert!(
                (rail.top() - (r.rect.top() + 9.0)).abs() < 1e-4,
                "the groove at rows 9 to 14: {rail:?}"
            );
        } else {
            for mark in drawn.iter().filter(|m| m.rect.top() >= rail.bottom()) {
                assert!(
                    (mark.rect.bottom() - r.rect.bottom()).abs() < 1e-4,
                    "{mark:?}"
                );
            }
        }
    }
    Ok(())
}

/// A vertical slider is K130's horizontal one turned: 20 wide without marks, 23 with marks
/// right of the rail, 26 with both; its lowest value at the bottom, the end marks 10 inside its
/// ends, the marks below the value's passed; marks left alone 8 long from the first column to
/// 1 left of the groove; the up arrow raises the value and the down arrow lowers it.
#[test]
fn a_vertical_slider_turns_the_marks_and_the_keys() -> TestResult {
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let tv = TickGeometry::of(&light(&theme), Axis::Vertical).ok_or("no vertical marks")?;
    // K130's vertical rule: 1 from the groove, 0 beyond, its margin left and right
    assert_eq!((tv.near, tv.far), (t.near, t.far));
    let ctx = installed(&theme);
    let mut value = 25.0;
    let (_, plain) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).vertical())
    });
    assert_eq!(plain.rect.width(), 20.0, "{plain:?}");
    for (side, width) in [
        (TickSide::Below, 23.0),
        (TickSide::Both, 26.0),
        (TickSide::Above, 23.0),
    ] {
        let (out, r) = response(&ctx, at(0.0), |ui| {
            ui.add(
                Slider::new(&mut value, 0.0..=100.0)
                    .vertical()
                    .ticks([0.0, 50.0, 100.0], side),
            )
        });
        assert_eq!(r.rect.width(), width, "{side:?}: {r:?}");
        let parts = Parts::of(&r).ok_or("no parts")?;
        let rail = parts.get("track").ok_or("no rail")?;
        let knob = parts.get("thumb").ok_or("no knob")?;
        let fill = parts.get("fill").ok_or("no fill")?;
        assert!(
            (fill.bottom() - rail.bottom()).abs() < 1e-4,
            "filled from the bottom"
        );
        assert!((fill.top() - knob.center().y).abs() < 1e-4, "to the knob");
        let drawn: Vec<_> = rects(&out)
            .into_iter()
            .filter(|s| {
                (s.rect.height() - t.width).abs() < 1e-4
                    && [t.length, t.above_only].contains(&s.rect.width())
            })
            .collect();
        let per_value = if side == TickSide::Both { 2 } else { 1 };
        assert_eq!(drawn.len(), 3 * per_value, "{side:?}: {drawn:?}");
        for mark in &drawn {
            let y = mark.rect.center().y;
            let v = if (y - (r.rect.bottom() - 10.0)).abs() < 1e-4 {
                0.0
            } else if (y - (r.rect.top() + 10.0)).abs() < 1e-4 {
                100.0
            } else {
                assert!((y - r.rect.center().y).abs() < 1e-4, "{mark:?}");
                50.0
            };
            let want = if v <= 25.0 {
                sl.tick_passed_color
            } else {
                sl.tick_color
            };
            assert_eq!(Some(mark.fill), want, "{side:?} {v}: {mark:?}");
            if mark.rect.right() <= rail.left() {
                assert!((mark.rect.right() - (rail.left() - 1.0)).abs() < 1e-4);
                assert!((mark.rect.left() - r.rect.left()).abs() < 1e-4);
                let long = if side == TickSide::Above { 8.0 } else { 9.0 };
                assert_eq!(mark.rect.width(), long, "{side:?}: {mark:?}");
            } else {
                assert!((mark.rect.left() - (rail.right() + 1.0)).abs() < 1e-4);
                assert!((mark.rect.right() - r.rect.right()).abs() < 1e-4);
            }
        }
    }
    let show = |input: egui::RawInput, value: &mut f64| {
        response(&ctx, input, |ui| {
            ui.add(Slider::new(value, 0.0..=100.0).vertical())
        })
    };
    let (_, r) = show(idle(), &mut value);
    let _ = show(tab(), &mut value);
    let _ = show(idle(), &mut value);
    assert!(ctx.memory(|m| m.has_focus(r.id)), "Tab reaches the slider");
    let before = value;
    let _ = show(pressed(egui::Key::ArrowUp), &mut value);
    assert!(value > before, "up raises: {before} to {value}");
    let raised = value;
    let _ = show(pressed(egui::Key::ArrowDown), &mut value);
    assert!(value < raised, "down lowers: {raised} to {value}");
    Ok(())
}

/// A disabled slider's marks take `slider.tick(DISABLED)`'s fill and, passed,
/// `slider.tick(DISABLED|CHECKED)`'s, painted as stated. Under a `slider.disabled_opacity` below 1
/// a colour of the disabled mark's own stays as stated, and one that is the enabled mark's is
/// faded over the window as the rail is.
#[test]
fn disabled_marks_take_the_disabled_fills() -> TestResult {
    let theme = kde(true);
    let (sl, _, t) = kde_parts(&theme)?;
    let (off, off_passed) = (
        sl.disabled_tick_color.ok_or("no disabled mark")?,
        sl.disabled_tick_passed_color
            .ok_or("no disabled passed mark")?,
    );
    assert_ne!(Some(off), sl.tick_color, "the case: a colour of its own");
    let ctx = installed(&theme);
    let mut value = 50.0;
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add(
            Slider::new(&mut value, 0.0..=100.0)
                .enabled(false)
                .ticks([0.0, 100.0], TickSide::Below),
        )
    });
    let fills: Vec<_> = marks(&out, t).iter().map(|m| m.fill).collect();
    assert_eq!(fills, vec![off_passed, off]);

    // a `slider.disabled_opacity` of 0.5, test data (kde-breeze dims by colour)
    let opacity = 0.5_f32;
    let ground = sl.background.ok_or("no window background")?;
    let red = egui::Color32::RED;
    let same = "[[widgets.slider.rules]]\nstates = []\ntick.fill = \"#ff0000\"\n\n\
                [[widgets.slider.rules]]\nstates = [\"disabled\"]\ntick.fill = \"#ff0000\"\n";
    for (theme, want) in [
        (NtTheme::preset(Preset::KdeBreeze), off),
        (
            patched_theme(Preset::KdeBreeze, same),
            ground.lerp_to_gamma(red, opacity),
        ),
    ] {
        let faded = theme.with_transform(move |r| r.slider.disabled_opacity = Some(opacity));
        let ctx = installed(&faded);
        let (out, _) = response(&ctx, at(0.0), |ui| {
            ui.add(
                Slider::new(&mut value, 0.0..=100.0)
                    .enabled(false)
                    .ticks([100.0], TickSide::Below),
            )
        });
        let fills: Vec<_> = marks(&out, t).iter().map(|m| m.fill).collect();
        assert_eq!(fills, vec![want]);
    }
    Ok(())
}

/// No call, no mark, and the slider is not taller; a value outside the range or not finite is
/// left out; where the theme states no fill for a mark at the state, no mark is drawn and the
/// slider does not grow.
#[test]
fn no_call_no_mark_and_no_place_no_mark() -> TestResult {
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let mut value = 50.0;
    let (out, plain) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    assert!(marks(&out, t).is_empty());
    let odd = [f64::NAN, f64::INFINITY, -10.0, 110.0, 50.0];
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).ticks(odd, TickSide::Below))
    });
    assert_eq!(marks(&out, t).len(), 1, "only 50 has a place on the rail");
    let (out, r) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([f64::NAN, 200.0], TickSide::Both))
    });
    assert!(marks(&out, t).is_empty());
    assert_eq!(r.rect.height(), plain.rect.height(), "no mark, no room");
    let unfilled = Look {
        tick_color: None,
        tick_passed_color: None,
        ..sl
    };
    let ticks = Ticks::new([50.0], TickSide::Below);
    let range = 0.0..=100.0;
    assert!(
        ticks.drawn(&range, Some(t), &unfilled, true).is_none(),
        "no fill stated: no mark"
    );
    assert!(ticks.drawn(&range, Some(t), &sl, true).is_some());
    assert!(
        ticks.drawn(&range, None, &sl, true).is_none(),
        "a size not finite"
    );
    Ok(())
}

/// windows-11's marks are 1 wide and 4 long, 4 from the groove, in ControlStrongFillColorDefault
/// (windows.md E135): none was drawn while the preset stated no width.
#[test]
fn a_windows_mark_is_a_point_wide_and_four_from_the_groove() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let r = light(&theme);
    let t = TickGeometry::of(&r, Axis::Horizontal).ok_or("no tick geometry")?;
    assert_eq!((t.width, t.length, t.near), (1.0, 4.0, 4.0));
    let fill = Look::of(&r).tick_color;
    let ctx = installed(&theme);
    let mut value = 50.0;
    let (out, r) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([75.0, 100.0], TickSide::Below))
    });
    let rail = Parts::of(&r).and_then(|parts| parts.get("track"));
    let rail = rail.ok_or("no rail")?;
    let drawn = marks(&out, t);
    assert_eq!(drawn.len(), 2, "{drawn:?}");
    for mark in drawn {
        assert_eq!(Some(mark.fill), fill);
        let from = mark.rect.top() - rail.bottom();
        assert!((from - 4.0).abs() < 1e-3, "{from} from the groove");
    }
    Ok(())
}

/// A theme that states a mark's length and fill but no least width has no mark: no source
/// gives one, and egui's slider draws none; the slider is not taller. material-3 states the
/// length (platform-facts.md §2.9) and no width; the fill is laid over it here.
#[test]
fn no_stated_width_no_mark() -> TestResult {
    let theme = patched_theme(
        Preset::Material3,
        "[[widgets.slider.rules]]\nstates = []\ntick.fill = \"#ff0000\"\n",
    );
    let r = light(&theme);
    assert!(r.slider.tick_length.is_finite() && r.slider.tick_length > 0.0);
    let none = native_theme_egui::native_theme::WidgetState::NONE;
    assert_eq!(r.slider.tick(none).min_size, [None, None]);
    assert_eq!(Look::of(&r).tick_color, Some(egui::Color32::RED));
    assert_eq!(TickGeometry::of(&r, Axis::Horizontal), None);
    assert_eq!(TickGeometry::of(&r, Axis::Vertical), None);
    let ctx = installed(&theme);
    let mut value = 50.0;
    let (_, plain) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0))
    });
    let (out, marked) = response(&ctx, at(0.0), |ui| {
        ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([0.0, 50.0], TickSide::Both))
    });
    let red = rects(&out)
        .into_iter()
        .filter(|s| s.fill == egui::Color32::RED)
        .count();
    assert_eq!(red, 0, "no mark");
    assert_eq!(
        marked.rect.height(),
        plain.rect.height(),
        "no mark, no room"
    );
    Ok(())
}

/// The knobs of a range slider in a pass on `ctx` with `input`, low first, and the slider's
/// response.
fn range_knobs(
    ctx: &egui::Context,
    input: egui::RawInput,
    (low, high): (&mut f64, &mut f64),
    enabled: bool,
) -> Result<([egui::epaint::CircleShape; 2], egui::Response), String> {
    let (out, r) = response(ctx, input, |ui| {
        ui.add(RangeSlider::new(low, high, 0.0..=100.0).enabled(enabled))
    });
    let mut knobs = circles(&out);
    knobs.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
    match knobs.as_slice() {
        [a, b] => Ok(([*a, *b], r)),
        _ => Err(format!("not two knobs: {knobs:?}")),
    }
}

/// Both knobs take `slider.thumb`'s fill and outline as the slider's knob does, each in its own
/// state: at rest the rest outline; the pointer on the low knob, its hovered outline, the high
/// one at rest; the high one focused, its focused outline; disabled, the disabled fill and
/// outline. The fill between them is `slider.active_track`'s.
#[test]
fn range_handles_take_the_thumbs_fill_and_outline_by_state() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.slider.disabled_opacity = Some(1.0))
        .with_patch(
            native_theme_egui::native_theme::ThemePatch::from_toml(
                "[[widgets.slider.rules]]\nstates = [\"focused\"]\n\
                 thumb.stroke = { width = 1.0, color = \"#f0a014\" }\n",
            )
            .map_err(|e| e.to_string())?,
        );
    let r = light(&theme);
    let (sl, g) = (Look::of(&r), Geometry::of(&r, 1.0).ok_or("no geometry")?);
    let width = g.outline.ok_or("kde-breeze states the knob's outline")?;
    let (rest, hover, focus) = (
        sl.thumb_border_color.ok_or("no rest outline")?,
        sl.thumb_hover_border_color.ok_or("no hover outline")?,
        sl.thumb_focus_border_color.ok_or("no focus outline")?,
    );
    let thumb = sl.thumb_color.ok_or("no knob fill")?;
    let ctx = installed_still(&theme);
    let (mut low, mut high) = (20.0, 80.0);
    let ([a, b], resp) = range_knobs(&ctx, at(0.0), (&mut low, &mut high), true)?;
    for knob in [a, b] {
        assert_eq!(knob.fill, thumb);
        assert_eq!(knob.stroke, egui::Stroke::new(width, rest), "at rest");
    }
    let parts = Parts::of(&resp).ok_or("no parts")?;
    let fill = parts.get("fill").ok_or("no fill")?;
    assert!((fill.left() - a.center.x).abs() < 1e-4 && (fill.right() - b.center.x).abs() < 1e-4);
    let active = sl.fill_color.ok_or("no active track")?;
    // the fill ends under its line where the theme's alignment puts it (kde-more.md K215), the
    // line's centre the groove's stated 0.5 in (probe FP)
    let line = sl.fill_line.ok_or("no active track line")?;
    let half = 0.5 * line.line.width;
    let inset = crate::indicator::fill_end(line.line.width, line.under, line.inset.unwrap_or(half));
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add(RangeSlider::new(&mut low, &mut high, 0.0..=100.0))
    });
    assert!(
        rects(&out)
            .iter()
            .any(|s| s.fill == active && (s.rect.left() - inset - a.center.x).abs() < 1e-4),
        "the fill between the knobs"
    );
    let ([on, off], _) = range_knobs(&ctx, moved(a.center), (&mut low, &mut high), true)?;
    assert_eq!(
        on.stroke,
        egui::Stroke::new(width, hover),
        "the pointer on the low knob"
    );
    assert_eq!(
        off.stroke,
        egui::Stroke::new(width, rest),
        "the high knob at rest"
    );
    let away = egui::pos2(resp.rect.right() + 50.0, resp.rect.bottom() + 50.0);
    let _ = range_knobs(&ctx, moved(away), (&mut low, &mut high), true)?;
    ctx.memory_mut(|m| m.request_focus(resp.id.with("high")));
    let ([lo, hi], _) = range_knobs(&ctx, moved(away), (&mut low, &mut high), true)?;
    assert_eq!(
        lo.stroke,
        egui::Stroke::new(width, rest),
        "the low knob without the focus"
    );
    // as wide as the patch states it
    assert_eq!(
        hi.stroke,
        egui::Stroke::new(1.0, focus),
        "the high knob focused"
    );
    let disabled = sl.disabled_thumb_color.unwrap_or(thumb);
    let off = native_theme_egui::native_theme::WidgetState::DISABLED;
    let line = crate::reads::stroke_color_of(&r.slider.thumb(off));
    let line = line.ok_or("no disabled outline")?;
    assert_ne!(line, rest, "kde-breeze dims the outline by its colour");
    let ([a, b], _) = range_knobs(&ctx, moved(away), (&mut low, &mut high), false)?;
    for knob in [a, b] {
        assert_eq!(knob.fill, disabled, "disabled");
        assert_eq!(knob.stroke, egui::Stroke::new(width, line), "disabled");
    }
    Ok(())
}

/// A range slider's marks are the slider's: one for each value, at the knob's centre for the
/// value, `margin.top` (1, K130) below the rail; the passed ones, `slider.tick(CHECKED)`'s fill,
/// those from the low value to the high one, with both ends; the others `slider.tick(NONE)`'s.
#[test]
fn a_range_sliders_passed_marks_lie_between_its_values() -> TestResult {
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let (mut low, mut high) = (25.0, 60.0);
    let values = [0.0, 25.0, 50.0, 60.0, 75.0, 100.0];
    let (out, r) = response(&ctx, at(0.0), |ui| {
        ui.add(RangeSlider::new(&mut low, &mut high, 0.0..=100.0).ticks(values, TickSide::Below))
    });
    let parts = Parts::of(&r).ok_or("no parts")?;
    let rail = parts.get("track").ok_or("no rail")?;
    let mut drawn = marks(&out, t);
    drawn.sort_by(|a, b| a.rect.center().x.total_cmp(&b.rect.center().x));
    assert_eq!(drawn.len(), values.len(), "{drawn:?}");
    for (mark, v) in drawn.iter().zip(values) {
        let x = centre_of(r.rect, v, (0.0, 100.0));
        assert!((mark.rect.center().x - x).abs() < 1e-4, "{v}: {mark:?}");
        assert!(
            (mark.rect.top() - (rail.bottom() + 1.0)).abs() < 1e-4,
            "{v}: {mark:?}"
        );
        let want = if (25.0..=60.0).contains(&v) {
            sl.tick_passed_color
        } else {
            sl.tick_color
        };
        assert_eq!(Some(mark.fill), want, "{v}");
    }
    for (knob, v) in [("thumb_low", 25.0), ("thumb_high", 60.0)] {
        let centre = parts.get(knob).ok_or("no knob")?.center().x;
        assert!(
            drawn
                .iter()
                .any(|m| (m.rect.center().x - centre).abs() < 1e-4),
            "a mark at the {knob} for {v}"
        );
    }
    Ok(())
}

/// The pointer on the rail lights the knob a press there would grab, the nearer one, in
/// `slider.thumb(HOVER)`'s fill; the other keeps the rest fill. kde-breeze's hovered knob keeps
/// its rest fill, so the hovered one is patched (test data).
#[test]
fn the_knob_a_press_would_grab_takes_the_hovered_fill() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(
        native_theme_egui::native_theme::ThemePatch::from_toml(
            "[[widgets.slider.rules]]\nstates = [\"hover\"]\nthumb.fill = \"#f0a014\"\n",
        )
        .map_err(|e| e.to_string())?,
    );
    let r = light(&theme);
    let sl = Look::of(&r);
    let (rest, lit) = (
        sl.thumb_color.ok_or("no knob fill")?,
        sl.thumb_hover_color.ok_or("no hovered knob fill")?,
    );
    assert_ne!(rest, lit, "the case: two fills");
    let ctx = installed(&theme);
    let (mut low, mut high) = (20.0, 80.0);
    let ([a, b], resp) = range_knobs(&ctx, at(0.0), (&mut low, &mut high), true)?;
    let y = a.center.y;
    // a quarter of the way from each knob towards the other: that knob is the nearer
    for (pointer, want) in [
        (egui::lerp(a.center.x..=b.center.x, 0.25), [lit, rest]),
        (egui::lerp(a.center.x..=b.center.x, 0.75), [rest, lit]),
    ] {
        let at_pointer = moved(egui::pos2(pointer, y));
        let _ = range_knobs(&ctx, at_pointer.clone(), (&mut low, &mut high), true)?;
        let ([lo, hi], _) = range_knobs(&ctx, at_pointer, (&mut low, &mut high), true)?;
        assert_eq!([lo.fill, hi.fill], want, "the pointer at {pointer}");
    }
    let away = egui::pos2(resp.rect.right() + 50.0, resp.rect.bottom() + 50.0);
    let _ = range_knobs(&ctx, moved(away), (&mut low, &mut high), true)?;
    let ([lo, hi], _) = range_knobs(&ctx, moved(away), (&mut low, &mut high), true)?;
    assert_eq!(
        [lo.fill, hi.fill],
        [rest, rest],
        "the pointer off the slider"
    );
    Ok(())
}

/// A drag of the low knob past the high one stops at it, or `min_separation` before it; the
/// knob grabbed stays the one dragged.
#[test]
fn range_handles_do_not_cross() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    for separation in [0.0, 10.0] {
        let mut v = (20.0, 60.0);
        let show = |input: egui::RawInput, v: &mut (f64, f64)| {
            response(&ctx, input, |ui| {
                ui.add(RangeSlider::new(&mut v.0, &mut v.1, 0.0..=100.0).min_separation(separation))
            })
        };
        let (_, r) = show(idle(), &mut v);
        let parts = Parts::of(&r).ok_or("no parts")?;
        let knob = parts.get("thumb_low").ok_or("no low knob")?.center();
        let _ = show(pointer(knob, true), &mut v);
        let past = egui::pos2(r.rect.right() - 1.0, knob.y);
        let _ = show(moved(past), &mut v);
        let _ = show(pointer(past, false), &mut v);
        let (low, high) = v;
        assert_eq!(high, 60.0, "the high value is not moved");
        assert!(
            (low - (60.0 - separation)).abs() < 1e-9,
            "{separation}: {low}"
        );
    }
    Ok(())
}

/// Each knob is a focus stop of its own, a `Slider` node: Tab reaches the low one, whose right
/// arrow moves it, and then the high one; an AccessKit `SetValue` on each knob's node sets its
/// value.
#[test]
fn each_range_handle_takes_keys_and_set_value() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut v = (20.0, 80.0);
    let show = |input: egui::RawInput, v: &mut (f64, f64)| {
        response(&ctx, input, |ui| {
            ui.add(RangeSlider::new(&mut v.0, &mut v.1, 0.0..=100.0).label("Price"))
        })
    };
    // labelled: the row's response, the slider's own unioned with it, keeps the slider's id
    let (_, r) = show(idle(), &mut v);
    assert!(Parts::of(&r).is_some(), "the slider's own id");
    let (low_id, high_id) = (r.id.with("low"), r.id.with("high"));
    let _ = show(tab(), &mut v);
    let (out, _) = show(idle(), &mut v);
    assert!(
        ctx.memory(|m| m.has_focus(low_id)),
        "Tab reaches the low knob: {:?}, {low_id:?} {high_id:?} {:?}",
        ctx.memory(|m| m.focused()),
        r.id
    );
    for id in [low_id, high_id] {
        assert_eq!(node(&out, id).role(), accesskit::Role::Slider);
    }
    assert_eq!(node(&out, low_id).label(), Some("Price low"));
    let right = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    };
    let before = v.0;
    let _ = show(right, &mut v);
    assert!(
        v.0 > before,
        "the right arrow moves the low knob: {before} -> {}",
        v.0
    );
    assert_eq!(v.1, 80.0);
    let _ = show(tab(), &mut v);
    let _ = show(idle(), &mut v);
    assert!(
        ctx.memory(|m| m.has_focus(high_id)),
        "Tab reaches the high knob"
    );
    let set = |id: egui::Id, v: f64| egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(
            accesskit::ActionRequest {
                action: accesskit::Action::SetValue,
                target_tree: accesskit::TreeId::ROOT,
                target_node: id.accesskit_id(),
                data: Some(accesskit::ActionData::NumericValue(v)),
            },
        )],
        focused: true,
        ..Default::default()
    };
    let _ = show(set(high_id, 90.0), &mut v);
    assert_eq!(v.1, 90.0);
    let _ = show(set(low_id, 95.0), &mut v);
    assert_eq!(v.0, 90.0, "the low knob stops at the high one");
    let _ = show(set(low_id, 5.0), &mut v);
    assert_eq!(v.0, 5.0);
    Ok(())
}

/// kde.md B1, B2 on the screen: down a column of the groove, its line's first and last rows
/// over its fill, where the value has filled it and where not, in Breeze's own colours, the
/// fill to the line's centre (kde-more.md K215).
#[test]
fn the_groove_and_its_fill_draw_their_lines_as_breeze() -> TestResult {
    use super::pixels::Picture;
    let theme = kde(false);
    let (sl, _, _) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let ground = sl.background.ok_or("no window background")?;
    let (track, fill) = (
        sl.track_color.ok_or("no groove fill")?,
        sl.fill_color.ok_or("no value fill")?,
    );
    let mut value = 50.0;
    let mut got = None;
    let out = pass(&ctx, at(0.0), |ui| {
        got = Some(ui.add(Slider::new(&mut value, 0.0..=100.0)));
    });
    let r = got.ok_or("the pass ran")?;
    let parts = Parts::of(&r).ok_or("no parts")?;
    let groove = parts.get("track").ok_or("no groove")?;
    let picture = Picture::of(&ctx, out.shapes);
    let column = |x: f32| -> Vec<egui::Color32> {
        let thin = egui::Rangef::new(x, x).expand(0.25);
        let at = egui::Rect::from_x_y_ranges(thin, r.rect.y_range());
        picture
            .centres(at)
            .into_iter()
            .map(|p| picture.at(ground, p))
            .filter(|c| *c != ground)
            .collect()
    };
    let hex = |c: &[egui::Color32]| c.iter().map(|c| c.to_hex()).collect::<Vec<_>>();
    // compare-egui-2's report, row 7, Breeze 6.8 light: the groove's 6 rows, its first and last
    // the line's, over the groove's fill (kde.md B1) and over the value's (B2)
    let (groove_line, fill_line) = (
        egui::Color32::from_rgb(0xba, 0xbd, 0xbe),
        egui::Color32::from_rgb(0x84, 0xbc, 0xd9),
    );
    let quarter = groove.width() / 4.0;
    for (x, line, inside) in [
        (groove.left() + quarter, fill_line, fill),
        (groove.right() - quarter, groove_line, track),
    ] {
        let want = [line, inside, inside, inside, inside, line];
        let got = column(x.floor() + 0.5);
        // one step of rounding, the test's rasteriser's
        let near = |a: &egui::Color32, b: &egui::Color32| {
            a.to_array()
                .iter()
                .zip(b.to_array())
                .all(|(a, b)| a.abs_diff(b) <= 1)
        };
        let alike = got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| near(a, b));
        assert!(alike, "at {x}: {:?}, Breeze {:?}", hex(&got), hex(&want));
    }
    Ok(())
}

/// kde-more.md K130 on the screen, wherever the slider stands: down the column of a mark the
/// groove's rows, one free row, and the mark's 9 rows whole, each in the mark's fill, below
/// the groove and, with marks on both sides, above it too; at a place a quarter, a half and
/// three quarters of a pixel down as at a whole one.
#[test]
fn a_mark_is_nine_whole_rows_one_free_row_from_the_groove() -> TestResult {
    use super::pixels::Picture;
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let ctx = installed(&theme);
    let ground = sl.background.ok_or("no window background")?;
    let mark = sl.tick_color.ok_or("no mark fill")?;
    for down in [0.0, 0.25, 0.5, 0.75] {
        for side in [TickSide::Below, TickSide::Both] {
            let mut value = 0.0;
            let mut got = None;
            let out = pass(&ctx, at(0.0), |ui| {
                ui.add_space(down);
                got = Some(ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([100.0], side)));
            });
            let r = got.ok_or("the pass ran")?;
            let x = marks(&out, t)
                .first()
                .map(|m| m.rect.center().x)
                .ok_or("no mark")?;
            let picture = Picture::of(&ctx, out.shapes);
            // the pixel column a mark one pixel wide is painted in: of the two its centre lies
            // between, the one with the mark's fill
            let column = |x: f32| -> String {
                let thin = egui::Rangef::new(x, x).expand(0.25);
                let at = egui::Rect::from_x_y_ranges(thin, r.rect.y_range().expand(2.0));
                picture
                    .centres(at)
                    .into_iter()
                    .map(|p| match picture.at(ground, p) {
                        c if c == mark => 'M',
                        c if c == ground => '.',
                        _ => 'G',
                    })
                    .collect()
            };
            let (left, right) = (column(x - 0.5), column(x + 0.5));
            let rows = if left.contains('M') { left } else { right };
            let trimmed = rows.trim_matches('.');
            let want = match side {
                TickSide::Both => "MMMMMMMMM.GGGGGG.MMMMMMMMM",
                _ => "GGGGGG.MMMMMMMMM",
            };
            assert_eq!(trimmed, want, "{side:?} {down} down: {rows}");
        }
    }
    Ok(())
}

/// A mark's width lies along the slider's axis (core 46dde1782): `slider.tick`'s
/// `min_size[0]` on a horizontal slider, `min_size[1]` on a vertical one, so a vertical mark
/// stated 3 down (patched over kde-breeze) is 3 wide along the rail.
#[test]
fn a_vertical_marks_width_is_its_least_height() -> TestResult {
    use native_theme_egui::native_theme::{Orientation, PartPatch, SliderRule, ThemePatch};
    let patch = ThemePatch::new().slider(
        SliderRule::new()
            .orientation(Orientation::Vertical)
            .tick(PartPatch::new().min_size([None, Some(3.0)])),
    );
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(patch);
    let tv = TickGeometry::of(&light(&theme), Axis::Vertical).ok_or("no vertical marks")?;
    assert_eq!(tv.width, 3.0);
    Ok(())
}

/// Below scale 1 under kde-breeze, which lays lines as Qt's raster does (`layout.raster_rule`
/// `QtRaster`), a mark lies on Qt's rows (kde-more.md K428, probe F4): floor(s × u0) to
/// floor(s × u1), u0 and u1 its first and last logical row at scale 1, cut to the slider's
/// device rows (`DeviceBox::of_widget`), below the rail, above it and on both sides, at 0.75
/// and 0.5, the slider 10 and 13 down (the probe's places), not the rounded ends of a mark laid
/// from the rounded groove.
#[test]
fn below_one_a_marks_rows_are_qts_floored_ends() -> TestResult {
    use native_theme_egui::pixels::{DeviceBox, device_scale};
    let theme = kde(false);
    let (sl, _, t) = kde_parts(&theme)?;
    let mark = sl.tick_color.ok_or("no mark fill")?;
    assert_eq!(
        light(&theme).layout.raster_rule,
        Some(native_theme_egui::native_theme::RasterRule::QtRaster)
    );
    for ppp in [0.75_f32, 0.5] {
        let s = device_scale(ppp);
        for down in [10.0_f32, 13.0] {
            for side in [TickSide::Below, TickSide::Above, TickSide::Both] {
                let ctx = installed(&theme);
                ctx.set_pixels_per_point(ppp);
                let mut value = 0.0;
                let mut add = |ui: &mut egui::Ui| {
                    ui.add_space(down);
                    ui.add(Slider::new(&mut value, 0.0..=100.0).ticks([100.0], side))
                };
                response(&ctx, at(0.0), &mut add);
                let (out, r) = response(&ctx, at(0.0), &mut add);
                let rail = Parts::of(&r)
                    .and_then(|p| p.get("track"))
                    .ok_or("no rail")?;
                let span = DeviceBox::of_widget(r.rect, ppp).ok_or("no device rows")?.y;
                let rows = |u0: f32, u1: f32| {
                    let first = (s * f64::from(u0)).floor().max(span.0);
                    let past = ((s * f64::from(u1)).floor() + 1.0).min(span.1);
                    (first, past)
                };
                let mut want = Vec::new();
                if matches!(side, TickSide::Above | TickSide::Both) {
                    let end = rail.top() - t.near;
                    let before = if side == TickSide::Above {
                        t.above_only
                    } else {
                        t.length
                    };
                    want.push(rows(end - before, end - 1.0));
                }
                if matches!(side, TickSide::Below | TickSide::Both) {
                    let start = rail.bottom() + t.near;
                    want.push(rows(start, start + t.length - 1.0));
                }
                let at = format!("{ppp}, {down} down, {side:?}");
                let drawn: Vec<(f64, f64)> = rects(&out)
                    .into_iter()
                    .filter(|m| {
                        m.fill == mark
                            && m.rect.width() <= t.width + 1e-3
                            && r.rect.expand(1.0).contains_rect(m.rect)
                    })
                    .map(|m| (s * f64::from(m.rect.top()), s * f64::from(m.rect.bottom())))
                    .collect();
                assert_eq!(drawn.len(), want.len(), "{at}: {drawn:?}");
                for ((top, bottom), (first, past)) in drawn.iter().zip(&want) {
                    assert!(
                        (top - first).abs() < 1e-3 && (bottom - past).abs() < 1e-3,
                        "{at}: device rows {top} to {bottom}, Qt's {first} to {past}"
                    );
                }
            }
        }
    }
    Ok(())
}
