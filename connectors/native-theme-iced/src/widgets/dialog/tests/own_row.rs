//! What a dialog states of its own buttons, their row and its text
//! (`dialog.button`, `button_row_shares` `Equal`, `button_row_max`,
//! `button_stack_gap`, `text_align`).

use native_theme::{DialogButtonRole as Role, DialogButtonShares, ThemePatch};

use super::*;

/// kde-breeze with `file` laid over it, its dialog's buttons 6 apart in a
/// footer 8 from the panel's edges.
fn stated(file: &str) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    let mut r = kde();
    r.apply_patch(&ThemePatch::from_toml(file)?);
    Ok(r)
}

fn by_roles<'a>(app: &'a App, buttons: &[(Role, &'static str)]) -> Mapped<View<'a>> {
    let r = &app.r;
    let buttons: Vec<DialogButton> = (buttons.iter())
        .map(|(role, label)| DialogButton::new(*role, *label).id(*label))
        .collect();
    Ok(Dialog::new(r, app.window()?, app.body()?)?
        .title("Title")
        .buttons(r, &buttons, Msg::Role)?
        .id("dialog")
        .into())
}

fn one(app: &App) -> Mapped<View<'_>> {
    by_roles(app, &[(Role::Accept, "OK")])
}

fn two(app: &App) -> Mapped<View<'_>> {
    by_roles(app, &[(Role::Accept, "OK"), (Role::Reject, "Cancel")])
}

/// In the application's order the rejecting one first, the accepting one
/// between two others.
fn four(app: &App) -> Mapped<View<'_>> {
    by_roles(
        app,
        &[
            (Role::Reject, "Cancel"),
            (Role::Action, "First"),
            (Role::Accept, "OK"),
            (Role::Action, "Second"),
        ],
    )
}

/// The view of `r` round a content 300 wide and 20 high.
fn stage(
    r: ResolvedTheme,
    view: fn(&App) -> Mapped<View<'_>>,
) -> Result<Stage, Box<dyn std::error::Error>> {
    let mut app = App::new(r, Content::Box(300.0, 20.0));
    app.size = Size::new(600.0, 500.0);
    Ok(Stage::of(app, view)?)
}

/// Equal shares of the row, whatever a label needs: the two halves of its
/// room 6 apart, and a lone button the trailing half where the theme
/// divides the row into 2 at least, the whole row where into 1. Without the
/// reader each is as wide as its label needs, at the trailing end.
#[test]
fn buttons_take_equal_shares_of_their_row() -> TestResult {
    let cases: [(u32, fn(&App) -> Mapped<View<'_>>, u32); 3] =
        [(2, two, 2), (2, one, 1), (1, one, 0)];
    for (min_shares, view, want) in cases {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let mut r = kde();
            r.context.direction = direction;
            r.dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares });
            let mut stage = stage(r, view)?;
            let at = panel(&mut stage)?;
            let room = at.width - 16.0;
            let ok = stage.bounds("OK")?;
            let half = (room - 6.0) / 2.0;
            let wide = if want == 0 { room } else { half };
            assert_about(ok.width, wide);
            if want == 2 {
                let cancel = stage.bounds("Cancel")?;
                assert_about(cancel.width, half);
                let (first, last) = if ok.x < cancel.x {
                    (ok, cancel)
                } else {
                    (cancel, ok)
                };
                assert_about(first.x, at.x + 8.0);
                assert_about(last.x, first.x + half + 6.0);
            } else if direction == Direction::Rtl {
                assert_about(ok.x, at.x + 8.0);
            } else {
                assert_about(ok.x + ok.width, at.x + at.width - 8.0);
            }
        }
    }
    Ok(())
}

