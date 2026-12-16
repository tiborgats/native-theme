//! [`SpinBox`]: a number in the theme's field, with an arrow up and one down that step it
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K46, K161, K203).

use std::ops::RangeInclusive;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Direction, ResolvedTheme, WidgetState};
use native_theme_egui::{Note, ThemeAtlas};

use crate::field::{self, Field};
use crate::marks::Arrow;
use crate::parts::Parts;
use crate::scope;

/// The steps Page Up and Page Down go, and one step with Ctrl (qtbase `qabstractspinbox.cpp`,
/// `QAbstractSpinBox::keyPressEvent`).
const PAGE: f64 = 10.0;

type Words<'a> = Box<dyn Fn(f64) -> String + 'a>;
type Parse<'a> = Box<dyn Fn(&str) -> Option<f64> + 'a>;

/// A number typed in a field or stepped by the two arrows at its end.
///
/// **Tier C.** egui's `DragValue` is a number dragged in a button and has no arrows. Here an
/// egui `TextEdit` stands in `input.field`'s frame, its line fading as the field's
/// ([`connector::input_frame`](native_theme_egui::input_frame)), and the arrows in
/// `input.step_column`: the column's distance from the field's trailing edge, its width and its
/// height, the arrow up in its upper half and the one down in its lower. Each is `marks.arrow`
/// in `input.step_arrow`'s size, pen and colour of its own state, `DISABLED` where the number
/// stands at that end of the range, the colour fading as `input.step_arrow` states.
///
/// An arrow steps the number at the press. With the focus in the field Up and Down step it, Page
/// Up and Page Down ten steps, and with Ctrl Up and Down ten too. A typed number counts as soon
/// as it reads and lies in the range, rounded to [`Self::decimals`]; one that does not is dropped
/// when the focus leaves or Enter is pressed, which keeps the focus, selects the number and
/// passes on. The response is `changed()` where the number changed.
///
/// Where the theme states no `step_column`, the column is an icon wide, inside the field's
/// padding. With no atlas installed, it is egui's own `DragValue`.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::spin_box::SpinBox;
///
/// fn copies(ui: &mut egui::Ui, copies: &mut f64) {
///     ui.add(SpinBox::new(copies, 1.0..=99.0));
/// }
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct SpinBox<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    id_salt: Option<egui::IdSalt>,
    width: Option<f32>,
    enabled: bool,
    format: Option<Words<'a>>,
    parse: Option<Parse<'a>>,
}

impl<'a> SpinBox<'a> {
    /// A spin box of `value` in `range`, stepped by 1 and shown without decimals.
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            value,
            range,
            step: 1.0,
            decimals: 0,
            id_salt: None,
            width: None,
            enabled: true,
            format: None,
            parse: None,
        }
    }

    /// What one step adds.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// How many decimals the number is shown with: a stepped, a typed and a screen reader's number
    /// is rounded to them, with [`Self::format`] too.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// What the field's state is kept under, in place of an id by its place in the `Ui`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// The width of the field; unless set, room for the longer end of the range, and for a range
    /// without an end egui's `Spacing::text_edit_width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// `false` shows the platform's disabled field and takes no input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The number's text, in place of its digits with a decimal point; give [`Self::parse`] with
    /// it, so that the text reads back.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The number a typed text means, `None` for one that does not read.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<f64> + 'a) -> Self {
        self.parse = Some(Box::new(parse));
        self
    }

    fn words(&self, value: f64) -> String {
        match &self.format {
            Some(format) => format(value),
            None => format!("{value:.*}", self.decimals),
        }
    }

    /// The number `text` means, where it reads and lies in the range, as [`Self::fit`] has it.
    fn read(&self, text: &str) -> Option<f64> {
        match &self.parse {
            Some(parse) => parse(text),
            None => text.trim().parse().ok(),
        }
        .filter(|value: &f64| value.is_finite() && self.range.contains(value))
        .map(|value| self.fit(value))
    }

    /// The value `steps` on: from the range's start where the value is no number, from 0, or the
    /// end nearest to it, in a range without a start.
    fn stepped(&self, steps: f64) -> f64 {
        let start = *self.range.start();
        let from = if !self.value.is_nan() {
            *self.value
        } else if start.is_finite() {
            start
        } else {
            self.bound(0.0)
        };
        self.fit(from + steps * self.step)
    }

    /// `value` rounded to the decimals shown, then kept in the range.
    fn fit(&self, value: f64) -> f64 {
        let rounded = format!("{value:.*}", self.decimals).parse();
        self.bound(rounded.unwrap_or(value))
    }

    fn bound(&self, value: f64) -> f64 {
        value.min(*self.range.end()).max(*self.range.start())
    }

    /// egui's own number widget, where no atlas is installed.
    fn stock(self, ui: &mut egui::Ui) -> egui::Response {
        let mut drag = egui::DragValue::new(self.value)
            .range(self.range)
            .speed(self.step)
            .fixed_decimals(self.decimals);
        if let Some(format) = self.format {
            drag = drag.custom_formatter(move |value, _| format(value));
        }
        if let Some(parse) = self.parse {
            drag = drag.custom_parser(parse);
        }
        ui.add_enabled(self.enabled, drag)
    }
}

