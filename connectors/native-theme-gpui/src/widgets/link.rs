//! `Link`: a text that opens an address or runs an action, lettered and
//! underlined as `link.label(state)` states at rest, hovered, pressed and
//! disabled, on gpui-base's `Link`, which brings the focus, the role and the
//! activation and draws nothing.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, prelude::FluentBuilder as _, px,
};
use gpui_component::StyledExt as _;
use native_theme::{DecorationKind, TextStated, WidgetState};

use super::{
    LabelFont, OwnTrigger, RingHomes, ThemeSource, at_opacity, focus_seen, item_opacity, keys,
};
use crate::{Mapped, Unmapped};

/// The underline's thickness where the theme states none: gpui-component's
/// own link underlines at 1 px (`src/link.rs`, `RenderOnce for Link`,
/// `text_decoration_1`).
pub const LINK_UNDERLINE_THICKNESS: Pixels = px(1.);

/// A link's text in one state, from `link.label(state)`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct LinkText {
    /// `link.label(state).color`.
    pub color: Hsla,
    /// The underline's thickness: 0 where `decoration.kind` is none, its
    /// stated thickness, else [`LINK_UNDERLINE_THICKNESS`].
    pub underline: Pixels,
    /// The underline's colour, `decoration.color`; `None` where it is the
    /// text's.
    pub underline_color: Option<Hsla>,
}

/// What a link paints, from `LinkWidget`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LinkLook {
    /// At rest, `link.label(NONE)`.
    pub rest: LinkText,
    /// Under the pointer, `link.label(HOVER)`.
    pub hovered: LinkText,
    /// Pressed, `link.label(PRESSED)`.
    pub pressed: LinkText,
    /// Disabled, `link.label(DISABLED)`.
    pub disabled: LinkText,
    /// `link.container(NONE).fill`.
    pub fill: Hsla,
    font: LabelFont,
}

impl LinkLook {
    /// The look of a link of a 0.8.0 theme.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where `link.label(NONE)` leaves its decoration, family,
    /// size, weight or slant unstated, a state's label its colour, a state's
    /// decoration is a line other than an underline, or
    /// `link.container(NONE)` states no fill.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        let l = &r.link;
        let label = l.label(WidgetState::NONE);
        if !label.stated.contains(TextStated::DECORATION) {
            return Err(Unmapped("link.label(NONE).decoration"));
        }
        let text = |state: WidgetState, colour: &'static str, line: &'static str| {
            let t = super::dim::Dim::of(r).label(state, |s| l.label(s));
            let underline = match t.decoration.kind {
                DecorationKind::Underline => {
                    t.decoration.thickness.map_or(LINK_UNDERLINE_THICKNESS, px)
                }
                DecorationKind::None => px(0.),
                _ => return Err(Unmapped(line)),
            };
            Ok(LinkText {
                color: crate::text_color(&t, colour)?,
                underline,
                underline_color: t.decoration.color.map(crate::hsla),
            })
        };
        Ok(Self {
            rest: text(
                WidgetState::NONE,
                "link.label(NONE).color",
                "link.label(NONE).decoration",
            )?,
            hovered: text(
                WidgetState::HOVER,
                "link.label(HOVER).color",
                "link.label(HOVER).decoration",
            )?,
            pressed: text(
                WidgetState::PRESSED,
                "link.label(PRESSED).color",
                "link.label(PRESSED).decoration",
            )?,
            disabled: text(
                WidgetState::DISABLED,
                "link.label(DISABLED).color",
                "link.label(DISABLED).decoration",
            )?,
            fill: crate::fill(&l.container(WidgetState::NONE), "link.container(NONE).fill")?,
            font: LabelFont::of(
                &label,
                r.typography.line_height_multiplier,
                "link.label(NONE)",
            )?,
        })
    }
}

