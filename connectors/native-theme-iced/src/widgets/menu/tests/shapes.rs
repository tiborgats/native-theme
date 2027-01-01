//! The check mark and the submenu's arrow a theme states for a menu alone.

use native_theme::MarkShape;

use super::*;

/// A filled box over the upper left quarter of a mark's square, which no
/// shape a preset states is.
fn quarter() -> MarkShape {
    MarkShape::Boxes {
        boxes: Arc::from([[0.0, 0.0, 0.5, 0.5]]),
        corner_radius: 0.0,
    }
}

/// The pixels of a bar's open menu of `row` under `r`.
fn shown(
    r: &ResolvedTheme,
    row: impl Fn() -> Entry<'static, (), iced::Renderer>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut window = bar_of(r, vec![row()])?;
    let titles = titles(&window);
    let file = *match r.context.direction {
        Direction::Rtl => titles.last(),
        _ => titles.first(),
    }
    .ok_or("no title")?;
    let _ = click(&mut window, file.center());
    assert_eq!(open(&mut window).len(), 1, "one menu is open");
    Ok(shot(&mut window, mouse::Cursor::Unavailable))
}

/// A checked row has `menu.check_shape` in place of `marks.check`, in its box
/// and alone (`menu.check_style`), at the check box's mark's size; the check
/// box itself keeps `marks.check`, and a theme that states none has it in
/// the menu too. Without the reader every mark is `marks.check`.
#[test]
fn a_checked_row_has_the_menus_own_mark() -> TestResult {
    let row = |r: &ResolvedTheme| {
        let row = Entry::new(r, "On").on_press_maybe(Some(()));
        row.check(Some(CheckKind::Check(true)))
    };
    for style in [MenuCheckStyle::Indicator, MenuCheckStyle::Mark] {
        let mut r = kde();
        r.menu.check_style = Some(style);
        let pen = r.checkbox.checkmark(WidgetState::CHECKED);
        let general = r.marks.check.clone().ok_or("no marks.check")?;
        let general = Written::of(&general, &pen, Turn::Down).ok();
        let mark = |r: &ResolvedTheme| -> Mapped<Option<Written>> {
            let (check, _) = menu_look(r)?.toggles;
            Ok(check.marks.into_iter().next().flatten())
        };
        assert!(general.is_some(), "{style:?}");
        assert_eq!(mark(&r)?, general, "{style:?}: unstated");
        let plain = shown(&r, || row(&r))?;

        r.menu.check_shape = Some(quarter());
        let own = Written::of(&quarter(), &pen, Turn::Down).ok();
        assert_eq!(mark(&r)?, own, "{style:?}: stated");
        assert!(shown(&r, || row(&r))? != plain, "{style:?}: not drawn");
        let [check, _] = toggle_look(&r, Control::Checkbox)?.marks;
        assert_eq!(check, general, "{style:?}: the check box's own");
    }
    Ok(())
}

/// A row that opens a submenu ends in `menu.submenu_arrow_shape` in place of
/// `marks.arrow`, turned as that is, to the right and from right to left to
/// the left; a theme that states none has `marks.arrow`. Without the reader
/// the arrow is `marks.arrow`.
#[test]
fn a_submenu_row_has_the_menus_own_arrow() -> TestResult {
    let row = |r: &ResolvedTheme| {
        let inner = Entry::new(r, "Inner").on_press_maybe(Some(()));
        Entry::new(r, "More").submenu(vec![inner])
    };
    for (direction, turn) in [(Direction::Ltr, Turn::Right), (Direction::Rtl, Turn::Left)] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let pen = r.menu.submenu_arrow(WidgetState::NONE);
        let general = r.marks.arrow.clone().ok_or("no marks.arrow")?;
        let general = Written::of(&general, &pen, turn).ok();
        assert!(general.is_some(), "{direction:?}");
        assert_eq!(menu_look(&r)?.arrow, general, "{direction:?}: unstated");
        let plain = shown(&r, || row(&r))?;

        r.menu.submenu_arrow_shape = Some(quarter());
        let own = Written::of(&quarter(), &pen, turn).ok();
        assert_eq!(menu_look(&r)?.arrow, own, "{direction:?}: stated");
        assert!(shown(&r, || row(&r))? != plain, "{direction:?}: not drawn");
    }
    Ok(())
}
