//! E3: a menu's rows ([`menu::Item`], [`menu::SubMenu`], [`menu::BarTitle`]).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::containers::menu::{MenuConfig, SubMenu as EguiSubMenu};
use native_theme_egui::native_theme::{Direction, PartStated, PartStyle, WidgetState};

use crate::menu::{self, BarTitle, Item, SubMenu};

/// The colour of the text `text` in a pass: its first section's where the text states one, else
/// the colour it falls back to.
fn text_colour(out: &egui::FullOutput, text: &str) -> Option<egui::Color32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => {
            let own = t.galley.job.sections.first().map(|s| s.format.color);
            Some(
                own.filter(|c| *c != egui::Color32::PLACEHOLDER)
                    .unwrap_or(t.fallback_color),
            )
        }
        _ => None,
    })
}

/// The left edge of the text `text` in a pass.
fn text_left(out: &egui::FullOutput, text: &str) -> Option<f32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.pos.x + t.galley.rect.left()),
        _ => None,
    })
}

/// The right edge of the text `text` in a pass.
fn text_right(out: &egui::FullOutput, text: &str) -> Option<f32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.pos.x + t.galley.rect.right()),
        _ => None,
    })
}

/// The fill painted over exactly `rect`, other than transparent.
fn fill_over(out: &egui::FullOutput, rect: egui::Rect) -> Option<egui::epaint::RectShape> {
    rects(out)
        .into_iter()
        .find(|s| s.rect == rect && s.fill != egui::Color32::TRANSPARENT)
}

/// The fill `part` states, `None` where it states none.
pub(super) fn stated_fill(part: &PartStyle) -> Option<egui::Color32> {
    native_theme_egui::fill_of(part, "menu.item.fill").unwrap()
}

/// An input at `time` with `events`, the window focused.
fn at_with(time: f64, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        time: Some(time),
        events,
        focused: true,
        ..Default::default()
    }
}

fn moved(pos: egui::Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(pos)]
}

fn button(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// Each state of an item takes its own look: fill, outline, label and shortcut colour, under
/// kde-breeze light and dark.
#[test]
fn menu_item_states_take_each_look() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, context) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = theme.resolve(&context);
        for (name, q) in [
            ("rest", WidgetState::NONE),
            ("hover", WidgetState::HOVER),
            ("pressed", WidgetState::HOVER | WidgetState::PRESSED),
            ("disabled", WidgetState::DISABLED),
        ] {
            let ctx = installed(&theme);
            ctx.set_theme(scheme);
            let enabled = q != WidgetState::DISABLED;
            let add = |ui: &mut egui::Ui| {
                ui.set_width(300.0);
                ui.add(Item::new("Open").shortcut("Ctrl+O").enabled(enabled))
            };
            let (_, first) = response(&ctx, at(0.0), add);
            let events = match name {
                "hover" => moved(first.rect.center()),
                "pressed" => button(first.rect.center(), true),
                _ => moved(egui::pos2(500.0, 500.0)),
            };
            let _ = response(&ctx, at_with(0.1, events), add);
            let (out, item) = response(&ctx, at(0.2), add);
            let part = r.menu.item(q);
            let fill = fill_over(&out, item.rect);
            assert_eq!(
                fill.as_ref().map(|s| s.fill),
                stated_fill(&part).filter(|fill| *fill != egui::Color32::TRANSPARENT),
                "{name}: fill"
            );
            if let (Some(fill), Some(width), Some(color)) = (
                fill,
                native_theme_egui::stroke_width_of(&part),
                native_theme_egui::stroke_color_of(&part),
            ) {
                assert_eq!(fill.stroke, egui::Stroke::new(width, color), "{name}: line");
            }
            assert_eq!(
                text_colour(&out, "Open"),
                native_theme_egui::text_color_of(&r.menu.item_label(q)),
                "{name}: label"
            );
            assert_eq!(
                text_colour(&out, "Ctrl+O"),
                native_theme_egui::text_color_of(&r.menu.shortcut(q)),
                "{name}: shortcut"
            );
        }
    }
    Ok(())
}

/// A highlighted item's corners where the theme states none for `menu.item`: those of a button in
/// the `Role::Menu` scope it stands in, as egui rounds a menu's own rows (the theme's button's, a
/// menu panel's under material-3); a stated radius, 0 too, is drawn as stated.
#[test]
fn an_items_unstated_corners_are_its_menus_buttons() {
    let square = "[[widgets.menu.rules]]\nstates = []\nitem.corners = 0.0\n";
    for &preset in Preset::ALL {
        let own = NtTheme::preset(preset);
        for (theme, patched) in [(own, false), (patched_theme(preset, square), true)] {
            let r = theme.resolve(&ThemeContext::light());
            let stated = native_theme_egui::radius_of(&r.menu.item(WidgetState::HOVER));
            let want = match (patched, stated) {
                (true, _) => 0.0,
                (false, Some(radius)) => radius,
                (false, None) if preset == Preset::Material3 => {
                    native_theme_egui::radius_of(&r.menu.panel(WidgetState::NONE)).unwrap()
                }
                (false, None) => {
                    native_theme_egui::radius_of(&r.button.body(WidgetState::NONE)).unwrap()
                }
            };
            let ctx = installed_still(&theme);
            let add = |ui: &mut egui::Ui| {
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                style.apply(ui.style_mut());
                ui.set_width(300.0);
                ui.add(Item::new("Open"))
            };
            let (_, first) = response(&ctx, at(0.0), add);
            let _ = response(&ctx, at_with(0.1, moved(first.rect.center())), add);
            let (out, item) = response(&ctx, at(0.2), add);
            let fill = fill_over(&out, item.rect).unwrap();
            assert_eq!(
                fill.corner_radius,
                egui::CornerRadius::from(want),
                "{preset:?}, patched square: {patched}"
            );
        }
    }
}

/// The texture and tint of the one image of 16 points painted in a pass.
pub(super) fn picture(out: &egui::FullOutput) -> Option<(egui::TextureId, egui::Color32)> {
    rects(out).into_iter().find_map(|s| {
        let texture = s.brush.as_ref()?.fill_texture_id;
        (texture != egui::TextureId::default()).then_some((texture, s.fill))
    })
}

/// A disabled item's icon is at `menu.icon(DISABLED).opacity`, in the grey picture the caller
/// gives where the theme states `Grayscale`, else in its own (kde-more.md K224); an item whose
/// label changes its colour takes the selected picture, and neither of the two at rest. A row of
/// a drop-down's list has its image at `list.item_icon(DISABLED).opacity`.
#[test]
fn an_item_draws_the_picture_of_its_state() -> TestResult {
    let image = |id: u64| {
        let texture = egui::TextureId::User(id);
        egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
    };
    let white = egui::Color32::WHITE;
    let half = white.gamma_multiply(0.5);
    let plain =
        "[[widgets.menu.rules]]\nstates = [\"disabled\"]\nicon.rendering_mode = \"multicolor\"\n";
    for (theme, grey) in [
        (NtTheme::preset(Preset::KdeBreeze), 3),
        (patched_theme(Preset::KdeBreeze, plain), 1),
    ] {
        let r = light(&theme);
        assert_eq!(r.menu.icon(WidgetState::DISABLED).opacity, 0.5);
        let label = |q| native_theme_egui::text_color_of(&r.menu.item_label(q));
        let pressed = WidgetState::HOVER | WidgetState::PRESSED;
        assert_ne!(label(pressed), label(WidgetState::NONE));
        for (enabled, press, want) in [
            (true, false, (1, white)),
            (true, true, (2, white)),
            (false, false, (grey, half)),
        ] {
            let ctx = installed(&theme);
            let add = |ui: &mut egui::Ui| {
                let item = Item::new("Open").icon(image(1)).icon_selected(image(2));
                ui.add(item.icon_disabled(image(3)).enabled(enabled))
            };
            let (_, first) = response(&ctx, at(0.0), add);
            if press {
                let _ = response(&ctx, at_with(0.1, button(first.rect.center(), true)), add);
            }
            let (out, _) = response(&ctx, at(0.2), add);
            let (texture, tint) = picture(&out).ok_or("no picture")?;
            assert_eq!((texture, tint), (egui::TextureId::User(want.0), want.1));
        }
    }

    let theme = NtTheme::preset(Preset::KdeBreeze);
    let opacity = light(&theme).list.item_icon(WidgetState::DISABLED).opacity;
    assert_eq!(opacity, 0.5);
    for (enabled, want) in [(true, white), (false, half)] {
        let ctx = installed(&theme);
        let (out, _) = response(&ctx, at(0.0), |ui| {
            if !enabled {
                ui.disable();
            }
            crate::combo_box::row(ui, false, (image(1), "Apple"))
        });
        let (_, tint) = picture(&out).ok_or("no picture")?;
        assert_eq!(tint, want, "a row, {enabled}");
    }
    Ok(())
}

/// The theme's two paddings are the item's two sides: with 8 and 20 the shortcut ends 20 from
/// the item's right edge, and the text starts 8, the icon's room and the gap from its left, in a
/// menu with an icon, where kde-breeze's `menu.label_inset` does not stand in for the leading
/// padding.
#[test]
fn a_row_with_8_and_20_padding_ends_20_from_the_edge() {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.menu.rules]]\nstates = []\n\
         item.padding = { top = 4.0, right = 20.0, bottom = 4.0, left = 8.0 }\n",
    );
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(300.0);
        let open = ui.add(Item::new("Open").shortcut("Ctrl+O"));
        ui.add(
            Item::new("Save").icon(egui::Image::new(egui::ImageSource::Texture(
                egui::load::SizedTexture::new(egui::TextureId::default(), egui::Vec2::splat(16.0)),
            ))),
        );
        open
    };
    let _ = response(&ctx, at(0.0), add);
    let (out, item) = response(&ctx, at(0.1), add);
    let right = text_right(&out, "Ctrl+O").unwrap();
    let left = text_left(&out, "Open").unwrap();
    let menu = &light(&theme).menu;
    let icon = menu.icon(WidgetState::NONE).size + menu.icon_text_gap;
    assert!(
        (item.rect.right() - right - 20.0).abs() < 0.5,
        "{item:?} {right}"
    );
    assert!(
        (left - item.rect.left() - 8.0 - icon).abs() < 0.5,
        "{item:?} {left}"
    );
}

/// A focused item shows the hover look, never the pressed one: the arrow keys move the focus
/// along a menu.
#[test]
fn arrow_keys_never_show_the_pressed_fill() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| ui.add(Item::new("Open"));
    let _ = response(&ctx, at(0.0), add);
    let _ = response(&ctx, tab(), add);
    let (_, item) = response(&ctx, at(0.2), add);
    assert!(item.has_focus());
    let (out, item) = response(&ctx, at(0.3), add);
    let fill = fill_over(&out, item.rect).map(|s| s.fill);
    assert_eq!(fill, stated_fill(&r.menu.item(WidgetState::HOVER)));
    assert_ne!(
        fill,
        stated_fill(&r.menu.item(WidgetState::HOVER | WidgetState::PRESSED))
    );
}

/// Each kind of item reports its role and its state.
#[test]
fn each_kind_of_item_reports_role_and_state() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let ids = RefCell::new(Vec::new());
    let out = pass(&ctx, at(0.0), |ui| {
        ids.borrow_mut().clear();
        for item in [
            Item::new("Plain"),
            Item::new("Box").checked(true),
            Item::new("Choice").chosen(false),
        ] {
            ids.borrow_mut().push(ui.add(item).id);
        }
    });
    let ids = ids.borrow();
    let [plain, boxed, choice] = ids.as_slice() else {
        panic!("three items")
    };
    use egui::accesskit::{Role as AkRole, Toggled};
    assert_eq!(node(&out, *plain).role(), AkRole::MenuItem);
    assert_eq!(node(&out, *boxed).role(), AkRole::MenuItemCheckBox);
    assert_eq!(node(&out, *boxed).toggled(), Some(Toggled::True));
    assert_eq!(node(&out, *choice).role(), AkRole::MenuItemRadio);
    assert_eq!(node(&out, *choice).toggled(), Some(Toggled::False));
}

/// A hovered checked item's box is `checkbox.indicator(HOVER | CHECKED)`.
#[test]
fn a_hovered_checked_items_box_is_the_hovered_checked_indicator() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(300.0);
        ui.add(Item::new("Wrap").checked(true))
    };
    let (_, first) = response(&ctx, at(0.0), add);
    let _ = response(&ctx, at_with(0.1, moved(first.rect.center())), add);
    let (out, _) = response(&ctx, at(0.2), add);
    let part = r
        .checkbox
        .indicator(WidgetState::HOVER | WidgetState::CHECKED);
    let want_fill = native_theme_egui::fill_of(&part, "checkbox.indicator.fill")
        .unwrap()
        .unwrap();
    let want_line = native_theme_egui::stroke_color_of(&part).unwrap();
    let side = part.min_size[0].unwrap();
    let found = boxes(&out).into_iter().any(|s| {
        s.fill == want_fill && s.stroke.color == want_line && (s.rect.width() - side).abs() < 0.5
    });
    assert!(found, "no box in {want_fill:?} lined {want_line:?}");
}

/// A pass of a menu bar with one title, `"File"`, its menu `content` in the theme's menu style;
/// the title's response.
fn bar(
    ctx: &egui::Context,
    input: egui::RawInput,
    content: &mut dyn FnMut(&mut egui::Ui),
) -> (egui::FullOutput, egui::Response) {
    response(ctx, input, |ui| {
        let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
        egui::MenuBar::new()
            .config(MenuConfig::new().style(style))
            .ui(ui, |ui| BarTitle::new("File").show(ui, |ui| content(ui)).0)
            .inner
    })
}

/// The menu bar of [`bar`] opened by a click on its title, at `clock` on and after; the last
/// pass's output.
pub(super) fn opened(
    ctx: &egui::Context,
    clock: &Cell<f64>,
    content: &mut dyn FnMut(&mut egui::Ui),
) -> (egui::FullOutput, egui::Response) {
    let tick = || {
        clock.set(clock.get() + 0.25);
        clock.get()
    };
    let (_, title) = bar(ctx, at(tick()), content);
    let centre = title.rect.center();
    let _ = bar(ctx, at_with(tick(), button(centre, true)), content);
    let _ = bar(ctx, at_with(tick(), button(centre, false)), content);
    let _ = bar(ctx, at(tick()), content);
    bar(ctx, at(tick()), content)
}

/// A separator takes no width of its own in the menu's sizing pass, as egui's `Separator`: a
/// menu holding one is as wide as its items.
#[test]
fn a_separator_leaves_the_menu_as_wide_as_its_items() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let width = |separated: bool| {
        let ctx = installed(&theme);
        let item = Cell::new(egui::Rect::NOTHING);
        let mut content = |ui: &mut egui::Ui| {
            item.set(ui.add(Item::new("Open")).rect);
            if separated {
                let _ = menu::separator(ui);
            }
        };
        let _ = opened(&ctx, &Cell::new(0.0), &mut content);
        item.get().width()
    };
    let (plain, separated) = (width(false), width(true));
    assert!(plain > 0.0 && plain < 200.0, "the item is {plain} wide");
    assert!(
        (separated - plain).abs() < 0.01,
        "{separated} wide, want {plain}"
    );
}

