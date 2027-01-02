//! [`Dialog`]: a dialog over the window it belongs to, in the theme's look,
//! place and motion (spec I15, kde-more.md K62, K63, K65, K136, K142, K189,
//! K255).

use std::cell::Cell;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, gradient, image, input_method, keyboard, mouse, overlay, svg, text, touch,
};
use iced_widget::Space;
use native_theme::icons::IconSet;
use native_theme::{
    DialogAreaLinePlacement, DialogButtonAlign, DialogButtonRole, DialogButtonShares,
    DialogDefaultButton, DialogInteraction, DialogTextAlign, Direction, Edges,
    OverlayDialogPlacement, PartStated, PartStyle, ResolvedTheme, Stroke, WidgetState,
};

use super::appear::{Appear, Comings};
use super::baseline::NOISE;
use super::boxes::close_icon_button;
use super::button::{Button, ButtonKind, Icon};
use super::scroll::{Scroll, offset_of, scroll};
use super::text_field::state_of;
use super::text_line::TextLine;
use crate::mapping::{dialog_content_padding, line_width};
use crate::opacity::{ink, with_opacity};
use crate::paint::pixels::{whole_box, whole_length};
use crate::paint::{Look, paint_part};
use crate::{Mapped, Unmapped, text_color_of, to_color};

mod focus;
mod footer;
mod inside;
mod own_button;
pub(super) mod stand;
#[cfg(test)]
mod tests;

pub(crate) use focus::meet_no_ends;
use focus::{Covered, Ends, Held, Owed, Reopen};
use footer::{Footer, Narrow, Rules};
use inside::{Measured, Within};
pub use own_button::dialog_button_theme;
use stand::{Stand, Start};

/// What a [`Dialog`] draws and how it lays out, read once from the theme.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DialogLook {
    /// The panel, its text the body's colour.
    panel: Look,
    /// The fill of the footer over the panel's, `dialog.button_row`, its
    /// lower corners those of the panel's inside.
    button_row: Option<Look>,
    /// What covers the window behind it (`colors.scrim`).
    scrim: Option<Color>,
    /// `dialog.area_line`: its width and colour.
    area_line: Option<(f32, Color)>,
    /// Which lines that is and when they are drawn,
    /// `dialog.area_line_placement`.
    area_lines: Option<DialogAreaLinePlacement>,
    /// How far above the footer's line its colour runs out to nothing,
    /// `dialog.area_line_shade`; `None` where it is stated as 0 too.
    area_line_shade: Option<f32>,
    paddings: Paddings,
    /// The panel's least and greatest size, where stated.
    min: [Option<f32>; 2],
    max: [Option<f32>; 2],
    /// The room left to the window's edge.
    margin: f32,
    /// Whether the panel is as wide as its parts need; else as it may be.
    from_content: bool,
    /// What the theme states of the buttons' row and of their column.
    buttons: Rules,
    /// How the application's own buttons share the footer's width, and how a
    /// row of standard ones does.
    narrow: [Narrow; 2],
    /// Where the title stands along the dialog (`dialog.text_align`): the
    /// leading edge where the theme states none.
    text_align: Option<DialogTextAlign>,
    /// Where the buttons stand along the footer (`dialog.button_align`):
    /// the trailing end where the theme states none.
    button_align: Option<DialogButtonAlign>,
    rtl: bool,
    comings: Comings,
    /// What the panel comes in from beside its opacity.
    start: Option<Start>,
    /// Whether the theme states Kirigami's placement of a dialog in its
    /// window's overlay (`layout.overlay_dialog_placement`,
    /// `RoundedHalfUp`: kde-more.md K412, K269 (3)): the overlay the
    /// window as KDE holds it below scale 1, the panel at half the spare
    /// room with the half up, its fill an item of Qt Quick's scene graph.
    kirigami: bool,
    /// Whether the theme states Kirigami's placement of the title beside
    /// the close button (`dialog.title_placement`, `RoundedHalfUp`:
    /// kde-more.md K269 (4), K334 (4)): each in whole pixels, the title
    /// with the odd one above it.
    title_half_up: bool,
    /// The keys and the focus the theme states (`dialog.interaction`).
    rule: Option<DialogInteraction>,
    /// The line a Qt Widgets `QDialog` draws on its row 0, as a
    /// `QMainWindow` its tools area's (kde-more.md K950): the placement,
    /// its width and colour, where the theme states `QDialog` and the tools
    /// area's line (`window.tools_area_placement` `QtMainWindow`).
    top_line: Option<(native_theme::ToolsAreaPlacement, f32, Color)>,
}

impl DialogLook {
    /// Whether the dialog holds Tab inside, takes Escape and gives the focus
    /// back at close: under both rules (K234, K933, K934).
    fn holds_focus(&self) -> bool {
        self.rule.is_some()
    }

    /// Whether Enter, Ctrl+Return and Ctrl+keypad Enter press the default
    /// button and the dialog opens on its first control, the accepting
    /// button where that is a push button: Qt Widgets' `QDialog` alone
    /// (K234, K584 to K586, K932).
    fn is_qdialog(&self) -> bool {
        self.rule == Some(DialogInteraction::QDialog)
    }

    /// Whether Enter presses no button, Tab goes from the footer's buttons
    /// to the close button and then the content, a release outside the
    /// panel dismisses it and a dialog opened again gives the focus back to
    /// the control that had it as it closed: Kirigami's `Dialog` (K189,
    /// K234, K377, K939).
    fn is_kirigami(&self) -> bool {
        self.rule == Some(DialogInteraction::KirigamiDialog)
    }

    /// The parts after the base in the order Tab meets them: the content,
    /// the title, the buttons and the close button; under Kirigami's rule
    /// the buttons, the close button, the content and the title (K234).
    fn tab_order(&self) -> [usize; 4] {
        if self.is_kirigami() {
            [2, 3, 0, 1]
        } else {
            [0, 1, 2, 3]
        }
    }

    /// Where the arrow key `key` moves the focus among `stops`, the
    /// dialog's controls in Tab order, whose first `footer` are the
    /// footer's: from and to which, where the rule takes the key there.
    /// Under `QDialog` (K959), on any push button with the focus, Right and
    /// Down go to the next control and Left and Up to the one before, going
    /// round, Left and Right swapped from right to left. Under
    /// `KirigamiDialog` (K958), on a footer's button with the focus, Left
    /// and Right go to the button on that side on the screen, the footer
    /// mirrored from right to left, stopping at the row's end. Where the
    /// focus stood before Tab moved it to the footer, K958 did not measure:
    /// the arrows here start from the button with the focus.
    fn arrowed(
        &self,
        key: keyboard::key::Named,
        stops: &[focus::Stop],
        footer: usize,
    ) -> Option<(usize, usize)> {
        use keyboard::key::Named;
        let from = focus::held_button(stops)?;
        let qdialog = self.is_qdialog();
        let forward = match (key, self.rtl) {
            (Named::ArrowRight, false) | (Named::ArrowLeft, true) => true,
            (Named::ArrowLeft, false) | (Named::ArrowRight, true) => false,
            (Named::ArrowDown, _) if qdialog => true,
            (Named::ArrowUp, _) if qdialog => false,
            _ => return None,
        };
        if qdialog {
            let next = if forward {
                from.checked_add(1)?
            } else {
                from.checked_add(stops.len())?.checked_sub(1)?
            };
            Some((from, next.checked_rem(stops.len())?))
        } else if self.is_kirigami() && from < footer {
            let to = if forward {
                from.saturating_add(1).min(footer.saturating_sub(1))
            } else {
                from.saturating_sub(1)
            };
            Some((from, to))
        } else {
            None
        }
    }
}

/// The paddings of the header, the content and the footer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Paddings {
    /// The content's with the panel's line between a header and a footer, or
    /// the whole dialog's where one goes round all; the content's in a dialog
    /// with neither, each end of which stands where that end's area is
    /// missing; and the line.
    panel: Padding,
    alone: Padding,
    line: f32,
    /// The header's and the footer's, where the theme states both, each
    /// from the panel's outer edge. Where the theme counts them from there
    /// (`dialog.header_footer_from_outer_edge`, Kirigami: kde-more.md K255:
    /// the close button's box 8 from the outer top and right, the header
    /// 8 + 34 + 9 = 51 high; the footer 50 high, its buttons' boxes 8 above
    /// the outer bottom and 8 in from the outer right edge) as stated, else
    /// with the panel's line on the sides that lie on it.
    ends: Option<(Padding, Padding)>,
    /// The room between two of the three where one padding goes round all:
    /// `layout.widget_gap`.
    gap: f32,
    /// The room between the title and the close button:
    /// `dialog.title_close_gap` (kde-breeze 4, K255, K833), else
    /// `layout.widget_gap`.
    title_close: f32,
    /// The height of `dialog.area_line` where it always stands, in a row of
    /// its own over the footer (`DialogAreaLinePlacement::FooterAlways`).
    line_row: Option<f32>,
}

