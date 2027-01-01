//! [`RadioButton`]: egui's radio button, painted and faded as the theme states.

use native_theme_egui::egui;
use native_theme_egui::native_theme::fonts::{MnemonicControlKind, MnemonicEffect};
use native_theme_egui::native_theme::{
    Direction, DotReveal, ResolvedTheme as NtResolvedTheme, WidgetState,
};
use native_theme_egui::{Role, ThemeAtlas};

use crate::contained::{self, Room};
use crate::fade::OwnParts;
use crate::indicator::{self, Indicator, Outline};
use crate::menu::mnemonic::{self, Keep, Marked};
use crate::parts::Parts;
use crate::{focus_line, keys, layers, look, reads, scope, text};

mod group;

/// egui's radio dot is a circle of radius `small_icon_rect.width() / 3.0`
/// (`egui/src/widgets/radio_button.rs:101`), `small_icon_rect` being `Spacing::icon_width_inner`
/// square (`egui/src/style.rs:477-478`): the divisor, egui's own.
pub(crate) const EGUI_DOT_DIVISOR: f32 = 3.0;

/// A radio button: egui's own in the `Role::Radio` scope, its circle and dot
/// changing between its states as the theme states.
///
/// **Tier W.** Wraps `egui::RadioButton` in the `Role::Radio` scope
/// (`Selected`, `Disabled`, or `SelectedDisabled` as appropriate), whose cell
/// holds what the theme states of `radio.*`: the circle's and the dot's sizes,
/// the fills and outlines at rest, hovered and pressed, the dot, the label and
/// its gap, and `radio.disabled_opacity` (a disabled radio is faded as one
/// widget over [`Self::backdrop`]). Layout, interaction, and accessibility
/// (`Role::RadioButton`) remain egui's.
///
/// Where the theme states how the circle changes between its states
/// (`radio.indicator`'s transition or fades, `checked_fill_alpha`,
/// `hover_line_over`), egui's circle and dot are made transparent and painted
/// here, in the passes [`FlagFades::indicator_passes`] gives: where the theme
/// states `radio.dot_reveal` `BreezeGrow` (K179), the dot grows and fades in as
/// the radio is chosen, and leaves the same way back; else it is there at once,
/// as egui draws it. Where
/// `radio.container` states a padding or a least size, the circle and the label
/// stand in it, as high as the label's stated line and the padding at least; else
/// they are laid out by egui's `RadioButton`, which has no such room. A focus line
/// under the label (`radio.container`'s `FocusKind::Underline`) is painted here
/// too, cut to the widget's rectangle, by the fades that part states; a ring stated on it
/// (`FocusKind::Ring`) is the connector's, round the whole widget in place of the circle's
/// (`radio.indicator`'s). From right to left
/// (`ThemeContext::direction`) the whole is mirrored, the circle at the right of its label
/// (kde-more.md K246).
///
/// [`FlagFades::indicator_passes`]: native_theme_egui::FlagFades::indicator_passes
///
/// Like egui's `RadioButton`, it holds no mutable state: check
/// `Response::clicked()` to update your selection.
///
/// With no atlas installed, it renders plain `egui::RadioButton`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct RadioButton {
    checked: bool,
    text: egui::WidgetText,
    enabled: bool,
    backdrop: Option<egui::Color32>,
    /// The label written with Qt's `&` marks, where it opted in ([`RadioButton::mnemonic`]).
    marked: Option<Marked>,
    group: Option<egui::Id>,
}

impl RadioButton {
    /// A radio button, `checked` or not, labelled `text`.
    pub fn new(checked: bool, text: impl Into<egui::WidgetText>) -> Self {
        Self {
            checked,
            text: text.into(),
            enabled: true,
            backdrop: None,
            marked: None,
            group: None,
        }
    }

    /// The group it is one of, named by the same `group` on each of its buttons. Where the theme
    /// states `button.interaction` `GtkButton` (gnome-rows.md GN-89.26), Right and Down on a
    /// focused button of a group then go to the next enabled one in the order they are laid, Left
    /// and Up to the one before, which takes the focus and is chosen: its `Response::clicked()`
    /// says so, as for a click. From right to left Right goes to the one before. Where it states
    /// `WinUiButton` the same but Right and Left, which go to the button that lies there, if one
    /// does (windows.md E144), with Ctrl held the focus moving alone, and Tab stops once in the
    /// group, at the chosen button. Under any other
    /// theme, and with no group named, the arrows move the focus alone, as egui moves it.
    pub fn group(mut self, group: egui::Id) -> Self {
        self.group = Some(group);
        self
    }

