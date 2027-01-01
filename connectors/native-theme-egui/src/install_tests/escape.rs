//! Escape with the focus in a text field (kde-more.md K264): KDE's `QLineEdit`, `QPlainTextEdit`
//! and `QTextEdit` ignore the key, so the focus stays on the field and its text, cursor and
//! selection do not change, after one press or two.

use egui::text::{CCursor, CCursorRange};

use native_theme::{Preset, Theme};

use super::{bare_context, key_event, pass, patched, preset_atlas, theme_atlas};
use crate::{NativeThemeUiExt, Role, RoleVariant};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The text the fields hold, as K264's: "hello world" and a second line in a text area.
const SINGLE: &str = "hello world";
const MULTI: &str = "hello world\nsecond line";

/// The field a test presses Escape in.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// A single-line `TextEdit`.
    Single,
    /// A multi-line `TextEdit`.
    Multi,
    /// A multi-line `TextEdit` of twenty lines in a `ScrollArea` 60 high, egui's usual text
    /// area: the field reaches past the room the scope allocated.
    Scrolled,
    /// A single-line `TextEdit` 200 below the top of a `ScrollArea` 60 high held at its start:
    /// the field is wholly out of view.
    OutOfView,
}

impl Kind {
    fn text(self) -> String {
        match self {
            Self::Single | Self::OutOfView => SINGLE.to_owned(),
            Self::Multi => MULTI.to_owned(),
            Self::Scrolled => (1..=20)
                .map(|n| format!("hello world {n}"))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// What a field is after a pass: whether it has the focus, its text, its cursor's two ends, and
/// whether the pass asked the platform to interrupt the IME's composition.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    focused: bool,
    text: String,
    ends: Option<(usize, usize)>,
    interrupted: bool,
}

/// A field of `kind` in the `Role::Input` scope of an installed kde-breeze atlas, focused with
/// characters 2 to 7 selected, the cursor at 7, or with the cursor at 3 alone; then what it is
/// after each of two passes that press Escape and a pass at rest.
fn escaped(kind: Kind, selected: bool) -> Res<Vec<Seen>> {
    escaped_under(&Theme::preset(Preset::KdeBreeze), kind, selected)
}

/// [`escaped`] under `theme`'s atlas.
fn escaped_under(theme: &Theme, kind: Kind, selected: bool) -> Res<Vec<Seen>> {
    let ctx = bare_context();
    theme_atlas(theme)?.install(&ctx);
    let id = egui::Id::unique("field");
    let mut text = kind.text();
    let mut focused = false;
    let mut show = |ctx: &egui::Context, input: egui::RawInput, text: &mut String| {
        let out = pass(ctx, input, |ui| {
            let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| match kind {
                Kind::Single => ui.add(egui::TextEdit::singleline(text).id(id)),
                Kind::Multi => ui.add(egui::TextEdit::multiline(text).id(id)),
                Kind::Scrolled => {
                    egui::ScrollArea::vertical()
                        .max_height(60.0)
                        .show(ui, |ui| ui.add(egui::TextEdit::multiline(text).id(id)))
                        .inner
                }
                Kind::OutOfView => {
                    egui::ScrollArea::vertical()
                        .max_height(60.0)
                        .vertical_scroll_offset(0.0)
                        .show(ui, |ui| {
                            ui.add_space(200.0);
                            ui.add(egui::TextEdit::singleline(text).id(id))
                        })
                        .inner
                }
            });
            focused = shown.inner.has_focus();
        });
        let interrupted = out
            .platform_output
            .ime
            .is_some_and(|ime| ime.should_interrupt_composition);
        (focused, interrupted)
    };
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    let mut state = egui::TextEdit::load_state(&ctx, id).ok_or("the field keeps a state")?;
    let range = if selected {
        CCursorRange::two(CCursor::new(2), CCursor::new(7))
    } else {
        CCursorRange::one(CCursor::new(3))
    };
    state.cursor.set_char_range(Some(range));
    state.store(&ctx, id);
    let _ = show(&ctx, egui::RawInput::default(), &mut text);
    let escape = || egui::RawInput {
        events: vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let mut seen = Vec::new();
    for input in [escape(), escape(), egui::RawInput::default()] {
        let (focused, interrupted) = show(&ctx, input, &mut text);
        let ends = egui::TextEdit::load_state(&ctx, id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| (range.secondary.index.0, range.primary.index.0));
        seen.push(Seen {
            focused,
            text: text.clone(),
            ends,
            interrupted,
        });
    }
    Ok(seen)
}

/// One pass of a single-line field `id` in a `Role::Input` scope, the field asking the focus in
/// the pass where `ask`; run by `Context::run_ui`, or where `bare` by `Context::begin_pass` and
/// `end_pass`, which run no plugin's `on_begin_pass`. Whether the field has the focus after it,
/// and whether the pass interrupted the IME's composition.
fn single_pass(
    ctx: &egui::Context,
    id: egui::Id,
    input: egui::RawInput,
    ask: bool,
    bare: bool,
) -> (bool, bool) {
    let mut text = SINGLE.to_owned();
    let mut focused = false;
    let mut show = |ui: &mut egui::Ui| {
        let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
            let field = ui.add(egui::TextEdit::singleline(&mut text).id(id));
            if ask {
                field.request_focus();
            }
            field
        });
        focused = shown.inner.has_focus();
    };
    let mut out = if bare {
        ctx.begin_pass(input);
        ctx.root_ui(|ui| show(ui));
        ctx.end_pass()
    } else {
        ctx.run_ui(input, |ui| show(ui))
    };
    out.textures_delta.clear();
    let interrupted = out
        .platform_output
        .ime
        .is_some_and(|ime| ime.should_interrupt_composition);
    (focused, interrupted)
}

