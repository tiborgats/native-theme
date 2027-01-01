//! A menu's width by `menu.width_columns`' rule
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K897 to K903, K938, K1053).

use super::menu::{framed, opened, stated_fill};
use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::native_theme::{Direction, WidgetState};

use crate::menu::{Item, SubMenu};

/// The font the text `text` is drawn in, in a pass.
fn font_of(out: &egui::FullOutput, text: &str) -> Option<egui::FontId> {
    let drawn = painted_text(out, text).ok()?;
    Some(drawn.galley.job.sections.first()?.format.font_id.clone())
}

/// The natural width of the drawn text `text`, `B` of kde-more.md K897; `None` where the theme
/// does not measure as Qt or the face cannot be.
pub(super) fn natural(ctx: &egui::Context, out: &egui::FullOutput, text: &str) -> Option<f32> {
    let font = font_of(out, text)?;
    crate::text::qt_width(ctx, &font, text, crate::text::QtWidth::Natural)
}

/// The advance of the drawn shortcut `text` to the nearest whole pixel, a half up, `K` of K897.
fn key_width(ctx: &egui::Context, out: &egui::FullOutput, text: &str) -> Option<f32> {
    let font = font_of(out, text)?;
    let defs = native_theme_egui::fonts::family_definitions(ctx, &font.family)?;
    let units = native_theme_egui::fonts::advance_units(&defs, &font, text)?;
    Some((units as f32 / 64.0 + 0.5).floor())
}

/// A row of a menu: its label, its shortcut, and what else it is.
type Entry = (&'static str, Option<&'static str>, Kind);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Checked,
    Icon,
    Submenu,
    Disabled,
}

/// The menu of `entries` open under `theme` from a bar: what is drawn and its rows' widths.
fn shown(
    ctx: &egui::Context,
    entries: &[Entry],
    clock: &Cell<f64>,
) -> (egui::FullOutput, Vec<f32>) {
    let widths = RefCell::new(Vec::new());
    let mut content = |ui: &mut egui::Ui| {
        widths.borrow_mut().clear();
        for &(label, shortcut, kind) in entries {
            if kind == Kind::Submenu {
                let (row, _) = SubMenu::new(label).show(ui, |_| ());
                widths.borrow_mut().push(row.rect.width());
                continue;
            }
            let mut item = Item::new(label).enabled(kind != Kind::Disabled);
            if let Some(shortcut) = shortcut {
                item = item.shortcut(shortcut);
            }
            if kind == Kind::Checked {
                item = item.checked(true);
            }
            if kind == Kind::Icon {
                let texture = egui::load::SizedTexture::new(egui::TextureId::default(), [16.0; 2]);
                item = item.icon(egui::Image::from_texture(texture));
            }
            let row = ui.add(item);
            widths.borrow_mut().push(row.rect.width());
        }
    };
    let (out, _) = opened(ctx, clock, &mut content);
    let widths = widths.borrow().clone();
    (out, widths)
}

const MENUS: [&[Entry]; 8] = [
    &[
        ("Open", Some("Ctrl+O"), Kind::Plain),
        ("Wrap lines", None, Kind::Checked),
    ],
    // the widest label and the widest shortcut in two rows
    &[
        ("Undo", Some("Ctrl+Shift+Alt+Z"), Kind::Plain),
        ("Find and replace everywhere", Some("F3"), Kind::Plain),
    ],
    // a row without a shortcut, widest only by its label
    &[
        ("Open", Some("Ctrl+O"), Kind::Plain),
        ("Show the page's whole source", None, Kind::Plain),
    ],
    &[
        ("Copy", Some("Ctrl+C"), Kind::Icon),
        ("Send to", None, Kind::Submenu),
    ],
    &[
        ("Recent documents", None, Kind::Submenu),
        ("A", None, Kind::Plain),
    ],
    &[
        ("Cut out the selected text", Some("Ctrl+X"), Kind::Disabled),
        ("Word wrap", None, Kind::Checked),
        ("Paste", Some("Ctrl+V"), Kind::Icon),
    ],
    // as the third, the shortcut narrower than what the item's trailing padding, 27, is wider
    // than an item's room without one, 14
    &[
        ("Mute", Some("M"), Kind::Plain),
        ("Show the page's whole source", None, Kind::Plain),
    ],
    // and a submenu's row the widest, beside the narrowest letter
    &[
        ("Italic", Some("I"), Kind::Plain),
        ("Show the page's whole source", None, Kind::Submenu),
    ],
];

