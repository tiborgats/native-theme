//! Where a handle runs between the ends of its view, and that egui takes it there.

use super::across::{along, ends_of, on_handle, patched, run_of};
use super::*;

/// A groove 3 and 5 inside the ends of an upright bar, 7 and 11 inside those of a flat one.
const GROOVE: &str = "[[widgets.scrollbar.rules]]\norientation = \"vertical\"\n\
    track.margin = { top = 3.0, right = 0.0, bottom = 5.0, left = 0.0 }\n\
    [[widgets.scrollbar.rules]]\norientation = \"horizontal\"\n\
    track.margin = { top = 0.0, right = 11.0, bottom = 0.0, left = 7.0 }\n";

/// That groove with room in it the handle does not enter, 12 and 10, 9 and 14, and a handle drawn
/// 3 and 4, 2 and 6 inside its own ends.
const ROOM: &str = "[[widgets.scrollbar.rules]]\norientation = \"vertical\"\n\
    track.margin = { top = 3.0, right = 0.0, bottom = 5.0, left = 0.0 }\n\
    track.padding = { top = 12.0, right = 0.0, bottom = 10.0, left = 0.0 }\n\
    thumb.margin = { top = 3.0, right = 3.0, bottom = 4.0, left = 3.0 }\n\
    [[widgets.scrollbar.rules]]\norientation = \"horizontal\"\n\
    track.margin = { top = 0.0, right = 11.0, bottom = 0.0, left = 7.0 }\n\
    track.padding = { top = 0.0, right = 14.0, bottom = 0.0, left = 9.0 }\n\
    thumb.margin = { top = 3.0, right = 6.0, bottom = 3.0, left = 2.0 }\n";

/// What a pass showed of an area in the theme's bars.
struct Frame {
    shapes: Vec<egui::epaint::ClippedShape>,
    offset: egui::Vec2,
    /// Whether it asks for the next pass.
    repaint: bool,
}

/// A pass of `ctx` `ms` milliseconds in, after `events`, that shows `content` in `area` in `rect`.
fn frame(
    ctx: &Context,
    (ms, events): (f64, Vec<Event>),
    (area, rect): (ScrollArea, Rect),
    content: egui::Vec2,
) -> Frame {
    let input = egui::RawInput {
        time: Some(2.0 + ms / 1000.0),
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
        events,
        focused: true,
        ..Default::default()
    };
    let mut offset = egui::Vec2::ZERO;
    let mut out = ctx.run_ui(input, |ui| {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            let shown = ui.native_scroll(area.clone(), true, |ui| {
                ui.allocate_space(content);
            });
            offset = shown.state.unclamped_offset();
        });
    });
    out.textures_delta.clear();
    Frame {
        shapes: out.shapes,
        offset,
        repaint: out
            .viewport_output
            .values()
            .any(|viewport| viewport.repaint_delay.is_zero()),
    }
}

/// The point of a bar `from_edge` from the view's edge and `along` from its start.
fn on((horizontal, from_edge): (bool, f32), along: f32) -> Pos2 {
    if horizontal {
        pos2(VIEW.left() + along, VIEW.bottom() - from_edge)
    } else {
        pos2(VIEW.right() - from_edge, VIEW.top() + along)
    }
}

fn both() -> ScrollArea {
    ScrollArea::both().auto_shrink(false)
}

