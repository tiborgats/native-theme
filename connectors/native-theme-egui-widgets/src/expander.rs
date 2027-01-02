//! [`Expander`]: a disclosure header and the body it reveals, laid out as `expander.*` states.

use native_theme_egui::convert::{to_margin, u8_from_f32_saturating};
use native_theme_egui::egui;
use native_theme_egui::egui::epaint::RectShape;
use native_theme_egui::native_theme::{
    ArrowSide as NtArrowSide, ButtonInteraction, Direction, IconStated, PartStated,
    ResolvedTheme as NtResolvedTheme, StyleQuery, TextStated, WidgetState,
};
use native_theme_egui::{NativeThemeUiExt as _, Note, Role, ThemeAtlas};
use native_theme_egui::{disabled_label, padding_of, stroke_color_over, text_color_of};

use crate::marks::Arrow;
use crate::parts::Parts;
use crate::{
    fade, focus_line, keys, layers, look, marks, part_boxes, reads, scope, small_parts, text,
};

/// egui's own arrow is a triangle three quarters of its icon box
/// (`egui/src/containers/collapsing_header.rs:341`): the share, egui's own.
pub(crate) const EGUI_ARROW_SHARE: f32 = 0.75;

/// How far the arrow is turned from pointing down, in radians clockwise, at `openness` (0
/// closed, 1 open): before the title a quarter turn from the title to down, egui's own turn
/// (`egui/src/containers/collapsing_header.rs`, `paint_default_icon`), the closed arrow pointing
/// at the title, right, and in a header mirrored from right to left (`rtl`), where the title
/// lies left of the arrow, left, as KCollapsibleGroupBox's closed arrow points from right to
/// left (kde-more.md K742); after the title
/// (`trailing`) half a turn from down to up, as libadwaita's and WinUI's trailing chevrons
/// turn.
pub(crate) fn turn(openness: f32, trailing: bool, rtl: bool) -> f32 {
    use std::f32::consts::{FRAC_PI_2, PI};
    let open = openness.clamp(0.0, 1.0);
    if trailing {
        open * PI
    } else if rtl {
        (1.0 - open) * FRAC_PI_2
    } else {
        (open - 1.0) * FRAC_PI_2
    }
}

/// The icon painter of egui's own header ([`own`]): the expander's [`Arrow`] in a `size` square
/// in the middle of the box egui hands it, turned by the openness before the title ([`turn`]) as egui turns its own, from
/// right to down in both directions: egui does not mirror its header, and the arrow follows the
/// header it stands in. In its colour in the header's state ([`arrow_color`]), else
/// the header's state's `fg_stroke`, the colour egui paints its own arrow in
/// (`paint_default_icon`), at the resting one's width in every state. Owns its values, so it is
/// `'static` as `CollapsingHeader::icon` requires.
fn arrow_icon(arrow: Arrow, size: f32) -> impl Fn(&mut egui::Ui, f32, &egui::Response) + 'static {
    move |ui: &mut egui::Ui, openness: f32, response: &egui::Response| {
        let mut stroke = egui::Stroke::new(
            ui.visuals().widgets.inactive.fg_stroke.width,
            ui.style().interact(response).fg_stroke.color,
        );
        if let Some(r) = ThemeAtlas::from_ctx(ui.ctx())
            .as_ref()
            .and_then(|atlas| atlas.resolved(ui.ctx()))
        {
            // the state egui keeps under the header's id, from the header's first pass on
            let open = egui::collapsing_header::CollapsingState::load(ui.ctx(), response.id)
                .map_or(openness > 0.0, |state| state.is_open());
            stroke.color = arrow_color(ui, (response, open), r, stroke.color);
        }
        let shape = arrow.shape(
            ui.ctx(),
            egui::Rect::from_center_size(response.rect.center(), egui::Vec2::splat(size)),
            turn(openness, false, false),
            stroke,
        );
        ui.painter().add(shape);
    }
}

