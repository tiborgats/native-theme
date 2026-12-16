//! The number field (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K46, K161, K203).

use super::*;

use native_theme_egui::native_theme::{Direction, WidgetState};

use crate::reads;

/// A spin box of 0 to 100 driven pass by pass.
struct Number {
    ctx: egui::Context,
    value: f64,
    out: egui::FullOutput,
    id: egui::Id,
    field: egui::Rect,
    changed: bool,
}

impl Number {
    fn of(ctx: egui::Context, value: f64) -> Self {
        let mut number = Self {
            ctx,
            value,
            out: egui::FullOutput::default(),
            id: egui::Id::NULL,
            field: egui::Rect::NOTHING,
            changed: false,
        };
        number.frame(idle());
        number.frame(idle());
        number
    }

    fn frame(&mut self, input: egui::RawInput) {
        let Self { ctx, value, .. } = self;
        let (out, response) = response(ctx, input, |ui| {
            ui.add(SpinBox::new(value, 0.0..=100.0).width(84.0))
        });
        self.out = out;
        self.id = response.id;
        self.field = response.rect;
        self.changed = response.changed();
    }

    fn arrow(&self, name: &str) -> Result<egui::Rect, String> {
        let response = self.ctx.read_response(self.id.with(name));
        response.map(|r| r.rect).ok_or(format!("no arrow {name}"))
    }

    /// The colour of the arrow drawn in `rect`: its mesh's one opaque colour.
    fn ink(&self, rect: egui::Rect) -> Result<egui::Color32, String> {
        self.mesh(rect)?
            .vertices
            .iter()
            .map(|v| v.color)
            .max_by_key(|c| c.a())
            .ok_or("an empty arrow".to_owned())
    }

    fn mesh(&self, rect: egui::Rect) -> Result<std::sync::Arc<egui::Mesh>, String> {
        flat(&self.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Mesh(mesh) if rect.contains(mesh.calc_bounds().center()) => Some(mesh),
                _ => None,
            })
            .ok_or(format!("no arrow in {rect:?}"))
    }

    fn focus(&mut self) {
        self.ctx.memory_mut(|m| m.request_focus(self.id));
        self.frame(idle());
    }

    fn type_over(&mut self, text: &str) {
        crate::field::select_all(&self.ctx, self.id, "1000000");
        self.frame(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
    }

    fn text(&self) -> Vec<String> {
        flat(&self.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }
}

fn moved(at: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        ..idle()
    }
}

#[test]
fn the_arrows_stand_in_the_column_the_one_up_above_the_one_down() -> TestResult {
    let number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    let field = number.field;
    assert_eq!((field.width(), field.height()), (84.0, 32.0));
    let (up, down) = (number.arrow("up")?, number.arrow("down")?);
    assert_eq!(
        (up.size(), down.size()),
        (egui::vec2(20.0, 10.0), up.size())
    );
    assert_eq!(field.right() - up.right(), 2.0);
    assert_eq!((up.bottom(), up.left()), (down.top(), down.left()));
    assert_eq!(up.top() - field.top(), 6.0);
    // mirror images about the boundary, 10 wide
    let (up, down) = (
        number.mesh(up)?.calc_bounds(),
        number.mesh(down)?.calc_bounds(),
    );
    let middle = field.center().y;
    assert!((middle - up.center().y - (down.center().y - middle)).abs() < 0.05);
    assert!((up.width() - down.width()).abs() < 0.05 && up.width() >= 10.0);
    Ok(())
}

#[test]
fn from_right_to_left_the_column_is_at_the_left() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |c| c.with_direction(Direction::Rtl));
    let number = Number::of(installed_atlas(&atlas), 5.0);
    assert_eq!(number.arrow("up")?.left() - number.field.left(), 2.0);
    Ok(())
}

