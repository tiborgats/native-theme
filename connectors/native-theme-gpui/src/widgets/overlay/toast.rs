//! A message that comes and goes by itself: the theme's popover panel on
//! gpui-base's toast stack, placed and timed as gpui-component's
//! notifications.

use std::time::Duration;

use gpui::{
    Anchor, App, Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, SharedString, StatefulInteractiveElement as _, Styled as _, Task, Window, deferred,
    div, prelude::FluentBuilder as _, px, relative, rems,
};
use gpui_base::ToastTransitionStatus;
use gpui_base::{
    LayoutDirection, LogicalStyledExt as _, TOP_PRIORITY, ToastManager, ToastMotion, ToastOptions,
    ToastStack, ToastStackState, logical_anchor,
};
use gpui_component::notification::{Notification, NotificationDelivery, NotificationType};
use gpui_component::{ActiveTheme as _, IconName, WindowExt as _, window_paddings};
use native_theme::{PartStyle, ResolvedTheme, StatusKind};

use super::super::button::{BUTTON_ICON_SIZE, KIT_XSMALL, bands_inside};
use super::super::frame::{Fade, padding_inside};
use super::super::paragraph::paragraph;
use super::super::popup::Inert;
use super::super::{ButtonIcon, LabelFont, PartFrame, ThemeSource, shadows};
use super::{OverlayHost, Shown, close_button, host, upstream_takes};
use crate::Mapped;

/// How long a toast stays, how it comes and goes and how often its time is
/// looked at: gpui-component's (`notification.rs`, the constants and
/// `NotificationList::push`); no theme states them.
const STAYS: Duration = Duration::from_secs(5);
const TRAVEL: Pixels = px(96.0);
const ADVANCE: Duration = Duration::from_millis(50);

/// The group a toast names itself by, whose hover shows its close button.
const GROUP: &str = "native-toast";

/// What [`show_toast`] shows: a title, a line under it, and what it is
/// about. The theme draws it as `popover.panel`, its shadows with it, inside
/// at least the paddings of gpui-component's notification where the theme
/// states no `message.container`.
#[derive(Clone, Debug, Default)]
pub struct Toast {
    title: SharedString,
    body: Option<SharedString>,
    kind: StatusKind,
    close_label: Option<SharedString>,
}

impl Toast {
    /// A toast of information reading `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// The text under its title.
    #[must_use]
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Whether it tells of an error, a warning, a success or something
    /// else: its icon.
    #[must_use]
    pub fn kind(mut self, kind: StatusKind) -> Self {
        self.kind = kind;
        self
    }

    /// What a screen reader calls its close button, in the application's
    /// language; "Close" where not given. gpui-component's notification,
    /// shown where ours cannot be, names its own.
    #[must_use]
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// The same toast as gpui-component's.
    fn upstream(self) -> Notification {
        Notification::new()
            .title(self.title)
            .when_some(self.body, |note, body| note.message(body))
            .with_type(match self.kind {
                StatusKind::Error => NotificationType::Error,
                StatusKind::Warning => NotificationType::Warning,
                StatusKind::Success => NotificationType::Success,
                _ => NotificationType::Info,
            })
    }
}

/// The toasts shown in a window.
pub(super) struct Toasts {
    shown: ToastManager<u64, Toast>,
    stack: ToastStackState,
    pub(super) focus: FocusHandle,
    /// Looks at their time while any is shown.
    clock: Option<Task<()>>,
}