/// An expander: a disclosure header that shows or hides the body under it, in
/// the `Role::Expander` scope (`expander`).
///
/// **Tier P.** egui's `CollapsingHeader` shares one `Spacing::indent` for
/// arrow offset, title offset, and body indent, always places the arrow before
/// the title, and frames only the header. When the theme states any of
/// `expander.arrow_side`, `expander.arrow_gap`, `expander.content_indent`,
/// `expander.content` or `expander.frame_enabled`, this widget lays out the expander directly:
///
/// * **Header:** spans the available `Ui` width, padded by `expander.header(NONE)`'s
///   padding (the scope's `button_padding` on a side left unstated), filled with
///   `expander.header`'s fill, at rest too where the theme states one. At a text
///   scale of 1 or less it is the scope's stated header height exactly, its
///   title one line, cut short with an
///   ellipsis and shown whole on hover; above 1 the title wraps, and the header
///   is the tallest of the stated height, the title's line box
///   (`expander.header_label(NONE)`'s line height, else its size times
///   `typography.line_height_multiplier`, rounded up) and the wrapped title,
///   each with the padding above and below.
/// * **Arrow:** `expander.arrow(NONE)`'s size, colour and stroke width (egui's
///   `icon_width_inner`, the state's text colour and the resting `fg_stroke` width where
///   unstated), the theme's `marks.arrow` ([`crate::marks::shape`]), else the
///   drop-down's chevron; never egui's triangle, which no preset's platform
///   draws. Its colour follows the header's state, `OPEN` while the expander is
///   open, by the fades the arrow states. Before the title it turns from the title to down as the body
///   opens, egui's own turn; after it (`arrow_side` trailing) from down to up,
///   as libadwaita's and WinUI's trailing chevrons turn.
/// * **Right to left** (`context.direction`): the header is mirrored, as
///   KCollapsibleGroupBox's is: a leading arrow at the right end, the title
///   `arrow_gap` left of it, the closed arrow pointing left, at the title; a
///   trailing arrow at the left end. The body keeps its indent at the left, as
///   KCollapsibleGroupBox's contents margin does.
/// * **Spacing and indent:** `expander.arrow_gap` between the arrow and the
///   title (`Spacing::icon_spacing` where unstated); the body
///   `expander.content_indent` in (`Spacing::indent` where unstated), with no
///   guide line. Where `expander.content` states a padding the body stands in that in place of
///   the indent, straight under the header.
/// * **Content:** `expander.content`'s fill from the header's foot to the frame's line, in the
///   frame's lower corners, while the body shows.
/// * **Container frame:** where `expander.frame_enabled` is `true`, one frame
///   holds the header and the body, filled with `expander.container(NONE)`'s
///   fill, outlined in its stroke colour (composited over that fill where the
///   stroke lies inside; the scope's where unstated) at the scope's
///   `noninteractive` stroke width and corner radius, with its shadows: the
///   outer layers under it, the inner ones over its fill
///   ([`native_theme_egui::shadow_shape`]); where it is `false` or unstated
///   there is none. The header's outer layers (`expander.header` in its state)
///   lie under the header; its inner ones are not drawn, as the title lies on
///   the header's fill (noted when the atlas is built).
/// * **Focus line:** where `expander.header` states its focus as a line under the title
///   (`FocusKind::Underline`), it lies under the body, cut to the expander's box: a closed
///   expander shows none of a line below its header.
/// * **Keys:** egui's, but for WinUI's under `button.interaction` `WinUiButton`, where Space and
///   Enter toggle it on their release; Tab goes past the header where `button.takes_tab` is
///   `false`.
/// * **Disabled:** frame, header, title and arrow are asked with `DISABLED`; a title no rule for
///   it colours and no opacity dims is in `colors.disabled_text`
///   (`native_theme_egui::disabled_label`).
///
/// Where the theme states none of those four fields, or with no atlas
/// installed, it is egui's own `CollapsingHeader` (in the expander scope with
/// the arrow above as its icon where an atlas is installed): one line
/// of title, never wrapped, and no frame. egui 0.38 builds that stock header
/// from atoms with the same geometry, which the source test
/// `the_painted_widgets_are_still_needed` checks. Either way the open state
/// lives in egui's `CollapsingState` under the header's id, so it animates and
/// persists as egui's does, and the body is drawn in the style the expander is
/// shown in, not in the header's `Role::Expander` cell.
#[must_use = "You should call .show()"]
pub struct Expander {
    title: egui::WidgetText,
    id_salt: egui::IdSalt,
    default_open: bool,
    open: Option<bool>,
    enabled: bool,
}

/// What [`Expander::show`] returns: the header's response, and the body's value where the
/// body was shown.
#[non_exhaustive]
pub struct ExpanderResponse<R> {
    /// The header's response: `clicked()` on the frame it toggles the body.
    pub header_response: egui::Response,
    /// What the body closure returned, where the body is (partly) open.
    pub body_returned: Option<R>,
}

/// The colours a painted expander's frame reads of a theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `expander.container`'s stroke colour: the frame, composited over [`Self::fill`] by the
    /// stroke's alignment; the scope's `noninteractive` stroke colour where unstated.
    pub(crate) frame: Option<egui::Color32>,
    /// `expander.container`'s fill: the frame's under header and body; none where
    /// unstated, as egui's own `CollapsingHeader` has no frame to fill.
    pub(crate) fill: Option<egui::Color32>,
}

impl Look {
    /// The colours of an expander of a 0.8.0 theme in `state`, `NONE` or `DISABLED`:
    /// `expander.container`'s fill and stroke colour, where stated. The frame is that
    /// colour, not the scope's `noninteractive` stroke, composited over the frame's own fill
    /// (`native_theme_egui::stroke_color_over`): epaint fills a rectangle inside its
    /// stroke, so a translucent stroke the theme lays inside the part over the fill is drawn
    /// as that composite, and one over no fill as stated.
    pub(crate) fn of(r: &NtResolvedTheme, state: WidgetState) -> Self {
        let container = r.expander.container(state);
        let fill = reads::fill(&container, "expander.container(NONE).fill", &mut Vec::new());
        Self {
            frame: reads::stroke_color_of(&container)
                .map(|colour| stroke_color_over(&container, colour, fill)),
            fill,
        }
    }
}

