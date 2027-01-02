//! The install plugin (spec §10.3) and the focus-ring bookkeeping (spec §6.18). This half records, per
//! pass and per viewport, the `Ui`s a role scope styled and the radius each took; the plugin
//! reads the record at the end of the pass.

use std::sync::Arc;

use egui::{Context, CornerRadius, Id, Rect};

use crate::atlas::FocusRing;
use crate::convert::{Rgba, clamp_length, to_color32, u8_from_f32_saturating};
use crate::fonts::{GlyphExtent, LargestGlyph};
use crate::style::base::Read;
use crate::style::push_note;
use native_theme::{InputInteraction, Scheme};

use crate::{Mapped, Motion, Note, ThemeAtlas, Unmapped};

mod rings;

/// What the focus ring reads: its colour, width and offset, each `None` where the theme
/// states none, and whether it shows for the keyboard only; `mapping::build::focus_ring_source`
/// fills it from the 0.8.0 model's `focus_ring`.
pub(crate) struct FocusRingSource {
    pub color: Option<Rgba>,
    pub width: Read<f32>,
    pub offset: Read<f32>,
    /// The offset at the left and right edges, where the theme states one of its own.
    pub sides: Read<f32>,
    pub keyboard_only: bool,
    /// The second ring inside the first, its colour and width, where the theme states one.
    pub inner: Option<(Rgba, (f32, &'static str))>,
    /// The corners of the ring's inner edge, the line the offset places, where the theme
    /// states the ring's own.
    pub corners: Option<RingCorners>,
    /// The corners' home, which a note names where they are not finite.
    pub corners_path: &'static str,
    /// The corners of the whole control and their home, where the ring is stated on the part
    /// that holds it (`checkbox.container`, `radio.container`, `slider.container`,
    /// `switch.container`, `list.container`, `sidebar.container`).
    pub around: Option<(RingCorners, &'static str)>,
    /// How long the ring stays after the last key press, where the theme states it.
    pub timeout_ms: Option<u32>,
    /// How far outside their place its outer and its inner edge begin, where the theme states it.
    pub travel: Option<([f32; 2], &'static str)>,
    /// How it comes, as [`Motion::of`] reads the transition.
    pub motion: Mapped<Option<Motion>>,
    /// And how it goes.
    pub exit: Mapped<Option<Motion>>,
}

/// The ring a role's part states of its own (`PartStyle.focus`, 0.8.0 spec §2 `FocusIndicator`),
/// drawn in place of the scheme's ring round a widget in the role's scope.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum PartRing {
    /// The part states no ring of its own: the scheme's ring.
    #[default]
    Global,
    /// The part's own ring; `None` where it states none, or one egui cannot draw.
    Own(Option<FocusRing>),
}

/// A role's [`PartRing`] for a focus that followed no key press, its part asked at `FOCUSED`,
/// and for one that followed a key press, asked at `FOCUS_VISIBLE`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PartRings {
    pub(crate) pointer: PartRing,
    pub(crate) keyboard: PartRing,
    /// The ring the part that holds the whole control states (a check box's or a radio button's
    /// indicator and label, a slider's rail and handles, a list, a side bar), drawn round the
    /// whole control beside the part's own, in the same order.
    pub(crate) whole: [Option<FocusRing>; 2],
}

impl PartRings {
    /// The ring for a focus that followed a key press (`by_key`) or not.
    pub(crate) const fn get(self, by_key: bool) -> PartRing {
        if by_key { self.keyboard } else { self.pointer }
    }

    /// The ring round the whole control, likewise.
    const fn whole(self, by_key: bool) -> Option<FocusRing> {
        let [pointer, keyboard] = self.whole;
        if by_key { keyboard } else { pointer }
    }
}

/// What a role states of its own rings in one variant for one kind of focus: its part's
/// ([`PartRings::get`]), and the one round the whole control ([`PartRings::whole`]).
#[derive(Default)]
pub(crate) struct RoleRingSource {
    pub(crate) part: PartRingSource,
    pub(crate) whole: Option<FocusRingSource>,
}

/// What a role's part states of its own ring, as the 0.8.0 model's reads give it: nothing,
/// none, or a ring's source.
#[derive(Default)]
pub(crate) enum PartRingSource {
    /// The part states no ring of its own.
    #[default]
    Global,
    /// The part states none, or one egui cannot draw (noted where it is read).
    None,
    /// The part's own ring.
    Ring(Box<FocusRingSource>),
}

impl PartRingSource {
    /// The part's own ring of `src`.
    pub(crate) fn of(src: FocusRingSource) -> Self {
        Self::Ring(Box::new(src))
    }

    /// The ring [`build_focus_ring_from`] builds of the source.
    pub(crate) fn build(&self, notes: &mut Vec<Note>) -> PartRing {
        match self {
            Self::Global => PartRing::Global,
            Self::None => PartRing::Own(None),
            Self::Ring(src) => PartRing::Own(build_focus_ring_from(src, notes)),
        }
    }
}

/// Whether a scope of `role` is a view's, which holds widgets of the application's own beside the
/// control the role's container is: the ring that container states goes round that control alone,
/// told by [`register_focus_container`].
pub(crate) const fn holds_others(role: crate::Role) -> bool {
    matches!(role, crate::Role::List | crate::Role::Sidebar)
}

/// The part of a widget that egui draws an indicator as, in a role that states its ring on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Indicator {
    /// The check box's box, an `epaint::RectShape`.
    Square,
    /// The radio button's circle, an `epaint::CircleShape`.
    Circle,
}

/// What the plugin reads of a styled `Ui`: for the ring its style's active corner radius, the
/// rings its role's part states of its own, and the indicator that part is, with
/// `spacing.icon_width`, its width; for a text field's blink its style's caret.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScopeLook {
    radius: CornerRadius,
    /// The corners round egui's own `Slider`, not round the box of its number, in a slider's
    /// scope, whose style holds the rail's; the box's own are told where the scope gives it a push
    /// button's corners (`OwnSliders`).
    slider: Option<CornerRadius>,
    rings: PartRings,
    /// Whether [`PartRings::whole`] waits for the control's box ([`holds_others`]).
    holds_others: bool,
    /// Of an editable combo box's scope the rings round what is no text field in it, its arrow,
    /// where the theme states them ([`ring_as_editable_combo_box`]).
    arrow: Option<PartRings>,
    indicator: Option<(Indicator, f32)>,
    /// The caret of a text field in it ([`crate::caret::end_pass`]).
    cursor: egui::style::TextCursorStyle,
}

impl ScopeLook {
    /// The look of a scope of `role` in `style`, made from the scheme's `base`, whose part states
    /// `rings`.
    pub(crate) fn of(
        role: crate::Role,
        style: &egui::Style,
        base: &egui::Style,
        rings: PartRings,
    ) -> Self {
        let indicator = match role {
            crate::Role::Checkbox => Some(Indicator::Square),
            crate::Role::Radio => Some(Indicator::Circle),
            _ => None,
        };
        Self {
            radius: style.visuals.widgets.active.corner_radius,
            slider: (role == crate::Role::Slider)
                .then_some(base.visuals.widgets.active.corner_radius),
            rings,
            holds_others: holds_others(role),
            arrow: None,
            indicator: indicator.map(|kind| (kind, style.spacing.icon_width)),
            cursor: style.visuals.text_cursor,
        }
    }

    /// The corners of the ring round `widget`: egui's `Slider` senses drags alone, the box of its
    /// number clicks too (egui-0.38.0 `src/widgets/slider.rs`, `src/widgets/drag_value.rs`).
    fn corners(&self, widget: &egui::WidgetRect) -> CornerRadius {
        self.slider
            .filter(|_| !widget.sense.senses_click())
            .unwrap_or(self.radius)
    }

    /// The look of a caller's own `style`: the scheme's ring round the whole widget.
    pub(crate) fn own(style: &egui::Style) -> Self {
        Self {
            radius: style.visuals.widgets.active.corner_radius,
            slider: None,
            rings: PartRings::default(),
            holds_others: false,
            arrow: None,
            indicator: None,
            cursor: style.visuals.text_cursor,
        }
    }
}

/// The corners of a focus ring's inner edge as the theme states them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RingCorners {
    /// Top-left, top-right, bottom-right, bottom-left.
    Radii([f32; 4]),
    /// Half the ring's shorter side.
    Pill,
}

/// Spec §6.18: the ring from its colour, width and offsets. A non-finite width or offset is
/// egui's own value — no ring — with a `Note::ValueSanitised` per leaf, and so is one the theme
/// states none of; a stated zero width is no ring and no note, as a zero width is no band in
/// gpui's `focus_band_on` (`connectors/native-theme-gpui/src/colors.rs`). The offset is kept
/// signed and unclamped: negative means inside the edge (`docs/platform-facts.md:1110`).
pub(crate) fn build_focus_ring_from(
    src: &FocusRingSource,
    notes: &mut Vec<Note>,
) -> Option<FocusRing> {
    let mut finite = true;
    for (v, path) in [src.width, src.offset, src.sides].into_iter().flatten() {
        if !v.is_finite() {
            push_note(notes, Note::ValueSanitised { path });
            finite = false;
        }
    }
    let (Some(color), Some((width, _)), Some((offset, _))) = (src.color, src.width, src.offset)
    else {
        return None;
    };
    if !finite || width <= 0.0 {
        return None;
    }
    let width = clamp_length(width);
    // the second ring where its width is positive; a non-finite one draws none, reported
    let inner = src.inner.and_then(|(color, (w, path))| {
        if !w.is_finite() {
            push_note(notes, Note::ValueSanitised { path });
        }
        (w.is_finite() && w > 0.0).then(|| egui::Stroke::new(clamp_length(w), to_color32(color)))
    });
    // the stated corners are the ring's rect's, the line the offset places (0.8.0 spec §2,
    // `FocusIndicator`), laid at whole points on that rect ([`ring_corners`])
    let corners = src
        .corners
        .and_then(|corners| finite_corners(corners, src.corners_path, notes));
    // a control whose own corners are not finite has square ones, as egui's zero
    let around = src.around.map(|(corners, path)| {
        finite_corners(corners, path, notes).unwrap_or(RingCorners::Radii([0.0; 4]))
    });
    // a transition no curve can be drawn of: the ring is there and gone at once, reported
    let [motion, exit] = [&src.motion, &src.exit].map(|motion| match *motion {
        Ok(motion) => motion,
        Err(Unmapped(path)) => {
            push_note(notes, Note::Unmapped { path });
            None
        }
    });
    // edges that come from nowhere finite stand in their place, reported
    let travel = src.travel.and_then(|(travel, path)| {
        let finite = travel.iter().all(|by| by.is_finite());
        if !finite {
            push_note(notes, Note::ValueSanitised { path });
        }
        finite.then_some(travel.map(clamp_length))
    });
    Some(FocusRing {
        stroke: egui::Stroke::new(width, to_color32(color)),
        offset,
        sides: src.sides.map_or(offset, |(sides, _)| sides),
        keyboard_only: src.keyboard_only,
        inner,
        corners,
        around,
        timeout: src.timeout_ms.map(|ms| f64::from(ms) / 1000.0),
        travel: travel.unwrap_or_default(),
        motion,
        exit,
    })
}

/// `corners`, whose home is `path`, where every radius is finite; else none and a
/// [`Note::ValueSanitised`].
fn finite_corners(
    corners: RingCorners,
    path: &'static str,
    notes: &mut Vec<Note>,
) -> Option<RingCorners> {
    if let RingCorners::Radii(radii) = corners
        && radii.iter().any(|r| !r.is_finite())
    {
        push_note(notes, Note::ValueSanitised { path });
        return None;
    }
    Some(corners)
}

/// The one temporary `Context` data entry per viewport holding this pass's scope records and
/// registered focus shapes (spec §6.18; §4.3). One entry, not one per `Ui`: egui's garbage
/// collection gathers only the elements it can serialize and skips a temporary value
/// (`egui/src/util/id_type_map.rs:712-722`); its `gc` scope walks that gathered map (`:728-729`).
/// So the install plugin drops a viewport's entry itself once egui has closed the viewport.
#[derive(Clone, Default)]
pub(crate) struct FocusEntry {
    /// The viewport the entry belongs to, which its key hashes: the plugin finds an entry
    /// written before it saw that viewport's input by this field.
    pub(crate) viewport: egui::ViewportId,
    /// `Context::cumulative_pass_nr` of the pass the lists belong to.
    pub(crate) pass_nr: u64,
    /// Each styled `Ui`'s `unique_id` with what the ring reads of it: a role's cell
    /// (`native_scope`, `native_set_style`) or a caller's own style
    /// (`native_set_style_with_ring`).
    pub(crate) scopes: Vec<(Id, ScopeLook)>,
    /// `register_focus_shape`'s outlines: widget id, rect, radius.
    pub(crate) shapes: Vec<(Id, Rect, CornerRadius)>,
    /// `register_focus_item`'s: widget id, the item's rect and radius, where it may be shown.
    items: Vec<(Id, Rect, CornerRadius, Rect)>,
    /// `register_focus_container`'s: widget id, the whole control's rect, where it may be shown.
    containers: Vec<(Id, Rect, Rect)>,
    /// The popups' layers, each with its role ([`crate::register_popup`]).
    pub(crate) popups: Vec<(egui::LayerId, crate::Role)>,
    /// The popups' layers in which a click ran an item ([`crate::linger_popup`]).
    pub(crate) ran: Vec<egui::LayerId>,
    /// The popovers' layers, each with its arrow's tip ([`crate::grow_popup_from`]).
    pub(crate) tips: Vec<(egui::LayerId, egui::Pos2)>,
    /// The layers drawn at an opacity and an offset ([`crate::draw_layer_at`]).
    pub(crate) looks: Vec<crate::popups::LayerLook>,
    /// The windows that enter as a dialog does ([`crate::NativeThemeUiExt::native_entrance`]).
    pub(crate) entering: Vec<egui::LayerId>,
    /// The popups to land on KDE's place on X11 ([`crate::place_popup`]).
    pub(crate) placing: Vec<crate::popups::place::Asked>,
}

impl FocusEntry {
    /// An empty entry for `viewport`.
    fn of(viewport: egui::ViewportId) -> Self {
        Self {
            viewport,
            ..Self::default()
        }
    }

    /// Empties every list when the entry belongs to an earlier pass (spec §6.18).
    pub(crate) fn begin(&mut self, pass_nr: u64) {
        if self.pass_nr != pass_nr {
            self.scopes.clear();
            self.shapes.clear();
            self.items.clear();
            self.containers.clear();
            self.popups.clear();
            self.ran.clear();
            self.tips.clear();
            self.looks.clear();
            self.entering.clear();
            self.placing.clear();
            self.pass_nr = pass_nr;
        }
    }
}

/// The entry's key for the current viewport (spec §4.3): per viewport, because an immediate
/// viewport runs a pass nested inside its parent's and `cumulative_pass_nr` is counted per
/// viewport (`egui/src/context.rs:1781-1793`).
pub(crate) fn focus_key(ctx: &Context) -> Id {
    focus_key_of(ctx.viewport_id())
}

/// The entry's key for `viewport`.
fn focus_key_of(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/focus", viewport))
}

/// The key under which a pass of `viewport` keeps the focused text field of a `Role::Input`
/// scope for the next pass's input (K264).
fn field_key_of(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/focused field", viewport))
}

/// The key under which a pass of `viewport` keeps the text areas it framed
/// ([`mark_text_area`]).
fn text_areas_key_of(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/text areas", viewport))
}

