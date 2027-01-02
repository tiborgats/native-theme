//! A menu's panel and a menu bar in the theme's look, on `iced_aw`'s
//! `Menu` and `MenuBar`, which keep opening, closing and placing the menus:
//! [`panel`] lays out [`Entry`]s, [`bar`] a row of titles, each opening a
//! panel, and [`context`] a context menu on `iced_aw`'s `ContextMenu`. The rows, separators and headings are the crate's own: each row
//! draws `menu.item`, `menu.item_label`, `menu.shortcut`, `menu.icon` and
//! `menu.submenu_arrow` in its state (at rest, hovered, pressed, disabled),
//! a check box or radio button where it is checkable, and the first entry
//! drawn of a menu paints the panel, its shadow with it (spec I9).

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use iced_aw::menu::{Item, Menu, MenuBar};
use iced_core::layout::{self, Layout};
use iced_core::text;
use iced_core::time::Instant;
use iced_core::widget::{self, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Padding, Pixels, Point,
    Rectangle, Shell, Size, Theme, Vector, Widget, alignment, image, keyboard, mouse, overlay,
    renderer, svg, touch, window,
};
use native_theme::fonts::{
    MnemonicAction, MnemonicItem, MnemonicKey, MnemonicLineHost, MnemonicTarget,
};
use native_theme::{
    Corners, Direction, IconStated, MenuCheckStyle, PartStated, PartStyle, ResolvedTheme,
    TextStated, WidgetState,
};

use super::appear::Comings;
use super::appear::unroll::{self, Cut, Opening, opens_down};
use super::button::{Button, Icon, Opens};
use super::checkbox::{
    Control, IndicatorFades, ToggleLook, draw_indicator, fade_needs_window, toggle_look,
};
use super::drop_down::bounding::{advance, natural_width, whole_advance};
use super::drop_down::{in_panel_corners, menu_panel};
use super::linger::{Linger, Lingers};
use super::mark::{MarkPaint, Turn, Written, as_check_box};
use super::marked::{Marks, Place, TextLook};
#[cfg(test)]
use super::marked::{certain_columns, draw_qt_line};
use super::mnemonic::held::{AltHeld, alt_delay};
use super::mnemonic::mnemonic_key;
use super::paint_margin::PaintMargin;
use super::row::{Dim, menu_row_height, part_opacity, pointed};
use super::scroll::reaches_disabled;
use super::text_field::{state_mut, state_of};
use crate::fade::{PartFade, PartMoves};
use crate::mapping::styles::shown::Shown;
use crate::opacity::{ink, with_opacity};
use crate::paint::form::Form;
use crate::paint::{Look, PenAt, paint_iced_shadow, paint_part, pen_drawn};
use crate::toolkit::styles::{composite_over, flat_label, in_state, painted};
use crate::{Mapped, padding_of, radius_of, state_fill_of, state_text_color_of, text_color_of};
use branches::{Branch, Build, Since, Waited, branch_place};
use leave::{Drawings, Kept, Motions};
use press::Press;
use scrolled::{Scroll, ScrolledRows, Scrollers};
use toward::toward;

mod branches;
mod gtk;
mod keys;
mod leave;
mod lit;
mod press;
mod scrolled;
mod toward;
mod winui;

/// The padding `iced_aw` gives a menu's panel round its rows where the
/// application sets none: `Padding::new(5.0)` in `Menu::new` (iced_aw
/// 0.14.1 `src/widget/menu/menu_tree.rs`), which it keeps in no constant.
const AW_MENU_PADDING: f32 = 5.0;

/// What a checkable row shows: a check box, checked or not, or a radio
/// button, selected or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckKind {
    /// A check box, checked where `true`.
    Check(bool),
    /// A radio button, selected where `true`.
    Radio(bool),
}

impl CheckKind {
    /// The control the mark is of.
    fn control(self) -> Control {
        match self {
            Self::Check(_) => Control::Checkbox,
            Self::Radio(_) => Control::Radio,
        }
    }

    fn checked(self) -> bool {
        match self {
            Self::Check(on) | Self::Radio(on) => on,
        }
    }
}

/// One entry of a menu: a row, a separator ([`separator`]) or a heading
/// ([`section`]).
pub struct Entry<'a, Message, Renderer> {
    kind: Kind<'a, Message, Renderer>,
    id: Option<widget::Id>,
    renderer: Marker<'a, Renderer>,
}

/// What [`Entry`] holds of its lifetime and renderer: its submenu's.
type Marker<'a, Renderer> = PhantomData<(&'a (), fn() -> Renderer)>;

/// A menu bar's menu: its title and its entries.
type Titled<'a, Message, Renderer> = (
    Element<'a, Message, Theme, Renderer>,
    Vec<Entry<'a, Message, Renderer>>,
);

enum Kind<'a, Message, Renderer> {
    Row(Row<'a, Message, Renderer>),
    Separator,
    Section(String),
}

struct Row<'a, Message, Renderer> {
    label: String,
    marks: Option<Marks>,
    icon: Option<Icon>,
    shortcut: Option<String>,
    check: Option<CheckKind>,
    on_press: Option<Message>,
    submenu: Vec<Entry<'a, Message, Renderer>>,
}

impl<Message, Renderer> Entry<'_, Message, Renderer> {
    /// A row showing `label` read as KDE's Qt reads a label with
    /// mnemonics, as [`Self::new`] otherwise: `&x` marks x, the first mark
    /// its key, and `&&` is a literal `&`; the marks are not shown
    /// (kde-more.md K257, K599 to K602). Where the theme states a mnemonic
    /// mode (`typography.mnemonic_underline`) the marked characters are
    /// underlined as it says and, in a [`mnemonic_bar`]'s or a [`bar`]'s
    /// open menu, the key triggers the row, or opens its submenu with the
    /// submenu's first row current (K580, K591, K642); where it states
    /// none, no line shows and no key reacts.
    #[must_use]
    pub fn mnemonic(r: &ResolvedTheme, label: &str) -> Self {
        let (shown, marks) = Marks::read(label);
        let mut entry = Self::new(r, &shown);
        if let Kind::Row(row) = &mut entry.kind {
            row.marks = Some(marks);
        }
        entry
    }

    /// A row showing `label` on one line, for a menu of the theme `_r`
    /// ([`panel`] reads the theme): disabled until
    /// [`Self::on_press_maybe`] gives it a message or [`Self::submenu`] a
    /// menu.
    #[must_use]
    pub fn new(_r: &ResolvedTheme, label: &str) -> Self {
        Self {
            kind: Kind::Row(Row {
                label: label.to_owned(),
                marks: None,
                icon: None,
                shortcut: None,
                check: None,
                on_press: None,
                submenu: Vec::new(),
            }),
            id: None,
            renderer: PhantomData,
        }
    }

    /// The entry's id, which an operation over the open menu finds: a
    /// row's or a heading's box, or a separator's line, as a container of
    /// that id, and in it a row's label and shortcut, each as a text in
    /// its line box.
    #[must_use]
    pub fn id(mut self, id: widget::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// The row's icon, drawn before its label; every row of a menu one of
    /// whose rows has an icon keeps the icon's room.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.icon = Some(icon);
        }
        self
    }

    /// The row's key binding, drawn at its trailing end.
    #[must_use]
    pub fn shortcut(mut self, shortcut: &str) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.shortcut = Some(shortcut.to_owned());
        }
        self
    }

    /// A check box or a radio button on the row, `None` for none.
    #[must_use]
    pub fn check(mut self, check: Option<CheckKind>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.check = check;
        }
        self
    }

    /// The message a click on the row publishes; `None` leaves a row with
    /// no submenu disabled.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.on_press = message;
        }
        self
    }

    /// The menu the row opens, its arrow drawn at the row's trailing end.
    #[must_use]
    pub fn submenu(mut self, entries: Vec<Self>) -> Self {
        if let Kind::Row(row) = &mut self.kind {
            row.submenu = entries;
        }
        self
    }
}

/// A separator between a menu's rows, for a menu of the theme `_r`.
#[must_use]
pub fn separator<'a, Message, Renderer>(_r: &ResolvedTheme) -> Entry<'a, Message, Renderer> {
    Entry {
        kind: Kind::Separator,
        id: None,
        renderer: PhantomData,
    }
}

/// A heading of a menu's next rows: `label` in `menu.section_label`, then
/// the separator's line after it, for a menu of the theme `_r`.
#[must_use]
pub fn section<'a, Message, Renderer>(
    _r: &ResolvedTheme,
    label: &str,
) -> Entry<'a, Message, Renderer> {
    Entry {
        kind: Kind::Section(label.to_owned()),
        id: None,
        renderer: PhantomData,
    }
}

/// A row's states, by index: at rest, hovered, pressed (asked alone: a
/// query of `HOVER` and `PRESSED` would take a `HOVER` rule's values as
/// the pressed row's), disabled.
const STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::DISABLED,
];

/// Where a menu's row states its motion.
const ITEM_MOTION: (&str, &str) = ("menu.item(NONE).transition", "menu.item(NONE).fades");

/// What a menu's entries draw, read once from the theme ([`menu_look`]).
pub(crate) struct MenuLook {
    /// The row's part by state ([`STATES`]), rounded by `menu.item`'s
    /// corners, else `menu.panel(NONE)`'s.
    rows: [Look; 4],
    /// How a row's box goes from one of them to the next.
    moves: Option<PartMoves>,
    /// The label's, the shortcut's, the icon's and the arrow's colour by
    /// state, each where stated.
    labels: [Option<Color>; 4],
    shortcuts: [Option<Color>; 4],
    icons: [MarkPaint; 4],
    arrows: [MarkPaint; 4],
    /// What dims a disabled row's label, its mark and its icon.
    dim: Dim,
    /// What dims its shortcut: the label's where the theme states no colour
    /// of its own for it.
    shortcut_dim: Dim,
    label: TextLook,
    /// The shortcut's text: `menu.shortcut(NONE)`'s size, line and face
    /// where stated, the label's where not.
    shortcut: TextLook,
    /// The room between a row's place and its content: inside the margin,
    /// `menu.item(NONE).padding`'s stated sides, iced's button padding on
    /// the others.
    padding: Padding,
    /// `menu.item(NONE).margin`: how far a row's box stands from its place.
    margin: PaintMargin,
    /// The height of a row's place, `menu.item(NONE)`'s (`max_size[1]`) and
    /// least height with its margin above and below.
    height: [Option<f32>; 2],
    text_scale: f32,
    /// The space before a submenu's arrow, `layout.widget_gap`.
    gap: Option<f32>,
    /// The least space between the label and the shortcut:
    /// `menu.shortcut_gap` (kde-breeze 3, K902), else `layout.widget_gap`.
    shortcut_gap: Option<f32>,
    /// The rows' trailing padding in a menu with no shortcut:
    /// `menu.trailing_padding_without_shortcuts` (kde-breeze 14, K902),
    /// else the item's.
    bare_trailing: Option<f32>,
    /// The width an icon and a check add to every row, `menu.width_columns`,
    /// where the theme states the rows' width ([`Self::stated_rows`]).
    width_columns: Option<[f32; 2]>,
    icon_size: Option<f32>,
    icon_gap: f32,
    arrow: Option<Written>,
    arrow_size: Option<f32>,
    check_style: Option<MenuCheckStyle>,
    check_column: Option<[f32; 2]>,
    label_inset: Option<f32>,
    arrow_column: Option<[f32; 2]>,
    /// The check box's and the radio button's looks, the check mark
    /// `menu.check_shape` where the theme states it.
    toggles: (ToggleLook, ToggleLook),
    /// The mark that stands alone in a checked row (`menu.check_style`
    /// `Mark`), at `menu.check`'s size and stroke width, the check box's
    /// mark's where it states none.
    check: Option<Written>,
    /// Its paint by the row's state: `menu.check`'s colour, else the row's
    /// text's; a stated one that is alike enabled and disabled at
    /// `colors.disabled_opacity` in a disabled row.
    checks: [MarkPaint; 4],
    /// The opaque colour under a disabled row's box, which is faded over it;
    /// `None` where the panel's fill is unstated or translucent.
    disabled_ground: Option<Color>,
    /// The panel's side padding (`menu.panel(NONE)`, else `popover.panel`'s,
    /// as the 0.8.0 spec's §5 keeps it) and its line, left and right, which
    /// each entry insets itself by; on a side neither states,
    /// [`AW_MENU_PADDING`].
    inset: [f32; 2],
    /// The panel's top and bottom padding (`menu.panel(NONE)`, else
    /// `popover.panel`'s) and its line, which `iced_aw` pads the panel by; on
    /// a side neither states, [`AW_MENU_PADDING`].
    pub(crate) vertical: [f32; 2],
    separator: SeparatorLook,
    section: SectionLook,
    /// The panel's shadows and corners alone, which the panel is painted
    /// with ([`paint_panel`]); `None` where the theme states no shadow,
    /// `iced_aw`'s own then.
    shadow: Option<Look>,
    /// How far inside the panel's edge its line's centre lies, where the
    /// theme states it (`PartStyle::stroke_inset`).
    panel_inset: Option<f32>,
    /// What the panel's line and corners are where iced's border has no form
    /// for them.
    panel_form: Form,
    /// The panel's fill where it is a gradient, which that style's source
    /// holds the middle colour of.
    panel_shown: Shown,
    /// What `iced_aw`'s style reads from the theme: a menu paints its
    /// panel's fill and line as that style gives them ([`paint_panel`]).
    source: crate::toolkit::styles::aw::MenuSource,
    submenu_offset: Option<[f32; 2]>,
    /// The context's direction is right to left: a row's parts stand from
    /// its right edge, and a bar's first title is at its right.
    rtl: bool,
    /// When a mnemonic's line shows, `typography.mnemonic_underline`;
    /// mnemonics take no key where unstated.
    mnemonic: Option<native_theme::MnemonicUnderline>,
    /// How long Alt is held before that line shows ([`alt_delay`]).
    alt_delay: Option<Duration>,
    /// `layout.popup_placement`: how a menu, a window of its own, is put on
    /// the device grid ([`crate::scale::on_window`]).
    popup_placement: Option<native_theme::PopupPlacement>,
    /// `layout.context_menu_dismissal`: what a press outside an open
    /// context menu does ([`context`] alone reads it).
    context_menu_dismissal: Option<native_theme::ContextMenuDismissal>,
    /// `menu.label_centring` `OddPixelBelow`: a label's line on whole
    /// pixels in the row ([`TextLook::entry_middle`]).
    whole_label: bool,
    /// `menu.interaction` `QMenu`: the bar's and the menus' keys, their
    /// mnemonic letters, the bar's keyboard focus and an empty title held
    /// lit run as KDE's (K555 to K578, K629 to K636, K642); else the menus
    /// take the keys of [`Self::rule`], and without one only what
    /// `iced_aw`'s take, its context menu closing at Escape.
    qt_keys: bool,
    /// `menu.interaction`, whose keys [`keys::act`] has where they are not
    /// Qt's; under `GtkPopoverMenu` the menus stay while the pointer is off
    /// them, until a press (GN-84.8).
    rule: Option<native_theme::MenuInteraction>,
    /// `menu.page_scroll`.
    page_scroll: Option<f32>,
    /// The rings of a row and of a bar's title that has the focus a key
    /// gave, under `WinUiMenuFlyout` ([`winui::rings`]), and the title's
    /// under `GtkPopoverMenu`; no other rule draws one.
    rings: [Option<crate::RingLook>; 2],
    /// What a menu and a submenu come and go by ([`Motions`]).
    comings: [Comings; 2],
    /// `timings.menu_linger_ms`: how long the first menu stays after a click
    /// ran a row, its own or an open submenu's, which goes at once; none
    /// where unstated.
    linger: Option<Duration>,
}

/// A separator's look: its line's colour and height and its margins, top,
/// right, bottom and left.
struct SeparatorLook {
    fill: Option<Color>,
    line: f32,
    margin: [f32; 4],
}

/// A heading's look.
struct SectionLook {
    text: TextLook,
    color: Option<Color>,
    /// Inside the item's width, top, right, bottom and left.
    padding: [f32; 4],
    min_height: Option<f32>,
    gap: f32,
}

/// The sides of `part`'s padding it states, `own`'s on the others.
fn stated_sides(part: &PartStyle, own: Padding) -> Padding {
    let [top, right, bottom, left] = padding_of(part);
    Padding {
        top: top.unwrap_or(own.top),
        right: right.unwrap_or(own.right),
        bottom: bottom.unwrap_or(own.bottom),
        left: left.unwrap_or(own.left),
    }
}

/// The sides of `part`'s margin it states, none on the others.
fn stated_margin(part: &PartStyle) -> [f32; 4] {
    let side = |flag: PartStated, value: f32| {
        if part.stated.contains(flag) && value.is_finite() {
            value
        } else {
            0.0
        }
    };
    [
        side(PartStated::MARGIN_TOP, part.margin.top),
        side(PartStated::MARGIN_RIGHT, part.margin.right),
        side(PartStated::MARGIN_BOTTOM, part.margin.bottom),
        side(PartStated::MARGIN_LEFT, part.margin.left),
    ]
}

/// `iced_aw`'s own menu style at rest, for the values the theme leaves
/// unstated.
fn aw_own() -> iced_aw::style::menu_bar::Style {
    iced_aw::style::menu_bar::primary(&Theme::Light, iced_aw::style::Status::Active)
}

/// [`MenuLook`] of the theme `r`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part, a check box or a
/// radio button in a form the painter cannot draw, or a
/// `menu.trailing_padding_without_shortcuts` or `menu.width_columns` that is
/// not of lengths of 0 or more.
pub(crate) fn menu_look(r: &ResolvedTheme) -> Mapped<MenuLook> {
    let m = &r.menu;
    let row = |state: WidgetState, home: &'static str| {
        Look::of(&in_panel_corners(m, m.item(state)), home, None)
    };
    let rows = [
        row(WidgetState::NONE, "menu.item(NONE)")?,
        row(WidgetState::HOVER, "menu.item(HOVER)")?,
        row(WidgetState::PRESSED, "menu.item(PRESSED)")?,
        row(WidgetState::DISABLED, "menu.item(DISABLED)")?,
    ];
    let source = crate::mapping::styles::aw::menu_source(r)?;
    let [_, _, _, disabled_row] = &rows;
    let disabled_ground = source.panel.filter(|panel| panel.a >= 1.0).map(|panel| {
        disabled_row
            .fill()
            .map_or(panel, |fill| composite_over(fill, panel))
    });
    let mut toggles = (
        toggle_look(r, Control::Checkbox)?,
        toggle_look(r, Control::Radio)?,
    );
    if let (Some(shape), [check, _]) = (&m.check_shape, &mut toggles.0.marks) {
        let style = r.checkbox.checkmark(WidgetState::CHECKED);
        *check = Written::of(shape, &style, Turn::Down).ok();
    }
    let check = (m.check_shape.as_ref().or(r.marks.check.as_ref())).and_then(|shape| {
        let style = as_check_box(r, &m.check(WidgetState::CHECKED));
        Written::of(shape, &style, Turn::Down).ok()
    });
    let mut checks = STATES.map(|q| MarkPaint::of(&m.check(WidgetState::CHECKED | q)));
    let [rest, _, _, off] = &mut checks;
    if off.color.is_some() && off == rest {
        *off = off.dimmed(Some(r.colors.disabled_opacity));
    }
    if disabled_ground.is_none() {
        fade_needs_window(&toggles.0)?;
        fade_needs_window(&toggles.1)?;
    }
    let own = aw_own();
    let line = source.frame_width.unwrap_or(own.menu_border.width);
    let [top, right, bottom, left] = padding_of(&m.panel(WidgetState::NONE));
    // Where the menu's panel states no padding, the popover's insets its
    // items, as 0.7.2 inset them (docs/archive/v0.8.0-spec.md §5, the note
    // on the menu's popup frame and `menu.panel_padding_*`).
    let [p_top, p_right, p_bottom, p_left] = padding_of(&r.popover.panel);
    let side = |panel: Option<f32>, popup: Option<f32>| match panel.or(popup) {
        Some(pad) => pad + line,
        None => AW_MENU_PADDING,
    };
    let separator_part = m.separator(WidgetState::NONE);
    let separator = SeparatorLook {
        fill: crate::fill_of(&separator_part, "menu.separator(NONE).fill")?,
        line: separator_part.min_size[1]
            .filter(|h| h.is_finite() && *h >= 0.0)
            .unwrap_or(r.separator.thickness),
        margin: stated_margin(&separator_part),
    };
    let item = m.item(WidgetState::NONE);
    let padding = stated_sides(&item, iced_widget::button::DEFAULT_PADDING);
    let margin = PaintMargin::of(&item);
    let [above, right_of, below, left_of] = margin.sides();
    let section = match &m.section {
        Some(s) => SectionLook {
            text: TextLook::of(r, &m.section_label),
            color: text_color_of(&m.section_label),
            padding: [
                s.padding.top,
                s.padding.right,
                s.padding.bottom,
                s.padding.left,
            ],
            min_height: Some(s.min_height),
            gap: s.gap,
        },
        None => SectionLook {
            text: TextLook::of(r, &m.section_label),
            color: text_color_of(&m.section_label),
            padding: [
                padding.top,
                separator.margin[1],
                padding.bottom,
                separator.margin[3],
            ],
            min_height: item.min_size[1],
            gap: separator.margin[3],
        },
    };
    let shadow = {
        let panel = m.panel(WidgetState::NONE);
        let from = if panel.stated.contains(PartStated::SHADOWS) {
            Some(panel)
        } else if r.popover.panel.stated.contains(PartStated::SHADOWS) {
            Some(r.popover.panel.clone())
        } else {
            None
        };
        match from {
            Some(mut part) => {
                let radius = source
                    .frame_radius
                    .unwrap_or(own.menu_border.radius.top_left);
                part.corners = Corners::uniform(radius);
                part.stated = PartStated::CORNERS | PartStated::SHADOWS;
                let look = Look::of(&part, "menu.panel(NONE).shadows", None)?;
                look.has_shadows().then_some(look)
            }
            None => None,
        }
    };
    let icon = m.icon(WidgetState::NONE);
    let arrow_style = m.submenu_arrow(WidgetState::NONE);
    let sized =
        |stated: bool, size: f32| Some(size).filter(|s| stated && s.is_finite() && *s > 0.0);
    let label = TextLook::of(r, &m.item_label(WidgetState::NONE));
    let rtl = r.context.direction == Direction::Rtl;
    let off = WidgetState::DISABLED;
    let dim = Dim::of(r, off, |state| m.item_label(state), |state| m.icon(state));
    let shortcut_dim = if text_color_of(&m.shortcut(off)).is_some() {
        Dim::of(r, off, |state| m.shortcut(state), |state| m.icon(state))
    } else {
        dim
    };
    let bare_trailing = match m.trailing_padding_without_shortcuts {
        Some(room) if !(room.is_finite() && room >= 0.0) => {
            return Err(crate::Unmapped("menu.trailing_padding_without_shortcuts"));
        }
        room => room,
    };
    let width_columns = match m.width_columns {
        Some(rooms) if !rooms.iter().all(|room| room.is_finite() && *room >= 0.0) => {
            return Err(crate::Unmapped("menu.width_columns"));
        }
        rooms => rooms,
    };
    Ok(MenuLook {
        rows,
        moves: PartMoves::of(r, ITEM_MOTION, STATES, |state| m.item(state)),
        labels: STATES.map(|q| text_color_of(&m.item_label(q))),
        shortcuts: STATES.map(|q| text_color_of(&m.shortcut(q))),
        icons: STATES.map(|q| MarkPaint::of(&m.icon(q))),
        dim,
        shortcut_dim,
        arrows: STATES.map(|q| MarkPaint::of(&m.submenu_arrow(q))),
        label,
        shortcut: TextLook::stated_over(r, &m.shortcut(WidgetState::NONE), label),
        padding: Padding {
            top: padding.top + above,
            right: padding.right + right_of,
            bottom: padding.bottom + below,
            left: padding.left + left_of,
        },
        margin,
        height: [item.max_size[1], item.min_size[1]].map(|h| h.map(|h| h + above + below)),
        text_scale: r.context.text_scale,
        gap: r.layout.widget_gap,
        shortcut_gap: m.shortcut_gap.or(r.layout.widget_gap),
        bare_trailing,
        width_columns,
        icon_size: sized(icon.stated.contains(IconStated::SIZE), icon.size),
        icon_gap: m.icon_text_gap,
        arrow: (m.submenu_arrow_shape.as_ref().or(r.marks.arrow.as_ref())).and_then(|shape| {
            let turn = if rtl { Turn::Left } else { Turn::Right };
            Written::of(shape, &arrow_style, turn).ok()
        }),
        arrow_size: sized(
            arrow_style.stated.contains(IconStated::SIZE),
            arrow_style.size,
        ),
        check_style: m.check_style,
        check_column: m.check_column,
        label_inset: m.label_inset,
        arrow_column: m.arrow_column,
        toggles,
        check,
        checks,
        disabled_ground,
        inset: [side(left, p_left), side(right, p_right)],
        vertical: [side(top, p_top), side(bottom, p_bottom)],
        separator,
        section,
        shadow,
        panel_inset: crate::paint::stroke_inset_of(
            &m.panel(WidgetState::NONE),
            "menu.panel(NONE).stroke_inset",
        )?,
        panel_form: Form::of(&menu_panel(r)),
        panel_shown: Shown::of(&m.panel(WidgetState::NONE)),
        source,
        submenu_offset: m.submenu_offset,
        rtl,
        mnemonic: r.typography.mnemonic_underline,
        alt_delay: alt_delay(r),
        popup_placement: r.layout.popup_placement,
        context_menu_dismissal: r.layout.context_menu_dismissal,
        whole_label: matches!(
            m.label_centring,
            Some(native_theme::WholePixelCentring::OddPixelBelow)
        ),
        qt_keys: matches!(m.interaction, Some(native_theme::MenuInteraction::QMenu)),
        rule: m.interaction,
        page_scroll: scrolled::page_scroll(r),
        rings: match m.interaction {
            Some(native_theme::MenuInteraction::WinUiMenuFlyout) => winui::rings(r)?,
            Some(native_theme::MenuInteraction::GtkPopoverMenu) => {
                let [_, title] = winui::rings(r)?;
                [None, title]
            }
            _ => [None, None],
        },
        comings: Comings::menus(r),
        linger: (r.timings.menu_linger_ms).map(|ms| Duration::from_millis(ms.into())),
    })
}

/// The texts of one entry, which the menu's width is measured from.
#[derive(Clone, Debug)]
enum Texts {
    Row {
        label: String,
        shortcut: Option<String>,
    },
    Separator,
    Section(String),
}

/// What the entries of one menu share: what they are, the menu's width,
/// each entry's height as laid out, and the entry drawn last with how far
/// the panel laid as a window moved and widened the rows ([`Shift`]).
struct Shared {
    texts: Vec<Texts>,
    icons: bool,
    checks: bool,
    submenus: bool,
    width: Option<f32>,
    heights: Vec<f32>,
    /// The index of the entry drawn last and the foot of its node: an
    /// entry that is not the next one, laid out at or below that foot, is
    /// the first of a frame, as a menu draws its entries top down and one
    /// after another; so is the next one where a scroll moved the slice
    /// drawn past the last frame's, as it lies above that foot then.
    last: Option<(usize, f32)>,
    /// The rows' move and widening as last drawn, which a press and the
    /// pointer are tested against; none before a draw.
    shift: Option<Shift>,
    /// How many menus lie above this one: 0 for a title's.
    depth: usize,
    /// The row of the menu above whose submenu a bar's menu is; none for a
    /// title's, and for a context menu's, which knows its own
    /// ([`branches::Branch`]).
    opener: Option<usize>,
    /// The padding `iced_aw` gives the menu above and below its entries.
    pad: [f32; 2],
    /// The room above the first entry inside its node
    /// ([`MenuLook::submenu_top`]).
    lead: f32,
    /// Where a bar's rows record themselves as drawn, for its wait
    /// ([`Delayed`]), and where the bar records the menu's entries' box.
    spots: Option<Spots>,
}

/// What a bar's open menus record as they are drawn: each row, each
/// open menu's entries' box as `iced_aw` laid it out, by depth, each open
/// menu's panel as drawn, laid as a window, by depth, and how far that
/// moved it from where `iced_aw` laid it, whether the menu's panel is
/// painted yet in the frame, and each entry's item box as laid out and as
/// drawn, with its menu's depth; and what the bar's overlay tells the rows
/// of a press and a release ([`Delayed`]): the press held ([`Press`]), which
/// is the menu's own state's, the depth of the menu whose row under the
/// pointer acts on the release being handed on, and whether a row acted on
/// it. And which row opened each open submenu, by its menu's depth, while
/// the overlay asks for it ([`Delayed::opener`]), and of the frame being
/// drawn the depth of the deepest open menu under the pointer and the row
/// whose submenu waits to close. And the row the keys made current in each
/// open menu, by depth, while the keys lead ([`Keyed`]), and the row a key
/// triggers, by its menu's depth and its index. And WinUI's focused row
/// ([`winui`]). And what is cut off each open menu while it unrolls, by
/// depth, and its opacity while it fades in ([`Motions::drawn`]), and where
/// the menus leave what they draw, for the time a frame is drawn
/// ([`Motions::drawings`]). And, recorded as a bar's submenus are laid out,
/// the row each one opened from, by its depth ([`Shared::opener`]).
#[derive(Default)]
struct Record {
    /// Whether Alt is held, which shows a mnemonic's line under
    /// `MnemonicUnderline::WhileAltHeld` (kde-more.md K593).
    alt: bool,
    keyed: Option<Vec<Option<usize>>>,
    trigger: Option<(usize, usize)>,
    rows: Vec<Spot>,
    panels: Vec<Option<Rectangle>>,
    menus: Vec<Option<Rectangle>>,
    moves: Vec<Option<Shift>>,
    painted: Vec<bool>,
    items: Vec<Placed>,
    press: Press,
    release: Option<usize>,
    acted: bool,
    openers: Option<Vec<(usize, Rectangle)>>,
    /// Whether a title of the bar is on its way to another look and asked for
    /// the next frame.
    titles_move: bool,
    /// Where the window's pointer is, which the rows are drawn by.
    pointer: mouse::Cursor,
    pointed: Option<usize>,
    waiting: Option<Rectangle>,
    focus: Option<winui::FocusedRow>,
    cuts: Vec<Option<Cut>>,
    opacities: Vec<Option<f32>>,
    drawings: Option<Drawings>,
    from: Vec<Option<usize>>,
}

