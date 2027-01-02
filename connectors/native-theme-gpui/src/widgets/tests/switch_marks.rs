//! The marks of a switch's on and off (`switch.on_mark`, `switch.off_mark`)
//! and the ring round its content (`switch.container`), stated here by theme
//! patches.

use std::sync::Arc;

use native_theme::{
    Color, Corners, Edges, FocusIndicator, FocusKind, FocusTrigger, Paint, PartPatch,
    ResolvedTheme, Stroke, SwitchRule, ThemePatch, WidgetState,
};

use super::*;

const MARK: Color = Color::new(0.9, 0.3, 0.6, 1.0);
const LINE: Color = Color::new(0.2, 0.7, 0.3, 1.0);

/// A mark `size` wide and high, its corners `radius`, `away` from the
/// track's start, or from its end where `at_end`.
fn place(size: [f32; 2], radius: f32, away: f32, at_end: bool) -> PartPatch {
    let margin = if at_end {
        Edges {
            right: away,
            ..Edges::ZERO
        }
    } else {
        Edges {
            left: away,
            ..Edges::ZERO
        }
    };
    PartPatch::new()
        .min_size(size.map(Some))
        .corners(Corners::uniform(radius))
        .margin(margin)
}

/// adwaita's light theme with a track of 46 × 26 and, where `shown`, the
/// marks asked for, patched by `marks`.
fn marked(shown: bool, marks: SwitchRule) -> ResolvedTheme {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .switch(SwitchRule::new().track(PartPatch::new().min_size([Some(46.0), Some(26.0)])))
            .switch(marks),
    );
    r.switch.show_state_glyphs = Some(shown);
    r
}

/// A switch, `checked` or not, `disabled` or not, with a label.
fn a_switch(checked: bool, disabled: bool) -> Build {
    Box::new(move |_, _| {
        let switch = Switch::new("s")
            .label("Label")
            .checked(checked)
            .disabled(disabled);
        div().p(px(30.)).flex().child(switch).into_any_element()
    })
}

/// Where the mark under `selector` lies on the track: its left, its top, its
/// width and its height.
fn on_track(cx: &mut VisualTestContext, selector: &'static str) -> Option<[f32; 4]> {
    let track = bounds(cx, "native-switch-track");
    assert_eq!(track.size, gpui::size(px(46.), px(26.)), "precondition");
    cx.debug_bounds(selector).map(|mark| {
        [
            mark.left() - track.left(),
            mark.top() - track.top(),
            mark.size.width,
            mark.size.height,
        ]
        .map(f32::from)
    })
}

const ON: &str = "native-switch-on-mark";
const OFF: &str = "native-switch-off-mark";

/// GN-84.22, MAC-53.2: adwaita's two marks, macOS 15's and macOS 26's one,
/// each centred across the track at its distance from its own end, and on
/// the other side from right to left. Without the marks drawn nothing is
/// found under either selector.
#[gpui::test]
fn the_marks_lie_at_their_distances(cx: &mut TestAppContext) {
    let filled = |patch: PartPatch| patch.fill(Paint::Solid(MARK));
    let two = SwitchRule::new()
        .on_mark(filled(place([2.0, 12.0], 1.0, 12.0, false)))
        .off_mark(place([10.0, 10.0], 5.0, 8.0, true).stroke(Stroke::uniform(2.0, LINE)));
    let one = |patch: PartPatch| {
        SwitchRule::new()
            .states(WidgetState::CHECKED)
            .on_mark(filled(patch))
    };
    let cases = [
        (
            two,
            Some([12.0, 7.0, 2.0, 12.0]),
            Some([28.0, 8.0, 10.0, 10.0]),
        ),
        (
            one(place([1.0, 6.0], 0.0, 10.0, false)),
            Some([10.0, 10.0, 1.0, 6.0]),
            None,
        ),
        (
            one(place([2.0, 8.0], 1.0, 11.0, false)),
            Some([11.0, 9.0, 2.0, 8.0]),
            None,
        ),
    ];
    for (marks, on, off) in cases {
        let mut r = marked(true, marks);
        if off.is_none() {
            // adwaita's own off mark out of the way.
            let none = PartPatch::new().fill(Paint::None).stroke(Stroke::None);
            r.apply_patch(&ThemePatch::new().switch(SwitchRule::new().off_mark(none)));
        }
        for rtl in [false, true] {
            let direction = if rtl {
                gpui_base::LayoutDirection::Rtl
            } else {
                gpui_base::LayoutDirection::Ltr
            };
            cx.update(|cx| direction.set_global(cx));
            let mirrored = |place: Option<[f32; 4]>| {
                place.map(|[left, top, width, height]| {
                    let left = if rtl { 46.0 - left - width } else { left };
                    [left, top, width, height]
                })
            };
            let cx = window_with_preset_resolved(cx, &r, a_switch(true, false));
            assert_eq!(on_track(cx, ON), mirrored(on), "on, right to left {rtl}");
            assert_eq!(on_track(cx, OFF), mirrored(off), "off, right to left {rtl}");
        }
    }
}

