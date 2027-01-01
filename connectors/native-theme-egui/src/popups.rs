//! The fades of a whole layer, made at the end of the pass on the shapes it painted (the 0.8.3
//! spec's E16): a menu, a tooltip, a popover and a drop-down's list appear over their part's
//! `transition` and vanish over their `exit_transition`, a menu and a drop-down's list unroll from
//! the edge they opened at where the theme says so, and a layer is drawn at an opacity and
//! a distance a caller gives ([`draw_layer_at`]).
//!
//! egui fades an `Area` in over `Style::animation_time` (`egui-0.38.0/src/containers/area.rs`,
//! `Prepared::content_ui`) and stops painting a popup in the pass it closes in.

use std::sync::Arc;

use egui::emath::TSTransform;
use egui::epaint::ClippedShape;
use egui::layers::{PaintList, ShapeIdx};
use egui::{Color32, Context, LayerId, Order, Pos2, Rect, Shape, UiKind, Vec2};
use native_theme::{
    DialogEntranceStyle, PanelUnroll, PartStated, ResolvedTheme, Transition, WidgetState,
};

use crate::convert::clamp_length;
use crate::fades::{Motion, ms_between};
use crate::style::push_note;
use crate::{Mapped, Note, Role, ThemeAtlas, Unmapped};

pub(crate) mod context;
pub(crate) mod place;

/// Where a context menu opened at the pointer stands, in points in the window, as KDE's Qt opens
/// one on X11 (kde-more.md K701 to K703), where the installed theme states
/// `layout.popup_placement` `GlobalRounded` and egui knows the window's place on the screen
/// (`egui::ViewportInfo::inner_rect`); `None` elsewhere, egui's own place kept.
///
/// `pointer` is where the pointer was when the menu opened, in points in the window; `size` the
/// menu's, as egui laid it in the last pass (`None` before it was laid). The pointer's global
/// logical position rounded is `g`: left to right the menu's top left corner stands at `g`, right
/// to left its left edge at `g` less its width; left to right at the window's right edge it slides
/// back to end there, right to left at the left edge it flips to `g`; at the bottom it flips above
/// the pointer, its top at `g` less its height. The place on the device is that position times the
/// scale, rounded halves up, less the window's device place (`PopupPlacement::GlobalRounded`). Qt
/// keeps a menu inside the screen, egui inside its window: the window's edges stand for the
/// screen's.
pub fn context_menu_place(
    ctx: &Context,
    pointer: egui::Pos2,
    size: Option<Vec2>,
) -> Option<egui::Pos2> {
    context::place(ctx, pointer, size)
}

/// Where a context menu the keyboard opened stands, in points in the window, as KDE's Qt opens
/// one by the Menu key on X11 (kde-more.md K1185, K1186), where the installed theme states
/// `layout.popup_placement` `GlobalRounded` and egui knows the window's place on the screen;
/// `None` elsewhere.
///
/// `point` is the event's point, in points in the window: an item view's, the centre of its
/// current item ([`ListInteraction::QtItemView`](native_theme::ListInteraction)); `pointer` the
/// pointer's last place the window saw, `None` where it saw none; `size` the menu's, as egui
/// laid it in the last pass. The menu's top left corner stands at `point` as
/// [`context_menu_place`] puts it at a pointer there left to right, and right to left too: it
/// opens to the right of the point, unless `pointer` lies from 3 left or above to 2 right or
/// below of it, where it stands before `pointer` as [`context_menu_place`] puts a menu right to
/// left, its top at the point's height.
pub fn context_menu_place_by_key(
    ctx: &Context,
    point: egui::Pos2,
    pointer: Option<egui::Pos2>,
    size: Option<Vec2>,
) -> Option<egui::Pos2> {
    context::place_by_key(ctx, point, pointer, size)
}

/// Record, for the next pass, that the context menu `popup` drawn in `rect` (points in the
/// window) is open, where the installed theme states `layout.context_menu_dismissal`
/// `OutsidePressConsumed`; whether the theme states it. The install plugin then takes a press
/// outside it, and outside the popup layers shown above it (its submenus), out of the window's
/// next pass's input, its release too, and closes the menu at that pass's start: the press
/// reaches no widget, opens no menu and moves no focus, a modal dialog's the menu stands in
/// included (kde-more.md K705, K706). Call it each pass the menu is shown, after it is laid;
/// elsewhere a press keeps egui's way.
///
/// `role` is the popup's: for the open list of an editable combo box, `Role::ComboBoxList`, the
/// theme states it with `combo_box.interaction` `GtkDropDown` (gnome-rows.md GN-92.24,
/// GN-92.25): the press of the primary button or of a finger is used up so, another button's
/// closes the list and goes on.
pub fn consume_outside_press(
    ctx: &Context,
    popup: egui::Id,
    rect: egui::Rect,
    role: crate::Role,
) -> bool {
    context::consume(ctx, popup, rect, role)
}

