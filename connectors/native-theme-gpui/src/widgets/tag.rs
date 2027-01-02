//! `Tag` (0.8.3 spec, the gpui part, G17): a small labelled box that
//! answers the pointer, may be checked and may be removed, drawn from
//! `tag.container` and `tag.label`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, accesskit, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use gpui_component::{IconName, Sizable as _, StyledExt as _};
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use super::button::{Holder, held_row, no_press_focus, space_hold};
use super::frame::padding_inside;
use super::message::flat_tool;
use super::{
    BUTTON_ICON_SIZE, FrameParts, LabelFont, OwnTrigger, PartFrame, RingHomes, ThemeSource,
    focus_seen,
};
use crate::Mapped;

/// The padding a tag's theme leaves unstated, top, right, bottom, left:
/// that of gpui-component's `Tag` at its default size, `py_1` and `px_2p5`
/// (`tag.rs`, `RenderOnce for Tag`), at the window's rem.
const PADDING: [gpui::Rems; 4] = [
    gpui::rems(0.25),
    gpui::rems(0.625),
    gpui::rems(0.25),
    gpui::rems(0.625),
];

/// The space before the remove button of gpui-component's `Tag` where the
/// theme leaves `tag.remove_gap` unstated: the `gap_1` between the label and
/// the icon of its `Button` at the size of that button
/// (`button/button.rs`, `RenderOnce for Button`).
const REMOVE_GAP: gpui::Rems = gpui::rems(0.25);

/// The share of the letters' colour the remove button of gpui-component's
/// `Tag` is filled with under the pointer and pressed: the first two steps
/// of gpui-component's own tinted buttons (`theme/schema.rs`, the fallbacks
/// of `button_danger` and `button_danger_hover`). Its ghost button's fill is
/// made for the window's colour and can be the tag's almost to the shade.
const REMOVE_TINTS: [f32; 2] = [0.2, 0.3];

/// The group the label takes its hovered and pressed colours from.
const GROUP: &str = "native-tag";

