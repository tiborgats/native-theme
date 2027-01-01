//! G7's list-row tests (0.8.3 spec, the gpui part, G7, Tests): a
//! [`ListRow`] at rest, hovered, selected and right-clicked, read from the
//! painted scene on both engines.

use gpui::{Bounds, Hsla, Pixels, StatefulInteractiveElement as _};
use gpui_component::{ActiveTheme as _, Selectable as _};
use native_theme::WidgetState;

use super::*;

/// A row's wrapper's debug selector, by its index.
const ROWS: [&str; 3] = ["row-0", "row-1", "row-2"];

/// A window under kde-breeze light drawing three [`ListRow`]s 200 wide: at
/// rest, selected, and right-clicked.
fn rows_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    rows_window_under(cx, &r)
}

/// [`rows_window`] under `r`.
fn rows_window_under<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        cx,
        r,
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
        part_quads(window)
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

/// kde-more.md K167, K215 (measured): a hovered row's line on the list's
/// ground at scale 1, its fill ending at the line's centre: #5ebbec in light
/// and #3694c5 in dark in a view with the focus, #cce5f7 and #1a3a4b in one
/// without.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_hovered_rows_line_is_breezes(cx: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    for (ctx, focused, want) in [
        (ThemeContext::light(), true, 0x5ebbec),
        (ThemeContext::dark(), true, 0x3694c5),
        (ThemeContext::light(), false, 0xcce5f7),
        (ThemeContext::dark(), false, 0x1a3a4b),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let ground = crate::fill_of(&r.list.container(WidgetState::NONE), "list.container");
        let Ok(Some(ground)) = ground else {
            panic!("kde-breeze states the list's fill");
        };
        let margin = margin_of(&r.list.highlight(WidgetState::HOVER));
        let what = format!("{:?}, focused {focused}", ctx.scheme);
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx)),
            Box::new(move |_, _| {
                div()
                    .debug_selector(|| ROWS[0].into())
                    .w(px(200.))
                    .child(ListRow::new("zero").child("Zero").view_focused(focused))
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(1.0);
        let row = bounds(cx, ROWS[0]);
        cx.simulate_mouse_move(centre(row), None, Modifiers::default());
        redraw(cx);
        let [_, _, _, left] = margin;
        let x = f32::from(row.left()) + left + 0.5;
        let got = composited(cx, x, f32::from(centre(row).y).floor() + 0.5, ground);
        assert!(near(got, want), "{what}: {got:02x?}");
    }
}

/// kde-more.md K310 (measured): at scale 2 a hovered row's line is two
/// device pixels, outside in #64beed then #58b9ec in light and #358fbf then
/// #3798cb in dark in a view with the focus, #cee6f7 then #cae4f6 and
/// #1a3849 then #1a3b4d in one without.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_hovered_rows_line_is_breezes_at_scale_two(cx: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    for (ctx, focused, want) in [
        (ThemeContext::light(), true, [0x64beed, 0x58b9ec]),
        (ThemeContext::dark(), true, [0x358fbf, 0x3798cb]),
        (ThemeContext::light(), false, [0xcee6f7, 0xcae4f6]),
        (ThemeContext::dark(), false, [0x1a3849, 0x1a3b4d]),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let ground = crate::fill_of(&r.list.container(WidgetState::NONE), "list.container");
        let Ok(Some(ground)) = ground else {
            panic!("kde-breeze states the list's fill");
        };
        let margin = margin_of(&r.list.highlight(WidgetState::HOVER));
        let what = format!("{:?}, focused {focused}", ctx.scheme);
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx)),
            Box::new(move |_, _| {
                div()
                    .debug_selector(|| ROWS[0].into())
                    .w(px(200.))
                    .child(ListRow::new("zero").child("Zero").view_focused(focused))
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(2.0);
        let row = bounds(cx, ROWS[0]);
        cx.simulate_mouse_move(centre(row), None, Modifiers::default());
        redraw(cx);
        let [_, _, _, left] = margin;
        let x = (f32::from(row.left()) + left) * 2.0 + 0.5;
        let y = (f32::from(centre(row).y) * 2.0).floor() + 0.5;
        for (column, want) in want.into_iter().enumerate() {
            let got = composited(cx, x + column as f32, y, ground);
            assert!(near(got, want), "{what}, device pixel {column}: {got:02x?}");
        }
    }
}

/// A selected row's highlight, its line in its fill's colour, is whole in its
/// round corners at each scale: every pixel there that lies wholly inside it
/// is that colour.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_selected_rows_corners_are_whole(cx: &mut TestAppContext) {
    use super::part_frame::{from_edge, shaded};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let chosen = r.list.highlight(WidgetState::SELECTED);
        let fill = crate::fill_of(&chosen, "list.highlight(SELECTED)");
        let (Ok(Some(fill)), Some(radius)) = (fill, crate::radius_of(&chosen)) else {
            panic!("kde-breeze states the selected row's fill and corners");
        };
        let want = fill.to_rgb();
        let cx = rows_window_under(cx, &r);
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let row = bounds(cx, ROWS[1]);
            let b = quads_in(cx, row)
                .into_iter()
                .find(|q| q.background.as_solid() == Some(fill))
                .expect("the highlight")
                .bounds;
            for at in 0..64 {
                let (x, y) = ((at % 8) as f32 + 0.5, (at / 8) as f32 + 0.5);
                let (x, y) = (b.origin.x.0 + x, b.origin.y.0 + y);
                if from_edge(b, radius * scale, x, y) <= -0.5 {
                    let got = shaded(cx, x, y, gpui::red());
                    let off = [got.r - want.r, got.g - want.g, got.b - want.b];
                    assert!(
                        off.iter().all(|by| by.abs() <= 1.0 / 255.0),
                        "{:?} at {scale}, {at}: {got:?}",
                        ctx.scheme
                    );
                }
            }
        }
    }
}

