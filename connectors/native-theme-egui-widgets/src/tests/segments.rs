//! E14: the segments of a theme that states the space between them, boxes of their own
//! (kirigami-addons' `SegmentedButton`, kde-more.md K18 to K34), and what a disabled control of
//! the other themes asks.

use super::motion::{Scene, near};
use super::*;

use native_theme_egui::Blend as _;
use native_theme_egui::native_theme::{
    ButtonInteraction, Direction, GroupPosition, StyleQuery, WidgetState as S,
};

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

/// The shadows of a pass under a segment at `rect`.
fn shaded(out: &egui::FullOutput, rect: egui::Rect) -> usize {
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
}

/// K31: a faint layer lies one lower under each segment, none under a pressed one.
#[test]
fn a_segment_has_its_shade_but_not_pressed() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_still(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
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

/// The line two neighbours share belongs to the later one, whichever way they run: the pointer
/// on it hovers that one alone, and a click there chooses it.
#[test]
fn the_shared_line_is_the_later_segments() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&theme, |ctx| {
            ctx.with_direction(direction)
                .with_motion(native_theme_egui::native_theme::MotionPreference::Reduced)
        }));
        let mut chosen = 2;
        let mut add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut chosen, THREE));
        let (out, control) = response(&ctx, idle(), &mut add);
        let all = segments(&out, &control, &THREE)?;
        let shared = all[0].rect.intersect(all[1].rect);
        assert!(
            (shared.width() - 1.0).abs() < 0.01,
            "{direction:?}: {shared:?}"
        );
        let _ = response(&ctx, moved(shared.center()), &mut add);
        let (out, control) = response(&ctx, idle(), &mut add);
        let all = segments(&out, &control, &THREE)?;
        let lines = [all[0].line.color, all[1].line.color];
        let want = [stated(&r, S::NONE)?.1, stated(&r, S::HOVER)?.1];
        assert_eq!(lines, want, "{direction:?}");
        let _ = response(&ctx, pointer(shared.center(), true), &mut add);
        let _ = response(&ctx, pointer(shared.center(), false), &mut add);
        assert_eq!(chosen, 1, "{direction:?}");
    }
    Ok(())
}

/// `rect` in the mirror in the middle of `about`, and `corners` in it.
fn mirrored(
    about: egui::Rect,
    rect: egui::Rect,
    corners: egui::CornerRadius,
) -> (egui::Rect, egui::CornerRadius) {
    let across = |x: f32| about.left() + about.right() - x;
    let egui::CornerRadius { nw, ne, sw, se } = corners;
    (
        egui::Rect::from_x_y_ranges(across(rect.right())..=across(rect.left()), rect.y_range()),
        egui::CornerRadius {
            nw: ne,
            ne: nw,
            sw: se,
            se: sw,
        },
    )
}