/// The homes of `tag.container`'s own focus indicator.
const RING: RingHomes = RingHomes {
    kind: "tag.container(FOCUSED).focus.kind",
    stroke: "tag.container(FOCUSED).focus.stroke.color",
    inner_stroke: "tag.container(FOCUSED).focus.inner_stroke.color",
    corners: "tag.container(FOCUSED).focus.corners",
    offset: "tag.container(FOCUSED).focus.offset",
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a tag paints at a state, from `TagWidget`.
struct Look {
    parts: FrameParts,
    /// The box at rest, whose sizes hold in every state.
    rest: PartStyle,
    /// The text's colour at the state, hovered and pressed.
    colours: [Hsla; 3],
    font: LabelFont,
    /// `icons.sizes.small`, the remove button's icon's.
    icon: Option<Pixels>,
    /// `tag.remove_gap`, after the text's box, which gpui lays at the text's
    /// advance rounded up to a whole pixel, the text centred in it.
    remove_gap: Option<Pixels>,
}

impl Look {
    /// The look at `state`; `held` while a key holds the tag down.
    fn of(r: &ResolvedTheme, state: WidgetState, held: bool) -> Mapped<Self> {
        let part = |s: WidgetState| r.tag.container(s);
        let parts = if held {
            FrameParts::held(state, part)
        } else {
            FrameParts::pointed(state, part)
        };
        PartFrame::answering("look", &parts, "tag.container")?;
        let colour = |s: WidgetState| crate::text_color(&r.tag.label(state | s), "tag.label.color");
        let pressed = colour(if held {
            WidgetState::PRESSED
        } else {
            WidgetState::HOVER | WidgetState::PRESSED
        })?;
        Ok(Self {
            parts,
            rest: part(WidgetState::NONE),
            colours: if held {
                [pressed; 3]
            } else {
                [
                    colour(WidgetState::NONE)?,
                    colour(WidgetState::HOVER)?,
                    pressed,
                ]
            },
            // A token may state its colour alone; its font is the body's.
            font: LabelFont::of(
                &r.typography
                    .over_body(Some(&r.tag.label(WidgetState::NONE))),
                r.typography.line_height_multiplier,
                "tag.label",
            )?,
            icon: r.icons.sizes.small.and_then(super::length),
            remove_gap: r.tag.remove_gap.map(px),
        })
    }
}

/// A tag, as a filter's chip: `tag.container` at rest, hovered and pressed
/// in a [`PartFrame`], at CHECKED while [`selected`](Self::selected), with
/// its text in `tag.label`. Pressed wins over checked, and checked over
/// hovered, as the theme's rules say.
///
/// On gpui-base's `Button`: with an [`on_click`](Self::on_click) it is a Tab
/// stop that a click, Enter and Space press; where the theme states Qt's or
/// WinUI's `button.interaction` Space holds it down and acts at its release,
/// WinUI's Enter too. Where `button.takes_tab` is false it is no Tab stop,
/// and under `NsButton` a press gives it no focus. With [`on_remove`](Self::on_remove) it ends in a flat
/// button that takes it away, which presses nothing but itself,
/// `tag.remove_gap` after the text's box (kde-breeze: 4, K756), the tag's
/// end padding where the theme leaves it unstated. Its size is
/// the resting tag's in every state; where its place is narrower than its
/// text, the text ends in an ellipsis. Without an `on_click` a screen reader
/// is told its text, not a button.
///
/// gpui-component's `Tag` answers no pointer; `geometry::tag` gives it this
/// one's resting look. Without a native theme, and where the theme leaves
/// the tag unstated, this is gpui-component's `Tag`, in its primary look
/// while selected, its remove button `tag.remove_gap` after its text, else
/// the gap of gpui-component's small button between a label and an icon.
pub struct Tag {
    id: ElementId,
    label: SharedString,
    selected: Option<bool>,
    on_click: Option<ClickHandler>,
    on_remove: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Tag {
    /// A tag named `id`, saying `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: None,
            on_click: None,
            on_remove: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether it is checked; a screen reader is told either way.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// What a press does.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Adds a remove button and what a press of it does.
    #[must_use]
    pub fn on_remove(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }

    fn fallback(self, theme: Option<ThemeSource<'_>>, cx: &App) -> AnyElement {
        use gpui_component::ActiveTheme as _;
        use gpui_component::button::{
            Button as Upstream, ButtonCustomVariant, ButtonVariants as _,
        };
        let gap = theme.and_then(|ThemeSource::Next(r)| r.tag.remove_gap);
        let gap = gap.map_or(gpui::DefiniteLength::from(REMOVE_GAP), |gap| px(gap).into());
        let (tag, ink) = if self.selected == Some(true) {
            (
                gpui_component::tag::Tag::primary(),
                cx.theme().primary_foreground,
            )
        } else {
            (
                gpui_component::tag::Tag::secondary(),
                cx.theme().secondary_foreground,
            )
        };
        let [hovered, pressed] = REMOVE_TINTS.map(|share| ink.opacity(share));
        let remove = ButtonCustomVariant::new(cx)
            .foreground(ink)
            .hover(hovered)
            .active(pressed);
        let id = self.id.clone();
        let tag = tag
            .refine_style(&self.style)
            .child(self.label.clone())
            .when_some(self.on_remove, |tag, f| {
                let button = Upstream::new((id, "remove"))
                    .custom(remove)
                    .xsmall()
                    .icon(IconName::Close)
                    .accessibility_label("Remove")
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        f(event, window, cx);
                    });
                // In a box of no height, centred on the text's line, so the
                // tag is as high as one without it.
                let button = div().h_0().flex().flex_none().items_center().child(button);
                tag.child(button.ml(gap))
            });
        match self.on_click {
            None => tag.into_any_element(),
            Some(f) => gpui_base::Button::new(self.id)
                .accessibility_label(self.label)
                .when_some(self.selected, |button, on| button.aria_toggled(toggled(on)))
                .on_click(move |event, window, cx| f(event, window, cx))
                .child(tag)
                .into_any_element(),
        }
    }
}

/// What a screen reader is told of a tag that is `on` or off.
fn toggled(on: bool) -> accesskit::Toggled {
    if on {
        accesskit::Toggled::True
    } else {
        accesskit::Toggled::False
    }
}