/// In a disabled bar a title is lettered and filled as `menu_bar.item(DISABLED)` states, the
/// pointer on it or off, and in a disabled menu a separator is `menu.separator(DISABLED)`'s line.
#[test]
fn a_disabled_bar_and_menu_take_the_disabled_parts() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.menu_bar.rules]]\nstates = [\"disabled\"]\nitem.fill = \"#00ffff\"\n\
         item_label.color = \"#0000ff\"\n\
         [[widgets.menu.rules]]\nstates = [\"disabled\"]\nseparator.fill = \"#ff00ff\"\n",
    );
    for enabled in [true, false] {
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let _ = menu::separator(ui);
                BarTitle::new("File").show(ui, |_| ()).0
            })
            .inner
        };
        let (_, title) = response(&ctx, at(0.0), add);
        for input in [at(1.0), at_with(2.0, moved(title.rect.center()))] {
            let _ = response(&ctx, input, add);
            let (out, _) = response(&ctx, at(3.0), add);
            let all = rects(&out);
            let has = |color: egui::Color32| all.iter().any(|s| s.fill == color);
            let text = painted_text(&out, "File")?;
            let color = text.override_text_color.unwrap_or(text.fallback_color);
            let blue = color == egui::Color32::BLUE;
            assert_eq!(blue, !enabled, "enabled {enabled}: the title {color:?}");
            let cyan = has(egui::Color32::from_rgb(0, 255, 255));
            assert_eq!(cyan, !enabled, "enabled {enabled}: the title's fill");
            let magenta = has(egui::Color32::from_rgb(255, 0, 255));
            assert_eq!(magenta, !enabled, "enabled {enabled}: the separator");
        }
    }
    Ok(())
}

/// Probe Q13 (K555 to K557), a bar of File, View with no entries, and Help: a click on
/// View opens nothing and lights it in the open look, which the pointer leaving, a press
/// elsewhere, Escape and a second click leave lit; the pointer on Help then opens Help's menu,
/// and View is out. With File's menu open, the pointer onto View closes File's menu and lights
/// View, which a press elsewhere leaves lit and Escape puts out.
#[test]
fn a_title_with_no_entries_lights_and_holds_the_bar() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let ctx = installed(&theme);
    let shown = RefCell::new(Vec::new());
    let titles = RefCell::new(Vec::new());
    let add = |ui: &mut egui::Ui| {
        shown.borrow_mut().clear();
        let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
        let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
        let inner = bar.ui(ui, |ui| {
            let file = BarTitle::new("File").show(ui, |ui| {
                shown.borrow_mut().push("File");
                ui.add(Item::new("Open"));
            });
            let view = BarTitle::new("View").empty(ui);
            let help = BarTitle::new("Help").show(ui, |ui| {
                shown.borrow_mut().push("Help");
                ui.add(Item::new("About"));
            });
            *titles.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
            view
        });
        ui.add_space(100.0);
        inner.inner
    };
    let clock = Cell::new(0.0);
    let step = |events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let (out, _) = response(&ctx, at_with(clock.get(), events), add);
        out
    };
    let escape = || {
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    let [file, view, help] =
        <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
    let body = egui::pos2(view.center().x, view.bottom() + 60.0);
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
    // a click on View, then the pointer away, a press elsewhere, Escape, a second click
    for events in click(view.center()) {
        let _ = step(events);
    }
    let out = step(moved(body));
    assert!(lit(&out), "lit after the click, the pointer away");
    assert!(shown.borrow().is_empty(), "nothing opens");
    for events in [click(body), [escape(), moved(body)], click(view.center())] {
        for events in events {
            let _ = step(events);
        }
        let out = step(moved(body));
        assert!(lit(&out), "still lit");
        assert!(shown.borrow().is_empty(), "nothing opens");
    }
    // the pointer onto Help opens its menu, and View is out
    let _ = step(moved(help.center()));
    let out = step(Vec::new());
    assert_eq!(*shown.borrow(), ["Help"], "Help's menu opens");
    assert!(!lit(&out), "View out");
    let _ = step(escape());
    let _ = step(moved(body));
    let out = step(Vec::new());
    assert!(
        shown.borrow().is_empty() && !lit(&out),
        "Escape closed Help's menu"
    );
    // File's menu open, the pointer onto View
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    assert_eq!(*shown.borrow(), ["File"], "File's menu opens");
    let _ = step(moved(view.center()));
    let _ = step(Vec::new());
    let out = step(Vec::new());
    assert!(shown.borrow().is_empty(), "File's menu closed");
    assert!(lit(&out), "View lit");
    for events in click(body) {
        let _ = step(events);
    }
    let out = step(Vec::new());
    assert!(lit(&out), "a press elsewhere leaves it lit");
    let _ = step(escape());
    let out = step(Vec::new());
    assert!(!lit(&out), "Escape puts it out");
    Ok(())
}

/// Probe Q15 (K570 to K572), the bar of [`a_title_with_no_entries_lights_and_holds_the_bar`]:
/// View lit by a click or by the pointer come from File's menu stays lit with the pointer on
/// the bar's empty part; a left press there puts it out, a right press does not. Help's menu,
/// opened by the pointer crossing Help from lit View, stays open on the empty part, where a right
/// press leaves it open (egui closes it) and a left press closes it.
#[test]
fn a_press_on_the_bars_empty_part() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let press = |at: egui::Pos2, button: egui::PointerButton| {
        [true, false].map(|pressed| {
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]
        })
    };
    let click = |at: egui::Pos2| press(at, egui::PointerButton::Primary);
    for from_file in [false, true] {
        for button in [egui::PointerButton::Primary, egui::PointerButton::Secondary] {
            let what = format!("from File {from_file}, {button:?}");
            let ctx = installed(&theme);
            let shown = RefCell::new(Vec::new());
            let titles = RefCell::new(Vec::new());
            let add = |ui: &mut egui::Ui| {
                shown.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                let inner = bar.ui(ui, |ui| {
                    let file = BarTitle::new("File").show(ui, |ui| {
                        shown.borrow_mut().push("File");
                        ui.add(Item::new("Open"));
                    });
                    let view = BarTitle::new("View").empty(ui);
                    let help = BarTitle::new("Help").show(ui, |ui| {
                        shown.borrow_mut().push("Help");
                        ui.add(Item::new("About"));
                    });
                    *titles.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
                    view
                });
                ui.add_space(100.0);
                inner.inner
            };
            let clock = Cell::new(0.0);
            let step = |events: Vec<egui::Event>| {
                clock.set(clock.get() + 0.25);
                let (out, _) = response(&ctx, at_with(clock.get(), events), add);
                out
            };
            let _ = step(Vec::new());
            let _ = step(Vec::new());
            let [file, view, help] =
                <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
            let empty = egui::pos2(help.right() + 150.0, view.center().y);
            let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
            if from_file {
                for events in click(file.center()) {
                    let _ = step(events);
                }
                let _ = step(Vec::new());
                let _ = step(moved(view.center()));
                let _ = step(Vec::new());
            } else {
                for events in click(view.center()) {
                    let _ = step(events);
                }
            }
            let _ = step(moved(empty));
            let out = step(Vec::new());
            assert!(
                lit(&out) && shown.borrow().is_empty(),
                "{what}: lit on the empty part"
            );
            for events in press(empty, button) {
                let _ = step(events);
            }
            let out = step(Vec::new());
            let left = button == egui::PointerButton::Primary;
            assert_eq!(lit(&out), !left, "{what}: lit after the press");
            assert!(shown.borrow().is_empty(), "{what}: nothing opens");
        }
        // the pointer across Help to the empty part
        let ctx = installed(&theme);
        let shown = RefCell::new(Vec::new());
        let titles = RefCell::new(Vec::new());
        let add = |ui: &mut egui::Ui| {
            shown.borrow_mut().clear();
            let style =
                native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
            let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
            bar.ui(ui, |ui| {
                let file = BarTitle::new("File").show(ui, |ui| {
                    shown.borrow_mut().push("File");
                    ui.add(Item::new("Open"));
                });
                let view = BarTitle::new("View").empty(ui);
                let help = BarTitle::new("Help").show(ui, |ui| {
                    shown.borrow_mut().push("Help");
                    ui.add(Item::new("About"));
                });
                *titles.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
            });
            ui.add_space(100.0);
        };
        let clock = Cell::new(0.0);
        let step = |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            pass(&ctx, at_with(clock.get(), events), add)
        };
        let _ = step(Vec::new());
        let _ = step(Vec::new());
        let [file, view, help] =
            <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
        let empty = egui::pos2(help.right() + 150.0, view.center().y);
        if from_file {
            for events in click(file.center()) {
                let _ = step(events);
            }
            let _ = step(Vec::new());
        }
        for events in click(view.center()).into_iter().filter(|_| !from_file) {
            let _ = step(events);
        }
        let _ = step(moved(view.center()));
        let _ = step(moved(help.center()));
        let _ = step(Vec::new());
        assert_eq!(*shown.borrow(), ["Help"], "{from_file}: Help's menu opens");
        let _ = step(moved(empty));
        let _ = step(Vec::new());
        assert_eq!(
            *shown.borrow(),
            ["Help"],
            "{from_file}: open on the empty part"
        );
        for events in press(empty, egui::PointerButton::Secondary) {
            let _ = step(events);
        }
        let _ = step(Vec::new());
        assert_eq!(*shown.borrow(), ["Help"], "{from_file}: a right press");
        for events in click(empty) {
            let _ = step(events);
        }
        let _ = step(Vec::new());
        assert!(
            shown.borrow().is_empty(),
            "{from_file}: a left press closes it"
        );
    }
    Ok(())
}

/// Probe Q14 (K567, K568), the bar of [`a_title_with_no_entries_lights_and_holds_the_bar`]:
/// View lit by a click takes no key, Left, Right, Up, Down, Enter, Space and Escape leaving it
/// lit with nothing open; lit by the pointer come onto it from File's menu, or back from Help's,
/// a press on it too, Left opens File's menu and Right Help's, and Up, Down, Enter and Space do
/// nothing.
#[test]
fn a_title_with_no_entries_takes_the_keys_only_from_an_open_menu() -> TestResult {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, Space};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    // a fresh window: a pass of its bar, the menus shown in the last pass, the titles' places
    let window = || {
        use std::rc::Rc;
        let ctx = installed(&theme);
        let shown = Rc::new(RefCell::new(Vec::new()));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let clock = Rc::new(Cell::new(0.0));
        let (s, t) = (Rc::clone(&shown), Rc::clone(&titles));
        let step = move |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            let add = |ui: &mut egui::Ui| {
                s.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                bar.ui(ui, |ui| {
                    let file = BarTitle::new("File").show(ui, |ui| {
                        s.borrow_mut().push("File");
                        ui.add(Item::new("Open"));
                    });
                    let view = BarTitle::new("View").empty(ui);
                    let help = BarTitle::new("Help").show(ui, |ui| {
                        s.borrow_mut().push("Help");
                        ui.add(Item::new("About"));
                    });
                    *t.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
                });
                ui.add_space(100.0);
            };
            pass(&ctx, at_with(clock.get(), events), add)
        };
        (step, shown, titles)
    };
    let (step, _, titles) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    let [file, view, help] =
        <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
    let body = egui::pos2(view.center().x, view.bottom() + 60.0);
    let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
    // lit by a click: no key reaches it
    for pressed in [
        ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Enter, Space, Escape,
    ] {
        let (step, shown, _) = window();
        let _ = step(Vec::new());
        for events in click(view.center()) {
            let _ = step(events);
        }
        let _ = step(moved(body));
        let _ = step(key(pressed));
        let out = step(Vec::new());
        assert!(lit(&out), "clicked, {pressed:?}: still lit");
        assert!(
            shown.borrow().is_empty(),
            "clicked, {pressed:?}: nothing opens"
        );
    }
    // lit from File's menu, from Help's, and pressed after either
    for (from, press) in [(file, false), (help, false), (file, true), (help, true)] {
        for (pressed, want) in [
            (ArrowLeft, Some("File")),
            (ArrowRight, Some("Help")),
            (ArrowUp, None),
            (ArrowDown, None),
            (Enter, None),
            (Space, None),
        ] {
            let what = format!("from {:?}, pressed {press}, {pressed:?}", from.center());
            let (step, shown, _) = window();
            let _ = step(Vec::new());
            for events in click(from.center()) {
                let _ = step(events);
            }
            let _ = step(Vec::new());
            let _ = step(moved(view.center()));
            let _ = step(Vec::new());
            if press {
                for events in click(view.center()) {
                    let _ = step(events);
                }
            }
            let out = step(Vec::new());
            assert!(lit(&out) && shown.borrow().is_empty(), "{what}: View lit");
            let _ = step(key(pressed));
            let out = step(Vec::new());
            let menus: Vec<&str> = shown.borrow().clone();
            assert_eq!(menus, want.into_iter().collect::<Vec<_>>(), "{what}");
            assert_eq!(lit(&out), want.is_none(), "{what}: View lit");
        }
    }
    Ok(())
}

/// Probes Q18 and QW (K631, K633 to K635), a bar of File, Edit, View (no entries) and Help over a
/// window with the focus on no widget: after Escape from Edit's menu, which Right reached from
/// File's click-opened menu, the bar holds the focus: a further Escape stops at it (QW), Right
/// opens nothing (K634), and View lit by a click takes the keys, Right opening Help's menu
/// (K635). After Escape from File's click-opened menu with no key between, it does not (K633): a
/// further Escape goes on to the window, and View lit by a click takes no key (K631).
#[test]
fn after_escape_from_a_menu_a_key_reached_the_bar_holds_the_focus() -> TestResult {
    use egui::Key::{ArrowRight, Escape};
    use std::rc::Rc;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    // a fresh window: a pass of its bar, the menus shown in the last pass, the titles' places,
    // and whether an Escape of the pass reached what the window lays after the bar
    let window = || {
        let ctx = installed(&theme);
        let shown = Rc::new(RefCell::new(Vec::new()));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let escape = Rc::new(Cell::new(false));
        let clock = Rc::new(Cell::new(0.0));
        let (s, t, e) = (Rc::clone(&shown), Rc::clone(&titles), Rc::clone(&escape));
        let step = move |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            let add = |ui: &mut egui::Ui| {
                s.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                bar.ui(ui, |ui| {
                    let file = BarTitle::new("File").show(ui, |ui| {
                        s.borrow_mut().push("File");
                        ui.add(Item::new("Open"));
                    });
                    let edit = BarTitle::new("Edit").show(ui, |ui| {
                        s.borrow_mut().push("Edit");
                        ui.add(Item::new("Undo"));
                    });
                    let view = BarTitle::new("View").empty(ui);
                    let help = BarTitle::new("Help").show(ui, |ui| {
                        s.borrow_mut().push("Help");
                        ui.add(Item::new("About"));
                    });
                    *t.borrow_mut() = vec![file.0.rect, edit.0.rect, view.rect, help.0.rect];
                });
                e.set(ui.input(|i| i.key_pressed(egui::Key::Escape)));
                ui.add_space(100.0);
            };
            pass(&ctx, at_with(clock.get(), events), add)
        };
        (step, shown, titles, escape)
    };
    let (step, shown, titles, escape) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    let [file, _, view, _] =
        <[egui::Rect; 4]>::try_from(titles.borrow().clone()).map_err(|_| "four titles")?;
    let body = egui::pos2(view.center().x, view.bottom() + 60.0);
    let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
    let menus = |shown: &RefCell<Vec<&'static str>>| shown.borrow().clone();
    // K634: Right from File's menu to Edit's, Escape
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(moved(body));
    let _ = step(Vec::new());
    assert_eq!(menus(&shown), vec!["File"], "File's menu open");
    let _ = step(key(ArrowRight));
    let _ = step(Vec::new());
    assert_eq!(menus(&shown), vec!["Edit"], "Right: Edit's menu");
    let _ = step(key(Escape));
    let out = step(Vec::new());
    assert!(
        menus(&shown).is_empty() && !lit(&out),
        "Escape: nothing open or lit"
    );
    let _ = step(key(Escape));
    assert!(!escape.get(), "a further Escape stops at the bar (QW)");
    let _ = step(key(ArrowRight));
    let out = step(Vec::new());
    assert!(
        menus(&shown).is_empty() && !lit(&out),
        "Right opens nothing (K634)"
    );
    // K635: View lit by a click takes the keys
    for events in click(view.center()) {
        let _ = step(events);
    }
    let _ = step(moved(body));
    let out = step(Vec::new());
    assert!(lit(&out), "View lit by the click");
    let _ = step(key(ArrowRight));
    let out = step(Vec::new());
    assert_eq!(
        menus(&shown),
        vec!["Help"],
        "Right from View: Help's menu (K635)"
    );
    assert!(!lit(&out), "View put out");
    // K633: Escape from File's click-opened menu, no key between
    let (step, shown, _, escape) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(moved(body));
    let _ = step(key(Escape));
    let _ = step(Vec::new());
    assert!(menus(&shown).is_empty(), "K633: Escape closes File's menu");
    let _ = step(key(Escape));
    assert!(escape.get(), "K633: a further Escape goes on to the window");
    for events in click(view.center()) {
        let _ = step(events);
    }
    let _ = step(moved(body));
    let _ = step(Vec::new());
    let _ = step(key(ArrowRight));
    let out = step(Vec::new());
    assert!(
        menus(&shown).is_empty() && lit(&out),
        "K633, K631: View lit by a click takes no key"
    );
    Ok(())
}

