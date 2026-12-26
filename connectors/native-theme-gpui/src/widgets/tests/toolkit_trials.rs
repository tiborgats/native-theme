//! Trials of the 0.8.3 spec's *Open* 2, 3 and 6 that did not pass, kept so
//! that a new gpui-component that lifts one shows it: its handle at a dock's
//! outer edge, the divider in its `Settings`, gpui-base's bar in its
//! `Command`, `Tree`, `Settings` and `MessageScroller`, and a Markdown list
//! item or quote of ours in gpui-base's `TextView`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{SharedString, StatefulInteractiveElement as _, linear_color_stop, linear_gradient};
use gpui_base::dock::{
    DockArea, DockAreaRenderer, DockContext, DockLayout, DockPlacement, TabGroupRenderer,
};
use gpui_base::markdown_ast::Node;
use gpui_base::{MarkdownExtensions, MarkdownNode, TextView, TextViewState};
use gpui_base::{Scrollbar, ScrollbarMode, ScrollbarStyles, resizable_panel};
use gpui_component::ActiveTheme as _;
use gpui_component::setting::{SettingGroup, SettingItem, SettingPage, Settings, SettingsState};

use super::splitter::Plain;
use super::*;

/// The line the dock trial lays over the edge.
const LINE: gpui::Hsla = gpui::Hsla {
    h: 0.0,
    s: 1.0,
    l: 0.5,
    a: 1.0,
};

/// gpui-component's skin with [`LINE`] laid over a left dock's edge.
struct Overlaid(Rc<gpui_component::dock::DockSkin>);

impl DockAreaRenderer for Overlaid {
    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        window: &mut Window,
        cx: &mut gpui::App,
    ) -> AnyElement {
        div()
            .relative()
            .size_full()
            .child(self.0.render_dock(dock, content, window, cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(1.))
                    .bg(LINE),
            )
            .into_any_element()
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        self.0.tab_group_renderer()
    }
}

/// 5523, a dock's outer edge: our line laid over gpui-component's hides its
/// hairline, but under the pointer its pill, which it paints after the whole
/// tree, shows on both sides of ours. Nor can the handle be ours: what a drag
/// reports, `DockToggleEvent`, only gpui-component can make
/// (`a_drag_closing_a_dock_by_its_edge_is_a_dock_toggle`).
#[gpui::test]
fn a_line_over_a_docks_edge_leaves_the_toolkits_pill_beside_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let area: Rc<RefCell<Option<Entity<DockArea>>>> = Rc::default();
    let built = area.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let area = built
                .borrow_mut()
                .get_or_insert_with(|| {
                    let area = cx.new(|cx| {
                        let skin = gpui_component::dock::DockSkin::new(cx);
                        DockArea::new("dock", None, window, cx)
                            .with_renderer(Rc::new(Overlaid(skin)))
                    });
                    let mut panel = || {
                        let panel = cx.new(|cx| Plain(cx.focus_handle()));
                        DockLayout::tabs().panel(panel)
                    };
                    let (centre, left) = (panel(), panel());
                    area.update(cx, |area, cx| {
                        area.set_center(centre, window, cx);
                        area.set_dock(DockPlacement::Left, left, window, cx);
                        area.set_dock_size(DockPlacement::Left, px(120.), window, cx);
                        if !area.is_dock_open(DockPlacement::Left) {
                            area.toggle_dock(DockPlacement::Left, window, cx);
                        }
                    });
                    area
                })
                .clone();
            div().size(px(400.)).child(area).into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let quads = |cx: &mut VisualTestContext, what: fn(gpui::Hsla, gpui::Hsla) -> bool| {
        cx.update(|window, cx| {
            let pill = cx.theme().muted_foreground;
            let scale = window.scale_factor();
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid().is_some_and(|c| what(c, pill)))
                .map(|q| q.bounds.map(|v| v.0 / scale))
                .collect::<Vec<_>>()
        })
    };
    let [line] = quads(cx, |c, _| c == LINE)[..] else {
        panic!("one line over the edge");
    };
    let on = point(px(line.origin.x), px(line.center().y));
    cx.simulate_mouse_move(on, None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let pills = quads(cx, |c, pill| {
        (c.h, c.s, c.l) == (pill.h, pill.s, pill.l) && c.a < pill.a
    });
    assert!(
        pills
            .iter()
            .any(|p| p.left() < line.left() && p.right() > line.right()),
        "the pill is within our line {line:?}: {pills:?}"
    );
}

