//! Widget Info's lines of what some themes state of a widget and the others
//! leave as it was: a dialog's own buttons and text, an open list's height
//! and its chosen row's mark, a menu's mark, a calendar's own days, a
//! message's text, and a window that is inactive or tiled. Each names what
//! the theme states, or that it is unstated and what is drawn then.

use iced::alignment::Horizontal;
use native_theme::{IconStated, IconStyle, ResolvedTheme, RowCheckPlacement, WidgetState};
use native_theme_iced::widgets;

/// `value` as Widget Info writes a length.
fn px(value: f32) -> String {
    let tenths = format!("{value:.1}");
    format!("{}px", tenths.strip_suffix(".0").unwrap_or(&tenths))
}

/// What `mark`, at `home`, states of its size, stroke and colour; `None`
/// where it states none of them.
fn mark_states(mark: &IconStyle, home: &str) -> Option<String> {
    let of: Vec<String> = [
        (IconStated::SIZE, "size"),
        (IconStated::STROKE_WIDTH, "stroke_width"),
        (IconStated::COLOR, "color"),
    ]
    .into_iter()
    .filter(|(bit, _)| mark.stated.contains(*bit))
    .map(|(_, field)| format!("{home}.{field}"))
    .collect();
    (!of.is_empty()).then(|| of.join(", "))
}

/// An open list's greatest height (`combo_box.list(NONE).max_size[1]`).
pub fn list_height(r: &ResolvedTheme) -> String {
    match r.combo_box.list(WidgetState::NONE).max_size[1] {
        Some(most) => format!(
            "{} at most, combo_box.list(NONE).max_size[1], its rows scrolling past it",
            px(most)
        ),
        None => "the rows combo_box.max_rows allows, and the window's room: \
                 combo_box.list(NONE).max_size[1] unstated"
            .to_owned(),
    }
}

/// The mark of an open list's chosen row (`combo_box.item_check`,
/// `combo_box.item_check_placement`).
pub fn chosen_mark(r: &ResolvedTheme) -> String {
    let c = &r.combo_box;
    let place = match c.item_check_placement {
        None => return "none: combo_box.item_check_placement unstated".to_owned(),
        Some(RowCheckPlacement::Leading { inset, room }) => format!(
            "{} from the leading edge, {} before every row's text",
            px(inset),
            px(room)
        ),
        Some(RowCheckPlacement::Trailing) => {
            "after the chosen row's text, at the padding".to_owned()
        }
        Some(_) => {
            return "not reachable: a combo_box.item_check_placement unknown here".to_owned();
        }
    };
    let look = mark_states(
        &c.item_check(WidgetState::SELECTED),
        "combo_box.item_check(SELECTED)",
    )
    .unwrap_or_else(|| {
        "as a check box's, in the row's text's colour: combo_box.item_check unstated".to_owned()
    });
    format!("marks.check {place} (combo_box.item_check_placement); {look}")
}

/// The mark that stands alone in a checked menu row (`menu.check`,
/// `menu.check_shape`).
pub fn menu_mark(r: &ResolvedTheme) -> String {
    let shape = if r.menu.check_shape.is_some() {
        "menu.check_shape"
    } else {
        "marks.check"
    };
    let rest = "the size and the line of a check box's mark, the colour of the row's text";
    let look = match mark_states(&r.menu.check(WidgetState::CHECKED), "menu.check(CHECKED)") {
        Some(own) => format!("with {own}, and where that leaves one unstated {rest}"),
        None => format!("in {rest}: menu.check unstated"),
    };
    format!("{shape} {look}, where menu.check_style puts it there alone")
}

