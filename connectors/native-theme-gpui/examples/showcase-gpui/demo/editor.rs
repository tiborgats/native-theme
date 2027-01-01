//! What the Typography page's code editor answers about its sample: a
//! language provider that reads `EDITOR_SAMPLE` as text, so that the
//! editor's own popovers and highlights have something to show, and the
//! buttons that open the ones no key opens.

use std::{ops::Range, rc::Rc};

use gpui::{App, ClickEvent, Context, Div, Entity, SharedString, Stateful, Task, Window};
use gpui_component::highlighter::{Diagnostic, DiagnosticSeverity, DiagnosticTag};
use gpui_component::input::{
    CodeActionProvider, CompletionProvider, DocumentHighlightProvider, EditorState, HoverProvider,
    RenameProvider, Rope, RopeExt as _, SignatureHelpProvider, ToggleCodeActions,
};
use lsp_types::{
    CodeAction, CodeActionDisabled, CodeActionKind, CompletionContext, CompletionItem,
    CompletionItemKind, CompletionResponse, DocumentHighlight, DocumentHighlightKind,
    Documentation, Hover, HoverContents, InsertTextFormat, MarkupContent, MarkupKind,
    ParameterInformation, ParameterLabel, PrepareRenameResponse, SignatureHelp,
    SignatureHelpContext, SignatureInformation, TextEdit,
};

use crate::demo;
use crate::info::InfoRegistry;

/// `native_theme_gpui::apply` as its source declares it, the one call of the
/// sample the signature help knows.
pub(crate) const APPLY_SIGNATURE: &str =
    "pub fn apply(r: &ResolvedTheme, cx: &mut App) -> Mapped<()>";

/// The parameters of [`APPLY_SIGNATURE`], in its words.
pub(crate) const APPLY_PARAMETERS: [&str; 2] = ["r: &ResolvedTheme", "cx: &mut App"];

/// What `native_theme_gpui::apply` does, in short.
const APPLY_ABOUT: &str = "Installs the theme as gpui-component's global theme.";

/// A name of the two crates the sample uses.
pub(crate) struct CrateName {
    pub name: &'static str,
    /// The crate that declares it.
    pub from: &'static str,
    /// Its declaration, in the words of the source.
    pub declaration: &'static str,
    /// What it is, in short.
    pub about: &'static str,
    kind: CompletionItemKind,
    /// The snippet a completion writes in place of the name alone.
    snippet: Option<&'static str>,
}

/// The names of the two crates the editor's language knows: what it says
/// where the pointer rests on one and what it completes, beside the text's
/// own locals.
pub(crate) const CRATE_NAMES: [CrateName; 4] = [
    CrateName {
        name: "Theme",
        from: "native_theme",
        declaration: "pub struct Theme",
        about: "A theme recipe that resolves into a ResolvedTheme.",
        kind: CompletionItemKind::STRUCT,
        snippet: None,
    },
    CrateName {
        name: "from_system",
        from: "native_theme",
        declaration: "pub fn from_system() -> Result<Self, Error>",
        about: "Reads the running OS's theme and lays it over the platform's preset.",
        kind: CompletionItemKind::FUNCTION,
        snippet: None,
    },
    CrateName {
        name: "resolve_current",
        from: "native_theme",
        declaration: "pub fn resolve_current(&self) -> ResolvedTheme",
        about: "The theme resolved for its own context.",
        kind: CompletionItemKind::METHOD,
        snippet: None,
    },
    CrateName {
        name: "apply",
        from: "native_theme_gpui",
        declaration: APPLY_SIGNATURE,
        about: APPLY_ABOUT,
        kind: CompletionItemKind::FUNCTION,
        snippet: Some("apply(${1:&resolved}, ${2:cx})?"),
    },
];

/// What a new name that is none is refused with.
pub(crate) const NO_NAME: &str = "A name holds letters, digits and _, and starts with no digit.";

