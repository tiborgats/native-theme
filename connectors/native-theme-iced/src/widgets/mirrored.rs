//! From right to left every widget is its left-to-right self mirrored, each
//! part as far from the other edge (kde fact K246): the same picture turned
//! round, where its texts and icons are symmetric.

use iced_core::{Rectangle, keyboard, svg};
use native_theme::{Direction, Preset, ResolvedTheme, ThemeContext, WidgetState};

use super::drop_down::tests::{SIZE, field, framed, key_event, list, press, send_told, shot};
use super::text_field::tests::{El, Swatch, TestResult, Window};
use super::{
    Button, ButtonKind, Checkbox, Checked, Column, ComboBox, DropDown, Icon, List, ListRow,
    ProgressBar, Radio, Segmented, SideBar, Slider, Sort, TabBar, Table, TextField, TextLine,
    TickSide, group_box,
};

type Built = Result<El<'static>, Box<dyn std::error::Error>>;
/// A widget's name and how it is built in a theme.
type Case = (&'static str, fn(&ResolvedTheme) -> Built);

/// Texts whose letters are symmetric.
const WORDS: &[&str] = &["ooo", "oooooo"];

const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="1" y="1" width="14" height="14"/></svg>"#;

pub(crate) fn square() -> Icon {
    Icon::in_text_color(svg::Handle::from_memory(SQUARE.as_bytes()))
}

pub(crate) fn theme(preset: Preset, direction: Direction) -> ResolvedTheme {
    let context = ThemeContext::light().with_direction(direction);
    native_theme::Theme::preset(preset).resolve(&context)
}

fn block() -> El<'static> {
    El::new(Swatch(14.0))
}

/// `count` rows, with icons where the theme states their size.
fn rows(r: &ResolvedTheme, count: usize) -> Vec<ListRow<'static, (), iced::Renderer>> {
    (0..count)
        .map(|_| match r.list.icon_size {
            Some(_) => ListRow::new(block()).icon(square()),
            None => ListRow::new(block()),
        })
        .collect()
}

/// How many pixels of `a` inside `area` have no like one, within `near` steps a
/// channel, at the mirrored place of `b` (the same place where not
/// `mirrored`) or one pixel beside it, and of `b` in `a`. Both are
/// `width` pixels wide and drawn at scale 1.
pub(crate) fn differing(
    (a, b): (&[u8], &[u8]),
    width: usize,
    area: Rectangle,
    (mirrored, near): (bool, u8),
) -> usize {
    let pixel = |shot: &[u8], x: i64, y: i64| -> Option<[u8; 3]> {
        let at = (usize::try_from(y).ok()? * width + usize::try_from(x).ok()?) * 4;
        let rgb = shot.get(at..at + 3)?;
        Some([rgb[0], rgb[1], rgb[2]])
    };
    let (left, right) = (area.x as i64, (area.x + area.width) as i64);
    let (top, bottom) = (area.y as i64, (area.y + area.height) as i64);
    let alike = |one: [u8; 3], other: [u8; 3]| {
        let mut steps = one.iter().zip(other).map(|(a, b)| a.abs_diff(b));
        steps.all(|steps| steps <= near)
    };
    let missing = |from: &[u8], to: &[u8]| {
        (top..bottom)
            .flat_map(|y| (left..right).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let at = if mirrored { left + right - 1 - x } else { x };
                !pixel(from, x, y).is_some_and(|one| {
                    (at - 1..=at + 1)
                        .any(|at| pixel(to, at, y).is_some_and(|other| alike(one, other)))
                })
            })
            .count()
    };
    missing(a, b) + missing(b, a)
}

/// Frames of a widget, and where it lies in them.
type Drawn<Frames> = Result<(Frames, Rectangle), Box<dyn std::error::Error>>;

/// `build`'s widget drawn in both directions, and its bounds, which are the
/// same in both.
fn drawn(preset: Preset, build: fn(&ResolvedTheme) -> Built, open: bool) -> Drawn<[Vec<u8>; 2]> {
    let one = |direction: Direction| -> Drawn<Vec<u8>> {
        let r = theme(preset, direction);
        let mut window = Window::new(framed(build(&r)?, None), SIZE)?;
        let mut area = field(&window).ok_or("no widget")?;
        if open {
            let _ = press(&mut window, area.center());
            (area, _) = list(&mut window).ok_or("no list")?;
        }
        Ok((shot(&mut window), area))
    };
    let (ltr, area) = one(Direction::Ltr)?;
    let (rtl, other) = one(Direction::Rtl)?;
    if area == other {
        Ok(([ltr, rtl], area))
    } else {
        Err(format!("{area:?} from left to right, {other:?} from right to left").into())
    }
}

