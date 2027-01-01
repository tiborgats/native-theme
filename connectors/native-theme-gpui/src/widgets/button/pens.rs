//! Where a button's icon and label stand across it where the theme measures
//! text as Qt does (`typography.text_metrics` `QtFontMetrics`): the core's
//! places of a `QPushButton` and of a `QToolButton` with its text beside its
//! icon (kde-more.md K325, K350), which gpui's own layout, each box put on a
//! device pixel, misses by up to a pixel.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window, point, px,
};
use native_theme::TextStyle;

use crate::widgets::LabelFont;
use crate::widgets::paragraph::Pen;

/// A button's box, its margin in it, recorded as it is laid out, before its
/// icon and its label are.
pub(super) type ButtonBox = Rc<Cell<Option<Bounds<Pixels>>>>;

/// What stands across a button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Content {
    /// A push button's label alone.
    Label,
    /// An icon `icon` wide and a label `gap` beside it, on a push button or,
    /// where `toolbar`, on a toolbar's.
    Beside { icon: f32, gap: f32, toolbar: bool },
}

/// A label's advance and natural width as KDE's Qt lays it, the first in
/// 1/64 logical px (`bounding::advance`, `bounding::natural_width`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Measured {
    advance: u32,
    natural: u32,
}

impl Measured {
    /// `text`'s in the face of `font` and `style` at `scale`; `None` where
    /// the system's face is not read.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    fn of(font: &LabelFont, style: &TextStyle, text: &str, scale: f32) -> Option<Self> {
        use crate::widgets::bounding;
        let family = std::sync::Arc::<str>::from(font.family.as_ref());
        let face = (&family, style.weight, style.style);
        let size = f32::from(font.size);
        let natural = bounding::natural_width(face, size, text, scale)?;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole number of pixels, 0 or more (`bounding::natural_width`)"
        )]
        let natural = natural as u32;
        Some(Self {
            advance: bounding::advance(face, size, text)?,
            natural,
        })
    }

    #[cfg(not(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    )))]
    fn of(_: &LabelFont, _: &TextStyle, _: &str, _: f32) -> Option<Self> {
        None
    }
}

/// Where the icon and the label's pen stand from the left edge of a button
/// `width` wide, in logical px, its `content`'s label measured `text`: the
/// core's `qt_centred_pen_x`, `qt_push_button_with_icon_x` and
/// `qt_tool_button_with_icon_x`.
#[cfg(feature = "system-fonts")]
fn places(content: Content, text: Measured, width: f32) -> Option<(Option<f32>, f32)> {
    use native_theme::fonts;
    let (icon, pen) = match content {
        Content::Label => (None, fonts::qt_centred_pen_x(0.0, width, text.advance)),
        Content::Beside {
            icon,
            gap,
            toolbar: false,
        } => {
            let (icon, pen) =
                fonts::qt_push_button_with_icon_x(width, icon, gap, text.natural, text.advance);
            (Some(icon), pen)
        }
        Content::Beside {
            icon,
            gap,
            toolbar: true,
        } => {
            let (icon, pen) = fonts::qt_tool_button_with_icon_x(width, icon, gap, text.natural);
            (Some(icon), pen)
        }
    };
    (pen.is_finite() && icon.is_none_or(f32::is_finite)).then_some((icon, pen))
}

/// None without the core's text measures, where no text is measured either.
#[cfg(not(feature = "system-fonts"))]
fn places(content: Content, text: Measured, width: f32) -> Option<(Option<f32>, f32)> {
    let toolbar = matches!(content, Content::Beside { toolbar: true, .. });
    let _ = (toolbar, text.advance, text.natural, width);
    None
}

/// Where a button's content stands, read once its box is recorded.
#[derive(Clone, Debug)]
pub(super) struct Places {
    within: ButtonBox,
    content: Content,
    text: Measured,
}

impl Places {
    /// Those of `content` with the label `text`, in `font` and `style` at
    /// `scale`, in the box `within`; `None` where the text is not measured
    /// as Qt measures it.
    pub(super) fn of(
        content: Content,
        (font, style, text): (&LabelFont, &TextStyle, &str),
        scale: f32,
        within: ButtonBox,
    ) -> Option<Self> {
        Some(Self {
            within,
            content,
            text: Measured::of(font, style, text, scale)?,
        })
    }

    /// The icon's left edge and the label's pen in the window.
    fn read(&self) -> Option<(Option<f32>, f32)> {
        let within = self.within.get()?;
        let left = f32::from(within.left());
        let (icon, pen) = places(self.content, self.text, f32::from(within.size.width))?;
        Some((icon.map(|icon| left + icon), left + pen))
    }

    /// The label's pen (`paragraph::laid`).
    pub(super) fn pen(&self) -> Pen {
        let places = self.clone();
        Rc::new(move || places.read().map(|(_, pen)| pen))
    }

    /// The left edge in the window of the icon or, where `label`, of the box
    /// its label is centred in; `None` for a label alone, whose box stays
    /// where gpui lays it.
    fn edge(&self, label: bool) -> Option<f32> {
        let (icon_left, _) = self.read()?;
        let icon_left = icon_left?;
        match self.content {
            Content::Beside { icon, gap, .. } if label => Some(icon_left + icon + gap),
            _ => Some(icon_left),
        }
    }

    /// `icon` on the device pixel Qt's raster puts it on, its run starting
    /// at `floor(x × s + 0.5)` at the scale `s` (K350).
    pub(super) fn icon(&self, icon: AnyElement) -> AnyElement {
        self.at(icon, false)
    }

    /// The `label`'s box, the gap after the icon, on the nearest device
    /// pixel; its text starts at [`pen`](Self::pen), put on none.
    pub(super) fn label(&self, label: AnyElement) -> AnyElement {
        self.at(label, true)
    }

    fn at(&self, element: AnyElement, label: bool) -> AnyElement {
        At {
            element,
            places: self.clone(),
            label,
        }
        .into_any_element()
    }
}

/// A button's icon or its label's box at its place ([`Places::icon`],
/// [`Places::label`]), where gpui lays it while no place is known.
struct At {
    element: AnyElement,
    places: Places,
    label: bool,
}

impl IntoElement for At {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for At {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let scale = window.scale_factor();
        let across = match self.places.edge(self.label) {
            Some(x) if scale > 0.0 => (x * scale + 0.5).floor() / scale - f32::from(bounds.left()),
            _ => 0.0,
        };
        window.with_element_offset(point(px(across), px(0.0)), |window| {
            self.element.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}