/// Review Z, S3 and minor 4, the bar of [`a_title_with_no_entries_lights_and_holds_the_bar`]
/// over a text field (K568): (b) with File's first row focused by Down, the pointer onto View
/// lights it and the bar takes the keys, Left opening File's menu; Left and Right open the next
/// menu with its first row focused; (a) with the text field focused before File's click, the
/// pointer onto View lights it and no key reaches the bar: Left opens nothing and two Escapes
/// leave View lit.
#[test]
fn the_bar_takes_the_keys_by_the_focus_before_its_menu_opened() -> TestResult {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, Escape};
    use std::rc::Rc;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    // a fresh window: a pass of its bar over a text field; the menus shown in the last pass with
    // their first rows, the titles' places, the field's place
    let window = || {
        let ctx = installed(&theme);
        let shown = Rc::new(RefCell::new(Vec::new()));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let field = Rc::new(Cell::new(egui::Rect::NOTHING));
        let text = Rc::new(RefCell::new(String::from("text")));
        let clock = Rc::new(Cell::new(0.0));
        let (s, t, f, c) = (
            Rc::clone(&shown),
            Rc::clone(&titles),
            Rc::clone(&field),
            ctx.clone(),
        );
        let step = move |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            let add = |ui: &mut egui::Ui| {
                s.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                bar.ui(ui, |ui| {
                    let file = BarTitle::new("File").show(ui, |ui| {
                        let row = ui.add(Item::new("Open"));
                        s.borrow_mut().push(("File", row.id));
                    });
                    let view = BarTitle::new("View").empty(ui);
                    let help = BarTitle::new("Help").show(ui, |ui| {
                        let row = ui.add(Item::new("About"));
                        s.borrow_mut().push(("Help", row.id));
                    });
                    *t.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
                });
                ui.add_space(100.0);
                let edit = ui.text_edit_singleline(&mut *text.borrow_mut());
                f.set(edit.rect);
            };
            pass(&c, at_with(clock.get(), events), add)
        };
        (step, shown, titles, field, ctx)
    };
    let (step, _, titles, _, _) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    let [file, view, _] =
        <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
    let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
    let names = |shown: &RefCell<Vec<(&'static str, egui::Id)>>| {
        shown
            .borrow()
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
    };
    // (b) and minor 4
    for (down, pressed, want) in [
        (true, ArrowLeft, "File"),
        (false, ArrowLeft, "File"),
        (false, ArrowRight, "Help"),
    ] {
        let what = format!("Down {down}, {pressed:?}");
        let (step, shown, _, _, ctx) = window();
        let _ = step(Vec::new());
        for events in click(file.center()) {
            let _ = step(events);
        }
        let _ = step(Vec::new());
        if down {
            let _ = step(key(ArrowDown));
            let _ = step(Vec::new());
            let first = shown.borrow().first().map(|(_, id)| *id);
            assert_eq!(ctx.memory(|m| m.focused()), first, "{what}: File's row");
        }
        let _ = step(moved(view.center()));
        let _ = step(Vec::new());
        let out = step(Vec::new());
        assert!(lit(&out) && shown.borrow().is_empty(), "{what}: View lit");
        let _ = step(key(pressed));
        let _ = step(Vec::new());
        let _ = step(Vec::new());
        assert_eq!(names(&shown), [want], "{what}");
        let first = shown.borrow().first().map(|(_, id)| *id);
        assert_eq!(ctx.memory(|m| m.focused()), first, "{what}: the first row");
    }
    // (a)
    let (step, shown, _, field, ctx) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    for events in click(field.get().center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    assert!(ctx.memory(|m| m.focused()).is_some(), "the field focused");
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    assert_eq!(names(&shown), ["File"], "File's menu");
    let _ = step(moved(view.center()));
    let _ = step(Vec::new());
    let out = step(Vec::new());
    assert!(lit(&out) && shown.borrow().is_empty(), "View lit");
    for pressed in [ArrowLeft, Escape, Escape] {
        let _ = step(key(pressed));
        let out = step(Vec::new());
        assert!(names(&shown).is_empty(), "{pressed:?}: nothing opens");
        assert!(lit(&out), "{pressed:?}: View lit");
    }
    Ok(())
}

/// Review AA, M1 (K575), the bar of [`a_title_with_no_entries_lights_and_holds_the_bar`] over a
/// text field: Right from File's open menu closes it and lights View, opening nothing; the
/// next Right opens Help's menu with its first row focused, Left from there lights View again
/// and the next Left opens File's. With the text field focused before File's click the round
/// stops on View: Right opens nothing more, and two Escapes leave it lit, the field focused;
/// the field has the focus again after File's menu closes at Escape or at a click on its row
/// (review AA, minor 5: K568, K571, K572).
#[test]
fn right_and_left_from_an_open_menu_stop_on_a_title_with_no_entries() -> TestResult {
    use egui::Key::{ArrowLeft, ArrowRight, Escape};
    use std::rc::Rc;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    // a fresh window: a pass of its bar over a text field; the menus shown in the last pass with
    // their first rows, the titles' places, the field's place
    let window = || {
        let ctx = installed(&theme);
        let shown = Rc::new(RefCell::new(Vec::new()));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let field = Rc::new(Cell::new(egui::Rect::NOTHING));
        let text = Rc::new(RefCell::new(String::from("text")));
        let clock = Rc::new(Cell::new(0.0));
        let (s, t, f, c) = (
            Rc::clone(&shown),
            Rc::clone(&titles),
            Rc::clone(&field),
            ctx.clone(),
        );
        let step = move |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            let add = |ui: &mut egui::Ui| {
                s.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                bar.ui(ui, |ui| {
                    let file = BarTitle::new("File").show(ui, |ui| {
                        let row = ui.add(Item::new("Open"));
                        s.borrow_mut().push(("File", row.id));
                    });
                    let view = BarTitle::new("View").empty(ui);
                    let help = BarTitle::new("Help").show(ui, |ui| {
                        let row = ui.add(Item::new("About"));
                        s.borrow_mut().push(("Help", row.id));
                    });
                    *t.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
                });
                ui.add_space(100.0);
                let edit = ui.text_edit_singleline(&mut *text.borrow_mut());
                f.set(edit.rect);
            };
            pass(&c, at_with(clock.get(), events), add)
        };
        (step, shown, titles, field, ctx)
    };
    let (step, _, titles, _, _) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    let [file, view, _] =
        <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
    let lit = |out: &egui::FullOutput| fill_over(out, view).is_some_and(|s| s.fill == open);
    let names = |shown: &RefCell<Vec<(&'static str, egui::Id)>>| {
        shown
            .borrow()
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
    };
    // the bar holds the keys
    let (step, shown, _, _, ctx) = window();
    let _ = step(Vec::new());
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    assert_eq!(names(&shown), ["File"], "File's menu");
    for (pressed, want) in [
        (ArrowRight, None),
        (ArrowRight, Some("Help")),
        (ArrowLeft, None),
        (ArrowLeft, Some("File")),
    ] {
        let what = format!("{pressed:?} to {want:?}");
        let _ = step(key(pressed));
        let _ = step(Vec::new());
        let out = step(Vec::new());
        assert_eq!(names(&shown), Vec::from_iter(want), "{what}");
        assert_eq!(lit(&out), want.is_none(), "{what}: View lit");
        if want.is_some() {
            let first = shown.borrow().first().map(|(_, id)| *id);
            assert_eq!(ctx.memory(|m| m.focused()), first, "{what}: the first row");
        }
    }
    // the text field focused before File's click
    let (step, shown, _, field, ctx) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    for events in click(field.get().center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    let edit = ctx.memory(|m| m.focused());
    assert!(edit.is_some(), "the field focused");
    for events in click(file.center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    assert_eq!(names(&shown), ["File"], "File's menu");
    for pressed in [ArrowRight, ArrowRight, Escape, Escape] {
        let _ = step(key(pressed));
        let _ = step(Vec::new());
        let out = step(Vec::new());
        assert!(names(&shown).is_empty(), "{pressed:?}: nothing opens");
        assert!(lit(&out), "{pressed:?}: View lit");
        assert_eq!(
            ctx.memory(|m| m.focused()),
            edit,
            "{pressed:?}: the field's focus"
        );
    }
    // review AA, minor 5 (K568, K571, K572): the field keeps the focus through a menu of the bar
    // that closes at Escape or at a click on its row
    let (step, shown, _, field, ctx) = window();
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    for events in click(field.get().center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    let edit = ctx.memory(|m| m.focused());
    for close in ["Escape", "a row"] {
        for events in click(file.center()) {
            let _ = step(events);
        }
        let _ = step(Vec::new());
        assert_eq!(names(&shown), ["File"], "{close}: File's menu");
        let row = shown
            .borrow()
            .first()
            .map(|(_, id)| *id)
            .ok_or("File's row")?;
        let at = ctx.read_response(row).ok_or("the row laid")?.rect.center();
        if close == "a row" {
            for events in click(at) {
                let _ = step(events);
            }
        } else {
            let _ = step(key(Escape));
        }
        for _ in 0..3 {
            let _ = step(Vec::new());
        }
        assert!(names(&shown).is_empty(), "{close}: the menu closed");
        assert_eq!(
            ctx.memory(|m| m.focused()),
            edit,
            "{close}: the field's focus"
        );
    }
    Ok(())
}

/// Review AH, M2: under ios-13, which states no `menu.interaction`, the bar is egui's own in
/// its focus: a text field focused, a click on File and one on its row leave no widget focused,
/// where QMenuBar's rule (K568) gives the field its focus back.
#[test]
fn without_an_interaction_a_chosen_row_gives_the_field_no_focus_back() -> TestResult {
    use std::rc::Rc;
    let theme = NtTheme::preset(Preset::Ios13);
    let ctx = installed(&theme);
    let click = |at: egui::Pos2| [button(at, true), button(at, false)];
    let row = Rc::new(Cell::new(None));
    let title = Rc::new(Cell::new(egui::Rect::NOTHING));
    let field = Rc::new(Cell::new(egui::Rect::NOTHING));
    let text = Rc::new(RefCell::new(String::from("text")));
    let clock = Rc::new(Cell::new(0.0));
    let step = |events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.25);
        let add = |ui: &mut egui::Ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let file = BarTitle::new("File").show(ui, |ui| {
                    row.set(Some(ui.add(Item::new("Open")).id));
                });
                title.set(file.0.rect);
            });
            ui.add_space(100.0);
            field.set(ui.text_edit_singleline(&mut *text.borrow_mut()).rect);
        };
        pass(&ctx, at_with(clock.get(), events), add)
    };
    let _ = step(Vec::new());
    let _ = step(Vec::new());
    for events in click(field.get().center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    let edit = ctx.memory(|m| m.focused());
    assert!(edit.is_some(), "the field focused");
    row.set(None);
    for events in click(title.get().center()) {
        let _ = step(events);
    }
    let _ = step(Vec::new());
    let open = row.get().ok_or("File's menu open")?;
    let at = ctx.read_response(open).ok_or("the row laid")?.rect.center();
    for events in click(at) {
        let _ = step(events);
    }
    for _ in 0..3 {
        let _ = step(Vec::new());
    }
    assert_ne!(ctx.memory(|m| m.focused()), edit, "the field's focus");
    Ok(())
}

/// Review AB, minor 3 (K575, K630): the bar of
/// [`right_and_left_from_an_open_menu_stop_on_a_title_with_no_entries`] holding the keys, Left
/// from File's open menu goes round the bar's end to Help's menu, then lights View, then opens
/// File's; laid from the right (File at the right, Help at the left), the arrows follow the
/// screen: Right from File wraps to Help, then lights View, then opens File's, and Left lights
/// View, then opens Help's. Each menu a key opens has its first row focused.
#[test]
fn left_from_file_and_a_bar_laid_from_the_right_go_round_its_titles() -> TestResult {
    use egui::Key::{ArrowLeft, ArrowRight};
    use std::rc::Rc;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let open = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")?
        .ok_or("no open fill")?;
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    for rtl in [false, true] {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let shown = Rc::new(RefCell::new(Vec::<(&str, egui::Id)>::new()));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let clock = Cell::new(0.0);
        let step = |events: Vec<egui::Event>| {
            clock.set(clock.get() + 0.25);
            let add = |ui: &mut egui::Ui| {
                shown.borrow_mut().clear();
                let style =
                    native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
                let bar = egui::MenuBar::new().config(MenuConfig::new().style(style));
                bar.ui(ui, |ui| {
                    let add_titles = |ui: &mut egui::Ui| {
                        let file = BarTitle::new("File").show(ui, |ui| {
                            let row = ui.add(Item::new("Open"));
                            shown.borrow_mut().push(("File", row.id));
                        });
                        let view = BarTitle::new("View").empty(ui);
                        let help = BarTitle::new("Help").show(ui, |ui| {
                            let row = ui.add(Item::new("About"));
                            shown.borrow_mut().push(("Help", row.id));
                        });
                        *titles.borrow_mut() = vec![file.0.rect, view.rect, help.0.rect];
                    };
                    if rtl {
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            add_titles,
                        );
                    } else {
                        add_titles(ui);
                    }
                });
                ui.add_space(100.0);
            };
            pass(&ctx, at_with(clock.get(), events), add)
        };
        let _ = step(Vec::new());
        let _ = step(Vec::new());
        let [file, view, help] =
            <[egui::Rect; 3]>::try_from(titles.borrow().clone()).map_err(|_| "three titles")?;
        assert_eq!(
            file.center().x > help.center().x,
            rtl,
            "rtl {rtl}: the titles' order"
        );
        for events in [button(file.center(), true), button(file.center(), false)] {
            let _ = step(events);
        }
        let _ = step(Vec::new());
        let names = || shown.borrow().iter().map(|(n, _)| *n).collect::<Vec<_>>();
        assert_eq!(names(), ["File"], "rtl {rtl}: File's menu");
        let walk: &[(egui::Key, Option<&str>)] = if rtl {
            &[
                (ArrowRight, Some("Help")),
                (ArrowRight, None),
                (ArrowRight, Some("File")),
                (ArrowLeft, None),
                (ArrowLeft, Some("Help")),
            ]
        } else {
            &[
                (ArrowLeft, Some("Help")),
                (ArrowLeft, None),
                (ArrowLeft, Some("File")),
            ]
        };
        for (pressed, want) in walk {
            let what = format!("rtl {rtl}: {pressed:?} to {want:?}");
            let _ = step(key(*pressed));
            let _ = step(Vec::new());
            let out = step(Vec::new());
            assert_eq!(names(), Vec::from_iter(*want), "{what}");
            let lit = fill_over(&out, view).is_some_and(|s| s.fill == open);
            assert_eq!(lit, want.is_none(), "{what}: View lit");
            if want.is_some() {
                let first = shown.borrow().first().map(|(_, id)| *id);
                assert_eq!(ctx.memory(|m| m.focused()), first, "{what}: the first row");
            }
        }
    }
    Ok(())
}

