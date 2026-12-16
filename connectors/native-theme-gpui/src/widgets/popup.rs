//! What the date field and the pagination open: a popup in `menu.panel`'s
//! frame, appearing and leaving as a menu does, and in it, where they list
//! names to choose from, a menu of plain rows.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement as _, IntoElement as _,
    KeyDownEvent, LayoutId, ParentElement as _, Pixels, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, deferred, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::motion::Presence;
use gpui_base::{
    Align, DeferredPopover, GlobalState, LogicalStyledExt as _, Placement, Positioner,
};
use gpui_component::{ActiveTheme as _, ThemeStyled as _};
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use super::button::bands_inside;
use super::frame::Motion;
use super::{LabelFont, PartFrame, ThemeSource, scroll_area};
use crate::Mapped;

/// What is on its way out, painted in full and heard by nobody: laid out
/// behind a mask that lets nothing through, so that no pointer is on any part
/// of it, and a move, a press or the wheel goes to what lies under it.
pub(super) struct Inert(pub(super) AnyElement);

impl Element for Inert {
    type RequestLayoutState = ();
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
        window.with_content_mask(Some(ContentMask::default()), |window| {
            self.0.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}

/// What closing a popup does.
pub(super) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a choice of a [`ChoiceMenu`]'s row does, given what its name stands
/// for.
pub(super) type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Where a [`Popup`] opens.
#[derive(Clone, Copy, Debug)]
pub(super) enum Place {
    /// Under a control, at its leading edge; over it where the window has no
    /// room below.
    Under(Bounds<Pixels>),
    /// Over a control, this far up from its top.
    Over(Bounds<Pixels>, Pixels),
}

/// A popup in `menu.panel`'s frame; in gpui-component's popover's where the
/// theme states none that can be drawn.
pub(super) struct Popup {
    pub(super) id: ElementId,
    /// Open, or leaving (or gone).
    pub(super) open: bool,
    pub(super) place: Place,
    /// Run by a press outside it and by Escape.
    pub(super) close: Close,
}

/// `menu.panel` and how it appears and leaves.
struct PanelLook {
    part: PartStyle,
    enter: Option<Motion>,
    leave: Option<Motion>,
}

impl PanelLook {
    fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let part = r.menu.panel(WidgetState::NONE);
        PartFrame::new(&part, "menu.panel")?;
        Ok(Self {
            enter: Motion::drawn(part.transition),
            leave: Motion::drawn(r.menu.exit_transition),
            part,
        })
    }
}

/// The distance of a panel's content from its edges, top, right, bottom,
/// left: its line and its padding.
fn inset(part: &PartStyle) -> [f32; 4] {
    let [bt, br, bb, bl] = bands_inside(part, "menu.panel").map(Option::unwrap_or_default);
    let [pt, pr, pb, pl] = crate::padding_of(part).map(Option::unwrap_or_default);
    [bt + pt, br + pr, bb + pb, bl + pl].map(|v| v.max(0.0))
}

impl Popup {
    /// The popup over everything in the window with `content` in it; `None`
    /// once it is gone.
    pub(super) fn drawn(
        self,
        content: impl FnOnce(&mut Window, &mut App) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let look = ThemeSource::of(cx).and_then(|t| t.look(PanelLook::of));
        let motion = look
            .as_ref()
            .and_then(|l| if self.open { l.enter } else { l.leave });
        let shown = Presence::new((self.id.clone(), "shown"), self.open)
            .transition(Motion::policy(motion))
            .sample(window, cx);
        if !shown.should_render() {
            return None;
        }
        let content = content(window, cx);
        let frame = look
            .as_ref()
            .and_then(|l| Some((PartFrame::new(&l.part, "menu.panel").ok()?, &l.part)));
        let panel = match frame {
            Some((frame, part)) => {
                let [top, right, bottom, left] = inset(part).map(px);
                frame
                    .flex()
                    .flex_col()
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .child(content)
                    .into_any_element()
            }
            None => div().popover_style(cx).child(content).into_any_element(),
        };
        let (outside, escape) = (self.close.clone(), self.close);
        let name = self.id.clone();
        let surface = div()
            .id(self.id)
            .debug_selector(move || format!("{name}"))
            .occlude()
            .opacity(shown.progress.clamp(0.0, 1.0))
            .child(panel);
        let surface = if self.open {
            surface
                .on_mouse_down_out(move |_, window, cx| outside(window, cx))
                .key_context(super::keys::POPUP)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let name = event.keystroke.key.as_str();
                    if name == "escape" {
                        cx.stop_propagation();
                        escape(window, cx);
                    } else if super::keys::stays(name, window)
                        && !event.keystroke.modifiers.modified()
                    {
                        cx.stop_propagation();
                    }
                })
        } else {
            // It takes no input while it leaves.
            surface.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude()
                    .on_any_mouse_down(|_, _, cx| cx.stop_propagation()),
            )
        };
        let positioner = match self.place {
            Place::Under(control) => Positioner::side(control)
                .placement(Placement::Bottom)
                .align(Align::Start),
            Place::Over(control, up) => {
                let top = px(f32::from(control.origin.y) - f32::from(up));
                if gpui_base::LayoutDirection::global(cx).is_rtl() {
                    Positioner::corner(gpui::Anchor::TopRight, point(control.right(), top))
                } else {
                    Positioner::corner(gpui::Anchor::TopLeft, point(control.left(), top))
                }
            }
        };
        let layer = deferred(positioner.child(surface)).with_priority(gpui_base::POPUP_PRIORITY);
        #[cfg(feature = "gpui-fast")]
        let layer = if gpui_base::popups_beyond_window(cx) {
            layer.beyond_window()
        } else {
            layer
        };
        Some(layer.into_any_element())
    }
}

