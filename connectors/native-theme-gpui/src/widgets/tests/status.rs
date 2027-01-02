//! G17's tests (0.8.3 spec, the gpui part): the group box's styles, the
//! message, the tag, the badge, the breadcrumb and the sidebar, read from
//! the painted scene on both engines.

use gpui_component::group_box::GroupBox;
use gpui_component::{ActiveTheme as _, StyledExt as _};
use native_theme::{Direction, ResolvedTheme, StatusKind};

use super::button::{away, check_frame as check_body, quads_on, quads_within, same, settle};
use super::dimmed::laid_over;
use super::*;
use crate::widgets::{
    Badge, Breadcrumb, BreadcrumbItem, Message, SIDEBAR_WIDTH, Sidebar, SidebarItem, Tag,
};

const KINDS: [(StatusKind, &str); 4] = [
    (StatusKind::Information, "info"),
    (StatusKind::Success, "success"),
    (StatusKind::Warning, "warning"),
    (StatusKind::Error, "error"),
];

fn kde(ctx: &ThemeContext) -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, ctx)
}

fn schemes() -> [ThemeContext; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
}

/// `name`'s box, named by its debug selector.
fn named(name: &str) -> impl Fn() -> String + use<> {
    let name = name.to_owned();
    move || name.clone()
}

fn hover(cx: &mut VisualTestContext, at: Bounds<Pixels>) {
    cx.simulate_mouse_move(at.center(), None, Modifiers::default());
    settle(cx);
}

/// Every part of G17 in one page 400 wide.
fn page() -> Build {
    Box::new(|_, _| {
        div()
            .w(px(380.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .children(KINDS.map(|(kind, name)| Message::new(name, kind, "Text")))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(Tag::new("rest", "Tag").on_click(|_, _, _| {}))
                    .child(
                        Tag::new("checked", "Tag")
                            .selected(true)
                            .on_click(|_, _, _| {}),
                    ),
            )
            .child(div().flex().gap(px(8.)).children(KINDS.map(|(kind, name)| {
                div()
                    .debug_selector(named(&format!("badge-{name}")))
                    .child(Badge::new(kind).label("New"))
            })))
            .child(
                Breadcrumb::new("path")
                    .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
                    .child(BreadcrumbItem::new("Docs").on_click(|_, _, _| {}))
                    .child("Here"),
            )
            .into_any_element()
    })
}

/// Each part's box is its theme's at its state, light and dark: a message
/// and a badge of every kind, a tag at rest, hovered, pressed and checked,
/// the breadcrumb's bar and an item at rest and hovered.
#[gpui::test]
fn each_new_part_paints_its_fill_line_corners_and_text(cx: &mut TestAppContext) {
    const NONE: WidgetState = WidgetState::NONE;
    const HOVER: WidgetState = WidgetState::HOVER;
    const PRESSED: WidgetState = WidgetState::PRESSED;
    const CHECKED: WidgetState = WidgetState::CHECKED;
    for ctx in schemes() {
        let r = kde(&ctx);
        let cx = window_with_preset_resolved(cx, &r, page());
        away(cx);
        for ((kind, name), badge) in KINDS.into_iter().zip([
            "badge-info",
            "badge-success",
            "badge-warning",
            "badge-error",
        ]) {
            let b = bounds(cx, name);
            check_body(cx, b, &r.message.container(kind), 1.0, name);
            assert_eq!(b.size, gpui::size(px(380.), px(32.)), "{name}: 22 in 4 + 1");
            let text = bounds(cx, "native-message-text");
            assert_eq!(text.size.height, px(18.), "one body line");
            let b = bounds(cx, badge);
            check_body(cx, b, &r.badge.container(kind), 1.0, badge);
            assert_eq!(b.size.height, px(23.), "{badge}");
            assert!(
                quads_on(cx, b)
                    .iter()
                    .any(|q| q.corner_radii.top_left.0 * 2.0 >= q.bounds.size.height.0 - 1.0),
                "{badge} is a pill"
            );
        }
        for (name, rest) in [("rest", NONE), ("checked", CHECKED)] {
            let b = bounds(cx, name);
            assert_eq!(b.size.height, px(28.), "{name}");
            check_body(cx, b, &r.tag.container(rest), 1.0, name);
            hover(cx, b);
            check_body(cx, b, &r.tag.container(rest | HOVER), 1.0, name);
            let at = press(cx, name);
            settle(cx);
            let pressed = rest | HOVER | PRESSED;
            check_body(cx, b, &r.tag.container(pressed), 1.0, name);
            release(cx, at);
            away(cx);
        }
        let bar = bounds(cx, "path");
        assert_eq!(bar.size.height, px(32.), "the bar's least height");
        check_body(cx, bar, &r.breadcrumb.container(NONE), 1.0, "bar");
        let item = bounds(cx, "native-crumb-1");
        check_body(cx, item, &r.breadcrumb.item(NONE), 1.0, "item");
        hover(cx, item);
        check_body(cx, item, &r.breadcrumb.item(HOVER), 1.0, "hovered item");
        check_body(cx, bar, &r.breadcrumb.container(HOVER), 1.0, "hovered bar");
        let rooms = [bounds(cx, "native-crumb-0"), bounds(cx, "native-crumb-1")];
        assert_eq!(
            rooms[1].left() - rooms[0].right(),
            px(16.),
            "the arrow's room"
        );
    }
}

/// The text of each part is in its theme's colour, read from the glyphs,
/// which GPUI Fast alone gives a test.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn each_new_parts_text_takes_its_colour(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    for ctx in schemes() {
        let r = kde(&ctx);
        let cx = window_with_preset_resolved(&mut app, &r, page());
        away(cx);
        let colour = |t: &native_theme::TextStyle| crate::text_color_of(t);
        for (selector, want) in [
            ("error", colour(&r.message.label(StatusKind::Error))),
            (
                "badge-info",
                colour(&r.badge.label(StatusKind::Information)),
            ),
            ("badge-success", colour(&r.badge.label(StatusKind::Success))),
            ("badge-warning", colour(&r.badge.label(StatusKind::Warning))),
            ("badge-error", colour(&r.badge.label(StatusKind::Error))),
            ("rest", colour(&r.tag.label(WidgetState::NONE))),
            ("checked", colour(&r.tag.label(WidgetState::CHECKED))),
            (
                "native-crumb-2",
                colour(&r.breadcrumb.item_label(WidgetState::SELECTED)),
            ),
        ] {
            let b = match selector {
                "error" => bounds(cx, "native-message-text"),
                other => bounds(cx, other),
            };
            let glyphs: Vec<_> = cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .collect()
            });
            assert!(
                !glyphs.is_empty() && glyphs.iter().all(|(_, c)| Some(*c) == want),
                "{selector} in {want:?}: {glyphs:?}"
            );
            if selector == "native-crumb-2" {
                assert!(
                    glyphs.iter().all(|(g, _)| g.size.height.0 == 2.0),
                    "the last item is bold"
                );
            }
        }
    }
}

/// A group box drawn by gpui-component with the theme's styles.
fn group_box(r: &ResolvedTheme, titled: bool) -> Build {
    let styles = crate::geometry::group_box(r);
    assert!(styles.is_ok(), "{:?}", styles.as_ref().err());
    Box::new(move |_, _| {
        let Ok(styles) = &styles else {
            return div().into_any_element();
        };
        let content = if titled {
            &styles.content
        } else {
            &styles.content_untitled
        };
        let group = GroupBox::new()
            .refine_style(&styles.root)
            .title_style(styles.title.clone())
            .content_style(content.clone());
        let group = if titled {
            group.title(div().debug_selector(|| "title".into()).child("Title"))
        } else {
            group
        };
        div()
            .w(px(200.))
            .debug_selector(|| "box".into())
            .child(
                group.child(
                    div()
                        .debug_selector(|| "content".into())
                        .h(px(18.))
                        .child("Text"),
                ),
            )
            .into_any_element()
    })
}

/// The frame goes round the title and the content (K112 to K114): the
/// title 5 under the line and centred in it, the content 10 under the
/// title and 7 from the line, the box 60 high.
#[gpui::test]
fn the_group_box_title_stands_inside_its_frame_centred(cx: &mut TestAppContext) {
    for ctx in schemes() {
        let r = kde(&ctx);
        let cx = window_with_preset_resolved(cx, &r, group_box(&r, true));
        let frame = bounds(cx, "box");
        check_body(
            cx,
            frame,
            &r.group_box.container(WidgetState::NONE),
            1.0,
            "box",
        );
        assert_eq!(frame.size.height, px(60.));
        let title = bounds(cx, "title");
        assert_eq!(title.top() - frame.top(), px(1. + 5.));
        assert_eq!(title.size.height, px(18.));
        assert_eq!(title.center().x, frame.center().x);
        assert_eq!(
            crate::geometry::group_box(&r).map(|s| s.title.text.text_align),
            Ok(Some(gpui::TextAlign::Center))
        );
        let content = bounds(cx, "content");
        assert_eq!(content.top() - title.bottom(), px(10.));
        assert_eq!(content.left() - frame.left(), px(1. + 7.));
        assert_eq!(frame.bottom() - content.bottom(), px(7. + 1.));
    }
}

/// Without a title the content has the container's padding on every side.
#[gpui::test]
fn the_untitled_content_is_padded_on_four_sides(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, group_box(&r, false));
    let (frame, content) = (bounds(cx, "box"), bounds(cx, "content"));
    for (side, by) in [
        ("top", content.top() - frame.top()),
        ("left", content.left() - frame.left()),
        ("right", frame.right() - content.right()),
        ("bottom", frame.bottom() - content.bottom()),
    ] {
        assert_eq!(by, px(8.), "{side}");
    }
}

/// `title_align` in the theme's reading direction, what an unstated group
/// box and one without a title's distances give.
#[test]
fn the_group_box_styles_follow_what_is_stated() {
    use gpui::{StyleRefinement, TextAlign};
    use native_theme::TitleAlign;
    let align = |align: Option<TitleAlign>, direction| {
        let mut r = kde(&ThemeContext::light().with_direction(direction));
        r.group_box.title_align = align;
        crate::geometry::group_box(&r).map(|s| s.title.text.text_align)
    };
    for (stated, ltr, rtl) in [
        (None, None, None),
        (
            Some(TitleAlign::Start),
            Some(TextAlign::Left),
            Some(TextAlign::Right),
        ),
        (
            Some(TitleAlign::End),
            Some(TextAlign::Right),
            Some(TextAlign::Left),
        ),
        (
            Some(TitleAlign::Center),
            Some(TextAlign::Center),
            Some(TextAlign::Center),
        ),
    ] {
        assert_eq!(align(stated, Direction::Ltr), Ok(ltr), "{stated:?}");
        assert_eq!(align(stated, Direction::Rtl), Ok(rtl), "{stated:?}");
    }
    let mut r = kde(&ThemeContext::light());
    r.group_box.title_padding = None;
    let styles = crate::geometry::group_box(&r);
    assert!(styles.is_ok_and(|s| {
        s.content == s.content_untitled && s.title.margin == StyleRefinement::default().margin
    }));
    let bare = preset_resolved(Preset::Ios13, &ThemeContext::light());
    let none = StyleRefinement::default();
    let styles = crate::geometry::group_box(&bare);
    assert!(styles.is_ok_and(|s| {
        [&s.root, &s.title, &s.content, &s.content_untitled]
            .iter()
            .all(|s| **s == none)
    }));
}

/// A title whose colour alone is stated (macOS', measured/macos-rows.md
/// MAC-60.23) takes that colour, and its font stays gpui-component's;
/// without the mend the whole group box is refused at
/// `group_box.title(NONE)`.
#[test]
fn a_group_box_title_of_a_colour_alone_keeps_the_components_font() {
    use native_theme::TextStated;
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for ctx in schemes() {
            let r = preset_resolved(preset, &ctx);
            let title = r.group_box.title(WidgetState::NONE);
            let size = title.stated.contains(TextStated::SIZE_PX);
            assert!(
                (TextStated::COLOR | TextStated::SIZE_PX).contains(title.stated),
                "{preset:?}: the title states more than its colour and size"
            );
            let styles = crate::geometry::group_box(&r);
            assert!(styles.is_ok(), "{preset:?}: {:?}", styles.as_ref().err());
            let Ok(styles) = styles else { continue };
            let text = styles.title.text;
            assert_eq!(text.color, Some(crate::hsla(title.color)), "{preset:?}");
            assert_eq!(
                (text.font_family, text.font_size, text.font_weight),
                (None, size.then(|| px(title.size_px).into()), None),
                "{preset:?}"
            );
        }
    }
}

/// macOS 15's and 26's titles stand on the frame, which begins right under
/// the title's line, or 2 inside it, from `title_padding.left` on
/// (macos-rows.md MAC-CTL-13.1, 13.2); the content keeps the container's
/// padding of 5. Read as a title inside, the frame goes round it.
#[gpui::test]
fn a_title_above_stands_on_its_frame(cx: &mut TestAppContext) {
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let around = r.group_box.title_padding.expect("a stated padding");
        let container = r.group_box.container(WidgetState::NONE);
        let line = crate::stroke_width_of(&container).unwrap_or_default();
        let cx = window_with_preset_resolved(cx, &r, group_box(&r, true));
        let (whole, title) = (bounds(cx, "box"), bounds(cx, "title"));
        let content = bounds(cx, "content");
        assert_eq!(title.top(), whole.top(), "{preset:?}");
        assert_eq!(title.left() - whole.left(), px(around.left), "{preset:?}");
        let top = title.bottom() + px(around.bottom);
        let frame = Bounds::from_corners(gpui::point(whole.left(), top), whole.bottom_right());
        let gap = f32::from(content.top() - frame.top());
        let want = line + container.padding.top;
        assert!((gap - want).abs() <= 0.5, "{preset:?}: {gap}, not {want}");
        let drawn = quads_on(cx, frame);
        assert!(!drawn.is_empty(), "{preset:?}: the frame under the title");
    }
}

/// `Tag`'s and a status `Tag`'s styles are the theme's parts', and nothing
/// where the theme states none.
#[gpui::test]
fn component_tags_take_the_themes_tag_and_badge(cx: &mut TestAppContext) {
    use gpui_component::tag::Tag as Upstream;
    let r = kde(&ThemeContext::light());
    let styles = [
        crate::geometry::tag(&r),
        crate::geometry::status_tag(&r, StatusKind::Warning),
    ];
    let shown = styles.clone();
    let cx =
        window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                div()
                    .flex()
                    .items_start()
                    .children(shown.iter().flatten().zip(["plain", "status"]).map(
                        |(style, name)| {
                            div()
                                .debug_selector(named(name))
                                .child(Upstream::secondary().child("Tag").refine_style(style))
                        },
                    ))
                    .into_any_element()
            }),
        );
    for (style, what) in styles.iter().zip(["tag", "status"]) {
        assert_eq!(style.as_ref().err(), None, "{what}");
    }
    let (plain, status) = (bounds(cx, "plain"), bounds(cx, "status"));
    assert_eq!(plain.size.height, px(28.));
    assert_eq!(status.size.height, px(23.));
    // gpui-component draws its tag as one quad, whose fill runs under the
    // whole line wherever the theme ends it.
    let as_one_quad = |mut part: native_theme::PartStyle| {
        if let native_theme::Stroke::Uniform { align, .. } = &mut part.stroke {
            *align = native_theme::StrokeAlign::Inside;
        }
        part
    };
    let tag = as_one_quad(r.tag.container(WidgetState::NONE));
    check_body(cx, plain, &tag, 1.0, "tag");
    let badge = as_one_quad(r.badge.container(StatusKind::Warning));
    check_body(cx, status, &badge, 1.0, "status");
    let bare = preset_resolved(Preset::Ios13, &ThemeContext::light());
    let none = gpui::StyleRefinement::default();
    for style in [
        crate::geometry::tag(&bare),
        crate::geometry::status_tag(&bare, StatusKind::Error),
        crate::geometry::sidebar(&bare, px(1000.)),
    ] {
        assert_eq!(style, Ok(none.clone()));
    }
}

#[cfg(all(target_os = "linux", feature = "system-icons"))]
mod icons {
    use native_theme::icons::{IconData, IconRole};

    use super::*;
    use crate::icon_fixture::{Child, in_child, run, write_scalable_theme};

    const EMBLEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><path fill="#3daee9" d="M0 0h22v22H0z"/><path fill="#fcfcfc" d="M9 9h4v9H9z"/></svg>"##;
    const DIALOG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><path fill="#da4453" d="M0 0h22v22H0z"/></svg>"##;

