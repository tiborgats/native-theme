//! The 0.8.3 spec's E3: a widget's tooltip in the theme's frame and style ([`native_tooltip`],
//! [`NativeThemeResponseExt::on_native_hover_text`]), opened and closed at the theme's times
//! (`timings.tooltip_*`).

use native_theme::{TooltipDismissal, TooltipReshowFrom};

use crate::plugin::window_active;
use crate::{Role, RoleVariant, Surface, ThemeAtlas};

mod sealed {
    pub trait Sealed {}
    impl Sealed for egui::Response {}
}

/// A tooltip on an [`egui::Response`] in the theme's frame, style and times.
///
/// **Invariant, as [`NativeThemeUiExt`](crate::NativeThemeUiExt)'s:** a method name added here
/// must exist on no `egui::Response`.
pub trait NativeThemeResponseExt: sealed::Sealed {
    /// `text` as the widget's tooltip: [`native_tooltip`] showing a label of `text`, as
    /// `Response::on_hover_text` shows one, and, as it does, the widget's accessible
    /// description, and its name where it has none (an icon-only button). Where the theme states how long a tooltip stays
    /// (`timings.tooltip_hide_ms`), a long text stays longer, by `timings.tooltip_hide_per_char`
    /// for each character beyond its first ones
    /// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K82), a character being a UTF-16 code unit of the text.
    #[must_use]
    fn on_native_hover_text(self, text: impl Into<egui::WidgetText>) -> Self;
}

impl NativeThemeResponseExt for egui::Response {
    fn on_native_hover_text(self, text: impl Into<egui::WidgetText>) -> Self {
        let _ = hover_text(&self, text.into());
        self
    }
}

/// [`NativeThemeResponseExt::on_native_hover_text`]: the tooltip's label, where it showed.
fn hover_text(
    response: &egui::Response,
    text: egui::WidgetText,
) -> Option<egui::InnerResponse<egui::Response>> {
    describe(response, text.text());
    let units = text.text().encode_utf16().count() as u64;
    let longer = timings(&response.ctx)
        .and_then(|t| t.per_char)
        .map(|(ms, after)| {
            let over = units.saturating_sub(u64::from(after));
            std::time::Duration::from_millis(u64::from(ms).saturating_mul(over)).as_secs_f64()
        });
    tooltip(response, longer).show(|ui| ui.add(egui::Label::new(text)))
}

/// The tooltip's `text` as the accessible description of the widget of `response`, and as its
/// name where it has none (an icon-only button), as egui's `Response::on_hover_text` does
/// (`egui-0.38.0/src/response.rs`, `describe_for_accessibility`, which is private): only for a
/// widget that has a node already; a label, a widget named by another and a description given
/// before are kept.
fn describe(response: &egui::Response, text: &str) {
    let ctx = &response.ctx;
    if !ctx.has_accesskit_node(response.id) {
        return;
    }
    ctx.accesskit_node_builder(response.id, |node| {
        if node.description().is_none() {
            node.set_description(text);
        }
        if node.role() != egui::accesskit::Role::Label
            && node.labelled_by().is_empty()
            && node.label().is_none_or(str::is_empty)
        {
            node.set_label(text);
        }
    });
}