impl Styled for Tag {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Tag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let pressable = self.on_click.is_some();
        let focused = pressable && focus.is_focused(window);
        let seen = focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        let fade = super::ring_fade::RingFade::of((self.id.clone(), "focus-ring"), window, cx);
        let (hold, held) = space_hold((self.id.clone(), "space"), focused, true, window, cx);
        let checked = if self.selected == Some(true) {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        let theme = ThemeSource::of(cx);
        let look = theme.and_then(|t| {
            t.look(|r| {
                let shown = seen.map_or(WidgetState::NONE, |by_key| {
                    super::shown_focus(
                        r,
                        by_key,
                        OwnTrigger::KeyboardOnly,
                        |r, s| r.tag.container(s | checked),
                        RING,
                    )
                });
                Look::of(r, checked | shown, held)
            })
        });
        let ring = seen.and_then(|by_key| {
            theme?.ring(
                by_key,
                OwnTrigger::KeyboardOnly,
                |r, s| r.tag.container(s | checked),
                RING,
            )
        });
        let ring = fade.drawn(ring, window, cx);
        let Some(look) = look else {
            return self.fallback(theme, cx);
        };
        let Ok(frame) =
            PartFrame::answering((self.id.clone(), "box"), &look.parts, "tag.container")
        else {
            return self.fallback(theme, cx);
        };
        let own = PADDING.map(|side| f32::from(side.to_pixels(window.rem_size())));
        let [top, right, bottom, left] = padding_inside(&look.rest, own, "tag.container");
        let rtl = LayoutDirection::global(cx).is_rtl();
        let size = look.font.size;
        let line = look
            .font
            .line_height
            .to_pixels(size.into(), window.rem_size());
        let high = px(top + bottom + f32::from(line));
        let removable = self.on_remove.is_some();
        let remove = self.on_remove.map(|f| {
            let icon = look
                .icon
                .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(window.rem_size()));
            let id = (self.id.clone(), "remove").into();
            let button = flat_tool(id, "edit-delete-remove", icon, window, cx)
                .accessibility_label("Remove")
                .min_h(px(0.))
                .size_full()
                .on_click(move |event, window, cx| f(event, window, cx));
            div()
                .flex_none()
                .size(high)
                // A press on it is none on the tag round it.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(button)
        });
        let end = match look.remove_gap {
            Some(gap) if remove.is_some() => gap,
            _ => px(if rtl { left } else { right }),
        };
        let start = px(if rtl { right } else { left });
        let [rest, hovered, pressed] = look.colours;
        let label = look
            .font
            .text()
            .id("label")
            .debug_selector({
                let id = self.id.clone();
                move || format!("{id}-label")
            })
            .flex_1()
            .min_w_0()
            .truncate()
            .text_center()
            .pt(px(top))
            .pb(px(bottom))
            .map(|label| {
                if rtl {
                    label.pr(start).pl(end)
                } else {
                    label.pl(start).pr(end)
                }
            })
            .text_color(rest)
            .group_hover(GROUP, move |s| s.text_color(hovered))
            .group_active(GROUP, move |s| s.text_color(pressed))
            .child(self.label.clone());
        let frame = frame
            .flex_grow(1.)
            .min_w_0()
            .flex_row_dir(cx)
            .items_center()
            .child(label)
            .children(remove);
        let frame = match ring {
            Some(ring) => ring.draw(frame, window),
            None => frame,
        };
        let id = self.id.clone();
        let holder = Holder::of(true, cx).filter(|_| pressable);
        let by_tab = no_press_focus(cx);
        let base = gpui_base::Button::new(self.id)
            .track_focus(&focus)
            .focusable(pressable)
            .tab_stop(pressable && super::interaction::takes_tab(cx))
            .when(by_tab, |base| {
                base.on_any_mouse_down(|_, window, _| window.prevent_default())
            })
            .when(!pressable, |base| {
                base.role(if removable { Role::Group } else { Role::Label })
            })
            .accessibility_label(self.label)
            .when_some(self.selected, |base, on| base.aria_toggled(toggled(on)))
            .when_some(self.on_click, |base, f| {
                base.on_click(move |event, window, cx| f(event, window, cx))
            });
        let base = match holder {
            Some(holder) => held_row(base, holder, &hold, &focus),
            None => base,
        };
        base.group(GROUP)
            .min_w_0()
            .max_w_full()
            .debug_selector(move || format!("{id}"))
            .child(frame)
            .refine_style(&self.style)
            .into_any_element()
    }
}
