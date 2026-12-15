//! The combo box (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Edges;
use crate::motion::Transition;
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A colour shown as a box in a combo box (a colour combo box): in the
/// field and in a row of its list.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct ColorSwatch {
    /// The box's edges in the field, each as a distance inward from the
    /// label's room (inside the field's padding, before the arrow's area),
    /// in logical pixels; a negative one lies outside the room.
    pub field_inset: Edges,
    /// The box's distance from a list row's edge, on every side, in logical
    /// pixels; a colour's row is as high as the text's line and twice this.
    pub row_inset: f32,
    /// The box's corner radius, in logical pixels.
    pub radius: f32,
}

impl ColorSwatch {
    /// A swatch of these insets and radius.
    #[must_use]
    pub fn new(field_inset: Edges, row_inset: f32, radius: f32) -> Self {
        Self {
            field_inset,
            row_inset,
            radius,
        }
    }
}

/// A combo box, the button that opens a drop-down list: its field, the
/// current choice's label, the chevron and the open list. The open combo box
/// is the one queried with `OPEN`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComboBoxWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The width of the area at the field's end that holds the chevron, in
    /// logical pixels; `None` where no source states it.
    pub arrow_area_width: Option<f32>,
    /// The opacity of the whole disabled combo box drawn as one group;
    /// `None` where no source states it.
    pub disabled_opacity: Option<f32>,
    /// The padding of a row of the open list, from the row's outer edge to
    /// its text, in logical pixels; such a row has no margin. `None` where no
    /// source states it (the list row's own padding).
    pub row_padding: Option<Edges>,
    /// How many rows the open list shows before it scrolls, at least one;
    /// `None` where no source states it.
    pub max_rows: Option<u32>,
    /// The box a colour combo box shows its colour in; `None` where no
    /// source states it (the box fills the label's room and the row's
    /// content room, square).
    pub swatch: Option<ColorSwatch>,
    /// How the open list vanishes: its opacity from 1 to 0 over this
    /// transition; `None` where no source states it (it is gone at once).
    pub list_exit_transition: Option<Transition>,
    pub(crate) field: PartRules,
    pub(crate) label: TextRules,
    pub(crate) list: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) chevron: IconRules,
    pub(crate) edit_chevron: IconRules,
}

/// The parts of a combo box for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComboBoxParts {
    /// The field.
    pub field: PartStyle,
    /// The current choice's text.
    pub label: TextStyle,
    /// The open list.
    pub list: PartStyle,
    /// A row of the open list.
    pub item: PartStyle,
    /// A row of the open list's text.
    pub item_label: TextStyle,
    /// The chevron.
    pub chevron: IconStyle,
    /// The chevron of an editable combo box.
    pub edit_chevron: IconStyle,
}

impl ComboBoxWidget {
    /// A combo box of these rule sets and metrics; its list, the list's rows
    /// and their text state nothing.
    pub(crate) fn new(
        origin: WidgetOrigin,
        field: PartRules,
        label: TextRules,
        chevron: IconRules,
        arrow_area_width: Option<f32>,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            arrow_area_width,
            disabled_opacity,
            row_padding: None,
            max_rows: None,
            swatch: None,
            list_exit_transition: None,
            field,
            label,
            list: unstated_part(),
            item: unstated_part(),
            item_label: unstated_text(),
            chevron,
            edit_chevron: unstated_icon(),
        }
    }

    /// A combo box that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            None,
            None,
        )
    }

    /// Whether the combo box is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The field's style for `query`.
    #[must_use]
    pub fn field(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.field.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The open list's style for `query`: its fill, line, corners and
    /// shadows. Its padding counts from the line's inner edge; a negative
    /// padding lets the rows reach over the line. Its margin is its room
    /// round the field it opens from: the list is as wide as the field less
    /// the side margins, so a negative one makes it wider, and its top margin
    /// is its distance below the field.
    #[must_use]
    pub fn list(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.list.eval(&query.into())
    }

    /// A row of the open list's style for `query`, as a menu's item: its
    /// fill, line and corners in each state, the pointer's row queried with
    /// `HOVER`, the current row, which the keyboard moves, with `SELECTED`.
    /// Its padding is [`row_padding`](Self::row_padding). Where it states
    /// nothing, as where no source states it, a row looks as the list's own
    /// row, [`ListWidget::row`](crate::ListWidget::row) and
    /// [`ListWidget::highlight`](crate::ListWidget::highlight).
    #[must_use]
    pub fn item(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.item.eval(&query.into())
    }

    /// The text style for `query` of a row of the open list, queried as
    /// [`item`](Self::item) is. Where it states nothing, as where no source
    /// states it, a row's text looks as the list's own,
    /// [`ListWidget::item_label`](crate::ListWidget::item_label).
    #[must_use]
    pub fn item_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.item_label.eval(&query.into())
    }

    /// The chevron's style for `query`.
    #[must_use]
    pub fn chevron(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.chevron.eval(&query.into())
    }

    /// The chevron's style for `query` in an editable combo box, the arrow at
    /// the end of its text field: `HOVER` with the pointer on the arrow's
    /// column, not elsewhere on the field. Where it states no colour, the
    /// arrow takes the field's text colour.
    #[must_use]
    pub fn edit_chevron(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.edit_chevron.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ComboBoxParts {
        let query = query.into();
        ComboBoxParts {
            field: self.field.eval(&query),
            label: self.label.eval(&query),
            list: self.list.eval(&query),
            item: self.item.eval(&query),
            item_label: self.item_label.eval(&query),
            chevron: self.chevron.eval(&query),
            edit_chevron: self.edit_chevron.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `combo_box.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("combo_box.field", self.field.dead_rules()),
            ("combo_box.label", self.label.dead_rules()),
            ("combo_box.list", self.list.dead_rules()),
            ("combo_box.item", self.item.dead_rules()),
            ("combo_box.item_label", self.item_label.dead_rules()),
            ("combo_box.chevron", self.chevron.dead_rules()),
            ("combo_box.edit_chevron", self.edit_chevron.dead_rules()),
        ]
    }
}
