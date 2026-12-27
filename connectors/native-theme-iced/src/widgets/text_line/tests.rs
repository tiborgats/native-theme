use iced_core::time::Instant;
use iced_core::{Padding, widget};
use native_theme::fonts::{qt_push_button_with_icon_x, qt_tool_button_with_icon_x};
use native_theme::{Preset, ThemeContext, WidgetState};

use super::*;
use crate::widgets::baseline::tests::{FIRA, Metrics, SCALES, baseline_row, theme};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::{
    Button, ButtonKind, Icon, TabBar, button_kind_padding, button_margin, window_scale,
};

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

/// A renderer that draws nothing and keeps where each paragraph is drawn,
/// its width as iced laid it and its advance and natural width as Qt gives
/// them, the bounds of each svg, and each quad.
#[derive(Default)]
pub(crate) struct Pens(Vec<Pen>, Vec<Rectangle>, pub(crate) Vec<renderer::Quad>);

/// Where a paragraph is drawn, its width as iced laid it, its advance as Qt
/// gives it and its natural width at the scale drawn.
type Pen = (Point, f32, Option<u32>, Option<f32>);

impl iced_core::Renderer for Pens {
    fn start_layer(&mut self, _: Rectangle) {}

    fn end_layer(&mut self) {}

    fn start_transformation(&mut self, _: iced_core::Transformation) {}

    fn end_transformation(&mut self) {}

    fn fill_quad(&mut self, quad: renderer::Quad, _: impl Into<iced_core::Background>) {
        self.2.push(quad);
    }

    fn reset(&mut self, _: Rectangle) {}

    fn allocate_image(
        &mut self,
        _: &iced_core::image::Handle,
        callback: impl FnOnce(Result<iced_core::image::Allocation, iced_core::image::Error>)
        + Send
        + 'static,
    ) {
        callback(Err(iced_core::image::Error::Unsupported));
    }
}

impl text::Renderer for Pens {
    type Font = Font;
    type Paragraph = iced_widget::graphics::text::Paragraph;
    type Editor = iced_widget::graphics::text::Editor;

    const ICON_FONT: Font = Font::DEFAULT;
    const CHECKMARK_ICON: char = char::REPLACEMENT_CHARACTER;
    const ARROW_DOWN_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_UP_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_DOWN_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_LEFT_ICON: char = char::REPLACEMENT_CHARACTER;
    const SCROLL_RIGHT_ICON: char = char::REPLACEMENT_CHARACTER;
    const ICED_LOGO: char = char::REPLACEMENT_CHARACTER;

    fn default_font(&self) -> Font {
        Font::DEFAULT
    }

    fn default_size(&self) -> Pixels {
        iced_core::Settings::default().default_text_size
    }

    fn fill_paragraph(&mut self, paragraph: &Self::Paragraph, at: Point, _: Color, _: Rectangle) {
        use crate::widgets::drop_down::bounding;
        use text::Paragraph as _;
        let advance = bounding::advance(paragraph);
        let natural = bounding::natural_width(paragraph, crate::scale::current());
        self.0.push((at, paragraph.min_width(), advance, natural));
    }

    fn fill_editor(&mut self, _: &Self::Editor, _: Point, _: Color, _: Rectangle) {}

    fn fill_text(&mut self, _: text::Text, _: Point, _: Color, _: Rectangle) {}
}

impl iced_core::svg::Renderer for Pens {
    fn measure_svg(&self, _: &iced_core::svg::Handle) -> Size<u32> {
        Size::new(16, 16)
    }

    fn draw_svg(&mut self, _: iced_core::svg::Svg, bounds: Rectangle, _: Rectangle) {
        self.1.push(bounds);
    }
}

impl iced_core::image::Renderer for Pens {
    type Handle = iced_core::image::Handle;

    fn load_image(
        &self,
        _: &Self::Handle,
    ) -> Result<iced_core::image::Allocation, iced_core::image::Error> {
        Err(iced_core::image::Error::Unsupported)
    }

    fn measure_image(&self, _: &Self::Handle) -> Option<Size<u32>> {
        None
    }

    fn draw_image(&mut self, _: iced_core::image::Image, _: Rectangle, _: Rectangle) {}
}

/// What an element laid in a room of 200 by 60 drew ([`pens_of`]).
struct Drawn {
    /// Its paragraphs.
    pens: Vec<Pen>,
    /// The bounds of its svgs.
    icons: Vec<Rectangle>,
    /// The bounds of each leaf of its layout.
    laid: Vec<Rectangle>,
    /// Its own bounds.
    bounds: Rectangle,
}

