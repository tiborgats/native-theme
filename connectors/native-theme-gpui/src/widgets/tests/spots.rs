//! The parts of a size of their own over the box they lie in: the dot in a
//! slider's handle, the line under a segment, the lines between tabs, the
//! bar beside a selected row, the box behind a combo box's arrow and round an
//! expander's. Each is stated by a patch, its sizes those of Windows
//! (docs/platform-facts.md §2.11, §2.13, §2.15, §2.24, §2.27), in a colour no
//! preset has; no preset draws one it does not state.

use std::sync::Arc;

use gpui_component::Selectable as _;
use gpui_component::searchable_list::SearchableVec;
use native_theme::{
    Color, ComboBoxRule, Direction, Edges, ExpanderRule, ListRule, MarkShape, Paint, PartPatch,
    ResolvedTheme, SegmentedControlRule, SidebarRule, SliderRule, TabRule, ThemePatch, WidgetState,
};

use super::button::{away, settle};
use super::*;
use crate::widgets::list_row::margin_of;
use crate::widgets::{
    ColorChoice, ColorField, DropDown, DropDownState, EditableDropDown, Expander, ExpanderItem,
    ListRow, Segment, SegmentedControl, Sidebar, SidebarItem, Slider, TableParts,
};

mod scaled;

const INK: Color = Color::rgb(1.0, 0.0, 1.0);

/// A part filled with [`INK`], `width` by `height`.
fn inked(width: Option<f32>, height: Option<f32>) -> PartPatch {
    PartPatch::new()
        .fill(Paint::Solid(INK))
        .min_size([width, height])
}

/// A part of no colour.
fn clear() -> PartPatch {
    PartPatch::new().fill(Paint::Solid(Color::new(0.0, 0.0, 0.0, 0.0)))
}

fn margin(top: f32, right: f32, bottom: f32, left: f32) -> Edges {
    Edges {
        top,
        right,
        bottom,
        left,
    }
}

const DIRECTIONS: [Direction; 2] = [Direction::Ltr, Direction::Rtl];

/// `top`, `right`, `bottom` and `left`, stated for a left-to-right layout, as
/// a preset states them for `direction`: on the physical sides.
fn margin_in(direction: Direction, [top, right, bottom, left]: [f32; 4]) -> Edges {
    match direction {
        Direction::Rtl => margin(top, left, bottom, right),
        _ => margin(top, right, bottom, left),
    }
}

/// Lays the window out in `direction`, its theme's.
fn lay_out(cx: &mut VisualTestContext, direction: Direction) {
    let way = match direction {
        Direction::Rtl => gpui_base::LayoutDirection::Rtl,
        _ => gpui_base::LayoutDirection::Ltr,
    };
    cx.update(|_, cx| way.set_global(cx));
    repaint(cx);
}

/// The boxes the last frame filled with [`INK`]: left, top, width, height.
fn ink_boxes(cx: &mut VisualTestContext) -> Vec<[f32; 4]> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .iter()
            .filter(|quad| {
                quad.background.as_solid().is_some_and(|fill| {
                    let fill = fill.to_rgb();
                    fill.a > 0.9 && fill.r > 0.99 && fill.g < 0.01 && fill.b > 0.99
                })
            })
            .map(|quad| {
                let b = quad.bounds;
                [b.origin.x, b.origin.y, b.size.width, b.size.height].map(|v| v.0 / scale)
            })
            .collect()
    })
}

/// `found` is one box, `wanted` within a device pixel.
fn assert_one(found: &[[f32; 4]], wanted: [f32; 4], what: &str) {
    assert_eq!(found.len(), 1, "{what}: {found:?}");
    let near = |(a, b): (&f32, &f32)| (a - b).abs() <= 1.0;
    assert!(
        found.iter().all(|one| one.iter().zip(&wanted).all(near)),
        "{what}: {found:?}, not {wanted:?}"
    );
}

/// The box `width` by `height` in the middle of `b`.
fn in_the_middle(b: Bounds<Pixels>, width: f32, height: f32) -> [f32; 4] {
    let c = b.center();
    [
        f32::from(c.x) - width / 2.0,
        f32::from(c.y) - height / 2.0,
        width,
        height,
    ]
}

fn windows() -> ResolvedTheme {
    preset_resolved(Preset::Windows11, &ThemeContext::light())
}