/// In one frame too, wrapped or not, the control from right to left is the mirror image of the
/// one from left to right, in the same place: the segments from the right, the corners, the
/// dividers and the lines round shorter rows; also in a `Ui` egui lays from the right itself.
#[test]
fn framed_segments_mirror_from_right_to_left() -> TestResult {
    let labels = ["Monday", "Tuesday", "Wed", "Thu"];
    let mut framed = 0;
    for preset in Preset::ALL {
        let theme = NtTheme::preset(*preset);
        if light(&theme).segmented_control.segment_gap.is_some() {
            continue;
        }
        framed += 1;
        let shown = |direction, width: Option<f32>, from_right: bool| {
            let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(direction)));
            let add = |ui: &mut egui::Ui| {
                let layout = if from_right {
                    egui::Layout::top_down(egui::Align::Max)
                } else {
                    *ui.layout()
                };
                let control = |ui: &mut egui::Ui, chosen: &mut usize| match width {
                    Some(width) => {
                        ui.set_max_width(width);
                        ui.add(SegmentedControl::new(chosen, labels).wrap())
                    }
                    None => ui.add(SegmentedControl::new(chosen, labels)),
                };
                ui.with_layout(layout, |ui| control(ui, &mut 1)).inner
            };
            let _ = response(&ctx, at(0.0), add);
            response(&ctx, at(0.1), add)
        };
        let (_, one_row) = shown(Direction::Ltr, None, false);
        let parts = Parts::of(&one_row).ok_or("no parts")?;
        let third = parts.get("segment_2").ok_or("no segment_2")?;
        let narrow = third.center().x - one_row.rect.left();
        for width in [None, Some(narrow)] {
            let what = format!("{preset:?} {width:?}");
            let (ltr, from_left) = shown(Direction::Ltr, width, false);
            for laid_from_right in [false, true] {
                let what = format!("{what} {laid_from_right}");
                let (rtl, control) = shown(Direction::Rtl, width, laid_from_right);
                assert_eq!(control.rect.size(), from_left.rect.size(), "{what}");
                let moved = control.rect.min - from_left.rect.min;
                if !laid_from_right {
                    assert_eq!(moved, egui::Vec2::ZERO, "{what}");
                }
                let same = |(a, ca): (egui::Rect, egui::CornerRadius),
                            (b, cb): (egui::Rect, egui::CornerRadius)| {
                    (a.min - b.min).length() < 0.1 && (a.max - b.max).length() < 0.1 && ca == cb
                };
                let zero = egui::CornerRadius::ZERO;
                let parts = Parts::of(&control).ok_or("no parts")?;
                let expected = Parts::of(&from_left).ok_or("no parts")?;
                assert_eq!(parts.iter().count(), expected.iter().count(), "{what}");
                for (name, rect) in expected.iter() {
                    let there = parts.get(name).ok_or(format!("{what}: no {name}"))?;
                    let image = mirrored(control.rect, rect.translate(moved), zero);
                    assert!(
                        same((there, zero), image),
                        "{what} {name}: {there:?}, not {image:?}"
                    );
                }
                let painted = rects(&rtl);
                assert_eq!(painted.len(), rects(&ltr).len(), "{what}");
                for shape in rects(&ltr) {
                    let rect = shape.rect.translate(moved);
                    let image = mirrored(control.rect, rect, shape.corner_radius);
                    assert!(
                        painted
                            .iter()
                            .any(|s| s.fill == shape.fill
                                && same((s.rect, s.corner_radius), image)),
                        "{what}: no {image:?} in {painted:#?}"
                    );
                }
                let first = parts.get("segment_0").ok_or("no segment_0")?;
                let text = painted_text(&rtl, "Monday")?;
                let letters = text.galley.rect.translate(text.pos.to_vec2());
                assert!(
                    (letters.center().x - first.center().x).abs() < 1.0,
                    "{what}"
                );
            }
        }
    }
    assert!(framed > 0);
    Ok(())
}

