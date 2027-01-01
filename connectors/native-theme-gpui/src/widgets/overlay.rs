//! Dialogs, sheets and toasts drawn by the theme (0.8.3 spec, the gpui
//! part, G12): [`open_dialog`], [`open_sheet`] and [`show_toast`] over a
//! host [`apply`](crate::apply) registers with every `gpui_base::Root`
//! opened after it, and gpui-component's own overlays with the same title,
//! body and buttons where there is none.

mod button_row;
mod button_shares;
pub(super) mod centred;
mod sheet;
mod toast;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AlignItems, Anchor, AnyElement, App, Context, Decorations, Display, Edges, Empty, Entity,
    FlexDirection, FocusHandle, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, Length,
    MouseButton, ParentElement, Pixels, Rems, Render, RenderOnce, ScrollHandle, SharedString, Size,
    StatefulInteractiveElement as _, Style, Styled as _, Subscription, Window, WindowControlArea,
    div, point, prelude::FluentBuilder as _, px, relative, rems,
};
use gpui_base::{GlobalState, LayoutDirection, LogicalStyledExt as _, Positioner};
use gpui_component::button::{Button as UpstreamButton, ButtonVariants as _};
use gpui_component::dialog::{
    ANIMATION_DURATION, Dialog as UpstreamDialog, DialogAction, DialogClose, DialogFooter,
};
use gpui_component::{ActiveTheme as _, TITLE_BAR_HEIGHT, WindowExt as _, window_paddings};
use native_theme::icons::IconRole;
use native_theme::{
    ButtonQuery, ButtonVariant, DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder,
    DialogButtonRole, DialogDefaultButton, DialogEntranceStyle, DialogPlacement, DialogTextAlign,
    DialogTitlePlacement, DialogWidget, OverlayDialogPlacement, PartStated, PartStyle,
    ResolvedTheme,
};

use button_row::{Gaps, Narrow};
use button_shares::Stand;
use centred::{Centred, Centring};

use super::button::{BUTTON_ICON_SIZE, GROUP, bands_inside, icon_button_height, roomless};
use super::frame::{Fade, Ground, Motion, round_half_toward_zero};
use super::lengths::plus;
use super::named_icon::{ByName, Named, icon_size, named_icon, on_a_button};
use super::{
    Button, ButtonIcon, ButtonLook, LabelFont, PartFrame, ThemeSource, keys, scroll_area, shadows,
};
use crate::{Mapped, Unmapped};

pub use sheet::{Sheet, close_sheet, open_sheet};
pub use toast::{Toast, show_toast};

/// What a button of a [`Dialog`] does: whether the dialog closes after it.
type Decide = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// What closing does.
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// The layer our first dialog takes. gpui-base draws the dialog of layer `n`
/// at `(n + 1) × 1000 + 10`, and lays a popup rendered inside it at that
/// layer's base and `POPUP_PRIORITY`, above it and under the dialog of the
/// next layer (gpui-base `popup.rs`, `dialog_layer_base`, `layer_priority`;
/// `dialog.rs`, `RenderOnce for Dialog`); gpui-component gives its own
/// dialogs the layers from 0 up (`dialog/dialog.rs`, `stacked_layer`) with
/// its notifications over every layer (`root.rs`, `TOP_PRIORITY`), and
/// neither tells how many are open; so ours begin above any number an
/// application opens, and a dialog keeps its layer while it is open.
const FIRST_LAYER: usize = 40;

/// gpui-component's dialog width where the theme states none
/// (`dialog/dialog.rs`, `impl Default for DialogProps`).
const UPSTREAM_WIDTH: f32 = 448.0;

/// gpui-component's padding of a dialog's and a sheet's side the theme
/// leaves unstated (`dialog/dialog.rs`, `RenderOnce for Dialog`).
const UPSTREAM_PADDING: f32 = 16.0;

/// The least space between a dialog's title, body and buttons where the
/// theme states one padding round them all: gpui-component's
/// `paddings.top.max(px(8.))` (`dialog/dialog.rs`, `RenderOnce for
/// Dialog`).
const LEAST_GAP: f32 = 8.0;

/// How much lower gpui-component places each dialog over another one
/// (`dialog/dialog.rs`, `RenderOnce for Dialog`, `layer_offset`).
const STACK_OFFSET: f32 = 16.0;

/// One of a [`Dialog`]'s buttons.
#[derive(Clone)]
pub struct DialogButton {
    label: SharedString,
    decide: Decide,
    icon: Option<&'static str>,
}

impl DialogButton {
    /// A button reading `label`, which closes its dialog.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            decide: Rc::new(|_, _| true),
            icon: None,
        }
    }

    /// What it does when pressed; the dialog closes where `f` returns
    /// `true`, and stays open where it returns `false`.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.decide = Rc::new(f);
        self
    }

    /// The icon of the freedesktop name `name` (`document-save`) it shows
    /// in a row by roles ([`Dialog::role_buttons`]) where the theme states
    /// `dialog.button_icons`: there the application names each button's
    /// icon, as one role holds buttons of different icons (OK and Save
    /// accept). The two-button form ([`Dialog::buttons`]) shows `dialog-ok`
    /// and `dialog-cancel` (kde-more.md K67).
    #[must_use]
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }
}

/// Where a [`Dialog`]'s buttons by roles stand ([`Dialog::role_buttons`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RoleRow {
    /// The buttons' indices in the application's order, from the row's
    /// leading end to its trailing end in the reading direction.
    pub(super) order: Vec<usize>,
    /// `dialog.button_align`.
    pub(super) align: Option<DialogButtonAlign>,
    /// The default button's index, where there is one.
    pub(super) default: Option<usize>,
    /// The index of the button that Escape and the close button press: the
    /// first rejecting one in the application's order, where there is one.
    pub(super) reject: Option<usize>,
}

/// The roles of the two-button form's buttons ([`Dialog::buttons`]).
const PAIR: [DialogButtonRole; 2] = [DialogButtonRole::Accept, DialogButtonRole::Reject];

impl RoleRow {
    /// The row of buttons of `roles`, in the application's order, as
    /// `dialog` places them: by `DialogWidget::button_places`, the
    /// application's order where it places none (kde-more.md K375, K376).
    /// The default button is what `dialog.default_button` names: none, or the
    /// first of the application's buttons of its role (K374, K377); where
    /// unstated, the first accepting button in the row's order. The
    /// two-button form's is the one of [`PAIR`]'s.
    pub(super) fn of(dialog: &DialogWidget, roles: &[DialogButtonRole]) -> Self {
        let order = dialog
            .button_places(roles)
            .map_or_else(|| (0..roles.len()).collect(), |places| places.main);
        let first = |wanted: DialogButtonRole| roles.iter().position(|role| *role == wanted);
        let default = match dialog.default_button {
            Some(DialogDefaultButton::Role(role)) => first(role),
            None => order
                .iter()
                .copied()
                .find(|&at| roles.get(at) == Some(&DialogButtonRole::Accept)),
            // `None`, and a variant this crate does not know: no button is
            // drawn apart.
            Some(_) => None,
        };
        Self {
            order,
            align: dialog.button_align,
            default,
            reject: first(DialogButtonRole::Reject),
        }
    }
}

/// What [`open_dialog`]'s closure is given and returns: a title, a body (its
/// text and its children), an accepting and a rejecting button.
///
/// The theme draws it from `dialog.*` and `colors.scrim`, its buttons' row
/// on `dialog.button_row`'s fill where that is stated, at the panel's foot.
/// Escape and the
/// close button reject it, as its rejecting button does. Its keys and its
/// scrim are `dialog.interaction`'s:
///
/// * `KirigamiDialog` (kde-breeze's; K377, K234, K189): Enter presses no
///   button, the focused one's neither; Enter and Space open a focused
///   link, a Tab stop, the dialog neither accepting nor closing
///   (kde-more.md K989); the focus stays on the dialog as it
///   opens the first time; when the same dialog opens again it goes back
///   where it was as the dialog closed, the accepting button for a footer
///   button (kde-more.md K939; [`open_dialog`] says which dialog opens
///   again); Tab goes
///   through the buttons, the close button, then the body; the pointer
///   pressed and released outside the panel, by the left, the right or the
///   middle button, rejects it
///   (K942).
/// * `QDialog` (K234, K585, K932): Enter presses the button or follows the
///   link that has the focus where the theme states `button.interaction`,
///   and where what has the focus takes no Enter it presses the default
///   button, where there is one; Control with Enter presses the default
///   button from any field.
/// * Neither, and the press outside under `QDialog`: as gpui-component's
///   dialog, a left press outside the panel rejects it and Enter goes to the
///   focused control first, the dialog's `Confirm` where that takes none
///   (gpui-base `dialog.rs`, `init`, `confirm_unclaimed_enter`).
#[derive(Default)]
pub struct Dialog {
    title: Option<SharedString>,
    text: Option<AnyElement>,
    body: Vec<AnyElement>,
    accept: Option<DialogButton>,
    reject: Option<DialogButton>,
    roles: Vec<(DialogButtonRole, DialogButton)>,
    on_close: Option<Act>,
    close_label: Option<SharedString>,
    width: Option<Pixels>,
    fixed: bool,
    as_text: bool,
}

impl Dialog {
    /// The text of its title row, its accessible name too.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The text its body begins with, its children under it: a string, or
    /// an element that shows one, an icon beside it. It stands where the
    /// theme places the title and the text (`dialog.text_align`), each of
    /// its lines in the middle where they stand there, so it holds no
    /// control; the children stand at the leading edge.
    #[must_use]
    pub fn text(mut self, text: impl IntoElement) -> Self {
        self.text = Some(text.into_any_element());
        self
    }

    /// Its two buttons, placed as `dialog.button_order` says: `accept` and
    /// `reject`. The default one, drawn apart and pressed by Return and
    /// Enter where the dialog's keys press one, is what
    /// `dialog.default_button` names, as in
    /// [`role_buttons`](Self::role_buttons): none (kde-breeze, K377), or the
    /// one of its role; where unstated, `accept`.
    #[must_use]
    pub fn buttons(mut self, accept: DialogButton, reject: DialogButton) -> Self {
        self.accept = Some(accept);
        self.reject = Some(reject);
        self
    }

    /// Its button row by roles, in place of [`buttons`](Self::buttons): each
    /// button with what it does, in the application's order. The theme
    /// places them by `DialogWidget::button_places` (the application's order
    /// where it places none), at the footer's end `dialog.button_align`
    /// names (the trailing end where unstated), `dialog.button_gap` apart,
    /// mirrored right to left (kde-more.md K375, K376). The default button,
    /// drawn apart and pressed by Return and Enter where the dialog's keys
    /// press one, is what `dialog.default_button` names: none (kde-breeze,
    /// K377), or the first of the buttons of its role in the application's
    /// order (K374); where unstated, the first accepting button in the row's
    /// order. Escape and the close button press the first rejecting button in
    /// the application's order, where there is one. Each button tells its own
    /// press ([`DialogButton::on_click`]).
    #[must_use]
    pub fn role_buttons(
        mut self,
        buttons: impl IntoIterator<Item = (DialogButtonRole, DialogButton)>,
    ) -> Self {
        self.roles = buttons.into_iter().collect();
        self
    }

