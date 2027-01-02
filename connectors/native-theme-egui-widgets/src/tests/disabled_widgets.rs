//! A widget disabled as a whole is dimmed exactly once in every part (`docs/platform-facts.md`
//! §2.1.6): by the look the theme states for the disabled part, else by the fade.

use super::*;

use crate::check_box::CheckBox;
use crate::group_box::group_box;
use crate::line_field::LineField;
use crate::list::{CheckRow, List};
use crate::sidebar::{Sidebar, SidebarItem};
use crate::slider::{RangeSlider, TickSide};
use crate::table::{Sort, Table};
use crate::{menu, reads};
use native_theme_egui::native_theme::{
    ButtonQuery, IconStyle, ListKind, ListQuery, ListVariant, PartStated, PartStyle, StepButtons,
    TextStated, TextStyle, WidgetState as S,
};

type Color = egui::Color32;

/// How a part is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// The text of these words.
    Text(&'static str),
    /// An image, its colour the tint.
    Image,
    /// A fill, a line or a mark.
    Shape,
    /// The plus or the minus of a step button.
    Sign,
}

/// A part of a widget as the theme states it.
#[derive(Clone, Copy, Debug)]
struct Part {
    name: &'static str,
    kind: Kind,
    /// Its colour in the enabled widget.
    rest: Color,
    /// The colour the theme gives the disabled part of its own, no fade over it; `None` where it
    /// states the enabled one or the resting one of a plain widget for it.
    own: Option<Color>,
    /// The colour the fade dims where it has none of its own: the one the theme states for the
    /// disabled part, a plain widget's at rest where its rule for `DISABLED` comes last (adwaita's
    /// primary button and its selected row).
    faded: Color,
    /// The ground and the opaque fill on it that is dimmed under the part, which fades with it as
    /// one ([`crate::fade::on_fill`]).
    on: Option<[Color; 2]>,
    /// Of a line, `rest`, `own` and `faded` over the fill it lies on: it is painted in them where
    /// the fill ends at its inner edge, and as stated where the fill goes on under it.
    over: Option<(Color, Option<Color>, Color)>,
}

/// `part` on `fill`, itself on `ground`: the two fade as one where the fade dims an opaque fill.
fn on(part: Option<Part>, fill: Option<Part>, ground: Color) -> Option<Part> {
    let fill = fill.filter(|fill| fill.own.is_none() && fill.faded.is_opaque());
    part.map(|part| Part {
        on: fill.map(|fill| [ground, fill.faded]),
        ..part
    })
}

/// A part of the colour `color` gives in a state, in a widget `held` in one; none where the theme
/// states none or a transparent one.
fn part(
    name: &'static str,
    kind: Kind,
    held: S,
    color: impl Fn(S) -> Option<Color>,
) -> Option<Part> {
    let shown = |state| color(state).filter(|c| *c != Color::TRANSPARENT);
    let rest = shown(held)?;
    let off = shown(held | S::DISABLED);
    Some(Part {
        name,
        kind,
        rest,
        own: off.filter(|own| *own != rest && Some(*own) != shown(S::NONE)),
        faded: off.unwrap_or(rest),
        on: None,
        over: None,
    })
}

fn text(
    words: &'static str,
    held: S,
    style: impl Fn(S) -> TextStyle,
    unstated: Option<Color>,
) -> Option<Part> {
    part("label", Kind::Text(words), held, |state| {
        reads::text_color_of(&style(state)).or(unstated)
    })
}

fn fill_at(style: &PartStyle) -> Option<Color> {
    reads::fill_of(style, "").ok().flatten()
}

fn fill(name: &'static str, held: S, style: impl Fn(S) -> PartStyle) -> Option<Part> {
    part(name, Kind::Shape, held, |state| fill_at(&style(state)))
}

/// A part's line, and that line over its fill, or over `ground` where it has none.
fn line(
    name: &'static str,
    held: S,
    ground: Color,
    style: impl Fn(S) -> PartStyle,
) -> Option<Part> {
    let drawn = |composed: bool| {
        part(name, Kind::Shape, held, |state| {
            let style = style(state);
            let width = reads::stroke_width_of(&style)?;
            let color = reads::stroke_color_of(&style).filter(|_| width > 0.0)?;
            let under = ground.blend(fill_at(&style).unwrap_or(ground));
            Some(if composed { under.blend(color) } else { color })
        })
    };
    let over = drawn(true).map(|over| (over.rest, over.own, over.faded));
    drawn(false).map(|line| Part { over, ..line })
}

/// The one line a part states on some of its sides, at the opacity it states of the part.
fn side_line(name: &'static str, held: S, style: impl Fn(S) -> PartStyle) -> Option<Part> {
    part(name, Kind::Shape, held, |state| {
        let style = style(state);
        let stated = style.stated.contains(PartStated::OPACITY);
        let opacity = if stated { style.opacity } else { 1.0 };
        let sides = native_theme_egui::edge_strokes_of(&style);
        let line = sides.into_iter().flatten().next()?;
        Some(line.color.gamma_multiply(opacity))
    })
}

/// An icon in one colour, `unstated` where the theme states none.
fn mark(
    name: &'static str,
    held: S,
    style: impl Fn(S) -> IconStyle,
    unstated: impl Fn(S) -> Option<Color>,
) -> Option<Part> {
    part(name, Kind::Shape, held, |state| {
        let style = style(state);
        reads::icon(&style).or_else(|| Some(reads::at_icon_opacity(unstated(state)?, &style)))
    })
}

/// An icon in its own colours: white, the tint that changes none, at the stated opacity.
fn icon(held: S, style: impl Fn(S) -> IconStyle) -> Option<Part> {
    part("icon", Kind::Image, held, |state| {
        Some(reads::at_icon_opacity(Color::WHITE, &style(state)))
    })
}