/// What `element`, laid in a room of 200 by 60, draws.
fn pens_of(mut element: Element<'_, (), Theme, Pens>) -> Drawn {
    let mut renderer = Pens::default();
    let mut tree = Tree::new(&element);
    let limits = layout::Limits::new(Size::ZERO, Size::new(200.0, 60.0));
    let node = element
        .as_widget_mut()
        .layout(&mut tree, &renderer, &limits);
    let style = renderer::Style {
        text_color: Color::BLACK,
    };
    let view = Rectangle::with_size(Size::new(200.0, 60.0));
    element.as_widget().draw(
        &tree,
        &mut renderer,
        &Theme::Light,
        &style,
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &view,
    );
    fn leaves(layout: Layout<'_>, into: &mut Vec<Rectangle>) {
        if layout.children().next().is_none() {
            into.push(layout.bounds());
        }
        for child in layout.children() {
            leaves(child, into);
        }
    }
    let mut laid = Vec::new();
    leaves(Layout::new(&node), &mut laid);
    Drawn {
        pens: renderer.0,
        icons: renderer.1,
        laid,
        bounds: node.bounds(),
    }
}

/// A push button's label without an icon and a tab's start where KDE's Qt
/// starts the pen of a text it centres, on its advance (K325, K350:
/// `qt_centred_pen_x` across the box inside the padding), where the theme
/// states `typography.text_metrics` `QtFontMetrics`; else at the left of
/// the box they are laid in, iced's own width centred in the button, a
/// tab's label at the left of its natural width.
#[test]
fn a_centred_label_starts_at_qts_pen() -> TestResult {
    for qt in [true, false] {
        let mut r = kde();
        if !qt {
            r.typography.text_metrics = None;
        }
        for text in ["Apply", "Ok", "Settings"] {
            let label = || line(&r, &r.button.label(WidgetState::NONE), text);
            let button: Element<'_, (), Theme, Pens> = Button::new(&r, ButtonKind::Plain, label())?
                .on_press_maybe(Some(()))
                .into();
            let tab_label = line(&r, &r.tab.label(WidgetState::NONE), text).into();
            let tabs: Element<'_, (), Theme, Pens> = TabBar::new(&r, vec![tab_label], 0, |_| ())?
                .width(Length::Shrink)
                .into();
            for (kind, element) in [("button", button), ("tab", tabs)] {
                let Drawn { pens, laid, .. } = pens_of(element);
                let [(at, width, Some(advance), _)] = pens[..] else {
                    return Err(format!("{kind} {text:?}: {pens:?}").into());
                };
                // The label's box: the narrowest leaf that holds the text,
                // as wide as iced lays it or, in a tab, Qt's natural width.
                let label = laid
                    .iter()
                    .filter(|leaf| leaf.height > 0.0 && leaf.width > width - 1.0 / 64.0)
                    .min_by(|a, b| a.width.total_cmp(&b.width))
                    .ok_or_else(|| format!("{kind} {text:?}: {width} not in {laid:?}"))?;
                let want = if qt {
                    label.center_x() - advance as f32 / 128.0
                } else {
                    label.x
                };
                assert!(
                    (at.x - want).abs() <= 1.0 / 64.0,
                    "{kind} {text:?}, Qt's metrics: {qt}: at {}, want {want}",
                    at.x
                );
                if qt {
                    assert_ne!(at.x, label.x, "{kind} {text:?}: not moved");
                }
            }
        }
    }
    Ok(())
}

