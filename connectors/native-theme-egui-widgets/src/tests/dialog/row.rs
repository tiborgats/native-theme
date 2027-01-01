//! A dialog's buttons of their own, its row in equal shares or in a column, and where its text
//! stands.

use super::*;

use native_theme_egui::native_theme::DialogTextAlign;

/// kde-breeze with `patch`, and its dialog's footer `roles` over a body `body` in size: the
/// dialog whole, and each button's box, its frame 1 inside (K261).
fn row(
    patch: &str,
    body: egui::Vec2,
    roles: &[(DialogButtonRole, &str)],
) -> Result<(egui::Rect, Vec<egui::Rect>), String> {
    let theme = patched_theme(Preset::KdeBreeze, patch);
    let padding = light(&theme)
        .dialog
        .footer_padding
        .ok_or("no footer padding")?;
    let mut stage = Stage::of(&theme);
    stage.body = body;
    let button = |(role, text): &(DialogButtonRole, &str)| DialogButton::new(*role, *text);
    stage.roles = Some(roles.iter().map(button).collect());
    let shown = stage.settled();
    let panel = shown.place()?;
    let room = egui::Rect::from_min_max(
        egui::pos2(panel.left() + padding.left, panel.top()),
        egui::pos2(panel.right() - padding.right, panel.bottom()),
    );
    let boxes: Result<Vec<_>, _> = roles
        .iter()
        .map(|(_, name)| shown.button(name).map(|frame| frame.expand(1.0)))
        .collect();
    Ok((room, boxes?))
}

const OK: (DialogButtonRole, &str) = (DialogButtonRole::Accept, "OK");
const CANCEL: (DialogButtonRole, &str) = (DialogButtonRole::Reject, "Cancel");

/// Two shares at least, 10 apart: a lone button is the trailing half of the row, two a half
/// each, three a third each, the row 582 wide or 282. Without its reader each is as wide as its
/// label or its least width, 84.
#[test]
fn equal_shares_fill_the_row() -> TestResult {
    let patch = "[widgets.dialog]\nbutton_gap = 10.0\n\
        button_row_shares = { equal = { min_shares = 2 } }\n";
    let reset = (DialogButtonRole::Reset, "Restore");
    for body in [600.0, 300.0] {
        for (roles, shares) in [
            (vec![OK], 2.0),
            (vec![OK, CANCEL], 2.0),
            (vec![reset, OK, CANCEL], 3.0),
        ] {
            let (room, mut boxes) = row(patch, egui::vec2(body, 40.0), &roles)?;
            let each = (room.width() - 10.0 * (shares - 1.0)) / shares;
            let case = format!("{roles:?} in {room:?}: {boxes:?}");
            assert!(room.width() > 250.0, "the premise: {case}");
            boxes.sort_by(|a, b| a.left().total_cmp(&b.left()));
            let mut right = room.right();
            for place in boxes.iter().rev() {
                assert!((place.width() - each).abs() < 0.6, "{each}: {case}");
                assert!((place.right() - right).abs() < 0.6, "{right}: {case}");
                right = place.left() - 10.0;
            }
        }
    }
    Ok(())
}

/// Of three shares 10 apart the first is a third, the second what its label needs, which is more,
/// and the third what is left (windows-rows.md W-39), in a dialog as wide as its body still.
/// Without it the dialog is as wide as three times the long one.
#[test]
fn a_label_longer_than_its_share_takes_from_those_after_it() -> TestResult {
    let patch = "[widgets.dialog]\nbutton_gap = 10.0\n\
        button_row_shares = { equal = { min_shares = 2 } }\n";
    let long = (DialogButtonRole::Accept, "Restore All Defaults");
    let reset = (DialogButtonRole::Reset, "Reset");
    let body = egui::vec2(400.0, 40.0);
    let (usual, _) = row(patch, body, &[OK])?;
    let (room, boxes) = row(patch, body, &[reset, long, CANCEL])?;
    let [first, second, third] = boxes[..] else {
        return Err("three buttons".into());
    };
    let case = format!("{room:?}: {boxes:?}");
    assert!((room.width() - usual.width()).abs() < 0.6, "{case}");
    let each = (room.width() - 20.0) / 3.0;
    assert!((first.width() - each).abs() < 0.6, "{each}: {case}");
    assert!(second.width() > each + 2.0, "the premise: {case}");
    let rest = room.width() - 20.0 - first.width() - second.width();
    assert!((third.width() - rest).abs() < 0.6, "{rest}: {case}");
    assert!((first.top() - third.top()).abs() < 0.6, "one row: {case}");
    assert!((third.right() - room.right()).abs() < 0.6, "{case}");
    Ok(())
}

