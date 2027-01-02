//! E3: the drop-down's open list ([`ComboBox`], [`combo_box::row`]).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::native_theme::WidgetState;

use crate::combo_box;

/// The rows of the last pass of a drop-down, by their index: each row's rectangle, where it was
/// drawn; the style the open list laid them in, in the last pass it was open; and the clock, a
/// quarter of a second on at each pass, so that a popup's fade in is over in the pass after it
/// opens and a press and its release are a click; `stock` where the drop-down is egui's own
/// `ComboBox`.
#[derive(Default)]
struct Rows {
    rects: RefCell<Vec<egui::Rect>>,
    style: RefCell<Option<std::sync::Arc<egui::Style>>>,
    clock: Cell<f64>,
    stock: bool,
}

impl Rows {
    fn borrow(&self) -> std::cell::Ref<'_, Vec<egui::Rect>> {
        self.rects.borrow()
    }
}

/// A pass of the drop-down `"list"` of `n` rows drawn by [`combo_box::row`], `chosen` chosen;
/// the drop-down's response, the rows' rectangles in `rows` while it is open.
fn list(
    ctx: &egui::Context,
    mut input: egui::RawInput,
    (n, chosen): (usize, usize),
    rows: &Rows,
) -> (egui::FullOutput, egui::Response) {
    rows.rects.borrow_mut().clear();
    rows.clock.set(rows.clock.get() + 0.25);
    input.time = Some(rows.clock.get());
    let add = |ui: &mut egui::Ui| {
        *rows.style.borrow_mut() = Some(std::sync::Arc::clone(ui.style()));
        for i in 0..n {
            let r = combo_box::row(ui, i == chosen, format!("Row {i}"));
            rows.rects.borrow_mut().push(r.rect);
        }
    };
    response(ctx, input, |ui| {
        if rows.stock {
            egui::ComboBox::from_id_salt("list")
                .selected_text(format!("Row {chosen}"))
                .show_ui(ui, add)
                .response
        } else {
            ComboBox::from_id_salt("list")
                .selected_text(format!("Row {chosen}"))
                .show_ui(ui, add)
                .response
        }
    })
}

/// The rows drawn in `fill`, the current row's: the painted rects of that fill as wide as a row.
fn highlighted(out: &egui::FullOutput, fill: egui::Color32, rows: &Rows) -> Vec<egui::Rect> {
    let width = rows.borrow().first().map_or(0.0, |r| r.width());
    rects(out)
        .into_iter()
        .filter(|s| s.fill == fill && (s.rect.width() - width).abs() < 1.5)
        .map(|s| s.rect)
        .collect()
}

/// The open list's rectangle, its `Area`'s.
fn popup_rect(ctx: &egui::Context) -> Option<egui::Rect> {
    ctx.memory(|m| {
        m.areas()
            .visible_layer_ids()
            .into_iter()
            .filter(|l| l.order == egui::Order::Foreground)
            .find_map(|l| m.area_rect(l.id))
    })
}

/// kde-breeze light's current row: `combo_box.item(HOVER)`'s fill.
fn current_fill() -> Result<egui::Color32, String> {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    native_theme_egui::fill_of(
        &r.combo_box.item(WidgetState::HOVER),
        "combo_box.item(HOVER).fill",
    )
    .map_err(|e| format!("{e:?}"))?
    .ok_or_else(|| "kde-breeze states no combo_box.item(HOVER).fill".to_string())
}

/// Open the list: a click on the drop-down, then two passes, the popup's sizing pass and its
/// first drawn one.
fn open(ctx: &egui::Context, shape: (usize, usize), rows: &Rows) -> egui::FullOutput {
    let (_, combo) = list(ctx, idle(), shape, rows);
    let centre = combo.rect.center();
    let _ = list(ctx, pointer(centre, true), shape, rows);
    let _ = list(ctx, pointer(centre, false), shape, rows);
    let _ = list(ctx, idle(), shape, rows);
    list(ctx, idle(), shape, rows).0
}

/// A list opened shows the chosen row current, one row only and over the list's line; the row
/// the pointer is on becomes the current one, and stays when the pointer leaves the list; the
/// list opened again shows the chosen one (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
/// K132).
#[test]
fn the_list_has_one_current_row() -> TestResult {
    one_current_row(false)
}

/// [`combo_box::row`] in egui's own `ComboBox`: the list opened again shows the chosen row too.
#[test]
fn the_list_of_a_stock_combo_box_has_one_current_row() -> TestResult {
    one_current_row(true)
}

fn one_current_row(stock: bool) -> TestResult {
    let fill = current_fill()?;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let rows = Rows {
        stock,
        ..Rows::default()
    };
    let shape = (6, 3);
    let out = open(&ctx, shape, &rows);
    let chosen = rows.borrow()[3];
    assert_eq!(highlighted(&out, fill, &rows), vec![chosen], "opened");
    // over the line: the list's padding is -1 and its line 1 (K131), so the row starts at the
    // list's outer edge; egui's own drop-down keeps its own padding
    let popup = popup_rect(&ctx).ok_or("no popup")?;
    assert!(
        stock || (chosen.left() - popup.left()).abs() < 0.5,
        "{chosen:?} in {popup:?}"
    );
    // the pointer on another row
    let other = rows.borrow()[1];
    let _ = list(&ctx, moved(other.center()), shape, &rows);
    let (out, _) = list(&ctx, idle(), shape, &rows);
    assert_eq!(
        highlighted(&out, fill, &rows),
        vec![other],
        "the pointer's row"
    );
    // the pointer off the list: the row stays the current one
    let _ = list(
        &ctx,
        moved(egui::pos2(popup.right() + 40.0, popup.bottom() + 40.0)),
        shape,
        &rows,
    );
    let (out, _) = list(&ctx, idle(), shape, &rows);
    assert_eq!(highlighted(&out, fill, &rows), vec![other], "left");
    // closed by Escape, opened again: the chosen row
    let escape = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    };
    let _ = list(&ctx, escape, shape, &rows);
    let _ = list(&ctx, idle(), shape, &rows);
    assert!(popup_rect(&ctx).is_none(), "closed");
    let out = open(&ctx, shape, &rows);
    let chosen = rows.borrow()[3];
    assert_eq!(highlighted(&out, fill, &rows), vec![chosen], "opened again");
    Ok(())
}