    /// A message's icon is the emblem where the icon theme has one, else
    /// the dialog's, at the stated size and as an image, so in its own
    /// colours.
    #[gpui::test]
    fn a_messages_icon_keeps_its_own_colours(cx: &mut TestAppContext) {
        const NAME: &str = "widgets::tests::status::icons::a_messages_icon_keeps_its_own_colours";
        if !in_child() {
            let ran = run(NAME, Child::kde("both"), |icons| {
                let both = [
                    ("emblem-information", EMBLEM),
                    ("dialog-information", DIALOG),
                ];
                write_scalable_theme(icons, "both", &both)?;
                write_scalable_theme(icons, "dialogs", &both[1..])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        for (theme, own) in [("both", "#3daee9"), ("dialogs", "#da4453")] {
            let mut r = kde(&ThemeContext::light());
            r.icons.theme = Some(theme.to_owned().into());
            let loaded = crate::icons::themed_role_data(&r, IconRole::MessageInfo, Some(22));
            assert!(
                matches!(&loaded, Some(IconData::Svg(svg))
                    if String::from_utf8_lossy(svg).contains(own)),
                "{theme}: {loaded:?}"
            );
            let cx = window_with_preset_resolved(
                cx,
                &r,
                Box::new(|_, _| {
                    Message::new("m", StatusKind::Information, "Text").into_any_element()
                }),
            );
            let message = bounds(cx, "m");
            let icon = bounds(cx, "native-icon-message-info");
            assert_eq!(icon.size, gpui::size(px(22.), px(22.)));
            assert_eq!(icon.left() - message.left(), px(1. + 8.));
            assert_eq!(icon.center().y, message.center().y);
            let text = bounds(cx, "native-message-text");
            assert_eq!(text.left() - icon.right(), px(8.));
            #[cfg(all(feature = "gpui-fast", feature = "svg-rasterize"))]
            {
                redraw(cx);
                let images = cx.update(|window, _| {
                    let b = icon.scale(window.scale_factor());
                    scene_read::scene_images(window)
                        .into_iter()
                        .filter(|(at, _)| b.contains(&at.center()))
                        .count()
                });
                assert_eq!(images, 1, "{theme}: an image, not a mask");
            }
        }
    }

    /// A message's icon in its own colours is drawn as `message.icon`
    /// states: in the grey of each colour, at its opacity (K224's rule).
    #[test]
    fn a_messages_icon_takes_its_stated_greys_and_opacity() {
        use native_theme::{
            Color, IconPatch, IconRenderingMode, MessageRule, Paint, PartPatch, ThemePatch,
        };

        use super::super::disabled::{no_gpu, pixels};
        const NAME: &str =
            "widgets::tests::status::icons::a_messages_icon_takes_its_stated_greys_and_opacity";
        if no_gpu() {
            return;
        }
        if !in_child() {
            let ran = run(NAME, Child::kde("dialogs"), |icons| {
                write_scalable_theme(icons, "dialogs", &[("dialog-information", DIALOG)])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let white = Color::from_srgb8(0xff, 0xff, 0xff, 0xff);
        let red = Color::from_srgb8(0xda, 0x44, 0x53, 0xff);
        let grey = native_theme::icons::gray(red).to_srgb8()[0];
        let want = ((u16::from(grey) + 0xff) as f32 / 2.0).round() as u8;
        let drawn = |greys: bool| {
            let mut r = kde(&ThemeContext::light());
            r.icons.theme = Some("dialogs".to_owned().into());
            let icon = IconPatch::new()
                .rendering_mode(IconRenderingMode::Grayscale)
                .opacity(0.5);
            let rule = MessageRule::new().container(PartPatch::new().fill(Paint::Solid(white)));
            r.apply_patch(&ThemePatch::new().message(match greys {
                true => rule.icon(icon),
                false => rule,
            }));
            let at = pixels(
                &r,
                false,
                None,
                Box::new(|_, _| Message::new("m", StatusKind::Information, "").into_any_element()),
            );
            // The icon's middle column, 1 + 8 + 11 from the message's edge.
            (0..120).map(|y| at(20, y)).collect::<Vec<_>>()
        };
        let reddish = |p: &[u8; 3]| p[0] > p[1].saturating_add(40);
        assert!(
            drawn(false).iter().any(reddish),
            "the icon is red unpatched"
        );
        let column = drawn(true);
        assert!(!column.iter().any(reddish), "{column:02x?}");
        let close = |p: &&[u8; 3]| p.iter().all(|c| c.abs_diff(want) <= 2);
        assert!(
            column.iter().filter(close).count() >= 16,
            "#{want:02x} grey at half: {column:02x?}"
        );
    }
}

/// K220: under kde-breeze a message's fill is rounded by
/// `message.fill_corners`, 3, not by its box's corners, at each kind.
#[gpui::test]
fn a_messages_fill_has_its_stated_corners(cx: &mut TestAppContext) {
    use native_theme::CornerRadius;
    let r = kde(&ThemeContext::light());
    let stated = r.message.fill_corners.map(|c| c.radius);
    assert_eq!(
        stated,
        Some(CornerRadius::Uniform(3.0)),
        "kde-breeze states a message's fill corners (K220)"
    );
    let Some(CornerRadius::Uniform(radius)) = stated else {
        return;
    };
    for kind in [
        StatusKind::Information,
        StatusKind::Success,
        StatusKind::Warning,
        StatusKind::Error,
    ] {
        let fill = crate::fill_of(&r.message.container(kind), "message.container")
            .ok()
            .flatten();
        assert!(fill.is_some(), "{kind:?}: kde-breeze fills a message");
        let r = r.clone();
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| Message::new("m", kind, "Text").into_any_element()),
        );
        let radii: Vec<f32> = cx.update(|window, _| {
            let scale = window.scale_factor();
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid() == fill)
                .map(|q| q.corner_radii.top_left.0 / scale)
                .collect()
        });
        assert_eq!(radii, [radius], "{kind:?}: the fill's corners");
    }
}

/// A message's title stands above its text, and its close button, a Tab
/// stop, says what it does and runs the handler.
#[gpui::test]
fn a_message_is_titled_and_closed(cx: &mut TestAppContext) {
    let closed = Rc::new(Cell::new(0));
    let count = closed.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let count = count.clone();
            Message::new("m", StatusKind::Error, "Text")
                .title("Title")
                .on_close(move |_, _, _| count.set(count.get() + 1))
                .into_any_element()
        }),
    );
    let (title, text) = (
        bounds(cx, "native-message-title"),
        bounds(cx, "native-message-text"),
    );
    assert_eq!(text.top(), title.bottom());
    assert_eq!(text.left(), title.left());
    focus_next(cx);
    activate_key(cx, "enter");
    assert_eq!(closed.get(), 1, "Enter on the button");
    let nodes = a11y_tree(cx);
    let told = |key: &str, value: &str| {
        nodes
            .iter()
            .any(|n| n.get(key).and_then(|v| v.as_str()) == Some(value))
    };
    assert!(told("label", "Close"), "{nodes:?}");
    assert!(told("role", "Alert") || told("role", "alert"), "{nodes:?}");
}

/// Where the theme states no room for a toolbar's button, a message's close
/// button is gpui-component's `Alert`'s, 1.25 rem square, in every preset;
/// none of them states a message, and has kde-breeze's here.
#[gpui::test]
fn a_messages_close_button_of_no_stated_room_is_gpui_components(base: &mut TestAppContext) {
    let message = kde(&ThemeContext::light()).message;
    for (preset, mut r) in super::second_homes::roomless() {
        r.message = message.clone();
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                Message::new("m", StatusKind::Error, "Text")
                    .on_close(|_, _, _| {})
                    .into_any_element()
            }),
        );
        let side = cx.update(|window, _| window.rem_size()) * 1.25;
        let close = bounds(cx, "m-close").size;
        for given in [close.width, close.height] {
            assert!((given - side).abs() < px(0.5), "{preset:?}: {close:?}");
        }
    }
}

/// Tab reaches each item with a handler, one by one; Enter runs it; an item
/// the keyboard is at has the theme's look for it.
#[gpui::test]
fn a_breadcrumb_is_walked_by_tab_and_entered_by_enter(cx: &mut TestAppContext) {
    let entered = Rc::new(RefCell::new(Vec::new()));
    let log = entered.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let item = |name: &'static str| {
                let log = log.clone();
                BreadcrumbItem::new(name).on_click(move |_, _, _| log.borrow_mut().push(name))
            };
            Breadcrumb::new("path")
                .child(item("Home"))
                .child(item("Off").disabled(true))
                .child(item("Docs"))
                .child("Here")
                .into_any_element()
        }),
    );
    for name in ["native-crumb-0", "native-crumb-2"] {
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        settle(cx);
        let b = bounds(cx, name);
        check_body(
            cx,
            b,
            &r.breadcrumb.item(WidgetState::FOCUS_VISIBLE),
            1.0,
            name,
        );
        activate_key(cx, "enter");
    }
    assert_eq!(*entered.borrow(), ["Home", "Docs"]);
    let off = bounds(cx, "native-crumb-1");
    cx.simulate_click(off.center(), Modifiers::default());
    assert_eq!(entered.borrow().len(), 2, "a disabled item is inert");
}

/// A line that comes with a state moves nothing (sizes from rest).
#[gpui::test]
fn a_hovered_tag_and_breadcrumb_item_keep_their_resting_box(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, page());
    away(cx);
    let parts = [
        "rest",
        "rest-label",
        "native-crumb-0",
        "native-crumb-1",
        "path",
        "native-crumb-arrow",
    ];
    let at_rest = parts.map(|name| bounds(cx, name));
    for name in ["rest", "native-crumb-1"] {
        let b = bounds(cx, name);
        hover(cx, b);
        assert_eq!(
            parts.map(|name| bounds(cx, name)),
            at_rest,
            "{name} hovered"
        );
        let at = press(cx, name);
        settle(cx);
        assert_eq!(
            parts.map(|name| bounds(cx, name)),
            at_rest,
            "{name} pressed"
        );
        release(cx, at);
    }
}

/// A tag is pressed by a click, Enter and Space at its release, its remove
/// button by itself alone; without a handler it is no Tab stop.
#[gpui::test]
fn a_tag_is_pressed_and_removed_apart(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let kept = log.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let say = |what: &'static str| {
                let log = kept.clone();
                move |_: &gpui::ClickEvent, _: &mut Window, _: &mut gpui::App| {
                    log.borrow_mut().push(what);
                }
            };
            div()
                .flex()
                .items_start()
                .child(Tag::new("inert", "Inert"))
                .child(
                    Tag::new("tag", "Tag")
                        .on_click(say("click"))
                        .on_remove(say("remove")),
                )
                .into_any_element()
        }),
    );
    away(cx);
    let tag = bounds(cx, "tag");
    let label = bounds(cx, "tag-label");
    assert_eq!(tag.size.height, px(28.), "the button adds no height");
    assert_eq!(tag.right() - label.right(), px(28.), "a square at the end");
    cx.simulate_click(label.center(), Modifiers::default());
    assert_eq!(*log.borrow(), ["click"]);
    let remove = point(tag.right() - px(14.), tag.center().y);
    cx.simulate_mouse_move(remove, None, Modifiers::default());
    cx.simulate_mouse_down(remove, gpui::MouseButton::Left, Modifiers::default());
    settle(cx);
    let pressed = r.tag.container(WidgetState::HOVER | WidgetState::PRESSED);
    let fill = crate::fill_of(&pressed, "tag.container").ok().flatten();
    assert!(
        !quads_on(cx, tag).iter().any(|q| q
            .background
            .as_solid()
            .zip(fill)
            .is_some_and(|(a, b)| same(a, b))),
        "a press on the button is none on the tag"
    );
    release(cx, remove);
    assert_eq!(*log.borrow(), ["click", "remove"]);
    log.borrow_mut().clear();
    cx.update(|window, cx| window.blur(cx));
    focus_next(cx);
    activate_key(cx, "enter");
    activate_key(cx, "space");
    assert_eq!(*log.borrow(), ["click", "click"], "the inert one is passed");
    focus_next(cx);
    activate_key(cx, "enter");
    assert_eq!(*log.borrow(), ["click", "click", "remove"]);
}

/// Under every preset a tag with a remove button is as high as one without,
/// the theme's own or gpui-component's.
#[gpui::test]
fn a_remove_button_makes_no_tag_higher(cx: &mut TestAppContext) {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let cx = window_with_preset_resolved(
                cx,
                &r,
                Box::new(|_, _| {
                    let tag = |id: &'static str, tag: Tag| {
                        div().flex().debug_selector(move || id.into()).child(tag)
                    };
                    div()
                        .flex()
                        .items_start()
                        .child(tag("without", Tag::new("a", "Ada")))
                        .child(tag("with", Tag::new("b", "Ada").on_remove(|_, _, _| {})))
                        .into_any_element()
                }),
            );
            settle(cx);
            let [without, with] = ["without", "with"].map(|id| bounds(cx, id));
            assert_eq!(
                with.size.height, without.size.height,
                "{preset:?} {:?}",
                ctx.scheme
            );
            assert!(with.size.width > without.size.width, "the button is laid");
        }
    }
}

/// The remove button of a tag drawn as gpui-component's stands off its text
/// in every preset that states the tag none of its own: by `tag.remove_gap`
/// where that is stated, else by gpui-component's gap between a small
/// button's icon and label (`gap_1`).
#[gpui::test]
fn components_tag_keeps_its_remove_button_off_its_text(cx: &mut TestAppContext) {
    let mut told = 0;
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for gap in [None, Some(7.0)] {
                let mut r = preset_resolved(preset, &ctx);
                let checks = WidgetState::NONE;
                if !r.tag.container(checks).stated.is_empty() {
                    continue;
                }
                r.tag.remove_gap = gap;
                told += 1;
                let cx = window_with_preset_resolved(
                    cx,
                    &r,
                    Box::new(|_, _| {
                        let tag = |id: &'static str, tag: Tag| {
                            div().flex().debug_selector(move || id.into()).child(tag)
                        };
                        div()
                            .flex()
                            .items_start()
                            .child(tag("without", Tag::new("a", "Ada")))
                            .child(tag("with", Tag::new("b", "Ada").on_remove(|_, _, _| {})))
                            .into_any_element()
                    }),
                );
                settle(cx);
                let [without, with] = ["without", "with"].map(|id| bounds(cx, id).size.width);
                let rem = cx.update(|window, _| window.rem_size());
                // gpui-component's `xsmall` icon button, `size_5`.
                let button = rem * 1.25;
                let want = gap.map_or(rem * 0.25, px);
                assert_eq!(with - without - button, want, "{preset:?} {:?}", ctx.scheme);
            }
        }
    }
    assert!(told > 0, "precondition: a preset states the tag nothing");
}

/// The remove button of a tag drawn as gpui-component's answers the pointer
/// in a colour that stands off the tag's fill, on or off, in every preset.
#[gpui::test]
fn components_tags_remove_button_answers_the_pointer(cx: &mut TestAppContext) {
    let (mut told, mut faint) = (0, Vec::new());
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            if !r.tag.container(WidgetState::NONE).stated.is_empty() {
                continue;
            }
            for on in [false, true] {
                told += 1;
                let cx = window_with_preset_resolved(
                    cx,
                    &r,
                    Box::new(move |_, _| {
                        let tag = Tag::new("tag", "Ada").selected(on).on_remove(|_, _, _| {});
                        let tag = div().flex().debug_selector(|| "tag".into()).child(tag);
                        div().flex().items_start().child(tag).into_any_element()
                    }),
                );
                away(cx);
                let tag = bounds(cx, "tag");
                let fills = |cx: &mut VisualTestContext| -> Vec<Hsla> {
                    let quads = quads_within(cx, tag);
                    let solid = quads.iter().filter_map(|q| q.background.as_solid());
                    solid.filter(|c| c.a > 0.0).collect()
                };
                let rest = fills(cx);
                // On the remove button, `xsmall` and so 1.25 rem wide, which
                // ends at the tag's end padding, 0.625 rem.
                let rem = cx.update(|window, _| window.rem_size());
                let place = point(tag.right() - rem * 1.25, tag.center().y);
                cx.simulate_mouse_move(place, None, Modifiers::default());
                settle(cx);
                let lit = fills(cx);
                let added = lit.iter().find(|c| !rest.contains(c));
                let what = format!("{preset:?} {:?} on {on}", ctx.scheme);
                let window = cx.update(|_, cx| cx.theme().background);
                // How far the colour laid on the tag's fill is from it.
                let off_by = |tag: Hsla, lit: Hsla| {
                    let ground = laid_over(window, tag);
                    let (a, b) = (ground.to_rgb(), laid_over(ground, lit).to_rgb());
                    let parts = [(a.r, b.r), (a.g, b.g), (a.b, b.b)];
                    parts.iter().map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) * 255.0
                };
                match (rest.first(), added) {
                    (Some(tag), Some(lit)) if off_by(*tag, *lit) >= 4.0 => {}
                    (tag, lit) => faint.push(format!("{what}: {tag:?}, lit {lit:?}")),
                }
            }
        }
    }
    assert!(told > 0, "precondition: a preset states the tag nothing");
    assert!(faint.is_empty(), "{}", faint.join("\n"));
}

/// A hovered item of the breadcrumb is lettered in its hovered colour, which
/// no shipped preset has other than the resting one; read from the glyphs,
/// which GPUI Fast alone gives a test.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_hovered_crumb_takes_its_hovered_letters(base: &mut TestAppContext) {
    use native_theme::{BreadcrumbRule, Color, TextPatch, ThemePatch};
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let mut r = kde(&ThemeContext::light());
    let lit = Color::from_srgb8(0x65, 0x43, 0x21, 0xff);
    let rule = BreadcrumbRule::new()
        .states(WidgetState::HOVER)
        .item_label(TextPatch::new().color(lit));
    r.apply_patch(&ThemePatch::new().breadcrumb(rule));
    let cx = window_with_preset_resolved(&mut app, &r, page());
    away(cx);
    let crumb = bounds(cx, "native-crumb-0");
    let lettered = |cx: &mut VisualTestContext| -> Vec<Hsla> {
        cx.update(|window, _| {
            let b = crumb.scale(window.scale_factor());
            let glyphs = scene_read::scene_glyphs(window).into_iter();
            glyphs
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, colour)| colour)
                .collect()
        })
    };
    let rest = lettered(cx);
    assert!(
        !rest.is_empty() && rest.iter().all(|c| !same(*c, crate::hsla(lit))),
        "at rest: {rest:?}"
    );
    cx.simulate_mouse_move(crumb.center(), None, Modifiers::default());
    settle(cx);
    let hovered = lettered(cx);
    assert!(
        !hovered.is_empty() && hovered.iter().all(|c| same(*c, crate::hsla(lit))),
        "hovered: {hovered:?}"
    );
}

/// K756's gate: a closable tag's text box ends `tag.remove_gap` before its
/// remove button (4 and 10 give text boxes 6 apart), and where the theme
/// leaves the gap unstated the box ends at the tag's end padding, as a tag
/// without the button.
#[gpui::test]
fn a_closable_tags_gap_is_the_themes_or_its_end_padding(base: &mut TestAppContext) {
    let mut widths = Vec::new();
    for gap in [Some(4.0_f32), Some(10.0), None] {
        let mut r = kde(&ThemeContext::light());
        r.tag.remove_gap = gap;
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(Tag::new("plain", "Tag"))
                    .child(Tag::new("closable", "Tag").on_remove(|_, _, _| {}))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let width = |cx: &mut VisualTestContext, name| f32::from(bounds(cx, name).size.width);
        widths.push((width(cx, "plain-label"), width(cx, "closable-label")));
    }
    let [(_, four), (_, ten), (plain, unstated)] = widths[..] else {
        panic!("three widths");
    };
    assert_eq!(ten - four, 6.0, "the stated gap");
    assert_eq!(unstated, plain, "unstated, the end padding");
}