/// The language provider of the Typography page's code editor: it answers
/// about the names the text's `let`s declare, about [`CRATE_NAMES`] and
/// about the calls of `apply`, from the text it is given, and about nothing
/// else.
pub(crate) struct SampleLanguage;

/// Gives `state` a [`SampleLanguage`] for each popover and highlight.
pub(crate) fn install_providers(state: &mut EditorState) {
    let lsp = state.lsp_mut();
    lsp.document_highlight_provider = Some(Rc::new(SampleLanguage));
    lsp.signature_help_provider = Some(Rc::new(SampleLanguage));
    lsp.rename_provider = Some(Rc::new(SampleLanguage));
    lsp.hover_provider = Some(Rc::new(SampleLanguage));
    lsp.completion_provider = Some(Rc::new(SampleLanguage));
    lsp.code_action_providers = vec![Rc::new(SampleLanguage)];
}

/// The text of the Typography page's editor of tagged diagnostics.
const DIAGNOSED_SAMPLE: &str =
    "fn rename(new_name: &str) {\n    let unused = 1;\n    old_name(new_name);\n}\n";

/// The parts of [`DIAGNOSED_SAMPLE`] a diagnostic tags, as `(part, tag,
/// message)`.
const DIAGNOSED: [(&str, DiagnosticTag, &str); 2] = [
    (
        "unused",
        DiagnosticTag::UNNECESSARY,
        "The name is never read",
    ),
    (
        "old_name",
        DiagnosticTag::DEPRECATED,
        "The function is deprecated",
    ),
];

/// The state of an editor whose text has a diagnostic of each tag
/// ([`DIAGNOSED`]).
pub(crate) fn diagnosed_state(window: &mut Window, cx: &mut Context<EditorState>) -> EditorState {
    let mut state = EditorState::new(window, cx)
        .language("rust")
        .default_value(DIAGNOSED_SAMPLE);
    let text = state.text().clone();
    if let Some(diagnostics) = state.diagnostics_mut() {
        for (part, tag, message) in DIAGNOSED {
            let Some(start) = DIAGNOSED_SAMPLE.find(part) else {
                continue;
            };
            let place = range_in(&text, &(start..start.saturating_add(part.len())));
            let mut diagnostic = Diagnostic::new(place.start..place.end, message)
                .with_severity(DiagnosticSeverity::Hint);
            diagnostic.tags = Some(vec![tag]);
            diagnostics.push(diagnostic);
        }
    }
    let focus = gpui::Focusable::focus_handle(&state, cx);
    state.set_scrollbar_renderer(demo::editor_scroll_bar(focus));
    state
}

/// A name declared by a `let` that has a line of its own.
struct Local<'a> {
    name: &'a str,
    /// What the `let` gives it.
    value: &'a str,
    /// The line, its indent and its line break with it.
    line: Range<usize>,
}

/// Whether `c` can stand in a name.
fn in_a_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `text` is a name.
fn is_name(text: &str) -> bool {
    text.chars().all(in_a_name) && text.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

/// The names `source` declares by a `let name = value;` on one line.
fn locals(source: &str) -> Vec<Local<'_>> {
    let mut start = 0usize;
    source
        .split_inclusive('\n')
        .filter_map(|line| {
            let at = start;
            start = start.saturating_add(line.len());
            let (name, value) = line
                .trim()
                .strip_prefix("let ")?
                .strip_suffix(';')?
                .split_once(" = ")?;
            is_name(name).then_some(Local {
                name,
                value,
                line: at..start,
            })
        })
        .collect()
}

/// Where `name` stands in `source` as a whole name, in order.
fn uses(source: &str, name: &str) -> Vec<Range<usize>> {
    source
        .match_indices(name)
        .filter_map(|(at, found)| {
            let end = at.checked_add(found.len())?;
            let before = source.get(..at)?.chars().next_back();
            let after = source.get(end..)?.chars().next();
            (!before.is_some_and(in_a_name) && !after.is_some_and(in_a_name)).then_some(at..end)
        })
        .collect()
}

