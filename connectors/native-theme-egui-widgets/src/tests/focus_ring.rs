//! Where a part's own focus ring lies (the 0.8.3 spec's E11): round the check box's box, the radio
//! button's circle and a slider's knob, not round the widget that holds them.

use super::motion::{Scene, enter};
use super::*;

use crate::check_box::CheckBox;
use crate::slider::RangeSlider;
use native_theme_egui::native_theme::{
    Direction, FocusKind, PartStated, PartStyle, Stroke, WidgetState as S,
};

type Add<'a> = Box<dyn FnMut(&mut egui::Ui) -> egui::Response + 'a>;

/// The ring `part` states of its own: its width, colour and offset.
pub(super) fn ring_of(part: &PartStyle) -> Result<(f32, egui::Color32, f32), String> {
    let focus = part.focus.as_ref().ok_or("the part states no ring")?;
    let Stroke::Uniform { width, color, .. } = focus.stroke else {
        return Err("the ring is one line".to_owned());
    };
    Ok((width, native_theme_egui::to_color32(color), focus.offset))
}

/// The rings of `width` and `colour` in `out`: their inner edges and corners.
pub(super) fn rings(
    out: &egui::FullOutput,
    (width, colour, _): (f32, egui::Color32, f32),
) -> Vec<(egui::Rect, egui::CornerRadius)> {
    rects(out)
        .into_iter()
        .filter(|s| {
            s.stroke == egui::Stroke::new(width, colour)
                && s.fill == egui::Color32::TRANSPARENT
                && s.stroke_kind == egui::StrokeKind::Outside
        })
        .map(|s| (s.rect, s.corner_radius))
        .collect()
}

pub(super) fn tab_events() -> Vec<egui::Event> {
    tab().events
}

/// `theme` as it is, and resolved from right to left.
pub(super) fn both_ways(theme: &NtTheme) -> [(bool, NtTheme); 2] {
    let turned = theme
        .clone()
        .with_transform(|r| r.context.direction = Direction::Rtl);
    [(false, theme.clone()), (true, turned)]
}

/// `add` in a row that runs from right to left where `rtl`.
pub(super) fn row(
    rtl: bool,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> impl FnMut(&mut egui::Ui) -> egui::Response {
    move |ui| {
        let layout = match rtl {
            true => egui::Layout::right_to_left(egui::Align::Center),
            false => egui::Layout::left_to_right(egui::Align::Center),
        };
        ui.with_layout(layout, &mut add).inner
    }
}

/// egui's and our check box, and egui's and our radio button, each ringed round its indicator:
/// 16 px across at the start of the widget, which egui puts at the left both ways; 2 px, the box's
/// corners 5 and the circle's 8, half its side, drawn as epaint's pill (kde-more.md K139, kde.md
/// U35), by the keyboard alone.
#[test]
fn the_indicator_is_ringed_and_not_its_label() -> TestResult {
    // the circle's 8 covers half its 16: epaint's pill, which it cuts to that half
    const CIRCLE: u8 = u8::MAX;
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&kde);
    let (box_ring, circle_ring) = (
        ring_of(&r.checkbox.indicator(S::FOCUS_VISIBLE))?,
        ring_of(&r.radio.indicator(S::FOCUS_VISIBLE))?,
    );
    assert_eq!((box_ring.0, box_ring.2), (2.0, 0.0));
    assert_eq!((circle_ring.0, circle_ring.2), (2.0, 0.0));
    type Way = (
        &'static str,
        (f32, egui::Color32, f32),
        u8,
        fn(&mut egui::Ui) -> egui::Response,
    );
    let ways: [Way; 5] = [
        ("egui's check box", box_ring, 5, |ui| {
            ui.native_scope(Role::Checkbox, RoleVariant::Normal, |ui| {
                ui.checkbox(&mut false, "Label")
            })
            .inner
        }),
        ("our check box", box_ring, 5, |ui| {
            ui.add(CheckBox::new(&mut true, "Label"))
        }),
        ("egui's radio button", circle_ring, CIRCLE, |ui| {
            ui.native_scope(Role::Radio, RoleVariant::Normal, |ui| {
                ui.radio(false, "Label")
            })
            .inner
        }),
        ("egui's chosen radio button", circle_ring, CIRCLE, |ui| {
            ui.native_scope(Role::Radio, RoleVariant::Selected, |ui| {
                ui.radio(true, "Label")
            })
            .inner
        }),
        ("our radio button", circle_ring, CIRCLE, |ui| {
            ui.add(RadioButton::new(true, "Label"))
        }),
    ];
    for (name, ring, corners, add) in ways {
        for (rtl, theme) in both_ways(&kde) {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (out, widget) = scene.at(0.0, tab_events());
            assert!(widget.has_focus(), "{name}");
            // ours in its container's padding (K183), for which egui's has no room, and from
            // right to left mirrored, its indicator at the right (K246); this theme's direction
            // is turned after it resolved, its paddings not mirrored with it
            let ours = name.starts_with("our");
            let inside = if ours { 2.0 } else { 0.0 };
            let left = widget.rect.left() + inside;
            let centre = egui::pos2(left + 8.0, widget.rect.center().y);
            let mut indicator = egui::Rect::from_center_size(centre, egui::Vec2::splat(16.0));
            if ours && rtl {
                // where it is painted: mirrored by whole pixels in a widget as wide as its
                // label's advance, less than half a pixel from its place
                let parts = Parts::of(&widget).ok_or("no parts")?;
                let place = parts.get("indicator").ok_or("no indicator")?;
                assert!(place.center().x > widget.rect.center().x, "{name}");
                let found = rings(&out, ring);
                let off = found.first().map(|(at, _)| at.left() - place.left());
                let off = off.ok_or(format!("{name}: no ring"))?;
                assert!(off.abs() <= 0.5, "{name}: {off}");
                indicator = place.translate(egui::vec2(off, 0.0));
            }
            assert_eq!(
                rings(&out, ring),
                [(indicator, egui::CornerRadius::same(corners))],
                "{name}, rtl {rtl}: {:?}",
                widget.rect
            );

            // a focus that no key brought has none
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (_, widget) = scene.at(0.0, enter(egui::pos2(900.0, 900.0)));
            scene.ctx.memory_mut(|m| m.request_focus(widget.id));
            let (out, widget) = scene.at(10.0, vec![]);
            assert!(widget.has_focus(), "{name}");
            assert_eq!(rings(&out, ring), [], "{name}, rtl {rtl}, no key");
        }
    }
    Ok(())
}