    /// What is done after the user closed it, by whatever way; not after
    /// [`close_dialog`].
    #[must_use]
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// What a screen reader calls its close button, in the application's
    /// language; "Close" where not given. gpui-component's dialog, shown
    /// where ours cannot be, names its own.
    #[must_use]
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// The panel's width, in place of the theme's or the content's.
    #[must_use]
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Whether Escape, a close button and the pointer outside the panel
    /// close it; they do by default.
    #[must_use]
    pub fn closable(mut self, closable: bool) -> Self {
        self.fixed = !closable;
        self
    }

    /// Whether the dialog has a text under its title, which alone decides
    /// where the title stands under `dialog.text_align` `StartWithBody`: with
    /// one at the leading edge, without in the middle. By default it has one
    /// where [`text`](Self::text) gave it alone: a child may be any element
    /// and does not say what it is, so it is no text unless told so here. The
    /// check box that keeps the dialog from being shown again counts as one.
    /// Under `StartWithContent` they stand at the leading edge with such a
    /// text or check box and with any child, which counts as a control of the
    /// application's, and where [`text`](Self::text) is as many lines high as
    /// the theme says.
    #[must_use]
    pub fn has_body_text(mut self, has: bool) -> Self {
        self.as_text = has;
        self
    }

    /// The same dialog as gpui-component's `dialog`, where ours cannot be
    /// drawn.
    fn upstream(self, dialog: UpstreamDialog) -> UpstreamDialog {
        let (accept, reject) = (self.accept, self.reject);
        let decide = |button: &Option<DialogButton>| button.as_ref().map(|b| b.decide.clone());
        let (mut on_accept, mut on_reject) = (decide(&accept), decide(&reject));
        let roles = self.roles;
        if !roles.is_empty() {
            let first = |wanted: DialogButtonRole| {
                roles
                    .iter()
                    .find(|(role, _)| *role == wanted)
                    .map(|(_, b)| b.decide.clone())
            };
            on_accept = first(DialogButtonRole::Accept);
            on_reject = first(DialogButtonRole::Reject);
        }
        // A row by roles in the application's order: no theme places it.
        let row = (!roles.is_empty()).then(|| {
            DialogFooter::new().children(roles.into_iter().enumerate().map(|(at, (_, b))| {
                let decide = b.decide;
                UpstreamButton::new(("native-dialog-button", at))
                    .label(b.label)
                    .on_click(move |_, window, cx| {
                        if decide(window, cx) {
                            window.close_dialog(cx);
                        }
                    })
            }))
        });
        let footer = row.or_else(|| {
            (accept.is_some() || reject.is_some()).then(|| {
                DialogFooter::new()
                    .children(reject.map(|b| {
                        DialogClose::new().trigger(move |close| {
                            close
                                .label(b.label)
                                .debug_selector(|| "native-dialog-reject".into())
                        })
                    }))
                    .children(accept.map(|b| {
                        DialogAction::new().child(
                            UpstreamButton::new("native-dialog-accept")
                                .debug_selector(|| "native-dialog-accept".into())
                                .primary()
                                .label(b.label),
                        )
                    }))
            })
        });
        let closable = !self.fixed;
        dialog
            .when_some(self.title, |dialog, title| dialog.title(title))
            .when_some(self.width, |dialog, width| dialog.w(width))
            .close_button(closable)
            .overlay_closable(closable)
            .keyboard(closable)
            .on_ok(move |_, window, cx| on_accept.as_ref().is_some_and(|f| f(window, cx)))
            .on_cancel(move |_, window, cx| on_reject.as_ref().is_none_or(|f| f(window, cx)))
            .when_some(self.on_close, |dialog, f| {
                dialog.on_close(move |_, window, cx| f(window, cx))
            })
            .children(self.text)
            .children(self.body)
            .when_some(footer, |dialog, footer| dialog.footer(footer))
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

/// How a dialog moves as it opens and, backwards, as it closes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// It does not.
    Still,
    /// It fades in its place.
    Fade,
    /// It fades and rises by this many pixels, `None` by the toolkit's short
    /// distance.
    Rise(Option<f32>),
    /// It fades and grows from this part of its size about its middle.
    Grow(f32),
    /// It fades and comes down from the window's top edge, gpui-component's
    /// own entrance (`dialog/entrance.rs`, `DialogEntrance::SlideDown`).
    Down,
}

/// What a [`Dialog`] is drawn with, from `DialogWidget`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DialogLook {
    /// `dialog.area_line`'s colour and width, where and while
    /// `area_line_placement` says.
    pub area_line: Option<(Hsla, f32)>,
    /// `dialog.area_line_placement`; `None` as `HeaderAndFooter`: under the
    /// title's row and above the buttons' while the body scrolls. That of
    /// `FooterAlways` has a row of its own above the buttons' padding.
    pub area_line_placement: Option<DialogAreaLinePlacement>,
    /// `dialog.area_line_shade`: how far above the line over the buttons its
    /// colour runs out.
    pub area_line_shade: Option<f32>,
    /// `dialog.button_gap`.
    pub button_gap: f32,
    /// How the buttons stand without room beside one another
    /// (`dialog.button_row_stacks`, `dialog.button_row_shares`), and how
    /// those of a row with an action of the application's own do.
    narrow: Narrow,
    narrow_with_action: Narrow,
    /// `dialog.button_row_max`: more buttons stand in a column.
    most: Option<u32>,
    /// `dialog.button_stack_gap`, `dialog.button_gap` where unstated.
    stack_gap: f32,
    /// `dialog.button_stack_cancel_gap`; `None` for `stack_gap` there too.
    cancel_gap: Option<f32>,
    /// `dialog.text_align`; `None` for the leading edge, as
    /// gpui-component's.
    text_align: Option<DialogTextAlign>,
    /// `dialog.title_close_gap`, the room between the title's end and the
    /// close button's box; `None` for no more than the two boxes', as gpui
    /// lays them.
    title_close_gap: Option<f32>,
    /// Whether the accepting button comes before the rejecting one, as
    /// `dialog.button_order` says.
    pub accept_first: bool,
    /// Whether the buttons carry icons, `dialog.button_icons`.
    pub button_icons: bool,
    /// Whether a closable dialog has a close button, `dialog.close_button`,
    /// which it has where unstated, as gpui-component's.
    pub close_button: bool,
    /// `dialog.window_margin`; `None` for gpui-component's.
    pub window_margin: Option<f32>,
    /// `dialog.width_from_content`.
    pub width_from_content: bool,
    /// Whether it stands in the middle of the window, `dialog.placement`;
    /// else a tenth of the window down, as gpui-component's.
    pub centred: bool,
    /// How a centred panel is put on whole pixels: Kirigami's overlay rule
    /// where the theme states `layout.overlay_dialog_placement`
    /// `RoundedHalfUp` (K412), else half the spare room as gpui lays it.
    centring: Centring,
    /// How the title beside the close button is put on whole pixels:
    /// Kirigami's rule where the theme states `dialog.title_placement`
    /// `RoundedHalfUp` (K269 (4)), else half the spare room as gpui lays it.
    title_centring: Centring,
    panel: PartStyle,
    /// `dialog.button_row`'s fill under the whole buttons' row, rounded as
    /// the panel's lower corners inside its line, where stated.
    button_row: Option<Ground>,
    /// The panel's own sides, unstated ones gpui-component's 16 px.
    padding: Edges<f32>,
    /// The body's in a dialog with neither title's row nor buttons; each end
    /// of it stands where that end's row is missing.
    alone: Edges<f32>,
    /// How deep the panel's line lies inside its edge, on each side.
    bands: Edges<f32>,
    /// `dialog.header_padding` and `dialog.footer_padding`, where both are
    /// stated, inside the panel's line: where they count from the panel's
    /// outer edge (`dialog.header_footer_from_outer_edge`), less the line
    /// on the sides they share with the panel.
    rows: Option<(Edges<f32>, Edges<f32>)>,
    way: Way,
    /// `dialog.entrance_transition`; the outer `None` where unstated, for
    /// gpui-component's time.
    enter: Option<Option<Motion>>,
    /// `dialog.entrance_fade_transition`, by which the opacity comes; the
    /// outer `None` where unstated, for the entrance's own.
    fade: Option<Option<Motion>>,
    /// `dialog.scrim_transition`, by which the scrim comes; the outer `None`
    /// where unstated, for the panel's opacity's.
    scrim: Option<Option<Motion>>,
    /// `dialog.exit_transition`; `None`, at once.
    leave: Option<Motion>,
    title: LabelFont,
    title_colour: Option<Hsla>,
    body: LabelFont,
    body_colour: Option<Hsla>,
}

/// `v` as a length, or `Unmapped(home)` where it is not a finite,
/// non-negative number.
fn length(v: f32, home: &'static str) -> Mapped<f32> {
    super::finite((v.is_finite() && v >= 0.0).then_some(v), home)
}

/// `edges`, each side a length ([`length`]).
fn lengths(edges: native_theme::Edges, home: &'static str) -> Mapped<Edges<f32>> {
    Ok(Edges {
        top: length(edges.top, home)?,
        right: length(edges.right, home)?,
        bottom: length(edges.bottom, home)?,
        left: length(edges.left, home)?,
    })
}

/// `padding`, a dialog's header's (`header`) or footer's counted from the
/// panel's outer edge, as from inside the panel's line, whose `bands` it
/// holds on the three sides it shares with the panel (kde-more.md K255);
/// `Unmapped(home)` where a side is narrower than the line.
fn within_line(
    padding: Edges<f32>,
    bands: Edges<f32>,
    header: bool,
    home: &'static str,
) -> Mapped<Edges<f32>> {
    let less = |side: f32, band: f32| length(side - band, home);
    Ok(Edges {
        top: if header {
            less(padding.top, bands.top)?
        } else {
            padding.top
        },
        right: less(padding.right, bands.right)?,
        bottom: if header {
            padding.bottom
        } else {
            less(padding.bottom, bands.bottom)?
        },
        left: less(padding.left, bands.left)?,
    })
}

/// A panel's stated padding at `home`, each unstated side gpui-component's
/// 16 px.
fn padding_sides(
    [top, right, bottom, left]: [Option<f32>; 4],
    home: &'static str,
) -> Mapped<Edges<f32>> {
    let side = |v: Option<f32>| length(v.unwrap_or(UPSTREAM_PADDING), home);
    Ok(Edges {
        top: side(top)?,
        right: side(right)?,
        bottom: side(bottom)?,
        left: side(left)?,
    })
}