/// 5523, `Settings`' divider: with its own sidebar 0 wide its page stands
/// beside a sidebar of ours, the hairline at the page's edge to be clipped
/// away. But a list of pages of ours would have to filter them by the
/// search, and an application gives its pages to `Settings` without getting
/// their titles, groups or matches back: the state tells one thing, the page
/// the search leaves on display.
#[gpui::test]
fn settings_without_its_sidebar_tells_only_the_page_on_display(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let slot: Rc<RefCell<Option<Entity<SettingsState>>>> = Rc::default();
    let built = slot.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = built
                .borrow_mut()
                .get_or_insert_with(|| cx.new(|cx| SettingsState::new(window, cx)))
                .clone();
            let page = |title: &'static str, item: &'static str| {
                SettingPage::new(title).group(SettingGroup::new().item(SettingItem::new(
                    item,
                    gpui_component::setting::SettingField::switch(|_| true, |_, _| {}),
                )))
            };
            let settings = Settings::new("settings")
                .state(&state)
                .sidebar_width(px(0.))
                .sidebar_size_range(px(0.)..px(0.))
                .pages([
                    page("First", "Apple"),
                    page("Second", "Pear"),
                    page("Third", "Pear tree"),
                ]);
            let group = crate::widgets::h_resizable("ours")
                .child(resizable_panel().size(px(150.)).child(div().size_full()))
                .child(resizable_panel().child(settings));
            div().size(px(600.)).child(group).into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let hairlines = cx.update(|window, cx| {
        let border = cx.theme().border;
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(border))
            .map(|q| q.bounds.map(|v| v.0 / scale))
            .filter(|b| b.size.width == 1. && b.size.height > 100.)
            .map(|b| b.left())
            .collect::<Vec<_>>()
    });
    assert!(
        !hairlines.is_empty() && hairlines.iter().all(|left| *left == 150.),
        "the toolkit's hairline in the page's first pixel: {hairlines:?}"
    );
    let state = slot.borrow().clone().expect("the state was made");
    cx.update(|window, cx| state.update(cx, |state, cx| state.set_query("pear", window, cx)));
    redraw(cx);
    redraw(cx);
    let shown = state.read_with(cx, |state, _| state.selected_index().page_ix);
    assert_eq!(shown, 1, "two pages match, the first of them is told");
}

/// *Open* 3: a `ScrollbarThumbStyle` with no inset, as wide as from the bar's
/// outer edge to the handle's inner one, filled by a two-stop gradient whose
/// one hard edge leaves the part beside the handle clear. The handle then has
/// its whole share of the track, but one background and one radius serve
/// both bars and all four corners, so the horizontal bar is cut across its
/// length and the handle is round on its inner side alone.
#[gpui::test]
fn one_clear_sided_thumb_style_does_not_serve_both_bars(cx: &mut TestAppContext) {
    const HANDLE: f32 = 8.;
    const BESIDE: f32 = 6.5;
    const VIEW: f32 = 200.;
    const CONTENT: f32 = 400.;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let handle = gpui::ScrollHandle::new();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, cx| {
            let ink = gpui::Hsla {
                a: 1.,
                ..cx.theme().foreground
            };
            let edge = HANDLE / (HANDLE + BESIDE);
            let style = ScrollbarStyles::default().thumb(|s| {
                s.bg(linear_gradient(
                    90.,
                    linear_color_stop(ink, edge),
                    linear_color_stop(ink.opacity(0.), edge),
                ))
                .width(px(HANDLE + BESIDE))
                .inset(px(0.))
                .radius(px(HANDLE / 2.))
            });
            let base = gpui_base::Theme::global_mut(cx);
            base.scrollbar = base.scrollbar.clone().with_styles(style);
            let bar = |bar: Scrollbar| bar.mode(ScrollbarMode::Always);
            div()
                .relative()
                .size(px(VIEW))
                .child(
                    div()
                        .id("area")
                        .size_full()
                        .overflow_scroll()
                        .track_scroll(&handle)
                        .child(div().size(px(CONTENT))),
                )
                .child(bar(Scrollbar::vertical(&handle)))
                .child(bar(Scrollbar::horizontal(&handle)))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let handles = cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| !q.background.is_transparent() && q.background.as_solid().is_none())
            .map(|q| {
                let size = q.bounds.size;
                (
                    (size.width.0 / scale, size.height.0 / scale),
                    q.background,
                    q.corner_radii,
                )
            })
            .collect::<Vec<_>>()
    });
    let [(one, first, radii), (other, second, _)] = handles[..] else {
        panic!("two handles: {handles:?}");
    };
    let wide = HANDLE + BESIDE;
    assert!(
        [one, other].iter().all(|(w, h)| w.min(*h) == wide),
        "each {wide} across: {handles:?}"
    );
    assert!(
        [one, other].iter().any(|(_, h)| *h >= VIEW / 2. - wide),
        "a handle at its share of the track: {handles:?}"
    );
    assert!(first == second, "both bars are filled alike");
    assert_eq!(
        radii.top_left, radii.top_right,
        "the clear side takes the handle's corners"
    );
}