type Add = Box<dyn Fn(&mut egui::Ui, bool)>;
type Parts = Box<dyn Fn(&Resolved) -> Vec<Option<Part>>>;

struct Case {
    name: String,
    add: Add,
    parts: Parts,
    /// The opacity the theme states for the widget its own switch disables, `colors`' where none.
    opacity: fn(&Resolved) -> Option<f32>,
    /// Whether it is faded as one widget over the window ([`crate::fade::fade_as_one`]).
    as_one: bool,
    /// Whether `parts` are all it draws.
    whole: bool,
}

fn case(
    name: impl Into<String>,
    add: impl Fn(&mut egui::Ui, bool) + 'static,
    parts: impl Fn(&Resolved) -> Vec<Option<Part>> + 'static,
) -> Case {
    Case {
        name: name.into(),
        add: Box::new(add),
        parts: Box::new(parts),
        opacity: |_| None,
        as_one: false,
        whole: true,
    }
}

impl Case {
    fn faded_by(self, opacity: fn(&Resolved) -> Option<f32>) -> Self {
        Self { opacity, ..self }
    }

    fn faded_as_one(self) -> Self {
        Self {
            as_one: true,
            ..self
        }
    }

    /// It draws parts too that are not its own or are looked at elsewhere.
    fn among_others(self) -> Self {
        Self {
            whole: false,
            ..self
        }
    }
}

fn image() -> egui::Image<'static> {
    let texture = egui::TextureId::User(1);
    egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
}

fn window(r: &Resolved) -> Color {
    reads::window_background(r).unwrap_or_default()
}

fn body(r: &Resolved) -> Option<Color> {
    reads::body_text(r)
}

fn button_parts(r: &Resolved, kind: ButtonKind, on: bool, icons: bool) -> Vec<Option<Part>> {
    let query = |state| match kind {
        ButtonKind::Primary => ButtonQuery::primary().state(state),
        ButtonKind::Flat => ButtonQuery::flat().state(state),
        _ => ButtonQuery::new(state),
    };
    let tool = kind == ButtonKind::Tool;
    let mut held = if on { S::CHECKED } else { S::NONE };
    if kind == ButtonKind::Default {
        held |= S::DEFAULT;
    }
    let look = |state: S| match tool {
        true => r.toolbar.button(state),
        false => r.button.body(query(state)),
    };
    let words = |state: S| match tool {
        true => r.toolbar.button_label(state),
        false => r.button.label(query(state)),
    };
    // a rule for the disabled button that names no variant may give a primary one the plain
    // button's label at rest: drawn as stated, and dimmed by the fade; one that is on keeps the
    // enabled one's with its fill, where the theme states no other fill for `DISABLED`: the
    // connector's `Disabled` cell takes the pair as one
    let plain = reads::text_color_of(&r.button.label(S::NONE));
    let same_fill = fill_at(&look(held)) == fill_at(&look(held | S::DISABLED));
    let kept = on && kind == ButtonKind::Primary && same_fill;
    let label = text("Word", held, words, None).map(|label| Part {
        own: label.own.filter(|own| Some(*own) != plain),
        faded: if kept { label.rest } else { label.faded },
        ..label
    });
    // a tool button that is on takes the scope's fill and label where the toolbar states neither
    let scopes = tool && on && {
        let (body, text) = (look(held), words(held));
        !body.from_state.contains(PartStated::FILL) && !text.from_state.contains(TextStated::COLOR)
    };
    let framed = on || !matches!(kind, ButtonKind::Flat | ButtonKind::Tool);
    let frame = fill("fill", held, look).filter(|_| framed);
    let label = self::on(label.filter(|_| !scopes), frame, window(r));
    let mut parts = vec![
        label,
        icon(held, |state| match tool {
            true => r.toolbar.button_icon(state),
            false => r.button.icon(query(state)),
        })
        .filter(|_| icons),
    ];
    if framed {
        parts.push(frame);
        parts.push(line("line", held, Color::TRANSPARENT, look));
    }
    parts
}