impl Paddings {
    fn of(r: &ResolvedTheme) -> Self {
        let d = &r.dialog;
        let line = line_width(&d.panel);
        let rtl = r.context.direction == Direction::Rtl;
        // The line counts at the sides and at the area's outer end.
        let past = if d.header_footer_from_outer_edge == Some(true) {
            0.0
        } else {
            line
        };
        let inside = |own: &Edges, above: f32, below: f32| {
            let (left, right) = if rtl {
                (own.right, own.left)
            } else {
                (own.left, own.right)
            };
            Padding {
                top: own.top + above,
                right: right + past,
                bottom: own.bottom + below,
                left: left + past,
            }
        };
        Self {
            panel: dialog_content_padding(d, [true, true], Padding::ZERO),
            alone: dialog_content_padding(d, [false, false], Padding::ZERO),
            line,
            ends: (d.header_padding.as_ref())
                .zip(d.footer_padding.as_ref())
                .map(|(header, footer)| (inside(header, past, 0.0), inside(footer, 0.0, past))),
            gap: r.layout.widget_gap.unwrap_or_default(),
            title_close: d
                .title_close_gap
                .or(r.layout.widget_gap)
                .unwrap_or_default(),
            line_row: match d.area_line.as_ref().map(Stroke::prevailing) {
                Some(Stroke::Uniform { width, .. })
                    if d.area_line_placement == Some(DialogAreaLinePlacement::FooterAlways) =>
                {
                    Some(width.max(0.0))
                }
                _ => None,
            },
        }
    }

    /// The header's, the content's and the footer's in a dialog with or
    /// without a header and a footer.
    fn laid(&self, header: bool, footer: bool) -> [Padding; 3] {
        let panel = self.panel;
        let [head, around, mut below] = match self.ends {
            Some((above, below)) => [
                above,
                Padding {
                    top: if header {
                        (panel.top - self.line).max(0.0)
                    } else {
                        self.alone.top
                    },
                    bottom: if footer {
                        (panel.bottom - self.line).max(0.0)
                    } else {
                        self.alone.bottom
                    },
                    ..panel
                },
                below,
            ],
            None => [
                Padding {
                    bottom: self.gap,
                    ..panel
                },
                Padding {
                    top: if header { 0.0 } else { panel.top },
                    bottom: if footer { self.gap } else { panel.bottom },
                    ..panel
                },
                Padding { top: 0.0, ..panel },
            ],
        };
        if let Some(row) = self.line_row {
            below.top += row;
        }
        [head, around, below]
    }
}

/// The box within a line `line` wide along the inside of `panel`'s edge, as
/// the painter draws the two ([`whole_box`], [`whole_length`]).
fn within_line(panel: Rectangle, line: f32) -> Rectangle {
    let (panel, line) = (whole_box(panel), whole_length(line));
    Rectangle {
        x: panel.x + line,
        y: panel.y + line,
        width: panel.width - line - line,
        height: panel.height - line - line,
    }
}

/// The [`DialogLook`] of `r`.
///
/// # Errors
///
/// [`Unmapped`] where `dialog.panel`, `dialog.button_row` or
/// `dialog.area_line` states a value the painter cannot draw, and under `dialog.interaction` `QDialog` where
/// `window.tools_area` does ([`super::main_window::tools_line`]).
pub(crate) fn dialog_look(r: &ResolvedTheme) -> Mapped<DialogLook> {
    let d = &r.dialog;
    let area_line = match d.area_line.as_ref().map(Stroke::prevailing) {
        Some(Stroke::Uniform { width, color, .. }) => Some((width.max(0.0), to_color(color))),
        None | Some(Stroke::None) => None,
        Some(_) => return Err(Unmapped("dialog.area_line")),
    };
    let panel = Look::of(&d.panel, "dialog.panel", Some(&d.body))?;
    let button_row = if d.button_row.stated.contains(PartStated::FILL) {
        // The curve is the panel's, the line and the shadows its own alone.
        let mut row = PartStyle::default();
        row.fill = d.button_row.fill.clone();
        row.corners = d.panel.corners;
        row.stated = PartStated::FILL | (d.panel.stated & PartStated::CORNERS);
        let line = line_width(&d.panel);
        let [_, _, right, left] = panel.radii().map(|radius| (radius - line).max(0.0));
        let row = Look::of(&row, "dialog.button_row", None)?;
        Some(row.with_radii([0.0, 0.0, right, left]))
    } else {
        None
    };
    Ok(DialogLook {
        panel,
        button_row,
        scrim: r.colors.scrim.map(to_color),
        area_line,
        area_lines: d.area_line_placement,
        area_line_shade: d.area_line_shade.filter(|height| *height > 0.0),
        paddings: Paddings::of(r),
        min: d.panel.min_size,
        max: d.panel.max_size,
        margin: d.window_margin.unwrap_or_default().max(0.0),
        from_content: d.width_from_content != Some(false),
        buttons: Rules {
            gap: d.button_gap,
            stack_gap: d.button_stack_gap.unwrap_or(d.button_gap),
            cancel_gap: d.button_stack_cancel_gap,
            most: d.button_row_max,
        },
        text_align: d.text_align,
        narrow: match (d.button_row_stacks, d.button_row_shares) {
            (stacks, Some(DialogButtonShares::Equal { min_shares })) => {
                let stacks = stacks == Some(true);
                [Narrow::Equal { min_shares, stacks }; 2]
            }
            (Some(true), _) => [Narrow::Stacked; 2],
            (_, Some(DialogButtonShares::EqualUpToNatural)) => [Narrow::Rows, Narrow::Shares],
            _ => [Narrow::Rows; 2],
        },
        button_align: d.button_align,
        rtl: r.context.direction == Direction::Rtl,
        comings: Comings::dialog(r),
        start: Start::of(r)?,
        kirigami: matches!(
            r.layout.overlay_dialog_placement,
            Some(OverlayDialogPlacement::RoundedHalfUp)
        ),
        title_half_up: title_half_up(r),
        rule: d.interaction,
        top_line: if d.interaction == Some(DialogInteraction::QDialog) {
            super::main_window::tools_line(r)?
        } else {
            None
        },
    })
}

/// Whether `r` states Kirigami's placement of a dialog's title beside its
/// close button (`dialog.title_placement`).
pub(super) fn title_half_up(r: &ResolvedTheme) -> bool {
    matches!(
        r.dialog.title_placement,
        Some(native_theme::DialogTitlePlacement::RoundedHalfUp)
    )
}

/// What a dialog holds under its title, by which the theme says where its
/// title, its body text and its icon stand (`dialog.text_align`). An icon is
/// none of it. The default is a dialog of its title alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DialogHolds {
    /// The lines of its body text, as it is broken in the dialog; 0 without
    /// one.
    pub body_lines: u32,
    /// Whether it holds the check box that keeps it from being shown again.
    pub check_box: bool,
    /// Whether it holds another control of the application's.
    pub control: bool,
}

/// Whether `align` centres the title, body text and icon of a dialog that
/// holds `holds`.
fn centres_text(align: Option<DialogTextAlign>, holds: DialogHolds) -> bool {
    match align {
        Some(DialogTextAlign::Center) => true,
        Some(DialogTextAlign::StartWithBody) => holds.body_lines == 0 && !holds.check_box,
        Some(DialogTextAlign::StartWithContent { body_lines }) => {
            !holds.control && !holds.check_box && holds.body_lines < body_lines.max(1)
        }
        _ => false,
    }
}

/// Where a dialog's body text and its icon stand along the dialog
/// (`dialog.text_align`), for `text(..).align_x(..)` of a text as wide as
/// its room and for a container's `align_x`: `None` where the theme states
/// none. `holds` says what the dialog holds under its title, as
/// [`Dialog::holds`]. The
/// start is the right side under a right-to-left theme. A [`Dialog`] puts
/// its title there itself; its content is the application's widget, whose
/// lines iced lets nothing outside it place.
#[must_use]
pub fn dialog_text_align(
    r: &ResolvedTheme,
    holds: DialogHolds,
) -> Option<iced_core::alignment::Horizontal> {
    use iced_core::alignment::Horizontal;
    let align = r.dialog.text_align?;
    Some(if centres_text(Some(align), holds) {
        Horizontal::Center
    } else if r.context.direction == Direction::Rtl {
        Horizontal::Right
    } else {
        Horizontal::Left
    })
}

/// The icon of a dialog's accepting button (`accept`), or of the one that
/// cancels: `dialog-ok` or `dialog-cancel` of the theme's icon theme, for
/// [`super::Icon::in_own_colors`]. `None` where the theme does not state
/// that the buttons carry icons (`dialog.button_icons`), in an icon set that
/// is no freedesktop theme, and where the theme has no icon of the name.
/// It is asked at the push button's stated icon size in the display's pixels
/// (times `r.context.display_scale`, times 1 where it is unset), as
/// [`super::close_button`]'s is.
///
/// # Errors
///
/// [`crate::Unmapped`]`("context.display_scale")` where the display's scale
/// takes the icon size out of the whole pixels 1 to 65535 an icon is looked
/// up at.
pub fn dialog_button_icon(r: &ResolvedTheme, accept: bool) -> Mapped<Option<svg::Handle>> {
    if r.dialog.button_icons != Some(true) || r.icons.set != IconSet::Freedesktop {
        return Ok(None);
    }
    let name = if accept { "dialog-ok" } else { "dialog-cancel" };
    let size = crate::icons::on_display(r, ButtonKind::Plain.icon_size(r))?;
    Ok(crate::icons::named_icon_to_svg_handle(r, name, size))
}