/// A press on the handle's first point and on its last, its undrawn room with it, at the start of
/// its way and at the end, takes it where it is, and it goes with the pointer: the view moves by
/// as much of its way as the pointer does of the handle's. So beside the content and over it, in
/// both directions, under a groove shorter than the view, one with room in it, and one as long,
/// for a handle as long as the share of the view and one at its least length. Without the code
/// egui runs the handle from one end of the view to the other, and a press past the end of its
/// own brings its middle there.
#[test]
fn a_press_on_a_handles_ends_takes_it_where_it_is() {
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::MacosTahoe] {
        for patch in ["", GROOVE, ROOM] {
            for (horizontal, length) in [(false, 600.0), (true, 600.0), (false, 10_000.0)] {
                let mut r = patched(preset, patch, Direction::Ltr);
                r.scrollbar.reveal = None;
                let content = if horizontal {
                    vec2(length, 100.0)
                } else {
                    vec2(100.0, length)
                };
                let (start, end) = run_of(&r, horizontal);
                let [_, _, own] = ends_of(&r, horizontal);
                let run = end - start;
                let long = (run * 200.0 / length).max(r.scrollbar.min_thumb_length);
                let way = length - 200.0;
                let bar = (horizontal, on_handle(&r));
                for (at_the_end, point) in [
                    (false, start + 0.5),
                    (false, start + long - 0.5),
                    (true, end - long + 0.5),
                    (true, end - 0.5),
                ] {
                    let what = format!("{preset:?}, {horizontal}, {length}, {patch}: {point}");
                    let ctx = installed(&r);
                    let pass = |ms: f64, events: Vec<Event>| {
                        frame(&ctx, (ms, events), (both(), VIEW), content)
                    };
                    let gone = |frame: &Frame| {
                        if horizontal {
                            frame.offset.x
                        } else {
                            frame.offset.y
                        }
                    };
                    for n in 0..10 {
                        pass(100.0 * f64::from(n), to(on(bar, 100.0)));
                    }
                    let last = on(bar, end - 1.0);
                    if at_the_end {
                        pass(1000.0, to(last));
                        pass(1010.0, button(last, true));
                        pass(1020.0, button(last, false));
                    }
                    let taken = on(bar, point);
                    for n in 0..10 {
                        pass(1100.0 + 100.0 * f64::from(n), to(taken));
                    }
                    let from = pass(2200.0, vec![]);
                    let stood = if at_the_end { way } else { 0.0 };
                    assert!((gone(&from) - stood).abs() < 0.1, "{what}: the premise");
                    let [_, rest] = along(&from.shapes, horizontal);
                    let first = if at_the_end { end - long } else { start };
                    assert!((rest.0 - first - own.0).abs() <= 0.51, "{what}: {rest:?}");
                    let drawn_to = first + long - own.1;
                    assert!((rest.1 - drawn_to).abs() <= 0.51, "{what}: {rest:?}");

                    pass(2300.0, button(taken, true));
                    let held = pass(2310.0, vec![]);
                    let moved = gone(&held) - stood;
                    assert!(moved.abs() < 0.01 * way, "{what}: {moved} at the press");
                    let by = if at_the_end { -20.0 } else { 20.0 };
                    pass(2320.0, to(on(bar, point + by)));
                    let dragged = pass(2330.0, vec![]);
                    let moved = gone(&dragged) - stood;
                    let want = by * way / (run - long);
                    assert!((moved - want).abs() < 0.01 * way, "{what}: {moved}, {want}");
                    let [_, then] = along(&dragged.shapes, horizontal);
                    assert!((then.0 - rest.0 - by).abs() <= 1.01, "{what}: {then:?}");
                }
            }
        }
    }
}

/// The bar is drawn between the theme's ends in the first pass, in which egui ran it along the
/// whole view, and in the one the view has another size in; each of them asks for the next pass
/// and none after it does. Without the code for it the picture of such a pass stands, or every
/// pass asks for another.
#[test]
fn a_first_pass_and_a_resized_one_are_drawn_right_and_ask_for_one_more() {
    for patch in [GROOVE, ROOM] {
        let r = patched(Preset::KdeBreeze, patch, Direction::Ltr);
        let ctx = installed(&r);
        let content = vec2(100.0, 600.0);
        let [groove, room, own] = ends_of(&r, false);
        // egui shows a bar that comes over its own animation, none in this pass
        let whole = Rect::from_min_size(VIEW.min, vec2(200.0, 200.0));
        frame(&ctx, (0.0, vec![]), (both(), whole), content);
        let mut ms = 0.0;
        for height in [200.0, 150.0, 180.0] {
            let rect = Rect::from_min_size(VIEW.min, vec2(200.0, height));
            for n in 0..6 {
                ms += 500.0;
                let shown = frame(&ctx, (ms, vec![]), (both(), rect), content);
                let what = format!("{patch}, {height}, pass {n}");
                let [drawn, handle] = along(&shown.shapes, false);
                let run = height - groove.0 - groove.1 - room.0 - room.1;
                let long = (run * height / 600.0).max(r.scrollbar.min_thumb_length);
                let first = groove.0 + room.0;
                for (at, want) in [
                    (drawn.0, groove.0),
                    (drawn.1, height - groove.1),
                    (handle.0, first + own.0),
                    (handle.1, first + long - own.1),
                ] {
                    assert!((at - want).abs() <= 0.51, "{what}: {drawn:?}, {handle:?}");
                }
                match n {
                    0 => assert!(shown.repaint, "{what}: egui's range is another"),
                    1..3 => {}
                    _ => assert!(!shown.repaint, "{what}: nothing changes"),
                }
            }
        }
    }
}

/// An area the application gave a rectangle for its bars keeps that one, the groove ending inside
/// its ends. Without the check the bar is as long as the view.
#[test]
fn an_areas_own_rectangle_for_its_bars_stays() {
    let r = patched(Preset::KdeBreeze, GROOVE, Direction::Ltr);
    let ctx = installed(&r);
    let own = Rect::from_min_max(pos2(20.0, 60.0), VIEW.max);
    for n in 0..8 {
        let area = both().scroll_bar_rect(own);
        let at = (500.0 * f64::from(n), vec![]);
        let shown = frame(&ctx, at, (area, VIEW), vec2(100.0, 600.0));
        if n == 0 {
            // the bar only begins to come
            continue;
        }
        let [groove, _] = along(&shown.shapes, false);
        let want = (40.0 + 3.0, 200.0 - 5.0);
        let off = (groove.0 - want.0).abs() + (groove.1 - want.1).abs();
        assert!(off < 0.02, "pass {n}: {groove:?}");
    }
}

