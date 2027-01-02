//! A label or a mark on an opaque fill that the disabled opacity dims too fades with the fill as
//! one (`docs/platform-facts.md` §2.1.6, `fade::on_fill`): over the ground under the part, not
//! over its faded fill; and where nothing is dimmed, a mark beside a label in the theme's
//! disabled text has the label's colour (`fade::beside_label`).

use super::*;

use super::menu::ink;
use crate::list::List;
use crate::sidebar::{Sidebar, SidebarItem};
use crate::tab::label_on_row;
use crate::table::{Sort, Table};
use crate::{fade, reads};
use egui_extras::Column;
use native_theme_egui::native_theme::{
    ButtonQuery, IconStyle, ListKind, ListQuery, ListVariant, PartStyle, TextStyle,
    WidgetState as S,
};

type Color = egui::Color32;

/// A part with a label, the word "Row": how it is drawn, disabled by its own switch where it has
/// one, else in a disabled `Ui`; the state it is in besides; its fill and its label as the theme
/// states them, the container it lies in, the opacity its widget states and, where it has an icon
/// in one colour, the icon.
struct Part {
    name: &'static str,
    held: S,
    show: fn(&mut egui::Ui),
    fill: fn(&Resolved, S) -> PartStyle,
    label: fn(&Resolved, S) -> TextStyle,
    container: fn(&Resolved) -> Option<PartStyle>,
    opacity: fn(&Resolved) -> Option<f32>,
    icon: Option<fn(&Resolved, S) -> IconStyle>,
}

fn of(variant: ListVariant, state: S) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant,
        alternate: false,
    })
}

fn image() -> egui::Image<'static> {
    let texture = egui::TextureId::User(1);
    egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
}

fn button(ui: &mut egui::Ui, kind: ButtonKind, on: bool) {
    let button = Button::new((image(), "Row")).image_tint_follows_icon_color(true);
    ui.add(button.kind(kind).selected(on).enabled(false));
}

fn side_bar(ui: &mut egui::Ui, selected: bool) {
    ui.disable();
    let item = SidebarItem::new("Row").icon(image());
    let item = item.image_tint_follows_icon_color(true).selected(selected);
    Sidebar::new("side").item(item).show(ui);
}

fn tab(ui: &mut egui::Ui, selected: bool) {
    ui.disable();
    ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
        label_on_row(ui, selected, |ui| {
            ui.add(egui::Button::new("Row").selected(selected))
        });
    });
}

fn table(ui: &mut egui::Ui, selected: bool) {
    ui.disable();
    Table::new(ui).show(|builder, look| {
        let table = builder
            .column(Column::exact(140.0))
            .header(look.header_height(), |mut row| {
                let _ = look.title(&mut row, "Name", None);
            });
        table.body(|mut body| {
            let rows = look.body(&mut body);
            body.row(look.row_height(), |row| {
                rows.row(row, selected, |row| {
                    row.col(|ui| {
                        ui.label("Row");
                    });
                });
            });
        });
    });
}

/// A table's sorted title "Row".
fn title(ui: &mut egui::Ui) {
    Table::new(ui).show(|builder, look| {
        builder
            .column(Column::exact(140.0))
            .header(look.header_height(), |mut row| {
                let _ = look.title(&mut row, "Row", Some(Sort::Ascending));
            });
    });
}

const PUSH: Part = Part {
    name: "push button",
    held: S::NONE,
    show: |ui| button(ui, ButtonKind::Push, false),
    fill: |r, q| r.button.body(q),
    label: |r, q| r.button.label(q),
    container: |_| None,
    opacity: |r| r.button.disabled_opacity,
    icon: Some(|r, q| r.button.icon(q)),
};

const ITEM: Part = Part {
    name: "side bar item",
    show: |ui| side_bar(ui, false),
    fill: |r, q| r.sidebar.item(q),
    label: |r, q| r.sidebar.item_label(q),
    opacity: |_| None,
    icon: Some(|r, q| r.sidebar.item_icon(q)),
    ..PUSH
};

const SEGMENT: Part = Part {
    name: "segment",
    show: |ui| {
        ui.disable();
        ui.add(SegmentedControl::new(&mut 1, ["Row", "Week"]));
    },
    fill: |r, q| r.segmented_control.segment(q),
    label: |r, q| r.segmented_control.label(q),
    opacity: |r| r.segmented_control.disabled_opacity,
    icon: None,
    ..PUSH
};

