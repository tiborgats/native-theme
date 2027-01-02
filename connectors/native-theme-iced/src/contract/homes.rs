//! The contract's export on the 0.8.0 model: per colour home of
//! [`native_theme::ResolvedTheme`], the rows of the 0.8.0 path
//! (the crate root's functions, its `styles::*` outputs, its palette and its colour
//! accessors) a colour stated there moves, under which statuses, and the
//! platform presets in which it does not. Exported as `contract-homes.toml`
//! at the crate root and held to the walk by
//! `every_colour_home_moves_a_row_or_is_named`.
//!
//! The homes walked are every one a platform preset states a colour at, in
//! either scheme, as its serialised form holds them ([`places`]), a ruled
//! part's at each query a rule of it answers, and the showcases' listed
//! elements' ([`colour_homes`]): a colour a preset states is looked at
//! though nothing of the connector asks for it.
//!
//! A home that moves no row is explained by a rule the test holds to the
//! walk, or the test fails: another home that moves a row states the same
//! colour wherever a preset states this one ([`equal_home`]), so what is
//! drawn is drawn right, or [`UNREAD_HOMES`] says of a group of homes why
//! nothing reads them, with the evidence.
//!
//! The rows are named as the 0.7.2 walk named them ([`Reached`]): a palette
//! slot by its path ([`palette_slots`]), `styles::<fn>.<field>` for a field
//! of `crate::styles::<fn>`'s output, `crate::<fn>` for the colour
//! accessor `crate::<fn>`. The export is written by [`render_moves`],
//! [`render_named`] and [`render_rows`], the reasons of its `except` lists
//! by [`render_excepted`].

use super::places::{Place, Query, places};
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
use native_theme_showcase_support::elements::elements;
use native_theme_showcase_support::patch::home_patch_toml;
use native_theme_showcase_support::values::{StatedFont, home_value, theme_json};

/// The exported home-to-row map as committed: the iced showcase reads it to
/// name the rows a colour home moves in its Widget Info.
const CONTRACT_HOMES: &str = include_str!("../../contract-homes.toml");

/// The command that rewrites `contract-homes.toml`, which
/// `every_colour_home_moves_a_row_or_is_named` names when the file is stale.
const REGENERATE_HOMES: &str =
    "cargo test -p native-theme-iced --all-features --lib -- --ignored regenerate_contract_homes";

/// Whether this build has every row of the walk: the `Spinner`'s and the
/// `RichText`'s exist under a feature each, and a home only they read moves
/// nothing without them.
const WHOLE: bool = cfg!(all(feature = "spinner", feature = "markdown"));

/// A home that moves no row and another that does and states the same colour
/// wherever a preset states the first ([`equal_home`]): a global role and
/// the part that takes it, or two parts of one look. Both end in `*` where
/// the pair holds for every ending.
///
/// Of one part, a home needs no entry: the next home by its rules is
/// compared.
const EQUAL_HOMES: &[(&str, &str)] = &[
    ("calendar.title.color", "colors.window.foreground"),
    (
        "colors.header.foreground",
        "toolbar.button_label(NONE).color",
    ),
    ("colors.link_visited", "link.label(VISITED).color"),
    ("colors.tooltip.background", "tooltip.panel.fill"),
    ("colors.tooltip.foreground", "tooltip.text.color"),
    ("colors.view.foreground", "list.item_label(NONE).color"),
    (
        "colors.view.foreground_muted",
        "input.placeholder(NONE).color",
    ),
    ("list.item_check*", "checkbox.indicator*"),
    ("rich_text.link.color", "colors.link"),
    ("typography.body.color", "colors.window.foreground"),
    ("typography.monospace.color", "colors.window.foreground"),
];

/// Homes that move no row in any preset, and why: the kind of reason the
/// showcase words its route by, and the evidence.
///
/// A name that ends in `*` is every home it begins; where it holds a query,
/// of every home of that part that asks for its states, whatever others
/// beside them, and for its matcher where it has one
/// (`input.field(PRESSED).*`, [`names`]). A home named that does move a row
/// fails the test, so a name holds no more than its reason explains.
struct UnreadHomes {
    homes: &'static [&'static str],
    kind: &'static str,
    why: &'static str,
}

