//! A menu taller than the window, scrolled by its scrollers under `menu.interaction` `QMenu` as
//! a `QMenu` scrolls one (kde-more.md K823, K1005, K1090 to K1092): [`scrolled`].

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    IconStated, MarkShape, PartStyle, ResolvedTheme, WidgetState,
};
use native_theme_egui::{ThemeAtlas, fill_of};

use crate::{keyboard, marks, reads, scope};

/// How far short of an edge a row's edge still counts as at it: egui's layout grid, which rows'
/// places are on (`emath::GUI_ROUNDING`).
const EDGE: f32 = egui::emath::GUI_ROUNDING;

/// How much less than the window's height a menu cut to it is: one point (kde-more.md K1005:
/// 599 high on a 600 high screen at 1, 299 on 300 at 2).
const SHORT_OF_SCREEN: f32 = 1.0;

/// The tag of the `Ui` the rows of a scrolled menu are laid in, valued with the id its kept
/// state and its rows' record are under: a row finds it in its `UiStack` ([`record`]).
const TAG: &str = "native_theme_egui_widgets::menu::scrolled";

/// The scrollers' look, from `menu.scroller` and `menu.scroller_arrow`.
#[derive(Clone, Debug)]
struct Look {
    /// A scroller's height: `menu.scroller`'s `min_size[1]`.
    height: f32,
    /// What a scroller covers the rows under it with: `menu.scroller`'s fill where it states
    /// one, else the panel's, the menu's ground (K1005: no fill of its own, the rows' text
    /// clipped under it).
    ground: egui::Color32,
    /// The arrow: `marks.arrow`, where the theme states it in a shape the crate draws.
    mark: Option<MarkShape>,
    /// The arrow's size, where `menu.scroller_arrow` states it.
    size: Option<f32>,
    /// The arrow's pen, where `menu.scroller_arrow` states it.
    pen: Option<f32>,
    /// The arrow's colour, where `menu.scroller_arrow` states it.
    colour: Option<egui::Color32>,
    /// How often the pointer resting on a scroller scrolls the rows a step
    /// (`menu.scroll_step_ms`), in seconds; `None`, never.
    step_every: Option<f64>,
}

impl Look {
    /// The scrollers of a menu under `r`, where it states `menu.interaction` `QMenu`,
    /// `menu.scroller`'s height and the ground it shows, its own fill or the panel's, opaque;
    /// else `None`, and the menu scrolls in egui's own area with its scroll bar.
    fn of(r: &ResolvedTheme) -> Option<Self> {
        if !super::q_menu(r) {
            return None;
        }
        let part = r.menu.scroller(WidgetState::NONE);
        let height = part.min_size[1]
            .and_then(scope::length)
            .filter(|height| *height > 0.0)?;
        let fill = |part: &PartStyle, home: &'static str| fill_of(part, home).ok().flatten();
        let ground = fill(&part, "menu.scroller(NONE).fill")
            .filter(|fill| fill.a() > 0)
            .or_else(|| fill(&r.menu.panel(WidgetState::NONE), "menu.panel(NONE).fill"))
            .filter(|fill| fill.a() == u8::MAX)?;
        let arrow = r.menu.scroller_arrow(WidgetState::NONE);
        Some(Self {
            height,
            ground,
            mark: r.marks.arrow.clone().filter(marks::known),
            size: arrow
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow.size)
                .and_then(scope::length),
            pen: arrow
                .stated
                .contains(IconStated::STROKE_WIDTH)
                .then_some(arrow.stroke_width)
                .flatten()
                .and_then(scope::length),
            colour: reads::icon(&arrow),
            step_every: (r.menu.scroll_step_ms)
                .filter(|ms| *ms > 0)
                .map(|ms| std::time::Duration::from_millis(u64::from(ms)).as_secs_f64()),
        })
    }

    /// The scroller at the top (`up`) or the bottom of `view`: the menu's ground over the rows
    /// under it, the view's width wide and the scroller's height high, and the arrow centred in
    /// it, pointing the way it scrolls, `marks.arrow` at the arrow's size and pen, else the
    /// crate's chevron, in the arrow's colour, else the text's; a size or a pen the theme does
    /// not state is egui's (`Spacing::icon_width`, the non-interactive widgets' pen).
    fn paint(&self, ui: &egui::Ui, view: egui::Rect, up: bool) -> egui::Rect {
        let rect = if up {
            egui::Rect::from_min_max(view.min, egui::pos2(view.right(), view.top() + self.height))
        } else {
            egui::Rect::from_min_max(
                egui::pos2(view.left(), view.bottom() - self.height),
                view.max,
            )
        };
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, egui::CornerRadius::ZERO, self.ground);
        let side = self.size.unwrap_or(ui.spacing().icon_width);
        let square = egui::Rect::from_center_size(rect.center(), egui::vec2(side, side));
        let colour = self.colour.unwrap_or_else(|| ui.visuals().text_color());
        let pen = self
            .pen
            .unwrap_or(ui.visuals().widgets.noninteractive.fg_stroke.width);
        let stroke = egui::Stroke::new(pen, colour);
        let turn = if up { std::f32::consts::PI } else { 0.0 };
        let shape = self
            .mark
            .as_ref()
            .and_then(|mark| marks::shape(ui.ctx(), square, mark, turn, stroke))
            .unwrap_or_else(|| marks::chevron(square, turn, stroke));
        painter.add(shape);
        rect
    }
}