/// A dialog over `base`, the window it belongs to: the window dimmed by
/// `colors.scrim`, over it `dialog.panel` in the middle with a title, the
/// content, which scrolls where it has no room, and a row of buttons.
/// The panel stands half the room it leaves in from each edge, where the
/// theme states `dialog.placement` `Centered` and where it states no place,
/// as iced has no dialog and so no place of its own; where the
/// theme states Kirigami's placement (`layout.overlay_dialog_placement`,
/// kde-breeze's) in whole pixels, the half rounded up, in the window's
/// overlay as KDE holds it below scale 1, its fill on the device pixels Qt
/// Quick's scene graph gives it (kde-more.md K269, K412). The title beside
/// the close button stands half the header's room left below its top;
/// where the theme states Kirigami's title placement
/// (`dialog.title_placement`), on a whole pixel, the odd one above it, as
/// Kirigami's (K269 (4)). Where the theme states `dialog.interaction`
/// `QDialog` and the tools area's line (`window.tools_area_placement`
/// `QtMainWindow`), the panel draws that line on its row 0 under its parts,
/// as Qt's `QDialog` does (kde-more.md K950), on the device rows a
/// [`super::MainWindow`] with no bars draws it on (K950 measured the
/// dialog's at 1 and 2: rows 0 and 1 at 2); on a panel with rounded corners, which a Qt
/// `QDialog` does not have, only between its top corners' arcs.
///
/// Put it at the root of the view and keep it there: [`Self::open`] says
/// whether the dialog is open, and a dialog the view no longer holds is gone
/// at once. It comes in by the theme's entrance (`dialog.entrance`; a
/// `ScaleFade` grows from `dialog.entrance_scale` about the panel's middle,
/// past its size where its curve passes its end, and only fades where the
/// theme states no scale) along `dialog.entrance_transition`, its opacity
/// along `dialog.entrance_fade_transition` where the theme states one, the
/// scrim along `dialog.scrim_transition` where it states that, else with the
/// panel's opacity, and leaves by the same way back over
/// `dialog.exit_transition`, the scrim with it; while it
/// leaves, keep its content in the view too. While it grows, the pointer
/// meets it where it will stand.
///
/// While the dialog is there, `base` gets no pointer, touch or key and no
/// keyboard focus. A focus the application sets as it opens it stays. The
/// keys and the focus are the rule's the theme states
/// (`dialog.interaction`):
///
/// * `QDialog` (Qt Widgets, K234, K584 to K586, K932 to K934): the dialog
///   opens with the focus on its first control, or, where that is a push
///   button, on the one of [`super::ButtonKind::Default`] if it has one;
///   where the control with the focus is gone from a later view, the focus
///   goes there again. Tab stays in the dialog: the content, the buttons,
///   the close button, and from the last control to the first, Shift+Tab
///   the other way round, as the application sends this crate's
///   [`super::focus_next_by_tab`] and [`super::focus_previous_by_tab`] for
///   the keys, which a field of a theme stating `input.interaction`
///   `QLineEdit` needs for its select-all (K957), or iced's `focus_next` and
///   `focus_previous`. Enter that no control takes presses the button of
///   [`super::ButtonKind::Default`], Ctrl+keypad Enter too; Ctrl+Return
///   presses it before any control sees the key. A [`super::TextField`]
///   sends its submit and leaves Enter to the dialog, while a
///   [`super::TextArea`] starts a line. Escape sends
///   [`Self::on_dismiss`]'s message, and the control that had the focus
///   gets it back when the dialog is gone. An arrow key on a push button
///   with the focus moves it along the Tab order, going round: Right and
///   Down to the next control, Left and Up to the one before, Left and
///   Right swapped from right to left; a field keeps its arrows (K959).
/// * `KirigamiDialog` (kde-breeze; K189, K234, K377, K939, K940): the
///   dialog opens with the focus on none of its controls. Opened again, it
///   gives the focus back to the control that had it as it closed, the
///   close button and the content's controls too; where that was a footer
///   button, to the footer's default button, else its first one of
///   [`native_theme::DialogButtonRole::Accept`], and where the footer has
///   none, as one Close button, to the footer itself, which draws no ring
///   and from which Tab goes on to the footer's first button; where none
///   had the focus, to none. K939 measured an OK and Cancel footer and a
///   lone Close one, K1011 Cancel alone and Cancel with Apply (the
///   footer itself), OK, Save and Cancel (OK) and an accepting button of
///   the application's before OK (that one); a footer with a default
///   button, which Kirigami's has none of, is not measured. A dialog of another id
///   ([`Self::id`]) opens as for the first time. Tab stays in the dialog:
///   the buttons, the close button, the content and round again. Return
///   and the keypad's Enter, Ctrl, Shift or Alt with either too
///   (K1012), press no button, also
///   not the one the focus is on; a field takes them as its own. Escape and
///   a press and release outside the panel send [`Self::on_dismiss`]'s
///   message, and the control that had the focus gets it back when the
///   dialog is gone. Left and Right on a footer's button with the focus
///   move it to the button on that side on the screen, stopping at the
///   row's end; Up and Down, and the arrows on the close button or the
///   content's buttons, do nothing (K958). Where the focus stood in the
///   footer before Tab moved it there was not measured: the arrows start
///   from the button with the focus.
/// * None stated: the dialog binds no key. It opens with the focus on none
///   of its controls, Tab goes as the operation the application sends goes:
///   iced's `focus_next` past the last control to none,
///   [`super::focus_next_by_tab`] round to the first. Enter, Escape, the
///   arrows and a press outside send
///   nothing, and no control gets the focus back.
///
/// Under both rules Space presses a focused button at the key's release,
/// as its own `button.interaction` states (K956, K957). Under every rule,
/// from right to left the footer is mirrored, the accepting button at the
/// right, and the Tab order kept, as both rules state (K958, K959).
///
/// Neither rule measured a key held down since before the dialog opened:
/// its repeats go to the control with the focus, as iced hands them on.
///
/// iced has no opacity for a group of widgets. The panel, the texts in the
/// colour it hands down and what this crate's widgets draw fade; a colour the
/// application sets itself (`text(..).color(..)`) is there at once.
///
/// Requires the `widgets` feature (on by default).
pub struct Dialog<'a, Message, Renderer> {
    look: Box<DialogLook>,
    /// The base, the content, the title, the buttons and the close button,
    /// in the order Tab meets them; an empty widget where there is none.
    parts: [Element<'a, Message, Theme, Renderer>; 5],
    /// The size the content takes where nothing bounds it.
    natural: Rc<Cell<Size>>,
    /// The title still without its text.
    heading: TextLine<'a>,
    /// The theme of the close button still to be made, where it states one.
    close: Option<Box<ResolvedTheme>>,
    has_title: bool,
    /// What the content is ([`Dialog::holds`]); `None` where the application
    /// has not said.
    holds: Option<DialogHolds>,
    has_close: bool,
    has_footer: bool,
    id: Option<widget::Id>,
    on_dismiss: Option<Message>,
    open: bool,
}