/// A row's text in `list.item_label`'s colour at its state: at rest, under
/// the pointer and selected, read from the glyphs, under kde-breeze light
/// given a hovered text colour of its own, as no preset letters a hovered
/// row apart from a resting one, so each state is told from rest. GPUI Fast
/// only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_rows_text_takes_the_label_colour_of_its_state(base: &mut TestAppContext) {
    use native_theme::{Color, ListRule, TextPatch, ThemePatch};
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let patched = Color::from_srgb8(0x12, 0x80, 0x34, 0xff);
    r.apply_patch(
        &ThemePatch::new().list(
            ListRule::new()
                .states(WidgetState::HOVER)
                .item_label(TextPatch::new().color(patched)),
        ),
    );
    let colour = |state: WidgetState| crate::text_color_of(&r.list.item_label(state));
    let (Some(rest), Some(chosen), Some(hover)) = (
        colour(WidgetState::NONE),
        colour(WidgetState::SELECTED),
        crate::state_text_color_of(&r.list.item_label(WidgetState::HOVER)),
    ) else {
        panic!("kde-breeze states the row's text colours, the hovered one patched");
    };
    assert_eq!(hover, crate::hsla(patched), "precondition: the patch took");
    assert!(
        rest != chosen && rest != hover,
        "precondition: each state's colour differs from rest"
    );
    let cx = rows_window_under(&mut app, &r);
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

/// macOS' chosen row among stripes or grid lines is highlighted over its
/// whole box with square corners, and in a plain list inside its margin with
/// round ones (macos-rows.md MAC-60.58); a theme that states nothing of it
/// keeps the latter. Without the mend all three are round.
#[gpui::test]
fn a_chosen_row_among_stripes_is_square(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::MacosMonterey, &ThemeContext::light());
    let chosen = r.list.highlight(WidgetState::SELECTED);
    let fill = crate::fill_of(&chosen, "list.highlight(SELECTED)")
        .ok()
        .flatten()
        .expect("macos-monterey states the chosen row's fill");
    let radius = crate::radius_of(&chosen).expect("its corners");
    assert!(radius > 0.0, "precondition");
    let margin = crate::widgets::list_row::margin_of(&chosen);
    let mut silent = r.clone();
    silent.list.striped_highlight_fills_row = None;
    for (r, striped, square) in [(&r, false, false), (&r, true, true), (&silent, true, false)] {
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |_, _| {
                let row = ListRow::new("zero")
                    .child("Zero")
                    .selected(true)
                    .striped(striped);
                div()
                    .w(px(200.))
                    .child(div().debug_selector(|| ROWS[0].into()).child(row))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let row = bounds(cx, ROWS[0]);
        let scale = cx.update(|window, _| window.scale_factor());
        let drawn = filled(cx, row, fill).expect("the highlight");
        let (margin, radius) = if square {
            ([0.0; 4], 0.0)
        } else {
            (margin, radius * scale)
        };
        assert_eq!(drawn.bounds, inset(row, margin, scale), "striped {striped}");
        assert_eq!(drawn.corner_radii.top_left.0, radius, "striped {striped}");
    }
}

/// Review 36's MINOR 1: a background the caller gives an alternate row is
/// its fill, as its style refines the row's, and the alternate fill is not
/// painted over it.
#[gpui::test]
fn a_callers_background_on_an_alternate_row_is_its_fill(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(WidgetState::NONE).alternate(true);
    let stripe = crate::fill_of(&r.list.row(query), "list.row")
        .ok()
        .flatten();
    assert!(
        stripe.is_some(),
        "kde-breeze states the alternate row's fill"
    );
    let own = gpui::Hsla::from(gpui::rgb(0xff_0000));
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            div()
                .w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| ROWS[1].into())
                        .child(ListRow::new("one").child("One").alternate(true).bg(own)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let one = bounds(cx, ROWS[1]);
    let scale = cx.update(|window, _| window.scale_factor());
    assert_eq!(
        filled(cx, one, own).map(|q| q.bounds),
        Some(one.scale(scale)),
        "the caller's background over the row"
    );
    if let Some(stripe) = stripe {
        assert!(
            filled(cx, one, stripe).is_none(),
            "the alternate fill painted over the caller's"
        );
    }
}

/// Unfocused selection: a selected row of a view without the focus is filled
/// `list.highlight(SELECTED|UNFOCUSED_VIEW)`, kde-breeze's inactive
/// selection, and one of a focused view `list.highlight(SELECTED)`.
#[gpui::test]
fn an_unfocused_views_selected_row_takes_the_inactive_fill(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = |state: WidgetState| {
        crate::fill_of(&r.list.highlight(state), "list.highlight")
            .ok()
            .flatten()
    };
    let (Some(focused), Some(unfocused)) = (
        fill(WidgetState::SELECTED),
        fill(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
    ) else {
        panic!("kde-breeze states both selected fills");
    };
    assert_ne!(focused, unfocused, "precondition: the fills differ");
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div().debug_selector(|| ROWS[0].into()).child(
                        ListRow::new("zero")
                            .child("Zero")
                            .selected(true)
                            .view_focused(false),
                    ),
                )
                .child(
                    div().debug_selector(|| ROWS[1].into()).child(
                        ListRow::new("one")
                            .child("One")
                            .selected(true)
                            .view_focused(true),
                    ),
                )
                .into_any_element()
        }),
    );
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    redraw(cx);
    let (zero, one) = (bounds(cx, ROWS[0]), bounds(cx, ROWS[1]));
    assert!(
        filled(cx, zero, unfocused).is_some(),
        "the unfocused view's row"
    );
    assert!(
        filled(cx, zero, focused).is_none(),
        "the unfocused view's row at the focused fill"
    );
    assert!(filled(cx, one, focused).is_some(), "the focused view's row");
}

