//! `Expander`: items whose title row opens and closes their content, drawn
//! as `expander.*` states them (0.8.3 spec, the gpui part, G10).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, Hsla, InteractiveElement as _, IntoElement, ParentElement, Pixels, Rems,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, percentage, prelude::*, px,
    rems,
};
use gpui_base::{
    Accordion as BaseAccordion, AccordionHeader, AccordionItem as BaseItem, AccordionPanel,
    AccordionTrigger, LayoutDirection, LogicalStyledExt as _, Placement,
};
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _};
use native_theme::{
    ArrowSide, IconStated, IconStyle, MarkShape, PartStated, TextStyle, WidgetState,
};

use arrow_box::ArrowBox;

use super::dim::Dim;
use super::frame::{FramePointer, under_pointer};
use super::{FrameParts, Mark, Part, PartBounds, PartFrame, ThemeSource, part_bounds};
use crate::Mapped;

// The box round the arrow.
mod arrow_box;

/// A title row's side padding where `expander.header(NONE)` states no
/// side, and its body's: gpui-component's `AccordionItem` at the default
/// Size (accordion.rs, `RenderOnce for AccordionItem`: the trigger's `px_3`,
/// the panel's `px_3`).
const PADDING_X: Rems = rems(0.75);
/// A title row's top and bottom padding where `expander.header(NONE)`
/// states none: the trigger's `py_2` (accordion.rs, `RenderOnce for
/// AccordionItem`).
const PADDING_Y: Rems = rems(0.5);
/// The space between a title and its arrow where `expander.arrow_gap` is
/// unstated: the trigger's `gap_3` (accordion.rs, `RenderOnce for
/// AccordionItem`).
const ARROW_GAP: Rems = rems(0.75);
/// A body's bottom padding in a frame the theme does not state: the panel's
/// `pb_2` (accordion.rs, `RenderOnce for AccordionItem`).
const BODY_BOTTOM: Rems = rems(0.5);
/// A title's size where `expander.header_label(NONE)` gives no font gpui
/// can letter it in: the item's `text_size` at the default Size
/// (accordion.rs, `RenderOnce for AccordionItem`).
pub const EXPANDER_TITLE_SIZE: Rems = rems(0.875);
/// The home of the box an open item's content lies in.
const CONTENT_HOME: &str = "expander.content";
/// An expander frame's line width where `expander.container(NONE)` states
/// no stroke: the bordered `Accordion`'s `border_1` (accordion.rs,
/// `RenderOnce for Accordion`).
pub const EXPANDER_LINE_WIDTH: Pixels = px(1.);

/// What an [`Expander`] draws, each value read at its home, `None` where
/// the theme states none; the expander then takes gpui-component's
/// `Accordion`'s own for that property alone (0.8.0 spec §10, rule 0), as
/// each field says.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExpanderLook {
    /// `expander.container(NONE).stroke.color`; else gpui-component's
    /// `border`.
    pub line: Option<Hsla>,
    /// `expander.container(NONE).stroke.width`; else
    /// [`EXPANDER_LINE_WIDTH`].
    pub line_width: Option<f32>,
    /// `expander.container(NONE).corners`; else gpui-component's
    /// `radius_lg`.
    pub radius: Option<f32>,
    /// `expander.container(NONE).fill`, the frame's fill under its items;
    /// else each item filled with gpui-component's `accordion` colour, as
    /// its `AccordionItem` fills itself (accordion.rs, `RenderOnce for
    /// AccordionItem`).
    pub fill: Option<Hsla>,
    /// `expander.container(NONE).shadows` as gpui takes them
    /// ([`shadows_of`](super::shadows_of)); else none, as gpui-component's
    /// `Accordion` casts none. The frame paints the layers as the theme
    /// states them ([`PartFrame`]).
    pub shadows: Option<Vec<gpui::BoxShadow>>,
    /// `expander.header_label(NONE)`, the title's font where it gives one
    /// gpui can letter it in; else gpui-component's `font_medium` at
    /// [`EXPANDER_TITLE_SIZE`].
    pub font: TextStyle,
    /// `expander.header_label(NONE).color`; else gpui-component's:
    /// `foreground` on an open item's title row, none on a closed one's.
    pub text: Option<Hsla>,
    /// `expander.arrow(NONE).color`; else gpui-component's
    /// `muted_foreground`.
    pub arrow: Option<Hsla>,
    /// `expander.arrow(HOVER).color` where a rule states it for `HOVER`;
    /// else the arrow keeps [`arrow`](Self::arrow) under the pointer.
    pub arrow_hovered: Option<Hsla>,
    /// `expander.arrow(NONE).size`; else gpui-component's `xsmall` arrow.
    pub arrow_size: Option<f32>,
    /// `expander.arrow(NONE).stroke_width`, the mark's line.
    pub arrow_stroke: Option<f32>,
    /// `expander.arrow_shape`, else `marks.arrow`, the arrow's shape,
    /// pointing down. With its size, line
    /// and colour stated the arrow is this mark ([`Mark`]); else
    /// gpui-component's `ChevronDown`, turned.
    pub mark: Option<MarkShape>,
    /// `expander.header(HOVER).fill` where a rule states it for `HOVER`;
    /// else none, as gpui-component's title row has no hover style of its
    /// own. The row draws `expander.header` at rest, hovered and pressed
    /// ([`PartFrame::answering`]).
    pub hover: Option<Hsla>,
    /// `expander.header(NONE).min_size[1]`, the title row's least height at
    /// every text scale; it grows with its text. Else a title row as tall
    /// as its content and padding, as gpui-component's.
    pub header_height: Option<f32>,
    /// `expander.header(NONE)`'s padding, top, right, bottom, left
    /// ([`padding_of`](crate::padding_of)), inside its line; else
    /// gpui-component's `px_3` and `py_2`.
    pub padding: [Option<f32>; 4],
    /// `expander.arrow_side`; else after the title, as gpui-component's.
    pub arrow_side: Option<ArrowSide>,
    /// `expander.arrow_gap`; else gpui-component's `gap_3`.
    pub arrow_gap: Option<f32>,
    /// `expander.content_indent`, the body's indent from the title row's
    /// leading edge; else gpui-component's `px_3`.
    pub content_indent: Option<f32>,
    /// `expander.frame_enabled`: each item framed on its own where true,
    /// nothing framed where false, and where unstated all items in one
    /// frame, parted by its line, as gpui-component's bordered `Accordion`.
    pub frame_enabled: Option<bool>,
}