impl std::fmt::Debug for SpinBox<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpinBox")
            .field("value", &self.value)
            .field("range", &self.range)
            .field("step", &self.step)
            .field("enabled", &self.enabled)
            .finish_non_exhaustive()
    }
}

impl egui::Widget for SpinBox<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
            return self.stock(ui);
        };
        let id = match self.id_salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => ui.next_auto_id().with("SpinBox"),
        };
        let key = id.with("native_theme_egui_widgets::spin_box::typed");
        let mut typed: Option<String> = ui.ctx().data(|d| d.get_temp(key));
        let before = *self.value;
        if self.enabled && ui.is_enabled() {
            let steps = steps_asked(ui.ctx(), id);
            let set = value_asked(ui.ctx(), id);
            if steps != 0.0 || set.is_some() {
                *self.value = set.map_or_else(|| self.stepped(steps), |value| self.fit(value));
                typed = None;
            }
        }
        let shown = self.words(*self.value);
        let mut text = typed.unwrap_or_else(|| shown.clone());

        let column = Column::of(ui, r);
        let ends = [
            self.words(*self.range.start()),
            self.words(*self.range.end()),
        ];
        let at = (
            *self.value >= *self.range.end(),
            *self.value <= *self.range.start(),
        );
        let open = !(self.range.start().is_finite() && self.range.end().is_finite());
        let field = Field {
            id,
            width: self
                .width
                .or_else(|| open.then_some(ui.spacing().text_edit_width)),
            enabled: self.enabled,
            trailing: column.distance + column.width,
        };
        let mut steps = 0.0;
        let (mut response, _) = field.show(ui, &mut text, &ends, |ui, response, words| {
            let column = column.place(response.rect, r);
            steps = arrows(ui, r, id, column, at);
            let mut parts = Parts::default();
            parts.push("text", words);
            parts.push("arrows", column);
            parts.store(ui.ctx(), id);
        });
        let mut typed = (text != shown).then_some(text);
        if response.changed()
            && let Some(value) = typed.as_deref().and_then(|text| self.read(text))
        {
            *self.value = value;
        }
        if steps != 0.0 {
            *self.value = self.stepped(steps);
            typed = None;
        }
        if typed.is_some() && !response.has_focus() {
            // the field was drawn with the text
            typed = None;
            ui.ctx().request_repaint();
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            field::select_all(ui.ctx(), id, &self.words(*self.value));
        }
        ui.ctx().data_mut(|d| match typed {
            Some(typed) => {
                d.insert_temp(key, typed);
            }
            None => d.remove::<String>(key),
        });
        self.speak(ui, id);
        // a number that is none equals nothing, itself included
        let changed = *self.value != before && !(self.value.is_nan() && before.is_nan());
        response.flags.set(egui::response::Flags::CHANGED, changed);
        if changed {
            // the field was drawn with the number before
            ui.ctx().request_repaint();
        }
        response
    }
}

impl SpinBox<'_> {
    /// Tells a screen reader that the field `id` is a spin button, and where it stands.
    fn speak(&self, ui: &egui::Ui, id: egui::Id) {
        use egui::accesskit::{Action, Role};
        let (low, high) = (*self.range.start(), *self.range.end());
        let _ = ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::SpinButton);
            node.set_numeric_value(*self.value);
            node.set_numeric_value_step(self.step);
            if low.is_finite() {
                node.set_min_numeric_value(low);
            }
            if high.is_finite() {
                node.set_max_numeric_value(high);
            }
            node.add_action(Action::SetValue);
            if *self.value < high {
                node.add_action(Action::Increment);
            }
            if *self.value > low {
                node.add_action(Action::Decrement);
            }
        });
    }
}