/// A bar's [`Record`], shared by its menus and its overlay.
type Spots = Rc<RefCell<Record>>;

impl Record {
    /// The submenu laid out at `depth` opened from the row at `opener` of the
    /// menu above it.
    fn opened(&mut self, depth: usize, opener: usize) {
        if self.from.len() <= depth {
            self.from.resize(depth.saturating_add(1), None);
        }
        if let Some(from) = self.from.get_mut(depth) {
            *from = Some(opener);
        }
    }

    /// The open menus of a frame about to be drawn, each one's entries' box
    /// in `panels` by depth: each panel as `look` lays it as a window, how
    /// far that moved it, and none painted yet.
    fn lay(&mut self, panels: Vec<Option<Rectangle>>, look: &MenuLook) {
        let laid = windows_of(&panels, look);
        self.panels = panels;
        self.menus = laid
            .iter()
            .map(|laid| laid.map(|(window, _)| window))
            .collect();
        self.moves = (laid.iter())
            .map(|laid| laid.map(|(_, shift)| shift))
            .collect();
        self.painted = vec![false; laid.len()];
    }

    /// The window's pointer `cursor` in a frame, and the deepest of the open
    /// menus `panels` ([`Self::lay`]) as drawn under it.
    fn point(&mut self, panels: &[Option<Rectangle>], look: &MenuLook, cursor: mouse::Cursor) {
        self.pointer = cursor;
        self.pointed = (panels.iter().zip(windows_of(panels, look))).rposition(|(items, laid)| {
            items
                .zip(laid)
                .is_some_and(|(items, (_, shift))| cursor.is_over(shift.shown(items)))
        });
    }

    /// Whether `cursor` is over a row of an open menu, as drawn.
    fn on_row(&self, cursor: mouse::Cursor) -> bool {
        self.rows.iter().any(|spot| cursor.is_over(spot.shown))
    }

    /// `cursor` where `iced_aw` laid out what is drawn under it: in the
    /// deepest open menu as drawn ([`Record::menus`]), moved back by that
    /// menu's move and no farther right than its entries' box as laid out,
    /// whose rows are drawn as much wider as the panel laid as a window;
    /// elsewhere, and before a draw has recorded the menus, as it is. So
    /// `iced_aw` opens the submenu of the row drawn under the pointer, and
    /// a row of a bar's menu meets it where it is laid out.
    fn back(&self, cursor: mouse::Cursor) -> mouse::Cursor {
        let Some(point) = cursor.position() else {
            return cursor;
        };
        let deepest =
            (self.menus.iter()).rposition(|menu| menu.is_some_and(|menu| menu.contains(point)));
        let laid = deepest.and_then(|depth| {
            let shift = self.moves.get(depth).copied().flatten()?;
            let items = self.panels.get(depth).copied().flatten()?;
            let right = (items.x + items.width).next_down();
            Some(Point::new(
                (point.x - shift.moved.x).min(right),
                point.y - shift.moved.y,
            ))
        });
        laid.map_or(cursor, mouse::Cursor::Available)
    }

    /// What `event` does as the release of the left button, as `QMenu` was
    /// read to take it, not measured (the `(KDE K243)` entry of claims
    /// read in Qt's code), `pressed`
    /// the depth of the menu a press of it went down in, which a press
    /// sets and a release takes. The press went down in the deepest open
    /// menu under the pointer. The release goes to the deepest open menu,
    /// or to the one the press went down in where the pointer is over that
    /// one and not over the deepest. A release in another menu than the
    /// press's does nothing; in the press's menu, over an item that
    /// publishes a message it acts on that item, whichever the press went
    /// down on, and closes the menus; over no item (the panel's padding and
    /// line, outside the menu) it closes them without acting; over a
    /// separator, a disabled row or a submenu's row it does nothing. A
    /// release no press in a menu came before does nothing. `iced_aw`
    /// would close the menus at the release after any press on a row that
    /// publishes, wherever the release is, and on the panel's padding not
    /// at all.
    fn release(
        &self,
        pressed: &mut Option<usize>,
        event: &Event,
        cursor: mouse::Cursor,
    ) -> Release {
        let inside = |depth: usize, point: Point| {
            self.menus
                .get(depth)
                .copied()
                .flatten()
                .is_some_and(|panel| panel.contains(point))
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                *pressed = cursor.position().and_then(|point| {
                    (0..self.menus.len())
                        .rev()
                        .find(|depth| inside(*depth, point))
                });
                Release::Keep
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let (Some(down), Some(point), Some(deepest)) = (
                    pressed.take(),
                    cursor.position(),
                    self.menus.iter().rposition(Option::is_some),
                ) else {
                    return Release::Keep;
                };
                let menu = if !inside(deepest, point) && inside(down, point) {
                    down
                } else {
                    deepest
                };
                if menu != down {
                    return Release::Keep;
                }
                let on_item = self
                    .items
                    .iter()
                    .any(|item| item.depth == menu && item.shown.contains(point));
                let acts = self
                    .rows
                    .iter()
                    .any(|spot| spot.depth == menu && spot.acts && spot.shown.contains(point));
                match (on_item, acts) {
                    (false, _) => Release::Close,
                    (true, true) => Release::Act(menu),
                    (true, false) => Release::Keep,
                }
            }
            _ => Release::Keep,
        }
    }
}

/// A row as drawn: its bounds as `iced_aw` laid it out, which tells one
/// row from another and is where `iced_aw` hands the pointer, its box as
/// drawn, which the pointer is tested against, the depth of its menu,
/// whether it opens a submenu and whether it publishes a message; and its
/// index among its menu's entries and whether a key can make it current.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    bounds: Rectangle,
    shown: Rectangle,
    depth: usize,
    submenu: bool,
    acts: bool,
    index: usize,
    enabled: bool,
}

/// An entry's item box as `iced_aw` laid it out and as drawn, and the depth
/// of its menu.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    laid: Rectangle,
    shown: Rectangle,
    depth: usize,
}

/// An entry as one frame draws it: its panel, the box it stands in there and
/// what of it changes with the pointer, the keys and the menu's motions.
#[derive(Clone, Debug)]
struct Picture {
    /// The open menu's panel; `None` before a draw has recorded the menus.
    on: Option<OnPanel>,
    /// The item's box, before it is moved with the panel.
    item: Rectangle,
    /// What shows of the entry, before it is moved with the panel.
    viewport: Rectangle,
    cut: Option<Cut>,
    /// Whether the entry paints the panel, as the first one drawn.
    first: bool,
    row: Option<RowPicture>,
}

/// A row as one frame draws it.
#[derive(Clone, Debug)]
struct RowPicture {
    /// Its state, by its index into [`STATES`].
    at: usize,
    /// Its box on its way to that state ([`RowState::body`]).
    body: Option<Look>,
    /// Whether WinUI's focus ring is round it.
    ringed: bool,
}

/// The panel an entry is drawn on: how far it is moved as a window, its box
/// as one, and its entries' box as laid out.
#[derive(Clone, Copy, Debug)]
struct OnPanel {
    shift: Shift,
    window: Rectangle,
    items: Rectangle,
}

/// `draw`, at `opacity` where it is one a menu fades by.
fn at_opacity(opacity: Option<f32>, draw: impl FnOnce()) {
    match opacity {
        Some(opacity) => with_opacity(opacity, draw),
        None => draw(),
    }
}

/// How far a menu's panel laid as a window (rule WIN) moved its rows from
/// where `iced_aw` laid them, and how much wider it drew them, so that they
/// span the panel inside its side padding and line.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shift {
    moved: Vector,
    wider: f32,
}

impl Shift {
    /// The panel `window` as drawn of the panel `panel` laid out.
    fn of(panel: Rectangle, window: Rectangle) -> Self {
        Self {
            moved: Vector::new(window.x - panel.x, window.y - panel.y),
            wider: window.width - panel.width,
        }
    }

    /// `laid`, a box of the menu as laid out, as drawn: moved, and as much
    /// wider as the panel.
    fn shown(self, laid: Rectangle) -> Rectangle {
        Rectangle {
            x: laid.x + self.moved.x,
            y: laid.y + self.moved.y,
            width: laid.width + self.wider,
            height: laid.height,
        }
    }
}

/// Each of the open menus whose entries' boxes are `panels`, by depth: its
/// panel laid as a window, and how far that moved it ([`panel_of`]).
fn windows_of(panels: &[Option<Rectangle>], look: &MenuLook) -> Vec<Option<(Rectangle, Shift)>> {
    (panels.iter().enumerate())
        .map(|(depth, items)| {
            items.map(|items| {
                let (panel, window) = panel_of(items, look.pads(depth).0, look.popup_placement);
                (window, Shift::of(panel, window))
            })
        })
        .collect()
}

/// The panel round a menu's entries' box `items`, `pad` above and below
/// them as `iced_aw` pads it, and that panel as the theme's `placement`
/// lays a window at the scale stated now ([`crate::scale::on_window`]).
fn panel_of(
    items: Rectangle,
    [above, below]: [f32; 2],
    placement: Option<native_theme::PopupPlacement>,
) -> (Rectangle, Rectangle) {
    let panel = Rectangle {
        y: items.y - above,
        height: items.height + above + below,
        ..items
    };
    (
        panel,
        crate::scale::on_window(panel, crate::scale::current(), placement),
    )
}

/// The panel of a menu of `look` on `window`, its fill and line as
/// `iced_aw`'s style gives them and the theme's shadow, where it states
/// none for a menu or a popover that style's, `iced_aw`'s own, round the
/// panel's corners, in a layer cut to what it paints, and by `cut` while the
/// menu unrolls: a menu reaches out of the viewport `iced_aw` hands its
/// entries, over the bar.
fn paint_panel<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    theme: &Theme,
    look: &MenuLook,
    window: Rectangle,
    cut: Option<Cut>,
) {
    let style =
        crate::toolkit::styles::aw::menu_from(&look.source)(theme, iced_aw::style::Status::Active);
    let shadows = (look.shadow.as_ref()).map_or_else(|| Arc::from([]), Look::shadows);
    let drawn = Look::of_style(
        Some(look.panel_shown.in_place_of(style.menu_background)),
        style.menu_border,
        shadows,
        crate::LineAlign::Inside,
    )
    .with_inset(look.panel_inset)
    .with_form(&look.panel_form, painted(Some(style.menu_background)));
    let own = Some(style.menu_shadow).filter(|own| look.shadow.is_none() && own.color.a > 0.0);
    let reach = crate::paint::painted_bounds(window, &drawn);
    let reach = own.map_or(reach, |own| {
        reach.expand(own.offset.x.abs().max(own.offset.y.abs()) + own.blur_radius)
    });
    unroll::drawn(cut, renderer, window, reach, |renderer| {
        crate::scale::with_widget(window, || {
            if let Some(own) = own {
                paint_iced_shadow(renderer, window, style.menu_border.radius, own);
            }
            paint_part(renderer, window, &drawn);
        });
    });
}

/// Where a row's parts stand, from the item's leading edge.
struct Columns {
    indicator: f32,
    icon: f32,
    text: f32,
}

impl MenuLook {
    /// The row's padding at its leading and at its trailing edge.
    fn sides(&self) -> [f32; 2] {
        if self.rtl {
            [self.padding.right, self.padding.left]
        } else {
            [self.padding.left, self.padding.right]
        }
    }

    /// The middle a row's text in `style` is centred on in the row `item`:
    /// where KDE's Qt lays it between the row's paddings
    /// ([`TextLook::entry_middle`]) where the style states its baseline,
    /// else the row's middle.
    fn text_middle<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        style: &TextLook,
        item: Rectangle,
    ) -> f32 {
        let top = item.y + self.padding.top;
        let room = if self.whole_label {
            item.height - 2.0 * self.padding.top
        } else {
            item.height - self.padding.top - self.padding.bottom
        };
        style
            .entry_middle(renderer, top, room, self.whole_label)
            .unwrap_or(item.center_y())
    }

    /// The left edge of a part `width` wide that starts `from` the leading
    /// edge of `item`.
    fn part_x(&self, item: Rectangle, from: f32, width: f32) -> f32 {
        if self.rtl {
            item.x + item.width - from - width
        } else {
            item.x + from
        }
    }

    /// A submenu's padding above its entries, as `iced_aw` pads it, and the
    /// room above its first entry: its panel `submenu_offset`'s second
    /// number below the top of the row that opened it, its first row the
    /// panel's top padding and line below the panel's top. `iced_aw` lays
    /// a submenu's first entry level with that row, so a number above
    /// minus the panel's top padding and line, which would lift the first
    /// row above it, and an unstated one leave the first row there.
    fn submenu_top(&self) -> (f32, f32) {
        let [top, _] = self.vertical;
        match self.submenu_offset {
            Some([_, y]) if y.is_finite() && top + y >= 0.0 => (-y, top + y),
            _ => (top, 0.0),
        }
    }

    /// The padding `iced_aw` gives a menu `depth` menus below a title's above
    /// and below its entries, and the room above its first entry inside that
    /// entry's node ([`Self::submenu_top`]).
    fn pads(&self, depth: usize) -> ([f32; 2], f32) {
        let [top, bottom] = self.vertical;
        let (above, lead) = if depth > 0 {
            self.submenu_top()
        } else {
            (top, 0.0)
        };
        ([above, bottom], lead)
    }

    /// The row's height for a line `line` tall, the line and the padding its
    /// content ([`menu_row_height`]).
    fn row_height(&self, line: f32) -> f32 {
        let content = line + self.padding.top + self.padding.bottom;
        menu_row_height(self.height, content, self.text_scale)
    }

    /// The side of a checkable row's mark (`check_style` `Mark`) or box.
    fn check_side(&self) -> f32 {
        let (boxes, _) = &self.toggles;
        match (self.check_style, &self.check) {
            (Some(MenuCheckStyle::Mark), Some(mark)) => mark.size,
            _ => boxes.size,
        }
    }

    fn icon_side<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.icon_size.unwrap_or_else(|| self.label.size(renderer))
    }

    /// The columns of a row of a menu with `icons` and `checks`: the box
    /// at `check_column`'s first number, and icon and text moved by its
    /// second; where it is unstated the box at the leading padding and
    /// icon and text after it and `menu.icon_text_gap`; the text after the
    /// icon's room where any row has an icon, else at `label_inset`, else
    /// at the leading padding.
    fn columns<Renderer: text::Renderer>(
        &self,
        renderer: &Renderer,
        icons: bool,
        checks: bool,
    ) -> Columns {
        let [lead, _] = self.sides();
        let (indicator, room) = match (checks, self.check_column) {
            (false, _) => (lead, 0.0),
            (true, Some([at, width])) => (at, width),
            (true, None) => (lead, self.check_side() + self.icon_gap),
        };
        let text = if icons {
            lead + self.icon_side(renderer) + self.icon_gap
        } else {
            self.label_inset.unwrap_or(lead)
        };
        Columns {
            indicator,
            icon: lead + room,
            text: text + room,
        }
    }

    fn arrow_side<Renderer: text::Renderer>(&self, renderer: &Renderer) -> f32 {
        self.arrow
            .as_ref()
            .map(|arrow| arrow.size)
            .or(self.arrow_size)
            .unwrap_or_else(|| self.label.size(renderer))
    }

    /// The room a submenu's arrow takes before the trailing padding, with
    /// `layout.widget_gap` before it: none where the theme states its
    /// column, which lies over the padding.
    fn arrow_room<Renderer: text::Renderer>(&self, renderer: &Renderer, submenus: bool) -> f32 {
        match (submenus, self.arrow_column, self.gap) {
            (true, None, Some(gap)) => self.arrow_side(renderer) + gap,
            (true, None, None) => self.arrow_side(renderer),
            _ => 0.0,
        }
    }

    /// The width of the menu's items, inside the panel's side padding and
    /// line: the rows' as the theme states it ([`Self::stated_rows`]), else
    /// the widest row, to the next whole pixel, and no narrower than a
    /// heading's.
    fn measure<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        shared: &Shared,
    ) -> f32 {
        let headings = (shared.texts.iter())
            .map(|texts| match texts {
                Texts::Section(label) => {
                    let [_, right, _, left] = self.section.padding;
                    left + self.section.text.width(renderer, label) + self.section.gap + right
                }
                Texts::Row { .. } | Texts::Separator => 0.0,
            })
            .fold(0.0, f32::max)
            .ceil();
        self.stated_rows(renderer, shared)
            .unwrap_or_else(|| self.own_rows(renderer, shared))
            .max(headings)
    }

    /// The rows' width by `menu.width_columns`' rule (kde-more.md K897 to
    /// K903, K938): the widest row, `menu.label_inset`, its label's natural
    /// width as Qt gives it ([`natural_width`]), then with a shortcut
    /// `menu.shortcut_gap` and the item's trailing padding, else
    /// `menu.trailing_padding_without_shortcuts`; the icon room where any
    /// row has an icon and the check room where any is checkable; and the
    /// widest shortcut's advance in whole pixels ([`whole_advance`]), beside
    /// a row without one too. `None` where the theme states none of it, or a
    /// label or a shortcut cannot be measured so.
    fn stated_rows<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        shared: &Shared,
    ) -> Option<f32> {
        let (Some([icon_room, check_room]), Some(inset), Some(gap), Some(without)) = (
            self.width_columns,
            self.label_inset,
            self.shortcut_gap,
            self.bare_trailing,
        ) else {
            return None;
        };
        let [_, trailing] = self.sides();
        let scale = crate::scale::current();
        let (mut widest, mut widest_shortcut) = (0.0_f32, 0.0_f32);
        for texts in &shared.texts {
            let Texts::Row { label, shortcut } = texts else {
                continue;
            };
            let label = natural_width(&self.label.paragraph(renderer, label), scale)?;
            let end = match shortcut {
                Some(shortcut) => {
                    let advance = advance(&self.shortcut.paragraph(renderer, shortcut))?;
                    widest_shortcut = widest_shortcut.max(whole_advance(advance)?);
                    gap + trailing
                }
                None => without,
            };
            widest = widest.max(inset + label + end);
        }
        let icons = if shared.icons { icon_room } else { 0.0 };
        let checks = if shared.checks { check_room } else { 0.0 };
        Some(widest + icons + checks + widest_shortcut)
    }

    /// The widest row as iced measures its texts, to the next whole pixel.
    fn own_rows<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        shared: &Shared,
    ) -> f32 {
        let columns = self.columns(renderer, shared.icons, shared.checks);
        let [_, trailing] = self.sides();
        let shortcuts = shared.texts.iter().any(|texts| {
            matches!(
                texts,
                Texts::Row {
                    shortcut: Some(_),
                    ..
                }
            )
        });
        let trailing = match self.bare_trailing {
            Some(bare) if !shortcuts => bare,
            _ => trailing,
        };
        let trail = self.arrow_room(renderer, shared.submenus) + trailing;
        let widest = shared
            .texts
            .iter()
            .map(|texts| match texts {
                Texts::Row { label, shortcut } => {
                    let shortcut = match (shortcut, self.shortcut_gap) {
                        (Some(shortcut), Some(gap)) => {
                            gap + self.shortcut.width(renderer, shortcut)
                        }
                        (Some(shortcut), None) => self.shortcut.width(renderer, shortcut),
                        (None, _) => 0.0,
                    };
                    columns.text + self.label.width(renderer, label) + shortcut + trail
                }
                Texts::Separator | Texts::Section(_) => 0.0,
            })
            .fold(0.0, f32::max);
        widest.ceil()
    }

    fn entry_height<Renderer: text::Renderer>(&self, renderer: &Renderer, texts: &Texts) -> f32 {
        match texts {
            Texts::Row { .. } => {
                let size = self.label.size(renderer);
                self.row_height(self.label.line(size))
            }
            Texts::Separator => {
                let [top, _, bottom, _] = self.separator.margin;
                top + self.separator.line + bottom
            }
            Texts::Section(_) => {
                let size = self.section.text.size(renderer);
                let [top, _, bottom, _] = self.section.padding;
                let content = top + self.section.text.line(size) + bottom;
                match self.section.min_height {
                    Some(min) => min.max(content),
                    None => content,
                }
            }
        }
    }
}

/// What an entry draws.
#[derive(Clone)]
enum Drawn<Message> {
    Row {
        label: String,
        marks: Option<Marks>,
        icon: Option<Icon>,
        shortcut: Option<String>,
        check: Option<CheckKind>,
        on_press: Option<Message>,
        submenu: bool,
    },
    Separator,
    Section(String),
}

/// One entry of a menu, laid out as wide as the menu's widest, inset by
/// the panel's side padding and line.
struct EntryWidget<Message> {
    index: usize,
    /// The room above the entry, inside its node, where a submenu's first
    /// entry stands lower than `iced_aw` lays it ([`MenuLook::submenu_top`]).
    lead: f32,
    id: Option<widget::Id>,
    drawn: Drawn<Message>,
    look: Rc<MenuLook>,
    shared: Rc<RefCell<Shared>>,
}

/// A row's own state; in a bar's menu, the press it was pressed by.
#[derive(Default)]
struct RowState {
    pressed: bool,
    press: Option<u64>,
    /// The pointer was over the row at the last redraw request, as
    /// `iced_aw` hands the row of an open submenu one at its centre.
    hovered: bool,
    /// The way of its box to its state ([`MenuLook::moves`]).
    way: PartFade,
}

impl RowState {
    /// The box, of `rows` by state, of a row in the state `i` on its way
    /// there; `None` where it is the state's own.
    fn body(&self, moves: &PartMoves, rows: &[Look; 4], i: usize) -> Option<Look> {
        let (state, own) = (STATES.get(i)?, rows.get(i)?);
        let look = |state: WidgetState| {
            (STATES.iter().zip(rows))
                .find_map(|(one, row)| (*one == state).then_some(row))
                .unwrap_or(own)
                .clone()
        };
        self.way.look(Some(moves), *state, look)
    }
}

impl<Message> EntryWidget<Message> {
    fn enabled(&self) -> bool {
        match &self.drawn {
            Drawn::Row {
                on_press, submenu, ..
            } => on_press.is_some() || *submenu,
            Drawn::Separator | Drawn::Section(_) => false,
        }
    }

