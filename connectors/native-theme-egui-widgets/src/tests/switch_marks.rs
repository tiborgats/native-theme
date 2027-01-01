//! A switch's marks, `switch.on_mark` and `switch.off_mark`, where the theme shows them
//! (`switch.show_state_glyphs`), and the focus ring round the track and the label together
//! (`switch.container`).

use std::sync::Arc;

use super::focus_ring::{both_ways, rings, row, tab_events};
use super::motion::Scene;
use super::*;

use native_theme_egui::native_theme::{
    Color, Corners, FocusIndicator, FocusKind, PartPatch, Stroke, SwitchRule, ThemePatch,
    WidgetState as S,
};

/// `preset` whose switches show their marks.
fn marked(preset: Preset) -> NtTheme {
    NtTheme::preset(preset).with_transform(|r| r.switch.show_state_glyphs = Some(true))
}

/// The switch under `theme`, on or off: its parts and what it draws.
fn shown(theme: &NtTheme, on: bool, enabled: bool) -> (Parts, Vec<egui::Shape>) {
    let ctx = installed_still(theme);
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut on.clone()).enabled(enabled));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(2.0), add);
    (Parts::of(&r).unwrap_or_default(), flat(&out.shapes))
}

/// The mark `name` in a track's own measure from its left end and its top; `None` where the
/// switch shows none.
fn place(parts: &Parts, name: &str) -> Option<egui::Rect> {
    let track = parts.get("track")?;
    Some(parts.get(name)?.translate(-track.min.to_vec2()))
}

fn rect([x, y, width, height]: [f32; 4]) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, height))
}

/// On GNOME's track of 46 × 26 the line stands 12 from the start and the ring 8 from the end, on
/// and off, mirrored from right to left; on macOS' the line of an on switch 11 from the start, and
/// an off one shows none. Each is centred across the track. Without the code no mark is drawn.
#[test]
fn a_switchs_marks_stand_where_the_theme_says() {
    let gnome = marked(Preset::Adwaita);
    for (rtl, theme) in both_ways(&gnome) {
        let size = light(&theme).switch.track(S::NONE).min_size;
        assert_eq!(size, [Some(46.0), Some(26.0)], "the premise");
        let (line, ring) = match rtl {
            false => ([12.0, 7.0, 2.0, 12.0], [28.0, 8.0, 10.0, 10.0]),
            true => ([32.0, 7.0, 2.0, 12.0], [8.0, 8.0, 10.0, 10.0]),
        };
        for on in [false, true] {
            let (parts, _) = shown(&theme, on, true);
            assert_eq!(place(&parts, "on_mark"), Some(rect(line)), "{rtl} {on}");
            assert_eq!(place(&parts, "off_mark"), Some(rect(ring)), "{rtl} {on}");
        }
    }
    let mac = marked(Preset::MacosTahoe);
    let height = light(&mac).switch.track(S::NONE).min_size[1].unwrap();
    let (on, _) = shown(&mac, true, true);
    let line = rect([11.0, 0.5 * (height - 8.0), 2.0, 8.0]);
    assert_eq!(place(&on, "on_mark"), Some(line));
    let (off, _) = shown(&mac, false, true);
    assert_eq!(place(&off, "on_mark"), None, "an off switch shows none");
    for name in ["on_mark", "off_mark"] {
        let (parts, _) = shown(&NtTheme::preset(Preset::MacosTahoe), true, true);
        let asked = light(&NtTheme::preset(Preset::MacosTahoe)).switch;
        assert_ne!(asked.show_state_glyphs, Some(true), "the premise");
        assert_eq!(place(&parts, name), None, "a theme that shows none");
    }
}

