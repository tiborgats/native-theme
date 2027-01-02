//! A button's named icon whose one colour is its own, on a fill of the
//! button's variant.

use native_theme::icons::IconSet;
use native_theme::{ButtonQuery, ButtonVariant};

use super::*;
use crate::icon_fixture::{Child, follow_color_scheme, in_child, run, write_scalable_theme};
use crate::icons::{ThemeIcons, WidgetIcons};
use crate::widgets::{Button, ButtonLook};

/// A trash can in the scheme's negative text, as Breeze's (test data).
const TRASH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><style type="text/css" id="current-color-scheme">.ColorScheme-Text { color:#232629; }.ColorScheme-NegativeText { color:#da4453; }</style></defs><path style="fill:currentColor" d="M2 2h12v12H2z" class="ColorScheme-NegativeText"/></svg>"#;

/// Each button of the window, and whether its icon is an image in its own
/// colour: on the standard button's fill and on a flat one, which has none,
/// as Breeze draws it, and on no variant's own.
const BUTTONS: [(&str, &str, ButtonVariant, bool); 4] = [
    ("standard", "standard-icon", ButtonVariant::Standard, true),
    ("flat", "flat-icon", ButtonVariant::Flat, true),
    ("primary", "primary-icon", ButtonVariant::Primary, false),
    (
        "destructive",
        "destructive-icon",
        ButtonVariant::Destructive,
        false,
    ),
];

/// Under kde-breeze a destructive button's trash can is a mask in its
/// label's colour, and so is a primary one's: in its own red it is the
/// destructive button's fill, and cannot be seen.
#[gpui::test]
fn a_named_icon_on_a_variants_fill_takes_the_labels_colour(cx: &mut TestAppContext) {
    const NAME: &str =
        "widgets::tests::icon_on_fill::a_named_icon_on_a_variants_fill_takes_the_labels_colour";
    if !in_child() {
        let ran = run(NAME, Child::kde("trash"), |icons| {
            write_scalable_theme(icons, "trash", &[("edit-delete", TRASH)])?;
            follow_color_scheme(icons, "trash")
        });
        assert!(ran.is_ok(), "{ran:?}");
        return;
    }
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.icons.set = IconSet::Freedesktop;
    r.icons.theme = Some("trash".into());
    let handle = WidgetIcons::new();
    let _assets = handle.assets(());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .gap(px(8.))
                .children(BUTTONS.map(|(id, _, variant, _)| {
                    Button::new(id)
                        .variant(variant)
                        .icon(gpui_component::IconName::Delete)
                }))
                .into_any_element()
        }),
    );
    cx.update(|_, cx| {
        handle.install(cx);
        handle.set_essentials(Vec::new(), cx);
        handle.set_theme_icons(ThemeIcons::from(&r), cx);
    });
    repaint(cx);
    for (id, place, variant, own) in BUTTONS {
        let at = bounds(cx, place);
        let images = cx.update(|window, _| {
            let at = at.scale(window.scale_factor());
            scene_read::scene_images(window)
                .into_iter()
                .filter(|(image, _)| at.contains(&image.center()))
                .count()
        });
        assert_eq!(images, usize::from(own), "{id}: the images in its icon");
        if variant == ButtonVariant::Destructive {
            let look = ButtonLook::of(&r, ButtonQuery::from(variant), false);
            assert!(
                look.as_ref().is_ok_and(|look| look.icon == look.label),
                "{id}: the mask's colour is the label's: {look:?}"
            );
        }
    }
}