/// Records the field `id` as a text area for the pass, the field [`crate::text_area_frame`]
/// gives its frame: egui's `TextEdit` keeps no word of whether it is multi-line where another
/// crate may read it.
pub(crate) fn mark_text_area(ctx: &Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    let key = text_areas_key_of(ctx.viewport_id());
    ctx.data_mut(|d| {
        let areas = d.get_temp_mut_or_default::<(u64, Vec<Id>)>(key);
        if areas.0 != pass {
            *areas = (pass, Vec::new());
        }
        if !areas.1.contains(&id) {
            areas.1.push(id);
        }
    });
}

/// Whether `id` was framed as a text area in this pass ([`mark_text_area`]).
fn is_text_area(ctx: &Context, id: Id) -> bool {
    let key = text_areas_key_of(ctx.viewport_id());
    ctx.data(|d| d.get_temp::<(u64, Vec<Id>)>(key))
        .is_some_and(|(pass, areas)| pass == ctx.cumulative_pass_nr() && areas.contains(&id))
}

/// Records for the next pass the focused widget where it is a text field (a `TextEdit`, which
/// keeps its state under its id) inside `ui`, a `Role::Input` scope's `Ui` whose contents were
/// added: at an Escape in that pass's input, which egui takes the focus away on (egui-0.38.0
/// `src/memory/mod.rs`, `Focus::begin_pass`) where the field does not take the key itself (its
/// `EventFilter::escape`), the plugin gives the field the focus back before the pass's widgets
/// run, so the field keeps it with its text, cursor and selection, the key not reaching it,
/// and what is around it still sees the key, a dialog closing at it: KDE's `QLineEdit`,
/// `QPlainTextEdit` and `QTextEdit` ignore Escape and pass it on (kde-more.md K264).
/// `first` is the count of widgets on `ui`'s layer before the contents were added
/// ([`widgets_laid`]). `keys` is what the theme states of a field of one line
/// (`input.interaction`) and of a text area (`text_area.interaction`): a field whose frame
/// [`crate::text_area_frame`] gave in this pass is a text area. Where they say so, Home and End
/// without a modifier are taken out of that pass's input: AppKit's fields leave the caret where
/// it is (macos-rows.md F2I-1.1, F2I-2.1).
pub(crate) fn mark_focused_field(ui: &egui::Ui, first: usize, keys: [FieldKeys; 2]) {
    let Some((id, is_area)) = focused_field(ui, first) else {
        return;
    };
    let [line, area] = keys;
    let ruled = if is_area { area } else { line };
    if ruled != FieldKeys::default() {
        let ctx = ui.ctx();
        let key = field_key_of(ctx.viewport_id());
        ctx.data_mut(|d| d.insert_temp(key, (id, ruled)));
    }
}

/// What the theme states of the keys of a text field that egui's `TextEdit` does otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FieldKeys {
    /// The field keeps the focus at Escape.
    pub(crate) keeps_escape: bool,
    /// Home and End do not move the caret.
    pub(crate) still_at_ends: bool,
}

impl FieldKeys {
    /// Of a field of one line: Escape by Qt (kde-more.md K264), GTK's entry (gnome-rows.md
    /// GN-23) and AppKit (macos-rows.md F2I-1.7).
    pub(crate) fn of_line(stated: Option<InputInteraction>) -> Self {
        Self {
            keeps_escape: matches!(
                stated,
                Some(
                    InputInteraction::QLineEdit
                        | InputInteraction::GtkEntry
                        | InputInteraction::NsTextField
                )
            ),
            still_at_ends: stated == Some(InputInteraction::NsTextField),
        }
    }

    /// Of a text area: a GTK text view's Escape is not measured.
    pub(crate) fn of_area(stated: Option<InputInteraction>) -> Self {
        let line = Self::of_line(stated);
        Self {
            keeps_escape: line.keeps_escape && stated != Some(InputInteraction::GtkEntry),
            ..line
        }
    }
}

/// A key event of Home or End with no modifier.
fn is_end_key(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::Home | egui::Key::End,
            modifiers,
            ..
        } if !modifiers.any()
    )
}

/// The focused widget where it is a text field (a `TextEdit`) that `ui`'s contents added, and
/// whether it is a text area ([`mark_text_area`]), as [`mark_focused_field`] takes them.
pub(crate) fn focused_field(ui: &egui::Ui, first: usize) -> Option<(Id, bool)> {
    let ctx = ui.ctx();
    let id = ctx.memory(|m| m.focused())?;
    egui::TextEdit::load_state(ctx, id)?;
    // the field as this pass registered it, read without `Context::read_response`, which lets
    // go of a focus that a press elsewhere in the pass asks off: one of the widgets the contents
    // added on the scope's layer, by its place in the layer's order, so a field in a scroll area
    // counts wherever it stands, scrolled out of view too
    let layer = ui.layer_id();
    let inside = ctx.viewport(|viewport| {
        let widgets = &viewport.this_pass.widgets;
        let added = widgets.get_layer(layer).count();
        widgets
            .order(id)
            .is_some_and(|(on, at)| on == layer && (first..added).contains(&at))
    });
    inside.then(|| (id, is_text_area(ctx, id)))
}

/// How many widgets this pass has registered on `ui`'s layer so far.
pub(crate) fn widgets_laid(ui: &egui::Ui) -> usize {
    let layer = ui.layer_id();
    ui.ctx()
        .viewport(|viewport| viewport.this_pass.widgets.get_layer(layer).count())
}

/// A press of Escape with no modifier, the key egui takes the focus away on.
fn is_escape(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::Escape,
            pressed: true,
            modifiers,
            ..
        } if !modifiers.any()
    )
}

/// A press of a key egui's `Focus::begin_pass` moves the focus on where the focused widget's
/// filter does not take it: an arrow or Tab (egui-0.38.0 `src/memory/mod.rs`).
fn moves_focus(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::ArrowUp
                | egui::Key::ArrowDown
                | egui::Key::ArrowLeft
                | egui::Key::ArrowRight
                | egui::Key::Tab,
            pressed: true,
            ..
        }
    )
}

/// `write` on the current viewport's entry of this pass, an earlier pass's lists emptied. The pass
/// number and the key are read before `data_mut` is entered: no `Context` accessor inside
/// another (spec §10.3).
pub(crate) fn with_entry<R>(ctx: &Context, write: impl FnOnce(&mut FocusEntry) -> R) -> R {
    let (pass_nr, viewport) = (ctx.cumulative_pass_nr(), ctx.viewport_id());
    let key = focus_key_of(viewport);
    ctx.data_mut(|data| {
        let entry = data.get_temp_mut_or_insert_with(key, || FocusEntry::of(viewport));
        entry.begin(pass_nr);
        write(entry)
    })
}

/// Record that `ui_id` was styled as `look` says, for this pass. With `replace`, a second record for the same
/// `Ui` replaces the first (spec §6.18), at the cost of a scan of the pass's records; without it
/// the record is pushed, for a `Ui` created in this pass, whose `unique_id` no earlier record
/// holds (`egui/src/ui.rs:252-260`).
pub(crate) fn record_scope(ctx: &Context, ui_id: Id, look: ScopeLook, replace: bool) {
    with_entry(ctx, |entry| {
        let slot = if replace {
            entry.scopes.iter_mut().find(|(id, _)| *id == ui_id)
        } else {
            None
        };
        match slot {
            Some(slot) => slot.1 = look,
            None => entry.scopes.push((ui_id, look)),
        }
    });
}

/// Tell the install plugin the outline of widget `id`'s focus ring for **this pass**, when
/// it is not a rounded rectangle around the widget's own rect — a switch's track inside a
/// widget that also holds its label, a composite whose focus belongs to one part. A widget
/// whose outline is its rect needs no call: the ring takes the corner radius of the
/// innermost styled scope around it ([`NativeThemeUiExt::native_scope`](crate::NativeThemeUiExt::native_scope),
/// [`NativeThemeUiExt::native_set_style`](crate::NativeThemeUiExt::native_set_style) or
/// [`NativeThemeUiExt::native_set_style_with_ring`](crate::NativeThemeUiExt::native_set_style_with_ring)), or outside any the
/// radius of the root `Ui`'s style at the end of the pass, normally the base style's (spec §6.18).
/// `rect` is the shape the ring surrounds (the ring is still offset from it by
/// `focus_ring.offset`) and `corner_radius` its radius. Call it after the
/// widget's `Response` exists, in the same pass, outside any other `Context`
/// accessor closure.
///
/// Stored in the viewport's one temporary focus entry (`IdTypeMap::insert_temp`,
/// `egui/src/util/id_type_map.rs:425`), keyed `Id::unique(("native-theme-egui/focus",
/// ctx.viewport_id()))` (`egui/src/context.rs:3949`), beside spec §6.18's scope records and that
/// viewport's `ctx.cumulative_pass_nr()` (`egui/src/context.rs:1781-1793`). The first registration of a new
/// pass empties the entry's lists, and the plugin reads them only in the pass they hold, so
/// a shape registered in an earlier pass — by a widget no longer drawn, or drawn elsewhere —
/// is ignored, and the entry never holds more than one pass's shapes. A `rect` that is not finite (`Rect::is_finite`,
/// `emath/src/rect.rs:524`) is not stored, but for `Rect::NOTHING`, with which the widget has no
/// ring: the stop of a whole view, say, whose frame shows the focus. Needs no atlas: without an install plugin the
/// entry is simply never read, and once one is installed it lets the entry go when egui closes
/// the viewport, as it does every viewport's.
pub fn register_focus_shape(ctx: &Context, id: Id, rect: Rect, corner_radius: CornerRadius) {
    if !rect.is_finite() && rect != Rect::NOTHING {
        return;
    }
    with_entry(ctx, |entry| entry.shapes.push((id, rect, corner_radius)));
}

/// Tell the install plugin that widget `id` stands, for **this pass**, for the item `rect` of a
/// view, its corners `corner_radius`: a cell for its table's row. The ring of the part the
/// widget's role states it on (`list.row`, `sidebar.item`) goes round `rect`, whatever
/// [`register_focus_shape`] said of the widget, and may be painted as far as it reaches past
/// `shown`, where the view shows its items, but at a side that cuts `rect`; round a `rect` wholly
/// outside `shown` there is none. A rect that is not finite is not stored.
pub fn register_focus_item(
    ctx: &Context,
    id: Id,
    rect: Rect,
    corner_radius: CornerRadius,
    shown: Rect,
) {
    if rect.is_finite() && shown.is_finite() {
        with_entry(ctx, |entry| {
            entry.items.push((id, rect, corner_radius, shown));
        });
    }
}

/// Tell the install plugin that widget `id` is, for **this pass**, a part of the control whose
/// box is `rect`: a handle of its slider, a cell of its table. The ring the theme states on the
/// part that holds that whole control (`slider.container`, `switch.container`, `list.container`,
/// `sidebar.container`) goes round `rect`, beside the ring of the widget's own part and also
/// where [`register_focus_shape`] gave it none, and may be painted past `shown`, where the control
/// is shown, as an item's is past its view ([`register_focus_item`]). In a list's or a side bar's scope, which holds widgets of
/// the application's own too, and in a slider's, which holds its number, only a widget told here
/// has that ring. A rect that is not finite is not stored.
pub fn register_focus_container(ctx: &Context, id: Id, rect: Rect, shown: Rect) {
    if rect.is_finite() && shown.is_finite() {
        with_entry(ctx, |entry| entry.containers.push((id, rect, shown)));
    }
}

/// Ring a widget focused in `ui` for **this pass** as an editable combo box's field: with the
/// indicator the installed theme states for an editable combo box (`combo_box.edit_focus`,
/// kde-more.md K948), else with the plain combo box's part's (`combo_box.field`'s focus), as
/// the model's `ComboBoxWidget::edit_focus` says, in place of the ring of the role whose scope
/// `ui` is; the ring keeps `ui`'s style's corner radius. What is focused in `ui` and is no text
/// field, which keeps an `egui::text_edit::TextEditState`, is its arrow, ringed with
/// `combo_box.edit_arrow_focus` where the theme states it (gnome-rows.md GN-92.28), else as the
/// field; the parts the two rings go round are named with [`register_focus_shape`]. Call it on
/// the `Ui` of the field's
/// scope ([`NativeThemeUiExt::native_scope`](crate::NativeThemeUiExt::native_scope)), whose
/// record it replaces for the whole `Ui`, as
/// [`NativeThemeUiExt::native_set_style`](crate::NativeThemeUiExt::native_set_style) does. With
/// no atlas installed it does nothing.
pub fn ring_as_editable_combo_box(ui: &egui::Ui) {
    let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
        return;
    };
    let styles = atlas.styles(ui.ctx());
    let mut look = ScopeLook::of(
        crate::Role::Input,
        ui.style(),
        &styles.base,
        styles.edit_rings,
    );
    look.arrow = styles.edit_arrow_rings;
    record_scope(ui.ctx(), ui.unique_id(), look, true);
}

/// The pixels `path.control_box().expand()` can add to a glyph outline's width or height
/// (`epaint-0.38.0/src/text/font_face.rs:147-149`): kurbo's `Rect::expand` floors one side and
/// ceils the other outward (`kurbo-0.13.1/src/rect.rs:430-442`, the kurbo epaint reaches
/// through `vello_cpu`), adding less than one pixel on each.
const GLYPH_BOX_ROUNDING: usize = 2;

/// The narrowest font atlas in which a glyph of [`egui::epaint::text::MAX_GLYPH_SIZE`] stays
/// inside the atlas's image once the atlas overflows. epaint's atlas is `max_texture_side` =
/// `W` wide; its image starts 32 rows tall and doubles while a row would end at or past its
/// last row, as long as the row ends within `max(W, H)` rows, `H` the image's height
/// (`TextureAtlas::allocate`, `ColorImage::grow_to_min_height`,
/// `epaint-0.38.0/src/texture_atlas.rs`, `src/image.rs`). A row that would end past that
/// restarts at row `H / 3` without growing the image, and the glyph's `h` rows are written from
/// there (`GlyphAtlas::allocate_bitmap`, `src/text/glyph_atlas.rs`), past the image's end where
/// fewer are left, which `ColorImage`'s indexing asserts, a panic. A row overflows only where it
/// starts below `W − h`, inside the image, so then `H > W − h`, a power of two. From 2048 px
/// wide, with `h` ≤ 1024: `H > 1024`, so `H` ≥ 2048, and `H / 3 + 1024` ≤ `H`. Narrower, with
/// `h` ≤ `W / 3`: `H > 2W/3`, and `H / 3 + W / 3` < `H / 3 + H / 2` < `H`; so `W / 3` is the
/// side there ([`derive_text_size_cap`]).
const FULL_GLYPH_ATLAS_WIDTH: usize = 2048;

/// How many pixels per em TrueType hinting can add to the size it draws at: skrifa's
/// interpreter rounds the pixels per em to an integer for a face whose `head` does not allow
/// fractional sizes (`skrifa-0.44.0/src/outline/glyf/mod.rs:175-186`), through
/// `F26Dot6::from_f64`, which rounds to the nearest 1/64
/// (`font-types-0.12.4/src/fixed.rs:316-321`), then `F26Dot6::round`, to the nearest integer,
/// half up (`:51-53`): at most 1/2 + 1/128.
const HINTED_PPEM_ROUNDING: f32 = 0.5 + 1.0 / 128.0;