impl ExpanderLook {
    /// The expander's look under `r`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where `expander.container(NONE)`,
    /// `expander.content(NONE)` or `expander.header` at rest, hovered or
    /// pressed states what a [`PartFrame`] cannot draw.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        Self::at(r, WidgetState::NONE)
    }

    /// [`ExpanderLook::of`] at `state`, `NONE` or `DISABLED`, which stands
    /// in each home in place of `NONE`.
    pub(super) fn at(r: &native_theme::ResolvedTheme, state: WidgetState) -> Mapped<Self> {
        let e = &r.expander;
        let dim = Dim::of(r);
        let container = dim.part(state, |s| e.container(s));
        let header = e.header(state);
        PartFrame::new(&container, "expander.container")?;
        PartFrame::new(&dim.part(state, |s| e.content(s)), CONTENT_HOME)?;
        PartFrame::answering("expander", &header_parts(r, state), "expander.header")?;
        let font = dim.text(state, |s| e.header_label(s));
        let arrow_at = |state| dim.icon_beside(state, |s| e.arrow(s), |s| e.header_label(s));
        let pointed = under_pointer(state, disabled_answers(r));
        let [arrow, hovered] = [state, pointed].map(arrow_at);
        Ok(Self {
            line: stated(
                crate::stroke_color_of(&container),
                "expander.container(NONE).stroke.color",
            ),
            line_width: crate::stroke_width_of(&container),
            radius: crate::radius_of(&container),
            fill: crate::fill_of(&container, "expander.container(NONE).fill")?,
            shadows: crate::shadows_of(&container),
            text: crate::text_color(&font, "expander.header_label(NONE).color").ok(),
            arrow: stated(icon_color(&arrow), "expander.arrow(NONE).color"),
            arrow_hovered: stated(
                hovered
                    .from_state
                    .contains(IconStated::COLOR)
                    .then(|| crate::icon_color(&hovered)),
                "expander.arrow(HOVER).color",
            ),
            arrow_size: arrow
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow.size),
            arrow_stroke: arrow
                .stated
                .contains(IconStated::STROKE_WIDTH)
                .then_some(arrow.stroke_width)
                .flatten(),
            mark: e.arrow_shape.clone().or_else(|| r.marks.arrow.clone()),
            hover: crate::state_fill_of(&e.header(pointed), "expander.header(HOVER).fill")?,
            header_height: header.min_size[1],
            padding: crate::padding_of(&header),
            arrow_side: e.arrow_side,
            arrow_gap: e.arrow_gap,
            content_indent: e.content_indent,
            frame_enabled: e.frame_enabled,
            font,
        })
    }
}

/// The looks of a title row, of a disabled expander's where `state` has
/// DISABLED.
fn header_parts(r: &native_theme::ResolvedTheme, state: WidgetState) -> FrameParts {
    let part = |s| r.expander.header(s);
    if state.contains(WidgetState::DISABLED) {
        FrameParts::inert(state, disabled_answers(r), |s| Dim::of(r).part(s, part))
    } else {
        FrameParts::of(state, part)
    }
}

/// Whether a disabled expander's title row answers the pointer
/// ([`under_pointer`]): `expander` has no `interaction` of its own, and the
/// row is pressed as a button is, so where the theme states
/// `button.interaction` `QAbstractButton` (kde-breeze).
fn disabled_answers(r: &native_theme::ResolvedTheme) -> bool {
    super::interaction::Toolkit::button(r) == Some(super::interaction::Toolkit::Qt)
}