/// Ask that the popup drawn in `layer` this pass lands where KDE's Qt puts a popup on X11
/// (kde-more.md K558), where the installed theme states `layout.popup_placement`
/// `GlobalRounded` and egui knows the window's place on the screen
/// (`egui::ViewportInfo::inner_rect`). The install plugin moves the layer at the pass's end by
/// egui's layer transform, so the popup's input moves with it, and keeps it moved while the
/// popup fades out; a layer no longer asked for, and no longer fading, is set back. Elsewhere
/// nothing is moved.
///
/// `laid` is the place egui laid the popup's top left corner at, before it rounds it, in points
/// in the window: an `egui::Popup`'s `get_popup_rect`, read before `show` (egui keeps only the
/// rounded place). `from` is the layer it is opened from: the move of that layer, a placed
/// popup's when a submenu opens from a menu, is taken out of the offset Qt's rule rounds, as Qt
/// lays a submenu from its menu's own logical place. On an axis where egui drew the popup
/// elsewhere than at the rounding of `laid`, keeping it on the screen, it stays where egui put
/// it.
pub fn place_popup(ctx: &Context, layer: LayerId, from: LayerId, laid: egui::Pos2) {
    place::ask(ctx, layer, from, laid);
}

/// How one layer is drawn in a pass ([`draw_layer_at`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LayerLook {
    layer: LayerId,
    from: ShapeIdx,
    opacity: f32,
    moved: TSTransform,
}

/// Record that the popup `ui` is drawn in is `role`'s, for this pass, so the install plugin
/// fades it as the theme says ([`Role::Menu`], [`Role::Popover`] and [`Role::ComboBoxList`]; a
/// tooltip is known by its layer). Nothing is recorded for another role, or where `ui` is not
/// in a popup or a menu: a menu bar in a window is no popup. The first role recorded for a
/// layer is its own.
///
/// [`NativeThemeUiExt::native_scope`](crate::NativeThemeUiExt::native_scope) and
/// [`NativeThemeUiExt::native_set_style`](crate::NativeThemeUiExt::native_set_style) call it;
/// call it where a popup takes the role by a modifier alone
/// ([`role_modifier`](crate::role_modifier)), inside the popup's closure.
pub fn register_popup(ui: &egui::Ui, role: Role) {
    if !matches!(role, Role::Menu | Role::Popover | Role::ComboBoxList) {
        return;
    }
    if !in_popup(ui) {
        return;
    }
    let layer = ui.layer_id();
    crate::plugin::with_entry(ui.ctx(), |entry| {
        if !entry.popups.iter().any(|(recorded, _)| *recorded == layer) {
            entry.popups.push((layer, role));
        }
    });
}

/// Whether the area `ui` is drawn in is a popup's or a menu's.
fn in_popup(ui: &egui::Ui) -> bool {
    let area = ui.stack().iter().find(|stack| stack.is_area_ui());
    area.is_some_and(|area| matches!(area.kind(), Some(UiKind::Menu | UiKind::Popup)))
}

/// Record, for this pass, that a click of the primary button ran an item of the menu, or of the
/// drop-down's list, `ui` is drawn in: where the theme states `timings.menu_linger_ms` the
/// install plugin, once the popup has closed, draws it as it was for that long after the click
/// before it vanishes ([`register_popup`]), a picture that takes no input. A submenu, and a popup
/// that closes otherwise, goes without the wait. Call it in the pass of the click; nothing is
/// recorded outside a popup.
pub fn linger_popup(ui: &egui::Ui) {
    if !in_popup(ui) {
        return;
    }
    let layer = ui.layer_id();
    crate::plugin::with_entry(ui.ctx(), |entry| {
        if !entry.ran.contains(&layer) {
            entry.ran.push(layer);
        }
    });
}

/// Record, for this pass, that the popover drawn in `layer` ([`register_popup`] with
/// [`Role::Popover`]) grows out of `tip`, its arrow's tip in points in the layer, so the install
/// plugin draws it from the theme's `popover.entrance_scale` of its size up to it as it appears,
/// past it where the curve of `popover.panel.transition` overshoots, and back as it vanishes, the
/// tip where it is. Its shapes are scaled as drawn, texts with them: nothing is laid out again,
/// and the pointer finds its widgets at their places at rest from the first frame on. A popover
/// with no tip told keeps its size and fades alone, and so does one of a theme that states no
/// such scale.
///
/// Call it each pass the popover is shown, after it is laid; `native-theme-egui-widgets`'
/// `popover::show` does where it draws an arrow.
pub fn grow_popup_from(ctx: &Context, layer: LayerId, tip: Pos2) {
    crate::plugin::with_entry(ctx, |entry| {
        entry.tips.retain(|(told, _)| *told != layer);
        entry.tips.push((layer, tip));
    });
}

/// Draw `layer` at `opacity`, moved by `offset`, in **this pass**: every shape of it from `from`
/// on (`PaintList::next_idx` before the first of them is added), and what is added to it after
/// this call too, a focused widget's ring among them, which the install plugin draws at the end
/// of the pass. Each colour's opacity is multiplied, on the layer's own ground: a layer is
/// not faded as one picture, so what lies on something of its own shows through it a little
/// while it fades, as in egui's own fade of an `Area`.
///
/// A later call for the same layer in the same pass replaces the first. Without an install
/// plugin nothing is changed.
pub fn draw_layer_at(ctx: &Context, layer: LayerId, from: ShapeIdx, opacity: f32, offset: Vec2) {
    draw_layer_scaled_at(ctx, (layer, from), opacity, offset, None);
}

