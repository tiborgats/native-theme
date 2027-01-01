use iced_core::{Layout, Rectangle, Size};
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::near;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

/// A viewer that draws every item as iced's own.
struct Plain;

impl<'a> Viewer<'a, ()> for Plain {
    fn on_link_click(_url: markdown::Uri) {}
}

/// The window's width.
const WIDTH: f32 = 400.0;

/// `items` as `viewer` draws them in `r`'s rich text, at the body's size, on
/// a window 400 wide.
fn drawn<'a>(
    r: &ResolvedTheme,
    viewer: &RichText<Plain>,
    items: &'a [Item],
) -> Result<Window<'a>, String> {
    let style = viewer.style(Style::from(&Theme::Light));
    let settings = Settings::with_text_size(r.typography.body.size_px, style);
    let element: El<'a> = markdown::view_with(items, settings, viewer);
    Window::new(element, Size::new(WIDTH, 300.0))
}

/// The `nth` child of `layout`.
fn child(layout: Layout<'_>, nth: usize) -> Result<Layout<'_>, String> {
    layout
        .children()
        .nth(nth)
        .ok_or(format!("no child {nth} of {:?}", layout.bounds()))
}

/// The rows of the document's first block, a list: each item's marker and
/// its items.
fn list_rows(window: &Window<'_>) -> Result<Vec<(Rectangle, Rectangle)>, String> {
    let list = child(Layout::new(&window.node), 0)?;
    list.children()
        .map(|row| Ok((child(child(row, 0)?, 0)?.bounds(), child(row, 1)?.bounds())))
        .collect()
}

/// Every box laid out under `layout`, `layout`'s own first.
fn boxes(layout: Layout<'_>, out: &mut Vec<Rectangle>) {
    out.push(layout.bounds());
    for child in layout.children() {
        boxes(child, out);
    }
}

/// kde-breeze's bullet (kde-more.md K743): a disc 6 x 6 in the view's
/// Text, centred on the item's first line, its right edge 3 before the
/// item's text, which stands 40 in from the list's edge.
#[test]
fn a_bullet_is_qt_s_disc_3_before_its_text() -> TestResult {
    let r = kde();
    let viewer = RichText::new(&r, Plain)?;
    let items: Vec<Item> = markdown::parse("- a\n- b").collect();
    let mut window = drawn(&r, &viewer, &items)?;
    let rows = list_rows(&window)?;
    assert_eq!(rows.len(), 2);
    let line = LineHeight::default()
        .to_absolute(Pixels(r.typography.body.size_px))
        .0;
    let ink = crate::fill_of(&r.rich_text.bullet, "fill")?.ok_or("no bullet fill")?;
    let pixels = window.shot(1.0);
    for (marker, items) in rows {
        // The marker's box is the line's, the disc centred in it.
        let line_box = marker;
        assert_eq!(items.x, 40.0, "the item's text at the indent");
        assert_eq!(line_box.height, line);
        let disc = Rectangle {
            x: items.x - 3.0 - 6.0,
            y: line_box.center_y() - 3.0,
            width: 6.0,
            height: 6.0,
        };
        let at = |x: f32, y: f32| window.pixel(&pixels, 1.0, x as u32, y as u32);
        let (cx, cy) = (disc.center_x(), disc.center_y());
        assert!(
            near(at(cx, cy), ink, 1.0),
            "the disc's middle at ({cx}, {cy}): {:?}",
            at(cx, cy)
        );
        // Nothing inked between the disc and the text, nor before the disc.
        let ground = Some([255, 255, 255]);
        for x in [disc.x - 2.0, disc.x + disc.width + 1.0] {
            assert_eq!(at(x, cy), ground, "ink at x {x} beside the disc");
        }
    }
    Ok(())
}

/// The disc's own box: a 6 x 6 box, its right edge 3 before the item's
/// text, centred on the line (kde-more.md K743).
#[test]
fn a_bullet_s_box_is_6_by_6_at_its_gap() -> TestResult {
    let r = kde();
    let viewer = RichText::new(&r, Plain)?;
    let items: Vec<Item> = markdown::parse("- a").collect();
    let window = drawn(&r, &viewer, &items)?;
    let list = child(Layout::new(&window.node), 0)?;
    let row = child(list, 0)?;
    let line_box = child(child(row, 0)?, 0)?;
    let disc = child(line_box, 0)?.bounds();
    let text = child(row, 1)?.bounds();
    assert_eq!((disc.width, disc.height), (6.0, 6.0));
    assert_eq!(disc.x + disc.width + 3.0, text.x);
    assert_eq!(disc.center_y(), line_box.bounds().center_y());
    Ok(())
}

/// kde-breeze's numbers (kde-more.md K744) end on one column, "10."
/// starting further left than "8.", each item's text 40 in from the list's
/// edge.
#[test]
fn numbers_end_on_one_column() -> TestResult {
    let r = kde();
    let viewer = RichText::new(&r, Plain)?;
    let items: Vec<Item> = markdown::parse("8. x\n9. y\n10. z").collect();
    let window = drawn(&r, &viewer, &items)?;
    let rows = list_rows(&window)?;
    assert_eq!(rows.len(), 3);
    let ends: Vec<f32> = rows
        .iter()
        .map(|(number, _)| number.x + number.width)
        .collect();
    assert!(
        ends.iter().all(|end| (end - ends[0]).abs() < 0.01),
        "the numbers' ends: {ends:?}"
    );
    let (eight, ten) = (rows[0].0, rows[2].0);
    assert!(ten.x < eight.x, "10. at {}, 8. at {}", ten.x, eight.x);
    for (_, items) in &rows {
        assert_eq!(items.x, 40.0, "the item's text at the indent");
    }
    Ok(())
}

/// kde-breeze's quote (kde-more.md K745): its text 40 in from either edge,
/// no line and no fill, where iced's own quote draws a line at its left.
#[test]
fn a_quote_is_indented_40_with_no_line() -> TestResult {
    let items: Vec<Item> = markdown::parse("> quote").collect();
    let r = kde();
    let viewer = RichText::new(&r, Plain)?;
    let mut window = drawn(&r, &viewer, &items)?;
    let quote = child(child(Layout::new(&window.node), 0)?, 0)?.bounds();
    assert_eq!(quote.x, 40.0);
    assert_eq!(quote.x + quote.width, WIDTH - 40.0);
    let ground = Some([255, 255, 255]);
    let inked = |window: &mut Window<'_>, quote: Rectangle| {
        let pixels = window.shot(1.0);
        (0..quote.x as u32).any(|x| {
            (quote.y as u32..(quote.y + quote.height) as u32)
                .any(|y| window.pixel(&pixels, 1.0, x, y) != ground)
        })
    };
    assert!(!inked(&mut window, quote), "ink before the quote's text");

    // The same document where the theme states no quote: iced's line at x 0.
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let viewer = RichText::new(&adwaita, Plain)?;
    let mut window = drawn(&adwaita, &viewer, &items)?;
    let line = Rectangle {
        x: 4.0,
        ..child(Layout::new(&window.node), 0)?.bounds()
    };
    assert!(inked(&mut window, line), "no line of iced's own quote");
    Ok(())
}

