//! The table by which the install plugin names the part of a frame egui's own widget draws
//! (audit 152; `reviews/design-audit-152.md`, section 7, step 2): read back from one scheme's
//! compiled styles, each width, corner radius and line colour the atlas wrote into a field egui
//! draws a widget's frame from, with the path of the part it wrote them for
//! ([`crate::pixels::FramePath`]). Below scale 1, under `layout.raster_rule` `QtRaster`, the
//! plugin lays such a frame's thin line on that path, Breeze's (K215, probe FP), where egui's
//! own lies half the pen inside with egui's whole radius (`pixels::thin_strokes`).
//!
//! egui 0.38 builds a `Button`'s, a `ComboBox`'s and a `TextEdit`'s frame with no shadow
//! (`theme/default_style.rs`), so nothing but the three values and the fill under the line
//! carries the part: where two parts of different paths share the line, the fill the atlas wrote
//! for each tells them apart (`reviews/design-audit-152b.md`; [`Drawn`]); a line and a fill they
//! share names neither, and a [`Note::FramePathShared`] says so. The base style's
//! `noninteractive` line is egui's group frame (`Frame::group`, `Ui::group`), the group box's
//! part. The surface and popup frames are named by their carriers instead (`shadow::carrier`).
//!
//! The same three values and the fill name the frames whose parts state of their boxes what
//! egui's one rectangle cannot hold, under every theme and at every scale ([`frame_looks`]).

use std::sync::Arc;

use native_theme::{PartStated, PartStyle, RasterRule, ResolvedTheme, WidgetState};

use super::frame_looks::{FrameLooks, Look, Round};
use super::push_note;
use crate::accessors::{OwnBorder, field_corners, field_fill, field_line};
use crate::atlas::Note;
use crate::pixels::{FramePath, FramePaths, Signature, signature};
use crate::{Role, RoleVariant};

/// The field of a compiled style a frame egui's own widget draws takes its line and its
/// corners from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    /// `widgets.noninteractive`.
    Noninteractive,
    /// `widgets.inactive`.
    Inactive,
    /// `widgets.hovered`.
    Hovered,
    /// `widgets.active`.
    Active,
    /// `widgets.open`: an open `ComboBox`'s field (`ComboBox::CLASS_OPEN`).
    Open,
    /// `selection.stroke` round `widgets.active.corner_radius`: egui's focused `TextEdit`
    /// (egui 0.38.0 `theme/default_style.rs`, `StyleProvider<TextEditStyle>`).
    Selection,
}

impl Field {
    /// The line, the corners and the fill `style` holds in this field for a frame `drawn` draws.
    fn read(
        self,
        style: &egui::Style,
        drawn: Drawn,
    ) -> (egui::Stroke, egui::CornerRadius, egui::Color32) {
        let w = &style.visuals.widgets;
        let entry = |e: &egui::style::WidgetVisuals| (e.bg_stroke, e.corner_radius, e.weak_bg_fill);
        let (stroke, radius, weak) = match self {
            Self::Noninteractive => entry(&w.noninteractive),
            Self::Inactive => entry(&w.inactive),
            Self::Hovered => entry(&w.hovered),
            Self::Active => entry(&w.active),
            Self::Open => entry(&w.open),
            Self::Selection => (
                style.visuals.selection.stroke,
                w.active.corner_radius,
                w.active.weak_bg_fill,
            ),
        };
        (stroke, radius, drawn.fill(style, weak))
    }
}

/// The egui widget a part's frame is drawn by, which decides the fill egui paints under the
/// frame's line (egui 0.38.0 `theme/default_style.rs`; `Frame::paint` puts both in one
/// `RectShape`): where two parts of different paths share a line, the fill tells them apart
/// (audit 152b, [`FramePaths::of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drawn {
    /// A `Button`'s frame (`ButtonStyle`): the field's `weak_bg_fill`.
    Button,
    /// A `TextEdit`'s frame (`TextEditStyle`): `visuals.text_edit_bg_color()`.
    TextEdit,
    /// `Frame::group` (`Ui::group`), which sets no fill.
    Group,
}