/// How deep `part`'s line lies inside its edge.
fn line_bands(part: &PartStyle, home: &'static str) -> Edges<f32> {
    let [top, right, bottom, left] = bands_inside(part, home).map(Option::unwrap_or_default);
    Edges {
        top,
        right,
        bottom,
        left,
    }
}

/// The paddings of `dialog`'s content between a title's row and buttons and
/// of its content with neither (`DialogWidget::content_padding`), and how
/// deep the panel's line lies inside its edge.
fn panel_sides(dialog: &DialogWidget) -> Mapped<[Edges<f32>; 3]> {
    const HOME: &str = "dialog.panel.padding";
    Ok([
        padding_sides(dialog.content_padding(true, true), HOME)?,
        padding_sides(dialog.content_padding(false, false), HOME)?,
        line_bands(&dialog.panel, HOME),
    ])
}

impl DialogLook {
    /// The look of a dialog of the 0.8.0 theme `r`.
    ///
    /// # Errors
    ///
    /// [`Unmapped`], naming the home, where the title's or the body's text
    /// leaves its family, size, weight or slant unstated, where the panel
    /// states what a [`PartFrame`] cannot draw, where a length is not a
    /// finite, non-negative number, and where the theme states an entrance
    /// or a place this version does not know. [`open_dialog`] opens
    /// gpui-component's dialog then. A transition whose parameters draw no
    /// curve is none of them: the dialog then comes or goes at once
    /// ([`transitions_unmapped`](super::transitions_unmapped)).
    pub fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let d = &r.dialog;
        PartFrame::new(&d.panel, "dialog.panel")?;
        PartFrame::new(&d.button, "dialog.button")?;
        let [padding, alone, bands] = panel_sides(d)?;
        let rows = match (d.header_padding, d.footer_padding) {
            (Some(header), Some(footer)) => {
                let header = lengths(header, "dialog.header_padding")?;
                let footer = lengths(footer, "dialog.footer_padding")?;
                Some(if d.header_footer_from_outer_edge == Some(true) {
                    (
                        within_line(header, bands, true, "dialog.header_padding")?,
                        within_line(footer, bands, false, "dialog.footer_padding")?,
                    )
                } else {
                    (header, footer)
                })
            }
            _ => None,
        };
        let way = match d.entrance {
            None => Way::Down,
            Some(DialogEntranceStyle::None) => Way::Still,
            Some(DialogEntranceStyle::Fade) => Way::Fade,
            Some(DialogEntranceStyle::ScaleFade) => match d.entrance_scale {
                // With no scale to start from stated, it is its fade.
                None => Way::Fade,
                Some(from) if from.is_finite() && from > 0.0 => Way::Grow(from),
                Some(_) => return Err(Unmapped("dialog.entrance_scale")),
            },
            Some(DialogEntranceStyle::FadeRise) => Way::Rise(
                d.entrance_distance
                    .map(|v| length(v, "dialog.entrance_distance"))
                    .transpose()?,
            ),
            Some(_) => return Err(Unmapped("dialog.entrance")),
        };
        let enter = d.entrance_transition.map(|t| Motion::drawn(Some(t)));
        let fade = d
            .entrance_fade_transition
            .filter(|_| way != Way::Still)
            .map(|t| Motion::drawn(Some(t)));
        let scrim = d.scrim_transition.map(|t| Motion::drawn(Some(t)));
        let leave = Motion::drawn(d.exit_transition);
        let centred = match d.placement {
            None => false,
            Some(DialogPlacement::Centered) => true,
            Some(_) => return Err(Unmapped("dialog.placement")),
        };
        let area_line = match &d.area_line {
            Some(line) => {
                let mut part = PartStyle::default();
                part.stroke = line.clone();
                part.stated |= PartStated::STROKE;
                let sides = super::stroke_sides_of(&part, "dialog.area_line")?;
                sides.into_iter().flatten().next()
            }
            None => None,
        };
        let lines = r.typography.line_height_multiplier;
        Ok(Self {
            area_line,
            area_line_placement: match d.area_line_placement {
                Some(
                    DialogAreaLinePlacement::HeaderAndFooter
                    | DialogAreaLinePlacement::FooterOverMore
                    | DialogAreaLinePlacement::FooterAlways,
                )
                | None => d.area_line_placement,
                Some(_) => return Err(Unmapped("dialog.area_line_placement")),
            },
            area_line_shade: d
                .area_line_shade
                .map(|high| length(high, "dialog.area_line_shade"))
                .transpose()?,
            button_gap: length(d.button_gap, "dialog.button_gap")?,
            narrow: Narrow::of(d, false),
            narrow_with_action: Narrow::of(d, true),
            most: d.button_row_max,
            stack_gap: length(
                d.button_stack_gap.unwrap_or(d.button_gap),
                "dialog.button_stack_gap",
            )?,
            cancel_gap: d
                .button_stack_cancel_gap
                .map(|gap| length(gap, "dialog.button_stack_cancel_gap"))
                .transpose()?,
            text_align: match d.text_align {
                Some(
                    DialogTextAlign::Start
                    | DialogTextAlign::Center
                    | DialogTextAlign::StartWithBody
                    | DialogTextAlign::StartWithContent { .. },
                )
                | None => d.text_align,
                Some(_) => return Err(Unmapped("dialog.text_align")),
            },
            title_close_gap: d
                .title_close_gap
                .map(|gap| length(gap, "dialog.title_close_gap"))
                .transpose()?,
            accept_first: d.button_order == Some(DialogButtonOrder::PrimaryLeft),
            button_icons: d.button_icons == Some(true),
            close_button: d.close_button != Some(false),
            window_margin: d
                .window_margin
                .map(|v| length(v, "dialog.window_margin"))
                .transpose()?,
            width_from_content: d.width_from_content == Some(true),
            centred,
            centring: match r.layout.overlay_dialog_placement {
                Some(OverlayDialogPlacement::RoundedHalfUp) => Centring::Overlay {
                    line: [bands.left, bands.top],
                },
                None => Centring::Half,
                Some(_) => return Err(Unmapped("layout.overlay_dialog_placement")),
            },
            title_centring: match d.title_placement {
                Some(DialogTitlePlacement::RoundedHalfUp) => Centring::Device {
                    own: crate::stated_line(&d.title),
                    room: None,
                },
                None => Centring::Half,
                Some(_) => return Err(Unmapped("dialog.title_placement")),
            },
            panel: d.panel.clone(),
            button_row: button_row::ground(
                &d.button_row,
                &d.panel,
                [bands.top, bands.right, bands.bottom, bands.left],
            )?,
            padding,
            alone,
            bands,
            rows,
            way,
            enter,
            fade,
            scrim,
            leave,
            title: LabelFont::of(&d.title, lines, "dialog.title")?,
            title_colour: crate::text_color_of(&d.title),
            body: LabelFont::of(&d.body, lines, "dialog.body")?,
            body_colour: crate::text_color_of(&d.body),
        })
    }

    /// The paddings of the title's row, the body and the buttons' row of a
    /// dialog that has a title's row (`header`) and buttons (`footer`).
    /// Where the theme states both rows' own, the panel's is the body's
    /// alone, its lower side above the buttons' upper one (`DialogWidget`,
    /// `header_padding`), and where a row is missing the body ends the
    /// dialog there (`content_padding`); else the panel's goes round the
    /// whole dialog, and the rows lie as far apart as gpui-component lays
    /// them.
    fn paddings(&self, header: bool, footer: bool) -> [Edges<Pixels>; 3] {
        let p = self.padding;
        let sides = |top: f32, bottom: f32| Edges { top, bottom, ..p };
        let rows = match self.rows {
            Some((first, last)) => {
                let above = if header { p.top } else { self.alone.top };
                let below = if footer { p.bottom } else { self.alone.bottom };
                [first, sides(above, below), last]
            }
            None => [
                sides(p.top, 0.0),
                sides(
                    if header { LEAST_GAP } else { p.top },
                    if footer { 0.0 } else { p.bottom },
                ),
                sides(p.top.max(LEAST_GAP), p.bottom),
            ],
        };
        rows.map(|e| e.map(|v| px(*v)))
    }

    /// What lies on the line over the buttons, on the content's side: the
    /// line's colour running out into nothing `area_line_shade` above it.
    fn shade(&self) -> Option<gpui::Div> {
        let (colour, _) = self.area_line?;
        let high = self.area_line_shade?;
        Some(
            div()
                .debug_selector(|| "native-dialog-footer-shade".into())
                .absolute()
                .bottom(gpui::relative(1.0))
                .left_0()
                .w_full()
                .h(px(high))
                .bg(gpui::linear_gradient(
                    180.,
                    gpui::linear_color_stop(colour.opacity(0.), 0.),
                    gpui::linear_color_stop(colour, 1.),
                )),
        )
    }

    /// The transition of the dialog's visibility, opening or leaving.
    fn transition(&self, leaving: bool) -> gpui_base::Transition {
        if self.way == Way::Still {
            return Motion::policy(None);
        }
        match (leaving, self.enter) {
            (true, _) => Motion::policy(self.leave),
            (false, Some(enter)) => Motion::policy(enter),
            // gpui-component's own time and curve (`dialog/dialog.rs`,
            // `Dialog::motion_transition`).
            (false, None) => gpui_base::Transition::new(*ANIMATION_DURATION).ease(
                gpui_component::animation::cubic_bezier(1.0 / 3.0, 0.72, 2.0 / 3.0, 1.0),
            ),
        }
    }
}

/// What builds a dialog anew for every frame.
type Build = Rc<dyn Fn(Dialog, &mut Window, &mut App) -> Dialog>;

/// A dialog of ours that is open, or leaving.
#[derive(Clone)]
struct OpenDialog {
    id: u64,
    layer: usize,
    build: Build,
    focus: FocusHandle,
    /// What had the focus before it opened.
    before: Option<FocusHandle>,
    /// The overlay of ours that held `before`.
    opener: Option<u64>,
    leaving: bool,
    /// Whether the focus has gone to its first control ([`enter`]).
    entered: Rc<Cell<bool>>,
    /// Its `open_dialog` closure's type, which names the dialog.
    which: std::any::TypeId,
    /// Where the focus was as the same dialog, by its `open_dialog`
    /// closure's type, last closed in this window, where it opened there
    /// before.
    again: Option<Kept>,
    body: ScrollHandle,
    /// Whether a press outside the panel is held.
    pressed: Rc<Cell<bool>>,
    /// Whether a drop-down or a menu was open as the press came down, which
    /// the press closes then, and not the dialog.
    popup: Rc<Cell<bool>>,
}