/// What a calendar's own days colour in the date picker, and what of them
/// it has no field for.
pub fn calendar_days(r: &ResolvedTheme) -> String {
    let unmapped = widgets::calendar_days_unmapped(r);
    let of = "calendar.day and calendar.day_label where stated, else a list's row's, as a \
              chosen day's fill where a line alone shows it";
    if unmapped.is_empty() {
        return of.to_owned();
    }
    let homes: Vec<&str> = unmapped.iter().map(|one| one.home()).collect();
    format!(
        "{of}; iced_aw has no field for {} (widgets::calendar_days_unmapped)",
        homes.join(", ")
    )
}

/// How a dialog's row shares its room among its buttons
/// (`dialog.button_row_shares`, `button_row_max`, `button_stack_gap`,
/// `button_stack_cancel_gap`) and whose look they have (`dialog.button`).
pub fn dialog_row(r: &ResolvedTheme) -> String {
    let d = &r.dialog;
    let silent = d.button.stated.is_empty()
        && d.button.min_size == [None, None]
        && d.button.max_size == [None, None];
    let look = if silent {
        "the push button's look (dialog.button unstated)"
    } else {
        "dialog.button's look over the push button's"
    };
    let shares = match d.button_row_shares {
        Some(shares) => format!("shared as dialog.button_row_shares says, {shares:?}"),
        None => "the row's own sharing (dialog.button_row_shares unstated)".to_owned(),
    };
    let most = match d.button_row_max {
        Some(most) => format!(
            "a column where there are more than {most} (dialog.button_row_max){}",
            [
                (d.button_stack_gap, "apart (dialog.button_stack_gap)"),
                (
                    d.button_stack_cancel_gap,
                    "over the one that cancels (dialog.button_stack_cancel_gap)",
                ),
            ]
            .into_iter()
            .filter_map(|(gap, says)| Some(format!(", {} {says}", px(gap?))))
            .collect::<String>()
        ),
        None => "no count makes a column (dialog.button_row_max unstated)".to_owned(),
    };
    format!("{look}; {shares}; {most}")
}

/// The corner radius of an editable combo box at rest and its home
/// (`combo_box.edit_field`, else `combo_box.field`); `None` where neither
/// states one, the box then having the text field's.
pub fn edit_corners(r: &ResolvedTheme) -> Option<String> {
    let c = &r.combo_box;
    let none = WidgetState::NONE;
    [
        (c.edit_field(none), "combo_box.edit_field(NONE).corners"),
        (c.field(none), "combo_box.field(NONE).corners"),
    ]
    .into_iter()
    .find_map(|(part, home)| {
        Some(format!(
            "{}, {home}",
            px(native_theme_iced::radius_of(&part)?)
        ))
    })
}

/// The side a text stands at, in words.
fn side(align: Horizontal) -> &'static str {
    match align {
        Horizontal::Left => "at the left",
        Horizontal::Center => "in the middle",
        Horizontal::Right => "at the right",
    }
}

/// What the page's dialog of roles holds: a body text alone, one sentence,
/// which a dialog as narrow as macOS' alert breaks into some three lines.
pub const ROLE_DIALOG_HOLDS: widgets::DialogHolds = widgets::DialogHolds {
    body_lines: 3,
    check_box: false,
    control: false,
};

/// Where the title and the body text of the page's dialog of roles stand
/// (`dialog.text_align`).
pub fn dialog_text(r: &ResolvedTheme) -> String {
    let body = widgets::dialog_text_align(r, ROLE_DIALOG_HOLDS);
    match (r.dialog.text_align, body) {
        (Some(align), Some(body)) => format!(
            "dialog.text_align {align:?}: the title by widgets::Dialog, the body {} \
             (widgets::dialog_text_align)",
            side(body)
        ),
        _ => "at the leading edge: dialog.text_align unstated".to_owned(),
    }
}

/// Where a message's text stands (`message.label_align`), for the
/// application that lays the message.
pub fn message_text(r: &ResolvedTheme) -> String {
    match widgets::message_label_align(r) {
        Ok(Some(align)) => format!(
            "{} between the icon and the buttons, message.label_align \
             (widgets::message_label_align)",
            side(align)
        ),
        Ok(None) => "iced's own place, the left: message.label_align unstated".to_owned(),
        Err(unmapped) => format!("not reachable: {unmapped}"),
    }
}

