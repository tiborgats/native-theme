//! E14: the segments of a theme that states the space between them, boxes of their own
//! (kirigami-addons' `SegmentedButton`, kde-more.md K18 to K34), and what a disabled control of
//! the other themes asks.

use super::motion::{Scene, near};
use super::*;

use native_theme_egui::Blend as _;
use native_theme_egui::native_theme::{Direction, GroupPosition, StyleQuery, WidgetState as S};

const THREE: [&str; 3] = ["Day", "Week", "A"];

/// One segment as a pass painted it: its line's box and the fill in it, when that was painted
/// among the pass's shapes, and its label's colour.
#[derive(Clone, Debug)]
struct Segment {
    rect: egui::Rect,
    fill: egui::Color32,
    line: egui::Stroke,
    corners: egui::CornerRadius,
    order: usize,
    label: egui::Color32,
}

/// The segments of the control answering with `response`, labelled `labels`.
fn segments(
    out: &egui::FullOutput,
    response: &egui::Response,
    labels: &[&str],
) -> Result<Vec<Segment>, String> {
    let parts = Parts::of(response).ok_or("no parts")?;
    let painted = boxes(out);
    labels
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let rect = parts
                .get(&format!("segment_{i}"))
                .ok_or(format!("no segment_{i}"))?;
            let (order, shape) = painted
                .iter()
                .enumerate()
                .find(|(_, s)| {
                    (s.rect.min - rect.min).length() < 1.0
                        && (s.rect.max - rect.max).length() < 1.0
                        && s.stroke.width > 0.0
                })
                .ok_or(format!("segment_{i} has no line at {rect:?}: {painted:#?}"))?;
            let label = painted_text(out, text)?.fallback_color;
            Ok(Segment {
                rect,
                fill: shape.fill,
                line: shape.stroke,
                corners: shape.corner_radius,
                order,
                label,
            })
        })
        .collect()
}

/// The fill and the line's colour `r` states for a segment at `query`.
fn stated(
    r: &Resolved,
    query: impl Into<StyleQuery>,
) -> Result<(egui::Color32, egui::Color32), String> {
    use native_theme_egui::{fill_of, stroke_color_of};
    let part = r.segmented_control.segment(query);
    let fill = fill_of(&part, "segment").map_err(|e| format!("{e:?}"))?;
    Ok((
        fill.ok_or("no fill")?,
        stroke_color_of(&part).ok_or("no line")?,
    ))
}

/// K19, K23, K26 to K28: each segment is a box in its own line, 6 round its label from its
/// edge, at least as wide as it is high, the next one sharing its line; the first and the last
/// are round on the control's ends alone, and no frame lies round them.
#[test]
fn kde_segments_are_boxes_that_share_a_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let (out, control) = response(&ctx, at(0.0), add);
    let all = segments(&out, &control, &THREE)?;
    for (segment, text) in all.iter().zip(THREE) {
        let label = painted_text(&out, text)?.galley.size();
        let size = segment.rect.size();
        assert!((size.y - label.y - 12.0).abs() < 0.1, "{text}: {size:?}");
        let width = (label.x + 12.0).max(size.y);
        assert!((size.x - width).abs() < 0.1, "{text}: {size:?}");
        assert_eq!(segment.line.width, 1.0, "{text}");
    }
    let [first, middle, last] = &all[..] else {
        return Err("not three segments".into());
    };
    assert_eq!(last.rect.width(), last.rect.height(), "a short one: square");
    for (a, b) in [(first, middle), (middle, last)] {
        let shared = a.rect.right() - b.rect.left();
        assert!((shared - 1.0).abs() < 0.01, "{shared}");
    }
    let rest = stated(&r, S::NONE)?;
    assert_eq!((middle.fill, middle.line.color), rest);
    let (round, square) = (6, 0);
    let corners = |nw, ne, sw, se| egui::CornerRadius { nw, ne, sw, se };
    assert_eq!(first.corners, corners(round, square, round, square));
    assert_eq!(middle.corners, corners(square, square, square, square));
    assert_eq!(last.corners, corners(square, round, square, round));
    assert_eq!(control.rect, first.rect.union(last.rect));
    assert!(
        !rects(&out)
            .iter()
            .any(|s| s.rect.width() > middle.rect.width() + last.rect.width()),
        "a frame round the segments"
    );
    Ok(())
}