/// The marks are drawn where `switch.show_state_glyphs` asks for them, and
/// one that states neither a fill nor a line for the switch's state is not:
/// without the state read macOS' on mark would stand on the track of a
/// switch that is off too.
#[gpui::test]
fn a_mark_shows_where_it_is_asked_for(cx: &mut TestAppContext) {
    let mark = || {
        place([2.0, 8.0], 1.0, 11.0, false)
            .fill(Paint::Solid(MARK))
            .stroke(Stroke::None)
    };
    let bare = || PartPatch::new().fill(Paint::None).stroke(Stroke::None);
    for (shown, checked) in [(true, true), (true, false), (false, true)] {
        let mut r = marked(shown, SwitchRule::new().on_mark(bare()).off_mark(bare()));
        r.apply_patch(
            &ThemePatch::new().switch(
                SwitchRule::new()
                    .states(WidgetState::CHECKED)
                    .on_mark(mark()),
            ),
        );
        let cx = window_with_preset_resolved(cx, &r, a_switch(checked, false));
        assert_eq!(
            on_track(cx, ON).is_some(),
            shown && checked,
            "shown {shown}, checked {checked}"
        );
        assert_eq!(on_track(cx, OFF), None);
    }
}

/// `switch.disabled_opacity` fades a mark with the switch: over the track on
/// the page, then over the page by the opacity. Without the fade it is drawn
/// in its own colour.
#[gpui::test]
fn a_disabled_switchs_mark_is_faded(cx: &mut TestAppContext) {
    let mark = place([2.0, 12.0], 1.0, 12.0, false).fill(Paint::Solid(MARK));
    let mut r = marked(true, SwitchRule::new().on_mark(mark));
    r.switch.disabled_opacity = Some(0.5);
    let drawn = |cx: &mut VisualTestContext| {
        let mark = bounds(cx, ON);
        cx.update(|window, _| {
            let mark = mark.scale(window.scale_factor());
            scene_quads(window)
                .into_iter()
                .filter(|quad| quad.bounds == mark)
                .find_map(|quad| quad.background.as_solid())
        })
    };
    let enabled = drawn(window_with_preset_resolved(cx, &r, a_switch(true, false)));
    assert_eq!(enabled, Some(crate::hsla(MARK)), "enabled");
    let look = SwitchLook::of(&r, true, true).expect("the switch maps");
    let page = ThemeSource::Next(&r).background().expect("a background");
    let faded = super::super::faded(
        page,
        super::super::over(page, look.track),
        crate::hsla(MARK),
        0.5,
    );
    let disabled = drawn(window_with_preset_resolved(cx, &r, a_switch(true, true)));
    assert_eq!(disabled, Some(faded), "disabled");
}

/// windows.md E134: a focus stated for `switch.container` rings the track,
/// the gap and the label as one box, 6 above and below and 5 at the sides,
/// round its corners, and the track has none. Without it read the theme's
/// own ring stands round the track.
#[gpui::test]
fn a_stated_container_rings_the_content(cx: &mut TestAppContext) {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, LINE),
        Stroke::None,
        6.0,
        None,
        Some(FocusTrigger::KeyboardOnly),
    );
    ring.offset_sides = Some(5.0);
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().switch(
            SwitchRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .container(
                    PartPatch::new()
                        .focus(Some(Arc::new(ring)))
                        .corners(Corners::uniform(2.0)),
                ),
        ),
    );
    let cx = window_with_preset_resolved(cx, &r, a_switch(false, false));
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    let row = bounds(cx, "native-switch-row");
    let content = bounds(cx, "native-switch-track").union(&bounds(cx, "native-switch-label"));
    assert_eq!((row.left(), row.right()), (content.left(), content.right()));
    let drawn = cx.debug_bounds(FOCUS_RING_SELECTOR).expect("the ring");
    let outside = Bounds::from_corners(
        point(row.left() - px(7.), row.top() - px(8.)),
        point(row.right() + px(7.), row.bottom() + px(8.)),
    );
    assert_eq!(drawn, outside, "round the content");
    let rings: Vec<(Bounds<gpui::ScaledPixels>, f32)> = cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|quad| quad.border_widths.top.0 > 0.0)
            .filter(|quad| quad.border_color == crate::hsla(LINE))
            .map(|quad| (quad.bounds, quad.corner_radii.top_left.0 / scale))
            .collect()
    });
    let scale = cx.update(|window, _| window.scale_factor());
    assert_eq!(
        rings,
        [(outside.scale(scale), 10.0)],
        "one, 2 + 6 + 2 round"
    );
}
