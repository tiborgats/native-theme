//! `Message` (0.8.3 spec, the gpui part, G17): a message inline in a page,
//! drawn from `message.container`, `message.label` and `message.icon` of its
//! kind, with the theme's own icon of that kind in its own colours.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_component::StyledExt as _;
use gpui_component::alert::Alert;
use native_theme::icons::IconRole;
use native_theme::{ButtonVariant, Corners, IconStated, PartStyle, ResolvedTheme, StatusKind};

use super::button::bands_inside;
use super::named_icon::{ByName, Named, icon_size, named_icon};
use super::{Button, ButtonIcon, LabelFont, PartFrame, ThemeSource};
use crate::{Mapped, Unmapped};

/// The padding a message's theme leaves unstated, top, right, bottom, left:
/// that of gpui-component's `Alert` at its default size (`alert.rs`,
/// `RenderOnce for Alert`).
const PADDING: [f32; 4] = [10.0, 16.0, 10.0, 16.0];

/// How high a message is, in heights of its icon, up to which the icon is
/// in its middle; in a higher one it keeps the place it has there
/// (templates/InlineMessage.qml at kirigami v6.33.0, the states of `icon`).
const ICON_CENTRED_TO: f32 = 1.7;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a message paints, from `MessageWidget` at its kind.
struct Look {
    container: PartStyle,
    /// The fill's own corners, where the theme states them.
    fill_corners: Option<Corners>,
    /// The text's distance from the box's edge, the line counted in.
    inside: [f32; 4],
    colour: Hsla,
    font: LabelFont,
    icon: Pixels,
    gap: Pixels,
}

impl Look {
    fn of(r: &ResolvedTheme, kind: StatusKind) -> Mapped<Self> {
        let m = &r.message;
        let container = m.container(kind);
        frame(&container, m.fill_corners.as_ref())?;
        let label = m.label(kind);
        let icon = m.icon(kind);
        let size = icon
            .stated
            .contains(IconStated::SIZE)
            .then(|| super::length(icon.size))
            .flatten()
            .ok_or(Unmapped("message.icon.size"))?;
        let gap = m
            .icon_text_gap
            .and_then(super::length)
            .ok_or(Unmapped("message.icon_text_gap"))?;
        Ok(Self {
            inside: inside(&container, PADDING, "message.container"),
            container,
            fill_corners: m.fill_corners,
            colour: crate::text_color(&label, "message.label.color")?,
            font: LabelFont::of(&label, r.typography.line_height_multiplier, "message.label")?,
            icon: size,
            gap,
        })
    }
}

/// The message's box.
fn frame(container: &PartStyle, fill_corners: Option<&Corners>) -> Mapped<PartFrame> {
    PartFrame::new(container, "message.container")?
        .fill_corners(fill_corners, "message.fill_corners")
}

/// The content's distance from the edge of a box drawn as `part`, top,
/// right, bottom, left: its padding, `own` on a side it leaves unstated,
/// inside its line.
pub(super) fn inside(part: &PartStyle, own: [f32; 4], home: &'static str) -> [f32; 4] {
    let mut sides = [0.0; 4];
    let stated = crate::padding_of(part);
    let bands = bands_inside(part, home);
    for (((side, stated), own), band) in sides.iter_mut().zip(stated).zip(own).zip(bands) {
        *side = (stated.unwrap_or(own) + band.unwrap_or_default()).max(0.0);
    }
    sides
}

