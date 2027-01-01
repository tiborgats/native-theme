//! egui's own widgets in their role scopes, each drawn as the theme states it where egui's one
//! style slot serves two parts of it: the check box under a press, the flat button, the tab, the
//! number box, the field's line, the disabled looks.

use egui::{Color32, Event, PointerButton, Pos2, RawInput, Rect, Response, Ui, vec2};
use native_theme::{Preset, ResolvedTheme, Theme, ThemeContext, WidgetState as S};

use super::{TestResult, at_time, pass, preset_atlas, theme_atlas};
use crate::{
    NativeThemeUiExt as _, Role, RoleVariant, stroke_color_of, stroke_width_of, text_color_of,
};

mod progress;
mod slider;

fn light(preset: Preset) -> ResolvedTheme {
    Theme::preset(preset).resolve(&ThemeContext::light())
}

/// A context an atlas is installed on, and the passes run on it, a tenth of a second apart.
struct Stage {
    ctx: egui::Context,
    time: f64,
}

impl Stage {
    fn of(theme: &Theme) -> Result<Self, crate::Unmapped> {
        let ctx = egui::Context::default();
        theme_atlas(theme)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        Ok(Self { ctx, time: 0.0 })
    }

    /// One pass of `f` with `events`, the window focused.
    fn pass<R>(&mut self, events: Vec<Event>, mut f: impl FnMut(&mut Ui) -> R) -> (R, Shapes) {
        self.time += 0.1;
        let mut shown = None;
        let input = RawInput {
            events,
            focused: true,
            ..at_time(self.time)
        };
        let out = pass(&self.ctx, input, |ui| shown = Some(f(ui)));
        (
            shown.expect("the pass ran"),
            Shapes(out.shapes.into_iter().map(|c| c.shape).collect()),
        )
    }

    /// The last of three passes of `f` with no input.
    fn rest<R>(&mut self, mut f: impl FnMut(&mut Ui) -> R) -> (R, Shapes) {
        self.pass(Vec::new(), &mut f);
        self.pass(Vec::new(), &mut f);
        self.pass(Vec::new(), &mut f)
    }

    /// The pass after a click at `at`, its press and its release in passes of their own.
    fn clicked<R>(&mut self, at: Pos2, mut f: impl FnMut(&mut Ui) -> R) -> (R, Shapes) {
        self.pass(vec![Event::PointerMoved(at)], &mut f);
        self.pass(vec![button(at, true)], &mut f);
        self.pass(vec![button(at, false)], &mut f);
        self.rest(f)
    }
}

/// The primary button pressed or released at `at`.
fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// What a pass painted.
struct Shapes(Vec<egui::Shape>);

impl Shapes {
    /// Every shape, those of a `Shape::Vec` each by itself.
    fn flat(&self) -> Vec<&egui::Shape> {
        fn walk<'a>(shape: &'a egui::Shape, into: &mut Vec<&'a egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, into)),
                shape => into.push(shape),
            }
        }
        let mut flat = Vec::new();
        self.0.iter().for_each(|s| walk(s, &mut flat));
        flat
    }

    /// Where the text `words` was painted.
    fn text(&self, words: &str) -> Option<Rect> {
        self.flat().into_iter().find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == words => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
    }
}

/// A flat button stated with no outline (material-3's text button) draws none under the pointer
/// and pressed, where no rule states one for the state: egui's own hover and press lines stood
/// round it.
#[test]
fn a_flat_button_stated_without_an_outline_draws_none() -> TestResult {
    let r = light(Preset::Material3);
    let mut visuals = preset_atlas(Preset::Material3)?
        .scheme(egui::Theme::Light)
        .cell(Role::Button, RoleVariant::Normal)
        .visuals
        .clone();
    let notes = crate::flat_button(&r, egui::Theme::Light, &mut visuals);
    assert!(notes.is_empty(), "{notes:?}");
    for (state, entry) in [
        ("hovered", visuals.widgets.hovered),
        ("pressed", visuals.widgets.active),
    ] {
        let line = entry.bg_stroke;
        assert!(
            line.width <= 0.0 || line.color == Color32::TRANSPARENT,
            "{state}: {line:?}"
        );
    }
    Ok(())
}