/// K123's gate: a badge's icon stands `badge.icon_text_gap` before its text
/// (4 and 10 give badges 6 apart), and where the theme leaves the gap
/// unstated, none, as gpui-component's `Tag` lays them.
#[gpui::test]
fn a_badges_icon_gap_is_the_themes_or_none(base: &mut TestAppContext) {
    let mut widths = Vec::new();
    for gap in [Some(4.0_f32), Some(10.0), None] {
        let mut r = kde(&ThemeContext::light());
        r.badge.icon_text_gap = gap;
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .items_start()
                    .child(
                        Badge::new(StatusKind::Information)
                            .icon(gpui_component::IconName::Info)
                            .label("New"),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let badge = bounds(cx, "native-badge");
        let text = bounds(cx, "native-badge-text");
        widths.push((f32::from(badge.size.width), f32::from(text.size.width)));
    }
    let [(four, text), (ten, _), (unstated, _)] = widths[..] else {
        panic!("three widths");
    };
    assert_eq!(ten - four, 6.0, "the stated gap");
    assert_eq!(four - unstated, 4.0, "unstated, no gap");
    assert!(text > 0.0, "the text is laid");
}

/// A badge is no narrower than it is high, says nothing at 0, and stops at
/// its highest count; with children it stands at their top end corner.
#[gpui::test]
fn a_badge_counts_at_the_corner(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(0));
    let shown = count.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            div()
                .p(px(40.))
                .flex()
                .child(
                    Badge::new(StatusKind::Error)
                        .count(shown.get())
                        .child(div().debug_selector(|| "child".into()).size(px(40.))),
                )
                .into_any_element()
        }),
    );
    assert!(cx.debug_bounds("native-badge").is_none(), "none at 0");
    count.set(3);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let (child, badge) = (bounds(cx, "child"), bounds(cx, "native-badge"));
    assert_eq!(badge.size.height, px(23.));
    assert!(badge.size.width >= px(23.));
    assert_eq!(badge.top(), child.top() - px(3.));
    assert_eq!(badge.right(), child.right() + px(3.));
    count.set(120);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let badge = bounds(cx, "native-badge");
    assert_eq!(badge.right(), child.right() + px(9.), "99+");
    cx.update(|window, cx| {
        gpui_base::LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    redraw(cx);
    let (child, badge) = (bounds(cx, "child"), bounds(cx, "native-badge"));
    assert_eq!(badge.left(), child.left() - px(9.), "right to left");
}

/// What the sidebar's handlers heard.
type Chosen = Rc<RefCell<Vec<usize>>>;

/// A sidebar of three items in two sections, the one `selected` names
/// chosen at first, then the one its handlers last heard, beside a Tab
/// stop.
fn sidebar(selected: Option<usize>, chosen: &Chosen) -> Build {
    let chosen = chosen.clone();
    let selected = Rc::new(std::cell::Cell::new(selected));
    Box::new(move |_, _| {
        let item = |ix: usize, label: &'static str| {
            let (chosen, selected) = (chosen.clone(), selected.clone());
            SidebarItem::new(label)
                .selected(selected.get() == Some(ix))
                .on_click(move |_, _, _| {
                    chosen.borrow_mut().push(ix);
                    selected.set(Some(ix));
                })
        };
        // The button's shadow, where the theme casts one, falls short of
        // the items beside it.
        div()
            .size(px(380.))
            .flex()
            .gap(px(8.))
            .child(
                Sidebar::new("side")
                    .item(item(0, "Alpha").icon(gpui_component::IconName::Info))
                    .item(item(1, "Beta").icon(gpui_component::IconName::Info))
                    .section("More")
                    .item(item(2, "Gamma")),
            )
            .child(Button::new("after").label("After"))
            .into_any_element()
    })
}

const ITEMS: [&str; 3] = [
    "native-sidebar-item-0",
    "native-sidebar-item-1",
    "native-sidebar-item-2",
];

/// K167's page list: the rows 26 high, the fill 1 inside, the icon 16 wide
/// 5 from the row's edge, the text 28 from it, corners 5; right to left the
/// same from the other edge.
#[gpui::test]
fn a_sidebar_row_has_k167s_geometry(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = kde(&ThemeContext::light().with_direction(direction));
        let rtl = direction == Direction::Rtl;
        cx.update(|cx| {
            if rtl {
                gpui_base::LayoutDirection::Rtl.set_global(cx);
            }
        });
        let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &Chosen::default()));
        away(cx);
        let side = bounds(cx, "side");
        assert_eq!(side.size, gpui::size(px(300.), px(380.)));
        let row = bounds(cx, ITEMS[1]);
        assert_eq!(row.size, gpui::size(px(299.), px(26.)), "beside the line");
        let from = |inner: Bounds<Pixels>| {
            if rtl {
                row.right() - inner.right()
            } else {
                inner.left() - row.left()
            }
        };
        assert_eq!(from(side), px(0.), "the line is at the other end");
        let icon = bounds(cx, "native-sidebar-icon-1");
        assert_eq!(icon.size, gpui::size(px(16.), px(16.)));
        assert_eq!(from(icon), px(5.));
        assert_eq!(icon.center().y, row.center().y);
        assert_eq!(from(bounds(cx, "native-sidebar-text-1")), px(28.));
        let part = r
            .sidebar
            .item(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW);
        let fill = row.inset(px(1.));
        check_body(cx, fill, &part, 1.0, "the chosen row");
        let quads = quads_on(cx, fill);
        let corner = px(5.).scale(cx.update(|window, _| window.scale_factor()));
        assert!(
            quads.iter().any(|q| q.corner_radii.top_left == corner),
            "{quads:?}"
        );
        let next = bounds(cx, ITEMS[0]);
        assert_eq!(row.top(), next.bottom(), "no gap between the items");
    }
}

/// An item whose content is lower than the least height the theme states
/// for it is that high, its margins round it: 42 under adwaita (GN-50), 36
/// with 2 above and below under windows-11 (W-23); one whose content is
/// higher is as high as that.
#[gpui::test]
fn a_sidebar_item_is_as_high_as_the_theme_states_at_least(cx: &mut TestAppContext) {
    for (preset, high) in [(Preset::Adwaita, 42.), (Preset::Windows11, 40.)] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        for line in [None, Some(5.)] {
            if let Some(line) = line {
                r.typography.line_height_multiplier = line;
            }
            let mut app = cx.clone();
            let cx =
                window_with_preset_resolved(&mut app, &r, sidebar(Some(1), &Chosen::default()));
            away(cx);
            let row = bounds(cx, ITEMS[1]).size.height;
            match line {
                None => assert_eq!(row, px(high), "{preset:?}"),
                Some(_) => assert!(row > px(high), "{preset:?}: {row} with a taller text"),
            }
        }
    }
}

/// The one line, on the edge towards the content, in the frame's colour
/// whatever the pointer and the focus do (K167).
#[gpui::test]
fn the_sidebars_line_ignores_hover_and_focus(cx: &mut TestAppContext) {
    for (ctx, colour) in schemes().into_iter().zip([0xc6c8c9ff, 0x4c4e51ff]) {
        let r = kde(&ctx);
        let cx = window_with_preset_resolved(cx, &r, sidebar(Some(0), &Chosen::default()));
        let colour: gpui::Hsla = gpui::rgba(colour).into();
        let line = |cx: &mut VisualTestContext, what: &str| {
            let side = bounds(cx, "side");
            let edge = Bounds {
                origin: point(side.right() - px(1.), side.top()),
                size: gpui::size(px(1.), side.size.height),
            };
            let near = quads_within(cx, side);
            let drawn = cx.update(|window, _| {
                let edge = edge.scale(window.scale_factor());
                near.iter().any(|q| {
                    let band = q.bounds == edge
                        && q.background.as_solid().is_some_and(|c| same(c, colour));
                    let bordered = q.bounds.right() == edge.right()
                        && q.border_widths.right == edge.size.width
                        && q.border_widths.left.0 == 0.0
                        && same(q.border_color, colour);
                    band || bordered
                })
            });
            assert!(drawn, "{what}: {colour:?} on {edge:?} in {near:?}");
        };
        away(cx);
        line(cx, "at rest");
        let row = bounds(cx, ITEMS[2]);
        hover(cx, row);
        line(cx, "hovered");
        away(cx);
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        settle(cx);
        line(cx, "focused");
    }
}

/// Up, Down, Home and End walk the items of every section and choose the
/// item they reach, as KDE's page list turns the page (kde-more.md K278),
/// a key that reaches no other item choosing nothing; Enter tells the
/// current one's handler, Space on it, selected, nothing (K360), and Tab leaves the whole; a click moves the
/// place too. The chosen item of the focused sidebar is drawn at
/// `SELECTED` alone, no hover, as K278's Tab changes the selected row's
/// fill and nothing else.
#[gpui::test]
fn the_sidebar_is_walked_by_arrows_and_is_one_tab_stop(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    let first = cx.update(|window, cx| window.focused(cx));
    let drawn = |cx: &mut VisualTestContext, ix: usize| {
        let b = bounds(cx, ITEMS[ix]).inset(px(1.));
        check_body(
            cx,
            b,
            &r.sidebar.item(WidgetState::SELECTED),
            1.0,
            ITEMS[ix],
        );
    };
    drawn(cx, 1);
    for (key, at, heard) in [
        ("down", 2, Some(2)),
        ("down", 2, None),
        ("home", 0, Some(0)),
        ("up", 0, None),
        ("end", 2, Some(2)),
    ] {
        activate_key(cx, key);
        settle(cx);
        drawn(cx, at);
        assert_eq!(chosen.borrow_mut().pop(), heard, "{key}");
    }
    activate_key(cx, "enter");
    assert_eq!(chosen.borrow_mut().pop(), Some(2), "Enter");
    activate_key(cx, "up");
    activate_key(cx, "space");
    assert_eq!(*chosen.borrow(), [1], "Up, then Space on the selected item");
    click_on(cx, ITEMS[0]);
    assert_eq!(*chosen.borrow(), [1, 0]);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), first);
    settle(cx);
    activate_key(cx, "down");
    assert_eq!(*chosen.borrow(), [1, 0, 1], "from the one clicked");
    focus_next(cx);
    assert_ne!(cx.update(|window, cx| window.focused(cx)), first);
    activate_key(cx, "enter");
    activate_key(cx, "down");
    assert_eq!(chosen.borrow().len(), 3, "the focus is past the sidebar");
}

/// Under every preset with `sidebar.interaction` unstated, the focused
/// sidebar answers gpui-component's keys
/// (`sidebar/menu.rs`, `navigate_menu`): Up, Down, Home and End move the
/// current item, stopping at the ends, and choose nothing, a held key too;
/// Enter and Space choose it, the chosen one again, and go no further; Left,
/// Right, Page Up, Page Down and a key with Control do nothing.
#[gpui::test]
fn without_kpageview_a_sidebar_answers_gpui_components_keys(base: &mut TestAppContext) {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            r.sidebar.interaction = None;
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let chosen = Chosen::default();
            let cx = window_with_preset_resolved(&mut app, &r, sidebar(Some(1), &chosen));
            cx.simulate_keystrokes("tab");
            focus_next(cx);
            settle(cx);
            for (keys, want) in [
                (&["down"][..], None),
                (&["enter"], Some(2)),
                (&["down", "up", "up"], None),
                (&["space"], Some(0)),
                (&["up", "enter"], Some(0)),
                (&["end"], None),
                (&["enter"], Some(2)),
                (&["home"], None),
                (
                    &["left", "right", "pagedown", "ctrl-space", "ctrl-down"],
                    None,
                ),
                (&["space"], Some(0)),
                (&["enter"], Some(0)),
            ] {
                chosen.borrow_mut().clear();
                for key in keys {
                    activate_key(cx, key);
                    settle(cx);
                }
                let told: Vec<usize> = want.into_iter().collect();
                assert_eq!(*chosen.borrow(), told, "{what}: {keys:?}");
            }
        }
    }
}

/// K278's gate: where the theme leaves `sidebar.interaction` unstated
/// (kde-breeze's look kept), a right or a middle press chooses nothing, and
/// a click chooses its item, each click of a double click too, and one with
/// Control on the chosen current item, which KDE's page list unselects
/// (K554).
#[gpui::test]
fn without_kpageview_a_click_alone_presses_a_sidebar_item(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let mut r = kde(&ThemeContext::light());
    r.sidebar.interaction = None;
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    settle(cx);
    for button in [gpui::MouseButton::Right, gpui::MouseButton::Middle] {
        let at = bounds(cx, ITEMS[2]).center();
        cx.simulate_mouse_down(at, button, Modifiers::default());
        cx.simulate_mouse_up(at, button, Modifiers::default());
        settle(cx);
    }
    assert!(
        chosen.borrow().is_empty(),
        "no other button: {:?}",
        chosen.borrow()
    );
    click_on(cx, ITEMS[0]);
    click_on(cx, ITEMS[0]);
    assert_eq!(*chosen.borrow(), [0, 0], "each click");
    settle(cx);
    let zero = bounds(cx, ITEMS[0]).center();
    cx.simulate_mouse_down(zero, gpui::MouseButton::Left, Modifiers::control());
    cx.simulate_mouse_up(zero, gpui::MouseButton::Left, Modifiers::control());
    settle(cx);
    assert_eq!(
        *chosen.borrow(),
        [0, 0, 0],
        "Control and a click on the chosen current item choose it"
    );
}

/// A sidebar of twelve items in a window 200 high, the last part-shown
/// item `ix`'s bounds and the sidebar's.
fn long_sidebar(cx: &mut VisualTestContext) -> (&'static str, Bounds<Pixels>, Bounds<Pixels>) {
    const LONG: [&str; 12] = [
        "native-sidebar-item-0",
        "native-sidebar-item-1",
        "native-sidebar-item-2",
        "native-sidebar-item-3",
        "native-sidebar-item-4",
        "native-sidebar-item-5",
        "native-sidebar-item-6",
        "native-sidebar-item-7",
        "native-sidebar-item-8",
        "native-sidebar-item-9",
        "native-sidebar-item-10",
        "native-sidebar-item-11",
    ];
    let side = bounds(cx, "side");
    let name = LONG
        .into_iter()
        .find(|name| {
            let row = bounds(cx, name);
            row.top() < side.bottom() && row.bottom() > side.bottom()
        })
        .expect("a part-shown item");
    (name, bounds(cx, name), side)
}

/// The scroll bar of a sidebar whose items pass its height stands at the
/// panel's edge, inside its line, not inside its padding, enabled and
/// disabled, in every preset, light and dark and in both directions; the
/// first item keeps the panel's padding round it, and the last one below it,
/// at rest and brought into view by the keys.
#[gpui::test]
fn a_sidebars_scroll_bar_stands_at_the_panels_edge(base: &mut TestAppContext) {
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for ctx in schemes() {
            for (disabled, rtl) in [(false, false), (true, false), (false, true), (true, true)] {
                let r = preset_resolved(preset, &ctx);
                let mut app = TestAppContext::build(base.dispatcher.clone(), None);
                app.update(|cx| {
                    if rtl {
                        gpui_base::LayoutDirection::Rtl.set_global(cx);
                    }
                });
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |_, _| {
                        let side = Sidebar::new("side").disabled(disabled);
                        let side = (0..12).fold(side, |side, ix| {
                            side.item(SidebarItem::new(format!("Item {ix}")))
                        });
                        div().size(px(200.)).flex().child(side).into_any_element()
                    }),
                );
                cx.update(|window, cx| {
                    let theme = gpui_base::Theme::global_mut(cx);
                    let bars = theme.scrollbar.clone();
                    theme.scrollbar = bars.with_mode(gpui_base::ScrollbarMode::Always);
                    window.refresh();
                });
                settle(cx);
                settle(cx);
                let what = format!("{preset:?} {:?}, off {disabled}, rtl {rtl}", ctx.scheme);
                let side = bounds(cx, "side");
                let item = bounds(cx, "native-sidebar-item-0");
                let bar = bounds(cx, "native-scroll-bar-vertical-track");
                let container = r.sidebar.container(WidgetState::NONE);
                let bands = crate::widgets::button::bands_inside(&container, "sidebar.container")
                    .map(|band| px(band.unwrap_or_default()));
                // A line stated for no one side is on the edge towards the
                // content alone.
                let whole = matches!(container.stroke, native_theme::Stroke::Uniform { .. });
                let [_, right, _, left] = bands;
                let (left, right) = match rtl {
                    _ if !whole => (left, right),
                    true => (left, px(0.)),
                    false => (px(0.), right),
                };
                // The painted groove stands in the middle of the bar's room
                // where the theme states it narrower (adwaita: 8 of the 11 at
                // rest).
                let vertical = native_theme::StyleQuery::new(if disabled {
                    WidgetState::DISABLED
                } else {
                    WidgetState::NONE
                })
                .orientation(native_theme::Orientation::Vertical);
                let room = r.scrollbar.track(vertical).min_size[0];
                let beside = match (room, r.scrollbar.track_painted_width) {
                    (Some(room), Some(painted)) if painted < room => px((room - painted) / 2.),
                    _ => px(0.),
                };
                let edge = if rtl {
                    bar.left() - side.left() - left - beside
                } else {
                    side.right() - right - bar.right() - beside
                };
                if f32::from(edge).abs() > 0.6 {
                    faults.push(format!("{what}: the bar {edge} inside the edge"));
                }
                // The item's distance from the panel's top and from the side
                // the reading starts at, where no bar stands.
                let own_rows = r.sidebar.item(WidgetState::NONE).stated.is_empty();
                let rem = cx.update(|window, _| f32::from(window.rem_size()));
                // gpui-component's `p_3`.
                let own = if own_rows { 0.75 * rem } else { 0.0 };
                let [above, after, below, before] =
                    crate::padding_of(&container).map(|side| px(side.unwrap_or(own)));
                let (from, want) = if rtl {
                    (side.right() - item.right(), right + after)
                } else {
                    (item.left() - side.left(), left + before)
                };
                let down = item.top() - side.top();
                if (down - above).abs() > px(0.6) || (from - want).abs() > px(0.6) {
                    faults.push(format!("{what}: the item {from}, {down} inside the panel"));
                }
                if disabled {
                    continue;
                }
                // End shows the last item with the panel's padding under it,
                // Home the first one with the padding over it again.
                cx.simulate_keystrokes("tab");
                focus_next(cx);
                settle(cx);
                activate_key(cx, "end");
                settle(cx);
                settle(cx);
                let last = side.bottom() - bounds(cx, "native-sidebar-item-11").bottom();
                activate_key(cx, "home");
                settle(cx);
                settle(cx);
                let first = bounds(cx, "native-sidebar-item-0").top() - side.top();
                if (last - below).abs() > px(0.6) || (first - above).abs() > px(0.6) {
                    faults.push(format!(
                        "{what}: {last} under the last item after End, {first} over the first after Home"
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Probe Q1 (K466): a press on the part-shown item chooses it and
/// scrolls nothing; kde-breeze's double-click interval (400 ms, K83) and
/// 100 ms later, 500 ms (KDE: 477 to 530 ms), the item is shown whole by
/// the least scroll, nothing just before; a key the sidebar receives in
/// between ends the wait with nothing scrolled, a second press 399 ms
/// after the first at the same point, a double click, too (K465), and a
/// scroll by the wheel (K362).
#[gpui::test]
fn a_pressed_sidebar_item_is_shown_whole_the_interval_and_100_ms_later(base: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let build = || -> Build {
        Box::new(|_, _| {
            let side = (0..12).fold(Sidebar::new("side"), |side, ix| {
                side.item(SidebarItem::new(format!("Item {ix}")))
            });
            div().size(px(200.)).flex().child(side).into_any_element()
        })
    };
    let wait = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        redraw(cx);
    };
    for ending in ["none", "key", "double", "wheel"] {
        let mut app = base.clone();
        let cx = window_with_preset_resolved(&mut app, &r, build());
        settle(cx);
        let (name, row, side) = long_sidebar(cx);
        let at = point(row.center().x, row.top() + px(4.));
        let press = |cx: &mut VisualTestContext| {
            cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::none());
            redraw(cx);
        };
        press(cx);
        assert_eq!(bounds(cx, name), row, "{ending}: the press scrolls nothing");
        match ending {
            "key" => {
                wait(cx, 200);
                cx.simulate_keystrokes("x");
            }
            "double" => {
                wait(cx, 399);
                press(cx);
            }
            "wheel" => {
                wait(cx, 200);
                cx.simulate_event(gpui::ScrollEvent {
                    position: at,
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-5.))),
                    modifiers: Modifiers::default(),
                    touch_phase: gpui::TouchPhase::Moved,
                    source: gpui::ScrollSource::Pointer,
                });
                redraw(cx);
                wait(cx, 1601);
                let moved = row.top() - px(5.);
                assert_eq!(bounds(cx, name).top(), moved, "wheel: nothing more");
                continue;
            }
            _ => {
                wait(cx, 499);
                assert_eq!(bounds(cx, name), row, "just before the wait's end");
                wait(cx, 1);
                let shown = bounds(cx, name);
                assert_eq!(shown.bottom(), side.bottom(), "shown whole at 500 ms");
                assert!(shown.top() < row.top(), "scrolled");
                continue;
            }
        }
        wait(cx, 1601);
        assert_eq!(
            bounds(cx, name),
            row,
            "{ending}: the wait ended with nothing scrolled"
        );
    }
}

