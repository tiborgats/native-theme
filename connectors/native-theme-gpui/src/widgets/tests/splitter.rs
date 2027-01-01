//! G5's tests (0.8.3 spec, the gpui part, G5, Tests): a splitter's line,
//! a group's and a dock's, read from the painted scene.

use gpui::{Axis, Hsla, MouseButton, Rgba};
use gpui_base::{HandleEdge, resizable_panel};
use native_theme::{Color, Paint, PartPatch, ResolvedTheme, SplitterRule, ThemePatch, WidgetState};

use super::*;

mod grip;

const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// The line's width the tests state, wider than the handle's own pixel.
const WIDTH: f32 = 3.0;

/// `r` with its splitter's line `WIDTH` wide and filled red at rest, green
/// under the pointer and blue while pressed.
fn three_fills(r: &mut ResolvedTheme) {
    let fill = |c| PartPatch::new().fill(Paint::Solid(c));
    r.apply_patch(
        &ThemePatch::new()
            .splitter(SplitterRule::new().handle(fill(RED)))
            .splitter(
                SplitterRule::new()
                    .states(WidgetState::HOVER)
                    .handle(fill(GREEN)),
            )
            .splitter(
                SplitterRule::new()
                    .states(WidgetState::PRESSED)
                    .handle(fill(BLUE)),
            ),
    );
    r.splitter.divider_width = WIDTH;
}

/// Whether `a` and `b` are the same colour within a step of 255.
fn same(a: Rgba, b: Color) -> bool {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 1.0 / 255.0)
}

/// The line's bounds and the colour of the last quad painted over its
/// whole box, after a redraw.
fn line(cx: &mut VisualTestContext) -> (Bounds<Pixels>, Option<Rgba>) {
    redraw(cx);
    let b = bounds(cx, "native-splitter-line");
    let colour = cx.update(|window, _| {
        let d = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .rev()
            .filter(|q| q.bounds == d && !q.background.is_transparent())
            .find_map(|q| q.background.as_solid())
            .map(Hsla::to_rgb)
    });
    (b, colour)
}

/// A window with two panels, 100 px each way, in `group`, under kde-breeze
/// patched by `three_fills`.
fn group_window(
    cx: &mut TestAppContext,
    group: fn(&'static str) -> gpui_base::ResizablePanelGroup,
) -> &mut VisualTestContext {
    group_window_of(cx, group, three_fills)
}

/// [`group_window`] under kde-breeze patched by `edit`.
fn group_window_of(
    cx: &mut TestAppContext,
    group: fn(&'static str) -> gpui_base::ResizablePanelGroup,
    edit: fn(&mut ResolvedTheme),
) -> &mut VisualTestContext {
    window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            div()
                .size(px(200.))
                .child(
                    group("group")
                        .child(resizable_panel().size(px(100.)).child(div().size_full()))
                        .child(resizable_panel().child(div().size_full())),
                )
                .into_any_element()
        }),
    )
}

/// The line at rest, under the pointer, pressed and dragged: its colour
/// each time, and its extent across the boundary.
fn rest_hover_press_drag(cx: &mut VisualTestContext, axis: Axis) {
    let (rest, colour) = line(cx);
    let across = if axis == Axis::Horizontal {
        rest.size.width
    } else {
        rest.size.height
    };
    assert_eq!(across, px(WIDTH), "the line's width across the boundary");
    assert!(colour.is_some_and(|c| same(c, RED)), "at rest: {colour:?}");
    let on = rest.center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    let (_, colour) = line(cx);
    assert!(
        colour.is_some_and(|c| same(c, GREEN)),
        "hovered: {colour:?}"
    );
    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
    let (_, colour) = line(cx);
    assert!(colour.is_some_and(|c| same(c, BLUE)), "pressed: {colour:?}");
    let away = on + point(px(10.), px(10.));
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    let (_, colour) = line(cx);
    assert!(colour.is_some_and(|c| same(c, BLUE)), "dragged: {colour:?}");
    cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
}