/// [`draw_layer_at`], the shapes first drawn `size.1` times as large about the point `size.0`
/// where it is given: as a dialog grows in from its entrance's scale ([`dialog_scale`]). They are
/// scaled as drawn, texts and round corners with them; the input stays where it was laid.
pub fn draw_layer_scaled_at(
    ctx: &Context,
    (layer, from): (LayerId, ShapeIdx),
    opacity: f32,
    offset: Vec2,
    size: Option<(Pos2, f32)>,
) {
    crate::plugin::with_entry(ctx, |entry| {
        entry.looks.retain(|look| look.layer != layer);
        entry.looks.push(LayerLook {
            layer,
            from,
            opacity: opacity.clamp(0.0, 1.0),
            moved: grown(size, offset),
        });
    });
}

/// What draws a picture as many times as large about a point as `size` says, where it says it,
/// and moves it by `offset`.
fn grown(size: Option<(Pos2, f32)>, offset: Vec2) -> TSTransform {
    let Some((about, scale)) = size else {
        return TSTransform::from_translation(offset);
    };
    let along = |about: f32, offset: f32| (1.0 - scale) * about + offset;
    let translation = Vec2::new(along(about.x, offset.x), along(about.y, offset.y));
    TSTransform::new(translation, scale)
}

/// How many times its size a dialog of `r` is drawn where its entrance has `gone` so far, 0 at
/// its start and 1 at its end, past it where the curve overshoots: from `dialog.entrance_scale`
/// at the start of a `ScaleFade`. `None` where the theme states no such entrance or no scale, or
/// one that is no size above 0.
#[must_use]
pub fn dialog_scale(r: &ResolvedTheme, gone: f32) -> Option<f32> {
    let first = r
        .dialog
        .entrance_scale
        .filter(|_| r.dialog.entrance == Some(DialogEntranceStyle::ScaleFade))
        .filter(|scale| scale.is_finite() && *scale > 0.0)?;
    Some(first + (1.0 - first) * gone).filter(|scale| *scale > 0.0)
}

/// The home of the size a popover grows from.
const POPOVER_SCALE: &str = "popover.entrance_scale";

/// The size a popover of `r` grows from and goes back to, as a part of its own: `Ok(None)` where
/// the theme states none, or the whole of it.
///
/// # Errors
///
/// [`Unmapped`] at its home where it is no size, below 0 or not finite.
fn popover_scale(r: &ResolvedTheme) -> Mapped<Option<f32>> {
    match r.popover.entrance_scale {
        Some(scale) if !scale.is_finite() || scale < 0.0 => Err(Unmapped(POPOVER_SCALE)),
        scale => Ok(scale.filter(|scale| *scale != 1.0)),
    }
}

/// How large, of its own size, and how opaque a popover is drawn.
#[derive(Clone, Copy, Debug)]
struct Stand {
    size: f32,
    opacity: f32,
}

/// How a popover is drawn as it grows out of its arrow's tip.
#[derive(Clone, Copy, Debug)]
struct Growth {
    tip: Pos2,
    /// The size it grows from and goes back to.
    first: f32,
    /// How it stood on its way out where it was opened again there: it grows on from that.
    turned: Option<Stand>,
    /// How it was last drawn.
    now: Stand,
}

impl Growth {
    /// What draws it at `size` in place of the size it is drawn at, which then is that one; `None`
    /// where either is no size above 0, as out of a tip it starts from nothing.
    fn to(&mut self, size: f32) -> Option<TSTransform> {
        let times = size / self.now.size;
        self.now.size = size;
        (times.is_finite() && times > 0.0).then(|| grown(Some((self.tip, times)), Vec2::ZERO))
    }

    /// How it stands where its way out has `gone` so far.
    fn leaving(&self, gone: f32) -> Stand {
        let left = 1.0 - gone;
        Stand {
            size: self.first + (self.now.size - self.first) * left,
            opacity: self.now.opacity * left.clamp(0.0, 1.0),
        }
    }
}

/// `shape` at `opacity` of its own: a text by its `opacity_factor`, anything else colour by
/// colour. A custom paint callback keeps its own.
fn dim(shape: &mut Shape, opacity: f32) {
    match shape {
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|shape| dim(shape, opacity)),
        Shape::Text(text) => text.opacity_factor *= opacity,
        _ => egui::epaint::shape_transform::adjust_colors(shape, move |color| {
            if *color != Color32::PLACEHOLDER {
                *color = color.gamma_multiply(opacity);
            }
        }),
    }
}

/// Dims the shapes of `layer` from `from` on; at no opacity none is painted, a custom paint
/// callback neither (a dialog's hidden pass after it closed).
fn dim_layer(ctx: &Context, layer: LayerId, from: ShapeIdx, opacity: f32) {
    ctx.graphics_mut(|graphics| {
        if let Some(list) = graphics.get_mut(layer) {
            for at in from.0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(at), |shape| {
                    if opacity > 0.0 {
                        dim(&mut shape.shape, opacity);
                    } else {
                        shape.shape = Shape::Noop;
                    }
                });
            }
        }
    });
}

/// What a popup is, for its two fades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Popup {
    Role(Role),
    Tooltip,
}

