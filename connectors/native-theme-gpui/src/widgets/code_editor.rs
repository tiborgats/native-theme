//! `CodeEditor`: gpui-component's editor with a search panel of the theme's
//! fields and buttons over gpui-base's search session (0.8.3 spec, the gpui
//! part, G12, 2990 and *Open* 5).

use gpui::{
    App, AppContext as _, Context, ElementId, Entity, Focusable as _, Half as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Pixels, RenderOnce,
    SharedString, Styled, Subscription, Window, div, prelude::FluentBuilder as _, relative,
};
use gpui_base::LayoutDirection;
use gpui_base::LogicalStyledExt as _;
use gpui_component::input::{
    Editor, EditorState, Enter, Escape, IndentInline, Input, InputEvent, InputState, OutdentInline,
    Replace, ReplaceAll, ReplaceNext, Search, ToggleSearchRegex,
};
use gpui_component::{ActiveTheme as _, IconName, StyledExt as _};
use native_theme::{ButtonQuery, ButtonVariant, ResolvedTheme};

use super::{Button, ButtonLook, TextField, ThemeSource};

/// Between the panel's parts where the theme states no `layout.widget_gap`:
/// gpui-component's (`input/search.rs`, `Render for SearchPanel`, `gap_2`).
const GAP: gpui::Rems = gpui::rems(0.5);

/// The words of a [`CodeEditor`]'s search panel: its two push buttons'
/// labels, what it says of an invalid regular expression, and what a screen
/// reader and a tooltip call the rest. English by default; an application
/// gives its own language's.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SearchWords {
    /// The field of the text searched for.
    pub find: SharedString,
    /// The field of the text put in its place.
    pub replace_with: SharedString,
    /// The toggle that tells upper from lower case.
    pub match_case: SharedString,
    /// The toggle that finds whole words alone.
    pub whole_word: SharedString,
    /// The toggle that takes the text searched for as a regular expression.
    pub regex: SharedString,
    /// What stands in place of the count where the regular expression is
    /// invalid.
    pub invalid: SharedString,
    /// The toggle that shows the replacing row.
    pub replace_mode: SharedString,
    /// The button to the match before.
    pub previous: SharedString,
    /// The button to the match after.
    pub next: SharedString,
    /// The button that closes the panel.
    pub close: SharedString,
    /// The button that replaces the current match.
    pub replace: SharedString,
    /// The button that replaces every match.
    pub replace_all: SharedString,
}

impl Default for SearchWords {
    fn default() -> Self {
        Self {
            find: "Find".into(),
            replace_with: "Replace with".into(),
            match_case: "Match Case".into(),
            whole_word: "Whole Word".into(),
            regex: "Regular Expression".into(),
            invalid: "Invalid".into(),
            replace_mode: "Show Replace".into(),
            previous: "Previous Match".into(),
            next: "Next Match".into(),
            close: "Close".into(),
            replace: "Replace".into(),
            replace_all: "Replace All".into(),
        }
    }
}

/// gpui-component's [`Editor`] whose search panel is drawn with the theme's
/// field ([`TextField`]) and flat buttons ([`Button`]).
///
/// It opens by the editor's own keys (Ctrl+F and Ctrl+H, on macOS Cmd+F and
/// Cmd+Shift+F) and by `EditorState::open_search`, and does what
/// gpui-component's panel does: it searches while one types, with or without
/// regard to case and to whole words, for the text or, by a toggle and its
/// key (Alt+R, on macOS Cmd+Option+R), for a regular expression; counts the
/// matches, goes to the next by Enter and to the one before by Shift+Enter,
/// replaces one or all where the editor may be edited (`$1` is an
/// expression's first group), and closes by Escape. An invalid expression
/// finds nothing, and the panel says so in place of the count and draws its
/// field's line in gpui-component's `danger`. It searches through
/// gpui-base's session, so the editor marks the matches as it does for its
/// own panel; while ours is open `EditorState::search_session` says `open:
/// false` and `is_active()`.
///
/// The panel lies above the editor's frame. Where no theme is installed, or
/// the theme draws no field or no flat button, the editor and its panel are
/// gpui-component's own.
pub struct CodeEditor {
    state: Entity<EditorState>,
    editor: Editor,
    height: Option<Pixels>,
    words: SearchWords,
}

impl CodeEditor {
    /// The `editor` over `state`.
    #[must_use]
    pub fn new(state: &Entity<EditorState>, editor: Editor) -> Self {
        Self {
            state: state.clone(),
            editor,
            height: None,
            words: SearchWords::default(),
        }
    }

