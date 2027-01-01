//! What the Layout page's widgets report about themselves (showcase-app spec §3.4).

use gpui::Pixels;
use gpui_component::theme::Theme;
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
#[cfg(feature = "widgets")]
use native_theme::{SidebarInteraction, TabIndicatorSide};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::ring_stroke_color_of;
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{SeparatorLook, TabLook};
use native_theme_gpui::{fill_of, padding_of, state_fill_of, state_text_color_of, text_color_of};

use super::{
    ColorClaim, WidgetInfo,
    chrome::{GhostContent, chrome_icon_note, ghost_colours},
    claim, edge_claim, px_text, stated_claim, stroke_color_of, stroke_width_of,
};
#[cfg(feature = "widgets")]
use super::{icon_color_of, state_icon_color_of, state_stroke_color_of};
use crate::Page;
use crate::demo::{
    FOLDER_TAB_HEIGHT, GroupBoxKind, SEGMENT_PADDING, SegmentedLook, SeparatorKind, SpacingBox,
    StepperKind,
};
use crate::support::{ChromeIcon, GRID_LAYOUT_ITEMS, SampleIcon, layout_value};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{EXPANDER_LINE_WIDTH, EXPANDER_TITLE_SIZE, ExpanderLook};

/// One of the Layout page's two spacing boxes, `kind`, padded by `padding`
/// and spacing its children by `gap`, each `None` where the platform states
/// none. Their geometry lines are recorded where `demo::spacing_box` applies
/// the values.
pub fn spacing_box(
    t: &Theme,
    kind: SpacingBox,
    padding: Option<Pixels>,
    gap: Option<Pixels>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Layout spacing");
    let info = match kind {
        SpacingBox::Window => info
            .variant("window margin, section gap")
            .color(claim("frame", "border", t.border, "showcase"))
            .config("window_margin", layout_value(padding))
            .config("section_gap", layout_value(gap)),
        SpacingBox::Container => info
            .variant("container margin, widget gap")
            .color(claim("frame", "border", t.border, "showcase"))
            .config("container_margin", layout_value(padding))
            .config("widget_gap", layout_value(gap)),
    };
    let info = info.not_themeable("receivers", "none a theme can write: Theme::spacing_tokens() returns SpacingTokens::default() with no field behind it (gpui-component/theme/mod.rs, spacing_tokens), and its readers get that default: a Dialog's viewport margin (gpui-component/dialog/dialog.rs, Dialog), a GridLayout's gap (gpui-component/grid_layout.rs, grid_layout) and, through Theme::semantic_tokens, a Questionnaire's metrics (gpui-component/questionnaire/components.rs, QuestionnaireMetrics). So these four are the application's to apply (native-theme-gpui/mapping/geometry.rs, widget_gap)");
    match kind {
        SpacingBox::Window => info.instance(
            "holds",
            "the row below and the summary under it: the window margin is the padding inside this frame, and the section gap the space between the two",
        ),
        SpacingBox::Container => info.instance(
            "holds",
            "three Default Buttons, which report themselves: the container margin is the padding inside this frame, and the widget gap the space between the Buttons",
        ),
    }
    .instance(
        "frame",
        "the showcase's own frame, not a widget of gpui-component's: Theme::border at the platform's border line width, rounded with Theme::radius",
    )
}

/// The room above and below a Separator sample, which is
/// `SEPARATOR_SAMPLE_ROOM`.
fn sample_room(t: &Theme) -> String {
    format!(
        "{} above and below, SEPARATOR_SAMPLE_ROOM, the showcase's own choice rather than a platform's, as the theme states none: the sample's box is as tall as its line or label, and the room leaves something to point at (unstated-sizes spec §3.1)",
        super::rems_text(crate::demo::SEPARATOR_SAMPLE_ROOM, t)
    )
}

/// A plain line drawn by `native_theme_gpui::widgets::Separator` in `look`,
/// the installed 0.8.0 theme's (`SeparatorLook::of`), with `room` above
/// and below where `demo::separator` gives it some.
#[cfg(feature = "widgets")]
pub fn native_separator(t: &Theme, look: &SeparatorLook, room: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Separator");
    let info = if room {
        info.not_themeable("room", sample_room(t))
    } else {
        info
    };
    info
        .variant(SeparatorKind::Horizontal.name())
        .config("drawn by", "native_theme_gpui::widgets::Separator, a box filled in the line's colour, as thick as the theme states and one device pixel at least: gpui-component's Separator draws its line an absolute child at px(1.), which no caller style reaches (separator.rs, Separator::render_base)")
        .color(claim(
            "line",
            "separator.color",
            look.color,
            "native-theme-gpui/widgets/separator.rs:36",
        ))
        .config(
            "thickness",
            format!(
                "separator.thickness: {}px",
                px_text(look.width.as_f32())
            ),
        )
}

/// A `Separator` of `kind`, its line `native`'s `separator.color` where a
/// 0.8.0 theme is installed (`demo::separator`).
pub fn separator(
    t: &Theme,
    kind: SeparatorKind,
    native: Option<&native_theme::ResolvedTheme>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Separator").variant(kind.name());
    let info = match native {
        Some(r) => info.color(claim(
            "line",
            "separator.color",
            super::stated(r.separator.color),
            "showcase",
        )),
        None => info.color(claim(
            "line",
            "border",
            t.border,
            "gpui-component/separator.rs:163",
        )),
    };
    let info = info
        .not_themeable(
            "thickness",
            "Tier U, not an absence: the platform states separator.thickness and the model carries it. Upstream draws the line on an inner absolutely-positioned div at px(1.) and applies the caller's refinement to the outer container instead, so nothing reaches the line (separator.rs, Separator::render_base)",
        );
    let info = match kind {
        SeparatorKind::Vertical => info,
        _ => info.not_themeable("room", sample_room(t)),
    };
    match kind {
        SeparatorKind::Horizontal => info,
        SeparatorKind::Labelled(label) => info
            .color(claim(
                "label bg",
                "background",
                t.background,
                "gpui-component/separator.rs:184",
            ))
            .color(claim(
                "label text",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/separator.rs:185",
            ))
            .not_themeable(
                "label",
                "text_xs with px_2 / py_1 -- rems, so the platform's font -- on a box the caller's refinement does not reach: the Separator refines its outer container and builds the label as a child after it (gpui-component/separator.rs, Separator::render)",
            )
            .instance("label", label),
        SeparatorKind::Dashed => info.not_themeable(
            "dashes",
            "4px dashes with 2px gaps, stroked 1px wide -- literals (separator.rs, Separator::render_dashed)",
        ),
        SeparatorKind::Vertical => info.not_themeable(
            "length",
            "the height of the row it stands in, because the sample's box stretches to the row (demo::separator, self_stretch): a vertical Separator is h_full (gpui-component/separator.rs, Separator::vertical), which alone takes no height in a row as tall as its content",
        ),
    }
}

/// Each side of a GroupBox's content padding, named by where it comes from:
/// the side
/// `card.container(NONE)` states (`native_theme_gpui::geometry::group_box_content`),
/// else `margin`, the installed theme's `layout.container_margin`, which the
/// showcase pads an unstated side with (`demo::padded`), else `own`, the
/// variant's own.
fn content_padding(native: Option<&NtTheme>, margin: Option<Pixels>, own: &str) -> String {
    let side = |name: &str, stated: Option<f32>| match (native, stated, margin) {
        (Some(_), Some(v), _) => format!("{name} {}px, card.container(NONE)'s", px_text(v)),
        (Some(_), None, Some(m)) => {
            format!("{name} {}px, layout.container_margin", px_text(m.as_f32()))
        }
        _ => format!("{name} {own}"),
    };
    let [top, right, bottom, left] = native
        .map(|r| padding_of(&r.card.container(WidgetState::NONE)))
        .unwrap_or_default();
    format!(
        "{}; {}; {}; {}. A side card.container(NONE) leaves without padding takes layout.container_margin, the padding inside containers (platform-facts §2.20), where the installed theme states one, else the variant's own (gpui-component/group_box.rs, GroupBox)",
        side("top", top),
        side("right", right),
        side("bottom", bottom),
        side("left", left),
    )
}

/// `info` with the edge
/// `native_theme_gpui::geometry::group_box_content` draws on a GroupBox's content of
/// `kind`, `card.container(NONE)`'s stroke, and its line: none where the
/// stroke is 0 wide, which an Outline box's own edge gives way to; where the
/// theme states no stroke, the builder sets none, and the box keeps
/// upstream's edge, an Outline box's `border_1` in `border` and none on a
/// Normal or Fill one.
fn card_edge(info: WidgetInfo, t: &Theme, r: &NtTheme, kind: GroupBoxKind) -> WidgetInfo {
    let container = r.card.container(WidgetState::NONE);
    let outline = kind == GroupBoxKind::Outline;
    let Some(width) = stroke_width_of(&container) else {
        return unstated_card_edge(info, t, kind);
    };
    if outline && !card_lined(r) {
        return info
            .color(claim(
                "border",
                "border",
                t.border,
                "gpui-component/group_box.rs:146",
            ))
            .config("edge", "the Outline variant's own border_1 in border: card.container(NONE)'s stroke is 0 wide, which the showcase leaves out of geometry::group_box_content's refinement here, as an Outline box without a line is none (gpui-component/group_box.rs, GroupBox)");
    }
    info.colors(edge_claim(
        "edge",
        "card.container(NONE).stroke.color",
        stroke_color_of(&r.card.container(WidgetState::NONE)),
        Some(width),
        "native-theme-gpui/mapping/builders.rs:790",
    ))
    .config("edge", match width > 0.0 {
        true => format!("card.container(NONE)'s stroke, {}px, on every variant: geometry::group_box_content sets it on the content, which the GroupBox refines last (gpui-component/group_box.rs, GroupBox) -- over an Outline's own border colour, and on a Normal or Fill box, which draws no edge of its own", px_text(width)),
        false => "none: card.container(NONE)'s stroke is 0 wide, so geometry::group_box_content draws no edge on the content, and a Normal or Fill box draws none of its own (gpui-component/group_box.rs, GroupBox)".to_string(),
    })
}

/// Whether `r`'s card draws a line, which an Outline `GroupBox` then takes:
/// `card.container(NONE)`'s stroke, wider than 0.
pub(crate) fn card_lined(r: &NtTheme) -> bool {
    stroke_width_of(&r.card.container(WidgetState::NONE)).is_some_and(|width| width > 0.0)
}

/// [`card_edge`] where the theme states no `card.container(NONE)`
/// stroke: the variant's own edge.
pub(crate) fn unstated_card_edge(info: WidgetInfo, t: &Theme, kind: GroupBoxKind) -> WidgetInfo {
    if kind == GroupBoxKind::Outline {
        info.color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/group_box.rs:146",
        ))
        .config("edge", "the Outline variant's own border_1 in border: the theme states no card.container(NONE) stroke, so geometry::group_box_content sets none on the content (gpui-component/group_box.rs, GroupBox)")
    } else {
        info.config("edge", "none: the theme states no card.container(NONE) stroke, so geometry::group_box_content sets none on the content, and a Normal or Fill box draws none of its own (gpui-component/group_box.rs, GroupBox)")
    }
}

/// A Normal `GroupBox`, titled `title` or without a title, in the frame of
/// `r`'s group box (`geometry::group_box`, whose line the caller records);
/// as [`group_box`] describes it where the theme states none.
pub fn themed_group_box(t: &Theme, r: Option<&NtTheme>, title: Option<&str>) -> WidgetInfo {
    let said = title.unwrap_or("none");
    let drawn = r.filter(|r| !r.group_box.container(WidgetState::NONE).stated.is_empty());
    let Some(r) = drawn else {
        return group_box(t, GroupBoxKind::Normal, None, None, said);
    };
    let info = WidgetInfo::new("GroupBox")
        .variant(if title.is_some() {
            "the theme's, with a title"
        } else {
            "the theme's, without a title"
        })
        .colors(stated_claim(
            "fill",
            "group_box.container(NONE).fill",
            fill_of(
                &r.group_box.container(WidgetState::NONE),
                "group_box.container(NONE).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "group_box.container(NONE).stroke.color",
            stroke_color_of(&r.group_box.container(WidgetState::NONE)),
            stroke_width_of(&r.group_box.container(WidgetState::NONE)),
            "showcase",
        ));
    let info = if title.is_some() {
        info.colors(stated_claim(
            "title",
            "group_box.title(NONE).color",
            text_color_of(&r.group_box.title(WidgetState::NONE)),
            "showcase",
        ))
        .config(
            "title's place",
            match r.group_box.title_placement {
                Some(native_theme::TitlePlacement::Above) => "on the frame, group_box.title_padding above it and from its side: group_box.title_placement Above, the frame the content's (native-theme-gpui/mapping/builders.rs, group_box_of)",
                _ => "inside the frame: group_box.title_placement does not state Above",
            },
        )
    } else {
        info
    };
    info.color(claim(
        "content text",
        "group_box_foreground",
        t.group_box_foreground,
        "gpui-component/group_box.rs:173",
    ))
    .instance("title", said.to_string())
}

/// A `GroupBox` of `kind` titled `title`, on the 0.8.0 model.
/// `native` is the installed 0.8.0 theme `native_theme_gpui::geometry::group_box_content`
/// refined its content from, where it did (`demo::group_box`), whose line
/// is recorded where `demo::group_box` applies the builder, and `margin`
/// that theme's `layout.container_margin`, which pads the sides the theme
/// leaves unstated. The caller adds what the content is.
pub fn group_box(
    t: &Theme,
    kind: GroupBoxKind,
    native: Option<&NtTheme>,
    margin: Option<Pixels>,
    title: &str,
) -> WidgetInfo {
    let info = WidgetInfo::new("GroupBox")
        .variant(kind.name())
        .color(claim(
            "title",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/group_box.rs:158",
        ))
        // A Label would paint foreground over this on its own element
        // (label.rs:265), so the content's text is plain text.
        .color(claim(
            "content text",
            "group_box_foreground",
            t.group_box_foreground,
            "gpui-component/group_box.rs:173",
        ));
    // (fill, edge) per variant (group_box.rs:143-147), under the card's
    // fill and edge where the builder refined the content.
    let info = match (kind, native) {
        (GroupBoxKind::Outline, Some(r)) => card_edge(info, t, r, kind),
        (_, Some(r)) => card_edge(
            info.colors(stated_claim(
                "fill",
                "card.container(NONE).fill",
                fill_of(
                    &r.card.container(WidgetState::NONE),
                    "card.container(NONE).fill",
                ),
                "native-theme-gpui/mapping/builders.rs:799",
            )),
            t,
            r,
            kind,
        ),
        (GroupBoxKind::Normal, None) => info,
        (GroupBoxKind::Fill, None) => info.color(claim(
            "bg",
            "group_box",
            t.group_box,
            "gpui-component/group_box.rs:145",
        )),
        (GroupBoxKind::Outline, None) => info.color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/group_box.rs:146",
        )),
    };
    let info = match (kind, native) {
        (_, Some(_)) => info,
        (GroupBoxKind::Outline, None) => {
            info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        }
        (GroupBoxKind::Normal | GroupBoxKind::Fill, None) => info
            .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
            .not_themeable(
                "edge",
                "none: only the Outline variant draws a border (gpui-component/group_box.rs, GroupBox)",
            ),
    };
    let info = match (kind, native) {
        (GroupBoxKind::Outline, Some(_)) => info.config(
            "fill",
            "none: an Outline box paints no background of its own, and the showcase leaves card.container(NONE)'s fill and shadow out of geometry::group_box_content's refinement here, so that the box is told from the others by its line (gpui-component/group_box.rs, GroupBox)",
        ),
        (_, Some(_)) => info.config(
            "fill",
            "card.container(NONE).fill, on the Normal and the Fill variant: geometry::group_box_content sets it on the content, which the GroupBox refines last (gpui-component/group_box.rs, GroupBox) -- over a Fill box's group_box token, and on a Normal box, which paints no background of its own",
        ),
        (GroupBoxKind::Normal, None) => info.not_themeable(
            "fill",
            "none: the Normal variant paints no background (gpui-component/group_box.rs, GroupBox)",
        ),
        (GroupBoxKind::Fill | GroupBoxKind::Outline, None) => info,
    };
    let own = match kind {
        GroupBoxKind::Normal => "none, the Normal variant's own",
        GroupBoxKind::Fill => "p_4, the Fill variant's own",
        GroupBoxKind::Outline => "p_4, the Outline variant's own",
    };
    let info = match native {
        Some(_) => info.config("padding", content_padding(native, margin, own)),
        None => info.not_themeable("padding", content_padding(None, None, own)),
    };
    info.not_themeable(
        "gaps",
        "gap_3 between the title and the content on a Fill or Outline box and gap_4 on a Normal one -- rems, so the platform's font -- and settable: the GroupBox refines its outer box after them (gpui-component/group_box.rs, GroupBox)",
    )
    .instance("title", title.to_string())
}

/// The `Accordion`, drawn while gpui's `reduce_motion` is as given.
/// `refined` is `None` where no 0.8.0 theme is installed, else whether
/// `native_theme_gpui::geometry::accordion_title` refined the titles and
/// `native_theme_gpui::geometry::accordion` coloured the edges, whose geometry lines --
/// recorded where `demo::accordion` applies the builders -- then name the
/// colours; where a builder lacks a value, its part keeps upstream's colours
/// and its line says at which home (0.8.0 spec §10, rule 0).
pub fn accordion(
    t: &Theme,
    reduce_motion: bool,
    open: [bool; 3],
    refined: Option<(bool, bool)>,
) -> WidgetInfo {
    let shown: Vec<_> = (1..)
        .zip(open)
        .filter(|(_, open)| *open)
        .map(|(item, _)| format!("item {item} open"))
        .collect();
    let shown = if shown.is_empty() {
        "none open".into()
    } else {
        shown.join(", ")
    };
    upstream_accordion(WidgetInfo::new("Accordion"), t, reduce_motion, refined)
        .instance("items", format!("{}, {shown}. Accordion::item takes a closure over an AccordionItem that the Accordion builds and renders itself (gpui-component/accordion.rs, Accordion::item), so an item cannot be wrapped: the Accordion reports for its items and their titles. Each answer is a Label that reports itself", open.len()))
        .instance("click", "a title opens its item and closes the others, or closes it; the showcase keeps the state")
}