const MIRRORED: &[Case] = &[
    ("check box", |r| {
        Ok(Checkbox::new(r, block(), Checked::Off)?.into())
    }),
    ("radio button", |r| Ok(Radio::new(r, block(), true)?.into())),
    ("switch off", |r| Ok(crate::switch(r, false, Some(()))?)),
    ("switch on", |r| Ok(crate::switch(r, true, Some(()))?)),
    ("slider", |r| {
        let slider = Slider::new(r, 0.0..=100.0, 25.0, |_: f32| ())?;
        Ok(slider
            .ticks([0.0, 20.0, 50.0, 90.0], TickSide::Below)
            .into())
    }),
    ("progress bar", |r| {
        Ok(ProgressBar::new(r, Some(0.25))?.into())
    }),
    ("drop-down", |r| {
        let drop_down = DropDown::new(r, WORDS, WORDS.first(), |_| ())?;
        Ok(drop_down.width(200.0).into())
    }),
    ("tabs", |r| {
        let labels = (0..3).map(|_| block()).collect();
        Ok(TabBar::new(r, labels, 0, |_| ())?.into())
    }),
    ("segments", |r| {
        let labels = (0..3).map(|_| block()).collect();
        Ok(Segmented::new(r, labels, 0, |_| ())?.into())
    }),
    ("list", |r| {
        let list = List::new(r, rows(r, 20), Some(1), |_| ())?;
        Ok(list.height(150.0).into())
    }),
    ("side bar", |r| {
        Ok(SideBar::new(r, rows(r, 4), 1, |_| ())?.width(200.0).into())
    }),
    ("table", |r| {
        let columns = vec![
            Column::new(block())
                .width(100.0)
                .sort(Some(Sort::Ascending)),
            Column::new(block()).width(150.0),
        ];
        let rows = (0..20).map(|_| vec![block(), block()]).collect();
        let table = Table::new(r, columns, rows, Some(1), |_| ())?;
        Ok(table.height(150.0).into())
    }),
    ("group box", |r| {
        let title = WORDS.first().copied();
        Ok(group_box(r, WidgetState::NONE, title, block())?)
    }),
    ("button with an icon", |r| {
        // A label wider than the icon, so that their order shows.
        let label = El::new(Swatch(30.0));
        let button = Button::new(r, ButtonKind::Plain, label)?.icon(square());
        Ok(button.on_press_maybe(Some(())).into())
    }),
    ("expander header", |r| {
        let arrow = super::expander_arrow(r, false, false)?;
        let header = Button::expander_header(r, crate::styles::expander(r)?, arrow, block(), 6.0)?;
        let header: El<'static> = header.on_press_maybe(Some(())).into();
        Ok(iced_widget::container(header)
            .width(200.0)
            .height(30.0)
            .into())
    }),
];

