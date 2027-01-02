//! `Button`: a push button, a toggle button that stays down while checked,
//! and a toolbar's button, its body drawn as `button.body` (or
//! `toolbar.button`) states it in each state, on gpui-base's headless
//! `Button`, which brings the activation, the focus and the role and draws
//! nothing.

mod pens;
mod variant;

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement as _,
    IntoElement, KeyDownEvent, KeyUpEvent, KeyboardButton, KeyboardClickEvent, ParentElement,
    Pixels, Rems, RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, accesskit, div, prelude::FluentBuilder as _, px, rems,
};
use gpui_component::{Disableable as _, IconName, Selectable as _, Sizable as _, StyledExt as _};
use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};
use native_theme::icons::{IconData, IconSet};
use native_theme::{
    ButtonKind, ButtonQuery, ButtonVariant, IconStated, PartStated, PartStyle, ResolvedTheme,
    TextStated, WidgetState,
};

use super::dim::Dim;
use super::frame::Fading;
use super::own_icon::OwnIcon;
use super::{
    FrameParts, LabelFont, OwnTrigger, Part, PartBounds, PartFrame, RingHomes, ThemeSource,
    focus_seen, keys, menu::ButtonMenu,
};
use crate::icons::OwnColours;
use crate::{Mapped, text_color};
use variant::{Kit, pointed_fill, pointed_label};

/// A button's icon where `button.icon(state).size` states none:
/// gpui-component's medium icon, 1 rem (`icon.rs`, `RenderOnce for Icon`,
/// `Size::Medium => size_4`).
pub const BUTTON_ICON_SIZE: Rems = rems(1.);

/// A picture's side in gpui-component's own widget, [`BUTTON_ICON_SIZE`] at
/// gpui's 16 px rem.
const UPSTREAM_ICON: Pixels = px(16.);

/// A button's height where `button.body(state).min_size` states none and
/// no top or bottom padding is stated: gpui-component's medium button's,
/// 2 rem (`button/button.rs`, `RenderOnce for Button`, `Size::Medium =>
/// h_8`), the side of its icon-only button too (`size_8`).
pub const BUTTON_HEIGHT: Rems = rems(2.);

/// A labelled button's side padding where `button.body(state).padding`
/// states none: gpui-component's medium button's, 0.625 rem
/// (`button/button.rs`, `RenderOnce for Button`, `px_2p5`).
pub const BUTTON_PADDING_X: Rems = rems(0.625);

/// The whole of a loading button: gpui-component fades a loading button to
/// 0.8 (`button/button.rs`, `RenderOnce for Button`, `loading &&
/// !disabled`), a state the theme has no look for (0.8.0 spec §10, rule 0a).
pub const LOADING_OPACITY: f32 = 0.8;

/// The group the label's and the icon's colours follow the button's
/// pointer state by.
pub(super) const GROUP: &str = "native-button";

/// What a button shows before its label: a named icon, drawn as the theme's
/// icons draw it (`WidgetIcons::icon`), a mask in
/// `button.icon(state)`'s colour or, where the theme draws the name in
/// several colours or in one that is not the text's (Breeze's red trash
/// can), in its own, the second but on a fill of the widget's own (a primary
/// or destructive button's, a badge's), where it takes the label's;
/// gpui-component's `Icon`, sized and tinted the same way; a picture of the
/// application's ([`IconData`]), in its own colours; or any element, in a
/// square of the icon's size, taken as a picture in its own colours.
/// What keeps its own follows the part's icon too: its opacity, its greys
/// under `Grayscale` (kde-breeze's disabled control), lightened under
/// `Lightened` (kde-breeze's hovered or pressed tool button); an element,
/// which cannot be drawn anew, its opacity alone. Give an icon of one colour
/// as gpui-component's `Icon`, a picture as [`IconData`].
pub struct ButtonIcon {
    source: IconSource,
}

/// Where a [`ButtonIcon`] comes from.
enum IconSource {
    Named(IconName),
    Icon(Box<gpui_component::Icon>),
    Data(IconData),
    Element(AnyElement),
}

impl From<IconData> for ButtonIcon {
    fn from(data: IconData) -> Self {
        Self {
            source: IconSource::Data(data),
        }
    }
}

impl From<IconName> for ButtonIcon {
    fn from(name: IconName) -> Self {
        Self {
            source: IconSource::Named(name),
        }
    }
}

impl From<gpui_component::Icon> for ButtonIcon {
    fn from(icon: gpui_component::Icon) -> Self {
        Self {
            source: IconSource::Icon(Box::new(icon)),
        }
    }
}

impl From<AnyElement> for ButtonIcon {
    fn from(element: AnyElement) -> Self {
        Self {
            source: IconSource::Element(element),
        }
    }
}

impl ButtonIcon {
    /// The icon at `size` on a fill of its parent's own or in the one colour
    /// its parent names for it ([`OwnColours::on_fill`]).
    pub(super) fn drawn(self, size: Pixels) -> AnyElement {
        let own = OwnColours {
            on_fill: true,
            ..OwnColours::default()
        };
        self.drawn_as(size, own, false)
    }

    /// The icon at `size`, what keeps colours of its own drawn as `own`
    /// says, and on a selected row (`selected`) in the selection's colours
    /// where the theme colours it. One of a single colour takes its
    /// parent's.
    pub(super) fn drawn_as(self, size: Pixels, own: OwnColours, selected: bool) -> AnyElement {
        match self.source {
            IconSource::Named(name) => crate::icons::WidgetIcons::icon(name, size)
                .selected(selected)
                .own_colours(own)
                .into_any_element(),
            IconSource::Icon(icon) => icon.with_size(size).flex_shrink_0().into_any_element(),
            IconSource::Data(data) => OwnIcon {
                data,
                size,
                colours: own,
            }
            .into_any_element(),
            IconSource::Element(element) => div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(size)
                .when_some(own.opacity, |icon, opacity| icon.opacity(opacity))
                .child(element)
                .into_any_element(),
        }
    }

    /// The icon as gpui-component's button takes it, or the element its
    /// button shows as a child.
    pub(super) fn upstream(self) -> Result<gpui_component::Icon, AnyElement> {
        match self.source {
            IconSource::Named(name) => Ok(gpui_component::Icon::new(name)),
            IconSource::Icon(icon) => Ok(*icon),
            IconSource::Data(data) => Err(OwnIcon {
                data,
                size: UPSTREAM_ICON,
                colours: OwnColours::default(),
            }
            .into_any_element()),
            IconSource::Element(element) => Err(element),
        }
    }
}

/// The colours of a label or an icon at rest, under the pointer and
/// pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ButtonColors {
    /// At rest.
    pub rest: Hsla,
    /// Under the pointer.
    pub hovered: Hsla,
    /// Pressed.
    pub pressed: Hsla,
}

/// What a button paints in one state, from `ButtonWidget` (or the
/// toolbar's button, `ToolbarWidget`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ButtonLook {
    /// `button.body` at the state, and with HOVER and PRESSED added.
    pub body: FrameParts,
    /// `button.label(state).color`, with HOVER and PRESSED added.
    pub label: ButtonColors,
    /// `button.icon(state).color`, with HOVER and PRESSED added; where the
    /// icon states none, the label's; at the icon's opacity where stated.
    pub icon: ButtonColors,
    /// `button.icon(state).size`; `None` where unstated, for
    /// [`BUTTON_ICON_SIZE`].
    pub icon_size: Option<Pixels>,
    /// `button.icon_text_gap`.
    pub gap: Pixels,
    /// `button.disabled_opacity`, which [`Button`] fades each part of a
    /// disabled one by whose colour here is the enabled or the resting one;
    /// `None` where unstated: gpui-component dims a disabled button by its
    /// colours alone.
    pub disabled_opacity: Option<f32>,
    font: LabelFont,
    /// How an icon in its own colours is drawn at the state, hovered, pressed.
    own: [OwnColours; 3],
}

/// The homes of a button's parts.
struct Homes {
    body: &'static str,
    label: &'static str,
}

impl ButtonLook {
    /// The look of a button of the 0.8.0 theme `r` at `query`; a toolbar's
    /// button (`toolbar`) reads `toolbar.button`, `toolbar.button_label` and
    /// `toolbar.button_icon` at the query's state, and the gap and the
    /// disabled opacity from `button`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped), naming the home, where the label leaves
    /// its colour unstated at the query's state, with HOVER or with PRESSED
    /// added, or its family, size, weight or slant unstated at the query's
    /// state, or where the body states in one of those three states what a
    /// [`PartFrame`] cannot draw. [`Button`] renders gpui-component's own in
    /// its place then.
    pub fn of(r: &ResolvedTheme, query: ButtonQuery, toolbar: bool) -> Mapped<Self> {
        let kind = Kind::of(r, query.variant.variant, toolbar);
        Self::dimmed(r, query, kind, Dim::default())
    }