/// A row of a [`ChoiceMenu`] at rest and as the current one.
struct RowLook {
    rest: PartStyle,
    current: PartStyle,
    colour: Option<Hsla>,
    current_colour: Option<Hsla>,
    font: LabelFont,
    /// The room round a row's text: top, trailing, bottom, leading.
    padding: [f32; 4],
    height: Option<f32>,
}

impl RowLook {
    fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let rest = r.menu.item(WidgetState::NONE);
        let current = r.menu.item(WidgetState::HOVER);
        PartFrame::new(&rest, "menu.item")?;
        PartFrame::new(&current, "menu.item")?;
        let label = r.menu.item_label(WidgetState::NONE);
        let [bt, br, bb, bl] = bands_inside(&rest, "menu.item").map(Option::unwrap_or_default);
        let [pt, pr, pb, pl] = crate::padding_of(&rest).map(Option::unwrap_or_default);
        Ok(Self {
            colour: crate::text_color_of(&label),
            current_colour: crate::text_color_of(&r.menu.item_label(WidgetState::HOVER)),
            font: LabelFont::of(
                &label,
                r.typography.line_height_multiplier,
                "menu.item_label",
            )?,
            padding: [
                bt + pt,
                br + pr,
                bb + pb,
                r.menu.label_inset.unwrap_or(bl + pl),
            ],
            height: rest.min_size[1],
            rest,
            current,
        })
    }
}

/// A menu of names, one of them the current row: the keys' or, once it
/// moves, the pointer's.
pub(super) struct ChoiceMenu {
    names: Vec<SharedString>,
    /// What the first name stands for, the others for what follows it.
    first: usize,
    open: bool,
    current: Option<usize>,
    focus: FocusHandle,
    /// What had the focus before it opened.
    before: Option<FocusHandle>,
    scroll: ScrollHandle,
    row_height: Rc<Cell<Pixels>>,
    /// The bounds of the control that opens it.
    pub(super) control: Rc<Cell<Bounds<Pixels>>>,
    popover: Option<DeferredPopover>,
}

impl ChoiceMenu {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            names: Vec::new(),
            first: 0,
            open: false,
            current: None,
            focus: cx.focus_handle(),
            before: None,
            scroll: ScrollHandle::new(),
            row_height: Rc::default(),
            control: Rc::default(),
            popover: None,
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// Opens it over `names`, the first of which stands for `first`, the row
    /// `current` the current one.
    pub(super) fn open(
        &mut self,
        names: Vec<SharedString>,
        first: usize,
        current: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open {
            self.before = window.focused(cx);
        }
        self.names = names;
        self.first = first;
        self.current = current;
        self.open = true;
        self.popover = Some(GlobalState::register_deferred_popover(cx));
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// Closes it and gives the focus back.
    pub(super) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        self.popover = None;
        if let Some(before) = self.before.take() {
            before.focus(window, cx);
        }
        cx.notify();
    }

    /// The row after or before the current one, round the ends as a menu
    /// goes, brought into view.
    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(last) = self.names.len().checked_sub(1) else {
            return;
        };
        let next = match (self.current, forward) {
            (Some(at), true) if at < last => at.saturating_add(1),
            (Some(at), false) if at > 0 => at.saturating_sub(1),
            (_, true) => 0,
            (_, false) => last,
        };
        let height = f32::from(self.row_height.get());
        let view = f32::from(self.scroll.bounds().size.height);
        let top = height * next as f32;
        let mut shown = -f32::from(self.scroll.offset().y);
        if top < shown {
            shown = top;
        } else if top + height > shown + view {
            shown = top + height - view;
        }
        self.scroll.set_offset(point(px(0.0), px(-shown)));
        self.point(next, cx);
    }

    fn point(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.current != Some(row) {
            self.current = Some(row);
            cx.notify();
        }
    }
}