impl Drawn {
    /// The fill a frame of this kind is painted with in `style`, `weak` the field's
    /// `weak_bg_fill`.
    fn fill(self, style: &egui::Style, weak: egui::Color32) -> egui::Color32 {
        match self {
            Self::Button => weak,
            Self::TextEdit => style.visuals.text_edit_bg_color(),
            Self::Group => egui::Color32::TRANSPARENT,
        }
    }
}

/// A part as one field's state asks it: in an enabled cell, and in a disabled one (`None` where
/// egui draws no disabled widget in that state: a disabled one is at rest, `WidgetState::Inactive`,
/// in egui 0.38.1's `src/widget_style/mod.rs`).
type Asked = [Option<(WidgetState, PartStyle)>; 2];

/// `at`'s part in `state`, and disabled, for the resting state, the part asked `DISABLED`.
fn asked(at: &dyn Fn(WidgetState) -> PartStyle, state: WidgetState) -> Asked {
    let off =
        (state == WidgetState::NONE).then(|| (WidgetState::DISABLED, at(WidgetState::DISABLED)));
    [Some((state, at(state))), off]
}

/// One part whose frame egui's own widgets draw from a compiled style's fields: its home, the
/// role whose cells hold it (`None`: the base style), the egui widget that draws it, and the
/// fields with the part each one's state asks.
struct Kind {
    part: &'static str,
    role: Option<Role>,
    drawn: Drawn,
    fields: Vec<(Field, Asked)>,
}

impl Kind {
    /// The kind of `part` in `role`'s cells, drawn by `drawn`, each field asked of `at` in its
    /// state; disabled, only the field egui draws a disabled widget from, as a disabled cell
    /// holds the enabled look in the others (`style::variants`, `disabled_cell`).
    fn new(
        (part, role, drawn): (&'static str, Option<Role>, Drawn),
        at: &dyn Fn(WidgetState) -> PartStyle,
        fields: &[(Field, WidgetState)],
    ) -> Self {
        let of_disabled = match drawn {
            Drawn::Button | Drawn::TextEdit => Field::Inactive,
            Drawn::Group => Field::Noninteractive,
        };
        let asked_in = |&(field, state): &(Field, WidgetState)| {
            let [on, off] = asked(at, state);
            (field, [on, off.filter(|_| field == of_disabled)])
        };
        Self {
            part,
            role,
            drawn,
            fields: fields.iter().map(asked_in).collect(),
        }
    }
}

/// A field the application frames with [`crate::input_frame`] or [`crate::text_area_frame`] in
/// the `Role::Input` scope: its part's home, its focused colour and its own border as the
/// function reads them, and each state the frame is drawn in with the part that state asks.
struct FieldFrame {
    part: &'static str,
    focus: Option<egui::Color32>,
    own: Option<OwnBorder>,
    states: Vec<(WidgetState, Asked)>,
}

/// The states a field's frame is drawn in that differ in line or corners
/// (`accessors::field_line`): at rest, hovered, pressed, focused and disabled.
const FIELD_STATES: [WidgetState; 5] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::FOCUSED,
    WidgetState::DISABLED,
];

/// `at`'s part in each of [`FIELD_STATES`]. A field that takes no input, whose frame is drawn in
/// the disabled state, holds the resting look in an enabled cell.
fn field_states(at: &dyn Fn(WidgetState) -> PartStyle) -> Vec<(WidgetState, Asked)> {
    FIELD_STATES
        .iter()
        .map(|&state| (state, asked(at, state.difference(WidgetState::DISABLED))))
        .collect()
}

impl FieldFrame {
    /// The frame `input_frame` draws round `input.field`, where it draws one.
    fn input(r: &ResolvedTheme) -> Option<Self> {
        let field = r.input.field(WidgetState::NONE);
        if crate::mapping::edge_lines(&field).is_some() || crate::input_margin(r).is_err() {
            return None;
        }
        let focus = crate::mapping::state_line_color(
            &r.input.field(WidgetState::FOCUSED),
            "input.field(FOCUSED).stroke.color",
        )
        .ok()?;
        let at = |s: WidgetState| r.input.field(s);
        Some(Self {
            part: "input.field",
            focus,
            own: None,
            states: field_states(&at),
        })
    }