/// K31: a faint layer lies one lower under each segment, none under a pressed one.
#[test]
fn a_segment_has_its_shade_but_not_pressed() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let shaded = |out: &egui::FullOutput, rect: egui::Rect| {
        flat(&out.shapes)
            .iter()
            .filter(|s| match s {
                egui::Shape::Mesh(m) => {
                    let bounds = m.calc_bounds();
                    (bounds.center().x - rect.center().x).abs() < 1.0
                        && (bounds.width() - rect.width()).abs() < 3.0
                        && bounds.bottom() > rect.bottom() + 0.5
                }
                _ => false,
            })
            .count()
    };
    let (out, control) = response(&ctx, idle(), &mut add);
    let week = segments(&out, &control, &THREE)?[1].rect;
    assert_eq!(shaded(&out, week), 1, "at rest");
    let _ = response(&ctx, pointer(week.center(), true), &mut add);
    let (out, _) = response(&ctx, idle(), &mut add);
    assert_eq!(shaded(&out, week), 0, "pressed");
    Ok(())
}

/// K21, K22, K24, K25, K30: the chosen segment is the pale grey and the hovered one the rest
/// fill, both in the blue line and above the others, the later of the two on top; every label is
/// in the one text colour.
#[test]
fn kde_chosen_and_hovered_segments_lie_on_top() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let (out, control) = response(&ctx, idle(), &mut add);
    let week = segments(&out, &control, &THREE)?[1].rect;
    let _ = response(&ctx, moved(week.center()), &mut add);
    let (out, control) = response(&ctx, idle(), &mut add);
    let all = segments(&out, &control, &THREE)?;
    let [chosen, hovered, rest] = &all[..] else {
        return Err("not three segments".into());
    };
    assert!(
        rest.order < chosen.order && chosen.order < hovered.order,
        "{all:#?}"
    );
    assert_eq!((chosen.fill, chosen.line.color), stated(&r, S::SELECTED)?);
    assert_eq!((hovered.fill, hovered.line.color), stated(&r, S::HOVER)?);
    assert_eq!((rest.fill, rest.line.color), stated(&r, S::NONE)?);
    assert_ne!(chosen.fill, rest.fill);
    assert_ne!(chosen.line.color, rest.line.color);
    assert_eq!([chosen.label, hovered.label], [rest.label; 2]);
    Ok(())
}

/// K26: from right to left the first segment is the right-most, round on the right.
#[test]
fn kde_segments_mirror_from_right_to_left() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl)));
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let (out, control) = response(&ctx, at(0.0), add);
    let all = segments(&out, &control, &THREE)?;
    let [first, middle, last] = &all[..] else {
        return Err("not three segments".into());
    };
    assert!((first.rect.left() - middle.rect.right() + 1.0).abs() < 0.01);
    assert!((middle.rect.left() - last.rect.right() + 1.0).abs() < 0.01);
    assert_eq!((first.corners.ne, first.corners.se), (6, 6));
    assert_eq!((first.corners.nw, first.corners.sw), (0, 0));
    assert_eq!((last.corners.nw, last.corners.sw), (6, 6));
    Ok(())
}

/// K24, K33: a segment a key gave the focus to has the blue line and no ring; one the program
/// gave it to keeps its resting line.
#[test]
fn a_focused_segment_has_the_blue_line_and_no_ring() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let (rest, _) = response(&ctx, idle(), &mut add);
    let _ = response(&ctx, tab(), &mut add);
    let _ = response(&ctx, tab(), &mut add);
    let _ = response(&ctx, idle(), &mut add);
    let (out, control) = response(&ctx, idle(), &mut add);
    let all = segments(&out, &control, &THREE)?;
    assert_eq!(all[1].line.color, stated(&r, S::FOCUS_VISIBLE)?.1);
    assert_eq!(all[2].line.color, stated(&r, S::NONE)?.1);
    assert_eq!(rects(&out).len(), rects(&rest).len(), "a ring");
    Ok(())
}