const UNREAD_HOMES: &[UnreadHomes] = &[
    // Widgets and parts nothing of iced or of the connector draws.
    UnreadHomes {
        homes: &["breadcrumb.*", "tag.*"],
        kind: "no widget",
        why: "iced and `iced_aw` have no breadcrumb bar and no tag, and the connector has no \
             widget of either",
    },
    UnreadHomes {
        homes: &["tree.*"],
        kind: "no widget",
        why: "iced and `iced_aw` have no tree view, and the connector has none: its lists and \
             tables have rows of one level",
    },
    UnreadHomes {
        homes: &["input.helper_text*", "text_area.helper_text*"],
        kind: "no widget",
        why: "`widgets::TextField` and `TextArea` are the field alone; a line under it is the \
             application's own text",
    },
    UnreadHomes {
        homes: &["expander.content*"],
        kind: "no widget",
        why: "the connector has an expander's header and frame (`widgets::Button::expander_header`, \
             `styles::expander_frame`) and no expander: what stands open under the header is the \
             application's own",
    },
    UnreadHomes {
        homes: &["list.drop_indicator*"],
        kind: "no widget",
        why: "no list, table or tree of the connector takes a dragged row, so none marks where \
             one would drop",
    },
    UnreadHomes {
        homes: &["tab.close_button*", "tab.close_icon*"],
        kind: "not read",
        why: "`widgets::TabBar` draws no close button (README, `widgets::TabBar`)",
    },
    UnreadHomes {
        homes: &[
            "toolbar.handle*",
            "toolbar.extension_button*",
            "toolbar.extension_arrow*",
        ],
        kind: "no widget",
        why: "`widgets::tool_bar` is the bar's box: it is not moved by a handle and folds no \
             button away behind another",
    },
    UnreadHomes {
        homes: &[
            "button.body(NONE; variant=Secondary).*",
            "button.body(NONE; variant=Outlined).*",
            "button.body(NONE; variant=Glass).*",
        ],
        kind: "no widget",
        why: "`widgets::ButtonKind` has no secondary, outlined or glass button, and no style \
             function is one's",
    },
    UnreadHomes {
        homes: &["button.body(DEFAULT; variant=Flat).fill*"],
        kind: "no widget",
        why: "the connector's default button is the push button's \
             (`widgets::ButtonKind::Default`), none a flat one",
    },
    UnreadHomes {
        homes: &[
            "button.body(CHECKED; variant=Primary).*",
            "button.label(CHECKED; variant=Primary).*",
        ],
        kind: "no widget",
        why: "a button that is on is the push, the flat or the tool button: \
             `styles::button_primary` takes no `checked`",
    },
    UnreadHomes {
        homes: &[
            "rich_text.rule.*",
            "rich_text.table*",
            "rich_text.task_box*",
        ],
        kind: "no widget",
        why: "`widgets::RichText` draws a document's lists, quotes and inline code; a rule, a \
             table and a task's check box are iced's own (src/widgets/rich_text.rs, `RichText`)",
    },
    UnreadHomes {
        homes: &[
            "message.label*",
            "message.container(NONE).fill*",
            "message.container(DISABLED).stroke*",
            "message.container(NONE; variant=Information).stroke.color",
        ],
        kind: "no widget",
        why: "a message is the application's `widgets::part_box` of `message.container` with its \
             own text and `widgets::message_icon`; `styles::container_status` takes the line and \
             the corners of the error, success and warning kinds alone and fills with the status \
             role",
    },
    // States iced or the connector's widget does not have.
    UnreadHomes {
        homes: &["input.field(PRESSED).*", "text_area.field(PRESSED).*"],
        kind: "ruled",
        why: "iced's text input and text editor tell no press: `Active`, `Hovered`, `Focused` \
             and `Disabled` are their statuses (`iced_widget-0.14.2/src/text_input.rs` and \
             `text_editor.rs`, `Status`)",
    },
    UnreadHomes {
        homes: &["badge.container(DISABLED).*", "badge.label(DISABLED).*"],
        kind: "ruled",
        why: "`iced_aw`'s badge is under the pointer or not and never disabled \
             (`iced_aw-0.14.1/src/widget/badge.rs`, `update`)",
    },
    UnreadHomes {
        homes: &[
            "card.container(HOVER).*",
            "card.container(PRESSED).*",
            "card.container(DISABLED).*",
            "card.container(NONE).focus*",
        ],
        kind: "ruled",
        why: "a card is iced's `container`, which takes no focus and whose style is told no \
             status (`iced_widget-0.14.2/src/container.rs`, `Catalog::style`)",
    },
    UnreadHomes {
        homes: &["radio.indicator(INDETERMINATE).*"],
        kind: "ruled",
        why: "a radio button is on or off: the check box alone is drawn mixed \
             (src/widgets/checkbox.rs, `Control::checks`)",
    },
    UnreadHomes {
        homes: &["menu.separator(DISABLED).*"],
        kind: "ruled",
        why: "a menu's rows are disabled one by one, and its separators are none of them \
             (`widgets::menu::separator`)",
    },
    UnreadHomes {
        homes: &[
            "combo_box.item_label(DISABLED).*",
            "combo_box.item_icon(DISABLED).*",
            "combo_box.item_check(DISABLED).*",
        ],
        kind: "ruled",
        why: "`widgets::DropDown` and `ComboBox` have no disabled row in an open list",
    },
    UnreadHomes {
        homes: &["spinner.disabled_color"],
        kind: "ruled",
        why: "the `Spinner` has no disabled state",
    },
    UnreadHomes {
        homes: &["switch.label*"],
        kind: "ruled",
        why: "the showcase colours the switch's label, the text it lays beside iced's `Toggler`; \
             no connector style reads it (`styles::toggler` keeps iced's own `text_color`, \
             src/toolkit/styles.rs, `toggler_from`)",
    },
    UnreadHomes {
        homes: &["colors.selection.unfocused_*"],
        kind: "ruled",
        why: "a list's selection is not a text's: `widgets::TextField` and `TextArea` read \
             `colors.text_selection`'s unfocused colours, else the focused selection, as iced \
             draws one selection colour whatever the window's focus; the list, the table and \
             the side bar read their own rows' colours",
    },
    // States the connector could draw and does not.
    UnreadHomes {
        homes: &["button.body(NONE; variant=Flat).fill"],
        kind: "not read",
        why: "`styles::button_flat` draws no fill at rest, and the presets that state one state \
             a transparent one",
    },
    UnreadHomes {
        homes: &["button.body(FOCUS_VISIBLE; variant=Flat).fill"],
        kind: "not read",
        why: "`widgets::Button` shows the focus by a line, over the status's own fill, and the \
             preset that states one states a transparent one",
    },
    UnreadHomes {
        homes: &["button.body(NONE; variant=Link).shadows*"],
        kind: "not read",
        why: "a link button is its text, and no box of it is drawn that would cast a shadow \
             (src/widgets/button.rs, `button_look`)",
    },
    // `iced_aw`'s calendar.
    UnreadHomes {
        homes: &[
            "calendar.container*",
            "calendar.day(NONE).stroke*",
            "calendar.day(PRESSED).fill*",
            "calendar.day(DISABLED).fill*",
            "calendar.day(NONE; variant=Today).fill*",
            "calendar.day_label(PRESSED).*",
            "calendar.day_label(DISABLED).*",
            "calendar.day_label(HOVER; variant=OtherMonth).*",
            "calendar.day_label(NONE; variant=Today).*",
            "calendar.weekday_label*",
        ],
        kind: "no receiver",
        why: "`iced_aw`'s date picker lays and draws the days itself, in one fill at rest and \
             with no line, and tells none as today's, pressed or disabled, nor another month's \
             under the pointer, draws the weekdays' names in a day's own text, and shows no \
             calendar on a page (src/widgets/calendar.rs, `calendar_days_unmapped`)",
    },
    UnreadHomes {
        homes: &[
            "calendar.holiday",
            "calendar.popup.shadows.color",
            "calendar.refused_day*",
            "calendar.year_bevel",
            "calendar.year_popup*",
        ],
        kind: "no receiver",
        why: "`iced_aw`'s date picker draws no shadow and knows no holiday, no day it refuses, \
             whose fill and line (`refused_day_strike`) have no day to lie on, and no year's own \
             field (`iced_aw-0.14.1/src/style/date_picker.rs`, `Style`)",
    },
    // Roles.
    UnreadHomes {
        homes: &["colors.header.background"],
        kind: "inherited",
        why: "the ground of the window's tools area, which `widgets::MainWindow` reads at its own \
             home, `window.tools_area.fill`",
    },
    UnreadHomes {
        homes: &["colors.info.standalone"],
        kind: "not read",
        why: "a text in it on the window is the application's own, and an icon's style sheet has \
             no class for it: `IconColors` holds the positive, the neutral and the negative text",
    },
    UnreadHomes {
        homes: &["colors.shadow"],
        kind: "no receiver",
        why: "an iced `Shadow` is a colour, an offset and a blur radius \
             (`iced_core-0.14.0/src/shadow.rs`, `Shadow`), which the role states the colour of \
             alone; the shadows drawn are the parts' own layers, each with its own colour \
             (`ShadowLayer::color`): the first outset one in `styles::*`, every one in `part_box`",
    },
    UnreadHomes {
        homes: &["colors.spelling_error"],
        kind: "no receiver",
        why: "iced's text widgets check no spelling and mark no word \
             (`iced_widget-0.14.2/src/text_editor.rs`, `Style`)",
    },
    // The window, which a patch states no colour of.
    UnreadHomes {
        homes: &["window.frame(normal).fill", "window.tools_area*"],
        kind: "no patch",
        why: "`ThemePatch` states none of the window's parts, which are private, so the walk \
             states no colour there; `styles::application` and `styles::pane` read the frame's \
             fill and `widgets::MainWindow` the tools area's fill and line",
    },
    UnreadHomes {
        homes: &[
            "window.caption_button*",
            "window.caption_icon*",
            "window.frame(normal).shadows.color",
            "window.frame(normal).stroke.color",
            "window.frame_maximized*",
            "window.tiled",
            "window.title(normal).color",
            "window.title_bar*",
        ],
        kind: "no receiver",
        why: "iced's window takes `decorations: bool` -- whether the OS draws a border and a \
             title bar at all -- and nothing to colour them with \
             (`iced_core-0.14.0/src/window/settings.rs`, `Settings`)",
    },
];

