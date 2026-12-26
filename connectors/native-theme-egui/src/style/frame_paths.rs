//! The table by which the install plugin names the part of a frame egui's own widget draws
//! (audit 152; `reviews/design-audit-152.md`, section 7, step 2): read back from one scheme's
//! compiled styles, each width, corner radius and line colour the atlas wrote into a field egui
//! draws a widget's frame from, with the path of the part it wrote them for
//! ([`crate::pixels::FramePath`]). Below scale 1, under `layout.raster_rule` `QtRaster`, the
//! plugin lays such a frame's thin line on that path, Breeze's (K215, probe FP), where egui's
//! own lies half the pen inside with egui's whole radius (`pixels::thin_strokes`).
//!
//! egui 0.38 builds a `Button`'s, a `ComboBox`'s and a `TextEdit`'s frame with no shadow
//! (`theme/default_style.rs`), so nothing but the three values carries the part: a frame drawn
//! with values two parts of different paths share names neither, and a
//! [`Note::FramePathShared`] says so. The surface and popup frames are named by their carriers
//! instead (`shadow::carrier`).

use std::sync::Arc;

use native_theme::{PartStated, PartStyle, RasterRule, ResolvedTheme, WidgetState};

use super::push_note;
use crate::accessors::{OwnBorder, field_corners, field_line};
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
    /// The line and the corners `style` holds in this field.
    fn read(self, style: &egui::Style) -> (egui::Stroke, egui::CornerRadius) {
        let w = &style.visuals.widgets;
        let entry = |e: &egui::style::WidgetVisuals| (e.bg_stroke, e.corner_radius);
        match self {
            Self::Noninteractive => entry(&w.noninteractive),
            Self::Inactive => entry(&w.inactive),
            Self::Hovered => entry(&w.hovered),
            Self::Active => entry(&w.active),
            Self::Open => entry(&w.open),
            Self::Selection => (style.visuals.selection.stroke, w.active.corner_radius),
        }
    }
}

/// A part as one field's state asks it: in an enabled cell, and in a disabled one (`None` where
/// a disabled widget cannot be in that state: pressed or focused).
type Asked = [Option<(WidgetState, PartStyle)>; 2];

/// `at`'s part in `state`, enabled and disabled: disabled, the part asked `DISABLED`, with
/// `HOVER` where `state` holds it (`WidgetState::DISABLED`: a disabled control is asked so).
fn asked(at: &dyn Fn(WidgetState) -> PartStyle, state: WidgetState) -> Asked {
    let off = if state.intersects(WidgetState::PRESSED | WidgetState::FOCUSED) {
        None
    } else if state.contains(WidgetState::HOVER) {
        let s = WidgetState::DISABLED | WidgetState::HOVER;
        Some((s, at(s)))
    } else {
        Some((WidgetState::DISABLED, at(WidgetState::DISABLED)))
    };
    [Some((state, at(state))), off]
}

/// One part whose frame egui's own widgets draw from a compiled style's fields: its home, the
/// role whose cells hold it (`None`: the base style), and the fields with the part each one's
/// state asks.
struct Kind {
    part: &'static str,
    role: Option<Role>,
    fields: Vec<(Field, Asked)>,
}

impl Kind {
    /// The kind of `part` in `role`'s cells, each field asked of `at` in its state.
    fn new(
        (part, role): (&'static str, Option<Role>),
        at: &dyn Fn(WidgetState) -> PartStyle,
        fields: &[(Field, WidgetState)],
    ) -> Self {
        Self {
            part,
            role,
            fields: fields
                .iter()
                .map(|&(field, state)| (field, asked(at, state)))
                .collect(),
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
            states: FIELD_STATES.map(|s| (s, asked(&at, s))).to_vec(),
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
            }),
            states: FIELD_STATES.map(|s| (s, asked(&at, s))).to_vec(),
        })
    }
}

/// The parts of one theme whose frames egui's own widgets draw from the compiled styles, read
/// once when the theme is compiled (`mapping::build::sources`); none where the theme states no
/// `layout.raster_rule` `QtRaster`, the one rule under which the install plugin lays a frame's
/// thin line on its part's path.
#[derive(Default)]
pub(crate) struct FramePathSource {
    kinds: Vec<Kind>,
    fields: Vec<FieldFrame>,
}