fn field_parts(r: &Resolved, words: &'static str) -> Vec<Option<Part>> {
    let field = |state| r.input.field(state);
    // painted over the frame, not composed with its fill
    let line = |state| {
        let width = reads::stroke_width_of(&field(state))?;
        reads::stroke_color_of(&field(state)).filter(|_| width > 0.0)
    };
    vec![
        fill("fill", S::NONE, field),
        part("line", Kind::Shape, S::NONE, line),
        text(words, S::NONE, |state| r.input.text(state), None),
    ]
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for kind in [
        ButtonKind::Push,
        ButtonKind::Default,
        ButtonKind::Primary,
        ButtonKind::Flat,
        ButtonKind::Tool,
    ] {
        for on in [false, true] {
            // a default button that is on keeps the default one's line, which its enabled query
            // does not answer: no matter of the disabled look
            if on && kind == ButtonKind::Default {
                continue;
            }
            let button = move |ui: &mut egui::Ui, enabled| {
                let button = Button::new((image(), "Word")).kind(kind).selected(on);
                ui.add(button.enabled(enabled));
            };
            let parts = move |r: &Resolved| button_parts(r, kind, on, true);
            let case = case(format!("{kind:?} button, on {on}"), button, parts);
            cases.push(match kind {
                ButtonKind::Tool => case,
                _ => case.faded_by(|r| r.button.disabled_opacity),
            });
        }
    }
    for (name, held) in [
        ("off", S::NONE),
        ("on", S::CHECKED),
        ("mixed", S::INDETERMINATE),
    ] {
        let check_box = move |ui: &mut egui::Ui, enabled| {
            let mut on = held == S::CHECKED;
            let check_box = CheckBox::new(&mut on, "Word").indeterminate(held == S::INDETERMINATE);
            ui.add(check_box.enabled(enabled));
        };
        let parts = move |r: &Resolved| {
            let c = &r.checkbox;
            let marked = held != S::NONE;
            vec![
                text("Word", held, |state| c.label(state), body(r)),
                fill("box", held, |state| c.indicator(state)),
                line("line", held, window(r), |state| c.indicator(state)),
                mark("mark", held, |state| c.checkmark(state), |_| None).filter(|_| marked),
            ]
        };
        cases.push(
            case(format!("check box, {name}"), check_box, parts)
                .faded_by(|r| r.checkbox.disabled_opacity)
                .faded_as_one(),
        );
    }
    cases.push(
        case(
            "check row",
            |ui, enabled| {
                ui.add_enabled(enabled, CheckRow::new(&mut false, "Word"));
            },
            |r| {
                let kind = ListKind {
                    variant: ListVariant::Plain,
                    alternate: false,
                };
                let label = |state| r.list.item_label(ListQuery::new(state).variant(kind));
                // without a stated box the row is the crate's check box
                let boxed = r
                    .list
                    .item_check(S::NONE)
                    .min_size
                    .iter()
                    .all(Option::is_some);
                vec![text("Word", S::NONE, label, None).filter(|_| boxed)]
            },
        )
        .among_others(),
    );
    cases.push(
        case(
            "editable drop-down",
            |ui, enabled| {
                let mut text = "Word".to_owned();
                let _ = ComboBox::from_id_salt("e").enabled(enabled).show_editable(
                    ui,
                    &mut text,
                    1,
                    |_| "Word",
                );
            },
            |r| {
                let mut parts = field_parts(r, "Word");
                let own = |state| reads::text_color_of(&r.input.text(state));
                let arrow = |state| r.combo_box.edit_chevron(state);
                parts.push(mark("arrow", S::NONE, arrow, own));
                parts
            },
        )
        .faded_by(|r| r.input.disabled_opacity),
    );
    cases.push(
        case(
            "drop-down with an icon",
            |ui, enabled| {
                ComboBox::from_id_salt("i")
                    .enabled(enabled)
                    .selected_text("Word")
                    .selected_image(image(), 16.0)
                    .show_ui(ui, |_| ());
            },
            |r| vec![icon(S::NONE, |state| r.list.item_icon(state))],
        )
        .faded_by(|r| r.combo_box.disabled_opacity)
        .among_others(),
    );
    cases.push(
        case(
            "drop-down of colours",
            |ui, enabled| {
                ComboBox::from_id_salt("c")
                    .enabled(enabled)
                    .selected_color(Color::RED)
                    .show_ui(ui, |_| ());
            },
            |_| vec![part("colour", Kind::Shape, S::NONE, |_| Some(Color::RED))],
        )
        .faded_by(|r| r.combo_box.disabled_opacity)
        .among_others(),
    );
    #[cfg(feature = "datepicker")]
    cases.push(
        case(
            "date button",
            |ui, enabled| {
                let mut date = jiff::civil::date(2026, 12, 29);
                let button = crate::date_picker::DatePickerButton::new(&mut date);
                ui.add(button.format(|_| "Word".to_owned()).enabled(enabled));
            },
            |r| button_parts(r, ButtonKind::Push, false, false),
        )
        .faded_by(|r| r.button.disabled_opacity),
    );
    cases.push(
        case(
            "line field",
            |ui, enabled| {
                let mut text = "Word".to_owned();
                ui.add(LineField::new(&mut text).enabled(enabled));
            },
            |r| field_parts(r, "Word"),
        )
        .faded_by(|r| r.input.disabled_opacity),
    );
    cases.push(
        case(
            "empty line field",
            |ui, enabled| {
                let mut text = String::new();
                ui.add(LineField::new(&mut text).hint_text("Word").enabled(enabled));
            },
            |r| {
                let mut parts = field_parts(r, "");
                parts.pop();
                let hint = |state| r.input.placeholder(state);
                parts.push(text("Word", S::NONE, hint, None));
                parts
            },
        )
        .faded_by(|r| r.input.disabled_opacity),
    );
    cases.push(
        case(
            "spin box",
            |ui, enabled| {
                let mut value = 5.0;
                ui.add(SpinBox::new(&mut value, 0.0..=9.0).enabled(enabled));
            },
            |r| {
                let mut parts = field_parts(r, "5");
                let own = |state| reads::text_color_of(&r.input.text(state));
                let arrow = |state| r.input.step_arrow(state);
                // dimmed by an opacity alone they fade with the field too (GN-89.31)
                let ink = |state| reads::icon_ink(&arrow(state));
                let by_opacity = ink(S::NONE).is_some() && ink(S::NONE) == ink(S::DISABLED);
                // beside each other they are signs in buttons of their own, each with its line
                let row = matches!(r.input.step_buttons, Some(StepButtons::Row { .. }));
                parts.push(mark("arrows", S::NONE, arrow, own).map(|part| Part {
                    kind: if row { Kind::Sign } else { part.kind },
                    own: part.own.filter(|_| !by_opacity),
                    ..part
                }));
                // a button dimmed by an opacity fades with the field too (GN-89.31)
                let button = |state| r.input.step_button(state);
                let faded = button(S::DISABLED).stated.contains(PartStated::OPACITY);
                let line = side_line("button's line", S::NONE, button).filter(|_| row);
                parts.push(line.map(|line| Part {
                    own: line.own.filter(|_| !faded),
                    ..line
                }));
                parts
            },
        )
        .faded_by(|r| r.input.disabled_opacity),
    );
    cases.push(case(
        "group box",
        |ui, enabled| {
            ui.add_enabled_ui(enabled, |ui| group_box(ui, Some("Word"), |_| ()));
        },
        |r| {
            let container = |state| r.group_box.container(state);
            vec![
                fill("fill", S::NONE, container),
                line("line", S::NONE, window(r), container),
                text("Word", S::NONE, |state| r.group_box.title(state), body(r)),
            ]
        },
    ));
    type Link = fn(&mut egui::Ui) -> egui::Response;
    let links: [(&str, Link); 3] = [
        ("link in a text", |ui| ui.add(links::text_link(ui, "Word"))),
        ("link", |ui| ui.add(links::link(ui, "Word"))),
        ("link to a page", |ui| {
            ui.add(links::hyperlink(ui, "Word", "https://egui.rs"))
        }),
    ];
    for (name, add) in links {
        cases.push(case(
            name,
            move |ui, enabled| {
                ui.add_enabled_ui(enabled, add);
            },
            |r| vec![text("Word", S::NONE, |state| r.link.label(state), None)],
        ));
    }
    cases.push(
        case(
            "menu rows",
            |ui, enabled| {
                ui.add_enabled_ui(enabled, |ui| {
                    ui.add(menu::Item::new("Word").icon(image()).shortcut("Ctrl"));
                    menu::section(ui, "Section");
                    let _ = menu::separator(ui);
                    menu::SubMenu::new("Sub").show(ui, |_| ());
                });
            },
            |r| {
                let label = |state| r.menu.item_label(state);
                let ink = |state| reads::text_color_of(&label(state));
                let arrow = |state| r.menu.submenu_arrow(state);
                vec![
                    text("Word", S::NONE, label, None),
                    text("Sub", S::NONE, label, None),
                    text("Ctrl", S::NONE, |state| r.menu.shortcut(state), None),
                    text("Section", S::NONE, |_| r.menu.section_label.clone(), None),
                    fill("separator", S::NONE, |state| r.menu.separator(state)),
                    icon(S::NONE, |state| r.menu.icon(state)),
                    mark("arrow", S::NONE, arrow, ink),
                ]
            },
        )
        .among_others(),
    );
    cases.push(
        case(
            "title of a menu bar",
            |ui, enabled| {
                ui.add_enabled_ui(enabled, |ui| {
                    menu::BarTitle::new("Word").show(ui, |_| ());
                });
            },
            |r| {
                let label = |state| r.menu_bar.item_label(state);
                vec![text("Word", S::NONE, label, None)]
            },
        )
        .among_others(),
    );
    cases.push(
        case(
            "text of a progress bar",
            |ui, enabled| {
                ui.add_enabled(enabled, ProgressBar::new(0.5).show_percentage());
            },
            |r| {
                let label = |state| r.progress_bar.label(state);
                vec![text("50%", S::NONE, label, None)]
            },
        )
        .among_others(),
    );
    cases.push(
        case(
            "busy bar",
            |ui, enabled| {
                ui.add_enabled(enabled, ProgressBar::busy());
            },
            |r| {
                let track = |state| r.progress_bar.track(state);
                vec![fill("track", S::INDETERMINATE, track)]
            },
        )
        .faded_as_one()
        .among_others(),
    );
    cases.push(case(
        "side bar",
        |ui, enabled| {
            ui.set_max_width(300.0);
            ui.add_enabled_ui(enabled, |ui| {
                Sidebar::new("side")
                    .section("Section")
                    .item(SidebarItem::new("Word"))
                    .item(SidebarItem::new("Chosen").selected(true))
                    .show(ui);
            });
        },
        |r| {
            let s = &r.sidebar;
            let label = |state| s.item_label(state);
            let header = |state| {
                let header = s.section_header(state);
                match reads::text_color_of(&header) {
                    Some(_) => header,
                    None => label(state),
                }
            };
            // a heading the theme states no disabled colour for, where no opacity dims it either, is
            // in the disabled text's (`native_theme_egui::disabled_label`)
            let heading = |state: S| {
                let own = reads::text_color_of(&header(state));
                let undimmed = state.contains(S::DISABLED)
                    && r.colors.disabled_opacity >= 1.0
                    && own == reads::text_color_of(&header(S::NONE));
                match undimmed {
                    true => Some(reads::disabled_text_color(r)),
                    false => own,
                }
            };
            let chosen = S::SELECTED | S::UNFOCUSED_VIEW;
            let highlight = fill("highlight", chosen, |state| s.item(state));
            vec![
                part("label", Kind::Text("Section"), S::NONE, heading),
                text("Word", S::NONE, label, None),
                on(text("Chosen", chosen, label, None), highlight, window(r)),
                highlight,
            ]
        },
    ));
    cases.push(
        case(
            "range slider",
            |ui, enabled| {
                let (mut low, mut high) = (3.0, 7.0);
                let slider = RangeSlider::new(&mut low, &mut high, 0.0..=10.0).label("Word");
                let slider = slider.ticks([0.0, 5.0, 10.0], TickSide::Below);
                ui.add(slider.enabled(enabled));
            },
            |r| {
                let s = &r.slider;
                let label = |state: S| match state.contains(S::DISABLED) {
                    true => Some(reads::disabled_text_color(r)),
                    false => body(r),
                };
                // no mark where the theme states no width for one
                let ticks = s.tick(S::NONE).min_size[0].is_some();
                vec![
                    part("label", Kind::Text("Word"), S::NONE, label),
                    fill("mark", S::NONE, |state| s.tick(state)).filter(|_| ticks),
                    fill("passed mark", S::CHECKED, |state| s.tick(state)).filter(|_| ticks),
                    // over the track, which alone is seen where a disabled slider has none (kde.md D2)
                    part("stretch", Kind::Shape, S::NONE, |state| {
                        let track = fill_at(&s.track(state))?;
                        Some(track.blend(fill_at(&s.active_track(state)).unwrap_or_default()))
                    }),
                    fill("track", S::NONE, |state| s.track(state)),
                    fill("knob", S::NONE, |state| s.thumb(state)),
                    line("knob's line", S::NONE, window(r), |state| s.thumb(state)),
                ]
            },
        )
        .faded_by(|r| r.slider.disabled_opacity)
        .faded_as_one()
        .among_others(),
    );
    cases.push(
        case(
            "table",
            |ui, enabled| {
                ui.set_max_width(300.0);
                ui.add_enabled_ui(enabled, table);
            },
            |r| {
                let of = |state| view(ListVariant::Table, state);
                let title = |state| r.list.header_label(of(state));
                let grid = |state: S| {
                    let own = r.list.grid_color_disabled;
                    let own = own.filter(|_| state.contains(S::DISABLED));
                    Some(reads::to_color32(own.unwrap_or(r.list.grid_color)))
                };
                let arrow = |state| r.list.sort_arrow(of(state));
                let ink = |state| reads::text_color_of(&title(state));
                let mut parts = view_parts(r, ListVariant::Table);
                let header = fill("header", S::NONE, |state| r.list.header(of(state)));
                let ground = view_ground(r, ListVariant::Table);
                parts.extend([
                    header,
                    on(text("Kind", S::NONE, title, None), header, ground),
                    on(mark("sort arrow", S::NONE, arrow, ink), header, ground)
                        .filter(|_| r.list.ascending_arrow_up.is_some()),
                    part("grid", Kind::Shape, S::NONE, grid)
                        .filter(|_| r.list.grid_shown == Some(true)),
                ]);
                parts
            },
        )
        .among_others(),
    );
    cases.push(
        case(
            "list",
            |ui, enabled| {
                ui.set_max_width(300.0);
                ui.add_enabled_ui(enabled, |ui| {
                    List::new(ui).selected(&[1]).show(2, |ui, row| {
                        ui.label(if row == 1 { "Chosen" } else { "Word" });
                    });
                });
            },
            |r| view_parts(r, ListVariant::Plain),
        )
        .among_others(),
    );
    cases
}