/// A title is drawn open (`menu_bar.item(OPEN)`) in the pass its menu shows.
#[test]
fn a_title_is_open_in_the_pass_its_menu_shows() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ctx = installed(&theme);
    let shown = Cell::new(false);
    let mut content = |ui: &mut egui::Ui| {
        shown.set(true);
        ui.add(Item::new("Open"));
    };
    let clock = Cell::new(0.0);
    let (_, title) = opened(&ctx, &clock, &mut content);
    shown.set(false);
    let (out, _) = bar(&ctx, at(clock.get() + 0.25), &mut content);
    assert!(shown.get(), "the menu shows");
    let want = native_theme_egui::fill_of(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item")
        .unwrap()
        .unwrap();
    assert_eq!(fill_over(&out, title.rect).map(|s| s.fill), Some(want));
}

/// The menu's frame is `menu.panel`'s fill; a submenu stands `submenu_offset` from it: its
/// rectangle 4 px inside its menu, its top edge level with the item that opened it and its
/// first row 4 px lower (KWin Wayland's place).
#[test]
fn the_submenu_lies_4_inside_its_menu_level_with_its_item() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let [gap, down] = r.menu.submenu_offset.unwrap();
    assert_eq!(
        [gap, down],
        [-4.0, 0.0],
        "kde-breeze's with no session read"
    );
    let (out, menu_rect, sub_rect, row, first) = submenu_shown(&theme);
    assert!(
        (sub_rect.left() - (menu_rect.right() + gap)).abs() < 0.5,
        "{menu_rect:?} {sub_rect:?}"
    );
    assert!(
        (sub_rect.top() - (row.top() + down)).abs() < 0.5,
        "{sub_rect:?} {row:?}"
    );
    assert!(
        (first.top() - (row.top() + 4.0)).abs() < 0.5,
        "{first:?} {row:?}"
    );
    let panel = native_theme_egui::fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel")
        .unwrap()
        .unwrap();
    assert!(
        rects(&out)
            .iter()
            .any(|s| s.rect == menu_rect && s.fill == panel)
    );
}

/// A submenu at the places probe Q3 measured for a `QMenu` under Breeze at scale 1 (K481 to
/// K483; kde-more.md K84, K85), each session's as a theme states it in `submenu_offset`:
/// under KWin Wayland it overlaps its menu by 4 px, its top edge level with the item that
/// opened it and its first item 4 px lower (the menu's outline on columns 640 and 710, the
/// submenu's left one on 707, its top row the item's 470); on X11 it overlaps by 5 px, its
/// first item level with the item (the menu's outline on column 110, the submenu's on 106).
#[test]
fn a_submenu_lies_where_each_session_places_kdes() {
    for (session, offset, overlap, lower) in [
        ("Wayland", "[-4.0, 0.0]", 4.0, 4.0),
        ("X11", "[-5.0, -4.0]", 5.0, 0.0),
    ] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!("[widgets.menu]\nsubmenu_offset = {offset}"),
        );
        let (_, menu_rect, sub_rect, row, first) = submenu_shown(&theme);
        assert!(
            (menu_rect.right() - sub_rect.left() - overlap).abs() < 0.5,
            "{session}: {menu_rect:?} {sub_rect:?}"
        );
        assert!(
            (first.top() - row.top() - lower).abs() < 0.5,
            "{session}: {first:?} {row:?}"
        );
        if session == "Wayland" {
            assert!(
                (sub_rect.top() - row.top()).abs() < 0.5,
                "{session}: {sub_rect:?} {row:?}"
            );
        }
    }
}

/// Where the theme states no `menu.submenu_offset` (ios-13), the submenu stands where egui lays
/// its own: its frame 2 points right of its menu's (`MenuConfig::submenu_gap`'s default,
/// egui-0.38.0 `src/containers/menu.rs`), K775's overlap not borrowed.
#[test]
fn an_unstated_submenu_offset_is_eguis_gap() {
    let theme = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&theme).menu.submenu_offset, None, "the premise");
    let (_, menu_rect, sub_rect, _, _) = submenu_shown(&theme);
    let gap = egui::containers::menu::MenuConfig::default().submenu_gap;
    assert!(
        (sub_rect.left() - menu_rect.right() - gap).abs() < 0.5,
        "{menu_rect:?} {sub_rect:?}"
    );
}

/// From right to left a submenu opens on its menu's left, its right edge over the menu's left
/// edge by `submenu_offset`'s first number, as a `QMenu`'s: 4 px under KWin Wayland (kde-more.md
/// K913, kde-breeze with no session read, `[-4, 0]`, its top level with the item) and on X11
/// (K775, `[-4, -4]`, its first item level with the item). Where the theme states no offset
/// (ios-13) it stays where egui lays it, on the right, 2 points from its menu.
#[test]
fn from_right_to_left_a_submenu_opens_on_its_menus_left() {
    let rtl = ThemeContext::light().with_direction(Direction::Rtl);
    let wayland = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        wayland.resolve(&rtl).menu.submenu_offset,
        Some([-4.0, 0.0]),
        "the premise"
    );
    let x11 = patched_theme(
        Preset::KdeBreeze,
        "[widgets.menu]\nsubmenu_offset = [-4.0, -4.0]",
    );
    for (session, theme, over, lower) in [("Wayland", &wayland, 4.0, 4.0), ("X11", &x11, 4.0, 0.0)]
    {
        let (menu_rect, sub_rect, row, first) = submenu_shown_from_right(theme);
        assert!(
            sub_rect.left() < menu_rect.left(),
            "{session}: {menu_rect:?} {sub_rect:?}"
        );
        assert!(
            (sub_rect.right() - menu_rect.left() - over).abs() < 0.5,
            "{session}: {menu_rect:?} {sub_rect:?}"
        );
        assert!(
            (first.top() - row.top() - lower).abs() < 0.5,
            "{session}: {first:?} {row:?}"
        );
    }
    let silent = NtTheme::preset(Preset::Ios13);
    assert_eq!(
        silent.resolve(&rtl).menu.submenu_offset,
        None,
        "the premise"
    );
    let (menu_rect, sub_rect, _, _) = submenu_shown_from_right(&silent);
    // egui's own place, its gap from the menu: on the right, or where the screen's edge leaves
    // no room there (the bar's title stands at the right edge here) on the left, as egui flips it
    let gap = egui::containers::menu::MenuConfig::default().submenu_gap;
    assert!(
        (sub_rect.left() - menu_rect.right() - gap).abs() < 0.5
            || (menu_rect.left() - sub_rect.right() - gap).abs() < 0.5,
        "{menu_rect:?} {sub_rect:?}"
    );
}

/// [`from_right_to_left_a_submenu_opens_on_its_menus_left`] with the submenu opened by keys, as
/// K775 and K913 read its place by key and by pointer: Down, Down and Left from the menu the
/// title's click opened, the submenu's right edge 4 over its menu's left edge and its first row
/// 0 (X11) or 4 (Wayland) lower than its row; at its first opening, where egui has no width of
/// it from a pass before, and at a second one after Right closed it.
#[test]
fn from_right_to_left_a_submenu_a_key_opens_lands_on_its_menus_left() {
    let wayland = NtTheme::preset(Preset::KdeBreeze);
    let x11 = patched_theme(
        Preset::KdeBreeze,
        "[widgets.menu]\nsubmenu_offset = [-4.0, -4.0]",
    );
    for (session, theme, over, lower) in [("Wayland", &wayland, 4.0, 4.0), ("X11", &x11, 4.0, 0.0)]
    {
        let openings = submenu_by_keys_from_right(theme);
        assert_eq!(openings.len(), 2, "{session}: two openings");
        for (n, (menu_rect, sub_rect, row, first)) in openings.into_iter().enumerate() {
            let case = format!("{session}, opening {n}: {menu_rect:?} {sub_rect:?}");
            assert!(
                (sub_rect.right() - menu_rect.left() - over).abs() < 0.5,
                "{case}"
            );
            assert!(
                (first.top() - row.top() - lower).abs() < 0.5,
                "{case}: {first:?} {row:?}"
            );
        }
    }
}

/// [`submenu_shown_from_right`] with the submenu opened by Down, Down and Left, twice, Right
/// closing it between: the menu's, the submenu's, the submenu row's and its first row's
/// rectangles at each opening.
fn submenu_by_keys_from_right(
    theme: &NtTheme,
) -> Vec<(egui::Rect, egui::Rect, egui::Rect, egui::Rect)> {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(Direction::Rtl)));
    let title = RefCell::new(None);
    let sub = RefCell::new(None);
    let first = RefCell::new(None);
    let step = |input: egui::RawInput| {
        *first.borrow_mut() = None;
        let _ = pass(&ctx, input, |ui| {
            let style =
                native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (shown, _) = BarTitle::new("File").show(ui, |ui| {
                            ui.add(Item::new("Open"));
                            let (row, _) = SubMenu::new("Recent").show(ui, |ui| {
                                *first.borrow_mut() = Some(ui.add(Item::new("One")).rect);
                            });
                            *sub.borrow_mut() = Some(row);
                        });
                        *title.borrow_mut() = Some(shown);
                    });
                });
        });
    };
    let key = |key: egui::Key| {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let mut t = 0.25;
    step(at(t));
    let centre = title.borrow().as_ref().unwrap().rect.center();
    for events in [button(centre, true), button(centre, false)] {
        t += 0.25;
        step(at_with(t, events));
    }
    let mut openings = Vec::new();
    let mut keys = vec![
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowLeft,
    ];
    for _ in 0..2 {
        for pressed in keys.drain(..) {
            t += 0.05;
            step(at_with(t, key(pressed)));
        }
        for _ in 0..3 {
            t += 0.05;
            step(at(t));
        }
        let title = title.borrow().clone().unwrap();
        let row = sub.borrow().clone().unwrap();
        let menu_id = egui::Popup::default_response_id(&title);
        let sub_id = EguiSubMenu::id_from_widget_id(row.id);
        let rects = ctx.memory(|m| m.area_rect(menu_id).zip(m.area_rect(sub_id)));
        if let (Some((menu_rect, sub_rect)), Some(first)) = (rects, *first.borrow()) {
            openings.push((menu_rect, sub_rect, row.rect, first));
        }
        keys = vec![egui::Key::ArrowRight, egui::Key::ArrowLeft];
    }
    openings
}

/// [`submenu_shown`] from right to left: `theme` resolved for [`Direction::Rtl`], the bar's title
/// laid from the window's right edge, so its menu has room on its left; the menu's, the
/// submenu's, the submenu row's and the submenu's first row's rectangles once the pointer has
/// rested on the row.
fn submenu_shown_from_right(theme: &NtTheme) -> (egui::Rect, egui::Rect, egui::Rect, egui::Rect) {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(Direction::Rtl)));
    let title = RefCell::new(None);
    let sub = RefCell::new(None);
    let first = RefCell::new(None);
    let step = |input: egui::RawInput| {
        let _ = pass(&ctx, input, |ui| {
            let style =
                native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal).unwrap();
            egui::MenuBar::new()
                .config(MenuConfig::new().style(style))
                .ui(ui, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (shown, _) = BarTitle::new("File").show(ui, |ui| {
                            ui.add(Item::new("Open"));
                            let (row, _) = SubMenu::new("Recent").show(ui, |ui| {
                                *first.borrow_mut() = Some(ui.add(Item::new("One")).rect);
                            });
                            *sub.borrow_mut() = Some(row);
                        });
                        *title.borrow_mut() = Some(shown);
                    });
                });
        });
    };
    let mut t = 0.25;
    step(at(t));
    let centre = title.borrow().as_ref().unwrap().rect.center();
    for events in [button(centre, true), button(centre, false)] {
        t += 0.25;
        step(at_with(t, events));
    }
    for _ in 0..2 {
        t += 0.25;
        step(at(t));
    }
    let row = sub.borrow().clone().unwrap();
    // the pointer on the submenu's row, and long enough there
    t += 0.25;
    step(at_with(t, moved(row.rect.center())));
    for _ in 0..5 {
        t += 0.25;
        step(at(t));
    }
    let title = title.borrow().clone().unwrap();
    let menu_id = egui::Popup::default_response_id(&title);
    let sub_id = EguiSubMenu::id_from_widget_id(row.id);
    let (menu_rect, sub_rect) =
        ctx.memory(|m| (m.area_rect(menu_id).unwrap(), m.area_rect(sub_id).unwrap()));
    let first = first.borrow().unwrap();
    (menu_rect, sub_rect, row.rect, first)
}

/// Under kde-breeze, which states `layout.popup_placement` `GlobalRounded`, on X11 (the
/// submenu's place `[-5, -4]`, `MENU_SUBMENU_OFFSET_X11`), a bar title's menu and a submenu land
/// where KDE's Qt puts them (K558): the menu below its title, the submenu from its row's place in
/// the menu, the menu's own move not counted (Qt lays a submenu from its menu's logical place):
/// egui lays it against the row's `interact_rect`, half the menu frame's margin and the gap to
/// its right and the theme's `down` from its top (the crate's lift and egui's half margin
/// cancel). The review of round AE, M2: before, the submenu stayed at egui's place.
#[test]
fn a_bar_titles_menu_and_its_submenu_land_where_kdes_qt_puts_them() {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.menu]\nsubmenu_offset = [-5.0, -4.0]",
    );
    let [gap, down] = light(&theme).menu.submenu_offset.unwrap();
    let mut apart = 0_u32;
    for (scale, window) in X11_WINDOWS {
        let ctx = installed(&theme);
        let sub = RefCell::new(None);
        let margin = Cell::new(egui::Vec2::ZERO);
        let mut content = |ui: &mut egui::Ui| {
            margin.set(egui::Frame::menu(ui.style()).total_margin().sum());
            ui.add(Item::new("Open"));
            let (row, _) = SubMenu::new("Recent").show(ui, |ui| {
                ui.add(Item::new("One"));
            });
            *sub.borrow_mut() = Some(row);
        };
        let x11 = |input| on_x11(input, (scale, window));
        let mut t = 0.0;
        let mut tick = || {
            t += 0.25;
            t
        };
        let (_, title) = bar(&ctx, x11(at(tick())), &mut content);
        let centre = title.rect.center();
        let _ = bar(
            &ctx,
            x11(at_with(tick(), button(centre, true))),
            &mut content,
        );
        let _ = bar(
            &ctx,
            x11(at_with(tick(), button(centre, false))),
            &mut content,
        );
        let _ = bar(&ctx, x11(at(tick())), &mut content);
        let row = sub.borrow().clone().unwrap();
        let _ = bar(
            &ctx,
            x11(at_with(tick(), moved(row.rect.center()))),
            &mut content,
        );
        for _ in 0..6 {
            let _ = bar(&ctx, x11(at(tick())), &mut content);
        }
        let (_, title) = bar(&ctx, x11(at(tick())), &mut content);
        let row = sub.borrow().clone().unwrap();
        let menu = egui::Popup::default_response_id(&title);
        let menu_at = drawn_at(&ctx, menu, scale).unwrap();
        let want = kde_place(scale, window, title.rect.left_bottom());
        assert_eq!(menu_at, want, "{scale} {window:?}: the title's menu");
        let o = egui::pos2(
            row.interact_rect.right() + 0.5 * margin.get().x + gap,
            row.interact_rect.top() + down,
        );
        let sub_at = drawn_at(&ctx, EguiSubMenu::id_from_widget_id(row.id), scale).unwrap();
        let want = kde_place(scale, window, o);
        assert_eq!(sub_at, want, "{scale} {window:?}: the submenu, o {o:?}");
        let own = egui::pos2((scale * o.x).round(), (scale * o.y).round());
        apart += u32::from(want != own);
    }
    assert!(apart > 0, "KDE's place and egui's agree in every case");
}