    /// The height of the editor and its panel together, which then takes its
    /// room from the editor; without it the panel comes on top of the
    /// editor's own height.
    #[must_use]
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The panel's words.
    #[must_use]
    pub fn words(mut self, words: SearchWords) -> Self {
        self.words = words;
        self
    }

    /// Whether the theme `r` draws the panel: it frames a field
    /// ([`TextField::frames`]) and draws a flat button.
    #[must_use]
    pub fn draws_search(r: &ResolvedTheme) -> bool {
        TextField::frames(r, false) && ButtonLook::of(r, ButtonQuery::flat(), false).is_ok()
    }
}

/// What the panel keeps between two frames.
struct SearchPanel {
    editor: Entity<EditorState>,
    find: Entity<InputState>,
    replace_with: Entity<InputState>,
    open: bool,
    replacing: bool,
    _subscriptions: [Subscription; 3],
}

impl SearchPanel {
    fn new(editor: &Entity<EditorState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let find = cx.new(|cx| InputState::new(window, cx));
        let replace_with = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = [
            cx.subscribe(&find, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let case_insensitive = this.editor.read(cx).search_session().case_insensitive;
                    this.search(case_insensitive, cx);
                }
            }),
            cx.observe(&editor.clone(), |this: &mut Self, _, cx| {
                if this.open {
                    cx.notify();
                }
            }),
            // A panel no longer drawn leaves no match marked.
            cx.on_release(|this: &mut Self, cx| {
                if this.open {
                    this.editor.update(cx, |editor, cx| editor.close_search(cx));
                }
            }),
        ];
        Self {
            editor: editor.clone(),
            find,
            replace_with,
            open: false,
            replacing: false,
            _subscriptions: subscriptions,
        }
    }

    /// Searches for what the field holds.
    fn search(&mut self, case_insensitive: bool, cx: &mut Context<Self>) {
        let query = self.find.read(cx).value();
        self.editor.update(cx, |editor, cx| {
            editor.set_search_query(query, case_insensitive, cx);
        });
        cx.notify();
    }

    /// Opens on the editor's selected text, or on what was searched for
    /// last; false where the editor is not searchable.
    fn open(&mut self, replacing: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.editor
            .update(cx, |editor, cx| editor.open_search(replacing, cx));
        self.take(window, cx)
    }

    /// Takes the search gpui-base opened over from gpui-component's panel,
    /// which shows while the session is open; false where none is.
    fn take(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let session = self.editor.read(cx).search_session();
        if !session.open {
            return false;
        }
        self.open = true;
        self.replacing = session.replace_mode;
        let (query, case_insensitive) = (session.query.clone(), session.case_insensitive);
        self.find.update(cx, |find, cx| {
            if find.value() != query {
                find.set_value(query.clone(), window, cx);
            }
            find.focus(window, cx);
            find.select_all(window, cx);
        });
        self.editor.update(cx, |editor, cx| {
            editor.close_search(cx);
            editor.set_search_query(query, case_insensitive, cx);
        });
        cx.notify();
        true
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.editor.update(cx, |editor, cx| {
            editor.close_search(cx);
            editor.focus(window, cx);
        });
        cx.notify();
    }

    fn replaceable(&self, cx: &App) -> bool {
        self.editor.read(cx).is_replaceable()
    }

    /// Whether the replacing row shows.
    fn replaces(&self, cx: &App) -> bool {
        self.open && self.replacing && self.replaceable(cx)
    }

    /// Whether one of the panel's fields has the focus.
    fn focused(&self, window: &Window, cx: &App) -> bool {
        [&self.find, &self.replace_with]
            .iter()
            .any(|field| field.focus_handle(cx).is_focused(window))
    }

    /// Shows or hides the replacing row, the focus going to the field used
    /// next.
    fn toggle_replacing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.replaceable(cx) {
            return;
        }
        self.replacing = !self.replacing;
        let field = if self.replacing {
            &self.replace_with
        } else {
            &self.find
        };
        field.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    /// The focus goes between the two fields; to the search field from a
    /// button.
    fn other_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.replaces(cx) {
            return;
        }
        let find = self.find.focus_handle(cx);
        if find.is_focused(window) {
            self.replace_with.focus_handle(cx).focus(window, cx);
        } else {
            find.focus(window, cx);
        }
    }

    fn step(&mut self, back: bool, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            if back {
                editor.previous_search_match(cx);
            } else {
                editor.next_search_match(cx);
            }
        });
    }

    fn toggle_case(&mut self, cx: &mut Context<Self>) {
        let case_insensitive = self.editor.read(cx).search_session().case_insensitive;
        self.search(!case_insensitive, cx);
    }

    fn toggle_whole_word(&mut self, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            let whole = editor.search_session().is_whole_word();
            editor.set_search_whole_word(!whole, cx);
        });
    }

    fn toggle_regex(&mut self, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            let regex = editor.search_session().is_regex();
            editor.set_search_regex(!regex, cx);
        });
    }

    /// Replaces the current match, or every one where `all`; false where the
    /// replacing row does not show.
    fn replace(&mut self, all: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.replaces(cx) {
            return false;
        }
        let with = self.replace_with.read(cx).value();
        self.editor.update(cx, |editor, cx| {
            if all {
                editor.replace_all_search_matches(&with, window, cx);
            } else {
                editor.replace_current_search_match(&with, window, cx);
            }
        });
        true
    }
}

