//! The chrome's icons: each in its square, whatever its own shape.

use super::*;

/// The chrome's buttons that show an icon alone, each with its `.icon` element.
const CHROME_ICON_BUTTONS: [&str; 5] = [
    "chrome.toolbar.command_palette",
    "chrome.toolbar.reload_theme",
    "chrome.toolbar.preferences",
    "chrome.status_bar.toggle",
    "chrome.page_tabs.menu",
];

/// The pictures painted inside `place`.
fn pictures_in(harness: &Harness<'_, App>, place: egui::Rect) -> Vec<egui::Rect> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(s) if s.brush.is_some() && place.contains_rect(s.rect) => {
                Some(s.rect)
            }
            _ => None,
        })
        .collect()
}

/// Whether `picture`, served twice as long as it is across ([`Unsquare`]), is drawn as long as
/// `square` in the middle of it, a pixel's rounding apart.
fn in_the_middle(picture: egui::Rect, square: egui::Rect, wide: bool) -> bool {
    let (long, across) = if wide {
        (picture.width(), picture.height())
    } else {
        (picture.height(), picture.width())
    };
    let half = |a: f32, b: f32| (a - b).abs() <= 0.51;
    let middle = picture.center() - square.center();
    half(long, square.width())
        && half(across, (square.width() / 2.0).floor())
        && half(middle.x, 0.0)
        && half(middle.y, 0.0)
}