fn view(variant: ListVariant, state: S) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant,
        alternate: false,
    })
}

/// The frame of a list or a table without the focus and its rows "Word" and "Chosen", the second
/// selected.
fn view_parts(r: &Resolved, variant: ListVariant) -> Vec<Option<Part>> {
    let container = |state| r.list.container(view(variant, state));
    let label = |state| r.list.item_label(view(variant, state));
    let highlight = |state| r.list.highlight(view(variant, state));
    let chosen = S::SELECTED | S::UNFOCUSED_VIEW;
    let highlight = fill("highlight", chosen, highlight);
    let label_on = on(
        text("Chosen", chosen, label, None),
        highlight,
        view_ground(r, variant),
    );
    vec![
        fill("fill", S::NONE, container),
        line("line", S::NONE, window(r), container),
        text("Word", S::NONE, label, None),
        label_on,
        highlight,
    ]
}

/// The colour under the rows and the titles of a disabled list or table.
fn view_ground(r: &Resolved, variant: ListVariant) -> Color {
    let frame = r.list.container(view(variant, S::DISABLED));
    window(r).blend(fill_at(&frame).unwrap_or_default())
}

/// A table of the columns "Name" and "Kind" and the rows "Word" and, selected, "Chosen".
fn table(ui: &mut egui::Ui) {
    Table::new(ui).show(|builder, look| {
        let table = builder
            .columns(egui_extras::Column::exact(100.0), 2)
            .header(look.header_height(), |mut row| {
                let _ = look.title(&mut row, "Name", Some(Sort::Ascending));
                let _ = look.title(&mut row, "Kind", None);
            });
        table.body(|mut body| {
            let rows = look.body(&mut body);
            for (words, selected) in [("Word", false), ("Chosen", true)] {
                body.row(look.row_height(), |row| {
                    rows.row(row, selected, |row| {
                        row.col(|ui| {
                            ui.label(words);
                        });
                        row.col(|_| {});
                    });
                });
            }
        });
    });
}

