//! A label's text laid by its style's line and the gap between two lines
//! (`TextStyle::line_gap`), the even box of a push button's label
//! (`ButtonWidget::even_label_box`, kde-more.md K180), and a line started at
//! a place of its own ([`Pen`]).
//!
//! gpui lays every line of a text by one line height, the glyphs centred in
//! it, so a gap goes into that height and the text is painted half a gap
//! higher: its first line then stands where it does without one. gpui puts
//! every box on a whole device pixel, so the half is taken from the place
//! the text is painted at, which it keeps as given.

use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Size, Style,
    StyledText, TextAlign, TextLayout, TextStyleRefinement, Window, point, px,
};
use native_theme::TextStyle;

use super::{Part, PartBounds};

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

/// Where a text of one line starts across, from the window's left edge, not
/// put on a device pixel as gpui puts a box: read as the text is
/// prepainted; `None` where the place is not known then.
pub(super) type Pen = Rc<dyn Fn() -> Option<f32>>;

/// `text` in [`paragraph`]'s lines or, where `even`, a push button's, whose
/// lines do not wrap, in a box of an even width and height, its text centred
/// in it: the element that lays it, the layout it lays it in, and whether it
/// centres the text in its box itself. `text_box` is handed the box of the
/// text, as its part, where given; the text starts at `pen` where one is,
/// and is then centred by nothing.
pub(super) fn laid(
    text: SharedString,
    gap: Option<Pixels>,
    even: bool,
    text_box: Option<(PartBounds, Part)>,
    pen: Option<Pen>,
) -> (AnyElement, TextLayout, bool) {
    if !even && gap.is_none() && text_box.is_none() && pen.is_none() {
        let text = StyledText::new(text);
        let shaped = text.layout().clone();
        return (text.into_any_element(), shaped, false);
    }
    let centres = even && pen.is_none();
    let mut paragraph = Paragraph::new(text, gap.unwrap_or_default());
    paragraph.even = even;
    paragraph.text_box = text_box;
    paragraph.pen = pen;
    let shaped = paragraph.styled.layout().clone();
    (paragraph.into_any_element(), shaped, centres)
}

/// A text whose lines are `gap` apart, less than 0 where they overlap.
struct Paragraph {
    text: SharedString,
    styled: StyledText,
    gap: Pixels,
    /// Whether the box of all its lines is rounded up to an even number of
    /// logical pixels in both directions, the text centred in it.
    even: bool,
    /// What is handed the text's own box, as the part it is: in an even box
    /// as wide as gpui lays the text out and as high as its lines, centred
    /// in it, else the box.
    text_box: Option<(PartBounds, Part)>,
    /// Where the text starts across, in place of its box's left edge or its
    /// centring.
    pen: Option<Pen>,
}

impl Paragraph {
    fn new(text: SharedString, gap: Pixels) -> Self {
        Self {
            styled: StyledText::new(text.clone()),
            text,
            gap,
            even: false,
            text_box: None,
            pen: None,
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
    /// How far below the box's top the first line's own box begins, and in
    /// an even box the size of the text's own.
    type RequestLayoutState = (Pixels, Option<Size<f32>>);
    /// Whether the text lies at its pen.
    type PrepaintState = bool;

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
    ) -> (LayoutId, (Pixels, Option<Size<f32>>)) {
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
        let mut text_size = None;
        if self.even {
            // The box from the stated line, as the line put on a device pixel
            // may pass it by up to one; the text, laid by that line, centred
            // in it.
            let extent = self.extent(f32::from(stated), window, cx);
            let height = even_up(extent.height);
            all.size.width = px(even_up(extent.width)).into();
            all.size.height = px(height).into();
            drop = px((height - self.height(line)) / 2.);
            text_size = Some(Size {
                width: extent.width,
                height: self.height(line),
            });
        }
        (window.request_layout(all, [lines], cx), (drop, text_size))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (drop, text_size): &mut (Pixels, Option<Size<f32>>),
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let down = f32::from(*drop) - f32::from(self.gap) / 2.;
        let top = px(f32::from(bounds.origin.y) + down);
        let pen = self.pen.as_ref().and_then(|pen| pen());
        let at = Bounds {
            origin: point(pen.map_or(bounds.origin.x, px), top),
            ..bounds
        };
        self.styled.prepaint(None, None, at, &mut (), window, cx);
        if let Some((observer, part)) = &self.text_box {
            let [x, y, room] = [bounds.origin.x, bounds.origin.y, bounds.size.width].map(f32::from);
            let text = match text_size {
                Some(text) => {
                    let centred = x + (room - text.width) / 2.;
                    Bounds {
                        origin: point(px(pen.unwrap_or(centred)), px(y + f32::from(*drop))),
                        size: gpui::size(px(text.width), px(text.height)),
                    }
                }
                None => bounds,
            };
            observer(*part, text, window, cx);
        }
        pen.is_some()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (Pixels, Option<Size<f32>>),
        penned: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let align = if *penned {
            Some(TextAlign::Left)
        } else {
            self.even.then_some(TextAlign::Center)
        };
        let aligned = align.map(|align| TextStyleRefinement {
            text_align: Some(align),
            ..Default::default()
        });
        window.with_text_style(aligned, |window| {
            self.styled
                .paint(None, None, bounds, &mut (), &mut (), window, cx);
        });
    }
}
