use iced_core::time::Instant;
use iced_core::{Padding, widget};
use native_theme::{Preset, ThemeContext, WidgetState};

use super::*;
use crate::widgets::baseline::tests::{FIRA, Metrics, SCALES, baseline_row, theme};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::{Button, ButtonKind, Icon, TabBar, window_scale};

/// `content` in [`FIRA`] in a `style` of `r`.
fn line<'a>(r: &ResolvedTheme, style: &TextStyle, content: &'a str) -> TextLine<'a> {
    TextLine {
        font: Some(FIRA),
        ..TextLine::new(r, style, content)
    }
}

/// An "H" in [`FIRA`] as a title of [`theme`]'s `r`.
pub(crate) fn title(r: &ResolvedTheme) -> TextLine<'static> {
    line(r, &r.combo_box.label(WidgetState::NONE), "H")
}

/// `element` 10 from the top left corner of a window that draws it at
/// `scale`.
fn window(element: El<'_>, scale: f32) -> Result<Window<'_>, String> {
    let padded = iced_widget::container(element).padding(10.0);
    Window::new(window_scale(Some(scale), padded), Size::new(120.0, 100.0))
}

/// Every text of `window` as an operation reads it, with its bounds.
pub(crate) fn texts(window: &mut Window<'_>) -> Vec<(String, Rectangle)> {
    struct Read(Vec<(String, Rectangle)>);
    impl Operation for Read {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn text(&mut self, _id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
            self.0.push((text.to_owned(), bounds));
        }
    }
    let mut read = Read(Vec::new());
    window.operate(&mut read);
    read.0
}

/// The row Qt rounds a baseline `centre` below `middle` to at `scale`
/// (K188).
fn qt_row(scale: f32, middle: f32, centre: f32) -> Option<u32> {
    Some((scale * (middle + centre) + 0.5).floor() as u32)
}

/// A title's baseline falls on the row Qt rounds it to in its line's box
/// (K188), also where the baseline's place in the line is half a device
/// pixel, which the renderer rounds up: 46.75 in a line of 60 at scale 2.
#[test]
fn a_title_stands_on_qt_s_row() -> TestResult {
    for (size, scale) in [(12.0_f32, 1.0), (14.0, 1.0), (18.0, 1.0), (50.0, 2.0)] {
        let r = theme(size);
        let face = Metrics::of(size);
        let mut window = window(title(&r).into(), scale)?;
        let shot = window.shot(scale);
        let around = Rectangle::with_size(window.size);
        assert_eq!(
            baseline_row(&window, &shot, scale, around),
            qt_row(scale, 10.0 + face.line / 2.0, face.centre),
            "{size} px at {scale}"
        );
    }
    Ok(())
}

/// The label an application puts in a button and in a tab stands on the row
/// Qt puts it on in the box of either (K188) at 9, 10 and 13.5 pt and every
/// scale, beside a button's icon too, which stands in the button's middle.
#[test]
fn a_button_s_and_a_tab_s_label_stand_on_qt_s_row() -> TestResult {
    const SQUARE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#ff0000"/></svg>"##;
    for size in [12.0_f32, 13.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        for scale in SCALES {
            for (in_tab, with_icon) in [(false, false), (false, true), (true, false)] {
                let element: El<'_> = if in_tab {
                    let label = line(&r, &r.tab.label(WidgetState::NONE), "H").into();
                    TabBar::new(&r, vec![label], 0, |_| ())?
                        .width(Length::Shrink)
                        .into()
                } else {
                    let label = line(&r, &r.button.label(WidgetState::NONE), "H");
                    let mut button = Button::new(&r, ButtonKind::Plain, label)?;
                    if with_icon {
                        let handle = iced_core::svg::Handle::from_memory(SQUARE);
                        button = button.icon(Icon::in_own_colors(handle));
                    }
                    button.on_press_maybe(Some(())).into()
                };
                let mut window = window(element, scale)?;
                let root = Layout::new(&window.node);
                let own = root.children().next().ok_or("no widget")?;
                let control = if in_tab {
                    own.children().next().ok_or("no tab")?.bounds()
                } else {
                    own.bounds()
                };
                if with_icon {
                    let mut leaf = own;
                    while let Some(child) = leaf.children().next() {
                        leaf = child;
                    }
                    let icon = leaf.bounds();
                    assert_eq!(icon.size(), Size::new(16.0, 16.0));
                    assert!(
                        (icon.center_y() - control.center_y()).abs() <= 0.5,
                        "{size} px: {icon:?} in {control:?}"
                    );
                }
                let [(_, label)] = texts(&mut window)[..] else {
                    return Err("not one label".into());
                };
                let shot = window.shot(scale);
                assert_eq!(
                    baseline_row(&window, &shot, scale, label.expand(1.0)),
                    qt_row(scale, control.center_y(), face.centre),
                    "{size} px at {scale}, in a tab: {in_tab}, beside an icon: {with_icon}"
                );
            }
        }
    }
    Ok(())
}