/// From right to left the keys go through the segments by their index, boxes and one frame
/// alike: Tab's first is the right-most, and Space chooses it.
#[test]
fn the_first_focus_stop_is_the_right_most_from_right_to_left() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let theme = NtTheme::preset(preset);
        let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl)));
        let mut selected = 2;
        let mut focused = None;
        let mut add = |ui: &mut egui::Ui| {
            let control = ui.add(SegmentedControl::new(&mut selected, THREE));
            let id = ui.ctx().memory(|m| m.focused());
            focused = id.and_then(|id| ui.ctx().read_response(id));
            control
        };
        let _ = response(&ctx, idle(), &mut add);
        let _ = response(&ctx, tab(), &mut add);
        let _ = response(&ctx, idle(), &mut add);
        let mut down = pressed(egui::Key::Space);
        let (_, at_press) = response(&ctx, down.clone(), &mut add);
        for event in &mut down.events {
            if let egui::Event::Key { pressed, .. } = event {
                *pressed = false;
            }
        }
        let (_, control) = response(&ctx, down, &mut add);
        // at the release under kde-breeze's `button.interaction`, at the press under adwaita's
        let qt = light(&theme).button.interaction == Some(ButtonInteraction::QAbstractButton);
        assert_eq!(
            [at_press.changed(), control.changed()],
            [!qt, qt],
            "{preset:?}"
        );
        let focused = focused.ok_or(format!("{preset:?}: no focus"))?;
        let parts = Parts::of(&control).ok_or("no parts")?;
        assert_eq!(parts.get("segment_0"), Some(focused.rect), "{preset:?}");
        for (name, rect) in parts.iter() {
            assert!(
                focused.rect.right() >= rect.right(),
                "{preset:?}: {name} lies right of the first"
            );
        }
        assert_eq!(selected, 0, "{preset:?}");
    }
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
    let week = ctx.memory(|m| m.focused()).ok_or("no focus")?;
    // the same control in a window no key was pressed in
    let ctx = installed_still(&theme);
    let _ = response(&ctx, idle(), &mut add);
    ctx.memory_mut(|m| m.request_focus(week));
    let _ = response(&ctx, idle(), &mut add);
    let (out, control) = response(&ctx, idle(), &mut add);
    assert_eq!(ctx.memory(|m| m.focused()), Some(week), "the premise");
    let all = segments(&out, &control, &THREE)?;
    assert_eq!(all[1].line.color, stated(&r, S::NONE)?.1, "by the program");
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
    let shades = [1, 2].map(|i| shaded(&out, held[i].rect));
    assert_eq!(shades, [0, 1], "the held one's and the one's at rest");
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
/// a disabled one take what a rule for `DISABLED` states. Material-3's is one frame.
#[test]
fn a_disabled_framed_control_asks_every_part_with_disabled() -> TestResult {
    let patch = "[widgets.segmented_control]\ndisabled_opacity = 1.0\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\"]\n\
                 track.fill = \"#101010\"\nseparator.fill = \"#202020\"\nsegment.fill = \"#303030\"\n\
                 label.color = \"#404040\"\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\", \"selected\"]\n\
                 segment.fill = \"#505050\"\nlabel.color = \"#606060\"\n";
    let ctx = installed(&patched_theme(Preset::Material3, patch));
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

/// A disabled control in one frame draws the fills and the labels a rule for `DISABLED` states as
/// stated, selected and not, and fades a label without a colour of its own over its segment: each
/// part is dimmed once.
#[test]
fn a_disabled_framed_control_fades_no_colour_of_its_own() -> TestResult {
    let fills = "[widgets.segmented_control]\ndisabled_opacity = 0.5\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\"]\n\
                 track.fill = \"#101010\"\nsegment.fill = \"#c0303080\"\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\", \"selected\"]\n\
                 segment.fill = \"#3030c080\"\n";
    let labels = "[[widgets.segmented_control.rules]]\nstates = [\"disabled\"]\n\
                  label.color = \"#40c04080\"\n\
                  [[widgets.segmented_control.rules]]\nstates = [\"disabled\", \"selected\"]\n\
                  label.color = \"#c0c04080\"\n";
    for (patch, stated) in [(fills.to_owned(), false), ([fills, labels].concat(), true)] {
        let theme = patched_theme(Preset::Material3, &patch);
        let r = light(&theme);
        let ctx = installed(&theme);
        let (out, control) = response(&ctx, at(0.0), |ui| {
            ui.add_enabled(false, SegmentedControl::new(&mut 0, ["Day", "Week"]))
        });
        let parts = Parts::of(&control).ok_or("no parts")?;
        let track = egui::Color32::from_gray(0x10);
        let off = S::DISABLED;
        for (i, (text, state)) in [("Day", off | S::SELECTED), ("Week", off)]
            .into_iter()
            .enumerate()
        {
            let part = r.segmented_control.segment(state);
            let segment = native_theme_egui::fill_of(&part, "segment")
                .map_err(|e| format!("{e:?}"))?
                .ok_or("no fill")?;
            let label = native_theme_egui::text_color_of(&r.segmented_control.label(state))
                .ok_or("no label colour")?;
            let rect = parts
                .get(&format!("segment_{i}"))
                .ok_or("no such segment")?;
            let shown = rects(&out)
                .into_iter()
                .find(|s| s.rect == rect)
                .map(|s| s.fill);
            assert_eq!(shown, Some(segment), "{text}'s fill");
            let under = track.blend(segment);
            let want = match stated {
                true => label,
                false => crate::fade::faded(under, under.blend(label), 0.5),
            };
            let letters = painted_text(&out, text)?.fallback_color;
            assert_eq!(letters, want, "{text}'s label, stated: {stated}");
        }
    }
    Ok(())
}

/// A disabled control whose segments have a line each fades by its opacity the track and the
/// segments a theme states no disabled colour for, and no label it states one for.
#[test]
fn a_disabled_control_of_boxes_fades_no_label_of_its_own() -> TestResult {
    let patch = "[widgets.segmented_control]\ndisabled_opacity = 0.5\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\"]\n\
                 label.color = \"#40c040\"\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"disabled\", \"selected\"]\n\
                 label.color = \"#c0c040\"\n";
    let theme = patched_theme(Preset::KdeBreeze, patch);
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add_enabled(false, SegmentedControl::new(&mut 0, THREE))
    });
    let (chosen, other) = ([0xc0, 0xc0, 0x40], [0x40, 0xc0, 0x40]);
    for (text, [r, g, b]) in THREE.into_iter().zip([chosen, other, other]) {
        let letters = painted_text(&out, text)?.fallback_color;
        assert_eq!(letters, egui::Color32::from_rgb(r, g, b), "{text}'s label");
    }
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