/// K178: while Space alone holds a segment it is pressed without being hovered: the pressed
/// fill in the focused line, no shadow.
#[test]
fn a_held_segment_is_pressed() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
    let _ = response(&ctx, idle(), &mut add);
    let _ = response(&ctx, tab(), &mut add);
    let _ = response(&ctx, tab(), &mut add);
    let mut down = pressed(egui::Key::Space);
    let (out, control) = response(&ctx, down.clone(), &mut add);
    let held = segments(&out, &control, &THREE)?;
    assert_eq!(
        (held[1].fill, held[1].line.color),
        stated(&r, S::PRESSED | S::FOCUS_VISIBLE)?
    );
    for event in &mut down.events {
        if let egui::Event::Key { pressed, .. } = event {
            *pressed = false;
        }
    }
    let (_, control) = response(&ctx, down, &mut add);
    assert!(control.changed(), "its release chooses it");
    Ok(())
}

/// K32, K223: a disabled control asks every segment and label with `DISABLED`, the chosen one
/// with `SELECTED` too, the one under the pointer with `HOVER`; nothing is faded and nothing
/// shaded.
#[test]
fn a_disabled_control_asks_every_part_with_disabled() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add_enabled(false, SegmentedControl::new(&mut 0, THREE));
    let (out, control) = response(&ctx, idle(), &mut add);
    let all = segments(&out, &control, &THREE)?;
    let off = S::DISABLED;
    for (i, state) in [off | S::SELECTED, off, off].into_iter().enumerate() {
        let shown = (all[i].fill, all[i].line.color);
        assert_eq!(shown, stated(&r, state)?, "segment {i}");
        let label = native_theme_egui::text_color_of(&r.segmented_control.label(state));
        assert_eq!(Some(all[i].label), label, "label {i}");
    }
    let _ = response(&ctx, moved(all[1].rect.center()), &mut add);
    let (out, control) = response(&ctx, idle(), &mut add);
    let hovered = &segments(&out, &control, &THREE)?[1];
    assert_eq!(hovered.line.color, stated(&r, off | S::HOVER)?.1);
    assert_ne!(hovered.line.color, all[1].line.color);
    Ok(())
}

/// The same of a control in one frame: the track, the dividers, the segments and the labels of
/// a disabled one take what a rule for `DISABLED` states.
#[test]
fn a_disabled_framed_control_asks_every_part_with_disabled() -> TestResult {
    let patch = "[widgets.segmented_control]\ndisabled_opacity = 1.0\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\"]\n\
                 track.fill = \"#101010\"\nseparator.fill = \"#202020\"\nsegment.fill = \"#303030\"\n\
                 label.color = \"#404040\"\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\", \"selected\"]\n\
                 segment.fill = \"#505050\"\nlabel.color = \"#606060\"\n";
    let ctx = installed(&patched_theme(Preset::Adwaita, patch));
    let add = |enabled| {
        move |ui: &mut egui::Ui| {
            ui.add_enabled(enabled, SegmentedControl::new(&mut 0, ["Day", "Week"]))
        }
    };
    let grey = egui::Color32::from_gray;
    let (out, control) = response(&ctx, at(0.0), add(false));
    let parts = Parts::of(&control).ok_or("no parts")?;
    let shown = |name: &str| {
        let rect = parts.get(name)?;
        let all = rects(&out);
        all.iter().find(|s| s.rect == rect).map(|s| s.fill)
    };
    let frame = rects(&out);
    let frame = frame.iter().find(|s| s.rect == control.rect);
    assert_eq!(frame.map(|s| s.fill), Some(grey(0x10)), "the track");
    assert_eq!(shown("divider_0"), Some(grey(0x20)), "the divider");
    assert_eq!(shown("segment_0"), Some(grey(0x50)), "the chosen one");
    assert_eq!(shown("segment_1"), Some(grey(0x30)), "the other");
    assert_eq!(painted_text(&out, "Day")?.fallback_color, grey(0x60));
    assert_eq!(painted_text(&out, "Week")?.fallback_color, grey(0x40));
    let (out, _) = response(&ctx, at(0.0), add(true));
    assert!(
        !rects(&out)
            .iter()
            .any(|s| [0x10, 0x20, 0x30, 0x50].map(grey).contains(&s.fill)),
        "enabled"
    );
    Ok(())
}