/// kde-breeze's inline code (kde-more.md K746): the fixed font in Text, no
/// fill, no frame and no padding at its sides.
#[test]
fn inline_code_is_the_fixed_font_with_no_box() -> TestResult {
    let r = kde();
    let viewer = RichText::new(&r, Plain)?;
    let own = Style::from(&Theme::Light);
    let style = viewer.style(own);
    assert_eq!(
        style.inline_code_font,
        crate::font(&r.rich_text.code_label)?
    );
    assert_eq!(
        Some(style.inline_code_color),
        crate::text_color_of(&r.rich_text.code_label)
    );
    assert_eq!(
        style.inline_code_highlight.background,
        Background::Color(Color::TRANSPARENT)
    );
    assert_eq!(style.inline_code_highlight.border.width, 0.0);
    let padding = style.inline_code_padding;
    assert_eq!((padding.left, padding.right), (0.0, 0.0));
    // Top and bottom unstated: iced's own.
    let iced = own.inline_code_padding;
    assert_eq!((padding.top, padding.bottom), (iced.top, iced.bottom));
    assert_eq!(style.font, own.font, "the text's font is not rich text's");
    Ok(())
}

/// The `nth` row of the document's first block, a list.
fn list_row(window: &Window<'_>, nth: usize) -> Result<Rectangle, String> {
    Ok(child(child(Layout::new(&window.node), 0)?, nth)?.bounds())
}

/// `RichText::settings` spaces a document's blocks by the theme's block
/// spacing at its text size (K797, K834, K835: two paragraphs, a heading
/// and a paragraph, one block margin apart), its style as
/// `RichText::style`'s; a theme that states none keeps iced's spacing.
#[test]
fn the_documents_blocks_stand_the_themes_spacing_apart() -> TestResult {
    let r = kde();
    let layout = r.rich_text.layout.ok_or("no rich text layout")?;
    let viewer = RichText::new(&r, Plain)?;
    for size in [r.typography.body.size_px, 20.0] {
        let own = Settings::with_text_size(size, Style::from(&Theme::Light));
        let settings = viewer.settings(own);
        assert_eq!(settings.spacing.0, layout.block_spacing(size), "at {size}");
        assert_eq!(
            format!("{:?}", settings.style),
            format!("{:?}", viewer.style(own.style))
        );
        for document in ["a\n\nb", "# a\n\nb"] {
            let items: Vec<Item> = markdown::parse(document).collect();
            let element: El<'_> = markdown::view_with(&items, settings, &viewer);
            let window = Window::new(element, Size::new(WIDTH, 300.0))?;
            let column = Layout::new(&window.node);
            let (a, b) = (child(column, 0)?.bounds(), child(column, 1)?.bounds());
            assert_eq!(
                b.y - (a.y + a.height),
                layout.block_spacing(size),
                "{document:?} at {size}"
            );
        }
    }
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.rich_text.block_spacing = None;
    r.rich_text.layout = None;
    let own = Settings::with_text_size(14.0, Style::from(&Theme::Light));
    assert_eq!(RichText::new(&r, Plain)?.settings(own).spacing, own.spacing);
    Ok(())
}