impl Toasts {
    pub(super) fn new(cx: &mut Context<OverlayHost>) -> Self {
        Self {
            shown: ToastManager::new(ToastMotion::sonner()),
            stack: ToastStackState::default(),
            focus: cx.focus_handle().tab_stop(true),
            clock: None,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }
}

/// What a toast is drawn with.
struct Look {
    panel: PartStyle,
    text: LabelFont,
    colour: Option<gpui::Hsla>,
    /// Whether the theme states a message box of its own
    /// (`message.container`), the paddings of whose panels stand as stated.
    own_box: bool,
}

fn look(r: &ResolvedTheme) -> Mapped<Look> {
    let panel = r.popover.panel.clone();
    PartFrame::new(&panel, "popover.panel")?;
    Ok(Look {
        panel,
        text: LabelFont::of(
            &r.popover.text,
            r.typography.line_height_multiplier,
            "popover.text",
        )?,
        colour: crate::text_color_of(&r.popover.text),
        own_box: !r
            .message
            .container(StatusKind::Information)
            .stated
            .is_empty(),
    })
}

/// Shows `toast` over the window for five seconds, as gpui-component's
/// notifications: at `Theme::notification`'s place, over every dialog, its
/// time standing still while the pointer is on the stack.
///
/// Where ours cannot be drawn, gpui-component's is shown, as
/// [`open_dialog`](super::open_dialog) says. Where `Theme::notification`
/// asks for the system's notification centre, gpui-component posts it
/// there, and ours is shown only where it asks for one in the window too.
/// The answer tells whose was shown.
pub fn show_toast(toast: Toast, window: &mut Window, cx: &mut App) -> Shown {
    if !upstream_takes(window) {
        return Shown::Nowhere;
    }
    let drawn = ThemeSource::of(cx).is_some_and(|t| t.look(look).is_some());
    let delivery = cx.theme().notification.delivery;
    let ours = host(window, cx).filter(|_| drawn && delivery.includes_in_app());
    let Some(host) = ours else {
        window.push_notification(toast.upstream(), cx);
        return Shown::Component;
    };
    if delivery.includes_system() {
        window.push_notification(toast.clone().upstream().system(), cx);
    }
    let now = cx.background_executor().now();
    host.update(cx, |host, cx| {
        let id = host.number();
        let options = ToastOptions {
            timeout: Some(STAYS),
        };
        host.toasts.shown.push(id, toast, options, now);
        if host.toasts.clock.is_none() {
            host.toasts.clock = Some(cx.spawn(async move |host, cx| {
                loop {
                    cx.background_executor().timer(ADVANCE).await;
                    let goes_on = host.update(cx, advance);
                    if !goes_on.unwrap_or(false) {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    });
    Shown::Ours
}

/// Moves the toasts' time on; whether any is left.
fn advance(host: &mut OverlayHost, cx: &mut Context<OverlayHost>) -> bool {
    let now = cx.background_executor().now();
    let toasts = &mut host.toasts;
    if toasts
        .shown
        .advance(now, toasts.stack.is_expanded())
        .changed
    {
        cx.notify();
    }
    let left = !toasts.shown.is_empty();
    if !left {
        toasts.clock = None;
        // The pointer on the last toast would else hold the time of those
        // shown later, wherever it is by then.
        toasts.stack = ToastStackState::default();
    }
    left
}

/// The window's toasts, drawn; `None` where it has none.
pub(super) fn drawn(
    host: &mut OverlayHost,
    window: &mut Window,
    cx: &mut Context<OverlayHost>,
) -> Option<impl IntoElement + use<>> {
    if host.toasts.is_empty() {
        return None;
    }
    let Some(look) = ThemeSource::of(cx).and_then(|t| t.look(look)) else {
        // The theme changed to one that cannot draw them, or is gone.
        let toasts: Vec<Toast> = host
            .toasts
            .shown
            .iter()
            .filter(|(_, _, status)| *status != ToastTransitionStatus::Ending)
            .map(|(_, toast, _)| toast.clone())
            .collect();
        host.toasts = Toasts::new(cx);
        window.defer(cx, move |window, cx| {
            for toast in toasts {
                let note = toast.upstream().delivery(NotificationDelivery::InApp);
                window.push_notification(note, cx);
            }
        });
        return None;
    };
    let settings = cx.theme().notification.clone();
    let (margins, width) = (settings.margins, settings.width);
    // Given for a window read left to right, as gpui-component's.
    let place = logical_anchor(settings.placement, LayoutDirection::global(cx));
    let shown: Vec<(u64, Toast, ToastTransitionStatus)> = host
        .toasts
        .shown
        .visible(settings.max_items)
        .map(|(id, toast, status)| (*id, toast.clone(), status))
        .collect();
    let cards: Vec<_> = shown
        .into_iter()
        .filter_map(|(id, toast, status)| {
            let card = card(id, toast, status, &look, place, window, cx)?;
            Some((gpui::ElementId::from(("native-toast-item", id)), card))
        })
        .collect();
    let stack = cards
        .into_iter()
        .fold(
            ToastStack::new("native-toasts", host.toasts.stack.clone()),
            |stack, (id, card)| stack.item(id, card),
        )
        .placement(place)
        .focus_handle(host.toasts.focus.clone())
        .absolute()
        .w(width)
        .map(|stack| match place {
            Anchor::TopLeft => stack.top(margins.top).left(margins.left),
            Anchor::TopCenter => stack
                .top(margins.top)
                .left(relative(0.5))
                .ml(px(f32::from(width) * -0.5)),
            Anchor::BottomLeft => stack.bottom(margins.bottom).left(margins.left),
            Anchor::BottomCenter => stack
                .bottom(margins.bottom)
                .left(relative(0.5))
                .ml(px(f32::from(width) * -0.5)),
            Anchor::BottomRight => stack.bottom(margins.bottom).right(margins.right),
            Anchor::LeftCenter => stack.left(margins.left).top_0().bottom_0().my_auto(),
            Anchor::RightCenter => stack.right(margins.right).top_0().bottom_0().my_auto(),
            Anchor::TopRight => stack.top(margins.top).right(margins.right),
        });
    let edge = window_paddings(window);
    // Over every dialog and the popups inside it, ours and
    // gpui-component's, at the priority of gpui-component's notifications
    // (`root.rs`, `TOP_PRIORITY`).
    Some(
        deferred(
            div()
                .absolute()
                .top(edge.top)
                .right(edge.right)
                .bottom(edge.bottom)
                .left(edge.left)
                .child(stack),
        )
        .with_priority(TOP_PRIORITY),
    )
}

/// One toast's card.
fn card(
    id: u64,
    toast: Toast,
    status: ToastTransitionStatus,
    look: &Look,
    place: Anchor,
    window: &mut Window,
    cx: &mut Context<OverlayHost>,
) -> Option<impl IntoElement + use<>> {
    let motion = ToastMotion::sonner();
    let leaving = status == ToastTransitionStatus::Ending;
    let time = if leaving {
        motion.exit_duration
    } else {
        motion.duration
    };
    let key = gpui::ElementId::from(("native-toast", id));
    let curve = gpui_component::animation::cubic_bezier(0.25, 0.1, 0.25, 1.0);
    let transition = gpui_base::Transition::new(time).ease(curve);
    let opacity = Fade::kept(key.clone(), leaving, transition, window, cx)?.clamp(0.0, 1.0);
    let away = f32::from(TRAVEL) * (1.0 - opacity);
    let shift = px(match place {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => -away,
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => away,
        _ => 0.0,
    });
    let (name, colour) = match toast.kind {
        StatusKind::Error => (IconName::CircleX, cx.theme().danger),
        StatusKind::Warning => (IconName::TriangleAlert, cx.theme().warning),
        StatusKind::Success => (IconName::CircleCheck, cx.theme().success),
        _ => (IconName::Info, cx.theme().info),
    };
    let icon = ButtonIcon::from(name).drawn(BUTTON_ICON_SIZE.to_pixels(window.rem_size()));
    let host = cx.entity();
    let dismiss = move |cx: &mut App| {
        let now = cx.background_executor().now();
        host.update(cx, |host, cx| {
            if host.toasts.shown.dismiss(&id, now) {
                cx.notify();
            }
        });
    };
    let by_button = dismiss.clone();
    let close = close_button(
        "native-toast-close",
        toast.close_label,
        false,
        KIT_XSMALL,
        std::rc::Rc::new(move |_, cx| by_button(cx)),
        window,
        cx,
    );

    // gpui-component's paddings and gap (`notification.rs`, `Render for
    // Notification`) where the panel states none, inside its line, and
    // where it states less under a theme with no message box of its own: a
    // popover's panel may be a menu's, whose rows bring their own paddings,
    // and gpui-base lets the older ones of a collapsed stack peek out by
    // `ToastMotion`'s 14 px, where only a padding's fill is to show.
    let rem = window.rem_size();
    let [down, across] = [rems(0.875), rems(1.0)].map(|v| f32::from(v.to_pixels(rem)));
    let own = [down, across, down, across];
    let mut inside = padding_inside(&look.panel, own, "popover.panel");
    if !look.own_box {
        let lines = bands_inside(&look.panel, "popover.panel");
        for ((side, own), line) in inside.iter_mut().zip(own).zip(lines) {
            *side = side.max(own + line.unwrap_or_default());
        }
    }
    let [top, right, bottom, left] = inside.map(px);
    let gap = look.text.line_gap;
    let frame = PartFrame::new(&look.panel, "popover.panel")
        .ok()?
        // Its ink by the cube of the opacity, on top of the toast's own fade
        // (`notification.rs`, `Render for Notification`).
        .casting(&look.panel, shadows::toast())
        .inked_by(opacity.powi(3))
        .faded_by(opacity)
        .flex()
        .flex_row_dir(cx)
        .items_start()
        .gap_3()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .child(
            // As high as a line of text, the icon in its middle.
            div()
                .debug_selector(move || format!("native-toast-{id}-icon"))
                .h(look.text.line_height.to_pixels(look.text.size.into(), rem))
                .flex_none()
                .flex()
                .items_center()
                .text_color(colour)
                .child(icon),
        )
        .child(
            look.text
                .text()
                .when_some(look.colour, |text, colour| text.text_color(colour))
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .debug_selector(move || format!("native-toast-{id}"))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(paragraph(toast.title, gap)),
                )
                .children(toast.body.map(|body| {
                    div()
                        .debug_selector(move || format!("native-toast-{id}-body"))
                        .child(paragraph(body, gap))
                })),
        );
    let surface = gpui_base::Toast::new(key)
        .transition_status(status)
        .debug_selector(move || "native-toast".into())
        .group(GROUP)
        .relative()
        .w_full()
        .top(shift)
        .opacity(opacity);
    if leaving {
        return Some(surface.child(Inert(frame.into_any_element())));
    }
    Some(
        surface
            .occlude()
            .child(frame)
            .child(
                div()
                    .absolute()
                    .top_1()
                    .inset_e(rems(0.25), cx)
                    .invisible()
                    .group_hover(GROUP, |s| s.visible())
                    .child(close),
            )
            .on_aux_click(move |event, _, cx| {
                if event.is_middle_click() {
                    dismiss(cx);
                }
            }),
    )
}
