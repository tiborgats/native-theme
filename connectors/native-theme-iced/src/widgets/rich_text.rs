//! A Markdown document's inline code, list markers and block quotes in the
//! theme's rich text (`ResolvedTheme::rich_text`, backlog 5481).

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::text::{Highlight, LineHeight, Wrapping};
use iced_core::{Background, Border, Color, Element, Font, Length, Padding, Pixels, Theme};
use iced_widget::markdown::{self, Bullet, Item, Settings, Style, Viewer};
use iced_widget::{Space, checkbox, column, container, row, rule, text};
use native_theme::{
    PartStated, PartStyle, ResolvedTheme, RichTextLayout, TextStated, TextStyle, TitleAlign,
};

use crate::paint::{Look, look_box};
use crate::{Mapped, Unmapped, fill_of, padding_of, radius_of, stroke_color_of, stroke_width_of};

/// A Markdown [`Viewer`] that draws a document's list markers and block
/// quotes as the theme's `rich_text` states them, and gives the inline code
/// of [`RichText::style`] its look; `inner` draws every other item, and each
/// of the three where the theme states nothing of it.
///
/// - **Bullets.** In a list the viewer lays (below), a bullet is a box of
///   `rich_text.bullet`'s size
///   (`min_size`, both sides) in its fill and corners, centred on the
///   item's first line, `bullet_gap` before the item's text, where the theme
///   states its fill and both sides; else iced's own "•". Each item's text
///   stands `list_indent` in from the list's edge, the marker at the end of
///   the column before it; where `list_indent` is unstated the marker and
///   the text stand side by side, `bullet_gap` apart, inside iced's own
///   padding. A task's check box is iced's own, laid as a bullet.
/// - **Numbers.** Where the theme states `list_indent` (and the space
///   between blocks, below), a number and its
///   "." in `rich_text.number`'s font, size and colour, each iced's own
///   where unstated, in the column before the item's text, at
///   `number_align`'s side (iced's own right where unstated). The model
///   states no end of that column (limits.md, "The end of a rich-text
///   list's number column is not read"), so it ends the list's block
///   spacing (below) before the text, a nested list's as the outer one's.
///   Where
///   `list_indent` is unstated, the list is `inner`'s: the indent fixes the
///   column a number is aligned in.
/// - **Quotes.** A quote's items on `rich_text.quote`'s box, as wide as the
///   document less its margin, its padding inside, its text in
///   `quote_label`'s font, size
///   and colour; where the box states no stroke, iced's own line at its
///   leading side, which a stated stroke (none among them) replaces.
/// - **Inline code.** [`RichText::style`] lays `rich_text.code`'s fill,
///   stroke, corners and side padding and `code_label`'s font and colour
///   over iced's own. iced's `Style` takes no size for inline code: it is
///   drawn at its paragraph's size, `code_label`'s size not read.
///
/// Where the theme states the space between blocks (`rich_text.block_spacing`)
/// and a list's bullet, `bullet_gap` or `list_indent` (a numbered list:
/// `list_indent`), the viewer lays the list itself, its items, and the
/// blocks of an item, that space apart: `rich_text.layout`'s rule at the
/// document's text size where the layout is stated
/// (`RichTextLayout::block_spacing`, one block margin), else
/// `block_spacing` as stated. Where the theme states no space between
/// blocks, or none of those parts, the list is `inner`'s, unchanged, a
/// stated bullet's look too. iced lays a document from left to right alone,
/// so the parts are laid so whatever the theme's direction.
///
/// ```rust,no_run
/// use iced::widget::markdown;
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::RichText;
///
/// struct Links;
///
/// impl<'a> markdown::Viewer<'a, markdown::Uri> for Links {
///     fn on_link_click(url: markdown::Uri) -> markdown::Uri {
///         url
///     }
/// }
///
/// # fn f<'a>(
/// #     resolved: &ResolvedTheme,
/// #     theme: &iced::Theme,
/// #     items: &'a [markdown::Item],
/// # ) -> native_theme_iced::Mapped<iced::Element<'a, markdown::Uri>> {
/// let viewer = RichText::new(resolved, Links)?;
/// let settings = viewer.settings(markdown::Settings::with_style(markdown::Style::from(theme)));
/// Ok(markdown::view_with(items, settings, &viewer))
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct RichText<V> {
    inner: V,
    code: Code,
    /// The bullet's box and its `[width, height]`, where the theme states
    /// its fill and both sides.
    bullet: Option<(Look, [f32; 2])>,
    bullet_gap: Option<f32>,
    list_indent: Option<f32>,
    /// `rich_text.block_spacing`, where stated: the space between two
    /// blocks at the body font.
    block_spacing: Option<f32>,
    /// `rich_text.layout`, whose rule gives the space at another font.
    layout: Option<RichTextLayout>,
    number: Label,
    number_align: Option<Horizontal>,
    quote: Option<Quote>,
}