/// Where the theme states no `centre_baseline` the line is iced's `text`
/// pixel by pixel.
#[test]
fn a_line_with_no_stated_baseline_is_iced_s_text() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let style = r.button.label(WidgetState::NONE);
    assert_eq!(style.centre_baseline, None, "adwaita states one now");
    let size = text_size(&style).ok_or("no size")?;
    for scale in SCALES {
        let own = line(&r, &style, "Hamburg");
        let iced = iced_widget::text("Hamburg")
            .font(FIRA)
            .size(size)
            .line_height(own.line);
        let mut shots = Vec::new();
        for label in [El::from(own), El::from(iced)] {
            let button = Button::new(&r, ButtonKind::Plain, label)?.on_press_maybe(Some(()));
            let mut window = window(button.into(), scale)?;
            // iced's button is drawn disabled before its first frame.
            let _ = window.redraw_at(Instant::now());
            shots.push(window.shot(scale));
        }
        let [own, iced] = shots.as_slice() else {
            return Err("two shots".into());
        };
        assert!(own == iced, "another picture at {scale}");
        assert!(own.iter().any(|c| *c < 128), "no text at {scale}");
    }
    Ok(())
}

/// The line is drawn in the colour round it, or in its own where it is
/// given one.
#[test]
fn a_line_takes_the_colour_round_it_unless_given_one() -> TestResult {
    let r = kde();
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    for (color, reddest) in [(None, 0), (Some(red), 255)] {
        let own = title(&r).color_maybe(color);
        let mut window = window(own.into(), 4.0)?;
        let shot = window.shot(4.0);
        // Inside a stem of the "H".
        let inked = shot
            .chunks(4)
            .find(|pixel| matches!(pixel, [_, 0, 0, _]))
            .ok_or("no ink")?;
        assert_eq!(inked.first(), Some(&reddest));
    }
    Ok(())
}

/// A line wider than its room ends in "…", an operation still reads its
/// whole text, and one whose room is its width but for a rounding error is
/// whole.
#[test]
fn a_line_is_shortened_to_its_room() -> TestResult {
    const CONTENT: &str = "Hamburgefonstiv";
    let r = kde();
    let own = || line(&r, &r.button.label(WidgetState::NONE), CONTENT);
    let whole = {
        let window = window(own().into(), 1.0)?;
        own().size_of(CONTENT, &window.renderer)
    };
    let near = f32::from_bits(whole.width.to_bits() - 1);
    for (room, is_short) in [
        (whole.width, false),
        (near, false),
        (whole.width / 2.0, true),
    ] {
        let boxed = iced_widget::container(Element::from(own())).max_width(room);
        let mut window = window(boxed.into(), 1.0)?;
        let [(text, bounds)] = &texts(&mut window)[..] else {
            return Err("not one text".into());
        };
        assert_eq!(text, CONTENT);
        assert!(bounds.width <= room);
        let mut alone = El::from(own());
        let mut tree = Tree::new(&alone);
        let limits = layout::Limits::new(Size::ZERO, Size::new(room, 100.0));
        let _ = alone
            .as_widget_mut()
            .layout(&mut tree, &window.renderer, &limits);
        let label = state_of::<Label<<iced::Renderer as text::Renderer>::Paragraph>>(&tree)
            .ok_or("no label")?;
        assert_eq!(label.shown().ends_with('…'), is_short, "in {room}");
        assert_eq!(label.shown() == CONTENT, !is_short, "in {room}");
    }
    Ok(())
}