/// A third button that joins an open dialog's two has its share in the first frame drawn, as the
/// others have theirs. Without the second pass the three are as wide as their labels there.
#[test]
fn a_button_that_joins_a_row_has_its_share_at_once() -> TestResult {
    let patch = "[widgets.dialog]\nbutton_gap = 10.0\n\
        button_row_shares = { equal = { min_shares = 2 } }\n";
    let button = |(role, text): (DialogButtonRole, &str)| DialogButton::new(role, text);
    let mut stage = Stage::of(&patched_theme(Preset::KdeBreeze, patch));
    stage.body = egui::vec2(600.0, 40.0);
    stage.roles = Some([OK, CANCEL].map(button).into());
    let two = stage.settled().button("OK")?.width();
    stage.roles = Some(
        [(DialogButtonRole::Reset, "Reset"), OK, CANCEL]
            .map(button)
            .into(),
    );
    let first = stage.pass(0.0, vec![]);
    let _ = stage.pass(100.0, vec![]);
    let settled = stage.pass(200.0, vec![]);
    for name in ["Reset", "OK", "Cancel"] {
        let [now, then] = [first.button(name)?, settled.button(name)?].map(|b| b.width());
        assert!((now - then).abs() < 0.6, "{name}: {now} {then}");
        assert!(then > 150.0 && then < two - 50.0, "{name}: {then} {two}");
    }
    Ok(())
}

/// More than two buttons stand in a column, 3 apart, each as wide as the row, OK on top, Cancel
/// last, the two others between them in the application's order; two stay side by side. Without
/// its reader the four stand in one row.
#[test]
fn more_buttons_than_stated_stand_in_a_column() -> TestResult {
    let patch = "[widgets.dialog]\nbutton_row_max = 2\nbutton_stack_gap = 3.0\n";
    let act = |name| (DialogButtonRole::Action, name);
    let body = egui::vec2(500.0, 40.0);
    let (room, boxes) = row(patch, body, &[CANCEL, act("Act"), OK, act("More")])?;
    let [cancel, first, ok, second] = boxes[..] else {
        return Err("four buttons".into());
    };
    let case = format!("{room:?}: {boxes:?}");
    for (above, below) in [(ok, first), (first, second), (second, cancel)] {
        assert!((below.top() - above.bottom() - 3.0).abs() < 0.6, "{case}");
    }
    for place in &boxes {
        assert!((place.left() - room.left()).abs() < 0.6, "{case}");
        assert!((place.right() - room.right()).abs() < 0.6, "{case}");
    }
    let (_, two) = row(patch, body, &[OK, CANCEL])?;
    let [ok, cancel] = two[..] else {
        return Err("two buttons".into());
    };
    assert!((ok.top() - cancel.top()).abs() < 0.6, "{two:?}");
    assert!(ok.width() < 200.0, "{two:?}");
    Ok(())
}

/// In a column of three buttons, 6 apart, the rejecting one stands 16 below the one before it; in
/// one of two it does not. Without its reader every space is 6.
#[test]
fn a_columns_cancel_has_a_space_of_its_own() -> TestResult {
    let patch = "[widgets.dialog]\nbutton_row_max = 1\nbutton_stack_gap = 6.0\n\
        button_stack_cancel_gap = 16.0\n";
    let act = (DialogButtonRole::Action, "Act");
    let body = egui::vec2(500.0, 40.0);
    let (_, three) = row(patch, body, &[OK, act, CANCEL])?;
    let [ok, other, cancel] = three[..] else {
        return Err("three buttons".into());
    };
    assert!((other.top() - ok.bottom() - 6.0).abs() < 0.6, "{three:?}");
    let before = cancel.top() - other.bottom();
    assert!((before - 16.0).abs() < 0.6, "{three:?}");
    let (_, two) = row(patch, body, &[OK, CANCEL])?;
    let [ok, cancel] = two[..] else {
        return Err("two buttons".into());
    };
    assert!((cancel.top() - ok.bottom() - 6.0).abs() < 0.6, "{two:?}");
    Ok(())
}