/// The keys that move the focus in a list of rows the application adds, or of colours, move its
/// one current row, which Enter chooses: a pointer at rest does not take it back, and one that
/// moves to another row takes the focus along.
#[test]
fn the_current_row_goes_with_the_focus() -> TestResult {
    let color = |n: u8| egui::Color32::from_rgb(40 + n, 0, 0);
    for colors in [false, true] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let r = light(&theme);
        let ctx = installed(&theme);
        let rows = RefCell::new(Vec::<(egui::Id, egui::Rect)>::new());
        let (clock, chosen) = (Cell::new(0.0), Cell::new(3));
        let frame = |mut input: egui::RawInput| {
            clock.set(clock.get() + 0.25);
            input.time = Some(clock.get());
            input.focused = true;
            rows.borrow_mut().clear();
            response(&ctx, input, |ui| {
                let combo = ComboBox::from_id_salt("focus").selected_text("Row");
                let shown = combo.show_ui(ui, |ui| {
                    for n in 0..6_u8 {
                        let on = chosen.get() == n;
                        let row = if colors {
                            combo_box::color_row(ui, on, color(n))
                        } else {
                            combo_box::row(ui, on, format!("Row {n}"))
                        };
                        rows.borrow_mut().push((row.id, row.rect));
                        if row.clicked() {
                            chosen.set(n);
                            ui.close();
                        }
                    }
                });
                shown.response
            })
        };
        let key = |key| egui::RawInput {
            events: [true, false]
                .map(|pressed| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
                .into(),
            ..idle()
        };
        let fills = if colors {
            let chosen = WidgetState::SELECTED;
            [chosen, chosen | WidgetState::HOVER]
                .map(|state| native_theme_egui::fill_of(&r.list.highlight(state), "fill").ok())
                .map(Option::flatten)
        } else {
            [Some(current_fill()?); 2]
        };
        // the rows with a highlight of the current row's fill
        let current = |out: &egui::FullOutput| -> Vec<usize> {
            let drawn = rects(out);
            let of = |(n, (_, row)): (usize, &(egui::Id, egui::Rect))| {
                let lit = |s: &&egui::epaint::RectShape| {
                    fills.contains(&Some(s.fill))
                        && s.rect.width() > 0.8 * row.width()
                        && row.expand(1.5).contains_rect(s.rect)
                };
                drawn.iter().find(lit).map(|_| n)
            };
            rows.borrow().iter().enumerate().filter_map(of).collect()
        };
        let settled = || {
            let _ = frame(idle());
            let _ = frame(idle());
            current(&frame(idle()).0)
        };
        let field = frame(idle()).1;
        ctx.memory_mut(|m| m.request_focus(field.id));
        let _ = frame(idle());
        let _ = frame(key(egui::Key::F4));
        assert_eq!(settled(), [3], "{colors}: the chosen row");
        let at = |n: usize| rows.borrow().get(n).copied().ok_or("no row");
        let _ = frame(moved(at(5)?.1.center()));
        assert_eq!(settled(), [5], "{colors}: the pointer's row");
        ctx.memory_mut(|m| m.request_focus(at(1).map_or(egui::Id::NULL, |row| row.0)));
        assert_eq!(settled(), [1], "{colors}: the focused row");
        let _ = frame(key(egui::Key::ArrowDown));
        assert_eq!(settled(), [2], "{colors}: Down");
        let _ = frame(moved(at(4)?.1.center()));
        assert_eq!(settled(), [4], "{colors}: the pointer moves");
        assert_eq!(ctx.memory(|m| m.focused()), Some(at(4)?.0), "{colors}");
        let _ = frame(key(egui::Key::ArrowUp));
        assert_eq!(settled(), [3], "{colors}: Up");
        let _ = frame(key(egui::Key::ArrowUp));
        let _ = settled();
        let _ = frame(key(egui::Key::Enter));
        assert_eq!(chosen.get(), 2, "{colors}: Enter");
    }
    Ok(())
}

/// A list of twelve rows shows ten,`combo_box.max_rows`, kde-breeze's (K132), each row as tall
/// as its padding and text make it.
#[test]
fn a_list_shows_its_max_rows() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let max = r
        .combo_box
        .max_rows
        .ok_or("kde-breeze states no max_rows")?;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let rows = Rows::default();
    let _ = open(&ctx, (12, 0), &rows);
    let popup = popup_rect(&ctx).ok_or("no popup")?;
    let shown = rows
        .borrow()
        .iter()
        .filter(|row| row.bottom() <= popup.bottom() + 0.5)
        .count();
    assert_eq!(shown, max as usize, "{popup:?} {:?}", rows.borrow());
    Ok(())
}