/// A pressed check box and radio button keep the outline the theme states for the pointer over
/// them where no rule states one for the press, which has the pointer over it: under kde-breeze
/// egui's own press line, white in the light scheme, took its place.
#[test]
fn a_pressed_box_keeps_its_hover_line() -> TestResult {
    let r = light(Preset::KdeBreeze);
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let styles = atlas.scheme(egui::Theme::Light);
    for (role, part) in [
        (Role::Checkbox, r.checkbox.indicator(S::HOVER | S::PRESSED)),
        (Role::Radio, r.radio.indicator(S::HOVER | S::PRESSED)),
    ] {
        let want = stroke_color_of(&part).ok_or("kde-breeze states a hover line")?;
        let own = egui::Theme::Light
            .default_style()
            .visuals
            .widgets
            .active
            .bg_stroke
            .color;
        assert_ne!(want, own, "or the test proves nothing");
        let active = &styles
            .cell(role, RoleVariant::Normal)
            .visuals
            .widgets
            .active;
        assert_eq!(active.bg_stroke.color, want, "{role:?}");
    }
    for (role, part) in [
        (
            Role::Checkbox,
            r.checkbox.indicator(S::HOVER | S::PRESSED | S::CHECKED),
        ),
        (
            Role::Radio,
            r.radio.indicator(S::HOVER | S::PRESSED | S::CHECKED),
        ),
    ] {
        let want = stroke_color_of(&part).ok_or("kde-breeze states a checked line")?;
        let active = &styles
            .cell(role, RoleVariant::Selected)
            .visuals
            .widgets
            .active;
        assert_eq!(active.bg_stroke.color, want, "{role:?} checked");
    }
    Ok(())
}

/// The chosen tab keeps its line under the pointer and pressed: the scope's one outline is the
/// chosen tab's in every state, where the tab not chosen is stated with none (kde-breeze).
#[test]
fn the_chosen_tab_keeps_its_line_under_the_pointer() -> TestResult {
    let r = light(Preset::KdeBreeze);
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let w = &atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Tab, RoleVariant::Normal)
        .visuals
        .widgets;
    assert!(
        w.inactive.bg_stroke.width > 0.0,
        "or the test proves nothing"
    );
    for (state, entry) in [(S::HOVER, w.hovered), (S::PRESSED, w.active)] {
        let tab = crate::mapping::build::drawn_tab(&r.tab.tab(state | S::SELECTED));
        assert_eq!(
            (Some(entry.bg_stroke.color), Some(entry.bg_stroke.width)),
            (stroke_color_of(&tab), stroke_width_of(&tab)),
            "{state:?}"
        );
    }
    Ok(())
}

/// The disabled cells of the widgets egui draws whole: the slider's number box as the theme's
/// disabled push button, its label with it, the drop-down's line, and a tab bar's tabs and strip,
/// where kde-breeze states each.
#[test]
fn a_disabled_scope_dims_every_part_the_theme_states() -> TestResult {
    let r = light(Preset::KdeBreeze);
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let styles = atlas.scheme(egui::Theme::Light);
    let off = |role| &styles.cell(role, RoleVariant::Disabled).visuals;
    let on = |role| &styles.cell(role, RoleVariant::Normal).visuals;

    let (slider, button) = (off(Role::Slider), off(Role::Button));
    let (s, b) = (&slider.widgets, &button.widgets);
    assert_ne!(
        b.inactive.weak_bg_fill,
        on(Role::Button).widgets.inactive.weak_bg_fill,
        "or the test proves nothing"
    );
    assert_eq!(s.inactive.weak_bg_fill, b.inactive.weak_bg_fill);
    assert_eq!(s.inactive.bg_stroke, b.inactive.bg_stroke);
    assert_eq!(s.inactive.fg_stroke.color, b.inactive.fg_stroke.color);
    assert_eq!(
        s.noninteractive.fg_stroke.color,
        b.noninteractive.fg_stroke.color
    );

    let field = r.combo_box.field(S::DISABLED);
    assert_eq!(
        Some(off(Role::ComboBox).widgets.inactive.bg_stroke.color),
        stroke_color_of(&field)
    );
    assert_ne!(
        off(Role::ComboBox).widgets.inactive.bg_stroke.color,
        on(Role::ComboBox).widgets.inactive.bg_stroke.color
    );

    let tab = off(Role::Tab);
    let fill = |part: &native_theme::PartStyle| crate::fill_of(part, "the test's part");
    assert_eq!(
        Some(tab.widgets.inactive.weak_bg_fill),
        fill(&r.tab.tab(S::DISABLED))?
    );
    assert_eq!(
        Some(tab.selection.bg_fill),
        fill(&r.tab.tab(S::DISABLED | S::SELECTED))?
    );
    assert_eq!(
        Some(tab.widgets.inactive.bg_stroke.color),
        stroke_color_of(&crate::mapping::build::drawn_tab(
            &r.tab.tab(S::DISABLED | S::SELECTED)
        ))
    );
    let label = text_color_of(&r.tab.label(S::DISABLED));
    assert!(label.is_some(), "or the test proves nothing");
    assert_eq!(Some(tab.widgets.inactive.fg_stroke.color), label);
    assert_eq!(
        Some(tab.selection.stroke.color),
        text_color_of(&r.tab.label(S::DISABLED | S::SELECTED))
    );
    Ok(())
}

