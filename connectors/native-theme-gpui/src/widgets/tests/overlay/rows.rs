//! A dialog's title beside its close button, and its buttons where one row
//! has no room for them.

use gpui_base::LayoutDirection;
use native_theme::{DialogButtonAlign, DialogButtonRole as Role, DialogButtonShares};

use super::*;

const BUTTONS: [&str; 3] = [
    "native-dialog-button-0",
    "native-dialog-button-1",
    "native-dialog-button-2",
];

/// The panel and the buttons OK, Cancel and one with a long label, of the
/// role `long`, under `r` in a window `width` wide.
fn laid(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    width: f32,
    long: Role,
) -> (Bounds<Pixels>, [Bounds<Pixels>; 3]) {
    install(cx, r);
    let (mut cx, _) = root_window(cx, size(px(width), px(700.)));
    open(&mut cx, move |dialog| {
        dialog.title("Title").child("Body").role_buttons([
            (Role::Accept, DialogButton::new("OK")),
            (Role::Reject, DialogButton::new("Cancel")),
            (long, DialogButton::new("Restore all of the defaults")),
        ])
    });
    settle(&mut cx);
    redraw(&mut cx);
    let panel = bounds(&mut cx, "native-dialog-0");
    (panel, BUTTONS.map(|name| bounds(&mut cx, name)))
}

/// `r` with neither rule of a narrow row stated.
fn unstated(r: &ResolvedTheme) -> ResolvedTheme {
    let mut r = r.clone();
    r.dialog.button_row_stacks = None;
    r.dialog.button_row_shares = None;
    r
}

/// How wide each button is in itself, and a window too narrow by `short`
/// for the row of all three.
fn natural(cx: &mut TestAppContext, r: &ResolvedTheme, short: f32) -> ([f32; 3], f32) {
    let (panel, buttons) = laid(cx, &unstated(r), 1000., Role::Reset);
    let widths = buttons.map(|b| f32::from(b.size.width));
    let row = widths.iter().sum::<f32>() + 2.0 * r.dialog.button_gap;
    assert!(row < f32::from(panel.size.width), "one row");
    (widths, row - short)
}

/// K1070: kde-breeze's standard buttons are each at most an equal share of
/// the footer inside its padding, the gaps between them taken off, whether
/// the window is wide or narrow: the longest is cut first, what a narrower
/// one leaves goes to no other, and the row stays one, 8 from the panel's
/// trailing edge. Without the reader the long one is whole, in a row of its
/// own where the window is narrow.
#[gpui::test]
fn standard_buttons_share_their_row(cx: &mut TestAppContext) {
    let r = kde();
    assert_eq!(
        r.dialog.button_row_shares,
        Some(DialogButtonShares::EqualUpToNatural)
    );
    let gap = r.dialog.button_gap;
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        cx.update(|cx| direction.set_global(cx));
        let (own, narrow) = natural(cx, &r, 40.);
        for width in [1000., narrow, narrow - 160.] {
            let what = format!("{direction:?}, {width}");
            let (panel, buttons) = laid(cx, &r, width, Role::Reset);
            let share = (f32::from(panel.size.width) - 16.0 - 2.0 * gap) / 3.0;
            for (b, own) in buttons.iter().zip(own) {
                let want = own.min(share);
                let got = f32::from(b.size.width);
                assert!((got - want).abs() <= 1.0, "{what}: {got}, not {want}");
                assert_eq!(b.top(), buttons[0].top(), "{what}: one row");
            }
            let mut row = buttons;
            row.sort_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite"));
            for pair in row.windows(2) {
                let between = f32::from(pair[1].left() - pair[0].right());
                assert!((between - gap).abs() <= 1.0, "{what}: {between} apart");
            }
            let inset = if direction.is_rtl() {
                row[0].left() - panel.left()
            } else {
                panel.right() - row[2].right()
            };
            assert!((f32::from(inset) - 8.0).abs() <= 1.0, "{what}: {inset:?}");
        }
    }
}