    /// A radio button, `checked` or not, labelled `label` written with Qt's mnemonics, as
    /// [`crate::menu::Item::mnemonic`] reads it: `&x` marks x, `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`, K599 to K602), shown with its marks stripped. Where
    /// the theme states a mode (`typography.mnemonic_underline`, kde-breeze), the marked character
    /// is underlined while the mode shows the line, one solid row in the label's colour at scale
    /// 1 and two at 2 (K627; Qt's band where the theme states `typography.mnemonic_line`
    /// `qt_band`, K667 to K669), the label then shaped in pieces split at its mark, keeping its
    /// start, its line and, left to right, its glyphs cut at its laid-out width rounded up where
    /// the mark kerns (K670, K709);
    /// and Alt with its letter, while every menu is closed, checks it and gives it the focus, or
    /// gives a checked one the focus alone (K618): `Response::clicked()` says so, as for a click;
    /// where other controls, titles of the window's bar or shortcuts handed in
    /// (`menu::alt_shortcuts`) share the letter, it takes the focus alone on its turn, nothing
    /// checked (K621, K622, K677), by core's `fonts::mnemonic_in_window`. A disabled radio button
    /// takes no letter and leaves every tie (K623), as one not laid does (K624). Where the theme
    /// states no mode, the marks are stripped alone, no line and no key.
    pub fn mnemonic(checked: bool, label: impl Into<egui::RichText>) -> Self {
        let mut radio = Self::new(checked, "");
        radio.marked = Some(Marked::new(label));
        radio
    }

    /// `false` shows the disabled radio button faded by
    /// `radio.disabled_opacity` as one widget over [`Self::backdrop`], and
    /// ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour beneath the radio button, used when fading a disabled
    /// control as one widget; defaults to `colors.window.background`.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// Where egui's `RadioButton` painted its circle, its dot and its label
/// (`egui/src/widgets/radio_button.rs`): its icon atom `Spacing::icon_width` wide at the start
/// of its [`block`](crate::parts::block), the circle and the dot `Spacing::icon_rectangles` of that atom, the dot a third
/// of the inner one in radius, the label `Spacing::icon_spacing` after the atom, `down` from the
/// row's middle. In the `room` its container states, the circle a whole number of points below its
/// top ([`contained::on_points`]).
fn radio_parts(
    ui: &egui::Ui,
    response: &egui::Response,
    (checked, room): (bool, Option<Room>),
    (label, down): (egui::Vec2, f32),
) -> Parts {
    let margin = room.map(Room::margin).unwrap_or_default();
    let rect = crate::parts::block(ui, response, None, margin);
    let atom = egui::Rect::from_x_y_ranges(
        rect.left()..=rect.left() + ui.spacing().icon_width,
        rect.y_range(),
    );
    let (mut small, mut big) = ui.spacing().icon_rectangles(atom);
    if room.is_some() {
        let moved = contained::on_points(big, response.rect);
        let by = egui::vec2(moved.left() - big.left(), moved.top() - big.top());
        small = small.translate(by);
        big = moved;
    }
    let mut parts = Parts::default();
    parts.push("indicator", big);
    if checked {
        let radius = small.width() / EGUI_DOT_DIVISOR;
        parts.push(
            "dot",
            egui::Rect::from_center_size(small.center(), egui::Vec2::splat(radius + radius)),
        );
    }
    parts.push(
        "label",
        crate::parts::text_after(atom, ui.spacing().icon_spacing, label)
            .translate(egui::vec2(0.0, down)),
    );
    parts
}

/// The colours a radio button reads of a theme, every colour read in one place, so the crate's
/// colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `colors.window.background`: the colour faded over where no backdrop is given; `None`,
    /// egui's own fade of a disabled widget.
    pub(crate) background: Option<egui::Color32>,
}

impl Look {
    /// The colours of a radio button of a 0.8.0 theme: the window's background
    /// (`colors.window.background`), where stated.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self {
            background: reads::window_background(r),
        }
    }
}

