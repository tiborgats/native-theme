//! E10: a part's own shadows under the widget that draws it, in the state it is drawn in.

use super::button::{Drive, driven};
use super::*;

use crate::button::{Button, ButtonKind};
use native_theme_egui::native_theme::{ButtonQuery, PartStyle, WidgetState as S};

/// The box a pass painted for `rect`: the first rectangle centred on it, of its size within a
/// point either way, that shows.
fn frame_of(out: &egui::FullOutput, rect: egui::Rect) -> Option<(usize, egui::epaint::RectShape)> {
    flat(&out.shapes)
        .into_iter()
        .enumerate()
        .find_map(|(at, s)| match s {
            egui::Shape::Rect(r)
                if (r.rect.center() - rect.center()).length() < 1.0
                    && (r.rect.size() - rect.size()).length() < 2.0
                    && r.fill.a() > 0 =>
            {
                Some((at, r))
            }
            _ => None,
        })
}

/// The meshes a pass painted around `rect`: reaching past it, within its height of it on
/// every side, as a widget's own layers lie; a mark inside it lies within it, a panel's or a
/// window's layers lie wider.
fn meshes_around(out: &egui::FullOutput, rect: egui::Rect) -> Vec<(usize, egui::Shape)> {
    let room = rect.expand(rect.height());
    flat(&out.shapes)
        .into_iter()
        .enumerate()
        .filter(|(_, s)| match s {
            egui::Shape::Mesh(m) => {
                let bounds = m.calc_bounds();
                room.contains_rect(bounds) && bounds.intersects(rect) && !rect.contains_rect(bounds)
            }
            _ => false,
        })
        .collect()
}

/// `part`'s outer layers drawn under the box `frame` at `frame_at`, and nothing else around it:
/// the one mesh there is [`layers_for`]'s, painted before the box.
fn assert_under(
    out: &egui::FullOutput,
    ctx: &egui::Context,
    part: &PartStyle,
    (frame_at, frame): (usize, &egui::epaint::RectShape),
    what: &str,
) {
    let want = layers_for(ctx, part, frame, false);
    assert!(matches!(want, egui::Shape::Mesh(_)), "{what}: {want:?}");
    let drawn = meshes_around(out, frame.rect);
    assert_eq!(drawn.len(), 1, "{what}: {} meshes", drawn.len());
    let [(at, mesh)] = &drawn[..] else {
        return;
    };
    assert!(*mesh == want, "{what}: not the part's layers");
    assert!(
        *at < frame_at,
        "{what}: the layers are painted over the box"
    );
}

/// K7: kde-breeze's push button has its one-row shade under it at rest, hovered and focused
/// (`button.body`'s layer, kde-more.md K7), and none pressed, on, disabled, flat, or in a
/// window in the background, where the theme states none.
#[test]
fn a_button_has_its_layer_at_rest_and_none_pressed_checked_disabled_flat_or_in_a_background_window()
-> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    for (what, drive, kind, on, enabled, shaded) in [
        ("at rest", Drive::Rest, ButtonKind::Push, false, true, true),
        (
            "hovered",
            Drive::Hovered,
            ButtonKind::Push,
            false,
            true,
            true,
        ),
        (
            "focused",
            Drive::Focused,
            ButtonKind::Push,
            false,
            true,
            true,
        ),
        (
            "pressed",
            Drive::Pressed,
            ButtonKind::Push,
            false,
            true,
            false,
        ),
        ("on", Drive::Rest, ButtonKind::Push, true, true, false),
        (
            "disabled",
            Drive::Rest,
            ButtonKind::Push,
            false,
            false,
            false,
        ),
        ("flat", Drive::Hovered, ButtonKind::Flat, false, true, false),
    ] {
        let mut state = match drive {
            Drive::Rest => S::NONE,
            Drive::Focused => S::FOCUS_VISIBLE,
            Drive::Hovered => S::HOVER,
            Drive::Pressed => S::HOVER | S::PRESSED,
        };
        if on {
            state |= S::CHECKED;
        }
        if !enabled {
            state = S::DISABLED;
        }
        let body = r.button.body(match kind {
            ButtonKind::Flat => ButtonQuery::flat().state(state),
            _ => ButtonQuery::new(state),
        });
        assert_eq!(
            body.shadows.as_deref().is_some_and(|l| !l.is_empty()),
            shaded,
            "{what}: the theme's layers"
        );
        let ctx = installed(&theme);
        let (out, button) = driven(&ctx, drive, |ui| {
            ui.add(
                Button::new("Apply")
                    .kind(kind)
                    .selected(on)
                    .enabled(enabled),
            )
        });
        let Some((at, frame)) = frame_of(&out, button.rect) else {
            assert!(!shaded, "{what}: no box");
            assert!(meshes_around(&out, button.rect).is_empty(), "{what}");
            continue;
        };
        if shaded {
            assert_under(&out, &ctx, &body, (at, &frame), what);
        } else {
            assert!(meshes_around(&out, frame.rect).is_empty(), "{what}: a mesh");
        }
    }
    let background = egui::RawInput {
        focused: false,
        ..Default::default()
    };
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| ui.add(Button::new("Apply"));
    let _ = response(&ctx, background.clone(), &mut add);
    let (out, button) = response(&ctx, background, &mut add);
    let (_, frame) = frame_of(&out, button.rect).ok_or("a box in the background")?;
    assert!(
        meshes_around(&out, frame.rect).is_empty(),
        "a button in a window in the background"
    );
    Ok(())
}