/// A press in the room of the groove the handle does not enter is one on the bar and moves
/// nothing. Without the code it goes to what lies under a bar over the content.
#[test]
fn the_grooves_own_room_takes_the_press() {
    for preset in [Preset::KdeBreeze, Preset::Windows11] {
        let mut r = patched(preset, ROOM, Direction::Ltr);
        r.scrollbar.reveal = None;
        let ctx = installed(&r);
        let under = std::cell::Cell::new(false);
        let pass = |ms: f64, events: Vec<Event>| {
            let input = egui::RawInput {
                time: Some(2.0 + ms / 1000.0),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
                events,
                focused: true,
                ..Default::default()
            };
            let mut got = (egui::Vec2::ZERO, false);
            let mut out = ctx.run_ui(input, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(VIEW), |ui| {
                    let shown = ui.native_scroll(both(), true, |ui| {
                        let size = vec2(ui.available_width(), 600.0);
                        let row = ui.allocate_response(size, egui::Sense::click());
                        under.set(under.get() || row.is_pointer_button_down_on());
                    });
                    got = (shown.state.unclamped_offset(), bar_pressed(ui, shown.id));
                });
            });
            out.textures_delta.clear();
            got
        };
        // 3 of margin and 12 of room above, 10 and 5 below
        for (at, start) in [(8.0, 0.0), (190.0, 2000.0)] {
            let at = on((false, 2.0), at);
            for n in 0..10 {
                pass(start + 100.0 * f64::from(n), to(at));
            }
            let (_, pressed) = pass(start + 1000.0, button(at, true));
            assert!(pressed, "{preset:?}, {at:?}: on the bar");
            let (offset, _) = pass(start + 1010.0, vec![]);
            assert_eq!(offset, egui::Vec2::ZERO, "{preset:?}, {at:?}");
            pass(start + 1020.0, button(at, false));
            assert!(!under.get(), "{preset:?}, {at:?}: the content's");
            pass(start + 1030.0, to(AWAY));
        }
    }
}

/// A handle as long as what it runs in leaves the view where it is, pressed and dragged, and is
/// drawn no longer than that. Without the code egui takes the offset to 0, or backwards.
#[test]
fn a_handle_with_no_way_to_go_leaves_the_offset() {
    for (preset, patch) in [
        (Preset::KdeBreeze, ""),
        (Preset::KdeBreeze, ROOM),
        (Preset::Windows11, ROOM),
    ] {
        let mut r = patched(preset, patch, Direction::Ltr);
        r.scrollbar.reveal = None;
        let least = r.scrollbar.min_thumb_length;
        let [groove, room, _] = ends_of(&r, false);
        let start = groove.0 + room.0;
        for run in [0.8 * least, least] {
            let ctx = installed(&r);
            let height = start + run + room.1 + groove.1;
            let what = format!("{preset:?}, {patch}, {height}");
            let rect = Rect::from_min_size(VIEW.min, vec2(200.0, height));
            let id = height.to_bits();
            let pass = |ms: f64, events: Vec<Event>| {
                let area = ScrollArea::vertical()
                    .id_salt(id)
                    .min_scrolled_height(0.0)
                    .max_height(height)
                    .auto_shrink(false);
                frame(&ctx, (ms, events), (area, rect), vec2(100.0, 600.0))
            };
            let over = rect.left_center() + vec2(20.0, 0.0);
            pass(0.0, to(over));
            pass(10.0, vec![]);
            let notch = Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -40.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            };
            pass(20.0, vec![notch]);
            for n in 0..40 {
                pass(40.0 + 16.0 * f64::from(n), vec![]);
            }
            let on_it = pos2(rect.right() - on_handle(&r), rect.center().y);
            for n in 0..10 {
                pass(1000.0 + 100.0 * f64::from(n), to(on_it));
            }
            let stood = pass(2000.0, vec![]);
            assert!(stood.offset.y > 30.0, "{what}: the premise");
            let [_, handle] = along(&stood.shapes, false);
            assert!(
                handle.0 > start - 0.51 && handle.1 < start + run + 0.51,
                "{what}: {handle:?}"
            );
            pass(2010.0, button(on_it, true));
            for (ms, by) in [(2020.0, 0.0), (2030.0, 5.0), (2040.0, -5.0), (2050.0, 40.0)] {
                let held = pass(ms, to(on_it + vec2(0.0, by)));
                assert_eq!(held.offset, stood.offset, "{what}: {by}");
            }
            pass(2100.0, button(on_it + vec2(0.0, 40.0), false));
            let then = pass(2110.0, to(AWAY));
            assert_eq!(then.offset, stood.offset, "{what}: let go");
        }
    }
}