/// A colour painted, the words of a text and whether it is an image's.
#[derive(Clone, Debug)]
struct Ink {
    words: Option<String>,
    image: bool,
    color: Color,
}

/// What `shape` is painted in, transparent colours and a shadow's layers left out.
fn inks(shape: &egui::Shape) -> Vec<Ink> {
    let ink = |color| Ink {
        words: None,
        image: false,
        color,
    };
    let stroke = |width: f32, color| (width > 0.0).then(|| ink(color));
    let painted = match shape {
        egui::Shape::Text(line) => {
            let row = line.galley.rows.first();
            let vertex = row.and_then(|row| row.visuals.mesh.vertices.first());
            let color = vertex.map(|vertex| match vertex.color {
                Color::PLACEHOLDER => line.fallback_color,
                color => color,
            });
            let color = line.override_text_color.or(color);
            vec![color.map(|color| Ink {
                words: Some(line.galley.text().to_owned()),
                ..ink(color)
            })]
        }
        egui::Shape::Rect(rect) if rect.brush.is_some() => vec![Some(Ink {
            image: true,
            ..ink(rect.fill)
        })],
        egui::Shape::Rect(rect) => vec![
            Some(ink(rect.fill)),
            stroke(rect.stroke.width, rect.stroke.color),
        ],
        egui::Shape::Circle(circle) => vec![
            Some(ink(circle.fill)),
            stroke(circle.stroke.width, circle.stroke.color),
        ],
        egui::Shape::Path(path) => vec![
            Some(ink(path.fill)),
            match path.stroke.color {
                egui::epaint::ColorMode::Solid(color) => stroke(path.stroke.width, color),
                egui::epaint::ColorMode::UV(_) => None,
            },
        ],
        egui::Shape::LineSegment { stroke, .. } => vec![Some(ink(stroke.color))],
        egui::Shape::Mesh(mesh) => {
            let colors = mesh.vertices.iter().map(|vertex| vertex.color);
            let color = colors.max_by_key(Color::a);
            vec![color.filter(|c| [c.r(), c.g(), c.b()] != [0; 3]).map(ink)]
        }
        _ => Vec::new(),
    };
    let painted = painted.into_iter().flatten();
    painted
        .filter(|ink| ink.color != Color::TRANSPARENT)
        .collect()
}