fn patched(mut r: ResolvedTheme, patches: impl IntoIterator<Item = ThemePatch>) -> ResolvedTheme {
    for patch in patches {
        r.apply_patch(&patch);
    }
    r
}

/// A frame of `r`'s window as drawn with the pointer away from everything.
fn shown<'a>(
    app: &'a mut TestAppContext,
    r: &ResolvedTheme,
    build: Build,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(app, r, build);
    away(cx);
    repaint(cx);
    cx
}

/// The dot in the middle of a slider's handle, at the size of each state.
/// Without it the handle is its fill alone.
#[gpui::test]
fn a_sliders_handle_shows_its_dot_at_each_states_size(cx: &mut TestAppContext) {
    let rule = |states, size| {
        let dot = inked(Some(size), Some(size));
        ThemePatch::new().slider(SliderRule::new().states(states).thumb_dot(dot))
    };
    let stated = patched(
        windows(),
        [
            rule(WidgetState::NONE, 12.0),
            rule(WidgetState::HOVER, 14.0),
            rule(WidgetState::PRESSED, 10.0),
        ],
    );
    for (r, draws) in [(windows(), false), (stated, true)] {
        let mut app = cx.clone();
        let state = app.new(|_| SliderState::new().default_value(50.));
        let cx = shown(
            &mut app,
            &r,
            Box::new(move |_, _| {
                div()
                    .p(px(20.))
                    .child(Slider::new(&state).w(px(140.)))
                    .into_any_element()
            }),
        );
        if !draws {
            assert_eq!(ink_boxes(cx), Vec::<[f32; 4]>::new(), "no dot stated");
            continue;
        }
        let thumb = bounds(cx, "native-slider-thumb");
        let at = |size| in_the_middle(thumb, size, size);
        assert_one(&ink_boxes(cx), at(12.0), "at rest");
        cx.simulate_mouse_move(centre(thumb), None, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_one(&ink_boxes(cx), at(14.0), "hovered");
        cx.simulate_mouse_down(centre(thumb), gpui::MouseButton::Left, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_one(&ink_boxes(cx), at(10.0), "pressed");
    }
}

/// The line along the chosen segment's foot, over its fill and 2 px above
/// its edge, and the separator between two segments in its stated colour and
/// width. Without the indicator the chosen segment is its fill alone.
#[gpui::test]
fn the_chosen_segment_shows_its_line(cx: &mut TestAppContext) {
    let indicator = inked(Some(16.0), Some(3.0)).margin(margin(0.0, 0.0, 2.0, 0.0));
    let line = ThemePatch::new().segmented_control(
        SegmentedControlRule::new()
            .states(WidgetState::SELECTED)
            .indicator(indicator),
    );
    for (r, draws) in [(windows(), false), (patched(windows(), [line]), true)] {
        let mut app = cx.clone();
        let cx =
            shown(
                &mut app,
                &r,
                Box::new(|_, _| {
                    SegmentedControl::new("s")
                        .segments(["one", "two", "three"].map(|name| {
                            Segment::new(name).debug_selector(move || name.to_string())
                        }))
                        .selected(1)
                        .into_any_element()
                }),
            );
        let found = ink_boxes(cx);
        if !draws {
            assert_eq!(found, Vec::<[f32; 4]>::new(), "no line stated");
            continue;
        }
        let segment = bounds(cx, "two");
        let [left, ..] = in_the_middle(segment, 16.0, 3.0);
        let top = f32::from(segment.bottom()) - 5.0;
        assert_one(&found, [left, top, 16.0, 3.0], "the chosen one's line");
    }
}

/// The separator between two segments is the stated fill at the stated
/// width (backlog 177). Without it the segments lie side by side.
#[gpui::test]
fn two_segments_are_parted_by_their_separator(cx: &mut TestAppContext) {
    let rule = SegmentedControlRule::new().separator(inked(None, None));
    let mut r = patched(windows(), [ThemePatch::new().segmented_control(rule)]);
    r.segmented_control.separator_width = 2.0;
    let cx = shown(
        cx,
        &r,
        Box::new(|_, _| {
            SegmentedControl::new("s")
                .segments([Segment::new("one"), Segment::new("two")])
                .into_any_element()
        }),
    );
    let found = ink_boxes(cx);
    assert_eq!(found.len(), 1, "one line between two segments: {found:?}");
    assert!(
        found.iter().all(|[_, _, width, _]| near(*width, 2.0)),
        "as wide as stated: {found:?}"
    );
}

/// Three segments, the one at `selected` chosen, drawn at `scale`.
fn three_segments<'a>(
    app: &'a mut TestAppContext,
    r: &ResolvedTheme,
    (selected, disabled): (usize, bool),
    scale: f32,
) -> &'a mut VisualTestContext {
    let cx = shown(
        app,
        r,
        Box::new(move |_, _| {
            let segments = ["one", "two", "three"]
                .map(|name| Segment::new(name).debug_selector(move || name.to_string()));
            SegmentedControl::new("s")
                .segments(segments)
                .selected(selected)
                .disabled(disabled)
                .into_any_element()
        }),
    );
    cx.simulate_scale_factor_change(scale);
    repaint(cx);
    cx
}