/// The highlight `meeting` gives a row rounded where it meets a rounded
/// frame: each corner it reaches, with no margin on either of its sides,
/// at least so round; one a margin keeps it off, its own.
#[test]
fn a_highlight_takes_the_corners_it_reaches() -> crate::Mapped<()> {
    use native_theme::{CornerRadius, Corners, PartStated, PartStyle};
    let mut part = PartStyle::default();
    part.corners = Corners::uniform(2.);
    part.stated |= PartStated::CORNERS;
    let outer = [Some(8.), Some(8.), None, Some(1.)];
    let met = |margin: [f32; 4]| {
        super::super::list_row::meeting(part.clone(), margin, outer).map(|p| p.corners.radius)
    };
    assert_eq!(
        met([0.; 4])?,
        CornerRadius::PerCorner {
            top_left: 8.,
            top_right: 8.,
            bottom_right: 2.,
            bottom_left: 2.,
        },
        "no margin: the rounder of its own and the frame's, where the frame rounds"
    );
    assert_eq!(
        met([0., 1., 0., 0.])?,
        CornerRadius::PerCorner {
            top_left: 8.,
            top_right: 2.,
            bottom_right: 2.,
            bottom_left: 2.,
        },
        "a right margin keeps it off the top right corner"
    );
    Ok(())
}

/// Under kde-breeze, whose selected highlight is inset by a margin, a row
/// rounded where it meets a rounded frame keeps its highlight's own
/// corners: the highlight reaches none of the frame's.
#[gpui::test]
fn a_rows_highlight_takes_the_corners_it_meets(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let chosen = r.list.highlight(WidgetState::SELECTED);
    assert!(
        margin_of(&chosen).iter().all(|m| *m > 0.),
        "precondition: a margin on every side"
    );
    let (Some(fill), native_theme::CornerRadius::Uniform(own)) = (
        crate::fill_of(&chosen, "list.highlight").ok().flatten(),
        chosen.corners.radius,
    ) else {
        panic!("kde-breeze states the selected highlight's fill and one radius");
    };
    let outer = own + 6.;
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            div()
                .w(px(200.))
                .child(
                    div().debug_selector(|| ROWS[0].into()).child(
                        ListRow::new("zero")
                            .child("Zero")
                            .selected(true)
                            .rounded_tl(px(outer)),
                    ),
                )
                .into_any_element()
        }),
    );
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    redraw(cx);
    let zero = bounds(cx, ROWS[0]);
    let scale = cx.update(|window, _| window.scale_factor());
    let Some(quad) = filled(cx, zero, fill) else {
        panic!("the selected row's highlight is not drawn");
    };
    // The line lies on its stated inset, half its width out from its centre
    // line (`PartStyle::stroke_inset`), its corners' radii less by as much.
    let width = crate::stroke_width(&chosen, "list.highlight").expect("a stated width");
    let out = match chosen.stroke_inset {
        Some(inset) => width / 2. - inset,
        None => 0.,
    };
    let own = own + out;
    let radii = quad.corner_radii;
    for (corner, radius) in [
        ("top left", radii.top_left),
        ("top right", radii.top_right),
        ("bottom right", radii.bottom_right),
        ("bottom left", radii.bottom_left),
    ] {
        assert_eq!(
            radius,
            px(own).scale(scale),
            "the {corner} corner keeps its own"
        );
    }
}

/// Right to left, a row's content runs from the right, its first child
/// right of its second.
#[gpui::test]
fn right_to_left_a_rows_content_runs_from_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            let part = |name: &'static str| {
                div()
                    .debug_selector(move || name.into())
                    .w(px(20.))
                    .h(px(10.))
            };
            div()
                .w(px(200.))
                .child(
                    div().debug_selector(|| ROWS[0].into()).child(
                        ListRow::new("zero")
                            .child(part("first"))
                            .child(part("second")),
                    ),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let row = bounds(cx, ROWS[0]);
    let (first, second) = (bounds(cx, "first"), bounds(cx, "second"));
    assert!(
        first.left() > second.left(),
        "the first child {first:?} is not right of the second {second:?}"
    );
    assert!(
        first.left() > row.center().x,
        "the content {first:?} does not start at the right of {row:?}"
    );
}