/// One row of a scrolled menu as a pass laid it: its id, its top and bottom from the first
/// row's top, and whether it takes the highlight (an enabled item; a separator or a section
/// takes none).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    id: egui::Id,
    top: f32,
    bottom: f32,
    enabled: bool,
}

/// What a scrolled menu keeps from pass to pass.
#[derive(Clone, Debug, Default)]
struct Kept {
    /// How far the rows are scrolled.
    offset: f32,
    /// The rows' height as the last pass laid them.
    natural: Option<f32>,
    /// The rows' view as the last pass placed it.
    view: Option<egui::Rect>,
    /// The rows as the last pass laid them.
    rows: Vec<Span>,
    /// The scroller the pointer rests on, the bottom one (`true`) or the top one, since when,
    /// and the steps it has made.
    hover: Option<(bool, f64, u32)>,
    /// The wheel's turn short of a whole notch.
    turned: f32,
    /// The widget in focus as the last pass laid the rows.
    focused: Option<egui::Id>,
    /// Whether the last pass had a key pressed: egui moves the focus for an arrow key at the
    /// pass's end, so the row it reaches is known at the next.
    keyed: bool,
    /// The pass the menu was last laid in (`Context::cumulative_pass_nr`): a pass between it and
    /// this one laid no menu, which was closed, and opens again at its top.
    pass: u64,
    /// The point egui's popup memory opened the menu at (`Popup::position_of_id`), a context
    /// menu's: another one is the menu closed and opened again in one pass, as a second right
    /// click elsewhere does, which opens at its top too.
    opened_at: Option<egui::Pos2>,
}

impl Kept {
    /// What a menu opened anew keeps of the last time it was open: its rows and their height,
    /// its scroll, its view, its scrollers' clock, the wheel's turn and its keys left behind.
    fn reopened(self) -> Self {
        Self {
            natural: self.natural,
            rows: self.rows,
            ..Self::default()
        }
    }
}

/// The rows a pass lays, recorded as each is drawn ([`record`]).
#[derive(Clone, Debug, Default)]
struct Laid(Vec<(egui::Id, egui::Rect, bool)>);

/// How far a key asked the rows in egui's area to be scrolled, for the next pass to lay them.
#[derive(Clone, Copy, Debug, Default)]
struct Asked(f32);

/// The id the state of the [`scrolled`] menu is kept under in whose rows `ui` lies.
fn key_of(ui: &egui::Ui) -> Option<egui::Id> {
    ui.stack()
        .iter()
        .find_map(|frame| frame.tags().get_downcast::<egui::Id>(TAG).copied())
}