impl<'a, Message, Renderer> Dialog<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    /// `content` in the dialog of `r` over `base`, open.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where `dialog.panel`, `dialog.area_line`, the scroll bar
    /// or the close button's flat button states a value the painter cannot
    /// draw, and under `dialog.interaction` `QDialog` where
    /// `window.tools_area` does, as [`super::MainWindow::new`].
    pub fn new(
        r: &ResolvedTheme,
        base: impl Into<Element<'a, Message, Theme, Renderer>>,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Mapped<Self> {
        let natural = Rc::new(Cell::new(Size::ZERO));
        let content = Element::new(Measured {
            content: content.into(),
            size: Rc::clone(&natural),
        });
        let body = scroll(r, WidgetState::UNFOCUSED_VIEW, Scroll::Vertical, content)?;
        let close = if r.dialog.close_button == Some(true) {
            // The look alone, for what cannot be drawn: the icons are loaded
            // once the dialog is there.
            let none = Icon::in_text_color(svg::Handle::from_memory(Vec::new()));
            Button::<Message, Renderer>::icon_only(r, ButtonKind::Toolbar, none)?;
            Some(Box::new(r.clone()))
        } else {
            None
        };
        Ok(Self {
            look: Box::new(dialog_look(r)?),
            parts: [
                base.into(),
                body.width(Length::Fill).into(),
                Space::new().into(),
                Space::new().into(),
                Space::new().into(),
            ],
            natural,
            heading: TextLine::new(r, &r.dialog.title, "")
                .color_maybe(text_color_of(&r.dialog.title)),
            close,
            has_title: false,
            holds: None,
            has_close: false,
            has_footer: false,
            id: None,
            on_dismiss: None,
            open: true,
        })
    }

    /// The title, in `dialog.title` on one line, its end "…" where it is
    /// wider than the panel: at the header's leading end, or in the middle
    /// of the panel, clear of the close button, as `dialog.text_align`
    /// states ([`Self::holds`]).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        let [_, _, slot, _, _] = &mut self.parts;
        *slot = Element::new(self.heading.with_content(title.into()));
        self.has_title = true;
        self
    }

    /// What the content is: where the theme states `dialog.text_align`
    /// `StartWithBody` the title stands at the header's leading end with a
    /// body text or the check box that keeps the dialog from being shown
    /// again and in the middle without, and where it states
    /// `StartWithContent` at the leading end with that check box, another
    /// control or a body text of as many lines as it names, and in the middle
    /// without.
    ///
    /// Where the application does not say, the content counts as all of
    /// these, as the dialog sees its size and not what it holds: one that
    /// takes no room is none of them. A dialog whose content is without a
    /// text (an icon, a field), or holds a short one alone, says so.
    #[must_use]
    pub fn holds(mut self, holds: DialogHolds) -> Self {
        self.holds = Some(holds);
        self
    }

    /// The buttons under the content, from the leading one to the trailing
    /// one, `dialog.button_gap` apart at the end `dialog.button_align`
    /// names (its start, its middle or its end), the panel's trailing end
    /// where it names none: under a right-to-left theme the ends swap, the
    /// first button rightmost. Those that
    /// do not fit beside the others go to a further row, as far below as the
    /// buttons are apart; where the theme states `dialog.button_row_stacks`
    /// `true` they then stand in a column, each as wide as the row, in the
    /// order given, `dialog.button_stack_gap` apart (`dialog.button_gap`
    /// where it states none), and so do more buttons than
    /// `dialog.button_row_max`. Where the theme states
    /// `dialog.button_row_shares` `Equal` each is as wide as its share of
    /// the row, one that needs more as wide as it needs, those after it
    /// sharing the rest. A space that fills parts the buttons before it
    /// from those after it and does not widen the panel; it has no share and
    /// no place in a column. Any other widget that fills is a button.
    /// [`crate::dialog_button_order`] says which of them is the first, and
    /// [`dialog_button_theme`] is the theme to make them with.
    #[must_use]
    pub fn footer<E>(self, buttons: impl IntoIterator<Item = E>) -> Self
    where
        E: Into<Element<'a, Message, Theme, Renderer>>,
    {
        let [narrow, _] = self.look.narrow;
        let buttons: Vec<Element<'a, Message, Theme, Renderer>> =
            buttons.into_iter().map(Into::into).collect();
        let column = (0..buttons.len()).collect();
        self.footer_of(buttons, narrow, column, None)
    }

    /// [`Self::footer`], its buttons laid as `narrow` says, those of a
    /// column in the order of `column`, indices into `buttons`, `cancel` the
    /// first of them that cancels.
    fn footer_of(
        mut self,
        buttons: Vec<Element<'a, Message, Theme, Renderer>>,
        narrow: Narrow,
        column: Vec<usize>,
        cancel: Option<usize>,
    ) -> Self {
        let [_, _, _, slot, _] = &mut self.parts;
        let footer = Footer::new(buttons.into_iter(), self.look.buttons, narrow, column);
        *slot = Element::new(footer.cancelled_by(cancel));
        self.has_footer = true;
        self
    }

    /// The buttons under the content by their roles, laid as
    /// [`Self::footer`] lays its own, in the order the theme gives the
    /// roles (`DialogWidget::button_places`; kde-breeze's Help, Reset,
    /// Yes, No, the accepting buttons, Apply, Discard, the rejecting ones
    /// and the application's own actions last, kde-more.md K375, K378),
    /// else in the order of `buttons`. Each is a [`ButtonKind::Plain`]
    /// push button of its label, its icon before it where the application
    /// names one; a press sends `on_press` with the button's index in
    /// `buttons`. The default button, drawn as `button.body(DEFAULT)`,
    /// which Enter presses ([`ButtonKind::Default`]): none where the theme
    /// states none (`dialog.default_button` `None`, kde-breeze's: with no
    /// button focused, Return and Enter press nothing, K377; a push button
    /// the focus is on takes Return, K234, K584 to K586); where it names a role, the first of
    /// `buttons` of that role, none where none is (K374); where it states
    /// none, the one the application marks
    /// ([`DialogButton::default_where_unstated`]). Enter presses it only
    /// where the theme states `dialog.interaction` `QDialog`
    /// ([`Dialog`]).
    ///
    /// Where the theme states `dialog.button_row_shares` `EqualUpToNatural`
    /// (kde-breeze, kde-more.md K833, K1070) the buttons stay in one row at
    /// every width: each is at most an equal share of it in whole pixels
    /// wide, its label shortened with "…", what a narrower one leaves going
    /// to no other, so that a long label is cut beside a short one at the
    /// dialog's own width too. A row with an action of the application's own,
    /// which never narrows, goes on in further rows as [`Self::footer`]'s.
    ///
    /// Where the buttons stand in a column ([`Self::footer`]) an accepting
    /// one is uppermost, a rejecting one lowest and the others stand between
    /// them in the application's order, a column of three or more with
    /// `dialog.button_stack_cancel_gap` over the rejecting one where the
    /// theme states it; Tab meets them from top to bottom.
    /// What the theme states of `dialog.button` stands in the place of
    /// `button.body`'s on each ([`dialog_button_theme`]).
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme states the push button's or the
    /// default button's style in a form iced cannot draw, and naming
    /// `dialog.button` where what that states is what it cannot.
    pub fn buttons(
        self,
        r: &ResolvedTheme,
        buttons: &[DialogButton],
        on_press: impl Fn(usize) -> Message,
    ) -> Mapped<Self> {
        let (order, default) = role_row(r, buttons);
        let label_style = r.button.label(WidgetState::NONE);
        let theme = dialog_button_theme(r);
        // A look only the dialog's own button cannot be drawn in is its.
        let of_dialog = |kind: ButtonKind, at: Unmapped| {
            let elsewhere = Button::<Message, Renderer>::new(r, kind, Space::new());
            if elsewhere.is_ok() {
                Unmapped("dialog.button")
            } else {
                at
            }
        };
        let mut row = Vec::with_capacity(order.len());
        let mut heights = Vec::with_capacity(order.len());
        for index in order {
            let Some(button) = buttons.get(index) else {
                continue;
            };
            let kind = if default == Some(index) {
                ButtonKind::Default
            } else {
                ButtonKind::Plain
            };
            let label = TextLine::new(r, &label_style, button.label.clone());
            let made = Button::new(&theme, kind, label).map_err(|at| of_dialog(kind, at))?;
            let mut made = (made.on_press_maybe(Some(on_press(index))))
                .accepting(button.role == DialogButtonRole::Accept);
            let height = match button.role {
                DialogButtonRole::Accept => 0,
                DialogButtonRole::Reject => 2,
                _ => 1,
            };
            heights.push((height, index));
            if let Some(icon) = &button.icon {
                made = made.icon(icon.clone());
            }
            if let Some(id) = &button.id {
                made = made.id(id.clone());
            }
            row.push(Element::from(made));
        }
        let [own, standard] = self.look.narrow;
        let has_own = (buttons.iter()).any(|button| button.role == DialogButtonRole::Action);
        let narrow = if has_own { own } else { standard };
        let mut column: Vec<usize> = (0..row.len()).collect();
        column.sort_by_key(|at| heights.get(*at).copied());
        let cancels = |at: &usize| heights.get(*at).is_some_and(|(height, _)| *height == 2);
        let cancel = column.iter().copied().find(cancels);
        Ok(self.footer_of(row, narrow, column, cancel))
    }

    /// The message the close button beside the title sends, where the theme
    /// states one (`dialog.close_button`): a flat tool button
    /// (`toolbar.button`) with the icon of [`super::close_button`]; Escape
    /// too where the theme states a `dialog.interaction`, and a press and
    /// release outside the panel where it states `KirigamiDialog`
    /// ([`Dialog`]). Without it the dialog has none of them.
    #[must_use]
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.on_dismiss = Some(message);
        self
    }

    /// Whether the dialog is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The panel's id, for an operation, and by which one dialog is told
    /// from another shown in its place: with another id the dialog's
    /// widgets start anew.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A button of a [`Dialog`]'s row of roles ([`Dialog::buttons`]): its
/// role, which gives its place where the theme states the roles' order,
/// its label and, where the application names one, its icon.
#[derive(Clone, Debug)]
pub struct DialogButton {
    role: DialogButtonRole,
    label: String,
    icon: Option<Icon>,
    id: Option<widget::Id>,
    default: bool,
}

impl DialogButton {
    /// The order a [`Dialog`]'s buttons of `roles`, in the application's
    /// order, stand in, from the row's leading end to its trailing one, as
    /// indices into `roles`: `DialogWidget::button_places` where it places
    /// every button, else the application's order.
    #[must_use]
    pub fn row_order(r: &ResolvedTheme, roles: &[DialogButtonRole]) -> Vec<usize> {
        r.dialog
            .button_places(roles)
            .map(|places| places.main)
            .filter(|main| main.len() == roles.len())
            .unwrap_or_else(|| (0..roles.len()).collect())
    }

