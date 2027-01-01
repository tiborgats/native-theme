//! What the Typography page's code editor answers about its sample, in a
//! file of its own beside `demo.rs`: a language provider that reads
//! `EDITOR_SAMPLE` as text, so that the editor's own popovers and highlights
//! have something to show, and the buttons that open the ones no key opens.

use std::{ops::Range, rc::Rc};

use gpui::{App, ClickEvent, Context, Div, Entity, Stateful, Task, Window};
use gpui_component::input::{
    DocumentHighlightProvider, EditorState, RenameProvider, Rope, RopeExt as _,
    SignatureHelpProvider,
};
use lsp_types::{
    DocumentHighlight, DocumentHighlightKind, Documentation, ParameterInformation, ParameterLabel,
    PrepareRenameResponse, SignatureHelp, SignatureHelpContext, SignatureInformation, TextEdit,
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

/// What a new name that is none is refused with.
pub(crate) const NO_NAME: &str = "A name holds letters, digits and _, and starts with no digit.";

/// The language provider of the Typography page's code editor: it answers
/// about the names the text's `let`s declare and about the calls of `apply`,
/// from the text it is given, and about nothing else.
pub(crate) struct SampleLanguage;

/// Gives `state` a [`SampleLanguage`] for each popover and highlight.
pub(crate) fn install_providers(state: &mut EditorState) {
    let lsp = state.lsp_mut();
    lsp.document_highlight_provider = Some(Rc::new(SampleLanguage));
    lsp.signature_help_provider = Some(Rc::new(SampleLanguage));
    lsp.rename_provider = Some(Rc::new(SampleLanguage));
}

/// A name declared by a `let` that has a line of its own.
struct Local<'a> {
    name: &'a str,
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
            let (name, _value) = line
                .trim()
                .strip_prefix("let ")?
                .strip_suffix(';')?
                .split_once(" = ")?;
            is_name(name).then_some(Local {
                name,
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
        places
            .iter()
            .any(|place| (place.start..=place.end).contains(&offset))
            .then_some((local, places))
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

/// Where the "Signature Help" button puts the caret: in the call of `apply`,
/// before its first argument.
pub(crate) fn signature_place(source: &str) -> Option<usize> {
    between(source, "apply(", "&")
}

/// Where the "Rename" button puts the caret: at the first local's name.
pub(crate) fn rename_place(source: &str) -> Option<usize> {
    let local = locals(source).into_iter().next()?;
    uses(source, local.name)
        .into_iter()
        .map(|place| place.start)
        .find(|start| local.line.contains(start))
}

/// A click that puts `state`'s caret at `place`, where its text has that
/// place and else leaves it where it is, and then has `show` open a popover
/// there.
fn open_at(
    state: Entity<EditorState>,
    place: fn(&str) -> Option<usize>,
    show: fn(&mut EditorState, &mut Window, &mut Context<EditorState>),
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        state.update(cx, |state, cx| {
            if let Some(at) = place(&state.value()) {
                let position = state.text().offset_to_position(at);
                state.set_cursor_position(position, window, cx);
            }
            show(state, window, cx);
        })
    }
}

/// The buttons under the code editor over `state`, one for each of its
/// popovers that gpui-component binds no key to.
pub(crate) fn feature_buttons(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    state: &Entity<EditorState>,
) -> [Stateful<Div>; 2] {
    [
        demo::action_button(
            ui,
            cx,
            "typography-editor-signature",
            "Signature Help",
            "puts the caret in the editor's call of apply and opens the signature help there, as EditorState::show_signature_help does; the ( and the , of a call typed there open it too",
            open_at(
                state.clone(),
                signature_place,
                EditorState::show_signature_help,
            ),
        ),
        demo::action_button(
            ui,
            cx,
            "typography-editor-rename",
            "Rename",
            "puts the caret at the name of the editor's first let and opens the field for a new name there, as EditorState::rename does; Enter renames every place of it in one undo step",
            open_at(state.clone(), rename_place, EditorState::rename),
        ),
    ]
}