/// [`ThemeAtlas::text_size_cap`]'s derivation (M7-04; the egui part of the 0.8.3 spec, E1):
/// the side of the largest glyph epaint draws, less [`GLYPH_BOX_ROUNDING`] and the glyph's
/// growth under [`HINTED_PPEM_ROUNDING`], over the glyph's extent at one point,
/// `pixels_per_point × extent.em`, floored; the lower of the widest glyph's cap and the
/// tallest's. That side is [`egui::epaint::text::MAX_GLYPH_SIZE`], 1024 px, past which epaint
/// skips a glyph in either direction (`GlyphAtlas::allocate_bitmap`,
/// `epaint-0.38.0/src/text/glyph_atlas.rs:392-394`), so a larger one is not drawn; and a third
/// of `max_texture_side`, the font atlas's width (`epaint-0.38.0/src/text/glyph_atlas.rs:221`),
/// where that is under [`FULL_GLYPH_ATLAS_WIDTH`]: epaint asserts that a glyph fits the width
/// (`TextureAtlas::allocate`, `epaint-0.38.0/src/texture_atlas.rs:226-231`), and a full atlas
/// writes a glyph from a third of its height down, in which a glyph taller than a third of
/// the width can reach past the image's end ([`FULL_GLYPH_ATLAS_WIDTH`]). `None` where a
/// cap is not a positive normal `f32`: an atlas too narrow for the slack, a `pixels_per_point`
/// or extent that is zero, negative or not finite, or a cap below one point.
///
/// Hinting moves outline points under the target epaint hints for by default
/// (`HintingTarget::default`, `epaint/src/text/fonts.rs:310-313`: smooth, not light,
/// `preserve_linear_metrics`, `:376-384`), each engine chosen by skrifa's `AutoFallback`
/// (`skrifa-0.44.0/src/outline/hint.rs:27-34`), within these limits: the CFF hinter hints only
/// `y` and scales `x` (`cff/hint.rs:1055-1078`); the autohinter fits nothing horizontally for a
/// script of the default group (`autohint/metrics/mod.rs:364`, `:380-386`); the TrueType
/// interpreter runs every glyph program in backward-compatibility mode under
/// `preserve_linear_metrics` (`glyf/hint/engine/dispatch.rs:41-43`), in which its two point
/// movers move nothing horizontally (`glyf/hint/zone.rs:417-468`, `:476-505`). Not bounded,
/// because the source states no bound for them: every vertical fitting; the TrueType `ISECT`
/// instruction, which sets a point to the intersection of two lines with no
/// backward-compatibility check (`glyf/hint/engine/outline.rs:611-663`); the autohinter's
/// other script groups (CJK, Indic), fitted horizontally; and a face whose
/// `FontTweak::hinting_target` the application changed. Where the side is `MAX_GLYPH_SIZE`,
/// a `max_texture_side` of at least 2048, a glyph such hinting moves past it at a size just
/// under the cap is one glyph epaint skips; the program goes on.
pub(crate) fn derive_text_size_cap(
    max_texture_side: usize,
    pixels_per_point: f32,
    largest: LargestGlyph,
) -> Option<f32> {
    let side = if max_texture_side < FULL_GLYPH_ATLAS_WIDTH {
        max_texture_side.checked_div(3)?
    } else {
        max_texture_side.min(egui::epaint::text::MAX_GLYPH_SIZE)
    };
    let side = side.saturating_sub(GLYPH_BOX_ROUNDING);
    let side = f32::from(u16::try_from(side).ok()?); // at most 1022: exact
    let cap_of = |extent: GlyphExtent| {
        let room = side - HINTED_PPEM_ROUNDING * extent.unscaled_em;
        let cap = (room / (pixels_per_point * extent.em)).floor();
        (cap.is_normal() && cap >= 1.0).then_some(cap)
    };
    Some(cap_of(largest.width)?.min(cap_of(largest.height)?))
}

/// Whether a text size of `style` — a `text_styles` entry or `override_font_id` — is above `cap`.
fn exceeds_cap(style: &egui::Style, cap: f32) -> bool {
    style
        .text_styles
        .values()
        .chain(style.override_font_id.as_ref())
        .any(|font| font.size > cap)
}

/// Lower every text size of `style` above `cap` to it (M7-04).
pub(crate) fn clamp_text_sizes(style: &mut egui::Style, cap: f32) {
    for font in style
        .text_styles
        .values_mut()
        .chain(style.override_font_id.as_mut())
    {
        if font.size > cap {
            font.size = cap;
        }
    }
}

/// `style` with every text size above `cap` lowered to it: the same `Arc` when none is, a
/// copy only in that pathological case (M7-04).
pub(crate) fn capped(style: Arc<egui::Style>, cap: Option<f32>) -> Arc<egui::Style> {
    match cap {
        Some(cap) if exceeds_cap(&style, cap) => {
            let mut next = egui::Style::clone(&style);
            clamp_text_sizes(&mut next, cap);
            Arc::new(next)
        }
        _ => style,
    }
}

/// Derive the atlas's text-size cap for a pass, store it, and lower every size above it in both
/// base styles the `Context` holds (M7-04). `style_of` (`egui/src/context.rs:2221`) is an `Arc`
/// clone; `set_style_of` (`:2250`) runs only for a style with a size above the cap, so a pass
/// writes nothing unless a size needs lowering. Checked every pass, not only when an input
/// changed: a re-install of the same atlas writes its uncapped base styles again.
pub(crate) fn cap_text_sizes(
    ctx: &Context,
    atlas: &ThemeAtlas,
    max_texture_side: usize,
    pixels_per_point: f32,
) -> Option<f32> {
    let cap = atlas
        .largest_glyph()
        .and_then(|largest| derive_text_size_cap(max_texture_side, pixels_per_point, largest));
    atlas.set_text_size_cap(cap);
    if let Some(cap) = cap {
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            let style = ctx.style_of(theme);
            if exceeds_cap(&style, cap) {
                let next = capped(Arc::clone(&style), Some(cap));
                replace_base(ctx, theme, &style, next);
            }
        }
    }
    cap
}

/// Whether the window whose pass runs is active: it has the keyboard focus
/// (`RawInput::focused`, which egui copies into `InputState::raw`,
/// `egui/src/input_state/mod.rs`). Before the first pass `InputState::raw` is
/// `RawInput::default()`, whose `focused` is `true` (`egui/src/data/input/raw_input.rs`), so a
/// window is active until a pass says otherwise; `InputState::focused` is `false` there instead.
pub(crate) fn window_active(ctx: &Context) -> bool {
    ctx.input(|i| i.raw.focused)
}

/// The base style the atlas set last for one scheme (E9): `set`, the style itself, held
/// strongly so that `Context::style_mut_of`, which mutates through `Arc::make_mut`
/// (`egui/src/context.rs`), copies it and an application's edit shows as another `Arc`; and
/// `from`, the base of the pair it was made from.
#[derive(Clone)]
pub(crate) struct BaseRecord {
    set: Arc<egui::Style>,
    from: Arc<egui::Style>,
}

/// The `Context` data key of one scheme's [`BaseRecord`]. Kept in `Context` data, as the atlas
/// is, so that `install` writes it before the plugin exists and a hook reads it without the
/// plugin's lock.
fn base_record_key(theme: egui::Theme) -> Id {
    match theme {
        egui::Theme::Dark => Id::unique("native-theme-egui/base-style/dark"),
        egui::Theme::Light => Id::unique("native-theme-egui/base-style/light"),
    }
}

fn base_record(ctx: &Context, theme: egui::Theme) -> Option<BaseRecord> {
    ctx.data(|data| data.get_temp::<BaseRecord>(base_record_key(theme)))
}

fn keep_base_record(ctx: &Context, theme: egui::Theme, record: BaseRecord) {
    ctx.data_mut(|data| data.insert_temp(base_record_key(theme), record));
}

/// Set `theme`'s base style, `style`, to `next`, made from it: where `style` is the atlas's own,
/// `next` is recorded as such in its place.
fn replace_base(
    ctx: &Context,
    theme: egui::Theme,
    style: &Arc<egui::Style>,
    next: Arc<egui::Style>,
) {
    ctx.set_style_of(theme, Arc::clone(&next));
    if let Some(record) = base_record(ctx, theme)
        && Arc::ptr_eq(&record.set, style)
    {
        keep_base_record(
            ctx,
            theme,
            BaseRecord {
                set: next,
                ..record
            },
        );
    }
}

/// Both base styles while the blink of the focused text field of the pass's window is the
/// plugin's (`held`, [`crate::caret`]): each that blinks by the times of the atlas's own, for a
/// window `active` or not, shows its caret for an endless time ([`crate::caret::shown`]), and
/// `own` keeps the time it had. Else each that still shows it so has its time back. A style the
/// application gave other times, or a steady caret, is never touched.
fn hold_caret(
    ctx: &Context,
    atlas: Option<&ThemeAtlas>,
    (held, active): (bool, bool),
    own: &mut [Option<f32>; 2],
) {
    for (theme, own) in [egui::Theme::Dark, egui::Theme::Light].into_iter().zip(own) {
        let style = ctx.style_of(theme);
        let cursor = style.visuals.text_cursor;
        let times = (cursor.on_duration, cursor.off_duration);
        if let Some(atlas) = atlas.filter(|_| held) {
            let base = atlas.scheme_in(theme, active).base.visuals.text_cursor;
            if cursor.blink && times == (base.on_duration, base.off_duration) {
                *own = Some(cursor.on_duration);
                replace_base(ctx, theme, &style, crate::caret::shown(&style));
            }
        } else if let Some(on) = own.take()
            && cursor.on_duration.is_infinite()
        {
            let mut next = egui::Style::clone(&style);
            next.visuals.text_cursor.on_duration = on;
            replace_base(ctx, theme, &style, Arc::new(next));
        }
    }
}

/// Set `theme`'s base style to the base of the atlas's pair for an active window or for one
/// that is not active, as `install` does: given the `TextStyle::Name` keys of the style it
/// replaces (spec §7.5) and its text sizes lowered to the atlas's cap (M7-04); and record it as
/// the atlas's own.
pub(crate) fn set_base_style(ctx: &Context, atlas: &ThemeAtlas, theme: egui::Theme, active: bool) {
    let from = Arc::clone(&atlas.scheme_in(theme, active).base);
    let previous = ctx.style_of(theme);
    let set = capped(
        crate::atlas::carry_name_keys(&previous, &from),
        atlas.text_size_cap(),
    );
    ctx.set_style_of(theme, Arc::clone(&set));
    keep_base_record(ctx, theme, BaseRecord { set, from });
}

/// E9: each scheme's base style becomes the pair's for a window that is `active` or not,
/// where the style the `Context` holds is still the one the atlas set last and was made from
/// the other pair. A style the application set or changed stays; no style is set where the
/// pair stays.
fn follow_window(ctx: &Context, atlas: &ThemeAtlas, active: bool) {
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let Some(record) = base_record(ctx, theme) else {
            continue;
        };
        if Arc::ptr_eq(&record.from, &atlas.scheme_in(theme, active).base)
            || !Arc::ptr_eq(&record.set, &ctx.style_of(theme))
        {
            continue;
        }
        set_base_style(ctx, atlas, theme, active);
    }
}

/// [`ThemeAtlas::install`]'s lowering (M7-04), from the inputs of the pass the sizes will be
/// drawn in: inside a pass this plugin saw begin, that pass's own, as `input_hook` recorded
/// them; otherwise, once the viewport has completed a pass (`Context::cumulative_pass_nr`,
/// `egui/src/context.rs:1781`), the last pass's, which the `Context`'s input keeps. Before the
/// first pass nothing is lowered: the input then holds only egui's defaults, a 2048 px texture
/// and one pixel per point (`egui/src/input_state/mod.rs:348-349`), and lowering is one-way,
/// so a cap from them would hold the sizes down on a wider GPU; nothing is drawn before that
/// pass, whose `input_hook` lowers them. Not covered: a `Context`'s first install made inside
/// its very first pass, which this plugin did not see begin and which has completed no pass,
/// lowers nothing until the next pass.
pub(crate) fn cap_at_install(ctx: &Context, atlas: &ThemeAtlas) {
    let in_pass = ctx
        .with_plugin(|plugin: &mut NativeThemePlugin| {
            plugin.passes.last().map(|&(_, side, ppp, _)| (side, ppp))
        })
        .flatten();
    let inputs = in_pass.or_else(|| {
        (ctx.cumulative_pass_nr() > 0)
            .then(|| ctx.input(|i| (i.max_texture_side, i.pixels_per_point())))
    });
    if let Some((max_texture_side, pixels_per_point)) = inputs {
        cap_text_sizes(ctx, atlas, max_texture_side, pixels_per_point);
    }
}

/// Whether `key`, pressed alone, is a modifier or a lock and no key of its own
/// ([`FocusOrigin::read`] has the list's source).
pub(crate) fn is_modifier(key: egui::Key) -> bool {
    use egui::Key;
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
            | Key::CapsLock
            | Key::NumLock
    )
}

/// What one viewport's focus followed (D4): its inputs' kinds and its focused widget.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FocusOrigin {
    /// The last key or pointer event of its input was a key press.
    key_last: bool,
    /// Its previous pass's input held a key press.
    key_before: bool,
    /// This pass's input held a key press.
    key_now: bool,
    /// This pass's input held a pointer button press or a touch's start.
    pointer_now: bool,
    /// The widget that held the focus at the end of its last pass.
    focused: Option<egui::Id>,
    /// Whether that widget's focus followed a key.
    by_key: bool,
    /// Whether the window made active again gives its focus back following no key: where the
    /// installed theme states `FocusTrigger::KeyboardOnly` for its ring (kde-more.md K949,
    /// K1010), set before each [`FocusOrigin::read`]; under no rule stated, the focus keeps its
    /// answer, as egui moves no focus then.
    resets_on_activation: bool,
    /// The time of the last key press since that widget has the focus, the one that brought it
    /// counted; `None` where it has had none ([`FocusOrigin::last_key`]).
    key_at: Option<f64>,
    /// The time of its last key press, whatever had the focus.
    any_key_at: Option<f64>,
    /// Its last press, a key's or the pointer's, was a key's: a pointer move after it, which
    /// clears `key_last`, leaves it.
    pressed_key_last: bool,
    /// Whether `pressed_key_last` held before the pointer's press of this pass.
    key_before_press: bool,
    /// The widget that asked in this pass to be focused as before its press
    /// ([`focus_as_before_press`]).
    as_before_press: Option<egui::Id>,
}