/// egui's tooltip of the widget `response` (`egui::Tooltip::for_widget`), in the theme's
/// `Surface::Tooltip` frame and `Role::Tooltip` style, open where the widget is enabled,
/// `Tooltip::should_show_tooltip` allows it and the theme's times do:
///
/// - *The first tooltip* waits `timings.tooltip_show_ms` after the pointer's last movement,
///   egui's `tooltip_delay`, which the base style holds. egui counts a movement until its
///   velocity over the last 0.1 s is zero, so that passes right after it (an animation's) hold
///   the tooltip back by up to 0.1 s.
/// - *The next one*, within `timings.tooltip_reshow_ms` of the moment the last tooltip was
///   shown (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K98), waits `timings.tooltip_reshow_delay_ms` after the
///   pointer's last movement (K82); after that window, the whole `tooltip_show_ms` again. egui
///   shows the next one at once within its grace time, counted from the last pass a tooltip
///   showed: the base style writes `tooltip_reshow_ms` there, so that its window holds this one.
///   Which of the two it is stands from that movement on. Where `timings.tooltip_reshow_from` is
///   `Closed` the window counts from the moment the last one closed and cannot run out while one
///   stands; egui's may then end before the wait does, and is not what ends it.
/// - *It stays* `timings.tooltip_hide_ms` (K82), then closes until the pointer has left the
///   widget; a click or the wheel closes it at once. When the pointer leaves the widget it stays
///   `timings.tooltip_linger_ms` (K98) longer, until the next widget's tooltip is due, which
///   then opens in the pass after.
/// - *Where `tooltip.dismissal` is `QToolTip`* (kde-breeze; K98, K930, K931), a change of focus
///   closes it at once too; the window no longer being the active one closes it at once and
///   ends a wait, and in a window that is the active one again the pointer's first movement
///   starts the next wait; a key, a modifier alone too, ends a wait until the pointer moves, and
///   leaves an open one (K1284, K930); a click, a key, the wheel or a change of focus ends the
///   time the next one comes sooner in. With no dismissal stated, none of these: egui's own
///   hides a tooltip after a click or a scroll alone.
/// - *Of nested widgets* with tooltips the innermost under the pointer has its own, and its
///   container's does not stand in for it once its time is over.
///
/// A time the theme leaves unstated is egui's own: its delay and grace, no closing by time and
/// none after the pointer has left. Without an atlas it is egui's `Tooltip::for_enabled`.
/// Each wait asks egui for a pass at its end (`Context::request_repaint_after_secs`).
#[must_use]
pub fn native_tooltip<'a>(response: &egui::Response) -> egui::Tooltip<'a> {
    tooltip(response, None)
}

/// [`native_tooltip`], staying `longer` seconds beyond `tooltip_hide_ms` where given.
fn tooltip<'a>(response: &egui::Response, longer: Option<f64>) -> egui::Tooltip<'a> {
    let ctx = &response.ctx;
    let Some(atlas) = ThemeAtlas::from_ctx(ctx) else {
        return egui::Tooltip::for_enabled(response);
    };
    let open = open(response, timings(ctx), longer);
    let mut tooltip = egui::Tooltip::for_widget(response);
    let modifier = atlas.role_modifier_in(
        ctx.theme(),
        window_active(ctx),
        Role::Tooltip,
        RoleVariant::Normal,
    );
    tooltip.popup = tooltip
        .popup
        .frame(atlas.styles(ctx).frame(Surface::Tooltip))
        .style(modifier)
        .open(open);
    tooltip
}

/// The theme's tooltip times, in seconds: `None` for each it leaves unstated.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Times {
    show: Option<f64>,
    reshow: Option<f64>,
    /// Whether `tooltip_reshow_from` counts `reshow` from the last tooltip's closing.
    from_closing: bool,
    reshow_delay: Option<f64>,
    hide: Option<f64>,
    linger: Option<f64>,
    /// `tooltip_hide_per_char`: milliseconds a character, and the characters that add none.
    per_char: Option<(u32, u32)>,
    /// Whether `tooltip.dismissal` states `QToolTip`'s (K98, K930, K931, K1284): the window going
    /// inactive and a change of the focus close it, a key ends a wait, and a key, a click, the
    /// wheel or a change of the focus end the time the next one comes sooner in.
    qt_dismissal: bool,
}

impl Times {
    /// Whether the theme states no time of a tooltip's: egui's own then.
    fn none(self) -> bool {
        self.show.is_none()
            && self.reshow.is_none()
            && self.reshow_delay.is_none()
            && self.hide.is_none()
            && self.linger.is_none()
    }
}

/// `ms` milliseconds in seconds.
fn seconds(ms: u32) -> f64 {
    std::time::Duration::from_millis(u64::from(ms)).as_secs_f64()
}

/// The installed theme's tooltip times, in the scheme egui draws; `None` without an atlas.
fn timings(ctx: &egui::Context) -> Option<Times> {
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    let r = atlas.resolved(ctx)?;
    let t = &r.timings;
    Some(Times {
        qt_dismissal: r.tooltip.dismissal == Some(TooltipDismissal::QToolTip),
        show: t.tooltip_show_ms.map(seconds),
        reshow: t.tooltip_reshow_ms.map(seconds),
        from_closing: t.tooltip_reshow_from == Some(TooltipReshowFrom::Closed),
        reshow_delay: t.tooltip_reshow_delay_ms.map(seconds),
        hide: t.tooltip_hide_ms.map(seconds),
        linger: t.tooltip_linger_ms.map(seconds),
        per_char: t.tooltip_hide_per_char.map(|c| (c.ms, c.after_chars)),
    })
}