/// The fills the expander reads of the theme `r` that egui cannot paint, read as unstated
/// ([`reads::fill`]): its frame's and its header's at rest, and both where a rule states them
/// for `DISABLED`; the header's hovered and pressed ones are the connector's to note.
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let e = &r.expander;
    let rest = WidgetState::NONE;
    let _ = reads::fill(
        &e.container(rest),
        "expander.container(NONE).fill",
        unmapped,
    );
    let _ = reads::fill(&e.header(rest), "expander.header(NONE).fill", unmapped);
    let _ = reads::fill(&e.content(rest), "expander.content(NONE).fill", unmapped);
    for (part, home) in [
        (
            e.content(WidgetState::DISABLED),
            "expander.content(DISABLED).fill",
        ),
        (
            e.container(WidgetState::DISABLED),
            "expander.container(DISABLED).fill",
        ),
        (
            e.header(WidgetState::DISABLED),
            "expander.header(DISABLED).fill",
        ),
    ] {
        if part.from_state.contains(PartStated::FILL) {
            let _ = reads::fill(&part, home, unmapped);
        }
    }
}

/// What an expander's layout reads of a theme, each `None` where the theme
/// states none and egui's own stays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Layout {
    /// `expander.arrow_side`: whether the arrow lies after the title.
    pub(crate) trailing: Option<bool>,
    /// `expander.arrow_gap`.
    pub(crate) arrow_gap: Option<f32>,
    /// `expander.content_indent`.
    pub(crate) content_indent: Option<f32>,
    /// Whether `expander.content(NONE)` states a fill or a padding.
    pub(crate) content: bool,
    /// `expander.frame_enabled`.
    pub(crate) frame_enabled: Option<bool>,
    /// `expander.header(NONE)`'s padding.
    pub(crate) padding: Padding,
    /// `expander.arrow(NONE)`'s size: the arrow's box.
    pub(crate) arrow_size: Option<f32>,
    /// `expander.arrow_button(NONE)`'s size: the box round the arrow, `None` where it states
    /// no width or no height and the arrow stands alone.
    pub(crate) button: Option<egui::Vec2>,
    /// `expander.arrow_button(NONE)`'s margin at the left and at the right: its distance from
    /// the header's edge, in place of the header's padding there.
    pub(crate) button_margin: (Option<f32>, Option<f32>),
    /// The header's line box above a text scale of 1 ([`line()`]).
    pub(crate) line: Option<f32>,
    /// Whether the theme is resolved for right-to-left reading (`context.direction`): the
    /// header we lay out is mirrored, and the closed arrow before the title points left
    /// ([`turn`]).
    pub(crate) rtl: bool,
}

/// A part's padding, each side where stated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Padding {
    pub(crate) top: Option<f32>,
    pub(crate) right: Option<f32>,
    pub(crate) bottom: Option<f32>,
    pub(crate) left: Option<f32>,
}

impl Layout {
    /// The layout of an expander of a 0.8.0 theme: `expander.arrow_side`, `arrow_gap`,
    /// `content_indent` and `frame_enabled`, `expander.header(NONE)`'s padding and
    /// `expander.arrow(NONE)`'s size, and the line box ([`line()`]).
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        let e = &r.expander;
        let arrow = e.arrow(WidgetState::NONE);
        let [top, right, bottom, left] = padding_of(&e.header(WidgetState::NONE));
        let button = e.arrow_button(WidgetState::NONE);
        let content = e.content(WidgetState::NONE);
        let [width, height] = small_parts::size(&button);
        let [_, button_right, _, button_left] = small_parts::margin(&button);
        Self {
            button: width
                .zip(height)
                .map(|(width, height)| egui::vec2(width, height)),
            button_margin: (button_left, button_right),
            trailing: e.arrow_side.map(|side| side == NtArrowSide::Trailing),
            arrow_gap: e.arrow_gap,
            content_indent: e.content_indent,
            content: small_parts::fill(&content).is_some()
                || padding_of(&content).iter().any(Option::is_some),
            frame_enabled: e.frame_enabled,
            padding: Padding {
                top,
                right,
                bottom,
                left,
            },
            arrow_size: arrow
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow.size),
            line: line(r),
            rtl: r.context.direction == Direction::Rtl,
        }
    }

    /// Whether the theme states any of the six the crate lays out itself: the arrow's side,
    /// its gap, the box round it, the body's indent, its own box and the frame.
    pub(crate) fn lays_out(&self) -> bool {
        self.trailing.is_some()
            || self.content
            || self.button.is_some()
            || self.arrow_gap.is_some()
            || self.content_indent.is_some()
            || self.frame_enabled.is_some()
    }
}

impl Expander {
    /// An expander titled `title`, closed at first, its id salted by the title's text.
    pub fn new(title: impl Into<egui::WidgetText>) -> Self {
        let title = title.into();
        Self {
            id_salt: egui::IdSalt::new(title.text()),
            title,
            default_open: false,
            open: None,
            enabled: true,
        }
    }