/// A separator as high as stated stands in the middle of the segments'
/// height (macos.md 95: 12 rows on macOS 15), and is as wide at every scale
/// and place; with no height stated it is as high as the segments. Without
/// the height both would be.
#[gpui::test]
fn a_separator_is_as_high_as_stated(cx: &mut TestAppContext) {
    let stated = |height| {
        let rule = SegmentedControlRule::new().separator(inked(None, height));
        let mut r = patched(windows(), [ThemePatch::new().segmented_control(rule)]);
        r.segmented_control.separator_width = 1.0;
        r
    };
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        for (height, r) in [(None, stated(None)), (Some(12.0), stated(Some(12.0)))] {
            let mut app = cx.clone();
            let cx = three_segments(&mut app, &r, (0, false), scale);
            let segment = bounds(cx, "two");
            let found = ink_boxes(cx);
            assert_eq!(found.len(), 2, "{scale}, {height:?}: {found:?}");
            let wanted = height.unwrap_or(f32::from(segment.size.height));
            for [_, top, width, height] in found {
                let (device, pixel) = (width * scale, 1.0 / scale);
                let whole = (scale - 0.5).ceil().max(1.0);
                assert!((device - whole).abs() < 0.01, "{scale}: {device} px wide");
                assert!((height - wanted).abs() <= pixel, "{scale}: {height} high");
                let middle = top + height / 2.0;
                let off = middle - f32::from(segment.center().y);
                assert!(off.abs() <= pixel, "{scale}: {off} from the middle");
            }
        }
    }
}

/// A separator is asked with what its two neighbours are together: here it
/// is hidden beside a chosen and beside a hovered segment (GN-83.7), and in
/// a disabled control stated no colour there. Asked once for the whole
/// control, both lines would always stand.
#[gpui::test]
fn a_separator_is_stated_by_its_neighbours(cx: &mut TestAppContext) {
    let rule = |states, part| {
        let rule = SegmentedControlRule::new().states(states).separator(part);
        ThemePatch::new().segmented_control(rule)
    };
    let mut r = patched(
        windows(),
        [
            rule(WidgetState::NONE, inked(None, None)),
            rule(WidgetState::SELECTED, clear()),
            rule(WidgetState::HOVER, clear()),
        ],
    );
    r.segmented_control.separator_width = 1.0;
    for (selected, lines) in [(0, 1), (1, 0), (2, 1)] {
        let mut app = cx.clone();
        let cx = three_segments(&mut app, &r, (selected, false), 1.0);
        assert_eq!(ink_boxes(cx).len(), lines, "{selected} chosen");
        let two = bounds(cx, "two").center();
        cx.simulate_mouse_move(two, None, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert!(ink_boxes(cx).is_empty(), "none beside a hovered segment");
    }
    let off = patched(r, [rule(WidgetState::DISABLED, clear())]);
    let cx = three_segments(cx, &off, (0, true), 1.0);
    assert!(ink_boxes(cx).is_empty(), "none in a disabled control");
}

/// A separator hidden beside a pressed segment alone stands while the
/// pointer is over the segment and goes while it is pressed, the one that
/// touches no pressed segment staying (GN-83.7). Asked without the press,
/// both lines would stand throughout.
#[gpui::test]
fn a_separator_is_hidden_beside_a_pressed_segment(cx: &mut TestAppContext) {
    let rule = |states, part| {
        let rule = SegmentedControlRule::new().states(states).separator(part);
        ThemePatch::new().segmented_control(rule)
    };
    let mut r = patched(
        windows(),
        [
            rule(WidgetState::NONE, inked(None, None)),
            rule(WidgetState::PRESSED, clear()),
        ],
    );
    r.segmented_control.separator_width = 1.0;
    for (pressed, left) in [("two", 0), ("three", 1)] {
        let mut app = cx.clone();
        let cx = three_segments(&mut app, &r, (0, false), 1.0);
        let at = bounds(cx, pressed).center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_eq!(ink_boxes(cx).len(), 2, "{pressed} hovered");
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_eq!(ink_boxes(cx).len(), left, "{pressed} pressed");
    }
}

/// In a stated gap the separator stands in the middle of it, the segments
/// the gap apart and no more (GN-83.7: 1 px in 3).
#[gpui::test]
fn a_separator_stands_in_the_middle_of_the_gap(cx: &mut TestAppContext) {
    use native_theme::Direction;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let rule = SegmentedControlRule::new().separator(inked(None, Some(12.0)));
        let mut r = patched(windows(), [ThemePatch::new().segmented_control(rule)]);
        r.segmented_control.separator_width = 1.0;
        r.segmented_control.segment_gap = Some(3.0);
        r.context.direction = direction;
        let mut app = cx.clone();
        let cx = three_segments(&mut app, &r, (0, false), 1.0);
        let (mut one, mut two) = (bounds(cx, "one"), bounds(cx, "two"));
        if direction == Direction::Rtl {
            std::mem::swap(&mut one, &mut two);
        }
        let apart = f32::from(two.left() - one.right());
        assert!((apart - 3.0).abs() < 0.01, "{direction:?}: {apart} apart");
        let between = ink_boxes(cx).into_iter().any(|[left, _, width, _]| {
            (left - f32::from(one.right()) - 1.0).abs() < 0.01 && near(width, 1.0)
        });
        assert!(between, "{direction:?}: {:?}", ink_boxes(cx));
    }
}