    /// The entry's box: its node's below the lead.
    fn own(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            y: bounds.y + self.lead,
            height: (bounds.height - self.lead).max(0.0),
            ..bounds
        }
    }

    /// The item's box: the entry's inside the inset.
    fn item(&self, bounds: Rectangle) -> Rectangle {
        let [left, right] = self.look.inset;
        let own = self.own(bounds);
        Rectangle {
            x: own.x + left,
            width: (own.width - left - right).max(0.0),
            ..own
        }
    }

    /// Whether the row under the pointer is held pressed: in a bar's menu
    /// while the button is down, whichever row it went down on, as `QMenu`
    /// was read to draw the current row, not measured (the
    /// `(KDE K243)` entry of claims read in Qt's code); alone, where
    /// the row itself was pressed.
    fn held(&self, state: &RowState) -> bool {
        let shared = self.shared.borrow();
        match &shared.spots {
            Some(spots) => spots.borrow().press.is_down(),
            None => state.pressed,
        }
    }

    /// The state's index into [`STATES`]: hovered where the pointer `draw`
    /// gets is on the row (`over`), or was at the last redraw request and is
    /// not elsewhere now ([`Self::elsewhere`]): a menu has one highlighted
    /// row, as `QMenu` keeps one current row, the pointer's entry the one
    /// the keys start from (K1058), and the row of
    /// an open submenu is at rest while the submenu waits to close.
    fn state(&self, state: &RowState, over: bool, elsewhere: bool) -> usize {
        if !self.enabled() {
            3
        } else if over && self.held(state) {
            2
        } else if over || (state.hovered && !elsewhere) {
            1
        } else {
            0
        }
    }

    /// The index into [`STATES`] the row, laid out at `laid`, is drawn in
    /// with the pointer at `cursor`.
    fn now(&self, state: &RowState, laid: Rectangle, cursor: mouse::Cursor) -> usize {
        let (keyed, covered) = {
            let shared = self.shared.borrow();
            let depth = shared.depth;
            let record = shared.spots.as_ref().map(|spots| spots.borrow());
            let record = record.as_deref();
            // While the keys lead, the row they made current in each open
            // menu is the highlighted one, wherever the pointer is, as
            // `QMenu`'s one current action ([`Keyed`]).
            let keyed = (record.and_then(|record| record.keyed.as_ref()))
                .map(|levels| levels.get(depth).copied().flatten() == Some(self.index));
            // A row under a deeper menu that lies over it is not under the
            // pointer there.
            let pointed = record.and_then(|record| record.pointed);
            (keyed, pointed.is_some_and(|pointed| pointed > depth))
        };
        if let Some(current) = keyed {
            return match (self.enabled(), current) {
                (false, _) => 3,
                (true, true) => 1,
                (true, false) => 0,
            };
        }
        if self.focus().is_some_and(|row| row.held) {
            return 2;
        }
        let cursor = if covered {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let over = cursor.is_over(self.shown(self.item(laid)));
        self.state(state, over, self.elsewhere(laid, cursor))
    }

    /// What the row draws of WinUI's focus, where it has it ([`winui`]).
    fn focus(&self) -> Option<winui::FocusedRow> {
        let shared = self.shared.borrow();
        let focus = shared.spots.as_ref()?.borrow().focus;
        focus.filter(|row| row.at == (shared.depth, self.index))
    }

    /// `laid`, a box of the menu as laid out, as last drawn ([`Shift`]);
    /// as laid out before a draw.
    fn shown(&self, laid: Rectangle) -> Rectangle {
        match self.shared.borrow().shift {
            Some(shift) => shift.shown(laid),
            None => laid,
        }
    }

    /// The box of `laid` the pointer an event brings is tested against: as
    /// laid out in a bar's menu (`in_bar`), whose overlay hands the menus
    /// the pointer moved back where `iced_aw` laid out what is drawn under
    /// it ([`Delayed::back`]); as drawn elsewhere ([`Self::shown`]).
    fn met(&self, laid: Rectangle, in_bar: bool) -> Rectangle {
        if in_bar { laid } else { self.shown(laid) }
    }

    /// Whether `cursor` is in the menu and off this entry, laid out at
    /// `bounds`, or the submenu open from it waits to close: the entry and
    /// the menu as drawn.
    fn elsewhere(&self, bounds: Rectangle, cursor: mouse::Cursor) -> bool {
        let own = self.own(bounds);
        if cursor.is_over(self.shown(own)) {
            return false;
        }
        let shared = self.shared.borrow();
        if let Some(spots) = &shared.spots {
            let record = spots.borrow();
            return record.pointed == Some(shared.depth) || record.waiting == Some(own);
        }
        // The entries above end where this one begins and those below begin
        // where it ends, also where `iced_aw` cuts this one to a slice.
        let heights = |entries: &[f32]| -> f32 { entries.iter().sum() };
        let (above, rest) = shared
            .heights
            .split_at_checked(self.index)
            .unwrap_or_default();
        let (above, below) = (heights(above), heights(rest.get(1..).unwrap_or_default()));
        let menu = Rectangle {
            y: own.y - above,
            height: above + own.height + below,
            ..own
        };
        cursor.is_over(shared.shift.map_or(menu, |shift| shift.shown(menu)))
    }

    /// The panel and the panel as drawn, laid as a window, of the menu of
    /// [`panel`] in an application's bar, from this entry laid out at
    /// `bounds`: that menu knows its entries alone, so its box is the
    /// entries' heights above and below this one, whichever of them
    /// `iced_aw` draws of a menu it cuts to a slice, padded as `iced_aw`
    /// pads it.
    fn own_panel(&self, bounds: Rectangle) -> (Rectangle, Rectangle) {
        let shared = self.shared.borrow();
        let sum = |entries: &[f32]| -> f32 { entries.iter().sum() };
        let above = sum(shared.heights.get(..self.index).unwrap_or_default());
        let own = self.own(bounds);
        let items = Rectangle {
            y: own.y - shared.lead - above,
            height: shared.lead + sum(&shared.heights),
            ..bounds
        };
        panel_of(items, shared.pad, self.look.popup_placement)
    }

    /// A separator's line in its item's box `item`: inside its margins,
    /// `line` tall.
    fn separator_line(&self, item: Rectangle) -> Rectangle {
        let s = &self.look.separator;
        let [top, right, _, left] = s.margin;
        Rectangle {
            x: item.x + left,
            y: item.y + top,
            width: (item.width - left - right).max(0.0),
            height: s.line,
        }
    }

    /// Where a row's shortcut starts: flush with the row's trailing padding,
    /// before the submenu arrow's room.
    fn shortcut_x<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        item: Rectangle,
        shortcut: &str,
    ) -> f32 {
        let look = &*self.look;
        let submenu = matches!(self.drawn, Drawn::Row { submenu: true, .. });
        let [_, trailing] = look.sides();
        let trail = look.arrow_room(renderer, submenu) + trailing;
        let width = look.shortcut.width(renderer, shortcut);
        look.part_x(item, item.width - trail - width, width)
    }

    /// A row's label and shortcut, each with its line box as drawn.
    fn texts<Renderer: text::Renderer<Font = iced_core::Font>>(
        &self,
        renderer: &Renderer,
        item: Rectangle,
    ) -> Vec<(Rectangle, String)> {
        let Drawn::Row {
            label, shortcut, ..
        } = &self.drawn
        else {
            return Vec::new();
        };
        let look = &*self.look;
        let (icons, checks) = {
            let shared = self.shared.borrow();
            (shared.icons, shared.checks)
        };
        let text = look.columns(renderer, icons, checks).text;
        let boxed = |x: f32, content: &str, style: &TextLook| {
            let line = style.line(style.size(renderer));
            (
                Rectangle {
                    x,
                    y: look.text_middle(renderer, style, item) - line / 2.0,
                    width: style.width(renderer, content),
                    height: line,
                },
                content.to_owned(),
            )
        };
        let x = look.part_x(item, text, look.label.width(renderer, label));
        let mut texts = vec![boxed(x, label, &look.label)];
        if let Some(shortcut) = shortcut {
            texts.push(boxed(
                self.shortcut_x(renderer, item, shortcut),
                shortcut,
                &look.shortcut,
            ));
        }
        texts
    }

    /// The row as `row` has it.
    fn draw_row<Renderer>(
        &self,
        renderer: &mut Renderer,
        row: &RowPicture,
        item: Rectangle,
        text_color: Color,
        viewport: &Rectangle,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        let Drawn::Row {
            label,
            marks,
            icon,
            shortcut,
            check,
            submenu,
            ..
        } = &self.drawn
        else {
            return;
        };
        let i = row.at;
        let look = &*self.look;
        let clip = viewport.intersection(&item).unwrap_or(item);
        if let Some(part) = row.body.as_ref().or(look.rows.get(i)) {
            // QMenu clips each item's painting to its rect.
            let own = look.margin.inside(item);
            crate::scale::with_widget(item, || paint_part(renderer, own, part));
        }
        let pick = |colors: &[Option<Color>; 4]| colors.get(i).copied().flatten();
        let undimmed = pick(&look.labels).map_or(text_color, ink);
        let (dim, shortcut_dim) = if self.enabled() {
            Default::default()
        } else {
            (look.dim, look.shortcut_dim)
        };
        let color = dim.ink(undimmed);
        let centre = item.center_y();
        let (icons, checks) = {
            let shared = self.shared.borrow();
            (shared.icons, shared.checks)
        };
        let columns = look.columns(renderer, icons, checks);
        if let Some(check) = check {
            let control = check.control();
            let (boxes, circles) = &look.toggles;
            let toggle = match control {
                Control::Checkbox => boxes,
                Control::Radio => circles,
            };
            if look.check_style == Some(MenuCheckStyle::Mark) {
                let side = look.check_side();
                if check.checked()
                    && let Some(mark) = &look.check
                {
                    let x = look.part_x(item, columns.indicator, side);
                    let at = Point::new(x + side / 2.0, centre);
                    let paint = look.checks.get(i).copied().unwrap_or_default();
                    mark.draw(renderer, at, paint.over(color), paint.opacity, *viewport);
                }
            } else {
                let on = if check.checked() {
                    WidgetState::CHECKED
                } else {
                    WidgetState::NONE
                };
                let state = match i {
                    1 | 2 => on | WidgetState::HOVER,
                    3 => on | WidgetState::DISABLED,
                    _ => on,
                };
                let at = Rectangle {
                    x: look.part_x(item, columns.indicator, toggle.size),
                    y: centre - toggle.size / 2.0,
                    width: toggle.size,
                    height: toggle.size,
                };
                draw_indicator(
                    renderer,
                    at,
                    (toggle, control),
                    (state, &IndicatorFades::default()),
                    |state| toggle.faded_at(state, look.disabled_ground),
                    color,
                    viewport,
                );
            }
        }
        if let Some(icon) = icon {
            let side = look.icon_side(renderer);
            let at = Rectangle {
                x: look.part_x(item, columns.icon, side),
                y: centre - side / 2.0,
                width: side,
                height: side,
            };
            let paint = look.icons.get(i).copied().unwrap_or_default();
            let text = (!icon.own_colors).then_some(undimmed);
            let paint = dim.icon(paint, text);
            paint.draw_icon(renderer, &icon.handle, text, at, clip);
        }
        let width = if look.rtl {
            look.label.width(renderer, label)
        } else {
            0.0
        };
        let [label_middle, shortcut_middle] =
            [&look.label, &look.shortcut].map(|text| look.text_middle(renderer, text, item));
        let at = Point::new(look.part_x(item, columns.text, width), label_middle);
        match marks {
            Some(marks) => {
                let alt =
                    (self.shared.borrow().spots.as_ref()).is_some_and(|spots| spots.borrow().alt);
                let line = native_theme::fonts::mnemonic_line_shown(look.mnemonic, alt);
                let place = if look.rtl { Place::End } else { Place::Start };
                let line = line.then_some(MnemonicLineHost::MenuEntry);
                look.label
                    .draw_marked(renderer, (label, marks), line, at, place, color, clip);
            }
            None => look.label.draw(renderer, label, at, color, clip),
        }
        if let Some(shortcut) = shortcut {
            look.shortcut.draw(
                renderer,
                shortcut,
                Point::new(self.shortcut_x(renderer, item, shortcut), shortcut_middle),
                shortcut_dim.ink(pick(&look.shortcuts).map_or(undimmed, ink)),
                clip,
            );
        }
        if *submenu {
            let side = look.arrow_side(renderer);
            let [_, trailing] = look.sides();
            let from_end = match look.arrow_column {
                Some([from, width]) => from + width / 2.0,
                None => trailing + side / 2.0,
            };
            let x = look.part_x(item, item.width - from_end, 0.0);
            let paint = look.arrows.get(i).copied().unwrap_or_default();
            let arrow_color = paint.over(color);
            match &look.arrow {
                Some(arrow) => arrow.draw(
                    renderer,
                    Point::new(x, centre),
                    arrow_color,
                    paint.opacity,
                    *viewport,
                ),
                None => renderer.fill_text(
                    text::Text {
                        content: if look.rtl {
                            Renderer::SCROLL_LEFT_ICON.to_string()
                        } else {
                            Renderer::SCROLL_RIGHT_ICON.to_string()
                        },
                        bounds: Size::new(side, side),
                        size: Pixels(side),
                        line_height: text::LineHeight::default(),
                        font: Renderer::ICON_FONT,
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Basic,
                        wrapping: text::Wrapping::None,
                    },
                    Point::new(x, centre),
                    arrow_color,
                    clip,
                ),
            }
        }
    }

    /// The entry as what it draws: it publishes nothing.
    fn silent(&self) -> EntryWidget<()> {
        let drawn = match &self.drawn {
            Drawn::Row {
                label,
                marks,
                icon,
                shortcut,
                check,
                on_press,
                submenu,
            } => Drawn::Row {
                label: label.clone(),
                marks: marks.clone(),
                icon: icon.clone(),
                shortcut: shortcut.clone(),
                check: *check,
                on_press: on_press.as_ref().map(|_| ()),
                submenu: *submenu,
            },
            Drawn::Separator => Drawn::Separator,
            Drawn::Section(label) => Drawn::Section(label.clone()),
        };
        EntryWidget {
            index: self.index,
            lead: self.lead,
            id: None,
            drawn,
            look: Rc::clone(&self.look),
            shared: Rc::clone(&self.shared),
        }
    }

    /// The row laid out at `laid` as a frame draws it, the pointer at
    /// `cursor` and `state` its own.
    fn row_shown(&self, state: &RowState, laid: Rectangle, cursor: mouse::Cursor) -> RowPicture {
        let look = &*self.look;
        let at = self.now(state, laid, cursor);
        RowPicture {
            at,
            body: (look.moves.as_ref()).and_then(|moves| state.body(moves, &look.rows, at)),
            ringed: self.focus().is_some_and(|row| row.ring),
        }
    }

    /// Paints the entry as `picture` has it, at `opacity` where its menu
    /// fades, with the panel where it is the entry that paints it, its texts
    /// in `text_color` where the theme states them none.
    fn paint<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        text_color: Color,
        opacity: Option<f32>,
        picture: &Picture,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        let text_color = match opacity {
            Some(opacity) => text_color.scale_alpha(opacity),
            None => text_color,
        };
        let &Picture {
            on,
            item,
            viewport,
            cut,
            first,
            ref row,
        } = picture;
        at_opacity(opacity, || {
            let content = |renderer: &mut Renderer| {
                self.content(renderer, theme, text_color, item, viewport, row.as_ref())
            };
            let Some(OnPanel {
                shift,
                window,
                items,
            }) = on
            else {
                content(renderer);
                return;
            };
            if first {
                paint_panel(renderer, theme, &self.look, window, cut);
            }
            unroll::drawn(cut, renderer, window, shift.shown(items), |renderer| {
                renderer.with_translation(shift.moved, content);
            });
        });
    }

    /// What the entry draws in its box `item` of its menu's panel: a row as
    /// `row` has it ([`Picture::row`]), a separator's line or a heading.
    fn content<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        text_color: Color,
        item: Rectangle,
        viewport: Rectangle,
        row: Option<&RowPicture>,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        let look = &*self.look;
        let clip = viewport.intersection(&item).unwrap_or(item);
        let rule = || iced_widget::rule::default(theme).color;
        match &self.drawn {
            Drawn::Row { .. } => {
                let Some(row) = row else {
                    return;
                };
                self.draw_row(renderer, row, item, text_color, &viewport);
                if row.ringed {
                    let [ring, _] = look.rings;
                    let own = look.margin.inside(item);
                    winui::paint_focus(renderer, ring, own, viewport);
                }
            }
            Drawn::Separator => {
                let (bounds, color) = pen_drawn(
                    self.separator_line(item),
                    false,
                    PenAt::Drawn,
                    look.separator.fill.unwrap_or_else(rule),
                );
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    },
                    ink(color),
                );
            }
            Drawn::Section(label) => {
                let s = &look.section;
                let [top, right, bottom, left] = s.padding;
                let inner = Rectangle {
                    x: item.x + left,
                    y: item.y + top,
                    width: (item.width - left - right).max(0.0),
                    height: (item.height - top - bottom).max(0.0),
                };
                let centre = inner.center_y();
                let color = s.color.map_or(text_color, ink);
                let width = s.text.width(renderer, label);
                let at = Point::new(look.part_x(inner, 0.0, width), centre);
                s.text.draw(renderer, label, at, color, clip);
                let from = width + s.gap;
                let long = (inner.width - from).max(0.0);
                let line = look.separator.line;
                let (bounds, color) = pen_drawn(
                    Rectangle {
                        x: look.part_x(inner, from, long),
                        y: centre - line / 2.0,
                        width: long,
                        height: line,
                    },
                    false,
                    PenAt::Drawn,
                    look.separator.fill.unwrap_or_else(rule),
                );
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    },
                    ink(color),
                );
            }
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for EntryWidget<Message>
where
    Message: Clone,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut shared = self.shared.borrow_mut();
        if self.index == 0
            && let (Some(spots), Some(opener)) = (&shared.spots, shared.opener)
        {
            spots.borrow_mut().opened(shared.depth, opener);
        }
        let width = match shared.width {
            Some(width) if self.index != 0 => width,
            _ => {
                let width = self.look.measure(renderer, &shared);
                shared.width = Some(width);
                width
            }
        };
        let height = match shared.texts.get(self.index) {
            Some(texts) => self.look.entry_height(renderer, texts),
            None => return layout::Node::new(Size::ZERO),
        };
        if let Some(slot) = shared.heights.get_mut(self.index) {
            *slot = height;
        }
        let [left, right] = self.look.inset;
        layout::Node::new(limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(left + width + right, self.lead + height),
        ))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let item = self.item(layout.bounds());
        let bounds = match self.drawn {
            Drawn::Separator => self.separator_line(item),
            Drawn::Row { .. } | Drawn::Section(_) => item,
        };
        operation.container(self.id.as_ref(), bounds);
        let texts = self.texts(renderer, item);
        if !texts.is_empty() {
            operation.traverse(&mut |operation| {
                for (bounds, content) in &texts {
                    operation.text(None, *bounds, content);
                }
            });
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let enabled = self.enabled();
        let bounds = self.item(layout.bounds());
        let Drawn::Row { on_press, .. } = &self.drawn else {
            return;
        };
        let (spots, depth) = {
            let shared = self.shared.borrow();
            (shared.spots.clone(), shared.depth)
        };
        let Some(state) = state_mut::<RowState>(tree) else {
            return;
        };
        // A key triggers this row ([`Delayed::key`]) on the redraw the bar's
        // overlay hands every open menu's rows.
        if let Some(spots) = &spots {
            let fired = {
                let mut record = spots.borrow_mut();
                let fired = record.trigger == Some((depth, self.index));
                if fired {
                    record.trigger = None;
                }
                fired
            };
            if fired {
                if enabled && let Some(message) = on_press {
                    shell.publish(message.clone());
                    spots.borrow_mut().acted = true;
                }
                return;
            }
        }
        // `iced_aw` hands a redraw of the row whose submenu is open the
        // pointer at that row's centre as it laid the row out; a bar hands
        // its menus the pointer where the row drawn under it is laid out
        // ([`Delayed::back`]), and the menu of [`panel`] in an application's
        // bar is on a row where the row is drawn.
        let over = cursor.is_over(self.met(bounds, spots.is_some()));
        if let Some(spots) = &spots
            && let Some(openers) = &mut spots.borrow_mut().openers
        {
            if cursor.is_over(bounds) {
                openers.push((depth, self.own(layout.bounds())));
            }
            return;
        }
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.hovered = over;
                if let Some(moves) = &self.look.moves {
                    // `cursor` is the one `iced_aw` or a bar hands on, which
                    // may be held back from the rows; the row is drawn with
                    // the window's own.
                    let pointer = match &spots {
                        Some(spots) => spots.borrow().pointer,
                        None => cursor,
                    };
                    let at = self.now(state, layout.bounds(), pointer);
                    if let Some(at) = STATES.get(at)
                        && state.way.frame(Some(moves), *at, *now)
                    {
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if over && enabled && on_press.is_some() {
                    state.pressed = true;
                    state.press = spots.as_ref().map(|spots| spots.borrow().press.count());
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if spots.is_some() => {
                if let Some(spots) = &spots {
                    let (chosen, held) = {
                        let record = spots.borrow();
                        let held = state.pressed
                            && record.press.is_down()
                            && Some(record.press.count()) == state.press;
                        (record.release == Some(depth), held)
                    };
                    state.pressed = false;
                    let acts = over && enabled && (chosen || held);
                    if acts && let Some(message) = on_press {
                        shell.publish(message.clone());
                        spots.borrow_mut().acted = true;
                    }
                    if held || acts {
                        shell.capture_event();
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if state.pressed {
                    state.pressed = false;
                    if over && let Some(message) = on_press {
                        shell.publish(message.clone());
                        // A finger's tap; a button's release that reaches
                        // a recorded row is taken above.
                        if let Some(spots) = &spots {
                            spots.borrow_mut().acted = true;
                        }
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
            Event::Mouse(mouse::Event::CursorMoved { .. }) if over != state.hovered => {
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // KDE's menu is a window of its own, laid by rule WIN: its panel,
        // which `iced_aw` paints none of ([`style`]), at the window's box,
        // painted by the first entry drawn in a frame in a layer of its own,
        // and each entry in one after it, moved with the panel and as much
        // wider, as `iced_aw` cuts them to the entries' box. A bar's menu
        // takes its entries' box from the overlay's layout ([`Record`]), the
        // menu of [`panel`] in an application's bar from its entries.
        let laid = layout.bounds();
        let own_panel = self.own_panel(laid);
        let placed = {
            let mut shared = self.shared.borrow_mut();
            let first_of_own = !shared.last.is_some_and(|(last, foot)| {
                last.checked_add(1) == Some(self.index) && laid.y > foot - crate::scale::WHOLE
            });
            shared.last = Some((self.index, laid.y + laid.height));
            let spots = shared.spots.clone();
            let placed = match &spots {
                Some(spots) => {
                    let mut record = spots.borrow_mut();
                    let items = record.panels.get(shared.depth).copied().flatten();
                    items.map(|items| {
                        let (panel, window) =
                            panel_of(items, shared.pad, self.look.popup_placement);
                        let first = record
                            .painted
                            .get_mut(shared.depth)
                            .is_some_and(|painted| !std::mem::replace(painted, true));
                        (panel, window, first)
                    })
                }
                None => Some((own_panel.0, own_panel.1, first_of_own)),
            };
            let shift = placed.map(|(panel, window, _)| Shift::of(panel, window));
            shared.shift = shift;
            let shown = |laid: Rectangle| shift.map_or(laid, |shift| shift.shown(laid));
            if let Some(spots) = &spots {
                let mut record = spots.borrow_mut();
                if let Drawn::Row {
                    submenu, on_press, ..
                } = &self.drawn
                {
                    let own = self.own(laid);
                    record.rows.push(Spot {
                        bounds: own,
                        shown: shown(own),
                        depth: shared.depth,
                        submenu: *submenu,
                        acts: on_press.is_some() && !*submenu,
                        index: self.index,
                        enabled: on_press.is_some() || *submenu,
                    });
                }
                let item = self.item(laid);
                record.items.push(Placed {
                    laid: item,
                    shown: shown(item),
                    depth: shared.depth,
                });
            }
            let [above, below] = shared.pad;
            placed.map(|(panel, window, first)| {
                let items = Rectangle {
                    y: panel.y + above,
                    height: (panel.height - above - below).max(0.0),
                    ..panel
                };
                (Shift::of(panel, window), window, items, first)
            })
        };
        let laid_item = self.item(laid);
        // The item as drawn, before it is moved with the panel: as much
        // wider as the panel.
        let item = match placed {
            Some((shift, ..)) => Rectangle {
                width: laid_item.width + shift.wider,
                ..laid_item
            },
            None => laid_item,
        };
        let (cut, opacity) = {
            let shared = self.shared.borrow();
            match &shared.spots {
                Some(spots) => {
                    let record = spots.borrow();
                    (
                        record.cuts.get(shared.depth).copied().flatten(),
                        record.opacities.get(shared.depth).copied().flatten(),
                    )
                }
                None => (None, None),
            }
        };
        // What shows of the entries, where the menu unrolls, as they lie
        // before they are moved.
        let sight = match (placed, cut) {
            (Some((shift, window, items, _)), Some(cut)) => cut
                .seen(window, shift.shown(items), shift.moved)
                .intersection(viewport),
            _ => Some(*viewport),
        };
        let row = match &self.drawn {
            Drawn::Row { .. } => {
                state_of::<RowState>(tree).map(|state| self.row_shown(state, laid, cursor))
            }
            Drawn::Separator | Drawn::Section(_) => None,
        };
        let picture = Picture {
            on: placed.map(|(shift, window, items, _)| OnPanel {
                shift,
                window,
                items,
            }),
            item,
            viewport: sight.unwrap_or(Rectangle::with_size(Size::ZERO)),
            cut,
            first: placed.is_some_and(|(.., first)| first),
            row,
        };
        self.paint(renderer, theme, style.text_color, opacity, &picture);
        let (depth, drawings) = {
            let shared = self.shared.borrow();
            let drawings =
                (shared.spots.as_ref()).and_then(|spots| spots.borrow().drawings.clone());
            (shared.depth, drawings)
        };
        if let Some(drawings) = drawings {
            let kept = Kept::entry(depth, self.silent(), picture);
            drawings.borrow_mut().push(kept);
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let pressable = matches!(
            &self.drawn,
            Drawn::Row {
                on_press: Some(_),
                ..
            }
        );
        let in_bar = self.shared.borrow().spots.is_some();
        if pressable && cursor.is_over(self.met(self.item(layout.bounds()), in_bar)) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// `entries` as one `iced_aw` menu of `look`, `offset` from the item that
/// opens it where set (`iced_aw`'s own, none, where not), `depth` menus
/// below a title's, the submenu of the row at `opener` of the menu above it,
/// its rows recorded in `spots` as drawn where set.
fn menu_of<'a, Message, Renderer>(
    look: &Rc<MenuLook>,
    entries: Vec<Entry<'a, Message, Renderer>>,
    offset: Option<f32>,
    (depth, opener, spots): (usize, Option<usize>, Option<&Spots>),
) -> Menu<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let texts: Vec<Texts> = entries
        .iter()
        .map(|entry| match &entry.kind {
            Kind::Row(row) => Texts::Row {
                label: row.label.clone(),
                shortcut: row.shortcut.clone(),
            },
            Kind::Separator => Texts::Separator,
            Kind::Section(label) => Texts::Section(label.clone()),
        })
        .collect();
    let rows = || {
        entries.iter().filter_map(|entry| match &entry.kind {
            Kind::Row(row) => Some(row),
            Kind::Separator | Kind::Section(_) => None,
        })
    };
    let count = texts.len();
    let ([pad_top, bottom], lead) = look.pads(depth);
    let shared = Rc::new(RefCell::new(Shared {
        icons: rows().any(|row| row.icon.is_some()),
        checks: rows().any(|row| row.check.is_some()),
        submenus: rows().any(|row| !row.submenu.is_empty()),
        texts,
        width: None,
        heights: vec![0.0; count],
        last: None,
        shift: None,
        depth,
        opener,
        pad: [pad_top, bottom],
        lead,
        spots: spots.cloned(),
    }));
    let submenu_offset = look.submenu_offset.map(|[x, _]| x);
    let items = entries
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            let (drawn, submenu) = match entry.kind {
                Kind::Row(row) => {
                    let submenu = (!row.submenu.is_empty()).then_some(row.submenu);
                    (
                        Drawn::Row {
                            label: row.label,
                            marks: row.marks,
                            icon: row.icon,
                            shortcut: row.shortcut,
                            check: row.check,
                            on_press: row.on_press,
                            submenu: submenu.is_some(),
                        },
                        submenu,
                    )
                }
                Kind::Separator => (Drawn::Separator, None),
                Kind::Section(label) => (Drawn::Section(label), None),
            };
            // A click closes the menu on a row that publishes a message
            // and opens no menu, as Breeze's does, and on nothing else; in
            // a bar's menus the bar's overlay closes them ([`Delayed`]).
            let closes = spots.is_none()
                && matches!(
                    drawn,
                    Drawn::Row {
                        on_press: Some(_),
                        submenu: false,
                        ..
                    }
                );
            let widget = Element::new(EntryWidget {
                index,
                lead: if index == 0 { lead } else { 0.0 },
                id: entry.id,
                drawn,
                look: Rc::clone(look),
                shared: Rc::clone(&shared),
            });
            match submenu {
                Some(entries) => Item::with_menu(
                    widget,
                    menu_of(
                        look,
                        entries,
                        submenu_offset,
                        (depth.saturating_add(1), Some(index), spots),
                    ),
                ),
                None => Item::new(widget),
            }
            .close_on_click(closes)
        })
        .collect();
    let menu = Menu::new(items).width(Length::Shrink).padding(Padding {
        top: pad_top,
        right: 0.0,
        bottom,
        left: 0.0,
    });
    match offset {
        Some(offset) => menu.offset(offset),
        None => menu,
    }
}

/// `entries` as the menu of a title: `iced_aw`'s `Menu`, its entries the
/// crate's ([`Entry`]), each as wide as the widest, with the panel's side
/// padding and line inside them and its top and bottom padding and line
/// `iced_aw`'s padding of the menu; its offset that top padding and line,
/// so the panel starts at its title's foot. A row's submenu lies
/// `menu.submenu_offset`'s first number from it (`iced_aw`'s own, none,
/// where unstated), its panel's top the second number below that row's
/// top; a number that lifts the panel above the row by more than its top
/// padding and line is drawn as that much, since `iced_aw` keeps the first
/// row no higher than the row that opened it. An application that hangs
/// the menu under a row of
/// its own sets [`Menu::offset`] on what it gets. Pair it with [`style`],
/// under which `iced_aw` paints no panel: the first entry drawn paints it,
/// its fill, line and shadow, from the entries' heights, and below scale 1
/// lays it as KDE lays a window, the entries moved with it (rule WIN). The
/// bar keeps `iced_aw`'s default `DrawPath::FakeHovering`: under
/// `DrawPath::Backdrop` the panel the first entry paints lies over the
/// backdrop `iced_aw` draws under the row whose submenu is open. No
/// entries give no menu (`None`): give such a title `Item::new`, as
/// `iced_aw` cannot lay out a menu with none (iced_aw 0.14.1
/// `Menu::layout` indexes its first entry), and [`bar`] opens no menu for
/// it. Its keys and its rows' letters are led by the connector's bar
/// ([`bar`], [`mnemonic_bar`]); in an application's own `iced_aw`
/// `MenuBar` no key reaches its rows, and a context menu is [`context`]'s.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menu in a form
/// the painter cannot draw.
pub fn panel<'a, Message, Renderer>(
    r: &ResolvedTheme,
    entries: Vec<Entry<'a, Message, Renderer>>,
) -> Mapped<Option<Menu<'a, Message, Theme, Renderer>>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let [top, _] = look.vertical;
    Ok((!entries.is_empty()).then(|| menu_of(&look, entries, Some(top), (0, None, None))))
}

/// The `MenuBar` style to pair with [`panel`]: `crate::styles::aw::menu`'s
/// with no panel, which the menu's entries paint ([`panel`]): no fill, no
/// line and no shadow.
///
/// # Errors
///
/// As `crate::styles::aw::menu`.
pub fn style(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style + Clone + use<>,
> {
    let style = crate::styles::aw::menu(r)?;
    Ok(
        move |theme: &Theme, status| iced_aw::style::menu_bar::Style {
            menu_background: Background::Color(Color::TRANSPARENT),
            menu_border: Border::default(),
            menu_shadow: iced_core::Shadow::default(),
            ..style(theme, status)
        },
    )
}

/// The homes of `r`'s menu-bar titles' colours it leaves unstated, which a
/// bar drawn from `r` ([`bar`], [`mnemonic_bar`], [`bar_disabled`],
/// [`mnemonic_bar_disabled`]) letters in iced's own flat button's text
/// colour (`iced_widget::button::text`) for the title's status, no colour
/// standing in: a title's text at rest, `menu_bar.item_label(NONE).color`,
/// and a disabled one's, `menu_bar.item_label(DISABLED).color` (core's
/// `OsColors::kde_header_unread`, a Header text the reader could not read,
/// and in an inactive window an inactive Header text that differs from the
/// active one). Empty where `r` states both. Where `r` states no look of a
/// title in any state (no fill, line, corners or label colour of
/// `menu_bar.item` and `menu_bar.item_label`; a padding is no look), the
/// titles are drawn as a menu's rows, and a home is named only where
/// `menu.item_label` states no colour for the state either.
///
/// Requires the `iced_aw` feature.
#[must_use]
pub fn menu_bar_title_unmapped(r: &ResolvedTheme) -> Vec<crate::Unmapped> {
    let own = states_titles(r);
    [
        (WidgetState::NONE, "menu_bar.item_label(NONE).color"),
        (WidgetState::DISABLED, "menu_bar.item_label(DISABLED).color"),
    ]
    .into_iter()
    .filter(|&(state, _)| {
        let label = if own {
            r.menu_bar.item_label(state)
        } else {
            r.menu.item_label(state)
        };
        text_color_of(&label).is_none()
    })
    .map(|(_, home)| crate::Unmapped(home))
    .collect()
}

/// Whether the theme states a look of its menu bar's titles in any state: a
/// fill, a line, corners or a label colour. A padding is no look.
fn states_titles(r: &ResolvedTheme) -> bool {
    let look = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::OPEN,
        WidgetState::DISABLED,
    ]
    .into_iter()
    .any(|state| {
        r.menu_bar.item(state).stated.intersects(look)
            || (r.menu_bar.item_label(state).stated).contains(TextStated::COLOR)
    })
}

/// The style of a menu bar's title `index`. Its look is one theme's word,
/// taken as a whole: where the theme states a look of a title in any state
/// ([`states_titles`]), from the title's own parts alone: no
/// fill at rest, its label `menu_bar.item_label(NONE).color`; under the
/// pointer `menu_bar.item(HOVER).fill`, lettered
/// `menu_bar.item_label(HOVER).color`; while its menu is open (`open`)
/// `menu_bar.item(OPEN).fill`, else the hover fill, lettered
/// `menu_bar.item_label(OPEN).color`, else the hover label; pressed with its
/// menu closed `menu_bar.item(PRESSED).fill`, lettered
/// `menu_bar.item_label(PRESSED).color`, each else as with its menu open; in
/// a disabled bar `menu_bar.item(DISABLED).fill`, lettered
/// `menu_bar.item_label(DISABLED).color`, the title `open` names, there the
/// one under the pointer, asked with `HOVER` too where the theme states
/// `menu.interaction` ([`pointed`]); rounded by
/// `menu_bar.item(NONE).corners`. Where it states none, as a menu's row, from
/// `menu.item` and `menu.item_label` in the same states, a pressed title as
/// with its menu open, a disabled title
/// alike under the pointer and away from it, rounded by
/// `menu.item(NONE).corners`, else `menu.panel(NONE).corners`. A disabled
/// title whose stated colour is the one at rest, or that is stated none
/// while that opacity is below 1, is lettered in the one at rest at
/// `colors.disabled_opacity`. A label unstated under the pointer, open or
/// pressed is the title's own at rest ([`flat_label`]). Each other property
/// a status leaves unstated is iced's own flat button's (`button::text`).
fn title_style(
    r: &ResolvedTheme,
    index: usize,
    open: Rc<Cell<Option<usize>>>,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let style = title_look(r)?;
    Ok(move |theme: &Theme, status| style(theme, status, open.get() == Some(index)))
}

/// The [`title_style`] of a title whose menu is open, or not, as it is told.
fn title_look(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status, bool) -> iced_widget::button::Style + Clone + use<>,
> {
    use iced_widget::button::{self, Status};
    let (b, m) = (&r.menu_bar, &r.menu);
    let own = states_titles(r);
    let in_state_of = |state: WidgetState, [title, row]: [&'static str; 2]| -> Mapped<_> {
        let (item, label, home) = if own {
            (b.item(state), b.item_label(state), title)
        } else {
            (m.item(state), m.item_label(state), row)
        };
        Ok((state_fill_of(&item, home)?, state_text_color_of(&label)))
    };
    let (label, corners) = if own {
        (
            text_color_of(&b.item_label(WidgetState::NONE)),
            radius_of(&b.item(WidgetState::NONE)),
        )
    } else {
        (
            text_color_of(&m.item_label(WidgetState::NONE)),
            radius_of(&m.item(WidgetState::NONE))
                .or_else(|| radius_of(&m.panel(WidgetState::NONE))),
        )
    };
    let (hover, hover_label) = in_state_of(
        WidgetState::HOVER,
        ["menu_bar.item(HOVER).fill", "menu.item(HOVER).fill"],
    )?;
    let (open_fill, open_label) = in_state_of(
        WidgetState::OPEN,
        ["menu_bar.item(OPEN).fill", "menu.item(OPEN).fill"],
    )?;
    let (open_fill, open_label) = (open_fill.or(hover), open_label.or(hover_label));
    let (held_fill, held_label) = if own {
        in_state_of(WidgetState::PRESSED, ["menu_bar.item(PRESSED).fill"; 2])?
    } else {
        (None, None)
    };
    let (held_fill, held_label) = (held_fill.or(open_fill), held_label.or(open_label));
    let off = in_state_of(
        WidgetState::DISABLED,
        ["menu_bar.item(DISABLED).fill", "menu.item(DISABLED).fill"],
    )?;
    let off_pointed = if own {
        let state = pointed(
            WidgetState::DISABLED | WidgetState::HOVER,
            matches!(m.interaction, Some(native_theme::MenuInteraction::QMenu)),
        );
        in_state_of(state, ["menu_bar.item(HOVER|DISABLED).fill"; 2])?
    } else {
        off
    };
    // Lettered as at rest, a disabled title is dimmed by the theme's opacity.
    let opacity = r.colors.disabled_opacity;
    let dimmed = label.filter(|_| opacity < 1.0);
    let disabled = [off, off_pointed].map(|(fill, text)| {
        let as_enabled = off.1.is_none() || off.1 == label;
        let dim = |text: Color| text.scale_alpha(opacity);
        (
            fill,
            text.or(dimmed)
                .map(|text| if as_enabled { dim(text) } else { text }),
        )
    });
    Ok(move |theme: &Theme, status: Status, is_open: bool| {
        let shown = match status {
            Status::Disabled => status,
            _ if is_open => Status::Pressed,
            _ => status,
        };
        let rest = button::text(theme, Status::Active);
        let own = button::text(theme, shown);
        let (fill, text) = match shown {
            Status::Active => (None, None),
            Status::Hovered => (hover, hover_label),
            Status::Pressed if is_open => (open_fill, open_label),
            Status::Pressed => (held_fill, held_label),
            Status::Disabled if is_open => disabled[1],
            Status::Disabled => disabled[0],
        };
        button::Style {
            background: in_state(
                fill.map(|fill| Some(iced_core::Background::Color(fill))),
                None,
                (rest.background, own.background),
            ),
            text_color: flat_label(text, label, theme, shown),
            border: match corners {
                Some(radius) => own.border.rounded(radius),
                None => own.border,
            },
            ..own
        }
    })
}

/// A menu bar of `menus`, each a title and the entries of its menu
/// ([`panel`]), in `iced_aw`'s `MenuBar` styled by [`style`]: each title
/// the crate's button in `menu_bar.item` and `.item_label`, padded by
/// `menu_bar.item(NONE).padding`'s stated sides, else the rows'; no title
/// is a Tab stop and none looks disabled ([`bar_disabled`] draws a disabled
/// bar). The bar is padded by `menu_bar.bar(NONE).padding`'s stated sides
/// inside its stroke, which it draws on each side it states, over its fill
/// (adwaita's line along the bottom, under the titles, GN-48), as wide as
/// the row it stands in where it has one and as its titles where not, and
/// its titles stand
/// `menu_bar.item_gap` apart, each where stated, else none, as `iced_aw`'s;
/// a title's menu opens at its foot, lowered by
/// `menu_bar.menu_offset`'s second number where stated (kde-breeze: 0, 0
/// and 0, 0, K809, K810). A submenu opens `timings.menu_hover_open_ms` after the pointer came
/// to rest on its row, and stays `timings.menu_hover_close_ms` after it went
/// elsewhere in that row's menu, unless it reached the submenu; each where
/// stated, else as `iced_aw` has it. The title whose menu is open is
/// drawn as the bar's current item whether or not the pointer is on it:
/// `iced_aw` keeps its open title to itself, so the bar is wrapped in a
/// widget that follows it by the bar's own rules and tells the titles
/// through a cell they share. A click in an open menu on none of its
/// items closes the menus, as Qt's menu does. A title with no entries
/// opens no menu, which `iced_aw` cannot lay out, and is lit as an open
/// title until another title's menu opens or, once a menu has opened since
/// the bar opened, Escape clears the bar, as KDE's (K555 to K557). Escape closes a title's open menu and clears the
/// bar (K556).
///
/// Where the theme states `WinUiMenuFlyout` a title opens at the press and
/// the menus take WinUI's keys (windows.md E50 to E55): one row of the
/// deepest menu has the focus, which the pointer lights but does not move,
/// its ring showing once a key gave it; Enter and Space run it as they are
/// let go; Escape closes one menu, a title's giving its title the focus,
/// where Left and Right move it and Down, Enter and Space open. A row runs
/// at the release of a press that began on it. A press outside the menus
/// closes them, which no row reads.
///
/// Where it states `GtkPopoverMenu` a title opens at the press too, and a
/// second press on it closes its menu; the menus take GTK's keys
/// (gnome-rows.md GN-89.15 to GN-89.24): Down and Up, and Tab and Shift+Tab,
/// go round the rows, Return and Space run one or open its submenu as they
/// are pressed, Right opens a submenu, Left closes it, and elsewhere both go
/// to the neighbouring title's menu, right to left the other way; Home, End
/// and the page keys do nothing, as `iced_aw` keeps the scroll of a menu cut
/// to its window. A row stays current when the pointer leaves it, its
/// highlight alone going. A row runs at the release of any button that was
/// pressed on it, or on the title that opened the menu. Escape closes every
/// menu and, as a row that ran, gives the title the focus; F10 gives it to
/// the first. The widget that held it loses it at F10 and as a menu opens,
/// under a [`crate::window_scale`] alone: without one that widget keeps it.
/// One the application gives the focus as a row runs keeps it.
///
/// From right to left the first title is the rightmost and the rows are
/// mirrored, a submenu's arrow pointing left. `iced_aw` opens a menu and
/// its submenus towards the window's wider side of the title, so they open
/// to the left where the bar is in the window's right half.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menus or the
/// titles in a form the painter cannot draw, a `menu_bar.item_gap` that is
/// not a length of 0 or more, or a `menu_bar.menu_offset` with a shift
/// along the bar, which `iced_aw` cannot lay.
pub fn bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<Titled<'a, Message, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    bar_recording(r, menus, Vec::new(), Spots::default())
}

/// A menu bar as [`bar`] makes it, each title shown from a label read as
/// KDE's Qt reads a label with mnemonics, in `menu.item_label(NONE)`'s
/// text: `&x` marks x, the first mark its key, and `&&` is a literal `&`;
/// the marks are not shown (kde-more.md K257, K599 to K602). Its entries
/// read theirs where [`Entry::mnemonic`] made them.
///
/// Where the theme states a mnemonic mode (`typography.mnemonic_underline`:
/// KDE's `[Style] MnemonicsMode`), the marked characters of the titles and
/// of the open menus' rows are underlined while Alt is held, always or
/// never, as it says (K593 to K595), and the keys work under each mode
/// (K595): Alt and a title's letter opens its menu with its first row
/// current, titles sharing the letter in turn (K171, K590, K605); in an
/// open menu a row's letter, with Alt or not, triggers it and closes every
/// menu, or opens its submenu with the submenu's first row current, and
/// rows sharing a letter become current in turn (K580, K591, K606, K607,
/// K642); a letter no enabled row marks, another title's among them, does
/// nothing (K580, K608); Alt alone does nothing but show the line (K171,
/// K593). What each key does is `native_theme::fonts`' mnemonic functions'.
/// Where the theme states no mode, no line shows and no key reacts. The
/// application writes the `&`s, as in Qt: the connector chooses no letter
/// itself, as KDE's application framework does (K588, K589).
///
/// # Errors
///
/// As [`bar`].
pub fn mnemonic_bar<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<(&str, Vec<Entry<'a, Message, Renderer>>)>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    mnemonic_bar_recording(r, menus, Spots::default())
}

/// [`mnemonic_bar`], its open menus recording themselves in `spots`.
fn mnemonic_bar_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<(&str, Vec<Entry<'a, Message, Renderer>>)>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let text = TextLook::of(r, &r.menu.item_label(WidgetState::NONE));
    let mode = r.typography.mnemonic_underline;
    let mut marks = Vec::with_capacity(menus.len());
    let menus = menus
        .into_iter()
        .map(|(label, entries)| {
            let (shown, read) = Marks::read(label);
            marks.push(read.key);
            let title = MarkedTitle {
                text,
                shown,
                marks: read,
                mode,
                spots: Rc::clone(&spots),
            };
            (Element::new(title), entries)
        })
        .collect();
    bar_recording(r, menus, marks, spots)
}

/// How far below its title's foot a title's menu opens:
/// `menu_bar.menu_offset`'s second number (kde-breeze 0, K810), none where
/// unstated.
///
/// # Errors
///
/// [`crate::Unmapped`] where the offset is not finite, or moves the menu
/// along the bar: `iced_aw` stands a title's menu at the title's edge on
/// the side it opens to.
fn title_menu_drop(r: &ResolvedTheme) -> Mapped<f32> {
    match r.menu_bar.menu_offset {
        None => Ok(0.0),
        Some([along, down]) if along == 0.0 && down.is_finite() => Ok(down),
        Some(_) => Err(crate::Unmapped("menu_bar.menu_offset")),
    }
}

/// [`bar`], its titles marking `marks` in the bar's order (none where
/// empty), its open menus recording themselves in `spots`.
fn bar_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    menus: Vec<Titled<'a, Message, Renderer>>,
    marks: Vec<Option<char>>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let open = Rc::new(Cell::new(None));
    let [top, _] = look.vertical;
    let top = top + title_menu_drop(r)?;
    let mut roots = Vec::with_capacity(menus.len());
    let mut empty = Vec::with_capacity(menus.len());
    let mut keys = Vec::with_capacity(menus.len());
    let marks = from_start(marks, look.rtl);
    for (index, (title, entries)) in from_start(menus, look.rtl).into_iter().enumerate() {
        let title = title_button(r, (index, &open), &spots, title, true)?;
        empty.push(entries.is_empty());
        keys.push(key_entries(&entries));
        // A title with no entries opens no menu: `iced_aw` cannot lay one
        // out (`Menu::layout` indexes its first entry).
        roots.push(if entries.is_empty() {
            Item::new(title)
        } else {
            let menu = menu_of(&look, entries, Some(top), (0, None, Some(&spots)));
            Item::with_menu(title, menu)
        });
    }
    let part = r.menu_bar.bar(WidgetState::NONE);
    let row = row_of(&part, look.rtl);
    // The menus paint their panels themselves, as KDE lays a window.
    let style = style(r)?;
    let home = "menu_bar.bar(NONE)";
    let bar =
        spaced(r, &part, home, MenuBar::new(roots))?.style(under_the_titles(style.clone(), row));
    let wait = |ms: Option<u32>| ms.map(|ms| Duration::from_millis(u64::from(ms)));
    let titles = Element::new(Titles {
        alt_delay: look.alt_delay,
        content: bar.into(),
        open,
        empty,
        keys: keys.into(),
        marks: marks.into(),
        spots,
        delay: wait(r.timings.menu_hover_open_ms),
        close: wait(r.timings.menu_hover_close_ms),
        enabled: true,
        look: Some(look),
    });
    let titles = in_its_row(titles, style, row);
    lined(part, home, 1.0, titles)
}

/// `bar` with its titles `menu_bar.item_gap` apart, none where unstated,
/// `part`'s padding in from the inner edge of its line: each side the
/// stated one, none where unstated, and the line's width there (adwaita's
/// line on a row of its own under the titles, GN-48).
///
/// # Errors
///
/// [`crate::Unmapped`] where the gap, or at `home` a side of the line, is
/// not a length of 0 or more.
fn spaced<'a, Message, Renderer>(
    r: &ResolvedTheme,
    part: &PartStyle,
    home: &'static str,
    bar: MenuBar<'a, Message, Theme, Renderer>,
) -> Mapped<MenuBar<'a, Message, Theme, Renderer>>
where
    Renderer: iced_core::Renderer,
{
    let sides = super::tab_bar::stroke_sides(part, home)?;
    let [top, right, bottom, left] = sides;
    let line = Padding {
        top,
        right,
        bottom,
        left,
    };
    let bar = bar.padding(crate::mapping::padding_with_sides(part, sides, line));
    match r.menu_bar.item_gap {
        None => Ok(bar),
        Some(gap) if gap.is_finite() && gap >= 0.0 => Ok(bar.spacing(gap)),
        Some(_) => Err(crate::Unmapped("menu_bar.item_gap")),
    }
}

/// The end of its row the bar `part` has its titles at, where it is as wide
/// as the row: where it has a line, which runs along the whole row and not
/// under the titles alone, as a GtkPopoverMenuBar's does (GN-48).
fn row_of(part: &PartStyle, rtl: bool) -> Option<alignment::Horizontal> {
    (!matches!(part.stroke, native_theme::Stroke::None)).then_some(if rtl {
        alignment::Horizontal::Right
    } else {
        alignment::Horizontal::Left
    })
}

/// The style of `iced_aw`'s bar of a bar styled `style`: that style, but
/// where the bar is as wide as its `row` ([`row_of`]) with nothing drawn
/// under the titles, the row's box ([`in_its_row`]) drawing it.
fn under_the_titles(
    style: impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style + Clone,
    row: Option<alignment::Horizontal>,
) -> impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style + Clone {
    move |theme, status| {
        let style = style(theme, status);
        if row.is_none() {
            return style;
        }
        iced_aw::style::menu_bar::Style {
            bar_background: Background::Color(Color::TRANSPARENT),
            bar_border: Border::default(),
            bar_shadow: iced_core::Shadow::default(),
            ..style
        }
    }
}

/// `titles`, a bar styled `style`, in the box its line is drawn round: as
/// wide as the titles, or, where the bar is as wide as its `row`
/// ([`row_of`]), as that, filled as the bar, the titles at the row's end
/// the bar has them at. The bar itself stays as wide as its titles:
/// `iced_aw` takes a press, a release and a move anywhere in its bar as the
/// bar's own (iced_aw 0.14.1 `MenuBar::update`), so that the row's empty
/// part, were it the bar's, would open it with no title pressed.
fn in_its_row<'a, Message, Renderer>(
    titles: Element<'a, Message, Theme, Renderer>,
    style: impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style + 'a,
    row: Option<alignment::Horizontal>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let boxed = iced_widget::container(titles);
    let Some(side) = row else {
        return boxed.into();
    };
    boxed
        .width(Length::Fill)
        .align_x(side)
        .style(move |theme: &Theme| {
            let bar = style(theme, iced_aw::style::Status::Active);
            iced_widget::container::Style {
                background: Some(bar.bar_background),
                border: bar.bar_border,
                shadow: bar.bar_shadow,
                ..iced_widget::container::Style::default()
            }
        })
        .into()
}

/// A [`mnemonic_bar`]'s title: the text its label shows, laid out as the
/// unsplit text (kde-more.md K638), in the colour its button hands it,
/// its marked characters underlined where the theme's mode `mode` and Alt
/// held say (`fonts::mnemonic_line_shown`, K593 to K595), Alt as the bar
/// records it. While the line shows, where the theme states
/// `typography.mnemonic_line` `QtBand`, the pieces Qt draws it in are
/// centred on the width they are drawn at, in either direction (K638).
struct MarkedTitle {
    text: TextLook,
    shown: String,
    marks: Marks,
    mode: Option<native_theme::MnemonicUnderline>,
    spots: Spots,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MarkedTitle
where
    Renderer: text::Renderer<Font = iced_core::Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = self.text.size(renderer);
        let laid = Size::new(self.text.width(renderer, &self.shown), self.text.line(size));
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, laid))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let alt = self.spots.borrow().alt;
        let line = native_theme::fonts::mnemonic_line_shown(self.mode, alt);
        self.text.draw_marked(
            renderer,
            (&self.shown, &self.marks),
            line.then_some(MnemonicLineHost::MenuBarTitle),
            Point::new(bounds.x, bounds.center_y()),
            Place::Centre,
            style.text_color,
            *viewport,
        );
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        operation.text(None, layout.bounds(), &self.shown);
    }
}

