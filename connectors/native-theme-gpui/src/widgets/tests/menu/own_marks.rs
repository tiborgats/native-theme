//! A menu's own check mark and submenu arrow (`menu.check_shape`,
//! `menu.submenu_arrow_shape`, fits.md M6).

use native_theme::{
    CheckboxRule, Color, IconPatch, MarkShape, MenuCheckStyle, MenuRule, ThemePatch,
};

use super::super::overlay::fills;
use super::*;

/// One box in the lower half of a mark's square, twice as wide as high: an
/// arrow of it points down.
fn low_box() -> MarkShape {
    MarkShape::Boxes {
        boxes: [[0.25, 0.5, 0.5, 0.25]].into(),
        corner_radius: 0.0,
    }
}

/// The boxes painted wholly inside `mark`, from its middle to their own, and
/// their sizes. kde-breeze's own marks are lines, which are no boxes.
fn boxes_in(cx: &mut VisualTestContext, mark: Bounds<Pixels>) -> Vec<[f32; 4]> {
    let middle = mark.center();
    fills(cx)
        .into_iter()
        .filter(|(b, c)| {
            c.a > 0.0
                && b.size.width < mark.size.width * 0.75
                && b.size.height < mark.size.height * 0.75
                && mark.contains(&b.origin)
                && mark.contains(&b.center())
        })
        .map(|(b, _)| {
            let at = b.center() - middle;
            [at.x, at.y, b.size.width, b.size.height].map(f32::from)
        })
        .collect()
}

/// Whether `got` is the one box `want`, to a device pixel.
fn one(got: &[[f32; 4]], want: [f32; 4]) -> bool {
    matches!(got, [b] if b.iter().zip(want).all(|(b, want)| (b - want).abs() <= 1.0))
}

/// A checked row's mark has `menu.check_shape`, in a check box and alone;
/// where the theme states none it has `marks.check`, lines. Without the
/// reader there is no box in either.
#[gpui::test]
fn a_checked_row_has_the_menus_own_check(base: &mut TestAppContext) {
    for style in [MenuCheckStyle::Indicator, MenuCheckStyle::Mark] {
        for own in [true, false] {
            let mut r = kde();
            assert!(
                matches!(r.marks.check, Some(MarkShape::Lines { .. })),
                "precondition"
            );
            r.menu.check_style = Some(style);
            r.menu.check_shape = own.then(low_box);
            let mut app = base.clone();
            let (cx, stage) = stage(&mut app, &r, Rc::new(Cell::new(40.)));
            open(cx, &stage, |b| b.item(MenuItem::new("Wrap").checked(true)));
            let mark = match style {
                MenuCheckStyle::Mark => part(cx, "check", 0, 0),
                _ => bounds(cx, "native-checkbox-mark"),
            };
            let side = f32::from(mark.size.width);
            let got = boxes_in(cx, mark);
            if own {
                let want = [0.0, side * 0.125, side * 0.5, side * 0.25];
                assert!(one(&got, want), "{style:?}: {got:?} in {mark:?}");
            } else {
                assert!(got.is_empty(), "{style:?}, unstated: {got:?}");
            }
        }
    }
}

/// A bare mark is drawn as `menu.check` states it: 10 wide and magenta at
/// rest, green in the highlighted row. Unstated it has the check box's
/// mark's size and the item's text's colour, and never the check box's
/// mark's, here red. Without the reader the mark is as large as the check
/// box's whatever the theme states.
#[gpui::test]
fn a_bare_mark_is_the_menus_own(base: &mut TestAppContext) {
    let [magenta, green, red] =
        [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]].map(|[r, g, b]| Color::rgb(r, g, b));
    let mut r = kde();
    r.menu.check_style = Some(MenuCheckStyle::Mark);
    r.menu.check_shape = Some(MarkShape::Boxes {
        boxes: [[0.0, 0.0, 1.0, 1.0]].into(),
        corner_radius: 0.0,
    });
    let red_box = CheckboxRule::new().checkmark(IconPatch::new().color(red));
    r.apply_patch(&ThemePatch::new().checkbox(red_box));
    let size = r.checkbox.checkmark(WidgetState::NONE).size;
    let text = r.menu.item_label(WidgetState::NONE).color;
    // The sizes and the colours of the squares painted in the first row's
    // check, as the pointer is on the row or not.
    let drawn = |r: &ResolvedTheme, over: bool| {
        let mut app = base.clone();
        let (cx, stage) = stage(&mut app, r, Rc::new(Cell::new(40.)));
        open(cx, &stage, |b| b.item(MenuItem::new("Wrap").checked(true)));
        if over {
            let row = part(cx, "check", 0, 0).center();
            cx.simulate_mouse_move(row, None, Modifiers::default());
            redraw(cx);
        }
        let mark = part(cx, "check", 0, 0);
        fills(cx)
            .into_iter()
            .filter(|(b, _)| {
                mark.contains(&b.center()) && b.size.width <= mark.size.width + px(0.5)
            })
            .map(|(b, c)| (f32::from(b.size.width), c))
            .collect::<Vec<_>>()
    };
    let one = |got: &[(f32, gpui::Hsla)], side: f32, colour: Color| {
        matches!(got, [(w, c)] if (w - side).abs() <= 0.5
            && rgba8(*c) == rgba8(crate::hsla(colour)))
    };
    let got = drawn(&r, false);
    assert!(one(&got, size, text), "unstated: {got:?}, {size}");

    let own = IconPatch::new().size(10.0).color(magenta);
    let lit = MenuRule::new()
        .states(WidgetState::HOVER)
        .check(IconPatch::new().color(green));
    r.apply_patch(&ThemePatch::new().menu(MenuRule::new().check(own)).menu(lit));
    for (over, colour) in [(false, magenta), (true, green)] {
        let got = drawn(&r, over);
        assert!(one(&got, 10.0, colour), "highlighted {over}: {got:?}");
    }
}

/// A submenu's arrow has `menu.submenu_arrow_shape`, turned to the side the
/// submenu opens on; where the theme states none it is `marks.arrow`, a
/// line. Without the reader there is no box, and unturned the box lies under
/// the middle and is wider than high.
#[gpui::test]
fn a_submenus_arrow_is_the_menus_own(base: &mut TestAppContext) {
    for own in [true, false] {
        let mut r = kde();
        assert!(
            matches!(r.marks.arrow, Some(MarkShape::Lines { .. })),
            "precondition"
        );
        r.menu.submenu_arrow_shape = own.then(low_box);
        let side = r.menu.submenu_arrow(WidgetState::NONE).size;
        let mut app = base.clone();
        let (cx, stage) = stage(&mut app, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
        });
        let arrow = part(cx, "arrow", 0, 0);
        let got = boxes_in(cx, arrow);
        if own {
            let want = [side * 0.125, 0.0, side * 0.25, side * 0.5];
            assert!(one(&got, want), "{got:?} in {arrow:?}");
        } else {
            assert!(got.is_empty(), "unstated: {got:?}");
        }
    }
}
