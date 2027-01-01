//! The keys and presses of GNOME's menu, of the button that opens one and of
//! the menu bar (gnome-rows.md GN-89.15 to GN-89.24), and what Qt's do in
//! their place.

use native_theme::MnemonicUnderline;

use super::super::button::{key_down, key_up};
use super::*;

const QT: MenuInteraction = MenuInteraction::QMenu;

/// A point beside every menu a test opens.
fn beside() -> gpui::Point<Pixels> {
    point(px(900.), px(700.))
}

fn with(toolkit: MenuInteraction) -> impl FnOnce(&mut ResolvedTheme) {
    move |r| r.menu.interaction = Some(toolkit)
}

fn closed(cx: &mut VisualTestContext) -> bool {
    later(cx, 1000);
    cx.debug_bounds("native-menu-panel-0").is_none()
}

/// The keys of GNOME's menu that move, and those that do not. As macOS's,
/// whose arms these keys took before, the ends would stop the highlight and
/// Tab, Control with Down and the submenu right to left do nothing or the
/// other thing.
#[gpui::test]
fn gnomes_menu_moves_round_by_tab_too(base: &mut TestAppContext) {
    use gpui_base::LayoutDirection::{Ltr, Rtl};
    let cases: &[(_, &[&str], Lit)] = &[
        (Ltr, &["up", "down"], (Some(ALPHA), None)),
        (Ltr, &["tab"], (Some(BRAVO), None)),
        (Ltr, &["shift-tab"], (Some(LAST), None)),
        (Ltr, &["secondary-down"], (Some(BRAVO), None)),
        (Ltr, &["shift-down"], (Some(ALPHA), None)),
        (Ltr, &["down", "pagedown"], (Some(BRAVO), None)),
        (Ltr, &["down", "pageup"], (Some(BRAVO), None)),
        (Ltr, &["down", "right", "left"], (Some(BRAVO), None)),
        (Ltr, &["up", "up", "enter"], (Some(MORE), Some(Some(0)))),
        (Ltr, &["up", "up", "space"], (Some(MORE), Some(Some(0)))),
        (Rtl, &["up", "up", "right"], (Some(MORE), Some(Some(0)))),
        (Rtl, &["up", "up", "right", "left"], (Some(MORE), None)),
    ];
    for &(direction, keys, want) in cases {
        let mut base = base.clone();
        base.update(|cx| direction.set_global(cx));
        let (cx, opened) = menu_window(&mut base, with(GTK));
        for key in keys {
            activate_key(cx, key);
            redraw(cx);
        }
        assert_eq!(lit(cx, &opened), want, "{direction:?}: {keys:?}");
        assert_eq!(opened.ran.get(), None, "{direction:?}: {keys:?}");
    }
}

/// GN-89.16: Enter and Space run the item as they go down, once however long
/// they are held; Windows' rule would wait for the release, macOS's leave
/// Space without an effect.
#[gpui::test]
fn gnomes_item_runs_at_the_keys_press(base: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, with(GTK));
        let keystroke = gpui::Keystroke::parse(key).expect("a key");
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: true,
            prefer_character_input: false,
        });
        assert_eq!(opened.ran.get(), None, "{key}: a repeat");
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(opened.ran.get(), Some(ALPHA), "{key}");
        assert!(closed(cx), "{key}");
    }
}

/// GN-89.16: a marked letter runs its item, and with Alt does nothing, where
/// Qt's would run it too.
#[gpui::test]
fn gnomes_marked_letter_runs_without_alt(base: &mut TestAppContext) {
    for (toolkit, key, want) in [
        (GTK, "b", Some(1)),
        (GTK, "alt-b", None),
        (GTK, "x", None),
        (QT, "alt-b", Some(1)),
    ] {
        let mut base = base.clone();
        let (cx, opened) = menu_window_of(
            &mut base,
            |r| {
                r.menu.interaction = Some(toolkit);
                r.typography.mnemonic_underline = Some(MnemonicUnderline::WhileAltHeld);
            },
            |b, ran| {
                ["&Alpha", "&Bravo"].into_iter().enumerate().fold(
                    b.mnemonics(),
                    |b, (ix, label)| {
                        let ran = ran.clone();
                        b.item(MenuItem::new(label).on_click(move |_, _| ran.set(Some(ix))))
                    },
                )
            },
        );
        activate_key(cx, key);
        redraw(cx);
        assert_eq!(opened.ran.get(), want, "{toolkit:?}: {key}");
        assert_eq!(closed(cx), want.is_some(), "{toolkit:?}: {key}");
    }
}

