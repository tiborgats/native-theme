//! The contract's export on the 0.8.0 model: per colour home of
//! [`native_theme::ResolvedTheme`], the rows of the 0.8.0 path
//! (the crate root's functions, its `styles::*` outputs, its palette and its colour
//! accessors) a colour stated there moves, under which statuses, and the
//! platform presets in which it does not. Exported as `contract-homes.toml`
//! at the crate root and held to the walk by
//! `every_colour_home_moves_a_row_or_is_named`.
//!
//! The homes walked are the ones `contract-homes.toml` lists, each with the
//! 0.7.2 colour leaves the file places there: fixed data, which every
//! regeneration writes back as it reads it ([`colour_homes`]).
//!
//! The rows are named as the 0.7.2 walk named them ([`Reached`]): a palette
//! slot by its path ([`palette_slots`]), `styles::<fn>.<field>` for a field
//! of `crate::styles::<fn>`'s output, `crate::<fn>` for the colour
//! accessor `crate::<fn>`. The export is written by [`render_moves`],
//! [`render_named`] and [`render_rows`], the reasons of its `except` lists
//! by [`render_excepted`].

use super::*;

use crate::styles;
use crate::toolkit::styles::SegmentPosition;
use crate::{Mapped, RingHomes};
use iced_aw::style::{
    badge, card, color_picker, date_picker, menu_bar, selection_list, sidebar, tab_bar, time_picker,
};
use iced_aw::widget::labeled_frame;
use iced_core::Color;
use iced_core::theme::Theme;
use iced_widget::overlay::menu;
use iced_widget::{container, pane_grid, progress_bar, rule};
use native_theme::{StatusKind, Stroke, TextStated, ThemeContext, ThemePatch, WidgetState};
use native_theme_showcase_support::patch::home_patch_toml;

/// The exported home-to-row map as committed: the iced showcase reads it to
/// name the rows a colour home moves in its Widget Info, and the walk takes
/// its homes from it.
const CONTRACT_HOMES: &str = include_str!("../../contract-homes.toml");

/// How many colour homes `contract-homes.toml` lists: the 316 it listed when
/// the 0.7.2 walk last wrote it (5e8ce7e41), which the walk takes as fixed
/// data, `expander.container(NONE).fill`, which `styles::
/// expander_frame` draws since M5 B8 and the showcases list,
/// `menu.shortcut(NONE).color`, which kde-breeze states and the showcases
/// list since 0.8.1, and `colors.text_selection.unfocused_background` and
/// `unfocused_foreground`, which `widgets::TextField` and `TextArea` read
/// since 0.8.3 (I6), and the 14 of the combo
/// box's list, rows, row labels and editable arrow, which
/// `widgets::DropDown` and `widgets::ComboBox` read since 0.8.3 (I8), and
/// the primary button's hovered and pressed fills and labels, which
/// `styles::button_primary` reads since 0.8.3 (design run 7, ID1), the 4
/// of a number input's arrows, `input.step_arrow`'s, which
/// `widgets::NumberField` and `widgets::number_arrows` read since 0.8.3, a
/// progress bar's fill while its value is unknown, which
/// `widgets::ProgressBar` reads since 0.8.3, and the group box's 3 and the
/// badge's 3 of each of its 4 kinds, which `widgets::group_box` and
/// `styles::aw::badge` read since 0.8.3, and the current item's fill and
/// line, `list.item_focus(FOCUSED)`'s, which `widgets::List` and
/// `widgets::Table` read since 0.8.3 (K267), and a disabled row's hovered
/// fill, line and label, `list.highlight(HOVER|DISABLED)`'s and
/// `list.item_label(HOVER|DISABLED)`'s, which the showcases list on the
/// Basic list's disabled row since 0.8.3 (K275 (1)), and the side bar's
/// current item's fill and line, `sidebar.item_focus(FOCUSED)`'s, which
/// `widgets::SideBar` reads since 0.8.3 (K278), and a disabled current
/// row's fill and line, `list.item_focus(FOCUSED|DISABLED)`'s, which the
/// showcases list on the Basic list's disabled row since 0.8.3 (K275 (5)),
/// and the line of a message's box of each status kind,
/// `message.container(NONE; variant=<kind>).stroke.color`, which
/// `styles::container_status` draws round the success, warning and danger
/// classes since 0.8.3, and a disabled side bar's current row's fill and
/// line, `sidebar.item_focus(FOCUSED|DISABLED)`'s, which `widgets::SideBar`
/// reads since 0.8.3 (K278, K275 (5)), and a menu bar's title's text at
/// rest, `menu_bar.item_label(NONE).color`, which `widgets::menu`'s titles
/// read and the showcases list on the menu titles since 0.8.3 (K809).
const HOMES_LISTED: usize = 373;

/// The command that rewrites `contract-homes.toml`, which
/// `every_colour_home_moves_a_row_or_is_named` names when the file is stale.
const REGENERATE_HOMES: &str =
    "cargo test -p native-theme-iced --all-features --lib -- --ignored regenerate_contract_homes";

/// A colour home that moves no row in any preset, and why: the kind of
/// reason, as the 0.7.2 tables give it, and the reason.
struct UnreadHome {
    home: &'static str,
    kind: &'static str,
    why: &'static str,
}

/// Why no row reads the switch's label colour.
const SWITCH_LABEL: &str = "the showcase colours the switch's label, the text it lays beside \
     iced's `Toggler`; no connector style reads it (`styles::toggler` keeps iced's own \
     `text_color`, src/styles.rs, `toggler_from`)";

/// Why no row reads a list's selection while the window is in the
/// background.
const VIEW_SELECTION_UNFOCUSED: &str = "a list's selection is not a text's: `widgets::TextField` \
     and `TextArea` read `colors.text_selection`'s unfocused colours, else the focused \
     selection, as iced draws one selection colour whatever the window's focus (iced round 47, \
     sweep O10); no list widget of the connector draws a background window's selection apart";

/// The colour homes no row reads, or no patch states, that [`LEAF_HOMES`]
/// does not name.
const UNREAD_HOMES: &[UnreadHome] = &[
    UnreadHome {
        home: "colors.selection.unfocused_background",
        kind: "ruled",
        why: VIEW_SELECTION_UNFOCUSED,
    },
    UnreadHome {
        home: "colors.selection.unfocused_foreground",
        kind: "ruled",
        why: VIEW_SELECTION_UNFOCUSED,
    },
    UnreadHome {
        home: "switch.label(CHECKED).color",
        kind: "ruled",
        why: SWITCH_LABEL,
    },
    UnreadHome {
        home: "switch.label(DISABLED).color",
        kind: "ruled",
        why: SWITCH_LABEL,
    },
    UnreadHome {
        home: "switch.label(DISABLED|CHECKED).color",
        kind: "ruled",
        why: SWITCH_LABEL,
    },
    UnreadHome {
        home: "switch.label(NONE).color",
        kind: "ruled",
        why: SWITCH_LABEL,
    },
    UnreadHome {
        home: "window.frame(normal).fill",
        kind: "no patch",
        why: "`ThemePatch::from_toml` takes no `widgets.window` table (the walk's patch for it \
             does not parse) and `WindowChrome`'s parts are private, so the walk states no \
             colour there; `styles::application` reads it (src/mapping/styles.rs, \
             `application`)",
    },
];

/// A colour home the 0.7.2 tables (`UNREAD_COLOURS`, `UNREACHABLE`) named by
/// the colour leaf it holds, re-keyed by home: the table, the entry's name
/// (the leaf, or the widget that is a prefix of it), the kind of reason and
/// the reason, as the export records them.
struct LeafHome {
    home: &'static str,
    table: &'static str,
    entry: &'static str,
    kind: &'static str,
    why: &'static str,
}

const WINDOW_DECORATIONS: &str = "iced's window takes `decorations: bool` -- whether the OS draws \
     a border and a title bar at all -- and nothing to colour them with \
     (`iced_core-0.14.0/src/window/settings.rs:65-66`)";

/// The colour homes no row reads that the 0.7.2 tables named by a leaf the
/// home holds.
const LEAF_HOMES: &[LeafHome] = &[
    LeafHome {
        home: "colors.selection.foreground",
        table: "UNREAD_COLOURS",
        entry: "defaults.selection_text_color",
        kind: "inherited",
        why: "the selected-item labels that rows read inherit it: `menu.hover_text_color`, \
             `sidebar.selection_text_color` and `list.selection_text_color` \
             (`docs/inheritance-rules.toml:198`, `:227`, `:243`)",
    },
    LeafHome {
        home: "colors.shadow",
        table: "UNREAD_COLOURS",
        entry: "defaults.shadow_color",
        kind: "no receiver",
        why: "an iced `Shadow` is a colour, an offset and a blur radius \
             (`iced_core-0.14.0/src/shadow.rs:5-14`), which the role states the colour of alone; \
             the shadows drawn are the parts' own layers, each with its own colour \
             (`ShadowLayer::color`): the first outset one in `styles::*`, every one in `part_box`",
    },
    LeafHome {
        home: "typography.body.color",
        table: "UNREAD_COLOURS",
        entry: "defaults.font.color",
        kind: "no receiver",
        why: "an iced `Font` is a family, a weight, a stretch and a style \
             (`iced_core-0.14.0/src/font.rs:6-15`), with no colour: a text is drawn in its \
             widget's style colour or the window's `palette.text`, which is \
             `defaults.text_color`, and each widget's own `font.color` reaches its row",
    },
    LeafHome {
        home: "typography.monospace.color",
        table: "UNREAD_COLOURS",
        entry: "defaults.mono_font.color",
        kind: "no receiver",
        why: "the same: an iced `Font` has no colour (`iced_core-0.14.0/src/font.rs:6-15`), and \
             iced has no monospace text class to colour apart",
    },
    LeafHome {
        home: "window.frame(normal).stroke.color",
        table: "UNREAD_COLOURS",
        entry: "window.border.color",
        kind: "no receiver",
        why: WINDOW_DECORATIONS,
    },
    LeafHome {
        home: "window.title(normal).color",
        table: "UNREAD_COLOURS",
        entry: "window.inactive_title_bar_text_color",
        kind: "no receiver",
        why: WINDOW_DECORATIONS,
    },
    LeafHome {
        home: "window.title_bar(normal).fill",
        table: "UNREAD_COLOURS",
        entry: "window.title_bar_background",
        kind: "no receiver",
        why: WINDOW_DECORATIONS,
    },
];