/// Whether `name`, of an [`UnreadHomes`] entry, names `home`.
fn names(name: &str, home: &str) -> bool {
    let Some(start) = name.strip_suffix('*') else {
        return is_one_home(name, home);
    };
    match (Query::of(start), Query::of(home)) {
        (Some(named), Some(query)) => {
            named.answers(&query) && query.property().starts_with(named.property())
        }
        _ => home.starts_with(start),
    }
}

/// Whether `a` and `b` name one home, in whatever order either writes its
/// states.
fn is_one_home(a: &str, b: &str) -> bool {
    a == b || Query::of(a).is_some_and(|a| Some(a) == Query::of(b))
}

/// Names of [`UNREAD_HOMES`]: whole, a start, and a query's start, which
/// takes more states and another order of them and no other matcher, state
/// or property.
#[test]
fn a_name_holds_the_homes_of_its_query() {
    let fill = "button.body(DISABLED|CHECKED; variant=Flat).fill";
    assert!(names(
        fill,
        "button.body(CHECKED|DISABLED; variant=Flat).fill"
    ));
    assert!(!names(fill, "button.body(DISABLED; variant=Flat).fill"));
    assert!(names("tag.*", "tag.container(NONE).fill"));
    assert!(!names("tag.*", "tab.tab(NONE).fill"));
    let line = "button.body(DISABLED).stroke*";
    for home in [
        "button.body(DISABLED).stroke.color",
        "button.body(HOVER|DISABLED).stroke.color",
        "button.body(DISABLED; variant=Flat).stroke.color",
    ] {
        assert!(names(line, home), "{home}");
    }
    for home in [
        "button.body(NONE).stroke.color",
        "button.body(DISABLED).fill",
        "button.label(DISABLED).color",
    ] {
        assert!(!names(line, home), "{home}");
    }
    assert!(!names(
        "button.body(NONE; variant=Flat).*",
        "button.body(NONE).fill"
    ));
}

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
        // The colours an icon's `current-color-scheme` style sheet is
        // written with.
        x.accessor(
            "crate::icons (style sheet's colours)",
            native_theme::icons::IconColors::from_theme(r),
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
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            for state in [WidgetState::NONE, WidgetState::DISABLED] {
                x.accessor(
                    &format!("crate::widgets::message_icon ({kind:?}, {state:?})"),
                    crate::widgets::message_icon_paints(r, kind, state),
                );
            }
        }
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
        x.accessor(
            "crate::widgets::Button (Toolbar, with a text, line)",
            crate::widgets::tool_button_titled_lines(r),
        );
        // What the segmented control draws on its own where the theme
        // states a gap: each segment's part and label colour, by position
        // and state; its rings, by position; and the lines between the
        // segments and along their bottom.
        let segmented = crate::widgets::segmented_look(r);
        x.accessor(
            "crate::widgets::Segmented (ring)",
            segmented.as_ref().map(|look| look.rings),
        );
        x.accessor(
            "crate::widgets::Segmented (separators, indicators)",
            segmented.as_ref().map(|look| look.lines.clone()),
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
        // the handle, its dot and the marks; and its focus ring. The part
        // comes before the state, so that a row's prefix names one part.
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
                    &row("dot"),
                    parts.as_ref().map(|p| p.as_ref().map(|p| p.dot.clone())),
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
        // the focus ring; and what is laid and drawn round the whole
        // control.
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
            x.accessor(
                &format!("crate::widgets::{name} (whole control)"),
                look.as_ref().map(|look| look.container.clone()),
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
        x.accessor(
            "crate::switch (thumb's shadows)",
            crate::switch_thumb::ThumbShadows::of(r, crate::mapping::switch_look(r).thumb_diameter),
        );
        // The marks the theme states, whether or not the context asks for
        // them, over the window.
        x.accessor(
            "crate::switch (marks)",
            crate::mapping::stated(r.colors.window.background, "colors.window.background")
                .and_then(|window| crate::switch_mark::Marks::stated(r, crate::to_color(window))),
        );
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
            "crate::widgets::Button::expander_header (arrow, disabled and pressed)",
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
        for (enabled, name) in [(true, "rest"), (false, "disabled")] {
            x.accessor(
                &format!("crate::widgets::tool_separator ({name})"),
                crate::widgets::ToolLine::of(r, enabled),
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
        // groove, on the handle and held, their thicknesses and the handle's
        // distance from the area's edge with the motion to each; and how the
        // area lays them out.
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
                        .map(|l| l.as_ref().map(|l| (l.tracks.clone(), l.grooves, l.margins))),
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
        // its placeholder and ring; the editable box's ring and arrow; the
        // open list's panel and its rows at rest, current and pressed.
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
            "crate::widgets::DropDown (placeholder, pressed)",
            field(true, false, 2, 0).map(|(_, placeholder)| placeholder),
        );
        x.accessor(
            "crate::widgets::DropDown (placeholder, pressed, focused by key)",
            field(true, false, 2, 2).map(|(_, placeholder)| placeholder),
        );
        x.accessor(
            "crate::widgets::DropDown (ring)",
            drop_down.as_ref().map(|look| look.rings),
        );
        x.accessor(
            "crate::widgets::ComboBox (ring)",
            crate::mapping::edit_focus_rings(r, 0.0),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow)",
            drop_down.as_ref().map(|look| look.edit_arrow.clone()),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow's box)",
            drop_down.as_ref().map(|look| look.edit_button.clone()),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow's own part)",
            drop_down.as_ref().map(|look| look.edit_end.clone()),
        );
        x.accessor(
            "crate::widgets::ComboBox (arrow's ring)",
            crate::mapping::edit_arrow_ring(r, 0.0),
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
            x.accessor(
                &format!("crate::widgets::DropDown, ComboBox (chosen row, {name})"),
                drop_down.as_ref().map(|look| {
                    let chosen = look.list.chosen.as_ref()?;
                    chosen.get(row).cloned()
                }),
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
        // The switch while a key holds it, the pointer away, and disabled
        // under the pointer, off and on, over the window as `crate::switch`
        // draws it.
        let window = (r.colors.window.background.map(crate::to_color))
            .ok_or(crate::Unmapped("colors.window.background"));
        x.style(
            s,
            "crate::switch (pressed by a key)",
            window.and_then(|window| {
                let by_key = WidgetState::FOCUS_VISIBLE;
                crate::mapping::styles::toggler_pressed_over(r, window, by_key)
            }),
            &[false, true],
            toggler_texts,
        );
        x.style(
            s,
            "crate::switch (disabled, under the pointer)",
            window.and_then(|window| {
                crate::mapping::styles::toggler_with(r, window, WidgetState::HOVER)
            }),
            &[
                toggler::Status::Disabled { is_toggled: false },
                toggler::Status::Disabled { is_toggled: true },
            ],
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
    /// Every colour home ([`colour_homes`]).
    homes: BTreeSet<String>,
    /// Per base, the homes it states a colour at itself, with the colours.
    stated: Vec<BTreeMap<String, Place>>,
    /// Per home, each row and status a colour there moves, with the bases
    /// (indices into `labels`) it moves it in.
    moves: BTreeMap<String, BTreeMap<Reached, BTreeSet<usize>>>,
    /// The homes the walk can state no colour at in any base.
    unpatched: BTreeSet<String>,
}

/// The colour homes one theme states, each with its place.
type Stated = BTreeMap<String, Place>;

/// Every colour home, and per theme of `bases` the ones it states itself:
/// each theme's [`places`], and the homes the showcases' elements list that
/// hold a colour in one of them, some of which no theme states on their own
/// (`button.body(DISABLED).stroke.color` where the theme's line is the
/// body's at rest). A place is named as an element writes it, which the
/// showcase looks it up by.
fn colour_homes(
    bases: &[(String, native_theme::ResolvedTheme)],
) -> Result<(BTreeSet<String>, Vec<Stated>), String> {
    let listed: BTreeSet<&str> = elements()
        .iter()
        .flat_map(|element| element.homes.iter().map(String::as_str))
        .collect();
    let spelled: BTreeMap<Query<'_>, &str> = listed
        .iter()
        .filter_map(|home| Some((Query::of(home)?, *home)))
        .collect();
    let family = |_: &str, font: &StatedFont| font.family.clone();
    let mut homes = BTreeSet::new();
    let mut stated = Vec::new();
    for (_, r) in bases {
        let json = theme_json(r)?;
        let of_base: BTreeMap<String, Place> = places(&json)
            .into_iter()
            .map(|(home, place)| {
                let listed = Query::of(&home).and_then(|query| spelled.get(&query).copied());
                (listed.map_or_else(|| home.clone(), str::to_owned), place)
            })
            .collect();
        homes.extend(of_base.keys().cloned());
        for home in &listed {
            if home_value(home, r, &json, &family).is_ok_and(|value| value.colour.is_some()) {
                homes.insert((*home).to_owned());
            }
        }
        stated.push(of_base);
    }
    Ok((homes, stated))
}

/// The rows that tell the colours of [`COLOURS`] apart, `painted` giving the
/// theme with each stated at a home; `None` where it can state one not.
fn rows_moved(
    painted: impl Fn(&str) -> Option<native_theme::ResolvedTheme>,
) -> Option<BTreeSet<Reached>> {
    let readings: Option<Vec<Reading>> = COLOURS
        .iter()
        .map(|colour| painted(colour).map(|r| Reading::of(&r)))
        .collect();
    let readings = readings?;
    let (first, rest) = readings.split_first()?;
    Some(rest.iter().flat_map(|other| first.moved(other)).collect())
}

/// State each colour of [`COLOURS`] at every colour home in every base, and
/// record the rows that tell them apart.
///
/// Each of the eight platform presets in both schemes is a base. A row a
/// home reaches in one base is not reached in every base (a soft state's
/// rule the preset states, a stroke it leaves unstated), which the export
/// records. The bases are independent, so each is walked on a thread of its
/// own.
///
/// A home is stated as the showcase states it ([`with_home`]), a part at
/// rest in no state at all and no form but a fill's, a text's and a line's.
/// One that so moves nothing in any base is stated once more, in the bases
/// that state it, in the place of the preset's own colour
/// ([`Place::painted`]): at rest it then answers in every state the preset
/// states no other colour for.
fn reach_homes() -> Result<HomeReach, String> {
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
    let (homes, stated) = colour_homes(&bases)?;

    let mut reach = HomeReach {
        labels: bases.iter().map(|(label, _)| label.clone()).collect(),
        unpatched: homes.clone(),
        homes,
        stated,
        moves: BTreeMap::new(),
    };
    let all: Vec<&String> = reach.homes.iter().collect();
    let found = walk_bases(&bases, |_, r| {
        all.iter()
            .filter_map(|home| {
                let rows = rows_moved(|colour| with_home(r, home, colour))?;
                Some(((*home).clone(), rows))
            })
            .collect()
    });
    record(&mut reach.moves, &mut reach.unpatched, found);

    let (stated, moves) = (&reach.stated, &reach.moves);
    let found = walk_bases(&bases, |i, r| {
        stated
            .get(i)
            .into_iter()
            .flatten()
            .filter(|(home, _)| !moves.contains_key(*home))
            .filter_map(|(home, place)| {
                let rows = rows_moved(|colour| place.painted(r, colour))?;
                Some((home.clone(), rows))
            })
            .collect()
    });
    record(&mut reach.moves, &mut reach.unpatched, found);
    Ok(reach)
}

/// The homes a walk of one base stated a colour at, with the rows each
/// moves there.
type Found = BTreeMap<String, BTreeSet<Reached>>;

/// `walk` of each base, given its index, each on a thread of its own.
fn walk_bases(
    bases: &[(String, native_theme::ResolvedTheme)],
    walk: impl Fn(usize, &native_theme::ResolvedTheme) -> Found + Sync,
) -> Vec<Found> {
    let walk = &walk;
    std::thread::scope(|scope| {
        let walks: Vec<_> = bases
            .iter()
            .enumerate()
            .map(|(i, (_, r))| scope.spawn(move || walk(i, r)))
            .collect();
        walks
            .into_iter()
            .map(|walk| {
                walk.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

/// What a walk `found`, per base, in `moves`; a home it stated a colour at
/// is out of `unpatched`.
fn record(
    moves: &mut BTreeMap<String, BTreeMap<Reached, BTreeSet<usize>>>,
    unpatched: &mut BTreeSet<String>,
    found: Vec<Found>,
) {
    for (i, of_base) in found.into_iter().enumerate() {
        for (home, rows) in of_base {
            unpatched.remove(&home);
            if rows.is_empty() {
                continue;
            }
            let entry = moves.entry(home).or_default();
            for row in rows {
                entry.entry(row).or_default().insert(i);
            }
        }
    }
}

/// The home that says what is drawn in place of `home`, which moves no row:
/// one that moves a row and states the same colours in every base that
/// states `home`, so nothing is drawn wrong by leaving `home` unread. None
/// where no base states `home` itself.
///
/// [`EQUAL_HOMES`]' other home, or, of `home`'s own part, the next one by
/// its rules: of the homes a base states that answer `home`'s query too
/// ([`Query::answers`]), those that ask for the most. All of these must
/// state `home`'s colours, one of them moving a row, or the connector draws
/// another colour than the theme's.
fn equal_home<'a>(reach: &'a HomeReach, home: &str) -> Option<&'a str> {
    let stating: Vec<(&'a BTreeMap<String, Place>, &'a Place)> = reach
        .stated
        .iter()
        .filter_map(|places| Some((places, places.get(home)?)))
        .collect();
    if stating.is_empty() {
        return None;
    }
    let paired = EQUAL_HOMES
        .iter()
        .filter_map(|(of, other)| equal_name(of, other, home))
        .filter_map(|other| reach.moves.get_key_value(&other))
        .find(|(other, _)| {
            stating.iter().all(|(places, place)| {
                places
                    .get(*other)
                    .is_some_and(|equal| equal.colours == place.colours)
            })
        });
    if let Some((other, _)) = paired {
        return Some(other);
    }

    let query = Query::of(home)?;
    let mut found = None;
    for (places, place) in stating {
        let answering: Vec<((usize, bool), &'a String, &'a Place)> = places
            .iter()
            .filter(|(other, _)| other.as_str() != home)
            .filter_map(|(other, place)| {
                let asked = Query::of(other)?;
                let is_next = asked.answers(&query) && asked.property() == query.property();
                is_next.then(|| (asked.rank(), other, place))
            })
            .collect();
        let most = answering.iter().map(|(rank, ..)| *rank).max()?;
        let mut next = answering.iter().filter(|(rank, ..)| *rank == most);
        if next
            .clone()
            .any(|(.., equal)| equal.colours != place.colours)
        {
            return None;
        }
        let (_, moving, _) = next.find(|(_, other, _)| reach.moves.contains_key(*other))?;
        found = found.or(Some(moving.as_str()));
    }
    found
}

/// The home an [`EQUAL_HOMES`] pair (`of`, `other`) compares `home` with;
/// `None` where the pair is not `home`'s.
fn equal_name(of: &str, other: &str, home: &str) -> Option<String> {
    match (of.strip_suffix('*'), other.strip_suffix('*')) {
        (Some(of), Some(other)) => home.strip_prefix(of).map(|rest| format!("{other}{rest}")),
        _ => (of == home).then(|| other.to_owned()),
    }
}

/// The [`UNREAD_HOMES`] entries that name `home`, each with the name.
fn unread(home: &str) -> impl Iterator<Item = (&'static str, &'static UnreadHomes)> {
    UNREAD_HOMES.iter().filter_map(move |entry| {
        let name = entry.homes.iter().find(|name| names(name, home))?;
        Some((*name, entry))
    })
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
# Every colour home a platform preset states a colour at, in either scheme, a ruled part's at
# each query a rule of it answers, and those of the showcases' listed elements
# (docs/showcase-elements.toml), stated in
# each of the {} platform preset/scheme combinations in two opaque colours and a translucent
# one in turn (a patch as showcase-support's `home_patch_toml` writes it; the focus ring's
# and a text style's colour written into the resolved theme; a home that so moves no row, by
# the preset's own rule in another colour), is a [homes.\"<home>\"] table:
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
#   A home that moves no row in any combination has instead what explains it:
#     named     `equal to`, where another home that moves a row states the same colours in
#               every combination that states this one, or UNREAD_HOMES
#               (src/contract/homes.rs);
#     entry     that other home, or the name of UNREAD_HOMES that holds this one;
#     kind      why: inherited (every `equal to`), no receiver, no widget, ruled, not read, or
#               no patch (the walk cannot state a colour there);
#     why       the evidence.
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
    for home in &reach.homes {
        let _ = write!(out, "\n[homes.{}]\n", toml_string(home));
        if let Some(rows) = reach.moves.get(home) {
            render_moves(&mut out, rows, &reach.labels);
            render_excepted(&mut out, home);
        } else if let Some(equal) = equal_home(reach, home) {
            let why = format!(
                "`{equal}`, which moves a row, states the same colour in every preset that \
                 states this one"
            );
            render_named(&mut out, "equal to", equal, "inherited", &why);
        } else if let Some((name, entry)) = unread(home).next() {
            render_named(&mut out, "UNREAD_HOMES", name, entry.kind, entry.why);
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

/// The 0.8.0 half of M1-T7-03: every colour home a platform preset states
/// ([`colour_homes`]) moves a row of the 0.8.0 path, or a rule says why it
/// does not.
///
/// A home is stated in two opaque colours and a translucent one in turn on
/// each platform preset in both schemes ([`reach_homes`]); it moves a row in
/// a status where the row's text tells two of them apart. Every home that
/// moves no row must be explained, by another that does and states the same
/// colours ([`equal_home`]) or by [`UNREAD_HOMES`]: a home neither explains
/// is a colour a preset states and the connector does not draw. A name of
/// [`UNREAD_HOMES`] that holds a home a row reads is stale, and so is one
/// that holds no colour home or one another entry holds already, the kind
/// "no patch" for a home the walk can state a colour at, an [`EQUAL_HOMES`]
/// pair of no home that moves no row, and an [`EXCEPTED_HOMES`] entry whose
/// preset no `except` list of its home's row names.
///
/// And `contract-homes.toml`, the walk's export, must be what the walk
/// finds: a file that differs fails, naming the command that rewrites it.
/// The test exists only with `--features iced_aw`. A build without every row
/// ([`WHOLE`]) neither compares the file nor asks why a home moves none.
#[test]
fn every_colour_home_moves_a_row_or_is_named() -> Result<(), String> {
    let started = std::time::Instant::now();
    let reach = reach_homes()?;
    let mut failures = Vec::new();
    let (mut moving, mut equal, mut named) = (0, 0, 0);
    for home in &reach.homes {
        let entries: Vec<_> = unread(home).collect();
        if let [(first, _), (second, _), ..] = entries.as_slice() {
            failures.push(format!(
                "{home}: UNREAD_HOMES names it twice, {first} and {second}"
            ));
        }
        let entry = entries.first();
        if let Some(rows) = reach.moves.get(home) {
            moving += 1;
            if let Some((name, _)) = entry {
                let rows: Vec<String> = rows.keys().map(Reached::to_string).collect();
                failures.push(format!(
                    "{home}: moves {} yet UNREAD_HOMES names it, by {name}",
                    rows.join(", ")
                ));
            }
            continue;
        }
        if let Some((
            name,
            UnreadHomes {
                kind: "no patch", ..
            },
        )) = entry
            && !reach.unpatched.contains(home)
        {
            failures.push(format!(
                "{home}: UNREAD_HOMES says by {name} that no patch states a colour there, yet \
                 one does"
            ));
        }
        if equal_home(&reach, home).is_some() {
            equal += 1;
        } else if entry.is_some() {
            named += 1;
        } else if WHOLE {
            let stated: Vec<String> = (reach.labels.iter().zip(&reach.stated))
                .filter_map(|(label, places)| {
                    let colours = places.get(home)?.colours.join(" ");
                    Some(format!("{label} {colours}"))
                })
                .collect();
            failures.push(format!(
                "{home}: moves no row and nothing explains it; stated by {}",
                stated.join(", ")
            ));
        }
    }
    for name in UNREAD_HOMES.iter().flat_map(|entry| entry.homes) {
        if !reach.homes.iter().any(|home| names(name, home)) {
            failures.push(format!(
                "UNREAD_HOMES names {name}, which is no colour home"
            ));
        }
    }
    for (of, other) in EQUAL_HOMES {
        let is_asked = |home: &String| {
            !reach.moves.contains_key(home) && equal_name(of, other, home).is_some()
        };
        if WHOLE && !reach.homes.iter().any(is_asked) {
            failures.push(format!(
                "EQUAL_HOMES pairs {of} with {other}, and no home it holds moves no row"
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
    if WHOLE && CONTRACT_HOMES != render_contract_homes(&reach) {
        failures.push(format!(
            "contract-homes.toml differs from what the colour-home walk finds; run \
             `{REGENERATE_HOMES}`"
        ));
    }
    println!(
        "{} colour homes: {moving} move a row, {equal} equal one that does, {named} named; \
         {} rows; {:.2?}",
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
