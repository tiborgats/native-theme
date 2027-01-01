//! The mapping: base style → role cells → surface frames, per colour scheme (spec §3.4, §5,
//! §6): egui's own values, with the theme's written into them.

pub(crate) mod base;
pub(crate) mod cells;
pub(crate) mod coverage;
mod derived;
pub(crate) mod frame_looks;
pub(crate) mod frame_paths;
pub(crate) mod frames;
pub(crate) mod line;
pub(crate) mod roles;
pub(crate) mod states;
pub(crate) mod variants;

pub(crate) use roles::menu_bar_titles;

use std::sync::Arc;

use crate::atlas::{Note, SchemeStyles};
use crate::{AccessibilityPreferences, Role, Surface};

/// What one scheme's styles are compiled with beside the [`Sources`] read from its theme.
pub(crate) struct SchemeInput<'a> {
    pub scheme: egui::Theme,
    pub prefs: &'a AccessibilityPreferences,
    pub row_height: Option<f32>,
    pub defs: Option<&'a egui::FontDefinitions>,
    /// The families the atlas named for the scheme's texts (the 0.8.3 spec, E2).
    pub families: Option<&'a crate::fonts::FontFamilies>,
    pub patch: Option<&'a dyn Fn(&mut egui::Style)>,
}

/// What one scheme's styles are read from, filled from the 0.8.0 model's homes
/// (`mapping::build::sources`).
/// [`Sources::part_rings`]: per role and variant, the parts' own rings for a focus that followed
/// no key press and for one that did.
pub(crate) type PartRingSources = [[[crate::plugin::RoleRingSource; 2]; 4]; 27];

pub(crate) struct Sources {
    pub base: base::BaseSource,
    pub cells: cells::CellSource,
    pub variants: variants::VariantSource,
    pub frames: frames::FrameSource,
    pub focus_ring: crate::plugin::FocusRingSource,
    /// `part_rings[role.index()][variant.index()]`: what the part each role's cell reads
    /// states of its own ring, for a focus that followed no key press and for one that did, at
    /// its homes (`<widget>.<part>(FOCUSED).focus.*` and `(FOCUS_VISIBLE).focus.*`,
    /// `mapping::build::part_ring_sources`).
    pub part_rings: PartRingSources,
    /// The ring of an editable combo box's field where the theme states one
    /// (`combo_box.edit_focus`, `mapping::build::edit_ring_source`); `None` where it states
    /// none, and the field takes the plain combo box's part's (`part_rings`, `Role::ComboBox`).
    pub edit_ring: Option<crate::plugin::PartRingSource>,
    /// The ring of its arrow alone where the theme states one (`combo_box.edit_arrow_focus`,
    /// `mapping::build::edit_ring_source` too).
    pub edit_arrow_ring: Option<crate::plugin::PartRingSource>,
    /// What `text_area.field` states of its own ring, for a focus that followed no key press and
    /// for one that did (`mapping::build::area_ring_sources`).
    pub area_rings: [crate::plugin::PartRingSource; 2],
    /// The parts whose shadows and sided lines the install plugin draws for the frames that
    /// carry their carriers (`shadow::carrier`), and the compiled theme's number.
    pub carriers: crate::shadow::carrier::CarrierSource,
    /// The parts whose frames egui's own widgets draw from the compiled styles, which the
    /// table of frames pairs with what the styles hold (`frame_paths`).
    pub frame_paths: frame_paths::FramePathSource,
}

/// §4.3's two application-owned adjustments, after all theme data: reduced motion, then the
/// patch. Run on a `Style` before it is wrapped in its `Arc`, so a cell that shares its
/// `Normal` `Arc` (§3.4) is adjusted once and stays shared.
pub(crate) fn finish(style: &mut egui::Style, input: &SchemeInput<'_>) {
    if input.prefs.reduce_motion {
        // "no animation": egui reaches the end value at once at `0.0`
        // (`egui/src/animation_manager.rs:56-60`, `:88-93`), and `none()` is egui's own
        // constructor (`egui/src/style.rs:858`) — §6.17's listed exemption.
        style.animation_time = 0.0;
        style.scroll_animation = egui::style::ScrollAnimation::none();
        // no coasting after a release and no springing back; `0.0` is egui's own value for none
        // (`egui-0.38.0/src/style/scroll.rs`, `KineticScrollStyle::decay_time`)
        let kinetic = &mut style.spacing.scroll.kinetic;
        kinetic.decay_time = 0.0;
        kinetic.rubber_band = false;
    }
    if let Some(patch) = input.patch {
        patch(style);
    }
}