    /// [`ButtonLook::of`], a disabled button's parts dimmed by `dim`.
    fn dimmed(r: &ResolvedTheme, query: ButtonQuery, kind: Kind, dim: Dim) -> Mapped<Self> {
        let homes = if kind.toolbar {
            Homes {
                body: "toolbar.button",
                label: "toolbar.button_label",
            }
        } else {
            Homes {
                body: "button.body",
                label: "button.label",
            }
        };
        let body = FrameParts::of(query.state, |s| {
            dim.part(s, |s| body_at(r, query.state(s), kind))
        });
        PartFrame::answering("look", &body, homes.body)?;
        // The label and the icon stand on the body, and fade with it as one.
        let on_body = |state| on_body(dim, r, query.state(state), kind);
        let text = |s| label_at(r, query.state(s), kind);
        let label = |extra| {
            let state = query.state | extra;
            on_body(state).text_beside(state, text, |s| label_at(r, s.into(), kind))
        };
        let label_colors = ButtonColors {
            rest: text_color(&label(WidgetState::NONE), homes.label)?,
            hovered: text_color(&label(WidgetState::HOVER), homes.label)?,
            pressed: text_color(&label(WidgetState::PRESSED), homes.label)?,
        };
        let stated_icon = |s| icon_at(r, query.state(s), kind);
        let icon = |x| on_body(query.state | x).icon_beside(query.state | x, stated_icon, text);
        let icon_colour = |extra, label: Hsla| {
            let icon = icon(extra);
            if icon.stated.contains(IconStated::COLOR) {
                crate::icon_color(&icon)
            } else {
                crate::at_icon_opacity(&icon, label)
            }
        };
        let rest_icon = icon(WidgetState::NONE);
        let icon_size = (rest_icon.stated.contains(IconStated::SIZE)
            && rest_icon.size.is_finite()
            && rest_icon.size > 0.0)
            .then(|| px(rest_icon.size));
        let font = LabelFont::of(
            &label(WidgetState::NONE),
            r.typography.line_height_multiplier,
            homes.label,
        )?;
        let on_fill = on_its_own_fill(r, query, kind);
        Ok(Self {
            body,
            label: label_colors,
            icon: ButtonColors {
                rest: icon_colour(WidgetState::NONE, label_colors.rest),
                hovered: icon_colour(WidgetState::HOVER, label_colors.hovered),
                pressed: icon_colour(WidgetState::PRESSED, label_colors.pressed),
            },
            icon_size,
            gap: px(r.button.icon_text_gap),
            disabled_opacity: r
                .button
                .disabled_opacity
                .filter(|opacity| opacity.is_finite()),
            font,
            own: POINTED.map(|extra| OwnColours {
                on_fill,
                ..dim.own_colours(query.state | extra, stated_icon)
            }),
        })
    }
}

/// Whether the variant at `query` has a fill of its own, the theme's rule's
/// or gpui-component's, as a primary and a destructive button have: one that
/// can be seen and is not the standard button's. A toolbar's button and a
/// flat one have none, whose fills are their states'.
fn on_its_own_fill(r: &ResolvedTheme, query: ButtonQuery, kind: Kind) -> bool {
    let ButtonKind { variant, shape } = query.variant;
    if kind.toolbar || matches!(variant, ButtonVariant::Standard | ButtonVariant::Flat) {
        return false;
    }
    let own = body_at(r, query, kind);
    let standard = ButtonKind {
        variant: ButtonVariant::Standard,
        shape,
    };
    let plain = Kind { kit: None, ..kind };
    let seen = match crate::fill_of(&own, "button.body") {
        Ok(fill) => fill.is_some_and(|fill| fill.a > 0.0),
        Err(_) => true,
    };
    seen && own.fill != body_at(r, query.variant(standard), plain).fill
}

/// The body the theme gives at `query`: `toolbar.button` at its state for a
/// toolbar's button, else `button.body`.
fn stated_body_at(r: &ResolvedTheme, query: ButtonQuery, toolbar: bool) -> PartStyle {
    if toolbar {
        r.toolbar.button(query.state)
    } else {
        r.button.body(query)
    }
}

/// The label at `query`, as [`body_at`].
fn label_at(r: &ResolvedTheme, query: ButtonQuery, kind: Kind) -> native_theme::TextStyle {
    if kind.toolbar {
        let mut text = r.toolbar.button_label(query.state);
        let hovered = r.toolbar.button_label(WidgetState::HOVER);
        if !hovered.from_state.contains(TextStated::COLOR)
            && let Some(colour) = pointed_label(r, query)
        {
            text.color = colour;
            text.stated |= TextStated::COLOR;
        }
        return text;
    }
    let mut text = r.button.label(query);
    if let Some(kit) = &kind.kit {
        kit.label(r, query, &mut text);
    }
    text
}

/// The icon at `query`, as [`body_at`].
fn icon_at(r: &ResolvedTheme, query: ButtonQuery, kind: Kind) -> native_theme::IconStyle {
    if kind.toolbar {
        let mut icon = r.toolbar.button_icon(query.state);
        let hovered = r.toolbar.button_icon(WidgetState::HOVER);
        if !hovered.from_state.contains(IconStated::COLOR) && pointed_label(r, query).is_some() {
            icon.stated = icon.stated.difference(IconStated::COLOR);
        }
        return icon;
    }
    let mut icon = r.button.icon(query);
    if let Some(kit) = &kind.kit {
        kit.icon(&mut icon);
    }
    icon
}

/// What a button's parts are read of.
#[derive(Clone, Copy, Debug)]
struct Kind {
    /// The toolbar's, `toolbar.*`, not `button.*`.
    toolbar: bool,
    /// One that shows a text, whose line in a toolbar is
    /// `toolbar.text_button_stroke` where `toolbar.button` states none.
    titled: bool,
    /// One of a dialog's button row, `dialog.button` over `button.body`.
    dialog: bool,
    /// gpui-component's colours, of a variant the theme has no rule for.
    kit: Option<Kit>,
}

impl Kind {
    /// Of a button of `variant` under `r`, a toolbar's where `toolbar`.
    fn of(r: &ResolvedTheme, variant: ButtonVariant, toolbar: bool) -> Self {
        let kit = if toolbar { None } else { Kit::of(r, variant) };
        Self {
            toolbar,
            titled: false,
            dialog: false,
            kit,
        }
    }
}

/// The body at `query` as it is drawn, the theme's ([`stated_body_at`]) with
/// what stands where it states none: a toolbar's button has the push
/// button's padding and corners, `button.body(NONE)`'s, side by side, and
/// where it shows a text `toolbar.text_button_stroke`'s line; one
/// that is on, in a look no rule fills for `CHECKED`, has gpui-component's
/// own selected fill ([`crate::mapping::selected_fill`]), under the pointer
/// and pressed too, as a selected Button answers neither there
/// (gpui-component 1.1.0 `button/button.rs`, `RenderOnce for Button`); one
/// of a variant the theme has no rule for is in gpui-component's colours; a
/// primary one and a toolbar's answer the pointer as gpui-component's where
/// no rule does ([`pointed_fill`]). What `dialog.button` states replaces all
/// of it on a button of a dialog's row, in every state.
fn body_at(r: &ResolvedTheme, query: ButtonQuery, kind: Kind) -> PartStyle {
    let Kind {
        toolbar,
        titled,
        dialog,
        kit,
    } = kind;
    let mut part = stated_body_at(r, query, toolbar);
    if let Some(kit) = kit {
        kit.body(r, query, &mut part);
    }
    if toolbar {
        padded_and_rounded_as(&mut part, &r.button.body(WidgetState::NONE));
        if titled
            && !part.stated.contains(PartStated::STROKE)
            && let Some(line) = &r.toolbar.text_button_stroke
        {
            part.stroke = line.clone();
            part.stated |= PartStated::STROKE;
        }
    }
    let variant = query.variant.variant;
    let flat = toolbar || variant == ButtonVariant::Flat;
    if query.state.contains(WidgetState::CHECKED)
        && !query.state.contains(WidgetState::DISABLED)
        && (flat || variant == ButtonVariant::Standard)
        && !stated_body_at(r, query.state(WidgetState::CHECKED), toolbar)
            .from_state
            .contains(PartStated::FILL)
        && let Some(fill) = crate::mapping::selected_fill(r, flat)
    {
        part.fill = fill;
        part.stated |= PartStated::FILL;
        part.from_state |= PartStated::FILL;
    }
    let stated = |state| stated_body_at(r, query.state(state), toolbar);
    if let Some(fill) = pointed_fill(r, query, toolbar, stated) {
        part.fill = fill;
        part.stated |= PartStated::FILL;
        part.from_state |= PartStated::FILL;
    }
    if dialog && !toolbar {
        part = super::laid_over::part(part, &r.dialog.button);
    }
    part
}

/// `dim` for what stands on the button's body at `query`, over the window's
/// background.
fn on_body(dim: Dim, r: &ResolvedTheme, query: ButtonQuery, kind: Kind) -> Dim {
    dim.on(query.state, r.colors.window.background, |s| {
        body_at(r, query.state(s), kind)
    })
}

/// Gives `part` each padding side and the corners of `under` that `under`
/// states and `part` does not.
fn padded_and_rounded_as(part: &mut PartStyle, under: &PartStyle) {
    let lacks = |part: &PartStyle, bit| under.stated.contains(bit) && !part.stated.contains(bit);
    if lacks(part, PartStated::PADDING_TOP) {
        part.padding.top = under.padding.top;
        part.stated |= PartStated::PADDING_TOP;
    }
    if lacks(part, PartStated::PADDING_RIGHT) {
        part.padding.right = under.padding.right;
        part.stated |= PartStated::PADDING_RIGHT;
    }
    if lacks(part, PartStated::PADDING_BOTTOM) {
        part.padding.bottom = under.padding.bottom;
        part.stated |= PartStated::PADDING_BOTTOM;
    }
    if lacks(part, PartStated::PADDING_LEFT) {
        part.padding.left = under.padding.left;
        part.stated |= PartStated::PADDING_LEFT;
    }
    if lacks(part, PartStated::CORNERS) {
        part.corners = under.corners;
        part.stated |= PartStated::CORNERS;
    }
}