/// A column the row's width makes has `button_stack_gap` too, `button_gap` where unstated: two
/// labels of more than half the window each.
#[test]
fn a_row_without_room_stacks_at_its_own_gap() -> TestResult {
    let yes = "An answer that is as long as half the window and then some more";
    let no = "Another answer that is as long as half the window and then some";
    let long = [
        (DialogButtonRole::Accept, yes),
        (DialogButtonRole::Reject, no),
    ];
    for (stated, gap) in [("button_stack_gap = 3.0\n", 3.0), ("", 9.0)] {
        let patch = format!(
            "[widgets.dialog]\nbutton_gap = 9.0\nbutton_row_stacks = true\n\
             button_row_shares = {{ equal = {{ min_shares = 2 }} }}\n{stated}"
        );
        let (_, boxes) = row(&patch, egui::vec2(300.0, 40.0), &long)?;
        let [accept, cancel] = boxes[..] else {
            return Err("two buttons".into());
        };
        let between = (cancel.top() - accept.bottom()).max(accept.top() - cancel.bottom());
        assert!((between - gap).abs() < 0.6, "{gap}: {boxes:?}");
        assert!((accept.width() - cancel.width()).abs() < 0.6, "{boxes:?}");
    }
    Ok(())
}

/// A row's button is 44 high and red, at rest and under the pointer, where `dialog.button` says
/// so; a button elsewhere keeps its own height. Without its reader both are `button.body`'s.
#[test]
fn a_rows_button_has_a_body_of_its_own() -> TestResult {
    let patch = "[widgets.dialog]\nbutton.min_size = [\"none\", 44.0]\nbutton.fill = \"#ff0000\"\n";
    for patch in ["", patch] {
        let stage = Stage::of(&patched_theme(Preset::KdeBreeze, patch));
        let shown = stage.settled();
        let yes = shown.button("Yes")?;
        let over = vec![egui::Event::PointerMoved(yes.center())];
        let _ = stage.pass(-500.0, over);
        let hovered = stage.pass(0.0, vec![]);
        let own = !patch.is_empty();
        assert_eq!((yes.height() - 44.0).abs() < 0.6, own, "{yes:?}");
        for frame in [&shown, &hovered] {
            let fills = fills_in(frame, yes);
            assert_eq!(fills.contains(&egui::Color32::RED), own, "{fills:?}");
        }
        let elsewhere = shown.button("Behind")?;
        assert!(elsewhere.height() < 43.0, "{elsewhere:?}");
    }
    Ok(())
}

/// The title and the body's place along the panel: both centred by `center`, both at the start
/// by `start`, and by `start_with_body` the title centred where no body stands under it. Without
/// its reader they stay at the start.
#[test]
fn the_text_stands_where_stated() -> TestResult {
    let (start, with_body) = (DialogTextAlign::Start, DialogTextAlign::StartWithBody);
    let body = egui::vec2(100.0, 20.0);
    for (align, body, centred) in [
        (None, body, false),
        (Some(start), body, false),
        (Some(DialogTextAlign::Center), body, true),
        (Some(with_body), body, false),
        (Some(with_body), egui::Vec2::ZERO, true),
    ] {
        let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
            r.dialog.text_align = align;
            r.dialog.panel.min_size = [Some(500.0), None];
        });
        let mut stage = Stage::of(&theme);
        stage.body = body;
        // no close button beside the title
        stage.closes = false;
        let shown = stage.settled();
        let panel = shown.place()?;
        let title = shown.text("Title").ok_or("no title")?;
        let off = |rect: egui::Rect| (rect.center().x - panel.center().x).abs() < 1.0;
        assert_eq!(
            off(title),
            centred,
            "{align:?} {body:?}: {title:?} {panel:?}"
        );
        if !centred {
            assert!(title.left() < panel.left() + 30.0, "{align:?}: {title:?}");
        }
        if body.y > 0.0 {
            let at = stage.body_at.get();
            assert_eq!(off(at), centred, "{align:?}: {at:?} {panel:?}");
        }
    }
    Ok(())
}