impl FocusOrigin {
    /// One pass's events, in order (decision 4): a key press is a key, but for egui's eight
    /// modifier keys (egui 0.37.0 `src/data/key.rs:253-274`) and its `CapsLock` and `NumLock`
    /// (`:287`, `:290`), which egui-winit sends as `Event::Key` presses (egui-winit 0.37.0
    /// `src/lib.rs:1797-1804`, `:1810-1811`), so a modifier pressed alone is no key. The list
    /// follows gpui's modifier keys: on Wayland a keysym that `is_modifier_key` holds of, Caps
    /// Lock and Num Lock among them (xkeysym 0.2.1 `src/lib.rs:168-176`), reaches gpui as no
    /// key; a pointer button press or a touch's start is the pointer's press; a
    /// pointer move or any other touch event is the pointer; the window made active again
    /// (`Event::WindowFocused(true)`) leaves the focused widget's focus following no key where
    /// `resets_on_activation` holds; every
    /// other event changes nothing. A pass after the first of a frame gets no events (egui 0.37.0
    /// `src/data/input/raw_input.rs:124-143`), so its previous pass is the one that had them.
    fn read(&mut self, events: &[egui::Event]) {
        self.key_before = self.key_now;
        self.key_now = false;
        self.pointer_now = false;
        self.key_before_press = false;
        self.as_before_press = None;
        for event in events {
            match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } => {
                    if !is_modifier(*key) {
                        self.key_last = true;
                        self.key_now = true;
                        self.pressed_key_last = true;
                    }
                }
                egui::Event::PointerButton { pressed: true, .. }
                | egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    ..
                } => {
                    // a finger's press comes as a touch and as a button's
                    self.key_before_press |= self.pressed_key_last;
                    self.pressed_key_last = false;
                    self.key_last = false;
                    self.pointer_now = true;
                }
                egui::Event::PointerMoved(_) | egui::Event::Touch { .. } => self.key_last = false,
                // the window made active again: the focus it gives back follows no key, as
                // `FocusTrigger::KeyboardOnly` states (kde-more.md K949, K1010)
                egui::Event::WindowFocused(true) if self.resets_on_activation => {
                    self.key_last = false;
                    self.by_key = false;
                    self.key_at = None;
                }
                _ => {}
            }
        }
    }

    /// The end of a pass with `focused` the focused widget: where it differs from the stored
    /// one, it is stored with whether its focus followed a key (decision 14): no pointer button
    /// press and no touch in this pass's input, and either a key was the last input, or this
    /// pass's input held a key press, or the previous pass's did (Shift+Tab, an arrow key and
    /// a Tab past the last focusable widget move the focus a pass late, egui 0.37.0
    /// `src/memory/mod.rs:572-574`, `:635-640`, `:665-671`). Returns whether the stored
    /// widget's focus followed a key. A key pressed during a drag, or a key and a click in one
    /// pass or in two passes in a row, can be counted the wrong way; no mechanism change is
    /// made for these. A widget that asked for it ([`focus_as_before_press`]) has the focus by
    /// the key pressed last, where that came before the pass's press with no other press between;
    /// else by none, though it had it by a key before.
    fn settle(&mut self, focused: Option<egui::Id>) -> bool {
        if focused != self.focused {
            self.focused = focused;
            self.by_key = self.key_moved();
            if !self.by_key {
                self.key_at = None;
            }
        }
        let asked = self.as_before_press.take();
        if asked.is_some() && asked == focused {
            self.by_key = self.key_before_press;
            self.key_at = self.any_key_at.filter(|_| self.key_before_press);
        }
        self.by_key
    }

    /// When a key was last pressed since the settled widget ([`FocusOrigin::settle`], called
    /// first) has the focus, this pass at `now` and the key that brought the focus counted, by
    /// the rule of [`FocusOrigin::read`]: a modifier alone is no key; `None` where none was, as
    /// after a click alone. A ring's time (`FocusIndicator::timeout_ms`) runs from it.
    fn last_key(&mut self, now: f64) -> Option<f64> {
        if self.key_now {
            self.key_at = Some(now);
            self.any_key_at = Some(now);
        }
        self.key_at
    }

    /// Whether a focus that moves in this pass follows a key, as [`FocusOrigin::settle`]
    /// decides it.
    fn key_moved(&self) -> bool {
        !self.pointer_now && (self.key_last || self.key_now || self.key_before)
    }

    /// Whether `id`'s focus followed a key: the stored answer where `id` held the focus at the
    /// end of the last pass, else what [`FocusOrigin::settle`] would store for it at the end of
    /// this one. Stores nothing.
    fn by_key_for(&self, id: egui::Id) -> bool {
        if self.focused == Some(id) {
            self.by_key
        } else {
            self.key_moved()
        }
    }

    /// The current item of `id` moved while `id` has the focus, by a key (`by_key`) or by a press:
    /// its focus follows that now. Nothing of a widget that did not hold the focus at the end of
    /// the last pass, whose focus [`FocusOrigin::settle`] decides at the end of this one.
    fn item_moved(&mut self, id: egui::Id, by_key: bool) {
        if self.focused == Some(id) {
            self.by_key = by_key;
            if !by_key {
                self.key_at = None;
            }
        }
    }

    /// When a key was last pressed since `id` has the focus, asked in a pass at `now` before its
    /// end: what [`FocusOrigin::last_key`] gives there. Stores nothing.
    fn last_key_for(&self, id: egui::Id, now: f64) -> Option<f64> {
        if self.key_now {
            Some(now)
        } else {
            self.key_at
                .filter(|_| self.focused == Some(id) || self.key_moved())
        }
    }
}

/// Whether the focus of widget `id` followed a key, as the install plugin decides it for the
/// focus ring (spec §6.18, D4): a widget focused by Tab, Shift+Tab or an arrow key gives `true`;
/// one focused by a click, a touch or the program (`Response::request_focus`) gives `false`.
/// Asked of a widget that has the focus; for one that has not, it is the answer the plugin
/// would give were it focused in this pass. `false` without the install plugin. A widget asks
/// it for its own look of a keyboard focus (`WidgetState::FOCUS_VISIBLE`) where it draws one;
/// call it from widget code, never from inside a plugin's hook.
#[must_use]
pub fn focus_by_key(ctx: &Context, id: Id) -> bool {
    let viewport = ctx.viewport_id();
    ctx.with_plugin(|plugin: &mut NativeThemePlugin| {
        plugin
            .focus_origin
            .get(&viewport)
            .is_some_and(|origin| origin.by_key_for(id))
    }) == Some(true)
}

/// Tell the install plugin that the current item of widget `id`, one focus stop of several items,
/// moved in this pass by a key (`by_key`) or by a press. The plugin takes the widget's focus to
/// follow that from now on ([`focus_by_key`], the focus ring), as it would where each item were a
/// widget of its own that the focus moved to. Without the focus, or without the install plugin, it
/// does nothing; call it from widget code, never from inside a plugin's hook.
pub fn focus_item_moved(ctx: &Context, id: Id, by_key: bool) {
    let viewport = ctx.viewport_id();
    ctx.with_plugin(|plugin: &mut NativeThemePlugin| {
        if let Some(origin) = plugin.focus_origin.get_mut(&viewport) {
            origin.item_moved(id, by_key);
        }
    });
}

/// Let widget `id`, which takes the focus at a pointer's press of **this pass**, have it as by a
/// key where a key was the last thing pressed before, whatever the pointer moved between: its
/// focus ring then shows where the theme rings a keyboard's focus alone, as GTK's `focus-visible`
/// has it (gnome-rows.md GN-92.28), and its time runs from that key (`FocusIndicator::timeout_ms`).
/// A press after another press, no key between them, ends the ring of a widget that had it already
/// (GN-93.3).
/// Without it a press gives the focus by no key. Call it with the widget's own request
/// (`Response::request_focus`), from widget code, never from inside a plugin's hook; without the
/// install plugin it does nothing.
pub fn focus_as_before_press(ctx: &Context, id: Id) {
    let viewport = ctx.viewport_id();
    let _ = ctx.with_plugin(|plugin: &mut NativeThemePlugin| {
        if let Some(origin) = plugin.focus_origin.get_mut(&viewport) {
            origin.as_before_press = Some(id);
        }
    });
}

/// Whether the focus indicator of widget `id`, which has the focus, is still shown by the time
/// its theme gives it, `timeout_ms` (`FocusIndicator::timeout_ms`), as the install plugin decides
/// it for the focus ring: gone that long after the last key press since the widget has the focus,
/// back at the next one; with no key since, as after a click alone, and with no time stated, it
/// stays. Within its time one repaint is asked for, at the moment it goes. `true` without the
/// install plugin. A widget that draws an indicator of its own, a line under its label say
/// ([`crate::focus_underline_of`]), asks it in each pass it would draw it in; call it from widget
/// code, never from inside a plugin's hook.
#[must_use]
pub fn focus_in_time(ctx: &Context, id: Id, timeout_ms: Option<u32>) -> bool {
    let Some(timeout_ms) = timeout_ms else {
        return true;
    };
    let (viewport, now) = (ctx.viewport_id(), ctx.input(|i| i.time));
    let last_key = ctx
        .with_plugin(|plugin: &mut NativeThemePlugin| {
            plugin
                .focus_origin
                .get(&viewport)
                .and_then(|origin| origin.last_key_for(id, now))
        })
        .flatten();
    let Some(last_key) = last_key else {
        return true;
    };
    let left = last_key + f64::from(timeout_ms) / 1000.0 - now;
    if left > 0.0 {
        ctx.request_repaint_after_secs(left as f32);
    }
    left > 0.0
}

/// The install plugin of spec §10.3: the OS colour scheme where the integration reports none, the
/// title bar that follows it, the focus ring of spec §6.18 and the text-size cap of M7-04
/// ([`ThemeAtlas::text_size_cap`]). It holds no theme data — every hook
/// reads the atlas `install` published, so a re-install takes effect with no second
/// registration (egui keeps the first plugin of a type, `egui/src/context.rs:2045`,
/// `egui/src/plugin.rs:206-210`) — only its own bookkeeping: which viewports' input it filled
/// this pass, the last window theme it sent per viewport, what each viewport's focus followed
/// ([`FocusOrigin`]), the cap inputs of each pass in progress, whether it has adopted the
/// focus entries written before it was registered, the click limit it set aside for the pass in
/// progress, and the viewports whose caret it draws ([`crate::caret`]).
#[derive(Default)]
pub(crate) struct NativeThemePlugin {
    /// Per viewport whose input this plugin saw, whether it filled the scheme in its latest
    /// pass; `false` too for the viewport of a focus entry older than the plugin.
    filled: egui::ViewportIdMap<bool>,
    last_sent: egui::ViewportIdMap<egui::SystemTheme>,
    /// Per viewport whose input this plugin saw, what its focus followed.
    focus_origin: egui::ViewportIdMap<FocusOrigin>,
    /// Per viewport, the popups the last pass showed and those that vanish.
    popups: egui::ViewportIdMap<crate::popups::Popups>,
    /// Per viewport, the popup layers moved to KDE's place on X11 ([`crate::popups::place`]).
    placed: egui::ViewportIdMap<Vec<egui::LayerId>>,
    /// The `max_texture_side`, `pixels_per_point` and `RawInput::focused` of each pass in
    /// progress, innermost last: an immediate viewport runs its whole pass, hooks included,
    /// inside its parent's (`egui/src/context.rs:2799-2811`), so the cap one pass derives and
    /// the pair its window's state sets are put back to its parent's when it ends (M7-04, E9).
    passes: Vec<(egui::ViewportId, usize, f32, bool)>,
    /// The widget with the keyboard's focus as the pass ending has it, from `on_end_pass` to
    /// its `output_hook`, where egui's memory is an immediate viewport's parent's again.
    pass_focus: Option<Id>,
    /// Whether the viewports of the focus entries written before this plugin saw their input
    /// have joined `filled`, at the first root pass it sees.
    adopted: bool,
    /// `InputOptions::max_click_duration` as the application has it, while a pass runs with
    /// it set aside (`input_hook`, K193); `None` between passes.
    click_limit: Option<f64>,
    /// Per viewport whose input this plugin saw, whether its latest pass ran with the click
    /// limit set aside (`input_hook`, K193).
    lifted: egui::ViewportIdMap<bool>,
    /// `InputOptions::max_click_dist` as the application has it and the distance set in its
    /// place, while a pass runs with the theme's drag distance (`input_hook`, K544); `None`
    /// between passes.
    click_distance: Option<(f32, f32)>,
    /// Per viewport, the text field whose focus egui lets go of at an Escape in the pass's
    /// input, given back to it before the pass's widgets run (`on_begin_pass`, K264).
    escaped: egui::ViewportIdMap<Id>,
    /// The viewports whose focused text field's caret this plugin draws, as the theme states a
    /// fade or a time-out of its blink ([`crate::caret`]).
    carets: egui::ViewportIdSet,
    /// Per viewport whose pass runs with a press that leaves the focus where it is, the
    /// application's `InputOptions::surrender_focus_on` ([`crate::press_focus`]).
    surrenders: egui::ViewportIdMap<egui::SurrenderFocusOn>,
    /// Per viewport, the focus rings that come or go by a motion ([`rings::Rings`]).
    rings: egui::ViewportIdMap<rings::Rings>,
    /// The shown time of each base style's caret, dark then light, as [`hold_caret`] found it
    /// before it made it endless.
    caret_times: [Option<f32>; 2],
    /// The font provider `setup` registered, kept here so that an install after the
    /// application reset egui's memory, where the `Context`'s data no longer holds it, hands
    /// its names to the provider egui asks ([`crate::fonts::ThemeFonts::of`]).
    pub(crate) fonts: Option<crate::fonts::ThemeFonts>,
}

impl NativeThemePlugin {
    /// Drop the focus entry of every viewport whose input this plugin saw and that egui no
    /// longer has, as egui drops its own state of a closed viewport
    /// (`egui/src/context.rs:2756-2790`, `:2829-2835`), its `last_sent` theme, its focus
    /// origin, and the viewport from `filled`, which is the list scanned. A window reopened under the same id gets
    /// egui's own `SetTheme(SystemDefault)` in its first pass, as egui's new state of it has
    /// sent none (`egui/src/context.rs:2485-2498`), which `output_hook` rewrites.
    ///
    /// egui has no accessor that lists its viewports; it counts one it no longer has as having
    /// completed no pass (`Context::cumulative_pass_nr_for`, `egui/src/context.rs:1788-1793`).
    /// A viewport whose input this plugin saw has begun a pass, so one still open has completed
    /// it unless that pass is in progress now, which only the viewports in `passes` can be.
    /// Call after this pass is pushed, with its viewport.
    ///
    /// An entry can be older than the plugin: [`register_focus_shape`] needs no atlas, and a
    /// pass in progress when the first install registers the plugin records its scopes too. So
    /// at the first root pass's input, when no other pass is in progress, the viewports of all
    /// the entries join the list, found through `IdTypeMap::temp_keys` and `get_temp_raw`
    /// (`egui/src/util/id_type_map.rs:629-634`, `:456-461`); from then on every entry is
    /// written in a pass whose input this plugin sees.
    fn forget_closed_viewports(&mut self, ctx: &Context, viewport: egui::ViewportId) {
        if !self.adopted && viewport == egui::ViewportId::ROOT {
            self.adopted = true;
            let written = ctx.data(|data| {
                data.temp_keys()
                    .filter_map(|key| {
                        data.get_temp_raw(key)?
                            .downcast_ref::<FocusEntry>()
                            .map(|entry| entry.viewport)
                    })
                    .collect::<Vec<_>>()
            });
            for viewport in written {
                self.filled.entry(viewport).or_insert(false);
            }
        }
        let passes = &self.passes;
        let mut closed = Vec::new();
        self.filled.retain(|&viewport, _| {
            let open = viewport == egui::ViewportId::ROOT
                || passes.iter().any(|p| p.0 == viewport)
                || ctx.cumulative_pass_nr_for(viewport) > 0;
            if !open {
                closed.push(viewport);
            }
            open
        });
        if closed.is_empty() {
            return;
        }
        for viewport in &closed {
            self.last_sent.remove(viewport);
            self.focus_origin.remove(viewport);
            self.lifted.remove(viewport);
            self.popups.remove(viewport);
            self.placed.remove(viewport);
            self.escaped.remove(viewport);
            self.surrenders.remove(viewport);
            self.carets.remove(viewport);
            self.rings.remove(viewport);
        }
        ctx.data_mut(|data| {
            for viewport in closed {
                data.remove::<FocusEntry>(focus_key_of(viewport));
                data.remove::<crate::caret_typing::Clock>(crate::caret_typing::clock_key_of(
                    viewport,
                ));
                data.remove::<(Id, FieldKeys)>(field_key_of(viewport));
                data.remove::<bool>(crate::caret::held_key_of(viewport));
                crate::press_focus::forget(data, viewport);
            }
        });
    }

    /// Puts back the application's rule of when a press takes the focus, where a pass of the
    /// viewport set it aside ([`crate::press_focus::hold`]).
    fn settle_surrender(&mut self, ctx: &Context) {
        if let Some(own) = self.surrenders.remove(&ctx.viewport_id()) {
            crate::press_focus::restore(ctx, own);
        }
    }

