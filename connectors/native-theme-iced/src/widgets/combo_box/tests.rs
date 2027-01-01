use iced_core::keyboard::key;
use iced_core::time::{Duration, Instant};
use iced_core::{Color, Point};
use native_theme::{ComboBoxRule, Direction, IconPatch, Preset, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::drop_down::tests::{
    Picked, SIZE, drawn, field, frame, framed, k185_keys, key_event, letter, list, named, near,
    not_static_noto_sans, press, px, send, shot,
};
use crate::widgets::text_field::tests::{
    TestResult, Timed, Window, assert_between, assert_focus_fades_from_the_hovered_line, kde,
    lined, reddened,
};

mod corners;
mod join;
mod place;
mod rule;
mod winui;

const ID: &str = "combo-box";

/// An editable combo box of `r` over `options` with the text `value`, each
/// text typed kept in `typed` and each option taken in `picked`.
fn combo_box<'a>(
    r: &ResolvedTheme,
    options: &'a [String],
    value: &str,
    typed: &Picked,
    picked: &Picked,
) -> Mapped<ComboBox<'a, String, (), iced::Renderer>> {
    let typed = Rc::clone(typed);
    let picked = Rc::clone(picked);
    Ok(ComboBox::new(r, options, value, move |option| {
        picked.borrow_mut().push(option);
    })?
    .on_input(move |text| typed.borrow_mut().push(text))
    .placeholder("Type a fruit")
    .width(200.0)
    .id(ID))
}

use std::rc::Rc;

fn fruit() -> Vec<String> {
    ["Apple", "Banana", "Cherry"].map(str::to_owned).to_vec()
}

/// The combo box's state, under its ring's: the window's root, as iced's
/// container keeps its content's state in its own tree.
fn state<'t>(
    window: &'t Window<'_>,
) -> Option<&'t State<<iced::Renderer as text::Renderer>::Paragraph>> {
    window.tree.children.first().and_then(state_of)
}

fn is_open(window: &Window<'_>) -> bool {
    state(window).is_some_and(|s| s.list.open)
}

/// An editable box's placeholder is `combo_box.placeholder`'s colour
/// (kde-breeze #707d8a, K820), else the text field's.
#[test]
fn the_fields_placeholder_is_the_combo_boxs() -> TestResult {
    let (typed, picked) = (Picked::default(), Picked::default());
    let r = kde();
    let field = combo_box(&r, &[], "", &typed, &picked)?.field;
    let want = crate::to_color(native_theme::Color::from_srgb8(0x70, 0x7d, 0x8a, 0xff));
    assert_eq!(field.placeholder_ink(), want);
    let mut unstated = r.clone();
    unstated.combo_box = native_theme::Theme::preset(Preset::Material3)
        .resolve(&ThemeContext::light())
        .combo_box;
    let own = TextField::<(), iced::Renderer>::new(&unstated, "", "")?.placeholder_ink();
    let field = combo_box(&unstated, &[], "", &typed, &picked)?.field;
    assert_eq!(field.placeholder_ink(), own);
    Ok(())
}

/// Typing sends `on_input` and opens the list; Home, End and letters stay
/// the field's; Down moves the current row; Escape closes the list and
/// leaves the field focused; F4 opens it, and Enter takes its row, sends
/// `on_select` once and passes on.
/// A field's height stated as its text's line and its padding holds the
/// line though the sums, in another order, miss it by a float step; a
/// height a pixel short does not, nor one that leaves no line.
#[test]
fn an_edit_height_of_the_line_and_the_padding_holds_it() -> TestResult {
    let padding = Padding {
        top: 6.1,
        bottom: 5.7,
        ..Padding::ZERO
    };
    let missed = (1..2000)
        .map(|i| 10.0 + i as f32 * 0.013)
        .find(|own| (own + padding.top + padding.bottom) - padding.top - padding.bottom < *own)
        .ok_or("no line the sums miss")?;
    let own = missed;
    let height = own + padding.top + padding.bottom;
    assert!(edit_line(height, padding, Some(own)).is_some(), "{own}");
    assert_eq!(edit_line(height - 1.0, padding, Some(own)), None);
    assert_eq!(
        edit_line(height, padding, None),
        Some(height - padding.top - padding.bottom)
    );
    assert_eq!(edit_line(11.0, padding, None), None);
    Ok(())
}

/// `combo_box.field`'s margin is a drop-down's alone: an editable combo
/// box, whose frame is its whole widget (K254), reads none of it and is
/// built under a margin a drop-down reports; where its list stands as a
/// drop-down's (`combo_box.edit_list_as_plain`, K909) it reads the margin
/// for the list and reports it too.
#[test]
fn an_editable_combo_box_reads_no_field_margin() -> TestResult {
    use native_theme::{Edges, PartPatch};
    let patch = ThemePatch::new()
        .combo_box(ComboBoxRule::new().field(PartPatch::new().margin(Edges::all(-1.0))));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    assert_eq!(r.combo_box.edit_list_as_plain, Some(true));
    assert_eq!(
        combo_box(&r, &options, "", &typed, &picked).err(),
        Some(crate::Unmapped("combo_box.field(NONE).margin.top"))
    );
    r.combo_box.edit_list_as_plain = None;
    assert!(combo_box(&r, &options, "", &typed, &picked).is_ok());
    assert_eq!(drop_down_look(&r)?.margin, Padding::ZERO);
    let drop_down = super::super::DropDown::<'_, String, (), iced::Renderer>::new(
        &r,
        &options[..],
        None,
        |_| (),
    );
    assert_eq!(
        drop_down.err(),
        Some(crate::Unmapped("combo_box.field(NONE).margin.top"))
    );
    Ok(())
}

