//! The text of an editable combo box under `combo_box.interaction`
//! `WinUiComboBox` (windows.md E58, E104, E106): what is completed or moved
//! to stands in the field alone until it is taken, so that an application
//! that filters its rows by [`Edit::on_input`]'s texts hears of what is
//! typed and of nothing else.

use iced_core::Shell;

/// `text` as the box compares it with a whole text, without the case of its
/// letters: their accents and their width tell two texts apart, where the
/// search of a text's beginning passes over them (windows.md E149).
fn folded(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// A row whose text was written into the field.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Written {
    row: usize,
    text: String,
}

/// The text as the box's state keeps it from one view to the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Draft {
    /// The application's text as last shown or told: one that shows another
    /// has changed it, and what was written is dropped.
    last: String,
    /// The row completed or moved to, until it is taken.
    written: Option<Written>,
    /// The row last taken, which tells rows of one text apart.
    taken: Option<Written>,
    /// The text last taken, or the one at the focus, which Escape brings
    /// back, what was typed before the list opened not coming back (windows.md
    /// E121); none while the field has no focus, once what was typed is taken.
    kept: Option<String>,
    /// Whether another text was written in the place of the one there, the
    /// case not counted, all of which is then selected (E121).
    selects: bool,
}

impl Draft {
    /// The text the field shows, once it is laid out.
    pub(crate) fn text(&self) -> &str {
        match &self.written {
            Some(written) => &written.text,
            None => &self.last,
        }
    }

    /// Takes in that `text` is written in the place of the field's.
    fn replaces(&mut self, text: &str) {
        self.selects |= folded(self.text()) != folded(text);
    }

    /// Whether the whole text is to be selected since this was last asked.
    pub(crate) fn take_selects(&mut self) -> bool {
        std::mem::take(&mut self.selects)
    }
}

/// An editable box's text and rows, and what tells the application of them.
pub(crate) struct Edit<'b, T, Message> {
    pub(crate) draft: &'b mut Draft,
    /// The application's text.
    pub(crate) value: &'b mut String,
    pub(crate) options: &'b [T],
    pub(crate) texts: &'b [String],
    pub(crate) on_select: &'b dyn Fn(T) -> Message,
    /// The message of a text typed.
    pub(crate) on_input: &'b dyn Fn(String) -> Message,
}