/// The overlays of ours in one window: a plugin of its `gpui_base::Root`.
pub(crate) struct OverlayHost {
    dialogs: Vec<OpenDialog>,
    sheet: Option<sheet::OpenSheet>,
    toasts: toast::Toasts,
    next: u64,
    /// What the focus goes back to as soon as [`give_back`] has run.
    owed: Option<FocusHandle>,
    /// The dialogs that opened in this window, by their closures' types, and
    /// where the focus was as each last closed.
    opened: Vec<(std::any::TypeId, Kept)>,
    _focus_lost: Subscription,
}

impl OverlayHost {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            dialogs: Vec::new(),
            sheet: None,
            toasts: toast::Toasts::new(cx),
            next: 0,
            owed: None,
            opened: Vec::new(),
            _focus_lost: cx.on_focus_lost(window, Self::keep_focus),
        }
    }

    /// A number no overlay of this window had.
    fn number(&mut self) -> u64 {
        self.next = self.next.wrapping_add(1);
        self.next
    }

    /// What an overlay opened now gives the focus back to, and the overlay
    /// of ours that holds it: what has the focus, else what a dialog that is
    /// leaving or an overlay just gone would have given it to.
    fn asker(&self, window: &Window, cx: &App) -> (Option<FocusHandle>, Option<u64>) {
        if let Some(focused) = window.focused(cx) {
            let dialogs = self.dialogs.iter().rev().map(|d| (d.id, &d.focus));
            let sheet = self.sheet.iter().map(sheet::OpenSheet::held);
            let holder = dialogs
                .chain(sheet)
                .find(|(_, holds)| holds.contains(&focused, window))
                .map(|(id, _)| id);
            return (Some(focused), holder);
        }
        match self.dialogs.iter().rev().find(|d| d.leaving) {
            Some(leaving) => (leaving.before.clone(), leaving.opener),
            None => (self.owed.clone(), None),
        }
    }

    /// Takes the dialog `id` off and gives what the focus goes back to.
    fn remove(&mut self, id: u64) -> Option<FocusHandle> {
        let at = self.dialogs.iter().position(|d| d.id == id)?;
        let gone = self.dialogs.remove(at);
        self.hand_on(id, &gone.before, gone.opener);
        gone.before
    }

    /// Takes the sheet off.
    fn close_sheet(&mut self) -> Option<sheet::OpenSheet> {
        let gone = self.sheet.take()?;
        let (id, before, opener) = gone.gave();
        self.hand_on(id, before, opener);
        Some(gone)
    }

    /// The overlay `id` is gone, and would have given the focus to `before`
    /// in the overlay `opener`: a dialog or a sheet opened from it, and open
    /// still, gives it there in its place.
    fn hand_on(&mut self, id: u64, before: &Option<FocusHandle>, opener: Option<u64>) {
        for dialog in self.dialogs.iter_mut().filter(|d| d.opener == Some(id)) {
            dialog.before.clone_from(before);
            dialog.opener = opener;
        }
        if let Some(sheet) = &mut self.sheet {
            sheet.handed_on(id, before, opener);
        }
    }

    /// The focus of the topmost overlay of ours that is open.
    fn top(&self) -> Option<&FocusHandle> {
        let dialog = self.dialogs.iter().rev().find(|d| !d.leaving);
        dialog
            .map(|d| &d.focus)
            .or_else(|| self.sheet.as_ref().map(|sheet| sheet.held().1))
    }

    /// Keeps the focus in the topmost overlay where what had it is drawn no
    /// more, as gpui-component's `Root` does for its own, so Escape and Tab
    /// still reach it: on the nearest ancestor of that which is drawn, where
    /// the overlay holds it, else on the overlay itself, as for a toast's
    /// button. While a dialog is leaving, that gives the focus back itself
    /// ([`give_back`]); an ancestor beside the overlay is another's to keep,
    /// as a dialog's of gpui-component's.
    fn keep_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(top) = self.top().cloned() else {
            return;
        };
        let target = match window.focus_lost_restore_target(cx) {
            Some(near) if top.contains(&near, window) => near,
            Some(near) if near != self.toasts.focus && !near.contains(&top, window) => return,
            _ if self.dialogs.iter().any(|d| d.leaving) => return,
            _ => top.clone(),
        };
        target.focus(window, cx);
        // A listener after this one may have moved it, and gpui draws no
        // frame for a focus moved here.
        window.defer(cx, move |window, cx| {
            if !top.contains_focused(window, cx) {
                target.focus(window, cx);
            }
            window.refresh();
        });
    }
}

impl gpui_base::RootPlugin for OverlayHost {
    fn has_open_layers(&self, _: &App) -> bool {
        !self.dialogs.is_empty() || self.sheet.is_some() || !self.toasts.is_empty()
    }
}

impl Render for OverlayHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = cx.entity();
        let toasts = toast::drawn(self, window, cx);
        div()
            .children(
                self.sheet
                    .is_some()
                    .then(|| sheet::SheetLayer { host: host.clone() }),
            )
            .children(self.dialogs.iter().map(|d| DialogLayer {
                host: host.clone(),
                id: d.id,
            }))
            .children(toasts)
    }
}

/// The window's host, where its `Root` was opened after the first
/// [`apply`](crate::apply).
fn host(window: &Window, cx: &App) -> Option<Entity<OverlayHost>> {
    window
        .root::<gpui_base::Root>()
        .flatten()?
        .read(cx)
        .plugin::<OverlayHost>()
}

/// Whether a dialog or a sheet is open in `window`, ours or
/// gpui-component's: what lies under it takes no keys of its own.
pub(crate) fn modal_shown(window: &mut Window, cx: &mut App) -> bool {
    use gpui_component::WindowExt as _;

    let ours = host(window, cx).is_some_and(|host| {
        let host = host.read(cx);
        host.dialogs.iter().any(|d| !d.leaving) || host.sheet.is_some()
    });
    ours || (upstream_takes(window)
        && (window.has_active_dialog(cx) || window.has_active_sheet(cx)))
}

/// The focus of the topmost dialog or sheet open in `window`, ours or
/// gpui-component's (its focus trap), which holds what lies in it.
pub(crate) fn modal_holder(window: &Window, cx: &App) -> Option<FocusHandle> {
    let ours = host(window, cx).and_then(|host| host.read(cx).top().cloned());
    ours.or_else(|| {
        upstream_takes(window)
            .then(|| gpui_base::active_focus_trap(window, cx))
            .flatten()
    })
}

/// Whether the window has a `Root` for gpui-component's own overlays, which
/// panic without one (`root.rs`, `WindowState::update`).
fn upstream_takes(window: &Window) -> bool {
    window.root::<gpui_base::Root>().flatten().is_some()
}

/// Whether [`open_dialog`], [`open_sheet`] and [`show_toast`] draw their
/// own overlays in `window`, where a theme is installed: its
/// `gpui_base::Root` (`gpui_component::Root`) was opened after the first
/// [`apply`](crate::apply). In a window opened before, they open
/// gpui-component's, and in one without a `Root` nothing.
#[must_use]
pub fn has_overlay_host(window: &Window, cx: &App) -> bool {
    host(window, cx).is_some()
}

/// Whose overlay [`open_dialog`], [`open_sheet`] and [`show_toast`] showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "an overlay is not shown in a window without a `Root`"]
pub enum Shown {
    /// The theme's own.
    Ours,
    /// gpui-component's, with the same title, body and buttons.
    Component,
    /// None: the window has no `gpui_base::Root` to show one in.
    Nowhere,
}

/// Gives the focus back to `before` once what had it is gone, unless
/// something took it meanwhile; where `before` is gone too, to the topmost
/// overlay still open.
fn give_back(
    host: &Entity<OverlayHost>,
    before: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    host.update(cx, |host, _| host.owed = before);
    let host = host.clone();
    window.defer(cx, move |window, cx| {
        let (owed, top, toasts) = host.update(cx, |host, _| {
            let toasts = host.toasts.focus.clone();
            (host.owed.take(), host.top().cloned(), toasts)
        });
        // A dialog of gpui-component's that holds what asked takes the focus
        // on itself as ours goes, and a press between two toasts, which
        // closes ours, gives it to them, who go by themselves.
        // What else holds it the application focused itself.
        let trap = gpui_base::active_focus_trap(window, cx);
        let by_itself = |focused: &FocusHandle| {
            *focused == toasts
                || owed.as_ref().is_some_and(|owed| {
                    focused != owed
                        && trap.as_ref() == Some(focused)
                        && focused.contains(owed, window)
                })
        };
        if window
            .focused(cx)
            .is_some_and(|focused| !by_itself(&focused))
        {
            return;
        }
        let drawn = owed.as_ref().filter(|f| f.is_rendered(window)).cloned();
        if let Some(target) = drawn.or(top).or(owed) {
            target.focus(window, cx);
        }
    });
}

/// How high the strip at the window's top is that the application's own
/// title bar takes, gpui-component's `TitleBar`; none where the system draws
/// the bar. macOS and Windows do not tell, so it is kept free there. As
/// under gpui-component's overlays the strip closes nothing, and on Windows,
/// the one platform of gpui's to act on `WindowControlArea::Drag`, it moves
/// the window.
fn own_bar(window: &Window) -> Pixels {
    let own = cfg!(any(target_os = "macos", target_os = "windows"))
        || matches!(window.window_decorations(), Decorations::Client { .. });
    if own { TITLE_BAR_HEIGHT } else { px(0.0) }
}

/// Whose rules a dialog of ours keeps: `dialog.interaction`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DialogRules {
    /// None stated: gpui-component's dialog's, the focus on the first Tab
    /// stop, Enter its `Confirm` where no control takes it, a press on the
    /// backdrop closing it (gpui-component `root.rs`, `schedule_initial_focus`;
    /// gpui-base `dialog.rs`).
    Kit,
    /// `QDialog` (kde-more.md K234, K584 to K586, K932, K933): the first
    /// focus on the first control or the default button, Control with
    /// Enter pressing that button from any field; a press outside, not
    /// measured, as gpui-base's.
    QDialog,
    /// `KirigamiDialog`, kde-breeze's (K377, K234, K189): the first focus on
    /// the dialog itself, Enter pressing no button, Tab from the footer's
    /// buttons to the close button and then the body, the close at a release
    /// outside of the left, the right or the middle button (K942); Control
    /// with Enter, not measured, as
    /// gpui-base's (none).
    Kirigami,
}

impl DialogRules {
    fn of(cx: &App) -> Self {
        use native_theme::DialogInteraction;
        match ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| r.dialog.interaction) {
            Some(DialogInteraction::QDialog) => Self::QDialog,
            Some(DialogInteraction::KirigamiDialog) => Self::Kirigami,
            _ => Self::Kit,
        }
    }
}