/// What the theme states of an inactive and of a tiled window, which the
/// window manager draws.
pub fn window_states(r: &ResolvedTheme) -> String {
    let unmapped = widgets::window_states_unmapped(r);
    if unmapped.is_empty() {
        return "the window manager's; the theme states none of the looks an inactive or a \
                tiled window has of its own"
            .to_owned();
    }
    let homes: Vec<&str> = unmapped.iter().map(|one| one.home()).collect();
    format!(
        "the window manager's: iced draws no title bar and no frame, so {} \
         (widgets::window_states_unmapped) shows nowhere here",
        homes.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use native_theme::{
        DialogTextAlign, Direction, IconPatch, MenuRule, Preset, Theme, ThemeContext, ThemePatch,
        TitleAlign,
    };

    use super::*;

    fn kde() -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light())
    }

    /// Each line names the value a theme states, and that it is unstated
    /// where it states none. Without the reading it would say the one of
    /// both.
    #[test]
    fn a_line_says_what_the_theme_states() {
        let mut r = kde();
        r.combo_box.item_check_placement = None;
        r.dialog.button_row_max = None;
        r.dialog.text_align = None;
        r.message.label_align = None;
        for line in [
            chosen_mark(&r),
            dialog_row(&r),
            dialog_text(&r),
            message_text(&r),
        ] {
            assert!(line.contains("unstated"), "{line}");
        }
        r.context.direction = Direction::Ltr;
        r.combo_box.item_check_placement = Some(RowCheckPlacement::Leading {
            inset: 7.0,
            room: 23.0,
        });
        r.dialog.button_row_max = Some(2);
        r.dialog.button_stack_gap = Some(6.5);
        r.dialog.text_align = Some(DialogTextAlign::Center);
        r.message.label_align = Some(TitleAlign::End);
        for (line, says) in [
            (
                chosen_mark(&r),
                "7px from the leading edge, 23px before every row's text",
            ),
            (dialog_row(&r), "more than 2 (dialog.button_row_max), 6.5px"),
            (dialog_text(&r), "the body in the middle"),
            (message_text(&r), "at the right between"),
        ] {
            assert!(line.contains(says), "{line}");
        }
    }

    /// A menu's mark is named by the shape drawn, the menu's own where the
    /// theme states one, and without a style of its own it is a check box's
    /// in size and line but in the row's text's colour. Without the reading
    /// the line says `marks.check` for both and a check box's look whole.
    #[test]
    fn a_menus_mark_is_named_by_its_own_shape() {
        let mut r = kde();
        r.menu.check_shape = None;
        let line = menu_mark(&r);
        assert!(line.starts_with("marks.check "), "{line}");
        r.menu.check_shape = r.marks.check.clone();
        assert!(r.menu.check_shape.is_some());
        let line = menu_mark(&r);
        assert!(line.starts_with("menu.check_shape "), "{line}");
        assert!(line.contains("the colour of the row's text"), "{line}");
        r.apply_patch(&ThemePatch::new().menu(MenuRule::new().check(IconPatch::new().size(11.0))));
        let line = menu_mark(&r);
        let own = "with menu.check(CHECKED).size, and";
        assert!(line.contains(own), "{line}");
    }

    /// A value the connector draws not is named as such, and only where it
    /// is stated.
    #[test]
    fn a_line_names_what_is_not_drawn() {
        let mut r = kde();
        r.window.tiled = None;
        r.window.inactive_content_opacity = None;
        assert!(!window_states(&r).contains("window.inactive_content_opacity"));
        r.window.inactive_content_opacity = Some(0.5);
        let line = window_states(&r);
        assert!(
            line.contains("so window.inactive_content_opacity ("),
            "{line}"
        );
    }
}