/// A bar's `titles` as they stand from its left edge: the first one last in
/// a right-to-left context (`rtl`).
fn from_start<T>(mut titles: Vec<T>, rtl: bool) -> Vec<T> {
    if rtl {
        titles.reverse();
    }
    titles
}

/// A bar's title `title`, the `index`th, which reads the open one in
/// `open` and, on its way to another look, says so in `spots`.
fn title_button<'a, Message, Renderer>(
    r: &ResolvedTheme,
    (index, open): (usize, &Rc<Cell<Option<usize>>>),
    spots: &Spots,
    title: Element<'a, Message, Theme, Renderer>,
    enabled: bool,
) -> Mapped<Button<'a, Message, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let rows = stated_sides(
        &r.menu.item(WidgetState::NONE),
        iced_widget::button::DEFAULT_PADDING,
    );
    let padding = stated_sides(&r.menu_bar.item(WidgetState::NONE), rows);
    let style = title_style(r, index, Rc::clone(open))?;
    let button = Button::of_style(style, padding, title, enabled);
    Ok(match title_moves(r).filter(|_| enabled) {
        Some(moves) => {
            let open = Rc::clone(open);
            let spots = Rc::clone(spots);
            button.going(
                moves,
                Opens {
                    is: Box::new(move || open.get() == Some(index)),
                    style: Box::new(title_look(r)?),
                    moves_on: Box::new(move || spots.borrow_mut().titles_move = true),
                },
            )
        }
        None => button,
    })
}

/// How an enabled title's box goes from one state's look to the next's, the
/// part's that is drawn ([`title_style`]).
fn title_moves(r: &ResolvedTheme) -> Option<PartMoves> {
    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::OPEN,
    ];
    if states_titles(r) {
        let homes = (
            "menu_bar.item(NONE).transition",
            "menu_bar.item(NONE).fades",
        );
        PartMoves::of(r, homes, states, |state| r.menu_bar.item(state))
    } else {
        PartMoves::of(r, ITEM_MOTION, states, |state| r.menu.item(state))
    }
}

/// Reads the motion of a menu's rows and of a menu bar's titles of `r`, for
/// [`super::transitions_unmapped`].
pub(super) fn read_motions(r: &ResolvedTheme) {
    let _ = menu_look(r);
    let _ = title_moves(r);
}

/// A disabled menu bar of `titles`, laid out as [`bar`]: the bar in
/// `menu_bar.bar(DISABLED)`, each title in `menu_bar.item(DISABLED)` and
/// `.item_label(DISABLED)`, else iced's own flat button's, with `HOVER`
/// beside it under the pointer where the theme states `menu.interaction`
/// `QMenu` (kde-breeze). It opens no menu and takes no press and no key.
///
/// # Errors
///
/// As [`bar`].
pub fn bar_disabled<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    bar_disabled_recording(r, titles, Spots::default())
}

/// A disabled menu bar as [`bar_disabled`] makes it, each title shown from
/// a label read as [`mnemonic_bar`] reads it. It takes no key: a letter a
/// title marks goes on past it to the window, as a disabled KDE bar's
/// (kde-more.md K690: the bar is passed to `native_theme::fonts`'
/// mnemonic functions with no titles, not as titles each disabled), and
/// where the theme states a mnemonic mode its titles' marked characters
/// are underlined as an enabled bar's, in the disabled title's colour,
/// while Alt is held, always or never, as it says (K609, K690).
///
/// # Errors
///
/// As [`bar`].
pub fn mnemonic_bar_disabled<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<&str>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let text = TextLook::of(r, &r.menu.item_label(WidgetState::NONE));
    let mode = r.typography.mnemonic_underline;
    let spots = Spots::default();
    let titles = titles
        .into_iter()
        .map(|label| {
            let (shown, marks) = Marks::read(label);
            Element::new(MarkedTitle {
                text,
                shown,
                marks,
                mode,
                spots: Rc::clone(&spots),
            })
        })
        .collect();
    bar_disabled_recording(r, titles, spots)
}

/// [`bar_disabled`], its titles reading Alt from `spots`.
fn bar_disabled_recording<'a, Message, Renderer>(
    r: &ResolvedTheme,
    titles: Vec<Element<'a, Message, Theme, Renderer>>,
    spots: Spots,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = menu_look(r)?;
    let pointed = Rc::new(Cell::new(None));
    let mut roots = Vec::with_capacity(titles.len());
    for (index, title) in from_start(titles, look.rtl).into_iter().enumerate() {
        let title = title_button(r, (index, &pointed), &spots, title, false)?;
        roots.push(Item::new(title));
    }
    let (off, home) = (WidgetState::DISABLED, "menu_bar.bar(DISABLED)");
    let dim = part_opacity(r, off, off, |state| r.menu_bar.bar(state), home)?;
    let part = r.menu_bar.bar(off);
    let mut source = crate::mapping::styles::aw::menu_source(r)?;
    source.bar =
        crate::fill_of(&part, "menu_bar.bar(DISABLED).fill")?.map(|fill| fill.scale_alpha(dim));
    let row = row_of(&part, look.rtl);
    let style = crate::toolkit::styles::aw::menu_from(&source);
    let bar =
        spaced(r, &part, home, MenuBar::new(roots))?.style(under_the_titles(style.clone(), row));
    let titles = Element::new(Titles {
        alt_delay: look.alt_delay,
        content: bar.into(),
        open: pointed,
        empty: Vec::new(),
        keys: Rc::from([]),
        marks: Rc::from([]),
        spots,
        delay: None,
        close: None,
        enabled: false,
        look: None,
    });
    lined(part, home, dim, in_its_row(titles, style, row))
}

/// `bar`, a menu bar, with the rest of its part `part` that `iced_aw`'s
/// bar, which draws the fill alone, leaves out: its stroke on each side it
/// states (adwaita's line along the bottom, GN-48), drawn inside the bar
/// and over its fill ([`crate::paint::look_over`]); its outer shadows
/// round it, drawn under the bar ([`crate::paint::look_box`] with no fill
/// and no stroke), both at `opacity`. No preset states a shadow on
/// `menu_bar.bar`.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where the part states a value the
/// painter cannot draw, or an inner shadow, which under `iced_aw`'s fill
/// would not show and over it would lie over the titles.
pub(super) fn lined<'a, Message, Renderer>(
    part: PartStyle,
    home: &'static str,
    opacity: f32,
    bar: Element<'a, Message, Theme, Renderer>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let shadows = part.shadows.clone().filter(|layers| !layers.is_empty());
    if shadows
        .iter()
        .flat_map(|layers| layers.iter())
        .any(|layer| layer.inset)
    {
        return Err(crate::Unmapped(home));
    }
    let mut line = part.clone();
    line.fill = native_theme::Paint::None;
    line.shadows = None;
    line.stated = (line.stated)
        .difference(PartStated::FILL)
        .difference(PartStated::SHADOWS);
    let line = Look::of(&line, home, None)?.at_opacity(opacity);
    let lined = crate::paint::look_over(line, bar);
    if shadows.is_none() {
        return Ok(lined);
    }
    let mut under = part;
    under.fill = native_theme::Paint::None;
    under.stroke = native_theme::Stroke::None;
    under.stated = (under.stated)
        .difference(PartStated::FILL)
        .difference(PartStated::STROKE);
    let under = Look::of(&under, home, None)?.at_opacity(opacity);
    Ok(crate::paint::look_box(under, lined))
}

/// A menu bar that tells its titles which one has its menu open.
///
/// `iced_aw`'s `MenuBar` keeps its open title to itself (`MenuBarState` is
/// private, iced_aw 0.14.1 `src/widget/menu/menu_bar.rs`) and styles only
/// the fill under it. This follows the bar by the bar's own rules: it is
/// open while it has an overlay; the release that opens it, and a pointer
/// move over the bar while it is open, make the title under the pointer
/// the open one (`menu_bar.rs`, `try_open_menu` in
/// `src/widget/menu/common.rs`), and a move onto the bar off every title
/// makes none the open one, as `iced_aw` then closes the menu: the title
/// drawn open is the one whose menu is shown, or one with no entries
/// (`empty`), which opens no menu. Such a title, clicked or reached from an
/// open menu, holds the bar open with no menu as KDE's bar does (K555 to
/// K557): a press or a click on it, a press off the bar and the pointer
/// leaving the bar leave it lit, the pointer onto another title opens that
/// title's menu, and Escape clears the bar once a menu has opened since
/// the bar opened. Its
/// open menus wait `timings.menu_hover_open_ms` before they open a submenu
/// under the pointer and `timings.menu_hover_close_ms` before they close
/// one it left ([`Delayed`]). Where not `enabled` it opens nothing, and the
/// cell holds the title under the pointer as drawn.
struct Titles<'a, Message, Renderer> {
    /// [`MenuLook::alt_delay`], a disabled bar's too, whose `look` is none.
    alt_delay: Option<Duration>,
    content: Element<'a, Message, Theme, Renderer>,
    open: Rc<Cell<Option<usize>>>,
    /// Whether each title, from the bar's left edge, has no entries.
    empty: Vec<bool>,
    /// What each title's entries are to the keys, from the bar's left edge.
    keys: Rc<[Vec<KeyEntry>]>,
    /// Each title's mnemonic ([`mnemonic_bar`]), from the bar's left edge.
    marks: Rc<[Option<char>]>,
    spots: Spots,
    delay: Option<Duration>,
    close: Option<Duration>,
    enabled: bool,
    look: Option<Rc<MenuLook>>,
}

/// A bar's titles as the mnemonics see them, in the bar's order (its
/// first title the rightmost where `rtl`), from `marks` and `keys` as they
/// stand from its left edge.
fn title_items(marks: &[Option<char>], keys: &[Vec<KeyEntry>], rtl: bool) -> Vec<MnemonicItem> {
    let items = keys
        .iter()
        .enumerate()
        .map(|(index, entries)| {
            let mark = marks.get(index).copied().flatten();
            MnemonicItem::new(mark, true, !entries.is_empty())
        })
        .collect();
    from_start(items, rtl)
}

/// The title at `index` in a bar of `count` titles in the bar's order, as
/// it stands from the bar's left edge, or the other way: the same index
/// left to right, mirrored right to left.
fn bar_order(index: usize, count: usize, rtl: bool) -> Option<usize> {
    if rtl {
        count.checked_sub(1)?.checked_sub(index)
    } else {
        Some(index)
    }
}

/// The wait of a bar's open menus: the submenu row the pointer rests on
/// and the redraw at which it got there, the submenu row last let open,
/// with its menu's depth, the open submenu the pointer left, and the depth
/// of the menu the left button went down in. With it the title whose menu
/// is open, which a bar built anew while it is open takes from here, and
/// whether a menu has opened since the bar opened, which gives the bar the
/// keys (K555 to K557). And what the keys lead ([`Keyed`]), the title a
/// key moves to, which the bar opens at the next event it is handed
/// ([`Titles::switch`]), and whether the bar holds the keyboard focus, which
/// a key or the pointer moving it from one title to another gives it and a
/// press off the closed bar takes (K634, K635, K557).
#[derive(Debug, Default)]
struct Wait {
    title: Option<usize>,
    menued: bool,
    keyed: Option<Keyed>,
    switch: Option<usize>,
    focus: bool,
    /// Whether another widget held the keyboard focus at the last key
    /// press the bar took, as a [`crate::window_scale`] round the window
    /// found ([`crate::scale::focus_held`]); a key moving the bar then
    /// gives it no focus (KQ-W-4).
    others: bool,
    /// Whether Alt is held, which a bar made anew at a view hands its
    /// [`Record`] (kde-more.md K593: the line shows while Alt is held).
    alt: AltHeld,
    resting: Option<(Rectangle, Option<Instant>)>,
    released: Option<(Rectangle, usize)>,
    /// The row pressed to open its submenu, until that is open or the
    /// pointer off the row, where the pointer alone opens none
    /// ([`lit::is_rule`]).
    opening: Option<Rectangle>,
    left: Option<Closing>,
    pressed: Option<usize>,
    press: Press,
    /// Under `WinUiMenuFlyout`, what the menus keep of the focus
    /// [`Self::keyed`] holds.
    focused: winui::Focused,
    /// Under `GtkPopoverMenu`, the row last current while the pointer, which
    /// leads, is on none ([`gtk::kept`]).
    under: Option<Keyed>,
    /// Under `WinUiMenuFlyout` and `GtkPopoverMenu`, the title that has the
    /// keyboard focus with no menu open (E55, GN-89.23).
    at: Option<usize>,
    /// Left or Right came to that title, which has no entries (E116), from
    /// an open menu while another widget holds the focus: the title has the
    /// keys until one it does not take gives them back.
    lent: bool,
    /// A title had the focus as the first menu opened, or the key that
    /// closes the menus gives it: the open title has it once they are
    /// closed ([`Self::focus_title`]).
    returns: bool,
    /// How far the open menus have come, and those closed have gone.
    motions: Motions,
    /// A click ran a row, and the first menu stays a while
    /// ([`MenuLook::linger`]).
    linger: Linger,
}

impl Wait {
    /// A wait with nothing open, the bar's keyboard focus and another
    /// widget's, Alt's state and the press held kept.
    fn kept(&self) -> Self {
        Self {
            focus: self.focus,
            others: self.others,
            alt: self.alt,
            press: self.press.clone(),
            motions: self.motions.closed(),
            ..Self::default()
        }
    }
}

/// The title `letter`'s Alt+letter last opened or lit in any bar of the
/// thread, in its bar's order ([`super::mnemonic::last`]: the letter's next
/// press takes the next title sharing it, whatever letters came between,
/// and a bar made anew, in a new window too, takes the letter's turn on
/// from there, as a new window's first Alt+F in the same process opens the
/// title after the one the last Alt+F opened, kde-more.md K605), where it
/// is one of `titles` that marks `letter`: a bar's titles may change between
/// its views, and a title that does not mark the letter is dropped, not
/// handed to core, which would answer nothing and leave the letter dead.
fn last_title(titles: &[MnemonicItem], letter: char) -> Option<usize> {
    let marks = |last: &usize| {
        titles
            .get(*last)
            .and_then(|title| title.mark)
            .is_some_and(|mark| mark.to_lowercase().eq(letter.to_lowercase()))
    };
    match super::mnemonic::last(letter) {
        Some(MnemonicTarget::Title(title)) => Some(title).filter(marks),
        _ => None,
    }
}

/// What a key meets of one entry of a bar's menu: whether a key can make it
/// current (a row that publishes a message or opens a submenu; not a
/// separator, a heading or a disabled row: K573), whether it publishes one,
/// its mnemonic ([`Entry::mnemonic`]), its label as shown and its submenu's
/// entries.
#[derive(Clone, Debug, Default, PartialEq)]
struct KeyEntry {
    /// The application's name for it ([`Entry::id`]).
    id: Option<widget::Id>,
    enabled: bool,
    acts: bool,
    mark: Option<char>,
    label: String,
    submenu: Vec<KeyEntry>,
}

impl KeyEntry {
    /// The entry as the mnemonics see it.
    fn item(&self) -> MnemonicItem {
        MnemonicItem::new(self.mark, self.enabled, !self.submenu.is_empty())
    }

    /// Whether this is the entry `other` of another view: of its id, or
    /// where neither has one, of its label.
    fn is(&self, other: &Self) -> bool {
        self.id == other.id && (self.id.is_some() || self.label == other.label)
    }
}