/// The local whose name the byte `offset` of `source` is in or right after,
/// with every place the name stands at.
fn local_at(source: &str, offset: usize) -> Option<(Local<'_>, Vec<Range<usize>>)> {
    locals(source).into_iter().find_map(|local| {
        let places = uses(source, local.name);
        let here = places
            .iter()
            .any(|place| (place.start..=place.end).contains(&offset));
        here.then_some((local, places))
    })
}

/// The call the byte `offset` of `source` is inside the brackets of: its
/// name, and how many commas stand between its bracket and `offset`.
fn call_at(source: &str, offset: usize) -> Option<(&str, u32)> {
    let before = source.get(..offset)?;
    let mut closed = 0u32;
    let mut commas = 0u32;
    for (at, c) in before.char_indices().rev() {
        match c {
            ')' => closed = closed.saturating_add(1),
            '(' if closed > 0 => closed = closed.saturating_sub(1),
            '(' => {
                let head = before.get(..at)?;
                let name = head.strip_prefix(head.trim_end_matches(in_a_name))?;
                return Some((name, commas));
            }
            ',' if closed == 0 => commas = commas.saturating_add(1),
            ';' | '{' | '}' => return None,
            _ => {}
        }
    }
    None
}

/// The bytes `bytes` of `text` as the protocol's range.
fn range_in(text: &Rope, bytes: &Range<usize>) -> lsp_types::Range {
    lsp_types::Range::new(
        text.offset_to_position(bytes.start),
        text.offset_to_position(bytes.end),
    )
}

/// Every place of the local at the byte `offset` of `text`, the one its
/// `let` gives it a value at as written and the others as read.
pub(crate) fn highlights(text: &Rope, offset: usize) -> Vec<DocumentHighlight> {
    let source = text.to_string();
    let Some((local, places)) = local_at(&source, offset) else {
        return Vec::new();
    };
    places
        .iter()
        .map(|place| DocumentHighlight {
            range: range_in(text, place),
            kind: Some(if local.line.contains(&place.start) {
                DocumentHighlightKind::WRITE
            } else {
                DocumentHighlightKind::READ
            }),
        })
        .collect()
}

/// The signature of `apply` where the byte `offset` of `text` is inside the
/// brackets of a call of it, the parameter at `offset` active.
pub(crate) fn signature(text: &Rope, offset: usize) -> Option<SignatureHelp> {
    let source = text.to_string();
    let (_, active) = call_at(&source, offset).filter(|(name, _)| *name == "apply")?;
    Some(SignatureHelp {
        signatures: vec![SignatureInformation {
            label: APPLY_SIGNATURE.to_owned(),
            documentation: Some(Documentation::String(APPLY_ABOUT.to_owned())),
            parameters: Some(
                APPLY_PARAMETERS
                    .iter()
                    .map(|parameter| ParameterInformation {
                        label: ParameterLabel::Simple((*parameter).to_owned()),
                        documentation: None,
                    })
                    .collect(),
            ),
            active_parameter: None,
        }],
        active_signature: Some(0),
        active_parameter: Some(active),
    })
}

/// The edits that give the local at the byte `offset` of `text` the name
/// `new_name` at each of its places, or why there are none.
pub(crate) fn rename_edits(
    text: &Rope,
    offset: usize,
    new_name: &str,
) -> Result<Vec<TextEdit>, &'static str> {
    if !is_name(new_name) {
        return Err(NO_NAME);
    }
    let source = text.to_string();
    let places = local_at(&source, offset).map(|(_, places)| places);
    Ok(places
        .unwrap_or_default()
        .iter()
        .map(|place| TextEdit::new(range_in(text, place), new_name.to_owned()))
        .collect())
}