fn escape_input() -> egui::RawInput {
    egui::RawInput {
        events: vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)],
        ..Default::default()
    }
}

/// A field that had the focus a pass before keeps it at Escape without the plugin giving it
/// again, so also where the passes run by `Context::begin_pass`; one that got it in the pass
/// before is given it again, which interrupts the IME's composition, and where the passes run
/// by `Context::begin_pass`, with no `on_begin_pass`, it lets the focus go as egui's own field.
#[test]
fn escape_right_after_the_focus_came_is_given_back() -> Res<()> {
    for bare in [false, true] {
        let ctx = bare_context();
        preset_atlas(native_theme::Preset::KdeBreeze)?.install(&ctx);
        let id = egui::Id::unique("field");
        let rest = egui::RawInput::default;
        let _ = single_pass(&ctx, id, rest(), false, bare);
        let _ = single_pass(&ctx, id, rest(), true, bare);
        let _ = single_pass(&ctx, id, rest(), false, bare);
        assert_eq!(
            single_pass(&ctx, id, escape_input(), false, bare),
            (true, false),
            "focused long before, begin_pass {bare}"
        );

        let ctx = bare_context();
        preset_atlas(native_theme::Preset::KdeBreeze)?.install(&ctx);
        let _ = single_pass(&ctx, id, rest(), false, bare);
        let _ = single_pass(&ctx, id, rest(), true, bare);
        let seen = single_pass(&ctx, id, escape_input(), false, bare);
        let kept = if bare { (false, false) } else { (true, true) };
        assert_eq!(seen, kept, "focused in the pass before, begin_pass {bare}");
    }
    Ok(())
}

/// A single-line and a multi-line field, a multi-line field taller than the scroll area it is
/// in, and a field its scroll area holds wholly out of view, keep the focus, their text, their
/// cursor and their selection at Escape, pressed once and again, as KDE's fields do (K264), and
/// the IME's composition is not interrupted; egui's `TextEdit` alone lets the focus go.
#[test]
fn escape_leaves_a_focused_field_as_it_is() -> Res<()> {
    for kind in [Kind::Single, Kind::Multi, Kind::Scrolled, Kind::OutOfView] {
        for selected in [true, false] {
            let ends = if selected { (2, 7) } else { (3, 3) };
            let kept = Seen {
                focused: true,
                text: kind.text(),
                ends: Some(ends),
                interrupted: false,
            };
            let seen = escaped(kind, selected)?;
            assert!(
                seen.iter().all(|seen| *seen == kept),
                "{kind:?}, selected {selected}: {seen:?}"
            );
        }
    }
    Ok(())
}