/// What each entry of `entries` is to the keys.
fn key_entries<Message, Renderer>(entries: &[Entry<'_, Message, Renderer>]) -> Vec<KeyEntry> {
    entries
        .iter()
        .map(|entry| match &entry.kind {
            Kind::Row(row) => KeyEntry {
                id: entry.id.clone(),
                enabled: row.on_press.is_some() || !row.submenu.is_empty(),
                acts: row.on_press.is_some() && row.submenu.is_empty(),
                mark: row.marks.as_ref().and_then(|marks| marks.key),
                label: row.label.clone(),
                submenu: key_entries(&row.submenu),
            },
            Kind::Separator | Kind::Section(_) => KeyEntry::default(),
        })
        .collect()
}

/// The open menus as the keys lead them, as KDE's (K573 to K578): the row
/// each open submenu opened from, by its menu's depth, and the current row
/// of the deepest menu, none before a key made one current.
#[derive(Clone, Debug, Default, PartialEq)]
struct Keyed {
    chain: Vec<usize>,
    current: Option<usize>,
}

/// The first of `entries` a key can make current.
fn first_current(entries: &[KeyEntry]) -> Option<usize> {
    entries.iter().position(|entry| entry.enabled)
}

/// The entry a key can make current next after `from` in `entries`, or
/// before it (`down` false), round from the last to the first (K573: Down
/// and Up wrap); the first or the last where none is current.
fn next_current(entries: &[KeyEntry], from: Option<usize>, down: bool) -> Option<usize> {
    let count = entries.len();
    let Some(from) = from else {
        return if down {
            first_current(entries)
        } else {
            entries.iter().rposition(|entry| entry.enabled)
        };
    };
    (1..=count)
        .filter_map(|step| {
            let ahead = if down {
                Some(step)
            } else {
                count.checked_sub(step)
            };
            from.checked_add(ahead?)?.checked_rem(count)
        })
        .find(|at| entries.get(*at).is_some_and(|entry| entry.enabled))
}

/// An open submenu that waits to close: the row it opened from, the depth of
/// that row's menu and the redraw that found the pointer gone.
#[derive(Clone, Copy, Debug)]
struct Closing {
    opener: Rectangle,
    depth: usize,
    since: Option<Instant>,
}

/// The state of a disabled bar: whether Alt is held, which a bar made anew
/// at a view hands its [`Record`] (kde-more.md K690: a disabled bar's
/// titles show the line while Alt is held), and no [`Wait`], so that the
/// menus of a bar that is disabled while one is open are gone with the
/// bar's own state.
#[derive(Default)]
struct Disabled {
    alt: AltHeld,
}

impl Record {
    /// Hands the titles and the rows whether Alt counts as held, as their
    /// bar has it, a frame asked for where that changed.
    fn set_alt<Message>(&mut self, alt: AltHeld, shell: &mut Shell<'_, Message>) {
        if self.alt != alt.counts() {
            self.alt = alt.counts();
            shell.request_redraw();
        }
    }
}

/// The pointer off an open submenu and the row it opened from: that row, its
/// menu's depth, and a place on that menu's side away from the submenu,
/// which no line from that row to the submenu crosses (`iced_aw` keeps a
/// submenu open while the pointer is in the triangle of the last place on
/// its row and the submenu's near side, `SafeTriangle` in iced_aw 0.14.1
/// `src/widget/menu/common.rs`). It is at the pointer's height while the
/// pointer is in the menu, and beside every row that opens a submenu while
/// it is outside the menus; a menu of such rows alone, with no padding above
/// or below them, has none.
struct Left {
    opener: Rectangle,
    depth: usize,
    aside: Option<Point>,
    /// Whether the submenu lies to the right of the menu.
    rightward: bool,
    /// Whether the pointer is in none of the open menus.
    outside: bool,
}

/// The `x` in `area` farthest from its right side, or from its left.
fn far_side(area: Rectangle, from_right: bool) -> f32 {
    if from_right {
        area.x
    } else {
        (area.x + area.width).next_down()
    }
}

/// The boxes `iced_aw` lays the open menus' entries in, outermost first, of
/// the overlay's `layout`: the bar, its titles, then one node per open menu,
/// whose second child is that box (iced_aw 0.14.1
/// `src/widget/menu/menu_bar_overlay.rs`, `layout`; `menu_tree.rs`,
/// `Menu::layout`).
fn open_menus(layout: Layout<'_>) -> Vec<Option<Rectangle>> {
    layout
        .children()
        .nth(2)
        .map(|menus| {
            menus
                .children()
                .map(|menu| menu.children().nth(1).map(|items| items.bounds()))
                .collect()
        })
        .unwrap_or_default()
}

/// The title of the bar laid out at `layout` under `cursor`: the bar's
/// titles are its layout's first child's children.
fn title_at(layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
    title_among(layout.children().next(), cursor)
}

/// Which of the `titles` laid out is under `cursor`.
fn title_among(titles: Option<Layout<'_>>, cursor: mouse::Cursor) -> Option<usize> {
    titles?
        .children()
        .position(|title| cursor.is_over(title.bounds()))
}

impl<Message, Renderer> Titles<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    /// Opens the title `target` as a key moved the bar to it (K575,
    /// K629, K630): the menus open close and `target`'s opens with its
    /// first row current, or, where it has no entries, it is lit with none
    /// open; the bar then holds the keyboard focus, but where another widget
    /// held it at the last key press the bar took ([`Wait::others`], KQ-W-4,
    /// K634: the bar takes no focus from a line edit; without a
    /// [`crate::window_scale`] round the window the bar cannot know and
    /// takes it); GTK's takes it from that widget where no menu was open
    /// ([`Wait::take_focus`]). `iced_aw` opens a title
    /// at a click alone, so the bar is handed the pointer off itself, which
    /// closes its menus, and a click on `target` (iced_aw 0.14.1
    /// `MenuBar::update`), its messages none of the application's.
    #[allow(clippy::too_many_arguments)]
    fn switch(
        &mut self,
        tree: &mut Tree,
        target: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some(title) = layout
            .children()
            .next()
            .and_then(|titles| titles.children().nth(target))
            .map(|title| title.bounds().center())
        else {
            return;
        };
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        let bounds = layout.bounds();
        let off = Point::new(bounds.x, bounds.y + bounds.height);
        let mut none = Vec::new();
        let mut quiet = Shell::new(&mut none);
        let content = self.content.as_widget_mut();
        for (event, at) in [
            (
                Event::Mouse(mouse::Event::CursorMoved { position: off }),
                off,
            ),
            (
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                title,
            ),
            (
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                title,
            ),
        ] {
            let cursor = mouse::Cursor::Available(at);
            content.update(
                child, &event, layout, cursor, renderer, clipboard, &mut quiet, viewport,
            );
        }
        shell.invalidate_layout();
        shell.request_redraw();
        let opens = self.open.replace(Some(target)).is_none();
        let gtk = self.look.as_deref().is_some_and(gtk::is_rule);
        let current = self
            .keys
            .get(target)
            .and_then(|entries| first_current(entries));
        if let Some(wait) = state_mut::<Wait>(tree) {
            *wait = Wait {
                title: Some(target),
                menued: true,
                focus: wait.focus || !wait.others,
                keyed: current.map(|current| Keyed {
                    chain: Vec::new(),
                    current: Some(current),
                }),
                focused: winui::Focused::by_key(),
                returns: wait.returns || wait.at.is_some(),
                ..wait.kept()
            };
            if gtk && opens {
                wait.take_focus();
            }
        }
    }

    /// Takes Alt and a letter pressed while every menu is closed, a title
    /// with no entries lit or not, where the theme's mnemonics take keys:
    /// whether it took it. What it does is
    /// `native_theme::fonts::mnemonic_on_closed_bar`'s: the title the letter
    /// marks opens with its first row current (K171, K590, K599), or, where
    /// it has no entries, is lit with none open as a click lights it, the
    /// bar not taking the keyboard focus (K653); titles sharing it in turn,
    /// the lit ones among them (K605, K654); a disabled title takes its
    /// letter's press, opening nothing (K609, K680); Alt alone and a letter
    /// no title marks open nothing, and the key goes on.
    /// A title a mnemonic opens from a lit one gives the bar the keyboard
    /// focus (K610 (6)); from a bar with none lit it leaves the focus as it
    /// was: which it holds then was not measured.
    #[allow(clippy::too_many_arguments)]
    fn mnemonic(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> bool {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        let Some(look) = self.look.as_ref().map(Rc::clone) else {
            return false;
        };
        let lit = self.open.get();
        let menu_open = lit.is_some_and(|title| !self.empty.get(title).copied().unwrap_or(false));
        if !self.enabled || menu_open || !native_theme::fonts::mnemonic_keys_active(look.mnemonic) {
            return false;
        }
        let Some(key @ MnemonicKey::Char { ch, alt: true, .. }) =
            mnemonic_key(key, modified_key, *modifiers)
        else {
            return false;
        };
        let letter: char = ch.to_lowercase().next().unwrap_or(ch);
        let Some(wait) = state_of::<Wait>(tree) else {
            return false;
        };
        let focus = wait.focus;
        let titles = title_items(&self.marks, &self.keys, look.rtl);
        // Where the window's controls mark letters too, the window asked
        // core for the bar and them as one (`super::mnemonic::dispatch`),
        // and kept the letter's last target itself.
        let (action, asked) = match super::mnemonic::dispatched() {
            Some(action) => (action, true),
            None => {
                let last = last_title(&titles, letter);
                let action = native_theme::fonts::mnemonic_on_closed_bar(&titles, key, last);
                (action, false)
            }
        };
        let keep = |index| {
            if !asked {
                super::mnemonic::set_last(letter, MnemonicTarget::Title(index));
            }
        };
        match action {
            // K609, K680: a disabled title takes the press; nothing opens or
            // shows, and the focus stays where it was.
            Some(MnemonicAction::DisabledTitle(index)) => {
                keep(index);
                shell.capture_event();
                true
            }
            Some(MnemonicAction::OpenTitle(index) | MnemonicAction::LightTitle(index)) => {
                let Some(target) = bar_order(index, titles.len(), look.rtl) else {
                    return false;
                };
                let lights = matches!(action, Some(MnemonicAction::LightTitle(_)));
                // WinUI's title without entries opens nothing (E55), nor does
                // GTK's here, which was not measured.
                if lights && (winui::is_rule(&look) || gtk::is_rule(&look)) {
                    keep(index);
                    shell.capture_event();
                    return true;
                }
                if lit != Some(target) {
                    self.switch(tree, target, layout, renderer, clipboard, shell, viewport);
                }
                if let Some(wait) = state_mut::<Wait>(tree) {
                    wait.focus = focus || (lit.is_some() && !lights && !wait.others);
                    if lights {
                        wait.menued = false;
                    }
                }
                keep(index);
                shell.capture_event();
                true
            }
            Some(MnemonicAction::Nothing) => {
                shell.capture_event();
                true
            }
            _ => false,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Titles<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        if self.enabled {
            tree::Tag::of::<Wait>()
        } else {
            tree::Tag::of::<Disabled>()
        }
    }

    fn state(&self) -> tree::State {
        if self.enabled {
            tree::State::new(Wait::default())
        } else {
            tree::State::new(Disabled::default())
        }
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        if let Some(wait) = state_mut::<Wait>(tree) {
            self.open.set(wait.title);
            self.spots.borrow_mut().alt = wait.alt.counts();
        }
        if let Some(disabled) = state_mut::<Disabled>(tree) {
            self.spots.borrow_mut().alt = disabled.alt.counts();
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.content.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if !self.enabled {
            self.open.set(title_at(layout, cursor));
        }
        if let Some(child) = tree.children.first() {
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
        // The title that has the keyboard focus under WinUI's rule or GTK's.
        let at = state_of::<Wait>(tree).and_then(|wait| wait.at);
        if let (None, Some(at), Some(look)) = (self.open.get(), at, &self.look)
            && let Some(title) =
                (layout.children().next()).and_then(|titles| titles.children().nth(at))
        {
            let [_, ring] = look.rings;
            winui::paint_focus(renderer, ring, title.bounds(), *viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        // The titles, for a window whose controls mark letters too
        // (`super::mnemonic::dispatch`); a disabled bar's take no key
        // (K688 to K690), nor a bar whose theme states no menu model.
        if let (true, Some(look)) = (self.enabled, self.look.as_ref())
            && look.rule.is_some()
            && native_theme::fonts::mnemonic_keys_active(look.mnemonic)
        {
            let lit = state_of::<Wait>(tree).and_then(|wait| wait.title);
            let mut bar = super::mnemonic::BarSpot {
                titles: title_items(&self.marks, &self.keys, look.rtl),
                open: lit.is_some_and(|title| !self.empty.get(title).copied().unwrap_or(false)),
            };
            operation.custom(None, layout.bounds(), &mut bar);
        }
        if let Some(wait) = state_mut::<Wait>(tree) {
            wait.take_lent(&self.keys, layout.bounds(), operation);
        }
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !self.enabled && !reaches_disabled(event) {
            return;
        }
        if let (Some(held), Some(wait)) = (crate::scale::focus_held(), state_mut::<Wait>(tree)) {
            wait.others = held;
            if held && !wait.lent && wait.at.take().is_some() {
                shell.request_redraw();
            }
        }
        if let Some(target) = state_mut::<Wait>(tree).and_then(|wait| wait.switch.take()) {
            self.switch(tree, target, layout, renderer, clipboard, shell, viewport);
        }
        let closed_focus_lost = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && self.open.get().is_none()
            && !cursor.is_over(layout.bounds());
        if closed_focus_lost && let Some(wait) = state_mut::<Wait>(tree) {
            wait.focus = false;
            if wait.at.take().is_some() {
                shell.request_redraw();
            }
        }
        let delay = self.alt_delay;
        let alt = state_mut::<Wait>(tree).map(|wait| {
            // The open menus have had the event: a press they closed at is
            // over too.
            if press::ends(event) {
                wait.press.end();
            }
            wait.alt.see(event, delay, shell);
            wait.alt
        });
        let alt = alt.or_else(|| {
            state_mut::<Disabled>(tree).map(|disabled| {
                disabled.alt.see(event, delay, shell);
                disabled.alt
            })
        });
        if let Some(alt) = alt {
            self.spots.borrow_mut().set_alt(alt, shell);
        }
        let qt_keys = self.look.as_deref().is_some_and(|look| look.qt_keys);
        let rule = self.look.as_deref().and_then(|look| look.rule);
        if rule.is_some()
            && self.mnemonic(tree, event, layout, renderer, clipboard, shell, viewport)
        {
            return;
        }
        let winui = self.look.as_deref().is_some_and(winui::is_rule);
        let gtk = self.look.as_deref().is_some_and(gtk::is_rule);
        if (winui || gtk)
            && self.enabled
            && self.open.get().is_none()
            && self.closed(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            )
        {
            return;
        }
        // A closed bar that holds the keyboard focus (K634) keeps a further
        // Escape, nothing changing (KQ-W-1); its other keys go on (KQ-W-2).
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        }) = event
            && qt_keys
            && self.enabled
            && self.open.get().is_none()
            && state_of::<Wait>(tree).is_some_and(|wait| wait.focus)
        {
            shell.capture_event();
            return;
        }
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        let content = self.content.as_widget_mut();
        let pointed = || title_at(layout, cursor);
        let was = self.open.get();
        let empty = |title: usize| self.empty.get(title).copied().unwrap_or(false);
        // A title with no entries drawn open holds the bar open with no menu,
        // as KDE's bar holds it (K555 to K557): a move off the bar, a press
        // or a click on that title leave it lit, which `iced_aw` would close
        // (iced_aw 0.14.1 `MenuBar::update`); a press off the bar reaches no
        // bar. Escape clears it where a menu has opened since the bar opened,
        // which gave the bar the keys, through the move off the bar
        // `iced_aw` closes it at; else it leaves it, as the bar's.
        let held = qt_keys
            && self.enabled
            && was.is_some_and(empty)
            && content
                .overlay(child, layout, renderer, viewport, Vector::ZERO)
                .is_some();
        if held {
            let menued = state_of::<Wait>(tree).is_some_and(|wait| wait.menued || wait.focus);
            let Some(child) = tree.children.first_mut() else {
                return;
            };
            match event {
                Event::Mouse(mouse::Event::CursorMoved { .. })
                    if !cursor.is_over(layout.bounds()) =>
                {
                    return;
                }
                Event::Mouse(
                    mouse::Event::ButtonPressed(mouse::Button::Left)
                    | mouse::Event::ButtonReleased(mouse::Button::Left),
                ) if pointed() == was => {
                    shell.capture_event();
                    return;
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if menued => {
                    let bounds = layout.bounds();
                    let off = Point::new(bounds.x, bounds.y + bounds.height);
                    content.update(
                        child,
                        &Event::Mouse(mouse::Event::CursorMoved { position: off }),
                        layout,
                        mouse::Cursor::Available(off),
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                    shell.capture_event();
                }
                _ => content.update(
                    child, event, layout, cursor, renderer, clipboard, shell, viewport,
                ),
            }
        } else {
            content.update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        if !self.enabled {
            // The title under the pointer, which the next draw records.
            if pointed() != self.open.get() {
                shell.request_redraw();
            }
            return;
        }
        let is_open = |content: &mut dyn Widget<Message, Theme, Renderer>, child: &mut Tree| {
            content
                .overlay(child, layout, renderer, viewport, Vector::ZERO)
                .is_some()
        };
        let bar_open = is_open(content, child);
        let open = match event {
            _ if !bar_open => None,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if was.is_none() => {
                pointed()
            }
            // On the bar off every title `iced_aw` closes the open menu, the
            // bar among the boxes a pointer leaves a menu for (iced_aw 0.14.1
            // `Menu::update`), and opens none.
            Event::Mouse(mouse::Event::CursorMoved { .. }) => match pointed() {
                Some(title) => Some(title),
                None if cursor.is_over(layout.bounds()) => None,
                None => was,
            },
            _ => was,
        };
        if open != was {
            self.open.set(open);
            // The pointer moving the bar from one title to another gives it
            // the keyboard focus (K557, K568).
            let moved = was.is_some()
                && open.is_some()
                && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
            // WinUI's first row has the focus at every title's opening (E53).
            let current = (open.filter(|_| was.is_none() || winui))
                .and_then(|title| self.keys.get(title))
                .and_then(|entries| keys::current_at_opening(rule, entries));
            if let Some(wait) = state_mut::<Wait>(tree) {
                let back = was.filter(|_| open.is_none() && wait.returns);
                *wait = Wait {
                    title: open,
                    keyed: current.map(|current| Keyed {
                        chain: Vec::new(),
                        current: Some(current),
                    }),
                    menued: bar_open && (wait.menued || open.is_some_and(|title| !empty(title))),
                    focus: wait.focus || moved,
                    focused: if winui {
                        winui::Focused::by_pointer()
                    } else {
                        winui::Focused::default()
                    },
                    returns: open.is_some() && (wait.returns || wait.at.is_some()),
                    ..wait.kept()
                };
                if let Some(title) = back {
                    wait.return_to(title, gtk);
                }
                if gtk && was.is_none() {
                    wait.take_focus();
                }
            }
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .content
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        if !self.enabled {
            return None;
        }
        let Tree {
            state, children, ..
        } = tree;
        let child = children.first_mut()?;
        let Some(inner) =
            self.content
                .as_widget_mut()
                .overlay(child, layout, renderer, viewport, translation)
        else {
            let tree::State::Some(state) = state else {
                return None;
            };
            let wait = state.downcast_mut::<Wait>()?;
            wait.linger = Linger::default();
            return leave::leaving(&wait.motions, self.look.as_deref()?);
        };
        match (state, &self.look) {
            (tree::State::Some(state), Some(look)) => match state.downcast_mut::<Wait>() {
                Some(wait) => {
                    self.spots.borrow_mut().press = wait.press.clone();
                    Some(overlay::Element::new(Box::new(Delayed {
                        inner,
                        look: Rc::clone(look),
                        spots: Rc::clone(&self.spots),
                        delay: self.delay,
                        close: self.close,
                        title: self.open.get(),
                        open: Rc::clone(&self.open),
                        keys: Rc::clone(&self.keys),
                        marks: Rc::clone(&self.marks),
                        wait,
                    })))
                }
                None => Some(inner),
            },
            _ => Some(inner),
        }
    }
}

/// What a release of the left button does to a bar's open menus
/// ([`Delayed::release`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Release {
    /// Nothing: the menus stay open, no row acts.
    Keep,
    /// The menus close, no row acts.
    Close,
    /// The row under the pointer in the menu at this depth acts, and the
    /// menus close once a row has acted. A row pressed and released over
    /// itself acts too, where no draw has recorded the menus yet.
    Act(usize),
}

/// A bar's open menus, held back from a submenu row: while the pointer
/// rests on a row that opens a submenu not yet let open, for less than
/// `delay`, every event but a press reaches the menus with no pointer
/// (`iced_aw` then opens and closes nothing: `rec` in iced_aw 0.14.1
/// `src/widget/menu/menu_bar_overlay.rs`), so the menu open before stays
/// open. The wait starts at the first redraw after the pointer got there
/// and ends at a redraw `delay` later, which reaches the menus with the
/// pointer and opens the submenu; a press opens it at once. With no
/// `delay` nothing is held. Where `close` is stated, an open submenu whose
/// row the pointer left stays for `close` in the same way
/// ([`Delayed::handed`]), wherever the pointer is then, outside the menus
/// and the window too: the pointer reaching the submenu, or back on its
/// row, keeps it, a row with a submenu of its own opens that one in its
/// place after `delay`, and another title of the bar opens its menu at
/// once. With no `close` it closes as
/// `iced_aw` has it. A release of the left button acts and closes
/// the menus as Qt's does ([`Delayed::release`]): a click on none of a
/// menu's items (beside them in the panel's side padding or line, above a
/// submenu's first row, in the panel's top or bottom padding) closes them
/// without acting, and a press in one menu released in another does
/// nothing. Each draw starts the bar's [`Record`] anew: each open menu's
/// entries' box from the overlay's layout, its panel laid as a window and
/// how far that moved it, and the rows and items its entries record, each
/// as laid out and as drawn. The pointer is tested against the boxes as
/// drawn; `iced_aw`, which opens the submenus by its own layout, is handed
/// it where `iced_aw` laid the row drawn under it.
struct Delayed<'b, Message, Renderer> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
    look: Rc<MenuLook>,
    spots: Spots,
    delay: Option<Duration>,
    close: Option<Duration>,
    /// The title whose menu is open.
    title: Option<usize>,
    /// The bar's open title, which a close here clears.
    open: Rc<Cell<Option<usize>>>,
    /// What each title's entries are to the keys ([`Titles::keys`]).
    keys: Rc<[Vec<KeyEntry>]>,
    /// Each title's mnemonic ([`Titles::marks`]).
    marks: Rc<[Option<char>]>,
    wait: &'b mut Wait,
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Tells the rows what, with their own hover and press, decides the state
    /// each is drawn in ([`EntryWidget::now`]): at a redraw request before
    /// the menus have it, and as they are drawn.
    fn tell(&self, layout: Layout<'_>, cursor: mouse::Cursor) {
        let mut record = self.spots.borrow_mut();
        record.waiting = self.wait.left.map(|left| left.opener);
        let keyed = self.wait.keyed.as_ref();
        if winui::is_rule(&self.look) {
            let focused = self.wait.focused;
            record.focus = keyed.and_then(|keyed| focused.row(keyed.chain.len(), keyed.current));
        } else {
            record.keyed = keyed.map(|keyed| {
                (keyed.chain.iter().copied().map(Some))
                    .chain([keyed.current])
                    .collect()
            });
        }
        record.point(&open_menus(layout), &self.look, cursor);
    }

    /// Asks for the next frame where a title on its way asked `iced_aw` for
    /// it, which hands the titles under an open menu a redraw of its own and
    /// drops what they ask for (iced_aw 0.14.1
    /// `src/widget/menu/menu_bar_overlay.rs`, `update`).
    fn ask_for_titles(&self, shell: &mut Shell<'_, Message>) {
        if std::mem::take(&mut self.spots.borrow_mut().titles_move) {
            shell.request_redraw();
        }
    }

    /// The menus open in `layout`, by depth: the title's by the title, below
    /// the bar or above it, a submenu by the row it opened from, as its layout
    /// recorded it ([`Record::opened`]), up or down from the row of the menu
    /// before it, as the last draw recorded them, that it is level with.
    fn openings(&self, layout: Layout<'_>) -> Vec<Option<Opening>> {
        let bar = layout.children().next().map(|bar| bar.bounds());
        let record = self.spots.borrow();
        (open_menus(layout).into_iter().enumerate())
            .map(|(depth, items)| {
                let items = items?;
                let Some(opener) = depth.checked_sub(1) else {
                    return Some(Opening {
                        of: self.title?,
                        down: bar.is_none_or(|bar| items.center_y() >= bar.center_y()),
                    });
                };
                let rows = (record.rows.iter())
                    .filter(|spot| spot.depth == opener && spot.submenu)
                    .map(|spot| spot.bounds);
                Some(Opening {
                    of: record.from.get(depth).copied().flatten()?,
                    down: opens_down(items, rows),
                })
            })
            .collect()
    }

    /// Closes every open menu and clears the bar: `iced_aw` closes its menus
    /// on a resize (iced_aw 0.14.1 `src/widget/menu/menu_bar_overlay.rs`,
    /// `update`), the one way to close them from outside. The bar keeps the
    /// keyboard focus where it held it (K634), and its last mnemonic's
    /// place among the titles sharing a letter (K654); the open title has it
    /// where [`Wait::returns`] says.
    fn shut(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
        self.inner
            .as_overlay_mut()
            .update(&resized, layout, cursor, renderer, clipboard, shell);
        let title = self.title.filter(|_| self.wait.returns);
        self.wait.press.set_on(None);
        *self.wait = self.wait.kept();
        if let Some(title) = title {
            self.wait.return_to(title, gtk::is_rule(&self.look));
        }
        self.open.set(None);
        shell.request_redraw();
    }

    /// [`Self::shut`] by an event that goes no further.
    fn close_all(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.shut(layout, cursor, renderer, clipboard, shell);
        shell.capture_event();
    }

    /// The entries of the menu the open submenus `chain` lead to from the
    /// open title's.
    fn entries(&self, chain: &[usize]) -> Option<&[KeyEntry]> {
        let mut entries = self.keys.get(self.title?)?.as_slice();
        for at in chain {
            entries = entries.get(*at)?.submenu.as_slice();
        }
        Some(entries)
    }

    /// The row at `index` of the open menu at `depth`, as `iced_aw` laid it
    /// out, as last drawn ([`Record::rows`]).
    fn row(&self, depth: usize, index: usize) -> Option<Rectangle> {
        let record = self.spots.borrow();
        let spot = record
            .rows
            .iter()
            .find(|spot| spot.depth == depth && spot.index == index)?;
        Some(spot.bounds)
    }

    /// The rows the submenus down to the open menu at `depth` opened from,
    /// outermost first ([`Self::opener`]). None where one is not found.
    fn chain(
        &mut self,
        depth: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Vec<usize>> {
        let mut chain = Vec::with_capacity(depth);
        for depth in 0..depth {
            let opener = self.opener(depth, layout, renderer, clipboard)?;
            let record = self.spots.borrow();
            let spot =
                (record.rows.iter()).find(|spot| spot.depth == depth && spot.bounds == opener)?;
            chain.push(spot.index);
        }
        Some(chain)
    }

    /// What the keys lead of the `open` menus: as last led, where the menus
    /// are the same; else from the menus as the pointer left them, each
    /// submenu's row ([`Self::chain`]), and the row under the pointer in
    /// the deepest menu as the current one, or under GTK's rule the one it
    /// left ([`gtk::kept`]). None where a row is not found.
    fn keyed_now(
        &mut self,
        open: usize,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Keyed> {
        let deepest = open.checked_sub(1)?;
        if let Some(keyed) = &self.wait.keyed
            && keyed.chain.len() == deepest
        {
            return Some(keyed.clone());
        }
        let chain = self.chain(deepest, layout, renderer, clipboard)?;
        let current = cursor.position().and_then(|point| {
            let record = self.spots.borrow();
            record
                .rows
                .iter()
                .find(|spot| spot.depth == deepest && spot.enabled && spot.shown.contains(point))
                .map(|spot| spot.index)
        });
        let current = current.or_else(|| {
            gtk::kept(
                self.wait.under.as_ref(),
                &chain,
                self.entries(&chain).unwrap_or_default(),
            )
        });
        Some(Keyed { chain, current })
    }

    /// Hands the open menus the pointer moved to `point`, laid out, its
    /// messages none of the application's: `iced_aw` opens and closes
    /// submenus by the pointer alone.
    fn move_inner(
        &mut self,
        point: Point,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut none = Vec::new();
        let mut quiet = Shell::new(&mut none);
        self.inner.as_overlay_mut().update(
            &Event::Mouse(mouse::Event::CursorMoved { position: point }),
            layout,
            mouse::Cursor::Available(point),
            renderer,
            clipboard,
            &mut quiet,
        );
        self.wait.resting = None;
        self.wait.left = None;
        self.wait.released = None;
        self.wait.opening = None;
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Triggers the row at `index` of the open menu at `depth`, as Return
    /// or its mnemonic triggers it (K577, K580): the row publishes its
    /// message at a redraw the open menus are handed, and every menu
    /// closes, GTK's giving the title the focus (gnome-rows.md GN-89.24).
    /// Whether it published.
    fn trigger(
        &mut self,
        at: (usize, usize),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let acted = self.publish(at, layout, renderer, clipboard, shell);
        if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        }
        acted
    }

    /// Starts the wait a click leaves ([`MenuLook::linger`]): the title's
    /// menu stays, and the submenus go at once, closed by the pointer as
    /// [`Self::close_deepest`] closes one, which closes those below it too.
    fn linger(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.close_deepest(1, layout, renderer, clipboard, shell) {
            self.wait.keyed = None;
        }
        self.wait.linger.begin(shell);
    }

    /// Triggers the row at `at` as [`Self::trigger`] does, by a click: the
    /// title's menu stays `timings.menu_linger_ms` where the theme states it.
    /// Whether it published.
    fn click(
        &mut self,
        at: (usize, usize),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.look.linger.is_none() {
            return self.trigger(at, layout, cursor, renderer, clipboard, shell);
        }
        let acted = self.publish(at, layout, renderer, clipboard, shell);
        if acted {
            self.linger(layout, renderer, clipboard, shell);
            shell.capture_event();
        }
        acted
    }

    /// Makes the row at `index` of the open menu at `depth` publish its
    /// message, as [`Self::trigger`] says. Whether it published.
    fn publish(
        &mut self,
        (depth, index): (usize, usize),
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.spots.borrow_mut().trigger = Some((depth, index));
        self.inner.as_overlay_mut().update(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.trigger = None;
            std::mem::take(&mut record.acted)
        };
        if acted {
            self.wait.returns |= gtk::is_rule(&self.look);
        }
        acted
    }

    /// Opens the submenu of the row at `index` of `entries`, the open menu
    /// at `depth`, its first row current, as Right, Return or its mnemonic
    /// opens it (K576, K580, K642): the pointer is handed to the row, laid
    /// out as last drawn ([`Self::row`]), which opens it at once.
    fn open_submenu(
        &mut self,
        keyed: &mut Keyed,
        (entries, depth, index): (&[KeyEntry], usize, usize),
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(row) = self.row(depth, index) else {
            return;
        };
        self.move_inner(row.center(), layout, renderer, clipboard, shell);
        keyed.chain.push(index);
        keyed.current = entries
            .get(index)
            .and_then(|entry| first_current(&entry.submenu));
    }

    /// Closes the deepest open menu, a submenu, as Left and Escape close it
    /// (K576, K578): the pointer is handed to its parent menu beside it,
    /// where no row opens a submenu and no line from the submenu's row to
    /// it crosses ([`Left::aside`]). Whether it closed.
    fn close_deepest(
        &mut self,
        depth: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let menus = open_menus(layout);
        let Some(parent_depth) = depth.checked_sub(1) else {
            return false;
        };
        let (Some(parent), Some(submenu)) = (
            menus.get(parent_depth).copied().flatten(),
            menus.get(depth).copied().flatten(),
        ) else {
            return false;
        };
        let Some(y) = self.beside(parent, parent_depth) else {
            return false;
        };
        let rightward = submenu.center_x() >= parent.center_x();
        let point = Point::new(far_side(parent, rightward), y);
        self.move_inner(point, layout, renderer, clipboard, shell);
        true
    }

    /// Takes a key pressed while the bar is open, as KDE's menus take it:
    /// whether it took it. In an open menu (K573 to K580): Down and Up move
    /// the current row to the next one a key can make current, round at the
    /// ends, from none to the first or the last; Home and End to the first
    /// and the last; Page Up and Page Down the same from a current row, and
    /// nothing from none; Return and Enter trigger the current row and close
    /// every menu, open its submenu with the first row current, and make the
    /// first row current where none is; the arrow towards a submenu opens
    /// the current row's, the other closes the deepest submenu, its row then
    /// current; Escape closes the deepest submenu; Right and Left elsewhere
    /// move the bar to the next title on the screen's right or left, round
    /// at the ends (K630); Space and every other plain key do nothing.
    /// On a title with no entries lit with none open, Right and Left move the
    /// bar where it holds the keys (K568, K635), and no other key is
    /// taken. Escape with no submenu open is the bar's close.
    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::key::Named;
        use native_theme::fonts::{self, BarKey, MenuBarAction};
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        if !self.look.qt_keys {
            return self.look.rule.is_some_and(|rule| {
                self.key_by(rule, event, layout, cursor, renderer, clipboard, shell)
            });
        }
        let Some(title) = self.title else {
            return false;
        };
        let letter = mnemonic_key(key, modified_key, *modifiers)
            .filter(|key| matches!(key, MnemonicKey::Char { .. }))
            .filter(|_| fonts::mnemonic_keys_active(self.look.mnemonic));
        if !modifiers.is_empty() && letter.is_none() {
            return false;
        }
        let named = match key {
            keyboard::Key::Named(named) if modifiers.is_empty() => Some(*named),
            _ => None,
        };
        let count = self.keys.len();
        let walk = |right: bool| {
            let ahead = if right { 1 } else { count.saturating_sub(1) };
            title.checked_add(ahead)?.checked_rem(count)
        };
        let open = open_menus(layout).iter().flatten().count();
        if open == 0 {
            // A title lit with no menu open, as K635 measures it
            // (`fonts::menu_bar_key_on_lit_title`), the titles from the
            // bar's left edge, so that Right is the next on the screen's
            // right in either direction.
            let bar_key = match named {
                Some(Named::ArrowLeft) => BarKey::Left,
                Some(Named::ArrowRight) => BarKey::Right,
                Some(Named::ArrowDown) => BarKey::Down,
                Some(Named::Enter) => BarKey::Return,
                Some(Named::Escape) => BarKey::Escape,
                _ => return false,
            };
            let holds = self.wait.menued || self.wait.focus;
            let titles = title_items(&self.marks, &self.keys, false);
            return match fonts::menu_bar_key_on_lit_title(
                &titles,
                title,
                holds,
                Direction::Ltr,
                bar_key,
            ) {
                Some(MenuBarAction::OpenTitle(next)) => {
                    self.wait.switch = Some(next);
                    self.wait.keyed = None;
                    shell.request_redraw();
                    shell.capture_event();
                    true
                }
                Some(MenuBarAction::Unlight) => {
                    self.close_all(layout, cursor, renderer, clipboard, shell);
                    true
                }
                _ => false,
            };
        }
        let deepest = open.saturating_sub(1);
        if named == Some(Named::Escape) && deepest == 0 {
            return false;
        }
        let Some(mut keyed) = self.keyed_now(open, layout, cursor, renderer, clipboard) else {
            shell.capture_event();
            return true;
        };
        let Some(entries) = self.entries(&keyed.chain).map(<[KeyEntry]>::to_vec) else {
            shell.capture_event();
            return true;
        };
        let current = keyed.current;
        let at = |index: Option<usize>| index.and_then(|index| entries.get(index));
        let into = if self.look.rtl {
            Named::ArrowLeft
        } else {
            Named::ArrowRight
        };
        let opens = at(current).is_some_and(|entry| entry.enabled && !entry.submenu.is_empty());
        match named {
            Some(Named::ArrowDown) => keyed.current = next_current(&entries, current, true),
            Some(Named::ArrowUp) => keyed.current = next_current(&entries, current, false),
            Some(Named::Home) => keyed.current = first_current(&entries),
            Some(Named::End) => keyed.current = next_current(&entries, None, false),
            Some(Named::PageUp) if current.is_some() => keyed.current = first_current(&entries),
            Some(Named::PageDown) if current.is_some() => {
                keyed.current = next_current(&entries, None, false);
            }
            Some(Named::Enter) if current.is_none() => keyed.current = first_current(&entries),
            Some(Named::Enter) if at(current).is_some_and(|entry| entry.acts) => {
                if let Some(index) = current
                    && self.trigger((deepest, index), layout, cursor, renderer, clipboard, shell)
                {
                    return true;
                }
            }
            Some(key) if (key == Named::Enter || key == into) && opens => {
                if let Some(index) = current {
                    self.open_submenu(
                        &mut keyed,
                        (&entries, deepest, index),
                        layout,
                        renderer,
                        clipboard,
                        shell,
                    );
                }
            }
            Some(Named::Escape) => {
                if self.close_deepest(deepest, layout, renderer, clipboard, shell) {
                    keyed.current = keyed.chain.pop();
                }
            }
            Some(key @ (Named::ArrowLeft | Named::ArrowRight)) if key != into && deepest > 0 => {
                if self.close_deepest(deepest, layout, renderer, clipboard, shell) {
                    keyed.current = keyed.chain.pop();
                }
            }
            Some(key @ (Named::ArrowLeft | Named::ArrowRight)) => {
                self.wait.switch = walk(key == Named::ArrowRight);
                self.wait.keyed = None;
                shell.request_redraw();
                shell.capture_event();
                return true;
            }
            // A letter the open menu's mnemonics take, as
            // `fonts::mnemonic_in_open_menu` has it (K580, K591, K606 to
            // K608, K642); one it does not take (`MnemonicAction::PassOn`)
            // reaches no shortcut of the application and no focused widget
            // (K605, K682; probe Q25, K694: KDE hands it on as a plain
            // key, no shortcut firing), and iced hands an application's
            // shortcuts and key handlers the same uncaptured key, so it is
            // used up here; every other key does nothing in an open menu.
            _ => {
                if let Some(letter) = letter {
                    let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
                    let titles = title_items(&self.marks, &self.keys, self.look.rtl);
                    match fonts::mnemonic_in_open_menu(&items, &titles, current, letter) {
                        Some(MnemonicAction::Trigger(index)) => {
                            if self.trigger(
                                (deepest, index),
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                            ) {
                                return true;
                            }
                        }
                        Some(MnemonicAction::OpenSubmenu(index)) => {
                            keyed.current = Some(index);
                            self.open_submenu(
                                &mut keyed,
                                (&entries, deepest, index),
                                layout,
                                renderer,
                                clipboard,
                                shell,
                            );
                        }
                        Some(MnemonicAction::Activate(index)) => keyed.current = Some(index),
                        _ => {}
                    }
                }
            }
        }
        if self.wait.keyed.as_ref() != Some(&keyed) {
            shell.request_redraw();
        }
        self.wait.keyed = Some(keyed);
        shell.capture_event();
        true
    }

    /// What `event` does as the release of the left button
    /// ([`Record::release`]).
    fn release(&mut self, event: &Event, cursor: mouse::Cursor) -> Release {
        (self.spots.borrow()).release(&mut self.wait.pressed, event, cursor)
    }

    /// The row whose submenu is open from the menu at `depth`. `iced_aw`
    /// keeps it to itself, but hands every entry of a menu with an open
    /// submenu a redraw with the pointer at that row's centre when the
    /// deepest menu takes an event without the pointer (`Op::RedrawUpdate`
    /// in iced_aw 0.14.1 `src/widget/menu/menu_tree.rs`): the entries answer
    /// such a redraw in [`Record::openers`] and do nothing else on it.
    fn opener(
        &mut self,
        depth: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Rectangle> {
        self.spots.borrow_mut().openers = Some(Vec::new());
        let mut messages = Vec::new();
        self.inner.as_overlay_mut().update(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            &mut Shell::new(&mut messages),
        );
        self.spots
            .borrow_mut()
            .openers
            .take()?
            .into_iter()
            .find_map(|(at, row)| (at == depth).then_some(row))
    }

    /// Where the pointer is while it is off an open submenu and that
    /// submenu's row, which counts as let open once the pointer is back on
    /// it: in the row's menu, or in none of the menus, then off the submenu
    /// already waiting to close, else off the outermost. A pointer on another
    /// title of the bar is off none, as that title's menu opens.
    fn left(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Left> {
        let menus = open_menus(layout);
        let open = |depth: usize| menus.get(depth).copied().flatten();
        let inside = cursor.position().and_then(|point| {
            let depth = self
                .spots
                .borrow()
                .menus
                .iter()
                .rposition(|menu| menu.is_some_and(|menu| menu.contains(point)))?;
            Some((depth, point))
        });
        let title = title_among(layout.children().nth(1), cursor);
        let depth = match (inside, self.wait.left) {
            (Some((depth, _)), _) => depth,
            (None, _) if title.is_some() && title != self.title => return None,
            (None, Some(left)) if open(left.depth.saturating_add(1)).is_some() => left.depth,
            (None, _) => 0,
        };
        let menu = open(depth)?;
        let submenu = open(depth.checked_add(1)?)?;
        let opener = self.opener(depth, layout, renderer, clipboard)?;
        let shift = self.spots.borrow().moves.get(depth).copied().flatten();
        let shown = shift.map_or(opener, |shift| shift.shown(opener));
        let y = match inside {
            Some((_, point)) if shown.contains(point) => {
                self.wait.released = Some((opener, depth));
                return None;
            }
            // At the row drawn under the pointer, where `iced_aw` laid it.
            Some((_, point)) => Some(match shift {
                Some(shift) => point.y - shift.moved.y,
                None => point.y,
            }),
            None => self.beside(menu, depth),
        };
        let rightward = submenu.center_x() >= menu.center_x();
        Some(Left {
            opener,
            depth,
            aside: y.map(|y| Point::new(far_side(menu, rightward), y)),
            rightward,
            outside: inside.is_none(),
        })
    }

    /// Whether `cursor` is in no open menu and not on the bar: each menu's
    /// panel as drawn, else, before a draw has recorded them, the box
    /// `iced_aw` lays its entries in.
    fn off_menus(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        let over = |menus: &[Option<Rectangle>]| menus.iter().flatten().any(|m| cursor.is_over(*m));
        let mut parts = layout.children();
        let on_bar = parts.next().is_some_and(|bar| cursor.is_over(bar.bounds()));
        !on_bar && !over(&self.spots.borrow().menus) && !over(&open_menus(layout))
    }

    /// A height in the menu at `depth`, whose entries' box is `menu`, at
    /// which no row opens a submenu: its padding above or below the entries,
    /// else an entry that opens none.
    fn beside(&self, menu: Rectangle, depth: usize) -> Option<f32> {
        let record = self.spots.borrow();
        let (pad, _) = self.look.pads(depth);
        let (panel, _) = panel_of(menu, pad, self.look.popup_placement);
        let foot = menu.y + menu.height;
        let below = panel.y + panel.height;
        if panel.y < menu.y {
            return Some(f32::midpoint(panel.y, menu.y));
        }
        if below > foot {
            return Some(f32::midpoint(foot, below));
        }
        let opens = |y: f32| {
            record.rows.iter().any(|row| {
                let end = row.bounds.y + row.bounds.height;
                row.depth == depth && row.submenu && row.bounds.y <= y && y < end
            })
        };
        record
            .items
            .iter()
            .filter(|item| item.depth == depth)
            .map(|item| item.laid.center_y())
            .find(|y| !opens(*y))
    }

    /// The pointer `event` reaches the menus with: none while it is held
    /// back ([`Self::holds`], [`Self::closes_later`]). Where the theme
    /// states how long a left submenu stays, the pointer off its row is
    /// handed on aside of it ([`Left::aside`]), so that it closes then, or
    /// another row's submenu opens in its place, and that a release reaches
    /// the item under the pointer, the submenu closed by it. A press leaves
    /// it open. Where the theme states `menu.interaction` `QMenu`, so does
    /// a release outside the menus, which reaches the bar alone; under it
    /// and under `GtkPopoverMenu` a
    /// pointer off the menus and the bar reaches none of them, so the menus
    /// stay until a press closes them, as Qt's and GTK's do (gnome-rows.md
    /// GN-89.21); where it states `WinUiMenuFlyout` the menus stay too
    /// (windows-rows.md W-76); else
    /// they reach `iced_aw`, which closes the menus 50 pixels off. On a row
    /// the pointer only lights it is beside the rows ([`lit`]).
    fn handed(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> mouse::Cursor {
        let left = match self.close {
            Some(close) => self
                .left(layout, cursor, renderer, clipboard)
                .map(|left| (close, left)),
            None => None,
        };
        // Off the menus GTK's submenu stays (gnome-rows.md GN-89.19).
        let left = left.filter(|(_, left)| {
            !(left.outside && gtk::is_rule(&self.look) && self.off_menus(layout, cursor))
        });
        let held = self.holds(event, cursor, shell);
        let lit_alone = self.lit_alone(event, layout, cursor, renderer, clipboard);
        let laid = self.back(cursor);
        let stays = winui::is_rule(&self.look) || gtk::is_rule(&self.look);
        let Some((close, left)) = left else {
            self.wait.left = None;
            if let Some(beside) = lit_alone {
                return beside;
            }
            let keeps = stays || (self.look.qt_keys && self.close.is_some());
            let away = keeps && self.off_menus(layout, cursor);
            return if held || away {
                mouse::Cursor::Unavailable
            } else {
                laid
            };
        };
        let on = |area: Rectangle| cursor.is_over(area);
        let opens = {
            let record = self.spots.borrow();
            let spot = record.rows.iter().rev().find(|spot| on(spot.shown));
            spot.is_some_and(|spot| spot.submenu) && lit_alone.is_none()
        };
        let aside = left.aside.map_or(laid, mouse::Cursor::Available);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => laid,
            Event::Mouse(mouse::Event::ButtonReleased(_)) if left.outside => {
                if (self.look.qt_keys || stays) && self.off_menus(layout, cursor) {
                    mouse::Cursor::Unavailable
                } else {
                    laid
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                let record = self.spots.borrow();
                let item = record
                    .items
                    .iter()
                    .find(|item| item.depth == left.depth && on(item.shown));
                match item {
                    Some(item) => left.aside.map_or(laid, |aside| {
                        let x = far_side(item.laid, left.rightward);
                        mouse::Cursor::Available(Point::new(x, aside.y))
                    }),
                    None => laid,
                }
            }
            _ => {
                let later = self.closes_later(event, &left, close, shell);
                let waits = if opens { held } else { later };
                if waits {
                    mouse::Cursor::Unavailable
                } else {
                    aside
                }
            }
        }
    }

    /// `cursor` where `iced_aw` laid out what is drawn under it
    /// ([`Record::back`]).
    fn back(&self, cursor: mouse::Cursor) -> mouse::Cursor {
        self.spots.borrow().back(cursor)
    }

    /// Whether the submenu the pointer `left` is still to stay: until the
    /// first redraw `close` after the one that found the pointer gone.
    fn closes_later(
        &mut self,
        event: &Event,
        left: &Left,
        close: Duration,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let &Left { opener, depth, .. } = left;
        let closing = |since| {
            Some(Closing {
                opener,
                depth,
                since,
            })
        };
        let since = match self.wait.left {
            Some(left) if left.opener == opener && left.depth == depth => left.since,
            _ => None,
        };
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let start = since.unwrap_or(*now);
            self.wait.left = closing(Some(start));
            if now.saturating_duration_since(start) >= close {
                return false;
            }
            if let Some(at) = start.checked_add(close) {
                shell.request_redraw_at(at);
            }
        } else {
            self.wait.left = closing(since);
            // The row under the pointer changes at once.
            if since.is_none() || matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. })) {
                shell.request_redraw();
            }
        }
        true
    }

    /// Whether `event` reaches the menus without the pointer.
    fn holds(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some(delay) = self.delay else {
            return false;
        };
        let spot = cursor.position().and_then(|point| {
            self.spots
                .borrow()
                .rows
                .iter()
                .rev()
                .find(|spot| spot.shown.contains(point))
                .copied()
        });
        let Some(spot) = spot else {
            self.wait.resting = None;
            return false;
        };
        if let Some((bounds, depth)) = self.wait.released
            && bounds != spot.bounds
            && spot.depth <= depth
        {
            self.wait.released = None;
        }
        let released = self.wait.released.map(|(bounds, _)| bounds) == Some(spot.bounds);
        if !spot.submenu || released {
            self.wait.resting = None;
            return false;
        }
        let since = match self.wait.resting {
            Some((bounds, since)) if bounds == spot.bounds => since,
            _ => None,
        };
        let release = (spot.bounds, spot.depth);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                self.wait.resting = None;
                self.wait.released = Some(release);
                false
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let start = match since {
                    Some(since) if now.saturating_duration_since(since) >= delay => {
                        self.wait.resting = None;
                        self.wait.released = Some(release);
                        return false;
                    }
                    Some(since) => since,
                    None => {
                        self.wait.resting = Some((spot.bounds, Some(*now)));
                        *now
                    }
                };
                if let Some(at) = start.checked_add(delay) {
                    shell.request_redraw_at(at);
                }
                true
            }
            _ => {
                if since.is_none() {
                    self.wait.resting = Some((spot.bounds, None));
                    shell.request_redraw();
                }
                true
            }
        }
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Delayed<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        if leave::is_no_menus(layout) {
            return;
        }
        let comings = &self.look.comings;
        let (cuts, opacities) = (self.wait.motions).drawn(&self.openings(layout), comings);
        {
            let mut record = self.spots.borrow_mut();
            record.rows.clear();
            record.items.clear();
            record.lay(open_menus(layout), &self.look);
            record.cuts = cuts;
            record.opacities = opacities;
            record.drawings = self.wait.motions.drawings(comings);
        }
        self.tell(layout, cursor);
        (self.wait.motions).paint(renderer, theme, style.text_color, comings);
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
        self.spots.borrow_mut().drawings = None;
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if leave::is_no_menus(layout) {
            return;
        }
        crate::scale::guarded(operation, |operation| {
            self.inner
                .as_overlay_mut()
                .operate(layout, renderer, operation);
        });
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.wait.motions.see(event);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let openings = self.openings(layout);
            if (self.wait.motions).frame(&openings, &self.look.comings, *now) {
                shell.request_redraw();
            }
        }
        // Alt held shows the mnemonics' line under `WhileAltHeld`; the open
        // menus may take the change before the bar sees it.
        self.wait.alt.see(event, self.look.alt_delay, shell);
        self.spots.borrow_mut().set_alt(self.wait.alt, shell);
        match self.wait.linger.see(event, self.look.linger, shell) {
            Lingers::Not => {}
            Lingers::Stays => {
                if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                    let none = mouse::Cursor::Unavailable;
                    (self.inner.as_overlay_mut())
                        .update(event, layout, none, renderer, clipboard, shell);
                }
                return;
            }
            Lingers::Ends => {
                self.shut(layout, cursor, renderer, clipboard, shell);
                shell.invalidate_layout();
                return;
            }
        }
        // A title a key moved the bar to opens at the next event the bar is
        // handed ([`Titles::switch`]); a key before it is lost.
        if self.wait.switch.is_some() {
            if matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
                shell.capture_event();
            }
            return;
        }
        // The pointer, moved, pressed or scrolled, leads again.
        let on_row = self.spots.borrow().on_row(cursor);
        let pointer = keys::pointer_leads(self.look.rule, event, on_row);
        let winui = winui::is_rule(&self.look);
        if winui {
            // WinUI's focused row stays under the pointer's moves ([`winui`]).
            self.wait.focused.apart |= pointer;
            let asks = matches!(
                event,
                Event::Window(window::Event::RedrawRequested(_))
                    | Event::Keyboard(keyboard::Event::KeyPressed { .. })
            );
            if asks && self.wait.focused.apart {
                self.refocus(layout, renderer, clipboard);
            }
            if self.let_go(event, layout, cursor, renderer, clipboard, shell) {
                return;
            }
        } else if pointer && let Some(keyed) = self.wait.keyed.take() {
            self.wait.under = gtk::is_rule(&self.look).then_some(keyed);
            shell.request_redraw();
        }
        if gtk::is_rule(&self.look) && self.wait.keyed.is_none() {
            self.keep_lit(layout, cursor, renderer, clipboard);
        }
        if self.key(event, layout, cursor, renderer, clipboard, shell) {
            return;
        }
        if gtk::is_rule(&self.look)
            && self.pressed_gtk(event, layout, cursor, renderer, clipboard, shell)
        {
            return;
        }
        // `iced_aw` uses up every event its menus are handed without the
        // pointer, which a shortcut the keys' rule lets go on is not.
        if !self.look.qt_keys
            && self.look.rule.is_some()
            && crate::widgets::typed::is_shortcut(event)
        {
            return;
        }
        // Where the theme states `menu.interaction` `QMenu`, a release acts
        // or closes as [`Record::release`] says, where it states
        // `WinUiMenuFlyout` as [`Record::press_on_row`] does, GTK's having
        // acted already; else a row acts as `iced_aw`'s, at a release over the
        // row the press went down on.
        let release = if self.look.qt_keys {
            self.release(event, cursor)
        } else if winui {
            self.spots.borrow_mut().press_on_row(event, cursor)
        } else {
            Release::Keep
        };
        // Where the theme states `menu.interaction` `QMenu`, a press of any
        // button, or of a finger, outside every open menu and the bar
        // closes the menus up to the bar, as `QMenu` was read to, not
        // measured for a bar's menus (K705 and K706 measured a context
        // menu's; the `(KDE K243)` entry of claims read in Qt's code);
        // the press goes no further; else it reaches `iced_aw`, which keeps
        // them open while the pointer is within its safe margin of them.
        // A bar open with no
        // menu, its title one with no entries, stays open as KDE's (K555 to
        // K557; [`Titles`]). Under `WinUiMenuFlyout` the press closes them in
        // the same way, which no row reads: `iced_aw` would close them at a
        // release there, which leaves them open (W-76).
        let pressed_outside = (self.look.qt_keys || winui)
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(_))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            )
            && cursor.position().is_some()
            && open_menus(layout).iter().any(Option::is_some)
            && self.off_menus(layout, cursor);
        // Escape with a title's menu open, no submenu, closes it and clears
        // the bar, as KDE's (K556). What it does with a submenu open is not
        // measured: there it reaches `iced_aw`, which takes no key.
        let escaped = self.look.qt_keys
            && matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
            )
            && open_menus(layout).iter().flatten().count() == 1;
        if pressed_outside || escaped {
            self.close_all(layout, cursor, renderer, clipboard, shell);
            return;
        }
        // While the keys lead, the pointer at rest opens and closes nothing,
        // and the button let go of ends its press all the same.
        let redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        if self.wait.keyed.is_some() && !self.wait.focused.apart {
            if redraw {
                self.tell(layout, cursor);
            }
            if press::ends(event) {
                self.wait.press.end();
                shell.request_redraw();
            }
            self.inner.as_overlay_mut().update(
                event,
                layout,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                shell,
            );
            self.ask_for_titles(shell);
            return;
        }
        {
            let mut record = self.spots.borrow_mut();
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) {
                record.press.begin();
                // The row under the pointer is drawn pressed, also where
                // `iced_aw` hands it no press.
                shell.request_redraw();
            }
            record.release = match release {
                Release::Act(depth) => Some(depth),
                Release::Keep | Release::Close => None,
            };
        }
        let pointer = cursor;
        let cursor = self.handed(event, layout, cursor, renderer, clipboard, shell);
        if redraw {
            self.tell(layout, pointer);
        }
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
        self.ask_for_titles(shell);
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.release = None;
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
            ) {
                record.press.end();
                shell.request_redraw();
            }
            std::mem::take(&mut record.acted)
        };
        if acted && self.look.linger.is_some() {
            self.linger(layout, renderer, clipboard, shell);
        } else if acted && self.wait.returns {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        } else if acted || release == Release::Close {
            // `iced_aw` closes its menus on a resize, once the button is up
            // (iced_aw 0.14.1 `src/widget/menu/menu_bar_overlay.rs`,
            // `update`; `menu_bar.rs`, `close`), the one way to close them
            // from outside.
            let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
            self.inner
                .as_overlay_mut()
                .update(&resized, layout, cursor, renderer, clipboard, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, self.back(cursor), renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// A context menu in the theme's look over `underlay`: `iced_aw`'s
/// `ContextMenu`, which opens it at a press of the right button over the
/// underlay. Where the theme places popups as KDE (`layout.popup_placement`
/// `GlobalRounded`, kde-breeze's) it is placed as KDE places a context menu
/// (kde-more.md K701 to K703): at the pointer, to its right and below it
/// left to right, to its left right to left; sliding in along the window's
/// edge on its own side and flipping to the pointer's other side at the
/// opposite edge and at the bottom; under another theme `iced_aw` places
/// it, its corner at the pointer, flipped to stay in the window. Under
/// Qt's item view model (`list.interaction` `QtItemView`) the press of the
/// right button that opens it reaches the underlay first as a press no
/// widget took, so that a [`crate::widgets::List`] or a
/// [`crate::widgets::Table`] under it chooses the row under the pointer,
/// as KDE's view chooses it and then sends its context menu event
/// (kde-more.md K300; probe Q72, K1224); every other widget under the
/// pointer takes that press too (a slider taking the focus, an expander's
/// header that acts at the press toggling): the press first, then the
/// menu, is Qt's order of events (K1185), while what each such widget of
/// KDE's does with a right press was not measured. Where the underlay holds such a
/// list or table that holds the focus, the Menu key opens it at the
/// current row's or cell's centre as the view lays it, also where it is
/// scrolled out of view, or at the view's middle with none current,
/// wherever the pointer is (K1185; K1218 to K1220), placed as KDE
/// places it (K1186, K1223: to the right of the point, right to left
/// too, unless the pointer was last seen near it), and kept inside the
/// window, where KDE's may open on the screen outside it (K1219); once
/// the menu opened with none current closes, the view's first row (a
/// table's first cell) is current, nothing chosen, as KDE's (K1220,
/// K1185); Shift+F10 opens nothing, as in KDE (K1221). Where the
/// theme states that a press outside the menu is used up
/// (`layout.context_menu_dismissal` `OutsidePressConsumed`, kde-breeze's)
/// a press outside it, right or left, closes it and goes no further: it
/// opens no menu again and reaches nothing under it (K705, K706); else, and
/// for a finger's press, which the datum does not cover, it closes it and
/// goes on to what lies under it, as `iced_aw` has it. Its rows are the
/// crate's
/// ([`Entry`]) in one menu, its panel painted and laid as a bar's menu's
/// ([`panel`]). Its keys are a bar's menu's (kde-more.md K573 to K578):
/// Down, Up, Home, End, Page Up and Page Down move the current row, Return
/// triggers it and closes the menu, Escape closes it; a letter is taken as
/// `native_theme::fonts::mnemonic_in_context_menu` has it, the window bar's
/// titles `titles` (empty where the window has no bar) as core asks: a row's
/// letter, with Alt or not, triggers it, rows sharing a letter become
/// current in turn, and a letter no row takes is used up, not handed on to
/// the window (K643). A release of the left button acts as in a [`bar`]'s
/// menu, as `QMenu` has it: after a press in the menu, over a row that
/// publishes a message it acts on that row, whichever the press went down
/// on, and closes the menu; over no row (the panel's padding and line,
/// outside the menu) it closes it without acting; over a separator or a
/// disabled row it does nothing; a release no press in the menu came before
/// does nothing.
///
/// A row with a submenu opens it beside the row, as in a [`bar`]'s menu, and
/// publishes nothing, a message of its own neither: under the pointer
/// `timings.menu_hover_open_ms` after it came to rest on the row, at once
/// where the theme states none, but under `menu.interaction`
/// `GtkPopoverMenu` not at all then (GN-27), and at a press; by Return, by its letter and
/// by the arrow towards it with its first row current. The submenu stays
/// `timings.menu_hover_close_ms` after the pointer went elsewhere, unless it
/// reached the submenu or came back to the row; where the theme states none
/// it closes as soon as the pointer is on another row of the menu it opened
/// from, unless it is on its way to the submenu: in the triangle between its
/// last place on the submenu's row and the submenu's near side, as in
/// `iced_aw`'s menus. Escape and the arrow away from it close the deepest
/// submenu, the row it opened from then current. The keys of a context
/// menu's submenus,
/// and where one opens that has no room beside or below its row, were not
/// measured on KDE: they are a bar's menu's (K576, K578, K642), and the
/// submenu opens on the row's other side and is moved up into the window.
/// Where a view puts another row in the place of the one a submenu opened
/// from (one of another [`Entry::id`], or with none of another label), that
/// submenu closes.
///
/// Under `menu.interaction` `GtkPopoverMenu` its keys and presses are a
/// [`bar`]'s menus' under it, but that Left and Right do nothing on a row
/// that opens no submenu, and that Home, End and the page keys scroll a menu
/// cut to its window, its current row kept (gnome-rows.md GN-89.15), a page
/// key by the part of its view `menu.page_scroll` states.
pub struct Context<'a, Message, Renderer> {
    inner: Element<'a, Message, Theme, Renderer>,
    /// Builds the open submenus, and those built, each with the row it
    /// opened from ([`Branch`]).
    build: Build<'a, Message, Renderer>,
    branches: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    delay: Option<Duration>,
    close: Option<Duration>,
    look: Rc<MenuLook>,
    spots: Spots,
    keys: Rc<[KeyEntry]>,
    titles: Rc<[MnemonicItem]>,
    id: Option<widget::Id>,
    /// The theme states an item view that takes the right press before the
    /// context menu opens (`list.interaction`): `QtItemView`, which chooses
    /// the row under it (kde-more.md K300), or `WinUiListView`, which gives
    /// it the focus (windows.md E40).
    item_view: bool,
    /// Set while the press that opens the menu goes to the underlay
    /// ([`Uncaptured`]).
    opening: Rc<Cell<bool>>,
    /// The open menu's scroll, which its rows and its keys share
    /// ([`scrolled::ScrolledRows`]), handed from [`ContextWait`] while the
    /// menu is open and back to it ([`ContextLed`]'s drop).
    scroll: Rc<RefCell<Scroll>>,
}

impl<Message, Renderer> Context<'_, Message, Renderer> {
    /// Names the open menu's panel, as drawn, to an operation.
    #[must_use]
    pub fn id(mut self, id: widget::Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, Message, Renderer> From<Context<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn from(context: Context<'a, Message, Renderer>) -> Self {
        Element::new(context)
    }
}

/// The context menu of `entries` over `underlay` ([`Context`]), its letters
/// shared with the window bar's titles `titles`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part of the menu in a form
/// the painter cannot draw.
pub fn context<'a, Message, Renderer>(
    r: &ResolvedTheme,
    underlay: impl Into<Element<'a, Message, Theme, Renderer>>,
    entries: Vec<Entry<'a, Message, Renderer>>,
    titles: Vec<MnemonicItem>,
) -> Mapped<Context<'a, Message, Renderer>>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    let look = Rc::new(menu_look(r)?);
    let spots = Spots::default();
    let keys = key_entries(&entries);
    let scroll = Rc::new(RefCell::new(Scroll::default()));
    let scrollers = Scrollers::of(r, look.qt_keys)?.map(Rc::new);
    let rows = Rc::new(ContextRows::of(&look, &spots, scrollers.as_ref(), entries));
    let build: Build<'a, Message, Renderer> = {
        let rows = Rc::clone(&rows);
        Rc::new(move |chain, scroll| {
            let mut at = &*rows;
            for row in chain {
                at = at.submenus.get(*row)?.as_ref()?;
            }
            Some(at.panel(chain.len(), scroll))
        })
    };
    let panel = {
        let scroll = Rc::clone(&scroll);
        move || rows.panel(0, &scroll)
    };
    let wait = |ms: Option<u32>| ms.map(|ms| Duration::from_millis(u64::from(ms)));
    let opening = Rc::new(Cell::new(false));
    let underlay = Uncaptured {
        inner: underlay.into(),
        opening: Rc::clone(&opening),
    };
    // The panel is the rows' own ([`EntryWidget`]): `iced_aw` fills none.
    let inner = iced_aw::ContextMenu::new(underlay, panel).style(|_, _| {
        iced_aw::style::context_menu::Style {
            background: Background::Color(Color::TRANSPARENT),
        }
    });
    Ok(Context {
        inner: inner.into(),
        build,
        branches: Vec::new(),
        delay: wait(r.timings.menu_hover_open_ms),
        close: wait(r.timings.menu_hover_close_ms),
        look,
        spots,
        keys: keys.into(),
        titles: titles.into(),
        id: None,
        item_view: matches!(
            r.list.interaction,
            Some(
                native_theme::ListInteraction::QtItemView
                    | native_theme::ListInteraction::WinUiListView
            )
        ),
        opening,
        scroll,
    })
}