/// K7: kde-breeze's drop-down has the button's one-row shade under its field
/// (`combo_box.field`'s layer, kde-more.md K7).
#[test]
fn a_combo_field_has_the_buttons_line() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let field = r.combo_box.field(S::NONE);
    assert_eq!(
        field.shadows,
        r.button.body(ButtonQuery::new(S::NONE)).shadows,
        "the button's layer"
    );
    let ctx = installed(&theme);
    let mut add = |ui: &mut egui::Ui| {
        crate::combo_box::ComboBox::from_id_salt("fruit")
            .selected_text("Apple")
            .show_ui(ui, |_| ())
            .response
    };
    let _ = response(&ctx, idle(), &mut add);
    let (out, combo) = response(&ctx, idle(), &mut add);
    let (at, frame) = frame_of(&out, combo.rect).ok_or("no field")?;
    assert_under(&out, &ctx, &field, (at, &frame), "the field");
    Ok(())
}

/// K8: kde-breeze's slider handle has its shade to the lower right under the knob at rest
/// (`slider.thumb`'s layer, kde-more.md K8), drawn for the knob's round box, and none while it
/// is dragged, where the theme states none.
#[test]
fn a_slider_handle_has_its_shade_but_not_pressed() -> TestResult {
    use egui::emath::GuiRounding as _;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let rest = r.slider.thumb(S::NONE);
    assert!(rest.shadows.as_deref().is_some_and(|l| !l.is_empty()));
    assert_eq!(r.slider.thumb(S::HOVER | S::PRESSED).shadows, None);
    let ctx = installed(&theme);
    let mut value = 40.0;
    let mut add = |ui: &mut egui::Ui| ui.add(crate::slider::Slider::new(&mut value, 0.0..=100.0));
    let _ = response(&ctx, idle(), &mut add);
    let (out, slider) = response(&ctx, idle(), &mut add);
    // where its fill is among the shapes, and the fill with the line over it
    let knob = |out: &egui::FullOutput| {
        let within = |c: &egui::epaint::CircleShape| slider.rect.contains(c.center);
        let at = flat(&out.shapes)
            .iter()
            .position(|s| matches!(s, egui::Shape::Circle(c) if within(c)));
        at.zip(circles(out).into_iter().find(within))
    };
    let (at, disc) = knob(&out).ok_or("no knob")?;
    let outer = disc.radius + disc.stroke.width;
    let box_ = egui::Rect::from_center_size(disc.center, egui::Vec2::splat(outer + outer));
    let feather = ctx.tessellation_options(|o| {
        if o.feathering {
            o.feathering_size_in_pixels
        } else {
            0.0
        }
    });
    let ppp = ctx.pixels_per_point();
    let fill_end = crate::indicator::under_line(&rest) * disc.stroke.width;
    let want = native_theme_egui::shadow_shape(
        box_,
        [f32::from(u8::MAX); 4],
        rest.shadows.as_deref().unwrap_or_default(),
        false,
        native_theme_egui::Under {
            pixels_per_point: ctx.pixels_per_point(),
            feather,
            cover: native_theme_egui::edge_cover(disc.fill, fill_end, disc.stroke, ppp),
            clip: ctx.content_rect(),
        },
    );
    assert!(matches!(want, egui::Shape::Mesh(_)), "{want:?}");
    let drawn = meshes_around(&out, box_);
    let [(mesh_at, mesh)] = &drawn[..] else {
        return Err(format!("{} meshes at the knob", drawn.len()).into());
    };
    assert!(*mesh == want, "not the handle's layer");
    assert!(*mesh_at < at, "the layer is painted over the knob");
    // the shade lies to the lower right: its mesh reaches past the knob there only
    let bounds = match mesh {
        egui::Shape::Mesh(m) => m.calc_bounds(),
        _ => egui::Rect::NOTHING,
    };
    assert!(bounds.max.x > box_.max.x && bounds.max.y > box_.max.y);
    assert!(bounds.min.x >= box_.min.x.round_to_pixels(ctx.pixels_per_point()) - 1.0);
    // dragged: pressed on the knob and held
    let _ = response(&ctx, pointer(disc.center, true), &mut add);
    let (out, _) = response(&ctx, idle(), &mut add);
    let (_, held) = knob(&out).ok_or("no knob while dragged")?;
    let outer = held.radius + held.stroke.width;
    let held_box = egui::Rect::from_center_size(held.center, egui::Vec2::splat(outer + outer));
    assert!(
        meshes_around(&out, held_box).is_empty(),
        "a layer under the dragged knob"
    );
    Ok(())
}

