//! [`TabBar`]: the platform's tab bar, a strip of tabs of which one is
//! open, which scrolls sideways where the tabs do not fit.

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Element, Event, Length, Padding, Point, Rectangle, Shell,
    Size, Theme, Vector, image, keyboard, mouse, overlay, svg, touch, window,
};
use iced_widget::button;
use native_theme::{
    Direction, FocusKind, IconStated, PartStated, PartStyle, ResolvedTheme, Stroke, WidgetState,
};

use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};

use super::MnemonicLine;
use super::button::Icon;
use super::drop_down::bounding::{NaturalWidths, label_paragraph};
use super::mark::MarkPaint;
use super::mnemonic::{Spot, owner};
use super::paint_margin::PaintMargin;
use super::row::{Dim, line_opacity, part_opacity, pointed};
use super::scroll::{asked, reaches_disabled};
use super::text_field::{state_mut, state_of};
use crate::fade::{FadedPart, Fades, MIXED, PartFade, PartMoves, faded_focus, frame_parts};
use crate::focus_ring::{
    Focus, RingLook, Stays, UnderlineLook, lines_stay, rings_stay, text_box, weighted,
};
use crate::opacity::{faded, ink};
use crate::paint::{Look, aw_lined, lineless, paint_part, paint_part_layered};
use crate::scale;
use crate::tab_flares::FlareLook;
use crate::tab_indicator::IndicatorLook;
use crate::{Mapped, RingHomes, Unmapped, part_focus, part_ring_look, text_color_of};

mod separators;
use separators::Separators;

/// The pointer's states a tab is asked in: at rest, hovered, pressed, which
/// shows only while the pointer is over it.
const POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
];

/// The flags a tab's fades draw it from.
const FLAGS: [WidgetState; 5] = [
    WidgetState::SELECTED,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::FOCUSED,
    WidgetState::FOCUS_VISIBLE,
];

/// The focus's states a tab is asked in: none, the focus a pointer gave,
/// the focus a key gave.
const FOCUS: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// How many states a tab is read in: unselected in every pointer's state,
/// and selected in every pointer's and focus's state (the bar's focus
/// shows on its selected tab alone).
pub(crate) const STATES: usize = POINTER.len() + POINTER.len() * FOCUS.len();

/// The states a tab is read in, in the order of [`TabBarLook::tabs`], each
/// with its flags and a name for the contract's rows.
pub(crate) fn tab_states() -> Vec<(WidgetState, String)> {
    let mut states = Vec::with_capacity(STATES);
    let at = ["rest", "hovered", "pressed"];
    for (pointer, at) in POINTER.iter().zip(at) {
        states.push((*pointer, format!("unselected, {at}")));
    }
    for (pointer, at) in POINTER.iter().zip(at) {
        for (focus, held) in FOCUS.iter().zip(["", ", focused", ", focused by key"]) {
            states.push((
                WidgetState::SELECTED | *pointer | *focus,
                format!("selected, {at}{held}"),
            ));
        }
    }
    states
}

/// The index in [`TabBarLook::tabs`] of a tab selected or not, in the
/// pointer's state `pointer` and the focus's `focus`, each an index into
/// its table; an unselected tab has no focus's state.
fn index_of(selected: bool, pointer: usize, focus: usize) -> Option<usize> {
    if selected {
        pointer
            .checked_mul(FOCUS.len())?
            .checked_add(focus)?
            .checked_add(POINTER.len())
    } else {
        (focus == 0).then_some(pointer)
    }
}

/// What a tab draws in one state: its part, its label's colour, where the
/// label's style states one, and its indicator line, where
/// `tab.indicator` states one for the state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabLook {
    pub(crate) look: Look,
    /// How far its box is drawn from the sides of the tab's place.
    margin: PaintMargin,
    pub(crate) label: Option<Color>,
    /// What dims a disabled bar's label.
    dim: Dim,
    pub(crate) indicator: Option<IndicatorLook>,
}

/// How a focused bar shows its focus, on its selected tab. A bar holds one.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum TabFocus {
    /// The theme states none.
    None,
    /// A ring inside the tab, for a focus a pointer gave and one a key
    /// gave: its offset minus its width and its corners the tab's grown
    /// by that, whatever the theme states for either.
    Ring(Option<RingLook>, Option<RingLook>),
    /// A line under the label ([`UnderlineLook::line`]), shown for a focus
    /// a key gave alone where it says keyboard only.
    Underline(UnderlineLook),
}

impl TabFocus {
    /// How long it stays without a key.
    fn stays(self) -> Stays {
        match self {
            Self::None => Stays::default(),
            Self::Ring(pointer, key) => rings_stay((pointer, key)),
            Self::Underline(line) => lines_stay([Some(line); 2]),
        }
    }
}

/// What a [`TabBar`] reads of the theme, once ([`tab_bar_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabBarLook {
    /// `tab.bar(NONE)`, drawn over the whole bar.
    pub(crate) bar: Look,
    /// The room between the bar's edge and its tabs and trailing element:
    /// on each side `tab.bar(NONE)`'s stated padding, none where unstated,
    /// plus its line there, the model's padding counting from the stroke's
    /// inner edge (kde-breeze: the line under the tabs, 1, K813, and 1 at
    /// the leading end, K814); under `tab.layout` `GtkNotebook` the bottom
    /// line takes no room, the tabs standing over its row (adwaita, GN-46).
    pub(crate) inset: Padding,
    /// [`Self::inset`] of a bar standing alone ([`TabBar::alone`]): none
    /// under `tab.layout` `QTabBar` (kde-breeze), the bar as high as its
    /// tabs and its first tab at its leading edge, its line on the tabs'
    /// last row (`native_theme::TabLayout::QTabBar`, K249); elsewhere
    /// [`Self::inset`], those layouts having no such bar.
    pub(crate) alone_inset: Padding,
    /// How far in from the bar's left and right edge its bottom line runs:
    /// under `tab.layout` `QTabBar` `tab.bar(NONE)`'s stated padding, where
    /// the page's frame starts (kde-breeze's from x 1, K814), none for a
    /// bar standing alone; elsewhere none, the line across the whole bar
    /// (GN-46).
    line_in: [f32; 2],
    /// Whether the bar is as high as its tabs whatever its trailing element,
    /// which reaches out of it: under `tab.layout` `QTabBar` (kde-breeze's
    /// bar 31 high, its tabs and its line, K249).
    as_high_as_tabs: bool,
    /// Each tab state of [`tab_states`]: `tab.tab` and `tab.label`, the
    /// selected tab rounded on its top corners alone.
    pub(crate) tabs: Vec<TabLook>,
    /// The tabs' fades, where the theme states them.
    fades: Option<FadedPart>,
    /// How a tab goes from one state's look to the next's by its transition,
    /// where the theme states no fades, and how its indicator's line does;
    /// `None` at once.
    tab_moves: Option<PartMoves>,
    line_moves: Option<PartMoves>,
    /// [`Self::tabs`] and [`Self::fades`] of a bar standing alone
    /// ([`TabBar::alone`]) where the theme states no stroke for a tab: each
    /// in the line of `iced_aw`'s own `TabBar` ([`aw_lined`]).
    pub(crate) alone_tabs: Option<(Vec<TabLook>, Option<FadedPart>)>,
    /// A tab's padding round its label.
    pub(crate) padding: Padding,
    /// A tab's least width and height, where stated.
    pub(crate) min: [Option<f32>; 2],
    /// `tab.item_gap`: the space between neighbours.
    pub(crate) gap: f32,
    /// `tab.separator`: the line between neighbours.
    pub(crate) separators: Separators,
    /// The room the strip keeps at both ends for the selected tab's flares.
    pub(crate) room: f32,
    /// The selected tab's flares, where the theme states them.
    pub(crate) flares: Option<FlareLook>,
    /// The selected tab has a line and none at its bottom: it is open to
    /// its page.
    pub(crate) open: bool,
    /// The focus's look.
    pub(crate) focus: TabFocus,
    /// The context's direction is right to left: the first tab stands
    /// right-most.
    pub(crate) rtl: bool,
    /// `typography.font_whole_pixels` where the theme measures as Qt does
    /// ([`super::drop_down::bounding::whole_pixels`]): a label's advance is
    /// rounded up to a whole pixel (K180) where it is no text read as
    /// [`Self::qt_metrics`] reads one.
    pub(crate) whole_pixels: bool,
    /// The theme measures text as Qt does (`typography.text_metrics`
    /// `QtFontMetrics`, [`super::drop_down::bounding::qt_metrics`]): a
    /// label is as wide as its text's natural width (K257,
    /// [`super::drop_down::bounding::natural_width`]) where it is a
    /// [`super::TextLine`] or iced's `text` read so.
    pub(crate) qt_metrics: bool,
    /// Whether the theme states `tab.interaction` `QTabBar`: with the focus
    /// Left and Right choose the next tab, stopping at the ends, swapped
    /// right to left (K231), and the wheel's lines choose a tab
    /// (kde-more.md K937); else, as `iced_aw`'s `TabBar`, no key and no
    /// wheel chooses one.
    pub(crate) qt_keys: bool,
    /// Whether the theme states `tab.interaction` `GtkNotebook` (adwaita,
    /// gnome-black-box.md GN-81): a scroll button's press steps one tab and
    /// focuses the bar, held it repeats, a right press goes to an end; with
    /// the focus Left and Right, Ctrl+Page Up and Ctrl+Page Down choose the
    /// next tab going round, Home and End the ends; the wheel chooses none.
    pub(crate) gtk_notebook: bool,
    /// The width of `tab.bar(NONE)`'s line on its left and its right side:
    /// the room an end with a scroll button keeps ([`ScrollButtons`]).
    pub(crate) side_lines: [f32; 2],
    /// GTK's notebook's scroll buttons, where the theme states
    /// `tab.layout` `GtkNotebook` and a positive, finite
    /// `tab.scroll_button(NONE).min_size[0]`; `None` otherwise, where
    /// tabs that do not fit scroll with no button of their own.
    pub(crate) notebook: Option<ScrollButtons>,
}

/// The states a scroll button is read in, in the order of
/// [`ScrollButtons::states`]: at rest, hovered, pressed, and disabled, as
/// the button at the end the strip has reached is.
const SCROLL_STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
    WidgetState::DISABLED,
];

/// How far the first and the last tab shown run under GTK's notebook's
/// scroll buttons (`native_theme::TabLayout::GtkNotebook`, gnome-black-box.md
/// GN-77).
const UNDER_THE_BUTTONS: f32 = 1.0;

/// When a left press held on a scroll button of GTK's notebook steps again
/// (`native_theme::TabInteraction::GtkNotebook`, gnome-black-box.md GN-81b):
/// about 500 ms after the press, then about every 250 ms (read under load,
/// the shortest intervals 500.4 and 249.8 ms).
const NOTEBOOK_REPEAT: [Duration; 2] = [Duration::from_millis(500), Duration::from_millis(250)];