/// The line is a box filled in `switch.on_mark`'s fill, the ring a line of `switch.off_mark`'s
/// stroke inside its box, both over the track and under the thumb; a disabled switch's are faded
/// with it. Without the code neither is drawn.
#[test]
fn a_switchs_marks_are_painted_as_stated() -> TestResult {
    let theme = marked(Preset::Adwaita);
    let r = light(&theme);
    let (parts, shapes) = shown(&theme, true, true);
    let fill = native_theme_egui::fill_of(&r.switch.on_mark(S::CHECKED), "on_mark")
        .map_err(|e| e.home().to_string())?
        .ok_or("the line states a fill")?;
    let line = native_theme_egui::stroke_color_of(&r.switch.off_mark(S::CHECKED))
        .ok_or("the ring states a line")?;
    let at = |name: &str, drawn: &dyn Fn(&egui::epaint::RectShape) -> bool| {
        let place = parts.get(name).map(on_pixels);
        shapes.iter().position(|shape| {
            as_rect(shape).is_some_and(|shape| Some(shape.rect) == place && drawn(&shape))
        })
    };
    let bar = at("on_mark", &|s| s.fill == fill).ok_or("no line drawn")?;
    let ring = at("off_mark", &|s| s.stroke == egui::Stroke::new(2.0, line)).ok_or("no ring")?;
    let track = at("track", &|_| true).ok_or("no track drawn")?;
    let thumb = shapes
        .iter()
        .rposition(|shape| matches!(shape, egui::Shape::Circle(_)))
        .ok_or("no thumb drawn")?;
    assert!(track < bar && bar < ring && ring < thumb, "the order");

    let (parts, shapes) = shown(&theme, true, false);
    let place = parts.get("on_mark").map(on_pixels);
    let faded = shapes
        .iter()
        .filter_map(as_rect)
        .find(|shape| Some(shape.rect) == place)
        .ok_or("no line on the disabled switch")?;
    assert_ne!(faded.fill, fill, "faded with the switch");
    Ok(())
}

/// A ring `switch.container` states lies round the track, the gap and the label as one box, and
/// none round the track, from left to right and from right to left; a switch with no label is
/// ringed round its track. Without the container's read the ring is the track's.
#[test]
fn a_ring_on_a_switchs_container_goes_round_its_label_too() -> TestResult {
    const RING: (f32, egui::Color32, f32) = (3.0, egui::Color32::from_rgb(255, 0, 255), 6.0);
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(RING.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        RING.2,
        Some(Corners::uniform(8.0)),
        None,
    );
    let rule = SwitchRule::new()
        .states(S::FOCUSED)
        .container(PartPatch::new().focus(Some(Arc::new(ring))))
        .track(PartPatch::new().focus(None));
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(ThemePatch::new().switch(rule));
    for (rtl, theme) in both_ways(&theme) {
        for label in [Some("Wi-Fi"), None] {
            let add = move |ui: &mut egui::Ui| {
                // away from the window's edge, which cuts every ring
                ui.add_space(20.0);
                let on = &mut false;
                match label {
                    Some(label) => ui.add(Switch::new(on).label(label)),
                    None => ui.add(Switch::new(on)),
                }
            };
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (out, widget) = scene.at(0.0, tab_events());
            assert!(widget.has_focus(), "{label:?}");
            let parts = Parts::of(&widget).ok_or("no parts")?;
            let track = parts.get("track").ok_or("no track")?;
            let whole = parts.get("label").map_or(track, |text| track.union(text));
            let drawn = rings(&out, RING);
            let [(ring, corners)] = drawn.as_slice() else {
                return Err(format!("{label:?}, rtl {rtl}: {drawn:?}").into());
            };
            let want = whole.expand(RING.2);
            let off = (ring.min - want.min).abs() + (ring.max - want.max).abs();
            assert!(
                off.max_elem() < 2.0,
                "{label:?}, rtl {rtl}: {ring:?}, {want:?}"
            );
            assert_eq!(*corners, egui::CornerRadius::same(8), "{label:?}");
        }
    }
    Ok(())
}

/// A mark whose fill is a gradient alone, which has no one colour to paint, is not drawn and is
/// reported at its home, where the theme shows its marks, and nowhere else. Without the code it is
/// left out unsaid.
#[test]
fn a_mark_egui_cannot_fill_is_noted() {
    let home = "switch.on_mark(CHECKED).fill";
    for (shows, want) in [(true, 1), (false, 0)] {
        let patch = format!(
            "[widgets.switch]\nshow_state_glyphs = {shows}\n\n\
             [[widgets.switch.rules]]\nstates = [\"checked\"]\non_mark.fill = {{ \
             kind = \"radial_gradient\", center = [0.5, 0.5], radius = 0.5, stops = [\
             {{ offset = 0.0, color = \"#ff0000\" }}, {{ offset = 1.0, color = \"#0000ff\" }}] }}\n"
        );
        let theme = patched_theme(Preset::Adwaita, &patch);
        let notes = crate::fills_unmapped(&light(&theme));
        let named = notes.iter().filter(
            |note| matches!(note, native_theme_egui::Note::Unmapped { path, .. } if *path == home),
        );
        assert_eq!(named.count(), want, "shown {shows}");
    }
}