/// The frame egui itself builds for a surface's container over `base` (§3.4, §4.5):
/// `Frame::window` for `Window` and `WindowTitleBar` (`egui/src/containers/window.rs:630-631`),
/// `Frame::popup` for `Dialog`, `Popover` and `Tooltip` (`egui/src/containers/modal.rs:100`,
/// `egui/src/containers/popup.rs:603`), `Frame::group` for `Card` and `GroupBox`
/// (`egui/src/ui.rs:2147-2148`), `Frame::side_top_panel` for `Panel`
/// (`egui/src/containers/panel.rs:950`) and `Frame::central_panel` for `CentralPanel` (`:1243`).
pub(crate) fn egui_preset(surface: Surface, base: &egui::Style) -> egui::Frame {
    match surface {
        Surface::Window | Surface::WindowTitleBar => egui::Frame::window(base),
        Surface::Dialog | Surface::Popover | Surface::Tooltip => egui::Frame::popup(base),
        Surface::Card | Surface::GroupBox => egui::Frame::group(base),
        Surface::Panel(_) | Surface::ToolbarAtFoot => egui::Frame::side_top_panel(base),
        Surface::CentralPanel => egui::Frame::central_panel(base),
    }
}

/// One scheme's styles from the sources of either model: the base style, every role cell and
/// every surface frame start from egui's own style for the scheme and egui's own preset frame,
/// so every value the theme does not supply keeps egui's by construction (§3.4);
/// `base_style_from`, `role_cell_from` and `surface_frame_from` write the theme's values.
pub(crate) fn compile_from(
    input: &SchemeInput<'_>,
    src: &Sources,
    notes: &mut Vec<Note>,
) -> SchemeStyles {
    use crate::shadow::carrier::{Carriers, Part, casts_none};
    let mut carriers = Carriers::new(src.carriers.theme);
    let mut base = base::base_style_from(input.scheme, input.row_height, &src.base, notes);
    base::name_slots(&mut base, &src.base, input.families);
    base::compose_lines(&mut base, &src.base, (input.defs, input.families), notes);
    // no style of the atlas holds `Shadow::NONE`: a carrier in each (the 0.8.3 spec, E10)
    let v = &mut base.visuals;
    let window = (v.window_fill, v.window_stroke);
    let carried = (Part::Window, false);
    v.window_shadow = carriers.carry(&src.carriers, carried, v.window_shadow, window);
    let popup = src.carriers.popup_part();
    let popup_shadow = v.popup_shadow;
    v.popup_shadow = carriers.carry(&src.carriers, (popup, false), popup_shadow, window);
    let base = Arc::new(base);
    let source = &src.cells;
    let cell_input = roles::CellInput {
        scheme: input.scheme,
        row_height: input.row_height,
        defs: input.defs,
        families: input.families,
    };
    let variant_source = &src.variants;
    let mut cells: [[Arc<egui::Style>; 4]; 27] = std::array::from_fn(|_| {
        [
            Arc::clone(&base),
            Arc::clone(&base),
            Arc::clone(&base),
            Arc::clone(&base),
        ]
    });
    for (slot, role) in cells.iter_mut().zip(Role::all()) {
        let mut normal = roles::role_cell_from(*role, &base, source, &cell_input, notes);
        // the open list's own shadow where it states one and the base style's gate is open
        // (`roles::combo_box_list`)
        let list = src.carriers.part(Part::ComboBoxList);
        let own_shadow = *role == Role::ComboBoxList
            && list.is_some_and(|l| l.stated.contains(native_theme::PartStated::SHADOWS))
            && !casts_none(base.visuals.popup_shadow);
        // a popup whose frame leaves its sided lines to the plugin (`roles::popup_frame`)
        let sided = match role {
            Role::Menu if source.menu.frame.lines.is_some() => Some(Part::Menu),
            Role::ComboBoxList if source.combo_box_list.frame.lines.is_some() => {
                Some(Part::ComboBoxList)
            }
            _ => None,
        };
        let v = &mut normal.visuals;
        let frame = (v.window_fill, v.window_stroke);
        if let Some(part) = sided {
            let (caster, shadow) = if own_shadow {
                (part, v.popup_shadow)
            } else {
                (popup, popup_shadow)
            };
            v.popup_shadow = carriers.carry_popup(&src.carriers, (part, caster), shadow, frame);
        } else if own_shadow {
            let list = (Part::ComboBoxList, false);
            v.popup_shadow = carriers.carry(&src.carriers, list, v.popup_shadow, frame);
        }
        let finished = |mut style: egui::Style| {
            finish(&mut style, input);
            Arc::new(style)
        };
        let selected = variants::selected_cell(*role, &normal, variant_source, &cell_input, notes);
        let selected_disabled = selected
            .as_ref()
            .and_then(|s| variants::selected_disabled_cell(*role, s, variant_source, notes))
            .map(finished);
        let selected = selected.map(finished);
        let disabled = variants::disabled_cell(*role, &normal, variant_source, notes);
        let selected_disabled = selected_disabled.or_else(|| {
            let disabled = disabled.as_ref()?;
            variants::selected_from_disabled(*role, &normal, disabled).map(finished)
        });
        let disabled = disabled.map(finished);
        finish(&mut normal, input);
        let normal = Arc::new(normal);
        let disabled = disabled.unwrap_or_else(|| Arc::clone(&normal));
        *slot = [
            Arc::clone(&normal),
            selected.unwrap_or_else(|| Arc::clone(&normal)),
            Arc::clone(&disabled),
            selected_disabled.unwrap_or(disabled),
        ];
    }
    let mut frames = [egui::Frame::NONE; 13];
    for (slot, surface) in frames.iter_mut().zip(Surface::all()) {
        let mut frame =
            frames::surface_frame_from(*surface, &base, &src.frames, input.scheme, notes);
        let part = (
            Part::of_surface(*surface),
            frames::lines_drawn(*surface, &src.frames),
        );
        frame.shadow = carriers.carry(
            &src.carriers,
            part,
            frame.shadow,
            (frame.fill, frame.stroke),
        );
        *slot = frame;
    }
    let mut bar_lines = [false; 13];
    for (slot, surface) in bar_lines.iter_mut().zip(Surface::all()) {
        *slot = frames::draws_bar_line(*surface, &src.frames);
    }
    let mut finished_base = egui::Style::clone(&base);
    finish(&mut finished_base, input);
    // the frames egui's own widgets draw, read back from the finished styles (audit 152)
    let frame_paths = frame_paths::frame_paths(&cells, &finished_base, &src.frame_paths, notes);
    let frame_looks = frame_paths::frame_looks(&cells, &finished_base, &src.frame_paths, notes);
    let part_rings = src.part_rings.each_ref().map(|row| {
        row.each_ref()
            .map(|[pointer, keyboard]| crate::plugin::PartRings {
                pointer: pointer.part.build(notes),
                keyboard: keyboard.part.build(notes),
                whole: [pointer, keyboard].map(|source| {
                    let whole = source.whole.as_ref()?;
                    crate::plugin::build_focus_ring_from(whole, notes)
                }),
            })
    });
    let mut stated = |ring: &crate::plugin::PartRingSource| {
        let ring = ring.build(notes);
        crate::plugin::PartRings {
            pointer: ring,
            keyboard: ring,
            whole: [None; 2],
        }
    };
    let edit_arrow_rings = src.edit_arrow_ring.as_ref().map(&mut stated);
    let edit_rings = match &src.edit_ring {
        Some(ring) => stated(ring),
        None => part_rings
            .get(crate::Role::ComboBox.index())
            .and_then(|row| row.get(crate::RoleVariant::Normal.index()))
            .copied()
            .unwrap_or_default(),
    };
    let [pointer, keyboard] = &src.area_rings;
    let area_rings = crate::plugin::PartRings {
        pointer: pointer.build(notes),
        keyboard: keyboard.build(notes),
        whole: [None; 2],
    };
    let menu_bar = roles::MenuBarTitles::of(&src.cells.menu, &finished_base);
    SchemeStyles {
        base: Arc::new(finished_base),
        cells,
        caret_cells: Default::default(),
        frames,
        bar_lines,
        focus_ring: crate::plugin::build_focus_ring_from(&src.focus_ring, notes),
        part_rings,
        edit_rings,
        edit_arrow_rings,
        area_rings,
        menu_bar,
        carriers,
        frame_paths,
        frame_looks,
    }
}