    /// Salt the expander's id with `salt` in place of the title, as
    /// `CollapsingHeader::id_salt`.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = egui::IdSalt::new(salt);
        self
    }

    /// Whether the body is open the first time the expander is shown.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// `Some(true)` opens the body in this pass, or keeps it open, `Some(false)` closes it, or
    /// keeps it closed, whatever the pointer does; `None`, the default, leaves it to the
    /// header's clicks: as `CollapsingHeader::open`. The header's response is marked changed
    /// in the pass that opens or closes it.
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Where `false`, the expander is disabled: the header cannot be clicked and is drawn in
    /// the expander scope's `Disabled` variant, as `CollapsingHeader::enabled` greys the header
    /// out by `Ui::disable`; the body, in the caller's style, is disabled through the `Ui` and
    /// faded by that `Disabled` cell's `disabled_alpha` (`scope::open`).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show the header and, where open, the body `add_body` fills.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add_body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> ExpanderResponse<R> {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(atlas) = atlas else {
            return own(ui, self, Within::NoAtlas, None, add_body).0;
        };
        let enabled = self.enabled;
        // The body is drawn in the style the expander is shown in, not in the header's cell,
        // which `native_scope` puts in place of the whole style: a widget in the body is the
        // caller's. The disabled state lives on the `Ui`, so the body keeps it.
        // `native_set_style_with_ring` also records the body's own radius for the focus ring, so
        // a widget focused in it is ringed at the caller's corners, not at the expander scope's.
        let outer = std::sync::Arc::clone(ui.style());
        let add_body = move |ui: &mut egui::Ui| {
            ui.native_set_style_with_ring(outer);
            add_body(ui)
        };
        let read = atlas.resolved(ui.ctx()).map(|r| (Layout::of(r), r));
        // An atlas with no theme for the scheme: the role's cell, egui's own header in it.
        let Some((layout, model)) = read else {
            return scope::open_in_line(ui, Role::Expander, enabled, |ui| {
                own(ui, self, Within::Scope(None), None, add_body)
            });
        };
        if !layout.lays_out() {
            return scope::open_in_line(ui, Role::Expander, enabled, |ui| {
                lay_fills(ui, model);
                lay_disabled(ui, model);
                own(ui, self, Within::Scope(Some(model)), layout.line, add_body)
            });
        }
        scope::open_in_line(ui, Role::Expander, enabled, |ui| {
            lay_fills(ui, model);
            lay_disabled(ui, model);
            let look = Look::of(model, view_state(ui));
            // the header over the body in a vertical child, also in a row, as egui lays its own
            // `CollapsingHeader` (`egui-0.38.0/src/containers/collapsing_header.rs`,
            // `CollapsingHeader::show_dyn`)
            ui.vertical(|ui| painted(ui, self, (layout, look, model), add_body))
                .inner
        })
    }
}

/// The header's line box above a text scale of 1, by the rule every stated row height takes
/// (ledger M9-150; the showcases' `rows::scaled_height`, the gpui connector's
/// `geometry::with_height_rule`), of a 0.8.0 theme resolved for a text scale above 1: the
/// title's line box, `expander.header_label(NONE)`'s own `line_height` where the theme states
/// one, else its size times `typography.line_height_multiplier`, each of which holds the text
/// scale already, rounded up. `None` at a text scale of 1 or less, where the stated height is
/// the header's, and where the theme states neither the title's line height nor its size. The
/// egui showcase's `the_expander_header_is_its_stated_height_by_the_row_rule` is its drift gate
/// against `rows::scaled_height`: it holds the header this draws and the ones the showcase
/// grows by that function to one expected height.
fn line(r: &NtResolvedTheme) -> Option<f32> {
    if r.context.text_scale <= 1.0 {
        return None;
    }
    let title = r.expander.header_label(WidgetState::NONE);
    if title.stated.contains(TextStated::LINE_HEIGHT) {
        return Some(title.line_height.ceil());
    }
    title
        .stated
        .contains(TextStated::SIZE_PX)
        .then(|| (title.size_px * r.typography.line_height_multiplier).ceil())
}

/// Where [`own`] draws egui's own header.
enum Within<'a> {
    /// No atlas is installed: the header is disabled by `CollapsingHeader::enabled`.
    NoAtlas,
    /// The expander's scope, which `scope::open` has disabled already where the expander is,
    /// with the theme whose arrow the header draws ([`arrow_icon`]), `None` for an atlas with no
    /// theme for the scheme, whose header keeps egui's own arrow.
    Scope(Option<&'a NtResolvedTheme>),
}