#[test]
fn each_arrow_is_in_its_own_state() -> TestResult {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let theme = NtTheme::preset(Preset::KdeBreeze);
        let r = match scheme {
            egui::Theme::Light => light(&theme),
            egui::Theme::Dark => theme.resolve(&ThemeContext::dark()),
        };
        let stated = |q| reads::icon(&r.input.step_arrow(q)).ok_or("no colour");
        let (rest, hover) = (stated(WidgetState::NONE)?, stated(WidgetState::HOVER)?);
        let off = stated(WidgetState::DISABLED)?;
        assert!(rest != hover && rest != off);
        let ctx = installed_still(&theme);
        ctx.set_theme(scheme);
        let mut number = Number::of(ctx, 100.0);
        let (up, down) = (number.arrow("up")?, number.arrow("down")?);
        assert_eq!((number.ink(up)?, number.ink(down)?), (off, rest));
        for _ in 0..2 {
            number.frame(moved(up.center()));
        }
        assert_eq!(number.ink(up)?, off, "at the bound, under the pointer");
        for _ in 0..2 {
            number.frame(moved(down.center()));
        }
        assert_eq!((number.ink(up)?, number.ink(down)?), (off, hover));
        // the pointer on the field and not on an arrow
        for _ in 0..2 {
            number.frame(moved(egui::pos2(up.left() - 10.0, up.center().y)));
        }
        assert_eq!(number.ink(down)?, rest);
    }
    Ok(())
}

/// The pointer on an arrow is on the field too, which keeps its hover line.
#[test]
fn the_field_stays_hovered_under_an_arrow() -> TestResult {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    let down = number.arrow("down")?;
    number.frame(moved(down.center()));
    number.frame(idle());
    let field = number.ctx.read_response(number.id).ok_or("no field")?;
    assert!(field.hovered());
    Ok(())
}

#[test]
fn an_arrow_steps_at_the_press_and_stops_at_the_bound() -> TestResult {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 99.0);
    let (up, down) = (number.arrow("up")?.center(), number.arrow("down")?.center());
    number.frame(moved(up));
    number.frame(pointer(up, true));
    assert_eq!((number.value, number.changed), (100.0, true));
    number.frame(idle());
    assert_eq!((number.value, number.changed), (100.0, false), "held");
    number.frame(pointer(up, false));
    number.frame(pointer(up, true));
    number.frame(pointer(up, false));
    assert_eq!(number.value, 100.0, "at the bound");
    assert_eq!(number.text(), ["100"]);
    assert!(number.ctx.memory(|m| m.has_focus(number.id)));
    number.frame(moved(down));
    number.frame(pointer(down, true));
    assert_eq!(number.value, 99.0);
    Ok(())
}

#[test]
fn the_keys_step_it() {
    use egui::Key;
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 50.0);
    number.frame(pressed(Key::ArrowUp));
    assert_eq!(number.value, 50.0, "without the focus");
    number.focus();
    for (key, to) in [
        (Key::ArrowUp, 51.0),
        (Key::ArrowDown, 50.0),
        (Key::PageUp, 60.0),
        (Key::PageDown, 50.0),
    ] {
        number.frame(pressed(key));
        assert_eq!((number.value, number.changed), (to, true), "{key:?}");
    }
    let mut ten = pressed(Key::ArrowUp);
    if let Some(egui::Event::Key { modifiers, .. }) = ten.events.first_mut() {
        *modifiers = egui::Modifiers::CTRL;
    }
    number.frame(ten);
    assert_eq!(number.value, 60.0);
}

#[test]
fn a_typed_number_counts_where_it_reads_and_lies_in_the_range() {
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 50.0);
    number.focus();
    number.type_over("7");
    assert_eq!((number.value, number.changed), (7.0, true));
    for wrong in ["700", "x", "NaN", "-1"] {
        number.type_over(wrong);
        assert_eq!((number.value, number.changed), (7.0, false), "{wrong}");
        assert_eq!(number.text(), [wrong], "still being typed");
    }
    number.frame(pressed(egui::Key::Enter));
    number.frame(idle());
    assert_eq!(number.text(), ["7"], "dropped");
    assert!(number.ctx.memory(|m| m.has_focus(number.id)), "Enter");
    // and the number is selected: typing replaces it
    number.frame(egui::RawInput {
        events: vec![egui::Event::Text("8".into())],
        ..idle()
    });
    assert_eq!(number.value, 8.0);
}

