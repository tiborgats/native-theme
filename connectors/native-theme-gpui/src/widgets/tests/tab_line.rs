//! The line a tab bar stands on (`tab_bar::line`): under `tab.layout`
//! `QTabBar` the bottom side of `tab.bar`'s stroke, the bar alone or over
//! its pages, framed or in document mode, at scale 1 and below it
//! (kde-more.md K249, K440, K813, K814, K1008); under `GtkNotebook` the
//! same side across the whole bar (gnome-black-box.md GN-46, GN-78); under
//! no stated layout gpui-component's own.

use gpui::{App, Hsla};
use native_theme::{TabQuery, TabVariant, WidgetState};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::tab_bar::line::{self, Rows};

/// Where the bar reported its line ([`Part::TabBarLine`]).
type Seen = Rc<Cell<Option<Bounds<Pixels>>>>;

/// A window of `preset`'s light theme drawing a bar of two tabs, `one` and
/// `two`, the second selected, alone or over its pages, disabled where
/// `disabled` says, its line's bounds handed to `seen`.
fn line_window<'a>(
    cx: &'a mut TestAppContext,
    preset: Preset,
    pages: Option<TabPages>,
    disabled: bool,
    seen: &Seen,
) -> &'a mut VisualTestContext {
    let r = preset_resolved(preset, &ThemeContext::light());
    line_window_of(cx, &r, pages, disabled, seen)
}

/// [`line_window`] of the theme `r`.
fn line_window_of<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    pages: Option<TabPages>,
    disabled: bool,
    seen: &Seen,
) -> &'a mut VisualTestContext {
    let seen = seen.clone();
    window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let seen = seen.clone();
            let observer: PartBounds = Rc::new(move |part, b, _, _| {
                if part == Part::TabBarLine {
                    seen.set(Some(b));
                }
            });
            let bar = TabBar::new("t")
                .w_full()
                .on_part_bounds(observer)
                .disabled(disabled)
                .child(Tab::new("One").debug_selector(|| "one".into()))
                .child(Tab::new("Two").debug_selector(|| "two".into()))
                .selected_index(1);
            match pages {
                Some(pages) => bar.over_pages(pages),
                None => bar,
            }
            .into_any_element()
        }),
    )
}

/// The window drawn at `scale`, the line's bounds as the bar reported them.
fn at_scale(cx: &mut VisualTestContext, scale: f32, seen: &Seen) -> Option<Bounds<Pixels>> {
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    redraw(cx);
    seen.get()
}

/// The bottom side of kde-breeze's light `tab.bar` stroke at `state` for
/// `variant`: the line's colour and width.
fn kde_line(state: WidgetState, variant: TabVariant) -> Option<(Hsla, f32)> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let bar = r.tab.bar(TabQuery::new(state).variant(variant));
    let [_, _, bottom, _] = crate::stroke_sides(&bar, "tab.bar").ok().flatten()?;
    bottom
}

/// Whether the line's bottom lies within a device row of the bar's as gpui
/// lays it: Qt's follows the bar's height as stated, gpui's is laid on the
/// device grid.
fn near_bottom(line: Bounds<Pixels>, bar: Bounds<Pixels>, scale: f32) -> bool {
    (f32::from(line.bottom() - bar.bottom()) * scale).abs() <= 1.0 + 1e-3
}

/// Whether `a`, in logical px, lies on `b`, in device px, at `scale`.
fn on(a: f32, b: f32, scale: f32) -> bool {
    (a * scale - b).abs() < 0.01
}

/// Whether the painted quad `q`, in device px, has `b`'s bounds at `scale`.
fn lies_on(q: &gpui::Quad, b: Bounds<Pixels>, scale: f32) -> bool {
    on(f32::from(b.top()), q.bounds.origin.y.0, scale)
        && on(
            f32::from(b.bottom()),
            q.bounds.origin.y.0 + q.bounds.size.height.0,
            scale,
        )
        && on(f32::from(b.left()), q.bounds.origin.x.0, scale)
        && on(
            f32::from(b.right()),
            q.bounds.origin.x.0 + q.bounds.size.width.0,
            scale,
        )
}

/// Whether the painted quad `q`, in device px, lies within `b`'s columns at
/// `scale`.
fn within_columns(q: &gpui::Quad, b: Bounds<Pixels>, scale: f32) -> bool {
    q.bounds.origin.x.0 > f32::from(b.left()) * scale - 0.01
        && q.bounds.origin.x.0 + q.bounds.size.width.0 < f32::from(b.right()) * scale + 0.01
}