/// Inline code as the theme states it, each value `None` where unstated.
#[derive(Clone, Debug)]
struct Code {
    font: Option<Font>,
    color: Option<Color>,
    background: Option<Color>,
    line: Option<Color>,
    width: Option<f32>,
    radius: Option<f32>,
    /// Top, right, bottom, left.
    padding: [Option<f32>; 4],
}

/// A text's font, size and colour, each `None` where the theme states none.
#[derive(Clone, Debug)]
struct Label {
    font: Option<Font>,
    size: Option<f32>,
    color: Option<Color>,
}

/// A block quote's box and text as the theme states them.
#[derive(Clone, Debug)]
struct Quote {
    look: Look,
    label: Label,
    margin: Padding,
    padding: Padding,
    /// Whether the box states its stroke, which replaces iced's own line.
    stroked: bool,
}

impl Label {
    /// `style`'s font, size and colour, where stated: the font where the
    /// style states its family, weight or slant ([`crate::font`]).
    fn of(style: &TextStyle) -> Mapped<Self> {
        let face = TextStated::FAMILY | TextStated::WEIGHT | TextStated::STYLE;
        let font = if style.stated.intersects(face) {
            Some(crate::font(style)?)
        } else {
            None
        };
        Ok(Self {
            font,
            size: style
                .stated
                .contains(TextStated::SIZE_PX)
                .then_some(style.size_px),
            color: crate::text_color_of(style),
        })
    }

    fn is_stated(&self) -> bool {
        self.font.is_some() || self.size.is_some() || self.color.is_some()
    }
}

/// The sides `stated`, top, right, bottom, left, each `own`'s where `None`.
fn sides(stated: [Option<f32>; 4], own: Padding) -> Padding {
    let [top, right, bottom, left] = stated;
    Padding {
        top: top.unwrap_or(own.top),
        right: right.unwrap_or(own.right),
        bottom: bottom.unwrap_or(own.bottom),
        left: left.unwrap_or(own.left),
    }
}

/// A part's margin, top, right, bottom, left, each side where stated.
fn margin_of(part: &PartStyle) -> [Option<f32>; 4] {
    let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
    let m = &part.margin;
    [
        side(PartStated::MARGIN_TOP, m.top),
        side(PartStated::MARGIN_RIGHT, m.right),
        side(PartStated::MARGIN_BOTTOM, m.bottom),
        side(PartStated::MARGIN_LEFT, m.left),
    ]
}

