//! [`Column`]: a table column as egui_extras' `Column` describes one, whose width, range and
//! resizing the table can read back.

use native_theme_egui::egui;

/// How a column's width begins (egui_extras-0.38.0 `src/table.rs`, `InitialColumnSize`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Initial {
    /// Sized by its contents: from egui_extras' own suggestion where `None`, else from this one.
    Auto(Option<f32>),
    /// This inner width.
    Width(f32),
    /// The room the other columns leave.
    Remainder,
}

/// A column of a [`Table`](super::Table), given through [`Look::columns`](super::Look::columns):
/// egui_extras' `Column` with the same builder methods and meanings
/// (egui_extras-0.38.0 `src/table.rs`, `Column`), which the table reads its width, range and
/// resizing from. Left to right the table hands egui_extras the same column; right to left it
/// keeps a resizable column's width itself and resizes it by handles at the column's left edge
/// (kde-more.md K246), and so from left to right at the column's right edge where the theme
/// states Qt's header sections (K1085).
///
/// All widths are inner widths: without the cell margins and the lines between the columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub(crate) initial: Initial,
    /// `None` where egui_extras' own range stands: its `Column::new` takes 0 to infinity.
    pub(crate) least: Option<f32>,
    pub(crate) most: Option<f32>,
    pub(crate) clip: bool,
    pub(crate) resizable: Option<bool>,
    pub(crate) auto_size_this_frame: bool,
}

impl Column {
    fn new(initial: Initial) -> Self {
        Self {
            initial,
            least: None,
            most: None,
            clip: false,
            resizable: None,
            auto_size_this_frame: false,
        }
    }

    /// Sized by its contents (egui_extras' `Column::auto`). With many thousands of rows laid by
    /// `TableBody::rows` or `heterogeneous_rows`, by the rows in view.
    #[must_use]
    pub fn auto() -> Self {
        Self::new(Initial::Auto(None))
    }

    /// Sized by its contents, `suggested_width` a loose suggestion that a cell of wrapping
    /// contents may be laid at (egui_extras' `Column::auto_with_initial_suggestion`).
    #[must_use]
    pub fn auto_with_initial_suggestion(suggested_width: f32) -> Self {
        Self::new(Initial::Auto(Some(suggested_width)))
    }

    /// With this width to begin with (egui_extras' `Column::initial`).
    #[must_use]
    pub fn initial(width: f32) -> Self {
        Self::new(Initial::Width(width))
    }

    /// Always this width, never narrower or wider, its contents clipped (egui_extras'
    /// `Column::exact`).
    #[must_use]
    pub fn exact(width: f32) -> Self {
        Self::initial(width).range(width..=width).clip(true)
    }

    /// The room the other columns leave, shared equally among such columns (egui_extras'
    /// `Column::remainder`). A last column of this kind is not resizable.
    #[must_use]
    pub fn remainder() -> Self {
        Self::new(Initial::Remainder)
    }

    /// Whether the column is resized by dragging its line (egui_extras' `Column::resizable`):
    /// left to right the line at its right, right to left the one at its left. Unset,
    /// `Table::resizable` says (egui_extras' `TableBuilder::resizable`, which the table cannot
    /// ask the builder, from left to right only).
    #[inline]
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = Some(resizable);
        self
    }

    /// Whether the column may be narrower than its contents, which are then clipped
    /// (egui_extras' `Column::clip`). Unset, `false`.
    #[inline]
    #[must_use]
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Never narrower than `minimum` (egui_extras' `Column::at_least`).
    #[inline]
    #[must_use]
    pub fn at_least(mut self, minimum: f32) -> Self {
        self.least = Some(minimum);
        self
    }

    /// Never wider than `maximum` (egui_extras' `Column::at_most`).
    #[inline]
    #[must_use]
    pub fn at_most(mut self, maximum: f32) -> Self {
        self.most = Some(maximum);
        self
    }

    /// The widths the column may take (egui_extras' `Column::range`).
    #[inline]
    #[must_use]
    pub fn range(mut self, range: impl Into<egui::Rangef>) -> Self {
        let range = range.into();
        self.least = Some(range.min);
        self.most = Some(range.max);
        self
    }

    /// Sized by its contents in this pass (egui_extras' `Column::auto_size_this_frame`): set
    /// on an action, not in every pass.
    #[inline]
    #[must_use]
    pub fn auto_size_this_frame(mut self, auto_size_this_frame: bool) -> Self {
        self.auto_size_this_frame = auto_size_this_frame;
        self
    }

    /// `width` within the column's range, never below 0: where it states none, egui_extras'
    /// own, 0 to infinity (egui_extras-0.38.0 `src/table.rs`, `Column::new`).
    pub(crate) fn within(&self, width: f32) -> f32 {
        let width = self.least.map_or(width, |least| width.max(least)).max(0.0);
        self.most.map_or(width, |most| width.min(most))
    }

    /// Whether the column is sized to its contents ([`Column::auto`],
    /// [`Column::auto_with_initial_suggestion`]) or fitted to them this pass
    /// (`auto_size_this_frame`).
    pub(crate) fn fits_contents(&self) -> bool {
        matches!(self.initial, Initial::Auto(_)) || self.auto_size_this_frame
    }

    /// The column egui_extras takes for this one.
    pub(crate) fn extras(&self) -> egui_extras::Column {
        let mut column = match self.initial {
            Initial::Auto(None) => egui_extras::Column::auto(),
            Initial::Auto(Some(width)) => egui_extras::Column::auto_with_initial_suggestion(width),
            Initial::Width(width) => egui_extras::Column::initial(width),
            Initial::Remainder => egui_extras::Column::remainder(),
        };
        if let Some(least) = self.least {
            column = column.at_least(least);
        }
        if let Some(most) = self.most {
            column = column.at_most(most);
        }
        if let Some(resizable) = self.resizable {
            column = column.resizable(resizable);
        }
        column
            .clip(self.clip)
            .auto_size_this_frame(self.auto_size_this_frame)
    }
}

impl From<Column> for egui_extras::Column {
    fn from(column: Column) -> Self {
        column.extras()
    }
}