/// GTK's notebook's overflow (`native_theme::TabLayout::GtkNotebook`): one
/// scroll button at each end of the bar, the bar's full height, the one at
/// the leading end scrolling back, the one at the trailing end forward,
/// each arrow pointing to its own end.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ScrollButtons {
    /// Each button's width, `tab.scroll_button(NONE).min_size[0]`.
    pub(crate) width: f32,
    /// In each state of [`SCROLL_STATES`]: `tab.scroll_button`, and
    /// `tab.scroll_arrow`'s paint and its size where stated.
    pub(crate) states: Vec<(Look, MarkPaint, Option<f32>)>,
    /// How a button goes from one state's look to the next's; `None` at once.
    moves: Option<PartMoves>,
}

impl ScrollButtons {
    /// A button's look in `state`, one of [`SCROLL_STATES`].
    fn look(&self, state: WidgetState) -> Option<&Look> {
        let at = SCROLL_STATES.iter().position(|one| *one == state)?;
        self.states.get(at).map(|(look, ..)| look)
    }
}

impl TabBarLook {
    /// What a tab draws in `state`, made of the flags of [`tab_states`].
    fn tab_in(&self, state: WidgetState) -> Option<&TabLook> {
        let at = |table: [WidgetState; 3]| {
            (table.iter().rposition(|flags| state.contains(*flags))).unwrap_or_default()
        };
        let selected = state.contains(WidgetState::SELECTED);
        self.tabs.get(index_of(selected, at(POINTER), at(FOCUS))?)
    }

    /// The indicator line of a tab in `state` on its way there by `fade`,
    /// one that goes as thick as it was; the state's own where it is there.
    fn line_in(&self, fade: &PartFade, state: WidgetState) -> Option<IndicatorLook> {
        let line = |state| self.tab_in(state).and_then(|tab| tab.indicator);
        let filled = |state| {
            let fill = line(state).map(|line| Background::Color(line.color));
            Look::of_style(
                fill,
                Border::default(),
                Arc::from([]),
                crate::LineAlign::Inside,
            )
        };
        match fade.look(self.line_moves.as_ref(), state, filled) {
            Some(way) => {
                let shape = line(state)
                    .or_else(|| line(state | WidgetState::SELECTED))
                    .or_else(|| line(WidgetState::HOVER))?;
                Some(IndicatorLook {
                    color: way.fill()?,
                    ..shape
                })
            }
            None => line(state),
        }
    }

    /// The width of a tab whose label is `label` wide: the label, rounded
    /// up to a whole pixel where `whole_pixels`, inside the padding, at
    /// least the least width where stated.
    fn tab_width(&self, label: f32) -> f32 {
        let label = if self.whole_pixels {
            label.ceil()
        } else {
            label
        };
        let width = label + self.padding.x();
        match self.min {
            [Some(min), _] => width.max(min),
            [None, _] => width,
        }
    }

    /// The width of a strip of tabs `widths` wide: the tabs, the gap
    /// between neighbours, and the flares' room at both ends.
    fn strip_width(&self, widths: &[f32]) -> f32 {
        let gaps = self.gap * widths.len().saturating_sub(1) as f32;
        self.room + widths.iter().sum::<f32>() + gaps + self.room
    }

    /// The bar's inset at its leading end and at its trailing end, by the
    /// context's direction.
    fn ends(&self) -> (f32, f32) {
        if self.rtl {
            (self.inset.right, self.inset.left)
        } else {
            (self.inset.left, self.inset.right)
        }
    }

    /// The bar's line at its leading end and at its trailing end, by the
    /// context's direction: the room an end with a scroll button keeps, the
    /// bar's padding not laid there (`TabLayout::GtkNotebook`, GN-77).
    fn line_ends(&self) -> (f32, f32) {
        let [left, right] = self.side_lines;
        if self.rtl {
            (right, left)
        } else {
            (left, right)
        }
    }
}

/// The [`TabBarLook`] of `r`, every part asked with `DISABLED` too where
/// not `enabled`; a disabled bar, which never holds the focus, shows none.
///
/// Each tab is `tab.tab` and its label `tab.label` in its state
/// ([`Look::of`]), the selected one's corners on its top alone; the bar
/// `tab.bar(NONE)`. A tab's padding is each side `tab.tab(NONE).padding`
/// states plus the width of the selected tab's line on that side, the
/// model's padding counting from the stroke's inner edge (S §2), so every
/// tab keeps that room and a label does not move when its tab is chosen
/// (kde-breeze: 7 and the line 1 at the sides, the label 8 in, as K252
/// measured); iced's button padding on a side it leaves unstated; its least
/// size `tab.tab(NONE).min_size`;
/// `tab.item_gap` between tabs, none where unstated; at both ends the room
/// for the flares, `tab.active_outward_corner_radius` where positive and
/// finite. The focus is `tab.tab(SELECTED | FOCUSED)`'s indicator where
/// the theme states one, else the theme's `focus_ring`: an `Underline`
/// under the label, a `Ring` inside the tab.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a part, the indicator, the
/// flares or the focus in a form iced cannot draw, the focus as a fill, or
/// a width of the selected tab's line that is not a length of 0 or more.
pub(crate) fn tab_bar_look(r: &ResolvedTheme, enabled: bool) -> Mapped<TabBarLook> {
    let t = &r.tab;
    let always = asked(enabled);
    // Qt's tab bar alone lights a disabled tab up under the pointer.
    let behaves = t.interaction == Some(native_theme::TabInteraction::QTabBar);
    let shown = |flags: WidgetState| pointed(flags | always, behaves);
    let tab_opacity = |flags| part_opacity(r, always, flags, |state| t.tab(state), "tab.tab(..)");
    let tab_of = |flags: WidgetState, alone: bool| -> Mapped<Look> {
        let opacity = tab_opacity(flags)?;
        let flags = shown(flags);
        let part = if alone {
            aw_lined(t.tab(flags))
        } else {
            t.tab(flags)
        };
        let look = Look::of(&part, "tab.tab(..)", Some(&t.label(flags)))?;
        let look = look.at_opacity(opacity);
        Ok(if flags.contains(WidgetState::SELECTED) {
            let [top_left, top_right, _, _] = look.radii();
            look.with_radii([top_left, top_right, 0.0, 0.0])
        } else {
            look
        })
    };
    let dim = Dim::of(
        r,
        always,
        |state| t.label(state),
        |state| t.scroll_arrow(state),
    );
    let tab = |flags| tab_of(flags, false);
    let tabs_of = |alone: bool| -> Mapped<(Vec<TabLook>, Option<FadedPart>)> {
        let states = tab_states()
            .into_iter()
            .map(|(flags, _)| {
                let base = if flags.contains(WidgetState::SELECTED) {
                    WidgetState::SELECTED
                } else {
                    WidgetState::NONE
                };
                let line = |state| crate::mapping::tab_indicator_look_in(r, state);
                let line_dim = line_opacity(r, always, |state| {
                    Ok(line(base | state)?.map(|line| line.color))
                })?;
                Ok(TabLook {
                    look: tab_of(flags, alone)?,
                    margin: PaintMargin::of(&t.tab(shown(flags))),
                    label: text_color_of(&t.label(shown(flags))),
                    dim: dim.on(r, shown(flags), |state| {
                        [t.bar(state & WidgetState::DISABLED), t.tab(state)]
                    }),
                    indicator: line(shown(flags))?.map(|line| IndicatorLook {
                        color: line.color.scale_alpha(line_dim),
                        ..line
                    }),
                })
            })
            .collect::<Mapped<Vec<_>>>()?;
        let fades = FadedPart::of(
            r,
            &t.tab(WidgetState::NONE),
            ("tab.tab(NONE).fades", MIXED.union(PartStated::FOCUS)),
            &FLAGS,
            |flags| tab_of(flags, alone),
        )?;
        Ok((states, fades))
    };
    let flags = || tab_states().into_iter().map(|(flags, _)| flags);
    let tab_moves = PartMoves::by_transition(r, "tab.tab(NONE).transition", flags(), |state| {
        t.tab(shown(state))
    });
    let line_homes = (
        "tab.indicator(NONE).transition",
        "tab.indicator(NONE).fades",
    );
    let line_moves = PartMoves::of(r, line_homes, flags(), |state| t.indicator(shown(state)));
    let (tabs, fades) = tabs_of(false)?;
    let lines = tab_states().into_iter().map(|(flags, _)| flags);
    let alone_tabs = if lineless(lines, |state| t.tab(state)) {
        Some(tabs_of(true)?)
    } else {
        None
    };
    let flares_dim = tab_opacity(WidgetState::SELECTED)?;
    let flares = crate::tab_flares_look(r, enabled)?.map(|flares| FlareLook {
        fill: flares.fill.scale_alpha(flares_dim),
        outline: flares.outline.scale_alpha(flares_dim),
        ..flares
    });
    let selected = tab(WidgetState::SELECTED)?;
    let [_, _, foot, _] = selected.line_sides();
    let room = t
        .active_outward_corner_radius
        .filter(|radius| radius.is_finite() && *radius > 0.0)
        .unwrap_or_default();
    let focused = t.tab(WidgetState::SELECTED | WidgetState::FOCUSED);
    let focus = match part_focus(r, &focused, RingHomes::TAB).filter(|_| enabled) {
        None => TabFocus::None,
        Some((f, homes)) => match f.kind {
            FocusKind::Underline => crate::mapping::underline_look(r, f, &homes)?
                .map_or(TabFocus::None, TabFocus::Underline),
            FocusKind::Ring => {
                let ring = |flags: WidgetState| -> Mapped<Option<RingLook>> {
                    Ok(
                        part_ring_look(r, &t.tab(flags), RingHomes::TAB, 0.0)?.map(|ring| {
                            RingLook {
                                offset: -ring.width,
                                offset_sides: None,
                                corners: None,
                                ..ring
                            }
                        }),
                    )
                };
                TabFocus::Ring(
                    ring(WidgetState::SELECTED | WidgetState::FOCUSED)?,
                    ring(
                        WidgetState::SELECTED | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
                    )?,
                )
            }
            _ => return Err(Unmapped(homes.kind)),
        },
    };
    let gtk_notebook = t.interaction == Some(native_theme::TabInteraction::GtkNotebook);
    // GTK's notebook shows no ring for the focus a press on a scroll button
    // gives it (GN-81a): only a focus a key gave shows.
    let focus = match focus {
        TabFocus::Ring(_, key) if gtk_notebook => TabFocus::Ring(None, key),
        TabFocus::Underline(line) if gtk_notebook => TabFocus::Underline(UnderlineLook {
            keyboard_only: true,
            ..line
        }),
        focus => focus,
    };
    let bar = t.bar(always);
    let padding = crate::padding_with(&bar, 0.0, Padding::ZERO);
    let [top, right, bottom, left] = stroke_sides(&bar, "tab.bar(NONE).stroke.width")?;
    let notebook_layout = t.layout == Some(native_theme::TabLayout::GtkNotebook);
    // GTK's notebook lays its tabs over its line's row (GN-46).
    let bottom = if notebook_layout { 0.0 } else { bottom };
    let inset = Padding {
        top: padding.top + top,
        right: padding.right + right,
        bottom: padding.bottom + bottom,
        left: padding.left + left,
    };
    let as_high_as_tabs = t.layout == Some(native_theme::TabLayout::QTabBar);
    let (alone_inset, line_in) = if as_high_as_tabs {
        (Padding::ZERO, [padding.left, padding.right])
    } else {
        (inset, [0.0; 2])
    };
    let notebook = match t.scroll_button(always).min_size[0] {
        Some(width) if notebook_layout && width.is_finite() && width > 0.0 => {
            let states = SCROLL_STATES
                .iter()
                .map(|flags| {
                    let home = "tab.scroll_button(..)";
                    let button = |state| t.scroll_button(state);
                    let button_dim = part_opacity(r, always, *flags, button, home)?;
                    let flags = shown(*flags);
                    let arrow = t.scroll_arrow(flags);
                    Ok((
                        Look::of(&button(flags), home, None)?.at_opacity(button_dim),
                        dim.icon(MarkPaint::of(&arrow), None),
                        arrow
                            .stated
                            .contains(IconStated::SIZE)
                            .then_some(arrow.size),
                    ))
                })
                .collect::<Mapped<Vec<_>>>()?;
            let homes = (
                "tab.scroll_button(NONE).transition",
                "tab.scroll_button(NONE).fades",
            );
            let moves = PartMoves::of(r, homes, SCROLL_STATES, |state| {
                t.scroll_button(shown(state))
            });
            Some(ScrollButtons {
                width,
                states,
                moves,
            })
        }
        _ => None,
    };
    let bar_home = if enabled {
        "tab.bar(NONE)"
    } else {
        "tab.bar(DISABLED)"
    };
    let bar_dim = part_opacity(r, always, WidgetState::NONE, |state| t.bar(state), bar_home)?;
    Ok(TabBarLook {
        bar: Look::of(&bar, bar_home, None)?.at_opacity(bar_dim),
        inset,
        alone_inset,
        line_in,
        as_high_as_tabs,
        tabs,
        fades,
        tab_moves,
        line_moves,
        alone_tabs,
        padding: crate::padding_with_sides(
            &t.tab(WidgetState::NONE),
            stroke_sides(
                &t.tab(WidgetState::SELECTED),
                "tab.tab(SELECTED).stroke.width",
            )?,
            button::DEFAULT_PADDING,
        ),
        min: t.tab(WidgetState::NONE).min_size,
        gap: t.item_gap.unwrap_or_default(),
        separators: Separators::of(r, always, behaves)?,
        room,
        flares,
        open: selected.line_width() > 0.0 && foot == 0.0,
        focus,
        rtl: r.context.direction == Direction::Rtl,
        whole_pixels: super::drop_down::bounding::whole_pixels(r),
        qt_metrics: super::drop_down::bounding::qt_metrics(r),
        qt_keys: matches!(
            r.tab.interaction,
            Some(native_theme::TabInteraction::QTabBar)
        ),
        gtk_notebook,
        side_lines: [left, right],
        notebook,
    })
}