/// A current row with an icon whose leading padding is a fraction of its
/// width, where its frame's place is not known, keeps its own look, its
/// icon drawn by the connector: the frame alone is left out.
#[gpui::test]
fn a_current_row_padded_by_a_fraction_keeps_its_look(base: &mut TestAppContext) {
    use native_theme::icons::IconData;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let focus = r
        .list
        .item_focus(native_theme::ListQuery::new(WidgetState::FOCUSED));
    let line = crate::state_stroke_color_of(&focus).expect("kde-breeze states the frame's line");
    for fraction in [false, true] {
        let mut app = base.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" fill="#d42235"/></svg>"##;
                let row = ListRow::new("one")
                    .current(true)
                    .view_focused(true)
                    .icon(IconData::Svg(svg.as_bytes().to_vec().into()));
                let row = if fraction {
                    row.pl(gpui::relative(0.1))
                } else {
                    row
                };
                div().w(px(200.)).child(row.child("One")).into_any_element()
            }),
        );
        redraw(cx);
        assert!(
            cx.debug_bounds("native-list-row-icon").is_some(),
            "fraction {fraction}: the connector draws the row and its icon"
        );
        let window = Bounds::new(gpui::point(px(0.), px(0.)), gpui::size(px(400.), px(400.)));
        let framed = super::button::quads_within(cx, window)
            .iter()
            .any(|q| super::button::same(q.border_color, line));
        assert_eq!(framed, !fraction, "fraction {fraction}: the frame drawn");
    }
}