/// kde-breeze's editable box is ringed as `combo_box.edit_focus` states
/// (K948, K949): the band 2 wide from 1 inside the widget, its inner edge's
/// corners 5, for a key's focus alone, for any focus and a key's the same;
/// where the datum is unstated, the plain box's ring, `combo_box.field`'s.
#[test]
fn an_editable_box_is_ringed_by_its_edit_focus() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let r = kde();
    let stated = r
        .combo_box
        .edit_focus
        .as_ref()
        .ok_or("kde-breeze states it")?;
    let (ring, key) = combo_box(&r, &options, "", &typed, &picked)?.field.rings();
    let ring = ring.ok_or("a ring")?;
    assert_eq!(key, Some(ring));
    assert_eq!(ring.offset, stated.offset);
    assert_eq!(ring.offset, -1.0);
    assert_eq!(ring.width, 2.0);
    assert!(ring.keyboard_only);
    assert_eq!(ring.corners, Some(iced_core::border::Radius::from(5.0)));
    assert_ne!(Some(ring), drop_down_look(&r)?.rings.0);

    let mut unstated = r.clone();
    unstated.combo_box.edit_focus = None;
    let rings = combo_box(&unstated, &options, "", &typed, &picked)?
        .field
        .rings();
    assert_eq!(rings, drop_down_look(&unstated)?.rings);
    assert_ne!(rings.1, Some(ring));
    Ok(())
}

/// Under every preset, light and dark, a box holding the focus is drawn with
/// its ring at the ring's place, after Tab and after a press, there but for
/// a ring for keyboard focus only; without the focus it has none. adwaita's
/// box rings its parts itself (`rule::adwaita_rings_the_part_with_the_focus`)
/// and has none round the whole.
#[test]
fn a_focused_box_is_drawn_with_its_ring() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let mut ringed = 0;
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&ctx);
            let made = || combo_box(&r, &options, "", &typed, &picked);
            // A dark theme's ring may be as white as the window of a test.
            let ground = r.colors.window.background.ok_or("no window colour")?;
            let ground = crate::to_color(ground);
            let (ring, key_ring) = made()?.field.rings();
            let shown = ring.filter(|ring| !ring.keyboard_only);
            for (how, want) in [("none", None), ("Tab", key_ring), ("a press", shown)] {
                // The box as the window has it, and without its wrapper.
                let bare: crate::widgets::text_field::tests::El<'_> = Element::new(made()?.built());
                let mut shots = Vec::new();
                let mut at = Rectangle::default();
                for element in [made()?.into(), bare] {
                    let element = iced_widget::container(element)
                        .padding(20.0)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .style(move |_: &Theme| iced_widget::container::background(ground));
                    let mut window = Window::new(element.into(), SIZE)?;
                    at = field(&window).ok_or("no field")?;
                    match how {
                        "Tab" => {
                            let _ = named(&mut window, key::Named::Tab);
                            window
                                .operate_chained(widget::operation::focusable::focus_next::<()>());
                        }
                        "a press" => {
                            let _ = press(&mut window, at.center());
                        }
                        _ => {}
                    }
                    assert_eq!(window.holds_focus(), how != "none", "{preset:?} {how}");
                    shots.push(shot(&mut window));
                }
                let [ours, bare] = shots.as_slice() else {
                    return Err("two shots".into());
                };
                let quad = want.and_then(|ring| ring.quad(at)).map(|(quad, _)| quad);
                let (from, to) = quad.map_or((at.x - 4.0, at.x + 4.0), |quad| {
                    (quad.bounds.x, quad.bounds.x + quad.border.width)
                });
                let drawn = (from.floor() as i32..to.ceil() as i32).any(|x| {
                    px(ours, x as f32, at.center_y()) != px(bare, x as f32, at.center_y())
                });
                assert_eq!(drawn, want.is_some(), "{preset:?} {how}: {quad:?}");
                ringed += usize::from(drawn);
            }
        }
    }
    assert!(ringed > 0);
    Ok(())
}

/// iced's own runtime over one element, as `iced_test`'s `Simulator` keeps
/// it, its frames a second apart from the first and its operations run whole.
struct Run<'a> {
    ui: iced_test::runtime::UserInterface<'a, (), Theme, iced::Renderer>,
    renderer: iced::Renderer,
    cursor: mouse::Cursor,
    now: Instant,
}

impl<'a> Run<'a> {
    fn new(element: crate::widgets::text_field::tests::El<'a>) -> Result<Self, String> {
        let mut renderer = crate::widgets::text_field::tests::renderer()?;
        let cache = iced_test::runtime::user_interface::Cache::new();
        let ui = iced_test::runtime::UserInterface::build(element, SIZE, cache, &mut renderer);
        Ok(Self {
            ui,
            renderer,
            cursor: mouse::Cursor::Unavailable,
            now: Instant::now(),
        })
    }

    fn event(&mut self, event: Event) {
        let _ = self.ui.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut iced_core::clipboard::Null,
            &mut Vec::new(),
        );
    }

    fn key(&mut self, named: key::Named) {
        self.event(key_event(keyboard::Key::Named(named), None, false));
    }

    fn click(&mut self, at: Point) {
        self.cursor = mouse::Cursor::Available(at);
        self.event(Event::Mouse(mouse::Event::CursorMoved { position: at }));
        for event in iced_test::simulator::click() {
            self.event(event);
        }
    }

    fn operate(&mut self, operation: impl widget::Operation + 'static) {
        let mut current: Box<dyn widget::Operation> = Box::new(operation);
        loop {
            self.ui.operate(&self.renderer, current.as_mut());
            let widget::operation::Outcome::Chain(next) = current.finish() else {
                break;
            };
            current = next;
        }
    }

    fn found<S>(&mut self, selector: S) -> Option<Rectangle>
    where
        S: iced_test::Selector + Send,
        S::Output: iced_test::selector::Bounded + Clone + Send,
    {
        use iced_test::selector::Bounded;
        use widget::Operation;
        let mut find = selector.find();
        self.ui
            .operate(&self.renderer, &mut widget::operation::black_box(&mut find));
        match find.finish() {
            widget::operation::Outcome::Some(Some(found)) => Some(found.bounds()),
            _ => None,
        }
    }

    fn shot(&mut self) -> Vec<u8> {
        use iced_core::renderer::Headless;
        for _ in 0..2 {
            self.now += Duration::from_secs(1);
            let frame = window::Event::RedrawRequested(self.now);
            self.event(Event::Window(frame));
        }
        let style = renderer::Style {
            text_color: Color::BLACK,
        };
        self.ui
            .draw(&mut self.renderer, &Theme::Light, &style, self.cursor);
        let physical = Size::new(SIZE.width as u32, SIZE.height as u32);
        self.renderer.screenshot(physical, 1.0, Color::BLACK)
    }
}