/// Where the theme states the list or its row, the list's frame is `combo_box.list(NONE)`'s
/// line; where the list states no line it is framed as the theme's menus are, `menu.panel(NONE)`'s
/// line, else `popover.panel`'s (kde-breeze; ios-13 with its list's padding stated). Where the
/// theme states neither (ios-13), the list is framed as before 0.8.3, in the drop-down's own
/// popup line, `Role::ComboBox`'s `window_stroke`: the 0.8.3 spec's E3 keeps such a list as it
/// was, where 0.8.3 at first framed every theme's list as its menus.
#[test]
fn the_list_is_framed_as_stated() -> TestResult {
    use native_theme_egui::native_theme::{ComboBoxRule, Edges, PartPatch, ThemePatch};
    let padded = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let padded = NtTheme::preset(Preset::Ios13).with_patch(ThemePatch::new().combo_box(padded));
    for (name, theme, stated) in [
        ("kde-breeze", NtTheme::preset(Preset::KdeBreeze), true),
        ("ios-13, its list's padding stated", padded, true),
        ("ios-13", NtTheme::preset(Preset::Ios13), false),
    ] {
        let r = light(&theme);
        let list = r.combo_box.list(WidgetState::NONE);
        let states =
            !list.stated.is_empty() || !r.combo_box.item(WidgetState::HOVER).stated.is_empty();
        assert_eq!(
            states, stated,
            "{name}: the list or its row stated, the case"
        );
        let want = if stated {
            let menu = r.menu.panel(WidgetState::NONE);
            let line = [&list, &menu, &r.popover.panel]
                .into_iter()
                .find(|p| {
                    p.stated
                        .contains(native_theme_egui::native_theme::PartStated::STROKE)
                })
                .ok_or(format!("{name} states no line"))?;
            native_theme_egui::stroke_color_of(line).ok_or("no colour")?
        } else {
            let mut own = egui::Style::default();
            atlas_of(&theme, |c| c)
                .role_modifier(egui::Theme::Light, Role::ComboBox, RoleVariant::Normal)
                .apply(&mut own);
            own.visuals.window_stroke.color
        };
        let ctx = installed(&theme);
        let rows = Rows::default();
        let out = open(&ctx, (3, 0), &rows);
        let popup = popup_rect(&ctx).ok_or("no popup")?;
        let framed = rects(&out).into_iter().any(|s| {
            s.stroke.color == want
                && (s.rect.left() - popup.left()).abs() < 1.5
                && s.rect.width() > 0.5 * popup.width()
        });
        assert!(framed, "{name}: no frame in {want:?} at {popup:?}");
    }
    Ok(())
}

/// The 0.8.3 spec's E3, the drop-down's list: where the theme states `combo_box.list` or
/// `combo_box.item` (kde-breeze), the open list is laid in `Role::ComboBoxList`, its rows with
/// no gap between them; where it states neither (material-3, ios-13), in the drop-down's own
/// `Role::ComboBox`, as before 0.8.3: each row at least as tall as the field
/// (`combo_box.field(NONE).min_size[1]`), padded as the field, the base style's gap between rows
/// and its popup frame.
#[test]
fn the_list_is_the_drop_downs_own_where_the_theme_states_no_list() -> TestResult {
    for (preset, stated) in [
        (Preset::KdeBreeze, true),
        (Preset::Material3, false),
        (Preset::Ios13, false),
    ] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let states = !r.combo_box.list(WidgetState::NONE).stated.is_empty()
            || !r.combo_box.item(WidgetState::HOVER).stated.is_empty();
        assert_eq!(
            states, stated,
            "{preset:?}: the list or its row stated, the case"
        );
        let atlas = atlas_of(&theme, |c| c);
        let role = if stated {
            Role::ComboBoxList
        } else {
            Role::ComboBox
        };
        let mut want = egui::Style::default();
        atlas
            .role_modifier(egui::Theme::Light, role, RoleVariant::Normal)
            .apply(&mut want);
        let ctx = installed_atlas(&atlas);
        let rows = Rows::default();
        let _ = open(&ctx, (3, 0), &rows);
        let got = rows.style.borrow().clone();
        let got = got.ok_or(format!("{preset:?}: the list is not open"))?;
        let (s, w) = (&got.spacing, &want.spacing);
        assert_eq!(s.item_spacing, w.item_spacing, "{preset:?}: the gap");
        assert_eq!(
            s.button_padding, w.button_padding,
            "{preset:?}: a row's padding"
        );
        assert_eq!(
            s.interact_size.y, w.interact_size.y,
            "{preset:?}: a row's least height"
        );
        assert_eq!(
            s.menu_margin, w.menu_margin,
            "{preset:?}: the frame's padding"
        );
        let (v, w) = (&got.visuals, &want.visuals);
        assert_eq!(
            v.window_stroke, w.window_stroke,
            "{preset:?}: the frame's line"
        );
        assert_eq!(
            v.menu_corner_radius, w.menu_corner_radius,
            "{preset:?}: the frame's corners"
        );
        let drawn = rows.borrow();
        let [first, second, ..] = drawn.as_slice() else {
            return Err(format!("{preset:?}: {} rows drawn", drawn.len()).into());
        };
        let gap = second.top() - first.bottom();
        if stated {
            assert!(gap.abs() < 0.5, "{preset:?}: the rows {gap} apart");
            continue;
        }
        let field = r.combo_box.field(WidgetState::NONE).min_size[1];
        let field = field.ok_or(format!("{preset:?} states no least height of the field"))?;
        for row in drawn.iter() {
            assert!(
                row.height() >= field - 0.01,
                "{preset:?}: a row {} tall, the field at least {field}",
                row.height()
            );
        }
        let base = want.spacing.item_spacing.y;
        assert!(
            (gap - base).abs() < 0.5,
            "{preset:?}: the rows {gap} apart, the base style's gap {base}"
        );
    }
    Ok(())
}

