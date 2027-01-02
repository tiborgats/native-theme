//! A panel along one edge of the window: `card.container` with its shadows
//! (K15) on gpui-base's `Sheet`.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Empty, Entity, FocusHandle, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
    rems,
};
use gpui_base::{GlobalState, LayoutDirection, LogicalStyledExt as _, Placement};
use gpui_component::sheet::Sheet as UpstreamSheet;
use gpui_component::{ActiveTheme as _, WindowExt as _, window_paddings};
use native_theme::{
    BlendMode, Color, CornerRadius, Paint, PaintLayer, PartStated, PartStyle, ResolvedTheme,
    WidgetState,
};

use super::super::frame::{Fade, has_gradients};
use super::super::{PartFrame, ThemeSource, scroll_area, shadows};
use super::{
    Act, KIT_CLOSE, OverlayHost, Shown, bar_strip, close_button, give_back, host, line_bands,
    own_bar, padded, padding_sides, upstream_takes, within,
};
use crate::Mapped;

/// How far gpui-component's sheet reaches into the window from its edge,
/// on every side, where the application says nothing (`sheet.rs`,
/// `Sheet::new`); no theme states one.
const UPSTREAM_EXTENT: Pixels = px(350.0);

/// How far gpui-component's sheet slides in, and for how long (`sheet.rs`,
/// `RenderOnce for Sheet`); no theme states either.
const SLIDE: Pixels = px(100.0);
const SLIDE_TIME: Duration = Duration::from_millis(150);

/// What [`open_sheet`]'s closure is given and returns: a title and a body
/// (its children).
///
/// The theme draws it as `card.container`, its fill laid over
/// `colors.window.background`, its shadows with it, its corners on the
/// window's edge square, over `colors.scrim`. Escape, its close button and a
/// press outside close it.
#[derive(Default)]
pub struct Sheet {
    title: Option<SharedString>,
    body: Vec<AnyElement>,
    size: Option<Pixels>,
    on_close: Option<Act>,
    close_label: Option<SharedString>,
}