/// The ring of an editable box goes with its focus: under every preset,
/// light and dark, focused by a press and by Tab, the box whose open list
/// has a row taken with the mouse or with Enter, is left by Escape or by a
/// press outside is drawn as after an operation, which asks it for its
/// focus; where the theme states no `combo_box.interaction` a row taken
/// gives the focus up, in the list's own events, which the box's ring does
/// not see. GTK's list opens by the arrow alone.
#[test]
fn the_ring_goes_with_the_focus_a_taken_row_gives_up() -> TestResult {
    let options = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let mut given_up = 0;
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = native_theme::Theme::preset(*preset).resolve(&ctx);
            // Two pictures of one caret, whatever the time between them.
            r.caret.blink_off_ms = Some(0);
            let rule = r.combo_box.interaction;
            let own_rule = rule.is_none();
            for by_key in [false, true] {
                for way in ["a row", "Enter", "Escape", "outside"] {
                    let what = format!("{preset:?} {ctx:?}, by a key {by_key}: {way}");
                    let ours = combo_box(&r, &options, "", &typed, &picked)?;
                    let mut run = Run::new(framed(ours, None))?;
                    let field = run.found(iced_test::selector::id(ID)).ok_or("no field")?;
                    if by_key {
                        run.key(key::Named::Tab);
                        run.operate(widget::operation::focusable::focus_next::<()>());
                    } else {
                        run.click(field.center());
                    }
                    // F4 opens no list of AppKit's.
                    if rule == Some(native_theme::ComboBoxInteraction::NsPopUpButton) {
                        run.key(key::Named::ArrowDown);
                    } else if rule == Some(native_theme::ComboBoxInteraction::GtkDropDown) {
                        let look = drop_down_look(&r)?;
                        let size = look.text_size.ok_or("no text size")?;
                        run.click(look.edit_column_in(field, size).center());
                    } else if !own_rule {
                        run.key(key::Named::F4);
                    }
                    let _ = run.shot();
                    let row = (run.found("Banana")).ok_or_else(|| format!("{what}: no list"))?;
                    let before = picked.borrow().len();
                    match way {
                        "a row" => run.click(row.center()),
                        "Enter" => {
                            run.key(key::Named::ArrowDown);
                            run.key(key::Named::Enter);
                        }
                        "Escape" => run.key(key::Named::Escape),
                        _ => run.click(Point::new(SIZE.width - 5.0, SIZE.height - 5.0)),
                    }
                    let taken = matches!(way, "a row" | "Enter");
                    assert_eq!(picked.borrow().len() - before, usize::from(taken), "{what}");
                    let left = run.shot();
                    let held = run.found(iced_test::selector::is_focused()).is_some();
                    if own_rule && taken {
                        assert!(!held, "{what}: the focus given up");
                        given_up += 1;
                    }
                    assert!(
                        left == run.shot(),
                        "{what}: the ring, the focus held: {held}"
                    );
                }
            }
        }
    }
    assert!(given_up > 0);
    Ok(())
}

#[test]
fn typing_opens_the_list_and_enter_takes_its_row() -> TestResult {
    let r = kde();
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    assert!(!is_open(&window));
    let _ = letter(&mut window, "b");
    assert_eq!(*typed.borrow(), ["b"], "typing sends on_input");
    assert!(is_open(&window), "typing opens the list");
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    let _ = named(&mut window, key::Named::End);
    assert_eq!(current(&window), None, "End is the field's");
    assert!(
        named(&mut window, key::Named::Enter),
        "an Enter that chooses no row is the list's"
    );
    assert!(is_open(&window) && picked.borrow().is_empty());
    let _ = named(&mut window, key::Named::ArrowDown);
    let _ = named(&mut window, key::Named::ArrowDown);
    assert_eq!(current(&window), Some(1));
    assert!(named(&mut window, key::Named::Escape), "Escape captured");
    assert!(!is_open(&window), "Escape closes");
    assert_eq!(
        window.focused(),
        Some(widget::Id::new(ID)),
        "Escape unfocused the field"
    );
    assert!(picked.borrow().is_empty());
    let _ = named(&mut window, key::Named::F4);
    assert!(is_open(&window), "F4 opens");
    let _ = named(&mut window, key::Named::ArrowDown);
    let _ = named(&mut window, key::Named::ArrowDown);
    assert!(
        !named(&mut window, key::Named::Enter),
        "Enter passes on to the window"
    );
    assert!(!is_open(&window), "Enter closes");
    assert_eq!(*picked.borrow(), ["Banana"]);
    Ok(())
}