/// `style` lettered as `text` states.
fn letter(style: &mut StyleRefinement, text: &LinkText) {
    style.text.color = Some(text.color);
    style.text.underline = Some(gpui::UnderlineStyle {
        thickness: text.underline,
        color: text.underline_color,
        wavy: false,
    });
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A link, lettered as [`LinkLook`] states, a Tab stop that Enter and a
/// click activate, ringed by the theme's focus ring while focused (its own,
/// `link.container`'s, where stated, else the global one), as the check box
/// is. With an address (`href`) an activation opens it, as gpui-component's
/// own link does (`App::open_url`).
///
/// Without a native theme, or with a look the theme does not give, it
/// renders gpui-component's `Link`.
pub struct Link {
    id: ElementId,
    href: Option<SharedString>,
    on_click: Option<OnClick>,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Link {
    /// A link named `id`, which keys its focus.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            href: None,
            on_click: None,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The address an activation opens.
    #[must_use]
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// What an activation runs, after the address is opened.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// A disabled link is no Tab stop, ignores activation and is lettered
    /// as `link.label(DISABLED)` states; where that is the resting colour,
    /// `colors.disabled_opacity` fades the link and what it holds, and where
    /// that is 1 and the theme states no disabled link, its label takes
    /// `colors.disabled_text`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn fallback(self) -> AnyElement {
        let mut link = gpui_component::link::Link::new(self.id)
            .disabled(self.disabled)
            .children(self.children)
            .refine_style(&self.style);
        if let Some(href) = self.href {
            link = link.href(href);
        }
        if let Some(on_click) = self.on_click {
            link = link.on_click(on_click);
        }
        link.into_any_element()
    }
}

impl Styled for Link {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Link {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        keys::claim(cx);
        let Some(look) = ThemeSource::of(cx).and_then(|source| source.look(LinkLook::of)) else {
            return self.fallback();
        };
        // gpui-base's `Link` keeps its focus handle as keyed state under
        // its id, inside the id its own element pushes (gpui `view.rs`,
        // `request_layout_component`; gpui-fast `fast/retained.rs`,
        // `request_view_layout_inner`: a view with no entity pushes its type's
        // name), and gives it to no one (gpui-base `src/link.rs`,
        // `Link::focus_handle`). This reads the same state: the base link is
        // the element this returns, with nothing that pushes an id between.
        let base = ElementId::Name(SharedString::new_static(std::any::type_name::<
            gpui_base::Link,
        >()));
        let handle = window
            .with_id(base, |window| {
                window.use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            })
            .read(cx)
            .clone();
        let focused = !self.disabled && handle.is_focused(window);
        let seen = focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        let ring = seen.and_then(|by_key| {
            ThemeSource::of(cx)?.ring(
                by_key,
                OwnTrigger::KeyboardOnly,
                |r, state| r.link.container(state),
                RingHomes::LINK,
            )
        });
        let ring = super::ring_fade::RingFade::of((self.id.clone(), "focus-ring"), window, cx)
            .drawn(ring, window, cx);
        // Enter follows a focused link in a dialog where the theme states
        // `button.interaction` (`QAbstractButton`), and in Kirigami's dialog
        // (`dialog.interaction` `KirigamiDialog`, kde-more.md K989).
        let qt = super::button::qbutton(cx)
            || ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                r.dialog.interaction == Some(native_theme::DialogInteraction::KirigamiDialog)
            });
        let Self {
            id,
            href,
            on_click,
            disabled,
            children,
            style,
        } = self;
        let mut link = gpui_base::Link::new(id)
            .disabled(disabled)
            .when(!disabled && qt, |link| link.key_context(keys::LINK));
        if let Some(href) = href {
            link = link.href(href).open_with(|url, _, _, cx| cx.open_url(url));
        }
        if let Some(on_click) = on_click {
            link = link.on_activate(on_click);
        }
        let font = {
            let mut text = look.font.text();
            text.style().clone()
        };
        let (hovered, pressed) = (look.hovered, look.pressed);
        let mut link = link
            .refine_style(&font)
            .bg(look.fill)
            .when(!disabled, |link| {
                link.hover(move |mut s| {
                    letter(&mut s, &hovered);
                    s
                })
                .active(move |mut s| {
                    letter(&mut s, &pressed);
                    s
                })
                .cursor_pointer()
            })
            .children(children);
        letter(
            link.style(),
            if disabled { &look.disabled } else { &look.rest },
        );
        let faded = ThemeSource::of(cx)
            .filter(|_| disabled)
            .and_then(|ThemeSource::Next(r)| {
                item_opacity(r, WidgetState::DISABLED, |s| r.link.label(s))
            });
        let link = at_opacity(link, faded).refine_style(&style);
        match ring {
            Some(ring) => ring.draw(link, window).into_any_element(),
            None => link.into_any_element(),
        }
    }
}