/// Every widget of the table (a drop-down's open list besides) is mirrored,
/// and none is drawn the same in both directions, which the comparison
/// would have to see.
#[test]
fn every_widget_is_mirrored() -> TestResult {
    let mut wrong = Vec::new();
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        for &(name, build) in MIRRORED {
            for open in [false, true] {
                // iced_aw draws the box of a theme that states none.
                let toolkit = name == "group box" && preset == Preset::Adwaita;
                if toolkit || (open && name != "drop-down") {
                    continue;
                }
                let ([ltr, rtl], area) = drawn(preset, build, open)
                    .map_err(|error| format!("{preset:?}, {name}: {error}"))?;
                let width = SIZE.width as usize;
                // A letter's edges fall elsewhere on the pixels where it
                // stands at another part of one; adwaita's sort arrow is one.
                let texts = matches!(name, "drop-down" | "group box")
                    || (name == "table" && preset == Preset::Adwaita);
                let near = if texts { 40 } else { 16 };
                let turned = differing((&ltr, &rtl), width, area, (true, near));
                let same = differing((&ltr, &rtl), width, area, (false, near));
                let edges = if name == "drop-down" { same / 4 } else { 8 };
                // A centred title's box is its own mirror.
                if turned > edges || (same <= 8 && name != "group box") {
                    wrong.push(format!(
                        "{preset:?}, {name}, open {open}: {turned} pixels off the mirror, {same} changed"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A text a user edits stays at the left from right to left, as Qt's does
/// unless the text itself is right-to-left: a text field is drawn as from
/// left to right, and a combo box's text starts right after its arrow's
/// column. Under Breeze that column is 20 wide and ends 2 inside the
/// editable box's edge (K250), so the text's box starts 22 from the left
/// edge and its ink 23 (K246: "L 23, right of the arrow"), within the 1
/// its letters' edges may differ by.
#[test]
fn an_edited_text_stays_at_the_left() -> TestResult {
    for text in ["ooo", ""] {
        let one = |direction| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
            let r = theme(Preset::KdeBreeze, direction);
            let field = TextField::new(&r, "oo", text)?
                .on_input(|_| ())
                .width(200.0);
            let mut window = Window::new(framed(field, None), SIZE)?;
            Ok(shot(&mut window))
        };
        assert!(one(Direction::Ltr)? == one(Direction::Rtl)?, "{text:?}");
    }
    let r = theme(Preset::KdeBreeze, Direction::Rtl);
    let combo: ComboBox<'_, _, (), iced::Renderer> =
        ComboBox::new(&r, WORDS, "ooo", |_| ())?.on_input(|_| ());
    let look = super::drop_down::drop_down_look(&r)?;
    let mut window = Window::new(framed(combo.width(200.0), None), SIZE)?;
    let area = field(&window).ok_or("no field")?;
    let at = look.edit_column_in(area, 13.0);
    assert_eq!(Some(at.x - area.x), look.edit_inset, "the arrow's column");
    let pixels = shot(&mut window);
    let ground = super::drop_down::tests::px(&pixels, area.center_x() + 40.0, area.center_y());
    let inked = |x: u32| {
        (6..area.height as u32 - 6).any(|y| {
            let got = super::drop_down::tests::px(&pixels, area.x + x as f32, area.y + y as f32);
            got != ground
        })
    };
    // K250: the column 20 wide, 2 from the edge; K246: the text's ink L 23.
    let text_from = 2 + 20;
    let ink_from = 23;
    assert!((2..text_from).any(inked), "no arrow at the left");
    let first = (text_from..area.width as u32 - 4).find(|&x| inked(x));
    let first = first.ok_or("no text")?;
    assert!(
        first.abs_diff(ink_from) <= 1,
        "the text's ink starts at {first}, K246's at {ink_from}"
    );
    Ok(())
}

/// From right to left a drop-down's text and arrow stand each as far from
/// the other edge: the arrow to the pixel, the text's outer edge within one
/// (its letters' edges fall on other shares of a pixel).
#[test]
fn a_drop_downs_text_and_arrow_are_mirrored() -> TestResult {
    // The inked runs of columns inside the field's line, `(first, last)`
    // from the field's left edge, a gap of at least 4 ending a run.
    type Runs = Result<(Vec<(u32, u32)>, u32), Box<dyn std::error::Error>>;
    let runs = |direction| -> Runs {
        let r = theme(Preset::KdeBreeze, direction);
        let drop_down = DropDown::new(&r, WORDS, WORDS.first(), |_| ())?.width(200.0);
        let mut window = Window::new(framed(drop_down, None), SIZE)?;
        let area = field(&window).ok_or("no field")?;
        let pixels = shot(&mut window);
        let at = |x: u32, y: u32| {
            super::drop_down::tests::px(&pixels, area.x + x as f32, area.y + y as f32)
        };
        let ground = at(area.width as u32 / 2, area.height as u32 / 2);
        let inked = |x: u32| (6..area.height as u32 - 6).any(|y| at(x, y) != ground);
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for x in (3..area.width as u32 - 3).filter(|&x| inked(x)) {
            match runs.last_mut() {
                Some((_, last)) if x < *last + 4 => *last = x,
                _ => runs.push((x, x)),
            }
        }
        Ok((runs, area.width as u32 - 1))
    };
    let (ltr, edge) = runs(Direction::Ltr)?;
    let (rtl, _) = runs(Direction::Rtl)?;
    let (Some(&text), Some(&arrow)) = (ltr.first(), ltr.last()) else {
        return Err(format!("no text and arrow from left to right: {ltr:?}").into());
    };
    let (Some(&turned_arrow), Some(&turned_text)) = (rtl.first(), rtl.last()) else {
        return Err(format!("no text and arrow from right to left: {rtl:?}").into());
    };
    assert!(ltr.len() >= 2 && rtl.len() >= 2, "{ltr:?}, {rtl:?}");
    assert_eq!(
        turned_arrow,
        (edge - arrow.1, edge - arrow.0),
        "the arrow: {ltr:?}, {rtl:?}"
    );
    assert!(
        (edge - text.0).abs_diff(turned_text.1) <= 1,
        "the text: {ltr:?}, {rtl:?}"
    );
    Ok(())
}

/// From right to left a slider's Right key lowers and Left raises, on a
/// vertical slider too; Up and Down do as ever (kde-breeze's `QSlider`,
/// K246, K918).
#[test]
fn a_slider_s_side_keys_follow_its_direction() -> TestResult {
    use keyboard::key::Named;
    use std::cell::Cell;
    use std::rc::Rc;
    for (direction, vertical, named, want) in [
        (Direction::Ltr, false, Named::ArrowRight, 51.0),
        (Direction::Ltr, false, Named::ArrowLeft, 49.0),
        (Direction::Rtl, false, Named::ArrowRight, 49.0),
        (Direction::Rtl, false, Named::ArrowLeft, 51.0),
        (Direction::Rtl, false, Named::ArrowUp, 51.0),
        (Direction::Rtl, false, Named::ArrowDown, 49.0),
        (Direction::Rtl, false, Named::Home, 0.0),
        (Direction::Rtl, false, Named::End, 100.0),
        (Direction::Rtl, true, Named::ArrowRight, 49.0),
        (Direction::Rtl, true, Named::ArrowLeft, 51.0),
    ] {
        let r = theme(Preset::KdeBreeze, direction);
        let sent = Rc::new(Cell::new(None));
        let told = Rc::clone(&sent);
        let mut slider = Slider::new(&r, 0.0..=100.0, 50.0, move |value: f32| {
            told.set(Some(value))
        })?
        .id("slider");
        if vertical {
            slider = slider.vertical();
        }
        let mut window = Window::new(framed(slider, None), SIZE)?;
        window.focus("slider");
        let key = key_event(keyboard::Key::Named(named), None, false);
        let _ = send_told(&mut window, key, iced_core::mouse::Cursor::Unavailable);
        assert_eq!(sent.get(), Some(want), "{direction:?} {vertical} {named:?}");
    }
    Ok(())
}

/// A left press on the groove near a right-to-left slider's left end
/// raises the value by a page step, Qt's 10 where the application sets
/// none (K246, K920), and a middle press there,
/// which puts the handle under the pointer, asks for a high value.
#[test]
fn a_press_on_a_mirrored_slider_counts_from_the_right() -> TestResult {
    use std::cell::Cell;
    use std::rc::Rc;
    let r = theme(Preset::KdeBreeze, Direction::Rtl);
    let sent = Rc::new(Cell::new(None));
    let told = Rc::clone(&sent);
    let made = || {
        let told = Rc::clone(&told);
        Slider::new(&r, 0.0..=100.0, 50.0, move |value: f32| {
            told.set(Some(value))
        })
    };
    let mut window = Window::new(framed(made()?, None), SIZE)?;
    let area = field(&window).ok_or("no slider")?;
    let at = iced_core::Point::new(area.x + 1.0, area.center_y());
    let _ = press(&mut window, at);
    assert_eq!(sent.get(), Some(60.0));
    let mut window = Window::new(framed(made()?, None), SIZE)?;
    let middle = iced_core::Event::Mouse(iced_core::mouse::Event::ButtonPressed(
        iced_core::mouse::Button::Middle,
    ));
    let _ = window.event(middle, iced_core::mouse::Cursor::Available(at));
    assert_eq!(sent.get(), Some(100.0));
    Ok(())
}

/// A line of text keeps its letters' order and is as wide in both
/// directions: the widget that holds it places it.
#[test]
fn a_text_line_is_not_turned() -> TestResult {
    let one = |direction| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let r = theme(Preset::KdeBreeze, direction);
        let label = r.button.label(WidgetState::NONE);
        let mut window = Window::new(framed(TextLine::new(&r, &label, "Lab"), None), SIZE)?;
        Ok(shot(&mut window))
    };
    assert!(one(Direction::Ltr)? == one(Direction::Rtl)?);
    Ok(())
}
