//! A dialog's buttons in equal shares and in a column, their own look
//! (`dialog.button`), and where its title and its text stand.

use gpui_base::LayoutDirection;
use native_theme::{
    Color, CornerRadius, Corners, DialogButtonRole as Role, DialogButtonShares, DialogTextAlign,
    Paint, PartPatch, PartStated,
};

use super::*;

/// kde-breeze with its two buttons' row stated as GNOME's alert has it
/// (gnome-rows.md GN-56): equal shares 12 apart, half the row at most.
fn even() -> ResolvedTheme {
    let mut r = kde();
    r.dialog.button_gap = 12.0;
    r.dialog.button_row_stacks = Some(true);
    r.dialog.button_row_shares = Some(DialogButtonShares::Equal { least: 2 });
    r.dialog.button_row_most = Some(2);
    r.dialog.button_stack_gap = Some(6.0);
    r
}

/// The panel and the buttons labelled and with the roles `buttons`, by
/// their numbers, in a dialog 300 wide under `r`: a row 284 wide between
/// kde-breeze's footer's 8 (K255).
fn laid<const N: usize>(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    buttons: [(Role, &'static str); N],
) -> (Bounds<Pixels>, [Bounds<Pixels>; N]) {
    const NAMES: [&str; 4] = [
        "native-dialog-button-0",
        "native-dialog-button-1",
        "native-dialog-button-2",
        "native-dialog-button-3",
    ];
    let (mut cx, _) = themed(cx, r);
    open(&mut cx, move |dialog| {
        let buttons = buttons.map(|(role, label)| (role, DialogButton::new(label)));
        dialog
            .title("Title")
            .width(px(300.))
            .child("Body")
            .role_buttons(buttons)
    });
    settle(&mut cx);
    redraw(&mut cx);
    let panel = bounds(&mut cx, "native-dialog-0");
    assert_eq!(panel.size.width, px(300.), "the dialog's width");
    let mut names = NAMES.iter();
    let laid = [(); N].map(|()| bounds(&mut cx, names.next().expect("four names")));
    (panel, laid)
}

/// Each box's start from the panel's leading edge in the reading direction
/// and its width.
fn along(panel: Bounds<Pixels>, b: Bounds<Pixels>, rtl: bool) -> [f32; 2] {
    let start = if rtl {
        panel.right() - b.right()
    } else {
        b.left() - panel.left()
    };
    [start, b.size.width].map(f32::from)
}

/// Two buttons have half of the 284 less the gap of 12 each, 136 wide,
/// whatever their labels need, and one alone the trailing half; in either
/// reading direction. Without the reader each is as wide as its label.
#[gpui::test]
fn two_buttons_halve_the_row_and_one_has_its_trailing_half(cx: &mut TestAppContext) {
    let r = even();
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        cx.update(|cx| direction.set_global(cx));
        let rtl = direction.is_rtl();
        let two = [(Role::Accept, "OK"), (Role::Reject, "Cancel all")];
        let (panel, buttons) = laid(cx, &r, two);
        let mut got = buttons.map(|b| along(panel, b, rtl));
        got.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(got, [[8., 136.], [156., 136.]], "{direction:?}");
        assert_eq!(buttons[0].top(), buttons[1].top(), "one row");

        let (panel, [lone]) = laid(cx, &r, [(Role::Accept, "OK")]);
        assert_eq!(along(panel, lone, rtl), [156., 136.], "{direction:?}");
    }
    let mut whole = r.clone();
    whole.dialog.button_row_shares = Some(DialogButtonShares::Equal { least: 1 });
    let (panel, [lone]) = laid(cx, &whole, [(Role::Accept, "OK")]);
    assert_eq!(along(panel, lone, false), [8., 284.]);
}

/// Three buttons are more than two: a column 6 apart, each the row's 284,
/// the accepting one on top and the rejecting one last, in whatever order
/// the row has them; and so is a pair of which one needs more than its
/// share. Without the reader of the count they share the row.
#[gpui::test]
fn more_buttons_than_stated_stand_in_a_column(cx: &mut TestAppContext) {
    let r = even();
    let column = |buttons: &[Bounds<Pixels>], order: &[usize]| {
        for pair in order.windows(2) {
            let (above, below) = (buttons[pair[0]], buttons[pair[1]]);
            assert_eq!(below.top() - above.bottom(), px(6.), "{buttons:?}");
            assert_eq!(above.left(), below.left(), "{buttons:?}");
            assert_eq!(
                (above.size.width, below.size.width),
                (px(284.), px(284.)),
                "{buttons:?}"
            );
        }
    };
    let three = [
        (Role::Reject, "Cancel"),
        (Role::Reset, "Defaults"),
        (Role::Accept, "OK"),
    ];
    let (_, buttons) = laid(cx, &r, three);
    column(&buttons, &[2, 1, 0]);

    let long = [
        (Role::Reject, "Cancel"),
        (Role::Accept, "Replace every file there"),
    ];
    let (_, buttons) = laid(cx, &r, long);
    column(&buttons, &[1, 0]);
}

/// What `dialog.button` states is the row's buttons' body in every state,
/// 44 high and red, and no other button's. Without the reader the row's
/// button is as high as the button elsewhere.
#[gpui::test]
fn the_rows_buttons_have_the_dialogs_own_body(cx: &mut TestAppContext) {
    let mut r = kde();
    let red = Color::rgb(1.0, 0.0, 0.0);
    r.apply_patch(
        &native_theme::ThemePatch::new().widget_rules(
            native_theme::WidgetPatchMap::new().dialog(
                native_theme::DialogPatch::new().button(
                    PartPatch::new()
                        .min_size([None, Some(44.0)])
                        .fill(Paint::Solid(red)),
                ),
            ),
        ),
    );
    let margin = r.button.body(WidgetState::NONE).margin;
    let (mut cx, _) = themed(cx, &r);
    open(&mut cx, |dialog| {
        dialog
            .child(crate::widgets::Button::new("elsewhere").label("Elsewhere"))
            .buttons(DialogButton::new("OK"), DialogButton::new("Cancel"))
    });
    settle(&mut cx);
    let want = px(44.0 + margin.top + margin.bottom);
    let row = bounds(&mut cx, "native-dialog-accept");
    assert_eq!(row.size.height, want);
    let other = bounds(&mut cx, "elsewhere");
    assert!(other.size.height < want, "{other:?}");
    let painted = fills(&mut cx);
    let red_in = |b: Bounds<Pixels>| {
        (painted.iter()).any(|(q, c)| *c == crate::hsla(red) && b.contains(&q.center()))
    };
    assert_eq!((red_in(row), red_in(other)), (true, false));
}

/// `dialog.button`'s corners replace the button's at the same place.
#[test]
fn a_dialogs_button_has_its_own_corners() {
    let mut r = kde();
    r.dialog.button.corners = Corners::uniform(12.0);
    r.dialog.button.stated = PartStated::CORNERS;
    let under = r.button.body(WidgetState::HOVER);
    let got = crate::widgets::laid_over::part(under.clone(), &r.dialog.button);
    assert_eq!(got.corners.radius, CornerRadius::Uniform(12.0));
    assert_eq!(got.fill, under.fill);
}

/// Where the title's box stands in the panel, from its middle: 0 in the
/// middle, beside the close button or not; `StartWithBody` there only where
/// the dialog has no body, or one the application says has no text
/// ([`Dialog::body_text`]); unstated and `Start` at the leading edge.
/// Without the reader every title stands at the leading edge.
#[gpui::test]
fn the_title_stands_where_the_theme_says(cx: &mut TestAppContext) {
    use DialogTextAlign::{Center, Start, StartWithBody};
    // The body: none, or one that has a text or not.
    let (none, text, control) = (None, Some(true), Some(false));
    for (align, body, middle) in [
        (None, text, false),
        (Some(Start), none, false),
        (Some(Center), text, true),
        (Some(Center), none, true),
        (Some(StartWithBody), text, false),
        (Some(StartWithBody), none, true),
        (Some(StartWithBody), control, true),
    ] {
        for closes in [true, false] {
            let mut r = kde();
            r.dialog.text_align = align;
            r.dialog.close_button = Some(closes);
            let (mut cx, _) = themed(cx, &r);
            open(&mut cx, move |dialog| {
                let dialog = dialog.title("Title").width(px(400.));
                match body {
                    Some(true) => dialog.child("Body"),
                    Some(false) => dialog.child(div().size(px(20.))).body_text(false),
                    None => dialog,
                }
            });
            settle(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let title = bounds(&mut cx, "native-dialog-title");
            let off = f32::from(title.center().x - panel.center().x);
            let what = format!("{align:?}, a body's text {body:?}, a close button {closes}");
            if middle {
                assert!(off.abs() <= 1.0, "{what}: {off}");
                assert!(title.size.width < px(200.), "{what}: {title:?}");
            } else {
                let from = f32::from(title.left() - panel.left());
                assert!((from - 8.0).abs() <= 1.0, "{what}: {from}");
            }
        }
    }
}
