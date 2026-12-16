//! G17's tests (0.8.3 spec, the gpui part): the group box's styles, the
//! message, the tag, the badge, the breadcrumb and the sidebar, read from
//! the painted scene on both engines.

use gpui_component::group_box::GroupBox;
use gpui_component::{ActiveTheme as _, StyledExt as _};
use native_theme::{Direction, ResolvedTheme, StatusKind};

use super::button::{away, check_body, quads_on, quads_within, same, settle};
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
    let bare = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let none = StyleRefinement::default();
    let styles = crate::geometry::group_box(&bare);
    assert!(styles.is_ok_and(|s| {
        [&s.root, &s.title, &s.content, &s.content_untitled]
            .iter()
            .all(|s| **s == none)
    }));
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
    let bare = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let none = gpui::StyleRefinement::default();
    for style in [
        crate::geometry::tag(&bare),
        crate::geometry::status_tag(&bare, StatusKind::Error),
        crate::geometry::sidebar(&bare),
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
/// chosen, beside a Tab stop.
fn sidebar(selected: Option<usize>, chosen: &Chosen) -> Build {
    let chosen = chosen.clone();
    Box::new(move |_, _| {
        let item = |ix: usize, label: &'static str| {
            let chosen = chosen.clone();
            SidebarItem::new(label)
                .selected(selected == Some(ix))
                .on_click(move |_, _, _| chosen.borrow_mut().push(ix))
        };
        div()
            .size(px(380.))
            .flex()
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

/// Up, Down, Home and End walk the items of every section, Enter and Space
/// choose, and Tab leaves the whole; a click moves the place too.
#[gpui::test]
fn the_sidebar_is_walked_by_arrows_and_is_one_tab_stop(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let r = kde(&ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(1), &chosen));
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    let first = cx.update(|window, cx| window.focused(cx));
    let marked = |cx: &mut VisualTestContext, ix: usize, selected: bool| {
        let state = if selected {
            WidgetState::SELECTED | WidgetState::HOVER
        } else {
            WidgetState::HOVER
        };
        let b = bounds(cx, ITEMS[ix]).inset(px(1.));
        check_body(cx, b, &r.sidebar.item(state), 1.0, ITEMS[ix]);
    };
    marked(cx, 1, true);
    for (key, at) in [("down", 2), ("down", 2), ("home", 0), ("up", 0), ("end", 2)] {
        activate_key(cx, key);
        settle(cx);
        marked(cx, at, false);
        activate_key(cx, "enter");
        assert_eq!(chosen.borrow_mut().pop(), Some(at), "{key}");
    }
    activate_key(cx, "up");
    activate_key(cx, "space");
    assert_eq!(*chosen.borrow(), [1]);
    click_on(cx, ITEMS[0]);
    assert_eq!(*chosen.borrow(), [1, 0]);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), first);
    settle(cx);
    activate_key(cx, "down");
    activate_key(cx, "enter");
    assert_eq!(*chosen.borrow(), [1, 0, 1], "from the one clicked");
    focus_next(cx);
    assert_ne!(cx.update(|window, cx| window.focused(cx)), first);
    activate_key(cx, "enter");
    assert_eq!(chosen.borrow().len(), 3, "the focus is past the sidebar");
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
        let style = crate::geometry::sidebar(&r);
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

/// Adwaita states none of the five but the sidebar's panel, whose items it
/// leaves open: each widget is gpui-component's, with its handlers.
#[gpui::test]
fn under_adwaita_each_is_as_component_draws_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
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

#[gpui::test]
fn under_adwaita_the_sidebar_is_components(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, sidebar(Some(0), &chosen));
    settle(cx);
    assert!(cx.debug_bounds("side").is_none(), "none of ours is drawn");
    let button = cx.update(|_, cx| cx.theme().sidebar);
    let width = cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_read::scene_quads(window)
            .iter()
            .find(|q| q.background.as_solid().is_some_and(|c| same(c, button)))
            .map(|q| px(q.bounds.size.width.0 / scale))
    });
    let want = r.sidebar.width.map_or(SIDEBAR_WIDTH, px);
    assert_eq!(width, Some(want));
    // Its first item lies under its 12 px inset.
    cx.simulate_click(point(px(60.), px(28.)), Modifiers::default());
    assert_eq!(*chosen.borrow(), [0]);
}