/// GN-89.15: Home, End and the page keys scroll a long menu and leave its
/// current item; Qt's End goes to the last.
#[gpui::test]
fn gnomes_long_menu_scrolls_under_its_item(base: &mut TestAppContext) {
    let long = |b: MenuBuilder, _: &Rc<Cell<Option<usize>>>| {
        (0..200).fold(b, |b, ix| b.item(MenuItem::new(format!("Row {ix}"))))
    };
    let mut other = base.clone();
    let paged = |r: &mut ResolvedTheme| {
        r.menu.interaction = Some(GTK);
        r.menu.page_scroll = Some(0.9);
    };
    let (cx, opened) = menu_window_of(base, paged, long);
    let top = |cx: &mut VisualTestContext| {
        redraw(cx);
        f32::from(bounds(cx, "native-menu-row-0-0").top())
    };
    let start = top(cx);
    activate_key(cx, "pagedown");
    let page = top(cx);
    assert!(page < start, "Page Down scrolls");
    activate_key(cx, "end");
    let end = top(cx);
    assert!(end < page, "End further");
    activate_key(cx, "pageup");
    let back = top(cx);
    assert!(
        (back - end - (start - page)).abs() < 1.0,
        "Page Up as far as Page Down"
    );
    activate_key(cx, "home");
    assert_eq!(top(cx), start, "Home");
    assert_eq!(lit(cx, &opened).0, Some(0), "the current item stays");

    let (cx, opened) = menu_window_of(&mut other, with(QT), long);
    activate_key(cx, "end");
    assert_eq!(lit(cx, &opened).0, Some(199), "Qt's End");
}

/// A page key scrolls by the part of the view that `menu.page_scroll`
/// states: by half of it half as far as by the whole, and not at all where
/// the theme states none. With a part of its own the menu would go as far
/// under each.
#[gpui::test]
fn a_page_key_scrolls_by_the_stated_part(base: &mut TestAppContext) {
    let gone = |share: Option<f32>| {
        let mut app = base.clone();
        let (cx, _) = menu_window_of(
            &mut app,
            move |r| {
                r.menu.interaction = Some(GTK);
                r.menu.page_scroll = share;
            },
            |b, _| (0..200).fold(b, |b, ix| b.item(MenuItem::new(format!("Row {ix}")))),
        );
        redraw(cx);
        let start = bounds(cx, "native-menu-row-0-0").top();
        activate_key(cx, "pagedown");
        redraw(cx);
        f32::from(start - bounds(cx, "native-menu-row-0-0").top())
    };
    let whole = gone(Some(1.0));
    assert!(whole > 0.0, "a page");
    let half = gone(Some(0.5));
    assert!((half + half - whole).abs() < 1.5, "{half} of {whole}");
    assert_eq!(gone(None), 0.0, "none stated");
}

/// GN-89.19, GN-89.21: the pointer off the menu or on a disabled item takes
/// the highlight alone: the menu stays, and the keys go on from the item,
/// which Enter runs. Under Qt's none is current then.
#[gpui::test]
fn gnomes_item_stays_current_as_the_pointer_goes(base: &mut TestAppContext) {
    for (toolkit, off, key, want) in [
        (GTK, None, "enter", (Some(BRAVO), Some(BRAVO))),
        (GTK, None, "down", (Some(MORE), None)),
        (GTK, Some("native-menu-row-0-1"), "down", (Some(MORE), None)),
        (QT, None, "down", (Some(ALPHA), None)),
    ] {
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, with(toolkit));
        let bravo = centre(bounds(cx, "native-menu-row-0-2"));
        cx.simulate_mouse_move(bravo, None, Modifiers::none());
        later(cx, 1000);
        assert!(is_drawn_lit(cx, "native-menu-row-0-2"), "precondition");
        let to = match off {
            Some(row) => centre(bounds(cx, row)),
            None => beside(),
        };
        cx.simulate_mouse_move(to, None, Modifiers::none());
        later(cx, 1000);
        let what = format!("{toolkit:?}, {off:?}, {key}");
        assert!(!is_drawn_lit(cx, "native-menu-row-0-2"), "{what}: unlit");
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_some(),
            "{what}: open"
        );
        activate_key(cx, key);
        redraw(cx);
        assert_eq!(
            (
                opened.menu.read_with(cx, |m, _| m.highlighted()),
                opened.ran.get()
            ),
            want,
            "{what}"
        );
    }
}