const TAB: Part = Part {
    name: "tab",
    show: |ui| tab(ui, false),
    fill: |r, q| r.tab.tab(q),
    label: |r, q| r.tab.label(q),
    opacity: |_| None,
    ..SEGMENT
};

const DROP_DOWN: Part = Part {
    name: "drop-down",
    show: |ui| {
        ComboBox::from_id_salt("c")
            .enabled(false)
            .selected_text("Row")
            .show_ui(ui, |_| ());
    },
    fill: |r, q| r.combo_box.field(q),
    label: |r, q| r.combo_box.label(q),
    opacity: |r| r.combo_box.disabled_opacity,
    ..SEGMENT
};

/// The parts with a label on a fill of their own this crate draws or finishes.
fn parts() -> Vec<Part> {
    vec![
        PUSH,
        Part {
            name: "button that is on",
            held: S::CHECKED,
            show: |ui| button(ui, ButtonKind::Push, true),
            ..PUSH
        },
        Part {
            name: "primary button",
            show: |ui| button(ui, ButtonKind::Primary, false),
            fill: |r, q| r.button.body(ButtonQuery::primary().state(q)),
            label: |r, q| r.button.label(ButtonQuery::primary().state(q)),
            icon: Some(|r, q| r.button.icon(ButtonQuery::primary().state(q))),
            ..PUSH
        },
        Part {
            name: "tool button that is on",
            held: S::CHECKED,
            show: |ui| button(ui, ButtonKind::Tool, true),
            fill: |r, q| r.toolbar.button(q),
            label: |r, q| r.toolbar.button_label(q),
            opacity: |_| None,
            icon: Some(|r, q| r.toolbar.button_icon(q)),
            ..PUSH
        },
        ITEM,
        Part {
            name: "chosen side bar item",
            held: S::SELECTED,
            show: |ui| side_bar(ui, true),
            ..ITEM
        },
        SEGMENT,
        Part {
            name: "chosen segment",
            held: S::SELECTED,
            show: |ui| {
                ui.disable();
                ui.add(SegmentedControl::new(&mut 0, ["Row", "Week"]));
            },
            ..SEGMENT
        },
        TAB,
        Part {
            name: "chosen tab",
            held: S::SELECTED,
            show: |ui| tab(ui, true),
            ..TAB
        },
        Part {
            name: "chosen list row",
            held: S::SELECTED.union(S::UNFOCUSED_VIEW),
            show: |ui| {
                ui.disable();
                List::new(ui).selected(&[0]).show(1, |ui, _| {
                    ui.label("Row");
                });
            },
            fill: |r, q| r.list.highlight(of(ListVariant::Plain, q)),
            label: |r, q| r.list.item_label(of(ListVariant::Plain, q)),
            container: |r| Some(r.list.container(of(ListVariant::Plain, S::DISABLED))),
            opacity: |_| None,
            ..SEGMENT
        },
        Part {
            name: "chosen table row",
            held: S::SELECTED.union(S::UNFOCUSED_VIEW),
            show: |ui| table(ui, true),
            fill: |r, q| r.list.highlight(of(ListVariant::Table, q)),
            label: |r, q| r.list.item_label(of(ListVariant::Table, q)),
            container: |r| Some(r.list.container(of(ListVariant::Table, S::DISABLED))),
            opacity: |_| None,
            ..SEGMENT
        },
        Part {
            name: "table title",
            show: |ui| {
                ui.disable();
                title(ui);
            },
            fill: |r, q| r.list.header(of(ListVariant::Table, q)),
            label: |r, q| r.list.header_label(of(ListVariant::Table, q)),
            container: |r| Some(r.list.container(of(ListVariant::Table, S::DISABLED))),
            opacity: |_| None,
            ..SEGMENT
        },
        DROP_DOWN,
        Part {
            name: "row of a drop-down",
            show: |ui| {
                ui.disable();
                crate::combo_box::row(ui, false, "Row");
            },
            fill: |r, q| r.combo_box.item(q),
            label: |r, q| r.combo_box.item_label(q),
            opacity: |_| None,
            ..SEGMENT
        },
        Part {
            name: "chosen row of a drop-down",
            held: S::SELECTED,
            show: |ui| {
                ui.disable();
                crate::combo_box::row(ui, true, "Row");
            },
            fill: |r, q| r.combo_box.item(q),
            label: |r, q| r.combo_box.item_label(q),
            opacity: |_| None,
            ..SEGMENT
        },
    ]
}