/// KDE's page list takes Page Up and Page Down, with Control the same, and
/// moves its current page by the whole rows it shows less one, choosing it
/// (probe Q1, K469: 0, 5, 10, 11 and back 6, 1, 0 in 6.19 rows); Left
/// and Right, with Control or without, do nothing and go nowhere else, the
/// focus kept (K468), where a key the sidebar does not take goes on.
#[gpui::test]
fn the_sidebar_pages_as_kdes_page_list_and_keeps_left_and_right(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let chosen = Chosen::default();
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let build: Build = {
        let (chosen, heard) = (chosen.clone(), heard.clone());
        Box::new(move |_, _| {
            let side = (0..12).fold(Sidebar::new("side"), |side, ix| {
                let chosen = chosen.clone();
                side.item(
                    SidebarItem::new(format!("Item {ix}"))
                        .on_click(move |_, _, _| chosen.borrow_mut().push(ix)),
                )
            });
            let heard = heard.clone();
            div()
                .size(px(200.))
                .flex()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    heard.borrow_mut().push(event.keystroke.key.clone());
                })
                .child(side)
                .into_any_element()
        })
    };
    let cx = window_with_preset_resolved(cx, &r, build);
    settle(cx);
    let (side, first) = (bounds(cx, "side"), bounds(cx, ITEMS[0]));
    let shown = f32::from(side.bottom() - first.top()) / f32::from(first.size.height);
    assert!(shown > 3.0, "precondition: {shown} rows shown");
    let page = shown.floor() as usize - 1;
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    let focused = cx.update(|window, cx| window.focused(cx));
    let mut at = 0;
    for key in [
        "pagedown",
        "ctrl-pagedown",
        "pagedown",
        "pageup",
        "ctrl-pageup",
        "pageup",
    ] {
        let to = if key.ends_with("down") {
            (at + page).min(11)
        } else {
            at - page.min(at)
        };
        activate_key(cx, key);
        settle(cx);
        let told = chosen.borrow_mut().pop();
        assert_eq!(told, (to != at).then_some(to), "{key} from {at}");
        at = to;
    }
    for key in ["left", "right", "ctrl-left", "ctrl-right"] {
        activate_key(cx, key);
        settle(cx);
        assert!(chosen.borrow().is_empty(), "{key} chose nothing");
        assert!(
            heard.borrow().is_empty(),
            "{key} went on: {:?}",
            heard.borrow()
        );
        assert_eq!(cx.update(|window, cx| window.focused(cx)), focused, "{key}");
    }
    activate_key(cx, "x");
    assert_eq!(
        *heard.borrow(),
        ["x"],
        "a key the sidebar does not take goes on"
    );
}

/// While the sidebar has the focus its current, unselected item is framed
/// by `sidebar.item_focus`, in dark #23262a 1 px, 1 inside the item's top
/// and bottom and 2 inside its trailing side, its leading line 24 past the
/// item's edge in an item with the 16 px icon and 2 inside it without one.
/// The current item is the chosen one, so it is unselected only after
/// Control with Space or with a press on it, which leaves the application's
/// choice as it was, and the second selects it again; the frame goes with
/// the focus and comes back with it, the item still unselected; on the
/// last item Down and End, which cannot move, leave it current and
/// unselected, choosing nothing (K301); the next key that moves chooses
/// again, and Control and a press on another item choose that one,
/// selected (kde-more.md K278).
#[gpui::test]
fn a_focused_sidebars_current_item_is_framed(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::dark());
    let chosen = Chosen::default();
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    let colour: gpui::Hsla = gpui::rgba(0x23262aff).into();
    let frames = |cx: &mut VisualTestContext| {
        let side = bounds(cx, "side");
        let scale = cx.update(|window, _| window.scale_factor());
        // A rounded frame is recorded in pieces of the same bounds.
        let mut frames = quads_within(cx, side)
            .into_iter()
            .filter(|q| {
                q.border_widths.left.0 == scale
                    && q.border_widths.top.0 == scale
                    && same(q.border_color, colour)
            })
            .map(|q| q.bounds)
            .collect::<Vec<_>>();
        frames.dedup();
        frames
    };
    let framed = |cx: &mut VisualTestContext, ix: usize, lead: f32| {
        let row = bounds(cx, ITEMS[ix]);
        let want = Bounds::from_corners(
            point(row.left() + px(lead), row.top() + px(1.)),
            point(row.right() - px(2.), row.bottom() - px(1.)),
        );
        let want = cx.update(|window, _| want.scale(window.scale_factor()));
        assert_eq!(frames(cx), [want], "{}", ITEMS[ix]);
    };
    let key = |cx: &mut VisualTestContext, key: &str| {
        activate_key(cx, key);
        settle(cx);
    };
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    assert_eq!(frames(cx), [], "the chosen item, current");
    key(cx, "ctrl-space");
    framed(cx, 1, 24.);
    key(cx, "ctrl-space");
    assert_eq!(frames(cx), [], "selected again");
    key(cx, "down");
    assert_eq!(frames(cx), [], "Down chose the next");
    key(cx, "ctrl-space");
    framed(cx, 2, 2.);
    assert_eq!(*chosen.borrow(), [2], "Control and Space choose nothing");
    focus_next(cx);
    settle(cx);
    assert_eq!(frames(cx), [], "the focus gone");
    cx.update(|window, cx| window.focus_prev(cx));
    settle(cx);
    framed(cx, 2, 2.);
    let at = bounds(cx, ITEMS[2]).center();
    cx.simulate_click(at, Modifiers::control());
    settle(cx);
    assert_eq!(frames(cx), [], "Control and a press selected it again");
    cx.simulate_click(at, Modifiers::control());
    settle(cx);
    framed(cx, 2, 2.);
    assert_eq!(*chosen.borrow(), [2], "Control and a press choose nothing");
    for edge in ["down", "end", "down"] {
        key(cx, edge);
        framed(cx, 2, 2.);
    }
    assert_eq!(
        *chosen.borrow(),
        [2],
        "a key that cannot move chooses nothing"
    );
    key(cx, "up");
    assert_eq!(frames(cx), [], "Up chose the one before");
    assert_eq!(*chosen.borrow(), [2, 1]);
    key(cx, "ctrl-space");
    framed(cx, 1, 24.);
    let other = bounds(cx, ITEMS[0]).center();
    cx.simulate_click(other, Modifiers::control());
    settle(cx);
    assert_eq!(
        frames(cx),
        [],
        "Control and a press on another item chose it, selected"
    );
    assert_eq!(*chosen.borrow(), [2, 1, 0]);
}

/// How presses pair on the sidebar, at kde-breeze's 400 ms: a double click
/// tells the item's handler once (review 17, S2); a right press chooses the
/// item at the press, as KDE's page list (K467), and left, right, left
/// within the interval are three presses, no double click (probe Q10,
/// K537), each telling the handler; a press on no item between two
/// left presses on an item makes them no double click; a press on no item
/// gives the sidebar the focus and chooses nothing (K538, K539); a
/// press near the end of one item, then two on the next item 2 px from it,
/// are three presses, the third a first press (probe Q11, K549); two
/// right presses are a double click, the second telling nothing (K552);
/// and Control with a double click on the chosen current item turns it
/// over once, left current and unselected (S2; K446; K554).
#[gpui::test]
fn a_sidebars_presses_pair_as_kdes_page_list(cx: &mut TestAppContext) {
    use gpui::MouseButton::{Left, Right};
    let r = kde(&ThemeContext::dark());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let chosen = Chosen::default();
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    settle(cx);
    let press = |cx: &mut VisualTestContext, at, button, modifiers: Modifiers| {
        cx.simulate_mouse_down(at, button, modifiers);
        cx.simulate_mouse_up(at, button, modifiers);
        redraw(cx);
    };
    let tick = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        redraw(cx);
    };
    let none = Modifiers::none();
    let zero = bounds(cx, ITEMS[0]).center();
    press(cx, zero, Left, none);
    tick(cx, 200);
    press(cx, zero, Left, none);
    assert_eq!(*chosen.borrow(), [0], "a double click tells once");
    settle(cx);
    let two = bounds(cx, ITEMS[2]).center();
    press(cx, two, Right, none);
    assert_eq!(*chosen.borrow(), [0, 2], "a right press chooses");
    for button in [Left, Right, Left] {
        tick(cx, 100);
        press(cx, two, button, none);
    }
    assert_eq!(
        *chosen.borrow(),
        [0, 2, 2, 2, 2],
        "right, left, right, left: no double click"
    );
    settle(cx);
    let under = point(two.x, bounds(cx, ITEMS[2]).bottom() + px(20.));
    assert!(bounds(cx, "side").contains(&under), "precondition");
    let one = bounds(cx, ITEMS[1]).center();
    press(cx, one, Left, none);
    let side = cx.update(|window, cx| window.focused(cx));
    tick(cx, 100);
    press(cx, under, Left, none);
    tick(cx, 100);
    press(cx, one, Left, none);
    assert_eq!(
        *chosen.borrow(),
        [0, 2, 2, 2, 2, 1, 1],
        "a press on no item between"
    );
    settle(cx);
    focus_next(cx);
    settle(cx);
    assert_ne!(cx.update(|window, cx| window.focused(cx)), side, "away");
    press(cx, under, Left, none);
    settle(cx);
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        side,
        "a press on no item gives the focus"
    );
    assert_eq!(chosen.borrow().len(), 7, "and chooses nothing");
    let (above, below) = (bounds(cx, ITEMS[0]), bounds(cx, ITEMS[1]));
    let (end, start) = (
        point(one.x, above.bottom() - px(1.)),
        point(one.x, below.top() + px(1.)),
    );
    assert!(
        f32::from(start.y - end.y) <= 5.0,
        "precondition: {end:?} and {start:?} near"
    );
    press(cx, end, Left, none);
    for _ in 0..2 {
        tick(cx, 100);
        press(cx, start, Left, none);
    }
    assert_eq!(
        chosen.borrow()[7..],
        [0, 1, 1],
        "a near pair across two items, then a third: no double click (K549)"
    );
    settle(cx);
    press(cx, two, Right, none);
    tick(cx, 100);
    press(cx, two, Right, none);
    assert_eq!(
        chosen.borrow()[10..],
        [2],
        "two right presses: a double click (K552)"
    );
    settle(cx);
    press(cx, one, Left, none);
    settle(cx);
    let colour: gpui::Hsla = gpui::rgba(0x23262aff).into();
    let frames = |cx: &mut VisualTestContext| {
        let side = bounds(cx, "side");
        let scale = cx.update(|window, _| window.scale_factor());
        let mut frames = quads_within(cx, side)
            .into_iter()
            .filter(|q| {
                q.border_widths.left.0 == scale
                    && q.border_widths.top.0 == scale
                    && same(q.border_color, colour)
            })
            .map(|q| q.bounds)
            .collect::<Vec<_>>();
        frames.dedup();
        frames
    };
    assert_eq!(frames(cx), [], "item 1 chosen and current");
    let row = bounds(cx, ITEMS[1]);
    let want = Bounds::from_corners(
        point(row.left() + px(24.), row.top() + px(1.)),
        point(row.right() - px(2.), row.bottom() - px(1.)),
    );
    let want = cx.update(|window, _| want.scale(window.scale_factor()));
    cx.simulate_mouse_down(one, Left, Modifiers::control());
    redraw(cx);
    assert_eq!(frames(cx), [], "at the Control press: still chosen (K554)");
    cx.simulate_mouse_up(one, Left, Modifiers::control());
    redraw(cx);
    assert_eq!(frames(cx), [want], "at its release: unselected (K554)");
    tick(cx, 200);
    press(cx, one, Left, Modifiers::control());
    settle(cx);
    assert_eq!(
        frames(cx),
        [want],
        "Control and a double click turn it over once"
    );
    assert_eq!(chosen.borrow().len(), 12, "telling nothing");
}

/// Probe Q13 (K560) and probe Q14 (K562, K563: KDE's page list),
/// at kde-breeze's 400 ms, of the left, the middle and the right button:
/// after Down moved the current item from 0 to 1, a second press on item 0
/// within the interval is a double click and chooses nothing, item 1
/// staying chosen; with Down before both presses, the first press on item
/// 2 chooses it and the second, a double click, nothing.
#[gpui::test]
fn a_key_between_two_presses_keeps_the_sidebars_item(base: &mut TestAppContext) {
    use gpui::MouseButton::{Left, Middle, Right};
    let r = kde(&ThemeContext::dark());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let tick = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        redraw(cx);
    };
    for button in [Left, Middle, Right] {
        let press = |cx: &mut VisualTestContext, at| {
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
            redraw(cx);
        };
        let mut app = base.clone();
        let chosen = Chosen::default();
        let cx = window_with_preset_resolved(&mut app, &r, sidebar(None, &chosen));
        settle(cx);
        let zero = bounds(cx, ITEMS[0]).center();
        press(cx, zero);
        activate_key(cx, "down");
        redraw(cx);
        assert_eq!(*chosen.borrow(), [0, 1], "{button:?}: Down");
        tick(cx, 200);
        press(cx, zero);
        settle(cx);
        assert_eq!(
            *chosen.borrow(),
            [0, 1],
            "{button:?}: a double click after a key"
        );

        let mut app = base.clone();
        let chosen = Chosen::default();
        let cx = window_with_preset_resolved(&mut app, &r, sidebar(None, &chosen));
        settle(cx);
        let (zero, two) = (bounds(cx, ITEMS[0]).center(), bounds(cx, ITEMS[2]).center());
        press(cx, zero);
        tick(cx, 1100);
        activate_key(cx, "down");
        redraw(cx);
        tick(cx, 100);
        press(cx, two);
        tick(cx, 100);
        press(cx, two);
        settle(cx);
        assert_eq!(
            *chosen.borrow(),
            [0, 1, 2],
            "{button:?}: Down before both presses"
        );
    }
}

/// K360: on the current item Control left unselected, Enter activates it
/// alone, its handler told and the item left unselected, the choice the
/// same; Space selects it again, its handler told; a second Space tells
/// nothing.
#[gpui::test]
fn enter_activates_and_space_reselects_an_unselected_current_item(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::dark());
    let chosen = Chosen::default();
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    let selected = |cx: &mut VisualTestContext| {
        let colour = crate::fill_of(&r.sidebar.item(WidgetState::SELECTED), "sidebar.item")
            .ok()
            .flatten();
        let row = bounds(cx, ITEMS[1]);
        quads_within(cx, row)
            .iter()
            .any(|q| colour.is_some() && q.background.as_solid() == colour)
    };
    let key = |cx: &mut VisualTestContext, key: &str| {
        activate_key(cx, key);
        settle(cx);
    };
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    assert!(selected(cx), "the chosen item, selected");
    key(cx, "ctrl-space");
    assert!(!selected(cx), "Control and Space left it unselected");
    key(cx, "enter");
    assert!(!selected(cx), "Enter left it unselected");
    assert_eq!(*chosen.borrow(), [1], "Enter told its handler");
    key(cx, "space");
    assert!(selected(cx), "Space selected it again");
    assert_eq!(*chosen.borrow(), [1, 1], "Space told its handler");
    key(cx, "space");
    assert!(selected(cx));
    assert_eq!(*chosen.borrow(), [1, 1], "a second Space told nothing");
}

/// K363: Enter on the current item tells its handler and goes on to what
/// holds the sidebar, a dialog's default button, also on an item Control
/// left unselected; Space stays the sidebar's.
#[gpui::test]
fn enter_goes_on_past_the_sidebar(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::dark());
    let chosen = Chosen::default();
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let inner = sidebar(Some(1), &chosen);
    let held = heard.clone();
    let build: Build = Box::new(move |window, cx| {
        let held = held.clone();
        div()
            .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                held.borrow_mut().push(event.keystroke.key.clone());
            })
            .child(inner(window, cx))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &r, build);
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    activate_key(cx, "enter");
    assert_eq!(*chosen.borrow(), [1], "Enter told the item's handler");
    activate_key(cx, "ctrl-space");
    activate_key(cx, "enter");
    activate_key(cx, "space");
    assert_eq!(
        *heard.borrow(),
        ["enter", "enter"],
        "Enter went on, selected and unselected; Space and Control with Space did not"
    );
}

/// No state moves a row or what is in it.
#[gpui::test]
fn a_hovered_row_keeps_its_box(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &Chosen::default()));
    away(cx);
    let parts = [
        ITEMS[0],
        ITEMS[1],
        ITEMS[2],
        "native-sidebar-icon-0",
        "native-sidebar-text-0",
        "native-sidebar-text-2",
    ];
    let at_rest = parts.map(|name| bounds(cx, name));
    for name in ITEMS {
        let b = bounds(cx, name);
        hover(cx, b);
        assert_eq!(
            parts.map(|name| bounds(cx, name)),
            at_rest,
            "{name} hovered"
        );
        let at = press(cx, name);
        settle(cx);
        assert_eq!(
            parts.map(|name| bounds(cx, name)),
            at_rest,
            "{name} pressed"
        );
        release(cx, at);
        settle(cx);
        assert_eq!(
            parts.map(|name| bounds(cx, name)),
            at_rest,
            "{name} focused"
        );
    }
}

/// gpui-component's `Sidebar` under [`crate::geometry::sidebar`]: 300 wide,
/// folded as it is without it, its line the theme's and the same hovered.
#[gpui::test]
fn the_sidebar_is_300_wide_and_folds_as_before(cx: &mut TestAppContext) {
    use gpui_component::sidebar::{Sidebar as Upstream, SidebarMenu, SidebarMenuItem};
    for (ctx, colour) in schemes().into_iter().zip([0xc6c8c9ff, 0x4c4e51ff]) {
        let r = kde(&ctx);
        let style = crate::geometry::sidebar(&r, px(1000.));
        assert!(style.is_ok());
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let side = |name: &'static str, folded: bool, styled: bool| {
                    let side = Upstream::new(name)
                        .collapsed(folded)
                        .child(SidebarMenu::new().child(SidebarMenuItem::new("Item")));
                    let side = match &style {
                        Ok(style) if styled => side.refine_style(style),
                        _ => side,
                    };
                    div()
                        .h_full()
                        .debug_selector(move || name.into())
                        .child(side)
                };
                div()
                    .size(px(380.))
                    .flex()
                    .child(side("open", false, true))
                    .child(side("folded", true, true))
                    .child(side("plain", true, false))
                    .into_any_element()
            }),
        );
        settle(cx);
        let open = bounds(cx, "open");
        assert_eq!(open.size.width, px(300.));
        assert_eq!(
            bounds(cx, "folded").size.width,
            bounds(cx, "plain").size.width
        );
        let colour: gpui::Hsla = gpui::rgba(colour).into();
        for pointer in [false, true] {
            if pointer {
                hover(cx, open);
            }
            let quads = quads_on(cx, open);
            assert!(
                quads.iter().any(|q| q.border_widths.right.0 > 0.0
                    && q.border_widths.left.0 == 0.0
                    && same(q.border_color, colour)),
                "{colour:?} in {quads:?}"
            );
        }
    }
}