#[test]
fn a_step_rounds_to_the_decimals() {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 0.1;
    let mut id = egui::Id::NULL;
    for input in [idle(), idle(), pressed(egui::Key::ArrowUp)] {
        ctx.memory_mut(|m| m.request_focus(id));
        let (_, response) = response(&ctx, input, |ui| {
            ui.add(SpinBox::new(&mut value, 0.0..=1.0).step(0.2).decimals(1))
        });
        id = response.id;
    }
    assert_eq!(value, 0.3);
}

/// A typed and a set number keep the decimals shown and no more, and stay in the range.
#[test]
fn a_typed_and_a_set_number_round_to_the_decimals() {
    use egui::accesskit::{Action, ActionData, ActionRequest, TreeId};
    let typed = |text: &str, range: std::ops::RangeInclusive<f64>, decimals: usize| {
        let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
        let mut value = 2.0;
        let mut show = |input| {
            response(&ctx, input, |ui| {
                ui.add(SpinBox::new(&mut value, range.clone()).decimals(decimals))
            })
        };
        let (_, field) = show(idle());
        crate::field::select_all(&ctx, field.id, "2.00");
        let _ = show(idle());
        let _ = show(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
        value
    };
    assert_eq!(typed("3.6", 0.0..=9.0, 0), 4.0);
    assert_eq!(typed("1.23456", 0.0..=9.0, 2), 1.23);
    assert_eq!(typed("9.4", 0.0..=9.4, 0), 9.0);
    assert_eq!(typed("8.7", 0.0..=8.7, 0), 8.7, "bounded after it");

    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 5.0);
    number.frame(egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: number.id.accesskit_id(),
            data: Some(ActionData::NumericValue(40.4)),
        })],
        ..idle()
    });
    assert_eq!(number.value, 40.0);
}

/// A value that is no number is not changed by being shown, and a step from it starts at the
/// range's start.
#[test]
fn no_number_rests_and_steps_from_the_start() {
    let mut number = Number::of(
        installed_still(&NtTheme::preset(Preset::KdeBreeze)),
        f64::NAN,
    );
    number.frame(idle());
    assert!(!number.changed && number.value.is_nan());
    for _ in 0..5 {
        number.frame(idle());
    }
    let wait = number.out.viewport_output.values().map(|v| v.repaint_delay);
    assert!(wait.min() > Some(std::time::Duration::ZERO), "it rests");
    number.focus();
    number.frame(pressed(egui::Key::ArrowUp));
    assert_eq!((number.value, number.changed), (1.0, true));
}

/// A field narrower than its column of arrows: drawn, finite and still stepped.
#[test]
fn a_very_narrow_spin_box_still_steps() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 5.0;
    for width in [0.0, 1.0, 12.0, 24.0] {
        let mut show = |input| {
            response(&ctx, input, |ui| {
                ui.add(SpinBox::new(&mut value, 0.0..=9.0).width(width))
            })
        };
        let _ = show(idle());
        let (out, field) = show(idle());
        assert!(field.rect.is_finite(), "{width}: {:?}", field.rect);
        for shape in flat(&out.shapes) {
            let bounds = shape.visual_bounding_rect();
            assert!(
                bounds.is_finite() || bounds == egui::Rect::NOTHING,
                "{width}"
            );
        }
        let _ = show(egui::RawInput {
            events: vec![egui::Event::PointerMoved(field.rect.center())],
            ..idle()
        });
        ctx.memory_mut(|m| m.request_focus(field.id));
        let _ = show(pressed(egui::Key::ArrowUp));
        let _ = show(pressed(egui::Key::ArrowDown));
        let _ = show(pressed(egui::Key::ArrowUp));
        let _ = show(pressed(egui::Key::ArrowDown));
        assert_eq!(value, 5.0, "{width}");
    }
    Ok(())
}

