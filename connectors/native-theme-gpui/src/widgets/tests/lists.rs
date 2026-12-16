//! G7's list-row tests (0.8.3 spec, the gpui part, G7, Tests): a
//! [`ListRow`] at rest, hovered, selected and right-clicked, read from the
//! painted scene on both engines.

use gpui::{Bounds, Hsla, Pixels};
use gpui_component::{ActiveTheme as _, Selectable as _};
use native_theme::WidgetState;

use super::*;

/// A row's wrapper's debug selector, by its index.
const ROWS: [&str; 3] = ["row-0", "row-1", "row-2"];

/// A window under kde-breeze light drawing three [`ListRow`]s 200 wide: at
/// rest, selected, and right-clicked.
fn rows_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| ROWS[0].into())
                        .child(ListRow::new("zero").child("Zero")),
                )
                .child(
                    div()
                        .debug_selector(|| ROWS[1].into())
                        .child(ListRow::new("one").child("One").selected(true)),
                )
                .child(
                    div()
                        .debug_selector(|| ROWS[2].into())
                        .child(ListRow::new("two").child("Two").secondary_selected(true)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    cx
}

/// The quads painted inside `row`, in device pixels.
fn quads_in(cx: &mut VisualTestContext, row: Bounds<Pixels>) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let b = row.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| b.contains(&q.bounds.center()))
            .collect()
    })
}

/// The quad filled `fill` inside `row`, where one is.
fn filled(cx: &mut VisualTestContext, row: Bounds<Pixels>, fill: Hsla) -> Option<gpui::Quad> {
    quads_in(cx, row)
        .into_iter()
        .find(|q| q.background.as_solid() == Some(fill))
}

/// Whether a quad inside `row` draws a line in `edge`.
fn edged(cx: &mut VisualTestContext, row: Bounds<Pixels>, edge: Hsla) -> bool {
    quads_in(cx, row)
        .iter()
        .any(|q| q.border_color == edge && q.border_widths.top.0 > 0.)
}

/// `row` with each side moved in by `margin` (top, right, bottom, left), in
/// device pixels at `scale`.
fn inset(row: Bounds<Pixels>, margin: [f32; 4], scale: f32) -> Bounds<gpui::ScaledPixels> {
    let [t, r, b, l] = margin.map(px);
    Bounds::from_corners(
        gpui::point(row.left() + l, row.top() + t),
        gpui::point(row.right() - r, row.bottom() - b),
    )
    .scale(scale)
}

/// The stated margin of `part`, top, right, bottom, left; 0 where unstated.
fn margin_of(part: &native_theme::PartStyle) -> [f32; 4] {
    use native_theme::PartStated;
    let side = |bit: PartStated, v: f32| if part.stated.contains(bit) { v } else { 0. };
    let m = &part.margin;
    [
        side(PartStated::MARGIN_TOP, m.top),
        side(PartStated::MARGIN_RIGHT, m.right),
        side(PartStated::MARGIN_BOTTOM, m.bottom),
        side(PartStated::MARGIN_LEFT, m.left),
    ]
}

/// kde-breeze light: a row at rest draws no highlight; under the pointer
/// `list.highlight(HOVER)`'s fill and outline, inset by its margin; a
/// selected row `list.highlight(SELECTED)`'s fill, inset likewise; a
/// right-clicked row nothing of its own (the model states no such state,
/// and Qt's press selects the row), not component's outline in
/// `selection`. Hovered or selected, a row keeps its resting size (S §2,
/// sizes from rest).
#[gpui::test]
fn list_rows_draw_each_state(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let hovered = r.list.highlight(WidgetState::HOVER);
    let chosen = r.list.highlight(WidgetState::SELECTED);
    let hover_fill = crate::fill_of(&hovered, "list.highlight(HOVER)")
        .ok()
        .flatten();
    let hover_edge = crate::stroke_color_of(&hovered);
    let selected_fill = crate::fill_of(&chosen, "list.highlight(SELECTED)")
        .ok()
        .flatten();
    let (Some(hover_fill), Some(hover_edge), Some(selected_fill)) =
        (hover_fill, hover_edge, selected_fill)
    else {
        panic!("kde-breeze states the highlight's hovered fill and line and its selected fill");
    };
    let cx = rows_window(cx);
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    redraw(cx);
    let rows = ROWS.map(|row| bounds(cx, row));
    let [zero, one, two] = rows;
    assert!(
        filled(cx, zero, hover_fill).is_none() && !edged(cx, zero, hover_edge),
        "a row at rest draws a highlight"
    );
    let scale = cx.update(|window, _| window.scale_factor());
    let selected = filled(cx, one, selected_fill);
    assert_eq!(
        selected.map(|q| q.bounds),
        Some(inset(one, margin_of(&chosen), scale)),
        "the selected row's highlight, inset by its margin"
    );
    let component = cx.update(|_, cx| cx.theme().selection);
    assert!(
        filled(cx, two, selected_fill).is_none() && !edged(cx, two, component),
        "a right-clicked row draws a mark of its own"
    );

    cx.simulate_mouse_move(centre(zero), None, Modifiers::default());
    redraw(cx);
    let lit = filled(cx, zero, hover_fill);
    assert_eq!(
        lit.map(|q| q.bounds),
        Some(inset(zero, margin_of(&hovered), scale)),
        "the hovered row's highlight, inset by its margin"
    );
    assert!(
        edged(cx, zero, hover_edge),
        "the hovered row is not outlined in {hover_edge:?}"
    );
    assert_eq!(bounds(cx, ROWS[0]), zero, "a hovered row keeps its size");
    assert_eq!(
        one.size, zero.size,
        "a selected row is as large as one at rest"
    );
    assert_eq!(two.size, zero.size, "a right-clicked row likewise");
}