/// Under no `combo_box.interaction` the open list moves as iced's
/// own `ComboBox` moves its list's hovered option (iced_widget 0.14.2
/// `src/combo_box.rs`, `update`): Down from no row to the first, Up on the
/// first to the last and Down on the last to the first, a held key's
/// repeats moving too, Tab as Down and Shift+Tab as Up, Shift+Down not at
/// all; Enter takes the row.
#[test]
fn with_no_interaction_stated_the_open_list_moves_as_iceds_combo_box() -> TestResult {
    use crate::widgets::drop_down::tests::held_key;
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.combo_box.interaction = None;
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let _ = letter(&mut window, "b");
    assert!(is_open(&window), "typing opens the list");
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    let none = keyboard::Modifiers::default();
    let shift = keyboard::Modifiers::SHIFT;
    for (named, repeat, modifiers, want) in [
        (key::Named::ArrowDown, false, none, Some(0)),
        (key::Named::ArrowUp, false, none, Some(2)),
        (key::Named::ArrowDown, true, none, Some(0)),
        (key::Named::ArrowDown, true, none, Some(1)),
        (key::Named::Tab, false, none, Some(2)),
        (key::Named::Tab, false, shift, Some(1)),
        (key::Named::ArrowUp, true, shift, Some(0)),
        (key::Named::Tab, false, none, Some(1)),
    ] {
        let event = held_key(keyboard::Key::Named(named), None, repeat, modifiers);
        let what = format!("{named:?}, repeat {repeat}, {modifiers:?}");
        assert!(
            send(&mut window, event, mouse::Cursor::Unavailable),
            "{what} taken"
        );
        assert_eq!(current(&window), want, "{what}");
    }
    let event = held_key(
        keyboard::Key::Named(key::Named::ArrowDown),
        None,
        false,
        shift,
    );
    let _ = send(&mut window, event, mouse::Cursor::Unavailable);
    assert_eq!(current(&window), Some(1), "Shift+Down");
    let _ = named(&mut window, key::Named::Enter);
    assert_eq!(*picked.borrow(), ["Banana"]);
    assert!(!is_open(&window), "a row taken closes the list");
    // The list keeps the Enter from the field, which gives the focus up at
    // the next event.
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    });
    let _ = send(&mut window, moved, mouse::Cursor::Unavailable);
    assert_ne!(
        window.focused(),
        Some(widget::Id::new(ID)),
        "and gives the focus up"
    );
    Ok(())
}

/// Under no `combo_box.interaction` (material-3) the list opens as iced's own
/// `ComboBox`'s does, when the field takes the focus, and Escape takes the
/// field's focus and closes it; kde-breeze's (`QComboBox`) opens on typing
/// or the column, not on the focus.
#[test]
fn the_list_opens_on_the_focus_where_no_interaction_is_stated() -> TestResult {
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    });
    for (r, opens) in [
        (
            native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light()),
            true,
        ),
        (kde(), false),
    ] {
        let all = fruit();
        let (typed, picked) = (Picked::default(), Picked::default());
        let ours = combo_box(&r, &all, "", &typed, &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        let _ = send(&mut window, moved.clone(), mouse::Cursor::Unavailable);
        assert_eq!(is_open(&window), opens, "opens {opens}");
        if opens {
            let _ = named(&mut window, key::Named::Escape);
            assert!(!is_open(&window), "Escape closes");
            assert_ne!(window.focused(), Some(widget::Id::new(ID)));
        }
    }
    Ok(())
}

/// Under no `combo_box.interaction` (material-3) the list shows while the
/// field holds the focus, as iced's own `ComboBox`'s does: a press on the
/// field's text, one on the arrow's column and the window's loss of the
/// focus and its return leave the field focused and the list open; a press
/// beside both takes the focus and closes it. kde-breeze's list closes as
/// the window loses the focus.
#[test]
fn without_an_interaction_the_list_shows_while_the_field_holds_the_focus() -> TestResult {
    let window_event = |event: window::Event, window: &mut Window<'_>| {
        let _ = send(window, Event::Window(event), mouse::Cursor::Unavailable);
    };
    let material = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&material, &all, "", &typed, &picked)?;
    let look = drop_down_look(&material)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    window.focus(ID);
    window_event(window::Event::Focused, &mut window);
    assert!(is_open(&window), "the focus opens the list");
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    let _ = named(&mut window, key::Named::ArrowDown);
    let _ = named(&mut window, key::Named::ArrowDown);
    assert_eq!(current(&window), Some(1), "Down twice");
    let on_text = Point::new(at.x + 10.0, at.center_y());
    let on_column = match look.column {
        Some(column) => Point::new(
            at.x + at.width - look.padding.right - column / 2.0,
            at.center_y(),
        ),
        None => Point::new(at.x + at.width - 2.0, at.center_y()),
    };
    for (what, at) in [
        ("the field's text", on_text),
        ("the arrow's column", on_column),
    ] {
        let _ = press(&mut window, at);
        assert!(is_open(&window), "a press on {what} keeps the list open");
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
        assert_eq!(current(&window), Some(1), "{what}: the current row kept");
    }
    window_event(window::Event::Unfocused, &mut window);
    assert!(is_open(&window), "the window's loss of the focus");
    window_event(window::Event::Focused, &mut window);
    assert!(is_open(&window), "the window's focus back");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert_eq!(
        current(&window),
        Some(1),
        "the window's focus back: the row kept"
    );
    window.rebuild(framed(
        combo_box(&material, &[], "", &typed, &picked)?,
        None,
    ));
    assert!(list(&mut window).is_none(), "no options: no list shown");
    window_event(window::Event::Focused, &mut window);
    assert!(!is_open(&window), "no options: the list closed");
    window.rebuild(framed(
        combo_box(&material, &all, "", &typed, &picked)?,
        None,
    ));
    window_event(window::Event::Focused, &mut window);
    assert!(is_open(&window), "the options back: the list open again");
    let _ = press(&mut window, Point::new(SIZE.width - 2.0, 2.0));
    assert!(!is_open(&window), "a press beside both closes the list");
    assert_ne!(window.focused(), Some(widget::Id::new(ID)));
    assert!(picked.borrow().is_empty());

    let r = kde();
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let _ = named(&mut window, key::Named::F4);
    assert!(is_open(&window), "F4 opens kde-breeze's list");
    window_event(window::Event::Unfocused, &mut window);
    assert!(
        !is_open(&window),
        "kde-breeze's list closes with the window's focus"
    );
    Ok(())
}