/// What a button of the panel does.
type Act = fn(&mut SearchPanel, &mut Window, &mut Context<SearchPanel>);

/// A flat button of the panel with an icon alone, called `word`.
fn flat(
    panel: &Entity<SearchPanel>,
    name: &'static str,
    icon: IconName,
    word: &SharedString,
    act: Act,
) -> Button {
    let panel = panel.clone();
    Button::new(name)
        .variant(ButtonVariant::Flat)
        .icon(icon)
        .tooltip(word.clone())
        .accessibility_label(word.clone())
        .on_click(move |_, window, cx| {
            panel.update(cx, |panel, cx| act(panel, window, cx));
        })
}

/// The open panel.
fn drawn(panel: &Entity<SearchPanel>, words: &SearchWords, cx: &App) -> impl IntoElement + use<> {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let gap = ThemeSource::of(cx)
        .and_then(|t| t.look(crate::geometry::widget_gap))
        .flatten()
        .map_or(gpui::DefiniteLength::from(GAP), gpui::DefiniteLength::from);
    let shown = panel.read(cx);
    let (replaceable, replacing) = (shown.replaceable(cx), shown.replaces(cx));
    let (find, replace_with) = (shown.find.clone(), shown.replace_with.clone());
    let session = shown.editor.read(cx).search_session();
    let found = !session.matcher.is_empty();
    let (case, whole) = (!session.case_insensitive, session.is_whole_word());
    let (regex, invalid) = (session.is_regex(), session.matcher.is_invalid());
    let count = if invalid {
        words.invalid.clone()
    } else {
        session.matcher.label().into()
    };
    let (before, after) = if rtl {
        (IconName::ChevronRight, IconName::ChevronLeft)
    } else {
        (IconName::ChevronLeft, IconName::ChevronRight)
    };
    let row = || {
        div()
            .h_flex()
            .flex_row_dir(cx)
            .w_full()
            .items_center()
            .gap(gap)
    };
    let field = |state: &Entity<InputState>, word: &SharedString, invalid: bool| {
        let input = Input::new(state).aria_label(word.clone());
        div()
            .flex_1()
            .min_w_0()
            .child(TextField::input(state, input).invalid(invalid))
    };
    let push = |name: &'static str, word: &SharedString, all: bool| {
        let panel = panel.clone();
        Button::new(name)
            .label(word.clone())
            .disabled(!found)
            .on_click(move |_, window, cx| {
                panel.update(cx, |panel, cx| panel.replace(all, window, cx));
            })
    };

    let on = |act: Act| {
        let panel = panel.clone();
        move |window: &mut Window, cx: &mut App| {
            panel.update(cx, |panel, cx| act(panel, window, cx));
        }
    };
    let (next, previous) = (
        on(|panel, _, cx| panel.step(false, cx)),
        on(|panel, _, cx| panel.step(true, cx)),
    );
    let (close, escape) = (
        on(|panel, window, cx| panel.close(window, cx)),
        on(|panel, window, cx| panel.close(window, cx)),
    );
    let (tab, back_tab) = (
        on(|panel, window, cx| panel.other_field(window, cx)),
        on(|panel, window, cx| panel.other_field(window, cx)),
    );
    let pattern = on(|panel, _, cx| panel.toggle_regex(cx));
    div()
        .id("native-search-panel")
        .debug_selector(|| "native-search-panel".into())
        .key_context(super::keys::SEARCH)
        .occlude()
        .v_flex()
        .flex_none()
        .w_full()
        .gap(gap)
        // component's ground (`input/search.rs`, `Render for SearchPanel`),
        // no theme having a part for it.
        .py_2()
        .px_3()
        .bg(cx.theme().popover)
        .border_b_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius.half())
        // The fields' own keys, which they pass on.
        .on_action(move |enter: &Enter, window, cx| {
            if enter.shift {
                previous(window, cx);
            } else {
                next(window, cx);
            }
        })
        .on_action(move |_: &Escape, window, cx| close(window, cx))
        .on_action(move |_: &IndentInline, window, cx| tab(window, cx))
        .on_action(move |_: &OutdentInline, window, cx| back_tab(window, cx))
        .on_action(move |_: &ToggleSearchRegex, window, cx| pattern(window, cx))
        // A button has no binding for Escape.
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                escape(window, cx);
                cx.stop_propagation();
            }
        })
        .child(
            row()
                .child(field(&find, &words.find, invalid).debug_selector(|| "search-find".into()))
                .child(
                    flat(
                        panel,
                        "search-case",
                        IconName::CaseSensitive,
                        &words.match_case,
                        |panel, _, cx| panel.toggle_case(cx),
                    )
                    .toggled(case),
                )
                .child(
                    flat(
                        panel,
                        "search-whole-word",
                        IconName::WholeWord,
                        &words.whole_word,
                        |panel, _, cx| panel.toggle_whole_word(cx),
                    )
                    .toggled(whole),
                )
                .child(
                    flat(
                        panel,
                        "search-regex",
                        IconName::Regex,
                        &words.regex,
                        |panel, _, cx| panel.toggle_regex(cx),
                    )
                    .toggled(regex),
                )
                .when(replaceable, |row| {
                    row.child(
                        flat(
                            panel,
                            "search-replace-mode",
                            IconName::Replace,
                            &words.replace_mode,
                            SearchPanel::toggle_replacing,
                        )
                        .toggled(replacing),
                    )
                })
                .child(
                    flat(
                        panel,
                        "search-previous",
                        before,
                        &words.previous,
                        |panel, _, cx| panel.step(true, cx),
                    )
                    .disabled(!found),
                )
                .child(
                    flat(panel, "search-next", after, &words.next, |panel, _, cx| {
                        panel.step(false, cx);
                    })
                    .disabled(!found),
                )
                .child(
                    div()
                        .debug_selector(|| "search-count".into())
                        .flex_none()
                        // gpui-component's least width (`min_w_16`), so the
                        // buttons stay where they are while it counts.
                        .min_w_16()
                        .when(!found, |count| {
                            count.text_color(cx.theme().muted_foreground)
                        })
                        .child(count),
                )
                .child(flat(
                    panel,
                    "search-close",
                    IconName::Close,
                    &words.close,
                    SearchPanel::close,
                )),
        )
        .when(replacing, |this| {
            this.child(
                row()
                    .child(field(&replace_with, &words.replace_with, false))
                    .child(push("search-replace", &words.replace, false))
                    .child(push("search-replace-all", &words.replace_all, true)),
            )
        })
}