/// `extensions` with a block of ours, `name`, in place of every Markdown
/// node `kind` takes: its text and its Markdown the node's source, drawn as
/// that text in an element tagged `name`; `parsed` counts the nodes taken.
fn replacing(
    extensions: MarkdownExtensions,
    kind: fn(&Node) -> bool,
    name: &'static str,
    parsed: Arc<AtomicUsize>,
) -> MarkdownExtensions {
    extensions
        .block_parser(move |node, cx| {
            if !kind(node) {
                return None;
            }
            parsed.fetch_add(1, Ordering::Relaxed);
            let source = cx.node_source(node).unwrap_or_default().to_string();
            Some(
                MarkdownNode::new(name, ())
                    .text(source.clone())
                    .markdown(source),
            )
        })
        .block_renderer(
            name,
            move |node: &MarkdownNode, _: &mut Window, _: &mut gpui::App| {
                div()
                    .debug_selector(move || name.to_string())
                    .child(SharedString::from(node.as_text().to_string()))
            },
        )
}

/// 5481, *Open* 6: a `MarkdownExtensions` entry of ours does not replace a
/// list item. gpui-base hands every item to its block parsers (gpui-base
/// `text/format/markdown.rs`, `ast_to_node`), but draws a list's child only
/// where it is gpui-base's own item, and a block of ours there as an empty
/// box (`text/node.rs`, `render_list_item`), so the item's renderer never
/// runs and the item is not drawn. A whole list or a quote of ours is drawn,
/// but as one block: a part of its source stands for the whole block in the
/// view's text (`RenderedText::range_for_source`), so a selection or a range
/// highlight inside it takes all of it, where gpui-base's own list and quote
/// take the word. What upstream's refinements leave of the list and the
/// quote (`geometry::list_marker`, `blockquote`, `paragraph_gap`), the disc
/// (K743) in place of the glyph, `list_indent` past an item's first line,
/// `block_spacing` between items (K797 to K801) and one right margin for
/// nested quotes (K796), is therefore laid either nowhere or by taking the
/// list's and the quote's text out of the document's selection.
#[gpui::test]
fn a_markdown_entry_of_ours_draws_no_list_item_and_takes_a_list_or_quote_whole(
    cx: &mut TestAppContext,
) {
    const SOURCE: &str = "- one two\n- three\n\n> four five\n";
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let items_parsed = Arc::new(AtomicUsize::new(0));
    let blocks_parsed = Arc::new(AtomicUsize::new(0));
    let slot: Rc<RefCell<Option<[Entity<TextViewState>; 3]>>> = Rc::default();
    let built = slot.clone();
    let (items_count, blocks_count) = (items_parsed.clone(), blocks_parsed.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, cx| {
            let [plain, items, blocks] = built
                .borrow_mut()
                .get_or_insert_with(|| {
                    [(); 3].map(|_| cx.new(|cx| TextViewState::markdown(SOURCE, cx)))
                })
                .clone();
            let item_entry = replacing(
                MarkdownExtensions::default(),
                |node| matches!(node, Node::ListItem(_)),
                "ours-item",
                items_count.clone(),
            );
            let block_entry = replacing(
                replacing(
                    MarkdownExtensions::default(),
                    |node| matches!(node, Node::List(_)),
                    "ours-list",
                    blocks_count.clone(),
                ),
                |node| matches!(node, Node::Blockquote(_)),
                "ours-quote",
                blocks_count.clone(),
            );
            div()
                .w(px(400.))
                .flex()
                .flex_col()
                .child(TextView::new(&plain))
                .child(TextView::new(&items).markdown_extensions(item_entry))
                .child(TextView::new(&blocks).markdown_extensions(block_entry))
                .into_any_element()
        }),
    );
    for _ in 0..3 {
        cx.run_until_parked();
        redraw(cx);
    }
    let [plain, _, blocks] = slot.borrow().clone().expect("the states were made");

    assert!(
        items_parsed.load(Ordering::Relaxed) >= 2,
        "gpui-base hands each of the two list items to the entry"
    );
    assert!(
        cx.debug_bounds("ours-item").is_none(),
        "a list item of ours is drawn"
    );
    assert!(
        blocks_parsed.load(Ordering::Relaxed) >= 2,
        "gpui-base hands the list and the quote to the entry"
    );
    for drawn in ["ours-list", "ours-quote"] {
        assert!(cx.debug_bounds(drawn).is_some(), "{drawn} is not drawn");
    }

    let at = |word: &str| {
        let start = SOURCE.find(word).expect("the word is in the source");
        start..start + word.len()
    };
    for (word, whole) in [("two", ["one two", "three"]), ("five", ["four", "five"])] {
        let own = plain.read_with(cx, |state, _| {
            let text = state.rendered_text();
            text.range_for_source(at(word))
                .and_then(|range| text.as_str().get(range).map(str::to_string))
        });
        assert_eq!(
            own.as_deref(),
            Some(word),
            "gpui-base's own block takes the word"
        );
        let ours = blocks.read_with(cx, |state, _| {
            let text = state.rendered_text();
            text.range_for_source(at(word))
                .and_then(|range| text.as_str().get(range).map(str::to_string))
        });
        assert!(
            ours.as_deref()
                .is_some_and(|taken| whole.iter().all(|part| taken.contains(part))),
            "a block of ours takes all of {whole:?} for {word:?}: {ours:?}"
        );
    }
}