    /// The frame `text_area_frame` draws round `text_area.field`, where it draws one, read as
    /// that function reads it.
    fn text_area(r: &ResolvedTheme) -> Option<Self> {
        let field = r.text_area.field(WidgetState::NONE);
        if crate::mapping::edge_lines(&field).is_some() || crate::text_area_margin(r).is_err() {
            return None;
        }
        let color = if field.stated.contains(PartStated::STROKE) {
            Some(crate::mapping::line_color(&field, "text_area.field(NONE).stroke.color").ok()?)
        } else {
            None
        };
        let width =
            crate::mapping::line_width(&field, "text_area.field(NONE).stroke.width").ok()?;
        let focus = crate::mapping::state_line_color(
            &r.text_area.field(WidgetState::FOCUSED),
            "text_area.field(FOCUSED).stroke.color",
        )
        .ok()?;
        let at = |s: WidgetState| r.text_area.field(s);
        Some(Self {
            part: "text_area.field",
            focus,
            own: Some(OwnBorder {
                width,
                color,
                radius: crate::radius_of(&field),
                // `text_area_frame` notes a fill egui cannot take
                fill: crate::mapping::text_area_fill(r, &mut Vec::new()),
            }),
            states: field_states(&at),
        })
    }
}

/// The parts of one theme whose frames egui's own widgets draw from the compiled styles, read
/// once when the theme is compiled (`mapping::build::sources`).
pub(crate) struct FramePathSource {
    kinds: Vec<Kind>,
    fields: Vec<FieldFrame>,
    /// Whether the theme states `layout.raster_rule` `QtRaster`, the one rule under which the
    /// install plugin lays a frame's thin line on its part's path ([`named`]).
    qt_raster: bool,
}

impl FramePathSource {
    /// The parts of `r`: each cell field the atlas writes from a part's frame
    /// (`style::roles`, `style::states`, `style::base`, `mapping::build`), in the state each
    /// field is written from.
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        use Field::{Active, Hovered, Inactive, Noninteractive, Open, Selection};
        use WidgetState as S;
        let none = S::NONE;
        let button = |s: S| r.button.body(s);
        let tool = |s: S| r.toolbar.button(s);
        let combo = |s: S| r.combo_box.field(s);
        let input = |s: S| r.input.field(s);
        let list = |s: S| r.list.container(s);
        let row = |s: S| r.combo_box.item(s);
        let item = |s: S| r.menu.item(s);
        let group = |s: S| r.group_box.container(s);
        let kinds = vec![
            // the base style's `noninteractive` line: egui's group frame (`Frame::group`,
            // `Ui::group`), the group box (`style::base`; `style::mod`'s `Surface::GroupBox`)
            Kind::new(
                ("group_box.container", None, Drawn::Group),
                &group,
                &[(Noninteractive, none)],
            ),
            // the base style's interactive entries: `theme.button` (`style::base`)
            Kind::new(
                ("button.body", None, Drawn::Button),
                &button,
                &[
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, none),
                ],
            ),
            Kind::new(
                ("button.body", Some(Role::Button), Drawn::Button),
                &button,
                &[
                    (Noninteractive, none),
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, none),
                ],
            ),
            Kind::new(
                ("toolbar.button", Some(Role::Toolbar), Drawn::Button),
                &tool,
                &[
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, none),
                ],
            ),
            Kind::new(
                ("combo_box.field", Some(Role::ComboBox), Drawn::Button),
                &combo,
                &[
                    (Noninteractive, none),
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, S::OPEN),
                ],
            ),
            Kind::new(
                ("input.field", Some(Role::Input), Drawn::TextEdit),
                &input,
                &[
                    (Noninteractive, none),
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Selection, S::FOCUSED),
                ],
            ),
            // the list's frame: its width and corners, the grid's colour (`style::roles`, `list`),
            // egui's group frame in a List scope
            Kind::new(
                ("list.container", Some(Role::List), Drawn::Group),
                &list,
                &[(Noninteractive, none)],
            ),
            // the open list's current row, hovered and pressed (`style::roles`, `row_look`)
            Kind::new(
                ("combo_box.item", Some(Role::ComboBoxList), Drawn::Button),
                &row,
                &[(Hovered, S::HOVER), (Active, S::HOVER | S::PRESSED)],
            ),
            // a menu's items: `active` and `open` hold the hovered look (`style::roles`, `menu`)
            Kind::new(
                ("menu.item", Some(Role::Menu), Drawn::Button),
                &item,
                &[
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::HOVER),
                    (Open, S::HOVER),
                ],
            ),
        ];
        let fields = [FieldFrame::input(r), FieldFrame::text_area(r)]
            .into_iter()
            .flatten()
            .collect();
        Self {
            kinds,
            fields,
            qt_raster: r.layout.raster_rule == Some(RasterRule::QtRaster),
        }
    }
}

