//! [`TitleBar`]: gpui-component's `TitleBar` with the window's caption
//! buttons laid out as the theme's `window.caption_layout` states them, in
//! the title bar's direction (kde-more.md K915, K972).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Corners, Decorations, DefiniteLength, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, TITLE_BAR_HEIGHT};
use native_theme::{CaptionButtonKind, Direction, IconStated, Paint, PartStated, WidgetState};

use super::ThemeSource;
use crate::{Mapped, Unmapped};

/// gpui-component's title bar's left padding on Linux, where the
/// application states none (title_bar.rs, `TITLE_BAR_LEFT_PADDING`): the
/// buttons at the bar's left end stand after it.
const OWN_LEFT_PADDING: Pixels = px(12.);

/// The names assistive technology reads for the caption buttons, which
/// have only an icon. English, as gpui-component's own `en` labels
/// (locales/ui.yml, `TitleBar`), unless the application sets its own
/// ([`TitleBar::labels`]): component's translations are its own.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CaptionLabels {
    /// "Minimize".
    pub minimize: SharedString,
    /// "Maximize".
    pub maximize: SharedString,
    /// "Restore".
    pub restore: SharedString,
    /// "Close".
    pub close: SharedString,
}

impl Default for CaptionLabels {
    fn default() -> Self {
        Self {
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        }
    }
}

impl CaptionLabels {
    fn of(&self, kind: CaptionButtonKind) -> SharedString {
        match kind {
            CaptionButtonKind::Minimize => self.minimize.clone(),
            CaptionButtonKind::Restore => self.restore.clone(),
            CaptionButtonKind::Close => self.close.clone(),
            _ => self.maximize.clone(),
        }
    }
}

/// A caption button's look: `window.caption_button(kind, state)`'s least
/// size, margin and solid fill, and `window.caption_icon(kind, state)`'s
/// size and colour, at rest, under the pointer and pressed. Each one
/// unstated is gpui-component's own (title_bar.rs, `WindowControl`).
#[derive(Clone, Debug, PartialEq)]
struct ButtonLook {
    size: [Option<Pixels>; 2],
    margin: [Option<Pixels>; 4],
    fill: [Option<Hsla>; 3],
    icon_size: Option<Pixels>,
    icon_color: [Option<Hsla>; 3],
}

/// The pointer's states a caption button is drawn in: at rest, under the
/// pointer, pressed.
const POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
];

/// The homes of the caption button `kind`'s part and icon.
fn homes(kind: CaptionButtonKind) -> (&'static str, &'static str) {
    match kind {
        CaptionButtonKind::Minimize => (
            "window.caption_button(Minimize)",
            "window.caption_icon(Minimize)",
        ),
        CaptionButtonKind::Restore => (
            "window.caption_button(Restore)",
            "window.caption_icon(Restore)",
        ),
        CaptionButtonKind::Close => ("window.caption_button(Close)", "window.caption_icon(Close)"),
        _ => (
            "window.caption_button(Maximize)",
            "window.caption_icon(Maximize)",
        ),
    }
}