/// The painted quads filled in `colour` whose bounds are `b`'s at `scale`.
fn quads_over(
    cx: &mut VisualTestContext,
    colour: Hsla,
    b: Bounds<Pixels>,
    scale: f32,
) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(colour) && lies_on(q, b, scale))
            .collect()
    })
}

/// The places, in paint order, of the painted quads `keep` takes. Official
/// GPUI only: GPUI Fast's scene is not in paint order (`scene_read.rs`).
#[cfg(not(feature = "gpui-fast"))]
fn places(cx: &mut VisualTestContext, keep: impl Fn(&gpui::Quad) -> bool) -> Vec<usize> {
    cx.update(|window, _| {
        scene_quads(window)
            .iter()
            .enumerate()
            .filter(|(_, q)| keep(q))
            .map(|(ix, _)| ix)
            .collect()
    })
}

/// K249, K440, K813, K1008: Qt's base line, aliased at the bar's bottom
/// edge, lies on the device row whose centre is in the pixel above the
/// edge, and only where that row is one of the bar's: a bar alone 30 high
/// on rows 29 at 1, 37 at 1.25 and 59 at 2; in document mode 31 high on
/// rows 30 at 1, 38 at 1.25, 61 at 2 and 27 at 0.9, and on none at 0.75,
/// its row 23 past the bar's rows (edge 23.25). Each is one device row.
#[test]
fn the_line_lies_on_qts_aliased_row() {
    let row = |bottom: f32, scale: f32| {
        line::rows(Rows::LastDeviceRow, bottom, scale).map(|(top, end)| {
            assert!(
                ((end - top) * scale - 1.0).abs() < 1e-4,
                "{bottom} at {scale}: one device row"
            );
            (top * scale).round()
        })
    };
    for (scale, want) in [(1.0, 29.0), (1.25, 37.0), (2.0, 59.0)] {
        assert_eq!(row(30.0, scale), Some(want), "K249: a bar alone at {scale}");
    }
    for (scale, want) in [
        (1.0, Some(30.0)),
        (1.25, Some(38.0)),
        (2.0, Some(61.0)),
        (0.9, Some(27.0)),
        (0.75, None),
    ] {
        assert_eq!(
            row(31.0, scale),
            want,
            "K813, K1008: document mode at {scale}"
        );
    }
    assert_eq!(line::rows(Rows::LastDeviceRow, 31.0, 0.0), None, "no scale");
    assert_eq!(
        line::rows(Rows::LastDeviceRow, f32::NAN, 1.0),
        None,
        "no edge"
    );
}

/// K813, K1008: framed, the line is 1 logical px under the tabs, each
/// device row it covers in part blended by the part it covers: one row at
/// 1, two at 2, rows 37 and 38 at 1.25 (a half and three quarters), row 27
/// at 0.9 (nine tenths), rows 22 and 23 at 0.75 (a half and a quarter),
/// for a bar 31 high.
#[test]
fn a_framed_line_blends_the_rows_it_covers_in_part() {
    assert_eq!(
        line::rows(Rows::Band(1.0), 31.0, 1.25),
        Some((30.0, 31.0)),
        "the stroke's width, on the bar's bottom"
    );
    for (scale, want) in [
        (1.0, vec![(30.0, 1.0)]),
        (2.0, vec![(60.0, 1.0), (61.0, 1.0)]),
        (1.25, vec![(37.0, 0.5), (38.0, 0.75)]),
        (0.9, vec![(27.0, 0.9)]),
        (0.75, vec![(22.0, 0.5), (23.0, 0.25)]),
    ] {
        let got = line::band_rows(30.0, 31.0, scale);
        assert_eq!(got.len(), want.len(), "{scale}: {got:?}");
        for ((row, covered), (want_row, want_covered)) in got.iter().zip(&want) {
            assert_eq!(row, want_row, "{scale}: {got:?}");
            assert!((covered - want_covered).abs() < 1e-3, "{scale}: {got:?}");
        }
    }
}