/// A preset whose combinations a home's `except` list names for a row it
/// moves elsewhere, and why: the home, the row, the preset and the reason.
struct ExceptedHome {
    home: &'static str,
    row: &'static str,
    preset: &'static str,
    why: &'static str,
}

/// The `except` entries of the export that a reason explains, each held to
/// the walk by `every_colour_home_moves_a_row_or_is_named`.
const EXCEPTED_HOMES: &[ExceptedHome] = &[];

/// Two opaque colours and a translucent one stated at a home in turn: a row
/// that reads the home tells them apart, one composited under an opaque
/// layer by the translucent one.
const COLOURS: [&str; 3] = ["#13579b", "#2468ac", "#2468ac80"];

/// `r` with `colour` stated at `home`: by a patch ([`home_patch_toml`]), or,
/// for the globals no patch states (`ThemePatch` holds no focus ring and no
/// text colour of a `Typography` slot), written into the resolved theme with
/// its stated bit, a ring's stroke 1 px wide where it states none. `None`
/// where neither reaches the home.
fn with_home(
    r: &native_theme::ResolvedTheme,
    home: &str,
    colour: &str,
) -> Option<native_theme::ResolvedTheme> {
    let mut patched = r.clone();
    let color: native_theme::Color = colour.parse().ok()?;
    match home {
        "focus_ring.stroke.color" => {
            let width = match patched.focus_ring.stroke {
                Stroke::Uniform { width, .. } => width,
                _ => 1.0,
            };
            patched.focus_ring.stroke = Stroke::uniform(width, color);
        }
        "typography.body.color" | "typography.monospace.color" => {
            let text = if home == "typography.body.color" {
                &mut patched.typography.body
            } else {
                &mut patched.typography.monospace
            };
            text.color = color;
            text.stated |= TextStated::COLOR;
        }
        _ => {
            let patch = ThemePatch::from_toml(&home_patch_toml(home, colour)?).ok()?;
            patched.apply_patch(&patch);
        }
    }
    Some(patched)
}

/// The name of a field under `prefix`, the row's own name where `prefix` is
/// empty.
fn named(prefix: &str, field: &str) -> String {
    if prefix.is_empty() {
        field.to_owned()
    } else {
        format!("{prefix}.{field}")
    }
}

/// Each field of `$value`, a `$ty` destructured with no `..`, under `$prefix`
/// by its name or the name `=>` gives it, with its value as `{:?}` writes it:
/// an upstream field added fails to compile here.
macro_rules! texts {
    (
        $out:ident, $value:expr, $prefix:expr,
        $($ty:ident)::+ { $($field:ident $(=> $name:literal)?),* $(,)? }
    ) => {
        let $($ty)::+ { $($field,)* } = $value;
        $($out.push((named($prefix, texts!(@name $field $(, $name)?)), format!("{:?}", $field)));)*
    };
    (@name $field:ident) => { stringify!($field) };
    (@name $field:ident, $name:literal) => { $name };
}

/// The fields of an output, each by the name its row takes after the
/// function's, with its value as text.
type Texts = Vec<(String, String)>;

fn button_texts(s: &button::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        button::Style {
            background,
            text_color,
            border,
            shadow,
            snap
        }
    );
    out
}

fn container_texts(s: &container::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        container::Style {
            text_color,
            background,
            border,
            shadow,
            snap
        }
    );
    out
}

fn text_input_texts(s: &text_input::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        text_input::Style {
            background,
            border,
            icon,
            placeholder,
            value,
            selection
        }
    );
    out
}

fn text_editor_texts(s: &text_editor::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        text_editor::Style {
            background,
            border,
            placeholder,
            value,
            selection
        }
    );
    out
}

fn checkbox_texts(s: &checkbox::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        checkbox::Style {
            background,
            icon_color,
            border,
            text_color
        }
    );
    out
}

fn radio_texts(s: &radio::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        radio::Style {
            background,
            dot_color,
            border_width,
            border_color,
            text_color
        }
    );
    out
}

fn toggler_texts(s: &toggler::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        toggler::Style {
            background,
            background_border_width,
            background_border_color,
            foreground,
            foreground_border_width,
            foreground_border_color,
            text_color,
            border_radius,
            padding_ratio
        }
    );
    out
}

fn pick_list_texts(s: &pick_list::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        pick_list::Style {
            text_color,
            placeholder_color,
            handle_color,
            background,
            border
        }
    );
    out
}

fn menu_texts(s: &menu::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        menu::Style {
            background,
            border,
            text_color,
            selected_text_color,
            selected_background,
            shadow
        }
    );
    out
}

fn slider_texts(s: &slider::Style) -> Texts {
    let mut out = Vec::new();
    let slider::Style { rail, handle } = s;
    let slider::Rail {
        backgrounds: (filled, remaining),
        width,
        border,
    } = rail;
    out.push(("rail.backgrounds.0".to_owned(), format!("{filled:?}")));
    out.push(("rail.backgrounds.1".to_owned(), format!("{remaining:?}")));
    out.push(("rail.width".to_owned(), format!("{width:?}")));
    out.push(("rail.border".to_owned(), format!("{border:?}")));
    texts!(
        out,
        handle,
        "handle",
        slider::Handle {
            shape,
            background,
            border_width,
            border_color
        }
    );
    out
}

fn scrollable_texts(s: &scrollable::Style) -> Texts {
    let mut out = Vec::new();
    let scrollable::Style {
        container,
        vertical_rail,
        horizontal_rail,
        gap,
        auto_scroll,
    } = s;
    out.extend(
        container_texts(container)
            .into_iter()
            .map(|(field, text)| (named("container", &field), text)),
    );
    for (rail, prefix) in [
        (vertical_rail, "vertical_rail"),
        (horizontal_rail, "horizontal_rail"),
    ] {
        let scrollable::Rail {
            background,
            border,
            scroller,
        } = rail;
        out.push((named(prefix, "background"), format!("{background:?}")));
        out.push((named(prefix, "border"), format!("{border:?}")));
        texts!(
            out,
            scroller,
            &named(prefix, "scroller"),
            scrollable::Scroller { background, border }
        );
    }
    out.push(("gap".to_owned(), format!("{gap:?}")));
    texts!(
        out,
        auto_scroll,
        "auto_scroll",
        scrollable::AutoScroll {
            background,
            border,
            shadow,
            icon
        }
    );
    out
}

fn progress_bar_texts(s: &progress_bar::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        progress_bar::Style {
            background,
            bar,
            border
        }
    );
    out
}

fn rule_texts(s: &rule::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        rule::Style {
            color,
            radius,
            fill_mode,
            snap
        }
    );
    out
}

fn pane_grid_texts(s: &pane_grid::Style) -> Texts {
    let mut out = Vec::new();
    let pane_grid::Style {
        hovered_region,
        picked_split,
        hovered_split,
    } = s;
    texts!(
        out,
        hovered_region,
        "hovered_region",
        pane_grid::Highlight { background, border }
    );
    for (line, prefix) in [
        (picked_split, "picked_split"),
        (hovered_split, "hovered_split"),
    ] {
        texts!(out, line, prefix, pane_grid::Line { color, width });
    }
    out
}

fn application_texts(s: &iced_core::theme::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        iced_core::theme::Style {
            background_color,
            text_color
        }
    );
    out
}

fn aw_card_texts(s: &card::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        card::Style {
            background,
            border_radius,
            border_width,
            border_color,
            head_background,
            head_text_color,
            body_background,
            body_text_color,
            foot_background,
            foot_text_color,
            close_color
        }
    );
    out
}

fn aw_menu_texts(s: &menu_bar::Style) -> Texts {
    let mut out = Vec::new();
    texts!(out, s, "", menu_bar::Style {
        bar_background, bar_border => "bar.border", bar_shadow, menu_background,
        menu_border => "menu.border", menu_shadow, path, path_border => "path.border"
    });
    out
}

fn aw_tab_bar_texts(s: &tab_bar::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        tab_bar::Style {
            background,
            border_color,
            border_width,
            tab_border_radius,
            tab_label_background,
            tab_label_border_color,
            tab_label_border_width,
            icon_color,
            icon_background,
            icon_border_radius,
            text_color
        }
    );
    out
}