/// The combo box's list leaves as the drop-down's: closed by Enter it is
/// still there at 100 ms, gone at 600; a Space, an arrow or an Enter pressed
/// meanwhile is the field's, not the list's, and takes no row.
#[test]
fn a_leaving_list_takes_no_key() -> TestResult {
    let r = kde();
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let start = Instant::now();
    let ms = |ms| start + Duration::from_millis(ms);
    assert!(named(&mut window, key::Named::F4));
    let _ = frame(&mut window, ms(0));
    let _ = frame(&mut window, ms(1000));
    let _ = named(&mut window, key::Named::ArrowDown);
    let _ = named(&mut window, key::Named::Enter);
    assert_eq!(*picked.borrow(), ["Apple"]);
    let _ = frame(&mut window, ms(2000));
    let _ = frame(&mut window, ms(2100));
    assert!(list(&mut window).is_some(), "gone at once");
    assert!(!named(&mut window, key::Named::Enter), "Enter is captured");
    assert_eq!(*picked.borrow(), ["Apple"], "taken twice");
    let _ = frame(&mut window, ms(2600));
    assert!(list(&mut window).is_none(), "still there at 600 ms");
    Ok(())
}

/// Closed and focused, the keys of K185 act as on Qt's editable combo box,
/// each pressed from the same state (the text Charlie, of Alpha to Echo):
/// Down and Page Down choose Delta, Up, Alt+Up and Page Up Bravo, captured
/// and the list left closed; Alt+Down and F4 open it, captured, choosing
/// nothing; Space and D are typed; Home and End choose nothing and leave it
/// closed; Enter chooses nothing and passes on.
#[test]
fn closed_keys_choose_open_type_or_pass_on() -> TestResult {
    let r = kde();
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    for (name, event) in k185_keys() {
        let (typed, picked) = (Picked::default(), Picked::default());
        let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        let captured = send(&mut window, event, mouse::Cursor::Unavailable);
        let chosen = match name {
            "Down" | "Page Down" => Some("Delta"),
            "Up" | "Alt+Up" | "Page Up" => Some("Bravo"),
            _ => None,
        };
        let want: Vec<String> = chosen.map(str::to_owned).into_iter().collect();
        assert_eq!(*picked.borrow(), want, "{name}: what it chose");
        match name {
            "Space" | "D" => assert!(!typed.borrow().is_empty(), "{name}: not typed"),
            "Alt+Down" | "F4" => {
                assert!(is_open(&window), "{name}: the list closed");
                assert!(captured, "{name}: passed on");
            }
            "Enter" => {
                assert!(!is_open(&window), "{name}: the list open");
                assert!(!captured, "{name}: captured");
            }
            _ => {
                assert!(!is_open(&window), "{name}: the list open");
                assert!(typed.borrow().is_empty(), "{name}: typed");
            }
        }
        if chosen.is_some() {
            assert!(captured, "{name}: passed on");
        }
    }
    // A held Down chooses again on its repeat, as Qt's does.
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let repeat = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, true);
    assert!(
        send(&mut window, repeat, mouse::Cursor::Unavailable),
        "captured"
    );
    assert_eq!(*picked.borrow(), ["Delta"], "a repeat chooses");
    Ok(())
}

/// The list opens on the option whose text is the field's.
#[test]
fn the_list_opens_on_the_options_text() -> TestResult {
    let r = kde();
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Cherry", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let _ = named(&mut window, key::Named::F4);
    assert_eq!(state(&window).and_then(|s| s.list.current.get()), Some(2));
    Ok(())
}

/// kde-breeze with the editable box's arrow `rest` at rest and `hover`
/// with the pointer on its column.
fn arrow_theme(rest: native_theme::Color, hover: native_theme::Color) -> ResolvedTheme {
    let patch = ThemePatch::new()
        .combo_box(ComboBoxRule::new().edit_chevron(IconPatch::new().color(rest)))
        .combo_box(
            ComboBoxRule::new()
                .states(WidgetState::HOVER)
                .edit_chevron(IconPatch::new().color(hover)),
        );
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The pixel of `shot` in `column` nearest `color`, by the sum of the
/// channels' distances.
fn nearest(shot: &[u8], column: Rectangle, color: Color) -> Option<[u8; 3]> {
    let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round());
    let distance = |p: [u8; 3]| -> f32 {
        p.iter()
            .zip(want)
            .map(|(&got, want)| (f32::from(got) - want).abs())
            .sum()
    };
    let mut best: Option<[u8; 3]> = None;
    let mut y = column.y + 1.0;
    while y < column.y + column.height - 1.0 {
        let mut x = column.x;
        while x < column.x + column.width {
            if let Some(p) = px(shot, x, y)
                && best.is_none_or(|b| distance(p) < distance(b))
            {
                best = Some(p);
            }
            x += 1.0;
        }
        y += 1.0;
    }
    best
}

/// The arrow lies centred in the arrow's column at the field's end, where
/// the drop-down's does, in `combo_box.edit_chevron(NONE)`'s colour, and
/// in `(HOVER)`'s with the pointer on the column; a press on the column
/// opens the list and focuses the field, another closes it. The field's
/// text runs to the column: its trailing padding is the column and its
/// inset from the edge.
#[test]
fn the_arrow_column_opens_and_takes_its_colours() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let green = native_theme::Color::rgb(0.0, 0.6, 0.0);
    let r = arrow_theme(red, green);
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let look = drop_down_look(&r)?;
    let column_width = look.column.ok_or("no arrow column")?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let column = Rectangle {
        x: at.x + at.width - look.padding.right - column_width,
        y: at.y,
        width: column_width,
        height: at.height,
    };
    let pixels = shot(&mut window);
    let rest = nearest(&pixels, column, crate::to_color(red));
    assert!(near(rest, crate::to_color(red), 40.0), "at rest {rest:?}");
    let on = Point::new(column.center_x(), column.center_y());
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved { position: on }),
        mouse::Cursor::Available(on),
    );
    // The frames that settle the list would take the pointer away.
    let pixels = drawn(&mut window, mouse::Cursor::Unavailable);
    let hover = nearest(&pixels, column, crate::to_color(green));
    assert!(
        near(hover, crate::to_color(green), 40.0),
        "hovered {hover:?}"
    );
    let _ = press(&mut window, on);
    assert!(is_open(&window), "a press on the column opens");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(list(&mut window).is_some());
    let _ = press(&mut window, on);
    assert!(!is_open(&window), "a press on the column closes");
    // K250: the text runs to the column, 20 wide and 2 from the edge.
    let padding = combo_box(&r, &all, "", &typed, &picked)?.padding;
    assert_eq!(padding.right, 2.0 + 20.0);
    assert_eq!(
        Some(padding.right),
        look.edit_inset.map(|inset| inset + column_width)
    );
    Ok(())
}