    /// A button of `role` showing `label`.
    #[must_use]
    pub fn new(role: DialogButtonRole, label: impl Into<String>) -> Self {
        Self {
            role,
            label: label.into(),
            icon: None,
            id: None,
            default: false,
        }
    }

    /// The icon before the label. No theme datum names a role's icon:
    /// `dialog.button_icons` names OK's and Cancel's alone
    /// ([`dialog_button_icon`]), and the accepting role holds OK and Save
    /// alike.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The button's id, for an operation.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Whether the button is the dialog's default one where the theme
    /// states no default button (`dialog.default_button` unstated); the
    /// first one marked is.
    #[must_use]
    pub fn default_where_unstated(mut self, default: bool) -> Self {
        self.default = default;
        self
    }
}

/// The indices into `buttons` from the row's leading end to its trailing
/// one ([`Dialog::buttons`]), and the default button's index, where there
/// is one: `DialogWidget::button_places` where it places every button,
/// else the application's order; the default button as
/// `dialog.default_button` states it, the application's where it states
/// none.
pub(super) fn role_row(r: &ResolvedTheme, buttons: &[DialogButton]) -> (Vec<usize>, Option<usize>) {
    let roles: Vec<DialogButtonRole> = buttons.iter().map(|button| button.role).collect();
    let order = DialogButton::row_order(r, &roles);
    let marked = || buttons.iter().position(|button| button.default);
    let default = match r.dialog.default_button {
        Some(DialogDefaultButton::None) => None,
        Some(DialogDefaultButton::Role(role)) => {
            buttons.iter().position(|button| button.role == role)
        }
        _ => marked(),
    };
    (order, default)
}

/// What a [`Dialog`] keeps from view to view.
#[derive(Debug, Default)]
struct State {
    appear: Appear,
    /// The dialog's id at the last view.
    id: Option<widget::Id>,
    /// Whether the dialog was there at the last layout, and open.
    covers: bool,
    open: bool,
    /// The base's control that gets the focus back.
    owed: Option<Owed>,
    /// Whether another dialog took this one's place since the last layout.
    is_another: bool,
    /// The open dialog's control that had the focus at the last layout.
    held: Option<Held>,
    /// Under Kirigami's rule, where this dialog puts the focus as it opens
    /// again: as it was at its last close since it came (K939).
    reopen: Option<Reopen>,
    /// Whether the last press was outside the panel.
    pressed_outside: bool,
    /// Whether the dialog has given its answer to this view.
    answered: bool,
    /// Whether the press that comes next to the dialog was an open list's
    /// ([`Within`]).
    taken: Rc<Cell<bool>>,
}

/// The state of `tree`, the base's tree and the panel's.
fn split(tree: &mut Tree) -> Option<(&mut State, &mut Tree, &mut [Tree])> {
    let tree::State::Some(state) = &mut tree.state else {
        return None;
    };
    let (base, panel) = tree.children.split_first_mut()?;
    Some((state.downcast_mut::<State>()?, base, panel))
}

/// The footer's place among the parts after the base.
const FOOTER: usize = 2;