/// What the editor says where the pointer rests on the byte `offset` of
/// `text`: the declaration of the name there and what it is, in Markdown.
pub(crate) fn hover(text: &Rope, offset: usize) -> Option<Hover> {
    let source = text.to_string();
    let here = |name: &str| {
        uses(&source, name)
            .into_iter()
            .find(|place| place.contains(&offset))
    };
    let of_a_local = || {
        locals(&source).into_iter().find_map(|local| {
            let said = format!("```rust\nlet {} = {};\n```", local.name, local.value);
            Some((here(local.name)?, said))
        })
    };
    let of_a_crate = || {
        CRATE_NAMES.iter().find_map(|known| {
            let said = format!("```rust\n{}\n```\n\n{}", known.declaration, known.about);
            Some((here(known.name)?, said))
        })
    };
    let (place, value) = of_a_local().or_else(of_a_crate)?;
    Some(Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value,
        }),
        range: Some(range_in(text, &place)),
    })
}

/// The word the byte `offset` of `source` is in or beside, empty where there
/// is none.
fn word_around(source: &str, offset: usize) -> Option<Range<usize>> {
    let start = source.get(..offset)?.trim_end_matches(in_a_name).len();
    let rest = source.get(offset..)?.trim_start_matches(in_a_name).len();
    Some(start..source.len().checked_sub(rest)?)
}

/// The locals and the crates' names that start as the word at the byte
/// `offset` of `text` does up to there, each to replace the whole word, a
/// name with a snippet by its snippet unless a `(` follows the word, which
/// has its arguments already.
pub(crate) fn completions(text: &Rope, offset: usize) -> Vec<CompletionItem> {
    let source = text.to_string();
    let Some(word) = word_around(&source, offset) else {
        return Vec::new();
    };
    let typed = source.get(word.start..offset).unwrap_or_default();
    let range = range_in(text, &word);
    let called = source
        .get(word.end..)
        .is_some_and(|rest| rest.starts_with('('));
    let local = locals(&source).into_iter().map(|local| CompletionItem {
        label: local.name.to_owned(),
        kind: Some(CompletionItemKind::VARIABLE),
        detail: Some("let".to_owned()),
        text_edit: Some(TextEdit::new(range, local.name.to_owned()).into()),
        ..Default::default()
    });
    let known = CRATE_NAMES.iter().map(|known| {
        let snippet = known.snippet.filter(|_| !called);
        CompletionItem {
            label: known.name.to_owned(),
            kind: Some(known.kind),
            detail: Some(known.from.to_owned()),
            documentation: Some(Documentation::String(known.about.to_owned())),
            insert_text_format: snippet.map(|_| InsertTextFormat::SNIPPET),
            text_edit: Some(TextEdit::new(range, snippet.unwrap_or(known.name).to_owned()).into()),
            ..Default::default()
        }
    });
    local
        .chain(known)
        .filter(|item| item.label.starts_with(typed))
        .collect()
}

/// The title of the code action that puts what the local `name` is given in
/// the place of the name.
fn inline_title(name: &str) -> String {
    format!("Inline `{name}`")
}

/// Where `source` reads `local`: its places outside its own `let`.
fn reads(source: &str, local: &Local<'_>) -> Vec<Range<usize>> {
    uses(source, local.name)
        .into_iter()
        .filter(|place| !local.line.contains(&place.start))
        .collect()
}

/// A code action for each local of `source`, which puts its value where it
/// is read and takes its `let` away; disabled, with the reason, where it is
/// not read exactly once.
pub(crate) fn code_actions(source: &str) -> Vec<CodeAction> {
    locals(source)
        .iter()
        .map(|local| {
            let read = reads(source, local).len();
            CodeAction {
                title: inline_title(local.name),
                kind: Some(CodeActionKind::REFACTOR_INLINE),
                disabled: (read != 1).then(|| CodeActionDisabled {
                    reason: format!("read {read} times"),
                }),
                ..Default::default()
            }
        })
        .collect()
}