/// The states a button's own-colour icon is drawn at
/// ([`ButtonIcon::drawn_in_states`]): its state, under the pointer, pressed.
pub(super) const POINTED: [WidgetState; 3] =
    [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

impl ButtonIcon {
    /// The text colour the icon is drawn in where its part's icon, `icon`,
    /// is painted in `drawn`. An element is a picture `own`'s opacity dims
    /// whole, so where there is one what it draws in that text colour takes
    /// it before any dimming: `icon`'s stated colour without its opacity,
    /// else `label`, the part's label's while enabled, each as `dim`, the
    /// part's ([`Dim::on`]), draws it inside that opacity.
    pub(super) fn ink(
        &self,
        (own, dim): (OwnColours, Dim),
        drawn: Hsla,
        icon: &native_theme::IconStyle,
        label: Hsla,
    ) -> Hsla {
        match self.source {
            IconSource::Element(_) => picture_ink((own, dim), drawn, icon, label),
            _ => drawn,
        }
    }

    /// The icon at `size`, what keeps colours of its own drawn as `own` says
    /// at rest, under the pointer and pressed: where those differ, a drawing
    /// for each, the one of the button's state shown (its group's hover and
    /// press), as KDE lightens a hovered or pressed tool button's icon
    /// (kde-more.md K268); pressed where `held`, at rest where `still`. An
    /// element the connector cannot draw anew is drawn at rest.
    pub(super) fn drawn_in_states(
        self,
        size: Pixels,
        [rest, hovered, pressed]: [OwnColours; 3],
        held: bool,
        still: bool,
    ) -> AnyElement {
        if held {
            return self.drawn_as(size, pressed, false);
        }
        if still || (hovered == rest && pressed == rest) {
            return self.drawn_as(size, rest, false);
        }
        let draw = |own: OwnColours| match &self.source {
            IconSource::Named(name) => {
                Some(ButtonIcon::from(name.clone()).drawn_as(size, own, false))
            }
            IconSource::Data(data) => {
                Some(ButtonIcon::from(data.clone()).drawn_as(size, own, false))
            }
            IconSource::Icon(_) | IconSource::Element(_) => None,
        };
        let (Some(at_rest), Some(under), Some(down)) = (draw(rest), draw(hovered), draw(pressed))
        else {
            return self.drawn_as(size, rest, false);
        };
        in_states(size, [at_rest, under, down])
    }
}

/// [`ButtonIcon::ink`] of a picture, which `own`'s opacity dims whole.
fn picture_ink(
    (own, dim): (OwnColours, Dim),
    drawn: Hsla,
    icon: &native_theme::IconStyle,
    label: Hsla,
) -> Hsla {
    if own.opacity.is_none() {
        return drawn;
    }
    let mut icon = icon.clone();
    icon.stated = icon.stated.difference(IconStated::OPACITY);
    let ink = if icon.stated.contains(IconStated::COLOR) {
        crate::icon_color(&icon)
    } else {
        crate::at_icon_opacity(&icon, label)
    };
    dim.inside(own.opacity, ink)
}

/// `parts` in a row, `gap` apart, in the middle of `element` inside its
/// padding (top, right, bottom, left).
fn in_row<E: Styled + ParentElement + IntoElement>(
    element: E,
    parts: [Option<AnyElement>; 2],
    gap: Pixels,
    [top, right, bottom, left]: [Option<gpui::DefiniteLength>; 4],
    cx: &App,
) -> E {
    gpui_base::LogicalStyledExt::flex_row_dir(element, cx)
        .items_center()
        .justify_center()
        .gap(gap)
        .when_some(top, |row, v| row.pt(v))
        .when_some(right, |row, v| row.pr(v))
        .when_some(bottom, |row, v| row.pb(v))
        .when_some(left, |row, v| row.pl(v))
        .children(parts.into_iter().flatten())
}

/// Drawings `size` square of a [`Button`]'s icon at rest, under the pointer
/// and pressed, the one of the button's state shown (its group's hover and
/// press).
pub(super) fn in_states(size: Pixels, [rest, hovered, pressed]: [AnyElement; 3]) -> AnyElement {
    let layer = |id: &'static str, drawing: AnyElement| {
        div()
            .id(id)
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(drawing)
    };
    div()
        .relative()
        .flex_none()
        .size(size)
        .child(
            layer("rest", rest)
                .group_hover(GROUP, |s| s.opacity(0.0))
                .group_active(GROUP, |s| s.opacity(0.0)),
        )
        .child(
            layer("hovered", hovered)
                .opacity(0.0)
                .group_hover(GROUP, |s| s.opacity(1.0))
                .group_active(GROUP, |s| s.opacity(0.0)),
        )
        // Hidden under the pointer too: gpui follows a group's press only in
        // an element it gives a hitbox, which a group's hover style gets and
        // its press style alone does not.
        .child(
            layer("pressed", pressed)
                .opacity(0.0)
                .group_hover(GROUP, |s| s.opacity(0.0))
                .group_active(GROUP, |s| s.opacity(1.0)),
        )
        .into_any_element()
}

/// Where a toolbar's button's room round its box is stated,
/// `toolbar.button`'s margin, top, right, bottom, left: part of the button,
/// as Qt counts a tool button's margin in its size (kde-more.md K149).
const TOOL_MARGIN_HOMES: [&str; 4] = [
    "toolbar.button(NONE).margin.top",
    "toolbar.button(NONE).margin.right",
    "toolbar.button(NONE).margin.bottom",
    "toolbar.button(NONE).margin.left",
];

/// Where a push button's room round its frame is stated, `button.body`'s
/// margin, top, right, bottom, left: Breeze draws the frame 1 inside the
/// box Qt lays (kde-more.md K180, K261, K262).
const BODY_MARGIN_HOMES: [&str; 4] = [
    "button.body(NONE).margin.top",
    "button.body(NONE).margin.right",
    "button.body(NONE).margin.bottom",
    "button.body(NONE).margin.left",
];

/// The room a toolbar's button keeps beside its label `text` shown alone,
/// `count` advances of the space of its font `font` (`style`'s), and the
/// label's own width where it is read as Qt reads it (kde-more.md K258): the
/// label Qt's natural width of the text (K257) and the space the core's
/// `qt_space_advance`, where the theme measures text as Qt does (`qt`,
/// `typography.text_metrics` `QtFontMetrics`) and the system's face of the font is
/// read so (feature `system-fonts`, Linux and FreeBSD); else the label as
/// gpui lays it out and the space gpui's advance of it rounded to a whole
/// pixel, halves up.
fn spaced_label(
    qt: bool,
    style: &native_theme::TextStyle,
    font: &super::LabelFont,
    count: f32,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) -> (f32, Option<f32>) {
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    let (width, space) = {
        let family = std::sync::Arc::<str>::from(font.family.as_ref());
        let face = (&family, style.weight, style.style);
        let size = f32::from(font.size);
        let scale = window.scale_factor();
        if qt {
            (
                super::bounding::natural_width(face, size, text, scale),
                super::bounding::space_advance(face, size),
            )
        } else {
            (None, None)
        }
    };
    #[cfg(not(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    )))]
    let (width, space): (Option<f32>, Option<f32>) = {
        let _ = (qt, style, text);
        (None, None)
    };
    let space = space
        .or_else(|| font.width(" ", window, cx).map(f32::round))
        .unwrap_or_default();
    (count * space, width)
}

/// How deep each side's line of `part`, top, right, bottom, left, lies
/// inside its edge: its whole width, as `StrokeAlign` says only where the
/// fill ends; `None` on a side that draws no line, and on every side where
/// the stroke is one gpui cannot paint (`home`).
pub(super) fn bands_inside(part: &PartStyle, home: &'static str) -> [Option<f32>; 4] {
    let sides = super::stroke_sides_of(part, home).unwrap_or_default();
    sides.map(|side| side.map(|(_, width)| width.max(0.0)))
}

/// The logical height `r` states for a [`Button`] of the standard variant
/// at rest showing an icon `icon` high alone, a toolbar's where `toolbar`,
/// its margin counted unless `bare`: its margin, its padding inside its line
/// and the icon, at least its least height, the sum of the parts as the
/// theme states them, before gpui lays each on a device pixel. `None` where
/// it states neither a least height nor a padding above or below (the
/// button is then gpui-component's height), or a margin it cannot take.
pub(super) fn icon_button_height(
    r: &ResolvedTheme,
    toolbar: bool,
    bare: bool,
    icon: f32,
) -> Option<f32> {
    let query = ButtonQuery::default();
    let plain = Kind {
        toolbar,
        titled: false,
        dialog: false,
        kit: None,
    };
    let rest = body_at(r, query, plain);
    let [margin_top, _, margin_bottom, _] = match (toolbar, bare) {
        (true, false) => crate::mapping::margin_of(&rest, TOOL_MARGIN_HOMES).ok()?,
        (true, true) => [0.0; 4],
        (false, _) => crate::mapping::margin_of(&rest, BODY_MARGIN_HOMES).ok()?,
    };
    let home = if toolbar {
        "toolbar.button"
    } else {
        "button.body"
    };
    let [band_top, _, band_bottom, _] = bands_inside(&rest, home);
    let [top, _, bottom, _] = crate::padding_of(&rest);
    if rest.min_size[1].is_none() && top.is_none() && bottom.is_none() {
        return None;
    }
    let inside = |padding: Option<f32>, band: Option<f32>| match (padding, band) {
        (Some(padding), Some(band)) => padding + band,
        (padding, _) => padding.unwrap_or_default(),
    };
    let content = inside(top, band_top) + icon + inside(bottom, band_bottom);
    Some(margin_top + content.max(rest.min_size[1].unwrap_or_default()) + margin_bottom)
}