/// kde-more.md K304 (M27): the picture of a disabled row is Qt's `Disabled` icon, the icon's
/// ink in greys at half its alpha, whose farthest colour, a themed icon's full ink at rest, is
/// #88898a on dark's #141618 and #929292 on light's #ffffff, within 1 a channel: a disabled
/// [`combo_box::row`] given its picture in `list.item_icon(DISABLED)`'s ink, the greys the
/// caller loads (`native_theme::icons::gray_icon`), draws it at that icon's opacity once,
/// with egui's own fade of a disabled `Ui` not laid over it again.
#[test]
fn a_disabled_rows_picture_is_qts_disabled_icon() -> TestResult {
    use super::pixels::Picture;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, context, ground, want) in [
        (
            egui::Theme::Dark,
            ThemeContext::dark(),
            [0x14, 0x16, 0x18],
            [0x88, 0x89, 0x8a],
        ),
        (
            egui::Theme::Light,
            ThemeContext::light(),
            [0xff; 3],
            [0x92; 3],
        ),
    ] {
        let r = theme.resolve(&context);
        let ink = crate::reads::icon_ink(&r.list.item_icon(WidgetState::DISABLED))
            .ok_or("kde-breeze states no disabled row icon's colour")?;
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let ground = egui::Color32::from_rgb(ground[0], ground[1], ground[2]);
        let mut drawn = None;
        let out = pass(&ctx, idle(), |ui| {
            egui::Frame::new().fill(ground).show(ui, |ui| {
                ui.add_enabled_ui(false, |ui| {
                    let picture = egui::Image::new(egui::load::SizedTexture::new(
                        egui::TextureId::default(),
                        egui::vec2(16.0, 16.0),
                    ))
                    .tint(ink);
                    drawn = Some(combo_box::row(ui, false, (picture, "Icon")));
                });
            });
        });
        let row = drawn.ok_or("the pass ran")?;
        let image = rects(&out)
            .into_iter()
            .find(|s| s.brush.is_some() && row.rect.contains_rect(s.rect))
            .ok_or("no picture in the row")?;
        let got = Picture::of(&ctx, out.shapes).at(ground, image.rect.center());
        let apart = [got.r(), got.g(), got.b()]
            .iter()
            .zip(want)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(u8::MAX);
        assert!(apart <= 1, "{scheme:?}: the picture {got:?}, ink {ink:?}");
    }
    Ok(())
}

/// Under kde-breeze, which states `layout.popup_placement` `GlobalRounded`, the open list of the
/// crate's editable drop-down lands where KDE's Qt puts a popup on X11 (K558): below the field,
/// from its bottom left corner, `r(s × (r(W / s) + o)) − W` from the window's device place W.
#[test]
fn the_editable_drop_downs_list_lands_where_kdes_qt_puts_a_popup() -> TestResult {
    let mut apart = 0_u32;
    for (scale, window) in X11_WINDOWS {
        let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
        let mut words = "Row 1".to_owned();
        let mut frame = |input| {
            response(&ctx, on_x11(input, (scale, window)), |ui| {
                ComboBox::from_id_salt("edit")
                    .width(150.0)
                    .show_editable(ui, &mut words, 5, |n| format!("Row {n}"))
                    .response
            })
        };
        let (_, field) = frame(idle());
        ctx.memory_mut(|m| m.request_focus(field.id));
        let _ = frame(idle());
        let _ = frame(pressed(egui::Key::F4));
        for _ in 0..4 {
            let _ = frame(idle());
        }
        let (_, field) = frame(idle());
        let list = field.id.with("popup");
        assert!(
            egui::Popup::is_id_open(&ctx, list),
            "{scale}: the list opened"
        );
        let drawn = drawn_at(&ctx, list, scale).ok_or("no list")?;
        // K909: its top 1 over the widget's bottom
        let o = field.interact_rect.left_bottom() - egui::vec2(0.0, 1.0);
        let want = kde_place(scale, window, o);
        assert_eq!(drawn, want, "{scale} {window:?}: o {o:?}");
        apart += u32::from(want != egui::pos2((scale * o.x).round(), (scale * o.y).round()));
    }
    assert!(apart > 0, "KDE's place and egui's agree in every case");
    Ok(())
}

/// Under kde-breeze, which states `layout.popup_placement` `GlobalRounded`, the open list of the
/// crate's drop-down lands where KDE's Qt puts a popup on X11 (K558), the window at device
/// (76, 50) at 0.75 and (128, 83) at 1.25 (K558's placements): its device column and row from
/// the window's are `r(s × (r(W / s) + o)) − W`, `o` its place below the drop-down, egui's own
/// before it rounds it. egui's own `ComboBox`'s list is not moved: the crate does not lay it.
#[test]
fn the_open_list_lands_where_kdes_qt_puts_a_popup() -> TestResult {
    let r = |v: f32| (v + 0.5).floor();
    let mut apart = 0_u32;
    for (scale, window) in [
        (0.75_f32, egui::pos2(76.0, 50.0)),
        (1.25, egui::pos2(128.0, 83.0)),
    ] {
        for stock in [false, true] {
            let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
            let rows = Rows {
                stock,
                ..Default::default()
            };
            let at_window = |mut input: egui::RawInput| {
                if let Some(root) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
                    root.native_pixels_per_point = Some(scale);
                    root.inner_rect = Some(egui::Rect::from_min_size(
                        (window.to_vec2() / scale).to_pos2(),
                        egui::vec2(400.0, 300.0),
                    ));
                }
                input
            };
            let shape = (3, 0);
            let (_, combo) = list(&ctx, at_window(idle()), shape, &rows);
            let centre = combo.rect.center();
            let _ = list(&ctx, at_window(pointer(centre, true)), shape, &rows);
            let _ = list(&ctx, at_window(pointer(centre, false)), shape, &rows);
            let _ = list(&ctx, at_window(idle()), shape, &rows);
            let (_, combo) = list(&ctx, at_window(idle()), shape, &rows);
            let drawn = popup_rect(&ctx).ok_or("the list is not open")?;
            let layer = egui::LayerId::new(egui::Order::Foreground, combo.id.with("popup"));
            let by = ctx
                .layer_transform_to_global(layer)
                .map_or(egui::Vec2::ZERO, |t| t.translation);
            let device = |v: f32| (v * scale).round();
            let at = egui::pos2(device(drawn.min.x + by.x), device(drawn.min.y + by.y));
            // K909: the crate's at the widget's side, 1 beside the frame's
            let side = if stock { 0.0 } else { 1.0 };
            let o = combo.rect.left_bottom() - egui::vec2(side, 0.0);
            let kde = egui::pos2(
                r(scale * (r(window.x / scale) + o.x)) - window.x,
                r(scale * (r(window.y / scale) + o.y)) - window.y,
            );
            let own = egui::pos2(device(o.x), device(o.y));
            let want = if stock { own } else { kde };
            assert_eq!(
                at, want,
                "{scale}, egui's own {stock}: o {o:?}, drawn {drawn:?}"
            );
            apart += u32::from(kde != own);
        }
    }
    assert!(
        apart > 0,
        "KDE's place and egui's agree in every case: the test proves nothing"
    );
    Ok(())
}

