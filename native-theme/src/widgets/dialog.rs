//! The dialog (spec §5).

use std::sync::Arc;

use super::WidgetOrigin;
use crate::geometry::{Edges, Stroke};
use crate::layout::{
    DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder, DialogButtonRole,
    DialogButtonShares, DialogDefaultButton, DialogPlacement, DialogTextAlign,
    DialogTitlePlacement,
};
use crate::motion::{DialogEntranceStyle, Transition};
use crate::style::{IconStyle, PartStated, PartStyle, TextStyle};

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
    /// * **Enter and Return with a modifier, from a control that is no field**
    ///   (K1062, the focus on a check box): Shift+, Alt+ and Ctrl+Return
    ///   press nothing; Shift+ and Alt+keypad Enter press the default button;
    ///   an auto-repeated Return or Enter presses it as the first press does.
    ///   Not read: Ctrl+keypad Enter there.
    /// * **The focus as the dialog opens** (K234, K932): the first control of
    ///   the Tab order, but the default button where that first control is a
    ///   push button; in a dialog whose only control is a button row of one
    ///   Close button, that button. So at every opening of a dialog made anew
    ///   for it; the same dialog opened again gives the focus back to the
    ///   control that had it as it closed (K967).
    /// * **An Enter held down since before the dialog opened** (K966): its
    ///   release presses nothing, but each of its key repeats goes to the
    ///   dialog's focus control, so the default button is pressed and the
    ///   dialog accepted (from a line field after the field's own submit).
    /// * **Tab** (K234, K933) goes in the order the controls were made and
    ///   Shift+Tab the other way, each going round inside the dialog; the
    ///   focus never leaves it, and a dialog of one control keeps it there.
    /// * **Space** holds a focused push button down at the key's press and
    ///   clicks it at the release: the accepting button accepts the dialog
    ///   and the rejecting one rejects it, each closing it, and a button of
    ///   the content is clicked, the dialog staying open; in a line field
    ///   Space is typed (K234, K957). Where the focus moves while Space is
    ///   held, by Tab or by a click on a control that takes the focus, the
    ///   button is let go at the move and the release clicks nothing; a
    ///   click on what takes no focus (a label) keeps the press, and the
    ///   release clicks the button (K963).
    /// * **The arrow keys** on a focused push button move the focus along
    ///   the Tab order, going round, to every kind of control: Right and
    ///   Down to the next, Left and Up to the one before; from right to left
    ///   Left and Right swap, Up and Down do not. In a line field they are
    ///   the field's. No arrow presses a button (K959).
    /// * **Right to left** (K959) the button row is mirrored, the accepting
    ///   button at the right; the Tab order does not change.
    /// * **Escape** closes the dialog (K934).
    /// * **At close** (K934), by Escape or a button: the window the dialog
    ///   was opened from keeps the control that had the focus then as its own
    ///   focus control, so the focus is back on it as soon as that window is
    ///   active again; making it active is the window manager's. Under KWin
    ///   that window is active 2.7 to 41.0 ms after the close (K984, a
    ///   virtual KWin on a loaded machine).
    /// * **A press outside the dialog** (K983, K984), of any mouse button,
    ///   on the window it was opened from: nothing; no control there gets
    ///   it, the dialog stays open and active, the focus in it, modal to its
    ///   window or to the application alike.
    ///
    /// Not measured: the close's timing in a Plasma session.
    QDialog,
    /// Kirigami's `Dialog` and `PromptDialog`, as KDE runs them (kirigami
    /// 6.33.0, Qt 6.12.1):
    ///
    /// * **No default button** (kde-more.md K377): none is drawn apart, and
    ///   [`DialogWidget::default_button`] names none.
    /// * **The focus as the dialog opens the first time** is on the dialog
    ///   itself, on none of its controls (K234, K377, K939). The same dialog
    ///   opened again gives the focus back to the control that had it as it
    ///   closed, the title's close button and every control of the content
    ///   included, but where that was a footer button the focus goes to the
    ///   accepting one (OK), and in a dialog whose footer is one Close button,
    ///   to the footer itself (K939). By the footer (K1011, one dialog object
    ///   reopened): Cancel alone, or Cancel with Apply, gives the footer
    ///   itself, no button; OK with Save and Cancel gives OK; a footer the
    ///   application replaced by a button box whose first button is an
    ///   accepting one of its own gives that button, at the first opening
    ///   too. An action the application adds to the footer stands after
    ///   Cancel, and its press neither accepts nor closes the dialog; Apply's
    ///   leaves it open. A dialog made anew for each opening has the focus on
    ///   itself at every opening (K967).
    /// * **An Enter held down since before the dialog opened** presses
    ///   nothing: its release and its key repeats go to the dialog itself
    ///   (K965).
    /// * **Enter and Return**, the keypad's Enter and **Ctrl**, **Shift** or
    ///   **Alt** with either (K1012, Shift and Alt read on the buttons) press
    ///   no button, with the focus on the dialog or on any button the
    ///   Tab key reached; in a line field they only submit the field, and in
    ///   a multi-line field Enter and Return make a new line and Ctrl with
    ///   either does nothing; the dialog stays open in every case (K234,
    ///   K377, K940). With the focus in a table or list view of the content
    ///   they are the view's, and the dialog is neither accepted nor closed
    ///   (K1102 to K1105).
    /// * **Space** holds a focused button down at the key's press and acts
    ///   at its release: the accepting button (OK) accepts the dialog, the
    ///   rejecting one (Cancel) and both close buttons, the footer's and the
    ///   title's, reject it, each closing it, and a button of the content is
    ///   clicked, the dialog staying open; in a line field Space is typed
    ///   (K234, K956). Where the focus moves while Space is held, by Tab or
    ///   by a click on a control that takes the focus, the button is let go
    ///   at the move and the release does nothing; a click on what takes no
    ///   focus (the title's text) keeps the press, and the release acts
    ///   (K962).
    /// * **Escape** rejects the dialog and closes it at the key's press,
    ///   from every control, the fields included (K377, K234, K941).
    /// * **Tab** (K234, K943) goes from the dialog to the footer's buttons
    ///   in their order (OK first, from left to right in a dialog laid left
    ///   to right), then the title's close button, then the
    ///   content's controls, and round again, never leaving the dialog;
    ///   Shift+Tab the other way, going round too; without a footer, to the
    ///   close button first; a `PromptDialog` has no title and so no close
    ///   button. Of the footer's buttons a custom action's comes before the
    ///   standard ones (K377). A multi-line field keeps Tab, which types a
    ///   tab there; Shift+Tab leaves it.
    /// * **A table or list view in the content** (K1099, K1100, K1104) is a
    ///   Tab stop in the content's place of the Tab order, after
    ///   the content's controls before it, so Shift+Tab from the dialog
    ///   itself goes first to a view standing last. A view that keeps Tab
    ///   (a table under [`ListInteraction::QtItemView`](crate::ListInteraction::QtItemView))
    ///   keeps it in the dialog too: once the focus is in it, Tab and
    ///   Shift+Tab stay there. From a view that lets Tab out, Tab goes to the
    ///   content's next stop, else round to the footer's first button, and
    ///   Shift+Tab to the stop before it; the view keeps its current item
    ///   and gives it back when the focus returns. How the view answers its
    ///   own keys is [`ListWidget::interaction`](crate::ListWidget::interaction)'s.
    ///   Not measured: Escape, Space, Home, End and the page keys with the
    ///   focus in a view.
    /// * **Right to left** (K958) the dialog is mirrored: the footer's
    ///   accepting button at the right and the rejecting one at the left, the
    ///   title's close button at the left and the title at the right; the
    ///   Tab order does not change.
    /// * **Left and Right**, with the focus on a footer button, step the
    ///   footer's current button, which is the accepting one (OK) at every
    ///   opening and which Tab and Shift+Tab never move: one button towards
    ///   that side on the screen, in either direction, and the focus goes to
    ///   it; at the row's end nothing happens and the focus stays where it is
    ///   (so with the focus on Cancel reached by Tab, left to right, Left does
    ///   nothing and Right focuses Cancel) (K958, K964). Up and Down do
    ///   nothing there, and no arrow does anything on the title's close
    ///   button, the content's controls or the dialog itself; no arrow
    ///   presses a button.
    /// * **A press and its release both outside the dialog**, of any mouse
    ///   button, reject it and close it at the release; a press outside
    ///   released inside, or the other way, does nothing; nothing under the
    ///   scrim gets the click (K942, K189).
    /// * **At close**, by every way of closing, the focus is back on the
    ///   control that had it before the dialog opened: the control that
    ///   opened it, or the field the focus stood in where the application
    ///   opened it (K234, K944).
    /// * **A link in the content** (K989, K990): a link button
    ///   ([`LinkWidget`](crate::LinkWidget), Kirigami's `UrlButton`) is a Tab
    ///   stop in the content's place of the Tab order (after the footer's
    ///   buttons and the title's close button), and Return, the keypad's
    ///   Enter and Space on it open the link, as a click does; the dialog is
    ///   neither accepted nor closed, and the focus is back on the link when
    ///   the dialog opens again. A link inside a text is no Tab stop and no
    ///   key reaches it; a click activates it, and what that does is the
    ///   application's (Kirigami calls the text's own handler with the URL,
    ///   not the system's URL handler); the focus is then on the accepting
    ///   button, where Return and Enter do nothing.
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
    /// The size a [`ScaleFade`](DialogEntranceStyle::ScaleFade) entrance
    /// starts from, as a part of the dialog's full size, above zero; it grows
    /// from there to 1 about the dialog's middle. `None` where no source
    /// states it: the entrance fades alone.
    pub entrance_scale: Option<f32>,
    /// The entrance's duration and curve; `None` where no source states it.
    pub entrance_transition: Option<Transition>,
    /// The duration and curve of the entrance's fade, its opacity from 0 to
    /// 1, where it runs apart from the growth or the move
    /// [`entrance_transition`](Self::entrance_transition) times; both begin
    /// together. `None` where no source states it: the fade runs along
    /// `entrance_transition`, held at 1 where that passes it.
    pub entrance_fade_transition: Option<Transition>,
    /// How the dialog leaves: its entrance run backwards over this
    /// transition; `None` where no source states it (it is gone at once).
    pub exit_transition: Option<Transition>,
    /// How the scrim behind the dialog comes
    /// ([`ColorRoles::scrim`](crate::ColorRoles::scrim)), from nothing to
    /// whole, begun with the entrance; `None` where no source states it: with
    /// the panel's opacity
    /// ([`entrance_fade_transition`](Self::entrance_fade_transition), else
    /// [`entrance_transition`](Self::entrance_transition)). It goes over
    /// [`exit_transition`](Self::exit_transition) either way.
    pub scrim_transition: Option<Transition>,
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
    /// `panel.padding` is the content's alone, that of a dialog with a header
    /// and a footer, each of its sides applied: its lower side and the
    /// footer's upper one both stand between the content and the buttons. In
    /// a dialog without one of the two areas the content ends the dialog
    /// there ([`content_padding`](Self::content_padding)). Where either is
    /// `None`, one `panel.padding` goes round the whole dialog. Whether it
    /// counts from the panel's outer edge or from its line's inner edge:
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
    /// The line between the content and the header or the footer, as wide as
    /// the dialog, drawn where and while
    /// [`area_line_placement`](Self::area_line_placement) says; `None` where
    /// no source states it.
    pub area_line: Option<Stroke>,
    /// Which lines [`area_line`](Self::area_line) stands for, read only where
    /// that is stated; `None` where no source states it: a connector then
    /// draws both, under the header and above the footer, while the content
    /// scrolls, as [`DialogAreaLinePlacement::HeaderAndFooter`] does.
    pub area_line_placement: Option<DialogAreaLinePlacement>,
    /// How far above the footer's [`area_line`](Self::area_line) its colour
    /// runs out into nothing, in logical pixels: a shade over the content, as
    /// wide as the line, from the line's own colour at the line to none this
    /// far above it, drawn whenever that line is. Read only where `area_line`
    /// is stated; `None` where no source states it: the line alone.
    pub area_line_shade: Option<f32>,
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
    /// How the buttons that stand in one row share its width; `None` where no
    /// source states it (the toolkit's own sharing).
    pub button_row_shares: Option<DialogButtonShares>,
    /// The most buttons that stand side by side, at least one: more stand in
    /// a column, each as wide as the row, the accepting button uppermost, the
    /// rejecting one lowest and the others between them in the application's
    /// order; `None` where no source states it (no count makes a column,
    /// [`button_row_stacks`](Self::button_row_stacks) alone says).
    pub button_row_max: Option<u32>,
    /// The space between two buttons of such a column, in logical pixels,
    /// one the row's width made too; `None` where no source states it
    /// ([`button_gap`](Self::button_gap)).
    pub button_stack_gap: Option<f32>,
    /// The space before the button of the cancel role in such a column of
    /// three or more, in logical pixels, in place of
    /// [`button_stack_gap`](Self::button_stack_gap); `None` where no source
    /// states it (that gap there too).
    pub button_stack_cancel_gap: Option<f32>,
    /// Where the title, the body text and the icon stand along the dialog;
    /// `None` where no source states it (the toolkit's own).
    pub text_align: Option<DialogTextAlign>,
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
    /// The row that holds the buttons, the whole footer: its `fill`, drawn
    /// over the [`panel`](Self::panel)'s within the panel's line and
    /// corners. Its padding is [`footer_padding`](Self::footer_padding) and
    /// the line above it [`area_line`](Self::area_line), not this part's.
    /// Where it states no fill, the panel's shows.
    pub button_row: PartStyle,
    /// A button of the button row where it differs from a button elsewhere:
    /// each property it states replaces
    /// [`ButtonWidget::body`](crate::ButtonWidget::body)'s in every state,
    /// every other one stays the button's.
    pub button: PartStyle,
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
            entrance_scale: None,
            entrance_transition: None,
            entrance_fade_transition: None,
            exit_transition: None,
            scrim_transition: None,
            window_margin: None,
            width_from_content: None,
            placement: None,
            button_icons: None,
            header_padding: None,
            footer_padding: None,
            header_footer_from_outer_edge: None,
            area_line: None,
            area_line_placement: None,
            area_line_shade: None,
            close_button: None,
            title_placement: None,
            title_close_gap: None,
            button_row_stacks: None,
            button_row_shares: None,
            button_row_max: None,
            button_stack_gap: None,
            button_stack_cancel_gap: None,
            text_align: None,
            interaction: None,
            panel,
            title,
            body,
            icon,
            button_row: PartStyle::default(),
            button: PartStyle::default(),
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

    /// The stated sides of `panel.padding`, top, right, bottom and left, as
    /// they go round the content of a dialog with or without a `header` and a
    /// `footer`, in logical pixels from the panel's line.
    ///
    /// Where [`header_padding`](Self::header_padding) and
    /// [`footer_padding`](Self::footer_padding) are both stated, they are the
    /// content's own; in a dialog without a header the upper one is at least
    /// the header's upper side, and without a footer the lower one at least
    /// the footer's lower side, as the content then ends the dialog there.
    /// Where either is `None`, they are the whole dialog's, whatever areas it
    /// has.
    #[must_use]
    pub fn content_padding(&self, header: bool, footer: bool) -> [Option<f32>; 4] {
        let Edges {
            top,
            right,
            bottom,
            left,
        } = self.panel.padding;
        let stated = |side, value| self.panel.stated.contains(side).then_some(value);
        let (above, below) = match (self.header_padding, self.footer_padding) {
            (Some(head), Some(foot)) => (
                (!header).then_some(head.top),
                (!footer).then_some(foot.bottom),
            ),
            _ => (None, None),
        };
        let least = |own: f32, end: Option<f32>| end.map_or(own, |end| own.max(end));
        [
            stated(PartStated::PADDING_TOP, least(top, above)),
            stated(PartStated::PADDING_RIGHT, right),
            stated(PartStated::PADDING_BOTTOM, least(bottom, below)),
            stated(PartStated::PADDING_LEFT, left),
        ]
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