/// Scrolls GTK's menu whose row lies in `ui` by the keys among `keys`, where it is longer than its
/// window: End to its end and Home to its start, Page Down and Page Up by `menu.page_scroll` of
/// what shows, where the theme states it. The current row stays (GN-89.15).
///
/// The rows are laid there by the next pass ([`Asked`]): egui's area lays its rows before it takes
/// up what `Ui::scroll_with_delta` asked for, a pass late, and asks for no pass that would show it.
pub(super) fn by_keys(ui: &egui::Ui, keys: &[egui::Event]) {
    let Some(key) = key_of(ui) else {
        return;
    };
    let kept = ui.data(|d| d.get_temp::<Kept>(key));
    let Some((kept, view, natural)) =
        kept.and_then(|kept| Some((kept.offset, kept.view?.height(), kept.natural?)))
    else {
        return;
    };
    let page = ThemeAtlas::from_ctx(ui.ctx())
        .and_then(|atlas| atlas.resolved(ui.ctx())?.menu.page_scroll)
        .and_then(scope::length)
        .map(|part| part * view);
    let to = [
        (egui::Key::Home, Some(0.0)),
        (egui::Key::End, Some(natural)),
        (egui::Key::PageUp, page.map(|page| kept - page)),
        (egui::Key::PageDown, page.map(|page| kept + page)),
    ]
    .into_iter()
    .find(|(key, _)| keyboard::presses(keys, *key));
    if let Some((_, Some(to))) = to {
        let to = to.clamp(0.0, (natural - view).max(0.0));
        ui.data_mut(|d| d.insert_temp(key, Asked(to)));
        ui.request_repaint();
    }
}

/// Records a row of a menu drawn in `ui`, at `rect`, `enabled` or not, where `ui` lies in the
/// rows of a [`scrolled`] menu: the steps of its scrollers and keys go by them.
pub(super) fn record(ui: &egui::Ui, id: egui::Id, rect: egui::Rect, enabled: bool) {
    let Some(key) = key_of(ui) else {
        return;
    };
    ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_default::<Laid>(key)
            .0
            .push((id, rect, enabled));
    });
}

/// Lays the rows `add` adds to a menu, in the `Ui` of the menu's popup, so that a menu taller
/// than the window scrolls.
///
/// Where the theme states `menu.interaction` `QMenu` and `menu.scroller`'s height (kde-breeze),
/// as a `QMenu` scrolls (kde-more.md K823, K1005, K1090 to K1092): the menu is cut to one point
/// less than the window's height (K1005: 599 high on a 600 high screen), the rows scroll with no
/// bar, the top scroller shown once they have scrolled and the bottom one until they reach their
/// end, each `menu.scroller`'s height high at the rows' view's edge inside the panel's margin,
/// covering the rows under it with the menu's ground (`menu.scroller`'s fill, else the
/// panel's), the arrow (`marks.arrow` at `menu.scroller_arrow`'s size, pen and colour) centred
/// in it. A step brings the next hidden row's edge to the scroller's height from the menu's
/// outer edge, the panel's margin not counted (K1005: a row then ends 10 above the menu's
/// bottom edge), the first step only as far as that line; the pointer resting on a scroller
/// scrolls a step every `menu.scroll_step_ms` (none where the theme states none), and a wheel notch a step (a wheel that turns by points, a
/// touchpad's, scrolls by its points, not measured); a press on a scroller goes to no row. A
/// key that moves the highlight to a row past the view (Down, Up, Home, End) scrolls it to
/// that line (K1092); Page Down makes the row under the bottom scroller's first pixel row the
/// highlighted one and scrolls its top to the scroller's height under the menu's outer top
/// edge, or to that edge where the rows were not scrolled, Page Up the mirror (K1090, K1091);
/// with no row highlighted they do nothing. A menu opened anew, after a pass that laid it not
/// or at another point than egui's popup memory kept for it (a context menu opened again by a
/// right click elsewhere), opens at its top, its scroll and its scrollers' clock left behind (K1005, K1090: item 0 at
/// the top of a fresh popup). The rows the steps go by are those of this crate's menu
/// ([`Item`](super::Item), [`SubMenu`](super::SubMenu), [`separator`](super::separator) and
/// [`section`](super::section)), each of which records itself; where the last pass recorded
/// none (a menu of egui's own buttons alone), the menu scrolls in egui's own `ScrollArea`, as
/// where the theme states no such scrollers or no atlas is installed: a menu taller than the
/// window is as high as it, its scroll bar shown beside the rows, in a room of its own. Where the
/// theme states `GtkPopoverMenu` Home, End and the page keys scroll it there, the current row left
/// as it is (GN-89.15). A menu that fits is laid as it is.
pub fn scrolled<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let add = |ui: &mut egui::Ui| keyboard::apart(&ctx, || add(ui));
    keyboard::given(&ctx, || with_its_keys(ui, add))
}

