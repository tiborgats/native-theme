//! The row a single-line field's text stands on (0.8.3 spec, the gpui part,
//! G4; kde-more.md K240): gpui-component centres the text's line in the
//! field and gpui lays it on a device pixel, where Qt centres a box of the
//! font's height on a whole logical pixel. [`on_row`] moves the field's
//! content by what is between the two.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, LineLayout, ParentElement as _, Pixels, Refineable as _, Style, StyleRefinement,
    Styled as _, StyledText, TextLayout, Window, div, point, px, relative,
};
use native_theme::{InputWidget, TextStyle};

/// Where the baseline of a field's text lies: in a box `text_box` logical
/// pixels high, `offset` below its middle (`InputWidget::text_box_height`,
/// `TextStyle::centre_baseline`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TextRow {
    text_box: f32,
    offset: f32,
}

impl TextRow {
    /// The row of a text in `text`'s style in a field of `input`; `None`
    /// where the theme states not both, the text then standing where
    /// gpui-component centres it.
    pub(super) fn of(input: &InputWidget, text: &TextStyle) -> Option<Self> {
        let (text_box, offset) = input.text_box_height.zip(text.centre_baseline)?;
        (text_box.is_finite() && offset.is_finite()).then_some(Self { text_box, offset })
    }

    /// The device row of the baseline below the top of a field `high`, at
    /// the scale factor `scale`: the box's top on a whole logical pixel,
    /// rounded up, the baseline scaled and rounded (K240). Qt's heights are
    /// whole logical pixels, which gpui lays on device pixels.
    fn baseline(self, high: Pixels, scale: f32) -> f32 {
        let high = f32::from(high).round();
        let top = ((high - self.text_box) / 2.0).ceil();
        ((top + self.text_box / 2.0 + self.offset) * scale + 0.5).floor()
    }
}

/// `field`, a single-line field whose root has the style `style` and whose
/// text's line is `laid`, its text on `row`; `field` itself where there is no row, or where `style` does not
/// state the text's size and line and the padding above and below it
/// (`geometry::input`'s does): the text is then not laid in the theme's
/// font, whose baseline the row is.
///
/// The whole content moves with the text, by one device pixel in most cases
/// and by none in a field of the height the platform gives it at scale 1: a
/// prefix, a suffix and the caret too, as the text is no child of ours.
pub(super) fn on_row(
    field: impl IntoElement,
    style: &StyleRefinement,
    laid: Laid,
    row: Option<TextRow>,
) -> AnyElement {
    let stated = style.text.font_size.is_some()
        && style.text.line_height.is_some()
        && style.padding.top.is_some()
        && style.padding.bottom.is_some();
    let Some(row) = row.filter(|_| stated) else {
        return field.into_any_element();
    };
    let baseline = Baseline::default();
    let mut twin = div().absolute().inset_0().flex().items_center();
    twin.style().refine(&StyleRefinement {
        align_items: style.align_items,
        padding: style.padding.clone(),
        border_widths: style.border_widths.clone(),
        text: style.text.clone(),
        ..StyleRefinement::default()
    });
    OnRow {
        field: field.into_any_element(),
        twin: twin
            .child(Line::new(laid, baseline.clone()))
            .into_any_element(),
        baseline,
        row,
    }
    .into_any_element()
}

/// Where gpui puts the baseline of the field's line: its place in the
/// window, before gpui rounds it, in logical pixels.
type Baseline = Rc<Cell<Option<Pixels>>>;

/// A field and, behind it and not painted, the line its text is laid in, in
/// a box of the field's size, border and padding: the field's own is out of
/// reach before it is painted.
struct OnRow {
    field: AnyElement,
    twin: AnyElement,
    baseline: Baseline,
    row: TextRow,
}

impl Element for OnRow {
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
        let children = [
            self.twin.request_layout(window, cx),
            self.field.request_layout(window, cx),
        ];
        (window.request_layout(Style::default(), children, cx), ())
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
        self.twin.prepaint(window, cx);
        let Some(laid) = self.baseline.get() else {
            self.field.prepaint(window, cx);
            return;
        };
        let scale = window.scale_factor();
        // As gpui places a glyph: halves toward zero (window.rs,
        // `paint_glyph`).
        let drawn = (f32::from(laid) * scale - 0.5).ceil();
        let top = (f32::from(bounds.top()) * scale).round();
        let down = top + self.row.baseline(bounds.size.height, scale) - drawn;
        window.with_element_offset(point(px(0.0), px(down / scale)), |window| {
            self.field.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.field.paint(window, cx);
    }
}

/// How a field lays the line of its text.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Laid {
    /// As gpui-base's editor does (`input/base/element.rs`,
    /// `TextElement::request_layout`): in a box as high as the line, the
    /// line itself not rounded.
    Editor,
    /// As gpui's text elements do (elements/text.rs,
    /// `TextLayout::measurement`): the line on whole device pixels.
    Text,
}

/// A line laid as a field lays its text. It tells where gpui puts the
/// baseline of a text in it (gpui text_system/line.rs, `paint_line`), by the
/// ascent and descent gpui shapes a letter with.
struct Line {
    letter: AnyElement,
    shaped: TextLayout,
    laid: Laid,
    baseline: Baseline,
}

impl Line {
    fn new(laid: Laid, baseline: Baseline) -> Self {
        let letter = StyledText::new("x");
        Self {
            shaped: letter.layout().clone(),
            letter: letter.into_any_element(),
            laid,
            baseline,
        }
    }
}

impl Element for Line {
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
        let letter = self.letter.request_layout(window, cx);
        if self.laid == Laid::Text {
            return (letter, ());
        }
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [letter], cx), ())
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
        self.letter.prepaint(window, cx);
        // Measured and prepainted just above, as the layout asks.
        let high = match self.laid {
            Laid::Editor => window.line_height(),
            Laid::Text => self.shaped.line_height(),
        };
        let baseline = self.shaped.line_layouts().first().map(|line| {
            let LineLayout {
                ascent, descent, ..
            } = *line.unwrapped_layout;
            let [top, high, ascent, descent] = [bounds.top(), high, ascent, descent].map(f32::from);
            px(top + (high - ascent - descent) / 2.0 + ascent)
        });
        self.baseline.set(baseline);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch, WidgetState};

    use super::TextRow;

    /// A patch that changes the theme's face takes away the text box the
    /// preset derived from it (`input.text_box_height`, K240; core
    /// `ResolvedTheme::apply_patch`), so a field's text has no row and
    /// stands where gpui-component centres it.
    #[test]
    fn a_face_patch_leaves_the_text_where_component_centres_it() {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let text = r.input.text(WidgetState::NONE);
        assert!(TextRow::of(&r.input, &text).is_some(), "precondition");
        r.apply_patch(&ThemePatch::new().font_family("Some Other Sans"));
        assert_eq!(r.input.text_box_height, None);
        let text = r.input.text(WidgetState::NONE);
        assert_eq!(TextRow::of(&r.input, &text), None);
    }
}
