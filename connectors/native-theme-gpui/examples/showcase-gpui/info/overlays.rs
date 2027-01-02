//! What the Overlays page's widgets report about themselves (showcase-app spec §3.4).

use gpui_component::theme::Theme;
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
use native_theme_gpui::{fill_of, text_color_of};
#[cfg(not(feature = "widgets"))]
use native_theme_gpui::{state_fill_of, state_text_color_of};

#[cfg(not(feature = "widgets"))]
use super::chrome::{HoverText, hovered_menu_edge_unmapped, pressed_menu_edge};
#[cfg(feature = "widgets")]
use super::icon_color_of;
#[cfg(not(feature = "widgets"))]
use super::state_stroke_color_of;
use super::{
    WidgetInfo, buttons,
    chrome::{ThemedEntrance, dialog_surface, popup_menu, sheet_surface},
    claim, edge_claim, px_text, stated_claim, stroke_color_of, stroke_width_of,
};
use crate::demo::{ButtonKind, ButtonState, Overlay, SAMPLE_MENU, SAMPLE_SUBMENU, SheetSide};
#[cfg(not(feature = "widgets"))]
use crate::demo::{FrameFrom, MenuRowsLook, MenuRowsParts};
use crate::support::SampleIcon;
#[cfg(not(feature = "widgets"))]
use crate::support::{drawn_fill, drawn_state_fill};

/// The page's Button that opens `overlay`, refined by `geometry::button`
/// from `native` where given; its geometry line is recorded by
/// `native_info` where `demo::overlay_button` applies the builder.
pub fn trigger(
    t: &Theme,
    overlay: Overlay,
    kind: ButtonKind,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    buttons::button(
        t,
        kind,
        ButtonState::Idle,
        false,
        false,
        None,
        native,
    )
    .instance(
        "opens",
        match overlay {
            Overlay::Dialog if cfg!(feature = "widgets") => {
                "the Dialog, through widgets::open_dialog (native-theme-gpui/widgets/overlay.rs, open_dialog), which reports itself once open"
            }
            Overlay::Sheet(side) if cfg!(feature = "widgets") => match side {
                SheetSide::Right => {
                    "a Sheet at the window's right edge, through widgets::open_sheet with Placement::Right (native-theme-gpui/widgets/overlay/sheet.rs, open_sheet), which reports itself once open"
                }
                SheetSide::Bottom => {
                    "a Sheet at the window's bottom edge, through widgets::open_sheet with Placement::Bottom (native-theme-gpui/widgets/overlay/sheet.rs, open_sheet), which reports itself once open"
                }
            },
            Overlay::Dialog => {
                "the Dialog, through WindowExt::open_dialog (window_ext.rs, WindowExt::open_dialog), which reports itself once open"
            }
            Overlay::AlertDialog => ALERT_TRIGGER_OPENS,
            Overlay::Sheet(SheetSide::Right) => {
                "a Sheet at the window's right edge, through WindowExt::open_sheet (window_ext.rs, WindowExt::open_sheet), which reports itself once open"
            }
            Overlay::Sheet(SheetSide::Bottom) => {
                "a Sheet at the window's bottom edge, through WindowExt::open_sheet_at with Placement::Bottom (window_ext.rs, WindowExt::open_sheet_at), which reports itself once open"
            }
        },
    )
}

/// What the page's Discard changes… Button opens, the theme-drawn one's and
/// gpui-component's.
pub const ALERT_TRIGGER_OPENS: &str = "the AlertDialog, through WindowExt::open_alert_dialog (window_ext.rs, WindowExt::open_alert_dialog), which reports itself once open; the heading above names the last answer";

/// A Dialog's corners: `radius_lg` from upstream, which `geometry::dialog`
/// replaces where `styled`.
fn dialog_corners(info: WidgetInfo, t: &Theme, styled: bool) -> WidgetInfo {
    if styled {
        info.not_themeable(
            "corner radius",
            "dialog.panel.corners, through geometry::dialog: upstream sets radius_lg, and the refinement replaces it (dialog/dialog.rs, Dialog::render)",
        )
    } else {
        info.config(
            "border-radius",
            format!("radius_lg: {}px", t.radius_lg.as_f32()),
        )
    }
}

/// The Dialog the page's Open Dialog Button opens, drawn while gpui's
/// `reduce_motion` is as given. `styled` is whether `geometry::dialog`
/// refined it from the installed 0.8.0 theme, which decides the corners, and
/// `described` whether `geometry::dialog_description` did, which decides the
/// description's colour. Its
/// geometry lines are recorded where `demo::confirm_dialog` applies the
/// builders; `entrance` as `chrome::dialog_surface`'s.
pub fn dialog(
    t: &Theme,
    reduce_motion: bool,
    entrance: ThemedEntrance,
    styled: bool,
    described: bool,
    icon: &SampleIcon,
) -> WidgetInfo {
    let info = dialog_surface(
        WidgetInfo::new("Dialog").variant("Confirm Action"),
        t,
        reduce_motion,
        entrance,
        styled,
        true,
        "the title, the content and the footer",
    );
    // geometry::dialog_description paints the text with dialog.body's
    // colour, which no ThemeColor field holds, over upstream's.
    let info = if described {
        info
    } else {
        info.color(claim(
            "description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/dialog/description.rs:50",
        ))
    };
    dialog_corners(info, t, styled)
        .not_themeable(
            "text",
            "none set: the body inherits the window's text colour, and only the description is recoloured (dialog/description.rs, DialogDescription::render)",
        )
        .instance(
            "content",
            if icon.shown() {
                "the icon beside a DialogDescription reading This cannot be undone."
            } else {
                "a DialogDescription reading This cannot be undone."
            },
        )
        .instance("icon", icon.note("the content is the description alone"))
        .instance(
            "footer",
            "a DialogClose holding a Default Button reading Close, which reports itself: DialogClose makes it dispatch Cancel, which closes the Dialog (dialog/footer.rs, DialogClose::trigger)",
        )
        .instance(
            "closes",
            "from its Close Button or the close button in its corner, on Escape, or on a click on the backdrop 34px or more below the window's top -- TITLE_BAR_HEIGHT, whether or not a title bar is drawn there (title_bar.rs:21; dialog/dialog.rs:850; gpui-base/dialog.rs:778). Under client-side decorations upstream anchors the dialog's host and backdrop inside window_paddings, the inset of the client decoration's shadow (gpui-component/dialog/dialog.rs:838-844)",
        )
        .instance(
            "focus",
            "after the Dialog's first frame upstream moves the focus to its first tab stop unless the application focused something itself, and gives the focus back on close only if nothing else took it (gpui-component/root.rs, schedule_initial_focus)",
        )
        .instance(
            "name",
            "upstream names a dialog for assistive technology from a plain-text title (gpui-component/dialog/dialog.rs, Dialog::title); the showcase's titles are elements, which carry their Widget Info, so its dialogs have no such name",
        )
}