impl<V> RichText<V> {
    /// The viewer of `r`'s rich text, `inner` drawing the rest.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme states a part in a form iced cannot draw:
    /// a fill of gradients alone, a box the painter cannot draw
    /// ([`crate::widgets::part_box`]), a text style stated in part (a family
    /// with no weight or slant) or in a slant iced has no face for, a side
    /// of the numbers this version does not know, or a
    /// `rich_text.block_spacing` that is negative or not finite.
    pub fn new(r: &ResolvedTheme, inner: V) -> Mapped<Self> {
        let rich = &r.rich_text;
        let code = &rich.code;
        let code_label = Label::of(&rich.code_label)?;
        let code = Code {
            font: code_label.font,
            color: code_label.color,
            background: fill_of(code, "rich_text.code.fill")?,
            line: stroke_color_of(code),
            width: stroke_width_of(code),
            radius: radius_of(code),
            padding: padding_of(code),
        };
        let bullet = match rich.bullet.min_size {
            [Some(width), Some(height)] if rich.bullet.stated.contains(PartStated::FILL) => Some((
                Look::of(&rich.bullet, "rich_text.bullet", None)?,
                [width, height],
            )),
            _ => None,
        };
        let number_align = rich
            .number_align
            .map(|align| match align {
                TitleAlign::Start => Ok(Horizontal::Left),
                TitleAlign::Center => Ok(Horizontal::Center),
                TitleAlign::End => Ok(Horizontal::Right),
                _ => Err(Unmapped("rich_text.number_align")),
            })
            .transpose()?;
        let quote_label = Label::of(&rich.quote_label)?;
        let quote = if rich.quote.stated == PartStated::default() && !quote_label.is_stated() {
            None
        } else {
            // iced's own quote lays its line and its items with no space
            // round them or inside.
            Some(Quote {
                look: Look::of(&rich.quote, "rich_text.quote", Some(&rich.quote_label))?,
                label: quote_label,
                margin: sides(margin_of(&rich.quote), Padding::ZERO),
                padding: sides(padding_of(&rich.quote), Padding::ZERO),
                stroked: rich.quote.stated.contains(PartStated::STROKE),
            })
        };
        Ok(Self {
            inner,
            code,
            bullet,
            bullet_gap: rich.bullet_gap,
            list_indent: rich.list_indent,
            block_spacing: rich
                .block_spacing
                .map(|space| {
                    if space.is_finite() && space >= 0.0 {
                        Ok(space)
                    } else {
                        Err(Unmapped("rich_text.block_spacing"))
                    }
                })
                .transpose()?,
            layout: rich.layout,
            number: Label::of(&rich.number)?,
            number_align,
            quote,
        })
    }

    /// `own` with its inline code in the theme's: `rich_text.code`'s fill,
    /// stroke (its colour and width), corners (one radius) and padding,
    /// `code_label`'s font and colour, each `own`'s where the theme states
    /// none. A fill stated as none is transparent, a stroke stated as none 0
    /// wide.
    #[must_use]
    pub fn style(&self, own: Style) -> Style {
        let code = &self.code;
        let highlight = own.inline_code_highlight;
        Style {
            inline_code_font: code.font.unwrap_or(own.inline_code_font),
            inline_code_color: code.color.unwrap_or(own.inline_code_color),
            inline_code_highlight: Highlight {
                background: code
                    .background
                    .map_or(highlight.background, Background::Color),
                border: Border {
                    color: code.line.unwrap_or(highlight.border.color),
                    width: code.width.unwrap_or(highlight.border.width),
                    radius: code.radius.map_or(highlight.border.radius, Into::into),
                },
            },
            inline_code_padding: sides(code.padding, own.inline_code_padding),
            ..own
        }
    }

    /// `own` for a document this viewer shows: its style as [`Self::style`]
    /// gives it, and the space between its blocks the theme's where it
    /// states `rich_text.block_spacing`, at the document's text size by
    /// `rich_text.layout`'s rule where stated (kde-breeze: one block margin,
    /// floor(pixel size / 2), between paragraphs, headings, code blocks,
    /// quotes and lists alike, K797 to K801, K834, K835); `own`'s where
    /// unstated. iced reads the same number for what this viewer does not
    /// lay itself: a bulleted list's indent where the theme states no
    /// `list_indent`, and a numbered list's gap before its text where it
    /// lays no numbers ([`Self::new`]'s lists); kde-breeze states all the
    /// lists' parts, so there it moves the space between blocks alone.
    #[must_use]
    pub fn settings(&self, own: Settings) -> Settings {
        self.list_settings(Settings {
            style: self.style(own.style),
            ..own
        })
    }