/// The label of a button wider than it needs stands in its middle: as much
/// of the button's own background at its left as at its right. Without the
/// button's own centring the label starts at its padding.
#[test]
fn a_wide_buttons_label_stands_in_its_middle() -> TestResult {
    let r = stated("[widgets.dialog]\nbutton_row_shares = { equal = { min_shares = 1 } }\n")?;
    let mut stage = stage(r, one)?;
    stage.frame(0)?;
    stage.frame(1000)?;
    let ok = stage.bounds("OK")?;
    let quiet = stage.px(ok.x + 20.0, ok.center_y());
    let (mut first, mut last) = (None, None);
    let mut x = ok.x + 20.0;
    while x < ok.x + ok.width - 20.0 {
        let mut y = ok.y + 6.0;
        while y < ok.y + ok.height - 6.0 {
            if stage.px(x, y) != quiet {
                first = first.or(Some(x));
                last = Some(x);
            }
            y += 1.0;
        }
        x += 1.0;
    }
    let (Some(first), Some(last)) = (first, last) else {
        return Err("no label is drawn".into());
    };
    let middle = (first + last + 1.0) / 2.0;
    assert!((middle - ok.center_x()).abs() <= 2.0, "{middle} in {ok:?}");
    Ok(())
}

/// More buttons than the theme lets stand side by side stand in a column
/// with room for all in one row: each as wide as the row, the accepting one
/// uppermost, the rejecting one lowest, the others between them in the
/// application's order, the stated 10 apart, or the row's 6 where the
/// theme states none. Tab meets them from top to bottom. Without the
/// reader they stand in one row.
#[test]
fn more_buttons_than_a_row_holds_stand_in_a_column() -> TestResult {
    for (gap, apart) in [("button_stack_gap = 10.0\n", 10.0), ("", 6.0)] {
        let r = stated(&format!("[widgets.dialog]\nbutton_row_max = 3\n{gap}"))?;
        let mut stage = stage(r, four)?;
        let at = panel(&mut stage)?;
        let mut above: Option<Rectangle> = None;
        for label in ["OK", "First", "Second", "Cancel"] {
            let button = stage.bounds(label)?;
            assert_about(button.x, at.x + 8.0);
            assert_about(button.width, at.width - 16.0);
            if let Some(above) = above {
                assert_about(button.y, above.y + above.height + apart);
            }
            above = Some(button);
        }
        let column = ids(["OK", "First", "Second", "Cancel"]);
        let mut met: Vec<_> = (stage.reach()?.bounds.into_iter())
            .map(|(id, _)| id)
            .filter(|id| column.contains(id))
            .collect();
        // Each is met as a container and as a stop of the focus.
        met.dedup();
        assert_eq!(met, column);
    }
    // As many as the row holds stay in it.
    let mut stage = stage(stated("[widgets.dialog]\nbutton_row_max = 4\n")?, four)?;
    assert_about(stage.bounds("OK")?.y, stage.bounds("Cancel")?.y);
    Ok(())
}

/// Equal shares in a theme that stacks its buttons: a row too narrow for a
/// label's share becomes a column, each as wide as the row. Without the
/// second reader they stay in the row, the long one wider than the other.
#[test]
fn a_label_wider_than_its_share_stacks_the_buttons() -> TestResult {
    fn long(app: &App) -> Mapped<View<'_>> {
        by_roles(
            app,
            &[
                (Role::Accept, "OK"),
                (Role::Reject, "Leave every one of the files where it is"),
            ],
        )
    }
    let mut r = kde();
    r.dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares: 1 });
    for (stacks, is_column) in [(Some(true), true), (Some(false), false)] {
        r.dialog.button_row_stacks = stacks;
        let mut app = App::new(r.clone(), Content::Box(20.0, 20.0));
        app.size = Size::new(300.0, 500.0);
        let mut stage = Stage::of(app, long)?;
        let (ok, other) = (
            stage.bounds("OK")?,
            stage.bounds("Leave every one of the files where it is")?,
        );
        assert_eq!(other.y >= ok.y + ok.height, is_column, "{ok:?} {other:?}");
        if is_column {
            assert_about(ok.width, other.width);
        } else {
            assert!(other.width > ok.width + 1.0, "{ok:?} {other:?}");
        }
    }
    Ok(())
}