/// A menu of `theme` opened from a bar title, its submenu `"Recent"` opened by the pointer
/// resting on its row: the last pass's output, the menu's and the submenu's rectangles, the
/// submenu's row and the submenu's first row.
fn submenu_shown(
    theme: &NtTheme,
) -> (
    egui::FullOutput,
    egui::Rect,
    egui::Rect,
    egui::Rect,
    egui::Rect,
) {
    let ctx = installed(theme);
    let sub = RefCell::new(None);
    let first = RefCell::new(None);
    let mut content = |ui: &mut egui::Ui| {
        ui.add(Item::new("Open"));
        let (row, _) = SubMenu::new("Recent").show(ui, |ui| {
            *first.borrow_mut() = Some(ui.add(Item::new("One")).rect);
        });
        *sub.borrow_mut() = Some(row);
    };
    let clock = Cell::new(0.0);
    let (_, title) = opened(&ctx, &clock, &mut content);
    let row = sub.borrow().clone().unwrap();
    // the pointer on the submenu's row, and long enough there
    let mut t = clock.get() + 0.25;
    let _ = bar(&ctx, at_with(t, moved(row.rect.center())), &mut content);
    for _ in 0..4 {
        t += 0.25;
        let _ = bar(&ctx, at(t), &mut content);
    }
    let (out, _) = bar(&ctx, at(t + 0.25), &mut content);
    let menu_id = egui::Popup::default_response_id(&title);
    let sub_id = EguiSubMenu::id_from_widget_id(row.id);
    let (menu_rect, sub_rect) =
        ctx.memory(|m| (m.area_rect(menu_id).unwrap(), m.area_rect(sub_id).unwrap()));
    let first = first.borrow().unwrap();
    (out, menu_rect, sub_rect, row.rect, first)
}

/// A submenu opens after `timings.menu_hover_open_ms` of the pointer on its row, not before.
#[test]
fn a_submenu_waits_its_hover_delay() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let delay = f64::from(r.timings.menu_hover_open_ms.unwrap()) / 1000.0;
    let ctx = installed(&theme);
    let sub = RefCell::new(None);
    let shown = Cell::new(false);
    let mut content = |ui: &mut egui::Ui| {
        let (row, inner) = SubMenu::new("Recent").show(ui, |ui| ui.add(Item::new("One")));
        shown.set(inner.is_some());
        *sub.borrow_mut() = Some(row);
    };
    let clock = Cell::new(0.0);
    let _ = opened(&ctx, &clock, &mut content);
    let row = sub.borrow().clone().unwrap();
    let start = clock.get() + 0.25;
    let _ = bar(&ctx, at_with(start, moved(row.rect.center())), &mut content);
    assert!(!shown.get(), "at once");
    let _ = bar(&ctx, at(start + delay - 0.01), &mut content);
    assert!(!shown.get(), "before the delay");
    let _ = bar(&ctx, at(start + delay), &mut content);
    assert!(shown.get(), "at the delay");
}

/// Only a key that opens a submenu opens it before its hover delay, on the row the pointer has
/// lit and focused: Down, a letter and Space do not (K576), Right (Left from right to left) and
/// Enter do.
#[test]
fn only_a_key_that_opens_a_submenu_opens_it_early() {
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for rtl in [false, true] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let (into, back) = if rtl {
            (egui::Key::ArrowLeft, egui::Key::ArrowRight)
        } else {
            (egui::Key::ArrowRight, egui::Key::ArrowLeft)
        };
        for (pressed, opens) in [
            (egui::Key::ArrowDown, false),
            (egui::Key::A, false),
            (back, false),
            (into, true),
            (egui::Key::Enter, true),
            (egui::Key::Space, false),
        ] {
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let sub = RefCell::new(None);
            let shown = Cell::new(false);
            let mut content = |ui: &mut egui::Ui| {
                let _ = ui.add(Item::new("Open"));
                let (row, inner) = SubMenu::new("Recent").show(ui, |ui| ui.add(Item::new("One")));
                shown.set(inner.is_some());
                *sub.borrow_mut() = Some(row);
            };
            let clock = Cell::new(0.0);
            let _ = opened(&ctx, &clock, &mut content);
            let row = sub.borrow().clone().unwrap();
            let start = clock.get() + 0.25;
            let _ = bar(&ctx, at_with(start, moved(row.rect.center())), &mut content);
            let _ = bar(&ctx, at(start + 0.01), &mut content);
            let focused = ctx.memory(|m| m.focused());
            assert_eq!(focused, Some(row.id), "{rtl}, {pressed:?}: the premise");
            assert!(!shown.get(), "{rtl}, {pressed:?}: the premise");
            let _ = bar(
                &ctx,
                at_with(start + 0.02, vec![key(pressed)]),
                &mut content,
            );
            assert_eq!(shown.get(), opens, "{rtl}, {pressed:?}");
        }
    }
}

/// An open submenu stays `timings.menu_hover_close_ms` from where the pointer left its row for
/// another one; coming back to the row or into the submenu stops the time; another submenu opens
/// in its place after `menu_hover_open_ms`; a click beside it ends it at once (K225).
#[test]
fn a_submenu_waits_before_it_closes() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ms = |ms: Option<u32>| ms.map(|ms| f64::from(ms) / 1000.0);
    let opens = ms(r.timings.menu_hover_open_ms).ok_or("no opening time")?;
    let closes = ms(r.timings.menu_hover_close_ms).ok_or("no closing time")?;
    let ctx = installed(&theme);
    // the rows above, of the submenu, of the other submenu and below, and what shows
    let rows = Cell::new([egui::Rect::NOTHING; 4]);
    let (shown, inside) = (Cell::new([false; 2]), Cell::new(egui::Rect::NOTHING));
    let mut content = |ui: &mut egui::Ui| {
        let above = ui.add(Item::new("Above"));
        let (recent, first) = SubMenu::new("Recent").show(ui, |ui| {
            ui.add(Item::new("One"));
            ui.add(Item::new("Two"));
        });
        let (other, second) = SubMenu::new("Other").show(ui, |ui| ui.add(Item::new("Three")));
        let below = ui.add(Item::new("Below"));
        rows.set([above.rect, recent.rect, other.rect, below.rect]);
        shown.set([first.is_some(), second.is_some()]);
        if let Some(first) = first {
            inside.set(first.response.rect);
        }
    };
    let clock = Cell::new(0.0);
    let _ = opened(&ctx, &clock, &mut content);
    let [above, recent, other, below] = rows.get();
    let mut t = clock.get() + 1.0;
    let mut step = |after: f64, events: Vec<egui::Event>| {
        t += after;
        let _ = bar(&ctx, at_with(t, events), &mut content);
        shown.get()
    };
    let (open, closed) = ([true, false], [false, false]);
    let _ = step(0.0, moved(recent.center()));
    assert_eq!(step(opens, vec![]), open);
    let _ = step(0.1, vec![]);
    for row in [below, above] {
        assert_eq!(step(0.1, moved(row.center())), open, "{row:?}");
        assert_eq!(step(closes - 0.01, vec![]), open, "{row:?}");
        // back on its row: the time starts again
        assert_eq!(step(0.005, moved(recent.center())), open);
        assert_eq!(step(closes, vec![]), open);
        // and through the menu into the submenu
        assert_eq!(step(0.01, moved(row.center())), open);
        assert_eq!(step(0.01, moved(inside.get().center())), open);
        assert_eq!(step(2.0 * closes, vec![]), open, "in the submenu");
        assert_eq!(step(0.01, moved(recent.center())), open);
    }
    // moving towards the submenu for the whole time closes it too
    assert_eq!(step(0.01, moved(below.left_center())), open);
    let _ = step(closes - 0.02, moved(below.center()));
    let _ = step(0.03, moved(below.center() + egui::vec2(4.0, -2.0)));
    assert_eq!(step(0.01, vec![]), closed, "the time is over");

    let _ = step(1.0, moved(recent.center()));
    assert_eq!(step(opens, vec![]), open);
    let _ = step(0.1, vec![]);
    assert_eq!(step(0.01, moved(other.center())), open);
    assert_eq!(step(opens - 0.01, vec![]), open);
    assert_eq!(step(0.015, vec![]), open, "the last pass it is drawn in");
    assert_eq!(step(0.0, vec![]), [false, true], "the other in its place");
    Ok(())
}

/// Once the pointer has left the row of an open submenu the time runs wherever it is: out of the
/// menu, on the menu's margin, gone from the window, straight from the row, from the submenu or
/// over another row. The submenu asks for the pass that closes it, and stays closed as the
/// pointer comes back to another row; a submenu in it, under the pointer, keeps both (K225).
#[test]
fn an_open_submenu_closes_wherever_the_pointer_has_gone() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let ms = |ms: Option<u32>| ms.map(|ms| f64::from(ms) / 1000.0);
    let opens = ms(r.timings.menu_hover_open_ms).ok_or("no opening time")?;
    let closes = ms(r.timings.menu_hover_close_ms).ok_or("no closing time")?;
    let ctx = installed(&theme);
    let rows = Cell::new([egui::Rect::NOTHING; 4]);
    let (shown, deeper) = (Cell::new(false), Cell::new(egui::Rect::NOTHING));
    let mut content = |ui: &mut egui::Ui| {
        let above = ui.add(Item::new("Above"));
        let mut inner = egui::Rect::NOTHING;
        let (recent, sub) = SubMenu::new("Recent").show(ui, |ui| {
            let (row, third) = SubMenu::new("More").show(ui, |ui| ui.add(Item::new("Deep")));
            inner = row.rect;
            deeper.set(third.map_or(egui::Rect::NOTHING, |third| third.response.rect));
        });
        let below = ui.add(Item::new("Below"));
        rows.set([above.rect, recent.rect, below.rect, inner]);
        shown.set(sub.is_some());
    };
    let clock = Cell::new(0.0);
    let _ = opened(&ctx, &clock, &mut content);
    let [above, recent, below, _] = rows.get();
    let mut t = clock.get() + 1.0;
    let mut step = |after: f64, events: Vec<egui::Event>| {
        t += after;
        let (out, _) = bar(&ctx, at_with(t, events), &mut content);
        let delay = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        (shown.get(), delay.as_secs_f64())
    };
    let out = moved(egui::pos2(below.center().x, 900.0));
    let margin = moved(egui::pos2(below.center().x, below.bottom() + 2.0));
    let gone = vec![egui::Event::PointerGone];
    for (place, to) in [("out", out), ("the margin", margin), ("gone", gone)] {
        for from in ["another row", "the row", "the submenu"] {
            let case = format!("{place} from {from}");
            let _ = step(1.0, moved(recent.center()));
            assert!(step(opens, vec![]).0, "{case}: opens");
            let _ = step(0.1, vec![]);
            match from {
                "another row" => assert!(step(0.05, moved(below.center())).0, "{case}"),
                "the submenu" => {
                    let inner = rows.get()[3].center();
                    assert!(step(0.05, moved(inner)).0, "{case}");
                    assert!(step(closes, vec![]).0, "{case}: in it");
                    let deep = deeper.get().center();
                    assert!(step(0.01, moved(deep)).0, "{case}");
                    assert!(step(2.0 * closes, vec![]).0, "{case}: deeper");
                    assert!(step(0.01, moved(inner)).0, "{case}");
                }
                _ => {}
            }
            let (open, delay) = step(0.01, to.clone());
            assert!(open && delay <= closes + 0.001, "{case}: {open}, {delay}");
            let (open, delay) = step(closes - 0.02, vec![]);
            assert!(open && delay <= 0.021, "{case}: {open}, {delay}");
            let _ = step(0.03, vec![]);
            assert!(!step(0.01, vec![]).0, "{case}: the time is over");
            for row in [below, above] {
                assert!(!step(0.1, moved(row.center())).0, "{case}: back");
            }
        }
    }
    Ok(())
}

/// An open menu of three submenus with a plain item among them, drawn pass by pass.
struct Subs {
    ctx: egui::Context,
    t: Cell<f64>,
    /// The rows: the submenus `"First"`, `"Middle"`, the item `"Plain"`, the submenu `"Last"`.
    rows: RefCell<Vec<egui::Response>>,
    /// The place of each submenu that shows.
    shown: Cell<[Option<egui::Rect>; 3]>,
}

impl Subs {
    fn new(theme: &NtTheme) -> Self {
        let subs = Self {
            ctx: installed(theme),
            t: Cell::new(0.0),
            rows: RefCell::default(),
            shown: Cell::new([None; 3]),
        };
        let _ = opened(&subs.ctx, &subs.t, &mut |ui| subs.content(ui));
        subs.t.set(subs.t.get() + 1.0);
        subs
    }

    fn content(&self, ui: &mut egui::Ui) {
        let sub = |ui: &mut egui::Ui, name: &str| {
            let (row, shown) = SubMenu::new(name).show(ui, |ui| ui.add(Item::new("Inner")));
            (row, shown.map(|shown| shown.response.rect))
        };
        let (first, in_first) = sub(ui, "First");
        let (middle, in_middle) = sub(ui, "Middle");
        let plain = ui.add(Item::new("Plain"));
        let (last, in_last) = sub(ui, "Last");
        self.rows.replace(vec![first, middle, plain, last]);
        self.shown.set([in_first, in_middle, in_last]);
    }

    fn step(&self, after: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        self.t.set(self.t.get() + after);
        self.shown.set([None; 3]);
        let input = at_with(self.t.get(), events);
        bar(&self.ctx, input, &mut |ui| self.content(ui)).0
    }

    /// Which submenus show.
    fn open(&self) -> [bool; 3] {
        self.shown.get().map(|shown| shown.is_some())
    }

    fn row(&self, n: usize) -> egui::Rect {
        self.rows.borrow()[n].rect
    }

    /// Which rows are filled, in a pass.
    fn filled(&self, out: &egui::FullOutput) -> Vec<bool> {
        let rows = self.rows.borrow();
        let filled = |row: &egui::Response| fill_over(out, row.rect).is_some();
        rows.iter().map(filled).collect()
    }

    /// The submenu `"Middle"` opened by the pointer on its row, which has then left it for the
    /// row `n` a moment ago.
    fn left_for(theme: &NtTheme, n: usize) -> Self {
        let subs = Self::new(theme);
        let _ = subs.step(0.0, moved(subs.row(1).center()));
        for _ in 0..3 {
            let _ = subs.step(1.0, vec![]);
        }
        assert_eq!(subs.open(), [false, true, false]);
        let _ = subs.step(0.01, moved(subs.row(n).center()));
        subs
    }
}

/// A click on the row of another submenu, or Enter on it while it has the focus, opens that one in
/// its own pass while the one left waits to close, above it and below.
#[test]
fn a_click_on_another_submenu_is_not_put_off() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (n, want) in [(0, [true, false, false]), (3, [false, false, true])] {
        let subs = Subs::left_for(&theme, n);
        assert_eq!(subs.open(), [false, true, false], "{n}: it waits");
        let at = subs.row(n).center();
        let _ = subs.step(0.02, button(at, true));
        assert_eq!(subs.open(), [false, true, false], "{n}: held");
        let _ = subs.step(0.02, button(at, false));
        for after in [0.0, 0.02, 1.0] {
            let _ = subs.step(after, vec![]);
            assert_eq!(subs.open(), want, "{n}: clicked, {after}");
        }

        let subs = Subs::left_for(&theme, n);
        let id = subs.rows.borrow()[n].id;
        subs.ctx.memory_mut(|m| m.request_focus(id));
        for _ in 0..40 {
            // the time to open it runs out while it has the focus
            let _ = subs.step(0.01, vec![]);
        }
        assert_eq!(subs.open(), want, "{n}: focused, the pointer on it");

        let subs = Subs::left_for(&theme, n);
        let id = subs.rows.borrow()[n].id;
        subs.ctx.memory_mut(|m| m.request_focus(id));
        let _ = subs.step(0.01, vec![]);
        assert_eq!(subs.open(), [false, true, false], "{n}: focused");
        let _ = subs.step(0.01, pressed(egui::Key::Enter).events);
        let _ = subs.step(0.01, vec![]);
        assert_eq!(subs.open(), want, "{n}: Enter");
    }
}

