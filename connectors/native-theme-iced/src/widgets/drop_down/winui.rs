//! The keys of a combo box under `combo_box.interaction` `WinUiComboBox`:
//! WinUI's `ComboBox`, plain and editable, closed and open (windows.md E56
//! to E61, E103 to E106).

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{Key, Modifiers};
use iced_core::time::{Duration, Instant};

use super::rule::{Act, Open};
use super::*;
use crate::widgets::typed::is_shortcut;

/// How long the letters typed in a row are one word (E57).
const WORD: Duration = Duration::from_millis(1000);

/// The letters typed in a row, which choose a row (E57).
#[derive(Clone, Debug, Default)]
pub(crate) struct Word {
    letters: String,
    last: Option<Instant>,
}

impl Word {
    /// Whether a letter typed `now` goes on with the word.
    fn is_open(&self, now: Instant) -> bool {
        (self.last).is_some_and(|last| now.saturating_duration_since(last) < WORD)
    }

    /// The text `event` types into the word: a letter, and Space while the
    /// word is open.
    fn letter<'e>(&self, event: &'e Event, now: Instant) -> Option<&'e str> {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            text,
            modifiers,
            ..
        }) = event
        else {
            return None;
        };
        if !modifiers.difference(Modifiers::SHIFT).is_empty() {
            return None;
        }
        if *key == Key::Named(Named::Space) {
            return self.is_open(now).then_some(" ");
        }
        (text.as_deref()).filter(|text| !text.is_empty() && !text.chars().any(char::is_control))
    }

    /// The row of `texts` that `typed`, let in `now`, chooses: the next that
    /// begins with the word, round the end, from the chosen row `selected`,
    /// a new word's from the row after it (E105).
    fn push(
        &mut self,
        typed: &str,
        texts: &[String],
        selected: Option<usize>,
        now: Instant,
    ) -> Option<usize> {
        let goes_on = self.is_open(now);
        if !goes_on {
            self.letters.clear();
        }
        self.letters.push_str(typed);
        self.last = Some(now);
        let begins = begins(&self.letters);
        let from = match selected {
            None => 0,
            Some(row) if goes_on => row,
            Some(row) => row.saturating_add(1),
        };
        (0..texts.len())
            .filter_map(|step| from.checked_add(step)?.checked_rem(texts.len()))
            .find(|row| (texts.get(*row)).is_some_and(|text| begins(text)))
    }
}

/// Whether a row's text begins with `typed` as WinUI's search compares them
/// (E149, [`native_theme::win_ui_search_key`]): case, accents, width and
/// kana type not counted, and no row of fewer characters than were typed. An
/// empty key, a space's alone, would begin every row and begins none.
fn begins(typed: &str) -> impl Fn(&str) -> bool {
    let key = native_theme::win_ui_search_key(typed);
    let length = typed.chars().count();
    move |text| {
        !key.is_empty()
            && length <= text.chars().count()
            && native_theme::win_ui_search_key(text).starts_with(&key)
    }
}

/// The first row of `texts` that begins with `typed`, which completes an
/// editable box's text (E58); none where nothing is typed.
pub(crate) fn completing(texts: &[String], typed: &str) -> Option<usize> {
    let begins = begins(typed);
    texts.iter().position(|text| begins(text))
}

/// What a key does to a closed box that has the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnClosed {
    /// The key goes on.
    PassOn,
    /// The key is used up, nothing changing.
    Stay,
    /// The list opens.
    Open,
    /// The row at this index is chosen at once.
    Choose(usize),
}

/// What `event` does to a closed box of `keys`, its rows `texts`, the one at
/// `selected` chosen (E56 to E58). Up with no row chosen changes nothing,
/// which no row reads.
pub(crate) fn closed(
    event: &Event,
    texts: &[String],
    selected: Option<usize>,
    keys: ListKeys,
    word: &mut Word,
    now: Instant,
) -> OnClosed {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return OnClosed::PassOn;
    };
    let all = keys == ListKeys::All;
    let chosen = |row: Option<usize>| match row {
        Some(row) => OnClosed::Choose(row),
        None => OnClosed::Stay,
    };
    if all && let Some(typed) = word.letter(event, now) {
        return chosen(word.push(typed, texts, selected, now));
    }
    let Key::Named(named) = key else {
        return OnClosed::PassOn;
    };
    let (plain, alt) = (modifiers.is_empty(), *modifiers == Modifiers::ALT);
    match named {
        Named::F4 if plain => OnClosed::Open,
        Named::ArrowDown | Named::ArrowUp if alt || (plain && !all) => OnClosed::Open,
        Named::Enter if all && plain && word.is_open(now) => OnClosed::Stay,
        Named::Enter | Named::Space if all && plain => OnClosed::Open,
        Named::ArrowDown | Named::ArrowUp | Named::Home | Named::End if all && plain => {
            chosen(next(texts.len(), selected, named, 1))
        }
        _ => OnClosed::PassOn,
    }
}

