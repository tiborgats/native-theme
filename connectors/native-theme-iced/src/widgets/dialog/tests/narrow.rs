//! A footer too narrow for its buttons (`dialog.button_row_shares`,
//! `dialog.button_row_stacks`).

use native_theme::{DialogButtonRole as Role, DialogButtonShares};

use super::*;

/// OK, Cancel and a button with a long label, as `role`.
fn long(app: &App, role: Role) -> Mapped<View<'_>> {
    let r = &app.r;
    let buttons = [
        DialogButton::new(Role::Accept, "OK").id("OK"),
        DialogButton::new(Role::Reject, "Cancel").id("Cancel"),
        DialogButton::new(role, "Restore all of the defaults").id("long"),
    ];
    Ok(Dialog::new(r, app.window()?, app.body()?)?
        .buttons(r, &buttons, Msg::Role)?
        .open(app.open)
        .id("dialog")
        .into())
}

fn standard(app: &App) -> Mapped<View<'_>> {
    long(app, Role::Reset)
}

fn with_an_action(app: &App) -> Mapped<View<'_>> {
    long(app, Role::Action)
}

/// The panel and the three buttons of `view`, the long one last, in a
/// window `width` wide.
fn laid(
    r: &ResolvedTheme,
    width: f32,
    view: fn(&App) -> Mapped<View<'_>>,
) -> Result<(Rectangle, [Rectangle; 3]), Box<dyn std::error::Error>> {
    let mut app = App::new(r.clone(), Content::Box(20.0, 20.0));
    app.size = Size::new(width, 500.0);
    let mut stage = Stage::of(app, view)?;
    let at = panel(&mut stage)?;
    let buttons = [
        stage.bounds("OK")?,
        stage.bounds("Cancel")?,
        stage.bounds("long")?,
    ];
    Ok((at, buttons))
}

/// The widths of [`standard`]'s three buttons with no dialog round them.
fn alone(r: &ResolvedTheme) -> Result<[f32; 3], Box<dyn std::error::Error>> {
    fn row(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let style = r.button.label(WidgetState::NONE);
        let button = |label: &'static str, id: &'static str| {
            let label = TextLine::new(r, &style, label);
            Mapped::Ok(
                Button::new(r, ButtonKind::Plain, label)?
                    .on_press_maybe(Some(Msg::Ok))
                    .id(id),
            )
        };
        Ok(iced_widget::row![
            button("OK", "OK")?,
            button("Cancel", "Cancel")?,
            button("Restore all of the defaults", "long")?,
        ]
        .into())
    }
    let mut app = App::new(r.clone(), Content::Box(20.0, 20.0));
    app.size = Size::new(1000.0, 500.0);
    let mut stage = Stage::of(app, row)?;
    Ok([
        stage.bounds("OK")?.width,
        stage.bounds("Cancel")?.width,
        stage.bounds("long")?.width,
    ])
}

/// K1070: kde-breeze's standard buttons are each at most an equal share of
/// the row, floored, 6 apart, the row ending 8 from the panel's trailing
/// edge, and a narrower one keeps its width: at the dialog's own width, made
/// from the buttons as wide as they are, so that the long one is cut there
/// too, and in two windows too narrow for it. Without the reader the long
/// one is whole at the dialog's own width and goes to a further row in the
/// narrower ones.
#[test]
fn standard_buttons_share_a_narrow_row() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = Model::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        assert_eq!(
            r.dialog.button_row_shares,
            Some(DialogButtonShares::EqualUpToNatural)
        );
        let widths = alone(&r)?;
        let [ok, cancel, long] = widths;
        assert!(long > ok.max(cancel) + 60.0, "{widths:?}");
        let own = (16.0 + 12.0 + ok + cancel + long).ceil();
        // The panel stands 8 from the window's edges where it is too narrow.
        assert_eq!(r.dialog.window_margin, Some(8.0));
        for (window, want) in [
            (1000.0, own),
            (own - 40.0 + 16.0, own - 40.0),
            (own - 200.0 + 16.0, own - 200.0),
        ] {
            let (at, buttons) = laid(&r, window, standard)?;
            assert!((at.width - want).abs() < 0.01, "{at:?}, not {want} wide");
            let share = ((at.width - 16.0 - 12.0) / 3.0).floor();
            assert!(share < long, "{share} of {long}");
            for (button, natural) in buttons.iter().zip(widths) {
                assert!(
                    (button.width - natural.min(share)).abs() < 0.01,
                    "{direction:?}, {at:?}: {button:?}, of {natural}"
                );
                assert_eq!(button.center_y(), buttons[0].center_y());
            }
            let mut row = buttons;
            row.sort_by(|a, b| a.x.total_cmp(&b.x));
            let [first, middle, last] = row;
            assert!((middle.x - first.x - first.width - 6.0).abs() < 0.01);
            assert!((last.x - middle.x - middle.width - 6.0).abs() < 0.01);
            let to_edge = match direction {
                Direction::Rtl => first.x - at.x,
                _ => at.x + at.width - last.x - last.width,
            };
            assert!((to_edge - 8.0).abs() < 1.0, "{direction:?}: {to_edge}");
        }
    }
    Ok(())
}

/// An action of the application's own never narrows: its row goes on in a
/// further one. So does a standard row where the theme states no shares.
#[test]
fn an_own_action_and_an_unstated_rule_take_a_further_row() -> TestResult {
    let kde = kde();
    let mut unstated = kde.clone();
    unstated.dialog.button_row_shares = None;
    unstated.dialog.button_row_stacks = None;
    let cases: [(_, fn(&App) -> Mapped<View<'_>>); 2] =
        [(&kde, with_an_action), (&unstated, standard)];
    for (r, view) in cases {
        let (_, natural) = laid(r, 1000.0, view)?;
        let room = 16.0 + 12.0 + natural.iter().map(|button| button.width).sum::<f32>();
        let (_, buttons) = laid(r, (room - 40.0).floor(), view)?;
        for (button, natural) in buttons.iter().zip(natural) {
            assert!((button.width - natural.width).abs() < 0.01, "{button:?}");
        }
        let low = (buttons.iter()).fold(0.0, |low: f32, button| low.max(button.y));
        let high = (buttons.iter()).fold(f32::INFINITY, |high, button| high.min(button.y));
        assert!(low > high, "one row: {buttons:?}");
    }
    Ok(())
}

/// Where the theme states that the buttons stack, each has a row of its
/// own as soon as one does not fit, and none with room for all. Without the
/// reader two share the first row.
#[test]
fn stacked_buttons_have_a_row_each() -> TestResult {
    let mut r = kde();
    r.dialog.button_row_stacks = Some(true);
    let rows = |buttons: [Rectangle; 3]| {
        let mut tops = buttons.map(|button| button.y);
        tops.sort_by(f32::total_cmp);
        tops
    };
    let (_, natural) = laid(&r, 1000.0, standard)?;
    let [top, middle, low] = rows(natural);
    assert_eq!([top, middle], [middle, low], "one row");
    let room = 16.0 + 12.0 + natural.iter().map(|button| button.width).sum::<f32>();
    let (_, buttons) = laid(&r, (room - 40.0).floor(), standard)?;
    let [top, middle, low] = rows(buttons);
    let [button, _, _] = buttons;
    for apart in [middle - top, low - middle] {
        assert!((apart - button.height - 6.0).abs() < 0.01, "{buttons:?}");
    }
    Ok(())
}