    /// Whether the viewer lays a bulleted list itself: where the theme
    /// states the space between blocks and the list's look.
    fn lays_bullets(&self) -> bool {
        self.block_spacing.is_some()
            && (self.bullet.is_some() || self.bullet_gap.is_some() || self.list_indent.is_some())
    }

    /// Whether the viewer lays a numbered list itself: where the theme
    /// states the space between blocks and the list's indent.
    fn lays_numbers(&self) -> bool {
        self.block_spacing.is_some() && self.list_indent.is_some()
    }

    /// `settings` with the space between the blocks of a list the viewer
    /// lays: `rich_text.layout`'s rule at the document's text size where it
    /// is stated (`RichTextLayout::block_spacing`), else
    /// `rich_text.block_spacing` as stated; `settings` as they are where
    /// the theme states no spacing.
    fn list_settings(&self, settings: Settings) -> Settings {
        let Some(stated) = self.block_spacing else {
            return settings;
        };
        let spacing = match self.layout {
            Some(layout) => layout.block_spacing(settings.text_size.0),
            None => stated,
        };
        Settings {
            spacing: Pixels(spacing),
            ..settings
        }
    }

    /// A list item's row: `marker` in the column before `items`, at `align`
    /// in it, `gap` before the column's end, where the theme states the
    /// list's indent; else beside them, `gap` apart.
    fn item_row<'a, Message, Renderer>(
        &self,
        marker: Element<'a, Message, Theme, Renderer>,
        align: Horizontal,
        gap: f32,
        items: Element<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced_core::text::Renderer<Font = Font> + 'a,
    {
        match self.list_indent {
            Some(indent) => row![
                container(marker)
                    .width(indent)
                    .padding(iced_core::padding::right(gap))
                    .align_x(align),
                items,
            ]
            .into(),
            None => row![marker, items].spacing(gap).into(),
        }
    }
}