/// Record `note` unless an equal one is already recorded: §7.2 reports a leaf once, and one
/// leaf reaches several sinks, every cell built from the base, and both schemes.
pub(crate) fn push_note(notes: &mut Vec<Note>, note: Note) {
    if !notes.contains(&note) {
        notes.push(note);
    }
}

/// §6.4: a colour with alpha `0` written into a `WidgetVisuals::bg_fill` — which egui documents
/// "Must never be `Color32::TRANSPARENT`" (`egui/src/style.rs:1292-1294`) — is real platform
/// data, written as given and reported once per leaf (§7.2); nothing is substituted. `written`
/// is the colour as it lands in the field, after any composite (§6.1), and `path` the leaf
/// whose value it is.
pub(crate) fn note_transparent_fill(
    written: egui::Color32,
    path: &'static str,
    notes: &mut Vec<Note>,
) {
    if written.a() == 0 {
        push_note(notes, Note::TransparentFill { path });
    }
}

/// §7.2's call-site test for a length `convert::i8_from_f32_saturating` will clamp: the two
/// values `round()` carries outside `-128..=127` (§6.17). The caller reports
/// `Note::ValueSaturated`, because the helper stays pure and single-valued.
pub(crate) fn saturates_i8(v: f32) -> bool {
    let d = crate::convert::denan(v);
    d >= 127.5 || d <= -128.5
}
