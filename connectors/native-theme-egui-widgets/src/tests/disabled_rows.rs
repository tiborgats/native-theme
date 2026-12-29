//! A disabled item row is dimmed exactly once (`docs/platform-facts.md` §2.1.6): by its label's
//! own disabled colour, else by the fade.

use super::*;

use super::menu::{ink, picture};
use crate::list::CheckRow;
use crate::sidebar::{Sidebar, SidebarItem};
use crate::table::Table;
use crate::{combo_box, reads};
use egui_extras::Column;
use native_theme_egui::native_theme::{
    ListKind, ListQuery, ListVariant, TextStyle, WidgetState as S,
};

/// Where a disabled row stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Site {
    /// `CheckRow` in a disabled `Ui`.
    Check,
    /// A disabled row of an enabled table.
    TableRow,
    /// A row of a table in a disabled `Ui`.
    Table,
    /// A disabled row of a table in a disabled `Ui`.
    RowOfTable,
    /// An item of a side bar in a disabled `Ui`.
    Sidebar,
    /// A row of a drop-down's list in a disabled `Ui`.
    Combo,
    /// A row of a colour's drop-down in a disabled `Ui`, of a colour where pictured.
    Color,
}

const SITES: [Site; 7] = [
    Site::Check,
    Site::TableRow,
    Site::Table,
    Site::RowOfTable,
    Site::Sidebar,
    Site::Combo,
    Site::Color,
];

/// Those that show an image.
const PICTURED: [Site; 5] = [
    Site::TableRow,
    Site::Table,
    Site::RowOfTable,
    Site::Sidebar,
    Site::Combo,
];

const RED: egui::Color32 = egui::Color32::from_rgb(200, 0, 0);

/// A disabled label's own colour, `#336699`.
const OWN: egui::Color32 = egui::Color32::from_rgb(0x33, 0x66, 0x99);

/// An image of a texture of its own, 16 points square.
fn image() -> egui::Image<'static> {
    let texture = egui::TextureId::User(1);
    egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
}

impl Site {
    /// The label of its row in `state` under `r`.
    fn label(self, r: &Resolved, state: S) -> TextStyle {
        let list = |variant| {
            let kind = ListKind {
                variant,
                alternate: false,
            };
            r.list.item_label(ListQuery::new(state).variant(kind))
        };
        match self {
            Self::Check | Self::Color => list(ListVariant::Plain),
            Self::TableRow | Self::Table | Self::RowOfTable => list(ListVariant::Table),
            Self::Sidebar => r.sidebar.item_label(state),
            Self::Combo => r.combo_box.item_label(state),
        }
    }

    /// The disabled row "Row", with an image where `pictured`.
    fn show(self, ui: &mut egui::Ui, pictured: bool) {
        ui.set_max_width(400.0);
        if self != Self::TableRow {
            ui.disable();
        }
        match self {
            Self::Check => {
                ui.add(CheckRow::new(&mut false, "Row"));
            }
            Self::TableRow | Self::RowOfTable => table(ui, true, false, pictured),
            Self::Table => table(ui, false, false, pictured),
            Self::Sidebar => {
                let mut item = SidebarItem::new("Row");
                if pictured {
                    item = item.icon(image());
                }
                Sidebar::new("side").item(item).show(ui);
            }
            Self::Combo if pictured => {
                combo_box::row(ui, false, (image(), "Row"));
            }
            Self::Combo => {
                combo_box::row(ui, false, "Row");
            }
            Self::Color => {
                combo_box::color_text_row(ui, false, "Row", pictured.then_some(RED));
            }
        }
    }

    /// What it draws in `ctx`, settled.
    fn drawn(self, ctx: &egui::Context, pictured: bool) -> egui::FullOutput {
        let _ = pass(ctx, idle(), |ui| self.show(ui, pictured));
        pass(ctx, idle(), |ui| self.show(ui, pictured))
    }
}

/// A table of one row "Row", disabled on its own where `dead`, else `selected` or not; before the
/// label an image and after it the text "Red" in red where `pictured`.
fn table(ui: &mut egui::Ui, dead: bool, selected: bool, pictured: bool) {
    let cell = |ui: &mut egui::Ui| {
        if !pictured {
            ui.label("Row");
            return;
        }
        ui.horizontal(|ui| {
            ui.add(image());
            ui.label("Row");
            ui.colored_label(RED, "Red");
        });
    };
    Table::new(ui).show(|builder, look| {
        let table =
            builder
                .columns(Column::exact(140.0), 2)
                .header(look.header_height(), |mut row| {
                    let _ = look.title(&mut row, "Name", None);
                    let _ = look.title(&mut row, "Kind", None);
                });
        table.body(|mut body| {
            let rows = look.body(&mut body);
            body.row(look.row_height(), |row| {
                if dead {
                    rows.disabled_row(row, |row| {
                        row.col(cell);
                        row.col(|_| {});
                    });
                } else {
                    rows.row(row, selected, |row| {
                        row.col(cell);
                        row.col(|_| {});
                    });
                }
            });
        });
    });
}