/// A click beside the open submenu, on a plain item, ends it and the menu at once; a pointer that
/// stands still on another row closes it when the time is over.
#[test]
fn a_click_ends_the_wait_of_an_open_submenu() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let subs = Subs::left_for(&theme, 2);
    let at = subs.row(2).center();
    let _ = subs.step(0.02, button(at, true));
    let _ = subs.step(0.02, button(at, false));
    let _ = subs.step(0.02, vec![]);
    assert_eq!(subs.open(), [false; 3], "clicked");

    let subs = Subs::left_for(&theme, 2);
    for n in 0..28 {
        assert_eq!(subs.open(), [false, true, false], "still, {n}");
        let _ = subs.step(0.01, vec![]);
    }
    for _ in 0..4 {
        let _ = subs.step(0.01, vec![]);
    }
    assert_eq!(subs.open(), [false; 3], "the time is over");
}

/// Where the theme states no time the submenu is egui's own: gone as soon as the pointer is on
/// another row and does not move towards it, its row highlighted to the end.
#[test]
fn without_a_stated_time_a_submenu_closes_as_eguis() {
    let theme = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&theme).timings.menu_hover_close_ms, None);
    let subs = Subs::left_for(&theme, 0);
    let out = subs.step(0.0, vec![]);
    let gone = subs.open() == [true, false, false] || subs.open() == [false; 3];
    assert!(gone, "{:?}", subs.open());
    assert!(!subs.filled(&out)[1]);
}

/// A menu has one highlighted row: while an open submenu waits to close its row is at rest and
/// the row under the pointer alone is highlighted, none with the pointer out of the menu; with the
/// pointer in the submenu its row is highlighted again, and so it is where a key has opened it
/// (K225).
#[test]
fn one_row_of_a_menu_is_highlighted() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let only = |n: usize| (0..4).map(|row| row == n).collect::<Vec<bool>>();
    let subs = Subs::new(&theme);
    let _ = subs.step(0.0, moved(subs.row(1).center()));
    for _ in 0..3 {
        let _ = subs.step(1.0, vec![]);
    }
    assert_eq!(subs.filled(&subs.step(0.1, vec![])), only(1), "open");
    for n in [0, 2, 3] {
        let out = subs.step(0.01, moved(subs.row(n).center()));
        assert_eq!(subs.filled(&out), only(n), "on {n}, in its pass");
        assert_eq!(subs.filled(&subs.step(0.02, vec![])), only(n), "on {n}");
        assert!(subs.open()[1], "{n}: it waits");
        let inside = subs.shown.get()[1].ok_or("it shows")?.center();
        let out = subs.step(0.01, moved(inside));
        assert_eq!(subs.filled(&out), only(1), "in it, from {n}");
        assert_eq!(subs.filled(&subs.step(1.0, vec![])), only(1), "in it");
    }
    let out = subs.step(0.01, moved(egui::pos2(700.0, 500.0)));
    assert_eq!(subs.filled(&out), vec![false; 4], "out of the menu");
    assert!(subs.open()[1], "it waits");

    let subs = Subs::new(&theme);
    let id = subs.rows.borrow()[1].id;
    subs.ctx.memory_mut(|m| m.request_focus(id));
    let _ = subs.step(0.1, vec![]);
    for _ in 0..3 {
        let events = pressed(egui::Key::Enter).events;
        if !subs.open()[1] {
            let _ = subs.step(0.1, events);
        }
        let _ = subs.step(0.1, vec![]);
    }
    assert_eq!(subs.open(), [false, true, false], "opened by a key");
    assert_eq!(subs.filled(&subs.step(0.1, vec![])), only(1), "by a key");
    Ok(())
}

/// The colour the first letter of the text `text` is painted in, with the opacity of its painter.
pub(super) fn ink(out: &egui::FullOutput, text: &str) -> Option<egui::Color32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => {
            let row = t.galley.rows.first()?;
            let color = row.visuals.mesh.vertices.first()?.color;
            let own = (color != egui::Color32::PLACEHOLDER).then_some(color);
            Some(own.unwrap_or(t.fallback_color))
        }
        _ => None,
    })
}

/// A disabled item is dimmed once, on its own or in a disabled `Ui`: by the scope's
/// `disabled_alpha` where the theme states no other look for it (adwaita), its text, its icon and
/// its shortcut alike; where the theme states the label's colour that is final, and what it states
/// nothing of takes the fade (iOS), or its own opacity (kde-breeze's icon).
#[test]
fn a_disabled_item_is_dimmed_once() -> TestResult {
    let image = || {
        let texture = egui::TextureId::User(1);
        egui::Image::from_texture(egui::load::SizedTexture::new(texture, [16.0, 16.0]))
    };
    for (preset, text_at, icon_at) in [
        (Preset::Adwaita, 0.5, 0.5),
        (Preset::Ios13, 1.0, 0.3),
        (Preset::KdeBreeze, 1.0, 0.5),
    ] {
        let theme = NtTheme::preset(preset);
        let label = light(&theme).menu.item_label(WidgetState::DISABLED);
        let label = native_theme_egui::text_color_of(&label).ok_or("no colour")?;
        for whole in [false, true] {
            let case = format!("{preset:?}, {whole}");
            let ctx = installed(&theme);
            let shown = |disabled: bool| {
                let out = response(&ctx, at(0.0), |ui| {
                    if disabled && whole {
                        ui.disable();
                    }
                    let item = Item::new("Open").icon(image()).shortcut("Ctrl+O");
                    ui.add(item.enabled(whole || !disabled))
                });
                out.0
            };
            let rest = ink(&shown(false), "Ctrl+O").ok_or("no shortcut")?;
            let out = shown(true);
            assert_eq!(
                ink(&out, "Open"),
                Some(label.gamma_multiply(text_at)),
                "{case}"
            );
            let (_, tint) = picture(&out).ok_or("no picture")?;
            assert_eq!(tint, egui::Color32::WHITE.gamma_multiply(icon_at), "{case}");
            if preset != Preset::KdeBreeze {
                let shortcut = ink(&out, "Ctrl+O");
                assert_eq!(shortcut, Some(rest.gamma_multiply(icon_at)), "{case}");
            }
        }
    }

    // a disabled item's fill takes the fade beside a label of its own colour too
    let red = egui::Color32::from_rgb(0xff, 0, 0);
    let filled = "[[widgets.menu.rules]]\nstates = [\"disabled\"]\nitem.fill = \"#ff0000\"\n";
    let ctx = installed(&patched_theme(Preset::Ios13, filled));
    let (out, item) = response(&ctx, at(0.0), |ui| ui.add(Item::new("Open").enabled(false)));
    let fill = fill_over(&out, item.rect).map(|s| s.fill);
    assert_eq!(fill, Some(red.gamma_multiply(0.3)));
    Ok(())
}

/// In a menu of three items, the last checkable, all three texts start in one column.
#[test]
fn three_items_the_last_checkable_share_one_text_column() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    let mut content = |ui: &mut egui::Ui| {
        ui.add(Item::new("First"));
        ui.add(Item::new("Second"));
        ui.add(Item::new("Third").checked(true));
    };
    let clock = Cell::new(0.0);
    let (out, _) = opened(&ctx, &clock, &mut content);
    let lefts: Vec<f32> = ["First", "Second", "Third"]
        .iter()
        .map(|t| text_left(&out, t).unwrap())
        .collect();
    assert!(
        lefts.iter().all(|l| (l - lefts[0]).abs() < 0.5),
        "{lefts:?}"
    );
}

/// egui's own check mark of a pass, relative to the middle of the smallest box drawn round its
/// middle, a rectangle or the mesh of a gradient (macOS' checked box), and that box, relative too.
fn own_tick(out: &egui::FullOutput) -> Option<(egui::Rect, egui::Rect)> {
    let tick = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Path(p) if p.points.len() == 3 && !p.closed => {
            Some(egui::Rect::from_points(&p.points))
        }
        _ => None,
    })?;
    let area = |rect: &egui::Rect| rect.area();
    // a mesh's soft edge reaches half a pixel past its box
    let meshes = flat(&out.shapes).into_iter().filter_map(|s| match s {
        egui::Shape::Mesh(m) => Some(m.calc_bounds().shrink(0.5)),
        _ => None,
    });
    let square = |rect: &egui::Rect| (rect.width() - rect.height()).abs() < 0.01;
    let around = boxes(out)
        .into_iter()
        .map(|s| s.rect)
        .chain(meshes)
        .filter(|rect| rect.contains(tick.center()) && square(rect))
        .min_by(|a, b| area(a).total_cmp(&area(b)))?;
    let by = -around.center().to_vec2();
    Some((tick.translate(by), around.translate(by)))
}

/// Over every preset, light, egui's own check mark, where the theme states no `marks.check`, is
/// in a checked item's box and in a [`CheckRow`](crate::list::CheckRow)'s the one of the
/// [`CheckBox`](crate::check_box::CheckBox): as large, as far from the box's middle, and inside
/// the box; and a chosen item's dot is a [`RadioButton`](crate::radio_button::RadioButton)'s.
/// Without the themes' `menu.check_style`, whose marks alone have no box, and their
/// `menu.check_shape`, a menu's own mark.
#[test]
fn an_items_own_mark_is_its_check_boxs() -> TestResult {
    type Add<'a> = &'a dyn Fn(&mut egui::Ui) -> egui::Response;
    let in_menu = |ui: &mut egui::Ui, item: Item<'_>| {
        let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal);
        if let Some(style) = style {
            style.apply(ui.style_mut());
        }
        ui.add(item)
    };
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset).with_transform(|r| {
            r.marks.check = None;
            r.menu.check_style = None;
            r.menu.check_shape = None;
        });
        let shown = |add: Add<'_>| {
            let ctx = installed_still(&theme);
            let _ = response(&ctx, at(0.0), add);
            response(&ctx, at(0.1), add).0
        };
        let tick = |what: &str, add: Add<'_>| {
            own_tick(&shown(add)).ok_or_else(|| format!("{preset:?}: no mark in {what}"))
        };
        let (want, want_box) = tick("the check box", &|ui| {
            ui.add(crate::check_box::CheckBox::new(&mut true, "Wrap"))
        })?;
        assert!(want_box.contains_rect(want), "{preset:?}: {want:?}");
        // the box is drawn on whole pixels, the mark where the layout puts it
        let near = |a: egui::Rect, b: egui::Rect| {
            let off = (a.center() - b.center()).abs();
            (a.size() - b.size()).length() < 0.01 && off.max_elem() <= 0.51
        };
        let item = tick("the item", &|ui| {
            in_menu(ui, Item::new("Wrap").checked(true))
        })?;
        let row = tick("the row", &|ui| {
            ui.add(crate::list::CheckRow::new(&mut true, "Wrap"))
        })?;
        for (what, (mark, around)) in [("item", item), ("row", row)] {
            assert!(near(mark, want), "{preset:?}, {what}: {mark:?}, {want:?}");
            assert!(around.contains_rect(mark), "{preset:?}, {what}: {mark:?}");
        }

        let dot = |what: &str, add: Add<'_>| {
            let dot = circles(&shown(add)).last().map(|circle| circle.radius);
            dot.ok_or_else(|| format!("{preset:?}: no dot in {what}"))
        };
        let want = dot("the radio button", &|ui| {
            ui.add(crate::radio_button::RadioButton::new(true, "One"))
        })?;
        let item = dot("the item", &|ui| in_menu(ui, Item::new("One").chosen(true)))?;
        assert!((item - want).abs() < 0.01, "{preset:?}: {item}, {want}");
    }
    Ok(())
}

/// Over every preset and in both directions the labels of a check box item and of a radio item
/// start in one column, each indicator in the middle of one room, where the theme states no
/// `menu.check_column`; the indicators drawn, whatever its `menu.check_style`.
#[test]
fn a_check_box_and_a_radio_item_share_one_text_column() -> TestResult {
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset).with_transform(|r| {
            r.menu.check_column = None;
            r.menu.check_style = None;
        });
        for direction in [Direction::Ltr, Direction::Rtl] {
            let at = format!("{preset:?} {direction:?}");
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let row = Cell::new(egui::Rect::NOTHING);
            let mut content = |ui: &mut egui::Ui| {
                row.set(ui.add(Item::new("Wrap").checked(false)).rect);
                ui.add(Item::new("Left").chosen(false));
            };
            let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
            let edge = if direction == Direction::Rtl {
                text_right
            } else {
                text_left
            };
            let (boxed, round) = (edge(&out, "Wrap"), edge(&out, "Left"));
            let (boxed, round) = boxed.zip(round).ok_or("both labels")?;
            assert!((boxed - round).abs() < 0.01, "{at}: {boxed}, {round}");
            let square = boxes(&out)
                .into_iter()
                .map(|s| s.rect)
                .filter(|rect| row.get().contains(rect.center()) && rect.width() == rect.height())
                .last()
                .ok_or_else(|| format!("{at}: no box"))?;
            let circle = circles(&out).pop().ok_or("no circle")?.center;
            // the box is drawn on whole pixels
            assert!(
                (square.center().x - circle.x).abs() <= 0.51,
                "{at}: {square:?}, {circle:?}"
            );
        }
    }
    Ok(())
}

/// Over every preset and in both directions a heading of a theme that states no `menu.section`
/// starts egui's own menu margin from the panel's side, or the panel's own padding where that is
/// more, and the line under it is as long as the menu's rows.
#[test]
fn an_unstated_heading_stands_off_the_panels_side() -> TestResult {
    let own = f32::from(egui::Style::default().spacing.menu_margin.left);
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset).with_transform(|r| r.menu.section = None);
        for direction in [Direction::Ltr, Direction::Rtl] {
            let at = format!("{preset:?} {direction:?}");
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let room = Cell::new((egui::Rect::NOTHING, egui::Margin::ZERO));
            let mut content = |ui: &mut egui::Ui| {
                menu::section(ui, "Tools");
                ui.add(Item::new("A much longer item"));
                room.set((ui.min_rect(), ui.spacing().menu_margin));
            };
            let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
            let (inside, given) = room.get();
            let (from, given) = if direction == Direction::Rtl {
                let right = text_right(&out, "Tools").ok_or("no heading")?;
                (inside.right() - right, f32::from(given.right))
            } else {
                let left = text_left(&out, "Tools").ok_or("no heading")?;
                (left - inside.left(), f32::from(given.left))
            };
            let want = own.max(given);
            assert!((from + given - want).abs() < 0.51, "{at}: {from} + {given}");
            let line = flat(&out.shapes).into_iter().any(|s| match s {
                egui::Shape::LineSegment { points: [a, b], .. } => {
                    a.y == b.y && ((b.x - a.x) - inside.width()).abs() < 0.51
                }
                _ => false,
            });
            assert!(line, "{at}: no line {} long", inside.width());
        }
    }
    Ok(())
}