/// N5 (`input.interaction`): a theme that states none has egui's field at Escape: the first press
/// lets the focus go, where kde-breeze's (`QLineEdit`), GTK's (GN-23) and AppKit's (F2I-1.7)
/// keep it. WinUI's text box has no rule read (E67): egui's.
#[test]
fn escape_is_eguis_where_the_theme_states_no_line_edit() -> Res<()> {
    let silent = Theme::preset(Preset::Ios13);
    let resolved = silent.resolve(&native_theme::ThemeContext::light());
    assert_eq!(resolved.input.interaction, None, "ios-13 states none");
    let stated = |name: &str| {
        patched(
            Preset::Ios13,
            &format!("[widgets.input]\ninteraction = \"{name}\"\n"),
        )
    };
    let themes = [
        ("none", silent, false),
        ("q_line_edit", Theme::preset(Preset::KdeBreeze), true),
        ("gtk_entry", stated("gtk_entry")?, true),
        ("ns_text_field", stated("ns_text_field")?, true),
        ("win_ui_text_box", stated("win_ui_text_box")?, false),
    ];
    for (name, theme, keeps) in &themes {
        for kind in [Kind::Single, Kind::Multi] {
            let seen = escaped_under(theme, kind, true)?;
            let focus: Vec<bool> = seen.iter().map(|seen| seen.focused).collect();
            assert_eq!(focus, [*keeps; 3], "{kind:?}: {name}");
        }
    }
    Ok(())
}

/// Home and End leave the caret of AppKit's field where it is (F2I-1.1), and with Shift extend
/// the selection to either end (F2I-1.3); under a theme that states none they move it, as egui's.
#[test]
fn home_and_end_leave_the_caret_by_the_model() -> Res<()> {
    let app_kit = patched(
        Preset::Ios13,
        "[widgets.input]\ninteraction = \"ns_text_field\"\n",
    )?;
    let (none, shift) = (egui::Modifiers::NONE, egui::Modifiers::SHIFT);
    // the caret's other end and the caret, from 4
    let cases = [
        (egui::Key::Home, none, (4, 4), (0, 0)),
        (egui::Key::End, none, (4, 4), (11, 11)),
        (egui::Key::Home, shift, (4, 0), (4, 0)),
        (egui::Key::End, shift, (4, 11), (4, 11)),
    ];
    for (theme, stated) in [(&app_kit, true), (&Theme::preset(Preset::Ios13), false)] {
        let ctx = bare_context();
        theme_atlas(theme)?.install(&ctx);
        let id = egui::Id::unique("field");
        let mut text = SINGLE.to_owned();
        let mut show = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let _ = pass(&ctx, input, |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut text).id(id))
                });
            });
        };
        show(Vec::new());
        ctx.memory_mut(|m| m.request_focus(id));
        show(Vec::new());
        for (key, modifiers, appkit, egui) in cases {
            let mut state = egui::TextEdit::load_state(&ctx, id).ok_or("no state")?;
            let caret = CCursorRange::one(CCursor::new(4));
            state.cursor.set_char_range(Some(caret));
            state.store(&ctx, id);
            show(vec![key_event(key, modifiers)]);
            let ends = egui::TextEdit::load_state(&ctx, id)
                .and_then(|state| state.cursor.char_range())
                .map(|range| (range.secondary.index.0, range.primary.index.0));
            let want = if stated { appkit } else { egui };
            assert_eq!(ends, Some(want), "{key:?} with {modifiers:?}, {stated}");
        }
    }
    Ok(())
}

/// K264: a text area (a multi-line field framed by `text_area_frame`) keeps the focus at Escape
/// by `text_area.interaction`, a field of one line by `input.interaction`: kde-breeze with one of
/// the two taken away, the field it rules lets the focus go at the first Escape and the other
/// keeps it.
#[test]
fn a_text_area_keeps_the_focus_by_its_own_datum() -> Res<()> {
    use native_theme::ThemeContext;
    let contexts = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ];
    for (line, area) in [(true, false), (false, true)] {
        let [a, b, c, d] = contexts
            .each_ref()
            .map(|ctx| Theme::preset(Preset::KdeBreeze).resolve(ctx));
        let mut themes = [a, b, c, d];
        for r in &mut themes {
            if !line {
                r.input.interaction = None;
            }
            if !area {
                r.text_area.interaction = None;
            }
        }
        let [a, b, c, d] = &themes;
        let atlas = crate::ThemeAtlas::builder(a, b, c, d).build()?;
        for framed in [false, true] {
            let ctx = bare_context();
            atlas.install(&ctx);
            let id = egui::Id::unique("text area");
            let mut text = MULTI.to_owned();
            let mut show = |input: egui::RawInput| -> Res<bool> {
                let mut focused = false;
                let mut error = None;
                let _ = pass(&ctx, input, |ui| {
                    let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                        let mut edit = egui::TextEdit::multiline(&mut text).id(id);
                        if framed {
                            match atlas
                                .resolved(ui.ctx())
                                .map(|r| crate::text_area_frame(ui, id, r))
                            {
                                Some(Ok((frame, _))) => edit = edit.frame(frame),
                                Some(Err(e)) => error = Some(format!("{e:?}")),
                                None => error = Some("no theme".to_owned()),
                            }
                        }
                        ui.add(edit)
                    });
                    focused = shown.inner.has_focus();
                });
                match error {
                    Some(e) => Err(e.into()),
                    None => Ok(focused),
                }
            };
            let _ = show(egui::RawInput::default())?;
            ctx.memory_mut(|m| m.request_focus(id));
            let _ = show(egui::RawInput::default())?;
            let escape = egui::RawInput {
                events: vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)],
                ..Default::default()
            };
            let kept = show(escape)?;
            let ruled = if framed { area } else { line };
            assert_eq!(
                kept, ruled,
                "input {line}, text area {area}, framed as a text area {framed}"
            );
        }
    }
    Ok(())
}