/// The row `named`, a moving key, goes to from `from` among `count` rows,
/// not past the ends, a page key by `page` of them; `None` where there is no
/// row or no row before the first.
fn next(count: usize, from: Option<usize>, named: &Named, page: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let back = |by: usize| from.map(|row| row.saturating_sub(by));
    let on = |by: usize| match from {
        Some(row) => row.saturating_add(by).min(last),
        None => 0,
    };
    match named {
        Named::Home => Some(0),
        Named::End => Some(last),
        Named::ArrowUp => back(1),
        Named::PageUp => back(page),
        Named::ArrowDown => Some(on(1)),
        Named::PageDown => Some(on(page)),
        _ => None,
    }
}

/// The row a notch of the wheel over a focused, closed box chooses, where
/// `delta` is one up or down: the one before or after `selected` (E61).
pub(crate) fn wheeled(
    delta: mouse::ScrollDelta,
    count: usize,
    selected: Option<usize>,
) -> Option<Option<usize>> {
    let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) = delta;
    if y > 0.0 {
        Some(next(count, selected, &Named::ArrowUp, 1))
    } else if y < 0.0 {
        Some(next(count, selected, &Named::ArrowDown, 1))
    } else {
        None
    }
}

/// What `event` does in the open list `open` (E59, E103 to E106). An
/// editable box's page keys, which no row reads, are the text's.
fn act(event: &Event, open: &Open<'_>, word: &mut Word, now: Instant) -> Act {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return Act::PassOn;
    };
    if is_shortcut(event) {
        return Act::PassOn;
    }
    let all = open.keys == ListKeys::All;
    let unread = if all { Act::Stay } else { Act::PassOn };
    if all && let Some(typed) = word.letter(event, now) {
        return match word.push(typed, open.texts, open.selected, now) {
            Some(row) => Act::Choose(row),
            None => Act::Stay,
        };
    }
    let Key::Named(named) = key else {
        return unread;
    };
    let (plain, alt) = (modifiers.is_empty(), *modifiers == Modifiers::ALT);
    let moves = |to: Option<usize>| match to {
        Some(row) => Act::Current(row),
        None => Act::Stay,
    };
    let count = open.texts.len();
    match named {
        Named::Tab if plain || *modifiers == Modifiers::SHIFT => Act::Leave,
        Named::Escape if plain => Act::Restore,
        Named::F4 if plain && all => Act::Close,
        Named::F4 | Named::Enter if plain && !all => Act::Commit,
        Named::ArrowUp | Named::ArrowDown if alt && all => Act::Close,
        Named::ArrowUp | Named::ArrowDown if plain || (alt && !all) => {
            moves(next(count, open.current, named, 1))
        }
        Named::Home | Named::End | Named::PageUp | Named::PageDown if plain && all => {
            moves(next(count, open.current, named, open.page))
        }
        Named::Enter | Named::Space if all && (plain || *modifiers == Modifiers::CTRL) => {
            match open.current {
                Some(row) if !plain && open.selected == Some(row) => Act::Clear,
                Some(row) => Act::Take(row),
                None => Act::Close,
            }
        }
        _ => unread,
    }
}