/// gpui-component's line is its `border_b_1` as gpui lays a stroke: 1 px
/// rounded to whole device rows, at least one, on the bar's bottom.
#[test]
fn gpui_components_line_is_a_stroke_on_the_bars_bottom() {
    for (scale, rows) in [(1.0, 1.0), (1.25, 1.0), (2.0, 2.0), (0.75, 1.0)] {
        let got = line::rows(Rows::Kit, 30.0, scale);
        assert!(
            got.is_some_and(
                |(top, bottom)| bottom == 30.0 && ((bottom - top) * scale - rows).abs() < 1e-4
            ),
            "{scale}: {got:?}"
        );
    }
}

/// K249: a kde-breeze bar alone stands on its line, its last device row in
/// `tab.bar`'s stroke colour at its bottom across the bar, drawn before the
/// tabs, which cover it; the bar keeps no room for it, as high as its tabs.
#[gpui::test]
fn a_bar_alone_stands_on_its_last_device_row(cx: &mut TestAppContext) {
    let seen = Seen::default();
    let cx = line_window(cx, Preset::KdeBreeze, None, false, &seen);
    let Some((colour, _)) = kde_line(WidgetState::NONE, TabVariant::Standard) else {
        panic!("kde-breeze states the bar's line");
    };
    for scale in [1.0, 1.25, 2.0] {
        let line = at_scale(cx, scale, &seen);
        let (bar, tab) = (bounds(cx, "native-tab-bar"), bounds(cx, "two"));
        let Some(line) = line else {
            panic!("{scale}: the line was not reported");
        };
        assert_eq!(bar.bottom(), tab.bottom(), "{scale}: no room kept");
        assert!(
            on(f32::from(line.size.height), 1.0, scale),
            "{scale}: one device row: {line:?}"
        );
        assert!(
            near_bottom(line, bar, scale),
            "{scale}: the bar's last row: {line:?} on {bar:?}"
        );
        assert_eq!(
            (line.left(), line.right()),
            (bar.left(), bar.right()),
            "{scale}"
        );
        assert!(
            !quads_over(cx, colour, line, scale).is_empty(),
            "{scale}: the line is painted at {line:?}"
        );
        // No line under the selected tab: over the line's row at the tab's
        // middle the last quad painted is the tab's, within it, painted
        // after the line and not in the line's colour (at 1 and 2 its fill;
        // at 1.25, where the line's row 37 lies below the tab gpui lays 37
        // device rows high, the line's opening under it, its fill).
        #[cfg(not(feature = "gpui-fast"))]
        {
            let lines = places(cx, |q| {
                q.background.as_solid() == Some(colour) && lies_on(q, line, scale)
            });
            let at = point(tab.center().x, line.center().y);
            let over = cx.update(|window, _| {
                let at = at.scale(window.scale_factor());
                scene_quads(window)
                    .iter()
                    .enumerate()
                    .filter(|(_, q)| q.bounds.contains(&at) && !q.background.is_transparent())
                    .map(|(ix, q)| (ix, q.background.as_solid(), within_columns(q, tab, scale)))
                    .next_back()
            });
            assert!(
                lines
                    .first()
                    .is_some_and(|line| over.is_some_and(|(ix, fill, within)| ix > *line
                        && within
                        && fill != Some(colour))),
                "{scale}: the selected tab not painted over the line: {lines:?} {over:?}"
            );
        }
    }
    let line = at_scale(cx, 1.0, &seen);
    let bar = bounds(cx, "native-tab-bar");
    assert_eq!(
        line.map(|l| l.bottom()),
        Some(bar.bottom()),
        "at 1 the bar's last row"
    );
}