/// In a cell wider than the widget's contents, where egui centres them, the box is ringed where
/// it was painted.
#[test]
fn a_centred_box_is_ringed_where_it_stands() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ring = ring_of(&light(&theme).checkbox.indicator(S::FOCUS_VISIBLE))?;
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
        ui.native_scope(Role::Checkbox, RoleVariant::Normal, |ui| {
            ui.add_sized([200.0, 30.0], egui::Checkbox::new(&mut false, "Label"))
        })
        .inner
    });
    let (out, widget) = scene.at(0.0, tab_events());
    let drawn: Vec<_> = rects(&out)
        .into_iter()
        .filter(|s| {
            s.rect.size() == egui::Vec2::splat(16.0) && s.stroke_kind == egui::StrokeKind::Inside
        })
        .map(|s| s.rect)
        .collect();
    let [indicator] = drawn.as_slice() else {
        return Err(format!("one box, not {drawn:?}").into());
    };
    assert!(
        indicator.left() > widget.rect.left() + 16.0,
        "{indicator:?} in {:?}: the test proves nothing",
        widget.rect
    );
    let at: Vec<_> = rings(&out, ring).into_iter().map(|(at, _)| at).collect();
    assert_eq!(at, [*indicator]);
    Ok(())
}

/// Our check box and our radio button in such a cell, centred in it or not: the box and the circle
/// stand where egui's own do, and the ring goes round them.
#[test]
fn a_centred_indicator_stands_before_its_label() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let box_ring = ring_of(&r.checkbox.indicator(S::FOCUS_VISIBLE))?;
    let circle_ring = ring_of(&r.radio.indicator(S::FOCUS_VISIBLE))?;
    let size = [200.0, 30.0];
    for justified in [false, true] {
        let cell = |ui: &mut egui::Ui, add: &dyn Fn(&mut egui::Ui) -> egui::Response| {
            if justified {
                let layout = egui::Layout::top_down_justified(egui::Align::Center);
                let placed = ui.allocate_ui_with_layout(size.into(), layout, add);
                return placed.inner;
            }
            let centred = egui::Layout::centered_and_justified(egui::Direction::TopDown);
            ui.allocate_ui_with_layout(size.into(), centred, add).inner
        };
        for (name, ring) in [("check box", box_ring), ("radio button", circle_ring)] {
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                cell(ui, &|ui| match name {
                    "check box" => ui.add(CheckBox::new(&mut true, "Label")),
                    _ => ui.add(RadioButton::new(true, "Label")),
                })
            });
            let (out, widget) = scene.at(0.0, tab_events());
            let at = painted_text(&out, "Label")?.pos.x;
            let parts = Parts::of(&widget).ok_or("no parts")?;
            let indicator = parts.get("indicator").ok_or("no indicator")?;
            let spacing = scene.ctx.global_style().spacing.icon_spacing;
            let case = format!("{name}, justified {justified}: {:?}", widget.rect);
            assert!(
                indicator.left() > widget.rect.left() + 16.0,
                "{case}: the test proves nothing"
            );
            let gap = at - indicator.right();
            assert!(
                (gap - spacing).abs() <= 1.0,
                "{case}: {gap} before the label"
            );
            let ringed: Vec<_> = rings(&out, ring).into_iter().map(|(at, _)| at).collect();
            assert_eq!(ringed, [indicator], "{case}");
        }
    }
    Ok(())
}