/// kde-breeze's lists (kde-more.md K797 to K801): their items, and the
/// blocks of an item, stand one block margin apart, half the font's pixel
/// size rounded down, at the body's size `rich_text.block_spacing` and at
/// another size `rich_text.layout`'s rule.
#[test]
fn list_items_stand_one_block_margin_apart() -> TestResult {
    let r = kde();
    let stated = r.rich_text.block_spacing.ok_or("no block spacing")?;
    let layout = r.rich_text.layout.ok_or("no rich text layout")?;
    assert_eq!(layout.block_spacing(r.typography.body.size_px), stated);
    let viewer = RichText::new(&r, Plain)?;
    let style = viewer.style(Style::from(&Theme::Light));
    for (document, size) in [
        ("- a\n- b", r.typography.body.size_px),
        ("1. a\n2. b", r.typography.body.size_px),
        ("- a\n- b", 20.0),
        ("1. a\n2. b", 20.0),
    ] {
        let items: Vec<Item> = markdown::parse(document).collect();
        let element: El<'_> =
            markdown::view_with(&items, Settings::with_text_size(size, style), &viewer);
        let window = Window::new(element, Size::new(WIDTH, 300.0))?;
        let (first, second) = (list_row(&window, 0)?, list_row(&window, 1)?);
        let space = second.y - (first.y + first.height);
        assert_eq!(space, layout.block_spacing(size), "{document:?} at {size}");
    }
    // At 20 px the rule gives 10 (floor(20 / 2)).
    assert_eq!(layout.block_spacing(20.0), 10.0);

    // An item's two blocks.
    let items: Vec<Item> = markdown::parse("- a\n\n  b\n- c").collect();
    let window = drawn(&r, &viewer, &items)?;
    let blocks = child(child(child(Layout::new(&window.node), 0)?, 0)?, 1)?;
    let (a, b) = (child(blocks, 0)?.bounds(), child(blocks, 1)?.bounds());
    assert_eq!(b.y - (a.y + a.height), stated, "an item's blocks");
    Ok(())
}

/// Where the theme states a bullet's look but no space between blocks, the
/// list is iced's own, unchanged: the boxes the inner viewer lays.
#[test]
fn a_list_of_no_stated_spacing_is_the_inner_viewer_s() -> TestResult {
    let mut r = kde();
    r.rich_text.block_spacing = None;
    assert!(r.rich_text.bullet.stated.contains(PartStated::FILL));
    assert!(r.rich_text.list_indent.is_some());
    let viewer = RichText::new(&r, Plain)?;
    let style = viewer.style(Style::from(&Theme::Light));
    let items: Vec<Item> = markdown::parse("- a\n- b\n\n1. x\n2. y").collect();
    let themed = drawn(&r, &viewer, &items)?;
    let settings = Settings::with_text_size(r.typography.body.size_px, style);
    let plain: El<'_> = markdown::view_with(&items, settings, &Plain);
    let plain = Window::new(plain, Size::new(WIDTH, 300.0))?;
    let (mut a, mut b) = (Vec::new(), Vec::new());
    boxes(Layout::new(&themed.node), &mut a);
    boxes(Layout::new(&plain.node), &mut b);
    assert_eq!(a, b);
    Ok(())
}

/// A space between blocks stated negative or not finite is reported, not
/// read as unstated.
#[test]
fn a_bad_block_spacing_is_unmapped() {
    for bad in [-1.0, f32::NAN, f32::INFINITY] {
        let mut r = kde();
        r.rich_text.block_spacing = Some(bad);
        assert_eq!(
            RichText::new(&r, Plain).err(),
            Some(Unmapped("rich_text.block_spacing")),
            "{bad}"
        );
    }
}

/// Where the theme states no rich text (adwaita), the viewer draws every
/// item as its inner one and leaves iced's own inline code.
#[test]
fn unstated_rich_text_is_the_inner_viewer_s() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let viewer = RichText::new(&r, Plain)?;
    let own = Style::from(&Theme::Light);
    assert_eq!(viewer.style(own), own);
    let document = "- a\n- b\n\n1. x\n2. y\n\n> quote\n\nsome `code` here";
    let items: Vec<Item> = markdown::parse(document).collect();
    let themed = drawn(&r, &viewer, &items)?;
    let settings = Settings::with_text_size(r.typography.body.size_px, own);
    let plain: El<'_> = markdown::view_with(&items, settings, &Plain);
    let plain = Window::new(plain, Size::new(WIDTH, 300.0))?;
    let (mut a, mut b) = (Vec::new(), Vec::new());
    boxes(Layout::new(&themed.node), &mut a);
    boxes(Layout::new(&plain.node), &mut b);
    assert_eq!(a, b);
    Ok(())
}
