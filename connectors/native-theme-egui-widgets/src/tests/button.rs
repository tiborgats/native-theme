//! E4: the button that is on, its states' looks, its place in the Tab order and its node.

use super::*;

use crate::button::{Button, ButtonKind};
use native_theme_egui::native_theme::{ButtonQuery, WidgetState as S};

/// How a test brings a button into a state before the pass it reads: none (at rest), the
/// pointer moved over it, the pointer pressed on it and held, or a Tab.
#[derive(Clone, Copy, Debug)]
enum Drive {
    Rest,
    Hovered,
    Pressed,
    Focused,
}

/// Three passes of `add` on `ctx`: one to lay it out, one that brings it into `drive`'s state,
/// and the pass read, which draws the look of the state the second left.
fn driven(
    ctx: &egui::Context,
    drive: Drive,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::FullOutput, egui::Response) {
    let (_, laid) = response(ctx, idle(), &mut add);
    let centre = laid.rect.center();
    let input = match drive {
        Drive::Rest => idle(),
        Drive::Hovered => egui::RawInput {
            events: vec![egui::Event::PointerMoved(centre)],
            focused: true,
            ..Default::default()
        },
        Drive::Pressed => pointer(centre, true),
        Drive::Focused => tab(),
    };
    let _ = response(ctx, input, &mut add);
    response(ctx, idle(), &mut add)
}

/// What a pass painted of a button: the first rectangle of the response's own rect that shows
/// (a fill or a stroke), its fill and stroke; and the colour of the label `text`.
type Painted = (Option<(egui::Color32, egui::Stroke)>, Option<egui::Color32>);

fn painted(out: &egui::FullOutput, rect: egui::Rect, text: &str) -> Painted {
    let frame = rects(out)
        .into_iter()
        .find(|r| {
            (r.rect.center() - rect.center()).length() < 1.0
                && (r.rect.size() - rect.size()).length() < 2.0
                && (r.fill.a() > 0 || (r.stroke.width > 0.0 && r.stroke.color.a() > 0))
                && r.rect.is_positive()
        })
        .map(|r| (r.fill, r.stroke));
    let label = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.fallback_color),
        _ => None,
    });
    (frame, label)
}

/// The theme's answer for a push button (`button.body` and `.label`) or a tool button
/// (`toolbar.button` and `.button_label`) at `state`: the fill, the outline as the connector
/// hands it to egui, and the label's colour, each where stated.
type Answer = (
    Option<egui::Color32>,
    Option<egui::Stroke>,
    Option<egui::Color32>,
);

fn answer(r: &Resolved, tool: bool, state: S) -> Answer {
    use native_theme_egui::{
        fill_of, stroke_color_of, stroke_color_over, stroke_width_of, text_color_of,
    };
    let (body, label) = if tool {
        (r.toolbar.button(state), r.toolbar.button_label(state))
    } else {
        (
            r.button.body(ButtonQuery::new(state)),
            r.button.label(ButtonQuery::new(state)),
        )
    };
    let fill = fill_of(&body, "the button's fill").unwrap();
    let stroke = stroke_color_of(&body)
        .zip(stroke_width_of(&body))
        .map(|(color, width)| egui::Stroke::new(width, stroke_color_over(&body, color, fill)));
    (fill, stroke, text_color_of(&label))
}

/// A push and a tool button, on and off, at rest, hovered, pressed, focused by a key and
/// disabled, under kde-breeze light: the frame's fill and outline and the label's colour are the
/// theme's answer at that state, with `CHECKED` where the button is on. A tool button that is
/// off shows no frame at rest or disabled, egui's `Inactive` look of a frame hidden while
/// inactive.
#[test]
fn a_button_that_is_on_takes_each_states_look() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    assert_ne!(
        answer(&r, false, S::NONE),
        answer(&r, false, S::CHECKED),
        "the test proves nothing"
    );
    let drives = [
        (Drive::Rest, S::NONE, true),
        (Drive::Hovered, S::HOVER, true),
        (Drive::Pressed, S::HOVER | S::PRESSED, true),
        (Drive::Focused, S::FOCUS_VISIBLE, true),
        (Drive::Rest, S::DISABLED, false),
    ];
    for (kind, tool) in [(ButtonKind::Push, false), (ButtonKind::Tool, true)] {
        let mut compared = 0;
        for selected in [false, true] {
            let checked = if selected { S::CHECKED } else { S::NONE };
            for (drive, state, enabled) in drives {
                let ctx = installed(&theme);
                let add = |ui: &mut egui::Ui| {
                    ui.add(
                        Button::new("Bold")
                            .kind(kind)
                            .selected(selected)
                            .enabled(enabled),
                    )
                };
                let (out, shown) = driven(&ctx, drive, add);
                let (frame, label) = painted(&out, shown.rect, "Bold");
                let (fill, stroke, text) = answer(&r, tool, state | checked);
                let at = format!("{kind:?}, on {selected}, {drive:?} {state:?}");
                if tool && !selected && matches!(state, S::NONE | S::DISABLED) {
                    assert_eq!(frame, None, "{at}: no frame at rest");
                } else {
                    let (drawn_fill, drawn_stroke) = frame.ok_or(format!("{at}: no frame"))?;
                    compared += usize::from(fill.is_some()) + usize::from(stroke.is_some());
                    if let Some(fill) = fill {
                        assert_eq!(drawn_fill, fill, "{at}: the fill");
                    }
                    if let Some(stroke) = stroke {
                        assert_eq!(drawn_stroke, stroke, "{at}: the outline");
                    }
                }
                let text = text.ok_or(format!("{at}: kde-breeze states the label"))?;
                assert_eq!(label, Some(text), "{at}: the label");
            }
        }
        assert!(compared > 0, "{kind:?}: the frame proves nothing");
    }
    Ok(())
}