impl FramePathSource {
    /// The parts of `r`: each cell field the atlas writes from a part's frame
    /// (`style::roles`, `style::states`, `style::base`, `mapping::build`), in the state each
    /// field is written from.
    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        use Field::{Active, Hovered, Inactive, Noninteractive, Open, Selection};
        use WidgetState as S;
        if r.layout.raster_rule != Some(RasterRule::QtRaster) {
            return Self::default();
        }
        let none = S::NONE;
        let button = |s: S| r.button.body(s);
        let tool = |s: S| r.toolbar.button(s);
        let combo = |s: S| r.combo_box.field(s);
        let input = |s: S| r.input.field(s);
        let list = |s: S| r.list.container(s);
        let row = |s: S| r.combo_box.item(s);
        let item = |s: S| r.menu.item(s);
        let kinds = vec![
            // the base style's interactive entries: `theme.button` (`style::base`)
            Kind::new(
                ("button.body", None),
                &button,
                &[
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, none),
                ],
            ),
            Kind::new(
                ("button.body", Some(Role::Button)),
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
                ("toolbar.button", Some(Role::Toolbar)),
                &tool,
                &[
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Open, none),
                ],
            ),
            Kind::new(
                ("combo_box.field", Some(Role::ComboBox)),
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
                ("input.field", Some(Role::Input)),
                &input,
                &[
                    (Noninteractive, none),
                    (Inactive, none),
                    (Hovered, S::HOVER),
                    (Active, S::PRESSED),
                    (Selection, S::FOCUSED),
                ],
            ),
            // the list's frame: its width and corners, the grid's colour (`style::roles`, `list`)
            Kind::new(
                ("list.container", Some(Role::List)),
                &list,
                &[(Noninteractive, none)],
            ),
            // the open list's current row, hovered and pressed (`style::roles`, `row_look`)
            Kind::new(
                ("combo_box.item", Some(Role::ComboBoxList)),
                &row,
                &[(Hovered, S::HOVER), (Active, S::HOVER | S::PRESSED)],
            ),
            // a menu's items: `active` and `open` hold the hovered look (`style::roles`, `menu`)
            Kind::new(
                ("menu.item", Some(Role::Menu)),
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
        Self { kinds, fields }
    }
}

/// The fields whose frames are egui's own, on no part: the base style's `noninteractive` line,
/// a group's frame (`layout.border_width`, `layout.corner_radius`; `style::base`). Their paths
/// are egui's, and keep a signature they share with a part's out of the table.
const OWN: [(Option<Role>, Field); 1] = [(None, Field::Noninteractive)];

/// One frame the table could name: the part's home (`"egui"` for egui's own), the role whose
/// cell holds it (`None`: the base style), the cell's variant, the field (`None`: a field's
/// frame, [`crate::input_frame`]'s or [`crate::text_area_frame`]'s), the state the part was
/// asked in (`None` for egui's own), the line's width, corners and colour, and the path.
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
    pub(crate) state: Option<WidgetState>,
    pub(crate) signature: Signature,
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