impl Sheet {
    /// The text of its title row, its accessible name too.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// How far it reaches into the window from its edge, at most across it;
    /// gpui-component's 350 px where not given.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// What is done after the user closed it; not after [`close_sheet`].
    #[must_use]
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// What a screen reader calls its close button, in the application's
    /// language; "Close" where not given. gpui-component's sheet, shown
    /// where ours cannot be, names its own.
    #[must_use]
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// The same sheet as gpui-component's `sheet`.
    fn upstream(self, sheet: UpstreamSheet) -> UpstreamSheet {
        sheet
            .when_some(self.title, |sheet, title| sheet.title(title))
            .when_some(self.size, |sheet, size| sheet.size(size))
            .when_some(self.on_close, |sheet, f| {
                sheet.on_close(move |_, window, cx| f(window, cx))
            })
            .children(self.body)
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

/// What builds a sheet anew for every frame.
type Build = Rc<dyn Fn(Sheet, &mut Window, &mut App) -> Sheet>;

/// The sheet of ours that is open.
#[derive(Clone)]
pub(super) struct OpenSheet {
    id: u64,
    placement: Placement,
    build: Build,
    focus: FocusHandle,
    /// What had the focus before it opened.
    before: Option<FocusHandle>,
    /// The dialog of ours that held `before`.
    opener: Option<u64>,
    body: ScrollHandle,
    /// Whether a drop-down or a menu was open as a press came down outside,
    /// which the press closes then, and not the sheet.
    popup: Rc<Cell<bool>>,
}

impl OpenSheet {
    /// Its number and the focus that holds every other in it.
    pub(super) fn held(&self) -> (u64, &FocusHandle) {
        (self.id, &self.focus)
    }

    /// Its number, what it gives the focus back to and the overlay of ours
    /// that holds that.
    pub(super) fn gave(&self) -> (u64, &Option<FocusHandle>, Option<u64>) {
        (self.id, &self.before, self.opener)
    }

    /// The overlay `id` is gone: where the sheet was opened from it, it
    /// gives the focus to `before` in the overlay `opener` in its place.
    pub(super) fn handed_on(&mut self, id: u64, before: &Option<FocusHandle>, opener: Option<u64>) {
        if self.opener == Some(id) {
            self.before.clone_from(before);
            self.opener = opener;
        }
    }
}

/// The home of the sheet's padding.
const PADDING: &str = "card.container.padding";

/// The sheet's part, where a [`PartFrame`] draws it: the card's over the
/// window's background.
fn part(r: &ResolvedTheme) -> Mapped<PartStyle> {
    let part = r.card.container(WidgetState::NONE);
    PartFrame::new(&part, "card.container")?;
    padding_sides(crate::padding_of(&part), PADDING)?;
    Ok(match r.colors.window.background {
        Some(window) => over_window(part, window),
        None => part,
    })
}

/// `part` with its fill laid over `window`, the window's background: a card
/// lies on that, a sheet on the window's content, which a translucent fill,
/// or none, would show. An opaque fill stays as it is. A theme whose window
/// is itself translucent gives a sheet that is, as a popover and a dialog
/// take the alpha their panels state.
fn over_window(mut part: PartStyle, window: Color) -> PartStyle {
    part.fill = match &part.fill {
        Paint::Complex(paint) if has_gradients(&part) => {
            let ground = PaintLayer::Solid {
                color: window,
                blend: BlendMode::Normal,
            };
            let layers: Vec<PaintLayer> = std::iter::once(ground)
                .chain(paint.layers.iter().cloned())
                .collect();
            Paint::layers(layers)
        }
        fill => Paint::solid(fill.flatten_over(window)),
    };
    part.stated |= PartStated::FILL;
    part
}

/// `part` with its corners on the window's `edge` square: a card's round ones
/// there would leave gaps between the sheet and the window's edge.
fn square_at(mut part: PartStyle, edge: Placement) -> PartStyle {
    let [top_left, top_right, bottom_right, bottom_left] = match part.corners.radius {
        CornerRadius::Uniform(r) => [r; 4],
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => [top_left, top_right, bottom_right, bottom_left],
        _ => return part,
    };
    let off = |radius, sides: [Placement; 2]| {
        if sides.contains(&edge) { 0.0 } else { radius }
    };
    part.corners.radius = CornerRadius::PerCorner {
        top_left: off(top_left, [Placement::Top, Placement::Left]),
        top_right: off(top_right, [Placement::Top, Placement::Right]),
        bottom_right: off(bottom_right, [Placement::Bottom, Placement::Right]),
        bottom_left: off(bottom_left, [Placement::Bottom, Placement::Left]),
    };
    part
}

/// Opens a sheet along the `placement` edge of the window, in place of the
/// one open there before: `f` is given an empty [`Sheet`] and returns it
/// filled, anew for every frame. `Left` and `Right` are the leading and the
/// trailing edge, mirrored from right to left, as gpui-component's.
///
/// Where ours cannot be drawn, gpui-component's opens, as
/// [`open_dialog`](super::open_dialog) says; the answer tells whose did.
pub fn open_sheet(
    placement: Placement,
    window: &mut Window,
    cx: &mut App,
    f: impl Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
) -> Shown {
    let build: Build = Rc::new(f);
    let drawn = ThemeSource::of(cx).is_some_and(|t| t.look(part).is_some());
    let Some(host) = host(window, cx).filter(|_| drawn) else {
        return open_upstream(placement, build, window, cx);
    };
    let focus = cx.focus_handle();
    let asker = host.read(cx).asker(window, cx);
    host.update(cx, |host, cx| {
        let id = host.number();
        let (before, opener) = match host.close_sheet() {
            // Opened from the sheet it replaces, or from nothing.
            Some(gone) if asker.0.is_none() || asker.1 == Some(gone.id) => {
                (gone.before, gone.opener)
            }
            _ => asker,
        };
        host.sheet = Some(OpenSheet {
            id,
            placement,
            build,
            focus: focus.clone(),
            before,
            opener,
            body: ScrollHandle::new(),
            popup: Rc::default(),
        });
        cx.notify();
    });
    focus.focus(window, cx);
    Shown::Ours
}

/// `build`'s sheet as gpui-component's.
fn open_upstream(placement: Placement, build: Build, window: &mut Window, cx: &mut App) -> Shown {
    if !upstream_takes(window) {
        return Shown::Nowhere;
    }
    window.open_sheet_at(placement, cx, move |sheet, window, cx| {
        build(Sheet::default(), window, cx).upstream(sheet)
    });
    Shown::Component
}

/// Closes [`open_sheet`]'s sheet; where none of ours is open,
/// gpui-component's.
pub fn close_sheet(window: &mut Window, cx: &mut App) {
    let ours = host(window, cx).filter(|host| host.read(cx).sheet.is_some());
    match ours {
        Some(host) => {
            close(&host, window, cx);
        }
        None if upstream_takes(window) => window.close_sheet(cx),
        None => {}
    }
}

/// Takes the sheet off; it is gone at once, as gpui-component's.
fn close(host: &Entity<OverlayHost>, window: &mut Window, cx: &mut App) {
    let gone = host.update(cx, |host, cx| {
        cx.notify();
        host.close_sheet()
    });
    if let Some(gone) = gone {
        if gone.focus.contains_focused(window, cx) {
            window.blur(cx);
        }
        give_back(host, gone.before, window, cx);
    }
}

/// The open sheet, drawn outside its host's own render, as a dialog is.
pub(super) struct SheetLayer {
    pub(super) host: Entity<OverlayHost>,
}

into_element!(SheetLayer);

impl RenderOnce for SheetLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.drawn(window, cx) {
            Some(drawn) => drawn,
            None => Empty.into_any_element(),
        }
    }
}