/// GN-89.20: any of the three buttons runs the item it was pressed on, where
/// it is let go, a press dragged off and back too; let go on another item or
/// begun on a disabled one it runs nothing, and the menu stays. Qt's runs by
/// the left one alone, wherever its press began.
#[gpui::test]
fn gnomes_item_runs_by_any_button_that_began_on_it(base: &mut TestAppContext) {
    use MouseButton::{Left, Middle, Right};
    let cases: &[(_, _, &[usize], Option<usize>)] = &[
        (GTK, Left, &[BRAVO], Some(BRAVO)),
        (GTK, Middle, &[BRAVO], Some(BRAVO)),
        (GTK, Right, &[BRAVO], Some(BRAVO)),
        (GTK, Left, &[BRAVO, ALPHA, BRAVO], Some(BRAVO)),
        (GTK, Left, &[BRAVO, ALPHA], None),
        (GTK, Left, &[GONE, BRAVO], None),
        (QT, Left, &[BRAVO, ALPHA], Some(ALPHA)),
        (QT, Right, &[BRAVO], None),
    ];
    for &(toolkit, button, way, want) in cases {
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, with(toolkit));
        let row = |cx: &mut VisualTestContext, ix: usize| {
            let row = match ix {
                ALPHA => "native-menu-row-0-0",
                GONE => "native-menu-row-0-1",
                _ => "native-menu-row-0-2",
            };
            centre(bounds(cx, row))
        };
        let mut at = row(cx, way[0]);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        redraw(cx);
        cx.simulate_mouse_down(at, button, Modifiers::none());
        redraw(cx);
        for &ix in &way[1..] {
            at = row(cx, ix);
            cx.simulate_mouse_move(at, Some(button), Modifiers::none());
            redraw(cx);
        }
        cx.simulate_mouse_up(at, button, Modifiers::none());
        redraw(cx);
        let what = format!("{toolkit:?}: {button:?} over {way:?}");
        assert_eq!(opened.ran.get(), want, "{what}");
        assert_eq!(closed(cx), want.is_some(), "{what}");
    }
}