/// material-3 states none of the message, the tag, the badge and the
/// breadcrumb: each widget is gpui-component's, with its handlers.
#[gpui::test]
fn under_material_3_each_is_as_component_draws_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let pressed = Rc::new(Cell::new(0));
    let count = pressed.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            use gpui_component::{alert, breadcrumb, tag};
            let count = count.clone();
            let pair = |name: &'static str, ours: AnyElement, theirs: AnyElement| {
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .debug_selector(named(&format!("{name}-ours")))
                            .child(ours),
                    )
                    .child(
                        div()
                            .debug_selector(named(&format!("{name}-theirs")))
                            .child(theirs),
                    )
            };
            div()
                .w(px(380.))
                .child(pair(
                    "message",
                    Message::new("m", StatusKind::Warning, "Text").into_any_element(),
                    alert::Alert::warning("a", "Text").into_any_element(),
                ))
                .child(pair(
                    "tag",
                    Tag::new("t", "Tag")
                        .on_click(move |_, _, _| count.set(count.get() + 1))
                        .into_any_element(),
                    tag::Tag::secondary().child("Tag").into_any_element(),
                ))
                .child(pair(
                    "badge",
                    Badge::new(StatusKind::Error)
                        .label("New")
                        .into_any_element(),
                    tag::Tag::danger().child("New").into_any_element(),
                ))
                .child(pair(
                    "path",
                    Breadcrumb::new("p")
                        .child("A")
                        .child("B")
                        .into_any_element(),
                    breadcrumb::Breadcrumb::new()
                        .child(breadcrumb::BreadcrumbItem::new("A"))
                        .child(breadcrumb::BreadcrumbItem::new("B"))
                        .into_any_element(),
                ))
                .into_any_element()
        }),
    );
    for (ours, theirs) in [
        ("message-ours", "message-theirs"),
        ("tag-ours", "tag-theirs"),
        ("badge-ours", "badge-theirs"),
        ("path-ours", "path-theirs"),
    ] {
        let (a, b) = (bounds(cx, ours), bounds(cx, theirs));
        assert_eq!(a.size, b.size, "{ours}");
        let colours = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
            quads_within(cx, b)
                .iter()
                .map(|q| (q.background, q.border_color))
                .collect::<Vec<_>>()
        };
        assert_eq!(colours(cx, a), colours(cx, b), "{ours}");
    }
    let tag = bounds(cx, "tag-ours");
    cx.simulate_click(tag.center(), Modifiers::default());
    assert_eq!(pressed.get(), 1);
}

/// The distinct colours of the letters between the top and the bottom of
/// `row`.
#[cfg(feature = "gpui-fast")]
fn letters_in(cx: &mut VisualTestContext, row: Bounds<Pixels>) -> Vec<gpui::Hsla> {
    cx.update(|window, _| {
        let row = row.scale(window.scale_factor());
        let mut inks: Vec<gpui::Hsla> = Vec::new();
        for (glyph, colour) in scene_read::scene_glyphs(window) {
            let y = glyph.center().y;
            let within = y >= row.top() && y < row.bottom();
            if within && !inks.iter().any(|ink| same(*ink, colour)) {
                inks.push(colour);
            }
        }
        inks
    })
}

/// Every preset states its hovered, pressed or chosen item, most of them
/// none at rest: the sidebar is the theme's under each, the item under the
/// pointer filled and lettered as `sidebar.item` and `sidebar.item_label`
/// state it at `HOVER`, the one pressed under it at `HOVER` and `PRESSED`,
/// the chosen one at `SELECTED`, and an item no longer chosen as at rest, the pointer still where it chose the other.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn every_presets_sidebar_items_are_the_themes(cx: &mut TestAppContext) {
    let unfocused = WidgetState::UNFOCUSED_VIEW;
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            r.typography.line_height_multiplier = 1.5;
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let chosen = Chosen::default();
            let mut app = super::dimmed::lettered(cx);
            app.update(|cx| cx.set_reduce_motion(true));
            let cx = window_with_preset_resolved(&mut app, &r, sidebar(Some(0), &chosen));
            away(cx);
            settle(cx);
            if cx.debug_bounds("side").is_none() {
                faults.push(format!("{what}: gpui-component's sidebar"));
                continue;
            }
            let mut check = |cx: &mut VisualTestContext, ix: usize, state: WidgetState| {
                let row = bounds(cx, ITEMS[ix]);
                let ink = crate::text_color_of(&r.sidebar.item_label(state));
                let inks = letters_in(cx, row);
                if inks.len() != 1 || !inks.iter().zip(ink).all(|(a, b)| same(*a, b)) {
                    faults.push(format!("{what}, {ix} {state:?}: {inks:?}, not {ink:?}"));
                }
                let fill = crate::fill_of(&r.sidebar.item(state), "sidebar.item");
                let fill = fill.ok().flatten().filter(|fill| fill.a > 0.0);
                let quads = quads_within(cx, row);
                let mut fills = quads.iter().filter_map(|q| q.background.as_solid());
                let drawn = match fill {
                    Some(fill) => fills.any(|c| same(c, fill)),
                    None => fills.all(|c| c.is_transparent()),
                };
                if !drawn {
                    faults.push(format!("{what}, {ix} {state:?}: the fill, not {fill:?}"));
                }
            };
            check(cx, 0, WidgetState::SELECTED | unfocused);
            check(cx, 1, unfocused);
            let at = bounds(cx, ITEMS[1]).center();
            cx.simulate_mouse_move(at, None, Modifiers::default());
            settle(cx);
            check(cx, 1, WidgetState::HOVER | unfocused);
            // The press gives the sidebar the focus.
            cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
            settle(cx);
            // macOS 15 and 26 draw it chosen at the press, 27 after the click
            // (macos-rows.md MAC-57.22).
            let at_press = r.sidebar.interaction
                == Some(native_theme::SidebarInteraction::NsOutlineView)
                && r.sidebar.selects_at_press != Some(false);
            let held = WidgetState::HOVER | WidgetState::PRESSED;
            check(
                cx,
                1,
                if at_press {
                    held | WidgetState::SELECTED
                } else {
                    held
                },
            );
            cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
            assert_eq!(*chosen.borrow(), [1], "{what}");
            let after = bounds(cx, "after").center();
            cx.simulate_click(after, Modifiers::default());
            settle(cx);
            check(cx, 0, unfocused);
            check(cx, 1, WidgetState::SELECTED | unfocused);
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// gpui-component's sidebar, where the theme's cannot be drawn: an item a
/// click chose and a click on another left, the pointer going straight from
/// one to the other, has its resting letters again, under every preset.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_item_a_stock_sidebar_left_is_lettered_at_rest(cx: &mut TestAppContext) {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = super::dimmed::with_a_stock_side_bar(preset_resolved(preset, &ctx));
            r.typography.line_height_multiplier = 1.5;
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let chosen = Chosen::default();
            let mut app = super::dimmed::lettered(cx);
            app.update(|cx| cx.set_reduce_motion(true));
            let cx = window_with_preset_resolved(&mut app, &r, sidebar(Some(2), &chosen));
            away(cx);
            settle(cx);
            // Its rows under its 12 px inset, 28 px high and 8 px apart.
            let rem = cx.update(|window, _| window.rem_size());
            let row = |ix: f32| {
                Bounds::new(
                    point(px(0.), rem * (0.75 + 2.25 * ix)),
                    gpui::size(px(200.), rem * 1.75),
                )
            };
            let rest = letters_in(cx, row(0.));
            assert_eq!(rest.len(), 1, "{what}: {rest:?}");
            for ix in [0., 1.] {
                let at = row(ix).center();
                cx.simulate_mouse_move(at, None, Modifiers::default());
                settle(cx);
                cx.simulate_click(at, Modifiers::default());
                settle(cx);
            }
            assert_eq!(*chosen.borrow(), [0, 1], "{what}");
            assert_eq!(letters_in(cx, row(0.)), rest, "{what}");
        }
    }
}

#[gpui::test]
fn without_a_drawable_panel_the_sidebar_is_components(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let r = super::dimmed::with_a_stock_side_bar(r);
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(0), &chosen));
    settle(cx);
    assert!(cx.debug_bounds("side").is_none(), "none of ours is drawn");
    let button = cx.update(|_, cx| cx.theme().sidebar);
    let (width, window_width) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let width = scene_read::scene_quads(window)
            .iter()
            .find(|q| q.background.as_solid().is_some_and(|c| same(c, button)))
            .map(|q| px(q.bounds.size.width.0 / scale));
        (width, f32::from(window.viewport_size().width))
    });
    let want = match r.sidebar.width {
        Some(width) => px(width.in_window(window_width)),
        None => SIDEBAR_WIDTH,
    };
    assert_eq!(width, Some(want));
    // Its first item lies under its 12 px inset.
    cx.simulate_click(point(px(60.), px(28.)), Modifiers::default());
    assert_eq!(*chosen.borrow(), [0]);
}

/// Space on a tag's remove button removes the tag, whether a press on the
/// tag itself does something or not.
#[gpui::test]
fn space_on_the_remove_button_removes_the_tag(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let kept = log.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let say = |what: &'static str| {
                let log = kept.clone();
                move |_: &gpui::ClickEvent, _: &mut Window, _: &mut gpui::App| {
                    log.borrow_mut().push(what);
                }
            };
            div()
                .flex()
                .items_start()
                .child(Tag::new("only", "Only").on_remove(say("remove only")))
                .child(
                    Tag::new("both", "Both")
                        .on_click(say("click"))
                        .on_remove(say("remove both")),
                )
                .into_any_element()
        }),
    );
    for wanted in ["remove only", "click", "remove both"] {
        focus_next(cx);
        activate_key(cx, "space");
        assert_eq!(log.borrow_mut().drain(..).collect::<Vec<_>>(), [wanted]);
    }
}

/// The gpui audit's row 2, the tag's Space hold gated: where the theme
/// leaves `button.interaction` unstated (kde-breeze's look kept), a tag is
/// gpui-base's button: Space, held, draws no press, and its release clicks
/// it.
#[gpui::test]
fn without_qabstractbutton_a_tags_space_is_gpui_bases(cx: &mut TestAppContext) {
    let mut r = kde(&ThemeContext::light());
    r.button.interaction = None;
    let clicks = Rc::new(Cell::new(0));
    let kept = clicks.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let kept = kept.clone();
            Tag::new("tag", "Tag")
                .on_click(move |_, _, _| kept.set(kept.get() + 1))
                .into_any_element()
        }),
    );
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    focus_next(cx);
    let [rest, held] = super::button::space_held_look(cx);
    assert_eq!(held, rest, "Space held draws a press");
    assert_eq!(clicks.get(), 1, "the release clicks it");
}

/// A badge without children stands beside its neighbour: a count and an
/// icon, where the theme states a badge, where it does not and without a
/// theme.
#[gpui::test]
fn a_badge_by_itself_takes_its_room_in_kde(cx: &mut TestAppContext) {
    badges_by_themselves(cx, Some((Preset::KdeBreeze, ThemeContext::light())));
}

#[gpui::test]
fn a_badge_by_itself_takes_its_room_in_adwaita(cx: &mut TestAppContext) {
    badges_by_themselves(cx, Some((Preset::Adwaita, ThemeContext::light())));
}

#[gpui::test]
fn a_badge_by_itself_takes_its_room_without_a_theme(cx: &mut TestAppContext) {
    badges_by_themselves(cx, None);
}

fn badges_by_themselves(cx: &mut TestAppContext, theme: Option<(Preset, ThemeContext)>) {
    let cx = window_with(
        cx,
        theme,
        Box::new(|_, _| {
            let icon = gpui_component::IconName::Info;
            let badge = || Badge::new(StatusKind::Error);
            let named = |name: &'static str, badge: Badge| {
                div().debug_selector(named(name)).flex_none().child(badge)
            };
            div()
                .flex()
                .items_start()
                .child(named("count", badge().count(7)))
                .child(named("icon", badge().icon(icon.clone())))
                .child(named("label", badge().label("New")))
                .child(named("both", badge().label("New").icon(icon.clone())))
                .child(named("none", badge().count(0)))
                .child(named("none-icon", badge().count(0).icon(icon)))
                .into_any_element()
        }),
    );
    let mut end = px(0.);
    for name in ["count", "icon", "label", "both", "none-icon"] {
        let b = bounds(cx, name);
        assert!(b.left() >= end, "{name} covers its neighbour");
        assert!(b.size.width >= px(12.), "{name}: {b:?}");
        assert!(b.size.height >= px(12.), "{name}: {b:?}");
        assert!(
            quads_within(cx, b)
                .iter()
                .any(|q| q.background.as_solid().is_some_and(|c| c.a > 0.0)),
            "{name}: a fill of its own"
        );
        end = b.right();
    }
    assert_eq!(bounds(cx, "none").size.width, px(0.));
    let (label, both) = (bounds(cx, "label"), bounds(cx, "both"));
    assert!(
        both.size.width > label.size.width + px(8.),
        "the icon is kept"
    );
}

/// A key after a click moves on from the clicked item and chooses the
/// item it reaches, which shows the place as the selection; no item is
/// drawn hovered for the keys, where kde-breeze states no ring for the
/// sidebar, as KDE's page list draws none (kde-more.md K278).
#[gpui::test]
fn a_key_after_a_click_shows_its_place(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, sidebar(None, &chosen));
    let marked = |cx: &mut VisualTestContext, ix: usize| {
        let hover = r.sidebar.item(WidgetState::HOVER);
        let line = crate::widgets::stroke_sides_of(&hover, "sidebar.item")
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .next();
        let fill = crate::fill_of(&hover, "sidebar.item").ok().flatten();
        let b = bounds(cx, ITEMS[ix]).inset(px(1.));
        quads_on(cx, b).iter().any(|q| {
            line.is_some_and(|(line, _)| q.border_widths.top.0 > 0.0 && same(q.border_color, line))
                || q.background
                    .as_solid()
                    .zip(fill)
                    .is_some_and(|(a, b)| a.a > 0.0 && same(a, b))
        })
    };
    let selected = |cx: &mut VisualTestContext, ix: usize| {
        let b = bounds(cx, ITEMS[ix]).inset(px(1.));
        check_body(
            cx,
            b,
            &r.sidebar.item(WidgetState::SELECTED),
            1.0,
            ITEMS[ix],
        );
    };
    click_on(cx, ITEMS[0]);
    away(cx);
    for ix in 0..3 {
        assert!(!marked(cx, ix), "{ix} after the click");
    }
    for (step, ix) in [(1, 1), (2, 2)] {
        activate_key(cx, "down");
        settle(cx);
        selected(cx, ix);
        for ix in 0..3 {
            assert!(!marked(cx, ix), "{ix} after Down {step}");
        }
    }
    click_on(cx, ITEMS[0]);
    away(cx);
    selected(cx, 0);
    assert_eq!(*chosen.borrow(), [0, 1, 2, 0]);
}

/// The keyboard's place is the chosen item's again once the application
/// chooses another or the number of items changes; where the application
/// chooses none, the current item stays where it was (kde-more.md K278).
#[gpui::test]
fn the_keyboards_place_follows_the_applications_choice(cx: &mut TestAppContext) {
    let state = Rc::new(Cell::new((0, 4)));
    let shown = state.clone();
    let chosen = Chosen::default();
    let log = chosen.clone();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let (selected, count) = shown.get();
            (0..count)
                .fold(Sidebar::new("side"), |side, ix| {
                    let log = log.clone();
                    side.item(
                        SidebarItem::new(format!("{ix}"))
                            .selected(ix == selected)
                            .on_click(move |_, _, _| log.borrow_mut().push(ix)),
                    )
                })
                .into_any_element()
        }),
    );
    focus_next(cx);
    settle(cx);
    let key = |cx: &mut VisualTestContext, key: &str| {
        activate_key(cx, key);
        settle(cx);
    };
    let set = |cx: &mut VisualTestContext, to: (usize, usize)| {
        state.set(to);
        cx.update(|window, _| window.refresh());
        settle(cx);
    };
    key(cx, "end");
    key(cx, "enter");
    assert_eq!(*chosen.borrow(), [3, 3], "End chose the last");
    set(cx, (1, 4));
    key(cx, "enter");
    assert_eq!(*chosen.borrow(), [3, 3, 1], "another is chosen");
    key(cx, "down");
    key(cx, "enter");
    assert_eq!(*chosen.borrow(), [3, 3, 1, 2, 2], "Down chose the next");
    set(cx, (1, 3));
    key(cx, "enter");
    assert_eq!(*chosen.borrow(), [3, 3, 1, 2, 2, 1], "one is gone");
    set(cx, (2, 3));
    set(cx, (3, 3));
    key(cx, "enter");
    assert_eq!(
        *chosen.borrow(),
        [3, 3, 1, 2, 2, 1, 2],
        "none chosen: the current item stays"
    );
}

/// A part pressed with the pointer is under it too: Breeze's hover outline
/// stays on a pressed breadcrumb item.
#[gpui::test]
fn a_pressed_breadcrumb_item_keeps_its_outline(cx: &mut TestAppContext) {
    for ctx in schemes() {
        let r = kde(&ctx);
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                Breadcrumb::new("path")
                    .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
                    .child("Here")
                    .into_any_element()
            }),
        );
        let both = r.breadcrumb.item(WidgetState::HOVER | WidgetState::PRESSED);
        assert_ne!(both, r.breadcrumb.item(WidgetState::PRESSED));
        press(cx, "native-crumb-0");
        settle(cx);
        let b = bounds(cx, "native-crumb-0");
        check_body(cx, b, &both, 1.0, "pressed");
    }
}

/// The bar's direction, for the two tests of long contents.
fn in_both_directions(cx: &mut TestAppContext, check: impl Fn(&mut TestAppContext, bool)) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| {
            match direction {
                Direction::Rtl => gpui_base::LayoutDirection::Rtl,
                _ => gpui_base::LayoutDirection::Ltr,
            }
            .set_global(cx);
        });
        check(cx, direction == Direction::Rtl);
    }
}