/// A row's text is the drop-down's own, `combo_box.item_label` in the row's state, which
/// kde-breeze states (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132), not the
/// list's `list.item_label`; a colour a theme states there is every row's.
#[test]
fn a_rows_text_is_the_drop_downs_own() -> TestResult {
    let patch = "[[widgets.combo_box.rules]]\nstates = []\nitem_label.color = \"#ff0000\"\n";
    let red = egui::Color32::from_rgb(255, 0, 0);
    for (theme, stated) in [
        (NtTheme::preset(Preset::KdeBreeze), None),
        (patched_theme(Preset::KdeBreeze, patch), Some(red)),
    ] {
        let r = light(&theme);
        let ctx = installed(&theme);
        let rows = Rows::default();
        let out = open(&ctx, (3, 1), &rows);
        for (i, state) in [
            (0, WidgetState::NONE),
            (1, WidgetState::HOVER),
            (2, WidgetState::NONE),
        ] {
            let own = r.combo_box.item_label(state);
            assert!(!own.stated.is_empty(), "kde-breeze states the rows' text");
            let want = crate::reads::text_color_of(&own);
            if stated.is_some() {
                // the patch's colour, which no `list.item_label` holds
                assert_eq!(want, stated, "the patch reaches combo_box.item_label");
            }
            let words = format!("Row {i}");
            // the list's row, drawn over the field, which shows the chosen row's text too
            let got = flat(&out.shapes)
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Text(text) if text.galley.text() == words => {
                        Some(text.override_text_color.unwrap_or(text.fallback_color))
                    }
                    _ => None,
                })
                .next_back();
            assert_eq!(got, want, "{words}, {stated:?}");
        }
    }
    Ok(())
}

/// The chosen row is drawn in the fill the theme states for it, at rest and under the pointer
/// (windows-11's `combo_box.item(SELECTED)` and `(HOVER|SELECTED)`). Asked without `SELECTED` it
/// was the hovered row's fill at rest and under the pointer.
#[test]
fn the_chosen_row_has_its_own_fill_at_rest_and_under_the_pointer() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let r = light(&theme);
    let fill = |state: WidgetState| {
        crate::reads::fill_of(&r.combo_box.item(state), "combo_box.item.fill")
            .ok()
            .flatten()
    };
    let (chosen, hover) = (WidgetState::SELECTED, WidgetState::HOVER);
    assert_ne!(fill(hover | chosen), fill(hover), "the case");
    let ctx = installed_still(&theme);
    let show = |input| response(&ctx, input, |ui| combo_box::row(ui, true, "Row"));
    let (_, row) = show(idle());
    for (input, state) in [(idle(), chosen), (moved(row.rect.center()), hover | chosen)] {
        let _ = show(input.clone());
        let (out, _) = show(input);
        let want = fill(state).ok_or(format!("no fill at {state:?}"))?;
        let drawn: Vec<_> = rects(&out).into_iter().map(|rect| rect.fill).collect();
        assert!(drawn.contains(&want), "{state:?}: {want:?} in {drawn:?}");
    }
    Ok(())
}

/// The chosen row at rest where the theme states the list and no fill of its rows (ios-13 with a
/// stated padding of its rows) is in egui's own fill of what is chosen (spec §10, rule 0), and where it
/// states that they have none (adwaita, GN-83.6) in no fill. Without the first half the list would
/// not show which row is chosen.
#[test]
fn a_chosen_row_without_a_stated_fill_has_eguis_own_at_rest() -> TestResult {
    let patch = "[[widgets.combo_box.rules]]\nstates = []\n\
                 item.padding = { top = 4.0, right = 4.0, bottom = 4.0, left = 4.0 }\n";
    for (theme, filled) in [
        (patched_theme(Preset::Ios13, patch), true),
        (NtTheme::preset(Preset::Adwaita), false),
    ] {
        let r = light(&theme);
        let item = r.combo_box.item(WidgetState::SELECTED);
        assert!(!item.stated.is_empty(), "the case");
        let fill = crate::reads::fill_of(&item, "combo_box.item.fill").map_err(|_| "a fill")?;
        let none = (!filled).then_some(egui::Color32::TRANSPARENT);
        assert_eq!(fill, none, "the case");
        let ctx = installed_still(&theme);
        let own = ctx.style_of(egui::Theme::Light).visuals.selection.bg_fill;
        let (out, _) = response(&ctx, idle(), |ui| combo_box::row(ui, true, "Row"));
        let drawn = rects(&out).into_iter().any(|rect| rect.fill == own);
        assert_eq!(drawn, filled, "{own:?}");
    }
    Ok(())
}

