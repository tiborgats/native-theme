//! [`TextLine`]: one line of text in a text style of the theme, on the pixel
//! row the platform puts it on, or the lines its own line breaks make;
//! [`TextLines`], a tooltip's text, which its room breaks too.

use std::cell::Cell;

use iced_core::layout::{self, Layout};
use iced_core::text::paragraph;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Color, Element, Font, Length, Pixels, Point, Rectangle, Size, Theme, Widget, alignment, mouse,
    renderer, text,
};
use native_theme::{ResolvedTheme, TextStated, TextStyle};

use super::baseline::{Baseline, NOISE, line_top, paragraph_top};
use super::drop_down::text_size;
use super::row::Label;
use super::{state_mut, state_of};
use crate::opacity::ink;
use crate::scale;

/// One line of text in a text style of the theme: the label of a button, a
/// tab, a segment, a row or a table's header.
///
/// ```rust,ignore
/// use native_theme_iced::widgets::{Button, ButtonKind, TextLine};
///
/// let label = resolved.button.label(WidgetState::NONE);
/// Button::new(&resolved, ButtonKind::Plain, TextLine::new(&resolved, &label, "Save"))?
/// ```
///
/// Its size, line height and font are the style's, each the style leaves
/// unstated the renderer's own, the line height then
/// `typography.line_height_multiplier`; without the `system-fonts` feature
/// the font is the renderer's. Under [`super::window_scale`] its baseline
/// falls on the row the platform rounds it to, where the style states
/// `centre_baseline`: `floor(scale x (middle + centre_baseline) + 0.5)`,
/// `middle` the middle of its box. iced's own `text` cuts where the platform
/// rounds, so under KDE it stands one pixel higher at some sizes. Elsewhere
/// the line is centred as iced centres its own. A text its own line breaks
/// part into several lines lays them the style's `line_gap` apart where
/// stated (`n` lines are `n * line_height + (n - 1) * line_gap` high, the
/// first where it stands alone), each on the row the platform puts it on,
/// all of them centred together.
///
/// Where the theme states `typography.text_metrics` `QtFontMetrics`
/// (kde-breeze), a one-line label of a push button without an icon, of a
/// tab or a progress bar's value text, centred in it, starts where KDE's Qt starts the pen of a text it
/// centres: on the line's advance as Qt gives it, not iced's width
/// (`fonts::qt_centred_pen_x`, K325, K350). Elsewhere it starts at the
/// left of the box it is laid in.
///
/// It is drawn in the text colour round it, so a button's, a tab's or a
/// row's label takes the colour of each state, unless [`Self::color`] sets
/// one. Where it is wider than its room it ends in "…", as the platforms
/// shorten a label, where iced's `text` takes a second line. An operation
/// reads its whole text, as it reads iced's.
///
/// Requires the `widgets` feature (on by default).
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine<'a> {
    content: text::Fragment<'a>,
    size: Option<f32>,
    line: text::LineHeight,
    /// What lies between two lines of a [`TextLines`], where stated.
    gap: Option<f32>,
    font: Option<Font>,
    color: Option<Color>,
    baseline: Option<Baseline>,
    /// The theme states `typography.text_metrics` `QtFontMetrics`: a line
    /// a widget centres starts at Qt's pen ([`with_centring`]).
    qt: bool,
}

/// How the widget being drawn lays its label ([`with_centring`],
/// [`beside_icon`]).
#[derive(Clone, Copy, Debug)]
enum Centring {
    /// Centred across this box.
    Across(Rectangle),
    /// After an icon `icon` wide and `gap` from it, the two laid in `room`
    /// as KDE's Qt lays a push button's, or a tool button's where `tool`.
    Beside {
        room: Rectangle,
        icon: f32,
        gap: f32,
        tool: bool,
    },
}