/// The rule, a channel at a time: `mark` on the opaque `fill`, the pair faded by `alpha` over
/// `ground`.
fn as_one(ground: Color, fill: Color, mark: Color, alpha: f32) -> [f32; 3] {
    let shown = fill.blend(mark);
    let mix = |g: u8, s: u8| f32::from(g) + (f32::from(s) - f32::from(g)) * alpha;
    [
        mix(ground.r(), shown.r()),
        mix(ground.g(), shown.g()),
        mix(ground.b(), shown.b()),
    ]
}

/// Whether `got` is opaque and `want` but for the rounding of a channel.
fn is(got: Color, want: [f32; 3]) -> bool {
    let channels = [got.r(), got.g(), got.b()];
    let near = |(got, want): (u8, f32)| (f32::from(got) - want).abs() <= 1.0;
    got.is_opaque() && channels.into_iter().zip(want).all(near)
}

/// What `show` draws in `ctx`, settled.
fn drawn(ctx: &egui::Context, show: impl Fn(&mut egui::Ui)) -> egui::FullOutput {
    let show = |ui: &mut egui::Ui| {
        ui.set_max_width(400.0);
        show(ui);
    };
    for _ in 0..3 {
        let _ = pass(ctx, idle(), show);
    }
    pass(ctx, idle(), show)
}

/// The fill drawn last under the text "Row", not transparent.
fn under(out: &egui::FullOutput) -> Option<Color> {
    let shapes = flat(&out.shapes);
    let (at, text) = shapes.iter().enumerate().find_map(|(at, s)| match s {
        egui::Shape::Text(t) if t.galley.text() == "Row" => {
            Some((at, t.galley.rect.translate(t.pos.to_vec2()).center()))
        }
        _ => None,
    })?;
    shapes.iter().take(at).rev().find_map(|s| match s {
        egui::Shape::Rect(r) if r.brush.is_none() && r.rect.contains(text) => {
            Some(r.fill).filter(|fill| *fill != Color::TRANSPARENT)
        }
        _ => None,
    })
}

/// The tint of the first image drawn.
fn tint(out: &egui::FullOutput) -> Option<Color> {
    flat(&out.shapes).iter().find_map(|s| match s {
        egui::Shape::Rect(r) if r.brush.is_some() => Some(r.fill),
        _ => None,
    })
}

fn fill_at(style: &PartStyle) -> Option<Color> {
    reads::fill_of(style, "").ok().flatten()
}

/// What is wrong with the label and the icon of `part` drawn disabled in `ctx` under `r`; `None`
/// where the opacity does not dim its label and an opaque fill under it.
fn faults(part: &Part, ctx: &egui::Context, r: &Resolved) -> Option<Vec<String>> {
    let alpha = (part.opacity)(r).unwrap_or(r.colors.disabled_opacity);
    if alpha >= 1.0 {
        return None;
    }
    let ground = reads::window_background(r).unwrap_or_default();
    let ground = match (part.container)(r).as_ref().and_then(fill_at) {
        Some(container) => ground.blend(container),
        None => ground,
    };
    let off = part.held | S::DISABLED;
    let fill = |q| fill_at(&(part.fill)(r, q));
    // a rule for the disabled plain button answers for a primary one too: the plain label at
    // rest is no disabled look of its own
    let plain = reads::text_color_of(&r.button.label(S::NONE));
    let own_label = fade::own_disabled_label(off, |q| (part.label)(r, q))
        .is_some_and(|own| part.name != "primary button" || Some(own) != plain);
    if own_label || fade::own_disabled(off, fill).is_some() {
        return None;
    }
    let out = drawn(ctx, part.show);
    let shown = under(&out)?;
    // the fill the theme states and the label on it, else the scope's pair of a chosen part, its
    // fill read back from what is drawn at the opacity
    let scopes = ctx.style_of(ctx.theme()).visuals.selection.stroke.color;
    let (fill, label) = match fill(off) {
        Some(fill) => {
            let label = reads::text_color_of(&(part.label)(r, off));
            (fill.is_opaque().then_some(fill)?, label.unwrap_or(scopes))
        }
        None => {
            let up = |c: u8| (f32::from(c) / alpha).round().min(255.0) as u8;
            let whole = up(shown.a()) >= 254 && !shown.is_opaque();
            let fill = Color::from_rgb(up(shown.r()), up(shown.g()), up(shown.b()));
            (whole.then_some(fill)?, scopes)
        }
    };
    let mut wrong = Vec::new();
    let want = as_one(ground, fill, label, alpha);
    match ink(&out, "Row") {
        Some(got) if is(got, want) => {}
        got => wrong.push(format!("the label {got:?} on {shown:?}, not {want:?}")),
    }
    if let Some(icon) = part.icon {
        let own_icon = fade::own_disabled_icon(off, |q| icon(r, q));
        let look = icon(r, off);
        let mark = reads::icon(&look).unwrap_or(reads::at_icon_opacity(label, &look));
        let want = as_one(ground, fill, mark, alpha);
        match tint(&out) {
            Some(got) if own_icon || is(got, want) => {}
            got => wrong.push(format!("the icon {got:?}, not {want:?}")),
        }
    }
    Some(wrong)
}