/// [`scrolled`], the menu's keys in the input ([`keyboard::given`]).
fn with_its_keys<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let look = atlas
        .as_ref()
        .and_then(|atlas| atlas.resolved(ui.ctx()))
        .and_then(Look::of);
    let key = ui.scope_id().with(TAG);
    let now = ui.ctx().cumulative_pass_nr();
    let mut kept = ui
        .ctx()
        .data(|d| d.get_temp::<Kept>(key))
        .unwrap_or_default();
    // a pass between the last one that laid the menu and this one, or the menu opened at
    // another point: the menu was closed
    let opened_at = egui::Popup::position_of_id(ui.ctx(), ui.layer_id().id);
    let mut asked = ui.ctx().data_mut(|d| d.remove_temp::<Asked>(key));
    if kept.pass.saturating_add(1) < now || kept.opened_at != opened_at {
        kept = kept.reopened();
        asked = None;
    }
    kept.pass = now;
    kept.opened_at = opened_at;
    ui.ctx().data_mut(|d| d.remove::<Laid>(key));
    let tagged = egui::UiBuilder::new()
        .ui_stack_info(egui::UiStackInfo::new(egui::UiKind::GenericArea).with_tag_value(TAG, key));
    let look = look.filter(|_| !kept.rows.is_empty() || kept.natural.is_none());
    let margin = egui::Frame::menu(ui.style()).total_margin();
    let mut room = ui.ctx().content_rect().height() - margin.sum().y;
    if look.is_some() {
        room -= SHORT_OF_SCREEN;
    }
    let room = room.max(0.0);
    scope::stated_edge_fade(ui);
    let Some(look) = look else {
        let mut area = egui::ScrollArea::vertical()
            .id_salt(key)
            .max_height(room)
            // egui sizes a new popup in a room of its own (`Spacing::default_area_size`), which
            // the area would keep to
            .min_scrolled_height(room);
        if let Some(Asked(to)) = asked {
            area = area.vertical_scroll_offset(to);
        }
        let out = area.show(ui, |ui| ui.scope_builder(tagged, add));
        // that pass lays no scroll bar, so the room the bar takes is added to the rows' width,
        // which else would break to give it up; in whole pixels, to which the area rounds its
        // room, down too
        if ui.is_sizing_pass() {
            let bar = if out.content_size.y > room + EDGE {
                ui.spacing().scroll.allocated_width()
            } else {
                0.0
            };
            let scale = ui.pixels_per_point();
            ui.set_min_width(((out.content_size.x + bar) * scale).ceil() / scale);
        }
        let first = out.inner.response.rect.top();
        kept.offset = out.state.clamped_offset().y;
        kept.natural = Some(out.content_size.y);
        kept.view = Some(out.inner_rect);
        kept.rows = laid_rows(ui, key, first);
        ui.ctx().data_mut(|d| d.insert_temp(key, kept));
        return out.inner.inner;
    };
    let Some(natural) = kept.natural.filter(|natural| *natural > room + EDGE) else {
        let inner = ui.scope_builder(tagged, add);
        let first = inner.response.rect.top();
        kept = Kept {
            natural: Some(inner.response.rect.height()),
            rows: laid_rows(ui, key, first),
            pass: now,
            opened_at,
            ..Kept::default()
        };
        ui.ctx().data_mut(|d| d.insert_temp(key, kept));
        return inner.inner;
    };
    let reach = Reach {
        height: look.height,
        margins: (margin.top, margin.bottom),
    };
    let end = (natural - room).max(0.0);
    kept.offset = kept.offset.clamp(0.0, end);
    let keyed = ui.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
    });
    let paged = page(ui, &mut kept, reach, (room, end));
    wheel(ui, &mut kept, reach, (room, end));
    hover(ui, &mut kept, &look, reach, (room, end));
    let out = egui::ScrollArea::vertical()
        .id_salt(key)
        .max_height(room)
        .min_scrolled_height(room)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .scroll_source(egui::scroll_area::ScrollSource::NONE)
        .vertical_scroll_offset(kept.offset)
        .show(ui, |ui| ui.scope_builder(tagged, add).inner);
    let view = out.inner_rect;
    let first = view.top() - kept.offset;
    kept.natural = Some(out.content_size.y);
    kept.view = Some(view);
    kept.rows = laid_rows(ui, key, first);
    for up in [true, false] {
        if shown(kept.offset, end, up) {
            let rect = look.paint(ui, view, up);
            // a press on a scroller goes to no row
            let _ = ui.interact(rect, key.with(up), egui::Sense::click());
        }
    }
    let focused = ui.memory(egui::Memory::focused);
    if (keyed || kept.keyed) && !paged && focused != kept.focused {
        reveal(ui, &mut kept, reach, (view.height(), end), focused);
    }
    kept.focused = focused;
    kept.keyed = keyed;
    ui.ctx().data_mut(|d| d.insert_temp(key, kept));
    out.inner
}

