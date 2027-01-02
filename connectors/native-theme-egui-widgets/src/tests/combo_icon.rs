//! The leading icon of a row of a drop-down's open list, `combo_box.item_icon`,
//! `combo_box.item_icon_text_gap` and `combo_box.item_icon_room`
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K993, K1282).

use super::*;

use native_theme_egui::native_theme::{
    ComboBoxRule, Edges, MotionPreference, PartPatch, ThemePatch,
};

use crate::combo_box;

/// An icon of a texture of its own, in egui's default fit, which a texture of a given size does not
/// have by itself (`egui-0.38.1/src/widgets/image.rs`, `Image::new`): no size of the application's.
fn icon() -> egui::Image<'static> {
    let texture = egui::TextureId::User(1);
    egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
        .fit_to_fraction(egui::Vec2::splat(1.0))
}

/// What a list of three rows drew, the second one without an icon and the third with `icon`.
struct Drawn {
    plain: egui::Rect,
    row: egui::Rect,
    icon: egui::Rect,
    tint: egui::Color32,
    text: f32,
    /// The gap egui keeps in the list's style.
    spacing: f32,
}

fn drawn(theme: &NtTheme, enabled: bool, icon: &egui::Image<'static>) -> Result<Drawn, String> {
    let ctx = installed_atlas(&atlas_of(theme, |c| {
        c.with_motion(MotionPreference::Reduced)
    }));
    let mut laid = None;
    let mut add = |ui: &mut egui::Ui| {
        let list = native_theme_egui::role_modifier(ui, Role::ComboBoxList, RoleVariant::Normal);
        if let Some(list) = list {
            let mut style = (**ui.style()).clone();
            list.apply(&mut style);
            ui.set_style(style);
        }
        let _ = combo_box::row(ui, true, "Alpha");
        let plain = combo_box::row(ui, false, "Bravo").rect;
        if !enabled {
            ui.disable();
        }
        let row = combo_box::row(ui, false, (icon.clone(), "Charlie")).rect;
        laid = Some((plain, row, ui.spacing().icon_spacing));
    };
    for _ in 0..3 {
        let _ = pass(&ctx, idle(), &mut add);
    }
    let out = pass(&ctx, idle(), &mut add);
    let (plain, row, spacing) = laid.ok_or("no rows")?;
    let image = rects(&out)
        .into_iter()
        .find(|s| s.brush.is_some() && row.contains_rect(s.rect))
        .ok_or("no icon in the row")?;
    Ok(Drawn {
        plain,
        row,
        icon: image.rect,
        tint: image.fill,
        text: painted_text(&out, "Charlie")?.pos.x,
        spacing,
    })
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

/// The icon stands at the row's padding in the theme's size, the text the stated gap after it,
/// and its row is as high as the larger of the line and the icon and the stated room. Without the
/// fields' readers the icon would fill the row's width, egui's own gap after it, and the row be as
/// high as that. Rooms that leave the same whole number of pixels over and under the icon, which
/// egui draws on whole ones.
#[test]
fn a_rows_icon_has_the_stated_size_gap_and_room() -> TestResult {
    for (size, gap, room) in [(12.0, 9.0, 6.0), (40.0, 2.0, 0.0)] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[widgets.combo_box]\nitem_icon_text_gap = {gap:?}\nitem_icon_room = {room:?}\n\
                 [[widgets.combo_box.rules]]\nstates = []\nitem_icon.size = {size:?}\n"
            ),
        );
        let padding = light(&theme).combo_box.row_padding.ok_or("a padding")?;
        let got = drawn(&theme, true, &icon())?;
        assert!(near(got.icon.width(), size), "{:?}", got.icon);
        assert!(near(got.icon.height(), size), "{:?}", got.icon);
        assert!(near(got.icon.left() - got.row.left(), padding.left));
        assert!(near(got.text - got.icon.right(), gap), "{}", got.text);
        let around = padding.top + padding.bottom;
        let line = got.plain.height() - around;
        let want = line.max(size) + room + around;
        assert!(near(got.row.height(), want), "{:?}, {want}", got.row);
        assert!(near(got.icon.center().y, got.row.center().y));
    }
    Ok(())
}

/// kde-breeze's row with an icon is 2 higher than its line and its icon ask for and the text
/// stands 6 after the icon (K1282), for an icon in the application's own size too. Without the
/// fields' readers the row would be as high as one without an icon.
#[test]
fn breezes_row_with_an_icon_is_two_higher() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let padding = light(&theme).combo_box.row_padding.ok_or("a padding")?;
    let around = padding.top + padding.bottom;
    for (image, size) in [
        (icon(), 16.0),
        (icon().fit_to_exact_size(egui::Vec2::splat(24.0)), 24.0),
    ] {
        let got = drawn(&theme, true, &image)?;
        assert!(near(got.icon.height(), size), "{:?}", got.icon);
        let line = got.plain.height() - around;
        let want = line.max(size) + 2.0 + around;
        assert!(near(got.row.height(), want), "{:?}, {want}", got.row);
        assert!(near(got.text - got.icon.right(), 6.0), "{}", got.text);
    }
    Ok(())
}