/// The width of `part`'s stroke on each side, top, right, bottom, left, as
/// the theme states it, a side's band whether drawn or not; none where it
/// states no stroke.
///
/// # Errors
///
/// [`crate::Unmapped`] at `home` where a side's width is not a length of 0
/// or more.
pub(super) fn stroke_sides(part: &PartStyle, home: &'static str) -> Mapped<[f32; 4]> {
    let widths = match &part.stroke {
        _ if !part.stated.contains(PartStated::STROKE) => [0.0; 4],
        Stroke::None => [0.0; 4],
        Stroke::Uniform { width, .. } => [*width; 4],
        Stroke::Complex(sides) => [
            sides.top.width,
            sides.right.width,
            sides.bottom.width,
            sides.left.width,
        ],
    };
    if widths
        .iter()
        .all(|width| width.is_finite() && *width >= 0.0)
    {
        Ok(widths)
    } else {
        Err(Unmapped(home))
    }
}

/// The left edges of tabs `widths` wide, laid `gap` apart after `room`, in
/// the strip's own coordinates.
fn tab_lefts(widths: &[f32], gap: f32, room: f32) -> Vec<f32> {
    widths
        .iter()
        .scan(room, |left, width| {
            let at = *left;
            *left += width + gap;
            Some(at)
        })
        .collect()
}

/// The offset a strip is scrolled to so tab `start` is the first it shows:
/// none for the first tab, which `room` precedes; for another, its left
/// edge less as much of the gap before it as the selected tab's flare
/// needs, no more than the gap, so no part of the tab before it shows.
fn strip_offset(widths: &[f32], gap: f32, room: f32, start: usize) -> f32 {
    if start == 0 {
        return 0.0;
    }
    let before: f32 = widths.iter().take(start).map(|width| width + gap).sum();
    room + before - gap.min(room)
}

/// How wide the strip's view is where `available` is the room for it and
/// it shows tab `start` first ([`strip_offset`]): `None`, all of it, where
/// the whole row fits from its first tab; otherwise as far as the end of
/// the last tab that fits whole, `widths` laid `gap` apart after `room`, and
/// on into the gap after it by no more than `room` (past the last tab,
/// `room` itself), so no part of the next tab shows. A tab that does not
/// fit whole is out of the view, not cut by its edge, but where not even
/// tab `start` fits, the view is all of `available` and shows it cut.
fn whole_tabs_width(
    widths: &[f32],
    gap: f32,
    room: f32,
    available: f32,
    start: usize,
) -> Option<f32> {
    let row = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    if start == 0 && room + row + room <= available {
        return None;
    }
    let offset = strip_offset(widths, gap, room, start);
    let lefts = tab_lefts(widths, gap, room);
    let mut end = offset + if start == 0 { room } else { gap.min(room) };
    for (n, (left, width)) in lefts.iter().zip(widths).enumerate().skip(start) {
        let right = left + width;
        if right - offset > available {
            if n == start {
                // Not even the first tab shown fits: it is shown cut.
                return Some(available);
            }
            break;
        }
        let tail = if Some(n) == widths.len().checked_sub(1) {
            room
        } else {
            gap.min(room)
        };
        end = (right + tail).min(offset + available);
    }
    Some(end - offset)
}

/// The widths GTK's notebook lays tabs `widths` wide at between its scroll
/// buttons (`native_theme::TabLayout::GtkNotebook`, gnome-black-box.md
/// GN-77): from tab `start`, as many whole tabs as fit in `strip`, `gap`
/// apart, at least that one, each widened by an equal share in whole pixels
/// of the room they leave, the pixels left over going one each to the last
/// of them and what is less than a pixel to the last one (GN-77's dumps:
/// four tabs each widened by 6, and four by 1, 2, 2 and 2); every other tab
/// at its own width.
fn notebook_widths(widths: &[f32], gap: f32, strip: f32, start: usize) -> Vec<f32> {
    let mut laid = widths.to_vec();
    let mut used = 0.0_f32;
    let mut shown = 0_usize;
    for width in widths.iter().skip(start) {
        let next = if shown == 0 {
            *width
        } else {
            used + gap + width
        };
        if shown > 0 && next > strip {
            break;
        }
        used = next;
        shown = shown.saturating_add(1);
    }
    if shown == 0 {
        return laid;
    }
    let count = shown as f32;
    let left = (strip - used).max(0.0);
    let each = (left / count).floor();
    let over = left - each * count;
    let whole = (over.floor() as usize).min(shown);
    let fraction = over - whole as f32;
    for (k, width) in laid.iter_mut().skip(start).take(shown).enumerate() {
        *width += each;
        if k >= shown.saturating_sub(whole) {
            *width += 1.0;
        }
        if k.checked_add(1) == Some(shown) {
            *width += fraction;
        }
    }
    laid
}

/// The last first tab the strip can show whole in `available`: the first
/// tab from which every tab to the row's end fits (each `widths` wide,
/// `gap` apart after `room`, `room` after the last), the first tab itself
/// where the whole row fits, and the last tab where none but it does.
fn last_start(widths: &[f32], gap: f32, room: f32, available: f32) -> usize {
    let lefts = tab_lefts(widths, gap, room);
    let end = match (lefts.last(), widths.last()) {
        (Some(left), Some(width)) => left + width + room,
        _ => return 0,
    };
    (0..widths.len())
        .find(|&first| end - strip_offset(widths, gap, room, first) <= available)
        .unwrap_or(widths.len().saturating_sub(1))
}

/// The first tab the strip shows whole so its tab `open` shows too, from
/// the first tab shown now, `start`, clamped to the row's range
/// ([`last_start`]), so a strip that grows moves back and shows every tab
/// that fits: `start` where `open` fits after it in `available`, `open`
/// where it lies before it, and otherwise the nearest after `start` from
/// which `open` fits, moving as little as the open tab needs.
fn reveal_start(
    widths: &[f32],
    gap: f32,
    room: f32,
    available: f32,
    open: usize,
    start: usize,
) -> usize {
    let lefts = tab_lefts(widths, gap, room);
    let right = match (lefts.get(open), widths.get(open)) {
        (Some(left), Some(width)) => left + width,
        _ => return 0,
    };
    let mut first = start
        .min(open)
        .min(last_start(widths, gap, room, available));
    while first < open && right - strip_offset(widths, gap, room, first) > available {
        first = first.saturating_add(1);
    }
    first
}