/// The tooltips of a context: the one open, and what the next one waits for.
#[derive(Clone, Debug, Default)]
struct Shown {
    /// The widget whose tooltip is open.
    widget: Option<egui::Id>,
    /// The last pass (`Context::cumulative_pass_nr`) that widget asked for its tooltip in: a
    /// widget drawn no more asks no more, and its tooltip is closed once a pass has gone by
    /// without its call.
    asked_in: u64,
    /// The time of that pass.
    asked_at: f64,
    /// The last pass the pointer's position changed in, which the waits count from: the
    /// pointer rests `tooltip_reshow_delay_ms` on the next widget
    /// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K97). egui's `PointerState::time_since_last_movement` counts from the last pass its
    /// velocity over the last 0.1 s was not zero, up to 0.1 s after it stopped: it is read only
    /// before the first change seen.
    moved_at: Option<f64>,
    /// When it opened.
    shown_at: f64,
    /// When the last tooltip opened, or closed where the theme counts from there
    /// ([`Times::from_closing`]): the start of the window the next one opens sooner in.
    last_shown_at: Option<f64>,
    /// When the pointer left the widget whose tooltip lingers.
    left_at: Option<f64>,
    /// The focused widget when it opened.
    focus: Option<egui::Id>,
    /// How long it stays.
    stays: Option<f64>,
    /// A widget whose tooltip is due while this one lingers.
    asking: Option<egui::Id>,
    /// The widget whose due tooltip closed the lingering one: it opens in the next of its
    /// calls, which egui would refuse for the pass after one that showed another tooltip in its
    /// layer (`Tooltip::should_show_tooltip`).
    handover: Option<egui::Id>,
    /// A widget whose tooltip closed while the pointer was on it, by time, a click, the wheel or
    /// the focus: not again until the pointer leaves it; and the last pass it asked in.
    hidden: Option<(egui::Id, u64)>,
    /// The window was not the active one, and the pointer has not moved in it since it is again,
    /// or a key came since the pointer moved: no tooltip comes before it moves.
    asleep: bool,
    /// The pointer was not in the window in the last pass.
    away: bool,
    /// The last pass the pointer came into the window in, which is a movement too, though egui's
    /// `PointerState::delta` is zero then.
    came_in: Option<u64>,
}

impl Shown {
    /// The open tooltip closes at `at`, where the window of the next one starts anew with
    /// `times.from_closing`, unless it was ended.
    fn close(&mut self, times: Times, at: f64) {
        self.widget = None;
        self.left_at = None;
        if times.from_closing && self.last_shown_at.is_some() {
            self.last_shown_at = Some(at);
        }
    }
}

/// Where [`Shown`] is kept, for each window its own: each has its passes and its focus.
fn key(ctx: &egui::Context) -> egui::Id {
    egui::Id::unique(("native_theme_egui::tooltip::Shown", ctx.viewport_id()))
}

/// Whether `elapsed` seconds have reached `wait`, both rounded to the microsecond, as a
/// difference of a clock's seconds is not exact (`0.4 - 0.1` is below `0.3`) and egui gives
/// the time since the pointer moved in an `f32` (`PointerState::time_since_last_movement`).
fn reached(elapsed: f64, wait: f64) -> bool {
    let micros = |secs: f64| (secs * 1e6).round();
    micros(elapsed) >= micros(wait)
}

/// A key of this pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typed {
    /// The pointer moved after it.
    BeforeAMove,
    /// The pointer has not moved since.
    AtRest,
}