/// `value`, read at the theme's `home`: the expander draws upstream's own
/// where it is unstated, so an unstated home is no error.
fn stated<T>(value: Option<T>, home: &'static str) -> Option<T> {
    crate::stated(value, home).ok()
}

/// An icon's colour, where stated.
fn icon_color(icon: &IconStyle) -> Option<Hsla> {
    icon.stated
        .contains(IconStated::COLOR)
        .then(|| crate::icon_color(icon))
}

/// Where an arrow points: `leading` (before its title) or not, its item
/// `open` or not. A leading arrow points at its title while closed and down
/// while open; a trailing one down while closed and up while open
/// (docs/platform-facts.md §2.27, `arrow_side`). The way to the title is
/// stated for a left-to-right layout; [`Mark`] mirrors it in a right-to-left
/// one.
fn arrow_way(leading: bool, open: bool) -> Placement {
    match (leading, open) {
        (true, false) => Placement::Right,
        (true, true) | (false, false) => Placement::Bottom,
        (false, true) => Placement::Top,
    }
}

/// gpui-component's chevron, `ChevronDown`, turned to point `to` (a turn
/// of gpui's `rotate` is clockwise): a quarter turn points it left, three
/// quarters right.
fn chevron_turn(to: Placement) -> f32 {
    match to {
        Placement::Bottom => 0.0,
        Placement::Left => 0.25,
        Placement::Top => 0.5,
        Placement::Right => 0.75,
    }
}

/// One item of an [`Expander`]: its title, whether it is open, and its
/// content, shown while it is open.
pub struct ExpanderItem {
    title: SharedString,
    open: bool,
    children: Vec<AnyElement>,
}

impl ExpanderItem {
    /// A closed item titled `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            open: false,
            children: Vec::new(),
        }
    }

    /// Open, its content shown, or closed.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl ParentElement for ExpanderItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// What an [`Expander`] tells its owner when a title row is clicked: the
/// item's index and whether it asks to be open.
type OnToggle = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

/// Items whose title rows open and close their content, on gpui-base's
/// accordion parts (`AccordionItem`, `AccordionHeader`,
/// `AccordionTrigger`, `AccordionPanel`), drawn as `expander.*` states them
/// ([`ExpanderLook`]):
///
/// * each title row `expander.header` at rest, hovered and pressed
///   ([`PartFrame::answering`]), its least height
///   `expander.header(NONE).min_size[1]`, growing with its text, padded by
///   `expander.header(NONE).padding`, rounded where it meets the corners of
///   the frame round it, its title in `expander.header_label(NONE)`;
/// * its arrow, `expander.arrow_shape`, else `marks.arrow`, at
///   `expander.arrow`'s size, line and colour, on
///   the `arrow_side` the theme states, `arrow_gap` from the title, pointing
///   at the title while closed and down while open where it leads, down
///   while closed and up while open where it trails; where the theme states
///   `expander.arrow_button`'s size, in the middle of that box, its fill,
///   line and corners as the row's state has them, its margin from the
///   row's edge;
/// * the content `content_indent` in from the leading edge;
/// * where `frame_enabled` is true each item framed on its own by
///   `expander.container(NONE)` ([`PartFrame::new`]) and the gap given to
///   [`Expander::gap`] from the next; where it is unstated the items in one
///   frame, parted by its line, as gpui-component's bordered `Accordion`;
///   and no frame and no line where it is false (KDE's
///   `KCollapsibleGroupBox`, docs/platform-facts.md §2.27).
///
/// The caller keeps which items are open: a click on a title row, or Space or Enter on the
/// focused one (a Tab stop), hands [`Expander::on_toggle`] the item and whether it opens.
///
/// Without a native theme, or where the theme states what a [`PartFrame`]
/// cannot draw, it renders gpui-component's `Accordion`.
pub struct Expander {
    id: SharedString,
    items: Vec<ExpanderItem>,
    gap: Option<Pixels>,
    disabled: bool,
    on_toggle: Option<OnToggle>,
    parts: Option<PartBounds>,
    style: StyleRefinement,
}

impl Expander {
    /// An expander with no item; `id` names it, its rows and its arrows.
    #[must_use]
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            gap: None,
            disabled: false,
            on_toggle: None,
            parts: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the whole expander is disabled: its frame, title rows,
    /// titles and arrows are asked `DISABLED`, the row under the pointer
    /// `HOVER` too where `button.interaction` is `QAbstractButton`
    /// (kde-breeze; the expander has none of its own), each dimmed by
    /// `colors.disabled_opacity` where the theme states it no disabled look
    /// of its own, and no row opens, closes or takes the focus. What its
    /// items hold is the caller's to disable.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds `item`.
    #[must_use]
    pub fn item(mut self, item: ExpanderItem) -> Self {
        self.items.push(item);
        self
    }