/// K249, K813, K814: over its pages in document mode a kde-breeze bar is as
/// high as its tabs and its line, which lies one device row in the row
/// under the tabs, from the bar's leading edge (`tab.bar` padding 0 for
/// `TabVariant::Document`), open under the selected tab: its fill runs on
/// down to the line's bottom, painted after the line.
#[gpui::test]
fn in_document_mode_the_line_lies_under_the_tabs_open_under_the_selected_one(
    cx: &mut TestAppContext,
) {
    let seen = Seen::default();
    let cx = line_window(
        cx,
        Preset::KdeBreeze,
        Some(TabPages::Document),
        false,
        &seen,
    );
    let Some((colour, width)) = kde_line(WidgetState::NONE, TabVariant::Document) else {
        panic!("kde-breeze states the document-mode line");
    };
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(look) = mapped(TabLook::of(&r), "kde-breeze's tab bar") else {
        return;
    };
    assert!(
        look.border_sides
            .is_some_and(|[_, _, bottom, _]| bottom <= px(0.)),
        "precondition: the selected tab states no line at its bottom (K249)"
    );
    for scale in [1.0, 2.0] {
        let line = at_scale(cx, scale, &seen);
        let (bar, tab) = (bounds(cx, "native-tab-bar"), bounds(cx, "two"));
        let Some(line) = line else {
            panic!("{scale}: the line was not reported");
        };
        assert!(
            on(f32::from(bar.bottom() - tab.bottom()), width * scale, scale),
            "{scale}: the bar keeps the line's room under its tabs: {tab:?} in {bar:?}"
        );
        assert!(
            on(f32::from(line.size.height), 1.0, scale),
            "{scale}: one device row: {line:?}"
        );
        assert!(
            line.top() >= tab.bottom(),
            "{scale}: under the tabs: {line:?}, {tab:?}"
        );
        assert_eq!(line.left(), bar.left(), "{scale}: from the bar's edge");
        assert!(
            !quads_over(cx, colour, line, scale).is_empty(),
            "{scale}: the line is not painted at {line:?}"
        );
        // The opening: the selected tab's fill from its bottom to the
        // line's, within the tab, painted after the line.
        let opening = |q: &gpui::Quad| {
            q.background.as_solid() == Some(look.active)
                && on(f32::from(tab.bottom()), q.bounds.origin.y.0, scale)
                && on(
                    f32::from(line.bottom()),
                    q.bounds.origin.y.0 + q.bounds.size.height.0,
                    scale,
                )
                && within_columns(q, tab, scale)
        };
        let opened = cx.update(|window, _| scene_quads(window).iter().any(opening));
        assert!(
            opened,
            "{scale}: the line is not open under the selected tab"
        );
        #[cfg(not(feature = "gpui-fast"))]
        {
            let lines = places(cx, |q| {
                q.background.as_solid() == Some(colour) && lies_on(q, line, scale)
            });
            let fills = places(cx, opening);
            assert!(
                lines
                    .first()
                    .is_some_and(|line| fills.iter().any(|fill| fill > line)),
                "{scale}: the opening not painted over the line: {lines:?} {fills:?}"
            );
        }
    }
}

/// K813, K814: framed, the line is the stroke's width in logical px from
/// the bar's leading padding (1, kde-breeze's `tab.bar` padding), each
/// device row it covers painted in its colour by the part it covers.
#[gpui::test]
fn framed_the_line_is_the_strokes_width_from_the_leading_padding(cx: &mut TestAppContext) {
    let seen = Seen::default();
    let cx = line_window(cx, Preset::KdeBreeze, Some(TabPages::Framed), false, &seen);
    let Some((colour, width)) = kde_line(WidgetState::NONE, TabVariant::Standard) else {
        panic!("kde-breeze states the framed line");
    };
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let [_, _, _, left] = crate::padding_of(&r.tab.bar(WidgetState::NONE));
    let Some(left) = left else {
        panic!("kde-breeze states the bar's leading padding (K814)");
    };
    for scale in [1.0, 1.25, 2.0] {
        let line = at_scale(cx, scale, &seen);
        let bar = bounds(cx, "native-tab-bar");
        let Some(line) = line else {
            panic!("{scale}: the line was not reported");
        };
        assert!(
            (f32::from(line.size.height) - width).abs() < 1e-4,
            "{scale}: the stroke's width: {line:?}"
        );
        assert!(
            (f32::from(line.left() - bar.left()) - left).abs() < 1e-4,
            "{scale}: from the leading padding: {line:?} in {bar:?}"
        );
        let rows = line::band_rows(f32::from(line.top()), f32::from(line.bottom()), scale);
        assert!(!rows.is_empty(), "{scale}: rows covered");
        for (row, covered) in rows {
            let painted = cx.update(|window, _| {
                scene_quads(window).into_iter().any(|q| {
                    q.background.as_solid().is_some_and(|c| {
                        (c.h, c.s, c.l) == (colour.h, colour.s, colour.l)
                            && (c.a - colour.a * covered).abs() < 1e-3
                    }) && (q.bounds.origin.y.0 - row).abs() < 0.01
                        && (q.bounds.size.height.0 - 1.0).abs() < 0.01
                })
            });
            assert!(painted, "{scale}: row {row} not painted at {covered}");
        }
    }
}