/// With no gap between the segments (macOS: a line 1 wide) the lines on
/// both sides of the chosen segment are drawn over its opaque fill. In the
/// chosen segment's own pass, in the row's order, the line before it lay
/// under that fill and the one after it over it.
#[gpui::test]
fn the_lines_on_both_sides_of_the_chosen_segment_lie_over_it(cx: &mut TestAppContext) {
    const CHOSEN: Color = Color::rgb(0.0, 1.0, 0.0);
    let rule = SegmentedControlRule::new().separator(inked(None, None));
    let chosen = SegmentedControlRule::new()
        .states(WidgetState::SELECTED)
        .segment(PartPatch::new().fill(Paint::Solid(CHOSEN)));
    let mut r = patched(
        windows(),
        [rule, chosen].map(|rule| ThemePatch::new().segmented_control(rule)),
    );
    r.segmented_control.segment_gap = Some(0.0);
    for (scale, width) in [(1.25, 1.0), (1.25, 3.0), (2.0, 1.0), (2.0, 3.0)] {
        r.segmented_control.separator_width = width;
        let mut app = cx.clone();
        let cx = three_segments(&mut app, &r, (1, false), scale);
        let segment = bounds(cx, "two");
        let places = cx.update(|window, _| {
            let filled = |quad: &gpui::Quad, colour: Color| {
                quad.background.as_solid() == Some(crate::hsla(colour))
            };
            let middle = segment.center().x.scale(scale);
            let box_of = |before: bool| {
                scene_quads(window)
                    .into_iter()
                    .filter(|quad| filled(quad, INK))
                    .map(|quad| quad.bounds)
                    .find(|bounds| (bounds.left() < middle) == before)
            };
            let fill = scene_read::painted_place(window, &|quad| filled(quad, CHOSEN));
            let lines = [true, false].map(|before| {
                let line = box_of(before)?;
                let place = scene_read::painted_place(window, &|quad| {
                    filled(quad, INK) && quad.bounds == line
                })?;
                Some((line.intersects(&segment.scale(scale)), place))
            });
            (fill, lines)
        });
        let what = format!("{width} wide at {scale}");
        let (Some(fill), [Some(before), Some(after)]) = places else {
            panic!("{what}: the chosen fill and two lines: {places:?}");
        };
        for (over, place) in [before, after] {
            // A line of one device pixel may lie beside the segment alone.
            assert!(over || scale * width < 2.0, "{what}: precondition");
            assert!(!over || place > fill, "{what}: {places:?}");
        }
    }
}

