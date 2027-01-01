//! `Message` (0.8.3 spec, the gpui part, G17): a message inline in a page,
//! drawn from `message.container`, `message.label` and `message.icon` of its
//! kind, with the theme's own icon of that kind in its own colours.

use std::rc::Rc;

use gpui::{
    AlignItems, AnyElement, App, Bounds, ClickEvent, Display, Element, ElementId, FlexDirection,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Style, StyleRefinement, Styled, Window, div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_component::StyledExt as _;
use gpui_component::alert::Alert;
use native_theme::icons::IconRole;
use native_theme::{
    ButtonVariant, Color, Corners, IconStated, PartStyle, ResolvedTheme, StatusKind, TitleAlign,
};

use super::button::{KIT_XSMALL, roomless};
use super::frame::padding_inside;
use super::named_icon::{
    ByName, Named, SymbolOf, icon_size, named_icon, named_icon_in, on_a_button, one_colour,
};
use super::{Button, ButtonIcon, LabelFont, PartFrame, ThemeSource};
use crate::icons::OwnColours;
use crate::{Mapped, Unmapped};

/// The padding a message's theme leaves unstated, top, right, bottom, left:
/// that of gpui-component's `Alert` at its default size (`alert.rs`,
/// `RenderOnce for Alert`).
const PADDING: [f32; 4] = [10.0, 16.0, 10.0, 16.0];

/// Beside a text taller than `message.icon_centred_up_to`, the icon's
/// distance below the content's top: Kirigami's `InlineMessage`'s, at every
/// text height from 38 to 484 (kde-more.md K758); read where the theme
/// states that height, whose rule it is.
const PAST_CENTRED: f32 = 4.0;

/// Where the theme leaves `message.icon_centred_up_to` unstated, the icon's
/// distance below the content's top: gpui-component's `Alert`'s (`alert.rs`,
/// `RenderOnce for Alert`, `mt(px(5.))`), at every text height.
const KIT_ICON_DOWN: f32 = 5.0;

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
    /// How the icon, in its own colours, is drawn.
    own: OwnColours,
    /// The one colour it is drawn in, where the theme states that.
    icon_colour: Option<Color>,
    /// The size of `message.symbol`, the picture laid on the icon, how it is
    /// drawn and its one colour; `None` where the theme states no size.
    symbol: Option<(Pixels, OwnColours, Option<Color>)>,
    gap: Pixels,
    /// `message.icon_centred_up_to`.
    centred_up_to: Option<f32>,
    /// `message.label_align`.
    align: Option<TitleAlign>,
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
        let symbol = m.symbol(kind);
        let symbol = symbol
            .stated
            .contains(IconStated::SIZE)
            .then(|| super::length(symbol.size).ok_or(Unmapped("message.symbol.size")))
            .transpose()?
            .map(|size| (size, OwnColours::of(&symbol), one_colour(&symbol)));
        let gap = m
            .icon_text_gap
            .and_then(super::length)
            .ok_or(Unmapped("message.icon_text_gap"))?;
        Ok(Self {
            inside: padding_inside(&container, PADDING, "message.container"),
            container,
            fill_corners: m.fill_corners,
            colour: crate::text_color(&label, "message.label.color")?,
            font: LabelFont::of(&label, r.typography.line_height_multiplier, "message.label")?,
            icon: size,
            own: OwnColours::of(&icon),
            icon_colour: one_colour(&icon),
            symbol,
            gap,
            centred_up_to: m.icon_centred_up_to,
            align: m.label_align,
        })
    }
}

/// The message's box.
fn frame(container: &PartStyle, fill_corners: Option<&Corners>) -> Mapped<PartFrame> {
    PartFrame::new(container, "message.container")?
        .fill_corners(fill_corners, "message.fill_corners")
}