thread_local! {
    /// How the widget being drawn lays its label ([`with_centring`],
    /// [`beside_icon`]).
    static CENTRING: Cell<Option<Centring>> = const { Cell::new(None) };
    /// The left edge of the icon a label drawn beside it put it at
    /// ([`beside_icon`]).
    static ICON_X: Cell<Option<f32>> = const { Cell::new(None) };
}

/// `draw` with `centring` stated, restored after it.
fn stated<R>(centring: Centring, draw: impl FnOnce() -> R) -> R {
    crate::scale::with(&CENTRING, Some(centring), draw)
}

/// `draw` with `room` stated as the box the widget being drawn centres its
/// label across, restored after it: a [`TextLine`] centred in it whose
/// theme states `typography.text_metrics` `QtFontMetrics` starts where
/// KDE's Qt starts the pen of a centred text, on the line's advance
/// (`fonts::qt_centred_pen_x`, K325, K350), where iced centres its own
/// width. A push button without an icon, a tab and a progress bar's text
/// box state theirs; a
/// button's icon and label take it as their room ([`beside_icon`]).
pub(crate) fn with_centring<R>(room: Rectangle, draw: impl FnOnce() -> R) -> R {
    stated(Centring::Across(room), draw)
}

/// The box the innermost [`with_centring`] drawing now states, where it is
/// the innermost centring.
pub(crate) fn centring_room() -> Option<Rectangle> {
    match CENTRING.with(Cell::get)? {
        Centring::Across(room) => Some(room),
        Centring::Beside { .. } => None,
    }
}

/// `draw`, a label after an icon `icon` wide and `gap` from it, the two in
/// `room`: the first [`TextLine`] it draws whose theme states
/// `typography.text_metrics` `QtFontMetrics` and that fits where it is
/// laid starts where KDE's Qt starts the pen of a push button's text beside
/// its icon (`fonts::qt_push_button_with_icon_x`), or of a tool button's
/// where `tool` (`fonts::qt_tool_button_with_icon_x`), on its natural width
/// and advance (K325, K350). The left edge of the icon Qt lays there is
/// returned; `None` where no line started so, the label then where it is
/// laid.
pub(crate) fn beside_icon(
    room: Rectangle,
    icon: f32,
    gap: f32,
    tool: bool,
    draw: impl FnOnce(),
) -> Option<f32> {
    let beside = Centring::Beside {
        room,
        icon,
        gap,
        tool,
    };
    crate::scale::with(&ICON_X, None, || {
        stated(beside, draw);
        ICON_X.try_with(Cell::get).ok().flatten()
    })
}

/// `style`, a text style of a widget of the theme `r`, lettered in
/// `typography.body` where it states no letters of its own: each of its
/// family, size, weight, slant and width it leaves unstated the body's, and
/// the body's line, baseline and gap between lines, which belong to its
/// face and size, where it states none of the five. Its colour stays its
/// own, stated or not.
pub(crate) fn over_body(r: &ResolvedTheme, style: &TextStyle) -> TextStyle {
    let letters = TextStated::FAMILY
        | TextStated::SIZE_PX
        | TextStated::WEIGHT
        | TextStated::STYLE
        | TextStated::WIDTH;
    let body = &r.typography.body;
    let unstated = |of: TextStated| !style.stated.contains(of) && body.stated.contains(of);
    let mut out = style.clone();
    if unstated(TextStated::FAMILY) {
        out.family = body.family.clone();
    }
    if unstated(TextStated::SIZE_PX) {
        out.size_px = body.size_px;
        out.defined_size = body.defined_size;
    }
    if unstated(TextStated::WEIGHT) {
        out.weight = body.weight;
    }
    if unstated(TextStated::STYLE) {
        out.style = body.style;
    }
    if unstated(TextStated::WIDTH) {
        out.width = body.width;
    }
    out.stated |= body.stated & letters;
    if !style.stated.intersects(letters) {
        if unstated(TextStated::LINE_HEIGHT) {
            out.line_height = body.line_height;
            out.stated |= TextStated::LINE_HEIGHT;
        }
        out.centre_baseline = body.centre_baseline;
        out.line_gap = body.line_gap;
    }
    out
}