/// The platform's tab bar: `labels` side by side on the bar, the one at
/// `selected` open (none where it is past the last), and an optional
/// trailing element at the bar's far end.
///
/// Each tab is `tab.tab` in its state, selected, hovered and pressed
/// together, so the theme's rules decide (a selected tab under the pointer
/// keeps the selected look where its rules say so), its label in
/// `tab.label`'s colour; a tab in any state carries the indicator line
/// where `tab.indicator` states a fill for its state (along
/// `tab.indicator_side`, along the top the tab's rounded outline cut off at
/// the line's thickness; adwaita's hovered and pressed unselected tab too,
/// GN-78); the selected tab is rounded on its top corners alone, has no line at a
/// bottom the theme states none for ([`Self::page_line`]), and curves out
/// into the bar at both feet where it states
/// `tab.active_outward_corner_radius`, the strip keeping that room free at
/// both ends. A tab, its indicator and a scroll button go from one state's
/// look to the next's each by the fades its part states, else by its
/// transition; a label is in the next one's colour at once, and so are the
/// flares. A tab is at least `tab.tab(NONE).min_size`, every tab as high
/// as the highest, `tab.item_gap` apart. The tabs and the trailing element
/// stand inside `tab.bar(NONE)`'s line and padding, and the bar's bottom
/// line is open under a selected tab open to its page (kde-breeze: the
/// line under the tabs, 1 in from the bar's leading end, K813, K814; a bar
/// standing alone, [`TabBar::alone`], lays neither). From right to left (the theme's
/// context) the first tab stands right-most and the trailing element at the
/// left end.
///
/// More tabs than fit scroll sideways with no bar of their own: the strip
/// shows whole tabs alone, keeps the selected one in view when it or the
/// room changes, and scrolls a tab at a time under a touchpad's sideways
/// stroke. Choosing a tab moves nothing (K57).
///
/// Where the theme states `tab.layout` `GtkNotebook` (adwaita), the bar
/// lays its tabs as GTK's notebook: tabs that do not fit are not elided
/// and no menu button is shown; where the theme states a scroll button's
/// width (`tab.scroll_button(NONE).min_size[0]`), one scroll button stands at each end, the bar's full height, in
/// `tab.scroll_button` at rest, hovered, pressed, and disabled at the end
/// the strip has reached, its arrow the icon [`TabBar::scroll_arrows`]
/// gives, pointing to its own end in both directions, in
/// `tab.scroll_arrow`'s colour, opacity and size where stated (none where
/// no icon is given); between them only whole tabs show, as many as fit from
/// the first shown, widened to share the room left, the first and the last
/// running 1 under the buttons, the bar's padding not laid at an end with a
/// button (GN-77). Not measured: a hover on a disabled button. Unless the
/// theme states the interaction below, a press on a disabled button is
/// left to what lies round the bar.
///
/// Where the theme states `tab.interaction` `GtkNotebook` (adwaita), the
/// bar answers as GTK's notebook (gnome-black-box.md GN-81): a left press
/// on a scroll button chooses the next tab (the button at the trailing end)
/// or the previous one at the press, never going round, the button at the
/// first or the last tab disabled; held, it chooses one more 500 ms after
/// the press and then one every 250 ms until that end, and the release
/// stops it, also one another widget in the window's tree takes (iced hands
/// the bar no event an open overlay takes, so a release over a popup does
/// not stop it). The window losing the focus, and the scroll buttons going
/// (the tabs fitting again), end the hold too. Every press on a scroll
/// button, a disabled one too, gives the bar the focus, with no ring for
/// it; a middle press does nothing else, a right press chooses the first
/// tab (the leading button) or the last one. With the focus Left and Right
/// choose the previous and the next tab, swapped from right to left, and
/// Ctrl+Page Up and Ctrl+Page Down the previous and the next, each going
/// round at the ends; Home chooses the first tab and End the last. The
/// wheel chooses no tab. The strip moves only where the chosen tab is not
/// shown, by whole tabs, as far as puts it at the end it came in from, in
/// one frame. A held button goes on repeating while the pointer is off
/// it, in its pressed look, and a release off it steps no tab (GN-82). Not
/// measured, and so as without the interaction: a press on a tab and a
/// touchpad's scrolling.
///
/// The wheel over the strip chooses tabs (kde-more.md K937): each whole
/// line, either way, chooses the tab before the
/// selected one where it turns up or left and the one after it where it
/// turns down or right, stopping at the ends, not swapped from right to
/// left; a wheel turned up or down is kept by the bar even at an end, one
/// turned sideways passes on where it chose nothing (these two as read of
/// KDE's tab bar, not measured: the `(KDE K243)` entry). A touchpad's pixels
/// scroll the strip where they run sideways and it can move that way
/// (swapped from right to left), and pass on otherwise.
///
/// A press on a tab chooses it at the press (kde-more.md K976). The bar is
/// one Tab stop, which a press does not give
/// (`QTabBar` takes the focus by Tab alone, K168); while it holds the focus
/// Left and Right choose the neighbour of the selected tab, on every press,
/// repeats too (kde-more.md K975), stopping at the ends, swapped from right
/// to left, and no other key is taken (K231). The
/// focus shows on the selected tab as `tab.tab(SELECTED | FOCUSED)`'s
/// indicator says, else the theme's `focus_ring`: an `Underline` as a line
/// under the label (its box the label's bounds, each edge moved outward to
/// a whole pixel; the line `stroke.width` thick, its centre line `offset`
/// below the box, reaching half its width beyond the box's sides, its
/// edges on whole device pixels and clipped to the bar), a `Ring`
/// inside the tab, its stated offset and corners not drawn. Tabs do not
/// close: the close button a theme states (`tab.close_button`,
/// `tab.close_icon`) is not drawn; nor is a label elided, each tab
/// being as wide as its label asks, so the line spans the label drawn
/// whole, as KDE's spans the whole label's text box (kde-more.md K341).
///
/// The labels are the caller's elements: a text takes the tab's label
/// colour where it states none of its own.
pub struct TabBar<'a, Message, Renderer> {
    labels: Vec<Element<'a, Message, Theme, Renderer>>,
    /// The letter each tab's label marks ([`TabBar::mnemonic`]).
    keys: Vec<Option<char>>,
    trailing: Option<Element<'a, Message, Theme, Renderer>>,
    selected: usize,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    width: Length,
    /// How thick the page's line under the bar is; 0 for none.
    page_line: f32,
    id: Option<widget::Id>,
    /// The look while `enabled` and the one while not.
    looks: [Arc<TabBarLook>; 2],
    enabled: bool,
    /// The scroll buttons' arrows, the one pointing left and the one
    /// pointing right ([`TabBar::scroll_arrows`]).
    arrows: [Option<Icon>; 2],
}