/// K440, K1008: below 1 the line is Qt's aliased row, one device row where
/// it lies in the bar's rows, near the bar's bottom, and none where it lies
/// past them, reported then as no height at the bar's bottom with nothing
/// painted.
#[gpui::test]
fn below_one_the_line_is_one_aliased_row_or_none(cx: &mut TestAppContext) {
    let seen = Seen::default();
    let cx = line_window(
        cx,
        Preset::KdeBreeze,
        Some(TabPages::Document),
        false,
        &seen,
    );
    let Some((colour, _)) = kde_line(WidgetState::NONE, TabVariant::Document) else {
        panic!("kde-breeze states the document-mode line");
    };
    for scale in [0.9, 0.75, 0.6, 0.5] {
        let line = at_scale(cx, scale, &seen);
        let bar = bounds(cx, "native-tab-bar");
        let Some(line) = line else {
            panic!("{scale}: the line was not reported");
        };
        if line.size.height > px(0.) {
            assert!(
                on(f32::from(line.size.height), 1.0, scale),
                "{scale}: {line:?}"
            );
            assert!(
                near_bottom(line, bar, scale),
                "{scale}: the bar's last row: {line:?} on {bar:?}"
            );
            assert!(
                !quads_over(cx, colour, line, scale).is_empty(),
                "{scale}: painted"
            );
        } else {
            assert_eq!(line.top(), bar.bottom(), "{scale}: at the bar's bottom");
            let painted = cx.update(|window, _| {
                scene_quads(window).into_iter().any(|q| {
                    q.background.as_solid() == Some(colour)
                        && q.bounds.size.width.0 >= f32::from(bar.size.width) * scale / 2.0
                })
            });
            assert!(!painted, "{scale}: no line painted where none is drawn");
        }
    }
}

/// K881's line on a disabled bar: `tab.bar`'s stroke at `DISABLED`, the
/// Disabled group's frame line, not the one at rest.
#[gpui::test]
fn a_disabled_bar_stands_on_the_disabled_line(cx: &mut TestAppContext) {
    let seen = Seen::default();
    let cx = line_window(cx, Preset::KdeBreeze, None, true, &seen);
    let (rest, disabled) = (
        kde_line(WidgetState::NONE, TabVariant::Standard),
        kde_line(WidgetState::DISABLED, TabVariant::Standard),
    );
    let (Some((rest, _)), Some((disabled, _))) = (rest, disabled) else {
        panic!("kde-breeze states the line at rest and disabled");
    };
    assert_ne!(rest, disabled, "precondition: the two lines differ");
    let Some(line) = at_scale(cx, 1.0, &seen) else {
        panic!("the line was not reported");
    };
    assert!(
        !quads_over(cx, disabled, line, 1.0).is_empty(),
        "the disabled line"
    );
    assert!(
        quads_over(cx, rest, line, 1.0).is_empty(),
        "not the line at rest"
    );
}

/// Under a theme that states no `tab.layout` the bar stands on
/// gpui-component's line, 1 px in its `border` token on the bar's bottom
/// across it; over its pages it draws none and reports none, what parts it
/// from them being the application's, the bar as high.
#[gpui::test]
fn under_no_stated_layout_a_bar_alone_stands_on_gpui_components_line(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(
        (r.tab.layout, r.tab.active_outward_corner_radius),
        (None, None),
        "precondition: material-3 states no tab.layout and no foot"
    );
    let mut heights = Vec::new();
    for pages in [None, Some(TabPages::Document), Some(TabPages::Framed)] {
        let seen = Seen::default();
        let mut app = cx.clone();
        let cx = line_window(&mut app, Preset::Material3, pages, false, &seen);
        let line = at_scale(cx, 1.0, &seen);
        let bar = bounds(cx, "native-tab-bar");
        let last = Bounds::new(
            gpui::point(bar.left(), bar.bottom() - px(1.)),
            gpui::size(bar.size.width, px(1.)),
        );
        let alone = pages.is_none();
        assert_eq!(
            line,
            alone.then_some(last),
            "{pages:?}: 1 px on the bar's bottom, alone"
        );
        let border = cx.update(|_, cx: &mut App| gpui_component::Theme::global(cx).border);
        assert_eq!(
            !runs_on(cx, border, last).is_empty(),
            alone,
            "{pages:?}: in gpui-component's border, alone"
        );
        heights.push(bar.size.height);
    }
    assert_eq!(
        heights.first(),
        heights.last(),
        "over its pages the bar is no higher"
    );
}