/// A row's text in `list.item_label`'s colour at its state: at rest, under
/// the pointer and selected, under kde-breeze light, read from the glyphs.
/// GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_rows_text_takes_the_label_colour_of_its_state(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let colour = |state: WidgetState| crate::text_color_of(&r.list.item_label(state));
    let (Some(rest), Some(chosen)) = (colour(WidgetState::NONE), colour(WidgetState::SELECTED))
    else {
        panic!("kde-breeze states the row's text colours");
    };
    assert_ne!(rest, chosen, "precondition: the selected text differs");
    let cx = rows_window(&mut app);
    let glyphs = |cx: &mut VisualTestContext, row: Bounds<Pixels>| -> Vec<Hsla> {
        cx.update(|window, _| {
            let b = row.scale(window.scale_factor());
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, c)| c)
                .collect()
        })
    };
    let (zero, one) = (bounds(cx, ROWS[0]), bounds(cx, ROWS[1]));
    let at_rest = glyphs(cx, zero);
    assert!(
        !at_rest.is_empty() && at_rest.iter().all(|&c| c == rest),
        "at rest in {rest:?}: {at_rest:?}"
    );
    let picked = glyphs(cx, one);
    assert!(
        !picked.is_empty() && picked.iter().all(|&c| c == chosen),
        "selected in {chosen:?}: {picked:?}"
    );
    let hover = crate::state_text_color_of(&r.list.item_label(WidgetState::HOVER)).unwrap_or(rest);
    cx.simulate_mouse_move(centre(zero), None, Modifiers::default());
    redraw(cx);
    redraw(cx);
    let lit = glyphs(cx, zero);
    assert!(
        !lit.is_empty() && lit.iter().all(|&c| c == hover),
        "hovered in {hover:?}: {lit:?}"
    );
}

/// An alternate row is filled with `list.row`'s alternate fill, a row not
/// so marked with none: under a theme whose alternate fill is stated
/// (kde-breeze's, though it alternates no rows of its own, K76).
#[gpui::test]
fn an_alternate_row_takes_the_alternate_fill(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(WidgetState::NONE).alternate(true);
    let stripe = crate::fill_of(&r.list.row(query), "list.row")
        .ok()
        .flatten();
    let Some(stripe) = stripe else {
        panic!("kde-breeze states the alternate row's fill");
    };
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| ROWS[0].into())
                        .child(ListRow::new("zero").child("Zero")),
                )
                .child(
                    div()
                        .debug_selector(|| ROWS[1].into())
                        .child(ListRow::new("one").child("One").alternate(true)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let (zero, one) = (bounds(cx, ROWS[0]), bounds(cx, ROWS[1]));
    let scale = cx.update(|window, _| window.scale_factor());
    assert!(filled(cx, zero, stripe).is_none(), "a plain row is striped");
    assert_eq!(
        filled(cx, one, stripe).map(|q| q.bounds),
        Some(one.scale(scale)),
        "the alternate row is not filled over its whole rectangle"
    );
    assert_eq!(
        r.list.alternate_rows,
        Some(false),
        "K76: kde-breeze alternates no rows"
    );
    let look = ListRowLook::of(&r, native_theme::ListQuery::new(WidgetState::NONE));
    assert!(
        look.is_ok_and(|look| !look.alternates),
        "the look says kde-breeze alternates rows"
    );
}

/// Without an installed theme a row is component's `ListItem`.
#[gpui::test]
fn without_a_theme_a_row_is_components(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        None,
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .child(
                    div()
                        .debug_selector(|| ROWS[1].into())
                        .child(ListRow::new("one").child("One").selected(true)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let one = bounds(cx, ROWS[1]);
    let active = cx.update(|_, cx| cx.theme().list_active);
    assert!(
        filled(cx, one, active).is_some(),
        "the selected row is not filled in component's list_active"
    );
}