    /// The click limit of the pass `input` begins (K193). Where the theme states
    /// `timings.long_press_clicks` `true`, a mouse press clicks at its release however long it
    /// was held, as Qt's buttons do (K759: a push button, a tool button and a check box at every
    /// hold of 0.1 to 10 s; K474: a view's row); egui ends a click after
    /// `InputOptions::max_click_duration`, which `Context::begin_pass` copies into the pass's
    /// input state after this hook (egui 0.38.0 `src/context.rs`), so a limit written here
    /// governs the pass. While an atlas without [`Builder::keep_click_limit`] whose theme states
    /// it is installed and no finger touches the viewport — a touch event in the input, or one still down from its
    /// last pass (`InputState::any_touches`; touches are each viewport's own) — the limit is
    /// `f64::INFINITY`; otherwise it is the application's. A touch keeps the limit, as egui's
    /// long touch (`InputState::is_long_touch`) opens a context menu after it.
    ///
    /// A press that began with the limit set aside keeps it set aside while a button is still
    /// down from the viewport's last pass and no new press begins in this one, a finger's touch
    /// or not: the press stays a click and egui reports no long touch for it. egui-winit makes a
    /// press of a finger's first touch (egui-winit 0.38.0 `src/lib.rs`, `State::on_touch`), and
    /// that press is the finger's.
    ///
    /// The application's limit is the option where it is finite, so a limit the application
    /// wrote during a pass in progress (in which an immediate viewport's pass runs) or after a
    /// pass that never reached `output_hook` is the one kept; else the one the pass in progress
    /// set aside; where it is neither the option is left as it is. `output_hook` puts it back.
    ///
    /// [`Builder::keep_click_limit`]: crate::Builder::keep_click_limit
    fn set_click_limit(
        &mut self,
        ctx: &Context,
        input: &egui::RawInput,
        atlas: Option<&ThemeAtlas>,
    ) {
        let viewport = input.viewport_id;
        let touch = input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::Touch { .. }))
            || ctx.input_for(viewport, |i| i.any_touches());
        let pressed = input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::PointerButton { pressed: true, .. }));
        let held = self.lifted.get(&viewport) == Some(&true)
            && !pressed
            && ctx.input_for(viewport, |i| i.pointer.any_down());
        let stated = atlas.is_some_and(|atlas| {
            !atlas.keeps_click_limit()
                && atlas
                    .resolved(ctx)
                    .is_some_and(|r| r.timings.long_press_clicks == Some(true))
        });
        let lift = stated && (held || !touch);
        self.lifted.insert(viewport, lift);
        let set = ctx.options(|o| o.input_options.max_click_duration);
        let Some(own) = set.is_finite().then_some(set).or(self.click_limit) else {
            return;
        };
        self.click_limit = Some(own);
        let limit = if lift { f64::INFINITY } else { own };
        ctx.options_mut(|o| o.input_options.max_click_duration = limit);
    }

    /// The click distance of the pass `input_hook` begins (K544): the theme's
    /// `timings.drag_threshold_px` of the window whose pass runs ([`drag_distance`]), where it
    /// states one, as `InputOptions::max_click_dist`, which `Context::begin_pass` copies into the
    /// pass's input state after the hook (egui 0.38.0 `src/context.rs`). egui counts a press
    /// that moved more than it from where it went down as no click, and so as a drag
    /// (`PointerState::begin_pass`, `press_origin.distance(pos) > max_click_dist`), as KDE's
    /// view starts a drag at a move greater than the distance, not at one equal to it (K544:
    /// at 10, a move of 10 px no drag, 11 a drag). The distance is the application's own where
    /// the theme states none, or none egui can take ([`drag_distance`]).
    ///
    /// KDE measures the move across plus down (K565, K566: at 10, (6, 6) a drag, (5, 5) none),
    /// egui as a straight line, which is never longer: so the theme's distance D is set in a
    /// pass where no move of `input` from its press goes farther than D across plus down, and
    /// D/√2 in one where one does, which that move's straight line, at least its sum over √2,
    /// exceeds; egui keeps a press that moved too far for a click so until its release
    /// (`PointerState::begin_pass`, `has_moved_too_much_for_a_click`).
    ///
    /// The application's own is the option, unless it is the distance the pass in progress set
    /// (an immediate viewport's pass runs inside its parent's), which keeps the one that pass set
    /// aside. `output_hook` puts it back.
    fn set_click_distance(
        &mut self,
        ctx: &Context,
        input: &egui::RawInput,
        atlas: Option<&ThemeAtlas>,
    ) {
        let set = ctx.options(|o| o.input_options.max_click_dist);
        let own = match self.click_distance {
            Some((own, ours)) if ours.to_bits() == set.to_bits() => own,
            _ => set,
        };
        let distance = match atlas
            .and_then(|atlas| atlas.resolved(ctx))
            .and_then(drag_distance)
        {
            Some(distance) if moves_past(ctx, input, distance) => {
                distance * std::f32::consts::FRAC_1_SQRT_2
            }
            Some(distance) => distance,
            None => own,
        };
        self.click_distance = Some((own, distance));
        ctx.options_mut(|o| o.input_options.max_click_dist = distance);
    }
}

/// Whether a move of the pass `input` begins lies farther than `distance` across plus down from
/// the press it follows, as KDE's drag starts (K565, K566): the press held from the viewport's
/// last pass (`PointerState::press_origin`) or one of the pass, up to its release. Only a move
/// before any release of the pass counts: the distance the plugin sets holds for the whole pass,
/// and a press released before such a move, its own moves within the distance across plus down,
/// keeps its click by egui's straight distance; the later press then starts its drag in the next
/// pass that moves it.
fn moves_past(ctx: &Context, input: &egui::RawInput, distance: f32) -> bool {
    let mut origin = ctx.input_for(input.viewport_id, |i| i.pointer.press_origin());
    let mut past = false;
    let mut released = false;
    for event in &input.events {
        match *event {
            egui::Event::PointerButton { pos, pressed, .. } => {
                origin = pressed.then_some(pos);
                released |= !pressed;
            }
            egui::Event::PointerMoved(pos) => {
                if let Some(at) = origin.filter(|_| !released) {
                    past |= (pos.x - at.x).abs() + (pos.y - at.y).abs() > distance;
                }
            }
            _ => {}
        }
    }
    past
}

/// The passes egui may run in a frame once an atlas whose theme states Qt's item view
/// (`list.interaction` `QtItemView`) is installed: a view's key shows the row it
/// reaches in the key's own frame, as KDE's (K569), where the key's pass asks the scroll, the
/// next lays the row at the place egui's scroll gives, and a row taller than the view needs a
/// third at the offset that shows its top (native-theme-egui-widgets' table, `Cursor::offset`).
pub(crate) const PASSES: std::num::NonZeroUsize = std::num::NonZeroUsize::MIN.saturating_add(2);

/// Raises `Options::max_passes` to [`PASSES`] where the application has fewer, at the first
/// install into `ctx` of an atlas whose theme states Qt's item view alone (`ThemeAtlas::install`
/// calls it for such an atlas only; a mark in its data, which `ThemeAtlas::clear` leaves):
/// egui reads it once as a frame begins (egui 0.38.0 `src/context.rs`, `Context::run_dyn`).
/// More are kept, and a value the application sets after the first install is never touched
/// again, by another install, another atlas or the watcher's.
pub(crate) fn raise_passes(ctx: &Context) {
    let raised = Id::unique("native-theme-egui/passes-raised");
    if ctx.data(|d| d.get_temp::<bool>(raised)).is_some() {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(raised, true));
    if ctx.options(|o| o.max_passes) < PASSES {
        ctx.options_mut(|o| o.max_passes = PASSES);
    }
}

/// The distance a press moves, in points, before it is a drag and no click, as egui's
/// `InputOptions::max_click_dist` takes it: `r`'s `timings.drag_threshold_px` (K83: KDE's
/// `[KDE] StartDragDist`, 10 by default; K544), where it is finite and not negative; one that
/// is negative or not finite is none, reported where the atlas is built (`Note::ValueSanitised`).
pub(crate) fn drag_distance(r: &native_theme::ResolvedTheme) -> Option<f32> {
    r.timings
        .drag_threshold_px
        .filter(|distance| distance.is_finite() && *distance >= 0.0)
}

/// The viewports the install plugin holds a last-sent window theme for, for the tests.
#[cfg(test)]
pub(crate) fn last_sent_viewports(ctx: &Context) -> Vec<egui::ViewportId> {
    ctx.with_plugin(|plugin: &mut NativeThemePlugin| plugin.last_sent.keys().copied().collect())
        .unwrap_or_default()
}

/// The viewports the install plugin holds a focus origin for, with it, for the tests.
#[cfg(test)]
pub(crate) fn focus_origins(ctx: &Context) -> Vec<(egui::ViewportId, FocusOrigin)> {
    ctx.with_plugin(|plugin: &mut NativeThemePlugin| {
        plugin
            .focus_origin
            .iter()
            .map(|(viewport, origin)| (*viewport, *origin))
            .collect()
    })
    .unwrap_or_default()
}

/// The atlas's OS mode, read from `Context` data (spec §10.3 step 3).
fn os_mode(ctx: &Context) -> Option<Scheme> {
    ThemeAtlas::from_ctx(ctx).and_then(|atlas| atlas.os_mode())
}