/// Whether a key came in this pass, in which the pointer `moved` or not: a modifier alone too,
/// one egui has no `Key` for, which gives its text alone, and one that was consumed, which
/// `RawInput::events` holds still.
fn typed(ctx: &egui::Context, moved: bool) -> Option<Typed> {
    let is_key = |e: &egui::Event| match e {
        egui::Event::Key { pressed, .. } => *pressed,
        egui::Event::ModifiersChanged(held) => held.any(),
        // egui-winit sends these in place of their shortcuts' keys
        egui::Event::Copy
        | egui::Event::Cut
        | egui::Event::Paste(_)
        | egui::Event::PasteImage(_)
        | egui::Event::Text(_) => true,
        _ => false,
    };
    ctx.input(|i| {
        let events = &i.raw.events;
        let key = events.iter().rposition(is_key)?;
        let last_move = events
            .iter()
            .rposition(|e| matches!(e, egui::Event::PointerMoved(_)));
        Some(if moved && last_move > Some(key) {
            Typed::BeforeAMove
        } else {
            Typed::AtRest
        })
    })
}

/// Whether egui shows the tooltip of `response` once its grace time cannot run out
/// (`egui-0.38.1/src/containers/tooltip.rs`, `Tooltip::should_show_tooltip`): each of its refusals
/// but the wait for the first tooltip. egui reads the time from the context's style alone, which
/// holds a wider one for the question and is then the same again.
fn shown_within_grace(response: &egui::Response) -> bool {
    let ctx = &response.ctx;
    let own = ctx.global_style();
    let mut asking = egui::Style::clone(&own);
    asking.interaction.tooltip_grace_time = f32::INFINITY;
    ctx.set_global_style(asking);
    let shown = egui::Tooltip::should_show_tooltip(response, true);
    ctx.set_global_style(own);
    shown
}

/// How long a tooltip stays: `hide`, and `longer` beyond it where given; `None` where the theme
/// states no `hide`, which `longer` is read only with.
fn stays(hide: Option<f64>, longer: Option<f64>) -> Option<f64> {
    match (hide, longer) {
        (Some(hide), Some(longer)) => Some(hide + longer),
        (hide, _) => hide,
    }
}