/// Takes `operation` to each of a panel's `parts` in the order Tab meets
/// them ([`DialogLook::tab_order`]), or to those of `order` alone.
fn visit_in<Message, Renderer: iced_core::Renderer>(
    order: impl IntoIterator<Item = usize>,
    parts: &mut [Element<'_, Message, Theme, Renderer>],
    trees: &mut [Tree],
    layout: Layout<'_>,
    renderer: &Renderer,
    operation: &mut dyn Operation,
) {
    let mut met: Vec<_> = parts.iter_mut().zip(trees).zip(layout.children()).collect();
    for at in order {
        if let Some(((part, tree), layout)) = met.get_mut(at) {
            crate::scale::operate_on(part.as_widget_mut(), tree, *layout, renderer, operation);
        }
    }
}

/// `node` with its children mirrored in it.
fn mirrored(node: &layout::Node) -> layout::Node {
    let width = node.size().width;
    let children = node.children().iter().map(|child| {
        let bounds = child.bounds();
        (child.clone()).move_to(Point::new(width - bounds.x - bounds.width, bounds.y))
    });
    layout::Node::with_children(node.size(), children.collect())
}

/// The room between a dialog's title and its close button:
/// `dialog.title_close_gap`, else `layout.widget_gap`, as the [`Dialog`]
/// keeps it.
pub(super) fn title_gap(r: &ResolvedTheme) -> f32 {
    Paddings::of(r).title_close
}

/// How far in a panel stands where its room is `spare` larger than it, one
/// way: half of it in whole logical pixels, the half rounded up (towards
/// the larger place), as Kirigami's `Dialog` stands at
/// `Math.round((parent − size) / 2)` (kde-more.md K269); none where the
/// room is not larger.
pub(super) fn kirigami_middle(spare: f32) -> f32 {
    (spare / 2.0 + 0.5 + NOISE).floor().max(0.0)
}

/// How far down a part stands in a room `spare` higher than it: half of it
/// in whole logical pixels, the odd one above the part where `odd_above`,
/// as Kirigami's dialog title beside its close button (K269: 25 high beside
/// 34, 5 above it and 4 below), else below it; none where the room is not
/// higher.
pub(super) fn middle_down(spare: f32, odd_above: bool) -> f32 {
    let half = spare / 2.0;
    let down = if odd_above {
        (half - NOISE).ceil()
    } else {
        (half + NOISE).floor()
    };
    down.max(0.0)
}

/// How far down a title (`odd_above`) or the close button beside it stands
/// in a header `spare` higher than it, where the theme states Kirigami's
/// title placement (`half_up`, `dialog.title_placement` `RoundedHalfUp`,
/// K269 (4)): the title `r(spare / 2)`, `r(v)` being `floor(v + 0.5)`,
/// [`kirigami_middle`], the same as `ceil((b − ceil(h)) / 2)` beside a box
/// `b` high, on a fractional height `h` too (K754: h 24.2 to 30.7 beside 34,
/// 432 of 432), the close button [`middle_down`] with the odd pixel below;
/// else at the exact half, as iced centres.
pub(super) fn title_down(spare: f32, odd_above: bool, half_up: bool) -> f32 {
    match (half_up, odd_above) {
        (true, true) => kirigami_middle(spare),
        (true, false) => middle_down(spare, false),
        (false, _) => (spare / 2.0).max(0.0),
    }
}

/// How much higher than its view the content laid out at `body` is; `None`
/// where it is no higher.
fn beyond(body: Layout<'_>) -> Option<f32> {
    let view = body.children().next()?;
    let content = view.children().next()?;
    let beyond = content.bounds().height - view.bounds().height;
    (beyond > 0.0).then_some(beyond)
}

impl<'a, Message, Renderer> Dialog<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    /// Whether the dialog is there: open, or on its way out.
    fn is_shown(&self, state: &State) -> bool {
        state.appear.is_shown(self.open, &self.look.comings)
    }

    fn opacity(&self, state: &State) -> f32 {
        state.appear.opacity(self.open, &self.look.comings)
    }

    /// How far the panel has come in this frame ([`Stand::of`]).
    fn progress(&self, state: &State) -> f32 {
        state.appear.progress(self.open, &self.look.comings)
    }

    /// The close button of a dialog that is there, made at its first layout
    /// after the view: its icons are read from files in each view. `tree` is
    /// its own.
    /// Where a Kirigami dialog closing now gives the focus back as it opens
    /// again ([`Reopen::of`]), read from its panel laid at `at` in `trees`.
    fn reopen_of(
        &mut self,
        trees: &mut [Tree],
        at: Layout<'_>,
        renderer: &Renderer,
    ) -> Option<Reopen> {
        let order = self.look.tab_order();
        let [_, parts @ ..] = &mut self.parts;
        let stops = focus::stops(|op| visit_in(order, parts, trees, at, renderer, op));
        let footer = focus::stops(|op| {
            visit_in([FOOTER], parts, trees, at, renderer, op);
        })
        .len();
        Reopen::of(&stops, footer)
    }

    fn make_close(&mut self, tree: &mut Tree) {
        let [_, _, _, _, slot] = &mut self.parts;
        if let (Some(message), Some(r)) = (&self.on_dismiss, self.close.take())
            // What the theme states that cannot be drawn is `new`'s error.
            && let Ok(Some(close)) = close_icon_button(&r, ButtonKind::Toolbar)
        {
            *slot = (close.tab_stop())
                .on_press_maybe(Some(message.clone()))
                .into();
            self.has_close = true;
        }
        tree.diff(&*slot);
    }

    /// The panel in the middle of `room`, the dialog's: as large as its parts
    /// need within its sizes and the room, then each part in it. Where the
    /// theme states Kirigami's overlay placement ([`DialogLook::kirigami`])
    /// and the room is the window's, the room a
    /// [`crate::widgets::window_scale`] round the dialog is given
    /// ([`crate::scale::window_size`]), below scale 1 it is taken as KDE
    /// lays a window ([`crate::scale::window_length`]), the overlay Kirigami
    /// places a dialog in (K412); a smaller room, which Kirigami has no
    /// counterpart of, and every room where the theme states no such
    /// placement, is taken as it is.
    fn panel(&mut self, trees: &mut [Tree], renderer: &Renderer, room: Size) -> layout::Node {
        let scale = crate::scale::current();
        let room = match crate::scale::window_size() {
            Some(window) if self.look.kirigami && window == room => Size::new(
                crate::scale::window_length(room.width, scale),
                crate::scale::window_length(room.height, scale),
            ),
            _ => room,
        };
        let look = &self.look;
        let [_, body, title, footer, close] = &mut self.parts;
        let [body_tree, title_tree, footer_tree, close_tree] = trees else {
            return layout::Node::new(Size::ZERO);
        };
        let (has_header, has_footer) = (self.has_title || self.has_close, self.has_footer);
        let [above, around, below] = look.paddings.laid(has_header, has_footer);
        let most = |room: f32, max: Option<f32>| {
            let inside = (room - look.margin - look.margin).max(0.0);
            max.map_or(inside, |max| inside.min(max.max(0.0)))
        };
        let ([min_width, min_height], [max_width, max_height]) = (look.min, look.max);
        let most = Size::new(most(room.width, max_width), most(room.height, max_height));
        let within = |width: f32, height: f32| {
            layout::Limits::new(Size::ZERO, Size::new(width.max(0.0), height.max(0.0)))
        };
        let whole = within(most.width, most.height);

        let close = close.as_widget_mut().layout(close_tree, renderer, &whole);
        let mut beside = close.size().width;
        if self.has_title && self.has_close {
            beside += look.paddings.title_close;
        }
        // The two ends whole pixels high, so that the lines at them are
        // drawn on whole ones.
        let head = |title: f32| {
            if has_header {
                (title.max(close.size().height) + above.y()).ceil()
            } else {
                0.0
            }
        };
        let foot = |footer: f32| {
            if has_footer {
                (footer + below.y()).ceil()
            } else {
                0.0
            }
        };

        let width = if look.from_content {
            let title = title.as_widget_mut().layout(title_tree, renderer, &whole);
            let natural =
                layout::Limits::with_compression(Size::ZERO, Size::INFINITE, Size::new(true, true));
            let footer = (footer.as_widget_mut()).layout(footer_tree, renderer, &natural);
            let (title, footer) = (title.size(), footer.size());
            let (head, foot) = (head(title.height), foot(footer.height));
            let room = within(
                most.width - around.x(),
                most.height - head - foot - around.y(),
            );
            let body = body.as_widget_mut().layout(body_tree, renderer, &room);
            let mut width = self.natural.get().width + around.x();
            // What the scroll bar takes beside the content.
            if let Some(view) = body.children().first() {
                width += body.size().width - view.size().width;
            }
            if has_header {
                width = width.max(title.width + beside + above.x());
            }
            if has_footer {
                width = width.max(footer.width + below.x());
            }
            width.ceil()
        } else {
            most.width
        };
        let width = width.max(min_width.unwrap_or_default()).min(most.width);

        let title = title.as_widget_mut().layout(
            title_tree,
            renderer,
            &within(width - above.x() - beside, most.height),
        );
        let footer = footer.as_widget_mut().layout(
            footer_tree,
            renderer,
            &within(width - below.x(), most.height),
        );
        let (head, foot) = (head(title.size().height), foot(footer.size().height));
        let left = |height: f32| (height - head - foot - around.y()).max(0.0);
        let most_body = left(most.height);
        let least_body = left(min_height.unwrap_or_default()).min(most_body);
        let wide = (width - around.x()).max(0.0);
        let body = body.as_widget_mut().layout(
            body_tree,
            renderer,
            &layout::Limits::new(Size::new(wide, least_body), Size::new(wide, most_body)),
        );
        let height = (head + around.y() + body.size().height + foot)
            .ceil()
            .min(most.height);

        // The place of a part across the panel, at its leading end or its
        // trailing one.
        let across = |pad: Padding, part: f32, leading: bool| {
            if leading != look.rtl {
                pad.left
            } else {
                width - pad.right - part
            }
        };
        // A part centred down the header, where the theme states Kirigami's
        // placement in whole pixels: the title with the odd one above it,
        // the close button with it below.
        let half_up = look.title_half_up;
        let beside_top = |part: f32, odd_above: bool| {
            above.top + title_down(head - above.y() - part, odd_above, half_up)
        };
        let natural = self.natural.get();
        let holds = self.holds.unwrap_or_else(|| {
            let any = natural.width > 0.0 && natural.height > 0.0;
            DialogHolds {
                body_lines: any.into(),
                check_box: any,
                control: any,
            }
        });
        let title_x = if centres_text(look.text_align, holds) {
            let wide = title.size().width;
            let (before, after) = if look.rtl {
                (above.left + beside, above.right)
            } else {
                (above.left, above.right + beside)
            };
            // Beside the close button where the middle would lie under it.
            ((width - wide) / 2.0).min(width - after - wide).max(before)
        } else {
            across(above, title.size().width, true)
        };
        let title_at = Point::new(title_x, beside_top(title.size().height, true));
        let close_at = Point::new(
            across(above, close.size().width, false),
            beside_top(close.size().height, false),
        );
        let footer_width = footer.size().width;
        let footer_x = match look.button_align {
            Some(DialogButtonAlign::Start) => across(below, footer_width, true),
            Some(DialogButtonAlign::Center) => {
                below.left + ((width - below.x() - footer_width) / 2.0).max(0.0)
            }
            _ => across(below, footer_width, false),
        };
        let footer_at = Point::new(footer_x, height - foot + below.top);
        let footer = if look.rtl { mirrored(&footer) } else { footer };
        // Kirigami's half up where the theme states its placement (K269);
        // else the exact half, as iced's own containers centre.
        let kirigami = look.kirigami;
        let middle = |room: f32, panel: f32| {
            if kirigami {
                kirigami_middle(room - panel)
            } else {
                ((room - panel) / 2.0).max(0.0)
            }
        };
        layout::Node::with_children(
            Size::new(width, height),
            vec![
                body.move_to(Point::new(around.left, head + around.top)),
                title.move_to(title_at),
                footer.move_to(footer_at),
                close.move_to(close_at),
            ],
        )
        .move_to(Point::new(
            middle(room.width, width),
            middle(room.height, height),
        ))
    }

    /// Draws the panel at `panel` and the footer's fill in it.
    fn paint_panel(&self, renderer: &mut Renderer, panel: Layout<'_>) {
        let bounds = panel.bounds();
        paint_part(renderer, bounds, &self.look.panel);
        let row = self.look.button_row.as_ref().filter(|_| self.has_footer);
        if let (Some(row), Some(footer)) = (row, panel.children().nth(2)) {
            let has_header = self.has_title || self.has_close;
            let [_, _, below] = self.look.paddings.laid(has_header, true);
            let within = within_line(bounds, self.look.paddings.line);
            let top = footer.bounds().y - below.top;
            let inside = Rectangle {
                y: top,
                height: within.y + within.height - top,
                ..within
            };
            if inside.width > 0.0 && inside.height > 0.0 {
                paint_part(renderer, inside, row);
            }
        }
    }

    /// The lines of `panel`, whose content's tree is `body_tree`: under the
    /// header and in the footer's first rows while the content scrolls, on
    /// the last rows above the footer alone while more of it lies below, or
    /// in the footer's first rows alone always ([`DialogLook::area_lines`]);
    /// with the footer's the place of the shade above it
    /// ([`DialogLook::area_line_shade`]).
    fn area_lines(
        &self,
        panel: Layout<'_>,
        body_tree: Option<&Tree>,
    ) -> Vec<(Rectangle, Color, Option<Rectangle>)> {
        let mut parts = panel.children();
        let (Some((width, color)), Some(body), Some(footer)) =
            (self.look.area_line, parts.next(), parts.nth(1))
        else {
            return Vec::new();
        };
        let always = self.look.area_lines == Some(DialogAreaLinePlacement::FooterAlways);
        let over_more = self.look.area_lines == Some(DialogAreaLinePlacement::FooterOverMore);
        let is_drawn = always
            || beyond(body).is_some_and(|beyond| {
                // iced moves the content by whole pixels: up to half a one is
                // left below its end.
                let more = |scrolled: Vector| beyond - scrolled.y > 0.5;
                !over_more || body_tree.and_then(offset_of).is_some_and(more)
            });
        if !is_drawn {
            return Vec::new();
        }
        let has_header = self.has_title || self.has_close;
        let [_, around, below] = self.look.paddings.laid(has_header, self.has_footer);
        let within = within_line(panel.bounds(), self.look.paddings.line);
        let body = body.bounds();
        let line = |y: f32| Rectangle {
            y,
            width: within.width.max(0.0),
            height: width,
            ..within
        };
        let under =
            (has_header && !over_more && !always).then(|| line(body.y - around.top - width));
        let rise = if over_more { width } else { 0.0 };
        let over = (self.has_footer).then(|| line(footer.bounds().y - below.top - rise));
        let shade = |line: Rectangle| {
            (self.look.area_line_shade).map(|height| Rectangle {
                y: line.y - height,
                height,
                ..line
            })
        };
        (under.into_iter().map(|line| (line, color, None)))
            .chain(over.map(|line| (line, color, shade(line))))
            .collect()
    }
}

