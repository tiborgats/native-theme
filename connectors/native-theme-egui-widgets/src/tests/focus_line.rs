//! The focus as a line under a label (`FocusKind::Underline`): the expander's (kde-more.md
//! K201), the check box's and the radio button's (K205).

use super::motion::{Scene, enter, near, press};
use super::*;

use crate::check_box::CheckBox;
use native_theme_egui::native_theme::{PartStyle, WidgetState as S};

mod motion;

/// The focus line's colour `part` states.
fn colour_of(part: &PartStyle) -> Result<egui::Color32, &'static str> {
    let line = native_theme_egui::focus_underline_of(part).ok_or("a focus line")?;
    Ok(line.color)
}

/// The rectangles of `out` as high as a focus line, 1 px or less, filled with a colour of
/// `colour`'s channels at any opacity.
fn lines(out: &egui::FullOutput, colour: egui::Color32) -> Vec<(egui::Rect, egui::Color32)> {
    let drawn = |s: &egui::epaint::RectShape| {
        let a = s.fill.a();
        a > 0
            && s.rect.height() <= 1.0
            && near(
                s.fill,
                colour.gamma_multiply(f32::from(a) / f32::from(u8::MAX)),
            )
    };
    let rects = rects(out).into_iter().filter(drawn);
    rects.map(|s| (s.rect, s.fill)).collect()
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn expander(open: bool) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| {
        Expander::new("Details")
            .default_open(open)
            .show(ui, |ui| ui.allocate_space(egui::vec2(200.0, 60.0)))
            .header_response
    }
}

/// The title's box of the expander `header` whose label's line is `line` high: across the
/// title, centred on the header, where the header lays it, its edges moved out to whole pixels.
fn title_box(header: &egui::Response, line: f32) -> Result<egui::Rect, &'static str> {
    let title = Parts::of(header)
        .and_then(|parts| parts.get("title"))
        .ok_or("a title")?;
    let size = egui::vec2(title.width(), line);
    let centre = egui::pos2(title.center().x, header.rect.center().y);
    let at = egui::Rect::from_center_size(centre, size);
    Ok(egui::Rect::from_min_max(at.min.floor(), at.max.ceil()))
}

/// K201: an open expander reached by Tab underlines its title at once, 1 px on the second row
/// under the title's box and one past its right end; so it is in a header from right to left.
#[test]
fn an_open_expander_focused_by_tab_underlines_its_title() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for rtl in [false, true] {
        let theme = if rtl {
            theme.clone().with_transform(|r| {
                r.context.direction = native_theme_egui::native_theme::Direction::Rtl;
            })
        } else {
            theme.clone()
        };
        let r = light(&theme);
        let colour = colour_of(&r.expander.header(S::FOCUS_VISIBLE))?;
        let mut scene = Scene::new(&theme, expander(true));
        let (out, _) = scene.at(0.0, vec![]);
        assert_eq!(lines(&out, colour), [], "no focus");
        let (out, header) = scene.at(10.0, key(egui::Key::Tab));
        assert!(header.has_focus());
        let title = title_box(&header, r.expander.header_label(S::NONE).line_height)?;
        let line = egui::Rect::from_min_max(
            egui::pos2(title.left(), title.bottom() + 2.0),
            egui::pos2(title.right() + 1.0, title.bottom() + 3.0),
        );
        assert_eq!(lines(&out, colour), [(line, colour)], "rtl {rtl}");
        let (out, _) = scene.at(20.0, key(egui::Key::Escape));
        assert_eq!(lines(&out, colour), [], "gone at once");
    }
    Ok(())
}

/// K201: the line lies below the header, so a closed expander, whose box the header is, shows
/// none of it.
#[test]
fn a_closed_expander_shows_no_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let colour = colour_of(&light(&theme).expander.header(S::FOCUS_VISIBLE))?;
    let mut scene = Scene::new(&theme, expander(false));
    let (out, header) = scene.at(10.0, key(egui::Key::Tab));
    assert!(header.has_focus());
    assert_eq!(lines(&out, colour), []);
    Ok(())
}

/// The line is stated for the keyboard alone: a focus no key brought shows none.
#[test]
fn a_focus_without_a_key_underlines_no_title() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let colour = colour_of(&light(&theme).expander.header(S::FOCUS_VISIBLE))?;
    let mut scene = Scene::new(&theme, expander(true));
    let (_, header) = scene.at(0.0, vec![]);
    let _ = scene.at(10.0, enter(header.rect.center()));
    scene.ctx.memory_mut(|m| m.request_focus(header.id));
    let (out, header) = scene.at(20.0, vec![]);
    assert!(header.has_focus());
    assert_eq!(lines(&out, colour), []);
    Ok(())
}