/// GN-89.20: GNOME's menu button opens its menu as the button is let go over
/// it, not beside it, and a press on it closes an open one, which its
/// release does not open again. Qt's opens at the press (K1080).
#[gpui::test]
fn gnomes_menu_button_opens_at_the_release(base: &mut TestAppContext) {
    for toolkit in [GTK, QT] {
        let mut base = base.clone();
        let cx = window_with_resolved(
            &mut base,
            Preset::KdeBreeze,
            ThemeContext::light(),
            with(toolkit),
            Box::new(|_, _| {
                div()
                    .child(
                        crate::widgets::Button::new("opens")
                            .label("B")
                            .menu(|b| b.item(MenuItem::new("Cut"))),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let button = centre(bounds(cx, "opens"));
        let is_open = |cx: &mut VisualTestContext| !closed(cx);
        let gtk = toolkit == GTK;
        let down = |cx: &mut VisualTestContext| {
            cx.simulate_mouse_move(button, None, Modifiers::none());
            cx.simulate_mouse_down(button, MouseButton::Left, Modifiers::none());
        };
        if gtk {
            down(cx);
            assert!(!is_open(cx), "held");
            // GN-89.25; given by the opening alone, it would not come.
            assert!(
                cx.update(|window, cx| window.focused(cx).is_some()),
                "the focus at the press"
            );
            cx.simulate_mouse_move(beside(), Some(MouseButton::Left), Modifiers::none());
            cx.simulate_mouse_up(beside(), MouseButton::Left, Modifiers::none());
            assert!(!is_open(cx), "let go beside it");
        }
        down(cx);
        assert_eq!(is_open(cx), !gtk, "{toolkit:?}: the press");
        cx.simulate_mouse_up(button, MouseButton::Left, Modifiers::none());
        assert!(is_open(cx), "{toolkit:?}: the release");
        down(cx);
        assert!(!is_open(cx), "{toolkit:?}: a press on it closes it");
        cx.simulate_mouse_up(button, MouseButton::Left, Modifiers::none());
        assert!(!is_open(cx), "{toolkit:?}: and its release leaves it");
    }
}

/// A bar of GNOME's with a menu of an item and a submenu, one of an item and
/// another; the item of the first notes that it ran.
fn gnome_bar(
    cx: &mut TestAppContext,
) -> (
    &mut VisualTestContext,
    Entity<MenuBar>,
    FocusHandle,
    Rc<Cell<usize>>,
) {
    let ran = Rc::new(Cell::new(0));
    let noted = ran.clone();
    let (cx, bar, before) = bar_window_of(cx, GTK, |bar| {
        bar.menu("File", move |b| {
            let noted = noted.clone();
            b.item(MenuItem::new("Quit").on_click(move |_, _| noted.set(noted.get() + 1)))
                .submenu("More", |b| b.item(MenuItem::new("Inner")))
        })
        .menu("Edit", |b| b.item(MenuItem::new("Undo")))
        .menu("View", |b| b.item(MenuItem::new("Zoom")))
    });
    (cx, bar, before, ran)
}

/// The title whose menu is open, the row current in it and whether a submenu
/// is open.
fn open_in(
    cx: &mut VisualTestContext,
    bar: &Entity<MenuBar>,
) -> Option<(usize, Option<usize>, bool)> {
    redraw(cx);
    redraw(cx);
    bar.read_with(cx, |bar, cx| {
        let (ix, menu) = bar.open_menu()?;
        let menu = menu.read(cx);
        Some((ix, menu.highlighted(), menu.submenu().is_some()))
    })
}

/// GN-89.22, GN-89.23: F10 gives GNOME's first title the focus and opens
/// nothing; there Down, Up, Enter and Space open its menu on the first item,
/// Left and Right go round the titles, right to left too, and Home, End,
/// letters, Escape and F10 do nothing. Without its arm the key does nothing.
#[gpui::test]
fn f10_gives_gnomes_first_title_the_focus(base: &mut TestAppContext) {
    use gpui_base::LayoutDirection::{Ltr, Rtl};
    let cases: &[(_, &[&str], usize)] = &[
        (Ltr, &["down"], 0),
        (Ltr, &["up"], 0),
        (Ltr, &["enter"], 0),
        (Ltr, &["space"], 0),
        (Ltr, &["home", "end", "e", "escape", "f10", "down"], 0),
        (Ltr, &["right", "down"], 1),
        (Ltr, &["left", "down"], 2),
        (Ltr, &["left", "right", "down"], 0),
        (Rtl, &["right", "down"], 1),
    ];
    for &(direction, keys, title) in cases {
        let mut base = base.clone();
        base.update(|cx| direction.set_global(cx));
        let (cx, bar, before, _) = gnome_bar(&mut base);
        activate_key(cx, "f10");
        assert_eq!(open_in(cx, &bar), None, "{keys:?}: F10 opens nothing");
        assert!(
            !cx.update(|window, _| before.is_focused(window)),
            "{keys:?}: the focus is the title's"
        );
        let (last, others) = keys.split_last().expect("a key");
        for key in others {
            activate_key(cx, key);
            assert_eq!(open_in(cx, &bar), None, "{direction:?}: {keys:?}, {key}");
        }
        activate_key(cx, last);
        assert_eq!(
            open_in(cx, &bar),
            Some((title, Some(0), false)),
            "{direction:?}: {keys:?}"
        );
    }
}

/// F10 is the application's where it binds the key, and Qt's bar leaves it.
#[gpui::test]
fn f10_is_left_where_it_is_not_gnomes(base: &mut TestAppContext) {
    let mut other = base.clone();
    let (cx, _, before, _) = gnome_bar(base);
    let heard = Rc::new(Cell::new(0));
    let counted = heard.clone();
    cx.update(|_, cx| {
        let binding = gpui::KeyBinding::load("f10", Box::new(Saves), None, false, None, cx);
        cx.bind_keys(binding.ok());
        cx.on_action(move |_: &Saves, _| counted.set(counted.get() + 1));
    });
    activate_key(cx, "f10");
    assert_eq!(heard.get(), 1, "the application's action");
    assert!(cx.update(|window, _| before.is_focused(window)));

    let (cx, _, before) = bar_window_of(&mut other, QT, |bar| {
        bar.menu("File", |b| b.item(MenuItem::new("Quit")))
    });
    activate_key(cx, "f10");
    redraw(cx);
    assert!(cx.update(|window, _| before.is_focused(window)), "Qt's");
}

/// GN-89.23: Tab leaves GNOME's bar from its title and does not come to it,
/// as it does to Windows'.
#[gpui::test]
fn gnomes_bar_is_no_tab_stop(base: &mut TestAppContext) {
    let (cx, _, before, _) = gnome_bar(base);
    cx.update(|window, cx| window.focus_prev(cx));
    redraw(cx);
    assert!(
        cx.update(|window, _| before.is_focused(window)),
        "the page's element is the one stop"
    );
    activate_key(cx, "f10");
    redraw(cx);
    assert!(!cx.update(|window, _| before.is_focused(window)));
    cx.update(|window, cx| window.focus_next(cx));
    redraw(cx);
    assert!(cx.update(|window, _| before.is_focused(window)), "on by it");
}

/// GN-89.18, GN-89.24: in an open menu of GNOME's bar Left and Right on a
/// plain item open the neighbour's, round the ends, and right to left alike;
/// on a submenu's item Right opens it, and in it the next title's.
#[gpui::test]
fn gnomes_bar_goes_to_the_neighbour(base: &mut TestAppContext) {
    use gpui_base::LayoutDirection::{Ltr, Rtl};
    type Stands = (usize, Option<usize>, bool);
    let cases: &[(&[&str], Stands)] = &[
        (&["right"], (1, Some(0), false)),
        (&["left"], (2, Some(0), false)),
        (&["left", "right"], (0, Some(0), false)),
        (&["down", "right"], (0, Some(1), true)),
        (&["down", "left"], (2, Some(0), false)),
        (&["down", "right", "right"], (1, Some(0), false)),
        (&["down", "right", "left"], (0, Some(1), false)),
    ];
    for direction in [Ltr, Rtl] {
        for &(keys, want) in cases {
            let mut base = base.clone();
            base.update(|cx| direction.set_global(cx));
            let (cx, bar, _, _) = gnome_bar(&mut base);
            cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, true, window, cx)));
            redraw(cx);
            for key in keys {
                activate_key(cx, key);
                redraw(cx);
            }
            assert_eq!(open_in(cx, &bar), Some(want), "{direction:?}: {keys:?}");
        }
    }
}

/// GN-89.24: Escape closes every level, the focus on GNOME's title, where a
/// second one does nothing; an item run leaves it there too. Handed back as
/// Qt's, it would be the page's.
#[gpui::test]
fn gnomes_title_has_the_focus_after_its_menu(base: &mut TestAppContext) {
    let (cx, bar, before, ran) = gnome_bar(base);
    let on_title = |cx: &mut VisualTestContext| {
        redraw(cx);
        !cx.update(|window, _| before.is_focused(window))
    };
    let title = centre(bounds(cx, "native-menu-title-0"));
    cx.simulate_click(title, Modifiers::none());
    assert_eq!(open_in(cx, &bar), Some((0, Some(0), false)), "a click");
    activate_key(cx, "down");
    activate_key(cx, "right");
    assert_eq!(open_in(cx, &bar), Some((0, Some(1), true)), "precondition");
    activate_key(cx, "escape");
    assert_eq!(open_in(cx, &bar), None, "every level");
    assert!(on_title(cx), "Escape");
    activate_key(cx, "escape");
    assert!(on_title(cx), "a second Escape");

    cx.update(|window, cx| before.focus(window, cx));
    redraw(cx);
    cx.simulate_click(title, Modifiers::none());
    redraw(cx);
    activate_key(cx, "enter");
    assert_eq!(ran.get(), 1);
    assert_eq!(open_in(cx, &bar), None);
    assert!(on_title(cx), "an item run");
}

/// An item's handler that gives the focus to what had it before the menu
/// opened (Edit > Find from the search field) leaves it there, the title at
/// rest; an item that moves no focus leaves it on the title. With the title
/// taking the focus after the handler, the field would lose it at once.
#[gpui::test]
fn gnomes_item_gives_the_focus_back(base: &mut TestAppContext) {
    let field: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let found = field.clone();
    let (cx, bar, before) = bar_window_of(base, GTK, |bar| {
        bar.menu("Edit", move |b| {
            let found = found.clone();
            b.item(MenuItem::new("Find").on_click(move |window, cx| {
                if let Some(field) = found.borrow().as_ref() {
                    field.focus(window, cx);
                }
            }))
            .item(MenuItem::new("Save").action(Box::new(Saves)))
        })
    });
    *field.borrow_mut() = Some(before.clone());
    let has_it = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.update(|window, _| before.is_focused(window))
    };
    for (by_key, down) in [(true, "enter"), (false, "space")] {
        cx.update(|window, cx| {
            before.focus(window, cx);
            bar.update(cx, |bar, cx| bar.open(0, by_key, window, cx));
        });
        assert!(!has_it(cx), "precondition: the menu's");
        activate_key(cx, down);
        assert_eq!(open_in(cx, &bar), None, "{down}");
        assert!(has_it(cx), "{down}: the field keeps the focus");
        activate_key(cx, "down");
        assert_eq!(open_in(cx, &bar), None, "{down}: no title hears the keys");
    }
    let saved = Rc::new(Cell::new(0));
    let counted = saved.clone();
    cx.update(|_, cx| {
        cx.on_action(move |_: &Saves, _| counted.set(counted.get() + 1));
    });
    cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, true, window, cx)));
    redraw(cx);
    activate_key(cx, "down");
    activate_key(cx, "enter");
    assert_eq!(saved.get(), 1, "the action");
    assert!(!has_it(cx), "the title has the focus");
}