/// On kde-breeze the editable box's arrow takes K160's measured colours
/// from `combo_box.edit_chevron`: #424447 / #dbdbdc at rest, #3daee9 with
/// the pointer on its column, #aaabac / #606263 disabled; and is drawn at
/// rest in the rest colour, the field focused too.
#[test]
fn the_arrow_takes_kde_breezes_measured_colours() -> TestResult {
    let hex = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        crate::to_color(native_theme::Color::from_srgb8(r, g, b, 255))
    };
    for (ctx, rest, hover, disabled) in [
        (ThemeContext::light(), 0x424447, 0x3daee9, 0xaaabac),
        (ThemeContext::dark(), 0xdbdbdc, 0x3daee9, 0x606263),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let look = drop_down_look(&r)?;
        let color = |state| look.edit_arrow.at(state).color;
        assert_eq!(color(WidgetState::NONE), Some(hex(rest)), "at rest");
        assert_eq!(color(WidgetState::HOVER), Some(hex(hover)), "on the column");
        assert_eq!(
            color(WidgetState::DISABLED),
            Some(hex(disabled)),
            "disabled"
        );
    }
    let r = kde();
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let look = drop_down_look(&r)?;
    let column_width = look.column.ok_or("no arrow column")?;
    let ours = crate::widgets::window_scale_ruled(Some(1.0), r.layout.raster_rule, ours);
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let at = field(&window).ok_or("no field")?;
    let column = Rectangle {
        x: at.x + at.width - look.padding.right - column_width,
        y: at.y,
        width: column_width,
        height: at.height,
    };
    let pixels = shot(&mut window);
    let drawn = nearest(&pixels, column, hex(0x424447));
    assert!(
        near(drawn, hex(0x424447), 6.0),
        "focused, at rest {drawn:?}"
    );
    Ok(())
}

/// K160's arrow ink at rest, light, scale 1, Breeze's 1.001 pen as Qt lays
/// it: over the field's #ffffff the pixels at 85 % of #424447 or more span
/// 10 by 5, the full colour (within 3 %) only on the two bottom ones, and
/// the faint fringe round them 12 by 7, centred across the column (K160:
/// 5 columns from each of its sides) and its rows' middle half a pixel
/// below the column's. Where no [`crate::widgets::window_scale`] states the
/// scale, the arrow is the svg's: its ink 8 by 4.
#[test]
fn the_arrows_ink_is_k160s() -> TestResult {
    for stated in [true, false] {
        arrow_ink(stated)?;
    }
    Ok(())
}

/// [`the_arrows_ink_is_k160s`], the scale stated or not.
fn arrow_ink(stated: bool) -> TestResult {
    let r = kde();
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let look = drop_down_look(&r)?;
    let column_width = look.column.ok_or("no arrow column")?;
    let ours = if stated {
        crate::widgets::window_scale_ruled(Some(1.0), r.layout.raster_rule, ours)
    } else {
        ours.into()
    };
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let column = Rectangle {
        x: at.x + at.width - look.padding.right - column_width,
        y: at.y + 1.0,
        width: column_width,
        height: at.height - 2.0,
    };
    let pixels = shot(&mut window);
    let span = |least: f32, [from_x, from_y, to_x, to_y]: [u32; 4]| {
        let mut found: Option<[u32; 4]> = None;
        let mut count = 0;
        for y in from_y..to_y {
            for x in from_x..to_x {
                let Some([red, ..]) = px(&pixels, x as f32, y as f32) else {
                    continue;
                };
                let share = (255.0 - f32::from(red)) / (255.0 - f32::from(0x42_u8));
                if share >= least {
                    count += 1;
                    found = Some(match found {
                        Some([l, t, r, b]) => [l.min(x), t.min(y), r.max(x), b.max(y)],
                        None => [x, y, x, y],
                    });
                }
            }
        }
        found.map(|[l, t, r, b]| ([l, t, r, b], count))
    };
    let whole = [
        column.x as u32,
        column.y as u32,
        (column.x + column.width) as u32,
        (column.y + column.height) as u32,
    ];
    let (strong, full) = (span(0.85, whole), span(0.97, whole));
    let round = strong.map(|([l, t, r, b], _)| [l - 3, t - 3, r + 4, b + 4]);
    let fringe = round.and_then(|round| span(0.02, round));
    let size =
        |found: Option<([u32; 4], u32)>| found.map(|([l, t, r, b], _)| (r - l + 1, b - t + 1));
    if !stated {
        assert_eq!(size(strong), Some((8, 4)), "the svg's");
        return Ok(());
    }
    assert_eq!(size(strong), Some((10, 5)), "strong");
    let [left, top, right, bottom] = strong.ok_or("no ink")?.0;
    let [left, top, right, bottom] = [left, top, right, bottom].map(|v| v as f32);
    let arrows = look.edit_column_in(at, column_width);
    assert_eq!(
        left - arrows.x,
        arrows.x + arrows.width - 1.0 - right,
        "centred across {arrows:?}"
    );
    assert_eq!(
        (top + bottom + 1.0) / 2.0,
        arrows.center_y() + 0.5,
        "the rows' middle in {arrows:?}"
    );
    assert_eq!(size(fringe), Some((12, 7)), "fringe");
    assert_eq!(full.map(|(_, count)| count), Some(2), "full");
    assert_eq!(
        full.map(|([.., bottom], _)| bottom),
        strong.map(|([.., bottom], _)| bottom),
        "the full pixels on the bottom row"
    );
    Ok(())
}