/// The Basic page's two expanders where no native theme is installed:
/// upstream's Accordion of items titled `titles`, open as `open` says,
/// drawn while gpui's `reduce_motion` is as given (`demo::expander`).
pub fn expander(
    t: &Theme,
    reduce_motion: bool,
    titles: [&'static str; 2],
    open: [bool; 2],
) -> WidgetInfo {
    let state = |open: bool| if open { "open" } else { "closed" };
    let [first, second] = titles;
    let [first_open, second_open] = open;
    upstream_accordion(
        WidgetInfo::new("Accordion").variant("expanders"),
        t,
        reduce_motion,
        None,
    )
    .instance(
        "items",
        format!(
            "{first} ({}), {second} ({}); Accordion::item takes a closure over an AccordionItem the Accordion renders itself (gpui-component/accordion.rs, Accordion::item), so the Accordion reports for its items; each body is a Label that reports itself",
            state(first_open),
            state(second_open)
        ),
    )
    .instance("click", "a title opens its item and closes the other; the showcase keeps the state")
}

/// What upstream's Accordion draws of its own, onto `info`: the Layout
/// page's and, without a native theme, the Basic page's expanders.
/// `refined` as [`accordion`] takes it; `None` for the expanders.
fn upstream_accordion(
    info: WidgetInfo,
    t: &Theme,
    reduce_motion: bool,
    refined: Option<(bool, bool)>,
) -> WidgetInfo {
    let (titles, edges) = refined.unwrap_or_default();
    let info = info
        .not_themeable(
            "own icons",
            super::own_icons("ChevronDown on each item's header, turned while the item is open (gpui-component/accordion.rs, AccordionItem::render)"),
        )
        .color(claim(
            "bg",
            "accordion",
            t.accordion,
            "gpui-component/accordion.rs:440",
        ));
    let info = if edges {
        info
    } else {
        info.color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/accordion.rs:119",
        ))
        .color(claim(
            "line between items",
            "border",
            t.border,
            "gpui-component/accordion.rs:443",
        ))
    };
    let info = if titles {
        info
    } else {
        info.color(claim(
            "open item's title",
            "foreground",
            t.foreground,
            "gpui-component/accordion.rs:354",
        ))
        // A closed item's title row sets no colour
        // (gpui-component/accordion.rs:354 is the open one's), so it takes
        // the colour the showcase sets on its window.
        .color(claim(
            "closed item's title, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
    };
    let info = match refined {
        Some(_) => info,
        None => info.not_themeable("hover", "none: no native theme is installed, so the showcase gives the items no hover style (gpui-component/accordion.rs, AccordionItem::hover)"),
    };
    let styled = titles;
    info.color(claim(
            "chevron",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/accordion.rs:376",
        ))
        .config(
            "border-radius",
            format!("radius_lg: {}px", t.radius_lg.as_f32()),
        )
        .not_themeable("padding", if styled {
            "per-Size literals, py_2 / px_3 on the title row and pb_2 / px_3 under the content at the default Size -- rems -- each followed by the caller's title_style or content_style (gpui-component/accordion.rs, AccordionItem::render), so both are reachable. geometry::accordion_title sets the title row's padding above and below, where expander.header(NONE) states it, and leaves its px_3, the content's too"
        } else {
            "per-Size literals, py_2 / px_3 on the title row and pb_2 / px_3 under the content at the default Size -- rems -- each followed by the caller's title_style or content_style (gpui-component/accordion.rs, AccordionItem::render), so both are reachable"
        })
        .not_themeable("chevron", "a ChevronDown built inline at XSmall in muted_foreground, with no setter (gpui-component/accordion.rs, AccordionItem::render), so expander.arrow(NONE)'s size and colour have no receiver -- Tier U")
        .not_themeable("animation", "reads the theme's spring_control (gpui-component/accordion.rs, AccordionItem). Theme::motion is a writable field (theme/mod.rs, MotionTokens), whose springs the connector leaves at their defaults: gpui-component has one for many parts, where a theme states a transition for each part")
        .instance("animation", if reduce_motion {
            "none: reduced motion is on, so an item's content opens and closes at once (gpui-base/motion.rs, spring)"
        } else {
            "an item's content springs open and shut on spring_control; the chevron turns at once (gpui-component/accordion.rs, AccordionItem::render)"
        })
        .color(accordion_ring(t))
        .not_themeable("focus look", "each header is a Tab stop, marked inside its edge since the card clips its items: while Theme::focus_ring is on, a band FOCUS_RING_WIDTH, 3px, wide in ring with its alpha set to 0.5, otherwise a 1px line in ring (gpui-component/accordion.rs, AccordionItem::render; gpui-component/styled.rs, focus_ring_inside). It is drawn only while the last input was the keyboard (gpui-component/styled.rs, is_focus_visible), from the global ring alone: no part's own ring reaches it")
}

/// The mark upstream's Accordion draws inside a header that has the
/// keyboard focus, under `t`'s `Theme::focus_ring` (gpui-component
/// styled.rs, `focus_ring_inside`).
pub(crate) fn accordion_ring(t: &Theme) -> ColorClaim {
    if t.focus_ring {
        claim(
            "focus band inside the header, ring at 50%",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:520",
        )
    } else {
        claim(
            "focus line inside the header",
            "ring",
            t.ring,
            "gpui-component/styled.rs:522",
        )
    }
}

/// The mark upstream's Stepper draws round a step that has the keyboard
/// focus, under `t`'s `Theme::focus_ring`: a trigger has no border, so with
/// the ring off it is the line at its edge (gpui-component styled.rs,
/// `focus_style`, `FocusLine::Edge`).
pub(crate) fn stepper_ring(t: &Theme) -> ColorClaim {
    if t.focus_ring {
        claim(
            "focus band round the step, ring at 50%",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:417",
        )
    } else {
        claim(
            "focus line at the step's edge",
            "ring",
            t.ring,
            "gpui-component/styled.rs:432",
        )
    }
}

/// A card: a Fill `GroupBox` with no title, on the 0.8.0 model. `native` is
/// the installed 0.8.0 theme `native_theme_gpui::geometry::group_box_content` refined its
/// content from, where it did (`demo::card`): the content then takes
/// `card.container(NONE)`'s fill and edge. `container_margin` is that
/// theme's `layout.container_margin`, which pads the sides the theme leaves
/// unstated. Its geometry line is recorded where the helper applies the
/// builder.
pub fn card(t: &Theme, native: Option<&NtTheme>, container_margin: Option<Pixels>) -> WidgetInfo {
    // No content text: the content is a Label, which paints foreground on
    // its own element over the group box's colour (label.rs:265) and
    // reports itself.
    let info = WidgetInfo::new("GroupBox").variant("Fill, a card");
    let info = match native {
        Some(r) => card_edge(
            info.colors(stated_claim(
                "fill",
                "card.container(NONE).fill",
                fill_of(
                    &r.card.container(WidgetState::NONE),
                    "card.container(NONE).fill",
                ),
                "native-theme-gpui/mapping/builders.rs:799",
            )),
            t,
            r,
            GroupBoxKind::Fill,
        ),
        None => info.color(claim(
            "fill",
            "group_box",
            t.group_box,
            "gpui-component/group_box.rs:145",
        )),
    };
    let own = "p_4, the Fill variant's own";
    let info = match native {
        Some(_) => info.config("padding", content_padding(native, container_margin, own)),
        None => info.not_themeable("padding", content_padding(None, None, own)),
    };
    info.instance("content", "a body-text Label, which reports itself")
}

/// The ring gpui-component's own tab draws while it has the focus from the
/// keyboard.
const UPSTREAM_TAB_RING: &str = "on keyboard focus only: ring, the theme's focus ring colour (without its alpha where the theme says keyboard only or its ring has no width), as an inset shadow 2px wide inside the tab, a literal the theme's focus_ring.stroke.width and focus_ring.offset do not reach (gpui-component/tab/tab.rs:987, ring; :1019-1028, focus_visible)";

/// A `TabBar` of the Tab variant over `labels`, the one at `selected`
/// shown, its per-call seams taken from `native` where a 0.8.0 theme is
/// installed (`demo::tab_row`, `demo::tab`).
pub fn tab_row(
    t: &Theme,
    labels: &[&'static str],
    selected: usize,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = match native {
        Some(r) => upstream_tab_row(t, WidgetInfo::new("TabBar").variant("Tab"))
            .config(
                "font",
                folder_tab_font(&r.typography, &r.tab.label(WidgetState::NONE)),
            )
            .config(
                "size",
                folder_tab_size(r.tab.tab(WidgetState::NONE).min_size),
            ),
        None => upstream_tab_row(t, WidgetInfo::new("TabBar").variant("Tab")).not_themeable(
            "font",
            "text_sm, the Tab's own: no native theme is installed (tab/tab.rs, RenderOnce for Tab)",
        ),
    };
    let shown = labels.get(selected).copied().unwrap_or("none");
    info.instance("tabs", labels.join(", "))
        .instance("selected", shown)
        .instance("click", "selects the tab; the showcase keeps the state. A tab the bar clips is scrolled into view, the next one peeking past it (tab/tab_bar.rs, TabReveal)")
}

/// `info` with what gpui-component's `TabBar` of the Tab variant paints on
/// `t` and what of it no theme reaches.
pub(super) fn upstream_tab_row(t: &Theme, info: WidgetInfo) -> WidgetInfo {
    info
        .color(claim(
                "bar",
                "tab_bar",
                t.tab_bar,
                "gpui-component/tab/tab_bar.rs:663",
            ))
            .color(claim(
                "label",
                "tab_foreground",
                t.tab_foreground,
                "gpui-component/tab/tab.rs:191",
            ))
            .color(claim(
                "selected label",
                "tab_active_foreground",
                t.tab_active_foreground,
                "gpui-component/tab/tab.rs:295",
            ))
            .color(claim(
                "selected tab",
                "tab_active",
                t.tab_active,
                "gpui-component/tab/tab.rs:296",
            ))
            .color(claim(
                "selected tab's sides",
                "border",
                t.border,
                "gpui-component/tab/tab.rs:302",
            ))
            .color(claim(
                "rule under the bar",
                "border",
                t.border,
                "gpui-component/tab/tab_bar.rs:1107",
            ))
            .not_themeable("hover", "transparent: a Tab-variant tab paints no hover fill, and the Tab sets its hover style itself, which replaces one a caller gives (tab/tab.rs, TabVariant::hovered and RenderOnce for Tab), so tab.tab(HOVER).fill has no receiver")
            .not_themeable("edges", "the selected tab's 1px sides and the bar's 1px bottom rule in border, px literals set inside render (tab/tab.rs, TabVariant::selected; tab/tab_bar.rs, RenderOnce for TabBar), while the model's tab.tab(SELECTED).stroke states the tab's own edge")
            .not_themeable("padding", format!("the tab's inner padding, {} on each side at the default Size, is a rem multiple per variant and Size at the theme's font size on a child the Tab builds (tab/tab.rs, TabVariant::inner_paddings), so a caller's padding adds to it rather than replacing it, and the model's tab.tab(NONE).padding is not applied", super::rems_text(crate::demo::TAB_PADDING, t)))
            .not_themeable("focus ring", UPSTREAM_TAB_RING)
}

/// A `TabBar` of the Folder variant over `labels`, the one at `selected`
/// shown and the one at `disabled` taking no click, above the showcase's
/// panel, its per-call seams taken from `native` where a 0.8.0 theme is
/// installed (`demo::folder_tab_row`).
pub fn folder_tab_row(
    t: &Theme,
    labels: &[&'static str],
    selected: usize,
    disabled: usize,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let from = |field: &str| match native {
        Some(_) => format!(", from layout.{field}"),
        None => String::new(),
    };
    let info = WidgetInfo::new("TabBar")
        .variant("Folder")
        .color(if crate::demo::folder_bar_fill(t).is_some() {
            claim("bar", "tab", t.tab, "showcase")
        } else {
            claim(
                "bar",
                "tab_bar",
                t.tab_bar,
                "gpui-component/tab/tab_bar.rs:703",
            )
        })
        .color(claim(
            "label",
            "tab_foreground",
            t.tab_foreground,
            "gpui-component/tab/tab.rs:230",
        ))
        .color(claim(
            "hovered label",
            "tab_active_foreground",
            t.tab_active_foreground,
            "gpui-component/tab/tab.rs:285",
        ))
        .color(claim(
            "selected label",
            "tab_active_foreground",
            t.tab_active_foreground,
            "gpui-component/tab/tab.rs:336",
        ))
        .color(claim(
            "disabled label, at 50%",
            "tab_foreground",
            t.tab_foreground.opacity(0.5),
            "gpui-component/tab/tab.rs:230",
        ))
        .color(claim(
            "selected tab",
            "tab_active",
            t.tab_active,
            "gpui-component/tab/tab.rs:746",
        ))
        .color(claim(
            "hovered tab",
            "secondary",
            t.secondary,
            "gpui-component/tab/tab.rs:748",
        ))
        .color(claim(
            "separator",
            "border",
            t.border,
            "gpui-component/tab/tab.rs:1086",
        ))
        .color(claim("panel", "tab_active", t.tab_active, "showcase"))
        .color(claim(
            "panel text",
            "tab_active_foreground",
            t.tab_active_foreground,
            "showcase",
        ))
        .config("corner radius", format!("{}px drawn: radius_lg, {}px{}, at the default size this bar takes, capped at a third of its {} tab height; Theme::radius, {}px{}, at XSmall and Small, capped the same way (tab/tab.rs, FolderTabMetrics::new)", px_text(t.radius_lg.as_f32().min(FOLDER_TAB_HEIGHT.to_pixels(t.font_size).as_f32() / 3.)), px_text(t.radius_lg.as_f32()), from("corner_radius_lg"), super::rems_text(FOLDER_TAB_HEIGHT, t), px_text(t.radius.as_f32()), from("corner_radius")))
        .not_themeable("outward corners", "the theme's tab.active_outward_corner_radius: upstream's Folder curves at Theme::radius / radius_lg, capped at a third of the height (tab/tab.rs, FolderTabMetrics::new); widgets::TabBar draws the theme's")
        .not_themeable("one radius", "the selected tab's top corners and its curves out into the panel take the same radius, so a theme cannot give them two (tab/tab.rs, FolderTabMetrics); nor can it reach the curves alone: upstream's Folder has no seam for a theme's tab shape. Only on a tab narrower than three radii do the two differ: its top corners shrink to a third of its width, keeping a third of the top flat (tab/tab.rs, paint_folder_tab_shape)")
        .not_themeable("hover", "an inset fill in secondary, a button token, which the connector maps from button.body(NONE).fill, so tab.tab(HOVER).fill has no receiver (tab/tab.rs, Tab::folder_fill)")
        .not_themeable("outline", "none: the selected tab's shape is a filled path, stroked by nothing (tab/tab.rs, paint_folder_tab_shape), so the model's tab.tab(SELECTED).stroke is not drawn")
        .not_themeable("separator", "1px wide in border, a px literal set inside render (tab/tab.rs, RenderOnce for Tab), drawn between two tabs neither of which is selected or hovered (tab/tab_bar.rs, RenderOnce for TabBar)")
        .not_themeable("padding", format!("rem multiples per Size at the theme's font size (tab/tab.rs, FolderTabMetrics::new): the bar's space above the tabs is 0.125, 0.25, 0.25 and 0.5 rem at XSmall, Small, the default size and Large ({} at the default size), the tab's side padding 0.5, 0.5, 0.75 and 1 rem ({}) and the separator 0.75, 0.75, 1 and 1 rem tall ({}), so the model's tab.tab(NONE).padding is not applied", super::rems_text(crate::demo::FOLDER_TOP_PADDING, t), super::rems_text(crate::demo::FOLDER_PADDING_X, t), super::rems_text(crate::demo::FOLDER_SEPARATOR_HEIGHT, t)))
        .not_themeable("gap", format!("{} between two tabs, holding their separator: FOLDER_TAB_GAP, a rem multiple (tab/tab.rs)", super::rems_text(crate::demo::FOLDER_TAB_GAP, t)))
        .not_themeable("height", format!("{} at the default size (1.25, 1.5 and 2.25 rem at XSmall, Small and Large), its content 1.5 rem tall (1, 1.125 and 1.75 rem), as Segmented's: rem multiples per Size at the theme's font size (tab/tab.rs, TabVariant::height and TabVariant::inner_height)", super::rems_text(FOLDER_TAB_HEIGHT, t)))
        .not_themeable("focus ring", UPSTREAM_TAB_RING);
    let info = match native {
        Some(r) => info
            .config(
                "font",
                folder_tab_font(&r.typography, &r.tab.label(WidgetState::NONE)),
            )
            .config(
                "size",
                folder_tab_size(r.tab.tab(WidgetState::NONE).min_size),
            ),
        None => info.not_themeable(
            "font",
            "text_sm, the Tab's own: no native theme is installed (tab/tab.rs, RenderOnce for Tab)",
        ),
    };
    let shown = labels.get(selected).copied().unwrap_or("none");
    let inert = labels.get(disabled).copied().unwrap_or("none");
    info.instance("tabs", labels.join(", "))
        .instance("selected", shown)
        .instance("disabled", inert)
        .instance("click", "selects the tab; the showcase keeps the state. The disabled tab takes none (gpui-base tabs.rs, RenderOnce for Tab)")
        .instance("panel", "the showcase's own, under the bar, filled with tab_active, the colour of the selected tab's shape, so the tab joins it, and labelled in tab_active_foreground, the selected label's colour")
}

/// The font line of a Folder tab's label of the installed 0.8.0 theme,
/// whose `typography` and `tab.label(NONE)`, `label`, it is lettered in
/// (`demo::text_in`) where `label` gives a font gpui can letter it in;
/// else upstream's own label.
pub fn folder_tab_font(
    typography: &native_theme::Typography,
    label: &native_theme::TextStyle,
) -> String {
    match native_theme_gpui::label_font_unmapped(label, "tab.label(NONE)") {
        None => format!(
            "tab.label(NONE): {}, on each label, a child over the text_sm the Tab sets on itself (tab/tab.rs, RenderOnce for Tab)",
            super::drawn_font(label, &super::typography::line_box_text(typography, label))
        ),
        Some(unstated) => format!(
            "text_sm, the Tab's own: the theme states no value gpui can take at {}, so each label is upstream's (tab/tab.rs, RenderOnce for Tab; 0.8.0 spec §10, rule 0)",
            unstated.home()
        ),
    }
}

/// The size line of a Folder tab of the installed 0.8.0 theme, whose
/// `tab.tab(NONE)` states `min_size` (`[width, height]`, each `None` where
/// unstated): each stated least the Tab's style takes, and upstream's own
/// where none is stated.
pub fn folder_tab_size(min_size: [Option<f32>; 2]) -> String {
    let least = |name: &str, home: &str, v: Option<f32>| match v {
        Some(v) => format!("{name} at least {home}, {}px", px_text(v)),
        None => format!("{name} upstream's: the theme states no {home}"),
    };
    let [w, h] = min_size;
    format!(
        "{}; {}; a stated least through the Tab's style, which its own h does not clear (tab/tab.rs, RenderOnce for Tab)",
        least("width", "tab.tab(NONE).min_size[0]", w),
        least("height", "tab.tab(NONE).min_size[1]", h)
    )
}

/// The expanders the connector's `widgets::Expander` draws as `r`'s
/// `expander.*` states them (`demo::expander`,
/// `widgets::ExpanderLook`), on `t`, the gpui-component theme whose own
/// values stand where `r` states none, reading `titles`, each `open` or
/// not, and `gap`, the `layout.widget_gap` that parts the items where the
/// theme states the frame; `e` is the look, which the expander is drawn
/// with only where it maps (`demo::expander`).
#[cfg(feature = "widgets")]
pub fn native_expander(
    r: &NtTheme,
    t: &Theme,
    e: &ExpanderLook,
    titles: [&'static str; 2],
    open: [bool; 2],
    gap: Option<Pixels>,
) -> WidgetInfo {
    // The frame is drawn at the stated stroke's width, upstream's border_1
    // where it states none, unless frame_enabled is false: KDE's expander
    // draws none (§2.27).
    let frame_width = Some(match e.frame_enabled {
        Some(false) => 0.0,
        _ => e.line_width.unwrap_or(f32::from(EXPANDER_LINE_WIDTH)),
    });
    let edge = match (e.frame_enabled == Some(true), e.line.is_some()) {
        (true, true) => edge_claim(
            "each item's frame",
            "expander.container(NONE).stroke.color",
            stroke_color_of(&r.expander.container(WidgetState::NONE)),
            frame_width,
            "native-theme-gpui/widgets/expander.rs:151",
        ),
        (true, false) => edge_claim(
            "each item's frame",
            "border",
            Some(t.border),
            frame_width,
            "native-theme-gpui/widgets/expander.rs:447",
        ),
        (false, true) => edge_claim(
            "frame and the line between items",
            "expander.container(NONE).stroke.color",
            stroke_color_of(&r.expander.container(WidgetState::NONE)),
            frame_width,
            "native-theme-gpui/widgets/expander.rs:151",
        ),
        (false, false) => edge_claim(
            "frame and the line between items",
            "border",
            Some(t.border),
            frame_width,
            "native-theme-gpui/widgets/expander.rs:447",
        ),
    };
    let title = stated_claim(
        "title",
        "expander.header_label(NONE).color",
        text_color_of(&r.expander.header_label(WidgetState::NONE)),
        "native-theme-gpui/widgets/expander.rs:157",
    )
    .unwrap_or_else(|| {
        claim(
            "open title",
            "foreground",
            t.foreground,
            "native-theme-gpui/widgets/expander.rs:449",
        )
    });
    let info = WidgetInfo::new("Expander")
        .variant("drawn by native-theme-gpui's widgets::Expander")
        .colors(edge)
        .color(title);
    let leading = e.arrow_side == Some(native_theme::ArrowSide::Leading);
    let way = if leading {
        "before the title, pointing at it while closed and down while open, as Breeze and the HIG draw a leading arrow"
    } else {
        "after the title, pointing down while closed and up while open, as upstream's Accordion turns its own"
    };
    let glyph = match (&e.mark, e.arrow_size, e.arrow_stroke) {
        (Some(_), Some(_), Some(stroke)) => format!(
            "marks.arrow, the theme's arrow, its line expander.arrow(NONE).stroke_width, {}px, {way}, a side arrow mirrored right to left (native-theme-gpui/widgets/mark.rs, Mark::pointing)",
            px_text(stroke)
        ),
        _ => format!(
            "gpui-component's ChevronDown, turned, {way}: the theme states no marks.arrow, or no expander.arrow(NONE).size or stroke_width, to draw its own with"
        ),
    };
    let info = info.instance("arrow glyph", glyph).color(
        stated_claim(
            "arrow",
            "expander.arrow(NONE).color",
            icon_color_of(&r.expander.arrow(WidgetState::NONE)),
            "native-theme-gpui/widgets/expander.rs:158",
        )
        .unwrap_or_else(|| {
            claim(
                "arrow",
                "muted_foreground",
                t.muted_foreground,
                "native-theme-gpui/widgets/expander.rs:449",
            )
        }),
    );
    let hovered = stated_claim(
        "arrow, hovered",
        "expander.arrow(HOVER).color",
        state_icon_color_of(&r.expander.arrow(WidgetState::HOVER)),
        "native-theme-gpui/widgets/expander.rs:164",
    );
    let info = match hovered {
        Some(hovered) => info.color(hovered),
        None => info.not_themeable(
            "arrow, hovered",
            "as at rest: no rule states expander.arrow(HOVER).color",
        ),
    };
    let info = info.colors(stated_claim(
        "arrow, open",
        "expander.arrow(OPEN).color",
        state_icon_color_of(&r.expander.arrow(WidgetState::OPEN)),
        "native-theme-gpui/widgets/expander.rs:934",
    ));
    let info = info
        .config("arrow", match e.arrow_size {
            Some(size) => format!("expander.arrow(NONE).size, {}px", px_text(size)),
            None => "not stated: upstream's xsmall arrow (gpui-component/accordion.rs, AccordionItem::render)".to_string(),
        })
        .config("arrow side", match e.arrow_side {
            Some(side) => format!("expander.arrow_side, {side:?}"),
            None => "not stated: upstream's Accordion's, after the title (gpui-component/accordion.rs, AccordionItem::render)".to_string(),
        })
        .config("arrow gap", match e.arrow_gap {
            Some(gap) => format!("expander.arrow_gap, {}px", px_text(gap)),
            None => "not stated: upstream's AccordionItem's gap_3 (gpui-component/accordion.rs, AccordionItem::render)".to_string(),
        });
    let hover = stated_claim(
        "hovered title",
        "expander.header(HOVER).fill",
        state_fill_of(
            &r.expander.header(WidgetState::HOVER),
            "expander.header(HOVER).fill",
        ),
        "native-theme-gpui/widgets/expander.rs:176",
    );
    let info = match hover.read {
        Ok(Some(hover)) => info.color(hover),
        Err(unmapped) => info.fill_unmapped(hover.role, unmapped),
        Ok(None) => info.not_themeable(
            "hover",
            "none: no rule states expander.header(HOVER).fill, and upstream's title row has no hover style of its own (gpui-component/accordion.rs, AccordionItem::hover)",
        ),
    };
    let shown: Vec<&str> = titles
        .iter()
        .zip(open)
        .filter(|(_, open)| *open)
        .map(|(title, _)| *title)
        .collect();
    let info = expander_focus(info, r);
    let fill = stated_claim(
        "fill",
        "expander.container(NONE).fill",
        fill_of(
            &r.expander.container(WidgetState::NONE),
            "expander.container(NONE).fill",
        ),
        "native-theme-gpui/widgets/expander.rs:155",
    );
    let info = match fill.read {
        Ok(Some(fill)) if e.frame_enabled != Some(false) => info.color(fill),
        Err(unmapped) => info.fill_unmapped(fill.role, unmapped),
        Ok(Some(_)) => info.not_themeable(
            "fill",
            "none: the expander is unframed (expander.frame_enabled false), so the window's background shows",
        ),
        Ok(None) => info.not_themeable(
            "fill",
            "not stated: each item upstream's accordion, as its AccordionItem fills itself (gpui-component/accordion.rs, RenderOnce for AccordionItem)",
        ),
    };
    let content = r.expander.content(WidgetState::NONE);
    let info = if content.stated.is_empty() {
        info.config(
            "body",
            "in the item's own fill: the theme states no expander.content",
        )
    } else {
        info.colors(stated_claim(
            "body fill",
            "expander.content(NONE).fill",
            fill_of(&content, "expander.content(NONE).fill"),
            "showcase",
        ))
        .config(
            "body",
            "in the box of expander.content, from the title row's foot to the frame's line, rounded below as the frame inside its line, its stated padding sides in place of the indent and the gap (native-theme-gpui/widgets/expander.rs, content_frame)",
        )
    };
    info.config("title row", expander_title_row(e, &r.typography, t))
    .config("edge", expander_edge(e, t, gap))
    .config(
        "body indent",
        match e.content_indent {
            Some(indent) => format!("expander.content_indent, {}px", px_text(indent)),
            None => {
                "not stated: upstream's AccordionItem's px_3 (gpui-component/accordion.rs, AccordionItem::render)"
                    .to_string()
            }
        },
    )
    .config("padding", expander_padding(e, gap))
    .config("shadows", expander_shadows(e))
    .instance("items", titles.join(", "))
    .instance(
        "open",
        if shown.is_empty() {
            "none".to_string()
        } else {
            shown.join(", ")
        },
    )
    .instance(
        "click",
        "a title opens or closes its item; the showcase keeps the state",
    )
}

/// The title row line of the theme-drawn expander `e`, lettered over
/// `typography`, on `t`: its height, at least
/// `expander.header(NONE).min_size[1]` where stated and growing with its
/// text, else upstream's, which sets none; and its title's font,
/// `expander.header_label(NONE)` where it gives one gpui can letter it in,
/// else upstream's.
#[cfg(feature = "widgets")]
pub(crate) fn expander_title_row(
    e: &ExpanderLook,
    typography: &native_theme::Typography,
    t: &Theme,
) -> String {
    let height = match e.header_height {
        Some(height) => format!(
            "at least expander.header(NONE).min_size[1], {}px, growing with its text (native-theme-gpui/widgets/expander.rs, Expander)",
            px_text(height)
        ),
        None => "as tall as its content and padding: the theme states no expander.header(NONE).min_size[1], and upstream's sets no height (gpui-component/accordion.rs, AccordionItem::render)".to_string(),
    };
    let font = match native_theme_gpui::label_font_unmapped(&e.font, "expander.header_label(NONE)")
    {
        None => format!(
            "the title in expander.header_label(NONE): {}",
            super::drawn_font(
                &e.font,
                &super::typography::line_box_text(typography, &e.font)
            )
        ),
        Some(unstated) => format!(
            "the title upstream's, font_medium at {}: the theme states no value gpui can take at {} (gpui-component/accordion.rs, AccordionItem::render; 0.8.0 spec §10, rule 0)",
            super::rems_text(EXPANDER_TITLE_SIZE, t),
            unstated.home()
        ),
    };
    format!("{height}, {font}")
}

/// What frames the theme-drawn expander `e` and parts its items, the
/// items `gap` (`layout.widget_gap`) apart where each is framed on its own.
#[cfg(feature = "widgets")]
pub(crate) fn expander_edge(e: &ExpanderLook, t: &Theme, gap: Option<Pixels>) -> String {
    let colour = match e.line {
        Some(_) => "expander.container(NONE).stroke.color",
        None => "upstream's border, as the theme states no expander.container(NONE).stroke.color",
    };
    let width = match e.line_width {
        Some(width) => format!(
            "expander.container(NONE).stroke.width, {}px",
            px_text(width)
        ),
        None => format!(
            "upstream's border_1, {}px, as the theme states no expander.container(NONE).stroke.width",
            px_text(f32::from(EXPANDER_LINE_WIDTH))
        ),
    };
    let radius = match e.radius {
        Some(radius) => format!(
            "expander.container(NONE).corners, {}px",
            px_text(radius.max(0.0))
        ),
        None => format!(
            "upstream's radius_lg, {}px, as the theme states no expander.container(NONE).corners",
            px_text(t.radius_lg.as_f32())
        ),
    };
    match e.frame_enabled {
        Some(false) => {
            "none: expander.frame_enabled is false, no frame and no line between the items"
                .to_string()
        }
        _ if e.line_width.is_some_and(|width| width <= 0.0) => format!(
            "none: expander.container(NONE).stroke.width is 0; the items are still rounded by {radius}"
        ),
        Some(true) => {
            let apart = match gap {
                Some(gap) => format!("layout.widget_gap, {}px, apart", px_text(gap.as_f32())),
                None => "with no gap between them: layout.widget_gap is unstated".to_string(),
            };
            format!("each item framed on its own by {colour} at {width}, radius {radius}, {apart}")
        }
        None => format!(
            "{colour} at {width}, radius {radius}, round the whole and between the items, as upstream's bordered Accordion frames them: expander.frame_enabled is unstated"
        ),
    }
}

/// The shadows the theme-drawn expander `e`'s frame casts
/// (`native_theme_gpui::widgets::shadows_of`): every layer
/// `expander.container(NONE).shadows` states, its offset, blur and spread,
/// in the theme's order (`e`'s is the back one first, its reverse), where
/// the frame is drawn; none where it states none, or the expander is
/// unframed; none where it states nothing, as upstream's Accordion casts
/// none.
#[cfg(feature = "widgets")]
pub(crate) fn expander_shadows(e: &ExpanderLook) -> String {
    match (&e.shadows, e.frame_enabled) {
        (_, Some(false)) => {
            "none: the expander is unframed (expander.frame_enabled false)".to_string()
        }
        (None, _) => "not stated: none, as upstream's Accordion casts none (gpui-component/accordion.rs, Accordion::render)".to_string(),
        (Some(layers), _) if layers.is_empty() => {
            "none: expander.container(NONE).shadows states none".to_string()
        }
        (Some(layers), _) => format!(
            "expander.container(NONE).shadows, every layer as the frame draws it (native-theme-gpui/widgets/frame.rs, PartFrame), in the theme's order, the first on top (x y blur spread; the blur as gpui's sigma, half the theme's): {}",
            layers
                .iter()
                .rev()
                .map(|layer| format!(
                    "{}{} {} {} {}",
                    if layer.inset { "inset " } else { "" },
                    px_text(layer.offset.x.as_f32()),
                    px_text(layer.offset.y.as_f32()),
                    px_text(layer.blur_radius.as_f32()),
                    px_text(layer.spread_radius.as_f32()),
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// How the theme-drawn expander `e` pads its title rows, side by side, and
/// its body: a stated `expander.header(NONE)` padding side as it states it,
/// an unstated left or right by upstream's px_3, an unstated top or bottom
/// by upstream's py_2 (native-theme-gpui/widgets/expander.rs, `padded`);
/// the body right and below as upstream's AccordionItem pads it wherever no
/// `gap` (`layout.widget_gap`) parts it from its title: inside the frame
/// upstream's draws, where `frame_enabled` is unstated, and where the
/// layout states no gap.
#[cfg(feature = "widgets")]
pub(crate) fn expander_padding(e: &ExpanderLook, gap: Option<Pixels>) -> String {
    let [top, right, bottom, left] = e.padding;
    let side = |name: &str, value: Option<f32>, across: bool| match (value, across) {
        (Some(v), _) => format!("{name} {}px", px_text(v)),
        (None, true) => format!("{name} upstream's px_3 (expander.rs, PADDING_X)"),
        (None, false) => format!("{name} upstream's py_2 (expander.rs, PADDING_Y)"),
    };
    let body = match (e.frame_enabled, gap) {
        (Some(_), Some(_)) => {
            "the body has no padding beyond its indent, a title being layout.widget_gap above its body"
        }
        (Some(_), None) => {
            "the body padded right by px_3 and below by pb_2, upstream's AccordionItem's (gpui-component/accordion.rs, AccordionItem::render), as no layout.widget_gap is stated to part it from its title"
        }
        (None, _) => {
            "the body padded right by px_3 and below by pb_2, upstream's AccordionItem's (gpui-component/accordion.rs, AccordionItem::render), inside the frame upstream's Accordion draws"
        }
    };
    format!(
        "expander.header(NONE).padding on each title row: {}, {}, {}, {}; {body}",
        side("top", top, false),
        side("right", right, true),
        side("bottom", bottom, false),
        side("left", left, true),
    )
}

/// A row of tabs `native_theme_gpui::widgets::TabBar` draws as the
/// installed 0.8.0 theme `r`'s `tab.*` states a tab, as `TabLook::of`
/// reads it (`demo::native_tab_strip`), under `variant`: the page tabs, the
/// inspector's and the Basic page's. Each claim names the home the look
/// reads and cites the line of `widgets/tab_bar.rs` that spells it. Where
/// the look or the label's font cannot be built, `widgets::TabBar` draws
/// gpui-component's Tab-variant `TabBar` on `t` in its place
/// (`TabBar::fallback`), and the info is upstream's, with the reason. The
/// bar stands alone, the Basic page's.
#[cfg(feature = "widgets")]
pub fn native_tab_row(t: &Theme, r: &NtTheme, variant: &'static str) -> WidgetInfo {
    tab_row_info(t, r, variant, false)
}

/// [`native_tab_row`] of a bar over its pages (`widgets::TabPages`): the
/// page tabs', `ruled` with a `widgets::Separator` under it where the bar
/// draws no line of its own (`demo::tab_bar_draws_its_line`), and the
/// inspector's.
#[cfg(feature = "widgets")]
pub fn native_page_tab_row(
    t: &Theme,
    r: &NtTheme,
    variant: &'static str,
    ruled: bool,
) -> WidgetInfo {
    let info = tab_row_info(t, r, variant, true);
    // gpui-component's bar, drawn where the look cannot be, has its line.
    if crate::demo::tab_bar_draws_its_line(r) || TabLook::of(r).is_err() {
        return info;
    }
    if ruled {
        info.config("line under the bar", "none of the bar's: the theme states no tab.layout, and over its pages widgets::TabBar draws none then (native-theme-gpui/widgets/tab_bar/line.rs, BarLine::of); a widgets::Separator under it parts it from the page, separator.color, separator.thickness thick, one device pixel at least (demo::native_tab_bar): tab.bar(NONE).stroke is not applied")
    } else {
        info.config("line under the bar", "none: the theme states no tab.layout, and over its pages widgets::TabBar draws none then (native-theme-gpui/widgets/tab_bar/line.rs, BarLine::of): tab.bar(NONE).stroke is not applied")
    }
}

/// How far off its place a tab's or a segment's box is drawn by `margin`, at
/// `home`.
fn drawn_off(home: &str, margin: &native_theme::Edges) -> String {
    let sides = [margin.top, margin.right, margin.bottom, margin.left];
    if sides == [0.0; 4] {
        return format!("none: {home} is 0, its box drawn at its place");
    }
    let [top, right, bottom, left] = sides.map(px_text);
    format!(
        "{home}, {top}, {right}, {bottom} and {left}px at the top, right, bottom and left: paint alone, the box drawn so far inside its place, over its neighbour where below 0, and the label and the presses at the place"
    )
}

/// [`native_tab_row`], the bar over its pages where `over_pages`, whose
/// line under no stated `tab.layout` the caller names.
#[cfg(feature = "widgets")]
fn tab_row_info(t: &Theme, r: &NtTheme, variant: &'static str, over_pages: bool) -> WidgetInfo {
    let label = r.tab.label(WidgetState::NONE);
    let drawn = TabLook::of(r).and_then(|look| {
        match native_theme_gpui::label_font_unmapped(&label, "tab.label(NONE)") {
            None => Ok(look),
            Some(unstated) => Err(unstated),
        }
    });
    let look = match drawn {
        Ok(look) => look,
        Err(unstated) => {
            let reason = format!(
                "{unstated}, so widgets::TabBar draws gpui-component's TabBar of the Tab variant in its place (native-theme-gpui/widgets/tab_bar.rs, TabLook::of, TabBar::fallback)"
            );
            return upstream_tab_row(t, WidgetInfo::new("TabBar").variant(variant))
                .config("drawn by", reason.clone())
                .config("selection mark", format!("upstream's: {reason}"))
                .config("gap", format!("upstream's: {reason}"))
                .not_themeable("font", "text_sm, the Tab's own: widgets::TabBar draws upstream's TabBar (tab/tab.rs, RenderOnce for Tab)");
        }
    };
    let selected = r.tab.tab(WidgetState::SELECTED);
    // Each value the helper reads at its home, which TabLook::of read
    // there too: the look built, every one of them is stated.
    let info = WidgetInfo::new("TabBar")
        .variant(variant)
        .colors(stated_claim(
            "bar",
            "tab.bar(NONE).fill",
            fill_of(&r.tab.bar(WidgetState::NONE), "tab.bar(NONE).fill"),
            "native-theme-gpui/widgets/tab_bar.rs:311",
        ))
        .colors(stated_claim(
            "unselected tab",
            "tab.tab(NONE).fill",
            fill_of(&r.tab.tab(WidgetState::NONE), "tab.tab(NONE).fill"),
            "native-theme-gpui/widgets/tab_bar.rs:312",
        ))
        .colors(stated_claim(
            "label",
            "tab.label(NONE).color",
            text_color_of(&r.tab.label(WidgetState::NONE)),
            "native-theme-gpui/widgets/tab_bar.rs:313",
        ))
        .colors(stated_claim(
            "selected tab",
            "tab.tab(SELECTED).fill",
            fill_of(&r.tab.tab(WidgetState::SELECTED), "tab.tab(SELECTED).fill"),
            "native-theme-gpui/widgets/tab_bar.rs:320",
        ))
        .colors(stated_claim(
            "selected label",
            "tab.label(SELECTED).color",
            text_color_of(&r.tab.label(WidgetState::SELECTED)),
            "native-theme-gpui/widgets/tab_bar.rs:321",
        ))
        .colors(edge_claim(
            "selected tab's outline",
            "tab.tab(SELECTED).stroke.color",
            Some(look.border),
            Some(f32::from(look.border_width)),
            "native-theme-gpui/widgets/tab_bar.rs:485",
        ))
        .colors(stated_claim(
            "hovered unselected tab, in place of its fill, over the bar",
            "tab.tab(HOVER).fill",
            state_fill_of(&r.tab.tab(WidgetState::HOVER), "tab.tab(HOVER).fill"),
            "native-theme-gpui/widgets/tab_bar.rs:314",
        ))
        .colors(
            // With no rule for HOVER, gpui-component's own hovered label,
            // the selected tab's (TabLook::of).
            match state_text_color_of(&r.tab.label(WidgetState::HOVER)) {
                Some(_) => stated_claim(
                    "hovered label",
                    "tab.label(HOVER).color",
                    state_text_color_of(&r.tab.label(WidgetState::HOVER)),
                    "native-theme-gpui/widgets/tab_bar.rs:318",
                ),
                None => stated_claim(
                    "hovered label, none stated: the selected tab's, gpui-component's own",
                    "tab.label(SELECTED).color",
                    text_color_of(&r.tab.label(WidgetState::SELECTED)),
                    "native-theme-gpui/widgets/tab_bar.rs:504",
                ),
            },
        )
        // Only where the look has the line: TabBar draws none otherwise.
        .colors(stated_claim(
            "selected tab's line",
            "tab.indicator(SELECTED).fill",
            fill_of(
                &r.tab.indicator(WidgetState::SELECTED),
                "tab.indicator(SELECTED).fill",
            )
            .map(|fill| look.indicator.and(fill)),
            "native-theme-gpui/widgets/tab_bar.rs:336",
        ));
    let [top, right, bottom, left] = padding_of(&r.tab.tab(WidgetState::NONE));
    let across = |stated: Option<f32>| match stated {
        Some(v) => format!("{}px", px_text(v)),
        None => format!(
            "upstream's {} (tab/tab.rs, TabVariant::inner_paddings)",
            super::rems_text(crate::demo::TAB_PADDING, t)
        ),
    };
    let up_down = |stated: Option<f32>| match stated {
        Some(v) => format!("{}px", px_text(v)),
        None => "unstated".to_string(),
    };
    let radius = if selected.stated.contains(native_theme::PartStated::CORNERS) {
        format!(
            "tab.tab(SELECTED).corners, {}px",
            px_text(look.radius.as_f32())
        )
    } else {
        "square, gpui-component's own for its Tab variant, as the theme states no tab.tab(SELECTED).corners (tab/tab.rs, TabVariant::radius)".to_string()
    };
    let outline = if look.border_width.as_f32() > 0.0 {
        format!(
            "tab.tab(SELECTED).stroke on the selected tab only: {}px, on its top corners {radius}, as Breeze and Windows draw it (docs/platform-facts.md §2.11){}{}",
            px_text(look.border_width.as_f32()),
            super::side_colours_text(look.border_colors),
            if look.outward_radius.is_some() {
                "; no bottom edge: it runs on down the outward corners instead"
            } else {
                ""
            }
        )
    } else {
        format!(
            "none: the theme states no tab.tab(SELECTED).stroke, or states it has none; the selected tab's top corners {radius}"
        )
    };
    let info = info
        .config(
            "selected tab's margin",
            drawn_off("tab.tab(SELECTED).margin", &selected.margin),
        )
        .config(
            "size",
            match look.min_width_stated {
                Some(width) => format!(
                    "each tab at least tab.tab(NONE).min_size[0], {}px, by tab.tab(NONE).min_size[1], {}px",
                    px_text(width.as_f32()),
                    px_text(look.min_height.as_f32())
                ),
                None => format!(
                    "each tab as wide as its label and padding (the theme states no tab.tab(NONE).min_size[0]), at least tab.tab(NONE).min_size[1], {}px, high",
                    px_text(look.min_height.as_f32())
                ),
            },
        )
        .config(
            "font",
            format!(
                "tab.label(NONE): {}",
                super::drawn_font(
                    &label,
                    &super::typography::line_box_text(&r.typography, &label)
                )
            ),
        )
        .config(
            "padding",
            format!(
                "tab.tab(NONE).padding: left {}, right {}; top and bottom {} and {}",
                across(left),
                across(right),
                up_down(top),
                up_down(bottom)
            ),
        )
        .config("outline", outline)
        .config("outward corners", match look.outward_radius {
            Some(radius) => format!(
                "tab.active_outward_corner_radius, {}px: the selected tab curves out into the bar's bottom edge at both feet, its outline following, with no bottom edge (native-theme-gpui/widgets/tab_bar.rs, TabLook::outward_radius)",
                px_text(radius.as_f32())
            ),
            None => "none: the theme states no outward corners, so the selected tab's feet are square".to_string(),
        })
        .config("selection mark", match look.indicator {
            Some(line) => format!(
                "a line tab.indicator(SELECTED).min_size[1], {}px, thick along the selected tab's {} edge, tab.indicator_side, in tab.indicator(SELECTED).fill, over its outline (native-theme-gpui/widgets/tab_bar.rs, TabIndicator)",
                px_text(line.width.as_f32()),
                match line.side {
                    TabIndicatorSide::Top => "top",
                    TabIndicatorSide::Bottom => "bottom",
                }
            ),
            None => "none: the theme states no indicator -- widgets::TabBar draws one only where tab.indicator(SELECTED).fill, tab.indicator(SELECTED).min_size[1] and tab.indicator_side are all stated -- so the selected tab is marked by its fill, label and outline alone".to_string(),
        })
        .config("gap", match r.tab.item_gap {
            Some(_) => format!("{}px between neighbouring tabs, tab.item_gap", px_text(look.gap.as_f32())),
            None => "none: tab.item_gap is unstated, and widgets::TabBar lays its tabs with none, as gpui-component lays its default variant's (tab/tab_bar.rs, TabBar::render)".to_string(),
        });
    let info = if r.tab.layout == Some(native_theme::TabLayout::QTabBar) {
        info.config("line under the bar", "tab.bar(NONE).stroke at its bottom, tab.layout QTabBar: drawn before the tabs on the bar's last device row (kde-more.md K249, below 1 aliased, K440); where the bar stands over its pages, on the row under the tabs, the bar as high as its tabs and the line, open under the selected tab, its fill and side lines running down to the line's bottom: in document mode one device pixel (K813, K1008); framed, as the page row's does, tab.bar(NONE).stroke's width in logical px from the bar's leading padding on (K813, K814) (native-theme-gpui/widgets/tab_bar/line.rs, BarLine::of, rows)")
    } else if r.tab.layout == Some(native_theme::TabLayout::GtkNotebook) {
        info.config("line under the bar", "tab.bar(NONE).stroke at its bottom, tab.layout GtkNotebook: its width in logical px on the bar's last rows, across the whole bar, drawn before the tabs and taking no room, so a tab with no fill shows it (gnome-black-box.md GN-46, GN-78); the tabs from tab.bar(NONE).padding (native-theme-gpui/widgets/tab_bar/line.rs, BarLine::notebook)")
            .config("overflow", "tab.layout GtkNotebook: no menu button and no elision; one scroll button at each end, tab.scroll_button's width and the bar's height, its arrow pointing to its own end in tab.scroll_arrow's colour, a disabled one at tab.scroll_arrow(DISABLED)'s (under tab.interaction GtkNotebook the one at the current tab's end, else the one at the reached end of the strip); between them only whole tabs, widened to share the room, the first and the last 1 under the buttons, the bar's padding not laid at their ends (GN-77) (native-theme-gpui/widgets/tab_bar/scroll.rs, end_buttons, paging_probe); the strip moves only when the current tab becomes one it does not show, by whole tabs, as far as puts that tab in the slot at the end it came in from, in the frame that draws it (TabLayout::GtkNotebook, GN-81a, GN-81f) (native-theme-gpui/widgets/tab_bar/scroll.rs, Paging::follow)")
            .config("scroll buttons' press", if r.tab.interaction == Some(native_theme::TabInteraction::GtkNotebook) {
                "tab.interaction GtkNotebook: a left press makes the next or the previous tab current at the press, never going round, the button at that end disabled; held, again about 500 ms after the press, then about every 250 ms, to that end; a right press the last or the first tab; a middle press none; every press gives the focus to the bar on its current tab, with no ring; Left and Right (swapped right to left) and Ctrl+Page Up / Page Down go round, Home and End to the ends; the wheel chooses no tab (gnome-black-box.md GN-81) (native-theme-gpui/widgets/tab_bar/scroll.rs, Press; tab_bar.rs, notebook_key)"
            } else {
                "tab.interaction states no notebook: a left press scrolls the strip by a tab, the current tab kept, as a scroll button of the connector's own does on the press alone (native-theme-gpui/widgets/tab_bar/scroll.rs, Press::scroll)"
            })
    } else if over_pages {
        info
    } else if look.outward_radius.is_some() {
        info.config("line under the bar", "none: the theme states no tab.layout, and its selected tab curves out at its feet, as that of gpui-component's Folder variant, whose bar has no line (gpui-component/tab/tab_bar.rs, TabBar::render; native-theme-gpui/widgets/tab_bar/line.rs, BarLine::of)")
    } else {
        info.color(claim(
            "line under the bar",
            "border",
            t.border,
            "gpui-component/tab/tab_bar.rs:1107",
        ))
        .not_themeable("line under the bar", "gpui-component's, 1px in border on the bar's bottom, drawn before the tabs, as widgets::TabBar draws it standing alone where the theme states no tab.layout (native-theme-gpui/widgets/tab_bar/line.rs, BarLine::of): tab.bar(NONE).stroke is not applied")
    };
    tab_bar_ring(info, r)
}

/// `info` with the focus ring `widgets::TabBar` draws round a tab under the
/// 0.8.0 theme `r`, as `FocusRing::indicator` reads it
/// (native-theme-gpui/widgets/mod.rs): the tab's own where the theme states
/// one (`tab.tab(FOCUSED).focus`, `widgets::part_focus`), else the global
/// ring; its stroke's colour, its width wide, a band inside the tab over its
/// fills, and its second ring inward from it where stated, in the ring's
/// stated corners, else the tab's. A ring the bar cannot draw
/// (`widgets::part_ring_unmapped`) is named at its home, and the offset the
/// band draws other than stated (`TabLook::ring_unmapped`) is not mapped.
#[cfg(feature = "widgets")]
fn tab_bar_ring(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    use native_theme::{FocusTrigger, Stroke};
    use native_theme_gpui::widgets::{RingHomes, part_focus, part_ring_unmapped};
    let selected = r
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
    if let Some((f, homes)) = part_focus(r, &selected, RingHomes::TAB)
        && f.kind == native_theme::FocusKind::Underline
    {
        return tab_bar_underline(info, r, f, homes, &selected);
    }
    let part = r.tab.tab(WidgetState::FOCUSED);
    let Some((f, homes)) = part_focus(r, &part, RingHomes::TAB) else {
        return info.config(
            "focus ring",
            "none: the theme states tab.tab(FOCUSED).focus with no indicator, so the tab has none (native-theme-gpui/widgets/mod.rs, part_focus)",
        );
    };
    if f.kind == native_theme::FocusKind::Underline {
        return tab_bar_underline(info, r, f, homes, &part);
    }
    if let Some(unmapped) = part_ring_unmapped(r, &part, RingHomes::TAB) {
        return info.config(
            "focus ring",
            format!(
                "none: the theme states no value gpui can take at {} (native-theme-gpui/widgets/mod.rs, FocusRing::indicator)",
                unmapped.home()
            ),
        );
    }
    let at = homes.kind.strip_suffix(".kind").unwrap_or(homes.kind);
    let offset = f.offset;
    let stroke = match &f.stroke {
        Stroke::Uniform { width, .. }
            if width.is_finite() && offset.is_finite() && *width > 0.0 =>
        {
            Some(*width)
        }
        _ => None,
    };
    let Some(width) = stroke else {
        return info.config(
            "focus ring",
            format!(
                "none: the theme states no ring, its {at}.stroke.width not positive, or its {at}.offset not finite (native-theme-gpui/widgets/mod.rs, FocusRing::indicator)"
            ),
        );
    };
    let inner = match &f.inner_stroke {
        Stroke::Uniform { width, .. } if width.is_finite() && *width > 0.0 => Some(*width),
        _ => None,
    };
    let info = if homes == RingHomes::GLOBAL {
        info.colors(stated_claim(
            "focus ring",
            "focus_ring.stroke.color",
            ring_stroke_color_of(&r.focus_ring.stroke),
            "native-theme-gpui/widgets/mod.rs:527",
        ))
        .colors(inner.and_then(|_| {
            stated_claim(
                "focus ring inner",
                "focus_ring.inner_stroke.color",
                ring_stroke_color_of(&r.focus_ring.inner_stroke),
                "native-theme-gpui/widgets/mod.rs:528",
            )
        }))
    } else {
        info.config(
            "focus ring",
            format!(
                "the tab's own ring in place of the global one: {} and, where stated, {}, as stated (native-theme-gpui/widgets/mod.rs, part_focus, FocusRing::indicator)",
                homes.stroke, homes.inner_stroke
            ),
        )
    };
    let info = info.config(
        "focus ring",
        format!(
            "{} a band {at}.stroke.width, {}px, wide inside the tab against its edge, drawn over the tab's fills, {}{} (native-theme-gpui/widgets/tab_bar.rs, TabBar)",
            match f.trigger {
                Some(FocusTrigger::KeyboardOnly) => {
                    "on the focused tab, for a focus that followed a key press only (native-theme-gpui/widgets/mod.rs, focus_followed_key):"
                }
                None => {
                    "on the focused tab, for a focus that followed a key press only: the theme states no trigger, and gpui-component's own tab rings a keyboard focus only (gpui-component/tab/tab.rs:1019, focus_visible; native-theme-gpui/widgets/mod.rs, OwnTrigger):"
                }
                Some(_) => "on the focused tab:",
            },
            px_text(width),
            match f.corners {
                Some(_) => format!(
                    "in {at}.corners, its base line's, which lies between the two bands, the band's outer edge rounded by them and the ring's width"
                ),
                None => "in the tab's corners".to_owned(),
            },
            match inner {
                Some(inner) => format!(
                    ", and {at}.inner_stroke {}px wide inward from it, a band whose outer corners are the first band's less the first's width, at least 0",
                    px_text(inner)
                ),
                None => String::new(),
            }
        ),
    );
    TabLook::ring_unmapped(r, &part)
        .into_iter()
        .fold(info, |info, unmapped| {
            let note = if unmapped.home() == homes.offset {
                format!(
                    "not mapped: {}, {}px: the band lies against the tab's edge, the offset minus the stroke's width, -{}px; the tabs' row scrolls sideways and clips what lies left of the first tab and right of the last, so a ring placed outside a tab would lose a band there (native-theme-gpui/widgets/tab_bar.rs, TabLook::ring_unmapped; gpui/style.rs, overflow_mask)",
                    unmapped.home(),
                    px_text(offset),
                    px_text(width)
                )
            } else {
                format!(
                    "not mapped: {} (native-theme-gpui/widgets/tab_bar.rs, TabLook::ring_unmapped)",
                    unmapped.home()
                )
            };
            info.config("focus ring", note)
        })
}

/// `info` with the line `widgets::TabBar` draws under a focused tab's label
/// where the tab's indicator `f` at `part`, at `homes`, is an underline
/// (kde-breeze's on a selected tab, kde-more.md K164), as `Underline` reads
/// it (native-theme-gpui/widgets/underline.rs); a stroke it cannot draw is
/// named at its home (`TabLook::ring_unmapped`).
#[cfg(feature = "widgets")]
fn tab_bar_underline(
    info: WidgetInfo,
    r: &NtTheme,
    f: &native_theme::FocusIndicator,
    homes: native_theme_gpui::widgets::RingHomes,
    part: &native_theme::PartStyle,
) -> WidgetInfo {
    use native_theme::Stroke;
    if let Some(unmapped) = TabLook::ring_unmapped(r, part).first() {
        return info.config(
            "focus line",
            format!(
                "not mapped: {}: a line stated per side, which the tab bar does not draw under a label (native-theme-gpui/widgets/tab_bar.rs, TabLook::ring_unmapped)",
                unmapped.home()
            ),
        );
    }
    let at = homes.kind.strip_suffix(".kind").unwrap_or(homes.kind);
    let width = match &f.stroke {
        Stroke::Uniform { width, .. }
            if width.is_finite() && f.offset.is_finite() && *width > 0.0 =>
        {
            *width
        }
        _ => {
            return info.config(
                "focus line",
                format!(
                    "none: the theme states no line, its {at}.stroke.width not positive, or its {at}.offset not finite (native-theme-gpui/widgets/underline.rs, Underline::of)"
                ),
            );
        }
    };
    info.config(
        "focus line",
        underline_text(f, at, width, "tab", "label", "tab"),
    )
}

/// What a focus underline `f` stated at `at`, `width` wide, draws on the
/// focused `widget` under its `text`, clipped to the `clip`'s box
/// (native-theme `FocusKind::Underline`, design run 9 ruling 5).
#[cfg(feature = "widgets")]
fn underline_text(
    f: &native_theme::FocusIndicator,
    at: &str,
    width: f32,
    widget: &str,
    text: &str,
    clip: &str,
) -> String {
    use native_theme::FocusTrigger;
    let trigger = match f.trigger {
        Some(FocusTrigger::KeyboardOnly) | None => {
            format!("on the focused {widget}, for a focus that followed a key press only")
        }
        Some(_) => format!("on the focused {widget}"),
    };
    format!(
        "{trigger}: a line under the {text} in {at}.stroke.color, {at}.stroke.width, {}px, thick, its centre {at}.offset, {}px, below the {text}'s box with each edge moved out to a whole logical pixel, reaching {}px past the box on either side, each edge times the window's scale rounded to a whole device pixel, halves up, and clipped to the {clip}'s box, in place of a ring (native-theme FocusKind::Underline; native-theme-gpui/widgets/underline.rs, Underline::rect)",
        px_text(width),
        px_text(f.offset),
        px_text(width / 2.)
    )
}

/// `info` with the focus look `widgets::Expander`'s title row draws, a Tab
/// stop: the line under its title where the theme's indicator for
/// `expander.header` is an underline (kde-breeze's, kde-more.md K201), else
/// the row's own ring where the theme states one; what it cannot draw is
/// named at its home (`ExpanderLook::ring_unmapped`).
#[cfg(feature = "widgets")]
fn expander_focus(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    use native_theme::Stroke;
    use native_theme_gpui::widgets::{ExpanderLook, RingHomes, part_focus};
    if let Some(unmapped) = ExpanderLook::ring_unmapped(r) {
        return info.config(
            "focus look",
            format!(
                "not mapped: {}: no indicator of the title row's own the theme-drawn controls can draw, and the row draws no other (native-theme-gpui/widgets/expander.rs, ExpanderLook::ring_unmapped)",
                unmapped.home()
            ),
        );
    }
    let part = r.expander.header(WidgetState::FOCUS_VISIBLE);
    match part_focus(r, &part, RingHomes::EXPANDER) {
        Some((f, homes)) if f.kind == native_theme::FocusKind::Underline => {
            let at = homes.kind.strip_suffix(".kind").unwrap_or(homes.kind);
            match &f.stroke {
                Stroke::Uniform { width, .. }
                    if width.is_finite() && f.offset.is_finite() && *width > 0.0 =>
                {
                    info.config(
                        "focus line",
                        underline_text(f, at, *width, "title row", "title", "item"),
                    )
                }
                _ => info.config(
                    "focus line",
                    format!(
                        "none: the theme states no line, its {at}.stroke.width not positive, or its {at}.offset not finite (native-theme-gpui/widgets/underline.rs, Underline::of)"
                    ),
                ),
            }
        }
        Some((_, homes)) => info.config(
            "focus look",
            format!(
                "the title row's own ring, {} and, where stated, {}, round the row (native-theme-gpui/widgets/expander.rs, Expander)",
                homes.stroke, homes.inner_stroke
            ),
        ),
        None => info.config(
            "focus look",
            "none: the theme states expander.header's focus with no indicator, so the title row has none (native-theme-gpui/widgets/mod.rs, part_focus)",
        ),
    }
}

/// Each side of a segment's padding as `widgets::SegmentedControl` draws it: a side
/// `segmented_control.segment(NONE)` states by its value, an unstated left
/// or right by `SEGMENT_PADDING`, upstream's own, at `t`'s font size, and
/// an unstated top or bottom by none, upstream's too.
pub(crate) fn segment_padding(padding: [Option<f32>; 4], t: &Theme) -> String {
    let [top, right, bottom, left] = padding;
    let unstated = super::rems_text(SEGMENT_PADDING, t);
    let side = |name: &str, stated: Option<f32>, across: bool| match (stated, across) {
        (Some(v), _) => format!("{name} {}px", px_text(v)),
        (None, true) => format!("{name} {unstated}, unstated"),
        (None, false) => format!("{name} none, unstated"),
    };
    format!(
        "segmented_control.segment(NONE).padding per side: {}; {}; {}; {}. An unstated left or right side takes {unstated} and an unstated top or bottom none, upstream's own for a segment at the default Size (tab/tab.rs, TabVariant::inner_paddings)",
        side("top", top, false),
        side("right", right, true),
        side("bottom", bottom, false),
        side("left", left, true),
    )
}

/// Each side of the track's padding round the segments as `widgets::SegmentedControl`
/// draws it: a side `segmented_control.track(NONE)` states by its value, an
/// unstated left or right by upstream's `demo::SEGMENTED_TRACK_PADDING` at
/// `t`'s font size, an unstated top or bottom by none.
pub(crate) fn track_padding(padding: [Option<f32>; 4], t: &Theme) -> String {
    let [top, right, bottom, left] = padding;
    let side = |name: &str, stated: Option<f32>, across: bool| match (stated, across) {
        (Some(v), _) => format!("{name} {}px", px_text(v)),
        (None, true) => format!(
            "{name} {}, unstated: upstream's segmented TabBar's (tab/tab_bar.rs, TabBar::render)",
            super::rems_text(crate::demo::SEGMENTED_TRACK_PADDING, t)
        ),
        (None, false) => format!("{name} none, unstated"),
    };
    format!(
        "segmented_control.track(NONE).padding per side, inside the border: {}; {}; {}; {}",
        side("top", top, false),
        side("right", right, true),
        side("bottom", bottom, false),
        side("left", left, true),
    )
}

/// The segments' corners as `widgets::SegmentedControl` draws them
/// (`SegmentedLook::segment_corners`): every corner of every segment by
/// `segmented_control.segment(NONE).corners` where stated; else an end
/// segment's outer corners concentric with the track and the rest square,
/// the value named as not drawn where the theme states it in a form gpui
/// cannot draw as one radius (0.8.0 spec §10, rule 4).
pub(crate) fn segment_corners(s: &SegmentedLook) -> String {
    const FALLBACK: &str = "an end segment's outer corners concentric with the track (its radius less the border and the track's padding), the others square";
    match s.segment_radius {
        Some(r) => format!(
            "segmented_control.segment(NONE).corners, every corner of every segment: {}px",
            px_text(r.max(0.0))
        ),
        None if s.segment_corners_unmapped => format!(
            "not mapped: the theme states segmented_control.segment(NONE).corners in a form gpui cannot draw as one radius (radii that differ corner by corner, or concentric), so they are not drawn: {FALLBACK}"
        ),
        None => format!("not stated: {FALLBACK}"),
    }
}

/// The size, font, border and separator lines of the theme-drawn segmented
/// control `s`, in that order, its labels lettered over `typography`, on
/// `t`: each the stated value where `s` gives one, else upstream's own,
/// named.
pub(crate) fn segmented_lines(
    s: &SegmentedLook,
    typography: &native_theme::Typography,
    t: &Theme,
) -> [String; 4] {
    let size = match s.segment_height {
        Some(height) => format!(
            "each segment at least segmented_control.segment(NONE).min_size[1], {}px, tall",
            px_text(height)
        ),
        None => format!(
            "each segment at least {} tall, upstream's own for a segmented tab at the default Size: the theme states no segmented_control.segment(NONE).min_size[1] (tab/tab.rs, TabVariant::height)",
            super::rems_text(crate::demo::SEGMENT_HEIGHT, t)
        ),
    };
    let font = match native_theme_gpui::label_font_unmapped(
        &s.font,
        "segmented_control.label(NONE)",
    ) {
        None => format!(
            "segmented_control.label(NONE): {}",
            super::drawn_font(
                &s.font,
                &super::typography::line_box_text(typography, &s.font)
            )
        ),
        Some(unstated) => format!(
            "upstream's text_sm, {}: the theme states no value gpui can take at {} (tab/tab.rs, RenderOnce for Tab; 0.8.0 spec §10, rule 0)",
            super::rems_text(crate::demo::SEGMENT_LABEL_SIZE, t),
            unstated.home()
        ),
    };
    let radius = match s.radius {
        Some(radius) => format!(
            "segmented_control.track(NONE).corners, {}px",
            px_text(radius.max(0.0))
        ),
        None => format!(
            "upstream's radius_lg, {}px, as the theme states no segmented_control.track(NONE).corners (tab/tab.rs, TabVariant::tab_bar_radius)",
            px_text(t.radius_lg.as_f32())
        ),
    };
    let border = match s.frame_width() {
        Some(width) if width > 0.0 => format!(
            "segmented_control.track(NONE).stroke: {}px, radius {radius}",
            px_text(width)
        ),
        Some(_) => format!(
            "none: segmented_control.track(NONE).stroke.width is 0; the track is still rounded by {radius}"
        ),
        None => format!(
            "none, as upstream's segmented TabBar draws none: the theme states no segmented_control.track(NONE).stroke gpui can draw (tab/tab_bar.rs, TabBar::render); the track is rounded by {radius}"
        ),
    };
    let separators = match (s.separator, s.separator_line()) {
        (Err(unmapped), _) => format!(
            "none, as upstream's segmented TabBar draws no line between its segments: the theme states no value gpui can take at {} (tab/tab_bar.rs, TabBar::render; 0.8.0 spec §10, rule 4)",
            unmapped.home()
        ),
        (Ok(_), None) => "none, as upstream's segmented TabBar draws no line between its segments: the theme states no segmented_control.separator(NONE).fill (tab/tab_bar.rs, TabBar::render)".to_string(),
        (Ok(_), Some((_, width))) if width > 0.0 => format!(
            "segmented_control.separator_width, {}px, in segmented_control.separator(NONE).fill between segments",
            px_text(width)
        ),
        (Ok(_), Some(_)) => "none: segmented_control.separator_width is 0".to_string(),
    };
    [size, font, border, separators]
}

/// The segmented control over `labels`, the one at `selected` shown: drawn
/// by the connector's `widgets::SegmentedControl` from `native`'s
/// `segmented_control` where a 0.8.0 theme is installed (`SegmentedLook`),
/// each value it leaves unstated upstream's own, read on `t`; upstream's
/// segmented `TabBar` where none is (`demo::segmented`).
pub fn segmented(
    t: &Theme,
    labels: &[&'static str],
    selected: usize,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let shown = labels.get(selected).copied().unwrap_or("none");
    let info = match native {
        Some(r) => {
            let s = SegmentedLook::of(r);
            let track = stated_claim("track", "segmented_control.track(NONE).fill", fill_of(&r.segmented_control.track(WidgetState::NONE), "segmented_control.track(NONE).fill"), "showcase");
            let label = stated_claim("label", "segmented_control.label(NONE).color", text_color_of(&r.segmented_control.label(WidgetState::NONE)), "showcase")
                .unwrap_or_else(|| claim("label", "tab_foreground", t.tab_foreground, "showcase"));
            let selected_fill = stated_claim("selected segment", "segmented_control.segment(SELECTED).fill", fill_of(&r.segmented_control.segment(WidgetState::SELECTED), "segmented_control.segment(SELECTED).fill"), "showcase");
            let selected_label = stated_claim("selected label", "segmented_control.label(SELECTED).color", text_color_of(&r.segmented_control.label(WidgetState::SELECTED)), "showcase")
                .unwrap_or_else(|| claim("selected label", "tab_active_foreground", t.tab_active_foreground, "showcase"));
            let hovered_label = stated_claim("hovered label", "segmented_control.label(HOVER).color", state_text_color_of(&r.segmented_control.label(WidgetState::HOVER)), "showcase")
                .unwrap_or_else(|| claim("hovered label", "tab_active_foreground", t.tab_active_foreground, "showcase"));
            // The line left of every segment but the first, where one is drawn.
            let lines = (labels.len() > 1).then_some(s.separator_width.max(0.0));
            let separators = edge_claim("separators", "segmented_control.separator(NONE).fill", fill_of(&r.segmented_control.separator(WidgetState::NONE), "segmented_control.separator(NONE).fill"), lines, "showcase");
            let info = WidgetInfo::new("SegmentedControl")
                .variant("the connector's own")
                .color(label)
                .color(selected_label)
                .color(hovered_label)
                .colors(edge_claim("border", "segmented_control.track(NONE).stroke.color", stroke_color_of(&r.segmented_control.track(WidgetState::NONE)), s.frame_width(), "showcase"))
                .colors(separators);
            let hover = stated_claim("hovered segment", "segmented_control.segment(HOVER).fill", state_fill_of(&r.segmented_control.segment(WidgetState::HOVER), "segmented_control.segment(HOVER).fill"), "showcase");
            let info = match hover.read {
                Ok(Some(hover)) => info.color(hover),
                Err(unmapped) => info.fill_unmapped(hover.role, unmapped),
                Ok(None) => info.not_themeable("hover", "none: no rule states segmented_control.segment(HOVER).fill"),
            };
            let info = match selected_fill.read {
                Ok(Some(selected)) => info.color(selected),
                Err(unmapped) => info.fill_unmapped(selected_fill.role, unmapped),
                Ok(None) => info.not_themeable("selected segment", "none: the theme states no segmented_control.segment(SELECTED).fill"),
            };
            let info = match track.read {
                Ok(Some(track)) => info.color(track),
                Err(unmapped) => info.fill_unmapped(track.role, unmapped),
                Ok(None) => info.not_themeable("track", "none: the theme states no segmented_control.track(NONE).fill, and a track is drawn only where one is stated"),
            };
            let [size, font, border, separators] = segmented_lines(&s, &r.typography, t);
            let gap = match s.gap {
                Some(gap) if gap < 0.0 => format!(
                    "segmented_control.segment_gap, {}px: neighbours overlap, their lines share a column; a hovered, pressed, focused or selected segment is painted last, so its line lies on top, and a click in the shared column chooses the later segment",
                    px_text(gap)
                ),
                Some(gap) => format!(
                    "segmented_control.segment_gap, {}px between neighbours",
                    px_text(gap)
                ),
                None => "none: the theme states no segmented_control.segment_gap, so neighbours adjoin".to_string(),
            };
            info.config("why its own", "upstream's segmented TabBar fills its selected segment with the window's background through a sliding indicator and its hovered one inside render, and labels its segments from the tab tokens (tab/tab_bar.rs, TabBar::render_indicator; tab/tab.rs, TabVariant::hovered), so segmented_control.segment's fills, lines, corners and motion per state and position, and the labels' colours, would have no receiver there")
                .config("segment look", "segmented_control.segment at each segment's state and position (first, middle, last, single): fill, line (none in a track the theme outlines), corners, shadow and motion, as the PartFrame draws them")
                .config("gap", gap)
                .config("segment margin", drawn_off("segmented_control.segment(SELECTED).margin", &r.segmented_control.segment(WidgetState::SELECTED).margin))
                .config("keyboard", match r.button.interaction {
                    Some(native_theme::ButtonInteraction::QAbstractButton) => "every enabled segment is a Tab stop of its own, in order; Space chooses the focused one as it is let go and Enter does not (button.interaction QAbstractButton); the arrow keys move nothing; a disabled segment is no Tab stop",
                    Some(native_theme::ButtonInteraction::GtkButton) => "one Tab stop, the chosen segment; Left, Right, Home and End move the focus past a disabled segment, Enter and Space choose the focused one at the key's press (button.interaction GtkButton, gnome-rows.md GN-89.26; gpui-base/toggle_group.rs, ToggleGroup)",
                    Some(native_theme::ButtonInteraction::WinUiButton) => "one Tab stop, the chosen segment; Left, Right, Home and End move the focus past a disabled segment, Enter and Space hold the focused one down and choose it as they are let go, another key between the two lifting it (button.interaction WinUiButton; gpui-base/toggle_group.rs, ToggleGroup)",
                    _ if r.button.takes_tab == Some(false) => "no Tab stop (button.takes_tab false)",
                    _ => "one Tab stop, the chosen segment; Left, Right, Home and End move the focus past a disabled segment, Enter and Space choose the focused one (gpui-base/toggle_group.rs, ToggleGroup)",
                })
                .config("focus", "the focused segment is drawn at segmented_control.segment(FOCUS_VISIBLE) after a key moved the focus; the connector's ring round it only where that state states a ring")
                .config("direction", "right to left under a right-to-left theme: the first segment stands right-most")
                .config("size", size)
                .config("padding", segment_padding(s.padding, t))
                .config("track padding", track_padding(s.track_padding, t))
                .config("segment corners", segment_corners(&s))
                .config("font", font)
                .config("border", border)
                .config("separators", separators)
        }
        None => WidgetInfo::new("TabBar")
            .variant("Segmented")
            .color(claim(
                "track",
                "tab_bar_segmented",
                t.tab_bar_segmented,
                "gpui-component/tab/tab_bar.rs:686",
            ))
            .color(claim(
                "selected segment",
                "background",
                t.background,
                "gpui-component/tab/tab_bar.rs:546",
            ))
            .color(claim(
                "label",
                "tab_foreground",
                t.tab_foreground,
                "gpui-component/tab/tab.rs:219",
            ))
            .color(claim(
                "selected label",
                "tab_active_foreground",
                t.tab_active_foreground,
                "gpui-component/tab/tab.rs:318",
            ))
            .not_themeable("font", "text_sm, the Tab's own: no native theme is installed (tab/tab.rs, RenderOnce for Tab)"),
    };
    info.instance("segments", labels.join(", "))
        .instance("selected", shown)
        .instance("click", "selects the segment; the showcase keeps the state")
}

/// The `Collapsible`, `open` or not.
pub fn collapsible(t: &Theme, open: bool) -> WidgetInfo {
    WidgetInfo::new("Collapsible")
        .variant(if open { "open" } else { "closed" })
        .not_themeable("fill and edge", "none: a Collapsible only shows or hides its content and paints nothing of its own (gpui-component/collapsible.rs, Collapsible). The toggle is this demo's ghost Button and the content a Label, which report themselves")
        .not_themeable(
            "content padding",
            format!(
                "{} round the content, COLLAPSIBLE_CONTENT_PADDING, the showcase's own choice rather than a platform's, as the theme states none for it (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::COLLAPSIBLE_CONTENT_PADDING, t)
            ),
        )
        .instance("animation", "none: a Collapsible springs its reveal on the theme's spring_control only when it is given a motion_id (gpui-component/collapsible.rs, Collapsible::render), and this one is not, so its content appears and disappears at once")
}

/// The Collapsible's toggle: an upstream Ghost `Button` reading `label`,
/// with `icon`, of the chosen icon theme: a chevron pointing down while the
/// Collapsible is `open`.
pub fn collapsible_toggle(t: &Theme, open: bool, label: &str, icon: &SampleIcon) -> WidgetInfo {
    let (variant, content) = if icon.shown() {
        ("Ghost, icon", GhostContent::TextAndIcon)
    } else {
        ("Ghost", GhostContent::Text)
    };
    WidgetInfo::new("Button")
        .variant(variant)
        .colors(ghost_colours(t, content))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable(
            "fill",
            "none: a Ghost Button is transparent until hovered (button/button.rs, ButtonVariant::hovered)",
        )
        .instance("variant", "gpui-component's own .ghost(), not native_theme_gpui::toolkit::variants::ghost_button: it hovers with the item-highlight pair (button/button.rs, ButtonVariant::hovered Ghost arm)")
        .instance("label", label.to_string())
        .instance(
            "icon",
            icon.note(if open {
                "the Button shows its label alone while the content shows"
            } else {
                "the Button shows its label alone while the content is hidden"
            }),
        )
}

/// The `Carousel`, drawn while gpui's `reduce_motion` is as given.
pub fn carousel(t: &Theme, reduce_motion: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Carousel");
    // Carousel::render hands its focus overlay, which has a 1px border
    // (carousel/carousel.rs:206), to focus_ring_style (:209), whose
    // focus_style (gpui-component/styled.rs:317, :395-455) tints the border
    // and draws the ring outside it at FOCUS_RING_OPACITY, 0.5, where the
    // theme turns the ring on (:15, :413-420). Where it is off, a bordered
    // element only has its border tinted (:426-428), and the 1px ring line a
    // borderless one gets instead (:430-454) does not apply to this overlay.
    let info = if t.focus_ring {
        info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/styled.rs:415",
        ))
        .color(claim(
            "focus ring, ring at 50%",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:417",
        ))
    } else {
        info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/styled.rs:427",
        ))
    };
    info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .config("focus_ring", format!("{}", t.focus_ring))
        .not_themeable("slide fill", "none: a Carousel paints no slide background. The one theme colour it draws is the focus ring, on an overlay the size of the frame while focus is visible (carousel/carousel.rs, Carousel)")
        .not_themeable("snap motion", "Theme::motion's spring_move (carousel/carousel.rs, spring_move), which the connector leaves at its default: a theme states no carousel and no spring for every part")
        .not_themeable("reduced motion", "gpui's App::reduce_motion, which native_theme_gpui::apply switches on where the installed theme's motion is reduced (the showcase installs every theme through it) -- the spring jumps straight to its target (gpui-base/motion.rs, spring)")
        .not_themeable("slide controls", "outline Buttons the widget builds itself, disabled at the ends (carousel/carousel.rs, carousel_control)")
        .instance("animation", if reduce_motion {
            "none: reduced motion is on, so a change of slide jumps straight to it (gpui-base/motion.rs, spring)"
        } else {
            "a change of slide springs the track to it on spring_move (carousel/carousel.rs, CarouselContent)"
        })
        .not_themeable("own icons", super::own_icons("ChevronLeft and ChevronRight on its Previous and Next Buttons (carousel/carousel.rs, carousel_control)"))
        .not_themeable("side room", format!("{} on either side, CAROUSEL_SIDE_ROOM, the showcase's own choice rather than a platform's: the theme states no distance for it, and the Previous and Next Buttons stand outside the frame, mr_4 and ml_4 past its edges (carousel/carousel.rs, carousel_control), so the page keeps their room free", super::rems_text(crate::pages::CAROUSEL_SIDE_ROOM, t)))
        .instance("controls", "the Previous and Next Buttons place themselves outside the frame, positioned against the Carousel (carousel/carousel.rs, carousel_control), so a wrapper around one would become what it is positioned against: they report through the Carousel. The slides and the page buttons report themselves")
}

/// Slide `index` of the Carousel, titled `title` over `caption`: the
/// showcase's own content in a `CarouselItem`.
pub fn carousel_slide(t: &Theme, index: usize, title: &str, caption: &str) -> WidgetInfo {
    WidgetInfo::new("CarouselItem")
        .variant(format!("slide {}", index.saturating_add(1)))
        .color(claim("slide bg", "muted", t.muted, "showcase"))
        .color(claim(
            "title",
            "foreground",
            t.foreground,
            "gpui-component/label.rs:265",
        ))
        .color(claim(
            "caption",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("item", "a CarouselItem paints nothing of its own and only pads its slide from the one before (carousel/carousel.rs, CarouselItem): the fill, the rounding and the text colours are the showcase's")
        .not_themeable(
            "slide padding",
            format!(
                "{} round the slide's content, CAROUSEL_SLIDE_PADDING, and {} between its title and its caption, CAROUSEL_SLIDE_GAP: the showcase's own choices rather than a platform's, as the theme states no slide (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::CAROUSEL_SLIDE_PADDING, t),
                super::rems_text(crate::demo::CAROUSEL_SLIDE_GAP, t)
            ),
        )
        .instance("title", title.to_string())
        .instance("caption", caption.to_string())
}

/// The page button for slide `index` of the Carousel, `selected` while
/// that slide is shown: a compact XSmall Default `Button` the
/// `CarouselPaginationItem` builds.
pub fn carousel_page(t: &Theme, index: usize, selected: bool) -> WidgetInfo {
    let info = WidgetInfo::new("CarouselPaginationItem");
    // A selected Button takes its selected style and no hover or press
    // style (button/button.rs:804, :842, :925-930).
    let info = if selected {
        info.variant("selected")
            .color(claim(
                "bg",
                "button_active",
                t.button_active,
                "gpui-component/button/button.rs:1439",
            ))
            .color(claim(
                "text",
                "button_foreground",
                t.button_foreground,
                "gpui-component/button/button.rs:1145",
            ))
            .color(claim(
                "border",
                "input",
                t.input,
                "gpui-component/button/button.rs:1197",
            ))
            .not_themeable(
                "hover",
                "none while selected: a selected Button takes no hover or press style (button/button.rs, RenderOnce for Button)",
            )
    } else {
        info.color(claim(
            "bg",
            "button",
            t.button,
            "gpui-component/button/button.rs:1131",
        ))
        .color(claim(
            "text",
            "button_foreground",
            t.button_foreground,
            "gpui-component/button/button.rs:1145",
        ))
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/button/button.rs:1197",
        ))
        .color(claim(
            "hover",
            "button_hover",
            t.button_hover,
            "gpui-component/button/button.rs:1275",
        ))
        .color(claim(
            "active",
            "button_active",
            t.button_active,
            "gpui-component/button/button.rs:1360",
        ))
    };
    info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("size", "a compact Button at Size::XSmall, CarouselPaginationItem's default: h_5, at least w_5, px_1 -- rems, so the platform's font (carousel/carousel.rs, CarouselPaginationItem::new; button/button.rs, RenderOnce for Button)")
        .instance(
            "slide",
            format!("{}: a click shows that slide", index.saturating_add(1)),
        )
}

/// A `Stepper` of `kind` with `count` steps, step `step` the current one
/// (0-based). A horizontal one shows `icons`, one per step as `(label,
/// icon)`, of the chosen icon theme, which take
/// `native_theme_gpui::geometry::icon_size_small` where a 0.8.0 theme is installed and
/// states `icons.sizes.small`, whose line is recorded where
/// `demo::stepper` applies it; a step whose icon that theme lacks shows its
/// number.
pub fn stepper(
    t: &Theme,
    kind: StepperKind,
    step: usize,
    count: usize,
    icons: &[(&str, SampleIcon)],
) -> WidgetInfo {
    // Steps up to the current one are checked (stepper/trigger.rs:109), so
    // there is always one; a pending one only before the last step. The
    // separator after step i is passed while i is before the current step
    // (stepper/item.rs:124).
    let pending = step.saturating_add(1) < count;
    let passed = step > 0 && count > 1;
    // (on a checked step, on a pending one): the icon or the number the
    // indicator holds takes the indicator's text colour (icon.rs, Icon).
    let shown = icons.iter().filter(|(_, icon)| icon.shown()).count();
    let (checked_mark, pending_mark) = match kind {
        StepperKind::Icons if shown == icons.len() => (
            claim(
                "icon, completed / current",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/stepper/trigger.rs:118",
            ),
            claim(
                "icon, pending",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/stepper/trigger.rs:120",
            ),
        ),
        StepperKind::Icons if shown > 0 => (
            claim(
                "icon or number, completed / current",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/stepper/trigger.rs:118",
            ),
            claim(
                "icon or number, pending",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/stepper/trigger.rs:120",
            ),
        ),
        StepperKind::Icons | StepperKind::Numbers => (
            claim(
                "number, completed / current",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/stepper/trigger.rs:118",
            ),
            claim(
                "number, pending",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/stepper/trigger.rs:120",
            ),
        ),
    };
    let info = WidgetInfo::new("Stepper")
        .variant(kind.name())
        .color(claim(
            "completed / current",
            "primary",
            t.primary,
            "gpui-component/stepper/trigger.rs:118",
        ))
        .color(checked_mark);
    let info = if pending {
        info.color(claim(
            "pending",
            "secondary",
            t.secondary,
            "gpui-component/stepper/trigger.rs:120",
        ))
        .color(pending_mark)
        .color(claim(
            "pending hover",
            "secondary_hover",
            t.secondary_hover,
            "gpui-component/stepper/trigger.rs:157",
        ))
        .color(claim(
            "pending pressed",
            "secondary_active",
            t.secondary_active,
            "gpui-component/stepper/trigger.rs:158",
        ))
        .color(claim(
            "separator",
            "border",
            t.border,
            "gpui-component/stepper/item.rs:284",
        ))
    } else {
        info
    };
    let info = if passed {
        info.color(claim(
            "passed separator",
            "primary",
            t.primary,
            "gpui-component/stepper/item.rs:285",
        ))
    } else {
        info
    };
    let info = info
        .not_themeable("indicator size", "24px for Size::Medium (stepper/item.rs, StepperItem::render icon_size)")
        .not_themeable("separator", "drawn by the item, absolute (stepper/item.rs: StepperItem::render builds it, StepperSeparator::render positions it)")
        .color(stepper_ring(t))
        .not_themeable("focus look", "each step is a Tab stop, marked as a control is: while Theme::focus_ring is on, a band FOCUS_RING_WIDTH, 3px, wide outside the step in ring with its alpha set to 0.5, otherwise a 1px line at its edge in ring, the step having no border to tint (gpui-component/stepper/trigger.rs, StepperTrigger; gpui-component/styled.rs, focus_style). It is drawn only while the last input was the keyboard (gpui-component/styled.rs, is_focus_visible)");
    let info = match kind {
        StepperKind::Icons => info
            .instance("indicator", "each step's icon, which keeps its own size inside the circle; a step given no icon shows its number (stepper/trigger.rs, StepperTrigger)")
            .instance(
                "icons",
                icons
                    .iter()
                    .map(|(label, icon)| format!("{label}: {}", icon.note("the step shows its number")))
                    .collect::<Vec<_>>()
                    .join("; "),
            ),
        StepperKind::Numbers => info.instance("indicator", "no icon is given, so each step shows its number (stepper/trigger.rs, StepperTrigger)"),
    };
    info.instance(
        "steps",
        format!(
            "{count}; step {} is current, so {step} completed and {} pending. A click on a step makes it current, in both Steppers",
            step.saturating_add(1),
            count.saturating_sub(step.saturating_add(1))
        ),
    )
    .instance("items", "Stepper::item takes a StepperItem, which the Stepper numbers and renders itself (stepper/stepper.rs, Stepper::item), so a step cannot be wrapped: the Stepper reports for its steps. Each step's label is a Label that reports itself")
}

/// The `Breadcrumb`, whose items but the last show a page.
pub fn breadcrumb(t: &Theme, pages: &[Page], current: Page) -> WidgetInfo {
    let links = pages
        .iter()
        .map(|page| page.label())
        .collect::<Vec<_>>()
        .join(", ");
    let current = current.label();
    WidgetInfo::new("Breadcrumb")
        .color(claim(
            "items",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/breadcrumb.rs:104",
        ))
        .color(claim(
            "last item",
            "foreground",
            t.foreground,
            "gpui-component/breadcrumb.rs:105",
        ))
        .color(claim(
            "separators",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/breadcrumb.rs:169",
        ))
        .not_themeable("own icons", super::own_icons("the ChevronRight between its items, ChevronLeft in a right-to-left layout (gpui-component/breadcrumb.rs, BreadcrumbSeparator)"))
        .not_themeable("separator icon", "a ChevronRight built inline with no setter to replace it, a ChevronLeft in a right-to-left layout (gpui-component/breadcrumb.rs, BreadcrumbSeparator) -- unlike an Alert's icon, which Alert::icon takes")
        .not_themeable("spacing", "gap_1p5 (gpui-component/breadcrumb.rs, Breadcrumb) -- rems again -- and applied before the caller's refinement. Where a theme states a breadcrumb, widgets::Breadcrumb draws it (native-theme-gpui/widgets/breadcrumb.rs, Breadcrumb)")
        .instance("items", format!("{links} and {current}: a click on one of the first {} shows that page, and {current}, the last, is this page. Breadcrumb::child takes a BreadcrumbItem that the Breadcrumb renders itself (gpui-component/breadcrumb.rs, Breadcrumb::child), so an item cannot be wrapped: the Breadcrumb reports for its items", pages.len()))
}

/// The connector's `widgets::Breadcrumb` under `r`, through `pages` to
/// `current`; `None` where the theme leaves the breadcrumb without a value
/// it needs, so that gpui-component's stands in.
#[cfg(feature = "widgets")]
pub fn native_breadcrumb(r: &NtTheme, pages: &[Page], current: Page) -> Option<WidgetInfo> {
    let label = r.breadcrumb.item_label(WidgetState::NONE);
    let room = r.breadcrumb.arrow_room?;
    if !super::part_drawn(
        &r.breadcrumb.container(WidgetState::NONE),
        "breadcrumb.container",
        &label,
        "breadcrumb.item_label",
    ) {
        return None;
    }
    let links = pages
        .iter()
        .map(|page| page.label())
        .collect::<Vec<_>>()
        .join(", ");
    let current = current.label();
    Some(
        WidgetInfo::new("Breadcrumb")
            .variant("native_theme_gpui::widgets::Breadcrumb")
            .colors(stated_claim(
                "bar",
                "breadcrumb.container(NONE).fill",
                fill_of(
                    &r.breadcrumb.container(WidgetState::NONE),
                    "breadcrumb.container(NONE).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "bar's edge",
                "breadcrumb.container(NONE).stroke.color",
                stroke_color_of(&r.breadcrumb.container(WidgetState::NONE)),
                stroke_width_of(&r.breadcrumb.container(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "items and arrows",
                "breadcrumb.item_label(NONE).color",
                text_color_of(&r.breadcrumb.item_label(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "item's fill on hover",
                "breadcrumb.item(HOVER).fill",
                state_fill_of(
                    &r.breadcrumb.item(WidgetState::HOVER),
                    "breadcrumb.item(HOVER).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "last item",
                "breadcrumb.item_label(SELECTED).color",
                state_text_color_of(&r.breadcrumb.item_label(WidgetState::SELECTED)),
                "showcase",
            ))
            .config("drawn by", "native_theme_gpui::widgets::Breadcrumb: breadcrumb.container in a part frame that answers the pointer as a whole, each item a link on gpui-base's Link in breadcrumb.item, marks.arrow between two, its size and stroke combo_box.chevron's (native-theme-gpui/widgets/breadcrumb.rs, Breadcrumb)")
            .config("font", format!("breadcrumb.item_label(NONE): {}", super::drawn_font(&label, &super::typography::line_box_text(&r.typography, &label))))
            .config("arrow room", format!("breadcrumb.arrow_room, {}px, between two items", px_text(room)))
            .instance("items", format!("{links} and {current}: a click on one of the first {}, or Enter on it, shows that page, and {current}, the last, is this page and no Tab stop. The Breadcrumb draws its items itself, so it reports for them", pages.len())),
    )
}

/// The horizontal `Form` of the Layout page, its labels `label_width` wide,
/// whose Fields' Inputs report themselves.
pub fn form(t: &Theme, label_width: Pixels) -> WidgetInfo {
    WidgetInfo::new("Form")
        .variant("horizontal")
        // The label's box sets a size and a weight but no colour
        // (form/field.rs:319-324), so the label takes the colour the
        // showcase sets on its window.
        .color(claim(
            "label, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .color(claim(
            "description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/form/field.rs:375",
        ))
        .color(claim(
            "required marker",
            "danger",
            t.danger,
            "gpui-component/form/field.rs:340",
        ))
        .color(claim(
            "error icon",
            "danger",
            t.danger,
            "gpui-component/form/field.rs:366",
        ))
        .color(claim(
            "error text",
            "danger",
            t.danger,
            "gpui-component/form/field.rs:366",
        ))
        .not_themeable("error", "under the field in place of its description: CircleX at Icon's xsmall size, then the message, in text_xs, gap_1 apart, the row's text colour danger (form/field.rs, Field::error and Field::render)")
        .not_themeable("own icons", super::own_icons("CircleX before a field's error (form/field.rs, Field)"))
        .not_themeable("fields", "the Field wrapper takes no geometry -- the model has no form theme. Each field's Input is refined by geometry::input and reports itself")
        .not_themeable("label style", "text_sm and font_medium on a box that sets no colour (form/field.rs, Field)")
        .instance("layout", "horizontal: Form::horizontal puts each label beside its field, and the description under the field (form/field.rs, Field)")
        .instance(
            "label width",
            format!(
                "{}px, the showcase's own through Form::label_width; upstream's default is 140px (form/field.rs, FieldProps)",
                px_text(label_width.as_f32())
            ),
        )
        .instance("error", crate::demo::FORM_ERROR)
        .instance("fields", "Name, required; Email, with a description; and Username, with an error. Form::child takes a Field (form/form.rs, Form::child), which the Form lays out itself, so a field cannot be wrapped: the Form reports for its fields")
}

/// The scrollable area, a column of Labels in a container gpui-component's
/// `overflow_y_scrollbar` scrolls. `styled` is whether a native theme is
/// installed, whose scrollbar the connector writes onto gpui-base; its
/// gutter's geometry line is recorded where `demo::scroll_area` applies the
/// builder.
pub fn scroll_area(t: &Theme, styled: bool, items: usize, native: Option<&NtTheme>) -> WidgetInfo {
    #[cfg(not(feature = "widgets"))]
    let native = native.filter(|_| false);
    if let Some(r) = native {
        return themed_scroll_area(t, r, items);
    }
    let info = WidgetInfo::new("Scrollbar")
        .color(claim(
            "track",
            "scrollbar",
            t.scrollbar,
            "gpui-component/theme/mod.rs:479",
        ))
        .color(claim(
            "thumb",
            "scrollbar_thumb",
            t.scrollbar_thumb,
            "gpui-component/theme/mod.rs:484",
        ))
        .color(claim(
            "thumb hover",
            "scrollbar_thumb_hover",
            t.scrollbar_thumb_hover,
            "gpui-component/theme/mod.rs:495",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .config(
            "show mode",
            format!("scrollbar_mode: {:?}", t.scrollbar_mode),
        );
    let info = if styled {
        info.config("track and thumb", "scrollbar.track(NONE; orientation=Vertical).min_size[0] wide, the thumb scrollbar.thumb(NONE; orientation=Vertical).min_size[0] wide and at least scrollbar.min_thumb_length long, in scrollbar.track(NONE).fill, scrollbar.thumb(UNFOCUSED_VIEW).fill at rest and scrollbar.thumb(HOVER).fill -- the colours ThemeColor holds as scrollbar, scrollbar_thumb and scrollbar_thumb_hover -- written onto gpui-base by the connector after every rebuild (native-theme-gpui/mapping.rs, scrollbar_geometry; native-theme-gpui/toolkit/base_layer.rs, scrollbar_styles)")
    } else {
        info
    };
    info.instance(
        "content",
        format!(
            "{items} Labels, each of which reports itself; the strip beside them is the scrollbar's"
        ),
    )
    .instance(
        "placement",
        "Scrollbar::placement offers BottomLeft, TopRight and TopLeft beside the default BottomRight, with the same themed track and thumb (gpui-base/scrollbar.rs, ScrollbarPlacement; re-exported at gpui-component/scroll/mod.rs, ScrollbarPlacement); Scrollable, which overflow_x_scrollbar, overflow_y_scrollbar and overflow_scrollbar build, has no placement setter",
    )
    .not_themeable(
        "content spacing",
        format!(
            "{} between the Labels, SCROLL_SAMPLE_GAP, and {} round them, SCROLL_SAMPLE_PADDING: the showcase's own choices rather than a platform's, as the theme states no such column (unstated-sizes spec §3.1)",
            super::rems_text(crate::demo::SCROLL_SAMPLE_GAP, t),
            super::rems_text(crate::demo::SCROLL_SAMPLE_PADDING, t)
        ),
    )
}

/// The scrollable area under the installed 0.8.0 theme `r`, drawn by the
/// connector's `widgets::scroll_area`; `t` is gpui-component's theme.
fn themed_scroll_area(t: &Theme, r: &NtTheme, items: usize) -> WidgetInfo {
    let room = if r.scrollbar.overlay_mode {
        "scrollbar.overlay_mode is true: the bar lies over the content, at its right edge (the left right to left)".to_string()
    } else {
        "scrollbar.overlay_mode is false: the bar stands in a strip beside the content, the groove's width, while the content is taller than the area; the content is laid out narrower by it, which is the bar's room (as Qt lays out a scroll area; not measured)".to_string()
    };
    use native_theme::ScrollbarReveal;
    let shows = match r.scrollbar.reveal.filter(|_| r.scrollbar.overlay_mode) {
        _ if !r.scrollbar.overlay_mode => "always: scrollbar.overlay_mode is false",
        Some(ScrollbarReveal::Scroll) => {
            "scrollbar.reveal Scroll: as the view scrolls, for timings.scrollbar_auto_hide_ms (native-theme-gpui/widgets/scroll_bar/reveal.rs, Reveal)"
        }
        Some(ScrollbarReveal::ScrollOrBar) => {
            "scrollbar.reveal ScrollOrBar: as the view scrolls and as the pointer moves over the bar's own strip, for timings.scrollbar_auto_hide_ms (native-theme-gpui/widgets/scroll_bar/reveal.rs, Reveal)"
        }
        Some(ScrollbarReveal::ScrollOrPointer) => {
            "scrollbar.reveal ScrollOrPointer: as the view scrolls and as the pointer moves in it, for timings.scrollbar_auto_hide_ms (native-theme-gpui/widgets/scroll_bar/reveal.rs, Reveal)"
        }
        _ => "as the view scrolls, for gpui-base's own wait: the theme states no scrollbar.reveal",
    };
    let way = |stated: Option<native_theme::Transition>| {
        stated.map_or_else(|| "at once".to_owned(), |t| format!("{} ms", t.duration_ms))
    };
    let bar = &r.scrollbar;
    let states_way =
        bar.reveal.is_some() || bar.reveal_transition.is_some() || bar.hide_transition.is_some();
    let goes = if !bar.overlay_mode {
        "neither: the bar does not hide".to_owned()
    } else if states_way {
        format!(
            "over scrollbar.reveal_transition, {}, and scrollbar.hide_transition, {}; shown while it goes it turns round where it stands (native-theme-gpui/widgets/scroll_bar/reveal.rs, comes_and_goes)",
            way(bar.reveal_transition),
            way(bar.hide_transition)
        )
    } else {
        "over gpui-base's own motion: the theme states none".to_owned()
    };
    WidgetInfo::new("ScrollBar")
        .config("shows", shows)
        .config("comes and goes", goes)
        .instance(
            "drawn by",
            "native_theme_gpui::widgets::scroll_area: a div tracking the showcase's handle, in widgets::ScrollBars, in gpui-base's ScrollBounce (native-theme-gpui/widgets/scroll_bar.rs, scroll_area)",
        )
        .colors(stated_claim(
            "track",
            "scrollbar.track(NONE).fill",
            fill_of(
                &r.scrollbar.track(WidgetState::NONE),
                "scrollbar.track(NONE).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "handle",
            "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            fill_of(
                &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW),
                "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "handle, the pointer on the bar",
            "scrollbar.thumb(UNFOCUSED_VIEW|HOVER_WITHIN).fill",
            fill_of(
                &r.scrollbar
                    .thumb(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER_WITHIN),
                "scrollbar.thumb(UNFOCUSED_VIEW|HOVER_WITHIN).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "handle under the pointer",
            "scrollbar.thumb(UNFOCUSED_VIEW|HOVER).fill",
            fill_of(
                &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                "scrollbar.thumb(UNFOCUSED_VIEW|HOVER).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "handle held",
            "scrollbar.thumb(UNFOCUSED_VIEW|PRESSED).fill",
            fill_of(
                &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW | WidgetState::PRESSED),
                "scrollbar.thumb(UNFOCUSED_VIEW|PRESSED).fill",
            ),
            "showcase",
        ))
        .config(
            "track and handle",
            "the track scrollbar.track(NONE; orientation=Vertical), its line on the side the theme states, scrollbar.track(NONE; orientation=Vertical).min_size[0] wide, from scrollbar.track(NONE; orientation=Vertical).margin inside the view's top to as far inside its bottom, to both ends where the theme states none there; the handle within it, scrollbar.thumb(NONE; orientation=Vertical).min_size[0] wide, scrollbar.thumb(NONE; orientation=Vertical).margin from the view's edge, centred where the theme states none there, in the track's length less scrollbar.track(NONE; orientation=Vertical).padding at its top and its bottom, that length times the view over the content and at least scrollbar.min_thumb_length long, scrollbar.thumb(NONE; orientation=Vertical).margin at its own top and bottom counted in and not drawn, with no inset off its ends where the theme states its corners, else rounded by layout.corner_radius and drawn as far from the track's ends as from its sides, gpui-base's own; its corners and pen as scrollbar.thumb states them, gpui-component's own scrollbar_thumb where the theme fills none at rest, its colours mixed over its transition; where the bar floats (scrollbar.overlay_mode) the track is scrollbar.track at what the pointer does, its fill mixed over its transition; the widths and the handle's distance from the edge are asked for the same states, and gone to over the part's transition (native-theme-gpui/widgets/scroll_bar.rs, ScrollBar)",
        )
        .config("room", room)
        .config(
            "focus",
            "the area is not a focus stop, so its view has no focus: the handle is asked UNFOCUSED_VIEW (native-theme-gpui/widgets/scroll_bar.rs, ScrollBar::focused)",
        )
        .instance(
            "press on the track",
            "moves the handle's middle to the press, then holds it: a move drags it and it is drawn held until the release, as Qt's bar does (kde-more.md K345: the handle jumps under the pointer)",
        )
        .config(
            "wheel",
            match r.layout.scroll_chaining {
                Some(false) => "layout.scroll_chaining is false: the wheel stops at the area's end; the page does not move (native-theme-gpui/widgets/wheel.rs, WheelChain)",
                Some(true) => "layout.scroll_chaining is true: at the area's end the wheel goes on to the page, by gpui-base's chain (gpui-base/scroll_bounce.rs, takes_wheel)",
                None => "layout.scroll_chaining is unstated: at the area's end the wheel goes on to the page, by gpui-base's chain (gpui-base/scroll_bounce.rs, takes_wheel)",
            },
        )
        .config(
            "bounce",
            match r.layout.overscroll {
                Some(true) => "layout.overscroll is true: the area bounces at its ends (gpui-base/scroll_bounce.rs, ScrollBounce::enabled)",
                Some(false) => "layout.overscroll is false: the area does not bounce (gpui-base/scroll_bounce.rs, ScrollBounce::enabled)",
                None => "layout.overscroll is unstated: the area bounces where gpui-base's ScrollBounce does by default, on macOS, iOS and Android (gpui-base/scroll_bounce.rs, ScrollBounce::enabled_by_default)",
            },
        )
        .instance(
            "content",
            format!("{items} Labels, each of which reports itself"),
        )
        .not_themeable(
            "content spacing",
            format!(
                "{} between the Labels, SCROLL_SAMPLE_GAP, and {} round them, SCROLL_SAMPLE_PADDING: the showcase's own choices rather than a platform's, as the theme states no such column (unstated-sizes spec §3.1)",
                super::rems_text(crate::demo::SCROLL_SAMPLE_GAP, t),
                super::rems_text(crate::demo::SCROLL_SAMPLE_PADDING, t)
            ),
        )
}

/// The Layout page's `Settings` sample. Its geometry line is recorded where
/// `demo::settings` applies the builder to its groups.
pub fn settings(t: &Theme) -> WidgetInfo {
    super::chrome::settings(t, "two pages")
        .not_themeable("own icons", super::own_icons("Search before its sidebar's search field (setting/settings.rs, Settings) and Close on that field's clear button while it holds text (gpui-component/input/clear_button.rs, clear_button), Undo2 on the reset button a page shows while one of its settings can be reset (setting/page.rs, SettingPage), the checkbox field's Check while it is checked (setting/fields/bool.rs, BoolField; checkbox.rs, checkbox_check_icon), and the dropdown field's caret, ChevronDown, and Check beside the chosen option in its menu (setting/fields/dropdown.rs, DropdownField; select.rs, Caret; menu/popup_menu.rs, PopupMenu)"))
        .color(claim(
            "group title",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/group_box.rs:158",
        ))
        .color(claim(
            "section heading",
            "sidebar_foreground",
            t.sidebar_foreground.opacity(0.7),
            "gpui-component/sidebar/group.rs:98",
        ))
        .color(claim(
            "revealed item tint",
            "selection",
            t.selection,
            "gpui-component/setting/reveal.rs:209",
        ))
        // The search field's clear button is a Text Button (input/clear_button.rs),
        // which paints no fill and letters its icon in foreground at 90%, 100%
        // under the pointer and 70% pressed.
        .color(claim(
            "search clear button's icon, at 90%",
            "foreground",
            t.foreground.opacity(0.9),
            "gpui-component/button/button.rs:1190",
        ))
        .color(claim(
            "search clear button's icon under the pointer",
            "foreground",
            t.foreground,
            "gpui-component/button/button.rs:1336",
        ))
        .color(claim(
            "search clear button's icon pressed, at 70%",
            "foreground",
            t.foreground.opacity(0.7),
            "gpui-component/button/button.rs:1413",
        ))
        .config(
            "revealed item tint radius",
            format!("radius: {}px (setting/reveal.rs, ItemMark)", t.radius.as_f32()),
        )
        .not_themeable("revealed item tint", "0.5 rem beyond the item on every side (setting/reveal.rs, ItemMark); it fades in over Theme::motion's duration_normal (setting/reveal.rs, fade_in) and out over its duration_slow (setting/reveal.rs, fade_out), also under reduced motion, and holds until a key (setting/settings.rs, Settings: capture_key_down, fade_highlight), a press or a scroll (setting/reveal.rs, interaction_listener) in the settings, at most 10 s counted while the window is active (setting/reveal.rs, HIGHLIGHT_MAX_HOLD; setting/settings.rs, hold_highlight)")
        .not_themeable("fill", "none of its own: nothing under setting/ sets a background, so a Settings page shows the window's (gpui-component setting/)")
        .not_themeable("sidebar width", "250px, upstream's default (setting/settings.rs, Settings::sidebar_width), kept between 160px and 360px (setting/settings.rs, sidebar_size_range), the range a drag of its handle stays in and a width set outside it is clamped to (gpui-base/resizable/panel.rs, ResizablePanel). px literals, and native-theme states no settings page")
        .not_themeable("layout", "the label above the field wherever the page is at most 480px wide, and beside it where it is wider (setting/settings.rs, STACKED_LAYOUT_MAX_WIDTH)")
        .instance("pages", "Appearance, open, with the groups Theme and Editor, and Keyboard, with Shortcuts; the sidebar lists the pages, each in a section of its own: Appearance under the heading General, Keyboard under Input")
        .instance("section headings", "a SidebarGroup label row, text_xs at 70% of sidebar_foreground, with no fill, edge or hover of its own; a heading hides while the search leaves none of its pages (gpui-component/setting/settings.rs, Settings::section)")
        .instance("fields", "switch, checkbox, input, number input, dropdown, or an element of the application's own (setting/fields/mod.rs, SettingFieldType). This sample shows the first three and a dropdown, which upstream builds inside each SettingItem, so they report through the Settings. The Theme group also holds a whole-row item of the showcase's own, a 1px strip built with SettingItem::render (setting/item.rs, SettingItem::render), whose right edge is where a row ends: the self-tests measure it against the page's scrollbar")
        .instance("search clear button", "type in the sidebar's search field: while it holds text, an extra-small Text Button with the Close icon stands at its end, out of the Tab order, and a click empties the field, which shows every page again (gpui-component/setting/settings.rs, cleanable; gpui-component/input/clear_button.rs, clear_button)")
        .instance("search", "on, upstream's default: Settings::searchable(false) leaves the search field out of the sidebar, a query the application sets still filters the pages, and focusing the state focuses the page list (gpui-component/setting/settings.rs, Settings::searchable)")
        .instance("revealed item", "Word Wrap, whose id the Reveal Word Wrap button above the frame asks the showcase's own SettingsState to reveal: the Settings select its page, scroll it into view and tint it (setting/settings.rs, SettingsState::reveal_item)")
}

/// `info`, a Button's, for the Layout page's "Reveal Word Wrap" button.
pub fn reveal_word_wrap(info: WidgetInfo) -> WidgetInfo {
    info.instance("click", "asks the Settings below, through the showcase's own SettingsState, to reveal its item Word Wrap (setting/settings.rs, SettingsState::reveal_item)")
}

/// The Layout page's `GridLayout`, gpui-component's `grid_layout` over the
/// showcase's own cards.
pub fn grid_layout(t: &Theme) -> WidgetInfo {
    let info = WidgetInfo::new("GridLayout").color(claim(
        "selected card's ring, 2px",
        "primary",
        t.primary,
        "gpui-component/grid_layout.rs:51",
    ));
    let info = if t.focus_ring {
        info.color(claim(
            "keyboard's card, ring at 50%, 3px",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/grid_layout.rs:58",
        ))
    } else {
        info.color(claim(
            "keyboard's card, ring, 1px",
            "ring",
            t.ring,
            "gpui-component/grid_layout.rs:61",
        ))
    };
    info.color(claim(
        "drop placeholder, primary at 8%",
        "primary",
        t.primary.opacity(0.08),
        "gpui-component/grid_layout.rs:79",
    ))
    .color(claim(
        "drop placeholder's dashed edge, primary at 50%",
        "primary",
        t.primary.opacity(0.5),
        "gpui-component/grid_layout.rs:82",
    ))
    .color(claim(
        "resize grip, at 35%",
        "muted_foreground",
        t.muted_foreground.opacity(0.35),
        "gpui-component/grid_layout.rs:86",
    ))
    .color(claim(
        "resize grip under the pointer, at 90%",
        "muted_foreground",
        t.muted_foreground.opacity(0.9),
        "gpui-component/grid_layout.rs:86",
    ))
    .config(
        "border-radius",
        format!(
            "radius_lg: {}px, the drop placeholder's corners",
            px_text(t.radius_lg.as_f32())
        ),
    )
    .config("focus_ring", format!("{}", t.focus_ring))
    .not_themeable("gap", format!("{}px, spacing_tokens().md: Theme::spacing_tokens returns SpacingTokens::default() with no field behind it, so no theme reaches it (gpui-component/grid_layout.rs:65; gpui-component/theme/mod.rs:650-652; gpui-base/theme_tokens.rs:146-158)", px_text(t.spacing_tokens().md.as_f32())))
    .not_themeable("motion", "cards settle on Theme::motion's duration_normal and easing_move (gpui-component/grid_layout.rs:66): apply writes the duration from the theme's motion_tokens.standard where stated, the application's else, and leaves the curve")
    .not_themeable("dragged card", "shadow_lg, two black layers at 10%, gpui's literal (gpui-component/grid_layout.rs:67, dragging_item)")
    .not_themeable("rings", "both are the card's shadow, so the focus ring replaces the selection ring while the keyboard drives the grid, and a read-only grid shows no selection (gpui-component/grid_layout.rs:28-31, :68-73)")
    .not_themeable("placeholder", "a 1px dashed edge round the cells the dragged card will take (gpui-component/grid_layout.rs:74-84)")
    .not_themeable("resize grip", "a 6px corner mark 3px in from the card's corner, two 2px edges (gpui-component/grid_layout.rs:94-99), in a 16px hit corner (gpui-base/grid_layout/grid_layout.rs:25, RESIZE_HANDLE_SIZE): literals")
    .not_themeable("row height", "2.5 rem unless the caller sets one, a literal (gpui-base/grid_layout/grid_layout.rs, GridLayout::row_height)")
    .instance("cards", format!("{} of the showcase's own cards in 12 columns (GRID_LAYOUT_ITEMS), each framed and rounded as the showcase frames a demonstration (demo_frame)", GRID_LAYOUT_ITEMS.len()))
    .instance("editing", "drag a card to move it and its bottom-right corner to resize it; a click selects one; with the grid focused the arrow keys move it, Shift with them resizes it, Tab moves the selection (gpui-base/grid_layout/grid_layout.rs, GridLayout)")
}

/// One of the Layout page's `Sidebar` samples (showcase-layout S5), `collapsed` to its
/// icon rail or expanded, its header reading `header` and its footer
/// `footer`.
pub fn sidebar(t: &Theme, collapsed: bool, header: &str, footer: &str) -> WidgetInfo {
    let info = WidgetInfo::new("Sidebar")
        .variant(if collapsed { "collapsed" } else { "expanded" })
        .color(claim(
            "bg",
            "sidebar",
            t.sidebar,
            "gpui-component/sidebar/mod.rs:457",
        ))
        .color(claim(
            "text",
            "sidebar_foreground",
            t.sidebar_foreground,
            "gpui-component/sidebar/mod.rs:458",
        ))
        .color(claim(
            "border",
            "sidebar_border",
            t.sidebar_border,
            "gpui-component/sidebar/mod.rs:459",
        ))
        .color(claim(
            "header and footer, hover bg",
            "sidebar_accent",
            t.sidebar_accent,
            "gpui-component/sidebar/header.rs:94",
        ))
        .color(claim(
            "header and footer, hover text",
            "sidebar_accent_foreground",
            t.sidebar_accent_foreground,
            "gpui-component/sidebar/header.rs:95",
        ))
        .config(
            "header and footer, border-radius",
            format!("radius: {}px", t.radius.as_f32()),
        )
        .not_themeable(
            "width",
            "collapsed, its fixed icon rail (sidebar/mod.rs, COLLAPSED_WIDTH); expanded, its default width (sidebar/mod.rs, DEFAULT_WIDTH) where geometry::sidebar sets none. sidebar.container(NONE).min_size[0] is read nowhere",
        )
        .not_themeable(
            "padding",
            "px_3 around the items, p_2 while collapsed -- rems, so the platform's font -- and not settable: upstream drops the caller's padding before it lays the Sidebar out (sidebar/mod.rs, RenderOnce for Sidebar)",
        )
        .instance(
            "items",
            "three SidebarMenuItems, the first active, each with its icon from the chosen icon theme where that theme has one: an item whose icon it lacks shows its label alone expanded and nothing in the rail, and no other icon theme's icon stands in",
        )
        .instance(
            "header",
            if collapsed {
                format!("{header}, a SidebarHeader, its text truncated with an ellipsis to the rail's width: upstream draws the header in the rail too, padded pt_2 and px_2 (sidebar/mod.rs, RenderOnce for Sidebar), and the showcase drops the SidebarHeader's own side padding there")
            } else {
                format!("{header}, a SidebarHeader, padded p_2, in the slot upstream pads with pt_3 and px_3 (sidebar/header.rs; sidebar/mod.rs, RenderOnce for Sidebar)")
            },
        )
        .instance(
            "footer",
            format!("{footer}, in the rail its first letter, a SidebarFooter, whose p_2 no caller can change, below the items, in the slot upstream pads with pb_3 and px_3, or with pt_2 and px_2 as well in the rail (sidebar/footer.rs; sidebar/mod.rs, RenderOnce for Sidebar)"),
        )
        .instance(
            "height",
            "the sample's own, in rems, so it grows with the text as the rows do: the items are a list that takes the height it is given (sidebar/mod.rs, RenderOnce for Sidebar)",
        )
        .instance(
            "children",
            "must implement SidebarItem, which asks for Collapsible + Clone (sidebar/mod.rs, SidebarItem)",
        );
    if collapsed {
        info.instance(
            "collapsed",
            "to its icons: each item shows its icon alone, its label as a tooltip (sidebar/menu.rs, collapsed_tooltip)",
        )
    } else {
        info
    }
}

/// The `SidebarToggleButton` of the Layout page's first `Sidebar` sample,
/// which is `collapsed` or not.
pub fn sidebar_toggle(t: &Theme, collapsed: bool) -> WidgetInfo {
    WidgetInfo::new("SidebarToggleButton")
        .variant(if collapsed { "collapsed" } else { "expanded" })
        .colors(ghost_colours(t, GhostContent::Icon))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable(
            "box",
            "the square of a small icon Button, its icon 1 rem: the widget builds both, with no setter (sidebar/mod.rs, SidebarToggleButton::new and RenderOnce for SidebarToggleButton)",
        )
        .not_themeable(
            "variant",
            "gpui-component's own .ghost(), which the widget gives its Button: it hovers with the item-highlight pair (button/button.rs, ButtonVariant::hovered Ghost arm)",
        )
        .not_themeable(
            "own icons",
            super::own_icons("PanelLeftClose while the sidebar is expanded and PanelLeftOpen while it is collapsed, mirrored to the right-hand pair in a right-to-left window (sidebar/mod.rs, RenderOnce for SidebarToggleButton)"),
        )
        .instance(
            "click",
            "collapses the sample to its icon rail, or expands it again",
        )
}

/// A widget of the Layout page's disabled section, drawn by `widget` of
/// the connector, each part at its state with `DISABLED`: `homes` are the
/// parts it asks so, and `behaves` what it still answers.
#[cfg(feature = "widgets")]
pub fn disabled_widget(
    kind: &'static str,
    widget: &'static str,
    homes: &'static str,
    behaves: &'static str,
) -> WidgetInfo {
    WidgetInfo::new(kind)
        .variant("disabled")
        .config("drawn by", widget)
        .config("state", format!("DISABLED on every part: {homes}"))
        .config("dimmed", "by colors.disabled_opacity, once, each part the theme states no other look for at DISABLED than at rest, a label with the opaque fill it stands on as one (native-theme-gpui/widgets/dim.rs, Dim)")
        .instance("input", behaves)
}

/// The connector's `widgets::Sidebar` under `native`, whose items are
/// `labels` in two sections; where no theme is installed, or it states
/// neither the panel nor an item in any state, gpui-component's own
/// `Sidebar` stands in.
#[cfg(feature = "widgets")]
pub fn native_sidebar(t: &Theme, native: Option<&NtTheme>, labels: &str) -> WidgetInfo {
    let drawn = native.filter(|r| {
        let label = r.sidebar.item_label(WidgetState::NONE);
        let parts = [
            r.sidebar.container(WidgetState::NONE),
            r.sidebar.item(WidgetState::NONE),
            r.sidebar.item(WidgetState::HOVER),
            r.sidebar.item(WidgetState::PRESSED),
            r.sidebar.item(WidgetState::SELECTED),
        ];
        parts.iter().any(|part| !part.stated.is_empty())
            && parts
                .iter()
                .all(|part| native_theme_gpui::widgets::PartFrame::new(part, "sidebar").is_ok())
            && text_color_of(&label).is_some()
            && native_theme_gpui::label_font_unmapped(&label, "sidebar.item_label").is_none()
    });
    let info = WidgetInfo::new("Sidebar").variant("native_theme_gpui::widgets::Sidebar");
    let interaction = drawn.and_then(|r| r.sidebar.interaction);
    let answers = interaction == Some(SidebarInteraction::KPageView);
    let info = match drawn {
        Some(r) => {
            let label = r.sidebar.item_label(WidgetState::NONE);
            let info = if r.sidebar.container(WidgetState::NONE).stated.is_empty() {
                info.color(claim(
                    "bg",
                    "sidebar",
                    t.sidebar,
                    "gpui-component/sidebar/mod.rs:457",
                ))
            } else {
                info
            };
            let current = if answers {
                "the chosen item, as KDE's page list always has its current item selected: Up, Down, Home and End choose the item they reach, Enter activates the current one; Control with Space, or with a press on the current item, leaves it current and drawn unselected, the chosen page unchanged, and the next key that moves or press, or Space, selects it again, Enter activating it alone and a key that cannot move leaving it unselected (K301, K360); while the sidebar has the focus, sidebar.item_focus at the item's state with FOCUSED frames the current item, which kde-breeze states on an unselected item alone: #23262a in dark, nothing that shows in light (kde-more.md K278; native-theme-gpui/widgets/sidebar.rs, Sidebar)"
            } else {
                "the chosen item, until a key moves it"
            };
            info.colors(stated_claim(
                "fill",
                "sidebar.container(NONE).fill",
                fill_of(
                    &r.sidebar.container(WidgetState::NONE),
                    "sidebar.container(NONE).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "sidebar.item_label(NONE).color",
                text_color_of(&r.sidebar.item_label(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "item fill on hover",
                "sidebar.item(HOVER).fill",
                state_fill_of(
                    &r.sidebar.item(WidgetState::HOVER),
                    "sidebar.item(HOVER).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "chosen item's fill, the focus elsewhere",
                "sidebar.item(SELECTED|UNFOCUSED_VIEW).fill",
                state_fill_of(
                    &r.sidebar
                        .item(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                    "sidebar.item(SELECTED|UNFOCUSED_VIEW).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "chosen item's text, the focus elsewhere",
                "sidebar.item_label(SELECTED|UNFOCUSED_VIEW).color",
                state_text_color_of(
                    &r.sidebar
                        .item_label(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "chosen item's fill, the sidebar focused",
                "sidebar.item(SELECTED).fill",
                state_fill_of(
                    &r.sidebar.item(WidgetState::SELECTED),
                    "sidebar.item(SELECTED).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "chosen item's text, the sidebar focused",
                "sidebar.item_label(SELECTED).color",
                state_text_color_of(&r.sidebar.item_label(WidgetState::SELECTED)),
                "showcase",
            ))
            .colors(edge_claim(
                "current item's frame, unselected by Control",
                "sidebar.item_focus(FOCUSED).stroke.color",
                state_stroke_color_of(&r.sidebar.item_focus(WidgetState::FOCUSED)),
                stroke_width_of(&r.sidebar.item_focus(WidgetState::FOCUSED)),
                "showcase",
            ))
            .config("drawn by", "native_theme_gpui::widgets::Sidebar: sidebar.container in a part frame, its line on the edge towards the content alone, or on the sides the theme states one by one, each item sidebar.item at its state, with UNFOCUSED_VIEW while the sidebar does not have the focus (native-theme-gpui/widgets/sidebar.rs, Sidebar)")
            .config("current item", current)
            .config("item corners", if r.sidebar.item(WidgetState::NONE).stated.contains(native_theme::PartStated::CORNERS) { "sidebar.item(NONE).corners" } else { "layout.corner_radius, as gpui-component's own item: the theme states no sidebar.item(NONE).corners (native-theme-gpui/widgets/sidebar.rs, ItemLook::of)" })
            .config("font", format!("sidebar.item_label(NONE): {}", super::drawn_font(&label, &super::typography::line_box_text(&r.typography, &label))))
        }
        None => info
            .color(claim(
                "bg",
                "sidebar",
                t.sidebar,
                "gpui-component/sidebar/mod.rs:457",
            ))
            .config("drawn by", "gpui-component's own Sidebar: no native theme is installed, or it states neither sidebar.container nor sidebar.item in any state, or one in a form gpui cannot take (native-theme-gpui/widgets/sidebar.rs, Sidebar::fallback)"),
    };
    info.config(
        "keys",
        match interaction {
            Some(SidebarInteraction::KPageView) => "one Tab stop: Up, Down, Home and End move through the items, Enter activates the current one and goes on to what holds the sidebar",
            Some(SidebarInteraction::GtkListBox) => "one Tab stop, entered on the chosen item: Up, Down, Home, End, Page Up and Page Down choose the item they reach, one past an end gives the focus to the control before or after, Control with a moving key moves the focus alone, Space, Ctrl+Space and Enter choose the focused item; a click chooses at the release (gnome-rows.md GN-83.19, GN-89.13, GN-89.14; native-theme-gpui/widgets/sidebar.rs, Sidebar)",
            Some(SidebarInteraction::WinUiNavigationView) => "one Tab stop, the chosen item, where none is chosen the first, by Shift+Tab the last: Up, Down, Home and End move the focus alone, Enter and Space choose the focused item, letters and the page keys do nothing (windows.md E45 to E49; native-theme-gpui/widgets/sidebar.rs, Sidebar)",
            Some(SidebarInteraction::NsOutlineView) => "one Tab stop: Up and Down choose the item they reach, End scrolls to the last one and chooses nothing, a letter chooses the first item that begins with the letters typed (macos-rows.md F2I-3.1 to F2I-3.3; native-theme-gpui/widgets/sidebar.rs, Sidebar)",
            _ => "one Tab stop, the theme stating no sidebar.interaction: Up, Down, Home and End move the current item and choose nothing, Enter and Space choose it, as gpui-component's own (native-theme-gpui/widgets/sidebar.rs, Sidebar)",
        },
    )
    .instance("items", format!("{labels}, the last under a section header; a click chooses one. The Sidebar draws its items itself, so it reports for them"))
    .instance("width", match native.and_then(|r| r.sidebar.width) {
        Some(native_theme::SidebarWidth::Fixed(width)) => format!("{}px, sidebar.width", px_text(width)),
        Some(native_theme::SidebarWidth::Fraction { of_window, min, max }) => format!(
            "{} of the window's width, {}px at least{}, sidebar.width",
            px_text(of_window),
            px_text(min),
            max.map_or_else(String::new, |max| format!(" and {}px at most", px_text(max))),
        ),
        _ => "the sample's own, as the theme states no sidebar.width: a caller's style sets it over SIDEBAR_WIDTH, the Sidebar's own there (native-theme-gpui/widgets/sidebar.rs, SIDEBAR_WIDTH)".to_string(),
    })
}

/// A Sidebar sample's item labelled `label`, `active` or not, `collapsed`
/// while its Sidebar is, showing `icon` of the icon theme named `set`. Its
/// icon-size line is recorded where the item is built.
pub fn sidebar_item(
    t: &Theme,
    label: &'static str,
    active: bool,
    collapsed: bool,
    icon: &ChromeIcon,
    set: &str,
) -> WidgetInfo {
    let info = WidgetInfo::new("SidebarMenuItem").variant(if active {
        format!("{label}, active")
    } else {
        label.to_string()
    });
    let info = if active {
        info.color(claim(
            "bg",
            "sidebar_accent",
            t.sidebar_accent,
            "gpui-component/sidebar/menu.rs:990",
        ))
        .color(claim(
            "text",
            "sidebar_accent_foreground",
            t.sidebar_accent_foreground,
            "gpui-component/sidebar/menu.rs:991",
        ))
    } else {
        info.color(claim(
            "text (the Sidebar's)",
            "sidebar_foreground",
            t.sidebar_foreground,
            "gpui-component/sidebar/mod.rs:458",
        ))
        .color(claim(
            "hover bg, at 80%",
            "sidebar_accent",
            t.sidebar_accent.opacity(0.8),
            "gpui-component/sidebar/menu.rs:984",
        ))
        .color(claim(
            "hover text",
            "sidebar_accent_foreground",
            t.sidebar_accent_foreground,
            "gpui-component/sidebar/menu.rs:985",
        ))
    };
    let info = info
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable(
            "hover",
            "sidebar_accent at 80%, the selection colour: the model's sidebar.item(HOVER).fill reaches no slot, because the connector reads it nowhere (sidebar/menu.rs, SidebarMenuItem)",
        )
        .not_themeable(
            "font",
            "text_sm, and font_medium while active -- sidebar.item_label(NONE)'s size and weight have no route, as no geometry:: builder carries them (sidebar/menu.rs, SidebarMenuItem)",
        )
        .not_themeable(
            "height",
            "h_7 while expanded, set after the caller's refinement, so nothing reaches it -- rems, so the platform's font. sidebar.item(NONE).min_size[1] is read nowhere (sidebar/menu.rs, SidebarMenuItem)",
        )
        .not_themeable(
            "label overflow",
            "an expanded item's label ends in an ellipsis where it does not fit (gpui-component/sidebar/menu.rs:1013, truncate)",
        )
        .instance(
            "icon",
            chrome_icon_note(icon, set, "the item shows its label alone"),
        );
    match (collapsed, icon) {
        (true, ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_)) => info.instance(
            "collapsed",
            "the label is hidden, and with no icon the item shows nothing, and has no tooltip either: upstream gives a collapsed item its label as a tooltip only when it has an icon (sidebar/menu.rs, collapsed_tooltip)",
        ),
        (true, _) => info.instance(
            "collapsed",
            "only the icon shows, and the label becomes a tooltip at its right (sidebar/menu.rs, collapsed_tooltip)",
        ),
        (false, _) => info,
    }
}