/// GN-89.16, GN-89.24: the key that ran an item, still held, does nothing on
/// GNOME's title, which has the focus then; let go and pressed again it opens
/// the menu. Taken at its repeats, it would open the menu again and again;
/// Down, which runs nothing, opens it at a repeat too.
#[gpui::test]
fn gnomes_held_key_opens_no_menu_again(base: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let mut base = base.clone();
        let (cx, bar, _, ran) = gnome_bar(&mut base);
        cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, true, window, cx)));
        redraw(cx);
        key_down(cx, key, false);
        assert_eq!(ran.get(), 1, "{key}: the press");
        assert_eq!(open_in(cx, &bar), None, "{key}: the press");
        for _ in 0..2 {
            key_down(cx, key, true);
            assert_eq!(open_in(cx, &bar), None, "{key}: held");
        }
        key_up(cx, key);
        assert_eq!(open_in(cx, &bar), None, "{key}: let go");
        assert_eq!(ran.get(), 1, "{key}: once");
        key_down(cx, key, false);
        assert_eq!(open_in(cx, &bar), Some((0, Some(0), false)), "{key}: again");
        key_up(cx, key);
        activate_key(cx, "escape");
        key_down(cx, "down", true);
        assert_eq!(open_in(cx, &bar), Some((0, Some(0), false)), "Down held");
    }
}