/// The separator is `menu.separator`'s line, its margin above and below.
#[test]
fn the_separator_is_the_themes_line() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let part = r.menu.separator(WidgetState::NONE);
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(200.0);
        menu::separator(ui)
    };
    let (out, line) = response(&ctx, at(0.0), add);
    let colour = native_theme_egui::fill_of(&part, "menu.separator")
        .unwrap()
        .unwrap();
    let width = part.min_size[1].unwrap();
    let m = &part.margin;
    assert!((line.rect.height() - (m.top + width + m.bottom)).abs() < 0.01);
    let drawn = rects(&out).into_iter().find(|s| s.fill == colour).unwrap();
    assert!((drawn.rect.left() - (line.rect.left() + m.left)).abs() < 0.01);
    assert!((drawn.rect.right() - (line.rect.right() - m.right)).abs() < 0.01);
    assert!((drawn.rect.top() - (line.rect.top() + m.top)).abs() < 0.01);
}

/// A separator whose line the theme states but not its margin (ios-13's fill, its height
/// patched in) keeps the stated line and takes egui's own `Separator` room for each side it
/// leaves unstated: as high as egui's, the line in its middle, from end to end.
#[test]
fn an_unstated_separator_margin_is_egui_s_own() {
    let theme = patched_theme(
        Preset::Ios13,
        "[[widgets.menu.rules]]\nstates = []\nseparator.min_size = [\"none\", 1.0]\n",
    );
    let r = light(&theme);
    let part = r.menu.separator(WidgetState::NONE);
    assert!(
        !part.stated.intersects(
            PartStated::MARGIN_TOP
                | PartStated::MARGIN_RIGHT
                | PartStated::MARGIN_BOTTOM
                | PartStated::MARGIN_LEFT
        ),
        "ios-13 states no side of the separator's margin"
    );
    let colour = native_theme_egui::fill_of(&part, "menu.separator")
        .unwrap()
        .unwrap();
    let ctx = installed(&theme);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(200.0);
        menu::separator(ui)
    };
    let (out, line) = response(&ctx, at(0.0), add);
    let own = response(&egui::Context::default(), at(0.0), |ui| {
        ui.set_width(200.0);
        ui.separator()
    })
    .1;
    assert!((line.rect.height() - own.rect.height()).abs() < 0.01);
    let drawn = rects(&out).into_iter().find(|s| s.fill == colour).unwrap();
    assert!((drawn.rect.height() - 1.0).abs() < 0.01);
    assert!((drawn.rect.center().y - line.rect.center().y).abs() < 0.01);
    assert!((drawn.rect.left() - line.rect.left()).abs() < 0.01);
    assert!((drawn.rect.right() - line.rect.right()).abs() < 0.01);
}

/// A disabled item takes no click and no focus; an enabled one takes both.
#[test]
fn a_disabled_item_takes_no_click_and_no_focus() {
    for enabled in [true, false] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let add = |ui: &mut egui::Ui| ui.add(Item::new("Open").enabled(enabled));
        let (_, item) = click(&ctx, add);
        assert_eq!(item.clicked(), enabled, "enabled {enabled}: clicked");
        let _ = response(&ctx, tab(), add);
        let (_, item) = response(&ctx, idle(), add);
        assert_eq!(item.has_focus(), enabled, "enabled {enabled}: focused");
    }
}

/// The top left corner of the text `text` in a pass.
fn text_at(out: &egui::FullOutput, text: &str) -> Option<egui::Pos2> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => {
            Some(t.pos + t.galley.rect.min.to_vec2())
        }
        _ => None,
    })
}

/// The size of the text `text`'s first section in a pass.
fn text_size(out: &egui::FullOutput, text: &str) -> Option<f32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => {
            t.galley.job.sections.first().map(|s| s.format.font_id.size)
        }
        _ => None,
    })
}

/// The line kde-breeze's hovered item gains stands inside its paddings: the text and the row
/// stay where they were at rest, at a text scale of 1 and of 2.
#[test]
fn a_hovered_item_does_not_move() {
    for scale in [1.0, 2.0] {
        let (r, ctx) = scaled(Preset::KdeBreeze, scale);
        assert!(
            native_theme_egui::stroke_width_of(&r.menu.item(WidgetState::HOVER))
                .is_some_and(|w| w > 0.0),
            "kde-breeze outlines a hovered item"
        );
        let add = |ui: &mut egui::Ui| {
            ui.set_width(300.0);
            ui.add(Item::new("Open").shortcut("Ctrl+O"))
        };
        let _ = response(&ctx, at(0.0), add);
        let (out, rest) = response(&ctx, at(0.1), add);
        let at_rest = text_at(&out, "Open").unwrap();
        let _ = response(&ctx, at_with(0.2, moved(rest.rect.center())), add);
        let (out, hovered) = response(&ctx, at(0.3), add);
        assert!(hovered.hovered(), "scale {scale}: hovered");
        assert!(
            fill_over(&out, hovered.rect).is_some_and(|s| s.stroke.width > 0.0),
            "scale {scale}: the hovered line"
        );
        assert_eq!(hovered.rect, rest.rect, "scale {scale}: the row");
        assert_eq!(
            text_at(&out, "Open").unwrap(),
            at_rest,
            "scale {scale}: the text"
        );
    }
}

/// An item's text is `menu.item_label(NONE)`'s size, not the button's.
#[test]
fn an_items_text_is_the_item_labels_size() {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.menu.rules]]\nstates = []\nitem_label.size_px = 23.0\n",
    );
    let ctx = installed(&theme);
    let (out, _) = response(&ctx, at(0.0), |ui| ui.add(Item::new("Open")));
    assert_eq!(text_size(&out, "Open"), Some(23.0));
}

/// Over every preset and in both directions the labels of a menu, a submenu's and a disabled
/// item's among them, start in one column where only some of its items have an icon, are
/// checkable or are one or the other: where that item's own label starts; and in a menu with
/// neither, at `menu.label_inset`, else at the item's leading padding, egui's where the theme
/// states none.
#[test]
fn the_labels_of_a_menu_start_in_one_column() -> TestResult {
    let icon = || {
        let texture = egui::load::SizedTexture::new(egui::TextureId::default(), [16.0, 16.0]);
        egui::Image::from_texture(texture)
    };
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for (direction, icons, checks) in
            [Direction::Ltr, Direction::Rtl].into_iter().flat_map(|d| {
                [
                    (d, false, false),
                    (d, true, false),
                    (d, false, true),
                    (d, true, true),
                ]
            })
        {
            let context = |c: ThemeContext| c.with_direction(direction);
            let r = theme.resolve(&context(ThemeContext::light()));
            let ctx = installed_atlas(&atlas_of(&theme, context));
            let row = Cell::new(egui::Rect::NOTHING);
            let padding = Cell::new(0.0);
            let mut content = |ui: &mut egui::Ui| {
                padding.set(ui.spacing().button_padding.x);
                row.set(ui.add(Item::new("Plain")).rect);
                let pictured = Item::new("Pictured");
                ui.add(if icons {
                    pictured.icon(icon())
                } else {
                    pictured
                });
                let ticked = Item::new("Ticked");
                ui.add(if checks { ticked.checked(true) } else { ticked });
                let _ = SubMenu::new("More").show(ui, |_| ());
                ui.add(Item::new("Off").enabled(false));
            };
            let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
            let rtl = direction == Direction::Rtl;
            let start_of = |label: &str| {
                if rtl {
                    text_right(&out, label).map(|x| row.get().right() - x)
                } else {
                    text_left(&out, label).map(|x| x - row.get().left())
                }
            };
            let want = if icons {
                start_of("Pictured").ok_or("a label")?
            } else if checks {
                start_of("Ticked").ok_or("a label")?
            } else {
                let [_, right, _, left] =
                    native_theme_egui::padding_of(&r.menu.item(WidgetState::NONE));
                let stated = r.menu.label_inset.or(if rtl { right } else { left });
                stated.unwrap_or(padding.get())
            };
            for label in ["Plain", "Pictured", "Ticked", "More", "Off"] {
                let start = start_of(label);
                if start.is_none_or(|start| (start - want).abs() > 0.51) {
                    wrong.push(format!(
                        "{preset:?} {direction:?}, icons {icons}, checks {checks}: {label} at \
                         {start:?}, not {want}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// kde-breeze's text stands `menu.label_inset` from the item's left edge in a menu without
/// icons, the check column's room further in a menu with a checkable item (K41, K89: 16 and
/// 35); in a menu with an icon after the item's leading padding, the icon's room and the gap.
#[test]
fn a_menu_without_icons_starts_its_text_at_the_label_inset() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let inset = r.menu.label_inset.unwrap();
    let [_, room] = r.menu.check_column.unwrap();
    let [_, _, _, padding] = native_theme_egui::padding_of(&r.menu.item(WidgetState::NONE));
    let after_icon = r.menu.icon(WidgetState::NONE).size + r.menu.icon_text_gap;
    let icon = || {
        egui::Image::new(egui::ImageSource::Texture(egui::load::SizedTexture::new(
            egui::TextureId::default(),
            egui::Vec2::splat(16.0),
        )))
    };
    for (what, checkable, with_icon, want) in [
        ("plain", false, false, inset),
        ("checkable", true, false, inset + room),
        ("with an icon", false, true, padding.unwrap() + after_icon),
    ] {
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| {
            ui.set_width(300.0);
            let mut first = Item::new("Open");
            if with_icon {
                first = first.icon(icon());
            }
            let first = ui.add(first);
            let mut second = Item::new("Wrap");
            if checkable {
                second = second.checked(false);
            }
            ui.add(second);
            first
        };
        let _ = response(&ctx, at(0.0), add);
        let (out, item) = response(&ctx, at(0.1), add);
        let wrap = text_left(&out, "Wrap").unwrap();
        assert!(
            (wrap - item.rect.left() - want).abs() < 0.01,
            "{what}: {wrap} in an item from {}, want {want}",
            item.rect.left()
        );
    }
}

/// An image loader for the tests: an image whose URI ends in `wide` served wider than it is
/// tall, one ending in `tall` taller than wide, any other square, each as [`Shaped`] serves it.
struct ShapedByName;

impl ShapedByName {
    fn of(uri: &str) -> Shaped {
        let wide = if uri.ends_with("wide") {
            Some(true)
        } else if uri.ends_with("tall") {
            Some(false)
        } else {
            None
        };
        Shaped { wide }
    }
}

impl egui::load::ImageLoader for ShapedByName {
    fn id(&self) -> &'static str {
        "native_theme_egui_widgets::tests::menu::ShapedByName"
    }

    fn load(
        &self,
        ctx: &egui::Context,
        uri: &str,
        hint: egui::SizeHint,
    ) -> egui::load::ImageLoadResult {
        egui::load::ImageLoader::load(&Self::of(uri), ctx, uri, hint)
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        0
    }
}

/// An item lays its icon in the square of `menu.icon`'s size, the picture in its own shape in the
/// middle of it, as a `QMenu` reserves the icon's square: items with a square icon, one wider
/// than it is tall and one taller than wide ([`ShapedByName`]) are one size, their labels start
/// at one place, and each picture keeps the shape served, centred where the square one is. egui
/// lays an image in the size it fits to, so the label of an item whose icon is no square, an SF
/// Symbol's raster, started where that shape ended. Under kde-breeze, the items laid one under
/// the other as wide as the menu, as egui lays a menu's.
#[test]
fn an_items_icon_keeps_its_shape_in_its_square() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let ctx = installed(&theme);
    ctx.add_image_loader(std::sync::Arc::new(ShapedByName));
    let names = ["Square", "Wide", "Tall"];
    let boxes = Cell::new([egui::Rect::NOTHING; 3]);
    let add = |ui: &mut egui::Ui| {
        ui.set_width(300.0);
        let layout = egui::Layout::top_down_justified(egui::Align::Min);
        ui.with_layout(layout, |ui| {
            let mut rects = [egui::Rect::NOTHING; 3];
            for (rect, name) in rects.iter_mut().zip(names) {
                let uri = format!("test://{}", name.to_lowercase());
                *rect = ui.add(Item::new(name).icon(egui::Image::new(uri))).rect;
            }
            boxes.set(rects);
        })
        .response
    };
    let _ = response(&ctx, at(0.0), add);
    let _ = response(&ctx, at(0.1), add);
    let (out, _) = response(&ctx, at(0.2), add);
    let boxes = boxes.get();
    let mut misses = Vec::new();
    let starts = names.map(|name| text_left(&out, name));
    for (name, start) in names.iter().zip(starts) {
        match (start, starts[0]) {
            (Some(start), Some(square)) if (start - square).abs() < 0.01 => {}
            _ => misses.push(format!("{name}: the label at {start:?}, {starts:?}")),
        }
    }
    let pictures = boxes.map(|rect| pictures_in(&out, rect));
    let [square, wide, tall] = &pictures;
    misses.extend(keeps_its_shape("item", boxes, [square, wide, tall]));
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// An item's and a heading's text stated above the atlas's text size cap is drawn at the cap, as
/// every other text the atlas draws.
#[test]
fn an_items_and_a_headings_text_keep_under_the_cap() {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.menu.rules]]\nstates = []\nitem_label.size_px = 30000.0\n\n\
         [widgets.menu.section_label]\nsize_px = 30000.0\n",
    );
    let atlas = atlas_of(&theme, |c| c);
    let ctx = installed_atlas(&atlas);
    let (out, _) = response(&ctx, at(0.0), |ui| {
        ui.add(Item::new("Open"));
        menu::section(ui, "Recent")
    });
    let cap = atlas.text_size_cap().unwrap();
    assert!(cap < 30000.0, "{cap}");
    assert_eq!(text_size(&out, "Open"), Some(cap), "the item");
    assert_eq!(text_size(&out, "Recent"), Some(cap), "the heading");
}

/// A section heading is drawn in the family the atlas names for `menu.section_label`: under
/// kde-breeze, whose heading is at 700 over a 400 body, with a font plan of a face for the body
/// and one for the heading, the heading's text is in that `Name` family.
#[test]
fn a_heading_is_drawn_in_its_family() {
    use native_theme_egui::fonts::{FontBytes, FontPlan};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let own = egui::FontDefinitions::default();
    let bytes = |name: &str| FontBytes::Shared(std::sync::Arc::from(own.font_data[name].bytes()));
    let (body, label) = (&light.typography.body, &light.menu.section_label);
    assert_ne!(body.weight, label.weight);
    let plan = FontPlan::new()
        .face(&body.family, body.weight, body.style, bytes("Ubuntu-Light"))
        .face(&label.family, label.weight, label.style, bytes("Hack"));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(plan)
        .build()
        .unwrap();
    let family = atlas.font_family(label);
    assert!(matches!(family, egui::FontFamily::Name(_)), "{family:?}");
    let ctx = installed_atlas(&atlas);
    for time in [0.0, 0.1] {
        let _ = response(&ctx, at(time), |ui| menu::section(ui, "Recent"));
    }
    let (out, _) = response(&ctx, at(0.2), |ui| menu::section(ui, "Recent"));
    let drawn = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == "Recent" => t
            .galley
            .job
            .sections
            .first()
            .map(|s| s.format.font_id.family.clone()),
        _ => None,
    });
    assert_eq!(drawn, Some(family));
}

/// What a menu of a checked item `"Wrap"` and a submenu `"Recent"` shows in `direction`: the
/// rows, the indicator's box, the text's left and right edges, and the centre of the one arrow
/// in the submenu's row.
struct Shown {
    wrap: egui::Rect,
    indicator: egui::Rect,
    text: (f32, f32),
    sub: egui::Rect,
    arrow: egui::Pos2,
}