/// The columns, in device px, of the painted quads filled in `colour` on
/// the 1 px `row` of a frame drawn at 1, those that touch run together.
fn runs_on(cx: &mut VisualTestContext, colour: Hsla, row: Bounds<Pixels>) -> Vec<(f32, f32)> {
    let mut runs: Vec<(f32, f32)> = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background.as_solid() == Some(colour)
                    && on(f32::from(row.top()), q.bounds.origin.y.0, 1.0)
                    && on(1.0, q.bounds.size.height.0, 1.0)
            })
            .map(|q| {
                let left = q.bounds.origin.x.0;
                (left, left + q.bounds.size.width.0)
            })
            .collect()
    });
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f32, f32)> = Vec::new();
    for (left, right) in runs {
        match out.last_mut() {
            Some(last) if left <= last.1 + 0.01 => last.1 = last.1.max(right),
            _ => out.push((left, right)),
        }
    }
    out
}

/// Under every preset that states no `tab.layout` and no foot, a bar's line
/// lies over its resting tabs, whatever their fill, at rest, under the
/// pointer and disabled, whole from the bar's start to its end but under
/// the selected tab, as gpui-component's clear resting tabs show it; under
/// one whose bar states it has no line, the macOS presets' (macos.md 109:
/// the tabs alone are drawn), there is none.
#[gpui::test]
fn gpui_components_line_is_whole_under_the_resting_tabs(cx: &mut TestAppContext) {
    let (mut seen_filled, mut seen_bare) = (0, 0);
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            if r.tab.layout.is_some() || r.tab.active_outward_corner_radius.is_some() {
                continue;
            }
            let bar = r.tab.bar(WidgetState::NONE);
            let bare = bar.stated.contains(native_theme::PartStated::STROKE);
            if bare {
                assert_eq!(bar.stroke, native_theme::Stroke::None, "{preset:?}");
                seen_bare += 1;
            } else {
                let resting = crate::fill_color(&r.tab.tab(WidgetState::NONE));
                seen_filled += usize::from(resting.is_some_and(|fill| fill.a >= 1.0));
            }
            for disabled in [false, true] {
                let mut app = cx.clone();
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |_, _| {
                        TabBar::new("t")
                            .w_full()
                            .disabled(disabled)
                            .child(Tab::new("One").debug_selector(|| "one".into()))
                            .child(Tab::new("Two").debug_selector(|| "two".into()))
                            .child(Tab::new("Three").debug_selector(|| "three".into()))
                            .selected_index(1)
                            .into_any_element()
                    }),
                );
                cx.simulate_scale_factor_change(1.0);
                redraw(cx);
                for hovered in [false, true] {
                    if hovered {
                        let at = bounds(cx, "one").center();
                        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
                        redraw(cx);
                    }
                    let bar = bounds(cx, "native-tab-bar");
                    let two = bounds(cx, "two");
                    let last = Bounds::new(
                        gpui::point(bar.left(), bar.bottom() - px(1.)),
                        gpui::size(bar.size.width, px(1.)),
                    );
                    let border =
                        cx.update(|_, cx: &mut App| gpui_component::Theme::global(cx).border);
                    let state = if disabled {
                        WidgetState::DISABLED
                    } else {
                        WidgetState::NONE
                    };
                    let dim = crate::widgets::dim::Dim::of(&r).at(state);
                    let border = crate::widgets::colour_at(border, dim);
                    let runs = runs_on(cx, border, last);
                    let what = format!(
                        "{preset:?} {:?}, off {disabled}, hover {hovered}",
                        ctx.scheme
                    );
                    if bare {
                        assert!(runs.is_empty(), "{what}: {runs:?}");
                        continue;
                    }
                    let (Some(first), Some(end)) = (runs.first(), runs.last()) else {
                        panic!("{what}: no line");
                    };
                    assert!(
                        near(first.0, f32::from(bar.left()))
                            && first.1 >= f32::from(two.left()) - 0.51,
                        "{what}: from the bar's start to the selected tab: {runs:?}"
                    );
                    assert!(
                        near(end.1, f32::from(bar.right()))
                            && end.0 <= f32::from(two.right()) + 0.51,
                        "{what}: from the selected tab to the bar's end: {runs:?}"
                    );
                    // Each resting tab draws its part after its fill: the
                    // fill would cover a line drawn under the tabs.
                    for name in ["one", "three"] {
                        let tab = bounds(cx, name);
                        let own = cx.update(|window, _| {
                            scene_quads(window).iter().any(|q| {
                                q.background.as_solid() == Some(border)
                                    && on(f32::from(last.top()), q.bounds.origin.y.0, 1.0)
                                    && within_columns(q, tab, 1.0)
                            })
                        });
                        assert!(own, "{what}: tab {name} draws no line over its fill");
                    }
                }
            }
        }
    }
    assert!(seen_filled > 0, "precondition: a resting tab has a fill");
    assert!(seen_bare > 0, "precondition: a bar states it has no line");
}