/// A button, a link and a text field in a check box's scope have no box, and a check box whose
/// theme states no ring on it takes the scheme's: each is ringed whole.
#[test]
fn a_widget_without_a_ringed_indicator_is_ringed_whole() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let own = ring_of(&light(&kde).checkbox.indicator(S::FOCUS_VISIBLE))?;
    let mut text = String::from("text");
    let others: [(&str, Add<'_>); 3] = [
        ("a button", Box::new(|ui| ui.button("Button"))),
        ("a link", Box::new(|ui| ui.link("Link"))),
        (
            "a text field",
            Box::new(|ui| ui.text_edit_singleline(&mut text)),
        ),
    ];
    for (name, mut add) in others {
        let mut scene = Scene::new(&kde, |ui: &mut egui::Ui| {
            ui.native_scope(Role::Checkbox, RoleVariant::Normal, &mut add)
                .inner
        });
        let (out, widget) = scene.at(0.0, tab_events());
        assert!(widget.has_focus(), "{name}");
        let at: Vec<_> = rings(&out, own).into_iter().map(|(at, _)| at).collect();
        assert_eq!(at, [widget.rect], "{name}");
    }

    let material = NtTheme::preset(Preset::Material3);
    let r = light(&material);
    assert_eq!(r.checkbox.indicator(S::FOCUS_VISIBLE).focus, None);
    assert_eq!(r.checkbox.container(S::FOCUS_VISIBLE).focus, None);
    let Stroke::Uniform { width, .. } = r.focus_ring.stroke else {
        return Err("material-3's ring is one line".into());
    };
    let global = (
        width,
        native_theme_egui::focus_ring_color(&r),
        r.focus_ring.offset,
    );
    let mut scene = Scene::new(&material, |ui: &mut egui::Ui| {
        ui.native_scope(Role::Checkbox, RoleVariant::Normal, |ui| {
            ui.checkbox(&mut false, "Label")
        })
        .inner
    });
    let (out, widget) = scene.at(0.0, tab_events());
    let at: Vec<_> = rings(&out, global).into_iter().map(|(at, _)| at).collect();
    assert_eq!(at, [widget.rect.expand(global.2)]);
    Ok(())
}