impl<'a, Message, Renderer, V> Viewer<'a, Message, Theme, Renderer> for RichText<V>
where
    Message: 'a,
    Renderer: iced_core::text::Renderer<Font = Font> + 'a,
    V: Viewer<'a, Message, Theme, Renderer>,
{
    fn on_link_click(url: markdown::Uri) -> Message {
        V::on_link_click(url)
    }

    fn image(
        &self,
        settings: Settings,
        url: &'a markdown::Uri,
        title: &'a str,
        alt: &markdown::Text,
    ) -> Element<'a, Message, Theme, Renderer> {
        self.inner.image(settings, url, title, alt)
    }

    fn heading(
        &self,
        settings: Settings,
        level: &'a markdown::HeadingLevel,
        text: &'a markdown::Text,
        index: usize,
    ) -> Element<'a, Message, Theme, Renderer> {
        self.inner.heading(settings, level, text, index)
    }

    fn paragraph(
        &self,
        settings: Settings,
        text: &markdown::Text,
    ) -> Element<'a, Message, Theme, Renderer> {
        self.inner.paragraph(settings, text)
    }

    fn code_block(
        &self,
        settings: Settings,
        language: Option<&'a str>,
        code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Message, Theme, Renderer> {
        self.inner.code_block(settings, language, code, lines)
    }

    /// iced's own list (iced_widget 0.14.2 `src/markdown.rs`,
    /// `unordered_list`) with the theme's bullet, gap and indent.
    fn unordered_list(
        &self,
        settings: Settings,
        bullets: &'a [Bullet],
    ) -> Element<'a, Message, Theme, Renderer> {
        if !self.lays_bullets() {
            return self.inner.unordered_list(settings, bullets);
        }
        let blocks = self.list_settings(settings);
        let line = LineHeight::default().to_absolute(settings.text_size);
        let gap = self.bullet_gap.unwrap_or(settings.spacing.0);
        let rows = bullets.iter().map(|bullet| {
            let marker: Element<'a, Message, Theme, Renderer> = match (bullet, &self.bullet) {
                (Bullet::Point { .. }, Some((look, [width, height]))) => look_box(
                    look.clone(),
                    Space::new()
                        .width(Length::Fixed(*width))
                        .height(Length::Fixed(*height)),
                ),
                (Bullet::Point { .. }, None) => text("•").size(settings.text_size).into(),
                (Bullet::Task { done, .. }, _) => checkbox(*done).size(settings.text_size).into(),
            };
            let marker = container(marker).height(line).align_y(Vertical::Center);
            let items = markdown::view_with(bullet_items(bullet), blocks, self);
            self.item_row(marker.into(), Horizontal::Right, gap, items)
        });
        // iced's own list pads itself by the spacing at either side.
        let padding = match self.list_indent {
            Some(_) => Padding::ZERO,
            None => Padding::from([0.0, settings.spacing.0]),
        };
        column(rows).spacing(blocks.spacing).padding(padding).into()
    }

    /// iced's own list (iced_widget 0.14.2 `src/markdown.rs`,
    /// `ordered_list`) with the theme's numbers, their side and the indent.
    fn ordered_list(
        &self,
        settings: Settings,
        start: u64,
        bullets: &'a [Bullet],
    ) -> Element<'a, Message, Theme, Renderer> {
        if !self.lays_numbers() {
            return self.inner.ordered_list(settings, start, bullets);
        }
        let blocks = self.list_settings(settings);
        let size = self.number.size.map_or(settings.text_size, Pixels);
        let font = self.number.font.unwrap_or(settings.style.font);
        let align = self.number_align.unwrap_or(Horizontal::Right);
        let rows = bullets.iter().zip(start..).map(|(bullet, number)| {
            let label = text(format!("{number}."))
                .font(font)
                .size(size)
                .wrapping(Wrapping::None);
            let label = match self.number.color {
                Some(color) => label.color(color),
                None => label,
            };
            let items = markdown::view_with(bullet_items(bullet), blocks, self);
            self.item_row(label.into(), align, blocks.spacing.0, items)
        });
        column(rows).spacing(blocks.spacing).into()
    }

    /// iced's own quote (iced_widget 0.14.2 `src/markdown.rs`, `quote`) on
    /// the theme's box, in its text.
    fn quote(
        &self,
        settings: Settings,
        contents: &'a [Item],
    ) -> Element<'a, Message, Theme, Renderer> {
        let Some(quote) = &self.quote else {
            return self.inner.quote(settings, contents);
        };
        let settings = Settings {
            text_size: quote.label.size.map_or(settings.text_size, Pixels),
            style: Style {
                font: quote.label.font.unwrap_or(settings.style.font),
                ..settings.style
            },
            ..settings
        };
        let body = column(
            contents
                .iter()
                .enumerate()
                .map(|(index, content)| markdown::item(self, settings, content, index)),
        )
        .spacing(settings.spacing.0);
        let body: Element<'a, Message, Theme, Renderer> = if quote.stroked {
            body.into()
        } else {
            row![rule::vertical(4), body]
                .height(Length::Shrink)
                .spacing(settings.spacing.0)
                .into()
        };
        let boxed = look_box(
            quote.look.clone(),
            container(body).padding(quote.padding).width(Length::Fill),
        );
        container(boxed)
            .padding(quote.margin)
            .width(Length::Fill)
            .into()
    }

    fn rule(&self, settings: Settings) -> Element<'a, Message, Theme, Renderer> {
        self.inner.rule(settings)
    }

    fn table(
        &self,
        settings: Settings,
        columns: &'a [markdown::Column],
        rows: &'a [markdown::Row],
    ) -> Element<'a, Message, Theme, Renderer> {
        self.inner.table(settings, columns, rows)
    }
}

/// The items of a list item, a bullet point's or a task's.
fn bullet_items(bullet: &Bullet) -> &[Item] {
    match bullet {
        Bullet::Point { items } | Bullet::Task { items, .. } => items,
    }
}

#[cfg(test)]
mod tests;
