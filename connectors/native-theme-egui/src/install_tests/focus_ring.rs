//! The focus ring as the 0.8.4 spec's §2.1 states it: on a control's `container`, and its
//! time-out after a key.

use native_theme::{
    CheckboxRule, CornerRadius, Corners, FocusKind, PartPatch, RadioRule, ThemePatch, WidgetState,
};

use super::{TestResult, magenta_ring, patched_ring_harness};
use crate::plugin::{PartRing, RingCorners};
use crate::{Note, Role, RoleVariant};

/// A ring stated on `checkbox.container` and on `radio.container` is the scope's ring in place of
/// the indicator's, which kde-breeze states, with the container's corners; concentric corners,
/// which need what holds the control, are noted at their home and the ring is none; the line
/// kde-breeze states on a container leaves the indicator its ring. Without the container's read
/// every ring here is the indicator's.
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

    let (ctx, atlas, _) = patched_ring_harness(patch(CornerRadius::Uniform(5.0)))?;
    for (role, variant) in roles.into_iter().flat_map(|r| variants.map(|v| (r, v))) {
        let rings = atlas.scheme(ctx.theme()).part_rings(role, variant);
        for ring in [rings.pointer, rings.keyboard] {
            let PartRing::Own(Some(ring)) = ring else {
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
        assert_eq!(rings.keyboard, PartRing::Own(None), "{role:?}");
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
        assert!(
            matches!(rings.keyboard, PartRing::Own(Some(ring)) if ring.around.is_none()),
            "{role:?}: {:?}",
            rings.keyboard
        );
    }
    Ok(())
}