/// One frame the table could name: the part's home, the role whose cell holds it (`None`: the
/// base style), the cell's variant, the field (`None`: a field's frame, [`crate::input_frame`]'s
/// or [`crate::text_area_frame`]'s), the state the part was asked in, the line's width, corners
/// and colour, the fill egui paints under the frame as written ([`Drawn`]), and the path.
#[derive(Clone, Debug)]
pub(crate) struct Named {
    pub(crate) part: &'static str,
    #[cfg(test)]
    pub(crate) role: Option<Role>,
    #[cfg(test)]
    pub(crate) variant: RoleVariant,
    #[cfg(test)]
    pub(crate) field: Option<Field>,
    #[cfg(test)]
    pub(crate) state: WidgetState,
    pub(crate) signature: Signature,
    pub(crate) fill: egui::Color32,
    pub(crate) path: FramePath,
}

/// The styles `role`'s frames are drawn in, with their variants: each cell of `role`, or the
/// base style.
fn styles_of<'a>(
    role: Option<Role>,
    cells: &'a [[Arc<egui::Style>; 4]; 27],
    base: &'a egui::Style,
) -> Vec<(RoleVariant, &'a egui::Style)> {
    match role {
        None => vec![(RoleVariant::Normal, base)],
        Some(role) => RoleVariant::all()
            .iter()
            .filter_map(|&variant| {
                let cell = cells.get(role.index())?.get(variant.index())?;
                Some((variant, cell.as_ref()))
            })
            .collect(),
    }
}

/// Whether a cell of `variant` draws a disabled widget.
fn disabled(variant: RoleVariant) -> bool {
    matches!(
        variant,
        RoleVariant::Disabled | RoleVariant::SelectedDisabled
    )
}

/// Whether `part` states that it draws no line in the state it was asked in: a line a cell holds
/// there is then not that part's frame.
fn states_no_line(part: &PartStyle) -> bool {
    part.stated.contains(PartStated::STROKE) && matches!(part.stroke, native_theme::Stroke::None)
}

/// One frame a compiled style draws: the part's home, the role and the variant of its cell, the
/// field (`None`: a field's frame), the part with the state it was asked in, and the line, the
/// corners and the fill egui draws it with.
struct Drawing<'a> {
    part: &'static str,
    #[cfg(test)]
    role: Option<Role>,
    #[cfg(test)]
    variant: RoleVariant,
    #[cfg(test)]
    field: Option<Field>,
    round: Round,
    asked: &'a (WidgetState, PartStyle),
    stroke: egui::Stroke,
    radius: egui::CornerRadius,
    fill: egui::Color32,
}