/// kde-breeze fading a disabled widget by a half, its rows' labels `disabled`, a TOML colour, where
/// one is given.
fn faded(disabled: Option<&str>) -> NtTheme {
    let mut patch = "[colors]\ndisabled_opacity = 0.5\n".to_owned();
    if let Some(color) = disabled {
        for widget in ["list", "sidebar", "combo_box"] {
            patch.push_str(&format!(
                "[[widgets.{widget}.rules]]\nstates = [\"disabled\"]\nitem_label.color = \"{color}\"\n"
            ));
        }
    }
    patched_theme(Preset::KdeBreeze, &patch)
}

/// A disabled row whose label the theme gives another colour is lettered in it as stated, with no
/// fade over it; one it letters as at rest is the resting colour at the fade, once, a disabled
/// row in a disabled table too.
#[test]
fn a_disabled_row_is_dimmed_once() -> TestResult {
    let color = |text: &TextStyle| reads::text_color_of(text).ok_or("no colour");
    let own = faded(Some("#336699"));
    let mine = egui::Color32::from_rgb(0x33, 0x66, 0x99);
    let mut wrong = Vec::new();
    for site in SITES {
        let r = light(&own);
        assert_eq!(color(&site.label(&r, S::DISABLED))?, mine, "{site:?}");
        let rest = color(&site.label(&r, S::NONE))?;
        assert_ne!(rest, mine, "{site:?}: or nothing is shown");
        let out = site.drawn(&installed(&own), false);
        let got = ink(&out, "Row");
        if got != Some(mine) {
            wrong.push(format!("{site:?}: {got:?}, not its own colour {mine:?}"));
        }

        let same = faded(Some(&rest.to_hex()));
        let r = light(&same);
        assert_eq!(color(&site.label(&r, S::DISABLED))?, rest, "{site:?}");
        let out = site.drawn(&installed(&same), false);
        let want = rest.gamma_multiply(0.5);
        let got = ink(&out, "Row");
        if got != Some(want) {
            wrong.push(format!(
                "{site:?}: {got:?}, not the resting colour at a half {want:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A colour's box in a disabled row is faded once whether the label's colour is its own or the
/// resting one, and the words over it, in no label's colour, with it; without the theme's swatch
/// too.
#[test]
fn a_disabled_rows_colour_box_is_faded_once() -> TestResult {
    for swatch in [true, false] {
        for label in ["#336699", "#232629"] {
            let case = format!("swatch {swatch}, {label}");
            let theme = faded(Some(label)).with_transform(move |r| {
                if !swatch {
                    r.combo_box.swatch = None;
                }
            });
            let r = light(&theme);
            assert_eq!(r.combo_box.swatch.is_some(), swatch, "{case}");
            let ctx = installed(&theme);
            let out = Site::Color.drawn(&ctx, true);
            let want = RED.gamma_multiply(0.5);
            let fills: Vec<egui::Color32> = rects(&out).iter().map(|s| s.fill).collect();
            assert!(fills.contains(&want), "{case}: {fills:?}");
            if swatch {
                let rest = pass(&ctx, idle(), |ui| {
                    combo_box::color_text_row(ui, false, "Row", Some(RED));
                });
                let rest = ink(&rest, "Row").ok_or("no words")?;
                let words = ink(&out, "Row");
                assert_eq!(words, Some(rest.gamma_multiply(0.5)), "{case}: the words");
            }
        }
    }
    Ok(())
}

/// Under ios-13, which states no other look for a disabled item's icon, the icon beside a label
/// of an own disabled colour takes the fade the label does not, once.
#[test]
fn a_disabled_rows_icon_the_theme_leaves_takes_the_fade() -> TestResult {
    // the drop-down's list has rows of its own where the theme states the current one's look
    let mut patch =
        "[[widgets.combo_box.rules]]\nstates = [\"hover\"]\nitem.fill = \"#ddeeff\"\n".to_owned();
    for widget in ["list", "sidebar", "combo_box"] {
        patch.push_str(&format!(
            "[[widgets.{widget}.rules]]\nstates = [\"disabled\"]\nitem_label.color = \"#336699\"\n"
        ));
    }
    let theme = patched_theme(Preset::Ios13, &patch);
    let opacity = light(&theme).colors.disabled_opacity;
    assert!(opacity < 1.0, "the case");
    let ctx = installed(&theme);
    for site in PICTURED {
        let out = site.drawn(&ctx, true);
        let (_, tint) = picture(&out).ok_or("no picture")?;
        let white = egui::Color32::WHITE;
        assert_eq!(tint, white.gamma_multiply(opacity), "{site:?}");
        assert_eq!(ink(&out, "Row"), Some(OWN), "{site:?}: the label");
        if !matches!(site, Site::Sidebar | Site::Combo) {
            let red = ink(&out, "Red");
            assert_eq!(red, Some(RED.gamma_multiply(opacity)), "{site:?}: the text");
        }
    }
    Ok(())
}

/// The label and the icon of a disabled row are each decided on its own: under kde-breeze, which
/// dims the icon itself (K224), with a fade of a half too, the icon is at its own opacity alone,
/// beside a label of the resting colour, which takes the fade, as beside one of an own colour.
#[test]
fn a_disabled_rows_icon_the_theme_dims_takes_no_fade() -> TestResult {
    for site in [Site::Sidebar, Site::Combo] {
        let rest = site.label(&light(&faded(None)), S::NONE);
        let rest = reads::text_color_of(&rest).ok_or("no colour")?;
        for (label, want) in [(rest, rest.gamma_multiply(0.5)), (OWN, OWN)] {
            let theme = faded(Some(&label.to_hex()));
            let r = light(&theme);
            let icon = match site {
                Site::Sidebar => reads::icon(&r.sidebar.item_icon(S::DISABLED)),
                _ => Some(egui::Color32::WHITE.gamma_multiply(0.5)),
            };
            let out = site.drawn(&installed(&theme), true);
            let case = format!("{site:?}, {label:?}");
            assert_eq!(picture(&out).map(|(_, tint)| tint), icon, "{case}");
            assert_eq!(ink(&out, "Row"), Some(want), "{case}: the label");
        }
    }
    Ok(())
}

/// In a table in a disabled `Ui` the selected row's fill and the grid's lines are faded once
/// whether the label's disabled colour is its own or the resting one, as they are faded with no
/// theme's label in play: the two tables draw the same but their texts.
#[test]
fn a_disabled_tables_fills_and_lines_are_faded_once() -> TestResult {
    let resting = Site::Table.label(&light(&faded(None)), S::NONE);
    let resting = reads::text_color_of(&resting).ok_or("no colour")?;
    let drawn = |theme: &NtTheme| {
        let ctx = installed(theme);
        let mut show = |ui: &mut egui::Ui| {
            ui.set_max_width(400.0);
            ui.disable();
            table(ui, false, true, false);
        };
        let _ = pass(&ctx, idle(), &mut show);
        let mut shapes = flat(&pass(&ctx, idle(), &mut show).shapes);
        shapes.retain(|s| !matches!(s, egui::Shape::Text(_) | egui::Shape::Noop));
        shapes
    };
    let own = drawn(&faded(Some(&OWN.to_hex())));
    assert_eq!(own, drawn(&faded(Some(&resting.to_hex()))));

    let r = light(&faded(None));
    let kind = ListKind {
        variant: ListVariant::Table,
        alternate: false,
    };
    let q = ListQuery::new(S::SELECTED | S::DISABLED | S::UNFOCUSED_VIEW).variant(kind);
    let fill = native_theme_egui::fill_of(&r.list.highlight(q), "list.highlight.fill")?;
    let fill = fill.ok_or("no fill of a selected row")?.gamma_multiply(0.5);
    let filled = |s: &egui::Shape| as_rect(s).is_some_and(|s| s.fill == fill);
    assert!(own.iter().any(filled), "{fill:?} in {own:?}");
    Ok(())
}

/// A row of a colour's drop-down with a text and no colour, under a theme that states neither
/// the list nor its rows, is egui's own row, faded once as egui fades it, whatever colour the
/// theme states for the disabled label.
#[test]
fn a_disabled_colour_row_eguis_own_draws_keeps_the_fade() -> TestResult {
    let patch =
        "[[widgets.combo_box.rules]]\nstates = [\"disabled\"]\nitem_label.color = \"#336699\"\n";
    let theme = patched_theme(Preset::Ios13, patch);
    assert!(light(&theme).combo_box.swatch.is_none(), "the case");
    let ctx = installed(&theme);
    let row = |disabled: bool| {
        pass(&ctx, idle(), |ui| {
            if disabled {
                ui.disable();
            }
            ui.add(egui::Button::selectable(false, "Row"));
        })
    };
    let own = ink(&row(true), "Row");
    assert_ne!(own, ink(&row(false), "Row"), "egui fades its own row");
    assert_eq!(ink(&Site::Color.drawn(&ctx, false), "Row"), own);
    Ok(())
}