/// The Button in the footer of the page's Dialog, which closes it, refined by
/// `geometry::button` from `native` where given; its geometry line is
/// recorded where `demo::confirm_dialog` makes the refinement.
#[cfg(not(feature = "widgets"))]
pub fn dialog_close(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    buttons::button(
        t,
        ButtonKind::Default,
        ButtonState::Idle,
        false,
        false,
        None,
        native,
    )
    .instance(
        "closes",
        "the Dialog it is in: DialogClose builds it and makes a click dispatch Cancel on the Dialog (dialog/footer.rs, DialogClose::trigger)",
    )
}

/// The AlertDialog the page's Discard changes… Button opens, drawn while
/// gpui's `reduce_motion` is as given, showing `icon` of the chosen icon
/// theme; `styled` and `entrance` as `dialog`'s. Its geometry lines are
/// recorded where `demo::alert_dialog` applies the builders.
pub fn alert_dialog(
    t: &Theme,
    reduce_motion: bool,
    entrance: ThemedEntrance,
    styled: bool,
    icon: &SampleIcon,
) -> WidgetInfo {
    dialog_corners(
        dialog_surface(
            WidgetInfo::new("AlertDialog"),
            t,
            reduce_motion,
            entrance,
            styled,
            false,
            if icon.shown() {
                "the icon, the title and the description"
            } else {
                "the title and the description"
            },
        ),
        t,
        styled,
    )
    .color(claim(
        "description",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/dialog/description.rs:50",
    ))
    .not_themeable(
        "surface",
        if styled {
            "an AlertDialog reads no theme field of its own (dialog/alert_dialog.rs): it is a Dialog, which geometry::dialog fills with dialog.panel.fill"
        } else {
            "an AlertDialog reads no theme field of its own (dialog/alert_dialog.rs): it is a Dialog, so its fill is background and not the popover colour the panel had claimed"
        },
    )
    .not_themeable(
        "footer",
        "right-aligned (dialog/footer.rs, DialogFooter::render justify_end), and the page's own: one upstream builds from button_props holds its own Buttons, 28px high, which no theme reaches (dialog/alert_dialog.rs, AlertDialog::build_surface)",
    )
    .not_themeable(
        "dismissal",
        "no backdrop close by design (dialog/alert_dialog.rs, AlertDialog::overlay_closable, deprecated)",
    )
    .instance(
        "title and description",
        "upstream's DialogTitle and DialogDescription, built around the text the showcase passes in (dialog/alert_dialog.rs, AlertDialog::build_surface). The showcase refines neither, so the platform's dialog fonts do not reach them",
    )
    .instance(
        "buttons",
        "Keep, the standard Button, and Discard, the destructive one, the page's own through AlertDialog::footer, which report themselves and run the alert's Cancel and Confirm. Enter presses the focused button, Keep as the alert opens, its first tab stop, and Escape cancels",
    )
    .instance(
        "icon",
        icon.note("the AlertDialog is given none, and shows none: it draws an icon only where it is given one (dialog/alert_dialog.rs, AlertDialog::icon)"),
    )
    .instance(
        "focus",
        "after the AlertDialog's first frame upstream moves the focus to its first tab stop unless the application focused something itself, and gives the focus back on close only if nothing else took it (gpui-component/root.rs, schedule_initial_focus)",
    )
    .instance(
        "name",
        "to a screen reader, its title, which is plain text and so reports nothing here: upstream names a dialog from no other (gpui-component/dialog/alert_dialog.rs, AlertDialog::title)",
    )
}

/// The Sheet at the window's `side` edge that the page opens, drawn while
/// gpui's `reduce_motion` is as given; its info target is its title.
pub fn sheet(t: &Theme, side: SheetSide, reduce_motion: bool) -> WidgetInfo {
    sheet_surface(
        WidgetInfo::new("Sheet").variant(side.name()),
        t,
        side,
        reduce_motion,
        "the rest of the surface",
    )
    .instance(
        "size",
        match side {
            SheetSide::Right => {
                "upstream's 350px default, as its width (gpui-component/sheet.rs, Sheet::new): the model states no sheet, and the showcase sets no size of its own"
            }
            SheetSide::Bottom => {
                "upstream's 350px default, as its height (gpui-component/sheet.rs, Sheet::new): the model states no sheet, and the showcase sets no size of its own"
            }
        },
    )
    .instance(
        "closes",
        "from its close button, on Escape, or on a click on the backdrop (gpui-component/sheet.rs, Sheet::render)",
    )
}