impl ButtonLook {
    /// The look of the caption button `kind` of `r`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at the part's or the icon's home where it states a
    /// property the button does not draw (any but the least size, the
    /// margin, a solid fill, the icon's size and colour), a most size other
    /// than its least, or a fill of layers.
    fn of(r: &native_theme::ResolvedTheme, kind: CaptionButtonKind) -> Mapped<Self> {
        let (part_home, icon_home) = homes(kind);
        let drawn = PartStated::FILL
            | PartStated::MARGIN_TOP
            | PartStated::MARGIN_RIGHT
            | PartStated::MARGIN_BOTTOM
            | PartStated::MARGIN_LEFT;
        let drawn_icon = IconStated::SIZE | IconStated::COLOR;
        let mut fill = [None; 3];
        let mut icon_color = [None; 3];
        for (at, state) in POINTER.into_iter().enumerate() {
            let part = r.window.caption_button(kind, state);
            let icon = r.window.caption_icon(kind, state);
            let undrawn = !part.stated.difference(drawn).is_empty()
                || (part.max_size[0].is_some() && part.max_size[0] != part.min_size[0])
                || (part.max_size[1].is_some() && part.max_size[1] != part.min_size[1]);
            if undrawn {
                return Err(Unmapped(part_home));
            }
            if !icon.stated.difference(drawn_icon).is_empty() {
                return Err(Unmapped(icon_home));
            }
            if part.stated.contains(PartStated::FILL) {
                let paint = match part.fill {
                    Paint::None => gpui::transparent_black(),
                    Paint::Solid(color) => crate::hsla(color),
                    Paint::Complex(_) => return Err(Unmapped(part_home)),
                };
                if let Some(slot) = fill.get_mut(at) {
                    *slot = Some(paint);
                }
            }
            if icon.stated.contains(IconStated::COLOR)
                && let Some(slot) = icon_color.get_mut(at)
            {
                *slot = Some(crate::hsla(icon.color));
            }
        }
        let part = r.window.caption_button(kind, WidgetState::NONE);
        let icon = r.window.caption_icon(kind, WidgetState::NONE);
        let side = |flag: PartStated, value: f32| part.stated.contains(flag).then(|| px(value));
        Ok(Self {
            size: part.min_size.map(|side| side.map(px)),
            margin: [
                side(PartStated::MARGIN_TOP, part.margin.top),
                side(PartStated::MARGIN_RIGHT, part.margin.right),
                side(PartStated::MARGIN_BOTTOM, part.margin.bottom),
                side(PartStated::MARGIN_LEFT, part.margin.left),
            ],
            fill,
            icon_size: icon
                .stated
                .contains(IconStated::SIZE)
                .then(|| px(icon.size)),
            icon_color,
        })
    }
}

/// The caption buttons a theme lays out: each end's in its list's order
/// with its look, the title bar's direction, and whether the window is
/// maximised (its maximise button then the restore one).
#[derive(Clone, Debug, PartialEq)]
struct Caption {
    leading: Vec<(CaptionButtonKind, ButtonLook)>,
    trailing: Vec<(CaptionButtonKind, ButtonLook)>,
    direction: Direction,
}

impl Caption {
    /// The caption of `r` in a window `maximized` or not, of the buttons
    /// `supported` keeps; `None` where `r` states no `window.caption_layout`.
    /// The window's icon of the layout is left out: it is the application's,
    /// [`window_icon`](crate::icons::window_icon).
    fn of(
        r: &native_theme::ResolvedTheme,
        maximized: bool,
        supported: gpui::WindowControls,
    ) -> Mapped<Option<Self>> {
        let Some(layout) = r.window.caption_layout.as_ref() else {
            return Ok(None);
        };
        let end = |kinds: &[CaptionButtonKind]| -> Mapped<Vec<(CaptionButtonKind, ButtonLook)>> {
            kinds
                .iter()
                .filter_map(|kind| match kind {
                    CaptionButtonKind::Minimize => supported.minimize.then_some(*kind),
                    CaptionButtonKind::Maximize | CaptionButtonKind::Restore => {
                        supported.maximize.then_some(if maximized {
                            CaptionButtonKind::Restore
                        } else {
                            CaptionButtonKind::Maximize
                        })
                    }
                    CaptionButtonKind::Close => Some(*kind),
                    _ => None,
                })
                .map(|kind| ButtonLook::of(r, kind).map(|look| (kind, look)))
                .collect()
        };
        Ok(Some(Self {
            leading: end(&layout.leading)?,
            trailing: end(&layout.trailing)?,
            direction: r.context.title_bar_direction(),
        }))
    }
}

