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
        let word = folded(&self.letters);
        let from = match selected {
            None => 0,
            Some(row) if goes_on => row,
            Some(row) => row.saturating_add(1),
        };
        (0..texts.len())
            .filter_map(|step| from.checked_add(step)?.checked_rem(texts.len()))
            .find(|row| (texts.get(*row)).is_some_and(|text| folded(text).starts_with(&word)))
    }
}

/// `text` as the search compares it: without the case and the width of its
/// letters. Their accents, which WinUI ignores too (E57), count here.
fn folded(text: &str) -> String {
    text.chars()
        .map(|letter| match u32::from(letter) {
            0x3000 => ' ',
            code @ 0xff01..=0xff5e => code
                .checked_sub(0xfee0)
                .and_then(char::from_u32)
                .unwrap_or(letter),
            _ => letter,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

/// The first row of `texts` that begins with `typed`, which completes an
/// editable box's text (E58); none where nothing is typed.
pub(crate) fn completing(texts: &[String], typed: &str) -> Option<usize> {
    let typed = folded(typed);
    (texts.iter()).position(|text| !typed.is_empty() && folded(text).starts_with(&typed))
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

/// The text of an editable box round its open list.
pub(crate) struct Edit<'b, Message> {
    /// The message of a change of the text.
    pub(crate) on_input: &'b dyn Fn(String) -> Message,
    /// The text now.
    pub(crate) text: &'b str,
    /// The text at the opening, which Escape brings back.
    pub(crate) before: Option<&'b str>,
    /// The text last taken, which Escape brings back in the closed box.
    pub(crate) kept: &'b mut Option<String>,
}

impl<'b, T, Message, Renderer> ListOverlay<'b, T, Message, Renderer>
where
    T: Clone,
    Message: Clone + 'b,
    Renderer: text::Renderer + 'b,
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
                if let (Some(edit), Some(text)) = (&self.edit, self.texts.get(row))
                    && edit.text != text
                {
                    shell.publish((edit.on_input)(text.clone()));
                    *self.wrote = true;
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
            Act::Clear => {
                if let Some(message) = self.on_clear {
                    shell.publish(message.clone());
                }
                self.close(shell);
            }
            Act::Restore => {
                if let Some(edit) = &self.edit {
                    if let Some(before) = edit.before.filter(|before| *before != edit.text) {
                        shell.publish((edit.on_input)(before.to_owned()));
                        *self.wrote = true;
                    }
                } else if let Some(row) = self.opened_on {
                    self.select(row, shell);
                }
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
    fn select(&self, row: usize, shell: &mut Shell<'_, Message>) {
        if self.selected != Some(row)
            && let Some(option) = self.options.get(row)
        {
            shell.publish((self.on_select)(option.clone()));
        }
    }

    /// Closes the list, an editable box taking the row its text is (E104); a
    /// text that is no row stays the application's.
    fn commit(&mut self, shell: &mut Shell<'_, Message>) {
        match self.selected.filter(|_| self.edit.is_some()) {
            Some(row) => self.take(row, shell),
            None => {
                if let Some(edit) = &mut self.edit {
                    *edit.kept = Some(edit.text.to_owned());
                }
                self.close(shell);
            }
        }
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
}