/// Whether `got` is `want`, but for the few roundings between them.
fn near(got: Color, want: Color) -> bool {
    let (got, want) = (got.to_array(), want.to_array());
    got.iter()
        .zip(want)
        .all(|(got, want)| got.abs_diff(want) <= 2)
}

/// What is wrong with the widget of `case` in the theme `r` of `ctx`.
fn faults(case: &Case, ctx: &egui::Context, r: &Resolved) -> Vec<String> {
    let draw = |enabled: bool, outer: bool| {
        let _ = pass(ctx, idle(), |_| ());
        let show = |ui: &mut egui::Ui| {
            if outer {
                ui.disable();
            }
            (case.add)(ui, enabled);
        };
        for _ in 0..2 {
            let _ = pass(ctx, idle(), show);
        }
        let out = pass(ctx, idle(), show);
        flat(&out.shapes).iter().flat_map(inks).collect::<Vec<_>>()
    };
    let parts: Vec<Part> = (case.parts)(r).into_iter().flatten().collect();
    let common = r.colors.disabled_opacity;
    let ground = window(r);
    let resting = draw(true, false);
    let mut faults = Vec::new();
    for (way, enabled, outer) in [
        ("enabled", true, false),
        ("disabled by its switch", false, false),
        ("in a disabled Ui", true, true),
    ] {
        let drawn = draw(enabled, outer);
        let dimmed = outer || !enabled;
        // a disabled `Ui` fades by its own opacity, whatever widget is in it
        let opacity = match outer {
            true => common,
            false => (case.opacity)(r).unwrap_or(common),
        };
        let fade = |rest: Color| match case.as_one {
            true => ground.lerp_to_gamma(ground.blend(rest), opacity),
            false => rest.gamma_multiply(opacity),
        };
        // a mark on an opaque fill, the pair faded over `ground`
        let pair = |ground: Color, fill: Color, mark: Color| {
            ground.lerp_to_gamma(fill.blend(mark), opacity)
        };
        let want = |part: &Part| match (dimmed, part.on) {
            (false, _) => part.rest,
            (true, Some([ground, fill])) if opacity < 1.0 => {
                part.own.unwrap_or_else(|| pair(ground, fill, part.faded))
            }
            (true, _) => part.own.unwrap_or_else(|| fade(part.faded)),
        };
        let is = |part: &Part, ink: &Ink| {
            let kind = match part.kind {
                Kind::Text(text) => ink.words.as_deref() == Some(text),
                Kind::Image => ink.image,
                Kind::Shape => ink.words.is_none() && !ink.image,
                Kind::Sign => matches!(ink.words.as_deref(), Some("+" | "\u{2212}" | "-")),
            };
            let over = part.over.map(|(rest, own, faded)| Part {
                rest,
                own,
                faded,
                ..*part
            });
            kind && (near(ink.color, want(part))
                || over.is_some_and(|over| near(ink.color, want(&over))))
        };
        for part in &parts {
            if !drawn.iter().any(|ink| is(part, ink)) {
                let (name, want) = (part.name, want(part));
                faults.push(format!(
                    "{way}: the {name} is not drawn in {want:?}, {part:?}: {drawn:?}"
                ));
            }
        }
        if case.whole && dimmed {
            // a part the theme states no look for is egui's at rest, dimmed once, a text with
            // the opaque fill under it
            let fills = || resting.iter().filter(|rest| rest.words.is_none());
            let once = |ink: &Ink| {
                resting.iter().any(|rest| {
                    near(ink.color, fade(rest.color))
                        || rest.words.is_some()
                            && ink.words == rest.words
                            && fills().any(|fill| {
                                fill.color.is_opaque()
                                    && near(ink.color, pair(ground, fill.color, rest.color))
                            })
                })
            };
            for ink in &drawn {
                if !parts.iter().any(|part| is(part, ink)) && !once(ink) {
                    faults.push(format!("{way}: {ink:?} is no part's"));
                }
            }
        }
    }
    faults
}