/// The side of gpui-component's `xsmall` button with an icon alone, an
/// `Alert`'s and a notification's close button (`button/button.rs`,
/// `RenderOnce for Button`: `size_5`), and its icon's (`icon.rs`,
/// `RenderOnce for Icon`: `size_3`).
pub(super) const KIT_XSMALL: [Rems; 2] = [rems(1.25), rems(0.75)];

/// Whether `r` states no room for a toolbar's button: no padding, no least
/// size. It then has the push button's paddings ([`Button::toolbar`]), wide
/// for the close buttons and a calendar's arrows, which take
/// gpui-component's sizes instead ([`Button::square`]).
pub(super) fn roomless(r: &ResolvedTheme) -> bool {
    let part = r.toolbar.button(WidgetState::NONE);
    let stated = crate::padding_of(&part).into_iter().chain(part.min_size);
    stated.flatten().next().is_none()
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A button whose body, label and icon are `ButtonWidget`'s in each state,
/// a variant's own where the theme states one (`ButtonQuery`), on
/// gpui-base's headless `Button`: a click, Enter and Space press it, and a
/// disabled or loading one is inert. While Space is held it is drawn
/// pressed and it acts at the release; Escape while held lifts it without
/// acting, as does the focus leaving (`QAbstractButton`); where the theme
/// states `button.interaction` `GtkButton`, Enter and Space act at their
/// press instead (gnome-rows.md GN-89.26); under `WinUiButton` both hold it
/// down and act at their release, any other key between the two lifting it;
/// under `NsButton` a press of the pointer gives it no focus. Where
/// `button.takes_tab` is false it is no Tab stop. A toggled button is drawn in the
/// CHECKED state and still answers the pointer, hovered and pressed over its
/// checked look, and tells a screen reader its toggled state. A toolbar's
/// button reads `toolbar.button*`, one showing its label alone keeping
/// `toolbar.button_label_spaces` advances of the space beside it (K258), and, where the theme says a toolbar's
/// button takes no focus (`toolbar.button_focus`), is no Tab stop and
/// takes no focus at a press; where it says the Tab key alone gives it, it
/// is a Tab stop and takes none at a press. While it has the focus it draws the theme's
/// focus ring (`button.body(FOCUSED).focus`, else `focus_ring`), from the
/// focus's start until it moves, for a focus that followed a key only where
/// the theme says keyboard only. A loading button shows the theme's spinner
/// in the icon's place, at rest and inert, faded to [`LOADING_OPACITY`] as
/// gpui-component's. Its tooltip is the theme-drawn [`super::Tooltip`],
/// shown as [`super::hosted_tooltip`] says, and its text the button's
/// description, or its name where the button has neither a label nor an
/// accessibility label. While it has the focus, its body, label and icon are
/// read with the flag its ring is read at, `FOCUS_VISIBLE` for a focus that
/// followed a key, wherever the ring is shown by the theme's trigger.
///
/// It renders gpui-component's `Button` in its place without a native
/// theme, and wherever [`ButtonLook::of`] gives [`Unmapped`](crate::Unmapped)
/// for its query, which names the home: where the label leaves its colour
/// unstated at rest, under the pointer or pressed, or its family, size,
/// weight or slant unstated, or where the body states in one of those states
/// what a [`PartFrame`] cannot draw.
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<ButtonIcon>,
    variant: ButtonVariant,
    default: bool,
    toggled: Option<bool>,
    toolbar: bool,
    disabled: bool,
    loading: bool,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    tab_stop: bool,
    observer: Option<PartBounds>,
    spinner_icons: Option<(Option<IconSet>, Option<SharedString>)>,
    style: StyleRefinement,
    lettering: Option<(LabelFont, Vec<SharedString>)>,
    icon_size: Option<Pixels>,
    icon_last: bool,
    takes_focus: bool,
    bare: bool,
    off_bar: bool,
    narrows: bool,
    dialog: bool,
    square: Option<Pixels>,
    menu: Option<super::menu::Build>,
    /// Whether it reads its label with mnemonics ([`Button::mnemonics`]).
    mnemonics: bool,
    /// The character its label marked, read before the marks are stripped.
    mark: Option<char>,
    /// Its label as written where it marked a character, for the line
    /// under the mark.
    written: Option<SharedString>,
}