    /// The space between items that stand apart, framed each on its own or
    /// not framed, and between a title and its content there: the
    /// application's layout gap (`layout.widget_gap`). Without it they
    /// touch.
    #[must_use]
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Called when a title row is clicked, with the item's index and
    /// whether it asks to be open.
    #[must_use]
    pub fn on_toggle(mut self, f: impl Fn(usize, bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Reports where each item ([`Part::ExpanderItem`]), title row
    /// ([`Part::ExpanderHeader`]), arrow ([`Part::ExpanderArrow`]) and title
    /// ([`Part::ExpanderTitle`]) is laid out ([`PartBounds`]).
    #[must_use]
    pub fn parts(mut self, observer: PartBounds) -> Self {
        self.parts = Some(observer);
        self
    }

    /// gpui-component's `Accordion` of the items, one open or more: it hands
    /// its toggle the items open after the click, of which the one whose
    /// state changed is told.
    fn fallback(self) -> AnyElement {
        let on_toggle = self.on_toggle.clone();
        let was: Vec<bool> = self.items.iter().map(|item| item.open).collect();
        let accordion = gpui_component::accordion::Accordion::new(self.id.clone())
            .multiple(true)
            .disabled(self.disabled)
            .on_toggle_click(move |open: &[usize], window, cx| {
                let changed = was
                    .iter()
                    .enumerate()
                    .find(|(ix, was)| open.contains(ix) != **was);
                if let (Some(on_toggle), Some((ix, was))) = (&on_toggle, changed) {
                    on_toggle(ix, !*was, window, cx);
                }
            });
        self.items
            .into_iter()
            .fold(accordion, |accordion, item| {
                accordion
                    .item(move |it| it.title(item.title).open(item.open).children(item.children))
            })
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for Expander {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Expander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(source) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let state = if self.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let Some(look) = source.look(|r| ExpanderLook::at(r, state)) else {
            return self.fallback();
        };
        let ThemeSource::Next(r) = source;
        let header_parts = header_parts(r, state);
        // gpui-component's `py_2` and `px_3` on a side the theme leaves
        // unstated.
        let rem = window.rem_size();
        let own =
            [PADDING_Y, PADDING_X, PADDING_Y, PADDING_X].map(|side| f32::from(side.to_pixels(rem)));
        let [top, right, bottom, left] =
            super::frame::padding_inside(&header_parts.rest, own, "expander.header").map(px);
        let Ok(arrow_box) = ArrowBox::of(r, state) else {
            return self.fallback();
        };
        let dim = Dim::of(r);
        let container = dim.part(state, |s| r.expander.container(s));
        let content_box = Some(dim.part(state, |s| r.expander.content(s)))
            .filter(|content| !content.stated.is_empty());
        let font = source.label_font(
            |r| r.expander.header_label(state),
            "expander.header_label(NONE)",
        );
        let t = cx.theme();
        let [border, accordion] =
            [t.border, t.accordion].map(|own| super::colour_at(own, dim.at(state)));
        let [muted, foreground] =
            [t.muted_foreground, t.foreground].map(|own| dim.own_label(state, own));
        let radius_lg = t.radius_lg;
        let arrow_colours = arrow_colours(r, &look, state, muted);
        let rtl = LayoutDirection::global(cx).is_rtl();
        // The title row's own focus indicator, for a focus that followed no
        // key and for one that did; none where the theme states none of its
        // own ([`ExpanderLook::ring_unmapped`] reports it).
        let ring = |by_key: bool| {
            let part = |r: &native_theme::ResolvedTheme, s| r.expander.header(s);
            super::states_own_focus(r, by_key, part)
                .then(|| {
                    source.ring(
                        by_key,
                        super::OwnTrigger::KeyboardOnly,
                        part,
                        super::RingHomes::EXPANDER,
                    )
                })
                .flatten()
        };
        let (pointer_ring, key_ring) = (ring(false), ring(true));
        // Where the title row's indicator is an underline, the line under
        // its title in place of the ring (kde-more.md K201).
        let underline = |by_key: bool| {
            super::underline::Underline::shown(
                r,
                by_key,
                WidgetState::NONE,
                super::RingHomes::EXPANDER,
                |r, s| r.expander.header(s),
            )
        };
        let (pointer_line, key_line) = (underline(false), underline(true));
        let line = look.line.unwrap_or(border);
        let line_width = look.line_width.map_or(EXPANDER_LINE_WIDTH, px);
        // The line between two items as the frame draws its own.
        let scale = window.scale_factor();
        let between = super::frame::pixel_share(line, f32::from(line_width), scale);
        let sides = frame_sides(&container, line_width, look.line.is_none(), scale);
        let radius = look.radius.map_or(radius_lg, |radius| px(radius.max(0.0)));
        let leading = look.arrow_side == Some(ArrowSide::Leading);
        // A box round the arrow states its own distance from the row's edge.
        let at_left = leading != rtl;
        let from_edge = arrow_box.as_ref().and_then(|at| at.from_edge(at_left));
        let (left, right) = match from_edge.map(px) {
            Some(edge) if at_left => (edge, right),
            Some(edge) => (left, edge),
            None => (left, right),
        };
        let framed = look.frame_enabled != Some(false);
        let own_frames = look.frame_enabled == Some(true);
        let shared_frame = framed && !own_frames;
        let upstream_fill = look.fill.is_none().then_some(accordion);
        let spaced = look.frame_enabled.and(self.gap);
        let last = self.items.len().saturating_sub(1);
        let corners = inner_corners(&container, sides, radius, look.line.is_none());
        let Self {
            id,
            items,
            gap,
            disabled,
            on_toggle,
            parts,
            style,
        } = self;
        let (takes_tab, by_tab) = (
            super::interaction::takes_tab(cx),
            super::button::no_press_focus(cx),
        );
        let hover_key = SharedString::from(format!("{id}-hovered"));
        let items: Vec<AnyElement> = items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                let open = item.open;
                let hovered = window
                    .use_keyed_state((hover_key.clone(), ix), cx, |_, _| false)
                    .clone();
                let is_hovered = *hovered.read(cx);
                // A Tab stop that Space and Enter toggle, as KDE's
                // KCollapsibleGroupBox (kde-more.md K201: `Qt::TabFocus`,
                // Space and Return; Enter not measured): gpui clicks a
                // focused element on either key.
                let focus = window
                    .use_keyed_state(
                        SharedString::from(format!("{id}-focus-{ix}")),
                        cx,
                        |_, cx| cx.focus_handle().tab_stop(true),
                    )
                    .read(cx)
                    .clone();
                super::inert::keep_focus_out(&focus, disabled, window, cx);
                let seen = super::focus_seen(
                    SharedString::from(format!("{id}-focus-visible-{ix}")),
                    !disabled && focus.is_focused(window),
                    window,
                    cx,
                );
                let fade = super::ring_fade::RingFade::of(
                    SharedString::from(format!("{id}-focus-ring-{ix}")),
                    window,
                    cx,
                );
                let (row_ring, row_line) = match seen {
                    Some(true) => (key_ring, key_line),
                    Some(false) => (pointer_ring, pointer_line),
                    None => (None, None),
                };
                let row_ring = fade.drawn(row_ring, window, cx);
                let title_box = super::underline::TextBox::default();
                let [closed, opened] = arrow_colours;
                let [rest, pointed] = if open { opened } else { closed };
                let colour = if is_hovered { pointed } else { rest };
                let to = arrow_way(leading, open);
                let mark = match (&look.mark, look.arrow_size, look.arrow_stroke) {
                    (Some(shape), Some(size), Some(stroke)) => Some(
                        Mark::new(shape, px(size), px(stroke), colour)
                            .pointing(to)
                            .into_any_element(),
                    ),
                    _ => None,
                };
                let arrow = mark.unwrap_or_else(|| {
                    // Mark mirrors a side arrow itself; the chevron is
                    // turned here.
                    let to = match (to, rtl) {
                        (Placement::Right, true) => Placement::Left,
                        (to, _) => to,
                    };
                    let icon = Icon::new(IconName::ChevronDown);
                    match look.arrow_size {
                        Some(size) => icon.with_size(px(size)),
                        None => icon.xsmall(),
                    }
                    .flex_none()
                    .text_color(colour)
                    .rotate(percentage(chevron_turn(to)))
                    .into_any_element()
                });
                let arrow = div()
                    .relative()
                    .flex_none()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-arrow-{ix}")
                    })
                    .child(arrow)
                    .children(observed(&parts, Part::ExpanderArrow(ix)));
                let pointer = FramePointer::default();
                let arrow = match arrow_box.clone() {
                    Some(around) => around.round(arrow, &pointer),
                    None => arrow,
                };
                let title = match &font {
                    Some(font) => font.text(),
                    None => div().font_medium().text_size(EXPANDER_TITLE_SIZE),
                }
                .relative()
                .child(super::paragraph::paragraph(
                    item.title,
                    font.as_ref().and_then(|font| font.line_gap),
                ))
                .children(observed(&parts, Part::ExpanderTitle(ix)))
                .when(row_line.is_some(), |title| {
                    title.child(super::underline::text_box(
                        title_box.clone(),
                        EXPANDER_FOCUS_UNDERLINE_SELECTOR,
                    ))
                });
                // The frame clips the row to a rectangle (gpui), so the row
                // itself is rounded where it meets the frame's corners.
                let at_top = own_frames || (shared_frame && ix == 0);
                let at_bottom = own_frames || (shared_frame && ix == last);
                let rounded = within_corners(&header_parts, corners, at_top, at_bottom && !open);
                let row = PartFrame::answering((id.clone(), ix), &rounded, "expander.header")
                    // A line no frame draws beside a round corner.
                    .or_else(|_| {
                        PartFrame::answering((id.clone(), ix), &header_parts, "expander.header")
                    })
                    .map(|frame| {
                        let frame = frame
                            .sharing(&pointer)
                            .pt(top)
                            .pr(right)
                            .pb(bottom)
                            .pl(left)
                            .w_full()
                            .flex_row_dir(cx)
                            .items_center()
                            .gap(match look.arrow_gap {
                                Some(gap) => gpui::DefiniteLength::from(px(gap)),
                                None => ARROW_GAP.into(),
                            })
                            .when_some(look.header_height, |row, height| {
                                row.min_h(px(height)).h_auto()
                            })
                            .when_some(look.text.or(open.then_some(foreground)), |row, text| {
                                row.text_color(text)
                            })
                            .children(observed(&parts, Part::ExpanderHeader(ix)));
                        let frame = if leading {
                            frame.child(arrow).child(title)
                        } else {
                            frame.justify_between().child(title).child(arrow)
                        };
                        match row_ring {
                            Some(ring) => ring.draw(frame, window),
                            None => frame,
                        }
                    });
                let row = match row {
                    Ok(row) => row.into_any_element(),
                    Err(_) => div().into_any_element(),
                };
                let on_toggle = on_toggle.clone();
                let trigger = AccordionTrigger::new((id.clone(), ix))
                    .track_focus(&focus.tab_stop(!disabled && takes_tab))
                    // A press on a disabled title row, or on any under
                    // AppKit's buttons, moves no focus: gpui focuses a
                    // tracked element at any press whose default is not
                    // prevented.
                    .when(disabled || by_tab, |trigger| {
                        trigger.capture_any_mouse_down(|_, window, _| window.prevent_default())
                    })
                    .open(open)
                    .disabled(disabled)
                    .w_full()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-header-{ix}")
                    })
                    .on_hover(move |entered, _, cx| {
                        let entered = *entered;
                        hovered.update(cx, |hovered, cx| {
                            if *hovered != entered {
                                *hovered = entered;
                                cx.notify();
                            }
                        });
                    })
                    .on_change(move |next, _, window, cx| {
                        if let Some(on_toggle) = &on_toggle {
                            on_toggle(ix, next, window, cx);
                        }
                    })
                    .child(row);
                let indent = match look.content_indent {
                    Some(indent) => px(indent),
                    None => PADDING_X.to_pixels(rem),
                };
                let (after, under) = match spaced {
                    Some(_) => (px(0.), px(0.)),
                    None => (PADDING_X.to_pixels(rem), BODY_BOTTOM.to_pixels(rem)),
                };
                let [at_left, at_right] = if rtl {
                    [after, indent]
                } else {
                    [indent, after]
                };
                // A column, as upstream's content stacks: its children one
                // beneath the other and a text broken at the item's width.
                let body = div()
                    .flex()
                    .flex_col()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-body-{ix}")
                    })
                    .children(item.children);
                let framed = content_box
                    .as_ref()
                    .and_then(|content| content_frame(content, corners, at_bottom));
                let body = match framed {
                    // The box begins at the title row's foot, and the gap the
                    // application gives lies in it where the theme states it
                    // no padding there.
                    Some((frame, content)) => {
                        let own = [px(0.), at_right, under, at_left].map(f32::from);
                        let [top, right, bottom, left] =
                            super::frame::padding_inside(&content, own, CONTENT_HOME).map(px);
                        let gap =
                            spaced.filter(|_| !content.stated.contains(PartStated::PADDING_TOP));
                        frame
                            .w_full()
                            .pt(top)
                            .pr(right)
                            .pb(bottom)
                            .pl(left)
                            .child(body.when_some(gap, |body, gap| body.mt(gap)))
                            .into_any_element()
                    }
                    None => body.pr(at_right).pb(under).pl(at_left).into_any_element(),
                };
                let spaced = spaced.filter(|_| content_box.is_none());
                let base = BaseItem::new()
                    .open(open)
                    .disabled(disabled)
                    .header(AccordionHeader::new(trigger).id(("header", ix)).w_full())
                    .panel(AccordionPanel::new().id(("panel", ix)).w_full().child(body))
                    .flex()
                    .flex_col()
                    .w_full()
                    .when_some(spaced.filter(|_| open), |item, gap| item.gap(gap));
                let parted = shared_frame && ix < last;
                let [top_left, top_right, bottom_right, bottom_left] = corners.map(px);
                let item = div()
                    .w_full()
                    .relative()
                    .when_some(upstream_fill, |item, fill| item.bg(fill))
                    .when(parted, |item| {
                        item.border_b(line_width).border_color(between)
                    })
                    .when(at_top, |item| {
                        item.rounded_tl(top_left).rounded_tr(top_right)
                    })
                    .when(at_bottom, |item| {
                        item.rounded_br(bottom_right).rounded_bl(bottom_left)
                    })
                    .child(base)
                    .children(parts.as_ref().map(|observer| {
                        // The item's box reaches to the outer edge of the
                        // frame's line round it: its own frame's, or the
                        // shared frame's on the sides that line bounds it,
                        // and of the line under it in the shared frame.
                        let [top, right, bottom, left] = sides;
                        let none = px(0.);
                        let edges = if own_frames {
                            sides
                        } else if shared_frame {
                            [
                                if ix == 0 { top } else { none },
                                right,
                                if parted {
                                    line_width
                                } else if ix == last {
                                    bottom
                                } else {
                                    none
                                },
                                left,
                            ]
                        } else {
                            [none; 4]
                        };
                        item_bounds(Part::ExpanderItem(ix), observer, edges)
                    }))
                    // The line under the focused title, clipped to the item's
                    // box: a closed item's ends at its header.
                    .when_some(row_line, |item, line| {
                        let under = if parted { line_width } else { px(0.) };
                        item.child(line.painter(title_box, [px(0.), px(0.), under, px(0.)]))
                    });
                if own_frames {
                    framed_by(
                        &container,
                        item,
                        (line, line_width, sides),
                        radius,
                        look.line.is_none(),
                    )
                } else {
                    item.into_any_element()
                }
            })
            .collect();
        let column = div()
            .flex()
            .flex_col()
            .when_some(gap.filter(|_| !shared_frame), |column, gap| column.gap(gap))
            .size_full()
            .children(items);
        let root = BaseAccordion::new(id.clone()).flex().flex_col();
        let root = if shared_frame {
            root.child(framed_by(
                &container,
                column,
                (line, line_width, sides),
                radius,
                look.line.is_none(),
            ))
        } else {
            root.child(column)
        };
        root.refine_style(&style).into_any_element()
    }
}

