//! Backlog 3077: the shadow gpui-component draws round a window whose frame
//! the system leaves to it, and the trial of cutting it away and drawing the
//! theme's in its place. gpui-component draws one on Linux alone (1.2.0
//! `window_border.rs`, `SHADOW_SIZE`), and GPUI Fast alone lets a test read
//! its scene's shadows ([`scene_read::scene_shadows`]).

use std::panic::Location;

use gpui::{
    App, BoxShadow, ContentMask, Corners, Decorations, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, LayoutId, ScaledPixels, Tiling, size,
};
use gpui_base::{Root, RootPlugin};
use native_theme::WindowState;

use super::*;

/// The window's page: nothing that casts a shadow of its own.
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// The shadows `preset`'s light theme states round a normal window, as gpui
/// takes them.
fn stated(preset: Preset) -> Vec<BoxShadow> {
    let r = preset_resolved(preset, &ThemeContext::light());
    crate::mapping::shadows_of(&r.window.frame(WindowState::default())).unwrap_or_default()
}

/// A window of a `Root` under `preset`'s light theme that draws its own
/// frame, 640 by 440 with its shadow, `radius` the corners of its frame
/// where given; `plugin` registers what stands round the toolkit's frame.
fn framed_window(
    cx: &mut TestAppContext,
    preset: Preset,
    radius: Option<Pixels>,
    plugin: fn(&mut App),
) -> VisualTestContext {
    let r = preset_resolved(preset, &ThemeContext::light());
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        let applied = crate::apply(&r, cx);
        plugin(cx);
        applied
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    // In an update of its own: a second `gpui_component::init` in one
    // application sets the theme registry anew, and the first one's observer
    // of it loads the theme's config again as the update ends, its
    // `window.radius` too.
    if let Some(radius) = radius {
        cx.update(|cx| gpui_component::Theme::global_mut(cx).window_radius = radius);
    }
    let asked = radius
        .or_else(|| crate::mapping::radius_of(&r.window.frame(WindowState::default())).map(px));
    let drawn = cx.update(|cx| gpui_component::Theme::global(cx).window_radius);
    assert_eq!(Some(drawn), asked, "precondition: the frame's corners");
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| Page);
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let tiling = Tiling::default();
    cx.simulate_window_decorations_change(handle.into(), Decorations::Client { tiling });
    cx.simulate_resize(size(px(640.), px(440.)));
    repaint(&mut cx);
    cx
}

/// The frame a window `bounds` large draws: without the shadow round it.
fn frame_in(bounds: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
    let edge = gpui_component::window_paddings(window);
    Bounds::from_corners(
        point(bounds.left() + edge.left, bounds.top() + edge.top),
        point(bounds.right() - edge.right, bounds.bottom() - edge.bottom),
    )
}

/// What a window shows of a shadow it painted, in device pixels, its blur
/// and its colour.
type Shown = (Bounds<ScaledPixels>, ScaledPixels, Hsla);

/// Each shadow the window painted, the frame beside them.
fn painted(cx: &mut VisualTestContext) -> (Bounds<ScaledPixels>, Vec<Shown>) {
    cx.update(|window, _| {
        let whole = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
        let frame = frame_in(whole, window).scale(window.scale_factor());
        let shadows = scene_read::scene_shadows(window)
            .into_iter()
            .map(|s| {
                let shown = s.bounds.intersect(&s.content_mask.bounds);
                (shown, s.blur_radius, s.color)
            })
            .filter(|(shown, _, _)| shown.size.width.0 > 0.0 && shown.size.height.0 > 0.0)
            .collect();
        (frame, shadows)
    })
}