/// A `splitter.grab_width` stated narrower than the band gpui-base has is
/// named as not drawn. That band the pointer finds round the line where the
/// theme states none: 4 px beside the handle's pixel it is on it, 5 px
/// beside it is not.
#[gpui::test]
fn a_grab_width_narrower_than_gpui_bases_is_named(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut named = |grab, divider| {
        r.splitter.grab_width = grab;
        r.splitter.divider_width = divider;
        crate::widgets::splitter_unmapped(&r).map(|unmapped| unmapped.home())
    };
    assert_eq!(named(None, 1.0), None);
    assert_eq!(named(Some(9.0), 1.0), None);
    assert_eq!(named(Some(12.0), 1.0), None, "taken");
    assert_eq!(named(Some(4.0), 1.0), Some("splitter.grab_width"));
    assert_eq!(named(Some(4.0), 9.0), None, "at least the line's width");
    let cx = group_window(cx, crate::widgets::h_resizable);
    redraw(cx);
    for (x, taken) in [(96.5, true), (95.5, false), (104.5, true), (105.5, false)] {
        cx.simulate_mouse_move(point(px(x), px(50.)), None, Modifiers::default());
        let (_, colour) = line(cx);
        let want = if taken { GREEN } else { RED };
        assert!(colour.is_some_and(|c| same(c, want)), "at {x}: {colour:?}");
    }
}