/// The editable box's line is the text field's, its focus mixing the line
/// of that moment without it (K194).
#[test]
fn the_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| {
        patch.input(native_theme::InputRule::new().states(state).field(part))
    });
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    assert_focus_fades_from_the_hovered_line(ours.into(), SIZE, (0, 10), Point::new(80.0, 10.0), ID)
}

/// K203: the editable box's arrow fades both ways in 100 ms with the
/// pointer on its column, and turns round from where it stands.
#[test]
fn the_arrow_fades_with_the_pointer_on_its_column() -> TestResult {
    let r = arrow_theme(
        native_theme::Color::rgb(1.0, 0.0, 0.0),
        native_theme::Color::rgb(0.0, 0.0, 1.0),
    );
    let all = fruit();
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "", &typed, &picked)?;
    let look = drop_down_look(&r)?;
    let column_width = look.column.ok_or("no arrow column")?;
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(ours.into(), SIZE)?;
    let at = t.window.node.bounds();
    let on = Point::new(
        at.x + at.width - look.padding.right - column_width / 2.0,
        at.center_y(),
    );
    let over = mouse::Cursor::Available(on);
    // The darkest pixel of the arrow's column but for the line's, as the
    // green of both colours is 0: its red and blue are the arrow's.
    let arrow = |t: &Timed<'_>| {
        let mut darkest = [u8::MAX; 3];
        for x in (on.x - 5.0) as u32..(on.x + 5.0) as u32 {
            for y in (on.y - 5.0) as u32..(on.y + 5.0) as u32 {
                let p = t.px((x, y));
                if p[1] < darkest[1] {
                    darkest = p;
                }
            }
        }
        darkest
    };
    let red = arrow(t.at(0, none));
    let _ = t.at(100, over);
    let blue = arrow(t.at(200, over));
    assert!(red[0] > 200 && blue[2] > 200, "{red:?} {blue:?}");
    let _ = t.at(300, none);
    assert_between(arrow(t.at(350, none)), blue, red, 0.5, "left");
    let _ = t.at(370, over);
    assert_between(arrow(t.at(390, over)), blue, red, 0.5, "turned round");
    assert_eq!(arrow(t.at(440, over)), blue);
    assert!(!t.redraw);
    Ok(())
}

/// The editable box's arrow has `combo_box.edit_chevron`'s colour of a press
/// on its column while the box has the focus by Tab, held as long as the
/// button is, and not its colour where no key gave the focus. Without the
/// state asked it would keep the hovered arrow's.
#[test]
fn the_arrow_is_drawn_pressed_with_the_focus() -> TestResult {
    let green = native_theme::Color::rgb(0.0, 1.0, 0.0);
    let pressed = ComboBoxRule::new()
        .states(WidgetState::PRESSED | WidgetState::FOCUS_VISIBLE)
        .edit_chevron(IconPatch::new().color(green));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().combo_box(pressed))
        .resolve(&ThemeContext::light());
    let look = drop_down_look(&r)?;
    let column_width = look.column.ok_or("no arrow column")?;
    let all = fruit();
    for by_key in [true, false] {
        let ours = combo_box(&r, &all, "", &Picked::default(), &Picked::default())?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let column = Rectangle {
            x: at.x + at.width - look.padding.right - column_width,
            y: at.y,
            width: column_width,
            height: at.height,
        };
        let position = column.center();
        let on = mouse::Cursor::Available(position);
        let is_green = |window: &mut Window<'_>| {
            let now = Instant::now();
            for at in [now, now + Duration::from_secs(1)] {
                let _ = window.frame(at, on);
            }
            let shot = window.shot_under(1.0, on);
            let green = crate::to_color(green);
            near(nearest(&shot, column, green), green, 60.0)
        };
        if by_key {
            let _ = named(&mut window, key::Named::Tab);
            window.operate_chained(widget::operation::focusable::focus_next::<()>());
            assert!(window.holds_focus(), "precondition");
        }
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        let _ = send(&mut window, moved, on);
        assert!(!is_green(&mut window), "hovered, by a key {by_key}");
        let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = send(&mut window, down, on);
        assert_eq!(is_green(&mut window), by_key, "pressed, by a key {by_key}");
        let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let _ = send(&mut window, up, on);
        assert!(!is_green(&mut window), "let go, by a key {by_key}");
    }
    Ok(())
}

/// The box behind adwaita's arrow goes along the transition
/// `combo_box.edit_arrow_button` states from white to red as the pointer comes
/// to the arrow, and back from where it stands. Without the code it is red
/// at the first frame.
#[test]
fn the_arrows_box_goes_along_its_transition() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::HOVER,
        |patch, states, part| {
            patch.combo_box(ComboBoxRule::new().states(states).edit_arrow_button(part))
        },
    );
    let all = fruit();
    let ours = combo_box(&r, &all, "", &Picked::default(), &Picked::default())?;
    let mut t = Timed::new(ours.into(), SIZE)?;
    let at = t.window.node.bounds();
    let point = ((at.x + at.width - 30.0) as u32, at.center_y() as u32);
    let over = mouse::Cursor::Available(Point::new(at.x + at.width - 18.0, at.center_y()));
    let none = mouse::Cursor::Unavailable;
    let (white, red) = ([255; 3], [255, 0, 0]);
    for (ms, cursor, share) in [
        (0, none, 0.0),
        (1000, over, 0.0),
        (1050, over, 0.5),
        (1200, over, 1.0),
        (2000, none, 1.0),
        (2050, none, 0.5),
        (2200, none, 0.0),
    ] {
        let shown = t.at(ms, cursor).px(point);
        assert_between(shown, white, red, share, &format!("{ms}"));
    }
    assert!(!t.redraw);
    Ok(())
}

