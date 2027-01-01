//! D1: the alpha of the colour an icon is drawn in is laid once.

use native_theme::icons::{IconRole, IconSet};

use super::*;
use crate::widgets::tab_bar::scroll::ArrowIcon;

/// A tab bar's arrow is a mask in the button's text colour, whose alpha the
/// tint lays: under adwaita light, whose text is black at 0.8, the icon the
/// mask is made from holds no opacity of its own. Loaded in the text colour
/// it came in a group of opacity 0.8, and was drawn at 0.64.
#[test]
fn a_scroll_arrows_mask_holds_no_alpha() {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.icons.set = IconSet::Material;
    assert!(
        r.colors.window.foreground.is_some_and(|text| text.a < 1.0),
        "adwaita's text is opaque, so this proves nothing"
    );
    let arrow = ArrowIcon::load(&r, IconRole::NavForward, None);
    let Some(ArrowIcon::Svg(svg)) = arrow else {
        panic!("Material's arrow is no SVG");
    };
    let svg = String::from_utf8_lossy(&svg);
    assert!(!svg.contains("opacity"), "the mask holds an opacity: {svg}");
}