/// K34: the line and the fill go to the highlighted look over 100 ms and back at once; the
/// label and the place among the others change at once.
#[test]
fn a_segments_line_fades_over_its_transition() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.add(SegmentedControl::new(&mut 0, THREE))
    });
    let (out, control) = scene.at(-900.0, vec![]);
    let week = segments(&out, &control, &THREE)?[1].rect;
    let mut line = |ms, events| -> Result<egui::Color32, String> {
        let (out, control) = scene.at(ms, events);
        Ok(segments(&out, &control, &THREE)?[1].line.color)
    };
    let (rest, blue) = (stated(&r, S::NONE)?.1, stated(&r, S::HOVER)?.1);
    let enter = vec![egui::Event::PointerMoved(week.center())];
    assert_eq!(line(0.0, enter)?, rest, "the first frame");
    let half = line(50.0, vec![])?;
    // ease-out cubic at half the time: `1 - (1 - 0.5)^3`
    assert!(near(half, rest.part_way(&blue, 0.875)), "{half:?}");
    assert_eq!(line(100.0, vec![])?, blue);
    let leave = vec![egui::Event::PointerMoved(
        week.center() + egui::vec2(0.0, 90.0),
    )];
    assert_eq!(line(200.0, leave)?, rest, "the way back");
    Ok(())
}

/// Wrapped, the rows lie egui's `item_spacing.y` apart, and a segment is round by its place in
/// the whole control: the last of the first row keeps its square end.
#[test]
fn wrapped_segments_lie_a_row_spacing_apart() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_still(&theme);
    let (out, control) = response(&ctx, at(0.0), |ui| {
        ui.add(SegmentedControl::new(&mut 0, THREE))
    });
    let one_row = segments(&out, &control, &THREE)?;
    let room = one_row[1].rect.right() - one_row[0].rect.left() + 1.0;
    let mut spacing = 0.0;
    let (out, control) = response(&ctx, at(0.0), |ui| {
        ui.set_max_width(room);
        spacing = ui.spacing().item_spacing.y;
        ui.add(SegmentedControl::new(&mut 0, THREE).wrap())
    });
    let all = segments(&out, &control, &THREE)?;
    assert_eq!(all[0].rect.top(), all[1].rect.top());
    assert_eq!(all[2].rect.left(), all[0].rect.left());
    let apart = all[2].rect.top() - all[0].rect.bottom();
    assert!((apart - spacing).abs() < 0.01, "{apart}, not {spacing}");
    assert_eq!((all[1].corners.ne, all[1].corners.se), (0, 0));
    assert_eq!((all[2].corners.ne, all[2].corners.nw), (6, 0));
    Ok(())
}

/// One segment is round on every corner, and as high as the theme states at the least, and as
/// wide.
#[test]
fn one_segment_is_single_and_takes_what_is_stated() -> TestResult {
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\n\
                 segment.min_size = [1.0, 50.0]\n";
    let theme = patched_theme(Preset::KdeBreeze, patch);
    let r = light(&theme);
    let ctx = installed_still(&theme);
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["Day"]));
    let (out, control) = response(&ctx, at(0.0), add);
    let only = &segments(&out, &control, &["Day"])?[0];
    assert_eq!(only.corners, egui::CornerRadius::same(6));
    assert_eq!(only.rect.size(), egui::vec2(50.0, 50.0));
    let single = StyleQuery::new(S::SELECTED).position(GroupPosition::Single);
    assert_eq!((only.fill, only.line.color), stated(&r, single)?);
    Ok(())
}

/// Where the theme states no space between two segments the control is one frame round them
/// all; kde-breeze alone states it.
#[test]
fn other_presets_keep_one_frame() -> TestResult {
    let mut framed = 0;
    for preset in Preset::ALL {
        let theme = NtTheme::preset(*preset);
        let gap = light(&theme).segmented_control.segment_gap;
        assert_eq!(gap.is_some(), *preset == Preset::KdeBreeze, "{preset:?}");
        if gap.is_some() {
            continue;
        }
        framed += 1;
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
        let (out, control) = response(&ctx, at(0.0), add);
        let frame = rects(&out).iter().any(|s| s.rect == control.rect);
        assert!(frame, "{preset:?}: no frame round the segments");
        let parts = Parts::of(&control).ok_or("no parts")?;
        assert!(parts.get("divider_0").is_some(), "{preset:?}");
    }
    assert!(framed > 0);
    Ok(())
}