/// Where the focus was in a dialog as it last closed, which Kirigami's rules
/// give it back to when the same dialog opens again (kde-more.md K939).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    /// On the dialog itself, on none of its controls: the dialog's own
    /// handle had it, or the dialog has not closed yet.
    Dialog,
    /// On a footer button: the accepting one is given it.
    Accept,
    /// On the Tab stop at this place in the dialog's Tab order, counted from
    /// 0: the title's close button or a control of the content.
    Stop(usize),
}

/// Where the focus is in `dialog` as it closes ([`Kept`]): on a footer
/// button, on a Tab stop, else on the dialog itself. It may move the focus
/// within the dialog, which gives it up after.
fn kept_of(dialog: &FocusHandle, window: &mut Window, cx: &mut App) -> Kept {
    let Some(focused) = window
        .focused(cx)
        .filter(|focused| focused != dialog && dialog.contains(focused, window))
    else {
        return Kept::Dialog;
    };
    if keys::within(FOOTER, window) && keys::on_button(window) {
        return Kept::Accept;
    }
    dialog.focus(window, cx);
    let mut passed = Vec::new();
    while let Some(stop) = step_within(dialog, window, cx) {
        if stop == focused {
            return Kept::Stop(passed.len());
        }
        if passed.contains(&stop) {
            break;
        }
        passed.push(stop);
    }
    Kept::Dialog
}

/// Takes the focus from the dialog's own handle `dialog`, where it still is
/// as the first frame is drawn, to the first control of the Tab order, and
/// to the default button ([`keys::ACCEPT`]) where that control is a push
/// button, as a `QDialog` does (kde-more.md K234, K932); with no control but the title's
/// close button it stays on the dialog. Under Kirigami's rules it stays on
/// the dialog the first time it opens (K377), and when it opens `again`
/// goes where the focus was as it last closed (K939): to the Tab stop at the
/// same place in the Tab order, the title's close button or a control of
/// the content, to the accepting button where that was a footer button, and
/// stays on the dialog where the dialog itself had it, or where the dialog
/// has no such Tab stop now. Where the theme states neither
/// ([`DialogRules::Kit`]), to the first Tab stop, the close button too, as
/// gpui-component's dialog does.
fn enter(dialog: &FocusHandle, again: Option<Kept>, window: &mut Window, cx: &mut App) {
    if !dialog.is_focused(window) {
        return;
    }
    let rules = DialogRules::of(cx);
    if rules == DialogRules::Kirigami {
        match again {
            None | Some(Kept::Dialog) => {}
            Some(Kept::Accept) => {
                let first = step_within(dialog, window, cx);
                let mut found = first.is_some();
                while found && !keys::within(keys::ACCEPT, window) {
                    let next = step_within(dialog, window, cx);
                    found = next.is_some_and(|next| Some(next) != first);
                }
                if !found {
                    dialog.focus(window, cx);
                }
            }
            Some(Kept::Stop(at)) => {
                let mut passed = Vec::new();
                for _ in 0..=at {
                    match step_within(dialog, window, cx) {
                        Some(stop) if !passed.contains(&stop) => passed.push(stop),
                        _ => {
                            dialog.focus(window, cx);
                            break;
                        }
                    }
                }
            }
        }
        window.refresh();
        return;
    }
    let qt = rules == DialogRules::QDialog;
    let first =
        step_within(dialog, window, cx).filter(|_| !qt || !keys::within(keys::CLOSE, window));
    let Some(first) = first else {
        dialog.focus(window, cx);
        return;
    };
    if qt && keys::on_button(window) {
        while !keys::within(keys::ACCEPT, window) {
            let next = step_within(dialog, window, cx);
            if next.is_none_or(|next| next == first) {
                first.focus(window, cx);
                break;
            }
        }
    }
    window.refresh();
}

/// The key context of a dialog's row of buttons.
const FOOTER: &str = "NativeDialogFooter";

/// An arrow key on a focused push button of `dialog`; whether it moved the
/// focus. Under `QDialog` (K959) the arrows go along the Tab order, round
/// within the dialog, on any push button: Right and Down to the next, Left
/// and Up to the one before, Left and Right swapped from right to left.
/// Under Kirigami's rules (K958) Left and Right among the footer's buttons
/// go to the button on that side on the screen, stopping at the row's end;
/// Up and Down, and every arrow elsewhere, do nothing.
fn arrow_step(
    rules: DialogRules,
    event: &KeyDownEvent,
    dialog: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if event.keystroke.modifiers.modified() || !keys::on_button(window) {
        return false;
    }
    let rtl = LayoutDirection::global(cx).is_rtl();
    let forward = match (event.keystroke.key.as_str(), rtl) {
        ("right", false) | ("left", true) => true,
        ("left", false) | ("right", true) => false,
        ("down", _) if rules == DialogRules::QDialog => true,
        ("up", _) if rules == DialogRules::QDialog => false,
        _ => return false,
    };
    match rules {
        DialogRules::QDialog => {
            if forward {
                step_within(dialog, window, cx);
            } else {
                step_back_within(dialog, window, cx);
            }
            true
        }
        DialogRules::Kirigami => {
            if !keys::within(FOOTER, window) {
                return false;
            }
            let Some(from) = window.focused(cx) else {
                return false;
            };
            if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
            if !keys::within(FOOTER, window) || !keys::on_button(window) {
                from.focus(window, cx);
            }
            true
        }
        DialogRules::Kit => false,
    }
}

/// Moves the focus to the Tab stop before in `dialog`, as Shift+Tab does,
/// and gives it; `None` where the dialog has none.
fn step_back_within(
    dialog: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<FocusHandle> {
    let mut passed = Vec::new();
    loop {
        window.focus_prev(cx);
        let focused = window.focused(cx)?;
        if focused != *dialog && dialog.contains(&focused, window) {
            return Some(focused);
        }
        if passed.contains(&focused) {
            return None;
        }
        passed.push(focused);
    }
}

/// Moves the focus to the next Tab stop in `dialog`, as Tab does, and gives
/// it; `None` where the dialog has none.
pub(super) fn step_within(
    dialog: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<FocusHandle> {
    let mut passed = Vec::new();
    loop {
        window.focus_next(cx);
        let focused = window.focused(cx)?;
        if focused != *dialog && dialog.contains(&focused, window) {
            return Some(focused);
        }
        if passed.contains(&focused) {
            return None;
        }
        passed.push(focused);
    }
}

/// Opens a dialog over the window: `f` is given an empty [`Dialog`] and
/// returns it filled, anew for every frame.
///
/// The installed theme draws it (`dialog.*`, [`DialogLook`]). Where the
/// window has no host ([`has_overlay_host`]), no theme is installed, or the
/// theme states what cannot be drawn, gpui-component's own dialog opens with
/// the same title, body and buttons; for that, `gpui_component::init` must
/// have run before the window was opened, as for every overlay of
/// gpui-component. The dialog takes the focus and keeps it within, and gives
/// it back when it is gone. The focus starts on the first control, the
/// body's before the dialog's buttons, or, where the theme states
/// `dialog.interaction` `QDialog`, on the default button, the accepting one
/// where there is none, where that control is a push button; where it states `KirigamiDialog`, on the dialog
/// itself the first time it opens, and when it opens again where the focus
/// was as it last closed: the Tab stop at the same place in the Tab order,
/// the title's close button or a control of the content, the accepting
/// button where that was a footer button, else the dialog itself
/// (kde-more.md K939). A dialog opens again where a closure of the same type, one
/// written at the same place in the code, opened one in the window before:
/// two dialogs built by one closure, as by one that branches on a value,
/// count as one dialog, and two closures written apart count as two, though
/// they build the same dialog.
/// A control the application focuses as it opens keeps it. The dialog stands over every dialog of gpui-component's in the
/// window, one opened after it too, so from a dialog of ours open another of
/// ours. The answer tells whose dialog opened, if any did.
pub fn open_dialog(
    window: &mut Window,
    cx: &mut App,
    f: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
) -> Shown {
    let which = type_of(&f);
    let build: Build = Rc::new(f);
    let drawn = ThemeSource::of(cx).is_some_and(|t| t.look(DialogLook::of).is_some());
    let Some(host) = host(window, cx).filter(|_| drawn) else {
        return open_upstream(build, window, cx);
    };
    let (before, opener) = host.read(cx).asker(window, cx);
    let focus = cx.focus_handle();
    host.update(cx, |host, cx| {
        let id = host.number();
        let over = host
            .dialogs
            .iter()
            .map(|d| d.layer.saturating_add(1))
            .max()
            .unwrap_or(FIRST_LAYER);
        let again = host
            .opened
            .iter()
            .find(|(opened, _)| *opened == which)
            .map(|(_, kept)| *kept);
        if again.is_none() {
            host.opened.push((which, Kept::Dialog));
        }
        host.dialogs.push(OpenDialog {
            id,
            layer: over,
            build,
            focus: focus.clone(),
            before,
            opener,
            leaving: false,
            entered: Rc::default(),
            which,
            again,
            body: ScrollHandle::new(),
            pressed: Rc::default(),
            popup: Rc::default(),
        });
        cx.notify();
    });
    focus.focus(window, cx);
    Shown::Ours
}

/// The type of `value`: an `open_dialog` closure's names the dialog it
/// builds, the same each time its call opens it.
fn type_of<T: 'static>(_: &T) -> std::any::TypeId {
    std::any::TypeId::of::<T>()
}

/// `build`'s dialog as gpui-component's.
fn open_upstream(build: Build, window: &mut Window, cx: &mut App) -> Shown {
    if !upstream_takes(window) {
        return Shown::Nowhere;
    }
    window.open_dialog(cx, move |dialog, window, cx| {
        build(Dialog::default(), window, cx).upstream(dialog)
    });
    Shown::Component
}

/// Closes the topmost open dialog of [`open_dialog`]'s, which leaves as the
/// theme states (`dialog.exit_transition`); where none of ours is open,
/// gpui-component's topmost.
pub fn close_dialog(window: &mut Window, cx: &mut App) {
    let ours = host(window, cx).and_then(|host| {
        let open = host.read(cx).dialogs.iter().rev().find(|d| !d.leaving)?.id;
        Some((host, open))
    });
    match ours {
        Some((host, id)) => {
            leave(&host, id, window, cx);
        }
        None if upstream_takes(window) => window.close_dialog(cx),
        None => {}
    }
}

/// Makes the dialog `id` leave: it gives up the focus now, and the window
/// under it is free again once it is gone (K189). Under Kirigami's rules
/// where the focus was in it is kept for its next opening (K939, [`Kept`]).
/// `false` where it is gone or leaving already.
fn leave(host: &Entity<OverlayHost>, id: u64, window: &mut Window, cx: &mut App) -> bool {
    let open = host
        .read(cx)
        .dialogs
        .iter()
        .find(|d| d.id == id && !d.leaving)
        .map(|d| (d.focus.clone(), d.which));
    let Some((focus, which)) = open else {
        return false;
    };
    let held = focus.contains_focused(window, cx);
    let kept =
        (held && DialogRules::of(cx) == DialogRules::Kirigami).then(|| kept_of(&focus, window, cx));
    host.update(cx, |host, cx| {
        if let Some(dialog) = host.dialogs.iter_mut().find(|d| d.id == id) {
            dialog.leaving = true;
        }
        let opened = host.opened.iter_mut().find(|(opened, _)| *opened == which);
        if let (Some((_, last)), Some(kept)) = (opened, kept) {
            *last = kept;
        }
        cx.notify();
    });
    if held {
        window.blur(cx);
    }
    true
}

/// What a screen reader calls an overlay's close button where the
/// application gives no name.
const CLOSE: &str = "Close";

/// The side of gpui-component's close button of a dialog and a sheet, a
/// small ghost button with an icon alone (`dialog/dialog.rs`, `sheet.rs`;
/// `button/button.rs`, `RenderOnce for Button`: `size_6`), and its icon's
/// (`icon.rs`, `RenderOnce for Icon`: `size_3p5`).
const KIT_CLOSE: [Rems; 2] = [rems(1.5), rems(0.875)];

/// The close button of an overlay, called `label`: a flat tool button with
/// `window-close-symbolic`, and `window-close` while the pointer is on it
/// (K136, K191), each by its name; where the
/// icon set has neither, the theme's `IconRole::WindowClose`, and
/// gpui-component's glyph where it has none of that either. A `dialog`'s is
/// a Tab stop, though a toolbar's button is none under the theme, and its
/// box is a toolbar's button's, its margin round it, as Kirigami lays it
/// (kde-more.md K255: 34 x 34 under kde-breeze, K149); another's is its
/// frame alone, where the overlay states its place. Where the theme states
/// no room for a toolbar's button ([`roomless`]) its side and its icon's are
/// gpui-component's, `kit`.
fn close_button(
    id: &'static str,
    label: Option<SharedString>,
    dialog: bool,
    kit: [Rems; 2],
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let kit = ThemeSource::of(cx)
        .filter(|ThemeSource::Next(r)| roomless(r))
        .map(|_| kit.map(|size| size.to_pixels(window.rem_size())));
    let size = kit.map_or_else(|| icon_size(true, window, cx), |[_, icon]| icon);
    let own = on_a_button(ButtonQuery::default(), true, cx);
    let mut named = |name| named_icon(Named::File(ByName(name)), size, own, window, cx);
    let icon = match (named("window-close-symbolic"), named("window-close")) {
        (Some(rest), Some(over)) => Some(swapped(rest, over, size)),
        (one, other) => one
            .or(other)
            .or_else(|| named_icon(Named::Role(IconRole::WindowClose), size, own, window, cx)),
    };
    let icon = match icon {
        Some(icon) => ButtonIcon::from(icon),
        None => ButtonIcon::from(gpui_component::IconName::Close),
    };
    let button = Button::new(id).toolbar().off_bar();
    let button = if dialog { button } else { button.bare() };
    let button = match kit {
        Some([side, icon]) => button.square(side).icon_sized(icon),
        None => button,
    };
    div()
        .flex_none()
        .child(
            button
                .takes_focus(dialog)
                .icon(icon)
                .accessibility_label(label.unwrap_or(CLOSE.into()))
                .on_click(move |_, window, cx| act(window, cx)),
        )
        .into_any_element()
}

/// The logical height the theme states for [`close_button`]'s box with its
/// margin, the sum of its parts ([`icon_button_height`]); `None` where it
/// states none, or the button is gpui-component's own.
fn close_height(window: &Window, cx: &App) -> Option<f32> {
    let size = f32::from(icon_size(true, window, cx));
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    ButtonLook::of(r, ButtonQuery::default(), true).ok()?;
    if roomless(r) {
        return None;
    }
    icon_button_height(r, true, false, size)
}

/// `rest`, and `over` in its place while the button holding them is hovered
/// or pressed.
fn swapped(rest: AnyElement, over: AnyElement, size: Pixels) -> AnyElement {
    let layer = |id: &'static str| div().id(id).absolute().top_0().left_0();
    div()
        .relative()
        .size(size)
        .child(
            layer("rest")
                .group_hover(GROUP, |s| s.opacity(0.0))
                .group_active(GROUP, |s| s.opacity(0.0))
                .child(rest),
        )
        .child(
            layer("over")
                .opacity(0.0)
                .group_hover(GROUP, |s| s.opacity(1.0))
                .group_active(GROUP, |s| s.opacity(1.0))
                .child(over),
        )
        .into_any_element()
}

/// One dialog, drawn outside its host's own render, so the application's
/// closure may open and close overlays.
struct DialogLayer {
    host: Entity<OverlayHost>,
    id: u64,
}

into_element!(DialogLayer);

impl RenderOnce for DialogLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.drawn(window, cx) {
            Some(drawn) => drawn,
            None => Empty.into_any_element(),
        }
    }
}