/// Every frame of `src`'s parts the compiled `cells` and `base` style draw, but for a line its
/// part states none of in its state ([`states_no_line`]).
fn drawings<'a>(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &'a FramePathSource,
) -> Vec<Drawing<'a>> {
    let mut out = Vec::new();
    for kind in &src.kinds {
        for (variant, style) in styles_of(kind.role, cells, base) {
            let slot = usize::from(disabled(variant));
            for (field, by_slot) in &kind.fields {
                let Some(Some(asked)) = by_slot.get(slot) else {
                    continue;
                };
                let (stroke, radius, fill) = field.read(style, kind.drawn);
                if states_no_line(&asked.1) && !stroke.is_empty() {
                    continue;
                }
                out.push(Drawing {
                    part: kind.part,
                    #[cfg(test)]
                    role: kind.role,
                    #[cfg(test)]
                    variant,
                    #[cfg(test)]
                    field: Some(*field),
                    round: match (kind.drawn, field) {
                        (Drawn::TextEdit, Field::Selection) => Round::FocusedField,
                        (Drawn::TextEdit, _) => Round::Field,
                        (Drawn::Button | Drawn::Group, _) => Round::Other,
                    },
                    asked,
                    stroke,
                    radius,
                    fill,
                });
            }
        }
    }
    for frame in &src.fields {
        for (variant, style) in styles_of(Some(Role::Input), cells, base) {
            let slot = usize::from(disabled(variant));
            let widgets = &style.visuals.widgets;
            for (drawn, by_slot) in &frame.states {
                let Some(Some(asked)) = by_slot.get(slot) else {
                    continue;
                };
                let stroke = field_line(widgets, frame.focus, frame.own.as_ref(), *drawn);
                if states_no_line(&asked.1) && !stroke.is_empty() {
                    continue;
                }
                out.push(Drawing {
                    part: frame.part,
                    #[cfg(test)]
                    role: Some(Role::Input),
                    #[cfg(test)]
                    variant,
                    #[cfg(test)]
                    field: None,
                    round: if drawn.contains(WidgetState::FOCUSED) {
                        Round::FocusedField
                    } else {
                        Round::Field
                    },
                    asked,
                    stroke,
                    radius: field_corners(widgets, frame.own.as_ref(), *drawn),
                    fill: field_fill(
                        style.visuals.text_edit_bg_color(),
                        frame.own.as_ref(),
                        disabled(variant),
                    ),
                });
            }
        }
    }
    out
}

/// Every frame of `src`'s parts the compiled `cells` and `base` style draw, with the line, the
/// corners and the path, where the theme states `layout.raster_rule` `QtRaster`; a line that
/// draws nothing is left out. A part that states no corners lies on egui's own path.
pub(crate) fn named(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &FramePathSource,
) -> Vec<Named> {
    if !src.qt_raster {
        return Vec::new();
    }
    drawings(cells, base, src)
        .into_iter()
        .filter(|drawing| !drawing.stroke.is_empty())
        .map(|drawing| Named {
            part: drawing.part,
            #[cfg(test)]
            role: drawing.role,
            #[cfg(test)]
            variant: drawing.variant,
            #[cfg(test)]
            field: drawing.field,
            #[cfg(test)]
            state: drawing.asked.0,
            signature: signature(drawing.stroke, drawing.radius),
            fill: drawing.fill,
            path: FramePath::of(&drawing.asked.1, drawing.stroke.width)
                .unwrap_or_else(|| FramePath::egui(drawing.stroke.width, drawing.radius)),
        })
        .collect()
}

/// Whether `frame` is painted with the fill or the line its part states, or the part states a
/// line for each side, which no field of a style holds.
fn holds_its_part(frame: &Drawing<'_>) -> bool {
    let part = &frame.asked.1;
    let fill = crate::mapping::fill_of(part, frame.part).ok().flatten();
    let line = crate::stroke_color_of(part)
        .map(|color| crate::stroke_color_over(part, color, Some(frame.fill)));
    fill == Some(frame.fill)
        || (line == Some(frame.stroke.color)
            && crate::stroke_width_of(part) == Some(frame.stroke.width))
        || crate::part_box::uneven(part)
}