/// The edits of `source` the code action `title` of [`code_actions`] makes;
/// none where the text has no such action, or has it disabled.
pub(crate) fn inline_edits(source: &str, title: &str) -> Vec<(Range<usize>, String)> {
    let Some(local) = locals(source)
        .into_iter()
        .find(|local| inline_title(local.name) == title)
    else {
        return Vec::new();
    };
    let value = if local.value.contains(' ') {
        format!("({})", local.value)
    } else {
        local.value.to_owned()
    };
    match reads(source, &local).as_slice() {
        [read] => vec![(local.line.clone(), String::new()), (read.clone(), value)],
        _ => Vec::new(),
    }
}

impl HoverProvider for SampleLanguage {
    fn hover(
        &self,
        text: &Rope,
        offset: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Option<Hover>>> {
        Task::ready(Ok(hover(text, offset)))
    }
}

impl CompletionProvider for SampleLanguage {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        _trigger: CompletionContext,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<CompletionResponse>> {
        Task::ready(Ok(CompletionResponse::Array(completions(text, offset))))
    }

    /// What a name is made of opens the menu as it is typed.
    fn is_completion_trigger(&self, _offset: usize, new_text: &str, _cx: &mut App) -> bool {
        !new_text.is_empty() && new_text.chars().all(in_a_name)
    }
}

impl CodeActionProvider for SampleLanguage {
    fn id(&self) -> SharedString {
        "sample-language".into()
    }

    fn code_actions(
        &self,
        state: Entity<EditorState>,
        _range: Range<usize>,
        _window: &mut Window,
        cx: &mut App,
    ) -> Task<gpui::Result<Vec<CodeAction>>> {
        Task::ready(Ok(code_actions(&state.read(cx).value())))
    }