/// A button focused by the program (`Response::request_focus`), with no key, asks `FOCUSED`:
/// under kde-breeze its outline is the resting one, where a focus that followed a key takes the
/// Highlight pen (`FOCUS_VISIBLE`).
#[test]
fn a_button_focused_by_the_program_takes_the_focused_look() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let (focused, visible) = (
        answer(&r, false, S::FOCUSED),
        answer(&r, false, S::FOCUS_VISIBLE),
    );
    assert_ne!(
        focused.1, visible.1,
        "kde-breeze pens a focus that followed a key"
    );
    assert_eq!(focused.1, answer(&r, false, S::NONE).1);
    let ctx = installed(&theme);
    let mut first = true;
    let mut add = |ui: &mut egui::Ui| {
        let shown = ui.add(Button::new("OK"));
        if first {
            shown.request_focus();
            first = false;
        }
        shown
    };
    let _ = response(&ctx, idle(), &mut add);
    let (out, shown) = response(&ctx, idle(), &mut add);
    assert!(shown.has_focus());
    let (frame, _) = painted(&out, shown.rect, "OK");
    let (_, stroke) = frame.ok_or("a frame")?;
    assert_eq!(Some(stroke), focused.1);
    Ok(())
}

/// Tab skips a tool button where the theme says it takes no focus
/// (`toolbar.button_takes_focus = false`), and stops on it where nothing is stated.
#[test]
fn tab_skips_a_tool_button_where_the_theme_says_so() {
    let unstated = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(light(&unstated).toolbar.button_takes_focus, None);
    let skipping = patched_theme(
        Preset::KdeBreeze,
        "[widgets.toolbar]\nbutton_takes_focus = false\n",
    );
    for (theme, skips) in [(unstated, false), (skipping, true)] {
        let ctx = installed(&theme);
        let ids = std::cell::Cell::new([egui::Id::NULL; 3]);
        let add = |ui: &mut egui::Ui| {
            ids.set([
                ui.add(Button::new("Open")).id,
                ui.add(Button::new("Bold").kind(ButtonKind::Tool)).id,
                ui.add(Button::new("Save")).id,
            ]);
        };
        let _ = pass(&ctx, idle(), add);
        let _ = pass(&ctx, tab(), add);
        let _ = pass(&ctx, idle(), add);
        let [open, bold, save] = ids.get();
        assert_eq!(ctx.memory(|m| m.focused()), Some(open), "skips {skips}");
        let _ = pass(&ctx, tab(), add);
        let _ = pass(&ctx, idle(), add);
        let want = if skips { save } else { bold };
        assert_eq!(ctx.memory(|m| m.focused()), Some(want), "skips {skips}");
    }
}

/// A button's node is a `Button` with its label, whether it is enabled, and whether it is on
/// where the application said (egui's `toggled`); a button never said on or off is no toggle.
#[test]
fn a_button_reports_its_state() {
    use egui::accesskit;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut ids = [egui::Id::NULL; 3];
    let out = pass(&ctx, idle(), |ui| {
        ids = [
            ui.add(Button::new("Bold").kind(ButtonKind::Tool).selected(true))
                .id,
            ui.add(Button::new("Italic").selected(false).enabled(false))
                .id,
            ui.add(Button::new("Save").kind(ButtonKind::Default)).id,
        ];
    });
    let [on, off, plain] = ids.map(|id| node(&out, id));
    for n in [&on, &off, &plain] {
        assert_eq!(n.role(), accesskit::Role::Button);
    }
    assert_eq!(on.label(), Some("Bold"));
    assert_eq!(on.toggled(), Some(accesskit::Toggled::True));
    assert!(!on.is_disabled());
    assert_eq!(off.toggled(), Some(accesskit::Toggled::False));
    assert!(off.is_disabled());
    assert_eq!(plain.toggled(), None);
}