/// The focus ring kde-breeze draws round a button's frame is painted whole
/// round each button that may narrow, in a row with room and in one
/// without. Without the cut kept to the icon and the label the ring, which
/// lies outside the frame, is cut off.
#[gpui::test]
fn a_button_that_may_narrow_keeps_its_focus_ring(cx: &mut TestAppContext) {
    let r = kde();
    let (_, narrow) = natural(cx, &r, 40.);
    for width in [1000., narrow] {
        let (mut cx, _) = root_window(cx, size(px(width), px(700.)));
        let cx = &mut cx;
        open(cx, |dialog| {
            dialog.title("Title").child("Body").role_buttons([
                (Role::Accept, DialogButton::new("OK")),
                (Role::Reject, DialogButton::new("Cancel")),
                (
                    Role::Reset,
                    DialogButton::new("Restore all of the defaults"),
                ),
            ])
        });
        settle(cx);
        let mut ringed = [false; 3];
        for _ in 0..8 {
            press(cx, "tab");
            let Some(ring) = cx.debug_bounds(FOCUS_RING_SELECTOR) else {
                continue;
            };
            let Some(at) = BUTTONS
                .iter()
                .position(|name| bounds(cx, name).contains(&ring.center()))
            else {
                continue;
            };
            let painted = cx.update(|window, _| {
                let scale = window.scale_factor();
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.border_widths.top.0 > 0.0 && !q.border_color.is_transparent())
                    .map(|q| logical(q.bounds.intersect(&q.content_mask.bounds), scale))
                    .any(|b| {
                        let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(0.5);
                        near(b.left(), ring.left())
                            && near(b.top(), ring.top())
                            && near(b.right(), ring.right())
                            && near(b.bottom(), ring.bottom())
                    })
            });
            assert!(painted, "{width}, {}: cut, {ring:?}", BUTTONS[at]);
            ringed[at] = true;
        }
        assert_eq!(ringed, [true; 3], "{width}: each button had the focus");
    }
}

/// An action of the application's own never narrows: its row goes on in a
/// further one, each button whole. So does a row of standard buttons where
/// the theme states no rule, as before.
#[gpui::test]
fn an_own_action_and_an_unstated_rule_take_a_further_row(cx: &mut TestAppContext) {
    let r = kde();
    let (own, narrow) = natural(cx, &r, 40.);
    for (r, role) in [(r.clone(), Role::Action), (unstated(&r), Role::Reset)] {
        let (_, buttons) = laid(cx, &r, narrow, role);
        for (b, own) in buttons.iter().zip(own) {
            assert!((f32::from(b.size.width) - own).abs() < 0.01, "{b:?}");
        }
        assert!(
            buttons.iter().any(|b| b.top() > buttons[0].top())
                || buttons.iter().any(|b| b.top() < buttons[0].top()),
            "{role:?}: one row, {buttons:?}"
        );
    }
}

/// Where the theme states that the buttons stack, each has a row of its own
/// as soon as one does not fit, at the end the theme names, and the one row
/// with room for all. Without the reader two of them share a row.
#[gpui::test]
fn stacked_buttons_have_a_row_each(cx: &mut TestAppContext) {
    let mut r = kde();
    r.dialog.button_row_stacks = Some(true);
    let gap = r.dialog.button_gap;
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        cx.update(|cx| direction.set_global(cx));
        let (own, narrow) = natural(cx, &r, 40.);
        for align in [DialogButtonAlign::Start, DialogButtonAlign::End] {
            r.dialog.button_align = Some(align);
            let what = format!("{direction:?}, {align:?}");
            let (_, wide) = laid(cx, &r, 1000., Role::Reset);
            assert!(wide.iter().all(|b| b.top() == wide[0].top()), "{what}");
            let (_, mut rows) = laid(cx, &r, narrow, Role::Reset);
            for (b, own) in rows.iter().zip(own) {
                assert!(
                    (f32::from(b.size.width) - own).abs() < 0.01,
                    "{what}: {b:?}"
                );
            }
            rows.sort_by(|a, b| a.top().partial_cmp(&b.top()).expect("finite"));
            for pair in rows.windows(2) {
                let between = f32::from(pair[1].top() - pair[0].bottom());
                assert!((between - gap).abs() <= 1.0, "{what}: {rows:?}");
                if (align == DialogButtonAlign::Start) == direction.is_rtl() {
                    assert_eq!(pair[0].right(), pair[1].right(), "{what}");
                } else {
                    assert_eq!(pair[0].left(), pair[1].left(), "{what}");
                }
            }
        }
    }
}