impl<'a> TextLine<'a> {
    /// `content` in `style`, a text style of the theme `r`.
    pub fn new(r: &ResolvedTheme, style: &TextStyle, content: impl text::IntoFragment<'a>) -> Self {
        Self {
            content: content.into_fragment(),
            size: text_size(style),
            line: match crate::stated_line(style) {
                Some(line) => text::LineHeight::Absolute(line.into()),
                None => text::LineHeight::Relative(r.typography.line_height_multiplier),
            },
            gap: style.line_gap.filter(|gap| gap.is_finite()),
            #[cfg(feature = "system-fonts")]
            font: crate::font(style).ok(),
            #[cfg(not(feature = "system-fonts"))]
            font: None,
            color: None,
            baseline: Baseline::of(r, style),
            qt: super::drop_down::bounding::qt_metrics(r),
        }
    }

    /// Where the pen of `paragraph`, laid in `bounds`, starts where Qt
    /// centres it ([`with_centring`]) or lays it beside an icon
    /// ([`beside_icon`], which takes the icon's place from it): one line
    /// that fits `bounds`, whose advance and, beside an icon, natural width
    /// the core reads, and centred in the box stated. `None` elsewhere, the
    /// line then where it is laid.
    fn pen_x<P: text::Paragraph + 'static>(&self, paragraph: &P, bounds: Rectangle) -> Option<f32> {
        use super::drop_down::bounding;
        use native_theme::fonts;