/// A progress bar's value text, a `QLabel` centred in its box, starts where
/// KDE's Qt starts the pen of a text it centres, on its advance (K325,
/// K350: `qt_centred_pen_x` across the box `QProgressBar` sizes, K237),
/// where the theme states `typography.text_metrics` `QtFontMetrics`; else
/// at the left of the box iced lays it in.
#[test]
fn a_progress_bars_text_starts_at_qts_pen() -> TestResult {
    use crate::widgets::ProgressBar;
    for qt in [true, false] {
        let mut r = kde();
        if !qt {
            r.typography.text_metrics = None;
        }
        let mut moved = false;
        for text in ["7%", "40%", "100%"] {
            let bar: Element<'_, (), Theme, Pens> =
                ProgressBar::new(&r, Some(0.4))?.label(text).into();
            let Drawn { pens, laid, .. } = pens_of(bar);
            let [(at, width, Some(advance), _)] = pens[..] else {
                return Err(format!("{text:?}: {pens:?}").into());
            };
            let label = laid
                .iter()
                .filter(|leaf| leaf.height > 0.0 && leaf.width > width - 1.0 / 64.0)
                .min_by(|a, b| a.width.total_cmp(&b.width))
                .ok_or_else(|| format!("{text:?}: {width} not in {laid:?}"))?;
            let want = if qt {
                label.center_x() - advance as f32 / 128.0
            } else {
                label.x
            };
            assert!(
                (at.x - want).abs() <= 1.0 / 64.0,
                "{text:?}, Qt's metrics: {qt}: at {}, want {want}",
                at.x
            );
            moved |= at.x != label.x;
        }
        assert_eq!(moved, qt, "Qt's metrics: {qt}: moved");
    }
    Ok(())
}

/// A push button's and a toolbar button's icon and the label beside it lie
/// where KDE's Qt lays them, from the left of the box inside the margin and
/// the padding (K325, K350): a push button's content centred on whole
/// pixels with its text centred in its natural width made even
/// (`qt_push_button_with_icon_x`), a tool button's text a whole pixel
/// `button.icon_text_gap` after its icon (`qt_tool_button_with_icon_x`),
/// where the theme states `typography.text_metrics` `QtFontMetrics`; else
/// where iced's row lays them.
#[test]
fn a_label_beside_an_icon_starts_at_qts_pen() -> TestResult {
    const SQUARE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#ff0000"/></svg>"##;
    for qt in [true, false] {
        let mut r = kde();
        if !qt {
            r.typography.text_metrics = None;
        }
        let mut moved = [false; 2];
        for (k, kind) in [ButtonKind::Plain, ButtonKind::Toolbar]
            .into_iter()
            .enumerate()
        {
            for text in ["Apply", "Ok", "Settings", "H"] {
                let handle = iced_core::svg::Handle::from_memory(SQUARE);
                let label = line(&r, &r.button.label(WidgetState::NONE), text);
                let button = Button::new(&r, kind, label)?
                    .icon(Icon::in_own_colors(handle))
                    .on_press_maybe(Some(()));
                let drawn = pens_of(button.into());
                let case = format!("{kind:?} {text:?}, Qt's metrics: {qt}");
                let ([(at, width, Some(advance), Some(natural))], [icon]) =
                    (&drawn.pens[..], &drawn.icons[..])
                else {
                    return Err(format!("{case}: {:?}, {:?}", drawn.pens, drawn.icons).into());
                };
                let laid_icon = drawn.laid.iter().find(|leaf| leaf.size() == icon.size());
                let laid_label = (drawn.laid.iter())
                    .filter(|leaf| leaf.height > 0.0 && (leaf.width - width).abs() < 1.0 / 64.0)
                    .min_by(|a, b| a.x.total_cmp(&b.x));
                let (Some(laid_icon), Some(laid_label)) = (laid_icon, laid_label) else {
                    return Err(format!("{case}: {icon:?}, {width} not in {:?}", drawn.laid).into());
                };
                let (want_icon, want_pen) = if qt {
                    let room = (drawn.bounds)
                        .shrink(button_margin(&r, kind)?)
                        .shrink(button_kind_padding(&r, kind));
                    let gap = r.button.icon_text_gap;
                    let natural = *natural as u32;
                    let (icon_x, pen) = if kind == ButtonKind::Toolbar {
                        qt_tool_button_with_icon_x(room.width, icon.width, gap, natural)
                    } else {
                        qt_push_button_with_icon_x(room.width, icon.width, gap, natural, *advance)
                    };
                    (room.x + icon_x, room.x + pen)
                } else {
                    (laid_icon.x, laid_label.x)
                };
                assert!(
                    (icon.x - want_icon).abs() <= 1.0 / 64.0
                        && (at.x - want_pen).abs() <= 1.0 / 64.0,
                    "{case}: icon at {}, pen at {}, want {want_icon} and {want_pen}",
                    icon.x,
                    at.x
                );
                if let Some(moved) = moved.get_mut(k) {
                    *moved |= icon.x != laid_icon.x || at.x != laid_label.x;
                }
            }
        }
        assert_eq!(moved, [qt; 2], "Qt's metrics: {qt}: moved {moved:?}");
    }
    Ok(())
}
