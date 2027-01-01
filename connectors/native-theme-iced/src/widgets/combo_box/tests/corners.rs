//! An editable box's corners, `combo_box.edit_field`'s.

use std::sync::Arc;

use native_theme::{Corners, FocusIndicator, FocusKind, InputRule, PartPatch, Stroke};

use super::super::corners::edit_corners;
use super::*;

const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);

/// A red ring 2 wide from the edge.
fn red_ring() -> FocusIndicator {
    FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        Stroke::uniform(0.0, native_theme::Color::TRANSPARENT),
        0.0,
        None,
        None,
    )
}

/// kde-breeze with a red, square text field without a line, a plain box of
/// corners 3, and the ring round an editable box's arrow and round the rest
/// grown from the box's corners; its own corners `own`, those of a field
/// under the pointer 1 more.
fn made_up(own: Option<f32>) -> ResolvedTheme {
    let field = PartPatch::new()
        .fill(native_theme::Paint::solid(RED))
        .stroke(Stroke::uniform(0.0, native_theme::Color::TRANSPARENT))
        .corners(Corners::NONE);
    let plain = PartPatch::new().corners(Corners::uniform(3.0));
    let mut patch = ThemePatch::new()
        .input(InputRule::new().field(field))
        .combo_box(ComboBoxRule::new().field(plain));
    for (state, more) in [(WidgetState::NONE, 0.0), (WidgetState::HOVER, 1.0)] {
        if let Some(own) = own {
            let own = PartPatch::new().corners(Corners::uniform(own + more));
            patch = patch.combo_box(ComboBoxRule::new().states(state).edit_field(own));
        }
    }
    let mut r = kde();
    r.apply_patch(&patch);
    r.combo_box.edit_focus = Some(red_ring());
    r.combo_box.edit_arrow_focus = Some(red_ring());
    r
}

/// The box and the rings of its parts have the corners the theme states for
/// an editable one, else the plain box's 3; each state its own; the box
/// keeps the text field's fill. With the text field's own corners every
/// ring's radius is 0, and the box's first pixel red.
#[test]
fn an_editable_box_has_its_own_corners() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    for (own, rest, hover) in [(Some(12.0), 12.0, 13.0), (None, 3.0, 3.0)] {
        let r = made_up(own);
        for (state, radius) in [
            (WidgetState::NONE, rest),
            (WidgetState::HOVER, hover),
            (WidgetState::FOCUSED, rest),
            (WidgetState::DISABLED, rest),
        ] {
            let corners = edit_corners(&r, state).map(|(corners, _)| corners);
            assert_eq!(corners, Some(Corners::uniform(radius)), "{state:?}");
        }
        let combo = combo_box(&r, &options, "", &typed, &picked)?;
        let parts = combo.parts.ok_or("no rings of its parts")?;
        for ring in [parts.text.0, parts.arrow] {
            assert_eq!(ring.ok_or("no ring")?.radius, rest, "{own:?}");
        }
        let mut window = Window::new(framed(combo, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let shot = shot(&mut window);
        // A corner of 3 covers a trace of its first pixel.
        let corner = px(&shot, at.x + 0.5, at.y + 0.5).ok_or("no pixel")?;
        assert!(corner.iter().all(|channel| *channel > 230), "{own:?}");
        let inside = px(&shot, at.x + 60.0, at.y + 2.5);
        assert_eq!(inside, Some([255, 0, 0]), "{own:?}");
    }
    Ok(())
}

/// A box of its own corners on the continuous curve is drawn as in a theme
/// whose text field has those, the curve among them: as the circular one it
/// is drawn otherwise. Its radius alone taken from the theme, the two
/// curves' boxes are the same.
#[test]
fn its_own_corners_bring_their_curve() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let with = |corners: Corners, of_text_field: bool| {
        let own = PartPatch::new().corners(corners);
        let mut patch = ThemePatch::new().combo_box(ComboBoxRule::new().edit_field(own.clone()));
        if of_text_field {
            patch = patch.input(InputRule::new().field(own));
        }
        let mut r = made_up(None);
        r.apply_patch(&patch);
        r
    };
    let mut drawn = Vec::new();
    for r in [
        with(Corners::continuous(12.0), false),
        with(Corners::continuous(12.0), true),
        with(Corners::uniform(12.0), false),
    ] {
        let combo = combo_box(&r, &options, "", &typed, &picked)?;
        let mut window = Window::new(framed(combo, None), SIZE)?;
        // The curve is drawn where the window's scale is stated.
        drawn.push(crate::scale::with_scale(Some(1.0), || shot(&mut window)));
    }
    let [own, text_fields, circular] = drawn.as_slice() else {
        return Err("three boxes".into());
    };
    assert!(own == text_fields, "the text field's corners show");
    assert!(own != circular, "the curve is lost");
    Ok(())
}

/// Where the theme states no ring for an editable box, the plain box's
/// follows the editable one's corners: 12, where `combo_box.field`'s are 3.
#[test]
fn the_plain_boxs_ring_follows_its_own_corners() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let mut r = made_up(Some(12.0));
    r.combo_box.edit_focus = None;
    r.combo_box.edit_arrow_focus = None;
    for state in [WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE] {
        let ringed = PartPatch::new().focus(Some(Arc::new(red_ring())));
        r.apply_patch(
            &ThemePatch::new().combo_box(ComboBoxRule::new().states(state).field(ringed)),
        );
    }
    let combo = combo_box(&r, &options, "", &typed, &picked)?;
    let (ring, key_ring) = combo.field.rings();
    for ring in [ring, key_ring] {
        assert_eq!(ring.ok_or("no ring")?.radius, 12.0);
    }
    Ok(())
}
