//! Escape with the focus in a text field (kde-more.md K264): KDE's `QLineEdit`, `QPlainTextEdit`
//! and `QTextEdit` ignore the key, so the focus stays on the field and its text, cursor and
//! selection do not change, after one press or two.

use egui::text::{CCursor, CCursorRange};

use super::{bare_context, key_event, pass, preset_atlas};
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
}

impl Kind {
    fn text(self) -> String {
        match self {
            Self::Single => SINGLE.to_owned(),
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
    let ctx = bare_context();
    preset_atlas(native_theme::Preset::KdeBreeze)?.install(&ctx);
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

/// A single-line and a multi-line field, and a multi-line field taller than the scroll area it
/// is in, keep the focus, their text, their cursor and their selection at Escape, pressed once
/// and again, as KDE's fields do (K264), and the IME's composition is not interrupted; egui's
/// `TextEdit` alone lets the focus go.
#[test]
fn escape_leaves_a_focused_field_as_it_is() -> Res<()> {
    for kind in [Kind::Single, Kind::Multi, Kind::Scrolled] {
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