/// A message inline in a page, of a status kind: `message.container` of the
/// kind in a [`PartFrame`], the icon of the kind
/// ([`IconRole::for_message`]) at `message.icon`'s size, in its own
/// colours, and the text in `message.label`. An optional title stands above
/// the text in the label's font, semibold as `Alert`'s, and
/// [`Message::on_close`] adds a flat tool button at the end, with the
/// theme's `dialog-close`. Title and text stand where `message.label_align`
/// says between the icon and that button, at the start where the theme
/// states none.
///
/// It is as wide as its place. A text of several lines grows it; the icon
/// is centred beside a text up to `message.icon_centred_up_to` high and
/// near the top beside a taller one, and near the top beside every text
/// where the theme leaves that unstated (kde-more.md K757, K758). A screen reader reads it as an alert, as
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
        let drawn = (look.own, look.icon_colour);
        let icon = match named_icon_in(Named::Role(role), look.icon, drawn, window, cx) {
            Some(icon) => {
                let symbol = look.symbol.and_then(|(size, own, colour)| {
                    let symbol = Named::Symbol(SymbolOf(self.kind));
                    named_icon_in(symbol, size, (own, colour), window, cx)
                });
                Some(laid_on(icon, symbol))
            }
            None => crate::icons::icon_name(role)
                .map(|name| ButtonIcon::from(name).drawn_as(look.icon, look.own, false)),
        };
        let icon_colour = look.icon_colour.map_or(look.colour, crate::hsla);
        let close = self
            .on_close
            .map(|f| close_button(self.id.clone(), f, window, cx));
        let [top, right, bottom, left] = look.inside.map(px);
        let line_gap = look.font.line_gap;
        let line = |id: &'static str, text: SharedString| {
            div()
                .id(id)
                .debug_selector(move || format!("native-message-{id}"))
                // Drawn as a bare string, which gpui keeps out of the
                // accessibility tree.
                .when(!text.is_empty(), |line| {
                    line.role(Role::Label).aria_value(text.clone())
                })
                .child(super::paragraph::paragraph(text, line_gap))
        };
        let text = look
            .font
            .text()
            .debug_selector(|| "native-message-texts".into())
            .flex()
            .flex_col()
            .justify_center()
            .flex_1()
            .min_w_0()
            .map(|texts| match look.align {
                Some(TitleAlign::Center) => texts.text_center(),
                Some(TitleAlign::End) => texts.text_end(cx),
                _ => texts.text_start(cx),
            })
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
                        IconPlace {
                            icon: div()
                                .flex_none()
                                .debug_selector(|| "native-message-icon".into())
                                .text_color(icon_colour)
                                .child(icon)
                                .into_any_element(),
                            centred_up_to: look.centred_up_to,
                        }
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

/// `icon` with `symbol` laid on it, its middle on the icon's.
pub(super) fn laid_on(icon: AnyElement, symbol: Option<AnyElement>) -> AnyElement {
    let Some(symbol) = symbol else {
        return icon;
    };
    div()
        .relative()
        .child(icon)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(symbol),
        )
        .into_any_element()
}

/// The message's icon in the content's row, as high as the row. Where the
/// theme states `message.icon_centred_up_to`, the icon is centred in the
/// row while the row, rounded up to a whole logical pixel, is at most that
/// high, an odd spare's half pixel down, and [`PAST_CENTRED`] below its top
/// in a higher row (kde-more.md K757, K758: the text's height is the row's
/// where it is taller than the icon and the close button). Where the theme
/// leaves it unstated, [`KIT_ICON_DOWN`] below the row's top, as
/// gpui-component's `Alert`.
struct IconPlace {
    icon: AnyElement,
    centred_up_to: Option<f32>,
}

impl IconPlace {
    /// The icon's distance below the top of a row `row` high, the icon
    /// `high`.
    fn down(&self, row: f32, high: f32) -> f32 {
        match self.centred_up_to {
            Some(up_to) if row.ceil() <= up_to => ((row - high) / 2.0).ceil().max(0.0),
            Some(_) => PAST_CENTRED,
            None => KIT_ICON_DOWN,
        }
    }
}

impl Element for IconPlace {
    type RequestLayoutState = LayoutId;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let icon = self.icon.request_layout(window, cx);
        let style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: Some(AlignItems::FlexStart),
            align_self: Some(AlignItems::Stretch),
            flex_shrink: 0.0,
            ..Style::default()
        };
        (window.request_layout(style, [icon], cx), icon)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        icon: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let high = f32::from(window.layout_bounds(*icon).size.height);
        let down = self.down(f32::from(bounds.size.height), high);
        window.with_element_offset(point(px(0.0), px(down)), |window| {
            self.icon.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.icon.paint(window, cx);
    }
}

/// The message's close button: a flat button with `dialog-close`
/// (kde-more.md K191), as large as gpui-component's `Alert`'s
/// ([`KIT_XSMALL`]) where the theme states no room for a toolbar's button.
fn close_button(id: ElementId, f: ClickHandler, window: &mut Window, cx: &mut App) -> Button {
    let kit = ThemeSource::of(cx)
        .filter(|ThemeSource::Next(r)| roomless(r))
        .map(|_| KIT_XSMALL.map(|size| size.to_pixels(window.rem_size())));
    let size = kit.map_or_else(|| icon_size(true, window, cx), |[_, icon]| icon);
    let button = flat_tool((id, "close").into(), "dialog-close", size, window, cx);
    let button = match kit {
        // The push button's least height is not its.
        Some([side, _]) => button.square(side).min_h(px(0.)),
        None => button,
    };
    button
        .accessibility_label("Close")
        .on_click(move |event, window, cx| f(event, window, cx))
}

/// A flat button that takes something away, its icon the file the icon
/// theme calls `file`, else the theme's `IconRole::WindowClose`, at `size`.
/// It is a Tab stop, as Kirigami's tool buttons are and a tool bar's is not
/// (kde-more.md K140), and no wider than its icon and padding: the least
/// width is for a button with a text (K262; an icon alone not measured).
pub(super) fn flat_tool(
    id: ElementId,
    file: &'static str,
    size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let own = on_a_button(ButtonVariant::Flat.into(), false, cx);
    let icon = named_icon(Named::File(ByName(file)), size, own, window, cx)
        .or_else(|| named_icon(Named::Role(IconRole::WindowClose), size, own, window, cx));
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
