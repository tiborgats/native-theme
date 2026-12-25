use iced::Font;
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
use iced_core::{Length, Padding, Pixels, Rectangle, Size, text};
use native_theme::{
    ButtonRule, ComboBoxRule, FontSize, InputPatch, InputRule, OsFont, Preset, ResolvedTheme,
    SystemOverrides, TabRule, TextPatch, ThemeContext, ThemePatch, TooltipPatch, WidgetPatchMap,
};

use super::*;
use crate::scale::{with_scale, with_scrolled};
use crate::widgets::drop_down::tests::{SIZE, field, frame, framed, list, press};
use crate::widgets::text_field::tests::{El, TestResult, Window};
use crate::widgets::text_line::tests::title;
use crate::widgets::{ComboBox, DropDown, Scroll, TextField, scroll, window_scale};

/// iced's own face, which iced_test brings (`iced_graphics`'
/// `fonts/FiraSans-Regular.ttf`), so a test draws the same text everywhere.
pub(crate) const FIRA: Font = Font::with_name("Fira Sans");

/// The scales a window is drawn at here.
pub(crate) const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// What Qt takes of [`FIRA`] at a size (kde-more.md K173, K240).
pub(crate) struct Metrics {
    /// The ascent, cut to 1/64.
    ascent: f32,
    /// The text line's height, a whole number.
    pub(crate) line: f32,
    /// The height of the box a field's text stands in.
    text_box: f32,
    /// How far below a centre the text's baseline lies.
    pub(crate) centre: f32,
}

impl Metrics {
    /// The face's `hhea` table gives 935 and -265 of 1000.
    pub(crate) fn of(size: f32) -> Self {
        let cut = |units: f32| (units * size / 1000.0 * 64.0).trunc() / 64.0;
        let (ascent, descent) = (cut(935.0), cut(265.0));
        Self {
            ascent,
            line: (ascent + descent).ceil(),
            text_box: (ascent.round() + descent.round()).max((ascent + descent).round()),
            centre: (ascent - descent) / 2.0,
        }
    }

    /// The text style of this size, its baseline `centre`.
    fn text(&self, size: f32, centre: f32) -> TextPatch {
        TextPatch::new()
            .size_px(size)
            .line_height(self.line)
            .centre_baseline(centre)
    }
}