/// The shade in `bounds`: `color` at its foot, running out to nothing at its
/// top, in a layer of its own over the one the content scrolls in.
fn paint_shade(renderer: &mut impl renderer::Renderer, bounds: Rectangle, color: Color) {
    let shade = gradient::Linear::new(iced_core::Radians(0.0))
        .add_stop(0.0, color)
        .add_stop(1.0, Color { a: 0.0, ..color });
    let quad = Quad {
        bounds,
        ..Quad::default()
    };
    renderer.with_layer(bounds, |renderer| renderer.fill_quad(quad, shade));
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Dialog<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            id: self.id.clone(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        if let Some((state, _, panel)) = split(tree) {
            state.answered = false;
            if state.id != self.id {
                state.id.clone_from(&self.id);
                state.is_another = true;
                state.pressed_outside = false;
                for (tree, part) in panel.iter_mut().zip(self.parts.iter().skip(1)) {
                    *tree = Tree::new(part);
                }
            }
        }
        // The close button's keeps what it holds until `make_close`.
        let [parts @ .., _] = &self.parts;
        for (tree, part) in tree.children.iter_mut().zip(parts) {
            tree.diff(part);
        }
    }

    fn size(&self) -> Size<Length> {
        let [base, ..] = &self.parts;
        base.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        let [base, ..] = &self.parts;
        base.as_widget().size_hint()
    }

    /// The base, and over it the panel while the dialog is there, then as
    /// large as the room, the window's, whatever the base takes of it. The
    /// focus goes from one to the other here, as this follows every view and
    /// the frame the dialog is gone with.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some((state, base_tree, trees)) = split(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let shown = self.is_shown(state);
        let [base, ..] = &mut self.parts;
        let base = base.as_widget_mut();
        let base_node = base.layout(base_tree, renderer, limits);
        let whole_room = {
            let (own, room) = (base_node.size(), limits.max());
            let whole = |own: f32, room: f32| if room.is_finite() { room } else { own };
            Size::new(whole(own.width, room.width), whole(own.height, room.height))
        };
        let size = if shown { whole_room } else { base_node.size() };
        let covers = std::mem::replace(&mut state.covers, shown);
        if covers || shown {
            let at = Layout::new(&base_node);
            let stops =
                focus::stops(|op| crate::scale::operate_on(base, base_tree, at, renderer, op));
            let is_held = focus::is_held(&stops);
            if shown {
                // A control that had the focus as the dialog came, or that
                // another dialog under this one gave it back to since.
                if self.look.holds_focus() && (!covers || is_held) {
                    state.owed = Owed::of(&stops);
                }
                if is_held {
                    focus::focus(None, |op| {
                        crate::scale::operate_on(base, base_tree, at, renderer, op);
                    });
                }
            } else {
                let to = (state.owed.take()).and_then(|owed| owed.place(&stops));
                if !is_held {
                    focus::focus(to, |op| {
                        crate::scale::operate_on(base, base_tree, at, renderer, op);
                    });
                }
            }
        }
        let was_open = std::mem::replace(&mut state.open, self.open);
        if self.open && !was_open {
            state.pressed_outside = false;
            state.taken.set(false);
        }
        if !shown {
            // A dialog gone at once, with no exit motion to lay its panel
            // through, still keeps where the focus goes back to (K939).
            if was_open && !self.open && self.look.is_kirigami() {
                if let Some(tree) = trees.last_mut() {
                    self.make_close(tree);
                }
                let panel = self.panel(trees, renderer, whole_room);
                state.held = None;
                state.reopen = self.reopen_of(trees, Layout::new(&panel), renderer);
            }
            for (tree, part) in trees.iter_mut().zip(self.parts.iter().skip(1)) {
                *tree = Tree::new(part);
            }
            return layout::Node::with_children(size, vec![base_node]);
        }
        if let Some(tree) = trees.last_mut() {
            self.make_close(tree);
        }
        let panel = self.panel(trees, renderer, size);
        let order = self.look.tab_order();
        let [_, parts @ ..] = &mut self.parts;
        let at = Layout::new(&panel);
        if self.open {
            let is_another = std::mem::take(&mut state.is_another);
            if is_another {
                state.reopen = None;
            }
            let opens = is_another || !was_open;
            let before = state.held.take();
            let stops = focus::stops(|op| visit_in(order, parts, trees, at, renderer, op));
            state.held = Held::of(&stops);
            let reopen = if self.look.is_kirigami() && opens {
                state.reopen.take()
            } else {
                None
            };
            // An application's operation comes after this, so that the focus
            // it sets as the dialog opens stays.
            let first = if self.look.is_qdialog() {
                focus::first(&stops)
            } else if let Some(Reopen::Control(owed)) = &reopen {
                owed.place(&stops)
            } else {
                None
            };
            let to_footer = reopen == Some(Reopen::Footer);
            if (first.is_some() || to_footer)
                && state.held.is_none()
                && (opens || before.is_some_and(|held| held.is_gone(&stops)))
            {
                if to_footer {
                    focus::focus_footer(|op| visit_in(order, parts, trees, at, renderer, op));
                } else {
                    focus::focus(first, |op| visit_in(order, parts, trees, at, renderer, op));
                }
                let stops = focus::stops(|op| visit_in(order, parts, trees, at, renderer, op));
                state.held = Held::of(&stops);
            }
        } else if was_open {
            state.held = None;
            if self.look.is_kirigami() {
                state.reopen = self.reopen_of(trees, at, renderer);
            }
            let [_, parts @ ..] = &mut self.parts;
            focus::focus(None, |op| visit_in(order, parts, trees, at, renderer, op));
        }
        layout::Node::with_children(size, vec![base_node, panel])
    }

    /// The base alone while there is no dialog. While there is, the panel,
    /// and the base under it out of the operation's reach but for what it
    /// shows: its controls take no focus, and while the dialog leaves they
    /// answer for the focus one of them is about to get back.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some((state, base_tree, trees)) = split(tree) else {
            return;
        };
        let mut layouts = layout.children();
        let Some(at) = layouts.next() else {
            return;
        };
        let order = self.look.tab_order();
        let [base, parts @ ..] = &mut self.parts;
        let base = base.as_widget_mut();
        let Some(panel) = layouts.next() else {
            base.operate(base_tree, at, renderer, operation);
            return;
        };
        if self.open && self.look.holds_focus() {
            Covered::run(operation, |op| base.operate(base_tree, at, renderer, op));
            operation.container(self.id.as_ref(), panel.bounds());
            let stops = focus::stops(|op| visit_in(order, parts, trees, panel, renderer, op));
            let mut ends = Ends::of(&stops);
            operation.traverse(&mut |op| {
                ends.run(op, panel.bounds(), |op| {
                    visit_in(order, parts, trees, panel, renderer, op);
                });
            });
            if let Some(to) = ends.given() {
                focus::focus(Some(to), |op| {
                    visit_in(order, parts, trees, panel, renderer, op);
                });
            }
        } else if self.open {
            Covered::run(operation, |op| base.operate(base_tree, at, renderer, op));
            operation.container(self.id.as_ref(), panel.bounds());
            operation.traverse(&mut |op| visit_in(order, parts, trees, panel, renderer, op));
        } else {
            Covered::run_owed(operation, &mut state.owed, |op| {
                base.operate(base_tree, at, renderer, op);
            });
            Covered::run(operation, |op| {
                visit_in(order, parts, trees, panel, renderer, op);
            });
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        use keyboard::key::Named;
        let Some((state, base_tree, trees)) = split(tree) else {
            return;
        };
        (state.appear).update(self.open, &self.look.comings, event, shell);
        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let is_taken = is_press && state.taken.take();
        let progress = self.progress(state);
        let mut layouts = layout.children();
        let Some(at) = layouts.next() else {
            return;
        };
        let [base, parts @ ..] = &mut self.parts;
        let base = base.as_widget_mut();
        let Some(panel) = layouts.next() else {
            base.update(
                base_tree, event, at, cursor, renderer, clipboard, shell, viewport,
            );
            return;
        };

        // The base still has its frames, and learns of the keys and buttons
        // let go that went down before the dialog, and of the end of a text
        // an input method was composing in it.
        let is_window = matches!(event, Event::Window(_));
        if is_window
            || matches!(
                event,
                Event::InputMethod(input_method::Event::Closed)
                    | Event::Keyboard(keyboard::Event::ModifiersChanged(_))
                    | Event::Mouse(mouse::Event::ButtonReleased(_))
                    | Event::Touch(touch::Event::FingerLifted { .. })
                    | Event::Touch(touch::Event::FingerLost { .. })
            )
        {
            let nowhere = mouse::Cursor::Unavailable;
            base.update(
                base_tree, event, at, nowhere, renderer, clipboard, shell, viewport,
            );
        }

        if !is_window && (!self.open || state.answered) {
            return;
        }
        let order = self.look.tab_order();
        let enter = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Enter),
                location,
                modifiers,
                ..
            }) if !shell.is_event_captured() => Some((*location, *modifiers)),
            _ => None,
        };
        // Ctrl+Return is Qt's shortcut of the default button, which no
        // control sees first (K585).
        if let Some((location, modifiers)) = enter
            && self.look.is_qdialog()
            && !matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
            )
            && modifiers == keyboard::Modifiers::CTRL
            && location != keyboard::Location::Numpad
            && focus::accept(|op| visit_in(order, parts, trees, panel, renderer, op))
        {
            state.answered = true;
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        // Under Kirigami's rule Return and the keypad's Enter, Ctrl, Shift
        // or Alt with either too, press no button the focus is on (K234,
        // K377, K940; K1012 Shift and Alt).
        if let Some((_, modifiers)) = enter
            && self.look.is_kirigami()
            && [
                keyboard::Modifiers::empty(),
                keyboard::Modifiers::CTRL,
                keyboard::Modifiers::SHIFT,
                keyboard::Modifiers::ALT,
            ]
            .contains(&modifiers)
            && focus::is_button_held(&focus::stops(|op| {
                visit_in(order, parts, trees, panel, renderer, op);
            }))
        {
            shell.capture_event();
            return;
        }
        let stand = Stand::of(self.look.start, progress, panel.bounds());
        let cursor = if self.open {
            stand.cursor(cursor)
        } else {
            mouse::Cursor::Unavailable
        };
        let view = stand.view(viewport);
        let met = stand.event(event);
        for ((part, tree), layout) in parts.iter_mut().zip(&mut *trees).zip(panel.children()) {
            part.as_widget_mut().update(
                tree, &met, layout, cursor, renderer, clipboard, shell, &view,
            );
        }

        let is_outside = (cursor.position()).is_some_and(|point| !panel.bounds().contains(point));
        match event {
            _ if is_press => {
                state.pressed_outside = self.look.is_kirigami()
                    && is_outside
                    && !is_taken
                    && !shell.is_event_captured();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if std::mem::take(&mut state.pressed_outside)
                    && is_outside
                    && let Some(message) = &self.on_dismiss
                {
                    state.answered = true;
                    shell.publish(message.clone());
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed_outside = false,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                modifiers,
                location,
                repeat: false,
                ..
            }) if !shell.is_event_captured() => match key {
                Named::Escape if modifiers.is_empty() && self.look.holds_focus() => {
                    if let Some(message) = &self.on_dismiss {
                        state.answered = true;
                        shell.publish(message.clone());
                        shell.capture_event();
                    }
                }
                // Ctrl+keypad Enter goes to the control first, then presses
                // the default button as Enter does (K585).
                Named::Enter
                    if self.look.is_qdialog()
                        && (modifiers.is_empty()
                            || (*modifiers == keyboard::Modifiers::CTRL
                                && *location == keyboard::Location::Numpad))
                        && focus::accept(|op| {
                            visit_in(order, parts, trees, panel, renderer, op);
                        }) =>
                {
                    state.answered = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
                Named::ArrowLeft | Named::ArrowRight | Named::ArrowUp | Named::ArrowDown
                    if modifiers.is_empty() =>
                {
                    let stops =
                        focus::stops(|op| visit_in(order, parts, trees, panel, renderer, op));
                    let footer = focus::stops(|op| {
                        visit_in([FOOTER], parts, trees, panel, renderer, op);
                    })
                    .len();
                    if let Some((from, to)) = self.look.arrowed(*key, &stops, footer) {
                        if to != from {
                            focus::focus(Some(focus::at(to)), |op| {
                                visit_in(order, parts, trees, panel, renderer, op);
                            });
                            shell.request_redraw();
                        }
                        shell.capture_event();
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut layouts = layout.children();
        let (Some(state), Some((base_tree, trees)), Some(at)) = (
            state_of::<State>(tree),
            tree.children.split_first(),
            layouts.next(),
        ) else {
            return;
        };
        let [base, parts @ ..] = &self.parts;
        let base = base.as_widget();
        let Some(panel) = layouts.next() else {
            base.draw(base_tree, renderer, theme, style, at, cursor, viewport);
            return;
        };
        let nowhere = mouse::Cursor::Unavailable;
        base.draw(base_tree, renderer, theme, style, at, nowhere, viewport);

        let covered = layout.bounds();
        let Some(clip) = covered.intersection(viewport) else {
            return;
        };
        let bounds = panel.bounds();
        let stand = Stand::of(self.look.start, self.progress(state), bounds);
        let cursor = if self.open {
            stand.cursor(cursor)
        } else {
            nowhere
        };
        let view = stand.drawn_view(viewport);
        renderer.with_layer(clip, |renderer| {
            let fill = |renderer: &mut Renderer, bounds: Rectangle, color: Color| {
                let quad = Quad {
                    bounds,
                    ..Quad::default()
                };
                renderer.fill_quad(quad, ink(color));
            };
            if let Some(scrim) = self.look.scrim {
                let share = state.appear.scrim(self.open, &self.look.comings);
                with_opacity(share, || fill(renderer, covered, scrim));
            }
            with_opacity(self.opacity(state), || {
                stand.draw(renderer, |renderer| {
                    // Kirigami's panel, an item of Qt Quick's scene graph,
                    // where the theme states its placement (K412, K269 (3)).
                    if self.look.kirigami {
                        crate::scale::with_scene_graph(|| {
                            self.paint_panel(renderer, panel);
                        });
                    } else {
                        self.paint_panel(renderer, panel);
                    }
                    // A `QDialog`'s own paint: the line on its row 0, under
                    // its children (K950); on a rounded panel, between its
                    // top corners' arcs.
                    let [left, right, ..] = self.look.panel.radii();
                    let straight = Rectangle {
                        x: bounds.x + left.max(0.0),
                        width: bounds.width - left.max(0.0) - right.max(0.0),
                        ..bounds
                    };
                    if let Some((placement, width, color)) = self.look.top_line
                        && let Some(line) =
                            super::main_window::tools_line_at(bounds, placement, None, width)
                        && let Some(line) = line.intersection(&straight)
                    {
                        fill(renderer, line, color);
                    }
                    let style = renderer::Style {
                        text_color: ink(self.look.panel.text.unwrap_or(style.text_color)),
                    };
                    for ((part, tree), layout) in parts.iter().zip(trees).zip(panel.children()) {
                        part.as_widget()
                            .draw(tree, renderer, theme, &style, layout, cursor, &view);
                    }
                    for (line, color, shade) in self.area_lines(panel, trees.first()) {
                        fill(renderer, line, color);
                        if let Some(bounds) = shade {
                            paint_shade(renderer, bounds, ink(color));
                        }
                    }
                });
            });
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let mut layouts = layout.children();
        let (Some(state), Some((base_tree, trees)), Some(at)) = (
            state_of::<State>(tree),
            tree.children.split_first(),
            layouts.next(),
        ) else {
            return mouse::Interaction::default();
        };
        let [base, parts @ ..] = &self.parts;
        let Some(panel) = layouts.next() else {
            let base = base.as_widget();
            return base.mouse_interaction(base_tree, at, cursor, viewport, renderer);
        };
        let stand = Stand::of(self.look.start, self.progress(state), panel.bounds());
        let (cursor, view) = (stand.cursor(cursor), stand.view(viewport));
        (parts.iter().zip(trees).zip(panel.children()))
            .filter(|_| self.open)
            .map(|((part, tree), layout)| {
                part.as_widget()
                    .mouse_interaction(tree, layout, cursor, &view, renderer)
            })
            .fold(mouse::Interaction::Idle, Ord::max)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let (state, base_tree, trees) = split(tree)?;
        let progress = self.progress(state);
        let mut layouts = layout.children();
        let at = layouts.next()?;
        let [base, parts @ ..] = &mut self.parts;
        let Some(panel) = layouts.next() else {
            let base = base.as_widget_mut();
            return base.overlay(base_tree, at, renderer, viewport, translation);
        };
        if !self.open {
            return None;
        }
        let stand = Stand::of(self.look.start, progress, panel.bounds());
        let shift = stand.shift();
        let translation = Vector::new(translation.x + shift.x, translation.y + shift.y);
        let overlays: Vec<_> = (parts.iter_mut().zip(trees).zip(panel.children()))
            .filter_map(|((part, tree), layout)| {
                part.as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        if overlays.is_empty() {
            return None;
        }
        let group = overlay::Group::with_children(overlays).overlay();
        Some(Within::over(group, Rc::clone(&state.taken)))
    }
}

impl<'a, Message, Renderer> From<Dialog<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn from(dialog: Dialog<'a, Message, Renderer>) -> Self {
        Element::new(dialog)
    }
}