/// kde-breeze over BreezeLight.colors' backgrounds and texts read from the system with its
/// `[ColorEffects:Disabled]` off, `Enable=false`: its disabled colours are the enabled ones.
fn undimmed_kde() -> NtTheme {
    use native_theme_egui::native_theme::{
        Color as Stated, Contrast, KdeColorEffect, KdeColorEffects, KdeContrastEffect,
        KdeIntensityEffect, KdeStateEffects, OsColors, OsSurfaceOverrides, Scheme, SurfaceColors,
        SystemOverrides,
    };
    let set = |[r, g, b]: [u8; 3]| {
        let background = Stated::from_srgb8(r, g, b, u8::MAX);
        let text = Stated::from_srgb8(0x23, 0x26, 0x29, u8::MAX);
        Some(SurfaceColors::new(
            Some(background),
            Some(text),
            None,
            None,
            None,
        ))
    };
    let mut surfaces = OsSurfaceOverrides::default();
    surfaces.window = set([0xef, 0xf0, 0xf1]);
    surfaces.view = set([0xff; 3]);
    surfaces.button = set([0xfc; 3]);
    let off = KdeStateEffects::new(
        false,
        KdeIntensityEffect::None,
        0.0,
        KdeColorEffect::None,
        0.0,
        Stated::from_srgb8(0, 0, 0, u8::MAX),
        KdeContrastEffect::None,
        0.0,
    );
    let mut colors = OsColors::default();
    colors.surfaces = Some(surfaces);
    colors.kde_effects = Some(KdeColorEffects::new(None, Some(off), false));
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
    NtTheme::preset(Preset::KdeBreeze).with_system_overrides(system)
}