/// K275 (5), the ruling's F4 and F5: a disabled current row of a focused
/// view, never selected, is framed by `list.item_focus` with `FOCUSED` and
/// `DISABLED`, #222528 in dark and #fafcfe in light; a disabled view's
/// current row is not framed.
#[gpui::test]
fn a_disabled_current_row_is_framed(base: &mut TestAppContext) {
    for (context, colour) in [
        (ThemeContext::dark(), 0x0022_2528),
        (ThemeContext::light(), 0x00fa_fcfe),
    ] {
        for view_disabled in [false, true] {
            let mut app = base.clone();
            let cx = window_with(
                &mut app,
                Some((Preset::KdeBreeze, context.clone())),
                Box::new(move |_, _| {
                    div()
                        .w(px(200.))
                        .child(
                            ListRow::new("one")
                                .current(true)
                                .view_focused(true)
                                .selected(true)
                                .disabled(!view_disabled)
                                .view_disabled(view_disabled)
                                .child("One"),
                        )
                        .into_any_element()
                }),
            );
            // A disabled view's row under the pointer is filled with the
            // frame's colour (`list.highlight`).
            cx.simulate_mouse_move(
                gpui::point(px(390.), px(390.)),
                None,
                gpui::Modifiers::default(),
            );
            redraw(cx);
            let want: Hsla = gpui::rgb(colour).into();
            let window = Bounds::new(gpui::point(px(0.), px(0.)), gpui::size(px(400.), px(400.)));
            let quads = super::button::quads_within(cx, window);
            let framed = quads
                .iter()
                .any(|q| super::button::same(q.border_color, want));
            assert_eq!(
                framed, !view_disabled,
                "{colour:06x}, view disabled {view_disabled}: {quads:?}"
            );
        }
    }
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

/// The pixels of a kde-breeze dark window drawing one [`ListRow`] 150 wide
/// and `high` high at (10, 10) on `list.container`'s fill, the view's Base,
/// made by `row`, the pointer at `pointer`.
fn current_row(
    high: f32,
    pointer: Option<[f32; 2]>,
    row: impl Fn() -> ListRow + 'static,
) -> impl Fn(u32, u32) -> [u8; 3] {
    current_row_in(|_| {}, false, high, pointer, row)
}

/// [`current_row`], the theme edited by `edit`, right to left where `rtl`.
fn current_row_in(
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    rtl: bool,
    high: f32,
    pointer: Option<[f32; 2]>,
    row: impl Fn() -> ListRow + 'static,
) -> impl Fn(u32, u32) -> [u8; 3] {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    edit(&mut r);
    let base = crate::fill_of(&r.list.container(WidgetState::NONE), "list.container")
        .ok()
        .flatten()
        .expect("kde-breeze states the view's Base");
    let build: Build = Box::new(move |_, _| {
        div()
            .size_full()
            .bg(base)
            .pt(px(10.))
            .pl(px(10.))
            .child(div().w(px(150.)).child(row().h(px(high))))
            .into_any_element()
    });
    super::disabled::pixels(&r, rtl, pointer, build)
}

/// kde-more.md K267 (measured, dark, scale 1): a focused view's current,
/// unselected item has a #23262a line 2 inside its cell's left and right
/// and 1 inside its top and bottom, Base inside it; it is drawn over a
/// hover box; there is none on a selected current item, none without the
/// focus, and none on a row that is not current.
#[test]
fn a_focused_views_current_row_is_framed_as_kdes() {
    use super::disabled::{assert_close, no_gpu, rgb};
    if no_gpu() {
        return;
    }
    let (line, base) = (0x23262a, 0x141618);
    let framed = current_row(24., None, || {
        ListRow::new("r")
            .current(true)
            .view_focused(true)
            .child("Item")
    });
    // The row is x 10 to 159, y 10 to 33.
    for (x, y, want, what) in [
        (12, 22, line, "left side"),
        (13, 22, base, "inside the left side"),
        (157, 22, line, "right side"),
        (156, 22, base, "inside the right side"),
        (11, 22, base, "outside the left side"),
        (85, 11, line, "top"),
        (85, 12, base, "inside the top"),
        (85, 32, line, "bottom"),
        (85, 31, base, "inside the bottom"),
    ] {
        assert_close(framed(x, y), want, &format!("current: {what}"));
    }
    let hovered = current_row(24., Some([85., 22.]), || {
        ListRow::new("r")
            .current(true)
            .view_focused(true)
            .child("Item")
    });
    assert_close(hovered(12, 22), line, "current and hovered: left side");
    assert_close(hovered(157, 22), line, "current and hovered: right side");
    assert!(
        hovered(13, 22)
            .iter()
            .zip(rgb(base))
            .any(|(a, b)| a.abs_diff(b) > 1),
        "the hover box stands inside the line: {:02x?}",
        hovered(13, 22)
    );
    type Built = fn() -> ListRow;
    let rows: [(&str, Built); 3] = [
        ("selected", || {
            ListRow::new("r")
                .current(true)
                .view_focused(true)
                .selected(true)
        }),
        ("unfocused", || {
            ListRow::new("r").current(true).view_focused(false)
        }),
        ("not current", || ListRow::new("r").view_focused(true)),
    ];
    for (what, row) in rows {
        let at = current_row(24., None, row);
        let drawn = at(12, 22);
        let close = drawn.iter().zip(rgb(line)).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(!close, "{what}: {drawn:02x?} at the line's place");
    }
}

/// K267 (measured, dark, scale 1): with a 16 px leading icon the frame's
/// leading line stands at the cell + 24, the icon outside it, its other
/// sides as without one; right to left mirrored.
#[test]
fn a_current_rows_frame_begins_after_its_icon() {
    use super::disabled::{assert_close, no_gpu};
    use native_theme::icons::IconData;
    if no_gpu() {
        return;
    }
    let (line, base) = (0x23262a, 0x141618);
    let square = || {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" fill="#d42235"/></svg>"##;
        IconData::Svg(svg.as_bytes().to_vec().into())
    };
    let row = move || {
        ListRow::new("r")
            .current(true)
            .view_focused(true)
            .icon(square())
            .child("Item")
    };
    let framed = current_row(26., None, row);
    // The row is x 10 to 159, y 10 to 35.
    assert_close(framed(34, 23), line, "the leading side at the cell + 24");
    assert_close(framed(35, 23), base, "inside the leading side");
    assert_close(framed(33, 23), base, "before the leading side");
    assert_close(framed(157, 23), line, "the trailing side");
    assert_close(framed(85, 11), line, "the top");
    assert_close(framed(85, 34), line, "the bottom");
    let framed = current_row_in(|_| {}, true, 26., None, row);
    assert_close(
        framed(135, 23),
        line,
        "right to left, the leading side at the cell's right − 24",
    );
    assert_close(
        framed(134, 23),
        base,
        "right to left, inside the leading side",
    );
    assert_close(
        framed(136, 23),
        base,
        "right to left, before the leading side",
    );
    assert_close(framed(12, 23), line, "right to left, the trailing side");
    assert_close(
        framed(13, 23),
        base,
        "right to left, inside the trailing side",
    );
    assert_close(framed(85, 11), line, "right to left, the top");
}

/// The current row's frame is asked with the flags its highlight is asked
/// with: a theme whose `list.item_focus` is filled under the pointer alone
/// has the frame filled with the pointer on the row and not without it.
#[test]
fn a_current_rows_frame_is_asked_under_the_pointer() {
    use super::disabled::{assert_close, no_gpu};
    use native_theme::{Color, ListRule, Paint, PartPatch, ThemePatch};
    if no_gpu() {
        return;
    }
    let (red, base) = (0xff0000, 0x141618);
    let hovered_red = |r: &mut native_theme::ResolvedTheme| {
        let fill = PartPatch::new().fill(Paint::Solid(Color::rgb(1.0, 0.0, 0.0)));
        let rule = ListRule::new()
            .states(WidgetState::FOCUSED | WidgetState::HOVER)
            .item_focus(fill);
        r.apply_patch(&ThemePatch::new().list(rule));
    };
    let row = || {
        ListRow::new("r")
            .current(true)
            .view_focused(true)
            .child("Item")
    };
    // The row is x 10 to 159, y 10 to 33; the box's inside is x 13 to 156.
    let pointed = current_row_in(hovered_red, false, 24., Some([100., 22.]), row);
    assert_close(pointed(40, 22), red, "under the pointer");
    let resting = current_row_in(hovered_red, false, 24., None, row);
    assert_close(resting(40, 22), base, "without the pointer");
}

/// A row given to a `ListItem` covers the item's own fills with
/// `list.container`'s fill at the row's state: every bundled preset states
/// one at every state a row is drawn at, light and dark, so gpui-component's
/// accent shows under none of their rows; a theme that states none leaves
/// gpui-component's own fills, as an unstated colour does everywhere. A
/// row is asked selected or not, in an unfocused view or not, disabled or
/// not (`ListRow`'s render), never hovered.
#[test]
fn every_preset_states_the_ground_a_row_covers_an_item_with() {
    use native_theme::Theme as NtTheme;
    let states = [WidgetState::NONE, WidgetState::SELECTED]
        .into_iter()
        .flat_map(|s| [s, s | WidgetState::UNFOCUSED_VIEW])
        .flat_map(|s| [s, s | WidgetState::DISABLED]);
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = NtTheme::preset(*preset).resolve(&ctx);
            for state in states.clone() {
                let ground = crate::fill_of(&r.list.container(state), "list.container");
                assert!(
                    matches!(ground, Ok(Some(_))),
                    "{preset:?} {:?} {state:?}: {ground:?}",
                    ctx.scheme
                );
            }
        }
    }
}