/// E84: a `splitter.grab_width` of 12 is found round the handle's pixel,
/// past gpui-base's 9: the line there is the hovered one, and a drag begun
/// there, on either side, moves the boundary to the pointer as one begun in
/// the band does, the line pressed until the button is let go. Without the
/// strip the pointer at 95.25 is on the panel, and the boundary stays.
#[gpui::test]
fn a_wider_grab_width_is_taken(base: &mut TestAppContext) {
    fn twelve(r: &mut ResolvedTheme) {
        three_fills(r);
        r.splitter.grab_width = Some(12.0);
    }
    type Group = fn(&'static str) -> gpui_base::ResizablePanelGroup;
    let groups: [(Group, Axis); 2] = [
        (crate::widgets::h_resizable, Axis::Horizontal),
        (crate::widgets::v_resizable, Axis::Vertical),
    ];
    for (group, axis) in groups {
        let on = |along: f32| match axis {
            Axis::Horizontal => point(px(along), px(50.)),
            Axis::Vertical => point(px(50.), px(along)),
        };
        for (from, taken) in [
            (93.75, false),
            (95.25, true),
            (105.75, true),
            (107.25, false),
        ] {
            let mut app = base.clone();
            let cx = window_with_resolved(
                &mut app,
                Preset::KdeBreeze,
                ThemeContext::light(),
                twelve,
                Box::new(move |_, _| {
                    let panel = || {
                        resizable_panel()
                            .size_range(px(20.)..px(180.))
                            .child(div().size_full())
                    };
                    let group = group("group").child(panel().size(px(100.))).child(panel());
                    div().size(px(200.)).child(group).into_any_element()
                }),
            );
            redraw(cx);
            cx.simulate_mouse_move(on(from), None, Modifiers::default());
            let (_, colour) = line(cx);
            let want = if taken { GREEN } else { RED };
            assert!(
                colour.is_some_and(|c| same(c, want)),
                "{axis:?}, at {from}: {colour:?}"
            );
            cx.simulate_mouse_down(on(from), MouseButton::Left, Modifiers::default());
            let (_, colour) = line(cx);
            let want = if taken { BLUE } else { RED };
            assert!(
                colour.is_some_and(|c| same(c, want)),
                "{axis:?}, pressed at {from}: {colour:?}"
            );
            for along in [110., 120.] {
                cx.simulate_mouse_move(on(along), MouseButton::Left, Modifiers::default());
                redraw(cx);
            }
            cx.simulate_mouse_up(on(120.), MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_move(on(20.), None, Modifiers::default());
            let (moved, colour) = line(cx);
            let end = match axis {
                Axis::Horizontal => moved.right(),
                Axis::Vertical => moved.bottom(),
            };
            let want = if taken { px(121.) } else { px(101.) };
            assert!(
                (end - want).abs() <= px(1.),
                "{axis:?}, dragged from {from}: {end:?}"
            );
            assert!(colour.is_some_and(|c| same(c, RED)), "let go: {colour:?}");
        }
    }
}

#[gpui::test]
fn a_groups_line_has_the_themes_width_and_colour(cx: &mut TestAppContext) {
    let cx = group_window(cx, crate::widgets::h_resizable);
    let (line, _) = line(cx);
    assert_eq!(
        line.right(),
        px(101.),
        "the line ends at the handle's pixel past the boundary and grows back over the first panel"
    );
    rest_hover_press_drag(cx, Axis::Horizontal);
}

#[gpui::test]
fn a_vertical_groups_line_has_the_themes_height_and_colour(cx: &mut TestAppContext) {
    let cx = group_window(cx, crate::widgets::v_resizable);
    rest_hover_press_drag(cx, Axis::Vertical);
}

/// A handle inside its container's trailing edge, as a dock's edge: its
/// line grows inward from the edge.
#[gpui::test]
fn a_hugging_handles_line_grows_inward(cx: &mut TestAppContext) {
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        three_fills,
        Box::new(|_, _| {
            div()
                .relative()
                .size(px(100.))
                .debug_selector(|| "container".into())
                .child(
                    gpui_base::resize_handle::<(), gpui::Empty>("edge", Axis::Horizontal)
                        .inside(HandleEdge::Trailing)
                        .with_appearance(crate::widgets::splitter_handle()),
                )
                .into_any_element()
        }),
    );
    let (line, colour) = line(cx);
    let container = bounds(cx, "container");
    assert_eq!(line.right(), container.right(), "on the container's edge");
    assert_eq!(line.size.width, px(WIDTH), "inward");
    assert!(colour.is_some_and(|c| same(c, RED)), "at rest: {colour:?}");
}

/// With no native theme installed the renderer is gpui-component's: its
/// hairline in `border`.
#[gpui::test]
fn with_no_theme_the_handle_is_gpui_components(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        None,
        Box::new(|_, _| {
            div()
                .size(px(200.))
                .child(
                    crate::widgets::h_resizable("group")
                        .child(resizable_panel().size(px(100.)).child(div().size_full()))
                        .child(resizable_panel().child(div().size_full())),
                )
                .into_any_element()
        }),
    );
    let border = cx.update(|_, cx| gpui_component::ActiveTheme::theme(cx).border);
    assert!(
        cx.debug_bounds("native-splitter-line").is_none(),
        "no line of ours"
    );
    let hairline = cx.update(|window, _| {
        let s = window.scale_factor();
        scene_quads(window).into_iter().any(|q| {
            q.background.as_solid() == Some(border)
                && q.bounds.origin.x.0 == 100.0 * s
                && q.bounds.size.width.0 == s
        })
    });
    assert!(
        hairline,
        "gpui-component's 1 px hairline in border at the boundary"
    );
}

/// A dock area with our skin and two panels in a split draws the split's
/// line from the theme.
#[gpui::test]
fn the_docks_split_has_the_themes_line(cx: &mut TestAppContext) {
    use gpui_base::dock::DockArea;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    three_fills(&mut r);
    let area: Rc<RefCell<Option<Entity<DockArea>>>> = Rc::default();
    let built = area.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let area = built
                .borrow_mut()
                .get_or_insert_with(|| docked_area(window, cx))
                .clone();
            div().size(px(200.)).child(area).into_any_element()
        }),
    );
    redraw(cx);
    let (_, colour) = line(cx);
    assert!(
        colour.is_some_and(|c| same(c, RED)),
        "the split's line: {colour:?}"
    );
}