/// A path longer than its place stays in it and shows its last item; a
/// short one is as wide as its items.
#[gpui::test]
fn a_long_path_is_cut_off_at_its_start(cx: &mut TestAppContext) {
    in_both_directions(cx, |cx, rtl| {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let r = kde(&ThemeContext::light().with_direction(direction));
        let cx = window_with_preset_resolved(cx, &r, long_path());
        let bar = bounds(cx, "long");
        assert_eq!(bar.size.width, px(160.), "rtl {rtl}");
        let last = bounds(cx, "native-crumb-4");
        assert!(
            last.left() >= bar.left() && last.right() <= bar.right(),
            "rtl {rtl}: {last:?} in {bar:?}"
        );
        let first = bounds(cx, "native-crumb-0");
        if rtl {
            assert!(first.left() > bar.right(), "the path's start is cut off");
            assert!(last.left() - bar.left() <= px(4.));
        } else {
            assert!(first.right() < bar.left(), "the path's start is cut off");
            assert!(bar.right() - last.right() <= px(4.));
        }
    });
}

/// Right to left a path runs from the right, each arrow between its items.
#[gpui::test]
fn a_path_is_mirrored_with_its_arrows(cx: &mut TestAppContext) {
    in_both_directions(cx, |cx, rtl| {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let r = kde(&ThemeContext::light().with_direction(direction));
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .child(Breadcrumb::new("path").child("Home").child("Here"))
                    .into_any_element()
            }),
        );
        let home = bounds(cx, "native-crumb-0");
        let arrow = bounds(cx, "native-crumb-arrow");
        let here = bounds(cx, "native-crumb-1");
        if rtl {
            assert_eq!(home.left(), arrow.right());
            assert_eq!(arrow.left(), here.right());
        } else {
            assert_eq!(home.right(), arrow.left());
            assert_eq!(arrow.right(), here.left());
        }
    });
}

/// A tag narrower than its text ends it in an ellipsis and keeps its remove
/// button.
#[gpui::test]
fn a_long_tag_stays_in_its_place(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, long_tag());
    let (tag, label) = (bounds(cx, "tag"), bounds(cx, "tag-label"));
    assert_eq!(tag.size, gpui::size(px(120.), px(28.)));
    assert_eq!(tag.right() - label.right(), px(28.), "the remove button");
}

/// A tag and a path longer than their places.
fn long_tag() -> Build {
    Box::new(|_, _| {
        div()
            .flex()
            .items_start()
            .w(px(120.))
            .child(
                Tag::new("tag", "A label much longer than its place is wide")
                    .on_click(|_, _, _| {})
                    .on_remove(|_, _, _| {}),
            )
            .into_any_element()
    })
}

fn long_path() -> Build {
    Box::new(|_, _| {
        let names = ["Home", "Documents", "Projects", "Pictures", "Here"];
        div()
            .p(px(40.))
            .flex()
            .flex_col()
            .items_start()
            .w(px(240.))
            .child(Breadcrumb::new("long").children(names))
            .into_any_element()
    })
}

/// No letter of a long path or tag is painted outside the part's text,
/// read from the glyphs, which GPUI Fast alone gives a test.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn what_does_not_fit_is_not_painted(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    in_both_directions(&mut app, |app, rtl| {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let r = kde(&ThemeContext::light().with_direction(direction));
        for (name, build) in [("long", long_path()), ("tag-label", long_tag())] {
            let cx = window_with_preset_resolved(app, &r, build);
            let b = bounds(cx, name);
            let (b, painted) = cx.update(|window, _| {
                (
                    b.scale(window.scale_factor()),
                    scene_read::scene_glyphs(window),
                )
            });
            assert!(!painted.is_empty());
            for (glyph, _) in &painted {
                assert!(
                    glyph.left().0 >= b.left().0 - 1.0 && glyph.right().0 <= b.right().0 + 1.0,
                    "{name}, rtl {rtl}: {glyph:?} outside {b:?}"
                );
            }
        }
    });
}

/// K757's gate: under kde-breeze (`message.icon_centred_up_to` 37) the
/// icon is centred beside a line, an odd spare's half pixel down (K758),
/// and 4 below the content's top beside a text over 37 high; where the
/// theme leaves the height unstated, 5 below the top beside both, as
/// gpui-component's `Alert`.
#[gpui::test]
fn a_messages_icon_stands_as_the_themes_centring_puts_it(base: &mut TestAppContext) {
    const LONG: &str =
        "A text of many more words than one line of a message this narrow holds, at any text scale";
    let mut off = Vec::new();
    for up_to in [Some(37.0_f32), None] {
        for text in ["Text", LONG] {
            let mut r = kde(&ThemeContext::light());
            r.message.icon_centred_up_to = up_to;
            let mut app = base.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    div()
                        .w(px(300.))
                        .child(Message::new("m", StatusKind::Warning, text))
                        .into_any_element()
                }),
            );
            redraw(cx);
            let row = bounds(cx, "native-message-texts");
            let icon = bounds(cx, "native-message-icon");
            let (high, size) = (f32::from(row.size.height), f32::from(icon.size.height));
            let want = match up_to {
                Some(up_to) if high.ceil() <= up_to => ((high - size) / 2.0).ceil(),
                Some(_) => 4.0,
                None => 5.0,
            };
            if text == LONG {
                assert!(high > 37.0, "precondition: the long text is {high} high");
            } else {
                assert!(high <= 37.0, "precondition: the line is {high} high");
            }
            let got = f32::from(icon.top() - row.top());
            if got != want {
                off.push(format!("{up_to:?}, a row {high} high: {got}, not {want}"));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// windows.md E140: a message under windows-11 draws two pictures, the icon of
/// its kind in `message.icon`'s size and one colour and the kind's symbol in
/// `message.symbol`'s, the symbol in the icon's place; under kde-breeze the
/// icon alone, in its own colours. Empty boxes stand in for the drawings,
/// which Windows alone has. With the symbol not laid, or in the icon's or the
/// text's colour, what was asked for differs.
#[gpui::test]
fn a_message_draws_its_icon_and_its_symbol(base: &mut TestAppContext) {
    use crate::icons::OwnColours;
    use crate::widgets::named_icon::{Named, StandIn, SymbolOf};
    use native_theme::icons::IconRole;
    let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let breeze = kde(&ThemeContext::light());
    for (kind, name) in KINDS {
        let role = IconRole::for_message(kind);
        for (r, two) in [(&windows, true), (&breeze, false)] {
            let mut base = base.clone();
            base.update(|cx| cx.set_global(StandIn::default()));
            let cx = window_with_preset_resolved(
                &mut base,
                r,
                Box::new(move |_, _| Message::new("m", kind, "Text").into_any_element()),
            );
            cx.update(|_, cx| cx.set_global(StandIn::default()));
            repaint(cx);
            let (icon, symbol) = (r.message.icon(kind), r.message.symbol(kind));
            let mut want = vec![(
                Named::Role(role),
                px(icon.size),
                OwnColours::of(&icon),
                two.then_some(icon.color),
            )];
            if two {
                assert_ne!(symbol.color, icon.color, "{name}: precondition");
                want.push((
                    Named::Symbol(SymbolOf(kind)),
                    px(symbol.size),
                    OwnColours::of(&symbol),
                    Some(symbol.color),
                ));
            }
            let asked = cx.update(|_, cx| cx.global::<StandIn>().0.clone());
            // Each frame drawn asks for the same.
            assert!(
                !asked.is_empty() && asked.chunks(want.len()).all(|frame| frame == want),
                "{name}, of two pictures {two}: {asked:?}, not {want:?}"
            );
            if two {
                let place = bounds(cx, "native-message-icon");
                let laid = bounds(cx, "native-icon-message-symbol");
                assert_eq!(laid.center(), place.center(), "{name}");
            }
        }
    }
}

/// windows.md E140: on a message's icon lies the symbol the set names for its
/// kind, its middle on the icon's, and KDE's set names none. Without the
/// second picture there is nothing to lay.
#[gpui::test]
fn a_messages_symbol_lies_on_its_icon(cx: &mut TestAppContext) {
    use crate::widgets::message::laid_on;
    use crate::widgets::named_icon::{SymbolOf, one_colour};
    use native_theme::icons::{IconProvider as _, IconSet, message_symbol_name};
    for (kind, _) in KINDS {
        let symbol = SymbolOf(kind);
        let fluent = symbol.icon_name(IconSet::SegoeFluent);
        assert!(fluent.is_some(), "{kind:?}");
        assert_eq!(fluent, message_symbol_name(kind, IconSet::SegoeFluent));
        assert_eq!(symbol.icon_name(IconSet::Freedesktop), None, "{kind:?}");
    }
    let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let style = windows.message.symbol(StatusKind::Error);
    assert_eq!(one_colour(&style), Some(style.color));
    let breeze = kde(&ThemeContext::light()).message.icon(StatusKind::Error);
    assert_eq!(one_colour(&breeze), None, "KDE's own colours");

    let part = |name: &'static str, side: f32| {
        div()
            .size(px(side))
            .debug_selector(move || name.into())
            .into_any_element()
    };
    let cx = window_with_preset_resolved(
        cx,
        &windows,
        Box::new(move |_, _| {
            let icon = laid_on(part("disc", 16.), Some(part("symbol", 10.)));
            div().flex().child(icon).into_any_element()
        }),
    );
    redraw(cx);
    let [disc, symbol] = ["disc", "symbol"].map(|name| bounds(cx, name));
    assert_eq!(symbol.size, gpui::size(px(10.), px(10.)));
    assert_eq!(symbol.center(), disc.center());
}

/// A message's text wraps beside its icon, at text scale 2 and right to
/// left too, and the box grows with it.
#[gpui::test]
fn a_long_message_wraps(cx: &mut TestAppContext) {
    in_both_directions(cx, |cx, rtl| {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        for scale in [1.0, 2.0] {
            let ctx = ThemeContext::light()
                .with_text_scale(scale)
                .with_direction(direction);
            let r = kde(&ctx);
            let cx = window_with_preset_resolved(
                cx,
                &r,
                Box::new(|_, _| {
                    div()
                        .w(px(300.))
                        .child(Message::new("short", StatusKind::Warning, "Text"))
                        .child(
                            Message::new(
                                "long",
                                StatusKind::Warning,
                                "A text of many more words than one line of a message this narrow holds, at any text scale",
                            )
                            .on_close(|_, _, _| {}),
                        )
                        .into_any_element()
                }),
            );
            let what = format!("rtl {rtl} at {scale}");
            let (short, long) = (bounds(cx, "short"), bounds(cx, "long"));
            assert_eq!(long.size.width, px(300.), "{what}");
            assert!(long.size.height > short.size.height, "{what}");
            // The long one's text, the last laid out under this name.
            let text = bounds(cx, "native-message-text");
            assert!(
                text.left() > long.left()
                    && text.right() < long.right()
                    && text.top() > long.top()
                    && text.bottom() < long.bottom(),
                "{what}: {text:?} in {long:?}"
            );
            // The icon's end is the wider one: the close button is smaller.
            let line = f32::from(short.size.height);
            assert!(f32::from(text.size.height) > line / 2., "{what}");
        }
    });
}

/// A screen reader is told a button only of a tag with a handler.
#[gpui::test]
fn a_tag_without_a_handler_is_no_button(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .child(Tag::new("inert", "Inert"))
                .child(Tag::new("held", "Removable").on_remove(|_, _, _| {}))
                .child(Tag::new("live", "Live").on_click(|_, _, _| {}))
                .into_any_element()
        }),
    );
    let nodes = a11y_tree(cx);
    for (label, role) in [
        ("Inert", "Label"),
        ("Removable", "Group"),
        ("Remove", "Button"),
        ("Live", "Button"),
    ] {
        let told = |key: &str, value: &str, n: &serde_json::Value| {
            n.get(key).and_then(|v| v.as_str()) == Some(value)
        };
        assert!(
            nodes
                .iter()
                .any(|n| told("label", label, n) && told("role", role, n)),
            "{label}: {nodes:?}"
        );
    }
}

/// §16.7 (core round 69, K972): a kde-breeze title bar lays the window's
/// icon out in the title bar's direction, `title_bar_direction`. Left to
/// right the 20 box stands at (4, 4) to (23, 23); with `direction` Rtl at
/// x w − 24 to w − 5, rows 4 to 23, a 64 px pixmap scaled to the box, as
/// KWin in a right-to-left locale draws it (kde-more.md K952, K972, as
/// corrected 2026-12-25: x 616..635 of 640); with `direction` Rtl and
/// `decoration_direction` Ltr as left to right. gpui-component's window
/// controls are left out: they follow the platform's button layout, which
/// the connector cannot set (`window_icon`), and the test scene gives no
/// read of an image's pixels, so the pixmap's halves are not checked.
#[gpui::test]
fn the_window_icon_lies_in_the_title_bars_direction(cx: &mut TestAppContext) {
    use gpui_component::TitleBar;
    use native_theme::{Preset, ThemeContext};
    let pixmap: Vec<u8> = (0..64 * 64)
        .flat_map(|at| {
            if at % 64 < 32 {
                [0xff, 0x00, 0x00, 0xff]
            } else {
                [0x00, 0x00, 0xff, 0xff]
            }
        })
        .collect();
    let cases = [
        (ThemeContext::light(), false),
        (ThemeContext::light().with_direction(Direction::Rtl), true),
        (
            ThemeContext::light()
                .with_direction(Direction::Rtl)
                .with_decoration_direction(Direction::Ltr),
            false,
        ),
    ];
    for (context, rtl) in cases {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        assert_eq!(
            r.context.title_bar_direction() == Direction::Rtl,
            rtl,
            "{context:?}"
        );
        let data = native_theme::icons::IconData::rgba(64, 64, pixmap.clone());
        let icon = data.and_then(|data| crate::icons::WindowIcon::new(&r, &data));
        assert!(icon.is_some(), "{context:?}: the icon converts");
        let laid = r.clone();
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let lead = crate::icons::window_icon(&laid, icon.as_ref())
                    .ok()
                    .flatten();
                let mut bar = TitleBar::new().window_controls(false);
                if let Ok(style) = crate::geometry::title_bar(&laid) {
                    *bar.style() = style;
                }
                let label = gpui::div().child("Title");
                let bar = if rtl {
                    bar.child(label).children(lead)
                } else {
                    bar.children(lead).child(label)
                };
                div()
                    .w(px(640.))
                    .debug_selector(|| "title-bar".into())
                    .child(bar)
                    .into_any_element()
            }),
        );
        let bar = bounds(cx, "title-bar");
        let frame = bounds(cx, "native-window-icon");
        let image = bounds(cx, "native-window-icon-image");
        let x = f32::from(frame.left() - bar.left());
        let want_x = if rtl { 640. - 24. } else { 4. };
        assert_eq!(
            (x, f32::from(frame.top() - bar.top())),
            (want_x, 4.),
            "{context:?}: the box's corner"
        );
        assert_eq!(frame.size, gpui::size(px(20.), px(20.)), "{context:?}");
        assert_eq!(
            bar.size.height,
            px(28.),
            "{context:?}: K914, the bar 28 high"
        );
        assert_eq!(image, frame, "{context:?}: the 64 px pixmap fills the box");
    }
}

/// K972 (§16.7): in a window that draws its own decoration, the connector's
/// `TitleBar` under kde-breeze draws the caption buttons as its
/// `caption_layout` lays them, gpui-component's controls off, so each is
/// there once: left to right minimise, maximise and close at the right
/// end, close at the bar's edge; right to left at the left end, close the
/// leftmost, at the bar's left edge, the bar mirrored whole (K987). Close
/// calls the bar's `on_close_window`; a right press on it closes nothing and
/// opens no window menu (the test window's `show_window_menu` panics).
/// Under adwaita the close button stands alone (gnome-rows.md GN-1, GN-19).
/// Under material-3, which states no layout, and in a window the system
/// decorates, the bar is gpui-component's with its own controls.
#[cfg(target_os = "linux")]
#[gpui::test]
fn the_caption_buttons_follow_the_layout_in_the_title_bars_direction(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let cases = [
        (Preset::KdeBreeze, ThemeContext::light(), true, Some(false)),
        (
            Preset::KdeBreeze,
            ThemeContext::light().with_direction(Direction::Rtl),
            true,
            Some(true),
        ),
        (Preset::KdeBreeze, ThemeContext::light(), false, None),
        (Preset::Adwaita, ThemeContext::light(), true, Some(false)),
        (Preset::Material3, ThemeContext::light(), true, None),
    ];
    for (preset, context, client, rtl) in cases {
        let r = preset_resolved(preset, &context);
        let close_alone = preset == Preset::Adwaita;
        let closed = Rc::new(Cell::new(0));
        let count = closed.clone();
        let laid = r.clone();
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let count = count.clone();
                // The bar as the connector's title bar is laid: its height
                // where the theme states one (K1109's buttons in a 28 bar).
                let mut bar = crate::widgets::TitleBar::new()
                    .on_close_window(move |_, _, _| count.set(count.get() + 1));
                if let Ok(style) = crate::geometry::title_bar(&laid) {
                    *bar.style() = style;
                }
                div()
                    .w(px(640.))
                    .debug_selector(|| "title-bar".into())
                    .child(bar.child(div().child("Title")))
                    .into_any_element()
            }),
        );
        if client {
            let handle = cx.update(|window, _| window.window_handle());
            let tiling = gpui::Tiling::default();
            cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
        }
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let nodes = a11y_tree(cx);
        let told = |key: &str, value: &str, n: &serde_json::Value| {
            n.get(key).and_then(|v| v.as_str()) == Some(value)
        };
        // A window the system decorates draws no controls of either.
        for label in ["Minimize", "Maximize", "Close"] {
            let drawn = nodes
                .iter()
                .filter(|n| told("label", label, n) && told("role", "Button", n))
                .count();
            assert_eq!(
                drawn,
                usize::from(client && (!close_alone || label == "Close")),
                "{preset:?} {context:?}: {label}: {nodes:?}"
            );
        }
        let Some(rtl) = rtl else {
            assert!(
                cx.debug_bounds("native-caption-close").is_none(),
                "{preset:?}, client decorated {client}: gpui-component's own controls"
            );
            continue;
        };
        if close_alone {
            let drawn = [
                "native-caption-minimize",
                "native-caption-maximize",
                "native-caption-close",
            ]
            .map(|name| cx.debug_bounds(name).is_some());
            assert_eq!(drawn, [false, false, true], "{preset:?}");
            continue;
        }
        let bar = bounds(cx, "title-bar");
        let [min, max, close] = [
            "native-caption-minimize",
            "native-caption-maximize",
            "native-caption-close",
        ]
        .map(|name| bounds(cx, name));
        // K1109 (core round 76): each button 20 square, 4 below the bar's
        // top, the trailing one 4 from the trailing edge, at a pitch of 24.
        for (name, button) in [("minimise", min), ("maximise", max), ("close", close)] {
            assert_eq!(
                (button.size, button.top() - bar.top()),
                (gpui::size(px(20.), px(20.)), px(4.)),
                "{context:?}: {name}"
            );
        }
        if rtl {
            assert!(
                close.right() <= max.left() && max.right() <= min.left(),
                "close, maximise, minimise from the left: {close:?} {max:?} {min:?}"
            );
            assert_eq!(
                (
                    close.left() - bar.left(),
                    max.left() - close.left(),
                    min.left() - max.left()
                ),
                (px(4.), px(24.), px(24.)),
                "close 4 from the left edge, a pitch of 24"
            );
        } else {
            assert!(
                min.right() <= max.left() && max.right() <= close.left(),
                "minimise, maximise, close from the left: {min:?} {max:?} {close:?}"
            );
            assert_eq!(
                (
                    bar.right() - close.right(),
                    close.left() - max.left(),
                    max.left() - min.left()
                ),
                (px(4.), px(24.), px(24.)),
                "close 4 from the right edge, a pitch of 24"
            );
        }
        let right = gpui::MouseButton::Right;
        cx.simulate_mouse_down(close.center(), right, Modifiers::default());
        cx.simulate_mouse_up(close.center(), right, Modifiers::default());
        settle(cx);
        assert_eq!(closed.get(), 0, "{context:?}: a right press closes nothing");
        cx.simulate_click(close.center(), Modifiers::default());
        settle(cx);
        assert_eq!(closed.get(), 1, "{context:?}: close calls on_close_window");
    }
}