/// The slider's and the switch's knobs cast their shadows at rest, hovered and held, off and on,
/// where macOS' are stated, and none where its theme states none: disabled, and macOS 15's switch
/// in light (MAC-60.42 to MAC-60.44). The widgets cast what a knob states since the 0.8.3 spec's
/// E10; without that no mesh reaches past a knob.
#[test]
fn macos_knobs_cast_their_stated_shadows() -> TestResult {
    use super::motion::{Scene, enter, press};
    for (preset, switches) in [(Preset::MacosTahoe, true), (Preset::MacosMonterey, false)] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        for (is_switch, on, enabled) in [
            (false, false, true),
            (false, false, false),
            (true, false, true),
            (true, true, true),
            (true, true, false),
        ] {
            let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| {
                let (mut shown, mut value) = (on, 50.0);
                if is_switch {
                    ui.add(crate::switch::Switch::new(&mut shown).enabled(enabled))
                } else {
                    let slider = crate::slider::Slider::new(&mut value, 0.0..=100.0);
                    ui.add(slider.enabled(enabled))
                }
            });
            let (out, _) = scene.at(0.0, vec![]);
            let place = circles(&out).last().copied().ok_or("no knob")?.center;
            let steps = [
                (S::NONE, vec![]),
                (S::HOVER, enter(place)),
                (S::HOVER | S::PRESSED, press(place, true)),
            ];
            for (n, (state, events)) in (1_u8..).zip(steps) {
                let state = match (enabled, on) {
                    (false, _) => S::DISABLED,
                    (true, true) => state | S::CHECKED,
                    (true, false) => state,
                };
                let part = if is_switch {
                    r.switch.thumb(state)
                } else {
                    r.slider.thumb(state)
                };
                let what = format!("{preset:?}, switch {is_switch}, {state:?}");
                let stated = part.shadows.as_deref().is_some_and(|l| !l.is_empty());
                assert_eq!(stated, enabled && (switches || !is_switch), "{what}");
                let (out, response) = scene.at(1000.0 * f64::from(n), events);
                let knob = circles(&out).last().copied().ok_or("no knob")?;
                let size = egui::Vec2::splat(2.0 * knob.radius);
                let knob = egui::Rect::from_center_size(knob.center, size);
                let track = Parts::of(&response).and_then(|parts| parts.get("track"));
                // a track filled with a gradient is a mesh too
                let track = track.ok_or("no track")?.expand(1.0);
                let meshes: Vec<egui::Rect> = flat(&out.shapes)
                    .into_iter()
                    .filter_map(|shape| match shape {
                        egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
                        _ => None,
                    })
                    .collect();
                let cast = meshes
                    .iter()
                    .filter(|bounds| bounds.contains_rect(knob) && !track.contains_rect(**bounds))
                    .count();
                let found = format!("{what}: {meshes:?} round {knob:?}");
                assert_eq!(cast, usize::from(stated), "{found}");
            }
        }
    }
    Ok(())
}

