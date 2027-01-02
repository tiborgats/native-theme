//! Where a text area's text begins and ends across (0.8.4, backlog 789):
//! at the sides `text_area.field` states, those below the 4 gpui-component's
//! editor pads at its smallest size too. Read from the box gpui-base lays
//! the text in (`InputBaseState::text_bounds`), on both engines.

use gpui::{DefiniteLength, Div, relative};
use gpui_component::StyledExt as _;
use gpui_component::input::{Textarea, TextareaState};
use native_theme::{Edges, InputRule, PartPatch, ResolvedTheme, ThemePatch};

use super::*;
use crate::widgets::TextField;

/// The field's wrapper's debug selector.
const FIELD: &str = "field";

/// The field's width.
const WIDTH: f32 = 200.;

/// The left and right of the text of a text area [`WIDTH`] wide, refined as
/// the README says, each from its frame's inner edge, under `r`.
fn text_sides(cx: &mut TestAppContext, r: &ResolvedTheme) -> [f32; 2] {
    let line = crate::stroke_width_of(&r.text_area.field(WidgetState::NONE))
        .expect("the frame has a line");
    let (frame, text) = laid(cx, r, |area| div().child(area(None)));
    assert_eq!(f32::from(frame.size.width), WIDTH, "the field is laid out");
    [
        f32::from(text.left() - frame.left()) - line,
        f32::from(frame.right() - text.right()) - line,
    ]
}

/// The boxes of a wrapper [`WIDTH`] wide, as `put` makes it round the text
/// area it is handed, and of that area's text, under `r`. `put` names the
/// area's height, if it is to have one of its own.
fn laid(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    put: impl Fn(&dyn Fn(Option<DefiniteLength>) -> TextField) -> Div + 'static,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let refined = crate::geometry::text_area_xsmall(r).expect("the theme maps");
    let kept: Rc<RefCell<Option<Entity<TextareaState>>>> = Rc::default();
    let handed = kept.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("area-state", cx, |window, cx| {
                TextareaState::new(window, cx).default_value("Text")
            });
            *handed.borrow_mut() = Some(state.clone());
            let field = |height: Option<DefiniteLength>| {
                let area = Textarea::new(&state).refine_style(&refined);
                let area = match height {
                    Some(height) => area.h(height),
                    None => area,
                };
                TextField::area(&state, area)
            };
            put(&field)
                .w(px(WIDTH))
                .debug_selector(|| FIELD.into())
                .into_any_element()
        }),
    );
    redraw(cx);
    let frame = bounds(cx, FIELD);
    let state = kept.borrow().clone().expect("the field was built");
    let text = cx
        .update(|_, cx| state.read(cx).text_bounds())
        .expect("the text was laid out");
    (frame, text)
}

/// `preset`'s light theme, its text area's padding patched to `padding`.
pub(super) fn padded(preset: Preset, padding: Edges) -> ResolvedTheme {
    let mut r = preset_resolved(preset, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().text_area(InputRule::new().field(PartPatch::new().padding(padding))),
    );
    r
}

/// Stated 0 and 0, 2 and 0, 0 and 7, the text runs between those sides; it
/// began and ended 4 in wherever less was stated, the editor's own.
#[gpui::test]
fn a_text_area_s_text_starts_and_ends_at_the_stated_sides(base: &mut TestAppContext) {
    for (left, right) in [(0., 0.), (2., 0.), (0., 7.)] {
        let r = padded(Preset::KdeBreeze, Edges::new(0., right, 0., left));
        let mut cx = TestAppContext::build(base.dispatcher.clone(), None);
        assert_eq!(
            text_sides(&mut cx, &r),
            [left, right],
            "{left} at the left and {right} at the right are stated"
        );
    }
}

/// adwaita states 0 on each side itself: its text area's text began 4 in.
#[gpui::test]
fn adwaita_s_text_area_draws_its_text_from_edge_to_edge(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let padding = crate::padding_of(&r.text_area.field(WidgetState::NONE));
    assert_eq!(
        (padding[3], padding[1]),
        (Some(0.), Some(0.)),
        "precondition: adwaita states no padding across"
    );
    assert_eq!(text_sides(cx, &r), [0., 0.]);
}

/// An area as high as the field its row stretches keeps that height where a
/// side below 4 is stated: its text's box is as high as where both sides are
/// the editor's own 4, which is most of the row. In a box of no height the
/// area shrank to its rows.
#[gpui::test]
fn a_text_area_as_high_as_its_field_stays_so_at_a_stated_side(base: &mut TestAppContext) {
    let high = 160.;
    let heights = [4., 0.].map(|side| {
        let r = padded(Preset::KdeBreeze, Edges::new(0., 4., 0., side));
        let mut cx = TestAppContext::build(base.dispatcher.clone(), None);
        let (_, text) = laid(&mut cx, &r, move |area| {
            div().flex().h(px(high)).child(area(Some(relative(1.))))
        });
        f32::from(text.size.height)
    });
    let [own, nearer] = heights;
    assert!(own > high * 0.75, "precondition: {own} of {high}");
    assert_eq!(nearer, own);
}

/// Under kde-breeze, whose 5 the editor's 4 and the root's 1 make up, the
/// text stands where it stood: an area laid nearer here would put it at 1.
#[gpui::test]
fn kde_s_text_area_keeps_its_5(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(text_sides(cx, &r), [5., 5.]);
}
