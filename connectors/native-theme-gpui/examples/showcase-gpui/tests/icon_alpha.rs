//! D1: the alpha of the colour an icon is drawn in is laid once: by the mask's
//! tint where the chrome draws it, in the picture where the Icons page does.

use native_theme::Color;
use native_theme::icons::IconSet;

use crate::support::{for_a_mask, load_all_icons, load_gpui_icons, role_icon_masks};

/// Adwaita's light text, black at 0.8 of full alpha, which every icon of a
/// system set is loaded in under it.
const TEXT: [u8; 4] = [0, 0, 6, 0xcc];

fn text() -> Color {
    let [r, g, b, a] = TEXT;
    Color::from_srgb8(r, g, b, a)
}

/// The group core lays a translucent colour's alpha over an SVG with.
fn faded(svg: &[u8]) -> bool {
    String::from_utf8_lossy(svg).contains("<g opacity=\"0.800\">")
}

/// A mask is loaded in the colour made opaque where a system set is loaded in
/// a translucent one, and as the picture is where nothing else is asked:
/// without it the mask held the alpha its tint lays again.
#[test]
fn a_mask_is_loaded_in_the_opaque_colour_of_a_system_set() {
    let opaque = Some(text().with_alpha(1.0));
    for set in [
        IconSet::Freedesktop,
        IconSet::SfSymbols,
        IconSet::SegoeFluent,
    ] {
        assert_eq!(for_a_mask(set, Some(text())), opaque, "{set:?}");
        assert_eq!(for_a_mask(set, opaque), None, "{set:?}, an opaque colour");
        assert_eq!(for_a_mask(set, None), None, "{set:?}, no colour");
    }
    for set in [IconSet::Material, IconSet::Lucide] {
        assert_eq!(for_a_mask(set, Some(text())), None, "{set:?}");
    }
}

/// The installed icon theme's icons, loaded in a translucent text colour: no
/// mask the chrome tints in that colour holds its alpha, role icons and the
/// gallery's. Without an icon theme nothing is loaded, and the test above
/// stands alone.
#[cfg(target_os = "linux")]
#[test]
fn a_freedesktop_mask_holds_no_alpha() {
    let set = IconSet::Freedesktop;
    let roles = load_all_icons(set, None, Some(text()), None);
    let masks = role_icon_masks(&roles, set, None, Some(text()), None);
    assert_eq!(masks.len(), roles.len());
    for ((role, _, _), mask) in roles.iter().zip(&masks) {
        assert!(
            !mask.svg.as_deref().is_some_and(faded),
            "{role:?}'s mask holds the text's alpha, which its tint lays again"
        );
    }
    let (gallery, masks) = load_gpui_icons(Some(set), None, Some(text()), None);
    assert_eq!(masks.len(), gallery.len());
    for ((name, ..), mask) in gallery.iter().zip(&masks) {
        assert!(
            !mask.svg.as_deref().is_some_and(faded),
            "{name}'s mask holds the text's alpha, which its tint lays again"
        );
    }
}