impl RenderOnce for CodeEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            editor,
            height,
            words,
        } = self;
        let draws = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| Self::draws_search(r));
        if !draws {
            return editor
                .when_some(height, |editor, height| editor.h(height))
                .into_any_element();
        }
        super::keys::claim(cx);
        let key = ElementId::from(("native-search", state.entity_id()));
        let panel =
            window.use_keyed_state(key, cx, |window, cx| SearchPanel::new(&state, window, cx));
        // Opened by `EditorState::open_search`.
        if state.read(cx).search_session().open {
            panel.update(cx, |panel, cx| panel.take(window, cx));
        }
        let open = panel.read(cx).open;
        let (search, replace) = (panel.clone(), panel.clone());
        let (replace_next, replace_all) = (panel.clone(), panel.clone());
        div()
            .v_flex()
            .w_full()
            .when_some(height, |this, height| this.h(height))
            // Before the editor's own actions, which open gpui-component's
            // panel.
            .capture_action(move |_: &Search, window, cx| {
                if search.update(cx, |panel, cx| panel.open(false, window, cx)) {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Replace, window, cx| {
                let taken = replace.update(cx, |panel, cx| {
                    if panel.open && panel.focused(window, cx) {
                        panel.toggle_replacing(window, cx);
                        true
                    } else {
                        panel.open(true, window, cx)
                    }
                });
                if taken {
                    cx.stop_propagation();
                }
            })
            .on_action(move |_: &ReplaceNext, window, cx| {
                if !replace_next.update(cx, |panel, cx| panel.replace(false, window, cx)) {
                    cx.propagate();
                }
            })
            .on_action(move |_: &ReplaceAll, window, cx| {
                if !replace_all.update(cx, |panel, cx| panel.replace(true, window, cx)) {
                    cx.propagate();
                }
            })
            .when(open, |this| this.child(drawn(&panel, &words, cx)))
            .child(match height {
                Some(_) => div()
                    .flex_1()
                    .min_h_0()
                    .child(editor.h(relative(1.0)))
                    .into_any_element(),
                None => editor.into_any_element(),
            })
            .into_any_element()
    }
}