/// A press on GNOME's title whose release never came is over at the next
/// press in the window and as the window is deactivated: the button let go
/// over an item it was not pressed on then runs nothing. Kept, the item would
/// run as if the press on the title had gone on to it (GN-89.22).
#[gpui::test]
fn gnomes_lost_release_of_a_title_runs_nothing(base: &mut TestAppContext) {
    for pressed in [true, false] {
        let mut base = base.clone();
        let ran = Rc::new(Cell::new(0));
        let noted = ran.clone();
        let (cx, bar, _) = bar_window_of(&mut base, GTK, |bar| {
            bar.menu("File", move |b| {
                let noted = noted.clone();
                b.item(MenuItem::new("Gone").disabled(true))
                    .item(MenuItem::new("Quit").on_click(move |_, _| noted.set(noted.get() + 1)))
            })
        });
        // Only an active window can be told that it no longer is.
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let title = centre(bounds(cx, "native-menu-title-0"));
        cx.simulate_mouse_move(title, None, Modifiers::none());
        cx.simulate_mouse_down(title, MouseButton::Left, Modifiers::none());
        assert!(open_in(cx, &bar).is_some(), "precondition: {pressed}");
        later(cx, 1000);
        let gone = centre(bounds(cx, "native-menu-row-0-0"));
        let item = centre(bounds(cx, "native-menu-row-0-1"));
        cx.simulate_mouse_move(gone, None, Modifiers::none());
        redraw(cx);
        if pressed {
            cx.simulate_mouse_down(gone, MouseButton::Left, Modifiers::none());
        } else {
            cx.deactivate_window();
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
        }
        redraw(cx);
        assert!(open_in(cx, &bar).is_some(), "still open: {pressed}");
        cx.simulate_mouse_move(item, Some(MouseButton::Left), Modifiers::none());
        redraw(cx);
        cx.simulate_mouse_up(item, MouseButton::Left, Modifiers::none());
        assert_eq!(ran.get(), 0, "a press: {pressed}");
    }
}