/// kde-breeze whose button body and slider handle are `v` wide and tall, with corners of `v` and
/// one black layer blurred by `blur`: a corner as large as the box, which a widget's clip shows a
/// part of at most.
fn hostile_layers(v: f32, blur: f32) -> NtTheme {
    use native_theme_egui::native_theme::{
        ButtonRule, Color, Corners, PartPatch, ShadowLayer, SliderRule, ThemePatch,
    };
    let layer = ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur,
        spread: 0.0,
        color: Color::new(0.0, 0.0, 0.0, 0.5),
        inset: false,
    };
    let part = PartPatch::new()
        .min_size([Some(v), Some(v)])
        .corners(Corners::uniform(v))
        .shadows(Some(std::sync::Arc::from([layer])));
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(part.clone()))
        .slider(SliderRule::new().thumb(part));
    NtTheme::preset(Preset::KdeBreeze).with_patch(patch)
}

/// A fill under a line ends where the line's centre lies on the part's stated inset, moved
/// from where a line half its width in would end it (K215, probe FP): a line 1 wide whose
/// centre lies 0.75 in ends a fill under its whole width at 1.25, one under half its width at
/// 0.75; with no inset stated, at 1 and 0.5, as before; with no fill under the line, at the
/// edge.
#[test]
fn a_drawn_fill_ends_by_the_stated_inset() {
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(20.0, 10.0));
    let frame = egui::Frame::NONE
        .fill(egui::Color32::WHITE)
        .stroke(egui::Stroke::new(1.0, egui::Color32::BLACK));
    let drawn = crate::layers::Drawn::framed(rect, &frame);
    for (under, inset, want) in [
        (1.0, Some(0.75), 1.25),
        (0.5, Some(0.75), 0.75),
        (1.0, None, 1.0),
        (0.5, None, 0.5),
        (0.0, Some(0.75), 0.0),
    ] {
        let end = drawn.filled_to(under, inset).fill_end();
        assert!(
            (end - want).abs() < 1e-6,
            "{under} under, inset {inset:?}: {end}"
        );
    }
}

/// A hostile theme's huge corner, blurred a little or as much as it is large, is drawn in finite
/// time and space, as `a_hostile_theme_allocates_finite_space` asks of the lengths: the button and
/// the slider, whose box is the corner's; every mesh drawn lies at finite points.
#[test]
fn a_huge_blurred_corner_is_drawn_at_finite_points() {
    for v in [1.0e4, 1.0e6, 1.0e30, f32::MAX] {
        for blur in [4.0, v] {
            let ctx = installed(&hostile_layers(v, blur));
            for i in [1, 8] {
                for time in [0.0, 0.5] {
                    let (out, r) = response(&ctx, at(time), |ui| one_widget(ui, i));
                    assert!(r.rect.is_finite(), "{v}, {blur}, widget {i}: {:?}", r.rect);
                    for shape in flat(&out.shapes) {
                        if let egui::Shape::Mesh(m) = shape
                            && !m.is_empty()
                        {
                            let bounds = m.calc_bounds();
                            assert!(
                                bounds.is_finite(),
                                "{v}, {blur}, widget {i}: a mesh at {bounds:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
