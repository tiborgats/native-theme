//! The dialog (spec §5).

use std::sync::Arc;

use super::WidgetOrigin;
use crate::geometry::{Edges, Stroke};
use crate::layout::{
    DialogButtonAlign, DialogButtonOrder, DialogButtonRole, DialogDefaultButton, DialogPlacement,
    DialogTitlePlacement,
};
use crate::motion::{DialogEntranceStyle, Transition};
use crate::style::{IconStyle, PartStyle, TextStyle};

/// How a dialog answers the keyboard and the pointer
/// ([`DialogWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogInteraction {
    /// Qt Widgets' `QDialog`, as KDE runs it (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **Enter and Return** (kde-more.md K234, K586): a focused push button
    ///   made in the dialog (Qt's `autoDefault` one, as every push button
    ///   made in it is, K932) takes them and is pressed; where nothing takes
    ///   them (a line field after its own submit, a check box) they press the
    ///   default button, the one [`DialogWidget::default_button`] names, and
    ///   nothing where it names none. In a multi-line field they are the
    ///   field's, a new line, and the dialog stays open (K584); Shift+Return
    ///   in a line field submits it and presses no button (K586); a Return
    ///   that chooses a completion from a line field's open list presses
    ///   nothing more (K586).
    /// * **Ctrl+Return and Ctrl+keypad Enter** press the default button from
    ///   any field, a multi-line one included, and the field's text stays
    ///   unchanged (K585).
    /// * **The focus as the dialog opens** (K234, K932): the first control of
    ///   the Tab order, but the default button where that first control is a
    ///   push button; in a dialog whose only control is a button row of one
    ///   Close button, that button.
    /// * **Tab** (K234, K933) goes in the order the controls were made and
    ///   Shift+Tab the other way, each going round inside the dialog; the
    ///   focus never leaves it, and a dialog of one control keeps it there.
    /// * **Escape** closes the dialog (K934).
    /// * **At close** (K934), by Escape or a button: the window the dialog
    ///   was opened from keeps the control that had the focus then as its own
    ///   focus control, so the focus is back on it as soon as that window is
    ///   active again; making it active is the window manager's.
    ///
    /// Not measured, and so left to the toolkit's own under this rule:
    /// whether an Enter held down since before the dialog opened presses
    /// anything, a press outside the dialog, and how soon KWin makes the
    /// window it was opened from active again.
    QDialog,
    /// Kirigami's `Dialog` and `PromptDialog`, as KDE runs them (kirigami
    /// 6.33.0, Qt 6.12.1):
    ///
    /// * **No default button** (kde-more.md K377): none is drawn apart, and
    ///   [`DialogWidget::default_button`] names none.
    /// * **The focus as the dialog opens the first time** is on the dialog
    ///   itself, on none of its controls (K234, K377); opened again, see
    ///   **At close** below.
    /// * **Enter and Return** press no button, with the focus on the dialog
    ///   or on a button the Tab key reached; in a text field they only
    ///   submit the field, and the dialog stays open (K234, K377).
    /// * **Space** presses a focused button at the key's release (K234).
    /// * **Escape** rejects the dialog and closes it (K377, K234).
    /// * **Tab** (K234) goes from the dialog to the footer's buttons from
    ///   left to right, then the title's close button, then the content, and
    ///   round again; without a footer, to the close button first; a
    ///   `PromptDialog` has no title and so no close button. Of the footer's
    ///   buttons a custom action's comes before the standard ones (K377).
    /// * **A release outside the dialog** closes it (K189, read in
    ///   Kirigami's files: `CloseOnReleaseOutside`).
    /// * **At close** the focus is back on the control that opened the
    ///   dialog, and a dialog opened again has the focus on its first Tab
    ///   stop (K234).
    ///
    /// Not measured, and so left to the toolkit's own under this rule:
    /// Ctrl+Return and Ctrl+keypad Enter, whether the press of a click
    /// released outside must come down outside too, an Enter held down since
    /// before the dialog opened, and right to left.
    KirigamiDialog,
}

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
    /// Whether the accepting button stands before or after the rejecting one,
    /// in the reading direction; `None` where no source states it. Where it
    /// and [`button_roles`](Self::button_roles) disagree on the two, this one
    /// holds ([`button_places`](Self::button_places)).
    pub button_order: Option<DialogButtonOrder>,
    /// The order in which the buttons of each role stand along the button
    /// row, from its leading end in the reading direction; `None` where no
    /// source states it. A role is named at most once.
    pub button_roles: Option<Arc<[DialogButtonRole]>>,
    /// Which button is the dialog's default one, drawn apart and pressed by
    /// Return and Enter, or that none is; `None` where no source states it.
    pub default_button: Option<DialogDefaultButton>,
    /// Where the button row's buttons stand along the footer: at its
    /// leading end, centred, or at its trailing end; `None` where no source
    /// states it.
    pub button_align: Option<DialogButtonAlign>,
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
    /// How a title beside the close button is centred down the header on
    /// whole pixels; `None` where no source states it (the toolkit's own
    /// centring).
    pub title_placement: Option<DialogTitlePlacement>,
    /// The space between the title's end and the close button's box, in
    /// logical pixels: a longer title is cut there; `None` where no source
    /// states it (the toolkit's own room).
    pub title_close_gap: Option<f32>,
    /// Whether the button row stacks its buttons in a column where they do
    /// not fit its width (`true`), or keeps them in one row, each narrower
    /// (`false`); `None` where no source states it (the toolkit's own
    /// layout).
    pub button_row_stacks: Option<bool>,
    /// How the dialog answers the keyboard and the pointer: the keys that
    /// press its buttons, its first focus and Tab order, its scrim and the
    /// focus it gives back; `None` where no source states it (the toolkit's
    /// own). A connector runs the stated model whatever the dialog's look.
    /// Where it is `None` the connector leaves them to its toolkit's own
    /// dialog (egui's `Modal` binds Escape alone and moves no focus;
    /// gpui-component's dialog takes Enter as confirm and Escape as cancel,
    /// focuses its first focusable control and closes at a press on the
    /// backdrop), and where its toolkit has none (iced) binds no platform
    /// key: the application's buttons and callbacks, and the toolkit's own
    /// focus traversal.
    pub interaction: Option<DialogInteraction>,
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
            button_roles: None,
            default_button: None,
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
            title_placement: None,
            title_close_gap: None,
            button_row_stacks: None,
            interaction: None,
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

    /// Where an application's buttons stand in the button row, from `roles`,
    /// each button's role in the application's own order: the buttons'
    /// indices into `roles`, from the row's leading end to its trailing end in
    /// the reading direction.
    ///
    /// - Where [`button_roles`](Self::button_roles) names every role in
    ///   `roles`: in the order of the roles there (KDE K375), the buttons of
    ///   one role in the application's order, as Qt Widgets' button box keeps
    ///   the order they were added in (KDE K371). Kirigami's dialog takes its
    ///   standard buttons as a set and keeps a fixed order inside a role (OK
    ///   before Save, Close before Cancel; KDE K375), which a
    ///   role alone does not tell: the application gives that order. Where
    ///   [`button_order`](Self::button_order) is stated and puts the accepting
    ///   and the rejecting role the other way round, those two change places
    ///   in that order first.
    /// - Else, where every button accepts or rejects and `button_order` is
    ///   stated: by `button_order`, the buttons of one role in the
    ///   application's order.
    /// - Else `None`: no source places these buttons.
    #[must_use]
    pub fn button_places(&self, roles: &[DialogButtonRole]) -> Option<DialogButtonPlaces> {
        let ranks = self
            .role_order()
            .and_then(|order| {
                roles
                    .iter()
                    .map(|role| order.iter().position(|named| named == role))
                    .collect::<Option<Vec<usize>>>()
            })
            .or_else(|| {
                let accept_first = self.button_order? == DialogButtonOrder::PrimaryLeft;
                roles
                    .iter()
                    .map(|role| match role {
                        DialogButtonRole::Accept => Some(usize::from(!accept_first)),
                        DialogButtonRole::Reject => Some(usize::from(accept_first)),
                        _ => None,
                    })
                    .collect()
            })?;
        let mut ranked: Vec<(usize, usize)> = ranks.into_iter().enumerate().collect();
        ranked.sort_by_key(|&(_, rank)| rank);
        Some(DialogButtonPlaces {
            main: ranked.into_iter().map(|(index, _)| index).collect(),
        })
    }

    /// [`button_roles`](Self::button_roles), the accepting and the rejecting
    /// role swapped where [`button_order`](Self::button_order) puts them the
    /// other way round.
    fn role_order(&self) -> Option<Vec<DialogButtonRole>> {
        let order = self.button_roles.as_deref()?;
        let place = |wanted| order.iter().position(|role| *role == wanted);
        let swapped = match (
            place(DialogButtonRole::Accept),
            place(DialogButtonRole::Reject),
            self.button_order,
        ) {
            (Some(accept), Some(reject), Some(button_order)) => {
                (accept < reject) != (button_order == DialogButtonOrder::PrimaryLeft)
            }
            _ => false,
        };
        Some(
            order
                .iter()
                .map(|&role| match role {
                    DialogButtonRole::Accept if swapped => DialogButtonRole::Reject,
                    DialogButtonRole::Reject if swapped => DialogButtonRole::Accept,
                    other => other,
                })
                .collect(),
        )
    }
}

/// Where an application's buttons stand in a dialog's button row
/// ([`DialogWidget::button_places`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct DialogButtonPlaces {
    /// The buttons that stand together, one gap apart, where
    /// [`button_align`](DialogWidget::button_align) puts them: their indices
    /// in the application's order, from the row's leading end to its trailing
    /// end in the reading direction.
    pub main: Vec<usize>,
}