fn aw_sidebar_texts(s: &sidebar::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        sidebar::Style {
            background,
            border_color,
            border_width,
            tab_label_background,
            tab_label_border_color,
            tab_label_border_width,
            icon_color,
            icon_background,
            icon_border_radius,
            text_color
        }
    );
    out
}

fn aw_selection_list_texts(s: &selection_list::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        selection_list::Style {
            text_color,
            background,
            border_width,
            border_color
        }
    );
    out
}

fn aw_badge_texts(s: &badge::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        badge::Style {
            background,
            border_radius,
            border_width,
            border_color,
            text_color
        }
    );
    out
}

fn aw_labeled_frame_texts(s: &labeled_frame::Style) -> Texts {
    let mut out = Vec::new();
    texts!(out, s, "", labeled_frame::Style { color, radius });
    out
}

fn aw_date_picker_texts(s: &date_picker::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        date_picker::Style {
            background,
            border_radius,
            border_width,
            border_color,
            text_color,
            text_attenuated_color,
            day_background
        }
    );
    out
}

fn aw_color_picker_texts(s: &color_picker::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        color_picker::Style {
            background,
            border_radius,
            border_width,
            border_color,
            bar_border_radius,
            bar_border_width,
            bar_border_color
        }
    );
    out
}

fn aw_time_picker_texts(s: &time_picker::Style) -> Texts {
    let mut out = Vec::new();
    texts!(
        out,
        s,
        "",
        time_picker::Style {
            background,
            border_radius,
            border_width,
            border_color,
            text_color,
            clock_number_color,
            clock_number_background,
            clock_dots_color,
            clock_hand_color,
            clock_hand_width
        }
    );
    out
}

/// A style function that takes no status, as one whose status is `()`: its
/// rows are recorded with none.
fn statusless<O>(style: impl Fn(&Theme) -> O) -> impl Fn(&Theme, ()) -> O {
    move |theme, ()| style(theme)
}

/// A style function built for a flag (`checked`, `selected`), as one whose
/// status is the flag with the widget's own: the 0.7.2 rows' `(bool, Status)`.
fn flagged<S, O, F: Fn(&Theme, S) -> O>(
    style: impl Fn(bool) -> Mapped<F>,
) -> Mapped<impl Fn(&Theme, (bool, S)) -> O> {
    let (on, off) = (style(true)?, style(false)?);
    Ok(move |theme: &Theme, (flag, status): (bool, S)| {
        if flag {
            on(theme, status)
        } else {
            off(theme, status)
        }
    })
}

/// A status-less style function built for a flag (`disabled`), as one whose
/// status is the flag.
fn by_flag<O, F: Fn(&Theme) -> O>(
    style: impl Fn(bool) -> Mapped<F>,
) -> Mapped<impl Fn(&Theme, bool) -> O> {
    let (on, off) = (style(true)?, style(false)?);
    Ok(move |theme: &Theme, flag: bool| if flag { on(theme) } else { off(theme) })
}