/// The chrome's icon buttons, the toolbar's three, the status bar's side-panel toggle and the
/// Pages menu's caret, lay their icon in the square of its stated size (`demo::in_icon_square`),
/// where `chrome::place_icon` places it, whatever the picture's own shape: under [`TEST_PRESET`]
/// with the bundled Material set, every SVG served wider than it is tall, then taller than wide
/// ([`Unsquare`]), each button is the size it is with its square icon, and the picture stands in
/// the middle of the place recorded. Laid as the button's own image, the button took the
/// picture's shape: narrower or lower than with a square icon.
#[test]
fn the_chromes_buttons_lay_an_icon_of_any_shape_in_its_square() {
    let theme = egui::Theme::Light;
    let mut square = open_page(Page::Basic, theme);
    square.state_mut().settings.icon = IconSetChoice::Material;
    square.run_steps(SETTLE);
    let mut misses = Vec::new();
    for wide in [true, false] {
        let mut harness = open_page(Page::Basic, theme);
        harness
            .ctx
            .add_image_loader(std::sync::Arc::new(Unsquare { wide }));
        harness.ctx.forget_all_images();
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        for id in CHROME_ICON_BUTTONS {
            let (want, got) = (place_of(&square, id), place_of(&harness, id));
            if !(near(want.width(), got.width()) && near(want.height(), got.height())) {
                misses.push(format!("{id}, wide {wide}: {got:?}, square {want:?}"));
            }
            let icon = place_of(&harness, &format!("{id}.icon"));
            match pictures_in(&harness, got)[..] {
                [picture] if in_the_middle(picture, icon, wide) => {}
                ref drawn => misses.push(format!("{id}, wide {wide}: {drawn:?} in {icon:?}")),
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The side-panel toggle's icon, where the theme states no colour for a flat button's icon, is
/// loaded in the colour the toggle letters a label in (`chrome::toggle_label_colour`): under
/// [`TEST_PRESET`], which states none, with the bundled Material set, the open toggle's picture
/// is the one tinted in egui's selected button's text, on whose fill it stands, and the closed
/// one's the one tinted in `button.label(NONE; variant=Flat).color`. Loaded in the status bar's
/// text, both are another picture.
#[test]
fn the_side_toggles_icon_falls_back_to_its_label() -> Result<(), String> {
    use native_theme_egui::icons::{IconKey, custom_icon_to_image};
    const ID: &str = "chrome.status_bar.toggle.icon";
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = open_page(Page::Basic, theme);
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        let selected = scope_style_under(
            &harness,
            native_theme_egui::Role::Button,
            RoleVariant::Selected,
            theme,
        )?
        .visuals
        .selection
        .stroke
        .color;
        let r = (harness.state().atlas.shown(&harness.ctx))
            .cloned()
            .ok_or("no 0.8.0 theme is installed")?;
        let flat =
            native_theme_egui::text_color_of(&r.button.label(native_theme::ButtonQuery::flat()))
                .ok_or("no flat label colour is stated")?;
        let size = r.icons.sizes.small.ok_or("no small icon size")?;
        for (open, want) in [(true, selected), (false, flat)] {
            assert_eq!(
                crate::chrome::toggle_icon_colour(Some(&r), open, (false, false)),
                None,
                "{TEST_PRESET} {theme:?} states an icon colour, so this test proves nothing"
            );
            harness.state_mut().side_panel_visible = open;
            harness.remove_cursor();
            harness.run_steps(SETTLE);
            let bar = scope_style_under(
                &harness,
                native_theme_egui::Role::StatusBar,
                RoleVariant::Normal,
                theme,
            )?
            .visuals
            .text_color();
            assert_ne!(
                bar, want,
                "{theme:?}, open {open}: the bar's text is the label's"
            );
            let (set, icon_theme) = harness.state().chosen_icons();
            let mut key = IconKey::name("panel-left", set).size(size).tint(want);
            if let Some(name) = icon_theme.as_deref() {
                key = key.icon_theme(name);
            }
            let image =
                custom_icon_to_image(&harness.ctx, &crate::demo::ChromeIcon::PanelLeft, &key)
                    .ok_or("the set has no panel icon")?;
            let side = (harness.ctx.pixels_per_point() * size).round() as u32;
            let hint = egui::SizeHint::Size {
                width: side,
                height: side,
                maintain_aspect_ratio: false,
            };
            let source = image.source(&harness.ctx).clone();
            let loaded = match source.load(&harness.ctx, egui::TextureOptions::default(), hint) {
                Ok(egui::load::TexturePoll::Ready { texture }) => texture.id,
                Ok(egui::load::TexturePoll::Pending { .. }) => {
                    return Err("the icon is not loaded yet".to_owned());
                }
                Err(error) => return Err(format!("the icon is not loaded: {error}")),
            };
            let place = place_of(&harness, ID);
            let painted: Vec<egui::TextureId> = (harness.output().shapes.iter())
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(s) if place.expand(1.0).contains_rect(s.rect) => {
                        s.brush.as_ref().map(|brush| brush.fill_texture_id)
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                painted,
                [loaded],
                "{theme:?}, open {open}: the icon is not loaded in {want:?}"
            );
        }
    }
    Ok(())
}

/// The theme error's card, where the theme states no message (`chrome::theme_error_banner`), lays
/// its icon in the square of `icons.sizes.small`, as the message does
/// (`the_messages_icon_keeps_its_shape_in_its_square`): under [`TEST_PRESET`], which states none,
/// with the bundled Material set's `IconRole::DialogError` served square, then wider than it is
/// tall and taller than wide ([`Unsquare`]), the text starts where it does beside the square icon.
/// Added as egui's `Image` alone, the icon took its own shape's room, and the text started where
/// that shape ended.
#[test]
fn the_error_cards_icon_keeps_its_shape_in_its_square() -> Result<(), String> {
    use native_theme::{PartStated, StatusKind};
    let shown = |wide: Option<bool>| -> Result<(egui::Rect, egui::Rect, egui::Rect), String> {
        let mut harness = open_page(Page::Basic, egui::Theme::Light);
        if let Some(wide) = wide {
            harness
                .ctx
                .add_image_loader(std::sync::Arc::new(Unsquare { wide }));
            harness.ctx.forget_all_images();
        }
        let states_one = harness
            .state()
            .atlas
            .shown(&harness.ctx)
            .ok_or("no 0.8.0 theme is installed")?
            .message
            .parts(StatusKind::Error)
            .container
            .stated
            != PartStated::default();
        if states_one {
            return Err(format!("{TEST_PRESET} states a message: no card is drawn"));
        }
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.state_mut().theme_error = Some("a theme error".to_owned());
        harness.run_steps(SETTLE);
        let records = harness.state().registry.records();
        let place = |kind: &str| {
            records
                .iter()
                .find(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .ok_or_else(|| format!("wide {wide:?}: no {kind} recorded"))
        };
        let (card, text) = (place("theme error")?, place("theme error text")?);
        match pictures_in(&harness, card)[..] {
            [picture] => Ok((card, text, picture)),
            ref drawn => Err(format!("wide {wide:?}: one picture, {drawn:?}")),
        }
    };
    let from = |rect: egui::Rect, card: egui::Rect| rect.translate(-card.min.to_vec2());
    let (card, text, square) = shown(None)?;
    let square = from(square, card);
    let mut misses = Vec::new();
    for wide in [true, false] {
        let (got_card, got_text, picture) = shown(Some(wide))?;
        let (want, got) = (from(text, card), from(got_text, got_card));
        if !near_rect(want, got) {
            misses.push(format!("wide {wide}: the text {got:?}, {want:?}"));
        }
        let picture = from(picture, got_card);
        if !in_the_middle(picture, square, wide) {
            misses.push(format!("wide {wide}: drawn {picture:?}, {square:?}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}