/// egui's own `CollapsingHeader`, with the expander's arrow ([`arrow_icon`]) where a theme is
/// given, egui's triangle where none is; above a text scale of 1 at least `line`, the scaled
/// line box, and its padding above and below it tall; with the header's least width, as egui
/// sizes it.
fn own<R>(
    ui: &mut egui::Ui,
    expander: Expander,
    within: Within<'_>,
    line: Option<f32>,
    add_body: impl FnOnce(&mut egui::Ui) -> R,
) -> (ExpanderResponse<R>, f32) {
    let Expander {
        title,
        id_salt,
        default_open,
        open,
        enabled,
    } = expander;
    // Where egui lays the header out (`egui/src/containers/collapsing_header.rs:512-590`): the
    // title `indent` in, in the button font, centred on the row; the arrow's box
    // `icon_width_inner` square, centred half an indent in, the arrow `EGUI_ARROW_SHARE` of it
    // (`paint_default_icon`, `:336-357`).
    let indent = ui.spacing().indent;
    let arrow = EGUI_ARROW_SHARE * ui.spacing().icon_width_inner;
    let model = match within {
        Within::Scope(r) => r,
        Within::NoAtlas => None,
    };
    let words = model.map(|r| r.expander.header_label(WidgetState::NONE));
    let (extend, font) = (egui::TextWrapMode::Extend, egui::TextStyle::Button);
    let title = text::several(ui, title, words.as_ref(), Some(extend), font);
    let title_size = title
        .clone()
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size();
    // the header's least width, as egui sizes it (`egui-0.38.0/src/containers/
    // collapsing_header.rs`, `CollapsingHeader::begin`): the icon's room to `indent` and the
    // `icon_spacing` after it, the title on one line and the frame's right margin,
    // `button_padding.x` as a whole `Margin`, at least `interact_size.x`
    let spacing = ui.spacing();
    let gap = spacing.icon_spacing;
    let after = f32::from(egui::Margin::from(spacing.button_padding).right);
    let least_width =
        ((indent - gap).max(0.0) + gap + title_size.x + after).max(spacing.interact_size.x);
    // egui pads the title by `button_padding.y` above and below
    // (`egui/src/containers/collapsing_header.rs:531-532`)
    if let Some(line) = line {
        let side = ui.spacing().button_padding.y;
        let least = line + side + side;
        let height = &mut ui.spacing_mut().interact_size.y;
        *height = height.max(least);
    }
    let header = egui::CollapsingHeader::new(title)
        .id_salt(id_salt)
        .default_open(default_open)
        .open(open);
    let line = ui.painter().add(egui::Shape::Noop);
    // In the expander's scope, `scope::open` has disabled the `Ui` already, and a second
    // `Ui::disable` would fade it twice (`egui/src/ui.rs:497-502`).
    let (header, arrow) = match within {
        Within::NoAtlas => (header.enabled(enabled), arrow),
        // the arrow of the size stated, else across the box egui hands its icon
        Within::Scope(Some(r)) => {
            let size = stated_or(Layout::of(r).arrow_size, ui.spacing().icon_width_inner);
            let arrow = Arrow::of(r, &r.expander.arrow(WidgetState::NONE));
            let arrow = arrow.shaped(r.expander.arrow_shape.as_ref());
            (header.icon(arrow_icon(arrow, size)), size)
        }
        Within::Scope(None) => (header, arrow),
    };
    let out = header.show(ui, add_body);
    let rect = out.header_response.rect;
    let mut parts = Parts::default();
    parts.push("header", rect);
    parts.push(
        "arrow",
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 0.5 * indent, rect.center().y),
            egui::Vec2::splat(arrow),
        ),
    );
    parts.push(
        "title",
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + indent, rect.center().y - 0.5 * title_size.y),
            title_size,
        ),
    );
    if let Some(body) = &out.body_response {
        parts.push("body", body.rect);
    }
    if let Some(r) = model
        && let Some(shape) = focus_line(ui, out.header_response.id, r, &parts)
    {
        ui.painter().set(line, shape);
    }
    parts.store(ui.ctx(), out.header_response.id);
    let response = ExpanderResponse {
        header_response: out.header_response,
        body_returned: out.body_returned,
    };
    (response, least_width)
}

/// A stated, finite length; `own` where the theme states none or one that is not finite.
fn stated_or(v: Option<f32>, own: f32) -> f32 {
    v.and_then(scope::length).unwrap_or(own)
}

/// The focus line `expander.header` states under the title (`FocusKind::Underline`) of the
/// expander `id` that painted `parts`, cut to its box: the frame, else the header with the body
/// where it shows, so a closed one shows none of a line that lies below the header.
fn focus_line(
    ui: &egui::Ui,
    id: egui::Id,
    r: &NtResolvedTheme,
    parts: &Parts,
) -> Option<egui::Shape> {
    let (header, title) = (parts.get("header")?, parts.get("title")?);
    let body = parts.get("body").unwrap_or(header);
    let rect = parts.get("frame").unwrap_or_else(|| header.union(body));
    let one_row = 0.5 * title.height() < ui.text_style_height(&egui::TextStyle::Button);
    let label = r.expander.header_label(WidgetState::NONE);
    // one row of a stated line height is centred on the header, where the header lays the
    // title, not on egui's galley, which grows below 1 by egui's rounding of its rows: the line
    // keeps its row at scale 1, floor(s × (y + 22)) in a header 22 high at y (K416)
    let at = if one_row && label.stated.contains(TextStated::LINE_HEIGHT) {
        egui::Rect::from_x_y_ranges(title.x_range(), header.y_range())
    } else {
        title
    };
    let text = focus_line::text_box(&label, at, one_row);
    let part = |state| r.expander.header(state);
    let state = look::pass_state(ui, id);
    focus_line::shape(
        ui,
        id,
        r,
        part,
        state,
        (text, rect.intersect(ui.clip_rect())),
    )
}