fn shown_in(direction: Direction) -> (Resolved, Shown) {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = theme.resolve(&ThemeContext::light().with_direction(direction));
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
    let rows = RefCell::new((egui::Rect::NOTHING, egui::Rect::NOTHING));
    let mut content = |ui: &mut egui::Ui| {
        let wrap = ui.add(Item::new("Wrap").checked(true)).rect;
        let (sub, _) = SubMenu::new("Recent").show(ui, |ui| ui.add(Item::new("One")));
        *rows.borrow_mut() = (wrap, sub.rect);
    };
    let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
    let (wrap, sub) = *rows.borrow();
    let part = r.checkbox.indicator(WidgetState::CHECKED);
    let fill = native_theme_egui::fill_of(&part, "checkbox.indicator.fill")
        .unwrap()
        .unwrap();
    let side = part.min_size[0].unwrap();
    let indicator = boxes(&out)
        .into_iter()
        .find(|s| s.fill == fill && (s.rect.width() - side).abs() < 0.5)
        .map(|s| s.rect)
        .unwrap();
    // the meshes inside the row: not the menu's shadow (the 0.8.3 spec, E10), which lies round
    // the whole panel
    let arrows: Vec<egui::Pos2> = flat(&out.shapes)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m.calc_bounds()),
            _ => None,
        })
        .filter(|bounds| sub.contains_rect(*bounds))
        .map(|bounds| bounds.center())
        .collect();
    let [arrow] = arrows.as_slice() else {
        panic!("one arrow in {sub:?}: {arrows:?}")
    };
    // the mark's bounds are not centred on its square: the square's centre is the drawn bounds'
    // moved by the mark's own offset, drawn at the origin turned alike
    let icon = r.menu.submenu_arrow(WidgetState::NONE);
    let turn = if direction == Direction::Rtl {
        std::f32::consts::FRAC_PI_2
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    let own = crate::marks::shape(
        &ctx,
        egui::Rect::from_center_size(egui::Pos2::ZERO, egui::Vec2::splat(icon.size)),
        r.marks.arrow.as_ref().unwrap(),
        turn,
        egui::Stroke::new(icon.stroke_width.unwrap(), egui::Color32::RED),
    )
    .unwrap();
    let offset = flat_shape(own)
        .into_iter()
        .find_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m.calc_bounds().center().to_vec2()),
            _ => None,
        })
        .unwrap();
    let arrow = *arrow - offset;
    let shown = Shown {
        wrap,
        indicator,
        text: (
            text_left(&out, "Wrap").unwrap(),
            text_right(&out, "Wrap").unwrap(),
        ),
        sub,
        arrow,
    };
    (r, shown)
}

/// The check column stands `menu.check_column[0]` from the leading edge, the text after it, and
/// the submenu's arrow is centred in `menu.arrow_column` at the trailing edge (K41, K43); from
/// right to left, the mirror image.
#[test]
fn the_check_column_and_the_arrow_mirror_from_right_to_left() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let (r, s) = shown_in(direction);
        let [at, _] = r.menu.check_column.unwrap();
        let [from, width] = r.menu.arrow_column.unwrap();
        let rtl = direction == Direction::Rtl;
        let (leading, trailing) = if rtl {
            (
                s.wrap.right() - s.indicator.right(),
                s.sub.right() - s.arrow.x,
            )
        } else {
            (s.indicator.left() - s.wrap.left(), s.arrow.x - s.sub.left())
        };
        assert!(
            (leading - at).abs() < 0.5,
            "{direction:?}: indicator {leading}"
        );
        let arrow = if rtl {
            s.arrow.x - s.sub.left()
        } else {
            s.sub.right() - s.arrow.x
        };
        assert!(
            (arrow - (from + 0.5 * width)).abs() < 0.5,
            "{direction:?}: arrow {arrow}"
        );
        assert!(
            trailing > 0.5 * s.sub.width(),
            "{direction:?}: the arrow trails"
        );
        if rtl {
            assert!(s.text.1 < s.indicator.left(), "{direction:?}: text");
        } else {
            assert!(s.text.0 > s.indicator.right(), "{direction:?}: text");
        }
    }
}

/// A menu none of whose items has a shortcut ends its widest item's text
/// `menu.trailing_padding_without_shortcuts` before its edge (K897, K899: 14), the item's trailing
/// padding where the theme states none (K874: 27), and an item with a shortcut that padding.
#[test]
fn a_menu_without_shortcuts_ends_its_items_in_their_own_room() {
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&kde);
    let [_, right, _, _] = native_theme_egui::padding_of(&r.menu.item(WidgetState::NONE));
    let right = right.unwrap();
    let room = r.menu.trailing_padding_without_shortcuts.unwrap();
    assert_eq!((room, right), (14.0, 27.0), "K897, K899, K874");
    let unstated = NtTheme::preset(Preset::KdeBreeze)
        .with_transform(|r| r.menu.trailing_padding_without_shortcuts = None);
    for (what, theme, shortcut, want) in [
        ("no shortcut", &kde, false, room),
        ("unstated", &unstated, false, right),
        ("a shortcut", &kde, true, right),
    ] {
        let ctx = installed(theme);
        let first = Cell::new(egui::Rect::NOTHING);
        // the widest item, its shortcut, where it has one, ending its row
        let mut content = |ui: &mut egui::Ui| {
            let item = Item::new("A much longer first item");
            let item = if shortcut { item.shortcut("X") } else { item };
            first.set(ui.add(item).rect);
            ui.add(Item::new("B"));
        };
        let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
        let last = if shortcut {
            "X"
        } else {
            "A much longer first item"
        };
        let end = text_right(&out, last).unwrap();
        // under the theme's width rule the room starts at the label's box as Qt lays it, up to a
        // few pixels past the text's end (K938)
        let end = match menu_width::natural(&ctx, &out, last) {
            Some(natural) if what == "no shortcut" => text_left(&out, last).unwrap() + natural,
            _ => end,
        };
        let gap = first.get().right() - end;
        assert!((gap - want).abs() < 0.5, "{what}: {gap}, want {want}");
    }
}

/// Where the first item is the longest and a checkable one follows it, the menu's sizing pass
/// already holds the check column's room: the first item's text ends inside its row's trailing
/// padding.
#[test]
fn an_item_before_the_first_checkable_one_keeps_its_room() {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    // a menu without shortcuts: its trailing room (K873)
    let right = r.menu.trailing_padding_without_shortcuts.unwrap();
    let ctx = installed(&theme);
    let first = Cell::new(egui::Rect::NOTHING);
    let mut content = |ui: &mut egui::Ui| {
        first.set(ui.add(Item::new("A much longer first item")).rect);
        ui.add(Item::new("Wrap").checked(true));
    };
    let (out, _) = opened(&ctx, &Cell::new(0.0), &mut content);
    let end = text_right(&out, "A much longer first item").unwrap();
    assert!(
        end <= first.get().right() - right + 0.5,
        "the text ends at {end}, the row at {:?}",
        first.get()
    );
}

/// kde-breeze's heading is `menu.section.min_height` high, its text `menu.section.padding`'s
/// side from the leading edge and centred below its top padding, and the separator's line from
/// `menu.section.gap` after the text's advance to the trailing padding, on the text's middle
/// (K89); from right to left, the mirror image.
#[test]
fn a_heading_stands_in_its_stated_room() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let r = theme.resolve(&ThemeContext::light().with_direction(direction));
        let s = r.menu.section.unwrap();
        let p = s.padding;
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let add = |ui: &mut egui::Ui| {
            ui.set_width(300.0);
            menu::section(ui, "Tools")
        };
        let (out, heading) = response(&ctx, at(0.0), add);
        let h = heading.rect;
        assert_eq!(h.height(), s.min_height, "{direction:?}: height");
        let (left, right) = (
            text_left(&out, "Tools").unwrap(),
            text_right(&out, "Tools").unwrap(),
        );
        let colour = native_theme_egui::fill_of(&r.menu.separator(WidgetState::NONE), "fill")
            .unwrap()
            .unwrap();
        let line = rects(&out)
            .into_iter()
            .find(|s| s.fill == colour)
            .unwrap()
            .rect;
        let middle = h.top() + p.top + 0.5 * (h.height() - p.top - p.bottom);
        assert!(
            (line.center().y - middle).abs() < 0.01,
            "{direction:?}: {line:?}"
        );
        if direction == Direction::Rtl {
            assert!((h.right() - p.right - right).abs() < 0.01, "{right}");
            assert!((left - s.gap - line.right()).abs() < 0.01, "{line:?}");
            assert!((line.left() - (h.left() + p.left)).abs() < 0.01);
        } else {
            assert!((left - (h.left() + p.left)).abs() < 0.01, "{left}");
            assert!((line.left() - (right + s.gap)).abs() < 0.01, "{line:?}");
            assert!((h.right() - p.right - line.right()).abs() < 0.01);
        }
    }
}

/// The frame a pass drew filled `fill` with a line, the largest.
pub(super) fn framed(
    out: &egui::FullOutput,
    fill: egui::Color32,
) -> Option<egui::epaint::RectShape> {
    rects(out)
        .into_iter()
        .filter(|s| s.fill == fill && s.stroke.width > 0.0)
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
}

/// kde-more.md K1200, K1206 (a composited KWin, Breeze light and dark): above
/// scale 1 Qt draws a menu's and a drop-down list's frame line 1 logical px wide, area
/// antialiased: at the top and left edges the first device pixel is the whole line, the next is
/// covered by the scale's fraction (0.245, 0.504, 0.748 light; 0.246, 0.500, 0.754 dark at
/// 1.25, 1.5 and 1.75), the third is the fill. kde-breeze's menu, opened from a bar, and its
/// drop-down's list, each in a window on X11 at a whole device pixel, are drawn so, within 0.02.
/// The bottom and right edges are not asserted (K1201): KWin shows Qt's last pixel
/// there translucent over its shadow, by where the window's device end falls, which no egui
/// popup lays (Qt's window is whole device pixels; egui's frame ends at its logical edge), and
/// neither popup laid here ends on a whole device pixel, where they would mirror the near ones.
#[test]
fn above_one_a_popups_frame_line_covers_its_edge_as_kwin_shows_qts() -> TestResult {
    use super::combo_list::{list_fill, qt_list_in};
    use super::pixels::{Picture, edge_cover};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let window = egui::pos2(77.0, 51.0);
    let mut content = |ui: &mut egui::Ui| {
        for words in ["Open", "Save as…", "Close"] {
            let _ = ui.add(Item::new(words));
        }
    };
    for dark in [false, true] {
        for (scale, fraction) in [(1.25_f32, 0.25_f32), (1.5, 0.5), (1.75, 0.75)] {
            let r = if dark {
                theme.resolve(&ThemeContext::dark())
            } else {
                light(&theme)
            };
            let still = || {
                let ctx = installed_still(&theme);
                if dark {
                    ctx.set_theme(egui::Theme::Dark);
                }
                ctx
            };
            let ctx = still();
            let fill = stated_fill(&r.menu.panel(WidgetState::NONE)).ok_or("no menu fill")?;
            let mut time = 0.0;
            let mut tick = |events: Vec<egui::Event>| {
                time += 0.25;
                on_x11(at_with(time, events), (scale, window))
            };
            let (_, title) = bar(&ctx, tick(vec![]), &mut content);
            let centre = title.rect.center();
            let _ = bar(&ctx, tick(button(centre, true)), &mut content);
            let _ = bar(&ctx, tick(button(centre, false)), &mut content);
            let _ = bar(&ctx, tick(moved(egui::pos2(300.0, 250.0))), &mut content);
            let (menu, _) = bar(&ctx, tick(vec![]), &mut content);
            let list_ctx = still();
            // five rows: the left edge is read at the middle row, not the selected second
            let (list, _, _, _) = qt_list_in(&list_ctx, scale, (120.0, 5, "Row"), false);
            let drawn = [
                ("menu", ctx, menu, fill),
                ("list", list_ctx, list, list_fill(&r)?),
            ];
            for (kind, ctx, out, fill) in drawn {
                let case = format!("{kind}, dark {dark}, {scale}");
                let frame = framed(&out, fill).ok_or(format!("{case}: no frame"))?;
                let ground = ctx.global_style().visuals.panel_fill;
                let cover = edge_cover(&Picture::of(&ctx, out.shapes), ground, &frame);
                let want = [1.0, fraction, 0.0];
                for (edge, got) in ["top", "left"].iter().zip(&cover) {
                    assert!(
                        got.iter().zip(want).all(|(g, w)| (g - w).abs() <= 0.02),
                        "{case}, {edge}: covered {got:?}, want {want:?} ({:?})",
                        frame.rect
                    );
                }
            }
        }
    }
    Ok(())
}

/// The rectangle of the `Foreground` area holding `at`, the smallest.
fn area_holding(ctx: &egui::Context, at: egui::Pos2) -> Option<egui::Rect> {
    ctx.memory(|m| {
        m.layer_ids()
            .filter(|layer| layer.order == egui::Order::Foreground)
            .filter_map(|layer| m.area_rect(layer.id))
            .filter(|rect| rect.contains(at))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
    })
}

/// kde-more.md K408, K410 (the ruling on popups below 1): below scale 1 under kde-breeze, which
/// states `layout.popup_placement` `GlobalRounded`, Qt lays a popup `r(s × L)` device pixels on
/// each axis (`PopupPlacement::device_size`), `L` its natural size. A menu opened from a bar, in
/// a window on X11 at a whole device pixel, of entries of several widths, is drawn that size at
/// 0.5, 0.6, 0.7 and 0.75, `L` the size egui lays its area at.
#[test]
fn below_one_a_menus_frame_is_qts_rounding_of_its_size() -> TestResult {
    use native_theme_egui::native_theme::PopupPlacement;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let fill = stated_fill(&light(&theme).menu.panel(WidgetState::NONE)).ok_or("no menu fill")?;
    let window = egui::pos2(77.0, 51.0);
    let entries: [&[&str]; 4] = [
        &["Open"],
        &["Open", "Save as…", "Close"],
        &["New window", "Print preview", "Quit"],
        &["A rather longer entry of a menu", "B", "C", "D", "E"],
    ];
    let mut wrong = Vec::new();
    let mut seen = 0;
    for scale in [0.5_f32, 0.6, 0.7, 0.75] {
        for labels in entries {
            let ctx = installed_still(&theme);
            let mut content = |ui: &mut egui::Ui| {
                for words in labels {
                    let _ = ui.add(Item::new(*words));
                }
            };
            let mut time = 0.0;
            let mut tick = |events: Vec<egui::Event>| {
                time += 0.25;
                on_x11(at_with(time, events), (scale, window))
            };
            let (_, title) = bar(&ctx, tick(vec![]), &mut content);
            let centre = title.rect.center();
            let _ = bar(&ctx, tick(button(centre, true)), &mut content);
            let _ = bar(&ctx, tick(button(centre, false)), &mut content);
            let _ = bar(&ctx, tick(moved(egui::pos2(300.0, 250.0))), &mut content);
            let _ = bar(&ctx, tick(vec![]), &mut content);
            let (out, _) = bar(&ctx, tick(vec![]), &mut content);
            let case = format!("{scale} {labels:?}");
            let frame = framed(&out, fill).ok_or(format!("{case}: no menu frame"))?;
            let area = area_holding(&ctx, frame.rect.center()).ok_or(format!("{case}: no area"))?;
            let device = |a: f32, b: f32| (b * scale).round() - (a * scale).round();
            let drawn = egui::vec2(
                device(frame.rect.left(), frame.rect.right()),
                device(frame.rect.top(), frame.rect.bottom()),
            );
            let size = |v| PopupPlacement::GlobalRounded.device_size(scale, v);
            let want = size(area.width())
                .zip(size(area.height()))
                .map(|(x, y)| egui::vec2(x, y))
                .ok_or(format!("{case}: no device size"))?;
            seen += 1;
            if drawn != want {
                wrong.push(format!(
                    "{case}: drawn {drawn:?}, want {want:?} (laid {:?}, frame {:?})",
                    area.size(),
                    frame.rect
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {seen}: {wrong:#?}", wrong.len());
    Ok(())
}