/// kde-breeze states `segmented_control.wraps` `false` (K829): an application's
/// [`SegmentedControl::wrap`] keeps its segments in one row there, past a `Ui` too narrow for
/// them.
#[test]
fn a_theme_that_never_wraps_keeps_one_row() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&theme).segmented_control.wraps,
        Some(false),
        "the premise"
    );
    let ctx = installed_still(&theme);
    let (out, control) = response(&ctx, at(0.0), |ui| {
        ui.add(SegmentedControl::new(&mut 0, THREE))
    });
    let one_row = segments(&out, &control, &THREE)?;
    let room = one_row[1].rect.right() - one_row[0].rect.left() + 1.0;
    let (out, control) = response(&ctx, at(0.0), |ui| {
        ui.set_max_width(room);
        ui.add(SegmentedControl::new(&mut 0, THREE).wrap())
    });
    let all = segments(&out, &control, &THREE)?;
    assert_eq!(all[2].rect.top(), all[0].rect.top(), "one row");
    Ok(())
}

/// Wrapped where the theme states wrapping (kde-breeze patched to `wraps = true`), the rows lie
/// egui's `item_spacing.y` apart, and a segment is round by its place in the whole control: the
/// last of the first row keeps its square end.
#[test]
fn wrapped_segments_lie_a_row_spacing_apart() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.segmented_control]\nwraps = true\n",
    );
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
    // from right to left the rows are its mirror image: each from the right, in their order
    let ctx = installed_atlas(&atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl)));
    let (out, rtl) = response(&ctx, at(0.0), |ui| {
        ui.set_max_width(room);
        ui.add(SegmentedControl::new(&mut 0, THREE).wrap())
    });
    assert_eq!(rtl.rect, control.rect);
    let rtl = segments(&out, &rtl, &THREE)?;
    for (i, (from_left, from_right)) in all.iter().zip(&rtl).enumerate() {
        let (rect, corners) = mirrored(control.rect, from_left.rect, from_left.corners);
        let there = from_right.rect;
        assert!(
            (there.min - rect.min).length() < 0.1 && (there.max - rect.max).length() < 0.1,
            "segment {i}: {there:?}, not {rect:?}"
        );
        assert_eq!(from_right.corners, corners, "segment {i}");
    }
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

/// Where the theme states no space between two segments, or not each one's padding all round, as
/// macOS' presets, whose space is 0 (macos.md E30), the control is one frame round them all with
/// the theme's line between two that are not chosen. Were the line left out wherever a space is
/// stated, macOS' would have none.
#[test]
fn other_presets_keep_one_frame() -> TestResult {
    let (mut framed, mut spaced) = (0, 0);
    for preset in Preset::ALL {
        let theme = NtTheme::preset(*preset);
        let r = light(&theme);
        let sc = &r.segmented_control;
        let sides = native_theme_egui::padding_of(&sc.segment(S::NONE));
        let boxed = sc.segment_gap.is_some() && sides.iter().all(Option::is_some);
        let stated = crate::segmented_control::boxes::stated(&r);
        assert_eq!(stated, boxed, "{preset:?}");
        if boxed {
            continue;
        }
        framed += 1;
        spaced += i32::from(sc.segment_gap.is_some());
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, THREE));
        let (out, control) = response(&ctx, at(0.0), add);
        let whole = on_pixels(control.rect);
        let frame = rects(&out).iter().any(|s| on_pixels(s.rect) == whole);
        assert!(frame, "{preset:?}: no frame round the segments");
        let parts = Parts::of(&control).ok_or("no parts")?;
        assert!(parts.get("divider_0").is_some(), "{preset:?}");
        let (second, third) = (parts.get("segment_1"), parts.get("segment_2"));
        let (second, third) = second.zip(third).ok_or("no third segment")?;
        if let Some(gap) = sc.segment_gap {
            let apart = third.left() - second.right();
            assert!((apart - gap).abs() < 0.1, "{preset:?}: {apart} apart");
        }
        let middle = 0.5 * (second.right() + third.left());
        let line = rects(&out).into_iter().any(|s| {
            s.fill != egui::Color32::TRANSPARENT
                && (s.rect.width() - sc.separator_width).abs() < 0.1
                && (s.rect.center().x - middle).abs() < 0.6
        });
        assert!(line, "{preset:?}: no line at {middle}");
    }
    assert!(framed > spaced && spaced > 0, "{framed}, {spaced}");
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