/// The height of the open list of a drop-down of twelve rows that shows an icon itself where
/// `icon` is: rows with an icon the application lays (`show_ui`), or the drop-down's own, texts
/// alone (`show_index`).
fn list_height(shown: bool, icons: bool) -> Result<f32, String> {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed_atlas(&atlas_of(&theme, |c| {
        c.with_motion(MotionPreference::Reduced)
    }));
    let frame = |input: egui::RawInput| {
        response(&ctx, input, |ui| {
            let mut combo = ComboBox::from_id_salt("list").selected_text("Row 0");
            if shown {
                combo = combo.selected_image(icon(), 16.0);
            }
            if icons {
                let rows = |ui: &mut egui::Ui| {
                    for i in 0..12 {
                        let _ = combo_box::row(ui, i == 0, (icon(), format!("Row {i}")));
                    }
                };
                combo.show_ui(ui, rows).response
            } else {
                combo.show_index(ui, &mut 0, 12, |i| format!("Row {i}"))
            }
        })
        .1
    };
    let centre = frame(idle()).rect.center();
    let _ = frame(pointer(centre, true));
    let _ = frame(pointer(centre, false));
    let _ = frame(idle());
    let _ = frame(idle());
    let popup = ctx.memory(|m| {
        let layers = m.areas().visible_layer_ids();
        let mut lists = layers
            .into_iter()
            .filter(|layer| layer.order == egui::Order::Foreground);
        lists.find_map(|layer| m.area_rect(layer.id))
    });
    popup.map(|list| list.height()).ok_or("no list".to_owned())
}

/// The list of a drop-down that knows its rows, which have no icon, is as high beside an icon in
/// the drop-down as without one; one of rows with icons, each 2 higher (K1282), ten times that.
/// Counted with the icon's room for both, the first would show a part of an eleventh row.
#[test]
fn a_list_is_as_high_as_ten_of_its_own_rows() -> TestResult {
    let plain = list_height(false, false)?;
    assert!(near(list_height(true, false)?, plain), "{plain}");
    assert!(near(list_height(true, true)?, plain + 20.0), "{plain}");
    Ok(())
}

/// A disabled row's icon is at the opacity the drop-down states for it, not at the list view's;
/// and at the list view's where the drop-down states none.
#[test]
fn a_disabled_rows_icon_is_the_drop_downs_own() -> TestResult {
    let rule = |widget: &str, opacity: f32| {
        format!(
            "[[widgets.{widget}.rules]]\nstates = [\"disabled\"]\nitem_icon.opacity = {opacity:?}\n"
        )
    };
    let list = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let silent = NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(list));
    let lists = ThemePatch::from_toml(&rule("list", 0.75))?;
    let own = ThemePatch::from_toml(&rule("combo_box", 0.25))?;
    let lists = silent.with_patch(lists);
    let both = lists.clone().with_patch(own);
    for (theme, opacity) in [(lists, 0.75), (both, 0.25)] {
        let got = drawn(&theme, false, &icon())?;
        let want = egui::Color32::WHITE.gamma_multiply(opacity).a();
        assert!(
            got.tint.a().abs_diff(want) <= 2,
            "{opacity}: {:?}",
            got.tint
        );
    }
    Ok(())
}

/// A theme that states the list and nothing of an icon leaves the row as egui lays it: an icon
/// no higher than the line adds nothing to it, egui's gap after it.
#[test]
fn a_silent_theme_lays_the_icon_as_egui_does() -> TestResult {
    let list = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let theme = NtTheme::preset(Preset::Ios13).with_patch(ThemePatch::new().combo_box(list));
    let r = light(&theme);
    let combo = &r.combo_box;
    assert_eq!(
        (combo.item_icon_text_gap, combo.item_icon_room),
        (None, None)
    );
    assert_eq!((r.list.icon_text_gap, r.list.icon_size), (None, None));
    let image = icon().fit_to_exact_size(egui::Vec2::splat(8.0));
    let got = drawn(&theme, true, &image)?;
    assert!(near(got.icon.height(), 8.0), "{:?}", got.icon);
    assert!(near(got.row.height(), got.plain.height()), "{:?}", got.row);
    assert!(near(got.text - got.icon.right(), got.spacing));
    Ok(())
}