/// Under a theme that states no column and no arrow the arrows still stand in the field, one
/// above the other, and step.
#[test]
fn under_adwaita_the_arrows_stand_in_the_field() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).input.step_column, None, "the case");
    let mut number = Number::of(installed_still(&theme), 5.0);
    let (up, down) = (number.arrow("up")?, number.arrow("down")?);
    assert!(number.field.contains_rect(up) && number.field.contains_rect(down));
    assert_eq!((up.bottom(), up.left()), (down.top(), down.left()));
    for half in [up, down] {
        let drawn = flat(&number.out.shapes).into_iter().any(|shape| {
            let bounds = shape.visual_bounding_rect();
            bounds.is_positive() && half.expand(1.0).contains_rect(bounds)
        });
        assert!(drawn, "no arrow in {half:?}");
    }
    number.frame(moved(up.center()));
    number.frame(pointer(up.center(), true));
    assert_eq!(number.value, 6.0);
    Ok(())
}

#[test]
fn a_screen_reader_hears_and_sets_a_spin_button() -> TestResult {
    use egui::accesskit::{Action, ActionData, ActionRequest, Role as AkRole, TreeId};
    let mut number = Number::of(installed_still(&NtTheme::preset(Preset::KdeBreeze)), 100.0);
    let spoken = node(&number.out, number.id);
    assert_eq!(spoken.role(), AkRole::SpinButton);
    assert_eq!(spoken.numeric_value(), Some(100.0));
    assert_eq!(spoken.max_numeric_value(), Some(100.0));
    assert!(spoken.supports_action(Action::Decrement));
    assert!(!spoken.supports_action(Action::Increment));
    let id = number.id.accesskit_id();
    let ask = |action, data| egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: id,
            data,
        })],
        ..idle()
    };
    number.frame(ask(Action::Decrement, None));
    assert_eq!(number.value, 99.0);
    number.frame(ask(Action::SetValue, Some(ActionData::NumericValue(40.0))));
    assert_eq!(number.value, 40.0);
    Ok(())
}

#[test]
fn disabled_it_takes_no_step() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let off = light(&theme).input.step_arrow(WidgetState::DISABLED);
    let ctx = installed_still(&theme);
    let mut value = 5.0;
    let (_, shown) = response(&ctx, idle(), |ui| {
        ui.add(SpinBox::new(&mut value, 0.0..=9.0).enabled(false))
    });
    let up = ctx.read_response(shown.id.with("up")).ok_or("no arrow")?;
    let (out, _) = response(&ctx, pointer(up.rect.center(), true), |ui| {
        ui.add(SpinBox::new(&mut value, 0.0..=9.0).enabled(false))
    });
    assert_eq!(value, 5.0);
    let colour = flat(&out.shapes).into_iter().find_map(|shape| match shape {
        egui::Shape::Mesh(mesh) => mesh.vertices.iter().map(|v| v.color).max_by_key(|c| c.a()),
        _ => None,
    });
    assert_eq!(colour, reads::icon(&off));
    Ok(())
}

/// The colour of an arrow the pointer comes on fades in and out (K203).
#[test]
fn the_hover_colour_fades() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut value = 5.0;
    let mut draw = |time: f64, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            time: Some(time),
            events,
            ..idle()
        };
        response(&ctx, input, |ui| {
            ui.add(SpinBox::new(&mut value, 0.0..=9.0))
        })
    };
    let (_, shown) = draw(0.0, vec![]);
    let up = ctx.read_response(shown.id.with("up")).ok_or("no arrow")?;
    let on = vec![egui::Event::PointerMoved(up.rect.center())];
    let ink = |out: &egui::FullOutput| {
        flat(&out.shapes).into_iter().find_map(|shape| match shape {
            egui::Shape::Mesh(mesh) if up.rect.contains(mesh.calc_bounds().center()) => {
                mesh.vertices.iter().map(|v| v.color).max_by_key(|c| c.a())
            }
            _ => None,
        })
    };
    let rest = ink(&draw(0.01, vec![]).0);
    let _ = draw(1.0, on);
    let _ = draw(1.01, vec![]);
    let half = ink(&draw(1.05, vec![]).0);
    let full = ink(&draw(2.0, vec![]).0);
    assert!(
        rest != full && half != rest && half != full,
        "{rest:?} {half:?} {full:?}"
    );
    Ok(())
}