/// Without `on_input` the combo box is disabled: nothing opens it.
#[test]
fn disabled() -> TestResult {
    let r = kde();
    let all = fruit();
    let picked = Picked::default();
    let ours = ComboBox::new(&r, &all, "", {
        let picked = Rc::clone(&picked);
        move |option: String| picked.borrow_mut().push(option)
    })?
    .id(ID);
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(
        &mut window,
        Point::new(at.x + at.width - 5.0, at.center_y()),
    );
    assert!(!is_open(&window));
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    let _ = send(&mut window, down, mouse::Cursor::Unavailable);
    assert!(!is_open(&window));
    // Nor does a press on its text give it the focus.
    let _ = press(&mut window, Point::new(at.x + 10.0, at.center_y()));
    assert!(!window.holds_focus());
    Ok(())
}

/// K250: kde-breeze's editable arrow is centred `combo_box.edit_arrow_inset`
/// and half `arrow_area_width` from the field's trailing edge, 12 where a
/// plain one's is 11, in both directions: its column lies there and its
/// inked pixels are centred within half a pixel of it, right to left only
/// where the face is static Noto Sans Regular.
#[test]
fn the_editable_arrow_is_its_inset_from_the_trailing_edge() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let inset = r.combo_box.edit_arrow_inset.ok_or("no inset")?;
        let width = r.combo_box.arrow_area_width.ok_or("no column")?;
        let want = inset + width / 2.0;
        assert_eq!(want, 12.0, "K250");
        let (typed, picked) = (Picked::default(), Picked::default());
        let options = fruit();
        let combo = combo_box(&r, &options, "", &typed, &picked)?;
        let mut window = Window::new(framed(combo, None), SIZE)?;
        let area = field(&window).ok_or("no field")?;
        let rtl = direction == Direction::Rtl;
        let look = drop_down_look(&r)?;
        let size = look.text_size.ok_or("no text size")?;
        let column = look.edit_column_in(area, size);
        let centre = if rtl {
            column.center_x() - area.x
        } else {
            area.x + area.width - column.center_x()
        };
        assert_eq!(
            centre, want,
            "{direction:?}: the column {column:?} in {area:?}"
        );
        // Right to left the placeholder's first glyph stands at the
        // column's edge: Noto Sans's "T" inks nothing left of its pen, where
        // a face whose "T" reaches left of it (DejaVu Sans's, -6 of 2048)
        // inks the column's last pixel.
        if rtl && let Some(reason) = not_static_noto_sans()? {
            println!("skipped: {direction:?}, the arrow's pixels: {reason}");
            continue;
        }
        let pixels = shot(&mut window);
        let ground = px(&pixels, area.center_x(), area.center_y());
        let inked = |x: u32| {
            (6..area.height as u32 - 6)
                .any(|y| px(&pixels, area.x + x as f32, area.y + y as f32) != ground)
        };
        // The arrow alone lies in its column, 2 to 22 from the trailing
        // edge: the text runs to it, not into it.
        let from_edge = |x: u32| if rtl { x } else { area.width as u32 - 1 - x };
        let ink: Vec<u32> = (0..area.width as u32)
            .filter(|&x| (2..22).contains(&from_edge(x)) && inked(x))
            .map(from_edge)
            .collect();
        let (Some(near_edge), Some(far)) = (ink.iter().min(), ink.iter().max()) else {
            return Err(format!("{direction:?}: no arrow").into());
        };
        let drawn = (*near_edge + *far + 1) as f32 / 2.0;
        assert!(
            (drawn - want).abs() <= 0.5,
            "{direction:?}: the arrow's pixels {near_edge} to {far} from the edge"
        );
    }
    Ok(())
}

/// K254: a kde-breeze editable combo box is `combo_box.edit_height` high,
/// as Qt's at 7 to 14 pt, where its text field is max(font height, 14) + 14
/// (K253: 28 at 7 pt, 33 at 10.5).
#[test]
fn an_editable_combo_box_is_as_high_as_k254_from_7_to_14_pt() -> TestResult {
    use crate::widgets::drop_down::tests::{K254, kde_at_points};
    let mut wrong = Vec::new();
    for (points, height) in K254 {
        let r = kde_at_points(points);
        let (typed, picked) = (Picked::default(), Picked::default());
        let options = fruit();
        let combo = combo_box(&r, &options, "Apple", &typed, &picked)?;
        let window = Window::new(framed(combo, None), SIZE)?;
        let found = field(&window).ok_or("no field")?.height;
        if found != height {
            wrong.push(format!("{points} pt: {found}, not {height}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A stated `combo_box.edit_height` that leaves inside the field's padding
/// no room, or less than the text's own line, is reported, not drawn; one
/// that leaves the line exactly is drawn.
#[test]
fn an_edit_height_inside_the_padding_is_unmapped() -> TestResult {
    let r = kde();
    let line = crate::widgets::text_field::theme_text_line(&r).ok_or("no text line")?;
    let padding = crate::input_padding(&r)?;
    let around = padding.top + padding.bottom;
    let options = fruit();
    for (height, drawn) in [
        (4.0, false),
        (around + line - 1.0, false),
        (around + line, true),
    ] {
        let mut r = r.clone();
        r.combo_box.edit_height = Some(height);
        let made = ComboBox::<String, (), iced::Renderer>::new(&r, &options, "", |_| ());
        if drawn {
            assert!(made.is_ok(), "{height}: {:?}", made.err());
        } else {
            assert!(
                matches!(made, Err(crate::Unmapped("combo_box.edit_height"))),
                "{height}: {:?}",
                made.err()
            );
        }
    }
    Ok(())
}