/// A stated least width (`segmented_control.segment(NONE).min_size[0]`) widens each box to it,
/// the least height kept as kde-breeze states it.
#[test]
fn a_stated_least_width_widens_each_box() -> TestResult {
    let height = light(&NtTheme::preset(Preset::KdeBreeze))
        .segmented_control
        .segment(S::NONE)
        .min_size[1]
        .ok_or("kde-breeze states a least height")?;
    let patch = format!(
        "[[widgets.segmented_control.rules]]\nstates = []\n\
         segment.min_size = [120, {height}]\n"
    );
    let theme = patched_theme(Preset::KdeBreeze, &patch);
    let part = light(&theme).segmented_control.segment(S::NONE);
    assert_eq!(part.min_size, [Some(120.0), Some(height)]);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["Day", "Week"]));
    let (out, control) = response(&ctx, at(0.0), add);
    for segment in segments(&out, &control, &["Day", "Week"])? {
        assert!(segment.rect.width() >= 120.0 - 0.01, "{:?}", segment.rect);
        assert!(segment.rect.height() >= height - 0.01, "{:?}", segment.rect);
    }
    Ok(())
}

/// Under a theme that states a gap and the paddings but no line for its segments (each preset
/// but kde-breeze, the gap and the paddings patched in), the segments are boxes all the same,
/// each as high as its text and padding, or its least height where that is more, and as wide as
/// its text and padding: no room is taken for the unstated line. (Every preset states a least
/// height, so an unstated one cannot be built from a preset.)
#[test]
fn a_box_without_a_stated_line_takes_no_room_for_it() -> TestResult {
    let mut seen = 0;
    for preset in Preset::ALL {
        let theme = patched_theme(
            *preset,
            "[widgets.segmented_control]\nsegment_gap = 4.0\n\
             [[widgets.segmented_control.rules]]\nstates = []\n\
             segment.padding = { top = 3.0, right = 6.0, bottom = 5.0, left = 6.0 }\n",
        );
        let r = light(&theme);
        let part = r.segmented_control.segment(S::NONE);
        if part
            .stated
            .contains(native_theme_egui::native_theme::PartStated::STROKE)
        {
            continue;
        }
        assert!(
            crate::segmented_control::boxes::stated(&r),
            "{preset:?}: boxes without a stated line"
        );
        seen += 1;
        let least = part.min_size[1].ok_or("a least height")?;
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["Week"]));
        let (out, control) = response(&ctx, at(0.0), add);
        let parts = Parts::of(&control).ok_or("no parts")?;
        let rect = parts.get("segment_0").ok_or("no segment")?;
        let text = painted_text(&out, "Week")?.galley.size();
        let high = (text.y + 3.0 + 5.0).max(least);
        assert!(
            (rect.height() - high).abs() < 0.51,
            "{preset:?}: {rect:?} against {high}"
        );
        if part.min_size[0].is_none() && r.segmented_control.segment_at_least_square != Some(true) {
            let wide = text.x + 6.0 + 6.0;
            assert!(
                (rect.width() - wide).abs() < 0.51,
                "{preset:?}: {rect:?} against {wide}"
            );
        }
    }
    assert!(seen > 0, "a preset that states no segment line");
    Ok(())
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