/// A slider's ring goes round its knob, half a pixel in from its edge, and a range slider's round
/// the knob that has the focus, where the key just moved it too: 2 px, 16.999 px across, round
/// (kde.md U50, kde-more.md K139).
#[test]
fn a_slider_s_knob_is_ringed() -> TestResult {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    // the band's inner edge on the handle's outline's centre line: half its 1.001 pen in
    // (kde-more.md K139, the frame pen's K215)
    let ring = ring_of(&light(&kde).slider.thumb(S::FOCUS_VISIBLE))?;
    assert_eq!((ring.0, ring.2), (2.0, -0.5005));
    for (rtl, theme) in both_ways(&kde) {
        let (mut value, mut low, mut high) = (30.0, 20.0, 70.0);
        let ways: [(&str, Add<'_>, usize); 3] = [
            (
                "thumb",
                Box::new(|ui| ui.add(Slider::new(&mut value, 0.0..=100.0))),
                1,
            ),
            (
                "thumb_low",
                Box::new(|ui| ui.add(RangeSlider::new(&mut low, &mut high, 0.0..=100.0))),
                1,
            ),
            (
                "thumb_high",
                Box::new(|ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0))),
                2,
            ),
        ];
        for (part, add, tabs) in ways {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let mut shown = scene.at(0.0, vec![]);
            for i in 0..tabs {
                shown = scene.at(f64::from(u8::try_from(i)?), tab_events());
            }
            let (out, widget) = shown;
            let knob = |widget: &egui::Response| {
                let parts = Parts::of(widget).ok_or("no parts")?;
                parts.get(part).ok_or(format!("no {part}"))
            };
            let before = knob(&widget)?;
            assert_eq!(before.size(), egui::Vec2::splat(18.0));
            let ringed = rings(&out, ring);
            // K139: round, an inner circle of 16.999: every corner at least half the ring's
            // side, which epaint cuts to that half
            let [(at, corners)] = <[_; 1]>::try_from(ringed.clone())
                .map_err(|r| format!("{part}, rtl {rtl}: {r:?}"))?;
            assert_eq!(at, before.expand(-0.5005), "{part}, rtl {rtl}");
            let half = 0.5 * at.size().min_elem();
            for c in [corners.nw, corners.ne, corners.sw, corners.se] {
                assert!(
                    f32::from(c) >= half,
                    "{part}, rtl {rtl}: {corners:?} under {half}"
                );
            }
            if part == "thumb_high" {
                continue;
            }
            let (out, widget) = scene.at(10.0, pressed(egui::Key::ArrowRight).events);
            let after = knob(&widget)?;
            assert_ne!(before, after, "{part}: the key moved the knob");
            let at: Vec<_> = rings(&out, ring).into_iter().map(|(at, _)| at).collect();
            assert_eq!(at, [after.expand(-0.5005)], "{part}, rtl {rtl}, moved");
            let whole = after.expand(ring.2 + ring.0);
            let seen = out.shapes.iter().any(|s| {
                matches!(&s.shape, egui::Shape::Rect(r) if r.rect == after.expand(-0.5005)
                    && r.stroke == egui::Stroke::new(ring.0, ring.1)
                    && s.clip_rect.contains_rect(whole))
            });
            assert!(
                seen,
                "{part}, rtl {rtl}: the ring is cut where the knob was"
            );
        }
    }
    Ok(())
}

/// A theme whose `slider.thumb` and `slider.container` say nothing of a focus has its ring round
/// the whole slider.
#[test]
fn a_slider_without_a_knobs_ring_is_ringed_whole() -> TestResult {
    // Tab reaches the slider, on macOS as with its full keyboard access
    let tabbed = |&preset: &Preset| {
        NtTheme::preset(preset).with_transform(|r| r.button.takes_tab = Some(true))
    };
    let theme = Preset::ALL.iter().map(tabbed);
    let theme = theme
        .filter(|theme| {
            let slider = light(theme).slider;
            let silent = |part: PartStyle| !part.stated.contains(PartStated::FOCUS);
            silent(slider.thumb(S::FOCUS_VISIBLE)) && silent(slider.container(S::FOCUS_VISIBLE))
        })
        .find(|theme| light(theme).focus_ring.kind == FocusKind::Ring)
        .ok_or("every preset states a slider's ring")?;
    let r = light(&theme);
    let Stroke::Uniform { width, .. } = r.focus_ring.stroke else {
        return Err("the ring is one line".into());
    };
    let colour = native_theme_egui::focus_ring_color(&r);
    let offset = r.focus_ring.offset;
    let (mut value, mut low, mut high) = (30.0, 20.0, 70.0);
    let sliders: [(Add<'_>, usize); 3] = [
        (
            Box::new(|ui| ui.add(Slider::new(&mut value, 0.0..=100.0))),
            1,
        ),
        (
            Box::new(|ui| ui.add(RangeSlider::new(&mut low, &mut high, 0.0..=100.0))),
            1,
        ),
        (
            Box::new(|ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0))),
            2,
        ),
    ];
    let mut radii = Vec::new();
    for (n, (add, tabs)) in sliders.into_iter().enumerate() {
        let mut scene = Scene::new(&theme, add);
        let mut shown = scene.at(0.0, vec![]);
        for i in 0..tabs {
            shown = scene.at(f64::from(u8::try_from(i)?), tab_events());
        }
        let moved = scene.at(10.0, pressed(egui::Key::ArrowRight).events);
        for (out, widget) in [&shown, &moved] {
            let at = rings(out, (width, colour, offset));
            let [(at, radius)] = at[..] else {
                return Err(format!("slider {n}: {at:?}").into());
            };
            assert_eq!(at, widget.rect.expand(offset), "slider {n}");
            radii.push(radius);
        }
    }
    assert!(radii.iter().all(|r| Some(r) == radii.first()), "{radii:?}");
    Ok(())
}