/// 5523 and round 37a's item 3: in a dock area wearing `widgets::DockSkin`
/// under a theme, a drag of a dock's outer edge, gpui-component's own
/// handle, that closes the dock is reported by gpui-component's
/// `DockToggleEvent` (gpui-component 1.1.0 `dock/dock.rs`,
/// `finish_dock_resize`), as without the skin: the reason the skin keeps
/// that handle, which no hook of ours can take over without losing it. The
/// dock is a bottom one, which gpui-base closes on a release below half its
/// least size (gpui-base 1.1.0 `dock/dock_area.rs`, `end_dock_resize`); a
/// drag only opens a side dock.
#[gpui::test]
fn a_drag_closing_a_dock_by_its_edge_is_a_dock_toggle(cx: &mut TestAppContext) {
    use gpui_base::dock::{DockArea, DockLayout, DockPlacement};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    three_fills(&mut r);
    let area: Rc<RefCell<Option<Entity<DockArea>>>> = Rc::default();
    let toggles: Rc<RefCell<Vec<(DockPlacement, bool)>>> = Rc::default();
    let heard = toggles.clone();
    let built = area.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let area = built
                .borrow_mut()
                .get_or_insert_with(|| {
                    let (area, _) = crate::widgets::DockSkin::dock_area("dock", None, window, cx);
                    let centre = DockLayout::tabs().panel(cx.new(|cx| Marked(cx.focus_handle())));
                    let bottom = DockLayout::tabs().panel(cx.new(|cx| Plain(cx.focus_handle())));
                    area.update(cx, |area, cx| {
                        area.set_center(centre, window, cx);
                        area.set_dock(DockPlacement::Bottom, bottom, window, cx);
                        area.set_dock_size(DockPlacement::Bottom, px(200.), window, cx);
                        if !area.is_dock_open(DockPlacement::Bottom) {
                            area.toggle_dock(DockPlacement::Bottom, window, cx);
                        }
                    });
                    let heard = heard.clone();
                    cx.subscribe(
                        &area,
                        move |_, _, event: &gpui_component::dock::DockToggleEvent, _| {
                            heard
                                .borrow_mut()
                                .push((event.placement(), event.is_open()));
                        },
                    )
                    .detach();
                    area
                })
                .clone();
            div().size(px(400.)).child(area).into_any_element()
        }),
    );
    redraw(cx);
    let open = |cx: &mut VisualTestContext| {
        let area = area.borrow().clone();
        area.map(|area| area.read_with(cx, |area, _| area.is_dock_open(DockPlacement::Bottom)))
    };
    assert_eq!(open(cx), Some(true), "the bottom dock open");
    let size = |cx: &mut VisualTestContext| {
        let area = area.borrow().clone();
        area.and_then(|area| area.read_with(cx, |area, _| area.dock_size(DockPlacement::Bottom)))
    };
    // gpui-component's handle lies inside the dock's leading side, where
    // the centre's panel ends.
    let centre = bounds(cx, MARKED);
    let on = point(centre.center().x, centre.bottom() + px(2.));
    cx.simulate_mouse_move(on, None, Modifiers::default());
    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
    for step in [3., 10.] {
        cx.simulate_mouse_move(
            on + point(px(0.), px(step)),
            MouseButton::Left,
            Modifiers::default(),
        );
        redraw(cx);
    }
    let sized = size(cx);
    assert!(
        sized.is_some_and(|sized| sized < px(200.)),
        "the drag lowered the dock ({sized:?}), the centre's panel at {centre:?}"
    );
    let to = point(on.x, centre.bottom() + px(199.));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    redraw(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(open(cx), Some(false), "the drag closed the dock");
    assert_eq!(
        *toggles.borrow(),
        [(DockPlacement::Bottom, false)],
        "the drag reported as a toggle"
    );
}