/// A dialog's own button, 44 high with corners of 12, in the row alone: the
/// window's button keeps its own, and so does the dialog's under a silent
/// theme. Its bounds hold kde-breeze's margin round a button too, 1 a side,
/// so 46. Without the reader the row's buttons are as high as the window's.
#[test]
fn a_dialogs_button_has_its_own_look() -> TestResult {
    let r =
        stated("[widgets.dialog]\nbutton.min_size = [\"none\", 44.0]\nbutton.corners = 12.0\n")?;
    let own = crate::widgets::dialog_button_theme(&r);
    for state in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DEFAULT,
        WidgetState::DISABLED,
    ] {
        let (body, elsewhere) = (own.button.body(state), r.button.body(state));
        assert_eq!(body.min_size, [elsewhere.min_size[0], Some(44.0)]);
        assert_eq!(crate::radius_of(&body), Some(12.0), "{state:?}");
        assert_eq!(body.fill, elsewhere.fill);
        assert_eq!(body.stroke, elsewhere.stroke);
    }
    let mut stage = stage(r.clone(), two)?;
    assert_about(stage.bounds("OK")?.height, 46.0);
    assert!(stage.bounds("opener")?.height < 40.0);
    let silent = kde();
    assert!(matches!(
        crate::widgets::dialog_button_theme(&silent),
        std::borrow::Cow::Borrowed(_)
    ));
    Ok(())
}

/// The title in the middle of the panel where the theme centres it, and
/// where it centres one without a body text and the application says there
/// is none, whatever room its content takes; else at the header's leading
/// end. Without the reader it stands there always; read off the content's
/// width instead of the application's word, a control 40 wide puts it there
/// and a body text that takes no width in the middle. Where the application
/// says nothing, a content without room is no body text, as in a dialog of
/// its title alone, and every other one is.
#[test]
fn the_title_stands_as_the_theme_aligns_it() -> TestResult {
    use native_theme::DialogTextAlign::{Center, Start, StartWithBody};
    /// The middle of the title's box and of its room, and its room's start.
    fn title(
        r: &ResolvedTheme,
        size: f32,
        has_body_text: Option<bool>,
    ) -> Result<(Rectangle, Rectangle), Box<dyn std::error::Error>> {
        let mut r = r.clone();
        r.dialog.close_button = None;
        r.dialog.panel.min_size = [Some(300.0), None];
        let app = App::new(r, Content::Box(size, size));
        let stage = Stage::new(app)?;
        let app = &stage.app;
        let dialog = Dialog::new(&app.r, app.window()?, app.body()?)?.title("Title");
        let dialog = match has_body_text {
            Some(has_body_text) => dialog.holds(text_of(has_body_text.into())),
            None => dialog,
        };
        let mut view: View<'_> = dialog.into();
        let mut tree = Tree::new(&view);
        let node = view.as_widget_mut().layout(
            &mut tree,
            &stage.renderer,
            &layout::Limits::new(Size::ZERO, Size::new(600.0, 400.0)),
        );
        let panel = node.children().last().ok_or("a panel")?;
        let title = panel.children().get(1).ok_or("a title")?;
        Ok((title.bounds(), panel.bounds()))
    }
    for (align, size, has_body_text, centred) in [
        (Some(Center), 40.0, Some(true), true),
        (Some(Center), 0.0, Some(false), true),
        (Some(StartWithBody), 0.0, Some(false), true),
        (Some(StartWithBody), 40.0, Some(false), true),
        (Some(StartWithBody), 40.0, Some(true), false),
        (Some(StartWithBody), 0.0, Some(true), false),
        (Some(StartWithBody), 0.0, None, true),
        (Some(StartWithBody), 40.0, None, false),
        (Some(Start), 0.0, Some(false), false),
        (Some(Start), 0.0, None, false),
        (None, 0.0, Some(false), false),
    ] {
        let mut r = kde();
        r.dialog.text_align = align;
        let (title, panel) = title(&r, size, has_body_text)?;
        assert_about(panel.width, 300.0);
        let start = Paddings::of(&r).laid(true, false)[0].left;
        let want = if centred {
            (300.0 - title.width) / 2.0
        } else {
            start
        };
        assert_about(title.x, want);
    }
    Ok(())
}