/// The open list's rows are `combo_box.item` and their text `combo_box.item_label` alone, no
/// list view's row, highlight or label under them (kde-more.md K862: the popup's rows are no
/// list view's): kde-breeze's rows hold nothing its item leaves unstated, and where a theme
/// states the drop-down's list alone (ios-13 with that list's padding, whose list view states
/// its rows and their text) every row is egui's own.
#[test]
fn the_lists_rows_are_the_drop_downs_items_alone() -> TestResult {
    use native_theme_egui::native_theme::PartStated;
    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::HOVER | WidgetState::PRESSED,
        WidgetState::DISABLED,
    ];
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    for state in states {
        let item = r.combo_box.item(state);
        let look = combo_box::RowLook::of(&r, state, &mut Vec::new());
        let unstated = |bit: PartStated| !item.stated.contains(bit);
        if unstated(PartStated::FILL) {
            assert_eq!(look.fill, None, "kde-breeze's fill at {state:?}");
        }
        if unstated(PartStated::STROKE) {
            assert_eq!(
                (look.line, look.width),
                (None, None),
                "its line at {state:?}"
            );
        }
        if unstated(PartStated::CORNERS) {
            assert_eq!(look.radius, None, "its corners at {state:?}");
        }
        let text = crate::reads::text_color_of(&r.combo_box.item_label(state));
        assert_eq!(look.text, text, "its text at {state:?}");
    }
    use native_theme_egui::native_theme::{ComboBoxRule, Edges, PartPatch, ThemePatch};
    let list = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let r = light(&NtTheme::preset(Preset::Ios13).with_patch(ThemePatch::new().combo_box(list)));
    for state in states {
        assert!(
            r.combo_box.item(state).stated.is_empty()
                && r.combo_box.item_label(state).stated.is_empty(),
            "ios-13 states no drop-down row at {state:?}"
        );
        let list = (!r.list.row(state).stated.is_empty()
            || !r.list.highlight(state).stated.is_empty())
            || !r.list.item_label(state).stated.is_empty();
        assert!(list, "ios-13's list view states its rows at {state:?}");
        let look = combo_box::RowLook::of(&r, state, &mut Vec::new());
        assert_eq!(
            look,
            combo_box::RowLook::default(),
            "egui's own row at {state:?}"
        );
    }
    Ok(())
}

/// The open list of the crate's drop-down at `scale`, under `theme` in a window on X11
/// ([`on_x11`]), opened by F4: the plain one with `n` rows drawn by [`combo_box::row`], `width`
/// wide, or the editable one with `n` rows. The last pass's output, the drop-down's rectangle,
/// the list's `Area`'s, the plain one's rows' rectangles and the list's frame margin, its popup
/// style's.
fn qt_list(
    theme: &NtTheme,
    scale: f32,
    (width, n): (f32, usize),
    editable: bool,
) -> (
    egui::FullOutput,
    [Option<egui::Rect>; 2],
    Vec<egui::Rect>,
    egui::Vec2,
) {
    qt_list_in(&installed_still(theme), scale, (width, n, "Row"), editable)
}

/// The rows' label of a list [`qt_list_in`] opens by a click on its arrow, as under a theme that
/// states no Qt keys.
const ADWAITA_ROWS: &str = "Adwaita row";

/// [`qt_list`] in `ctx`, each row labelled `label` and its index; opened by F4, or by a click
/// on its arrow where `label` is [`ADWAITA_ROWS`].
pub(super) fn qt_list_in(
    ctx: &egui::Context,
    scale: f32,
    (width, n, label): (f32, usize, &str),
    editable: bool,
) -> (
    egui::FullOutput,
    [Option<egui::Rect>; 2],
    Vec<egui::Rect>,
    egui::Vec2,
) {
    let ctx = ctx.clone();
    let window = egui::pos2(77.0, 51.0);
    let rects = RefCell::new(Vec::new());
    let margin = Cell::new(egui::Vec2::ZERO);
    // the drop-down shows a short text, so that it stays as wide as it is asked
    let mut words = "Row 1".to_owned();
    let mut frame = |input| {
        rects.borrow_mut().clear();
        response(&ctx, on_x11(input, (scale, window)), |ui| {
            let modifier =
                native_theme_egui::role_modifier(ui, Role::ComboBoxList, RoleVariant::Normal);
            if let Some(modifier) = modifier {
                let mut style = (*ui.ctx().global_style()).clone();
                modifier.apply(&mut style);
                margin.set(egui::Frame::popup(&style).total_margin().sum());
            }
            let combo = ComboBox::from_id_salt("list").width(width);
            if editable {
                return combo
                    .show_editable(ui, &mut words, n, |i| format!("{label} {i}"))
                    .response;
            }
            combo
                .selected_text("Row 1")
                .show_ui(ui, |ui| {
                    for i in 0..n {
                        let row = combo_box::row(ui, i == 1, format!("{label} {i}"));
                        rects.borrow_mut().push(row.rect);
                    }
                })
                .response
        })
    };
    let (_, field) = frame(idle());
    ctx.memory_mut(|m| m.request_focus(field.id));
    let _ = frame(idle());
    if label == ADWAITA_ROWS {
        // opened by a click on its arrow: F4 is Qt's key
        // the arrow's column lies the theme's distance from the end: tried inward
        for inward in [4.0, 10.0, 16.0, 24.0, 32.0, 44.0] {
            let arrow = egui::pos2(field.rect.right() - inward, field.rect.center().y);
            let _ = frame(moved(arrow));
            let _ = frame(pointer(arrow, true));
            let _ = frame(pointer(arrow, false));
            if egui::Popup::is_any_open(&ctx) {
                break;
            }
        }
    } else {
        let _ = frame(pressed(egui::Key::F4));
    }
    for _ in 0..4 {
        let _ = frame(idle());
    }
    let (out, field) = frame(idle());
    let rows = rects.borrow().clone();
    let area = ctx.memory(|m| m.area_rect(field.id.with("popup")));
    (out, [Some(field.rect), area], rows, margin.get())
}

/// Review AS S2: below scale 1 under kde-breeze a list opened with long rows, closed and opened
/// again with short ones is as wide as a list opened with the short ones alone: what it kept of
/// its rows goes when it closes.
#[test]
fn below_one_a_list_reopened_with_shorter_rows_narrows_to_them() -> TestResult {
    use native_theme_egui::native_theme::MotionPreference;
    let still = || {
        installed_atlas(&atlas_of(&NtTheme::preset(Preset::KdeBreeze), |c| {
            c.with_motion(MotionPreference::Reduced)
        }))
    };
    let fill = list_fill(&light(&NtTheme::preset(Preset::KdeBreeze)))?;
    let long = "A row far wider than its drop-down";
    for editable in [false, true] {
        let fresh = still();
        let (out, [field, _], _, _) = qt_list_in(&fresh, 0.75, (60.0, 3, "Row"), editable);
        let want = list_frame(&out, field.ok_or("no drop-down")?, fill)?;
        let ctx = still();
        let (out, [field, _], _, _) = qt_list_in(&ctx, 0.75, (60.0, 3, long), editable);
        let wide = list_frame(&out, field.ok_or("no drop-down")?, fill)?;
        assert!(
            wide.width() > want.width() + 20.0,
            "editable {editable}: the long rows widen the list: {wide:?}, {want:?}"
        );
        egui::Popup::close_all(&ctx);
        let (out, [field, _], _, _) = qt_list_in(&ctx, 0.75, (60.0, 3, "Row"), editable);
        let again = list_frame(&out, field.ok_or("no drop-down")?, fill)?;
        assert_eq!(
            again.width(),
            want.width(),
            "editable {editable}: reopened {again:?}, fresh {want:?}"
        );
    }
    Ok(())
}