impl Popup {
    /// The transitions a popup appears and vanishes by, each with its home.
    fn transitions(self, r: &ResolvedTheme) -> [(Option<Transition>, &'static str); 2] {
        match self {
            Self::Role(Role::Popover) => [
                (r.popover.panel.transition, "popover.panel.transition"),
                (r.popover.exit_transition, "popover.exit_transition"),
            ],
            Self::Role(Role::ComboBoxList) => [
                (
                    r.combo_box.list(WidgetState::NONE).transition,
                    "combo_box.list(NONE).transition",
                ),
                (
                    r.combo_box.list_exit_transition,
                    "combo_box.list_exit_transition",
                ),
            ],
            Self::Role(_) => [
                (
                    r.menu.panel(WidgetState::NONE).transition,
                    "menu.panel(NONE).transition",
                ),
                (r.menu.exit_transition, "menu.exit_transition"),
            ],
            Self::Tooltip => [
                (r.tooltip.panel.transition, "tooltip.panel.transition"),
                (r.tooltip.exit_transition, "tooltip.exit_transition"),
            ],
        }
    }

    /// How a popup unrolls as it opens, a `submenu` by its own where the theme states one, and
    /// rolls up as it closes, each with the homes of its part cut off and of its transition.
    fn unrolls(
        self,
        r: &ResolvedTheme,
        submenu: bool,
    ) -> [(Option<PanelUnroll>, [&'static str; 2]); 2] {
        const NONE: (Option<PanelUnroll>, [&str; 2]) = (None, [""; 2]);
        let menu = &r.menu;
        match self {
            Self::Role(Role::Menu) if submenu && menu.submenu_unroll.is_some() => [
                (
                    menu.submenu_unroll,
                    [
                        "menu.submenu_unroll.hidden",
                        "menu.submenu_unroll.transition",
                    ],
                ),
                NONE,
            ],
            Self::Role(Role::Menu) => [
                (
                    menu.unroll,
                    ["menu.unroll.hidden", "menu.unroll.transition"],
                ),
                NONE,
            ],
            Self::Role(Role::ComboBoxList) => [
                (
                    r.combo_box.list_unroll,
                    [
                        "combo_box.list_unroll.hidden",
                        "combo_box.list_unroll.transition",
                    ],
                ),
                (
                    r.combo_box.list_exit_unroll,
                    [
                        "combo_box.list_exit_unroll.hidden",
                        "combo_box.list_exit_unroll.transition",
                    ],
                ),
            ],
            _ => [NONE; 2],
        }
    }

    /// How it appears and how it vanishes; `None` at once, or, appearing, as egui does it where
    /// the theme states no way ([`states_entrance`](Self::states_entrance)).
    fn motions(self, r: &ResolvedTheme) -> [Option<Motion>; 2] {
        self.transitions(r)
            .map(|(transition, home)| Motion::of(r, transition, home).ok().flatten())
    }

    /// Whether the theme says how it appears: along a transition, or by none
    /// (`PartStated::TRANSITION` with no transition), which is at once as one of 0 ms is.
    fn states_entrance(self, r: &ResolvedTheme) -> bool {
        let part = match self {
            Self::Role(Role::Popover) => &r.popover.panel,
            Self::Role(Role::ComboBoxList) => &r.combo_box.list(WidgetState::NONE),
            Self::Role(_) => &r.menu.panel(WidgetState::NONE),
            Self::Tooltip => &r.tooltip.panel,
        };
        part.transition.is_some() || part.stated.contains(PartStated::TRANSITION)
    }
}

/// How a panel is cut as it unrolls or rolls up: the part of its height cut off at the far end,
/// whether the panel moves with the cut, and the cut's way.
#[derive(Clone, Copy, Debug)]
struct Unroll {
    hidden: f32,
    moves: bool,
    motion: Motion,
}

impl Unroll {
    /// The one `stated` at its homes ([`Popup::unrolls`]); `None` where none is, where it takes no
    /// time, or where egui can draw none of it ([`note_transitions`]).
    fn of(
        r: &ResolvedTheme,
        (stated, [_, home]): (Option<PanelUnroll>, [&'static str; 2]),
    ) -> Option<Self> {
        let stated = stated.filter(|stated| stated.hidden.is_finite())?;
        let motion = Motion::of(r, Some(stated.transition), home)
            .ok()
            .flatten()?;
        Some(Self {
            hidden: stated.hidden.clamp(0.0, 1.0),
            moves: stated.content_moves,
            motion,
        })
    }
}

/// A panel with a part of its height cut off.
#[derive(Clone, Copy, Debug)]
struct Cut {
    /// The whole panel, in points in its layer.
    panel: Rect,
    /// Whether it opened upwards, at its bottom edge.
    upwards: bool,
    /// Whether the panel moves with the cut, out of the edge it opened at, and not the cut alone.
    moves: bool,
    /// The part of its height that is cut off.
    part: f32,
}

impl Cut {
    /// The panel of `layer`, an area's, whole: it opened at the edge the area's pivot is on, as
    /// `egui::Popup` lays one (`egui-0.38.1/src/containers/popup.rs`, `Popup::show`).
    fn none_of(ctx: &Context, layer: LayerId) -> Option<Self> {
        let area = egui::AreaState::load(ctx, layer.id)?;
        Some(Self {
            panel: area.rect(),
            upwards: area.pivot.y() == egui::Align::Max,
            moves: false,
            part: 0.0,
        })
    }

    /// Cuts the shapes of `list` from `from` on.
    fn apply(self, list: &mut PaintList, from: ShapeIdx) {
        let by = self.part * self.panel.height();
        if by <= 0.0 {
            return;
        }
        let end = list.next_idx();
        if self.moves {
            let offset = Vec2::new(0.0, if self.upwards { by } else { -by });
            let moved = TSTransform::from_translation(offset);
            list.transform_after_rounding_range(from, end, moved);
        }
        let mut seen = Rect::EVERYTHING;
        match (self.upwards, self.moves) {
            (false, true) => seen.min.y = self.panel.min.y,
            (false, false) => seen.max.y = self.panel.max.y - by,
            (true, true) => seen.max.y = self.panel.max.y,
            (true, false) => seen.min.y = self.panel.min.y + by,
        }
        for at in from.0..end.0 {
            list.mutate_shape(ShapeIdx(at), |shape| {
                shape.clip_rect = shape.clip_rect.intersect(seen);
            });
        }
    }
}

/// Whether the menu `layer` is a submenu: the one open from another of the `menus` shown.
fn is_submenu(ctx: &Context, layer: LayerId, menus: &[LayerId]) -> bool {
    menus.iter().filter(|menu| **menu != layer).any(|menu| {
        egui::containers::menu::MenuState::from_id(ctx, menu.id, |state| state.open_item)
            == Some(layer.id)
    })
}

/// A [`Note::Unmapped`] in `notes` at each popup's transition in `r` whose timing draws no
/// curve, at the way it unrolls or rolls up likewise, a [`Note::ValueSanitised`] where the part cut
/// off is not finite, and a [`Note::Unmapped`] at the dialog's entrance and its fade ([`enter`]) where theirs does not, and at the
/// size a popover grows from where it is none ([`popover_scale`]).
pub(crate) fn note_transitions(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    for popup in [
        Popup::Role(Role::Menu),
        Popup::Role(Role::Popover),
        Popup::Role(Role::ComboBoxList),
        Popup::Tooltip,
    ] {
        for (transition, home) in popup.transitions(r) {
            if Motion::of(r, transition, home).is_err() {
                push_note(notes, Note::unmapped(home));
            }
        }
        let unrolls = [false, true].map(|submenu| popup.unrolls(r, submenu));
        for (stated, [hidden, home]) in unrolls.into_iter().flatten() {
            let Some(stated) = stated else {
                continue;
            };
            if !stated.hidden.is_finite() {
                push_note(notes, Note::ValueSanitised { path: hidden });
            }
            if Motion::of(r, Some(stated.transition), home).is_err() {
                push_note(notes, Note::unmapped(home));
            }
        }
    }
    for (transition, home) in [
        (r.dialog.entrance_transition, ENTRANCE),
        (r.dialog.entrance_fade_transition, ENTRANCE_FADE),
    ] {
        if Motion::of(r, transition, home).is_err() {
            push_note(notes, Note::unmapped(home));
        }
    }
    if let Err(Unmapped(home)) = popover_scale(r) {
        push_note(notes, Note::unmapped(home));
    }
}

/// The homes of a dialog's entrance and of its fade.
const ENTRANCE: &str = "dialog.entrance_transition";
const ENTRANCE_FADE: &str = "dialog.entrance_fade_transition";

/// What a popup painted, kept to fade it out once it has closed.
#[derive(Clone, Debug)]
struct Picture {
    layer: LayerId,
    popup: Popup,
    shapes: Vec<ClippedShape>,
    /// Until when it stays once it has closed, a click having run one of its items.
    stays: Option<f64>,
    /// How its opacity vanishes; `None`: it keeps it.
    exit: Option<Motion>,
    /// How it was cut, on its way from there where it rolls up.
    cut: Option<Cut>,
    /// How it rolls up.
    rolls: Option<Unroll>,
    /// How it was painted, where it goes back into its arrow's tip.
    growth: Option<Growth>,
}

impl Picture {
    /// How far its opacity has vanished `ms` after it closed.
    fn gone(&self, ms: f64) -> f32 {
        self.exit.map(|exit| exit.gone(ms)).unwrap_or_default()
    }

    /// Whether nothing of it is left to draw `ms` after it closed.
    fn is_over(&self, ms: f64) -> bool {
        let over = |motion: Option<Motion>| motion.is_none_or(|motion| motion.is_over(ms));
        over(self.exit) && over(self.rolls.map(|rolls| rolls.motion))
    }

    /// How it is cut `ms` after it closed.
    fn cut_at(&self, ms: f64) -> Option<Cut> {
        let cut = self.cut?;
        Some(match self.rolls {
            Some(rolls) => Cut {
                moves: rolls.moves,
                part: cut.part + (rolls.hidden - cut.part) * rolls.motion.gone(ms),
                ..cut
            },
            None => cut,
        })
    }
}

/// One viewport's popups between passes.
#[derive(Debug, Default)]
pub(crate) struct Popups {
    /// Those the last pass showed.
    shown: Vec<Picture>,
    /// Those that have closed, and when they began to vanish, or are to.
    leaving: Vec<(Picture, f64)>,
    /// What they were painted with.
    ground: Option<Ground>,
}

/// What a picture's glyphs and icons are places in.
#[derive(Clone, Debug)]
struct Ground {
    atlas: ThemeAtlas,
    /// A text laid out in every pass, which epaint keeps as long as the galleys of the pass
    /// before it stay whole: it is laid out anew where the fonts, the text options or the scale
    /// changed, or the font atlas was cleared (`epaint-0.38.0/src/text/fonts.rs`,
    /// `Fonts::begin_pass`).
    text: Arc<egui::Galley>,
}

impl Ground {
    fn of(ctx: &Context, atlas: &ThemeAtlas) -> Self {
        let font = egui::FontId::default();
        Self {
            atlas: atlas.clone(),
            text: ctx
                .fonts_mut(|f| f.layout_no_wrap(String::from("a"), font, Color32::PLACEHOLDER)),
        }
    }

    fn is(&self, other: &Self) -> bool {
        self.atlas.is(&other.atlas) && Arc::ptr_eq(&self.text, &other.text)
    }
}

impl Popups {
    /// The layers whose pictures are fading out.
    pub(crate) fn leaving(&self) -> Vec<LayerId> {
        self.leaving
            .iter()
            .map(|(picture, _)| picture.layer)
            .collect()
    }

    /// How the popover of `layer`, its arrow's tip at `tip`, stood on its way out into that tip
    /// where it was opened again there ([`Growth::turned`]): kept while it is shown, and in the
    /// pass it is opened in read at `now` from its picture.
    fn turned(&self, layer: LayerId, tip: Pos2, now: f64) -> Option<Stand> {
        let of = |picture: &Picture| picture.growth.filter(|_| picture.layer == layer);
        if let Some(growth) = self.shown.iter().find_map(of) {
            return growth.turned;
        }
        self.leaving.iter().find_map(|(picture, since)| {
            let growth = of(picture).filter(|growth| growth.tip == tip)?;
            Some(growth.leaving(picture.gone(ms_between(*since, now))))
        })
    }

    /// The end of a pass: the popups it showed, `recorded` ([`register_popup`]) and the
    /// tooltips, appear over their part's transition; those the last pass showed and this one
    /// does not vanish over theirs, as a picture of what they last painted, which takes no
    /// input; and `looks` are drawn ([`draw_layer_at`]). A popover whose arrow's tip is among
    /// `tips` ([`grow_popup_from`]) grows out of it and goes back into it on the way. The next
    /// frame is asked for while one of them changes. A menu and a drop-down's list unroll beside
    /// that as they appear, and the list rolls up as it vanishes (`PanelUnroll`): their shapes are
    /// cut, and the pointer finds their widgets at their places at rest from the first frame on. A
    /// menu and a list in which a click `ran` an item ([`linger_popup`]) begin to vanish
    /// `timings.menu_linger_ms` after the click, a submenu without the wait.
    ///
    /// A popup open again is drawn afresh, its picture dropped, a popover on its way back into its
    /// arrow's tip from the size and the opacity it has there; and a tooltip that closes while
    /// another opens does not fade: it goes from one widget to the next (kde-more.md K97). The
    /// pictures are dropped where the installed atlas, the fonts or the scale have changed since
    /// they were taken: their glyphs and icons are no longer where they point.
    pub(crate) fn end_pass(
        &mut self,
        ctx: &Context,
        recorded: Vec<(LayerId, Role)>,
        (tips, ran): (&[(LayerId, Pos2)], &[LayerId]),
        looks: Vec<LayerLook>,
    ) {
        for look in looks {
            dim_layer(ctx, look.layer, look.from, look.opacity);
            ctx.graphics_mut(|graphics| {
                if let Some(list) = graphics.get_mut(look.layer) {
                    let end = list.next_idx();
                    if look.from.0 <= end.0 {
                        list.transform_after_rounding_range(look.from, end, look.moved);
                    }
                }
            });
        }
        let atlas = ThemeAtlas::from_ctx(ctx);
        let Some((atlas, r)) = atlas
            .as_ref()
            .and_then(|atlas| Some((atlas, atlas.resolved(ctx)?)))
        else {
            *self = Self::default();
            return;
        };
        let ground = Ground::of(ctx, atlas);
        if !self.ground.as_ref().is_some_and(|last| last.is(&ground)) {
            *self = Self::default();
        }
        self.ground = Some(ground);
        let tooltips: Vec<LayerId> = ctx.memory(|memory| {
            let layers = memory.areas().visible_layer_ids();
            let tooltip = |layer: &LayerId| layer.order == Order::Tooltip;
            layers.into_iter().filter(tooltip).collect()
        });
        let menus: Vec<LayerId> = recorded
            .iter()
            .filter(|(_, role)| *role == Role::Menu)
            .map(|(layer, _)| *layer)
            .collect();
        let open = recorded
            .into_iter()
            .map(|(layer, role)| (layer, Popup::Role(role)))
            .chain(tooltips.into_iter().map(|layer| (layer, Popup::Tooltip)));
        let now = ctx.input(|i| i.time);
        let mut shown = Vec::new();
        for (layer, popup) in open {
            // a popup being measured paints nothing (`Ui::set_invisible`), and a tooltip's layer
            // may be one of the last pass
            let painted = ctx.graphics(|g| {
                g.get(layer).is_some_and(|list| {
                    list.all_entries()
                        .any(|clipped| !matches!(clipped.shape, Shape::Noop))
                })
            });
            if !painted {
                continue;
            }
            let [entrance, exit] = popup.motions(r);
            let mut growth = tips
                .iter()
                .find(|(told, _)| *told == layer && popup == Popup::Role(Role::Popover))
                .zip(popover_scale(r).ok().flatten())
                .map(|(&(_, tip), first)| Growth {
                    tip,
                    first,
                    turned: self.turned(layer, tip, now),
                    now: Stand {
                        size: 1.0,
                        opacity: 1.0,
                    },
                });
            if let Some((entrance, age)) = entrance.zip(age_of(ctx, layer, now)) {
                let turned = growth.and_then(|growth| growth.turned);
                let from = turned.map(|stand| stand.opacity);
                let (gone, opacity) = appear(ctx, layer, (entrance, from), age);
                if let Some(growth) = &mut growth {
                    growth.now.opacity = opacity;
                    let from = match turned {
                        Some(stand) => stand.size,
                        None => growth.first,
                    };
                    if let Some(gone) = gone
                        && let Some(size) = growth.to(from + (1.0 - from) * gone)
                    {
                        ctx.transform_layer_shapes_after_rounding(layer, size);
                    }
                }
            }
            let submenu = popup == Popup::Role(Role::Menu) && is_submenu(ctx, layer, &menus);
            let [unrolls, rolls] = popup
                .unrolls(r, submenu)
                .map(|stated| Unroll::of(r, stated));
            if entrance.is_none()
                && (unrolls.is_some() || popup.states_entrance(r))
                && let Some(age) = age_of(ctx, layer, now)
            {
                unfade(ctx, layer, age);
            }
            let mut cut = None;
            if (unrolls.is_some() || rolls.is_some())
                && let Some(whole) = Cut::none_of(ctx, layer)
            {
                cut = Some(whole);
                if let Some((unrolls, age)) = unrolls.zip(age_of(ctx, layer, now)) {
                    if let Some(gone) = gone_by(ctx, unrolls.motion, age) {
                        cut = Some(Cut {
                            moves: unrolls.moves,
                            part: unrolls.hidden * (1.0 - gone),
                            ..whole
                        });
                    }
                }
            }
            self.leaving.retain(|(picture, _)| picture.layer != layer);
            let stays = r
                .timings
                .menu_linger_ms
                .filter(|_| !submenu && ran.contains(&layer))
                .map(|ms| now + f64::from(ms) / 1e3);
            if exit.is_some() || rolls.is_some() || stays.is_some() {
                let shapes = ctx.graphics(|g| {
                    g.get(layer)
                        .map(|list| list.all_entries().cloned().collect())
                        .unwrap_or_default()
                });
                shown.push(Picture {
                    layer,
                    popup,
                    shapes,
                    stays,
                    exit,
                    cut,
                    rolls,
                    growth,
                });
            }
            // the picture is of the whole panel, cut anew in each pass
            if let Some(cut) = cut {
                ctx.graphics_mut(|graphics| {
                    if let Some(list) = graphics.get_mut(layer) {
                        cut.apply(list, ShapeIdx(0));
                    }
                });
            }
        }
        let is_shown = |picture: &Picture| shown.iter().any(|now| now.layer == picture.layer);
        let closed = std::mem::take(&mut self.shown);
        self.leaving
            .extend(
                closed
                    .into_iter()
                    .filter(|picture| !is_shown(picture))
                    .map(|picture| {
                        let since = picture.stays.map_or(now, |until| until.max(now));
                        (picture, since)
                    }),
            );
        if shown.iter().any(|picture| picture.popup == Popup::Tooltip) {
            self.leaving
                .retain(|(picture, _)| picture.popup != Popup::Tooltip);
        }
        self.leaving
            .retain(|(picture, since)| *since > now || !picture.is_over(ms_between(*since, now)));
        for (picture, since) in &self.leaving {
            let left = ms_between(*since, now);
            let gone = picture.gone(left);
            let opacity = (1.0 - gone).clamp(0.0, 1.0);
            let size = picture.growth.and_then(|mut growth| {
                let to = growth.leaving(gone).size;
                growth.to(to)
            });
            ctx.graphics_mut(|graphics| {
                let list = graphics.entry(picture.layer);
                let from = list.next_idx();
                for shape in &picture.shapes {
                    let mut shape = shape.clone();
                    dim(&mut shape.shape, opacity);
                    let at = list.add(shape.clip_rect, Shape::Noop);
                    list.mutate_shape(at, |slot| *slot = shape);
                }
                if let Some(size) = size {
                    list.transform_after_rounding_range(from, list.next_idx(), size);
                }
                if let Some(cut) = picture.cut_at(left) {
                    cut.apply(list, from);
                }
            });
            if *since > now {
                ctx.request_repaint_after_secs((*since - now) as f32);
            } else {
                ctx.request_repaint();
            }
        }
        self.shown = shown;
    }
}

/// Record that the window drawn in `layer` enters as a dialog does, for this pass.
pub(crate) fn register_entrance(ctx: &Context, layer: LayerId) {
    crate::plugin::with_entry(ctx, |entry| {
        if !entry.entering.contains(&layer) {
            entry.entering.push(layer);
        }
    });
}

/// The end of a pass for the windows in `layers` ([`register_entrance`]): each at the opacity
/// the theme's dialog has so long after it appeared, by its entrance's fade where the theme states
/// one of its own, and as far below its place or as large by the entrance.
pub(crate) fn enter(ctx: &Context, layers: Vec<LayerId>) {
    if layers.is_empty() {
        return;
    }
    let atlas = ThemeAtlas::from_ctx(ctx);
    let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ctx)) else {
        return;
    };
    let d = &r.dialog;
    let rise = match d.entrance {
        Some(DialogEntranceStyle::FadeRise) => d.entrance_distance.unwrap_or_default(),
        Some(DialogEntranceStyle::Fade | DialogEntranceStyle::ScaleFade) => 0.0,
        _ => return,
    };
    let fade = match d.entrance_fade_transition {
        Some(fade) => (Some(fade), ENTRANCE_FADE),
        None => (d.entrance_transition, ENTRANCE),
    };
    let [moves, fades] = [(d.entrance_transition, ENTRANCE), fade]
        .map(|(transition, home)| Motion::of(r, transition, home).ok().flatten());
    let rise = clamp_length(rise);
    let now = ctx.input(|i| i.time);
    for layer in layers {
        let Some(age) = age_of(ctx, layer, now) else {
            continue;
        };
        if let Some(fades) = fades {
            let _: (Option<f32>, f32) = appear(ctx, layer, (fades, None), age);
        }
        if let Some(gone) = moves.and_then(|moves| gone_by(ctx, moves, age)) {
            let offset = Vec2::new(0.0, (1.0 - gone.clamp(0.0, 1.0)) * rise);
            let middle = egui::AreaState::load(ctx, layer.id).map(|area| area.rect().center());
            let size = middle.zip(dialog_scale(r, gone));
            ctx.transform_layer_shapes_after_rounding(layer, grown(size, offset));
        }
    }
}

/// The milliseconds from the pass `layer`, an area's, appeared in to half a frame after `now`, as
/// egui counts an area's age for its own fade (`egui-0.38.0/src/containers/area.rs`,
/// `Prepared::content_ui`).
fn age_of(ctx: &Context, layer: LayerId, now: f64) -> Option<f64> {
    let since =
        egui::AreaState::load(ctx, layer.id).and_then(|area| area.last_became_visible_at)?;
    let half_a_frame = f64::from(ctx.input(|i| i.predicted_dt)) / 2.0;
    Some(ms_between(since, now + half_a_frame))
}

/// How far `motion` has gone `age` milliseconds after it began, past 1 where its curve
/// overshoots, the next frame asked for; `None` once it is over.
fn gone_by(ctx: &Context, motion: Motion, age: f64) -> Option<f32> {
    if motion.is_over(age) {
        return None;
    }
    ctx.request_repaint();
    Some(motion.gone(age))
}

/// `layer`, an area's that appeared `age` milliseconds ago ([`age_of`]), at the opacity
/// `entrance` gives it where that is below egui's own, which its shapes already have: egui's
/// `Area` fades it in by `quadratic_out` over `Style::animation_time`
/// (`egui-0.38.0/src/containers/area.rs`, `Prepared::content_ui`). One that was `turned` round at
/// an opacity on its way out goes on from there, also where that is above egui's, its shapes'
/// colours raised again, in the steps of their 8 bits. How far `entrance` has gone, as
/// [`gone_by`] says, and the opacity it is drawn at.
fn appear(
    ctx: &Context,
    layer: LayerId,
    (entrance, turned): (Motion, Option<f32>),
    age: f64,
) -> (Option<f32>, f32) {
    let gone = gone_by(ctx, entrance, age);
    let egui_s = eguis_fade(ctx, age);
    let wanted = match (gone.map(|gone| gone.clamp(0.0, 1.0)), turned) {
        (Some(gone), Some(from)) => from + (1.0 - from) * gone,
        (Some(gone), None) => gone.min(egui_s),
        // arrived
        (None, Some(_)) => 1.0,
        (None, None) => egui_s,
    };
    if egui_s <= 0.0 || wanted == egui_s {
        return (gone, egui_s);
    }
    dim_layer(ctx, layer, ShapeIdx(0), wanted / egui_s);
    (gone, wanted)
}

/// The opacity egui's own fade gives an area that appeared `age` milliseconds ago.
fn eguis_fade(ctx: &Context, age: f64) -> f32 {
    let animation_time = f64::from(Arc::clone(&ctx.global_style()).animation_time) * 1000.0;
    if animation_time > 0.0 {
        egui::emath::easing::quadratic_out((age / animation_time).min(1.0) as f32)
    } else {
        1.0
    }
}

/// `layer`, an area's that appeared `age` milliseconds ago, at its whole opacity in egui's own
/// fade too: a popup the theme shows at once, or one that unrolls and fades in by no transition.
fn unfade(ctx: &Context, layer: LayerId, age: f64) {
    let egui_s = eguis_fade(ctx, age);
    if egui_s > 0.0 && egui_s < 1.0 {
        dim_layer(ctx, layer, ShapeIdx(0), 1.0 / egui_s);
    }
}

#[cfg(test)]
mod tests;