/// What a press on a caption button calls where it closes the window.
type OnClose = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// gpui-component's `TitleBar` (`gpui_component::TitleBar`), with the
/// window's caption buttons laid out as the theme states them.
///
/// Where the installed theme states `window.caption_layout` (kde-breeze:
/// minimise, maximise and close at the trailing end, kde-more.md K915), on
/// Linux in a window that draws its own decoration, gpui-component's window
/// controls are turned off and the bar draws its own: each end's buttons in
/// the list's order from that end, in the title bar's direction
/// ([`ThemeContext::title_bar_direction`](native_theme::ThemeContext::title_bar_direction)):
/// from right to left the trailing end is the left one and its list runs
/// from right to left, close the leftmost (K972). A button is drawn only
/// where the window says it supports it (`Window::window_controls`; close
/// always, as gpui-component's), and calls gpui's own window action:
/// minimise, zoom (maximise or restore), or close, `window.remove_window()`
/// or [`on_close_window`](Self::on_close_window)'s. The window's icon of the
/// layout is the application's child, [`window_icon`](crate::icons::window_icon).
/// The children stand between the two ends, spaced as gpui-component's bar
/// spaces them (`justify_between`).
///
/// Each button's size, margin and fill at rest, under the pointer and
/// pressed are `window.caption_button(kind, state)`'s, its icon's size and
/// colour `window.caption_icon(kind, state)`'s; each one unstated is
/// gpui-component's own (title_bar.rs, `WindowControl`: as wide as
/// `TITLE_BAR_HEIGHT`, the bar's height, the hover and pressed colours
/// `secondary_hover`, `secondary_active`, `danger` and `danger_active`
/// for close, the icon `Small`). No preset states one.
///
/// Under a theme that states no layout, a property the button does not
/// draw, or none installed, and on every other platform or decoration, it
/// is gpui-component's bar with its own controls (on Linux laid out by
/// `App::button_layout`, which no API sets).
pub struct TitleBar {
    style: StyleRefinement,
    children: Vec<AnyElement>,
    on_close_window: Option<OnClose>,
    labels: CaptionLabels,
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleBar {
    /// A title bar of no children.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
            on_close_window: None,
            labels: CaptionLabels::default(),
        }
    }

    /// What the close button calls in place of `window.remove_window()`
    /// (gpui-component's `TitleBar::on_close_window`, Linux only).
    #[must_use]
    pub fn on_close_window(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_window = Some(Rc::new(f));
        self
    }

    /// The names the bar's own caption buttons are read by.
    #[must_use]
    pub fn labels(mut self, labels: CaptionLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for TitleBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TitleBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = cfg!(target_os = "linux")
            && matches!(window.window_decorations(), Decorations::Client { .. });
        let maximized = window.is_maximized();
        let supported = window.window_controls();
        let caption = own
            .then(|| {
                ThemeSource::of(cx).and_then(|t| t.look(|r| Caption::of(r, maximized, supported)))
            })
            .flatten()
            .flatten();
        let left_inset = match self.style.padding.left {
            Some(DefiniteLength::Absolute(length)) => length.to_pixels(window.rem_size()),
            _ => OWN_LEFT_PADDING,
        };
        let mut bar = gpui_component::TitleBar::new();
        *bar.style() = self.style;
        if let Some(close) = self.on_close_window.clone() {
            bar = bar.on_close_window(move |event, window, cx| close(event, window, cx));
        }
        let Some(caption) = caption else {
            return bar.children(self.children).into_any_element();
        };
        let radii = gpui_component::window_corner_radii(window, cx);
        let (mut left, mut right) = match caption.direction {
            Direction::Rtl => (caption.trailing, caption.leading),
            _ => (caption.leading, caption.trailing),
        };
        if caption.direction == Direction::Rtl {
            left.reverse();
            right.reverse();
        }
        let left_count = left.len();
        let right_count = right.len();
        let buttons = |kinds: Vec<(CaptionButtonKind, ButtonLook)>,
                       corner: &dyn Fn(usize) -> Corners<Pixels>,
                       cx: &App| {
            kinds
                .into_iter()
                .enumerate()
                .map(|(at, (kind, look))| {
                    caption_button(
                        kind,
                        look,
                        self.labels.of(kind),
                        self.on_close_window.clone(),
                        corner(at),
                        cx,
                    )
                })
                .collect::<Vec<_>>()
        };
        let left_corner = |at: usize| Corners {
            top_left: if at == 0 {
                px((f32::from(radii.top_left) - f32::from(left_inset)).max(0.))
            } else {
                px(0.)
            },
            ..Corners::default()
        };
        let right_corner = |at: usize| Corners {
            top_right: if right_count.checked_sub(1) == Some(at) {
                radii.top_right
            } else {
                px(0.)
            },
            ..Corners::default()
        };
        let left = buttons(left, &left_corner, cx);
        let right = buttons(right, &right_corner, cx);
        let end = |id: &'static str, buttons: Vec<Stateful<gpui::Div>>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .h_full()
                .children(buttons)
        };
        bar.window_controls(false)
            .when(left_count > 0, |bar| {
                bar.child(end("native-caption-left", left))
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .justify_between()
                    .children(self.children),
            )
            .when(right_count > 0, |bar| {
                bar.child(end("native-caption-right", right))
            })
            .into_any_element()
    }
}

