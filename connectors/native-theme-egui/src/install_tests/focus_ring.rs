//! The focus ring as the 0.8.4 spec's §2.1 states it: on a control's `container`, and its
//! time-out after a key.

use std::sync::Arc;
use std::time::Duration;

use native_theme::{
    ButtonRule, CheckboxRule, Color, CornerRadius, Corners, FocusIndicator, FocusKind,
    FocusTrigger, PartPatch, Preset, RadioRule, Stroke, ThemePatch, WidgetState,
};

use super::{
    TestResult, key_event, magenta_ring, pass, patched_ring_harness, ring_harness_on,
    triggered_ring,
};
use crate::plugin::{PartRing, RingCorners};
use crate::{Note, Role, RoleVariant};

mod motion;

/// A ring stated on `checkbox.container` and on `radio.container` is the scope's ring round the
/// whole control, with the container's corners, beside the indicator's, which kde-breeze states;
/// concentric corners, which need what holds the control, are noted at their home and that ring is
/// none; the line kde-breeze states on a container is no such ring. Without the container's read
/// there is none round the whole.
#[test]
fn a_ring_on_the_container_is_the_scope_s() -> TestResult {
    let patch = |radius| {
        let part = PartPatch::new()
            .corners(Corners {
                radius,
                ..Corners::NONE
            })
            .focus(magenta_ring(FocusKind::Ring, 3.0, 1.0));
        ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::FOCUSED)
                    .container(part.clone()),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::FOCUSED)
                    .container(part),
            )
    };
    let roles = [Role::Checkbox, Role::Radio];
    let variants = [RoleVariant::Normal, RoleVariant::Selected];
    let own = |ring: PartRing| matches!(ring, PartRing::Own(Some(ring)) if ring.around.is_none());

    let (ctx, atlas, _) = patched_ring_harness(patch(CornerRadius::Uniform(5.0)))?;
    for (role, variant) in roles.into_iter().flat_map(|r| variants.map(|v| (r, v))) {
        let rings = atlas.scheme(ctx.theme()).part_rings(role, variant);
        assert!(own(rings.keyboard), "{role:?} {variant:?}: the indicator's");
        for ring in rings.whole {
            let Some(ring) = ring else {
                return Err(format!("{role:?} {variant:?}: {ring:?}").into());
            };
            assert_eq!(ring.stroke.width, 3.0, "{role:?} {variant:?}");
            assert_eq!(
                ring.around,
                Some(RingCorners::Radii([5.0; 4])),
                "{role:?} {variant:?}"
            );
        }
    }

    let concentric = CornerRadius::Concentric {
        inset: 2.0,
        min_radius: 1.0,
    };
    let (ctx, atlas, _) = patched_ring_harness(patch(concentric))?;
    for (role, widget) in roles.into_iter().zip(["checkbox", "radio"]) {
        let rings = atlas
            .scheme(ctx.theme())
            .part_rings(role, RoleVariant::Normal);
        assert_eq!(rings.whole, [None; 2], "{role:?}");
        assert!(own(rings.keyboard), "{role:?}: the indicator's");
        for at in ["FOCUSED", "FOCUS_VISIBLE"] {
            let home = format!("{widget}.container({at}).corners");
            assert!(
                atlas
                    .notes()
                    .iter()
                    .any(|note| matches!(note, Note::Unmapped { path } if *path == home)),
                "{home} noted unmapped"
            );
        }
    }

    let (ctx, kde, _) = patched_ring_harness(ThemePatch::new())?;
    for role in roles {
        let rings = kde
            .scheme(ctx.theme())
            .part_rings(role, RoleVariant::Normal);
        assert!(own(rings.keyboard), "{role:?}: {:?}", rings.keyboard);
        assert_eq!(rings.whole, [None; 2], "{role:?}");
    }
    Ok(())
}

/// Where the container states the control's focus and the indicator says nothing of it (adwaita's),
/// the scheme's ring is not drawn beside what the container states: none at all, a line under the
/// label, which the widgets crate draws, or a fill, which nothing draws and a note names at its
/// home. Without the container's read each has the scheme's ring, and the fill no note.
#[test]
fn a_container_s_focus_that_is_no_ring_has_no_ring_beside_it() -> TestResult {
    let always = Some(FocusTrigger::Always);
    let roles = [(Role::Checkbox, "checkbox"), (Role::Radio, "radio")];
    for (focus, noted) in [
        (None, false),
        (
            triggered_ring(FocusKind::Underline, 1.0, 2.0, always),
            false,
        ),
        (magenta_ring(FocusKind::Fill, 3.0, 1.0), true),
    ] {
        let part = PartPatch::new().focus(focus.clone());
        let patch = ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::FOCUSED)
                    .container(part.clone()),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::FOCUSED)
                    .container(part),
            );
        let (ctx, atlas, _) = ring_harness_on(Preset::Adwaita, patch)?;
        for (role, widget) in roles {
            for variant in [RoleVariant::Normal, RoleVariant::Selected] {
                let rings = atlas.scheme(ctx.theme()).part_rings(role, variant);
                for ring in [rings.pointer, rings.keyboard] {
                    assert_eq!(ring, PartRing::Own(None), "{role:?} {variant:?}: {focus:?}");
                }
                assert_eq!(rings.whole, [None; 2], "{role:?} {variant:?}: {focus:?}");
            }
            for at in ["FOCUSED", "FOCUS_VISIBLE"] {
                let home = format!("{widget}.container({at}).focus.kind");
                let named = atlas
                    .notes()
                    .iter()
                    .any(|note| matches!(note, Note::Unmapped { path } if *path == home));
                assert_eq!(named, noted, "{home}: {focus:?}");
            }
        }
    }

    let (ctx, adwaita, _) = ring_harness_on(Preset::Adwaita, ThemePatch::new())?;
    for (role, _) in roles {
        let rings = adwaita
            .scheme(ctx.theme())
            .part_rings(role, RoleVariant::Normal);
        assert_eq!(rings.keyboard, PartRing::Global, "the premise: {role:?}");
    }
    Ok(())
}