        let centring = CENTRING.with(Cell::get).filter(|_| self.qt)?;
        if paragraph.min_width() > bounds.width + NOISE {
            return None;
        }
        match centring {
            Centring::Across(room) => {
                if (bounds.center_x() - room.center_x()).abs() >= NOISE {
                    return None;
                }
                let advance = bounding::advance(paragraph)?;
                Some(fonts::qt_centred_pen_x(room.x, room.width, advance))
            }
            Centring::Beside {
                room,
                icon,
                gap,
                tool,
            } => {
                let natural = u32::from(bounding::natural_units(paragraph, scale::current())?);
                let (icon_x, pen) = if tool {
                    fonts::qt_tool_button_with_icon_x(room.width, icon, gap, natural)
                } else {
                    let advance = bounding::advance(paragraph)?;
                    fonts::qt_push_button_with_icon_x(room.width, icon, gap, natural, advance)
                };
                CENTRING.with(|cell| cell.set(None));
                ICON_X.with(|cell| cell.set(Some(room.x + icon_x)));
                Some(room.x + pen)
            }
        }
    }

    /// The text's colour in place of the one round it: a style's own where
    /// it is [`crate::text_color_of`]'s.
    #[must_use]
    pub fn color(self, color: impl Into<Color>) -> Self {
        self.color_maybe(Some(color))
    }

    /// [`Self::color`] where there is one, the colour round the text where
    /// there is none.
    #[must_use]
    pub fn color_maybe(mut self, color: Option<impl Into<Color>>) -> Self {
        self.color = color.map(Into::into);
        self
    }

    /// `content` in the style of this one.
    pub(crate) fn with_content(&self, content: impl text::IntoFragment<'a>) -> Self {
        Self {
            content: content.into_fragment(),
            ..*self
        }
    }

    /// This line's text in `style`, in no colour of its own.
    pub(crate) fn styled(&self, r: &ResolvedTheme, style: &TextStyle) -> Self {
        Self::new(r, style, self.content.clone())
    }

    /// How wide and high this line is where nothing cuts it.
    pub(crate) fn whole_size<Renderer: text::Renderer<Font = Font>>(
        &self,
        renderer: &Renderer,
    ) -> Size {
        self.size_of(&self.content, renderer)
    }

    /// The width Qt gives this line's text in the bold copy of its font
    /// (weight 700), in whole logical pixels: the ceiling of the text's
    /// advance ([`native_theme::fonts::qt_advance`], read as
    /// [`super::drop_down::bounding::advance`] reads it) in the face iced
    /// takes for that copy, as a `QHeaderView` section sized to its contents
    /// measures its label (`HeaderLinePlacement::AliasedClipped`, kde-more.md
    /// K1117: 32 of 34 labels). `None` where no advance is read.
    pub(crate) fn bold_advance_width<Renderer: text::Renderer<Font = Font>>(
        &self,
        renderer: &Renderer,
    ) -> Option<f32> {
        let line = self.line_of(&self.content, renderer);
        let bold = text::Text {
            font: Font {
                weight: iced_core::font::Weight::Bold,
                ..line.font
            },
            ..line
        };
        let paragraph = <Renderer::Paragraph as text::Paragraph>::with_text(bold);
        let advance = super::drop_down::bounding::advance(&paragraph)?;
        u16::try_from(advance.div_ceil(64)).ok().map(f32::from)
    }

    /// What lies between two lines of a text of `size`, negative where they
    /// overlap; nothing where that left them no height.
    fn gap(&self, size: Pixels) -> f32 {
        let line = self.line.to_absolute(size).0;
        (self.gap.filter(|gap| line + gap > 0.0)).unwrap_or_default()
    }

    /// `content` as this line is laid: each of its lines as high as the
    /// line and the gap after it, the glyphs centred in that.
    fn line_of<'b, Renderer: text::Renderer<Font = Font>>(
        &self,
        content: &'b str,
        renderer: &Renderer,
    ) -> text::Text<&'b str, Font> {
        let size = match self.size {
            Some(size) => Pixels(size),
            None => renderer.default_size(),
        };
        let gap = self.gap(size);
        text::Text {
            content,
            bounds: Size::INFINITE,
            size,
            line_height: if gap == 0.0 {
                self.line
            } else {
                text::LineHeight::Absolute(Pixels(self.line.to_absolute(size).0 + gap))
            },
            font: self.font.unwrap_or_else(|| renderer.default_font()),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        }
    }

    /// How high the lines of `paragraph`, laid as [`Self::line_of`] lays
    /// them, stand: without the gap after the last.
    fn height_of<P: text::Paragraph>(&self, paragraph: &P) -> f32 {
        let height = paragraph.min_bounds().height;
        let pitch = paragraph.line_height().to_absolute(paragraph.size()).0;
        if height < pitch / 2.0 {
            height
        } else {
            height - self.gap(paragraph.size())
        }
    }

    /// How wide and high `content` is as this line is laid.
    pub(crate) fn size_of<Renderer: text::Renderer<Font = Font>>(
        &self,
        content: &str,
        renderer: &Renderer,
    ) -> Size {
        let line = self.line_of(content, renderer);
        let paragraph = <Renderer::Paragraph as text::Paragraph>::with_text(line);
        Size::new(
            text::Paragraph::min_bounds(&paragraph).width,
            self.height_of(&paragraph),
        )
    }

    /// The colour it is drawn in where the text round it is drawn in
    /// `around`.
    fn ink(&self, around: Color) -> Color {
        self.color.map_or(around, ink)
    }

    /// The colour this line draws in where `around` is the text colour
    /// round it.
    pub(crate) fn ink_of(&self, around: Color) -> Color {
        self.ink(around)
    }

    /// Draws `paragraph`, laid as [`Self::line_of`] lays it, its first line
    /// at `at`, each line on the row the platform puts it on, in `view`: the
    /// whole text once where that puts each line on its row, as at every
    /// scale that makes the line whole device pixels; else once for each
    /// line, the others cut off.
    fn draw_lines<Renderer: text::Renderer<Font = Font>>(
        &self,
        renderer: &mut Renderer,
        paragraph: &Renderer::Paragraph,
        at: Point,
        color: Color,
        view: Rectangle,
    ) {
        use text::Paragraph as _;

        // From one line to the next, the gap with it.
        let pitch = paragraph.line_height().to_absolute(paragraph.size()).0;
        let line = pitch - self.gap(paragraph.size());
        let count = (paragraph.min_bounds().height / pitch).round() as usize;
        let above = |i: usize| pitch * i as f32;
        let middle = |i: usize| at.y + above(i) + line / 2.0;
        let tops: Vec<f32> = (0..count)
            .map(|i| paragraph_top(self.baseline, middle(i), pitch, above(i)))
            .collect();
        let Some(first) = tops.first() else {
            return;
        };
        if tops.iter().all(|top| top == first) {
            renderer.fill_paragraph(paragraph, Point::new(at.x, *first), color, view);
            return;
        }
        // Between two lines, on the edge of a device pixel: `line_top` is
        // half of one below it.
        let cut = |i: usize| line_top(self.baseline, middle(i), pitch) - 0.5 / scale::current();
        let foot = view.y + view.height;
        for (i, top) in tops.iter().enumerate() {
            let next = i.saturating_add(1);
            let from = if i == 0 { view.y } else { cut(i) };
            let to = if next == count { foot } else { cut(next) };
            let own = Rectangle {
                y: from,
                height: to - from,
                ..view
            };
            if let Some(shown) = own.intersection(&view) {
                renderer.fill_paragraph(paragraph, Point::new(at.x, *top), color, shown);
            }
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for TextLine<'_>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Label<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Label::<Renderer::Paragraph>::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(label) = state_mut::<Label<Renderer::Paragraph>>(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let room = limits.max().width + NOISE;
        let _ = label.update(self.line_of(&self.content, renderer), room);
        let paragraph = label.paragraph();
        let text = Size::new(
            text::Paragraph::min_bounds(paragraph).width,
            self.height_of(paragraph),
        );
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, text))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(label) = state_of::<Label<Renderer::Paragraph>>(tree) else {
            return;
        };
        let bounds = layout.bounds();
        let paragraph = label.paragraph();
        // Where not even "…" fits its room, the room cuts it.
        let view = if text::Paragraph::min_width(paragraph) > bounds.width + NOISE {
            bounds.intersection(viewport)
        } else {
            Some(*viewport)
        };
        if let Some(view) = view {
            let top = bounds.center_y() - self.height_of(paragraph) / 2.0;
            let color = self.ink(style.text_color);
            let x = self.pen_x(paragraph, bounds).unwrap_or(bounds.x);
            self.draw_lines(renderer, paragraph, Point::new(x, top), color, view);
        }
    }
}