/// The rows the pass recorded under `key` ([`record`]), their places from `first`, the first
/// row's top.
fn laid_rows(ui: &egui::Ui, key: egui::Id, first: f32) -> Vec<Span> {
    ui.ctx()
        .data(|d| d.get_temp::<Laid>(key))
        .unwrap_or_default()
        .0
        .into_iter()
        .map(|(id, rect, enabled)| Span {
            id,
            top: rect.top() - first,
            bottom: rect.bottom() - first,
            enabled,
        })
        .collect()
}

/// A scrolled menu's scrollers as laid: their height and the panel's margin above and below
/// the rows' view (its padding and line).
#[derive(Clone, Copy, Debug)]
struct Reach {
    height: f32,
    margins: (f32, f32),
}

impl Reach {
    /// How far into the rows' view from its top edge (`up`) or its bottom one a row's edge
    /// stops at a step: the scroller's height from the menu's outer edge, so the panel's margin
    /// on that side not counted (kde-more.md K1005: the menu 599 high, its margin 4 and its
    /// scrollers 10, a row ends at y 589 and starts at y 10, its last or first 4 px under the
    /// scroller drawn at 585 to 595 or 4 to 14).
    fn of(self, up: bool) -> f32 {
        let (above, below) = self.margins;
        self.height - if up { above } else { below }
    }
}

/// The rows' scroll after a step from `scrolled`, down (`down`) or up, in a view `view` high
/// that scrolls `end` at most, the rows lying at `rows`, a row's edge stopping `reach` inside
/// the view's edge the step goes towards ([`Reach::of`]; kde-more.md K1005): down, the next row
/// whose bottom lies past that line, whole or in part, ends at it, the last row at the view's
/// end; up, the row whose top lies before it starts at it, the first row at the view's start.
/// Each step after the first moves a row, the first only as far as brings a row's edge to that
/// line (K1005: 24 at scale 1, 5 at 2 down; 1 at 1, 11 at 2 up).
fn step(rows: &[Span], scrolled: f32, (view, end): (f32, f32), reach: f32, down: bool) -> f32 {
    if down {
        let edge = scrolled + view - reach;
        let to = match rows.iter().find(|row| row.bottom > edge + EDGE) {
            Some(row) => row.bottom - (view - reach),
            None => end,
        };
        to.max(scrolled).min(end)
    } else {
        let edge = scrolled + reach;
        let to = match rows.iter().rev().find(|row| row.top < edge - EDGE) {
            Some(row) => row.top - reach,
            // the view's start, where no row lies before the line
            None => scrolled - edge,
        };
        to.min(scrolled).max(0.0)
    }
}