/// A dialog of a body text `lines` lines long, 0 without one.
fn text_of(lines: u32) -> DialogHolds {
    DialogHolds {
        body_lines: lines,
        ..DialogHolds::default()
    }
}

/// Where the content's own text and icon stand: in the middle for `Center`,
/// for `StartWithBody` in a dialog without a body text or the check box that
/// keeps it from being shown again, and for macOS 27's `StartWithContent`
/// (MAC-58.8) in one of a text shorter than it names alone; else at the
/// start, the right side from right to left. Without the argument an icon
/// under a title alone stands at the start.
#[test]
fn a_bodys_text_stands_as_the_theme_aligns_it() {
    use crate::widgets::dialog_text_align;
    use iced_core::alignment::Horizontal;
    use native_theme::DialogTextAlign::{Center, Start, StartWithBody, StartWithContent};
    let mut r = kde();
    r.dialog.text_align = None;
    assert_eq!(dialog_text_align(&r, text_of(1)), None);
    let check_box = DialogHolds {
        check_box: true,
        ..text_of(0)
    };
    let control = DialogHolds {
        control: true,
        ..text_of(1)
    };
    let twelve = StartWithContent { body_lines: 12 };
    for (align, holds, centred) in [
        (Center, text_of(1), true),
        (Center, text_of(0), true),
        (Start, text_of(1), false),
        (Start, text_of(0), false),
        (StartWithBody, text_of(1), false),
        (StartWithBody, check_box, false),
        (StartWithBody, text_of(0), true),
        (twelve, text_of(0), true),
        (twelve, text_of(11), true),
        (twelve, text_of(12), false),
        (twelve, check_box, false),
        (twelve, control, false),
    ] {
        r.dialog.text_align = Some(align);
        for (direction, start) in [
            (Direction::Ltr, Horizontal::Left),
            (Direction::Rtl, Horizontal::Right),
        ] {
            r.context.direction = direction;
            let want = if centred { Horizontal::Center } else { start };
            assert_eq!(dialog_text_align(&r, holds), Some(want), "{align:?}");
        }
    }
}

/// In a column of three the rejecting button stands 16 under the one over
/// it where the others are 6 apart, macOS 27's alert; in a column of two,
/// and where the theme states no such space, 6 too.
#[test]
fn the_cancelling_button_stands_apart_in_a_column_of_three() -> TestResult {
    fn three(app: &App) -> Mapped<View<'_>> {
        by_roles(
            app,
            &[
                (Role::Accept, "OK"),
                (Role::Reject, "Cancel"),
                (Role::Action, "First"),
            ],
        )
    }
    let cases: [(fn(&App) -> Mapped<View<'_>>, Option<f32>, &[&str], f32); 3] = [
        (three, Some(16.0), &["OK", "First", "Cancel"], 16.0),
        (three, None, &["OK", "First", "Cancel"], 6.0),
        (two, Some(16.0), &["OK", "Cancel"], 6.0),
    ];
    for (view, cancel_gap, labels, last) in cases {
        let mut r = kde();
        r.dialog.button_row_max = Some(1);
        r.dialog.button_stack_gap = Some(6.0);
        r.dialog.button_stack_cancel_gap = cancel_gap;
        let mut stage = stage(r, view)?;
        let mut above: Option<Rectangle> = None;
        for label in labels {
            let button = stage.bounds(label)?;
            if let Some(above) = above {
                let gap = if *label == "Cancel" { last } else { 6.0 };
                assert_about(button.y, above.y + above.height + gap);
            }
            above = Some(button);
        }
    }
    Ok(())
}