impl<'a, Message, Renderer> From<TextLine<'a>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(line: TextLine<'a>) -> Self {
        Element::new(line)
    }
}

/// A text in the style of the [`TextLine`] it holds on as many lines as its
/// own line breaks and its room make, as iced's `text` breaks it, laid as
/// the [`TextLine`] lays its lines, from the top of its bounds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextLines<'a>(pub(crate) TextLine<'a>);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for TextLines<'_>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<paragraph::Plain<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(paragraph::Plain::<Renderer::Paragraph>::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(shaped) = state_mut::<paragraph::Plain<Renderer::Paragraph>>(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let line = self.0.line_of(&self.0.content, renderer);
        let _ = shaped.update(text::Text {
            bounds: limits.max(),
            wrapping: text::Wrapping::default(),
            ..line
        });
        let text = Size::new(shaped.min_bounds().width, self.0.height_of(shaped.raw()));
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, text))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.0.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(shaped) = state_of::<paragraph::Plain<Renderer::Paragraph>>(tree) else {
            return;
        };
        let bounds = layout.bounds();
        let color = self.0.ink(style.text_color);
        self.0
            .draw_lines(renderer, shaped.raw(), bounds.position(), color, *viewport);
    }
}

impl<'a, Message, Renderer> From<TextLines<'a>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(lines: TextLines<'a>) -> Self {
        Element::new(lines)
    }
}

#[cfg(test)]
pub(crate) mod tests;