/// A bar of four tabs, the second one selected, whose separators are hidden
/// beside a selected and beside a hovered tab: the one left at rest stands
/// between the last two, and none while either is hovered. Without them
/// nothing parts the tabs.
#[gpui::test]
fn a_bars_tabs_are_parted_beside_neither_a_selected_nor_a_hovered_one(cx: &mut TestAppContext) {
    let hidden = |states| ThemePatch::new().tab(TabRule::new().states(states).separator(clear()));
    let line = inked(Some(1.0), None).margin(margin(8.0, 0.0, 8.0, 0.0));
    let stated = patched(
        windows(),
        [
            ThemePatch::new().tab(TabRule::new().separator(line)),
            hidden(WidgetState::SELECTED),
            hidden(WidgetState::HOVER),
        ],
    );
    for (r, draws) in [(windows(), false), (stated, true)] {
        let mut app = cx.clone();
        let cx = shown(
            &mut app,
            &r,
            Box::new(|_, _| {
                TabBar::new("t")
                    .w(px(390.))
                    .children(
                        ["a", "b", "c", "d"]
                            .map(|name| Tab::new(name).debug_selector(move || name.to_string())),
                    )
                    .selected_index(1)
                    .into_any_element()
            }),
        );
        let found = ink_boxes(cx);
        if !draws {
            assert_eq!(found, Vec::<[f32; 4]>::new(), "no separator stated");
            continue;
        }
        let (c, d) = (bounds(cx, "c"), bounds(cx, "d"));
        assert_eq!(found.len(), 1, "one boundary of three: {found:?}");
        for [left, top, width, height] in found {
            let boundary = (f32::from(c.right()) + f32::from(d.left())) / 2.0;
            assert!((left - boundary).abs() <= 1.5, "{left} at {boundary}");
            assert!(near(width, 1.0), "{width} wide");
            let from = top - f32::from(c.top());
            let to = f32::from(c.bottom()) - top - height;
            assert!((from - 8.0).abs() <= 1.0, "{from} below the tab's top");
            assert!((to - 8.0).abs() <= 1.0, "{to} above its bottom");
        }
        cx.simulate_mouse_move(centre(d), None, Modifiers::default());
        settle(cx);
        repaint(cx);
        assert_eq!(
            ink_boxes(cx),
            Vec::<[f32; 4]>::new(),
            "none beside a hovered tab"
        );
    }
}

/// The bar 3 by 16, 4 from the row's highlight's start, beside the selected
/// row of a list and of a sidebar, in both reading directions; and beside a
/// table's. Without it a selected row is its highlight alone.
#[gpui::test]
fn a_selected_row_shows_its_bar(cx: &mut TestAppContext) {
    let at = WidgetState::SELECTED;
    let directed = [Preset::Windows11, Preset::KdeBreeze]
        .into_iter()
        .flat_map(|preset| DIRECTIONS.map(|direction| (preset, direction)));
    for (preset, direction) in directed {
        let bar =
            || inked(Some(3.0), Some(16.0)).margin(margin_in(direction, [0.0, 0.0, 0.0, 4.0]));
        let patch = ThemePatch::new()
            .list(ListRule::new().states(at).selection_indicator(bar()))
            .sidebar(SidebarRule::new().states(at).selection_indicator(bar()));
        let silent = preset_resolved(preset, &ThemeContext::light().with_direction(direction));
        let stated = patched(silent.clone(), [patch]);
        let in_list = margin_of(&stated.list.highlight(at));
        let in_sidebar = margin_of(&stated.sidebar.item(WidgetState::NONE));
        let list: fn(&ResolvedTheme) -> AnyElement = |_| {
            div()
                .flex()
                .flex_col()
                .child(ListRow::new("zero").child("Zero"))
                .child(
                    div()
                        .debug_selector(|| "row".into())
                        .child(ListRow::new("one").child("One").selected(true)),
                )
                .into_any_element()
        };
        let sidebar: fn(&ResolvedTheme) -> AnyElement = |_| {
            Sidebar::new("side")
                .h(px(200.))
                .item(SidebarItem::new("One").selected(true))
                .item(SidebarItem::new("Two"))
                .into_any_element()
        };
        let table: fn(&ResolvedTheme) -> AnyElement = |r| {
            let row = |ix: usize| div().id(("row", ix)).w(px(180.)).h(px(30.));
            let parts = TableParts::new(r, gpui_component::Size::default());
            let Ok(parts) = parts else {
                return div().into_any_element();
            };
            div()
                .child(parts.row(0, row(0), false))
                .child(
                    parts
                        .row(1, row(1), true)
                        .debug_selector(|| "table-row".into()),
                )
                .into_any_element()
        };
        let cases = [
            ("row", in_list, list),
            ("native-sidebar-item-0", in_sidebar, sidebar),
            ("table-row", [0.0; 4], table),
        ];
        for (selector, [above, right, below, left], build) in cases {
            for (r, draws) in [(&silent, false), (&stated, true)] {
                let mut app = cx.clone();
                let theme = r.clone();
                let cx = shown(&mut app, r, Box::new(move |_, _| build(&theme)));
                lay_out(cx, direction);
                let what = format!("{preset:?}, {selector}, {direction:?}");
                let found = ink_boxes(cx);
                if !draws {
                    assert_eq!(found, Vec::<[f32; 4]>::new(), "{what}: no bar stated");
                    continue;
                }
                let row = bounds(cx, selector);
                let x = if direction == Direction::Rtl {
                    f32::from(row.right()) - right - 7.0
                } else {
                    f32::from(row.left()) + left + 4.0
                };
                let middle = (f32::from(row.top()) + above + f32::from(row.bottom()) - below) / 2.0;
                assert_one(&found, [x, middle - 8.0, 3.0, 16.0], &what);
            }
        }
    }
}