impl<'b, T, Message, Renderer> ListOverlay<'b, T, Message, Renderer>
where
    T: Clone,
    Message: Clone + 'b,
    Renderer: text::Renderer + svg::Renderer + 'b,
{
    /// What `event` does in the open list ([`act`]), a held key's repeats
    /// moving alone: whether it was the list's.
    pub(super) fn key_by_winui(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let mut word = std::mem::take(self.word);
        let act = act(event, &self.as_open(layout), &mut word, Instant::now());
        *self.word = word;
        let held = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
        );
        match act {
            Act::PassOn => return false,
            Act::Current(row) | Act::Mark(row) => {
                self.show(row, layout, renderer, shell);
                // A key that moves writes its row into an editable box's
                // text (E104).
                if let Some(edit) = &mut self.edit {
                    edit.write(row);
                    shell.invalidate_layout();
                }
            }
            Act::Choose(row) => {
                self.show(row, layout, renderer, shell);
                self.select(row, shell);
            }
            _ if held => {}
            Act::Stay => {}
            Act::Take(row) => self.take(row, shell),
            Act::Close => self.close(shell),
            // The list stays open (E124).
            Act::Clear => {
                if let Some(message) = self.on_clear {
                    *self.selected = None;
                    shell.publish(message.clone());
                }
            }
            Act::Restore => {
                if let Some(edit) = &mut self.edit {
                    edit.bring_back(shell);
                } else if let Some((row, text)) = self.opened_on {
                    // By its text, the options perhaps others by now.
                    let row = if self.texts.get(*row) == Some(text) {
                        Some(*row)
                    } else {
                        self.texts.iter().position(|each| each == text)
                    };
                    if let Some(row) = row {
                        self.select(row, shell);
                    }
                }
                *self.escaping = true;
                self.close(shell);
            }
            Act::Commit => self.commit(shell),
            // Tab goes on to the next control, the list closed.
            Act::Leave => {
                self.commit(shell);
                return true;
            }
        }
        shell.capture_event();
        true
    }

    /// Makes row `row` the focused one, in view.
    fn show(
        &mut self,
        row: usize,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        self.current.set(Some(row));
        self.reveal(layout, renderer);
        shell.request_redraw();
    }

    /// Chooses row `row`, where another is chosen, the list as it is.
    fn select(&mut self, row: usize, shell: &mut Shell<'_, Message>) {
        if *self.selected != Some(row)
            && let Some(option) = self.options.get(row)
        {
            *self.selected = Some(row);
            shell.publish((self.on_select)(option.clone()));
        }
    }

    /// Closes the list, an editable box taking the row its text is (E104); a
    /// text that is no row stays the application's.
    fn commit(&mut self, shell: &mut Shell<'_, Message>) {
        if let Some(edit) = &mut self.edit {
            edit.take(shell);
        }
        self.close(shell);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E57, E105: letters within 1000 ms build one word, which starts over
    /// after that; a new word is looked for from the row after the chosen
    /// one, round the end, the word going on from the chosen row itself, and
    /// case and width do not count. With each letter alone, e after b would
    /// find Echo.
    #[test]
    fn letters_build_a_word_for_a_second() {
        let texts = ["Alpha", "Bravo", "Beta", "Echo", "ＢＡＹ"].map(str::to_owned);
        let start = Instant::now();
        let at = |ms: u64| {
            start
                .checked_add(Duration::from_millis(ms))
                .unwrap_or(start)
        };
        let mut word = Word::default();
        assert_eq!(word.push("b", &texts, None, at(0)), Some(1));
        assert_eq!(word.push("e", &texts, Some(1), at(999)), Some(2));
        assert!(word.is_open(at(1998)));
        assert!(!word.is_open(at(1999)), "1000 ms without a letter");
        assert_eq!(word.push("B", &texts, Some(2), at(1999)), Some(4));
        assert_eq!(word.push("b", &texts, Some(4), at(3000)), Some(1), "round");
        assert_eq!(word.push("x", &texts, Some(1), at(3001)), None);
    }

    /// E58: the first row that begins with the text, from the top.
    #[test]
    fn a_text_is_completed_by_the_first_row_that_begins_so() {
        let texts = ["Alpha", "Bravo", "Beta"].map(str::to_owned);
        assert_eq!(completing(&texts, "b"), Some(1));
        assert_eq!(completing(&texts, "BE"), Some(2));
        assert_eq!(completing(&texts, "x"), None);
        assert_eq!(completing(&texts, ""), None);
    }

    /// E149: a plain letter finds the accented one, typed on a closed or an
    /// open plain box and in an editable one, the word's letters together;
    /// another letter finds nothing, no row is found by more letters than it
    /// has, though "ae" and "Æ" have one key, and a space alone finds none.
    /// With the accents counted, o would find nothing.
    #[test]
    fn a_plain_letter_finds_an_accented_one() {
        let texts = ["Ábel", "Ódon", "Æ"].map(str::to_owned);
        let now = Instant::now();
        let mut word = Word::default();
        assert_eq!(word.push("o", &texts, None, now), Some(1));
        assert_eq!(word.push("d", &texts, Some(1), now), Some(1));
        assert_eq!(word.push("x", &texts, Some(1), now), None);
        for (typed, row) in [
            ("o", Some(1)),
            ("OD", Some(1)),
            ("á", Some(0)),
            ("x", None),
            ("ae", None),
            (" ", None),
        ] {
            assert_eq!(completing(&texts, typed), row, "{typed:?}");
        }
    }
}