/// Where the theme states no line under the tabs and its selected tab curves
/// out at its feet, a bar alone stands on none, as gpui-component's `Folder`
/// bar: it would show in the room the bar keeps for the feet at its ends
/// alone, the tabs over the rest. material-3, given windows-11's feet, whose
/// bar has a line of its own.
#[gpui::test]
fn a_bar_whose_tab_curves_out_stands_on_no_line(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
    r.tab.active_outward_corner_radius = windows.tab.active_outward_corner_radius;
    let bar = r.tab.bar(TabQuery::new(WidgetState::NONE));
    assert!(
        r.tab.layout.is_none()
            && crate::stroke_sides(&bar, "tab.bar").is_ok_and(|sides| sides.is_none())
            && r.tab.active_outward_corner_radius.is_some_and(|r| r > 0.0),
        "precondition"
    );
    let seen = Seen::default();
    let cx = line_window_of(cx, &r, None, false, &seen);
    assert_eq!(at_scale(cx, 1.0, &seen), None);
    let bar = bounds(cx, "native-tab-bar");
    let last = Bounds::new(
        gpui::point(bar.left(), bar.bottom() - px(1.)),
        gpui::size(bar.size.width, px(1.)),
    );
    let border = cx.update(|_, cx: &mut App| gpui_component::Theme::global(cx).border);
    assert!(quads_over(cx, border, last, 1.0).is_empty());
}

/// Under no stated layout the bottom side of `tab.bar`'s stroke, where the
/// theme states it, lies on the bar's bottom from its start to its end, over
/// the resting tabs' fills, alone and over the pages, and not under the
/// selected tab, whose fill here is half clear; the bar is as high as
/// without it. Drawn as gpui-component's alone is, under windows-11, whose
/// selected tab curves out, no line would show at all.
#[gpui::test]
fn a_stated_line_is_open_under_the_selected_tab(cx: &mut TestAppContext) {
    use native_theme::{
        Color, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, TabRule, ThemePatch,
    };
    let ink = Color::rgb(1.0, 0.0, 1.0);
    let side = StrokeSide {
        width: 1.0,
        paint: Paint::Solid(ink),
    };
    let none = StrokeSide::default;
    let line = Stroke::sides(none(), none(), side, none(), StrokeAlign::default());
    let clear = Paint::Solid(Color::new(0.5, 0.5, 0.5, 0.5));
    let silent = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let mut stated = silent.clone();
    stated.apply_patch(&ThemePatch::new().tab(TabRule::new().bar(PartPatch::new().stroke(line))));
    stated.apply_patch(
        &ThemePatch::new().tab(
            TabRule::new()
                .states(WidgetState::SELECTED)
                .tab(PartPatch::new().fill(clear)),
        ),
    );
    for pages in [None, Some(TabPages::Document), Some(TabPages::Framed)] {
        let mut heights = Vec::new();
        for (r, draws) in [(&silent, false), (&stated, true)] {
            let mut app = cx.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                r,
                Box::new(move |_, _| {
                    let bar = TabBar::new("t")
                        .w_full()
                        .child(Tab::new("One").debug_selector(|| "one".into()))
                        .child(Tab::new("Two").debug_selector(|| "two".into()))
                        .child(Tab::new("Three").debug_selector(|| "three".into()))
                        .selected_index(1);
                    match pages {
                        Some(pages) => bar.over_pages(pages),
                        None => bar,
                    }
                    .into_any_element()
                }),
            );
            cx.simulate_scale_factor_change(1.0);
            redraw(cx);
            let bar = bounds(cx, "native-tab-bar");
            heights.push(bar.size.height);
            let last = Bounds::new(
                gpui::point(bar.left(), bar.bottom() - px(1.)),
                gpui::size(bar.size.width, px(1.)),
            );
            let ink = crate::hsla(ink);
            let runs = runs_on(cx, ink, last);
            if !draws {
                assert!(runs.is_empty(), "{pages:?}: no line stated: {runs:?}");
                continue;
            }
            let two = bounds(cx, "two");
            let wanted = [
                (f32::from(bar.left()), f32::from(two.left())),
                (f32::from(two.right()), f32::from(bar.right())),
            ];
            assert_eq!(runs.len(), 2, "{pages:?}: {runs:?}");
            for (run, wanted) in runs.iter().zip(wanted) {
                assert!(
                    (run.0 - wanted.0).abs() <= 1.0 && (run.1 - wanted.1).abs() <= 1.0,
                    "{pages:?}: {run:?}, not {wanted:?}"
                );
            }
            for name in ["one", "three"] {
                let tab = bounds(cx, name);
                let own = cx.update(|window, _| {
                    scene_quads(window).iter().any(|q| {
                        q.background.as_solid() == Some(ink)
                            && on(f32::from(last.top()), q.bounds.origin.y.0, 1.0)
                            && within_columns(q, tab, 1.0)
                    })
                });
                assert!(own, "{pages:?}: tab {name} draws no line over its fill");
            }
        }
        assert_eq!(heights.first(), heights.last(), "{pages:?}: no higher");
    }
}