/// The open list of a combo box, and that of a colour field, whose rows KDE
/// states as an item view's, show `combo_box.selection_indicator` at the
/// start of the selected row, and not the list's own bar, which a theme
/// states for its views. Without it the row is its highlight alone.
#[gpui::test]
fn a_drop_downs_selected_row_shows_its_own_bar(cx: &mut TestAppContext) {
    let bar = || inked(Some(3.0), Some(16.0)).margin(margin(0.0, 0.0, 0.0, 4.0));
    let at = WidgetState::SELECTED;
    let of_list = ThemePatch::new().list(ListRule::new().states(at).selection_indicator(bar()));
    let of_combo =
        ThemePatch::new().combo_box(ComboBoxRule::new().states(at).selection_indicator(bar()));
    let rows = [
        (Preset::Windows11, false),
        (Preset::KdeBreeze, false),
        (Preset::KdeBreeze, true),
    ];
    for (preset, coloured) in rows {
        let silent = preset_resolved(preset, &ThemeContext::light());
        assert!(
            !coloured || silent.combo_box.swatch.is_some(),
            "precondition: {preset:?} states a colour's row"
        );
        for (patch, draws) in [(&of_list, false), (&of_combo, true)] {
            let r = patched(silent.clone(), [patch.clone()]);
            let mut app = cx.clone();
            let cx = shown(
                &mut app,
                &r,
                Box::new(move |window, cx| {
                    if coloured {
                        let state = window.use_keyed_state("state", cx, |window, cx| {
                            let all = [("Red", gpui::red()), ("Blue", gpui::blue())]
                                .map(|(name, colour)| ColorChoice::new(name, colour));
                            DropDownState::colors(all.into(), Some(gpui::red()), window, cx)
                        });
                        return ColorField::new(&state).id("dd").into_any_element();
                    }
                    let state = window.use_keyed_state("state", cx, |window, cx| {
                        let items = SearchableVec::new(vec!["One", "Two", "Three"]);
                        let first = gpui_component::IndexPath::default();
                        DropDownState::new(items, vec![first], window, cx)
                    });
                    DropDown::new(&state).id("dd").into_any_element()
                }),
            );
            let trigger = bounds(cx, "dd");
            cx.simulate_click(centre(trigger), Modifiers::default());
            settle(cx);
            repaint(cx);
            let found = ink_boxes(cx);
            if !draws {
                assert_eq!(found, Vec::<[f32; 4]>::new(), "{preset:?}: the list's own");
                continue;
            }
            let row = bounds(cx, "native-drop-row-0-0");
            assert_eq!(found.len(), 1, "{preset:?}: {found:?}");
            for [left, top, width, height] in found {
                assert!(near(width, 3.0) && near(height, 16.0), "{preset:?}");
                let start = left - f32::from(row.left());
                assert!((3.0..=12.0).contains(&start), "{preset:?}: {start}");
                let middle = top + height / 2.0 - f32::from(row.center().y);
                assert!(middle.abs() <= 1.0, "{preset:?}: {middle} off its middle");
            }
        }
    }
}