/// K972: kde-breeze's caption keeps the buttons the window supports
/// (`Window::window_controls`), close always, and draws a maximised
/// window's maximise button as restore.
#[test]
fn the_caption_keeps_the_supported_buttons_and_restores_a_maximised_window() {
    use crate::widgets::caption_bar::Caption;
    use native_theme::{CaptionButtonKind as K, Preset, ThemeContext};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let all = gpui::WindowControls::default();
    let kinds = |maximized: bool, supported: gpui::WindowControls| {
        let caption = Caption::of(&r, maximized, supported);
        assert!(
            matches!(caption, Ok(Some(_))),
            "kde-breeze's caption maps: {caption:?}"
        );
        caption
            .ok()
            .flatten()
            .map(|c| {
                c.leading
                    .iter()
                    .chain(&c.trailing)
                    .map(|(kind, _)| *kind)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    assert_eq!(kinds(false, all), [K::Minimize, K::Maximize, K::Close]);
    assert_eq!(kinds(true, all), [K::Minimize, K::Restore, K::Close]);
    let none = gpui::WindowControls {
        fullscreen: false,
        maximize: false,
        minimize: false,
        window_menu: false,
    };
    assert_eq!(kinds(false, none), [K::Close]);
    let no_minimize = gpui::WindowControls {
        minimize: false,
        ..all
    };
    assert_eq!(kinds(true, no_minimize), [K::Restore, K::Close]);
}

/// A caption button's look takes the least size, the margin and the solid
/// fill its part states in each pointer state, the icon's colour in each
/// and its size at rest; it refuses, at the part's or the icon's home, a
/// property it does not draw, a most size other than the least, a fill of
/// layers, a length that is no finite 0 or more, and an icon size under the
/// pointer other than the resting one, a transition that is not at once
/// where the fill is no pill and corners other than a pill.
/// `caption_unmapped` is empty under kde-breeze (a layout and its looks,
/// K1124 to K1128) and adwaita (the close button's, GN-19, GN-84.9).
#[test]
fn a_caption_buttons_look_takes_its_values_and_refuses_what_it_does_not_draw() {
    use crate::widgets::caption_bar::ButtonLook;
    use native_theme::{
        BlendMode, Color, IconStated, IconStyle, Paint, PaintLayer, PartStated, PartStyle, Preset,
        ThemeContext, WidgetState,
    };
    const RED: Color = Color::rgb(1., 0., 0.);
    const BLUE: Color = Color::rgb(0., 0., 1.);
    const GREEN: Color = Color::rgb(0., 1., 0.);
    const BLACK: Color = Color::rgb(0., 0., 0.);
    const HOMES: (&str, &str) = ("part", "icon");
    let hovered = |state: WidgetState| state.contains(WidgetState::HOVER);
    let pressed = |state: WidgetState| state.contains(WidgetState::PRESSED);
    let part = |state: WidgetState| {
        let mut p = PartStyle::default();
        p.stated = PartStated::FILL | PartStated::MARGIN_TOP | PartStated::MARGIN_LEFT;
        p.min_size = [Some(30.), Some(if hovered(state) { 26. } else { 24. })];
        p.margin.top = if pressed(state) { 3. } else { 2. };
        p.margin.left = 1.;
        p.fill = Paint::Solid(if hovered(state) { BLUE } else { RED });
        p
    };
    let icon = |state: WidgetState| {
        let mut i = IconStyle::default();
        i.stated = IconStated::SIZE | IconStated::COLOR;
        i.size = 16.;
        i.color = if pressed(state) { GREEN } else { BLACK };
        i
    };
    let look = ButtonLook::from_states(part, icon, HOMES);
    assert!(look.is_ok(), "{look:?}");
    let Ok(look) = look else { return };
    let some = |v: f32| Some(px(v));
    assert_eq!(
        look.size,
        [
            [some(30.), some(24.)],
            [some(30.), some(26.)],
            [some(30.), some(26.)]
        ]
    );
    assert_eq!(
        look.margin,
        [
            [some(2.), None, None, some(1.)],
            [some(2.), None, None, some(1.)],
            [some(3.), None, None, some(1.)]
        ]
    );
    let (red, blue) = (crate::hsla(RED), crate::hsla(BLUE));
    assert_eq!(look.fill, [Some(red), Some(blue), Some(blue)]);
    assert_eq!(look.icon_size, some(16.));
    let (black, green) = (crate::hsla(BLACK), crate::hsla(GREEN));
    assert_eq!(look.icon_color, [Some(black), Some(black), Some(green)]);

    type PartEdit = fn(&mut PartStyle);
    let refused_parts: [(&str, PartEdit); 9] = [
        ("a fade", |p| {
            p.stated |= PartStated::FADES;
            p.fades = Some(
                vec![native_theme::FlagFade::new(
                    WidgetState::HOVER,
                    WidgetState::NONE,
                    PartStated::FILL,
                    native_theme::FadeDrawn::Both,
                    native_theme::Transition {
                        duration_ms: 100,
                        delay_ms: 0,
                        timing: native_theme::Timing::Linear,
                    },
                )]
                .into(),
            );
        }),
        ("a pill whose curve is not circular", |p| {
            p.stated |= PartStated::CORNERS;
            p.corners.radius = native_theme::CornerRadius::Pill;
            p.corners.curve = native_theme::CornerCurve::Continuous;
        }),
        ("a stroke", |p| {
            p.stated |= PartStated::STROKE;
            p.stroke = native_theme::Stroke::uniform(1., BLACK);
        }),
        ("a transition of 100 ms", |p| {
            p.stated |= PartStated::TRANSITION;
            p.transition = Some(native_theme::Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: native_theme::Timing::Linear,
            });
        }),
        ("corners other than a pill", |p| {
            p.stated |= PartStated::CORNERS;
            p.corners.radius = native_theme::CornerRadius::Uniform(4.);
        }),
        ("a most size", |p| p.max_size = [Some(40.), None]),
        ("a fill of layers", |p| {
            p.fill = Paint::layers(vec![PaintLayer::Solid {
                color: RED,
                blend: BlendMode::default(),
            }])
        }),
        ("a negative margin", |p| p.margin.left = -1.),
        ("a size that is not finite", |p| {
            p.min_size = [Some(f32::NAN), None]
        }),
    ];
    for (what, edit) in refused_parts {
        let refused = ButtonLook::from_states(
            |state| {
                let mut p = part(state);
                edit(&mut p);
                p
            },
            icon,
            HOMES,
        );
        assert_eq!(refused, Err(crate::Unmapped("part")), "{what}");
    }
    type IconEdit = fn(&mut IconStyle, WidgetState);
    let refused_icons: [(&str, IconEdit); 3] = [
        ("an icon opacity", |i, _| i.stated |= IconStated::OPACITY),
        ("an icon fade", |i, _| {
            i.stated |= IconStated::FADES;
            i.fades = Some(
                vec![native_theme::FlagFade::new(
                    WidgetState::HOVER,
                    WidgetState::NONE,
                    IconStated::COLOR,
                    native_theme::FadeDrawn::Both,
                    native_theme::Transition {
                        duration_ms: 100,
                        delay_ms: 0,
                        timing: native_theme::Timing::Linear,
                    },
                )]
                .into(),
            );
        }),
        ("a hover icon size", |i, state| {
            if state.contains(WidgetState::HOVER) {
                i.size = 20.;
            }
        }),
    ];
    for (what, edit) in refused_icons {
        let refused = ButtonLook::from_states(
            part,
            |state| {
                let mut i = icon(state);
                edit(&mut i, state);
                i
            },
            HOMES,
        );
        assert_eq!(refused, Err(crate::Unmapped("icon")), "{what}");
    }
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(
            crate::widgets::caption_unmapped(&r),
            [],
            "{preset:?}: every caption look is drawn"
        );
    }
}

/// K1124 to K1128 (core round 78): kde-breeze's caption looks, light and
/// dark. Minimise, maximise and restore are lit in the foreground
/// (#232629 / #fcfcfc) hovered and at 30 % pressed, close #ff98a2 hovered
/// and #6d2229 pressed in an active window; each lit fill a pill drawn on
/// KWin's circle, 0.9 of the box, nothing at rest; the glyph in the
/// foreground at rest and in the title bar's fill while lit.
#[test]
fn kde_breezes_caption_buttons_light_a_circle_in_their_stated_colours() {
    use crate::widgets::caption_bar::ButtonLook;
    use native_theme::{CaptionButtonKind as K, Color, WidgetState, WindowState};
    let rgb = |hex: u32| {
        let [r, g, b, a] = hex.to_be_bytes();
        crate::hsla(Color::from_srgb8(r, g, b, a))
    };
    for (ctx, fg) in [
        (ThemeContext::light(), 0x2326_29ff),
        (ThemeContext::dark(), 0xfcfc_fcff),
    ] {
        let r = kde(&ctx);
        let bar = crate::fill_of(
            &r.window.title_bar(WindowState::default()),
            "window.title_bar",
        )
        .ok()
        .flatten();
        assert!(bar.is_some(), "{ctx:?}: the bar's fill");
        let fg = rgb(fg);
        let faded = gpui::Hsla { a: 0.3, ..fg };
        for (kind, hover, pressed) in [
            (K::Minimize, fg, faded),
            (K::Maximize, fg, faded),
            (K::Restore, fg, faded),
            (K::Close, rgb(0xff98_a2ff), rgb(0x6d22_29ff)),
        ] {
            let look = ButtonLook::of(&r, kind);
            assert!(look.is_ok(), "{ctx:?} {kind:?}: {look:?}");
            let Ok(look) = look else { continue };
            let [rest, lit, held] = look.fill;
            assert_eq!(rest, None, "{ctx:?} {kind:?}: no fill at rest");
            assert!(
                lit.is_some_and(|c| same(c, hover)) && held.is_some_and(|c| same(c, pressed)),
                "{ctx:?} {kind:?}: {lit:?} {held:?}"
            );
            assert_eq!(look.pill, [false, true, true], "{ctx:?} {kind:?}");
            assert_eq!(look.pill_share, 0.9, "{ctx:?} {kind:?}: K1124");
            assert!(look.kwin, "{ctx:?} {kind:?}: KWin's decoration");
            let ink = [Some(fg), bar, bar];
            assert!(
                look.icon_color
                    .iter()
                    .zip(ink)
                    .all(|(got, want)| matches!((got, want), (Some(g), Some(w)) if same(*g, w))),
                "{ctx:?} {kind:?}: the glyph {:?}",
                look.icon_color
            );
        }
        let at_once = r.window.caption_button(K::Close, WidgetState::HOVER);
        assert_eq!(at_once.stated_fades(), Some(&[][..]), "K1127: no fade");
    }
}

/// K1124, K1126: in a window that draws its own decoration, kde-breeze's
/// close button lights a circle 18 across in its 20 box, centred, at 1 from
/// each side, its corners round: #ff98a2 hovered, #6d2229 pressed and still
/// pressed with the pointer moved off it, nothing once released off it; no
/// fill of the whole box in any state.
#[cfg(target_os = "linux")]
#[gpui::test]
fn kde_breezes_close_button_lights_kwins_circle(cx: &mut TestAppContext) {
    let r = kde(&ThemeContext::light());
    let laid = r.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let mut bar = crate::widgets::TitleBar::new();
            if let Ok(style) = crate::geometry::title_bar(&laid) {
                *bar.style() = style;
            }
            div()
                .w(px(640.))
                .child(bar.child(div().child("Title")))
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    let tiling = gpui::Tiling::default();
    cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let close = bounds(cx, "native-caption-close");
    assert_eq!(close.size, gpui::size(px(20.), px(20.)), "K1109");
    let circle = Bounds::new(
        close.origin + gpui::point(px(1.), px(1.)),
        gpui::size(px(18.), px(18.)),
    );
    let colour = |hex: u32| {
        let [r, g, b, a] = hex.to_be_bytes();
        crate::hsla(native_theme::Color::from_srgb8(r, g, b, a))
    };
    let lit = |cx: &mut VisualTestContext| -> Vec<gpui::Hsla> {
        let on_circle: Vec<gpui::Hsla> = quads_on(cx, circle)
            .iter()
            .filter(|q| {
                let half = q.bounds.size.width.0 / 2.;
                (q.corner_radii.top_left.0 - half).abs() < 1.
                    && (q.corner_radii.bottom_right.0 - half).abs() < 1.
            })
            .filter_map(|q| q.background.as_solid())
            .filter(|c| c.a > 0.)
            .collect();
        let on_box = quads_on(cx, close)
            .iter()
            .filter_map(|q| q.background.as_solid())
            .filter(|c| c.a > 0.)
            .count();
        assert_eq!(on_box, 0, "no fill of the whole box");
        on_circle
    };
    assert_eq!(lit(cx), [], "nothing at rest");
    cx.simulate_mouse_move(close.center(), None, Modifiers::default());
    settle(cx);
    let hovered = lit(cx);
    assert!(
        hovered.len() == 1 && hovered.iter().all(|c| same(*c, colour(0xff98_a2ff))),
        "hovered: {hovered:?}"
    );
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_down(close.center(), left, Modifiers::default());
    settle(cx);
    let pressed_colour = colour(0x6d22_29ff);
    let pressed = lit(cx);
    assert!(
        pressed.len() == 1 && pressed.iter().all(|c| same(*c, pressed_colour)),
        "pressed: {pressed:?}"
    );
    let off = close.center() + gpui::point(px(0.), px(200.));
    cx.simulate_mouse_move(off, Some(left), Modifiers::default());
    settle(cx);
    let held = lit(cx);
    assert!(
        held.len() == 1 && held.iter().all(|c| same(*c, pressed_colour)),
        "held off the button: {held:?}"
    );
    cx.simulate_mouse_up(off, left, Modifiers::default());
    settle(cx);
    assert_eq!(lit(cx), [], "released off the button");
}

/// GN-19, GN-84.9: in a window that draws its own decoration, adwaita's close
/// button is a circle 24 across in a box of 34, which is centred in the bar
/// of 46: #00000614 at rest, #0000061f under the pointer, on its way there
/// over the stated 200 ms, and #0000063d pressed.
#[cfg(target_os = "linux")]
#[gpui::test]
fn adwaitas_close_button_fades_its_circle(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let laid = r.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let mut bar = crate::widgets::TitleBar::new();
            if let Ok(style) = crate::geometry::title_bar(&laid) {
                *bar.style() = style;
            }
            div()
                .debug_selector(|| "bar".into())
                .w(px(640.))
                .child(bar.child(div().child("Title")))
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    let tiling = gpui::Tiling::default();
    cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    cx.update(|window, _| window.refresh());
    settle(cx);
    let (bar, close) = (bounds(cx, "bar"), bounds(cx, "native-caption-close"));
    assert_eq!(close.size, gpui::size(px(24.), px(24.)));
    assert_eq!(bar.right() - close.right(), px(5.));
    // The bar's own transparent foot line may take 1 of the height.
    let above = f32::from(close.top() - bar.top());
    assert!((above - 11.).abs() <= 0.5, "{above} from the bar's top");
    let circle = |cx: &mut VisualTestContext| -> Vec<gpui::Hsla> {
        quads_on(cx, close)
            .iter()
            .filter(|q| (q.corner_radii.top_left.0 - q.bounds.size.width.0 / 2.).abs() < 1.)
            .filter_map(|q| q.background.as_solid())
            .filter(|c| c.a > 0.)
            .collect()
    };
    let is = |drawn: &[gpui::Hsla], alpha: u8| {
        let want = crate::hsla(native_theme::Color::from_srgb8(0, 0, 6, alpha));
        drawn.len() == 1 && drawn.iter().all(|c| same(*c, want))
    };
    let rest = circle(cx);
    assert!(is(&rest, 0x14), "at rest: {rest:?}");
    cx.simulate_mouse_move(close.center(), None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(50));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let going = circle(cx);
    let between = f32::from(0x14_u8) / 255.0..f32::from(0x1f_u8) / 255.0;
    assert!(
        going.len() == 1
            && going
                .iter()
                .all(|c| between.contains(&c.a) && !is(&going, 0x14)),
        "on its way: {going:?}"
    );
    settle(cx);
    let hovered = circle(cx);
    assert!(is(&hovered, 0x1f), "hovered: {hovered:?}");
    cx.simulate_mouse_down(
        close.center(),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    settle(cx);
    let pressed = circle(cx);
    assert!(is(&pressed, 0x3d), "pressed: {pressed:?}");
}

/// Review 35's M1 (K1125, core 79's Q60): in an inactive window the bar
/// given the theme resolved for an inactive window (`TitleBar::inactive`)
/// lights kde-breeze's hovered close button #da4453, not the active
/// window's #ff98a2, and a hovered minimise button's glyph is lit in the
/// inactive bar's fill.
#[cfg(target_os = "linux")]
#[gpui::test]
fn an_inactive_windows_close_button_hovers_in_the_inactive_look(cx: &mut TestAppContext) {
    use crate::widgets::caption_bar::ButtonLook;
    use native_theme::CaptionButtonKind as K;
    let r = kde(&ThemeContext::light());
    let inactive = kde(&ThemeContext::light().with_window_active(false));
    let colour = |hex: u32| {
        let [r, g, b, a] = hex.to_be_bytes();
        crate::hsla(native_theme::Color::from_srgb8(r, g, b, a))
    };
    let looks = (
        ButtonLook::of(&inactive, K::Close),
        ButtonLook::of(&inactive, K::Minimize),
    );
    let bar = crate::fill_of(
        &inactive
            .window
            .title_bar(native_theme::WindowState::default()),
        "window.title_bar",
    )
    .ok()
    .flatten();
    assert!(
        looks
            .0
            .as_ref()
            .is_ok_and(|l| l.fill[1].is_some_and(|c| same(c, colour(0xda44_53ff))))
            && matches!((&looks.1, bar), (Ok(l), Some(bar)) if l.icon_color[1].is_some_and(|c| same(c, bar))),
        "the inactive looks: {looks:?}, the bar {bar:?}"
    );
    let laid = r.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let mut bar =
                crate::widgets::TitleBar::new().inactive(std::rc::Rc::new(inactive.clone()));
            if let Ok(style) = crate::geometry::title_bar(&laid) {
                *bar.style() = style;
            }
            div()
                .w(px(640.))
                .child(bar.child(div().child("Title")))
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    let tiling = gpui::Tiling::default();
    cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    cx.deactivate_window();
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let close = bounds(cx, "native-caption-close");
    let circle = Bounds::new(
        close.origin + gpui::point(px(1.), px(1.)),
        gpui::size(px(18.), px(18.)),
    );
    cx.simulate_mouse_move(close.center(), None, Modifiers::default());
    settle(cx);
    let lit: Vec<gpui::Hsla> = quads_on(cx, circle)
        .iter()
        .filter_map(|q| q.background.as_solid())
        .filter(|c| c.a > 0.)
        .collect();
    assert!(
        lit.len() == 1 && lit.iter().all(|c| same(*c, colour(0xda44_53ff))),
        "inactive, hovered: {lit:?}"
    );
}

/// kde-breeze resolved over the system's colours `colours` (light, normal
/// contrast), in an active window or not.
fn kde_over(colours: native_theme::OsColors, active: bool) -> ResolvedTheme {
    use native_theme::{Contrast, Preset, Scheme, SystemOverrides, Theme};
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colours)];
    system.scheme = Some(Scheme::Light);
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light().with_window_active(active))
}