/// A window under kde-breeze light drawing two checkable rows 200 wide, the
/// first checked, the second disabled and unchecked, each holding a text
/// box 20 wide; `toggled` keeps what a press on a box handed on.
fn checkable_window(
    cx: &mut TestAppContext,
    toggled: Rc<RefCell<Vec<bool>>>,
) -> &mut VisualTestContext {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let text = |name: &'static str| {
                div()
                    .debug_selector(move || name.into())
                    .w(px(20.))
                    .h(px(10.))
            };
            let (first, second) = (toggled.clone(), toggled.clone());
            div()
                .w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div().debug_selector(|| ROWS[0].into()).child(
                        ListRow::new("zero")
                            .checked(true)
                            .on_check(move |on, _, _| first.borrow_mut().push(*on))
                            .child(text("text-0")),
                    ),
                )
                .child(
                    div().debug_selector(|| ROWS[1].into()).child(
                        ListRow::new("one")
                            .checked(false)
                            .disabled(true)
                            .on_check(move |on, _, _| second.borrow_mut().push(*on))
                            .child(text("text-1")),
                    ),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    cx
}

/// K822, K1007: under kde-breeze a checkable row's box is
/// `list.item_check`'s size, its stated room from the row's leading edge,
/// the text its stated room after it, and the row at least as high as the
/// box and its rooms above and below.
#[gpui::test]
fn a_checkable_rows_box_stands_where_list_item_check_says(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let part = r
        .list
        .item_check(native_theme::ListQuery::new(WidgetState::NONE));
    let m = &part.margin;
    let (Some(width), Some(height)) = (part.min_size[0], part.min_size[1]) else {
        panic!("kde-breeze states the box's size");
    };
    let cx = checkable_window(cx, Rc::default());
    let row = bounds(cx, ROWS[0]);
    let check = bounds(cx, "native-list-row-check");
    let text = bounds(cx, "text-0");
    let near = |a: Pixels, b: f32| (f32::from(a) - b).abs() < 0.01;
    assert!(
        near(check.size.width, width) && near(check.size.height, height),
        "{check:?}"
    );
    assert!(
        near(check.left() - row.left(), m.left),
        "{check:?} in {row:?}"
    );
    assert!(
        near(text.left() - check.right(), m.right),
        "{text:?} after {check:?}"
    );
    assert!(
        f32::from(row.size.height) >= m.top + height + m.bottom - 0.01,
        "{row:?} lower than the box and its rooms"
    );
}

/// K1007: a left press on an enabled row's box hands on its new state; on
/// a disabled row's box, nothing.
#[gpui::test]
fn a_press_on_a_checkable_rows_box_toggles_it(cx: &mut TestAppContext) {
    let toggled: Rc<RefCell<Vec<bool>>> = Rc::default();
    let cx = checkable_window(cx, toggled.clone());
    let boxes = |cx: &mut VisualTestContext, row: &'static str| {
        let row = bounds(cx, row);
        let check = bounds(cx, "native-list-row-check");
        point(check.center().x, row.center().y)
    };
    let at = boxes(cx, ROWS[0]);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(*toggled.borrow(), [false], "the checked box unchecked");
    let at = boxes(cx, ROWS[1]);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(*toggled.borrow(), [false], "the disabled box toggled");
}

/// An enabled selected checkable row is lettered under every preset in
/// `list.item_label` on the highlight it paints. One whose theme states no
/// place for the box is gpui-component's `ListItem`, which alone keeps the
/// window's text colour and which fills a row of a view without the focus
/// as a focused view's; it takes the caller's own colour, and a disabled one
/// is muted. The check's own colour is read nowhere: a test window has no
/// asset source, so no icon of gpui-component's is painted in it.
#[gpui::test]
fn a_selected_checkable_row_is_lettered_in_its_label_colour(base: &mut TestAppContext) {
    /// The colour a checked, selected row letters its text in, whether it
    /// draws the theme's own box, and the window's text and muted colours.
    fn lettered(
        base: &TestAppContext,
        r: &native_theme::ResolvedTheme,
        dressed: fn(ListRow) -> ListRow,
    ) -> (Hsla, bool, [Hsla; 2]) {
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |_, _| {
                let text = div()
                    .debug_selector(|| "text".into())
                    .w(px(20.))
                    .h(px(10.))
                    .child(super::disabled_icons::ink());
                let row = ListRow::new("one").checked(true).selected(true);
                div()
                    .w(px(200.))
                    .child(dressed(row).child(text))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let inked = super::disabled_icons::inked_in(cx, "text");
        let own = cx.debug_bounds("native-list-row-check").is_some();
        assert_ne!(
            own,
            cx.debug_bounds("native-list-row-item-check").is_some(),
            "one check, the theme's or the item's"
        );
        let window = cx.update(|_, cx| [cx.theme().foreground, cx.theme().muted_foreground]);
        (inked, own, window)
    }
    let same = super::button::same;
    let (mut told, mut told_unfocused) = (0, 0);
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let label = |s: WidgetState| crate::text_color_of(&r.list.item_label(s));
            let unfocused = label(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW);
            let (Some(chosen), Some(unfocused)) = (label(WidgetState::SELECTED), unfocused) else {
                continue;
            };
            let (inked, own, [window, muted]) = lettered(base, &r, |row| row);
            assert!(same(inked, chosen), "{what}: {inked:?}, not {chosen:?}");
            told += usize::from(!own && !same(window, chosen));
            let want = if own { unfocused } else { chosen };
            let (inked, _, _) = lettered(base, &r, |row| row.view_focused(false));
            assert!(
                same(inked, want),
                "{what}, no focus: {inked:?}, not {want:?}"
            );
            told_unfocused += usize::from(!own && !same(unfocused, chosen));
            if !own {
                // Of a rule of its own, faded, or of the disabled text.
                let (off, fade) = (label(WidgetState::DISABLED), r.colors.disabled_opacity);
                let want = match off.filter(|off| Some(*off) != label(WidgetState::NONE)) {
                    Some(ruled) => ruled,
                    None if fade < 1.0 => off.map_or(muted, |off| off.opacity(fade)),
                    None => crate::hsla(r.colors.disabled_text),
                };
                let looks: [fn(ListRow) -> ListRow; 4] = [
                    |row| row.disabled(true),
                    |row| row.disabled(true).view_focused(false),
                    |row| row.disabled(true).selected(false),
                    |row| row.disabled(true).checked(false).selected(false),
                ];
                for look in looks {
                    let (inked, _, _) = lettered(base, &r, look);
                    assert!(
                        same(inked, want),
                        "{what}, disabled: {inked:?}, not {want:?}"
                    );
                }
                let (inked, _, _) = lettered(base, &r, |row| row.text_color(gpui::green()));
                assert!(same(inked, gpui::green()), "{what}, own colour: {inked:?}");
            }
        }
    }
    assert!(
        told > 0 && told_unfocused > 0,
        "no preset tells the item's own text colour from the row's ({told}), or a \
         view's without the focus ({told_unfocused})"
    );
}