/// `content` framed by `container` ([`PartFrame::new`]), inside its line,
/// `sides` ([`frame_sides`]) in from the frame's edge, as a part's content
/// lies inside its stroke (`PartStyle::padding`); where the theme states no
/// line, gpui-component's bordered `Accordion`'s, `line` at `width` with
/// corners of `radius`, drawn round the content.
fn framed_by(
    container: &native_theme::PartStyle,
    content: Div,
    (line, width, sides): (Hsla, Pixels, [Pixels; 4]),
    radius: Pixels,
    upstream_line: bool,
) -> AnyElement {
    let content = if upstream_line {
        content.border(width).border_color(line).rounded(radius)
    } else {
        content
    };
    match PartFrame::new(container, "expander.container") {
        Ok(frame) if upstream_line => frame.w_full().child(content).into_any_element(),
        Ok(frame) => {
            let [top, right, bottom, left] = sides;
            frame
                .w_full()
                .pt(top)
                .pr(right)
                .pb(bottom)
                .pl(left)
                .child(content)
                .into_any_element()
        }
        Err(_) => content.into_any_element(),
    }
}

/// The frame of an open item's `content`, rounded below as the frame round
/// the item, `corners` ([`inner_corners`]), where it lies at its foot
/// (`at_bottom`), with the part it draws; as it is stated where a line
/// stands in the way of a round corner.
fn content_frame(
    content: &native_theme::PartStyle,
    corners: [f32; 4],
    at_bottom: bool,
) -> Option<(PartFrame, native_theme::PartStyle)> {
    let [_, _, right, left] = corners.map(|radius| Some(radius).filter(|_| at_bottom));
    super::list_row::meeting(content.clone(), [0.0; 4], [None, None, right, left])
        .and_then(|part| Ok((PartFrame::new(&part, CONTENT_HOME)?, part)))
        .or_else(|_| PartFrame::new(content, CONTENT_HOME).map(|frame| (frame, content.clone())))
        .ok()
}