/// What a number being typed in a `DragValue` is after a pass: whether the field has the focus,
/// and the value.
#[derive(Debug, PartialEq)]
struct Typed {
    focused: bool,
    value: f64,
}

/// A `DragValue` of 5, 0 to 100 in steps of 5, its value set as it is typed where `tracking`
/// (egui's own, `update_while_editing(true)`, as a `QSpinBox` with keyboard tracking), else only
/// as the focus leaves, in the `Role::Input` scope of an installed kde-breeze atlas, or with no
/// atlas where `plain`, focused and 42 typed over its text; then what it is after each of two
/// passes that press Escape, and after a Tab that takes the focus on to a button after it.
fn number_escaped(plain: bool, tracking: bool) -> Res<Vec<Typed>> {
    let ctx = bare_context();
    if !plain {
        preset_atlas(native_theme::Preset::KdeBreeze)?.install(&ctx);
    }
    let mut value = 5.0_f64;
    let id = std::cell::Cell::new(None);
    let show = |input: egui::RawInput, value: &mut f64| {
        let mut focused = false;
        let _ = pass(&ctx, input, |ui| {
            let shown = ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                ui.add(
                    egui::DragValue::new(value)
                        .range(0.0..=100.0)
                        .speed(5.0)
                        .update_while_editing(tracking),
                )
            });
            let _ = ui.button("After");
            id.set(Some(shown.inner.id));
            focused = shown.inner.has_focus();
        });
        focused
    };
    let _ = show(egui::RawInput::default(), &mut value);
    let field = id.get().ok_or("the number's id")?;
    ctx.memory_mut(|m| m.request_focus(field));
    let _ = show(egui::RawInput::default(), &mut value);
    let typed = egui::RawInput {
        events: vec![
            key_event(egui::Key::Backspace, egui::Modifiers::NONE),
            egui::Event::Text("42".to_owned()),
        ],
        ..Default::default()
    };
    let _ = show(typed, &mut value);
    let _ = show(egui::RawInput::default(), &mut value);
    let tab = || egui::RawInput {
        events: vec![key_event(egui::Key::Tab, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let mut seen = Vec::new();
    for input in [
        escape_input(),
        escape_input(),
        tab(),
        egui::RawInput::default(),
    ] {
        let focused = show(input, &mut value);
        seen.push(Typed { focused, value });
    }
    Ok(seen)
}

/// K270: KDE's `QSpinBox` and `QDoubleSpinBox` ignore Escape. In a `Role::Input` scope a
/// `DragValue` being typed in, which edits through a `TextEdit` of its own id, keeps the focus
/// and the typed text at Escape, pressed once and again: with tracking its value is the typed 42
/// throughout, without it 5 until a Tab sets the typed 42 as the focus leaves. egui's alone lets
/// the focus go at the first Escape and drops the typed text: 42 with tracking, else 5.
#[test]
fn escape_leaves_a_number_being_typed_as_it_is() -> Res<()> {
    let kept = |focused, value| Typed { focused, value };
    for tracking in [true, false] {
        let typed = if tracking { 42.0 } else { 5.0 };
        assert_eq!(
            number_escaped(false, tracking)?,
            [
                kept(true, typed),
                kept(true, typed),
                kept(false, 42.0),
                kept(false, 42.0)
            ],
            "tracking {tracking}"
        );
        // egui's: the Tab after the focus went takes it to the first widget, the number again
        let plain = number_escaped(true, tracking)?;
        assert_eq!(
            plain.get(..2),
            Some(&[kept(false, typed), kept(false, typed)][..]),
            "tracking {tracking}"
        );
        let values: Vec<f64> = plain.iter().map(|seen| seen.value).collect();
        assert_eq!(values, [typed; 4], "tracking {tracking}");
    }
    Ok(())
}