/// kde-breeze whose buttons, and so a widget in no scope, are ringed 3 wide in magenta, for
/// `timeout` after a key where given.
fn timed(timeout: Option<u32>) -> ThemePatch {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(3.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        1.0,
        None,
        None,
    );
    ring.timeout_ms = timeout;
    ThemePatch::new().button(
        ButtonRule::new()
            .states(WidgetState::FOCUSED)
            .body(PartPatch::new().focus(Some(Arc::new(ring)))),
    )
}

/// A pass at `time` with `events`: whether the magenta ring is in it, and how long until the
/// repaint it asks for.
fn pass_at(
    ctx: &egui::Context,
    (time, events): (f64, Vec<egui::Event>),
    add: impl FnMut(&mut egui::Ui),
) -> (bool, Duration) {
    let input = egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    let out = pass(ctx, input, add);
    let stroke = egui::Stroke::new(3.0, egui::Color32::from_rgb(255, 0, 255));
    let ringed = out
        .shapes
        .iter()
        .any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke == stroke));
    let delay = out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(Duration::MAX, |v| v.repaint_delay);
    (ringed, delay)
}

fn press(key: egui::Key) -> Vec<egui::Event> {
    vec![key_event(key, egui::Modifiers::NONE)]
}

/// The ring of a focus Tab gave is there for its 3000 ms after the last key press and gone from
/// then on, and back at the next key, a modifier alone none; one repaint is asked for at the
/// moment it goes and none after it. Under a theme that states no time it stays, and no repaint
/// is asked for. Without the time-out the ring is there at 4 s; were a repaint asked for in each
/// pass, the delays would be zero.
#[test]
fn a_ring_goes_its_time_after_the_last_key_and_comes_back() -> TestResult {
    let gone = (false, Duration::MAX);
    let mut add = |ui: &mut egui::Ui| {
        let _ = ui.button("button");
    };
    let (ctx, _, _) = patched_ring_harness(timed(Some(3000)))?;
    let mut at = |time, events| pass_at(&ctx, (time, events), &mut add);
    let _ = at(0.0, vec![]);
    assert!(at(1.0, press(egui::Key::Tab)).0, "the key's own pass");
    // the passes egui asks for after a key
    let _ = at(1.0, vec![]);
    let _ = at(1.0, vec![]);
    assert_eq!(at(2.0, vec![]), (true, Duration::from_secs(2)));
    assert_eq!(at(3.5, vec![]), (true, Duration::from_millis(500)));
    assert_eq!(at(4.0, vec![]), gone, "3 s after the key");
    assert_eq!(at(9.0, vec![]), gone);
    // a modifier alone is no key
    assert!(!at(10.0, press(egui::Key::ControlLeft)).0);
    // another key, and one more before the time is out
    assert!(at(11.0, press(egui::Key::A)).0, "the next key");
    assert!(at(13.0, press(egui::Key::A)).0);
    let _ = at(13.0, vec![]);
    let _ = at(13.0, vec![]);
    assert_eq!(at(14.5, vec![]), (true, Duration::from_millis(1500)));
    assert_eq!(at(16.0, vec![]), gone);

    let (ctx, _, _) = patched_ring_harness(timed(None))?;
    let mut at = |time, events| pass_at(&ctx, (time, events), &mut add);
    let _ = at(0.0, vec![]);
    assert!(at(1.0, press(egui::Key::Tab)).0);
    let _ = at(1.0, vec![]);
    let _ = at(1.0, vec![]);
    assert_eq!(at(100.0, vec![]), (true, Duration::MAX), "no time stated");
    Ok(())
}

/// A text field's ring after a click alone has had no key and stays past its 3000 ms
/// (gnome-black-box.md GN-32); a key pressed then starts the time, and the next one brings the
/// ring back. Were the time counted for a focus a key brought alone, the ring would be there 9 s
/// after the letter.
#[test]
fn a_clicked_field_s_ring_stays_until_a_key_starts_its_time() -> TestResult {
    let (ctx, _, _) = patched_ring_harness(timed(Some(3000)))?;
    let mut text = String::new();
    let mut rect = egui::Rect::NOTHING;
    let mut at = |time, events| {
        let shown = pass_at(&ctx, (time, events), |ui| {
            rect = ui.text_edit_singleline(&mut text).rect;
        });
        (shown.0, rect.center())
    };
    let (ringed, pos) = at(0.0, vec![]);
    assert!(!ringed);
    for (time, pressed) in [(1.0, true), (1.1, false)] {
        let button = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = at(time, vec![egui::Event::PointerMoved(pos), button]);
    }
    assert!(at(1.2, vec![]).0, "the click's ring");
    assert!(at(9.0, vec![]).0, "a click alone: past its time");
    assert!(at(10.0, press(egui::Key::A)).0);
    assert!(at(12.9, vec![]).0, "within its time after the key");
    assert!(!at(19.0, vec![]).0, "past its time after the key");
    assert!(at(20.0, press(egui::Key::A)).0, "the next key");
    Ok(())
}