/// The radii of the corners inside the frame [`framed_by`] draws, top left,
/// top right, bottom right, bottom left: its corners' (`upstream_line`: all
/// `radius`) less its line, `sides` wide.
fn inner_corners(
    container: &native_theme::PartStyle,
    sides: [Pixels; 4],
    radius: Pixels,
    upstream_line: bool,
) -> [f32; 4] {
    let outer = if upstream_line {
        [f32::from(radius); 4]
    } else if container.stated.contains(PartStated::CORNERS) {
        super::ring_corners(&container.corners, "expander.container.corners").unwrap_or_default()
    } else {
        [0.0; 4]
    };
    let [top, right, bottom, left] = sides.map(f32::from);
    let [top_left, top_right, bottom_right, bottom_left] = outer;
    [
        top_left - top.max(left),
        top_right - top.max(right),
        bottom_right - bottom.max(right),
        bottom_left - bottom.max(left),
    ]
    .map(|radius| radius.max(0.0))
}

/// `parts`, a title row's looks, rounded at the corners it touches of the
/// frame round it, `corners` ([`inner_corners`]): the upper ones where
/// `top`, the lower ones where `bottom`.
fn within_corners(parts: &FrameParts, corners: [f32; 4], top: bool, bottom: bool) -> FrameParts {
    let [top_left, top_right, bottom_right, bottom_left] = corners.map(Some);
    let outer = [
        top_left.filter(|_| top),
        top_right.filter(|_| top),
        bottom_right.filter(|_| bottom),
        bottom_left.filter(|_| bottom),
    ];
    let met = |part: &native_theme::PartStyle| {
        super::list_row::meeting(part.clone(), [0.0; 4], outer).unwrap_or_else(|_| part.clone())
    };
    FrameParts {
        rest: met(&parts.rest),
        hovered: met(&parts.hovered),
        pressed: met(&parts.pressed),
    }
}