    /// Makes the action's edits as one undo step, from a task: the editor is
    /// being updated when it calls this.
    fn perform_code_action(
        &self,
        state: Entity<EditorState>,
        action: CodeAction,
        _push_to_history: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<gpui::Result<()>> {
        window.spawn(cx, async move |cx| {
            cx.update(|window, cx| {
                state.update(cx, |state, cx| {
                    let edits = inline_edits(&state.value(), &action.title);
                    state.replace_ranges(edits, window, cx);
                });
            })
        })
    }
}

impl DocumentHighlightProvider for SampleLanguage {
    fn document_highlights(
        &self,
        text: &Rope,
        offset: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Vec<DocumentHighlight>>> {
        Task::ready(Ok(highlights(text, offset)))
    }
}

impl SignatureHelpProvider for SampleLanguage {
    fn signature_help(
        &self,
        text: &Rope,
        offset: usize,
        _context: SignatureHelpContext,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Option<SignatureHelp>>> {
        Task::ready(Ok(signature(text, offset)))
    }

    /// The bracket that opens a call and the comma that ends an argument.
    fn is_signature_help_trigger(&self, _offset: usize, new_text: &str, _cx: &mut App) -> bool {
        matches!(new_text, "(" | ",")
    }
}

impl RenameProvider for SampleLanguage {
    fn rename(
        &self,
        text: &Rope,
        offset: usize,
        new_name: &str,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Vec<TextEdit>>> {
        Task::ready(
            rename_edits(text, offset, new_name)
                .map_err(|refused| std::io::Error::other(refused).into()),
        )
    }

    /// The local at `offset`; no other name can be renamed.
    fn prepare_rename(
        &self,
        text: &Rope,
        offset: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<gpui::Result<Option<PrepareRenameResponse>>> {
        let source = text.to_string();
        let name = local_at(&source, offset).and_then(|(_, places)| {
            places
                .into_iter()
                .find(|place| (place.start..=place.end).contains(&offset))
        });
        Task::ready(Ok(
            name.map(|place| PrepareRenameResponse::Range(range_in(text, &place)))
        ))
    }
}

/// The place in `source` between `before` and `after`, where the two first
/// stand together.
fn between(source: &str, before: &str, after: &str) -> Option<usize> {
    source
        .find(&format!("{before}{after}"))?
        .checked_add(before.len())
}

/// Where the "Completions" button puts the caret that is at `caret`: nowhere
/// where it is after the first letters of a word the language completes, and
/// else after the first letters of `resolve_current`, which begin `resolved`
/// too.
pub(crate) fn completion_place(source: &str, caret: usize) -> Option<usize> {
    let in_a_word = source
        .get(..caret)
        .is_some_and(|before| before.ends_with(in_a_name));
    if in_a_word && !completions(&Rope::from(source), caret).is_empty() {
        return None;
    }
    between(source, ".re", "solve_current")
}

/// Where the "Signature Help" button puts the caret: in the call of `apply`,
/// before its first argument.
pub(crate) fn signature_place(source: &str) -> Option<usize> {
    between(source, "apply(", "&")
}

/// Where the "Rename" and the "Code Actions" buttons put the caret: at the
/// first local's name.
pub(crate) fn first_local_place(source: &str) -> Option<usize> {
    let local = locals(source).into_iter().next()?;
    uses(source, local.name)
        .into_iter()
        .map(|place| place.start)
        .find(|start| local.line.contains(start))
}

/// A click that puts `state`'s caret at the `place` of its text and its
/// caret, leaves it where it is where there is none, and then has `show`
/// open a popover there.
fn open_at(
    state: Entity<EditorState>,
    place: fn(&str, usize) -> Option<usize>,
    show: fn(&mut EditorState, &mut Window, &mut Context<EditorState>),
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        state.update(cx, |state, cx| {
            if let Some(at) = place(&state.value(), state.cursor()) {
                let position = state.text().offset_to_position(at);
                state.set_cursor_position(position, window, cx);
            }
            show(state, window, cx);
        })
    }
}

/// The buttons under the code editor over `state`, one for each of its
/// popovers but the hover popover, which the pointer opens.
pub(crate) fn feature_buttons(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<EditorState>,
) -> [Stateful<Div>; 4] {
    [
        demo::action_button(
            ui,
            cx,
            "typography-editor-completions",
            "Completions",
            "opens the completion menu at the caret, as EditorState::show_completions does; where the caret is in no word the menu completes, it first puts it after the re of the editor's resolve_current. Typing the letters of a name opens the menu too. Enter takes the selected name, and apply is completed as a snippet where no ( follows it",
            open_at(
                state.clone(),
                completion_place,
                EditorState::show_completions,
            ),
        ),
        demo::action_button(
            ui,
            cx,
            "typography-editor-signature",
            "Signature Help",
            "puts the caret in the editor's call of apply and opens the signature help there, as EditorState::show_signature_help does; the ( and the , of a call typed there open it too",
            open_at(
                state.clone(),
                |source, _| signature_place(source),
                EditorState::show_signature_help,
            ),
        ),
        demo::action_button(
            ui,
            cx,
            "typography-editor-rename",
            "Rename",
            "puts the caret at the name of the editor's first let and opens the field for a new name there, as EditorState::rename does; Enter renames every place of it in one undo step",
            open_at(
                state.clone(),
                |source, _| first_local_place(source),
                EditorState::rename,
            ),
        ),
        demo::action_button(
            ui,
            cx,
            "typography-editor-code-actions",
            "Code Actions",
            "puts the caret at the name of the editor's first let and opens the code action menu there by ToggleCodeActions, the action of Ctrl+. (Cmd+. on macOS); the action it cannot make is listed disabled, with the reason",
            open_at(
                state.clone(),
                |source, _| first_local_place(source),
                |_, window, cx| window.dispatch_action(Box::new(ToggleCodeActions), cx),
            ),
        ),
    ]
}