/// GN-46, GN-78, GN-80, `TabLayout::GtkNotebook`: the bar stands on the
/// bottom side of `tab.bar`'s stroke, as thick as it states, on the bar's
/// bottom across the whole bar, though its tabs start at its padding, in
/// the stroke's colour; it takes no room, so over its pages the bar is no
/// higher; the resting tab draws no fill over it.
#[gpui::test]
fn under_gtk_notebook_the_line_is_the_bars_stroke_across_the_whole_bar(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(
        r.tab.layout,
        Some(native_theme::TabLayout::GtkNotebook),
        "precondition: adwaita lays GTK's notebook"
    );
    let part = r.tab.bar(TabQuery::new(WidgetState::NONE));
    let stroke = crate::stroke_sides(&part, "tab.bar")
        .ok()
        .flatten()
        .and_then(|[_, _, bottom, _]| bottom);
    assert!(stroke.is_some(), "adwaita states the line");
    let [_, _, _, lead] = crate::padding_of(&part);
    assert!(lead.is_some_and(|lead| lead > 0.0), "adwaita pads the bar");
    let (Some((colour, width)), Some(lead)) = (stroke, lead) else {
        return;
    };
    let mut heights = Vec::new();
    for pages in [None, Some(TabPages::Document)] {
        let seen = Seen::default();
        let mut app = cx.clone();
        let cx = line_window(&mut app, Preset::Adwaita, pages, false, &seen);
        let line = at_scale(cx, 1.0, &seen);
        assert!(line.is_some(), "{pages:?}: the line was reported");
        let Some(line) = line else {
            return;
        };
        let bar = bounds(cx, "native-tab-bar");
        assert!(
            near(f32::from(line.bottom()), f32::from(bar.bottom()))
                && near(f32::from(line.size.height), width),
            "{pages:?}: {width} px on the bar's bottom: {line:?}, {bar:?}"
        );
        assert_eq!(
            (line.left(), line.right()),
            (bar.left(), bar.right()),
            "{pages:?}: across the whole bar"
        );
        let one = bounds(cx, "one");
        assert!(
            near(f32::from(one.left() - bar.left()), lead),
            "{pages:?}: the first tab from the bar's padding: {one:?}, {bar:?}"
        );
        let same = |c: Hsla| c.h == colour.h && c.s == colour.s && c.l == colour.l;
        let painted = cx.update(|window, _| {
            scene_quads(window).into_iter().any(|q| {
                q.background.as_solid().is_some_and(same)
                    && within_columns(&q, line, 1.0)
                    && near(q.bounds.size.width.0, f32::from(line.size.width))
            })
        });
        assert!(painted, "{pages:?}: in the stroke's colour, across the bar");
        let filled = cx.update(|window, _| {
            scene_quads(window).into_iter().any(|q| {
                q.background.as_solid().is_some_and(|c| c.a > 0.0) && lies_on(&q, one, 1.0)
            })
        });
        assert!(!filled, "{pages:?}: the resting tab draws no fill");
        heights.push(bar.size.height);
    }
    assert_eq!(
        heights.first(),
        heights.last(),
        "the line takes no room: over its pages the bar is no higher"
    );
}
