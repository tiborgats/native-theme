//! Trials of the 0.8.3 spec's *Open* 2 and 3 that did not pass, kept so that
//! a new gpui-component that lifts one shows it: a line of ours over its
//! handle at a dock's outer edge, the divider in its `Settings`, and
//! gpui-base's bar in its `Command`, `Tree`, `Settings` and `MessageScroller`.

use gpui::{StatefulInteractiveElement as _, linear_color_stop, linear_gradient};
use gpui_base::dock::{
    DockArea, DockAreaRenderer, DockContext, DockLayout, DockPlacement, TabGroupRenderer,
};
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
/// tree, shows on both sides of ours. So `widgets::DockSkin` lays a handle of
/// its own at the edge (`a_docks_outer_edge_has_the_themes_line_and_sizes_the_dock`),
/// whose drag reports through gpui-base, not by `DockToggleEvent`, which
/// only gpui-component can make.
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