/// Under adwaita, which states no place for the box, a left press on the
/// check's place after a row's text hands its new state on, of an unchecked
/// row too, and the row takes no click of it; a disabled row's hands on
/// nothing.
#[gpui::test]
fn a_press_on_the_items_check_toggles_it(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    for (checked, disabled) in [(false, false), (true, false), (false, true)] {
        let toggled: Rc<RefCell<Vec<bool>>> = Rc::default();
        let clicked: Rc<RefCell<usize>> = Rc::default();
        let (kept, clicks) = (toggled.clone(), clicked.clone());
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let (kept, clicks) = (kept.clone(), clicks.clone());
                div()
                    .id("wrapper")
                    .debug_selector(|| ROWS[0].into())
                    .w(px(200.))
                    .on_click(move |_, _, _| *clicks.borrow_mut() += 1)
                    .child(
                        ListRow::new("one")
                            .checked(checked)
                            .disabled(disabled)
                            .on_check(move |on, _, _| kept.borrow_mut().push(*on))
                            .child("Row"),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let row = bounds(cx, ROWS[0]);
        let place = bounds(cx, "native-list-row-item-check");
        assert!(
            place.size.height > px(8.) && place.right() <= row.right(),
            "{place:?} in {row:?}"
        );
        cx.simulate_click(place.center(), Modifiers::default());
        redraw(cx);
        let want: &[bool] = if disabled { &[] } else { &[!checked] };
        assert_eq!(
            (toggled.borrow().as_slice(), *clicked.borrow()),
            (want, usize::from(disabled)),
            "checked {checked}, disabled {disabled}"
        );
        let on_text = point(row.left() + px(20.), row.center().y);
        cx.simulate_click(on_text, Modifiers::default());
        redraw(cx);
        assert_eq!(
            (toggled.borrow().as_slice(), *clicked.borrow()),
            (want, usize::from(disabled) + 1),
            "a click on the text, checked {checked}, disabled {disabled}"
        );
    }
}

/// Three rows selected together, as a multiple selection tells each of its
/// neighbours (`selected_neighbors`), the third with none after it.
fn selected_run<'a>(
    theme: Option<&native_theme::ResolvedTheme>,
    cx: &'a mut TestAppContext,
) -> &'a mut VisualTestContext {
    let build: Build = Box::new(|_, _| {
        let neighbours = [(false, true), (true, true), (true, false)];
        div()
            .w(px(200.))
            .flex()
            .flex_col()
            .children(ROWS.iter().zip(neighbours).enumerate().map(
                |(ix, (&name, (previous, next)))| {
                    div().debug_selector(move || name.into()).child(
                        ListRow::new(("run", ix))
                            .child("Row")
                            .selected(true)
                            .selected_neighbors(previous, next),
                    )
                },
            ))
            .into_any_element()
    });
    match theme {
        Some(r) => window_with_preset_resolved(cx, r, build),
        None => window_with(cx, None, build),
    }
}