/// Two dialogs open at once each keep their own row's shape: the lower
/// one's buttons stay stacked, frame after frame, over them one whose row
/// has room. With one state for both the lower one's were stacked in every
/// other frame alone.
#[gpui::test]
fn two_open_dialogs_stack_their_own_rows(cx: &mut TestAppContext) {
    let mut r = kde();
    r.dialog.button_row_stacks = Some(true);
    let (_, narrow) = natural(cx, &r, 40.);
    install(cx, &r);
    let (mut cx, _) = root_window(cx, size(px(narrow), px(700.)));
    let cx = &mut cx;
    open(cx, |dialog| {
        dialog.title("Lower").child("Body").role_buttons([
            (Role::Accept, DialogButton::new("OK")),
            (Role::Reject, DialogButton::new("Cancel")),
            (
                Role::Reset,
                DialogButton::new("Restore all of the defaults"),
            ),
        ])
    });
    open(cx, |dialog| {
        dialog
            .title("Upper")
            .child("Body")
            .role_buttons([(Role::Accept, DialogButton::new("OK"))])
    });
    settle(cx);
    assert!(shown(cx, "native-dialog-1"), "precondition: both are open");
    for frame in 0..4 {
        let (cancel, reset) = (bounds(cx, BUTTONS[1]), bounds(cx, BUTTONS[2]));
        let apart = cancel.bottom() <= reset.top() || reset.bottom() <= cancel.top();
        assert!(apart, "frame {frame}: {cancel:?}, {reset:?}");
        later(cx, 16);
    }
}

/// macOS' width of a toolbar's button of an image alone (MAC-60.59) is not
/// the dialog's close button's: it is as wide as where the theme states none.
#[gpui::test]
fn a_dialogs_close_button_is_not_as_wide_as_macos_tool_button(cx: &mut TestAppContext) {
    for preset in [Preset::MacosGoldenGate, Preset::MacosMonterey] {
        let stated = preset_resolved(preset, &ThemeContext::light());
        assert!(stated.toolbar.image_button_width.is_some(), "{preset:?}");
        let mut unstated = stated.clone();
        unstated.toolbar.image_button_width = None;
        let [with, without] = [&stated, &unstated].map(|r| {
            let (mut cx, _) = themed(cx, r);
            open(&mut cx, |dialog| sample(dialog, 40.));
            settle(&mut cx);
            bounds(&mut cx, "native-dialog-close").size
        });
        assert_eq!(with, without, "{preset:?}");
    }
}

/// The title ends `dialog.title_close_gap` before the close button's box
/// (kde-breeze, K833: 4), in either reading direction; where the theme
/// states none the two boxes touch, as before.
#[gpui::test]
fn a_title_ends_its_gap_before_the_close_button(cx: &mut TestAppContext) {
    assert_eq!(kde().dialog.title_close_gap, Some(4.0));
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        cx.update(|cx| direction.set_global(cx));
        for (gap, want) in [(Some(4.0), 4.), (Some(30.0), 30.), (None, 0.)] {
            let mut r = kde();
            r.dialog.title_close_gap = gap;
            let (mut cx, _) = themed(cx, &r);
            open(&mut cx, |dialog| sample(dialog, 40.));
            settle(&mut cx);
            let title = bounds(&mut cx, "native-dialog-title");
            let close = bounds(&mut cx, "native-dialog-close");
            let between = if direction.is_rtl() {
                title.left() - close.right()
            } else {
                close.left() - title.right()
            };
            assert_eq!(between, px(want), "{direction:?}, {gap:?}");
        }
    }
}