/// A message inline in a page, of a status kind: `message.container` of the
/// kind in a [`PartFrame`], the icon of the kind
/// ([`IconRole::for_message`]) at `message.icon`'s size, in its own
/// colours, and the text in `message.label`. An optional title stands above
/// the text in the label's font, semibold as `Alert`'s, and
/// [`Message::on_close`] adds a flat tool button at the end, with the
/// theme's `dialog-close`.
///
/// It is as wide as its place. A text of several lines grows it, with the
/// icon at the top. A screen reader reads it as an alert, as
/// gpui-component's `Alert`, which it is without a native theme and where
/// the theme leaves the message unstated.
pub struct Message {
    id: ElementId,
    kind: StatusKind,
    text: SharedString,
    title: Option<SharedString>,
    on_close: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Message {
    /// A message of `kind` named `id`, saying `text`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, kind: StatusKind, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind,
            text: text.into(),
            title: None,
            on_close: None,
            style: StyleRefinement::default(),
        }
    }

    /// A title above the text.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Adds a close button and what a press of it does; without one the
    /// message has none. Taking the message away is the application's.
    #[must_use]
    pub fn on_close(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    fn fallback(self) -> AnyElement {
        let alert = match self.kind {
            StatusKind::Error => Alert::error(self.id, self.text),
            StatusKind::Warning => Alert::warning(self.id, self.text),
            StatusKind::Success => Alert::success(self.id, self.text),
            _ => Alert::info(self.id, self.text),
        };
        alert
            .when_some(self.title, |alert, title| alert.title(title))
            .when_some(self.on_close, |alert, f| {
                alert.on_close(move |event, window, cx| f(event, window, cx))
            })
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for Message {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Message {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = ThemeSource::of(cx).and_then(|t| t.look(|r| Look::of(r, self.kind)));
        let Some(look) = look else {
            return self.fallback();
        };
        let Ok(frame) = frame(&look.container, look.fill_corners.as_ref()) else {
            return self.fallback();
        };
        let role = IconRole::for_message(self.kind);
        let icon = named_icon(Named::Role(role), look.icon, window, cx).or_else(|| {
            crate::icons::icon_name(role).map(|name| ButtonIcon::from(name).drawn(look.icon))
        });
        let close = self
            .on_close
            .map(|f| close_button(self.id.clone(), f, window, cx));
        let [top, right, bottom, left] = look.inside.map(px);
        let line = |id: &'static str, text: SharedString| {
            div()
                .id(id)
                .debug_selector(move || format!("native-message-{id}"))
                // Drawn as a bare string, which gpui keeps out of the
                // accessibility tree.
                .when(!text.is_empty(), |line| {
                    line.role(Role::Label).aria_value(text.clone())
                })
                .child(text)
        };
        let text = look
            .font
            .text()
            .flex()
            .flex_col()
            .justify_center()
            .flex_1()
            .min_w_0()
            .text_start(cx)
            .text_color(look.colour)
            .children(self.title.map(|title| line("title", title).font_semibold()))
            .child(line("text", self.text));
        let id = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || format!("{id}"))
            .role(Role::Alert)
            .w_full()
            .child(
                frame
                    .flex_row_dir(cx)
                    .gap(look.gap)
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .children(icon.map(|icon| {
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .self_stretch()
                            .max_h(px(f32::from(look.icon) * ICON_CENTRED_TO))
                            .text_color(look.colour)
                            .child(icon)
                    }))
                    .child(text)
                    .children(
                        close.map(|close| div().flex().flex_none().items_center().child(close)),
                    ),
            )
            .refine_style(&self.style)
            .into_any_element()
    }
}

/// The message's close button: a flat button with `dialog-close`
/// (kde-more.md K191).
fn close_button(id: ElementId, f: ClickHandler, window: &mut Window, cx: &mut App) -> Button {
    let size = icon_size(true, window, cx);
    flat_tool((id, "close").into(), "dialog-close", size, window, cx)
        .accessibility_label("Close")
        .on_click(move |event, window, cx| f(event, window, cx))
}

/// A flat button that takes something away, its icon the file the icon
/// theme calls `file`, else the theme's `IconRole::WindowClose`, at `size`.
/// It is a Tab stop, as Kirigami's tool buttons are and a tool bar's is not
/// (kde-more.md K140), and no wider than its icon and padding: the least
/// width is for a button with a text (breezestyle.cpp
/// `pushButtonSizeFromContents` at breeze v6.8.4).
pub(super) fn flat_tool(
    id: ElementId,
    file: &'static str,
    size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let icon = named_icon(Named::File(ByName(file)), size, window, cx)
        .or_else(|| named_icon(Named::Role(IconRole::WindowClose), size, window, cx));
    let icon = match icon {
        Some(icon) => ButtonIcon::from(icon),
        None => ButtonIcon::from(gpui_component::IconName::WindowClose),
    };
    Button::new(id)
        .variant(ButtonVariant::Flat)
        .icon(icon)
        .icon_sized(size)
        .min_w(px(0.))
}