impl egui::plugin::Plugin for NativeThemePlugin {
    fn debug_name(&self) -> &'static str {
        "native-theme-egui"
    }

    /// The font provider of the families the atlases name (the 0.8.3 spec, E2,
    /// [`crate::fonts::ThemeFonts`]), registered once: egui calls `setup` once, when
    /// `add_plugin` registers the first plugin of the type, after it released the `Context`'s
    /// lock (`egui-0.38.0/src/context.rs`, `Context::add_plugin`). It takes effect at the next
    /// pass, or at once where no text was laid out yet (`Context::add_font_provider`). An
    /// application's `Context::set_font_providers` drops it. The plugin keeps it (`fonts`):
    /// egui holds this plugin locked while `setup` runs, so it is read from the `Context`'s
    /// data here.
    fn setup(&mut self, ctx: &Context) {
        let fonts = crate::fonts::ThemeFonts::in_data(ctx);
        ctx.add_font_provider(Arc::new(fonts.clone()));
        self.fonts = Some(fonts);
    }

    /// `RawInput::system_theme` is filled from the atlas's OS mode **only when it is `None`**;
    /// the hook runs before `Options::begin_pass` copies the field
    /// (`egui/src/context.rs:966-968`, `egui/src/memory/mod.rs:358-359`). The viewport is the
    /// input's own: `Context::viewport_id` is not for use outside a pass.
    ///
    /// A press outside a context menu that uses it up is taken out of the pass's events first
    /// ([`crate::consume_outside_press`]). The pass's events go into the viewport's focus origin
    /// (D4): the hook runs before egui's
    /// `begin_pass` reads them (egui 0.37.0 `src/context.rs:1227`), on every pass, a frame's
    /// later passes included, with that pass's events (`:1111`).
    ///
    /// Then, before egui builds the pass's root `Ui` from the `Context`'s style
    /// (`egui/src/context.rs:802-808`, after `begin_pass` ran this hook at `:966`), the
    /// text-size cap of M7-04 for this pass: from the input's `max_texture_side`, or where it
    /// gives none the viewport's last (`Context::input_for`, `egui/src/context.rs:997`; egui
    /// keeps it, `egui/src/input_state/mod.rs:482`), and `pixels_per_point` as egui forms it,
    /// `native_pixels_per_point` (`1.0` where none is given) × `zoom_factor`
    /// (`egui/src/context.rs:451-455`).
    ///
    /// Then egui's click limit for the pass (K193, `NativeThemePlugin::set_click_limit`), its
    /// click distance, the theme's drag distance (K544,
    /// `NativeThemePlugin::set_click_distance`).
    ///
    /// Then the text field a `Role::Input` scope held focused in the last pass, where the field
    /// still has the focus and the pass's input holds an Escape, which egui's `begin_pass` lets
    /// go of the focus on: the field's focus filter takes the key, so egui keeps the focus, where
    /// the input holds no arrow or Tab and egui lets the filter be set (the field had the focus
    /// a pass before); else `on_begin_pass` gives it back (K264, [`mark_focused_field`]). The
    /// focus is read as egui's memory holds it, that of the last pass it ran. Home and End are
    /// taken out of the input there where the theme's fields do nothing at them.
    ///
    /// Then the base styles become the pair of the window the pass is for, active where its
    /// `RawInput::focused` holds (E9), where they are still the atlas's own.
    ///
    /// Last, while the blink of that window's focused text field is the plugin's, the base
    /// styles show their caret for an endless time ([`hold_caret`]).
    fn input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        let atlas = ThemeAtlas::from_ctx(ctx);
        let filled = match (
            input.system_theme,
            atlas.as_ref().and_then(ThemeAtlas::os_mode),
        ) {
            (None, Some(mode)) => {
                input.system_theme = Some(if mode == Scheme::Dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                });
                true
            }
            _ => false,
        };
        self.filled.insert(input.viewport_id, filled);
        // before the focus origin reads the presses: one a context menu uses up is none
        let used_up = crate::popups::context::take_outside_press(ctx, input);
        let keyboard_only = atlas
            .as_ref()
            .and_then(|atlas| atlas.resolved_for(ctx.theme()))
            .is_some_and(|r| {
                r.focus_ring.trigger == Some(native_theme::FocusTrigger::KeyboardOnly)
            });
        let origin = self.focus_origin.entry(input.viewport_id).or_default();
        origin.resets_on_activation = keyboard_only;
        // but it is the last press before the next one
        origin.pressed_key_last &= !used_up;
        origin.read(&input.events);
        let max_texture_side = input
            .max_texture_side
            .unwrap_or_else(|| ctx.input_for(input.viewport_id, |i| i.max_texture_side));
        // `RawInput::viewport` panics on a missing entry
        // (`egui/src/data/input/raw_input.rs:116-118`), so `get`.
        let native = input
            .viewports
            .get(&input.viewport_id)
            .and_then(|viewport| viewport.native_pixels_per_point)
            .unwrap_or(1.0);
        let pixels_per_point = native * ctx.zoom_factor();
        // A pass of this viewport still listed never reached `output_hook`: it and any pass
        // nested in it are over.
        if let Some(stale) = self.passes.iter().position(|p| p.0 == input.viewport_id) {
            self.passes.truncate(stale);
        }
        self.passes.push((
            input.viewport_id,
            max_texture_side,
            pixels_per_point,
            input.focused,
        ));
        self.forget_closed_viewports(ctx, input.viewport_id);
        self.set_click_limit(ctx, input, atlas.as_ref());
        self.set_click_distance(ctx, input, atlas.as_ref());
        let field = ctx.data_mut(|d| {
            let key = field_key_of(input.viewport_id);
            let field = d.get_temp::<(Id, FieldKeys)>(key);
            d.remove::<(Id, FieldKeys)>(key);
            field
        });
        let focused = ctx.memory(|m| m.focused());
        let field = field.filter(|(id, _)| focused == Some(*id));
        if field.is_some_and(|(_, keys)| keys.still_at_ends) {
            input.events.retain(|event| !is_end_key(event));
        }
        let escape = input.events.iter().any(is_escape);
        let kept = field.filter(|(_, keys)| escape && keys.keeps_escape);
        match kept.map(|(id, _)| id) {
            Some(id) => {
                // egui's `Focus::begin_pass` keeps a focus whose filter takes the key, and a
                // focus kept is not given again, which would interrupt the IME's composition
                // (`Memory::request_focus`); the filter's other keys move the focus in the same
                // pass, so it is set only where the input holds none of them, and the field
                // sets its own again when it is shown
                if !input.events.iter().any(moves_focus) {
                    ctx.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            id,
                            egui::EventFilter {
                                escape: true,
                                ..Default::default()
                            },
                        );
                    });
                }
                self.escaped.insert(input.viewport_id, id);
            }
            None => {
                self.escaped.remove(&input.viewport_id);
            }
        }
        if let Some(atlas) = &atlas {
            cap_text_sizes(ctx, atlas, max_texture_side, pixels_per_point);
            follow_window(ctx, atlas, input.focused);
        }
        let held = self.carets.contains(&input.viewport_id);
        ctx.data_mut(|data| {
            let key = crate::caret::held_key_of(input.viewport_id);
            if held {
                data.insert_temp(key, true);
            } else {
                data.remove::<bool>(key);
            }
        });
        let window = (held, input.focused);
        hold_caret(ctx, atlas.as_ref(), window, &mut self.caret_times);
    }

    /// A zoom set during the last pass takes effect inside `begin_pass`
    /// (`egui/src/context.rs:438-441`), after `input_hook` ran with the previous
    /// `zoom_factor`, so the cap is derived again from the pass's own `pixels_per_point`; where
    /// it differs, the base styles and this root `Ui`'s style, already built from them, are
    /// lowered to it (M7-04). An application that runs passes with `Context::begin_pass` rather
    /// than `Context::run_ui` gets no `on_begin_pass` (`egui/src/context.rs:811`), and its cap
    /// follows a zoom change one pass late.
    ///
    /// First, inside the pass of the window `input_hook` ran for, the context menus a press
    /// outside them closed there are closed ([`crate::consume_outside_press`]): egui's popup
    /// memory is the pass's window's only here. Without `on_begin_pass` such a menu is closed
    /// by its next `consume_outside_press`, so shown one pass more.
    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // the context menus a press outside closed (`input_hook`)
        crate::popups::context::close_closed(&ctx);
        // the text field egui let go of at the pass's Escape (K264, `input_hook`)
        if let Some(id) = self.escaped.remove(&ctx.viewport_id())
            && ctx.memory(|m| m.focused().is_none())
        {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        // a pass before that never reached `on_end_pass` left egui's rule set aside
        self.settle_surrender(&ctx);
        if let Some(own) = crate::press_focus::hold(&ctx) {
            self.surrenders.insert(ctx.viewport_id(), own);
        }
        let live: Vec<egui::ViewportId> = ctx.input(|i| i.raw.viewports.keys().copied().collect());
        crate::shadow::next_pass(ctx.viewport_id(), &live);
        // after `begin_pass`, which drops the fonts a change of them replaced
        crate::fonts::release_dropped_faces();
        let Some(atlas) = ThemeAtlas::from_ctx(&ctx) else {
            return;
        };
        let (max_texture_side, pixels_per_point) =
            ctx.input(|i| (i.max_texture_side, i.pixels_per_point()));
        if let Some(this) = self.passes.last_mut() {
            (this.1, this.2) = (max_texture_side, pixels_per_point);
        }
        let derived = atlas
            .largest_glyph()
            .and_then(|largest| derive_text_size_cap(max_texture_side, pixels_per_point, largest));
        if derived == atlas.text_size_cap() {
            return;
        }
        if let Some(cap) = cap_text_sizes(&ctx, &atlas, max_texture_side, pixels_per_point)
            && exceeds_cap(ui.style(), cap)
        {
            clamp_text_sizes(ui.style_mut(), cap);
        }
    }

    /// In a pass whose `input_hook` filled the scheme, while `Options::sync_window_theme` holds
    /// and the preference is `ThemePreference::System`: every
    /// `ViewportCommand::SetTheme(SystemTheme::SystemDefault)` egui's `sync_window_theme` sent
    /// (`egui/src/context.rs:2474-2497`, at `:2456`, before this hook at `:2464`) becomes
    /// `SetTheme(<the OS mode>)`, and when the mode differs from the one last sent for that
    /// viewport — a rebuilt atlas after the desktop switched — the command is appended, because
    /// egui sends again only when the *preference* changes (spec §10.3).
    ///
    /// The inverse, under the same two conditions, once the atlas has no OS mode (a builder
    /// atlas without [`Builder::os_mode`](crate::Builder::os_mode),
    /// [`to_theme`](crate::to_theme)'s,
    /// or after [`ThemeAtlas::clear`]): a viewport this hook last told an explicit scheme gets
    /// `SetTheme(SystemTheme::SystemDefault)` once — the command egui believes it sent and will
    /// not send again — unless egui's own already rides in the output, and its `last_sent`
    /// entry is dropped, so the window and egui agree and the plugin is inert (M7-02). Not
    /// `SetTheme(ctx.theme())`: a preset pins its scheme through `Context::set_theme`, which
    /// egui's `sync_window_theme` sends itself. On X11 winit writes `_GTK_THEME_VARIANT =
    /// "dark"` for `SystemDefault` whatever the desktop's scheme (spec §10.3's table, from
    /// winit 0.30.13's `src/platform_impl/linux/x11/window.rs`, the `None` arm at line 638), so
    /// with `Options::fallback_theme = Light` the title bar goes dark under a light UI after
    /// this restore: egui's own behaviour from startup, which the restore brings back.
    ///
    /// The `filled` map is read, never emptied here: an immediate viewport runs its whole pass,
    /// hooks included, inside its parent's, and the parent's commands reach the outermost pass's
    /// output (`egui/src/context.rs:2799-2811`); `input_hook` overwrites each viewport's entry
    /// every pass, and drops the entry of a viewport egui has closed.
    ///
    /// First, the pass ending leaves the list of passes in progress, and where it was an
    /// immediate viewport's, nested in its parent's, the parent's cap is derived again from the
    /// parent's own inputs (M7-04): a child on a monitor of fewer pixels per point derives a
    /// larger cap, which the parent's role scopes after it in the same pass would otherwise read;
    /// and the base styles become the pair of the parent's window again (E9), where they are
    /// still the atlas's own.
    ///
    /// Before all that, the click limit `input_hook` set aside is put back (K193): egui calls
    /// this hook at every pass's end (`Context::end_pass`, egui 0.38.0 `src/context.rs`), and
    /// `Options` is persisted with `Memory`, so no `f64::INFINITY` is left where it can be saved.
    /// A finite limit the application wrote during the pass stays. So is the click distance
    /// (K544), where it is still the one `input_hook` set: a distance the application wrote
    /// during the pass stays. Then, while an atlas is installed whose theme states
    /// `layout.raster_rule` `QtRaster` (K252; elsewhere egui's own strokes), every stroke of the
    /// pass's shapes thinner than a device pixel is laid as KDE draws a thin pen: a straight line one device
    /// pixel at its share of the alpha (rule PEN), a rectangle's, a circle's and a path's line
    /// as Qt's thin drawer's passes in the viewport ([`crate::pixels::thin_strokes`]).
    fn output_hook(&mut self, ctx: &Context, output: &mut egui::FullOutput) {
        if let Some(own) = self.click_limit.take() {
            ctx.options_mut(|o| {
                let limit = &mut o.input_options.max_click_duration;
                if limit.is_infinite() {
                    *limit = own;
                }
            });
        }
        if let Some((own, ours)) = self.click_distance.take() {
            ctx.options_mut(|o| {
                let distance = &mut o.input_options.max_click_dist;
                if distance.to_bits() == ours.to_bits() {
                    *distance = own;
                }
            });
        }
        let pass_focus = self.pass_focus.take();
        let mut carried = Vec::new();
        if let (Some(&(_, _, _, focused)), Some(atlas)) =
            (self.passes.last(), ThemeAtlas::from_ctx(ctx))
        {
            carried = crate::shadow::carrier::draw_carried(ctx, &atlas, focused, output);
        }
        let atlas = ThemeAtlas::from_ctx(ctx);
        if let Some(atlas) = &atlas {
            // as the thin lines' tables below, the pass's window state first
            let active = self
                .passes
                .last()
                .map_or_else(|| window_active(ctx), |&(_, _, _, focused)| focused);
            let theme = ctx.theme();
            let looks = [active, !active].map(|state| &atlas.scheme_in(theme, state).frame_looks);
            if let Some(&(viewport, ..)) = self.passes.last()
                && looks.iter().any(|table| !table.is_empty())
            {
                let on = crate::PixelGrid {
                    pixels_per_point: output.pixels_per_point,
                    ..crate::PixelGrid::of(ctx)
                };
                let fields = crate::style::frame_looks::field_rects(ctx, viewport, pass_focus);
                crate::style::frame_looks::FrameLooks::redraw(
                    &looks,
                    &mut output.shapes,
                    &fields,
                    on,
                );
            }
        }
        let qt_raster = atlas.as_ref().is_some_and(|atlas| {
            atlas
                .resolved(ctx)
                .is_some_and(|r| r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster))
        });
        if let (true, Some(atlas)) = (qt_raster, &atlas) {
            // the pass's window state's table first, then the other's, as `draw_carried` reads
            // its carriers (audit 152)
            let active = self
                .passes
                .last()
                .map_or_else(|| window_active(ctx), |&(_, _, _, focused)| focused);
            let theme = ctx.theme();
            let frames = [
                &atlas.scheme_in(theme, active).frame_paths,
                &atlas.scheme_in(theme, !active).frame_paths,
            ];
            crate::pixels::thin_strokes(
                &mut output.shapes,
                output.pixels_per_point,
                (
                    ctx.viewport_rect(),
                    ctx.tessellation_options(|o| o.round_rects_to_pixels),
                ),
                (&frames, &carried),
            );
        }
        self.passes.pop();
        if let (Some(&(viewport, max_texture_side, pixels_per_point, focused)), Some(atlas)) =
            (self.passes.last(), ThemeAtlas::from_ctx(ctx))
        {
            cap_text_sizes(ctx, &atlas, max_texture_side, pixels_per_point);
            follow_window(ctx, &atlas, focused);
            let window = (self.carets.contains(&viewport), focused);
            hold_caret(ctx, Some(&atlas), window, &mut self.caret_times);
        }
        let filled = &self.filled;
        let (sync, follows_os) = ctx.options(|o| {
            (
                o.sync_window_theme,
                o.theme_preference == egui::ThemePreference::System,
            )
        });
        if !sync || !follows_os {
            return;
        }
        let Some(mode) = os_mode(ctx) else {
            let system_default = egui::ViewportCommand::SetTheme(egui::SystemTheme::SystemDefault);
            for (viewport, out) in output.viewport_output.iter_mut() {
                if self.last_sent.remove(viewport).is_some()
                    && !out.commands.contains(&system_default)
                {
                    out.commands.push(system_default.clone());
                }
            }
            return;
        };
        let want = if mode == Scheme::Dark {
            egui::SystemTheme::Dark
        } else {
            egui::SystemTheme::Light
        };
        for (viewport, out) in output.viewport_output.iter_mut() {
            if filled.get(viewport) != Some(&true) {
                continue;
            }
            let mut carried = false;
            for command in &mut out.commands {
                if let egui::ViewportCommand::SetTheme(theme) = command {
                    if *theme == egui::SystemTheme::SystemDefault {
                        *theme = want;
                    }
                    if *theme == want {
                        carried = true;
                    }
                }
            }
            if !carried && self.last_sent.get(viewport) != Some(&want) {
                out.commands.push(egui::ViewportCommand::SetTheme(want));
                carried = true;
            }
            if carried {
                self.last_sent.insert(*viewport, want);
            }
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        self.settle_surrender(ui.ctx());
        let (focused, now) = (ui.ctx().memory(|m| m.focused()), ui.input(|i| i.time));
        self.pass_focus = focused;
        let (by_key, last_key) = self
            .focus_origin
            .get_mut(&ui.ctx().viewport_id())
            .map_or((false, None), |o| (o.settle(focused), o.last_key(now)));
        let laid = focus_rings(ui, by_key, last_key);
        let ctx = ui.ctx();
        let mut rings = self.rings.remove(&ctx.viewport_id()).unwrap_or_default();
        rings.end_pass(ctx, laid);
        if !rings.is_empty() {
            self.rings.insert(ctx.viewport_id(), rings);
        }
        // after the ring, which is in a popup's layer where the focus is, and the caret of a
        // text field there
        let last = self.carets.remove(&ctx.viewport_id());
        if crate::caret::end_pass(ui, last) {
            self.carets.insert(ctx.viewport_id());
        }
        let (pass_nr, key) = (ctx.cumulative_pass_nr(), focus_key(ctx));
        let (recorded, ran, tips, looks, entering, placing) = ctx.data_mut(|data| {
            let Some(mut entry) = data.remove_temp::<FocusEntry>(key) else {
                return Default::default();
            };
            entry.begin(pass_nr);
            let lists = (
                std::mem::take(&mut entry.popups),
                std::mem::take(&mut entry.ran),
                std::mem::take(&mut entry.tips),
                std::mem::take(&mut entry.looks),
                std::mem::take(&mut entry.entering),
                std::mem::take(&mut entry.placing),
            );
            data.insert_temp(key, entry);
            lists
        });
        crate::popups::enter(ctx, entering);
        let popups = self.popups.entry(ctx.viewport_id()).or_default();
        popups.end_pass(ctx, recorded, (&tips, &ran), looks);
        let leaving = popups.leaving();
        let placement = ThemeAtlas::from_ctx(ctx)
            .and_then(|atlas| atlas.resolved(ctx).and_then(|r| r.layout.popup_placement));
        crate::popups::place::place(
            ctx,
            (placement, placing),
            self.placed.entry(ctx.viewport_id()).or_default(),
            &leaving,
        );
    }
}

/// The widget's radius grown by the ring's offset: the concentric curve at the ring's inner
/// edge (epaint grows the outer corner by the stroke width itself,
/// `epaint/src/tessellator.rs:1894-1897`), floored at `0` and saturated at `255`. A corner
/// that covers half of `edge`'s shorter side, which epaint draws as a pill's end, stays one
/// (`u8::MAX`, which epaint cuts to half the ring's side): the concentric curve of a circle is
/// a circle, where the grown radius in whole points would leave the ring a straight run
/// (kde-more.md K139, the slider's ring round).
fn grow(radius: CornerRadius, by: f32, edge: Rect) -> CornerRadius {
    let half = 0.5 * edge.size().min_elem();
    let g = |c: u8| {
        if f32::from(c) >= half {
            u8::MAX
        } else {
            u8_from_f32_saturating(f32::from(c) + by)
        }
    };
    CornerRadius {
        nw: g(radius.nw),
        ne: g(radius.ne),
        sw: g(radius.sw),
        se: g(radius.se),
    }
}

/// The corners a theme states for a ring's inner edge, laid on the ring's `rect` at epaint's
/// whole points, floored at `0` and saturated at `255`: epaint grows an `Outside` stroke's outer
/// corners by its width (`epaint-0.37.0` `src/tessellator.rs`, `tessellate_rect`), the outer
/// edge concentric. A radius that covers half the rect's shorter side (to 1/1024 px), and a
/// pill, is `u8::MAX`, which epaint cuts to that half ("already clamped to half the rect size by
/// `RoundedRect`"): the slider's ring, 8.4995 on a 16.999 circle, stays round (kde-more.md
/// K139), where whole points would leave it a straight run.
pub(crate) fn ring_corners(corners: RingCorners, rect: Rect) -> CornerRadius {
    let to_grid = |v: f32| (v * 1024.0).round() / 1024.0;
    let half = to_grid(0.5 * rect.size().min_elem());
    let radii = match corners {
        RingCorners::Pill => return CornerRadius::same(u8::MAX),
        RingCorners::Radii(radii) => radii,
    };
    let [nw, ne, se, sw] = radii.map(|r| {
        if to_grid(r) >= half {
            u8::MAX
        } else {
            u8_from_f32_saturating(r)
        }
    });
    CornerRadius { nw, ne, sw, se }
}