/// GN-89.22: a press on GNOME's title opens its menu, which a second press
/// closes; the other buttons and the pointer alone open nothing, and with a
/// menu open the pointer goes on to another title. The press let go over an
/// item runs it, and beside the menu leaves it open.
#[gpui::test]
fn gnomes_title_opens_at_the_press(base: &mut TestAppContext) {
    let (cx, bar, _, ran) = gnome_bar(base);
    let title = centre(bounds(cx, "native-menu-title-0"));
    let edit = centre(bounds(cx, "native-menu-title-1"));
    cx.simulate_mouse_move(title, None, Modifiers::none());
    assert_eq!(open_in(cx, &bar), None, "the pointer alone");
    for button in [MouseButton::Right, MouseButton::Middle] {
        cx.simulate_mouse_down(title, button, Modifiers::none());
        cx.simulate_mouse_up(title, button, Modifiers::none());
        assert_eq!(open_in(cx, &bar), None, "{button:?}");
    }
    cx.simulate_mouse_down(title, MouseButton::Left, Modifiers::none());
    assert_eq!(open_in(cx, &bar).map(|(ix, ..)| ix), Some(0), "held");
    later(cx, 1000);
    let item = centre(bounds(cx, "native-menu-row-0-0"));
    cx.simulate_mouse_move(item, Some(MouseButton::Left), Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_up(item, MouseButton::Left, Modifiers::none());
    assert_eq!(ran.get(), 1, "let go over an item");
    assert_eq!(open_in(cx, &bar), None);
    later(cx, 1000);

    cx.simulate_mouse_move(title, None, Modifiers::none());
    cx.simulate_mouse_down(title, MouseButton::Left, Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_move(beside(), Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(beside(), MouseButton::Left, Modifiers::none());
    assert_eq!(open_in(cx, &bar).map(|(ix, ..)| ix), Some(0), "beside it");
    later(cx, 1000);
    // A release over an item that no press on a title or on it began.
    cx.simulate_mouse_move(item, None, Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_up(item, MouseButton::Left, Modifiers::none());
    assert_eq!(ran.get(), 1, "a release alone runs nothing");

    cx.simulate_mouse_move(edit, None, Modifiers::none());
    assert_eq!(open_in(cx, &bar).map(|(ix, ..)| ix), Some(1), "on to Edit");
    later(cx, 1000);
    cx.simulate_mouse_down(edit, MouseButton::Left, Modifiers::none());
    assert_eq!(open_in(cx, &bar), None, "a second press");
    cx.simulate_mouse_up(edit, MouseButton::Left, Modifiers::none());
    assert_eq!(open_in(cx, &bar), None, "and its release");
}