impl DialogLayer {
    fn drawn(self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let id = self.id;
        let host = self.host.read(cx);
        let depth = host.dialogs.iter().position(|d| d.id == id)?;
        let open = host.dialogs.get(depth)?.clone();
        let topmost = host
            .dialogs
            .iter()
            .rev()
            .find(|d| !d.leaving)
            .is_some_and(|top| top.id == id);
        let Some(look) = ThemeSource::of(cx).and_then(|t| t.look(DialogLook::of)) else {
            // The theme changed to one that cannot draw it, or is gone:
            // gpui-component's dialog takes its place.
            let before = self.host.update(cx, |host, _| host.remove(id));
            if !open.leaving {
                window.defer(cx, move |window, cx| {
                    if let Some(before) = before {
                        before.focus(window, cx);
                    }
                    // The window has a `Root`, as it has a host.
                    let _: Shown = open_upstream(open.build, window, cx);
                });
            }
            return None;
        };
        let key = gpui::ElementId::from(("native-dialog", id));
        // How far it has come on its way, and how much of it is drawn: that
        // comes by a motion of its own where one is stated, the scrim as the
        // panel's opacity or by its own, and all go by the same. Turned round
        // on their ways in, they end apart. Each is kept whatever the theme
        // states, which may change while it is open.
        let transition = look.transition(open.leaving);
        let fade = match look.fade {
            Some(fade) if !open.leaving => Motion::policy(fade),
            _ => transition.clone(),
        };
        let dim = match look.scrim {
            Some(scrim) if !open.leaving => Motion::policy(scrim),
            _ => fade.clone(),
        };
        let share = Fade::kept(key.clone(), open.leaving, transition, window, cx);
        let drawn = Fade::kept((key.clone(), "fade"), open.leaving, fade, window, cx);
        let dimmed = Fade::kept((key.clone(), "scrim"), open.leaving, dim, window, cx);
        if share.or(drawn).or(dimmed).is_none() {
            let before = self.host.update(cx, |host, _| host.remove(id));
            give_back(&self.host, before, window, cx);
            return None;
        }
        let share = share.unwrap_or_default();
        let come = share.clamp(0.0, 1.0);
        let opacity = drawn.unwrap_or_default().clamp(0.0, 1.0);
        let dimmed = dimmed.unwrap_or_default().clamp(0.0, 1.0);
        if !open.entered.replace(true) {
            // Its Tab stops are known once this frame is drawn.
            let (focus, again) = (open.focus.clone(), open.again);
            window.defer(cx, move |window, cx| enter(&focus, again, window, cx));
        }

        let dialog = (open.build)(Dialog::default(), window, cx);
        let closable = !dialog.fixed;
        let title = dialog.title.clone();
        let roles: Vec<DialogButtonRole> = dialog.roles.iter().map(|(role, _)| *role).collect();
        // Without a theme of the model's, the application's order and no
        // default button.
        let row = (!roles.is_empty()).then(|| {
            ThemeSource::of(cx)
                .and_then(|t| t.look(|r| Ok(RoleRow::of(&r.dialog, &roles))))
                .unwrap_or_else(|| RoleRow {
                    order: (0..roles.len()).collect(),
                    reject: roles.iter().position(|r| *r == DialogButtonRole::Reject),
                    ..RoleRow::default()
                })
        });
        let role_acts: Vec<Act> = dialog
            .roles
            .iter()
            .map(|(_, button)| self.act(Some(button), &dialog.on_close))
            .collect();
        // The two buttons' default, by its place in `PAIR`; the accepting one
        // without a theme of the model's.
        let default = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(RoleRow::of(&r.dialog, &PAIR).default)))
            .unwrap_or(Some(0));
        let (entered, rejecting) = match &row {
            Some(row) => {
                let at = |index: Option<usize>| {
                    index
                        .and_then(|at| dialog.roles.get(at))
                        .map(|(_, button)| button)
                };
                (at(row.default), at(row.reject))
            }
            None => {
                let entered = match default {
                    Some(0) => dialog.accept.as_ref(),
                    Some(_) => dialog.reject.as_ref(),
                    None => None,
                };
                (entered, dialog.reject.as_ref())
            }
        };
        let enters = entered.is_some();
        let enter = self.act(entered, &dialog.on_close);
        let accept = self.act(dialog.accept.as_ref(), &dialog.on_close);
        let reject = self.act(rejecting, &dialog.on_close);

        let edge = window_paddings(window);
        let view = within(window.viewport_size(), &edge);
        let margin = match look.window_margin {
            Some(margin) => px(margin),
            None => cx.theme().spacing_tokens().lg,
        };
        let lower = if look.centred {
            0.0
        } else {
            depth as f32 * STACK_OFFSET
        };
        let room = |v: f32| px((v - 2.0 * f32::from(margin)).max(0.0));
        let most = gpui::size(
            room(view.width.into()),
            room(f32::from(view.height) - lower),
        );
        let rise = match look.way {
            Way::Rise(distance) => {
                let short = cx.theme().motion_tokens().distance_short;
                let distance =
                    distance.unwrap_or_else(|| short.to_pixels(window.rem_size()).into());
                px(distance * (1.0 - come))
            }
            _ => px(0.0),
        };
        // By the share as the curve gives it: a spring grows past its end.
        let size = match look.way {
            Way::Grow(from) => Some((1.0 + (from - 1.0) * (1.0 - share)).max(0.0)),
            _ => None,
        }
        .filter(|size| *size != 1.0);

        let rules = DialogRules::of(cx);
        let panel = Panel {
            key: key.clone(),
            look: &look,
            dialog,
            accept,
            reject: reject.clone(),
            default,
            row: row.map(|row| (row, role_acts)),
            body: &open.body,
            most,
            size,
            rules,
            opacity,
        }
        .drawn(window, cx)?;
        keys::claim(cx);
        let panel = div()
            .id(key)
            .debug_selector(move || format!("native-dialog-{depth}"))
            .when_some(
                match rules {
                    DialogRules::QDialog => Some(keys::DIALOG),
                    DialogRules::Kirigami => Some(keys::KIRIGAMI_DIALOG),
                    DialogRules::Kit => None,
                },
                |panel, context| panel.key_context(context),
            )
            .when(rules != DialogRules::Kit, |panel| {
                let within = open.focus.clone();
                panel.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if arrow_step(rules, event, &within, window, cx) {
                        cx.stop_propagation();
                    }
                })
            })
            .tab_group()
            .flex_none()
            .relative()
            .top(rise)
            // The pointer finds the panel at its full size from the start.
            .occlude()
            .opacity(opacity)
            .child(panel)
            // It takes no input while it leaves.
            .when(open.leaving, |panel| {
                panel.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude()
                        .on_any_mouse_down(|_, _, cx| cx.stop_propagation()),
                )
            });

        let scrim = div()
            .id("native-dialog-scrim")
            .size_full()
            .occlude()
            .bg(cx.theme().overlay.opacity(dimmed))
            .when(closable && topmost, |scrim| {
                // Kirigami's dialog closes on the release outside (K189), of
                // the right and the middle button as of the left (K942),
                // of a press that came down outside too (whether it must is
                // not measured; the earlier rule kept); elsewhere, `QDialog`'s
                // press outside not measured, the left press closes it, as
                // gpui-base's backdrop does (`dialog.rs`: it takes every
                // button's press and closes at the left one's).
                let down = open.pressed.clone();
                let pressed = open.pressed;
                let (before, popup) = (open.popup.clone(), open.popup);
                let (outside, at_press) = (reject.clone(), reject.clone());
                let kirigami = rules == DialogRules::Kirigami;
                let scrim = scrim
                    .capture_any_mouse_down(move |_, _, cx| {
                        before.set(GlobalState::is_in_deferred_context(cx));
                    })
                    .on_any_mouse_down(move |event, window, cx| {
                        let here = !popup.get();
                        let closing = matches!(
                            event.button,
                            MouseButton::Left | MouseButton::Right | MouseButton::Middle
                        );
                        if kirigami && closing {
                            down.set(here);
                        } else if here && event.button == MouseButton::Left {
                            at_press(window, cx);
                        }
                    });
                [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
                    .into_iter()
                    .fold(scrim, |scrim, button| {
                        let (up, elsewhere) = (pressed.clone(), pressed.clone());
                        let outside = outside.clone();
                        scrim
                            .on_mouse_up(button, move |_, window, cx| {
                                if up.replace(false) {
                                    outside(window, cx);
                                }
                            })
                            .on_mouse_up_out(button, move |_, _, _| elsewhere.set(false))
                    })
            })
            .children(bar_strip(window));

        // The acts close the dialog themselves, so base is told not to.
        let base = gpui_base::Dialog::new(cx)
            .layer(open.layer, topmost)
            .focus_handle(open.focus)
            .when_some(title, |base, title| base.accessibility_label(title))
            .top(edge.top)
            .left(edge.left)
            .w(view.width)
            .h(view.height)
            .close_on_backdrop_press(false)
            .on_cancel(move |_, window, cx| {
                if closable {
                    reject(window, cx);
                }
                false
            })
            .on_ok(move |_, window, cx| {
                if rules == DialogRules::Kirigami {
                    // Enter presses no button of Kirigami's dialog (K377).
                } else if enters {
                    enter(window, cx);
                } else {
                    // With no default button it is no key of the dialog's.
                    cx.propagate();
                }
                false
            })
            .backdrop(scrim);
        if look.centred {
            // The window's room, the panel at its start until placed.
            let room = Style {
                display: Display::Flex,
                align_items: Some(AlignItems::FlexStart),
                size: gpui::size(relative(1.0).into(), relative(1.0).into()),
                ..Style::default()
            };
            // Placed by its box at rest: its rise moves it from there.
            let panel = Centred::new(div().flex().flex_none().child(panel), room, true, true)
                .by(look.centring);
            return Some(base.popup(panel).into_any_element());
        }
        let down = f32::from(view.height) / 10.0 + lower;
        let down = match look.way {
            Way::Down => down * come,
            _ => down,
        };
        let middle = point(
            px(f32::from(edge.left) + f32::from(view.width) / 2.0),
            px(f32::from(edge.top) + down),
        );
        Some(
            base.items_start()
                .popup(
                    Positioner::corner(Anchor::TopCenter, middle)
                        .margin(margin)
                        .child(panel),
                )
                .into_any_element(),
        )
    }

    /// What `button`, or a way to close the dialog without one, does: the
    /// button's own handler decides whether the dialog closes.
    fn act(&self, button: Option<&DialogButton>, on_close: &Option<Act>) -> Act {
        let decide = button.map(|b| b.decide.clone());
        let (host, id, on_close) = (self.host.clone(), self.id, on_close.clone());
        Rc::new(move |window, cx| {
            let mut dialogs = host.read(cx).dialogs.iter();
            if !dialogs.any(|d| d.id == id && !d.leaving) {
                return;
            }
            let closes = decide.as_ref().is_none_or(|f| f(window, cx));
            if closes
                && leave(&host, id, window, cx)
                && let Some(on_close) = &on_close
            {
                on_close(window, cx);
            }
        })
    }
}