/// A [`Context`]'s underlay as `iced_aw`'s `ContextMenu` holds it: the
/// underlay itself, its tree the underlay's own, save that the press of the
/// right button that opens the menu reaches it as a press no widget took
/// (`opening`), where `iced_aw` has taken it before its underlay sees it
/// (iced_aw 0.14.1 `src/widget/context_menu.rs`, `update`).
struct Uncaptured<'a, Message, Renderer> {
    inner: Element<'a, Message, Theme, Renderer>,
    opening: Rc<Cell<bool>>,
}

impl<'a, Message, Renderer> From<Uncaptured<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(underlay: Uncaptured<'a, Message, Renderer>) -> Self {
        Element::new(underlay)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Uncaptured<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.inner.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.inner.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.inner.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.inner.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.inner
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        self.inner
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.opening.get() {
            let mut messages = Vec::new();
            let mut own = Shell::new(&mut messages);
            self.inner.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, &mut own, viewport,
            );
            shell.merge(own, |message| message);
        } else {
            self.inner.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.inner
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

/// What a [`Context`]'s menu, or a submenu of it, is built from each time it
/// opens.
struct ContextRows<Message> {
    look: Rc<MenuLook>,
    rows: Vec<(Option<widget::Id>, Drawn<Message>)>,
    texts: Vec<Texts>,
    /// The submenu each entry opens.
    submenus: Vec<Option<Self>>,
    icons: bool,
    checks: bool,
    spots: Spots,
    scrollers: Option<Rc<Scrollers>>,
}

impl<Message: Clone> ContextRows<Message> {
    /// The menu of `entries` and its submenus.
    fn of<Renderer>(
        look: &Rc<MenuLook>,
        spots: &Spots,
        scrollers: Option<&Rc<Scrollers>>,
        entries: Vec<Entry<'_, Message, Renderer>>,
    ) -> Self {
        let mut menu = Self {
            look: Rc::clone(look),
            rows: Vec::with_capacity(entries.len()),
            texts: Vec::with_capacity(entries.len()),
            submenus: Vec::with_capacity(entries.len()),
            icons: false,
            checks: false,
            spots: Rc::clone(spots),
            scrollers: scrollers.map(Rc::clone),
        };
        for entry in entries {
            let (drawn, shown, submenu) = match entry.kind {
                Kind::Row(row) => {
                    menu.icons |= row.icon.is_some();
                    menu.checks |= row.check.is_some();
                    let submenu = (!row.submenu.is_empty())
                        .then(|| Self::of(look, spots, scrollers, row.submenu));
                    let shown = Texts::Row {
                        label: row.label.clone(),
                        shortcut: row.shortcut.clone(),
                    };
                    let drawn = Drawn::Row {
                        label: row.label,
                        marks: row.marks,
                        icon: row.icon,
                        shortcut: row.shortcut,
                        check: row.check,
                        // A row with a submenu publishes nothing, as in a
                        // bar's menu (review 41, minor 2).
                        on_press: row.on_press.filter(|_| submenu.is_none()),
                        submenu: submenu.is_some(),
                    };
                    (drawn, shown, submenu)
                }
                Kind::Separator => (Drawn::Separator, Texts::Separator, None),
                Kind::Section(label) => {
                    (Drawn::Section(label.clone()), Texts::Section(label), None)
                }
            };
            menu.rows.push((entry.id, drawn));
            menu.texts.push(shown);
            menu.submenus.push(submenu);
        }
        menu
    }

    /// The open menu, `depth` menus below the context menu itself: its rows
    /// one under the other, padded above and below as a bar's menu at that
    /// depth, recording themselves as drawn, cut to the window and scrolled
    /// by `scroll` where they are taller ([`ScrolledRows`]).
    fn panel<'a, Renderer>(
        &self,
        depth: usize,
        scroll: &Rc<RefCell<Scroll>>,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>
            + 'a,
    {
        let ([top, bottom], lead) = self.look.pads(depth);
        let shared = Rc::new(RefCell::new(Shared {
            texts: self.texts.clone(),
            icons: self.icons,
            checks: self.checks,
            submenus: self.submenus.iter().any(Option::is_some),
            width: None,
            heights: vec![0.0; self.texts.len()],
            last: None,
            shift: None,
            depth,
            opener: None,
            pad: [top, bottom],
            lead,
            spots: Some(Rc::clone(&self.spots)),
        }));
        let rows = self.rows.iter().enumerate().map(|(index, (id, drawn))| {
            Element::new(EntryWidget {
                index,
                lead: if index == 0 { lead } else { 0.0 },
                id: id.clone(),
                drawn: drawn.clone(),
                look: Rc::clone(&self.look),
                shared: Rc::clone(&shared),
            })
        });
        Element::new(ScrolledRows {
            rows: rows.collect(),
            pads: [top, bottom],
            look: Rc::clone(&self.look),
            scrollers: self.scrollers.clone(),
            spots: Rc::clone(&self.spots),
            depth,
            scroll: Rc::clone(scroll),
        })
    }
}

/// What a [`Context`] keeps between events: whether its menu is open, as
/// `iced_aw`'s `ContextMenu` holds it (whose state is its own); while the
/// keys lead, the row they made current in the deepest open menu
/// (`Some(None)` before one is); the
/// depth of the menu a press of the left button went down in
/// ([`Record::release`]); whether Alt is held; where the pointer was at the
/// press that opened the menu, in the widget's frame, as `iced_aw` holds it.
#[derive(Debug, Default)]
struct ContextWait {
    open: bool,
    keyed: Option<Option<usize>>,
    pressed: Option<usize>,
    press: Press,
    alt: AltHeld,
    at: Point,
    /// Where the window last saw the pointer, in the window.
    seen: Option<Point>,
    /// The menu was opened by the Menu key, the pointer then last seen
    /// where this holds.
    by_key: Option<Option<Point>>,
    /// What the item view under the menu asked to be set when the menu,
    /// which the Menu key opened with no item current, closes
    /// ([`crate::scale::menu_key_closing`]).
    on_close: Option<Rc<Cell<bool>>>,
    /// The open menu's scroll: none at its opening, so a menu opened again
    /// starts at its top.
    scroll: Scroll,
    /// The open submenus, each opened from a row of the one before it, the
    /// first from a row of the menu itself.
    branches: Vec<Branch>,
    /// The submenu row the pointer rests on, by its menu's depth and its
    /// index, and since when.
    resting: Option<((usize, usize), Since)>,
    /// The depth of the menu whose open submenu the pointer left, and since
    /// when.
    left: Option<(usize, Since)>,
    /// The entries the rows above are rows of, by which the next view's are
    /// told from others that took their places ([`Self::keep`]).
    keys: Option<Rc<[KeyEntry]>>,
    /// Under `WinUiMenuFlyout`, what the menu keeps of the focus
    /// [`Self::keyed`] holds.
    focused: winui::Focused,
    /// [`Wait::under`].
    under: Option<Keyed>,
    /// How far the menu and its open submenus have come, and those closed
    /// have gone.
    motions: Motions,
    /// [`Wait::linger`].
    linger: Linger,
}

impl ContextWait {
    /// The wait of a closed menu, Alt, the pointer and the press held as
    /// they are; the item view under the menu told of the close where it asked to be
    /// ([`Self::on_close`]).
    fn closed(&self) -> Self {
        if let Some(closed) = &self.on_close {
            closed.set(true);
        }
        self.press.set_on(None);
        Self {
            alt: self.alt,
            press: self.press.clone(),
            seen: self.seen,
            motions: self.motions.closed(),
            ..Self::default()
        }
    }

    /// Keeps of an open menu what is of rows that are `entries`' too, those
    /// of the view it is shown by now: a submenu whose row another took the
    /// place of closes, with those open from it; the keys' current row, and
    /// the one the pointer left ([`Self::under`]), are then none, and the row
    /// the pointer rested on waits anew.
    fn keep(&mut self, entries: &[KeyEntry]) {
        let Some(before) = self.keys.take() else {
            return;
        };
        // The open menus whose row is the same, each now and before.
        let mut menus = vec![(entries, &*before)];
        for branch in &self.branches {
            let submenu = menus.last().and_then(|(now, before)| {
                let (now, before) = (now.get(branch.row)?, before.get(branch.row)?);
                now.is(before)
                    .then_some((now.submenu.as_slice(), before.submenu.as_slice()))
            });
            let Some(submenu) = submenu else {
                break;
            };
            menus.push(submenu);
        }
        let same = |depth: usize, row: usize| {
            menus.get(depth).is_some_and(|(now, before)| {
                (now.get(row).zip(before.get(row))).is_some_and(|(now, before)| now.is(before))
            })
        };
        if (self.resting).is_some_and(|((depth, row), _)| !same(depth, row)) {
            self.resting = None;
        }
        let deepest = self.branches.len();
        if let Some(Some(row)) = self.keyed
            && !same(deepest, row)
        {
            self.keyed = Some(None);
        }
        // Of a submenu closed since, the row it opened from is asked alone.
        let stays = |under: &Keyed| {
            let rows = under.chain.iter().copied().chain(under.current);
            (rows.enumerate().take(deepest.saturating_add(1))).all(|(depth, row)| same(depth, row))
        };
        if (self.under.as_ref()).is_some_and(|under| !stays(under)) {
            self.under = None;
        }
        let open = menus.len().saturating_sub(1);
        if open < deepest {
            self.branches.truncate(open);
            self.left = None;
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Context<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ContextWait>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ContextWait::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.inner.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = tree.children.first() {
            self.inner
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            crate::scale::operate_on(
                self.inner.as_widget_mut(),
                child,
                layout,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let menu_key = crate::scale::asks_for_menu(event);
        if menu_key {
            let _ = crate::scale::take_menu_key_at();
            let _ = crate::scale::take_menu_key_closing();
        }
        let mut open = false;
        if let Some(wait) = state_mut::<ContextWait>(tree) {
            open = wait.open;
            if press::ends(event) {
                wait.press.end();
            }
            wait.alt.see(event, self.look.alt_delay, shell);
            if let Event::Mouse(mouse::Event::CursorMoved { position }) = event {
                wait.seen = Some(*position);
            }
            // `iced_aw` opens the menu, or closes it, at the same press
            // (iced_aw 0.14.1 `src/widget/context_menu.rs`, `update`).
            if *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                && cursor.is_over(layout.bounds())
            {
                // The press that opens the menu reaches the underlay as one
                // no widget took, where the theme states an item view that
                // takes the row under it first ([`Self::item_view`]).
                self.opening.set(self.item_view && !wait.open);
                *wait = ContextWait {
                    open: !wait.open,
                    keyed: (!wait.open)
                        .then(|| keys::current_at_opening(self.look.rule, &self.keys))
                        .flatten()
                        .map(Some),
                    focused: if winui::is_rule(&self.look) {
                        winui::Focused::by_pointer()
                    } else {
                        winui::Focused::default()
                    },
                    at: cursor.position().unwrap_or_default(),
                    ..wait.closed()
                };
            }
        }
        // A key the open menu leaves to the application, a shortcut, is not
        // the underlay's: it goes on untaken. KDE's leaves none
        // ([`ContextLed::key`]).
        let pressed_key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        if open && pressed_key && !self.look.qt_keys && self.look.rule.is_some() {
            return;
        }
        if let Some(child) = tree.children.first_mut() {
            self.inner.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        self.opening.set(false);
        // The Menu key a list or table under it took (`list.interaction`
        // `QtItemView`, kde-more.md K1185, K1218), or `WinUiListView`'s
        // Shift+F10 or Menu key's release (windows.md E44): the menu opened at the
        // point the view states, its current item's centre, also out of view, or
        // its middle, by a press of the right button there, as `iced_aw`
        // opens it, the press kept inside the bounds `iced_aw` opens at and
        // the menu placed from the point itself; `iced_aw` takes the press
        // before its underlay sees it, so no row is chosen by it.
        let Some(at) = menu_key.then(crate::scale::take_menu_key_at).flatten() else {
            return;
        };
        let bounds = layout.bounds();
        let inside = Point::new(
            at.x.clamp(bounds.x, bounds.x + (bounds.width - 1.0).max(0.0)),
            at.y.clamp(bounds.y, bounds.y + (bounds.height - 1.0).max(0.0)),
        );
        let opened = match state_mut::<ContextWait>(tree) {
            Some(wait) if !wait.open => {
                *wait = ContextWait {
                    open: true,
                    keyed: keys::current_at_opening(self.look.rule, &self.keys).map(Some),
                    focused: winui::Focused::by_key(),
                    at,
                    by_key: Some(wait.seen),
                    on_close: crate::scale::take_menu_key_closing(),
                    ..wait.closed()
                };
                true
            }
            _ => false,
        };
        if opened && let Some(child) = tree.children.first_mut() {
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
            self.inner.as_widget_mut().update(
                child,
                &press,
                layout,
                mouse::Cursor::Available(inside),
                renderer,
                clipboard,
                shell,
                viewport,
            );
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .inner
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let Tree {
            state, children, ..
        } = tree;
        let child = children.first_mut()?;
        let inner =
            self.inner
                .as_widget_mut()
                .overlay(child, layout, renderer, viewport, translation);
        let tree::State::Some(state) = state else {
            return inner;
        };
        let Some(inner) = inner else {
            let wait = state.downcast_mut::<ContextWait>()?;
            return leave::leaving(&wait.motions, &self.look);
        };
        match state.downcast_mut::<ContextWait>() {
            Some(wait) if wait.open => {
                self.spots.borrow_mut().press = wait.press.clone();
                if let Ok(mut scroll) = self.scroll.try_borrow_mut() {
                    scroll.clone_from(&wait.scroll);
                }
                wait.keep(&self.keys);
                // The submenus open, built anew where the view was: one
                // whose row opens none now is closed, and those after it.
                let mut chain = Vec::with_capacity(wait.branches.len());
                for (depth, branch) in wait.branches.iter_mut().enumerate() {
                    chain.push(branch.row);
                    if (self.branches.get(depth)).is_some_and(|(row, _)| *row == branch.row) {
                        continue;
                    }
                    self.branches.truncate(depth);
                    let Some(built) = (self.build)(&chain, &branch.scroll) else {
                        break;
                    };
                    branch.tree.diff(&built);
                    self.branches.push((branch.row, built));
                }
                let open = wait.branches.len().min(self.branches.len());
                wait.branches.truncate(open);
                self.branches.truncate(open);
                Some(overlay::Element::new(Box::new(ContextLed {
                    inner,
                    build: Rc::clone(&self.build),
                    branches: &mut self.branches,
                    delay: self.delay,
                    close: self.close,
                    pointer: Point::new(wait.at.x + translation.x, wait.at.y + translation.y),
                    look: Rc::clone(&self.look),
                    spots: Rc::clone(&self.spots),
                    keys: Rc::clone(&self.keys),
                    titles: Rc::clone(&self.titles),
                    id: self.id.clone(),
                    scroll: Rc::clone(&self.scroll),
                    wait,
                })))
            }
            // An overlay of the underlay's own, over the menu on its way out.
            Some(wait) => match leave::leaving(&wait.motions, &self.look) {
                Some(left) => Some(overlay::Group::with_children(vec![left, inner]).overlay()),
                None => Some(inner),
            },
            None => Some(inner),
        }
    }
}

/// A [`Context`]'s open menu: `iced_aw`'s overlay, under KDE's placement
/// its panel placed at the pointer as KDE places a context menu
/// ([`context_place`]), where the theme states it a press outside it
/// closing it and going no further, led by the keys and the release rule of a bar's menu. Each draw starts the menu's [`Record`] anew, its
/// panel laid as a window from the rows' box, which the pointer is handed
/// back into ([`Record::back`]). Its open submenus are this overlay's own,
/// laid after `iced_aw`'s content, which knows none.
struct ContextLed<'a, 'b, Message, Renderer> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
    build: Build<'a, Message, Renderer>,
    /// The open submenus' rows, one for each of [`ContextWait::branches`].
    branches: &'b mut Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    /// How long the pointer rests on a row before its submenu opens, and
    /// how long a submenu it left stays.
    delay: Option<Duration>,
    close: Option<Duration>,
    /// Where the pointer was at the press that opened the menu, in the
    /// overlay's frame.
    pointer: Point,
    look: Rc<MenuLook>,
    spots: Spots,
    keys: Rc<[KeyEntry]>,
    titles: Rc<[MnemonicItem]>,
    id: Option<widget::Id>,
    /// The menu's scroll as its rows lay and move it, kept back in
    /// [`ContextWait`] when the overlay is dropped.
    scroll: Rc<RefCell<Scroll>>,
    wait: &'b mut ContextWait,
}

impl<Message, Renderer> Drop for ContextLed<'_, '_, Message, Renderer> {
    fn drop(&mut self) {
        // A menu closed meanwhile keeps none.
        if !self.wait.open {
            return;
        }
        self.wait.keys = Some(Rc::clone(&self.keys));
        if let Ok(scroll) = self.scroll.try_borrow() {
            self.wait.scroll.clone_from(&scroll);
        }
    }
}

/// Where a context menu `size` large opens in an overlay `bounds` large, for
/// a press of the pointer at `pointer`, as KDE opens it
/// (`PopupPlacement::GlobalRounded`'s doc): at the
/// pointer's position rounded to a whole pixel, r(v) = floor(v + 0.5)
/// (kde-more.md K701, at 1.25); left to right its corner there, right to
/// left its right edge (x the pointer's less the width, K701). Left to
/// right, where it would cross the right edge, it slides to end there;
/// right to left, where it would cross the left edge, it flips to the
/// pointer's right (K702). Where it would cross the bottom it flips above
/// the pointer, y the pointer's less the height (K703); the corners take
/// both. A menu larger than the room on both
/// sides of the pointer was not measured: it is kept in from the top and
/// left edges, as `iced_aw` keeps it.
fn context_place(pointer: Point, size: Size, bounds: Size, rtl: bool) -> Point {
    let r = |v: f32| (v + 0.5).floor();
    let (px, py) = (r(pointer.x), r(pointer.y));
    let mut x = if rtl && px - size.width >= 0.0 {
        px - size.width
    } else {
        px
    };
    if x + size.width > bounds.width {
        x = bounds.width - size.width;
    }
    let y = if py + size.height > bounds.height {
        py - size.height
    } else {
        py
    };
    Point::new(x.max(0.0), y.max(0.0))
}

/// Whether the pointer last seen at `seen` lies near enough to `point`, the
/// item's centre a Menu key's menu opens at, for a right-to-left menu to
/// open to its left: from 3 px left of it or above it to 2 px right of it or
/// below it, both ways at once (kde-more.md K1186, at scale 1).
fn seen_near(seen: Point, point: Point) -> bool {
    let near = |d: f32| (-3.0..=2.0).contains(&d);
    near(seen.x - point.x) && near(seen.y - point.y)
}

impl<Message, Renderer: iced_core::Renderer> ContextLed<'_, '_, Message, Renderer> {
    /// Tells the rows what decides the state each is drawn in, as a bar's
    /// ([`Delayed::tell`]).
    fn tell(&self, layout: Layout<'_>, cursor: mouse::Cursor) {
        let mut record = self.spots.borrow_mut();
        record.waiting = self.wait.left.and_then(|(depth, _)| {
            let row = self.wait.branches.get(depth)?.row;
            self.row_box(layout, depth, row)
        });
        if winui::is_rule(&self.look) {
            let depth = self.wait.branches.len();
            record.focus = self.wait.focused.row(depth, self.wait.keyed.flatten());
        } else {
            record.keyed = self.wait.keyed.map(|current| {
                (self.wait.branches.iter().map(|branch| Some(branch.row)))
                    .chain([current])
                    .collect()
            });
        }
        record.point(&self.items(layout), &self.look, cursor);
    }

    /// The point the menu is placed from and whether it is placed right to
    /// left ([`context_place`]): a menu the pointer opened from the pointer
    /// in the context's direction; one the Menu key opened (kde-more.md
    /// K1186) from the item's centre to its right in either direction,
    /// right to left to the left of the pointer's x where the pointer was
    /// last seen near the centre ([`seen_near`]), its y the centre's. The
    /// slide and the flip of a Menu key's menu at the window's edges were
    /// not measured: they are a pointer's menu's of the side it opens to.
    fn placed_from(&self) -> (Point, bool) {
        let Some(seen) = self.wait.by_key else {
            return (self.pointer, self.look.rtl);
        };
        // Both in the window: a scrollable round the menu hands its
        // children the pointer's moves as the window has them, the cursor
        // alone moved by its offset (iced_widget 0.14.2 `src/scrollable.rs`,
        // `update`), and the menu's point is laid by the overlay's
        // translation (review 62 S2).
        match seen {
            Some(seen) if self.look.rtl && seen_near(seen, self.pointer) => {
                (Point::new(seen.x, self.pointer.y), true)
            }
            _ => (self.pointer, false),
        }
    }

    /// Whether the theme places a popup as KDE on X11
    /// (`layout.popup_placement` `GlobalRounded`), whose doc states where a
    /// context menu opens, slides and flips (K701 to K703).
    fn kde(&self) -> bool {
        self.look.popup_placement == Some(native_theme::PopupPlacement::GlobalRounded)
    }

    /// Whether a press outside the open menu only closes it, used up,
    /// reaching no widget under it, where the theme states so
    /// (`layout.context_menu_dismissal` `OutsidePressConsumed`, kde-more.md
    /// K705, K706); a context menu's alone, as the datum's doc leaves a
    /// combo box's list and a bar's menu unmeasured.
    fn outside_press_only_closes(&self) -> bool {
        self.look.context_menu_dismissal
            == Some(native_theme::ContextMenuDismissal::OutsidePressConsumed)
    }

    /// The menus open in `layout`, by depth: the menu itself from the pointer
    /// down or up, each submenu from its row.
    fn openings(&self, layout: Layout<'_>) -> Vec<Option<Opening>> {
        (self.items(layout).into_iter().enumerate())
            .map(|(depth, items)| {
                let items = items?;
                let opener = depth
                    .checked_sub(1)
                    .and_then(|menu| Some((menu, self.wait.branches.get(menu)?.row)));
                let (of, down) = match opener {
                    Some((menu, row)) => {
                        let from = self.row_box(layout, menu, row);
                        (row, opens_down(items, from.into_iter()))
                    }
                    None => (0, items.center_y() >= self.pointer.y),
                };
                Some(Opening { of, down })
            })
            .collect()
    }

    /// The rows' boxes of the open menus in the overlay laid out at
    /// `layout`, by depth: `iced_aw`'s content, then each submenu's, less
    /// the padding above and below the rows.
    fn items(&self, layout: Layout<'_>) -> Vec<Option<Rectangle>> {
        (layout.children().enumerate())
            .map(|(depth, menu)| {
                let menu = menu.bounds();
                let ([above, below], _) = self.look.pads(depth);
                Some(Rectangle {
                    y: menu.y + above,
                    height: (menu.height - above - below).max(0.0),
                    ..menu
                })
            })
            .collect()
    }

    /// The depth of the deepest open menu under `cursor`: as drawn, else,
    /// before a draw has recorded it, as laid out.
    fn pointed(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        (0..layout.children().count())
            .rev()
            .find(|depth| (self.menu_box(layout, *depth)).is_some_and(|menu| cursor.is_over(menu)))
    }

    /// The box of the open menu at `depth`: as drawn, else, before a draw
    /// has recorded it, as laid out.
    fn menu_box(&self, layout: Layout<'_>, depth: usize) -> Option<Rectangle> {
        let drawn = self.spots.borrow().menus.get(depth).copied().flatten();
        drawn.or_else(|| Some(layout.children().nth(depth)?.bounds()))
    }

    /// How many submenus stay open under the pointer at `point` in the menu
    /// at `depth`, off the row one is open from, by `iced_aw`'s rule
    /// ([`toward()`]): those down to the deepest the pointer is on its way to,
    /// else those above that menu.
    fn kept(&self, layout: Layout<'_>, depth: usize, point: Point) -> usize {
        let on_its_way = |opener: usize| {
            let branch = self.wait.branches.get(opener)?;
            let from = match branch.from {
                Some(from) => from,
                None => self.row_box(layout, opener, branch.row)?.center(),
            };
            let menu = self.menu_box(layout, opener)?;
            let submenu = self.menu_box(layout, opener.saturating_add(1))?;
            let rightward = submenu.center_x() > menu.center_x();
            Some(toward(from, submenu, rightward, point))
        };
        (depth..self.wait.branches.len())
            .rev()
            .find(|opener| on_its_way(*opener).unwrap_or_default())
            .map_or(depth, |opener| opener.saturating_add(1))
    }

    /// The box of the row at `index` of the menu at `depth`, as laid out.
    fn row_box(&self, layout: Layout<'_>, depth: usize, index: usize) -> Option<Rectangle> {
        let row = layout.children().nth(depth)?.children().nth(index)?;
        Some(self.row_of(row.bounds(), depth, index))
    }

    /// The box of the row at `index` of a menu at `depth` whose node is
    /// `bounds`: below the room above a first row ([`MenuLook::pads`]).
    fn row_of(&self, bounds: Rectangle, depth: usize, index: usize) -> Rectangle {
        let (_, lead) = self.look.pads(depth);
        let lead = if index == 0 { lead } else { 0.0 };
        Rectangle {
            y: bounds.y + lead,
            height: (bounds.height - lead).max(0.0),
            ..bounds
        }
    }

    /// The entries of the deepest open menu as the keys meet them.
    fn entries(&self) -> Option<&[KeyEntry]> {
        let mut entries = &*self.keys;
        for branch in &self.wait.branches {
            entries = entries.get(branch.row)?.submenu.as_slice();
        }
        Some(entries)
    }

    /// The scroll of the open menu at `depth`.
    fn scroll_at(&self, depth: usize) -> Option<&Rc<RefCell<Scroll>>> {
        match depth.checked_sub(1) {
            None => Some(&self.scroll),
            Some(branch) => self.wait.branches.get(branch).map(|branch| &branch.scroll),
        }
    }

    /// Opens the submenu of the row at `index` of the menu at `depth` in
    /// place of one open from that menu. Whether the row opens one.
    fn open_branch(
        &mut self,
        (depth, index): (usize, usize),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.close_to(depth, shell);
        let chain: Vec<usize> = (self.wait.branches.iter().map(|branch| branch.row))
            .chain([index])
            .collect();
        let scroll = Rc::new(RefCell::new(Scroll::default()));
        let Some(built) = (self.build)(&chain, &scroll) else {
            return false;
        };
        let tree = Tree::new(&built);
        self.branches.push((index, built));
        self.wait.branches.push(Branch {
            row: index,
            from: None,
            tree,
            scroll,
        });
        shell.invalidate_layout();
        shell.request_redraw();
        true
    }

    /// Closes the submenus open from the menu at `depth` and from those
    /// below it.
    fn close_to(&mut self, depth: usize, shell: &mut Shell<'_, Message>) {
        self.wait.resting = None;
        self.wait.left = None;
        if self.wait.branches.len() > depth {
            self.wait.branches.truncate(depth);
            self.branches.truncate(depth);
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    /// Opens and closes the submenus by the pointer `cursor`, in the menu at
    /// depth `pointed`, as `event` finds it: the submenu of the row under it
    /// opens once the pointer rested there for `delay`, at once at a press
    /// or with no `delay`; the one it left closes after `close`, unless the
    /// pointer reached it or is back on its row, or another is about to open
    /// in its place, and with no `close` as soon as the pointer is on
    /// another entry of the menu it opened from and not on its way to it
    /// ([`Self::kept`]), where no other opens but at a press.
    fn follow(
        &mut self,
        event: &Event,
        pointed: Option<usize>,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let spot = (cursor.position().zip(pointed))
            .filter(|_| !self.on_scroller(cursor))
            .and_then(|(point, depth)| {
                let record = self.spots.borrow();
                (record.rows.iter())
                    .find(|spot| spot.depth == depth && spot.shown.contains(point))
                    .copied()
            });
        let open_from = |wait: &ContextWait, depth: usize| wait.branches.get(depth).map(|b| b.row);
        let asks = |shell: &mut Shell<'_, Message>, at: Option<Instant>| match at {
            Some(at) => shell.request_redraw_at(at),
            None => shell.request_redraw(),
        };
        let on_opener =
            spot.is_some_and(|spot| open_from(self.wait, spot.depth) == Some(spot.index));
        if let (Some(depth), Some(point)) = (pointed, cursor.position()) {
            if on_opener {
                if let Some(branch) = self.wait.branches.get_mut(depth) {
                    branch.from = Some(point);
                }
            } else if self.close.is_none() && !pressed {
                let kept = self.kept(layout, depth, point);
                if kept > depth {
                    self.close_to(kept, shell);
                    return;
                }
            }
        }
        let lit_alone = lit::is_rule(&self.look, self.delay) && !pressed;
        let opens = (spot.filter(|_| !lit_alone))
            .filter(|spot| spot.submenu && !on_opener)
            .map(|spot| (spot.depth, spot.index));
        if let Some(row) = opens {
            let mut since = match self.wait.resting {
                Some((at, since)) if at == row => since,
                _ => Since::default(),
            };
            let waited = match self.delay {
                Some(delay) if !pressed => since.at(now, delay),
                _ => Waited::Over,
            };
            match waited {
                Waited::Over => {
                    if self.open_branch(row, shell)
                        && let Some(branch) = self.wait.branches.last_mut()
                    {
                        branch.from = cursor.position();
                    }
                    return;
                }
                Waited::Redraw(at) => {
                    self.wait.resting = Some((row, since));
                    asks(shell, at);
                }
            }
        } else {
            self.wait.resting = None;
        }
        let deepest = self.wait.branches.len();
        let off = match pointed {
            _ if deepest == 0 => None,
            Some(depth) if depth >= deepest => None,
            Some(depth) => (!on_opener).then_some(depth),
            // Off the menu GTK's submenu stays (gnome-rows.md GN-89.19).
            None if gtk::is_rule(&self.look) => None,
            None => Some(
                (self.wait.left.map(|(depth, _)| depth))
                    .filter(|depth| *depth < deepest)
                    .unwrap_or_default(),
            ),
        };
        let Some(depth) = off else {
            self.wait.left = None;
            return;
        };
        let mut since = match self.wait.left {
            Some((at, since)) if at == depth => since,
            _ => Since::default(),
        };
        match self.close.map(|close| since.at(now, close)) {
            Some(Waited::Over) if opens.is_none() => self.close_to(depth, shell),
            Some(waited) => {
                self.wait.left = Some((depth, since));
                if let Waited::Redraw(at) = waited {
                    asks(shell, at);
                }
            }
            None if pointed.is_some() && opens.is_none() => self.close_to(depth, shell),
            None => {}
        }
    }

    /// Hands `event` to the rows of the open menus, `cursor` to those of the
    /// menu at depth `pointed` alone: a button or a finger on a submenu not
    /// to `iced_aw`, which would close the menu as at a press outside it;
    /// and at a redraw the row a submenu opened from has the pointer at its
    /// middle, as `iced_aw` hands it to a bar's, which keeps it highlighted.
    #[allow(clippy::too_many_arguments)]
    fn hand(
        &mut self,
        event: &Event,
        pointed: Option<usize>,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let handed = self.spots.borrow().back(cursor);
        let redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let cursors: Vec<mouse::Cursor> = (0..=self.branches.len())
            .map(|depth| {
                if self.branches.is_empty() || pointed == Some(depth) {
                    return handed;
                }
                let opener = (self.wait.branches.get(depth))
                    .filter(|_| redraw)
                    .and_then(|branch| self.row_box(layout, depth, branch.row))
                    .map(|row| row.center())
                    .filter(|point| {
                        !(self.scroll_at(depth))
                            .and_then(|scroll| scroll.try_borrow().ok())
                            .is_some_and(|scroll| scroll.on_scroller(*point))
                    });
                opener.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available)
            })
            .collect();
        let mut cursors = cursors.into_iter();
        let first = cursors.next().unwrap_or(mouse::Cursor::Unavailable);
        let on_branch = pointed.is_some_and(|depth| depth > 0)
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
                    | Event::Touch(_)
            );
        if !on_branch {
            self.inner
                .as_overlay_mut()
                .update(event, layout, first, renderer, clipboard, shell);
        }
        let viewport = layout.bounds();
        for ((((_, rows), branch), menu), cursor) in (self.branches.iter_mut())
            .zip(&mut self.wait.branches)
            .zip(layout.children().skip(1))
            .zip(cursors)
        {
            rows.as_widget_mut().update(
                &mut branch.tree,
                event,
                menu,
                cursor,
                renderer,
                clipboard,
                shell,
                &viewport,
            );
        }
    }

    /// Closes the menu: `iced_aw` closes it on a resize (iced_aw 0.14.1
    /// `src/widget/overlay/context_menu.rs`, `update`), as a bar's
    /// ([`Delayed::shut`]).
    fn shut(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let resized = Event::Window(window::Event::Resized(layout.bounds().size()));
        self.inner
            .as_overlay_mut()
            .update(&resized, layout, cursor, renderer, clipboard, shell);
        *self.wait = self.wait.closed();
        self.branches.clear();
        shell.request_redraw();
    }

    /// [`Self::shut`] by an event that goes no further.
    fn close_all(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.shut(layout, cursor, renderer, clipboard, shell);
        shell.capture_event();
    }

    /// Triggers the row at `index` of the open menu at `depth`, as Return or
    /// its letter triggers it: it publishes its message at a redraw the
    /// menus are handed, and they close ([`Delayed::trigger`]). Whether it
    /// published.
    fn trigger(
        &mut self,
        at: (usize, usize),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let acted = self.publish(at, layout, renderer, clipboard, shell);
        if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        }
        acted
    }

    /// [`Delayed::linger`].
    fn linger(&mut self, shell: &mut Shell<'_, Message>) {
        if !self.wait.branches.is_empty() {
            self.close_to(0, shell);
            self.wait.keyed = None;
        }
        self.wait.linger.begin(shell);
    }

    /// [`Delayed::click`].
    fn click(
        &mut self,
        at: (usize, usize),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.look.linger.is_none() {
            return self.trigger(at, layout, cursor, renderer, clipboard, shell);
        }
        let acted = self.publish(at, layout, renderer, clipboard, shell);
        if acted {
            self.linger(shell);
            shell.capture_event();
        }
        acted
    }

    /// The row a release that `release` says acts runs where the theme has
    /// the menus stay after it ([`MenuLook::linger`]): the one drawn under
    /// `cursor`. `iced_aw`, which closes its menu at every release of the
    /// left button, is then not handed it.
    fn clicked(&self, release: Release, cursor: mouse::Cursor) -> Option<(usize, usize)> {
        let Release::Act(depth) = release else {
            return None;
        };
        let point = cursor.position().filter(|_| self.look.linger.is_some())?;
        let record = self.spots.borrow();
        (record.rows.iter())
            .find(|spot| spot.depth == depth && spot.acts && spot.shown.contains(point))
            .map(|spot| (spot.depth, spot.index))
    }

    /// [`Delayed::publish`].
    fn publish(
        &mut self,
        (depth, index): (usize, usize),
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.spots.borrow_mut().trigger = Some((depth, index));
        self.hand(
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            None,
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
        let mut record = self.spots.borrow_mut();
        record.trigger = None;
        std::mem::take(&mut record.acted)
    }

    /// The deepest open menu's current row as the keys find it: the one they
    /// made current while they lead, else the enabled row drawn under the
    /// pointer, or under GTK's rule the one it left ([`gtk::kept`]).
    fn current(&self, cursor: mouse::Cursor) -> Option<usize> {
        if let Some(current) = self.wait.keyed {
            return current;
        }
        self.pointed_row(cursor).or_else(|| {
            let chain: Vec<usize> = self.wait.branches.iter().map(|branch| branch.row).collect();
            gtk::kept(
                self.wait.under.as_ref(),
                &chain,
                self.entries().unwrap_or_default(),
            )
        })
    }

    /// The enabled row of the deepest open menu drawn under `cursor`.
    fn pointed_row(&self, cursor: mouse::Cursor) -> Option<usize> {
        let point = cursor.position()?;
        if self.on_scroller(cursor) {
            return None;
        }
        let deepest = self.wait.branches.len();
        let record = self.spots.borrow();
        record
            .rows
            .iter()
            .find(|spot| spot.depth == deepest && spot.enabled && spot.shown.contains(point))
            .map(|spot| spot.index)
    }

    /// Whether `cursor` lies on a scroller shown of a scrolled menu, the
    /// deepest drawn under it
    /// ([`scrolled::ScrolledRows`]), where no row is under it.
    fn on_scroller(&self, cursor: mouse::Cursor) -> bool {
        let record = self.spots.borrow();
        let depth = (cursor.position())
            .and_then(|point| {
                (record.menus.iter())
                    .rposition(|menu| menu.is_some_and(|menu| menu.contains(point)))
            })
            .unwrap_or_default();
        let laid = record.back(cursor);
        laid.position().is_some_and(|point| {
            (self.scroll_at(depth))
                .and_then(|scroll| scroll.try_borrow().ok())
                .is_some_and(|scroll| scroll.on_scroller(point))
        })
    }

    /// Closes the deepest submenu, as a key closes it: the row it opened from
    /// is then current.
    fn close_deepest(&mut self, shell: &mut Shell<'_, Message>) {
        let opener = self.wait.branches.last().map(|branch| branch.row);
        self.close_to(self.wait.branches.len().saturating_sub(1), shell);
        self.wait.keyed = Some(opener);
    }

    /// Takes a key pressed while the menu is open, as a bar's menu takes it
    /// ([`Delayed::key`]), and its letters as
    /// `fonts::mnemonic_in_context_menu` has them: whether it took it. Under
    /// KDE's rule no key goes further than the menu: one with Ctrl or the
    /// logo key, or with Shift and no letter the mnemonics read, does nothing
    /// and is used up (kde-more.md K1300, measured of Ctrl+A; K643 of the
    /// keys without Ctrl).
    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::key::Named;
        use native_theme::fonts;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        // `iced_aw` closes its menu at Escape whatever the modifiers held
        // (iced_aw 0.14.1 `src/widget/overlay/context_menu.rs`, `update`):
        // every Escape closes it here, so that the open state kept in
        // `ContextWait` and `iced_aw`'s stay one (review 41, M1); but that
        // a plain one closes the deepest submenu alone under KDE's keys and
        // WinUI's (windows.md E52).
        if *key == keyboard::Key::Named(Named::Escape) {
            let winui = winui::is_rule(&self.look);
            let one = (self.look.qt_keys || winui) && modifiers.is_empty();
            if one && !self.wait.branches.is_empty() {
                self.close_deepest(shell);
                if winui {
                    self.wait.focused = winui::Focused::by_key();
                }
                shell.capture_event();
            } else {
                self.close_all(layout, cursor, renderer, clipboard, shell);
            }
            return true;
        }
        if !self.look.qt_keys {
            return self.look.rule.is_some_and(|rule| {
                self.key_by(rule, event, layout, cursor, renderer, clipboard, shell)
            });
        }
        let mnemonic = mnemonic_key(key, modified_key, *modifiers)
            .filter(|_| fonts::mnemonic_keys_active(self.look.mnemonic));
        if !modifiers.is_empty() && mnemonic.is_none() {
            shell.capture_event();
            return true;
        }
        let named = match key {
            keyboard::Key::Named(named) if modifiers.is_empty() => Some(*named),
            _ => None,
        };
        let entries = self.entries().map(<[KeyEntry]>::to_vec).unwrap_or_default();
        let current = self.current(cursor);
        let deepest = self.wait.branches.len();
        let at = |index: Option<usize>| index.and_then(|index| entries.get(index));
        let acts = at(current).is_some_and(|entry| entry.acts);
        let opens = at(current).is_some_and(|entry| !entry.submenu.is_empty());
        let (into, out) = if self.look.rtl {
            (Named::ArrowLeft, Named::ArrowRight)
        } else {
            (Named::ArrowRight, Named::ArrowLeft)
        };
        // The row whose submenu the key opens.
        let mut branch = None;
        let mut keyed = current;
        // Whether a page key scrolled a menu by its scrollers
        // ([`Scroll::page`]).
        let mut paged = false;
        match named {
            Some(Named::ArrowDown) => keyed = next_current(&entries, current, true),
            Some(Named::ArrowUp) => keyed = next_current(&entries, current, false),
            Some(Named::Home) => keyed = first_current(&entries),
            Some(Named::End) => keyed = next_current(&entries, None, false),
            Some(page @ (Named::PageUp | Named::PageDown)) if current.is_some() => {
                let forward = page == Named::PageDown;
                let enabled = |index: usize| entries.get(index).is_some_and(|entry| entry.enabled);
                let scrolled = self
                    .scroll_at(deepest)
                    .and_then(|scroll| scroll.try_borrow_mut().ok())
                    .and_then(|mut scroll| scroll.page(forward, enabled));
                match scrolled {
                    Some(row) => {
                        paged = true;
                        keyed = row.or(current);
                    }
                    None if forward => keyed = next_current(&entries, None, false),
                    None => keyed = first_current(&entries),
                }
            }
            Some(Named::Enter) if current.is_none() => keyed = first_current(&entries),
            Some(Named::Enter) if acts => {
                if let Some(index) = current
                    && self.trigger((deepest, index), layout, cursor, renderer, clipboard, shell)
                {
                    return true;
                }
            }
            Some(key) if (key == Named::Enter || key == into) && opens => branch = current,
            Some(key) if key == out && deepest > 0 => {
                self.close_deepest(shell);
                shell.capture_event();
                return true;
            }
            // A letter, with Alt or not, its rows take or not (K643), and
            // Alt alone, which does nothing but show the line; every other
            // plain key does nothing in an open menu.
            _ => {
                if let Some(letter @ MnemonicKey::Char { .. }) = mnemonic {
                    let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
                    match fonts::mnemonic_in_context_menu(&items, &self.titles, current, letter) {
                        Some(MnemonicAction::Trigger(index)) => {
                            if self.trigger(
                                (deepest, index),
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                            ) {
                                return true;
                            }
                        }
                        Some(MnemonicAction::OpenSubmenu(index)) => branch = Some(index),
                        Some(MnemonicAction::Activate(index)) => keyed = Some(index),
                        _ => {}
                    }
                }
            }
        }
        if let Some(index) = branch {
            if self.open_branch((deepest, index), shell) {
                keyed = at(branch).and_then(|entry| first_current(&entry.submenu));
            }
            self.wait.keyed = Some(keyed);
            shell.request_redraw();
            shell.capture_event();
            return true;
        }
        // A menu cut to its window scrolls to the row the key made current
        // (kde-more.md K1005, K1092): Home to its start, End to its end.
        let moved = self
            .scroll_at(deepest)
            .and_then(|scroll| scroll.try_borrow_mut().ok())
            .is_some_and(|mut scroll| match named {
                _ if paged => true,
                Some(Named::Home) => scroll.go_start(),
                Some(Named::End) => scroll.go_end(),
                _ if keyed != current => keyed.is_some_and(|row| scroll.reveal(row)),
                _ => false,
            });
        if moved {
            shell.invalidate_layout();
        }
        if moved || self.wait.keyed != Some(keyed) {
            shell.request_redraw();
        }
        self.wait.keyed = Some(keyed);
        shell.capture_event();
        true
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for ContextLed<'_, '_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    /// `iced_aw`'s layout; under KDE's placement its menu put where KDE
    /// puts a context menu ([`context_place`]) in place of `iced_aw`'s,
    /// which turns it to the pointer's left at the right edge; then each
    /// open submenu beside the row it opened from ([`branch_place`]).
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self.inner.as_overlay_mut().layout(renderer, bounds);
        let Some(content) = node.children().first() else {
            return node;
        };
        let mut menu = content.clone();
        if self.kde() {
            let (from, rtl) = self.placed_from();
            let pointer = crate::scale::pointer_on_screen(from, crate::scale::current());
            let size = content.size();
            let mut at = context_place(pointer, size, bounds, rtl);
            // A Menu key's point may lie out of the window, the current item
            // scrolled out of view (K1219): the menu, which iced cannot open
            // outside the window, is kept inside it on both axes.
            if self.wait.by_key.is_some() {
                at.x = at.x.min(bounds.width - size.width).max(0.0);
                at.y = at.y.min(bounds.height - size.height).max(0.0);
            }
            menu = menu.move_to(at);
        }
        let limits = layout::Limits::new(Size::ZERO, bounds);
        let mut menus = Vec::with_capacity(self.branches.len().saturating_add(1));
        let rows: Vec<usize> = self.wait.branches.iter().map(|branch| branch.row).collect();
        for (depth, index) in rows.into_iter().enumerate() {
            let opener = (menu.children().get(index)).map(|row| {
                let Rectangle { x, y, .. } = menu.bounds();
                let laid = super::drop_down::moved(row.bounds(), Vector::new(x, y));
                self.row_of(laid, depth, index)
            });
            let (Some(opener), Some((_, rows)), Some(branch)) = (
                opener,
                self.branches.get_mut(depth),
                self.wait.branches.get_mut(depth),
            ) else {
                break;
            };
            let laid = rows
                .as_widget_mut()
                .layout(&mut branch.tree, renderer, &limits);
            let ([above, _], _) = self.look.pads(depth.saturating_add(1));
            let at = branch_place(&self.look, opener, above, laid.size(), bounds);
            menus.push(std::mem::replace(&mut menu, laid.move_to(at)));
        }
        menus.push(menu);
        layout::Node::with_children(node.size(), menus)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        if leave::is_no_menus(layout) {
            return;
        }
        let comings = &self.look.comings;
        let (cuts, opacities) = (self.wait.motions).drawn(&self.openings(layout), comings);
        {
            let mut record = self.spots.borrow_mut();
            record.rows.clear();
            record.items.clear();
            record.alt = self.wait.alt.counts();
            record.lay(self.items(layout), &self.look);
            record.cuts = cuts;
            record.opacities = opacities;
            record.drawings = self.wait.motions.drawings(comings);
        }
        self.tell(layout, cursor);
        (self.wait.motions).paint(renderer, theme, style.text_color, comings);
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
        let viewport = layout.bounds();
        for (((_, rows), branch), menu) in (self.branches.iter())
            .zip(&self.wait.branches)
            .zip(layout.children().skip(1))
        {
            rows.as_widget().draw(
                &branch.tree,
                renderer,
                theme,
                style,
                menu,
                cursor,
                &viewport,
            );
        }
        self.spots.borrow_mut().drawings = None;
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if leave::is_no_menus(layout) {
            return;
        }
        if let Some(items) = self.items(layout).into_iter().next().flatten() {
            let (_, window) = panel_of(items, self.look.pads(0).0, self.look.popup_placement);
            operation.container(self.id.as_ref(), window);
        }
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
        for (((_, rows), branch), menu) in (self.branches.iter_mut())
            .zip(&mut self.wait.branches)
            .zip(layout.children().skip(1))
        {
            rows.as_widget_mut()
                .operate(&mut branch.tree, menu, renderer, operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.wait.motions.see(event);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let openings = self.openings(layout);
            if (self.wait.motions).frame(&openings, &self.look.comings, *now) {
                shell.request_redraw();
            }
        }
        let before = self.wait.alt.counts();
        self.wait.alt.see(event, self.look.alt_delay, shell);
        if self.wait.alt.counts() != before {
            shell.request_redraw();
        }
        match self.wait.linger.see(event, self.look.linger, shell) {
            Lingers::Not => {}
            Lingers::Stays => {
                if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                    let none = mouse::Cursor::Unavailable;
                    self.hand(event, None, layout, none, renderer, clipboard, shell);
                }
                return;
            }
            Lingers::Ends => {
                self.shut(layout, cursor, renderer, clipboard, shell);
                shell.invalidate_layout();
                return;
            }
        }
        // The pointer, moved, pressed or scrolled, leads again.
        let on_row = self.spots.borrow().on_row(cursor);
        let pointer = keys::pointer_leads(self.look.rule, event, on_row);
        let winui = winui::is_rule(&self.look);
        if winui {
            // WinUI's focused row stays under the pointer's moves ([`winui`]).
            self.wait.focused.apart |= pointer;
            if self.let_go(event, layout, cursor, renderer, clipboard, shell) {
                return;
            }
        } else if pointer && let Some(current) = self.wait.keyed.take() {
            self.wait.under = gtk::is_rule(&self.look).then(|| Keyed {
                chain: self.wait.branches.iter().map(|branch| branch.row).collect(),
                current,
            });
            shell.request_redraw();
        }
        if gtk::is_rule(&self.look) && self.wait.keyed.is_none() {
            self.keep_lit(cursor);
        }
        if self.key(event, layout, cursor, renderer, clipboard, shell) {
            // The pointer, leading again, waits anew.
            self.wait.resting = None;
            self.wait.left = None;
            return;
        }
        // A press outside the menu closes it. Where the theme states KDE's
        // dismissal a press of the right or the left button goes no
        // further: it reopens no menu and reaches no widget under it (K705,
        // K706); else, and for a finger, which the datum does not cover and
        // no reading measured, as `iced_aw` has it, which hands it on to what
        // lies under the menu.
        let button = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left | mouse::Button::Right
            ))
        );
        let finger = matches!(event, Event::Touch(touch::Event::FingerPressed { .. }));
        let pointed = self.pointed(layout, cursor);
        let on_branch = pointed.is_some_and(|depth| depth > 0);
        let inside = on_branch
            || layout
                .children()
                .next()
                .is_some_and(|content| cursor.is_over(content.bounds()));
        if (button || finger) && !inside {
            if button && self.outside_press_only_closes() {
                self.close_all(layout, cursor, renderer, clipboard, shell);
            } else {
                self.inner
                    .as_overlay_mut()
                    .update(event, layout, cursor, renderer, clipboard, shell);
                *self.wait = self.wait.closed();
                self.branches.clear();
            }
            return;
        }
        // While the keys lead, the pointer at rest opens and closes nothing.
        if self.wait.keyed.is_none() || self.wait.focused.apart {
            let was: Vec<usize> = self.wait.branches.iter().map(|branch| branch.row).collect();
            self.follow(event, pointed, layout, cursor, shell);
            if winui {
                self.refocus(&was);
            }
        }
        if gtk::is_rule(&self.look)
            && self.released_gtk(event, layout, cursor, renderer, clipboard, shell)
        {
            return;
        }
        // A press or a release on a scroller of a menu cut to its window
        // goes to no row and keeps the menu open.
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
        ) && self.on_scroller(cursor)
        {
            self.wait.pressed = None;
            self.wait.press.end();
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        let release = if winui {
            self.spots.borrow_mut().press_on_row(event, cursor)
        } else {
            (self.spots.borrow()).release(&mut self.wait.pressed, event, cursor)
        };
        let left_release = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
        );
        // A release that keeps the menu open is not handed to `iced_aw`,
        // which closes it at every release of the left button; before a
        // draw has recorded the menu it is, and a row pressed and released
        // over itself acts.
        if left_release
            && release == Release::Keep
            && self.spots.borrow().menus.iter().any(Option::is_some)
        {
            self.wait.press.end();
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        // One that closes the menus over a submenu, which `iced_aw`, which
        // would close its own, does not get.
        if left_release && release == Release::Close && on_branch {
            self.wait.press.end();
            self.close_all(layout, cursor, renderer, clipboard, shell);
            return;
        }
        if let Some(row) = self.clicked(release, cursor) {
            self.wait.press.end();
            if self.click(row, layout, cursor, renderer, clipboard, shell) {
                return;
            }
        }
        {
            let mut record = self.spots.borrow_mut();
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) {
                record.press.begin();
                shell.request_redraw();
            }
            record.release = match release {
                Release::Act(depth) => Some(depth),
                Release::Keep | Release::Close => None,
            };
        }
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.tell(layout, cursor);
        }
        self.hand(event, pointed, layout, cursor, renderer, clipboard, shell);
        if on_branch
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
                    | Event::Touch(_)
            )
        {
            shell.capture_event();
        }
        let acted = {
            let mut record = self.spots.borrow_mut();
            record.release = None;
            if left_release
                || matches!(
                    event,
                    Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
                )
            {
                record.press.end();
                shell.request_redraw();
            }
            std::mem::take(&mut record.acted)
        };
        // A finger's tap, at whose end `iced_aw` leaves its menu open.
        if acted && !left_release && self.look.linger.is_some() {
            self.linger(shell);
        } else if acted {
            self.close_all(layout, cursor, renderer, clipboard, shell);
        } else if (left_release && !on_branch)
            || matches!(event, Event::Window(window::Event::Resized(_)))
        {
            *self.wait = self.wait.closed();
            self.branches.clear();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let handed = self.spots.borrow().back(cursor);
        let viewport = layout.bounds();
        let pointed = self.pointed(layout, cursor);
        let branch = pointed
            .and_then(|depth| depth.checked_sub(1))
            .and_then(|depth| {
                let (_, rows) = self.branches.get(depth)?;
                let tree = &self.wait.branches.get(depth)?.tree;
                let menu = layout.children().skip(1).nth(depth)?;
                let rows = rows.as_widget();
                Some(rows.mouse_interaction(tree, menu, handed, &viewport, renderer))
            });
        let interaction = branch.unwrap_or_else(|| {
            self.inner
                .as_overlay()
                .mouse_interaction(layout, handed, renderer)
        });
        // What lies under an open menu is not under the pointer there.
        if pointed.is_some() {
            interaction.max(mouse::Interaction::Idle)
        } else {
            interaction
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// What a menu and a bar's titles draw of the theme `r`, each part by name
/// as text, for the contract's walk: a row's fill and its label's,
/// shortcut's, icon's, check's and arrow's colours at rest, hovered, pressed
/// and disabled, the separator, the heading, the shadow, the focus's rings,
/// a tall menu's scrollers, a title's style at rest, hovered, with its menu
/// open and disabled, and the bar's box.
#[cfg(test)]
pub(crate) fn walked(r: &ResolvedTheme) -> Vec<(String, String)> {
    use iced_widget::button::Status;
    let mut rows = Vec::new();
    let mut row = |part: &str, value: String| {
        rows.push((format!("crate::widgets::menu ({part})"), value));
    };
    match menu_look(r) {
        Err(unmapped) => row("look", unmapped.to_string()),
        Ok(look) => {
            for (i, state) in ["rest", "hovered", "pressed", "disabled"]
                .into_iter()
                .enumerate()
            {
                row(&format!("row, {state}"), format!("{:?}", look.rows.get(i)));
                row(
                    &format!("label, {state}"),
                    format!("{:?}", look.labels.get(i)),
                );
                row(
                    &format!("shortcut, {state}"),
                    format!("{:?}", look.shortcuts.get(i)),
                );
                row(
                    &format!("icon, {state}"),
                    format!("{:?}", look.icons.get(i)),
                );
                row(
                    &format!("check, {state}"),
                    format!("{:?}", look.checks.get(i)),
                );
                row(
                    &format!("arrow, {state}"),
                    format!("{:?}", look.arrows.get(i)),
                );
            }
            let s = &look.separator;
            row("separator", format!("{:?}", (s.fill, s.line, s.margin)));
            row("heading", format!("{:?}", look.section.color));
            row("shadow", format!("{:?}", look.shadow));
            row("rings, a row's and a title's", format!("{:?}", look.rings));
            let scrollers = Scrollers::of(r, look.qt_keys);
            row("scrollers", format!("{scrollers:?}"));
        }
    }
    for (status, name) in [
        (Status::Active, "rest"),
        (Status::Hovered, "hovered"),
        (Status::Pressed, "pressed"),
        (Status::Disabled, "disabled"),
    ] {
        let named = if status == Status::Disabled {
            ", under the pointer"
        } else {
            ", its menu open"
        };
        for (open, open_name) in [(None, ""), (Some(0), named)] {
            let style = title_style(r, 0, Rc::new(Cell::new(open)))
                .map(|style| style(&Theme::Light, status))
                .map(|style| (style.background, style.text_color));
            row(&format!("title, {name}{open_name}"), format!("{style:?}"));
        }
    }
    let bar = r.menu_bar.bar(WidgetState::DISABLED);
    row("bar, disabled", format!("{:?}", crate::fill_of(&bar, "")));
    let bar = r.menu_bar.bar(WidgetState::NONE);
    let look = crate::paint::Look::of(&bar, "menu_bar.bar(NONE)", None);
    row("bar", format!("{look:?}"));
    rows
}

#[cfg(test)]
mod tests;