/// 3077, what stands: the shadow round the window is the toolkit's under
/// every theme. adwaita and kde-breeze state shadows of their own, unlike
/// each other, and the window casts the same layers under both, neither
/// theme's.
#[gpui::test]
fn the_windows_shadow_is_the_toolkits_under_every_theme(base: &mut TestAppContext) {
    let layers = |preset| {
        let mut cx = framed_window(&mut base.clone(), preset, None, |_| {});
        let theirs = stated(preset);
        assert!(!theirs.is_empty(), "precondition: {preset:?} states one");
        let (_, shadows) = painted(&mut cx);
        let mut layers: Vec<(ScaledPixels, Hsla)> = Vec::new();
        for (_, blur, colour) in shadows {
            assert!(
                theirs.iter().all(|layer| layer.color != colour),
                "{preset:?}: the theme's own layer is drawn: {colour:?}"
            );
            if !layers.contains(&(blur, colour)) {
                layers.push((blur, colour));
            }
        }
        layers
    };
    let adwaita = layers(Preset::Adwaita);
    assert_eq!(adwaita.len(), 2, "two layers");
    assert_eq!(adwaita, layers(Preset::KdeBreeze), "the same ones");
}

/// The trial's element: what stands in it painted inside the window's frame
/// alone, and adwaita's shadows under it round the frame. Its child is laid
/// out and takes the pointer as without it.
struct Cut(AnyElement);

impl Element for Cut {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        use gpui_component::ActiveTheme as _;

        let frame = frame_in(bounds, window);
        let corners = Corners::all(cx.theme().window_radius);
        window.paint_drop_shadows(frame, corners, &stated(Preset::Adwaita));
        window.with_content_mask(Some(ContentMask { bounds: frame }), |window| {
            self.0.paint(window, cx);
        });
    }
}

/// The plugin that puts [`Cut`] round the toolkit's frame. gpui-base runs
/// the plugins' `decorate` in the order they were registered, so one
/// registered after `gpui_component::init` stands outside the toolkit's.
struct Outside;

impl Render for Outside {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

impl RootPlugin for Outside {
    fn decorate(
        &self,
        surface: AnyElement,
        _: &Root,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        Cut(surface)
    }

    fn has_open_layers(&self, _: &App) -> bool {
        false
    }
}

/// 3077, the trial: [`Cut`] leaves nothing of the toolkit's shadow outside
/// the frame and draws each of adwaita's layers there. In a square frame
/// nothing of the toolkit's is left at all. In a round one it is: the mask is
/// a rectangle, and the toolkit paints its shadow in a square at each round
/// corner too, so a sliver shows outside the corner's curve. That sliver is
/// what keeps the trial from being the connector's way; where this test fails
/// because it is gone, the way is open.
#[gpui::test]
fn cut_at_the_frame_the_toolkits_shadow_stays_at_round_corners(base: &mut TestAppContext) {
    let theirs = stated(Preset::Adwaita);
    assert!(!theirs.is_empty(), "precondition: adwaita states shadows");
    for (radius, sliver) in [(None, true), (Some(px(0.)), false)] {
        let mut cx = framed_window(&mut base.clone(), Preset::Adwaita, radius, |cx| {
            Root::register_plugin::<Outside>(cx, |_, _| Outside);
        });
        let (frame, shadows) = painted(&mut cx);
        let inside = |b: &Bounds<ScaledPixels>| {
            b.left().0 >= frame.left().0 - 0.01
                && b.top().0 >= frame.top().0 - 0.01
                && b.right().0 <= frame.right().0 + 0.01
                && b.bottom().0 <= frame.bottom().0 + 0.01
        };
        let (ours, kits): (Vec<_>, Vec<_>) = shadows
            .into_iter()
            .partition(|(_, _, colour)| theirs.iter().any(|layer| layer.color == *colour));
        assert_eq!(ours.len(), theirs.len(), "{radius:?}: each stated layer");
        assert!(
            ours.iter().all(|(shown, _, _)| !inside(shown)),
            "{radius:?}: the theme's reach out of the frame"
        );
        assert!(
            kits.iter().all(|(shown, _, _)| inside(shown)),
            "{radius:?}: none of the toolkit's out of the frame"
        );
        assert_eq!(!kits.is_empty(), sliver, "{radius:?}: at the corners");
    }
}