/// kde-breeze with the texts of a field, a combo box, a button, a tab and a
/// tooltip in [`FIRA`]'s metrics at `size`.
pub(crate) fn theme(size: f32) -> ResolvedTheme {
    let face = Metrics::of(size);
    let label = face.text(size, face.centre);
    let patch = ThemePatch::new()
        .widget_rules(
            WidgetPatchMap::new()
                .input(InputPatch::new().text_box_height(face.text_box))
                .tooltip(TooltipPatch::new().text(label.clone())),
        )
        .input(
            InputRule::new()
                .text(face.text(size, face.ascent - face.text_box / 2.0))
                .placeholder(TextPatch::new().centre_baseline(face.centre)),
        )
        .button(ButtonRule::new().label(label.clone()))
        .tab(TabRule::new().label(label.clone()))
        .combo_box(ComboBoxRule::new().label(label.clone()).item_label(label));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The row under the last one `shot` draws ink in, of the rows `area` covers
/// at `scale`: the baseline's, where the text is an "H". Ink is a pixel
/// nearer to the darkest of `area` than to its own ground, the pixel at its
/// top left corner.
pub(crate) fn baseline_row(
    window: &Window<'_>,
    shot: &[u8],
    scale: f32,
    area: Rectangle,
) -> Option<u32> {
    let sum = |x: u32, y: u32| -> Option<u32> {
        let pixel = window.pixel(shot, scale, x, y)?;
        Some(pixel.iter().map(|c| u32::from(*c)).sum())
    };
    let device = area * scale;
    let xs = device.x.ceil() as u32..(device.x + device.width).floor() as u32;
    let ys = device.y.ceil() as u32..(device.y + device.height).floor() as u32;
    let ground = sum(xs.start, ys.start)?;
    let pixels = || ys.clone().flat_map(|y| xs.clone().map(move |x| (x, y)));
    let darkest = pixels().filter_map(|(x, y)| sum(x, y)).min()?;
    pixels()
        .filter(|&(x, y)| sum(x, y).is_some_and(|sum| sum * 2 < ground + darkest))
        .map(|(_, y)| y + 1)
        .max()
}

/// A field's text and its placeholder stand on the rows Qt puts them on
/// (K240), at every height and scale, below 1 too (K403: 360 of 360 at 0.75
/// and 0.5): the text box's top on a whole logical pixel, the baseline
/// rounded at the window's scale.
#[test]
fn a_field_s_texts_stand_on_qt_s_rows() -> TestResult {
    let mut misses = Vec::new();
    for size in [12.0_f32, 14.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        for height in [30.0_f32, 31.0, 34.0, 35.0] {
            for scale in SCALES.into_iter().chain([0.75, 0.5]) {
                for value in ["H", ""] {
                    let own = TextField::new(&r, "H", value)?
                        .on_input(|_| ())
                        .font(FIRA)
                        .size(size)
                        .line_height(text::LineHeight::Absolute(Pixels(face.line)))
                        .padding(Padding::new((height - face.line) / 2.0))
                        .width(60.0);
                    let content = iced_widget::container(own).padding(10.0);
                    let element = window_scale(Some(scale), content);
                    let mut window = Window::new(element, Size::new(80.0, 60.0))?;
                    let shot = window.shot(scale);
                    let inside = Rectangle::new(
                        iced_core::Point::new(14.0, 13.0),
                        Size::new(40.0, height - 6.0),
                    );
                    let row = baseline_row(&window, &shot, scale, inside).ok_or("no ink")?;
                    let top = 10.0 + ((height - face.text_box) / 2.0).ceil();
                    let baseline = if value.is_empty() {
                        top + face.text_box / 2.0 + face.centre
                    } else {
                        top + face.ascent
                    };
                    let want = (scale * baseline + 0.5).floor() as u32;
                    if row != want {
                        misses.push(format!(
                            "{size} px in {height} at {scale}, {value:?}: {row}, Qt {want}"
                        ));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// An editable combo box's text stands where a field's does (K240), its
/// field `combo_box.edit_height` high as kde-breeze states it: K254's
/// max(text line + 2, 20) + 12 for the patched face (the preset's own is
/// its 10 pt one, which leaves a text patched larger less than its line).
#[test]
fn a_combo_box_s_text_stands_on_a_field_s_row() -> TestResult {
    for size in [12.0_f32, 14.0, 18.0] {
        let mut r = theme(size);
        let face = Metrics::of(size);
        let height = (face.line + 2.0).max(20.0) + 12.0;
        r.combo_box.edit_height = Some(height);
        let options = ["H".to_owned()];
        let own = ComboBox::new(&r, &options, "H", |_| ())?
            .on_input(|_| ())
            .font(FIRA)
            .width(Length::Fixed(120.0));
        let mut window = Window::new(window_scale(Some(1.0), framed(own, None)), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        assert_eq!(at.height, height, "{size} px: the stated height");
        let label = Rectangle {
            width: 50.0,
            ..at.shrink(4.0)
        };
        let shot = window.shot(1.0);
        let top = at.y + ((at.height - face.text_box) / 2.0).ceil();
        assert_eq!(
            baseline_row(&window, &shot, 1.0, label),
            Some((top + face.ascent + 0.5).floor() as u32),
            "{size} px"
        );
    }
    Ok(())
}

/// Breeze's field: 31 high at 9 pt, its baseline on row 20 (K240); 33 at
/// 10.5 pt, on row 22: the text box, 19 high, at 7, the ascent 14.95 in it.
#[test]
fn breeze_s_field_at_two_sizes() -> TestResult {
    for (points, height, row) in [(9.0, 31.0, 20.0), (10.5, 33.0, 22.0)] {
        let mut system = SystemOverrides::default();
        let points = Some(FontSize::Pt(points));
        system.ui_font = Some(OsFont::new(None, points, None, None, None));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light());
        let place = FieldText::of(&r).ok_or("no size")?;
        let line = crate::stated_line(&r.input.text(WidgetState::NONE)).ok_or("no line")?;
        for empty in [false, true] {
            let face = if empty { place.placeholder } else { place.text };
            let face = face.ok_or("no baseline")?;
            let top = with_scale(Some(1.0), || {
                place.top(place.size, empty, 0.0, height / 2.0, line)
            });
            assert_eq!((top + line / 2.0 + face.in_line).floor(), row, "{points:?}");
        }
    }
    Ok(())
}

/// A patch that changes kde-breeze's field text's face, its size or the
/// family, takes `input.text_box_height` and the text's and the
/// placeholder's `centre_baseline` away (the core's `apply_patch`): the
/// field's text and its placeholder, which iced draws in the text's face,
/// then stand where the renderer centres them, on the field's middle, at
/// every scale.
#[test]
fn a_patched_field_face_leaves_the_text_where_the_renderer_centres_it() -> TestResult {
    for patch in [
        ThemePatch::new().input(InputRule::new().text(TextPatch::new().size_px(20.0))),
        ThemePatch::new().font_family("Some Other Sans"),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        assert_eq!(r.input.text_box_height, None);
        let text = r.input.text(WidgetState::NONE);
        assert_eq!(text.centre_baseline, None);
        let shown = r.input.placeholder(WidgetState::NONE);
        assert_eq!(shown.centre_baseline, None);
        let place = FieldText::of(&r).ok_or("no size")?;
        assert_eq!(
            (place.height, place.text, place.placeholder),
            (None, None, None)
        );
        let line = crate::stated_line(&text).ok_or("no line")?;
        for scale in [1.0_f32, 1.25, 2.0] {
            for empty in [false, true] {
                let top = with_scale(Some(scale), || {
                    place.top(place.size, empty, 0.0, 16.5, line)
                });
                assert_eq!(top, 16.5 - line / 2.0, "at {scale}, empty {empty}");
            }
        }
    }
    Ok(())
}

/// A theme that states the placeholder's `centre_baseline` and not the
/// text's places the placeholder by it, the text where the renderer
/// centres it: here a patch changes the text's size, which takes the
/// text's baseline away, and states the placeholder's in its own rule,
/// which stays (the core's `apply_patch`).
#[test]
fn a_placeholder_s_own_baseline_places_it_without_the_text_s() -> TestResult {
    let patch = ThemePatch::new().input(
        InputRule::new()
            .text(TextPatch::new().size_px(20.0))
            .placeholder(TextPatch::new().centre_baseline(5.0)),
    );
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let text = r.input.text(WidgetState::NONE);
    assert_eq!(text.centre_baseline, None);
    let place = FieldText::of(&r).ok_or("no size")?;
    let own = Baseline {
        in_box: 5.0,
        in_line: 5.0,
    };
    assert_eq!((place.text, place.placeholder), (None, Some(own)));
    let line = crate::stated_line(&text).ok_or("no line")?;
    for scale in [1.0_f32, 1.25, 2.0] {
        let (placeholder, typed) = with_scale(Some(scale), || {
            (
                place.top(place.size, true, 0.0, 16.5, line),
                place.top(place.size, false, 0.0, 16.5, line),
            )
        });
        let placed = with_scale(Some(scale), || line_top(Some(own), 16.5, line));
        assert_eq!(placeholder, placed, "the placeholder at {scale}");
        assert_eq!(typed, 16.5 - line / 2.0, "the text at {scale}");
    }
    Ok(())
}

/// Nothing moves without a stated scale, at another size than the theme's
/// or where the theme states no baseline.
#[test]
fn an_unstated_baseline_moves_nothing() -> TestResult {
    let r = theme(12.0);
    let place = FieldText::of(&r).ok_or("no size")?;
    let own = 15.5 - 7.5;
    assert_eq!(place.top(12.0, false, 0.0, 15.5, 15.0), own);
    with_scale(Some(1.0), || {
        assert_ne!(place.top(12.0, false, 0.0, 15.5, 15.0), own);
        assert_eq!(place.top(13.0, false, 0.0, 15.5, 15.0), own);
        assert_eq!(line_top(None, 15.5, 15.0), own);
    });
    Ok(())
}

/// Where the theme states no `typography.text_metrics`, a stated
/// `centre_baseline` places no text: the field's line stands where the
/// renderer centres it, at a stated scale too.
#[test]
fn without_qts_metrics_a_baseline_moves_nothing() -> TestResult {
    let mut r = theme(12.0);
    assert!(Baseline::of(&r, &r.input.text(WidgetState::NONE)).is_some());
    r.typography.text_metrics = None;
    assert_eq!(Baseline::of(&r, &r.input.text(WidgetState::NONE)), None);
    let place = FieldText::of(&r).ok_or("no size")?;
    let own = 15.5 - 7.5;
    with_scale(Some(1.0), || {
        assert_eq!(place.top(12.0, false, 0.0, 15.5, 15.0), own);
    });
    Ok(())
}

/// A drop-down's label and its list's rows stand centred as Qt centres them
/// (K188), a list scrolled between two pixels too.
#[test]
fn a_drop_down_s_texts_stand_on_qt_s_rows() -> TestResult {
    for size in [12.0_f32, 14.0, 18.0] {
        let r = theme(size);
        let face = Metrics::of(size);
        let all = ["H".to_owned(), "H".to_owned()];
        let own = DropDown::new(&r, &all, all.first(), |_| ())?
            .font(FIRA)
            .width(Length::Fixed(120.0));
        let mut window = Window::new(window_scale(Some(1.0), framed(own, None)), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let row = |middle: f32| (middle + face.centre + 0.5).floor() as u32;
        let label = Rectangle {
            width: 50.0,
            ..at.shrink(4.0)
        };
        let shot = window.shot(1.0);
        assert_eq!(
            baseline_row(&window, &shot, 1.0, label),
            Some(row(at.center_y())),
            "the label at {size} px"
        );
        assert!(press(&mut window, at.center()));
        let (_, area) = list(&mut window).ok_or("no list")?;
        // The list as it is once it has come.
        let now = Instant::now();
        let _ = frame(&mut window, now);
        let shot = frame(&mut window, now + Duration::from_secs(1));
        // The first row its own padding high (K982).
        let list_look = crate::widgets::drop_down::drop_down_look(&r)?.list;
        let (first, rest) = (list_look.first_row_padding, list_look.row_padding);
        let extra = first.top + first.bottom - rest.top - rest.bottom;
        let height = (area.height - extra) / 2.0;
        let second = Rectangle {
            x: area.x + 4.0,
            y: area.y + height + extra + 1.0,
            width: 50.0,
            height: height - 2.0,
        };
        assert_eq!(
            baseline_row(&window, &shot, 1.0, second),
            Some(row(area.y + extra + height * 1.5)),
            "a row at {size} px"
        );
    }
    let place = Baseline {
        in_box: 5.0,
        in_line: 5.0,
    };
    let top = with_scale(Some(1.0), || {
        with_scrolled(10.0, || {
            with_scrolled(0.25, || line_top(Some(place), 50.0, 18.0))
        })
    });
    assert_eq!(top - 10.25 + 9.0 + 5.0, 45.5);
    Ok(())
}

/// A field's text, a drop-down's label and a title in a scroll area stand,
/// at every offset of a whole period of device pixels, on the row they have
/// unscrolled at the place they are scrolled to.
#[test]
fn a_scrolled_text_stands_on_the_same_row() -> TestResult {
    const AREA: &str = "area";
    const VIEW: Size = Size::new(80.0, 60.0);
    /// From the content's top to the widget, so far that every offset keeps
    /// it in view.
    const ABOVE: u8 = 14;
    for size in [12.0_f32, 14.0] {
        let r = theme(size);
        let all = ["H".to_owned()];
        let widget = |which: usize| -> Result<El<'_>, Box<dyn std::error::Error>> {
            Ok(match which {
                0 => TextField::new(&r, "", "H")?
                    .on_input(|_| ())
                    .font(FIRA)
                    .size(size)
                    .width(60.0)
                    .into(),
                1 => DropDown::new(&r, &all, all.first(), |_| ())?
                    .font(FIRA)
                    .width(Length::Fixed(70.0))
                    .into(),
                _ => title(&r).into(),
            })
        };
        let row = |which: usize, above: u8, offset: u8, scale: f32| {
            let padded = iced_widget::container(widget(which)?)
                .padding(Padding::ZERO.top(f32::from(above)).bottom(100.0));
            let area = scroll(&r, WidgetState::NONE, Scroll::Vertical, padded)?.id(AREA);
            let mut window = Window::new(window_scale(Some(scale), area), VIEW)?;
            let offset = AbsoluteOffset {
                x: None,
                y: Some(f32::from(offset)),
            };
            window.operate(&mut scroll_to::<()>(AREA.into(), offset));
            let _ = window.redraw_at(Instant::now());
            let shot = window.shot(scale);
            let inside = Rectangle::new(
                iced_core::Point::new(4.0, f32::from(ABOVE)),
                Size::new(40.0, 18.0),
            );
            baseline_row(&window, &shot, scale, inside).ok_or("no ink".into())
        };
        for scale in [1.25, 1.5] {
            for which in 0..3 {
                for offset in 0..4 {
                    let scrolled: Result<u32, Box<dyn std::error::Error>> =
                        row(which, ABOVE, offset, scale);
                    assert_eq!(
                        scrolled?,
                        row(which, ABOVE - offset, 0, scale)?,
                        "widget {which}, {size} px, {offset} at {scale}"
                    );
                }
            }
        }
    }
    Ok(())
}