/// Whether rows scrolled `scrolled` of `end` show their top scroller (`up`) or their bottom
/// one: the top one once they have scrolled, the bottom one until they reach their end
/// (kde-more.md K1005).
fn shown(scrolled: f32, end: f32, up: bool) -> bool {
    if up {
        scrolled > EDGE
    } else {
        scrolled < end - EDGE
    }
}

/// Moves `kept`'s scroll a step down (`down`) or up ([`step`]); whether it moved.
fn step_kept(kept: &mut Kept, reach: Reach, (view, end): (f32, f32), down: bool) -> bool {
    let to = step(&kept.rows, kept.offset, (view, end), reach.of(!down), down);
    let moved = (to - kept.offset).abs() > f32::EPSILON;
    kept.offset = to;
    moved
}

/// The wheel turned over the rows' view: a step for each whole notch, the rest kept for the
/// next turn; a turn by points scrolls by them.
fn wheel(ui: &egui::Ui, kept: &mut Kept, reach: Reach, (view, end): (f32, f32)) {
    let Some(rect) = kept.view else {
        return;
    };
    let over = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|at| rect.contains(at));
    if !over {
        return;
    }
    let (notches, points) = ui.input(|i| {
        i.events
            .iter()
            .fold((0.0, 0.0), |(notches, points): (f32, f32), e| match e {
                egui::Event::MouseWheel { unit, delta, .. } => match unit {
                    egui::MouseWheelUnit::Point => (notches, points + delta.y),
                    egui::MouseWheelUnit::Line | egui::MouseWheelUnit::Page => {
                        (notches + delta.y, points)
                    }
                },
                _ => (notches, points),
            })
    });
    if !notches.is_finite() || !points.is_finite() {
        return;
    }
    kept.offset = (kept.offset - points).clamp(0.0, end);
    kept.turned += notches;
    let whole = kept.turned.trunc();
    kept.turned -= whole;
    // a turn towards the rows' start (a positive delta) scrolls up
    let down = whole < 0.0;
    let mut left = whole.abs();
    while left >= 1.0 {
        if !step_kept(kept, reach, (view, end), down) {
            break;
        }
        left -= 1.0;
    }
}

/// The pointer resting on a scroller shown at the last pass: a step every [`Look::step_every`]
/// from when it came there, and a pass asked for at the next.
fn hover(ui: &egui::Ui, kept: &mut Kept, look: &Look, reach: Reach, (view, end): (f32, f32)) {
    let on = kept.view.and_then(|rect| {
        let at = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|at| rect.contains(*at))?;
        if shown(kept.offset, end, true) && at.y < rect.top() + look.height {
            Some(false)
        } else if shown(kept.offset, end, false) && at.y >= rect.bottom() - look.height {
            Some(true)
        } else {
            None
        }
    });
    let Some((down, every)) = on.zip(look.step_every) else {
        kept.hover = None;
        return;
    };
    let now = ui.input(|i| i.time);
    let (since, mut done) = match kept.hover {
        Some((was, since, done)) if was == down => (since, done),
        _ => (now, 0),
    };
    let due = ((now - since) / every).floor();
    while f64::from(done) < due {
        if !step_kept(kept, reach, (view, end), down) {
            break;
        }
        done = done.saturating_add(1);
    }
    kept.hover = Some((down, since, done));
    let next = since + f64::from(done.saturating_add(1)) * every;
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64((next - now).max(0.0)));
}