/// adwaita with opaque fills under what is chosen, where its own are layers (`#3584e440` of a row),
/// and with one label for a chosen segment, disabled or not.
fn opaque_adwaita() -> NtTheme {
    let fill = |widget: &str, set: &str| {
        format!("[[widgets.{widget}.rules]]\nstates = [\"selected\"]\n{set} = \"#3584e4\"\n")
    };
    let patch = [
        fill("sidebar", "item.fill"),
        fill("segmented_control", "segment.fill"),
        fill("list", "highlight.fill"),
        fill("combo_box", "item.fill"),
        "[[widgets.segmented_control.rules]]\nstates = [\"selected\"]\nlabel.color = \"#ffffff\"\n"
            .to_owned(),
    ];
    patched_theme(Preset::Adwaita, &patch.concat())
}

/// Over every preset and [`opaque_adwaita`], light and dark: a label or an icon in one colour that
/// the opacity dims with the opaque fill it stands on is drawn in the colour the faded whole shows
/// there.
#[test]
fn a_label_fades_with_its_fill() -> TestResult {
    let (mut wrong, mut held) = (Vec::new(), Vec::new());
    let themes = Preset::ALL
        .iter()
        .map(|&preset| (preset.as_str(), NtTheme::preset(preset)))
        .chain([("adwaita, opaque", opaque_adwaita())]);
    for (name, theme) in themes {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            let _ = pass(&ctx, idle(), |_| ());
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            for part in parts() {
                let Some(faults) = faults(&part, &ctx, r) else {
                    continue;
                };
                let case = (name, part.name);
                if !held.contains(&case) {
                    held.push(case);
                }
                for fault in faults {
                    wrong.push(format!("{name} {scheme:?}, {}: {fault}", part.name));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let adwaita = ["primary button", "table title"];
    let opaque = [
        "primary button",
        "chosen side bar item",
        "chosen segment",
        "chosen list row",
        "chosen table row",
        "table title",
        "chosen row of a drop-down",
    ];
    let ios = [
        "tool button that is on",
        "chosen side bar item",
        "chosen segment",
        "tab",
        "chosen tab",
        "table title",
        "chosen row of a drop-down",
    ];
    let cases = (adwaita.map(|part| ("adwaita", part)).into_iter())
        .chain(ios.map(|part| ("ios-13", part)))
        .chain(opaque.map(|part| ("adwaita, opaque", part)));
    assert_eq!(held, cases.collect::<Vec<_>>(), "the parts the rule is for");
    Ok(())
}

/// A drop-down whose field a theme fills opaque fades as one too, its text and its arrow.
#[test]
fn a_drop_down_fades_with_an_opaque_field() -> TestResult {
    let rule = "[[widgets.combo_box.rules]]\nstates = []\nfield.fill = \"#3070b0\"\n\
                label.color = \"#ffffff\"\nchevron.color = \"#ffff00\"\n";
    let theme = patched_theme(Preset::Adwaita, rule);
    let ctx = installed_still(&theme);
    let r = light(&theme);
    let faults = faults(&DROP_DOWN, &ctx, &r).ok_or("the case")?;
    assert!(faults.is_empty(), "{faults:?}");
    let ground = reads::window_background(&r).ok_or("no window")?;
    let alpha = r.combo_box.disabled_opacity;
    let alpha = alpha.unwrap_or(r.colors.disabled_opacity);
    let fill = Color::from_rgb(0x30, 0x70, 0xb0);
    let want = as_one(ground, fill, Color::YELLOW, alpha);
    let arrows = marks(&drawn(&ctx, DROP_DOWN.show));
    assert!(!arrows.is_empty(), "no arrow");
    assert!(
        arrows.iter().all(|got| is(*got, want)),
        "{arrows:?}, not {want:?}"
    );
    Ok(())
}

/// The colours of the marks drawn: a path's, and where there is none a mesh's. A path wider than a
/// mark is a box on the continuous curve or a header's ground, a mesh so the line along a header's
/// edge (macos-golden-gate).
fn marks(out: &egui::FullOutput) -> Vec<Color> {
    const WIDEST: f32 = 30.0;
    let shapes = flat(&out.shapes);
    let path = |s: &egui::Shape| match s {
        egui::Shape::Path(p) if p.visual_bounding_rect().width() > WIDEST => None,
        egui::Shape::Path(p) => match p.stroke.color {
            egui::epaint::ColorMode::Solid(color) if p.stroke.width > 0.0 => Some(color),
            _ => Some(p.fill),
        },
        _ => None,
    };
    let mesh = |s: &egui::Shape| match s {
        egui::Shape::Mesh(m) if m.calc_bounds().width() > WIDEST => None,
        egui::Shape::Mesh(m) => m.vertices.iter().map(|v| v.color).max_by_key(Color::a),
        _ => None,
    };
    let paths: Vec<_> = shapes.iter().filter_map(path).collect();
    if paths.is_empty() {
        shapes.iter().filter_map(mesh).collect()
    } else {
        paths
    }
}

/// Over every preset that dims nothing by an opacity, light and dark: the arrow beside a label in
/// the theme's disabled text has the label's colour where the theme states no disabled one of its
/// own for it.
#[test]
fn an_arrow_beside_a_disabled_label_has_its_colour() -> TestResult {
    type Show = fn(&mut egui::Ui);
    type Arrow = fn(&Resolved, S) -> IconStyle;
    let marked: [(&str, Show, Arrow); 4] = [
        (
            "expander",
            |ui| {
                Expander::new("Row").show(ui, |_| ());
            },
            |r, q| r.expander.arrow(q),
        ),
        (
            "submenu",
            |ui| {
                crate::menu::SubMenu::new("Row").show(ui, |_| ());
            },
            |r, q| r.menu.submenu_arrow(q),
        ),
        (
            "drop-down",
            |ui| {
                ComboBox::from_id_salt("c")
                    .selected_text("Row")
                    .show_ui(ui, |_| ());
            },
            |r, q| r.combo_box.chevron(q),
        ),
        ("sorted title", title, |r, q| {
            r.list.sort_arrow(of(ListVariant::Table, q))
        }),
    ];
    let mut wrong = Vec::new();
    let mut seen = 0;
    let sorted = "[[widgets.list.rules]]\nstates = []\nsort_arrow.color = \"#ff00ff\"\n";
    let themes = Preset::ALL
        .iter()
        .map(|&preset| (preset.as_str(), NtTheme::preset(preset)))
        .chain([(
            "windows-11 with a sort arrow of a colour",
            patched_theme(Preset::Windows11, sorted),
        )]);
    for (name, theme) in themes {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed_still(&theme);
            ctx.set_theme(scheme);
            let _ = pass(&ctx, idle(), |_| ());
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            if r.colors.disabled_opacity < 1.0 {
                continue;
            }
            for (part, show, arrow) in marked {
                let own = |q| reads::icon(&arrow(r, q));
                if fade::own_disabled(S::DISABLED, own).is_some() {
                    continue;
                }
                let out = drawn(&ctx, |ui| {
                    ui.disable();
                    show(ui);
                });
                let label = ink(&out, "Row").ok_or("no label")?;
                if label != reads::to_color32(r.colors.disabled_text) {
                    continue;
                }
                seen += 1;
                let arrows = marks(&out);
                if arrows.is_empty() || arrows.iter().any(|got| *got != label) {
                    wrong.push(format!(
                        "{name} {scheme:?}, {part}: {arrows:?} beside {label:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(seen > 0, "no case");
    Ok(())
}