/// The width of the frame's line on each side, top, right, bottom, left,
/// that [`framed_by`] lays the content inside: gpui-component's `width` on
/// every side where the theme states no line (`upstream_line`), else the
/// sides of `container`'s stroke as they are drawn at `scale`
/// ([`line_room`](super::frame::line_room)), none where it draws no frame.
fn frame_sides(
    container: &native_theme::PartStyle,
    width: Pixels,
    upstream_line: bool,
    scale: f32,
) -> [Pixels; 4] {
    if upstream_line {
        return [width; 4];
    }
    if PartFrame::new(container, "expander.container").is_err() {
        return [px(0.); 4];
    }
    super::button::bands_inside(container, "expander.container")
        .map(|band| px(super::frame::line_room(band.unwrap_or_default(), scale)))
}

/// An absolute, invisible box laid over an item, reaching `edges` (top,
/// right, bottom, left) out past its padding box, that hands `observer` its
/// bounds as `part`'s.
fn item_bounds(part: Part, observer: &PartBounds, edges: [Pixels; 4]) -> impl IntoElement + use<> {
    let observer = observer.clone();
    let [top, right, bottom, left] = edges;
    gpui::canvas(
        move |bounds, window, cx| observer(part, bounds, window, cx),
        |_, (), _, _| {},
    )
    .absolute()
    .top(px(-f32::from(top)))
    .right(px(-f32::from(right)))
    .bottom(px(-f32::from(bottom)))
    .left(px(-f32::from(left)))
}