/// The expander laid out as `layout` states it, its header's height by its line box
/// ([`line()`]); where `frame_enabled` draws a frame, filled with `look`'s fill and with the
/// layers of `expander.container(NONE)` of `r`, the outer ones under it and the inner ones over
/// its fill; its focus line ([`focus_line()`]) under the body, as KCollapsibleGroupBox paints it
/// before its children; with its least width, the header's ([`header`]) and the frame's sides.
fn painted<R>(
    ui: &mut egui::Ui,
    expander: Expander,
    (layout, look, r): (Layout, Look, &NtResolvedTheme),
    add_body: impl FnOnce(&mut egui::Ui) -> R,
) -> (ExpanderResponse<R>, f32) {
    let container = &r.expander.container(view_state(ui));
    let arrow =
        &Arrow::of(r, &r.expander.arrow(WidgetState::NONE)).shaped(r.expander.arrow_shape.as_ref());
    let Expander {
        title,
        id_salt,
        default_open,
        open,
        enabled: _,
    } = expander;
    let id = ui.make_persistent_id(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let edge = ui.visuals().widgets.noninteractive;
    let framed = layout.frame_enabled == Some(true);
    let frame = if framed {
        let colour = look.frame.unwrap_or(edge.bg_stroke.color);
        // filled only where the theme states a fill, else `Frame::NONE`'s own, as `Frame::group`,
        // the frame it is modelled on, sets none (egui 0.38.0 `containers/frame.rs`,
        // `Frame::NONE`, `Frame::group`)
        let frame = egui::Frame::NONE
            .stroke(egui::Stroke::new(edge.bg_stroke.width, colour))
            .corner_radius(edge.corner_radius);
        match look.fill {
            Some(fill) => frame.fill(fill),
            None => frame,
        }
    } else {
        egui::Frame::NONE
    };
    // the container's own layers (the 0.8.3 spec, E10): the outer ones in the slot taken before
    // the frame takes its own, under it; the inner ones in the slot taken first inside it, over
    // its fill and under the header and the body
    let first = text::next_shape(ui);
    let under = framed.then(|| layers::Slot::take(ui));
    let mut over = None;
    let content = &r.expander.content(view_state(ui));
    let (content_fill, padded) = (
        small_parts::fill(content),
        padding_of(content).iter().any(Option::is_some),
    );
    let mut ground = None;
    let out = frame.show(ui, |ui| {
        over = framed.then(|| layers::Slot::take(ui));
        if padded {
            // the content's box begins at the header's foot
            ui.spacing_mut().item_spacing.y = 0.0;
        }
        let (header, mut parts, least) =
            header(ui, &mut state, id, open, title, (layout, r, arrow));
        ground = content_fill.map(|fill| (ui.painter().add(egui::Shape::Noop), fill));
        let line = ui.painter().add(egui::Shape::Noop);
        let own_indent = ui.spacing().indent;
        let indent = stated_or(layout.content_indent, own_indent);
        let body = state.show_body_unindented(ui, |ui| {
            // `indent` is finite and at least 0 (`stated_or`); the cast saturates at `i8::MAX`,
            // rounded to a whole point as the connector's margins are.
            let inset = if padded {
                to_margin(egui::Margin::ZERO, padding_of(content))
            } else {
                egui::Margin {
                    left: indent.round() as i8,
                    ..egui::Margin::ZERO
                }
            };
            egui::Frame::NONE
                .inner_margin(inset)
                .show(ui, add_body)
                .inner
        });
        if let Some(body) = &body {
            parts.push("body", body.response.rect);
        }
        (header, body.map(|b| b.inner), parts, (line, least))
    });
    let (header_response, body_returned, mut parts, (line, least)) = out.inner;
    let sides = frame.total_margin();
    let least = least + sides.left + sides.right;
    if let Some((slot, fill)) = ground
        && parts.get("body").is_some()
    {
        let mut room = crate::vectors::within(out.response.rect, sides);
        room.min.y = header_response.rect.bottom();
        // the frame's lower corners, inside its line
        let inside = |radius: u8| u8_from_f32_saturating(f32::from(radius) - frame.stroke.width);
        let corners = egui::CornerRadius {
            sw: inside(frame.corner_radius.sw),
            se: inside(frame.corner_radius.se),
            ..egui::CornerRadius::ZERO
        };
        ui.painter()
            .set(slot, RectShape::filled(room, corners, fill));
        parts.push("content", room);
    }
    let drawn = layers::Drawn::framed(out.response.rect, &frame);
    if let Some(under) = under {
        under.fill(ui, container, drawn);
        part_boxes::restate(ui, first, out.response.rect, container);
    }
    if let Some(over) = over {
        over.fill_inner(ui, container, drawn);
    }
    // The frame around header and body, where `frame_enabled` draws one.
    if framed {
        parts.push("frame", out.response.rect);
    }
    if let Some(shape) = focus_line(ui, header_response.id, r, &parts) {
        ui.painter().set(line, shape);
    }
    parts.store(ui.ctx(), header_response.id);
    let response = ExpanderResponse {
        header_response,
        body_returned,
    };
    (response, least)
}

/// The state `expander.container` is asked at in `ui`.
fn view_state(ui: &egui::Ui) -> WidgetState {
    if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    }
}

/// In the expander's scope `ui`, its header's fill: the role's cell holds the hovered and the
/// pressed one where a rule states them, and none at rest. Where the theme fills the resting
/// header (WinUI's card), that fill, and the pointer's states' as the part answers them; in a
/// disabled one `expander.header(DISABLED)`'s.
fn lay_fills(ui: &mut egui::Ui, r: &NtResolvedTheme) {
    let fill = |state| {
        reads::fill_of(&r.expander.header(state), "expander.header.fill")
            .ok()
            .flatten()
    };
    let (enabled, rest) = (ui.is_enabled(), fill(WidgetState::NONE));
    let w = &mut ui.visuals_mut().widgets;
    let set = |entry: &mut egui::style::WidgetVisuals, fill: Option<egui::Color32>| {
        if let Some(fill) = fill {
            (entry.bg_fill, entry.weak_bg_fill) = (fill, fill);
        }
    };
    if !enabled {
        let off = fill(WidgetState::DISABLED);
        set(&mut w.inactive, off);
        set(&mut w.noninteractive, off);
    } else if rest.is_some() {
        set(&mut w.inactive, rest);
        set(&mut w.hovered, fill(WidgetState::HOVER));
        set(&mut w.active, fill(WidgetState::PRESSED));
    }
}