impl<T: Clone, Message> Edit<'_, T, Message> {
    /// Takes in the application's text, and the rows there are now: the
    /// number the written row has among them, where it has another. A text
    /// the application changed itself is the one Escape brings back, as if
    /// last taken.
    pub(crate) fn sync(&mut self) -> Option<usize> {
        if self.draft.last != *self.value {
            self.draft.last.clone_from(self.value);
            self.draft.written = None;
            if let Some(kept) = &mut self.draft.kept {
                kept.clone_from(self.value);
            }
            let value = self.value.as_str();
            self.draft.taken.take_if(|taken| taken.text != value);
        }
        let row = self.row_written(self.draft.written.as_ref()?)?;
        let written = self.draft.written.as_mut()?;
        if written.row == row {
            return None;
        }
        written.row = row;
        Some(row)
    }

    /// The row `written` was made from, where that still has its text, else
    /// the first that has it.
    fn row_written(&self, written: &Written) -> Option<usize> {
        if self.texts.get(written.row) == Some(&written.text) {
            return Some(written.row);
        }
        self.texts.iter().position(|text| *text == written.text)
    }

    /// The row the application's text is: the one last taken where it is
    /// that one's, else the first of that text, in either case.
    fn chosen(&self) -> Option<usize> {
        if let Some(taken) = (self.draft.taken.as_ref()).filter(|taken| taken.text == *self.value)
            && let Some(row) = self.row_written(taken)
        {
            return Some(row);
        }
        let exact = self.texts.iter().position(|text| text == self.value);
        exact.or_else(|| {
            let value = folded(self.value);
            (self.texts.iter()).position(|text| !value.is_empty() && folded(text) == value)
        })
    }

    /// The row the field's text is.
    pub(crate) fn row(&self) -> Option<usize> {
        match &self.draft.written {
            Some(written) => self.row_written(written),
            None => self.chosen(),
        }
    }

    /// `typed` is the field's text now, which row `completes` where one
    /// does.
    pub(crate) fn type_in(&mut self, typed: String, completes: Option<usize>) {
        self.draft.last.clone_from(&typed);
        *self.value = typed;
        self.draft.written = completes.and_then(|row| self.written(row));
    }

    /// Row `row` as the field holds it once it is written there.
    fn written(&self, row: usize) -> Option<Written> {
        let text = self.texts.get(row)?.clone();
        Some(Written { row, text })
    }

    /// Writes row `row` into the field.
    pub(crate) fn write(&mut self, row: usize) {
        if let Some(written) = self.written(row) {
            self.draft.replaces(&written.text);
            self.draft.written = Some(written);
        }
    }

    /// Whether the field's text stands otherwise than it was last taken.
    pub(crate) fn is_changed(&self) -> bool {
        let Some(kept) = &self.draft.kept else {
            return false;
        };
        let moved = (self.draft.written.as_ref())
            .is_some_and(|written| written.text != *kept || self.row() != self.chosen());
        self.value != kept || moved
    }

    /// Takes the option the field's text is, where that is not the one last
    /// taken; a text that is no option stays the application's, and for an
    /// empty one or spaces the text last taken comes back (E121). Whether an
    /// option was taken.
    pub(crate) fn take(&mut self, shell: &mut Shell<'_, Message>) -> bool {
        if !self.is_changed() {
            self.draft.written = None;
            return false;
        }
        if self.draft.written.is_none() && self.value.trim().is_empty() {
            self.bring_back(shell);
            return false;
        }
        if let Some(row) = self.row() {
            self.take_row(row, shell);
            return true;
        }
        // The text of a row that the application took from its rows since.
        let text = self.draft.text().to_owned();
        self.tell(&text, shell);
        self.draft.kept = Some(text);
        false
    }

    /// Takes the option of row `row`, telling the application where it is
    /// not the one its text is already.
    pub(crate) fn take_row(&mut self, row: usize, shell: &mut Shell<'_, Message>) {
        let (Some(option), Some(text)) = (self.options.get(row), self.texts.get(row)) else {
            return;
        };
        let known = self.draft.kept.as_ref() == Some(text)
            && self.value == text
            && self.chosen() == Some(row);
        if !known {
            shell.publish((self.on_select)(option.clone()));
        }
        self.draft.replaces(text);
        self.draft.last.clone_from(text);
        self.value.clone_from(text);
        self.draft.written = None;
        self.draft.kept = Some(text.clone());
        self.draft.taken = Some(Written {
            row,
            text: text.clone(),
        });
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Shows `text`, telling the application where its own is another.
    fn tell(&mut self, text: &str, shell: &mut Shell<'_, Message>) {
        self.draft.replaces(text);
        if self.value != text {
            shell.publish((self.on_input)(text.to_owned()));
            text.clone_into(self.value);
            text.clone_into(&mut self.draft.last);
        }
        self.draft.written = None;
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Brings back the text last taken.
    pub(crate) fn bring_back(&mut self, shell: &mut Shell<'_, Message>) {
        if let Some(kept) = self.draft.kept.clone() {
            self.tell(&kept, shell);
        }
    }

    /// Takes in that the field holds the focus.
    pub(crate) fn enter(&mut self) {
        if self.draft.kept.is_none() {
            self.draft.kept = Some(self.draft.text().to_owned());
        }
    }

    /// Takes in that the field does not hold the focus: where it did, it
    /// takes the option its text is, as Tab does, however it was left. E58
    /// reads Tab alone; the rest is the connectors' choice.
    pub(crate) fn leave(&mut self, shell: &mut Shell<'_, Message>) {
        if self.draft.kept.is_some() {
            let _ = self.take(shell);
            self.draft.kept = None;
        }
    }
}