impl SheetLayer {
    fn drawn(self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let open = self.host.read(cx).sheet.clone()?;
        let theme = ThemeSource::of(cx).and_then(|t| t.look(part));
        let Some(part) = theme else {
            self.host.update(cx, |host, _| host.close_sheet());
            window.defer(cx, move |window, cx| {
                if let Some(before) = open.before {
                    before.focus(window, cx);
                }
                // The window has a `Root`, as it has a host.
                let _: Shown = open_upstream(open.placement, open.build, window, cx);
            });
            return None;
        };
        let padding = padding_sides(crate::padding_of(&part), PADDING).ok()?;
        let bands = line_bands(&part, PADDING);
        let sheet = (open.build)(Sheet::default(), window, cx);
        let name = sheet.title.clone();
        let on_close = sheet.on_close;
        let host = self.host;
        let act: Act = Rc::new(move |window, cx| {
            if host.read(cx).sheet.is_some() {
                close(&host, window, cx);
                if let Some(on_close) = &on_close {
                    on_close(window, cx);
                }
            }
        });

        let edge = window_paddings(window);
        let view = within(window.viewport_size(), &edge);
        let key = gpui::ElementId::from(("native-sheet", open.id));
        let transition = gpui_base::Transition::new(SLIDE_TIME);
        let slide = Fade::kept(key.clone(), false, transition, window, cx)?;
        let out = px(f32::from(SLIDE) * (slide.clamp(0.0, 1.0) - 1.0));
        let placement = match (open.placement, LayoutDirection::global(cx)) {
            (Placement::Left, LayoutDirection::Rtl) => Placement::Right,
            (Placement::Right, LayoutDirection::Rtl) => Placement::Left,
            (placement, _) => placement,
        };
        let part = square_at(part, placement);
        // Beside the application's own title bar, as gpui-component's sheet,
        // and never wider than the window.
        let bar = own_bar(window);
        let room = if placement.is_horizontal() {
            view.width
        } else {
            px((f32::from(view.height) - f32::from(bar)).max(0.0))
        };
        let size = sheet.size.unwrap_or(UPSTREAM_EXTENT).min(room);

        let close_button = close_button(
            "native-sheet-close",
            sheet.close_label,
            false,
            KIT_CLOSE,
            act.clone(),
            window,
            cx,
        );
        // The title's row as gpui-component lays it (`sheet.rs`,
        // `RenderOnce for Sheet`), starting where the body does where the
        // theme states the padding there.
        let [_, right, _, left] = crate::padding_of(&part);
        let start = if LayoutDirection::global(cx) == LayoutDirection::Rtl {
            right
        } else {
            left
        };
        let header = div()
            .flex_none()
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .w_full()
            .map(|header| match start {
                Some(start) => header.ps(px(start), cx),
                None => header.ps(rems(1.0), cx),
            })
            .pe(rems(0.75), cx)
            .py_2()
            .child(
                div()
                    .debug_selector(|| "native-sheet-title".into())
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .children(sheet.title),
            )
            .child(close_button);
        let sides = gpui::Edges {
            top: 0.0,
            ..padding
        };
        let frame = padded(
            PartFrame::new(&part, "card.container")
                .ok()?
                .casting(&part, shadows::modal()),
            bands.map(|v| px(*v)),
        )
        .size_full()
        .flex()
        .flex_col()
        .child(header)
        .child(
            div().flex_grow(1.0).flex_shrink(1.0).min_h_0().child(
                scroll_area(
                    "native-sheet-body",
                    &open.body,
                    padded(div(), sides.map(|v| px(*v))).children(sheet.body),
                )
                .on_panel(crate::fill_color(&part))
                .size_full(),
            ),
        );
        let surface = div()
            .id(key)
            .debug_selector(|| "native-sheet".into())
            .absolute()
            .occlude()
            .role(Role::Dialog)
            .when_some(name, |surface, name| surface.aria_label(name))
            .a11y_synthetic_children(|builder| builder.parent_node().set_modal())
            .map(|surface| match placement {
                Placement::Top => surface
                    .top(px(f32::from(bar) + f32::from(out)))
                    .left_0()
                    .right_0()
                    .h(size),
                Placement::Bottom => surface.bottom(out).left_0().right_0().h(size),
                Placement::Left => surface.left(out).top(bar).bottom_0().w(size),
                Placement::Right => surface.right(out).top(bar).bottom_0().w(size),
            })
            .child(frame);
        let below = px(f32::from(edge.top) + f32::from(bar));
        let (before, popup) = (open.popup.clone(), open.popup);
        let scrim = div()
            .size_full()
            .occlude()
            .bg(cx.theme().overlay)
            .capture_any_mouse_down(move |event, _, cx| {
                let closes = event.button == MouseButton::Left && event.position.y >= below;
                before.set(closes && GlobalState::is_in_deferred_context(cx));
            })
            .children(bar_strip(window));
        Some(
            gpui_base::Sheet::new(cx)
                .focus_handle(open.focus)
                .top(edge.top)
                .left(edge.left)
                .w(view.width)
                .h(view.height)
                .dismiss_before_y(below)
                .request_close(move |window, cx| {
                    if !popup.replace(false) {
                        act(window, cx);
                    }
                })
                .overlay(scrim)
                .surface(surface)
                .into_any_element(),
        )
    }
}