/// What a surface `popover_style` paints -- a HoverCard's, and a Popover's
/// where gpui-component's look is drawn -- and the showcase's own muted line
/// on it. `native` is the installed 0.8.0 theme `geometry::popover` refined
/// it from, where it applies: the refinement replaces the corners and draws
/// the popover's edge.
fn popover_surface(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = info
        .color(claim(
            "bg",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .color(claim(
            "text",
            "popover_foreground",
            t.popover_foreground,
            "gpui-component/styled.rs:325",
        ))
        // POPOVER_RING_INK, a literal 0.1 (gpui-component/styled.rs:39).
        .color(claim(
            "edge ring, at 10%",
            "foreground",
            t.foreground.alpha(0.1),
            "gpui-component/styled.rs:155",
        ))
        .color(claim(
            "secondary text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ));
    match native {
        Some(r) => {
            let width = stroke_width_of(&r.popover.panel);
            let info = info.not_themeable(
                "corner radius",
                "popover.panel.corners, through geometry::popover: popover_style sets the theme radius, and the refinement, applied after it, replaces it (gpui-component/styled.rs, popover_style)",
            ).colors(edge_claim(
                "edge",
                "popover.panel.stroke.color",
                stroke_color_of(&r.popover.panel),
                width,
                "showcase",
            ));
            match width.filter(|width| *width > 0.0) {
                Some(width) => info.config(
                    "edge",
                    format!(
                        "popover.panel.stroke.color at popover.panel.stroke.width, {}px, through geometry::popover: popover_style draws no border, so the refinement's lies inside its edge ring, which stays (gpui-component/styled.rs, popover_style)",
                        px_text(width)
                    ),
                ),
                None => info.config(
                    "edge",
                    "none of the theme's: popover.panel's stroke is stated as none, 0 wide, so geometry::popover draws no border, and the edge is popover_style's ring alone (gpui-component/styled.rs, popover_style)",
                ),
            }
        }
        None => info.config("border-radius", format!("radius: {}px", t.radius.as_f32())),
    }
}

/// The page's Popover, `widgets::Popover`, whose trigger and content both
/// report it. `native` is the installed 0.8.0 theme.
#[cfg(feature = "widgets")]
pub fn popover(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let drawn = native.filter(|r| {
        native_theme_gpui::widgets::PartFrame::new(&r.popover.panel, "popover.panel").is_ok()
            && fill_of(&r.popover.arrow, "popover.arrow.fill").is_ok()
    });
    let info = match drawn {
        Some(r) => drawn_popover(t, r),
        None => popover_surface(WidgetInfo::new("Popover"), t, None).config(
            "drawn by",
            "native_theme_gpui::widgets::Popover with gpui-component's look, popover_style and 0.75rem of padding, 0.25rem from its trigger and without an arrow: no native theme is installed, or it states popover.panel or popover.arrow in a form gpui cannot draw (native-theme-gpui/widgets/popover.rs, surface)",
        ),
    };
    info.instance(
            "trigger",
            "any Selectable element through Popover::trigger, or one built through Popover::trigger_with: here a Default Button reading Click for Popover, which reports the Popover and is drawn selected while it is open (native-theme-gpui/widgets/popover.rs, trigger_with). Its own colours are a Default Button's, which the Buttons page's Default Button states",
        )
        .instance(
            "anchor",
            "Anchor::TopLeft, under the trigger from its start, unless Popover::anchor picks another; where the window has no room on that side and has it on the other, it opens there, and where it has room on neither it is pushed back into the window over its trigger, without an arrow (native-theme-gpui/widgets/popover/side.rs, Sided)",
        )
        .instance(
            "opens",
            "on a click on the trigger; a press outside it or Escape closes it, and the focus goes back to where it was (gpui-base/popover.rs, PopoverState)",
        )
        .instance(
            "content",
            "a title in the surface's text colour over a line in muted_foreground, set by this showcase on its own content rather than by the widget",
        )
        .instance(
            "unreported",
            "the surface's padding and its arrow show no info of their own: the widget builds the surface around the content the showcase passes in, so only the trigger and the content report",
        )
}

/// The colours and the lines of the page's Popover as `widgets::Popover`
/// draws it under `r`.
#[cfg(feature = "widgets")]
fn drawn_popover(t: &Theme, r: &NtTheme) -> WidgetInfo {
    let info = super::unstated_shadow(
        WidgetInfo::new("Popover"),
        &r.popover.panel,
        "popover.panel",
        "popover_shadow, two layers",
    )
    .colors(stated_claim(
        "fill",
        "popover.panel.fill",
        fill_of(&r.popover.panel, "popover.panel.fill"),
        "showcase",
    ))
    .colors(edge_claim(
        "edge",
        "popover.panel.stroke.color",
        stroke_color_of(&r.popover.panel),
        stroke_width_of(&r.popover.panel),
        "showcase",
    ));
    let info = match text_color_of(&r.popover.text) {
        Some(_) => info.colors(stated_claim(
            "text",
            "popover.text.color",
            text_color_of(&r.popover.text),
            "showcase",
        )),
        None => info.color(claim(
            "text",
            "popover_foreground",
            t.popover_foreground,
            "showcase",
        )),
    };
    let info = info
        .color(claim(
            "secondary text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .config("drawn by", "native_theme_gpui::widgets::Popover, on gpui-base's popover: popover.panel with the shadows it states and popover.text in it (native-theme-gpui/widgets/popover.rs, PopoverLook)")
    .config("text font", super::drawn_font(&r.popover.text, super::LINE_AT_THE_MULTIPLIER))
    .config(
        "motion",
        format!(
            "in: {}, popover.panel.transition; out: {}, popover.exit_transition; both at once under reduced motion; {} (native-theme-gpui/widgets/popover.rs, PopoverLook)",
            over_text(r, "popover.panel.transition", r.popover.panel.transition),
            over_text(r, "popover.exit_transition", r.popover.exit_transition),
            match r.popover.entrance_scale {
                Some(scale) if scale != 1.0 => format!(
                    "not drawn: its growth from {} of its size, popover.entrance_scale, as gpui scales no text (gpui/window.rs, paint_glyph)",
                    px_text(scale)
                ),
                _ => "at its full size, as the theme has it".to_string(),
            },
        ),
    );
    let sized = |side: Option<f32>| side.filter(|side| side.is_finite() && *side > 0.0);
    let [base, depth] = r.popover.arrow.min_size.map(sized);
    let (Some(base), Some(depth)) = (base, depth) else {
        return info.config(
            "arrow",
            "none: the theme states no size of popover.arrow, and the panel opens 0.25rem from its trigger, as gpui-component's",
        );
    };
    let own = stated_claim(
        "arrow",
        "popover.arrow.fill",
        fill_of(&r.popover.arrow, "popover.arrow.fill"),
        "showcase",
    );
    let fill = match own.read {
        Ok(None) => stated_claim(
            "arrow",
            "popover.panel.fill",
            fill_of(&r.popover.panel, "popover.panel.fill"),
            "showcase",
        ),
        _ => own,
    };
    if matches!(fill.read, Ok(None)) {
        return info.config(
            "arrow",
            "none: the theme states a size of popover.arrow and no fill of it or of popover.panel, and the panel opens 0.25rem from its trigger, as gpui-component's (native-theme-gpui/widgets/popover.rs, Arrow)",
        );
    }
    info.colors(fill)
    .colors(edge_claim(
        "arrow's line",
        "popover.arrow.stroke.color",
        stroke_color_of(&r.popover.arrow),
        stroke_width_of(&r.popover.arrow),
        "showcase",
    ))
    .config(
        "arrow",
        format!(
            "{}px wide at the panel and {}px high, popover.arrow's least size, its tip on the trigger's edge at the trigger's middle, clear of the panel's round corners; in the panel's fill where popover.arrow states none (native-theme-gpui/widgets/popover.rs, Arrow)",
            px_text(base),
            px_text(depth),
        ),
    )
}

/// How `transition`, which `r` states at `home`, is played, for a surface's
/// motion line.
#[cfg(feature = "widgets")]
fn over_text(r: &NtTheme, home: &str, transition: Option<native_theme::Transition>) -> String {
    let refused = || {
        native_theme_gpui::widgets::transitions_unmapped(r)
            .iter()
            .any(|unmapped| unmapped.home() == home)
    };
    match transition {
        None => "at once, as the theme states none".to_string(),
        Some(transition) if transition.duration_ms == 0 => {
            "at once, as the theme states 0ms".to_string()
        }
        Some(_) if refused() => "at once, as the theme's curve cannot be drawn".to_string(),
        Some(transition) => format!("a fade over {}ms", transition.duration_ms),
    }
}

/// The page's Popover, whose trigger and content both report it. `native`
/// is the installed 0.8.0 theme `geometry::popover` refined it from, where
/// it applies; its geometry lines are recorded where `demo::popover`
/// applies the builders.
#[cfg(not(feature = "widgets"))]
pub fn popover(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = popover_surface(WidgetInfo::new("Popover"), t, native);
    let info = match native {
        Some(_) => info,
        None => info.not_themeable(
            "edge",
            "no border token: the surface is painted by popover_style, whose edge is a 1px shadow ring of foreground at low alpha. That is how the shadow shows through it; popover.panel.stroke.color reaches the surface only through geometry::popover (gpui-component/styled.rs, popover_style and popover_ring)",
        ),
    };
    info.instance(
            "trigger",
            "any Selectable element: here a Default Button reading Click for Popover, which reports the Popover and is drawn selected while it is open (gpui-component/popover.rs, Popover::trigger). Its own colours are a Default Button's, which the Buttons page's Default Button states",
        )
        .instance(
            "anchor",
            "Anchor::TopLeft unless Popover::anchor picks another of its eight points (gpui-component/popover.rs, Popover::anchor)",
        )
        .instance(
            "opens",
            "on a click on the trigger; a click outside closes it (gpui-component/popover.rs, Popover::overlay_closable)",
        )
        .instance(
            "content",
            "a title in the surface's text colour over a line in muted_foreground, set by this showcase on its own content rather than by the widget",
        )
        .instance(
            "unreported",
            "the surface's padding shows no info of its own: upstream builds the surface inline around the content the showcase passes in (gpui-component/popover.rs, Popover::render: popover_style and p_3 on the content's own v_flex), so only the trigger and the content report",
        )
}

/// The page's HoverCard, whose trigger and card both report it. `native`
/// is the installed 0.8.0 theme `geometry::popover` refined it from, where
/// it applies; its geometry lines are recorded where `demo::hover_card`
/// applies the builders and the spacing.
pub fn hover_card(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = popover_surface(WidgetInfo::new("HoverCard"), t, native);
    let info = match native {
        Some(_) => info,
        None => info.not_themeable(
            "edge",
            "no border: the card is Popover::render_popover_content, whose popover_style draws a shadow ring instead (gpui-component/popover.rs and styled.rs)",
        ),
    };
    info.not_themeable(
            "delays",
            "600ms to open and 300ms to close by default, which HoverCard::open_delay and close_delay replace (gpui-component/hover_card.rs, HoverCard::new)",
        )
        .instance(
            "trigger",
            "native_theme_gpui::variants::ghost_button, the flat button's native state colours and hovered outline, on a Button that reports the HoverCard. Its own colours are the Buttons page's Ghost Button's",
        )
        .instance(
            "anchor",
            "Anchor::TopCenter unless HoverCard::anchor picks another (gpui-component/hover_card.rs, HoverCard::new)",
        )
        .instance(
            "secondary text",
            "muted_foreground, set by this showcase on its own content rather than by the widget",
        )
        .instance(
            "unreported",
            "the card's own padding shows no info of its own: upstream builds the card around the content the showcase passes in (gpui-component/hover_card.rs, HoverCard::render), so only the trigger and the content report",
        )
}

/// What the page's two menus hold, as `SAMPLE_MENU` and `SAMPLE_SUBMENU`
/// list it, the danger item made by `danger_by`.
fn menu_items(danger_by: &str) -> String {
    let (first, last, danger) = SAMPLE_MENU;
    let (submenu, item) = SAMPLE_SUBMENU;
    format!(
        "{}, a separator, then {last} and {submenu}, which opens a menu of its own holding {item}, a second separator, then {danger}, a danger item ({danger_by}); each item runs gpui::NoAction, so choosing one only closes the menu",
        first.join(", ")
    )
}

/// What makes a `PopupMenu`'s danger item.
const POPUP_DANGER: &str = "gpui-component/menu/popup_menu.rs, PopupMenuItem::danger";

/// What the page's two menus paint for the arrow of their submenu and for
/// their danger item, `SAMPLE_MENU`'s third part, over what every
/// `PopupMenu` paints.
fn submenu_and_danger_item(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "submenu arrow",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/menu/popup_menu.rs:1861",
    ))
    .color(claim(
        "danger item text",
        "danger",
        t.danger,
        "gpui-component/menu/menu_item.rs:175",
    ))
    .color(claim(
        "danger item, hovered",
        "danger",
        t.danger.opacity(0.12),
        "gpui-component/menu/menu_item.rs:165",
    ))
    .not_themeable(
        "alphas",
        "the 12% of a danger item's fill, hovered or selected with the keyboard, under its text in danger, is an upstream literal over the theme's danger (gpui-component/menu/menu_item.rs, MenuItemElement::render)",
    )
}

/// The page's context menu, `native_theme_gpui::widgets::ContextMenuExt`'s,
/// which its area reports.
#[cfg(feature = "widgets")]
pub fn context_menu(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Context menu")
        .variant("native_theme_gpui::widgets::ContextMenuExt")
        .color(claim("area bg", "secondary", t.secondary, "showcase"))
        .color(claim(
            "area text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .color(claim("area frame", "border", t.border, "showcase"));
    super::chrome::widget_menu(info, t, native, true)
        .instance(
            "trigger",
            "right-click, at the pointer; Shift+F10 (ShowContextMenu) opens it at the top start corner of a trigger that holds the focus, and the showcase's area takes no focus (widgets/menu.rs, NativeContextMenu)",
        )
        .instance(
            "trait",
            "ContextMenuExt::native_context_menu, on any element (widgets/menu.rs, ContextMenuExt)",
        )
        .instance(
            "area",
            "the showcase's own frame, not a widget of gpui-component's: secondary, edged with Theme::border at the platform's border line width and rounded with Theme::radius",
        )
        .not_themeable(
            "area padding",
            format!(
                "{} inside the area, CONTEXT_AREA_PADDING, the showcase's own choice rather than a platform's, as the theme states no such area (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::CONTEXT_AREA_PADDING, t)
            ),
        )
        .instance(
            "opens",
            "where the theme states layout.popup_placement GlobalRounded (kde-breeze), below the pointer, its top-left corner there and its top-right corner right to left, above the pointer, its bottom there, where it does not fit below, slid to the window's edge with no margin, right to left at the left edge flipped to the pointer's right, on X11 at the pointer's place on the screen rounded (kde-more.md K701 to K703; widgets/popup.rs, QtPlaced::at_pointer); under another theme its top-left corner at the pointer, its top-right corner right to left, slid inside the window 8 px from its edges, as gpui-component's ContextMenu (widgets/menu.rs, at_point); a press outside it closes it, and where the theme states layout.context_menu_dismissal OutsidePressConsumed (kde-breeze) goes no further (K705, K706)",
        )
        .instance(
            "items",
            menu_items("native-theme-gpui/widgets/menu.rs, MenuItem::danger"),
        )
}

/// The page's ContextMenu, which its area reports.
#[cfg(not(feature = "widgets"))]
pub fn context_menu(t: &Theme, _: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("ContextMenu")
        .color(claim("area bg", "secondary", t.secondary, "showcase"))
        .color(claim(
            "area text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .color(claim("area frame", "border", t.border, "showcase"));
    submenu_and_danger_item(popup_menu(info, t), t)
        .not_themeable(
            "surface",
            "a ContextMenu is a PopupMenu wrapper and reads no theme field itself (menu/context_menu.rs)",
        )
        .instance(
            "trigger",
            "right-click (MouseButton::Right), or a long press on a touch screen (menu/context_menu.rs, open_menu); Shift+F10 also opens the menu of a trigger that holds the focus (gpui-component/menu/context_menu.rs, ShowContextMenu), and the showcase's area takes no focus, so the first two are its ways",
        )
        .instance(
            "trait",
            "ContextMenuExt, on any InteractiveElement + ParentElement + Styled (menu/context_menu.rs, ContextMenuExt)",
        )
        .instance(
            "area",
            "the showcase's own frame, not a widget of gpui-component's: secondary, edged with Theme::border at the platform's border line width and rounded with Theme::radius",
        )
        .not_themeable(
            "area padding",
            format!(
                "{} inside the area, CONTEXT_AREA_PADDING, the showcase's own choice rather than a platform's, as the theme states no such area (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::CONTEXT_AREA_PADDING, t)
            ),
        )
        .instance(
            "opens",
            "with its top-left corner at the pointer where the area was right-clicked (menu/context_menu.rs, ContextMenu)",
        )
        .instance("items", menu_items(POPUP_DANGER))
        .instance(
            "unreported",
            "the menu shows no info of its own: PopupMenu builds its items itself (menu/popup_menu.rs, PopupMenu::render_item) on a layer above the page, where nothing of the showcase's can wrap them, so the area reports the menu",
        )
}

/// The `PopupMenu` the page's Click for Menu Button opens, which the Button
/// reports. Its geometry line is recorded where `demo::dropdown_menu`
/// applies `geometry::button` to the Button.
pub fn dropdown_menu(t: &Theme) -> WidgetInfo {
    let info = dropdown_popup_menu(t);
    #[cfg(feature = "widgets")]
    let info = info.instance(
        "sample",
        "gpui-component's PopupMenu, as the Buttons page's DropdownButton opens, which an application still meets wherever another crate's API returns one (a TableDelegate's context menu, the dock's menus); the showcase's other menus are native_theme_gpui::widgets::Menu's",
    );
    info
}

/// [`dropdown_menu`]'s lines every build gives.
fn dropdown_popup_menu(t: &Theme) -> WidgetInfo {
    submenu_and_danger_item(
        popup_menu(
            WidgetInfo::new("PopupMenu").variant("Button::dropdown_menu"),
            t,
        ),
        t,
    )
    .instance(
        "trigger",
        "a Default Button reading Click for Menu, which reports the menu: a click opens it, anchored at its top-left corner (menu/dropdown_menu.rs, DropdownMenu::dropdown_menu), and the Button is drawn selected while it is open (gpui-component/popover.rs, Popover::trigger). Its own colours are a Default Button's, which the Buttons page's Default Button states",
    )
    .instance("items", menu_items(POPUP_DANGER))
    .instance(
        "unreported",
        "the menu shows no info of its own: PopupMenu builds its items itself (menu/popup_menu.rs, PopupMenu::render_item) on a layer above the page, where nothing of the showcase's can wrap them, so the Button reports the menu",
    )
}

/// The page's long menu of `rows` rows, `native_theme_gpui::widgets::Menu`'s
/// opened by the connector's `widgets::Button` (`demo::long_menu`), which
/// reports it, under the installed 0.8.0 theme `native`: the menu's look,
/// and its scrollers where the theme states `menu.interaction` `QMenu`.
#[cfg(feature = "widgets")]
pub fn long_menu(t: &Theme, native: Option<&NtTheme>, rows: usize) -> WidgetInfo {
    let info = super::chrome::widget_menu(
        WidgetInfo::new("Long menu").variant("native_theme_gpui::widgets::Button::menu"),
        t,
        native,
        false,
    );
    let qmenu = native.filter(|r| r.menu.interaction == Some(native_theme::MenuInteraction::QMenu));
    let info = match qmenu {
        Some(r) => {
            let height = match r.menu.scroller(WidgetState::NONE).min_size[1] {
                Some(height) => format!("{}px high, menu.scroller(NONE).min_size[1]", px_text(height)),
                None => "none: menu.scroller(NONE) states no height, so the menu scrolls in an area with scroll bars".to_string(),
            };
            info.colors(stated_claim(
                "scroller arrow",
                "menu.scroller_arrow(NONE).color",
                icon_color_of(&r.menu.scroller_arrow(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "scroller ground",
                "menu.scroller(NONE).fill",
                fill_of(&r.menu.scroller(WidgetState::NONE), "menu.scroller(NONE).fill"),
                "showcase",
            ))
            .config(
                "scrollers",
                format!("under menu.interaction QMenu (kde-more.md K823, K1005): a scroller at the top and one at the bottom of the rows, each {height}, over the rows' full width, the top one only once the rows are scrolled and the bottom one only while rows lie below; each covers the rows under it with menu.scroller's fill, else the panel's, the menu's ground, where that ground is opaque (else the menu scrolls in an area with scroll bars), and shows marks.arrow at menu.scroller_arrow's size and stroke where the three are stated, else gpui-component's chevron, pointing the way it scrolls (native-theme-gpui/widgets/menu.rs, ScrollersLook)"),
            )
            .config(
                "scrolling",
                "a menu higher than the window is cut to it, standing from its top and one pixel less high, where Qt's is cut to the screen; the pointer resting on a scroller scrolls a step each menu.scroll_step_ms (where the theme states none the menu has no scrollers), a step bringing the next hidden row's edge to the scroller's height from the menu's outer edge; a wheel notch scrolls a step; Down past the last row shown scrolls it into view, Up on the first row goes round to the last; Home and End go to the first and the last row; Page Down makes the row under the bottom scroller current and brings its top just under the top scroller, or to the menu's top edge where the rows were not scrolled yet, Page Up mirrors it, both clamped at the rows' ends, and with no current row neither does anything (kde-more.md K1005, K1090 to K1092; native-theme-gpui/widgets/menu.rs, ScrollersLook)",
            )
        }
        None => info.config(
            "scrolling",
            "the theme states no menu.interaction QMenu, so the menu has no scrollers: a menu higher than the window keeps gpui-component's margin from the window's edges, and its rows scroll within what is left, in an area with scroll bars (native-theme-gpui/widgets/menu.rs, VIEWPORT_MARGIN)",
        ),
    };
    let info = match native.map(|r| (r.menu.interaction, r.menu.page_scroll)) {
        Some((Some(native_theme::MenuInteraction::GtkPopoverMenu), Some(share))) => info.config(
            "page keys",
            format!("Page Up and Page Down scroll the menu by {} of its view, menu.page_scroll, its current row staying (native-theme-gpui/widgets/menu.rs, Menu::scrolled_by)", px_text(share)),
        ),
        _ => info,
    };
    info.instance(
        "trigger",
        "a native_theme_gpui::widgets::Button reading Long menu: a press opens the menu under it, and the Button stays down while the menu is open (native-theme-gpui/widgets/button.rs, Button::menu)",
    )
    .instance(
        "rows",
        format!("{rows}: Item 1 to Item {rows}, each running gpui::NoAction, more than the 720 px high window holds, as egui's showcase's long menu"),
    )
}

/// Without `widgets` the long menu is gpui-component's `PopupMenu`, which
/// its Button reports.
#[cfg(not(feature = "widgets"))]
pub fn long_menu(t: &Theme, _: Option<&NtTheme>, rows: usize) -> WidgetInfo {
    popup_menu(
        WidgetInfo::new("PopupMenu").variant("Button::dropdown_menu, long"),
        t,
    )
    .not_themeable(
        "scrolling",
        "past 20 items the PopupMenu makes itself scrollable at each render: its height capped at half the window's, at most 28.125rem, its rows scrolling with gpui-component's scroll bar; it has no scrollers (menu/popup_menu.rs, SCROLLABLE_ITEM_COUNT)",
    )
    .instance(
        "trigger",
        "a Default Button reading Long menu, which reports the menu: a click opens it, anchored at its top-left corner (menu/dropdown_menu.rs, DropdownMenu::dropdown_menu)",
    )
    .instance(
        "rows",
        format!("{rows}: Item 1 to Item {rows}, each running gpui::NoAction, more than the 720 px high window holds, as egui's showcase's long menu"),
    )
    .instance(
        "unreported",
        "the menu shows no info of its own: PopupMenu builds its items itself (menu/popup_menu.rs, PopupMenu::render_item) on a layer above the page, where nothing of the showcase's can wrap them, so the Button reports the menu",
    )
}

/// The menu rows an application lays among its own elements, `rows` as
/// `(id, icon, label)`: a `native_theme_gpui::widgets::Menu` laid in place
/// (`demo::menu_rows`), in the installed 0.8.0 theme `native`'s menu.
#[cfg(feature = "widgets")]
pub fn menu_rows(
    t: &Theme,
    native: Option<&NtTheme>,
    rows: &[(&'static str, SampleIcon, &'static str)],
) -> WidgetInfo {
    let icons: Vec<String> = rows
        .iter()
        .map(|(_, icon, label)| format!("{label}: {}", icon.note("its label alone")))
        .collect();
    super::chrome::widget_menu(
        WidgetInfo::new("Menu rows").variant("native_theme_gpui::widgets::Menu::inline"),
        t,
        native,
        false,
    )
    .instance(
        "laid",
        "in place among the page's elements (Menu::inline): it takes the focus only when a row is pressed, a press outside it does not close it, the pointer leaving a row takes its highlight away, and a row chosen runs its action with the menu left open",
    )
    .instance(
        "width",
        "220px, MENU_ROWS_WIDTH, the showcase's own choice, as the model states no menu width",
    )
    .instance(
        "rows",
        format!(
            "{}; each runs gpui::NoAction",
            rows.iter()
                .map(|(_, _, label)| *label)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    )
    .instance(
        "icons",
        format!(
            "the chosen icon theme's, at menu.icon(state)'s size and colour where the theme states them (MenuItem::icon_drawn): {}",
            icons.join("; ")
        ),
    )
}

/// One of the menu rows the application draws itself, reading `label`,
/// with `icon` of the chosen icon theme, painted as `look`
/// (`demo::MenuRowsLook`) paints it from the menu's `parts` of the
/// installed 0.8.0 theme `native`: each property the theme states claimed
/// at its home, each it leaves unstated at the showcase's own token for it
/// alone (0.8.0 spec §10, rule 0). Its geometry lines are recorded where
/// `demo::menu_rows` applies the builders.
#[cfg(not(feature = "widgets"))]
pub fn menu_row(
    t: &Theme,
    native: Option<&NtTheme>,
    parts: &MenuRowsParts,
    look: &MenuRowsLook,
    label: &'static str,
    icon: &SampleIcon,
) -> WidgetInfo {
    let installed = native.is_some();
    let info = menu_row_look(
        WidgetInfo::new("Menu row").variant(label),
        t,
        native,
        parts,
        look,
    );
    let unstated: Vec<&str> = [
        ("menu.panel(NONE).fill", drawn_fill(&parts.panel).is_none()),
        (
            "menu.item_label(NONE).color",
            text_color_of(&parts.label).is_none(),
        ),
        (
            "menu.item(HOVER).fill",
            drawn_state_fill(&parts.hovered).is_none(),
        ),
        (
            "menu.item_label(HOVER).color",
            matches!(hover_text_from(parts), HoverText::Accent),
        ),
        ("popover.panel.stroke.width", look.frame_width.1.is_none()),
        ("popover.panel.corners", look.frame_radius.1.is_none()),
    ]
    .into_iter()
    .filter_map(|(home, unstated)| unstated.then_some(home))
    .collect();
    let drawn_by = "the application: upstream's MenuItemElement is crate-private and PopupMenu builds its own rows (menu/menu_item.rs, MenuItemElement), so these rows are the receiver geometry::menu_item documents.";
    let info = if !installed {
        info.instance(
            "drawn by",
            format!("{drawn_by} With no native theme, they take the popover's tokens and hover as a PopupMenu's item does, with accent and accent_foreground, in the showcase's own frame"),
        )
    } else if unstated.is_empty() {
        info.instance(
            "drawn by",
            format!("{drawn_by} They are painted as the showcase's own menus are, in menu.panel(NONE).fill, menu.item_label(NONE).color and the menu's hover colours"),
        )
    } else {
        info.instance(
            "drawn by",
            format!("{drawn_by} They are painted as the showcase's own menus are, but where the theme states no value gpui can take, at {}, each of those alone takes the showcase's own (popover, popover_foreground, accent, accent_foreground, the showcase's frame)", unstated.join(", ")),
        )
    };
    info.instance(
        "label",
        "plain text rather than a Label: a Label paints foreground on its own element and sets its own line height (gpui-component/label.rs, Label::render), which would hide the frame's text colour; plain text takes menu.item_label(NONE)'s font from the row",
    )
    .instance("icon", icon.note("the row shows its label alone"))
}

/// Where the menu rows' hovered text is from, for `parts`
/// (`demo::menu_hover_of`).
#[cfg(not(feature = "widgets"))]
fn hover_text_from(parts: &MenuRowsParts) -> HoverText {
    match (
        state_text_color_of(&parts.hovered_label).is_some(),
        drawn_state_fill(&parts.hovered).is_some(),
    ) {
        (true, _) => HoverText::Stated,
        (false, true) => HoverText::AtRest,
        (false, false) => HoverText::Accent,
    }
}

/// What a menu row painted with `look`, the menu rows' look the `parts` of
/// `r` give (`demo::MenuRowsLook`), claims and says, property by property:
/// a colour `r` states at its home, read there, else the showcase's own
/// token's.
#[cfg(not(feature = "widgets"))]
fn menu_row_look(
    info: WidgetInfo,
    t: &Theme,
    r: Option<&NtTheme>,
    parts: &MenuRowsParts,
    look: &MenuRowsLook,
) -> WidgetInfo {
    let (frame_width, frame_from) = (look.frame_width.0.as_f32(), look.frame_width.1);
    let info = info
        .colors(
            r.map(|r| {
                stated_claim(
                    "bg (the frame's)",
                    "menu.panel(NONE).fill",
                    fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel(NONE).fill"),
                    "showcase",
                )
            })
            .unwrap_or_default()
            .or_own(claim("bg (the frame's)", "popover", t.popover, "showcase")),
        )
        .color(
            r.and_then(|r| {
                stated_claim(
                    "text",
                    "menu.item_label(NONE).color",
                    text_color_of(&r.menu.item_label(WidgetState::NONE)),
                    "showcase",
                )
            })
            .unwrap_or_else(|| {
                claim(
                    "text",
                    "popover_foreground",
                    t.popover_foreground,
                    "showcase",
                )
            }),
        )
        .colors(
            r.map(|r| {
                stated_claim(
                    "hover",
                    "menu.item(HOVER).fill",
                    state_fill_of(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER).fill"),
                    "showcase",
                )
            })
            .unwrap_or_default()
            .or_own(claim("hover", "accent", t.accent, "showcase")),
        )
        .color(
            match (r, hover_text_from(parts)) {
                (Some(r), HoverText::Stated) => stated_claim(
                    "hover text",
                    "menu.item_label(HOVER).color",
                    state_text_color_of(&r.menu.item_label(WidgetState::HOVER)),
                    "showcase",
                ),
                (Some(r), HoverText::AtRest) => stated_claim(
                    "hover text",
                    "menu.item_label(NONE).color",
                    text_color_of(&r.menu.item_label(WidgetState::NONE)),
                    "showcase",
                ),
                _ => None,
            }
            .unwrap_or_else(|| {
                claim(
                    "hover text",
                    "accent_foreground",
                    t.accent_foreground,
                    "showcase",
                )
            }),
        )
        .colors(match (frame_from, r) {
            (Some(FrameFrom::Menu), Some(r)) => edge_claim(
                "frame edge",
                "menu.panel(NONE).stroke.color",
                stroke_color_of(&r.menu.panel(WidgetState::NONE)),
                Some(frame_width),
                "showcase",
            ),
            (Some(FrameFrom::Popover), Some(r)) => edge_claim(
                "frame edge",
                "popover.panel.stroke.color",
                stroke_color_of(&r.popover.panel),
                Some(frame_width),
                "showcase",
            ),
            _ => edge_claim(
                "frame edge",
                "border",
                Some(t.border),
                Some(frame_width),
                "showcase",
            ),
        })
        .colors(r.and_then(|r| {
            edge_claim(
                "hovered item edge",
                "menu.item(HOVER).stroke.color",
                state_stroke_color_of(&r.menu.item(WidgetState::HOVER)),
                look.edge.map(|(_, width)| width.as_f32()),
                "showcase",
            )
        }))
        .colors(
            r.map(|r| {
                stated_claim(
                    "pressed item",
                    "menu.item(PRESSED).fill",
                    state_fill_of(
                        &r.menu.item(WidgetState::PRESSED),
                        "menu.item(PRESSED).fill",
                    ),
                    "showcase",
                )
            })
            .unwrap_or_default(),
        )
        .colors(r.and_then(|r| {
            stated_claim(
                "pressed item text",
                "menu.item_label(PRESSED).color",
                state_text_color_of(&r.menu.item_label(WidgetState::PRESSED)),
                "showcase",
            )
        }));
    let info = match look.edge {
        Some((_, width)) => info.config(
            "hovered item edge",
            format!(
                "the stroke a rule states for menu.item(HOVER), {}px, a box over the hovered row, its padding included, so nothing moves, rounded as the highlight",
                px_text(width.as_f32())
            ),
        ),
        None if state_stroke_color_of(&parts.hovered).is_some() => info.config(
            "hovered item edge",
            "none: the stroke a rule states for menu.item(HOVER) is 0 wide",
        ),
        None => hovered_menu_edge_unmapped(info, &parts.hovered),
    };
    let info = info.colors(r.and_then(|r| {
        edge_claim(
            "pressed item edge",
            "menu.item(PRESSED).stroke.color",
            state_stroke_color_of(&r.menu.item(WidgetState::PRESSED)),
            look.pressed_edge.map(|(_, width)| width.as_f32()),
            "showcase",
        )
    }));
    let info = pressed_menu_edge(info, look.pressed_edge, look.edge.is_some(), &parts.pressed);
    let corners = match look.frame_radius.1 {
        Some(FrameFrom::Menu) => "menu.panel(NONE).corners",
        Some(FrameFrom::Popover) => "popover.panel.corners",
        None => {
            "the showcase's own radius token: neither menu.panel(NONE) nor popover.panel states corners gpui can take"
        }
    };
    let radius = px_text(look.frame_radius.0.as_f32());
    let info = match frame_from {
        Some(from) => {
            let stroke = match from {
                FrameFrom::Menu => "menu.panel(NONE).stroke",
                FrameFrom::Popover => "popover.panel.stroke",
            };
            if frame_width > 0.0 {
                info.config(
                    "frame edge",
                    format!(
                        "{stroke}: {}px, radius {radius}px ({corners}), as the showcase's menus frame their popup: the menu's own panel's where it states one, else popover.panel's, the popup frame a connector draws where the menu states none (docs/archive/v0.8.0-spec.md §5, notes to the table, the menu's popup frame)",
                        px_text(frame_width)
                    ),
                )
            } else {
                info.config(
                    "frame edge",
                    format!(
                        "none: {stroke} is stated as none, 0 wide; the frame is still rounded by {corners}, {radius}px"
                    ),
                )
            }
        }
        None => info.config(
            "frame edge",
            format!(
                "the showcase's own frame, {}px in the border token, radius {radius}px ({corners}): neither menu.panel(NONE) nor popover.panel states a stroke width gpui can take",
                px_text(frame_width)
            ),
        ),
    };
    match look.radius {
        Some(radius) => info.config(
            "highlight",
            format!(
                "menu.item(NONE).corners on each row, {}px (platform-facts §2.6: the items are rectangular where it is 0)",
                px_text(radius.as_f32())
            ),
        ),
        None => info.config(
            "highlight",
            "square: the theme states no value gpui can take at menu.item(NONE).corners, and the rows are drawn square, as with no native theme",
        ),
    }
}

/// The page's Dialog as `widgets::open_dialog` draws it under `r` with
/// `look`, its icon `icon`; its info target is its body.
#[cfg(feature = "widgets")]
pub fn drawn_dialog(
    t: &Theme,
    r: &NtTheme,
    look: &native_theme_gpui::widgets::DialogLook,
    icon: &SampleIcon,
) -> WidgetInfo {
    let info = WidgetInfo::new("Dialog").variant("Confirm Action");
    super::unstated_shadow(
        info,
        &r.dialog.panel,
        "dialog.panel",
        "dialog_shadow, two layers",
    )
        .colors(stated_claim(
            "fill",
            "dialog.panel.fill",
            fill_of(&r.dialog.panel, "dialog.panel.fill"),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "dialog.panel.stroke.color",
            stroke_color_of(&r.dialog.panel),
            stroke_width_of(&r.dialog.panel),
            "showcase",
        ))
        .colors(stated_claim(
            "title",
            "dialog.title.color",
            text_color_of(&r.dialog.title),
            "showcase",
        ))
        .colors(stated_claim(
            "text",
            "dialog.body.color",
            text_color_of(&r.dialog.body),
            "showcase",
        ))
        .color(claim("backdrop", "overlay", t.overlay, "showcase"))
        .config("drawn by", "native_theme_gpui::widgets::open_dialog, on gpui-base's Dialog: gpui-component's own opens with the same title, body and buttons in a window whose Root is older than the theme, and under a theme that states what gpui cannot draw (native-theme-gpui/widgets/overlay.rs)")
        .config("title font", super::drawn_font(&r.dialog.title,super::LINE_AT_THE_MULTIPLIER))
        .config("text font", super::drawn_font(&r.dialog.body,super::LINE_AT_THE_MULTIPLIER))
        .config(
            "placement",
            if look.centred {
                "in the middle of the window, as dialog.placement states, on a whole logical pixel with an odd spare pixel left of it and above it, as Kirigami places its panel; the title beside the close button likewise, its odd pixel above (kde-more.md K269)"
            } else {
                "a tenth of the window down, as gpui-component's: the theme states no dialog.placement"
            },
        )
        .config(
            "width",
            if look.width_from_content {
                "as wide as its title, its body and its buttons need: dialog.width_from_content"
            } else {
                "gpui-component's 448px, within dialog.panel's least and greatest width: the theme does not state dialog.width_from_content"
            },
        )
        .config(
            "window margin",
            match look.window_margin {
                Some(margin) => format!("at least {}px, dialog.window_margin", px_text(margin)),
                None => "gpui-component's, its lg spacing: the theme states no dialog.window_margin".to_string(),
            },
        )
        .config(
            "buttons",
            format!(
                "{} first, {}px apart (dialog.button_order, dialog.button_gap){}",
                if look.accept_first { "OK" } else { "Cancel" },
                px_text(look.button_gap),
                if look.button_icons {
                    ", with the icon theme's dialog-ok and dialog-cancel where it has them (dialog.button_icons)"
                } else {
                    ""
                }
            ),
        )
        .config(
            "buttons' own look",
            if r.dialog.button == native_theme::PartStyle::default() {
                "none, as any other button: the theme states no dialog.button"
            } else {
                "what dialog.button states in place of button.body's, in every state"
            },
        )
        .config(
            "buttons in a column",
            match r.dialog.button_row_max {
                Some(max) => format!(
                    "more than {max} (dialog.button_row_max),{}px apart, each the row's width, OK on top and Cancel lowest",
                    px_text(r.dialog.button_stack_gap.unwrap_or(r.dialog.button_gap))
                ),
                None => "never by their number: the theme states no dialog.button_row_max".to_string(),
            },
        )
        .config(
            "title and text stand",
            match r.dialog.text_align {
                Some(native_theme::DialogTextAlign::Center) => "in the middle: dialog.text_align",
                Some(native_theme::DialogTextAlign::StartWithBody) => {
                    "at the start, as the body has a text: dialog.text_align StartWithBody"
                }
                Some(native_theme::DialogTextAlign::StartWithContent { .. }) => {
                    "in the middle, at the start where the dialog holds a child or a text of as many lines as the theme says: dialog.text_align StartWithContent"
                }
                Some(_) => "at the start: dialog.text_align",
                None => "at the start, as gpui-component's: the theme states no dialog.text_align",
            },
        )
        .config(
            "without room for its buttons",
            match (r.dialog.button_row_stacks, r.dialog.button_row_shares) {
                (stacks, Some(native_theme::DialogButtonShares::Equal { .. })) => {
                    if stacks == Some(true) {
                        "a column: dialog.button_row_stacks; with room, equal shares of the row at every width, dialog.button_row_shares"
                    } else {
                        "equal shares of the row at every width, a wider button what it needs of it: dialog.button_row_shares"
                    }
                }
                (Some(true), _) => "each button in a row of its own: dialog.button_row_stacks",
                (_, Some(native_theme::DialogButtonShares::EqualUpToNatural)) => {
                    "one row, each button at most an equal share of it, its label cut: dialog.button_row_shares (kde-more.md K1070)"
                }
                _ => "as many rows as they need: the theme states no rule",
            },
        )
        .config(
            "title gap",
            match r.dialog.title_close_gap {
                Some(gap) => format!("{}px before the close button's box: dialog.title_close_gap", px_text(gap)),
                None => "none: the theme states no dialog.title_close_gap".to_string(),
            },
        )
        .config(
            "area line",
            match look.area_line {
                Some((_, width)) if look.area_line_placement == Some(native_theme::DialogAreaLinePlacement::FooterOverMore) => format!("{}px above the buttons' row while more of the body lies below: dialog.area_line, dialog.area_line_placement", px_text(width)),
                Some((_, width)) if look.area_line_placement == Some(native_theme::DialogAreaLinePlacement::FooterAlways) => format!("{}px above the buttons' row, always: dialog.area_line, dialog.area_line_placement", px_text(width)),
                Some((_, width)) => format!("{}px under the title's row and above the buttons' while the body scrolls: dialog.area_line", px_text(width)),
                None => "none: the theme states no dialog.area_line".to_string(),
            },
        )
        .config(
            "area line's shade",
            match look.area_line_shade.filter(|_| look.area_line.is_some()) {
                Some(high) => format!("{}px above the line over the buttons, from nothing to its colour: dialog.area_line_shade (native-theme-gpui/widgets/overlay.rs, DialogLook)", px_text(high)),
                None => "none: the theme states no dialog.area_line_shade".to_string(),
            },
        )
        .config("motion", "dialog.entrance over dialog.entrance_distance by dialog.entrance_transition, the opacity by dialog.entrance_fade_transition where the theme states one, the scrim by dialog.scrim_transition where it states one, and backwards by dialog.exit_transition; gpui-component's slide where no entrance is stated; its box grown from dialog.entrance_scale where dialog.entrance is a ScaleFade, its content at its full size and cut off at the box, as gpui scales no text (gpui/window.rs, paint_glyph; native-theme-gpui/widgets/overlay.rs, DialogLook)")
        .instance("icon", icon.note("the body is the text alone"))
        .instance(
            "closes",
            "from OK, Cancel or its close button, on Escape, or where the pointer is pressed and released outside it",
        )
}

/// The page's Sheet at the window's `side` edge as `widgets::open_sheet`
/// draws it under `r`; its info target is its body.
#[cfg(feature = "widgets")]
pub fn drawn_sheet(t: &Theme, r: &NtTheme, side: SheetSide) -> WidgetInfo {
    let info = WidgetInfo::new("Sheet").variant(side.name());
    super::unstated_shadow(
        info,
        &r.card.container(WidgetState::NONE),
        "card.container(NONE)",
        "gpui's shadow_xl, two layers",
    )
        .colors(stated_claim(
            "fill",
            "card.container(NONE).fill",
            fill_of(
                &r.card.container(WidgetState::NONE),
                "card.container(NONE).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "card.container(NONE).stroke.color",
            stroke_color_of(&r.card.container(WidgetState::NONE)),
            stroke_width_of(&r.card.container(WidgetState::NONE)),
            "showcase",
        ))
        .color(claim("backdrop", "overlay", t.overlay, "showcase"))
        .config("drawn by", "native_theme_gpui::widgets::open_sheet, on gpui-base's Sheet: card.container with the shadows it states along the whole edge, its fill laid over colors.window.background (native-theme-gpui/widgets/overlay/sheet.rs)")
        .not_themeable(
            "motion",
            "gpui-component's slide in over 0.15s, and gone at once: native-theme states no sheet",
        )
        .instance(
            "size",
            match side {
                SheetSide::Right => "350px wide, gpui-component's own: native-theme states no sheet, and the showcase sets none",
                SheetSide::Bottom => "350px high, gpui-component's own: native-theme states no sheet, and the showcase sets none",
            },
        )
        .instance(
            "closes",
            "from its close button, on Escape, or on a press outside it",
        )
}