impl Button {
    /// A new button.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            variant: ButtonVariant::Standard,
            default: false,
            toggled: None,
            toolbar: false,
            disabled: false,
            loading: false,
            tooltip: None,
            accessibility_label: None,
            on_click: None,
            tab_stop: true,
            observer: None,
            spinner_icons: None,
            style: StyleRefinement::default(),
            lettering: None,
            icon_size: None,
            icon_last: false,
            takes_focus: false,
            bare: false,
            off_bar: false,
            narrows: false,
            dialog: false,
            square: None,
            menu: None,
            mnemonics: false,
            mark: None,
            written: None,
        }
    }

    /// A toolbar's button laid without `toolbar.button(NONE).margin`, for
    /// one whose place its container states: a sheet's or a toast's close
    /// button.
    pub(super) fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// A button in a tool button's look that stands in no toolbar, a close
    /// button or a calendar's arrow: `toolbar.image_button_width`, read in a
    /// window's toolbar (macos-rows.md MAC-60.59), says nothing of its width.
    pub(super) fn off_bar(mut self) -> Self {
        self.off_bar = true;
        self
    }

    /// A push button that is as wide as it is in itself where its container
    /// leaves it that room, and else as narrow as the container makes it, its
    /// label cut: a dialog's, whose theme states that they share a row
    /// (kde-more.md K1070, no least width then).
    pub(super) fn narrows(mut self, narrows: bool) -> Self {
        self.narrows = narrows;
        self
    }

    /// One of a dialog's button row: what `dialog.button` states is its
    /// body's in every state, in place of `button.body`'s.
    pub(super) fn in_dialog(mut self) -> Self {
        self.dialog = true;
        self
    }

    /// Its frame `side` square round its icon, in place of its paddings.
    pub(super) fn square(mut self, side: Pixels) -> Self {
        self.square = Some(side);
        self
    }

    /// A toolbar's button that is a Tab stop and takes the focus whatever
    /// the theme says of a toolbar's: a dialog's close button (K234).
    pub(super) fn takes_focus(mut self, takes: bool) -> Self {
        self.takes_focus = takes;
        self
    }

    /// Its label in `font`, with room for the widest of `labels`: a date
    /// picker's month and year.
    pub(super) fn lettered(mut self, font: LabelFont, labels: Vec<SharedString>) -> Self {
        self.lettering = Some((font, labels));
        self
    }

    /// Its icon at `size` in place of the one its part states, or of
    /// gpui-component's 1 rem where it states none: a tool button outside a
    /// toolbar, or an icon the application sizes itself, laid in a box of
    /// that size.
    #[must_use]
    pub fn icon_sized(mut self, size: Pixels) -> Self {
        self.icon_size = Some(size);
        self
    }

    /// The icon after the label in place of before it.
    pub(super) fn icon_last(mut self) -> Self {
        self.icon_last = true;
        self
    }

    /// The text on the button.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// An icon before the label, at `button.icon`'s size; any element, so a
    /// many-coloured icon too.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// native-theme's variant: primary, flat, link, …
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Whether it is its dialog's default button (`WidgetState::DEFAULT`).
    #[must_use]
    pub fn default_button(mut self, default: bool) -> Self {
        self.default = default;
        self
    }

    /// A toggle button, down while `on`; in place of gpui-component's
    /// `Toggle`.
    #[must_use]
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    /// A toolbar's button: `toolbar.button*` in place of `button.*`. Where
    /// the theme states it no padding, it has the push button's,
    /// `button.body`'s, with an icon alone too. Where the theme states
    /// `toolbar.image_button_width`, one showing its icon alone is that wide,
    /// the icon in its middle, and wider only where the icon asks for more
    /// inside its line (macos-rows.md MAC-60.59).
    #[must_use]
    pub fn toolbar(mut self) -> Self {
        self.toolbar = true;
        self
    }

    /// Whether it ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether it shows a spinner, at rest and inert.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The tooltip shown while the pointer rests on it.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// The name a screen reader gives it; a button with an icon alone has no
    /// other but its tooltip.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// What a press does.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Reads its label as KDE's Qt reads it: `&x` marks x as its mnemonic
    /// and `&&` is a literal `&` (`native_theme::fonts::qt_mnemonic`), the
    /// label shown with its marks stripped. Where the theme states a
    /// mnemonic mode (`typography.mnemonic_underline`), Alt and its letter
    /// clicks a push button wherever the focus is in its window, the focus
    /// staying where it was; push buttons, other controls and menu titles
    /// sharing the letter take their turns in the order they were made, the
    /// controls before the titles, wrapping, a push button's turn giving it
    /// the focus (kde-more.md K616, K621, K622, K644, K647 to K652, K660,
    /// K661, K675, K679; `native_theme::fonts::mnemonic_in_window`). A disabled
    /// or loading one neither reacts nor counts. A toolbar's button and one
    /// with a [`menu`](Self::menu) show their label stripped and take no
    /// key: no probe measured them. Without it the label shows as written,
    /// `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.mnemonics = true;
        self
    }

    /// The menu `f` builds, as a [`Menu`](super::Menu), opened under the
    /// button at a press of it, in place of [`on_click`](Self::on_click),
    /// which it then never runs. Where the theme states `menu.interaction`
    /// it opens at a press of Space too, and at Enter's release, as
    /// `QPushButton::setMenu`'s (K1080 a press; K558 its place); elsewhere at
    /// gpui's keyboard click of Enter or Space, as gpui-base's `Popover`
    /// does. The button
    /// stays down while the menu is open, a press on it closes the menu, and
    /// the focus comes back to it. Where gpui-component's button stands in,
    /// a press leaves the focus where it was, and it comes back there. `f`
    /// runs at each opening, so its rows' checks follow the application's
    /// state.
    #[must_use]
    pub fn menu(mut self, f: impl Fn(super::MenuBuilder) -> super::MenuBuilder + 'static) -> Self {
        self.menu = Some(std::rc::Rc::new(f));
        self
    }

    /// Whether it is a Tab stop; it is by default.
    #[must_use]
    pub fn tab_stop(mut self, stop: bool) -> Self {
        self.tab_stop = stop;
        self
    }

    /// The icon set, and for a freedesktop set the icon theme, the loading
    /// button's spinner draws its indicator from, as
    /// [`Spinner::icon_set`](super::Spinner::icon_set) and
    /// [`Spinner::icon_theme`](super::Spinner::icon_theme) take them; the
    /// system's where not given.
    #[must_use]
    pub fn spinner_icons(
        mut self,
        set: impl Into<Option<IconSet>>,
        theme: impl Into<Option<SharedString>>,
    ) -> Self {
        self.spinner_icons = Some((set.into(), theme.into()));
        self
    }

    /// Hands `observer` the bounds of the label and of the frame as a frame
    /// lays them out ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// The query of its state `state`: its variant, CHECKED while toggled
    /// on, DEFAULT as its dialog's default and DISABLED.
    fn query(&self, state: WidgetState) -> ButtonQuery {
        let on = |set: bool, flag: WidgetState| if set { flag } else { WidgetState::NONE };
        ButtonQuery::from(self.variant).state(
            state
                | on(self.toggled == Some(true), WidgetState::CHECKED)
                | on(self.default, WidgetState::DEFAULT)
                | on(self.disabled, WidgetState::DISABLED),
        )
    }

    /// The name and the description a screen reader gives it: its
    /// accessibility label, else its label, with the tooltip as the
    /// description; else the tooltip as its name, as gpui-component's
    /// button names an icon-only button (`button/button.rs`, `RenderOnce for
    /// Button`).
    fn names(&self) -> (Option<SharedString>, Option<SharedString>) {
        match self
            .accessibility_label
            .clone()
            .or_else(|| self.label.clone())
        {
            Some(name) => (Some(name), self.tooltip.clone()),
            None => (self.tooltip.clone(), None),
        }
    }

    /// gpui-base's button with what it tells a screen reader and its focus:
    /// a Tab stop unless `no_focus`, which also leaves the focus where it is
    /// at a press.
    pub(crate) fn base(&self, focus: &gpui::FocusHandle, no_focus: bool) -> gpui_base::Button {
        let (name, description) = self.names();
        gpui_base::Button::new(self.id.clone())
            .track_focus(focus)
            .tab_stop(self.tab_stop && !no_focus)
            .focusable(!no_focus)
            .disabled(self.disabled)
            .when_some(name, |base, name| base.accessibility_label(name))
            .when_some(description, |base, text| base.aria_description(text))
            .when_some(self.toggled, |base, on| {
                base.aria_toggled(if on {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
            })
    }

    /// gpui-component's button of the same parts; a toolbar's, its ghost
    /// button, the one gpui-component's own tool bars are built from. It is
    /// shown selected while its `menu` is open, as a gpui-component's
    /// popover's trigger.
    fn fallback(self, menu: Option<&ButtonMenu>) -> AnyElement {
        use gpui_component::button::{Button as Upstream, ButtonVariants as _};
        let id = self.id.clone();
        // A loading one's spinner stands in its icon's place.
        let last = self.icon_last && self.label.is_some() && !self.loading;
        let button = Upstream::new(self.id)
            .debug_selector({
                let id = id.clone();
                move || format!("{id}")
            })
            .when_some(self.label, |button, label| button.label(label))
            .when_some(self.accessibility_label, |button, label| {
                button.accessibility_label(label)
            })
            .when_some(self.tooltip, |button, text| button.tooltip(text))
            .when_some(self.toggled, |button, on| button.toggled(on).selected(on))
            .disabled(self.disabled)
            .loading(self.loading)
            .tab_stop(self.tab_stop)
            .when(!self.disabled && !self.loading, |button| {
                button.key_context(keys::button(false))
            })
            .map(|button| match menu {
                None => button.when_some(self.on_click, |button, f| {
                    button.on_click(move |event, window, cx| f(event, window, cx))
                }),
                Some(menu) => button
                    .aria_expanded(menu.is_open())
                    .when(menu.is_open(), |button| button.selected(true))
                    .when(!self.disabled && !self.loading, |button| {
                        menu.pressed(button, None).on_click(menu.clicked(None))
                    }),
            });
        let button = match self.variant {
            _ if self.toolbar => button.ghost(),
            ButtonVariant::Primary => button.primary(),
            ButtonVariant::Secondary => button.secondary(),
            ButtonVariant::Destructive => button.danger(),
            ButtonVariant::Outlined => button.outline(),
            ButtonVariant::Flat => button.ghost(),
            ButtonVariant::Link => button.link(),
            _ => button,
        };
        let button = match self.icon.map(ButtonIcon::upstream) {
            // gpui-component's button lays its children after its label.
            Some(Ok(icon)) if last => button.child(
                div()
                    .debug_selector(move || format!("{id}-icon"))
                    .flex_none()
                    .child(icon.with_size(gpui_component::Size::default())),
            ),
            Some(Ok(icon)) => button.icon(icon),
            Some(Err(element)) => button.child(element),
            None => button,
        };
        button.refine_style(&self.style).into_any_element()
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.mnemonics
            && let Some(label) = self.label.take()
        {
            self.mark = super::mnemonic::mark_of(&label);
            self.label = Some(super::mnemonic::shown(&label, true));
            self.written = self.mark.map(|_| label);
        }
        let menu = self
            .menu
            .take()
            .map(|build| ButtonMenu::of((self.id.clone(), "menu").into(), build, window, cx));
        if let Some(menu) = menu.as_ref().filter(|_| self.disabled || self.loading) {
            menu.close_soon(window, cx);
        }
        let button = match self.built(menu.as_ref(), window, cx) {
            Ok(built) => built.into_any_element(),
            Err(fallback) => fallback,
        };
        match menu {
            Some(menu) => menu.under(button),
            None => button,
        }
    }
}

impl Button {
    /// The theme-drawn button as it renders, on gpui-base's, opening `menu`;
    /// gpui-component's own in its place as the error where it draws that
    /// one.
    pub(super) fn built(
        mut self,
        menu: Option<&ButtonMenu>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<gpui_base::Button, AnyElement> {
        keys::claim(cx);
        let toolbar = self.toolbar;
        // A toolbar's are `toolbar.button_focus`'s.
        self.tab_stop &= toolbar || super::interaction::takes_tab(cx);
        let refuses = toolbar && !self.takes_focus;
        // Whether it takes no focus, and whether the Tab key alone gives it.
        let Some([no_focus, by_tab]) = ThemeSource::of(cx).map(|ThemeSource::Next(r)| {
            use native_theme::ToolbarButtonFocus::{Never, Tab};
            [Never, Tab].map(|by| refuses && r.toolbar.button_focus == Some(by))
        }) else {
            return Err(self.fallback(menu));
        };
        let by_tab = by_tab || no_press_focus(cx);
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let (id, enabled) = (
            (self.id.clone(), "mnemonic"),
            !(self.disabled || self.loading),
        );
        if self.mark.is_some() && !toolbar && menu.is_none() {
            let control =
                MnemonicControl::new(self.mark, enabled, true, MnemonicControlKind::Button);
            let (click, own) = (self.on_click.clone(), focus.clone());
            let act: super::mnemonic::Act = Rc::new(move |effect, window, cx| match effect {
                MnemonicEffect::Click => {
                    if let Some(click) = &click {
                        click(&ClickEvent::default(), window, cx);
                    }
                }
                MnemonicEffect::Focus => own.focus(window, cx),
                _ => {}
            });
            super::mnemonic::offer(id, control, Some(&focus), act, window, cx);
        } else if !toolbar {
            super::mnemonic::offer_in_box(id, enabled, &focus, window, cx);
        }
        let open = menu.is_some_and(ButtonMenu::is_open);
        let focused = !no_focus
            && (focus.is_focused(window) || menu.is_some_and(|menu| menu.returns_to(&focus, cx)));
        let seen = focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        let fade = super::ring_fade::RingFade::of((self.id.clone(), "focus-ring"), window, cx);
        let hold =
            window.use_keyed_state((self.id.clone(), "space"), cx, |_, _| SpaceHold::default());
        if !focused && hold.read(cx).held {
            hold.update(cx, |hold, _| hold.held = false);
        }
        let held_now = hold.read(cx).held;
        let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
            return Err(self.fallback(menu));
        };
        // `toolbar.text_button_as_push_button`: a toolbar's button showing a
        // text and no icon is drawn as a push button, `button.body`'s and
        // `button.label`'s look, padding and least size in every state
        // (gnome-black-box.md GN-51); it takes the focus as a toolbar's.
        let toolbar = toolbar
            && !(r.toolbar.text_button_as_push_button == Some(true)
                && self.label.is_some()
                && self.icon.is_none());
        let homes = if toolbar {
            RingHomes::TOOLBAR_BUTTON
        } else {
            RingHomes::BUTTON
        };
        let kind = Kind {
            titled: self.label.is_some(),
            dialog: self.dialog,
            ..Kind::of(r, self.variant, toolbar)
        };
        let resting = self.query(WidgetState::NONE);
        let shown = seen.map_or(WidgetState::NONE, |by_key| {
            super::shown_focus(
                r,
                by_key,
                OwnTrigger::KeyboardOnly,
                |r, s| body_at(r, resting.state(resting.state | s), kind),
                homes,
            )
        });
        let query = self.query(shown);
        let dim = Dim::by(r, r.button.disabled_opacity);
        let Ok(look) = ButtonLook::dimmed(r, query, kind, dim) else {
            return Err(self.fallback(menu));
        };
        let rest = body_at(r, resting, kind);
        // The resting part's margin, of the button's variant and its lasting
        // states, as its padding and least size.
        let margin = match (toolbar, self.bare) {
            (true, false) => crate::mapping::margin_of(&rest, TOOL_MARGIN_HOMES),
            (true, true) => Ok([0.0; 4]),
            (false, _) => crate::mapping::margin_of(&rest, BODY_MARGIN_HOMES),
        };
        let Ok([margin_top, margin_right, margin_bottom, margin_left]) = margin else {
            return Err(self.fallback(menu));
        };
        // `toolbar.button_label_spaces`, a count of 0 or more.
        let spaces = match r.toolbar.button_label_spaces.filter(|_| toolbar) {
            Some(count) if !(count.is_finite() && count >= 0.0) => {
                return Err(self.fallback(menu));
            }
            count => count,
        };
        // `toolbar.image_button_width`, a width of 0 or more, of a toolbar's
        // button showing its icon, or its spinner, alone.
        let image_alone = toolbar
            && !self.off_bar
            && self.label.is_none()
            && self.square.is_none()
            && (self.icon.is_some() || self.loading);
        let image_width = match r.toolbar.image_button_width.filter(|_| image_alone) {
            Some(width) if !(width.is_finite() && width >= 0.0) => {
                return Err(self.fallback(menu));
            }
            width => width,
        };
        let inert = self.disabled || self.loading;
        let (qt, gtk) = (qbutton(cx), gtk_button(cx));
        // The keys that hold it down until their release.
        let holder = Holder::of(true, cx).filter(|_| !inert && menu.is_none());
        // Down while its menu is open (K1080).
        let held = !inert && (open || focused && held_now);
        let home = if toolbar {
            "toolbar.button"
        } else {
            "button.body"
        };
        let shown = if held {
            query.state | WidgetState::PRESSED
        } else {
            query.state
        };
        let part = move |r: &ResolvedTheme, s| dim.part(s, |s| body_at(r, query.state(s), kind));
        let fading = Fading::of(r, shown, part);
        let fading = if inert {
            fading.and_then(Fading::inert).filter(|_| self.disabled)
        } else {
            fading
        };
        let frame = if inert && fading.is_some() {
            PartFrame::answering(
                (self.id.clone(), "body"),
                &FrameParts::inert(query.state, false, |s| part(r, s)),
                home,
            )
        } else if inert {
            PartFrame::new(&look.body.rest, home)
        } else if held {
            PartFrame::answering(
                (self.id.clone(), "body"),
                &FrameParts::held(query.state, |s| body_at(r, query.state(s), kind)),
                home,
            )
        } else {
            PartFrame::answering((self.id.clone(), "body"), &look.body, home)
        };
        let Ok(frame) = frame else {
            return Err(self.fallback(menu));
        };
        // A square one is a circle there (macos-rows.md MAC-57.16).
        let frame = if toolbar {
            frame.circle_in_a_square()
        } else {
            frame
        };
        let frame = frame.fading(fading);
        let at = resting.state;
        let variant = self.variant;
        let ring = seen.and_then(|by_key| {
            ThemeSource::of(cx)?.ring_at(
                by_key,
                OwnTrigger::KeyboardOnly,
                (at, dim),
                move |r, s| body_at(r, ButtonQuery::from(variant).state(s), kind),
                homes,
            )
        });
        let ring = fade.drawn(ring, window, cx);
        let icon_size = self
            .icon_size
            .or(look.icon_size)
            .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(window.rem_size()));
        // A toolbar's button showing its label alone keeps
        // `toolbar.button_label_spaces` advances of the space beside it
        // (kde-more.md K258).
        let spaced = match (&self.label, &self.icon, spaces, &self.lettering) {
            (Some(text), None, Some(count), None) if !self.loading => Some((
                count,
                text.clone(),
                label_at(r, query, kind),
                r.typography.text_metrics == Some(native_theme::TextMetrics::QtFontMetrics),
            )),
            _ => None,
        };
        let spaced = spaced.map(|(count, text, style, qt)| {
            spaced_label(qt, &style, &look.font, count, &text, window, cx)
        });
        // Read again: the measure took `cx` mutably.
        let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
            return Err(self.fallback(menu));
        };
        let labelled = self.label.is_some();
        // The line under the mark where the mark takes its key.
        let written = self
            .written
            .clone()
            .filter(|_| !self.toolbar && menu.is_none());
        // The button's rect, its margin in it, which cuts the line (K708) and
        // places the icon and the label (`pens::Places`).
        let rect = pens::ButtonBox::default();
        let base = self.base(&focus, no_focus);
        let Self {
            id,
            label,
            icon,
            loading,
            disabled,
            tooltip,
            on_click,
            observer,
            spinner_icons,
            style,
            lettering,
            icon_last,
            square,
            narrows,
            ..
        } = self;
        let (font, room) = match lettering {
            Some((font, labels)) => {
                let room = font.room_for(font.weight, labels);
                (font, Some(room))
            }
            None => (look.font.clone(), None),
        };
        // A push button's label of one line, alone or after an icon, and a
        // toolbar's button's after its icon stand where KDE's Qt puts them,
        // in the button's box, its margin in it (kde-more.md K325, K350;
        // not measured: an icon after the label, one from right to left, a
        // spinner, a toolbar's label alone); in the room the application's
        // own padding leaves, gpui centres them.
        let padded = style.padding.left.is_some() || style.padding.right.is_some();
        let content = match (&icon, toolbar) {
            _ if loading || room.is_some() || padded => None,
            (None, false) => Some(pens::Content::Label),
            (None, true) => None,
            (Some(_), toolbar) => (!icon_last && !gpui_base::LayoutDirection::global(cx).is_rtl())
                .then(|| pens::Content::Beside {
                    icon: f32::from(icon_size),
                    gap: f32::from(look.gap),
                    toolbar,
                }),
        };
        let places = label
            .as_ref()
            .filter(|text| {
                !text.contains('\n')
                    && r.typography.text_metrics == Some(native_theme::TextMetrics::QtFontMetrics)
            })
            .zip(content)
            .and_then(|(text, content)| {
                let style = label_at(r, query, kind);
                let scale = window.scale_factor();
                pens::Places::of(content, (&font, &style, text), scale, rect.clone())
            });
        let colours = |colours: ButtonColors, element: gpui::Stateful<gpui::Div>| {
            let rest = if held { colours.pressed } else { colours.rest };
            element.text_color(rest).when(!inert && !held, |element| {
                element
                    .group_hover(GROUP, |s| s.text_color(colours.hovered))
                    .group_active(GROUP, |s| s.text_color(colours.pressed))
            })
        };
        // The enabled label's colour and the icon at `extra`, for a picture.
        let undimmed = |extra: WidgetState, drawn: Hsla| {
            let at = query.state | extra;
            let on = query.state(at.difference(WidgetState::DISABLED));
            let label = crate::text_color_of(&label_at(r, on, kind)).unwrap_or(drawn);
            (icon_at(r, query.state(at), kind), label)
        };
        let icon_colours = match &icon {
            Some(icon) if !loading => {
                let ink = |extra: WidgetState, own: OwnColours, drawn: Hsla| {
                    let (part, label) = undimmed(extra, drawn);
                    let dim = on_body(dim, r, query.state(query.state | extra), kind);
                    icon.ink((own, dim), drawn, &part, label)
                };
                let [rest, hovered, pressed] = look.own;
                ButtonColors {
                    rest: ink(WidgetState::NONE, rest, look.icon.rest),
                    hovered: ink(WidgetState::HOVER, hovered, look.icon.hovered),
                    pressed: ink(WidgetState::PRESSED, pressed, look.icon.pressed),
                }
            }
            _ => look.icon,
        };
        let icon = if loading {
            // In the icon's colour, as gpui-component's; a picture, which
            // the icon's opacity dims whole.
            let [own, ..] = look.own;
            let (part, label) = undimmed(WidgetState::NONE, look.icon.rest);
            let on = (own, on_body(dim, r, query, kind));
            let ink = picture_ink(on, look.icon.rest, &part, label);
            Some(
                super::Spinner::new((id.clone(), "loading"))
                    .with_size(gpui_component::Size::Size(icon_size))
                    .tinted(ink)
                    .when_some(spinner_icons, |spinner, (set, theme)| {
                        spinner.icon_set(set).icon_theme(theme)
                    })
                    .into_any_element(),
            )
            .map(|spinner| match own.opacity {
                Some(opacity) => div()
                    .flex()
                    .flex_none()
                    .opacity(opacity)
                    .child(spinner)
                    .into_any_element(),
                None => spinner,
            })
        } else {
            icon.map(|icon| icon.drawn_in_states(icon_size, look.own, held, inert))
        };
        let icon = icon.map(|icon| {
            colours(
                icon_colours,
                div()
                    .id((id.clone(), "icon"))
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-icon")
                    })
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(icon_size),
            )
            .child(icon)
        });
        let icon = icon.map(|icon| match &places {
            Some(places) => places.icon(icon.into_any_element()),
            None => icon.into_any_element(),
        });
        // A toolbar's button showing its label alone keeps
        // `toolbar.button_label_spaces` advances of the space beside it
        // (kde-more.md K258).
        let even = !toolbar && r.button.even_label_box == Some(true);
        let label = label.map(|label| {
            colours(
                look.label,
                font.text()
                    .when(room.is_some(), |text| text.text_center())
                    // From its pen, whatever the button stands in aligns.
                    .when(places.is_some(), |text| text.text_left())
                    .when_some(spaced, |text, (room, width)| {
                        text.text_center()
                            .px(px(room / 2.0))
                            .when_some(width, |text, width| text.w(px(width + room)))
                    })
                    // As gpui-component underlines a link button, enabled
                    // and not selected (`button/button.rs`, `RenderOnce for
                    // Button`).
                    .when(
                        kind.kit.is_some_and(|kit| kit.link)
                            && !(disabled || query.state.contains(WidgetState::CHECKED)),
                        Styled::text_decoration_1,
                    )
                    .id((id.clone(), "label"))
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-label")
                    })
                    .whitespace_nowrap()
                    .relative(),
            )
            // A push button's box is even where the theme says so (K180);
            // the label's bounds are then its text's, inside that box.
            .child({
                let text_box = observer.clone().filter(|_| even).map(|o| (o, Part::Label));
                let pen = places.as_ref().map(pens::Places::pen);
                match &written {
                    Some(written) => super::mnemonic::lined(
                        written,
                        super::paragraph::laid(label, font.line_gap, even, text_box, pen),
                        super::mnemonic::line_mode(cx),
                        super::mnemonic::LabelOwner::PushButton(rect.clone()),
                    ),
                    _ if even || pen.is_some() => {
                        super::paragraph::laid(label, font.line_gap, even, text_box, pen).0
                    }
                    _ => super::paragraph::paragraph(label, font.line_gap),
                }
            })
            .children(room)
            .children(
                observer
                    .as_ref()
                    .filter(|_| !even)
                    .map(|o| super::part_bounds(Part::Label, o, px(0.))),
            )
        });
        let label = label.map(|label| match &places {
            Some(places) => places.label(label.into_any_element()),
            None => label.into_any_element(),
        });
        // The padding is the space inside the stroke (0.8.0 spec §2), so a
        // side's band is added to it. The band is the resting framed button's
        // (a push button's, or a toolbar button's at rest): a state's own
        // line or a flat look never changes the box (the 0.8.3 spec, S §2,
        // "Sizes and states"; K180).
        let bands = bands_inside(
            &body_at(r, ButtonQuery::default(), Kind { kit: None, ..kind }),
            if toolbar {
                "toolbar.button"
            } else {
                "button.body"
            },
        );
        let inside = |padding: Option<f32>, at: usize| {
            let band = bands.get(at).copied().flatten();
            match (padding, band) {
                (Some(padding), Some(width)) => Some(padding + width),
                (padding, _) => padding,
            }
        };
        let [top, right, bottom, left] = crate::padding_of(&rest);
        // `toolbar.image_button_width` counts no padding beside the icon: the
        // button is at least as wide as the icon inside its line.
        let [right, left] = match image_width {
            Some(_) => [Some(0.0); 2],
            None => [right, left],
        };
        let [top, right, bottom, left] = [
            inside(top, 0),
            inside(right, 1),
            inside(bottom, 2),
            inside(left, 3),
        ]
        .map(|padding| match square {
            Some(_) => Some(0.0),
            None => padding,
        });
        let side = |v: Option<f32>| match v {
            Some(v) => gpui::DefiniteLength::from(px(v)),
            None if labelled => BUTTON_PADDING_X.into(),
            None => px(0.).into(),
        };
        // The frame's width round a spaced label of a known width, where
        // both sides are stated.
        let spaced_width = match (spaced, left, right) {
            (Some((room, Some(width))), Some(left), Some(right)) => {
                Some(width + room + left + right)
            }
            _ => None,
        };
        let parts = if icon_last {
            [label, icon]
        } else {
            [icon, label]
        };
        let padding: [Option<gpui::DefiniteLength>; 4] = [
            top.map(|v| px(v).into()),
            Some(side(right)),
            bottom.map(|v| px(v).into()),
            Some(side(left)),
        ];
        let frame = frame.flex_grow(1.).self_stretch();
        let frame = if narrows {
            // The icon and the label are cut at the frame; the focus ring,
            // the frame's own child, lies outside it.
            let cut = div().flex_grow(1.).self_stretch().min_w_0();
            frame
                .flex()
                .min_w_0()
                .child(in_row(cut, parts, look.gap, padding, cx).overflow_hidden())
        } else {
            in_row(frame, parts, look.gap, padding, cx)
        };
        let frame = frame.children(
            observer
                .as_ref()
                .map(|o| super::part_bounds(Part::Frame, o, px(0.))),
        );
        let frame = match ring {
            Some(ring) => ring.draw(frame, window),
            None => frame,
        };
        let least = rest.min_size[0].filter(|_| labelled || toolbar);
        let least = match (least, image_width) {
            (Some(least), Some(width)) => Some(least.max(width)),
            (least, width) => least.or(width),
        };
        let frame = if narrows {
            div()
                .flex()
                .flex_col()
                .flex_grow(1.)
                .self_stretch()
                .min_w_0()
                .child(frame)
                // The least width, as what it is in itself alone.
                .children(least.map(|w| div().flex_none().h_0().w(px(w))))
                .into_any_element()
        } else {
            frame.into_any_element()
        };
        let height_stated = rest.min_size[1].is_some() || top.is_some() || bottom.is_some();
        let opacity = (loading && !disabled).then_some(LOADING_OPACITY);
        // What Enter and Space do at their press under GNOME's rules.
        let at_key: Option<ClickHandler> = match menu {
            _ if !gtk || inert => None,
            Some(menu) => Some(Rc::new(menu.clicked((!no_focus).then(|| focus.clone())))),
            None => on_click.clone(),
        };
        let clicked_at = rect.clone();
        Ok(base
            .group(GROUP)
            .items_stretch()
            .line_height(gpui::relative(1.))
            .when(!height_stated, |base| base.h(BUTTON_HEIGHT))
            .when(!height_stated && !labelled, |base| {
                base.min_w(BUTTON_HEIGHT)
            })
            // A button's margin is its own room, round its frame: a press
            // there presses it, as Qt counts the margin in the widget's size
            // (kde-more.md K149; a push button's, K180, K262), but for a
            // push button's below its frame under `button.interaction`
            // `QAbstractButton`, which takes neither the pointer nor a press
            // (K1075: a click 1 px outside the drawn frame on the left,
            // right and top presses it, below it none).
            .pt(px(margin_top))
            .pr(px(margin_right))
            .pb(px(margin_bottom))
            .pl(px(margin_left))
            .when(qt && !toolbar && margin_bottom > 0.0, |base| {
                base.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(margin_bottom))
                        .occlude(),
                )
            })
            .when_some(rest.min_size[1], |base, h| {
                base.min_h(px(h + margin_top + margin_bottom))
            })
            // An icon alone takes no least width, as Breeze gives one to a
            // push button with text only; a toolbar's button takes its stated
            // one with an icon alone too (gnome-black-box.md GN-51: an image
            // button 34 x 34), and so `toolbar.image_button_width`.
            .when_some(least.filter(|_| !narrows), |base, w| {
                base.min_w(px(w + margin_left + margin_right))
            })
            .when(narrows, |base| base.min_w_0())
            // A label measured as Qt measures it gives the whole width, which
            // gpui would otherwise lay as the sum of its parts each put on
            // the device pixels.
            .when_some(spaced_width, |base, w| {
                let least = rest.min_size[0].unwrap_or_default();
                base.min_w(px(w.max(least) + margin_left + margin_right))
            })
            .when_some(square, |base, side| {
                let side = f32::from(side);
                base.w(px(side + margin_left + margin_right))
                    .h(px(side + margin_top + margin_bottom))
            })
            .when_some(opacity, |base, opacity| base.opacity(opacity))
            .when_some(tooltip.filter(|_| !open), |base, text| {
                super::tooltip::undescribed(base, text, window, cx)
            })
            .when_some(menu, |base, menu| {
                let base = base.aria_expanded(open);
                if inert {
                    return base;
                }
                let focus = (!no_focus).then(|| focus.clone());
                menu.pressed(base, focus.clone().filter(|_| !by_tab))
                    .on_click(menu.clicked(focus))
            })
            // gpui gives the focus at a press after these listeners, where
            // none of them took the default.
            .when(by_tab, |base| {
                base.on_any_mouse_down(|_, window, _| window.prevent_default())
            })
            .when(!inert, |base| {
                base.key_context(keys::button(qt || gtk || holder.is_some()))
            })
            .when_some(at_key, |base, click| {
                acts_at_press(base, &focus, move |button, window, cx| {
                    let bounds = clicked_at.get().unwrap_or_default();
                    let event = ClickEvent::Keyboard(KeyboardClickEvent { button, bounds });
                    click(&event, window, cx);
                })
            })
            .when_some(holder, |base, holder| key_held(base, holder, &hold, &focus))
            .when_some(on_click.filter(|_| !inert && menu.is_none()), |base, f| {
                base.on_click(move |event, window, cx| {
                    if keys::enter_pressed_in_kirigami(event, window) {
                        return;
                    }
                    if let ClickEvent::Keyboard(key) = event
                        && holder.is_some_and(|holder| {
                            holder.takes(match key.button {
                                KeyboardButton::Space => "space",
                                KeyboardButton::Enter => "enter",
                            })
                        })
                    {
                        let armed = hold.read(cx).armed;
                        hold.update(cx, |hold, _| hold.armed = false);
                        if !armed {
                            return;
                        }
                    }
                    f(event, window, cx)
                })
            })
            .debug_selector({
                let id = id.clone();
                move || format!("{id}")
            })
            // Before the frame, whose label and icon read it as they are laid.
            .when(written.is_some() || places.is_some() || gtk, |base| {
                base.child(
                    gpui::canvas(move |bounds, _, _| rect.set(Some(bounds)), |_, (), _, _| {})
                        .absolute()
                        .inset_0(),
                )
            })
            .child(frame)
            .refine_style(&style))
    }
}

