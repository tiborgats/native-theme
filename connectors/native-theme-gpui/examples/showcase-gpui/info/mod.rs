//! What the inspector shows for one widget instance (showcase-app spec §3).

use gpui::{App, Hsla, Rems, StyleRefinement, Styled};
use gpui_component::theme::Theme;
use native_theme_gpui::{Mapped, Unmapped};
/// The reads a claim in the 0.8.0 form makes of its home's property: the
/// connector's own (`native_theme_gpui`), each `None` where the theme
/// states no value gpui can take there, unstated or in a form gpui cannot
/// draw, so the panel shows the toolkit's own there (0.8.0 spec §10, rule 0).
pub use native_theme_gpui::{radius_of, state_stroke_color_of, stroke_color_of, stroke_width_of};

use crate::support::{refined, value};

pub mod buttons;
pub mod charts;
pub mod chat_kit;
pub mod chrome;
pub mod code;
pub mod data;
pub mod data_kit;
pub mod disabled;
pub mod dock_kit;
pub mod feedback;
pub mod icons;
pub mod inputs;
pub mod inputs_kit;
pub mod layout;
pub mod layout_kit;
pub mod leaves;
pub mod list_kit;
pub mod overlays;
pub mod questionnaire;
pub mod registry;
pub mod text;
pub mod theme_map;
pub mod typography;
pub use chrome::*;
pub use registry::*;

/// `info` of a theme-drawn surface that opens over the window, saying what
/// shadow it casts where its `part`, at `home`, states none: gpui-component's
/// own, `own`.
#[cfg(feature = "widgets")]
pub(crate) fn unstated_shadow(
    info: WidgetInfo,
    part: &native_theme::PartStyle,
    home: &str,
    own: &str,
) -> WidgetInfo {
    if part.stated.contains(native_theme::PartStated::SHADOWS) {
        return info;
    }
    info.config(
        "shadow",
        format!(
            "{own}, gpui-component's own: the theme states no {home}.shadows (native-theme-gpui/widgets/shadows.rs)"
        ),
    )
}

/// One colour a widget paints, the token it reads, and where upstream reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorClaim {
    pub role: &'static str,
    pub field: &'static str,
    pub value: Hsla,
    /// `<crate>/<path>.rs:<line>`, or `showcase` for a colour the showcase
    /// itself chooses. Read by `every_colour_claim_is_read_at_the_line_it_cites`.
    pub cited_at: &'static str,
}

/// The only way a claim is written, so the gates can find every one.
pub fn claim(
    role: &'static str,
    field: &'static str,
    value: Hsla,
    cited_at: &'static str,
) -> ColorClaim {
    ColorClaim {
        role,
        field,
        value,
        cited_at,
    }
}

/// A colour a claim shows: one of the theme's, which gpui paints as
/// [`stated`] converts it, or one gpui already holds -- a field of a
/// connector Look (`native_theme_gpui::widgets`), the colour a theme-drawn
/// widget paints.
pub trait Swatch {
    fn hsla(self) -> Hsla;
}

impl Swatch for native_theme::Color {
    fn hsla(self) -> Hsla {
        stated(self)
    }
}

impl Swatch for Hsla {
    fn hsla(self) -> Hsla {
        self
    }
}

/// A colour a claim of a colour the theme may leave unstated is built from:
/// `Some` where the theme states it, `None` where it does not; or a fill as
/// the connector reads it (`native_theme_gpui::fill_of`, `native_theme_gpui::state_fill_of`), which is
/// [`Unmapped`] at its home where the theme states it as layers that are
/// all gradients, which have no single colour for gpui to paint (0.8.0 spec §10,
/// rule 4).
pub trait StatedColour {
    /// The claim built from it: an `Option<ColorClaim>`, or for a fill a
    /// [`FillClaim`].
    type Claim;
    /// The claim of `role` that `make` builds from the colour; `None` where
    /// the colour is unstated or `drawn` is false.
    fn claim_with(
        self,
        role: &'static str,
        drawn: bool,
        make: impl FnOnce(Hsla) -> ColorClaim,
    ) -> Self::Claim;
}

impl<T: Swatch> StatedColour for Option<T> {
    type Claim = Option<ColorClaim>;
    fn claim_with(
        self,
        _role: &'static str,
        drawn: bool,
        make: impl FnOnce(Hsla) -> ColorClaim,
    ) -> Option<ColorClaim> {
        self.filter(|_| drawn).map(|colour| make(colour.hsla()))
    }
}

impl<T: Swatch> StatedColour for Mapped<Option<T>> {
    type Claim = FillClaim;
    fn claim_with(
        self,
        role: &'static str,
        drawn: bool,
        make: impl FnOnce(Hsla) -> ColorClaim,
    ) -> FillClaim {
        FillClaim {
            role,
            read: self.map(|colour| colour.claim_with(role, drawn, make)),
            own: None,
        }
    }
}

/// The claim of a fill the connector reads (`native_theme_gpui::fill_of`,
/// `native_theme_gpui::state_fill_of`): `Ok` with the claim, `None` where the theme
/// states no fill or none is drawn; or the home the theme states the fill
/// at in a form gpui cannot paint, which [`WidgetInfo::colors`] writes as
/// `role`'s line ([`WidgetInfo::fill_unmapped`]) in place of a swatch.
/// `own` is the toolkit's colour the widget draws where the theme states no
/// fill gpui can paint, if it draws one ([`FillClaim::or_own`]). The
/// default is the claim of no fill, for a widget no 0.8.0 theme dresses.
#[derive(Clone, Debug, PartialEq)]
pub struct FillClaim {
    pub role: &'static str,
    pub read: Mapped<Option<ColorClaim>>,
    pub own: Option<ColorClaim>,
}

impl Default for FillClaim {
    fn default() -> Self {
        Self {
            role: "",
            read: Ok(None),
            own: None,
        }
    }
}

impl FillClaim {
    /// The claim where the widget draws `own`, the toolkit's colour, where
    /// the theme states no fill gpui can paint: `own`'s swatch in place of
    /// an unstated fill's, and beside the line of one gpui cannot paint.
    pub fn or_own(self, own: ColorClaim) -> Self {
        Self {
            own: Some(own),
            ..self
        }
    }
}

/// What [`WidgetInfo::colors`] adds: colour claims, or a fill's
/// ([`FillClaim`]), whose `Unmapped` it writes as a line.
pub trait Claims {
    fn add_to(self, info: WidgetInfo) -> WidgetInfo;
}

impl<I: IntoIterator<Item = ColorClaim>> Claims for I {
    fn add_to(self, mut info: WidgetInfo) -> WidgetInfo {
        info.colors.extend(self);
        info
    }
}

impl Claims for FillClaim {
    fn add_to(self, info: WidgetInfo) -> WidgetInfo {
        match self.read {
            Ok(Some(claim)) => info.color(claim),
            Ok(None) => self.own.add_to(info),
            Err(unmapped) => self.own.add_to(info).fill_unmapped(self.role, unmapped),
        }
    }
}

/// The claim of a colour the theme may leave unstated, `None` where it
/// does; for a fill a [`FillClaim`], which carries the home the theme
/// states it at in a form gpui cannot paint.
pub fn stated_claim<C: StatedColour>(
    role: &'static str,
    field: &'static str,
    colour: C,
    cited_at: &'static str,
) -> C::Claim {
    colour.claim_with(role, true, |colour| claim(role, field, colour, cited_at))
}