/// A segment's node is a radio button of its label in the control's radio group, checked where
/// it is the chosen one.
#[test]
fn a_kde_segment_reports_itself() {
    use egui::accesskit;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, THREE));
    let (out, control) = response(&ctx, at(0.0), add);
    let group = node(&out, control.id);
    assert_eq!(group.role(), accesskit::Role::RadioGroup);
    let update = out.platform_output.accesskit_update.as_ref().unwrap();
    let buttons: Vec<_> = group
        .children()
        .iter()
        .filter_map(|id| update.nodes.iter().find(|(n, _)| n == id))
        .map(|(_, node)| (node.role(), node.label(), node.toggled()))
        .collect();
    let button = |label, on: bool| {
        let toggled = accesskit::Toggled::from(on);
        (accesskit::Role::RadioButton, Some(label), Some(toggled))
    };
    assert_eq!(
        buttons,
        [
            button("Day", false),
            button("Week", true),
            button("A", false)
        ]
    );
}

/// A gap that would lay the segments backwards, or one past every screen, lays finite boxes
/// inside the control.
#[test]
fn a_hostile_gap_lays_finite_segments() -> TestResult {
    for gap in ["-1000000.0", "1000000000.0", "-0.0"] {
        let patch = format!("[widgets.segmented_control]\nsegment_gap = {gap}\n");
        let ctx = installed(&patched_theme(Preset::KdeBreeze, &patch));
        let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
        let (_, control) = response(&ctx, at(0.0), add);
        assert!(control.rect.is_finite(), "{gap}: {:?}", control.rect);
        let parts = Parts::of(&control).ok_or("no parts")?;
        for (name, rect) in parts.iter() {
            assert!(rect.is_finite() && !rect.is_negative(), "{gap}: {name}");
            assert!(rect.left() >= control.rect.left() - 0.01, "{gap}: {name}");
        }
    }
    Ok(())
}

/// D39, D40, K223: kde-breeze's switch lines its track and its thumb under the pointer and with
/// a keyboard focus in the colours its rules state, the chosen track's kept; a disabled one in
/// the Disabled group's, its line under the pointer too; each at once (K190).
#[test]
fn the_switch_outlines_each_state() -> TestResult {
    use native_theme_egui::stroke_color_of;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let g = crate::switch::Geometry::of(&r).ok_or("no geometry")?;
    for checked in [false, true] {
        let set = if checked { S::CHECKED } else { S::NONE };
        for (enabled, drive, state) in [
            (true, "rest", S::NONE),
            (true, "pointer", S::HOVER),
            (true, "tab", S::FOCUS_VISIBLE),
            (true, "both", S::HOVER | S::FOCUS_VISIBLE),
            (false, "rest", S::DISABLED),
            (false, "pointer", S::DISABLED | S::HOVER),
        ] {
            let what = format!("checked {checked} enabled {enabled} {drive}");
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                let mut on = checked;
                ui.add(Switch::new(&mut on).enabled(enabled))
            });
            let (_, resp) = scene.at(-900.0, vec![]);
            if ["tab", "both"].contains(&drive) {
                let _ = scene.at(-800.0, tab().events);
            }
            let over = ["pointer", "both"].contains(&drive);
            let events = over.then(|| egui::Event::PointerMoved(resp.rect.center()));
            let (out, _) = scene.at(0.0, events.into_iter().collect());
            let track = boxes(&out)
                .into_iter()
                .rev()
                .find(|s| s.rect.size() == g.track && s.stroke.width > 0.0)
                .ok_or(format!("{what}: no track line"))?;
            let thumb = circles(&out).first().copied().ok_or("no thumb")?;
            let sw = &r.switch;
            assert_eq!(
                Some(track.stroke.color),
                stroke_color_of(&sw.track(state | set)),
                "{what}: the track"
            );
            assert_eq!(
                Some(thumb.stroke.color),
                stroke_color_of(&sw.thumb(state | set)),
                "{what}: the thumb"
            );
        }
    }
    Ok(())
}
