//! The popover (spec §5).

use super::WidgetOrigin;
use crate::motion::{PanelSlide, Transition};
use crate::style::{PartStyle, TextStyle};

/// A popover: a panel anchored to a control, with an arrow pointing at it.
/// A menu's popup is framed by `panel` where the menu states no frame of its
/// own.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PopoverWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The size the popover, its arrow with it, grows from as it opens, as a
    /// part of its full size, 0 or more, while its opacity goes from 0 to 1;
    /// 1 where it keeps its size. The arrow's tip stays where it is. The size
    /// runs along the panel's [`transition`](PartStyle::transition), past 1
    /// where that does, and back to the same size along
    /// [`exit_transition`](Self::exit_transition). `None` where no source
    /// states it (the popover keeps its size). A popover without an arrow
    /// keeps its size whatever this states and fades alone: no source
    /// measures a growth without a tip to grow from.
    pub entrance_scale: Option<f32>,
    /// How the popover slides to its place as it opens, beside the fade the
    /// panel's [`transition`](PartStyle::transition) times; it goes without
    /// one. `None` where no source states it: it does not move.
    pub entrance_slide: Option<PanelSlide>,
    /// How the panel vanishes: its opacity from 1 to 0 over this transition;
    /// `None` where no source states it (it is gone at once).
    pub exit_transition: Option<Transition>,
    /// The panel.
    pub panel: PartStyle,
    /// The arrow pointing at the anchor.
    pub arrow: PartStyle,
    /// The text.
    pub text: TextStyle,
}

impl PopoverWidget {
    /// A popover of these parts.
    pub(crate) fn new(
        origin: WidgetOrigin,
        panel: PartStyle,
        arrow: PartStyle,
        text: TextStyle,
    ) -> Self {
        Self {
            origin,
            entrance_scale: None,
            entrance_slide: None,
            exit_transition: None,
            panel,
            arrow,
            text,
        }
    }

    /// A popover that states nothing: every part empty.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            PartStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
        )
    }

    /// Whether the popover is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