/// The claim of a line in `colour` drawn `width` wide, `None` where either
/// is unstated or the width is 0: no line is drawn. `width` is the drawing's
/// (a text area's hovered edge is `text_area.field(HOVER).stroke.color` at
/// `text_area.field(NONE).stroke.width`); the caller's config line names it, or
/// says `none: <home>.stroke.width is 0`.
pub fn edge_claim<C: StatedColour>(
    role: &'static str,
    field: &'static str,
    colour: C,
    width: Option<f32>,
    cited_at: &'static str,
) -> C::Claim {
    let drawn = width.is_some_and(|width| width > 0.0);
    colour.claim_with(role, drawn, |colour| claim(role, field, colour, cited_at))
}

/// The line saying that a rule states `part`'s stroke, `home`, for the
/// `state` state in a form gpui cannot draw (`demo::state_stroke_unmapped`):
/// the home is not mapped, not unstated, and the widget draws `drawn` in its
/// place; `None` where the stroke is stated in a form gpui draws, or not for
/// the state.
pub fn state_stroke_unmapped(
    part: &native_theme::PartStyle,
    home: &str,
    state: &str,
    drawn: &str,
) -> Option<String> {
    crate::demo::state_stroke_unmapped(part).then(|| {
        format!(
            "not mapped: a rule states {home} for the {state} state in a form gpui cannot draw (not one stroke of one colour, nor none), so {drawn}"
        )
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub what: &'static str,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetInfo {
    pub kind: &'static str,
    pub variant: Option<String>,
    pub colors: Vec<ColorClaim>,
    pub config: Vec<Note>,
    pub not_themeable: Vec<Note>,
    pub instance: Vec<Note>,
    /// The element of docs/showcase-elements.toml the widget is, if it is
    /// one: Widget Info then shows it in the list's form
    /// (`crate::inspector::listed_sections`), and the layout dump records
    /// where it was drawn.
    pub listed: Option<&'static str>,
}

impl WidgetInfo {
    pub fn new(kind: &'static str) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }
    pub fn variant(mut self, variant: impl Into<String>) -> Self {
        self.variant = Some(variant.into());
        self
    }
    pub fn color(mut self, claim: ColorClaim) -> Self {
        self.colors.push(claim);
        self
    }
    pub fn colors(self, claims: impl Claims) -> Self {
        claims.add_to(self)
    }
    pub fn config(mut self, what: &'static str, text: impl Into<String>) -> Self {
        self.config.push(Note {
            what,
            text: text.into(),
        });
        self
    }
    pub fn not_themeable(mut self, what: &'static str, text: impl Into<String>) -> Self {
        self.not_themeable.push(Note {
            what,
            text: text.into(),
        });
        self
    }
    pub fn instance(mut self, what: &'static str, text: impl Into<String>) -> Self {
        self.instance.push(Note {
            what,
            text: text.into(),
        });
        self
    }
    /// The "geometry" line for the `native_theme_gpui::geometry` builder named `builder`,
    /// from [`GEOMETRY_NOTES`]; the only way such a line is written.
    pub fn geometry(self, builder: &'static str) -> Self {
        let what = GEOMETRY_NOTES
            .iter()
            .find(|(name, _)| *name == builder)
            .map_or("(no GEOMETRY_NOTES entry)", |(_, what)| *what);
        self.config("geometry", format!("geometry::{builder}: {what}"))
    }
    /// The "geometry" line for the `native_theme_gpui::geometry` builder named `builder`
    /// where the installed 0.8.0 theme states no value gpui can take at
    /// `unstated`'s home, which the builder needs: the widget keeps
    /// gpui-component's own (0.8.0 spec §10, rule 0).
    pub fn unmapped(self, builder: &'static str, unstated: Unmapped) -> Self {
        self.config(
            "geometry",
            format!(
                "gpui-component's own: the theme states no value gpui can take at {}, which geometry::{builder} needs",
                unstated.home()
            ),
        )
    }
    /// The "fill" line for the fill `what` names where the installed 0.8.0 theme
    /// states it at `unmapped`'s home as layers that are all gradients,
    /// which have no single colour for gpui to paint: the widget draws
    /// gpui-component's own there, and the line says so in place of a
    /// swatch (0.8.0 spec §10, rule 4: a limit is reported, not dropped).
    pub fn fill_unmapped(self, what: &'static str, unmapped: Unmapped) -> Self {
        self.config(
            "fill",
            format!(
                "{what}, gpui-component's own: the theme states no value gpui can take at {}",
                unmapped.home()
            ),
        )
    }
    /// [`Self::fill_unmapped`]'s line for `what` where `read`, a fill the
    /// connector reads, is `Unmapped`; `self` unchanged where it gives a
    /// colour or none: for a site that decides on the fill as the page draws
    /// it and claims no swatch of it.
    pub fn fill_read<T>(self, what: &'static str, read: &Mapped<T>) -> Self {
        match read {
            Ok(_) => self,
            Err(unmapped) => self.fill_unmapped(what, *unmapped),
        }
    }
    /// The "variant" line for the `native_theme_gpui::variants` builder named `builder`
    /// where the installed 0.8.0 theme states the value at `unstated`'s home
    /// in a form gpui cannot take, which the builder needs: the widget takes
    /// `toolkit::variants::ghost_button`, the variant the builder starts from.
    pub fn variant_unmapped(self, builder: &'static str, unstated: Unmapped) -> Self {
        self.config(
            "variant",
            format!(
                "native_theme_gpui::toolkit::variants::ghost_button: the theme states no value gpui can take at {}, which native_theme_gpui::variants::{builder} needs",
                unstated.home()
            ),
        )
    }
    pub fn title(&self) -> String {
        match &self.variant {
            Some(v) => format!("{} · {v}", self.kind),
            None => self.kind.to_string(),
        }
    }
    /// The plain-text form: the Copy button's payload and what tests read.
    pub fn to_text(&self) -> String {
        let mut s = format!("{}\n", self.title());
        if !self.colors.is_empty() {
            s.push_str("\nTheme colors:\n");
            for c in &self.colors {
                s.push_str(&format!(
                    "  {}: {} {} ({})\n",
                    c.role,
                    c.field,
                    as_rgba(c.value),
                    c.cited_at
                ));
            }
        }
        for (heading, notes) in [
            ("Theme config:", &self.config),
            ("Not themeable:", &self.not_themeable),
            ("This instance:", &self.instance),
        ] {
            if !notes.is_empty() {
                s.push_str(&format!("\n{heading}\n"));
                for n in notes {
                    s.push_str(&format!("  {}: {}\n", n.what, n.text));
                }
            }
        }
        s
    }
}

/// What each builder of `native_theme_gpui::geometry` a widget records
/// carries, the value builders included, each naming the homes its builder
/// reads: `WidgetInfo::geometry` prints `geometry::<name>: <what>`.
/// `every_geometry_builder_has_a_note` holds the table to the builders.
pub const GEOMETRY_NOTES: &[(&str, &str)] = &[
    (
        "widget_gap",
        "layout.widget_gap, the space between adjacent widgets; none where the platform specifies none (platform-facts §2.20)",
    ),
    (
        "container_margin",
        "layout.container_margin, the padding inside containers; none where the platform specifies none (platform-facts §2.20)",
    ),
    (
        "window_margin",
        "layout.window_margin, the padding inside the main window; none where the platform specifies none (platform-facts §2.20)",
    ),
    (
        "section_gap",
        "layout.section_gap, the space between major content sections; where the platform specifies none (platform-facts §2.20) a line of the body's text, the showcase's own (native_theme_showcase_support::section_gap)",
    ),
    (
        "scrollbar_gutter",
        "the vertical track's width, scrollbar.track(NONE; orientation=Vertical).min_size[0], as right padding where scrollbar.overlay_mode is false, and nothing where it is true, because gpui-component overlays the bar on the scroll area instead of putting it beside the content",
    ),
    (
        "group_box_content",
        "the padding sides card.container(NONE) states, its corner radius and its stroke where it states them, and card.container(NONE).fill -- refined last, so the radius, the edge and the fill drawn are the card's, not upstream's radius or the Fill variant's group_box token (gpui-component/group_box.rs, GroupBox); where the theme states no corners or no stroke, the refinement sets none, and the GroupBox keeps upstream's",
    ),
    (
        "group_box",
        "a frame round the title and the content of a Normal GroupBox, which draws nothing of its own (gpui-component/group_box.rs, RenderOnce for GroupBox): group_box.container(NONE)'s fill, line, corners and shadows on the box; group_box.title(NONE)'s family, size, weight and style, its line and its colour on the title, aligned as group_box.title_align says, group_box.title_padding from the line and from the content; the container's padding round the content, its top side the title's where there is a title. What the theme leaves unstated stays the GroupBox's",
    ),
    (
        "calendar",
        "calendar.container's fill, line, corners, shadows and padding sides, each where stated: the Calendar refines the caller's style last (gpui-component/time/calendar.rs, RenderOnce for Calendar); what it leaves unstated stays upstream's",
    ),
    (
        "tag",
        "tag.container(NONE)'s fill, line, corners, shadows and padding sides and tag.label(NONE)'s family, size, weight and style, its line and its colour, each where stated, over the variant's: the Tag refines the caller's style last (gpui-component/tag.rs, RenderOnce for Tag)",
    ),
    (
        "status_tag",
        "badge.container's fill, line, corners, shadows and padding sides of the status kind and badge.label's family, size, weight and style, its line and its colour, each where stated, over the variant's: the Tag refines the caller's style last (gpui-component/tag.rs, RenderOnce for Tag)",
    ),
    (
        "sidebar",
        "sidebar.width as the Sidebar's expanded width, in logical pixels: a fixed width, or the stated part of the window's width within its bounds; where the theme states none, the refinement sets none, and the Sidebar keeps upstream's DEFAULT_WIDTH (gpui-component/sidebar/mod.rs, RenderOnce for Sidebar)",
    ),
    (
        "accordion_title",
        "expander.header(NONE).min_size[1] as the title row's least height, its padding above and below where stated, and expander.header_label(NONE).color over the foreground upstream sets on an open item's title row first; a closed one's sets none (gpui-component/accordion.rs, AccordionItem::render)",
    ),
    (
        "accordion",
        "expander.container(NONE).stroke.color on the Accordion's card and on each item's line under it, over the border token upstream draws both in first (gpui-component/accordion.rs, RenderOnce for Accordion and AccordionItem::render), and a width of 0 where the stroke is stated as none. A stated visible width is not set: the one refinement lands on the Accordion, edged on every side, and on each AccordionItem, edged only at the bottom and not the last (gpui-component/accordion.rs:116-122, :439-443), so a width on every side would frame each item, and upstream's border_1 and border_b_1 stand (native-theme-gpui mapping/builders.rs, accordion; the crate README, Limits)",
    ),
    (
        "accordion_hover",
        "expander.header(HOVER).fill as an item's title row fill under the pointer, through AccordionItem::hover, where a rule states it for HOVER; nothing where none does, so the row stays at rest (gpui-component/accordion.rs, AccordionItem::hover)",
    ),
    (
        "accordion_content",
        "expander.content(NONE)'s fill under an open item's content, over the accordion token the whole item is filled with, and its stated padding sides over upstream's, through AccordionItem::content_style; nothing where the theme states neither (gpui-component/accordion.rs, AccordionItem::content_style)",
    ),
    (
        "title_bar",
        "window.title(normal)'s family, size, weight and style, and its colour where stated, and typography.line_height_multiplier as the line height, and under window.window_icon_rule KWinDecoration window.title_bar(normal).fill where stated as the bar's flat fill in place of upstream's gradient (kde-more.md K1037) -- the colour displaces the foreground upstream sets on the bar before it refines, and the window controls inherit it, drawing their icons at rest in it; hovered and pressed, they set their own (title_bar.rs, RenderOnce for TitleBar and RenderOnce for WindowControl). While Window::is_window_active is false, the builder's of the theme resolved for an inactive window, so that no value of the active window lies under the inactive bar",
    ),
    (
        "title_bar_inactive",
        "window.title_bar(normal).fill of the theme resolved for an inactive window, drawn as upstream's gradient is from title_bar and the background, window.frame(normal).fill here, over native_theme_gpui::geometry::title_bar of that theme, for a TitleBar while Window::is_window_active is false: TitleBar reads no window activation, painting every bar alike (title_bar.rs, default_title_bar_background and RenderOnce for TitleBar). Under window.window_icon_rule KWinDecoration that fill flat, as geometry::title_bar of that theme fills the bar already, as KWin's Breeze decoration fills it (kde-more.md K1037); where that theme states none, gpui-component's own gradient, from the installed title_bar and background tokens, set outright so that no fill geometry::title_bar of the active theme gave the bar stands in. Also that theme's window.title(normal).color, the installed foreground where it states none, and the line along the bar's foot, title_bar_border's (title_bar.rs, border_b_1), that theme's window.title_bar(normal)'s own bottom line, clear where it states none there, else, where the bar states no stroke, its window.frame(normal).stroke.color, gpui-component's own window_border where it states neither",
    ),
    (
        "editor",
        "typography.monospace's stated line as the line height, in logical pixels, else typography.line_height_multiplier, over the relative(1.5) upstream's Editor sets on its Input first: the Editor refines the caller's style last (input/editor.rs, Editor::render). Its font is the mono font the theme sets, mono_font_family at mono_font_size, typography.monospace's family and size (native-theme-gpui native-theme-gpui/mapping.rs, theme_scalars)",
    ),
    (
        "inline_code",
        "rich_text.code's fill (none: transparent), line, corners and padding sides and rich_text.code_label's colour, family, size, weight and slant, each where stated; where the fill is unstated the fill the connector installs as muted, a code block's fill (gpui-component/text/mod.rs, with_code_background), over upstream's accent; through TextView::inline_code_style (gpui-component/text/compat.rs)",
    ),
    (
        "blockquote",
        "rich_text.quote's fill (none: transparent), line (none: upstream's 2px bar taken away) and padding sides and rich_text.quote_label's text, each where stated, over upstream's muted text, bar and 0.9 body padding, and rich_text.quote's margin sides where stated, the width then auto so the margins narrow the quote inside the text's width (upstream lays it full width and refines it after: gpui-base/text/node.rs, BlockNode::Blockquote), through TextView::blockquote_style (gpui-component/text/compat.rs); a quote inside a quote takes its right margin again",
    ),
    (
        "list_marker",
        "rich_text.bullet's fill as the markers' colour where rich_text.number states the same colour, over upstream's muted_foreground, and where rich_text.block_spacing is stated, rich_text.list_indent as the marker column's least width and rich_text.bullet_gap as its trailing padding, each where stated, over upstream's 1.4 and 0.3 x 1.4 body sizes, through TextView::list_style (gpui-component/text/compat.rs; gpui-base/text/node.rs, render_list_item_row); the marker's glyph, a continuation paragraph's and a nested list's indent and the items' gap stay upstream's",
    ),
    (
        "paragraph_gap",
        "rich_text.block_spacing, the space between two blocks at the theme's body font, divided by the window's rem size into TextViewStyle::paragraph_gap, which gpui-base turns back into pixels by that rem size (gpui-component/text/compat.rs, resolve_component_style; gpui-base/text/node.rs); none where the theme states none, upstream's 0.75 rem",
    ),
    (
        "input_token",
        "an unselected InputToken chip's paint through Styled (gpui-component/input/token.rs, InputToken::render, which refines the caller's style last): tag.container(NONE)'s fill, line and corners and tag.label(NONE)'s colour, each where stated, over upstream's muted, border, radius and foreground",
    ),
    (
        "input_token_selected",
        "a selected InputToken chip's text through Styled: colors.text_selection.foreground, over upstream's foreground; the chip keeps upstream's selection fill and edge (gpui-component/input/token.rs, InputToken::render)",
    ),
    (
        "link",
        "link.label(NONE)'s family, size, weight and style, typography.line_height_multiplier as the line height, link.container(NONE).fill as the fill, which upstream paints none of (gpui-component/link.rs, RenderOnce for Link), and no underline where link.label(NONE).decoration is none: upstream underlines a link at rest before the refinement (gpui-component/link.rs, RenderOnce for Link: text_decoration_1 then refine_style), and a zero thickness paints none",
    ),
    (
        "button",
        "button.body(NONE).min_size[1], or the line, the vertical padding and the stroke the theme states where they come to more, by the control-height rule (the text's stated line as the line height, else typography.line_height_multiplier; the stated height at a text scale of 1 or less, a minimum with an automatic height above 1; where the theme states none, upstream's height, or an automatic one where it states a top or bottom padding, so that padding is drawn), button.body(NONE).min_size[0], the padding sides button.body(NONE) states, its corner radius, stroke width and stroke colour, and button.label(NONE).weight but not its size (v0.5.8 spec §9.2)",
    ),
    (
        "button_label",
        "button.label(NONE)'s family, size, weight and style, and typography.line_height_multiplier as the line height, on a label passed as the Button's child: upstream sizes a .label() from the Size enum on the content element -- text_sm at Size::Medium -- which a style on the Button does not reach and a child's own size overrules (sizing.rs, button_text_size; button/button.rs, Button::render); no colour, so the label takes the Button's state colours",
    ),
    (
        "toggle",
        "button.label(NONE)'s family, size, weight and style, and typography.line_height_multiplier as the line height, on the Toggle: upstream sets text_sm on a Size::Medium Toggle before the caller's refinement, so this size wins (button/toggle.rs, Toggle::render); the text alone -- a Toggle is Ghost by default, a flat button, and the model states no flat-button frame, so upstream's own stands",
    ),
    (
        "toggle_checked",
        "button.body(CHECKED).fill and button.label(CHECKED).color on a checked Toggle, as geometry::button_checked sets them on a selected Button, over upstream's accent and accent_foreground: a Toggle lays the refinement over its checked and its disabled style (button/toggle.rs, RenderOnce for Toggle); of a disabled one button.body(DISABLED|CHECKED).fill and button.label(DISABLED|CHECKED).color, each faded once by button.disabled_opacity where the theme states it as enabled or at rest. What the theme states for neither keeps upstream's. Its line's colour shows on an outlined Toggle alone; a Ghost one draws no line",
    ),
    (
        "toggle_segment_checked",
        "segmented_control.segment(SELECTED).fill and segmented_control.label(SELECTED).color on the checked Toggle of a segmented, outlined ToggleGroup, over upstream's accent and accent_foreground: a Toggle lays the refinement over its checked and its disabled style (button/toggle.rs, RenderOnce for Toggle); of a disabled one those of segmented_control.segment(DISABLED|SELECTED), each faded once by segmented_control.disabled_opacity where the theme states it as enabled or at rest. Where the theme states that segment a line and segmented_control.track none, the line too, which reaches over the edge of the toggle before it, upstream giving each but the first none there; elsewhere the group's own edges",
    ),
    (
        "button_disabled",
        "button.body(DISABLED).fill and button.label(DISABLED).color on a disabled Button, faded by button.disabled_opacity, the label with an opaque fill as one, over upstream's own disabled look -- the variant's own fill and text at rest at 0.5, a literal -- which its disabled style replays the refinement over (button/button.rs, ButtonVariant::disabled and RenderOnce for Button); its border colour button.body(DISABLED).stroke.color where a rule states it for the disabled state, else none, and the rest border of native_theme_gpui::geometry::button stands",
    ),
    (
        "button_checked",
        "button.body(CHECKED).fill and button.label(CHECKED).color on a selected Button, each where a rule states it for the checked state, over upstream's selected style -- its button_active token and button_foreground -- which the Button replays the refinement over (button/button.rs, ButtonVariant::selected and RenderOnce for Button); where a rule states neither, the refinement sets none and upstream's selected fill or label stands: its fill ThemeColor button_active, which native_theme_gpui::apply sets from button.body(PRESSED).fill, the toolkit's own selected fill themed, and its label button_foreground, not the pressed label (0.8.0 spec §10, rule 0a). Its border colour is button.body(CHECKED).stroke.color where a rule states it, at native_theme_gpui::geometry::button's width, else none, and the rest border stands; it stays under the pointer and pressed, where a selected Button takes no hover or press style. Where that stroke's stated width is not native_theme_gpui::geometry::button's, button.body(CHECKED).stroke.width is not mapped and the builder is not applied (0.8.0 spec §10, rule 4): the checked fill and label the theme states go with it, and upstream's selected fill and label stand",
    ),
    (
        "default_button_rest",
        "button.body(DEFAULT).fill as the fill and button.body(DEFAULT).stroke.color (button.body(NONE).stroke.color where no rule states it for DEFAULT) as the border colour of a dialog's default Button at rest, over native_theme_gpui::variants::default_button, whose rest fill is a fifth of its border colour (button/button.rs, ButtonVariant::bg_color); nothing where no rule states the default body's fill, and the Button is .primary()",
    ),
    ("icon_size_toolbar", "toolbar.button_icon(NONE).size"),
    (
        "toolbar_button_rest",
        "where a rule states toolbar.button(HOVER).stroke.color, a transparent fill and a transparent border button.body(NONE).stroke.width wide, and each padding side button.body(NONE) states less that width: a custom variant draws its colour as the border in every state and lays out no border width (button/button.rs, ButtonCustomVariant and RenderOnce for Button), so this hides the edge at rest and keeps the button's size; nothing where no rule states the outline. Then toolbar.button(NONE).fill as the fill and toolbar.button(NONE).corners as the radius, each where stated, which upstream replays over the selected and disabled styles and its hover and press styles lie over; and toolbar.button(NONE).min_size[0] and toolbar.button(NONE).min_size[1] as the frame's least width and height, each where stated, over the Button's own size",
    ),
    (
        "ghost_button_rest",
        "where a rule states button.body(HOVER; variant=Flat).stroke.color, the colour native_theme_gpui::variants::ghost_button gives its custom variant, a transparent fill and a transparent border that hovered flat body's stroke width wide, and each padding side button.body(NONE) states less that width: a custom variant draws its colour as the border in every state and lays out no border width (button/button.rs, ButtonCustomVariant and RenderOnce for Button), so this hides the edge at rest and keeps the button's size; nothing where no rule states the outline",
    ),
    (
        "ghost_button_rest_own_padding",
        "where a rule states button.body(HOVER; variant=Flat).stroke.color, the colour native_theme_gpui::variants::ghost_button gives its custom variant, a transparent fill and a transparent border that hovered flat body's stroke width wide, and no padding: a custom variant draws its colour as the border in every state and lays out no width of its own (button/button.rs, ButtonCustomVariant and RenderOnce for Button), so this hides the edge at rest; the theme states no padding for this Button, so the padding upstream gives it stays (0.8.0 spec §10, rule 0) and the border lies around it; nothing where no rule states the outline",
    ),
    (
        "ghost_button_checked",
        "where a rule states button.body(CHECKED; variant=Flat).stroke, a border of that width in that colour, and each padding side button.body(NONE) states less that width, on a selected flat Button: a custom variant lays out no border width and the Button replays the refinement over its selected style (button/button.rs, RenderOnce for Button), so this edges the selected ghost and keeps its size, and the edge stays under the pointer and pressed, where a selected Button takes no hover or press style; no fill, so the selected style's stands; nothing where no rule states the outline",
    ),
    (
        "toolbar_button_checked",
        "toolbar.button(CHECKED).fill, lettered in toolbar.button_label(CHECKED).color, else button.label(CHECKED).color, where a rule states it for the checked state, else in the variant's own foreground, not a pressed label of the theme's, on a selected toolbar Button built on native_theme_gpui::variants::toolbar_button; where no rule states the checked fill, gpui-component's own selected ghost's, secondary_active (button/button.rs, ButtonVariant::selected, Ghost arm), with no text colour, not a pressed fill of the theme's (0.8.0 spec §10, rule 0a): a custom variant fills a selected Button with its active colour and letters a Button in its one foreground at rest and pressed and in the stated hover label under the pointer, which a selected Button does not take, as it has no hover style (button/button.rs, ButtonCustomVariant and RenderOnce for Button), and the Button replays the refinement over its selected style. Its border colour is toolbar.button(CHECKED).stroke.color where a rule states it, at toolbar_button_rest's width, and stays under the pointer and pressed, where a selected Button takes no hover or press style",
    ),
    (
        "toolbar_button_disabled",
        "toolbar.button(DISABLED).fill as the fill and toolbar.button(DISABLED).corners as the radius, each where a rule states it for the disabled state, on a disabled toolbar Button built on native_theme_gpui::variants::toolbar_button, after toolbar_button_rest: the Button replays both refinements over its disabled style (button/button.rs, RenderOnce for Button), so the rest capsule stands where no rule states the disabled one, and gpui-component's own disabled fill, the variant's fill at rest at 50 % (button/button.rs, ButtonVariant::disabled), where neither is stated; toolbar.button_label(DISABLED).color as the text colour where a rule states it for the disabled state, which an untinted Icon takes too (src/icon.rs, into_svg), else none, and a disabled Button is lettered in the variant's own foreground at 50 %",
    ),
    ("icon_size_small", "icons.sizes.small"),
    ("icon_size_dialog", "icons.sizes.dialog"),
    (
        "menu_item",
        "menu.item(NONE).max_size[1], where the theme states one, by the control-height rule (typography.line_height_multiplier as the line height; the stated height at a text scale of 1 or less, a minimum with an automatic height above 1), else menu.item(NONE).min_size[1] as a least height the content grows past, the padding sides menu.item(NONE) states, menu.icon_text_gap, and menu.item_label(NONE)'s family, size, weight and style but not its colour",
    ),
    (
        "status_bar",
        "the padding sides status_bar.bar states, its stroke on each side it states and none on the others in place of upstream's top line (status_bar.rs, StatusBar::render: border_t_1), and status_bar.label's family, size, weight and style, and its colour, which upstream would otherwise paint with muted_foreground (status_bar.rs, StatusBar::render: text_color then refine_style), and typography.line_height_multiplier as the line height",
    ),
    (
        "toolbar",
        "toolbar.bar(NONE).min_size[1] as the minimum height where the theme states one, toolbar.item_gap where it states one, the padding sides toolbar.bar(NONE) states, its fill, its stroke on each side it states and none on the others, toolbar.button_label(NONE)'s family, size, weight and style, and its colour -- upstream's Toolbar sets no colour (gpui-component/toolbar.rs, RenderOnce for Toolbar) --, and typography.line_height_multiplier as the line height",
    ),
    (
        "popover",
        "the padding sides popover.panel states, its corner radius, and its edge, popover.panel.stroke.color at popover.panel.stroke.width, inside the shadow ring popover_style draws; an unstated side keeps upstream's p_3 (gpui-component/popover.rs, Popover::render)",
    ),
    (
        "dialog",
        "the padding sides dialog.panel states, its upper and lower one at least dialog.header_padding's upper and dialog.footer_padding's lower one where the theme states both, upstream having one padding round the whole dialog (an unstated side keeps upstream's 16px; upstream also spaces the sections by max(top, 8px) and a DialogContent by the bottom padding), dialog.panel.min_size[0] as the least width, which the width upstream sets after the refinement keeps, min_size[1], max_size[1], its corner radius, and dialog.panel.fill and dialog.panel.stroke.color at dialog.panel.stroke.width over the window's background and border upstream paints the surface with first, and dialog.panel's shadows where stated in place of upstream's dialog_shadow; the max_size[1] does not reach upstream's Dialog, which sets its own max_h after the refinement (dialog/dialog.rs, RenderOnce for Dialog)",
    ),
    (
        "dialog_entrance",
        "dialog.entrance as the nearest entrance gpui-component draws, through Dialog::entrance and AlertDialog::entrance: DialogEntrance::Fade, a fade in place, for scale_fade, fade_rise and fade, and DialogEntrance::None for none. scale_fade loses its scale, since gpui-component has no scaling entrance, and fade_rise its rise, since FadeSlide settles from just above the dialog's place instead (dialog/entrance.rs, DialogEntrance; dialog/dialog.rs, Dialog::entrance)",
    ),
    (
        "dialog_placement",
        "dialog.placement: centred, through Dialog::centered and AlertDialog::centered, in place of upstream's tenth of the window down; nothing where the theme states none (dialog/dialog.rs, Dialog::centered)",
    ),
    (
        "dialog_footer",
        "dialog.button_gap between the buttons (dialog/footer.rs, DialogFooter::render)",
    ),
    (
        "dialog_title",
        "dialog.title's family, size, weight and style, and its colour, which displaces nothing, upstream setting none on the title, and typography.line_height_multiplier as the line height, which replaces upstream's relative(1.25) (dialog/title.rs, RenderOnce for DialogTitle: line_height then refine_style)",
    ),
    (
        "dialog_description",
        "dialog.body's family, size, weight and style, and its colour, which upstream would otherwise paint with muted_foreground (dialog/description.rs, DialogDescription::render), and typography.line_height_multiplier as the line height",
    ),
    (
        "dialog_max_width",
        "dialog.panel.max_size[0], which caps the width: a Dialog's through Dialog::max_w (dialog/dialog.rs, Dialog::max_w), and an AlertDialog's, which has no max_w of its own, through Styled::max_w, landing on the surface with the rest of the refinement (dialog/alert_dialog.rs, AlertDialog; dialog/dialog.rs, Dialog::render); nothing where the theme states none",
    ),
    (
        "progress",
        "progress_bar.track(NONE).min_size[1] as the height, its corners' radius, and min_size[0] as the least width",
    ),
    ("spinner_size", "spinner.diameter"),
    ("icon_size_large", "icons.sizes.large"),
    ("icon_size_panel", "icons.sizes.panel"),
    (
        "tooltip",
        "the padding sides tooltip.panel states, its corner radius, tooltip.text's font — including its colour, which upstream would otherwise paint with popover_foreground —, typography.line_height_multiplier as the line height (upstream sets none, so wrapped text was spaced by gpui's phi), tooltip.panel.fill and tooltip.panel.stroke.color, which upstream would otherwise paint with the popover's fill and the window's border, the edge tooltip.panel.stroke.width wide in place of upstream's border_1, and shadow_md's two layers in colors.shadow where tooltip.panel states no shadows, no shadow where it states none, in place of upstream's shadow_md (gpui-component/tooltip.rs, Tooltip::render: bg, text_color, border_1, border_color and shadow_md, then refine_style)",
    ),
    (
        "tooltip_content",
        "tooltip.panel.max_size[0] less the bubble's left and right padding -- the theme's where stated, upstream's px_2 (0.5 rem at typography.body.size_px) where not (gpui-component/tooltip.rs, Tooltip::render) -- and its edge, tooltip.panel.stroke.width on each side, which geometry::tooltip draws in place of upstream's border_1 (gpui-component/tooltip.rs, Tooltip::render), as the max width of the element passed to Tooltip::element, which the text wraps at",
    ),
    (
        "list",
        "list.container(NONE)'s stroke width, stroke colour and corner radius, a clip to that radius, and list.container(NONE).fill as the fill: neither List nor Tree paints one, nor a ListItem at rest (list/list_item.rs, ListItem::render)",
    ),
    (
        "list_item",
        "list.row(NONE).min_size[1], where the theme states one, by the control-height rule (typography.line_height_multiplier as the line height; the stated height at a text scale of 1 or less, a minimum with an automatic height above 1), the padding sides list.row(NONE) states, each with the margin list.highlight(NONE) states on that side, and list.item_label(NONE)'s font including its colour -- upstream labels the row with foreground before applying it (list/list_item.rs, ListItem::render)",
    ),
    (
        "list_item_selected",
        "list.item_label(SELECTED).color on a selected ListItem's text, over the foreground upstream sets on every row before the refinement -- or geometry::list_item's list.item_label(NONE) colour: while list.active_highlight is on, gpui-component's default, upstream marks a selected row by its fill alone, painted after the refinement; with it off, it letters the row accent_foreground on accent after the refinement, so this colour does not reach it; and it mutes a row that is not selectable after the refinement too (list/list_item.rs, ListItem::render)",
    ),
    (
        "table",
        "list.item_label(NONE)'s family, size, weight and style, and typography.line_height_multiplier as the line height, on the table root (table/table.rs, Table::render: text_sm then refine_style)",
    ),
    (
        "data_table_size",
        "list.row(NONE).min_size[1] as Size::Size, which table_row_height returns verbatim, or upstream's Medium 32px where the theme states none (sizing.rs, table_row_height); a Size::Size cell sets no text size and inherits the container's, which geometry::table gives list.item_label(NONE), where a Medium cell is text_sm (sizing.rs, table_cell_size); above a text scale of 1 at least list.item_label(NONE)'s scaled line box at typography.line_height_multiplier, upstream's own cell padding (sizing.rs, table_cell_padding) and the row's 1px bottom border, which upstream draws inside the row (table/state.rs, border_b_1), so the row holds its text",
    ),
    (
        "list_header_height",
        "list.header(NONE).min_size[1], the height of a table's header row, which DataTable::header_row_height takes (table/data_table.rs, DataTable::header_row_height); where the theme states none, nothing is set and the header keeps the body rows' height (table/state.rs, header_row_height); above a text scale of 1 at least list.item_label(NONE)'s scaled line box at typography.line_height_multiplier, upstream's own cell padding and the header row's 1px bottom border (table/state.rs, border_b_1): a Size::Size header cell sets no text size and inherits the container's, which geometry::table gives list.item_label(NONE) (sizing.rs, table_cell_size)",
    ),
    (
        "data_table_bordered",
        "whether list.container(NONE).stroke states a line, which DataTable::bordered takes: where it states none the DataTable draws none, its corners and its header's square (table/data_table.rs, DataTable::bordered; table/state.rs, header_corner_radius); where it states one the line and the corners are gpui-component's, which no caller changes",
    ),
    (
        "input",
        "input.field(NONE).min_size[1], or the line, the vertical padding and the stroke the theme states where they come to more, by the control-height rule (the text's stated line as the line height, else typography.line_height_multiplier; that height at a text scale of 1 or less, a minimum with an automatic height above 1; upstream's height where the theme states none), the padding sides input.field(NONE) states -- which reach the field, because upstream pads it before the refinement (input/input.rs, Input::render: input_px then refine_style) --, its corner radius and stroke width, and input.text(NONE)'s font including its colour -- the root sets foreground before the refinement and the editor paints the field's text in the root's, so foreground without it (gpui-component/input/input.rs:991, text_color; gpui-base/input/base/element.rs, prepaint)",
    ),
    (
        "input_height",
        "input.field(NONE).min_size[1], or the line, the vertical padding and the stroke the theme states where they come to more, by the control-height rule geometry::input applies (the text's stated line as the line height, else typography.line_height_multiplier; that height at a text scale of 1 or less, a minimum with an automatic height above 1), and nothing else of geometry::input",
    ),
    (
        "input_fill",
        "input.field(NONE).fill, or for a disabled field input.field(DISABLED).fill (the fill at rest where no rule states one for the state) and input.text(DISABLED).color, which the editor halves the alpha of as it does any disabled field's text (gpui-base/input/base/element.rs, prepaint), faded by input.disabled_opacity, the text with an opaque fill as one, over upstream's fill -- Theme::input_background, the window's background in a light theme and input mixed with transparent in a dark one, at 0.5 when disabled (input/input.rs, Input::render: bg then refine_style) -- which no ThemeColor field can make the platform's",
    ),
    (
        "input_group_button",
        "button.body(NONE).corners alone. gpui-component scales a control's radius with its size, so an in-group button would take radius/2 (input/group.rs, InputGroupButton::render_in_group), where the model records one radius per widget",
    ),
    (
        "text_area",
        "the multi-line field's own padding, the sides text_area.field(NONE) states (docs/platform-facts.md §2.29): the root padded by the rest of each stated side past the Size::Medium editor padding upstream gives a Textarea in render (input/input.rs, Input::render), none below it, an unstated side upstream's; text_area.field(NONE)'s corner radius and stroke width, and input.text(NONE)'s font including its colour at typography.line_height_multiplier; no height: the rows its state holds size it",
    ),
    (
        "text_area_xsmall",
        "geometry::text_area's refinement for a Textarea sized Size::XSmall, as widgets::TextField::area sizes it: the root padded by the rest of each side text_area.field(NONE) states past that size's editor padding, 4 across and 0 down (sizing.rs, input_px and input_py), none below it, an unstated side upstream's; text_area.field(NONE)'s corner radius and stroke width, and input.text(NONE)'s font including its colour at typography.line_height_multiplier; no height: the rows its state holds size it",
    ),
    (
        "checkbox",
        "checkbox.label_gap, checkbox.label(NONE)'s family, size, weight and style but not its colour, and typography.line_height_multiplier as the line height on the row, over upstream's relative(1.); the label column sets its own relative(1.25) (gpui-component/checkbox.rs, RenderOnce for Checkbox)",
    ),
    (
        "radio",
        "checkbox.label_gap, and checkbox.label(NONE)'s font including its colour, which the label takes because upstream sets foreground on the row and mutes the label child instead (platform-facts §2.5: radio metrics are the checkbox's), and typography.line_height_multiplier as the line height on the row, over upstream's relative(1.); the label column sets its own relative(1.25) (gpui-component/radio.rs, RenderOnce for Radio)",
    ),
    (
        "select",
        "combo_box.field(NONE).min_size[1], or the line, the vertical padding and the stroke the theme states where they come to more, by the control-height rule (the label's stated line as the line height, else typography.line_height_multiplier; that height itself at a text scale of 1 or less, and a minimum with an automatic height above 1; upstream's height where the theme states none), combo_box.field(NONE).min_size[0] as the least width, the padding sides combo_box.field(NONE) states -- but not the right side where combo_box.arrow_area_width is stated: the platform measures it to an arrow column the trigger does not have, its caret sitting inside the padded row, so upstream's own right padding stands --, its corner radius and stroke width, and combo_box.label(NONE)'s font -- and, unlike geometry::combobox, its colour as well (native-theme-gpui/mapping/geometry.rs, select)",
    ),
    (
        "combobox",
        "combo_box.field(NONE).min_size[1], or the line, the vertical padding and the stroke the theme states where they come to more, by the control-height rule (the label's stated line as the line height, else typography.line_height_multiplier; that height itself at a text scale of 1 or less, and a minimum with an automatic height above 1; upstream's height where the theme states none), combo_box.field(NONE).min_size[0] as the least width, the padding sides combo_box.field(NONE) states -- but not the right side where combo_box.arrow_area_width is stated: the platform measures it to an arrow column the trigger does not have, its caret sitting inside the padded row, so upstream's own right padding stands --, its corner radius and stroke width, and combo_box.label(NONE)'s family, size, weight and style but not its colour (native-theme-gpui/mapping/geometry.rs, combobox)",
    ),
    (
        "combo_box_fill",
        "combo_box.field(NONE).fill, or for a disabled trigger combo_box.field(DISABLED).fill (the fill at rest where no rule states one for the state) and combo_box.label(DISABLED).color, faded by combo_box.disabled_opacity in place of upstream's own half fade, the text with an opaque fill as one, over upstream's fill -- Theme::input_background, and input mixed with transparent when disabled (input/input.rs, input_style; gpui-component/select.rs, Select::render; gpui-component/combobox.rs, Combobox::render) -- which no ThemeColor field can make the platform's. The disabled text reaches a Combobox's selected text and not a Select's title, which mutes itself (select.rs, SelectState::display_title)",
    ),
];

/// `w` with the refinement a builder of
/// `native_theme_gpui::geometry` gives for the installed 0.8.0 theme,
/// and `info` given `build`'s geometry line; `name` is `build`'s name, which
/// `native_info_names_the_builder_it_applies` holds to it. Where the theme states no value
/// gpui can take at a home the builder reads (unstated, or in a form gpui
/// cannot draw), the widget keeps upstream's geometry and `info` names that
/// home (0.8.0 spec §10, rule 0); before `apply` ran it names no builder.
pub fn native_info<W: Styled>(
    w: W,
    cx: &App,
    build: impl FnOnce(&native_theme::ResolvedTheme) -> Mapped<StyleRefinement>,
    name: &'static str,
    info: &mut WidgetInfo,
) -> W {
    refined(w, native_value(cx, build, name, info).as_ref())
}

/// What [`native_info`] applies, for a builder of any value (a size, a
/// refinement): the value `build` gives for the installed 0.8.0 theme, and
/// `info` given `build`'s geometry line; where the theme leaves a value the
/// builder needs without a value gpui can take, `None`, so the widget keeps
/// upstream's, and `info` says at which home (0.8.0 spec §10, rule 0); `None` before
/// `apply` ran, naming no builder.
pub fn native_value<T>(
    cx: &App,
    build: impl FnOnce(&native_theme::ResolvedTheme) -> Mapped<T>,
    name: &'static str,
    info: &mut WidgetInfo,
) -> Option<T> {
    built(cx, build, name).record(info)
}

/// The value `build`, a builder of `native_theme_gpui::geometry`
/// named `name`, gives for the installed 0.8.0 theme, evaluated once for a
/// widget that reads it before its info is made and records it there after
/// ([`Built::record`]).
pub fn built<T>(
    cx: &App,
    build: impl FnOnce(&native_theme::ResolvedTheme) -> Mapped<T>,
    name: &'static str,
) -> Built<T> {
    Built {
        built: value(cx, build),
        name,
    }
}

/// A builder's value as [`built`] evaluated it: `None` before `apply`
/// ran.
pub struct Built<T> {
    built: Option<Mapped<T>>,
    name: &'static str,
}

impl<T> Built<T> {
    /// The value, `None` where the theme leaves a value the builder needs
    /// without a value gpui can take, and before `apply` ran.
    pub fn value(&self) -> Option<&T> {
        self.built.as_ref().and_then(|built| built.as_ref().ok())
    }

    /// Whether the builder applies: a theme is installed and states every
    /// value it reads.
    pub fn applies(&self) -> bool {
        self.value().is_some()
    }

    /// What [`native_value`] applies: the value, and `info` given the
    /// builder's geometry line; where the theme leaves a value the builder
    /// needs without a value gpui can take, `None`, and `info` says at which
    /// home (0.8.0 spec §10, rule 0); `None` before `apply` ran, naming no builder.
    pub fn record(self, info: &mut WidgetInfo) -> Option<T> {
        match self.built {
            Some(Ok(value)) => {
                *info = std::mem::take(info).geometry(self.name);
                Some(value)
            }
            Some(Err(unstated)) => {
                *info = std::mem::take(info).unmapped(self.name, unstated);
                None
            }
            None => None,
        }
    }
}

/// What a Widget Info says of the icons gpui-component builds and draws
/// inside a widget on its own, `icons` naming them and where upstream draws
/// them. gpui-component draws each by its asset path, which it hands to the
/// application's icon resolver first (gpui-component icon.rs,
/// `set_icon_resolver`, `resolve_icon_path`); the showcase installs the
/// connector's widget icons there (`ShowcaseWidgetIcons`), which serve the
/// chosen icon theme where they can and say what they serve on the Icons
/// page. Without `svg-rasterize` there are no widget icons, and each is
/// gpui-component's own.
#[cfg(feature = "svg-rasterize")]
pub fn own_icons(icons: &str) -> String {
    let essential = native_theme_gpui::icons::ESSENTIAL_ICONS.len();
    format!(
        "{icons}: drawn by gpui-component inside the widget, each by its asset path, which it first hands to the application's icon resolver (gpui-component/icon.rs, resolve_icon_path). The showcase installs the connector's widget icons there (native-theme-gpui/icons/widget.rs, WidgetIcons): under an icon set that has the {essential} glyphs nearly every window needs, these are the chosen set's icons, looked up by name (a system's for 16 px, its Inbox for 48) and drawn in one colour, and one the set lacks is not drawn; under gpui-component's built-in Lucide and under a set that lacks one of the {essential} they are gpui-component's own, and so is the filled star under Lucide. The Icons page reports which holds"
    )
}

/// [`own_icons`] in a build without `svg-rasterize`.
#[cfg(not(feature = "svg-rasterize"))]
pub fn own_icons(icons: &str) -> String {
    format!(
        "{icons}: drawn by gpui-component inside the widget, each by its asset path, which it first hands to the application's icon resolver (gpui-component/icon.rs, resolve_icon_path). This build has no widget icons (feature svg-rasterize), so the showcase sets no resolver and each path draws gpui-component's own icon, whichever icon theme is chosen"
    )
}

/// `info` with the note, where the 0.8.0 theme states a focus ring of its
/// own for `part`, a part gpui-component draws, at `home` (0.8.0 spec §2,
/// `FocusIndicator`: `PartStyle.focus`), that it is not mapped:
/// gpui-component draws its own ring round the widget, from `ThemeColor`
/// ring, the global ring's colour, and takes no ring of a part's
/// (gpui-component/styled.rs:313-318, focus_ring_style; :388-448,
/// focus_style), so the part's own is drawn nowhere (0.8.0 spec §10, rule 0).
/// Where `keyboard_only`, the widget is one of gpui-component's that draw
/// their ring only while the last input was the keyboard (a `Button`,
/// `Toggle`, `Checkbox`, `Radio` or `Switch`), and the note says so
/// (gpui-component/styled.rs, is_focus_visible). `info` as it is where the
/// part states none.
pub fn own_ring_not_drawn(
    info: WidgetInfo,
    part: &native_theme::PartStyle,
    home: &str,
    keyboard_only: bool,
) -> WidgetInfo {
    let when = if keyboard_only {
        ", only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)"
    } else {
        ""
    };
    own_focus_not_drawn(
        info,
        part,
        home,
        &format!(
            "which gpui cannot hand to gpui-component: the widget draws its own ring, ThemeColor ring 3px wide at alpha 0.5, the global ring's colour (gpui-component/styled.rs:313-318, focus_ring_style; :395-455, focus_style){when}"
        ),
    )
}

/// `info` with the note, where the 0.8.0 theme states a focus ring of its
/// own for `part` at `home`, that it is not mapped: `drawn` says why it is
/// not handed on and what is drawn for the focus in its place, with its
/// citation, so the
/// part's own is drawn nowhere (0.8.0 spec §10, rule 0). `info` as it is
/// where the part states none.
pub fn own_focus_not_drawn(
    info: WidgetInfo,
    part: &native_theme::PartStyle,
    home: &str,
    drawn: &str,
) -> WidgetInfo {
    if !part.stated.contains(native_theme::PartStated::FOCUS) {
        return info;
    }
    info.config(
        "focus ring",
        format!(
            "not mapped: the theme states {home}, a focus ring of the part's own: {drawn}, so the part's own ring is drawn nowhere (0.8.0 spec §10, rule 0)"
        ),
    )
}

/// A colour of the installed 0.8.0 theme as gpui paints it, each channel
/// clamped to [0, 1] as the connector converts one (native-theme-gpui
/// colors.rs, `channels_to_hsla`): the value of a claim on a global colour
/// (`colors.focus_ring`) that a theme-drawn widget paints, or that the
/// showcase hands a widget itself (`separator.color`).
pub fn stated(color: native_theme::Color) -> Hsla {
    Hsla::from(gpui::Rgba {
        r: color.r.clamp(0., 1.),
        g: color.g.clamp(0., 1.),
        b: color.b.clamp(0., 1.),
        a: color.a.clamp(0., 1.),
    })
}

/// A size in logical pixels to two decimals, trailing zeros dropped: a rem
/// multiple of a 14.666667px font_size (adwaita's 11 pt at 96 DPI) prints as
/// what it is to the eye, not as float noise.
pub fn px_text(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// What a line's text adds where its sides are drawn in `colours` of their
/// own, top, right, bottom, left (a look's `border_colors`); nothing where
/// one colour is every side's.
#[cfg(feature = "widgets")]
pub fn side_colours_text(colours: Option<[Hsla; 4]>) -> String {
    match colours.map(|sides| sides.map(as_rgba)) {
        Some([top, right, bottom, left]) => format!(
            ", each side in its own colour: {top} at the top, {right} at the right, {bottom} at the bottom, {left} at the left"
        ),
        None => String::new(),
    }
}

/// An icon's colour where a rule states it for the queried state, as
/// [`icon_color_of`] reads it; `None` where none does and the colour at
/// rest stays.
#[cfg(feature = "widgets")]
pub fn state_icon_color_of(icon: &native_theme::IconStyle) -> Option<Hsla> {
    icon.from_state
        .contains(native_theme::IconStated::COLOR)
        .then(|| stated(icon.color))
}

/// An icon's colour of the installed 0.8.0 theme as gpui paints it
/// ([`stated`]), `None` where the theme states none and the widget
/// keeps the toolkit's own (0.8.0 spec §10, rule 0).
#[cfg(feature = "widgets")]
pub fn icon_color_of(icon: &native_theme::IconStyle) -> Option<Hsla> {
    icon.stated
        .contains(native_theme::IconStated::COLOR)
        .then(|| stated(icon.color))
}

/// Whether a theme-drawn widget draws `part`, read at `home`, with its text
/// in `label`, read at `text`: the theme states the part, in a form gpui can
/// draw, and the text's colour and font. Where it does not, gpui-component's
/// own widget stands in.
#[cfg(feature = "widgets")]
pub fn part_drawn(
    part: &native_theme::PartStyle,
    home: &'static str,
    label: &native_theme::TextStyle,
    text: &'static str,
) -> bool {
    !part.stated.is_empty()
        && native_theme_gpui::widgets::PartFrame::new(part, home).is_ok()
        && native_theme_gpui::text_color_of(label).is_some()
        && native_theme_gpui::label_font_unmapped(label, text).is_none()
}

/// The line box of a font line where a theme-drawn widget's label draws the
/// font (native-theme-gpui/widgets/mod.rs, `LabelFont::of`) or a 0.8.0
/// builder sets it; text the showcase letters itself takes
/// [`typography::line_box_text`].
pub const LINE_AT_THE_MULTIPLIER: &str = "at typography.line_height_multiplier";

/// A font of the installed 0.8.0 theme for its info's font line: the family
/// as `status::family_label` names what gpui is asked for, the size the
/// theme's text scale has already scaled, the weight, the slant where it is
/// not upright, then `line`, how its line box is set
/// ([`LINE_AT_THE_MULTIPLIER`] or [`typography::line_box_text`]).
pub fn drawn_font(text: &native_theme::TextStyle, line: &str) -> String {
    let drawn = native_theme_gpui::font_family(&text.family);
    let style = match text.style {
        native_theme::FontStyle::Italic => ", italic",
        native_theme::FontStyle::Oblique => ", oblique",
        _ => "",
    };
    format!(
        "{}, {}px, weight {}{style}, {line}",
        native_theme_showcase_support::status::family_label(&text.family, Some(&drawn)),
        px_text(text.size_px),
        text.weight
    )
}

/// A rem multiple of the showcase's own as the window lays it out: its size
/// in logical pixels at gpui-component's rem, which is `Theme::font_size`
/// (gpui-component 0.10.0 `root.rs:725`), then the multiple itself.
pub fn rems_text(r: Rems, t: &Theme) -> String {
    format!(
        "{}px ({} rem of the {}px font_size)",
        px_text(r.0 * t.font_size.as_f32()),
        px_text(r.0),
        px_text(t.font_size.as_f32())
    )
}

/// An opacity as a percentage, the way `px_text` prints a size: the prose
/// derived from the value, so it cannot say another.
pub fn percent_text(opacity: f32) -> String {
    format!("{}%", px_text(opacity * 100.))
}

/// `c` as native-theme's `Color` of its 8-bit channels
/// ([`Color::to_srgb8`](native_theme::Color::to_srgb8)), whose
/// `Display` is the colour text the showcase prints, as a theme colour
/// prints: `#rrggbb`, or `#rrggbbaa` where the alpha's byte is not 255 -- a
/// colour painted at 80% printed without its alpha would claim a fill the
/// widget never paints.
pub fn as_rgba(c: Hsla) -> native_theme::Color {
    let c = gpui::Rgba::from(c);
    let [r, g, b, a] = native_theme::Color::new(c.r, c.g, c.b, c.a).to_srgb8();
    native_theme::Color::from_srgb8(r, g, b, a)
}
