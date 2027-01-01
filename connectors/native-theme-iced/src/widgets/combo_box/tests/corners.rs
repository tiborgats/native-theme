//! An editable box's corners, `combo_box.edit_field`'s.

use native_theme::{Corners, FocusIndicator, FocusKind, InputRule, PartPatch, Stroke};

use super::super::corners::with_edit_corners;
use super::*;

const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);

/// kde-breeze with a red, square text field without a line, a plain box of
/// corners 3, and the ring round an editable box's arrow and round the rest
/// grown from the box's corners; its own corners `own`, those of a field
/// under the pointer 1 more.
fn made_up(own: Option<f32>) -> ResolvedTheme {
    let none = Stroke::uniform(0.0, native_theme::Color::TRANSPARENT);
    let field = PartPatch::new()
        .fill(native_theme::Paint::solid(RED))
        .stroke(none.clone())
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
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        none,
        0.0,
        None,
        None,
    );
    r.combo_box.edit_focus = Some(ring.clone());
    r.combo_box.edit_arrow_focus = Some(ring);
    r
}

/// The box and the rings of its parts have the corners the theme states for
/// an editable one, else the plain box's 3; each state its own; the text
/// field beside it stays square, and the box keeps its fill. Without the
/// reader every radius is the text field's 0, and the box's first pixel red.
#[test]
fn an_editable_box_has_its_own_corners() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    for (own, rest, hover) in [(Some(12.0), 12.0, 13.0), (None, 3.0, 3.0)] {
        let r = made_up(own);
        let theme = with_edit_corners(&r);
        for (state, radius) in [
            (WidgetState::NONE, rest),
            (WidgetState::HOVER, hover),
            (WidgetState::FOCUSED, rest),
            (WidgetState::DISABLED, rest),
        ] {
            let field = theme.input.field(state);
            assert_eq!(crate::radius_of(&field), Some(radius), "{state:?}");
            assert_eq!(field.fill, r.input.field(state).fill);
        }
        let text_field = crate::radius_of(&r.input.field(WidgetState::NONE));
        assert_eq!(text_field, Some(0.0));
        let combo = combo_box(&r, &options, "", &typed, &picked)?;
        let parts = combo.parts.ok_or("no rings of its parts")?;
        for ring in [parts.text.0, parts.arrow] {
            assert_eq!(ring.ok_or("no ring")?.radius, rest, "{own:?}");
        }
        let mut window = Window::new(framed(combo, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let shot = shot(&mut window);
        assert_eq!(px(&shot, at.x + 0.5, at.y + 0.5), Some([255; 3]), "{own:?}");
        let inside = px(&shot, at.x + 60.0, at.y + 2.5);
        assert_eq!(inside, Some([255, 0, 0]), "{own:?}");
    }
    Ok(())
}

/// A theme whose editable box has the text field's corners is taken as it
/// is, not copied at every view.
#[test]
fn the_text_fields_own_corners_copy_no_theme() {
    let mut r = kde();
    let same = PartPatch::new().corners(Corners::uniform(5.0));
    r.apply_patch(
        &ThemePatch::new()
            .input(InputRule::new().field(same.clone()))
            .combo_box(ComboBoxRule::new().field(same)),
    );
    let theme = with_edit_corners(&r);
    assert!(matches!(theme, std::borrow::Cow::Borrowed(_)));
}