/// Probe Q63, K1172: KDE draws each of several adjacent selected rows as
/// a lone selected one, its fill inset by the highlight's margin with all
/// four corners round, so two rows of the view's ground lie between two
/// selected rows (list y 73 and 74 at scale 1). kde-breeze states that in
/// `list.highlight(SELECTED)`'s margin, 1 above and below, and its corners,
/// which the row keeps whatever its neighbours.
#[gpui::test]
fn adjacent_selected_rows_are_drawn_apart(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let chosen = r.list.highlight(WidgetState::SELECTED);
    let fill = crate::fill_of(&chosen, "list.highlight(SELECTED)");
    let (Ok(Some(fill)), Some(radius)) = (fill, crate::radius_of(&chosen)) else {
        panic!("kde-breeze states the selected row's fill and corners");
    };
    let margin = margin_of(&chosen);
    assert_eq!(
        [margin[0], margin[2]],
        [1.0, 1.0],
        "kde-breeze's highlight margin above and below"
    );
    let cx = selected_run(Some(&r), cx);
    // The pointer off the rows, which a hovered selected row would show.
    cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
    redraw(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let fills = ROWS.map(|name| {
        let row = bounds(cx, name);
        let quad = filled(cx, row, fill).unwrap_or_else(|| {
            let seen: Vec<_> = quads_in(cx, row)
                .iter()
                .map(|q| (q.bounds, q.background.as_solid(), q.border_widths.top))
                .collect();
            panic!(
                "{name}: no selected fill {fill:?} among {seen:?}, paths {:?}",
                crate::widgets::frame::take_paths()
            )
        });
        assert_eq!(
            quad.bounds,
            inset(row, margin, scale),
            "{name}: its own inset"
        );
        let c = quad.corner_radii;
        let corners = [c.top_left, c.top_right, c.bottom_right, c.bottom_left];
        assert!(
            radius > 0.0
                && corners
                    .iter()
                    .all(|corner| *corner == c.top_left && corner.0 > 0.0),
            "{name}: a corner squared, {c:?}"
        );
        quad.bounds
    });
    for pair in fills.windows(2) {
        let [above, below] = pair else { continue };
        assert_eq!(
            below.top().0 - above.bottom().0,
            2.0 * scale,
            "the ground between two selected rows"
        );
    }
}

/// Without a theme a row is gpui-component's `ListItem`, which joins a run
/// of selected rows into one block, squaring the corners where it meets a
/// selected neighbour (list/list_item.rs, `RenderOnce for ListItem`).
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn without_a_theme_a_selected_run_is_components_block(cx: &mut TestAppContext) {
    let cx = selected_run(None, cx);
    redraw(cx);
    let active = cx.update(|_, cx| cx.theme().list_active);
    let corners = ROWS.map(|name| {
        let row = bounds(cx, name);
        let quad = filled(cx, row, active).unwrap_or_else(|| panic!("{name}: no selected fill"));
        let c = quad.corner_radii;
        (c.top_left.0, c.bottom_left.0)
    });
    assert_eq!(corners[1], (0.0, 0.0), "the middle row's corners");
    assert_eq!(corners[0].1, 0.0, "the first row's bottom corner");
    assert_eq!(corners[2].0, 0.0, "the last row's top corner");
}

/// Review 37a B MINOR 4: [`a_hovered_rows_corner_pixels_are_qts`] on GPUI
/// Fast, which gives a test no read of the composited quads: the window
/// drawn to pixels (`disabled::pixels`), the pointer on the row, shows K306's
/// corner pixels within a step of each channel.
#[cfg(feature = "gpui-fast")]
#[test]
fn a_hovered_rows_corner_pixels_are_qts_on_gpui_fast() {
    if super::disabled::no_gpu() {
        return;
    }
    let dark: &[((u32, u32), u32)] = &[((5, 76), 0x1d2124), ((4, 77), 0x1d2124)];
    let light: &[((u32, u32), u32)] = &[((5, 95), 0xe5e7e9)];
    for (ctx, pixels) in [(ThemeContext::dark(), dark), (ThemeContext::light(), light)] {
        let what = format!("{:?}", ctx.scheme);
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let build: Build = Box::new(|_, _| {
            div()
                .pl(px(2.))
                .pt(px(74.))
                .child(
                    div().w(px(175.)).child(
                        ListRow::new("zero")
                            .child("Zero")
                            .alternate(true)
                            .disabled(true)
                            .h(px(24.)),
                    ),
                )
                .into_any_element()
        });
        let at = super::disabled::pixels(&r, false, Some([60., 86.]), build);
        for &((x, y), want) in pixels {
            super::disabled::assert_close(at(x, y), want, &format!("{what}: ({x}, {y})"));
        }
    }
}

/// kde-more.md K306, K461 (probe H4 (a), measured): a hovered disabled
/// alternate row of a list at scale 1, its hover box 1 inside a row laid at
/// (2, 74), 175 by 24, as in the probe's viewport, shows the corner pixels
/// Qt's raster lays where two pieces of a corner's curve meet: #1d2124 at
/// (5, 76) and (4, 77) in dark, #e5e7e9 at (5, 95) in light, over the
/// alternate row's #1c1e20 and #ebebeb. Read as gpui-component's quad with
/// a straight edge, those pixels are the straight side's fill, #1d1f21 and
/// #e8e9e9 (K306), so this fails on a row that does not lay its box as Qt
/// does.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_hovered_rows_corner_pixels_are_qts(cx: &mut TestAppContext) {
    use super::scroll_bars::composited;
    let dark: &[((u32, u32), [u8; 3])] =
        &[((5, 76), [0x1d, 0x21, 0x24]), ((4, 77), [0x1d, 0x21, 0x24])];
    let light: &[((u32, u32), [u8; 3])] = &[((5, 95), [0xe5, 0xe7, 0xe9])];
    for (ctx, ground, pixels) in [
        (ThemeContext::dark(), 0x1c1e20_u32, dark),
        (ThemeContext::light(), 0xebebeb, light),
    ] {
        let what = format!("{:?}", ctx.scheme);
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx)),
            Box::new(move |_, _| {
                div()
                    .pl(px(2.))
                    .pt(px(74.))
                    .child(
                        div().debug_selector(|| ROWS[0].into()).w(px(175.)).child(
                            ListRow::new("zero")
                                .child("Zero")
                                .alternate(true)
                                .disabled(true)
                                .h(px(24.)),
                        ),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(1.0);
        let row = bounds(cx, ROWS[0]);
        assert_eq!(
            (f32::from(row.left()), f32::from(row.top())),
            (2., 74.),
            "{what}: the row's place"
        );
        cx.simulate_mouse_move(centre(row), None, Modifiers::default());
        redraw(cx);
        let [_, r, g, b] = ground.to_be_bytes();
        let under: Hsla = gpui::Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: 1.0,
        }
        .into();
        for &((x, y), want) in pixels {
            let got = composited(cx, x as f32 + 0.5, y as f32 + 0.5, under);
            assert_eq!(got, want, "{what}: device pixel ({x}, {y})");
        }
    }
}