/// The part whose box `frame` is: its own, but the push button's for a tool button's frame the
/// toolbar's cell left the button's (`style::roles`, `toolbar`).
fn box_of<'a>(frame: &Drawing<'a>, drawings: &[Drawing<'a>]) -> &'a PartStyle {
    let button = || {
        drawings.iter().find(|other| {
            other.part == "button.body" && (other.stroke, other.fill) == (frame.stroke, frame.fill)
        })
    };
    let left = frame.part == "toolbar.button" && !holds_its_part(frame);
    let button = left.then(button).flatten();
    &button.unwrap_or(frame).asked.1
}

/// The table of one scheme's frames whose parts state of their boxes what egui's rectangle
/// cannot hold ([`crate::states_more`]), which the install plugin draws in their place
/// ([`FrameLooks::redraw`]): each by the line, the corners and the fill egui draws it with, and
/// by whether it is a text field's and the focused one's, which the plugin tells by its place
/// ([`super::frame_looks::field_rects`]). Two frames alike in those whose boxes differ
/// ([`box_of`]) name neither, egui's own stays, and a [`Note::FramePathShared`] says so.
pub(crate) fn frame_looks(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &FramePathSource,
    notes: &mut Vec<Note>,
) -> FrameLooks {
    let drawings = drawings(cells, base, src);
    let mut table = FrameLooks::default();
    for one in &drawings {
        let own = box_of(one, &drawings);
        // egui's own line where the part's is not the one it drew
        let part = crate::part_box::without(own, (false, one.stroke.is_empty()));
        let seen = !one.stroke.is_empty() || one.fill != egui::Color32::TRANSPARENT;
        if !seen || !crate::states_more(&part) {
            continue;
        }
        let other = drawings.iter().find(|other| {
            (other.stroke, other.radius, other.fill) == (one.stroke, one.radius, one.fill)
                && other.round == one.round
                && !crate::part_box::same_box(box_of(other, &drawings), own)
        });
        if let Some(other) = other {
            push_note(
                notes,
                Note::FramePathShared {
                    parts: [one.part, other.part],
                },
            );
            continue;
        }
        table.add(Look {
            stroke: one.stroke,
            radius: one.radius,
            fill: one.fill,
            round: one.round,
            part,
        });
    }
    table
}

/// The table of one scheme's frames ([`named`]): each line, fill and path once; a line and a
/// fill two parts of different paths share is reported ([`Note::FramePathShared`]), and
/// [`FramePaths::of`] names neither by them. Nothing is left out: a third entry of the same line
/// would name such a frame wrongly.
pub(crate) fn frame_paths(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &FramePathSource,
    notes: &mut Vec<Note>,
) -> FramePaths {
    let named = named(cells, base, src);
    let mut table: Vec<(Signature, egui::Color32, FramePath)> = Vec::new();
    let mut shared: Vec<(Signature, egui::Color32)> = Vec::new();
    for (i, one) in named.iter().enumerate() {
        let entry = (one.signature, one.fill, one.path);
        if !table.contains(&entry) {
            table.push(entry);
        }
        let key = (one.signature, one.fill);
        if shared.contains(&key) {
            continue;
        }
        let other = named.iter().skip(i.saturating_add(1)).find(|other| {
            other.signature == one.signature && other.fill == one.fill && other.path != one.path
        });
        if let Some(other) = other {
            shared.push(key);
            push_note(
                notes,
                Note::FramePathShared {
                    parts: [one.part, other.part],
                },
            );
        }
    }
    FramePaths(table)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use native_theme::{Preset, Theme};

    /// Audit 152b's result that could refute the design (`reviews/design-audit-152b.md`, section
    /// 5): for every bundled preset whose theme states `layout.raster_rule` `QtRaster`, light
    /// and dark, for an active and an inactive window, no width, corners, line colour and fill
    /// the atlas writes for a frame egui's own widget draws is shared by two frames whose paths
    /// differ, and the atlas noted no such pair; and every entry, as a `RectShape` of its own
    /// line, corners and fill, `Inside`, is named its own path by the compiled table
    /// ([`FramePaths::of`], the fill deciding where the line is shared). Every entry is printed:
    /// the part, the role and variant of its cell, the field, the state, the width, the corners,
    /// the colour, the fill, the inset and the outline's radii; then each line whose entries lie
    /// on more than one path, with the fills that part them.
    #[test]
    fn no_two_frames_of_different_paths_share_a_line_and_a_fill() -> Result<(), String> {
        let mut checked = 0_u32;
        for &preset in Preset::ALL {
            let themes = crate::install_tests::schemes(&Theme::preset(preset));
            if themes
                .iter()
                .all(|r| r.layout.raster_rule != Some(RasterRule::QtRaster))
            {
                continue;
            }
            let atlas = crate::install_tests::preset_atlas(preset)
                .map_err(|e| format!("{preset:?}: {e:?}"))?;
            let shared_note = atlas
                .notes()
                .iter()
                .find(|note| matches!(note, Note::FramePathShared { .. }))
                .cloned();
            let [light, light_inactive, dark, dark_inactive] = themes;
            let schemes = [
                (light, egui::Theme::Light, true),
                (light_inactive, egui::Theme::Light, false),
                (dark, egui::Theme::Dark, true),
                (dark_inactive, egui::Theme::Dark, false),
            ];
            for (r, theme, active) in schemes {
                let styles = atlas.scheme_in(theme, active);
                let named = named(&styles.cells, &styles.base, &FramePathSource::of(&r));
                let at = format!("{preset:?} {theme:?} active {active}");
                assert!(!named.is_empty(), "{at}: no frame named");
                for n in &named {
                    let (bits, radius, color) = n.signature;
                    println!(
                        "{at}: {} in {:?} {:?}, {:?} at {:?}: width {}, corners {radius:?}, \
                         colour {color:?}, fill {:?}; inset {}, outline radii {:?}",
                        n.part,
                        n.role,
                        n.variant,
                        n.field,
                        n.state,
                        f32::from_bits(bits),
                        n.fill,
                        n.path.inset,
                        n.path.radii
                    );
                }
                // the lines whose entries lie on more than one path, and the fills that part them
                let mut lines: Vec<Signature> = Vec::new();
                for a in &named {
                    let split = named
                        .iter()
                        .any(|b| b.signature == a.signature && b.path != a.path);
                    if split && !lines.contains(&a.signature) {
                        lines.push(a.signature);
                    }
                }
                for line in &lines {
                    let mut parted: Vec<(&str, egui::Color32, FramePath)> = Vec::new();
                    for n in named.iter().filter(|n| n.signature == *line) {
                        if !parted.contains(&(n.part, n.fill, n.path)) {
                            parted.push((n.part, n.fill, n.path));
                        }
                    }
                    println!("{at}: the line {line:?} on more than one path: {parted:?}");
                }
                let shared: Vec<(&str, &str, Signature, egui::Color32)> = named
                    .iter()
                    .flat_map(|a| {
                        named
                            .iter()
                            .filter(move |b| {
                                b.signature == a.signature && b.fill == a.fill && b.path != a.path
                            })
                            .map(move |b| (a.part, b.part, a.signature, a.fill))
                    })
                    .collect();
                assert!(shared_note.is_none(), "{preset:?}: {shared_note:?}");
                assert!(shared.is_empty(), "{at}: shared lines and fills {shared:?}");
                // the lookup on real data: each entry's own frame is named its own path
                for n in &named {
                    let (bits, radius, color) = n.signature;
                    let stroke = egui::Stroke::new(f32::from_bits(bits), color);
                    let rect =
                        egui::Rect::from_min_size(egui::pos2(8.0, 8.0), egui::vec2(40.0, 20.0));
                    let frame = egui::epaint::RectShape::new(
                        rect,
                        radius,
                        n.fill,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    assert_eq!(styles.frame_paths.of(&frame), Some(n.path), "{at}: {n:?}");
                }
                checked += 1;
            }
        }
        assert!(checked > 0, "a bundled preset states QtRaster");
        Ok(())
    }

    /// Nothing changes outside `QtRaster` (the design's section 1): a theme that states no
    /// raster rule (adwaita) gets an empty table.
    #[test]
    fn without_qts_raster_rule_the_table_is_empty() -> Result<(), String> {
        let atlas =
            crate::install_tests::preset_atlas(Preset::Adwaita).map_err(|e| format!("{e:?}"))?;
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for active in [true, false] {
                let table = &atlas.scheme_in(theme, active).frame_paths;
                assert!(table.0.is_empty(), "{theme:?} {active}: {table:?}");
            }
        }
        Ok(())
    }
}