/// kde-more.md K897, K899, K900: kde-breeze's menu is 8 wide, its frame, and its widest item, its
/// label's natural width and 30, 16 more with a shortcut, 22 more where any item has an icon and
/// 22 where any is checkable, and its widest shortcut, a submenu's arrow adding nothing and a
/// disabled item counting as another; from right to left too, and every row that wide less the
/// frame. Without the rule a menu is as wide as its widest row, and with the item's trailing
/// padding at the end of a row without a shortcut beside one of a letter, 13 less that letter too
/// wide.
#[test]
fn a_menu_is_as_wide_as_kdes() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert_eq!(r.menu.width_columns, Some([22.0; 2]), "the case");
    let fill = stated_fill(&r.menu.panel(WidgetState::NONE)).ok_or("no panel fill")?;
    for direction in [Direction::Ltr, Direction::Rtl] {
        for entries in MENUS {
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let (out, widths) = shown(&ctx, entries, &Cell::new(0.0));
            let case = format!("{direction:?} {:?}", entries[0].0);
            let has = |kind: Kind| entries.iter().any(|(_, _, k)| *k == kind);
            let rooms = if has(Kind::Icon) { 22.0 } else { 0.0 }
                + if has(Kind::Checked) { 22.0 } else { 0.0 };
            let (mut item, mut key) = (0.0_f32, 0.0_f32);
            for &(label, shortcut, _) in entries {
                let label = natural(&ctx, &out, label).ok_or(format!("{case}: {label}"))?;
                item = item.max(label + 30.0 + if shortcut.is_some() { 16.0 } else { 0.0 });
                if let Some(shortcut) = shortcut {
                    key = key.max(key_width(&ctx, &out, shortcut).ok_or("a shortcut")?);
                }
            }
            let want = item + rooms + key;
            for width in &widths {
                assert!(
                    (width - want).abs() < 0.05,
                    "{case}: rows {widths:?} wide, want {want}"
                );
            }
            let frame = framed(&out, fill).ok_or("no frame")?.rect;
            assert!(
                (frame.width() - want - 8.0).abs() < 0.51,
                "{case}: {frame:?}, want {} wide",
                want + 8.0
            );
        }
    }
    Ok(())
}

/// Where the theme states no rule, a menu is as wide as its widest row, here narrower than the
/// widest label beside another row's shortcut; and a menu opened again with narrower rows is as
/// wide as those: what it kept of its rows does not outlive it.
#[test]
fn a_menu_without_the_rule_and_one_opened_again() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let own = theme
        .clone()
        .with_transform(|r| r.menu.width_columns = None);
    let wide = |theme: &NtTheme, entries| {
        let (_, widths) = shown(&installed(theme), entries, &Cell::new(0.0));
        widths.first().copied().ok_or("no rows")
    };
    let (ruled, unruled) = (wide(&theme, MENUS[1])?, wide(&own, MENUS[1])?);
    assert!(unruled + 20.0 < ruled, "{unruled}, with the rule {ruled}");

    let ctx = installed(&theme);
    let clock = Cell::new(0.0);
    let _ = shown(&ctx, MENUS[1], &clock);
    egui::Popup::close_all(&ctx);
    let _ = pass(&ctx, at(clock.get() + 0.25), |_| ());
    clock.set(clock.get() + 0.25);
    let (_, widths) = shown(&ctx, MENUS[0], &clock);
    let first = wide(&theme, MENUS[0])?;
    let again = widths.first().ok_or("no rows")?;
    assert!((again - first).abs() < 0.05, "{again}, alone {first}");
    Ok(())
}