/// The box behind the chevron of a drop-down and of an editable one: its
/// size in the middle of what its margin leaves of the column, as high up as
/// the field's middle, the chevron in its middle. Without it the field shows
/// behind the chevron. The editable one is asked under a theme with no
/// `combo_box.edit_arrow_area`, which windows-11 states in its place (W-129).
#[gpui::test]
fn a_combo_boxs_chevron_stands_on_its_box(cx: &mut TestAppContext) {
    let cases = [(false, "dd"), (true, "dd"), (false, "ec"), (true, "ec")]
        .into_iter()
        .flat_map(|(stated, selector)| DIRECTIONS.map(|way| (stated, selector, way)));
    for (stated, selector, direction) in cases {
        let context = ThemeContext::light().with_direction(direction);
        let editable = selector == "ec";
        let preset = if editable {
            Preset::Material3
        } else {
            Preset::Windows11
        };
        let mut r = preset_resolved(preset, &context);
        r.combo_box.arrow_area_width = Some(24.0);
        if stated {
            let area =
                inked(Some(16.0), Some(18.0)).margin(margin_in(direction, [0.0, 3.0, 0.0, 5.0]));
            r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().arrow_button(area)));
        }
        let mut app = cx.clone();
        let cx = shown(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    let items = SearchableVec::new(vec!["One", "Two"]);
                    let first = gpui_component::IndexPath::default();
                    DropDownState::new(items, vec![first], window, cx)
                });
                if !editable {
                    return DropDown::new(&state).id("dd").into_any_element();
                }
                let input = window.use_keyed_state("text", cx, |window, cx| {
                    gpui_component::input::InputState::new(window, cx).default_value("One")
                });
                EditableDropDown::new(&state, &input)
                    .id("ec")
                    .into_any_element()
            }),
        );
        lay_out(cx, direction);
        let found = ink_boxes(cx);
        if !stated {
            assert_eq!(found, Vec::<[f32; 4]>::new(), "{selector}: no box stated");
            continue;
        }
        let column = bounds(cx, if editable { "ec-arrow" } else { "dd-arrow" });
        let field = bounds(cx, if editable { "ec" } else { "dd" });
        // The side farther from the field's edge keeps the 5.
        let from_left = if direction == Direction::Rtl {
            3.0
        } else {
            5.0
        };
        let wanted = [
            f32::from(column.left()) + from_left,
            f32::from(field.center().y) - 9.0,
            16.0,
            18.0,
        ];
        assert!(
            near(f32::from(column.size.width), 24.0),
            "the column's width"
        );
        assert_one(&found, wanted, &format!("{selector}, {direction:?}"));
    }
}

/// A combo box draws `combo_box.chevron_shape` in place of `marks.arrow`, as
/// it stands. Without it the chevron is `marks.arrow`'s lines.
#[gpui::test]
fn a_drop_down_draws_its_own_chevron(cx: &mut TestAppContext) {
    for own in [false, true] {
        let mut r = windows();
        if own {
            r.combo_box.chevron_shape = Some(MarkShape::Boxes {
                boxes: Arc::from([[0.25, 0.0, 0.5, 0.25]]),
                corner_radius: 0.0,
            });
        }
        let chevron = native_theme::IconPatch::new()
            .size(16.0)
            .stroke_width(Some(1.0))
            .color(INK);
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().chevron(chevron)));
        let mut app = cx.clone();
        let cx = shown(
            &mut app,
            &r,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    let items = SearchableVec::new(vec!["One", "Two"]);
                    DropDownState::new(items, Vec::new(), window, cx)
                });
                DropDown::new(&state).id("dd").into_any_element()
            }),
        );
        let found = ink_boxes(cx);
        if !own {
            let boxed = found.iter().any(|[_, _, width, _]| near(*width, 8.0));
            assert!(!boxed, "the arrow is lines: {found:?}");
            continue;
        }
        let arrow = bounds(cx, "dd-arrow");
        let [left, top, ..] = in_the_middle(arrow, 16.0, 16.0);
        assert_one(&found, [left + 4.0, top, 8.0, 4.0], "the stated shape");
    }
}