/// A press of a key on a focused button that is held down by it
/// ([`Holder`]): down while the key is held, acting at its release; what
/// lifts it does so without acting, and so does the focus leaving, which
/// gpui's keyboard click already refuses (`ClickEvent::Keyboard` needs the
/// press and the release under one focus).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SpaceHold {
    /// The key is held: the button is drawn pressed.
    held: bool,
    /// A press of the key began and was not lifted: its release acts.
    armed: bool,
}

/// Whose keys hold a button-like control down ([`SpaceHold`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    /// `QAbstractButton`'s: Space (kde-more.md K177: Space presses it; K166:
    /// a check box drawn down while Space is held; K1059, K1060, K1071),
    /// lifted by Escape, which goes no further.
    Qt,
    /// WinUI 3's: Space, and Enter where `enter`, a push button's and a
    /// toggle button's, lifted by the press of any other key (native-theme
    /// `ButtonInteraction::WinUiButton`).
    WinUi {
        /// Whether Enter holds it too.
        enter: bool,
    },
}

impl Holder {
    /// What holds a control down under the installed theme's
    /// `button.interaction`, `enter` whether Enter presses it in WinUI;
    /// `None` where no key does.
    pub(super) fn of(enter: bool, cx: &App) -> Option<Self> {
        use super::interaction::Toolkit;
        match Toolkit::installed(cx, Toolkit::button)? {
            Toolkit::Qt => Some(Self::Qt),
            Toolkit::WinUi => Some(Self::WinUi { enter }),
            Toolkit::Gtk | Toolkit::AppKit => None,
        }
    }