/// What lies over the application's own title bar ([`own_bar`]) in a scrim,
/// where the window has one.
fn bar_strip(window: &Window) -> Option<impl IntoElement + use<>> {
    let height = own_bar(window);
    (height > px(0.0)).then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(height)
            .occlude()
            .window_control_area(WindowControlArea::Drag)
    })
}

/// The window's room inside its `edge`, the shadow it draws itself.
pub(super) fn within(window: Size<Pixels>, edge: &Edges<Pixels>) -> Size<Pixels> {
    let inner = |v: Pixels, a: Pixels, b: Pixels| px(f32::from(v) - f32::from(a) - f32::from(b));
    gpui::size(
        inner(window.width, edge.left, edge.right),
        inner(window.height, edge.top, edge.bottom),
    )
}

/// A dialog's panel: its frame with the title's row, the body and the
/// buttons' row.
struct Panel<'a> {
    /// The id of the element it is put in.
    key: gpui::ElementId,
    look: &'a DialogLook,
    dialog: Dialog,
    accept: Act,
    reject: Act,
    /// The default one of the two buttons, by its place in [`PAIR`].
    default: Option<usize>,
    /// The row by roles where the application gave one, with each button's
    /// act in the application's order.
    row: Option<(RoleRow, Vec<Act>)>,
    body: &'a ScrollHandle,
    /// The room the window leaves it.
    most: Size<Pixels>,
    /// The part of its size it is painted at on its way, `None` at rest.
    size: Option<f32>,
    /// Whose keys it keeps, for its Tab order.
    rules: DialogRules,
    /// The opacity of the element round it.
    opacity: f32,
}