/// `menu` as it is drawn: over its control so that the current row covers
/// it where `covers` (`QMenu::exec` with an active action), else under it,
/// at most `most` high. `None` while it is gone.
pub(super) fn choice_menu(
    menu: &Entity<ChoiceMenu>,
    id: ElementId,
    covers: bool,
    most: Option<Pixels>,
    choose: Choose,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let source = ThemeSource::of(cx);
    let look = source.and_then(|t| t.look(RowLook::of));
    let [top, ..] = source
        .and_then(|t| t.look(PanelLook::of))
        .map(|l| inset(&l.part))
        .unwrap_or_default();
    let m = menu.read(cx);
    let (open, names, first, current) = (m.open, m.names.clone(), m.first, m.current);
    let (control, focus, scroll) = (m.control.get(), m.focus.clone(), m.scroll.clone());
    let kept_height = m.row_height.clone();
    let rem = window.rem_size();
    let row_height = match &look {
        Some(l) => {
            let [above, _, below, _] = l.padding;
            let line = l.font.line_height.to_pixels(l.font.size.into(), rem);
            let content = px(f32::from(line) + above + below);
            match l.height {
                Some(least) => content.max(px(least)),
                None => content,
            }
        }
        // gpui-component's menu row (`menu/popup_menu.rs`, `render_item`).
        None => gpui::rems(1.625).to_pixels(rem),
    };
    kept_height.set(row_height);
    let place = if covers {
        let above = current.unwrap_or_default() as f32;
        Place::Over(control, px(top + f32::from(row_height) * above))
    } else {
        Place::Under(control)
    };
    let (close, rows) = (menu.clone(), menu.clone());
    Popup {
        id: id.clone(),
        open,
        place,
        close: Rc::new(move |window, cx| {
            close.update(cx, |menu, cx| menu.close(window, cx));
        }),
    }
    .drawn(
        move |_, cx| {
            let choose: Choose = {
                let menu = rows.clone();
                Rc::new(move |row, window, cx| {
                    menu.update(cx, |menu, cx| menu.close(window, cx));
                    choose(first.saturating_add(row), window, cx);
                })
            };
            let list: Vec<_> = names
                .into_iter()
                .enumerate()
                .map(|(row, name)| {
                    let key = ElementId::from((id.clone(), format!("{row}")));
                    let (menu, choose) = (rows.clone(), choose.clone());
                    menu_row(look.as_ref(), key, name, current == Some(row), cx)
                        .h(row_height)
                        .on_mouse_move(move |_, _, cx| {
                            menu.update(cx, |menu, cx| menu.point(row, cx));
                        })
                        .on_click(move |_, window, cx| choose(row, window, cx))
                })
                .collect();
            let list = div().flex().flex_col().children(list);
            let content = match most {
                Some(most) => div()
                    .flex()
                    .flex_col()
                    .max_h(most)
                    .child(scroll_area((id.clone(), "rows"), &scroll, list).min_h_0()),
                None => div().child(list),
            };
            keys(content, &rows, &focus, current, choose)
        },
        window,
        cx,
    )
}

/// `content` with the menu's keys.
fn keys(
    content: gpui::Div,
    menu: &Entity<ChoiceMenu>,
    focus: &FocusHandle,
    current: Option<usize>,
    choose: Choose,
) -> AnyElement {
    let menu = menu.clone();
    content
        .id("menu")
        .key_context(super::keys::LIST)
        .track_focus(focus)
        .role(Role::Menu)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            match event.keystroke.key.as_str() {
                "up" => menu.update(cx, |menu, cx| menu.step(false, cx)),
                "down" => menu.update(cx, |menu, cx| menu.step(true, cx)),
                "enter" | "space" => {
                    if let Some(row) = current {
                        choose(row, window, cx);
                    }
                }
                "tab" => {}
                _ => return,
            }
            cx.stop_propagation();
        })
        .into_any_element()
}

/// A row named `name`, the menu's current one where `current`.
fn menu_row(
    look: Option<&RowLook>,
    id: ElementId,
    name: SharedString,
    current: bool,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let selector = id.clone();
    let row = div()
        .id(id)
        .debug_selector(move || format!("{selector}"))
        .role(Role::MenuItem)
        .aria_label(name.clone())
        .flex_none()
        .flex();
    let drawn = look.and_then(|look| {
        let part = if current { &look.current } else { &look.rest };
        Some((look, PartFrame::new(part, "menu.item").ok()?))
    });
    let Some((look, frame)) = drawn else {
        // gpui-component's menu row.
        return row
            .items_center()
            .px_2()
            .text_sm()
            .rounded(cx.theme().radius)
            .when(current, |row| {
                row.bg(cx.theme().accent)
                    .text_color(cx.theme().accent_foreground)
            })
            .child(name);
    };
    let colour = if current {
        look.current_colour.or(look.colour)
    } else {
        look.colour
    };
    let [top, trail, bottom, lead] = look.padding.map(|v| px(v.max(0.0)));
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    row.child(
        frame
            .flex()
            .flex_row_dir(cx)
            .flex_grow(1.0)
            .items_center()
            .pt(top)
            .pb(bottom)
            .map(|frame| {
                if rtl {
                    frame.pr(lead).pl(trail)
                } else {
                    frame.pl(lead).pr(trail)
                }
            })
            .child(
                look.font
                    .text()
                    .whitespace_nowrap()
                    .when_some(colour, |text, colour| text.text_color(colour))
                    .child(name),
            ),
    )
}