/// A `DragValue`'s number is lettered as the unit beside it, at the size of the text round it:
/// egui's own default letters the number in the button's font and the unit in the body's.
#[test]
fn a_number_is_as_large_as_its_unit() -> TestResult {
    let mut wrong = Vec::new();
    for preset in Preset::ALL {
        let mut stage = Stage::of(&Theme::preset(*preset))?;
        for role in [None, Some(Role::Slider), Some(Role::Input)] {
            let (_, shapes) = stage.rest(|ui| {
                let mut number = 20.0;
                in_role(ui, role, |ui| {
                    ui.add(egui::DragValue::new(&mut number).suffix(" kg"));
                });
            });
            let sizes: Vec<f32> = shapes
                .flat()
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Text(text) => Some(text),
                    _ => None,
                })
                .flat_map(|text| {
                    text.galley
                        .job
                        .sections
                        .iter()
                        .map(|s| s.format.font_id.size)
                })
                .collect();
            if sizes.len() < 2 || sizes.iter().any(|size| Some(size) != sizes.first()) {
                wrong.push(format!("{preset:?} {role:?}: {sizes:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// `f` in the scope of `role`, or in the `Ui` as it is.
fn in_role<R>(ui: &mut Ui, role: Option<Role>, f: impl FnOnce(&mut Ui) -> R) -> R {
    match role {
        Some(role) => ui.native_scope(role, RoleVariant::Normal, f).inner,
        None => f(ui),
    }
}

/// A click on a number box, which turns it into the field it is typed in, moves what is under it
/// not at all: the field's line held the body's line spacing, which the box at rest has none of, 1
/// to 4 points.
#[test]
fn a_click_on_a_number_box_moves_nothing_under_it() -> TestResult {
    let mut wrong = Vec::new();
    for preset in Preset::ALL {
        for role in [Role::Slider, Role::Input] {
            let mut stage = Stage::of(&Theme::preset(*preset))?;
            let mut number = 20.0;
            let mut show = |ui: &mut Ui| {
                let shown = ui.native_scope(role, RoleVariant::Normal, |ui| match role {
                    Role::Slider => ui.add(egui::Slider::new(&mut number, 0.0..=100.0)),
                    _ => ui.add(egui::DragValue::new(&mut number)),
                });
                (shown.inner, ui.label("under it").rect.top())
            };
            let ((slider, before), _) = stage.rest(&mut show);
            let at = slider.rect.right_center() - vec2(12.0, 0.0);
            let ((_, after), _) = stage.clicked(at, &mut show);
            assert!(
                stage.ctx.memory(|m| m.focused()).is_some(),
                "{preset:?} {role:?}: the click was to open the field"
            );
            if (after - before).abs() > 0.01 {
                wrong.push(format!("{preset:?} {role:?}: {before} to {after}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A drop zone is the theme's list surface, and has the list's drop line under what may be dropped
/// there: outside [`crate::drop_zone`] egui fills it from the scroll handle's entry.
#[test]
fn a_drop_zone_is_a_list_surface() -> TestResult {
    let r = light(Preset::KdeBreeze);
    let mut stage = Stage::of(&Theme::preset(Preset::KdeBreeze))?;
    let mut show = |ui: &mut Ui| {
        ui.scope(|ui| {
            let notes = crate::drop_zone(&r, egui::Theme::Light, ui.visuals_mut());
            assert!(notes.is_empty(), "{notes:?}");
            let (zone, _) = ui.dnd_drop_zone::<u8, ()>(egui::Frame::default(), |ui| {
                ui.set_min_size(vec2(60.0, 60.0));
            });
            zone.response.rect
        })
        .inner
    };
    let zone = |shapes: &Shapes, at: Rect| {
        shapes.flat().into_iter().find_map(|shape| match shape {
            egui::Shape::Rect(rect) if at.contains_rect(rect.rect.shrink(1.0)) => {
                Some((rect.fill, rect.stroke.color))
            }
            _ => None,
        })
    };
    let (at, shapes) = stage.rest(&mut show);
    let fill = crate::fill_of(&r.list.container(S::NONE), "the test's surface")?;
    assert!(fill.is_some(), "or the test proves nothing");
    assert_eq!(zone(&shapes, at).map(|(fill, _)| fill), fill);

    egui::DragAndDrop::set_payload(&stage.ctx, 1_u8);
    let over = vec![Event::PointerMoved(at.center()), button(at.center(), true)];
    stage.pass(over, &mut show);
    let (_, shapes) = stage.pass(Vec::new(), &mut show);
    let line = stroke_color_of(&r.list.drop_indicator(S::NONE));
    assert!(line.is_some(), "or the test proves nothing");
    assert_eq!(zone(&shapes, at).map(|(_, line)| line), line);
    Ok(())
}

/// A slider with its number beside it, in the slider's scope.
fn slider(ui: &mut Ui, number: &mut f64, variant: RoleVariant) -> Response {
    let off = variant == RoleVariant::Disabled;
    ui.native_scope(Role::Slider, variant, |ui| {
        ui.add_enabled(
            !off,
            egui::Slider::new(number, 0.0..=100.0).text("the slider"),
        )
    })
    .inner
}

/// The one handle a slider's pass painted.
fn handle(shapes: &Shapes) -> Option<egui::epaint::CircleShape> {
    shapes.flat().into_iter().find_map(|shape| match shape {
        egui::Shape::Circle(circle) => Some(*circle),
        _ => None,
    })
}

/// egui's slider has the handle the theme states, at rest and under a press, its fill the
/// handle's and not the rail's, its line the handle's and not the text's where the theme states
/// one (material-3 states none: egui's own stays), and its diameter the theme's whatever the
/// width of the line; a disabled one the disabled handle's.
#[test]
fn a_sliders_handle_is_the_themes() -> TestResult {
    let mut judged = 0;
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let r = light(preset);
        for (variant, state) in [
            (RoleVariant::Normal, S::NONE),
            (RoleVariant::Disabled, S::DISABLED),
        ] {
            let mut stage = Stage::of(&Theme::preset(preset))?;
            let mut number = 20.0;
            let (_, shapes) = stage.rest(|ui| slider(ui, &mut number, variant));
            let knob = handle(&shapes).ok_or("no handle painted")?;
            let part = r.slider.thumb(state);
            let shown = if state == S::DISABLED {
                let styles = preset_atlas(preset)?;
                let cell = styles
                    .scheme(egui::Theme::Light)
                    .cell(Role::Slider, variant)
                    .clone();
                cell.visuals.disabled_alpha()
            } else {
                1.0
            };
            let fade = |color: Color32| {
                if shown < 1.0 {
                    color.gamma_multiply(shown)
                } else {
                    color
                }
            };
            let fill = crate::fill_of(&part, "the test's handle")?.ok_or("no handle fill")?;
            assert_eq!(knob.fill, fade(fill), "{preset:?} {state:?}");
            if let (Some(color), Some(width)) = (stroke_color_of(&part), stroke_width_of(&part))
                && width > 0.0
            {
                let line = crate::stroke_color_over(&part, color, Some(fill));
                assert_eq!(knob.stroke.color, fade(line), "{preset:?} {state:?}");
                assert!((knob.stroke.width - width).abs() < 0.01, "{preset:?}");
                judged += 1;
            }
            let wide = part.min_size[0].ok_or("no handle diameter")?;
            let drawn = 2.0 * (knob.radius + knob.stroke.width);
            assert!(
                (drawn - wide).abs() < 0.1,
                "{preset:?} {state:?}: {drawn} for {wide}"
            );
        }
    }
    assert!(judged > 0, "no handle with a line: nothing proved of it");
    Ok(())
}

/// The line of egui's slider's handle is as wide as the theme states it for the handle's state,
/// inside one diameter: at rest, under the pointer, held, with the focus and disabled, each
/// width another here. With the resting width in every state each of them fails but the rest.
#[test]
fn a_sliders_handles_line_is_as_wide_as_its_state_states() -> TestResult {
    let patch: String = [
        ("", 1.0),
        ("\"focused\"", 2.0),
        ("\"hover\"", 3.0),
        ("\"pressed\"", 4.0),
        ("\"disabled\"", 5.0),
    ]
    .map(|(state, width)| {
        format!(
            "[[widgets.slider.rules]]\nstates = [{state}]\n\
             thumb.stroke = {{ width = {width:.1}, color = \"#102030\" }}\n"
        )
    })
    .concat();
    let theme = Theme::preset(Preset::KdeBreeze);
    let theme = theme.with_patch(native_theme::ThemePatch::from_toml(&patch)?);
    let wide = light(Preset::KdeBreeze).slider.thumb(S::NONE).min_size[0];
    let wide = wide.ok_or("no handle diameter")?;
    let check = |shapes: &Shapes, width: f32, state: &str| -> Result<Pos2, String> {
        let knob = handle(shapes).ok_or("no handle painted")?;
        assert!(
            (knob.stroke.width - width).abs() < 0.01,
            "{state}: {knob:?}"
        );
        let drawn = 2.0 * (knob.radius + knob.stroke.width);
        assert!((drawn - wide).abs() < 0.1, "{state}: {drawn} for {wide}");
        Ok(knob.center)
    };
    let mut number = 20.0;
    let mut stage = Stage::of(&theme)?;
    let (_, shapes) = stage.rest(|ui| slider(ui, &mut number, RoleVariant::Disabled));
    check(&shapes, 5.0, "disabled")?;

    let mut stage = Stage::of(&theme)?;
    let mut show = |ui: &mut Ui| slider(ui, &mut number, RoleVariant::Normal);
    let (own, shapes) = stage.rest(&mut show);
    let center = check(&shapes, 1.0, "at rest")?;
    stage.pass(vec![Event::PointerMoved(center)], &mut show);
    let (_, shapes) = stage.rest(&mut show);
    check(&shapes, 3.0, "under the pointer")?;
    stage.pass(vec![button(center, true)], &mut show);
    let (_, shapes) = stage.rest(&mut show);
    check(&shapes, 4.0, "held")?;
    stage.pass(vec![button(center, false)], &mut show);
    stage.pass(vec![Event::PointerGone], &mut show);
    stage.ctx.memory_mut(|m| m.request_focus(own.id));
    let (_, shapes) = stage.rest(&mut show);
    check(&shapes, 2.0, "with the focus")?;
    Ok(())
}

/// The box of a slider's number is the theme's push button as a `DragValue` outside the scope is,
/// its corners and its size, and the rail and the handle are in its middle, to a device pixel.
#[test]
fn a_sliders_number_box_is_the_push_buttons() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let mut stage = Stage::of(&Theme::preset(preset))?;
        let mut number = 20.0;
        let ((), shapes) = stage.rest(|ui| {
            slider(ui, &mut number, RoleVariant::Normal);
            ui.add(egui::DragValue::new(&mut number));
        });
        let words = shapes.text("20").ok_or("no number painted")?;
        let knob = handle(&shapes).ok_or("no handle painted")?;
        let boxes: Vec<&egui::epaint::RectShape> = shapes
            .flat()
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.rect.height() > words.height() => Some(rect),
                _ => None,
            })
            .collect();
        let [in_slider, alone] = boxes.as_slice() else {
            return Err(format!("{preset:?}: two boxes wanted, {boxes:?}").into());
        };
        assert_eq!(
            in_slider.corner_radius, alone.corner_radius,
            "{preset:?}: the corners"
        );
        assert_eq!(
            in_slider.rect.height(),
            alone.rect.height(),
            "{preset:?}: the height"
        );
        assert_eq!(in_slider.stroke, alone.stroke, "{preset:?}: the line");
        let off = in_slider.rect.center().y - knob.center.y;
        assert!(off.abs() <= 1.0, "{preset:?}: the handle {off} off");
    }
    Ok(())
}

/// A press on the lower part of a slider's handle moves it, where the handle is drawn under the
/// place egui laid it (material-3, whose number is higher than its slider): the press is off that
/// place and within `interaction.interact_radius` of it, by which egui finds the slider. The test
/// guards that; the scope does nothing for it.
#[test]
fn a_sliders_handle_is_held_where_it_is_drawn() -> TestResult {
    let mut stage = Stage::of(&Theme::preset(Preset::Material3))?;
    let mut number = 20.0;
    let (_, shapes) = stage.rest(|ui| slider(ui, &mut number, RoleVariant::Normal));
    let knob = handle(&shapes).ok_or("no handle painted")?;
    let at = knob.center + vec2(0.0, knob.radius - 1.0);
    for events in [
        vec![Event::PointerMoved(at)],
        vec![button(at, true)],
        vec![Event::PointerMoved(at + vec2(30.0, 0.0))],
    ] {
        stage.pass(events, |ui| slider(ui, &mut number, RoleVariant::Normal));
    }
    assert!(number > 20.0, "{number}");
    Ok(())
}

/// The text selected in a slider's number box is on the text selection's fill, as in any other
/// field, where egui has it on the rail's filled part's.
#[test]
fn a_sliders_selected_number_is_on_the_text_selections_fill() -> TestResult {
    let mut judged = 0;
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let atlas = preset_atlas(preset)?;
        let styles = atlas.scheme(egui::Theme::Light);
        let wanted = styles.base.visuals.selection.bg_fill;
        let rail = styles
            .cell(Role::Slider, RoleVariant::Normal)
            .visuals
            .selection
            .bg_fill;
        if wanted == rail {
            continue;
        }
        let mut stage = Stage::of(&Theme::preset(preset))?;
        let mut number = 20.0;
        let (_, shapes) = stage.rest(|ui| slider(ui, &mut number, RoleVariant::Normal));
        let at = shapes.text("20").ok_or("no number painted")?.center();
        let (_, shapes) = stage.clicked(at, |ui| slider(ui, &mut number, RoleVariant::Normal));
        let lit: Vec<Color32> = shapes
            .flat()
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text),
                _ => None,
            })
            .flat_map(|text| text.galley.rows.iter())
            .flat_map(|row| row.visuals.mesh.vertices.iter())
            .filter(|vertex| vertex.uv == egui::epaint::WHITE_UV)
            .map(|vertex| vertex.color)
            .collect();
        assert!(lit.contains(&wanted), "{preset:?}: {lit:?}");
        assert!(!lit.contains(&rail), "{preset:?}: {lit:?}");
        judged += 1;
    }
    assert!(judged > 0, "one fill serves both: nothing proved");
    Ok(())
}

/// The caret of an application's own `TextEdit` in the field's scope answers the keys as the
/// theme states it, a field of one line `input.caret_typing` and a text area
/// `text_area.caret_typing`: kde-breeze's shows at the press of a key that changes nothing, where
/// egui's blink has it hidden, a field of one line's then for a shown half after the release, a
/// text area's until the blink's next turn.
#[test]
fn the_caret_of_a_text_edit_answers_the_keys() -> TestResult {
    use native_theme::CaretTyping;
    let r = light(Preset::KdeBreeze);
    assert_eq!(r.input.caret_typing, Some(CaretTyping::SolidUntilRelease));
    assert_eq!(r.text_area.caret_typing, Some(CaretTyping::ShownAtPress));
    let cursor = preset_atlas(Preset::KdeBreeze)?
        .scheme(egui::Theme::Light)
        .cell(Role::Input, RoleVariant::Normal)
        .visuals
        .text_cursor;
    let (on, off) = (
        f64::from(cursor.on_duration),
        f64::from(cursor.off_duration),
    );
    for area in [false, true] {
        let mut stage = Stage::of(&Theme::preset(Preset::KdeBreeze))?;
        let id = egui::Id::unique("the field");
        let mut words = String::from("words");
        let mut lay = |stage: &mut Stage, time: f64, events: Vec<Event>, focus: bool| {
            stage.time = time - 0.1;
            let (_, shapes) = stage.pass(events, |ui| {
                if focus {
                    ui.ctx().memory_mut(|m| m.request_focus(id));
                }
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    let edit = if area {
                        let edit = egui::TextEdit::multiline(&mut words);
                        match crate::text_area_frame(ui, id, &r) {
                            Ok((frame, _)) => edit.frame(frame),
                            Err(_) => edit,
                        }
                    } else {
                        egui::TextEdit::singleline(&mut words)
                    };
                    ui.add(edit.id(id))
                });
            });
            shapes.flat().into_iter().any(|shape| {
                matches!(shape, egui::Shape::LineSegment { points: [top, bottom], .. }
                    if top.x == bottom.x)
            })
        };
        let key = |key: egui::Key, pressed: bool| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let end = |pressed: bool| key(egui::Key::End, pressed);
        for time in [10.0, 10.01, 10.02] {
            lay(&mut stage, time, Vec::new(), true);
        }
        // the caret at the end from here on, so that no later key changes anything
        lay(&mut stage, 10.03, vec![end(true)], false);
        lay(&mut stage, 10.04, vec![end(false)], false);
        assert!(
            !lay(&mut stage, 10.04 + on + 0.5 * off, Vec::new(), false),
            "area {area}: the blink's hidden half"
        );
        let shift = vec![key(egui::Key::ShiftLeft, true)];
        assert!(
            !lay(&mut stage, 10.04 + on + 0.55 * off, shift, false),
            "area {area}: a modifier's press leaves the blink alone (K955)"
        );
        let pressed = 10.04 + on + 0.6 * off;
        assert!(
            lay(&mut stage, pressed, vec![end(true)], false),
            "area {area}: shown at the press"
        );
        if area {
            // shown until the blink's next turn, where it hides, whatever the key's release; the
            // blink started up to 0.04 s before the last key, at the focus
            let turn = pressed + 0.4 * off;
            assert!(lay(&mut stage, turn - 0.05, vec![end(false)], false));
            assert!(!lay(&mut stage, turn + 0.01, Vec::new(), false));
            continue;
        }
        let released = pressed + 0.9 * on;
        assert!(lay(&mut stage, released, vec![end(false)], false));
        assert!(
            lay(&mut stage, released + 0.5 * on, Vec::new(), false),
            "area {area}: shown from the release on"
        );
        assert!(
            !lay(&mut stage, released + on + 0.5 * off, Vec::new(), false),
            "area {area}: hidden a shown half later"
        );
    }
    Ok(())
}

/// A one-line `TextEdit` in the field's scope has its text in the middle of its box, to within a
/// device pixel, also where the theme states no padding above and below it (adwaita): egui lays
/// the text at the top of the least height.
#[test]
fn a_fields_text_is_in_the_middle_of_its_box() -> TestResult {
    let mut wrong = Vec::new();
    for preset in Preset::ALL {
        let mut stage = Stage::of(&Theme::preset(*preset))?;
        let (field, shapes): (Response, _) = stage.rest(|ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                ui.text_edit_singleline(&mut String::from("Words"))
            })
            .inner
        });
        let text = shapes.text("Words").ok_or("no text painted")?;
        let (above, below) = (
            text.top() - field.rect.top(),
            field.rect.bottom() - text.bottom(),
        );
        if (above - below).abs() > 1.0 {
            wrong.push(format!("{preset:?}: {above} above, {below} below"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}