/// A dock area wearing `widgets::DockSkin`, its centre split in two panels.
fn docked_area(window: &mut Window, cx: &mut gpui::App) -> Entity<gpui_base::dock::DockArea> {
    use gpui_base::dock::DockLayout;
    let (area, _) = crate::widgets::DockSkin::dock_area("dock", None, window, cx);
    let mut split = DockLayout::h_split();
    for _ in 0..2 {
        let panel = cx.new(|cx| Plain(cx.focus_handle()));
        split = split.child(DockLayout::tabs().panel(panel), None);
    }
    area.update(cx, |area, cx| area.set_center(split, window, cx));
    area
}

/// A panel that draws nothing.
pub(super) struct Plain(pub(super) gpui::FocusHandle);

impl gpui_base::dock::Panel for Plain {
    fn panel_name(&self) -> &'static str {
        "Plain"
    }
}

impl gpui_component::dock::Panel for Plain {}

impl gpui::EventEmitter<gpui_base::dock::PanelEvent> for Plain {}

impl gpui::Focusable for Plain {
    fn focus_handle(&self, _: &gpui::App) -> gpui::FocusHandle {
        self.0.clone()
    }
}

impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// The debug selector of [`Marked`]'s box.
const MARKED: &str = "marked-panel";

/// A panel that draws nothing in a box the tests find by [`MARKED`].
struct Marked(gpui::FocusHandle);

impl gpui_base::dock::Panel for Marked {
    fn panel_name(&self) -> &'static str {
        "Marked"
    }
}

impl gpui_component::dock::Panel for Marked {}

impl gpui::EventEmitter<gpui_base::dock::PanelEvent> for Marked {}

impl gpui::Focusable for Marked {
    fn focus_handle(&self, _: &gpui::App) -> gpui::FocusHandle {
        self.0.clone()
    }
}

impl Render for Marked {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().debug_selector(|| MARKED.into())
    }
}

/// Every hook of gpui-base's `DockAreaRenderer`, read from its source,
/// is one `widgets::DockSkin` writes out: a hook gpui-base adds at an
/// upgrade is noticed here.
#[test]
fn every_hook_of_the_dock_renderer_is_forwarded() {
    const WRITTEN: [&str; 8] = [
        "frame",
        "split_frame",
        "center_frame",
        "render_split_handle",
        "closed_dock_extent",
        "render_dock",
        "build_placeholder",
        "tab_group_renderer",
    ];
    let source = std::fs::read_to_string(gpui_base_root().join("src/dock/dock_area.rs"))
        .expect("gpui-base's dock_area.rs reads");
    let start = source
        .find("pub trait DockAreaRenderer")
        .expect("gpui-base declares DockAreaRenderer");
    let body = &source[start..];
    let end = body.find("\n}").expect("the trait ends");
    let hooks: Vec<&str> = body[..end]
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("fn "))
        .filter_map(|rest| rest.split(['(', '<']).next())
        .collect();
    let mut sorted = hooks.clone();
    sorted.sort_unstable();
    let mut written = WRITTEN.to_vec();
    written.sort_unstable();
    assert_eq!(sorted, written, "gpui-base's hooks against DockSkin's");
    let ours = include_str!("../dock.rs");
    for hook in WRITTEN {
        assert!(
            ours.contains(&format!("    fn {hook}(")),
            "DockSkin writes out {hook}"
        );
    }
}

/// gpui-base's source folder, as `cargo metadata` finds it.
fn gpui_base_root() -> std::path::PathBuf {
    let out = std::process::Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("cargo metadata prints JSON");
    let manifest = json["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|p| p["name"] == "gpui-base")
        .and_then(|p| p["manifest_path"].as_str())
        .expect("gpui-base is in the graph");
    std::path::Path::new(manifest)
        .parent()
        .expect("a folder")
        .to_path_buf()
}