/// Page Down or Page Up while a row of the rows laid last is highlighted (kde-more.md K1090,
/// K1091): the enabled row under the first pixel row of the bottom scroller (the last of the
/// top one) becomes the highlighted one, and the rows scroll until its top lies the scroller's
/// height under the menu's outer top edge, or on that edge where the rows were not scrolled
/// (its bottom to the scroller's height over the outer bottom edge, or to that edge where the
/// rows were at their end); clamped. A disabled row under that pixel row, a separator or a
/// section highlights nothing (not measured). Whether the key was taken.
fn page(ui: &egui::Ui, kept: &mut Kept, reach: Reach, (view, end): (f32, f32)) -> bool {
    let focused = ui.memory(egui::Memory::focused);
    if !focused.is_some_and(|id| kept.rows.iter().any(|row| row.id == id)) {
        return false;
    }
    let pressed = |key| ui.input(|i| i.modifiers.is_none() && i.key_pressed(key));
    let (forward, key) = if pressed(egui::Key::PageDown) {
        (true, egui::Key::PageDown)
    } else if pressed(egui::Key::PageUp) {
        (false, egui::Key::PageUp)
    } else {
        return false;
    };
    ui.ctx()
        .input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
    let (above, below) = reach.margins;
    // the middle of the pixel row, from the view's top
    let line = if forward {
        view - reach.of(false) + 0.5
    } else {
        reach.of(true) - 0.5
    };
    let at = kept.offset + line;
    let Some(row) = kept
        .rows
        .iter()
        .find(|row| row.enabled && row.top <= at && at < row.bottom)
        .copied()
    else {
        return true;
    };
    let to = if forward {
        let from_top = if shown(kept.offset, end, true) {
            reach.of(true)
        } else {
            -above
        };
        row.top - from_top
    } else {
        let to_bottom = if shown(kept.offset, end, false) {
            view - reach.of(false)
        } else {
            view + below
        };
        row.bottom - to_bottom
    };
    kept.offset = to.clamp(0.0, end);
    ui.memory_mut(|m| m.request_focus(row.id));
    true
}

/// The row `focused` a key highlighted, brought into view: past the view's top or bottom, to
/// where a scroller's step leaves a row ([`Reach::of`]; kde-more.md K1005, K1092: Down past the
/// last row shown moves 24 the first time at 1), clamped at the rows' ends.
fn reveal(
    ui: &egui::Ui,
    kept: &mut Kept,
    reach: Reach,
    (view, end): (f32, f32),
    focused: Option<egui::Id>,
) {
    let Some(row) = focused.and_then(|id| kept.rows.iter().find(|row| row.id == id).copied())
    else {
        return;
    };
    let (top, bottom) = (row.top - kept.offset, row.bottom - kept.offset);
    let (view_top, view_bottom) = (reach.of(true), view - reach.of(false));
    let by = if top < view_top {
        top - view_top
    } else if bottom > view_bottom {
        bottom - view_bottom
    } else {
        return;
    };
    kept.offset = (kept.offset + by).clamp(0.0, end);
    ui.ctx().request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_theme_egui::native_theme::{Preset, Theme, ThemeContext};

    /// Core round 88: kde-breeze states `menu.scroller_arrow`'s pen (K42), which the scrollers'
    /// arrow is drawn with, light and dark.
    #[test]
    fn the_scroller_arrow_takes_the_stated_pen() -> Result<(), String> {
        let theme = Theme::preset(Preset::KdeBreeze);
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = theme.resolve(&context);
            let arrow = r.menu.scroller_arrow(WidgetState::NONE);
            assert!(
                arrow.stated.contains(IconStated::STROKE_WIDTH),
                "the pen stated"
            );
            let stated = arrow.stroke_width.and_then(scope::length);
            assert!(stated.is_some(), "a pen to draw with");
            let look = Look::of(&r).ok_or("no scrollers under kde-breeze")?;
            assert_eq!(look.pen, stated, "the arrow's pen");
        }
        Ok(())
    }
}
