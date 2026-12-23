//! A label's text laid by its style's line and the gap between two lines
//! (`TextStyle::line_gap`), and the even box of a push button's label
//! (`ButtonWidget::even_label_box`, kde-more.md K180).
//!
//! gpui lays every line of a text by one line height, the glyphs centred in
//! it, so a gap goes into that height and the text is painted half a gap
//! higher: its first line then stands where it does without one. gpui puts
//! every box on a whole device pixel, so the half is taken from the place
//! the text is painted at, which it keeps as given.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Size, Style,
    StyledText, TextAlign, TextLayout, TextStyleRefinement, Window, point, px,
};
use native_theme::TextStyle;

/// The gap `text` states between two lines, where it parts them.
pub(super) fn line_gap(text: &TextStyle) -> Option<Pixels> {
    let gap = text.line_gap.filter(|gap| gap.is_finite() && *gap != 0.0);
    gap.map(px)
}

/// `text` as a label holds it, its lines `gap` apart.
pub(super) fn paragraph(text: SharedString, gap: Option<Pixels>) -> AnyElement {
    match gap {
        Some(gap) => Paragraph::new(text, gap).into_any_element(),
        None => text.into_any_element(),
    }
}

/// [`paragraph`] of a push button, whose lines do not wrap, in a box of an
/// even width and height.
pub(super) fn even_paragraph(text: SharedString, gap: Option<Pixels>) -> AnyElement {
    let mut paragraph = Paragraph::new(text, gap.unwrap_or_default());
    paragraph.even = true;
    paragraph.into_any_element()
}

/// [`paragraph`], or [`even_paragraph`] where `even`, as the element that
/// lays `text` and the layout it lays it in, and whether it centres the text
/// in its box itself.
pub(super) fn laid(
    text: SharedString,
    gap: Option<Pixels>,
    even: bool,
) -> (AnyElement, TextLayout, bool) {
    if !even && gap.is_none() {
        let text = StyledText::new(text);
        let shaped = text.layout().clone();
        return (text.into_any_element(), shaped, false);
    }
    let mut paragraph = Paragraph::new(text, gap.unwrap_or_default());
    paragraph.even = even;
    let shaped = paragraph.styled.layout().clone();
    (paragraph.into_any_element(), shaped, even)
}

/// A text whose lines are `gap` apart, less than 0 where they overlap.
struct Paragraph {
    text: SharedString,
    styled: StyledText,
    gap: Pixels,
    /// Whether the box of all its lines is rounded up to an even number of
    /// logical pixels in both directions, the text centred in it.
    even: bool,
}

impl Paragraph {
    fn new(text: SharedString, gap: Pixels) -> Self {
        Self {
            styled: StyledText::new(text.clone()),
            text,
            gap,
            even: false,
        }
    }

    /// The height of its lines, each `line` high, one for each end of a
    /// line, and the gaps between them.
    fn height(&self, line: f32) -> f32 {
        let gap = f32::from(self.gap);
        let lines = self.text.split('\n');
        lines.fold(0. - gap, |sum, _| sum + line + gap)
    }

    /// The size of the unwrapped lines, each `line` high: as wide as gpui
    /// lays the text out, a whole number it then puts on a device pixel, and
    /// [`height`](Self::height).
    fn extent(&self, line: f32, window: &mut Window, cx: &mut App) -> Size<f32> {
        let room = Size {
            width: AvailableSpace::MaxContent,
            height: AvailableSpace::MaxContent,
        };
        let mut text = self.text.clone().into_any_element();
        let width = f32::from(text.layout_as_root(room, window, cx).width).round();
        Size {
            width,
            height: self.height(line),
        }
    }
}

/// The next even number of logical pixels from `length` up.
fn even_up(length: f32) -> f32 {
    (length / 2.).ceil() * 2.
}

impl Element for Paragraph {
    /// How far below the box's top the first line's own box begins.
    type RequestLayoutState = Pixels;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Pixels) {
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let stated = style.line_height.to_pixels(size.into(), window.rem_size());
        let line = f32::from(window.pixel_snap(stated));
        let gap = f32::from(self.gap);
        let pitch = TextStyleRefinement {
            line_height: Some(px(line + gap).into()),
            ..Default::default()
        };
        let text = window.with_text_style(Some(pitch), |window| {
            self.styled.request_layout(None, None, window, cx).0
        });
        let column = || Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Default::default()
        };
        // The gap below the last line, taken off in a box of its own, as a
        // block would hand a margin on to the box round it.
        let mut lines = column();
        lines.margin.bottom = px(0. - gap).into();
        let lines = window.request_layout(lines, [text], cx);
        let mut all = column();
        let mut drop = px(0.);
        if self.even {
            // The box from the stated line, as the line put on a device pixel
            // may pass it by up to one; the text, laid by that line, centred
            // in it.
            let extent = self.extent(f32::from(stated), window, cx);
            let height = even_up(extent.height);
            all.size.width = px(even_up(extent.width)).into();
            all.size.height = px(height).into();
            drop = px((height - self.height(line)) / 2.);
        }
        (window.request_layout(all, [lines], cx), drop)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        drop: &mut Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let down = f32::from(*drop) - f32::from(self.gap) / 2.;
        let top = px(f32::from(bounds.origin.y) + down);
        let at = Bounds {
            origin: point(bounds.origin.x, top),
            ..bounds
        };
        self.styled.prepaint(None, None, at, &mut (), window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Pixels,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let centred = self.even.then(|| TextStyleRefinement {
            text_align: Some(TextAlign::Center),
            ..Default::default()
        });
        window.with_text_style(centred, |window| {
            self.styled
                .paint(None, None, bounds, &mut (), &mut (), window, cx);
        });
    }
}