/// In a disabled expander's scope `ui`, its title's colour there, or the theme's disabled text
/// where nothing dims it (`native_theme_egui::disabled_label`): the role has no disabled cell of
/// its own.
fn lay_disabled(ui: &mut egui::Ui, r: &NtResolvedTheme) {
    if ui.is_enabled() {
        return;
    }
    let (alpha, ground) = (ui.visuals().disabled_alpha(), ui.stack().bg_color());
    let off = WidgetState::DISABLED;
    let label = |q: StyleQuery| r.expander.header_label(q);
    let header = |q: StyleQuery| r.expander.header(q);
    let text = reads::state_text_color_of(&label(off.into()))
        .or_else(|| text_color_of(&disabled_label(r, off, alpha, ground, header, label)));
    let w = &mut ui.visuals_mut().widgets;
    for entry in [&mut w.inactive, &mut w.noninteractive] {
        if let Some(text) = text {
            entry.fg_stroke.color = text;
        }
    }
}

/// The colour of the arrow of the header of `response` in its state, `OPEN` while the expander
/// is `open`: `expander.arrow`'s, `own`, the title's, where the theme states none, and beside a
/// title in the theme's disabled text where it states none of a disabled arrow's own.
fn arrow_color(
    ui: &egui::Ui,
    (response, open): (&egui::Response, bool),
    r: &NtResolvedTheme,
    own: egui::Color32,
) -> egui::Color32 {
    let mut state = header_state(ui, r, response);
    if open {
        state |= WidgetState::OPEN;
    }
    let id = response.id.with("arrow");
    let color = marks::color(ui.ctx(), id, r, state, |state| r.expander.arrow(state), own);
    let alpha = ui.visuals().disabled_alpha();
    fade::beside_label(r, state, alpha, own, |q| r.expander.arrow(q)).unwrap_or(color)
}

/// The state the header of `response` is drawn in: `DISABLED`, under the pointer, pressed
/// and focused as egui reports it, a disabled one under the pointer where the theme `r` has it
/// ([`reads::disabled_control_lights`]).
fn header_state(ui: &egui::Ui, r: &NtResolvedTheme, response: &egui::Response) -> WidgetState {
    let mut state = WidgetState::NONE;
    let hovered = if ui.is_enabled() {
        response.hovered()
    } else {
        state |= WidgetState::DISABLED;
        reads::disabled_control_lights(r) && response.contains_pointer()
    };
    if hovered {
        state |= WidgetState::HOVER;
    }
    if response.is_pointer_button_down_on() {
        state |= WidgetState::PRESSED;
    }
    if response.has_focus() {
        state |= WidgetState::FOCUSED;
    }
    state
}