/// Every frame of `src`'s parts the compiled `cells` and `base` style draw, with the line, the
/// corners and the path; a line that draws nothing is left out. A part that states no corners
/// lies on egui's own path.
pub(crate) fn named(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &FramePathSource,
) -> Vec<Named> {
    let mut out = Vec::new();
    let path_of = |part: &PartStyle, stroke: egui::Stroke, radius: egui::CornerRadius| {
        FramePath::of(part, stroke.width).unwrap_or_else(|| FramePath::egui(stroke.width, radius))
    };
    for kind in &src.kinds {
        for (variant, style) in styles_of(kind.role, cells, base) {
            let slot = usize::from(disabled(variant));
            for (field, by_slot) in &kind.fields {
                let Some(Some(asked)) = by_slot.get(slot) else {
                    continue;
                };
                let (stroke, radius) = field.read(style);
                if stroke.is_empty() {
                    continue;
                }
                out.push(Named {
                    part: kind.part,
                    #[cfg(test)]
                    role: kind.role,
                    #[cfg(test)]
                    variant,
                    #[cfg(test)]
                    field: Some(*field),
                    #[cfg(test)]
                    state: Some(asked.0),
                    signature: signature(stroke, radius),
                    path: path_of(&asked.1, stroke, radius),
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
                let radius = field_corners(widgets, frame.own.as_ref(), *drawn);
                if stroke.is_empty() {
                    continue;
                }
                out.push(Named {
                    part: frame.part,
                    #[cfg(test)]
                    role: Some(Role::Input),
                    #[cfg(test)]
                    variant,
                    #[cfg(test)]
                    field: None,
                    #[cfg(test)]
                    state: Some(asked.0),
                    signature: signature(stroke, radius),
                    path: path_of(&asked.1, stroke, radius),
                });
            }
        }
    }
    // egui's own frames only where some part's are named
    if !out.is_empty() {
        for (role, field) in OWN {
            for styled in styles_of(role, cells, base) {
                let (stroke, radius) = field.read(styled.1);
                if stroke.is_empty() {
                    continue;
                }
                out.push(Named {
                    part: "egui",
                    #[cfg(test)]
                    role,
                    #[cfg(test)]
                    variant: styled.0,
                    #[cfg(test)]
                    field: Some(field),
                    #[cfg(test)]
                    state: None,
                    signature: signature(stroke, radius),
                    path: FramePath::egui(stroke.width, radius),
                });
            }
        }
    }
    out
}

/// The table of one scheme's frames ([`named`]): each signature with its path, once; a
/// signature two parts of different paths share is left out and reported
/// ([`Note::FramePathShared`]).
pub(crate) fn frame_paths(
    cells: &[[Arc<egui::Style>; 4]; 27],
    base: &egui::Style,
    src: &FramePathSource,
    notes: &mut Vec<Note>,
) -> FramePaths {
    let named = named(cells, base, src);
    let mut table: Vec<(Signature, FramePath)> = Vec::new();
    let mut shared: Vec<Signature> = Vec::new();
    for (i, one) in named.iter().enumerate() {
        let key = one.signature;
        if shared.contains(&key) || table.iter().any(|(signature, _)| *signature == key) {
            continue;
        }
        let other = named
            .iter()
            .skip(i.saturating_add(1))
            .find(|other| other.signature == key && other.path != one.path);
        match other {
            Some(other) => {
                shared.push(key);
                push_note(
                    notes,
                    Note::FramePathShared {
                        parts: [one.part, other.part],
                    },
                );
            }
            None => table.push((key, one.path)),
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

    /// Audit 152's result that could refute the design (`reviews/design-audit-152.md`, section
    /// 5): for every bundled preset whose theme states `layout.raster_rule` `QtRaster`, light
    /// and dark, for an active and an inactive window, no width, corners and colour the atlas
    /// writes for a frame egui's own widget draws is shared by two frames whose paths differ, so
    /// the table names every frame it lists. Every entry is printed: the part, the role and
    /// variant of its cell, the field, the state, the width, the corners, the colour, the inset
    /// and the outline's radii (the limits row's evidence where it fails). The atlas noted no
    /// such pair either.
    #[test]
    fn no_two_parts_of_different_paths_share_a_signature() -> Result<(), String> {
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
                         colour {color:?}; inset {}, outline radii {:?}",
                        n.part,
                        n.role,
                        n.variant,
                        n.field,
                        n.state,
                        f32::from_bits(bits),
                        n.path.inset,
                        n.path.radii
                    );
                }
                let shared: Vec<(&str, &str, Signature)> = named
                    .iter()
                    .flat_map(|a| {
                        named
                            .iter()
                            .filter(move |b| b.signature == a.signature && b.path != a.path)
                            .map(move |b| (a.part, b.part, a.signature))
                    })
                    .collect();
                assert!(shared_note.is_none(), "{preset:?}: {shared_note:?}");
                assert!(shared.is_empty(), "{at}: shared signatures {shared:?}");
                // the compiled table holds every signature named, each with its path
                for n in &named {
                    let found = styles
                        .frame_paths
                        .0
                        .iter()
                        .find(|(signature, _)| *signature == n.signature)
                        .map(|(_, path)| *path);
                    assert_eq!(found, Some(n.path), "{at}: {n:?}");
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