/// An expander draws `expander.arrow_shape`, stated pointing down as
/// `marks.arrow` is, in its place, turned as that one is: a leading arrow
/// down while open and at the title while closed. Without it the arrow is
/// `marks.arrow`'s lines.
#[gpui::test]
fn an_expander_draws_its_own_arrow(cx: &mut TestAppContext) {
    let arrow = native_theme::IconPatch::new()
        .size(16.0)
        .stroke_width(Some(1.0))
        .color(INK);
    let arrow = ThemePatch::new().expander(ExpanderRule::new().arrow(arrow));
    for (own, open) in [(false, true), (true, true), (true, false)] {
        let mut r = patched(windows(), [arrow.clone()]);
        r.expander.arrow_side = Some(native_theme::ArrowSide::Leading);
        if own {
            r.expander.arrow_shape = Some(MarkShape::Boxes {
                boxes: Arc::from([[0.0, 0.0, 0.5, 0.25]]),
                corner_radius: 0.0,
            });
        }
        let mut app = cx.clone();
        let cx = shown(
            &mut app,
            &r,
            Box::new(move |_, _| {
                Expander::new("e")
                    .item(ExpanderItem::new("Title").open(open))
                    .into_any_element()
            }),
        );
        let found = ink_boxes(cx);
        if !own {
            let boxed = found.iter().any(|[_, _, width, _]| near(*width, 8.0));
            assert!(!boxed, "the arrow is lines: {found:?}");
            continue;
        }
        let [left, top, ..] = in_the_middle(bounds(cx, "e-arrow-0"), 16.0, 16.0);
        // Turned to the right, [x, y] stands at [y, x].
        let size = if open { [8.0, 4.0] } else { [4.0, 8.0] };
        let [width, height] = size;
        assert_one(&found, [left, top, width, height], "the stated shape");
    }
}

/// The box round an expander's arrow: its size, its margin from the title
/// row's edge, the arrow in its middle, its fill hovered as the row is; the
/// gap lies between it and the title. Without it the arrow stands at the
/// row's padding.
#[gpui::test]
fn an_expanders_arrow_stands_in_its_box(cx: &mut TestAppContext) {
    use native_theme::ArrowSide;
    let hovered = PartPatch::new().fill(Paint::Solid(INK));
    let cases = [ArrowSide::Leading, ArrowSide::Trailing]
        .into_iter()
        .flat_map(|side| DIRECTIONS.map(|direction| (side, direction)));
    for (side, direction) in cases {
        let button = PartPatch::new()
            .min_size([Some(32.0), Some(32.0)])
            .margin(margin_in(direction, [0.0, 8.0, 0.0, 20.0]));
        let context = ThemeContext::light().with_direction(direction);
        let mut r = patched(
            preset_resolved(Preset::Windows11, &context),
            [
                ThemePatch::new().expander(ExpanderRule::new().arrow_button(button)),
                ThemePatch::new().expander(
                    ExpanderRule::new()
                        .states(WidgetState::HOVER)
                        .arrow_button(hovered.clone()),
                ),
            ],
        );
        r.expander.arrow_side = Some(side);
        let mut app = cx.clone();
        let cx = shown(
            &mut app,
            &r,
            Box::new(|_, _| {
                Expander::new("e")
                    .item(ExpanderItem::new("Title"))
                    .into_any_element()
            }),
        );
        lay_out(cx, direction);
        assert_eq!(ink_boxes(cx), Vec::<[f32; 4]>::new(), "no fill at rest");
        let (row, arrow) = (bounds(cx, "e-header-0"), bounds(cx, "e-arrow-0"));
        cx.simulate_mouse_move(centre(row), None, Modifiers::default());
        settle(cx);
        repaint(cx);
        let leading = side == ArrowSide::Leading;
        let from_edge = if leading { 20.0 } else { 8.0 };
        let left = if leading == (direction == Direction::Ltr) {
            f32::from(row.left()) + from_edge
        } else {
            f32::from(row.right()) - from_edge - 32.0
        };
        let middle = f32::from(row.center().y);
        let wanted = [left, middle - 16.0, 32.0, 32.0];
        assert_one(&ink_boxes(cx), wanted, "the hovered row's box");
        let centred = f32::from(arrow.center().x) - left - 16.0;
        assert!(
            centred.abs() <= 1.0,
            "the arrow is {centred} off its middle"
        );
    }
}