/// The palette slots the walk reads, by the paths the export names them by
/// (the 0.7.2 contract's palette rows), with their colours in `theme`.
fn palette_slots(theme: &Theme) -> [(&'static str, Color); 15] {
    let p = theme.palette();
    let e = theme.extended_palette();
    [
        ("palette.background", p.background),
        ("palette.text", p.text),
        ("palette.primary", p.primary),
        ("palette.success", p.success),
        ("palette.warning", p.warning),
        ("palette.danger", p.danger),
        ("extended.secondary.base.color", e.secondary.base.color),
        ("extended.secondary.strong.color", e.secondary.strong.color),
        ("extended.background.base.text", e.background.base.text),
        ("extended.background.weak.color", e.background.weak.color),
        ("extended.background.weak.text", e.background.weak.text),
        ("extended.primary.base.text", e.primary.base.text),
        ("extended.success.base.text", e.success.base.text),
        ("extended.danger.base.text", e.danger.base.text),
        ("extended.warning.base.text", e.warning.base.text),
    ]
}

/// Every row of the 0.8.0 path on one theme, as text keyed by the row's name
/// and status: the palette slots of [`palette_slots`], each field of each
/// `crate::styles` output under each status, and each colour accessor.
/// A colour stated at a home moves a row in a status when that text changes.
#[derive(Default)]
struct Reading(BTreeMap<Reached, String>);

impl Reading {
    fn style<S: Copy + std::fmt::Debug, O>(
        &mut self,
        t: &Theme,
        function: &str,
        style: Mapped<impl Fn(&Theme, S) -> O>,
        statuses: &[S],
        texts: fn(&O) -> Texts,
    ) {
        let style = match style {
            Ok(style) => style,
            Err(unmapped) => {
                self.0.insert(Reached::row(function), unmapped.to_string());
                return;
            }
        };
        for &status in statuses {
            for (field, text) in texts(&style(t, status)) {
                self.0
                    .insert(Reached::of(&named(function, &field), status), text);
            }
        }
    }

    fn accessor(&mut self, accessor: &str, value: impl std::fmt::Debug) {
        self.0.insert(Reached::row(accessor), format!("{value:?}"));
    }

    fn of(r: &native_theme::ResolvedTheme) -> Self {
        let mut x = Self::default();
        let t = match crate::to_theme(r) {
            Ok(t) => t,
            Err(unmapped) => {
                x.0.insert(Reached::row("crate::to_theme"), unmapped.to_string());
                return x;
            }
        };
        for (slot, color) in palette_slots(&t) {
            x.accessor(slot, color);
        }

        x.accessor("crate::border_color", crate::border_color(r));
        x.accessor("crate::focus_ring_color", crate::focus_ring_color(r));
        x.accessor("crate::link_color", crate::link_color(r));
        x.accessor(
            "crate::expander_arrow_color",
            crate::expander_arrow_color(r),
        );
        x.accessor(
            "crate::dialog_title_font_color",
            crate::dialog_title_font_color(r),
        );
        x.accessor(
            "crate::selection_background",
            crate::selection_background(r),
        );
        x.accessor(
            "crate::list_header_hover_background",
            crate::list_header_hover_background(r),
        );
        x.accessor(
            "crate::list_header_active_background",
            crate::list_header_active_background(r),
        );
        x.accessor("crate::info_color", crate::info_color(r));
        x.accessor("crate::info_text_color", crate::info_text_color(r));
        x.accessor("crate::warning_text_color", crate::warning_text_color(r));
        x.accessor("crate::disabled_text_color", crate::disabled_text_color(r));
        x.accessor(
            "crate::tab_indicator_line",
            crate::tab_indicator_look(r, true).map(|look| look.map(|look| look.color)),
        );
        let flares = crate::tab_flares_look(r, true);
        x.accessor(
            "crate::tab_flares (fill)",
            flares
                .as_ref()
                .map(|look| look.as_ref().map(|look| look.fill)),
        );
        x.accessor(
            "crate::tab_flares (outline)",
            flares.as_ref().map(|look| {
                look.as_ref()
                    .filter(|look| look.width > 0.0)
                    .map(|look| look.outline)
            }),
        );
        // The ring round a field of the theme's corner radius, as the
        // root parity reads it: its colour and its inner ring's.
        x.accessor(
            "crate::focus_ring_with",
            crate::ring_look(r, crate::border_corner_radius(r))
                .map(|look| look.map(|look| (look.color, look.inner.map(|(color, _)| color)))),
        );
        x.accessor(
            "crate::radio (dot)",
            crate::radio_look(r).map(|look| look.dot.map(|(_, color)| color)),
        );
        // The card through the part painter, as the showcase draws it: its
        // fill, stroke and shadows.
        x.accessor(
            "crate::widgets::part_box (card.container(NONE))",
            crate::paint::Look::of(
                &r.card.container(native_theme::WidgetState::NONE),
                "card.container(NONE)",
                None,
            ),
        );
        // What the button draws outside its style function, by kind,
        // unchecked and checked, at rest, hovered, pressed and disabled: the
        // focused line, the icon's colour, the shadow.
        for kind in crate::widgets::BUTTON_KINDS {
            let look = crate::widgets::button_look(r, kind);
            x.accessor(
                &format!("crate::widgets::Button ({kind:?}, ring)"),
                look.as_ref().map(|look| look.rings),
            );
            for checked in [false, true] {
                for (status, name) in ["rest", "hovered", "pressed", "disabled"]
                    .into_iter()
                    .enumerate()
                {
                    let state = look.as_ref().map(|look| {
                        look.states
                            .get(usize::from(checked))
                            .and_then(|states| states.get(status))
                            .cloned()
                    });
                    let row = |what: &str| {
                        format!(
                            "crate::widgets::Button ({kind:?}, checked {checked}, {name}, {what})"
                        )
                    };
                    x.accessor(
                        &row("focused line"),
                        state.as_ref().map(|s| s.as_ref().map(|s| s.focus_line)),
                    );
                    x.accessor(
                        &row("icon"),
                        state.as_ref().map(|s| s.as_ref().map(|s| s.icon.color)),
                    );
                    x.accessor(
                        &row("shadow"),
                        state
                            .as_ref()
                            .map(|s| s.as_ref().map(|s| s.shadows.clone())),
                    );
                }
            }
        }
        // What the segmented control draws on its own where the theme
        // states a gap: each segment's part and label colour, by position
        // and state; and its rings, by position.
        let segmented = crate::widgets::segmented_look(r);
        x.accessor(
            "crate::widgets::Segmented (ring)",
            segmented.as_ref().map(|look| look.rings),
        );
        for (p, position) in crate::widgets::SEGMENT_POSITIONS.iter().enumerate() {
            for i in 0..crate::widgets::SEGMENT_STATES {
                let Some((_, name)) = crate::widgets::segment_state(i) else {
                    continue;
                };
                x.accessor(
                    &format!("crate::widgets::Segmented ({position:?}, {name})"),
                    segmented.as_ref().map(|look| {
                        look.own
                            .as_ref()
                            .and_then(|own| own.states.get(p))
                            .and_then(|states| states.get(i))
                            .cloned()
                    }),
                );
            }
        }
        // What the tab bar draws: the bar, its tabs' room, the selected
        // tab's indicator and flares, the focus, and each tab's part and
        // label colour by state.
        x.accessor(
            "crate::widgets::TabBar (disabled)",
            crate::widgets::tab_bar_look(r, false),
        );
        let tabs = crate::widgets::tab_bar_look(r, true);
        x.accessor(
            "crate::widgets::TabBar (bar)",
            tabs.as_ref().map(|look| look.bar.clone()),
        );
        x.accessor(
            "crate::widgets::TabBar (padding, least size, gap, flare room)",
            tabs.as_ref()
                .map(|look| (look.padding, look.min, look.gap, look.room)),
        );
        x.accessor(
            "crate::widgets::TabBar (flares)",
            tabs.as_ref().map(|look| look.flares),
        );
        x.accessor(
            "crate::widgets::TabBar (focus)",
            tabs.as_ref().map(|look| look.focus),
        );
        for (i, (_, name)) in crate::widgets::tab_states().into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::TabBar ({name})"),
                tabs.as_ref().map(|look| look.tabs.get(i).cloned()),
            );
        }
        x.accessor(
            "crate::widgets::TabBar (separators)",
            tabs.as_ref().map(|look| look.separators),
        );
        x.accessor(
            "crate::widgets::TabBar (scroll buttons)",
            tabs.as_ref().map(|look| look.notebook.clone()),
        );
        // What the side bar draws: the panel without the focus and with
        // it, the rows' room and place, the ring, the headers' colour, the
        // current row's frame, and each row's highlight, label and icon
        // paint by state.
        x.accessor(
            "crate::widgets::SideBar (disabled)",
            crate::widgets::side_bar_look(r, false),
        );
        let side = crate::widgets::side_bar_look(r, true);
        x.accessor(
            "crate::widgets::SideBar (panel)",
            side.as_ref().map(|look| look.view.frame.looks.clone()),
        );
        x.accessor(
            "crate::widgets::SideBar (inset, margin, padding, gap, width)",
            side.as_ref().map(|look| {
                (
                    look.view.inset,
                    look.margin,
                    look.padding,
                    look.view.gap,
                    look.width,
                )
            }),
        );
        x.accessor(
            "crate::widgets::SideBar (icon size, inset, gap, room)",
            side.as_ref().map(|look| {
                (
                    look.view.icon_size,
                    look.view.icon_x,
                    look.view.icon_gap,
                    look.view.icon_room,
                )
            }),
        );
        x.accessor(
            "crate::widgets::SideBar (ring)",
            side.as_ref().map(|look| look.view.ring),
        );
        x.accessor(
            "crate::widgets::SideBar (section header)",
            side.as_ref().map(|look| look.view.header),
        );
        x.accessor(
            "crate::widgets::SideBar (current row)",
            side.as_ref().map(|look| look.view.focus.clone()),
        );
        for (i, (_, name)) in crate::widgets::side_row_states().into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::SideBar ({name})"),
                side.as_ref().map(|look| look.view.rows.get(i).cloned()),
            );
        }
        // What the list draws: the frame by the pointer and the focus, the
        // rows' room and place, the icon's, the ring, the current row's
        // frame, and each row's own part, highlight and label by state.
        x.accessor(
            "crate::widgets::List (disabled)",
            crate::widgets::list_look(r, false),
        );
        let list = crate::widgets::list_look(r, true);
        x.accessor(
            "crate::widgets::List (frame)",
            list.as_ref().map(|look| look.frame.looks.clone()),
        );
        x.accessor(
            "crate::widgets::List (inset, padding, least height)",
            list.as_ref()
                .map(|look| (look.inset, look.content, look.min_height)),
        );
        x.accessor(
            "crate::widgets::List (icon size, inset, gap, room)",
            list.as_ref()
                .map(|look| (look.icon_size, look.icon_x, look.icon_gap, look.icon_room)),
        );
        x.accessor(
            "crate::widgets::List (ring)",
            list.as_ref().map(|look| look.ring),
        );
        x.accessor(
            "crate::widgets::List (current row)",
            list.as_ref().map(|look| look.focus.clone()),
        );
        for (i, (_, name)) in crate::widgets::list_row_states().into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::List ({name})"),
                list.as_ref().map(|look| look.rows.get(i).cloned()),
            );
        }
        // What the table draws: the frame, the cells' room and place, the
        // grid and the stripes, the headers' room, line, section line,
        // arrows and title's place, the ring, the current cell's frame,
        // each cell by state and each header by state.
        x.accessor(
            "crate::widgets::Table (disabled)",
            crate::widgets::table_look(r, false),
        );
        let table = crate::widgets::table_look(r, true);
        x.accessor(
            "crate::widgets::Table (frame)",
            table.as_ref().map(|look| look.frame.looks.clone()),
        );
        x.accessor(
            "crate::widgets::Table (inset, padding, least height)",
            table
                .as_ref()
                .map(|look| (look.inset, look.content, look.min_height)),
        );
        x.accessor(
            "crate::widgets::Table (grid, stripes)",
            table
                .as_ref()
                .map(|look| (look.grid, look.grid_width, look.grid_color, look.stripes)),
        );
        x.accessor(
            "crate::widgets::Table (header room, line, least height)",
            table
                .as_ref()
                .map(|look| (look.header_padding, look.header_line, look.min_header)),
        );
        x.accessor(
            "crate::widgets::Table (section line)",
            table.as_ref().map(|look| look.section_line),
        );
        x.accessor(
            "crate::widgets::Table (sort arrows, their size, gap, title's place)",
            table.as_ref().map(|look| {
                (
                    look.arrows.clone(),
                    look.own_arrow,
                    look.arrow_gap,
                    look.align,
                )
            }),
        );
        x.accessor(
            "crate::widgets::Table (ring)",
            table.as_ref().map(|look| look.ring),
        );
        x.accessor(
            "crate::widgets::Table (current cell)",
            table.as_ref().map(|look| look.focus.clone()),
        );
        for (i, (_, _, name)) in crate::widgets::table_cell_states().into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::Table (cell, {name})"),
                table.as_ref().map(|look| look.cells.get(i).cloned()),
            );
        }
        for (i, (_, name)) in crate::widgets::header_states().into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::Table (header, {name})"),
                table.as_ref().map(|look| look.headers.get(i).cloned()),
            );
        }
        x.accessor(
            "crate::widgets::Table (header's row beyond the last section)",
            table.as_ref().map(|look| look.rest.clone()),
        );
        for (view, name) in ["focused view", "unfocused view"].into_iter().enumerate() {
            x.accessor(
                &format!("crate::widgets::Table (selected row's edge, {name})"),
                table.as_ref().map(|look| {
                    let list = look.edge_fills.as_deref()?;
                    let entry = list.selected_edge_fills.as_deref()?.first()?;
                    let chosen = crate::widgets::Chosen {
                        alternate: true,
                        pointer: 0,
                        view,
                    };
                    crate::widgets::edge_tint(look, chosen, entry.scale, entry.edge, entry.cover)
                }),
            );
        }
        // What the slider draws, along each orientation, by the pointer's
        // state and the focus's, and disabled: the groove, the filled part,
        // the handle and the marks; and its focus ring. The part comes
        // before the state, so that a row's prefix names one part.
        for orientation in [
            native_theme::Orientation::Horizontal,
            native_theme::Orientation::Vertical,
        ] {
            let look = crate::widgets::slider_look(r, orientation);
            x.accessor(
                &format!("crate::widgets::Slider ({orientation:?}, ring)"),
                look.as_ref().map(|look| look.rings),
            );
            let mut states = Vec::new();
            for (pointer, pointer_name) in ["rest", "hovered", "pressed"].into_iter().enumerate() {
                for (focus, focus_name) in ["", ", focused", ", focused by key"]
                    .into_iter()
                    .enumerate()
                {
                    let parts = look.as_ref().map(|look| {
                        look.states
                            .get(pointer)
                            .and_then(|row| row.get(focus))
                            .cloned()
                    });
                    states.push((format!("{pointer_name}{focus_name}"), parts));
                }
            }
            states.push((
                String::new(),
                look.as_ref().map(|look| Some(look.disabled.clone())),
            ));
            for (state, parts) in &states {
                let row = |part: &str| {
                    if state.is_empty() {
                        format!("crate::widgets::Slider ({orientation:?}, disabled, {part})")
                    } else {
                        format!("crate::widgets::Slider ({orientation:?}, {part}, {state})")
                    }
                };
                x.accessor(
                    &row("track"),
                    parts.as_ref().map(|p| p.as_ref().map(|p| p.track.clone())),
                );
                x.accessor(
                    &row("filled part"),
                    parts
                        .as_ref()
                        .map(|p| p.as_ref().map(|p| p.active_track.clone())),
                );
                x.accessor(
                    &row("handle"),
                    parts.as_ref().map(|p| p.as_ref().map(|p| p.thumb.clone())),
                );
                x.accessor(
                    &row("marks"),
                    parts.as_ref().map(|p| p.as_ref().map(|p| p.ticks)),
                );
            }
        }
        // What a progress bar draws: its groove, the filled part of a known
        // value, the whole bar of an unknown one and the value's text.
        for (enabled, also) in [(true, ""), (false, ", disabled")] {
            let bar = crate::widgets::progress_bar_look(r, enabled);
            let row = |part: &str| format!("crate::widgets::ProgressBar ({part}{also})");
            x.accessor(&row("groove"), bar.as_ref().map(|look| look.track.clone()));
            x.accessor(
                &row("filled part"),
                bar.as_ref().map(|look| look.fill.clone()),
            );
            x.accessor(
                &row("value unknown"),
                bar.as_ref().map(|look| look.busy.clone()),
            );
            x.accessor(
                &row("value unknown, stripes"),
                bar.as_ref().map(|look| look.stripes.clone()),
            );
            x.accessor(&row("text"), bar.as_ref().map(|look| look.label.clone()));
        }
        // What the check box and the radio button draw, by the check's
        // state, the pointer's and the focus's, and disabled: the box or
        // the circle, the mark's or the dot's paint, the label's colour;
        // and the focus ring.
        for (control, name, checks) in [
            (
                crate::widgets::Control::Checkbox,
                "Checkbox",
                &["off", "on", "mixed"][..],
            ),
            (crate::widgets::Control::Radio, "Radio", &["off", "on"][..]),
        ] {
            let look = crate::widgets::toggle_look(r, control);
            x.accessor(
                &format!("crate::widgets::{name} (ring)"),
                look.as_ref().map(|look| look.rings),
            );
            for (c, check) in checks.iter().enumerate() {
                for (p, pointer) in ["rest", "hovered", "pressed", "pressed by a key"]
                    .into_iter()
                    .enumerate()
                {
                    for (f, focus) in ["", ", focused", ", focused by key"]
                        .into_iter()
                        .enumerate()
                    {
                        let state = look.as_ref().map(|look| {
                            look.states
                                .get(c)
                                .and_then(|row| row.get(p))
                                .and_then(|row| row.get(f))
                                .cloned()
                        });
                        x.accessor(
                            &format!("crate::widgets::{name} ({check}, {pointer}{focus})"),
                            state,
                        );
                    }
                }
                x.accessor(
                    &format!("crate::widgets::{name} ({check}, disabled)"),
                    look.as_ref().map(|look| look.disabled.get(c).cloned()),
                );
            }
        }
        x.accessor("crate::switch (ring)", crate::mapping::switch_rings(r));
        // The expander's arrow at rest and hovered, closed and open: its
        // paint where stated; and what its header draws beside its style
        // function.
        for (state, name) in [
            (WidgetState::NONE, "rest"),
            (WidgetState::HOVER, "hovered"),
            (WidgetState::OPEN, "open"),
            (WidgetState::OPEN | WidgetState::HOVER, "open, hovered"),
        ] {
            x.accessor(
                &format!("crate::widgets::expander_arrow ({name})"),
                crate::widgets::MarkPaint::of(&r.expander.arrow(state)),
            );
        }
        let header = crate::widgets::expander_header_look(r);
        x.accessor(
            "crate::widgets::Button::expander_header (focus)",
            header.as_ref().map(|(focus, _, _)| focus),
        );
        x.accessor(
            "crate::widgets::Button::expander_header (arrow, disabled)",
            header.as_ref().map(|(_, arrow, _)| arrow),
        );
        x.accessor(
            "crate::widgets::Button::expander_header (arrow's box)",
            header.as_ref().map(|(_, _, around)| around),
        );
        x.accessor(
            "crate::widgets::NumberField, number_arrows (arrows)",
            crate::widgets::StepPaints::of(r),
        );
        x.accessor(
            "crate::widgets::NumberField, number_arrows (step buttons' boxes)",
            crate::widgets::step_boxes(r),
        );
        x.accessor(
            "crate::widgets::NumberField, number_arrows (step buttons)",
            crate::widgets::StepColumn::of(r),
        );
        // What the boxes draw: each part's box and its text colour
        // (`widgets::popover`, `status_bar`, `tool_bar`, `card`, `dialog`),
        // the group box with its title's, at rest and disabled.
        let title = r.group_box.title(WidgetState::NONE);
        let title_off = r.group_box.title(WidgetState::DISABLED);
        for (name, part, home, text) in [
            (
                "group_box",
                r.group_box.container(WidgetState::NONE),
                "group_box.container(NONE)",
                Some(&title),
            ),
            (
                "group_box (disabled)",
                r.group_box.container(WidgetState::DISABLED),
                "group_box.container(DISABLED)",
                Some(&title_off),
            ),
            (
                "popover",
                r.popover.panel.clone(),
                "popover.panel",
                Some(&r.popover.text),
            ),
            (
                "status_bar",
                r.status_bar.bar.clone(),
                "status_bar.bar",
                Some(&r.status_bar.label),
            ),
            (
                "tool_bar",
                r.toolbar.bar(WidgetState::NONE),
                "toolbar.bar(NONE)",
                Some(&r.toolbar.button_label(WidgetState::NONE)),
            ),
            (
                "card",
                r.card.container(WidgetState::NONE),
                "card.container(NONE)",
                None,
            ),
            (
                "dialog",
                r.dialog.panel.clone(),
                "dialog.panel",
                Some(&r.dialog.body),
            ),
            (
                "Tooltip",
                r.tooltip.panel.clone(),
                "tooltip.panel",
                Some(&r.tooltip.text),
            ),
        ] {
            x.accessor(
                &format!("crate::widgets::{name}"),
                crate::paint::Look::of(&part, home, text),
            );
        }
        x.accessor(
            "crate::widgets::Dialog",
            (crate::widgets::dialog_look(r), &r.dialog.title),
        );
        x.accessor(
            "crate::widgets::Popover (arrow)",
            crate::widgets::popover_arrow(r),
        );
        // The mark on a pane grid's splits.
        for (state, name) in [
            (WidgetState::NONE, "rest"),
            (WidgetState::HOVER, "hovered"),
            (WidgetState::HOVER | WidgetState::PRESSED, "dragged"),
            (WidgetState::DISABLED, "disabled"),
        ] {
            x.accessor(
                &format!("crate::widgets::pane_grid_splits ({name})"),
                crate::widgets::splitter_grip(r, state),
            );
        }
        x.accessor(
            "crate::widgets::pane_grid_splits (lines, disabled)",
            crate::widgets::pane_grid_line(r, true),
        );
        x.accessor(
            "crate::widgets::match_highlighted",
            crate::widgets::match_fill(r),
        );
        // The inner widget of a `RichText` is the application's.
        #[cfg(feature = "markdown")]
        x.accessor(
            "crate::widgets::RichText",
            crate::widgets::RichText::new(r, ()),
        );
        // What `iced_aw`'s slide bar is given: its groove and the part before
        // its value.
        let bar = iced_aw::widget::SlideBar::new(0.0..=1.0_f32, 0.0, |_| ());
        x.accessor(
            "crate::widgets::slide_bar",
            crate::widgets::slide_bar(r, bar)
                .map(|bar| (bar.background, bar.border_color, bar.color)),
        );
        // What the scroll area's bars draw, by the view's focus and the
        // bar's orientation: the groove and the handle off the bar, on the
        // groove, on the handle and held, their thicknesses with the motion
        // to each and the line's reach into the groove; and how the area
        // lays them out.
        for (view, view_name) in [
            (WidgetState::NONE, "focused view"),
            (WidgetState::UNFOCUSED_VIEW, "unfocused view"),
            (WidgetState::DISABLED, "disabled view"),
        ] {
            let look = crate::widgets::scroll_look(r, view);
            for (b, bar) in ["vertical", "horizontal"].into_iter().enumerate() {
                let bar_look = look.as_ref().map(|look| look.bars.get(b).cloned());
                x.accessor(
                    &format!("crate::widgets::scroll ({view_name}, {bar}, groove)"),
                    bar_look
                        .as_ref()
                        .map(|l| l.as_ref().map(|l| (l.tracks.clone(), l.grooves, l.inside))),
                );
                for (p, pointer) in ["rest", "on the groove", "on the handle", "held"]
                    .into_iter()
                    .enumerate()
                {
                    x.accessor(
                        &format!("crate::widgets::scroll ({view_name}, {bar}, handle, {pointer})"),
                        bar_look.as_ref().map(|l| {
                            l.as_ref()
                                .map(|l| (l.thumbs.get(p).cloned(), l.handles.get(p).copied()))
                        }),
                    );
                }
            }
            x.accessor(
                &format!("crate::widgets::scroll ({view_name}, layout)"),
                look.as_ref()
                    .map(|l| (l.min_thumb_length, l.overlay, l.rtl, l.chaining)),
            );
        }
        // What the text field and the text area paint over iced's: the
        // caret, the selected text, and the selection while the window is
        // in the background.
        let text = crate::widgets::text_look(r);
        x.accessor(
            "crate::widgets::TextField, TextArea (caret)",
            text.as_ref().map(|look| look.caret),
        );
        x.accessor(
            "crate::widgets::TextField, TextArea (selected text)",
            text.as_ref().map(|look| look.selected),
        );
        x.accessor(
            "crate::widgets::TextField, TextArea (background window's selection, \
             colors.text_selection's, else the focused one)",
            text.as_ref().map(|look| look.unfocused_background),
        );
        x.accessor(
            "crate::widgets::TextField, TextArea (background window's selected text, \
             colors.text_selection's, else the focused one)",
            text.as_ref().map(|look| look.unfocused_foreground),
        );
        x.accessor(
            "crate::widgets::TextField (ring)",
            crate::widgets::field_rings(r, |state| r.input.field(state), RingHomes::INPUT),
        );
        x.accessor(
            "crate::widgets::TextArea (ring)",
            crate::widgets::field_rings(r, |state| r.text_area.field(state), RingHomes::TEXT_AREA),
        );
        // What the drop-down and the editable combo box draw: the field by
        // open or not, the pointer's state and the focus's, and disabled;
        // its placeholder and ring; the editable box's arrow; the open
        // list's panel and its rows at rest, current and pressed.
        let drop_down = crate::widgets::drop_down_look(r);
        let field = |enabled: bool, open: bool, pointer: usize, focus: usize| {
            let look = drop_down.as_ref().map(|look| {
                let mut field = look.field(enabled, open, pointer, focus, None)?;
                let placeholder = field.placeholder.take();
                Some((field, placeholder))
            });
            look.map(|look| look.map_or((None, None), |(field, hint)| (Some(field), hint)))
        };
        for (open, open_name) in ["closed", "open"].into_iter().enumerate() {
            for (pointer, pointer_name) in ["rest", "hovered", "pressed"].into_iter().enumerate() {
                for (focus, focus_name) in ["", ", focused", ", focused by key"]
                    .into_iter()
                    .enumerate()
                {
                    x.accessor(
                        &format!(
                            "crate::widgets::DropDown (field, {open_name}, {pointer_name}{focus_name})"
                        ),
                        field(true, open == 1, pointer, focus).map(|(field, _)| field),
                    );
                }
            }
        }
        x.accessor(
            "crate::widgets::DropDown (field, disabled)",
            field(false, false, 0, 0).map(|(field, _)| field),
        );
        x.accessor(
            "crate::widgets::DropDown (placeholder)",
            field(true, false, 0, 0).map(|(_, placeholder)| placeholder),
        );
        x.accessor(
            "crate::widgets::DropDown (placeholder, disabled)",
            field(false, false, 0, 0).map(|(_, placeholder)| placeholder),
        );
        x.accessor(
            "crate::widgets::DropDown (ring)",
            drop_down.as_ref().map(|look| look.rings),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow)",
            drop_down.as_ref().map(|look| look.edit_arrow),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow's box)",
            drop_down.as_ref().map(|look| look.edit_area.clone()),
        );
        x.accessor(
            "crate::widgets::DropDown, ComboBox (list panel)",
            drop_down.as_ref().map(|look| look.list.panel.clone()),
        );
        for (row, name) in ["rest", "current", "current, pressed"]
            .into_iter()
            .enumerate()
        {
            x.accessor(
                &format!("crate::widgets::DropDown, ComboBox (list row, {name})"),
                drop_down
                    .as_ref()
                    .map(|look| look.list.rows.get(row).cloned()),
            );
        }
        x.accessor(
            "crate::widgets::DropDown, ComboBox (chosen row's bar)",
            drop_down.as_ref().map(|look| look.list.bars.clone()),
        );
        x.accessor(
            "crate::widgets::DropDown, ComboBox (chosen row's mark)",
            drop_down.as_ref().map(|look| look.list.check.clone()),
        );
        x.accessor(
            "crate::widgets::DropDown, ComboBox (list rows' icons)",
            drop_down.as_ref().map(|look| look.list.icons),
        );
        // What a menu's rows, separators, headings and shadow and a menu
        // bar's titles draw.
        for (accessor, value) in crate::widgets::menu::walked(r) {
            x.accessor(&accessor, value);
        }
        #[cfg(feature = "spinner")]
        {
            let spinner = crate::spinner_look(r);
            x.accessor(
                "crate::Spinner (arc, bundled tint)",
                spinner.as_ref().map(|look| look.color),
            );
            x.accessor(
                "crate::Spinner (freedesktop currentColor)",
                spinner.as_ref().map(|look| look.current_color),
            );
            x.accessor(
                "crate::Spinner (ring under the arc)",
                spinner.as_ref().map(|look| look.arc.ring),
            );
        }

        let s = &t;
        x.style(
            s,
            "styles::button",
            styles::button(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_primary",
            styles::button_primary(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_default",
            styles::button_default(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_danger",
            styles::button_danger(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_success",
            styles::button_success(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_warning",
            styles::button_warning(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_link",
            styles::button_link(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::link(visited)",
            styles::link(r, true),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_background",
            styles::button_background(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_toggle",
            flagged(|checked| styles::button_toggle(r, checked)),
            BUTTON_TOGGLE_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::toolbar_button",
            flagged(|checked| styles::toolbar_button(r, checked)),
            TOOLBAR_BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::button_flat",
            flagged(|checked| styles::button_flat(r, checked)),
            BUTTON_TOGGLE_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::expander",
            styles::expander(r),
            BUTTON_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::segment",
            flagged(|selected| styles::segment(r, selected, SegmentPosition::Middle)),
            SEGMENT_STATUSES,
            button_texts,
        );
        x.style(
            s,
            "styles::text_input",
            styles::text_input(r),
            TEXT_INPUT_STATUSES,
            text_input_texts,
        );
        x.style(
            s,
            "styles::text_editor",
            styles::text_editor(r),
            TEXT_EDITOR_STATUSES,
            text_editor_texts,
        );
        x.style(
            s,
            "styles::checkbox",
            styles::checkbox(r),
            CHECKBOX_STATUSES,
            checkbox_texts,
        );
        x.style(
            s,
            "styles::radio",
            styles::radio(r),
            RADIO_STATUSES,
            radio_texts,
        );
        x.style(
            s,
            "styles::toggler",
            styles::toggler(r),
            TOGGLER_STATUSES,
            toggler_texts,
        );
        // The switch's track while a key holds it, the pointer away, off
        // and on, over the window as `crate::switch` draws it.
        x.style(
            s,
            "crate::switch (pressed by a key)",
            r.colors
                .window
                .background
                .map(crate::to_color)
                .ok_or(crate::Unmapped("colors.window.background"))
                .and_then(|window| {
                    let by_key = WidgetState::FOCUS_VISIBLE;
                    crate::mapping::styles::toggler_pressed_over(r, window, by_key)
                }),
            &[false, true],
            toggler_texts,
        );
        x.style(
            s,
            "styles::pick_list",
            styles::pick_list(r),
            PICK_LIST_STATUSES,
            pick_list_texts,
        );
        x.style(
            s,
            "styles::menu",
            styles::menu(r).map(statusless),
            &[()],
            menu_texts,
        );
        x.style(
            s,
            "styles::slider",
            styles::slider(r),
            SLIDER_STATUSES,
            slider_texts,
        );
        x.style(
            s,
            "styles::vertical_slider",
            styles::vertical_slider(r),
            SLIDER_STATUSES,
            slider_texts,
        );
        x.style(
            s,
            "styles::scrollable",
            styles::scrollable(r, WidgetState::NONE),
            &scrollable_statuses(),
            scrollable_texts,
        );
        x.style(
            s,
            "styles::scrollable(UNFOCUSED_VIEW)",
            styles::scrollable(r, WidgetState::UNFOCUSED_VIEW),
            &scrollable_statuses(),
            scrollable_texts,
        );
        x.style(
            s,
            "styles::segmented_control",
            by_flag(|disabled| styles::segmented_control(r, disabled)),
            SEGMENTED_CONTROL_STATUSES,
            container_texts,
        );
        x.style(
            s,
            "styles::segment_separator",
            by_flag(|disabled| styles::segment_separator(r, disabled)),
            SEGMENTED_CONTROL_STATUSES,
            container_texts,
        );
        x.style(
            s,
            "styles::expander_frame",
            styles::expander_frame(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::tooltip",
            styles::tooltip(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::container_card",
            styles::container_card(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::dialog",
            styles::dialog(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::toolbar",
            styles::toolbar(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::progress_bar",
            styles::progress_bar(r).map(statusless),
            &[()],
            progress_bar_texts,
        );
        for (role, name) in STATUS_ROLES {
            x.style(
                s,
                &format!("styles::container_status({name})"),
                styles::container_status(r, role).map(statusless),
                &[()],
                container_texts,
            );
            x.style(
                s,
                &format!("styles::checkbox_status({name})"),
                styles::checkbox_status(r, role),
                CHECKBOX_STATUSES,
                checkbox_texts,
            );
            x.style(
                s,
                &format!("styles::progress_bar_status({name})"),
                styles::progress_bar_status(r, role).map(statusless),
                &[()],
                progress_bar_texts,
            );
        }
        x.style(
            s,
            "styles::rule",
            Ok(statusless(styles::rule(r))),
            &[()],
            rule_texts,
        );
        x.style(
            s,
            "styles::toolbar_rule",
            styles::toolbar_rule(r).map(statusless),
            &[()],
            rule_texts,
        );
        x.style(
            s,
            "styles::pane_grid",
            styles::pane_grid(r).map(statusless),
            &[()],
            pane_grid_texts,
        );
        x.style(
            s,
            "widgets::pane_grid_lines",
            crate::widgets::pane_grid_lines_style(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::pane",
            styles::pane(r).map(statusless),
            &[()],
            container_texts,
        );
        x.style(
            s,
            "styles::application",
            styles::application(r).map(statusless),
            &[()],
            application_texts,
        );
        x.style(
            s,
            "styles::aw::card",
            styles::aw::card(r),
            AW_STATUSES,
            aw_card_texts,
        );
        x.style(
            s,
            "styles::aw::menu",
            styles::aw::menu(r),
            AW_STATUSES,
            aw_menu_texts,
        );
        x.style(
            s,
            "styles::aw::tab_bar",
            styles::aw::tab_bar(r),
            AW_STATUSES,
            aw_tab_bar_texts,
        );
        x.style(
            s,
            "styles::aw::sidebar",
            styles::aw::sidebar(r),
            AW_STATUSES,
            aw_sidebar_texts,
        );
        x.style(
            s,
            "styles::aw::selection_list",
            styles::aw::selection_list(r),
            AW_STATUSES,
            aw_selection_list_texts,
        );
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            x.style(
                s,
                &format!("styles::aw::badge({kind:?})"),
                styles::aw::badge(r, kind),
                AW_STATUSES,
                aw_badge_texts,
            );
        }
        x.style(
            s,
            "styles::aw::labeled_frame",
            styles::aw::labeled_frame(r).map(statusless),
            &[()],
            aw_labeled_frame_texts,
        );
        x.style(
            s,
            "styles::aw::date_picker",
            styles::aw::date_picker(r),
            AW_STATUSES,
            aw_date_picker_texts,
        );
        x.style(
            s,
            "styles::aw::color_picker",
            styles::aw::color_picker(r),
            AW_STATUSES,
            aw_color_picker_texts,
        );
        x.style(
            s,
            "styles::aw::time_picker",
            styles::aw::time_picker(r),
            AW_STATUSES,
            aw_time_picker_texts,
        );
        x.style(
            s,
            "styles::aw::spinner",
            Ok(statusless(styles::aw::spinner(r))),
            &[()],
            container_texts,
        );
        x
    }

    /// The rows, under each status, whose text differs between two readings.
    fn moved(&self, other: &Self) -> BTreeSet<Reached> {
        self.0
            .iter()
            .filter(|(key, text)| other.0.get(*key) != Some(*text))
            .map(|(key, _)| key.clone())
            .chain(
                other
                    .0
                    .keys()
                    .filter(|key| !self.0.contains_key(*key))
                    .cloned(),
            )
            .collect()
    }
}

/// What the colour-home walk finds over the platform presets in both
/// schemes.
struct HomeReach {
    /// The combinations' names, `<preset>/<scheme>`, in the walk's order.
    labels: Vec<String>,
    /// Every colour home, with the 0.7.2 colour leaves the export places
    /// there (none for a state query no 0.7.2 leaf has).
    homes: BTreeMap<String, Vec<String>>,
    /// Per home, each row and status a colour there moves, with the bases
    /// (indices into `labels`) it moves it in.
    moves: BTreeMap<String, BTreeMap<Reached, BTreeSet<usize>>>,
    /// The homes no patch states a colour at, with the base it failed in.
    unpatched: BTreeMap<String, String>,
}

/// The colour homes, with the 0.7.2 colour leaves at each: the homes
/// `contract-homes.toml` lists and their `leaves`, read as fixed data.
///
/// The list was made by the 0.7.2 walk (the homes the table of homes named
/// for the colour leaves of a bundled preset's serialised 0.7.2 theme) and
/// the state queries the 0.8.0 style functions ask that it named for none;
/// with the 0.7.2 model gone, each regeneration writes it back unchanged.
/// So that a home deleted from the file is not a home the walk stops
/// asking about, the file must list [`HOMES_LISTED`] of them.
fn colour_homes() -> Result<BTreeMap<String, Vec<String>>, String> {
    let file: toml::Table = CONTRACT_HOMES
        .parse()
        .map_err(|e| format!("contract-homes.toml does not parse: {e}"))?;
    let listed = file
        .get("homes")
        .and_then(toml::Value::as_table)
        .ok_or("contract-homes.toml has no homes")?;
    let mut homes = BTreeMap::new();
    for (home, table) in listed {
        let mut leaves = Vec::new();
        if let Some(value) = table.get("leaves") {
            let items = value
                .as_array()
                .ok_or_else(|| format!("{home}: leaves is not an array"))?;
            for item in items {
                let leaf = item
                    .as_str()
                    .ok_or_else(|| format!("{home}: a leaf is not a string"))?;
                leaves.push(leaf.to_owned());
            }
        }
        homes.insert(home.clone(), leaves);
    }
    if homes.len() != HOMES_LISTED {
        return Err(format!(
            "contract-homes.toml lists {} colour homes, not the {HOMES_LISTED} the walk \
             takes as fixed data",
            homes.len()
        ));
    }
    Ok(homes)
}

/// State each colour of [`COLOURS`] at every colour home in every base, and
/// record the rows that tell them apart.
///
/// Each of the eight platform presets in both schemes is a base. A row a
/// home reaches in one base is not reached in every base (a soft state's
/// rule the preset states, a stroke it leaves unstated), which the export
/// records. The bases are independent, so each is walked on a thread of its
/// own.
fn reach_homes() -> Result<HomeReach, String> {
    let homes = colour_homes()?;
    let bases: Vec<(String, native_theme::ResolvedTheme)> = native_theme::Preset::ALL
        .iter()
        .flat_map(|&preset| {
            let key = preset.as_str();
            [
                ("light", ThemeContext::light()),
                ("dark", ThemeContext::dark()),
            ]
            .map(|(scheme, ctx)| {
                (
                    format!("{key}/{scheme}"),
                    native_theme::Theme::preset(preset).resolve(&ctx),
                )
            })
        })
        .collect();

    type Found = (
        BTreeMap<String, BTreeSet<Reached>>,
        BTreeMap<String, String>,
    );
    let per_base: Vec<Found> = std::thread::scope(|scope| {
        let walks: Vec<_> = bases
            .iter()
            .map(|(label, r)| {
                let homes = &homes;
                scope.spawn(move || {
                    let mut moved = BTreeMap::new();
                    let mut unpatched = BTreeMap::new();
                    for home in homes.keys() {
                        let readings: Option<Vec<Reading>> = COLOURS
                            .iter()
                            .map(|colour| with_home(r, home, colour).map(|p| Reading::of(&p)))
                            .collect();
                        let Some(readings) = readings else {
                            unpatched.insert(home.clone(), label.clone());
                            continue;
                        };
                        let rows: BTreeSet<Reached> = readings
                            .split_first()
                            .map(|(first, rest)| {
                                rest.iter().flat_map(|other| first.moved(other)).collect()
                            })
                            .unwrap_or_default();
                        if !rows.is_empty() {
                            moved.insert(home.clone(), rows);
                        }
                    }
                    (moved, unpatched)
                })
            })
            .collect();
        walks
            .into_iter()
            .map(|walk| {
                walk.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });

    let mut moves: BTreeMap<String, BTreeMap<Reached, BTreeSet<usize>>> = BTreeMap::new();
    let mut unpatched = BTreeMap::new();
    for (i, (moved, failed)) in per_base.into_iter().enumerate() {
        for (home, rows) in moved {
            let entry = moves.entry(home).or_default();
            for row in rows {
                entry.entry(row).or_default().insert(i);
            }
        }
        for (home, label) in failed {
            unpatched.entry(home).or_insert(label);
        }
    }
    Ok(HomeReach {
        labels: bases.into_iter().map(|(label, _)| label).collect(),
        homes,
        moves,
        unpatched,
    })
}

/// The entry that names a home no row reads: [`UNREAD_HOMES`]'s, else
/// [`LEAF_HOMES`]'s (the table, the entry, the kind, the reason).
fn home_naming(home: &str) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    if let Some(entry) = UNREAD_HOMES.iter().find(|e| e.home == home) {
        return Some(("UNREAD_HOMES", entry.home, entry.kind, entry.why));
    }
    LEAF_HOMES
        .iter()
        .find(|e| e.home == home)
        .map(|e| (e.table, e.entry, e.kind, e.why))
}

/// `contract-homes.toml` as the walk finds it.
fn render_contract_homes(reach: &HomeReach) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = write!(
        out,
        "\
# connectors/native-theme-iced/contract-homes.toml -- generated; do not edit.
# Written by `{REGENERATE_HOMES}`
# from the contract's colour-home walk (src/contract/homes.rs, `reach_homes`), and held to it
# by `every_colour_home_moves_a_row_or_is_named`, which fails while the two differ. That test
# exists only with `--features iced_aw` (check_release's and CI's `iced_aw,watch,native`
# run); a default `cargo test` does not compare the file.
# The iced showcase reads it for the colour rows of its Widget Info.
#
# Every colour home this file lists, which the walk reads back as fixed data -- the homes
# the table of homes (native-theme/tests/next_homes.toml, removed at the 0.8.0 cut)
# named for the 0.7.2 model's colour leaves (those of a
# bundled preset's serialised ResolvedTheme), and the state queries the 0.8.0 style
# functions ask that it named for none -- stated in
# each of the {} platform preset/scheme combinations in two opaque colours and a translucent
# one in turn (a patch as showcase-support's `home_patch_toml` writes it; the focus ring's
# and a text style's colour written into the resolved theme), is a [homes.\"<home>\"] table:
#   leaves: the 0.7.2 colour leaves next_homes.toml placed at the home, read back with the
#           home; absent for a state query it named for none;
#   moves: each row of the 0.8.0 path (`native_theme_iced`) the colours tell apart, as
#          {{ row, statuses, except }}:
#     row       a palette slot (`palette.*`, `extended.*`), a colour accessor or the
#               connector's own widget (`crate::<fn>`), or a field of a style
#               function's output (`styles::<fn>.<field>`; a border is
#               the whole border);
#     statuses  the widget statuses, as `{{:?}}` writes them, it moves the row under;
#               absent for a row that takes no status;
#     except    the combinations (`<preset>/<scheme>`) in which it does not move the row
#               under those statuses; absent where it moves it in all {}.
#   excepted: where EXCEPTED_HOMES (src/contract/homes.rs) explains a preset an except list
#             names, per entry {{ row, preset, why }}: the row, the preset and the reason;
#             absent where it explains none.
#   A home that moves no row in any combination, or that no patch states a colour at, has
#   instead the entry that names it:
#     named     UNREAD_HOMES (src/contract/homes.rs), or UNREAD_COLOURS or UNREACHABLE,
#               the 0.7.2 tables, for a 0.7.2 leaf the home holds (LEAF_HOMES, by home);
#     entry     the entry's name;
#     kind      why: no receiver, inherited, no widget, ruled, fallback of <option>, read at
#               another query, not read, or no patch (the walk cannot state a colour there);
#     why       the entry's evidence.
# Every row a home moves is a [rows.\"<row>\"] table: homes, the homes that move it, and cfg,
# the feature it exists under where a build can lack it.
# combinations lists the {} combinations' names, in the walk's order.

combinations = {}
",
        reach.labels.len(),
        reach.labels.len(),
        reach.labels.len(),
        toml_strings(reach.labels.iter().map(String::as_str))
    );
    for (home, keys) in &reach.homes {
        let _ = write!(out, "\n[homes.{}]\n", toml_string(home));
        if !keys.is_empty() {
            let _ = writeln!(
                out,
                "leaves = {}",
                toml_strings(keys.iter().map(String::as_str))
            );
        }
        match reach.moves.get(home) {
            Some(rows) => {
                render_moves(&mut out, rows, &reach.labels);
                render_excepted(&mut out, home);
            }
            None => {
                if let Some((named, entry, kind, why)) = home_naming(home) {
                    render_named(&mut out, named, entry, kind, why);
                }
            }
        }
    }
    render_rows(&mut out, &reach.moves, "homes");
    out
}

/// The `excepted` array the export gives `home` where [`EXCEPTED_HOMES`]
/// explains a preset of its `except` lists; nothing where it explains none.
fn render_excepted(out: &mut String, home: &str) {
    use std::fmt::Write as _;

    let mut entries = EXCEPTED_HOMES.iter().filter(|e| e.home == home).peekable();
    if entries.peek().is_none() {
        return;
    }
    out.push_str("excepted = [\n");
    for e in entries {
        let _ = writeln!(
            out,
            "  {{ row = {}, preset = {}, why = {} }},",
            toml_string(e.row),
            toml_string(e.preset),
            toml_string(e.why)
        );
    }
    out.push_str("]\n");
}

/// Whether `home` leaves `row` unmoved, under some status, in a combination
/// of `preset` that it moves it in elsewhere: the case an [`EXCEPTED_HOMES`]
/// entry explains.
fn excepts(reach: &HomeReach, home: &str, row: &str, preset: &str) -> bool {
    let prefix = format!("{preset}/");
    reach.moves.get(home).is_some_and(|rows| {
        rows.iter()
            .filter(|(key, _)| key.row == row)
            .any(|(_, bases)| {
                reach
                    .labels
                    .iter()
                    .enumerate()
                    .any(|(i, label)| label.starts_with(&prefix) && !bases.contains(&i))
            })
    })
}

/// Rewrites `contract-homes.toml` from the walk; run on purpose, with every
/// feature, as `REGENERATE_HOMES` spells it.
#[test]
#[ignore = "rewrites contract-homes.toml; run on purpose"]
fn regenerate_contract_homes() -> Result<(), String> {
    let reach = reach_homes()?;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/contract-homes.toml");
    std::fs::write(path, render_contract_homes(&reach)).map_err(|e| format!("write {path}: {e}"))
}

/// The 0.8.0 half of M1-T7-03: every colour home of the 0.8.0 model moves a
/// row of the 0.8.0 path, or a table says why it does not.
///
/// A home is stated in two opaque colours and a translucent one in turn on
/// each platform preset in both schemes ([`reach_homes`]); it moves a row in
/// a status where the row's text tells two of them apart. Every home that
/// moves no row must be named, by [`UNREAD_HOMES`] or [`LEAF_HOMES`], and
/// so must every home no patch reaches, by [`LEAF_HOMES`] or an
/// [`UNREAD_HOMES`] entry of the kind "no patch". An entry of either that
/// names a home a row reads is stale, and so is "no patch" for a home a
/// patch reaches, an entry that names no colour home or one another entry
/// names already (in either table), and an
/// [`EXCEPTED_HOMES`] entry whose preset no `except` list of its home's row
/// names.
///
/// And `contract-homes.toml`, the walk's export, must be what the walk
/// finds: a file that differs fails, naming the command that rewrites it.
/// The test exists only with `--features iced_aw`, and compares the file
/// only with `spinner` as well, the default feature the `Spinner` rows need.
#[test]
fn every_colour_home_moves_a_row_or_is_named() -> Result<(), String> {
    let started = std::time::Instant::now();
    let reach = reach_homes()?;
    let mut failures = Vec::new();
    let (mut moving, mut named) = (0, 0);
    for (home, keys) in &reach.homes {
        let entry = UNREAD_HOMES.iter().find(|e| e.home == home.as_str());
        let listed = if entry.is_some() {
            Some("UNREAD_HOMES")
        } else {
            LEAF_HOMES
                .iter()
                .any(|e| e.home == home.as_str())
                .then_some("LEAF_HOMES")
        };
        let unpatched = reach.unpatched.get(home);
        match (unpatched, entry.map(|e| e.kind)) {
            (Some(label), Some(kind)) if kind != "no patch" => failures.push(format!(
                "{home}: no patch states a colour there (on {label}), yet UNREAD_HOMES \
                 names it {kind}"
            )),
            (Some(label), None) if home_naming(home).is_none() => failures.push(format!(
                "{home}: no patch states a colour there (on {label}), and no table names it"
            )),
            (None, Some("no patch")) => failures.push(format!(
                "{home}: UNREAD_HOMES says no patch states a colour there, yet one does"
            )),
            _ => {}
        }
        if unpatched.is_some() {
            named += 1;
            continue;
        }
        match (reach.moves.get(home), home_naming(home)) {
            (Some(rows), _) => {
                moving += 1;
                if let Some(table) = listed {
                    failures.push(format!(
                        "{home}: moves {} yet {table} names it",
                        rows.keys()
                            .map(Reached::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
            (None, Some(_)) => named += 1,
            (None, None) => failures.push(format!(
                "{home} (holding {}): moves no row, and no table names it",
                if keys.is_empty() {
                    "no 0.7.2 leaf".to_owned()
                } else {
                    keys.join(", ")
                }
            )),
        }
    }
    let entries = UNREAD_HOMES
        .iter()
        .map(|e| ("UNREAD_HOMES", e.home))
        .chain(LEAF_HOMES.iter().map(|e| ("LEAF_HOMES", e.home)));
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for (table, home) in entries {
        if !reach.homes.contains_key(home) {
            failures.push(format!("{table} names {home}, which is no colour home"));
        }
        if let Some(first) = seen.insert(home, table) {
            failures.push(format!(
                "{table} names {home}, which {first} names already; a home is named once"
            ));
        }
    }
    for entry in EXCEPTED_HOMES {
        if !excepts(&reach, entry.home, entry.row, entry.preset) {
            failures.push(format!(
                "EXCEPTED_HOMES explains {} under {} on {}, which no except list names",
                entry.row, entry.home, entry.preset
            ));
        }
    }
    #[cfg(feature = "spinner")]
    if CONTRACT_HOMES != render_contract_homes(&reach) {
        failures.push(format!(
            "contract-homes.toml differs from what the colour-home walk finds; run \
             `{REGENERATE_HOMES}`"
        ));
    }
    println!(
        "{} colour homes: {moving} move a row, {named} named; {} rows; {:.2?}",
        reach.homes.len(),
        reach
            .moves
            .values()
            .flat_map(BTreeMap::keys)
            .map(|k| &k.row)
            .collect::<BTreeSet<_>>()
            .len(),
        started.elapsed()
    );
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} colour-home classification(s) do not hold:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}