/// egui's radio button, `checked` or not, its text `text` taking `label`, added to `ui` as widget
/// `id`, and its parts recorded. Where the theme `r` states how its indicator is painted or how
/// it changes ([`indicator::stated`]), the circle and the dot are painted here, at `state`,
/// `ground` the colour under the radio button and the parts of a disabled one that take no fade
/// over it; else they are egui's. In the `room` its container states, where it states one. Tab goes
/// past it where `past`.
fn add_circle(
    ui: &mut egui::Ui,
    (id, past): (egui::Id, bool),
    (checked, text, label, room): (bool, egui::WidgetText, egui::Vec2, Option<Room>),
    (r, state, ground): (
        &NtResolvedTheme,
        WidgetState,
        (Option<egui::Color32>, OwnParts),
    ),
) -> egui::Response {
    let radio = &r.radio;
    let rest = radio.indicator(WidgetState::NONE);
    let stated = (radio.checked_fill_alpha, radio.hover_line_over);
    let words = radio.label(state);
    // the entry egui draws this pass's circle from (`egui/src/widgets/radio_button.rs`)
    let last = ui.ctx().read_response(id);
    let own = match &last {
        Some(last) => *ui.style().interact(last),
        None => ui.visuals().widgets.inactive,
    };
    let add = |ui: &mut egui::Ui, text: egui::WidgetText| {
        let add = |ui: &mut egui::Ui| match room {
            Some(room) => {
                let sense = keys::sense(ui, id, past);
                add_label(ui, (room, sense), checked, text, &own)
            }
            None => keys::passing_by(ui, past, id, |ui| {
                ui.add(egui::RadioButton::new(checked, text))
            }),
        };
        text::settled_round(ui, Some(&words), |own| own, add)
    };
    // a gradient, sides of their own or layers, which egui's circle cannot hold
    let more = [WidgetState::NONE, WidgetState::CHECKED]
        .into_iter()
        .map(|check| radio.indicator(state | check))
        .any(|part| indicator::circle_needs_part_box(&part) || layers::stated(&part));
    if !indicator::stated(&rest, stated) && !more {
        let (response, down) = add(ui, text);
        let parts = radio_parts(ui, &response, (checked, room), (label, down));
        if let (Some(_), Some(circle)) = (room, parts.get("indicator")) {
            paint_circle(ui, circle, &own);
            if let Some(dot) = parts.get("dot") {
                let radius = 0.5 * dot.width();
                ui.painter()
                    .circle_filled(dot.center(), radius, own.fg_stroke.color);
            }
        }
        store(ui, (&response, checked), parts, r);
        return response;
    }
    if room.is_none() {
        indicator::hide(ui, own.text_color());
    }
    let (response, down) = add(ui, text);
    let now = radio.indicator(state);
    let drawn = Indicator::of(ui.ctx(), id, r, (&rest, &now), state, stated);
    let parts = radio_parts(ui, &response, (true, room), (label, down));
    let (Some(circle), Some(dot)) = (parts.get("indicator"), parts.get("dot")) else {
        return response;
    };
    if room.is_some() {
        // the connector's focus ring stands round the circle egui paints
        let mut hidden = own;
        hidden.bg_fill = egui::Color32::TRANSPARENT;
        hidden.bg_stroke.color = egui::Color32::TRANSPARENT;
        paint_circle(ui, circle, &hidden);
    }
    // the outer edge, the line inside it: egui's radius and its line outside that
    let radius = 0.5 * circle.width() + own.expansion + own.bg_stroke.width;
    let look = |state| indicator::look_of(ui, &radio.indicator(state), &own, ground);
    let outline = Outline::Circle(circle.center(), radius);
    // the circle's own layers, the outer ones under it, the inner ones over its fill
    let (fill, line) = look(state);
    let whole = egui::Rect::from_center_size(circle.center(), egui::Vec2::splat(radius + radius));
    let casting = indicator::casting(ui, &now, layers::Drawn::round(whole, fill, line), ground.0);
    layers::paint_outer(ui, &now, casting);
    drawn.paint(ui.painter(), outline, &now, look);
    layers::paint_inner(ui, &now, casting);
    // where the theme states `radio.dot_reveal` `BreezeGrow`, both ways the dot grows and fades
    // together, `c` of its radius at opacity `c` (kde-more.md K179); unstated, it is there at
    // once, whole, as egui draws it
    let whole = 0.5 * dot.width();
    let dot_at = |radius: f32, opacity: Option<f32>| {
        let part = radio.dot(state | WidgetState::CHECKED);
        let own = egui::style::WidgetVisuals {
            bg_fill: own.fg_stroke.color,
            ..own
        };
        // over the circle's fill where that is not faded
        let (under, kept) = ground;
        let under = under.map(|under| if kept.fill { look(state).0 } else { under });
        let kept = OwnParts {
            fill: kept.mark,
            ..kept
        };
        let (fill, _) = indicator::look_of(ui, &part, &own, (under, kept));
        let fill = opacity.map_or(fill, |c| fill.gamma_multiply(c));
        ui.painter().circle_filled(dot.center(), radius, fill);
    };
    let grows = radio.dot_reveal == Some(DotReveal::BreezeGrow);
    match drawn.check.filter(|_| grows) {
        Some(c) if c > 0.0 => dot_at(whole * c, Some(c)),
        None if checked => dot_at(whole, None),
        _ => {}
    }
    let parts = radio_parts(ui, &response, (checked, room), (label, down));
    store(ui, (&response, checked), parts, r);
    response
}

