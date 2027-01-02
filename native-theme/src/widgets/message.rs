//! The message (KDE spec §2.7).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Corners;
use crate::layout::TitleAlign;
use crate::query::StatusQuery;
use crate::roles::StatusKind;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A message shown inline in a page: a box of its status kind with an icon
/// and a text. Each part is asked with the message's [`StatusKind`]; its
/// icon is the role [`IconRole::for_message`](crate::IconRole::for_message)
/// of that kind, and a platform that draws two pictures there lays
/// [`symbol`](Self::symbol) on it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MessageWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// The space between the icon and the text, in logical pixels; `None`
    /// where no source states it.
    pub icon_text_gap: Option<f32>,
    /// The corners of the container's fill where they are not the
    /// container's less the line's share: the radii of the fill's own
    /// outline, used as stated; its box is still inset as the stroke's
    /// [`StrokeAlign`](crate::geometry::StrokeAlign) says. `None`: the
    /// radii by that rule too.
    pub fill_corners: Option<Corners>,
    /// The tallest text, in logical pixels, beside which the icon is centred
    /// in the content box; beside a taller text the icon stands at the
    /// content's top plus a fixed distance. `None` where no source states it
    /// (the toolkit's own). Under KDE (Kirigami's `InlineMessage`): the icon
    /// is centred while the text is at most 37 high and stands 4 below the
    /// content's top from 38 up, whatever the number of lines (kde-more.md
    /// K757: no reading crosses, six families, light and dark, scales 1 and
    /// 2 at the general font 10 pt, and at 8 and 13.5 pt at scale 1); only
    /// whole text heights were read (K757). A connector compares the text's
    /// laid-out height rounded up to a whole logical pixel, as Qt lays text
    /// out: K753 and K754 read that rounding for Kirigami's dialog heading,
    /// and its use here extends it from the heading to the message's label.
    /// Centred, the icon 22 high stands `(c − 22) / 2` below the content's
    /// top, `c` the larger of 32 and the text's height, an odd spare's half
    /// pixel down (K758). Not measured: the message's label laid out at a
    /// fractional height, so the rounding up of its height; another icon
    /// size, a message with actions or a close button, and right to left.
    pub icon_centred_up_to: Option<f32>,
    /// Where the text stands along the message, between its icon and its
    /// buttons where it has any; `None` where no source states it (the
    /// toolkit's own).
    pub label_align: Option<TitleAlign>,
    pub(crate) container: PartRules<Option<StatusKind>>,
    pub(crate) label: TextRules<Option<StatusKind>>,
    pub(crate) icon: IconRules<Option<StatusKind>>,
    pub(crate) symbol: IconRules<Option<StatusKind>>,
}

/// The parts of a message for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MessageParts {
    /// The box.
    pub container: PartStyle,
    /// The text.
    pub label: TextStyle,
    /// The icon.
    pub icon: IconStyle,
    /// The picture laid on the icon.
    pub symbol: IconStyle,
}

impl MessageWidget {
    /// A message of these rule sets and this gap, its fill's corners
    /// unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules<Option<StatusKind>>,
        label: TextRules<Option<StatusKind>>,
        icon: IconRules<Option<StatusKind>>,
        icon_text_gap: Option<f32>,
    ) -> Self {
        Self {
            origin,
            icon_text_gap,
            fill_corners: None,
            icon_centred_up_to: None,
            label_align: None,
            container,
            label,
            icon,
            symbol: unstated_icon(),
        }
    }

    /// A message that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            None,
        )
    }

    /// Whether the message is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The box's style for `query`.
    #[must_use]
    pub fn container(&self, query: impl Into<StatusQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// The text's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StatusQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The icon's style for `query`.
    #[must_use]
    pub fn icon(&self, query: impl Into<StatusQuery>) -> IconStyle {
        self.icon.eval(&query.into())
    }

    /// The style for `query` of a second picture laid on the
    /// [`icon`](Self::icon), centred on it, in its own size and colour, where
    /// the platform draws the icon of two: the one
    /// [`message_symbol_name`](crate::icons::message_symbol_name) names.
    /// Where it states nothing, the icon stands alone.
    #[must_use]
    pub fn symbol(&self, query: impl Into<StatusQuery>) -> IconStyle {
        self.symbol.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StatusQuery>) -> MessageParts {
        let query = query.into();
        MessageParts {
            container: self.container.eval(&query),
            label: self.label.eval(&query),
            icon: self.icon.eval(&query),
            symbol: self.symbol.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `message.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("message.container", self.container.dead_rules()),
            ("message.label", self.label.dead_rules()),
            ("message.icon", self.icon.dead_rules()),
            ("message.symbol", self.symbol.dead_rules()),
        ]
    }
}
