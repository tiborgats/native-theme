//! The dialog (spec §5).

use super::WidgetOrigin;
use crate::geometry::{Edges, Stroke};
use crate::layout::{DialogButtonOrder, DialogPlacement, TitleAlign};
use crate::motion::{DialogEntranceStyle, Transition};
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A dialog window. Its size limits are `panel.min_size` and
/// `panel.max_size`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct DialogWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent buttons of the button row, in logical
    /// pixels, between their boxes: each button's frame stands inside its
    /// box by the margin of [`ButtonWidget::body`](crate::ButtonWidget::body).
    pub button_gap: f32,
    /// Which end of the button row the primary button takes; `None` where no
    /// source states it.
    pub button_order: Option<DialogButtonOrder>,
    /// Where the button row's buttons stand along the footer: at its
    /// leading end, centred, or at its trailing end; `None` where no source
    /// states it. Buttons a platform sets apart at the other end (KDE's Help
    /// and Reset) are not stated here.
    pub button_align: Option<TitleAlign>,
    /// How the dialog moves onto the screen as it opens; `None` where no
    /// source states it.
    pub entrance: Option<DialogEntranceStyle>,
    /// How far the entrance moves the dialog, in logical pixels; `None` where
    /// no source states it.
    pub entrance_distance: Option<f32>,
    /// The entrance's duration and curve; `None` where no source states it.
    pub entrance_transition: Option<Transition>,
    /// How the dialog leaves: its entrance run backwards over this
    /// transition; `None` where no source states it (it is gone at once).
    pub exit_transition: Option<Transition>,
    /// The least distance between the panel and the window's edge, in
    /// logical pixels; `None` where no source states it.
    pub window_margin: Option<f32>,
    /// Whether the panel is as wide as its header, content and footer need;
    /// `None` where no source states it (the toolkit's own width).
    pub width_from_content: Option<bool>,
    /// Where the dialog is placed; `None` where no source states it (the
    /// toolkit's own place).
    pub placement: Option<DialogPlacement>,
    /// Whether the buttons of the button row (OK, Cancel) carry icons; `None`
    /// where no source states it.
    pub button_icons: Option<bool>,
    /// The padding of the header, which holds the title, in logical pixels.
    /// Where both it and [`footer_padding`](Self::footer_padding) are stated,
    /// `panel.padding` is the content's alone, and above a footer its lower
    /// side is not applied; where either is `None`, one `panel.padding` goes
    /// round the whole dialog. Whether it counts from the panel's outer edge
    /// or from its line's inner edge:
    /// [`header_footer_from_outer_edge`](Self::header_footer_from_outer_edge).
    pub header_padding: Option<Edges>,
    /// The padding of the footer, which holds the button row, in logical
    /// pixels; as [`header_padding`](Self::header_padding), from the edge
    /// [`header_footer_from_outer_edge`](Self::header_footer_from_outer_edge)
    /// names. It reaches the buttons' boxes, as
    /// [`button_gap`](Self::button_gap) does.
    pub footer_padding: Option<Edges>,
    /// Whether [`header_padding`](Self::header_padding) and
    /// [`footer_padding`](Self::footer_padding) count from the panel's outer
    /// edge, the panel's line inside them (`true`), or from the line's inner
    /// edge, as a part's padding counts (`false`). The content's padding,
    /// `panel.padding`, counts from the line's inner edge either way. `None`
    /// where no source states it (from the line's inner edge).
    pub header_footer_from_outer_edge: Option<bool>,
    /// The line under the header and above the footer, drawn only while the
    /// content scrolls; `None` where no source states it.
    pub area_line: Option<Stroke>,
    /// Whether a dialog that can be dismissed has a close button in its
    /// title; `None` where no source states it (what the toolkit's own
    /// dialog does).
    pub close_button: Option<bool>,
    /// The panel.
    pub panel: PartStyle,
    /// The title.
    pub title: TextStyle,
    /// The body text.
    pub body: TextStyle,
    /// The icon beside the message.
    pub icon: IconStyle,
}

impl DialogWidget {
    /// A dialog of these parts and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one style per part of spec §5's table, and its metrics"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        panel: PartStyle,
        title: TextStyle,
        body: TextStyle,
        icon: IconStyle,
        button_gap: f32,
        button_order: Option<DialogButtonOrder>,
        entrance: Option<DialogEntranceStyle>,
    ) -> Self {
        Self {
            origin,
            button_gap,
            button_order,
            button_align: None,
            entrance,
            entrance_distance: None,
            entrance_transition: None,
            exit_transition: None,
            window_margin: None,
            width_from_content: None,
            placement: None,
            button_icons: None,
            header_padding: None,
            footer_padding: None,
            header_footer_from_outer_edge: None,
            area_line: None,
            close_button: None,
            panel,
            title,
            body,
            icon,
        }
    }

    /// A dialog that states nothing: every part empty, the button gap its
    /// type's default, no button order, no entrance.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            PartStyle::default(),
            TextStyle::default(),
            TextStyle::default(),
            IconStyle::default(),
            f32::default(),
            None,
            None,
        )
    }

    /// Whether the dialog is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