/// The widgets new since 0.8.2 that can be disabled as a whole, by their own switch and in a
/// disabled `Ui`, light and dark: adwaita dims by its opacity alone, kde-breeze by its colours,
/// ios-13 some parts by each. "own" is adwaita with an opacity of the widgets' own that is not
/// `colors.disabled_opacity`: one its own switch disables takes its own alone; "undimmed" is
/// [`undimmed_kde`]. The date picker's calendar is none of them: it opens in a popup of its own
/// from an enabled button alone. Nor is a tab, egui's button in the application's scope, of which
/// `tab::label_on_row` finishes the label alone (`faded_labels.rs`).
#[test]
fn a_disabled_widget_is_dimmed_once_in_every_part() -> TestResult {
    let mut patch = String::new();
    for widget in ["button", "checkbox", "combo_box", "input", "slider"] {
        patch.push_str(&format!("[widgets.{widget}]\ndisabled_opacity = 0.75\n"));
    }
    let mut found = Vec::new();
    for (preset, theme) in [
        ("adwaita", NtTheme::preset(Preset::Adwaita)),
        ("kde-breeze", NtTheme::preset(Preset::KdeBreeze)),
        ("ios-13", NtTheme::preset(Preset::Ios13)),
        ("own", patched_theme(Preset::Adwaita, &patch)),
        ("undimmed", undimmed_kde()),
    ] {
        for dark in [false, true] {
            let ctx = installed_still(&theme);
            if dark {
                ctx.set_theme(egui::Theme::Dark);
                let _ = pass(&ctx, idle(), |_| ());
            }
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("an atlas is installed")?;
            let r = atlas.resolved(&ctx).ok_or("a theme is installed")?;
            for case in cases() {
                for fault in faults(&case, &ctx, r) {
                    found.push(format!("{preset} dark={dark} {}: {fault}", case.name));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    Ok(())
}

/// The colours `add` paints in `ctx`, the theme's motion still.
fn drawn_by(ctx: &egui::Context, add: impl Fn(&mut egui::Ui)) -> Vec<Ink> {
    let _ = pass(ctx, idle(), |_| ());
    for _ in 0..2 {
        let _ = pass(ctx, idle(), &add);
    }
    let out = pass(ctx, idle(), &add);
    flat(&out.shapes).iter().flat_map(inks).collect()
}

/// Colours of disabled parts as their sources give them, not as the resolved theme does:
/// kde-breeze's placeholder (kde-more.md K896) and a grey icon of the window's text on the window
/// (K224), ios-13's button label (WebKit's `tertiaryLabel`, 0.298 of it), adwaita's primary
/// button's, white as enabled, at a half (platform-facts.md §2.1.3 `accent_text_color` and
/// §2.1.6 `disabled_opacity`), light and dark, and the one of a scheme with no disabled effect,
/// Breeze's ButtonText.
#[test]
fn disabled_parts_are_drawn_in_the_colours_of_the_facts() -> TestResult {
    let hint = |ui: &mut egui::Ui| {
        let mut text = String::new();
        ui.add(LineField::new(&mut text).hint_text("Word").enabled(false));
    };
    let push = |ui: &mut egui::Ui| {
        ui.add(Button::new("Word").enabled(false));
    };
    let primary = |ui: &mut egui::Ui| {
        let button = Button::new("Word").kind(ButtonKind::Primary);
        ui.add(button.enabled(false));
    };
    let icon = |ui: &mut egui::Ui| {
        let button = Button::new((image(), "Word")).kind(ButtonKind::Tool);
        ui.add(button.enabled(false));
    };
    type Add = fn(&mut egui::Ui);
    let clear = Color::from_rgba_unmultiplied;
    let (kde, ios) = (Preset::KdeBreeze, Preset::Ios13);
    let adwaita = NtTheme::preset(Preset::Adwaita);
    let labels: [(NtTheme, bool, Add, Color); 7] = [
        (
            NtTheme::preset(kde),
            false,
            hint,
            Color::from_rgb(0xc2, 0xc8, 0xce),
        ),
        (
            NtTheme::preset(kde),
            true,
            hint,
            Color::from_rgb(0x42, 0x46, 0x4a),
        ),
        (
            NtTheme::preset(ios),
            false,
            push,
            clear(0x3c, 0x3c, 0x43, 0x4c),
        ),
        (
            NtTheme::preset(ios),
            true,
            push,
            clear(0xeb, 0xeb, 0xf5, 0x4c),
        ),
        // white on the accent, the pair at a half over the window #fafafb and #222226
        (
            adwaita.clone(),
            false,
            primary,
            Color::from_rgb(0xfc, 0xfc, 0xfd),
        ),
        (adwaita, true, primary, Color::from_rgb(0x90, 0x90, 0x92)),
        (
            undimmed_kde(),
            false,
            primary,
            Color::from_rgb(0x23, 0x26, 0x29),
        ),
    ];
    let still = |theme: &NtTheme, dark: bool| {
        let ctx = installed_still(theme);
        if dark {
            ctx.set_theme(egui::Theme::Dark);
        }
        ctx
    };
    for (theme, dark, add, want) in labels {
        let drawn = drawn_by(&still(&theme, dark), add);
        let label = drawn
            .iter()
            .find(|ink| ink.words.as_deref() == Some("Word"));
        let label = label.ok_or("no label is drawn")?.color;
        assert!(near(label, want), "{label:?}, not {want:?}");
    }
    let greys = [
        (false, 37, [0xef, 0xf0, 0xf1], [0x8a, 0x8b, 0x8b]),
        (true, 252, [0x20, 0x23, 0x26], [0x8e, 0x8f, 0x91]),
    ];
    for (dark, grey, [r, g, b], [to_r, to_g, to_b]) in greys {
        let drawn = drawn_by(&still(&NtTheme::preset(kde), dark), icon);
        let tint = drawn.iter().find(|ink| ink.image).ok_or("no icon")?.color;
        let shown = Color::from_rgb(r, g, b).blend(Color::from_gray(grey) * tint);
        let want = Color::from_rgb(to_r, to_g, to_b);
        assert!(near(shown, want), "{shown:?}, not {want:?}");
    }
    Ok(())
}

/// An application that disables a `Ui` and sets its painter's opacity itself gets that opacity:
/// taking egui's fade back makes no part more opaque than the theme states it.
#[test]
fn an_opacity_set_after_disabling_is_not_exceeded() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::Ios13));
    let drawn = drawn_by(&ctx, |ui| {
        ui.disable();
        ui.set_opacity(1.0);
        ui.add(Button::new("Word"));
    });
    let label = drawn
        .iter()
        .find(|ink| ink.words.as_deref() == Some("Word"));
    let label = label.ok_or("no label is drawn")?.color;
    let want = Color::from_rgba_unmultiplied(0x3c, 0x3c, 0x43, 0x4c);
    assert!(near(label, want), "{label:?}, not {want:?}");
    Ok(())
}

/// A widget faded as one, by its own switch and in a disabled `Ui`, draws the part a theme states
/// a disabled colour for in it as stated, and fades the mark on a fill it states one for over that
/// fill.
#[test]
fn a_widget_faded_as_one_fades_no_colour_of_its_own() -> TestResult {
    type Add = fn(&mut egui::Ui, bool);
    let check: Add = |ui, enabled| {
        ui.add(CheckBox::new(&mut true, "Word").enabled(enabled));
    };
    let radio: Add = |ui, enabled| {
        ui.add(RadioButton::new(true, "Word").enabled(enabled));
    };
    let switch: Add = |ui, enabled| {
        ui.add(Switch::new(&mut true).label("Word").enabled(enabled));
    };
    let slider: Add = |ui, enabled| {
        ui.add(Slider::new(&mut 5.0, 0.0..=10.0).enabled(enabled));
    };
    let own = Color::from_rgb(0x40, 0xc0, 0x40);
    let half = |fill: Color, mark: Color| fill.lerp_to_gamma(fill.blend(mark), 0.5);
    let cases: [(&str, &str, Add, bool, Option<Mark>); 11] = [
        ("checkbox", "label.color", check, true, None),
        (
            "checkbox",
            "indicator.fill",
            check,
            false,
            Some(|r| reads::icon(&r.checkbox.checkmark(S::CHECKED | S::DISABLED))),
        ),
        ("checkbox", "checkmark.color", check, false, None),
        ("radio", "label.color", radio, true, None),
        (
            "radio",
            "indicator.fill",
            radio,
            false,
            Some(|r| fill_at(&r.radio.dot(S::CHECKED | S::DISABLED))),
        ),
        ("radio", "dot.fill", radio, false, None),
        ("switch", "label.color", switch, true, None),
        (
            "switch",
            "track.fill",
            switch,
            false,
            Some(|r| fill_at(&r.switch.thumb(S::CHECKED | S::DISABLED))),
        ),
        ("switch", "thumb.fill", switch, false, None),
        ("slider", "track.fill", slider, false, None),
        ("slider", "thumb.fill", slider, false, None),
    ];
    for (widget, home, add, words, mark) in cases {
        let states = ["\"disabled\"", "\"disabled\", \"checked\""].map(|states| {
            format!("[[widgets.{widget}.rules]]\nstates = [{states}]\n{home} = \"#40c040\"\n")
        });
        let patch = format!(
            "[widgets.{widget}]\ndisabled_opacity = 0.5\n{}",
            states.concat()
        );
        let theme = patched_theme(Preset::Adwaita, &patch);
        let ctx = installed_still(&theme);
        let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("an atlas is installed")?;
        let r = atlas.resolved(&ctx).ok_or("a theme is installed")?;
        for outer in [false, true] {
            let drawn = drawn_by(&ctx, |ui| {
                if outer {
                    ui.disable();
                }
                add(ui, outer);
            });
            let case = format!("{widget}.{home}, in a disabled Ui: {outer}");
            let stated = |ink: &Ink| ink.color == own && ink.words.is_some() == words;
            assert!(drawn.iter().any(stated), "{case}: {drawn:?}");
            let Some(mark) = mark else { continue };
            let want = half(own, mark(r).ok_or("no mark")?);
            let faded = |ink: &Ink| near(ink.color, want);
            assert!(drawn.iter().any(faded), "{case}: no {want:?} in {drawn:?}");
        }
    }
    Ok(())
}

/// The colour a theme states a mark on another part in.
type Mark = fn(&Resolved) -> Option<Color>;