/// The expander draws its own line, so the atlas notes none, and no ring stands round the
/// header.
#[test]
fn no_ring_and_no_note_for_the_expander() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |context| context);
    let homes = |note: &native_theme_egui::Note| format!("{note:?}").contains("expander.header");
    assert!(!atlas.notes().iter().any(homes), "{:?}", atlas.notes());
    let mut scene = Scene::new(&theme, expander(true));
    let (out, header) = scene.at(10.0, key(egui::Key::Tab));
    let ringed = |s: &egui::epaint::RectShape| {
        s.stroke.width > 0.0 && s.rect.expand(1.0).contains_rect(header.rect)
    };
    assert!(!rects(&out).iter().any(ringed));
}

/// A check box or a radio button labelled "Label", first or second of `radio`.
fn labelled(radio: bool) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    let mut checked = false;
    move |ui| {
        if radio {
            ui.add(RadioButton::new(false, "Label"))
        } else {
            ui.add(CheckBox::new(&mut checked, "Label"))
        }
    }
}

/// K205: the line under a check box's and a radio button's label is there for any focus, and
/// comes and goes over 100 ms, turning round from where it stands; at two pixels per point, as at
/// one it falls below the control.
#[test]
fn a_labels_focus_line_fades_both_ways() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for radio in [false, true] {
        let part = if radio {
            r.radio.container(S::FOCUSED)
        } else {
            r.checkbox.container(S::FOCUSED)
        };
        let colour = colour_of(&part)?;
        let mut scene = Scene::new(&theme, labelled(radio));
        scene.ctx.set_pixels_per_point(2.0);
        let (_, widget) = scene.at(-500.0, vec![]);
        let id = widget.id;
        let ctx = scene.ctx.clone();
        let mut shows = |ms: f64, share: f32| {
            let (out, widget) = scene.at(ms, vec![]);
            let drawn = lines(&out, colour);
            let at = format!("radio {radio}, {ms} ms: {drawn:?} in {:?}", widget.rect);
            assert_eq!(drawn.len(), usize::from(share > 0.0), "{at}");
            for (line, shown) in drawn {
                // one device row, the half pixel of the line the 2 px under the label hold
                assert_eq!(line.height(), 0.5, "{at}");
                assert_eq!(line.bottom(), widget.rect.bottom(), "{at}");
                // the control ends with the label, so the half pixel beyond it is cut
                assert_eq!(line.right(), widget.rect.right().ceil(), "{at}");
                assert!(near(shown, colour.gamma_multiply(share)), "{at}");
            }
        };
        shows(0.0, 0.0);
        ctx.memory_mut(|m| m.request_focus(id));
        shows(0.0, 0.0);
        shows(60.0, 0.6);
        ctx.memory_mut(|m| m.surrender_focus(id));
        shows(60.0, 0.6);
        shows(80.0, 0.4);
        shows(120.0, 0.0);
        ctx.memory_mut(|m| m.request_focus(id));
        shows(200.0, 0.0);
        shows(300.0, 1.0);
    }
    Ok(())
}