/// Each line of a text of several, broken by itself or by its room, stands
/// on the row Qt puts it on, its top at every part of a device pixel, the
/// lines `line_gap` apart, or as much over each other (design run 15, Q3).
#[test]
fn each_line_of_several_stands_on_qt_s_row() -> TestResult {
    for size in [12.0_f32, 13.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        for scale in SCALES {
            for top in [10.0_f32, 11.0, 12.0, 13.0] {
                for (gap, content, room) in [
                    (None, "H\nH\nH", 60.0),
                    (None, "H H H", size),
                    (Some(0.0), "H\nH\nH", 60.0),
                    (Some(3.0), "H\nH\nH", 60.0),
                    (Some(3.0), "H H H", size),
                    (Some(-1.0), "H\nH\nH", 60.0),
                ] {
                    let mut style = r.combo_box.label(WidgetState::NONE);
                    style.line_gap = gap;
                    let pitch = face.line + gap.unwrap_or_default();
                    let lines = TextLines(line(&r, &style, content));
                    let padded = iced_widget::container(Element::from(lines))
                        .max_width(room + 4.0)
                        .padding(Padding::new(2.0).top(top));
                    let element = window_scale(Some(scale), padded);
                    let mut window = Window::new(element, Size::new(80.0, 90.0))?;
                    let at = format!("{content:?}, {gap:?}, {size} px from {top} at {scale}");
                    let [(_, whole)] = texts(&mut window)[..] else {
                        return Err("not one text".into());
                    };
                    assert_eq!(
                        (whole.y, whole.height),
                        (top, pitch + pitch + face.line),
                        "{at}"
                    );
                    let shot = window.shot(scale);
                    for i in [0.0_f32, 1.0, 2.0] {
                        let own = Rectangle::new(
                            Point::new(1.0, top + i * pitch),
                            Size::new(60.0, face.line),
                        );
                        assert_eq!(
                            baseline_row(&window, &shot, scale, own),
                            qt_row(scale, own.center_y(), face.centre),
                            "line {i} of {at}"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// Each line of a label its own line breaks part stands on the row Qt puts
/// it on, the lines `line_gap` apart, or as much over each other, and the
/// whole centred where the label's box is higher than its lines (K175, a
/// `QPushButton` of two lines: design run 15, Q3).
#[test]
fn each_line_of_a_label_of_several_stands_on_qt_s_row() -> TestResult {
    for size in [12.0_f32, 13.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        for scale in SCALES {
            for top in [10.0_f32, 11.0, 12.0, 13.0] {
                for (gap, extra) in [
                    (None, 0.0),
                    (Some(0.0), 0.0),
                    (Some(3.0), 0.0),
                    (Some(-1.0), 0.0),
                    (Some(3.0), 7.0),
                ] {
                    let mut style = r.combo_box.label(WidgetState::NONE);
                    style.line_gap = gap;
                    let pitch = face.line + gap.unwrap_or_default();
                    let lines = pitch + pitch + face.line;
                    let boxed = iced_widget::container(Element::from(line(&r, &style, "H\nH\nH")))
                        .center_y(lines + extra);
                    let padded = iced_widget::container(boxed).padding(Padding::new(2.0).top(top));
                    let element = window_scale(Some(scale), padded);
                    let mut window = Window::new(element, Size::new(80.0, 120.0))?;
                    let at = format!("{gap:?}, {size} px from {top} in {extra} more at {scale}");
                    let [(_, whole)] = texts(&mut window)[..] else {
                        return Err("not one text".into());
                    };
                    assert_eq!(whole.height, lines, "{at}");
                    let first = top + extra / 2.0;
                    let shot = window.shot(scale);
                    for i in [0.0_f32, 1.0, 2.0] {
                        let own = Rectangle::new(
                            Point::new(1.0, first + i * pitch),
                            Size::new(60.0, face.line),
                        );
                        assert_eq!(
                            baseline_row(&window, &shot, scale, own),
                            qt_row(scale, own.center_y(), face.centre),
                            "line {i} of {at}"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// A gap changes nothing on one line, nor where it is no number or would
/// leave the lines no height, in a tooltip's text and in a label alike.
#[test]
fn a_gap_parts_lines_alone() -> TestResult {
    let r = kde();
    let style = r.tooltip.text.clone();
    let stated = crate::stated_line(&style).ok_or("no line")?;
    for (content, gap, height) in [
        ("H", Some(3.0), stated),
        ("H\nH", Some(3.0), stated + 3.0 + stated),
        ("H\nH", Some(-stated), stated + stated),
        ("H\nH", Some(f32::NAN), stated + stated),
    ] {
        let mut style = style.clone();
        style.line_gap = gap;
        for (kind, element) in [
            ("tooltip", El::from(TextLines(line(&r, &style, content)))),
            ("label", El::from(line(&r, &style, content))),
        ] {
            let mut window = window(element, 1.0)?;
            let [(_, whole)] = texts(&mut window)[..] else {
                return Err("not one text".into());
            };
            assert_eq!(whole.height, height, "{kind}: {content:?}, {gap:?}");
        }
        let alone = line(&r, &style, content);
        let window = window(line(&r, &style, content).into(), 1.0)?;
        assert_eq!(
            alone.whole_size(&window.renderer).height,
            height,
            "measured: {content:?}, {gap:?}"
        );
    }
    Ok(())
}