/// Keeps `parts` as the radio button's that answered with `response`, `checked` or not, mirrored
/// in it where the theme `r` reads from right to left, as its shapes will be.
fn store(
    ui: &egui::Ui,
    (response, checked): (&egui::Response, bool),
    mut parts: Parts,
    r: &NtResolvedTheme,
) {
    if r.context.direction == Direction::Rtl {
        let indicator = |state: WidgetState| r.radio.indicator(state);
        let ringed = contained::rings_indicator(ui.ctx(), response.id, checked, indicator);
        // the connector's ring goes round the circle where it is now painted
        if let Some(circle) = parts.get("indicator").filter(|_| ringed) {
            let ppp = ui.ctx().pixels_per_point();
            let by = crate::parts::across(circle, response.rect, ppp);
            let ring = circle.translate(egui::vec2(by, 0.0));
            let round = egui::CornerRadius::from(0.5 * ring.width());
            native_theme_egui::register_focus_shape(ui.ctx(), response.id, ring, round);
        }
        parts.mirror(response.rect);
    }
    parts.store(ui.ctx(), response.id);
}

/// The circle egui's `RadioButton` paints in `place` in the look `own`
/// (`egui/src/widgets/radio_button.rs`).
fn paint_circle(ui: &egui::Ui, place: egui::Rect, own: &egui::style::WidgetVisuals) {
    let radius = 0.5 * place.width() + own.expansion;
    ui.painter()
        .circle(place.center(), radius, own.bg_fill, own.bg_stroke);
}

/// The label `text` of a radio button, `checked` or not, after its circle's place in `room`, in
/// the look `own` of egui's, as egui's `RadioButton` lays them
/// (`egui/src/widgets/radio_button.rs`), sensing `sense`.
fn add_label(
    ui: &mut egui::Ui,
    (room, sense): (Room, egui::Sense),
    checked: bool,
    text: egui::WidgetText,
    own: &egui::style::WidgetVisuals,
) -> egui::Response {
    use egui::IntoAtoms as _;
    let name = text.text().to_owned();
    let layout = egui::widget_style::AtomLayoutStyle {
        gap: ui.spacing().icon_spacing,
        text_style: egui::widget_style::TextVisuals::from_widget_visuals(
            ui.style(),
            egui::TextStyle::Body,
            own,
        ),
        ..Default::default()
    };
    let layout = (layout, sense);
    let response = room.add(ui, text.into_atoms(), ui.spacing().icon_width, layout);
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        let kind = egui::accesskit::Role::RadioButton;
        egui::WidgetInfo::selected(kind, enabled, checked, &name)
    });
    response
}