/// What the ring reads of the innermost recorded scope on the
/// widget's layer whose final rect contains the widget's `interact_rect` (spec §6.18): of the
/// matches, the `Ui` last in the layer's order (`egui/src/widget_rect.rs:132-134`), since a `Ui`
/// is registered before every `Ui` it contains (`egui/src/ui.rs:170-183`). The root `Ui`'s
/// entry still holds `Rect::NOTHING` during `on_end_pass` (`egui/src/ui.rs:171`), so its record
/// never matches.
fn innermost_scope(
    ctx: &Context,
    entry: &FocusEntry,
    widget: &egui::WidgetRect,
) -> Option<ScopeLook> {
    ctx.viewport(|viewport| {
        let widgets = &viewport.this_pass.widgets;
        entry
            .scopes
            .iter()
            .filter_map(|(ui_id, look)| {
                let (layer, order) = widgets.order(*ui_id)?;
                let rect = widgets.get(*ui_id)?.rect;
                (layer == widget.layer_id && rect.contains_rect(widget.interact_rect))
                    .then_some((order, *look))
            })
            .max_by_key(|(order, _)| *order)
            .map(|(_, look)| look)
    })
}

/// The current viewport's entry as the pass ending wrote it, empty where it wrote none.
fn entry_now(ctx: &Context) -> FocusEntry {
    let pass_nr = ctx.cumulative_pass_nr();
    let key = focus_key(ctx);
    // `get_temp` clones both lists, once per pass while a widget has the focus: a read by
    // reference measured no gain above the run-to-run spread with 1000 scopes in a pass (M7-03).
    ctx.data(|data| data.get_temp::<FocusEntry>(key))
        .filter(|entry| entry.pass_nr == pass_nr)
        .unwrap_or_default()
}

/// The caret the focused text field `widget` reads at the end of a pass whose root `Ui` is `ui`:
/// the innermost scope's style's, else the root's.
pub(crate) fn caret_look(ui: &egui::Ui, widget: &egui::WidgetRect) -> egui::style::TextCursorStyle {
    innermost_scope(ui.ctx(), &entry_now(ui.ctx()), widget)
        .map_or(ui.visuals().text_cursor, |look| look.cursor)
}

/// Where egui drew the indicator `kind`, `width` across, in `widget`, and its corners: of the
/// shapes of the widget's layer, the leftmost square of that side with no image in it (a circle
/// for a radio button) whose centre lies in the widget at its middle height. `Checkbox` and
/// `RadioButton` draw theirs at the start of their block, the left from right to left too, which
/// a centred or justified layout moves inward. `None` in a widget without one: a button in a
/// check box's scope.
fn indicator_of(
    ctx: &Context,
    widget: &egui::WidgetRect,
    (kind, width): (Indicator, f32),
) -> Option<(Rect, CornerRadius)> {
    // half a point: what rounding a place to egui's grid and to pixels moves it by at most
    let near = |a: f32, b: f32| (a - b).abs() <= 0.5;
    let mut found: Option<(Rect, CornerRadius)> = None;
    ctx.layer_painter(widget.layer_id)
        .for_each_shape(|clipped| {
            let (centre, corners) = match (kind, &clipped.shape) {
                (Indicator::Square, egui::Shape::Rect(r))
                    if r.brush.is_none()
                        && r.angle == 0.0
                        && near(r.rect.width(), width)
                        && near(r.rect.height(), width) =>
                {
                    (r.rect.center(), r.corner_radius)
                }
                (Indicator::Circle, egui::Shape::Circle(c)) => (
                    c.center,
                    CornerRadius::same(u8_from_f32_saturating(0.5 * width)),
                ),
                _ => return,
            };
            let inside = widget.rect.contains(centre) && near(centre.y, widget.rect.center().y);
            if inside && found.is_none_or(|(rect, _)| centre.x < rect.center().x) {
                found = Some((
                    Rect::from_center_size(centre, egui::Vec2::splat(width)),
                    corners,
                ));
            }
        });
    found
}