/// The system's colours of a scheme whose title text KWin reads as invalid
/// (`OsColors::kde_title_text_invalid`, kde-more.md K1235, K1242).
fn invalid_title_text() -> native_theme::OsColors {
    let mut colours = native_theme::OsColors::default();
    colours.kde_title_text_invalid = [true; 2];
    colours
}

/// K107: in a full-screen window the title bar draws nothing and takes no
/// room where the theme states `window.fullscreen_title_bar` `false`, its
/// window decorated by itself or by the system, and stands there again after;
/// elsewhere it stays.
#[gpui::test]
fn a_full_screen_window_has_no_title_bar_where_the_theme_says_so(cx: &mut TestAppContext) {
    let mut gone = 0;
    for &preset in Preset::ALL {
        for client in [false, true] {
            let r = preset_resolved(preset, &ThemeContext::light());
            let hides = r.window.fullscreen_title_bar == Some(false);
            gone += usize::from(hides);
            let cx = window_with_preset_resolved(
                cx,
                &r,
                Box::new(|_, _| {
                    let title = div().debug_selector(|| "bars-title".into()).child("Title");
                    div()
                        .w(px(640.))
                        .debug_selector(|| "bars-place".into())
                        .child(crate::widgets::TitleBar::new().child(title))
                        .into_any_element()
                }),
            );
            if client {
                let handle = cx.update(|window, _| window.window_handle());
                let tiling = gpui::Tiling::default();
                cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
            }
            for full in [false, true, false] {
                if cx.update(|window, _| window.is_fullscreen()) != full {
                    cx.update(|window, _| window.toggle_fullscreen());
                }
                cx.update(|window, _| window.refresh());
                redraw(cx);
                let what = format!("{preset:?}, client {client}, full screen {full}");
                let shown = !(full && hides);
                assert_eq!(cx.debug_bounds("bars-title").is_some(), shown, "{what}");
                let room = bounds(cx, "bars-place").size.height;
                assert_eq!(room > px(0.), shown, "{what}: {room:?} high");
            }
        }
    }
    assert!(gone > 0, "precondition: a preset states it");
}

/// The connector's title bar of `r` in a window that draws its own
/// decoration, given the system's colours `colours` where some.
#[cfg(target_os = "linux")]
fn own_title_bar<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    colours: Option<native_theme::OsColors>,
) -> &'a mut VisualTestContext {
    let laid = r.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let mut bar = crate::widgets::TitleBar::new();
            if let Some(colours) = &colours {
                bar = bar.system_colors(colours);
            }
            if let Ok(style) = crate::geometry::title_bar(&laid) {
                *bar.style() = style;
            }
            div()
                .w(px(640.))
                .child(bar.child(div().debug_selector(|| "title".into()).child("Title")))
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    let tiling = gpui::Tiling::default();
    cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    cx.update(|window, _| window.refresh());
    redraw(cx);
    cx
}

/// Core 86 (kde-more.md K1235, K1242): under an invalid title text KWin
/// draws no minimize, maximize or restore glyph and no resting close glyph;
/// the theme leaves their colours unstated, and the bar draws none of the
/// first three and the close glyph only where its colour is stated, no
/// colour standing in. Elsewhere every glyph is drawn as before.
#[test]
fn an_invalid_title_text_leaves_the_glyphs_kwin_leaves_out() {
    use crate::widgets::caption_bar::{ButtonLook, glyph_inks};
    use native_theme::CaptionButtonKind as K;
    let r = kde_over(invalid_title_text(), true);
    let minimize = ButtonLook::of(&r, K::Minimize).map(|look| look.icon_color);
    assert_eq!(minimize, Ok([None; 3]), "the theme states no glyph colour");
    let hex = |hex: u32| {
        let [r, g, b, a] = hex.to_be_bytes();
        crate::hsla(native_theme::Color::from_srgb8(r, g, b, a))
    };
    let (lit, rest, own) = (hex(0xffff_ffff), hex(0x2326_29ff), hex(0x00ff_00ff));
    let stated = [None, Some(lit), None];
    let drawn = [Some(rest), Some(lit), Some(own)];
    let clear = gpui::transparent_black();
    for kind in [K::Minimize, K::Maximize, K::Restore, K::Close] {
        assert_eq!(
            glyph_inks(kind, false, stated, drawn),
            Some(drawn),
            "{kind:?}, a valid title text"
        );
    }
    for kind in [K::Minimize, K::Maximize, K::Restore] {
        assert_eq!(glyph_inks(kind, true, stated, drawn), None, "{kind:?}");
    }
    assert_eq!(
        glyph_inks(K::Close, true, stated, drawn),
        Some([Some(clear), Some(lit), Some(clear)]),
        "close"
    );
}

/// Core 86: a translucent close colour (the four-number form) is laid over
/// the title bar's fill, as KWin lays it: the hovered close circle is
/// painted in the stated fill, its alpha kept, after the bar's fill under
/// it, which the renderer then shows through it. Official GPUI alone: GPUI
/// Fast's scene is not read in paint order.
#[cfg(all(target_os = "linux", not(feature = "gpui-fast")))]
#[gpui::test]
fn a_translucent_close_colour_is_laid_over_the_title_bars_fill(cx: &mut TestAppContext) {
    use crate::widgets::caption_bar::ButtonLook;
    use native_theme::CaptionButtonKind as K;
    let mut colours = native_theme::OsColors::default();
    colours.kde_title_bar_inactive_negative = Some(native_theme::Color::new(0.8, 0.2, 0.3, 0.5));
    let r = kde_over(colours, true);
    let fill = ButtonLook::of(&r, K::Close)
        .ok()
        .and_then(|look| look.fill[1])
        .expect("a hovered close fill");
    assert!(fill.a < 1.0, "the stated fill is translucent: {fill:?}");
    let cx = own_title_bar(cx, &r, None);
    let close = bounds(cx, "native-caption-close");
    cx.simulate_mouse_move(close.center(), None, Modifiers::default());
    settle(cx);
    let (scale, quads) =
        cx.update(|window, _| (window.scale_factor(), scene_read::scene_quads(window)));
    let centre = close.center().scale(scale);
    let lit = quads.iter().position(|q| {
        q.bounds.contains(&centre) && q.background.as_solid().is_some_and(|c| same(c, fill))
    });
    // The bar's own fill: the last wide box under the circle before it.
    let ground = lit.and_then(|lit| {
        quads[..lit].iter().rposition(|q| {
            q.bounds.contains(&centre)
                && q.bounds.size.width.0 >= 600.0 * scale
                && q.bounds.size.height.0 >= f32::from(close.size.height) * scale
                && q.background.as_solid().is_none_or(|c| c.a > 0.)
        })
    });
    let Some(ground) = ground else {
        panic!("the bar's fill and the translucent circle over it: lit at {lit:?}: {quads:?}");
    };
    // Review gpui 37b S3: under KWin's decoration the bar is the theme's flat
    // fill (kde-more.md K1037), not upstream's gradient.
    let bar = crate::fill_color(&r.window.title_bar(native_theme::WindowState::default()))
        .expect("kde-breeze states the title bar's fill");
    assert!(
        quads[ground]
            .background
            .as_solid()
            .is_some_and(|c| same(c, bar)),
        "the ground under the circle {:?}, the theme's bar {bar:?}",
        quads[ground].background
    );
}

/// Review gpui 37b S4: under an invalid title text the bar's own caption
/// buttons lay no minimize or maximize glyph and the close one; with a
/// valid title every glyph (kde-more.md K1235, K1242).
#[cfg(target_os = "linux")]
#[gpui::test]
fn an_invalid_title_text_lays_no_glyph_kwin_leaves_out(base: &mut TestAppContext) {
    let glyphs = |cx: &mut VisualTestContext| {
        [
            "native-caption-minimize-glyph",
            "native-caption-maximize-glyph",
            "native-caption-close-glyph",
        ]
        .map(|glyph| cx.debug_bounds(glyph).is_some())
    };
    for (what, colours, want) in [
        (
            "an invalid title text",
            invalid_title_text(),
            [false, false, true],
        ),
        (
            "a valid title text",
            native_theme::OsColors::default(),
            [true, true, true],
        ),
    ] {
        let cx = own_title_bar(base, &kde_over(colours.clone(), true), Some(colours));
        assert!(
            cx.debug_bounds("native-caption-close").is_some(),
            "{what}, precondition: the bar's own caption buttons"
        );
        assert_eq!(glyphs(cx), want, "{what}");
    }
}

/// Core 86: a translucent title colour (the four-number form) keeps its
/// alpha in the bar's text colour, so the title is laid over the bar's
/// fill, as KWin lays it.
#[test]
fn a_translucent_title_colour_keeps_its_alpha() {
    let mut colours = native_theme::OsColors::default();
    let mut surfaces = native_theme::OsSurfaceOverrides::default();
    let title = native_theme::Color::new(0.1, 0.2, 0.3, 0.5);
    surfaces.title_bar = Some(native_theme::SurfaceColors::new(
        None,
        Some(title),
        None,
        None,
        None,
    ));
    colours.surfaces = Some(surfaces);
    let r = kde_over(colours, true);
    let stated = r.window.title(native_theme::WindowState::default());
    assert!(
        stated.stated.contains(native_theme::TextStated::COLOR)
            && (stated.color.a - 0.5).abs() < 1e-3,
        "the theme states the translucent title: {:?}",
        stated.color
    );
    let style = crate::geometry::title_bar(&r).expect("the title bar maps");
    let text = style.text.color.expect("a title colour");
    assert!(
        same(text, crate::hsla(stated.color)) && (text.a - 0.5).abs() < 1e-3,
        "the bar's title {text:?}, the theme's {:?}",
        stated.color
    );
}

/// Core 80 (kde-more.md K1152): under KWin's decoration a lit state whose
/// fill is stated and whose glyph is not (the close glyph under a negative
/// colour other than #da4453, minimize without a Header group) keeps the
/// resting glyph, gpui-component's where none is stated at rest; an
/// unstated fill is the button at rest. Elsewhere what is unstated is
/// gpui-component's.
#[test]
fn a_kwin_lit_state_without_a_glyph_keeps_the_resting_one() {
    use crate::widgets::caption_bar::lit_look;
    let hex = |hex: u32| {
        let [r, g, b, a] = hex.to_be_bytes();
        crate::hsla(native_theme::Color::from_srgb8(r, g, b, a))
    };
    let (fill, glyph, rest) = (hex(0xff98_a2ff), hex(0xffff_ffff), hex(0x2326_29ff));
    let own = (hex(0x0000_ffff), hex(0x00ff_00ff));
    let clear = gpui::transparent_black();
    let cases = [
        (
            "kwin, no glyph",
            true,
            (Some(fill), None),
            Some(rest),
            (fill, rest),
        ),
        (
            "kwin, nothing at rest",
            true,
            (Some(fill), None),
            None,
            (fill, own.1),
        ),
        (
            "kwin, a glyph",
            true,
            (Some(fill), Some(glyph)),
            Some(rest),
            (fill, glyph),
        ),
        (
            "kwin, no fill",
            true,
            (None, Some(glyph)),
            Some(rest),
            (clear, rest),
        ),
        (
            "elsewhere, no glyph",
            false,
            (Some(fill), None),
            Some(rest),
            (fill, own.1),
        ),
        ("elsewhere, no fill", false, (None, None), Some(rest), own),
    ];
    for (what, kwin, stated, at_rest, want) in cases {
        assert_eq!(lit_look(kwin, stated, at_rest, own), want, "{what}");
    }
}

/// Review 35's S2: a pill fill under KWin's decoration is a circle 0.9 of
/// the box's shorter side, centred, in a box that is not square: 18
/// across in a 30 x 20 box, 6 in from its sides and 1 from its top.
#[gpui::test]
fn kwins_lit_circle_takes_the_boxs_shorter_side(cx: &mut TestAppContext) {
    use crate::widgets::caption_bar::{ButtonLook, caption_button};
    use native_theme::CaptionButtonKind;
    let blue = gpui::blue();
    let look = ButtonLook {
        size: [[Some(px(30.)), Some(px(20.))]; 3],
        margin: [[None; 4]; 3],
        fill: [None, Some(blue), Some(blue)],
        pill: [false, true, true],
        pill_share: crate::widgets::caption_bar::KWIN_LIT_CIRCLE,
        kwin: true,
        faded: None,
        icon_size: None,
        icon_color: [None; 3],
    };
    let cx = window_with(
        cx,
        None,
        Box::new(move |_, cx| {
            div()
                .flex()
                .h(px(40.))
                .child(caption_button(
                    CaptionButtonKind::Maximize,
                    look.clone(),
                    false,
                    "Maximize".into(),
                    None,
                    gpui::Corners::default(),
                    cx,
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    let button = bounds(cx, "native-caption-maximize");
    cx.simulate_mouse_move(button.center(), None, Modifiers::default());
    settle(cx);
    let circle = Bounds::new(
        button.origin + gpui::point(px(6.), px(1.)),
        gpui::size(px(18.), px(18.)),
    );
    let lit = cx.update(|window, _| {
        let s = window.scale_factor();
        let want = circle.scale(s);
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(blue))
            .map(|q| (q.bounds == want, q.corner_radii.top_left.0 / s))
            .collect::<Vec<_>>()
    });
    assert_eq!(lit, [(true, 9.)], "the hovered circle on {circle:?}");
}

/// A caption button draws its look: the resting least size, margin and
/// fill, and under the pointer the hover look's size and fill.
#[gpui::test]
fn a_caption_button_draws_its_size_margin_and_fill(cx: &mut TestAppContext) {
    use crate::widgets::caption_bar::{ButtonLook, caption_button};
    use native_theme::CaptionButtonKind;
    let (red, blue) = (gpui::red(), gpui::blue());
    let look = ButtonLook {
        size: [
            [Some(px(30.)), Some(px(24.))],
            [Some(px(30.)), Some(px(26.))],
            [Some(px(30.)), Some(px(26.))],
        ],
        margin: [[Some(px(2.)), None, None, Some(px(5.))]; 3],
        fill: [Some(red), Some(blue), Some(blue)],
        pill: [false; 3],
        pill_share: 1.0,
        kwin: false,
        faded: None,
        icon_size: None,
        icon_color: [None; 3],
    };
    let cx = window_with(
        cx,
        None,
        Box::new(move |_, cx| {
            div()
                .debug_selector(|| "caption-row".into())
                .flex()
                .h(px(40.))
                .child(caption_button(
                    CaptionButtonKind::Minimize,
                    look.clone(),
                    false,
                    "Minimize".into(),
                    None,
                    gpui::Corners::default(),
                    cx,
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    let row = bounds(cx, "caption-row");
    let button = bounds(cx, "native-caption-minimize");
    assert_eq!(
        (button.left() - row.left(), button.top() - row.top()),
        (px(5.), px(2.)),
        "the margin"
    );
    assert_eq!(button.size, gpui::size(px(30.), px(24.)), "the least size");
    let filled = |cx: &mut VisualTestContext, b, colour: gpui::Hsla| {
        quads_on(cx, b)
            .iter()
            .any(|q| q.background.as_solid() == Some(colour))
    };
    assert!(filled(cx, button, red), "the resting fill");
    cx.simulate_mouse_move(button.center(), None, Modifiers::default());
    redraw(cx);
    redraw(cx);
    let hovered = bounds(cx, "native-caption-minimize");
    assert_eq!(hovered.size, gpui::size(px(30.), px(26.)), "the hover size");
    assert!(filled(cx, hovered, blue), "the hover fill");
}

/// Core 79: under KWin's decoration a caption button whose hovered and
/// pressed fills the theme leaves unstated (their glyph colours unstated
/// with them) draws nothing extra under the pointer or pressed: no fill,
/// neither the theme's nor gpui-component's own, and the resting glyph.
#[gpui::test]
fn a_kwin_caption_button_without_a_stated_lit_fill_draws_nothing_extra(cx: &mut TestAppContext) {
    use crate::widgets::caption_bar::{ButtonLook, caption_button};
    use native_theme::CaptionButtonKind;
    let r = kde(&ThemeContext::light());
    let stated = ButtonLook::of(&r, CaptionButtonKind::Close);
    assert!(
        stated
            .as_ref()
            .is_ok_and(|look| look.kwin && look.fill[1].is_some()),
        "precondition: kde-breeze's close button lit in KWin's circle"
    );
    let Ok(stated) = stated else { return };
    // As core states an unlit state: no fill, no pill corners, no glyph
    // colour (review 35's MINOR 3).
    let look = ButtonLook {
        fill: [stated.fill[0], None, None],
        pill: [stated.pill[0], false, false],
        icon_color: [stated.icon_color[0], None, None],
        ..stated
    };
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, cx| {
            div()
                .flex()
                .h(px(40.))
                .child(caption_button(
                    CaptionButtonKind::Close,
                    look.clone(),
                    false,
                    "Close".into(),
                    None,
                    gpui::Corners::default(),
                    cx,
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    let close = bounds(cx, "native-caption-close");
    let painted = |cx: &mut VisualTestContext| {
        quads_within(cx, close)
            .iter()
            .filter_map(|q| q.background.as_solid())
            .filter(|c| c.a > 0.)
            .collect::<Vec<_>>()
    };
    let at_rest = painted(cx);
    cx.simulate_mouse_move(close.center(), None, Modifiers::default());
    settle(cx);
    assert_eq!(painted(cx), at_rest, "hovered: nothing extra");
    cx.simulate_mouse_down(
        close.center(),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    settle(cx);
    assert_eq!(painted(cx), at_rest, "pressed: nothing extra");
}
