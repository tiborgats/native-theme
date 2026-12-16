//! The focus as a line under a label (`FocusKind::Underline`): the expander's (kde-more.md
//! K201), the check box's and the radio button's (K205).

use super::motion::{Scene, enter, near, press};
use super::*;

use crate::check_box::CheckBox;
use native_theme_egui::native_theme::{PartStyle, WidgetState as S};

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

/// The title's box of the expander `header` whose label's line is `line` high: its edges moved
/// out to whole pixels.
fn title_box(header: &egui::Response, line: f32) -> Result<egui::Rect, &'static str> {
    let title = Parts::of(header)
        .and_then(|parts| parts.get("title"))
        .ok_or("a title")?;
    let size = egui::vec2(title.width(), line);
    let at = egui::Rect::from_center_size(title.center(), size);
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
                assert_eq!(line.bottom(), widget.rect.bottom() + 2.0, "{at}");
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