/// The steps the keys of this pass ask of the focused field `id`, which are used, and a screen
/// reader.
fn steps_asked(ctx: &egui::Context, id: egui::Id) -> f64 {
    use egui::accesskit::Action;
    let mut steps = 0.0;
    if ctx.memory(|m| m.has_focus(id)) {
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                let one = if modifiers.ctrl { PAGE } else { 1.0 };
                steps += match key {
                    egui::Key::ArrowUp => one,
                    egui::Key::ArrowDown => -one,
                    egui::Key::PageUp => PAGE,
                    egui::Key::PageDown => -PAGE,
                    _ => return true,
                };
                false
            });
        });
    }
    ctx.input(|i| {
        let asked = |action| i.num_accesskit_action_requests(id, action) as f64;
        steps + asked(Action::Increment) - asked(Action::Decrement)
    })
}

/// The number a screen reader sets the field `id` to in this pass.
fn value_asked(ctx: &egui::Context, id: egui::Id) -> Option<f64> {
    use egui::accesskit::{Action, ActionData};
    ctx.input(|i| {
        i.accesskit_action_requests(id, Action::SetValue)
            .filter_map(|request| match request.data {
                Some(ActionData::NumericValue(value)) if value.is_finite() => Some(value),
                _ => None,
            })
            .last()
    })
}

/// The column the arrows stand in, at the field's trailing end.
#[derive(Clone, Copy, Debug)]
struct Column {
    distance: f32,
    width: f32,
    height: Option<f32>,
}

impl Column {
    fn of(ui: &egui::Ui, r: &ResolvedTheme) -> Self {
        let stated = r.input.step_column.and_then(|[distance, width, height]| {
            Some(Self {
                distance: scope::length(distance)?,
                width: scope::length(width)?,
                height: Some(scope::length(height)?),
            })
        });
        stated.unwrap_or(Self {
            distance: ui.spacing().button_padding.x,
            width: ui.spacing().icon_width,
            height: None,
        })
    }

    /// Its place in `field`, centred in the height; all of the height where none is stated.
    fn place(self, field: egui::Rect, r: &ResolvedTheme) -> egui::Rect {
        let half = 0.5 * self.height.unwrap_or(field.height());
        let (left, right) = if r.context.direction == Direction::Rtl {
            let left = field.left() + self.distance;
            (left, left + self.width)
        } else {
            let right = field.right() - self.distance;
            (right - self.width, right)
        };
        let middle = field.center().y;
        egui::Rect::from_min_max(
            egui::pos2(left, middle - half),
            egui::pos2(right, middle + half),
        )
    }
}

/// The two arrows of the field `id` in `column`, the one up first, each with whether the number
/// stands at its end of the range: the steps a press in this pass asks for. A press on either
/// gives the field the focus.
fn arrows(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    field: egui::Id,
    column: egui::Rect,
    (highest, lowest): (bool, bool),
) -> f64 {
    let middle = column.center().y;
    let halves = [
        (
            egui::Rect::from_min_max(column.min, egui::pos2(column.right(), middle)),
            1.0,
            highest,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(column.left(), middle), column.max),
            -1.0,
            lowest,
        ),
    ];
    let arrow = Arrow::of(r, &r.input.step_arrow(WidgetState::NONE));
    let pressed = ui.input(|i| i.pointer.primary_pressed());
    let mut steps = 0.0;
    for (half, step, at) in halves {
        let up = step > 0.0;
        let id = field.with(if up { "up" } else { "down" });
        let response = ui
            .interact(half, id, egui::Sense::CLICK)
            .on_hover_cursor(egui::CursorIcon::Default);
        let down = response.is_pointer_button_down_on();
        // egui takes the focus from the field at the release, which clicks the arrow
        if (down && pressed) || response.clicked() {
            ui.memory_mut(|m| m.request_focus(field));
        }
        let state = if at || !ui.is_enabled() {
            WidgetState::DISABLED
        } else {
            let mut state = WidgetState::NONE;
            if response.hovered() {
                state |= WidgetState::HOVER;
            }
            if down {
                state |= WidgetState::PRESSED;
                if pressed {
                    steps += step;
                }
            }
            state
        };
        let own = ui.visuals().widgets.inactive.fg_stroke;
        let look = |q: WidgetState| r.input.step_arrow(q);
        let color = crate::marks::color(ui.ctx(), id, r, state, look, own.color);
        let turn = if up { std::f32::consts::PI } else { 0.0 };
        let stroke = egui::Stroke::new(own.width, color);
        ui.painter().add(arrow.shape(ui.ctx(), half, turn, stroke));
    }
    steps
}

/// A [`Note::Unmapped`] where `input.step_arrow` states a fade the arrows do not draw.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let arrow = r.input.step_arrow(WidgetState::NONE);
    crate::marks::noted_fades(r, &arrow, "input.step_arrow(NONE).fades", unmapped);
}