/// The arrow's colours, a closed item's and an open one's, each at rest and
/// with the pointer on the title row: `look`'s, or `own` where the theme
/// states none, and open the one the theme states with OPEN
/// (`expander.arrow(OPEN).color`), where it states one.
pub(super) fn arrow_colours(
    r: &native_theme::ResolvedTheme,
    look: &ExpanderLook,
    state: WidgetState,
    own: Hsla,
) -> [[Hsla; 2]; 2] {
    let (e, dim) = (&r.expander, Dim::of(r));
    let open = |state: WidgetState, closed: Hsla| {
        let open = state | WidgetState::OPEN;
        let arrow = dim.icon_beside(open, |s| e.arrow(s), |s| e.header_label(s));
        let colour = arrow
            .from_state
            .contains(IconStated::COLOR)
            .then(|| crate::icon_color(&arrow));
        stated(colour, "expander.arrow(OPEN).color").unwrap_or(closed)
    };
    let rest = look.arrow.unwrap_or(own);
    let hovered = look.arrow_hovered.unwrap_or(rest);
    let pointed = under_pointer(state, disabled_answers(r));
    [[rest, hovered], [open(state, rest), open(pointed, hovered)]]
}

/// The box that reports `part`'s bounds to `parts`, where one is given.
fn observed(parts: &Option<PartBounds>, part: Part) -> Option<impl IntoElement + use<>> {
    parts
        .as_ref()
        .map(|observer| part_bounds(part, observer, px(0.)))
}

/// The debug selector of the box laid over a focused title, the title's
/// own, whose line its item paints under it
/// ([`Underline`](super::underline::Underline), native-theme
/// `FocusKind::Underline`: kde-breeze's, kde-more.md K201).
pub(crate) const EXPANDER_FOCUS_UNDERLINE_SELECTOR: &str = "native-expander-focus-underline";

impl ExpanderLook {
    /// Where the focused title row draws no focus indicator of the theme's,
    /// its home: the row draws its own ring, `expander.header(FOCUSED).focus`
    /// ([`RingHomes::EXPANDER`](super::RingHomes::EXPANDER)), or the line
    /// under its title where that is an underline, and none where the theme
    /// states none for it, which is reported here at
    /// `expander.header(FOCUSED).focus`, or states one the theme-drawn
    /// controls cannot draw ([`part_ring_unmapped`](super::part_ring_unmapped);
    /// of an underline, a stroke stated per side). `None` where it draws the
    /// stated one, or the theme states that the row has none.
    #[must_use]
    pub fn ring_unmapped(r: &native_theme::ResolvedTheme) -> Option<crate::Unmapped> {
        let header = r.expander.header(WidgetState::FOCUSED);
        if !header.stated.contains(native_theme::PartStated::FOCUS) {
            return Some(crate::Unmapped("expander.header(FOCUSED).focus"));
        }
        if let Some((f, homes)) = super::part_focus(r, &header, super::RingHomes::EXPANDER)
            && f.kind == native_theme::FocusKind::Underline
        {
            return match f.stroke {
                native_theme::Stroke::None | native_theme::Stroke::Uniform { .. } => None,
                _ => Some(crate::Unmapped(homes.stroke)),
            };
        }
        super::part_ring_unmapped(r, &header, super::RingHomes::EXPANDER)
    }
}