    /// Whether the key named `key` holds the control down.
    fn takes(self, key: &str) -> bool {
        key == "space" || key == "enter" && self == Self::WinUi { enter: true }
    }

    /// Whether the press of `key`, which does not hold the control down,
    /// lifts it.
    fn lifted_by(self, key: &str) -> bool {
        self != Self::Qt || key == "escape"
    }
}

/// Whether the installed theme states Qt's buttons (`button.interaction`
/// `QAbstractButton`, kde-more.md K177, K166, K234): a button-like control
/// held down by Space and acting at its release ([`SpaceHold`]), a check
/// box, a radio, a switch and a segment leaving Enter to the dialog
/// (`super::checkbox::space_only`), and a push button or a link pressed by
/// Enter in a dialog. Where it states GNOME's, [`gtk_button`], WinUI's,
/// [`winui_button`], AppKit's, [`no_press_focus`]; where it
/// states none, gpui's own: the click at the
/// release of Enter or Space with no pressed look from a key (gpui 0.3.0
/// `elements/div.rs`), gpui-base's `Checkbox`, `Radio`, `Switch` and
/// `Toggle` acting on both keys, and a dialog's Enter its focused control's.
pub(super) fn qbutton(cx: &App) -> bool {
    use super::interaction::Toolkit;
    Toolkit::installed(cx, Toolkit::button) == Some(Toolkit::Qt)
}