impl<'a, Message, Renderer> TabBar<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// The tab bar of the theme `r` showing `labels`, each a
    /// [`super::TextLine`] or any element, the one at `selected` open;
    /// `on_select` makes the message that chooses a tab.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the bar, a tab, the
    /// indicator, the flares or the focus in a form iced cannot draw.
    pub fn new(
        r: &ResolvedTheme,
        labels: Vec<Element<'a, Message, Theme, Renderer>>,
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self> {
        Ok(Self {
            labels,
            keys: Vec::new(),
            trailing: None,
            selected,
            on_select: Box::new(on_select),
            width: Length::Fill,
            page_line: 0.0,
            id: None,
            looks: [
                Arc::new(tab_bar_look(r, true)?),
                Arc::new(tab_bar_look(r, false)?),
            ],
            enabled: true,
            arrows: [None, None],
        })
    }

    /// The arrows of GTK's notebook's scroll buttons, where the theme lays
    /// them (`tab.layout` `GtkNotebook`): `left`, an icon pointing left, on
    /// the button at the left end and `right` on the one at the right end,
    /// in both directions of reading, so that each points to its own end;
    /// the chosen icon set's `IconRole::ChevronStart` and
    /// `IconRole::ChevronEnd` (GTK's `pan-start-symbolic` and
    /// `pan-end-symbolic`, GN-77), as a page menu's caret is its
    /// `IconRole::NavDown`. Each is drawn
    /// `tab.scroll_arrow`'s size square where stated, else at its own size,
    /// in the arrow's paint for the button's state as a [`Icon`] on a
    /// [`super::Button`] is in the button's. A button whose icon is `None`,
    /// and every button where this is unset, draws no arrow.
    #[must_use]
    pub fn scroll_arrows(mut self, left: Option<Icon>, right: Option<Icon>) -> Self {
        self.arrows = [left, right];
        self
    }

    /// Whether the bar takes the pointer and the keys. A disabled one is
    /// drawn with `DISABLED` in every part's query, the bar, its tabs, their
    /// labels and the indicator, chooses nothing and is no Tab stop, and
    /// lights up under the pointer only where `tab.interaction` is
    /// `QTabBar`; its trailing element is the caller's to disable.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// An element at the bar's far end, after the strip: the right end,
    /// the left one from right to left. It is laid out first, in the bar's
    /// whole room: one whose width is `Fill` leaves the tabs none. It stands
    /// centred on the tabs' height; one higher than they are makes the bar
    /// as high, but under `tab.layout` `QTabBar` (kde-breeze), where the
    /// bar stays as high as its tabs and its line (K249) and the element
    /// reaches out of it above and below.
    #[must_use]
    pub fn trailing(mut self, trailing: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// The bar's width; `Fill` where unset, as `iced_aw`'s `TabBar`.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The bar stands on the page's line, one `width` thick that the
    /// application draws right under it, as a separator along the page's
    /// top: where the theme's selected tab has a line and none at its
    /// bottom, the tab is open to its page, its fill and its side lines
    /// going on over the page's line. Elsewhere, and where unset, the line
    /// stays whole.
    #[must_use]
    pub fn page_line(mut self, width: f32) -> Self {
        self.page_line = width;
        self
    }

    /// Stands alone, with no pages under it, where it stands over its pages
    /// without this, as a `QTabWidget` holds its bar. Under `tab.layout`
    /// `QTabBar` (kde-breeze) the bar is then as high as its tabs and its
    /// first tab stands at its leading edge, the bar's padding not laid;
    /// its line, drawn before the tabs, lies on their last row, where the
    /// tabs' fills cover it and it shows beside them (kde-more.md K249,
    /// K814; `native_theme::TabLayout::QTabBar`). Not drawn as stated: the
    /// line is as thick as the bar's stroke states, not one device pixel
    /// at every scale. Under `tab.layout` `GtkNotebook` and under no stated
    /// layout the bar is laid out no other way. Where the theme states no
    /// stroke for its tabs (the macos presets, ios-13) each is outlined 1 px
    /// in grey, as `iced_aw`'s own `TabBar` outlines them. A [`TabBar::page_line`] set beside it
    /// stays as set: the application's line under the bar, which the open
    /// tab runs on over; a bar with no pages under it sets none.
    #[must_use]
    pub fn alone(mut self) -> Self {
        self.looks = self.looks.map(|look| {
            let mut alone = TabBarLook {
                inset: look.alone_inset,
                line_in: [0.0; 2],
                ..(*look).clone()
            };
            if let Some((tabs, fades)) = alone.alone_tabs.take() {
                alone.tabs = tabs;
                alone.fades = fades;
            }
            Arc::new(alone)
        });
        self
    }

    /// The bar's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The width a bar of the theme `r` with no trailing element takes at
    /// `width(Length::Shrink)`, its labels `labels` wide as iced lays them
    /// out: for a layout that must know it before the bar is laid out.
    ///
    /// # Errors
    ///
    /// As [`TabBar::new`].
    pub fn shrink_width(r: &ResolvedTheme, labels: impl IntoIterator<Item = f32>) -> Mapped<f32> {
        let look = tab_bar_look(r, true)?;
        let widths: Vec<f32> = labels.into_iter().map(|w| look.tab_width(w)).collect();
        Ok(look.strip_width(&widths) + look.inset.x())
    }

    /// [`TabBar::shrink_width`] of a bar standing alone ([`TabBar::alone`]).
    ///
    /// # Errors
    ///
    /// As [`TabBar::new`].
    pub fn alone_shrink_width(
        r: &ResolvedTheme,
        labels: impl IntoIterator<Item = f32>,
    ) -> Mapped<f32> {
        let look = tab_bar_look(r, true)?;
        let widths: Vec<f32> = labels.into_iter().map(|w| look.tab_width(w)).collect();
        Ok(look.strip_width(&widths) + look.alone_inset.x())
    }
}

impl<'a, Message, Renderer> TabBar<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::text::Renderer<Font = iced_core::Font> + 'a,
{
    /// [`TabBar::new`] whose tabs' titles are read as Qt reads a tab's
    /// title with mnemonics ([`super::MnemonicLine`]). Under a
    /// [`super::window_scale`] Alt and a tab's letter choose the tab, the
    /// focus staying where it was; the current tab's takes the key and
    /// nothing changes; tabs sharing a letter with other controls are chosen
    /// on their turn (`native_theme::fonts::MnemonicEffect::ShowTab` and
    /// `Nothing`, K624, K649, K678). A disabled bar's tabs take no letter.
    ///
    /// # Errors
    ///
    /// As [`TabBar::new`].
    pub fn mnemonic(
        r: &ResolvedTheme,
        labels: Vec<MnemonicLine>,
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self> {
        let keys = labels.iter().map(MnemonicLine::key).collect();
        let labels = labels.into_iter().map(Element::from).collect();
        Ok(Self {
            keys,
            ..Self::new(r, labels, selected, on_select)?
        })
    }
}

/// The bar's own state: its focus, the tab the pointer holds pressed, the
/// first tab the strip shows, the last it can show first, and the
/// selection, room and tab widths it was last revealed for, the pixels a touchpad has
/// moved the strip by since the last tab it scrolled, the wheel's lines
/// since the last step it took, the strip's view in the bar's coordinates,
/// what was shown at the last redraw, each tab's fades, the labels'
/// natural widths, and the tab the window's mnemonics marked for the key
/// press being handled, with its effect (`super::mnemonic::dispatch`); GTK's
/// notebook's scroll buttons where laid, the one back and the one forward,
/// in the bar's coordinates, which of them the pointer holds pressed
/// (`true` the one forward), and when that held button steps again under
/// `tab.interaction` `GtkNotebook`.
struct State {
    focus: Focus,
    pressed: Option<usize>,
    start: usize,
    last_start: usize,
    revealed: Option<(usize, f32, Vec<f32>)>,
    wheel: f32,
    lines: Vector,
    view: Rectangle,
    shown: Option<Shown>,
    fades: Vec<Fades>,
    /// Each tab's way by its transition and its indicator's.
    ways: Vec<[PartFade; 2]>,
    /// The way of the scroll button back and of the one forward.
    button_ways: [PartFade; 2],
    natural: NaturalWidths,
    mnemonic: Option<(usize, MnemonicEffect)>,
    buttons: Option<[Rectangle; 2]>,
    scrolling: Option<bool>,
    due: Option<Instant>,
}

/// What a redraw showed: the tab hovered, the tab pressed, the focus, the
/// scroll button hovered and the one pressed (`true` the one forward).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    hovered: Option<usize>,
    pressed: Option<usize>,
    focus: Focus,
    button: Option<bool>,
    scrolling: Option<bool>,
}

impl<Message, Renderer> TabBar<'_, Message, Renderer> {
    /// The look the bar is drawn in.
    fn look(&self) -> &Arc<TabBarLook> {
        let [enabled, disabled] = &self.looks;
        if self.enabled { enabled } else { disabled }
    }

    /// The strip's view in window coordinates.
    fn view(state: &State, layout: Layout<'_>) -> Rectangle {
        let bounds = layout.bounds();
        Rectangle::new(
            Point::new(state.view.x + bounds.x, state.view.y + bounds.y),
            state.view.size(),
        )
    }

    /// Where tab `i`, laid on `bounds`, is drawn: a neighbour right beside
    /// the tab `selected` that is open to its page runs on under its round
    /// corner, as Breeze's do (measured, kde-more.md K249's pictures: the
    /// neighbour's fill shows outside the corner).
    fn under_the_selected(
        &self,
        bounds: Rectangle,
        i: usize,
        selected: Option<Rectangle>,
    ) -> Rectangle {
        let look = self.look();
        let beside = i.abs_diff(self.selected) == 1 && look.open && look.gap <= 0.0;
        let rounded = index_of(true, 0, 0)
            .and_then(|at| look.tabs.get(at))
            .map(|tab| tab.look.radii());
        let (Some(open), Some([left, right, ..])) = (selected.filter(|_| beside), rounded) else {
            return bounds;
        };
        let (before, after) = if open.x > bounds.x {
            (0.0, left)
        } else {
            (right, 0.0)
        };
        Rectangle {
            x: bounds.x - before,
            width: bounds.width + before + after,
            ..bounds
        }
    }

    /// GTK's notebook's scroll buttons in window coordinates, the one back
    /// and the one forward, where laid.
    fn buttons(state: &State, layout: Layout<'_>) -> Option<[Rectangle; 2]> {
        let bounds = layout.bounds();
        state.buttons.map(|buttons| {
            buttons.map(|button| {
                Rectangle::new(
                    Point::new(button.x + bounds.x, button.y + bounds.y),
                    button.size(),
                )
            })
        })
    }

    /// The scroll button under `cursor`, `true` the one forward.
    fn button_at(state: &State, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<bool> {
        let [back, forward] = Self::buttons(state, layout)?;
        if cursor.is_over(back) {
            Some(false)
        } else if cursor.is_over(forward) {
            Some(true)
        } else {
            None
        }
    }

    /// Whether the scroll button `forward` (else the one back) is disabled:
    /// under `tab.interaction` `GtkNotebook` where it chooses no tab, at the
    /// first or the last tab (GN-81a, GN-81b); else where it stands at the
    /// end the strip has reached (GN-77).
    fn at_the_end(&self, state: &State, forward: bool) -> bool {
        if self.look().gtk_notebook {
            self.stepped(forward).is_none()
        } else if forward {
            state.start >= state.last_start
        } else {
            state.start == 0
        }
    }

    /// The tab a left press on GTK's notebook's scroll button `forward`
    /// (else the one back) chooses: the next or the previous one, never
    /// going round (GN-81a); `None` at that end, and where no tab is open.
    fn stepped(&self, forward: bool) -> Option<usize> {
        let count = self.labels.len();
        let current = (self.selected < count).then_some(self.selected)?;
        let next = if forward {
            current.checked_add(1)?
        } else {
            current.checked_sub(1)?
        };
        (next < count).then_some(next)
    }

    /// The tab `key` with `modifiers` chooses in GTK's notebook that holds
    /// the focus (GN-81e): Left and Right the previous and the next,
    /// swapped from right to left, Ctrl+Page Up and Ctrl+Page Down the
    /// previous and the next in the tabs' order, each going round at the
    /// ends; Home the first tab and End the last. `None` for every other
    /// key, and where the bar has no tab.
    fn notebook_key(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<usize> {
        use keyboard::key::Named;
        let keyboard::Key::Named(named) = key else {
            return None;
        };
        let last = self.labels.len().checked_sub(1)?;
        let plain = modifiers.is_empty();
        let ctrl = modifiers == keyboard::Modifiers::CTRL;
        let rtl = self.look().rtl;
        let forward = match named {
            Named::ArrowRight if plain => !rtl,
            Named::ArrowLeft if plain => rtl,
            Named::PageDown if ctrl => true,
            Named::PageUp if ctrl => false,
            Named::Home if plain => return Some(0),
            Named::End if plain => return Some(last),
            _ => return None,
        };
        let current = (self.selected <= last).then_some(self.selected);
        Some(match (current, forward) {
            (Some(i), true) if i < last => i.saturating_add(1),
            (_, true) => 0,
            (Some(i), false) => i.checked_sub(1).unwrap_or(last),
            (None, false) => last,
        })
    }

    /// The tab under `cursor` that the strip shows, none under a scroll
    /// button, which lies over the tabs that run under it.
    fn tab_at(&self, state: &State, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        if !cursor.is_over(Self::view(state, layout))
            || Self::button_at(state, layout, cursor).is_some()
        {
            return None;
        }
        layout
            .children()
            .take(self.labels.len())
            .position(|tab| cursor.is_over(tab.bounds()))
    }

    /// The tab next to the selected one in the direction of `key`, Left
    /// or Right, swapped from right to left; `None` at an end.
    fn neighbour(&self, key: keyboard::key::Named) -> Option<usize> {
        use keyboard::key::Named;
        let forward = match key {
            Named::ArrowRight => !self.look().rtl,
            Named::ArrowLeft => self.look().rtl,
            _ => return None,
        };
        let next = if forward {
            self.selected.checked_add(1)?
        } else {
            self.selected.checked_sub(1)?
        };
        (next < self.labels.len()).then_some(next)
    }

    /// What shows the focus on the selected tab where the strip's `view`
    /// shows it, the pointer over tab `hovered`: the underline under its
    /// label, or the ring inside it, by the tab's fades; nothing while the
    /// bar lacks the focus.
    fn focus_quads(
        &self,
        state: &State,
        layout: Layout<'_>,
        view: Rectangle,
        hovered: Option<usize>,
    ) -> Vec<(Quad, Background)> {
        let Some(tab) = layout
            .children()
            .nth(self.selected)
            .filter(|tab| view.contains(tab.bounds().center()))
        else {
            return Vec::new();
        };
        let runs = self.look().fades.as_ref().map(|part| &part.runs);
        let settled = Fades::default();
        let fades = state.fades.get(self.selected).unwrap_or(&settled);
        let flags = self.tab_state(state, self.selected, hovered);
        let focus = state.focus;
        match self.look().focus {
            TabFocus::None => Vec::new(),
            TabFocus::Underline(line) => {
                let Some(label) = tab.children().next().map(|label| label.bounds()) else {
                    return Vec::new();
                };
                let shown = |flags| focus.shown_as(flags).underlined([Some(line); 2]);
                faded_focus(runs, fades, flags, shown)
                    .and_then(|(line, weight)| {
                        line.quad(text_box(label), layout.bounds(), crate::scale::current())
                            .map(|quad| weighted(quad, weight))
                    })
                    .into_iter()
                    .collect()
            }
            TabFocus::Ring(pointer, key) => {
                let Some(radii) = self
                    .tab_look(state, self.selected, hovered)
                    .map(|tab| tab.look.radii())
                else {
                    return Vec::new();
                };
                let rounded = |ring: Option<RingLook>| {
                    ring.map(|ring| {
                        let grown = |r: f32| (r + ring.offset).max(0.0);
                        let [top_left, top_right, bottom_right, bottom_left] = radii.map(grown);
                        RingLook {
                            corners: Some(iced_core::border::Radius {
                                top_left,
                                top_right,
                                bottom_right,
                                bottom_left,
                            }),
                            ..ring
                        }
                    })
                };
                let bounds = tab.bounds();
                let (pointer, key) = (rounded(pointer), rounded(key));
                faded_focus(runs, fades, flags, |flags| {
                    focus.shown_as(flags).shown(pointer, key)
                })
                .map(|(ring, weight)| {
                    [ring.quad(bounds), ring.inner_quad(bounds)]
                        .into_iter()
                        .flatten()
                        .map(|quad| weighted(quad, weight))
                        .collect()
                })
                .unwrap_or_default()
            }
        }
    }

    /// The look of tab `i` in `state`, with the pointer over tab `hovered`.
    fn tab_look(&self, state: &State, i: usize, hovered: Option<usize>) -> Option<&TabLook> {
        let (pointer, focus) = self.tab_indices(state, i, hovered);
        self.look()
            .tabs
            .get(index_of(i == self.selected, pointer, focus)?)
    }

    /// The state, one of [`SCROLL_STATES`], of the scroll button `ahead`
    /// (else the one back) with the pointer over the button `over`.
    fn button_state(&self, state: &State, ahead: bool, over: Option<bool>) -> WidgetState {
        let [rest, hovered, pressed, off] = SCROLL_STATES;
        if !self.enabled || self.at_the_end(state, ahead) {
            off
        } else if state.scrolling == Some(ahead)
            && (over == Some(ahead) || self.look().gtk_notebook)
        {
            // GTK's notebook keeps a held button's pressed look while the
            // pointer is off it (GN-82b).
            pressed
        } else if over == Some(ahead) && state.scrolling.is_none() {
            hovered
        } else {
            rest
        }
    }

    /// The frame at `now` of the tabs, their indicators and the scroll
    /// buttons by their transitions, the pointer over tab `hovered` or the
    /// scroll button `over`: whether one of them still changes after it.
    fn frame_ways(
        &self,
        state: &mut State,
        hovered: Option<usize>,
        over: Option<bool>,
        now: Instant,
    ) -> bool {
        let look = self.look();
        let mut runs = false;
        let moves = [look.tab_moves.as_ref(), look.line_moves.as_ref()];
        if moves.iter().any(Option::is_some) {
            let mut ways = std::mem::take(&mut state.ways);
            ways.resize_with(self.labels.len(), Default::default);
            for (i, ways) in ways.iter_mut().enumerate() {
                let flags = self.tab_state(state, i, hovered);
                for (way, moves) in ways.iter_mut().zip(moves) {
                    runs |= way.frame(moves, flags, now);
                }
            }
            state.ways = ways;
        } else {
            state.ways.clear();
        }
        let moves = (look.notebook.as_ref()).and_then(|notebook| notebook.moves.as_ref());
        for ahead in [false, true] {
            let flags = self.button_state(state, ahead, over);
            let [back, forward] = &mut state.button_ways;
            let way = if ahead { forward } else { back };
            runs |= way.frame(moves, flags, now);
        }
        runs
    }

    /// The flags of tab `i` in `state`, with the pointer over tab `hovered`.
    fn tab_state(&self, state: &State, i: usize, hovered: Option<usize>) -> WidgetState {
        let (pointer, focus) = self.tab_indices(state, i, hovered);
        let flags = |table: [WidgetState; 3], at: usize| table.get(at).copied().unwrap_or_default();
        let selected = if i == self.selected {
            WidgetState::SELECTED
        } else {
            WidgetState::NONE
        };
        selected | flags(POINTER, pointer) | flags(FOCUS, focus)
    }

    /// The indices into [`POINTER`] and [`FOCUS`] of tab `i` in `state`,
    /// with the pointer over tab `hovered`.
    fn tab_indices(&self, state: &State, i: usize, hovered: Option<usize>) -> (usize, usize) {
        let selected = i == self.selected;
        let pointer = if state.pressed == Some(i) && hovered == Some(i) {
            2
        } else if hovered == Some(i) && state.pressed.is_none() {
            1
        } else {
            0
        };
        let focus = if selected && state.focus.field && state.focus.window {
            if state.focus.by_key { 2 } else { 1 }
        } else {
            0
        };
        (pointer, focus)
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer>
    for TabBar<'_, Message, Renderer>
where
    Renderer: iced_core::text::Renderer + svg::Renderer + image::Renderer<Handle = image::Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            pressed: None,
            start: 0,
            last_start: 0,
            revealed: None,
            wheel: 0.0,
            lines: Vector::ZERO,
            view: Rectangle::default(),
            shown: None,
            fades: Vec::new(),
            ways: Vec::new(),
            button_ways: Default::default(),
            natural: NaturalWidths::default(),
            mnemonic: None,
            buttons: None,
            scrolling: None,
            due: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.labels
            .iter()
            .chain(&self.trailing)
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> =
            self.labels.iter().chain(&self.trailing).collect();
        tree.diff_children(&children);
        let count = self.labels.len();
        if let Some(state) = state_mut::<State>(tree) {
            state.pressed = state.pressed.filter(|i| *i < count);
            state.shown = None;
            // The tabs may stand at other places now: each is in its state
            // at once.
            if state.ways.len() != count {
                state.ways.clear();
            }
            if state.fades.len() != count {
                state.fades.clear();
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    /// One node per tab, its label's node inside it centred in the room its
    /// padding leaves, at the place the strip's scrolling gives it, then
    /// the trailing element's node at the bar's far end.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(self.look());
        let pad = look.padding;
        let [_, min_h] = look.min;
        let count = self.labels.len();
        let floored = |value: f32, min: Option<f32>| min.map_or(value, |min| value.max(min));
        let inner = layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, limits.max().height))
            .shrink(pad);
        let split = count.min(tree.children.len());
        let (label_trees, trailing_tree) = tree.children.split_at_mut(split);
        let mut natural = match &mut tree.state {
            tree::State::Some(state) => state
                .downcast_mut::<State>()
                .map(|state| &mut state.natural),
            tree::State::None => None,
        }
        .filter(|_| look.qt_metrics);
        if let Some(natural) = natural.as_deref_mut() {
            natural.truncate(count);
        }
        let scale = scale::current();
        let nodes: Vec<layout::Node> = self
            .labels
            .iter_mut()
            .zip(label_trees.iter_mut())
            .enumerate()
            .map(|(i, (label, child))| {
                let node = label.as_widget_mut().layout(child, renderer, &inner);
                // Qt's natural width of the label's text (K257), where it
                // is read so.
                let width = natural
                    .as_deref_mut()
                    .and_then(|natural| natural.width(i, label_paragraph(child)?, scale));
                match width {
                    Some(width) => layout::Node::with_children(
                        Size::new(width, node.size().height),
                        node.children().to_vec(),
                    ),
                    None => node,
                }
            })
            .collect();
        let trailing = match (&mut self.trailing, trailing_tree.first_mut()) {
            (Some(element), Some(child)) => Some(element.as_widget_mut().layout(
                child,
                renderer,
                &layout::Limits::new(Size::ZERO, limits.max()),
            )),
            _ => None,
        };
        let tab_height = nodes
            .iter()
            .map(|node| floored(node.size().height + pad.y(), min_h))
            .fold(0.0, f32::max);
        let widths: Vec<f32> = nodes
            .iter()
            .map(|node| look.tab_width(node.size().width))
            .collect();
        let trailing_size = trailing.as_ref().map_or(Size::ZERO, layout::Node::size);
        let inset = look.inset;
        let (leading, trailing_end) = look.ends();
        let inner_height = if look.as_high_as_tabs && count > 0 {
            tab_height
        } else {
            tab_height.max(trailing_size.height)
        };
        let height = inner_height + inset.y();
        let (gap, room) = (look.gap, look.room);
        let natural = look.strip_width(&widths) + trailing_size.width + inset.x();
        let size = limits.resolve(self.width, Length::Shrink, Size::new(natural, height));
        let available = (size.width - trailing_size.width - inset.x()).max(0.0);
        // GTK's notebook, where the tabs do not fit: a scroll button at each
        // end, the bar's padding not laid at either, the strip between them,
        // its first and its last tab running under them (GN-77).
        let button_width = look
            .notebook
            .as_ref()
            .map(|notebook| notebook.width)
            .filter(|_| look.strip_width(&widths) > available);
        let (line_leading, line_trailing) = look.line_ends();
        let tail = if trailing.is_some() {
            size.width - trailing_end - trailing_size.width
        } else {
            size.width - line_trailing
        };
        let (strip_at, room, available) = match button_width {
            Some(button) => {
                let at = line_leading + button - UNDER_THE_BUTTONS;
                (at, 0.0, (tail - button + UNDER_THE_BUTTONS - at).max(0.0))
            }
            None => (leading, room, available),
        };
        let mut start = 0;
        if let Some(state) = state_mut::<State>(tree) {
            let shown = state.revealed.as_ref().is_some_and(|(open, room, tabs)| {
                *open == self.selected && *room == available && *tabs == widths
            });
            if self.selected < count && !shown {
                state.start =
                    reveal_start(&widths, gap, room, available, self.selected, state.start);
                state.revealed = Some((self.selected, available, widths.clone()));
            }
            state.last_start = last_start(&widths, gap, room, available);
            state.start = state.start.min(state.last_start);
            start = state.start;
        }
        let (view_width, laid) = match button_width {
            Some(_) => (available, notebook_widths(&widths, gap, available, start)),
            None => (
                whole_tabs_width(&widths, gap, room, available, start).unwrap_or(available),
                widths.clone(),
            ),
        };
        let offset = strip_offset(&laid, gap, room, start);
        let mirrored = |x: f32, width: f32| {
            if look.rtl { size.width - x - width } else { x }
        };
        let lefts = tab_lefts(&laid, gap, room);
        let mut children: Vec<layout::Node> = nodes
            .into_iter()
            .zip(lefts.iter().zip(&laid))
            .map(|(node, (left, width))| {
                let label = node.size();
                let x = pad.left + (width - pad.x() - label.width) / 2.0;
                let y = pad.top + (tab_height - pad.y() - label.height) / 2.0;
                layout::Node::with_children(
                    Size::new(*width, tab_height),
                    vec![node.move_to(Point::new(x, y))],
                )
                .move_to(Point::new(
                    mirrored(strip_at + left - offset, *width),
                    inset.top + (inner_height - tab_height) / 2.0,
                ))
            })
            .collect();
        if let Some(node) = trailing {
            let end = size.width - trailing_end - trailing_size.width;
            children.push(node.move_to(Point::new(
                mirrored(end, trailing_size.width),
                inset.top + (inner_height - trailing_size.height) / 2.0,
            )));
        }
        let buttons = button_width.map(|button| {
            let at = |x: f32| {
                Rectangle::new(
                    Point::new(mirrored(x, button), 0.0),
                    Size::new(button, size.height),
                )
            };
            [at(line_leading), at(tail - button)]
        });
        if let Some(state) = state_mut::<State>(tree) {
            state.view = Rectangle::new(
                Point::new(mirrored(strip_at, view_width), inset.top),
                Size::new(view_width, inner_height),
            );
            state.buttons = buttons;
        }
        layout::Node::with_children(size, children)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let count = self.labels.len();
        let (place, _) = owner(tree, 0);
        if self.keys.iter().any(Option::is_some)
            && let Some(state) = state_mut::<State>(tree)
        {
            let (mut marked, mut set) = (None, false);
            for (index, key) in self.keys.iter().enumerate() {
                let Some(key) = key else {
                    continue;
                };
                let current = index == self.selected;
                let kind = MnemonicControlKind::Tab { current };
                let control = MnemonicControl::new(Some(*key), self.enabled, true, kind);
                let mut spot = Spot::new(control, false, (place, index));
                operation.custom(self.id.as_ref(), layout.bounds(), &mut spot);
                set |= spot.set;
                if let Some(effect) = spot.effect {
                    marked = Some((index, effect));
                }
            }
            if set {
                state.mnemonic = marked;
            }
        }
        if self.enabled
            && let Some(state) = state_mut::<State>(tree)
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            for ((label, child), tab) in self
                .labels
                .iter_mut()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                if let Some(content) = tab.children().next() {
                    label
                        .as_widget_mut()
                        .operate(child, content, renderer, operation);
                }
            }
            if let (Some(trailing), Some(child), Some(node)) = (
                &mut self.trailing,
                tree.children.get_mut(count),
                layout.children().nth(count),
            ) {
                trailing
                    .as_widget_mut()
                    .operate(child, node, renderer, operation);
            }
        });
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
        let count = self.labels.len();
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        state.focus.see(event, &[self.look().focus.stays()], shell);
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => {
                state.focus.window = false;
                state.scrolling = None;
                state.due = None;
            }
            _ => {}
        }
        // Alt and a tab's letter, as the window marked it: the tab chosen,
        // the focus kept; the current tab's takes the key alone (K624,
        // K649).
        if let Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event
            && let Some((index, effect)) = state.mnemonic.take()
        {
            if effect == MnemonicEffect::ShowTab && self.enabled && index != self.selected {
                shell.publish((self.on_select)(index));
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        if !self.enabled {
            state.focus.unfocus();
            state.pressed = None;
            state.scrolling = None;
            state.due = None;
            state.wheel = 0.0;
            state.lines = Vector::ZERO;
        }
        let answers = self.enabled || reaches_disabled(event);
        for ((label, child), tab) in self
            .labels
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(content) = tab.children().next().filter(|_| answers) {
                label.as_widget_mut().update(
                    child, event, content, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        if let (Some(trailing), Some(child), Some(node)) = (
            &mut self.trailing,
            tree.children.get_mut(count),
            layout.children().nth(count),
        ) {
            trailing.as_widget_mut().update(
                child, event, node, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let hit = self.tab_at(state, layout, cursor);
        let at_button = Self::button_at(state, layout, cursor);
        let over_view = cursor.is_over(Self::view(state, layout));
        let first = layout
            .children()
            .nth(state.start)
            .map(|tab| tab.bounds().width);
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press anywhere but on a tab takes the focus away, as iced's
        // text input lets it go; a press on a tab leaves it as it is.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && hit.is_none()
        {
            state.focus.unfocus();
        }
        // A release ends a tab's or a scroll button's press, and the
        // button's repeat, wherever it lands, also where another widget
        // took it.
        let released = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
        );
        let held = released && (state.pressed.take().is_some() | state.scrolling.take().is_some());
        if released {
            state.due = None;
        }
        if self.enabled && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if let Some(i) = hit {
                        state.pressed = Some(i);
                        if i != self.selected {
                            shell.publish((self.on_select)(i));
                        }
                        shell.capture_event();
                    } else if let Some(forward) = at_button.filter(|&forward| {
                        // A disabled button's press is left to what lies
                        // round the bar, but under GTK's notebook (GN-81a).
                        self.look().gtk_notebook || !self.at_the_end(state, forward)
                    }) {
                        state.scrolling = Some(forward);
                        state.due = None;
                        if self.look().gtk_notebook {
                            // GTK's notebook (GN-81a, GN-81b): the focus to
                            // the bar, a disabled button's press too; the next
                            // or the previous tab at the press, and again
                            // while held.
                            state.focus.focus();
                            if let Some(next) = self.stepped(forward) {
                                shell.publish((self.on_select)(next));
                                state.due = Instant::now().checked_add(NOTEBOOK_REPEAT[0]);
                            }
                        }
                        shell.request_redraw();
                        if let Some(due) = state.due {
                            shell.request_redraw_at(due);
                        }
                        shell.capture_event();
                    }
                }
                // GTK's notebook (GN-81c): a middle press on a scroll button
                // only focuses the bar, a right press chooses the first tab
                // (the leading button) or the last one.
                Event::Mouse(mouse::Event::ButtonPressed(
                    button @ (mouse::Button::Middle | mouse::Button::Right),
                )) if self.look().gtk_notebook => {
                    if let Some(forward) = at_button {
                        // Given again by the press, so no ring shows, a
                        // key's before it gone.
                        state.focus.unfocus();
                        state.focus.focus();
                        let target = match (*button, forward) {
                            (mouse::Button::Right, false) => (count > 0).then_some(0),
                            (mouse::Button::Right, true) => count.checked_sub(1),
                            _ => None,
                        };
                        if let Some(next) = target.filter(|next| *next != self.selected) {
                            shell.publish((self.on_select)(next));
                        }
                        shell.request_redraw();
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) => {
                    if held {
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                    if self.look().gtk_notebook && state.focus.field && state.focus.window =>
                {
                    if let Some(next) = self.notebook_key(key, *modifiers) {
                        if next != self.selected {
                            shell.publish((self.on_select)(next));
                        }
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key:
                        keyboard::Key::Named(
                            named @ (keyboard::key::Named::ArrowLeft
                            | keyboard::key::Named::ArrowRight),
                        ),
                    ..
                }) if self.look().qt_keys && state.focus.field && state.focus.window => {
                    if let Some(next) = self.neighbour(*named) {
                        shell.publish((self.on_select)(next));
                    }
                    shell.capture_event();
                }
                // A wheel's lines choose a tab, a touchpad's pixels scroll
                // the strip (kde-more.md K937).
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x, y },
                }) if self.look().qt_keys && over_view => {
                    let across = y.abs() > x.abs();
                    state.lines = Vector::new(state.lines.x + *x, state.lines.y + *y);
                    let (steps_x, steps_y) = (state.lines.x.trunc(), state.lines.y.trunc());
                    let back = if steps_x > 0.0 || steps_y > 0.0 {
                        Some(true)
                    } else if steps_x < 0.0 || steps_y < 0.0 {
                        Some(false)
                    } else {
                        None
                    };
                    let current = (self.selected < count).then_some(self.selected);
                    let next = match back {
                        Some(true) => current.and_then(|i| i.checked_sub(1)),
                        Some(false) => current
                            .map_or(Some(0), |i| i.checked_add(1))
                            .filter(|next| *next < count),
                        None => None,
                    };
                    if back.is_some() {
                        state.lines = Vector::ZERO;
                    }
                    if let Some(next) = next {
                        shell.publish((self.on_select)(next));
                    }
                    if across || next.is_some() {
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x, y },
                }) if over_view => {
                    let along = match (y.abs() > x.abs(), self.look().rtl) {
                        (true, _) => 0.0,
                        (false, false) => *x,
                        (false, true) => -*x,
                    };
                    let movable = (along > 0.0 && state.start > 0)
                        || (along < 0.0 && state.start < state.last_start);
                    if movable {
                        state.wheel += along;
                        if let Some(tab) = first
                            && tab > 0.0
                            && state.wheel.abs() >= tab
                        {
                            state.start = if state.wheel > 0.0 {
                                state.start.saturating_sub(1)
                            } else {
                                state.start.saturating_add(1).min(state.last_start)
                            };
                            state.wheel = 0.0;
                            shell.invalidate_layout();
                            shell.request_redraw();
                        }
                        shell.capture_event();
                    } else {
                        state.wheel = 0.0;
                    }
                }
                _ => {}
            }
        }
        // Scroll buttons gone (the tabs fit again) hold nothing.
        if state.buttons.is_none() {
            state.scrolling = None;
            state.due = None;
        }
        // A held scroll button of GTK's notebook steps again when due, and
        // stops at the end it goes to (GN-81b).
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && let (Some(forward), Some(due)) = (state.scrolling, state.due)
        {
            let next = if *now < due {
                Some(due)
            } else if let Some(tab) = self.stepped(forward) {
                shell.publish((self.on_select)(tab));
                due.checked_add(NOTEBOOK_REPEAT[1])
                    .filter(|next| next > now)
                    .or_else(|| now.checked_add(NOTEBOOK_REPEAT[1]))
            } else {
                None
            };
            state.due = next;
            if let Some(next) = next {
                shell.request_redraw_at(next);
            }
        }
        (state.focus).come_and_go(event, &[self.look().focus.stays()], shell);
        let shown = Shown {
            hovered: hit,
            pressed: state.pressed,
            focus: state.focus,
            button: at_button,
            scrolling: state.scrolling,
        };
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.shown = Some(shown);
            if let Some(part) = &self.look().fades {
                let states: Vec<WidgetState> =
                    (0..count).map(|i| self.tab_state(state, i, hit)).collect();
                state.fades.resize_with(count, Fades::default);
                if frame_parts(&mut state.fades, &part.runs, &states, *now) {
                    shell.request_redraw();
                }
            }
            if self.frame_ways(state, hit, at_button, *now) {
                shell.request_redraw();
            }
        } else if state.focus != before || state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// The bar; the strip's tabs, the selected one last, over the separators,
    /// each with its label, the selected one's indicator and its flares, cut
    /// by the strip's view; the trailing element; the focus on the selected tab.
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
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let look = self.look();
        let count = self.labels.len();
        // What the bar paints is cut to its box below scale 1 (CHILD).
        let _widget = crate::scale::widget_drawn(layout.bounds());
        let bar = layout.bounds();
        let [left, right] = look.line_in;
        match look.bar.bottom_line_alone() {
            Some(line) if left > 0.0 || right > 0.0 => {
                paint_part(renderer, bar, &look.bar.clone().without_bottom_line().0);
                let run = bar.shrink(Padding::ZERO.left(left).right(right));
                paint_part(renderer, run, &line);
            }
            _ => paint_part(renderer, bar, &look.bar),
        }
        // As the last frame's update saw the pointer, whose state the fades
        // are at.
        let hovered = match state.shown {
            Some(shown) => shown.hovered,
            None => self.tab_at(state, layout, cursor),
        };
        let view = Self::view(state, layout);
        let tabs: Vec<Rectangle> = layout.children().take(count).map(|t| t.bounds()).collect();
        let selected = tabs.get(self.selected).copied();
        if let Some(clip) = footed(view, self.page_line > 0.0).intersection(viewport) {
            // Tab `i`, `foot` longer than its place; whether its part was
            // drawn in layers of its own ([`paint_part_layered`]), its label
            // and indicator then in one after them.
            let draw_tab = |renderer: &mut Renderer, i: usize, foot: f32, clip: Rectangle| {
                let (Some(bounds), Some(tab)) = (tabs.get(i), self.tab_look(state, i, hovered))
                else {
                    return false;
                };
                if bounds.intersection(&clip).is_none() {
                    return false;
                }
                let bounds = Rectangle {
                    height: bounds.height + foot,
                    ..self.under_the_selected(*bounds, i, selected)
                };
                let bounds = if i == self.selected {
                    footed(bounds, foot > 0.0)
                } else {
                    let touches = look.gap <= 0.0;
                    let bounds = if self.page_line > 0.0 {
                        above_the_page_line(bounds, layout.bounds())
                    } else {
                        bounds
                    };
                    let last = count.saturating_sub(1);
                    // The sides towards the tab before it and the one after.
                    let (before, after) = (touches && i > 0, touches && i < last);
                    if look.rtl {
                        shared_sides(bounds, after, before)
                    } else {
                        shared_sides(bounds, before, after)
                    }
                };
                let drawn = tab.margin.inside(bounds);
                let flags = self.tab_state(state, i, hovered);
                let ways = state.ways.get(i);
                let way = match (&look.fades, state.fades.get(i)) {
                    (Some(part), Some(fades)) => Some(part.look(fades, flags, &tab.look)),
                    _ => ways.and_then(|[way, _]| {
                        way.look(look.tab_moves.as_ref(), flags, |state| {
                            look.tab_in(state).unwrap_or(tab).look.clone()
                        })
                    }),
                };
                let shown = way.as_ref().unwrap_or(&tab.look);
                let layered = paint_part_layered(renderer, drawn, shown, clip);
                let line = ways.map_or(tab.indicator, |[_, way]| look.line_in(way, flags));
                let over = |renderer: &mut Renderer| {
                    if let (Some(label), Some(child), Some(placed), Some(content)) = (
                        self.labels.get(i),
                        tree.children.get(i),
                        tabs.get(i),
                        layout.children().nth(i).and_then(|t| t.children().next()),
                    ) {
                        let room = placed.shrink(look.padding);
                        super::text_line::with_centring(room, || {
                            label.as_widget().draw(
                                child,
                                renderer,
                                theme,
                                &renderer::Style {
                                    text_color: (tab.dim)
                                        .ink(tab.label.map_or(style.text_color, ink)),
                                },
                                content,
                                cursor,
                                &clip,
                            );
                        });
                    }
                    if let Some(line) = line {
                        line.draw(renderer, bounds, &clip);
                    }
                };
                if layered {
                    renderer.with_layer(clip, over);
                } else {
                    over(renderer);
                }
                layered
            };
            // The open tab's foot over the bar's line and the page's: in a
            // layer of its own, which lies over what is drawn after the bar
            // (the bar's line open under the selected tab, K813).
            let bar_line = look.bar.bottom_line_width().is_some();
            let foot = selected
                .map(|tab| layout.bounds().y + layout.bounds().height - tab.y - tab.height)
                .filter(|under| {
                    look.open
                        && (self.page_line > 0.0 || bar_line)
                        && (under - look.inset.bottom).abs() < 0.01
                })
                .map(|under| under + self.page_line);
            // The flares stand at the feet of the selected tab's box as it is
            // drawn, inside its margin.
            let flared = (look.flares.zip(selected))
                .zip(self.tab_look(state, self.selected, hovered))
                .map(|((flares, tab), look)| (flares, look.margin.inside(tab)));
            let strip = flared.and_then(|(flares, tab)| Some((flares, flares.strip(tab)?)));
            // No layer where the open tab, drawn in the next one, is the only
            // one: an empty layer can take what is drawn under another clip
            // ([`Look::draws`]).
            let any = count > usize::from(foot.is_some()) || strip.is_some();
            let tabs_drawn = |renderer: &mut Renderer| {
                // One that reaches over its neighbours after them.
                let reaches = |i: &usize| {
                    (self.tab_look(state, *i, hovered)).is_some_and(|tab| tab.margin.reaches_out())
                };
                let (over, under): (Vec<usize>, Vec<usize>) = (0..count)
                    .filter(|i| *i != self.selected)
                    .partition(reaches);
                let mut layered = false;
                for i in under.into_iter().chain(over) {
                    layered |= draw_tab(renderer, i, 0.0, clip);
                }
                if !look.separators.are_none() {
                    let between = |renderer: &mut Renderer| {
                        let state = |i: usize| self.tab_state(state, i, hovered);
                        look.separators.paint(renderer, &tabs, state, look.rtl);
                    };
                    if layered {
                        renderer.with_layer(clip, between);
                    } else {
                        between(renderer);
                    }
                }
                let layered = foot.is_none() && draw_tab(renderer, self.selected, 0.0, clip);
                if let Some((flares, strip)) = strip {
                    let strip = |renderer: &mut Renderer| {
                        renderer.fill_quad(
                            Quad {
                                bounds: strip,
                                ..Quad::default()
                            },
                            ink(flares.fill),
                        );
                    };
                    if layered {
                        renderer.with_layer(clip, strip);
                    } else {
                        strip(renderer);
                    }
                }
            };
            if any {
                renderer.with_layer(clip, tabs_drawn);
            }
            let grown = |foot: f32| {
                let grown = Rectangle {
                    height: view.height + foot,
                    ..view
                };
                footed(grown, true)
            };
            if let Some(foot) = foot
                && let Some(clip) = grown(foot).intersection(viewport)
            {
                renderer.with_layer(clip, |renderer| {
                    draw_tab(renderer, self.selected, foot, clip);
                });
            }
            if let Some((flares, tab)) = flared {
                for flare in flares.flares(tab) {
                    let Some(cut) = flare.square.intersection(&clip) else {
                        continue;
                    };
                    renderer.with_layer(cut, |renderer| {
                        for ring in std::iter::once(flare.fill).chain(flare.outline) {
                            let (quad, background) = faded(ring.quad());
                            renderer.fill_quad(quad, background);
                        }
                    });
                }
            }
        }
        if let (Some(notebook), Some([back, forward])) =
            (&look.notebook, Self::buttons(state, layout))
        {
            let over = match state.shown {
                Some(shown) => shown.button,
                None => Self::button_at(state, layout, cursor),
            };
            // Over the tabs that run under them: what is drawn after a layer
            // ends goes to the layer before it, under the tabs.
            renderer.with_layer(*viewport, |renderer| {
                for (ahead, bounds) in [(false, back), (true, forward)] {
                    let flags = self.button_state(state, ahead, over);
                    let index = SCROLL_STATES.iter().position(|one| *one == flags);
                    let Some((part, paint, size)) = index.and_then(|at| notebook.states.get(at))
                    else {
                        continue;
                    };
                    let [back, forward] = &state.button_ways;
                    let way = if ahead { forward } else { back };
                    let way = way.look(notebook.moves.as_ref(), flags, |state| {
                        notebook.look(state).unwrap_or(part).clone()
                    });
                    paint_part(renderer, bounds, way.as_ref().unwrap_or(part));
                    // Each arrow points to its own end, in both directions.
                    let [left, right] = &self.arrows;
                    let icon = if ahead == look.rtl { left } else { right };
                    let Some(icon) = icon else {
                        continue;
                    };
                    let side = match size {
                        Some(size) => Size::new(*size, *size),
                        None => {
                            let own = renderer.measure_svg(&icon.handle);
                            Size::new(own.width as f32, own.height as f32)
                        }
                    };
                    let middle = bounds.center();
                    let place = Rectangle::new(
                        Point::new(middle.x - side.width / 2.0, middle.y - side.height / 2.0),
                        side,
                    );
                    let text = (!icon.own_colors).then_some(style.text_color);
                    paint.draw_icon(renderer, &icon.handle, text, place, *viewport);
                }
            });
        }
        if let (Some(trailing), Some(child), Some(node)) = (
            &self.trailing,
            tree.children.get(count),
            layout.children().nth(count),
        ) {
            trailing
                .as_widget()
                .draw(child, renderer, theme, style, node, cursor, viewport);
        }
        let focus = self.focus_quads(state, layout, view, hovered);
        if !focus.is_empty() {
            // Over the tabs: what is drawn after a layer ends goes to the
            // layer before it, under the tabs.
            renderer.with_layer(*viewport, |renderer| {
                for (quad, background) in focus {
                    renderer.fill_quad(quad, background);
                }
            });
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
        let count = self.labels.len();
        if self.enabled
            && let Some(state) = state_of::<State>(tree)
            && self.tab_at(state, layout, cursor).is_some()
        {
            return mouse::Interaction::Pointer;
        }
        match (
            &self.trailing,
            tree.children.get(count),
            layout.children().nth(count),
        ) {
            (Some(trailing), Some(child), Some(node)) => trailing
                .as_widget()
                .mouse_interaction(child, node, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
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
        let count = self.labels.len();
        let node = layout.children().nth(count)?;
        let child = tree.children.get_mut(count)?;
        self.trailing.as_mut()?.as_widget_mut().overlay(
            child,
            node,
            renderer,
            viewport,
            translation,
        )
    }
}

/// `bounds` of a resting tab of a `bar` that stands on its page's line,
/// [`footed`], but no further than the physical pixel nearest to the bar's
/// foot, where iced snaps the line's top: neither the ground shows between
/// the tab and the line nor the tab lies over the line.
fn above_the_page_line(bounds: Rectangle, bar: Rectangle) -> Rectangle {
    let Some(scale) = scale::stated() else {
        return bounds;
    };
    let moved = scale::scrolled();
    let line = ((bar.y + bar.height - moved) * scale).round() / scale + moved;
    let tab = footed(bounds, true);
    Rectangle {
        height: tab.height.min(line - tab.y),
        ..tab
    }
}

/// `bounds`, where `down`, with its bottom on the first physical pixel at or
/// under it, where a [`super::window_scale`] states the scale: a foot across
/// a pixel would leave what is under the tab half shown.
fn footed(bounds: Rectangle, down: bool) -> Rectangle {
    let Some(scale) = scale::stated().filter(|_| down) else {
        return bounds;
    };
    let moved = scale::scrolled();
    let foot = (bounds.y + bounds.height - moved) * scale;
    // A foot on a pixel but for the rounding of its sums stays there.
    let foot = if (foot - foot.round()).abs() < scale::WHOLE {
        foot.round()
    } else {
        foot.ceil()
    };
    Rectangle {
        height: foot / scale + moved - bounds.y,
        ..bounds
    }
}

/// `bounds` with its left and its right side, each where another tab begins
/// there, on the nearest physical pixel, where a [`super::window_scale`]
/// states the scale: two tabs that meet across a pixel would each cover a
/// part of it, and the ground show through.
fn shared_sides(bounds: Rectangle, left: bool, right: bool) -> Rectangle {
    let Some(scale) = scale::stated() else {
        return bounds;
    };
    let side = |at: f32, shared: bool| {
        if shared {
            (at * scale).round() / scale
        } else {
            at
        }
    };
    let x = side(bounds.x, left);
    Rectangle {
        x,
        width: side(bounds.x + bounds.width, right) - x,
        ..bounds
    }
}

impl<'a, Message, Renderer> From<TabBar<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer:
        iced_core::text::Renderer + svg::Renderer + image::Renderer<Handle = image::Handle> + 'a,
{
    fn from(bar: TabBar<'a, Message, Renderer>) -> Self {
        Element::new(bar)
    }
}

#[cfg(test)]
pub(crate) mod tests;