/// kde-more.md K408, K410: below scale 1, under kde-breeze, which states
/// `layout.popup_placement` `GlobalRounded`, the open list of the crate's drop-down, the plain
/// one and the editable one, is laid `r(s × L)` device pixels on each axis
/// (`PopupPlacement::device_size`), `L` what it asks: the widget's width, and its frame's
/// margin and its rows' height up to `combo_box.max_rows` rows. It is never grown to fit its
/// rows, so it is a device pixel narrower or lower than asked where `s × L` rounds down, and a
/// list cut by less than a point shows no scroll bar. At 1 the list keeps egui's own size,
/// which is what it asks.
#[test]
fn below_one_a_lists_size_is_qts_rounding_of_what_it_asks() -> TestResult {
    use native_theme_egui::native_theme::{PartStated, PopupPlacement};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let max = r
        .combo_box
        .max_rows
        .ok_or("kde-breeze states no max_rows")?;
    let max = usize::try_from(max)?;
    let list = r.combo_box.list(WidgetState::NONE);
    let menu = r.menu.panel(WidgetState::NONE);
    let ground = [&list, &menu, &r.popover.panel]
        .into_iter()
        .find(|p| p.stated.contains(PartStated::FILL))
        .ok_or("kde-breeze states no fill for the list")?;
    let fill = native_theme_egui::fill_of(ground, "the list's fill")
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no fill")?;
    let thumbs = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
        .map(|state| crate::reads::fill_of(&r.scrollbar.thumb(state), "a handle"));
    let mut cut = [0_u32; 2];
    for scale in [0.5_f32, 0.6, 0.7, 0.75, 1.0] {
        for width in [99.0_f32, 150.0, 151.0] {
            let mut height = None;
            for n in [2_usize, 3, 40] {
                for editable in [false, true] {
                    let (out, [field, area], rows, margin) =
                        qt_list(&theme, scale, (width, n), editable);
                    let field = field.ok_or("no drop-down")?;
                    let area = area.ok_or("the list is not open")?;
                    // the first row is higher than the others (K982)
                    if let (Some(first), Some(last)) = (rows.first(), rows.get(n.min(max) - 1)) {
                        height = Some(last.bottom() - first.top());
                    }
                    let shown = height.ok_or("the plain list's rows were not drawn")?;
                    // as wide as the widget, the plain one's frame 1 inside it (K909)
                    let sides = if editable { 0.0 } else { 2.0 };
                    let asked = egui::vec2(field.width() + sides, margin.y + shown);
                    let want = if scale < 1.0 {
                        let device = |v| PopupPlacement::GlobalRounded.device_size(scale, v);
                        let x = device(asked.x).ok_or("no device width")?;
                        let y = device(asked.y).ok_or("no device height")?;
                        egui::vec2(x, y)
                    } else {
                        asked
                    };
                    let case = format!("{scale} {width} {n} editable {editable}: asked {asked:?}");
                    let frame = rects(&out)
                        .into_iter()
                        .filter(|s| s.fill == fill && s.rect.top() >= field.bottom() - 2.5)
                        .filter(|s| s.rect.width() > 0.5 * field.width())
                        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
                        .ok_or(format!("{case}: no frame filled {fill:?}"))?;
                    let drawn = frame.rect.size() * scale;
                    assert!(
                        (drawn - want).abs().max_elem() < 0.01,
                        "{case}: drawn {drawn:?} device pixels, want {want:?} ({:?})",
                        frame.rect
                    );
                    // the size laid, which the install plugin's frame on whole pixels does not
                    // show: the `Area`'s height, the frame's; its width the editable list's
                    // frame's, while the plain one's frame lies in egui's emptied one, at least
                    // as wide as the drop-down, round a row as wide as the frame's inside
                    let laid_width = match (editable, n <= max, rows.first()) {
                        (false, true, Some(first)) => Some(first.width() + margin.x),
                        (false, _, _) => None,
                        (true, _, _) => Some(area.width()),
                    };
                    // within egui's grid of 1/32 point (`round_ui`), at each of two edges
                    let laid = egui::vec2(laid_width.unwrap_or(want.x / scale), area.height());
                    assert!(
                        (laid * scale - want).abs().max_elem() <= scale / 16.0,
                        "{case}: laid {laid:?} points, want {want:?} device pixels"
                    );
                    cut[0] += u32::from(want.x < scale * asked.x - 0.01);
                    cut[1] += u32::from(want.y < scale * asked.y - 0.01);
                    let handle = rects(&out).into_iter().any(|s| {
                        thumbs
                            .iter()
                            .any(|fill| matches!(fill, Ok(Some(f)) if *f == s.fill))
                    });
                    assert_eq!(handle, n > max, "{case}: a scroll bar shown");
                }
            }
        }
    }
    assert!(
        cut.iter().all(|&n| n > 0),
        "no list laid smaller than asked on each axis: {cut:?}"
    );
    Ok(())
}