/// Whether the installed theme states GNOME's buttons (`button.interaction`
/// `GtkButton`): Enter and Space act at their press ([`acts_at_press`]), and
/// a press of the pointer gives a check box and a radio the focus too, a
/// switch none (gnome-rows.md GN-89.25, GN-89.26).
pub(super) fn gtk_button(cx: &App) -> bool {
    use super::interaction::Toolkit;
    Toolkit::installed(cx, Toolkit::button) == Some(Toolkit::Gtk)
}

/// Whether the installed theme states WinUI 3's buttons
/// (`button.interaction` `WinUiButton`): held down by Space, a push and a
/// toggle button by Enter too ([`Holder::WinUi`]), a check box, a radio and a
/// switch leaving Enter alone (`super::checkbox::space_only`), and a left
/// press giving any of them the focus.
pub(super) fn winui_button(cx: &App) -> bool {
    use super::interaction::Toolkit;
    Toolkit::installed(cx, Toolkit::button) == Some(Toolkit::WinUi)
}

/// Whether the installed theme states AppKit's buttons (`button.interaction`
/// `NsButton`), to which a press of the pointer gives no focus (macos-rows.md
/// F2F-2.1). Which keys work a focused one is not measured: gpui's own.
pub(super) fn no_press_focus(cx: &App) -> bool {
    use super::interaction::Toolkit;
    Toolkit::installed(cx, Toolkit::button) == Some(Toolkit::AppKit)
}

/// `row`, a control whose click gpui fires at the release of Enter or Space,
/// acting at the key's press in its place, as GTK's do (gnome-rows.md
/// GN-89.26): the press is used up before gpui hears it, so that its release
/// clicks nothing, and a repeat of the held key acts no more. Only while
/// `focus`, the control's own handle, has the focus: a key on a control
/// inside it is that control's.
pub(super) fn acts_at_press<E: gpui::InteractiveElement>(
    row: E,
    focus: &FocusHandle,
    act: impl Fn(KeyboardButton, &mut Window, &mut App) + 'static,
) -> E {
    let own = focus.clone();
    row.capture_key_down(move |event: &KeyDownEvent, window, cx| {
        let stroke = &event.keystroke;
        let button = match stroke.key.as_str() {
            "enter" => KeyboardButton::Enter,
            "space" => KeyboardButton::Space,
            _ => return,
        };
        if stroke.modifiers.modified() || !own.is_focused(window) {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
        if !event.is_held {
            act(button, window, cx);
        }
    })
}

/// The key's hold of the control keyed `id` and whether it is drawn
/// pressed: held while it has the focus (`focused`) and takes the key
/// (`live`); a hold the focus left is let go ([`SpaceHold`]).
pub(super) fn space_hold(
    id: impl Into<ElementId>,
    focused: bool,
    live: bool,
    window: &mut Window,
    cx: &mut App,
) -> (gpui::Entity<SpaceHold>, bool) {
    let hold = window.use_keyed_state(id, cx, |_, _| SpaceHold::default());
    if !focused && hold.read(cx).held {
        hold.update(cx, |hold, _| *hold = SpaceHold::default());
    }
    let held = focused && live && hold.read(cx).held;
    (hold, held)
}

/// `row`, a control whose click gpui fires at the release of Enter or Space,
/// held down by `holder`'s keys as [`key_held`] holds a button; a release
/// whose press was lifted, or that no press of the key on it began, has its
/// default prevented in the capture phase, so no click follows (gpui
/// `elements/div.rs`, `Interactivity::paint`, clicks only where the
/// event's default is not prevented). Only while `focus`, the control's own
/// handle, has the focus: a key on a button inside it is that button's.
pub(super) fn held_row<E: gpui::InteractiveElement>(
    row: E,
    holder: Holder,
    hold: &gpui::Entity<SpaceHold>,
    focus: &FocusHandle,
) -> E {
    let gate = hold.clone();
    let own = focus.clone();
    key_held(row, holder, hold, focus).capture_key_up(move |event: &KeyUpEvent, window, cx| {
        let stroke = &event.keystroke;
        if holder.takes(&stroke.key) && !stroke.modifiers.modified() && own.is_focused(window) {
            let armed = gate.read(cx).armed;
            gate.update(cx, |hold, _| hold.armed = false);
            if !armed {
                window.prevent_default();
            }
        }
    })
}

/// `base` held down by `holder`'s keys and lifted by their release or by the
/// key that lifts it ([`SpaceHold`]) while `focus`, its own handle, has the
/// focus. A modifier key pressed alone is no `KeyDownEvent` in gpui, so it
/// lifts nothing.
fn key_held<E: gpui::InteractiveElement>(
    base: E,
    holder: Holder,
    hold: &gpui::Entity<SpaceHold>,
    focus: &FocusHandle,
) -> E {
    let (down, up) = (hold.clone(), hold.clone());
    let own = focus.clone();
    base.on_key_down(move |event: &KeyDownEvent, window, cx| {
        let key = &event.keystroke;
        let plain = !key.modifiers.modified();
        // A key held down repeats its press; the first alone counts
        // (kde-more.md K177: down at the key's press, not auto-repeated).
        if event.is_held || !own.is_focused(window) || !plain && holder == Holder::Qt {
            return;
        }
        let held = down.read(cx).held;
        if plain && holder.takes(&key.key) && (!held || holder == Holder::Qt) {
            down.update(cx, |hold, _| {
                hold.held = true;
                hold.armed = true;
            });
            window.refresh();
        } else if held && holder.lifted_by(&key.key) {
            down.update(cx, |hold, _| *hold = SpaceHold::default());
            window.refresh();
            if holder == Holder::Qt {
                cx.stop_propagation();
            }
        }
    })
    .on_key_up(move |event: &KeyUpEvent, window, cx| {
        if holder.takes(&event.keystroke.key) && up.read(cx).held {
            up.update(cx, |hold, _| hold.held = false);
            window.refresh();
        }
    })
}