/// Where the theme gives the line under a label a time (`FocusIndicator::timeout_ms`, 3000 here),
/// it leaves that long after the last key, over the 100 ms it leaves in without the focus, one
/// pass asked for at the moment it goes; the next key brings it back, and a focus no key has
/// followed keeps it. Without the time-out the line is there at 3.2 s.
#[test]
fn a_labels_focus_line_goes_its_time_after_the_last_key() -> TestResult {
    use native_theme_egui::native_theme as model;
    let mut line = model::FocusIndicator::new(
        model::FocusKind::Underline,
        model::Stroke::uniform(1.0, model::Color::new(1.0, 0.0, 1.0, 1.0)),
        model::Stroke::None,
        2.0,
        None,
        Some(model::FocusTrigger::Always),
    );
    line.timeout_ms = Some(3000);
    let part = model::PartPatch::new().focus(Some(std::sync::Arc::new(line)));
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(
        model::ThemePatch::new()
            .checkbox(
                model::CheckboxRule::new()
                    .states(S::FOCUSED)
                    .container(part.clone()),
            )
            .radio(model::RadioRule::new().states(S::FOCUSED).container(part)),
    );
    let colour = egui::Color32::from_rgb(255, 0, 255);
    for radio in [false, true] {
        let mut scene = Scene::new(&theme, labelled(radio));
        scene.ctx.set_pixels_per_point(2.0);
        let mut shown = |ms: f64, events: Vec<egui::Event>| {
            let (out, _) = scene.at(ms, events);
            let delay = out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map(|v| v.repaint_delay);
            (lines(&out, colour).len(), delay)
        };
        let _ = shown(0.0, key(egui::Key::Tab));
        let left = Some(std::time::Duration::from_millis(2500));
        assert_eq!(shown(500.0, vec![]), (1, left), "radio {radio}");
        assert_eq!(shown(2900.0, vec![]).0, 1, "radio {radio}");
        let _ = shown(3000.0, vec![]);
        let gone = (0, Some(std::time::Duration::MAX));
        assert_eq!(shown(3200.0, vec![]), gone, "radio {radio}");
        let _ = shown(5000.0, key(egui::Key::A));
        assert_eq!(shown(5200.0, vec![]).0, 1, "radio {radio}: the next key");

        let mut scene = Scene::new(&theme, labelled(radio));
        scene.ctx.set_pixels_per_point(2.0);
        let (_, widget) = scene.at(0.0, enter(egui::pos2(900.0, 900.0)));
        scene.ctx.memory_mut(|m| m.request_focus(widget.id));
        let _ = scene.at(10.0, vec![]);
        let (out, widget) = scene.at(9000.0, vec![]);
        assert!(widget.has_focus());
        assert_eq!(lines(&out, colour).len(), 1, "radio {radio}: no key");
    }
    Ok(())
}

/// K205: a control wider than its label shows the line whole, half a pixel beyond the label's box
/// on each side, as the stretched `QCheckBox` measured does; one that ends with its label, as a
/// `QCheckBox` at its own size, ends the line with it.
#[test]
fn a_labels_focus_line_goes_past_the_label_in_a_wider_control() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for radio in [false, true] {
        let colour = colour_of(&r.checkbox.container(S::FOCUSED))?;
        for wide in [false, true] {
            let mut control = labelled(radio);
            let mut scene = Scene::new(&theme, move |ui| {
                let align = if wide {
                    egui::Layout::top_down_justified(egui::Align::Min)
                } else {
                    egui::Layout::top_down(egui::Align::Min)
                };
                ui.allocate_ui_with_layout(egui::vec2(240.0, 40.0), align, &mut control)
                    .inner
            });
            scene.ctx.set_pixels_per_point(2.0);
            let _ = scene.at(0.0, key(egui::Key::Tab));
            let (out, widget) = scene.at(500.0, vec![]);
            assert!(widget.has_focus());
            let label = Parts::of(&widget).and_then(|parts| parts.get("label"));
            let label = label.ok_or("a label")?;
            let drawn = lines(&out, colour);
            let [(line, _)] = drawn.as_slice() else {
                return Err(format!("radio {radio}, wide {wide}: {drawn:?}").into());
            };
            let at = format!("radio {radio}, wide {wide}: {line:?}, {label:?}");
            assert_eq!(widget.rect.width() == 240.0, wide, "{at}");
            assert_eq!(line.left(), label.left().floor() - 0.5, "{at}");
            let past = if wide { 0.5 } else { 0.0 };
            assert_eq!(line.right(), label.right().ceil() + past, "{at}");
        }
    }
    Ok(())
}

/// K205: at one pixel per point the line falls on the first row below the control.
#[test]
fn a_labels_focus_line_is_cut_to_the_control() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for radio in [false, true] {
        let colour = colour_of(&r.checkbox.container(S::FOCUSED))?;
        let mut scene = Scene::new(&theme, labelled(radio));
        let _ = scene.at(0.0, key(egui::Key::Tab));
        let (out, widget) = scene.at(500.0, vec![]);
        assert!(widget.has_focus());
        assert_eq!(lines(&out, colour), [], "radio {radio}: {:?}", widget.rect);
    }
    Ok(())
}

/// A press leaves the line as the focus is, which egui gives no widget for a press: none without
/// it, and one, whatever brought the focus (`FocusTrigger::Always`), with it.
#[test]
fn a_press_leaves_the_line_as_the_focus_is() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let colour = colour_of(&light(&theme).checkbox.container(S::FOCUSED))?;
    for focused in [false, true] {
        let mut scene = Scene::new(&theme, labelled(false));
        scene.ctx.set_pixels_per_point(2.0);
        let (_, widget) = scene.at(0.0, vec![]);
        if focused {
            widget.request_focus();
        }
        let centre = widget.rect.center();
        let _ = scene.at(10.0, enter(centre));
        let _ = scene.at(20.0, press(centre, true));
        let _ = scene.at(30.0, press(centre, false));
        let (out, widget) = scene.at(500.0, vec![]);
        assert_eq!(widget.has_focus(), focused);
        assert_eq!(lines(&out, colour).len(), usize::from(focused), "{focused}");
    }
    Ok(())
}