/// Spec §6.18. The focused widget is read from this pass's widget table
/// (`egui/src/context.rs:3963-3965`, `egui/src/widget_rect.rs:127-129`), never from
/// `read_response`, which falls back to the previous pass's rect (spec §6.18). `ui` is the root `Ui`
/// `on_end_pass` receives: its own style is the radius where no record matches. Where the theme
/// says keyboard only, only for a focus that followed a key press: the plugin remembers the kind
/// of the last input across passes (a drag value takes the focus in the pass of the release, not
/// of the press) and, when the focused widget changes, keeps the answer for that widget.
///
/// The ring is the innermost scope's role's part's own where that part states one
/// ([`PartRing::Own`], none where it states none), else the scheme's; a widget in no scope takes
/// the base style's look, `button.body`'s (`Role::Button`, `Normal`), and so its ring; a text area
/// ([`mark_text_area`]) takes `text_area.field`'s in place of the single-line field's. Either is
/// shown as its own trigger says, round the shape registered for the widget
/// ([`register_focus_item`], [`register_focus_shape`]), else round the widget; a part's own ring
/// round the box of a check box and the circle of a radio button ([`indicator_of`]). The ring a
/// role's `container` states ([`PartRings::whole`]) goes round the whole control, the box told
/// for the widget ([`register_focus_container`]), else the widget, and is drawn beside that one,
/// each by its own trigger and time. `Rect::NOTHING` for a shape leaves the widget no ring but
/// one round a control told for it. In a scope that holds widgets of the application's own
/// ([`holds_others`]), and in a slider's, which holds the number beside it, a container's ring is
/// drawn only where its control was told. Of the widgets in a slider's scope told as no part of one
/// the number has the text field's ring (`input.field`), and any other the handle's, or a push
/// button's (`button.body`) where the handle has none.
///
/// Where the theme gives the ring a time ([`FocusRing::timeout`]), it is gone that long after
/// `last_key`, the last key press since the widget has the focus, and back at the next one,
/// however the focus came; with no key since, as after a click alone, it stays (the 0.8.4
/// spec §2.1, gnome-black-box.md GN-32). One repaint is asked for, at the moment it goes.
///
/// The rings are given as they are to be painted ([`rings::Rings::end_pass`]), the indicator's
/// first.
fn focus_rings(ui: &egui::Ui, by_key: bool, last_key: Option<f64>) -> Vec<rings::Laid> {
    let mut laid = Vec::new();
    let ctx = ui.ctx();
    let Some(atlas) = ThemeAtlas::from_ctx(ctx) else {
        return laid;
    };
    let theme = ctx.theme();
    if !ctx.input(|i| i.focused) {
        return laid; // the window has no OS keyboard focus (`egui/src/input_state/mod.rs:315`)
    }
    let Some(id) = ctx.memory(|m| m.focused()) else {
        return laid;
    };
    let Some(widget) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else {
        return laid;
    };
    let entry = entry_now(ctx);
    let scope = innermost_scope(ctx, &entry, &widget);
    let rings = scope.map_or_else(
        || {
            atlas
                .scheme(theme)
                .part_rings(crate::Role::Button, crate::RoleVariant::Normal)
        },
        |look| {
            let no_field = || egui::text_edit::TextEditState::load(ctx, id).is_none();
            look.arrow.filter(|_| no_field()).unwrap_or(look.rings)
        },
    );
    let styles = atlas.scheme(theme);
    let field = styles.part_rings(crate::Role::Input, crate::RoleVariant::Normal);
    let control = entry.containers.iter().find(|(part, ..)| *part == id);
    // a control of its own in a slider's scope, and not one of the slider's parts
    let apart = control.is_none() && scope.is_some_and(|look| look.slider.is_some());
    let rings = if scope.is_some() && rings == field && is_text_area(ctx, id) {
        styles.area_rings
    } else if apart && widget.sense.senses_click() && widget.sense.senses_drag() {
        field // the number, or the field it turns into
    } else if apart && rings.get(by_key) == PartRing::Own(None) {
        styles.part_rings(crate::Role::Button, crate::RoleVariant::Normal)
    } else {
        rings
    };
    let (ring, indicator) = match rings.get(by_key) {
        PartRing::Own(ring) => (ring, scope.and_then(|look| look.indicator)),
        PartRing::Global => (atlas.focus_ring(theme).copied(), None),
    };
    let item = entry.items.iter().find(|(item, ..)| *item == id);
    let shape = item.map(|(_, rect, radius, _)| (*rect, *radius));
    let shape = shape.or_else(|| {
        let mut shapes = entry.shapes.iter();
        let (_, rect, radius) = shapes.find(|(shape_id, _, _)| *shape_id == id)?;
        Some((*rect, *radius))
    });
    // no ring of its own, and none round it unless its control was told
    let none = shape.is_some_and(|(rect, _)| rect == Rect::NOTHING);
    let untold =
        apart || control.is_none() && (none || scope.is_some_and(|look| look.holds_others));
    let now = ctx.input(|i| i.time);
    let both = [
        (ring.filter(|_| !none), false),
        (rings.whole(by_key).filter(|_| !untold), true),
    ];
    for (ring, whole) in both
        .into_iter()
        .filter_map(|(ring, whole)| ring.map(|ring| (ring, whole)))
    {
        if ring.keyboard_only && !by_key {
            continue; // the theme says keyboard only, and this focus did not follow a key (D4)
        }
        let left = ring
            .timeout
            .zip(last_key)
            .map(|(timeout, at)| at + timeout - now);
        if left.is_some_and(|left| left <= 0.0) {
            continue; // no key for the ring's time
        }
        let (edge, radius) = match (ring.around, shape) {
            (Some(corners), _) => {
                let edge = control.map_or(widget.rect, |(_, rect, _)| *rect);
                (edge, ring_corners(corners, edge))
            }
            (None, Some(shape)) => shape,
            (None, None) => indicator
                .and_then(|indicator| indicator_of(ctx, &widget, indicator))
                .unwrap_or_else(|| {
                    let base = ui.style().visuals.widgets.active.corner_radius;
                    (
                        widget.rect,
                        scope.map_or(base, |look| look.corners(&widget)),
                    )
                }),
        };
        let offsets = egui::vec2(ring.sides, ring.offset);
        let rect = edge.expand2(offsets);
        if !rect.is_positive() {
            continue; // an inset larger than the widget
        }
        if let Some(left) = left {
            ctx.request_repaint_after_secs(left as f32);
        }
        let corners = ring.corners.map_or_else(
            || grow(radius, ring.offset, edge),
            |c| ring_corners(c, rect),
        );
        laid.push(rings::Laid {
            widget: (id, widget.rect.min),
            whole,
            rect,
            corners,
            stroke: ring.stroke,
            inner: ring.inner,
            reach: crate::vectors::sum(offsets, egui::Vec2::splat(ring.stroke.width)),
            // the shape may stand where the widget did not yet: a knob a key has just moved
            in_parent: ring.around.is_none() && shape.is_some(),
            shown: if whole {
                control.map(|(_, _, shown)| *shown)
            } else {
                item.map(|(_, _, _, shown)| *shown)
            },
            travel: ring.travel,
            motion: ring.motion,
            exit: ring.exit,
        });
    }
    laid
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

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// kde-breeze light on the 0.8.0 model, its global ring's stroke at `width` (its own
    /// colour kept) and its offset at `offset`.
    fn theme_with(
        width: f32,
        offset: f32,
    ) -> Result<native_theme::ResolvedTheme, Box<dyn std::error::Error>> {
        use native_theme::{Preset, Stroke, Theme, ThemeContext};
        let mut theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let Stroke::Uniform { color, align, .. } = theme.focus_ring.stroke else {
            return Err("kde-breeze's ring is one stroke".into());
        };
        theme.focus_ring.stroke = Stroke::Uniform {
            width,
            color,
            align,
        };
        theme.focus_ring.offset = offset;
        Ok(theme)
    }

    /// [`build_focus_ring_from`] of the theme's global ring, as the atlas builds it.
    fn build_focus_ring(
        theme: &native_theme::ResolvedTheme,
        notes: &mut Vec<Note>,
    ) -> Result<Option<FocusRing>, crate::Unmapped> {
        let src = crate::mapping::build::focus_ring_source(theme)?;
        Ok(build_focus_ring_from(&src, notes))
    }

    #[test]
    fn a_zero_negative_or_non_finite_ring_is_none() -> TestResult {
        let mut notes = Vec::new();
        assert!(build_focus_ring(&theme_with(0.0, 2.0)?, &mut notes)?.is_none());
        assert!(build_focus_ring(&theme_with(-1.0, 2.0)?, &mut notes)?.is_none());
        assert!(
            notes.is_empty(),
            "a stated zero or negative width is no sanitised value"
        );
        assert!(build_focus_ring(&theme_with(f32::NAN, 2.0)?, &mut notes)?.is_none());
        assert_eq!(
            notes,
            vec![Note::ValueSanitised {
                path: "focus_ring.stroke.width"
            }]
        );
        // The other scheme's build reports the same leaf into the same `Vec`: once per atlas (§7.2).
        assert!(build_focus_ring(&theme_with(f32::NAN, 2.0)?, &mut notes)?.is_none());
        assert_eq!(
            notes,
            vec![Note::ValueSanitised {
                path: "focus_ring.stroke.width"
            }]
        );
        notes.clear();
        assert!(build_focus_ring(&theme_with(1.0, f32::INFINITY)?, &mut notes)?.is_none());
        assert_eq!(
            notes,
            vec![Note::ValueSanitised {
                path: "focus_ring.offset"
            }]
        );
        Ok(())
    }

    /// The offset at the sides is the theme's where it states one, the one offset where it states
    /// none; a non-finite one is no ring, noted at its home.
    #[test]
    fn a_stated_offset_of_the_sides_is_the_ring_s() -> TestResult {
        let mut notes = Vec::new();
        let mut theme = theme_with(2.0, 3.0)?;
        for (stated, sides) in [(None, 3.0), (Some(7.0), 7.0), (Some(-1.0), -1.0)] {
            theme.focus_ring.offset_sides = stated;
            let ring = build_focus_ring(&theme, &mut notes)?.ok_or("a ring")?;
            assert_eq!((ring.offset, ring.sides), (3.0, sides), "{stated:?}");
        }
        assert!(notes.is_empty());
        theme.focus_ring.offset_sides = Some(f32::NAN);
        assert!(build_focus_ring(&theme, &mut notes)?.is_none());
        assert_eq!(
            notes,
            vec![Note::ValueSanitised {
                path: "focus_ring.offset_sides"
            }]
        );
        Ok(())
    }

    /// An extent of `em` with no `FontTweak::scale`.
    fn extent(em: f32) -> GlyphExtent {
        GlyphExtent {
            em,
            unscaled_em: em,
        }
    }

    /// A largest glyph `width` em wide and `height` em tall, with no `FontTweak::scale`.
    fn glyph(width: f32, height: f32) -> LargestGlyph {
        LargestGlyph {
            width: extent(width),
            height: extent(height),
        }
    }

    /// M7-04, E1: the cap is the largest glyph epaint draws, 1024 px
    /// (`epaint::text::MAX_GLYPH_SIZE`), or the atlas's width where that is smaller, less two
    /// pixels and the hinted size's rounding, over the glyph's extent at one point, floored:
    /// the lower of the widest glyph's and the tallest's.
    #[test]
    fn the_text_size_cap_is_the_largest_drawn_glyph_over_the_largest_glyph() {
        assert_eq!(egui::epaint::text::MAX_GLYPH_SIZE, 1024);
        // 1024 − 2 − 65/128 = 1021.49…, over 1.0
        assert_eq!(
            derive_text_size_cap(2048, 1.0, glyph(1.0, 1.0)),
            Some(1021.0)
        );
        assert_eq!(
            derive_text_size_cap(16 * 1024, 1.0, glyph(1.0, 1.0)),
            Some(1021.0)
        );
        assert_eq!(
            derive_text_size_cap(1 << 20, 1.0, glyph(1.0, 1.0)),
            Some(1021.0)
        );
        // 1021.49… / 2
        assert_eq!(
            derive_text_size_cap(2048, 2.0, glyph(1.0, 1.0)),
            Some(510.0)
        );
        // (1022 − 2 × 65/128) / 2 = 510.49…, over 1.0 at 2 pixels per point: 255
        assert_eq!(
            derive_text_size_cap(2048, 1.0, glyph(2.0, 1.0)),
            Some(510.0)
        );
        assert_eq!(
            derive_text_size_cap(2048, 2.0, glyph(2.0, 1.0)),
            Some(255.0)
        );
        // The taller extent bounds it whichever it is.
        assert_eq!(
            derive_text_size_cap(2048, 1.0, glyph(1.0, 2.0)),
            Some(510.0)
        );
        assert_eq!(
            derive_text_size_cap(2048, 2.0, glyph(0.5, 2.0)),
            Some(255.0)
        );
        // (1022 − 4 × 65/128) / 4 = 255.0, less than 255 by the rounding: 254
        assert_eq!(
            derive_text_size_cap(2048, 1.0, glyph(1.0, 4.0)),
            Some(254.0)
        );
        // A `FontTweak::scale` of 0.5: the rounding is on the unscaled extent.
        let half = LargestGlyph {
            width: GlyphExtent {
                em: 0.5,
                unscaled_em: 1.0,
            },
            height: extent(0.25),
        };
        assert_eq!(derive_text_size_cap(2048, 1.0, half), Some(2042.0));
        // An atlas narrower than 2048 px: a third of its width, less the slack.
        assert_eq!(derive_text_size_cap(512, 1.0, glyph(1.0, 1.0)), Some(167.0));
        assert_eq!(
            derive_text_size_cap(1024, 1.0, glyph(1.0, 1.0)),
            Some(338.0)
        );
        assert_eq!(
            derive_text_size_cap(2047, 1.0, glyph(1.0, 1.0)),
            Some(679.0)
        );
        // Nothing to divide by, or no extent: no cap.
        assert_eq!(derive_text_size_cap(2, 1.0, glyph(1.0, 1.0)), None);
        assert_eq!(derive_text_size_cap(0, 1.0, glyph(1.0, 1.0)), None);
        assert_eq!(derive_text_size_cap(2048, 0.0, glyph(1.0, 1.0)), None);
        assert_eq!(derive_text_size_cap(2048, f32::NAN, glyph(1.0, 1.0)), None);
        assert_eq!(derive_text_size_cap(2048, -1.0, glyph(1.0, 1.0)), None);
        for big in [f32::INFINITY, f32::NAN] {
            assert_eq!(derive_text_size_cap(2048, 1.0, glyph(big, 1.0)), None);
            assert_eq!(derive_text_size_cap(2048, 1.0, glyph(1.0, big)), None);
        }
        // A cap below one point: none.
        assert_eq!(derive_text_size_cap(2048, 1.0, glyph(2048.0, 1.0)), None);
        assert_eq!(derive_text_size_cap(2048, 1.0, glyph(1.0, 2048.0)), None);
        assert_eq!(derive_text_size_cap(2048, 2048.0, glyph(1.0, 1.0)), None);
    }

    /// The review of E1: in epaint's own atlas 1024 px wide, two glyphs 700 px square, which
    /// the cap of 1024 px less the slack let through, overflow it and restart a third of the
    /// way down, where the second's rows reach past the image's end (`ColorImage`'s indexing
    /// asserts there); glyphs as large as the side [`derive_text_size_cap`] takes there, a third
    /// of the width, stay inside the image through every overflow, and so do glyphs of
    /// `MAX_GLYPH_SIZE` in an atlas 2048 px wide. Each allocation's rows are compared with the
    /// image's height; nothing is written.
    #[test]
    fn a_glyph_at_the_side_stays_inside_an_overflowed_atlas() {
        use egui::epaint::{TextOptions, TextureAtlas};
        let past = |width: usize, glyph: usize, count: usize| {
            let mut atlas = TextureAtlas::new([width, 32], TextOptions::default());
            (0..count).any(|_| {
                let ((_, y), image) = atlas.allocate((glyph, glyph));
                y + glyph > image.height()
            })
        };
        assert!(
            past(1024, 700, 2),
            "two 700 px glyphs reach past a 1024 px atlas"
        );
        assert!(!past(1024, 1024 / 3, 64));
        assert!(!past(1536, 1536 / 3, 64));
        assert!(!past(2047, 2047 / 3, 64));
        assert!(!past(2048, egui::epaint::text::MAX_GLYPH_SIZE, 64));
        assert!(!past(4096, egui::epaint::text::MAX_GLYPH_SIZE, 64));
    }

    /// M7-04: `capped` hands the same `Arc` back when no size is above the cap, and lowers
    /// exactly the sizes above it — `text_styles` and `override_font_id` alike.
    #[test]
    fn capped_lowers_only_the_sizes_above_the_cap() {
        let style = Arc::new(egui::Style::default());
        assert!(Arc::ptr_eq(&capped(Arc::clone(&style), None), &style));
        assert!(Arc::ptr_eq(
            &capped(Arc::clone(&style), Some(1000.0)),
            &style
        ));
        let mut big = egui::Style {
            override_font_id: Some(egui::FontId::proportional(500.0)),
            ..egui::Style::default()
        };
        if let Some(body) = big.text_styles.get_mut(&egui::TextStyle::Body) {
            body.size = 400.0;
        }
        let out = capped(Arc::new(big), Some(300.0));
        assert_eq!(out.override_font_id.as_ref().map(|f| f.size), Some(300.0));
        let own = egui::Style::default();
        for (slot, font) in &out.text_styles {
            let want = if *slot == egui::TextStyle::Body {
                300.0
            } else {
                own.text_styles[slot].size
            };
            assert_eq!(font.size, want, "{slot:?}");
        }
    }

    #[test]
    fn a_stated_ring_keeps_its_signed_offset() -> TestResult {
        let mut notes = Vec::new();
        let theme = theme_with(2.0, -2.0)?;
        let ring = build_focus_ring(&theme, &mut notes)?.ok_or("a ring")?;
        let native_theme::Stroke::Uniform { color, .. } = theme.focus_ring.stroke else {
            return Err("the ring is one stroke".into());
        };
        assert_eq!(
            ring.stroke,
            egui::Stroke::new(2.0, crate::to_color32(color))
        );
        assert_eq!(ring.offset, -2.0);
        assert!(notes.is_empty());
        Ok(())
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn shift_tab() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        }
    }

    fn moved() -> egui::Event {
        egui::Event::PointerMoved(egui::Pos2::ZERO)
    }

    fn button(pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: egui::Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn widget(name: &str) -> Option<egui::Id> {
        Some(egui::Id::unique(name))
    }

    /// A window made inactive keeps its focus's answer; made active again it gives the focus
    /// back with no key, until a key moves it, where the theme states `KeyboardOnly`
    /// (kde-more.md K949, K1010).
    #[test]
    fn focus_origin_a_window_made_active_again() {
        let mut origin = FocusOrigin {
            resets_on_activation: true,
            ..FocusOrigin::default()
        };
        origin.read(&[key(egui::Key::Tab)]);
        assert!(origin.settle(widget("a")));
        origin.read(&[egui::Event::WindowFocused(false)]);
        assert!(origin.settle(widget("a")), "inactive: kept");
        origin.read(&[egui::Event::WindowFocused(true)]);
        assert!(!origin.settle(widget("a")), "active again: no key");
        origin.read(&[]);
        assert!(!origin.settle(widget("a")), "the pass after");
        origin.read(&[key(egui::Key::Tab)]);
        assert!(origin.settle(widget("b")), "a Tab after it");
    }

    /// Where the theme states no `KeyboardOnly`, the window made active again leaves the
    /// focus's answer as it was (review AM's plugin S2).
    #[test]
    fn focus_origin_a_window_made_active_again_under_no_keyboard_only() {
        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::Tab)]);
        assert!(origin.settle(widget("a")));
        origin.read(&[egui::Event::WindowFocused(false)]);
        origin.read(&[egui::Event::WindowFocused(true)]);
        assert!(
            origin.settle(widget("a")),
            "active again: the key's focus kept"
        );
        origin.read(&[]);
        assert!(origin.settle(widget("a")), "the pass after");
    }

    /// Tab moves the focus inside its pass; a pointer move after it in the same input clears
    /// `key_last`, but the pass's key press stands.
    #[test]
    fn focus_origin_tab_then_a_pointer_move() {
        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::Tab), moved()]);
        assert!(origin.settle(widget("a")));
    }

    /// `focus_by_key`'s answer: for the widget that held the focus, the stored one, through a
    /// pass whose input would decide otherwise; for another, what the pass's input would
    /// decide, nothing stored.
    #[test]
    fn focus_origin_by_key_for_reads_without_storing() {
        let a = egui::Id::unique("a");
        let b = egui::Id::unique("b");
        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::Tab)]);
        assert!(origin.by_key_for(a));
        assert!(origin.settle(Some(a)));
        origin.read(&[moved(), button(true)]);
        assert!(origin.by_key_for(a), "a's focus followed the key");
        assert!(!origin.by_key_for(b), "a press would focus b");
        assert_eq!(origin.focused, Some(a), "nothing stored");
    }

    /// A press focuses a text field in its pass, a key after it in the same input: the press
    /// decides. And a click after typing, in the next pass: the pointer's.
    #[test]
    fn focus_origin_a_press_then_a_key() {
        let mut origin = FocusOrigin::default();
        origin.read(&[moved(), button(true), key(egui::Key::A)]);
        assert!(!origin.settle(widget("field")));

        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::A)]);
        assert!(!origin.settle(None));
        origin.read(&[moved(), button(true)]);
        assert!(!origin.settle(widget("field")));
    }

    /// Shift+Tab moves the focus at the next pass's start: with a pointer move in that pass, the
    /// key; with a click in it, the pointer (decision 14's cost).
    #[test]
    fn focus_origin_shift_tab_applied_a_pass_late() {
        let focused_second = || {
            let mut origin = FocusOrigin::default();
            origin.read(&[key(egui::Key::Tab)]);
            assert!(origin.settle(widget("second")));
            origin.read(&[shift_tab()]);
            assert!(origin.settle(widget("second")), "no change yet");
            origin
        };

        let mut origin = focused_second();
        origin.read(&[moved()]);
        assert!(origin.settle(widget("first")));

        let mut origin = focused_second();
        origin.read(&[moved(), button(true)]);
        assert!(!origin.settle(widget("first")));
    }

    /// A frame's later pass gets no events: an arrow key's focus move, made at the end of the
    /// first pass, is seen at the second's end through `key_before`; a click's, seen at the
    /// first pass's end, keeps its answer at the second's.
    #[test]
    fn focus_origin_a_later_pass_of_the_frame() {
        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::ArrowDown)]);
        assert!(!origin.settle(None));
        origin.read(&[]);
        assert!(origin.settle(widget("below")));

        let mut origin = FocusOrigin::default();
        origin.read(&[moved(), button(true)]);
        assert!(!origin.settle(widget("clicked")));
        origin.read(&[]);
        assert!(!origin.settle(widget("clicked")));
    }

    /// A drag value takes the focus at the release, a pass after the press; the program gives
    /// one with no key since the last pointer event.
    #[test]
    fn focus_origin_a_drag_value_and_the_program() {
        let mut origin = FocusOrigin::default();
        origin.read(&[moved(), button(true)]);
        assert!(!origin.settle(None));
        origin.read(&[button(false)]);
        assert!(!origin.settle(widget("drag value")));

        let mut origin = FocusOrigin::default();
        origin.read(&[key(egui::Key::A)]);
        assert!(!origin.settle(None));
        origin.read(&[moved()]);
        assert!(!origin.settle(None));
        origin.read(&[]);
        assert!(!origin.settle(widget("requested")));
    }

    /// A ring's time runs from the last key since the widget has the focus: the one that brought
    /// it, a pass late too, and any after it, whatever brought the focus; a click takes the
    /// focus with no key yet, though one came before it. Were the keys before the click counted,
    /// the clicked field's ring would go 3 s after them.
    #[test]
    fn focus_origin_the_last_key_since_the_focus_came() {
        let mut origin = FocusOrigin::default();
        let mut pass = |events: &[egui::Event], focused, now| {
            origin.read(events);
            let _ = origin.settle(widget(focused));
            origin.last_key(now)
        };
        assert_eq!(pass(&[key(egui::Key::Tab)], "a", 1.0), Some(1.0));
        assert_eq!(pass(&[shift_tab()], "a", 2.0), Some(2.0));
        assert_eq!(pass(&[], "b", 2.5), Some(2.0), "moved a pass late");
        assert_eq!(pass(&[], "b", 3.0), Some(2.0));
        assert_eq!(pass(&[moved(), button(true)], "field", 4.0), None);
        assert_eq!(pass(&[], "field", 5.0), None, "a click alone");
        assert_eq!(pass(&[key(egui::Key::A)], "field", 6.0), Some(6.0));
        assert_eq!(pass(&[], "field", 7.0), Some(6.0), "typed after it");
    }

    /// A widget focused as before its press has the focus by the key pressed last, its time
    /// running from it, though the pointer moved between; one that did not ask, or after another
    /// press of the pointer, by none (GN-92.28).
    #[test]
    fn focus_origin_as_before_the_press() {
        for (asks, other_press, by_key) in [
            (true, false, Some(1.0)),
            (false, false, None),
            (true, true, None),
        ] {
            let mut origin = FocusOrigin::default();
            origin.read(&[key(egui::Key::Tab)]);
            assert!(origin.settle(widget("field")));
            assert_eq!(origin.last_key(1.0), Some(1.0));
            if other_press {
                origin.read(&[button(true), button(false)]);
                let _ = origin.settle(widget("field"));
            }
            origin.read(&[moved()]);
            let _ = origin.settle(widget("field"));
            origin.read(&[moved(), button(true)]);
            origin.as_before_press = widget("arrow").filter(|_| asks);
            let case = format!("asks {asks}, another press {other_press}");
            assert_eq!(origin.settle(widget("arrow")), by_key.is_some(), "{case}");
            assert_eq!(origin.last_key(2.0), by_key, "{case}");
            origin.read(&[]);
            assert_eq!(origin.settle(widget("arrow")), by_key.is_some(), "{case}");
            // pressed once more, the last input before it a press (GN-93.3)
            origin.read(&[button(false)]);
            let _ = origin.settle(widget("arrow"));
            origin.read(&[button(true)]);
            origin.as_before_press = widget("arrow");
            assert!(!origin.settle(widget("arrow")), "{case}, pressed again");
            assert_eq!(origin.last_key(3.0), None, "{case}, pressed again");
        }
    }

    /// Decision 4: a modifier key pressed alone is no key, Caps Lock and Num Lock included.
    #[test]
    fn focus_origin_a_modifier_alone_is_no_key() {
        for (pressed, by_key) in [
            (egui::Key::ShiftLeft, false),
            (egui::Key::ControlRight, false),
            (egui::Key::CapsLock, false),
            (egui::Key::NumLock, false),
            (egui::Key::Tab, true),
        ] {
            let mut origin = FocusOrigin::default();
            origin.read(&[key(pressed)]);
            assert_eq!(origin.settle(widget("new")), by_key, "{pressed:?}");
        }
    }
}