impl egui::Widget for RadioButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let RadioButton {
            checked,
            mut text,
            enabled,
            backdrop,
            marked,
            group,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        if let Some(marked) = marked.as_ref().filter(|_| resolved.is_none()) {
            // its marks stripped where no theme gives it a line or a key
            text = marked.stripped(ui, egui::FontSelection::Default);
        }
        let Some(atlas) = atlas else {
            return ui.add_enabled(enabled, egui::RadioButton::new(checked, text));
        };
        let Some(r) = atlas.resolved(ui.ctx()) else {
            return scope::open_faded(ui, Role::Radio, checked, enabled, None, |ui| {
                ui.add(egui::RadioButton::new(checked, text))
            });
        };
        let ground = backdrop.or(Look::of(r).background);
        let shown = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        let own = OwnParts::of(
            WidgetState::DISABLED | shown,
            |q| r.radio.indicator(q),
            |q| {
                reads::fill_of(&r.radio.dot(q), "radio.dot.fill")
                    .ok()
                    .flatten()
            },
            |q| r.radio.label(q),
        );
        let under = ground.map(|ground| (ground, own));
        let ground = (ground, own);
        scope::open_faded(ui, Role::Radio, checked, enabled, under, |ui| {
            // a marked label laid in the label's font, split at its mark and keeping its start
            // while its line shows (K637, K709)
            let mut underlined = None;
            if let Some(marked) = &marked {
                let shown = mnemonic::line_shown(ui, r);
                let keep = if r.context.direction == Direction::Rtl {
                    Keep::Right
                } else {
                    Keep::Left
                };
                let galley = marked.galley(ui, r, egui::FontSelection::Default, shown, keep);
                text = egui::WidgetText::from(galley.clone());
                underlined = shown.then_some((marked, galley));
            }
            let galley = text.clone().into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::FontSelection::Default,
            );
            let label = galley.size();
            let id = ui.next_auto_id();
            keys::add(ui, id, keys::Enter::Passes, |ui, press| {
                // Alt and its letter of this pass, before the circle is laid: checked and
                // focused, or focused (K618, K621)
                let effect = marked.as_ref().and_then(|_| mnemonic::control_key(ui, id));
                if matches!(
                    effect,
                    Some(MnemonicEffect::CheckAndFocus | MnemonicEffect::Focus)
                ) {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                let walked = group
                    .map(|group| group::walk(ui, id, (group, checked), r))
                    .unwrap_or_default();
                let past = walked.past || keys::passed_by(r);
                let last = ui.ctx().read_response(id);
                let mut held = WidgetState::PRESSED;
                if checked {
                    held |= WidgetState::CHECKED;
                }
                keys::lay(
                    &mut ui.visuals_mut().widgets,
                    last.as_ref(),
                    press,
                    |mut v| {
                        let part = r.radio.indicator(held);
                        if let Some(fill) = reads::fill_of(&part, "radio.indicator(PRESSED).fill")
                            .ok()
                            .flatten()
                        {
                            v.bg_fill = fill;
                            v.weak_bg_fill = fill;
                        }
                        if let Some(width) = reads::stroke_width_of(&part) {
                            // the circle keeps its outer edge: the line lies outside its radius
                            v.expansion += v.bg_stroke.width - width;
                            v.bg_stroke.width = width;
                        }
                        if let Some(colour) = reads::stroke_color_of(&part) {
                            v.bg_stroke.color = colour;
                        }
                        v
                    },
                );
                let mut state = look::pass_state(ui, id);
                if press.held {
                    state |= WidgetState::PRESSED;
                }
                if checked {
                    state |= WidgetState::CHECKED;
                }
                let words = r.radio.label(WidgetState::NONE);
                let room = Room::of(r, &r.radio.container(WidgetState::NONE), &words);
                let shown = (checked, text, label, room);
                let first = text::next_shape(ui);
                let mut response = add_circle(ui, (id, past), shown, (r, state, ground));
                // the focus line under the label's box, in the row's middle
                let text = radio_parts(ui, &response, (checked, room), (label, 0.0)).get("label");
                if let Some(text) = text.filter(egui::Rect::is_positive) {
                    let one_row = galley.rows.len() == 1;
                    let text = focus_line::text_box(&words, text, one_row);
                    let part = |state| r.radio.container(state);
                    let at = (text, response.rect.union(text));
                    if let Some(line) = focus_line::shape(ui, id, r, part, state, at) {
                        ui.painter().add(line);
                    }
                }
                // laid from the left as egui lays it, then mirrored as a whole: the circle at
                // the right
                if r.context.direction == Direction::Rtl {
                    crate::parts::mirror_shapes(ui, first, response.rect);
                }
                // the line under the label's mark, where the text stands now (K627, K709)
                if let Some((marked, galley)) = &underlined {
                    marked.underline_clipped(ui, r, (first, galley));
                }
                keys::focus_at_press(&response, r);
                let _ = keys::click_let_go(&mut response, r, false);
                let by_letter = effect == Some(MnemonicEffect::CheckAndFocus) && response.enabled();
                if by_letter || walked.chosen {
                    // checked as a click checks it: the application reads `clicked` (K618)
                    use egui::response::Flags;
                    response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
                }
                if let Some(marked) = &marked {
                    let kind = MnemonicControlKind::Radio { checked };
                    mnemonic::offer(ui, response.id, (marked.mark(), response.enabled()), kind);
                }
                response
            })
        })
    }
}