/// `add`'s widget with its box's upper left corner at `at`.
fn placed(
    at: egui::Pos2,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| {
        let room = egui::Rect::from_min_size(at, egui::vec2(300.0, 200.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(room), &mut add)
            .inner
    }
}

/// The lines of `out` one device row high at `ppp` in `colour` at `ppp` of its alpha (rule PEN),
/// or whole where `ppp` is 1 or more: each as its device row, first column and the column past
/// its last.
fn device_rows(out: &egui::FullOutput, colour: egui::Color32, ppp: f32) -> Vec<[f32; 3]> {
    let shown = colour.gamma_multiply(whole_pass(1.0, ppp));
    let one_row = |s: &egui::epaint::RectShape| (s.rect.height() * ppp - 1.0).abs() < 1e-3;
    rects(out)
        .into_iter()
        .filter(|s| s.fill.a() > 0 && one_row(s) && near(s.fill, shown))
        .map(|s| [s.rect.top(), s.rect.left(), s.rect.right()].map(|v| (v * ppp).round()))
        .collect()
}

/// A scale, the widget drawn at it and the device rows of its focus line ([`device_rows`]).
type Drawn = (f32, egui::Response, Vec<[f32; 3]>);

/// The focus line's device rows of `add`'s widget, reached by Tab, at each of `scales`, with the
/// widget.
fn rows_at(
    theme: &NtTheme,
    colour: egui::Color32,
    scales: &[f32],
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> Result<Vec<Drawn>, String> {
    let mut got = Vec::new();
    for &ppp in scales {
        let mut scene = Scene::new(theme, &mut add);
        scene.ctx.set_pixels_per_point(ppp);
        let _ = scene.at(0.0, key(egui::Key::Tab));
        let (out, widget) = scene.at(500.0, vec![]);
        if !widget.has_focus() {
            return Err(format!("{ppp}: no focus"));
        }
        let rows = device_rows(&out, colour, ppp);
        got.push((ppp, widget, rows));
    }
    Ok(got)
}

/// The device pixels of `rect`'s span (CHILD) at `ppp`: its first and past-the-last rows.
fn span_rows(rect: egui::Rect, ppp: f32) -> Result<(f32, f32), &'static str> {
    let (first, end) =
        native_theme_egui::pixels::device_span(rect.top(), rect.height(), ppp).ok_or("a span")?;
    Ok((first as f32, end as f32))
}

/// The ruling on scales below 1, part 2, section 4 (kde-more.md K205, K417, K718): below 1 the
/// check box's line is one device row, `floor(s × c)` with `c` the box's top + 22, at alpha s,
/// shown only where that row is inside the box's device span (CHILD), so where
/// `frac(s × c) >= 0.5`: the control stays 22 high at every scale from 1 to 0.5 (K718), its
/// label laid in its stated line. A check box at y 50 has it on row 64 at 0.9 and 57 at 0.8,
/// none at 1, 0.75, 0.7, 0.6 and 0.5 (K417); at y 51 and 53 it is where K718's rule puts it (21
/// of 21 readings at the three places; y 53 at 0.7 open against K409, see `at_53`); a radio
/// button at y 78 has none. At every scale the line
/// is drawn only on the control's last device row.
#[test]
fn below_one_a_labels_focus_line_shows_where_its_row_is_the_controls_last() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let scales = [1.0, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2];
    let at_50 = [
        (1.0, None),
        (0.9, Some(64.0)),
        (0.8, Some(57.0)),
        (0.75, None),
        (0.7, None),
        (0.6, None),
        (0.5, None),
    ];
    // K718's rule, floor(s (y + 22)) where frac(s (y + 22)) >= 0.5, at y 51 (c 73) and 53 (c 75)
    let at_51 = [
        (1.0, None),
        (0.9, Some(65.0)),
        (0.8, None),
        (0.75, Some(54.0)),
        (0.7, None),
        (0.6, Some(43.0)),
        (0.5, Some(36.0)),
    ];
    // not read here: at 0.7 Q29 measured the line on row 52 (`out_q29_textrow_y53_light_x0.7`),
    // where CHILD's fused far edge, 52.49999999999999 (K409, its 0.7 tie not established), ends
    // the control before row 52 and clips it: open between K409 and K718
    let at_53 = [
        (1.0, None),
        (0.9, Some(67.0)),
        (0.8, None),
        (0.75, None),
        (0.6, None),
        (0.5, Some(37.0)),
    ];
    let radio_at_78 = [(1.0, None), (0.9, None), (0.8, None)];
    type Readings<'a> = &'a [(f32, Option<f32>)];
    let cases: [(bool, f32, Readings<'_>); 4] = [
        (false, 50.0, &at_50),
        (false, 51.0, &at_51),
        (false, 53.0, &at_53),
        (true, 78.0, &radio_at_78),
    ];
    for (radio, top, measured) in cases {
        let part = if radio {
            r.radio.container(S::FOCUSED)
        } else {
            r.checkbox.container(S::FOCUSED)
        };
        let colour = colour_of(&part)?;
        let at = egui::pos2(10.0, top);
        for (ppp, widget, drawn) in rows_at(&theme, colour, &scales, placed(at, labelled(radio)))? {
            let rect = widget.rect;
            let case = format!("radio {radio} at {ppp}: {drawn:?} in {rect:?}");
            assert_eq!(rect.top(), top, "{case}");
            let drawn_rows: Vec<f32> = drawn.iter().map(|[row, ..]| *row).collect();
            let (_, end) = span_rows(rect, ppp)?;
            assert!(drawn_rows.iter().all(|row| *row == end - 1.0), "{case}");
            if let Some((_, row)) = measured.iter().find(|(s, _)| *s == ppp) {
                assert_eq!(rect.height(), 22.0, "{case}");
                let row = row.filter(|_| !radio);
                assert_eq!(drawn_rows, Vec::from_iter(row), "{case}");
            }
        }
    }
    Ok(())
}

/// kde-more.md K201, K398, K416 and the measured amendments 2, item 3, on the expander as egui
/// lays it: below 1 its line is one device row, `floor(s × c)` with `c` its row at scale 1, from
/// the column that holds the title box's left edge to the one that holds its right, at alpha s;
/// an open expander shows it at every scale, a closed one, whose box is the header, only where
/// that row is inside the header's device span (CHILD). The header is 22 high, kde-breeze's
/// height by the default font, the title's line box centred on it, so a closed expander at y 50
/// shows the line on KDE's rows in the window: 64 at 0.9, 57 at 0.8, none at 1 and 0.75 to 0.5
/// (K416).
#[test]
fn below_one_an_expanders_line_shows_where_its_row_is_in_the_box() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let focused = r.expander.header(S::FOCUS_VISIBLE);
    let colour = colour_of(&focused)?;
    let offset = native_theme_egui::focus_underline_of(&focused)
        .ok_or("a focus line")?
        .offset;
    let line = r.expander.header_label(S::NONE).line_height;
    let scales = [1.0, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2];
    for (open, top) in [(false, 0.0), (false, 50.0), (true, 0.0)] {
        let add = placed(egui::pos2(10.0, top), expander(open));
        for (ppp, header, drawn) in rows_at(&theme, colour, &scales, add)? {
            let case = format!(
                "open {open} at {top}, {ppp}: {drawn:?} in {:?}",
                header.rect
            );
            assert_eq!(header.rect.top(), top, "{case}");
            let title = title_box(&header, line)?;
            let s = native_theme_egui::pixels::device_scale(ppp);
            let device = |v: f32| (s * f64::from(v)).floor() as f32;
            let row = device((title.bottom() + offset).floor());
            let (_, end) = span_rows(header.rect, ppp)?;
            let shown = (open || row < end)
                .then(|| [row, device(title.left()), device(title.right()) + 1.0]);
            assert_eq!(drawn, Vec::from_iter(shown), "{case}");
            // K416's readings in the window, the box at y 50
            let k416: [(f32, Option<f32>); 7] = [
                (1.0, None),
                (0.9, Some(64.0)),
                (0.8, Some(57.0)),
                (0.75, None),
                (0.7, None),
                (0.6, None),
                (0.5, None),
            ];
            if let Some((_, want)) = k416.iter().find(|(s, _)| *s == ppp && !open && top == 50.0) {
                assert_eq!(drawn.first().map(|[row, ..]| *row), *want, "{case}: K416");
            }
        }
    }
    Ok(())
}