/// Whether the tooltip of `response` is open in this pass ([`native_tooltip`]), staying
/// `longer` seconds beyond `tooltip_hide_ms` where given.
fn open(response: &egui::Response, times: Option<Times>, longer: Option<f64>) -> bool {
    let ctx = &response.ctx;
    let shown_by_egui = response.enabled() && egui::Tooltip::should_show_tooltip(response, true);
    let Some(times) = times.filter(|t| !t.none()) else {
        return shown_by_egui;
    };
    let id = response.id;
    let any = |is: fn(&egui::Event) -> bool| ctx.input(|i| i.events.iter().any(is));
    let (now, away, delta, since_egui, pressed, focused) = ctx.input(|i| {
        (
            i.time,
            i.pointer.latest_pos().is_none(),
            i.pointer.delta(),
            f64::from(i.pointer.time_since_last_movement()),
            i.pointer.any_pressed(),
            i.focused,
        )
    });
    // the window going inactive and the focus are `QToolTip`'s alone; a click and the wheel hide
    // egui's own tooltip too (`Tooltip::should_show_tooltip`)
    let qt = times.qt_dismissal;
    let left_window = qt && (!focused || any(|e| matches!(e, egui::Event::WindowFocused(false))));
    let interrupted =
        pressed || left_window || any(|e| matches!(e, egui::Event::MouseWheel { .. }));
    let focus = ctx.memory(|m| m.focused());
    let refocused = |s: &Shown| qt && focus != s.focus;
    let hovered = response.enabled() && response.hovered();
    // a container is not hovered while the pointer is on a widget in it
    let inside = hovered || (response.enabled() && response.container_contains_pointer());
    let pass = ctx.cumulative_pass_nr();
    let key = key(ctx);
    let mut s: Shown = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
    if s.away && !away {
        s.came_in = Some(pass);
    }
    s.away = away;
    let moved = delta != egui::Vec2::ZERO || s.came_in == Some(pass);
    let typed = typed(ctx, moved);
    if s.hidden.is_some_and(|(hidden, _)| hidden == id) {
        s.hidden = inside.then_some((id, pass));
    }
    if left_window || (qt && typed == Some(Typed::AtRest)) {
        s.asleep = true;
    } else if moved {
        s.asleep = false;
    }
    if s.widget.is_some() && s.asked_in.saturating_add(1) < pass {
        // the open tooltip's widget was not drawn in the last pass, this one or another: its
        // tooltip has been gone since about when it last asked, however long ago that was
        let asked_at = s.asked_at;
        s.close(times, asked_at);
        s.asking = None;
    }
    if s.widget == Some(id) {
        s.asked_in = pass;
        s.asked_at = now;
    }
    // a click, a key, the wheel or a change of focus or window ends the time the next tooltip
    // comes sooner in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K98)
    if qt && (interrupted || typed.is_some() || (s.widget.is_some() && refocused(&s))) {
        s.last_shown_at = None;
    }
    let moved_at = match s.moved_at {
        Some(at) if !moved => at,
        _ if moved => now,
        _ => now - since_egui,
    };
    s.moved_at = Some(moved_at);
    let still = now - moved_at;
    let wait = |secs: f64| ctx.request_repaint_after_secs(secs as f32);
    let close = |s: &mut Shown, hide: bool| {
        s.close(times, now);
        if hide {
            s.hidden = Some((id, pass));
        }
    };
    let open = if s.widget == Some(id) {
        let open_for = now - s.shown_at;
        if interrupted || refocused(&s) {
            close(&mut s, inside);
            false
        } else if hovered || (inside && shown_by_egui && s.asking.is_none()) {
            s.left_at = None;
            s.asking = None;
            match s.stays {
                Some(stays) if reached(open_for, stays) => {
                    close(&mut s, true);
                    false
                }
                Some(stays) => {
                    wait(stays - open_for);
                    true
                }
                None => true,
            }
        } else {
            match times.linger {
                Some(linger) => {
                    let left = *s.left_at.get_or_insert(now);
                    if let Some(next) = s.asking.filter(|next| *next != id) {
                        close(&mut s, false);
                        s.asking = None;
                        s.handover = Some(next);
                        ctx.request_repaint();
                        false
                    } else if reached(now - left, linger) {
                        close(&mut s, false);
                        false
                    } else {
                        wait(linger - (now - left));
                        true
                    }
                }
                None => {
                    close(&mut s, false);
                    false
                }
            }
        }
    } else {
        let other = s.widget.is_some_and(|w| w != id);
        let handed = s.handover == Some(id) && hovered && !interrupted;
        // while another lingers egui shows no second tooltip in its layer, and in the pass after
        // it closed: the pointer on this widget is what makes it due then
        // the pointer rests on this one, or on a widget in it, which asks before it, whose
        // tooltip's time is over: none stands in for that
        let closed = s
            .hidden
            .is_some_and(|(hidden, asked_in)| hidden == id || (!hovered && asked_in == pass));
        // which wait it is stands from the pointer's last movement on, as the wait does
        let soon = times
            .reshow
            .zip(s.last_shown_at)
            .is_some_and(|(window, at)| {
                (times.from_closing && other) || !reached(moved_at - at, window)
            });
        // from the closing on egui's grace time runs beside the window, and egui refuses a
        // tooltip whose wait ends after it: that refusal is not taken, its others are
        let sooner = soon
            && times.from_closing
            && hovered
            && !interrupted
            && !shown_by_egui
            && shown_within_grace(response);
        let due = !closed
            && !s.asleep
            && (shown_by_egui || handed || sooner || (other && hovered && !interrupted));
        let after = if soon { times.reshow_delay } else { times.show };
        let ready = match after {
            Some(after) if !reached(still, after) => {
                if due {
                    wait(after - still);
                }
                false
            }
            _ => true,
        };
        if due && ready && other {
            s.asking = Some(id);
            ctx.request_repaint();
            false
        } else if due && ready {
            s = Shown {
                moved_at: s.moved_at,
                widget: Some(id),
                asked_in: pass,
                asked_at: now,
                shown_at: now,
                last_shown_at: Some(now),
                left_at: None,
                focus,
                stays: stays(times.hide, longer),
                asking: None,
                handover: None,
                hidden: None,
                asleep: s.asleep,
                away: s.away,
                came_in: s.came_in,
            };
            true
        } else {
            if s.handover == Some(id) && !hovered {
                s.handover = None;
            }
            false
        }
    };
    ctx.data_mut(|d| d.insert_temp(key, s));
    open
}

#[cfg(test)]
mod tests;