/// The fill `r` draws a drop-down's list in: the list's, else the menu's or the popover's, the
/// first that states one.
pub(super) fn list_fill(r: &Resolved) -> Result<egui::Color32, String> {
    use native_theme_egui::native_theme::PartStated;
    let list = r.combo_box.list(WidgetState::NONE);
    let menu = r.menu.panel(WidgetState::NONE);
    let ground = [&list, &menu, &r.popover.panel]
        .into_iter()
        .find(|p| p.stated.contains(PartStated::FILL))
        .ok_or("no fill stated for the list")?;
    native_theme_egui::fill_of(ground, "the list's fill")
        .map_err(|e| format!("{e:?}"))?
        .ok_or_else(|| "no fill".to_owned())
}

/// The list's frame a pass drew under the drop-down `field`: the largest rectangle filled `fill`
/// below it and wider than half of it.
fn list_frame(
    out: &egui::FullOutput,
    field: egui::Rect,
    fill: egui::Color32,
) -> Result<egui::Rect, String> {
    rects(out)
        .into_iter()
        .filter(|s| s.fill == fill && s.rect.top() >= field.bottom() - 2.5)
        .filter(|s| s.rect.width() > 0.5 * field.width())
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        .map(|s| s.rect)
        .ok_or(format!("no frame filled {fill:?}"))
}

/// kde-more.md K408, K410, review AR S1 and MINOR 3: below scale 1 under kde-breeze, a list
/// whose rows are wider than its drop-down is laid as wide as egui lays it at 1, which grows it
/// to its frame's margin and its rows' natural width, at Qt's rounding of that (within a device
/// pixel, as the face's widths differ by scale), and no row's text passes its frame; from right
/// to left a list is laid as from left to right, on whole device pixels; under adwaita, which
/// states no `layout.popup_placement`, a list keeps egui's size below 1, never narrower than the
/// drop-down (kde-breeze cuts the editable one 99 wide at 0.75 to 74 device pixels).
#[test]
fn below_one_a_list_takes_its_rows_width_both_ways_where_the_theme_states_it() -> TestResult {
    use native_theme_egui::native_theme::{Direction, MotionPreference, PopupPlacement};
    let still = |theme: &NtTheme, direction: Direction| {
        installed_atlas(&atlas_of(theme, |c| {
            c.with_motion(MotionPreference::Reduced)
                .with_direction(direction)
        }))
    };
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let fill = list_fill(&light(&kde))?;
    let long = "A row far wider than its drop-down";
    for editable in [false, true] {
        let ltr = still(&kde, Direction::Ltr);
        let (out, [field, _], _, _) = qt_list_in(&ltr, 1.0, (60.0, 3, long), editable);
        let field = field.ok_or("no drop-down")?;
        let whole = list_frame(&out, field, fill)?;
        assert!(
            whole.width() > field.width() + 20.0,
            "editable {editable}: the list at 1 not grown to its rows: {whole:?}, {field:?}"
        );
        for scale in [0.5_f32, 0.75] {
            let case = format!("editable {editable} at {scale}");
            let ltr = still(&kde, Direction::Ltr);
            let (out, [field, _], _, _) = qt_list_in(&ltr, scale, (60.0, 3, long), editable);
            let field = field.ok_or("no drop-down")?;
            let frame = list_frame(&out, field, fill).map_err(|e| format!("{case}: {e}"))?;
            let want = PopupPlacement::GlobalRounded
                .device_size(scale, whole.width())
                .ok_or("no device width")?;
            assert!(
                (frame.width() * scale - want).abs() <= 1.01,
                "{case}: drawn {} device pixels wide, want {want} ({frame:?})",
                frame.width() * scale
            );
            let texts = flat(&out.shapes).into_iter().filter_map(|s| match s {
                egui::Shape::Text(t) if t.galley.text().starts_with("A row") => Some(t),
                _ => None,
            });
            for text in texts.filter(|t| t.pos.y >= frame.top()) {
                let right = text.pos.x + text.galley.size().x;
                assert!(
                    right <= frame.right() + 0.01,
                    "{case}: {:?} ends at {right}, past the frame's {}",
                    text.galley.text(),
                    frame.right()
                );
            }
            let mut sizes = Vec::new();
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = still(&kde, direction);
                let (out, [field, _], _, _) = qt_list_in(&ctx, scale, (99.0, 3, "Row"), editable);
                let field = field.ok_or("no drop-down")?;
                let frame = list_frame(&out, field, fill).map_err(|e| format!("{case}: {e}"))?;
                let device = frame.size() * scale;
                assert!(
                    (device - device.round()).abs().max_elem() < 0.01,
                    "{case}, {direction:?}: {device:?} device pixels"
                );
                sizes.push(device);
            }
            assert!(
                (sizes[0] - sizes[1]).abs().max_elem() < 0.01,
                "{case}: left to right {:?}, right to left {:?}",
                sizes[0],
                sizes[1]
            );
        }
    }
    let adwaita = NtTheme::preset(Preset::Adwaita);
    for editable in [false, true] {
        let ctx = still(&adwaita, Direction::Ltr);
        let (out, [field, _], _, _) = qt_list_in(&ctx, 0.75, (99.0, 3, ADWAITA_ROWS), editable);
        let field = field.ok_or("no drop-down")?;
        // the scheme egui shows decides the list's fill: the largest filled rectangle off the
        // drop-down, below or above it, wider than half of it
        let frame = rects(&out)
            .into_iter()
            .filter(|s| s.fill.a() > 0 && !s.rect.shrink(0.5).intersects(field))
            .filter(|s| s.rect.width() > 0.5 * field.width())
            .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
            .map(|s| s.rect)
            .ok_or_else(|| {
                let drawn: Vec<_> = rects(&out).iter().map(|s| (s.rect, s.fill)).collect();
                format!("adwaita, editable {editable}: no list drawn ({field:?}; {drawn:?})")
            })?;
        assert!(
            frame.width() >= field.width() - 0.01,
            "adwaita, editable {editable}: {frame:?} narrower than the drop-down {field:?}"
        );
    }
    Ok(())
}