impl Panel<'_> {
    fn drawn(self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let look = self.look;
        let Dialog {
            title,
            text,
            body,
            accept,
            reject,
            roles,
            close_label,
            width,
            fixed,
            as_text,
            on_close: _,
        } = self.dialog;
        let closes = look.close_button && !fixed;
        let titled = title.is_some();
        // How many lines the text was laid out in by the frame before.
        let lines =
            window.use_keyed_state((self.key.clone(), "text-lines"), cx, |_, _| None::<u32>);
        let laid = *lines.read(cx);
        let long_text = |least: u32| laid.is_some_and(|laid| laid >= least);
        // Whether the title and the text stand in the middle.
        let middled = match look.text_align {
            Some(DialogTextAlign::Center) => true,
            Some(DialogTextAlign::StartWithBody) => text.is_none() && !as_text,
            Some(DialogTextAlign::StartWithContent { body_lines }) => {
                body.is_empty() && !as_text && (text.is_none() || !long_text(body_lines))
            }
            _ => false,
        };
        let told = match look.text_align {
            Some(DialogTextAlign::StartWithContent { .. }) => Some(lines),
            _ => None,
        };
        let header = titled || closes;
        let footer = accept.is_some() || reject.is_some() || !roles.is_empty();
        let [first, middle, last] = look.paddings(header, footer);
        // The title's row from the panel's outer top as stated, on the
        // device row that place falls on (K753: the close button's top 8 at
        // 1, 1.25 and 1.5), not one gpui puts its two paddings on apiece;
        // below 1, where K269 (3) lays the panel's line and fill on rows of
        // their own, as gpui lays the paddings.
        let scale = window.scale_factor();
        let first = if scale >= 1.0 {
            Edges {
                top: px(inner_padding(look.bands.top, f32::from(first.top), scale)),
                ..first
            }
        } else {
            first
        };
        let most = self.body.max_offset().y;
        let over_more = look.area_line_placement == Some(DialogAreaLinePlacement::FooterOverMore);
        let always = look.area_line_placement == Some(DialogAreaLinePlacement::FooterAlways);
        let drawn = if over_more {
            // Under half a device pixel below the edge is none.
            f32::from(plus(most, self.body.offset().y)) * scale >= 0.5
        } else {
            always || most > px(0.0)
        };
        let line = look
            .area_line
            .filter(|_| drawn)
            .map(|(colour, width)| (colour, px(width)));
        // The row of its own of a line that always stands.
        let last = match line {
            Some((_, width)) if always => Edges {
                top: plus(last.top, width),
                ..last
            },
            _ => last,
        };
        let line = |id: &'static str| {
            line.map(|(colour, width)| {
                div()
                    .debug_selector(move || id.into())
                    .absolute()
                    .left_0()
                    .w_full()
                    .h(width)
                    .bg(colour)
            })
        };

        let header = header.then(|| {
            let close = closes.then(|| {
                let (id, act) = ("native-dialog-close", self.reject.clone());
                div()
                    .flex_none()
                    .tab_group()
                    .tab_index(2)
                    .key_context(keys::CLOSE)
                    .child(close_button(
                        id,
                        close_label,
                        true,
                        KIT_CLOSE,
                        act,
                        window,
                        cx,
                    ))
            });
            // A title of several lines is as high as gpui lays it; one beside
            // the close button is centred in the button's stated box.
            let title_centring = match look.title_centring {
                Centring::Device { .. } if title.as_ref().is_some_and(|t| t.contains('\n')) => {
                    Centring::Device {
                        own: None,
                        room: None,
                    }
                }
                Centring::Device { own, .. } => Centring::Device {
                    own,
                    room: closes.then(|| close_height(window, cx)).flatten(),
                },
                way => way,
            };
            let title = look
                .title
                .text()
                .debug_selector(|| "native-dialog-title".into())
                .when_some(look.title_colour, |text, colour| text.text_color(colour))
                .min_w_0()
                .truncate()
                .when(middled, |text| text.text_center())
                .children(
                    title.map(|title| super::paragraph::paragraph(title, look.title.line_gap)),
                );
            // The title's own column, the row's height, as wide as the
            // room beside the close button, or as the title where it stands
            // in the middle: between two ends of one width, the one with the
            // close button never narrower than that.
            let column = Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: Some(AlignItems::Stretch),
                align_self: Some(AlignItems::Stretch),
                flex_grow: if middled { 0.0 } else { 1.0 },
                flex_shrink: 1.0,
                min_size: gpui::size(px(0.0).into(), Length::Auto),
                ..Style::default()
            };
            let close = if middled {
                let end = div().flex_1().flex_row_dir(cx).justify_flex_end();
                Some(end.children(close))
            } else {
                close
            };
            padded(div(), first)
                .relative()
                .flex_none()
                .flex()
                .flex_row_dir(cx)
                .items_center()
                .when_some(
                    look.title_close_gap.filter(|_| titled && closes),
                    |row, gap| row.gap(px(gap)),
                )
                .when(middled, |row| row.child(div().flex_1()))
                .child(Centred::new(title, column, false, true).by(title_centring))
                .children(close)
                .children(
                    line("native-dialog-header-line")
                        .filter(|_| !over_more && !always)
                        .map(|line| line.bottom_0()),
                )
        });
        // The text alone stands in the middle: gpui hands its alignment down,
        // to a control's label too.
        let text = text.map(|text| {
            div()
                .debug_selector(|| "native-dialog-text".into())
                .when(middled, |place| {
                    place.flex().flex_col().items_center().text_center()
                })
                .child(div().max_w_full().child(text))
                .when_some(told, |place, told| tells_its_lines(place, &look.body, told))
        });
        let content = look
            .body
            .text()
            .when_some(look.body_colour, |text, colour| text.text_color(colour))
            .debug_selector(|| "native-dialog-body".into())
            // The Tab order: the body, the buttons, the title's close button
            // (K234, K933; gpui-component's dialog's too, the close button
            // last); under Kirigami's rules the buttons, the close button,
            // then the body (K234).
            .tab_group()
            .when(self.rules == DialogRules::Kirigami, |body| {
                body.tab_index(3)
            })
            .flex()
            .flex_col()
            .flex_shrink(1.0)
            // A row with a fill of its own stands at the panel's foot, a
            // panel higher than its content too.
            .when(look.button_row.is_some(), |body| body.flex_grow(1.0))
            .min_h_0()
            .child(
                scroll_area(
                    "native-dialog-body",
                    self.body,
                    padded(div(), middle).children(text).children(body),
                )
                .on_panel(crate::fill_color(&look.panel))
                .min_h_0(),
            );
        let footer = footer.then(|| {
            let acts = roles
                .iter()
                .any(|(role, _)| *role == DialogButtonRole::Action);
            // The row's buttons by their numbers in the application's order.
            let placed: Vec<(usize, DialogButtonRole)> = match &self.row {
                Some((row, _)) => {
                    let of = |&at: &usize| Some((at, roles.get(at)?.0));
                    row.order.iter().filter_map(of).collect()
                }
                None => {
                    let [accepting, rejecting] = PAIR;
                    let accepting = accept.as_ref().map(|_| (0, accepting));
                    let rejecting = reject.as_ref().map(|_| (1, rejecting));
                    let (one, other) = if look.accept_first {
                        (accepting, rejecting)
                    } else {
                        (rejecting, accepting)
                    };
                    one.into_iter().chain(other).collect()
                }
            };
            let most = look.most.and_then(|most| usize::try_from(most).ok());
            let narrow = if most.is_some_and(|most| placed.len() > most) {
                Narrow::Even(Stand::Column)
            } else if acts {
                look.narrow_with_action
            } else {
                look.narrow
            };
            let shares = matches!(narrow, Narrow::Shares | Narrow::Even(_));
            let (buttons, align) = match self.row {
                Some((row, acts)) => {
                    let accepts = |at: &usize| {
                        let role = roles.get(*at).map(|(role, _)| *role);
                        role == Some(DialogButtonRole::Accept)
                    };
                    let entered = row.default;
                    let entered = entered.or_else(|| row.order.iter().copied().find(accepts));
                    let mut roles: Vec<Option<DialogButton>> =
                        roles.into_iter().map(|(_, b)| Some(b)).collect();
                    let buttons = row
                        .order
                        .iter()
                        .filter_map(|&at| {
                            let b = roles.get_mut(at)?.take()?;
                            let act = acts.get(at)?.clone();
                            let icon = b.icon.filter(|_| look.button_icons);
                            Some(row_button(
                                ("native-dialog-button", at),
                                b,
                                (entered == Some(at), row.default == Some(at), shares),
                                icon,
                                act,
                                window,
                                cx,
                            ))
                        })
                        .collect();
                    (buttons, row.align)
                }
                None => {
                    let accept = accept.map(|b| {
                        let icon = look.button_icons.then_some("dialog-ok");
                        row_button(
                            "native-dialog-accept",
                            b,
                            (self.default != Some(1), self.default == Some(0), shares),
                            icon,
                            self.accept,
                            window,
                            cx,
                        )
                    });
                    let reject = reject.map(|b| {
                        let icon = look.button_icons.then_some("dialog-cancel");
                        row_button(
                            "native-dialog-reject",
                            b,
                            (self.default == Some(1), self.default == Some(1), shares),
                            icon,
                            self.reject,
                            window,
                            cx,
                        )
                    });
                    let (one, other) = if look.accept_first {
                        (accept, reject)
                    } else {
                        (reject, accept)
                    };
                    (one.into_iter().chain(other).collect::<Vec<_>>(), None)
                }
            };
            let gaps = Gaps {
                beside: px(look.button_gap),
                above: px(look.stack_gap),
                cancel: Gaps::cancel_of(&placed).zip(look.cancel_gap.map(px)),
            };
            let column = button_row::column(&placed);
            let stands = (narrow, align);
            let row = button_row::laid(&self.key, buttons, stands, gaps, column, window, cx);
            padded(div(), last)
                .debug_selector(|| "native-dialog-footer".into())
                .key_context(FOOTER)
                .tab_group()
                .tab_index(1)
                .relative()
                .flex_none()
                .flex()
                .flex_row_dir(cx)
                .children(look.button_row.as_ref().map(Ground::over))
                .child(row)
                // In the row's first pixels; with `FooterOverMore` on the
                // last ones above the row (gnome-rows.md GN-92.11).
                .children(line("native-dialog-footer-line").map(|line| {
                    let line = line.children(look.shade());
                    if over_more {
                        line.bottom(gpui::relative(1.0))
                    } else {
                        line.top_0()
                    }
                }))
        });

        let [least_w, least_h] = look.panel.min_size;
        let [most_w, most_h] = look.panel.max_size;
        let held = |v: f32, room: Pixels| px(v).min(room);
        let max = Size {
            width: most_w.map_or(self.most.width, |v| held(v, self.most.width)),
            height: most_h.map_or(self.most.height, |v| held(v, self.most.height)),
        };
        let width = match width {
            Some(width) => Some(width),
            None if look.width_from_content => None,
            None => Some(px(UPSTREAM_WIDTH)),
        };
        Some(
            padded(
                PartFrame::new(&look.panel, "dialog.panel")
                    .ok()?
                    .casting(&look.panel, shadows::modal())
                    .sized(self.size)
                    .faded_by(self.opacity),
                look.bands.map(|v| px(*v)),
            )
            .flex()
            .flex_col()
            .when_some(width, |frame, width| frame.w(width))
            .when_some(least_w, |frame, v| frame.min_w(held(v, max.width)))
            .when_some(least_h, |frame, v| frame.min_h(held(v, max.height)))
            .max_w(max.width)
            .max_h(max.height)
            .children(header)
            .child(content)
            .children(footer)
            .into_any_element(),
        )
    }
}

/// `place`, which holds a dialog's text alone, keeping in `lines` how many
/// lines of `font` the text is high, and drawn again where that changed.
fn tells_its_lines(place: gpui::Div, font: &LabelFont, lines: Entity<Option<u32>>) -> gpui::Div {
    let gap = font.line_gap.map(f32::from).unwrap_or_default();
    let Some(line) = font.line_px().filter(|line| *line > 0.0) else {
        return place;
    };
    place.on_children_prepainted(move |bounds, window, cx| {
        let Some(text) = bounds.first() else {
            return;
        };
        let laid = ((f32::from(text.size.height) + gap) / (line + gap)).round() as u32;
        if *lines.read(cx) != Some(laid) {
            let lines = lines.clone();
            window.defer(cx, move |_, cx| {
                lines.update(cx, |lines, cx| {
                    *lines = Some(laid);
                    cx.notify();
                });
            });
        }
    })
}

/// One of a dialog's buttons: whether it is the one the focus comes back to
/// ([`keys::ACCEPT`]), whether it is drawn as the default one, and whether it
/// may be narrower than it is in itself ([`Narrow::Shares`],
/// [`Narrow::Even`]). Its body has what `dialog.button` states.
fn row_button(
    id: impl Into<gpui::ElementId>,
    button: DialogButton,
    (accept, default, narrows): (bool, bool, bool),
    icon: Option<&'static str>,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let icon = icon.and_then(|name| {
        let query = ButtonQuery::from(ButtonVariant::Standard);
        let size = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| ButtonLook::of(r, query, false)))
            .and_then(|look| look.icon_size)
            .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(window.rem_size()));
        let own = on_a_button(query, false, cx);
        named_icon(Named::File(ByName(name)), size, own, window, cx)
    });
    div()
        .flex_none()
        .when(accept, |holder| holder.key_context(keys::ACCEPT))
        .child(
            Button::new(id)
                .label(button.label)
                .default_button(default)
                .narrows(narrows)
                .in_dialog()
                .when_some(icon, |b, icon| b.icon(icon))
                .on_click(move |_, window, cx| act(window, cx)),
        )
        .into_any_element()
}

/// A padding `pad` inside a padding `outer`, both in logical pixels, made
/// so that gpui, which lays each padding on whole device pixels of `scale`
/// (`round_to_device_pixel`, a half toward zero), puts its inner edge on
/// the device pixel `outer + pad` falls on: the device pixels to there less
/// those `outer` is laid on, in logical pixels.
fn inner_padding(outer: f32, pad: f32, scale: f32) -> f32 {
    if !(scale.is_finite() && scale > 0.0) {
        return pad;
    }
    let device = |logical: f32| round_half_toward_zero(logical * scale);
    (device(outer + pad) - device(outer)) / scale
}

/// `element` padded by `edges`.
fn padded<E: gpui::Styled>(element: E, edges: Edges<Pixels>) -> E {
    element
        .pt(edges.top)
        .pr(edges.right)
        .pb(edges.bottom)
        .pl(edges.left)
}
