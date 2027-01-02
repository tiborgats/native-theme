//! The widths of a footer's buttons in equal shares, and a button that
//! fills its room (`dialog.button_row_shares` `Equal`,
//! `dialog.button_row_max`).

use native_theme::DialogButtonShares;

use super::*;

/// The left edges and widths of buttons that need `needs` in a row 270
/// wide, 8 apart, in `min_shares` or more.
fn laid(needs: &[f32], min_shares: u32) -> Result<Vec<[f32; 2]>, Box<dyn std::error::Error>> {
    let buttons = needs
        .iter()
        .map(|need| View::from(container(Space::new().width(*need).height(20.0))));
    let rules = Rules {
        gap: 8.0,
        stack_gap: 8.0,
        cancel_gap: None,
        most: None,
    };
    let narrow = Narrow::Equal {
        min_shares,
        stacks: false,
    };
    let column = (0..needs.len()).collect();
    let mut view = View::new(Footer::new(buttons, rules, narrow, column));
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(
        &mut tree,
        &renderer()?,
        &layout::Limits::new(Size::ZERO, Size::new(270.0, 100.0)),
    );
    assert!((node.size().width - 270.0).abs() < 0.01, "{node:?}");
    let boxes = node.children().iter().map(layout::Node::bounds);
    Ok(boxes.map(|b| [b.x, b.width]).collect())
}

/// A button that needs more than its share has what it needs, and those
/// after it share the rest: of a row 270 wide with gaps of 8, WinUI's
/// 84.67, 89 and 80.33 (windows-rows.md W-39), with the wide one first 89
/// and twice 82.5. One before it gives up what it does not need itself,
/// and a share without a button all of its room. Where all three cannot
/// have what they need, the wide one leaves the others theirs, and two that
/// are both too wide have a half each. Without the code each is a share
/// wide, 84.67 of three and 131 of two.
#[test]
fn a_button_that_needs_more_than_its_share_has_it() -> TestResult {
    /// What the buttons need, the least shares, and each button's left edge
    /// and width.
    type Case = (&'static [f32], u32, &'static [[f32; 2]]);
    let cases: [Case; 8] = [
        (
            &[40.0, 89.0, 40.0],
            1,
            &[[0.0, 84.667], [92.667, 89.0], [189.667, 80.333]],
        ),
        (
            &[89.0, 40.0, 40.0],
            1,
            &[[0.0, 89.0], [97.0, 82.5], [187.5, 82.5]],
        ),
        (
            &[40.0, 40.0, 40.0],
            1,
            &[[0.0, 84.667], [92.667, 84.667], [185.333, 84.667]],
        ),
        (
            &[300.0, 40.0, 50.0],
            1,
            &[[0.0, 164.0], [172.0, 40.0], [220.0, 50.0]],
        ),
        (&[40.0, 89.0], 3, &[[88.333, 84.667], [181.0, 89.0]]),
        (&[200.0], 2, &[[70.0, 200.0]]),
        (&[40.0, 200.0], 1, &[[0.0, 62.0], [70.0, 200.0]]),
        (&[300.0, 300.0], 1, &[[0.0, 131.0], [139.0, 131.0]]),
    ];
    for (needs, least, want) in cases {
        let got = laid(needs, least)?;
        assert_eq!(got.len(), want.len());
        for ([x, width], [want_x, want_width]) in got.iter().zip(want) {
            assert!(
                (x - want_x).abs() < 0.01 && (width - want_width).abs() < 0.01,
                "{needs:?} in {least}: {got:?}"
            );
        }
    }
    Ok(())
}

/// The dialog with iced's own button as wide as its room as OK, beside
/// this crate's Cancel, a space that fills between them.
fn filled(app: &App) -> Mapped<View<'_>> {
    let r = &app.r;
    let ok = iced_widget::button(text("OK"))
        .width(Length::Fill)
        .on_press(Msg::Ok);
    let cancel = Button::new(r, ButtonKind::Plain, text("Cancel"))?
        .on_press_maybe(Some(Msg::Cancel))
        .id("cancel");
    Ok(Dialog::new(r, app.window()?, app.body()?)?
        .footer([
            View::from(container(ok).width(Length::Fill).id("ok")),
            Space::new().width(Length::Fill).into(),
            cancel.into(),
        ])
        .id("dialog")
        .into())
}

/// An application's button that fills its room is a button and no space
/// that parts the others: it has its share of the row, or its place in a
/// column, is drawn and takes a press. Without the code it is laid with no
/// box for its label, and iced's button panics at the first frame.
#[test]
fn a_button_that_fills_has_its_share_and_its_place() -> TestResult {
    for is_column in [false, true] {
        let mut r = kde();
        if is_column {
            r.dialog.button_row_max = Some(1);
        } else {
            r.dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares: 1 });
        }
        let mut app = App::new(r, Content::Box(300.0, 20.0));
        app.size = Size::new(600.0, 500.0);
        app.stays = true;
        let mut stage = Stage::of(app, filled)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        let room = panel(&mut stage)?.width - 16.0;
        let (ok, cancel) = (stage.bounds("ok")?, stage.bounds("cancel")?);
        if is_column {
            assert_about(ok.width, room);
            assert_about(cancel.width, room);
            assert!(cancel.y >= ok.y + ok.height, "{ok:?} {cancel:?}");
        } else {
            assert_about(ok.width, (room - 6.0) / 2.0);
            assert_about(cancel.width, ok.width);
            assert_about(cancel.x, ok.x + ok.width + 6.0);
        }
        stage.click(ok.center())?;
        assert!(stage.app.log.contains(&Msg::Ok), "{:?}", stage.app.log);
    }
    Ok(())
}