/// The caption button `kind` drawn in `look`, read by `label`, its corners
/// rounded `corners` where they meet the window's: it calls gpui's window
/// action for `kind`, closing through `on_close` where given.
fn caption_button(
    kind: CaptionButtonKind,
    look: ButtonLook,
    label: SharedString,
    on_close: Option<OnClose>,
    corners: Corners<Pixels>,
    cx: &App,
) -> Stateful<gpui::Div> {
    let (id, icon) = match kind {
        CaptionButtonKind::Minimize => ("native-caption-minimize", IconName::WindowMinimize),
        CaptionButtonKind::Restore => ("native-caption-restore", IconName::WindowRestore),
        CaptionButtonKind::Close => ("native-caption-close", IconName::WindowClose),
        _ => ("native-caption-maximize", IconName::WindowMaximize),
    };
    let theme = cx.theme();
    let (own_hover, own_pressed, own_ink) = if kind == CaptionButtonKind::Close {
        (theme.danger, theme.danger_active, theme.danger_foreground)
    } else {
        (
            theme.secondary_hover,
            theme.secondary_active,
            theme.secondary_foreground,
        )
    };
    let [rest_fill, hover_fill, pressed_fill] = look.fill;
    let [rest_ink, hover_ink, pressed_ink] = look.icon_color;
    let hover = (
        hover_fill.unwrap_or(own_hover),
        hover_ink.unwrap_or(own_ink),
    );
    let pressed = (
        pressed_fill.unwrap_or(own_pressed),
        pressed_ink.unwrap_or(own_ink),
    );
    let [top, right, bottom, left] = look.margin;
    let icon = match look.icon_size {
        Some(size) => Icon::new(icon).with_size(size),
        None => Icon::new(icon).small(),
    };
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .flex_shrink_0()
        .justify_center()
        .items_center()
        .map(|button| match look.size[0] {
            Some(width) => button.w(width),
            None => button.w(TITLE_BAR_HEIGHT),
        })
        .map(|button| match look.size[1] {
            Some(height) => button.h(height),
            None => button.h_full(),
        })
        .when_some(top, |button, side| button.mt(side))
        .when_some(right, |button, side| button.mr(side))
        .when_some(bottom, |button, side| button.mb(side))
        .when_some(left, |button, side| button.ml(side))
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .when_some(rest_fill, |button, fill| button.bg(fill))
        .when_some(rest_ink, |button, ink| button.text_color(ink))
        .hover(move |style| style.bg(hover.0).text_color(hover.1))
        .active(move |style| style.bg(pressed.0).text_color(pressed.1))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            match kind {
                CaptionButtonKind::Minimize => window.minimize_window(),
                CaptionButtonKind::Close => match &on_close {
                    Some(close) => close(event, window, cx),
                    None => window.remove_window(),
                },
                _ => window.zoom_window(),
            }
        })
        .child(icon)
}
