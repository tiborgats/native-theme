//! E3: the drop-down's open list ([`ComboBox`], [`combo_box::row`]).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::native_theme::WidgetState;

use crate::combo_box;

/// The rows of the last pass of a drop-down, by their index: each row's rectangle, where it was
/// drawn; and the clock, a quarter of a second on at each pass, so that a popup's fade in is
/// over in the pass after it opens and a press and its release are a click; `stock` where the
/// drop-down is egui's own `ComboBox`.
#[derive(Default)]
struct Rows {
    rects: RefCell<Vec<egui::Rect>>,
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

/// A list of twelve rows shows ten, `combo_box.max_rows`, kde-breeze's (K132), each row as tall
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

/// The list's frame is `combo_box.list(NONE)`'s line; without a list of its own a theme's list is
/// framed as its menus are, `menu.panel(NONE)`'s line, else `popover.panel`'s.
#[test]
fn the_list_is_framed_as_stated() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let list = r.combo_box.list(WidgetState::NONE);
        let menu = r.menu.panel(WidgetState::NONE);
        let line = [&list, &menu, &r.popover.panel]
            .into_iter()
            .find(|p| {
                p.stated
                    .contains(native_theme_egui::native_theme::PartStated::STROKE)
            })
            .ok_or(format!("{preset:?} states no line"))?;
        let want = native_theme_egui::stroke_color_of(line).ok_or("no colour")?;
        let ctx = installed(&theme);
        let rows = Rows::default();
        let out = open(&ctx, (3, 0), &rows);
        let popup = popup_rect(&ctx).ok_or("no popup")?;
        let framed = rects(&out).into_iter().any(|s| {
            s.stroke.color == want
                && (s.rect.left() - popup.left()).abs() < 1.5
                && s.rect.width() > 0.5 * popup.width()
        });
        assert!(framed, "{preset:?}: no frame in {want:?} at {popup:?}");
    }
    Ok(())
}