/// The header row: allocated, sensed and painted, toggling `state` on a click, or to `open`
/// where that is given; with the `header`, `arrow` and `title` [`Parts`] it painted. Its height
/// is the scope's `interact_size.y`, the stated one, where the layout's `line` is `None`, a
/// text scale of 1 or less; else at least `line` and the padding ([`line()`]). Its least width
/// last: the title on one line, the paddings, the arrow and the gap beside it, which a wrapping
/// row wraps it by.
fn header(
    ui: &mut egui::Ui,
    state: &mut egui::collapsing_header::CollapsingState,
    id: egui::Id,
    open: Option<bool>,
    title: egui::WidgetText,
    (layout, r, mark): (Layout, &NtResolvedTheme, &Arrow),
) -> (egui::Response, Parts, f32) {
    let own_pad = ui.spacing().button_padding;
    let pad = layout.padding;
    let (left, right) = (
        stated_or(pad.left, own_pad.x),
        stated_or(pad.right, own_pad.x),
    );
    let (top, bottom) = (
        stated_or(pad.top, own_pad.y),
        stated_or(pad.bottom, own_pad.y),
    );
    let side = stated_or(layout.arrow_size, ui.spacing().icon_width_inner);
    let gap = stated_or(layout.arrow_gap, ui.spacing().icon_spacing);
    let trailing = layout.trailing == Some(true);
    // the box round the arrow takes the arrow's place, at its own distance from the edge
    let place = layout.button.unwrap_or(egui::Vec2::splat(side));
    let arrow = place.x;
    let (left, right) = match (layout.button, layout.button_margin) {
        (Some(_), (own, _)) if trailing == layout.rtl => (own.unwrap_or(left), right),
        (Some(_), (_, own)) => (left, own.unwrap_or(right)),
        (None, _) => (left, right),
    };
    let line = layout.line;

    let available = ui.available_width();
    let wrap = (available - left - right - arrow - gap).max(0.0);
    let one_line = title
        .clone()
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size()
        .x;
    let least = one_line + left + right + arrow + gap;
    // One line cut short at the stated height, as egui's single-line labels are
    // (`epaint/src/text/text_layout_types.rs:707-714`); wrapped where the header grows.
    let mode = match line {
        None => egui::TextWrapMode::Truncate,
        Some(_) => egui::TextWrapMode::Wrap,
    };
    let galley = title.into_galley(ui, Some(mode), wrap, egui::TextStyle::Button);
    let galley = text::gapped(galley, Some(&r.expander.header_label(WidgetState::NONE)));
    // At least the title's width, as egui's own header is at least its text
    // (`egui/src/containers/collapsing_header.rs:516-532`): a title that cannot be cut or
    // wrapped to the width left (a glyph wider than it) still lies across the header, clear of
    // the arrow.
    let width = available.max(galley.size().x + left + right + arrow + gap);
    let stated = ui.spacing().interact_size.y;
    let height = match line {
        None => stated,
        Some(line) => stated
            .max(line + top + bottom)
            .max(galley.size().y + top + bottom),
    };
    let (_, rect) = ui.allocate_space(egui::vec2(width, height));
    let sense = keys::sense(ui, id, keys::passed_by(r));
    // WinUI's header is a toggle button, with its model's keys (windows.md E144); the others'
    // headers, of which `button.interaction` does not speak, keep egui's
    let toggles = r.button.interaction == Some(ButtonInteraction::WinUiButton);
    let mut response = if toggles {
        let (mut response, held) = keys::add(ui, id, keys::Enter::Presses, |ui, press| {
            (ui.interact(rect, id, sense), press.held)
        });
        keys::focus_at_press(&response, r);
        let _ = keys::click_let_go(&mut response, r, false);
        if held {
            let down = egui::response::Flags::IS_POINTER_BUTTON_DOWN_ON;
            response.flags.set(down, true);
        }
        response
    } else {
        ui.interact(rect, id, sense)
    };
    // egui's own rule (`egui/src/containers/collapsing_header.rs:542-550`): a given `open`
    // wins over a click.
    let toggle = match open {
        Some(open) => open != state.is_open(),
        None => response.clicked(),
    };
    if toggle {
        state.toggle(ui);
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    let text = galley.text().to_string();
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, enabled, &text));
    // A title cut short shows its whole text under the pointer, as egui's truncated `Label`
    // does (`egui/src/widgets/label.rs:285-294`): its sections and text, the wrapping reset.
    if galley.elided {
        let job = egui::text::LayoutJob {
            sections: galley.job.sections.clone(),
            text: galley.job.text.clone(),
            ..egui::text::LayoutJob::default()
        };
        response = response.on_hover_text(job);
    }
    // From right to left the header is mirrored, as KCollapsibleGroupBox's is (kde-more.md
    // K742: the arrow and the title's origin at the same distances from the right edge): a
    // leading arrow at the right end, the title ending `gap` left of it; a
    // trailing arrow at the left end, the title ending at the right padding.
    let title_width = galley.size().x;
    let (arrow_x, text_x) = match (trailing, layout.rtl) {
        (true, false) => (rect.right() - right - arrow, rect.left() + left),
        (false, false) => (rect.left() + left, rect.left() + left + arrow + gap),
        (true, true) => (rect.left() + left, rect.right() - right - title_width),
        (false, true) => {
            let arrow_x = rect.right() - right - arrow;
            (arrow_x, arrow_x - gap - title_width)
        }
    };
    let centre_y = rect.center().y;
    let label = r.expander.header_label(header_state(ui, r, &response));
    let button = egui::Rect::from_min_size(egui::pos2(arrow_x, centre_y - 0.5 * place.y), place);
    let arrow_box = egui::Rect::from_center_size(button.center(), egui::Vec2::splat(side));
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(
            text_x,
            text::centred(ui.ctx(), &galley, centre_y, Some(&label)),
        ),
        galley.size(),
    );
    let mut parts = Parts::default();
    parts.push("header", rect);
    parts.push("arrow", arrow_box);
    if layout.button.is_some() {
        parts.push("arrow_button", button);
    }
    parts.push("title", title_rect);
    if !ui.is_rect_visible(rect) {
        return (response, parts, least);
    }
    let visuals = if toggles && ui.is_enabled() {
        // a press leaves the focus on it, which egui draws as the press
        let widgets = &ui.visuals().widgets;
        if response.is_pointer_button_down_on() {
            &widgets.active
        } else if response.hovered() {
            &widgets.hovered
        } else {
            &widgets.inactive
        }
    } else {
        ui.style().interact(&response)
    };
    // the header's outer layers in its state, under it (the 0.8.3 spec, E10)
    let part = r.expander.header(header_state(ui, r, &response));
    let drawn = layers::Drawn::filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
    layers::paint_outer(ui, &part, drawn);
    let painter = ui.painter();
    let fill = visuals.weak_bg_fill;
    let filled = RectShape::filled(rect, visuals.corner_radius, fill);
    let on = native_theme_egui::PixelGrid::of(ui.ctx());
    // the painter fades what it is given
    painter.add(part_boxes::shape(&filled, &part, on, 1.0).unwrap_or(filled.into()));
    if layout.button.is_some() {
        let state = header_state(ui, r, &response);
        small_parts::paint(ui, button, state, |q| r.expander.arrow_button(q));
    }
    let own = visuals.fg_stroke.color;
    let width = ui.visuals().widgets.inactive.fg_stroke.width;
    let shown = (&response, state.is_open());
    let stroke = egui::Stroke::new(width, arrow_color(ui, shown, r, own));
    let turn = turn(state.openness(ui.ctx()), trailing, layout.rtl);
    painter.add(mark.shape(ui.ctx(), arrow_box, turn, stroke));
    let text_colour = visuals.text_color();
    painter.galley(title_rect.min, galley, text_colour);
    (response, parts, least)
}
